//! The voice's 48 kHz to the session's rate, when they differ: Exemplar's windowed-sinc
//! kernel (32 taps, Kaiser β 8.6) read at the output's position in the input. The input is
//! made on demand in fixed chunks counted from the stream's start, so the result does not
//! depend on how the host cuts its blocks.

use crate::exemplar::resample::{Kernel, MAX_TAPS};

pub const TAPS: usize = 32;
const RING: usize = 256;

#[derive(Clone, Debug)]
pub struct Resampler {
    kernel: Kernel,
    /// Input samples per output sample (48 000 / the session's rate).
    ratio: f64,
    ring: [f32; RING],
    /// Input samples written since the start.
    written: u64,
    /// Output samples made since the start.
    made: u64,
}

impl Resampler {
    pub fn new(rate: f64) -> Resampler {
        Resampler {
            kernel: Kernel::new(TAPS, 8.6),
            ratio: super::SR / rate,
            ring: [0.0; RING],
            written: 0,
            made: 0,
        }
    }

    /// The input samples the next output sample needs written first (its position's frame
    /// plus the kernel's right half).
    pub fn need(&self) -> u64 {
        let pos = self.made as f64 * self.ratio;
        pos.floor() as u64 + (TAPS / 2) as u64 + 1
    }

    pub fn written(&self) -> u64 {
        self.written
    }

    /// Append input.
    pub fn push(&mut self, x: &[f32]) {
        for &v in x {
            self.ring[(self.written as usize) % RING] = v;
            self.written += 1;
        }
    }

    /// The next output sample (`need()` input samples must have been pushed).
    pub fn pull(&mut self) -> f32 {
        let pos = self.made as f64 * self.ratio;
        let base = pos.floor();
        let frac = pos - base;
        let mut c = [0.0f32; MAX_TAPS];
        self.kernel.coefs(frac, &mut c);
        let first = base as i64 - (TAPS / 2 - 1) as i64;
        let mut s = 0.0f32;
        for (j, cj) in c[..TAPS].iter().enumerate() {
            let i = first + j as i64;
            if i >= 0 {
                s += cj * self.ring[(i as usize) % RING];
            }
        }
        self.made += 1;
        s
    }

    pub fn reset(&mut self) {
        self.ring = [0.0; RING];
        self.written = 0;
        self.made = 0;
    }
}
