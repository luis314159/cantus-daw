//! A groove from played or drawn notes (ADR 0178 §8): *Save as groove* on a piano-roll
//! selection or a clip, and a `.mid` read in. Each note's key goes back to its role through
//! the kit it was played on (then General MIDI's map); its time goes to the nearest place on
//! a sixteenth or a triplet grid, and what the player added to it stays as the hit's shift —
//! the feel is kept, not quantised away.

use crate::drumgroove::{DrumGroove, GrooveMeta, Hit};
use crate::drumgroove_kit::KitMap;
use crate::time::Ticks;

/// One note to capture: where it starts (any origin), its key and velocity.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Played {
    pub start: Ticks,
    pub key: u8,
    pub velocity: u8,
}

/// What capturing gives: the groove, and the keys no role was found for (left out; the
/// dialog says so).
#[derive(Clone, Debug, PartialEq)]
pub struct Captured {
    pub groove: DrumGroove,
    pub unknown_keys: Vec<u8>,
}

/// The grids a played hit is read on: sixteenths and sixteenth triplets.
const GRIDS: [i64; 2] = [240, 160];

/// The most bars a captured groove keeps.
pub const MAX_BARS: i64 = 16;

/// The nearest grid place to `t` and how far off it is: the sixteenth grid when it is as
/// near as the triplet one.
pub fn nearest_grid(t: i64) -> (i64, i64) {
    let mut best = (t, i64::MAX);
    for g in GRIDS {
        let at = (t as f64 / g as f64).round() as i64 * g;
        let off = t - at;
        if off.abs() < best.1.abs() {
            best = (at, off);
        }
    }
    best
}

/// Capture `notes` as a groove starting at `origin` (a bar line: the selection's or the
/// clip's first bar), whole bars long (at least `min_length`, at most [`MAX_BARS`]). `meta`
/// gives everything the user said (style, kind, tags …); `id` and `name` name it.
pub fn capture(
    notes: &[Played],
    map: &KitMap,
    origin: Ticks,
    min_length: Ticks,
    meta: GrooveMeta,
    id: String,
    name: String,
) -> Option<Captured> {
    let bar = meta.meter.ticks_per_bar().0.max(1);
    let mut unknown_keys = Vec::new();
    let mut hits = Vec::new();
    let mut last = 0;
    for n in notes {
        let t = n.start.0 - origin.0;
        if t < -(bar / 32) {
            continue;
        }
        let Some(role) = map.role_of(n.key) else {
            if !unknown_keys.contains(&n.key) {
                unknown_keys.push(n.key);
            }
            continue;
        };
        let (at, off) = nearest_grid(t.max(0));
        let at = at.max(0);
        let off = if t < 0 { t - at } else { off };
        last = last.max(at);
        hits.push(Hit {
            at: Ticks(at),
            shift: off.clamp(-480, 480) as i16,
            velocity: n.velocity.clamp(1, 127),
            role,
        });
    }
    if hits.is_empty() {
        return None;
    }
    let bars = ((last / bar) + 1).max(min_length.0.div_euclid(bar).max(1));
    let bars = bars.min(MAX_BARS);
    let length = Ticks(bars * bar);
    hits.retain(|h| h.at < length);
    // A hit on the next bar line that a late push moved back over it stays in.
    for h in &mut hits {
        if h.time().0 >= length.0 {
            h.shift = (length.0 - 1 - h.at.0).clamp(-480, 480) as i16;
        }
    }
    unknown_keys.sort_unstable();
    let mut groove = DrumGroove {
        id,
        name,
        meta,
        length,
        hits,
    };
    groove.sort();
    Some(Captured {
        groove,
        unknown_keys,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::drumgroove::{Feel, Role, SectionKind, TempoRange};
    use crate::time::TimeSignature;

    fn meta() -> GrooveMeta {
        GrooveMeta {
            style: "mine".into(),
            meter: TimeSignature::new(4, 4),
            feel: Feel::Straight,
            tempo: TempoRange { min: 80, max: 140 },
            kind: SectionKind::Verse,
            intensity: 3,
            tags: vec!["saved".into()],
        }
    }

    fn p(start: i64, key: u8, velocity: u8) -> Played {
        Played {
            start: Ticks(start),
            key,
            velocity,
        }
    }

    #[test]
    fn played_notes_keep_their_feel_on_the_nearest_grid() {
        assert_eq!(nearest_grid(250), (240, 10));
        assert_eq!(nearest_grid(318), (320, -2), "a triplet eighth");
        assert_eq!(nearest_grid(0), (0, 0));
        let o = 7680;
        let notes = [
            p(o, 36, 100),
            p(o + 965, 38, 110),
            p(o + 480 - 6, 42, 80),
            p(o + 2000, 77, 90), // no role on GM: left out and said
        ];
        let c = capture(
            &notes,
            &KitMap::gm(),
            Ticks(o),
            Ticks(0),
            meta(),
            "mine/a".into(),
            "A".into(),
        )
        .unwrap();
        assert_eq!(c.unknown_keys, vec![77]);
        assert_eq!(c.groove.length, Ticks(3840));
        let got: Vec<(Role, i64, i16, u8)> = c
            .groove
            .hits
            .iter()
            .map(|h| (h.role, h.at.0, h.shift, h.velocity))
            .collect();
        assert_eq!(
            got,
            [
                (Role::Kick, 0, 0, 100),
                (Role::HatClosed, 480, -6, 80),
                (Role::Snare, 960, 5, 110),
            ]
        );
    }

    #[test]
    fn length_is_whole_bars_at_least_the_selection() {
        let notes = [p(0, 36, 100), p(4000, 36, 100)];
        let c = capture(
            &notes,
            &KitMap::gm(),
            Ticks(0),
            Ticks(0),
            meta(),
            "mine/b".into(),
            "B".into(),
        )
        .unwrap();
        assert_eq!(c.groove.length, Ticks(7680));
        let c = capture(
            &notes[..1],
            &KitMap::gm(),
            Ticks(0),
            Ticks(4 * 3840),
            meta(),
            "mine/b".into(),
            "B".into(),
        )
        .unwrap();
        assert_eq!(
            c.groove.length,
            Ticks(4 * 3840),
            "the selection's four bars"
        );
        assert!(capture(
            &[p(0, 20, 1)],
            &KitMap::gm(),
            Ticks(0),
            Ticks(0),
            meta(),
            "x".into(),
            "x".into()
        )
        .is_none());
    }

    #[test]
    fn a_captured_groove_round_trips_through_the_text_format() {
        let notes = [
            p(3, 36, 101),
            p(957, 38, 99),
            p(1925, 46, 77),
            p(3830, 42, 50),
        ];
        let mut m = meta();
        m.style = "my-style".into();
        let c = capture(
            &notes,
            &KitMap::gm(),
            Ticks(0),
            Ticks(0),
            m,
            "mine/c".into(),
            "C".into(),
        )
        .unwrap();
        let text = crate::drumgroove_text::write_saved(&c.groove);
        let back = crate::drumgroove_text::parse(&text, "mine/").unwrap();
        assert_eq!(back.grooves, vec![c.groove]);
    }
}
