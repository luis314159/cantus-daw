//! Small rounded shapes drawn many times a frame, as one textured quad each (r48:desk): a
//! strip's knob plate, the boxes of its M and S. As vectors they cost 64 to 94 triangles
//! each; rasterised once into the layer atlas for a size and a colour, two. The rectangle
//! handed in lies on the pixel grid (`Brush::snap_rect`), so nothing is resampled; with no
//! room in the atlas, the vectors.

use super::{cache, Brush, Fill};
use egui::{Color32, Rect};
use tiny_skia::{FillRule, Paint, PathBuilder, Transform};

/// How wide a line of a point is at this scale: whole pixels, so it is sharp at every zoom.
pub fn hairline(b: &Brush) -> f32 {
    b.ppp().round().max(1.0) * b.px()
}

/// `r` filled with `col`, its corners rounded by `radius`.
pub fn rrect(b: &mut Brush, r: Rect, radius: f32, col: Color32) {
    if !layer(b, r, radius, None, col) {
        b.rrect(r, radius, Fill::Solid(col));
    }
}

/// A line of `col` a point wide inside `r`, its corners rounded by `radius`.
pub fn rrect_line(b: &mut Brush, r: Rect, radius: f32, col: Color32) {
    let w = hairline(b);
    if !layer(b, r, radius, Some(w), col) {
        b.rrect_stroke(r.shrink(w * 0.5), radius, w, col);
    }
}

fn rounded(pb: &mut PathBuilder, inset: f32, (w, h): (f32, f32), radius: f32) {
    let (x0, y0, x1, y1) = (inset, inset, w - inset, h - inset);
    let r = (radius - inset).clamp(0.5, ((y1 - y0).min(x1 - x0) * 0.5).max(0.5));
    // A quarter circle, as a cubic.
    let c = r * 0.447_715;
    pb.move_to(x0 + r, y0);
    pb.line_to(x1 - r, y0);
    pb.cubic_to(x1 - c, y0, x1, y0 + c, x1, y0 + r);
    pb.line_to(x1, y1 - r);
    pb.cubic_to(x1, y1 - c, x1 - c, y1, x1 - r, y1);
    pb.line_to(x0 + r, y1);
    pb.cubic_to(x0 + c, y1, x0, y1 - c, x0, y1 - r);
    pb.line_to(x0, y0 + r);
    pb.cubic_to(x0, y0 + c, x0 + c, y0, x0 + r, y0);
    pb.close();
}

fn layer(b: &mut Brush, r: Rect, radius: f32, line: Option<f32>, col: Color32) -> bool {
    let ppp = b.ppp();
    let side = |v: f32| (v * ppp).round().max(0.0) as usize;
    let (w, h) = (side(r.width()), side(r.height()));
    if !(6..=256).contains(&w) || !(6..=256).contains(&h) {
        return false;
    }
    let line = line.map(|l| (l * ppp).round());
    let id = cache::key((
        "baked-rrect",
        w,
        h,
        (radius * ppp).to_bits(),
        line.map(f32::to_bits),
        cache::ckey(col),
    ));
    let uv = b.layer(id, w, h, |pix| {
        let size = (w as f32, h as f32);
        let mut pb = PathBuilder::new();
        rounded(&mut pb, 0.0, size, radius * ppp);
        if let Some(l) = line {
            rounded(&mut pb, l, size, radius * ppp);
        }
        let Some(path) = pb.finish() else { return };
        let mut paint = Paint::default();
        let [cr, cg, cb, ca] = col.to_srgba_unmultiplied();
        paint.set_color(tiny_skia::Color::from_rgba8(cr, cg, cb, ca));
        paint.anti_alias = true;
        pix.fill_path(
            &path,
            &paint,
            FillRule::EvenOdd,
            Transform::identity(),
            None,
        );
    });
    match uv {
        Some(uv) => b.layer_quad(r, uv, 1.0),
        None => return false,
    }
    true
}
