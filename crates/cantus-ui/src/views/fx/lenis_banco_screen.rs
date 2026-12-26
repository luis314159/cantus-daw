//! The bench's screen (round 51, sixth batch; the approved board
//! `docs/round51/faces6/lenis-A.png`, `tools/design/r51faces6/lenis.py`'s `screen`): the
//! graticule that says *why* a peak is cut. Over one frequency axis (20 Hz … 20 kHz,
//! logarithmic), top to bottom: the cut per frequency hanging from the top; the From / To
//! limits in their own row; the spectrum in, the outline the detector judges it against
//! (Sharpness sets its width), the threshold over that outline (Selectivity sets its
//! height), what is shaved off each peak hatched rose between the spectrum in and out, and
//! the most-cut ring named with its numbers; the focus curve with its six band handles.
//!
//! The spectrum and the cut are the engine's (`super::picture`). The outline, the threshold
//! and the ring's numbers are the unit's own law (`cantus_dsp::lenis::detect`) ported to the
//! picture's 128 points, as the board computes them: the spectrum smoothed over a box of
//! `envelope_octaves(sharpness)`, its peaks clipped at the estimate plus 1 dB and smoothed
//! again, three times; the threshold `threshold_db(selectivity)` over it; the cut
//! `reduction_db` of the bump at the depth weighted by the focus (the soft gate `e/(e + 4)`).

use super::super::board::{Map, Words};
use super::banco_parts::{mono, mono_bold, sans, text_w, BLACK, WHITE};
use super::picture::Picture;
use super::screen::{removed_db, Grip, Plot};
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::LenisInk;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use cantus_dsp::lenis::{detect, display_hz, LenisSettings, DISPLAY, FOCUS_BANDS};
use cantus_dsp::math;
use egui::{pos2, vec2, Align2, Pos2, Rect};

/// The glass (board points, inside the bezel at 60, 66, 884 × 540).
pub(super) const GLASS: (f32, f32, f32, f32) = (72.0, 78.0, 860.0, 516.0);
/// The axis's span across the glass.
pub(super) const PX0: f32 = GLASS.0 + 86.0;
pub(super) const PX1: f32 = GLASS.0 + GLASS.2 - 40.0;
/// The legend's baseline; the cut lane (0 … 12 dB down from its top).
const LY: f32 = GLASS.1 + 20.0;
pub(super) const CY0: f32 = GLASS.1 + 36.0;
const CY1: f32 = GLASS.1 + 92.0;
const CUT_DB: f32 = 12.0;
/// The limits' row (their tabs 21 tall).
pub(super) const RY: f32 = GLASS.1 + 100.0;
pub(super) const TAB_H: f32 = 21.0;
/// The spectrum (0 … −80 dBFS) and the focus lane (twice … left alone).
pub(super) const SY0: f32 = GLASS.1 + 130.0;
pub(super) const SY1: f32 = GLASS.1 + 346.0;
pub(super) const FY0: f32 = GLASS.1 + 370.0;
pub(super) const FY1: f32 = GLASS.1 + 446.0;
const FLOOR_DB: f32 = -80.0;
/// The axis's baseline.
const AY: f32 = GLASS.1 + GLASS.3 - 16.0;
/// The band handles' radius and the focus curve's gap under each.
const NODE_R: f32 = 9.0;
const NODE_GAP: f32 = 14.0;

/// The most-cut ring: where it is and the law's numbers for it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Ring {
    /// Its display point and frequency.
    pub i: usize,
    pub hz: f32,
    /// How far it stands over the outline, and the law's cut of it, dB.
    pub over: f32,
    pub cut: f32,
}

/// The law on the picture: the outline, the threshold over it, and the ring cut most — where
/// the picture's cut stands highest (the bar the lane draws tallest), how far it stands over
/// the outline there, and that cut: the sentence, the bars, the shaved spectrum and the Most
/// cut readout name one peak of one frame.
#[derive(Clone, Debug)]
pub struct Law {
    pub outline: [f32; DISPLAY],
    pub threshold: f32,
    pub ring: Option<Ring>,
}

impl Law {
    /// The law at `set` on the spectrum `level` (dBFS per display point) and the engine's
    /// `cut` of each point (dB).
    pub fn of(set: &LenisSettings, level: &[f32; DISPLAY], cut: &[f32; DISPLAY]) -> Law {
        let outline = outline(level, detect::envelope_octaves(set.sharpness));
        let threshold = detect::threshold_db(set.selectivity);
        let mut ring: Option<Ring> = None;
        for i in 0..DISPLAY {
            let c = cut[i];
            if c >= 0.05 && ring.is_none_or(|r| c > r.cut) {
                ring = Some(Ring {
                    i,
                    hz: display_hz(i),
                    over: level[i] - outline[i],
                    cut: c,
                });
            }
        }
        Law {
            outline,
            threshold,
            ring,
        }
    }
}

/// The detector's outline, its way (the board's `outline`): the spectrum smoothed over a
/// box `width` octaves wide, the peaks clipped at the estimate + 1 dB and smoothed again,
/// three times. The points are evenly spaced in octaves, so the box is a run of points.
pub fn outline(level: &[f32; DISPLAY], width: f32) -> [f32; DISPLAY] {
    let step = math::log2(display_hz(1) / display_hz(0));
    let half = ((0.5 * width / step) + 1e-3).floor().max(0.0) as usize;
    let mut cur = *level;
    let mut env = *level;
    let mut sum = [0.0f32; DISPLAY + 1];
    for _ in 0..detect::PASSES {
        for (i, c) in cur.iter().enumerate() {
            sum[i + 1] = sum[i] + c;
        }
        for (i, e) in env.iter_mut().enumerate() {
            let a = i.saturating_sub(half);
            let z = (i + half + 1).min(DISPLAY);
            *e = (sum[z] - sum[a]) / (z - a) as f32;
        }
        for ((c, l), e) in cur.iter_mut().zip(level).zip(&env) {
            *c = l.min(e + detect::CLIP_DB);
        }
    }
    env
}

/// The words the screen writes that change only with the settings or the ring (made by the
/// face, kept between frames).
pub(super) struct Said<'a> {
    pub frame: &'a str,
    pub from: &'a str,
    pub to: &'a str,
    /// The ring's sentence (empty with no ring).
    pub ring: &'a str,
}

/// What the screen drew (tests read it).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Drawn {
    /// The cut lane's bars.
    pub bars: usize,
    /// The stretches of the spectrum hatched as shaved off.
    pub shaved: usize,
    /// The outline and the threshold drawn (a signal is on the screen).
    pub outline: bool,
}

/// The board x of a screen x.
pub(super) fn board_x(m: &Map, x: f32) -> f32 {
    (x - m.p(0.0, 0.0).x) / m.k
}

/// The y of a level on the spectrum (screen).
fn y_db(m: &Map, db: f32) -> f32 {
    let t = (-db).clamp(0.0, -FLOOR_DB) / -FLOOR_DB;
    m.p(0.0, SY0 + (SY1 - SY0) * t).y
}

/// A tab's width for its words (board points), as the board draws it.
pub(super) fn tab_w(ctx: &egui::Context, s: &Style, m: &Map, p: &LenisInk, words: &str) -> f32 {
    text_w(ctx, s, m, &tab_words(p), Src::Str(words)) + 14.0
}

fn tab_words(p: &LenisInk) -> Words {
    sans(11.5, mix(p.amber, WHITE, 0.55)).strong()
}

/// Where a limit's tab stands (board): from its line for From, to its line for To, kept on
/// the axis.
pub(super) fn tab_rect(
    m: &Map,
    plot: &Plot,
    set: &LenisSettings,
    hi: bool,
    w: f32,
) -> (f32, f32, f32, f32) {
    let x = board_x(m, plot.x(if hi { set.high_hz } else { set.low_hz }));
    let x0 = if hi { x - w } else { x };
    (x0.clamp(PX0, PX1 - w), RY, w, TAB_H)
}

/// The legend's marks.
#[derive(Copy, Clone)]
enum Mark {
    Line(egui::Color32),
    Hatch,
    Dash,
    Band,
}

/// The screen: the legend and the frame, the cut lane, the limits, the spectrum with the
/// law drawn over it, the ring's sentence, the focus lane and its handles, the axis.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LenisInk,
    plot: &Plot,
    set: &LenisSettings,
    pic: &Picture,
    law: &Law,
    (sel, hot): (usize, Option<Grip>),
    said: &Said<'_>,
) -> Drawn {
    let mut drawn = Drawn::default();
    legend(b, s, m, p, set.delta);
    drawn.bars = lane(b, s, m, p, plot, pic, said.frame);
    // The screen beyond the limits, shaded.
    let (x0, x1) = (plot.x(set.low_hz), plot.x(set.high_hz));
    let (top, foot) = (m.p(0.0, SY0).y, m.p(0.0, FY1).y);
    let (left, right) = (m.p(PX0, 0.0).x, m.p(PX1, 0.0).x);
    let dark = Fill::Solid(with_alpha(BLACK, 0.28));
    if x0 > left + 0.5 {
        b.rect(Rect::from_min_max(pos2(left, top), pos2(x0, foot)), dark);
    }
    if x1 < right - 0.5 {
        b.rect(Rect::from_min_max(pos2(x1, top), pos2(right, foot)), dark);
    }
    grid(b, s, m, p);
    if pic.seen {
        if set.delta {
            removed(b, m, p, plot, pic);
        } else {
            drawn.shaved = spectrum(b, m, p, plot, pic, law);
            drawn.outline = true;
            ring(b, s, m, p, plot, pic, law, said.ring);
        }
    } else {
        // On a patch of glass: the grid's lines would run through the words.
        let words = sans(11.5, p.g_dim);
        let tw = text_w(b.ctx(), s, m, &words, Src::Key("lenis.d.rest"));
        let (cx, cy) = ((PX0 + PX1) * 0.5, (SY0 + SY1) * 0.5 + 4.0);
        b.rrect(
            m.r(cx - tw * 0.5 - 8.0, cy - 10.0, tw + 16.0, 18.0),
            3.0 * m.k,
            Fill::Solid(p.glass),
        );
        words.put(
            b,
            s,
            m,
            (cx, cy),
            PX1 - PX0,
            Align2::CENTER_CENTER,
            Src::Key("lenis.d.rest"),
        );
    }
    if set.delta {
        sans(11.5, p.rose_hi).put(
            b,
            s,
            m,
            ((PX0 + PX1) * 0.5, SY0 + 18.0),
            PX1 - PX0,
            Align2::CENTER_CENTER,
            Src::Key("lenis.d.listening"),
        );
    }
    gates(b, s, m, p, plot, set, hot, said);
    focus(b, s, m, p, plot, set, sel, hot);
    axis(b, s, m, p);
    drawn
}

/// The legend along the glass's top: each colour and pattern named.
fn legend(b: &mut Brush, s: &Style, m: &Map, p: &LenisInk, delta: bool) {
    let k = m.k;
    let out = if delta {
        "lenis.d.removed"
    } else {
        "lenis.d.out"
    };
    let items = [
        (Mark::Line(p.teal), "lenis.d.spectrum"),
        (Mark::Line(p.rose), out),
        (Mark::Hatch, "face.lenis.shaved"),
        (Mark::Dash, "face.lenis.outline"),
        (Mark::Band, "face.lenis.threshold"),
        (Mark::Line(p.amber), "lenis.d.focus"),
    ];
    let words = sans(11.5, p.g_ink);
    let ctx = b.ctx().clone();
    let mut x = GLASS.0 + 18.0;
    let end = GLASS.0 + GLASS.2 - 12.0;
    for (mark, key) in items {
        let y = m.p(0.0, LY - 4.0).y;
        let (a, z) = (m.p(x, 0.0).x, m.p(x + 16.0, 0.0).x);
        match mark {
            Mark::Line(c) => b.segment(pos2(a, y), pos2(z, y), 2.2 * k, c, false),
            Mark::Hatch => {
                let r = m.r(x, LY - 10.0, 16.0, 11.0);
                b.rrect(r, 2.0 * k, Fill::Solid(with_alpha(p.rose, 0.45)));
                hatch_rect(b, r, 4.0 * k, 1.1 * k, with_alpha(p.rose_hi, 0.9));
            }
            Mark::Dash => b.dashed(
                &[pos2(a, y), pos2(z, y)],
                1.4 * k,
                p.outline,
                3.0 * k,
                3.0 * k,
            ),
            Mark::Band => {
                let r = m.r(x, LY - 10.0, 16.0, 11.0);
                b.rrect(r, 2.0 * k, Fill::Solid(with_alpha(p.outline, 0.16)));
                b.dashed(
                    &[r.left_top(), r.right_top()],
                    k,
                    with_alpha(p.outline, 0.8),
                    1.5 * k,
                    2.5 * k,
                );
            }
        }
        let tw = text_w(&ctx, s, m, &words, Src::Key(key));
        let room = (end - (x + 22.0)).max(0.0);
        words.put(
            b,
            s,
            m,
            (x + 22.0, LY),
            tw.min(room) + 2.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        x += 22.0 + tw + 20.0;
        if x > end {
            break;
        }
    }
}

/// Diagonal lines across `r` (the legend's swatch of what is shaved off).
fn hatch_rect(b: &mut Brush, r: Rect, step: f32, w: f32, c: egui::Color32) {
    let top = [r.left_top(), r.right_top()];
    let bottom = [r.left_bottom(), r.right_bottom()];
    hatch_between(b, &top, &bottom, step, w, c);
}

/// Diagonal lines `step` apart (down and to the right, on one grid so they run on across
/// segments) between two polylines that share their x: `top[i].y ≤ bottom[i].y`.
fn hatch_between(
    b: &mut Brush,
    top: &[Pos2],
    bottom: &[Pos2],
    step: f32,
    w: f32,
    c: egui::Color32,
) {
    // Where `fa + (fb − fa)·u ≥ 0` for u in 0 … 1.
    fn above(fa: f32, fb: f32) -> Option<(f32, f32)> {
        match (fa >= 0.0, fb >= 0.0) {
            (true, true) => Some((0.0, 1.0)),
            (false, false) => None,
            (true, false) => Some((0.0, fa / (fa - fb))),
            (false, true) => Some((fa / (fa - fb), 1.0)),
        }
    }
    let n = top.len().min(bottom.len());
    for i in 0..n.saturating_sub(1) {
        let (xa, xb) = (top[i].x, top[i + 1].x);
        if xb - xa < 1e-3 {
            continue;
        }
        let (t0, t1) = (top[i].y, top[i + 1].y);
        let (b0, b1) = (bottom[i].y, bottom[i + 1].y);
        let lo = xa - b0.max(b1);
        let hi = xb - t0.min(t1);
        let mut cc = (lo / step).ceil() * step;
        while cc <= hi {
            // The line y = x − cc: under the top and over the bottom.
            let under = above(xa - cc - t0, xb - cc - t1);
            let over = above(b0 - (xa - cc), b1 - (xb - cc));
            if let (Some(u), Some(v)) = (under, over) {
                let (u0, u1) = (u.0.max(v.0), u.1.min(v.1));
                if u1 > u0 {
                    let xa0 = xa + (xb - xa) * u0;
                    let xa1 = xa + (xb - xa) * u1;
                    b.segment(pos2(xa0, xa0 - cc), pos2(xa1, xa1 - cc), w, c, false);
                }
            }
            cc += step;
        }
    }
}

/// The cut per frequency: a bar for each display point hanging from the lane's top rule,
/// its scale on the right, its name and the frame's numbers under the rule. How many bars.
#[allow(clippy::too_many_arguments)]
fn lane(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LenisInk,
    plot: &Plot,
    pic: &Picture,
    frame: &str,
) -> usize {
    let k = m.k;
    let (left, right) = (m.p(PX0, 0.0).x, m.p(PX1, 0.0).x);
    b.hline(left, right, m.p(0.0, CY0).y, k, with_alpha(p.rose, 0.55));
    for db in [6.0f32, 12.0] {
        let yy = CY0 + (CY1 - CY0) * db / CUT_DB;
        b.hline(left, right, m.p(0.0, yy).y, k, p.grid);
        let words = if db < 9.0 { "6 dB" } else { "12 dB" };
        mono(11.0, p.rose_hi).put(
            b,
            s,
            m,
            (PX1 + 6.0, yy + 4.0),
            34.0,
            Align2::LEFT_CENTER,
            Src::Str(words),
        );
    }
    let mut bars = 0;
    let top = m.p(0.0, CY0).y;
    for i in 0..DISPLAY - 1 {
        let cut = pic.cut[i];
        if cut <= 0.05 {
            continue;
        }
        let (xa, xb) = (plot.x(display_hz(i)), plot.x(display_hz(i + 1)));
        let h = (CY1 - CY0) * cut.min(CUT_DB) / CUT_DB * k;
        let r = Rect::from_min_size(pos2(xa, top), vec2((xb - xa).max(0.8 * k), h));
        b.rect(r, Fill::Solid(p.rose));
        bars += 1;
    }
    sans(11.5, p.g_dim).put(
        b,
        s,
        m,
        (PX0 + 8.0, CY0 + 22.0),
        PX1 - PX0 - 16.0,
        Align2::LEFT_CENTER,
        Src::Key("lenis.d.cut"),
    );
    sans(11.0, p.g_dim).put(
        b,
        s,
        m,
        (PX0 + 8.0, CY0 + 40.0),
        PX1 - PX0 - 16.0,
        Align2::LEFT_CENTER,
        Src::Str(frame),
    );
    bars
}

/// The spectrum's levels (0 … −72 dBFS) and the frequency lines through the spectrum and the
/// focus lane.
fn grid(b: &mut Brush, s: &Style, m: &Map, p: &LenisInk) {
    let k = m.k;
    let (left, right) = (m.p(PX0, 0.0).x, m.p(PX1, 0.0).x);
    for (db, words) in [
        (0.0f32, "0"),
        (-24.0, "\u{2212}24"),
        (-48.0, "\u{2212}48"),
        (-72.0, "\u{2212}72"),
    ] {
        let y = y_db(m, db);
        b.hline(left, right, y, k, p.grid);
        let by = SY0 + (SY1 - SY0) * -db / -FLOOR_DB;
        mono(11.0, p.g_dim).put(
            b,
            s,
            m,
            (PX0 - 8.0, by + 4.0),
            60.0,
            Align2::RIGHT_CENTER,
            Src::Str(words),
        );
    }
    sans(11.0, p.g_dim).put(
        b,
        s,
        m,
        (PX0 - 8.0, SY1 + 4.0),
        60.0,
        Align2::RIGHT_CENTER,
        Src::Str("dBFS"),
    );
    let (top, foot) = (m.p(0.0, SY0).y, m.p(0.0, FY1).y);
    for (hz, decade) in [
        (50.0f32, false),
        (100.0, true),
        (200.0, false),
        (500.0, false),
        (1000.0, true),
        (2000.0, false),
        (5000.0, false),
        (10_000.0, true),
    ] {
        let x = m.p(fx(hz), 0.0).x;
        b.vline(x, top, foot, k, if decade { p.grid_hi } else { p.grid });
    }
}

/// The board x of a frequency.
pub(super) fn fx(hz: f32) -> f32 {
    PX0 + (PX1 - PX0) * math::log2(hz.clamp(20.0, 20_000.0) / 20.0) / math::log2(1000.0)
}

/// The spectrum and the law over it: the threshold band over the outline, the input's body,
/// what is shaved off (rose under its hatch, between the input and the output, where the
/// engine cuts), the outline dashed, the output, the input. How many shaved stretches.
fn spectrum(b: &mut Brush, m: &Map, p: &LenisInk, plot: &Plot, pic: &Picture, law: &Law) -> usize {
    let k = m.k;
    let mut input = [Pos2::ZERO; DISPLAY];
    let mut output = [Pos2::ZERO; DISPLAY];
    let mut env = [Pos2::ZERO; DISPLAY];
    let mut thr = [Pos2::ZERO; DISPLAY];
    for i in 0..DISPLAY {
        let x = plot.x(display_hz(i));
        let lv = pic.level[i];
        input[i] = pos2(x, y_db(m, lv));
        output[i] = pos2(x, y_db(m, lv - pic.cut[i]));
        env[i] = pos2(x, y_db(m, law.outline[i]));
        thr[i] = pos2(x, y_db(m, law.outline[i] + law.threshold));
    }
    let foot = m.p(0.0, SY1).y;
    b.between(&thr, &env, with_alpha(p.outline, 0.15));
    b.dashed(&thr, k, with_alpha(p.outline, 0.7), 1.5 * k, 2.5 * k);
    b.area(&input, foot, with_alpha(p.teal, 0.10));
    // What is shaved off: each stretch the engine cuts, a point either side.
    let mut shaved = 0;
    let mut i = 0;
    while i < DISPLAY {
        if pic.cut[i] <= 0.05 {
            i += 1;
            continue;
        }
        let mut j = i;
        while j < DISPLAY && pic.cut[j] > 0.05 {
            j += 1;
        }
        let (a, z) = (i.saturating_sub(1), (j + 1).min(DISPLAY));
        b.between(&input[a..z], &output[a..z], with_alpha(p.rose, 0.45));
        hatch_between(
            b,
            &input[a..z],
            &output[a..z],
            4.0 * k,
            1.2 * k,
            with_alpha(p.rose_hi, 0.95),
        );
        shaved += 1;
        i = j;
    }
    b.dashed(&env, 1.4 * k, with_alpha(p.outline, 0.85), 4.0 * k, 3.0 * k);
    b.polyline(&output, 1.8 * k, p.rose);
    if p.glow > 0.0 {
        b.polyline(&input, 5.0 * k, with_alpha(p.teal, 0.18));
    }
    b.polyline(&input, 2.0 * k, p.teal);
    shaved
}

/// With *What is removed* heard: what is taken away is the picture, lit rose, the input a
/// dim line over it.
fn removed(b: &mut Brush, m: &Map, p: &LenisInk, plot: &Plot, pic: &Picture) {
    let k = m.k;
    let mut input = [Pos2::ZERO; DISPLAY];
    let mut gone = [Pos2::ZERO; DISPLAY];
    for i in 0..DISPLAY {
        let x = plot.x(display_hz(i));
        input[i] = pos2(x, y_db(m, pic.level[i]));
        gone[i] = pos2(x, y_db(m, removed_db(pic.level[i], pic.cut[i])));
    }
    b.area(&gone, m.p(0.0, SY1).y, with_alpha(p.rose, 0.22));
    // Its line only where something is removed (the floor between stays dark).
    let lifted = |i: usize| removed_db(pic.level[i], pic.cut[i]) > FLOOR_DB + 1.0;
    let mut i = 0;
    while i < DISPLAY {
        if !lifted(i) {
            i += 1;
            continue;
        }
        let a = i.saturating_sub(1);
        while i < DISPLAY && lifted(i) {
            i += 1;
        }
        let z = (i + 1).min(DISPLAY);
        b.polyline(&gone[a..z], 1.8 * k, p.rose);
    }
    b.polyline(&input, 1.2 * k, with_alpha(p.teal, 0.45));
}

/// The most-cut ring named in the headroom, a dashed leader down to its tip.
#[allow(clippy::too_many_arguments)]
fn ring(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LenisInk,
    plot: &Plot,
    pic: &Picture,
    law: &Law,
    words: &str,
) {
    let Some(r) = law.ring else {
        return;
    };
    if words.is_empty() {
        return;
    }
    let k = m.k;
    let note = sans(11.5, p.rose_hi);
    let nw = text_w(b.ctx(), s, m, &note, Src::Str(words));
    let kx = board_x(m, plot.x(r.hz));
    let tx = (kx + nw * 0.5).min(PX1 - 6.0).max(PX0 + 6.0 + nw);
    let y = SY0 + 18.0;
    // On the glass's own colour, so a loud spectrum under it never crosses the words.
    let plate = m.r(tx - nw - 4.0, y - 12.0, nw + 8.0, 16.0);
    b.rrect(plate, 3.0 * k, Fill::Solid(with_alpha(p.glass, 0.72)));
    note.put(
        b,
        s,
        m,
        (tx, y),
        nw + 4.0,
        Align2::RIGHT_CENTER,
        Src::Str(words),
    );
    let tip = y_db(m, pic.level[r.i]);
    let from = m.p(kx, y + 6.0);
    if tip - 6.0 * k > from.y {
        b.dashed(
            &[from, pos2(from.x, tip - 6.0 * k)],
            k,
            p.rose_hi,
            2.0 * k,
            2.0 * k,
        );
    }
}

/// The focus's limits: a line through the spectrum and the focus lane, a tab naming each.
#[allow(clippy::too_many_arguments)]
fn gates(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LenisInk,
    plot: &Plot,
    set: &LenisSettings,
    hot: Option<Grip>,
    said: &Said<'_>,
) {
    let k = m.k;
    let ctx = b.ctx().clone();
    for (hi, words) in [(false, said.from), (true, said.to)] {
        let lit = hot == Some(if hi { Grip::Hi } else { Grip::Lo });
        let x = plot.x(if hi { set.high_hz } else { set.low_hz });
        b.vline(
            x,
            m.p(0.0, RY + 22.0).y,
            m.p(0.0, FY1 + 6.0).y,
            if lit { 1.8 } else { 1.2 } * k,
            with_alpha(p.amber, if lit { 1.0 } else { 0.9 }),
        );
        let w = tab_w(&ctx, s, m, p, words);
        let (tx, ty, tw, th) = tab_rect(m, plot, set, hi, w);
        let r = m.r(tx, ty, tw, th);
        b.rrect(r, 4.0 * k, Fill::Solid(mix(p.amber, p.glass, 0.85)));
        b.rrect_stroke(r, 4.0 * k, if lit { 1.6 } else { 1.0 } * k, p.amber);
        tab_words(p).put(
            b,
            s,
            m,
            (tx + 7.0, ty + 15.0),
            tw - 10.0,
            Align2::LEFT_CENTER,
            Src::Str(words),
        );
    }
}

/// The focus lane: its three guides named on the left, the curve and its tint, parted under
/// each band's handle; the six handles, the picked one ringed.
#[allow(clippy::too_many_arguments)]
fn focus(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LenisInk,
    plot: &Plot,
    set: &LenisSettings,
    sel: usize,
    hot: Option<Grip>,
) {
    let k = m.k;
    let (left, right) = (m.p(PX0, 0.0).x, m.p(PX1, 0.0).x);
    for (w, key, dashed) in [
        (2.0f32, "lenis.d.twice", true),
        (1.0, "lenis.d.as_set", false),
        (0.0, "lenis.d.alone", true),
    ] {
        let y = plot.y_focus(w);
        if dashed {
            b.dashed(
                &[pos2(left, y), pos2(right, y)],
                k,
                p.grid,
                2.0 * k,
                4.0 * k,
            );
        } else {
            b.hline(left, right, y, k, p.grid);
        }
        let by = (y - m.p(0.0, 0.0).y) / k;
        sans(11.0, p.g_dim).put(
            b,
            s,
            m,
            (PX0 - 8.0, by + 4.0),
            PX0 - GLASS.0 - 14.0,
            Align2::RIGHT_CENTER,
            Src::Key(key),
        );
    }
    const N: usize = 180;
    let mut pts = [Pos2::ZERO; N];
    for (i, q) in pts.iter_mut().enumerate() {
        let x = left + (right - left) * i as f32 / (N - 1) as f32;
        *q = pos2(x, plot.y_focus(detect::focus_weight(set, plot.hz(x))));
    }
    b.area(&pts, plot.y_focus(0.0), with_alpha(p.amber, 0.12));
    let mut nodes = [Pos2::ZERO; FOCUS_BANDS];
    for (n, at) in nodes.iter_mut().enumerate() {
        *at = plot.node(set, n);
    }
    // The curve in runs between the handles' gaps: the handle carries it there.
    let gap = NODE_GAP * k;
    let mut start = None;
    for (i, q) in pts.iter().enumerate() {
        let hidden = nodes.iter().any(|n| (q.x - n.x).abs() <= gap);
        match (hidden, start) {
            (false, None) => start = Some(i),
            (true, Some(a)) => {
                if i - a > 1 {
                    b.polyline(&pts[a..i], 2.0 * k, p.amber);
                }
                start = None;
            }
            _ => {}
        }
    }
    if let Some(a) = start {
        if N - a > 1 {
            b.polyline(&pts[a..], 2.0 * k, p.amber);
        }
    }
    let number = mix(p.amber, WHITE, 0.55);
    const NUMBERS: [&str; FOCUS_BANDS] = ["1", "2", "3", "4", "5", "6"];
    for (n, at) in nodes.iter().enumerate() {
        let on = set.bands[n].on;
        let lit = hot == Some(Grip::Band(n));
        let r = NODE_R * k;
        if n == sel {
            b.circle_stroke(*at, r + 4.0 * k, 1.4 * k, p.amber);
        }
        let ground = if on {
            mix(p.amber, p.glass, 0.8)
        } else {
            p.glass
        };
        let ground = if lit {
            mix(ground, p.amber, 0.3)
        } else {
            ground
        };
        b.circle(*at, r, Fill::Solid(ground));
        b.circle_stroke(*at, r, if lit { 2.0 } else { 1.4 } * k, p.amber);
        mono_bold(11.0, number).put_in(
            b,
            s,
            m.tk,
            Rect::from_center_size(*at, vec2(2.0 * r, 2.0 * r)),
            egui::Align::Center,
            Src::Str(NUMBERS[n]),
        );
    }
}

/// The frequencies under the screen.
fn axis(b: &mut Brush, s: &Style, m: &Map, p: &LenisInk) {
    const MARKS: [(f32, &str); 10] = [
        (20.0, "20 Hz"),
        (50.0, "50"),
        (100.0, "100"),
        (200.0, "200"),
        (500.0, "500"),
        (1000.0, "1 kHz"),
        (2000.0, "2k"),
        (5000.0, "5k"),
        (10_000.0, "10k"),
        (20_000.0, "20 kHz"),
    ];
    let words = mono(11.0, p.g_dim);
    for (i, (hz, text)) in MARKS.iter().enumerate() {
        let x = fx(*hz);
        let (at, align) = if i == 0 {
            (x, Align2::LEFT_CENTER)
        } else if i == MARKS.len() - 1 {
            (x, Align2::RIGHT_CENTER)
        } else {
            (x, Align2::CENTER_CENTER)
        };
        words.put(b, s, m, (at, AY), 60.0, align, Src::Str(text));
    }
}
