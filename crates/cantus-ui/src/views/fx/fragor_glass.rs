//! The head's window (round 49, ADR 0190): one pane of glass. On the left, a cycle of the
//! note going in (faint) and coming out; on the right the twelve harmonics as twelve
//! valves, each one's lit column its level — odd ones solid, even ones hatched, the
//! dominant ones capped and dotted. The numbers are the display's own (`fragor_view`).
//!
//! Round 51 (batch 8, the polished *Cabezal*): the pane gives 22 pt to the panel (66 … 228),
//! the valves and the cycle shorten with it, the cycle's zero line is drawn a step stronger
//! and named, the scales are 11 pt, and the legend says what the cap and dot mean.

use super::super::canvas;
use super::amp::{c, cubic, strip, word, Map, Type, GLASS_BOTTOM};
use super::view::{Curves, HARMONICS};
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::fragor_head::{self as pal, Head};
use crate::kit::text::Src;
use crate::kit::{Brush, Fill};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};
use std::fmt::Write as _;

/// The valves' first centre and their pitch, board points.
const FIRST: f32 = 422.0;
const PITCH: f32 = 56.0;
/// Where the harmonics' 0 dB and −72 dB lie.
const TOP: f32 = 112.0;
const BOTTOM: f32 = 196.0;
const FLOOR: f32 = 72.0;
/// A valve: where its walls meet its dome, its foot (the socket's line), and where a
/// column stands on (6 pt above the foot, as the board's).
const WALL: f32 = 113.0;
const BASE: f32 = 204.0;
const FOOT: f32 = BASE - 6.0;
/// The pane's inner edges (40 … 1100) less the 16-pt margin: where the cycle's «0» and its
/// title begin and where the dB scale ends (round 51: the plot and the grid narrowed for
/// them, the type kept).
const LEFT: f32 = 56.0;
const RIGHT: f32 = 1084.0;
/// Where the valves' grid ends, 6 pt before the widest scale figure («−72», 20 pt at 11).
const GRID_END: f32 = 1058.0;
/// The middle of the row of words under the pane's two halves (the cycle's legend, the
/// valves' numbers).
/// One baseline for both, 3 pt over the pane's inner edge (`GLASS_BOTTOM` − 4), as the
/// board's legend stood 3 pt over its pane: the row's middle at 11 pt (round 51: «In / Out»
/// sat on the edge).
const UNDER: f32 = GLASS_BOTTOM - 7.0 - 0.375 * 11.0;

thread_local! {
    static FMT: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// A whole number with a true minus (U+2212) when it is below zero (round 51: never a
/// hyphen).
struct Minus(f32);

impl std::fmt::Display for Minus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let r = self.0.round();
        if r < 0.0 {
            write!(f, "\u{2212}{:.0}", -r)
        } else {
            write!(f, "{:.0}", r.abs())
        }
    }
}

/// Words built into the thread's string, handed to `f`.
fn said(args: std::fmt::Arguments<'_>, f: impl FnOnce(&str)) {
    FMT.with(|s| {
        let mut s = s.borrow_mut();
        s.clear();
        let _ = s.write_fmt(args);
        f(&s);
    });
}

/// What the window shows.
pub(super) struct Shown<'a> {
    pub curves: &'a Curves,
    /// The level the cycle was played at, dBFS.
    pub db: i32,
    pub playing: bool,
    /// No pedal on the board.
    pub empty: bool,
}

struct Ink {
    trace: Color32,
    light: Color32,
    label: Color32,
    grid: Color32,
    hatch: Color32,
    input: Color32,
}

/// Paint the window.
pub(super) fn window(b: &mut Brush, m: &Map, head: &Head, shown: &Shown<'_>) {
    let g = &head.glass;
    let ink = Ink {
        trace: c(g.trace),
        light: c(g.light),
        label: c(g.label),
        grid: c(g.grid),
        hatch: c(g.hatch),
        input: c(g.input),
    };
    let h = GLASS_BOTTOM - 66.;
    b.rrect(m.r(36., 66., 1068., h), m.l(10.0), Fill::Solid(c(g.frame)));
    let inner = m.r(40., 70., 1060., h - 8.);
    let stops = [(0.0, c(g.top)), (0.5, c(g.mid)), (1.0, c(g.bottom))];
    b.rrect(inner, m.l(7.0), Fill::Stops(&stops));
    b.rrect_stroke(
        m.r(36.5, 66.5, 1067., h - 1.),
        m.l(10.0),
        m.l(2.0),
        mix(c(head.panel.top), c(pal::BLACK), 0.15),
    );
    // The glass' one reflection.
    let glint = [
        m.p(60., 72.),
        m.p(258., 72.),
        m.p(132., GLASS_BOTTOM - 6.),
        m.p(46., GLASS_BOTTOM - 6.),
        m.p(46., 112.),
    ];
    b.polygon(&glint, with_alpha(c(pal::WHITE), 0.022));
    cycle(b, m, &ink, shown);
    harmonics(b, m, head, &ink, shown);
}

fn legend(b: &mut Brush, m: &Map, at: (f32, f32), align: Align2, key: &str, ink: Color32) -> Rect {
    word(
        b,
        m,
        m.p(at.0, at.1),
        align,
        Src::Key(key),
        11.0,
        Type::Legend,
        ink,
        true,
    )
}

/// One cycle: the note going in and coming out.
fn cycle(b: &mut Brush, m: &Map, ink: &Ink, shown: &Shown<'_>) {
    const N: usize = 240;
    // The plot starts 11 pt in from the margin: room for its «0» and 4 pt beside it.
    let (x0, x1, y0, y1) = (LEFT + 11.0, 352.0f32, 100.0f32, 204.0f32);
    legend(
        b,
        m,
        (LEFT, 82.),
        Align2::LEFT_CENTER,
        "fragor.cycle",
        ink.label,
    );
    said(format_args!("{} dBFS", Minus(shown.db as f32)), |s| {
        word(
            b,
            m,
            m.p(x1, 82.),
            Align2::RIGHT_CENTER,
            Src::Str(s),
            // 12 pt (the board's), so its unit, set a size down, is 11.
            12.0,
            Type::Digits,
            ink.light,
            false,
        );
    });
    let px = b.px();
    for i in 0..5 {
        let x = m.p(x0 + (x1 - x0) * i as f32 / 4.0, 0.).x;
        b.vline(
            x,
            m.p(0., y0).y,
            m.p(0., y1).y,
            px,
            with_alpha(ink.grid, 0.7),
        );
    }
    // The zero line: a step stronger than the graticule, and named.
    let mid = (y0 + y1) * 0.5;
    b.hline(
        m.p(x0, 0.).x,
        m.p(x1, 0.).x,
        m.p(0., mid).y,
        px.max(m.l(1.0)),
        mix(ink.grid, ink.label, 0.23),
    );
    word(
        b,
        m,
        m.p(x0 - 4., mid),
        Align2::RIGHT_CENTER,
        Src::Str("0"),
        11.0,
        Type::Digits,
        ink.label,
        false,
    );
    let cycle = &shown.curves.cycle;
    if cycle.len() > 1 {
        let n = cycle.len().min(N);
        let amp = (y1 - y0) * 0.5 * 0.96;
        let lvl = cantus_dsp::math::db_to_gain(shown.db as f32).max(1e-6);
        let peak = shown.curves.peak.max(1e-6);
        let at = |i: usize, v: f32| {
            m.p(
                x0 + (x1 - x0) * i as f32 / (n - 1) as f32,
                mid - v.clamp(-1.05, 1.05) * amp,
            )
        };
        let mut pts = [Pos2::ZERO; N];
        for (i, p) in pts.iter_mut().enumerate().take(n) {
            *p = at(i, cycle[i].0 / lvl);
        }
        b.polyline(&pts[..n], m.l(1.2), with_alpha(ink.input, 0.8));
        for (i, p) in pts.iter_mut().enumerate().take(n) {
            *p = at(i, cycle[i].1 / peak);
        }
        b.polyline(&pts[..n], m.l(8.0), with_alpha(ink.trace, 0.10));
        b.polyline(&pts[..n], m.l(5.0), with_alpha(ink.trace, 0.18));
        b.polyline(&pts[..n], m.l(2.0), mix(ink.trace, ink.light, 0.25));
        if shown.playing {
            let top = (0..n)
                .max_by(|a, z| cycle[*a].1.total_cmp(&cycle[*z].1))
                .unwrap_or(0);
            let p = pts[top];
            b.circle(p, m.l(6.0), Fill::Solid(with_alpha(ink.trace, 0.3)));
            b.circle(p, m.l(3.0), Fill::Solid(ink.light));
        }
    }
    // The legend under the plot: what each line is.
    for (x, w, col, key, text) in [
        (248.0, 1.5, ink.input, "fragor.wave.in", 267.0),
        (302.0, 2.5, ink.trace, "fragor.wave.out", 321.0),
    ] {
        let r = word(
            b,
            m,
            m.p(text, UNDER),
            Align2::LEFT_CENTER,
            Src::Key(key),
            11.0,
            Type::Words,
            ink.label,
            false,
        );
        b.hline(m.p(x, 0.).x, r.left() - m.l(5.0), r.center().y, m.l(w), col);
    }
    b.vline(
        m.p(376., 0.).x,
        m.p(0., 78.).y,
        m.p(0., GLASS_BOTTOM - 12.).y,
        px,
        ink.grid,
    );
}

/// The twelve harmonics as twelve valves, their scale and legend.
fn harmonics(b: &mut Brush, m: &Map, head: &Head, ink: &Ink, shown: &Shown<'_>) {
    let cv = shown.curves;
    legend(
        b,
        m,
        (394., 82.),
        Align2::LEFT_CENTER,
        "fragor.harmonics",
        ink.label,
    );
    // The legend, right to left from over the scale: what the cap and dot mean (the
    // harmonics that shape the sound, the rule below), its mark, Even, its swatch, Odd,
    // its swatch.
    let r = word(
        b,
        m,
        m.p(1072., 82.),
        Align2::RIGHT_CENTER,
        Src::Key("face.fragor.shapes"),
        11.0,
        Type::Words,
        ink.label,
        false,
    );
    let (l, rt) = (r.left() - m.l(22.0), r.left() - m.l(8.0));
    b.hline(l, rt, r.center().y + m.l(1.0), m.l(2.0), ink.light);
    b.circle(
        pos2((l + rt) * 0.5, r.center().y - m.l(5.5)),
        m.l(2.4),
        Fill::Solid(ink.light),
    );
    let r = word(
        b,
        m,
        pos2(l - m.l(14.0), r.center().y),
        Align2::RIGHT_CENTER,
        Src::Key("fragor.even"),
        11.0,
        Type::Words,
        ink.label,
        false,
    );
    let side = m.l(9.0);
    let sw = Rect::from_center_size(pos2(r.left() - m.l(9.0), r.center().y), vec2(side, side));
    canvas::hatch(b, sw, m.l(4.0), m.l(1.0), ink.label);
    b.rrect_stroke(sw, 0.0, m.l(1.0), ink.label);
    let r = word(
        b,
        m,
        pos2(sw.left() - m.l(14.0), r.center().y),
        Align2::RIGHT_CENTER,
        Src::Key("fragor.odd"),
        11.0,
        Type::Words,
        ink.label,
        false,
    );
    let sw = Rect::from_center_size(pos2(r.left() - m.l(9.0), r.center().y), vec2(side, side));
    b.rrect(sw, m.l(1.0), Fill::Solid(ink.trace));
    let px = b.px();
    for db in [0.0f32, -24.0, -48.0, -72.0] {
        let y = TOP + (BOTTOM - TOP) * (-db / FLOOR);
        b.hline(
            m.p(394., 0.).x,
            m.p(GRID_END, 0.).x,
            m.p(0., y).y,
            px,
            with_alpha(ink.grid, 0.65),
        );
        said(format_args!("{}", Minus(db)), |s| {
            word(
                b,
                m,
                m.p(RIGHT, y),
                Align2::RIGHT_CENTER,
                Src::Str(s),
                11.0,
                Type::Digits,
                ink.label,
                false,
            );
        });
    }
    // The harmonics that shape the sound: the strongest three above the fundamental, and
    // any within 6 dB of the strongest.
    let mut order: [usize; HARMONICS - 1] = std::array::from_fn(|i| i + 1);
    order.sort_unstable_by(|a, z| cv.harm[*z].total_cmp(&cv.harm[*a]));
    let loudest = cv.harm[order[0]];
    let dominant = |h: usize| {
        h > 0
            && cv.harm[h] > -FLOOR + 6.0
            && (order[..3].contains(&h) || cv.harm[h] > loudest - 6.0)
    };
    for h in 0..HARMONICS {
        let strong = !shown.empty && dominant(h);
        let v = cv.harm[h].clamp(-FLOOR, 0.0);
        let cx = FIRST + PITCH * h as f32;
        valve(b, m, ink, cx, v, h, strong);
        said(format_args!("{}", h + 1), |s| {
            word(
                b,
                m,
                m.p(cx, UNDER),
                Align2::CENTER_CENTER,
                Src::Str(s),
                11.0,
                Type::Digits,
                if strong || h == 0 {
                    ink.light
                } else {
                    ink.label
                },
                false,
            );
        });
    }
    if shown.empty {
        let plate = c(head.glass.mid);
        let at = m.p((394. + GRID_END) * 0.5, (WALL + BASE) * 0.5);
        let w = m.l(280.0);
        let r = Rect::from_center_size(at, vec2(w, m.l(28.0)));
        b.rrect(r, m.l(6.0), Fill::Solid(plate));
        b.rrect_stroke(r, m.l(6.0), b.px(), ink.grid);
        word(
            b,
            m,
            at,
            Align2::CENTER_CENTER,
            Src::Key("fragor.empty"),
            13.0,
            Type::Words,
            ink.light,
            false,
        );
    } else {
        said(format_args!("THD {:.1} %", cv.thd), |s| {
            word(
                b,
                m,
                m.p(718., 82.),
                Align2::CENTER_CENTER,
                Src::Str(s),
                13.0,
                Type::Digits,
                ink.light,
                false,
            );
        });
    }
}

/// One valve at board x `cx`: its envelope, its column at `v` dB, its socket.
fn valve(b: &mut Brush, m: &Map, ink: &Ink, cx: f32, v: f32, h: usize, strong: bool) {
    let p = |dx: f32, y: f32| m.p(cx + dx, y);
    let height = (BOTTOM - TOP) * (v + FLOOR) / FLOOR;
    let top = BOTTOM - height;
    let lit = v > -FLOOR + 0.5;
    if lit && (h == 0 || strong) {
        let at = p(0., top + height * 0.45);
        let rad = vec2(34.0, 34.0) * m.k;
        b.radial(
            m.r(cx - 34., 76., 68., GLASS_BOTTOM - 88.),
            at,
            rad,
            &[
                (0.0, with_alpha(ink.trace, 0.20)),
                (1.0, with_alpha(ink.trace, 0.0)),
            ],
            8,
        );
    }
    // The envelope: a dome on straight walls.
    let dome: [Pos2; 20] = cubic([
        p(-17., WALL),
        p(-17., WALL - 22.7),
        p(17., WALL - 22.7),
        p(17., WALL),
    ]);
    let envelope: [Pos2; 22] = std::array::from_fn(|i| match i {
        0 => p(-17., BASE),
        21 => p(17., BASE),
        _ => dome[i - 1],
    });
    b.polygon(&envelope, with_alpha(c(pal::WHITE), 0.035));
    if lit {
        let bar = Rect::from_min_max(p(-9., top), p(9., FOOT));
        if (h + 1) % 2 == 1 {
            let a = if strong || h == 0 { 1.0 } else { 0.82 };
            let stops = [
                (0.0, with_alpha(mix(ink.trace, ink.light, 0.4), a)),
                (0.35, with_alpha(ink.trace, a)),
                (1.0, with_alpha(mix(ink.trace, c(pal::BLACK), 0.45), a)),
            ];
            b.rrect(bar, m.l(2.0).min(bar.height() * 0.5), Fill::Stops(&stops));
            if height > 6.0 {
                b.vline(
                    bar.center().x,
                    bar.top() + m.l(3.0),
                    bar.bottom() - m.l(2.0),
                    m.l(1.6),
                    with_alpha(mix(ink.light, c(pal::WHITE), 0.5), 0.85),
                );
            }
        } else {
            b.rect(bar, Fill::Solid(with_alpha(ink.trace, 0.10)));
            canvas::hatch(b, bar, m.l(6.0), m.l(1.0), with_alpha(ink.hatch, 0.75));
            b.rrect_stroke(bar, m.l(1.0), m.l(1.2), ink.hatch);
        }
    }
    if strong {
        b.hline(
            p(-13., 0.).x,
            p(13., 0.).x,
            p(0., top - 1.).y,
            m.l(2.0),
            ink.light,
        );
        b.circle(p(0., top - 8.), m.l(2.4), Fill::Solid(ink.light));
    }
    // The getter's silver flash in the dome, the mica spacer, the anode's ears.
    let g = WALL - 4.;
    let upper: [Pos2; 12] = cubic([p(-15., g), p(-15., g - 16.5), p(15., g - 16.5), p(15., g)]);
    let lower: [Pos2; 12] = cubic([p(-15., g), p(-6., g - 5.), p(6., g - 5.), p(15., g)]);
    strip(
        b,
        &upper,
        &lower,
        (p(0., g - 12.).y, p(0., g).y),
        (
            with_alpha(c(pal::GETTER_TOP), 0.55),
            with_alpha(c(pal::GETTER_BOTTOM), 0.55),
        ),
    );
    b.hline(
        p(-15., 0.).x,
        p(15., 0.).x,
        p(0., WALL - 3.).y,
        m.l(1.2),
        with_alpha(c(pal::MICA), 0.55),
    );
    for side in [-12.0f32, 12.0] {
        b.vline(
            p(side, 0.).x,
            p(0., WALL - 1.).y,
            p(0., BASE - 3.).y,
            m.l(1.0),
            with_alpha(c(pal::ANODE_EAR), 0.45),
        );
    }
    b.polyline(&envelope, m.l(1.0), with_alpha(c(pal::ENVELOPE), 0.42));
    let shine: [Pos2; 10] = cubic([
        p(-13., WALL + 4.),
        p(-13., WALL - 8.),
        p(-9., WALL - 12.),
        p(-4., WALL - 13.),
    ]);
    b.polyline(&shine, m.l(1.6), with_alpha(c(pal::WHITE), 0.45));
    b.vline(
        p(-13., 0.).x,
        p(0., WALL + 14.).y,
        p(0., BASE - 14.).y,
        m.l(1.0),
        with_alpha(c(pal::WHITE), 0.14),
    );
    let socket = m.r(cx - 19., BASE - 3., 38., 9.);
    b.rrect(
        socket,
        m.l(2.0),
        Fill::V(c(pal::SOCKET_TOP), c(pal::SOCKET_BOTTOM)),
    );
    b.rrect_stroke(socket, m.l(2.0), m.l(0.8), c(pal::SOCKET_EDGE));
}
