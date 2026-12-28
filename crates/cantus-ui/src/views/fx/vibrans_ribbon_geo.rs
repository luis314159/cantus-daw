//! Where the held note lies on the pitch ribbon's LCD (round 51): its time across counted from
//! the note, its scale in cents, the cycle that is measured, the depth's arrow, the words that
//! make room for each other — and the two channels' pitch laid along it. Board points, no
//! painting: the tests hold the law over every setting.

use super::super::super::board::Map;
use super::pitch_at;
use cantus_dsp::modfx_lfo::Shape;
use cantus_dsp::vibrans::VibransSettings;
use egui::Pos2;

/// The plot on the board: its left and right ends, its middle, half its height.
pub(super) const PX0: f32 = 80.0;
pub(super) const PX1: f32 = 956.0;
pub(super) const CY: f32 = 217.0;
pub(super) const H: f32 = 105.0;
/// The vibrato's three knobs, each under its part of the ribbon.
pub(super) const RISE_X: f32 = 330.0;
pub(super) const RATE_X: f32 = 492.0;
pub(super) const DEPTH_X: f32 = 680.0;
/// The share of the time across that is before the note.
const LEAD: f64 = 0.085;
/// How far (points) the measured cycle keeps from the end of the rise.
const CLEAR: f64 = 7.0;
/// Two measures' words keep this apart.
pub(super) const APART: f32 = 22.0;

/// The held note as the settings make it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) struct Geo {
    /// The LFO's rate, Hz, and the rise, seconds.
    pub(super) f: f64,
    pub(super) rise: f64,
    /// Seconds across, and those before the note.
    pub(super) total: f64,
    pub(super) lead: f64,
    /// The cents at the plot's edge, points a cent, and the depth in points.
    pub(super) cents: f32,
    pub(super) k: f32,
    pub(super) reach: f32,
    /// The cycle that is measured, crest to crest: seconds from the note.
    pub(super) a: f64,
    pub(super) b: f64,
    /// Where the depth's arrow stands.
    pub(super) dx: f32,
}

impl Geo {
    pub(super) fn of(vs: &VibransSettings, hz: f64) -> Geo {
        let f = hz.max(1e-3);
        let rise = f64::from(vs.rise_ms.max(0.0)) * 0.001;
        let depth = vs.depth_cents.max(0.0);
        let cents = if depth > 48.0 { 100.0 } else { 50.0 };
        let total = 1.4f64.max((rise + 0.12) / 0.62).max(rise + 0.12 + 1.75 / f);
        let mut g = Geo {
            f,
            rise,
            total,
            lead: total * LEAD,
            cents,
            k: H / cents,
            reach: depth * H / cents,
            a: 0.0,
            b: 0.0,
            dx: DEPTH_X,
        };
        let triangle = vs.lfo.shape == Shape::Triangle;
        (g.a, g.b) = g.measured(triangle);
        if g.b > g.end() {
            // A long rise and a cycle about as long as what is left of the picture: a hair
            // more time across holds it whole.
            g.total = (g.b + 0.004) / (1.0 - LEAD);
            g.lead = g.total * LEAD;
            (g.a, g.b) = g.measured(triangle);
        }
        // The arrow at full depth and clear of the measured cycle: after it, or before it when
        // it ends at the picture's.
        let (a, b, end) = (g.x(g.a), g.x(g.b), g.x(g.rise));
        if end > DEPTH_X - 12.0 || (a - 14.0 < DEPTH_X && DEPTH_X < b + 14.0) {
            g.dx = if b + 14.0 > PX1 - 8.0 && a - 22.0 > end + 12.0 {
                a - 22.0
            } else {
                (b + 22.0).min(PX1 - 8.0)
            };
        }
        g
    }

    /// The first crest (a sine's are at whole and half cycles, a triangle's pitch turns a
    /// quarter later) clear of the rise whose cycle has its middle nearest the Rate knob.
    fn measured(&self, triangle: bool) -> (f64, f64) {
        let px = f64::from(PX1 - PX0) / self.total;
        let first = ((self.rise * self.f * 2.0) as usize).saturating_sub(2);
        let mut best: Option<(f32, f64, f64)> = None;
        for n in first..first + 4000 {
            let a = (n as f64 * 0.5 + if triangle { 0.25 } else { 0.0 }) / self.f;
            let b = a + 1.0 / self.f;
            if b > self.end() - 0.004 && best.is_some() {
                break;
            }
            if (a - self.rise) * px < CLEAR {
                continue;
            }
            let off = (0.5 * (self.x(a) + self.x(b)) - RATE_X).abs();
            if best.is_none_or(|q| off < q.0) {
                best = Some((off, a, b));
            }
            if b > self.end() {
                break;
            }
        }
        best.map_or((self.rise, self.rise + 1.0 / self.f), |q| (q.1, q.2))
    }

    /// The seconds from the note to the picture's right end.
    pub(super) fn end(&self) -> f64 {
        self.total - self.lead
    }

    /// The board's x of `t` seconds from the note.
    pub(super) fn x(&self, t: f64) -> f32 {
        PX0 + (PX1 - PX0) * ((t + self.lead) / self.total) as f32
    }

    /// The depth's share at `t`: nothing before the note, then the rise.
    pub(super) fn env(&self, t: f64) -> f32 {
        if t < 0.0 {
            0.0
        } else if self.rise <= 0.0 {
            1.0
        } else {
            (t / self.rise).min(1.0) as f32
        }
    }

    /// The step of the seconds under the plot: at most seven of them.
    pub(super) fn step(&self) -> f64 {
        const STEPS: [f64; 11] = [0.1, 0.2, 0.25, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 30.0, 60.0];
        let fits = |v: &f64| self.end() / v <= 7.2;
        STEPS.into_iter().find(fits).unwrap_or(120.0)
    }

    /// When, in the measured cycle, the LFO is at `phase` (seconds from the note).
    pub(super) fn turn(&self, phase: f64) -> f64 {
        let from = self.a * self.f;
        let mut c = from.floor() + phase;
        if c < from - 1e-9 {
            c += 1.0;
        }
        if c > from + 1.0 + 1e-9 {
            c -= 1.0;
        }
        c / self.f
    }

    /// Milliseconds a point across, for the handle: of four seconds at most, or a slow cycle
    /// would make it wild.
    pub(super) fn ms_a_point(&self) -> f32 {
        self.total.min(4.0) as f32 * 1000.0 / (PX1 - PX0)
    }
}

/// Words in one line, their middles wanted at `at` (left to right), as wide as `wide`: inside
/// the plot, and pushed apart until [`APART`] is between them.
pub(super) fn make_room(at: &mut [f32], wide: &[f32]) {
    let n = at.len().min(wide.len());
    for (c, w) in at.iter_mut().zip(wide) {
        *c = c.min(PX1 - 0.5 * w).max(PX0 + 0.5 * w);
    }
    for _ in 0..40 {
        for i in 1..n {
            let over = at[i - 1] + 0.5 * wide[i - 1] + APART - (at[i] - 0.5 * wide[i]);
            if over > 0.0 {
                let left = (0.5 * over).min(at[i - 1] - 0.5 * wide[i - 1] - PX0);
                at[i - 1] -= left;
                at[i] += over - left;
            }
        }
        if let (Some(c), Some(w)) = (at[..n].last_mut(), wide[..n].last()) {
            *c = c.min(PX1 - 0.5 * w);
        }
    }
}

/// A stretch of the ribbon's surface between two crossings: from and to in
/// [`Curves::surface`], and whether the left channel is the one above.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) struct Side {
    pub(super) from: usize,
    pub(super) to: usize,
    pub(super) left: bool,
}

/// The two channels' pitch along the note, worked out again only when a setting changes.
#[derive(Debug, Default)]
pub(super) struct Curves {
    of: Option<(VibransSettings, Geo)>,
    times: Vec<f64>,
    /// Across, the left's height, the right's (board points).
    at: Vec<[f32; 3]>,
    /// The surface between them, cut where they cross, and its stretches.
    pub(super) surface: Vec<[f32; 3]>,
    pub(super) sides: Vec<Side>,
    /// The left's and the right's edge on screen.
    pub(super) lines: [Vec<Pos2>; 2],
}

impl Curves {
    /// The curves of `vs` along `g`, laid on the board.
    pub(super) fn lay(&mut self, vs: &VibransSettings, g: &Geo, m: &Map) {
        if self.of != Some((*vs, *g)) {
            self.of = Some((*vs, *g));
            self.sample(vs, g);
            self.cut();
        }
        for (side, line) in self.lines.iter_mut().enumerate() {
            line.clear();
            line.extend(self.at.iter().map(|q| m.p(q[0], q[side + 1])));
        }
    }

    fn sample(&mut self, vs: &VibransSettings, g: &Geo) {
        // Enough for the fastest turns to be round; a slow one is as fine as the screen.
        let n = (g.end() * g.f * 48.0).clamp(720.0, 3600.0) as usize;
        let times = &mut self.times;
        times.clear();
        times.extend((0..=n).map(|i| g.total * i as f64 / n as f64 - g.lead));
        // The corners: the note, the end of the rise and of the picture, a triangle's jumps
        // from one pitch to the other.
        times.extend([-1e-6 * g.total, 0.0, g.rise, g.end()]);
        if vs.lfo.shape == Shape::Triangle {
            for ahead in [0.0, f64::from(vs.spread)] {
                for i in 0..(2.0 * g.end() * g.f) as usize + 2 {
                    let c = 0.25 + 0.5 * i as f64 - ahead;
                    times.extend([(c - 1.01e-3) / g.f, (c + 1.01e-3) / g.f]);
                }
            }
        }
        times.retain(|t| (-g.lead..=g.end()).contains(t));
        times.sort_by(f64::total_cmp);
        times.dedup_by(|a, b| *a - *b < 1e-9);
        self.at.clear();
        self.at.extend(times.iter().map(|&t| {
            let (l, r) = if t < 0.0 {
                (0.0, 0.0)
            } else {
                pitch_at(vs, t * g.f)
            };
            let far = g.env(t) * g.reach;
            [g.x(t), CY - l * far, CY - r * far]
        }));
    }

    /// The surface between the two edges, a stretch from each crossing to the next.
    fn cut(&mut self) {
        self.surface.clear();
        self.sides.clear();
        let mut above: Option<bool> = None;
        let mut from = 0;
        for (i, &[x, l, r]) in self.at.iter().enumerate() {
            let d = r - l;
            // A hair apart is together (a triangle's two pitches agree but for rounding).
            let now = (d.abs() > 0.02).then_some(d > 0.0);
            if let (Some(was), Some(is)) = (above, now) {
                if was != is {
                    let [x0, l0, r0] = self.at[i - 1];
                    let d0 = r0 - l0;
                    let u = if d0 == d { 0.0 } else { d0 / (d0 - d) };
                    let y = l0 + (l - l0) * u;
                    let cross = [x0 + (x - x0) * u, y, y];
                    self.surface.push(cross);
                    let to = self.surface.len();
                    let left = was;
                    self.sides.push(Side { from, to, left });
                    from = to;
                    self.surface.push(cross);
                }
            }
            above = now.or(above);
            self.surface.push([x, l, r]);
        }
        if let Some(left) = above {
            let to = self.surface.len();
            self.sides.push(Side { from, to, left });
        }
    }
}

#[cfg(test)]
#[path = "vibrans_ribbon_tests.rs"]
mod tests;
