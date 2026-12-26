//! The paint of Caelum's astrolabe face (round 51; the approved board
//! `docs/round51/faces7/caelum-A.png`): its inks in the three rooms and the three
//! colourways, the satin plates, the spaced capitals, the wells, the soft knobs.
//!
//! **Night** is the board's own palette. **Dawn** and **Aurora** keep the board's lightness
//! and turn its colours to theirs: the surfaces to the sheet's tint, the tail and the
//! second voice to its two accents, the brass to its metal (rose gold; a dark bronze whose
//! engraving holds verdigris — `kit::skin::observatory`), every word floored at 4.5:1.

use super::super::board::{self as bd, Map, Words};
use crate::kit::board as part;
use crate::kit::color::{ensure_contrast, ensure_contrast_all, mix, with_alpha, Hsl};
use crate::kit::skin::boards::{CaelumInk, CaelumPal, CAELUM_ROOMS};
use crate::kit::skin::observatory as pal;
use crate::kit::skin::{Material, Skin, Weight};
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use egui::{vec2, Align2, Color32, Pos2, Rect};
use std::f32::consts::TAU;

/// The face's inks for the theme and the colourway worn.
pub fn inks(s: &Style) -> CaelumInk {
    let p = CaelumPal::pick(&CAELUM_ROOMS, &crate::kit::tokens::current());
    match s.skin.material {
        Material::Paper => turned(p, s.skin, &pal::ROSE, false),
        Material::Glass => turned(p, s.skin, &pal::BRONZE, true),
        _ => p,
    }
}

/// `c` at hue `h`, its saturation times `sat`, its lightness as it was.
fn hue(c: Color32, h: f32, sat: f32) -> Color32 {
    let x = Hsl::of(c);
    Hsl {
        h,
        s: (x.s * sat).clamp(0.0, 1.0),
        l: x.l,
    }
    .rgb()
}

/// The board's inks turned to a colourway's sheet and metal.
fn turned(mut p: CaelumInk, skin: &Skin, metal: &pal::Metal, dark_metal: bool) -> CaelumInk {
    let (Some(a), Some(a2)) = (skin.accent, skin.accent2) else {
        return p;
    };
    // The surfaces, as strong as the sheet tints them beside Night's.
    let (th, ts) = (skin.surface.hue, (skin.surface.sat / 0.40).clamp(0.35, 1.0));
    for c in [
        &mut p.plate,
        &mut p.edge,
        &mut p.label,
        &mut p.dim,
        &mut p.ink,
        &mut p.well,
        &mut p.well_edge,
        &mut p.body,
        &mut p.rim,
        &mut p.track,
        &mut p.scale,
        &mut p.key,
        &mut p.key_on_ink,
        &mut p.notch,
        &mut p.case0,
        &mut p.case1,
        &mut p.cap0,
        &mut p.cap1,
        &mut p.cap_line,
        &mut p.cap_glyph,
        &mut p.cap_ink,
        &mut p.cap_on,
        &mut p.tube,
        &mut p.tube_rim,
    ] {
        *c = hue(*c, th, ts);
    }
    // The night behind the glass keeps its depth.
    for c in [
        &mut p.glass,
        &mut p.glass_hi,
        &mut p.sky_ink,
        &mut p.sky_dim,
        &mut p.jewel,
    ] {
        *c = hue(*c, th, ts.max(0.6));
    }
    // The light: the tail's accent, the second voice's.
    for c in [
        &mut p.peri,
        &mut p.peri_hi,
        &mut p.band_mid,
        &mut p.gas_foot,
        &mut p.jewel_rim,
        &mut p.lamp_in,
    ] {
        *c = hue(*c, a.dark.h, 0.9);
    }
    for c in [&mut p.orchid, &mut p.jewel2] {
        *c = hue(*c, a2.dark.h, 1.0);
    }
    let accent = if p.light { a.light } else { a.dark };
    for c in [
        &mut p.acc,
        &mut p.acc_arc,
        &mut p.key_on,
        &mut p.voice_paper,
    ] {
        *c = hue(*c, accent.h, (accent.s / 0.8).min(1.0));
    }
    // The metal: the board's brass, each part as light as it was (a step darker in a dark
    // metal), in the colourway's own.
    let (mh, ms, ml) = (
        metal.face.h,
        metal.face.s / pal::BRASS.face.s,
        if dark_metal { 0.52 } else { 1.0 },
    );
    for c in [
        &mut p.brass0,
        &mut p.brass1,
        &mut p.brass2,
        &mut p.brass_edge,
        &mut p.brass_line,
        &mut p.brass_screw,
        &mut p.limb,
        &mut p.limb_foot,
        &mut p.disc0,
        &mut p.disc1,
        &mut p.disc_edge,
        &mut p.cartouche,
        &mut p.cap_edge,
    ] {
        let x = Hsl::of(*c);
        *c = Hsl {
            h: mh,
            s: (x.s * ms).clamp(0.0, 1.0),
            l: x.l * ml,
        }
        .rgb();
    }
    // Its polished lines (the rete, the rule, the lit lips) and what its engraving holds.
    let edge = metal.edge.rgb();
    p.brass_lit = edge;
    p.rete = mix(metal.top.rgb(), edge, 0.6);
    p.rule = mix(metal.top.rgb(), edge, 0.5);
    p.brass_ink = metal.engrave.rgb();
    floored(&mut p);
    p
}

/// Every pair of a turned palette at the board's floors: 4.5:1 for words, 3:1 for marks.
fn floored(p: &mut CaelumInk) {
    let plates = [mix(p.plate, p.white, 0.05), mix(p.plate, p.black, 0.06)];
    for c in [&mut p.label, &mut p.dim, &mut p.voice_paper] {
        *c = ensure_contrast_all(*c, &plates, 4.6);
    }
    p.acc = ensure_contrast_all(p.acc, &plates, 4.6);
    p.acc_arc = ensure_contrast_all(p.acc_arc, &plates, 3.2);
    p.ink = ensure_contrast_all(p.ink, &[p.well, plates[0], plates[1]], 7.0);
    p.dim = ensure_contrast_all(p.dim, &[p.well, plates[0], plates[1]], 4.6);
    p.key_on_ink = ensure_contrast(p.key_on_ink, p.key_on, 4.6);
    for c in [&mut p.sky_ink, &mut p.sky_dim] {
        *c = ensure_contrast_all(*c, &[p.glass, p.glass_hi], 4.8);
    }
    for c in [&mut p.peri, &mut p.orchid] {
        *c = ensure_contrast_all(*c, &[p.glass, p.glass_hi], 4.6);
    }
    let engraved = [
        p.cartouche,
        p.brass1,
        mix(p.brass0, p.brass1, 0.6),
        mix(p.limb, p.limb_foot, 0.33),
    ];
    p.brass_ink = ensure_contrast_all(p.brass_ink, &engraved, 4.6);
}

// ---- words -----------------------------------------------------------------------------

/// The board's sans at `size`: its 500 weight reads as the kit's regular (Plex Sans has no
/// medium here, and its semibold is a step too heavy).
pub fn sans(size: f32, color: Color32) -> Words {
    Words::new(size, color).weight(Weight::Regular)
}

/// The board's mono (500).
pub fn mono(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_strong()
}

/// The board's mono at 600.
pub fn mono_semibold(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_semibold()
}

/// The skin's lettering: spaced capitals, `track` of the size between letters.
pub fn caps(size: f32, color: Color32, weight: Weight, track: f32) -> Words {
    Words::new(size, color).weight(weight).caps(size * track)
}

/// The width of `src` set in `w`, in board points (as [`Words::put`] sets it).
pub fn text_w(ctx: &egui::Context, s: &Style, m: &Map, w: &Words, src: Src<'_>) -> f32 {
    use crate::kit::text::{measure_face, Elide, Face, Policy, Text};
    let grow = w.size / w.role.size();
    let k = m.tk * s.t.text_scale * grow;
    let extra = (w.spacing / w.size - w.role.tracking() / w.role.size()) * 1000.0;
    let face = Face {
        letters: w.face,
        tracking_milli: extra.round() as i16,
        mono: w.mono,
    };
    let text = Text {
        src,
        role: w.role,
        caps: w.caps,
        align: Align2::CENTER_CENTER,
        policy: Policy::Elide(Elide::End),
        color: w.color,
    };
    measure_face(ctx, &text, k, face).x / m.k
}

// ---- plates ----------------------------------------------------------------------------

/// `Material::Matte`: the satin case, a soft light from its top.
pub fn case(b: &mut Brush, m: &Map, p: &CaelumInk, body: Rect) {
    b.rect(b.snap_rect(body), Fill::V(p.case0, p.case1));
    let lit = Rect::from_min_max(body.min, egui::pos2(body.right(), body.top() + 160.0 * m.k));
    let a = if p.light { 0.3 } else { 0.04 };
    b.rect(
        lit,
        Fill::V(with_alpha(p.white, a), with_alpha(p.white, 0.0)),
    );
}

/// A calm card at board `(x, y, w, h)`.
pub fn card(b: &mut Brush, m: &Map, p: &CaelumInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 2.0, w, h),
        8.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade * 0.7)),
    );
    let r = m.r(x, y, w, h);
    b.rrect(
        r,
        8.0 * k,
        Fill::V(mix(p.plate, p.white, 0.05), mix(p.plate, p.black, 0.06)),
    );
    b.rrect_stroke(r, 8.0 * k, k, p.edge);
    b.hline(
        m.p(x + 8.0, 0.0).x,
        m.p(x + w - 8.0, 0.0).x,
        m.p(0.0, y + 1.0).y,
        0.8 * k,
        with_alpha(p.white, if p.light { 0.8 } else { 0.08 }),
    );
}

/// A card's name: a tick of the accent, the name in spaced capitals, a hairline to `x + w`.
pub fn title(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CaelumInk,
    (x, y): (f32, f32),
    w: f32,
    src: Src<'_>,
) {
    let k = m.k;
    b.rrect(m.r(x, y - 11.0, 3.0, 13.0), 1.2 * k, Fill::Solid(p.acc));
    let words = caps(12.5, p.label, Weight::Regular, 0.20);
    let r = words.put(b, s, m, (x + 10.0, y), w, Align2::LEFT_CENTER, src);
    let x0 = r.right() + 10.0 * k;
    let x1 = m.p(x + w, 0.0).x;
    if r.is_positive() && x1 > x0 + 6.0 * k {
        b.hline(x0, x1, m.p(0.0, y - 4.0).y, k, mix(p.plate, p.label, 0.25));
    }
}

/// A part of a card named in small capitals, its baseline at `(x, y)`.
pub fn sub(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CaelumInk,
    at: (f32, f32),
    align: Align2,
    src: Src<'_>,
) {
    caps(11.0, p.dim, Weight::Regular, 0.16).put(b, s, m, at, 150.0, align, src);
}

/// A hairline down a card between its parts.
pub fn divider(b: &mut Brush, m: &Map, p: &CaelumInk, x: f32, y0: f32, y1: f32) {
    b.vline(
        m.p(x, 0.0).x,
        m.p(0.0, y0).y,
        m.p(0.0, y1).y,
        m.k,
        mix(p.plate, p.label, 0.18),
    );
}

// ---- controls' looks -------------------------------------------------------------------

/// A disc lit from the spot `(fx, fy)` of its box (0 … 1 across) out to `reach` of the
/// box's side: `stops` from the spot (0) to there (1), over a feathered rim.
pub fn disc(
    b: &mut Brush,
    c: Pos2,
    r: f32,
    (fx, fy, reach): (f32, f32, f32),
    stops: &[(f32, Color32)],
) {
    let spot = c + vec2((fx - 0.5) * 2.0 * r, (fy - 0.5) * 2.0 * r);
    let span = (reach * 2.0 * r).max(1e-3);
    let col = |q: Pos2| {
        let t = (q.distance(spot) / span).clamp(0.0, 1.0);
        let mut out = stops[0].1;
        for w in stops.windows(2) {
            let ((t0, c0), (t1, c1)) = (w[0], w[1]);
            if t >= t0 {
                out = mix(c0, c1, ((t - t0) / (t1 - t0).max(1e-4)).min(1.0));
            }
        }
        out
    };
    let n = (r / b.px() * 0.5).clamp(24.0, 96.0) as usize;
    let px = b.px();
    let rim = |i: usize, f: f32| {
        let e = part::at(c, r - 0.4 * px, TAU * i as f32 / n as f32);
        spot + (e - spot) * f
    };
    b.circle(c, r, Fill::Solid(col(c + vec2(0.0, r))));
    const RINGS: [f32; 5] = [0.0, 0.3, 0.6, 0.88, 1.0];
    for w in RINGS.windows(2) {
        for i in 0..n {
            let (a0, a1) = (rim(i, w[0]), rim(i + 1, w[0]));
            let (z0, z1) = (rim(i, w[1]), rim(i + 1, w[1]));
            b.shaded_tri([a0, z0, z1], [col(a0), col(z0), col(z1)]);
            if w[0] > 0.0 {
                b.shaded_tri([a0, z1, a1], [col(a0), col(z1), col(a1)]);
            }
        }
    }
}

/// The shadow a round part casts: black in the dark rooms (`dark` strong), the plate's own
/// violet and far lighter on Paper, where black reads as dirt.
pub fn cast(p: &CaelumInk, dark: f32) -> (Color32, f32) {
    if p.light {
        (p.rim, 0.28)
    } else {
        (p.black, dark)
    }
}

/// How a soft knob is drawn this frame.
#[derive(Copy, Clone, Debug)]
pub struct Soft {
    pub v: f32,
    pub default: f32,
    pub off: bool,
    pub hot: bool,
}

/// `KnobShape::Soft`: a matte rubber body off the plate by its satin rim, a soft cap, a lit
/// dot for the pointer; the value's arc from the parameter's default on its track, the
/// default's notch where it is not an end. `r` in board points at `c` (screen).
pub fn soft(b: &mut Brush, m: &Map, p: &CaelumInk, c: Pos2, r: f32, d: Soft) {
    let k = m.k;
    let hue = if d.off {
        mix(p.acc_arc, p.track, 0.6)
    } else {
        p.acc_arc
    };
    b.arc(
        c,
        (r + 5.0) * k,
        part::ang(0.0),
        part::ang(1.0),
        3.0 * k,
        p.track,
        true,
    );
    if (d.v - d.default).abs() > 1e-3 {
        b.arc(
            c,
            (r + 5.0) * k,
            part::ang(d.v.min(d.default)),
            part::ang(d.v.max(d.default)),
            3.0 * k,
            hue,
            true,
        );
    }
    if (1e-3..1.0 - 1e-3).contains(&d.default) {
        let a = part::ang(d.default);
        b.segment(
            part::at(c, (r + 2.0) * k, a),
            part::at(c, (r + 9.0) * k, a),
            1.8 * k,
            p.notch,
            false,
        );
    }
    let rr = r * k;
    let (shade, alpha) = cast(p, 0.5);
    part::round_shadow(b, c + vec2(0.0, k), rr, 2.2 * k, shade, alpha);
    let body = if d.hot {
        mix(p.body, p.white, if p.light { 0.5 } else { 0.06 })
    } else {
        p.body
    };
    disc(
        b,
        c,
        rr,
        (0.42, 0.32, 0.78),
        &[
            (0.0, mix(body, p.white, 0.16)),
            (0.72, body),
            (1.0, mix(body, p.black, 0.3)),
        ],
    );
    b.circle_stroke(c, rr - 0.7 * k, 1.4 * k, p.rim);
    disc(
        b,
        c,
        rr * 0.72,
        (0.4, 0.3, 0.8),
        &[
            (0.0, mix(body, p.white, 0.12)),
            (1.0, mix(body, p.black, 0.1)),
        ],
    );
    let at = part::at(c, rr * 0.55, part::ang(d.v));
    let dot = (r * 0.08).max(2.6) * k;
    let lit = if d.off {
        mix(p.acc, p.body, 0.4)
    } else {
        p.acc
    };
    if p.light {
        b.dot(at, dot + 1.3 * k, lit);
        b.dot(at, dot + 0.3 * k, p.white);
    } else {
        b.dot(at, dot, lit);
    }
}

/// A value in its sunken well at board `(x, y, w, h)`: the number in the mono and its unit
/// a little apart, centred together; a value with no unit centred.
pub fn vwell(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CaelumInk,
    (x, y, w, h): (f32, f32, f32, f32),
    text: &str,
    off: bool,
) {
    let k = m.k;
    part::well(b, m.r(x, y, w, h), 3.0 * k, p.well, p.well_edge, p.white, k);
    let (num, unit) = bd::split(text);
    let ink = if off { p.dim } else { p.ink };
    let nw = mono(12.5, ink);
    let base = y + h * 0.5 + 12.5 * 0.36;
    let c = Align2::CENTER_CENTER;
    if unit.is_empty() {
        nw.put(b, s, m, (x + w * 0.5, base), w + 8.0, c, Src::Str(num));
        return;
    }
    let uw = sans(11.0, p.dim);
    let ctx = b.ctx().clone();
    let a = text_w(&ctx, s, m, &nw, Src::Str(num));
    let z = text_w(&ctx, s, m, &uw, Src::Str(unit));
    let gap = crate::kit::text::UNIT_GAP;
    let x0 = x + (w - (a + gap + z)) * 0.5;
    let l = Align2::LEFT_CENTER;
    nw.put(b, s, m, (x0, base), a + 4.0, l, Src::Str(num));
    uw.put(b, s, m, (x0 + a + gap, base), z + 4.0, l, Src::Str(unit));
}

/// `SwitchShape::Pill`: a recessed track at board `(x, y, w, h)`, the chosen pill lit.
#[allow(clippy::too_many_arguments)]
pub fn pills(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CaelumInk,
    (x, y, w, h): (f32, f32, f32, f32),
    labels: &[Src<'_>],
    chosen: usize,
    hover: Option<usize>,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    b.rrect(r, h * 0.5 * k, Fill::Solid(p.well));
    b.rrect_stroke(r, h * 0.5 * k, 0.8 * k, p.well_edge);
    let cw = w / labels.len().max(1) as f32;
    for (i, lab) in labels.iter().enumerate() {
        let px = x + i as f32 * cw;
        let base = (px + cw * 0.5, y + h * 0.5 + 11.5 * 0.36);
        let key = m.r(px + 2.0, y + 2.0, cw - 4.0, h - 4.0);
        let words = if i == chosen {
            b.rrect(
                key,
                (h - 4.0) * 0.5 * k,
                Fill::V(mix(p.key_on, p.white, 0.15), p.key_on),
            );
            Words::new(11.5, p.key_on_ink).strong()
        } else {
            if hover == Some(i) {
                b.rrect(
                    key,
                    (h - 4.0) * 0.5 * k,
                    Fill::Solid(with_alpha(p.key, 0.6)),
                );
            }
            sans(11.5, if hover == Some(i) { p.ink } else { p.dim })
        };
        words.put(b, s, m, base, cw - 6.0, Align2::CENTER_CENTER, *lab);
    }
}
