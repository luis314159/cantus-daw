//! The kit's name painted on the bass drum's front head (round 49, the Proscenium face): the
//! letters' outlines, from the interface's own face, cut into flat quads lying in the head's
//! plane — so both pictures (Drawn and Photographic) paint it as part of the drum, in any
//! room and at any size, and it turns and reflects with it.

use super::geo::{v, V3};
use skrifa::instance::{LocationRef, Size};
use skrifa::outline::{DrawSettings, OutlinePen};
use skrifa::{FontRef, MetadataProvider};

const FONT: &[u8] = include_bytes!("../../assets/fonts/IBMPlexSans-Regular.ttf");

/// Extra space between letters, in ems.
const TRACKING: f32 = 0.08;
/// Straight pieces a curve is cut into.
const STEPS: u32 = 6;
/// The capitals' height and the widest the name may be, in head radii; how far under the
/// head's centre its middle stands (the port is up and to the right).
/// Smaller and lighter than the first cut (the board's): the whole name stands inside the
/// head's printed ring (0.71 of its radius).
pub const CAP: f32 = 0.09;
pub const MAX_WIDTH: f32 = 0.98;
pub const BELOW: f32 = 0.30;

/// A closed outline's points (font units).
type Contour = Vec<[f32; 2]>;

#[derive(Default)]
struct Pen {
    done: Vec<Contour>,
    now: Contour,
    dx: f32,
}

impl Pen {
    fn at(&self, x: f32, y: f32) -> [f32; 2] {
        [x + self.dx, y]
    }

    fn end(&mut self) {
        if self.now.len() > 2 {
            self.done.push(std::mem::take(&mut self.now));
        } else {
            self.now.clear();
        }
    }
}

impl OutlinePen for Pen {
    fn move_to(&mut self, x: f32, y: f32) {
        self.end();
        let p = self.at(x, y);
        self.now.push(p);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        let p = self.at(x, y);
        self.now.push(p);
    }

    fn quad_to(&mut self, cx: f32, cy: f32, x: f32, y: f32) {
        let a = *self.now.last().unwrap_or(&[0.0, 0.0]);
        let (c, b) = (self.at(cx, cy), self.at(x, y));
        for i in 1..=STEPS {
            let t = i as f32 / STEPS as f32;
            let u = 1.0 - t;
            self.now.push([
                u * u * a[0] + 2.0 * u * t * c[0] + t * t * b[0],
                u * u * a[1] + 2.0 * u * t * c[1] + t * t * b[1],
            ]);
        }
    }

    fn curve_to(&mut self, c0x: f32, c0y: f32, c1x: f32, c1y: f32, x: f32, y: f32) {
        let a = *self.now.last().unwrap_or(&[0.0, 0.0]);
        let (c, d, b) = (self.at(c0x, c0y), self.at(c1x, c1y), self.at(x, y));
        for i in 1..=STEPS {
            let t = i as f32 / STEPS as f32;
            let u = 1.0 - t;
            let k = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
            self.now.push([
                k[0] * a[0] + k[1] * c[0] + k[2] * d[0] + k[3] * b[0],
                k[0] * a[1] + k[1] * c[1] + k[2] * d[1] + k[3] * b[1],
            ]);
        }
    }

    fn close(&mut self) {
        self.end();
    }
}

/// The name's outlines in font units (the baseline at 0, starting at x = 0), its width and
/// its capitals' height.
fn outlines(name: &str) -> Option<(Vec<Vec<Contour>>, f32, f32)> {
    let font = FontRef::new(FONT).ok()?;
    let (size, loc) = (Size::unscaled(), LocationRef::default());
    let metrics = font.metrics(size, loc);
    let cap = metrics.cap_height.unwrap_or(700.0);
    let tracking = TRACKING * metrics.units_per_em as f32;
    let advances = font.glyph_metrics(size, loc);
    let glyphs = font.outline_glyphs();
    let chars = font.charmap();
    let mut pen = Pen::default();
    let mut letters: Vec<Vec<Contour>> = Vec::new();
    let mut x = 0.0;
    for (i, ch) in name.chars().enumerate() {
        let Some(id) = chars.map(ch) else { continue };
        if i > 0 {
            x += tracking;
        }
        pen.dx = x;
        if let Some(g) = glyphs.get(id) {
            g.draw(DrawSettings::unhinted(size, loc), &mut pen).ok()?;
            pen.end();
            let one = std::mem::take(&mut pen.done);
            if !one.is_empty() {
                letters.push(one);
            }
        }
        x += advances.advance_width(id).unwrap_or(0.0);
    }
    (x > 0.0 && cap > 0.0).then_some((letters, x, cap))
}

/// The inside of `contours` (non-zero winding) as quads with two level sides: the letters
/// cut into bands at every vertex's height of that letter alone, the bands that go on as
/// one straight piece joined.
fn bands(contours: &[Contour]) -> Vec<[[f32; 2]; 4]> {
    let mut edges = Vec::new();
    let mut levels = Vec::new();
    for c in contours {
        for i in 0..c.len() {
            let (a, b) = (c[i], c[(i + 1) % c.len()]);
            levels.push(a[1]);
            if (a[1] - b[1]).abs() > 1e-3 {
                let (lo, hi, wind) = if a[1] < b[1] { (a, b, 1) } else { (b, a, -1) };
                edges.push((lo, hi, wind));
            }
        }
    }
    levels.sort_by(f32::total_cmp);
    levels.dedup_by(|a, b| (*a - *b).abs() < LEVEL_GAP);
    let mut out = Vec::new();
    for w in levels.windows(2) {
        let (y0, y1) = (w[0], w[1]);
        let mid = 0.5 * (y0 + y1);
        let x_at = |lo: [f32; 2], hi: [f32; 2], y: f32| {
            lo[0] + (hi[0] - lo[0]) * ((y - lo[1]) / (hi[1] - lo[1]))
        };
        let mut cross: Vec<(f32, f32, f32, i32)> = edges
            .iter()
            .filter(|(lo, hi, _)| lo[1] <= mid && hi[1] > mid)
            .map(|&(lo, hi, wind)| {
                (
                    x_at(lo, hi, mid),
                    x_at(lo, hi, y0.max(lo[1])),
                    x_at(lo, hi, y1.min(hi[1])),
                    wind,
                )
            })
            .collect();
        cross.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut winding = 0;
        let mut left = (0.0, 0.0);
        for (_, at0, at1, wind) in cross {
            if winding == 0 {
                left = (at0, at1);
            }
            winding += wind;
            if winding == 0 {
                out.push([[left.0, y0], [at0, y0], [at1, y1], [left.1, y1]]);
            }
        }
    }
    merge(out)
}

/// Heights closer than this (font units) are one cut: finer slivers are not seen.
const LEVEL_GAP: f32 = 6.0;

/// Join a band to the one under it when it goes on along the same two edges.
fn merge(bands: Vec<[[f32; 2]; 4]>) -> Vec<[[f32; 2]; 4]> {
    let mut out: Vec<[[f32; 2]; 4]> = Vec::with_capacity(bands.len());
    'next: for q in bands {
        for o in out.iter_mut().rev() {
            // `o` ends at the height `q` starts at, edge to edge, and both edges keep their
            // slope.
            let (dy_o, dy_q) = (o[2][1] - o[0][1], q[2][1] - q[0][1]);
            if (o[2][1] - q[0][1]).abs() > 1e-3 || dy_o <= 0.0 || dy_q <= 0.0 {
                continue;
            }
            let joined = |a: [f32; 2], b: [f32; 2], c: [f32; 2], d: [f32; 2]| {
                // o's edge a→b meets q's edge c→d at b = c, with the same slope.
                (b[0] - c[0]).abs() < 0.5
                    && ((b[0] - a[0]) / dy_o - (d[0] - c[0]) / dy_q).abs() < 0.02
            };
            if joined(o[1], o[2], q[1], q[2]) && joined(o[0], o[3], q[0], q[3]) {
                o[2] = q[2];
                o[3] = q[3];
                continue 'next;
            }
        }
        out.push(q);
    }
    out
}

/// The name's bands in head radii, the head's centre at the origin and the name's middle
/// `BELOW` under it: x to the reader's right, y up. Made once per name.
fn local(name: &str) -> std::sync::Arc<Vec<[[f32; 2]; 4]>> {
    use std::sync::{Arc, Mutex};
    type Made = Vec<(String, Arc<Vec<[[f32; 2]; 4]>>)>;
    static MADE: Mutex<Made> = Mutex::new(Vec::new());
    let mut made = MADE.lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, q)) = made.iter().find(|(n, _)| n == name) {
        return q.clone();
    }
    let q = Arc::new(match outlines(name) {
        Some((letters, width, cap)) => {
            let scale = (CAP / cap).min(MAX_WIDTH / width);
            let at = |p: [f32; 2]| {
                [
                    (p[0] - 0.5 * width) * scale,
                    (p[1] - 0.5 * cap) * scale - BELOW,
                ]
            };
            letters
                .iter()
                .flat_map(|l| bands(l))
                .map(|q| [at(q[0]), at(q[1]), at(q[2]), at(q[3])])
                .collect()
        }
        None => Vec::new(),
    });
    if made.len() >= 8 {
        made.remove(0);
    }
    made.push((name.to_string(), q.clone()));
    q
}

/// The painted name on a front head of radius `r` at `centre` facing `n`, standing `lift`
/// (cm) off it: flat quads in the scene's space, reading left to right to who faces the
/// head. Empty for a head that faces the sky or for a name with no letters.
pub fn quads(name: &str, centre: V3, n: V3, r: f32, lift: f32) -> Vec<[V3; 4]> {
    let n = n.norm();
    let world_up = v(0.0, 1.0, 0.0);
    let up = world_up - n * world_up.dot(n);
    if up.dot(up) < 0.04 {
        return Vec::new();
    }
    let up = up.norm();
    let right = up.cross(n).norm();
    let origin = centre + n * lift;
    let place = |p: [f32; 2]| origin + right * (p[0] * r) + up * (p[1] * r);
    local(name)
        .iter()
        .map(|q| [place(q[0]), place(q[1]), place(q[2]), place(q[3])])
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The quads' area against the point: how many of them hold it.
    fn inside(quads: &[[[f32; 2]; 4]], p: [f32; 2]) -> bool {
        quads.iter().any(|q| {
            let (y0, y1) = (q[0][1], q[2][1]);
            if p[1] < y0 || p[1] > y1 {
                return false;
            }
            let t = (p[1] - y0) / (y1 - y0).max(1e-3);
            let l = q[0][0] + (q[3][0] - q[0][0]) * t;
            let r = q[1][0] + (q[2][0] - q[1][0]) * t;
            p[0] >= l && p[0] <= r
        })
    }

    #[test]
    fn a_letter_with_a_counter_keeps_its_hole() {
        let (c, width, cap) = outlines("O").expect("the face has an O");
        let q = bands(&c[0]);
        // The middle of the O is bare; its left stem is painted.
        assert!(!inside(&q, [width * 0.5, cap * 0.5]));
        assert!(inside(&q, [width * 0.12, cap * 0.5]));
    }

    #[test]
    fn a_name_costs_a_few_hundred_quads_not_thousands() {
        let n = |name: &str| quads(name, v(0.0, 0.0, 0.0), v(0.0, 0.0, 1.0), 27.9, 0.1).len();
        let (a, b) = (n("STUDIO MAPLE"), n("A VERY LONG NAME OF A KIT INDEED"));
        assert!(a > 100 && a <= 500, "STUDIO MAPLE: {a}");
        assert!(b <= 1400, "a long name: {b}");
        // No sliver: every band is at least a hair tall in the head's own units.
        let q = local("STUDIO MAPLE");
        assert!(q.iter().all(|b| b[2][1] - b[0][1] > 0.0004));
    }

    #[test]
    fn the_name_stays_inside_the_printed_ring() {
        for name in [
            "STUDIO MAPLE",
            "JAZZ BIRCH",
            "A VERY LONG NAME OF A KIT INDEED",
        ] {
            for q in local(name).iter() {
                for p in q {
                    assert!((p[0] * p[0] + p[1] * p[1]).sqrt() < 0.71, "{name}: {p:?}");
                }
            }
        }
    }

    #[test]
    fn the_name_fits_the_head_and_reads_left_to_right() {
        let r = 27.9;
        for name in [
            "STUDIO MAPLE",
            "JAZZ BIRCH",
            "A VERY LONG NAME OF A KIT INDEED",
        ] {
            let q = quads(name, v(0.0, 30.0, 0.0), v(0.0, 0.0, 1.0), r, 0.1);
            assert!(!q.is_empty(), "{name}");
            let pts: Vec<V3> = q.iter().flatten().copied().collect();
            let lo = pts.iter().map(|p| p.x).fold(f32::MAX, f32::min);
            let hi = pts.iter().map(|p| p.x).fold(f32::MIN, f32::max);
            assert!(hi - lo <= MAX_WIDTH * r + 0.01, "{name}: {}", hi - lo);
            assert!((hi + lo).abs() < 2.0, "{name} is centred");
            // Under the head's centre, inside its rim.
            for p in &pts {
                assert!(p.y < 30.0, "{name}");
                assert!(
                    (p.x * p.x + (p.y - 30.0).powi(2)).sqrt() < r * 0.71,
                    "{name}"
                );
                assert!((p.z - 0.1).abs() < 1e-3);
            }
        }
        // The first letter stands at the left of who faces the head (+z).
        let l = quads("L I", v(0.0, 0.0, 0.0), v(0.0, 0.0, 1.0), r, 0.0);
        let widest = l
            .iter()
            .max_by(|a, b| (a[1].x - a[0].x).total_cmp(&(b[1].x - b[0].x)))
            .unwrap();
        assert!(widest[0].x < 0.0, "the L's foot is on the left");
    }
}
