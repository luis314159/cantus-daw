//! Comparatio's displays on «La diferencia» (round 51, the approved board
//! `docs/round51/faces4/comparatio-A.png`): dark glass in every room.
//!
//! - **The loudness towers**, your mix's on the left and the reference's on the right: the
//!   short-term loudness big, the level column (the momentary) on the LUFS scale with *how
//!   long the song sat at each loudness* beside it — the unit's short-term histogram, its
//!   dynamics — the integrated a dashed line across it, and the readings in one list.
//! - **The hero glass** on one frequency axis: both tonal balances, then the difference
//!   itself (rose where your mix has more, blue where the reference has) with the match EQ's
//!   suggestion on it in orange, then the stereo band by band — width as a spread either
//!   side of the centre, correlation as a needle per side, each number in its own row.
//! - **The reference's overview**: its whole file, the loop, the playhead.
//!
//! Every number is the unit's telemetry ([`super::picture::Picture`]); every curve the
//! DSP's own analysis. Nothing moves unless the telemetry does (ADR 0106).

use super::difference::{caps, mono, put, sans, text_w, Ink};
use super::picture::{Heard, Picture};
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use crate::views::fx::board::Map;
use cantus_engine::fx::comparatio::{
    R_CREST, R_INTEGRATED, R_MOMENTARY, R_PLR, R_RANGE, R_SHORT, R_TRUE_PEAK,
};
use egui::{pos2, Align2, Color32, Pos2, Rect};
use std::fmt::Write as _;

/// The towers' boxes (x, y, w, h on the board): your mix's, the reference's.
pub const TOWERS: [(f32, f32, f32, f32); 2] =
    [(60.0, 72.0, 240.0, 416.0), (1100.0, 72.0, 240.0, 416.0)];
/// The hero glass.
pub const HERO: (f32, f32, f32, f32) = (314.0, 72.0, 772.0, 416.0);
/// The hero glass's frequency axis: 20 Hz at `X0`, 20 kHz at `X1`.
pub const X0: f32 = 372.0;
pub const X1: f32 = 1064.0;
/// The overview's glass.
pub const OVERVIEW: (f32, f32, f32, f32) = (386.0, 726.0, 512.0, 126.0);
/// The towers' loudness scale, LUFS: its top and its foot.
const LUFS_TOP: f32 = -6.0;
const LUFS_BOT: f32 = -40.0;
/// The balances' lane (board y) and its dB range.
const L1: (f32, f32) = (118.0, 200.0);
const DB1: (f32, f32) = (-5.0, -45.0);
/// The difference's lane (board y), ±6 dB.
const L2: (f32, f32) = (240.0, 336.0);
/// The stereo lane: width 25 points a unit, correlation 50 points from 0 to +1.
const W_UNIT: f32 = 25.0;
const C_HALF: f32 = 50.0;
/// The grid's frequencies.
const GRID_HZ: [f32; 10] = [
    31.5, 63.0, 125.0, 250.0, 500.0, 1_000.0, 2_000.0, 4_000.0, 8_000.0, 16_000.0,
];

/// The histogram's bins the towers show: −40 … −6 LUFS (a bin a LU from `HIST_LO`).
pub fn hist_shown() -> std::ops::Range<usize> {
    let lo = cantus_dsp::comparatio::measure::HIST_LO as f32;
    let a = (LUFS_BOT - lo).max(0.0) as usize;
    let z = ((LUFS_TOP - lo) as usize).min(cantus_dsp::comparatio::measure::HIST_BINS);
    a..z
}

/// The board x of `hz` on the hero glass.
pub fn x_of(hz: f32) -> f32 {
    X0 + cantus_dsp::math::log10(hz.max(1.0) / 20.0) / 3.0 * (X1 - X0)
}

/// A number with a true minus and `d` decimals, or a dash when it is not there yet (a
/// value that rounds to zero has no sign).
pub fn signed(v: f32, d: usize, plus: bool, out: &mut String) {
    out.clear();
    if !v.is_finite() {
        out.push('\u{2014}');
        return;
    }
    let half = [0.5f32, 0.05, 0.005][d.min(2)];
    let v = if v.abs() < half { 0.0 } else { v };
    if v < 0.0 {
        let _ = write!(out, "\u{2212}{:.*}", d, -v);
    } else if plus {
        let _ = write!(out, "+{v:.d$}");
    } else {
        let _ = write!(out, "{v:.d$}");
    }
}

/// A number and its unit in the mono, a mono space apart, ending at `x` (board) on the
/// baseline `y` — the board's «−10 dB», «16 kHz» (the kit sets a value's unit smaller; the
/// board's scale keeps it whole).
#[allow(clippy::too_many_arguments)]
fn mono_pair(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    words: &crate::views::fx::board::Words,
    num: &str,
    unit: &str,
    (x, y): (f32, f32),
) {
    let uw = text_w(b, s, m, words, Src::Str(unit));
    put(b, s, m, words, (x, y), Align2::RIGHT_CENTER, Src::Str(unit));
    put(
        b,
        s,
        m,
        words,
        (x - uw - words.size * 0.6, y),
        Align2::RIGHT_CENTER,
        Src::Str(num),
    );
}

/// The board's glass at `(x, y, w, h)`: a bezel in the console's edge, the dark glass, a
/// faint light across its top third.
pub fn glass(b: &mut Brush, m: &Map, p: &Ink, (x, y, w, h): (f32, f32, f32, f32), r: f32) -> Rect {
    let k = m.k;
    b.rrect(
        m.r(x - 3.0, y - 3.0, w + 6.0, h + 6.0),
        (r + 2.0) * k,
        Fill::V(p.edge, mix(p.edge, p.black, 0.5)),
    );
    let g = m.r(x, y, w, h);
    b.rrect(g, r * k, Fill::V(p.glass_t, p.glass_f));
    b.rrect(
        m.r(x, y, w, h * 0.35),
        r * k,
        Fill::V(with_alpha(p.white, 0.045), with_alpha(p.white, 0.0)),
    );
    g
}

/// How far Night blooms (0 by day … 1 at night).
fn night(p: &Ink) -> f32 {
    (p.glow / 2.6).clamp(0.0, 1.0)
}

/// A curve on the glass: its line, and at night the bloom round it.
fn line(b: &mut Brush, m: &Map, p: &Ink, pts: &[Pos2], w: f32, col: Color32) {
    let n = night(p);
    if n > 0.0 {
        b.glow_polyline(pts, w * m.k, col, with_alpha(col, 0.26 * n), 4.2 * n * m.k);
    } else {
        b.polyline(pts, w * m.k, col);
    }
}

/// The area under `pts` down to `base` (screen y), `top` alpha at the curve's highest point
/// fading to `foot` at the base.
fn fade_area(b: &mut Brush, pts: &[Pos2], base: f32, col: Color32, top: f32, foot: f32) {
    let hi = pts.iter().fold(base, |a, q| a.min(q.y));
    let span = (base - hi).max(1.0);
    let at = |y: f32| with_alpha(col, top + (foot - top) * ((y - hi) / span).clamp(0.0, 1.0));
    for w in pts.windows(2) {
        let (a, z) = (w[0], w[1]);
        let (a0, z0) = (pos2(a.x, base), pos2(z.x, base));
        b.shaded_tri([a, z, z0], [at(a.y), at(z.y), at(base)]);
        b.shaded_tri([a, z0, a0], [at(a.y), at(base), at(base)]);
    }
}

/// Which side a tower is.
#[derive(Copy, Clone, PartialEq, Eq, Debug)]
pub enum Side {
    Mix,
    Reference,
}

/// A tower's words, made by the face.
pub struct TowerWords<'a> {
    pub foot: &'a str,
}

/// A side's loudness tower: its jewel and name, the short-term number big, the level
/// column (the momentary) on the loudness scale with the short-term distribution beside it,
/// the integrated across both, the readings in a list, the line under it.
#[allow(clippy::too_many_arguments)]
pub fn tower(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &Ink,
    side: Side,
    pic: &Picture,
    words: &TowerWords<'_>,
    buf: &mut String,
) -> Rect {
    let k = m.k;
    let left = side == Side::Mix;
    let (x, y, w, h) = TOWERS[usize::from(!left)];
    let (hue, readings, hist, stereo) = if left {
        (p.mixc, &pic.mix, &pic.mix_hist, &pic.mix_stereo)
    } else {
        (p.refc, &pic.reference, &pic.ref_hist, &pic.ref_stereo)
    };
    let lit = match pic.heard {
        Heard::Mix => f32::from(u8::from(left)),
        Heard::Reference => f32::from(u8::from(!left)),
        Heard::Fading => {
            if left {
                1.0 - pic.fade
            } else {
                pic.fade
            }
        }
        Heard::Hidden => 0.0,
    };
    super::difference::jewel(b, m, p, (x + 14.0, y + 12.0), 6.0, hue, lit);
    let name = if left {
        "comparatio.deck.mix"
    } else {
        "comparatio.deck.reference"
    };
    put(
        b,
        s,
        m,
        &caps(13.0, p.print, 0.14, Weight::SemiBold),
        (x + 30.0, y + 17.0),
        Align2::LEFT_CENTER,
        Src::Key(name),
    );
    let gy = y + 32.0;
    let g = glass(b, m, p, (x, gy, w, h - 32.0), 6.0);
    // The short-term number.
    signed(readings[R_SHORT], 1, false, buf);
    let big = mono(38.0, hue);
    if night(p) > 0.0 && readings[R_SHORT].is_finite() {
        let bw = text_w(b, s, m, &big, Src::Str(buf));
        let c = m.p(x + w - 16.0 - bw * 0.5, gy + 50.0 - 14.0);
        b.radial(
            g,
            c,
            egui::vec2(bw * 0.62, 26.0) * k,
            &[
                (0.0, with_alpha(hue, 0.20 * night(p))),
                (1.0, with_alpha(hue, 0.0)),
            ],
            12,
        );
    }
    put(
        b,
        s,
        m,
        &big,
        (x + w - 16.0, gy + 50.0),
        Align2::RIGHT_CENTER,
        Src::Str(buf),
    );
    put(
        b,
        s,
        m,
        &sans(11.0, p.s_dim, Weight::Regular),
        (x + w - 16.0, gy + 70.0),
        Align2::RIGHT_CENTER,
        Src::Key("comparatio.r.short"),
    );
    // The column and its scale.
    let (cy0, cy1) = (gy + 88.0, gy + 206.0);
    let ly = |v: f32| cy0 + ((LUFS_TOP - v) / (LUFS_TOP - LUFS_BOT)).clamp(0.0, 1.0) * (cy1 - cy0);
    let colx = if left { x + 16.0 } else { x + w - 30.0 };
    let dim = mono(11.0, p.s_dim);
    for v in [-6.0f32, -14.0, -23.0, -36.0] {
        let yy = ly(v);
        signed(v, 0, false, buf);
        let (tx, al) = if left {
            (colx + 24.0, Align2::LEFT_CENTER)
        } else {
            (colx - 10.0, Align2::RIGHT_CENTER)
        };
        put(b, s, m, &dim, (tx, yy + 4.0), al, Src::Str(buf));
        let (a, z) = if left {
            (colx + 16.0, colx + 20.0)
        } else {
            (colx - 4.0, colx - 8.0)
        };
        b.hline(
            m.p(a.min(z), 0.0).x,
            m.p(a.max(z), 0.0).x,
            m.p(0.0, yy).y,
            k,
            p.s_dim,
        );
    }
    let level = readings[R_MOMENTARY];
    const SEGS: usize = 34;
    let seg_h = (cy1 - cy0) / SEGS as f32 - 2.0;
    for i in 0..SEGS {
        let v0 = LUFS_TOP - (i + 1) as f32 * (LUFS_TOP - LUFS_BOT) / SEGS as f32;
        let on = level.is_finite() && v0 <= level;
        let col = if on {
            hue
        } else {
            with_alpha(mix(hue, p.glass_f, 0.82), 0.9)
        };
        b.rrect(m.r(colx, ly(v0) + 1.0, 14.0, seg_h), k, Fill::Solid(col));
    }
    // The distribution: how long the song sat at each loudness (the short-term histogram,
    // a bin a LU), growing inward from its axis.
    let bx = if left { colx + 52.0 } else { colx - 38.0 };
    let dir = if left { 1.0 } else { -1.0 };
    let lo = cantus_dsp::comparatio::measure::HIST_LO as f32;
    let shown = hist_shown();
    let most = hist[shown.clone()].iter().fold(0.0f32, |a, v| a.max(*v));
    if most > 0.0 {
        let mut pts: Vec<Pos2> = Vec::with_capacity(40);
        for i in shown {
            let lufs = lo + i as f32 + 0.5;
            pts.push(m.p(bx + dir * hist[i] / most * 92.0, ly(lufs)));
        }
        if pts.len() > 1 {
            pts.reverse();
            let base = m.p(bx, 0.0).x;
            let fill = with_alpha(hue, 0.28);
            for seg in pts.windows(2) {
                let (a, z) = (seg[0], seg[1]);
                let (a0, z0) = (pos2(base, a.y), pos2(base, z.y));
                b.shaded_tri([a, z, z0], [fill; 3]);
                b.shaded_tri([a, z0, a0], [fill; 3]);
            }
            line(b, m, p, &pts, 1.6, hue);
        }
    }
    b.vline(m.p(bx, 0.0).x, m.p(0.0, cy0).y, m.p(0.0, cy1).y, k, p.grat);
    let integ = readings[R_INTEGRATED];
    if integ.is_finite() && (LUFS_BOT..=LUFS_TOP).contains(&integ) {
        let iy = ly(integ);
        b.dashed(
            &[m.p(bx, iy), m.p(bx + dir * 100.0, iy)],
            1.2 * k,
            p.s_ink,
            4.0 * k,
            3.0 * k,
        );
        b.hline(
            m.p(colx - 4.0, 0.0).x,
            m.p(colx + 18.0, 0.0).x,
            m.p(0.0, iy).y,
            1.6 * k,
            p.s_ink,
        );
        let (tx, al) = if left {
            (bx + 104.0, Align2::LEFT_CENTER)
        } else {
            (bx - 104.0, Align2::RIGHT_CENTER)
        };
        put(
            b,
            s,
            m,
            &sans(11.0, p.s_ink, Weight::SemiBold),
            (tx, iy + 4.0),
            al,
            Src::Key("face.comparatio.integrated"),
        );
    }
    let (tx, al) = if left {
        (bx + 8.0, Align2::LEFT_CENTER)
    } else {
        (bx - 8.0, Align2::RIGHT_CENTER)
    };
    put(
        b,
        s,
        m,
        &sans(11.0, p.s_dim, Weight::Regular),
        (tx, cy1 + 16.0),
        al,
        Src::Key("face.comparatio.time"),
    );
    // The readings.
    let ry = cy1 + 40.0;
    b.hline(
        m.p(x + 12.0, 0.0).x,
        m.p(x + w - 12.0, 0.0).x,
        m.p(0.0, ry - 12.0).y,
        k,
        p.grat,
    );
    let rows: [(&str, f32, usize, bool, &str); 8] = [
        (
            "comparatio.r.integrated",
            readings[R_INTEGRATED],
            1,
            false,
            "LUFS",
        ),
        (
            "comparatio.r.momentary",
            readings[R_MOMENTARY],
            1,
            false,
            "LUFS",
        ),
        (
            "comparatio.r.true_peak",
            readings[R_TRUE_PEAK],
            1,
            false,
            "dBTP",
        ),
        ("comparatio.r.range", readings[R_RANGE], 1, false, "LU"),
        ("comparatio.d.crest", readings[R_CREST], 1, false, "dB"),
        ("comparatio.d.plr", readings[R_PLR], 1, false, "dB"),
        ("face.comparatio.st_width", stereo[0].1, 2, false, ""),
        ("face.comparatio.st_corr", stereo[0].0, 2, true, ""),
    ];
    let label = sans(12.0, p.s_dim, Weight::Regular);
    let unit_w = sans(11.0, p.s_dim, Weight::Regular);
    for (i, (key, v, d, plus, unit)) in rows.iter().enumerate() {
        let yy = ry + i as f32 * 16.5 + 4.0;
        put(
            b,
            s,
            m,
            &label,
            (x + 14.0, yy),
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        let mut vx = x + w - 14.0;
        if !unit.is_empty() {
            put(
                b,
                s,
                m,
                &unit_w,
                (vx, yy),
                Align2::RIGHT_CENTER,
                Src::Str(unit),
            );
            vx -= 4.0 + text_w(b, s, m, &unit_w, Src::Str(unit));
        }
        signed(*v, *d, *plus, buf);
        let ink = if i == 0 { hue } else { p.s_ink };
        put(
            b,
            s,
            m,
            &mono(13.0, ink),
            (vx, yy),
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
    }
    // The line under the tower, printed on the faceplate.
    put(
        b,
        s,
        m,
        &sans(11.5, p.print, Weight::Regular),
        (x + w * 0.5, 507.0),
        Align2::CENTER_CENTER,
        Src::Str(words.foot),
    );
    g
}

/// Where the hero glass's controls sit (board): the resolution's two segments.
pub const RES: (f32, f32, f32, f32) = (908.0, 82.0, 160.0, 22.0);

/// The hero glass: its head (the legend, the resolution), the balances, the difference
/// with the match EQ on it, the frequency axis once, the stereo lane. `res`: 0 thirds, 1
/// sixths (the segments are the face's control, drawn here).
#[allow(clippy::too_many_arguments)]
pub fn hero(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &Ink,
    pic: &Picture,
    res: usize,
    res_hot: Option<usize>,
    buf: &mut String,
) -> Rect {
    let k = m.k;
    let (x, y, w, h) = HERO;
    let g = glass(b, m, p, HERO, 6.0);
    // The head: the title, each voice named, the resolution.
    let title = caps(12.0, p.s_ink, 0.12, Weight::SemiBold);
    put(
        b,
        s,
        m,
        &title,
        (x + 18.0, y + 24.0),
        Align2::LEFT_CENTER,
        Src::Key("comparatio.d.tonal"),
    );
    let legend = sans(11.5, p.s_ink, Weight::Regular);
    let mut lx = x + 30.0 + text_w(b, s, m, &title, Src::Key("comparatio.d.tonal"));
    for (key, col) in [
        ("comparatio.d.mix", p.mixc),
        ("comparatio.d.reference", p.refc),
    ] {
        b.segment(
            m.p(lx, y + 20.0),
            m.p(lx + 16.0, y + 20.0),
            2.4 * k,
            col,
            false,
        );
        put(
            b,
            s,
            m,
            &legend,
            (lx + 22.0, y + 24.0),
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        lx += 34.0 + text_w(b, s, m, &legend, Src::Key(key));
    }
    put(
        b,
        s,
        m,
        &sans(11.5, p.s_dim, Weight::Regular),
        (x + w - 188.0, y + 25.0),
        Align2::RIGHT_CENTER,
        Src::Key("comparatio.l.res"),
    );
    segmented(
        b,
        s,
        m,
        p,
        RES,
        &["comparatio.l.thirds", "comparatio.l.sixths"],
        res,
        res_hot,
    );
    // The balances, dB.
    let yl1 = |v: f32| L1.0 + ((DB1.0 - v) / (DB1.0 - DB1.1)).clamp(0.0, 1.0) * (L1.1 - L1.0);
    let scale = mono(11.0, p.s_dim);
    for v in [-10.0f32, -25.0, -40.0] {
        b.hline(
            m.p(X0, 0.0).x,
            m.p(X1, 0.0).x,
            b.snap_mid(m.p(0.0, yl1(v)).y),
            0.8 * k,
            p.grat,
        );
        signed(v, 0, false, buf);
        if v == -10.0 {
            mono_pair(b, s, m, &scale, buf, "dB", (X0 - 8.0, yl1(v) + 4.0));
        } else {
            put(
                b,
                s,
                m,
                &scale,
                (X0 - 8.0, yl1(v) + 4.0),
                Align2::RIGHT_CENTER,
                Src::Str(buf),
            );
        }
    }
    for hz in GRID_HZ {
        let xx = b.snap_mid(m.p(x_of(hz), 0.0).x);
        b.vline(xx, m.p(0.0, L1.0).y, m.p(0.0, L1.1).y, 0.8 * k, p.grat);
        b.vline(xx, m.p(0.0, L2.0).y, m.p(0.0, L2.1).y, 0.8 * k, p.grat);
    }
    let pts_of = |cv: &cantus_dsp::comparatio::tonal::Curve| -> Vec<Pos2> {
        (0..cv.bands.count)
            .filter(|i| (20.0..=20_000.0).contains(&cv.bands.centre[*i]))
            .map(|i| m.p(x_of(cv.bands.centre[i]), yl1(cv.db[i] - 6.0)))
            .collect()
    };
    let pm = pic.mix_curve.as_deref().map(pts_of);
    let pr = pic.ref_curve.as_deref().map(pts_of);
    if let Some(pm) = &pm {
        fade_area(b, pm, m.p(0.0, L1.1).y, p.mixc, 0.28, 0.02);
    }
    if let Some(pr) = &pr {
        line(b, m, p, pr, 2.0, p.refc);
    }
    if let Some(pm) = &pm {
        line(b, m, p, pm, 2.0, p.mixc);
    }
    let empty = match (&pic.mix_curve, &pic.ref_curve) {
        (_, None) => Some("comparatio.d.no_reference"),
        (None, Some(_)) => Some("comparatio.d.listening"),
        _ => None,
    };
    if let Some(key) = empty {
        let c = (L1.0 + L1.1) * 0.5;
        let words = sans(12.0, p.s_dim, Weight::Regular);
        let tw = text_w(b, s, m, &words, Src::Key(key));
        let cx = (X0 + X1) * 0.5;
        b.rrect(
            m.r(cx - tw * 0.5 - 10.0, c - 11.0, tw + 20.0, 22.0),
            3.0 * k,
            Fill::Solid(with_alpha(p.glass_f, 0.92)),
        );
        put(
            b,
            s,
            m,
            &words,
            (cx, c + 4.0),
            Align2::CENTER_CENTER,
            Src::Key(key),
        );
    }
    difference(b, s, m, p, pic, buf);
    // The frequency axis, once for every lane.
    let ay = L2.1 + 20.0;
    for hz in GRID_HZ {
        buf.clear();
        if hz >= 1_000.0 {
            let _ = write!(buf, "{}k", hz / 1_000.0);
        } else {
            let _ = write!(buf, "{hz}");
        }
        if hz == 16_000.0 {
            mono_pair(b, s, m, &scale, "16", "kHz", (X1 + 6.0, ay));
        } else {
            put(
                b,
                s,
                m,
                &scale,
                (x_of(hz), ay),
                Align2::CENTER_CENTER,
                Src::Str(buf),
            );
        }
    }
    stereo(b, s, m, p, pic, ay + 28.0, buf);
    let _ = h;
    g
}

/// The two segments of a choice on the glass at `r` (board), `chosen` lit, `hot` hovered.
#[allow(clippy::too_many_arguments)]
pub fn segmented(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &Ink,
    (x, y, w, h): (f32, f32, f32, f32),
    keys: &[&str],
    chosen: usize,
    hot: Option<usize>,
) {
    let k = m.k;
    b.rrect(m.r(x, y, w, h), 4.0 * k, Fill::Solid(p.glass_f));
    b.rrect_stroke(m.r(x, y, w, h), 4.0 * k, 0.8 * k, p.black);
    let cw = w / keys.len() as f32;
    for (i, key) in keys.iter().enumerate() {
        let on = i == chosen;
        let cell = m.r(x + i as f32 * cw + 2.0, y + 2.0, cw - 4.0, h - 4.0);
        if on {
            b.rrect(cell, 3.0 * k, Fill::V(p.key_top, p.key_body));
            b.rrect_stroke(cell, 3.0 * k, k, mix(p.lamp_hot, p.black, 0.2));
        } else if hot == Some(i) {
            b.rrect(cell, 3.0 * k, Fill::Solid(with_alpha(p.white, 0.05)));
        }
        let words = if on {
            sans(11.5, p.lamp_hot, Weight::SemiBold)
        } else {
            sans(11.5, p.s_dim, Weight::Regular)
        };
        put(
            b,
            s,
            m,
            &words,
            (x + i as f32 * cw + cw * 0.5, y + h * 0.5 + 11.5 * 0.36),
            Align2::CENTER_CENTER,
            Src::Key(key),
        );
    }
}

/// The difference's lane: its head and legend, ±6 dB, the difference filled from its zero
/// line (rose over it, where your mix has more; blue under it), faded where the analysis is
/// unsure, and the match EQ's suggestion on it.
fn difference(b: &mut Brush, s: &Style, m: &Map, p: &Ink, pic: &Picture, buf: &mut String) {
    let k = m.k;
    let (x, y, _, _) = HERO;
    let hy = y + 152.0;
    let title = caps(12.0, p.s_ink, 0.12, Weight::SemiBold);
    put(
        b,
        s,
        m,
        &title,
        (x + 18.0, hy),
        Align2::LEFT_CENTER,
        Src::Key("comparatio.d.diff_title"),
    );
    let legend = sans(11.5, p.s_ink, Weight::Regular);
    let mut lx = x + 30.0 + text_w(b, s, m, &title, Src::Key("comparatio.d.diff_title"));
    for (key, col, kind) in [
        ("comparatio.d.more_mix", p.mixc, 0),
        ("comparatio.d.more_ref", p.refc, 1),
        ("comparatio.d.match", p.matchc, 2),
    ] {
        let yy = hy - 4.0;
        if kind == 2 {
            b.segment(m.p(lx, yy), m.p(lx + 16.0, yy), 2.6 * k, col, false);
            lx += 22.0;
        } else {
            let tri = if kind == 0 {
                [
                    m.p(lx, yy + 4.0),
                    m.p(lx + 10.0, yy + 4.0),
                    m.p(lx + 5.0, yy - 4.0),
                ]
            } else {
                [
                    m.p(lx, yy - 4.0),
                    m.p(lx + 10.0, yy - 4.0),
                    m.p(lx + 5.0, yy + 4.0),
                ]
            };
            b.polygon(&tri, col);
            lx += 16.0;
        }
        put(
            b,
            s,
            m,
            &legend,
            (lx, hy),
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        lx += 20.0 + text_w(b, s, m, &legend, Src::Key(key));
    }
    let zero = (L2.0 + L2.1) * 0.5;
    let yl2 = |v: f32| zero - v.clamp(-6.0, 6.0) / 6.0 * (L2.1 - L2.0) * 0.5;
    let scale = mono(11.0, p.s_dim);
    for v in [6.0f32, 3.0, -3.0, -6.0] {
        let yy = b.snap_mid(m.p(0.0, yl2(v)).y);
        b.dashed(
            &[pos2(m.p(X0, 0.0).x, yy), pos2(m.p(X1, 0.0).x, yy)],
            0.6 * k,
            p.grat,
            2.0 * k,
            4.0 * k,
        );
        if v.abs() == 6.0 {
            signed(v, 0, true, buf);
            if v > 0.0 {
                mono_pair(b, s, m, &scale, buf, "dB", (X0 - 8.0, yl2(v) + 4.0));
            } else {
                put(
                    b,
                    s,
                    m,
                    &scale,
                    (X0 - 8.0, yl2(v) + 4.0),
                    Align2::RIGHT_CENTER,
                    Src::Str(buf),
                );
            }
        }
    }
    let zy = b.snap_mid(m.p(0.0, zero).y);
    b.hline(m.p(X0, 0.0).x, m.p(X1, 0.0).x, zy, k, p.s_dim);
    put(
        b,
        s,
        m,
        &scale,
        (X0 - 8.0, zero + 4.0),
        Align2::RIGHT_CENTER,
        Src::Str("0"),
    );
    let Some(df) = pic.diff.as_deref() else {
        return;
    };
    let idx: Vec<usize> = (0..df.bands.count)
        .filter(|i| (20.0..=20_000.0).contains(&df.bands.centre[*i]))
        .collect();
    let at = |i: usize| m.p(x_of(df.bands.centre[i]), yl2(df.db[i]));
    // The fill, a segment at a time, split where it crosses the zero line.
    let alpha = |i: usize| 0.55 * (0.3 + 0.7 * df.confidence[i].clamp(0.0, 1.0));
    for wdw in idx.windows(2) {
        let (i, j) = (wdw[0], wdw[1]);
        let (a, z) = (at(i), at(j));
        let (a0, z0) = (pos2(a.x, zy), pos2(z.x, zy));
        let col = |above: bool, al: f32| with_alpha(if above { p.mixc } else { p.refc }, al);
        let (ua, uz) = (a.y <= zy, z.y <= zy);
        let (fa, fz) = (alpha(i), alpha(j));
        if ua == uz {
            let (ca, cz) = (col(ua, fa), col(ua, fz));
            b.shaded_tri([a, z, z0], [ca, cz, cz]);
            b.shaded_tri([a, z0, a0], [ca, cz, ca]);
        } else {
            let t = (zy - a.y) / (z.y - a.y);
            let cx = pos2(a.x + (z.x - a.x) * t, zy);
            let fm = fa + (fz - fa) * t;
            b.shaded_tri([a, cx, a0], [col(ua, fa), col(ua, fm), col(ua, fa)]);
            b.shaded_tri([cx, z, z0], [col(uz, fm), col(uz, fz), col(uz, fz)]);
        }
    }
    let pts: Vec<Pos2> = idx.iter().map(|i| at(*i)).collect();
    b.polyline(&pts, 1.2 * k, with_alpha(p.diff_line, 0.75));
    if let Some(mq) = pic.match_eq.as_deref() {
        let mp: Vec<Pos2> = mq
            .points()
            .iter()
            .filter(|(hz, _)| (20.0..=20_000.0).contains(hz))
            .map(|(hz, db)| m.p(x_of(*hz), yl2(*db)))
            .collect();
        line(b, m, p, &mp, 2.6, p.matchc);
    }
}

/// The stereo lane at board y `sy`: two named rows over three band columns — width as a
/// spread either side of the centre (0 mono, 1 two unrelated channels, 2 out of phase),
/// correlation as a needle per side on −1 … +1 — each number at its own row's end.
fn stereo(b: &mut Brush, s: &Style, m: &Map, p: &Ink, pic: &Picture, sy: f32, buf: &mut String) {
    let k = m.k;
    let (x, _, _, _) = HERO;
    put(
        b,
        s,
        m,
        &caps(12.0, p.s_ink, 0.12, Weight::SemiBold),
        (x + 18.0, sy),
        Align2::LEFT_CENTER,
        Src::Key("face.comparatio.stereo"),
    );
    let c0 = x + 112.0;
    let cw = (X1 - c0) / 3.0;
    let (rw, rc) = (sy + 26.0, sy + 70.0);
    let row = sans(12.0, p.s_ink, Weight::SemiBold);
    let key = sans(11.0, p.s_dim, Weight::Regular);
    put(
        b,
        s,
        m,
        &row,
        (x + 18.0, rw + 4.0),
        Align2::LEFT_CENTER,
        Src::Key("face.comparatio.width_row"),
    );
    put(
        b,
        s,
        m,
        &row,
        (x + 18.0, rc + 4.0),
        Align2::LEFT_CENTER,
        Src::Key("face.comparatio.corr_row"),
    );
    put(
        b,
        s,
        m,
        &key,
        (x + 18.0, rw + 26.0),
        Align2::LEFT_CENTER,
        Src::Key("face.comparatio.width_key"),
    );
    put(
        b,
        s,
        m,
        &key,
        (x + 18.0, rc + 22.0),
        Align2::LEFT_CENTER,
        Src::Key("face.comparatio.corr_key"),
    );
    let bands = [
        "comparatio.d.lows",
        "comparatio.d.mids",
        "comparatio.d.highs",
    ];
    let spans = [
        "face.comparatio.band_lows",
        "face.comparatio.band_mids",
        "face.comparatio.band_highs",
    ];
    let name = sans(11.5, p.s_ink, Weight::SemiBold);
    let scale = mono(11.0, p.s_dim);
    let vx = |q: f32| m.p(q, 0.0).x;
    let vy = |q: f32| m.p(0.0, q).y;
    for bnd in 0..3 {
        let cl = c0 + bnd as f32 * cw;
        let cx = cl + 8.0 + 2.0 * W_UNIT;
        if bnd > 0 {
            b.vline(vx(cl - 4.0), vy(sy - 10.0), vy(sy + 86.0), k, p.grat);
        }
        put(
            b,
            s,
            m,
            &name,
            (cl + 8.0, sy),
            Align2::LEFT_CENTER,
            Src::Key(bands[bnd]),
        );
        let nw = text_w(b, s, m, &name, Src::Key(bands[bnd]));
        put(
            b,
            s,
            m,
            &key,
            (cl + 14.0 + nw, sy),
            Align2::LEFT_CENTER,
            Src::Key(spans[bnd]),
        );
        for u in [-2.0f32, -1.0, 1.0, 2.0] {
            let w = if u.abs() == 1.0 { 1.2 } else { 1.0 };
            b.vline(
                vx(cx + u * W_UNIT),
                vy(rw - 12.0),
                vy(rw + 12.0),
                w * k,
                p.grat,
            );
        }
        b.vline(vx(cx), vy(rw - 14.0), vy(rw + 14.0), k, p.s_dim);
        b.hline(vx(cx - C_HALF), vx(cx + C_HALF), vy(rc), 1.2 * k, p.grat);
        for u in [-1.0f32, 0.0, 1.0] {
            let col = if u == 0.0 { p.s_dim } else { p.grat };
            b.vline(
                vx(cx + u * C_HALF),
                vy(rc - 6.0),
                vy(rc + 6.0),
                1.2 * k,
                col,
            );
        }
        if bnd == 0 {
            for (u, wd) in [
                (-2.0f32, "2"),
                (-1.0, "1"),
                (0.0, "0"),
                (1.0, "1"),
                (2.0, "2"),
            ] {
                put(
                    b,
                    s,
                    m,
                    &scale,
                    (cx + u * W_UNIT, rw + 26.0),
                    Align2::CENTER_CENTER,
                    Src::Str(wd),
                );
            }
            for (u, wd) in [(-1.0f32, "\u{2212}1"), (0.0, "0"), (1.0, "+1")] {
                put(
                    b,
                    s,
                    m,
                    &scale,
                    (cx + u * C_HALF, rc + 22.0),
                    Align2::CENTER_CENTER,
                    Src::Str(wd),
                );
            }
        }
        for (j, (st, col)) in [(&pic.mix_stereo, p.mixc), (&pic.ref_stereo, p.refc)]
            .into_iter()
            .enumerate()
        {
            let (corr, width) = st[bnd + 1];
            if width.is_finite() {
                let half = (width.clamp(0.0, 2.0) * W_UNIT).max(2.0);
                b.rrect(
                    m.r(cx - half, rw - 8.0 + j as f32 * 9.0, half * 2.0, 7.0),
                    3.5 * k,
                    Fill::Solid(col),
                );
            }
            if corr.is_finite() {
                let nx = cx + corr.clamp(-1.0, 1.0) * C_HALF;
                b.rrect(
                    m.r(nx - 1.5, rc - 11.0 + j as f32 * 12.0, 3.0, 10.0),
                    1.5 * k,
                    Fill::Solid(col),
                );
            }
        }
        let cr = c0 + (bnd + 1) as f32 * cw - 8.0;
        for (yy, which) in [(rw, 1usize), (rc, 0usize)] {
            for (dx, st, col) in [
                (46.0, &pic.mix_stereo, p.mixc),
                (0.0, &pic.ref_stereo, p.refc),
            ] {
                let v = if which == 1 {
                    st[bnd + 1].1
                } else {
                    st[bnd + 1].0
                };
                signed(v, 2, which == 0, buf);
                put(
                    b,
                    s,
                    m,
                    &mono(11.5, col),
                    (cr - dx, yy + 4.0),
                    Align2::RIGHT_CENTER,
                    Src::Str(buf),
                );
            }
        }
    }
}

/// The board x of second `t` of a reference `len` seconds long on the overview, and back.
pub fn overview_x(t: f32, len: f32) -> f32 {
    let (x, _, w, _) = OVERVIEW;
    x + 8.0 + (w - 16.0) * (t / len.max(1e-3)).clamp(0.0, 1.0)
}

pub fn overview_t(bx: f32, len: f32) -> f32 {
    let (x, _, w, _) = OVERVIEW;
    ((bx - x - 8.0) / (w - 16.0)).clamp(0.0, 1.0) * len
}

/// What the overview shows besides the picture: the loop (seconds), the reference's
/// length, a word in its place when there is no picture, a status over it.
pub struct OverviewWords<'a> {
    pub region: Option<(f32, f32)>,
    pub len: f32,
    pub empty: Src<'a>,
    pub status: Option<(&'a str, Color32)>,
    /// The file is not as it was read (missing, changed, unreadable): its picture ghosted
    /// under the warning.
    pub ghost: bool,
}

/// The reference's overview: its whole file mirrored in its blue, the loop over it, the
/// playhead, the time under it.
pub fn overview(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &Ink,
    pic: &Picture,
    w: &OverviewWords<'_>,
    buf: &mut String,
) -> Rect {
    let k = m.k;
    let (x, y, ww, h) = OVERVIEW;
    let g = glass(b, m, p, OVERVIEW, 4.0);
    let mid = y + h * 0.5 - 6.0;
    let amp = h * 0.5 - 18.0;
    let n = pic.overview.len();
    if n > 1 {
        let span = ww - 16.0;
        let top = m.p(0.0, mid - amp).y;
        let foot = m.p(0.0, mid + amp * 0.92).y;
        let a = if w.ghost { 0.3 } else { 0.9 };
        let hi = with_alpha(p.refc, a);
        let lo = with_alpha(mix(p.refc, p.glass_f, 0.5), a);
        let at =
            |yy: f32| hi.lerp_to_gamma(lo, ((yy - top) / (foot - top).max(1.0)).clamp(0.0, 1.0));
        let pt = |i: usize| {
            let v = pic.overview[i].clamp(0.0, 1.0).max(0.15);
            let xx = x + 8.0 + span * i as f32 / (n - 1) as f32;
            (m.p(xx, mid - amp * v), m.p(xx, mid + amp * v * 0.92))
        };
        let mut prev = pt(0);
        for i in 1..n {
            let next = pt(i);
            let (a, a0) = prev;
            let (z, z0) = next;
            b.shaded_tri([a, z, z0], [at(a.y), at(z.y), at(z0.y)]);
            b.shaded_tri([a, z0, a0], [at(a.y), at(z0.y), at(a0.y)]);
            prev = next;
        }
        if let Some((a, z)) = w.region {
            let (x0, x1) = (overview_x(a.min(z), w.len), overview_x(a.max(z), w.len));
            b.rect(
                m.r(x0, y + 3.0, x1 - x0, h - 26.0),
                Fill::Solid(with_alpha(p.matchc, 0.18)),
            );
            for xx in [x0, x1] {
                b.vline(
                    m.p(xx, 0.0).x,
                    m.p(0.0, y + 3.0).y,
                    m.p(0.0, y + h - 23.0).y,
                    1.4 * k,
                    p.matchc,
                );
            }
        }
        if pic.ref_at.is_finite() && w.len > 0.0 {
            let px = m.p(overview_x(pic.ref_at, w.len), 0.0).x;
            b.vline(
                px,
                m.p(0.0, y + 4.0).y,
                m.p(0.0, y + h - 26.0).y,
                1.6 * k,
                p.white,
            );
        }
    } else {
        put(
            b,
            s,
            m,
            &sans(11.5, p.s_dim, Weight::Regular),
            (x + ww * 0.5, mid + 4.0),
            Align2::CENTER_CENTER,
            w.empty,
        );
    }
    if w.len > 0.0 {
        let scale = mono(11.0, p.s_dim);
        for q in 0..5 {
            let t = w.len * q as f32 / 4.0;
            let secs = t.round() as u32;
            buf.clear();
            let _ = write!(buf, "{}:{:02}", secs / 60, secs % 60);
            if q == 4 {
                put(
                    b,
                    s,
                    m,
                    &scale,
                    (x + ww - 8.0, y + h - 9.0),
                    Align2::RIGHT_CENTER,
                    Src::Str(buf),
                );
            } else {
                put(
                    b,
                    s,
                    m,
                    &scale,
                    (overview_x(t, w.len) + 3.0, y + h - 9.0),
                    Align2::LEFT_CENTER,
                    Src::Str(buf),
                );
            }
        }
    }
    if let Some((words, col)) = w.status {
        let t = sans(11.0, col, Weight::SemiBold);
        let tw = text_w(b, s, m, &t, Src::Str(words)).min(ww - 24.0);
        b.rrect(
            m.r(x + 8.0, y + 8.0, tw + 12.0, 18.0),
            3.0 * k,
            Fill::Solid(with_alpha(p.glass_f, 0.92)),
        );
        put(
            b,
            s,
            m,
            &t,
            (x + 14.0, y + 21.0),
            Align2::LEFT_CENTER,
            Src::Str(words),
        );
    }
    g
}
