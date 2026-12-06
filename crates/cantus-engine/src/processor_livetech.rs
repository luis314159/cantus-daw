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
        let Some(id) = self.live_zone(track).and_then(|z| z.key(key)) else {
            return false;
        };
        if velocity > 0 {
            if let Some(slot) = self.slot_for(track) {
                self.live_choice[slot].latched = id;
            }
            if self.recording && self.transport.is_playing() {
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
            self.live_choice[slot].pedal = value >= 64;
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
