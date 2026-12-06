//! A software renderer for egui frames, so the interface can be *looked at* without a
//! screen: tessellate what a frame painted, fill the triangles on the CPU, write a PNG.
//!
//! It exists for the design review the round-14 plan asks for — "screenshots compared per
//! view before and after, so *better* is shown rather than claimed" — and for machines
//! whose display is locked or absent. It is not the application's renderer and is not
//! fast; it is exact enough to judge layout, colour and type.
//!
//! Blending follows egui's own convention: colours are premultiplied, in gamma space, and
//! a textured vertex multiplies the texel (the font atlas is white with coverage in alpha).

use egui::epaint::{ClippedPrimitive, Primitive};
use egui::{Color32, ImageData, TextureId};
use std::collections::HashMap;
use std::path::Path;

thread_local! {
    /// r42 integration — each recent context's textures between [`shoot`]'s runs.
    static KEPT: std::cell::RefCell<Vec<(egui::Context, Textures)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    /// r45:polish — the last shot's shapes, kept when [`keep_shapes`] asked for them: the
    /// display checker's map (`tools/shots/check_displays.py`, ADR 0175) reads each word's
    /// glyphs, ink and clip, and each stroke, from what the frame painted.
    static SHAPES: std::cell::RefCell<Option<Vec<egui::epaint::ClippedShape>>> =
        const { std::cell::RefCell::new(None) };
    /// r45:polish — the same frame painted without its words: what each word sits on.
    static GROUND: std::cell::RefCell<Option<Canvas>> = const { std::cell::RefCell::new(None) };
}

/// r45:polish — the shape with its words taken out (a [`Shape::Vec`] keeps the rest).
fn without_text(shape: &egui::Shape) -> Option<egui::Shape> {
    match shape {
        egui::Shape::Text(_) => None,
        egui::Shape::Vec(v) => Some(egui::Shape::Vec(
            v.iter().filter_map(without_text).collect(),
        )),
        s => Some(s.clone()),
    }
}

/// r45:polish — the last shot painted without its words, when [`keep_shapes`] is on.
pub fn take_ground() -> Option<Canvas> {
    GROUND.with(|g| g.borrow_mut().take())
}

/// r45:polish — keep the next shots' painted shapes for [`take_shapes`] (off by default).
pub fn keep_shapes(on: bool) {
    SHAPES.with(|s| *s.borrow_mut() = if on { Some(Vec::new()) } else { None });
}

/// r45:polish — the last shot's shapes, when [`keep_shapes`] is on (empty otherwise).
pub fn take_shapes() -> Vec<egui::epaint::ClippedShape> {
    SHAPES.with(|s| {
        s.borrow_mut()
            .as_mut()
            .map(std::mem::take)
            .unwrap_or_default()
    })
}

/// How many contexts' textures [`KEPT`] holds.
const KEPT_CONTEXTS: usize = 4;

/// The textures a frame's meshes sample, kept across frames as egui sends only deltas.
#[derive(Default)]
pub struct Textures {
    images: HashMap<TextureId, (usize, usize, Vec<Color32>)>,
}

impl Textures {
    /// Apply what a frame's output says changed.
    pub fn update(&mut self, delta: &egui::TexturesDelta) {
        for (id, deltas) in delta
            .set
            .iter()
            .flat_map(|(id, ds)| ds.iter().map(move |d| (id, d)))
        {
            let d = deltas;
            let ImageData::Color(img) = &d.image;
            let (w, h) = (img.size[0], img.size[1]);
            match d.pos {
                None => {
                    self.images.insert(*id, (w, h, img.pixels.clone()));
                }
                Some([x0, y0]) => {
                    if let Some((tw, _, px)) = self.images.get_mut(id) {
                        for y in 0..h {
                            for x in 0..w {
                                px[(y0 + y) * *tw + x0 + x] = img.pixels[y * w + x];
                            }
                        }
                    }
                }
            }
        }
        for id in &delta.free {
            self.images.remove(id);
        }
    }

    fn sample(&self, id: TextureId, u: f32, v: f32) -> [f32; 4] {
        let Some((w, h, px)) = self.images.get(&id) else {
            return [1.0; 4];
        };
        let x = ((u * *w as f32) as isize).clamp(0, *w as isize - 1) as usize;
        let y = ((v * *h as f32) as isize).clamp(0, *h as isize - 1) as usize;
        let c = px[y * *w + x];
        [
            c.r() as f32 / 255.0,
            c.g() as f32 / 255.0,
            c.b() as f32 / 255.0,
            c.a() as f32 / 255.0,
        ]
    }
}

/// An RGBA image being painted, premultiplied, 0…1.
pub struct Canvas {
    pub width: usize,
    pub height: usize,
    px: Vec<[f32; 4]>,
}

impl Canvas {
    pub fn new(width: usize, height: usize, background: Color32) -> Self {
        let bg = [
            background.r() as f32 / 255.0,
            background.g() as f32 / 255.0,
            background.b() as f32 / 255.0,
            1.0,
        ];
        Canvas {
            width,
            height,
            px: vec![bg; width * height],
        }
    }

    /// The pixel at (x, y) as 8-bit RGBA.
    pub fn pixel(&self, x: usize, y: usize) -> [u8; 4] {
        let p = self.px[y * self.width + x];
        [
            (p[0].clamp(0.0, 1.0) * 255.0).round() as u8,
            (p[1].clamp(0.0, 1.0) * 255.0).round() as u8,
            (p[2].clamp(0.0, 1.0) * 255.0).round() as u8,
            255,
        ]
    }

    /// Paint tessellated primitives at `pixels_per_point`.
    pub fn paint(&mut self, prims: &[ClippedPrimitive], textures: &Textures, ppp: f32) {
        for cp in prims {
            let Primitive::Mesh(mesh) = &cp.primitive else {
                continue;
            };
            let clip = cp.clip_rect;
            let (cx0, cy0) = ((clip.min.x * ppp).max(0.0), (clip.min.y * ppp).max(0.0));
            let (cx1, cy1) = (
                (clip.max.x * ppp).min(self.width as f32),
                (clip.max.y * ppp).min(self.height as f32),
            );
            for tri in mesh.indices.chunks_exact(3) {
                let v = [
                    &mesh.vertices[tri[0] as usize],
                    &mesh.vertices[tri[1] as usize],
                    &mesh.vertices[tri[2] as usize],
                ];
                let p: Vec<(f32, f32)> = v.iter().map(|v| (v.pos.x * ppp, v.pos.y * ppp)).collect();
                let area =
                    (p[1].0 - p[0].0) * (p[2].1 - p[0].1) - (p[2].0 - p[0].0) * (p[1].1 - p[0].1);
                if area.abs() < 1e-9 {
                    continue;
                }
                let minx = p
                    .iter()
                    .map(|q| q.0)
                    .fold(f32::MAX, f32::min)
                    .max(cx0)
                    .floor() as i64;
                let maxx = p
                    .iter()
                    .map(|q| q.0)
                    .fold(f32::MIN, f32::max)
                    .min(cx1)
                    .ceil() as i64;
                let miny = p
                    .iter()
                    .map(|q| q.1)
                    .fold(f32::MAX, f32::min)
                    .max(cy0)
                    .floor() as i64;
                let maxy = p
                    .iter()
                    .map(|q| q.1)
                    .fold(f32::MIN, f32::max)
                    .min(cy1)
                    .ceil() as i64;
                let col: Vec<[f32; 4]> = v
                    .iter()
                    .map(|v| {
                        [
                            v.color.r() as f32 / 255.0,
                            v.color.g() as f32 / 255.0,
                            v.color.b() as f32 / 255.0,
                            v.color.a() as f32 / 255.0,
                        ]
                    })
                    .collect();
                // The top-left fill rule, as a GPU applies it: a pixel whose centre lies
                // exactly on an edge belongs to the triangle only if that edge is a top
                // or a left one. Without it, a pixel on the edge two triangles share is
                // blended twice, which shows as a seam wherever a mesh is translucent.
                let top_left = |i: usize| {
                    let (a, b) = (p[(i + 1) % 3], p[(i + 2) % 3]);
                    let (dx, dy) = if area > 0.0 {
                        (b.0 - a.0, b.1 - a.1)
                    } else {
                        (a.0 - b.0, a.1 - b.1)
                    };
                    (dy == 0.0 && dx > 0.0) || dy < 0.0
                };
                let tl = [top_left(0), top_left(1), top_left(2)];
                const ON_EDGE: f32 = 1e-6;
                for y in miny.max(0)..maxy.min(self.height as i64) {
                    for x in minx.max(0)..maxx.min(self.width as i64) {
                        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
                        if px < cx0 || px >= cx1 || py < cy0 || py >= cy1 {
                            continue;
                        }
                        let w0 =
                            ((p[1].0 - px) * (p[2].1 - py) - (p[2].0 - px) * (p[1].1 - py)) / area;
                        let w1 =
                            ((p[2].0 - px) * (p[0].1 - py) - (p[0].0 - px) * (p[2].1 - py)) / area;
                        let w2 =
                            ((p[0].0 - px) * (p[1].1 - py) - (p[1].0 - px) * (p[0].1 - py)) / area;
                        let inside = |w: f32, i: usize| w > ON_EDGE || (w >= -ON_EDGE && tl[i]);
                        if !(inside(w0, 0) && inside(w1, 1) && inside(w2, 2)) {
                            continue;
                        }
                        let u = w0 * v[0].uv.x + w1 * v[1].uv.x + w2 * v[2].uv.x;
                        let vv = w0 * v[0].uv.y + w1 * v[1].uv.y + w2 * v[2].uv.y;
                        let t = textures.sample(mesh.texture_id, u, vv);
                        let mut s = [0f32; 4];
                        for k in 0..4 {
                            s[k] = (w0 * col[0][k] + w1 * col[1][k] + w2 * col[2][k]) * t[k];
                        }
                        let d = &mut self.px[y as usize * self.width + x as usize];
                        for k in 0..3 {
                            d[k] = s[k] + d[k] * (1.0 - s[3]);
                        }
                    }
                }
            }
        }
    }

    /// Write the canvas as an 8-bit RGBA PNG, deflate-compressed by `tiny-skia`'s encoder
    /// (already a dependency for the logos): a screenshot kept in `docs/` is a few hundred
    /// kilobytes, not tens of megabytes. Screenshots are opaque, so the premultiplied
    /// round trip leaves every pixel exactly as rendered.
    pub fn write_png(&self, path: &Path) -> std::io::Result<()> {
        let bad = |e: String| std::io::Error::new(std::io::ErrorKind::InvalidInput, e);
        let mut pix = tiny_skia::Pixmap::new(self.width as u32, self.height as u32)
            .ok_or_else(|| bad("an empty canvas".into()))?;
        for (i, d) in pix.pixels_mut().iter_mut().enumerate() {
            let [r, g, b, a] = self.pixel(i % self.width, i / self.width);
            *d = tiny_skia::ColorU8::from_rgba(r, g, b, a).premultiply();
        }
        let bytes = pix.encode_png().map_err(|e| bad(e.to_string()))?;
        std::fs::write(path, bytes)
    }
}

/// Run `frames` frames of `ui` at `size` points and render the last one to `path`.
/// Returns the canvas so a caller can also check pixels.
pub fn shoot(
    ctx: &egui::Context,
    size: egui::Vec2,
    ppp: f32,
    frames: usize,
    path: Option<&Path>,
    ui: impl FnMut(&mut egui::Ui),
) -> Canvas {
    shoot_at(ctx, size, ppp, frames, path, |_| None, ui)
}

/// [`shoot`] with the pointer at `pointer(frame)` (none where it says `None`): what a
/// hovered part looks like (round 20: the window buttons, the swap badges). One run of
/// frames: the textures a run uploads are only kept by that run.
pub fn shoot_at(
    ctx: &egui::Context,
    size: egui::Vec2,
    ppp: f32,
    frames: usize,
    path: Option<&Path>,
    mut pointer: impl FnMut(usize) -> Option<egui::Pos2>,
    ui: impl FnMut(&mut egui::Ui),
) -> Canvas {
    shoot_events(
        ctx,
        size,
        ppp,
        frames,
        path,
        |frame, _| {
            pointer(frame)
                .map(egui::Event::PointerMoved)
                .into_iter()
                .collect()
        },
        ui,
    )
}

/// [`shoot`] with the input events `events(frame, ctx)` gives each frame — a click on
/// what the frame before drew (round 23: the export dialog with a list open). One run of
/// frames, as [`shoot_at`].
pub fn shoot_events(
    ctx: &egui::Context,
    size: egui::Vec2,
    ppp: f32,
    frames: usize,
    path: Option<&Path>,
    mut events: impl FnMut(usize, &egui::Context) -> Vec<egui::Event>,
    mut ui: impl FnMut(&mut egui::Ui),
) -> Canvas {
    ctx.set_pixels_per_point(ppp);
    // (r42 integration: the textures a context was sent in earlier runs are kept, as a
    // screen's renderer keeps them — egui sends each texture once and then only what
    // changed. A run that began empty drew every texture an earlier run uploaded as white:
    // the font atlas, a picture baked once, a still arm's High picture — so a shot taken
    // after another on the same context showed white bars for text and a white rectangle
    // for a hand, and the gates that looked there passed on nothing.)
    let mut textures = KEPT
        .with(|k| {
            let mut k = k.borrow_mut();
            k.iter().position(|(c, _)| c == ctx).map(|i| k.remove(i).1)
        })
        .unwrap_or_default();
    // One frame that draws nothing first: until a frame has run at the new scale, egui
    // still has its provisional screen (5000 points wide), and a window first shown then
    // takes its default place there — off the real screen at any scale but 100 % (round
    // 26: device windows, Sound packs, dialogs blank or cut at 75 % and 200 %).
    let mut warm = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            time: Some(0.0),
            ..Default::default()
        },
        |_| {},
    );
    textures.update(&warm.textures_delta);
    warm.textures_delta.clear();
    let mut last = None;
    for frame in 0..frames.max(1) {
        // Time moves a quarter second a frame, so a window's opening fade and any other
        // animation has finished by the frame that is drawn.
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, size)),
            time: Some(frame as f64 * 0.25),
            predicted_dt: 0.25,
            events: events(frame, ctx),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |root| ui(root));
        textures.update(&out.textures_delta);
        out.textures_delta.clear();
        last = Some(out);
    }
    let out = last.expect("at least one frame");
    let out_shapes = SHAPES.with(|s| match s.borrow_mut().as_mut() {
        Some(kept) => {
            *kept = out.shapes.clone();
            kept.clone()
        }
        None => Vec::new(),
    });
    let prims = ctx.tessellate(out.shapes, out.pixels_per_point);
    let bg = ctx.global_style().visuals.panel_fill;
    let mut canvas = Canvas::new(
        (size.x * ppp).round() as usize,
        (size.y * ppp).round() as usize,
        bg,
    );
    canvas.paint(&prims, &textures, out.pixels_per_point);
    if SHAPES.with(|s| s.borrow().is_some()) {
        let bare: Vec<egui::epaint::ClippedShape> = out_shapes
            .iter()
            .filter_map(|c| {
                without_text(&c.shape).map(|shape| egui::epaint::ClippedShape {
                    clip_rect: c.clip_rect,
                    shape,
                })
            })
            .collect();
        let prims = ctx.tessellate(bare, out.pixels_per_point);
        let mut ground = Canvas::new(canvas.width, canvas.height, bg);
        ground.paint(&prims, &textures, out.pixels_per_point);
        GROUND.with(|g| *g.borrow_mut() = Some(ground));
    }
    KEPT.with(|k| {
        let mut k = k.borrow_mut();
        k.push((ctx.clone(), textures));
        // (A few contexts' worth: a test's contexts come and go.)
        if k.len() > KEPT_CONTEXTS {
            k.remove(0);
        }
    });
    if let Some(p) = path {
        let _ = canvas.write_png(p);
    }
    canvas
}

#[cfg(test)]
mod tests {
    use super::*;

    /// r45:polish (ADR 0175 §2) — a shot keeps nothing unless asked; asked, it keeps the
    /// frame's shapes and paints the frame again without its words: the ground holds the
    /// painted square and no trace of the word over it.
    #[test]
    fn a_shot_keeps_its_shapes_only_when_asked_and_its_ground_holds_no_word() {
        let ctx = egui::Context::default();
        crate::design::install_fonts(&ctx);
        let paint = |root: &mut egui::Ui| {
            let p = root.painter();
            p.rect_filled(
                egui::Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(120.0, 40.0)),
                0.0,
                Color32::from_rgb(20, 30, 40),
            );
            p.text(
                egui::pos2(10.0, 10.0),
                egui::Align2::LEFT_TOP,
                "Word",
                egui::FontId::proportional(16.0),
                Color32::WHITE,
            );
        };
        keep_shapes(false);
        let _ = shoot(&ctx, egui::vec2(120.0, 40.0), 1.0, 2, None, paint);
        assert!(take_shapes().is_empty(), "nothing kept unasked");
        assert!(take_ground().is_none());
        keep_shapes(true);
        let shot = shoot(&ctx, egui::vec2(120.0, 40.0), 1.0, 2, None, paint);
        let shapes = take_shapes();
        keep_shapes(false);
        fn has_text(s: &egui::Shape) -> bool {
            match s {
                egui::Shape::Text(_) => true,
                egui::Shape::Vec(v) => v.iter().any(has_text),
                _ => false,
            }
        }
        assert!(
            shapes.iter().any(|c| has_text(&c.shape)),
            "the word's shape kept"
        );
        let ground = take_ground().expect("the ground painted");
        // Inside the square (its edges are feathered against the canvas's own ground).
        let (w, h) = (ground.width, ground.height);
        let inner = |c: &Canvas| -> Vec<[f32; 4]> {
            (3..h - 3)
                .flat_map(|y| (3..w - 3).map(move |x| (x, y)))
                .map(|(x, y)| c.px[y * w + x])
                .collect()
        };
        let first = ground.px[20 * w + 60];
        // (Within a level of 8 bits: no word is that faint.)
        let off = |p: &[f32; 4]| (0..4).map(|i| (p[i] - first[i]).abs()).fold(0.0, f32::max);
        let worst = inner(&ground).iter().map(off).fold(0.0, f32::max);
        assert!(
            worst <= 1.5 / 255.0,
            "the ground is the square alone (worst {worst}, {first:?})"
        );
        assert!(
            shot.px.iter().any(|p| *p != first),
            "the shot shows the word"
        );
    }

    #[test]
    fn a_painted_rectangle_lands_where_it_was_painted_in_its_colour() {
        let ctx = egui::Context::default();
        let canvas = shoot(&ctx, egui::vec2(100.0, 60.0), 1.0, 2, None, |root| {
            egui::CentralPanel::default().show(root, |ui| {
                ui.painter().rect_filled(
                    egui::Rect::from_min_max(egui::pos2(20.0, 10.0), egui::pos2(60.0, 40.0)),
                    0.0,
                    Color32::from_rgb(200, 30, 40),
                );
            });
        });
        assert_eq!(canvas.pixel(40, 25), [200, 30, 40, 255]);
        assert_ne!(canvas.pixel(80, 50), [200, 30, 40, 255]);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.png");
        canvas.write_png(&path).unwrap();
        let bytes = std::fs::read(&path).unwrap();
        assert_eq!(&bytes[1..4], b"PNG");
        // Compressed, and every pixel comes back as rendered.
        assert!(bytes.len() < canvas.width * canvas.height, "compressed");
        let back = tiny_skia::Pixmap::decode_png(&bytes).unwrap();
        let p = back.pixel(40, 25).unwrap().demultiply();
        assert_eq!(
            [p.red(), p.green(), p.blue(), p.alpha()],
            [200, 30, 40, 255]
        );
    }
}
