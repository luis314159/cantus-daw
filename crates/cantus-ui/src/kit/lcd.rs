//! The top bar's readouts as LCDs (round 44, the owner: FL's tempo and position, "máxima
//! calidad y detalle"): a sunken glass — the well's edge, a light falling from above, a
//! shadow inside its top edge — and, for the *Segments* face, seven-segment digits drawn as
//! vectors, their unlit segments ghosts, a faint glow round the lit ones in a dark theme.

use super::brush::{Brush, Fill};
use super::color::{mix, opaque, shade, with_alpha};
use super::Style;
use egui::{Color32, Pos2, Rect};

/// Paint a glass in `r`; returns its colour at the middle (for the inks that sit on it).
pub fn glass(b: &mut Brush, r: Rect, s: &Style) -> Color32 {
    let t = &s.t;
    let px = b.px();
    let rad = s.r(4.0);
    let base = opaque(t.well);
    super::cap::well_body(b, r, rad, s, base, 1.0);
    // Lit a hair from above in a dark theme; in a light one the glass is a shade under the
    // bar, its foot a touch lighter.
    let (top, bottom) = if t.dark {
        (shade(base, 0.035), shade(base, -0.035))
    } else {
        (shade(base, -0.045), shade(base, 0.015))
    };
    let inner = b.snap_rect(r.shrink(px));
    b.rrect(inner, (rad - px).max(0.0), Fill::V(top, bottom));
    // The shadow the edge casts inside, along the top.
    b.hline(
        inner.left() + rad,
        inner.right() - rad,
        inner.top() + px,
        px,
        with_alpha(opaque(t.inner_shadow), if t.dark { 0.75 } else { 0.30 }),
    );
    mix(top, bottom, 0.5)
}

/// Which of a digit's seven segments are lit: a b c d e f g.
fn lit(ch: char) -> &'static str {
    match ch {
        '0' => "abcdef",
        '1' => "bc",
        '2' => "abdeg",
        '3' => "abcdg",
        '4' => "bcfg",
        '5' => "acdfg",
        '6' => "acdefg",
        '7' => "abc",
        '8' => "abcdefg",
        '9' => "abcdfg",
        '-' => "g",
        _ => "",
    }
}

/// A digit's width for a height `h`.
fn digit_w(h: f32) -> f32 {
    h * 0.50
}

/// The space after a digit.
fn digit_gap(h: f32) -> f32 {
    h * 0.12
}

/// The width `text` takes in segments `h` tall (digits, '.', ':', '-').
pub fn width(text: &str, h: f32) -> f32 {
    text.chars()
        .map(|c| match c {
            '.' => h * 0.14 + digit_gap(h) * 0.6,
            ':' => h * 0.16 + digit_gap(h),
            _ => digit_w(h) + digit_gap(h),
        })
        .sum::<f32>()
        - digit_gap(h)
}

/// The seven segments of a digit whose left edge is `x` and baseline `base`, `h` tall:
/// hexagons, a hair apart.
fn segments_of(x: f32, base: f32, h: f32) -> [(char, [Pos2; 6]); 7] {
    let w = digit_w(h);
    let t = h * 0.13;
    let gap = t * 0.28;
    let (lx, rx) = (x + t / 2.0, x + w - t / 2.0);
    let (ty, my, by) = (base - h + t / 2.0, base - h / 2.0, base - t / 2.0);
    let hseg = |x1: f32, x2: f32, y: f32| {
        let (x1, x2) = (x1 + gap, x2 - gap);
        [
            Pos2::new(x1, y),
            Pos2::new(x1 + t / 2.0, y - t / 2.0),
            Pos2::new(x2 - t / 2.0, y - t / 2.0),
            Pos2::new(x2, y),
            Pos2::new(x2 - t / 2.0, y + t / 2.0),
            Pos2::new(x1 + t / 2.0, y + t / 2.0),
        ]
    };
    let vseg = |xx: f32, y1: f32, y2: f32| {
        let (y1, y2) = (y1 + gap, y2 - gap);
        [
            Pos2::new(xx, y1),
            Pos2::new(xx + t / 2.0, y1 + t / 2.0),
            Pos2::new(xx + t / 2.0, y2 - t / 2.0),
            Pos2::new(xx, y2),
            Pos2::new(xx - t / 2.0, y2 - t / 2.0),
            Pos2::new(xx - t / 2.0, y1 + t / 2.0),
        ]
    };
    [
        ('a', hseg(lx, rx, ty)),
        ('b', vseg(rx, ty, my)),
        ('c', vseg(rx, my, by)),
        ('d', hseg(lx, rx, by)),
        ('e', vseg(lx, my, by)),
        ('f', vseg(lx, ty, my)),
        ('g', hseg(lx, rx, my)),
    ]
}

/// Paint `text` in segments `h` tall from `x` on `base`: `on` for the lit segments,
/// `ghost` for the unlit; in a dark theme a glow of `on` round the lit ones. Returns the x
/// after it.
#[allow(clippy::too_many_arguments)]
pub fn paint(
    b: &mut Brush,
    x: f32,
    base: f32,
    h: f32,
    text: &str,
    on: Color32,
    ghost: Color32,
    s: &Style,
) -> f32 {
    let mut x = x;
    let glow = s.t.dark;
    for c in text.chars() {
        match c {
            '.' => {
                let r = h * 0.07;
                b.circle(Pos2::new(x + r, base - r), r, Fill::Solid(on));
                x += h * 0.14 + digit_gap(h) * 0.6;
            }
            ':' => {
                let r = h * 0.07;
                for y in [base - h * 0.28, base - h * 0.72] {
                    b.circle(Pos2::new(x + r, y), r, Fill::Solid(on));
                }
                x += h * 0.16 + digit_gap(h);
            }
            _ => {
                let segs = segments_of(x, base, h);
                let lit = lit(c);
                if glow {
                    // The light round a lit segment: the same shape a third larger, faint.
                    for (name, poly) in &segs {
                        if lit.contains(*name) {
                            let cx = poly.iter().map(|p| p.x).sum::<f32>() / 6.0;
                            let cy = poly.iter().map(|p| p.y).sum::<f32>() / 6.0;
                            let big: Vec<Pos2> = poly
                                .iter()
                                .map(|p| Pos2::new(cx + (p.x - cx) * 1.35, cy + (p.y - cy) * 1.6))
                                .collect();
                            b.polygon(&big, with_alpha(on, 0.10));
                        }
                    }
                }
                for (name, poly) in &segs {
                    b.polygon(poly, if lit.contains(*name) { on } else { ghost });
                }
                x += digit_w(h) + digit_gap(h);
            }
        }
    }
    x - digit_gap(h)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_digit_lights_its_own_segments_and_eight_lights_all() {
        assert_eq!(lit('8').len(), 7);
        assert_eq!(lit('1'), "bc");
        for c in '0'..='9' {
            assert!(!lit(c).is_empty(), "{c}");
        }
        // The width grows with the text and the height.
        assert!(width("88.888", 20.0) > width("8.8", 20.0));
        assert!(width("8", 30.0) > width("8", 20.0));
    }
}
