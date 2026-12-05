//! r45:polish — a shot's map for the display checker (`tools/shots/check_displays.py`, ADR
//! 0175): every word the frame painted, glyph by glyph (its ink box in pixels and its ink as
//! painted), the clip it was painted in, and the region the checker judges (`focus`: the
//! topmost window — a unit's editor — or the whole screen). Beside it the shot painted
//! without its words (`<name>.ground.png`, `raster::take_ground`): what each word sits on.

use egui::epaint::{ClippedShape, Shape};
use egui::{Color32, Rect};
use std::fmt::Write as _;
use std::path::Path;

fn esc(s: &str) -> String {
    let mut o = String::with_capacity(s.len() + 2);
    for c in s.chars() {
        match c {
            '"' => o.push_str("\\\""),
            '\\' => o.push_str("\\\\"),
            '\n' => o.push_str("\\n"),
            c if (c as u32) < 0x20 => {
                let _ = write!(o, "\\u{:04x}", c as u32);
            }
            c => o.push(c),
        }
    }
    o
}

fn rect_px(r: Rect, ppp: f32) -> [i32; 4] {
    [
        (r.min.x * ppp).floor() as i32,
        (r.min.y * ppp).floor() as i32,
        (r.max.x * ppp).ceil() as i32,
        (r.max.y * ppp).ceil() as i32,
    ]
}

fn texts(shape: &Shape, clip: Rect, ppp: f32, out: &mut String, first: &mut bool) {
    match shape {
        Shape::Vec(v) => {
            for s in v {
                texts(s, clip, ppp, out, first);
            }
        }
        Shape::Text(t) => {
            if t.angle != 0.0 {
                return;
            }
            let mut glyphs = String::new();
            let mut text = String::new();
            let mut size = 0.0f32;
            for row in &t.galley.rows {
                for g in &row.row.glyphs {
                    text.push(g.chr);
                    if g.uv_rect.size.x <= 0.0 || g.uv_rect.size.y <= 0.0 {
                        continue;
                    }
                    size = size.max(g.font_height);
                    let min = t.pos + row.pos.to_vec2() + g.pos.to_vec2() + g.uv_rect.offset;
                    let r = Rect::from_min_size(min, g.uv_rect.size);
                    let mut c = row
                        .row
                        .visuals
                        .mesh
                        .vertices
                        .get(g.first_vertex as usize)
                        .map(|v| v.color)
                        .unwrap_or(t.fallback_color);
                    if c == Color32::PLACEHOLDER {
                        c = t.fallback_color;
                    }
                    if let Some(o) = t.override_text_color {
                        c = o;
                    }
                    if t.opacity_factor < 1.0 {
                        c = c.gamma_multiply(t.opacity_factor);
                    }
                    let b = rect_px(r, ppp);
                    let _ = write!(
                        glyphs,
                        "{}[{},{},{},{},{},{},{},{}]",
                        if glyphs.is_empty() { "" } else { "," },
                        b[0],
                        b[1],
                        b[2],
                        b[3],
                        c.r(),
                        c.g(),
                        c.b(),
                        c.a()
                    );
                }
                if row.ends_with_newline {
                    text.push('\n');
                }
            }
            if glyphs.is_empty() {
                return;
            }
            let c = rect_px(clip, ppp);
            let _ = write!(
                out,
                "{}\n{{\"s\":\"{}\",\"pt\":{:.1},\"clip\":[{},{},{},{}],\"g\":[{}]}}",
                if *first { "" } else { "," },
                esc(&text),
                size,
                c[0],
                c[1],
                c[2],
                c[3],
                glyphs
            );
            *first = false;
        }
        _ => {}
    }
}

/// Write `<stem>.map.json` and `<stem>.ground.png` beside the shot at `png`.
pub fn write(png: &Path, shapes: &[ClippedShape], ppp: f32, focus: Rect) {
    let mut words = String::new();
    let mut first = true;
    for c in shapes {
        texts(&c.shape, c.clip_rect, ppp, &mut words, &mut first);
    }
    let f = rect_px(focus, ppp);
    let json = format!(
        "{{\"ppp\":{ppp},\"focus\":[{},{},{},{}],\"texts\":[{words}\n]}}\n",
        f[0], f[1], f[2], f[3]
    );
    let stem = png.with_extension("");
    let _ = std::fs::write(stem.with_extension("map.json"), json);
    if let Some(g) = cantus_ui::raster::take_ground() {
        let _ = g.write_png(&stem.with_extension("ground.png"));
    }
}
