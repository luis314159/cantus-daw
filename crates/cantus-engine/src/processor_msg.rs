//! The control phase's messages: from the UI (`EngineMessage`), from MIDI, and the live
//! notes they play — and the notes on their way to the effects that hear a track
//! (ADR 0022, `graph::notes`). Everything here runs on the callback between passes, so
//! every node's cell is free to borrow.

use super::track_controls::lane_of;
use super::*;
use crate::graph::feed::{What, BOTH, PLAYED, WRITTEN}; // r50:notes

// Live MPE (round 33, ADR 0080): a child of this module, so it plays live keys the way it does. // r33:mpe
#[path = "inst/mpe_live.rs"] // r33:mpe
pub(super) mod mpe_live; // r33:mpe

impl Processor {
    pub(super) fn drain_messages(&mut self) {
        self.drain_retired(); // fx3:tabula
                              // A snapshot waits for the control grid: what came after it waits with it.
        if self.deferred.is_some() {
            return;
        }
        for _ in 0..MAX_MESSAGES_PER_BLOCK {
            let Ok(msg) = self.rx.pop() else { break };
            match msg {
                // While playing, on the automation's grid only (ADR 0076 §7).
                EngineMessage::SetSnapshot(snapshot) if self.defer_install() => {
                    self.deferred = Some((snapshot, None));
                    break;
                }
                EngineMessage::SetSnapshotPlanned(snapshot, plan) if self.defer_install() => {
                    self.deferred = Some((snapshot, Some(plan)));
                    break;
                }
                EngineMessage::SetSnapshot(snapshot) => self.install_snapshot(snapshot, None),
                EngineMessage::SetSnapshotPlanned(snapshot, plan) => {
                    self.install_snapshot(snapshot, Some(plan))
                }
                EngineMessage::Automation(rt) => self.auto_arrived(rt),
                EngineMessage::SetExternalTuning(ext) => self.external_tuning = ext, // r42:tuning
                // The session view (ADR 0076 §7): its presses go to the conductor beside the
                // engine handle (`EngineHandle::send`), never here; one that does is nothing.
                EngineMessage::Session(_) => {}
                EngineMessage::AddEffect(unit) => {
                    if self.incoming_effects.len() < MAX_PENDING_EFFECTS {
                        self.incoming_effects.push(unit);
                    } else {
                        self.stats.dropped_events += 1;
                        let _ = self.tx.push(EngineEvent::GarbageEffect(unit));
                    }
                }
                EngineMessage::ReplaceEffect(unit) => self.replace_effect(unit),
                // fx3:contract — Tabula's pedals (ADR 0131).
                EngineMessage::AddPedal {
                    effect,
                    pedal,
                    unit,
                } => self.adopt_pedal(effect, pedal, unit),
                EngineMessage::SetAnalysedPedal(p) => self.analysed_pedal = p,
                EngineMessage::AddInstrument(unit) => {
                    if self.incoming_instruments.len() < self.incoming_instruments.capacity() {
                        self.incoming_instruments.push(unit);
                    } else {
                        self.stats.dropped_events += 1;
                        self.dispose_instrument(unit);
                    }
                }
                EngineMessage::ReplaceInstrument(unit) => self.replace_instrument(unit),
                EngineMessage::AddPart(part) => self.part_arrived(part),
                EngineMessage::Cells(cells) => self.cells_arrived(cells),
                EngineMessage::ChainRoom(room) => self.chain_arrived(room), // r47:inserts
                // ADR 0107: a ring made the first time its scope is watched. The cell had
                // none (each index is sent once), so nothing is freed here.
                EngineMessage::ScopeRing { index, ring } => {
                    match self.nodes.scopes.get(index).map(|c| c.try_borrow_mut()) {
                        Some(Some(mut tap)) if tap.ring.is_none() => tap.ring = Some(ring),
                        _ => self.nodes.conflict(),
                    }
                }
                EngineMessage::SetInstrumentProbe(track) => {
                    self.probed = track;
                    self.meters.inst = [0.0; crate::inst::TELEMETRY_LEN];
                    if let Some(mut p) = self.nodes.probe.try_borrow_mut() {
                        *p = None;
                    }
                }
                EngineMessage::Play => {
                    if !self.transport.is_playing() {
                        self.reseek_events_to_play(); // r47:drummer
                        self.auto_jumped(); // fx/final: a start snaps what lanes drive
                        self.snap_idle_synths(); // fx/final: and an idle Firmus's glides
                        self.transport.play();
                        // The lanes chased now it plays (ADR 0068).
                        self.chase_controls();
                        self.played = 0;
                    }
                }
                EngineMessage::Stop => {
                    self.transport.stop();
                    self.sync_stop_pressed(); // r33:sync
                }
                EngineMessage::Seek(tick) => {
                    self.release_all();
                    self.transport.seek(tick);
                    self.lap_from = 0; // r50:notes
                    self.reseek_events_to_play(); // r47:drummer
                    self.auto_jumped(); // fx/final
                    self.played = 0;
                }
                // r34:listen — a pre-roll on a whole sample (ADR 0083).
                EngineMessage::SeekFrac(tick) => {
                    self.release_all();
                    self.transport.seek_f64(tick);
                    self.lap_from = 0; // r50:notes
                    self.reseek_events_to_play(); // r47:drummer
                    self.auto_jumped(); // fx/final
                    self.played = 0;
                }
                EngineMessage::NoteOn {
                    track,
                    pitch,
                    velocity,
                } => self.live_note(track, pitch, velocity.max(1), 0),
                EngineMessage::NoteOff { track, pitch } => self.live_note(track, pitch, 0, 0),
                EngineMessage::Midi(ev) => self.midi(ev),
                EngineMessage::SetLiveTrack(t) => self.live_track = t,
                EngineMessage::SetLiveEcho(tracks) => self.set_live_echo(tracks),
                EngineMessage::SetMpe(zones) => self.set_mpe(zones), // r33:mpe
                EngineMessage::StartPing(job) => self.ping_start(job), // r36:external
                EngineMessage::SetRecording(on) => self.set_recording(on), // r50:notes
                EngineMessage::SetLowLatency(limit) => self.set_low_latency(limit),
                EngineMessage::SetAnalyser(id) => self.analysed = id,
                EngineMessage::SetHearKey(id) => self.hear_key = id, // r40:pads
                EngineMessage::WatchScopes(ids) => {
                    // A ring whose watch changed (released, or given to another — or the
                    // same Speculum watched again) starts afresh: nothing of an earlier
                    // watch's chunk or losses goes into the new one (review 2).
                    for (i, (old, new)) in self.scoped.iter().zip(ids.iter()).enumerate() {
                        if old == new {
                            continue;
                        }
                        match self.nodes.scopes[i].try_borrow_mut() {
                            Some(mut tap) => {
                                tap.owner = None;
                                tap.pending = crate::fx::speculum::ScopeChunk::EMPTY;
                                tap.lost = 0;
                            }
                            None => self.nodes.conflict(),
                        }
                    }
                    self.scoped = ids;
                    self.scope_delays();
                }
                EngineMessage::SetCapture(target) => {
                    self.capture_target = target;
                    self.resolve_capture();
                    // A strip's take is delayed to the master's time: its line.
                    self.compensate();
                }
                EngineMessage::Panic => self.panic(),
                EngineMessage::PdcLines(mut lines) => {
                    self.pdc.supply(&mut lines);
                    self.edges_for_lines();
                    if self.tx.push(EngineEvent::GarbageLines(lines)).is_err() {
                        // Queue full: freed here. Extremely unlikely (queue holds 4096).
                        self.stats.dropped_events += 1;
                    }
                    self.compensate();
                }
                EngineMessage::EffectMemory {
                    effect,
                    pedal,
                    memory,
                } => {
                    self.supply_effect(effect, pedal, memory);
                }
                EngineMessage::AttachRecorder(rings) => {
                    self.live.new_pass();
                    if let Some(old) = self.record_rings.replace(rings) {
                        let _ = self.tx.push(EngineEvent::GarbageRecorder(old));
                    }
                }
                EngineMessage::DetachRecorder => {
                    self.flush_record_gaps();
                    if let Some(old) = self.record_rings.take() {
                        let _ = self.tx.push(EngineEvent::GarbageRecorder(old));
                    }
                }
                EngineMessage::SetDeviceRoundTrip(frames) => {
                    self.live.round_trip = frames;
                }
                EngineMessage::SetRecordStart(at) => {
                    let was = self.click_on();
                    self.live.record_start = at.map(|t| t.0 as f64);
                    // A count-in clicks with the switch off: its click needs its line.
                    if self.click_on() != was {
                        self.compensate();
                    }
                }
                EngineMessage::Preview(Some((sample, gain))) => {
                    if let Some(old) = self.preview.start(sample, gain) {
                        self.give_back_preview(old);
                    }
                }
                EngineMessage::Preview(None) => self.preview.stop(),
                EngineMessage::PreviewGain(gain) => self.preview.set_gain(gain), // r39:fixes
            }
        }
    }

    /// Every note on its way to an effect is forgotten, and every unit is reset.
    fn panic(&mut self) {
        let nodes = self.nodes.clone();
        for i in 0..self.listener_count {
            if let Some(mut l) = nodes.listener(i) {
                if let Some(ob) = nodes.read(&nodes.tracks[l.track].outbox) {
                    l.cursor = ob.written();
                }
            }
        }
        for slot in 0..MAX_TRACKS {
            if let Some(mut s) = nodes.track(slot) {
                s.reset();
            }
        }
        self.clear_feeds(); // r50:notes
        for slot in 0..MAX_STRIPS {
            if let Some(mut st) = nodes.strip(slot) {
                for e in &mut st.effects {
                    e.reset();
                }
            }
        }
        for e in self.master_units() {
            e.reset();
        }
    }

    /// Hand memory built on the UI thread to the effect that asked for it. The effect may
    /// switch paths now (a linear-phase EQ), so its latency may change: compensation is
    /// planned again. Whatever it hands back goes back to be freed.
    fn supply_effect(
        &mut self,
        effect: cantus_core::EffectId,
        pedal: Option<cantus_core::fx::tabula::PedalId>,
        memory: crate::effects::EffectMemory,
    ) {
        let nodes = self.nodes.clone();
        let mut memory = Some(memory);
        let mut back = [None, None];
        let mut busy = false;
        // What the unit let go of first (fix-a, A-M3: a Delay takes a new line only with
        // its old one given back), then the memory.
        // fx3:contract — memory for one of a board's pedals goes to that pedal.
        let mut give = |u: &mut EffectUnit, m: crate::effects::EffectMemory| {
            let u = match pedal {
                None => u,
                Some(p) => match u.pedal_mut(p) {
                    Some(k) => k,
                    None => {
                        back[1] = Some(m);
                        return;
                    }
                },
            };
            back[0] = u.take_spent();
            back[1] = u.supply(m);
            busy = u.busy();
        };
        for slot in 0..MAX_STRIPS {
            if self.strip_ids[slot].is_none() {
                continue;
            }
            if let Some(mut st) = nodes.strip(slot) {
                if let Some(u) = st.effects.iter_mut().find(|e| e.id == effect) {
                    if let Some(m) = memory.take() {
                        give(u, m);
                    }
                    break;
                }
            }
        }
        if let Some(m) = memory.take() {
            let unit = self
                .master
                .effects
                .iter_mut()
                .chain(self.incoming_effects.iter_mut())
                .find(|e| e.id == effect);
            match unit {
                Some(u) => give(u, m),
                None => back[1] = Some(m),
            }
        }
        self.fx_busy |= busy;
        for back in back.into_iter().flatten() {
            if self.tx.push(EngineEvent::GarbageMemory(back)).is_err() {
                // Queue full: freed here. Extremely unlikely (queue holds 4096).
                self.stats.dropped_events += 1;
            }
        }
        self.compensate();
        self.request_memory();
    }

    /// fix-a (A-M3): while an effect moves memory in (a Delay's history into its new line,
    /// a stretch per pass), what it lets go of is sent back to be freed after each block —
    /// only while one is busy (a loop over the strips then, nothing otherwise). What finds
    /// the queue full waits in the unit for the next block.
    pub(super) fn sweep_spent(&mut self) {
        if !self.fx_busy {
            return;
        }
        let nodes = self.nodes.clone();
        let mut busy = false;
        let mut sweep = |e: &mut EffectUnit, tx: &mut Producer<EngineEvent>| {
            if tx.slots() > 0 {
                if let Some(m) = e.take_spent() {
                    let _ = tx.push(EngineEvent::GarbageMemory(m));
                }
            }
            busy |= e.busy();
        };
        for slot in 0..MAX_STRIPS {
            if self.strip_ids[slot].is_none() {
                continue;
            }
            if let Some(mut st) = nodes.strip(slot) {
                for e in st.effects.iter_mut() {
                    sweep(e, &mut self.tx);
                }
            }
        }
        for e in self.master.effects.iter_mut() {
            sweep(e, &mut self.tx);
        }
        self.fx_busy = busy;
    }

    /// fx3:contract — a pedal for a board the engine runs (`EngineMessage::AddPedal`): the
    /// board adopts it, or it goes back to be dropped (no such board, no room).
    fn adopt_pedal(
        &mut self,
        effect: cantus_core::EffectId,
        pedal: cantus_core::fx::tabula::PedalId,
        unit: Box<EffectUnit>,
    ) {
        let nodes = self.nodes.clone();
        let mut unit = Some(unit);
        let mut back = None;
        for slot in 0..MAX_STRIPS {
            if self.strip_ids[slot].is_none() {
                continue;
            }
            if let Some(mut st) = nodes.strip(slot) {
                if let Some(u) = st.effects.iter_mut().find(|e| e.id == effect) {
                    back = unit.take().and_then(|k| u.adopt(pedal, k));
                    break;
                }
            }
        }
        if let Some(k) = unit.take() {
            let host = self
                .master
                .effects
                .iter_mut()
                .chain(self.incoming_effects.iter_mut())
                .find(|e| e.id == effect);
            back = match host {
                Some(u) => u.adopt(pedal, k),
                None => Some(k),
            };
        }
        if let Some(back) = back {
            if self.tx.push(EngineEvent::GarbageEffect(back)).is_err() {
                self.stats.dropped_events += 1;
            }
        }
    }

    /// Ask the UI thread for memory any effect's settings need and it has not got (ADR
    /// 0022). Each need is asked for once; the effect runs its previous path meanwhile.
    pub(super) fn request_memory(&mut self) {
        let nodes = self.nodes.clone();
        let ask = |e: &mut Box<EffectUnit>, tx: &mut Producer<EngineEvent>| ask_memory(e, tx);
        self.boards.clear(); // fx3:tabula — where the boards are, for `drain_retired`
        for slot in 0..MAX_STRIPS {
            if self.strip_ids[slot].is_none() {
                continue;
            }
            if let Some(mut st) = nodes.strip(slot) {
                for e in st.effects.iter_mut() {
                    ask(e, &mut self.tx);
                    if e.kind == cantus_core::EffectKind::Board {
                        self.boards.push(slot, e.id); // fx3:tabula
                    }
                }
            }
        }
        for e in self.master.effects.iter_mut() {
            ask(e, &mut self.tx);
            if e.kind == cantus_core::EffectKind::Board {
                self.boards.push(usize::MAX, e.id); // fx3:tabula
            }
        }
    }

    /// fx3:tabula — the pedals the boards have let go (faded out, `FxUnit::take_retired`),
    /// handed back to be dropped off the audio thread. Each block; nothing to do without a
    /// board.
    pub(super) fn drain_retired(&mut self) {
        let nodes = self.nodes.clone();
        for i in 0..self.boards.len() {
            let (slot, id) = self.boards.at(i);
            // Only as many as the queue has room for: the rest wait in the board.
            let give = |e: &mut EffectUnit, tx: &mut Producer<EngineEvent>, lost: &mut u64| {
                while tx.slots() > 0 {
                    let Some(u) = e.take_retired() else { break };
                    if tx.push(EngineEvent::GarbageEffect(u)).is_err() {
                        *lost += 1;
                    }
                }
            };
            let mut lost = 0;
            if slot == usize::MAX {
                if let Some(e) = self.master.effects.iter_mut().find(|e| e.id == id) {
                    give(e, &mut self.tx, &mut lost);
                }
            } else if let Some(mut st) = nodes.strip(slot) {
                if let Some(e) = st.effects.iter_mut().find(|e| e.id == id) {
                    give(e, &mut self.tx, &mut lost);
                }
            }
            self.stats.dropped_events += lost;
        }
    }

    pub(super) fn drain_midi(&mut self) {
        self.resay_live_choices(); // r45 fix-engine (review E5)
        for _ in 0..MAX_MIDI_PER_BLOCK {
            let Ok(ev) = self.midi_rx.pop() else { break };
            self.midi(ev);
        }
    }

    fn midi(&mut self, ev: MidiEvent) {
        // r33:mpe — an MPE port's member channels (ADR 0080)
        if self.mpe_midi(ev) {
            return;
        }
        let Some(track) = self.live_track else { return };
        // r45:roll-views — the live pedal chooses a technique, never reaches an instrument.
        if ev.status & 0xF0 == 0xB0 && self.live_zone_pedal(track, ev.data1, ev.data2) {
            // r45 fix-engine (E2): an echo whose own pedal it is holds it too.
            for e in self.live_echo.into_iter().flatten().filter(|e| *e != track) {
                self.live_echo_pedal(e, ev.data1, ev.data2);
            }
            return; // r45:roll-views
        }
        match ev.status & 0xF0 {
            0x90 if ev.data2 > 0 => self.live_note(track, ev.data1, ev.data2, 0),
            // A note-off's second byte is its release velocity (ADR 0068); a note-on at 0 has none.
            0x80 => self.live_note(track, ev.data1, 0, ev.data2 & 0x7F),
            0x90 => self.live_note(track, ev.data1, 0, 0),
            0xB0 if ev.data1 == 123 || ev.data1 == 120 => {
                for t in self.live_targets(track) {
                    if let Some(slot) = t.and_then(|t| self.slot_for(t)) {
                        self.let_go(slot);
                    }
                }
            }
            // Round 29 (ADR 0062): what was parsed and dropped before — key pressure to the
            // key's live note, program changes to the instrument.
            0xA0 => {
                let v = f32::from(ev.data2) / 127.0;
                for t in self.live_targets(track) {
                    if let Some(slot) = t.and_then(|t| self.slot_for(t)) {
                        if let Some(mut s) = self.nodes.track(slot) {
                            s.expression_live(ev.data1, crate::inst::NoteExpression::Pressure, v);
                        }
                        // r50:notes
                        let what = What::Expr {
                            tag: native_id(ev.data1, LIVE_TAG),
                            e: crate::inst::NoteExpression::Pressure,
                            v,
                        };
                        self.tell_feed(slot, what);
                    }
                }
            }
            0xC0 => {
                for t in self.live_targets(track) {
                    if let Some(slot) = t.and_then(|t| self.slot_for(t)) {
                        if let Some(mut s) = self.nodes.track(slot) {
                            s.program(ev.data1 & 0x7F);
                        }
                        self.tell_feed(slot, What::Program(ev.data1 & 0x7F)); // r50:notes
                    }
                }
            }
            0xB0 | 0xD0 | 0xE0 => {
                if let Some((c, v)) = controller_of(&ev) {
                    for t in self.live_targets(track) {
                        // r45 fix-engine (E2): an echo's own pedal chooses there.
                        if ev.status & 0xF0 == 0xB0
                            && t.is_some_and(|t| {
                                t != track && self.live_echo_pedal(t, ev.data1, ev.data2)
                            })
                        {
                            continue;
                        }
                        // r47:drummer (ADR 0183) — a kit's hi-hat pedal as it hears it.
                        let (c, v) = self.live_hat(t, &ev).unwrap_or((c, v));
                        if let Some(slot) = t.and_then(|t| self.slot_for(t)) {
                            if let Some(mut s) = self.nodes.track(slot) {
                                s.controller(c, v);
                            }
                            self.tell_feed(slot, What::Control(c, v)); // r50:notes
                        }
                    }
                }
                // Recorded into the take's lanes where it was heard (ADR 0068).
                if let Some((kind, value)) = lane_of(&ev) {
                    if self.recording && self.transport.is_playing() {
                        let _ = self.tx.push(EngineEvent::ControlInput(ControlInput {
                            track,
                            tick: self.heard_position(),
                            kind,
                            value,
                        }));
                    }
                }
            }
            _ => {}
        }
    }

    /// r47:drummer (ADR 0183) — a CC played live into `track`, when it is its kit's hi-hat
    /// pedal on another scale: the controller and value the kit hears (live = recorded,
    /// `TrackSnapshot::live_controller`). Read in place: no allocation.
    fn live_hat(
        &self,
        track: Option<TrackId>,
        ev: &MidiEvent,
    ) -> Option<(crate::inst::Controller, f32)> {
        if ev.status & 0xF0 != 0xB0 {
            return None;
        }
        let t = self
            .snapshot
            .as_ref()?
            .tracks
            .iter()
            .find(|s| Some(s.id) == track)?;
        let (cc, v) = t.live_controller(ev.data1, f32::from(ev.data2 & 0x7F) / 127.0)?;
        Some(super::track_controls::controller_of(
            cantus_core::LaneKind::Cc(cc),
            v,
        ))
    }

    /// The live track and the tracks echoing it (each once), as a fixed array — but for a
    /// track that takes the notes of another of them (ADR 0191): it hears the keys from that
    /// one, and would play them twice.
    pub(super) fn live_targets(
        &self,
        track: TrackId,
    ) -> [Option<TrackId>; crate::messages::MAX_LIVE_ECHO + 1] {
        let mut out = [None; crate::messages::MAX_LIVE_ECHO + 1];
        out[0] = Some(track);
        for (o, e) in out[1..].iter_mut().zip(self.live_echo) {
            *o = e.filter(|e| *e != track);
        }
        if self.any_follow {
            let slots = out.map(|t| t.and_then(|t| self.slot_for(t)));
            for (o, slot) in out.iter_mut().zip(slots) {
                if slot.is_some_and(|s| self.hears_one_of(s, &slots)) {
                    *o = None; // r50:notes
                }
            }
        }
        out
    }

    /// New echo tracks: a track that stops echoing lets go of what it was playing.
    fn set_live_echo(&mut self, tracks: [Option<TrackId>; crate::messages::MAX_LIVE_ECHO]) {
        for old in self.live_echo {
            if let Some(t) = old.filter(|t| !tracks.contains(&Some(*t))) {
                if let Some(slot) = self.slot_for(t) {
                    self.let_go(slot);
                }
            }
        }
        self.live_echo = tracks;
    }

    /// Play (velocity > 0) or release a live note and, while recording, report it.
    /// `release` is a note-off's release velocity (0 none given, ADR 0068).
    fn live_note(&mut self, track: TrackId, pitch: u8, velocity: u8, release: u8) {
        // r45:roll-views — a key of the live zone chooses a technique and never sounds.
        let chose = self.live_zone_key(track, pitch, velocity);
        // The echo tracks play it too (heard, not reported: the UI records the live
        // track's notes into every armed track itself). r45 fix-engine (review E2): each
        // with its **own** zone's choice — a key of its zone chooses there and never sounds
        // there; the live track's choice is its own (a technique id means another thing on
        // another track's map).
        let targets = self.live_targets(track); // r50:notes — not one another already gives them
        for e in targets[1..].iter().copied().flatten() {
            if self.live_echo_key(e, pitch, velocity) || chose {
                continue;
            }
            let Some(slot) = self.slot_for(e) else {
                continue;
            };
            self.live_tech_now = (velocity > 0).then(|| self.live_note_tech(e)).flatten();
            self.sound_live(slot, pitch, velocity, release);
        }
        if chose {
            self.live_tech_now = None;
            return;
        }
        // r45:roll-views — the technique the zone and the pedal chose (ADR 0172).
        self.live_tech_now = (velocity > 0).then(|| self.live_note_tech(track)).flatten();
        let Some(slot) = self.slot_for(track) else {
            self.live_tech_now = None; // r45:roll-views
            return;
        };
        if targets[0].is_some() {
            self.sound_live(slot, pitch, velocity, release);
        }
        self.live_tech_now = None; // r45:roll-views
        if self.recording && self.transport.is_playing() {
            // Where the player heard it: the output lags the engine by its latency.
            let _ = self.tx.push(EngineEvent::NoteInput(NoteInput {
                track,
                tick: self.heard_position(),
                pitch,
                velocity,
                release,
            }));
        }
    }

    /// Play or release a live note on one slot, and tell the effects listening to it.
    fn sound_live(&mut self, slot: usize, pitch: u8, velocity: u8, release: u8) {
        // Modulators hearing the track: envelopes open, LFOs retrigger (ADR 0057).
        self.live_gate(slot, velocity > 0); // r50:notes — and the tracks that take its notes
                                            // Through its note effects (ADR 0069): what they sound at once is played and heard
                                            // now; an arpeggio's first step plays at the block's first sample, in the track's
                                            // pass, once every key of this block is in.
        let tech = if velocity > 0 {
            self.live_tech_now
        } else {
            None
        }; // r45:roll-views
        let mut heard = [crate::fx::FxNote::AllOff; 64];
        let mut n_heard = 0usize;
        let mut through = false;
        let m = crate::notefx::Msg {
            on: velocity > 0,
            pitch,
            velocity,
            release,
            tag: LIVE_TAG,
            ordinal: 0,
            live: true,
            tech,       // r45:roll-views — the live zone's choice (none without one)
            step: None, // r48:motor
        };
        let now = crate::notefx::play::now_live(&self.transport, self.clock);
        let nodes = self.nodes.clone();
        let mut ears = self.ears(slot); // r50:notes — the tracks that take its notes
        if let Some(mut s) = nodes.track(slot) {
            if s.fx_active() {
                through = true;
                self.feed_live(&mut ears, now.pos, WRITTEN, &m, 0);
                let lost = s.fx_play(
                    now,
                    Some((now, m)),
                    |_| false,
                    0,
                    |pos, _, m| {
                        self.feed_live(&mut ears, pos, PLAYED, m, 0);
                        if n_heard < heard.len() {
                            heard[n_heard] = crate::notefx::play::fx_note(m);
                            n_heard += 1;
                        }
                    },
                );
                nodes
                    .dropped
                    .fetch_add(lost, std::sync::atomic::Ordering::Relaxed);
            } else {
                if velocity > 0 {
                    s.live_note_on(pitch, velocity, LIVE_TAG, tech); // r45 fix-engine (A-M2)
                } else {
                    s.note_off(pitch, LIVE_TAG, release);
                }
                self.feed_live(&mut ears, now.pos, BOTH, &m, 0);
            }
        }
        drop(ears);
        if self.listened[slot] {
            if through {
                for note in heard.into_iter().take(n_heard) {
                    self.notes_to_fx(slot, self.note_at, note);
                }
                return;
            }
            let note = if velocity > 0 {
                crate::fx::FxNote::On { pitch, velocity }
            } else {
                crate::fx::FxNote::Off { pitch }
            };
            self.notes_to_fx(slot, self.note_at, note);
        }
    }

    /// Send a note a track played, at absolute sample `at`, to every effect listening to
    /// it: into the track's outbox, where each listener takes it when the audio reaching
    /// its slot gets there (ADR 0022, `graph::notes`). Allocation-free; a full outbox drops
    /// the note and counts it.
    pub(super) fn notes_to_fx(&mut self, track: usize, at: u64, note: crate::fx::FxNote) {
        let pushed = match self.nodes.tracks[track].outbox.try_borrow_mut() {
            Some(mut ob) => ob.push(at, note),
            None => {
                self.nodes.conflict();
                false
            }
        };
        if !pushed {
            self.stats.dropped_events += 1;
        }
    }

    /// The end of a block: what is past due and was not delivered (its effect did not
    /// run) is dropped, and each outbox learns how far its slowest listener has read.
    pub(super) fn prune_notes(&mut self) {
        let now = self.clock;
        let nodes = &*self.nodes;
        let mut floor = [u64::MAX; MAX_TRACKS];
        for i in 0..self.listener_count {
            if let Some(mut l) = nodes.listener(i) {
                if let Some(ob) = nodes.read(&nodes.tracks[l.track].outbox) {
                    l.prune(&ob, now);
                }
                floor[l.track] = floor[l.track].min(l.cursor);
            }
        }
        for (slot, f) in floor.iter().enumerate() {
            if self.listened[slot] {
                if let Some(mut s) = nodes.tracks[slot].outbox.try_borrow_mut() {
                    let w = s.written();
                    s.set_floor(if *f == u64::MAX { w } else { *f });
                }
            }
        }
    }
}

/// Ask for the memory `e`'s settings need, if it changed since it last asked (ADR 0022):
/// after a snapshot, and after automation configured it (fix-a, A-M2). Forgotten when the
/// queue is full, so it is asked again.
pub(super) fn ask_memory(e: &mut EffectUnit, tx: &mut Producer<EngineEvent>) {
    if let Some(need) = e.take_request() {
        let ev = EngineEvent::EffectNeed {
            effect: e.id,
            pedal: None,
            need,
        };
        if tx.push(ev).is_err() {
            e.forget_request();
        }
    }
    // fx3:contract — and each of a board's pedals, by its id.
    let effect = e.id;
    for k in e.pedals_mut() {
        if let Some(need) = k.unit.take_request() {
            let ev = EngineEvent::EffectNeed {
                effect,
                pedal: Some(k.pedal),
                need,
            };
            if tx.push(ev).is_err() {
                k.unit.forget_request();
            }
        }
    }
}
