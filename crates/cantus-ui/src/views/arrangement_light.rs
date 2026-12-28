//! r51:theme — the quiet light in the lanes (ADR 0201): the theme's still picture on the
//! empty ground past everything in the song, over the grid, under everything else.
//!
//! - **It starts at the song's edge** ([`edge`]): right of every clip, section, take being
//!   recorded, range chosen or clip being dragged, and of the playhead when that is past the
//!   end. The edge moves right at once and comes back left over [`BACK`] seconds.
//! - **It costs a frame nothing it can keep**: the picture is made on a worker once, uploaded
//!   once, and painted as the same mesh until the lanes or the edge move. Nothing asks for a
//!   frame but the light appearing and its edge coming back, both [`BACK`] long.
//! - **Off, or in a theme without one, there is no code to run but a test for it**: the lanes
//!   are painted as they were.
//!
//! The picture is freed when the theme changes or the switch goes off ([`State::wear`]).

use super::{ticks_to_beats, DragMode, TimelineGeometry};
use crate::app::CantusApp;
use crate::kit::Brush;
use crate::theme_light::{glow, presence, smooth, Light};
use crate::views::workspace_ticker::{moving, Reason};
use cantus_core::Ticks;
use egui::epaint::{Mesh, Vertex, WHITE_UV};
use egui::{pos2, vec2, Color32, ColorImage, Context, Painter, Pos2, Rect, Shape};
use egui::{TextureHandle, TextureId, TextureOptions};
use std::sync::mpsc::{channel, Receiver, TryRecvError};
use std::sync::Arc;

/// How long the light takes to appear, and its edge to come back, in seconds.
pub const BACK: f64 = 0.3;

/// The light being worn, its picture and the mesh it was last painted with.
#[derive(Default)]
pub struct State {
    light: Option<&'static Light>,
    /// The raster being made (one at a time), and the size last asked for.
    coming: Option<Receiver<ColorImage>>,
    asked: Option<[u32; 2]>,
    picture: Option<TextureHandle>,
    /// When the first picture landed.
    since: f64,
    edge: Edge,
    /// The picture and the candle's glow, and what they were laid for.
    meshes: [Arc<Mesh>; 2],
    laid: Option<Painted>,
    /// What the last frame painted.
    painted: Option<Painted>,
}

impl std::fmt::Debug for State {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("State")
            .field("light", &self.light)
            .field("asked", &self.asked)
            .field("painted", &self.painted)
            .finish_non_exhaustive()
    }
}

/// What the meshes were made for: the same again is the same meshes again.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Painted {
    /// The visible lanes.
    pub lanes: Rect,
    /// Where the light begins, in points of the screen: no pixel left of it changes.
    pub from: f32,
    /// How much of it shows (the room it has, and how far it has appeared).
    pub share: f32,
    picture: TextureId,
    ppp: f32,
}

/// The song's edge, in beats, coming back smoothly.
#[derive(Copy, Clone, Debug, Default)]
struct Edge {
    to: Option<f32>,
    from: f32,
    since: f64,
}

impl Edge {
    /// Where the edge is at `now` when the song's is at `to`, and whether it is moving.
    fn at(&mut self, to: f32, now: f64) -> (f32, bool) {
        let shown = self.shown(now).unwrap_or(to);
        if to >= shown {
            *self = Edge {
                to: Some(to),
                from: to,
                since: now,
            };
            return (to, false);
        }
        if self.to != Some(to) {
            *self = Edge {
                to: Some(to),
                from: shown,
                since: now,
            };
        }
        (self.shown(now).unwrap_or(to), true)
    }

    fn shown(&mut self, now: f64) -> Option<f32> {
        let to = self.to?;
        // (A clock that began again, as a test's does.)
        self.since = self.since.min(now);
        let t = ((now - self.since) / BACK) as f32;
        Some(if t >= 1.0 {
            to
        } else {
            self.from + (to - self.from) * smooth(0.0, 1.0, t)
        })
    }
}

impl State {
    /// Wear `light` (none: the theme has none, or the switch is off). Another one frees the
    /// picture, whatever is still being made and the meshes.
    pub fn wear(&mut self, light: Option<&'static Light>) {
        if self.light.map(|l| l.id) != light.map(|l| l.id) {
            *self = State {
                light,
                ..State::default()
            };
        }
    }

    /// The light worn, by name.
    pub fn worn(&self) -> Option<&'static str> {
        self.light.map(|l| l.id)
    }

    /// Whether its picture is in memory, and what the last frame painted (tests).
    pub fn has_picture(&self) -> bool {
        self.picture.is_some()
    }

    pub fn painted(&self) -> Option<Painted> {
        self.painted
    }

    /// The picture for a copy that wants a raster of `want` pixels: the newest made, while
    /// another is made on a worker if that is not the one. A picture that cannot be drawn is
    /// not asked for twice.
    fn picture(&mut self, ctx: &Context, light: &'static Light, want: [u32; 2], now: f64) {
        match self.coming.as_ref().map(Receiver::try_recv) {
            Some(Ok(img)) => {
                if self.picture.is_none() {
                    self.since = now;
                }
                let name = "cantus-quiet-light";
                self.picture = Some(ctx.load_texture(name, img, TextureOptions::LINEAR));
                self.coming = None;
            }
            Some(Err(TryRecvError::Disconnected)) => self.coming = None,
            Some(Err(TryRecvError::Empty)) => return,
            None => {}
        }
        if self.asked == Some(want) {
            return;
        }
        self.asked = Some(want);
        let (tx, rx) = channel();
        let ctx = ctx.clone();
        let made = std::thread::Builder::new()
            .name("cantus-quiet-light".into())
            .spawn(move || {
                if let Some(img) = light.picture.draw(want) {
                    // (Nobody waits any more: the theme changed meanwhile.)
                    if tx.send(img).is_ok() {
                        ctx.request_repaint();
                    }
                }
            });
        self.coming = made.is_ok().then_some(rx);
    }
}

/// The right end of everything the light keeps clear of.
fn edge(app: &CantusApp) -> Ticks {
    let p = app.project();
    let v = &app.arrangement;
    let mut end = p.content_end().max(app.engine.position());
    for s in &p.sections {
        end = end.max(s.end());
    }
    if let Some((a, z)) = app.time_selection {
        end = end.max(a).max(z);
    }
    if let Some(at) = super::rec::live_end(app) {
        end = end.max(at);
    }
    if let Some(super::tools::Gesture::Draw {
        start, end: drawn, ..
    }) = v.gesture
    {
        end = end.max(start).max(drawn);
    }
    if v.drag.as_ref().is_some_and(|d| d.mode != DragMode::Slip) {
        for t in &p.tracks {
            for c in &t.clips {
                let r = (t.id, c.id);
                if let Some((by, longer, _)) = v.preview(super::paint::is_selected(app, r), r) {
                    end = end.max(c.end() + by + longer);
                }
            }
        }
    }
    end
}

/// Paint the light worn over what `b` has painted so far (the lanes' grounds and grid) and
/// under what it paints next.
pub(super) fn paint(
    b: &mut Brush,
    app: &CantusApp,
    st: &mut State,
    painter: &Painter,
    geo: &TimelineGeometry,
    lanes: Rect,
) {
    let Some(light) = st.light else {
        return;
    };
    st.painted = None;
    // An empty song says how to begin: its words stand on the plain ground.
    let p = app.project();
    if p.tracks.is_empty() && p.folders.is_empty() {
        st.edge = Edge::default();
        return;
    }
    let ctx = b.ctx().clone();
    let now = ctx.input(|i| i.time);
    let v = b.snap_rect(lanes);
    let to = ticks_to_beats(edge(app));
    let (beats, back) = st.edge.at(to, now);
    let room = |beats: f32| v.right() - geo.x(beats).max(v.left());
    if back && presence(room(to), v.height()) > 0.0 {
        moving(&ctx, Reason::Animation);
    }
    let seen = presence(room(beats), v.height());
    if seen <= 0.0 {
        return;
    }
    let ppp = b.ppp();
    let placed = light.place.put(v, ppp);
    let want = light.picture.raster(placed.first.size(), ppp);
    st.picture(&ctx, light, want, now);
    let Some(picture) = st.picture.as_ref().map(TextureHandle::id) else {
        return;
    };
    st.since = st.since.min(now);
    let come = ((now - st.since) / BACK) as f32;
    if come < 1.0 {
        moving(&ctx, Reason::Animation);
    }
    let made = Painted {
        lanes: v,
        from: geo.x(beats),
        share: seen * come.clamp(0.0, 1.0),
        picture,
        ppp,
    };
    if made.share > 0.0 {
        st.lay(light, made);
        // What is painted so far goes under it.
        b.flush(painter);
        for m in st.meshes.iter().filter(|m| !m.is_empty()) {
            painter.add(Shape::Mesh(m.clone()));
        }
        st.painted = Some(made);
    }
}

/// The mesh to fill: the one kept, unless a frame still holds it.
fn emptied(kept: &mut Arc<Mesh>, texture: TextureId) -> &mut Mesh {
    if Arc::get_mut(kept).is_none() {
        *kept = Arc::default();
    }
    let m = Arc::make_mut(kept);
    // (`Mesh::clear` gives the vertices' room back.)
    m.vertices.clear();
    m.indices.clear();
    m.texture_id = texture;
    m
}

impl State {
    /// The meshes for `made`, unless they are its already.
    fn lay(&mut self, light: &Light, made: Painted) {
        if self.laid == Some(made) {
            return;
        }
        self.laid = Some(made);
        let [picture, candle] = &mut self.meshes;
        pictures(emptied(picture, made.picture), light, &made);
        let candle = emptied(candle, TextureId::default());
        if let Some((hue, strength)) = light.glow {
            candle_glow(candle, light, &made, hue, strength);
        }
    }
}

/// A vertex's colour: `share` of white, added to the ground (no alpha of its own) or laid
/// over it.
fn tint(share: f32, paint: bool) -> Color32 {
    let v = (share.clamp(0.0, 1.0) * 255.0).round() as u8;
    Color32::from_rgba_premultiplied(v, v, v, if paint { v } else { 0 })
}

/// Two triangles for each cell between the columns `xs`, over the `rows + 1` heights
/// `row(0..=rows)`, each vertex as `at` says.
fn cells(
    m: &mut Mesh,
    xs: impl Iterator<Item = f32>,
    rows: usize,
    row: impl Fn(usize) -> f32,
    at: impl Fn(Pos2) -> (Pos2, Color32),
) {
    let high = rows as u32 + 1;
    for (i, x) in xs.enumerate() {
        let first = m.vertices.len() as u32;
        for j in 0..=rows {
            let pos = pos2(x, row(j));
            let (uv, color) = at(pos);
            m.vertices.push(Vertex { pos, uv, color });
        }
        if i == 0 {
            continue;
        }
        for a in (first..).take(rows) {
            let left = a - high;
            m.indices.extend([left, a, left + 1, left + 1, a, a + 1]);
        }
    }
}

/// Every copy of the picture that shows, each cut at the song's edge and stepped through
/// its fade.
fn pictures(m: &mut Mesh, light: &Light, made: &Painted) {
    let v = made.lanes;
    let placed = light.place.put(v, made.ppp);
    let (first, size) = (placed.first, placed.first.size());
    let from = made.from.max(v.left());
    let room = v.right() - from;
    let (over, steps) = light.place.steps(room);
    let share = made.share * light.strength;
    // A copy's far side is its neighbour's near one, to the bit: no line between them.
    let left = |i: usize| first.right() - i as f32 * size.x;
    let top = |j: usize| first.top() + j as f32 * size.y;
    for j in 0.. {
        for i in 0.. {
            let copy = Rect::from_min_max(pos2(left(i + 1), top(j)), pos2(left(i), top(j + 1)));
            let r = copy.intersect(Rect::from_min_max(pos2(from, v.top()), v.max));
            if r.width() > 0.0 && r.height() > 0.0 {
                let fade = (0..=steps).map(|n| made.from + over * n as f32 / steps as f32);
                let inside = fade.filter(|x| *x > r.left() && *x < r.right());
                let xs = std::iter::once(r.left())
                    .chain(inside)
                    .chain(std::iter::once(r.right()));
                let ys = [r.top(), r.bottom()];
                cells(
                    m,
                    xs,
                    1,
                    |j| ys[j],
                    |p| {
                        let uv = pos2(
                            (p.x - copy.left()) / copy.width(),
                            (p.y - copy.top()) / copy.height(),
                        );
                        let y = (p.y - v.top()) / v.height();
                        let f = light.place.fade(p.x - made.from, y, room);
                        (uv, tint(f * share, light.paint))
                    },
                );
            }
            if !placed.left || copy.left() <= from {
                break;
            }
        }
        if !placed.down || top(j + 1) >= v.bottom() {
            break;
        }
    }
}

/// The candle's glow over the empty ground: colour alone, in cells fine enough for its
/// slope, finer where it begins.
fn candle_glow(m: &mut Mesh, light: &Light, made: &Painted, hue: Color32, strength: f32) {
    const BEGINS: f32 = 160.0;
    let v = made.lanes;
    let from = made.from.max(v.left());
    let room = v.right() - from;
    let near = (0..8).map(|i| made.from + BEGINS * i as f32 / 8.0);
    let rest = (made.from + BEGINS).max(from);
    let far = (0..24).map(|i| rest + (v.right() - rest) * i as f32 / 24.0);
    let xs = std::iter::once(from)
        .chain(near.filter(|x| *x > from && *x < v.right()))
        .chain(far.filter(|x| *x > from && *x < v.right()))
        .chain(std::iter::once(v.right()));
    let row = |j: usize| v.top() + v.height() * j as f32 / 12.0;
    cells(m, xs, 12, row, |p| {
        let x = p.x - made.from;
        let f = light.place.fade(x, 0.0, room) * made.share * strength;
        let f = f * glow(p - v.min, vec2(v.width(), v.height()), x);
        let c = |v: u8| (f32::from(v) * f).round() as u8;
        let added = Color32::from_rgba_premultiplied(c(hue.r()), c(hue.g()), c(hue.b()), 0);
        (WHITE_UV, added)
    });
}

#[cfg(test)]
#[path = "arrangement_light_tests.rs"]
mod tests;
