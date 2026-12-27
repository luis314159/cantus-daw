//! Anulus's lab scope (round 51, second batch; the board `docs/round51/faces2/anulus-A.png`):
//! **what a tone becomes**. Two pictures of what a ring modulator does, drawn from what the
//! unit hears and from its parameters, never from a made-up tone:
//!
//! - **The mirror**, on a linear axis where it is exact: the input's partials as the
//!   analyser hears them (measured: a Hann-windowed FFT of the editor's input pairs, its
//!   peaks found and placed between bins), the carrier at its frequency `c` with the LFO's
//!   swing as a range bar on the base line (and where the LFO has it now, from the
//!   telemetry), and every partial `f` mirrored to `c − f` and `c + f` (computed: the
//!   product's partials, at the carrier's harmonics for a triangle or a square).
//! - **The product**, three rows on one time axis — IN (measured, the analyser's input,
//!   triggered on a rising zero), × CARRIER (computed from the wave and the frequency the
//!   unit runs at now), = OUT (their product: the wet path before the mix).
//!
//! Nothing here runs on the audio thread. The measurement is remade only when new pairs
//! arrive, so when the sound stops the picture stops with it (ADR 0106).

use super::super::board::{Map, Words};
use crate::kit::color::with_alpha;
use crate::kit::skin::boards::AnulusInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use cantus_dsp::anulus::Wave;
use egui::{pos2, Align2, Pos2};
use std::collections::VecDeque;
use std::fmt::Write as _;

/// The most partials the mirror draws of the input.
pub const MAX_PARTS: usize = 12;
/// Points across the product's rows.
pub const POINTS: usize = 273;
/// The rows' span, seconds (the board's 12 ms, a 10 ms bar under them).
pub const SPAN: f32 = 0.012;
/// The FFT's size at most: 8 192 samples, 5.9 Hz a bin at 48 kHz.
const FFT_N: usize = 8_192;
/// The fewest samples measured.
const FFT_MIN: usize = 1_024;
/// Peaks below the strongest by more than this are not drawn (the Hann window's first
/// side lobe is −31.5 dB, so nothing of the window is taken for a partial).
const BELOW_DB: f32 = -30.0;
/// Quieter than this, the input is silence.
const FLOOR_DB: f32 = -70.0;

/// What the scope measured of the input.
#[derive(Clone, Debug)]
pub struct Scope {
    win: Vec<f32>,
    re: Vec<f32>,
    im: Vec<f32>,
    /// The input's partials, measured: (Hz, amplitude), by frequency.
    pub parts: [(f32, f32); MAX_PARTS],
    pub n: usize,
    /// The input over the rows' span, from a rising zero.
    pub trace: [f32; POINTS],
    /// Whether `trace` holds sound.
    pub traced: bool,
    /// The pairs last measured (their count, the newest pair and one in the middle).
    seen: (usize, u32, u32, u32),
    sr: f32,
    /// Times the measurement was made (tests: it stops with the sound).
    pub made: u64,
}

impl Default for Scope {
    fn default() -> Self {
        Scope {
            win: Vec::new(),
            re: Vec::new(),
            im: Vec::new(),
            parts: [(0.0, 0.0); MAX_PARTS],
            n: 0,
            trace: [0.0; POINTS],
            traced: false,
            seen: (usize::MAX, 0, 0, 0),
            sr: 0.0,
            made: 0,
        }
    }
}

impl Scope {
    /// The partials measured, by frequency.
    pub fn partials(&self) -> &[(f32, f32)] {
        &self.parts[..self.n]
    }

    /// Measure the input of `pairs` (input, output) at `sr`: its partials and its trace.
    /// Nothing is remade while the pairs are the same.
    pub fn measure(&mut self, pairs: &VecDeque<(f32, f32)>, sr: f32) {
        let len = pairs.len();
        let back = pairs.back().copied().unwrap_or((0.0, 0.0));
        let mid = pairs.get(len / 2).map_or(0.0, |p| p.0);
        let key = (len, back.0.to_bits(), back.1.to_bits(), mid.to_bits());
        if key == self.seen && sr == self.sr {
            return;
        }
        self.seen = key;
        self.sr = sr;
        self.made += 1;
        self.n = 0;
        self.traced = false;
        if len < FFT_MIN || sr <= 0.0 {
            return;
        }
        self.partials_of(pairs, sr);
        self.trace_of(pairs, sr);
    }

    fn partials_of(&mut self, pairs: &VecDeque<(f32, f32)>, sr: f32) {
        let len = pairs.len();
        let mut n = FFT_N;
        while n > len {
            n /= 2;
        }
        if self.win.len() != n {
            let tau = std::f32::consts::TAU;
            self.win = (0..n)
                .map(|i| 0.5 - 0.5 * cantus_dsp::math::cos(tau * i as f32 / n as f32))
                .collect();
            self.re = vec![0.0; n];
            self.im = vec![0.0; n];
        }
        let first = len - n;
        for i in 0..n {
            self.re[i] = pairs[first + i].0 * self.win[i];
            self.im[i] = 0.0;
        }
        cantus_dsp::spectrum::fft(&mut self.re, &mut self.im);
        // A full-scale sine on a bin reads 1: |X| · 2 / Σw, Σw = n/2 for Hann.
        let norm = 4.0 / n as f32;
        let mag = |re: &[f32], im: &[f32], k: usize| (re[k] * re[k] + im[k] * im[k]).sqrt() * norm;
        let bin_hz = sr / n as f32;
        let top = ((0.47 * sr / bin_hz) as usize).min(n / 2 - 3);
        let lo = ((15.0 / bin_hz).ceil() as usize).max(2);
        let mut most = 0.0f32;
        for k in lo..top {
            most = most.max(mag(&self.re, &self.im, k));
        }
        let floor = cantus_dsp::math::db_to_gain(FLOOR_DB);
        if most < floor {
            return;
        }
        let gate = (most * cantus_dsp::math::db_to_gain(BELOW_DB)).max(floor);
        // The strongest peaks, kept in a small list sorted by level (loudest first).
        let mut best = [(0.0f32, 0.0f32); MAX_PARTS];
        let mut count = 0usize;
        for k in lo..top {
            let m = mag(&self.re, &self.im, k);
            if m < gate {
                continue;
            }
            let around = [k - 2, k - 1, k + 1, k + 2].map(|j| mag(&self.re, &self.im, j));
            if !(m > around[1] && m >= around[2] && m > around[0] && m >= around[3]) {
                continue;
            }
            // Between bins: a parabola through the log levels of the peak and its two.
            let (a, b, c) = (
                cantus_dsp::math::ln(around[1].max(1e-12)),
                cantus_dsp::math::ln(m.max(1e-12)),
                cantus_dsp::math::ln(around[2].max(1e-12)),
            );
            let den = a - 2.0 * b + c;
            let d = if den.abs() > 1e-9 {
                (0.5 * (a - c) / den).clamp(-0.5, 0.5)
            } else {
                0.0
            };
            // The parabola's top is the level between bins too (no scalloping).
            let top = cantus_dsp::math::exp(b - 0.25 * (a - c) * d).max(m);
            let peak = ((k as f32 + d) * bin_hz, top);
            if count < MAX_PARTS {
                best[count] = peak;
                count += 1;
            } else if top > best[count - 1].1 {
                best[count - 1] = peak;
            } else {
                continue;
            }
            // Keep the list by level: the new one bubbles up.
            let mut i = count - 1;
            while i > 0 && best[i].1 > best[i - 1].1 {
                best.swap(i, i - 1);
                i -= 1;
            }
        }
        best[..count].sort_by(|x, y| x.0.total_cmp(&y.0));
        self.parts[..count].copy_from_slice(&best[..count]);
        self.n = count;
    }

    fn trace_of(&mut self, pairs: &VecDeque<(f32, f32)>, sr: f32) {
        let len = pairs.len();
        let span = (SPAN * sr).ceil() as usize + 2;
        if len < span + 2 {
            return;
        }
        // A rising zero, the newest one that leaves the whole span after it (a scope's
        // trigger), so the trace holds still on a steady tone.
        let last = len - span;
        let reach = last.min((sr / 20.0) as usize);
        let mut start = last;
        for i in (last - reach + 1..=last).rev() {
            if pairs[i - 1].0 < 0.0 && pairs[i].0 >= 0.0 {
                start = i;
                break;
            }
        }
        let step = SPAN * sr / (POINTS - 1) as f32;
        let mut loud = 0.0f32;
        for (j, v) in self.trace.iter_mut().enumerate() {
            let at = j as f32 * step;
            let i = at.floor() as usize;
            let f = at - i as f32;
            let a = pairs[start + i].0;
            let b = pairs[(start + i + 1).min(len - 1)].0;
            *v = a + (b - a) * f;
            loud = loud.max(v.abs());
        }
        self.traced = loud > cantus_dsp::math::db_to_gain(FLOOR_DB);
    }
}

/// The carrier's harmonics, `(n, level)`: a sine's one, a triangle's and a square's odd
/// ones (the triangle's signs alternate; a level here is its size).
pub fn harmonics(wave: Wave, n: u32) -> f32 {
    use std::f32::consts::PI;
    match wave {
        Wave::Sine => {
            if n == 1 {
                1.0
            } else {
                0.0
            }
        }
        Wave::Triangle if n % 2 == 1 => 8.0 / (PI * PI) / (n * n) as f32,
        Wave::Square if n % 2 == 1 => 4.0 / PI / n as f32,
        _ => 0.0,
    }
}

/// The axis's end, Hz: the smallest of 500 Hz … 20 kHz that holds the carrier's swing
/// with a quarter to spare (the board: 660 Hz ±5 st on 2 kHz).
pub fn axis_end(c: f32, swing_st: f32, sr: f32) -> f32 {
    let hi = c * cantus_dsp::math::exp2(swing_st.max(0.0) / 12.0) * 1.25;
    let nyq = 0.5 * sr.max(8_000.0);
    [500.0, 1_000.0, 2_000.0, 5_000.0, 10_000.0, 20_000.0]
        .into_iter()
        .find(|&e| e >= hi && e <= nyq)
        .unwrap_or(nyq.min(20_000.0))
}

/// An axis mark's words: `0`, `500`, `1 k`, `1.5 k`, `2 kHz` (the end carries the unit).
pub fn mark(hz: f32, end: bool, buf: &mut String) {
    buf.clear();
    let (v, k) = if hz >= 1_000.0 {
        (hz / 1_000.0, true)
    } else {
        (hz, false)
    };
    if (v - v.round()).abs() < 0.01 {
        let _ = write!(buf, "{:.0}", v);
    } else if (v * 10.0 - (v * 10.0).round()).abs() < 0.01 {
        let _ = write!(buf, "{v:.1}");
    } else {
        let _ = write!(buf, "{v:.2}");
    }
    match (k, end) {
        (true, true) => buf.push_str(" kHz"),
        (true, false) => buf.push_str(" k"),
        (false, true) => buf.push_str(" Hz"),
        (false, false) => {}
    }
}

// ---- the painter ----------------------------------------------------------------------

/// The scope's window on the board (inside its bezel).
pub const GLASS: (f32, f32, f32, f32) = (569.0, 113.0, 392.0, 468.0);
/// The mirror's plot: its left, top, width and height; its base line is `top + h`.
const PLOT: (f32, f32, f32, f32) = (595.0, 148.0, 352.0, 210.0);
/// The product's rows: left, top, width, a row's height and the gap between rows; the
/// label slot at their left.
const ROWS: (f32, f32, f32, f32, f32) = (583.0, 420.0, 362.0, 36.0, 10.0);
const SLOT: f32 = 90.0;

/// Words in the scope's condensed capitals.
pub(super) fn cond(size: f32, color: egui::Color32, track: f32) -> Words {
    let mut w = Words::new(size, color).caps(size * track);
    w.face = Some((Weight::SemiBold, true));
    w
}

/// How strong Night's bloom is in `p`'s room: nothing until the room is most of the way
/// to Night.
pub fn bloom(p: &AnulusInk) -> f32 {
    ((p.glow - 0.6) / 0.4).clamp(0.0, 1.0)
}

/// What the painter reads besides the measurement.
pub struct View<'a> {
    /// The carrier's frequency as set, Hz, and its swing, semitones.
    pub c: f32,
    pub swing: f32,
    pub wave: Wave,
    /// The carrier's frequency now (the telemetry's), when the unit has run.
    pub now: Option<f32>,
    pub sr: f32,
    pub buf: &'a mut String,
    /// A second line's words (a note's name).
    pub note: &'a mut String,
}

/// A stem from the base line, lit in Night by the light recipe's glow rings.
fn stem(b: &mut Brush, a: Pos2, z: Pos2, w: f32, color: egui::Color32, glow: f32, k: f32) {
    if glow > 0.0 {
        b.glow_polyline(&[a, z], w, color, with_alpha(color, 0.32 * glow), 4.0 * k);
    } else {
        b.segment(a, z, w, color, false);
    }
}

/// The scope: its bezel and glass, the legend, the mirror, the chip, the caption and the
/// product's rows (every number from `sc` and `v`).
pub fn paint(b: &mut Brush, s: &Style, m: &Map, p: &AnulusInk, sc: &Scope, v: View<'_>) {
    let k = m.k;
    // The phosphor's bloom is Night's alone: Slate Lapis sits part of the way toward
    // Night in the palette's colours, not in its light.
    let mut ink = *p;
    ink.glow = bloom(p);
    let p = &ink;
    b.rrect(
        m.r(564.0, 108.0, 402.0, 478.0),
        m.s(5.0),
        Fill::Solid(p.bezel),
    );
    let (gx, gy, gw, gh) = GLASS;
    let glass = m.r(gx, gy, gw, gh);
    b.rrect(glass, m.s(3.0), Fill::Solid(p.scope));
    if p.glow > 0.0 {
        b.rrect(
            glass,
            m.s(3.0),
            Fill::Solid(with_alpha(p.gold_d, 0.05 * p.glow)),
        );
    }
    b.hline(
        m.p(572.0, 0.0).x,
        m.p(958.0, 0.0).x,
        m.p(0.0, 114.0).y,
        0.8 * k,
        with_alpha(p.white, 0.08),
    );
    let mut v = v;
    legend(b, s, m, p, sc, &mut v);
    let yb = mirror(b, s, m, p, sc, &mut v);
    let (px, _, pw, _) = PLOT;
    Words::new(11.0, p.s_ink).put(
        b,
        s,
        m,
        (px + pw * 0.5, yb + 35.0),
        380.0,
        Align2::CENTER_CENTER,
        Src::Key("face.anulus.caption"),
    );
    b.hline(
        m.p(580.0, 0.0).x,
        m.p(950.0, 0.0).x,
        m.p(0.0, yb + 50.0).y,
        k,
        p.grat_hi,
    );
    rows(b, s, m, p, sc, &mut v);
}

/// The legend over the mirror: a swatch for each thing drawn, its words after it.
fn legend(b: &mut Brush, s: &Style, m: &Map, p: &AnulusInk, sc: &Scope, v: &mut View<'_>) {
    let k = m.k;
    let y = 134.0;
    let mut x = 583.0;
    let words = Words::new(11.0, p.s_ink);
    let item = |b: &mut Brush, x: &mut f32, kind: u8, col: egui::Color32, text: Src<'_>| {
        let (a, z) = (m.p(*x, y - 4.0), m.p(*x + 14.0, y - 4.0));
        match kind {
            0 => b.dashed(&[a, z], 1.4 * k, col, 3.0 * k, 2.0 * k),
            1 => b.segment(a, z, 2.4 * k, col, false),
            _ => {
                let r = m.r(*x, y - 9.0, 14.0, 10.0);
                b.rrect(r, k, Fill::Solid(with_alpha(col, 0.35)));
                b.rrect_stroke(r, k, 0.8 * k, col);
            }
        }
        let at = words.put(b, s, m, (*x + 19.0, y), 200.0, Align2::LEFT_CENTER, text);
        let right = if at.is_finite() && at.width() > 0.0 {
            (at.right() - m.p(0.0, 0.0).x) / k
        } else {
            *x + 60.0
        };
        *x = right + 18.0;
    };
    v.buf.clear();
    let t = super::super::frame::tr("face.anulus.leg_in");
    if let Some(&(f, _)) = sc.partials().first() {
        v.note.clear();
        super::note_of(f, v.note);
        let name = v.note.split(' ').next().unwrap_or("");
        let (a, c) = t.split_once("{}").unwrap_or((t, ""));
        let _ = write!(v.buf, "{a}{name}{c}");
    } else {
        v.buf
            .push_str(super::super::frame::tr("face.anulus.leg_in_none"));
    }
    item(b, &mut x, 0, p.ghost, Src::Str(v.buf));
    item(b, &mut x, 1, p.orch, Src::Key("face.anulus.leg_carrier"));
    item(b, &mut x, 1, p.gold_d, Src::Key("face.anulus.leg_out"));
    if v.swing > 0.0 {
        v.buf.clear();
        let t = super::super::frame::tr("face.anulus.leg_swing");
        let (a, c) = t.split_once("{}").unwrap_or((t, ""));
        let _ = if (v.swing - v.swing.round()).abs() < 0.05 {
            write!(v.buf, "{a}\u{b1}{:.0}{c}", v.swing)
        } else {
            write!(v.buf, "{a}\u{b1}{:.1}{c}", v.swing)
        };
        item(b, &mut x, 2, p.orch, Src::Str(v.buf));
    }
}

/// The most sidebands drawn: two for each input partial and each carrier harmonic used.
const MAX_SIDE: usize = 96;

/// The product's partials of the input's: for each partial `f` and each harmonic `n` of
/// the carrier, `|n·c − f|` and `n·c + f` at half the partial's level times the harmonic's,
/// those on the axis (`(8 Hz, end]`). Their count.
pub fn sidebands(
    parts: &[(f32, f32)],
    c: f32,
    wave: Wave,
    end: f32,
    out: &mut [(f32, f32); MAX_SIDE],
) -> usize {
    let mut count = 0;
    for &(f, a) in parts {
        let mut n = 1u32;
        while (n as f32) * c - f <= end && count + 2 <= out.len() && n <= 31 {
            let h = harmonics(wave, n);
            if h > 0.0 {
                for sb in [((n as f32) * c - f).abs(), (n as f32) * c + f] {
                    if sb > 8.0 && sb <= end {
                        out[count] = (sb, 0.5 * a * h);
                        count += 1;
                    }
                }
            }
            n += 1;
        }
    }
    count
}

/// The mirror: grid, the swing bar, the input ghosted, the carrier, the sidebands in gold,
/// the first partial's distances either side of the carrier, the axis. Its base line.
fn mirror(b: &mut Brush, s: &Style, m: &Map, p: &AnulusInk, sc: &Scope, v: &mut View<'_>) -> f32 {
    let k = m.k;
    let (px, y, pw, h) = PLOT;
    let end = axis_end(v.c, v.swing, v.sr);
    let xf = |f: f32| px + pw * (f / end).clamp(0.0, 1.0);
    let yb = y + h;
    let hm = h * 0.76;
    let sx = |f: f32| m.p(xf(f), 0.0).x;
    let sy = |yy: f32| m.p(0.0, yy).y;
    for i in 0..5 {
        b.vline(sx(end * i as f32 / 4.0), sy(y), sy(yb), k, p.grat);
    }
    for j in 1..4 {
        b.hline(sx(0.0), sx(end), sy(yb - hm * j as f32 / 3.0), k, p.grat);
    }
    // The LFO's swing: a range bar on the base line under the carrier.
    if v.swing > 0.0 {
        let lo = v.c * cantus_dsp::math::exp2(-v.swing / 12.0);
        let hi = v.c * cantus_dsp::math::exp2(v.swing / 12.0);
        let r = egui::Rect::from_min_max(pos2(sx(lo), sy(yb - 7.0)), pos2(sx(hi), sy(yb)));
        b.rrect(r, k, Fill::Solid(with_alpha(p.orch, 0.35)));
        for f in [lo, hi] {
            b.vline(sx(f), sy(yb - 12.0), sy(yb), k, with_alpha(p.orch, 0.8));
        }
    }
    // The input, as heard: dashed and grey, each at its level against the loudest.
    let parts = sc.partials();
    let loud = parts.iter().fold(0.0f32, |a, x| a.max(x.1)).max(1e-9);
    for &(f, a) in parts {
        if f > end {
            continue;
        }
        let top = yb - hm * a / loud;
        b.dashed(
            &[pos2(sx(f), sy(yb)), pos2(sx(f), sy(top))],
            1.4 * k,
            with_alpha(p.ghost, 0.85),
            3.0 * k,
            2.0 * k,
        );
        b.dot(pos2(sx(f), sy(top)), 2.2 * k, p.ghost);
    }
    // The carrier.
    let xc = sx(v.c);
    stem(
        b,
        pos2(xc, sy(y + 22.0)),
        pos2(xc, sy(yb)),
        1.6 * k,
        p.orch,
        p.glow,
        k,
    );
    // Where the LFO has it now (the telemetry's), a needle on the swing bar.
    if let (Some(now), true) = (v.now, v.swing > 0.0) {
        let xn = sx(now);
        b.segment(
            pos2(xn, sy(yb - 11.0)),
            pos2(xn, sy(yb)),
            2.0 * k,
            p.carr_t,
            false,
        );
    }
    // The sidebands: the product's partials, each pair round the carrier.
    let mut side = [(0.0f32, 0.0f32); MAX_SIDE];
    let n = sidebands(parts, v.c, v.wave, end, &mut side);
    let most = side[..n].iter().fold(0.0f32, |a, x| a.max(x.1)).max(1e-9);
    for &(f, a) in &side[..n] {
        let top = yb - hm * 0.92 * a / most;
        stem(
            b,
            pos2(sx(f), sy(yb)),
            pos2(sx(f), sy(top)),
            2.2 * k,
            p.gold_d,
            p.glow,
            k,
        );
        if p.glow > 0.0 {
            crate::kit::light::glow(b, pos2(sx(f), sy(top)), 7.0 * k, p.gold_d, p.glow);
        }
        b.dot(pos2(sx(f), sy(top)), 3.0 * k, p.gold_d);
    }
    // The first partial's distances, equal either side of the carrier on this axis.
    if let Some(&(f1, _)) = parts.first() {
        let by = yb - hm * 0.92 - 16.0;
        let num = Words::new(11.0, p.s_ink).mono();
        for side in [-1.0f32, 1.0] {
            let fa = v.c + side * f1;
            if fa < 0.0 || fa > end {
                continue;
            }
            let (xa, xz) = if side < 0.0 {
                (sx(fa), xc)
            } else {
                (xc, sx(fa))
            };
            b.hline(xa + k, xz - k, sy(by), k, p.s_ink);
            for xx in [xa, xz] {
                b.vline(xx, sy(by - 4.0), sy(by + 4.0), k, p.s_ink);
            }
            v.buf.clear();
            let _ = write!(
                v.buf,
                "{}{:.0}",
                if side < 0.0 { "\u{2212}" } else { "+" },
                f1
            );
            let bx = (xc - m.p(0.0, 0.0).x) / k + 6.0 * side;
            let align = if side < 0.0 {
                Align2::RIGHT_CENTER
            } else {
                Align2::LEFT_CENTER
            };
            num.put(b, s, m, (bx, by - 8.0), 60.0, align, Src::Str(v.buf));
        }
    }
    b.hline(sx(0.0), sx(end), sy(yb), 1.2 * k, p.grat_hi);
    let axis = Words::new(11.0, p.axis).mono();
    for i in 0..5 {
        let f = end * i as f32 / 4.0;
        mark(f, i == 4, v.buf);
        let (bx, align) = match i {
            0 => (px, Align2::LEFT_CENTER),
            4 => (px + pw, Align2::RIGHT_CENTER),
            _ => (xf(f), Align2::CENTER_CENTER),
        };
        axis.put(b, s, m, (bx, yb + 16.0), 70.0, align, Src::Str(v.buf));
    }
    // The chip: the caption's c, at the carrier, kept on the glass.
    v.buf.clear();
    let _ = write!(v.buf, "c = ");
    crate::views::fx::controls::write_readout(v.c, "Hz", v.buf);
    let cw = v.buf.chars().count() as f32 * 6.6 + 14.0;
    let cx = ((xc - m.p(0.0, 0.0).x) / k).clamp(px + cw * 0.5, px + pw - cw * 0.5);
    let chip = m.r(cx - cw * 0.5, y, cw, 18.0);
    b.rrect(chip, 3.0 * k, Fill::Solid(p.chip_bg));
    b.rrect_stroke(chip, 3.0 * k, 0.8 * k, p.orch);
    Words::new(11.0, p.chip_ink).mono().put(
        b,
        s,
        m,
        (cx, y + 13.0),
        cw,
        Align2::CENTER_CENTER,
        Src::Str(v.buf),
    );
    if parts.is_empty() {
        let at = (px + pw * 0.5, y + 96.0);
        let w = Words::new(11.0, p.axis);
        // The plate goes first, wide enough for either language, so the words lie once.
        b.rrect(
            m.r(at.0 - 150.0, at.1 - 16.0, 300.0, 24.0),
            3.0 * k,
            Fill::Solid(p.scope),
        );
        w.put(
            b,
            s,
            m,
            at,
            330.0,
            Align2::CENTER_CENTER,
            Src::Key("face.anulus.listen"),
        );
    }
    yb
}

/// The product itself, three rows on one time axis: in × carrier = out. IN is the
/// analyser's input, the carrier is computed at the frequency the unit runs at now, and
/// OUT is their product; each row is scaled to its own peak.
fn rows(b: &mut Brush, s: &Style, m: &Map, p: &AnulusInk, sc: &Scope, v: &mut View<'_>) {
    let k = m.k;
    let (x, y, w, rh, gap) = ROWS;
    let lx = x + SLOT;
    let pw = w - SLOT;
    let fc = v.now.unwrap_or(v.c).max(0.1);
    let sr = v.sr.max(1.0);
    let car = |j: usize| {
        let t = SPAN * j as f32 / (POINTS - 1) as f32;
        let ph = f64::from(fc) * f64::from(t);
        cantus_dsp::anulus::carrier(v.wave, ph - ph.floor(), f64::from(fc / sr))
    };
    let names = [
        ("face.anulus.row_in", None),
        ("face.anulus.row_carrier", Some("\u{d7}")),
        ("face.anulus.row_out", Some("=")),
    ];
    let cols = [p.ghost, p.orch, p.gold_d];
    for (i, (key, op)) in names.into_iter().enumerate() {
        let ry = y + i as f32 * (rh + gap);
        let mid = ry + rh * 0.5;
        b.hline(
            m.p(lx, 0.0).x,
            m.p(lx + pw, 0.0).x,
            m.p(0.0, mid).y,
            k,
            p.grat_hi,
        );
        let value = |j: usize| match i {
            0 => sc.trace[j],
            1 => car(j),
            _ => sc.trace[j] * car(j),
        };
        let live = i == 1 || sc.traced;
        if live {
            let peak = (0..POINTS).fold(0.0f32, |a, j| a.max(value(j).abs()));
            let scale = if peak > 1e-9 { rh * 0.46 / peak } else { 0.0 };
            let mut pts = [Pos2::ZERO; POINTS];
            for (j, q) in pts.iter_mut().enumerate() {
                let xx = lx + pw * j as f32 / (POINTS - 1) as f32;
                *q = m.p(xx, mid - value(j) * scale);
            }
            let width = if i < 2 { 1.5 } else { 1.8 } * k;
            if p.glow > 0.0 {
                b.glow_polyline(
                    &pts,
                    width,
                    cols[i],
                    with_alpha(cols[i], 0.32 * p.glow),
                    4.0 * k,
                );
            } else {
                b.polyline(&pts, width, cols[i]);
            }
        }
        if let Some(op) = op {
            Words::new(13.0, p.s_ink).put(
                b,
                s,
                m,
                (x + 4.0, mid + 4.5),
                14.0,
                Align2::CENTER_CENTER,
                Src::Str(op),
            );
        }
        cond(11.0, p.s_ink, 0.1).put(
            b,
            s,
            m,
            (x + 14.0, mid + 4.0),
            SLOT - 16.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
    }
    // The time scale: 10 ms of the rows' 12.
    let yy = y + 3.0 * rh + 2.0 * gap;
    let xe = x + w;
    let xs = xe - pw * 0.010 / SPAN;
    let (a, z) = (m.p(xs, yy + 8.0), m.p(xe, yy + 8.0));
    b.hline(a.x, z.x, a.y, k, p.axis);
    for xx in [a.x, z.x] {
        b.vline(xx, a.y - 4.0 * k, a.y + 4.0 * k, k, p.axis);
    }
    Words::new(11.0, p.axis).mono().put(
        b,
        s,
        m,
        (xe, yy + 23.0),
        80.0,
        Align2::RIGHT_CENTER,
        Src::Str("10 ms"),
    );
}
