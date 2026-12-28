//! The console's materials and parts (round 51, seventh batch; the board
//! `docs/round51/faces7/vinculum-A.png`): the inks of its three colourways, the rack and
//! the faceplate, the hex screws, the windows' bevel, the jewel lamps, the skirted knobs
//! with their scales, the stepped knobs' engraved positions, the wells and the engraving.
//! Vectors at the board's scale; nothing here moves by itself.

use super::super::board::{self as bd, Map, Words};
use super::art;
use crate::kit::board as part;
use crate::kit::color::{ensure_contrast_all, mix, with_alpha};
use crate::kit::skin::boards::{VinculumInk, VinculumPal, VINCULUM_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Vec2};

/// The faceplate on the board: x, y, width, height.
pub const PLATE: (f32, f32, f32, f32) = (18.0, 44.0, 1304.0, 828.0);

/// The finish of the plate: what its grain is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Finish {
    /// Charcoal anodised (Console).
    Anodised,
    /// Cream enamel (Broadcast).
    Enamel,
    /// Brushed stainless (Steel).
    Brushed,
}

/// The console's inks: the board's in the room's palette, dressed by the colourway.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Ink {
    pub p: VinculumInk,
    pub finish: Finish,
    /// A light plate: its engraving dark, its knobs' notches dark.
    pub pale: bool,
    /// The dim words inside a dark well and on the meters' bands (the plate's own dim ink
    /// is dark on a light plate).
    pub well_dim: Color32,
    /// The meters' names on their dark bands.
    pub band_ink: Color32,
    /// The arc of a knob's value on the plate.
    pub arc: Color32,
    /// The screen's second trace, the input behind the output.
    pub behind: Color32,
}

impl Ink {
    /// The inks for the unit's skin `s` in the theme as installed.
    pub fn of(s: &Style) -> Ink {
        let mut p = VinculumPal::pick(&VINCULUM_ROOMS, &crate::kit::tokens::current());
        let finish = match s.skin.key {
            "fx.vinculum.broadcast" => Finish::Enamel,
            "fx.vinculum.steel" => Finish::Brushed,
            _ => Finish::Anodised,
        };
        let (well_dim, band_ink) = (p.leg_dim, p.legend);
        if finish == Finish::Anodised {
            return Ink {
                p,
                finish,
                pale: false,
                well_dim,
                band_ink,
                arc: p.acc,
                behind: behind(&p),
            };
        }
        let c = art::c;
        let plate = art::plate(s);
        let knob = art::knob_of(s);
        // The plate and its engraving.
        (p.face_top, p.face) = (c(plate.top), c(plate.face));
        p.face_foot = mix(c(plate.face), c(plate.foot), 0.45);
        (p.grain, p.f_edge) = (c(plate.grain), mix(c(plate.foot), c(plate.cut), 0.35));
        let grounds = [p.face_top, p.face, p.face_foot, mix(p.face, p.grain, 0.3)];
        p.legend = ensure_contrast_all(c(plate.legend), &grounds, 7.0);
        p.leg_dim = ensure_contrast_all(mix(p.legend, p.face, 0.18), &grounds, 4.8);
        // The lamp's hue: the meters' cards, the screen's trace; the reduction's second.
        let lamp = s.skin.accent_in(true).unwrap_or(p.yel);
        let second = s.skin.accent2_in(true).unwrap_or(p.red);
        p.vfd = mix(p.black, lamp, 0.07);
        p.vfd_hi = mix(p.black, lamp, 0.13);
        p.vfd_grid = mix(p.black, lamp, 0.24);
        let glass = [p.vfd, p.vfd_hi, p.vfd_grid];
        p.yel = ensure_contrast_all(lamp, &glass, 6.0);
        p.red = ensure_contrast_all(second, &glass, 4.8);
        p.vfd_ink = ensure_contrast_all(mix(lamp, p.white, 0.6), &glass, 8.0);
        p.vfd_dim = ensure_contrast_all(mix(lamp, p.vfd, 0.12), &glass, 5.0);
        p.vu_face = mix(c(crate::kit::skin::racks::CARD), lamp, 0.24);
        p.vu_lit = mix(p.vu_face, p.white, 0.55);
        p.vu_red_t = ensure_contrast_all(p.vu_red_t, &[p.vu_face, p.vu_lit], 4.8);
        // The knobs.
        p.skirt = c(knob.body);
        (p.cap0, p.cap2) = (
            mix(c(knob.cap_top), p.white, 0.3),
            mix(c(knob.cap_foot), p.black, 0.15),
        );
        p.cap1 = mix(c(knob.cap_top), c(knob.cap_foot), 0.35);
        p.rim = c(knob.body_light);
        p.index = c(knob.pointer);
        let arc = s.skin.accent_in(false).unwrap_or(lamp);
        Ink {
            p,
            finish,
            pale: true,
            well_dim,
            band_ink,
            arc: ensure_contrast_all(arc, &grounds, 3.2),
            behind: behind(&p),
        }
    }
}

/// The input's ink on the screen: the fluorescence nearly out and without its hue, still
/// 3.4:1 against the glass, so the output in front of it reads first.
fn behind(p: &VinculumInk) -> Color32 {
    let glass = [p.vfd, p.vfd_hi, p.vfd_grid];
    ensure_contrast_all(mix(p.vfd_ink, p.vfd, 0.62), &glass, 3.4)
}

// ---- words -----------------------------------------------------------------------------

/// Engraved words: condensed capitals, `track` ems apart (the skin's lettering).
pub fn engraved(size: f32, color: Color32, track: f32) -> Words {
    let mut w = Words::new(size, color).caps(size * track);
    w.face = Some((Weight::SemiBold, true));
    w
}

/// The board's mono in its regular weight (the meters' numbers).
pub fn printed(size: f32, color: Color32) -> Words {
    let mut w = Words::new(size, color).mono();
    w.size = size;
    w
}

/// The board's mono (500).
pub fn mono(size: f32, color: Color32) -> Words {
    let mut w = Words::new(size, color).mono_strong();
    w.size = size;
    w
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

/// `src` in `w` on the baseline at board `(x, y)`, in a box as wide as it is.
pub fn put(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    w: &Words,
    at: (f32, f32),
    align: Align2,
    src: Src<'_>,
) -> Rect {
    w.put(b, s, m, at, 420.0, align, src)
}

/// A section's engraved name with a rule to its end at `x + w` (`Plate::Legend`).
pub fn title(b: &mut Brush, s: &Style, m: &Map, i: &Ink, (x, y): (f32, f32), w: f32, key: &str) {
    let words = engraved(12.0, i.p.legend, 0.12);
    put(b, s, m, &words, (x, y), Align2::LEFT_CENTER, Src::Key(key));
    let x0 = x + text_w(&b.ctx().clone(), s, m, &words, Src::Key(key)) + 8.0;
    if x0 < x + w {
        b.hline(
            m.p(x0, 0.0).x,
            m.p(x + w, 0.0).x,
            m.p(0.0, y - 4.0).y,
            0.8 * m.k,
            with_alpha(i.p.f_edge, 0.6),
        );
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

/// The rack round the unit: the theme's case, the rails with their square holes.
pub fn rack(b: &mut Brush, m: &Map, i: &Ink, body: Rect) {
    let p = &i.p;
    b.rect(b.snap_rect(body), Fill::V(p.case0, p.case1));
    for x in [0.0, 1322.0] {
        // The rails run the body's whole height (a window taller than the board).
        let r = m.r(x, 38.0, 18.0, 838.0);
        b.rect(
            Rect::from_min_max(pos2(r.left(), body.top()), pos2(r.right(), body.bottom())),
            Fill::Solid(p.rail),
        );
        for n in 0..19 {
            b.rrect(
                m.r(x + 5.0, 60.0 + 44.0 * n as f32, 8.0, 8.0),
                m.k,
                Fill::Solid(p.hole),
            );
        }
    }
}

/// The faceplate: its shadow, its sheet in the colourway's finish, a lit top edge, its
/// ears' slots with their hex screws.
pub fn faceplate(b: &mut Brush, m: &Map, i: &Ink) {
    let (k, p) = (m.k, &i.p);
    let (x, y, w, h) = PLATE;
    b.rrect(
        m.r(x, y + 3.0, w, h),
        4.0 * k,
        Fill::Solid(with_alpha(p.black, 0.55)),
    );
    let r = m.r(x, y, w, h);
    b.rrect(
        r,
        4.0 * k,
        Fill::Stops(&[
            (0.0, p.face_top),
            (0.08, p.face),
            (0.92, p.face),
            (1.0, p.face_foot),
        ]),
    );
    let (lines, col, lo, hi) = match i.finish {
        Finish::Anodised => (160u32, p.grain, 0.02, 0.03),
        Finish::Brushed => (420, p.grain, 0.05, 0.10),
        Finish::Enamel => (0, p.grain, 0.0, 0.0),
    };
    for n in 0..lines {
        let yy = y + 4.0 + art::hash(n) * (h - 8.0);
        let a = lo + hi * art::hash(n + 700);
        b.hline(
            r.left() + 4.0 * k,
            r.right() - 4.0 * k,
            m.p(0.0, yy).y,
            0.5 * k,
            with_alpha(col, a),
        );
    }
    if i.finish == Finish::Enamel {
        // A broad soft sheen across the enamel's upper third.
        b.radial(
            r.shrink(2.0 * k),
            m.p(x + w * 0.32, y + h * 0.05),
            vec2(w * 0.55, h * 0.34) * k,
            &[
                (0.0, with_alpha(p.grain, 0.4)),
                (1.0, with_alpha(p.grain, 0.0)),
            ],
            12,
        );
    }
    let lip = if i.pale { p.grain } else { p.f_edge };
    b.hline(
        r.left() + 4.0 * k,
        r.right() - 4.0 * k,
        m.p(0.0, y + 1.0).y,
        k,
        with_alpha(lip, if i.pale { 0.9 } else { 0.5 }),
    );
    for ex in [x + 14.0, x + w - 14.0] {
        for ey in [y + 120.0, y + h - 120.0] {
            b.rrect(
                m.r(ex - 6.0, ey - 12.0, 12.0, 24.0),
                6.0 * k,
                Fill::Solid(p.cut),
            );
            hexscrew(b, m, i, (ex, ey));
        }
    }
}

/// A button-head hex screw on its nylon washer.
fn hexscrew(b: &mut Brush, m: &Map, i: &Ink, (x, y): (f32, f32)) {
    let (k, p, c) = (m.k, &i.p, m.p(x, y));
    let r = 7.0 * k;
    b.circle(c, 9.0 * k, Fill::Solid(p.washer));
    let light = c + vec2(-0.3, -0.4) * r;
    disc(b, c, r, light, 1.5 * r, &[(0.0, p.screw0), (1.0, p.screw1)]);
    let hex: [Pos2; 6] = std::array::from_fn(|n| {
        let a = std::f32::consts::FRAC_PI_6 + n as f32 * std::f32::consts::FRAC_PI_3;
        part::at(c, r * 0.42, a)
    });
    b.polygon(&hex, p.socket);
}

/// A window cut into the plate round board `(x, y, w, h)`: its bevel and its dark lip.
pub fn window(b: &mut Brush, m: &Map, i: &Ink, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    b.rrect(
        m.r(x - 4.0, y - 4.0, w + 8.0, h + 8.0),
        9.0 * k,
        Fill::V(i.p.bevel0, i.p.bevel1),
    );
    b.rrect(
        m.r(x - 1.0, y - 1.0, w + 2.0, h + 2.0),
        7.0 * k,
        Fill::Solid(mix(i.p.bevel0, i.p.black, 0.3)),
    );
}

/// A faceted jewel lamp in its bezel at screen `c`, lit or dark, in `hue`.
pub fn jewel(b: &mut Brush, m: &Map, i: &Ink, c: Pos2, on: bool, hue: Color32) {
    let (k, p) = (m.k, &i.p);
    disc(
        b,
        c,
        11.0 * k,
        c,
        11.0 * k,
        &[(0.0, p.bezel0), (1.0, p.bezel1)],
    );
    b.circle_stroke(c, 11.0 * k, 0.8 * k, p.black);
    if on {
        let mut halo = |r: f32, a: f32| {
            b.radial(
                Rect::from_center_size(c, Vec2::splat(2.0 * r + 2.0)),
                c,
                Vec2::splat(r),
                &[(0.0, with_alpha(hue, a)), (1.0, with_alpha(hue, 0.0))],
                12,
            );
        };
        if p.glow > 0.0 {
            halo(19.0 * k, 0.36);
        }
        halo(14.0 * k, 0.35);
    }
    let r = 7.5 * k;
    let light = c + vec2(-0.2, -0.3) * r;
    let stops = if on {
        [(0.0, p.white), (0.45, hue), (1.0, mix(hue, p.black, 0.35))]
    } else {
        [
            (0.0, mix(hue, p.white, 0.15)),
            (0.5, mix(hue, p.black, 0.35)),
            (1.0, mix(hue, p.black, 0.75)),
        ]
    };
    disc(b, c, r, light, 1.2 * r, &stops);
    for n in 0..6 {
        b.segment(
            c,
            part::at(c, 7.0 * k, n as f32 * std::f32::consts::FRAC_PI_3),
            0.5 * k,
            with_alpha(p.white, 0.25),
            false,
        );
    }
}

// ---- knobs -----------------------------------------------------------------------------

/// A knob's shadow on the plate, under its arc and its marks.
pub fn shadow(b: &mut Brush, m: &Map, i: &Ink, c: Pos2, r: f32) {
    let a = if i.pale { 0.36 } else { 0.5 };
    part::round_shadow(b, c, r * m.k, 2.6 * m.k, i.p.black, a);
}

/// `KnobShape::Skirted` at screen `c`, `r` board points: a dark knurled skirt with a lit rim
/// under a turned cap, its index at angle `a`.
pub fn skirted(b: &mut Brush, m: &Map, i: &Ink, c: Pos2, r: f32, a: f32, hot: bool) {
    let (k, p) = (m.k, &i.p);
    let rr = r * k;
    b.circle(
        c,
        rr,
        Fill::V(mix(p.skirt, p.white, 0.18), mix(p.skirt, p.black, 0.4)),
    );
    let n = (r * 1.6) as usize;
    let knurl = with_alpha(mix(p.skirt, p.white, 0.14), 0.8);
    for j in 0..n {
        let q = std::f32::consts::TAU * j as f32 / n as f32;
        b.segment(
            part::at(c, rr * 0.78, q),
            part::at(c, rr - 0.8 * k, q),
            0.7 * k,
            knurl,
            false,
        );
    }
    let rim = if hot {
        mix(p.rim, p.white, 0.55)
    } else {
        p.rim
    };
    b.circle_stroke(c, rr - 0.6 * k, 1.3 * k, rim);
    let cr = rr * 0.66;
    b.circle(c, cr + 0.8 * k, Fill::Solid(with_alpha(p.black, 0.45)));
    let light = c + vec2(-0.24, -0.4) * cr;
    disc(
        b,
        c,
        cr,
        light,
        1.7 * cr,
        &[(0.0, p.cap0), (0.55, p.cap1), (1.0, p.cap2)],
    );
    // The cap's fine turning.
    let n = (r * 0.66 * 1.2) as usize;
    for j in 0..n {
        let q = std::f32::consts::TAU * j as f32 / n as f32;
        b.segment(
            part::at(c, cr * 0.25, q),
            part::at(c, cr * 0.9, q),
            0.4 * k,
            with_alpha(p.white, 0.18),
            false,
        );
    }
    b.segment(
        part::at(c, cr * 0.1, a),
        part::at(c, rr - 1.5 * k, a),
        (r * 0.08).max(2.0) * k,
        p.index,
        false,
    );
}

/// A continuous knob's value arc from its default, and the default's notch where it lies
/// inside the travel.
pub fn value_arc(b: &mut Brush, m: &Map, i: &Ink, c: Pos2, r: f32, v: f32, default: f32) {
    let k = m.k;
    if (v - default).abs() > 1e-3 {
        b.arc(
            c,
            (r + 3.0) * k,
            part::ang(v.min(default)),
            part::ang(v.max(default)),
            3.0 * k,
            i.arc,
            true,
        );
    }
    if default > 1e-3 && default < 1.0 - 1e-3 {
        let q = part::ang(default);
        b.segment(
            part::at(c, (r + 4.0) * k, q),
            part::at(c, (r + 10.0) * k, q),
            2.0 * k,
            i.p.legend,
            false,
        );
    }
}

/// A printed scale round a continuous knob: a fine mark every `step` of its range, a long
/// one with its number at each of `numbers` (each at the position its value has).
#[derive(Copy, Clone, Debug)]
pub struct Scale {
    pub min: f32,
    pub max: f32,
    pub step: f32,
    pub numbers: &'static [(f32, &'static str)],
}

/// Paint `sc` round the knob at board `(cx, cy)`, radius `r`.
pub fn scale(b: &mut Brush, s: &Style, m: &Map, i: &Ink, (cx, cy): (f32, f32), r: f32, sc: &Scale) {
    let (k, c, dim) = (m.k, m.p(cx, cy), i.p.leg_dim);
    let at = |v: f32| part::ang((v - sc.min) / (sc.max - sc.min));
    let n = ((sc.max - sc.min) / sc.step).floor() as usize;
    for j in 0..=n {
        let v = sc.min + j as f32 * sc.step;
        if sc
            .numbers
            .iter()
            .any(|(q, _)| (q - v).abs() < 0.1 * sc.step)
        {
            continue;
        }
        let a = at(v);
        b.segment(
            part::at(c, (r + 5.0) * k, a),
            part::at(c, (r + 7.5) * k, a),
            0.8 * k,
            dim,
            false,
        );
    }
    let words = mono(11.0, dim);
    let ctx = b.ctx().clone();
    for (v, lab) in sc.numbers {
        let a = at(*v);
        b.segment(
            part::at(c, (r + 5.0) * k, a),
            part::at(c, (r + 10.0) * k, a),
            1.1 * k,
            dim,
            false,
        );
        let half = text_w(&ctx, s, m, &words, Src::Str(lab)) * 0.5;
        let d = r + 15.0 + half * a.cos().abs() + 3.0 * a.sin().abs();
        let (x, y) = (cx + d * a.cos(), cy + d * a.sin());
        put(
            b,
            s,
            m,
            &words,
            (x, y + 11.0 * 0.36),
            Align2::CENTER_CENTER,
            Src::Str(lab),
        );
    }
}

/// The angle of position `j` of a stepped knob's `n`, spread over `spread` degrees, up at
/// its middle.
pub fn step_angle(j: usize, n: usize, spread: f32) -> f32 {
    (-90.0 - spread * 0.5 + spread * j as f32 / (n.max(2) - 1) as f32).to_radians()
}

/// Where position `j`'s engraved word is centred (board), `half` its half width. A long
/// word under the knob's middle («AUTOMÁTICA») stands beside its mark, not further down:
/// as low as a short one, so it keeps clear of the control's name under it.
pub fn step_word((cx, cy): (f32, f32), r: f32, a: f32, half: f32) -> (f32, f32) {
    let d = r + 14.0 + half * a.cos().abs() + 4.0 * a.sin().abs();
    let low = (r + 14.0) * a.sin() + 7.0;
    if d * a.sin() <= low {
        return (cx + d * a.cos(), cy + d * a.sin());
    }
    let out = (d * a.cos().abs()).max((r + 14.0) * a.cos().abs() - 2.0 + half);
    (cx + out.copysign(a.cos()), cy + low)
}

// ---- wells -----------------------------------------------------------------------------

/// A value in its well, centred at board `cx` from `y` down, at least `w` wide (it grows to
/// its words): the number in the mono and, dimmer and a little apart, its unit. `whole`
/// keeps the text in one piece. The well's rect on screen.
#[allow(clippy::too_many_arguments)]
pub fn vwell(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    i: &Ink,
    (cx, y): (f32, f32),
    w: f32,
    text: Src<'_>,
    whole: bool,
) -> Rect {
    const H: f32 = 22.0;
    const SIZE: f32 = 12.5;
    /// Between the number and its unit.
    const UNIT_GAP: f32 = 3.5;
    let ctx = b.ctx().clone();
    let (nw, uw) = (mono(SIZE, i.p.value), Words::new(11.0, i.well_dim));
    let (num, unit) = match text {
        Src::Str(t) if !whole => {
            let (n, u) = bd::split(t);
            (Src::Str(n), u)
        }
        t => (t, ""),
    };
    let a = text_w(&ctx, s, m, &nw, num);
    let z = if unit.is_empty() {
        0.0
    } else {
        text_w(&ctx, s, m, &uw, Src::Str(unit)) + UNIT_GAP
    };
    let w = w.max(a + z + 18.0);
    let r = m.r(cx - w * 0.5, y, w, H);
    well(b, m, i, r);
    let base = y + H * 0.5 + SIZE * 0.36;
    let x0 = cx - (a + z) * 0.5;
    put(b, s, m, &nw, (x0, base), Align2::LEFT_CENTER, num);
    if !unit.is_empty() {
        put(
            b,
            s,
            m,
            &uw,
            (x0 + a + UNIT_GAP, base),
            Align2::LEFT_CENTER,
            Src::Str(unit),
        );
    }
    r
}

/// A sunken well at screen `r`.
pub fn well(b: &mut Brush, m: &Map, i: &Ink, r: Rect) {
    part::well(b, r, 3.0 * m.k, i.p.well, i.p.well_edge, i.p.white, m.k);
}
