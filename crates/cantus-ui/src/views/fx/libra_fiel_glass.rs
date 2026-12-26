//! «Fiel»'s three glasses and its two scopes (round 51, sixth batch;
//! `tools/design/r51faces6/libra.py`): the **tuner** tall on the left (the note large, the
//! cents and the frequency, a needle on ±50 cents with the in-tune band, «cents», the
//! reference A's caption over its field); **the measure** in the middle (the balance: the
//! beam tilting by today's law, 12° at full balance, the pointer reading the L·C·R scale,
//! the arms as long as the width, each pan with its name, its level and one line of words,
//! the stand, the correlation along the foot); the **goniometer** on the right (M, L, R
//! and S, the cloud, the balance and the width as set in amber); and under each pan **when
//! its transient arrives**, from the delays as set.
//!
//! Every word stays inside its glass and clear of the others in every state: at the
//! widest image and the fullest balance the pans' chains shorten so their words keep their
//! rows over the correlation, and a pan's words slide along it, never onto the stand.

use super::fiel_parts::{self as parts, brass, mono, sans, semi, text_w, BLACK};
use crate::kit::color::with_alpha;
use crate::kit::skin::boards::LibraInk;
use crate::kit::skin::scales as metal;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use crate::views::fx::board::Map;
use crate::views::fx::frame::tr;
use cantus_dsp::libra::POINTS;
use egui::{pos2, vec2, Align2, Pos2};
use std::collections::VecDeque;
use std::fmt::Write as _;

/// The tuner's glass (board).
pub(super) const TUNER: (f32, f32, f32, f32) = (24.0, 80.0, 176.0, 472.0);
/// The measure's glass.
pub(super) const MEASURE: (f32, f32, f32, f32) = (234.0, 78.0, 712.0, 204.0);
/// The goniometer's glass.
pub(super) const GONIO: (f32, f32, f32, f32) = (980.0, 80.0, 176.0, 238.0);
/// The balance in the measure: its pivot, its arm at full width, the stand's ground.
const PIVOT: (f32, f32) = (590.0, 146.0);
const ARM: f32 = 300.0;
/// (12 over the board's 282, the pans' rows 10 up with it: the correlation's row 14 clear
/// of the glass's foot, its −1 2 further from a pan's line over it.)
const GROUND: f32 = 270.0;
/// A pan hangs 50 under its end of the beam, its rim no lower than `RIM_MAX` while its
/// chains allow 6 (lower only at the widest image and the fullest balance, when the beam's
/// end itself is that low); its words' rows are never lower, so they stay over the
/// correlation.
const CHAIN: f32 = 50.0;
const RIM_MAX: f32 = 190.0;
/// The stand's foot, each side of the post: the pans' words keep off it.
const FOOT: f32 = 146.0;
/// The pointer's scale: 3° a tick, ten ticks to each side.
const SCALE_STEP: f32 = 3.0;

/// The tuner's needle: its angle for `cents` (1.3° a cent, ±65° at ±50).
fn needle_ang(cents: f32) -> f32 {
    (-90.0 + cents.clamp(-55.0, 55.0) * 1.0).to_radians()
}

/// The point at `r` and angle `a` (radians, screen) round `c`.
fn at(c: Pos2, r: f32, a: f32) -> Pos2 {
    c + r * egui::Vec2::angled(a)
}

/// A signed number with the minus sign of print: «−50», «+25», «0».
fn signed(out: &mut String, v: i32) {
    match v.cmp(&0) {
        std::cmp::Ordering::Less => {
            let _ = write!(out, "\u{2212}{}", -v);
        }
        std::cmp::Ordering::Equal => out.push('0'),
        std::cmp::Ordering::Greater => {
            let _ = write!(out, "+{v}");
        }
    }
}

/// What the tuner shows: the note heard (or none), its cents eased, how voiced.
pub(super) struct Reading<'a> {
    pub note: Option<&'a str>,
    pub cents: f32,
    pub hz: f32,
    pub lit: f32,
}

/// The tuner's glass: the note, its line of cents and hertz, the needle on its scale with
/// the in-tune band, «cents», and the reference A's caption (its field is a control).
pub(super) fn tuner(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LibraInk,
    ctx: &egui::Context,
    rd: &Reading<'_>,
) {
    let k = m.k;
    let (x, y, w, h) = TUNER;
    parts::glass(b, m, p, TUNER, 5.0);
    let cx = x + w * 0.5;
    let note_ink = if rd.note.is_some() {
        p.green_hi
    } else {
        p.p_dim
    };
    sans(60.0, note_ink).put(
        b,
        s,
        m,
        (cx, y + 86.0),
        w - 8.0,
        Align2::CENTER_CENTER,
        Src::Str(rd.note.unwrap_or("\u{2013}")),
    );
    if rd.note.is_some() {
        // «−8 ct · 438 Hz»: two values, the dot between them.
        let mut ct = String::new();
        signed(&mut ct, rd.cents.round() as i32);
        ct.push_str(" ct");
        let mut hz = String::new();
        let _ = write!(hz, "{:.0} Hz", rd.hz);
        let ink = mono(13.0, p.p_ink);
        let dot = sans(13.0, p.p_dim);
        let (wa, wb) = (
            text_w(ctx, s, m, &ink, Src::Str(&ct)),
            text_w(ctx, s, m, &ink, Src::Str(&hz)),
        );
        // The dot 6 points clear of each value.
        let gap = text_w(ctx, s, m, &dot, Src::Str("\u{b7}")) + 12.0;
        let x0 = cx - (wa + gap + wb) * 0.5;
        let base = y + 120.0;
        ink.put(
            b,
            s,
            m,
            (x0, base),
            wa + 4.0,
            Align2::LEFT_CENTER,
            Src::Str(&ct),
        );
        dot.put(
            b,
            s,
            m,
            (x0 + wa + gap * 0.5, base),
            gap,
            Align2::CENTER_CENTER,
            Src::Str("\u{b7}"),
        );
        ink.put(
            b,
            s,
            m,
            (x0 + wa + gap, base),
            wb + 4.0,
            Align2::LEFT_CENTER,
            Src::Str(&hz),
        );
    } else {
        sans(13.0, p.p_dim).put(
            b,
            s,
            m,
            (cx, y + 120.0),
            w - 12.0,
            Align2::CENTER_CENTER,
            Src::Key("libra.no_pitch"),
        );
    }
    // The scale: a tick every 5 cents, long and labelled every 25 — ±50° (the board's ±65°)
    // so it can stand 10 larger in the glass's width, centred in the height under the note.
    let dial_y = y + 298.0;
    let c = m.p(cx, dial_y);
    let rr = w * 0.5 - 20.0;
    let mut word = String::new();
    for ct in (-50..=50).step_by(5) {
        let a = needle_ang(ct as f32);
        let big = ct % 25 == 0;
        let (len, wd, ink) = if big {
            (10.0, 1.3, p.p_ink)
        } else {
            (6.0, 0.9, p.p_dim)
        };
        b.segment(
            at(c, rr * k, a),
            at(c, (rr + len) * k, a),
            wd * k,
            ink,
            false,
        );
        if big {
            word.clear();
            signed(&mut word, ct);
            let t = at(pos2(cx, dial_y), rr + 22.0, a);
            mono(11.0, p.p_dim).put(
                b,
                s,
                m,
                (t.x, t.y + 4.0),
                34.0,
                Align2::CENTER_CENTER,
                Src::Str(&word),
            );
        }
    }
    // The in-tune band (±3 cents, as the note reads in tune).
    b.arc(
        c,
        (rr - 6.0) * k,
        needle_ang(-3.0),
        needle_ang(3.0),
        4.0 * k,
        with_alpha(p.green, 0.55),
        false,
    );
    let ink = with_alpha(p.green, 0.35 + 0.65 * rd.lit);
    let tip = at(c, (rr - 2.0) * k, needle_ang(rd.cents));
    parts::bloom(b, p, &[c, tip], ink, 2.0 * k, k);
    b.segment(c, tip, 2.0 * k, ink, true);
    b.circle(c, 5.0 * k, Fill::Solid(p.glass));
    b.circle_stroke(c, 5.0 * k, 1.5 * k, ink);
    sans(11.0, p.p_dim).put(
        b,
        s,
        m,
        (cx, dial_y + 26.0),
        w - 12.0,
        Align2::CENTER_CENTER,
        Src::Key("face.libra.cents"),
    );
    sans(11.5, p.p_dim).put(
        b,
        s,
        m,
        (cx, y + h - 64.0),
        w - 12.0,
        Align2::CENTER_CENTER,
        Src::Key("libra.reference"),
    );
}

/// The reference A's field on the tuner's glass (board), and its painting: the value, the
/// ▲▼ that say it drags.
pub(super) const REF_FIELD: (f32, f32, f32, f32) = (
    TUNER.0 + TUNER.2 * 0.5 - 56.0,
    TUNER.1 + TUNER.3 - 52.0,
    112.0,
    26.0,
);

pub(super) fn ref_field(b: &mut Brush, s: &Style, m: &Map, p: &LibraInk, value: &str, hot: bool) {
    let k = m.k;
    let (x, y, w, h) = REF_FIELD;
    let r = m.r(x, y, w, h);
    b.rrect(
        r,
        4.0 * k,
        Fill::Solid(crate::kit::color::mix(p.glass, BLACK, 0.4)),
    );
    b.rrect_stroke(r, 4.0 * k, k, if hot { p.green } else { p.pgrid_hi });
    mono(13.0, p.p_ink).put(
        b,
        s,
        m,
        (x + w * 0.5 - 8.0, y + 18.0),
        w - 30.0,
        Align2::CENTER_CENTER,
        Src::Str(value),
    );
    let ax = x + w * 0.5 + 42.0;
    // ▲ over ▼.
    for (dy, sgn) in [(-44.0f32, 1.0f32), (-34.0, -1.0)] {
        let ay = TUNER.1 + TUNER.3 + dy;
        b.polyline(
            &[
                m.p(ax - 4.0, ay + 2.0 * sgn),
                m.p(ax, ay - 2.0 * sgn),
                m.p(ax + 4.0, ay + 2.0 * sgn),
            ],
            1.3 * k,
            p.p_dim,
        );
    }
}

/// What a pan shows of its channel: its name, its level (dBFS; none at rest), its
/// polarity and its line of words («Level −13 dB · Delay 0.0 ms»).
pub(super) struct Pan<'a> {
    pub name: &'a str,
    pub level_db: f32,
    pub inverted: bool,
    pub words: &'a str,
}

/// A brass rod from `a` to `b` (board), `w` thick: its dark edge, its body, its light.
fn rod(b: &mut Brush, m: &Map, a: (f32, f32), e: (f32, f32), w: f32) {
    let k = m.k;
    let (pa, pe) = (m.p(a.0, a.1), m.p(e.0, e.1));
    b.segment(pa, pe, (w + 1.6) * k, brass(metal::BRASS_SHADE), false);
    b.segment(pa, pe, w * k, brass(metal::BRASS), false);
    let off = vec2(-0.4 * k, 0.0);
    b.segment(
        pa + off,
        pe + off,
        (w * 0.35).max(0.8) * k,
        with_alpha(brass(metal::BRASS_LIGHT), 0.8),
        false,
    );
}

/// Where a pan hangs: its beam end and its rim (board), for `pan` −1…1 and `width` 0…2.
/// The beam tilts by today's law (12° at full balance, `libra_balance.rs`), its arms reach
/// `ARM × (0.55 + 0.225 × width)`; a pan hangs 50 under its end, its rim no lower than
/// `RIM_MAX` unless that would leave its chains shorter than 6.
pub(super) fn hang(pan: f32, width: f32) -> [((f32, f32), f32); 2] {
    let tilt = pan.clamp(-1.0, 1.0) * super::balance::TILT;
    let (dx, dy) = (tilt.cos(), tilt.sin());
    let reach = ARM * (0.55 + 0.225 * width.clamp(0.0, 2.0));
    let (cx, py) = PIVOT;
    [-1.0f32, 1.0].map(|side| {
        let end = (cx + side * dx * reach, py + side * dy * reach);
        let rim = (end.1 + CHAIN).min(RIM_MAX).max(end.1 + 6.0);
        (end, rim)
    })
}

/// The measure's glass: the balance.
#[allow(clippy::too_many_arguments)]
pub(super) fn balance(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LibraInk,
    ctx: &egui::Context,
    (pan, width, corr): (f32, f32, f32),
    pans: [Pan<'_>; 2],
    live: bool,
) {
    let k = m.k;
    parts::glass(b, m, p, MEASURE, 5.0);
    let (cx, py) = PIVOT;
    let pivot = m.p(cx, py);
    // The pointer's scale over the pivot: a tick every 10 % of the balance, L · C · R.
    let r0 = 34.0;
    let tick_ang = |i: i32| (-90.0 + i as f32 * SCALE_STEP).to_radians();
    for i in -10..=10 {
        let a = tick_ang(i);
        let big = i % 5 == 0;
        let (len, wd, ink) = if big {
            (8.0, 1.2, p.amberp)
        } else {
            (5.0, 0.9, p.p_dim)
        };
        b.segment(
            at(pivot, r0 * k, a),
            at(pivot, (r0 + len) * k, a),
            wd * k,
            ink,
            false,
        );
    }
    for (w, i) in [
        (crate::i18n::side_left(), -10),
        ("C", 0),
        (crate::i18n::side_right(), 10),
    ] {
        let t = at(pos2(cx, py), r0 + 17.0, tick_ang(i));
        semi(11.0, p.p_ink).put(
            b,
            s,
            m,
            (t.x, t.y + 4.0),
            24.0,
            Align2::CENTER_CENTER,
            Src::Str(w),
        );
    }
    // The pointer reads the scale: geared from the beam, a tick for every 10 % of balance.
    let pa = tick_ang(0) + pan.clamp(-1.0, 1.0) * 10.0 * SCALE_STEP.to_radians();
    b.segment(
        pivot,
        at(pivot, (r0 + 6.0) * k, pa),
        1.6 * k,
        p.amberp,
        true,
    );
    // The post and its stepped foot.
    rod(b, m, (cx, py), (cx, GROUND - 30.0), 7.0);
    b.rrect(
        m.r(cx - 92.0, GROUND - 30.0, 184.0, 8.0),
        3.0 * k,
        Fill::V(brass(metal::BRASS_LIGHT), brass(metal::BRASS_SHADE)),
    );
    b.rrect(
        m.r(cx - 140.0, GROUND - 22.0, 280.0, 8.0),
        3.0 * k,
        Fill::V(brass(metal::BRASS), brass(metal::BRASS_SHADE)),
    );
    // The beam and its pivot.
    let hung = hang(pan, width);
    rod(b, m, hung[0].0, hung[1].0, 5.0);
    b.circle(
        pivot,
        9.0 * k,
        Fill::V(brass(metal::BRASS_LIGHT), brass(metal::BRASS_SHADE)),
    );
    b.circle_stroke(pivot, 9.0 * k, k, brass(metal::BRASS_EDGE));
    b.circle(pivot, 3.0 * k, Fill::Solid(brass(metal::BRASS_EDGE)));
    // The pans.
    for (side, (((ex, ey), rim), pn)) in hung.into_iter().zip(pans.iter()).enumerate() {
        pan_hung(b, s, m, p, ctx, (ex, ey, rim), side == 0, pn, live);
    }
    // The correlation along the foot: from the middle (0) toward +1, or toward −1.
    let (bx0, bx1, by) = (cx - 150.0, cx + 150.0, GROUND - 6.0);
    let l = m.p(bx0, by);
    b.hline(l.x, m.p(bx1, by).x, l.y, 3.0 * k, p.pgrid_hi);
    b.vline(
        m.p(cx, by).x,
        m.p(cx, by - 5.0).y,
        m.p(cx, by + 3.0).y,
        k,
        p.p_dim,
    );
    let c = corr.clamp(-1.0, 1.0);
    if c.abs() > 1e-3 {
        let x = m.p(cx + 150.0 * c, by).x;
        let mid = m.p(cx, by).x;
        let ink = if c < 0.0 { p.amberp } else { p.green };
        b.hline(
            mid.min(x),
            mid.max(x),
            l.y,
            3.0 * k,
            with_alpha(ink, if live { 1.0 } else { 0.4 }),
        );
    }
    mono(11.0, p.p_dim).put(
        b,
        s,
        m,
        (bx0 - 12.0, by + 4.0),
        30.0,
        Align2::RIGHT_CENTER,
        Src::Str("\u{2212}1"),
    );
    mono(11.0, p.p_dim).put(
        b,
        s,
        m,
        (bx1 + 12.0, by + 4.0),
        30.0,
        Align2::LEFT_CENTER,
        Src::Str("+1"),
    );
    let mut cw = String::from(tr("libra.corr"));
    let _ = write!(cw, " {c:+.2}");
    let cw = cw.replace('-', "\u{2212}");
    let right = MEASURE.0 + MEASURE.2 - 6.0;
    semi(11.5, p.green_hi).put(
        b,
        s,
        m,
        (bx1 + 38.0, by + 4.0),
        right - (bx1 + 38.0),
        Align2::LEFT_CENTER,
        Src::Str(&cw),
    );
}

/// A pan on its chains from its beam end `(ex, ey)`, its rim at `rim` (board), and its
/// words under it: its name (Ø before it, amber, while its polarity is inverted), its level
/// in a bar, its line. The words slide along so they stay in the glass and off the stand.
#[allow(clippy::too_many_arguments)]
fn pan_hung(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LibraInk,
    ctx: &egui::Context,
    (ex, ey, rim): (f32, f32, f32),
    left: bool,
    pn: &Pan<'_>,
    live: bool,
) {
    let k = m.k;
    let half = 48.0;
    let end = m.p(ex, ey);
    for ox in [-half + 6.0, 0.0, half - 6.0] {
        b.segment(
            end,
            m.p(ex + ox, rim),
            k,
            with_alpha(brass(metal::BRASS), 0.9),
            false,
        );
    }
    b.circle(end, 3.4 * k, Fill::Solid(brass(metal::BRASS_LIGHT)));
    // The bowl: a shallow curve 13 deep under its rim, darker at its bottom.
    let bowl = |depth: f32| -> Vec<Pos2> {
        (0..=24)
            .map(|i| {
                let t = i as f32 / 24.0;
                m.p(
                    ex - half + 2.0 * half * t,
                    rim + 2.0 * (1.0 - t) * t * 26.0 * depth,
                )
            })
            .collect()
    };
    b.polygon(&bowl(1.0), brass(metal::BRASS_SHADE));
    b.polygon(&bowl(0.62), brass(metal::BRASS));
    b.polygon(&bowl(0.28), with_alpha(brass(metal::BRASS_LIGHT), 0.7));
    let (l, r) = (m.p(ex - half, rim), m.p(ex + half, rim));
    b.hline(l.x, r.x, l.y, 2.0 * k, brass(metal::BRASS_LIGHT));
    // The words.
    let mut name = String::new();
    if pn.inverted {
        name.push_str("\u{d8} ");
    }
    name.push_str(pn.name);
    let name_w = semi(12.5, if pn.inverted { p.amberp } else { p.p_ink });
    let line_w = sans(11.5, p.p_ink);
    let hw = 2.0
        + half
            .max(text_w(ctx, s, m, &name_w, Src::Str(&name)) * 0.5)
            .max(text_w(ctx, s, m, &line_w, Src::Str(pn.words)) * 0.5);
    // Inside the glass, and 12 clear of the stand's foot (140 each side of the post).
    let (gx, gw) = (MEASURE.0, MEASURE.2);
    let (mut lo, mut hi) = (gx + 6.0 + hw, gx + gw - 6.0 - hw);
    if left {
        hi = hi.min(PIVOT.0 - FOOT - 12.0 - hw);
    } else {
        lo = lo.max(PIVOT.0 + FOOT + 12.0 + hw);
    }
    // The words keep their rows when a pan hangs lower (the widest image at the fullest
    // balance): the bowl hangs by short chains just over its name.
    let row = rim.min(RIM_MAX);
    let x = if lo <= hi {
        ex.clamp(lo, hi)
    } else {
        (lo + hi) * 0.5
    };
    name_w.put(
        b,
        s,
        m,
        (x, row + 34.0),
        2.0 * hw,
        Align2::CENTER_CENTER,
        Src::Str(&name),
    );
    let bar = m.r(x - half, row + 42.0, 2.0 * half, 5.0);
    b.rrect(bar, 2.0 * k, Fill::Solid(p.pgrid_hi));
    let db = if live { pn.level_db } else { -200.0 };
    let u = ((db + 60.0) / 60.0).clamp(0.0, 1.0);
    if u > 0.0 {
        b.rrect(
            egui::Rect::from_min_size(bar.min, vec2(bar.width() * u, bar.height())),
            2.0 * k,
            Fill::Solid(if db > -0.1 { p.amberp } else { p.green }),
        );
    }
    line_w.put(
        b,
        s,
        m,
        (x, row + 64.0),
        2.0 * hw,
        Align2::CENTER_CENTER,
        Src::Str(pn.words),
    );
}

/// A pan's line of words: «Level −13 dB · Delay 0.0 ms» (the level «–» at rest; the delay
/// in whole samples while the delays are shown in them).
pub(super) fn pan_words(
    out: &mut String,
    level_db: f32,
    live: bool,
    delay_ms: f32,
    samples: Option<f32>,
) {
    out.clear();
    out.push_str(tr("libra.level"));
    out.push(' ');
    if live && level_db > -120.0 {
        let _ = write!(out, "{level_db:.0} dB");
    } else {
        out.push('\u{2013}');
    }
    out.push_str(" \u{b7} ");
    out.push_str(tr("libra.delay"));
    out.push(' ');
    match samples {
        Some(sr) => {
            let n = (delay_ms * 0.001 * sr).round();
            let _ = write!(out, "{n:.0} {}", tr("libra.samples"));
        }
        None => {
            let _ = write!(out, "{delay_ms:.1} ms");
        }
    }
    let fixed = out.replace('-', "\u{2212}");
    out.clear();
    out.push_str(&fixed);
}

/// The goniometer's glass: the diamond of full scale and its axes (M up, L and R on the
/// diagonals, S at the sides), the output's cloud (the newest blocks brightest), and the
/// balance and the width as set in amber — a tick under the diamond, two on the side axis —
/// named at its foot.
#[allow(clippy::too_many_arguments)]
pub(super) fn gonio(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LibraInk,
    trail: &VecDeque<[f32; 2 * POINTS]>,
    (pan, width): (f32, f32),
) {
    let k = m.k;
    let (x, y, w, h) = GONIO;
    parts::glass(b, m, p, GONIO, 5.0);
    // The diamond as wide as the glass lets it (8 clear of each side), S under its side
    // corners — not beside them, where it took 22 of the glass's width.
    let (cx, cy) = (x + w * 0.5, y + h * 0.5 + 2.0);
    let rr = w.min(h) * 0.5 - 8.0;
    let c = m.p(cx, cy);
    let dia = [
        m.p(cx, cy - rr),
        m.p(cx + rr, cy),
        m.p(cx, cy + rr),
        m.p(cx - rr, cy),
        m.p(cx, cy - rr),
    ];
    b.polyline(&dia, k, p.pgrid_hi);
    b.segment(dia[0], dia[2], k, p.pgrid, false);
    b.segment(dia[3], dia[1], k, p.pgrid, false);
    let d = rr * 0.55;
    for (word, (tx, ty), ink) in [
        ("M", (cx, cy - rr - 6.0), p.p_ink),
        ("S", (cx - rr + 3.0, cy + 15.0), p.p_dim),
        ("S", (cx + rr - 3.0, cy + 15.0), p.p_dim),
        (
            crate::i18n::side_left(),
            (cx - d - 8.0, cy - d - 4.0),
            p.p_ink,
        ),
        (
            crate::i18n::side_right(),
            (cx + d + 8.0, cy - d - 4.0),
            p.p_ink,
        ),
    ] {
        semi(11.0, ink).put(
            b,
            s,
            m,
            (tx, ty),
            16.0,
            Align2::CENTER_CENTER,
            Src::Str(word),
        );
    }
    let n = trail.len().max(1);
    for (age, pts) in trail.iter().enumerate() {
        let alpha = 0.12 + 0.78 * (age + 1) as f32 / n as f32;
        let ink = with_alpha(p.green, alpha * 0.85);
        for j in 0..POINTS {
            let (mid, side) = (pts[2 * j], pts[2 * j + 1]);
            let q = vec2(side, -mid) * (rr * 1.4);
            if q.x.abs() + q.y.abs() < rr {
                b.dot(c + q * k, 1.1 * k, ink);
            }
        }
    }
    let bx = cx + pan.clamp(-1.0, 1.0) * rr;
    b.segment(
        m.p(bx, cy + rr + 6.0),
        m.p(bx, cy + rr + 14.0),
        2.0 * k,
        p.amberp,
        false,
    );
    for sx in [-1.0f32, 1.0] {
        let wx = cx + sx * rr * width.clamp(0.0, 2.0) * 0.5;
        b.segment(
            m.p(wx, cy - 6.0),
            m.p(wx, cy + 6.0),
            2.0 * k,
            p.amberp,
            false,
        );
    }
    b.segment(
        m.p(x + 12.0, y + h - 14.0),
        m.p(x + 12.0, y + h - 6.0),
        2.0 * k,
        p.amberp,
        false,
    );
    sans(11.0, p.p_dim).put(
        b,
        s,
        m,
        (x + 20.0, y + h - 6.0),
        w - 26.0,
        Align2::LEFT_CENTER,
        Src::Key("face.libra.as_set"),
    );
}

/// The span of the arrival scopes (ms): 2 ms as drawn, longer when a delay needs it, so the
/// later transient always arrives inside with room to ring.
pub(super) fn span_for(longest_ms: f32) -> f32 {
    const SPANS: [f32; 7] = [2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 150.0];
    SPANS
        .into_iter()
        .find(|s| longest_ms <= 0.75 * s)
        .unwrap_or(150.0)
}

/// A time on a scope's axis: «0 ms», «1 ms», «2.5 ms».
fn ms_word(out: &mut String, v: f32) {
    out.clear();
    if (v - v.round()).abs() < 1e-3 {
        let _ = write!(out, "{v:.0} ms");
    } else {
        let _ = write!(out, "{v:.1} ms");
    }
}

/// When the channel's transient arrives, its own bright, the other side's faint (the two
/// microphones lined up), from the delays as set, on a scope `span` ms long in the card's
/// glass `(x, y, w, h)` (board).
pub(super) fn arrival(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LibraInk,
    (x, y, w, h): (f32, f32, f32, f32),
    (own, other): (f32, f32),
    span: f32,
) {
    let k = m.k;
    parts::glass(b, m, p, (x, y, w, h), 4.0);
    let (x0, x1, base) = (x + 10.0, x + w - 10.0, y + h - 22.0);
    let tx = |ms: f32| x0 + (x1 - x0) * ms / span;
    for i in 0..=4 {
        let gx = m.p(tx(span * i as f32 / 4.0), y + 18.0);
        let ink = if i % 2 == 0 { p.pgrid_hi } else { p.pgrid };
        b.vline(gx.x, gx.y, m.p(0.0, base).y, 0.8 * k, ink);
    }
    let mut word = String::new();
    for (i, align, dx) in [
        (0, Align2::LEFT_CENTER, -2.0),
        (1, Align2::CENTER_CENTER, 0.0),
        (2, Align2::RIGHT_CENTER, 2.0),
    ] {
        ms_word(&mut word, span * i as f32 * 0.5);
        let bx = tx(span * i as f32 * 0.5) + dx;
        mono(11.0, p.p_dim).put(b, s, m, (bx, y + h - 7.0), 60.0, align, Src::Str(&word));
    }
    let zero = base - 18.0;
    let zl = m.p(x0, zero);
    b.hline(zl.x, m.p(x1, zero).x, zl.y, 0.8 * k, p.pgrid);
    let swing = (h - 46.0) * 0.5;
    let (tau, period) = (0.19 * span, 0.25 * span);
    let wave = |t0: f32| -> Vec<Pos2> {
        (0..=120)
            .map(|i| {
                let t = span * i as f32 / 120.0;
                let v = if t < t0 {
                    0.0
                } else {
                    let d = t - t0;
                    (-d / tau).exp() * (std::f32::consts::TAU * d / period).sin()
                };
                m.p(tx(t), zero - v * swing)
            })
            .collect()
    };
    b.polyline(&wave(other), k, with_alpha(p.p_dim, 0.55));
    let mine = wave(own);
    parts::bloom(b, p, &mine, p.green, 1.8 * k, k);
    b.polyline(&mine, 1.8 * k, p.green);
    sans(11.0, p.p_dim).put(
        b,
        s,
        m,
        (x + 10.0, y + 14.0),
        w - 20.0,
        Align2::LEFT_CENTER,
        Src::Key("face.libra.arrives"),
    );
}
