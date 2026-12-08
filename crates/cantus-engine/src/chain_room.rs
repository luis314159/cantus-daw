//! r47:inserts — room for longer insert chains (ADR 0181).
//!
//! A strip's chain has no fixed length any more. The audio thread never allocates, so a
//! chain's per-insert state (each insert's switches, key, listener, dry line, and the
//! vector its units sit in) is held in room made **off the audio thread**: every strip
//! slot and the master start with [`START_CHAIN`] places, and when a snapshot holds a
//! longer chain than the engine has room for, the application's handle builds a
//! [`ChainRoom`] (every slot's room, sized [`room_for`] the longest chain) and sends it
//! ahead of the snapshot (`EngineMessage::ChainRoom`). The engine swaps it in between
//! passes — moving what each chain holds, allocation-free — and hands the old room back
//! (`EngineEvent::GarbageChains`). A snapshot that arrives without its room waits, the one
//! before it playing on, and the engine asks for it once (`EngineEvent::ChainNeed`), as a
//! snapshot waits for its slots (ADR 0107).
//!
//! One room for every slot, not per strip: strips move between slots as songs change, so
//! every slot can hold the longest chain the song has. A song of chains of ten or fewer
//! costs exactly what it did before; one 32-insert chain costs every slot 32 places
//! (≈ 0.7 MB in all), and the profiler a place per insert in the processor's and each of
//! the pool's fifteen slots' (≈ 1.7 MB at 32 places).

use crate::effects::EffectUnit;
use cantus_core::{Snapshot, StripId, TrackId};

/// The places every chain has from the start: FL's ten, what a chain held before round 47.
pub const START_CHAIN: usize = 10;

/// The longest chain `snapshot` holds (a strip's or the master's).
pub fn longest(snapshot: &Snapshot) -> usize {
    snapshot
        .strips
        .iter()
        .map(|s| s.effects.len())
        .chain(std::iter::once(snapshot.master_effects.len()))
        .max()
        .unwrap_or(0)
}

/// The room to make for a chain of `len`: [`START_CHAIN`] at least, else the next power of
/// two (so a chain grown one insert at a time asks for room a few times, not each time),
/// never past the model's bound.
pub fn room_for(len: usize) -> usize {
    if len <= START_CHAIN {
        START_CHAIN
    } else {
        len.next_power_of_two()
            .min(cantus_core::MAX_INSERTS.max(len))
    }
}

/// One slot's per-insert state, `cap` places of each (the defaults a new chain has).
#[allow(clippy::vec_box)]
pub struct SlotRoom {
    pub(crate) effects: Vec<Box<EffectUnit>>,
    pub(crate) bypass: Box<[bool]>,
    pub(crate) mix: Box<[f32]>,
    pub(crate) key_id: Box<[Option<StripId>]>,
    pub(crate) key: Box<[Option<usize>]>,
    pub(crate) key_before: Box<[bool]>,
    pub(crate) midi_id: Box<[Option<TrackId>]>,
    pub(crate) listener: Box<[Option<u16>]>,
    pub(crate) dry_line: Box<[Option<usize>]>,
    pub(crate) ll_off: Box<[bool]>,
}

/// `n` copies of `v`, boxed: one per insert.
pub(crate) fn per_insert<T: Copy>(v: T, n: usize) -> Box<[T]> {
    vec![v; n].into_boxed_slice()
}

impl SlotRoom {
    /// Room for `cap` inserts. Allocates: never on the audio thread.
    pub fn new(cap: usize) -> Self {
        SlotRoom {
            effects: Vec::with_capacity(cap),
            bypass: per_insert(false, cap),
            mix: per_insert(1.0, cap),
            key_id: per_insert(None, cap),
            key: per_insert(None, cap),
            key_before: per_insert(false, cap),
            midi_id: per_insert(None, cap),
            listener: per_insert(None, cap),
            dry_line: per_insert(None, cap),
            ll_off: per_insert(false, cap),
        }
    }

    /// Its places.
    pub fn cap(&self) -> usize {
        self.bypass.len()
    }
}

/// Room for every strip slot and the master, and the processor's own scratch, each `cap`
/// places long. Comes back, holding the room it replaced, as `EngineEvent::GarbageChains`.
#[allow(clippy::vec_box)]
pub struct ChainRoom {
    pub(crate) cap: usize,
    pub(crate) strips: Vec<SlotRoom>,
    pub(crate) master: SlotRoom,
    /// The processor's scratch: a chain's units while it is re-ordered, and their hard
    /// bypasses.
    pub(crate) scratch: Vec<Box<EffectUnit>>,
    pub(crate) scratch_off: Vec<(cantus_core::EffectId, bool)>,
    /// The profiler's room (ADR 0181 §2: every insert timed in its own place), the
    /// callback's and one per pool slot's; a slot the pool has not made keeps none.
    pub(crate) prof: crate::profile::Profiler,
    pub(crate) slot_prof: Vec<crate::profile::SlotProfile>,
}

impl std::fmt::Debug for ChainRoom {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ChainRoom")
            .field("cap", &self.cap)
            .field("strips", &self.strips.len())
            .finish()
    }
}

impl ChainRoom {
    /// Room for chains of `cap` inserts on every one of `strips` slots and the master.
    /// Allocates: never on the audio thread.
    pub fn new(cap: usize, strips: usize) -> Self {
        ChainRoom {
            cap,
            strips: (0..strips).map(|_| SlotRoom::new(cap)).collect(),
            master: SlotRoom::new(cap),
            scratch: Vec::with_capacity(cap),
            scratch_off: Vec::with_capacity(cap),
            prof: crate::profile::Profiler::with_cap(cap),
            slot_prof: (0..=crate::processor::MAX_WORKERS)
                .map(|_| crate::profile::SlotProfile::with_cap(cap))
                .collect(),
        }
    }

    /// The places it gives every chain.
    pub fn cap(&self) -> usize {
        self.cap
    }
}

/// Copy the first `len` values of `old` into `new`, then swap them: `old` ends as long as
/// `new` was, holding what it held. Allocation-free.
pub(crate) fn carry<T: Copy>(old: &mut Box<[T]>, new: &mut Box<[T]>, len: usize) {
    let n = len.min(old.len()).min(new.len());
    new[..n].copy_from_slice(&old[..n]);
    std::mem::swap(old, new);
}

/// Move every unit of `old` into `new` (whose room is at least as large), in order, then
/// swap them. Allocation-free while `new` has the room.
#[allow(clippy::vec_box)]
pub(crate) fn carry_units(old: &mut Vec<Box<EffectUnit>>, new: &mut Vec<Box<EffectUnit>>) {
    new.clear();
    new.append(old);
    std::mem::swap(old, new);
}
