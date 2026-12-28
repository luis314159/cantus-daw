//! What Arca's face of round 51 is made of ([`super::lid`]): its inks, by the room and by
//! the colourway, and its painters — the hammered plate, the skirted knobs, the wells, the
//! pilot, the jacks, the dark windows and the words on them. The colours are the approved
//! board's (`kit::skin::ARCA_ROOMS`); a colourway re-hues its enamel and lends its two
//! accents to the copper and the cream.

use super::super::board::{self as bd, Map, Words};
use crate::kit::board as part;
use crate::kit::color::{ensure_contrast_all, mix, with_alpha, Hsl};
use crate::kit::skin::boards::{ArcaInk, ArcaPal, ARCA_ROOMS};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::skin::Weight;
use crate::kit::text::{self as ktext, Elide, Face, Policy, Src, Text};
use crate::kit::{Brush, Fill, Style};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Vec2};

/// The face's inks for a theme and a colourway.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Ink {
    pub p: ArcaInk,
    /// The chosen key's ground.
    pub key_on: Color32,
    /// How strong the enamel's flecks are (the board's, by the room).
    pub flecks: f32,
}

impl Ink {
    /// The inks for the unit's skin `s` in the theme as installed.
    pub fn of(s: &Style) -> Ink {
        let mut p = ArcaPal::pick(&ARCA_ROOMS, &crate::kit::tokens::current());
        if s.skin.key != "fx.arca" {
            recolour(&mut p, s);
        }
        let flecks = flecks(&p);
        read_on_flecks(&mut p, flecks);
        Ink {
            key_on: mix(p.key_off, p.copper, 0.07),
            flecks,
            p,
        }
    }
}

/// The board's flecks on the enamel: pale on the light plate, plainer on a dark one.
fn flecks(p: &ArcaInk) -> f32 {
    if p.light {
        0.12
    } else {
        0.25
    }
}

/// Every tone a pixel of the enamel may have: its gradient's three, each bare, under the
/// darkest fleck and under the lightest.
fn enamel_tones(p: &ArcaInk, flecks: f32) -> [Color32; 9] {
    let mut out = [p.plate0; 9];
    for (n, c) in [p.plate0, p.plate1, p.plate2].into_iter().enumerate() {
        out[3 * n] = c;
        out[3 * n + 1] = mix(c, p.black, flecks);
        out[3 * n + 2] = mix(c, p.fleck, flecks);
    }
    out
}

/// What is written and marked on the enamel, read against the worst of its pixels: words
/// 4.5:1 and marks 3:1, with a little to spare.
fn read_on_flecks(p: &mut ArcaInk, flecks: f32) {
    let on = enamel_tones(p, flecks);
    p.label = ensure_contrast_all(p.label, &on, 7.0);
    p.dim = ensure_contrast_all(p.dim, &on, 4.7);
    p.scale = ensure_contrast_all(p.scale, &on, 4.7);
    p.acc = ensure_contrast_all(p.acc, &on, 3.1);
}

/// The board's green enamel in the colourway's own hue, each tone as light as it was, and
/// the colourway's accents where the board has copper and cream; every ink still read on
/// what it stands on.
fn recolour(p: &mut ArcaInk, s: &Style) {
    let (hue, sat) = (s.skin.surface.hue, s.skin.surface.sat / GREEN_SAT);
    let turn = |c: &mut Color32| {
        let h = Hsl::of(*c);
        *c = Hsl {
            h: hue,
            s: (h.s * sat).min(0.55),
            l: h.l,
        }
        .rgb();
    };
    for c in [
        &mut p.case0,
        &mut p.case1,
        &mut p.plate0,
        &mut p.plate1,
        &mut p.plate2,
        &mut p.fleck,
        &mut p.edge,
        &mut p.label,
        &mut p.dim,
        &mut p.ink,
        &mut p.well,
        &mut p.well_edge,
        &mut p.skirt,
        &mut p.rule,
        &mut p.scale,
        &mut p.screw,
    ] {
        turn(c);
    }
    let plate = [p.plate0, p.plate1, p.plate2, p.fleck];
    let glass = [p.win, p.win_hi, p.key_off, p.facts, p.screen];
    p.label = ensure_contrast_all(p.label, &plate, 7.0);
    p.dim = ensure_contrast_all(p.dim, &[p.plate0, p.plate1, p.plate2, p.well], 4.8);
    p.ink = ensure_contrast_all(p.ink, &[p.well], 9.0);
    p.scale = ensure_contrast_all(p.scale, &plate, 4.7);
    let lamp = s.skin.accent_in(true).unwrap_or(p.copper);
    p.copper = ensure_contrast_all(lamp, &glass, 5.0);
    p.copper_hi = ensure_contrast_all(mix(lamp, p.white, 0.35), &glass, 7.0);
    p.cream = ensure_contrast_all(s.skin.accent2_in(true).unwrap_or(p.cream), &glass, 7.0);
    let arc = s.skin.accent_in(!p.light).unwrap_or(p.acc);
    p.acc = ensure_contrast_all(arc, &plate, 3.4);
}

/// The green enamel's saturation in its sheet (`skin::ARCA`): what the board was drawn in.
const GREEN_SAT: f32 = 0.16;

// ---- words -----------------------------------------------------------------------------

/// The board's sans capitals at 600, `track` ems apart.
pub fn caps(size: f32, color: Color32, track: f32) -> Words {
    Words::new(size, color).strong().caps(size * track)
}

/// The board's sans at 500 (the family's regular).
pub fn sans(size: f32, color: Color32) -> Words {
    Words::new(size, color).weight(Weight::Regular)
}

/// The board's sans at 600, its letters `track` ems apart.
pub fn strong(size: f32, color: Color32, track: f32) -> Words {
    let mut w = Words::new(size, color).strong();
    w.spacing = size * track;
    w
}

/// The board's mono at 500, and at 600.
pub fn mono(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_strong()
}
pub fn mono_semibold(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_semibold()
}

/// The width of `src` set in `w`, in board points (as [`Words::put`] sets it).
pub fn text_w(ctx: &egui::Context, s: &Style, m: &Map, w: &Words, src: Src<'_>) -> f32 {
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
    ktext::measure_face(ctx, &text, k, face).x / m.k
}

/// `src` in `w` on the baseline at board `at`, one with every other word's on that height.
pub fn put(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    w: &Words,
    at: (f32, f32),
    align: Align2,
    src: Src<'_>,
) -> Rect {
    w.put_level(b, s, m, at, 420.0, align, src)
}

/// A reading: its number in `num` and, the kit's gap after it, its unit in `unit`; from
/// board `x` by `align` (left, centre or right) on the baseline `y`.
#[allow(clippy::too_many_arguments)]
pub fn reading(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    words: (&Words, &Words),
    at: (f32, f32),
    align: Align2,
    text: &str,
) {
    reading_apart(b, s, m, words, ktext::UNIT_GAP, at, align, text);
}

/// [`reading`] with its unit `gap` board points after its number.
#[allow(clippy::too_many_arguments)]
pub fn reading_apart(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    (num, unit): (&Words, &Words),
    gap: f32,
    (x, y): (f32, f32),
    align: Align2,
    text: &str,
) {
    let ctx = b.ctx().clone();
    let (n, u) = bd::split(text);
    let a = text_w(&ctx, s, m, num, Src::Str(n));
    let z = if u.is_empty() {
        0.0
    } else {
        text_w(&ctx, s, m, unit, Src::Str(u)) + gap
    };
    let x0 = match align.x() {
        egui::Align::Min => x,
        egui::Align::Center => x - (a + z) * 0.5,
        egui::Align::Max => x - (a + z),
    };
    put(b, s, m, num, (x0, y), Align2::LEFT_CENTER, Src::Str(n));
    if !u.is_empty() {
        let at = (x0 + a + gap, y);
        put(b, s, m, unit, at, Align2::LEFT_CENTER, Src::Str(u));
    }
}

// ---- solids ----------------------------------------------------------------------------

/// A disc lit by a radial light: `stops` from `light` (0) to `reach` (1), as a shaded fan.
pub fn disc(b: &mut Brush, c: Pos2, rr: f32, light: Pos2, reach: f32, stops: &[(f32, Color32)]) {
    let shade = |q: Pos2| {
        let t = (q.distance(light) / reach.max(1e-3)).clamp(0.0, 1.0);
        let mut out = stops[0].1;
        for w in stops.windows(2) {
            let ((t0, c0), (t1, c1)) = (w[0], w[1]);
            if t >= t0 {
                out = mix(c0, c1, ((t - t0) / (t1 - t0).max(1e-4)).clamp(0.0, 1.0));
            }
        }
        out
    };
    b.circle(c, rr, Fill::Solid(shade(c + vec2(0.0, rr * 0.7))));
    const N: usize = 36;
    let inner = rr - 0.5;
    let ring = |i: usize, f: f32| {
        c + Vec2::angled(std::f32::consts::TAU * i as f32 / N as f32) * (inner * f)
    };
    for i in 0..N {
        let (z0, z1) = (ring(i, 0.5), ring(i + 1, 0.5));
        let (o0, o1) = (ring(i, 1.0), ring(i + 1, 1.0));
        b.shaded_tri([c, z0, z1], [shade(c), shade(z0), shade(z1)]);
        b.shaded_tri([z0, o0, o1], [shade(z0), shade(o0), shade(o1)]);
        b.shaded_tri([z0, o1, z1], [shade(z0), shade(o1), shade(z1)]);
    }
}

/// A light thrown on what is behind: `alpha` at `c`, gone at `r`, inside `clip`.
pub fn halo(b: &mut Brush, clip: Rect, c: Pos2, r: f32, light: Color32, alpha: f32) {
    if alpha <= 0.0 {
        return;
    }
    b.radial(
        clip,
        c,
        Vec2::splat(r),
        &[
            (0.0, with_alpha(light, alpha)),
            (1.0, with_alpha(light, 0.0)),
        ],
        20,
    );
}

/// The box the chassis and the cabinet stand in: the room's enamel behind everything.
pub fn case(b: &mut Brush, i: &Ink, body: Rect) {
    b.rect(b.snap_rect(body), Fill::V(i.p.case0, i.p.case1));
}

/// `Material::Hammered`: the enamel plate at screen `r`, its shadow, its fine flecks, a lit
/// top edge.
pub fn enamel(b: &mut Brush, m: &Map, i: &Ink, r: Rect) {
    let (k, p) = (m.k, &i.p);
    let round = 6.0 * k;
    b.rrect(
        r.translate(vec2(0.0, 2.0 * k)),
        round,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    b.rrect(
        r,
        round,
        Fill::Stops(&[(0.0, p.plate0), (0.6, p.plate1), (1.0, p.plate2)]),
    );
    textures::lay_rounded(b, r.shrink(k), round, Tile::Speck, p.fleck, i.flecks);
    b.rrect_stroke(r, round, k, p.edge);
    let lit = if p.light { 0.6 } else { 0.10 };
    b.hline(
        r.left() + round,
        r.right() - round,
        r.top() + k,
        0.8 * k,
        with_alpha(p.white, lit),
    );
}

/// `Display::Phosphor`: a dark window at screen `r` in its black bezel, warm inside.
pub fn window(b: &mut Brush, m: &Map, i: &Ink, r: Rect) {
    let (k, p) = (m.k, &i.p);
    let round = 6.0 * k;
    b.rrect(r.expand(3.0 * k), round + 2.0 * k, Fill::Solid(p.bezel));
    b.rrect_stroke(r.expand(3.0 * k), round + 2.0 * k, k, p.edge);
    b.rrect(r, round, Fill::Solid(p.win));
    let c = pos2(r.left() + r.width() * 0.45, r.top() + r.height() * 0.4);
    b.radial(
        r.shrink(2.0 * k),
        c,
        r.size() * 0.9,
        &[(0.0, p.win_hi), (1.0, with_alpha(p.win_hi, 0.0))],
        24,
    );
}

/// The well a value reads in, `w` × 21 points, centred at board `cx` from `y` down.
pub const WELL_H: f32 = 21.0;

/// A value in its well on the plate, the unit dimmer.
#[allow(clippy::too_many_arguments)]
pub fn vwell(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    i: &Ink,
    (cx, y): (f32, f32),
    w: f32,
    text: &str,
    dim: bool,
) {
    const SIZE: f32 = 12.5;
    let p = &i.p;
    let r = m.r(cx - w * 0.5, y, w, WELL_H);
    part::well(b, r, 2.0 * m.k, p.well, p.well_edge, p.white, m.k);
    let num = mono(SIZE, if dim { p.dim } else { p.ink });
    let unit = sans(11.0, p.dim);
    let at = (cx, y + WELL_H * 0.5 + SIZE * 0.36);
    reading(b, s, m, (&num, &unit), at, Align2::CENTER_CENTER, text);
}

/// The pilot lamp at board `(x, y)`: lit by `lit` (0: no amp, dark).
pub fn pilot(b: &mut Brush, m: &Map, i: &Ink, (x, y): (f32, f32), lit: f32) {
    let (k, p, c) = (m.k, &i.p, m.p(x, y));
    let r = 13.0 * k;
    if lit > 0.0 {
        let clip = Rect::from_center_size(c, Vec2::splat(48.0 * k));
        halo(b, clip, c, 22.0 * k, p.lamp_halo, 0.55 * lit);
    }
    let cold = |c: Color32, to: f32| mix(c, p.lamp_edge, to * (1.0 - lit));
    let light = c + vec2(-0.2, -0.3) * r;
    disc(
        b,
        c,
        r,
        light,
        1.3 * r,
        &[
            (0.0, cold(p.lamp0, 0.55)),
            (0.5, cold(p.lamp1, 0.7)),
            (1.0, cold(p.lamp2, 0.7)),
        ],
    );
    b.circle_stroke(c, r, k, p.lamp_edge);
}

/// An input jack at board `(x, y)`.
pub fn jack(b: &mut Brush, m: &Map, i: &Ink, (x, y): (f32, f32)) {
    let (k, p, c) = (m.k, &i.p, m.p(x, y));
    let r = 11.0 * k;
    disc(b, c, r, c, r, &[(0.0, p.jack0), (1.0, p.jack1)]);
    b.circle_stroke(c, r, k, p.jack_edge);
    b.circle(c, 5.0 * k, Fill::Solid(p.hole));
}

// ---- the knob --------------------------------------------------------------------------

/// `KnobShape::Skirted` at board `(cx, cy)`: a black skirt printed with its scale, a knurled
/// silver cap, a copper pointer; the value's copper arc from the default, the default's
/// notch. `idle` (nothing in this amp answers it) leaves the copper out.
#[allow(clippy::too_many_arguments)]
pub fn skirted(
    b: &mut Brush,
    m: &Map,
    i: &Ink,
    c: Pos2,
    r: f32,
    (v, default): (f32, f32),
    hot: bool,
    idle: bool,
) {
    let (k, p) = (m.k, &i.p);
    for n in 0..11 {
        let a = part::ang(n as f32 / 10.0);
        let big = n % 5 == 0;
        b.segment(
            part::at(c, (r + 4.0) * k, a),
            part::at(c, (r + if big { 9.0 } else { 6.5 }) * k, a),
            if big { 1.3 } else { 0.9 } * k,
            p.scale,
            false,
        );
    }
    if (v - default).abs() > 1e-3 {
        b.arc(
            c,
            (r + 2.4) * k,
            part::ang(v.min(default)),
            part::ang(v.max(default)),
            3.2 * k,
            if idle { p.scale } else { p.acc },
            true,
        );
    }
    if default > 1e-3 && default < 1.0 - 1e-3 {
        let a = part::ang(default);
        b.segment(
            part::at(c, (r + 3.5) * k, a),
            part::at(c, (r + 10.5) * k, a),
            2.0 * k,
            p.ink,
            false,
        );
    }
    let rr = r * k;
    part::round_shadow(b, c, rr, 2.5 * k, p.black, if p.light { 0.34 } else { 0.5 });
    b.circle(c, rr, Fill::V(mix(p.skirt, p.white, 0.18), p.skirt));
    let rim = mix(p.skirt, p.white, if hot { 0.7 } else { 0.42 });
    b.circle_stroke(c, rr - 0.6 * k, 1.3 * k, rim);
    let cr = rr * 0.62;
    let teeth = (r * 0.62 * 2.2) as usize;
    for n in 0..teeth {
        let a = std::f32::consts::TAU * n as f32 / teeth as f32;
        b.segment(
            part::at(c, cr - 1.8 * k, a),
            part::at(c, cr, a),
            0.8 * k,
            p.cap2,
            false,
        );
    }
    let face = cr - 1.6 * k;
    let light = c + vec2(-0.24, -0.4) * face;
    let (c0, c1, c2) = (p.cap0, p.cap1, p.cap2);
    disc(
        b,
        c,
        face,
        light,
        1.7 * face,
        &[(0.0, c0), (0.6, c1), (1.0, c2)],
    );
    let a = part::ang(v);
    let index = if idle {
        p.skirt
    } else if p.light {
        p.acc
    } else {
        p.copper
    };
    b.segment(
        part::at(c, cr * 0.2, a),
        part::at(c, rr - 1.5 * k, a),
        (r * 0.1).max(2.2) * k,
        index,
        true,
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::color::contrast;

    /// The names, their dim ones, the scales and the value's arc on the enamel, each against
    /// the plate's worst pixel in the three rooms — not against its average: a covering too
    /// rough passes that and still hides the names.
    #[test]
    fn everything_on_the_enamel_reads_on_its_worst_pixel() {
        let [slate, night, paper] = &ARCA_ROOMS;
        for (room, mut p) in [
            ("Slate", ArcaPal::between(slate, slate, 0.0, false)),
            ("Night", ArcaPal::between(night, night, 0.0, false)),
            ("Paper", ArcaPal::between(paper, paper, 0.0, true)),
        ] {
            let k = flecks(&p);
            read_on_flecks(&mut p, k);
            let on = enamel_tones(&p, k);
            for (what, ink, need) in [
                ("a name", p.label, 4.5),
                ("a dim name", p.dim, 4.5),
                ("the scale", p.scale, 4.5),
                ("the arc", p.acc, 3.0),
            ] {
                let worst = on
                    .iter()
                    .map(|g| contrast(ink, *g))
                    .fold(f32::MAX, f32::min);
                assert!(worst >= need, "{room}, {what}: {worst:.2}");
            }
        }
    }
}
