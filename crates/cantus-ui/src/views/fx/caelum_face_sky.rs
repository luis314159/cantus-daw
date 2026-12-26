//! The sky of Caelum's astrolabe face (round 51; the approved board
//! `docs/round51/faces7/caelum-A.png`): the pitches the tail rises through over the last
//! eight seconds, the now at the right.
//!
//! A band stands at every pitch the tail has reached, as wide as the tail is loud there on
//! a 48 dB scale: the level the engine measures in the lines, shared among the pitches by
//! the energy it measures climbing (`super::tail`). The scale names the first voice's own
//! steps — octaves by default, fifths for a fifth — and the second voice's in orchid while
//! it is heard. The dashed line is one note's climb on average, from the settings: how much
//! of the tank the voices take a pass, times their intervals (`tail::climb_rate`).
//!
//! The stars stand still. With nothing sounding, neither does anything else move.

use super::super::board::{Map, Words};
use super::super::frame::tr;
use super::art::{self, hash, Signed};
use super::display::Reading;
use super::paint::{caps, mono, sans, text_w};
use super::tail::{climb_rate, Lanes, Tail, Tank, KEPT, ROW_S};
use crate::kit::board as part;
use crate::kit::color::with_alpha;
use crate::kit::skin::boards::CaelumInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use cantus_core::EffectSpec;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};
use std::fmt::Write as _;

/// The glass on the board.
pub const GLASS: (f32, f32, f32, f32) = (549.0, 57.0, 766.0, 268.0);
/// The plot in it: the last eight seconds across, the scale up.
const PLOT: (f32, f32, f32, f32) = (607.0, 1299.0, 123.0, 279.0);
/// A band's widest half, and the least room between two named pitches.
const HALF: f32 = 18.0;
const NAME_ROOM: f32 = 13.0;

/// The words made from the voices' intervals, kept while they and the language hold.
#[derive(Debug, Default)]
pub struct Legend {
    key: Option<(crate::i18n::Locale, [Option<i32>; 2])>,
    text: String,
}

impl Legend {
    fn of(&mut self, voices: [Option<i32>; 2]) -> &str {
        let key = Some((crate::i18n::locale(), voices));
        if self.key != key {
            let st = |v: i32| format!("{} st", Signed(v as f32));
            self.text = match voices {
                [Some(a), Some(b)] => {
                    crate::i18n::tf("face.caelum.climb2", &[("a", &st(a)), ("b", &st(b))])
                }
                [Some(v), None] | [None, Some(v)] => {
                    crate::i18n::tf("face.caelum.climb", &[("a", &st(v))])
                }
                [None, None] => String::new(),
            };
            self.key = key;
        }
        &self.text
    }
}

/// The sky's scales on screen.
struct Axes {
    x0: f32,
    x1: f32,
    top: f32,
    foot: f32,
    lo: f32,
    hi: f32,
}

impl Axes {
    fn y(&self, st: f32) -> f32 {
        self.foot - (self.foot - self.top) * (st - self.lo) / (self.hi - self.lo).max(1.0)
    }

    /// Row `j` of `n`, the newest at the now.
    fn x(&self, j: usize, n: usize) -> f32 {
        self.x1 - (n - 1 - j) as f32 * (self.x1 - self.x0) / (KEPT - 1) as f32
    }
}

/// The glass whole in its brass frame.
#[allow(clippy::too_many_arguments)]
pub fn show(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CaelumInk,
    spec: &EffectSpec,
    tail: &Tail,
    tank: &Tank,
    now: &Reading,
    legend: &mut Legend,
    buf: &mut String,
) {
    let k = m.k;
    let (gx, gy, gw, gh) = GLASS;
    let g = m.r(gx, gy, gw, gh);
    frame(b, m, p);
    b.rrect(g, 3.0 * k, Fill::Solid(p.glass));
    b.radial(
        g.shrink(1.5 * k),
        m.p(gx + gw * 0.5, gy + gh * 0.35),
        vec2(gw, gh) * (0.85 * k),
        &[(0.0, p.glass_hi), (1.0, p.glass)],
        16,
    );
    stars(b, m, p);
    let lanes = Lanes::of(spec);
    let a = Axes {
        x0: m.p(PLOT.0, 0.0).x,
        x1: m.p(PLOT.1, 0.0).x,
        top: m.p(0.0, PLOT.2).y,
        foot: m.p(0.0, PLOT.3).y,
        lo: lanes.lo as f32,
        hi: lanes.hi as f32,
    };
    // The pitches named, the sound itself first, each with room for its name.
    let mut named = [(0i32, false, 0.0f32); 9];
    let mut n = 0;
    for (st, second) in lanes.named() {
        let y = a.y(*st as f32);
        if named[..n]
            .iter()
            .all(|(_, _, q)| (q - y).abs() >= NAME_ROOM * k)
        {
            named[n] = (*st, *second, y);
            n += 1;
        }
    }
    let named = &named[..n];
    for (_, _, y) in named {
        b.dashed(
            &[pos2(a.x0, *y), pos2(a.x1, *y)],
            0.9 * k,
            with_alpha(p.sky_dim, 0.32),
            2.0 * k,
            6.0 * k,
        );
    }
    // Wide enough to read, never so wide that a named pitch reaches the next.
    let mut room = f32::MAX;
    for (i, (_, sa, y)) in named.iter().enumerate() {
        for (_, sb, z) in &named[i + 1..] {
            if !sa && !sb {
                room = room.min((y - z).abs());
            }
        }
    }
    let half = (HALF * k).min(room * 0.48);
    bands(b, m, p, &a, tail, &lanes, half);
    let rate = climb_rate(spec, tank);
    let climbs = rate.abs() > 0.01 && tail.len() > 1;
    if climbs {
        climb(b, m, p, &a, tail, rate);
    }
    let frozen = now
        .freeze
        .max(if spec.get("freeze") >= 0.5 { 1.0 } else { 0.0 })
        .clamp(0.0, 1.0);
    let t = Glass {
        m,
        s,
        p,
        kept: Default::default(),
    };
    for (st, second, y) in named {
        let ink = if *second { p.orchid } else { p.sky_dim };
        b.hline(a.x0 - 6.0 * k, a.x0, *y, k, ink);
        buf.clear();
        let _ = write!(buf, "{} st", Signed(*st as f32));
        let by = PLOT.3 - (a.foot - y) / k + 4.0;
        t.put(
            b,
            &mono(11.0, ink),
            (PLOT.0 - 10.0, by),
            Align2::RIGHT_CENTER,
            buf,
        );
    }
    words(
        b,
        &t,
        spec,
        tank,
        now,
        climbs.then(|| legend.of(lanes.voices)),
        buf,
    );
    if tail.is_empty() {
        let c = ((PLOT.0 + PLOT.1) * 0.5, (PLOT.2 + PLOT.3) * 0.5 - 14.0);
        t.put(
            b,
            &sans(12.5, p.sky_ink).weight(Weight::SemiBold),
            c,
            Align2::CENTER_CENTER,
            tr("face.caelum.empty"),
        );
    }
    keep_bands(&t, &a, tail, &lanes, half);
    // The frost last, when the words have taken their places and the bands theirs: it grows
    // round them.
    art::rime(b, g.shrink(1.0 * k), k, frozen, &t.kept.borrow());
}

/// The brass frame: a bevelled rail, a screw at each corner and mid-side.
fn frame(b: &mut Brush, m: &Map, p: &CaelumInk) {
    let k = m.k;
    let (x, y, w, h) = GLASS;
    super::brass::plate(b, m, p, (x - 9.0, y - 9.0, w + 18.0, h + 18.0), 6.0);
    b.rrect_stroke(
        m.r(x - 7.5, y - 7.5, w + 15.0, h + 15.0),
        5.0 * k,
        0.8 * k,
        with_alpha(p.brass_lit, 0.6),
    );
    b.rrect_stroke(
        m.r(x - 2.0, y - 2.0, w + 4.0, h + 4.0),
        3.0 * k,
        1.6 * k,
        p.brass_line,
    );
    let (x0, x1, xm) = (x - 4.5, x + w + 4.5, x + w * 0.5);
    let (y0, y1) = (y - 4.5, y + h + 4.5);
    for (sx, sy) in [(x0, y0), (x1, y0), (x0, y1), (x1, y1), (xm, y0), (xm, y1)] {
        part::screw(b, m.p(sx, sy), 3.2 * k, p.brass_screw, p.brass_lit, p.black);
    }
}

/// The stars: the same field every frame, clear of the words' rows and of the scale.
fn stars(b: &mut Brush, m: &Map, p: &CaelumInk) {
    let k = m.k;
    let (x, y, w, h) = GLASS;
    let at = |i: u32| {
        (
            x + 62.0 + (w - 72.0) * hash(i * 2 + 11),
            y + 54.0 + (h - 84.0) * hash(i * 2 + 12),
        )
    };
    for i in 0..64u32 {
        let (sx, sy) = at(i);
        let r = [0.6, 0.6, 0.8, 1.0, 1.3][(hash(i + 900) * 4.99) as usize];
        b.dot(
            m.p(sx, sy),
            r * k,
            with_alpha(p.white, 0.25 + 0.45 * hash(i + 950)),
        );
    }
    for i in 64..69u32 {
        let (sx, sy) = at(i);
        let c = m.p(sx, sy);
        for d in [vec2(5.0, 0.0), vec2(0.0, 5.0)] {
            b.segment(
                c - d * k,
                c + d * k,
                0.8 * k,
                with_alpha(p.white, 0.6),
                false,
            );
        }
    }
}

/// The bands: at each pitch reached, a halo, its body and its core, as wide as the tail is
/// loud there, and a line of light down its middle while it is heard.
#[allow(clippy::too_many_arguments)]
fn bands(b: &mut Brush, m: &Map, p: &CaelumInk, a: &Axes, tail: &Tail, lanes: &Lanes, half: f32) {
    let k = m.k;
    let n = tail.len();
    if n < 2 {
        return;
    }
    // Every second row by its own number, so the picture slides and never shimmers; both
    // ends always.
    let first = tail.first();
    let cols: Vec<usize> = (0..n)
        .filter(|j| *j == 0 || *j == n - 1 || (first + *j as u64).is_multiple_of(2))
        .collect();
    let edge = |share: f32| [(-1.0, 0.0), (-0.9, share), (0.9, share), (1.0, 0.0)];
    for st in lanes.lo..=lanes.hi {
        if tail.peak(st) < 0.02 {
            continue;
        }
        let y = a.y(st as f32);
        let (body, core) = if lanes.second(st) {
            (p.orchid, crate::kit::color::mix(p.orchid, p.white, 0.55))
        } else {
            (p.peri, p.peri_hi)
        };
        let point = |i: usize, f: f32, c: Color32| {
            let j = cols[i];
            (pos2(a.x(j, n), y), half * tail.width(j, st) * f, c)
        };
        if p.glow > 0.0 {
            b.ribbon(
                cols.len(),
                |i| {
                    let (at, h, c) = point(i, 1.0, core);
                    (at, if h > 0.0 { h + 5.0 * k } else { 0.0 }, c)
                },
                &[(-1.0, 0.0), (0.0, 0.10 * p.glow / 2.4), (1.0, 0.0)],
            );
        }
        b.ribbon(cols.len(), |i| point(i, 1.0, body), &edge(0.20));
        b.ribbon(cols.len(), |i| point(i, 0.62, body), &edge(0.38));
        b.ribbon(cols.len(), |i| point(i, 0.30, core), &edge(0.75));
        // The line down its middle, run by run.
        let mut from: Option<f32> = None;
        for (i, j) in cols.iter().enumerate() {
            let lit = tail.width(*j, st) > 0.03;
            let x = a.x(*j, n);
            match (from, lit) {
                (None, true) => from = Some(x),
                (Some(x0), false) => {
                    b.hline(x0, x, y, 0.9 * k, with_alpha(p.band_mid, 0.85));
                    from = None;
                }
                (Some(x0), true) if i + 1 == cols.len() => {
                    b.hline(x0, x, y, 0.9 * k, with_alpha(p.band_mid, 0.85));
                }
                _ => {}
            }
        }
    }
}

/// The bands' places, from each one's first sound to the now: the frost stops short of them.
fn keep_bands(t: &Glass<'_>, a: &Axes, tail: &Tail, lanes: &Lanes, half: f32) {
    let k = t.m.k;
    let n = tail.len();
    for st in lanes.lo..=lanes.hi {
        let Some(j) = (0..n).find(|j| tail.width(*j, st) > 0.0) else {
            continue;
        };
        // Its halo and 4 points more.
        let h = half * tail.peak(st) + 9.0 * k;
        t.kept.borrow_mut().push(Rect::from_min_max(
            pos2(a.x(j, n) - 4.0 * k, a.y(st as f32) - h),
            pos2(a.x1 + 4.0 * k, a.y(st as f32) + h),
        ));
    }
}

/// One note's climb: dashed from where the oldest sound in sight came in (or from the
/// glass's left edge when it was sounding already), at the rate the settings make.
fn climb(b: &mut Brush, m: &Map, p: &CaelumInk, a: &Axes, tail: &Tail, rate: f32) {
    let k = m.k;
    let n = tail.len();
    let from = tail.onset().unwrap_or(0);
    let secs = (n - 1 - from) as f32 * ROW_S as f32;
    let end = if rate > 0.0 { a.hi } else { a.lo };
    let t = secs.min(end / rate).max(0.0);
    if t <= 0.0 {
        return;
    }
    let per_s = (a.x1 - a.x0) / ((KEPT - 1) as f32 * ROW_S as f32);
    let x = a.x(from, n);
    let line: [Pos2; 2] = [pos2(x, a.y(0.0)), pos2(x + t * per_s, a.y(rate * t))];
    if p.glow > 0.0 {
        for (w, op) in [(10.2, 0.08), (6.2, 0.15)] {
            b.segment(
                line[0],
                line[1],
                w * k,
                with_alpha(p.peri_hi, op * p.glow / 2.4),
                true,
            );
        }
    }
    b.dashed(&line, 1.6 * k, p.peri_hi, 7.0 * k, 5.0 * k);
}

/// Words on the glass, and where they stand (screen): the frost keeps clear of them.
struct Glass<'a> {
    m: &'a Map,
    s: &'a Style,
    p: &'a CaelumInk,
    kept: std::cell::RefCell<Vec<Rect>>,
}

impl Glass<'_> {
    fn width(&self, b: &Brush, w: &Words, text: &str) -> f32 {
        text_w(b.ctx(), self.s, self.m, w, Src::Str(text))
    }

    /// The board's `(x, y, w, h)` is taken: no frost within 4 points of it.
    fn keep(&self, (x, y, w, h): (f32, f32, f32, f32)) {
        let r = self.m.r(x - 4.0, y - 4.0, w + 8.0, h + 8.0);
        self.kept.borrow_mut().push(r);
    }

    /// `text` at board `(x, y)` by `align`; how wide it is.
    fn put(&self, b: &mut Brush, w: &Words, (x, y): (f32, f32), align: Align2, text: &str) -> f32 {
        let wide = self.width(b, w, text);
        let left = match align.x() {
            egui::Align::Min => x,
            egui::Align::Center => x - wide * 0.5,
            egui::Align::Max => x - wide,
        };
        self.keep((left, y - 0.36 * w.size - 6.0, wide, 12.0));
        w.put(b, self.s, self.m, (x, y), wide + 6.0, align, Src::Str(text));
        wide
    }
}

/// The glass's words: its name, the tank's figures, what is on now (frozen, infinite, the
/// ducking), the climb's legend, the time's two ends and what a band's width is.
fn words(
    b: &mut Brush,
    t: &Glass<'_>,
    spec: &EffectSpec,
    tank: &Tank,
    now: &Reading,
    legend: Option<&str>,
    buf: &mut String,
) {
    let (x, y, w, h) = GLASS;
    let (k, p) = (t.m.k, t.p);
    let head = caps(11.5, p.sky_ink, Weight::Regular, 0.12);
    let quiet = Words::new(12.0, p.sky_dim);
    t.put(
        b,
        &head,
        (x + 16.0, y + 24.0),
        Align2::LEFT_CENTER,
        tr("caelum.d.sky"),
    );
    buf.clear();
    let _ = if spec.get("inf") >= 0.5 {
        write!(buf, "{}", tr("caelum.d.infinite"))
    } else {
        write!(buf, "{} {:.1} s", tr("caelum.l.decay"), spec.get("decay"))
    };
    let _ = write!(buf, " \u{b7} {} ", tr("caelum.l.pre"));
    let sync = spec.get("psync").round() as usize;
    let _ = match (now.seen, sync) {
        (true, _) => write!(buf, "{:.0} ms", now.predelay_ms),
        (false, 0) => write!(buf, "{:.0} ms", spec.get("pre")),
        (false, i) => write!(buf, "{}", tr(super::PSYNC[i.min(super::PSYNC.len() - 1)])),
    };
    let _ = write!(
        buf,
        " \u{b7} {} {:.0} ms",
        tr("caelum.d.lines"),
        tank.line_ms
    );
    t.put(b, &quiet, (x + 16.0, y + 44.0), Align2::LEFT_CENTER, buf);
    if let Some(text) = legend.filter(|l| !l.is_empty()) {
        let words = Words::new(11.5, p.sky_dim);
        let wide = t.put(
            b,
            &words,
            (x + w - 16.0, y + 44.0),
            Align2::RIGHT_CENTER,
            text,
        );
        let lx = x + w - 16.0 - wide;
        let ly = y + 40.0;
        b.dashed(
            &[t.m.p(lx - 26.0, ly), t.m.p(lx - 6.0, ly)],
            1.5 * k,
            p.peri_hi,
            5.0 * k,
            3.0 * k,
        );
    }
    // What is on now, from the right.
    let mut rx = x + w - 16.0;
    let on = |key: &str| spec.get(key) >= 0.5;
    if on("freeze") {
        rx -= t.put(
            b,
            &head,
            (rx, y + 24.0),
            Align2::RIGHT_CENTER,
            tr("caelum.d.frozen"),
        ) + 11.0;
        art::crystal(b, t.m.p(rx, y + 20.0), 6.5 * k, 1.1 * k, p.sky_ink);
        t.keep((rx - 7.0, y + 13.0, 14.0, 14.0));
        rx -= 26.0;
    }
    if on("inf") {
        rx -= t.put(
            b,
            &head,
            (rx, y + 24.0),
            Align2::RIGHT_CENTER,
            tr("caelum.d.infinite"),
        ) + 16.0;
        art::infinity(b, t.m.p(rx, y + 20.0), 20.0 * k, 1.5 * k, p.peri_hi);
        t.keep((rx - 11.0, y + 13.0, 22.0, 14.0));
        rx -= 28.0;
    }
    if now.seen && spec.get("duck") > 0.0 && now.duck_db >= 0.05 {
        buf.clear();
        let _ = write!(
            buf,
            "{} \u{2212}{:.1} dB",
            tr("caelum.d.ducking"),
            now.duck_db
        );
        t.put(
            b,
            &sans(12.0, p.lamp_duck).weight(Weight::SemiBold),
            (rx, y + 24.0),
            Align2::RIGHT_CENTER,
            buf,
        );
    }
    let foot = y + h - 12.0;
    let ends = caps(11.0, p.sky_dim, Weight::Regular, 0.12);
    t.put(
        b,
        &ends,
        (PLOT.0 + 8.0, foot),
        Align2::LEFT_CENTER,
        tr("caelum.d.ago"),
    );
    t.put(
        b,
        &ends,
        (PLOT.1, foot),
        Align2::RIGHT_CENTER,
        tr("caelum.d.now"),
    );
    let said = Words::new(11.0, p.sky_dim);
    let mid = (PLOT.0 + PLOT.1) * 0.5 + 24.0;
    t.put(
        b,
        &said,
        (mid, foot),
        Align2::CENTER_CENTER,
        tr("face.caelum.width"),
    );
}
