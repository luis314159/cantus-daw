//! The desk's fader cap, drawn by hand (round 43, `polish`, delivery C: the owner's
//! side-by-side with FL found the cap a flat lozenge with two lines, then — at the first
//! drawing — asked for more detail and polish). A machined block standing on the strip:
//!
//! - a soft three-step shadow under it, a 1-px rim in the strip's edge;
//! - two faces: the upper one turned to the light (the theme's metal, a specular line at
//!   its top edge and a band of gloss across it), the lower one turned away (darker, the
//!   desk's light reflected near its foot, a dark lip under it);
//! - shaded across its width as a rounded body is: both sides fall into shade, a bright
//!   column stands left of centre where the light falls;
//! - a sculpted seam: each face's edge catches the light, and between them a raised rib
//!   holds the index at the exact level;
//! - the index runs past the cap on both sides, over the groove, so the level is read
//!   against the scale; in the strip's colour when the strip is chosen (held at 3:1 on the
//!   metal), and then the whole cap takes a little of that colour, as FL's does.
//!
//! Drawn once per size, colour and state into the layer atlas (ADR 0108 §2): a desk of 64
//! faders is 64 quads. **No new colour**: every colour is a theme token or a mix of two
//! (`mixer_look::Pal`).

#[path = "mixer_cap_designs.rs"]
mod designs;

use super::look::Pal;
use crate::kit::color::{ensure_contrast, mix};
use crate::kit::fader::FaderCap;
use crate::kit::Brush;
use egui::{pos2, vec2, Color32, Rect};

/// How far the index runs past each side of the cap, in points.
pub const INDEX_REACH: f32 = 3.0;

/// How much of a chosen strip's colour its cap takes.
pub const CHOSEN_TINT: f32 = 0.40;

/// The colours of one cap.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Ink {
    rim: Color32,
    face: [Color32; 4],
    catch: Color32,
    shade: Color32,
    shadow: Color32,
    index: Color32,
}

fn ink(p: &Pal, centre: Color32, hot: bool) -> Ink {
    let chosen = centre != p.ink1;
    let [hi, mid, lo] = p.metal;
    // A chosen strip's cap takes a little of its colour (FL colours the whole cap).
    let tint = |c: Color32| {
        if chosen {
            mix(c, centre, CHOSEN_TINT)
        } else {
            c
        }
    };
    let lift = |c: Color32| {
        let c = tint(c);
        if hot {
            mix(c, p.catch, 0.12)
        } else {
            c
        }
    };
    // The upper face: lit at its top, a step down at the seam; the lower face: darker just
    // under the seam, its foot catching the light the desk reflects.
    let face = [
        lift(mix(hi, p.catch, 0.30)),
        lift(mix(hi, mid, 0.55)),
        lift(mix(lo, p.edge, 0.32)),
        lift(mix(lo, mid, 0.55)),
    ];
    // The index: the strip's colour when it is chosen, else the engraving's dark; either way
    // at 3:1 on the metal it crosses.
    let index = if chosen {
        ensure_contrast(centre, face[1], 3.0)
    } else {
        p.cap_index
    };
    Ink {
        rim: p.edge,
        face,
        catch: p.catch,
        shade: p.edge,
        shadow: p.cap_shadow,
        index,
    }
}

fn ts(c: Color32, a: f32) -> tiny_skia::Color {
    let [r, g, b, al] = c.to_srgba_unmultiplied();
    tiny_skia::Color::from_rgba8(r, g, b, (al as f32 * a).round().clamp(0.0, 255.0) as u8)
}

fn rrect_path(x: f32, y: f32, w: f32, h: f32, r: f32) -> Option<tiny_skia::Path> {
    let r = r.min(w * 0.5).min(h * 0.5).max(0.0);
    let mut pb = tiny_skia::PathBuilder::new();
    pb.move_to(x + r, y);
    pb.line_to(x + w - r, y);
    pb.quad_to(x + w, y, x + w, y + r);
    pb.line_to(x + w, y + h - r);
    pb.quad_to(x + w, y + h, x + w - r, y + h);
    pb.line_to(x + r, y + h);
    pb.quad_to(x, y + h, x, y + h - r);
    pb.line_to(x, y + r);
    pb.quad_to(x, y, x + r, y);
    pb.close();
    pb.finish()
}

/// Paint the cap the user chose (`design`: Graphite, Console, Studio or Lapis — round 43)
/// in `cap` (its outer edge, rim included) from the atlas; `centre` is the chosen strip's
/// colour (ink 1 when it is not chosen), `hue` the strip's own. `false` when the atlas has
/// no room (the caller draws its flat cap then).
pub(crate) fn paint(
    b: &mut Brush,
    cap: Rect,
    p: &Pal,
    centre: Color32,
    hot: bool,
    design: FaderCap,
    hue: Option<Color32>,
) -> bool {
    let ppp = b.ppp();
    let (w, h) = ((cap.width() * ppp).round(), (cap.height() * ppp).round());
    if w < 6.0 || h < 6.0 {
        return false;
    }
    let k = ppp;
    // The index's reach: a point less on Compact's narrow strip, where the meter is close.
    let reach = if cap.width() < 17.0 {
        INDEX_REACH - 1.0
    } else {
        INDEX_REACH
    };
    // Room around the cap: the index's reach at the sides, the shadow above and below.
    let mx = (reach * k).ceil() + 1.0;
    let my = (2.0 * k).ceil();
    let (lw, lh) = (
        (w + 2.0 * mx) as usize,
        (h + 2.0 * my + (1.5 * k).ceil()) as usize,
    );
    let chosen = (centre != p.ink1).then_some(centre);
    let other = match design {
        FaderCap::Graphite => Some(designs::graphite(p, chosen, hot)),
        FaderCap::Studio => Some(designs::studio(p, hue, chosen.is_some(), hot)),
        FaderCap::StudioLine => Some(designs::studio_line(p, hue, hot)), // r48:desk
        FaderCap::Lapis => Some(designs::lapis(p, chosen, hot)),
        FaderCap::Metal => Some(designs::silver(p, chosen, hot)),
        FaderCap::Chrome => Some(designs::chrome(p, chosen, hot)),
        _ => None,
    };
    if let Some(d) = other {
        let key = crate::kit::cache::key((
            "desk-cap-design",
            design,
            lw,
            lh,
            k.to_bits(),
            reach.to_bits(),
            (d.key(), design == FaderCap::StudioLine && chosen.is_some()),
        ));
        let uv = b.layer(key, lw, lh, |pix| match design {
            FaderCap::Studio => designs::draw_studio(pix, (mx, my), w, h, (k, reach), &d),
            FaderCap::StudioLine => {
                designs::draw_studio_line(pix, (mx, my), w, h, k, chosen.is_some(), &d)
            }
            FaderCap::Lapis => designs::draw_lapis(pix, (mx, my), w, h, (k, reach), &d),
            FaderCap::Metal => designs::draw_silver(pix, (mx, my), w, h, (k, reach), &d),
            FaderCap::Chrome => designs::draw_chrome(pix, (mx, my), w, h, (k, reach), &d),
            _ => designs::draw_graphite(pix, (mx, my), w, h, (k, reach), &d),
        });
        let Some(uv) = uv else {
            return false;
        };
        let min = pos2(b.snap(cap.left()) - mx / ppp, b.snap(cap.top()) - my / ppp);
        let quad = Rect::from_min_size(min, vec2(lw as f32 / ppp, lh as f32 / ppp));
        b.layer_quad(quad, uv, 1.0);
        return true;
    }
    let c = ink(p, centre, hot);
    let key = crate::kit::cache::key((
        "desk-cap-r43b",
        lw,
        lh,
        k.to_bits(),
        reach.to_bits(),
        [c.rim, c.catch, c.shade, c.shadow, c.index].map(crate::kit::cache::ckey),
        c.face.map(crate::kit::cache::ckey),
    ));
    let uv = b.layer(key, lw, lh, |pix| draw(pix, (mx, my), w, h, (k, reach), &c));
    let Some(uv) = uv else {
        return false;
    };
    let min = pos2(b.snap(cap.left()) - mx / ppp, b.snap(cap.top()) - my / ppp);
    let quad = Rect::from_min_size(min, vec2(lw as f32 / ppp, lh as f32 / ppp));
    b.layer_quad(quad, uv, 1.0);
    true
}

/// The cap into `pix`: its outer edge at (`mx`, `my`), `w` × `h` pixels, `k` pixels a point.
fn draw(
    pix: &mut tiny_skia::Pixmap,
    (mx, my): (f32, f32),
    w: f32,
    h: f32,
    (k, reach): (f32, f32),
    c: &Ink,
) {
    use tiny_skia::{
        FillRule, GradientStop, LinearGradient, Paint, Point, RadialGradient, Rect as R, Shader,
        SpreadMode, Transform,
    };
    let id = Transform::identity();
    let fill =
        |pix: &mut tiny_skia::Pixmap, x: f32, y: f32, ww: f32, hh: f32, r: f32, sh: Shader| {
            if let Some(path) = rrect_path(x, y, ww, hh, r) {
                let paint = Paint {
                    shader: sh,
                    anti_alias: true,
                    ..Default::default()
                };
                pix.fill_path(&path, &paint, FillRule::Winding, id, None);
            }
        };
    let rect =
        |pix: &mut tiny_skia::Pixmap, x: f32, y: f32, ww: f32, hh: f32, col: Color32, a: f32| {
            if let Some(r) = R::from_xywh(x, y, ww, hh) {
                let mut paint = Paint::default();
                paint.set_color(ts(col, a));
                pix.fill_rect(r, &paint, id, None);
            }
        };
    // A band of colour stops (vertical when `down`, else across), filled into a rounded rect.
    let band = |pix: &mut tiny_skia::Pixmap,
                (x, y, ww, hh, r): (f32, f32, f32, f32, f32),
                down: bool,
                stops: &[(f32, Color32, f32)]| {
        let (p0, p1) = if down {
            (Point::from_xy(0.0, y), Point::from_xy(0.0, y + hh))
        } else {
            (Point::from_xy(x, 0.0), Point::from_xy(x + ww, 0.0))
        };
        let st = stops
            .iter()
            .map(|(at, col, a)| GradientStop::new(*at, ts(*col, *a)))
            .collect();
        if let Some(g) = LinearGradient::new(p0, p1, st, SpreadMode::Pad, id) {
            fill(pix, x, y, ww, hh, r, g);
        }
    };
    let solid = |col: Color32, a: f32| Shader::SolidColor(ts(col, a));
    let r = (3.0 * k).round().max(1.0);
    // The shadow: three steps out from the cap, lowered a point and a half.
    let drop = (1.5 * k).round();
    for (grow, a) in [(2.0 * k, 0.10), (1.0 * k, 0.16), (0.0, 0.28)] {
        fill(
            pix,
            mx - grow,
            my - grow + drop,
            w + 2.0 * grow,
            h + 2.0 * grow,
            r + grow,
            solid(c.shadow, a),
        );
    }
    // The rim.
    fill(pix, mx, my, w, h, r, solid(c.rim, 1.0));
    // The two faces: one gradient with a hard turn at the seam.
    let (x0, y0, iw, ih) = (mx + 1.0, my + 1.0, w - 2.0, h - 2.0);
    let ri = (r - 1.0).max(1.0);
    let body = (x0, y0, iw, ih, ri);
    band(
        pix,
        body,
        true,
        &[
            (0.0, c.face[0], 1.0),
            (0.47, c.face[1], 1.0),
            (0.53, c.face[2], 1.0),
            (1.0, c.face[3], 1.0),
        ],
    );
    let cy = (my + h * 0.5).floor();
    // The gloss: a band of light across the upper face, strongest a third of the way down.
    let up = cy - y0 - 1.0;
    if up >= 4.0 {
        band(
            pix,
            (x0, y0 + 1.0, iw, up, ri),
            true,
            &[
                (0.0, c.catch, 0.0),
                (0.32, c.catch, 0.45),
                (1.0, c.catch, 0.0),
            ],
        );
    }
    if up >= 8.0 {
        // Chrome: a darker band low on the upper face, the light again above the seam.
        band(
            pix,
            (x0, y0 + 1.0, iw, up, ri),
            true,
            &[
                (0.0, c.shade, 0.0),
                (0.55, c.shade, 0.0),
                (0.80, c.shade, 0.24),
                (1.0, c.shade, 0.02),
            ],
        );
        // The hot spot: where the light falls, left of centre high on the upper face.
        let (hx, hy) = (x0 + iw * 0.36, y0 + up * 0.30);
        let spot = RadialGradient::new(
            Point::from_xy(hx, hy),
            0.0,
            Point::from_xy(hx, hy),
            iw * 0.42,
            vec![
                GradientStop::new(0.0, ts(c.catch, 0.60)),
                GradientStop::new(1.0, ts(c.catch, 0.0)),
            ],
            SpreadMode::Pad,
            id,
        );
        if let Some(g) = spot {
            fill(pix, x0, y0 + 1.0, iw, up, ri, g);
        }
    }
    // The light the desk reflects into the lower face's foot.
    let down = y0 + ih - 1.0 - (cy + 2.0);
    if down >= 4.0 {
        band(
            pix,
            (x0, cy + 2.0, iw, down, ri),
            true,
            &[
                (0.0, c.catch, 0.0),
                (0.72, c.catch, 0.20),
                (1.0, c.catch, 0.04),
            ],
        );
    }
    // Rounded across its width: both sides into shade, a bright column left of centre.
    band(
        pix,
        body,
        false,
        &[
            (0.0, c.shade, 0.42),
            (0.16, c.shade, 0.10),
            (0.34, c.catch, 0.16),
            (0.52, c.shade, 0.0),
            (0.84, c.shade, 0.16),
            (1.0, c.shade, 0.50),
        ],
    );
    // The grip on a tall cap: two fine ridges either side of the seam, each a shadow line
    // over a catch of light (three read as a vent).
    if h >= 28.0 * k {
        let inset = (3.0 * k).round();
        let step = (2.0 * k).round().max(2.0);
        for i in 1..=2 {
            let d = (2.0 + step * i as f32).round();
            for y in [cy - 2.0 - d, cy + 2.0 + d] {
                rect(pix, x0 + inset, y, iw - 2.0 * inset, 1.0, c.shade, 0.22);
                rect(
                    pix,
                    x0 + inset,
                    y + 1.0,
                    iw - 2.0 * inset,
                    1.0,
                    c.catch,
                    0.14,
                );
            }
        }
    }
    // The specular line along the top edge, and the foot's dark lip.
    rect(pix, x0 + 2.0, y0, iw - 4.0, 1.0, c.catch, 0.90);
    rect(pix, x0 + 1.0, y0 + ih - 1.0, iw - 2.0, 1.0, c.shade, 0.55);
    // The seam: the upper face's edge catches the light, a raised rib holds the index, the
    // lower face's edge catches it again under the rib.
    let lw = k.round().max(1.0);
    rect(pix, x0 + 1.0, cy - 2.0, iw - 2.0, 1.0, c.catch, 0.55);
    rect(pix, x0, cy - 1.0, iw, 1.0, c.shade, 0.70);
    rect(pix, x0, cy + lw, iw, 1.0, c.shade, 0.70);
    rect(pix, x0 + 1.0, cy + lw + 1.0, iw - 2.0, 1.0, c.catch, 0.30);
    // The index: across the cap and past it on both sides, over the groove; outside the
    // cap it is outlined in the edge so it reads on any strip.
    let reach = (reach * k).round();
    for x in [mx - reach, mx + w] {
        rect(pix, x, cy - 1.0, reach, lw + 2.0, c.rim, 0.55);
    }
    rect(pix, mx - reach, cy, w + 2.0 * reach, lw, c.index, 1.0);
}

#[cfg(test)]
#[path = "mixer_cap_tests.rs"]
mod tests;
