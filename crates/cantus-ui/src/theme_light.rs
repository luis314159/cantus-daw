//! **The quiet light** (round 51, ADR 0201): the still picture some themes have past the
//! song's end, one each, named by a theme's `light`. This file is the pictures and where
//! they stand; the arrangement paints them (`views::arrangement::light`).
//!
//! Every picture is our own drawing, made by formula (`tools/themes/five/`), as light to
//! add to a dark ground or, for Talavera, as paint over a white one. A drawing of flat
//! shapes is an SVG, rasterised at the exact size it is shown at; one that takes minutes to
//! compute is a PNG holding the picture divided by its peak.
//!
//! The numbers are the designer's (`docs/round51/theme/theme-build.md` §2), in points of
//! the visible lanes: a picture never stretches, scrolls or zooms.

use egui::{pos2, vec2, Color32, ColorImage, Pos2, Rect, Vec2};

/// What a picture is kept as.
#[derive(Clone, Copy)]
pub enum Picture {
    /// Our own drawing at one size, shown larger or smaller.
    Png(&'static [u8]),
    /// Our own drawing in flat shapes, rasterised for each size.
    Svg(&'static str),
}

/// Where a picture stands in the lanes, and how it begins beside the song.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    /// Stained Glass: one large rose, cut by the right edge.
    Rose,
    /// Obsidian & Marigold: a garland along the top, a candle's glow from the foot.
    Garland,
    /// Talavera: glazed tiles all over.
    Tiles,
    /// Aurora: a curtain as tall as the lanes.
    Curtain,
    /// Neon Rain: signs over a wet street.
    Street,
}

/// One theme's light.
pub struct Light {
    /// The name a theme's `light` gives.
    pub id: &'static str,
    pub picture: Picture,
    pub place: Place,
    /// How much of the picture is added (it already holds the picture's peak).
    pub strength: f32,
    /// Laid over the ground as paint; else added to it as light.
    pub paint: bool,
    /// A candle's glow added from the foot of the lanes, and its strength.
    pub glow: Option<(Color32, f32)>,
}

const fn light(id: &'static str, picture: Picture, place: Place, strength: f32) -> Light {
    Light {
        id,
        picture,
        place,
        strength,
        paint: false,
        glow: None,
    }
}

/// The lights the program ships.
pub static LIGHTS: [Light; 5] = [
    light(
        "vitral",
        Picture::Png(include_bytes!("../assets/themes/light/vitral.png")),
        Place::Rose,
        0.434,
    ),
    Light {
        glow: Some((Color32::from_rgb(0xff, 0x8a, 0x14), 0.30)),
        ..light(
            "obsidiana",
            Picture::Svg(include_str!("../assets/themes/light/obsidiana.svg")),
            Place::Garland,
            0.456,
        )
    },
    Light {
        paint: true,
        ..light(
            "talavera",
            Picture::Svg(include_str!("../assets/themes/light/talavera.svg")),
            Place::Tiles,
            1.0,
        )
    },
    light(
        "aurora",
        Picture::Png(include_bytes!("../assets/themes/light/aurora.png")),
        Place::Curtain,
        0.612,
    ),
    light(
        "neon",
        Picture::Png(include_bytes!("../assets/themes/light/neon.png")),
        Place::Street,
        0.627,
    ),
];

/// The light called `name`: none for a theme without one (an empty name) and for a name no
/// release ships.
pub fn of(name: &str) -> Option<&'static Light> {
    LIGHTS.iter().find(|l| l.id == name)
}

impl std::fmt::Debug for Light {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Light").field(&self.id).finish()
    }
}

/// `v` between `lo` and `hi`; `hi` gives way when they cross.
fn within(v: f32, lo: f32, hi: f32) -> f32 {
    v.min(hi).max(lo)
}

/// 0 at `a`, 1 at `b`, flat at both.
pub fn smooth(a: f32, b: f32, v: f32) -> f32 {
    let t = ((v - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// How much of the light shows in an empty ground `room` points wide and `height` high: none
/// at 160 × 120, all of it from 360 × 220.
pub fn presence(room: f32, height: f32) -> f32 {
    smooth(160.0, 360.0, room) * smooth(120.0, 220.0, height)
}

/// Where a picture is put: its first copy, and whether it repeats to the left and down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placed {
    pub first: Rect,
    pub left: bool,
    pub down: bool,
}

impl Place {
    /// The picture in the visible lanes `v` (their right and top edges on whole pixels) at
    /// `ppp` pixels a point. A picture drawn in shapes is a whole number of pixels, so its
    /// raster lands pixel on pixel.
    pub fn put(self, v: Rect, ppp: f32) -> Placed {
        let (w, h) = (v.width(), v.height());
        let whole = |s: Vec2| vec2((s.x * ppp).round(), (s.y * ppp).round()) / ppp;
        let one = |at: Pos2, size: Vec2| Placed {
            first: Rect::from_min_size(at, size),
            left: false,
            down: false,
        };
        match self {
            Place::Rose => {
                let u = h.min(0.75 * w);
                let size = vec2(2.60 * u, 1.36 * u);
                let centre = pos2(v.right() - 0.805 * u, v.top() + 0.5 * h);
                one(centre - size * 0.5, size)
            }
            Place::Garland => {
                let size = whole(vec2(678.0, 170.0) * within(h / 349.0, 0.8, 1.6));
                Placed {
                    left: true,
                    ..one(pos2(v.right() - size.x, v.top()), size)
                }
            }
            Place::Tiles => {
                let size = whole(Vec2::splat(96.0) * within(h / 349.0, 1.0, 1.5));
                Placed {
                    left: true,
                    down: true,
                    ..one(pos2(v.right() - size.x, v.top()), size)
                }
            }
            Place::Curtain => {
                let size = vec2(3.017 * h, h);
                one(pos2(v.right() - size.x, v.top()), size)
            }
            Place::Street => {
                // The kerb is 217.3 points down the picture, near the lanes' middle.
                let k = within((h / 349.0).min(w / 560.0), 0.7, 2.0);
                let size = vec2(702.0, 448.0) * k;
                let top = v.top() + 0.485 * h - 217.3 * k;
                one(pos2(v.right() - size.x, top), size)
            }
        }
    }

    /// How much of the picture shows `x` points right of the song's edge and `y` down the
    /// lanes (0 their top, 1 their foot), with `room` points of empty ground.
    pub fn fade(self, x: f32, y: f32, room: f32) -> f32 {
        let ramp = |over: f32| (x / over).clamp(0.0, 1.0);
        match self {
            Place::Rose => ramp(70.0).powf(1.4),
            Place::Garland => ramp(60.0),
            // A sign cut by the song's end is only a trace.
            Place::Street => ramp(90.0).powi(2),
            Place::Curtain => ramp(120.0).powf(1.3),
            Place::Tiles => {
                let t = (x / room.clamp(1.0, 936.0) - 0.10) / 0.75;
                t.clamp(0.0, 1.0).powf(1.2) * (0.55 + 0.45 * y)
            }
        }
    }

    /// The steps the fade is drawn in: how far they reach from the song's edge, and how
    /// many. Past them it is flat.
    pub fn steps(self, room: f32) -> (f32, usize) {
        match self {
            Place::Rose => (70.0, 8),
            Place::Garland => (60.0, 8),
            Place::Street => (90.0, 8),
            Place::Curtain => (120.0, 8),
            Place::Tiles => (room.clamp(1.0, 936.0), 16),
        }
    }
}

/// The candle's glow at `p` in lanes of `size` points (from their top left), `x` points
/// right of the song's edge: 1 at its heart.
pub fn glow(p: Vec2, size: Vec2, x: f32) -> f32 {
    let g = within(size.x, 400.0, 2.0 * size.y);
    let dx = (p.x - (size.x - 0.45 * g)) / (0.62 * g);
    let dy = (p.y - 1.12 * size.y) / (0.62 * size.y);
    (-1.3 * (dx * dx + dy * dy)).exp() * smooth(0.0, 160.0, x)
}

impl Picture {
    /// The raster to make for a copy `size` points large at `ppp` pixels a point: an SVG's
    /// own size on the screen; a PNG is one size, whatever it is shown at.
    pub fn raster(self, size: Vec2, ppp: f32) -> [u32; 2] {
        match self {
            Picture::Png(_) => [0, 0],
            Picture::Svg(_) => {
                [size.x, size.y].map(|v| (v * ppp).round().clamp(1.0, 4096.0) as u32)
            }
        }
    }

    /// The picture's pixels, premultiplied (an SVG at `px`). Slow: for a worker.
    pub fn draw(self, px: [u32; 2]) -> Option<ColorImage> {
        use resvg::{tiny_skia, usvg};
        let pix = match self {
            Picture::Png(bytes) => tiny_skia::Pixmap::decode_png(bytes).ok()?,
            Picture::Svg(text) => {
                let tree = usvg::Tree::from_str(text, &usvg::Options::default()).ok()?;
                let mut pix = tiny_skia::Pixmap::new(px[0], px[1])?;
                let own = tree.size();
                let to = tiny_skia::Transform::from_scale(
                    px[0] as f32 / own.width(),
                    px[1] as f32 / own.height(),
                );
                resvg::render(&tree, to, &mut pix.as_mut());
                pix
            }
        };
        Some(ColorImage::from_rgba_premultiplied(
            [pix.width() as usize, pix.height() as usize],
            pix.data(),
        ))
    }
}

#[cfg(test)]
#[path = "theme_light_tests.rs"]
mod tests;
