//! The amplifier's chart (round 51): the chrome window, its paper ruled in dB and in
//! milliseconds, the two channels' level (or place, or the two halves) over two cycles as two
//! bodies of ink, the pens where the unit is now, and how deep it dips in the margin.

use super::super::super::board::{Map, Words};
use super::super::super::{frame, modfx};
use super::super::swing_of;
use super::{movement_at, Now};
use super::{Brush, Fill, Mode, Pos2, Rect, Style, TremorInk, TremorSettings};
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use cantus_dsp::math;
use cantus_dsp::modfx_lfo::{Rate, Shape};
use egui::{pos2, vec2, Align2, Color32};
use std::fmt::Write as _;

/// The chrome window and the paper in it, on the board.
const CHROME: (f32, f32, f32, f32) = (16.0, 40.0, 968.0, 258.0);
const PAPER: (f32, f32, f32, f32) = (24.0, 48.0, 952.0, 242.0);
/// The plot on the paper: the start and the end of the two cycles, full and silence.
const X0: f32 = 76.0;
const X1: f32 = 904.0;
const TOP: f32 = 86.0;
const BOT: f32 = 264.0;
/// The title row's baseline.
const TITLE: f32 = 68.0;
/// How many points a curve is drawn with.
const N: usize = 721;

/// A gain (or a place, 1 the right side) up the plot (board y).
fn y_of(g: f32) -> f32 {
    BOT - (BOT - TOP) * g
}

/// A place in the two cycles across the plot (board x).
fn x_of(c: f32) -> f32 {
    X0 + (X1 - X0) * 0.5 * c
}

/// The plot on screen.
pub(super) fn plot(m: &Map) -> Rect {
    m.r(X0, TOP, X1 - X0, BOT - TOP)
}

/// The two curves, worked out again only when a setting changes (or, for Random, when the
/// unit goes into its next pair of cycles).
#[derive(Debug, Default)]
pub(super) struct Curves {
    of: Option<(TremorSettings, f64)>,
    /// The left's and the right's height, 0 … 1.
    gains: Vec<[f32; 2]>,
    /// The same on screen.
    lines: [Vec<Pos2>; 2],
}

impl Curves {
    /// The curves of `ts` over the two cycles from `base`, laid on the board.
    pub(super) fn lay(&mut self, ts: &TremorSettings, base: f64, m: &Map) {
        // Every pair of cycles is alike but for the random steps.
        let base = if ts.lfo.shape == Shape::Random {
            base
        } else {
            0.0
        };
        let step = 2.0 / (N - 1) as f64;
        if self.of != Some((*ts, base)) {
            self.of = Some((*ts, base));
            self.gains.clear();
            self.gains.extend((0..N).map(|i| {
                let (l, r) = movement_at(ts, base + i as f64 * step);
                [0.5 + 0.5 * l, 0.5 + 0.5 * r]
            }));
        }
        for (side, line) in self.lines.iter_mut().enumerate() {
            line.clear();
            let gains = self.gains.iter().enumerate();
            line.extend(gains.map(|(i, g)| m.p(x_of(i as f32 * step as f32), y_of(g[side]))));
        }
    }

    /// Where the curves stand at `c` cycles.
    fn at(&self, c: f64) -> [f32; 2] {
        let last = self.gains.len().saturating_sub(1);
        let x = (c * 0.5 * last as f64).clamp(0.0, last as f64);
        let i = (x as usize).min(last.saturating_sub(1));
        let f = (x - i as f64) as f32;
        match (self.gains.get(i), self.gains.get(i + 1)) {
            (Some(a), Some(b)) => std::array::from_fn(|k| a[k] + (b[k] - a[k]) * f),
            _ => [0.5; 2],
        }
    }
}

/// Both channels move as one: one curve and one pen say it.
fn alike(ts: &TremorSettings) -> bool {
    ts.mode != Mode::Harmonic && ts.spread == 0.0
}

/// The chrome window and everything on its paper. Where the left pen stands (infinite with
/// no pen).
#[allow(clippy::too_many_arguments)]
pub(super) fn window(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TremorInk,
    ts: &TremorSettings,
    now: Option<Now>,
    bpm: f32,
    curves: &Curves,
    buf: &mut String,
) -> Pos2 {
    chrome(b, m, p);
    levels(b, s, m, p, ts.mode == Mode::Pan);
    times(b, s, m, p, ts, bpm, buf);
    bodies(b, m, p, ts, curves);
    let head = now.map(|n| pens(b, m, p, ts, n, curves));
    if ts.depth > 0.0 {
        dip(b, s, m, p, ts, buf);
    }
    title(b, s, m, p, ts, bpm, buf);
    glass(b, m, p);
    head.unwrap_or(pos2(f32::INFINITY, f32::INFINITY))
}

/// The chrome round the window: its shadow, its metal lit from above, a line of light inside
/// its edge, the dark rim, then the paper.
fn chrome(b: &mut Brush, m: &Map, p: &TremorInk) {
    let k = m.k;
    let (x, y, w, h) = CHROME;
    let inset = |by: f32| m.r(x + by, y + by, w - 2.0 * by, h - 2.0 * by);
    b.rrect_soft(
        inset(0.0).translate(vec2(0.0, 2.5 * k)),
        m.s(9.0),
        Fill::Solid(with_alpha(p.black, p.shade)),
        4.0 * k,
    );
    let metal = [
        (0.0, p.bezel0),
        (0.28, p.bezel1),
        (0.5, mix(p.bezel1, p.bezel0, 0.35)),
        (1.0, p.bezel2),
    ];
    b.rrect(inset(0.0), m.s(9.0), Fill::Stops(&metal));
    let lit = [
        (0.0, with_alpha(p.white, 0.95)),
        (0.3, with_alpha(p.white, 0.15)),
        (1.0, with_alpha(p.white, 0.35)),
    ];
    b.rrect(inset(0.7), m.s(8.5), Fill::Stops(&lit));
    b.rrect(inset(1.7), m.s(7.5), Fill::Stops(&metal));
    let edge = if p.light {
        p.bezel_line_l
    } else {
        p.bezel_line
    };
    b.rrect_stroke(inset(0.0), m.s(9.0), k, edge);
    b.rrect(inset(5.0), m.s(5.5), Fill::Solid(p.rim));
    let (x, y, w, h) = PAPER;
    b.rrect(m.r(x, y, w, h), m.s(3.0), Fill::V(p.paper0, p.paper1));
}

/// The sheet's fine squares, and the levels that mean something: dB, or the two sides.
fn levels(b: &mut Brush, s: &Style, m: &Map, p: &TremorInk, pan: bool) {
    let k = m.k;
    let (left, right) = (m.p(X0, 0.0).x, m.p(X1, 0.0).x);
    let (top, foot) = (m.p(0.0, TOP).y, m.p(0.0, BOT).y);
    for i in 0..=40 {
        let x = m.p(X0 + (X1 - X0) * i as f32 / 40.0, 0.0).x;
        b.vline(x, top, foot, 0.7 * k, p.grid0);
    }
    for i in 1..10 {
        let y = m.p(0.0, y_of(i as f32 / 10.0)).y;
        b.hline(left, right, y, 0.7 * k, p.grid0);
    }
    let mark = |b: &mut Brush, g: f32, words: Words, src: Src<'_>| {
        let y = y_of(g);
        b.hline(left, right, m.p(0.0, y).y, k, p.grid1);
        let at = (X0 - 8.0, y + 4.0);
        words.put(b, s, m, at, 40.0, Align2::RIGHT_CENTER, src);
    };
    if pan {
        let words = Words::new(11.0, p.chart_dim).strong();
        for (g, key) in [
            (1.0, "face.tremor.side_r"),
            (0.5, "face.tremor.side_c"),
            (0.0, "face.tremor.side_l"),
        ] {
            mark(b, g, words, Src::Key(key));
        }
        return;
    }
    let words = Words::new(11.0, p.chart_dim).mono();
    let twelve = gain(-12.0);
    for (g, text) in [
        (1.0, "0"),
        (gain(-3.0), "\u{2212}3"),
        (gain(-6.0), "\u{2212}6"),
        (twelve, "\u{2212}12"),
        (0.0, "\u{2212}\u{221e}"),
    ] {
        mark(b, g, words, Src::Str(text));
    }
    let unit = Words::new(11.0, p.chart_dim).weight(Weight::Medium);
    let at = (X0 - 8.0, 0.5 * (y_of(twelve) + BOT) + 4.0);
    unit.put(b, s, m, at, 40.0, Align2::RIGHT_CENTER, Src::Str("dB"));
}

/// The gain of `db`.
fn gain(db: f32) -> f32 {
    math::powf(10.0, db / 20.0)
}

/// How long a cycle of the LFO is, in milliseconds.
fn cycle_ms(ts: &TremorSettings, bpm: f32) -> f64 {
    match ts.lfo.rate {
        Rate::Hz(hz) => 1000.0 / hz.max(1e-3),
        Rate::Beats(beats) => beats * 60_000.0 / f64::from(bpm.max(1.0)),
    }
}

/// The cycles' starts and halves where swing puts them, with their times: milliseconds, or
/// seconds for the whole axis when the two cycles are ten of them or more.
fn times(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TremorInk,
    ts: &TremorSettings,
    bpm: f32,
    buf: &mut String,
) {
    let k = m.k;
    let swing = swing_of(ts);
    let ms = cycle_ms(ts, bpm);
    let seconds = 2.0 * ms >= 9_999.5;
    let words = Words::new(11.0, p.chart_dim).mono();
    for i in 0..5 {
        let half = 0.5 * f64::from(i);
        let c = if half <= 1.0 {
            half * (1.0 + swing)
        } else {
            1.0 + swing + (half - 1.0) * (1.0 - swing)
        };
        let x = x_of(c as f32);
        let sx = m.p(x, 0.0).x;
        b.vline(sx, m.p(0.0, TOP).y, m.p(0.0, BOT).y, k, p.grid1);
        let (from, to) = (m.p(0.0, BOT + 2.0).y, m.p(0.0, BOT + 6.0).y);
        b.vline(sx, from, to, k, p.chart_dim);
        buf.clear();
        let _ = match i {
            0 => write!(buf, "0"),
            _ if seconds => write!(buf, "{:.1}", c * ms / 1000.0),
            _ => write!(buf, "{:.0}", c * ms),
        };
        let at = (x, BOT + 18.0);
        words.put(b, s, m, at, 60.0, Align2::CENTER_CENTER, Src::Str(buf));
        if i == 4 {
            let after = 0.5 * words.width(b, s, m, Src::Str(buf)) + 3.0;
            let unit = Words::new(11.0, p.chart_dim).weight(Weight::Medium);
            let name = Src::Str(if seconds { "s" } else { "ms" });
            unit.run(b, s, m, (x + after, BOT + 18.0), name);
        }
    }
}

/// The two bodies of ink and their lines, the right first, the left over it: from the level
/// down to silence, or from the place to the middle.
fn bodies(b: &mut Brush, m: &Map, p: &TremorInk, ts: &TremorSettings, curves: &Curves) {
    let one = alike(ts);
    let pan = ts.mode == Mode::Pan;
    let [left, right] = &curves.lines;
    if left.len() < 2 {
        return;
    }
    let (top, foot) = (m.p(0.0, TOP).y, m.p(0.0, BOT).y);
    let mid = m.p(0.0, y_of(0.5)).y;
    let mut body = |line: &[Pos2], ink: Color32, [high, low]: [f32; 2]| {
        b.grid(line.len(), 2, |i, j| {
            let q = line[i];
            if pan {
                let y = if j == 0 { q.y } else { mid };
                return (pos2(q.x, y), with_alpha(ink, 0.16));
            }
            let y = if j == 0 { q.y } else { foot };
            let t = ((y - top) / (foot - top)).clamp(0.0, 1.0);
            (pos2(q.x, y), with_alpha(ink, high + (low - high) * t))
        });
    };
    if !one {
        body(right, p.trace_r, [0.42, 0.16]);
    }
    body(left, p.trace_l, [0.50, 0.20]);
    if !one {
        b.polyline(right, 1.8 * m.k, p.trace_r);
    }
    b.polyline(left, 2.6 * m.k, p.trace_l);
}

/// The pens: a line where the unit is, a point on each curve — filled while it hears
/// something, hollow in silence. Where the left one stands.
fn pens(
    b: &mut Brush,
    m: &Map,
    p: &TremorInk,
    ts: &TremorSettings,
    now: Now,
    curves: &Curves,
) -> Pos2 {
    let k = m.k;
    let x = m.p(x_of(now.place as f32), 0.0).x;
    let y = |by: f32| m.p(0.0, by).y;
    let from = pos2(x, y(TOP - 4.0));
    b.segment(from, pos2(x, y(BOT)), 1.3 * k, p.chart_ink, false);
    let brow = y(TOP - 10.0);
    let nib = [
        pos2(x - 5.0 * k, brow),
        pos2(x + 5.0 * k, brow),
        pos2(x, y(TOP - 3.0)),
    ];
    b.polygon(&nib, p.chart_ink);
    let [left, right] = curves.at(now.place);
    let mut pen = |g: f32, ink: Color32, r: f32| {
        let c = pos2(x, y(y_of(g)));
        b.dot(c, (r + 1.6) * k, p.paper0);
        b.dot(c, r * k, if now.sounds { ink } else { p.paper0 });
        b.circle_stroke(c, r * k, 1.8 * k, ink);
        c
    };
    if !alike(ts) {
        pen(right, p.trace_r, 4.6);
    }
    pen(left, p.trace_l, 5.4)
}

/// How deep the movement goes, in the margin at its own height: the level at the dip, or the
/// two sides' places.
fn dip(b: &mut Brush, s: &Style, m: &Map, p: &TremorInk, ts: &TremorSettings, buf: &mut String) {
    let tag = |b: &mut Brush, y: f32| {
        let point = [
            m.p(X1 + 4.0, y),
            m.p(X1 + 10.0, y - 4.5),
            m.p(X1 + 10.0, y + 4.5),
        ];
        b.polygon(&point, p.chart_ink);
    };
    let left = Align2::LEFT_CENTER;
    let strong = Words::new(11.5, p.chart_ink).strong();
    let (x, wide) = (X1 + 15.0, 57.0);
    let percent = ts.depth * 100.0;
    if ts.mode == Mode::Pan {
        // Too close to tell apart: one tag, at the centre.
        let near = ts.depth < 0.12;
        let sides = [
            (0.5 + 0.5 * ts.depth, "face.tremor.side_r"),
            (0.5 - 0.5 * ts.depth, "face.tremor.side_l"),
        ];
        for (g, key) in sides.into_iter().take(if near { 1 } else { 2 }) {
            let y = y_of(if near { 0.5 } else { g });
            tag(b, y);
            buf.clear();
            let _ = if near {
                write!(buf, "\u{b1}{percent:.0}\u{a0}%")
            } else {
                write!(buf, "{}\u{a0}{percent:.0}\u{a0}%", frame::tr(key))
            };
            strong.put(b, s, m, (x, y + 4.0), wide, left, Src::Str(buf));
        }
        return;
    }
    let low = 1.0 - ts.depth;
    let y = y_of(low);
    tag(b, y);
    let name = Words::new(11.0, p.chart_dim).strong().caps(0.66);
    let words = Src::Key("face.tremor.dip_name");
    name.put(b, s, m, (x, y - 9.0), wide, left, words);
    if low <= 0.0005 {
        let silent = Src::Key("tremor.bottom.level");
        strong.put(b, s, m, (x, y + 4.5), wide, left, silent);
        return;
    }
    let db = 20.0 * math::log10(low);
    buf.clear();
    let _ = if db > -9.95 {
        write!(buf, "\u{2212}{:.1}\u{a0}dB", db.abs())
    } else {
        write!(buf, "\u{2212}{:.0}\u{a0}dB", db.abs())
    };
    let value = Words::new(12.0, p.chart_ink).mono_strong();
    value.put(b, s, m, (x, y + 4.5), wide, left, Src::Str(buf));
}

/// The title row: the legend in the bodies' own inks, what is drawn (or why nothing moves),
/// the rate.
fn title(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TremorInk,
    ts: &TremorSettings,
    bpm: f32,
    buf: &mut String,
) {
    let (l, r) = (p.trace_l, p.trace_r);
    let both = [("face.tremor.both", l, 2.6)];
    let halves = [("face.tremor.lows", l, 2.6), ("face.tremor.highs", r, 2.0)];
    let sides = [("face.tremor.left", l, 2.6), ("face.tremor.right", r, 2.0)];
    let legend: &[(&'static str, Color32, f32)] = match ts.mode {
        Mode::Harmonic => &halves,
        _ if alike(ts) => &both,
        _ => &sides,
    };
    let words = Words::new(11.5, p.chart_ink).weight(Weight::Medium);
    let mut x = X0;
    for &(key, ink, w) in legend {
        let chip = m.r(x, TITLE - 9.5, 14.0, 10.5);
        b.rrect(chip, m.s(1.0), Fill::Solid(with_alpha(ink, 0.32)));
        b.segment(chip.left_top(), chip.right_top(), w * m.k, ink, false);
        x = words.run(b, s, m, (x + 20.0, TITLE), Src::Key(key)) + 16.0;
    }
    let (at, mid) = ((0.5 * (X0 + X1), TITLE), Align2::CENTER_CENTER);
    if ts.depth > 0.0 {
        let key = match ts.mode {
            Mode::Tremolo => "tremor.card.level",
            Mode::Pan => "tremor.card.pan",
            Mode::Harmonic => "tremor.card.halves",
        };
        let words = Words::new(11.5, p.chart_dim).strong().caps(1.38);
        words.put(b, s, m, at, 400.0, mid, Src::Key(key));
    } else {
        let words = Words::new(12.0, p.chart_ink).strong();
        words.put(b, s, m, at, 400.0, mid, Src::Key("tremor.idle"));
    }
    buf.clear();
    let _ = match ts.lfo.rate {
        Rate::Hz(hz) => write!(buf, "{hz:.2}\u{a0}Hz"),
        Rate::Beats(beats) => {
            let i = division(beats);
            let bpm_word = frame::tr("modfx.bpm");
            let note = modfx::div_word(i);
            write!(buf, "{note}\u{a0}\u{b7}\u{a0}{bpm:.0}\u{a0}{bpm_word}")
        }
    };
    let rate = Words::new(12.5, p.chart_ink).mono_strong();
    let at = (X1, TITLE);
    rate.put(b, s, m, at, 160.0, Align2::RIGHT_CENTER, Src::Str(buf));
}

/// The note value `beats` long, by its place in the table.
fn division(beats: f64) -> usize {
    cantus_dsp::modfx_clock::DIVISIONS
        .iter()
        .position(|d| (*d - beats).abs() < 1e-4)
        .unwrap_or(cantus_dsp::modfx_clock::DIV_EIGHTH)
}

/// The sheet turns away at its ends, under the bezel's shadow and a soft glass.
fn glass(b: &mut Brush, m: &Map, p: &TremorInk) {
    let (x, y, w, h) = PAPER;
    let turn = |a: f32| with_alpha(p.turn, a);
    let end = [(0.0, turn(0.20)), (0.5, turn(0.045)), (1.0, turn(0.0))];
    b.hrect(m.r(x, y, 34.0, h), &end);
    let end = [(0.0, turn(0.0)), (0.5, turn(0.045)), (1.0, turn(0.20))];
    b.hrect(m.r(x + w - 34.0, y, 34.0, h), &end);
    let shade = Fill::V(with_alpha(p.black, 0.30), with_alpha(p.black, 0.0));
    b.rect(m.r(x, y, w, 9.0), shade);
    let pane = [
        m.p(x + 560.0, y),
        m.p(x + 700.0, y),
        m.p(x + 560.0, y + h),
        m.p(x + 420.0, y + h),
    ];
    b.polygon(&pane, with_alpha(p.white, 0.07));
}
