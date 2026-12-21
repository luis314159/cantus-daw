//! The parts of round 51's faces of their own (ADR 0190's way; the boards in
//! `docs/round51/faces/`): the graduated dial, the stepped selector, the pilot jewel, the
//! screw, the sunken well, the chrome bezel, the brushed plate's grain, the rocker, the
//! notch on a glass edge and the bat toggle. Pure geometry in screen points at scale `k`
//! (1 = the board's size): the faces give each part its place, its size and its inks
//! (`skin::boards`), so one part serves every unit that wears it.

use super::brush::{Brush, Fill};
use super::color::{mix, with_alpha};
use egui::{pos2, vec2, Color32, Pos2, Rect, Vec2};
use std::f32::consts::{FRAC_PI_2, PI, TAU};

/// A knob's travel: 7 o'clock (0) to 5 o'clock (1), radians in screen coordinates.
pub fn ang(v: f32) -> f32 {
    (135.0 + 270.0 * v.clamp(0.0, 1.0)).to_radians()
}

/// The point at radius `r` and angle `a` round `c`.
pub fn at(c: Pos2, r: f32, a: f32) -> Pos2 {
    c + r * Vec2::angled(a)
}

/// A soft shadow under a round part: a disc offset down by `dy`, fading out past `r`.
pub fn round_shadow(b: &mut Brush, c: Pos2, r: f32, dy: f32, shade: Color32, alpha: f32) {
    if alpha <= 0.0 {
        return;
    }
    let reach = r + dy * 1.5 + 2.0;
    let o = c + vec2(0.0, dy);
    b.radial(
        Rect::from_center_size(o, Vec2::splat(reach * 2.0 + 2.0)),
        o,
        Vec2::splat(reach),
        &[
            (0.0, with_alpha(shade, alpha)),
            (r / reach, with_alpha(shade, alpha * 0.8)),
            (1.0, with_alpha(shade, 0.0)),
        ],
        12,
    );
}

/// The inks of a graduated dial.
#[derive(Copy, Clone, Debug)]
pub struct DialInk {
    pub marks: Color32,
    pub arc: Color32,
    pub body: Color32,
    pub pointer: Color32,
    pub shade: Color32,
    /// The light a lit edge takes.
    pub light: Color32,
    /// The shadow's alpha.
    pub shadow: f32,
}

/// A graduated dial (`KnobShape::Dial` at any size): `marks` long even marks round a black
/// knob with a fluted edge and a bright line, the value's arc from `from` (0…1).
#[allow(clippy::too_many_arguments)]
pub fn dial(
    b: &mut Brush,
    c: Pos2,
    r: f32,
    v: f32,
    from: f32,
    marks: usize,
    ink: &DialInk,
    k: f32,
) {
    let n = marks.max(2);
    let small = r < 24.0 * k;
    for i in 0..n {
        let a = ang(i as f32 / (n - 1) as f32);
        let big = i % 5 == 0;
        let x0 = r + 5.0 * k;
        let x1 = r + if big { 13.0 } else { 9.0 } * k;
        let x1 = if small { x0 + (x1 - x0) * 0.55 } else { x1 };
        let (w, al) = if big { (1.5, 0.95) } else { (1.0, 0.6) };
        b.segment(
            at(c, x0, a),
            at(c, x1, a),
            w * k,
            with_alpha(ink.marks, al),
            false,
        );
    }
    if (v - from).abs() > 1e-3 {
        let (a0, a1) = (ang(v.min(from)), ang(v.max(from)));
        b.arc(c, r + 2.4 * k, a0, a1, 2.6 * k, ink.arc, true);
    }
    round_shadow(b, c, r, 3.0 * k, ink.shade, ink.shadow);
    b.circle(
        c,
        r,
        Fill::Stops(&[
            (0.0, mix(ink.body, ink.light, 0.18)),
            (0.5, ink.body),
            (1.0, mix(ink.body, ink.shade, 0.4)),
        ]),
    );
    let flutes = ((r / k * 1.2) as usize).max(18);
    for i in 0..flutes {
        let a = TAU * i as f32 / flutes as f32;
        b.segment(
            at(c, r - 3.0 * k, a),
            at(c, r - 0.6 * k, a),
            k,
            with_alpha(ink.shade, 0.5),
            false,
        );
    }
    b.circle(
        c,
        r * 0.72,
        Fill::V(
            mix(ink.body, ink.light, 0.12),
            mix(ink.body, ink.shade, 0.2),
        ),
    );
    let a = ang(v);
    let w = (r * 0.08).max(2.0 * k);
    b.segment(
        at(c, r * 0.25, a),
        at(c, r - 2.0 * k, a),
        w,
        ink.pointer,
        true,
    );
}

/// A stepped selector's knob: a dark round body and a bright line toward angle `a`.
#[allow(clippy::too_many_arguments)]
pub fn selector(
    b: &mut Brush,
    c: Pos2,
    r: f32,
    a: f32,
    body: [Color32; 2],
    pointer: Color32,
    shade: Color32,
    k: f32,
) {
    round_shadow(b, c, r, 2.0 * k, shade, 0.6);
    b.circle(c, r, Fill::V(body[0], body[1]));
    b.segment(c, at(c, r - 2.0 * k, a), 2.6 * k, pointer, true);
}

/// The inks of a pilot jewel.
#[derive(Copy, Clone, Debug)]
pub struct JewelInk {
    pub glow: Color32,
    pub rim: [Color32; 2],
    pub hot: Color32,
    pub deep: Color32,
}

/// The pilot jewel: a faceted lamp in a bright rim, lit by `lit` (0 dark … 1 full).
pub fn jewel(b: &mut Brush, c: Pos2, r: f32, lit: f32, ink: &JewelInk, k: f32) {
    let lit = lit.clamp(0.0, 1.0);
    let glow = ink.glow;
    let reach = r + 6.0 * k;
    b.radial(
        Rect::from_center_size(c, Vec2::splat(reach * 2.0 + 2.0)),
        c,
        Vec2::splat(reach),
        &[
            (0.0, with_alpha(glow, 0.55 * lit)),
            (1.0, with_alpha(glow, 0.0)),
        ],
        12,
    );
    b.circle(c, r + 2.0 * k, Fill::V(ink.rim[0], ink.rim[1]));
    let dim = |col: Color32| mix(ink.deep, col, 0.35 + 0.65 * lit);
    // The lamp: its glow down to the deep, and a hot spot up and left (a radial that fades
    // out inside the lamp, so nothing is painted past its round edge).
    b.circle(c, r, Fill::V(dim(glow), ink.deep));
    let spot = c + vec2(-0.2 * r, -0.3 * r);
    b.radial(
        Rect::from_center_size(spot, Vec2::splat(r * 1.3)),
        spot,
        Vec2::splat(r * 0.6),
        &[(0.0, dim(ink.hot)), (1.0, with_alpha(dim(glow), 0.0))],
        12,
    );
    for i in 0..6 {
        let a = PI / 3.0 * i as f32;
        b.segment(
            at(c, r * 0.35, a),
            at(c, r * 0.95, a),
            0.7 * k,
            with_alpha(ink.hot, 0.35),
            false,
        );
    }
}

/// A screw head: a domed metal disc and its slot.
pub fn screw(b: &mut Brush, c: Pos2, r: f32, metal: Color32, light: Color32, shade: Color32) {
    b.circle(
        c,
        r,
        Fill::V(mix(metal, light, 0.5), mix(metal, shade, 0.45)),
    );
    let a = 0.6f32;
    b.segment(
        at(c, r * 0.8, a + PI),
        at(c, r * 0.8, a),
        r * 0.28,
        mix(metal, shade, 0.6),
        false,
    );
}

/// A sunken well a value reads in: its ground, an edge, a light line under it.
pub fn well(
    b: &mut Brush,
    r: Rect,
    radius: f32,
    ground: Color32,
    edge: Color32,
    light: Color32,
    k: f32,
) {
    b.rrect(r, radius, Fill::Solid(ground));
    b.rrect_stroke(r, radius, k, edge);
    b.hline(
        r.left() + radius,
        r.right() - radius,
        r.bottom() - 0.4 * k,
        0.8 * k,
        with_alpha(light, 0.10),
    );
}

/// A chrome bezel round a window: a shadow under it, a dark edge line (light rooms; its
/// alpha is 0 elsewhere), the metal's three stops down its face.
pub fn bezel(
    b: &mut Brush,
    r: Rect,
    radius: f32,
    metal: [Color32; 3],
    edge: (Color32, f32),
    shade: (Color32, f32),
    k: f32,
) {
    b.rrect_soft(
        r.translate(vec2(0.0, 2.0 * k)),
        radius,
        Fill::Solid(with_alpha(shade.0, shade.1)),
        3.0 * k,
    );
    if edge.1 > 0.0 {
        b.rrect(
            r.expand(k),
            radius + k,
            Fill::Solid(with_alpha(edge.0, edge.1)),
        );
    }
    b.rrect(
        r,
        radius,
        Fill::Stops(&[(0.0, metal[0]), (0.5, metal[1]), (1.0, metal[2])]),
    );
}

/// The chrome's light on a [`bezel`] round `inner` (the window it frames), by `amount`
/// (0 … 1; 0 draws nothing): polished metal mirrors the room, so its face carries a dark
/// horizon across the middle with bright sky above and a lit floor below, a specular line
/// runs along its top edge, a glint sits on its top-left corner and fades along both
/// edges, and its lip is shadowed above the window and catches the light under it. Every
/// ink is the metal's own three stops and the room's `light` and `dark`: no colour of its
/// own.
#[allow(clippy::too_many_arguments)]
pub fn chrome(
    b: &mut Brush,
    r: Rect,
    inner: Rect,
    radius: f32,
    metal: [Color32; 3],
    (light, dark): (Color32, Color32),
    amount: f32,
    k: f32,
) {
    if amount <= 0.0 {
        return;
    }
    let a = amount.min(1.0);
    let [m0, m1, m2] = metal;
    let sky = mix(m0, light, 0.55 * a);
    let horizon = mix(m2, dark, 0.18 * a);
    let floor = mix(m1, light, 0.35 * a);
    b.rrect(
        r,
        radius,
        Fill::Stops(&[
            (0.0, sky),
            (0.22, m0),
            (0.47, m1),
            (0.5, horizon),
            (0.56, m2),
            (0.8, m1),
            (1.0, floor),
        ]),
    );
    // The specular line along the top edge, and the floor's catch along the bottom.
    b.hline(
        r.left() + radius,
        r.right() - radius,
        r.top() + 0.7 * k,
        k,
        with_alpha(light, 0.95 * a),
    );
    b.hline(
        r.left() + radius,
        r.right() - radius,
        r.bottom() - 0.7 * k,
        0.8 * k,
        with_alpha(light, 0.55 * a),
    );
    // The glint: the top-left corner bright, fading along the top and down the left.
    let steps = 12;
    let run_x = (r.width() * 0.22).min(220.0 * k);
    let run_y = (r.height() * 0.4).min(110.0 * k);
    for i in 0..steps {
        let f0 = i as f32 / steps as f32;
        let f1 = (i + 1) as f32 / steps as f32;
        let alpha = 0.9 * a * (1.0 - f0) * (1.0 - f0);
        let ink = with_alpha(light, alpha);
        let y = r.top() + 1.6 * k;
        b.segment(
            pos2(r.left() + radius + run_x * f0, y),
            pos2(r.left() + radius + run_x * f1, y),
            1.4 * k,
            ink,
            false,
        );
        let x = r.left() + 1.6 * k;
        b.segment(
            pos2(x, r.top() + radius + run_y * f0),
            pos2(x, r.top() + radius + run_y * f1),
            1.4 * k,
            ink,
            false,
        );
    }
    b.circle(
        pos2(r.left() + radius * 0.55, r.top() + radius * 0.55),
        1.6 * k,
        Fill::Solid(with_alpha(light, 0.8 * a)),
    );
    // The lip: shadowed over the window, lit under it.
    b.hline(
        inner.left() + radius * 0.5,
        inner.right() - radius * 0.5,
        inner.top() - 0.6 * k,
        k,
        with_alpha(dark, 0.45 * a),
    );
    b.hline(
        inner.left() + radius * 0.5,
        inner.right() - radius * 0.5,
        inner.bottom() + 0.6 * k,
        k,
        with_alpha(light, 0.8 * a),
    );
}

/// A brushed plate's grain: fine horizontal lines `step` apart, light and shade by turns.
pub fn grain_lines(b: &mut Brush, r: Rect, step: f32, light: Color32, shade: Color32, alpha: f32) {
    if alpha <= 0.0 || step <= 0.5 {
        return;
    }
    let mut y = r.top() + step * 0.33;
    let mut odd = false;
    while y < r.bottom() - step * 0.33 {
        let (c, a) = if odd {
            (light, alpha)
        } else {
            (shade, alpha * 0.35)
        };
        b.hline(
            r.left() + step * 0.66,
            r.right() - step * 0.66,
            y,
            step / 6.0,
            with_alpha(c, a),
        );
        y += step;
        odd = !odd;
    }
}

/// A rocker switch: two halves, the pressed one (`up` or not) sunk. The halves' rects.
#[allow(clippy::too_many_arguments)]
pub fn rocker(
    b: &mut Brush,
    r: Rect,
    up: bool,
    off: [Color32; 2],
    on: [Color32; 2],
    ground: Color32,
    k: f32,
) -> [Rect; 2] {
    b.rrect(r.expand(2.0 * k), 4.0 * k, Fill::Solid(ground));
    let half = r.height() * 0.5;
    let rs = [
        Rect::from_min_size(r.min, vec2(r.width(), half)),
        Rect::from_min_size(pos2(r.left(), r.top() + half), vec2(r.width(), half)),
    ];
    for (i, h) in rs.iter().enumerate() {
        let lit = (i == 0) == up;
        let (a, c) = if lit {
            (on[0], on[1])
        } else {
            (off[0], off[1])
        };
        b.rrect(*h, 3.0 * k, Fill::V(a, c));
    }
    b.hline(
        r.left() + 3.0 * k,
        r.right() - 3.0 * k,
        r.top() + half,
        1.2 * k,
        ground,
    );
    rs
}

/// A notch on a glass edge, pointing down at a control under it.
pub fn notch(b: &mut Brush, x: f32, y: f32, half: f32, color: Color32) {
    b.polygon(
        &[pos2(x - half, y), pos2(x + half, y), pos2(x, y + half)],
        color,
    );
}

/// The inks of a bat toggle.
#[derive(Copy, Clone, Debug)]
pub struct BatInk {
    /// The nut's metal, light and deep.
    pub nut: [Color32; 2],
    /// The hole in the nut.
    pub dark: [Color32; 2],
    /// The lever's metal, light and deep.
    pub lever: [Color32; 2],
    pub light: Color32,
    /// A dark edge line, in light rooms.
    pub edge: Option<Color32>,
}

/// A bat toggle (`SwitchShape::Bat`): a nut and a tapered lever toward angle `a`.
pub fn bat(b: &mut Brush, c: Pos2, a: f32, len: f32, ink: &BatInk, k: f32) {
    b.circle(c, 11.0 * k, Fill::V(ink.nut[0], ink.nut[1]));
    if let Some(e) = ink.edge {
        b.circle_stroke(c, 11.0 * k, 0.8 * k, e);
    }
    b.circle(c, 7.5 * k, Fill::V(ink.dark[0], ink.dark[1]));
    let tip = at(c, len, a);
    let n = Vec2::angled(a + FRAC_PI_2);
    b.polygon(
        &[
            c + n * 3.0 * k,
            tip + n * 4.5 * k,
            tip - n * 4.5 * k,
            c - n * 3.0 * k,
        ],
        mix(ink.lever[0], ink.lever[1], 0.4),
    );
    b.circle(tip, 4.5 * k, Fill::V(ink.light, ink.lever[1]));
    if let Some(e) = ink.edge {
        b.circle_stroke(tip, 4.5 * k, 0.6 * k, e);
    }
}

/// The inks of a capped knob.
#[derive(Copy, Clone, Debug)]
pub struct CapInk {
    pub scale: Color32,
    pub arc: Color32,
    pub skirt: Color32,
    /// The cap's metal: its light, middle and deep stops.
    pub cap: [Color32; 3],
    pub pointer: Color32,
    pub shade: Color32,
    pub light: Color32,
}

/// A capped knob (`KnobShape::Cap`, FL's silver cap): a printed scale of `ticks` marks
/// (the ends and the middle longer), the value's arc from `from`, a dark knurled skirt and
/// a small silver cap with a dark pointer.
#[allow(clippy::too_many_arguments)]
pub fn cap(b: &mut Brush, c: Pos2, r: f32, v: f32, from: f32, ticks: usize, ink: &CapInk, k: f32) {
    let n = ticks.max(2);
    for i in 0..n {
        let a = ang(i as f32 / (n - 1) as f32);
        let long = i == 0 || i == n - 1 || i == n / 2;
        let x1 = r + if long { 9.0 } else { 7.0 } * k;
        b.segment(
            at(c, r + 4.0 * k, a),
            at(c, x1, a),
            1.1 * k,
            ink.scale,
            false,
        );
    }
    if (v - from).abs() > 1e-3 {
        b.arc(
            c,
            r + 2.2 * k,
            ang(v.min(from)),
            ang(v.max(from)),
            2.4 * k,
            ink.arc,
            true,
        );
    }
    round_shadow(b, c, r, 2.5 * k, ink.shade, 0.6);
    b.circle(
        c,
        r,
        Fill::V(
            mix(ink.skirt, ink.light, 0.18),
            mix(ink.skirt, ink.shade, 0.4),
        ),
    );
    let knurl = ((r / k) * 1.6) as usize;
    let edge = with_alpha(mix(ink.skirt, ink.light, 0.12), 0.8);
    for i in 0..knurl.max(12) {
        let a = TAU * i as f32 / knurl.max(12) as f32;
        b.segment(
            at(c, r * 0.8, a),
            at(c, r - 0.8 * k, a),
            0.7 * k,
            edge,
            false,
        );
    }
    let cr = r * 0.62;
    b.circle(c, cr + 0.8 * k, Fill::Solid(with_alpha(ink.shade, 0.5)));
    b.circle(c, cr, Fill::V(ink.cap[1], ink.cap[2]));
    let spot = c + vec2(-0.24 * cr, -0.4 * cr);
    b.radial(
        Rect::from_center_size(spot, Vec2::splat(cr * 1.4)),
        spot,
        Vec2::splat(cr * 0.7),
        &[(0.0, ink.cap[0]), (1.0, with_alpha(ink.cap[1], 0.0))],
        12,
    );
    b.circle_stroke(c, cr, 0.6 * k, with_alpha(ink.light, 0.35));
    let a = ang(v);
    b.segment(
        at(c, cr * 0.15, a),
        at(c, r - 1.5 * k, a),
        (r * 0.09).max(1.6 * k),
        ink.pointer,
        true,
    );
}

/// A segment meter (a display: dark in every theme) filled to `level` (0…1) from the
/// foot; its top `hot` segments in `danger`.
#[allow(clippy::too_many_arguments)]
pub fn meter(
    b: &mut Brush,
    r: Rect,
    level: f32,
    segments: usize,
    hot: usize,
    lit: Color32,
    danger: Color32,
    off: Color32,
    ground: Color32,
    k: f32,
) {
    b.rrect(r, 2.0 * k, Fill::Solid(ground));
    let n = segments.max(1);
    let step = r.height() / n as f32;
    for i in 0..n {
        let y = r.bottom() - (i + 1) as f32 * step + k;
        let on = (i + 1) as f32 / n as f32 <= level + 1e-4;
        let c = if i >= n.saturating_sub(hot) {
            danger
        } else {
            lit
        };
        let seg = Rect::from_min_size(
            pos2(r.left() + 1.5 * k, y),
            vec2(r.width() - 3.0 * k, step - 2.0 * k),
        );
        b.rrect(seg, 0.8 * k, Fill::Solid(if on { c } else { off }));
    }
}

/// A screen-printed legend box: a thin line round it, broken at the top left where its
/// title (`title`: the title's drawn rect) sits in the edge.
pub fn legend_box(b: &mut Brush, r: Rect, title: Rect, line: Color32, k: f32) {
    let w = k;
    let gap_l = title.left() - 6.0 * k;
    let gap_r = title.right() + 6.0 * k;
    b.hline(r.left(), gap_l.max(r.left()), r.top(), w, line);
    b.hline(gap_r.min(r.right()), r.right(), r.top(), w, line);
    b.vline(r.left(), r.top(), r.bottom(), w, line);
    b.vline(r.right(), r.top(), r.bottom(), w, line);
    b.hline(r.left(), r.right(), r.bottom(), w, line);
}

/// The inks of a chicken head.
#[derive(Copy, Clone, Debug)]
pub struct ChickenInk {
    pub scale: Color32,
    /// The value's arc above the middle, and below it.
    pub up: Color32,
    pub down: Color32,
    /// The skirt's metal: light, middle, deep.
    pub skirt: [Color32; 3],
    /// The bakelite head: light, middle, deep.
    pub head: [Color32; 3],
    pub line: Color32,
    pub shade: Color32,
    pub light: Color32,
}

/// A chicken head (`KnobShape::ChickenHead`): a printed scale of `ticks` marks (every
/// fifth long), the value's arc from the middle when `bipolar`, a metal skirt and a black
/// bakelite pointer with a white line.
#[allow(clippy::too_many_arguments)]
pub fn chicken(
    b: &mut Brush,
    c: Pos2,
    r: f32,
    v: f32,
    ticks: usize,
    bipolar: bool,
    ink: &ChickenInk,
    k: f32,
) {
    let n = ticks.max(2);
    for i in 0..n {
        let a = ang(i as f32 / (n - 1) as f32);
        let big = i % 5 == 0;
        let x1 = r + if big { 12.0 } else { 8.0 } * k;
        let (w, al) = if big { (1.5, 1.0) } else { (1.0, 0.6) };
        b.segment(
            at(c, r + 4.0 * k, a),
            at(c, x1, a),
            w * k,
            with_alpha(ink.scale, al),
            false,
        );
    }
    if bipolar && (v - 0.5).abs() > 1e-3 {
        let col = if v > 0.5 { ink.up } else { ink.down };
        b.arc(
            c,
            r + 1.5 * k,
            ang(v.min(0.5)),
            ang(v.max(0.5)),
            3.0 * k,
            col,
            true,
        );
    }
    let sr = r * 0.62;
    round_shadow(b, c, sr, 3.0 * k, ink.shade, 0.6);
    b.circle(
        c,
        sr,
        Fill::Stops(&[
            (0.0, ink.skirt[0]),
            (0.55, ink.skirt[1]),
            (1.0, ink.skirt[2]),
        ]),
    );
    b.circle_stroke(c, sr, 0.8 * k, with_alpha(ink.shade, 0.6));
    b.circle_stroke(c, r * 0.5, 0.6 * k, with_alpha(ink.light, 0.35));
    // The head: a round back joined by tangents to a blunt nose.
    let a = ang(v);
    let (len, back, off) = (r, r * 0.4, r * 0.16);
    let o = at(c, off, a + PI);
    let phi = (back / (len + off)).clamp(-1.0, 1.0).acos();
    let nose = at(c, len, a);
    let mut pts = [Pos2::ZERO; 27];
    pts[0] = at(nose, 3.2 * k, a - FRAC_PI_2);
    pts[1] = at(nose, 3.2 * k, a + FRAC_PI_2);
    for (j, q) in pts[2..].iter_mut().enumerate() {
        let t = a + phi + (TAU - 2.0 * phi) * j as f32 / 24.0;
        *q = at(o, back, t);
    }
    let mut shadow = pts;
    for q in shadow.iter_mut() {
        *q += vec2(0.0, 2.5 * k);
    }
    b.polygon(&shadow, with_alpha(ink.shade, 0.5));
    b.polygon(&pts, ink.head[1]);
    b.circle(o, back * 0.55, Fill::Solid(with_alpha(ink.head[0], 0.5)));
    b.segment(
        at(c, r * 0.02, a),
        at(nose, 6.0 * k, a + PI),
        (r * 0.05).max(1.8 * k),
        ink.line,
        true,
    );
}

/// The inks of a value ring (`KnobShape::Arc` on a board: Vibrans, Fluctus).
#[derive(Copy, Clone, Debug)]
pub struct RingInk {
    /// The ring's track and its value's arc.
    pub track: Color32,
    pub arc: Color32,
    /// The knob inside it and its dot.
    pub body: Color32,
    pub dot: Color32,
    pub shade: Color32,
    pub light: Color32,
}

/// A value ring: a track round the full travel, the value's arc `w` wide from `from` (0…1),
/// a round body inside with a dot toward the value.
#[allow(clippy::too_many_arguments)]
pub fn ring(b: &mut Brush, c: Pos2, r: f32, v: f32, from: f32, w: f32, ink: &RingInk, k: f32) {
    b.arc(c, r, ang(0.0), ang(1.0), w, ink.track, true);
    if (v - from).abs() > 1e-3 {
        b.arc(c, r, ang(v.min(from)), ang(v.max(from)), w, ink.arc, true);
    }
    let br = r - w * 0.5 - 3.0 * k;
    round_shadow(b, c, br, 2.0 * k, ink.shade, 0.5);
    b.circle(
        c,
        br,
        Fill::V(
            mix(ink.body, ink.light, 0.10),
            mix(ink.body, ink.shade, 0.25),
        ),
    );
    b.circle_stroke(c, br, 0.8 * k, with_alpha(ink.light, 0.10));
    let d = at(c, br * 0.62, ang(v));
    b.circle(d, (br * 0.12).max(1.8 * k), Fill::Solid(ink.dot));
}

/// A printed scale round a ring: `n` marks (every fifth long) from `r` outward.
pub fn scale(b: &mut Brush, c: Pos2, r: f32, n: usize, ink: Color32, k: f32) {
    let n = n.max(2);
    for i in 0..n {
        let a = ang(i as f32 / (n - 1) as f32);
        let big = i % 5 == 0;
        let len = if big { 6.0 } else { 3.0 } * k;
        let (w, al) = if big { (1.3, 1.0) } else { (0.9, 0.7) };
        b.segment(
            at(c, r, a),
            at(c, r + len, a),
            w * k,
            with_alpha(ink, al),
            false,
        );
    }
}
