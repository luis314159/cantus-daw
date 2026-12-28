//! What Terminus's true-peak safety stage hears besides its own detector (ADR 0026, amended
//! in round 51; `docs/round51/terminus-ceiling.md`).
//!
//! The stage's detector reads 16 samples a side and hears little above 0.46 of the sample
//! rate. A quick gain, a clipper's edge or a bright master leaves sound up there, and an
//! exact meter then reads the output over its ceiling: by up to 0.4 dB on real pieces, 1.6
//! through the clipper. No reader of a sane length hears the last sliver of the band, so
//! where the sound goes over, that sliver is taken off and what is left, which can be
//! read, is what the gain holds. It is the way of Tonsor's guard, with its filters
//! ([`crate::tonsor_guard`], which explains each), in this stage's own window.
//!
//! - **Beside, not instead.** The old detector and its margin stay as they were. This one
//!   speaks only from [`ACT`] over the ceiling, and until it does the stage's output is
//!   what it always was, to the bit. Not from the ceiling itself: both gain stages leave
//!   everything they hold standing there, and two readers never agree to the hundredth. It
//!   can read a peak that stands at the ceiling as over it, so the promise is: a sound that
//!   never comes within 0.05 dB of the ceiling is never touched.
//! - **Coming and going.** The low-passed sound is crossfaded in inside the gain's own
//!   look-ahead, whole [`REACH`] samples either side of what is over, and stays for
//!   [`STAY_MS`] after the last one.
//! - **In pieces.** Tonsor's guard goes sample by sample, and here that took the whole unit
//!   1.6 times as long. The filters are symmetric and their input is known a piece ahead,
//!   so each is run over a piece of up to [`PIECE`] samples at once, a tap (and its twin)
//!   at a time. Every sample is still the same sum in the same order, whatever the piece.
//!   The parabolas are drawn only in a piece whose points could reach the ceiling.
//!
//! It allocates nothing after [`Band::new`].

use super::{db, Delay, MICRO, SAFE_RAMP, SAFE_SPREAD, TP_DELAY};
use crate::rest::{all_zero, z};
use crate::tonsor_guard::{
    Filters, EDGE, EDGE_TAPS, FAR, LEVEL_DELAY, LOW_CENTRE, LOW_HALF, NEAR, STAY_MS,
};

/// From how far over the ceiling it speaks: 0.03 dB.
const ACT: f32 = 1.003_459_8;
/// How far under the ceiling it aims, dB.
const MARGIN_DB: f32 = 0.1;
/// The safety stage's delay: a level's own, and the gain's look-ahead.
pub(super) const DELAY: usize = LEVEL_DELAY + SAFE_SPREAD + SAFE_RAMP;
/// How much later than the old detector's a level comes here.
const LATER: usize = LEVEL_DELAY - TP_DELAY;
/// Half the crossfade's mean, and how far either side of an over the filter is whole.
const HALF: usize = 16;
const REACH: usize = SAFE_SPREAD + SAFE_RAMP - 2 * HALF;
const HOLD: usize = 2 * (HALF + REACH) + 1;
const FADE: usize = 2 * HALF + 1;

/// The most samples taken at once.
pub(super) const PIECE: usize = 64;
/// How far back a line is read, and its room: it moves back to the start once in a while.
const BACK: usize = 96;
const ROOM: usize = BACK + 3 * PIECE;
/// The low-passed sound's delay, read off its own line.
const SOFT: usize = DELAY - LOW_HALF;
/// The interval a push completes lies between the low-passed samples this far back and one
/// nearer.
const FROM: usize = NEAR + FAR / 2;

const _: () = assert!(FADE < 64 && LEVEL_DELAY > TP_DELAY && LEVEL_DELAY == LOW_HALF + FROM);
const _: () = assert!(SOFT < BACK && LEVEL_DELAY < BACK && FROM + EDGE < BACK);

type Line = Box<[f32]>;

/// One channel's lines. The newest sample of each stands at `at + n − 1`.
#[derive(Clone, Debug)]
struct Side {
    /// The sound as it came; without the last of the band; what was taken off.
    came: Line,
    soft: Line,
    edge: Line,
    /// Halfway between the low-passed samples [`NEAR`] and `NEAR − 1` back.
    half: Line,
    /// The points of the interval from the low-passed sample [`FROM`] back: its first and
    /// third quarters, for the low-passed sound and for the sound as it came, whose
    /// halfway point is here too.
    soft_q: [Line; 2],
    came_q: [Line; 3],
    /// The peak of the last interval, of each.
    last: [f32; 2],
}

/// The second detector, linked across the channels, and the sound it plays.
#[derive(Clone, Debug)]
pub(super) struct Band {
    filters: Filters,
    side: [Side; 2],
    at: usize,
    /// The levels of the piece, the higher channel's: low-passed, as it came.
    level: [[f32; PIECE]; 2],
    /// The old detector's requirement, waiting for this one's.
    need: Delay<i64>,
    /// Frames the low-passed sound still stays, the hold included.
    left: u32,
    stay: u32,
    /// Whether it was on, a bit a frame, over the crossfade's mean.
    on: u64,
}

/// A frame's answer: the requirement (micro-dB), and the low-passed sound with how much of
/// it to play in the frame [`DELAY`] back.
pub(super) struct Heard {
    pub need: i64,
    pub soft: [f32; 2],
    pub mix: f32,
}

/// `out[i] = Σ taps[k] · (line[left + i − k] + line[right + i + k])`: a symmetric filter
/// with no middle tap, nearest pair first.
#[inline]
fn folded(out: &mut [f32], line: &[f32], left: usize, right: usize, taps: &[f32]) {
    let n = out.len();
    out.fill(0.0);
    for (k, h) in taps.iter().enumerate() {
        let (a, b) = (&line[left - k..][..n], &line[right + k..][..n]);
        for ((o, a), b) in out.iter_mut().zip(a).zip(b) {
            *o += h * (a + b);
        }
    }
}

/// [`crate::terminus::os::vertex`] with no branch, so that a piece of them goes at once.
#[inline]
fn vertex(a: f32, b: f32, c: f32) -> f32 {
    let s = if b < 0.0 { -1.0 } else { 1.0 };
    let (a, b, c) = (a * s, b * s, c * s);
    let den = a - 2.0 * b + c;
    let slope = a - c;
    let top = b - 0.125 * slope * slope / den;
    let top = if top < b * 1.25 { top } else { b * 1.25 };
    // `&`: every part is worked out anyway.
    if (a <= b) & (c <= b) & (den < 0.0) {
        top
    } else {
        b
    }
}

#[inline]
fn larger(a: f32, b: f32) -> f32 {
    if a > b {
        a
    } else {
        b
    }
}

impl Side {
    fn new() -> Side {
        let line = || vec![0f32; ROOM].into_boxed_slice();
        Side {
            came: line(),
            soft: line(),
            edge: line(),
            half: line(),
            soft_q: [line(), line()],
            came_q: [line(), line(), line()],
            last: [0.0; 2],
        }
    }

    fn lines(&mut self) -> impl Iterator<Item = &mut Line> {
        [
            &mut self.came,
            &mut self.soft,
            &mut self.edge,
            &mut self.half,
        ]
        .into_iter()
        .chain(&mut self.soft_q)
        .chain(&mut self.came_q)
    }

    fn is_clear(&self, at: usize) -> bool {
        [&self.came, &self.soft, &self.edge, &self.half]
            .into_iter()
            .chain(&self.soft_q)
            .chain(&self.came_q)
            .all(|l| all_zero(&l[at - BACK..at]))
            && self.last.iter().all(|v| z(*v))
    }

    /// The filters over the piece `y`, which goes in at `at`.
    fn filter(&mut self, y: &[f32], at: usize, f: &Filters) {
        let n = y.len();
        let here = at..at + n;
        self.came[here.clone()].copy_from_slice(y);
        // The low-pass, its middle tap apart: at `i`, of the sound LOW_HALF before.
        let mid = at - LOW_HALF;
        let soft = &mut self.soft[here.clone()];
        let taps: &[f32; LOW_HALF] = f.low[LOW_CENTRE + 1..].try_into().expect("its length");
        folded(soft, &self.came, mid - 1, mid + 1, taps);
        let edge = &mut self.edge[here.clone()];
        let whole = &self.came[mid..][..n];
        for ((o, e), x) in soft.iter_mut().zip(edge).zip(whole) {
            *o += f.low[LOW_CENTRE] * x;
            *e = x - *o;
        }
        // Halfway points, then the quarters between those and the samples.
        let near: &[f32; NEAR] = f.near[NEAR..].try_into().expect("its length");
        let half = &mut self.half[here.clone()];
        folded(half, &self.soft, at - NEAR, at - NEAR + 1, near);
        // The interval from `soft[i − FROM]`, whose halfway point is `half[i − FAR/2]`.
        let mut q = [[0f32; PIECE]; 2];
        let [q1, q3] = &mut q;
        let (q1, q3) = (&mut q1[..n], &mut q3[..n]);
        for k in 0..FAR / 2 {
            let (nearer, further) = (f.far[FAR + 2 * k], f.far[FAR + 2 * k + 1]);
            // The first quarter lies after a sample, the third before one.
            let from = at - FROM;
            let mid = at - FAR / 2;
            let on = [&self.soft[from - k..][..n], &self.soft[from + 1 + k..][..n]];
            let of = [&self.half[mid - k..][..n], &self.half[mid + k..][..n]];
            let past = [
                &self.half[mid - 1 - k..][..n],
                &self.half[mid + 1 + k..][..n],
            ];
            for i in 0..n {
                q1[i] += nearer * (on[0][i] + of[1][i]) + further * (past[0][i] + on[1][i]);
                q3[i] += nearer * (of[0][i] + on[1][i]) + further * (on[0][i] + past[1][i]);
            }
        }
        self.soft_q[0][here.clone()].copy_from_slice(q1);
        self.soft_q[1][here.clone()].copy_from_slice(q3);
        // The same interval of the sound as it came: what was taken off, put back.
        let mut e2 = [0f32; PIECE];
        let e2 = &mut e2[..n];
        folded(e2, &self.edge, at - FROM, at - FROM + 1, &EDGE_TAPS);
        let (e0, e4) = (
            &self.edge[at - FROM..][..n],
            &self.edge[at - FROM + 1..][..n],
        );
        let half = &self.half[at - FAR / 2..][..n];
        let turn = std::f32::consts::FRAC_1_SQRT_2;
        let [c1, c2, c3] = &mut self.came_q;
        let (c1, c2, c3) = (
            &mut c1[here.clone()],
            &mut c2[here.clone()],
            &mut c3[here.clone()],
        );
        for i in 0..n {
            c1[i] = q1[i] + turn * (e0[i] + e2[i]);
            c2[i] = half[i] + e2[i];
            c3[i] = q3[i] + turn * (e2[i] + e4[i]);
        }
    }

    /// The level round each sample of the piece at `at`, as they stand, raised into
    /// `level`: the larger of the two intervals that touch it. Nothing where none could
    /// pass `act`.
    fn levels(&mut self, at: usize, n: usize, act: f32, level: &mut [[f32; PIECE]; 2]) {
        let from = at - FROM;
        let points = [
            [
                &self.soft[from..][..n],
                &self.soft_q[0][at..][..n],
                &self.half[at - FAR / 2..][..n],
                &self.soft_q[1][at..][..n],
                &self.soft[from + 1..][..n],
            ],
            [
                &self.came[at - LEVEL_DELAY..][..n],
                &self.came_q[0][at..][..n],
                &self.came_q[1][at..][..n],
                &self.came_q[2][at..][..n],
                &self.came[at - LEVEL_DELAY + 1..][..n],
            ],
        ];
        let before = [
            &self.soft_q[1][at - 1..][..n],
            &self.came_q[2][at - 1..][..n],
        ];
        for (((p, b), last), level) in points.iter().zip(before).zip(&mut self.last).zip(level) {
            let interval = |i: usize| {
                larger(
                    larger(
                        vertex(b[i], p[0][i], p[1][i]),
                        vertex(p[0][i], p[1][i], p[2][i]),
                    ),
                    larger(
                        vertex(p[1][i], p[2][i], p[3][i]),
                        vertex(p[2][i], p[3][i], p[4][i]),
                    ),
                )
            };
            let mut high = 0f32;
            for q in &p[..4] {
                high = larger(high, largest(q));
            }
            // A parabola goes no higher than 1.25 times its middle point.
            if high * 1.25 <= act && *last <= act {
                *last = interval(n - 1);
                continue;
            }
            let mut v = [0f32; PIECE];
            for (i, v) in v[..n].iter_mut().enumerate() {
                *v = interval(i);
            }
            level[0] = larger(level[0], larger(v[0], *last));
            for i in 1..n {
                level[i] = larger(level[i], larger(v[i], v[i - 1]));
            }
            *last = v[n - 1];
        }
    }
}

/// The largest magnitude, eight at a time.
#[inline]
fn largest(x: &[f32]) -> f32 {
    let mut m = [0f32; 8];
    let (whole, rest) = x.as_chunks::<8>();
    for c in whole {
        for (m, v) in m.iter_mut().zip(c) {
            *m = larger(v.abs(), *m);
        }
    }
    rest.iter().chain(&m).fold(0f32, |a, v| larger(a, v.abs()))
}

impl Band {
    pub fn new(sample_rate: f32) -> Band {
        Band {
            filters: Filters::new(),
            side: [Side::new(), Side::new()],
            at: BACK,
            level: [[0.0; PIECE]; 2],
            need: Delay::new(LATER),
            left: 0,
            stay: (STAY_MS * 0.001 * sample_rate) as u32,
            on: 0,
        }
    }

    pub fn reset(&mut self) {
        for s in &mut self.side {
            s.lines().for_each(|l| l.fill(0.0));
            s.last = [0.0; 2];
        }
        self.at = BACK;
        self.need.clear();
        self.left = 0;
        self.on = 0;
    }

    /// How long the low-passed sound still stays, frames.
    pub fn left(&self) -> u32 {
        self.left
    }

    /// As [`Self::reset`] leaves it (ADR 0031 §5.1).
    pub fn is_clear(&self) -> bool {
        self.left == 0
            && self.on == 0
            && self.need.is_clear()
            && self.side.iter().all(|s| s.is_clear(self.at))
    }

    /// Hear a piece as it comes to the safety stage. `ceiling`: the lowest it has in it.
    /// Then [`Self::frame`] is asked for each of its frames in turn.
    pub fn hear(&mut self, y: [&[f32]; 2], ceiling: f32) {
        let n = y[0].len();
        if self.at + n > ROOM {
            let from = self.at - BACK..self.at;
            for l in self.side.iter_mut().flat_map(Side::lines) {
                l.copy_within(from.clone(), 0);
            }
            self.at = BACK;
        }
        self.level = [[0.0; PIECE]; 2];
        for (s, y) in self.side.iter_mut().zip(y) {
            s.filter(y, self.at, &self.filters);
            s.levels(self.at, n, ceiling * ACT, &mut self.level);
        }
        self.at += n;
    }

    /// Frame `i` of the `n` last heard: the ceiling there, and what the old detector asks.
    #[inline]
    pub fn frame(&mut self, i: usize, n: usize, ceil: (f32, f32), need: i64) -> Heard {
        let (level, came) = (self.level[0][i], self.level[1][i]);
        let act = ceil.0 * ACT;
        let mut need = self.need.push(need, LATER);
        if level > act {
            let over = db(level) - (ceil.1 - MARGIN_DB);
            need = need.max((over as f64 * MICRO).ceil() as i64);
        }
        if level > act || came > act {
            self.left = self.stay + HOLD as u32;
        }
        self.on = ((self.on << 1) | u64::from(self.left > 0)) & ((1 << FADE) - 1);
        self.left = self.left.saturating_sub(1);
        let at = self.at - n + i - SOFT;
        Heard {
            need,
            soft: [self.side[0].soft[at], self.side[1].soft[at]],
            mix: if self.on == 0 {
                0.0
            } else {
                self.on.count_ones() as f32 / FADE as f32
            },
        }
    }
}

#[cfg(test)]
impl Band {
    /// The two levels at frame `i` of the `n` last heard, and each channel's low-passed
    /// sample as it was made, for the test beside Tonsor's reader.
    pub fn heard(&self, i: usize, n: usize) -> ([f32; 2], [f32; 2]) {
        let at = self.at - n + i;
        (
            [self.level[0][i], self.level[1][i]],
            [self.side[0].soft[at], self.side[1].soft[at]],
        )
    }
}
