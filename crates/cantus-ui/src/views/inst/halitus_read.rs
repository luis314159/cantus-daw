//! What the stage says beside the saxophone (a child of [`super`], the face of Halitus): the
//! note that sounds, the note its player reads, its dynamic; and the fingering as a teacher
//! writes it — the left hand's three over the right's, the thumb's octave key and the palm's
//! at the top, the little fingers' and the side keys beside.

use super::super::fingers::{Fingering, TOUCHES, WRITTEN_UP};
use super::parts::{italic, put, sans, tw, Cx};
use super::{Hits, Now};
use crate::i18n::t;
use crate::kit::color::with_alpha;
use crate::kit::{Brush, Fill};
use crate::note_names;
use egui::{Align2, Rect};

/// The dynamics' marks, *pp* … *ff*.
pub(super) const MARKS: [&str; 5] = ["pp", "p", "mf", "f", "ff"];

/// The mark of `dynamic`, 0 … 4.
pub(super) fn mark(dynamic: f32) -> usize {
    (dynamic.round().max(0.0) as usize).min(4)
}

/// The sounding or written note `n`, spelt as a player's chart spells it.
pub(super) fn note(n: u8) -> String {
    let n = i32::from(n);
    let class = note_names::key_class(n.rem_euclid(12));
    format!("{class}{}", note_names::octave(n))
}

/// The note its player reads for the sounding `key`: «written F♯5».
pub(super) fn written(inst: usize, key: u8) -> String {
    let up = note(key.saturating_add(WRITTEN_UP[inst.min(1)]));
    format!("{} {up}", t("halitus.written"))
}

/// The words over the chart, their middle at `cx`, the stage's top at `y`.
pub(super) fn words(b: &mut Brush, c: &Cx<'_>, hits: &mut Hits, (cx, y): (f32, f32), now: &Now) {
    let Some(key) = now.key else {
        return;
    };
    let p = c.p;
    let mid = Align2::CENTER_CENTER;
    let said = [note(key), written(now.inst, key)];
    put(b, c, sans(46.0, p.big, true), (cx, y + 66.0), mid, &said[0]);
    put(
        b,
        c,
        sans(13.0, p.said, false),
        (cx, y + 90.0),
        mid,
        &said[1],
    );
    let m = MARKS[mark(now.dynamic)];
    put(b, c, italic(21.0, p.soft), (cx, y + 118.0), mid, m);
    let [note, written] = said;
    hits.read("note", note);
    hits.read("written", written);
    hits.read("dynamic", m);
    if now.folded {
        folded(b, c, hits, (cx, y + 414.0));
    }
}

/// Under the chart: the note was carried by octaves into the instrument's range.
fn folded(b: &mut Brush, c: &Cx<'_>, hits: &mut Hits, (cx, y): (f32, f32)) {
    const ROOM: f32 = 128.0;
    let ctx = b.ctx().clone();
    let words = sans(12.0, c.p.said, false);
    let whole = t("halitus.read.folded");
    let mut line = String::new();
    let mut at = y;
    let mut say = |b: &mut Brush, line: &str| {
        put(b, c, words, (cx, at), Align2::CENTER_CENTER, line);
        at += 16.0;
    };
    for w in whole.split_whitespace() {
        let more = if line.is_empty() {
            w.to_string()
        } else {
            format!("{line} {w}")
        };
        if !line.is_empty() && tw(&ctx, c, &words, &more) > ROOM {
            say(b, &line);
            line = w.to_string();
        } else {
            line = more;
        }
    }
    say(b, &line);
    hits.read("folded", whole);
}

/// The chart's box from its middle `cx` and its top, board points: both hands' grounds.
pub(super) const CHART: (f32, f32, f32, f32) = (-49.0, 0.0, 100.0, 254.0);

/// Where each touch is in the chart, from its middle and its first ground's top: the middle of
/// its circle or its bar, and its size (a circle's is square).
const PLACES: [(&str, [f32; 4]); 19] = [
    ("t1", [0.0, 38.0, 18.0, 18.0]),
    ("t2", [0.0, 63.0, 18.0, 18.0]),
    ("t3", [0.0, 88.0, 18.0, 18.0]),
    ("tGs", [31.0, 76.0, 26.0, 7.0]),
    ("tCs", [31.0, 86.0, 26.0, 7.0]),
    ("tB", [24.0, 96.0, 12.0, 7.0]),
    ("tBb", [38.0, 96.0, 12.0, 7.0]),
    ("r1", [0.0, 162.0, 18.0, 18.0]),
    ("r2", [0.0, 187.0, 18.0, 18.0]),
    ("r3", [0.0, 212.0, 18.0, 18.0]),
    ("tEb", [-14.0, 231.0, 22.0, 7.0]),
    ("tC", [-14.0, 241.0, 22.0, 7.0]),
    ("palmD", [22.0, 34.0, 6.0, 16.0]),
    ("palmEb", [32.0, 37.0, 6.0, 16.0]),
    ("palmF", [42.0, 40.0, 6.0, 16.0]),
    ("sideE", [-28.0, 156.0, 7.0, 13.0]),
    ("sideC", [-28.0, 173.0, 7.0, 13.0]),
    ("sideBb", [-28.0, 190.0, 7.0, 13.0]),
    ("tOct", [-25.0, 38.0, 7.0, 18.0]),
];

/// The chart of `f` (nothing held at rest), its middle at `cx`, its top at `y`.
pub(super) fn chart(
    b: &mut Brush,
    c: &Cx<'_>,
    hits: &mut Hits,
    (cx, y): (f32, f32),
    f: Option<&Fingering>,
) {
    let (m, p, k) = (c.m, c.p, c.m.k);
    for (top, h, key) in [
        (y, 112.0, "halitus.hand.left"),
        (y + 118.0, 136.0, "halitus.hand.right"),
    ] {
        let r = m.r(cx - 49.0, top, 100.0, h);
        b.rrect(r, 8.0 * k, Fill::Solid(with_alpha(p.black, 0.34)));
        b.rrect_stroke(r, 8.0 * k, k, with_alpha(p.ivory, 0.26));
        let at = (cx + 1.0, top + 17.0);
        put(
            b,
            c,
            sans(12.0, p.said, false),
            at,
            Align2::CENTER_CENTER,
            &t(key),
        );
    }
    for (name, [dx, dy, w, h]) in PLACES {
        let on = f.is_some_and(|f| f.holds(name));
        let (ring, fill) = if on {
            (p.lit, p.lit)
        } else {
            (p.ivory, p.chart)
        };
        let r = Rect::from_center_size(m.p(cx + dx, y + dy), egui::vec2(w, h) * k);
        let (round, line) = if w == h {
            (0.5 * w, 1.5)
        } else {
            (0.5 * w.min(h), 1.3)
        };
        let out = r.expand(0.5 * line * k);
        b.rrect(out, (round + 0.5 * line) * k, Fill::Solid(ring));
        let within = r.shrink(0.5 * line * k);
        b.rrect(within, (round - 0.5 * line) * k, Fill::Solid(fill));
        hits.note(format!("finger.{name}"), r);
        if on {
            hits.fingers.push(name);
        }
    }
    debug_assert_eq!(PLACES.len(), TOUCHES.len());
    let (x, top, w, h) = CHART;
    hits.note("chart", m.r(cx + x, y + top, w, h));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The chart has a place for each touch, inside its hand's ground, and none over another.
    #[test]
    fn the_chart_has_every_touch_once() {
        let mut names: Vec<_> = PLACES.iter().map(|(n, _)| *n).collect();
        let mut want = TOUCHES.to_vec();
        names.sort();
        want.sort();
        assert_eq!(names, want);
        let rect = |[x, y, w, h]: [f32; 4]| {
            Rect::from_center_size(egui::pos2(x, y), egui::vec2(w, h)).expand(0.7)
        };
        let hands = [
            Rect::from_min_size(egui::pos2(-49.0, 22.0), egui::vec2(100.0, 90.0)),
            Rect::from_min_size(egui::pos2(-49.0, 140.0), egui::vec2(100.0, 114.0)),
        ];
        for (i, (name, a)) in PLACES.iter().enumerate() {
            let a = rect(*a);
            assert!(hands.iter().any(|h| h.contains_rect(a)), "{name}");
            for (other, z) in &PLACES[i + 1..] {
                assert!(!a.intersects(rect(*z)), "{name} over {other}");
            }
        }
    }
}
