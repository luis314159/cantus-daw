//! The chosen point's settings, in a strip over the glass (nothing covers the curve): its
//! number, its level and its place; from the strip's other end the segment that starts at
//! it — its shape, as six keys, and its tension.

use super::super::{curve, curve_points, State};
use super::parts::{board_x, cap, cap_width, disc, keys, reading, under, Keys, Mark, Pen, Sign};
use crate::kit::cell::CellLook;
use crate::kit::color::with_alpha;
use crate::kit::hint::{self, Caps};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State as Look, Style};
use crate::views::fx::board::{self as bd, Words};
use crate::views::fx::host::FxHost;
use crate::views::fx::{controls, frame, modfx};
use cantus_core::fx::fluctus::point_keys;
use cantus_dsp::fluctus::FluctusSettings;
use egui::{pos2, Align2, Color32, Pos2, Rect};
use std::fmt::Write as _;

/// The strip's place, its words' baseline and its wells' top and height.
const STRIP: (f32, f32, f32, f32) = (210.0, 50.0, 762.0, 34.0);
const WORDS: f32 = 71.0;
const WELL: (f32, f32) = (56.0, 22.0);
/// Its words: their size and the space between letters, a share of it.
const SAID: (f32, f32) = (11.0, 0.08);
/// The six keys' width, all together.
const KEYS: f32 = 192.0;
/// A segment that holds its level has nothing to bend.
const HOLD: u8 = 2;

/// The segment shapes' names, by index (the automation editor's six).
const SEGMENT_KEYS: [&str; 6] = [
    "fluctus.shape.0",
    "fluctus.shape.1",
    "fluctus.shape.2",
    "fluctus.shape.3",
    "fluctus.shape.4",
    "fluctus.shape.5",
];

/// A position in the cycle as a note value from the cycle's start: `x` of a cycle of `cb`
/// beats («3/32»), or its share of the cycle where no note value says it.
pub fn note_at(x: f32, cb: f32, out: &mut String) {
    let whole = x * cb / 4.0;
    if whole.abs() < 1e-5 {
        out.push('0');
        return;
    }
    for d in [1u32, 2, 4, 8, 16, 32, 64, 3, 6, 12, 24, 48, 96] {
        let n = whole * d as f32;
        if (n - n.round()).abs() < 1e-3 {
            let (mut a, mut b) = (n.round() as u32, d);
            let g = gcd(a, b);
            a /= g;
            b /= g;
            if b == 1 {
                let _ = write!(out, "{a}");
            } else {
                let _ = write!(out, "{a}/{b}");
            }
            return;
        }
    }
    let _ = write!(out, "{:.0} %", x * 100.0);
}

fn gcd(a: u32, b: u32) -> u32 {
    if b == 0 {
        a.max(1)
    } else {
        gcd(b, a % b)
    }
}

/// A value's well that is its whole cell.
pub(super) fn whole(rect: Rect, _s: &Style) -> Rect {
    rect
}

/// A well that is a parameter's cell: drag it, type in it, learn it (the kit's cell). With
/// `off`, out of use: dim, nothing under the hand, and its tip says why.
pub(super) fn well_param(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    pen: Pen<'_>,
    (key, pill): (&'static str, controls::Pill<'_>),
    r: Rect,
    size: f32,
    off: Option<&'static str>,
) {
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: Look, l: &CellLook<'_>| {
        reading(b, pen, rect, st, l.value, size);
        if st.focused {
            focus_ring(b, rect, 3.5 * pen.m.k, s);
        }
    };
    let Some(why) = off else {
        bd::knob(ui, pen.s, host, key, pill, r, whole, &paint);
        return;
    };
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
    child.disable();
    bd::knob(&mut child, pen.s, host, key, pill, r, whole, &paint);
    if ui.rect_contains_pointer(r) {
        let name = host
            .spec()
            .param(key)
            .map_or("", |i| frame::tr(i.label_key));
        hint::set_text(ui.ctx(), name, frame::tr(why), Caps::NONE);
    }
}

/// Where the strip's parts stand once its words are measured, x on the board.
struct Places {
    level: f32,
    at: f32,
    keys: f32,
    tension: f32,
}

/// The strip, and everything on it.
pub(super) fn strip(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    pen: Pen<'_>,
    fs: &FluctusSettings,
    cb: f32,
) {
    let (m, p) = (pen.m, pen.p);
    let chosen = curve::marked_point(st, fs);
    st.selected = chosen;
    with_brush(ui.painter(), |b| {
        let r = m.r(STRIP.0, STRIP.1, STRIP.2, STRIP.3);
        b.rrect(r, 5.0 * m.k, Fill::Solid(p.ground));
        b.rrect_stroke(r, 5.0 * m.k, m.k, p.well_edge);
        under(b, r, 6.0, 0.8, pen.lip(), m.k);
    });
    let Some(n) = chosen else {
        with_brush(ui.painter(), |b| {
            let words = Words::new(11.5, p.label).weight(Weight::Medium);
            let at = (STRIP.0 + 14.0, WORDS);
            let said = Src::Key("fluctus.no_point");
            words.put(b, pen.s, m, at, 500.0, Align2::LEFT_CENTER, said);
        });
        return;
    };
    let names = point_keys()[n];
    let hold = fs.points[n].is_some_and(|q| q.shape == HOLD);
    let (pts, count) = curve_points(fs);
    let place = pts[..count].iter().position(|(i, _)| *i == n).unwrap_or(0) + 1;
    let places = with_brush(ui.painter(), |b| words(b, pen, place, hold));
    let hits = &mut st.face.hits;
    let (y, h) = WELL;
    hits.level = m.r(places.level, y, 58.0, h);
    hits.at = m.r(places.at, y, 54.0, h);
    hits.tension = m.r(places.tension, y, 62.0, h);
    let level = (names[2], &modfx::pct_pill as controls::Pill<'_>);
    well_param(host, ui, pen, level, hits.level, 12.5, None);
    let at = |v: f32, out: &mut String| note_at(v, cb, out);
    well_param(host, ui, pen, (names[1], &at), hits.at, 12.5, None);
    let idle = hold.then_some("fluctus.tension.idle");
    let tension = (names[3], &signed as controls::Pill<'_>);
    well_param(host, ui, pen, tension, hits.tension, 12.5, idle);
    segments(host, ui, pen, names[4], places.keys, &mut hits.segments);
}

/// A tension as it reads: its sign (a true minus, U+2212), none at zero.
fn signed(v: f32, out: &mut String) {
    let sign = match v {
        v if v < -0.004 => "\u{2212}",
        v if v > 0.004 => "+",
        _ => "",
    };
    let _ = write!(out, "{sign}{:.2}", v.abs());
}

/// The strip's words and the point's disc; where the wells and the keys go beside them.
fn words(b: &mut Brush, pen: Pen<'_>, place: usize, hold: bool) -> Places {
    let (m, p) = (pen.m, pen.p);
    let (x, y, w, _) = STRIP;
    let say = |b: &mut Brush, x: f32, ink: Color32, key: &'static str| {
        let r = cap(
            b,
            pen,
            (x, WORDS),
            120.0,
            Align2::LEFT_CENTER,
            SAID,
            ink,
            key,
        );
        board_x(m, r.right())
    };
    // The point, from the left.
    let point = say(b, x + 14.0, p.label, "fluctus.strip.point") + 17.0;
    disc(b, pen, m.p(point, y + 17.0), place, p.acc);
    let level = say(b, point + 24.0, p.label, "fluctus.strip.level") + 8.0;
    let at = say(b, level + 58.0 + 14.0, p.label, "fluctus.strip.at") + 8.0;
    // The segment that starts at it, from the right.
    let tension = x + w - 6.0 - 62.0;
    let word = tension - 8.0 - cap_width(b, pen, SAID, "fluctus.strip.tension");
    let ink = if hold { p.dim } else { p.label };
    say(b, word, ink, "fluctus.strip.tension");
    let keys = word - 16.0 - KEYS;
    let segment = keys - 10.0 - cap_width(b, pen, SAID, "fluctus.strip.segment");
    say(b, segment, p.label, "fluctus.strip.segment");
    // A rule between the two, in the middle of what is left.
    let mid = m.p((at + 54.0 + segment) * 0.5, y);
    let (y0, y1) = (mid.y + 8.0 * m.k, mid.y + 26.0 * m.k);
    b.vline(mid.x, y0, y1, m.k, with_alpha(p.dim, 0.45));
    Places {
        level,
        at,
        keys,
        tension,
    }
}

/// The segment's shape: six keys, each its own picture.
fn segments(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    pen: Pen<'_>,
    key: &'static str,
    x: f32,
    hits: &mut [Rect; 6],
) {
    let now = host.spec().get(key).round().max(0.0) as usize;
    const SIGNS: [Sign; 6] = [curved, bowed, held, stairs, pulse, wave];
    let marks: [Mark; 6] =
        std::array::from_fn(|i| Mark::Sign(SIGNS[i], frame::tr(SEGMENT_KEYS[i])));
    let q = Keys {
        id: "fluctus-seg",
        at: (x, WELL.0, KEYS, WELL.1),
        widths: &[KEYS / 6.0; 6],
        marks: &marks,
        on: Some(now),
        size: 11.0,
        glass: false,
    };
    let (picked, resps) = keys(ui, pen, &q, hits);
    let name = frame::tr("fx.fluctus.p.s");
    let mut learnt = false;
    for (i, resp) in resps.iter().enumerate() {
        learnt |= controls::stepped_offer(ui, pen.s, host, key, name, resp);
        if resp.hovered() {
            let word = frame::tr(SEGMENT_KEYS[i]);
            hint::set_text(ui.ctx(), word, frame::tr("fluctus.segment_tip"), Caps::NONE);
        }
    }
    if let (Some(i), false) = (picked, learnt) {
        if i != now {
            host.set(key, i as f32, None);
        }
    }
}

// ---- the segments' signs, round the middle of their key ----------------------------------

/// A curve through the ends and handles of a Bézier (points from the key's middle).
fn bend(b: &mut Brush, c: Pos2, q: [(f32, f32); 4], ink: Color32, k: f32) {
    const N: usize = 14;
    let pts: [Pos2; N + 1] = std::array::from_fn(|i| {
        let t = i as f32 / N as f32;
        let o = 1.0 - t;
        let w = [o * o * o, 3.0 * o * o * t, 3.0 * o * t * t, t * t * t];
        let (x, y) = q
            .iter()
            .zip(w)
            .fold((0.0, 0.0), |a, (q, w)| (a.0 + q.0 * w, a.1 + q.1 * w));
        pos2(c.x + x * k, c.y + y * k)
    });
    b.polyline(&pts, 1.6 * k, ink);
}

/// A line of straight steps (points from the key's middle).
fn steps<const N: usize>(b: &mut Brush, c: Pos2, q: [(f32, f32); N], ink: Color32, k: f32) {
    let pts = q.map(|(x, y)| pos2(c.x + x * k, c.y + y * k));
    b.polyline(&pts, 1.6 * k, ink);
}

fn curved(b: &mut Brush, c: Pos2, ink: Color32, k: f32) {
    let q = [(-8.0, 6.0), (-6.0, -4.0), (-1.0, -6.0), (8.0, -6.0)];
    bend(b, c, q, ink, k);
}

fn bowed(b: &mut Brush, c: Pos2, ink: Color32, k: f32) {
    let q = [(-8.0, 6.0), (2.0, 6.0), (-2.0, -6.0), (8.0, -6.0)];
    bend(b, c, q, ink, k);
}

fn held(b: &mut Brush, c: Pos2, ink: Color32, k: f32) {
    let q = [(-8.0, 6.0), (0.0, 6.0), (0.0, -6.0), (8.0, -6.0)];
    steps(b, c, q, ink, k);
}

fn stairs(b: &mut Brush, c: Pos2, ink: Color32, k: f32) {
    let q = [
        (-8.0, 6.0),
        (-4.0, 6.0),
        (-4.0, 2.0),
        (0.0, 2.0),
        (0.0, -2.0),
        (4.0, -2.0),
        (4.0, -6.0),
        (8.0, -6.0),
    ];
    steps(b, c, q, ink, k);
}

fn pulse(b: &mut Brush, c: Pos2, ink: Color32, k: f32) {
    let q = [
        (-8.0, 6.0),
        (-5.0, 6.0),
        (-5.0, -6.0),
        (-1.0, -6.0),
        (-1.0, 6.0),
        (2.0, 6.0),
        (2.0, -6.0),
        (6.0, -6.0),
        (6.0, 6.0),
        (8.0, 6.0),
    ];
    steps(b, c, q, ink, k);
}

fn wave(b: &mut Brush, c: Pos2, ink: Color32, k: f32) {
    let pts: [Pos2; 21] = std::array::from_fn(|i| {
        let t = i as f32 / 20.0;
        let y = cantus_dsp::math::sin(std::f32::consts::TAU * t) * -5.5;
        pos2(c.x + (-8.0 + 16.0 * t) * k, c.y + y * k)
    });
    b.polyline(&pts, 1.6 * k, ink);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_tension_reads_with_a_true_minus_and_no_sign_at_zero() {
        let say = |v: f32| {
            let mut out = String::new();
            signed(v, &mut out);
            out
        };
        assert_eq!(say(-0.6), "\u{2212}0.60");
        assert_eq!(say(0.25), "+0.25");
        assert_eq!(say(0.0), "0.00");
        assert_eq!(say(-0.001), "0.00");
    }

    #[test]
    fn a_place_reads_as_a_note_value() {
        let say = |x: f32, cb: f32| {
            let mut out = String::new();
            note_at(x, cb, &mut out);
            out
        };
        assert_eq!(say(0.0, 1.0), "0");
        assert_eq!(say(0.5, 1.0), "1/8");
        assert_eq!(say(2.0, 1.0), "1/2");
        assert_eq!(say(0.375, 1.0), "3/32");
        assert_eq!(say(0.33, 1.0), "33 %");
    }
}
