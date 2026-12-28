//! The true peak of a whole recording, exactly: how high the waveform between the samples
//! goes, for what is read off line — an export's file, the mastering assistant's trials
//! (round 51, `docs/round51/terminus-ceiling.md`).
//!
//! A live meter reads through a short filter (BS.1770-4 annex 2 asks for no more), and a
//! short filter hears little just under half the sample rate: on bright music it reads up
//! to 0.2 dB low. With the whole recording at hand nothing need be missed. It is taken in
//! blocks, each faded where its neighbours begin and rebuilt from its own Fourier
//! transform at eight points a sample — every frequency up to half the rate, none favoured
//! — with a parabola through the highest. Against the same done on a whole song at once it
//! differs by 0.001 dB, and by 0.002 where there is noise up to half the rate: up there a
//! wave is made of samples from very far away, and a block ends.
//!
//! Not for the audio thread: it allocates when made and works in blocks of 32 768.

use crate::math;

/// A block, the part of it at each end that fades, and what is read of it.
const N: usize = 32_768;
const EDGE: usize = 2_048;
const STEP: usize = N - 4 * EDGE;
/// Points a sample.
const OVER: usize = 8;
const HALF: usize = N / 2;
const BITS: u32 = N.trailing_zeros();

/// Half a turn less than this between neighbouring points of a wave under half the rate:
/// how much higher than the highest of them it can go, at 2 and at 4 points a sample, and
/// at 8 (1/cos of π/4, π/8 and π/16), rounded up.
const UP_2: f32 = 1.4143;
const UP_4: f32 = 1.0824;
const UP_8: f32 = 1.0197;

/// The reader: its tables and its room.
#[derive(Clone, Debug)]
pub struct ExactPeak {
    /// `e^(−2πi j/2h)` for every stage's half `h`, one after another from `h − 1`.
    cos: Vec<f32>,
    sin: Vec<f32>,
    /// A turn of 1/8, 2/8 and 4/8 of a sample for each bin, in the transform's own order.
    turn: [[Vec<f32>; 2]; 3],
    fade: Vec<f32>,
    spec: [Vec<f32>; 2],
    points: [[Vec<f32>; 2]; OVER],
}

impl Default for ExactPeak {
    fn default() -> Self {
        Self::new()
    }
}

impl ExactPeak {
    pub fn new() -> Self {
        let tau = std::f64::consts::TAU;
        let (mut cos, mut sin) = (vec![0f32; N], vec![0f32; N]);
        for s in 0..BITS {
            let h = 1usize << s;
            for j in 0..h {
                let a = -tau * j as f64 / (2 * h) as f64;
                cos[h - 1 + j] = math::cos(a) as f32;
                sin[h - 1 + j] = math::sin(a) as f32;
            }
        }
        let turn = std::array::from_fn(|t| {
            let part = (1 << t) as f64 / OVER as f64;
            let angle = |i: usize| {
                let k = i.reverse_bits() >> (usize::BITS - BITS);
                let k = if k > HALF {
                    k as f64 - N as f64
                } else {
                    k as f64
                };
                tau * k * part / N as f64
            };
            [
                (0..N).map(|i| math::cos(angle(i)) as f32).collect(),
                (0..N).map(|i| math::sin(angle(i)) as f32).collect(),
            ]
        });
        let fade = (0..EDGE)
            .map(|i| {
                let a = std::f64::consts::PI * (i as f64 + 0.5) / EDGE as f64;
                (0.5 - 0.5 * math::cos(a)) as f32
            })
            .collect();
        let two = || [vec![0f32; N], vec![0f32; N]];
        ExactPeak {
            cos,
            sin,
            turn,
            fade,
            spec: two(),
            points: std::array::from_fn(|_| two()),
        }
    }

    /// The highest true peak of any channel of `x` (interleaved, `channels` of them),
    /// linear. `go` is asked before every block; `None` once it says no.
    pub fn read(
        &mut self,
        x: &[f32],
        channels: usize,
        go: &mut dyn FnMut() -> bool,
    ) -> Option<f32> {
        let ch = channels.max(1);
        let frames = x.len() / ch;
        let mut top = 0f32;
        if x.iter().all(|v| *v == 0.0) {
            return Some(top);
        }
        // The first block's read part starts at the first sample.
        for block in 0..frames.div_ceil(STEP) {
            for pair in (0..ch).step_by(2) {
                if !go() {
                    return None;
                }
                let first = (block * STEP) as isize - 2 * EDGE as isize;
                let second = (pair + 1 < ch).then_some(pair + 1);
                for (c, room) in [Some(pair), second].into_iter().zip(&mut self.spec) {
                    for (i, v) in room.iter_mut().enumerate() {
                        let f = first + i as isize;
                        *v = match c {
                            Some(c) if f >= 0 && (f as usize) < frames => x[f as usize * ch + c],
                            _ => 0.0,
                        };
                    }
                    for (i, w) in self.fade.iter().enumerate() {
                        room[i] *= w;
                        room[N - 1 - i] *= w;
                    }
                }
                top = self.block(top, second.is_some());
            }
        }
        Some(top)
    }

    /// The highest of `top` and what the block in `spec` reaches where it is read.
    fn block(&mut self, top: f32, both: bool) -> f32 {
        self.forward();
        // Two points a sample, then four, then eight; no more once the block cannot reach.
        let mut high = 0f32;
        for (phases, up) in [
            (&[0usize, 4][..], UP_2),
            (&[2, 6][..], UP_4),
            (&[1, 3, 5, 7][..], 1.0),
        ] {
            for &k in phases {
                self.phase(k);
                for side in &self.points[k][..1 + usize::from(both)] {
                    high = high.max(largest(side));
                }
            }
            if high * up < top {
                return top;
            }
        }
        if high * UP_8 < top {
            return top;
        }
        (0..1 + usize::from(both)).fold(top, |t, side| self.vertices(t, side))
    }

    /// The parabolas through the highest points of one channel.
    fn vertices(&self, top: f32, side: usize) -> f32 {
        let p = |k: usize, i: usize| self.points[k][side][i];
        let (from, to) = (2 * EDGE - 1, N - 2 * EDGE + 1);
        let high = (0..OVER).fold(top, |m, k| m.max(largest(&self.points[k][side][from..to])));
        let worth = high / UP_8;
        let mut top = high;
        for k in 0..OVER {
            for i in from..to {
                let b = p(k, i);
                if b.abs() < worth {
                    continue;
                }
                let a = if k == 0 {
                    p(OVER - 1, i - 1)
                } else {
                    p(k - 1, i)
                };
                let c = if k == OVER - 1 {
                    p(0, i + 1)
                } else {
                    p(k + 1, i)
                };
                let (a, b, c) = if b < 0.0 { (-a, -b, -c) } else { (a, b, c) };
                let den = a - 2.0 * b + c;
                if b >= a && b >= c && den < 0.0 {
                    top = top.max(b - 0.125 * (a - c) * (a - c) / den);
                }
            }
        }
        top
    }

    /// `points[k]`: the block `k` eighths of a sample on.
    fn phase(&mut self, k: usize) {
        let [re, im] = &mut self.points[k];
        re.copy_from_slice(&self.spec[0]);
        im.copy_from_slice(&self.spec[1]);
        for (t, [c, s]) in self.turn.iter().enumerate() {
            if k & (1 << t) != 0 {
                for (((a, b), c), s) in re.iter_mut().zip(im.iter_mut()).zip(c).zip(s) {
                    (*a, *b) = (*a * c - *b * s, *a * s + *b * c);
                }
            }
        }
        // Half the rate is half this way and half that: what is left of it is its cosine.
        // It stands second in the transform's order.
        let c = math::cos(std::f64::consts::PI * k as f64 / OVER as f64) as f32;
        (re[1], im[1]) = (self.spec[0][1] * c, self.spec[1][1] * c);
        for s in 0..BITS {
            let h = 1usize << s;
            let (wr, wi) = (&self.cos[h - 1..2 * h - 1], &self.sin[h - 1..2 * h - 1]);
            for (re, im) in re.chunks_exact_mut(2 * h).zip(im.chunks_exact_mut(2 * h)) {
                let ((ar, br), (ai, bi)) = (re.split_at_mut(h), im.split_at_mut(h));
                for j in 0..h {
                    // The inverse: the twiddles' conjugates.
                    let tr = br[j] * wr[j] + bi[j] * wi[j];
                    let ti = bi[j] * wr[j] - br[j] * wi[j];
                    (br[j], bi[j]) = (ar[j] - tr, ai[j] - ti);
                    ar[j] += tr;
                    ai[j] += ti;
                }
            }
        }
    }

    /// `spec` transformed in place, its bins in bit-reversed order, scaled by 1/N.
    fn forward(&mut self) {
        let [re, im] = &mut self.spec;
        for s in (0..BITS).rev() {
            let h = 1usize << s;
            let (wr, wi) = (&self.cos[h - 1..2 * h - 1], &self.sin[h - 1..2 * h - 1]);
            for (re, im) in re.chunks_exact_mut(2 * h).zip(im.chunks_exact_mut(2 * h)) {
                let ((ar, br), (ai, bi)) = (re.split_at_mut(h), im.split_at_mut(h));
                for j in 0..h {
                    let (dr, di) = (ar[j] - br[j], ai[j] - bi[j]);
                    ar[j] += br[j];
                    ai[j] += bi[j];
                    br[j] = dr * wr[j] - di * wi[j];
                    bi[j] = dr * wi[j] + di * wr[j];
                }
            }
        }
        for v in re.iter_mut().chain(im) {
            *v *= 1.0 / N as f32;
        }
    }
}

/// The largest magnitude, eight at a time.
fn largest(x: &[f32]) -> f32 {
    let mut m = [0f32; 8];
    let (whole, rest) = x.as_chunks::<8>();
    for c in whole {
        for (m, v) in m.iter_mut().zip(c) {
            let v = v.abs();
            *m = if v > *m { v } else { *m };
        }
    }
    rest.iter().chain(&m).fold(0f32, |a, v| a.max(v.abs()))
}

#[cfg(test)]
#[path = "true_peak_exact_tests.rs"]
mod tests;
