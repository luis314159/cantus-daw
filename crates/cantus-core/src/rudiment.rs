//! r47:drummer — the drummer's rudiments as strokes (ADR 0183, BACKLOG §6n item 52): what a
//! note carrying a flam, a drag, a ruff or a roll plays when the instrument has no
//! articulation of its own for it — grace notes before the main stroke, or a roll's strokes
//! through the note — with the timing and the levels a drummer plays.
//!
//! The rudiments are the Percussive Arts Society's (the 40 International Drum Rudiments:
//! #20 the flam, #31 the drag; the four-stroke ruff is the drag's older neighbour, three
//! graces before the stroke). The spacing is measured, not guessed: a jazz drummer's flam
//! about 30 ms (Iyer 2002, pp. 400–401, cited by Polak, *Music Theory Online* 16.4), a
//! samba's about 50, a jembe's 15–85. The default here is the jazz drummer's: a flam's grace
//! 30 ms before the stroke, a drag's two 20 ms apart, a ruff's three 18 ms apart; a note's own
//! value (`Param::GraceMs`) sets the first grace's lead and the others share it evenly.
//!
//! Everything here is a pure function of the note: the same strokes every render, offline and
//! live, at every block size.

use crate::play_profile::{tech, NoteTech, TechId};

// What a track's player does with a rudiment as its notes are compiled.
#[path = "rudiment_play.rs"]
pub mod play;

/// One stroke a rudiment plays: when, against the main stroke (negative: before it), in
/// milliseconds for a grace or in beats for a roll's stroke, and its level as a share of the
/// note's velocity.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Stroke {
    pub at: f32,
    pub level: f32,
}

/// The most grace notes a rudiment has (the ruff's three).
pub const MAX_GRACES: usize = 3;

/// A flam's grace lead, a drag's and a ruff's first grace's, when the note says none (ms).
pub const FLAM_MS: f32 = 30.0;
pub const DRAG_MS: f32 = 40.0;
pub const RUFF_MS: f32 = 54.0;

/// A grace note's level against the main stroke's: a drummer's grace is played from a low
/// stick height (PAS: "a quieter grace note"); the graces of a drag or a ruff rise a little
/// into the stroke.
pub const GRACE_LEVEL: f32 = 0.45;

/// A roll's strokes per beat when the note says none: 32nds.
pub const ROLL_RATE: u8 = 8;

/// The rudiment of a note's techniques, if it carries one, with its value.
pub fn of(t: Option<&NoteTech>) -> Option<(TechId, i16)> {
    let t = t?;
    [tech::FLAM, tech::DRAG, tech::RUFF, tech::ROLL]
        .into_iter()
        .find(|id| t.has(*id))
        .map(|id| (id, t.value_of(id).unwrap_or(0)))
}

/// How many graces a rudiment puts before its stroke (0 for a roll or no rudiment).
pub fn graces_of(id: TechId) -> usize {
    match id {
        tech::FLAM => 1,
        tech::DRAG => 2,
        tech::RUFF => 3,
        _ => 0,
    }
}

/// The graces of a flam, a drag or a ruff whose first grace leads by `value` ms (0: the
/// default): each grace's time before the stroke (negative ms) and level, earliest first.
/// The graces share the lead evenly, so the last always stands `lead / n` before the stroke.
pub fn graces(id: TechId, value: i16) -> ([Stroke; MAX_GRACES], usize) {
    let n = graces_of(id);
    let mut out = [Stroke {
        at: 0.0,
        level: 0.0,
    }; MAX_GRACES];
    if n == 0 {
        return (out, 0);
    }
    let lead = if value > 0 {
        f32::from(value)
    } else {
        match id {
            tech::FLAM => FLAM_MS,
            tech::DRAG => DRAG_MS,
            _ => RUFF_MS,
        }
    };
    let gap = lead / n as f32;
    for (k, s) in out.iter_mut().take(n).enumerate() {
        s.at = -lead + gap * k as f32;
        // The graces rise into the stroke: 0.40, 0.45 for a drag; 0.40 … 0.45 for a ruff.
        s.level = if n == 1 {
            GRACE_LEVEL
        } else {
            GRACE_LEVEL - 0.05 * (n - 1 - k) as f32 / (n - 1) as f32
        };
    }
    (out, n)
}

/// A roll's strokes per beat for `value` (0: [`ROLL_RATE`]).
pub fn roll_rate(value: i16) -> u8 {
    if value >= 2 {
        value.min(16) as u8
    } else {
        ROLL_RATE
    }
}

/// The level of a roll's `k`-th stroke: the first as written, then the hands alternating,
/// each pair's second a little softer (a double-stroke roll's lean, as Tympanum's own roll).
pub fn roll_level(k: usize) -> f32 {
    match k {
        0 => 1.0,
        k if k % 2 == 1 => 0.8,
        _ => 0.74,
    }
}

/// How many strokes a roll of `beats` beats plays at `rate` strokes a beat: one at least,
/// never one past the note's end.
pub fn roll_strokes(beats: f64, rate: u8) -> usize {
    let n = (beats * f64::from(rate.max(1)) + 1e-9).floor() as usize;
    n.max(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::play_profile::Tech;

    #[test]
    fn a_flam_drag_and_ruff_lead_their_stroke_by_the_measured_spacing() {
        let (g, n) = graces(tech::FLAM, 0);
        assert_eq!(n, 1);
        assert_eq!(g[0].at, -30.0);
        assert_eq!(g[0].level, GRACE_LEVEL);
        let (g, n) = graces(tech::DRAG, 0);
        assert_eq!(n, 2);
        assert_eq!((g[0].at, g[1].at), (-40.0, -20.0));
        assert!(g[0].level < g[1].level && g[1].level == GRACE_LEVEL);
        let (g, n) = graces(tech::RUFF, 0);
        assert_eq!(n, 3);
        assert_eq!((g[0].at, g[1].at, g[2].at), (-54.0, -36.0, -18.0));
        // A note's own lead: shared evenly.
        let (g, _) = graces(tech::DRAG, 50);
        assert_eq!((g[0].at, g[1].at), (-50.0, -25.0));
        assert_eq!(graces(tech::ROLL, 0).1, 0);
        assert_eq!(graces(tech::TREMOLO, 0).1, 0);
    }

    #[test]
    fn a_note_names_its_rudiment_and_a_roll_its_rate() {
        assert_eq!(of(None), None);
        let n = NoteTech::of(tech::ACCENT).with(Tech::with(tech::FLAM, 24));
        assert_eq!(of(Some(&n)), Some((tech::FLAM, 24)));
        assert_eq!(of(Some(&NoteTech::of(tech::ACCENT))), None);
        assert_eq!(roll_rate(0), 8);
        assert_eq!(roll_rate(6), 6);
        assert_eq!(roll_strokes(1.0, 8), 8);
        assert_eq!(roll_strokes(0.1, 8), 1);
        assert_eq!(roll_strokes(0.5, 6), 3);
        assert_eq!(roll_level(0), 1.0);
        assert!(roll_level(1) > roll_level(2));
    }
}
