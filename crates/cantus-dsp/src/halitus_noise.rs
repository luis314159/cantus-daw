//! The player's noises, streamed (plan §2). The reference draws each noise whole: Gaussian
//! white noise through scipy's Butterworth filters (`filtfilt` for the slow wanders, `sosfilt`
//! for the bands), each normalised by its own measured deviation. Here each is generated
//! sample by sample from the voice's seed: the slow ones on the control grid, the filters
//! causal with the same magnitude (a `filtfilt` is |H|², a cascade of the filter with itself),
//! normalised by the filter's computed noise gain. They match the reference in distribution
//! — the spectrum and the level — never in bits.

use crate::math;

/// xorshift64*, seeded from the voice's seed.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Rng(pub u64);

impl Rng {
    pub fn new(seed: u64) -> Rng {
        let mut z = seed.wrapping_add(0x9E37_79B9_7F4A_7C15);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^= z >> 31;
        Rng(z | 1)
    }

    #[inline]
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Uniform in [−1, 1).
    #[inline]
    pub fn bipolar(&mut self) -> f64 {
        (self.next() >> 11) as f64 / (1u64 << 52) as f64 - 1.0
    }

    /// Unit-variance, near-Gaussian: the sum of four uniforms (no transcendental per
    /// sample; every noise here is filtered, which finishes the central limit's work).
    #[inline]
    pub fn gauss(&mut self) -> f64 {
        const K: f64 = 0.866_025_403_784_438_6; // sqrt(3 / 4)
        (self.bipolar() + self.bipolar() + self.bipolar() + self.bipolar()) * K
    }
}

/// A biquad, transposed direct form II, `f64`.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Biquad {
    pub b0: f64,
    pub b1: f64,
    pub b2: f64,
    pub a1: f64,
    pub a2: f64,
    s1: f64,
    s2: f64,
}

impl Biquad {
    /// Butterworth (Q = 1/√2) low-pass or high-pass at `fc` for rate `fs`, by the bilinear
    /// transform prewarped at `fc`: scipy's `butter(2, fc)`.
    pub fn butter(fc: f64, fs: f64, high: bool) -> Biquad {
        let w0 = 2.0 * std::f64::consts::PI * fc / fs;
        let (sn, cs) = math::sin_cos(w0);
        let alpha = sn / (2.0 * std::f64::consts::FRAC_1_SQRT_2);
        let a0 = 1.0 + alpha;
        let (b0, b1, b2) = if high {
            ((1.0 + cs) / 2.0, -(1.0 + cs), (1.0 + cs) / 2.0)
        } else {
            ((1.0 - cs) / 2.0, 1.0 - cs, (1.0 - cs) / 2.0)
        };
        Biquad {
            b0: b0 / a0,
            b1: b1 / a0,
            b2: b2 / a0,
            a1: -2.0 * cs / a0,
            a2: (1.0 - alpha) / a0,
            s1: 0.0,
            s2: 0.0,
        }
    }

    /// Critically damped low-pass (two real poles, each at `fc / √(√2 − 1)`, so −3 dB at `fc`
    /// once, as the Butterworth) by the bilinear transform without prewarping: scipy's
    /// `bilinear([wc²], [1, 2wc, wc²], fs)`, the reference's `law_sos` with `law_crit` (v37).
    /// Its step never overshoots; the Butterworth's does, by 4.3 % (3.2 % run both ways).
    pub fn crit(fc: f64, fs: f64) -> Biquad {
        let wc = 2.0 * std::f64::consts::PI * fc / (std::f64::consts::SQRT_2 - 1.0).sqrt();
        let k = 2.0 * fs;
        let a0 = k * k + 2.0 * wc * k + wc * wc;
        let g = wc * wc / a0;
        Biquad {
            b0: g,
            b1: 2.0 * g,
            b2: g,
            a1: (2.0 * wc * wc - 2.0 * k * k) / a0,
            a2: (k * k - 2.0 * wc * k + wc * wc) / a0,
            s1: 0.0,
            s2: 0.0,
        }
    }

    /// The colour law's smoothing at `fc` (v7's Butterworth, v37's critically damped).
    pub fn law(fc: f64, fs: f64) -> Biquad {
        if super::data::LAW_CRIT {
            Biquad::crit(fc, fs)
        } else {
            Biquad::butter(fc, fs, false)
        }
    }

    #[inline]
    pub fn run(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.s1;
        self.s1 = self.b1 * x - self.a1 * y + self.s2;
        self.s2 = self.b2 * x - self.a2 * y;
        y
    }

    pub fn clear(&mut self) {
        self.s1 = 0.0;
        self.s2 = 0.0;
    }

    /// Set the state that a constant input `x` would have settled to (the output equal to x
    /// times the filter's DC gain).
    pub fn settle(&mut self, x: f64) {
        let g = (self.b0 + self.b1 + self.b2) / (1.0 + self.a1 + self.a2);
        let y = g * x;
        self.s2 = self.b2 * x - self.a2 * y;
        self.s1 = self.b1 * x - self.a1 * y + self.s2;
    }
}

/// A cascade of up to four biquads with its noise gain: white noise of unit variance in, a
/// unit-variance band out.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Band {
    q: [Biquad; 4],
    n: usize,
    norm: f64,
}

impl Band {
    /// `filtfilt(butter(2, fc))`'s magnitude: the low-pass twice.
    pub fn slow(fc: f64, fs: f64) -> Band {
        let lp = Biquad::butter(fc, fs, false);
        Band::of(&[lp, lp], fs)
    }

    /// `sosfilt(butter(2, [lo, hi], 'bandpass'))`'s band: a high-pass at `lo` into a
    /// low-pass at `hi` (Butterworth, second order each).
    pub fn pass(lo: f64, hi: f64, fs: f64) -> Band {
        Band::of(
            &[Biquad::butter(lo, fs, true), Biquad::butter(hi, fs, false)],
            fs,
        )
    }

    fn of(qs: &[Biquad], fs: f64) -> Band {
        let mut b = Band {
            n: qs.len(),
            norm: 1.0,
            ..Band::default()
        };
        b.q[..qs.len()].copy_from_slice(qs);
        // the noise gain: the impulse response's energy, run until it has died
        let mut probe = b;
        let mut e = 0.0;
        let len = (fs * 4.0) as usize + 1024;
        for i in 0..len {
            let y = probe.raw(if i == 0 { 1.0 } else { 0.0 });
            e += y * y;
        }
        b.norm = 1.0 / e.max(1e-300).sqrt();
        b
    }

    #[inline]
    fn raw(&mut self, x: f64) -> f64 {
        let mut y = x;
        for q in &mut self.q[..self.n] {
            y = q.run(y);
        }
        y
    }

    /// The next sample of the band for white input `x`, normalised to unit variance.
    #[inline]
    pub fn run(&mut self, x: f64) -> f64 {
        self.raw(x) * self.norm
    }

    pub fn clear(&mut self) {
        for q in &mut self.q {
            q.clear();
        }
    }
}

/// The reference's `pink`: four low-passed noises an octave apart (hi/8 … hi), each of unit
/// deviation, summed with weights 1, 0.71, 0.5, 0.35 and the sum brought to unit deviation.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Pink {
    parts: [Band; 4],
    rng: Rng0,
}

/// An `Rng` with a default, for `Default` derivations.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct Rng0(Rng);

impl Default for Rng0 {
    fn default() -> Self {
        Rng0(Rng(1))
    }
}

const PINK_W: [f64; 4] = [
    1.0,
    std::f64::consts::FRAC_1_SQRT_2,
    0.5,
    0.353_553_390_593_273_8,
];

impl Pink {
    pub fn new(hi: f64, fs: f64) -> Pink {
        let mut parts = [Band::default(); 4];
        for (j, p) in parts.iter_mut().enumerate() {
            *p = Band::slow(hi / (8 >> j) as f64, fs);
        }
        Pink {
            parts,
            rng: Rng0::default(),
        }
    }

    /// Restart from a seed, the filters settled on their input's mean (zero).
    pub fn seed(&mut self, seed: u64) {
        self.rng = Rng0(Rng::new(seed));
        for p in &mut self.parts {
            p.clear();
        }
    }

    #[inline]
    pub fn next(&mut self) -> f64 {
        // 1 + 1/2 + 1/4 + 1/8
        const NORM: f64 = 0.730_296_743_340_221_5; // 1 / sqrt(1.875)
        let mut s = 0.0;
        for (p, w) in self.parts.iter_mut().zip(PINK_W) {
            let x = self.rng.0.gauss();
            s += p.run(x) * w;
        }
        s * NORM
    }

    /// Run `n` samples to let the slowest filter forget its start (the reference draws a
    /// second of lead-in and keeps its middle).
    pub fn warm(&mut self, n: usize) {
        for _ in 0..n {
            self.next();
        }
    }
}

/// A band noise (`band_noise`) from its own seed.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct BandNoise {
    band: Band,
    rng: Rng0,
}

impl BandNoise {
    pub fn new(lo: f64, hi: f64, fs: f64) -> BandNoise {
        BandNoise {
            band: Band::pass(lo, hi.min(0.45 * fs), fs),
            rng: Rng0::default(),
        }
    }

    /// A slow noise from its own seed: `filtfilt(butter(2, fc))`'s magnitude on white noise,
    /// normalised to unit deviation (v20's drift, which the reference draws at 100 Hz).
    pub fn slow(fc: f64, fs: f64) -> BandNoise {
        BandNoise {
            band: Band::slow(fc, fs),
            rng: Rng0::default(),
        }
    }

    pub fn seed(&mut self, seed: u64) {
        self.rng = Rng0(Rng::new(seed));
        self.band.clear();
    }

    #[inline]
    pub fn next(&mut self) -> f64 {
        let x = self.rng.0.gauss();
        self.band.run(x)
    }
}
