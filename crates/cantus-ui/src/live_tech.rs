//! r45:roll-views — playing a technique live (ADR 0172; BACKLOG §3e "Playing it live"):
//! while recording, a track's key-switch zone (its score settings' `live.keys`) latches a
//! technique until another zone key is pressed — the zone's ordinario key clears it — and a
//! pedal (a controller held at half or more) adds its technique while it is down. The zone's
//! keys are never recorded as notes; every note recorded meanwhile carries what was chosen
//! at its note-on (Cubase's *remote keys*, Reaticulate's latching groups).
//!
//! Pure state, no I/O: the recorder's frame goes through [`LiveTech::frame`] before the
//! notes are paired, and the finished notes take their techniques by their note-on.

use cantus_core::notation::LiveTech as Settings;
use cantus_core::play_profile::{NoteTech, Tech, TechId};
use cantus_core::{LaneKind, Ticks, TrackId};
use cantus_engine::{ControlInput, NoteInput};
use std::collections::HashMap;

/// One track's live choice.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
struct Held {
    latched: Option<TechId>,
    pedal: bool,
}

/// What each track's zone and pedal have chosen, and the techniques of the notes played
/// while recording, by their note-on.
#[derive(Debug, Default)]
pub struct LiveTech {
    held: HashMap<TrackId, Held>,
    /// (note-on tick, pitch) → the techniques chosen then (a recorded note carries no track:
    /// every armed track records the same input).
    born: HashMap<(i64, u8), NoteTech>,
}

/// The most notes whose techniques are remembered between frames (a long take's).
const MAX_BORN: usize = 65_536;

impl LiveTech {
    pub fn clear(&mut self) {
        self.held.clear();
        self.born.clear();
    }

    /// A frame of input: the zone keys and the pedal update each track's choice, in time
    /// order with the notes; the notes left (the zone's keys taken out) are returned, and each
    /// note-on played with a choice remembers it. `settings` gives a track's live settings.
    pub fn frame<'s>(
        &mut self,
        notes: &[NoteInput],
        controls: &[ControlInput],
        settings: impl Fn(TrackId) -> Option<&'s Settings>,
    ) -> Vec<NoteInput> {
        // Controls and notes in time order; at one tick, a pedal before the notes.
        let mut order: Vec<(i64, bool, usize)> = controls
            .iter()
            .enumerate()
            .map(|(i, c)| (c.tick.0, false, i))
            .chain(notes.iter().enumerate().map(|(i, n)| (n.tick.0, true, i)))
            .collect();
        order.sort_by_key(|(t, is_note, i)| (*t, *is_note, *i));
        let mut out = Vec::with_capacity(notes.len());
        for (_, is_note, i) in order {
            if !is_note {
                let c = &controls[i];
                let Some(s) = settings(c.track) else { continue };
                if let (Some(p), LaneKind::Cc(cc)) = (&s.pedal, c.kind) {
                    if p.cc == cc {
                        self.held.entry(c.track).or_default().pedal = c.value >= 0.5;
                    }
                }
                continue;
            }
            let n = notes[i];
            let Some(s) = settings(n.track) else {
                out.push(n);
                continue;
            };
            if let Some(k) = s.keys.iter().find(|k| k.key == n.pitch) {
                if n.velocity > 0 {
                    self.held.entry(n.track).or_default().latched =
                        k.tech.as_deref().and_then(TechId::parse);
                }
                continue;
            }
            if n.velocity > 0 {
                let h = self.held.get(&n.track).copied().unwrap_or_default();
                let mut t = NoteTech::EMPTY;
                if let Some(id) = h.latched {
                    t = t.with(Tech::of(id));
                }
                if h.pedal {
                    if let Some(id) = s.pedal.as_ref().and_then(|p| TechId::parse(&p.tech)) {
                        t = t.with(Tech::of(id));
                    }
                }
                if let Some(t) = t.non_empty() {
                    if self.born.len() < MAX_BORN {
                        self.born.insert((n.tick.0, n.pitch), t);
                    }
                }
            }
            out.push(n);
        }
        out
    }

    /// The techniques a note played at `start` on `pitch` was born with.
    pub fn of(&self, start: Ticks, pitch: u8) -> Option<NoteTech> {
        self.born.get(&(start.0, pitch)).copied()
    }

    /// Give each recorded note the techniques it was born with.
    pub fn mark(&self, notes: &mut [crate::recording::RecordedNote]) {
        if self.born.is_empty() {
            return;
        }
        for n in notes {
            if n.tech.is_none() {
                n.tech = self.of(n.start, n.pitch);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_core::notation::{LiveKey, LivePedal};
    use cantus_core::play_profile::tech;

    fn on(t: i64, p: u8) -> NoteInput {
        NoteInput {
            track: TrackId(1),
            tick: Ticks(t),
            pitch: p,
            velocity: 100,
            release: 0,
        }
    }
    fn off(t: i64, p: u8) -> NoteInput {
        NoteInput {
            velocity: 0,
            ..on(t, p)
        }
    }
    fn cc(t: i64, n: u8, v: f32) -> ControlInput {
        ControlInput {
            track: TrackId(1),
            tick: Ticks(t),
            kind: LaneKind::Cc(n),
            value: v,
        }
    }
    fn zone() -> Settings {
        Settings {
            keys: vec![
                LiveKey {
                    key: 24,
                    tech: None,
                },
                LiveKey {
                    key: 25,
                    tech: Some("palm_mute".into()),
                },
                LiveKey {
                    key: 26,
                    tech: Some("dead_note".into()),
                },
            ],
            pedal: Some(LivePedal {
                cc: 64,
                tech: "harmonic".into(),
            }),
        }
    }

    #[test]
    fn zone_keys_latch_and_are_never_recorded() {
        let s = zone();
        let mut lt = LiveTech::default();
        let notes = [
            on(0, 25),
            off(10, 25),
            on(20, 40),
            off(100, 40),
            on(120, 24),
            on(130, 45),
            off(200, 45),
        ];
        let out = lt.frame(&notes, &[], |_| Some(&s));
        assert!(
            out.iter().all(|n| n.pitch != 24 && n.pitch != 25),
            "{out:?}"
        );
        assert_eq!(out.len(), 4);
        assert_eq!(lt.of(Ticks(20), 40), Some(NoteTech::of(tech::PALM_MUTE)));
        // The ordinario key cleared it.
        assert_eq!(lt.of(Ticks(130), 45), None);
    }

    #[test]
    fn the_pedal_adds_its_technique_while_down_in_time_order() {
        let s = zone();
        let mut lt = LiveTech::default();
        let notes = [on(0, 26), on(10, 50), on(30, 52), on(60, 55)];
        let controls = [cc(20, 64, 1.0), cc(50, 64, 0.0), cc(5, 1, 1.0)];
        lt.frame(&notes, &controls, |_| Some(&s));
        let dead = NoteTech::of(tech::DEAD_NOTE);
        assert_eq!(lt.of(Ticks(10), 50), Some(dead));
        assert_eq!(
            lt.of(Ticks(30), 52),
            Some(dead.with(Tech::of(tech::HARMONIC)))
        );
        assert_eq!(lt.of(Ticks(60), 55), Some(dead));
    }

    #[test]
    fn a_track_without_live_settings_passes_through_untouched() {
        let mut lt = LiveTech::default();
        let notes = [on(0, 25), on(5, 40)];
        let out = lt.frame(&notes, &[cc(1, 64, 1.0)], |_| None);
        assert_eq!(out, notes.to_vec());
        assert_eq!(lt.of(Ticks(5), 40), None);
    }
}
