//! The two lines of Fluctus's glass: the shape as it is drawn, and the level the unit gives
//! with it — the shape through Depth and Smoothing, the engine's own law (`cantus_dsp`'s
//! `Fluctus::step`) over a cycle that repeats. Worked out when a parameter or the tempo
//! changes, not each frame.

use cantus_core::fx::fluctus::POINTS;
use cantus_dsp::fluctus::{Curve, CurvePoint, FluctusSettings};

/// Steps of a cycle the level is worked out in: over four a pixel at 100 %, so a jump that
/// Smoothing rounds is seen round.
const STEPS: usize = 1600;
/// How far, in levels, a line kept may stand from the line worked out: a quarter of a point.
const HAIR: f32 = 1e-3;

/// What the two lines come from.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Law {
    points: [Option<CurvePoint>; POINTS],
    depth: f32,
    smooth_ms: f32,
    span_ms: f32,
}

/// The two lines over one cycle: places in it (0 … 1) and levels.
#[derive(Clone, Debug, Default)]
pub struct Level {
    law: Option<Law>,
    /// The shape as it is drawn.
    pub shape: Vec<[f32; 2]>,
    /// The level the unit gives.
    pub given: Vec<[f32; 2]>,
}

impl Level {
    /// The lines of `fs` with a cycle `span_ms` long.
    pub fn follow(&mut self, fs: &FluctusSettings, span_ms: f32) {
        let law = Law {
            points: fs.points,
            depth: fs.depth,
            smooth_ms: fs.smooth_ms,
            span_ms,
        };
        if self.law == Some(law) {
            return;
        }
        self.law = Some(law);
        self.shape = slim(&drawn(fs), HAIR);
        self.given = slim(&given(fs, span_ms), HAIR);
    }

    /// How far (in levels) the place `u` of the cycle at the level `v` is from the nearer
    /// line.
    pub fn off(&self, u: f32, v: f32) -> f32 {
        let off = |line: &[[f32; 2]]| {
            line.windows(2)
                .filter(|q| q[0][0] <= u && u <= q[1][0])
                .map(|q| {
                    let (a, z) = (q[0], q[1]);
                    let wide = z[0] - a[0];
                    if wide < 1e-6 {
                        // Upright: anywhere along it is on it.
                        let (low, high) = (a[1].min(z[1]), a[1].max(z[1]));
                        return (low - v).max(v - high).max(0.0);
                    }
                    (a[1] + (z[1] - a[1]) * (u - a[0]) / wide - v).abs()
                })
                .fold(f32::MAX, f32::min)
        };
        off(&self.shape).min(off(&self.given))
    }
}

/// The shape over one cycle, its jumps upright: at each point the level it comes from and the
/// level it starts, and wherever a segment itself jumps (stairs, a pulse).
fn drawn(fs: &FluctusSettings) -> Vec<[f32; 2]> {
    const N: usize = 240;
    let c = Curve::new(&fs.points, cantus_engine::fx::fluctus::shape_at);
    let mut places: Vec<(f32, bool)> = (0..=N).map(|i| (i as f32 / N as f32, false)).collect();
    places.extend(c.points().iter().map(|q| (q.x, true)));
    places.sort_by(|a, b| a.0.total_cmp(&b.0));
    let mut out: Vec<[f32; 2]> = Vec::with_capacity(places.len() + 2 * POINTS);
    for (u, point) in places {
        if point && u > 0.0 {
            out.push([u, c.at((u - 1e-5).max(0.0))]);
        }
        let v = c.at(u.min(0.9999));
        if let Some(last) = out.last().copied() {
            if (v - last[1]).abs() > 0.3 {
                out.push([u, last[1]]);
            }
        }
        out.push([u, v]);
    }
    out
}

/// The level the unit gives over one cycle `span_ms` long that has gone round before, so it
/// starts as it ends: `1 − depth · (1 − curve)`, glided by Smoothing.
pub fn given(fs: &FluctusSettings, span_ms: f32) -> Vec<[f32; 2]> {
    let n = STEPS as f32;
    let k = if fs.smooth_ms > 0.0 {
        1.0 - cantus_dsp::math::exp(-span_ms / n / fs.smooth_ms)
    } else {
        1.0
    };
    // A step's glide has run at its end; with none, its level is its middle's.
    let at = if k < 1.0 { 1.0 } else { 0.5 };
    let c = Curve::new(&fs.points, cantus_engine::fx::fluctus::shape_at);
    let goal: Vec<f32> = (0..STEPS)
        .map(|i| super::super::level_at(fs, &c, (i as f32 + 0.5) / n))
        .collect();
    let mut level = 1.0f32;
    for goal in goal.iter().chain(&goal) {
        level += (goal - level) * k;
    }
    let mut out = Vec::with_capacity(STEPS + 2 * POINTS + 2);
    out.push([0.0, level]);
    for (i, goal) in goal.iter().enumerate() {
        let last = level;
        level += (goal - level) * k;
        // With no Smoothing a jump stays upright.
        if k > 0.6 && (level - last).abs() > 0.1 {
            let u = i as f32 / n;
            out.push([u, last]);
            out.push([u, level]);
        }
        out.push([(i as f32 + at) / n, level]);
    }
    if k >= 1.0 {
        out.push([1.0, level]);
    }
    out
}

/// `line` with the points taken out that stand no farther than `hair` over or under what is
/// kept (a curve of a few dozen points where it bends, two where it does not).
fn slim(line: &[[f32; 2]], hair: f32) -> Vec<[f32; 2]> {
    let Some(last) = line.len().checked_sub(1) else {
        return Vec::new();
    };
    let mut keep = vec![false; line.len()];
    keep[0] = true;
    keep[last] = true;
    mark(line, 0, last, hair, &mut keep);
    line.iter()
        .zip(&keep)
        .filter(|(_, k)| **k)
        .map(|(q, _)| *q)
        .collect()
}

/// Marks in `keep` the points between `a` and `z` farthest from the line that joins them,
/// until none is farther than `hair`.
fn mark(line: &[[f32; 2]], a: usize, z: usize, hair: f32, keep: &mut [bool]) {
    if z <= a + 1 {
        return;
    }
    let (p, q) = (line[a], line[z]);
    let wide = (q[0] - p[0]).max(1e-9);
    let mut far = (0.0f32, a);
    for (i, at) in line.iter().enumerate().take(z).skip(a + 1) {
        let d = (p[1] + (q[1] - p[1]) * (at[0] - p[0]) / wide - at[1]).abs();
        if d > far.0 {
            far = (d, i);
        }
    }
    if far.0 > hair {
        keep[far.1] = true;
        mark(line, a, far.1, hair, keep);
        mark(line, far.1, z, hair, keep);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_dsp::fluctus::{Fluctus, T_LEVEL};
    use cantus_dsp::modfx_clock::Transport;

    const SR: f32 = 48_000.0;

    /// The unit on a constant 1 at 120 BPM, a quarter a cycle, after three cycles: its
    /// output and the level it says, sample by sample over the fourth.
    fn played(fs: &FluctusSettings) -> Vec<(f32, f32)> {
        const SPAN: usize = 24_000;
        let mut d = Fluctus::new(SR, cantus_engine::fx::fluctus::shape_at);
        d.set(fs);
        d.reset();
        let mut out = Vec::with_capacity(SPAN);
        for i in 0..4 * SPAN {
            d.set_transport(&Transport {
                samples: i as i64,
                tempo_bpm: 120.0,
                playing: true,
            });
            let (mut l, mut r) = ([1.0f32], [1.0f32]);
            d.process(&mut l, &mut r);
            if i >= 3 * SPAN {
                let mut t = [0.0f32; 64];
                d.telemetry(&mut t);
                out.push((l[0], t[T_LEVEL]));
            }
        }
        out
    }

    /// The level of a line at `u`.
    fn at(line: &[[f32; 2]], u: f32) -> f32 {
        let j = line.partition_point(|q| q[0] <= u).clamp(1, line.len() - 1);
        let (a, z) = (line[j - 1], line[j]);
        let wide = z[0] - a[0];
        if wide < 1e-7 {
            return z[1];
        }
        a[1] + (z[1] - a[1]) * (u - a[0]) / wide
    }

    /// The bold line is the level the engine gives on a constant 1, within 1 %.
    #[test]
    fn the_bold_line_is_the_level_the_engine_gives() {
        for depth in [0.45f32, 1.0] {
            for smooth_ms in [0.0f32, 2.0, 50.0] {
                let fs = FluctusSettings {
                    depth,
                    smooth_ms,
                    ..FluctusSettings::default()
                };
                let heard = played(&fs);
                let mut level = Level::default();
                level.follow(&fs, 500.0);
                for (i, (out, said)) in heard.iter().enumerate().step_by(37) {
                    // The sample that ends at `u`.
                    let u = (i as f32 + 1.0) / heard.len() as f32;
                    // The three samples round an upright jump are on either side of it.
                    if smooth_ms == 0.0 && !(3..heard.len() - 3).contains(&i) {
                        continue;
                    }
                    let drawn = at(&level.given, u);
                    assert!(
                        (drawn - out).abs() < 0.01 && (out - said).abs() < 1e-6,
                        "depth {depth}, smoothing {smooth_ms}, at {u}: {drawn} drawn, {out} given"
                    );
                }
                let least = level.given.iter().fold(1.0f32, |a, q| a.min(q[1]));
                assert!(
                    least >= 1.0 - depth - 1e-4,
                    "never under the floor: {least}"
                );
            }
        }
    }

    /// With Depth at 100 % and Smoothing at 0 both lines are one; at Depth 0 the level is
    /// whole whatever the shape.
    #[test]
    fn the_two_lines_are_one_at_full_depth_with_no_smoothing() {
        let mut fs = FluctusSettings {
            depth: 1.0,
            smooth_ms: 0.0,
            ..FluctusSettings::default()
        };
        let mut level = Level::default();
        level.follow(&fs, 500.0);
        for i in 1..400 {
            let u = i as f32 / 400.0;
            let (a, b) = (at(&level.shape, u), at(&level.given, u));
            assert!((a - b).abs() < 0.01, "at {u}: {a} drawn, {b} given");
            assert!(level.off(u, b) < 0.01);
        }
        fs.depth = 0.0;
        level.follow(&fs, 500.0);
        assert!(level.given.iter().all(|q| q[1] == 1.0));
        assert!(level.shape.iter().any(|q| q[1] < 0.01), "as it is drawn");
    }

    /// A held jump stays upright in both lines with no Smoothing.
    #[test]
    fn a_jump_with_no_smoothing_is_upright() {
        let mut points = [None; POINTS];
        for (i, y) in [(0, 1.0), (1, 0.0)] {
            points[i] = Some(CurvePoint {
                x: i as f32 * 0.5,
                y,
                tension: 0.0,
                shape: 2,
            });
        }
        let fs = FluctusSettings {
            depth: 1.0,
            smooth_ms: 0.0,
            points,
            ..FluctusSettings::default()
        };
        let mut level = Level::default();
        level.follow(&fs, 500.0);
        for line in [&level.shape, &level.given] {
            let upright = line
                .windows(2)
                .any(|q| (q[0][0] - q[1][0]).abs() < 1e-6 && (q[0][1] - q[1][1]).abs() > 0.99);
            assert!(upright, "{line:?}");
            assert!(line.len() < 16, "{} points for two levels", line.len());
        }
    }
}
