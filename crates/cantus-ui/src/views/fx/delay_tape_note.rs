//! A note value as written (round 51): its head, its stem, its flags, the feel's dot or its 3,
//! all of the kit's paths — no font draws a music sign here.

use super::super::super::board::{Map, Words};
use crate::kit::text::Src;
use crate::kit::{Brush, Style};
use cantus_dsp::math;
use egui::{pos2, vec2, Align2, Color32, Pos2, Vec2};
use std::f32::consts::TAU;

/// The heads of the nine bases.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Head {
    Black,
    Open,
    Square,
}

/// The nine bases, 1/64 … 4/1: the head, a stem, the flags. 2/1 is a breve and 4/1 a longa.
const BASES: [(Head, bool, usize); 9] = [
    (Head::Black, true, 4),
    (Head::Black, true, 3),
    (Head::Black, true, 2),
    (Head::Black, true, 1),
    (Head::Black, true, 0),
    (Head::Open, true, 0),
    (Head::Open, false, 0),
    (Head::Square, false, 0),
    (Head::Square, true, 0),
];

/// The glyph's size over its own units, on the board.
const K: f32 = 1.12;

/// An ellipse: its half axes and its lean.
#[derive(Copy, Clone)]
struct Oval(f32, f32, f32);

impl Oval {
    /// Its rim in the direction `a` (radians), from its middle.
    fn rim(self, a: f32) -> f32 {
        let (sn, cs) = math::sin_cos(a - self.2.to_radians());
        self.0 * self.1 / ((self.1 * cs).powi(2) + (self.0 * sn).powi(2)).sqrt()
    }
}

/// The points round a head.
const ROUND: usize = 28;

/// The direction of a head's point `i`.
fn way(i: usize) -> f32 {
    TAU * i as f32 / ROUND as f32
}

/// A head with a hole: `out` less `hole`, both round `c`, feathered a pixel.
fn ring(b: &mut Brush, c: Pos2, k: f32, out: Oval, hole: Oval, ink: Color32) {
    let h = b.px() * 0.5;
    b.grid(ROUND + 1, 4, |i, j| {
        let a = way(i % ROUND);
        let (r, color) = match j {
            0 => (out.rim(a) * k + h, Color32::TRANSPARENT),
            1 => (out.rim(a) * k - h, ink),
            2 => (hole.rim(a) * k + h, ink),
            _ => (hole.rim(a) * k - h, Color32::TRANSPARENT),
        };
        (c + r * Vec2::angled(a), color)
    });
}

/// A cubic's point: from the origin by its two pulls to its end.
fn cubic(t: f32, [a, z, e]: [Vec2; 3]) -> Vec2 {
    let u = 1.0 - t;
    a * (3.0 * u * u * t) + z * (3.0 * u * t * t) + e * (t * t * t)
}

/// A flag from the stem at `at`, `k` its unit: its back falls to the tip, its belly comes home.
/// Three and four of them are short, so the gaps between them stay open.
fn flag(b: &mut Brush, at: Pos2, k: f32, short: bool, ink: Color32) {
    let (back, belly) = if short {
        (
            [vec2(1.0, 3.4), vec2(7.4, 3.6), vec2(6.6, 8.6)],
            [vec2(-1.6, -3.8), vec2(-5.0, -4.0), vec2(-6.6, -5.2)],
        )
    } else {
        (
            [vec2(1.0, 6.0), vec2(8.5, 6.5), vec2(5.6, 14.5)],
            [vec2(0.6, -6.0), vec2(-4.0, -7.6), vec2(-5.6, -8.0)],
        )
    };
    const N: usize = 13;
    let tip = back[2];
    let t = |i: usize| i as f32 / (N - 1) as f32;
    let top: [Pos2; N] = std::array::from_fn(|i| at + cubic(t(i), back) * k);
    let foot: [Pos2; N] = std::array::from_fn(|i| at + (tip + cubic(1.0 - t(i), belly)) * k);
    b.between_soft(&top, &foot, ink);
}

/// The note value `base` (of the nine) with its `feel` (0 straight, 1 dotted, 2 triplet), its
/// head's middle at `(cx, by)` on the board.
pub(super) fn note(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    (cx, by): (f32, f32),
    ink: Color32,
    (base, feel): (usize, usize),
) {
    let (head, stem, flags) = BASES[base.min(BASES.len() - 1)];
    // The glyph's unit on the board, and on screen.
    let (u, k) = (K, K * m.k);
    // The tallest two stand a little lower, clear of the key's edge; the square heads, which
    // have no tall stem over them, higher.
    let many = flags.saturating_sub(2) as f32;
    let up = match (head, stem) {
        (Head::Square, true) => 8.0 * u,
        (Head::Square, false) => 4.0 * u,
        _ => 0.0,
    };
    let by = by + 1.5 * many - up;
    let c = m.p(cx - 3.0 * u, by);
    match head {
        Head::Black => {
            let oval = Oval(4.5, 3.2, -22.0);
            let rim: [Pos2; ROUND] =
                std::array::from_fn(|i| c + oval.rim(way(i)) * k * Vec2::angled(way(i)));
            b.polygon(&rim, ink);
        }
        Head::Open if stem => {
            let line = |by: f32| Oval(4.0 + by, 2.7 + by, -28.0);
            ring(b, c, k, line(0.75), line(-0.75), ink);
        }
        Head::Open => {
            // The semibreve: wider, its hole leaning.
            let hole = Oval(2.39, 3.37, -32.0);
            ring(b, c, k, Oval(6.0, 3.7, 0.0), hole, ink);
        }
        Head::Square => {
            let (w, h) = (6.2 * k, 3.3 * k);
            for y in [c.y - h, c.y + h] {
                b.segment(pos2(c.x - w, y), pos2(c.x + w, y), 2.3 * k, ink, false);
            }
            let tail = if stem { 13.0 } else { 6.0 };
            for (x, foot) in [(c.x - w, 6.0), (c.x + w, tail)] {
                let (a, z) = (pos2(x, c.y - 6.0 * k), pos2(x, c.y + foot * k));
                b.segment(a, z, 1.4 * k, ink, false);
            }
        }
    }
    if stem && head != Head::Square {
        let x = cx + 1.1 * u;
        let top = by - (23.0 + 2.6 * many) * u;
        b.segment(m.p(x, by - 1.2 * u), m.p(x, top), 1.4 * k, ink, false);
        let apart = if flags == 2 { 4.9 } else { 4.5 };
        for f in 0..flags {
            let at = m.p(x - 0.7 * u, top + f as f32 * apart * u);
            flag(b, at, k, flags > 2, ink);
        }
    }
    let side = match head {
        Head::Black => 9.0,
        Head::Open => 10.5,
        Head::Square => 8.5,
    };
    match feel {
        1 => b.dot(m.p(cx + side * u, by), 2.0 * k, ink),
        2 => {
            let three = Words::new(11.0, ink).strong();
            let at = (cx + (side + 2.0) * u, by + 3.0);
            three.put(b, s, m, at, 16.0, Align2::CENTER_CENTER, Src::Str("3"));
        }
        _ => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::with_brush;
    use egui::{Rect, Shape};

    /// The glyph of `base` at 200 %, on a grid of its pixels: which its ink covers.
    fn cells(base: usize) -> Vec<bool> {
        const W: usize = 100;
        const H: usize = 120;
        let ctx = egui::Context::default();
        let body = Rect::from_min_size(Pos2::ZERO, vec2(2000.0, 1176.0));
        let m = Map::of(body);
        let ink = crate::kit::color::of_rgb([255; 3]);
        let mut out = vec![false; W * H];
        let mut full = ctx.run_ui(egui::RawInput::default(), |ui| {
            let style = Style::new(crate::kit::tokens::current());
            with_brush(&ui.painter().with_clip_rect(body), |b| {
                note(b, &style, &m, (100.0, 100.0), ink, (base, 0));
            });
        });
        full.textures_delta.clear();
        let o = m.p(75.0, 65.0);
        for clipped in &full.shapes {
            let Shape::Mesh(mesh) = &clipped.shape else {
                continue;
            };
            for t in mesh.indices.chunks_exact(3) {
                let q = [t[0], t[1], t[2]].map(|i| mesh.vertices[i as usize]);
                if q.iter().any(|v| v.color.a() < 255) {
                    continue;
                }
                let q = q.map(|v| v.pos);
                let side = |a: Pos2, z: Pos2, p: Pos2| (z - a).rot90().dot(p - a);
                for (i, cell) in out.iter_mut().enumerate() {
                    let p = o + vec2((i % W) as f32, (i / W) as f32);
                    let d = [
                        side(q[0], q[1], p),
                        side(q[1], q[2], p),
                        side(q[2], q[0], p),
                    ];
                    *cell |= d.iter().all(|v| *v >= 0.0) || d.iter().all(|v| *v <= 0.0);
                }
            }
        }
        out
    }

    /// Every base is drawn, and none can be taken for the one before it.
    #[test]
    fn every_note_value_has_a_glyph_of_its_own() {
        let drawn: Vec<_> = (0..BASES.len()).map(cells).collect();
        for (i, a) in drawn.iter().enumerate() {
            let ink = a.iter().filter(|c| **c).count();
            assert!(ink > 150, "base {i}: {ink} cells of ink");
            for (j, z) in drawn.iter().enumerate().skip(i + 1) {
                let apart = a.iter().zip(z).filter(|(a, z)| a != z).count();
                assert!(apart > 60, "{i} and {j} differ in {apart} cells");
            }
        }
    }
}
