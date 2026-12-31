//! Installing a snapshot: slots for its tracks and strips (kept across snapshots so voices
//! and tails ring on), chains, routing, keys, and handing back what is no longer used —
//! on the callback, between passes, through the nodes' cells.

use super::*;

/// Not in the order.
const NOWHERE: u16 = u16::MAX;

/// Whether two frozen handles are the same render.
fn same_handle(
    a: &Option<Arc<crate::freeze::FrozenHandle>>,
    b: &Option<Arc<crate::freeze::FrozenHandle>>,
) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => Arc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    }
}

/// The render frame of the snapshot's loop start, when it loops: a frozen reader keeps it
/// ready (ADR 0064).
fn loop_frame(snapshot: &Snapshot, rate: f64) -> Option<i64> {
    snapshot
        .loop_region
        .as_ref()
        .map(|l| crate::freeze::frame_of_tick(&snapshot.tempo, l.start, rate))
}

/// fx/final — seconds of exact silence after which a native instrument with no voice starts
/// again as new at `Play` from stop ([`Processor::snap_idle_synths`]).
pub(crate) const QUIET_FOR_A_NEW_START_S: u64 = 1;

impl Processor {
    pub(super) fn install_snapshot(
        &mut self,
        snapshot: Arc<Snapshot>,
        plan: Option<Box<GraphPlan>>,
    ) {
        // More tracks or strips than slots provisioned (ADR 0107): it waits for them, the
        // snapshot before it playing on; one that fits drops any that waited.
        if !self.fits(&snapshot) {
            self.wait_for_cells(snapshot, plan);
            return;
        }
        self.forget_waiting();
        // The plan: the one compiled for it on the UI thread, or — sent without one (a
        // test, a queue that was full) or with a stale one — compiled here, in place,
        // allocation-free. An unchanged topology keeps the plan it has.
        let key = crate::graph::topology_key(&snapshot);
        match plan {
            Some(p) if p.key() == key => {
                let old = std::mem::replace(&mut self.plan, p);
                self.dispose_plan(old);
            }
            Some(p) => {
                self.dispose_plan(p);
                self.plan.compile_into(&snapshot);
                self.stats.plans_compiled += 1;
            }
            None if self.plan.key() != key => {
                self.plan.compile_into(&snapshot);
                self.stats.plans_compiled += 1;
            }
            None => {}
        }
        // Past the limits: refused, and said so.
        self.stats.refused_tracks = self.plan.refused_tracks() as u64;
        self.stats.refused_strips = self.plan.refused_strips() as u64;
        let nodes = self.nodes.clone();
        // Map tracks to slots, keeping slots whose track id survives so voices keep ringing.
        self.track_to_slot.clear();
        let mut used = [false; MAX_TRACKS];
        for t in snapshot.tracks.iter().take(MAX_TRACKS) {
            if let Some(i) = self.slot_for(t.id) {
                used[i] = true;
            }
        }
        for t in snapshot.tracks.iter().take(MAX_TRACKS) {
            let slot = match self.slot_for(t.id) {
                Some(i) => i,
                None => {
                    let free =
                        (0..self.ready.0).find(|i| !used[*i] && self.track_ids[*i].is_none());
                    let i =
                        free.unwrap_or_else(|| (0..self.ready.0).find(|i| !used[*i]).unwrap_or(0));
                    used[i] = true;
                    if let Some(mut s) = nodes.track(i) {
                        s.reset();
                        s.id = Some(t.id);
                    }
                    self.track_ids[i] = Some(t.id);
                    // r45 fix-engine (review A-L6): another track's slot, its own choice.
                    self.live_choice_install(i, t.id, true, t.live.is_some());
                    i
                }
            };
            self.live_choice_install(slot, t.id, false, t.live.is_some()); // r45 fix-engine
            self.track_to_slot.push(slot);
            self.swap_native(slot, t.id, UnitKind::of_track(&snapshot, t));
            if let Some(mut s) = nodes.track(slot) {
                s.gain = t.gain;
                s.pan = t.pan;
                s.audible = t.audible;
                // The hardware's trip (ADR 0094): reported as the track's latency, bounded
                // to what a compensation line holds. r36:external
                // An offline render plays no gear (ADR 0094 §6): no latency of it either.
                s.external = if self.offline {
                    0
                } else {
                    t.external
                        .iter()
                        .map(|l| l.latency_at(self.sample_rate))
                        .sum::<usize>()
                        .min(crate::pdc::MAX_DELAY)
                };
                let (was_on, through) = (s.instrument, s.fx_active()); // r50:notes
                if t.tap.is_some() {
                    // r37:drums — a tap plays its source's bus, nothing of its own.
                    if s.instrument != SlotInstrument::Tap {
                        s.reset();
                        s.instrument = SlotInstrument::Tap;
                    }
                } else {
                    apply_instrument(
                        &mut s,
                        &t.instrument,
                        &t.samples,
                        &t.assets,
                        &t.tuning,
                        snapshot.mts_heard.as_deref(), // r42 fix-engine
                    );
                }
                // r50:notes — another kind of instrument starts the note effects afresh too.
                let swapped = through && s.instrument != was_on;
                // Its note effects and the key they read (ADR 0069).
                let afresh = s.configure_notefx(&t.note_fx, snapshot.key) || swapped;
                // r45:roll — a hosted instrument's technique map (ADR 0170); a changed one
                // sends again at the next note.
                // r45 fix-engine (review A-M1): changed means changed in what it says — every
                // compile makes a new `Arc`, and an edit elsewhere must not send it again.
                // (A-H3) The slot always takes the new snapshot's `Arc`: the one it lets go of
                // is the old snapshot's, which still holds it — never the last owner here.
                let same = opt_map_eq(&s.tech_map, &t.tech_map);
                s.tech_map = t.tech_map.clone();
                if !same {
                    s.tech_sent = crate::processor::track::TECH_UNSENT;
                }
                // r45 fix-engine (A-M2): a zone's live notes send the map.
                s.live_zoned = t.live.is_some();
                // Freezing (ADR 0064): the render it plays, if any (an `Arc` clone; the
                // one it replaces is still the old snapshot's) — or the one it keeps at the
                // playhead while it plays live (review 3) — and whether it rests.
                let h = crate::freeze::handle_of(t.frozen.as_ref());
                let parked = crate::freeze::parked_of(t.frozen.as_ref());
                let held = s.frozen.clone().or_else(|| s.parked.clone());
                let holds = h.clone().or_else(|| parked.clone());
                if !same_handle(&held, &holds) {
                    s.frozen_place.block = None;
                    if let Some(old) = held.as_ref() {
                        crate::freeze::release(old);
                    }
                }
                // Frozen or resting, the instrument is not played: on either change its
                // voices go (review 1 — a note held when it froze sounded again, its
                // note-off long passed, when it thawed during playback).
                let quiet = |frozen: bool, rest: bool, notes: bool| frozen || rest || notes;
                let was = quiet(s.frozen.is_some(), s.rest, s.notes_only);
                // A render kept while the node stops reading it — it starts resting, or
                // running for its notes only — is read by nobody: its board lets its
                // blocks go (review 2, 3).
                let stops = (t.rest && !s.rest) || (t.notes_only && !s.notes_only);
                if stops && same_handle(&held, &holds) {
                    if let Some(old) = held.as_ref() {
                        crate::freeze::release(old);
                    }
                }
                drop((held, holds));
                s.frozen = h;
                s.parked = parked;
                s.frozen_place.loop_frame = loop_frame(&snapshot, self.sample_rate);
                s.rest = t.rest;
                s.notes_only = t.notes_only;
                // Bounded (review 3): never past what a line can hold.
                s.lateness = t
                    .lateness
                    .map_or(0, |l| l.at(self.sample_rate).min(crate::pdc::MAX_DELAY));
                let turned = was != quiet(s.frozen.is_some(), s.rest, s.notes_only);
                // r50:notes — note effects that start afresh hold nothing: the tracks that
                // take what they play let go of it too (ADR 0191).
                let lost = afresh || (turned && s.fx_active());
                if turned {
                    s.reset();
                }
                drop(s);
                if lost {
                    self.tell_feed(slot, crate::graph::feed::What::AllOff);
                }
            }
            if t.rest {
                nodes.track_peak[slot].store(0, std::sync::atomic::Ordering::Relaxed);
            }
        }
        // Slots whose track vanished: silence them and free them.
        for (i, in_use) in used.iter().enumerate() {
            if !in_use && self.track_ids[i].is_some() {
                self.track_ids[i] = None;
                self.live_choice[i] = Default::default(); // r45 fix-engine (A-L6)
                let native = nodes.track(i).and_then(|mut s| {
                    s.all_notes_off();
                    s.id = None;
                    // r45 fix-engine (review A-H3): its map let go while the old snapshot
                    // still holds it; kept, the slot's next track would free it here.
                    s.tech_map = None;
                    s.live_zoned = false;
                    // Its render let go while the old snapshot still holds it (never the
                    // last owner on this thread).
                    if let Some(h) = s.frozen.take().or_else(|| s.parked.take()) {
                        crate::freeze::release(&h);
                    }
                    s.parked = None;
                    s.native.take()
                });
                if let Some(u) = native {
                    self.dispose_instrument(u);
                }
            }
        }
        // Every track the parts it uses, every other slot none (ADR 0107).
        self.place_parts(&snapshot);
        // Instrument units nobody claimed are stale.
        while let Some(u) = self.incoming_instruments.pop() {
            self.dispose_instrument(u);
        }

        // Strips, the same way: a strip whose id survives keeps its slot, so a reverb's
        // tail keeps ringing across a snapshot.
        self.strip_to_slot.clear();
        let mut strip_used = [false; MAX_STRIPS];
        for st in snapshot.strips.iter().take(MAX_STRIPS) {
            if let Some(i) = self.strip_slot_for(st.id) {
                strip_used[i] = true;
            }
        }
        for (strip_ix, st) in snapshot.strips.iter().enumerate().take(MAX_STRIPS) {
            let slot = match self.strip_slot_for(st.id) {
                Some(i) => i,
                None => {
                    let free =
                        (0..self.ready.1).find(|i| !strip_used[*i] && self.strip_ids[*i].is_none());
                    let i = free.unwrap_or_else(|| {
                        (0..self.ready.1).find(|i| !strip_used[*i]).unwrap_or(0)
                    });
                    strip_used[i] = true;
                    self.strip_ids[i] = Some(st.id);
                    if let Some(mut s) = nodes.strip(i) {
                        s.id = Some(st.id);
                        // A slot taken over by another strip must not carry the last one's
                        // EQ state into it.
                        s.eq_l.reset();
                        s.eq_r.reset();
                    }
                    i
                }
            };
            self.strip_to_slot.push(slot);
            // r41:contract — the song's key; r42:tuning — the strip's tuning.
            let tuning = super::tuning_rt::strip_tuning(&snapshot, strip_ix);
            self.rebuild_chain(slot, &st.effects, snapshot.key, tuning);
            let sr = self.sample_rate as f32;
            if let Some(mut ss) = nodes.strip(slot) {
                ss.gain = st.gain;
                ss.pan = st.pan;
                ss.width = st.width;
                ss.phase_invert = st.phase_invert;
                ss.swap = st.swap_channels;
                ss.law = st.pan_law; // r37:drums
                ss.chain = st.chain; // r37:drums
                ss.chain_of = None; // r37:fixes — set with the tracks below
                ss.muted = st.muted;
                ss.fx_enabled = st.fx_enabled;
                ss.eq_flat = st.eq.is_flat();
                for (i, b) in st.eq.bands.iter().enumerate() {
                    ss.eq_l.set_band(i, sr, b.freq_hz, b.gain_db, b.q);
                    ss.eq_r.set_band(i, sr, b.freq_hz, b.gain_db, b.q);
                }
                let h = crate::freeze::handle_of(st.frozen.as_ref());
                // Played live while frozen: its render kept at the playhead (review 3).
                let parked = crate::freeze::parked_of(st.frozen.as_ref());
                // Playing a render or live: the other's state is from another time.
                let swapped = ss.frozen.is_some() != h.is_some();
                let held = ss.frozen.clone().or_else(|| ss.parked.clone());
                let holds = h.clone().or_else(|| parked.clone());
                if !same_handle(&held, &holds) {
                    ss.frozen_place.block = None;
                    if let Some(old) = held.as_ref() {
                        crate::freeze::release(old);
                    }
                } else if st.rest && !ss.rest {
                    // Kept while it starts resting: read by nobody (review 2).
                    if let Some(old) = held.as_ref() {
                        crate::freeze::release(old);
                    }
                }
                drop((held, holds));
                ss.frozen = h;
                ss.parked = parked;
                ss.frozen_place.loop_frame = loop_frame(&snapshot, self.sample_rate);
                // A strip that starts or stops resting — or playing its render — comes back
                // empty: its inserts and EQ hold nothing from before (review 1, 2).
                if ss.rest != st.rest || swapped {
                    for e in &mut ss.effects {
                        e.reset();
                    }
                    ss.eq_l.reset();
                    ss.eq_r.reset();
                }
                ss.rest = st.rest;
            }
            if st.rest {
                nodes.strip_peak[slot].store(0, std::sync::atomic::Ordering::Relaxed);
                nodes.strip_peak_l[slot].store(0, std::sync::atomic::Ordering::Relaxed); // r51:w-editors
                nodes.strip_peak_r[slot].store(0, std::sync::atomic::Ordering::Relaxed); // r51:w-editors
                nodes.strip_gr[slot].store(0, std::sync::atomic::Ordering::Relaxed);
            }
        }
        // Routing is resolved to slot indices once, here — outputs and sends alike.
        for (si, st) in snapshot.strips.iter().take(MAX_STRIPS).enumerate() {
            let slot = self.strip_to_slot[si];
            let Some(mut s) = nodes.strip(slot) else {
                continue;
            };
            s.output = st.output.and_then(|o| self.strip_to_slot.get(o).copied());
            let mut count = 0;
            s.has_pre = false;
            for (to, level, tap) in &st.sends {
                if count >= MAX_SENDS_PER_STRIP {
                    break;
                }
                // A send into itself cannot come through the commands; a file could hold
                // one, and it is dropped here rather than summed into a buffer that has
                // already been read.
                if let Some(d) = self.strip_to_slot.get(*to).copied().filter(|d| *d != slot) {
                    s.sends[count] = (d, *level);
                    s.send_tap[count] = *tap;
                    s.has_pre |= !tap.is_post();
                    count += 1;
                }
            }
            s.send_count = count;
        }
        for (ti, t) in snapshot.tracks.iter().take(MAX_TRACKS).enumerate() {
            let slot = self.track_to_slot[ti];
            if let Some(mut s) = nodes.track(slot) {
                s.strip = t.strip.and_then(|s| self.strip_to_slot.get(s).copied());
                // r41:fides-input — the strip its instrument hears, as the plan runs it
                // first (ADR 0154).
                s.key = self
                    .plan
                    .track_key(ti)
                    .and_then(|k| self.strip_to_slot.get(k as usize).copied());
                // r37:drums — its outputs' taps, or its source (ADR 0100), in slots.
                s.outs.clear();
                for (k, tap) in t.buses.iter().enumerate() {
                    if let Some(at) = self.track_to_slot.get(*tap) {
                        s.outs.set_tap(k + 1, *at);
                    }
                }
                s.outs.source = t
                    .tap
                    .and_then(|x| self.track_to_slot.get(x.source).copied());
                // r37:fixes — a tap into a pad's chain: the chain's output is the stem's.
                let chain = t
                    .strip
                    .filter(|si| {
                        t.tap.is_some() && snapshot.strips.get(*si).is_some_and(|x| x.chain)
                    })
                    .and_then(|si| self.strip_to_slot.get(si).copied());
                s.outs.into_chain = chain.is_some() && s.outs.source.is_some();
                let source = s.outs.source;
                drop(s);
                if let Some(mut st) = chain.and_then(|c| nodes.strip(c)) {
                    st.chain_of = source;
                }
            }
        }
        self.resolve_keys();
        self.install_master(&snapshot);
        self.resolve_capture();
        // The plan's order, in slots.
        self.strip_play_order.clear();
        for si in self.plan.order() {
            self.strip_play_order.push(self.strip_to_slot[*si as usize]);
        }
        self.keys_in_order();
        for (i, in_use) in strip_used.iter().enumerate() {
            if !in_use && self.strip_ids[i].is_some() {
                self.strip_ids[i] = None;
                if let Some(mut s) = nodes.strip(i) {
                    s.id = None;
                    s.output = None;
                    s.send_count = 0;
                    s.has_pre = false;
                    s.rest = false;
                    if let Some(h) = s.frozen.take().or_else(|| s.parked.take()) {
                        crate::freeze::release(&h);
                    }
                    s.parked = None;
                    while let Some(e) = s.effects.pop() {
                        // `dispose_effect` needs `&mut self`: the unit goes through the
                        // scratch list, which never holds more than one chain.
                        if self.scratch_effects.len() < self.scratch_effects.capacity() {
                            self.scratch_effects.push(e);
                        } else {
                            self.stats.dropped_events += 1;
                        }
                    }
                }
                while let Some(e) = self.scratch_effects.pop() {
                    self.dispose_effect(e);
                }
            }
        }
        // Units nobody claimed are stale.
        while let Some(e) = self.incoming_effects.pop() {
            self.dispose_effect(e);
        }
        self.live_install(&snapshot);
        // r36:external
        self.ext_plan(&snapshot);
        // Before compensating: the click has a line of its own when it is on.
        self.metronome = snapshot.metronome;
        // r46:input-well — the strips' own offsets in frames, for the plan (ADR 0176 §4).
        *self.strip_offset = [0; MAX_STRIPS];
        for (i, s) in snapshot.strips.iter().enumerate() {
            if let Some(&slot) = self.strip_to_slot.get(i) {
                self.strip_offset[slot] = strip_offset_frames(s.delay_ms, self.sample_rate);
            }
        }
        self.install_device_outs(&snapshot); // r47:inserts (ADR 0181 §7)
        self.compensate();
        // The memory the effects' settings need is asked for by `auto_install`, once an
        // automated Delay's line is known too (fix-a, A-M2).
        // The swaps this snapshot carries (warp's renders) crossfade from the old data as
        // the playing snapshot lays it, under the map playing now (round 29's third review).
        self.arm_swaps(&snapshot);
        // The tempo map (ADR 0060): an edit of the tempo re-anchors at the playhead; the
        // old map is the old snapshot's, freed with it off this thread.
        self.transport.set_map(snapshot.tempo.clone());
        self.transport.set_loop(snapshot.loop_region.clone());
        self.auto_install(&snapshot);

        // The nodes read the snapshot through the pass's frame; its old copy goes before
        // the processor's, which goes back to the UI thread to be freed.
        match nodes.frame.try_borrow_mut() {
            Some(mut f) => {
                f.ctx.snapshot = Some(snapshot.clone());
                // The pass's copy of the transport lets go of the old map here too, while
                // the old snapshot still holds it (never the last owner on this thread).
                f.ctx.transport.clone_from(&self.transport);
            }
            None => nodes.conflict(),
        }
        // The recording mode's baked master (ADR 0092 §3): its render, or none. // r36:record
        self.master_bake.set(
            crate::freeze::handle_of(snapshot.master_frozen.as_ref()),
            loop_frame(&snapshot, self.sample_rate),
        ); // r36:record
        let old = self.snapshot.replace(snapshot);
        if let Some(old) = old {
            // Notes the new snapshot ends behind the playhead are ended now (ADR 0076 §7).
            self.release_cut_notes();
            // A lane gone (removed, muted, its clip deleted): its controller back to rest,
            // or it stays where the lane left it (ADR 0068).
            self.rest_dropped_controls(&old);
            self.dispose(old);
        }
        self.reseek_events();
        self.map_dirty = true;
    }

    /// Each insert's key, by strip slot; the strips something is keyed from keep their
    /// post-fader output. Before the master's own keys are resolved.
    fn resolve_keys(&mut self) {
        let nodes = self.nodes.clone();
        for slot in 0..MAX_STRIPS {
            if self.strip_ids[slot].is_some() {
                if let Some(mut s) = nodes.strip(slot) {
                    s.is_key = false;
                }
            }
        }
        for slot in 0..MAX_STRIPS {
            if self.strip_ids[slot].is_none() {
                continue;
            }
            // r47:inserts - resolved into the strip's own room (as long as its chain needs),
            // then each key strip marked, one borrow at a time.
            let n = match nodes.strip(slot) {
                Some(mut s) => {
                    let n = s.effects.len().min(s.key.len());
                    for i in 0..s.key.len() {
                        s.key[i] = if i < n {
                            s.key_id[i]
                                .and_then(|id| self.strip_slot_for(id))
                                .filter(|k| *k != slot)
                        } else {
                            None
                        };
                    }
                    n
                }
                None => 0,
            };
            for i in 0..n {
                let k = nodes.strip(slot).and_then(|s| s.key[i]);
                if let Some(mut s) = k.and_then(|k| nodes.strip(k)) {
                    s.is_key = true;
                }
            }
        }
        // r41:fides-input — and the strips an instrument hears (ADR 0154).
        for i in 0..self.track_to_slot.len() {
            let key = nodes.track(self.track_to_slot[i]).and_then(|s| s.key);
            if let Some(mut s) = key.and_then(|k| nodes.strip(k)) {
                s.is_key = true;
            }
        }
    }

    /// Whether each insert's key strip runs before it (its key is then a dependency, and
    /// heard); a key from a strip later in the order is silence, as the serial engine
    /// heard it, and is not even looked at — that strip may be running at the same time.
    fn keys_in_order(&mut self) {
        let nodes = self.nodes.clone();
        let mut place = [NOWHERE; MAX_STRIPS];
        for (p, &slot) in self.strip_play_order.iter().enumerate() {
            place[slot] = p as u16;
        }
        for (p, &slot) in self.strip_play_order.iter().enumerate() {
            if let Some(mut s) = nodes.strip(slot) {
                for i in 0..s.key_before.len() {
                    // r47:inserts
                    s.key_before[i] =
                        s.key[i].is_some_and(|k| place[k] != NOWHERE && (place[k] as usize) < p);
                }
            }
        }
    }

    /// Re-order a strip slot's effect chain to match `wanted`, pulling new units from the
    /// incoming pool and returning dropped ones. No allocation: every Vec involved has the
    /// chains' room, and a snapshot whose chain is longer waits for room (r47:inserts).
    // r41:contract — `key`, the song's (ADR 0153), handed to every unit after its spec.
    fn rebuild_chain(
        &mut self,
        slot: usize,
        wanted: &[cantus_core::EffectSlot],
        key: Option<cantus_core::scale::Key>,
        tuning: &cantus_core::tuning::TuningTable, // r42:tuning
    ) {
        let nodes = self.nodes.clone();
        let Some(mut s) = nodes.strip(slot) else {
            return;
        };
        self.scratch_effects.clear();
        // The hard bypass of low-latency monitoring goes with its unit, not its place
        // (review 2: a chain edit made another insert "come back" and reset its tail).
        // r47:inserts - kept in the processor's scratch, as long as the chains' room.
        let mut was_off = std::mem::take(&mut self.scratch_off);
        was_off.clear();
        for (i, e) in s.effects.iter().enumerate() {
            if was_off.len() < was_off.capacity() {
                was_off.push((e.id, s.ll_off[i]));
            }
        }
        while let Some(e) = s.effects.pop() {
            self.scratch_effects.push(e);
        }
        let room = s.bypass.len(); // r47:inserts
        for want in wanted.iter().take(room) {
            let found = self.take_effect(want);
            match found {
                Some(mut unit) => {
                    unit.configure(&want.spec);
                    unit.set_song_key(key); // r41:contract
                    unit.set_tuning(tuning); // r42:tuning
                    let idx = s.effects.len();
                    s.bypass[idx] = want.bypass;
                    s.mix[idx] = want.mix.clamp(0.0, 1.0);
                    s.key_id[idx] = want.sidechain;
                    s.midi_id[idx] = want.midi_from;
                    s.ll_off[idx] = was_off.iter().any(|(id, off)| *off && *id == unit.id);
                    s.effects.push(unit);
                }
                // Unit not delivered yet (or dropped): skip it this snapshot.
                None => self.stats.dropped_events += 1,
            }
        }
        drop(s);
        self.scratch_off = was_off; // r47:inserts
        while let Some(e) = self.scratch_effects.pop() {
            self.dispose_effect(e);
        }
    }

    /// r41:ids — the unit for the insert `want`, on a strip or the master: one delivered for
    /// it first, then the one the chain held (in `scratch_effects`) — and never a unit of
    /// another kind. The handle sends a unit only for an insert it does not know, so a
    /// delivered one is newer than any held with its id: after another project (whose ids
    /// start again from 1), the one the old project's chain left with that id is another
    /// song's, perhaps another kind (BACKLOG §1). `None`: not delivered yet.
    pub(super) fn take_effect(
        &mut self,
        want: &cantus_core::EffectSlot,
    ) -> Option<Box<EffectUnit>> {
        let kind = want.spec.kind;
        if let Some(p) = self
            .incoming_effects
            .iter()
            .position(|e| e.id == want.id && e.kind == kind)
        {
            return Some(self.incoming_effects.swap_remove(p));
        }
        self.scratch_effects
            .iter()
            .position(|e| e.id == want.id && e.kind == kind)
            .map(|p| self.scratch_effects.swap_remove(p))
    }
}

impl Processor {
    /// Work out every edge's delay (`crate::pdc`) and give each edge that needs one a line.
    /// Runs on the audio thread at each snapshot; loops over fixed arrays, allocates
    /// nothing.
    pub(super) fn compensate(&mut self) {
        use crate::pdc::Edge;
        let nodes = self.nodes.clone();
        let mut arrive = [0usize; MAX_STRIPS];
        let mut post = [0usize; MAX_STRIPS];
        let mut master = 0usize;
        let mut own = [0usize; MAX_STRIPS];
        // Freezing (ADR 0064): a resting strip or track is not run and delays nothing; a
        // strip playing its render gathers nothing, so nothing arrives into it (its render
        // is on the timeline: its own lateness is none).
        let mut rest_s = [false; MAX_STRIPS];
        let mut deaf = [false; MAX_STRIPS];
        // Soft bypass (ADR 0022): a bypassed insert — or a chain switched off — keeps its
        // latency, delaying its dry signal by it, so bypassing re-plans nothing.
        for (slot, own) in own.iter_mut().enumerate() {
            if self.strip_ids[slot].is_none() {
                continue;
            }
            if let Some(st) = nodes.strip(slot) {
                rest_s[slot] = st.rest;
                deaf[slot] = st.rest || st.frozen.is_some();
                if let Some(h) = st.frozen.as_ref() {
                    // The latency the render was made with: everything it gathered and
                    // its chain, kept (the render's frames arrive after it).
                    *own = h.latency;
                } else if !st.rest {
                    *own = st.effects.iter().map(|e| e.latency()).sum();
                }
            }
        }
        // Low-latency monitoring (ADR 0064 §4): the monitored path, its hard bypasses.
        let mon = self.monitor_plan(&rest_s);
        if mon.on {
            for (slot, own) in own.iter_mut().enumerate() {
                if self.strip_ids[slot].is_none() || rest_s[slot] {
                    continue;
                }
                if let Some(st) = nodes.strip(slot) {
                    if st.frozen.is_none() {
                        *own = st
                            .effects
                            .iter()
                            .enumerate()
                            .filter(|(i, _)| !st.ll_off[*i])
                            .map(|(_, e)| e.latency())
                            .sum();
                    }
                }
            }
        }
        // A monitored track into a strip carrying monitored input only (or into the
        // master) is not held back.
        let quick = |slot: usize, feeds: Option<usize>| {
            mon.track[slot] && feeds.is_none_or(|d| mon.pure[d])
        };
        let mut rest_t = [false; MAX_TRACKS];
        // A track leaves at its instrument's latency (a hosted synth's lookahead, ADR 0028),
        // so what it feeds arrives no earlier and every other path waits for it.
        let mut leave = [0usize; MAX_TRACKS];
        let mut feeds = [None; MAX_TRACKS];
        // r41:fides-input — a track whose instrument hears a strip leaves after that strip
        // (ADR 0154): at its key's arrival through its chain, plus its own latency — met in
        // the strips' walk below, once that strip's is known.
        let mut keyed = [None; MAX_TRACKS];
        for ti in 0..self.track_to_slot.len() {
            let slot = self.track_to_slot[ti];
            let Some(s) = nodes.track(slot) else {
                continue;
            };
            rest_t[slot] = s.rest;
            if s.rest {
                continue;
            }
            let latency = s.latency();
            leave[slot] = latency;
            feeds[slot] = s.strip;
            if s.key.is_some() {
                keyed[slot] = s.key;
                continue;
            }
            match s.strip {
                Some(d) if deaf[d] => {}
                // Not held back — but a strip of monitored input only knows how late it
                // really comes (review 2: its instrument's latency was left out).
                Some(d) if quick(slot, s.strip) => arrive[d] = arrive[d].max(latency),
                None if quick(slot, None) => {}
                Some(d) => arrive[d] = arrive[d].max(latency),
                None => master = master.max(latency),
            }
        }
        // A render's floor (review 3): a bounce through a strip's inserts waits there as
        // long as the strip's other inputs, left out of the render, made it wait live.
        if let Some((i, floor)) = self.arrive_floor {
            if let Some(&slot) = self.strip_to_slot.get(i) {
                arrive[slot] = arrive[slot].max(floor);
            }
        }
        for oi in 0..self.strip_play_order.len() {
            let slot = self.strip_play_order[oi];
            if rest_s[slot] {
                post[slot] = 0;
                continue;
            }
            let p = arrive[slot] + own[slot];
            post[slot] = p;
            // r46:input-well — an earlier strip (a negative offset) is waited for as if it
            // came that much later: every other path is held back (ADR 0176 §4). Its own
            // lines take it back (below); the take's tap is still `post`.
            let p_tap = p;
            let p = p + early(self.strip_offset[slot]);
            // r41:fides-input — the tracks keyed from it leave after it (ADR 0154).
            for ti in 0..self.track_to_slot.len() {
                let t = self.track_to_slot[ti];
                if keyed[t] != Some(slot) {
                    continue;
                }
                leave[t] += p_tap; // r46:input-well — the key as tapped
                let latency = leave[t];
                match feeds[t] {
                    Some(d) if deaf[d] => {}
                    Some(d) => arrive[d] = arrive[d].max(latency),
                    None if quick(t, None) => {}
                    None => master = master.max(latency),
                }
            }
            let Some(st) = nodes.strip(slot) else {
                continue;
            };
            // A strip carrying monitored input only is not waited for (ADR 0064 §4) —
            // but where it is mixed with backing, it waits with the backing there (review
            // 1: it arrived early, against what the ADR and the chip said).
            if mon.pure[slot] {
                let dests = st
                    .output
                    .into_iter()
                    .chain(st.sends.iter().take(st.send_count).map(|(d, _)| *d));
                // Its arrival reaches the next strip too — a strip of monitored input only
                // is still not held back by it (its line wants nothing), but it knows how
                // late what it carries is (review 2: two pure hops arrived early).
                for d in dests {
                    if !deaf[d] {
                        arrive[d] = arrive[d].max(p);
                    }
                }
                continue;
            }
            match st.output {
                Some(d) if deaf[d] => {}
                Some(d) => arrive[d] = arrive[d].max(p),
                // r47:inserts — into a device output: it must leave with what the master
                // plays, so the master waits for it when it comes later (ADR 0181 §7).
                None if self.direct_of(slot).is_some() => {
                    master = master.max(p.saturating_sub(self.master.latency()))
                }
                None => master = master.max(p),
            }
            for (d, _) in st.sends.iter().take(st.send_count) {
                if !deaf[*d] {
                    arrive[*d] = arrive[*d].max(p);
                }
            }
        }
        *self.strip_post = post;
        *self.strip_arrive = arrive;
        self.master_arrive = master;
        // Effects hearing a track's notes (ADR 0022): each note waits as long as the audio
        // reaching its slot does — the strip's arrival plus the latency of the inserts
        // before it — so note and sound meet at the effect.
        // A listener that was already there keeps its cursor (`Self::listen`).
        self.listeners_prev.clear();
        for i in 0..self.listener_count {
            if let Some(l) = nodes.listener(i) {
                self.listeners_prev.push(*l);
            }
        }
        self.listener_count = 0;
        self.listened = [false; MAX_TRACKS];
        for slot in 0..MAX_STRIPS {
            if self.strip_ids[slot].is_some() {
                if let Some(mut st) = nodes.strip(slot) {
                    st.listener.fill(None); // r47:inserts
                }
            }
        }
        for oi in 0..self.strip_play_order.len() {
            let slot = self.strip_play_order[oi];
            let mut ahead = arrive[slot] as u64;
            // r47:inserts - one insert at a time, each read under its own borrow.
            let count = match nodes.strip(slot) {
                // A resting strip's inserts do not run: they hear no notes.
                Some(st) if st.rest => 0,
                Some(st) => st.effects.len(),
                None => 0,
            };
            for i in 0..count {
                let Some((effect, latency, midi)) = nodes.strip(slot).and_then(|st| {
                    let e = st.effects.get(i)?;
                    let latency = if st.ll_off[i] { 0 } else { e.latency() };
                    Some((e.id, latency, st.midi_id[i]))
                }) else {
                    break;
                };
                if let Some(track) = midi.and_then(|id| self.slot_for(id)) {
                    let l = self.listen(track, effect, ahead);
                    if let Some(mut st) = nodes.strip(slot) {
                        st.listener[i] = l;
                    }
                }
                ahead += latency as u64;
            }
        }
        // The master chain delays every path equally: it moves what is heard, not the mix.
        let heard = master + self.master.latency();
        let mut kept = self.pdc.begin();
        // The delay a track keeps before its level (a bounce's, review 3): its own line.
        for ti in 0..self.track_to_slot.len() {
            let slot = self.track_to_slot[ti];
            let keeps = match nodes.track(slot) {
                Some(s) if !s.rest && !s.notes_only && s.frozen.is_none() => s.lateness,
                _ => 0,
            };
            if keeps > 0 {
                self.pdc.want(&mut kept, Edge::Source(slot), keeps);
            }
        }
        for ti in 0..self.track_to_slot.len() {
            let slot = self.track_to_slot[ti];
            let want = match feeds[slot] {
                // Gathered by nobody: no line.
                _ if rest_t[slot] => continue,
                Some(d) if deaf[d] => continue,
                // Monitored, not held back (ADR 0064 §4).
                f if quick(slot, f) => leave[slot],
                Some(d) => arrive[d],
                None => master,
            };
            self.pdc
                .want(&mut kept, Edge::Track(slot), want - leave[slot]);
        }
        for oi in 0..self.strip_play_order.len() {
            let slot = self.strip_play_order[oi];
            if rest_s[slot] {
                continue;
            }
            let Some(st) = nodes.strip(slot) else {
                continue;
            };
            let pure = mon.pure[slot];
            // r46:input-well — the offset (ADR 0176 §4): a later strip's lines are that much
            // longer; an earlier one's that much shorter (its arrival counted it, above).
            let (soon, late) = (
                early(self.strip_offset[slot]),
                later(self.strip_offset[slot]),
            );
            let target = match st.output {
                Some(d) if deaf[d] => None,
                Some(d) if pure && !mon.pure[d] => Some(arrive[d]),
                _ if pure => Some(post[slot] + soon),
                Some(d) => Some(arrive[d]),
                // r47:inserts — with what the master plays: its arrival and its chain.
                None if self.direct_of(slot).is_some() => Some(master + self.master.latency()),
                None => Some(master),
            };
            let sends = st.sends;
            let send_count = st.send_count;
            // Every latent insert has a dry line of its latency, always running, so its
            // slot mix, its bypass and the chain switch all meet a dry signal already in
            // step with the effect — switching them re-plans nothing and nothing jumps.
            // r47:inserts - the dry lines are asked for below, one insert at a time.
            let inserts = st.effects.len();
            drop(st);
            if let Some(target) = target {
                self.pdc.want(
                    &mut kept,
                    Edge::Out(slot),
                    (target + late) - (post[slot] + soon), // r46:input-well
                );
            }
            for (k, (d, _)) in sends.iter().take(send_count).enumerate() {
                if !deaf[*d] {
                    let want = if pure && mon.pure[*d] {
                        late // r46:input-well
                    } else {
                        (arrive[*d] + late) - (post[slot] + soon) // r46:input-well
                    };
                    self.pdc.want(&mut kept, Edge::Send(slot, k), want);
                }
            }
            for i in 0..inserts {
                // Bypassed hard for monitoring: no dry line (ADR 0064 §4).
                let delay = nodes.strip(slot).map_or(0, |st| match st.effects.get(i) {
                    Some(_) if st.ll_off[i] => 0,
                    Some(e) => e.latency(),
                    None => 0,
                });
                self.pdc.want(&mut kept, Edge::Dry(slot, i), delay);
            }
            if self.capture_slot == Some(slot) {
                self.pdc
                    .want(&mut kept, Edge::Capture, heard.saturating_sub(post[slot]));
            }
        }
        self.plan_master(&mut kept, master);
        if self.click_on() {
            self.pdc.want(&mut kept, Edge::Click, heard);
        }
        self.pdc.finish(&kept);
        // r36:external — their MIDI out listens to the tracks (ADR 0094)
        self.ext_listen();
        // Resolve the assignment once, into each node's own state, so the render loop
        // reads its own fields.
        for slot in 0..MAX_TRACKS {
            if self.track_ids[slot].is_some() {
                if let Some(mut s) = nodes.track(slot) {
                    s.line = None;
                    s.source_line = None;
                    s.listened = self.listened[slot];
                }
            }
        }
        for slot in 0..MAX_STRIPS {
            if self.strip_ids[slot].is_some() {
                if let Some(mut s) = nodes.strip(slot) {
                    s.out_line = None;
                    s.send_line = [None; MAX_SENDS_PER_STRIP];
                    s.dry_line.fill(None); // r47:inserts
                }
            }
        }
        self.click_line = None;
        self.capture_line = None;
        self.master.dry_line.fill(None); // r47:inserts
        for i in 0..crate::pdc::POOL {
            match self.pdc.edge_of(i) {
                Some(Edge::Track(s)) => {
                    if let Some(mut t) = nodes.track(s) {
                        t.line = Some(i);
                    }
                }
                Some(Edge::Source(s)) => {
                    if let Some(mut t) = nodes.track(s) {
                        t.source_line = Some(i);
                    }
                }
                Some(Edge::Out(s)) => {
                    if let Some(mut st) = nodes.strip(s) {
                        st.out_line = Some(i);
                    }
                }
                Some(Edge::Send(s, k)) => {
                    if let Some(mut st) = nodes.strip(s) {
                        st.send_line[k] = Some(i);
                    }
                }
                Some(Edge::Dry(s, k)) => {
                    if let Some(mut st) = nodes.strip(s) {
                        st.dry_line[k] = Some(i);
                    }
                }
                Some(Edge::Click) => self.click_line = Some(i),
                Some(Edge::Capture) => self.capture_line = Some(i),
                Some(Edge::MasterDry(k)) => self.master.dry_line[k] = Some(i),
                None => {}
            }
        }
        // A copy on the stack (2 KB, no allocation): `monitored_wait` borrows `self` mutably.
        let offset = *self.strip_offset; // r46 integration (review A7)
        self.monitored_wait(
            &mon,
            &super::monitor::Arrivals {
                arrive: &arrive,
                post: &post,
                own: &own,
                master,
                leave: &leave,
                feeds: &feeds,
                deaf: &deaf,
                rest_s: &rest_s,
                rest_t: &rest_t,
                offset: &offset,
            },
        );
        // A pass recording: playing from now on follows a backing heard this much later
        // (or sooner); the recorder moves it in the file by as much (review 2).
        if self.live_recording() {
            self.live_shift(heard as i64 - self.pdc.total as i64);
        }
        self.pdc.total = heard;
        self.stats.latency_samples = heard as u64;
        self.stats.pdc_unserved = self.pdc.unserved as u64;
        if let Some((count, delay)) = self.pdc.take_request() {
            if self.tx.push(EngineEvent::PdcNeed { count, delay }).is_err() {
                self.pdc.forget_request();
            }
        }
        // A send that gained or lost a line is gathered another way.
        self.map_dirty = true;
        self.latency_sig = self.latency_signature();
        self.scope_delays();
    }

    /// The latencies compensation is planned from — every live strip's inserts, every
    /// track's instrument, the master's chain — folded into one number. Cheap (a call per
    /// insert); allocates nothing.
    pub(super) fn latency_signature(&self) -> u64 {
        let nodes = &self.nodes;
        let mut h = 0xcbf2_9ce4_8422_2325u64;
        let mut mix = |v: usize| {
            h ^= (v as u64).wrapping_add(1);
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        };
        for slot in 0..MAX_STRIPS {
            if self.strip_ids[slot].is_none() {
                continue;
            }
            mix(slot);
            if let Some(st) = nodes.strip(slot) {
                for e in &st.effects {
                    mix(e.latency());
                }
            }
        }
        for &slot in &self.track_to_slot {
            if let Some(t) = nodes.track(slot) {
                mix(t.latency());
            }
        }
        // The master chain insert by insert, as the strips: each has its own dry line.
        mix(usize::MAX);
        for e in &self.master.effects {
            mix(e.latency());
        }
        h
    }

    /// How late each watched Speculum's signal is against the transport — the compensation
    /// its slot waits: a strip's arrival and the latency of the inserts before it, or on the
    /// master the mix's arrival and the master inserts before it (ADR 0056, review 1). Its
    /// beat stamps are moved back by as much, so the beat-synced scope is on the beat it
    /// hears. Worked out with each plan and each change of what is watched.
    pub(super) fn scope_delays(&mut self) {
        // How late each insert's audio is against the transport: its strip's arrival
        // (compensation) and the inserts before it. Every insert hears the song position
        // that much earlier (`EffectUnit::late`: a synced LFO stays on the beat it shapes,
        // integration review); a watched Speculum dates its frames by it.
        let mut out = [0usize; crate::fx::speculum::MAX_SCOPES];
        let mut lates = std::mem::take(&mut self.lates);
        let mut follow = std::mem::take(&mut self.follow_lates);
        let (mut n, mut f) = (0usize, 0usize);
        // Every insert's lateness (its own wrap after a loop's), and the ones that follow
        // the song apart (their tempo steps, review 2).
        // r47:inserts - only distinct values are kept (ADR 0181): a chain of any length fits.
        let mut keep = |l: usize, follows: bool| {
            if l > 0 && n < lates.len() && !lates[..n].contains(&l) {
                lates[n] = l;
                n += 1;
            }
            if l > 0 && follows && f < follow.len() && !follow[..f].contains(&l) {
                follow[f] = l;
                f += 1;
            }
        };
        let scoped = self.scoped;
        let at = |id: EffectId| scoped.iter().position(|s| *s == Some(id));
        let nodes = self.nodes.clone();
        for slot in 0..MAX_STRIPS {
            if self.strip_ids[slot].is_none() {
                continue;
            }
            if let Some(mut st) = nodes.strip(slot) {
                // An insert bypassed hard for monitoring delays nothing (review 1).
                let StripSlot {
                    effects, ll_off, ..
                } = &mut *st;
                let latency = |i: usize, e: &crate::effects::EffectUnit| {
                    if ll_off[i] {
                        0
                    } else {
                        e.latency()
                    }
                };
                let own: usize = effects.iter().enumerate().map(|(i, e)| latency(i, e)).sum();
                let mut ahead = self.strip_post[slot].saturating_sub(own);
                for (i, e) in effects.iter_mut().enumerate() {
                    e.late = ahead;
                    keep(ahead, e.follows_song() || at(e.id).is_some());
                    if let Some(k) = at(e.id) {
                        out[k] = ahead;
                    }
                    ahead += latency(i, e);
                }
            }
        }
        let mut ahead = self.pdc.total.saturating_sub(self.master.latency());
        // r47:inserts - borrowed apart, never copied (it is as long as the room).
        let master::MasterChain {
            effects: master_fx,
            ll_off: master_off,
            ..
        } = &mut self.master;
        for (i, e) in master_fx.iter_mut().enumerate() {
            e.late = ahead;
            keep(ahead, e.follows_song() || at(e.id).is_some());
            if let Some(k) = at(e.id) {
                out[k] = ahead;
            }
            if !master_off[i] {
                ahead += e.latency();
            }
        }
        self.scoped_delay = out;
        // Distinct, ascending (in place: no allocation).
        self.late_n = distinct(&mut lates[..n]);
        self.follow_n = distinct(&mut follow[..f]);
        self.lates = lates;
        self.follow_lates = follow;
    }

    /// Plan compensation again when a latency moved without an edit — automation or a
    /// modulator switching an oversampling or a look-ahead (ADR 0056: a latency is a
    /// configuration's, and the configuration may move while the song plays). Called
    /// before each pass, after the pass's automation is applied.
    pub(super) fn replan_if_latency_moved(&mut self) {
        if self.latency_signature() != self.latency_sig {
            self.compensate();
        }
    }

    pub(super) fn dispose(&mut self, old: Arc<Snapshot>) {
        if let Err(rtrb::PushError::Full(EngineEvent::Garbage(old))) =
            self.tx.push(EngineEvent::Garbage(old))
        {
            if self.pending_garbage.len() < PENDING_GARBAGE {
                self.pending_garbage.push(old);
            } else {
                // Last resort: dropping here may free memory on the audio thread.
                self.stats.dropped_events += 1;
                drop(old);
            }
        }
    }

    /// A plan the processor no longer uses goes back to be freed on the UI thread.
    pub(super) fn dispose_plan(&mut self, old: Box<GraphPlan>) {
        if self.tx.push(EngineEvent::GarbagePlan(old)).is_err() {
            // Queue full: freed here. Extremely unlikely (the queue holds thousands).
            self.stats.dropped_events += 1;
        }
    }

    /// Swap `unit` in for the running unit with its id — a hosted plug-in restarted (ADR
    /// 0019) — keeping its place, bypass, mix and key; hand the old one back; plan delay
    /// compensation again, since the new one may report another latency.
    pub(super) fn replace_effect(&mut self, mut unit: Box<EffectUnit>) {
        let snapshot = self.snapshot.clone();
        if let Some(spec) = snapshot
            .as_ref()
            .and_then(|s| s.effect_slots().find(|e| e.id == unit.id).map(|e| &e.spec))
        {
            unit.configure(spec);
        }
        unit.set_song_key(snapshot.as_ref().and_then(|s| s.key)); // r41:contract
        let nodes = self.nodes.clone();
        for slot in 0..MAX_STRIPS {
            if self.strip_ids[slot].is_none() {
                continue;
            }
            let Some(mut st) = nodes.strip(slot) else {
                continue;
            };
            if let Some(i) = st.effects.iter().position(|e| e.id == unit.id) {
                let mut old = std::mem::replace(&mut st.effects[i], unit);
                drop(st);
                old.replaced = true;
                self.dispose_effect(old);
                self.auto_unit_swapped();
                self.compensate();
                return;
            }
        }
        if let Some(i) = self.master.effects.iter().position(|e| e.id == unit.id) {
            let mut old = std::mem::replace(&mut self.master.effects[i], unit);
            old.replaced = true;
            self.dispose_effect(old);
            self.auto_unit_swapped();
            self.compensate();
            return;
        }
        // Not in a chain yet: it waits with the new ones, in place of any waiting there.
        if let Some(p) = self.incoming_effects.iter().position(|e| e.id == unit.id) {
            let mut old = std::mem::replace(&mut self.incoming_effects[p], unit);
            old.replaced = true;
            self.dispose_effect(old);
        } else if self.incoming_effects.len() < MAX_PENDING_EFFECTS {
            self.incoming_effects.push(unit);
        } else {
            self.stats.dropped_events += 1;
            self.dispose_effect(unit);
        }
    }

    /// Where the song is now, for the units that follow it.
    pub(super) fn song_position(&self) -> crate::fx::SongPosition {
        song_position_of(&self.transport, &self.snapshot, self.sample_rate)
    }

    /// Give a slot the native unit its track now needs (`kind`), or none. A unit already of
    /// the right kind stays, so voices ring across snapshots; otherwise the one delivered
    /// for this track and kind is taken from the incoming list and the old one goes back.
    fn swap_native(&mut self, slot: usize, track: TrackId, kind: Option<UnitKind>) {
        let nodes = self.nodes.clone();
        let Some(mut s) = nodes.track(slot) else {
            return;
        };
        // r41:ids — one delivered for this track and kind goes in even where a unit of that
        // kind runs: the handle sends one only for a track it does not know, so it is newer
        // — after another project (whose track ids start again from 1) the unit running is
        // another song's.
        let incoming = kind.and_then(|k| {
            self.incoming_instruments
                .iter()
                .position(|u| u.track == track && u.kind == k)
                .map(|p| self.incoming_instruments.swap_remove(p))
        });
        let have = s.native.as_ref().map(|n| (n.track, n.kind));
        if incoming.is_none() && kind.is_some() && have == kind.map(|k| (track, k)) {
            return;
        }
        let old = match incoming {
            Some(u) => s.native.replace(u),
            None => s.native.take(),
        };
        // r45 fix-engine (review A-H4): a new unit knows no key-switch: the next note sends.
        s.tech_sent = crate::processor::track::TECH_UNSENT;
        s.inst_quiet = 0; // fx/final: another unit, its own silence
        drop(s);
        self.note_outs_again(slot); // r50:notes
        if let Some(old) = old {
            self.dispose_instrument(old);
        }
    }

    /// A unit in place of the one running for its track and kind (ADR 0028): swapped in
    /// now, keeping the slot; or, when no slot runs that track and kind, waiting with the
    /// new ones in place of any waiting there.
    pub(super) fn replace_instrument(&mut self, unit: Box<NativeUnit>) {
        let (track, kind) = (unit.track, unit.kind);
        let nodes = self.nodes.clone();
        if let Some(slot) = self.slot_for(track) {
            if let Some(mut s) = nodes.track(slot) {
                if s.native.as_ref().is_some_and(|n| n.kind == kind) {
                    let old = s.native.replace(unit);
                    // r45 fix-engine (A-H4): a restarted unit knows no key-switch.
                    s.tech_sent = crate::processor::track::TECH_UNSENT;
                    s.inst_quiet = 0; // fx/final
                                      // r42 fix-engine — the new unit plays the track's tuning at once (review
                                      // correctness 5): a restarted or moved plug-in starts at 12-TET.
                    let t = s.tuning;
                    s.set_tuning(&t);
                    drop(s);
                    self.note_outs_again(slot); // r50:notes
                    if let Some(old) = old {
                        self.dispose_instrument(old);
                    }
                    self.auto_unit_swapped();
                    self.compensate();
                    return;
                }
            }
        }
        let waiting = self
            .incoming_instruments
            .iter()
            .position(|u| u.track == track && u.kind == kind);
        if let Some(p) = waiting {
            let old = std::mem::replace(&mut self.incoming_instruments[p], unit);
            self.dispose_instrument(old);
        } else if self.incoming_instruments.len() < self.incoming_instruments.capacity() {
            self.incoming_instruments.push(unit);
        } else {
            self.stats.dropped_events += 1;
            self.dispose_instrument(unit);
        }
    }

    pub(super) fn dispose_instrument(&mut self, mut unit: Box<NativeUnit>) {
        // It will not be processed again: a hosted instrument stops processing here, on
        // the audio thread, before it leaves (ADR 0028).
        unit.unit.stop();
        if self.tx.push(EngineEvent::GarbageInstrument(unit)).is_err() {
            self.stats.dropped_events += 1;
        }
    }

    pub(super) fn dispose_effect(&mut self, mut unit: Box<EffectUnit>) {
        // It will not be processed again: a hosted plug-in stops processing here, on the
        // audio thread, before it leaves.
        unit.stop();
        if self.tx.push(EngineEvent::GarbageEffect(unit)).is_err() {
            // Queue full: the box is freed here. Extremely unlikely (queue holds 4096).
            self.stats.dropped_events += 1;
        }
    }

    /// An audition's sample goes back to the UI to be freed there. The queue holds
    /// thousands of events; were it full, the UI's own copy in its preview cache still
    /// keeps this from being the last reference.
    pub(super) fn give_back_preview(&mut self, s: Arc<cantus_core::SampleData>) {
        if self.tx.push(EngineEvent::GarbagePreview(s)).is_err() {
            self.stats.dropped_events += 1;
        }
    }

    pub(super) fn retry_garbage(&mut self) {
        while let Some(g) = self.pending_garbage.pop() {
            if let Err(rtrb::PushError::Full(EngineEvent::Garbage(g))) =
                self.tx.push(EngineEvent::Garbage(g))
            {
                self.pending_garbage.push(g);
                break;
            }
        }
    }

    /// Position each track's event cursor at the current playhead and reset the metronome.
    /// For a new snapshot under a playing transport: what already sounded stays behind.
    pub(super) fn reseek_events(&mut self) {
        let pos = self.transport.position_f64();
        self.reseek_events_from(pos, false);
    }

    /// r47:drummer — [`Self::reseek_events`] where a play starts (a start, a seek): a stroke
    /// written here that sounds a little before it — a flam's figure, a pulled hit — sounds at
    /// once (`TrackSnapshot::first_event_due_from`, ADR 0183).
    pub(super) fn reseek_events_to_play(&mut self) {
        let pos = self.transport.position_f64();
        self.reseek_events_from(pos, true);
    }

    /// [`Self::reseek_events`] from `pos` (ticks): after a loop's wrap, the loop's start —
    /// the playhead sits a fraction of a sample past it (the overshoot carried), and what
    /// lies exactly on the start is due now, on every pass (round 29: it was skipped).
    /// `starts` — a play starts here (a start, a seek, a wrap) — takes up the strokes written
    /// here that sound before it (r47:drummer).
    pub(super) fn reseek_events_from(&mut self, pos: f64, starts: bool) {
        let tick = cantus_core::Ticks(pos.ceil() as i64);
        if let Some(snap) = &self.snapshot {
            for (ti, t) in snap
                .tracks
                .iter()
                .enumerate()
                .take(self.track_to_slot.len())
            {
                let slot = self.track_to_slot[ti];
                if let Some(mut s) = self.nodes.track(slot) {
                    // r47:drummer — a start takes up what was written here and sounds early.
                    s.next_event = if starts {
                        t.first_event_due_from(tick)
                    } else {
                        t.first_event_at_or_after(tick)
                    };
                    // The controller lanes chase to where the playhead landed (ADR 0068).
                    s.next_control = t.first_control_at_or_after(tick);
                    // r33:mpe — per-note expression from here (ADR 0080)
                    s.next_expr = crate::inst::expr_play::first_at_or_after(&t.expr, tick);
                    // Only while playing: stopped, a seek or an edit sends the instrument
                    // nothing (a held pedal or a bend would sound under the keyboard).
                    if self.transport.is_playing() {
                        let mut ears = self.ears_played(slot); // r50:notes
                        let at = self.note_at;
                        super::track_controls::chase(&mut s, t, &mut |c, v| ears.control(at, c, v));
                    }
                }
            }
            self.next_beat_tick = if snap.tempo.is_one_metre() {
                let beat = snap.time_signature.ticks_per_beat().0 as f64;
                (pos / beat).ceil() * beat
            } else {
                // Through every metre change (ADR 0060): the first beat line from here.
                snap.tempo.next_beat(pos).0
            };
        }
        self.auto_reseek();
    }

    /// fx/final — playback starts from stop (or a sync start): every track's Firmus that
    /// sounds no voice takes its settings at once (`Firmus::snap`), as its next idle block
    /// would have — and as an offline render's synth, new, takes its first ones — and every
    /// native instrument that sounds none snaps (`InstrumentUnit::snap_idle`). Without it
    /// the start depended on whether a block ran between the last snapshot and `Play`, and a
    /// slot that kept its track id across a song replaced (another song's track 1 in it)
    /// still held the old track's settings: the first note glided from them (`lenis_e2e`:
    /// Firmus's cutoff and level 20 ms, the live master 8.9e-2 off the render, Lenis's 80 ms
    /// release carrying it for 0.7 s; a kept Bass, Electric piano, Organ, Chorda or
    /// Tympanum the same — `render_from_bar`). A unit playing a live note keeps its glide.
    /// No allocation.
    ///
    /// And a native unit with no voice whose output has been exact zero for
    /// [`QUIET_FOR_A_NEW_START_S`] (`TrackSlot::inst_quiet`) is reset first — as new, as a
    /// render's unit starts: a kept unit run stopped on another song carried its free-running
    /// state into the start (Analog 3.7e-1, Electric piano 6.1e-4, Organ 1.5e-4, Chorda
    /// 4.3e-6). The second of silence is longer than any line inside an instrument (Aula's
    /// 500 ms pre-delay, Tympanum's 50 ms outputs), so no tail is ever cut.
    pub(super) fn snap_idle_synths(&mut self) {
        for slot in 0..MAX_TRACKS {
            if self.track_ids[slot].is_some() {
                if let Some(mut s) = self.nodes.track(slot) {
                    if s.synth.active_voices() == 0 {
                        s.synth.snap();
                    }
                    let quiet = s.inst_quiet >= QUIET_FOR_A_NEW_START_S * self.sample_rate as u64;
                    if let Some(n) = s.native.as_mut() {
                        // Silent this long, no voice, a native unit: as new, its
                        // free-running state (drift, LFOs, tremolo, rotors, scanner) where a
                        // render's new unit starts it — nothing rings to cut. A hosted
                        // plug-in is left alone (its reset is the plug-in's).
                        if quiet
                            && matches!(n.kind, UnitKind::Native(_))
                            && n.unit.active_voices() == 0
                        {
                            n.unit.reset();
                        }
                        n.unit.snap_idle();
                    }
                }
            }
        }
    }

    pub(super) fn release_all(&mut self) {
        self.auto_live_release();
        for slot in 0..MAX_TRACKS {
            if self.track_ids[slot].is_some() {
                if let Some(mut s) = self.nodes.track(slot) {
                    s.all_notes_off();
                }
            }
        }
        self.clear_feeds(); // r50:notes — every track let go just now
                            // The clips' controller lanes back to rest (ADR 0068): a stop leaves no bend held. Only
                            // from playing (a stop, a wrap, a seek while it plays): stopped, a seek sends nothing.
        let from_playing = self.transport.is_playing() || self.was_playing;
        if let (true, Some(snap)) = (from_playing, &self.snapshot) {
            for (ti, t) in snap
                .tracks
                .iter()
                .enumerate()
                .take(self.track_to_slot.len())
            {
                if t.control_kinds.is_empty() {
                    continue;
                }
                let slot = self.track_to_slot[ti];
                if let Some(mut s) = self.nodes.track(slot) {
                    let mut ears = self.ears(slot); // r50:notes
                    let at = self.note_at;
                    super::track_controls::rest(&mut s, t, &mut |c, v| ears.control(at, c, v));
                }
            }
        }
        // And every effect listening to a track hears its notes stop (ADR 0022).
        let listened = self.listened;
        for (track, on) in listened.iter().enumerate() {
            if *on {
                self.notes_to_fx(track, self.note_at, crate::fx::FxNote::AllOff);
            }
        }
    }
}

/// Sort `v` and keep each value once at its front, in place (no allocation): how many.
/// r46:input-well — a strip's offset of `ms` in frames at `rate`, to the nearest frame
/// (ADR 0176 §4).
pub(crate) fn strip_offset_frames(ms: f32, rate: f64) -> i64 {
    if !ms.is_finite() {
        return 0;
    }
    let ms = f64::from(ms.clamp(
        -cantus_core::STRIP_DELAY_MAX_MS,
        cantus_core::STRIP_DELAY_MAX_MS,
    ));
    (ms * rate / 1000.0).round() as i64
}

/// r46:input-well — how much earlier a strip with offset `f` frames plays (0 when later).
pub(super) fn early(f: i64) -> usize {
    if f < 0 {
        f.unsigned_abs() as usize
    } else {
        0
    }
}

/// r46:input-well — how much later a strip with offset `f` frames plays (0 when earlier).
pub(super) fn later(f: i64) -> usize {
    if f > 0 {
        f as usize
    } else {
        0
    }
}

fn distinct(v: &mut [usize]) -> usize {
    v.sort_unstable();
    let mut d = 0;
    for i in 0..v.len() {
        if d == 0 || v[i] != v[d - 1] {
            v[d] = v[i];
            d += 1;
        }
    }
    d
}

impl Processor {
    /// Every kind of controller `old` drove on a track that the snapshot now installed no
    /// longer drives there, put back to rest (ADR 0068). Allocation-free.
    pub(super) fn rest_dropped_controls(&mut self, old: &Snapshot) {
        let Some(new) = self.snapshot.clone() else {
            return;
        };
        for t in old.tracks.iter().filter(|t| !t.control_kinds.is_empty()) {
            let now = new.tracks.iter().find(|n| n.id == t.id);
            let Some(slot) = self.slot_for(t.id) else {
                continue;
            };
            let Some(mut s) = self.nodes.track(slot) else {
                continue;
            };
            for &kind in &t.control_kinds {
                if now.is_some_and(|n| n.control_kinds.contains(&kind)) {
                    continue;
                }
                let (c, v) = super::track_controls::controller_of(kind, t.rest_of(kind)); // r47:drummer
                s.controller(c, v);
                self.ears_played(slot).control(self.note_at, c, v); // r50:notes
            }
        }
    }

    /// The controller lanes chased to where the playhead is (a start).
    pub(super) fn chase_controls(&mut self) {
        let Some(snap) = self.snapshot.clone() else {
            return;
        };
        for (ti, t) in snap
            .tracks
            .iter()
            .enumerate()
            .take(self.track_to_slot.len())
        {
            if t.control_kinds.is_empty() {
                continue;
            }
            let slot = self.track_to_slot[ti];
            if let Some(mut s) = self.nodes.track(slot) {
                let mut ears = self.ears_played(slot); // r50:notes
                let at = self.note_at;
                super::track_controls::chase(&mut s, t, &mut |c, v| ears.control(at, c, v));
            }
        }
    }
}

/// r45:roll — the same map, or both none. r45 fix-engine (review A-M1): the same by what
/// it says, not only by pointer — every compile makes a new `Arc`. Compares two small
/// `Vec`s in place: no allocation.
fn opt_map_eq<T: PartialEq>(a: &Option<std::sync::Arc<T>>, b: &Option<std::sync::Arc<T>>) -> bool {
    match (a, b) {
        (Some(a), Some(b)) => std::sync::Arc::ptr_eq(a, b) || **a == **b,
        (None, None) => true,
        _ => false,
    }
}
