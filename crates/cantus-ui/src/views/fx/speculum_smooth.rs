//! The meter bridge's spectrum smoothed by fractions of an octave, as analysers of its class
//! draw it (FabFilter Pro-Q, Voxengo SPAN): each column reads the mean power of the FFT bins
//! in a window of a fixed fraction of an octave round its frequency — the average over
//! 1/6 octave, the held peaks over 1/12 — then the slope is applied. Power-averaged (equal
//! power: a flat spectrum reads its own level; a tone's power spreads over the windows that
//! hold it), worked out only when a new analysis arrives, into fixed buffers: nothing is
//! allocated per frame and nothing is done at rest. The audio path is untouched; Classic
//! keeps its own column reading.

use super::View;
use cantus_dsp::math;
use cantus_dsp::speculum::{SpeculumSettings, HI_HZ, LO_HZ};

/// Columns the face draws, 20 Hz to 20 kHz on a log axis.
pub const COLS: usize = 304;
/// The average's window, octaves.
pub const AVG_OCT: f64 = 1.0 / 6.0;
/// The held peaks' window, octaves.
pub const HELD_OCT: f64 = 1.0 / 12.0;

/// Column `j`'s frequency, Hz.
pub fn col_hz(j: usize) -> f32 {
    let t = j as f32 / (COLS - 1) as f32;
    LO_HZ * math::powf(HI_HZ / LO_HZ, t)
}

/// `pre` made the running sums of `bins` (`pre[i]` = the sum of `bins[..i]`), reusing its
/// memory.
pub fn prefix(bins: &[f32], pre: &mut Vec<f64>) {
    pre.clear();
    pre.push(0.0);
    let mut s = 0.0f64;
    for p in bins {
        s += f64::from(*p);
        pre.push(s);
    }
}

/// The bins' power integrated from the bottom of bin 0 to `x` (in bins; bin `k` spans
/// `k − ½ … k + ½`, its power spread evenly across it).
fn integral(pre: &[f64], x: f64) -> f64 {
    let n = pre.len().saturating_sub(1);
    if n == 0 {
        return 0.0;
    }
    let u = (x + 0.5).clamp(0.0, n as f64);
    let k = (u.floor() as usize).min(n - 1);
    pre[k] + (pre[k + 1] - pre[k]) * (u - k as f64)
}

/// The mean power over `width` octaves centred on `hz`, from running sums `pre` of bins
/// `bin_hz` apart.
pub fn smoothed(pre: &[f64], bin_hz: f64, hz: f64, width: f64) -> f64 {
    let half = math::exp2(0.5 * width);
    let (b0, b1) = (hz / half / bin_hz, hz * half / bin_hz);
    if b1 <= b0 {
        return 0.0;
    }
    (integral(pre, b1) - integral(pre, b0)) / (b1 - b0)
}

fn db(p: f64) -> f32 {
    if p > 1e-20 {
        10.0 * math::log10(p) as f32
    } else {
        -200.0
    }
}

/// The smoothed curves the face draws, dB with the slope, per column: the average and the
/// held peaks, for each curve (Left and Right with *Both*).
#[derive(Debug)]
pub struct Smooth {
    pub avg: [[f32; COLS]; 2],
    pub held: [[f32; COLS]; 2],
    /// What they were made from: (analyses, FFT size, slope bits, curves).
    made: Option<(u64, usize, u32, usize)>,
    pre: Vec<f64>,
}

impl Default for Smooth {
    fn default() -> Self {
        Smooth {
            avg: [[-200.0; COLS]; 2],
            held: [[-200.0; COLS]; 2],
            made: None,
            pre: Vec::with_capacity(cantus_dsp::speculum::FFT_SIZES[4] / 2 + 2),
        }
    }
}

impl Smooth {
    /// Work the curves out again when the view has a new analysis (or the settings they
    /// depend on changed); `true` when it did.
    pub fn update(&mut self, v: &View, set: &SpeculumSettings) -> bool {
        let a = &v.analysis;
        let curves = set.channel.curves();
        let key = (a.analyses(), set.fft_size, set.slope_db.to_bits(), curves);
        if self.made == Some(key) {
            return false;
        }
        self.made = Some(key);
        if a.analyses() == 0 {
            self.avg = [[-200.0; COLS]; 2];
            self.held = [[-200.0; COLS]; 2];
            return true;
        }
        let bin_hz = f64::from(a.sample_rate()) / a.settings().fft_size as f64;
        for which in 0..curves.min(2) {
            for (held, width) in [(false, AVG_OCT), (true, HELD_OCT)] {
                prefix(a.spectrum_bins(which, held), &mut self.pre);
                let out = if held {
                    &mut self.held[which]
                } else {
                    &mut self.avg[which]
                };
                for (j, o) in out.iter_mut().enumerate() {
                    let hz = col_hz(j);
                    let p = smoothed(&self.pre, bin_hz, f64::from(hz), width);
                    *o = db(p) + a.slope_tilt_db(hz);
                }
            }
        }
        true
    }

    /// The analyses the curves were made from (tests: nothing is redone at rest).
    pub fn made_from(&self) -> Option<u64> {
        self.made.map(|m| m.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f64 = 48_000.0;
    const N: usize = 8_192;

    fn pre_of(bins: &[f32]) -> Vec<f64> {
        let mut pre = Vec::new();
        prefix(bins, &mut pre);
        pre
    }

    /// Equal power: a flat spectrum reads its own level in every column, at both widths.
    #[test]
    fn a_flat_spectrum_reads_its_own_level() {
        let bins = vec![1e-3f32; N / 2 + 1];
        let pre = pre_of(&bins);
        for j in 0..COLS {
            for w in [AVG_OCT, HELD_OCT] {
                let p = smoothed(&pre, SR / N as f64, f64::from(col_hz(j)), w);
                assert!((p / 1e-3 - 1.0).abs() < 1e-6, "column {j}: {p}");
            }
        }
    }

    /// A pure tone's power spreads evenly over the window that holds its bin, keeps its
    /// whole power there, and reaches no column whose window misses it.
    #[test]
    fn a_tone_spreads_over_its_window_and_no_further() {
        let k = 683usize; // ≈ 4 kHz
        let mut bins = vec![0f32; N / 2 + 1];
        bins[k] = 1.0;
        let pre = pre_of(&bins);
        let bin_hz = SR / N as f64;
        let (lo, hi) = (k as f64 - 0.5, k as f64 + 0.5);
        let (mut inside, mut outside) = (0, 0);
        for j in 0..COLS {
            let hz = f64::from(col_hz(j));
            let half = math::exp2(0.5 * AVG_OCT);
            let (b0, b1) = (hz / half / bin_hz, hz * half / bin_hz);
            let p = smoothed(&pre, bin_hz, hz, AVG_OCT);
            if b0 <= lo && b1 >= hi {
                inside += 1;
                // The whole power, spread over the window's width.
                assert!((p * (b1 - b0) - 1.0).abs() < 1e-9, "column {j}: {p}");
            } else if b1 <= lo || b0 >= hi {
                outside += 1;
                assert_eq!(p, 0.0, "column {j} at {hz} Hz reads the tone");
            }
        }
        assert!(
            inside >= 5 && outside > 250,
            "{inside} inside, {outside} outside"
        );
    }

    /// Pink noise through the real analysis, the slope at 3 dB an octave: every octave band
    /// from 125 Hz to 8 kHz reads within ±1 dB of the others' mean.
    #[test]
    fn pink_noise_reads_flat_with_three_db_of_slope() {
        let mut v = View::new(SR as f32);
        let set = SpeculumSettings {
            fft_size: N,
            avg_ms: 3_000.0,
            slope_db: 3.0,
            hold: false,
            ..SpeculumSettings::default()
        };
        v.analysis.set(&set);
        let mut seed = 0x2545_F491u32;
        let mut b = [0f32; 3];
        let block = 1_024;
        let mut x = vec![0f32; block];
        for _ in 0..(20.0 * SR) as usize / block {
            for s in x.iter_mut() {
                seed ^= seed << 13;
                seed ^= seed >> 17;
                seed ^= seed << 5;
                let w = seed as f32 / u32::MAX as f32 * 2.0 - 1.0;
                b[0] = 0.997_65 * b[0] + w * 0.099_046;
                b[1] = 0.963 * b[1] + w * 0.296_516_4;
                b[2] = 0.57 * b[2] + w * 1.052_691_3;
                *s = (b[0] + b[1] + b[2] + w * 0.1848) * 0.11;
            }
            v.feed(&x, &x, None);
        }
        let mut sm = Smooth::default();
        assert!(sm.update(&v, &set));
        let bands: Vec<f32> = [125.0f32, 250.0, 500.0, 1_000.0, 2_000.0, 4_000.0, 8_000.0]
            .iter()
            .map(|fc| {
                let (lo, hi) = (fc / std::f32::consts::SQRT_2, fc * std::f32::consts::SQRT_2);
                let cols: Vec<f32> = (0..COLS)
                    .filter(|j| (lo..hi).contains(&col_hz(*j)))
                    .map(|j| sm.avg[0][j])
                    .collect();
                cols.iter().sum::<f32>() / cols.len() as f32
            })
            .collect();
        let mean = bands.iter().sum::<f32>() / bands.len() as f32;
        for (i, b) in bands.iter().enumerate() {
            assert!(
                (b - mean).abs() <= 1.0,
                "band {i}: {b:.2} dB against {mean:.2}: {bands:?}"
            );
        }
        // Nothing redone without a new analysis (the display stops at rest).
        assert!(!sm.update(&v, &set));
    }
}
