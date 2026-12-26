//! The parts of round 51's faces of their own (ADR 0190's way; the boards in
//! `docs/round51/faces/`): the screw, the sunken well, the brushed
//! plate's grain, the notch on a glass edge, the silver cap, the segment meter and the value
//! ring. Pure geometry in screen points at scale `k`
//! (1 = the board's size): the faces give each part its place, its size and its inks
//! (`skin::boards`), so one part serves every unit that wears it.

use super::brush::{Brush, Fill};
use super::color::{mix, with_alpha};
use egui::{pos2, vec2, Color32, Pos2, Rect, Vec2};
use std::f32::consts::{PI, TAU};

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

/// A notch on a glass edge, pointing down at a control under it.
pub fn notch(b: &mut Brush, x: f32, y: f32, half: f32, color: Color32) {
    b.polygon(
        &[pos2(x - half, y), pos2(x + half, y), pos2(x, y + half)],
        color,
    );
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
