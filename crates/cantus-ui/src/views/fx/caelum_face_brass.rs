//! The brass of Caelum's astrolabe face (round 51; the approved board
//! `docs/round51/faces7/caelum-A.png`): the astrolabe the shimmer's two voices are read and
//! set on, and the eight glass tubes the decay glows in.
//!
//! **The astrolabe.** The limb is engraved with the twelve semitones, the plate with a ring
//! for each octave (−36 the inmost, +36 the outmost): a voice's angle is its note in the
//! octave, its ring the octave. The alidade is the first voice, the fine needle the second
//! (dim while its level is at 0). The rings are named along whichever quarter of the dial
//! the hands leave free, so no hand ever lies under a name.
//!
//! **The tubes** glow to the decay the tank achieves in each octave: the DSP's own design
//! worked out from the settings (`TankDesign::achieved_t60`), true with the song stopped.

use super::super::board::{Map, Words};
use super::super::frame::tr;
use super::art::{self, Signed};
use super::astro::{Dial, Hand};
use super::desk;
use super::paint::{self, caps, disc, mono, mono_semibold, sans, text_w};
use super::tail::Tank;
use crate::kit::board as part;
use crate::kit::color::{luminance, mix, with_alpha};
use crate::kit::skin::boards::CaelumInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use cantus_core::EffectSpec;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Vec2};
use std::fmt::Write as _;

/// The astrolabe's centre and radius on the board.
pub const ASTRO: (f32, f32, f32) = (270.0, 270.0, 166.0);

/// The astrolabe on screen.
pub fn dial(m: &Map) -> Dial {
    Dial {
        c: m.p(ASTRO.0, ASTRO.1),
        rad: m.s(ASTRO.2),
        rings: true,
    }
}

/// The colour of a line cut in the metal: its shadow, or what the engraving holds where
/// that is the lighter (Aurora's verdigris).
fn cut(p: &CaelumInk) -> Color32 {
    if luminance(p.brass_ink) > luminance(p.brass1) {
        mix(p.brass_ink, p.disc1, 0.35)
    } else {
        p.disc_edge
    }
}

/// The instrument whole: the mater, the rete, the voices' hands, the rings' names, the
/// voices' stones. `hot`: the hand held or pointed at.
pub fn astrolabe(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CaelumInk,
    spec: &EffectSpec,
    hot: Option<Hand>,
) {
    let d = dial(m);
    let k = m.k;
    let (c, rad) = (d.c, d.rad);
    let line = cut(p);
    throne(b, m, p, c, rad);
    // The mater hangs off the card.
    let (shade, alpha) = paint::cast(p, 0.42);
    part::round_shadow(b, c + vec2(0.0, k), rad, 4.0 * k, shade, alpha);
    disc(
        b,
        c,
        rad,
        (0.5, 0.5, 0.5),
        &[(0.0, p.brass0), (0.88, p.limb), (1.0, p.limb_foot)],
    );
    // Turned on a lathe: fine rings the light catches.
    for i in 0..9u32 {
        let r = rad * (0.835 + 0.15 * art::hash(i + 300));
        b.circle_stroke(c, r, 0.6 * k, with_alpha(p.brass_lit, 0.16));
    }
    b.circle_stroke(c, rad, 1.2 * k, p.brass_edge);
    disc(
        b,
        c,
        rad * 0.82,
        (0.45, 0.4, 0.8),
        &[(0.0, p.disc0), (1.0, p.disc1)],
    );
    for i in 0..12u32 {
        let r = rad * 0.8 * (0.1 + 0.88 * art::hash(i + 340));
        b.circle_stroke(c, r, 0.6 * k, with_alpha(p.brass_lit, 0.10));
    }
    b.circle_stroke(c, rad * 0.82, k, p.disc_edge);
    if p.glow > 0.0 {
        b.circle(c, rad, Fill::Solid(with_alpha(p.black, 0.06 * p.glow)));
    }
    // The limb: a long tick a semitone, four short ones between, the twelve numbered.
    for i in 0..60 {
        let st = i as f32 / 5.0;
        let (to, w) = if i % 5 == 0 { (0.86, 1.4) } else { (0.84, 0.8) };
        b.segment(
            d.at(st, rad * 0.82),
            d.at(st, rad * to),
            w * k,
            p.brass_ink,
            false,
        );
    }
    let numerals = sans(12.0, p.brass_ink).weight(Weight::SemiBold);
    const NAMES: [&str; 12] = ["0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "10", "11"];
    for (i, name) in NAMES.iter().enumerate() {
        centred(
            b,
            s,
            m,
            &numerals,
            d.at(i as f32, rad * 0.92),
            Src::Str(name),
        );
    }
    // A ring for each octave, the unison's the stronger.
    for st in (-36..=36).step_by(12) {
        let w = if st == 0 { 1.6 } else { 1.1 };
        b.circle_stroke(c, d.ring(st as f32), w * k, with_alpha(line, 0.85));
    }
    rete(b, m, p, &d);
    hands(b, m, p, &d, spec, hot);
    ring_names(b, s, m, p, &d, spec, line);
    stones(b, m, p, &d, spec, hot);
    b.circle(c, 6.0 * k, Fill::V(p.brass_lit, p.brass0));
    b.circle_stroke(c, 6.0 * k, k, p.brass_edge);
}

/// Words centred on a screen point.
fn centred(b: &mut Brush, s: &Style, m: &Map, w: &Words, at: Pos2, src: Src<'_>) {
    let r = Rect::from_center_size(at, vec2(60.0, 20.0) * m.k);
    w.put_in(b, s, m.tk, r, egui::Align::Center, src);
}

/// The throne over the dial and the ring it hangs by.
fn throne(b: &mut Brush, m: &Map, p: &CaelumInk, c: Pos2, rad: f32) {
    let k = m.k;
    let ring = pos2(c.x, c.y - rad - 14.0 * k);
    b.circle_stroke(ring, 9.0 * k, 3.6 * k, p.brass_edge);
    b.circle_stroke(ring, 9.0 * k, 2.6 * k, p.brass1);
    b.arc(ring, 9.4 * k, -2.6, -0.6, 0.9 * k, p.brass_lit, true);
    // Its arch, lit from the top.
    let (top, foot) = (c.y - rad - 6.0 * k, c.y - rad + 6.0 * k);
    const N: usize = 20;
    let arch: [Pos2; N + 1] = std::array::from_fn(|i| {
        let t = i as f32 / N as f32;
        let u = 1.0 - t;
        pos2(
            c.x + (2.0 * t - 1.0) * 30.0 * k,
            foot - 2.0 * t * u * 24.0 * k,
        )
    });
    let lit = |q: Pos2| {
        mix(
            p.brass0,
            p.brass2,
            ((q.y - top) / (foot - top)).clamp(0.0, 1.0),
        )
    };
    for w in arch.windows(2) {
        let (a, z) = (w[0], w[1]);
        let (fa, fz) = (pos2(a.x, foot), pos2(z.x, foot));
        b.shaded_tri([a, z, fz], [lit(a), lit(z), lit(fz)]);
        b.shaded_tri([a, fz, fa], [lit(a), lit(fz), lit(fa)]);
    }
    b.polyline(&arch, k, p.brass_edge);
}

/// The rete's open work: the ecliptic, an offset ring, and its star pointers.
fn rete(b: &mut Brush, m: &Map, p: &CaelumInk, d: &Dial) {
    let k = m.k;
    let c = d.c - vec2(0.0, d.rad * 0.17);
    let r = d.rad * 0.5;
    b.circle_stroke(
        c + vec2(0.0, 1.2 * k),
        r,
        2.6 * k,
        with_alpha(p.black, 0.25),
    );
    b.circle_stroke(c, r, 2.4 * k, with_alpha(p.brass_line, 0.8));
    b.circle_stroke(c, r, 1.1 * k, with_alpha(p.rete, 0.95));
    for (i, deg) in [-150.0f32, -100.0, -20.0, 35.0, 80.0, 140.0, 200.0]
        .into_iter()
        .enumerate()
    {
        let dir = Vec2::angled(deg.to_radians());
        let n = vec2(-dir.y, dir.x) * 3.2 * k;
        let root = c + dir * r;
        let tip = c + dir * (r * if i % 2 == 1 { 1.22 } else { 0.78 });
        let flame = [root + n, tip, root - n];
        b.shaded_tri(flame, [p.rete; 3]);
        for i in 0..3 {
            b.segment(flame[i], flame[(i + 1) % 3], 0.8 * k, p.brass_line, true);
        }
    }
}

/// The voices' hands: the alidade, a broad rule through the centre, its ends round, to
/// the first voice; the fine needle to the second, dim while it is not heard.
fn hands(b: &mut Brush, m: &Map, p: &CaelumInk, d: &Dial, spec: &EffectSpec, hot: Option<Hand>) {
    let k = m.k;
    let reach = d.rad * 0.78;
    let drop = vec2(0.0, 1.6 * k);
    let shade = with_alpha(p.black, 0.30);
    let a = d.at(spec.get("pa"), reach);
    let tail = d.c - (a - d.c);
    b.segment(tail + drop, a + drop, 7.0 * k, shade, false);
    b.segment(tail, a, 7.0 * k, p.brass_line, true);
    let rule = if hot == Some(Hand::First) {
        mix(p.rule, p.brass_lit, 0.6)
    } else {
        p.rule
    };
    b.segment(tail, a, 4.5 * k, rule, true);
    let z = d.at(spec.get("pb"), reach);
    b.segment(d.c + drop, z + drop, 2.2 * k, shade, false);
    b.segment(d.c, z, 2.4 * k, p.brass_line, false);
    let ink = if hot == Some(Hand::Second) {
        mix(p.orchid, p.white, 0.3)
    } else {
        needle(p, spec)
    };
    b.segment(d.c, z, 1.4 * k, ink, false);
}

/// The second voice's light: full while it is heard, sunk into the brass at level 0.
fn needle(p: &CaelumInk, spec: &EffectSpec) -> Color32 {
    let heard = spec.get("pblvl").clamp(0.0, 1.0).sqrt();
    mix(mix(p.orchid, p.disc_edge, 0.55), p.orchid, heard)
}

/// Each octave ring named on a plate of lighter brass, along the quarter of the dial the
/// hands leave the most room in (the 3 first): one side of the ray and the other in turn.
fn ring_names(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CaelumInk,
    d: &Dial,
    spec: &EffectSpec,
    line: Color32,
) {
    let k = m.k;
    let words = mono_semibold(11.0, p.brass_ink);
    let ctx = b.ctx().clone();
    let ray = free_ray(spec.get("pa"), spec.get("pb"));
    let mut lab = String::new();
    for (i, st) in (-36..=36).step_by(12).enumerate() {
        lab.clear();
        let _ = write!(lab, "{}", Signed(st as f32));
        let w = text_w(&ctx, s, m, &words, Src::Str(&lab)) + 7.0;
        let side = if i % 2 == 0 { -9.0 } else { 9.0 };
        let on = d.at(ray, d.ring(st as f32));
        // Beside the ray across it; up and down it the names are short enough to stand on it.
        let at = if ray == 3.0 || ray == 9.0 {
            on + vec2(0.0, side * k)
        } else {
            on
        };
        let r = Rect::from_center_size(at, vec2(w, 15.0) * k);
        b.rrect(r, 3.0 * k, Fill::Solid(p.cartouche));
        b.rrect_stroke(r, 3.0 * k, 0.6 * k, line);
        // The figures stand low in their line: lifted to the plate's middle.
        let mid = at - vec2(0.0, 0.7 * k);
        centred(b, s, m, &words, mid, Src::Str(&lab));
    }
}

/// The ray (3, 9, 6 or 0 on the limb) furthest from every hand: the alidade's two ends and
/// the needle.
pub fn free_ray(pa: f32, pb: f32) -> f32 {
    let from = |ray: f32, hand: f32| {
        let x = (ray - hand).rem_euclid(12.0);
        x.min(12.0 - x)
    };
    let mut best = (f32::MIN, 3.0);
    for ray in [3.0f32, 9.0, 6.0, 0.0] {
        let room = from(ray, pa).min(from(ray, pa + 6.0)).min(from(ray, pb));
        if room > best.0 + 0.01 {
            best = (room, ray);
        }
    }
    best.1
}

/// The voices' stones on their rings: the first's lit by the shimmer, the second's by its
/// level.
fn stones(b: &mut Brush, m: &Map, p: &CaelumInk, d: &Dial, spec: &EffectSpec, hot: Option<Hand>) {
    let k = m.k;
    let shim = spec.get("shim") > 0.0;
    let heard = if shim {
        spec.get("pblvl").clamp(0.0, 1.0).sqrt()
    } else {
        0.0
    };
    let first = if shim { 1.0 } else { 0.35 };
    let at = d.on_spiral(spec.get("pa"));
    halo(b, at, 22.0 * k, p.peri, 0.45 * first);
    b.circle(at, 9.0 * k, Fill::Solid(p.jewel));
    let rim = if hot == Some(Hand::First) { 2.4 } else { 1.6 };
    b.circle_stroke(at, 9.0 * k, rim * k, p.jewel_rim);
    b.circle(at, 5.0 * k, Fill::Solid(mix(p.jewel, p.peri_hi, first)));
    let at = d.on_spiral(spec.get("pb"));
    halo(b, at, 18.0 * k, p.orchid, 0.45 * heard);
    b.circle(at, 7.5 * k, Fill::Solid(p.jewel2));
    let rim = if hot == Some(Hand::Second) { 2.2 } else { 1.4 };
    b.circle_stroke(at, 7.5 * k, rim * k, p.orchid);
    b.circle(
        at,
        3.5 * k,
        Fill::Solid(mix(p.jewel2, p.orchid, 0.45 + 0.55 * heard)),
    );
}

fn halo(b: &mut Brush, at: Pos2, r: f32, c: Color32, a: f32) {
    if a <= 0.01 {
        return;
    }
    b.radial(
        Rect::from_center_size(at, Vec2::splat(2.0 * r)),
        at,
        Vec2::splat(r),
        &[(0.0, with_alpha(c, a)), (1.0, with_alpha(c, 0.0))],
        10,
    );
}

/// The voices in words under the instrument: the first in the accent, the second after it
/// with its level.
pub fn caption(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CaelumInk,
    spec: &EffectSpec,
    buf: &mut String,
) {
    buf.clear();
    let _ = write!(
        buf,
        "{} {} st",
        tr("caelum.l.first"),
        Signed(spec.get("pa"))
    );
    let cut = buf.len();
    let _ = write!(
        buf,
        "{} {} st, {} {:.0} %",
        tr("caelum.l.second"),
        Signed(spec.get("pb")),
        tr("face.caelum.level"),
        100.0 * spec.get("pblvl")
    );
    let (one, two) = buf.split_at(cut);
    let ink = if p.light { p.voice_paper } else { p.acc };
    let (first, second) = (Words::new(12.0, ink).strong(), sans(12.0, p.label));
    let ctx = b.ctx().clone();
    let wide = |w: &Words, t: &str| text_w(&ctx, s, m, w, Src::Str(t));
    // The dot has the font's own space and a hair more on each side (the space alone read
    // tight at 12 points); the two voices together stand under the instrument's middle.
    let dot = "\u{b7}";
    let space = wide(&second, "\u{b7} x") - wide(&second, dot) - wide(&second, "x") + 1.0;
    let (w1, wd, w2) = (wide(&first, one), wide(&second, dot), wide(&second, two));
    let x = ASTRO.0 - 0.5 * (w1 + wd + w2) - space;
    let l = Align2::LEFT_CENTER;
    first.put(b, s, m, (x, 452.0), w1 + 6.0, l, Src::Str(one));
    let x = x + w1 + space;
    second.put(b, s, m, (x, 452.0), wd + 2.0, l, Src::Str(dot));
    let x = x + wd + space;
    second.put(b, s, m, (x, 452.0), w2 + 6.0, l, Src::Str(two));
}

// ---- the tubes ---------------------------------------------------------------------------

/// The tubes' place on the board, the room their scale's names take at its left.
const TUBES: (f32, f32, f32, f32) = (664.0, 434.0, 446.0, 224.0);
const SCALE_W: f32 = 44.0;
const TUBE_W: f32 = 25.0;

/// Where the rack answers the pointer, and its scale's span: 0.3 s at its foot, 60 s at its
/// top (screen).
pub fn rack(m: &Map) -> (Rect, Rect) {
    let (x, y, w, h) = TUBES;
    let plot = m.r(x + SCALE_W, y + 30.0, w - SCALE_W, h - 60.0);
    (plot.expand2(vec2(0.0, 8.0 * m.k)), plot)
}

/// Seconds as a tube writes them: "6.4 s", "12 s".
fn secs(v: f32, out: &mut String) {
    out.clear();
    let _ = if v < 9.95 {
        write!(out, "{v:.1} s")
    } else {
        write!(out, "{v:.0} s")
    };
}

/// Eight glass tubes on brass rails, one an octave, each lit to the decay the tank achieves
/// there (its figure over it); the decay set a dotted line across them; all full, under one
/// ∞, while Infinite is on.
pub fn tubes(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CaelumInk,
    spec: &EffectSpec,
    tank: &Tank,
    buf: &mut String,
) {
    let k = m.k;
    let (x, y, w, h) = TUBES;
    let (t0, t1) = (y + 30.0, y + h - 30.0);
    let (_, plot) = rack(m);
    let inf = spec.get("inf") >= 0.5;
    for ry in [t0 - 8.0, t1 + 1.0] {
        let rail = m.r(x + SCALE_W, ry, w - SCALE_W, 7.0);
        b.rrect(rail, 3.0 * k, Fill::V(p.brass0, p.brass2));
        b.hline(
            rail.left() + 3.0 * k,
            rail.right() - 3.0 * k,
            rail.top() + 0.8 * k,
            0.7 * k,
            with_alpha(p.brass_lit, 0.7),
        );
    }
    let scale = mono(11.0, p.dim);
    for (sec, lab) in [(60.0, "60 s"), (10.0, "10 s"), (1.0, "1 s")] {
        let ty = desk::decay_y(plot, sec);
        if inf && sec >= 60.0 {
            let at = pos2(m.p(x + SCALE_W - 20.0, 0.0).x, ty);
            art::infinity(b, at, 20.0 * k, 1.6 * k, p.acc);
            continue;
        }
        let r = Rect::from_min_max(
            pos2(m.p(x - 6.0, 0.0).x, ty - 10.0 * k),
            pos2(m.p(x + SCALE_W - 8.0, 0.0).x, ty + 10.0 * k),
        );
        scale.put_in(b, s, m.tk, r, egui::Align::Max, Src::Str(lab));
    }
    const NAMES: [&str; 8] = [
        "63 Hz", "125 Hz", "250 Hz", "500 Hz", "1 kHz", "2 kHz", "4 kHz", "8 kHz",
    ];
    let cw = (w - SCALE_W) / 8.0;
    let figure = mono_semibold(11.5, p.ink);
    for (i, a) in tank.achieved.iter().enumerate() {
        let cx = x + SCALE_W + cw * (i as f32 + 0.5);
        let glass = m.r(cx - TUBE_W * 0.5, t0, TUBE_W, t1 - t0);
        b.rrect(glass, TUBE_W * 0.5 * k, Fill::Solid(p.glass));
        let held = inf || !a.is_finite();
        let top = if held {
            glass.top() + 3.0 * k
        } else {
            desk::decay_y(plot, *a)
        };
        let gas = Rect::from_min_max(
            pos2(glass.left() + 3.0 * k, top.min(glass.bottom() - 6.0 * k)),
            pos2(glass.right() - 3.0 * k, glass.bottom() - 2.0 * k),
        );
        if p.glow > 0.0 {
            b.rrect_soft(
                gas.expand(5.0 * k),
                TUBE_W * 0.5 * k,
                Fill::Solid(with_alpha(p.peri, 0.08 * p.glow)),
                8.0 * k,
            );
        }
        b.rrect(
            gas,
            ((TUBE_W - 6.0) * 0.5 * k).min(gas.height() * 0.5),
            Fill::Stops(&[(0.0, p.peri_hi), (0.25, p.peri), (1.0, p.gas_foot)]),
        );
        // The glass over it: its rim, the light down its left.
        b.rrect_stroke(glass, TUBE_W * 0.5 * k, k, p.tube_rim);
        let shine = m.r(cx - TUBE_W * 0.5 + 5.0, t0 + 8.0, 2.4, t1 - t0 - 16.0);
        b.rrect(shine, 1.2 * k, Fill::Solid(with_alpha(p.white, 0.14)));
        if held {
            let at = m.p(cx, t0 - 18.0);
            art::infinity(b, at, 17.0 * k, 1.5 * k, p.ink);
        } else {
            secs(*a, buf);
            figure.put(
                b,
                s,
                m,
                (cx, t0 - 14.0),
                cw + 4.0,
                Align2::CENTER_CENTER,
                Src::Str(buf),
            );
        }
        scale.put(
            b,
            s,
            m,
            (cx, t1 + 24.0),
            cw + 6.0,
            Align2::CENTER_CENTER,
            Src::Str(NAMES[i]),
        );
    }
    if !inf {
        // The decay set: dotted across the rack, in the glass's ink where it crosses a tube.
        let yd = desk::decay_y(plot, spec.get("decay"));
        let (x0, x1) = (m.p(x + SCALE_W + 4.0, 0.0).x, m.p(x + w - 4.0, 0.0).x);
        let half = TUBE_W * 0.5 * k;
        let mut at = x0;
        while at < x1 {
            let mid = at + k;
            let col = ((mid - plot.left()) / (cw * k)).floor();
            let centre = plot.left() + (col + 0.5) * cw * k;
            let ink = if (mid - centre).abs() < half {
                p.sky_ink
            } else {
                p.ink
            };
            b.hline(at, (at + 2.0 * k).min(x1), yd, 1.3 * k, ink);
            at += 6.0 * k;
        }
    }
}

// ---- the rail ----------------------------------------------------------------------------

/// The endless rail's plate on the board.
pub const RAIL: (f32, f32, f32, f32) = (540.0, 342.0, 784.0, 52.0);

/// Where the rail's parts stand (screen but for `sustain`, board).
#[derive(Copy, Clone, Debug)]
pub struct Rail {
    pub keys: [Rect; 2],
    /// The gauge's tube, board.
    pub sustain: (f32, f32, f32, f32),
}

impl Rail {
    /// Laid from its title's width in the language read.
    pub fn lay(ctx: &egui::Context, s: &Style, m: &Map) -> Rail {
        let (x, y, w, h) = RAIL;
        let words = caps(11.5, Color32::TRANSPARENT, Weight::SemiBold, 0.16);
        let title = text_w(ctx, s, m, &words, Src::Key("caelum.card.endless"));
        let kx = x + 16.0 + title + 16.0;
        let x0 = kx + 128.0 + 108.0 + 26.0;
        Rail {
            keys: [
                m.r(kx, y + 9.0, 118.0, h - 18.0),
                m.r(kx + 128.0, y + 9.0, 108.0, h - 18.0),
            ],
            sustain: (x0, y + 28.0, x + w - 204.0 - x0, 9.0),
        }
    }

    /// Where the rider stands for a sustain (screen).
    pub fn x_of(&self, m: &Map, v: f32) -> f32 {
        let (x, _, w, _) = self.sustain;
        m.p(x + w * v.clamp(0.0, 1.0), 0.0).x
    }

    /// The sustain at `x` (screen), to the whole per cent.
    pub fn value_at(&self, m: &Map, x: f32) -> f32 {
        let (a, z) = (self.x_of(m, 0.0), self.x_of(m, 1.0));
        (((x - a) / (z - a).max(1.0)).clamp(0.0, 1.0) * 100.0).round() / 100.0
    }
}

/// A brass plate at board `(x, y, w, h)` lit from its top.
pub fn plate(b: &mut Brush, m: &Map, p: &CaelumInk, (x, y, w, h): (f32, f32, f32, f32), r: f32) {
    let k = m.k;
    let rect = m.r(x, y, w, h);
    b.rrect(
        rect.translate(vec2(0.0, 1.5 * k)),
        r * k,
        Fill::Solid(with_alpha(p.black, p.shade * 0.6)),
    );
    b.rrect(
        rect,
        r * k,
        Fill::Stops(&[(0.0, p.brass0), (0.5, p.brass1), (1.0, p.brass2)]),
    );
    if p.glow > 0.0 {
        b.rrect(
            rect,
            r * k,
            Fill::Solid(with_alpha(p.black, 0.075 * p.glow)),
        );
    }
    b.rrect_stroke(rect, r * k, k, p.brass_edge);
    b.hline(
        rect.left() + (r + 1.0) * k,
        rect.right() - (r + 1.0) * k,
        rect.top() + 1.2 * k,
        0.8 * k,
        with_alpha(p.brass_lit, 0.7),
    );
}
