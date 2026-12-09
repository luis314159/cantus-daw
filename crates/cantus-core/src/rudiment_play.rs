//! r47:drummer — what a track's player does with a rudiment, as its notes are compiled
//! (ADR 0183): the instrument's own figure where it has one, the hosted kit's map where the
//! map names the technique, and otherwise Cantus's strokes ([`super::graces`],
//! [`super::roll_strokes`]) — grace notes before the main stroke, so the stroke stays on
//! the grid where it was written.
//!
//! Tympanum's modelled kits play a flam, a drag and a held roll as a drummer's figure on
//! their own keys (91, 92 and 94 on the studio kit's snare; `inst::tympanum_studio`); a
//! technique on the piece's centre key at its default value plays that figure, started early
//! by the figure's own lead so its main stroke lands on the note. A spacing or a rate the
//! note sets, a rim shot, a ruff and every other kit play Cantus's strokes.

use crate::model::{NoteId, Pitch, Track};
use crate::play_profile::{tech, NoteTech, TechId};
use crate::tempo::TempoMap;
use crate::time::{Ticks, PPQ};

/// Tympanum's figures lead their main stroke by this much on average (ms): the engine's
/// flam lands its stroke 18–28 ms after the grace, its drag 36–42 ms
/// (`cantus_engine::inst::tympanum`, `Figure`); a held roll starts with the note.
pub const TYMPANUM_FLAM_LEAD_MS: f32 = 23.0;
pub const TYMPANUM_DRAG_LEAD_MS: f32 = 39.0;

/// One figure a kit plays on its own key: a technique on `from` plays `key`, `lead_ms` early.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Figure {
    from: Pitch,
    tech: TechId,
    key: Pitch,
    lead_ms: f32,
}

/// How one track plays the rudiments.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Player {
    figures: Vec<Figure>,
    /// The techniques its hosted kit's map sends itself.
    mapped: Vec<TechId>,
}

impl Player {
    /// The player of `track`'s instrument.
    pub fn of(track: &Track) -> Player {
        let mut p = Player::default();
        if let Some(map) = track.tech_map.as_deref() {
            p.mapped = map.entries.iter().map(|e| e.tech).collect();
        }
        let Some(n) = track.instrument.native() else {
            return p;
        };
        if n.kind != crate::InstrumentKind::AcousticDrums {
            return p;
        }
        let kit = crate::inst::tympanum::KitRef::of(n);
        let Some(def) = crate::inst::tympanum::cmd::definition(&kit) else {
            return p;
        };
        for piece in &def.pieces {
            let Some(centre) = piece.articulations.iter().find(|a| a.id == "center") else {
                continue;
            };
            for a in &piece.articulations {
                let (t, lead) = match a.id.as_str() {
                    "flam" => (tech::FLAM, TYMPANUM_FLAM_LEAD_MS),
                    "drag" => (tech::DRAG, TYMPANUM_DRAG_LEAD_MS),
                    "roll" => (tech::ROLL, 0.0),
                    _ => continue,
                };
                p.figures.push(Figure {
                    from: centre.key,
                    tech: t,
                    key: a.key,
                    lead_ms: lead,
                });
            }
        }
        p
    }

    fn figure(&self, from: Pitch, t: TechId) -> Option<&Figure> {
        self.figures.iter().find(|f| f.from == from && f.tech == t)
    }
}

/// The tick `ms` before `tick` (after it for a negative `ms`), through the tempo map.
fn before(map: &TempoMap, tick: Ticks, ms: f32) -> Ticks {
    let s = map.seconds_at(tick.0 as f64) - f64::from(ms) / 1000.0;
    Ticks(map.tick_at_seconds(s).round() as i64)
}

/// A grace's voice tag: its own, drawn from the note's, so a seeded kit varies it.
fn grace_tag(note: NoteId, k: usize) -> NoteId {
    NoteId(crate::snapshot::voice_tag(note.0, 0x6EAC_E000 + k as u64))
}

/// One note as its player plays it: `out(tick, pitch, velocity, tag, length, techniques,
/// written)` once per stroke, in time order. `written` is where the stroke stands in the
/// note's own time: the main stroke's and a roll's strokes on their grid, a figure's on the
/// note it carries (its sound starts early by its lead), a grace's on itself — what a play
/// that starts there must still sound (`TrackSnapshot::first_event_due_from`). A grace that
/// would fall before the song's start is not played (the stroke it leads into is); a figure
/// starts there at the latest. A note without a rudiment is handed on untouched.
#[allow(clippy::too_many_arguments)]
pub fn play(
    player: &Player,
    map: &TempoMap,
    on: Ticks,
    pitch: Pitch,
    velocity: u8,
    length: Ticks,
    tag: NoteId,
    techs: Option<NoteTech>,
    out: &mut impl FnMut(Ticks, Pitch, u8, NoteId, Ticks, Option<NoteTech>, Ticks),
) {
    let Some((id, value)) = super::of(techs.as_ref()) else {
        out(on, pitch, velocity, tag, length, techs, on);
        return;
    };
    // The map sends it: the note goes as written, its technique with it.
    if player.mapped.contains(&id) {
        out(on, pitch, velocity, tag, length, techs, on);
        return;
    }
    let rest = techs
        .map(|t| t.without(id))
        .filter(|t| t.iter().next().is_some());
    let level = |v: u8, g: f32| ((f32::from(v) * g).round() as i64).clamp(1, 127) as u8;
    if value == 0 {
        if let Some(f) = player.figure(pitch, id) {
            let at = before(map, on, f.lead_ms).max(Ticks(0));
            let end = on + length;
            let len = Ticks((end.0 - at.0).max(1));
            out(at, f.key, velocity, tag, len, rest, on);
            return;
        }
    }
    if id == tech::ROLL {
        let rate = super::roll_rate(value);
        let step = PPQ / i64::from(rate);
        let n = super::roll_strokes(length.0 as f64 / PPQ as f64, rate);
        for k in 0..n {
            let at = on + Ticks(step * k as i64);
            let len = if k + 1 == n {
                Ticks((length.0 - step * k as i64).max(1))
            } else {
                Ticks(step)
            };
            let t = if k == 0 { tag } else { grace_tag(tag, k) };
            out(
                at,
                pitch,
                level(velocity, super::roll_level(k)),
                t,
                len,
                rest,
                at,
            );
        }
        return;
    }
    let (graces, n) = super::graces(id, value);
    let mut ticks = [Ticks(0); super::MAX_GRACES];
    for (k, g) in graces.iter().take(n).enumerate() {
        ticks[k] = before(map, on, -g.at);
    }
    for k in 0..n {
        if ticks[k] < Ticks(0) {
            continue;
        }
        let next = if k + 1 < n { ticks[k + 1] } else { on };
        let len = Ticks((next.0 - ticks[k].0).max(1));
        let v = level(velocity, graces[k].level);
        out(ticks[k], pitch, v, grace_tag(tag, k), len, None, ticks[k]);
    }
    out(on, pitch, velocity, tag, length, rest, on);
}

#[cfg(test)]
#[path = "rudiment_play_tests.rs"]
mod tests;
