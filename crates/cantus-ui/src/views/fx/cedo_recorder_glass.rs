//! The recorder's glasses (`cedo_recorder.rs`): the shape over one cycle with the playhead
//! and what is ducked now, or the envelope on each hit of the key; the split's response
//! under it in Lows and Highs; and the paper across the whole width — the last four seconds
//! of reduction, its hits, in Sidechain the key's level against the threshold. What the
//! pointer moves on them is `edit`'s, on the rects [`Place::layout`] gives.

use super::super::board::Map;
use super::super::frame;
use super::engine::{Driver, Pose};
use super::recorder::{caps, minus, mono, sans, signed, text_w, word, GLASS, PAPER};
use super::screen::{self, amount_at, amount_of_db, cycle_ms, nice_step};
use super::view::{Hit, Point, Reading, View, HISTORY, RATE};
use crate::kit::color::with_alpha;
use crate::kit::skin::boards::CedoInk;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use cantus_core::EffectSpec;
use cantus_dsp::cedo::{Cedo, DEPTH_INF};
use cantus_dsp::lapsus::Curve;
use cantus_engine::fx::fluctus::shape_at;
use egui::{pos2, Align2, Color32, Pos2, Rect};
use std::fmt::Write as _;

/// Points along a drawn curve.
const N: usize = 241;
/// The shape's plot: its left and right, its top (board).
const GX: (f32, f32) = (662.0, 1288.0);
const GY0: f32 = 158.0;
/// The baseline of the hit's name over Sidechain's plot.
const HIT_Y: f32 = 160.0;
/// The paper's top and foot, and its right end.
const PY: (f32, f32) = (532.0, 592.0);
const PX1: f32 = 1254.0;

/// What the glasses draw from.
pub(super) struct Feed<'a> {
    pub spec: &'a EffectSpec,
    pub curve: &'a Curve,
    pub now: &'a Reading,
    pub view: &'a View,
    /// The split's unit, for its response (Lows or Highs).
    pub split: Option<&'a Cedo>,
    pub trig: usize,
    /// The telemetry moves.
    pub live: bool,
}

/// Where the glasses' plots stand (board).
#[derive(Copy, Clone, Debug)]
pub(super) struct Place {
    /// The shape's plot: left, top, right, foot.
    plot: (f32, f32, f32, f32),
    paper: (f32, f32, f32, f32),
    band: Option<(f32, f32, f32, f32)>,
}

pub(super) fn place(banded: bool, trig: usize) -> Place {
    let foot = if banded { 312.0 } else { 434.0 };
    // The hit's name stands over Sidechain's plot.
    let top = if trig == 0 { HIT_Y + 9.0 } else { GY0 };
    // In Sidechain the key's own scale stands at the paper's left.
    let left = if trig == 0 { 92.0 } else { 48.0 };
    Place {
        plot: (GX.0, top, GX.1, foot),
        paper: (left, PY.0, PX1, PY.1),
        band: banded.then_some((GX.0, 368.0, GX.1, 442.0)),
    }
}

fn on(m: &Map, (x0, y0, x1, y1): (f32, f32, f32, f32)) -> Rect {
    Rect::from_min_max(m.p(x0, y0), m.p(x1, y1))
}

impl Place {
    /// The same places on screen, as the display's pointer reads them.
    pub fn layout(&self, m: &Map) -> screen::Layout {
        screen::Layout {
            inner: m.r(GLASS.0, GLASS.1, GLASS.2, GLASS.3),
            plot: on(m, self.plot),
            hist: on(m, self.paper),
            band: self.band.map(|r| on(m, r)),
        }
    }
}

impl Feed<'_> {
    fn depth(&self) -> f32 {
        self.spec.get("depth")
    }

    /// Where the cycle is now, when one runs.
    fn phase(&self) -> Option<f32> {
        let ph = self.now.phase;
        (self.now.seen && self.trig != 0 && ph >= 0.0).then(|| ph.clamp(0.0, 1.0))
    }

    /// The song's tempo as the engine plays it, 120 before it has.
    fn tempo(&self) -> f32 {
        if self.now.seen && self.now.tempo > 0.0 {
            self.now.tempo
        } else {
            120.0
        }
    }

    /// The swing in force: only the song's own cycles swing.
    fn swing(&self) -> f32 {
        if self.trig == 1 {
            self.spec.get("swing").clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// The engine's pose: the cam at the shape's phase (the solenoid lit by the key), the
    /// beam lifted by the amount ducked now. `shape` is the drawn shape's amount.
    pub fn pose<'b>(&self, shape: &'b dyn Fn(f32) -> f32, lamp: f32) -> Pose<'b> {
        let amount = if self.now.seen { self.now.amount } else { 0.0 };
        let (driver, lift) = if self.trig == 0 {
            let lit = if self.now.seen && self.now.triggered && self.live {
                1.0
            } else {
                lamp
            };
            (Driver::Solenoid { lit }, amount)
        } else if let Some(phase) = self.phase() {
            (Driver::Cam { phase }, amount)
        } else {
            // At rest the cam stands where the shape lets go.
            let mut rest = (0.0f32, f32::INFINITY);
            for i in 0..64 {
                let u = i as f32 / 64.0;
                let a = amount_at(self.curve, u);
                if a < rest.1 {
                    rest = (u, a);
                }
            }
            (Driver::Cam { phase: rest.0 }, rest.1)
        };
        Pose {
            driver,
            lift,
            shape,
            depth: self.depth(),
            mix: self.spec.get("mix"),
            wide: true,
        }
    }
}

/// The y of an amount in `plot` (0 at the top).
fn ya(plot: Rect, a: f32) -> f32 {
    plot.top() + plot.height() * a.clamp(0.0, 1.0)
}

/// A curve of the glass in the room's light: the beam's bloom in the dark ones, its line.
fn beam(b: &mut Brush, m: &Map, p: &CedoInk, pts: &[Pos2], w: f32) {
    if p.glow > 0.0 {
        let k = p.glow / 2.2;
        // Five thin veils: two showed their edges at 200 %.
        for (wide, a) in [
            (10.0, 0.025),
            (8.0, 0.035),
            (6.0, 0.045),
            (4.0, 0.055),
            (2.0, 0.07),
        ] {
            b.polyline(pts, (w + wide) * m.k, with_alpha(p.cyan_hi, a * k));
        }
    }
    b.polyline(pts, w * m.k, p.cyan_hi);
}

/// The glass: the shape or the envelope, and in Lows and Highs the split's response.
/// Returns where the split is written (a click there switches it) and the words of the
/// reduction now.
pub(super) fn show(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CedoInk,
    place: &Place,
    feed: &Feed<'_>,
) -> (Option<Rect>, Option<Rect>) {
    let plot = on(m, place.plot);
    let title = if feed.trig == 0 {
        "face.cedo.envelope"
    } else {
        "cedo.d.shape"
    };
    word(
        b,
        s,
        m,
        &caps(11.5, p.g_ink, 0.10),
        (GLASS.0 + 16.0, 136.0),
        Align2::LEFT_CENTER,
        Src::Key(title),
    );
    scale(b, s, m, p, place.plot, feed.depth());
    let now = if feed.trig == 0 {
        envelope(b, s, m, p, place.plot, plot, feed)
    } else {
        shape(b, s, m, p, place.plot, plot, feed)
    };
    let split = place.band.map(|r| band(b, s, m, p, r, feed));
    (split, now)
}

/// The decibels down the left of the plot: 0 at the top, a step the depth reads in, the
/// depth (or silence) at the foot — each where the gain falls to it.
fn scale(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CedoInk,
    (x0, y0, x1, y1): (f32, f32, f32, f32),
    depth: f32,
) {
    let k = m.k;
    let silence = depth >= DEPTH_INF;
    let shown = if silence { 36.0 } else { depth.max(0.0) };
    let step = match shown {
        d if d <= 4.0 => 1.0,
        d if d <= 9.0 => 3.0,
        d if d <= 24.0 => 6.0,
        d if d <= 48.0 => 12.0,
        _ => 24.0,
    };
    let ink = mono(11.0, p.g_dim);
    let line = |b: &mut Brush, y: f32, strong: bool, text: &str| {
        let col = if strong { p.grid_hi } else { p.grid };
        b.hline(m.p(x0, 0.0).x, m.p(x1, 0.0).x, m.p(0.0, y).y, k, col);
        if !text.is_empty() {
            word(
                b,
                s,
                m,
                &ink,
                (x0 - 14.0, y + 4.0),
                Align2::RIGHT_CENTER,
                Src::Str(text),
            );
        }
    };
    line(b, y0, true, "0\u{a0}dB");
    let mut text = String::with_capacity(12);
    let mut last = y0;
    let mut d = step;
    while d < shown - 0.25 * step {
        let y = y0 + (y1 - y0) * amount_of_db(d, depth);
        text.clear();
        if y - last > 15.0 && y1 - y > 15.0 {
            let _ = write!(text, "\u{2212}{d:.0}\u{a0}dB");
            last = y;
        }
        line(b, y, false, &text);
        d += step;
    }
    text.clear();
    if silence {
        text.push_str("\u{2212}\u{221e}\u{a0}dB");
    } else {
        figure(depth, &mut text);
        text.push_str("\u{a0}dB");
    }
    line(b, y1, true, &text);
}

/// A reduction on a scale: `0`, `−6`, `−9.5`.
fn figure(d: f32, b: &mut String) {
    if d < 0.05 {
        b.push('0');
    } else if (d - d.round()).abs() < 0.05 {
        let _ = write!(b, "\u{2212}{d:.0}");
    } else {
        let _ = write!(b, "\u{2212}{d:.1}");
    }
}

/// A handle on a curve: a ring open on the glass.
fn ring(b: &mut Brush, m: &Map, p: &CedoInk, c: Pos2) {
    b.circle(c, 6.5 * m.k, Fill::Solid(p.glass));
    b.circle_stroke(c, 6.5 * m.k, 2.0 * m.k, p.cyan_hi);
}

fn diamond(b: &mut Brush, m: &Map, col: Color32, c: Pos2, r: f32) {
    let r = r * m.k;
    b.polygon(
        &[
            pos2(c.x, c.y - r),
            pos2(c.x + r, c.y),
            pos2(c.x, c.y + r),
            pos2(c.x - r, c.y),
        ],
        col,
    );
}

/// The legend over the shape: the drawn line's ring, what is ducked now.
fn legend(b: &mut Brush, s: &Style, m: &Map, p: &CedoInk) {
    let k = m.k;
    let ink = sans(11.5, p.g_dim);
    let right = GLASS.0 + GLASS.2 - 16.0;
    let w = word(
        b,
        s,
        m,
        &ink,
        (right, 136.0),
        Align2::RIGHT_CENTER,
        Src::Key("face.cedo.ducked"),
    );
    let x = right - w - 20.0;
    b.rrect(
        m.r(x, 127.0, 14.0, 10.0),
        2.0 * k,
        Fill::Solid(with_alpha(p.cyan, 0.45)),
    );
    let right = x - 12.0;
    let w = word(
        b,
        s,
        m,
        &ink,
        (right, 136.0),
        Align2::RIGHT_CENTER,
        Src::Key("face.cedo.drawn"),
    );
    b.circle_stroke(m.p(right - w - 12.0, 132.0), 4.5 * k, 1.8 * k, p.cyan_hi);
}

/// Whether `r` stands clear of the curve by `gap` (screen).
fn clear(r: Rect, pts: &[Pos2], gap: f32) -> bool {
    let r = r.expand(gap);
    pts.windows(2).all(|w| {
        let (a, z) = (w[0], w[1]);
        z.x < r.left() || a.x > r.right() || a.y.max(z.y) < r.top() || a.y.min(z.y) > r.bottom()
    })
}

/// The box of a line of `w` board points whose baseline starts at board `(x, y)`.
fn line_box(m: &Map, x: f32, y: f32, w: f32) -> Rect {
    m.r(x, y - 10.0, w, 13.0)
}

/// A vertical line that passes behind the words in `gap`: drawn over and under them.
fn behind(b: &mut Brush, x: f32, (top, foot): (f32, f32), gap: Rect, w: f32, col: Color32) {
    if !gap.x_range().contains(x) {
        b.vline(x, top, foot, w, col);
        return;
    }
    if gap.top() > top {
        b.vline(x, top, gap.top(), w, col);
    }
    if gap.bottom() < foot {
        b.vline(x, gap.bottom(), foot, w, col);
    }
}

/// One cycle of the drawn shape, what is ducked now up to the playhead, its words.
fn shape(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CedoInk,
    (gx0, gy0, gx1, gy1): (f32, f32, f32, f32),
    plot: Rect,
    feed: &Feed<'_>,
) -> Option<Rect> {
    let k = m.k;
    let ctx = b.ctx().clone();
    legend(b, s, m, p);
    let spec = feed.spec;
    let ms = cycle_ms(spec, feed.tempo());
    let swing = feed.swing();
    let div = spec.get("div").round() as i32;
    let parts = if matches!(div, 7 | 10 | 13 | 15) {
        3
    } else {
        4
    };
    let mut text = String::with_capacity(48);
    // The drawn shape.
    let curve = feed.curve;
    let mut pts = [Pos2::ZERO; N];
    for (i, q) in pts.iter_mut().enumerate() {
        let u = i as f32 / (N - 1) as f32;
        let a = if i == N - 1 {
            curve.left_end(shape_at) as f32
        } else {
            amount_at(curve, u)
        };
        *q = pos2(plot.left() + plot.width() * u, ya(plot, a));
    }
    // Where the points' rings and the bends' diamonds stand.
    let points = curve.points();
    let bend = |i: usize| {
        let q = &points[i];
        let next = points.get(i + 1).map_or(points[0].x + 1.0, |n| n.x);
        let mid = 0.5 * (q.x + next);
        (q.shape != 2 && mid <= 1.0 && (next - q.x) * plot.width() > 34.0 * k).then(|| {
            pos2(
                plot.left() + plot.width() * mid,
                ya(plot, amount_at(curve, mid)),
            )
        })
    };
    let point = |i: usize| {
        pos2(
            plot.left() + plot.width() * points[i].x,
            ya(plot, points[i].y),
        )
    };
    let mut taken = [Rect::NOTHING; 2 * cantus_core::fx::cedo::MAX_POINTS];
    for i in 0..points.len() {
        taken[2 * i] = Rect::from_center_size(point(i), egui::Vec2::splat(15.0 * k));
        if let Some(c) = bend(i) {
            taken[2 * i + 1] = Rect::from_center_size(c, egui::Vec2::splat(12.0 * k));
        }
    }
    let nt = 2 * points.len();
    // The cycle in the corner the curve leaves free: what it lasts, and with swing what
    // the long and the short ones last.
    let ink = mono(12.0, p.g_ink);
    let mut lasts = String::with_capacity(32);
    let name = if feed.trig == 2 {
        "face.cedo.length"
    } else {
        "cedo.d.cycle"
    };
    let _ = write!(
        lasts,
        "{} {} \u{b7} {}\u{a0}ms",
        frame::tr(name).to_uppercase(),
        super::recorder::div_word(spec),
        Num(ms)
    );
    let mut swung = String::new();
    if swing > 0.005 {
        let _ = write!(
            swung,
            "{} {:.0} % \u{b7} {} / {}\u{a0}ms",
            frame::tr("fx.cedo.swing").to_uppercase(),
            swing * 100.0,
            Num(ms * (1.0 + 0.5 * swing)),
            Num(ms * (1.0 - 0.5 * swing)),
        );
    }
    let wide = text_w(&ctx, s, m, &ink, Src::Str(&lasts));
    let swide = text_w(&ctx, s, m, &ink, Src::Str(&swung));
    let tall = if swung.is_empty() { 0.0 } else { 17.0 };
    let w = wide.max(if swung.is_empty() { 0.0 } else { swide });
    let at = |right: bool, y: f32| {
        let x = if right { gx1 - 4.0 - w } else { gx0 + 12.0 };
        m.r(x, y - tall - 10.0, w, tall + 13.0)
    };
    let corners = [
        (true, gy1 - 10.0),
        (false, gy1 - 10.0),
        (true, gy0 + 20.0 + tall),
        (false, gy0 + 20.0 + tall),
    ];
    let free = |r: Rect| {
        clear(r, &pts, 5.0 * k) && !taken[..nt].iter().any(|t| t.intersects(r.expand(4.0 * k)))
    };
    let (right, y) = corners
        .into_iter()
        .find(|(right, y)| free(at(*right, *y)))
        .unwrap_or(corners[0]);
    let corner = at(right, y);
    // What passes behind those words stops short of them.
    let gap = corner.expand2(egui::vec2(3.0, 4.0) * k);
    // The time under the plot: quarters of the cycle (thirds of a triplet's), in ms at the
    // song's tempo; swung, the cycles are of two lengths, so in parts of the cycle.
    let small = mono(11.0, p.g_dim);
    for i in 0..=parts {
        let u = i as f32 / parts as f32;
        let x = gx0 + (gx1 - gx0) * u;
        let line = if i == 0 { p.grid_hi } else { p.grid };
        behind(b, m.p(x, 0.0).x, (plot.top(), plot.bottom()), gap, k, line);
        text.clear();
        if swing > 0.005 {
            let _ = write!(text, "{:.0}", u * 100.0);
        } else if ms < 100.0 && i > 0 {
            let _ = write!(text, "{:.1}", ms * u);
        } else {
            let _ = write!(text, "{:.0}", ms * u);
        }
        if i == 0 || i == parts {
            text.push_str(if swing > 0.005 { "\u{a0}%" } else { "\u{a0}ms" });
        }
        let align = match i {
            0 => Align2::LEFT_CENTER,
            i if i == parts => Align2::RIGHT_CENTER,
            _ => Align2::CENTER_CENTER,
        };
        word(b, s, m, &small, (x, gy1 + 18.0), align, Src::Str(&text));
    }
    // What the shape takes away.
    b.area(&pts, plot.top(), with_alpha(p.cyan, 0.12));
    ducked(b, p, plot, &pts, feed);
    beam(b, m, p, &pts, 2.2);
    // The playhead, on the shape's phase, and the amount ducked there.
    let head = feed.phase().map(|ph| {
        let x = plot.left() + plot.width() * ph;
        let y = ya(plot, feed.now.amount);
        let run = (plot.top() - 6.0 * k, plot.bottom());
        behind(b, x, run, gap, 1.2 * k, p.g_ink);
        b.polygon(
            &[
                pos2(x - 6.0 * k, plot.top() - 14.0 * k),
                pos2(x + 6.0 * k, plot.top() - 14.0 * k),
                pos2(x, plot.top() - 6.0 * k),
            ],
            p.g_ink,
        );
        (ph, pos2(x, y))
    });
    // The bends' diamonds, then the points' rings over them.
    for c in (0..points.len()).filter_map(bend) {
        diamond(b, m, p.cyan_hi, c, 6.0);
    }
    for i in 0..points.len() {
        ring(b, m, p, point(i));
    }
    if let Some((_, c)) = head {
        b.circle(c, 4.5 * k, Fill::Solid(p.cyan_hi));
        b.circle_stroke(c, 5.2 * k, 1.4 * k, p.glass);
    }
    let (x, align) = if right {
        (gx1 - 4.0, Align2::RIGHT_CENTER)
    } else {
        (gx0 + 12.0, Align2::LEFT_CENTER)
    };
    word(b, s, m, &ink, (x, y), align, Src::Str(&lasts));
    if tall > 0.0 {
        word(b, s, m, &ink, (x, y - tall), align, Src::Str(&swung));
    }
    // «−0.8 dB now, 183 ms» by the dot: on the right under the curve, or the nearest place
    // that keeps clear of the curve, its handles and the corner's words.
    let (ph, c) = head?;
    text.clear();
    minus(feed.now.gr, &mut text);
    text.push_str("\u{a0}dB");
    let said = if swing > 0.005 {
        let part = format!("{:.0}", ph * 100.0);
        crate::i18n::tf("face.cedo.now_part", &[("db", &text), ("part", &part)])
    } else {
        let at = if ms >= 100.0 {
            (ph * ms).round()
        } else {
            ph * ms
        };
        crate::i18n::tf("face.cedo.now", &[("db", &text), ("ms", &Num(at))])
    }
    .replace(' ', "\u{a0}");
    let w = text_w(&ctx, s, m, &ink, Src::Str(&said));
    let (cx, cy) = ((c.x - m.p(0.0, 0.0).x) / k, (c.y - m.p(0.0, 0.0).y) / k);
    for side in [true, false] {
        let x = if side { cx + 10.0 } else { cx - 10.0 - w };
        if x < gx0 + 4.0 || x + w > gx1 - 4.0 {
            continue;
        }
        for i in 0..24 {
            // 22 under the dot, then 14 over it, then further each way.
            let step = (i / 2) as f32 * 14.0;
            let y = if i % 2 == 0 {
                cy + 22.0 + step
            } else {
                cy - 14.0 - step
            };
            if y - 11.0 < gy0 || y + 4.0 > gy1 {
                continue;
            }
            let r = line_box(m, x, y, w);
            if free(r) && !r.expand(6.0 * k).intersects(corner) {
                word(b, s, m, &ink, (x, y), Align2::LEFT_CENTER, Src::Str(&said));
                return Some(r);
            }
        }
    }
    None
}

/// A time in ms as printed: whole from a hundred up, a decimal under it.
struct Num(f32);

impl std::fmt::Display for Num {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0 >= 99.95 || (self.0 - self.0.round()).abs() < 0.05 {
            write!(f, "{:.0}", self.0)
        } else {
            write!(f, "{:.1}", self.0)
        }
    }
}

/// What the engine ducks in this cycle, up to the playhead: its own amounts, a point a
/// sixtieth of a second (a note under full velocity ducks less than the drawn shape); a
/// cycle too short for that, the shape at the share it plays now.
fn ducked(b: &mut Brush, p: &CedoInk, plot: Rect, pts: &[Pos2; N], feed: &Feed<'_>) {
    let Some(ph) = feed.phase() else {
        return;
    };
    let fill = with_alpha(p.cyan, 0.30);
    let end = pos2(plot.left() + plot.width() * ph, ya(plot, feed.now.amount));
    // What the note plays of the drawn shape (1 in Tempo).
    let share = |amount: f32, u: f32| {
        let full = amount_at(feed.curve, u);
        if feed.trig == 2 && full > 0.02 {
            (amount / full).clamp(0.0, 1.0)
        } else {
            1.0
        }
    };
    if cycle_ms(feed.spec, feed.tempo()) * RATE / 1_000.0 >= 16.0 {
        let n = feed.view.len();
        let mut all = [Point::QUIET; HISTORY];
        for (slot, q) in all.iter_mut().zip(feed.view.points()) {
            *slot = *q;
        }
        let mut out = [Pos2::ZERO; HISTORY + 2];
        let mut at = out.len() - 1;
        out[at] = end;
        let mut prev = ph;
        let mut first = (ph, feed.now.amount);
        for q in all[..n].iter().rev() {
            if q.phase < 0.0 || q.phase > prev || at <= 1 {
                break;
            }
            if q.phase < prev {
                at -= 1;
                out[at] = pos2(plot.left() + plot.width() * q.phase, ya(plot, q.amount));
                first = (q.phase, q.amount);
                prev = q.phase;
            }
        }
        // The cycle's start, before its first point.
        let start = amount_at(feed.curve, 0.0) * share(first.1, first.0);
        at -= 1;
        out[at] = pos2(plot.left(), ya(plot, start));
        b.area(&out[at..], plot.top(), fill);
        return;
    }
    let part = share(feed.now.amount, ph);
    let n = ((ph * (N - 1) as f32) as usize).min(N - 2) + 1;
    let mut out = [Pos2::ZERO; N + 1];
    for (o, q) in out.iter_mut().zip(&pts[..n]) {
        *o = pos2(q.x, plot.top() + (q.y - plot.top()) * part);
    }
    out[n] = end;
    b.area(&out[..=n], plot.top(), fill);
}

/// Sidechain's envelope on each hit: the attack's S, the hold, the release in its shape,
/// each with its handle, its time in the heading; the amount ducked now at the edge.
fn envelope(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CedoInk,
    (gx0, gy0, gx1, gy1): (f32, f32, f32, f32),
    plot: Rect,
    feed: &Feed<'_>,
) -> Option<Rect> {
    let k = m.k;
    let ctx = b.ctx().clone();
    let spec = feed.spec;
    let (att, hold, rel) = (
        spec.get("att").max(0.0),
        spec.get("hold").max(0.0),
        spec.get("rel").max(0.0),
    );
    let mut text = String::with_capacity(32);
    // The three times in the heading, in the handles' order.
    let mut x = GLASS.0 + GLASS.2 - 16.0;
    for (key, v) in [
        ("fx.cedo.rel", rel),
        ("fx.cedo.hold", hold),
        ("fx.cedo.att", att),
    ] {
        text.clear();
        time(v, &mut text);
        let value = mono(11.5, p.g_ink);
        x -= word(
            b,
            s,
            m,
            &value,
            (x, 136.0),
            Align2::RIGHT_CENTER,
            Src::Str(&text),
        ) + 6.0;
        let name = sans(11.5, p.g_dim);
        x -= word(
            b,
            s,
            m,
            &name,
            (x, 136.0),
            Align2::RIGHT_CENTER,
            Src::Key(key),
        ) + 16.0;
    }
    let (lead, span) = super::edit::env_scale(spec);
    let at = |t: f32| gx0 + (gx1 - gx0) * ((t + lead) / span).clamp(0.0, 1.0);
    let ink = mono(11.0, p.g_dim);
    let step = nice_step(span / 5.0);
    let mut t = 0.0;
    while t <= span - lead {
        let x = at(t);
        b.vline(m.p(x, 0.0).x, plot.top(), plot.bottom(), k, p.grid);
        text.clear();
        if step < 1.0 {
            let _ = write!(text, "{t:.1}");
        } else {
            let _ = write!(text, "{t:.0}");
        }
        if t == 0.0 {
            text.push_str("\u{a0}ms");
        }
        let half = 0.5 * text_w(&ctx, s, m, &ink, Src::Str(&text));
        if x + half < gx1 + 16.0 {
            word(
                b,
                s,
                m,
                &ink,
                (x, gy1 + 18.0),
                Align2::CENTER_CENTER,
                Src::Str(&text),
            );
        }
        t += step;
    }
    let shape = cantus_dsp::cedo::env::ReleaseShape::from_index(
        spec.get("rshape").round().max(0.0) as usize,
    );
    let amount = |t: f32| -> f32 {
        if t < 0.0 {
            0.0
        } else if t < att {
            let q = t / att.max(1e-3);
            q * q * (3.0 - 2.0 * q)
        } else if t < att + hold {
            1.0
        } else if t < att + hold + rel {
            1.0 - shape.at(((t - att - hold) / rel.max(1e-3)) as f64) as f32
        } else {
            0.0
        }
    };
    let mut pts = [Pos2::ZERO; N];
    for (i, q) in pts.iter_mut().enumerate() {
        let u = i as f32 / (N - 1) as f32;
        *q = pos2(
            plot.left() + plot.width() * u,
            ya(plot, amount(span * u - lead)),
        );
    }
    b.area(&pts, plot.top(), with_alpha(p.cyan, 0.20));
    // The key's hit: where the envelope begins.
    let hx = at(0.0);
    let foot = [m.p(hx, gy0), pos2(m.p(hx, 0.0).x, plot.bottom())];
    b.dashed(&foot, 1.2 * k, p.yellow, 5.0 * k, 4.0 * k);
    word(
        b,
        s,
        m,
        &sans(11.5, p.yellow),
        (hx - 14.0, HIT_Y),
        Align2::LEFT_CENTER,
        Src::Key("cedo.d.hit"),
    );
    beam(b, m, p, &pts, 2.2);
    for (_, c) in super::edit::env_handles(spec, plot) {
        ring(b, m, p, c);
    }
    // The amount now: an index on the plot's edge, the reduction beside it.
    if !feed.now.seen {
        return None;
    }
    let y = gy0 + (gy1 - gy0) * feed.now.amount.clamp(0.0, 1.0);
    b.polygon(
        &[
            m.p(gx1 + 4.0, y),
            m.p(gx1 + 14.0, y - 6.0),
            m.p(gx1 + 14.0, y + 6.0),
        ],
        p.g_ink,
    );
    text.clear();
    minus(feed.now.gr, &mut text);
    text.push_str("\u{a0}dB");
    let said = crate::i18n::tf("face.cedo.now_only", &[("db", &text)]).replace(' ', "\u{a0}");
    let ink = mono(12.0, p.g_ink);
    let w = text_w(&ctx, s, m, &ink, Src::Str(&said));
    let x = gx1 - 6.0 - w;
    // Beside the index, or as near it as the curve and the release's ring leave room.
    let release =
        Rect::from_center_size(m.p(at(att + hold + rel), gy0), egui::Vec2::splat(15.0 * k));
    for i in 0..40 {
        let step = (i / 2) as f32 * 8.0;
        let base = if i % 2 == 0 {
            y + 4.0 + step
        } else {
            y + 4.0 - step
        };
        if base - 11.0 < gy0 || base + 5.0 > gy1 {
            continue;
        }
        let r = line_box(m, x, base, w);
        if clear(r, &pts, 5.0 * k) && !r.expand(4.0 * k).intersects(release) {
            word(
                b,
                s,
                m,
                &ink,
                (x, base),
                Align2::LEFT_CENTER,
                Src::Str(&said),
            );
            return Some(r);
        }
    }
    None
}

/// A time as printed: `4.0 ms`, `160 ms`, `1.25 s`.
fn time(ms: f32, b: &mut String) {
    if ms >= 1_000.0 {
        let _ = write!(b, "{:.2}\u{a0}s", ms / 1_000.0);
    } else if ms >= 10.0 {
        let _ = write!(b, "{ms:.0}\u{a0}ms");
    } else {
        let _ = write!(b, "{ms:.1}\u{a0}ms");
    }
}

/// The split's response in Lows and Highs: at the amount now, filled, and at the full
/// depth, dashed; the crossover; which split it is and the latency it costs. Returns where
/// the split is written (a click there switches it).
fn band(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CedoInk,
    (x0, y0, x1, y1): (f32, f32, f32, f32),
    feed: &Feed<'_>,
) -> Rect {
    let k = m.k;
    let spec = feed.spec;
    let lows = screen::band(spec) == 1;
    let linear = spec.get("xover") >= 0.5;
    let depth = spec.get("depth");
    let floor = if depth >= DEPTH_INF {
        36.0
    } else {
        depth.clamp(3.0, 36.0)
    };
    let r = on(m, (x0, y0, x1, y1));
    let base = y0 - 14.0;
    let mut text = String::with_capacity(24);
    // The heading: which band is ducked, the split, what it costs.
    let mut x = GLASS.0 + 16.0;
    let name = if lows {
        "face.cedo.lows"
    } else {
        "face.cedo.highs"
    };
    x += word(
        b,
        s,
        m,
        &caps(11.5, p.g_ink, 0.10),
        (x, base),
        Align2::LEFT_CENTER,
        Src::Key(name),
    ) + 16.0;
    let split = if linear {
        "fx.cedo.xover.1"
    } else {
        "fx.cedo.xover.0"
    };
    let w = word(
        b,
        s,
        m,
        &sans(11.5, p.cyan_hi),
        (x, base),
        Align2::LEFT_CENTER,
        Src::Key(split),
    );
    let word_at = m.r(x, base - 10.0, w, 13.0);
    // Underlined: a click switches it.
    b.hline(
        word_at.left(),
        word_at.right(),
        m.p(0.0, base + 4.0).y,
        k,
        with_alpha(p.cyan_hi, 0.6),
    );
    x += w + 14.0;
    if linear {
        let sr = if feed.now.seen {
            feed.now.sample_rate.max(1.0)
        } else {
            48_000.0
        };
        let mut set = cantus_engine::fx::cedo::settings(spec);
        set.lookahead_ms = 0.0;
        let _ = write!(
            text,
            "{} {:.1}\u{a0}ms",
            frame::tr("cedo.d.latency").to_lowercase(),
            cantus_dsp::cedo::latency_for(&set, sr) as f32 * 1_000.0 / sr
        );
    } else {
        text.push_str(&frame::tr("cedo.d.no_latency").to_lowercase());
    }
    word(
        b,
        s,
        m,
        &sans(11.5, p.g_dim),
        (x, base),
        Align2::LEFT_CENTER,
        Src::Str(&text),
    );
    let mut right = GLASS.0 + GLASS.2 - 16.0;
    for (key, solid) in [("face.cedo.band_now", true), ("face.cedo.band_full", false)] {
        right -= word(
            b,
            s,
            m,
            &sans(11.5, p.g_dim),
            (right, base),
            Align2::RIGHT_CENTER,
            Src::Key(key),
        ) + 6.0;
        let line = [m.p(right - 18.0, base - 4.0), m.p(right, base - 4.0)];
        if solid {
            b.segment(line[0], line[1], 2.0 * k, p.cyan_hi, false);
        } else {
            b.dashed(&line, 1.4 * k, p.cyan, 4.0 * k, 3.0 * k);
        }
        right -= 18.0 + 14.0;
    }
    // The axes.
    let ink = mono(11.0, p.g_dim);
    for hz in [
        50.0f32, 100.0, 200.0, 500.0, 1_000.0, 2_000.0, 5_000.0, 10_000.0,
    ] {
        let x = super::edit::strip_x(r, hz);
        b.vline(x, r.top(), r.bottom(), k, p.grid);
        text.clear();
        if hz >= 1_000.0 {
            let _ = write!(text, "{:.0}\u{a0}kHz", hz / 1_000.0);
        } else {
            let _ = write!(text, "{hz:.0}\u{a0}Hz");
        }
        let bx = x0 + (x - r.left()) / k;
        word(
            b,
            s,
            m,
            &ink,
            (bx, y1 + 18.0),
            Align2::CENTER_CENTER,
            Src::Str(&text),
        );
    }
    for (y, v) in [(y0, 0.0), (y1, floor)] {
        b.hline(r.left(), r.right(), m.p(0.0, y).y, k, p.grid_hi);
        text.clear();
        if v == floor && depth > floor {
            text.push('\u{2264}');
        }
        figure(v, &mut text);
        text.push_str("\u{a0}dB");
        word(
            b,
            s,
            m,
            &ink,
            (x0 - 14.0, y + 4.0),
            Align2::RIGHT_CENTER,
            Src::Str(&text),
        );
    }
    if let Some(dsp) = feed.split {
        const M: usize = 161;
        let mut full = [Pos2::ZERO; M];
        let mut now = [Pos2::ZERO; M];
        let a = if feed.now.seen { feed.now.amount } else { 0.0 };
        let yd = |db: f32| r.top() + r.height() * (-db / floor).clamp(0.0, 1.0);
        for i in 0..M {
            let x = r.left() + r.width() * i as f32 / (M - 1) as f32;
            let hz = super::edit::strip_hz(r, x);
            full[i] = pos2(x, yd(dsp.response_db(hz, 1.0)));
            now[i] = pos2(x, yd(dsp.response_db(hz, a)));
        }
        b.area(&full, r.top(), with_alpha(p.cyan, 0.10));
        b.dashed(&full, 1.4 * k, p.cyan, 4.0 * k, 3.0 * k);
        b.area(&now, r.top(), with_alpha(p.cyan, 0.30));
        beam(b, m, p, &now, 2.0);
    }
    // The crossover: its line, its name on the side nothing is ducked.
    let hz = spec.get("xhz");
    let x = super::edit::strip_x(r, hz);
    b.vline(x, r.top(), r.bottom(), 1.4 * k, p.g_ink);
    text.clear();
    let _ = write!(text, "{} {hz:.0}\u{a0}Hz", frame::tr("fx.cedo.xhz"));
    let ink = mono(11.5, p.g_ink);
    let ctx = b.ctx().clone();
    let w = text_w(&ctx, s, m, &ink, Src::Str(&text));
    let bx = x0 + (x - r.left()) / k;
    let left = !lows && bx - 12.0 - w > x0 + 4.0;
    let (tx, y) = if left {
        (bx - 12.0 - w, y1 - 9.0)
    } else if lows {
        (bx + 12.0, y1 - 9.0)
    } else {
        // Highs from the strip's left end: past the split's slope, over what is ducked.
        (bx + 56.0, y0 + 0.5 * (y1 - y0) + 4.0)
    };
    word(b, s, m, &ink, (tx, y), Align2::LEFT_CENTER, Src::Str(&text));
    word_at
}

/// The paper's scale: the reduction at its foot, and the step of its lines.
fn paper_scale(depth: f32) -> (f32, f32) {
    let full = if depth >= DEPTH_INF {
        48.0
    } else {
        depth.max(3.0)
    };
    // Thirds, else halves, when they are whole decibels; else a round step.
    for parts in [3.0f32, 2.0] {
        let step = full / parts;
        if (step - step.round()).abs() < 1e-3 {
            return (full, step);
        }
    }
    (full, nice_step(full / 3.0))
}

/// The last four seconds across the whole width: the reduction hanging from the top, each
/// cycle's start (each note) at the foot, now at the right; in Sidechain the key's level and
/// its hits against the threshold's line.
pub(super) fn paper(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CedoInk,
    place: &Place,
    feed: &Feed<'_>,
) {
    let k = m.k;
    let (x0, y0, x1, y1) = place.paper;
    let r = on(m, place.paper);
    let mut text = String::with_capacity(24);
    word(
        b,
        s,
        m,
        &caps(11.5, p.g_ink, 0.10),
        (PAPER.0 + 16.0, 522.0),
        Align2::LEFT_CENTER,
        Src::Key("cedo.d.history"),
    );
    // The legend, right to left.
    let name = sans(11.5, p.g_dim);
    let hits = [
        "face.cedo.hits_key",
        "face.cedo.hits_cycle",
        "face.cedo.hits_note",
    ][feed.trig];
    let mut x = x1 - 6.0;
    x -= word(
        b,
        s,
        m,
        &name,
        (x, 523.0),
        Align2::RIGHT_CENTER,
        Src::Key(hits),
    ) + 12.0;
    b.vline(
        m.p(x, 0.0).x,
        m.p(0.0, 513.0).y,
        m.p(0.0, 525.0).y,
        2.4 * k,
        p.yellow,
    );
    let thr = feed.spec.get("thr");
    if feed.trig == 0 {
        x -= 18.0;
        x -= word(
            b,
            s,
            m,
            &name,
            (x, 523.0),
            Align2::RIGHT_CENTER,
            Src::Key("face.cedo.key_level"),
        ) + 6.0;
        let y = m.p(0.0, 519.0).y;
        b.hline(m.p(x - 18.0, 0.0).x, m.p(x, 0.0).x, y, 1.4 * k, p.yellow);
        x -= 18.0 + 18.0;
        signed(thr, &mut text);
        text.push_str("\u{a0}dB");
        x -= word(
            b,
            s,
            m,
            &mono(11.5, p.g_ink),
            (x, 523.0),
            Align2::RIGHT_CENTER,
            Src::Str(&text),
        ) + 6.0;
        x -= word(
            b,
            s,
            m,
            &name,
            (x, 523.0),
            Align2::RIGHT_CENTER,
            Src::Key("face.cedo.threshold"),
        ) + 6.0;
        let line = [pos2(m.p(x - 18.0, 0.0).x, y), pos2(m.p(x, 0.0).x, y)];
        b.dashed(&line, 1.6 * k, p.yellow, 6.0 * k, 4.0 * k);
    }
    // The seconds.
    let ink = mono(11.0, p.g_dim);
    let span = (HISTORY as f32 / RATE).round();
    for sec in 0..=span as i32 {
        let x = x1 - (x1 - x0) * sec as f32 / span;
        let edge = sec == 0 || sec == span as i32;
        b.vline(
            m.p(x, 0.0).x,
            r.top(),
            r.bottom(),
            k,
            if edge { p.grid_hi } else { p.grid },
        );
        text.clear();
        if sec == 0 {
            text.push_str(frame::tr("face.cedo.at_now"));
        } else {
            let _ = write!(text, "\u{2212}{sec}\u{a0}s");
        }
        let align = match sec {
            0 => Align2::RIGHT_CENTER,
            q if q == span as i32 => Align2::LEFT_CENTER,
            _ => Align2::CENTER_CENTER,
        };
        word(b, s, m, &ink, (x, y1 + 17.0), align, Src::Str(&text));
    }
    // The reduction's scale on the right.
    let depth = feed.depth();
    let (full, step) = paper_scale(depth);
    let line = |b: &mut Brush, g: f32, text: &str| {
        let y = y0 + (y1 - y0) * g / full;
        let col = if g == 0.0 || g == full {
            p.grid_hi
        } else {
            p.grid
        };
        b.hline(r.left(), r.right(), m.p(0.0, y).y, k, col);
        word(
            b,
            s,
            m,
            &ink,
            (x1 + 8.0, y + 4.0),
            Align2::LEFT_CENTER,
            Src::Str(text),
        );
    };
    line(b, 0.0, "0\u{a0}dB");
    let mut g = step;
    while g < full - 0.5 && (full - g) / full * (y1 - y0) > 14.0 {
        text.clear();
        figure(g, &mut text);
        text.push_str("\u{a0}dB");
        line(b, g, &text);
        g += step;
    }
    text.clear();
    if depth >= DEPTH_INF {
        // Silence runs off the paper's foot.
        text.push('\u{2264}');
        figure(full, &mut text);
    } else {
        figure(full, &mut text);
        text.push_str("\u{a0}dB");
    }
    line(b, full, &text);
    let level = |db: f32| r.bottom() - r.height() * ((db + 60.0) / 60.0).clamp(0.0, 1.0);
    if feed.trig == 0 {
        // The key's own scale on the left, the threshold across it.
        for db in [0, 30, 60] {
            text.clear();
            if db > 0 {
                text.push('\u{2212}');
            }
            let _ = write!(text, "{db}\u{a0}dB");
            word(
                b,
                s,
                m,
                &mono(11.0, p.yellow),
                (x0 - 8.0, y0 + (y1 - y0) * db as f32 / 60.0 + 4.0),
                Align2::RIGHT_CENTER,
                Src::Str(&text),
            );
        }
    }
    trace(b, s, m, p, r, full, &level, feed);
    if feed.trig == 0 {
        let y = level(thr);
        let line = [pos2(r.left(), y), pos2(r.right(), y)];
        b.dashed(&line, 1.4 * k, p.yellow, 6.0 * k, 4.0 * k);
    }
}

/// The paper's trace: the reduction at each point, a spike where it went deeper between two;
/// a cycle's fall where the cycle began (the phase at the point after says how long ago).
#[allow(clippy::too_many_arguments)]
fn trace(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CedoInk,
    r: Rect,
    full: f32,
    level: &dyn Fn(f32) -> f32,
    feed: &Feed<'_>,
) {
    let k = m.k;
    let view = feed.view;
    if view.is_empty() {
        // Nothing heard yet: what it waits for.
        let wait = ["cedo.d.wait_key", "cedo.d.wait_song", "cedo.d.wait_notes"][feed.trig];
        word(
            b,
            s,
            m,
            &sans(12.0, p.g_dim),
            (WAIT.0, WAIT.1),
            Align2::CENTER_CENTER,
            Src::Key(wait),
        );
        return;
    }
    let red = |g: f32| r.top() + r.height() * (g / full).clamp(0.0, 1.0);
    let n = view.len();
    let step = r.width() / (HISTORY - 1) as f32;
    let x0 = r.right() - step * (n - 1) as f32;
    let cycle = cycle_ms(feed.spec, feed.tempo()) * RATE / 1_000.0;
    let mut all = [Point::QUIET; HISTORY];
    for (slot, q) in all.iter_mut().zip(view.points()) {
        *slot = *q;
    }
    let all = &all[..n];
    // Whether point `i` holds a start: the key's first point over the threshold, a cycle's.
    let starts = |i: usize| match (feed.trig, all[i].hit) {
        (0, Hit::Key) => i == 0 || all[i - 1].hit != Hit::Key,
        (1 | 2, Hit::Cycle) => true,
        _ => false,
    };
    let jump = 0.02 * full;
    let mut line = [Pos2::ZERO; 3 * HISTORY];
    // Where the line turns back up from a fall: its runs are drawn apart (a stroke through
    // so sharp a corner loses its width).
    let mut turns = [0usize; HISTORY];
    let mut nc = 0;
    let mut ticks = [0.0f32; HISTORY];
    let (mut nl, mut nt) = (0, 0);
    let mut put = |x: f32, g: f32| {
        line[nl] = pos2(x, red(g));
        nl += 1;
        nl
    };
    let mut before = all[0].at;
    for (i, q) in all.iter().enumerate() {
        let x = x0 + step * i as f32;
        let mut fell = None;
        if feed.trig != 0 && i + 1 < n && starts(i + 1) && q.at > before + jump {
            // The edge's smoothing began the fall a moment early: it is the next cycle's.
            put(x, before);
            continue;
        }
        if starts(i) {
            // When it began: as long before the point as its phase says.
            let ago = if feed.trig == 0 {
                0.0
            } else {
                (q.phase * cycle).clamp(0.0, 1.0)
            };
            let at = (x - step * ago).max(r.left());
            ticks[nt] = at;
            nt += 1;
            fell = Some(at);
        }
        let deep = q.gr.max(q.at);
        match fell {
            Some(at) if i > 0 && deep > before + jump => {
                put(at, before);
                turns[nc] = put(at, deep) - 1;
                nc += 1;
            }
            _ if deep > before.max(q.at) + jump => {
                put(x - 0.5 * step, deep);
            }
            _ => {}
        }
        put(x, q.at);
        before = q.at;
    }
    b.area(&line[..nl], r.top(), with_alpha(p.cyan, 0.20));
    if feed.trig == 0 {
        let mut keys = [Pos2::ZERO; HISTORY];
        for (i, q) in all.iter().enumerate() {
            keys[i] = pos2(x0 + step * i as f32, level(q.key_db));
        }
        b.polyline(&keys[..n], 1.2 * k, with_alpha(p.yellow, 0.85));
    }
    let mut from = 0;
    for to in turns[..nc].iter().copied().chain([nl - 1]) {
        if to > from {
            beam(b, m, p, &line[from..=to], 1.6);
        }
        from = to;
    }
    for x in &ticks[..nt] {
        b.vline(*x, r.bottom() - 8.0 * k, r.bottom(), 2.4 * k, p.yellow);
    }
}

/// The middle of the paper, where what it waits for is written.
const WAIT: (f32, f32) = (651.0, 566.0);
