//! Tonsor's displays: the wave under the blade, the cut of the last five seconds hanging
//! below it, the curve, the numbers and the meters. Places and strokes are the board's
//! (`tools/design/r51polish/tonsor.py`), in points of its 1000 × 640 window.

use super::super::CURVE_KEYS;
use super::{Now, Point, Strip, Wave, PER, WAVE};
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::TonsorInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use crate::views::fx::board::{Map, Words};
use crate::views::fx::{board_parts as parts, frame};
use cantus_dsp::dynfx_follow::to_db;
use cantus_dsp::math::db_to_gain;
use cantus_dsp::tonsor::{shape, TonsorSettings};
use egui::{pos2, Align2, Pos2, Rect};
use std::fmt::Write as _;

/// The wave's pane, and the plot in it: its left and right, its middle, the height of full
/// scale and how far past it the wave is drawn, in full scales.
const PANE: (f32, f32, f32, f32) = (25.0, 49.0, 655.0, 245.0);
const X0: f32 = 71.0;
pub(super) const X1: f32 = 620.0;
pub(super) const MID: f32 = 180.0;
pub(super) const FULL: f32 = 72.0;
const LIM: f32 = 1.36;
/// Its own time's words: their baseline, and the least there is from one to the next.
const TIMES: f32 = 290.5;
const APART: f32 = 90.0;
/// The strip's pane — its own, for its five seconds are not the wave's third of one — and
/// the strip in it, from its zero down to its foot.
const STRIP: (f32, f32, f32, f32) = (25.0, 302.0, 655.0, 65.0);
const TOP: f32 = 309.0;
const FOOT: f32 = 345.0;
/// The curve's pane, its plot's corner and side, and its range, dBFS.
const CURVE: (f32, f32, f32, f32) = (690.0, 49.0, 172.0, 172.0);
const PLOT: (f32, f32, f32) = (725.0, 76.0, 124.0);
const SPAN: (f32, f32) = (-24.0, 6.0);
/// The meters: their top and height, and the levels at their foot and top, dBFS.
const BAR: (f32, f32) = (50.0, 258.0);
pub(super) const FLOOR_DB: f32 = -42.0;
const ROOF_DB: f32 = 3.0;

/// The wave's plot, on screen.
pub(super) fn wave_rect(m: &Map) -> Rect {
    m.r(X0, MID - LIM * FULL, X1 - X0, 2.0 * LIM * FULL)
}

/// The strip's plot, on screen.
pub(super) fn strip_rect(m: &Map) -> Rect {
    m.r(X0, TOP, X1 - X0, FOOT - TOP)
}

/// A value of the wave as a height on the board.
pub(super) fn y_of(v: f32) -> f32 {
    MID - v.clamp(-LIM, LIM) * FULL
}

/// The board's x of a screen x.
fn board_x(m: &Map, x: f32) -> f32 {
    (x - m.p(0.0, 0.0).x) / m.k
}

/// The boards' axis figures.
fn axis(p: &TonsorInk) -> Words {
    Words::new(11.0, p.axis).mono()
}

/// A dark pane, a hair of black round it.
fn pane(b: &mut Brush, m: &Map, p: &TonsorInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let r = m.r(x, y, w, h);
    b.rrect(r.expand(m.k), 5.0 * m.k, Fill::Solid(p.black));
    b.rrect(r, 4.5 * m.k, Fill::V(p.scope_t, p.scope_b));
}

/// The wave and the blade over it: in, out and what was taken between them.
#[allow(clippy::too_many_arguments)]
pub(super) fn scope(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TonsorInk,
    ts: &TonsorSettings,
    wave: &Wave,
    sr: f32,
    buf: &mut String,
) {
    let k = m.k;
    pane(b, m, p, PANE);
    let (left, right) = (m.p(X0, 0.0).x, m.p(X1, 0.0).x);
    let y = |v: f32| m.p(0.0, y_of(v)).y;
    let c = db_to_gain(ts.ceiling_db.min(0.0));
    // Over the blade nothing leaves: the ground there is a shade warmer.
    for (a, z) in [(LIM, c), (-c, -LIM)] {
        let r = Rect::from_min_max(pos2(left, y(a)), pos2(right, y(z)));
        b.rect(r, Fill::Solid(with_alpha(p.red, 0.05)));
    }
    // A line every 50 ms from the right edge, and at 0, −6 and −12 dB each side.
    let div = division(sr);
    let mut x = X1;
    while x >= X0 - 0.1 {
        b.vline(m.p(x, 0.0).x, y(LIM), y(-LIM), k, p.grid);
        x -= div;
    }
    for v in [1.0, 0.5, 0.25, -0.25, -0.5, -1.0] {
        b.hline(left, right, y(v), k, p.grid);
    }
    b.hline(left, right, y(0.0), k, p.grid_hi);
    for (v, word) in [
        (1.0, "0"),
        (0.5, "\u{2212}6"),
        (0.25, "\u{2212}12"),
        (0.0, "\u{2212}\u{221e}"),
        (-0.25, "\u{2212}12"),
        (-0.5, "\u{2212}6"),
        (-1.0, "0"),
    ] {
        let at = (X0 - 8.0, y_of(v) + 4.0);
        axis(p).put(b, s, m, at, 36.0, Align2::RIGHT_CENTER, Src::Str(word));
    }
    times(b, s, m, p, div, buf);
    trace(b, m, p, wave, c);
    // The blade: steel over its own shadow, on both sides; the upper one runs to its handle.
    for (v, over) in [(c, 3.0), (-c, 0.0)] {
        let shadow = with_alpha(p.black, 0.55);
        b.hline(left, right, y(v) + 1.2 * k, 1.4 * k, shadow);
        b.hline(left, right + over * k, y(v), 1.5 * k, p.steel);
    }
    legend(b, s, m, p, ts.delta);
}

/// How wide 50 ms of the wave are at the rate `sr`, in points of the board.
pub(super) fn division(sr: f32) -> f32 {
    let step = (X1 - X0) / (WAVE - 1) as f32;
    (0.05 * sr / PER as f32 * step).max(8.0)
}

/// The lines of the wave that say their time, back from now: every so many divisions, and
/// how many of them the plot holds.
pub(super) fn timed(div: f32) -> (usize, usize) {
    let every = (APART / div).ceil().max(1.0);
    (every as usize, ((X1 - X0) / (div * every)) as usize)
}

/// The wave's own time under it, on its lines: now, and how many milliseconds before.
fn times(b: &mut Brush, s: &Style, m: &Map, p: &TonsorInk, div: f32, buf: &mut String) {
    let (every, n) = timed(div);
    for i in 1..=n {
        let back = i * every;
        buf.clear();
        let _ = write!(buf, "\u{2212}{}\u{a0}ms", back * 50);
        let at = (X1 - back as f32 * div, TIMES);
        axis(p).put(b, s, m, at, 80.0, Align2::CENTER_CENTER, Src::Str(buf));
    }
    let now = Src::Key("face.tonsor.now");
    axis(p).put(b, s, m, (X1, TIMES), 60.0, Align2::RIGHT_CENTER, now);
}

/// The sound itself: what was taken in red, what leaves as a body of orange light with the
/// trace as its edge, and the input as a hairline over both.
fn trace(b: &mut Brush, m: &Map, p: &TonsorInk, wave: &Wave, c: f32) {
    let k = m.k;
    let (points, from) = (wave.points(), wave.from());
    let n = WAVE - from;
    let step = (X1 - X0) / (WAVE - 1) as f32;
    let line = |f: &dyn Fn(&Point) -> f32| -> [Pos2; WAVE] {
        std::array::from_fn(|i| m.p(X0 + i as f32 * step, f(&points[i])))
    };
    // What the red covers is input minus output (`Point::taken`), hung from the input.
    let up_in = line(&|q| y_of(q.in_hi.max(0.0)));
    let up_cut = line(&|q| y_of(q.in_hi.max(0.0) - q.taken().0));
    let down_in = line(&|q| y_of(q.in_lo.min(0.0)));
    let down_cut = line(&|q| y_of(q.in_lo.min(0.0) + q.taken().1));
    let red = with_alpha(p.red, 0.92);
    b.between(&up_in[from..], &up_cut[from..], red);
    b.between(&down_cut[from..], &down_in[from..], red);
    // The body: brightest at the blade, faint in the middle.
    let light = |v: f32| with_alpha(p.orange, 0.22 + 0.53 * (v.abs() / c.max(1e-3)).min(1.0));
    b.grid(n, 3, |i, j| {
        let q = &points[from + i];
        let v = match j {
            0 => q.out_hi.max(0.0),
            1 => 0.0,
            _ => q.out_lo.min(0.0),
        };
        (m.p(X0 + (from + i) as f32 * step, y_of(v)), light(v))
    });
    let faint = with_alpha(p.in_line, 0.55);
    let (hi, lo) = (line(&|q| y_of(q.in_hi)), line(&|q| y_of(q.in_lo)));
    parts::runs(
        n,
        |i| points[from + i].in_hi.abs() < LIM,
        |r| b.polyline(&hi[from..][r], k, faint),
    );
    parts::runs(
        n,
        |i| points[from + i].in_lo.abs() < LIM,
        |r| b.polyline(&lo[from..][r], k, faint),
    );
    let top = line(&|q| y_of(q.out_hi) - 0.7);
    let foot = line(&|q| y_of(q.out_lo) + 0.7);
    let (top, foot) = (&top[from..], &foot[from..]);
    parts::bloom_line(b, top, 1.6, p.orange, p.glow, k);
    parts::bloom_line(b, foot, 1.6, p.orange, p.glow, k);
    b.between(top, foot, p.out_line);
    b.polyline(top, 0.9 * k, p.out_line);
    b.polyline(foot, 0.9 * k, p.out_line);
}

/// What each thing drawn is, and how long a division lasts — or, with Δ on, what is heard.
fn legend(b: &mut Brush, s: &Style, m: &Map, p: &TonsorInk, delta: bool) {
    let k = m.k;
    let y = 69.0;
    let words = Words::new(11.5, p.s_ink).weight(Weight::Medium);
    let mut x = X0;
    for (i, key) in ["face.tonsor.out", "face.tonsor.taken", "face.tonsor.in"]
        .into_iter()
        .enumerate()
    {
        let r = m.r(x, y - 9.0, 13.0, 10.0);
        let mut to = 19.0;
        match i {
            0 => {
                b.rrect(r, k, Fill::Solid(with_alpha(p.orange, 0.45)));
                b.hline(r.left(), r.right(), r.top(), 2.0 * k, p.out_line);
            }
            1 => b.rrect(r, k, Fill::Solid(p.red)),
            _ => {
                let (a, z) = (m.p(x, y - 4.0), m.p(x + 14.0, y - 4.0));
                b.segment(a, z, 1.4 * k, p.in_line, true);
                to = 20.0;
            }
        }
        let at = (x + to, y);
        let d = words.put(b, s, m, at, 120.0, Align2::LEFT_CENTER, Src::Key(key));
        x = board_x(m, d.right()) + 14.0;
    }
    if delta {
        let key = "face.tonsor.delta_badge";
        parts::delta_tag(b, s, m, (X1, y), p.badge, p.red, p.badge_ink, key);
    } else {
        let words = Words::new(11.0, p.axis).weight(Weight::Medium);
        let key = Src::Key("face.tonsor.division");
        words.put(b, s, m, (X1, y), 200.0, Align2::RIGHT_CENTER, key);
    }
}

/// How much was taken off over the last five seconds, hanging from its zero, in its own pane.
pub(super) fn strip(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TonsorInk,
    strip: &Strip,
    buf: &mut String,
) {
    let k = m.k;
    pane(b, m, p, STRIP);
    let (left, right) = (m.p(X0, 0.0).x, m.p(X1, 0.0).x);
    let range = strip.range();
    let y = |v: f32| m.p(0.0, TOP + (FOOT - TOP) * (v / range).min(1.0)).y;
    let cut = strip.max() > 5e-3;
    if cut {
        // (With nothing cut the strip says so on this line's place: no line under its words.)
        b.hline(left, right, y(range * 0.5), k, p.grid);
    }
    b.hline(left, right, y(range), k, p.grid);
    if cut {
        let mut pts = [Pos2::ZERO; Strip::N];
        let mut share = [0.0f32; Strip::N];
        for (i, v) in strip.iter().enumerate() {
            let x = X0 + (X1 - X0) * i as f32 / (Strip::N - 1) as f32;
            pts[i] = pos2(m.p(x, 0.0).x, y(v));
            share[i] = (v / range).min(1.0);
        }
        let top = y(0.0);
        b.grid(Strip::N, 2, |i, j| {
            let (at, f) = if j == 0 {
                (pos2(pts[i].x, top), 0.0)
            } else {
                (pts[i], share[i])
            };
            (at, with_alpha(p.red, 0.35 + 0.60 * f))
        });
        b.polyline(&pts, 1.2 * k, p.cut_line);
    } else {
        let words = Words::new(11.0, p.axis).weight(Weight::Medium);
        let at = ((X0 + X1) * 0.5, (TOP + FOOT) * 0.5 + 4.0);
        let key = Src::Key("tonsor.idle");
        words.put(b, s, m, at, X1 - X0 - 12.0, Align2::CENTER_CENTER, key);
    }
    b.hline(left, right, y(0.0), k, p.grid_hi);
    let at = (X0 - 8.0, TOP + 4.0);
    axis(p).put(b, s, m, at, 36.0, Align2::RIGHT_CENTER, Src::Str("0"));
    buf.clear();
    let _ = write!(buf, "\u{2212}{range:.0}");
    let at = (X0 - 8.0, FOOT + 4.0);
    axis(p).put(b, s, m, at, 36.0, Align2::RIGHT_CENTER, Src::Str(buf));
    let name = parts::caps(11.0, p.cut_ink, 0.04);
    let at = (X1 + 9.0, TOP + 4.0);
    let key = Src::Key("face.tonsor.m_cut");
    name.put(b, s, m, at, 50.0, Align2::LEFT_CENTER, key);
    for i in 0..6 {
        let x = X0 + (X1 - X0) * i as f32 / 5.0;
        let (a, z) = (m.p(x, FOOT + 2.0), m.p(x, FOOT + 5.0));
        b.vline(a.x, a.y, z.y, k, p.axis);
        let align = match i {
            0 => Align2::LEFT_CENTER,
            5 => Align2::RIGHT_CENTER,
            _ => Align2::CENTER_CENTER,
        };
        buf.clear();
        let _ = write!(buf, "\u{2212}{}\u{a0}s", 5 - i);
        let word = if i == 5 {
            Src::Key("face.tonsor.now")
        } else {
            Src::Str(buf.as_str())
        };
        axis(p).put(b, s, m, (x, FOOT + 16.0), 60.0, align, word);
    }
}

/// The light along the scope's top.
pub(super) fn sheen(b: &mut Brush, m: &Map, p: &TonsorInk) {
    let r = m.r(PANE.0, PANE.1, PANE.2, 26.0);
    let light = Fill::V(with_alpha(p.white, 0.055), with_alpha(p.white, 0.0));
    b.rrect(r, 4.5 * m.k, light);
}

/// What the blade's curve does to a level reaching it, dBFS in and out: the DSP's own
/// [`shape`], after Drive and before Output and the match, as the wave is drawn.
pub(super) fn bent(ts: &TonsorSettings, db: f32) -> f32 {
    let c = db_to_gain(ts.ceiling_db.min(0.0));
    let knee = c * db_to_gain(-ts.knee_db.max(0.0));
    to_db(shape(db_to_gain(db), knee, c, ts.curve))
}

/// The curve, dB in to dB out: the straight line, the curve, the red it takes between them,
/// where its knee begins, and the dot where the input is now.
pub(super) fn curve(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TonsorInk,
    ts: &TonsorSettings,
    now: &Now,
    buf: &mut String,
) {
    let k = m.k;
    pane(b, m, p, CURVE);
    buf.clear();
    let _ = write!(
        buf,
        "{} \u{b7} {} {:.0} dB",
        frame::tr(CURVE_KEYS[ts.curve as usize]),
        frame::tr("fx.tonsor.knee"),
        ts.knee_db
    );
    let title = Words::new(11.5, p.s_ink).weight(Weight::Medium);
    let at = (CURVE.0 + CURVE.2 * 0.5, CURVE.1 + 18.0);
    let wide = CURVE.2 - 8.0;
    title.put(b, s, m, at, wide, Align2::CENTER_CENTER, Src::Str(buf));
    let (px, py, q) = PLOT;
    let (lo, hi) = SPAN;
    let fx = |db: f32| px + q * (db - lo) / (hi - lo);
    let fy = |db: f32| py + q - q * (db.clamp(lo, hi) - lo) / (hi - lo);
    let plot = m.r(px, py, q, q);
    for db in [-18.0, -12.0, -6.0, 0.0] {
        let at = m.p(fx(db), fy(db));
        b.vline(at.x, plot.top(), plot.bottom(), k, p.grid);
        b.hline(plot.left(), plot.right(), at.y, k, p.grid);
    }
    b.rrect_stroke(plot, 0.0, k, p.grid_hi);
    const N: usize = 91;
    let db_of = |i: usize| lo + (hi - lo) * i as f32 / (N - 1) as f32;
    let out: [f32; N] = std::array::from_fn(|i| bent(ts, db_of(i)));
    let line: [Pos2; N] = std::array::from_fn(|i| m.p(fx(db_of(i)), fy(db_of(i))));
    let bend: [Pos2; N] = std::array::from_fn(|i| m.p(fx(db_of(i)), fy(out[i])));
    b.between(&line, &bend, with_alpha(p.red, 0.42));
    let knee = ts.ceiling_db.min(0.0) - ts.knee_db;
    if ts.knee_db > 0.05 && knee > lo {
        let foot = [m.p(fx(knee), fy(knee)), m.p(fx(knee), py + q)];
        let ink = with_alpha(p.axis, 0.8);
        b.dashed(&foot, k, ink, 2.0 * k, 3.0 * k);
    }
    let straight = [line[0], line[N - 1]];
    b.dashed(&straight, k, p.diag, 3.0 * k, 3.0 * k);
    parts::runs(
        N,
        |i| out[i] >= lo,
        |r| {
            parts::bloom_line(b, &bend[r.clone()], 3.4, p.orange, p.glow, k);
            b.polyline(&bend[r], 2.2 * k, p.orange);
        },
    );
    let at = now.in_db.min(hi);
    if at > lo && bent(ts, at) >= lo {
        let dot = m.p(fx(at), fy(bent(ts, at)));
        b.dot(dot, 5.6 * k, with_alpha(p.black, 0.5));
        b.dot(dot, 4.0 * k, p.white);
    }
    for db in [-24.0f32, -12.0, 0.0] {
        let word = match db as i32 {
            -24 => "\u{2212}24",
            -12 => "\u{2212}12",
            _ => "0",
        };
        let first = db <= lo;
        let x = fx(db) + if first { 4.0 } else { 0.0 };
        let at = (x, py + q + 13.0);
        axis(p).put(b, s, m, at, 36.0, Align2::CENTER_CENTER, Src::Str(word));
        if !first {
            let at = (px - 6.0, fy(db) + 4.0);
            axis(p).put(b, s, m, at, 26.0, Align2::RIGHT_CENTER, Src::Str(word));
        }
    }
}

/// The numbers of now, on the card: the cut, the share of samples changed, the overs a
/// second, the guard's own work.
pub(super) fn numbers(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TonsorInk,
    now: &Now,
    buf: &mut String,
) {
    let (x, w) = (690.0, 172.0);
    for i in 0..4 {
        let y = 242.0 + 25.0 * i as f32;
        buf.clear();
        let (key, unit) = match i {
            0 => {
                let _ = write!(buf, "{:.1}", now.cut);
                ("face.tonsor.cut_now", Src::Str("dB"))
            }
            1 => {
                let _ = write!(buf, "{:.1}", now.share * 100.0);
                ("tonsor.m.clipped", Src::Str("%"))
            }
            2 => {
                let _ = write!(buf, "{:.0}", now.overs);
                ("tonsor.m.overs", Src::Key("tonsor.m.per_second"))
            }
            _ => {
                let _ = write!(buf, "{:.2}", now.guard);
                ("tonsor.m.guard", Src::Str("dB"))
            }
        };
        let name = parts::caps(11.0, p.dim, 0.02);
        let at = (x + 2.0, y);
        name.put(b, s, m, at, 104.0, Align2::LEFT_CENTER, Src::Key(key));
        let value = if i == 0 {
            Words::new(12.5, p.red_t).mono_semibold()
        } else {
            Words::new(12.5, p.ink).mono_strong()
        };
        let at = (x + w - 22.0, y);
        value.put(b, s, m, at, 46.0, Align2::RIGHT_CENTER, Src::Str(buf));
        let small = Words::new(11.0, p.dim).weight(Weight::Medium);
        let at = (x + w - 18.0, y);
        small.put(b, s, m, at, 20.0, Align2::LEFT_CENTER, unit);
        if i < 3 {
            let (a, z) = (m.p(x, y + 8.5), m.p(x + w, y + 8.5));
            b.hline(a.x, z.x, a.y, m.k, with_alpha(p.legend, 0.28));
        }
    }
}

/// The meters: in (at the blade) and out, a segment a decibel, and the cut hanging from
/// 0 dB on the same scale.
pub(super) fn meters(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TonsorInk,
    now: &Now,
    buf: &mut String,
) {
    let k = m.k;
    let (top, h) = BAR;
    let (x_in, x_out, x_cut) = (874.0, 914.0, 951.0);
    let span = ROOF_DB - FLOOR_DB;
    let y = |db: f32| top + 1.5 + (h - 3.0) * (1.0 - (db - FLOOR_DB) / span);
    let tube = |b: &mut Brush, x: f32| {
        let r = m.r(x, top, 12.0, h);
        b.rrect(r, 2.5 * k, Fill::Solid(p.meter_bg));
        b.rrect_stroke(r, 2.5 * k, k, p.black);
    };
    let n = span as i32;
    for (x, level, lit) in [
        (x_in, now.in_db.min(ROOF_DB), p.meter_in),
        (x_out, now.out_db, p.orange),
    ] {
        tube(b, x);
        for i in 0..n {
            let db = FLOOR_DB + i as f32;
            let ink = match (db + 0.5 <= level, db >= 0.0) {
                (false, _) => p.meter_off,
                (true, true) => p.red,
                (true, false) => lit,
            };
            let tall = (h - 3.0) / n as f32 - 1.3;
            let r = m.r(x + 2.0, y(db + 1.0) + 0.6, 8.0, tall);
            b.rrect(r, 0.5 * k, Fill::Solid(ink));
        }
    }
    tube(b, x_cut);
    if now.cut > 0.02 {
        let foot = y(-now.cut.min(-FLOOR_DB));
        let r = m.r(x_cut + 2.0, y(0.0), 8.0, foot - y(0.0));
        let ramp = Fill::V(mix(p.red, p.black, 0.25), p.cut_bar);
        b.rrect(r, 0.8 * k, ramp);
    }
    let figures = Words::new(11.0, p.dim).mono_strong();
    for db in [0i32, -6, -12, -24, -36] {
        buf.clear();
        if db < 0 {
            buf.push('\u{2212}');
        }
        let _ = write!(buf, "{}", db.abs());
        let yy = y(db as f32);
        let at = ((x_in + 12.0 + x_out) * 0.5, yy + 4.0);
        figures.put(b, s, m, at, 28.0, Align2::CENTER_CENTER, Src::Str(buf));
        let (a, z) = (m.p(x_out + 17.0, yy), m.p(x_cut - 5.0, yy));
        b.hline(a.x, z.x, a.y, k, with_alpha(p.dim, 0.55));
    }
    let name = parts::caps(11.0, p.label, 0.0);
    for (x, key) in [
        (x_in, "face.tonsor.m_in"),
        (x_out, "face.tonsor.m_out"),
        (x_cut, "face.tonsor.m_cut"),
    ] {
        let at = (x + 6.0, top + h + 16.0);
        name.put(b, s, m, at, 44.0, Align2::CENTER_CENTER, Src::Key(key));
    }
}
