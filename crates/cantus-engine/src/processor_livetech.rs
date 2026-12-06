//! r45:roll-views — playing a technique live (ADR 0172): a track's key-switch zone and pedal
//! (`TrackSnapshot::live`, compiled from its score settings) choose techniques and never
//! sound. A zone key latches its technique for the track's live notes, the pedal adds its
//! own while it is down; the live notes then reach a native instrument with them
//! (`note_tech`, as a clip's notes do), so the player hears the palm mute he chose. While
//! recording, the zone keys and the pedal are still reported, so the take's notes carry the
//! choice (`cantus-ui`'s `live_tech`); they are never recorded as notes or lanes.
//!
//! Allocation-free: fixed arrays per slot, the snapshot read in place.

use super::Processor;
use crate::messages::{ControlInput, EngineEvent, NoteInput};
use cantus_core::play_profile::{NoteTech, Tech, TechId};
use cantus_core::TrackId;

/// One slot's live choice.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub(super) struct LiveChoice {
    latched: TechId,
    pedal: bool,
    /// r45 fix-engine (A-H2) — the slot's track has a zone the engine has said the choice of.
    zoned: bool,
    /// r45 fix-engine (review E5) — its last change found the event ring full: said again at
    /// the next block with room.
    unsaid: bool,
}

impl Processor {
    /// The live zone of `track`, from the installed snapshot.
    fn live_zone(&self, track: TrackId) -> Option<cantus_core::notation::LiveZone> {
        self.snapshot
            .as_ref()?
            .tracks
            .iter()
            .find(|t| t.id == track)
            .and_then(|t| t.live)
    }

    /// A live key of `track`'s zone: latched (a note-on), reported while recording, and
    /// `true` — it is a choice, not a note. `false` for any other key.
    pub(super) fn live_zone_key(&mut self, track: TrackId, key: u8, velocity: u8) -> bool {
        self.zone_key(track, key, velocity, true)
    }

    /// r45 fix-engine (review E2) — an echo track's own zone: its key latches there (said to
    /// the interface, never reported as a note: the live track's input is the take's) and
    /// never sounds on it. `false` for any other key.
    pub(super) fn live_echo_key(&mut self, track: TrackId, key: u8, velocity: u8) -> bool {
        self.zone_key(track, key, velocity, false)
    }

    /// r45 fix-engine (review E2) — an echo track's own pedal: held or let go there; `true`
    /// when `cc` is it (the controller then reaches no instrument on that track).
    pub(super) fn live_echo_pedal(&mut self, track: TrackId, cc: u8, value: u8) -> bool {
        let Some((pc, _)) = self.live_zone(track).and_then(|z| z.pedal) else {
            return false;
        };
        if pc != cc {
            return false;
        }
        if let Some(slot) = self.slot_for(track) {
            if self.live_choice[slot].pedal != (value >= 64) {
                self.live_choice[slot].pedal = value >= 64;
                self.say_live_choice(track, slot);
            }
        }
        true
    }

    fn zone_key(&mut self, track: TrackId, key: u8, velocity: u8, report: bool) -> bool {
        let Some(id) = self.live_zone(track).and_then(|z| z.key(key)) else {
            return false;
        };
        if velocity > 0 {
            if let Some(slot) = self.slot_for(track) {
                if self.live_choice[slot].latched != id {
                    self.live_choice[slot].latched = id;
                    self.say_live_choice(track, slot); // r45 fix-engine (A-H2)
                }
            }
            if report && self.recording && self.transport.is_playing() {
                let _ = self.tx.push(EngineEvent::NoteInput(NoteInput {
                    track,
                    tick: self.heard_position(),
                    pitch: key,
                    velocity,
                    release: 0,
                }));
            }
        }
        true
    }

    /// The live pedal of `track` (a controller `cc` at `value`): held or let go, reported
    /// while recording, and `true` — it reaches no instrument. `false` for any other.
    pub(super) fn live_zone_pedal(&mut self, track: TrackId, cc: u8, value: u8) -> bool {
        let Some((pc, _)) = self.live_zone(track).and_then(|z| z.pedal) else {
            return false;
        };
        if pc != cc {
            return false;
        }
        if let Some(slot) = self.slot_for(track) {
            if self.live_choice[slot].pedal != (value >= 64) {
                self.live_choice[slot].pedal = value >= 64;
                self.say_live_choice(track, slot); // r45 fix-engine (A-H2)
            }
        }
        if self.recording && self.transport.is_playing() {
            let _ = self.tx.push(EngineEvent::ControlInput(ControlInput {
                track,
                tick: self.heard_position(),
                kind: cantus_core::LaneKind::Cc(cc),
                value: f32::from(value) / 127.0,
            }));
        }
        true
    }

    /// r45 fix-engine (review A-H2) — tell the interface `track`'s live choice (in `slot`), so
    /// what it records is what is heard. On the event ring: no allocation; a full ring drops
    /// it, counted.
    fn say_live_choice(&mut self, track: TrackId, slot: usize) {
        let c = self.live_choice[slot];
        let said = self.tx.push(EngineEvent::LiveChoice {
            track,
            latched: c.latched,
            pedal: c.pedal,
        });
        // r45 fix-engine (review E5): dropped, it waits for the next block with room.
        self.live_choice[slot].unsaid = said.is_err();
        if said.is_err() {
            self.stats.dropped_events += 1;
        }
    }

    /// r45 fix-engine (review E5) — every block: the live choices a full ring dropped, said
    /// now (the slot's choice as it is now). Allocation-free: the slots in place.
    pub(super) fn resay_live_choices(&mut self) {
        for slot in 0..self.live_choice.len() {
            if !self.live_choice[slot].unsaid {
                continue;
            }
            match self.track_ids.get(slot).copied().flatten() {
                Some(track) => self.say_live_choice(track, slot),
                None => self.live_choice[slot].unsaid = false,
            }
        }
    }

    /// r45 fix-engine (reviews A-H2, A-L6) — a snapshot's track in `slot`: a slot taken by
    /// another track starts at the ordinario; a zone that reaches the engine is said once, so
    /// the interface starts in step; a zone removed forgets its choice.
    pub(super) fn live_choice_install(
        &mut self,
        slot: usize,
        track: TrackId,
        new_track: bool,
        zoned: bool,
    ) {
        if new_track {
            self.live_choice[slot] = LiveChoice::default();
        }
        if !zoned {
            self.live_choice[slot] = LiveChoice::default();
        } else if !self.live_choice[slot].zoned {
            self.live_choice[slot].zoned = true;
            self.say_live_choice(track, slot);
        }
    }

    /// The techniques `track`'s next live note is played with, if any.
    pub(super) fn live_note_tech(&self, track: TrackId) -> Option<NoteTech> {
        let zone = self.live_zone(track)?;
        let c = self.live_choice[self.slot_for(track)?];
        let mut t = NoteTech::EMPTY.with(Tech::of(c.latched));
        if c.pedal {
            if let Some((_, id)) = zone.pedal {
                t = t.with(Tech::of(id));
            }
        }
        t.non_empty()
    }
}
