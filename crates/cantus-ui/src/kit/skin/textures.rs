//! Seamless tiles for the materials' and the displays' fine textures (round 32, ADR 0074):
//! brushed grain, vinyl amp covering's pebbles, carbon weave, paper fibre, wood grain, a CRT's scan lines,
//! a VFD's mesh.
//!
//! Each tile is computed once, procedurally, at the screen's own pixels (one texel per
//! physical pixel, so it is crisp at every window scale and every display density) into
//! the kit's layer atlas, and laid over a surface as a grid of quads. A tile holds only
//! light and shade — white or black, by alpha — so one tile serves every colour: the
//! light is tinted by the theme's `light` token where it is drawn.

use super::super::brush::Brush;
use super::super::cache;
use egui::{Color32, Pos2, Rect, Vec2};
use std::f32::consts::TAU;

/// A texture.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Tile {
    Brushed,
    Tolex,
    /// fx3:tabula — the vinyl's pebbles at half the size, more gently lit.
    TolexFine,
    Carbon,
    Paper,
    Wood,
    /// Wood with paper's fibre in it, a fifth as strong: the wood material's two tiles as
    /// one, so its surfaces lay one grid of quads.
    Varnished,
    /// A CRT's scan lines.
    Scan,
    /// A vacuum-fluorescent display's mesh.
    Mesh,
    /// Round 51: a fine speck — powder coat, paper fibre, enamel, a lacquer's flake: round
    /// flecks 0.25–0.75 points across, one in ten square points, six in ten lit (the tint)
    /// and four in ten shade, scattered as the boards' `grain` scatters them. Unlike the
    /// other tiles it is drawn in points, not texels (its flecks keep their size at every
    /// density), and kept in the atlas as one tile, not a patch: 96² texels at 1 pixel a
    /// point, 192² at 2 — a seventh and a half of a `TolexFine` patch's 256².
    Speck,
    /// Round 51: carbon twill as Tonsor's board weaves it — 20 × 20 points, four by four
    /// threads, two over and two under, each lit along its length, the warp catching more of
    /// it. Drawn in points, and light only: how far a texel is from the weave's darkest
    /// thread (0) to its brightest (1), so it is laid over the dark in the bright's colour.
    Twill,
    /// Round 51: a speaker's cloth as Fluctus's board weaves it — 8 × 8 points, one thread over
    /// and one under, each lit along its back. Drawn in points and light only, as the twill:
    /// laid over the thread's shade in the colour of its light.
    Cloth,
}

/// The tile's size in texels (physical pixels) — the speck's at 1 pixel a point.
fn size(t: Tile) -> (usize, usize) {
    match t {
        Tile::Wood | Tile::Varnished => (256, 128),
        Tile::Speck => (SPECK_PT as usize, SPECK_PT as usize),
        Tile::Twill => (TWILL_PT as usize, TWILL_PT as usize),
        Tile::Cloth => (CLOTH_PT as usize, CLOTH_PT as usize),
        _ => (128, 128),
    }
}

/// The speck tile's period, in points.
const SPECK_PT: f32 = 96.0;
/// The speck's lattice: one fleck at most per cell of `SPECK_CELL` points, with chance
/// `SPECK_P` (0.225 / 2.25 pt² = one in ten square points), anywhere in its cell.
const SPECK_CELL: f32 = 1.5;
const SPECK_P: f32 = 0.225;

/// The twill's period and one thread's width, in points.
const TWILL_PT: f32 = 20.0;
const THREAD_PT: f32 = 5.0;

/// The cloth's period and one thread's width, in points.
const CLOTH_PT: f32 = 8.0;
const YARN_PT: f32 = 4.0;

/// The tile's size in texels at `ppp` physical pixels a point.
fn texels(t: Tile, ppp: f32) -> (usize, usize) {
    match t {
        Tile::Speck => {
            let n = (SPECK_PT * ppp).round().max(SPECK_PT * 0.5) as usize;
            (n, n)
        }
        Tile::Twill => {
            let n = (TWILL_PT * ppp).round().max(TWILL_PT * 0.5) as usize;
            (n, n)
        }
        Tile::Cloth => {
            let n = (CLOTH_PT * ppp).round().max(CLOTH_PT * 0.5) as usize;
            (n, n)
        }
        _ => size(t),
    }
}

/// The speck tile's light (> 0) or shade (< 0) at texel (x, y) of a tile `w` texels wide:
/// each fleck's covered share of the texel (4 × 4 samples) times its strength.
fn speck(x: usize, y: usize, w: usize) -> f32 {
    let scale = w as f32 / SPECK_PT; // texels a point
    let n = (SPECK_PT / SPECK_CELL) as i32;
    let (x0, y0) = (x as f32 / scale, y as f32 / scale);
    let step = 1.0 / scale;
    let (cx, cy) = (
        ((x0 + step * 0.5) / SPECK_CELL).floor() as i32,
        ((y0 + step * 0.5) / SPECK_CELL).floor() as i32,
    );
    let mut v = 0.0;
    for j in cy - 1..=cy + 1 {
        for i in cx - 1..=cx + 1 {
            let (hi, hj) = (i.rem_euclid(n), j.rem_euclid(n));
            if hash(hi, hj, 51) >= SPECK_P {
                continue;
            }
            let fx = (i as f32 + hash(hi, hj, 52)) * SPECK_CELL;
            let fy = (j as f32 + hash(hi, hj, 53)) * SPECK_CELL;
            let r = 0.25 + 0.5 * hash(hi, hj, 54);
            if fx + r < x0 || fx - r > x0 + step || fy + r < y0 || fy - r > y0 + step {
                continue;
            }
            let mut hit = 0;
            for sy in 0..4 {
                for sx in 0..4 {
                    let px = x0 + (sx as f32 + 0.5) * step * 0.25 - fx;
                    let py = y0 + (sy as f32 + 0.5) * step * 0.25 - fy;
                    if px * px + py * py <= r * r {
                        hit += 1;
                    }
                }
            }
            let strength = 0.3 + 0.7 * hash(hi, hj, 55);
            let sign = if hash(hi, hj, 56) < 0.6 { 1.0 } else { -1.0 };
            v += sign * strength * hit as f32 / 16.0;
        }
    }
    v
}

/// The twill's light at texel (x, y) of a tile `w` texels wide: the mean of 3 × 3 samples.
fn twill(x: usize, y: usize, w: usize) -> f32 {
    let step = TWILL_PT / w as f32;
    let mut sum = 0.0;
    for j in 0..3 {
        for i in 0..3 {
            let px = (x as f32 + (i as f32 + 0.5) / 3.0) * step;
            let py = (y as f32 + (j as f32 + 0.5) / 3.0) * step;
            sum += thread(px, py);
        }
    }
    sum / 9.0
}

/// The twill's light at (x, y) points: a float two threads long, lit across its width, dark
/// at its edges; the ground shows in the hair between two floats.
fn thread(x: f32, y: f32) -> f32 {
    /// Where the weave's own body stands between its darkest and its brightest.
    const GROUND: f32 = 0.28;
    let across = |t: f32, side: f32, top: f32| {
        let d = (t - 0.5).abs() * 2.0; // 0 on the thread's middle, 1 at its edge
        if d < 0.64 {
            top + (side - top) * d / 0.64
        } else {
            side * (1.0 - d) / 0.36
        }
    };
    let (c, r) = ((x / THREAD_PT) as i32, (y / THREAD_PT) as i32);
    let (fx, fy) = (x - c as f32 * THREAD_PT, y - r as f32 * THREAD_PT);
    // Cells 0 and 1 of the diagonal are a warp float (down), 2 and 3 a weft float (across).
    let (wide, long, side, top) = match (c + r).rem_euclid(4) {
        0 => (fx, fy, 0.36, 1.0),
        1 => (fx, fy + THREAD_PT, 0.36, 1.0),
        2 => (fy, fx, 0.28, 0.48),
        _ => (fy, fx + THREAD_PT, 0.28, 0.48),
    };
    let t = (wide - 0.2) / (THREAD_PT - 0.4);
    if !(0.0..=1.0).contains(&t) || !(0.3..=2.0 * THREAD_PT - 0.3).contains(&long) {
        return GROUND;
    }
    across(t, side, top)
}

/// The cloth's light at texel (x, y) of a tile `w` texels wide: the mean of 3 × 3 samples.
fn cloth(x: usize, y: usize, w: usize) -> f32 {
    let step = CLOTH_PT / w as f32;
    let mut sum = 0.0;
    for j in 0..3 {
        for i in 0..3 {
            let px = (x as f32 + (i as f32 + 0.5) / 3.0) * step;
            let py = (y as f32 + (j as f32 + 0.5) / 3.0) * step;
            sum += yarn(px, py);
        }
    }
    sum / 9.0
}

/// The cloth's light at (x, y) points: a thread down where the cells' sum is even, one across
/// where it is odd and a quarter less lit; dark in the hair between two.
fn yarn(x: f32, y: f32) -> f32 {
    let (c, r) = ((x / YARN_PT) as i32, (y / YARN_PT) as i32);
    let (fx, fy) = (x - c as f32 * YARN_PT, y - r as f32 * YARN_PT);
    let (across, middle, top) = if (c + r) % 2 == 0 {
        (fx, 0.5, 1.0)
    } else {
        (fy, 0.45, 0.76)
    };
    let t = (across - 0.3) / (YARN_PT - 0.6);
    if !(0.0..=1.0).contains(&t) {
        0.0
    } else if t < middle {
        top * t / middle
    } else {
        top * (1.0 - t) / (1.0 - middle)
    }
}

/// A hash of a lattice point to 0…1.
fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32)
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add((y as u32).wrapping_mul(0x85EB_CA77))
        .wrapping_add(seed.wrapping_mul(0xC2B2_AE3D));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h & 0x00FF_FFFF) as f32 / 16_777_216.0
}

fn smooth(t: f32) -> f32 {
    t * t * (3.0 - 2.0 * t)
}

/// Value noise that repeats every `px` × `py` lattice cells, at (x, y) in cells.
fn noise(x: f32, y: f32, px: i32, py: i32, seed: u32) -> f32 {
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (smooth(x - x0), smooth(y - y0));
    let (ix, iy) = (x0 as i32, y0 as i32);
    let at = |i: i32, j: i32| hash(i.rem_euclid(px), j.rem_euclid(py), seed);
    let a = at(ix, iy) + (at(ix + 1, iy) - at(ix, iy)) * fx;
    let b = at(ix, iy + 1) + (at(ix + 1, iy + 1) - at(ix, iy + 1)) * fx;
    a + (b - a) * fy
}

/// The tile's light (> 0) or shade (< 0) at texel (x, y), −1…1.
fn texel(t: Tile, x: usize, y: usize, w: usize, h: usize) -> f32 {
    let (xf, yf) = (x as f32, y as f32);
    match t {
        Tile::Varnished => {
            let (pw, ph) = size(Tile::Paper);
            texel(Tile::Wood, x, y, w, h) + 0.2 * texel(Tile::Paper, x % pw, y % ph, pw, ph)
        }
        Tile::Brushed => {
            // Each row a streak of its own, varying slowly along it.
            let row = hash(0, y as i32, 11) * 2.0 - 1.0;
            let along = noise(xf / 16.0, yf * 0.5, (w / 16) as i32, h as i32, 12) * 2.0 - 1.0;
            let fine = hash(x as i32, y as i32, 13) * 2.0 - 1.0;
            0.55 * row + 0.30 * along * row.abs().max(0.3) + 0.15 * fine
        }
        Tile::Tolex => {
            // Pebbles: two scales of noise, lit from the top left.
            // Lattices that divide the tile, so it repeats exactly.
            let hgt = |x: f32, y: f32| {
                0.45 * noise(x / 4.0, y / 4.0, (w / 4) as i32, (h / 4) as i32, 21)
                    + 0.55 * noise(x / 2.0, y / 2.0, (w / 2) as i32, (h / 2) as i32, 22)
            };
            let wrap = |v: f32, n: usize| v.rem_euclid(n as f32);
            let a = hgt(xf, yf);
            let b = hgt(wrap(xf + 1.0, w), wrap(yf + 1.0, h));
            ((a - b) * 6.0).clamp(-1.0, 1.0)
        }
        // fx3:tabula
        Tile::TolexFine => {
            let hgt = |x: f32, y: f32| {
                0.40 * noise(x / 2.0, y / 2.0, (w / 2) as i32, (h / 2) as i32, 23)
                    + 0.60 * noise(x, y, w as i32, h as i32, 24)
            };
            let wrap = |v: f32, n: usize| v.rem_euclid(n as f32);
            let a = hgt(xf, yf);
            let b = hgt(wrap(xf + 1.0, w), wrap(yf + 1.0, h));
            ((a - b) * 3.5).clamp(-1.0, 1.0)
        }
        Tile::Carbon => {
            // A 2/2 twill: tows 8 texels wide, over two and under two, each lit across.
            let (cx, cy) = (x / 8, y / 8);
            let (fx, fy) = ((x % 8) as f32 / 8.0, (y % 8) as f32 / 8.0);
            let across = if (cx + cy) % 4 < 2 { fy } else { fx };
            let bulge = 1.0 - ((across - 0.5).abs() * 2.0).powi(2);
            let edge = if (cx + cy) % 4 < 2 { 0.0 } else { -0.15 };
            (bulge - 0.55) * 0.9 + edge
        }
        Tile::Paper => {
            let n = noise(xf / 4.0, yf / 4.0, (w / 4) as i32, (h / 4) as i32, 31) * 2.0 - 1.0;
            let f = noise(xf / 32.0, yf / 8.0, (w / 32) as i32, (h / 8) as i32, 32) * 2.0 - 1.0;
            0.6 * n + 0.4 * f
        }
        Tile::Wood => {
            // Grain lines that wander with x (whole periods across the tile) and bunch
            // and spread down it (whole periods down it): seamless both ways.
            let u = xf / w as f32;
            let v = yf / h as f32;
            let wander = 5.0 * (TAU * u).sin()
                + 2.5 * (TAU * 3.0 * u + 1.3).sin()
                + 1.2 * (TAU * 7.0 * u + 0.4).sin();
            let bunch = 4.0 * (TAU * 2.0 * v).sin();
            let pos = (yf + wander + bunch) / 8.0;
            let d = (pos - pos.floor() - 0.5).abs() * 2.0;
            let line = 1.0 - smooth((d / 0.35).min(1.0));
            let fleck = noise(xf / 32.0, yf / 4.0, (w / 32) as i32, (h / 4) as i32, 41);
            -0.75 * line + 0.25 * (fleck - 0.5)
        }
        Tile::Scan => {
            if y % 2 == 1 {
                -0.55
            } else {
                0.0
            }
        }
        Tile::Mesh => {
            if x.is_multiple_of(3) || y.is_multiple_of(3) {
                -0.7
            } else {
                0.0
            }
        }
        Tile::Speck => speck(x, y, w),
        Tile::Twill => twill(x, y, w),
        Tile::Cloth => cloth(x, y, w),
    }
}

/// The most light and the most shade any texel of `t` holds (0…1 each): what a tile can
/// do to the colour under it at full strength (`materials::extremes`). Computed once.
pub fn reach(t: Tile) -> (f32, f32) {
    use std::sync::OnceLock;
    static REACH: OnceLock<[(f32, f32); 12]> = OnceLock::new();
    let all = REACH.get_or_init(|| {
        ALL.map(|t| {
            let (w, h) = size(t);
            let (mut hi, mut lo) = (0.0f32, 0.0f32);
            for y in 0..h {
                for x in 0..w {
                    let v = texel(t, x, y, w, h).clamp(-1.0, 1.0);
                    hi = hi.max(v);
                    lo = lo.min(v);
                }
            }
            (hi, -lo)
        })
    });
    all[ALL.iter().position(|a| *a == t).unwrap_or(0)]
}

/// Every tile.
pub const ALL: [Tile; 12] = [
    Tile::Brushed,
    Tile::Tolex,
    Tile::TolexFine, // fx3:tabula
    Tile::Carbon,
    Tile::Paper,
    Tile::Wood,
    Tile::Varnished,
    Tile::Scan,
    Tile::Mesh,
    Tile::Speck,
    Tile::Twill,
    Tile::Cloth,
];

/// The side of the patch a tile is laid in, at least: the tile repeated to fill it, so a
/// large surface lays a quarter (or less) of the quads a tile alone would take.
const PATCH: usize = 256;

/// The patch of `t` kept in the atlas at `ppp`: whole tiles, so it repeats as they do. The
/// speck is kept as one tile — its texels are what the atlas has least of.
fn patch(t: Tile, ppp: f32) -> (usize, usize) {
    let (w, h) = texels(t, ppp);
    if t == Tile::Speck {
        return (w, h);
    }
    (w * PATCH.div_ceil(w), h * PATCH.div_ceil(h))
}

/// The tile's patch's uv in the atlas, rasterised the first time.
fn tile_uv(b: &mut Brush, t: Tile) -> Option<(Rect, Vec2)> {
    let (tw, th) = texels(t, b.ppp());
    let (w, h) = patch(t, b.ppp());
    let key = cache::key(("skin-tile", t, w, h));
    let uv = b.layer(key, w, h, |pix| {
        let data = pix.pixels_mut();
        for y in 0..h {
            for x in 0..w {
                let v = texel(t, x % tw, y % th, tw, th).clamp(-1.0, 1.0);
                let a = (v.abs() * 255.0).round() as u8;
                let c = if v >= 0.0 { a } else { 0 };
                if let Some(p) = tiny_skia::PremultipliedColorU8::from_rgba(c, c, c, a) {
                    data[y * w + x] = p;
                }
            }
        }
    })?;
    Some((uv, Vec2::new(w as f32, h as f32)))
}

/// Lay tile `t` over `rect`, its light tinted `light` and its shade black, at `alpha`.
/// The grid starts at the rect's top left; partial tiles at its right and bottom take the
/// matching part of the tile.
pub fn lay(b: &mut Brush, rect: Rect, t: Tile, light: Color32, alpha: f32) {
    if alpha <= 0.0 || rect.width() <= 0.0 || rect.height() <= 0.0 {
        return;
    }
    let Some((uv, texels)) = tile_uv(b, t) else {
        return;
    };
    let side = texels / b.ppp();
    let tint = super::super::color::with_alpha(light, alpha);
    let rect = b.snap_rect(rect);
    let mut y = rect.top();
    while y < rect.bottom() - 0.01 {
        let hgt = side.y.min(rect.bottom() - y);
        let mut x = rect.left();
        while x < rect.right() - 0.01 {
            let wid = side.x.min(rect.right() - x);
            let part = Rect::from_min_size(
                uv.min,
                Vec2::new(uv.width() * wid / side.x, uv.height() * hgt / side.y),
            );
            b.image(
                Rect::from_min_size(Pos2::new(x, y), Vec2::new(wid, hgt)),
                part,
                tint,
            );
            x += wid;
        }
        y += hgt;
    }
}

/// [`lay`] over a rounded rect: the corners' squares are left out, so nothing shows past
/// the curve.
pub fn lay_rounded(b: &mut Brush, rect: Rect, r: f32, t: Tile, light: Color32, alpha: f32) {
    let r = r.min(rect.width() * 0.5).min(rect.height() * 0.5).max(0.0);
    if r < 0.5 {
        lay(b, rect, t, light, alpha);
        return;
    }
    let r = b.snap(r);
    lay(
        b,
        Rect::from_min_max(
            Pos2::new(rect.left(), rect.top() + r),
            Pos2::new(rect.right(), rect.bottom() - r),
        ),
        t,
        light,
        alpha,
    );
    for (top, bottom) in [
        (rect.top(), rect.top() + r),
        (rect.bottom() - r, rect.bottom()),
    ] {
        lay(
            b,
            Rect::from_min_max(
                Pos2::new(rect.left() + r, top),
                Pos2::new(rect.right() - r, bottom),
            ),
            t,
            light,
            alpha,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The speck is drawn in points: at 1, 1.5 and 2 pixels a point its flecks cover the
    /// same share of the surface (the boards' `grain`: about a twelfth), six in ten of that
    /// lit, and its tile is the period in points.
    #[test]
    fn the_speck_keeps_its_flecks_in_points_at_every_density() {
        let mut shares = Vec::new();
        for ppp in [1.0f32, 1.5, 2.0] {
            let (w, h) = texels(Tile::Speck, ppp);
            assert_eq!((w, h), patch(Tile::Speck, ppp));
            assert_eq!(w, (SPECK_PT * ppp) as usize);
            let (mut lit, mut shade) = (0.0f32, 0.0f32);
            for y in 0..h {
                for x in 0..w {
                    let v = speck(x, y, w);
                    if v > 0.0 {
                        lit += v;
                    } else {
                        shade -= v;
                    }
                }
            }
            let n = (w * h) as f32;
            shares.push(((lit + shade) / n, lit / (lit + shade)));
        }
        for (cover, lit) in &shares {
            // 0.1 flecks a square point × π r² (r 0.25–0.75) × strength 0.65 ≈ 0.055.
            assert!((0.04..0.07).contains(cover), "{shares:?}");
            assert!((0.5..0.7).contains(lit), "{shares:?}");
        }
        let (a, b) = (shares[0].0, shares[2].0);
        assert!((a - b).abs() < 0.1 * a, "{shares:?}");
    }

    /// The twill is two over and two under: a warp float is two threads long down, the weft
    /// between them two across; it keeps its 20 points at every density, holds light only,
    /// and is its own tile (`Carbon`, which other faces wear, is not it).
    #[test]
    fn the_twill_is_two_over_two_under_in_points() {
        for ppp in [1.0f32, 1.25, 1.5, 2.0] {
            let (w, h) = texels(Tile::Twill, ppp);
            assert_eq!((w, h), ((20.0 * ppp) as usize, (20.0 * ppp) as usize));
            for y in 0..h {
                for x in 0..w {
                    let v = twill(x, y, w);
                    assert!((0.0..=1.0).contains(&v), "{ppp} {x},{y}: {v}");
                }
            }
        }
        for r in 0..4 {
            for c in 0..4 {
                let v = thread(c as f32 * 5.0 + 2.5, r as f32 * 5.0 + 2.5);
                let warp = (c + r) % 4 < 2;
                assert!(
                    (v - if warp { 1.0 } else { 0.48 }).abs() < 1e-3,
                    "{c},{r}: {v}"
                );
            }
        }
        // Down a warp float its light holds across the two threads it passes over.
        for y in [2.5, 4.9, 5.1, 7.5] {
            assert!(thread(2.5, y) > 0.999, "{y}: {}", thread(2.5, y));
        }
        assert!(thread(2.5, 10.1) < 0.5, "then it goes under");
    }

    /// The cloth is one over and one under: a thread down and a thread across take turns, the
    /// one across a quarter less lit; it keeps its 8 points at every density and holds light
    /// only.
    #[test]
    fn the_cloth_is_one_over_one_under_in_points() {
        for ppp in [1.0f32, 1.25, 1.5, 2.0] {
            let (w, h) = texels(Tile::Cloth, ppp);
            assert_eq!((w, h), ((8.0 * ppp) as usize, (8.0 * ppp) as usize));
            for y in 0..h {
                for x in 0..w {
                    let v = cloth(x, y, w);
                    assert!((0.0..=1.0).contains(&v), "{ppp} {x},{y}: {v}");
                }
            }
        }
        for (c, r) in [(0, 0), (1, 1)] {
            let (x, y) = (c as f32 * 4.0, r as f32 * 4.0);
            assert!(yarn(x + 2.0, y + 0.2) > 0.99, "a thread down is lit whole");
            assert!(yarn(x + 0.2, y + 2.0) < 0.01, "and dark at its edge");
        }
        for (c, r) in [(1, 0), (0, 1)] {
            let (x, y) = (c as f32 * 4.0, r as f32 * 4.0);
            let v = yarn(x + 0.2, y + 0.3 + 3.4 * 0.45);
            assert!((v - 0.76).abs() < 0.01, "a thread across, less lit: {v}");
        }
    }

    #[test]
    fn every_tile_repeats_without_a_seam() {
        for t in ALL {
            let (w, h) = size(t);
            // Across the seam, neighbours differ no more than neighbours inside do.
            let mut inside = 0.0f32;
            let mut seam = 0.0f32;
            for y in 0..h {
                inside =
                    inside.max((texel(t, w / 2, y, w, h) - texel(t, w / 2 - 1, y, w, h)).abs());
                seam = seam.max((texel(t, 0, y, w, h) - texel(t, w - 1, y, w, h)).abs());
            }
            assert!(
                seam <= inside + 0.35,
                "{t:?}: a seam across x ({seam} vs {inside})"
            );
            let (mut inside, mut seam) = (0.0f32, 0.0f32);
            for x in 0..w {
                inside =
                    inside.max((texel(t, x, h / 2, w, h) - texel(t, x, h / 2 - 1, w, h)).abs());
                seam = seam.max((texel(t, x, 0, w, h) - texel(t, x, h - 1, w, h)).abs());
            }
            assert!(
                seam <= inside + 0.35,
                "{t:?}: a seam down y ({seam} vs {inside})"
            );
        }
    }
}
