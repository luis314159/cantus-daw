//! Fides's templates (a child of `fides::plan`): the exciters', resonators' and bodies'
//! pictograms the approved board draws on their tiles (`tools/design/r51faces4/fides.py`,
//! `p_*`), each about 36 × 18 board points round its centre, in strokes the kit's brush
//! paints. Pure geometry: `c` the centre on screen, `k` the board's scale.

use crate::kit::{Brush, Fill};
use egui::{pos2, vec2, Color32, Pos2, Rect};

/// A point `(x, y)` board points from `c`.
fn q(c: Pos2, k: f32, x: f32, y: f32) -> Pos2 {
    c + vec2(x, y) * k
}

/// A quadratic Bézier from `a` through control `b` to `z`, as `n` segments (the last point
/// included, the first left out: a path's pieces join).
fn quad(out: &mut Vec<Pos2>, a: Pos2, b: Pos2, z: Pos2, n: usize) {
    for i in 1..=n {
        let t = i as f32 / n as f32;
        let u = 1.0 - t;
        out.push(pos2(
            u * u * a.x + 2.0 * u * t * b.x + t * t * z.x,
            u * u * a.y + 2.0 * u * t * b.y + t * t * z.y,
        ));
    }
}

/// A cubic Bézier, as [`quad`].
fn cubic(out: &mut Vec<Pos2>, a: Pos2, b: Pos2, c: Pos2, z: Pos2, n: usize) {
    for i in 1..=n {
        let t = i as f32 / n as f32;
        let u = 1.0 - t;
        let (w0, w1, w2, w3) = (u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t);
        out.push(pos2(
            w0 * a.x + w1 * b.x + w2 * c.x + w3 * z.x,
            w0 * a.y + w1 * b.y + w2 * c.y + w3 * z.y,
        ));
    }
}

/// An ellipse round `c` (screen), `rx` × `ry`, closed.
fn ellipse(c: Pos2, rx: f32, ry: f32) -> Vec<Pos2> {
    (0..=40)
        .map(|i| {
            let a = i as f32 / 40.0 * std::f32::consts::TAU;
            pos2(c.x + rx * a.cos(), c.y + ry * a.sin())
        })
        .collect()
}

fn line(
    b: &mut Brush,
    c: Pos2,
    k: f32,
    (x0, y0, x1, y1): (f32, f32, f32, f32),
    w: f32,
    ink: Color32,
) {
    b.segment(q(c, k, x0, y0), q(c, k, x1, y1), w * k, ink, true);
}

fn rect_stroke(
    b: &mut Brush,
    c: Pos2,
    k: f32,
    (x, y, w, h, r): (f32, f32, f32, f32, f32),
    sw: f32,
    ink: Color32,
) {
    b.rrect_stroke(
        Rect::from_min_size(q(c, k, x, y), vec2(w, h) * k),
        r * k,
        sw * k,
        ink,
    );
}

fn rect_fill(
    b: &mut Brush,
    c: Pos2,
    k: f32,
    (x, y, w, h, r): (f32, f32, f32, f32, f32),
    ink: Color32,
) {
    b.rrect(
        Rect::from_min_size(q(c, k, x, y), vec2(w, h) * k),
        r * k,
        Fill::Solid(ink),
    );
}

/// The exciters: Pluck, Pick, Bow, Mallet, Noise, Input.
pub fn exciter(b: &mut Brush, i: usize, c: Pos2, k: f32, ink: Color32) {
    let soft = crate::kit::color::with_alpha(ink, 0.85);
    match i {
        0 => {
            line(b, c, k, (-18.0, 4.0, 18.0, 4.0), 1.3, ink);
            let mut p = vec![q(c, k, -4.0, -9.0)];
            cubic(
                &mut p,
                q(c, k, -4.0, -9.0),
                q(c, k, -6.0, -1.0),
                q(c, k, 4.0, 3.0),
                q(c, k, 7.0, -4.0),
                8,
            );
            cubic(
                &mut p,
                q(c, k, 7.0, -4.0),
                q(c, k, 6.0, -9.0),
                q(c, k, 1.0, -11.0),
                q(c, k, -4.0, -9.0),
                8,
            );
            b.polygon(&p, soft);
        }
        1 => {
            line(b, c, k, (-18.0, 4.0, 18.0, 4.0), 1.3, ink);
            let mut p = vec![q(c, k, -7.0, -10.0)];
            quad(
                &mut p,
                q(c, k, -7.0, -10.0),
                q(c, k, 0.0, -13.0),
                q(c, k, 7.0, -10.0),
                6,
            );
            quad(
                &mut p,
                q(c, k, 7.0, -10.0),
                q(c, k, 4.0, -1.0),
                q(c, k, 0.0, 3.0),
                6,
            );
            quad(
                &mut p,
                q(c, k, 0.0, 3.0),
                q(c, k, -4.0, -1.0),
                q(c, k, -7.0, -10.0),
                6,
            );
            b.polygon(&p, soft);
        }
        2 => {
            line(b, c, k, (-18.0, 6.0, 18.0, 6.0), 1.3, ink);
            let mut p = vec![q(c, k, -18.0, -6.0)];
            quad(
                &mut p,
                q(c, k, -18.0, -6.0),
                q(c, k, 0.0, -11.0),
                q(c, k, 18.0, -6.0),
                12,
            );
            b.polyline(&p, 1.6 * k, ink);
            line(b, c, k, (-17.0, -3.0, 17.0, -3.0), 1.0, ink);
            line(b, c, k, (-18.0, -6.0, -17.0, -3.0), 1.2, ink);
        }
        3 => {
            line(b, c, k, (-16.0, 6.0, 16.0, 6.0), 2.6, ink);
            line(b, c, k, (-2.0, -1.0, 13.0, -11.0), 1.4, ink);
            b.circle(q(c, k, -4.0, 0.5), 4.2 * k, Fill::Solid(ink));
        }
        4 => {
            // A seeded scatter, the same every frame.
            let mut x = 3u32;
            let mut next = || {
                x = x.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                (x >> 8) as f32 / 16_777_216.0
            };
            for _ in 0..26 {
                let (dx, dy, r) = (
                    -17.0 + 34.0 * next(),
                    -9.0 + 16.0 * next(),
                    0.7 + 0.7 * next(),
                );
                b.circle(q(c, k, dx, dy), r * k, Fill::Solid(ink));
            }
        }
        _ => {
            rect_fill(b, c, k, (-16.0, -4.0, 14.0, 8.0, 2.0), ink);
            line(b, c, k, (-2.0, 0.0, 10.0, 0.0), 2.2, ink);
            b.circle(q(c, k, 12.0, 0.0), 2.0 * k, Fill::Solid(ink));
            let mut p = vec![q(c, k, -16.0, 0.0)];
            quad(
                &mut p,
                q(c, k, -16.0, 0.0),
                q(c, k, -22.0, 0.0),
                q(c, k, -22.0, 7.0),
                6,
            );
            b.polyline(&p, 1.4 * k, ink);
        }
    }
}

/// The twelve resonators, in `ResKind`'s order.
pub fn resonator(b: &mut Brush, i: usize, c: Pos2, k: f32, ink: Color32) {
    let faint = crate::kit::color::with_alpha(ink, 0.7);
    match i {
        0 => {
            rect_fill(b, c, k, (-18.0, -6.0, 3.0, 12.0, 1.0), ink);
            rect_fill(b, c, k, (15.0, -6.0, 3.0, 12.0, 1.0), ink);
            line(b, c, k, (-15.0, -2.0, 15.0, -2.0), 1.3, ink);
        }
        1 => {
            rect_stroke(b, c, k, (-18.0, -5.0, 36.0, 8.0, 1.5), 1.3, ink);
            for f in [0.224f32, 0.776] {
                b.circle(q(c, k, -18.0 + 36.0 * f, -1.0), 1.3 * k, Fill::Solid(ink));
            }
        }
        2 => {
            let mut p = vec![
                q(c, k, -18.0, -5.0),
                q(c, k, 18.0, -5.0),
                q(c, k, 18.0, 4.0),
                q(c, k, 10.0, 4.0),
            ];
            quad(
                &mut p,
                q(c, k, 10.0, 4.0),
                q(c, k, 0.0, -2.0),
                q(c, k, -10.0, 4.0),
                10,
            );
            p.push(q(c, k, -18.0, 4.0));
            p.push(q(c, k, -18.0, -5.0));
            b.polyline(&p, 1.3 * k, ink);
        }
        3 => {
            rect_fill(b, c, k, (-18.0, -7.0, 7.0, 13.0, 1.0), ink);
            line(b, c, k, (-11.0, -1.0, 18.0, -1.0), 1.6, ink);
            let mut p = vec![q(c, k, -11.0, -1.0)];
            quad(
                &mut p,
                q(c, k, -11.0, -1.0),
                q(c, k, 4.0, -2.0),
                q(c, k, 17.0, -6.0),
                10,
            );
            b.polyline(&p, 0.9 * k, faint);
        }
        4 => {
            rect_stroke(b, c, k, (-15.0, -7.0, 30.0, 14.0, 1.0), 1.3, ink);
            line(b, c, k, (-5.0, -7.0, -5.0, 7.0), 0.8, faint);
            line(b, c, k, (5.0, -7.0, 5.0, 7.0), 0.8, faint);
            line(b, c, k, (-15.0, 0.0, 15.0, 0.0), 0.8, faint);
        }
        5 => {
            b.polyline(&ellipse(c, 16.0 * k, 6.0 * k), 1.3 * k, ink);
            b.polyline(&ellipse(c, 8.0 * k, 3.0 * k), 0.8 * k, faint);
        }
        6 => {
            b.polyline(
                &ellipse(q(c, k, 0.0, -4.0), 15.0 * k, 4.5 * k),
                1.3 * k,
                ink,
            );
            let mut p = vec![q(c, k, -15.0, -4.0)];
            quad(
                &mut p,
                q(c, k, -15.0, -4.0),
                q(c, k, -12.0, 8.0),
                q(c, k, 0.0, 8.0),
                8,
            );
            quad(
                &mut p,
                q(c, k, 0.0, 8.0),
                q(c, k, 12.0, 8.0),
                q(c, k, 15.0, -4.0),
                8,
            );
            b.polyline(&p, 1.3 * k, ink);
        }
        7 => {
            rect_stroke(b, c, k, (-17.0, -5.0, 34.0, 10.0, 2.0), 1.3, ink);
            rect_fill(b, c, k, (13.0, -5.0, 4.0, 10.0, 1.0), ink);
        }
        8 => {
            line(b, c, k, (-17.0, -5.0, 17.0, -5.0), 1.3, ink);
            line(b, c, k, (-17.0, 5.0, 17.0, 5.0), 1.3, ink);
            b.polyline(
                &ellipse(q(c, k, -17.0, 0.0), 2.0 * k, 5.0 * k),
                1.1 * k,
                ink,
            );
            b.polyline(&ellipse(q(c, k, 17.0, 0.0), 2.0 * k, 5.0 * k), 1.1 * k, ink);
        }
        9 => {
            let pts = [
                (-3.0, -9.0, -8.0, -8.0, -8.0, -1.0),
                (-8.0, -1.0, -9.0, 4.0, -13.0, 6.0),
            ];
            let mut p = vec![q(c, k, -3.0, -9.0)];
            for (ax, ay, bx, by, zx, zy) in pts {
                quad(&mut p, q(c, k, ax, ay), q(c, k, bx, by), q(c, k, zx, zy), 6);
            }
            p.push(q(c, k, 13.0, 6.0));
            quad(
                &mut p,
                q(c, k, 13.0, 6.0),
                q(c, k, 9.0, 4.0),
                q(c, k, 8.0, -1.0),
                6,
            );
            quad(
                &mut p,
                q(c, k, 8.0, -1.0),
                q(c, k, 8.0, -8.0),
                q(c, k, 3.0, -9.0),
                6,
            );
            p.push(q(c, k, -3.0, -9.0));
            b.polyline(&p, 1.3 * k, ink);
        }
        10 => {
            let mut p = vec![q(c, k, -7.0, -9.0)];
            quad(
                &mut p,
                q(c, k, -7.0, -9.0),
                q(c, k, -7.0, 1.0),
                q(c, k, 0.0, 1.0),
                6,
            );
            quad(
                &mut p,
                q(c, k, 0.0, 1.0),
                q(c, k, 7.0, 1.0),
                q(c, k, 7.0, -9.0),
                6,
            );
            b.polyline(&p, 1.3 * k, ink);
            line(b, c, k, (0.0, 1.0, 0.0, 6.0), 1.2, ink);
            line(b, c, k, (-5.0, 7.0, 5.0, 7.0), 1.3, ink);
        }
        _ => {
            let mut p = vec![q(c, k, -17.0, -4.0)];
            quad(
                &mut p,
                q(c, k, -17.0, -4.0),
                q(c, k, 0.0, 9.0),
                q(c, k, 17.0, -4.0),
                12,
            );
            b.polyline(&p, 1.3 * k, ink);
            line(b, c, k, (-17.0, -4.0, 17.0, -4.0), 1.1, ink);
            for dx in [-8.0f32, 0.0, 8.0] {
                b.polyline(&ellipse(q(c, k, dx, -1.0), 3.0 * k, 1.4 * k), 0.9 * k, ink);
            }
        }
    }
}

/// A violin's outline `kw` × `kh` its size (the cello's longer one too).
fn violin(b: &mut Brush, c: Pos2, k: f32, ink: Color32, kw: f32, kh: f32) {
    let (w, h) = (11.0 * kw, 8.0 * kh);
    let p = |x: f32, y: f32| q(c, k, x, y);
    let mut o = vec![p(-w, 0.0)];
    let segs = [
        ((-w, -h), (-w * 0.45, -h)),
        ((-w * 0.1, -h * 0.45), (w * 0.1, -h * 0.45)),
        ((w * 0.45, -h), (w, -h * 0.7)),
        ((w * 1.1, 0.0), (w, h * 0.7)),
        ((w * 0.45, h), (w * 0.1, h * 0.45)),
        ((-w * 0.1, h * 0.45), (-w * 0.45, h)),
        ((-w, h), (-w, 0.0)),
    ];
    let mut at = p(-w, 0.0);
    for ((bx, by), (zx, zy)) in segs {
        let z = p(zx, zy);
        quad(&mut o, at, p(bx, by), z, 6);
        at = z;
    }
    b.polyline(&o, 1.3 * k, ink);
    line(b, c, k, (w, 0.0, w + 7.0 * kw, 0.0), 1.5, ink);
}

/// The six bodies (Guitar, Violin, Cello, Harp, Box, Shell): `BodyKind` 1 … 6.
pub fn body(b: &mut Brush, i: usize, c: Pos2, k: f32, ink: Color32) {
    let faint = crate::kit::color::with_alpha(ink, 0.8);
    match i {
        1 => {
            let p = |x: f32, y: f32| q(c, k, x, y);
            let pts = [
                ((-14.0, -8.0), (-7.0, -8.0)),
                ((-3.0, -8.0), (-1.0, -5.0)),
                ((2.0, -7.0), (7.0, -6.0)),
                ((12.0, -5.0), (12.0, 0.0)),
                ((12.0, 5.0), (7.0, 6.0)),
                ((2.0, 7.0), (-1.0, 5.0)),
                ((-3.0, 8.0), (-7.0, 8.0)),
                ((-14.0, 8.0), (-14.0, 0.0)),
            ];
            let mut o = vec![p(-14.0, 0.0)];
            let mut at = p(-14.0, 0.0);
            for ((bx, by), (zx, zy)) in pts {
                let z = p(zx, zy);
                quad(&mut o, at, p(bx, by), z, 5);
                at = z;
            }
            b.polyline(&o, 1.3 * k, ink);
            b.circle_stroke(p(-3.0, 0.0), 2.4 * k, 1.0 * k, ink);
            line(b, c, k, (12.0, 0.0, 20.0, 0.0), 1.6, ink);
        }
        2 => violin(b, c, k, ink, 1.0, 1.0),
        3 => violin(b, q(c, k, -3.0, 0.5), k, ink, 1.35, 1.08),
        4 => {
            let mut p = vec![q(c, k, -12.0, 8.0), q(c, k, -12.0, -9.0)];
            quad(
                &mut p,
                q(c, k, -12.0, -9.0),
                q(c, k, 0.0, -10.0),
                q(c, k, 12.0, 4.0),
                10,
            );
            p.push(q(c, k, -12.0, 8.0));
            b.polyline(&p, 1.3 * k, ink);
            for j in 1..5 {
                let x = -12.0 + j as f32 * 4.5;
                line(
                    b,
                    c,
                    k,
                    (x, -9.0 + j as f32 * 2.6, x, 7.0 - j as f32 * 0.6),
                    0.8,
                    faint,
                );
            }
        }
        5 => {
            rect_stroke(b, c, k, (-13.0, -7.0, 26.0, 14.0, 1.5), 1.3, ink);
            b.circle_stroke(c, 3.2 * k, 1.1 * k, ink);
        }
        _ => {
            let mut p = vec![q(c, k, -14.0, -4.0)];
            quad(
                &mut p,
                q(c, k, -14.0, -4.0),
                q(c, k, -13.0, 9.0),
                q(c, k, 0.0, 9.0),
                8,
            );
            quad(
                &mut p,
                q(c, k, 0.0, 9.0),
                q(c, k, 13.0, 9.0),
                q(c, k, 14.0, -4.0),
                8,
            );
            p.push(q(c, k, -14.0, -4.0));
            b.polyline(&p, 1.3 * k, ink);
            let mut s = vec![q(c, k, -9.0, -4.0)];
            quad(
                &mut s,
                q(c, k, -9.0, -4.0),
                q(c, k, 0.0, 4.0),
                q(c, k, 9.0, -4.0),
                8,
            );
            b.polyline(&s, 0.8 * k, crate::kit::color::with_alpha(ink, 0.7));
        }
    }
}
