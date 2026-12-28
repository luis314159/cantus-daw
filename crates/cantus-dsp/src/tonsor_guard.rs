//! Tonsor's true-peak guard (ADR 0056, amended in round 51; `docs/round51/tonsor-guard.md`).
//!
//! **What it is for.** The waveform between the samples passes a ceiling its samples keep.
//! The guard reads how high it goes round every sample, and where that is over the ceiling
//! a gain under 1 is held over the samples around it and smoothed by a moving mean, so the
//! gain at a sample is no more than its neighbours need and never steps.
//!
//! **Why it takes off the last of the band.** A clip at the base rate, and the edge of an
//! oversampled one, leave sound a hair under half the sample rate, and there no reader of a
//! sane length sees the wave: the first guard read it 16 samples a side and let true peaks
//! through by up to 1.4 dB on real pieces, 3 dB on noise. So where the guard acts it plays
//! the sound without that last of the band ([`LOW_CUTOFF`]), which it can read, and makes
//! the gain from that. Under the ceiling it does nothing: the input delayed, to the bit.
//!
//! - **The reader** ([`Reader`]) goes in two steps: the points halfway between the samples
//!   by [`NEAR`] samples a side, then the quarters between those by [`FAR`] points a side,
//!   where at twice the rate the wave is far from the edge and a short filter is enough.
//!   Parabolas refine the four points, as the meters do.
//! - **When to act** is asked of the sound as it came: the low-passed one's points and those
//!   of what was taken off. That is a narrow band, so a filter made for it alone
//!   ([`EDGE_TAPS`]) reads its halfway points much nearer the edge than one that reads
//!   everything, and its quarters follow from the turn it makes from a sample to the next
//!   (half a turn). It need not be exact: it only has to notice.
//! - **Coming and going.** The low-passed sound is crossfaded in over the same window as
//!   the gain, whenever its level or the sound's own passes the aim, and stays for
//!   [`STAY_MS`] after the last one: a passage that keeps touching the ceiling keeps one
//!   sound.
//!
//! Every line has a fixed size: nothing here allocates after [`Filters::new`].

use crate::dynfx_os::{dot, kaiser};
use crate::math;
use crate::terminus::os::vertex;

/// Half the smoothing window (samples).
pub const GUARD_HALF: usize = 16;
/// How much wider the hold is than the smoothing, each side: the gain at a sample is then
/// no more than what every sample this close needs — the waveform between samples is made
/// mostly of the nearest few.
pub const GUARD_REACH: usize = 4;
/// Where the guard aims, under the ceiling: −0.1 dB.
pub const GUARD_AIM: f32 = 0.988_553_1;
/// The low-pass: half its length, its cut-off (a fraction of the sample rate) and Kaiser β.
pub const LOW_HALF: usize = 31;
pub const LOW_CUTOFF: f64 = 0.465;
const LOW_BETA: f64 = 4.0;
/// The reader: samples a side for the halfway points, points a side for the quarters.
pub const NEAR: usize = 24;
const NEAR_BETA: f64 = 5.5;
pub const FAR: usize = 4;
const FAR_BETA: f64 = 6.0;
/// What the low-pass takes off: samples a side for its halfway points, and one side of
/// their filter, nearest first (`tools/dynfx/tonsor_guards.py`, `edge_taps`: least squares
/// over 0.43 … 0.497 of the rate, where that sound lives).
pub(crate) const EDGE: usize = 24;
#[rustfmt::skip]
pub(crate) const EDGE_TAPS: [f32; EDGE] = [
    0.028_967_835, -0.080_875_59, 0.122_498_23, -0.144_520_85, 0.147_751_05, -0.129_474_61,
    0.097_569_03, -0.055_648_994, 0.015_996_983, 0.016_253_734, -0.030_739_283, 0.027_660_785,
    -0.004_715_386, -0.028_463_675, 0.065_278_21, -0.089_930_71, 0.094_556_02, -0.068_690_1,
    0.017_234_754, 0.050_447_743, -0.104_336_59, 0.107_788_436, -0.005_558_196, -0.257_373_57,
];
/// How long the low-passed sound stays after the last over (ms).
pub const STAY_MS: f32 = 250.0;

/// The windows: the hold, the smoothing.
const HOLD_W: usize = 2 * (GUARD_HALF + GUARD_REACH) + 1;
const GUARD_W: usize = 2 * GUARD_HALF + 1;
/// The reader's delay: the level that comes out belongs to the sample this far back.
const READ_DELAY: usize = NEAR + FAR / 2;
/// How far back a level's own input sample is.
pub(crate) const LEVEL_DELAY: usize = LOW_HALF + READ_DELAY;
/// The guard's look-ahead: the low-pass, the reader and the two half-windows.
pub const GUARD_LATENCY: usize = LEVEL_DELAY + 2 * GUARD_HALF + GUARD_REACH;
/// The low-passed sound's line: what is left of the look-ahead after the low-pass.
const SOFT: usize = GUARD_LATENCY - LOW_HALF;
/// Taps, padded to what [`dot`] adds at a time.
const LOW_TAPS: usize = (2 * LOW_HALF + 1).div_ceil(8) * 8;
/// The low-pass's middle tap, after its padding.
pub(crate) const LOW_CENTRE: usize = LOW_TAPS - 1 - LOW_HALF;
const NEAR_TAPS: usize = 2 * NEAR;
const FAR_TAPS: usize = 2 * FAR;
/// What was taken off, from the oldest sample its filter reads to the newest there is.
const TAKEN: usize = READ_DELAY + EDGE;

const _: () = assert!((NEAR_TAPS | FAR_TAPS | EDGE).is_multiple_of(8));
const _: () = assert!(LEVEL_DELAY < LOW_TAPS && EDGE < READ_DELAY && GUARD_W < 64);

/// The guard's three filters, made once (off the audio thread).
#[derive(Clone, Debug)]
pub struct Filters {
    /// The low-pass, unity at DC; its padding falls on the oldest samples.
    pub(crate) low: [f32; LOW_TAPS],
    /// The point halfway between the two middle ones of a window.
    pub(crate) near: [f32; NEAR_TAPS],
    pub(crate) far: [f32; FAR_TAPS],
}

impl Default for Filters {
    fn default() -> Self {
        Self::new()
    }
}

fn sinc(x: f64) -> f64 {
    if x == 0.0 {
        1.0
    } else {
        math::sin(std::f64::consts::PI * x) / (std::f64::consts::PI * x)
    }
}

/// The interpolator of the point in the middle of `N` equally spaced ones.
fn halfway<const N: usize>(beta: f64) -> [f32; N] {
    std::array::from_fn(|i| {
        let d = i as f64 - N as f64 / 2.0 + 0.5;
        (sinc(d) * kaiser(d / (N as f64 / 2.0), beta)) as f32
    })
}

impl Filters {
    pub fn new() -> Filters {
        let mut taps = [0f64; LOW_TAPS];
        let mut sum = 0.0;
        for (back, t) in taps.iter_mut().rev().enumerate().take(2 * LOW_HALF + 1) {
            let m = back as f64 - LOW_HALF as f64;
            *t = sinc(2.0 * LOW_CUTOFF * m) * kaiser(m / LOW_HALF as f64, LOW_BETA);
            sum += *t;
        }
        Filters {
            low: taps.map(|t| (t / sum) as f32),
            near: halfway(NEAR_BETA),
            far: halfway(FAR_BETA),
        }
    }
}

/// The last `R / 2` values pushed, always in one piece, oldest first.
#[derive(Clone, Debug)]
struct Window<const R: usize> {
    ring: [f32; R],
    pos: usize,
}

impl<const R: usize> Window<R> {
    const LEN: usize = R / 2;

    fn new() -> Self {
        Window {
            ring: [0.0; R],
            pos: 0,
        }
    }

    #[inline]
    fn push(&mut self, x: f32) -> &[f32] {
        self.ring[self.pos] = x;
        self.ring[self.pos + Self::LEN] = x;
        self.pos = if self.pos + 1 == Self::LEN {
            0
        } else {
            self.pos + 1
        };
        &self.ring[self.pos..self.pos + Self::LEN]
    }
}

/// The peak of a wave between its samples, from its points a quarter of a sample apart.
#[derive(Clone, Debug, Default)]
struct Peak {
    before: f32,
    last: f32,
}

impl Peak {
    /// `p`: an interval's first sample, its three quarters and its last sample. The larger of
    /// this interval and the one before it: the level of the sample between them.
    #[inline]
    fn push(&mut self, p: [f32; 5]) -> f32 {
        let interval = vertex(self.before, p[0], p[1])
            .max(vertex(p[0], p[1], p[2]))
            .max(vertex(p[1], p[2], p[3]))
            .max(vertex(p[2], p[3], p[4]));
        self.before = p[3];
        let level = interval.max(self.last);
        self.last = interval;
        level
    }
}

/// One channel: the low-pass and how high both sounds go round each sample.
#[derive(Clone, Debug)]
pub(crate) struct Reader {
    sound: Window<{ 2 * LOW_TAPS }>,
    /// What the low-pass took off.
    taken: Window<{ 2 * TAKEN }>,
    near: Window<{ 2 * NEAR_TAPS }>,
    /// The low-passed wave at twice the rate: samples and halfway points in turn.
    twice: Window<{ 2 * (FAR_TAPS + 1) }>,
    /// The first quarter of the next interval.
    after: f32,
    soft: Peak,
    came: Peak,
}

impl Reader {
    pub(crate) fn new() -> Reader {
        Reader {
            sound: Window::new(),
            taken: Window::new(),
            near: Window::new(),
            twice: Window::new(),
            after: 0.0,
            soft: Peak::default(),
            came: Peak::default(),
        }
    }

    /// Push `x[n]`: the low-passed sound at `n − LOW_HALF`, and at `n − LEVEL_DELAY` its
    /// level and the level of the sound as it came.
    #[inline]
    pub(crate) fn push(&mut self, x: f32, f: &Filters) -> [f32; 3] {
        let y = self.sound.push(x);
        let soft = dot(&f.low, y);
        let e = self.taken.push(y[LOW_TAPS - 1 - LOW_HALF] - soft);
        let w = self.near.push(soft);
        let (half, on) = (dot(&f.near, w), w[NEAR]);
        self.twice.push(half);
        let t = self.twice.push(on);
        // The interval between the samples t[FAR − 2] and t[FAR], its halfway point between
        // them, its first quarter read a push ago.
        let q3 = dot(&f.far, &t[..FAR_TAPS]);
        let p = [t[FAR - 2], self.after, t[FAR - 1], q3, t[FAR]];
        self.after = dot(&f.far, &t[1..]);
        // The same interval of the sound as it came: what was taken off, put back.
        let pairs: [f32; EDGE] = std::array::from_fn(|k| e[EDGE - 1 - k] + e[EDGE + k]);
        let (e0, e2, e4) = (e[EDGE - 1], dot(&EDGE_TAPS, &pairs), e[EDGE]);
        let turn = std::f32::consts::FRAC_1_SQRT_2;
        let q = [
            y[LOW_TAPS - 1 - LEVEL_DELAY],
            p[1] + turn * (e0 + e2),
            p[2] + e2,
            p[3] + turn * (e2 + e4),
            y[LOW_TAPS - LEVEL_DELAY],
        ];
        [soft, self.soft.push(p), self.came.push(q)]
    }
}

/// The guard, linked across the channels.
#[derive(Clone, Debug)]
pub struct Guard {
    read: [Reader; 2],
    need: [f32; HOLD_W],
    npos: usize,
    need_low: usize,
    held: [f32; GUARD_W],
    held_low: usize,
    pos: usize,
    /// The sound as it came, and without the last of the band.
    audio: [[f32; GUARD_LATENCY]; 2],
    apos: usize,
    soft: [[f32; SOFT]; 2],
    spos: usize,
    /// Frames the low-passed sound still stays, the hold's window included.
    left: u32,
    stay: u32,
    /// Whether it was on, a bit a frame, over the smoothing window.
    on: u64,
    /// r51 (ADR 0195): the dry carried as long as the audio, for Δ.
    dry: [[f32; GUARD_LATENCY]; 2],
    dpos: usize,
}

impl Guard {
    pub fn new(sample_rate: f32) -> Guard {
        Self::staying((STAY_MS * 0.001 * sample_rate) as u32)
    }

    fn staying(stay: u32) -> Guard {
        Guard {
            read: [Reader::new(), Reader::new()],
            need: [1.0; HOLD_W],
            npos: 0,
            need_low: 0,
            held: [1.0; GUARD_W],
            held_low: 0,
            pos: 0,
            audio: [[0.0; GUARD_LATENCY]; 2],
            apos: 0,
            soft: [[0.0; SOFT]; 2],
            spos: 0,
            left: 0,
            stay,
            on: 0,
            dry: [[0.0; GUARD_LATENCY]; 2],
            dpos: 0,
        }
    }

    /// Empty again, in place.
    pub fn clear(&mut self) {
        *self = Self::staying(self.stay);
    }

    /// Nothing held: it is only a delay now.
    pub fn is_idle(&self) -> bool {
        self.left == 0 && self.on == 0
    }

    /// The dry frame `GUARD_LATENCY` back: what the guard's output lines up with (Δ).
    #[inline]
    pub fn carry(&mut self, l: f32, r: f32) -> [f32; 2] {
        let out = [self.dry[0][self.dpos], self.dry[1][self.dpos]];
        self.dry[0][self.dpos] = l;
        self.dry[1][self.dpos] = r;
        self.dpos = if self.dpos + 1 == GUARD_LATENCY {
            0
        } else {
            self.dpos + 1
        };
        out
    }

    /// One frame in; the frame `GUARD_LATENCY` back out, under the ceiling `c`. Returns
    /// the gain applied too.
    #[inline]
    pub fn run(&mut self, l: f32, r: f32, c: f32, f: &Filters) -> (f32, f32, f32) {
        let (a, b) = (self.read[0].push(l, f), self.read[1].push(r, f));
        let (lvl, came) = (a[1].max(b[1]), a[2].max(b[2]));
        // Aimed a hair under the ceiling: what the reader and the gain's shape still miss.
        let aim = c * GUARD_AIM;
        // The low-passed sound: on wherever the hold's window or the stay reaches.
        if lvl > aim || came > aim {
            self.left = self.stay + HOLD_W as u32;
        }
        self.on = ((self.on << 1) | u64::from(self.left > 0)) & ((1 << GUARD_W) - 1);
        self.left = self.left.saturating_sub(1);
        // The hold: the least need over the window.
        let need = if lvl > aim { aim / lvl } else { 1.0 };
        let old = self.need[self.npos];
        self.need_low = self.need_low + usize::from(need < 1.0) - usize::from(old < 1.0);
        self.need[self.npos] = need;
        self.npos = if self.npos + 1 == HOLD_W {
            0
        } else {
            self.npos + 1
        };
        let h = if self.need_low == 0 {
            1.0
        } else {
            self.need.iter().fold(1.0f32, |m, v| m.min(*v))
        };
        let old = self.held[self.pos];
        self.held_low = self.held_low + usize::from(h < 1.0) - usize::from(old < 1.0);
        self.held[self.pos] = h;
        self.pos = if self.pos + 1 == GUARD_W {
            0
        } else {
            self.pos + 1
        };
        // The mean over the window, oldest first (so the sum's order is the stream's).
        let g = if self.held_low == 0 {
            1.0
        } else {
            let mut s = 0f32;
            for k in 0..GUARD_W {
                s += self.held[(self.pos + k) % GUARD_W];
            }
            s / GUARD_W as f32
        };
        let (dl, dr) = (self.audio[0][self.apos], self.audio[1][self.apos]);
        self.audio[0][self.apos] = l;
        self.audio[1][self.apos] = r;
        self.apos = if self.apos + 1 == GUARD_LATENCY {
            0
        } else {
            self.apos + 1
        };
        let (sl, sr) = (self.soft[0][self.spos], self.soft[1][self.spos]);
        self.soft[0][self.spos] = a[0];
        self.soft[1][self.spos] = b[0];
        self.spos = if self.spos + 1 == SOFT {
            0
        } else {
            self.spos + 1
        };
        // The gain is under 1 only inside the crossfade: its window is the same.
        if self.on == 0 {
            return (dl, dr, 1.0);
        }
        let m = self.on.count_ones() as f32 / GUARD_W as f32;
        ((dl + m * (sl - dl)) * g, (dr + m * (sr - dr)) * g, g)
    }
}

#[cfg(test)]
#[path = "tonsor_guard_tests.rs"]
mod tests;
