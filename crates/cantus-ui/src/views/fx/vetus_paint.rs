//! The paint of Vetus's deck (round 51; the approved board
//! `docs/round51/faces7/vetus-A.png`, «Pletina»): its inks in the three rooms and the three
//! colourways, the lacquered plates, the windows, the bat levers, the dials, the lamp keys.
//!
//! **Cassette** is the board's own palette. **Sleeve** and **Walnut** keep the board's
//! lightness and turn its colours to theirs: the surfaces to the sheet's tint, the music
//! and the band to its two accents, every word floored at 4.5:1.

use super::super::board::{self as bd, Map, Words};
pub use super::super::caelum::paint::{caps, disc, mono, sans, text_w};
use crate::kit::board as part;
use crate::kit::color::{ensure_contrast, ensure_contrast_all, mix, with_alpha, Hsl};
use crate::kit::skin::boards::{VetusInk, VetusPal, VETUS_ROOMS};
use crate::kit::skin::{Skin, Weight};
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};

/// The sheet the board was drawn in.
const HOME: &str = "fx.vetus";

/// The face's inks for the theme and the colourway worn.
pub fn inks(s: &Style) -> VetusInk {
    let p = VetusPal::pick(&VETUS_ROOMS, &crate::kit::tokens::current());
    if s.skin.key == HOME {
        p
    } else {
        turned(p, s.skin)
    }
}

/// `c` at hue `h` and saturation `sat`, its lightness as it was.
fn tint(c: Color32, h: f32, sat: f32) -> Color32 {
    Hsl {
        h,
        s: sat.clamp(0.0, 1.0),
        l: Hsl::of(c).l,
    }
    .rgb()
}

/// `c` at hue `h`, as strong as it was.
fn hue(c: Color32, h: f32) -> Color32 {
    tint(c, h, Hsl::of(c).s)
}

/// The board's inks turned to a colourway's sheet.
fn turned(mut p: VetusInk, skin: &Skin) -> VetusInk {
    let (Some(a), Some(a2)) = (skin.accent, skin.accent2) else {
        return p;
    };
    let (th, ts) = (skin.surface.hue, skin.surface.sat * 0.9);
    for c in [
        &mut p.plate,
        &mut p.head,
        &mut p.edge,
        &mut p.label,
        &mut p.dim,
        &mut p.ink,
        &mut p.well,
        &mut p.key,
        &mut p.body,
        &mut p.rim,
        &mut p.pointer,
        &mut p.scale,
        &mut p.rule,
        &mut p.screw,
        &mut p.case0,
        &mut p.case1,
    ] {
        *c = tint(*c, th, ts);
    }
    // The windows' glass and the music on it.
    for c in [
        &mut p.glass,
        &mut p.glass_hi,
        &mut p.grid,
        &mut p.grid_hi,
        &mut p.g_ink,
        &mut p.g_dim,
        &mut p.red,
        &mut p.note,
        &mut p.level,
        &mut p.band,
        &mut p.bezel,
    ] {
        *c = hue(*c, a.dark.h);
    }
    p.cream = tint(p.cream, a2.dark.h, a2.dark.s);
    let (acc, second) = if p.light {
        (a.light, a2.light)
    } else {
        (a.dark, a2.dark)
    };
    for c in [&mut p.acc, &mut p.acc_t, &mut p.key_on] {
        *c = hue(*c, acc.h);
    }
    p.aged = tint(p.aged, second.h, second.s);
    floored(&mut p);
    p
}

/// Every pair of a turned palette at the board's floors: 4.5:1 for words, 3:1 for marks.
fn floored(p: &mut VetusInk) {
    let plates = plate_stops(p);
    let keys = key_stops(p);
    p.label = ensure_contrast_all(p.label, &[plates[0], plates[1], keys[0], keys[1]], 4.6);
    p.dim = ensure_contrast_all(p.dim, &[p.well, plates[0], plates[1]], 4.6);
    p.ink = ensure_contrast_all(p.ink, &[p.well, plates[0], plates[1]], 7.0);
    p.scale = ensure_contrast_all(p.scale, &plates, 3.2);
    p.aged = ensure_contrast_all(p.aged, &plates, 3.2);
    p.acc = ensure_contrast_all(p.acc, &plates, 3.2);
    let lit = mix(p.key_on, p.white, 0.14);
    let deep = ensure_contrast(lit, p.key_on_ink, 4.6);
    if deep != lit {
        p.key_on = mix(deep, p.black, 0.08);
    }
    let glass = [p.glass, p.glass_hi];
    for c in [&mut p.g_ink, &mut p.g_dim, &mut p.note] {
        *c = ensure_contrast_all(*c, &glass, 4.8);
    }
    for c in [&mut p.red, &mut p.cream] {
        *c = ensure_contrast_all(*c, &glass, 4.6);
    }
}

fn plate_stops(p: &VetusInk) -> [Color32; 2] {
    [mix(p.plate, p.white, 0.05), mix(p.plate, p.black, 0.06)]
}

fn key_stops(p: &VetusInk) -> [Color32; 2] {
    [mix(p.key, p.white, 0.10), mix(p.key, p.black, 0.12)]
}

/// The plate of a module that does not run: flush with the case in a light room, sunk in
/// the shade in a dark one — each way further from its words, never nearer.
///
/// Off is told by the plate, the lever, the arcs and the keys gone grey. Its words keep
/// their ink: its dials still turn, and are still read (round 51).
fn asleep(p: &VetusInk) -> Color32 {
    if p.light {
        mix(p.case0, p.case1, 0.5)
    } else {
        mix(p.plate, p.black, 0.3)
    }
}

/// A key's cap on a plate asleep: nearer the plate.
fn asleep_key(p: &VetusInk) -> [Color32; 2] {
    let c = mix(p.key, asleep(p), 0.4);
    [mix(c, p.white, 0.05), mix(c, p.black, 0.06)]
}

/// A mark's ink — never a word's — on a module that is off.
fn quiet(p: &VetusInk, c: Color32, off: bool) -> Color32 {
    if off {
        mix(c, asleep(p), p.off)
    } else {
        c
    }
}

// ---- the case and its plates -----------------------------------------------------------

/// The case under the plates; walnut shows its grain.
pub fn case(b: &mut Brush, s: &Style, m: &Map, p: &VetusInk, body: Rect) {
    let r = b.snap_rect(body);
    b.rect(r, Fill::V(p.case0, p.case1));
    if s.skin.material == crate::kit::skin::Material::Wood {
        part::grain_lines(b, r, 3.0 * m.k, p.white, p.black, 0.05);
    }
}

/// `Material::Lacquer`: a deep, even coat, a soft sheen from its top, at board
/// `(x, y, w, h)`. With `off` it has neither shadow nor sheen: flat, see [`asleep`].
pub fn plate(b: &mut Brush, m: &Map, p: &VetusInk, (x, y, w, h): (f32, f32, f32, f32), off: bool) {
    let k = m.k;
    if off {
        let r = m.r(x, y, w, h);
        b.rrect(r, 6.0 * k, Fill::Solid(asleep(p)));
        b.rrect_stroke(r, 6.0 * k, k, p.edge);
        return;
    }
    b.rrect(
        m.r(x, y + 2.0, w, h),
        6.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    let r = m.r(x, y, w, h);
    let [top, foot] = plate_stops(p);
    b.rrect(r, 6.0 * k, Fill::V(top, foot));
    let sheen = m.r(x + 1.0, y + 1.0, w - 2.0, (h * 0.25).min(28.0));
    let a = if p.light { 0.4 } else { 0.06 };
    b.rrect(
        sheen,
        5.0 * k,
        Fill::V(with_alpha(p.white, a), with_alpha(p.white, 0.0)),
    );
    b.rrect_stroke(r, 6.0 * k, k, p.edge);
}

/// The lettering of a plate's name.
pub fn head_words(p: &VetusInk) -> Words {
    caps(12.0, p.label, Weight::SemiBold, 0.12)
}

/// A plate's name with its baseline at `(x, y)`, a rule from it to `end`.
pub fn head(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &VetusInk,
    (x, y): (f32, f32),
    end: f32,
    src: Src<'_>,
) {
    let l = Align2::LEFT_CENTER;
    let r = head_words(p).put_level(b, s, m, (x, y), end - x, l, src);
    let (x0, x1) = (r.right() + 8.0 * m.k, m.p(end, 0.0).x);
    if r.is_positive() && x1 > x0 + 4.0 * m.k {
        b.hline(x0, x1, m.p(0.0, y - 4.0).y, m.k, p.rule);
    }
}

/// A group of keys named in small capitals, its baseline at `at`.
pub fn sub(b: &mut Brush, s: &Style, m: &Map, p: &VetusInk, at: (f32, f32), w: f32, src: Src<'_>) {
    let words = caps(11.0, p.dim, Weight::SemiBold, 0.06);
    words.put_level(b, s, m, at, w, Align2::LEFT_CENTER, src);
}

/// The signal's way between two modules, at board `(x, y)`.
pub fn arrow(b: &mut Brush, m: &Map, p: &VetusInk, (x, y): (f32, f32)) {
    let pts = [
        m.p(x - 4.0, y - 6.0),
        m.p(x + 3.0, y),
        m.p(x - 4.0, y + 6.0),
    ];
    b.polyline(&pts, 2.0 * m.k, p.dim);
}

/// A window of dark glass at board `(x, y, w, h)`, sunk in the plate.
pub fn glass(b: &mut Brush, m: &Map, p: &VetusInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    let rim = m.r(x - 3.0, y - 3.0, w + 6.0, h + 6.0);
    b.rrect(rim, 7.0 * k, Fill::V(p.bezel, mix(p.plate, p.black, 0.55)));
    b.rrect_stroke(rim, 7.0 * k, k, p.edge);
    let r = m.r(x, y, w, h);
    b.rrect(r, 5.0 * k, Fill::Solid(p.glass));
    let c = pos2(r.center().x, r.top() + r.height() * 0.35);
    b.radial(
        r.shrink(1.5 * k),
        c,
        r.size() * 0.9,
        &[
            (0.0, p.glass_hi),
            (0.5, mix(p.glass_hi, p.glass, 0.5)),
            (1.0, p.glass),
        ],
        16,
    );
}

/// A line on the glass; in Night it glows.
pub fn lit(b: &mut Brush, m: &Map, p: &VetusInk, pts: &[Pos2], w: f32, color: Color32) {
    let glow = (p.glow / 2.2).clamp(0.0, 1.0);
    if glow > 0.0 {
        for (more, a) in [(9.0, 0.07), (5.0, 0.14)] {
            b.polyline(pts, (w + more) * m.k, with_alpha(color, a * glow));
        }
    }
    b.polyline(pts, w * m.k, color);
}

// ---- controls' looks -------------------------------------------------------------------

/// A module's lever at board `(x, y)`: a hex nut and its bat, up when on.
pub fn bat(b: &mut Brush, m: &Map, p: &VetusInk, (x, y): (f32, f32), on: bool) {
    let k = m.k;
    let c = m.p(x, y);
    let nut: [Pos2; 6] =
        std::array::from_fn(|i| part::at(c, 6.2 * k, std::f32::consts::FRAC_PI_3 * i as f32));
    b.circle(
        c + vec2(0.0, k),
        6.4 * k,
        Fill::Solid(with_alpha(p.black, 0.35)),
    );
    b.polygon(&nut, mix(p.nut0, p.nut1, 0.55));
    b.circle(c, 5.2 * k, Fill::V(p.nut0, p.nut1));
    b.circle(c, 2.6 * k, Fill::Solid(p.nut_hole));
    let tip = c + vec2(0.0, if on { -9.0 } else { 9.0 } * k);
    b.segment(c, tip, 4.4 * k, with_alpha(p.nut_hole, 0.8), true);
    b.segment(c, tip, 3.2 * k, p.lever, true);
    b.circle(tip, 3.0 * k, Fill::Solid(p.tip_edge));
    b.circle(tip, 2.6 * k, Fill::V(p.tip, p.lever));
}

/// How a dial is drawn this frame: its value and its default on its travel, where Character
/// takes it, and its state.
#[derive(Copy, Clone, Debug)]
pub struct Dial {
    pub v: f32,
    pub default: f32,
    pub aged: Option<f32>,
    pub off: bool,
    pub hot: bool,
}

/// `KnobShape::Dial`: a printed ring of eleven ticks, the value's arc from its default, the
/// default's notch where it is not an end, a turned body with a lit rim and a white line;
/// a hollow mark where Character takes it. Off, its arc is grey and its body dull. `r` in
/// board points at `c` (screen).
pub fn dial(b: &mut Brush, m: &Map, p: &VetusInk, c: Pos2, r: f32, d: Dial) {
    let k = m.k;
    let scale = quiet(p, p.scale, d.off);
    for i in 0..11 {
        let a = part::ang(i as f32 / 10.0);
        let big = i % 5 == 0;
        let (out, w) = if big { (8.5, 1.2) } else { (6.5, 0.9) };
        b.segment(
            part::at(c, (r + 4.0) * k, a),
            part::at(c, (r + out) * k, a),
            w * k,
            scale,
            false,
        );
    }
    if (d.v - d.default).abs() > 1e-3 {
        b.arc(
            c,
            (r + 2.4) * k,
            part::ang(d.v.min(d.default)),
            part::ang(d.v.max(d.default)),
            3.0 * k,
            if d.off { p.scale } else { p.acc },
            true,
        );
    }
    if (1e-3..1.0 - 1e-3).contains(&d.default) {
        let a = part::ang(d.default);
        b.segment(
            part::at(c, (r + 3.5) * k, a),
            part::at(c, (r + 10.0) * k, a),
            2.0 * k,
            if d.off { p.scale } else { p.ink },
            false,
        );
    }
    let rr = r * k;
    let shadow = if p.light { 0.25 } else { 0.5 };
    part::round_shadow(b, c + vec2(0.0, 1.5 * k), rr, 2.5 * k, p.black, shadow);
    let body = if d.hot {
        mix(p.body, p.white, if p.light { 0.5 } else { 0.07 })
    } else {
        p.body
    };
    let body = if d.off {
        mix(body, asleep(p), 0.5)
    } else {
        body
    };
    disc(
        b,
        c,
        rr,
        (0.4, 0.3, 0.8),
        &[
            (0.0, mix(body, p.white, 0.22)),
            (0.7, body),
            (1.0, mix(body, p.black, 0.3)),
        ],
    );
    b.circle_stroke(c, rr - 0.7 * k, 1.4 * k, p.rim);
    let ring = with_alpha(mix(p.body, p.black, 0.25), 0.7);
    b.circle_stroke(c, rr * 0.62, 0.8 * k, ring);
    let a = part::ang(d.v);
    b.segment(
        part::at(c, rr * 0.18, a),
        part::at(c, rr - 2.5 * k, a),
        (r * 0.1).max(2.0) * k,
        mix(p.pointer, asleep(p), if d.off { 0.25 } else { 0.0 }),
        true,
    );
    if let Some(v) = d.aged.filter(|v| (v - d.v).abs() > 1e-3) {
        aged_mark(b, m, p, part::at(c, (r + 6.5) * k, part::ang(v)));
    }
}

/// Where Character takes a setting: a hollow ring at `c` (screen).
pub fn aged_mark(b: &mut Brush, m: &Map, p: &VetusInk, c: Pos2) {
    b.circle(c, 3.4 * m.k, Fill::Solid(p.plate));
    b.circle_stroke(c, 3.4 * m.k, 1.6 * m.k, p.aged);
}

/// A value in its sunken well at board `(x, y, w, h)`: the number in the mono at `size`
/// and its unit a little apart, centred together; a value with no unit centred.
#[allow(clippy::too_many_arguments)]
pub fn vwell(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &VetusInk,
    (x, y, w, h): (f32, f32, f32, f32),
    text: &str,
    size: f32,
    off: bool,
) {
    let k = m.k;
    part::well(b, m.r(x, y, w, h), 3.0 * k, p.well, p.well_edge, p.white, k);
    let (num, unit) = bd::split(text);
    let nw = mono(size, if off { p.dim } else { p.ink });
    let base = y + h * 0.5 + size * 0.36;
    if unit.is_empty() {
        let c = Align2::CENTER_CENTER;
        nw.put_level(b, s, m, (x + w * 0.5, base), w + 8.0, c, Src::Str(num));
        return;
    }
    let uw = sans(11.0, p.dim);
    let ctx = b.ctx().clone();
    let a = text_w(&ctx, s, m, &nw, Src::Str(num));
    let z = text_w(&ctx, s, m, &uw, Src::Str(unit));
    let gap = crate::kit::text::UNIT_GAP;
    let x0 = x + (w - (a + gap + z)) * 0.5;
    let l = Align2::LEFT_CENTER;
    nw.put_level(b, s, m, (x0, base), a + 4.0, l, Src::Str(num));
    uw.put_level(b, s, m, (x0 + a + gap, base), z + 4.0, l, Src::Str(unit));
}

/// How a key is drawn this frame.
#[derive(Copy, Clone, Debug, Default)]
pub struct KeyLook {
    pub lit: bool,
    pub hot: bool,
    pub down: bool,
    pub off: bool,
}

/// A lamp key's cap at board `(x, y, w, h)`: lit in the accent, or the case's own. On a
/// module that is off the chosen one's lamp is out: it stays pressed in, ringed.
pub fn key(b: &mut Brush, m: &Map, p: &VetusInk, at: (f32, f32, f32, f32), l: KeyLook) {
    let k = m.k;
    let r = m.r(at.0, at.1, at.2, at.3);
    if l.lit {
        if l.off {
            part::well(b, r, 3.0 * k, p.well, p.well_edge, p.white, k);
            b.rrect_stroke(r, 3.0 * k, 1.2 * k, p.scale);
            return;
        }
        let glow = (p.glow / 2.2).clamp(0.0, 1.0);
        if glow > 0.0 {
            b.rrect(
                r.expand(2.0 * k),
                5.0 * k,
                Fill::Solid(with_alpha(p.acc, 0.16 * glow)),
            );
        }
        let on = p.key_on;
        b.rrect(r, 3.0 * k, Fill::V(mix(on, p.white, 0.14), on));
        b.rrect_stroke(r, 3.0 * k, 0.8 * k, mix(on, p.black, 0.4));
        return;
    }
    let [mut top, mut foot] = if l.off { asleep_key(p) } else { key_stops(p) };
    if l.down {
        std::mem::swap(&mut top, &mut foot);
    } else if l.hot {
        let a = if p.light { 0.5 } else { 0.07 };
        (top, foot) = (mix(top, p.white, a), mix(foot, p.white, a));
    }
    b.rrect(r, 3.0 * k, Fill::V(top, foot));
    b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.edge);
}

/// The ink of a key's word.
pub fn key_ink(p: &VetusInk, lit: bool, off: bool) -> Color32 {
    match (lit, off) {
        (true, false) => p.key_on_ink,
        (true, true) => p.ink,
        (false, _) => p.label,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::color::contrast;
    use crate::kit::skin::boards::{VETUS_NIGHT, VETUS_PAPER, VETUS_SLATE};
    use crate::kit::skin::{colourways, Unit};
    use cantus_core::EffectKind;

    /// Every word of a module, running or not, against the worst of what is behind it, in
    /// the three rooms and the three colourways: a module that is off is still set by hand.
    #[test]
    fn a_module_that_is_off_is_still_read() {
        for (room, pal, light) in [
            ("Slate", VETUS_SLATE, false),
            ("Night", VETUS_NIGHT, false),
            ("Paper", VETUS_PAPER, true),
        ] {
            let ways = colourways(Unit::Effect(EffectKind::LoFi));
            assert_eq!(ways.len(), 3);
            for skin in ways.iter().map(|w| w.sheet) {
                let mut p = VetusPal::between(&pal, &pal, 0.0, light);
                if skin.key != HOME {
                    p = turned(p, skin);
                }
                let sleeping = asleep(&p);
                let keys = asleep_key(&p);
                let mut lift = keys;
                for c in &mut lift {
                    // A key pointed at (`key`).
                    *c = mix(*c, p.white, if light { 0.5 } else { 0.07 });
                }
                for (what, ink, on, need) in [
                    ("a name", p.label, &[sleeping][..], 4.5),
                    ("a group's name", p.dim, &[sleeping][..], 4.5),
                    ("a key", key_ink(&p, false, true), &keys[..], 4.5),
                    ("a key pointed at", key_ink(&p, false, true), &lift[..], 4.5),
                    (
                        "the chosen key",
                        key_ink(&p, true, true),
                        &[p.well][..],
                        4.5,
                    ),
                    ("a value", p.dim, &[p.well][..], 4.5),
                    ("the arc", p.scale, &[sleeping][..], 3.0),
                    ("the chosen key's ring", p.scale, &[sleeping][..], 3.0),
                ] {
                    let worst = on.iter().map(|g| contrast(ink, *g));
                    let worst = worst.fold(f32::MAX, f32::min);
                    assert!(worst >= need, "{room}, {}, {what}: {worst:.2}", skin.key);
                }
                assert_ne!(sleeping, p.plate, "{room}: the plate tells it");
            }
        }
    }
}
