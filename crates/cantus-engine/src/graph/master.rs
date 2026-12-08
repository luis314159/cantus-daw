//! The **master node** (ADR 0031 §1.1, ADR 0026): it gathers what feeds the master in
//! canonical order — the tracks routed to it, then each strip's output edge in the order —
//! into the device's buffer, runs the master's insert chain on the sum, then the master
//! strip (width, gain, balance, polarity last), the master take and the click. It runs
//! whole passes; the click alone splits itself at its beats.
//!
//! **The chain** is FL's master track with its own slots, run on the summed mix **before**
//! the master's width, gain, balance and polarity, the order a mastering chain expects.
//! Everything a strip's chain does, it does: units come in through the incoming pool
//! (`EngineMessage::AddEffect`) and leave through the garbage path; bypass and the chain
//! switch are soft for latent inserts (ADR 0022, each latent insert has a dry line,
//! [`Edge::MasterDry`]); each slot has its dry/wet; a slot may be keyed from any strip (the
//! master runs after every strip, so the key is that pass's) and hear a track's notes; an
//! open editor reads its telemetry and the analyser its input and output.
//!
//! **Latency.** The chain delays every path equally, so it compensates nothing inside the
//! mix: it is added to the output's latency (`EngineStats::latency_samples`, the heard
//! position, the click's line, a strip take's line). A project with an empty chain plans
//! exactly what it planned before.
//!
//! **The null rule.** An empty chain, a chain switched off or a chain of bypassed inserts
//! with no latency never touches the mix: the section returns before reading a sample.
//! Otherwise the mix is lifted out of the interleaved output, processed, and written back;
//! lifting and writing back are copies, exact to the bit.

use super::*;
#[path = "scene_master.rs"] // r36:mix
mod scene_master; // r36:mix
use crate::graph::notes::Listener;
use crate::pdc::Edge;

/// The master's chain: the units, each slot's switches and routing, and a stereo buffer
/// to work in. Everything is sized at construction (ADR 0005).
#[allow(clippy::vec_box)]
pub(super) struct MasterChain {
    pub(super) effects: Vec<Box<EffectUnit>>,
    pub(super) bypass: Box<[bool]>,             // r47:inserts
    pub(super) mix: Box<[f32]>,                 // r47:inserts
    key_id: Box<[Option<StripId>]>,             // r47:inserts
    pub(super) key: Box<[Option<usize>]>,       // r47:inserts
    pub(super) midi_id: Box<[Option<TrackId>]>, // r47:inserts
    /// Each insert's place in the processor's listeners, when it hears a track's notes.
    pub(super) listener: Box<[Option<u16>]>, // r47:inserts
    pub(super) fx_enabled: bool,
    /// Each insert's dry line (`Edge::MasterDry`), resolved once per plan.
    pub(super) dry_line: Box<[Option<usize>]>, // r47:inserts
    pub(super) buf_l: Vec<f32>,
    pub(super) buf_r: Vec<f32>,
    pub(super) dry_l: Vec<f32>,
    pub(super) dry_r: Vec<f32>,
    /// The deepest reduction of the chain's dynamics over the last block, dB.
    pub(super) gr: f32,
    /// Per insert: bypassed hard for low-latency monitoring (ADR 0064 §4).
    pub(super) ll_off: Box<[bool]>, // r47:inserts
}

impl MasterChain {
    // r34:listen — a range render's checkpoint (ADR 0083).
    /// A copy with every unit's state; `None` when some unit's cannot be copied.
    pub(super) fn fork(&self) -> Option<MasterChain> {
        let mut effects = Vec::with_capacity(self.effects.capacity());
        for e in &self.effects {
            effects.push(Box::new(e.fork()?));
        }
        Some(MasterChain {
            effects,
            bypass: self.bypass.clone(), // r47:inserts - boxed, as long as the room
            mix: self.mix.clone(),
            key_id: self.key_id.clone(),
            key: self.key.clone(),
            midi_id: self.midi_id.clone(),
            listener: self.listener.clone(),
            fx_enabled: self.fx_enabled,
            dry_line: self.dry_line.clone(),
            buf_l: self.buf_l.clone(),
            buf_r: self.buf_r.clone(),
            dry_l: self.dry_l.clone(),
            dry_r: self.dry_r.clone(),
            gr: self.gr,
            ll_off: self.ll_off.clone(),
        })
    }

    pub(super) fn new() -> Self {
        MasterChain {
            effects: Vec::with_capacity(crate::chain_room::START_CHAIN), // r47:inserts
            bypass: crate::chain_room::per_insert(false, crate::chain_room::START_CHAIN), // r47:inserts
            mix: crate::chain_room::per_insert(1.0, crate::chain_room::START_CHAIN), // r47:inserts
            key_id: crate::chain_room::per_insert(None, crate::chain_room::START_CHAIN), // r47:inserts
            key: crate::chain_room::per_insert(None, crate::chain_room::START_CHAIN), // r47:inserts
            midi_id: crate::chain_room::per_insert(None, crate::chain_room::START_CHAIN), // r47:inserts
            listener: crate::chain_room::per_insert(None, crate::chain_room::START_CHAIN), // r47:inserts
            fx_enabled: true,
            dry_line: crate::chain_room::per_insert(None, crate::chain_room::START_CHAIN), // r47:inserts
            buf_l: vec![0.0; PASS_FRAMES],
            buf_r: vec![0.0; PASS_FRAMES],
            dry_l: vec![0.0; PASS_FRAMES],
            dry_r: vec![0.0; PASS_FRAMES],
            gr: 0.0,
            ll_off: crate::chain_room::per_insert(false, crate::chain_room::START_CHAIN), // r47:inserts
        }
    }

    /// r47:inserts - take `room`'s longer per-insert state (ADR 0181), carrying what the
    /// chain holds; `room` ends holding the old state, to be handed back. Allocation-free.
    pub(crate) fn adopt(&mut self, room: &mut crate::chain_room::SlotRoom) {
        use crate::chain_room::{carry, carry_units};
        let n = self.effects.len();
        carry(&mut self.bypass, &mut room.bypass, n);
        carry(&mut self.mix, &mut room.mix, n);
        carry(&mut self.key_id, &mut room.key_id, n);
        carry(&mut self.key, &mut room.key, n);
        carry(&mut self.midi_id, &mut room.midi_id, n);
        carry(&mut self.listener, &mut room.listener, n);
        carry(&mut self.dry_line, &mut room.dry_line, n);
        carry(&mut self.ll_off, &mut room.ll_off, n);
        carry_units(&mut self.effects, &mut room.effects);
    }

    /// The chain's latency: every insert's, bypassed or not (soft bypass keeps it).
    pub(super) fn latency(&self) -> usize {
        self.effects
            .iter()
            .enumerate()
            .filter(|(i, _)| !self.ll_off[*i])
            .map(|(_, e)| e.latency())
            .sum()
    }

    /// Whether the chain has anything to do to the mix this pass: an insert that runs, or
    /// a latent one whose dry line must keep time (not one bypassed hard for monitoring).
    pub(super) fn runs(&self) -> bool {
        self.effects.iter().enumerate().any(|(i, e)| {
            !self.ll_off[i] && ((self.fx_enabled && !self.bypass[i]) || e.latency() > 0)
        })
    }
}

/// The master strip's settings for a block, from the snapshot (`Processor::render`).
#[derive(Copy, Clone, Debug)]
pub(super) struct MasterStrip {
    pub gain: f32,
    pub width: f32,
    /// The balance's gains (`balance_gains(pan)`).
    pub l: f32,
    pub r: f32,
    pub sign: f32,
}

impl Processor {
    /// Take the snapshot's master chain: the units it keeps (in its order, re-configured),
    /// new ones from the incoming pool, the old ones handed back; keys resolved to strip
    /// slots, which then keep their post-fader output. Runs after the strips' chains and
    /// keys are resolved, before unclaimed units are thrown away.
    pub(super) fn install_master(&mut self, snapshot: &Snapshot) {
        self.scratch_effects.clear();
        // The hard bypass goes with its unit (review 2), as on a strip.
        // r47:inserts - kept in the processor's scratch, as long as the chain room.
        let mut was_off = std::mem::take(&mut self.scratch_off);
        was_off.clear();
        for (i, e) in self.master.effects.iter().enumerate() {
            if was_off.len() < was_off.capacity() {
                was_off.push((e.id, self.master.ll_off[i]));
            }
        }
        while let Some(e) = self.master.effects.pop() {
            self.scratch_effects.push(e);
        }
        // r47:inserts - as many as the room holds (the snapshot waited for room until then).
        let room = self.master.bypass.len();
        for want in snapshot.master_effects.iter().take(room) {
            let found = self.take_effect(want);
            match found {
                Some(mut unit) => {
                    unit.configure(&want.spec);
                    unit.set_song_key(snapshot.key); // r41:contract
                    unit.set_tuning(&snapshot.tuning.table); // r42:tuning — the project's
                    let m = &mut self.master;
                    let idx = m.effects.len();
                    m.bypass[idx] = want.bypass;
                    m.mix[idx] = want.mix.clamp(0.0, 1.0);
                    m.key_id[idx] = want.sidechain;
                    m.midi_id[idx] = want.midi_from;
                    m.ll_off[idx] = was_off.iter().any(|(id, off)| *off && *id == unit.id);
                    m.effects.push(unit);
                }
                // Not delivered yet (or dropped): skipped this snapshot, as on a strip.
                None => self.stats.dropped_events += 1,
            }
        }
        self.scratch_off = was_off; // r47:inserts
        while let Some(e) = self.scratch_effects.pop() {
            self.dispose_effect(e);
        }
        self.master.fx_enabled = snapshot.master_fx_enabled;
        for i in 0..self.master.key.len() {
            let k = if i < self.master.effects.len() {
                self.master.key_id[i].and_then(|id| self.strip_slot_for(id))
            } else {
                None
            };
            self.master.key[i] = k;
            if let Some(k) = k {
                if let Some(mut s) = self.nodes.strip(k) {
                    s.is_key = true;
                }
            }
        }
    }

    /// Plan the chain's part of delay compensation, given the master's arrival `master`
    /// (the latest path into it): each latent insert's dry line, and the listeners for
    /// inserts that hear a track — whose notes wait until the audio reaching the slot does.
    /// Returns the chain's latency, which the output's latency adds.
    pub(super) fn plan_master(
        &mut self,
        kept: &mut [bool; crate::pdc::POOL],
        master: usize,
    ) -> usize {
        let mut ahead = master as u64;
        self.master.listener.fill(None); // r47:inserts
        for i in 0..self.master.effects.len() {
            let (effect, latency) = {
                let e = &self.master.effects[i];
                // Bypassed hard for monitoring: no latency, no dry line (ADR 0064 §4).
                (
                    e.id,
                    if self.master.ll_off[i] {
                        0
                    } else {
                        e.latency()
                    },
                )
            };
            self.pdc.want(kept, Edge::MasterDry(i), latency);
            let track = self.master.midi_id[i].and_then(|id| self.slot_for(id));
            if let Some(track) = track {
                self.master.listener[i] = self.listen(track, effect, ahead);
            }
            ahead += latency as u64;
        }
        self.master.latency()
    }

    /// An insert `effect` starts (or keeps) hearing track slot `track`'s notes, `delay`
    /// samples late: its place among the listeners. A listener that was already there
    /// keeps its cursor, so a new snapshot loses no note on its way.
    pub(super) fn listen(&mut self, track: usize, effect: EffectId, delay: u64) -> Option<u16> {
        if self.listener_count >= MAX_LISTENERS {
            return None;
        }
        let nodes = &*self.nodes;
        let written = nodes
            .read(&nodes.tracks[track].outbox)
            .map_or(0, |o| o.written());
        let cursor = self
            .listeners_prev
            .iter()
            .find(|l| l.effect == effect && l.track == track)
            .map_or(written, |l| l.cursor);
        let at = self.listener_count;
        *nodes.listener(at)? = Listener {
            track,
            effect,
            delay,
            cursor,
        };
        self.listener_count += 1;
        self.listened[track] = true;
        Some(at as u16)
    }

    /// Every unit on the master, for the messages that look for an effect by id (memory,
    /// a panic, a replaced plug-in).
    pub(super) fn master_units(&mut self) -> impl Iterator<Item = &mut Box<EffectUnit>> {
        self.master.effects.iter_mut()
    }

    /// The id of the master chain's insert at `index`, for the profiler's blame.
    pub(super) fn master_effect(&self, index: usize) -> Option<cantus_core::EffectId> {
        self.master.effects.get(index).map(|e| e.id)
    }

    /// The chain's reduction for the meters.
    pub(super) fn master_gr(&self) -> f32 {
        if self.master.fx_enabled {
            self.master.gr
        } else {
            0.0
        }
    }
}
