//! The pointer on Fluctus's curve: a point dragged, a segment bent, a point added or taken
//! away, and the draw tools (ADR 0196) — the pencil, the line and a random curve — each one
//! step of undo. Nothing is edited until the pointer moves.

use super::super::curve::{grab, point_at_segment, Grab};
use super::super::{curve_points, State};
use super::{shape_now, GRIDS};
use crate::views::fx::host::FxHost;
use cantus_core::fx::fluctus::{point_keys, POINTS};
use cantus_core::fx::fluctus_shapes::{self as shapes, ShapePoint};
use cantus_dsp::fluctus::FluctusSettings;
use egui::{pos2, Pos2, Rect};

/// The plot's two cycles: x of a place `u` (0 … 2) and back, y of a level and back.
#[derive(Copy, Clone, Debug)]
pub(super) struct Plot {
    pub r: Rect,
}

impl Plot {
    pub fn x(&self, u: f32) -> f32 {
        self.r.left() + self.r.width() * u * 0.5
    }
    pub fn y(&self, v: f32) -> f32 {
        self.r.bottom() - self.r.height() * v
    }
    /// The place in the cycle (0 … 1) under screen x, and which cycle.
    pub fn u(&self, px: f32) -> (f32, usize) {
        let t = self.t(px);
        (t.fract(), t as usize)
    }
    /// The place under screen x over both cycles, past their ends too.
    pub fn along(&self, px: f32) -> f32 {
        (px - self.r.left()) / self.r.width() * 2.0
    }
    /// The place under screen x over both cycles (0 … 2).
    pub fn t(&self, px: f32) -> f32 {
        self.along(px).clamp(0.0, 1.9999)
    }
    pub fn v(&self, py: f32) -> f32 {
        ((self.r.bottom() - py) / self.r.height()).clamp(0.0, 1.0)
    }
}

/// The steps of the chosen grid in one cycle of `cb` beats (0: off).
pub(super) fn grid_steps(grid: usize, cb: f32) -> f32 {
    let beats = GRIDS[grid.min(GRIDS.len() - 1)].1;
    if beats <= 0.0 {
        0.0
    } else {
        (cb / beats).round().max(1.0)
    }
}

/// How near a point the pointer must be to take it, points at 100 %.
const NEAR: f32 = 9.0;

/// The nearest point within reach of `at`, in either cycle: its number, where it stands and
/// its cycle.
pub(super) fn nearest(
    fs: &FluctusSettings,
    plot: Plot,
    at: Pos2,
    k: f32,
) -> Option<(usize, Pos2, f32)> {
    let (pts, n) = curve_points(fs);
    pts[..n]
        .iter()
        .flat_map(|(i, q)| [0.0f32, 1.0].map(|c| (*i, pos2(plot.x(q.x + c), plot.y(q.y)), c)))
        .filter(|q| q.1.distance(at) <= NEAR * k)
        .min_by(|a, b| a.1.distance(at).total_cmp(&b.1.distance(at)))
}

/// The pointer on the curve: drag a point (on the chosen grid; Shift: off it), drag a
/// segment up or down to bend it, double-click to add a point or take one away.
#[allow(clippy::too_many_arguments)]
pub(super) fn edit(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &egui::Ui,
    resp: &egui::Response,
    plot: Plot,
    fs: &FluctusSettings,
    cb: f32,
    k: f32,
) {
    if st.face.tool != 0 {
        draw(host, st, ui, resp, plot, fs, cb);
        return;
    }
    let fine = ui.input(|i| i.modifiers.shift);
    let steps = grid_steps(st.face.grid, cb);
    // A place on the grid (Shift: off it).
    let snap = |u: f32| {
        if fine || steps <= 0.0 {
            u
        } else {
            ((u * steps).round() / steps).min(1.0)
        }
    };
    if resp.drag_started() {
        let origin = ui.input(|i| i.pointer.press_origin());
        if let Some(at) = origin.or(resp.interact_pointer_pos()) {
            st.gesture += 1;
            let near = nearest(fs, plot, at, k);
            if let Some((n, ..)) = near {
                st.selected = Some(n);
            }
            st.drag = grab(fs, at, near, plot.u(at.x).0);
        }
    }
    if let (Some(g), Some(at), true) = (st.drag, resp.interact_pointer_pos(), resp.dragged()) {
        match g {
            Grab::Held => {}
            Grab::Point { n, off, cycle } => {
                // In the cycle it was taken in: at its ends it stops.
                let at = at + off;
                let u = snap((plot.along(at.x) - cycle).clamp(0.0, 1.0));
                let keys = point_keys()[n];
                host.apply(
                    &[(keys[1], Some(u)), (keys[2], Some(plot.v(at.y)))],
                    "cmd.fluctus_point",
                    Some(st.gesture),
                );
            }
            Grab::Tension { n, from, y0 } => {
                // Dragging up bulges the segment up, whichever way it runs.
                let (pts, count) = curve_points(fs);
                let j = pts[..count].iter().position(|(i, _)| *i == n);
                let rising = j.is_none_or(|j| pts[(j + 1) % count].1.y >= pts[j].1.y);
                let delta = (y0 - at.y) / (80.0 * k);
                let t = if rising { from - delta } else { from + delta };
                let key = point_keys()[n][3];
                host.set(key, t.clamp(-1.0, 1.0), Some(key));
            }
        }
    }
    let over = ui.input(|i| i.pointer.hover_pos());
    if let Some(at) = over.or(resp.interact_pointer_pos()) {
        let on_point = nearest(fs, plot, at, k).is_some();
        point_at_segment(ui, resp, fs, st.drag, on_point, plot.u(at.x).0);
    }
    if resp.drag_stopped() && !matches!(st.drag.take(), None | Some(Grab::Held)) {
        host.end_gesture();
    }
    if resp.clicked() {
        if let Some(at) = resp.interact_pointer_pos() {
            if let Some((n, ..)) = nearest(fs, plot, at, k) {
                st.selected = Some(n);
            }
        }
    }
    if resp.double_clicked() {
        let Some(at) = resp.interact_pointer_pos() else {
            return;
        };
        let used = fs.points.iter().flatten().count();
        match nearest(fs, plot, at, k) {
            Some((n, ..)) if used > 1 => {
                let keys = point_keys()[n];
                let mut edits: [(&str, Option<f32>); 5] = [(keys[0], Some(0.0)); 5];
                for f in 1..5 {
                    edits[f] = (keys[f], None);
                }
                host.apply(&edits, "cmd.fluctus_point_remove", None);
                if st.selected == Some(n) {
                    st.selected = None;
                }
            }
            Some(_) => {}
            None => {
                if let Some(n) = (0..POINTS).find(|n| fs.points[*n].is_none()) {
                    let keys = point_keys()[n];
                    host.apply(
                        &[
                            (keys[0], Some(1.0)),
                            (keys[1], Some(snap(plot.u(at.x).0))),
                            (keys[2], Some(plot.v(at.y))),
                            (keys[3], Some(0.0)),
                            (keys[4], Some(0.0)),
                        ],
                        "cmd.fluctus_point_add",
                        None,
                    );
                    st.selected = Some(n);
                }
            }
        }
    }
}

/// A random stepped curve on the grid (ADR 0196): one held level per step, in eighths, from
/// the editor's seed — one command, one undo.
pub(super) fn random(host: &mut dyn FxHost, st: &mut State, cb: f32) {
    st.face.seed = st.face.seed.wrapping_add(1);
    let steps = grid_steps(st.face.grid, cb);
    let steps = if steps <= 0.0 {
        8
    } else {
        (steps as usize).clamp(2, POINTS)
    };
    let pts = random_shape(st.face.seed, steps);
    host.apply(&shapes::shape_edits(&pts), "cmd.fluctus_draw", None);
}

/// `steps` held levels from `seed`, the same for the same seed.
pub fn random_shape(seed: u32, steps: usize) -> Vec<ShapePoint> {
    let mut x = seed.wrapping_mul(0x9E37_79B9) | 1;
    (0..steps)
        .map(|i| {
            x ^= x << 13;
            x ^= x >> 17;
            x ^= x << 5;
            let v = (x >> 8) as f32 / 16_777_216.0;
            [i as f32 / steps as f32, (v * 8.0).round() / 8.0, 0.0, 2.0]
        })
        .collect()
}

/// The pencil's and the line's drag on the glass (ADR 0196): the stroke is kept as the
/// pointer moves and drawn over the curve; on release it becomes the curve's points — one
/// command («Draw Fluctus's curve»), one undo.
fn draw(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &egui::Ui,
    resp: &egui::Response,
    plot: Plot,
    fs: &FluctusSettings,
    cb: f32,
) {
    let ed = &mut st.face;
    let here = |pos: Pos2| [plot.t(pos.x), plot.v(pos.y)];
    if resp.drag_started() {
        ed.stroke.clear();
        let origin = ui.input(|i| i.pointer.press_origin());
        if let Some(pos) = origin.or(resp.interact_pointer_pos()) {
            ed.stroke.push(here(pos));
        }
    }
    if resp.dragged() && !ed.stroke.is_empty() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let q = here(pos);
            if ed.tool == 1 {
                let last = ed.stroke[ed.stroke.len() - 1];
                if (last[0] - q[0]).abs() > 0.002 || (last[1] - q[1]).abs() > 0.004 {
                    ed.stroke.push(q);
                }
            } else {
                ed.stroke.truncate(1);
                ed.stroke.push(q);
            }
        }
    }
    if resp.drag_stopped() && !ed.stroke.is_empty() {
        let stroke = std::mem::take(&mut ed.stroke);
        let fine = ui.input(|i| i.modifiers.shift);
        let steps = if fine { 0.0 } else { grid_steps(ed.grid, cb) };
        let pts = if ed.tool == 1 {
            pencil(&stroke)
        } else {
            line(&shape_now(fs), &stroke, steps)
        };
        if pts.len() >= 2 {
            host.apply(&shapes::shape_edits(&pts), "cmd.fluctus_draw", None);
        }
    }
}

/// A pencil's path (places over both cycles, levels) as the curve's points: in the cycle
/// it began in, in place order, thinned to what the curve holds.
pub fn pencil(stroke: &[[f32; 2]]) -> Vec<ShapePoint> {
    let Some(first) = stroke.first() else {
        return Vec::new();
    };
    let cyc = first[0].floor();
    let pts: Vec<[f32; 2]> = stroke
        .iter()
        .map(|q| [(q[0] - cyc).clamp(0.0, 1.0), q[1].clamp(0.0, 1.0)])
        .collect();
    thin(&pts, POINTS)
        .into_iter()
        .map(|q| [q[0], q[1], 0.0, 0.0])
        .collect()
}

/// A line dragged from the stroke's first place to its last (on the grid of `steps`, 0:
/// off): the points between them give way to its two ends.
pub fn line(now: &[ShapePoint], stroke: &[[f32; 2]], steps: f32) -> Vec<ShapePoint> {
    let (Some(a), Some(z)) = (stroke.first(), stroke.last()) else {
        return Vec::new();
    };
    let cyc = a[0].floor();
    let snap = |t: f32| {
        let u = (t - cyc).clamp(0.0, 1.0);
        if steps > 0.0 {
            (u * steps).round() / steps
        } else {
            u
        }
    };
    let (mut a, mut z) = ([snap(a[0]), a[1]], [snap(z[0]), z[1]]);
    if z[0] < a[0] {
        std::mem::swap(&mut a, &mut z);
    }
    if z[0] - a[0] < 1e-3 {
        return Vec::new();
    }
    let mut out: Vec<ShapePoint> = now
        .iter()
        .filter(|q| q[0] < a[0] - 1e-4 || q[0] > z[0] + 1e-4)
        .take(POINTS - 2)
        .copied()
        .collect();
    out.push([a[0], a[1], 0.0, 0.0]);
    out.push([z[0], z[1], 0.0, 0.0]);
    out.sort_by(|p, q| p[0].total_cmp(&q[0]));
    out
}

/// A path thinned (Ramer–Douglas–Peucker) to at most `most` points: in place order, the
/// tolerance raised until it fits.
pub fn thin(path: &[[f32; 2]], most: usize) -> Vec<[f32; 2]> {
    let mut pts = path.to_vec();
    pts.sort_by(|a, b| a[0].total_cmp(&b[0]));
    pts.dedup_by(|a, b| (a[0] - b[0]).abs() < 1e-4);
    if pts.len() <= 2 {
        return pts;
    }
    let mut eps = 0.004;
    loop {
        let mut keep = vec![false; pts.len()];
        keep[0] = true;
        keep[pts.len() - 1] = true;
        rdp(&pts, 0, pts.len() - 1, eps, &mut keep);
        if keep.iter().filter(|k| **k).count() <= most.max(2) {
            return pts
                .iter()
                .zip(&keep)
                .filter(|(_, k)| **k)
                .map(|(q, _)| *q)
                .collect();
        }
        eps *= 1.5;
    }
}

fn rdp(p: &[[f32; 2]], a: usize, z: usize, eps: f32, keep: &mut [bool]) {
    if z <= a + 1 {
        return;
    }
    let (dx, dy) = (p[z][0] - p[a][0], p[z][1] - p[a][1]);
    let len = (dx * dx + dy * dy).sqrt().max(1e-9);
    let mut far = (0.0f32, a);
    for (i, q) in p.iter().enumerate().take(z).skip(a + 1) {
        let d = ((q[0] - p[a][0]) * dy - (q[1] - p[a][1]) * dx).abs() / len;
        if d > far.0 {
            far = (d, i);
        }
    }
    if far.0 > eps {
        keep[far.1] = true;
        rdp(p, a, far.1, eps, keep);
        rdp(p, far.1, z, eps, keep);
    }
}
