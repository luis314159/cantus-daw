//! Translatio's phosphor screen (round 51, second batch; the board
//! `docs/round51/faces2/translatio-A.png`, «Receiver»): **what a shift does**, on a linear
//! hertz axis, where «the same number of hertz» is the same distance:
//!
//! - the input's partials as a ghost ruler — measured from what the unit hears (Anulus's
//!   scope: a Hann-windowed FFT of the analyser's input pairs, its peaks placed between bins
//!   by a parabola), remade only when new pairs arrive, so it stops with the sound (ADR 0192);
//! - each one moved by the shift the unit runs at now (the telemetry's, the set one at rest):
//!   up in green (the left channel in *Both*), down in coral (the right), an arrow from where
//!   it was, the shift's chip on the first one;
//! - the feedback's next turn, fainter: each partial moved twice, at the feedback's level;
//! - hollow marks where the harmonics of the new fundamental would fall — only the first
//!   partial lands on one, so the misfit is seen;
//! - the Hilbert pair's sideband rejection, the unit's own (its telemetry, or the design for
//!   the sample rate before it has run).
//!
//! Everything shifted is computed from the measured partials and the parameters
//! ([`moves`], [`marks`]); nothing here runs on the audio thread.

use super::super::anulus::scope::Scope;
use super::super::board::{Map, Words};
use super::super::frame;
use crate::kit::color::with_alpha;
use crate::kit::skin::boards::TranslatioInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use cantus_dsp::translatio::Side;
use egui::{pos2, Align2, Pos2, Rect};
use std::fmt::Write as _;

/// The most input partials moved (the scope's).
pub const MAX_PARTS: usize = super::super::anulus::scope::MAX_PARTS;
/// The most partials a turn makes: one per chain for each input partial.
pub const MAX_MOVES: usize = 2 * MAX_PARTS;
/// The most hollow marks drawn.
pub const MAX_MARKS: usize = 40;

/// The screen's glass on the board, inside its bezel.
pub const GLASS: (f32, f32, f32, f32) = (51.0, 53.0, 998.0, 238.0);
/// The plot: its left, top, width and height; its base line is `top + h`.
const PLOT: (f32, f32, f32, f32) = (96.0, 96.0, 920.0, 160.0);
/// The grid starts under the caption's row.
const GRID_TOP: f32 = 16.0;
/// The tallest partial's share of the plot's height.
const TALL: f32 = 0.72;

/// A partial moved: where it was, where it lands, its level, its chain (up or down).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Move {
    pub from: f32,
    pub to: f32,
    pub amp: f32,
    pub up: bool,
}

/// The chains `side` runs: (up, down).
pub fn chains(side: Side) -> (bool, bool) {
    match side {
        Side::Up => (true, false),
        Side::Down => (false, true),
        Side::Both => (true, true),
    }
}

/// Every partial of `parts` after `turn` passes of `shift` on each chain `side` runs: up to
/// `|f + turn·shift|`, down to `|f − turn·shift|` (a partial carried below 0 Hz comes back
/// mirrored), at its level times `level`. Their count.
pub fn moves(
    parts: &[(f32, f32)],
    shift: f32,
    side: Side,
    turn: f32,
    level: f32,
    out: &mut [Move; MAX_MOVES],
) -> usize {
    let (up, down) = chains(side);
    let mut n = 0;
    for &(f, a) in parts.iter().take(MAX_PARTS) {
        for (on, sign) in [(up, 1.0f32), (down, -1.0)] {
            if on {
                out[n] = Move {
                    from: f,
                    to: (f + sign * turn * shift).abs(),
                    amp: a * level,
                    up: sign > 0.0,
                };
                n += 1;
            }
        }
    }
    n
}

/// The new fundamental: the lowest partial moved on the first chain `side` runs.
pub fn fundamental(parts: &[(f32, f32)], shift: f32, side: Side) -> Option<f32> {
    let &(f, _) = parts.first()?;
    let up = chains(side).0;
    Some((f + if up { shift } else { -shift }).abs())
}

/// Where the harmonics of `f0` fall on an axis to `end`: `k·f0` for k = 1, 2, … Their
/// count (none when they would crowd the axis: `f0` under a fortieth of it).
pub fn marks(f0: f32, end: f32, out: &mut [f32; MAX_MARKS]) -> usize {
    if f0 < end / MAX_MARKS as f32 || f0 <= 0.0 {
        return 0;
    }
    let mut n = 0;
    while n < MAX_MARKS && f0 * (n + 1) as f32 <= end {
        out[n] = f0 * (n + 1) as f32;
        n += 1;
    }
    n
}

/// The axis's end, Hz: the smallest of 500 Hz … 20 kHz that holds the first eight partials
/// moved twice either way, the LFO's swing included (the board: 220 Hz's seven, 173 Hz, on
/// 2 kHz); with no partials, the shift and its swing two and a half times over.
pub fn axis_end(parts: &[(f32, f32)], shift: f32, swing: f32, sr: f32) -> f32 {
    let reach = 2.0 * shift.abs() + swing.max(0.0);
    let want = if parts.is_empty() {
        1.25 * reach
    } else {
        parts
            .iter()
            .take(8)
            .fold(0.0f32, |a, &(f, _)| a.max(f + reach))
    };
    let nyq = 0.5 * sr.max(8_000.0);
    [500.0, 1_000.0, 2_000.0, 5_000.0, 10_000.0, 20_000.0]
        .into_iter()
        .find(|&e| e >= want && e <= nyq)
        .unwrap_or(nyq.min(20_000.0))
}

/// An axis mark's words: `0`, `250`, `0.5 k`, `1.5 k`, `2 kHz` (the end carries the unit;
/// on an axis of 2 kHz or more every mark is in kilohertz, as the board prints them).
pub fn mark(hz: f32, end: f32, last: bool, buf: &mut String) {
    buf.clear();
    if hz <= 0.0 {
        buf.push('0');
        return;
    }
    let kilo = end >= 2_000.0 || hz >= 1_000.0;
    let v = if kilo { hz / 1_000.0 } else { hz };
    let _ = if (v - v.round()).abs() < 0.005 {
        write!(buf, "{v:.0}")
    } else if (v * 10.0 - (v * 10.0).round()).abs() < 0.05 {
        write!(buf, "{v:.1}")
    } else {
        write!(buf, "{v:.2}")
    };
    // A no-break space: the board prints its axis in one size (a readout's unit is smaller).
    buf.push_str(match (kilo, last) {
        (true, true) => "\u{a0}kHz",
        (true, false) => "\u{a0}k",
        (false, true) => "\u{a0}Hz",
        (false, false) => "",
    });
}

/// A shift in hertz, signed with a true minus: `+173`, `\u{2212}40`, `+2.5`.
pub fn signed_hz(v: f32, buf: &mut String) {
    let sign = if v < -0.05 { "\u{2212}" } else { "+" };
    let a = v.abs();
    let _ = if a < 10.0 && (a - a.round()).abs() >= 0.05 {
        write!(buf, "{sign}{a:.1}")
    } else {
        write!(buf, "{sign}{a:.0}")
    };
}

/// A frequency in hertz for a sentence: `173`, `2.5`.
fn plain_hz(v: f32, buf: &mut String) {
    let a = v.abs();
    let _ = if a < 10.0 && (a - a.round()).abs() >= 0.05 {
        write!(buf, "{a:.1}")
    } else {
        write!(buf, "{a:.0}")
    };
}

/// How strong Night's bloom is in `p`'s room: nothing until the room is most of the way to
/// Night (Slate Lapis sits part of the way there in its colours, not in its light).
pub fn bloom(p: &TranslatioInk) -> f32 {
    ((p.glow - 0.6) / 0.4).clamp(0.0, 1.0)
}

/// What the painter reads besides the measurement.
pub struct View<'a> {
    /// The shift the unit runs at now (the telemetry's; the set one at rest), Hz.
    pub shift: f32,
    pub swing: f32,
    pub side: Side,
    pub feedback: f32,
    /// The mix: at 0 the sound passes untouched, and the caption says so.
    pub mix: f32,
    /// The Hilbert pair's worst sideband rejection, dB.
    pub rejection: f32,
    pub sr: f32,
    pub buf: &'a mut String,
}

/// Words in the screen's semi-bold capitals.
fn caps(size: f32, color: egui::Color32, track: f32) -> Words {
    Words::new(size, color).weight(Weight::SemiBold).caps(size * track)
}

/// A stem from the base line, lit in Night by the light recipe's glow rings.
#[allow(clippy::too_many_arguments)]
fn stem(b: &mut Brush, a: Pos2, z: Pos2, w: f32, color: egui::Color32, glow: f32, k: f32) {
    if glow > 0.0 {
        b.glow_polyline(&[a, z], w, color, with_alpha(color, 0.30 * glow), 4.5 * k);
    } else {
        b.segment(a, z, w, color, false);
    }
}

/// A hollow triangle under the base line, its tip up at `(x, y)` (screen).
fn hollow(b: &mut Brush, x: f32, y: f32, k: f32, color: egui::Color32) {
    let (a, l, r) = (
        pos2(x, y),
        pos2(x - 4.0 * k, y + 8.0 * k),
        pos2(x + 4.0 * k, y + 8.0 * k),
    );
    for (u, w) in [(a, l), (l, r), (r, a)] {
        b.segment(u, w, 1.1 * k, color, true);
    }
}

/// The screen: its bezel and glass, the legend, the rejection, the plot and the caption
/// (every number from `sc` and `v`). Where the plot's base line is, on the board.
pub fn paint(b: &mut Brush, s: &Style, m: &Map, p: &TranslatioInk, sc: &Scope, v: View<'_>) {
    let k = m.k;
    let mut ink = *p;
    ink.glow = bloom(p);
    let p = &ink;
    b.rrect(m.r(46.0, 48.0, 1008.0, 248.0), m.s(6.0), Fill::Solid(p.bezel));
    let (gx, gy, gw, gh) = GLASS;
    let glass = m.r(gx, gy, gw, gh);
    b.rrect(glass, m.s(3.0), Fill::Solid(p.phos_bg));
    if p.glow > 0.0 {
        // The phosphor's faint light on the glass (Night).
        b.radial(
            glass.shrink(m.s(1.0)),
            m.p(gx + gw * 0.45, gy + gh * 0.7),
            egui::vec2(gw * 0.7, gh * 0.7) * k,
            &[
                (0.0, with_alpha(p.green, 0.07 * p.glow)),
                (1.0, with_alpha(p.green, 0.0)),
            ],
            12,
        );
    }
    b.hline(
        m.p(54.0, 0.0).x,
        m.p(1046.0, 0.0).x,
        m.p(0.0, 54.0).y,
        0.8 * k,
        with_alpha(p.white, 0.06),
    );
    let mut v = v;
    let parts = sc.partials();
    let f0 = fundamental(parts, v.shift, v.side);
    let end = axis_end(parts, v.shift, v.swing, v.sr);
    let mut mk = [0.0f32; MAX_MARKS];
    let nm = f0.map_or(0, |f0| marks(f0, end, &mut mk));
    legend(b, s, m, p, &mut v, f0.filter(|_| nm > 0));
    // The pair's rejection, top right.
    caps(11.0, p.axis, 0.1).put(
        b,
        s,
        m,
        (992.0, 75.0),
        300.0,
        Align2::RIGHT_CENTER,
        Src::Key("translatio.rejection"),
    );
    v.buf.clear();
    let _ = write!(v.buf, "{:.0}\u{a0}dB", v.rejection);
    Words::new(11.0, p.p_ink).mono().put(
        b,
        s,
        m,
        (1034.0, 75.0),
        60.0,
        Align2::RIGHT_CENTER,
        Src::Str(v.buf),
    );
    plot(b, s, m, p, parts, end, &mk[..nm], &mut v);
    // The caption, over the grid's free row.
    v.buf.clear();
    let line = if v.mix <= 0.0 {
        frame::tr("translatio.idle")
    } else if v.shift.abs() < 0.05 {
        frame::tr("face.translatio.caption_zero")
    } else {
        let t = frame::tr("face.translatio.caption");
        let (a, c) = t.split_once("{}").unwrap_or((t, ""));
        v.buf.push_str(a);
        plain_hz(v.shift, v.buf);
        v.buf.push_str(c);
        ""
    };
    let src = if line.is_empty() {
        Src::Str(v.buf)
    } else {
        Src::Str(line)
    };
    Words::new(11.0, p.p_ink).put(
        b,
        s,
        m,
        (1034.0, 103.0),
        640.0,
        Align2::RIGHT_CENTER,
        src,
    );
}

/// The legend over the plot: a swatch for each thing drawn, its words after it.
fn legend(b: &mut Brush, s: &Style, m: &Map, p: &TranslatioInk, v: &mut View<'_>, f0: Option<f32>) {
    let k = m.k;
    let y = 75.0;
    let mut x = 66.0;
    let words = Words::new(11.0, p.p_ink);
    let mut item = |b: &mut Brush, kind: u8, col: egui::Color32, text: Src<'_>| {
        let (a, z) = (m.p(x, y - 4.0), m.p(x + 14.0, y - 4.0));
        match kind {
            0 => b.dashed(&[a, z], 1.4 * k, col, 3.0 * k, 2.0 * k),
            1 => b.segment(a, z, 2.4 * k, col, false),
            2 => b.segment(a, z, 2.4 * k, with_alpha(col, 0.55), false),
            _ => hollow(b, m.p(x + 7.0, 0.0).x, m.p(0.0, y - 9.0).y, k, col),
        }
        let at = words.put(b, s, m, (x + 19.0, y), 330.0, Align2::LEFT_CENTER, text);
        x = if at.is_finite() && at.width() > 0.0 {
            (at.right() - m.p(0.0, 0.0).x) / k + 20.0
        } else {
            x + 80.0
        };
    };
    item(b, 0, p.ghost, Src::Key("face.translatio.leg_in"));
    match v.side {
        Side::Up => item(b, 1, p.green, Src::Key("face.translatio.leg_up")),
        Side::Down => item(b, 1, p.coral, Src::Key("face.translatio.leg_down")),
        Side::Both => {
            item(b, 1, p.green, Src::Key("face.translatio.leg_left"));
            item(b, 1, p.coral, Src::Key("face.translatio.leg_right"));
        }
    }
    let first = if chains(v.side).0 { p.green } else { p.coral };
    if v.feedback > 0.0 {
        item(b, 2, first, Src::Key("face.translatio.leg_turn"));
    }
    if let Some(f0) = f0 {
        v.buf.clear();
        let t = frame::tr("face.translatio.leg_marks");
        let (a, c) = t.split_once("{}").unwrap_or((t, ""));
        v.buf.push_str(a);
        plain_hz(f0, v.buf);
        v.buf.push_str(c);
        item(b, 3, first, Src::Str(v.buf));
    }
}

/// The plot: the grid, the input as a ghost ruler, the feedback's next turn, the hollow
/// marks, the partials moved, the arrows and the shift's chip, the axis.
#[allow(clippy::too_many_arguments)]
fn plot(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TranslatioInk,
    parts: &[(f32, f32)],
    end: f32,
    mk: &[f32],
    v: &mut View<'_>,
) {
    let k = m.k;
    let (px, py, pw, ph) = PLOT;
    let yb = py + ph;
    let hm = ph * TALL;
    let xf = |f: f32| px + pw * (f / end).clamp(0.0, 1.0);
    let sx = |f: f32| m.p(xf(f), 0.0).x;
    let sy = |yy: f32| m.p(0.0, yy).y;
    for i in 0..=8 {
        let col = if i % 2 == 1 { p.grat } else { p.grat_hi };
        b.vline(sx(end * i as f32 / 8.0), sy(py + GRID_TOP), sy(yb), k, col);
    }
    for j in 1..4 {
        b.hline(sx(0.0), sx(end), sy(yb - hm * j as f32 / 3.0), k, p.grat);
    }
    let loud = parts.iter().fold(0.0f32, |a, x| a.max(x.1)).max(1e-9);
    let top = |a: f32| yb - hm * (a / loud).min(1.0);
    // The input, as heard: a ghost ruler — dashed stems, a mark under the base line.
    for &(f, a) in parts.iter().filter(|q| q.0 <= end) {
        let x = sx(f);
        b.dashed(
            &[pos2(x, sy(yb)), pos2(x, sy(top(a)))],
            1.3 * k,
            p.ghost,
            3.0 * k,
            2.0 * k,
        );
        b.dot(pos2(x, sy(top(a))), 2.2 * k, p.ghost);
        b.vline(x, sy(yb + 2.0), sy(yb + 9.0), 1.4 * k, p.ghost);
    }
    let (first_up, _) = chains(v.side);
    let first = if first_up { p.green } else { p.coral };
    let col = |up: bool| if up { p.green } else { p.coral };
    // The feedback's next turn: each partial moved twice, at the feedback's level.
    let mut mv = [Move::default(); MAX_MOVES];
    if v.feedback > 0.0 {
        let n = moves(parts, v.shift, v.side, 2.0, v.feedback, &mut mv);
        for q in mv[..n].iter().filter(|q| q.to > 0.0 && q.to <= end) {
            b.segment(
                pos2(sx(q.to), sy(yb)),
                pos2(sx(q.to), sy(top(q.amp))),
                1.6 * k,
                with_alpha(col(q.up), 0.55),
                false,
            );
        }
    }
    // Where the new fundamental's harmonics would be.
    for &f in mk {
        hollow(b, sx(f), sy(yb + 3.0), k, first);
    }
    // The partials moved, each to where the shift puts it.
    let n = moves(parts, v.shift, v.side, 1.0, 1.0, &mut mv);
    for q in mv[..n].iter().filter(|q| q.to <= end) {
        let (a, z) = (pos2(sx(q.to), sy(yb)), pos2(sx(q.to), sy(top(q.amp))));
        stem(b, a, z, 2.2 * k, col(q.up), p.glow, k);
        if p.glow > 0.0 {
            crate::kit::light::glow(b, z, 7.0 * k, col(q.up), 0.6 * p.glow);
        }
        b.dot(z, 3.0 * k, col(q.up));
    }
    // An arrow from each partial to where it went, on the first chain; the chip on the
    // lowest one's.
    let mut chip: Option<(f32, f32)> = None;
    for q in mv[..n].iter().filter(|q| q.up == first_up && q.from <= end) {
        let ay = top(q.amp) - 12.0;
        let (xa, xz) = (xf(q.from), xf(q.to));
        let dir = if xz >= xa { 1.0 } else { -1.0 };
        let (x0, x1) = (xa + 3.0 * dir, xz - 4.0 * dir);
        if (x1 - x0) * dir < 10.0 || q.to > end {
            continue;
        }
        let ink = with_alpha(p.p_ink, 0.8);
        b.segment(m.p(x0, ay), m.p(x1, ay), k, ink, false);
        b.polygon(
            &[
                m.p(x1 + 3.0 * dir, ay),
                m.p(x1 - 3.0 * dir, ay - 3.0),
                m.p(x1 - 3.0 * dir, ay + 3.0),
            ],
            ink,
        );
        if chip.is_none() {
            chip = Some(((x0 + x1) * 0.5, ay));
        }
    }
    b.hline(sx(0.0), sx(end), sy(yb), 1.2 * k, p.grat_hi);
    let axis = Words::new(11.0, p.axis).mono();
    for i in 0..=4 {
        let f = end * i as f32 / 4.0;
        mark(f, end, i == 4, v.buf);
        let (bx, align) = match i {
            0 => (px, Align2::LEFT_CENTER),
            4 => (px + pw, Align2::RIGHT_CENTER),
            _ => (xf(f), Align2::CENTER_CENTER),
        };
        axis.put(b, s, m, (bx, yb + 22.0), 90.0, align, Src::Str(v.buf));
    }
    // The shift's chip, on clear glass over the first arrow (drawn after the data).
    if let Some((cx, ay)) = chip {
        v.buf.clear();
        signed_hz(if first_up { v.shift } else { -v.shift }, v.buf);
        let cw = (v.buf.chars().count() as f32 * 7.0 + 14.0).max(44.0);
        let cx = cx.clamp(px + cw * 0.5, px + pw - cw * 0.5);
        b.rrect(
            m.r(cx - cw * 0.5, ay - 20.0, cw, 15.0),
            2.0 * k,
            Fill::Solid(p.phos_bg),
        );
        Words::new(11.0, p.p_ink).mono().put(
            b,
            s,
            m,
            (cx, ay - 8.5),
            cw,
            Align2::CENTER_CENTER,
            Src::Str(v.buf),
        );
    }
    if parts.is_empty() {
        let at = (px + pw * 0.5, py + 70.0);
        b.rrect(
            m.r(at.0 - 170.0, at.1 - 16.0, 340.0, 24.0),
            3.0 * k,
            Fill::Solid(p.phos_bg),
        );
        Words::new(11.0, p.axis).put(
            b,
            s,
            m,
            at,
            360.0,
            Align2::CENTER_CENTER,
            Src::Key("face.translatio.listen"),
        );
    }
}

/// The glass's rect on screen.
pub fn glass(m: &Map) -> Rect {
    let (x, y, w, h) = GLASS;
    m.r(x, y, w, h)
}
