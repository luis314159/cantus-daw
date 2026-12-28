//! The meter bridge's spectrum smoothed by fractions of an octave, as analysers of its class
//! draw it. Each column reads the power density of the FFT bins round its frequency through a
//! Hann window in log frequency whose equivalent width is 1/6 octave for the average (1/12
//! for the held peaks), so a line entering or leaving the window does so gradually and a
//! harmonic comb reads as the mix's envelope.
//!
//! **The level convention: power per 1/6-octave band referred to the 1 kHz band.** The
//! density is multiplied by the width of the 1/6-octave band at 1 kHz (in bins, the Hann
//! analysis window's equivalent noise bandwidth of 1.5 bins taken out), so a full-scale sine
//! still reads 0 dB, and at 1 kHz every column reads the power in its 1/6-octave band as a
//! fractional-octave band analyser does (IEC 61260-1). A band's width grows 3.01 dB an
//! octave, so with the slope at 3 dB an octave every column reads its own band's power —
//! pink noise reads flat at its band level; at the default 4.5 dB a mix's tilt is evened out
//! the way the house's analyser always showed it.
//!
//! Worked out only when a new analysis arrives, into fixed buffers allocated once: nothing is
//! allocated per frame and nothing is done at rest. The audio path is untouched (the
//! analysis lends its bins read-only); Classic keeps its own column reading.

use super::View;
use cantus_dsp::math;
use cantus_dsp::speculum::{SpeculumSettings, FFT_SIZES, HI_HZ, LO_HZ};

/// Columns the face draws, 20 Hz to 20 kHz on a log axis.
pub const COLS: usize = 304;
/// The average's equivalent width, octaves.
pub const AVG_OCT: f64 = 1.0 / 6.0;
/// The held peaks' equivalent width, octaves.
pub const HELD_OCT: f64 = 1.0 / 12.0;
/// The analysis window's (periodic Hann) equivalent noise bandwidth, bins.
pub const ENBW_BINS: f64 = 1.5;
/// Where the band level is referred: the 1/6-octave band at 1 kHz.
pub const REF_HZ: f64 = 1_000.0;
/// Below this many bins across the window the bins are integrated as steps instead.
const FEW_BINS: f64 = 8.0;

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

/// `log2(k)` for every bin index (index 0 unused), made once.
pub fn log2_table(out: &mut Vec<f32>) {
    let n = FFT_SIZES[FFT_SIZES.len() - 1] / 2 + 1;
    if out.len() == n {
        return;
    }
    out.clear();
    out.push(0.0);
    for k in 1..n {
        out.push(math::log2(k as f32));
    }
}

/// The power density (power per bin) round `hz`, smoothed over `width` octaves: a Hann
/// window in log frequency spanning ±`width` (its equivalent width `width`), or — where that
/// spans only a few bins — the bins integrated as steps over `width`. Equal power: a flat
/// spectrum reads its own density.
pub fn density(bins: &[f32], pre: &[f64], log2k: &[f32], bin_hz: f64, hz: f64, width: f64) -> f64 {
    let lo = hz * math::exp2(-width) / bin_hz;
    let hi = hz * math::exp2(width) / bin_hz;
    if hi - lo < FEW_BINS {
        let half = math::exp2(0.5 * width);
        let (b0, b1) = (hz / half / bin_hz, hz * half / bin_hz);
        return (integral(pre, b1) - integral(pre, b0)) / (b1 - b0).max(1e-9);
    }
    let last = bins.len().min(log2k.len()).saturating_sub(1);
    let k0 = (lo.ceil() as usize).max(1);
    let k1 = (hi.floor() as usize).min(last);
    let centre = math::log2(hz / bin_hz) as f32;
    let inv = (1.0 / width) as f32;
    let (mut sum, mut weights) = (0.0f64, 0.0f64);
    for k in k0..=k1 {
        let u = (log2k[k] - centre) * inv;
        let w = 0.5 + 0.5 * math::cos(std::f32::consts::PI * u.clamp(-1.0, 1.0));
        sum += f64::from(bins[k] * w);
        weights += f64::from(w);
    }
    if weights > 0.0 {
        sum / weights
    } else {
        0.0
    }
}

/// The bins of the 1/6-octave band at 1 kHz over the analysis window's noise bandwidth:
/// what turns a density into a band level (a full-scale sine still reads 0 dB).
pub fn band_scale(bin_hz: f64) -> f64 {
    let width = REF_HZ * (math::exp2(0.5 * AVG_OCT) - math::exp2(-0.5 * AVG_OCT));
    width / bin_hz / ENBW_BINS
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
    log2k: Vec<f32>,
}

impl Default for Smooth {
    fn default() -> Self {
        let n = FFT_SIZES[FFT_SIZES.len() - 1] / 2 + 1;
        Smooth {
            avg: [[-200.0; COLS]; 2],
            held: [[-200.0; COLS]; 2],
            made: None,
            pre: Vec::with_capacity(n + 1),
            log2k: Vec::with_capacity(n),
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
        log2_table(&mut self.log2k);
        let bin_hz = f64::from(a.sample_rate()) / a.settings().fft_size as f64;
        let scale = band_scale(bin_hz);
        for which in 0..curves.min(2) {
            for (held, width) in [(false, AVG_OCT), (true, HELD_OCT)] {
                let bins = a.spectrum_bins(which, held);
                prefix(bins, &mut self.pre);
                let out = if held {
                    &mut self.held[which]
                } else {
                    &mut self.avg[which]
                };
                for (j, o) in out.iter_mut().enumerate() {
                    let hz = col_hz(j);
                    let d = density(bins, &self.pre, &self.log2k, bin_hz, f64::from(hz), width);
                    *o = db(d * scale) + a.slope_tilt_db(hz);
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

/// One spectrogram row (dB per band, `SPECTRO_BANDS` log-spaced from 20 Hz to 20 kHz)
/// smoothed across 1/6 octave in power — the same Hann window as the curve, over the bands —
/// into `out`.
pub fn smooth_row(row: &[f32], out: &mut [f32]) {
    use cantus_dsp::speculum::SPECTRO_BANDS;
    let per_oct = SPECTRO_BANDS as f32 / math::log2(HI_HZ / LO_HZ);
    let reach = AVG_OCT as f32 * per_oct;
    let span = reach.floor() as isize;
    let n = row.len().min(out.len()) as isize;
    for (i, o) in out.iter_mut().enumerate().take(n as usize) {
        let (mut sum, mut weights) = (0.0f32, 0.0f32);
        for d in -span..=span {
            let j = i as isize + d;
            if j < 0 || j >= n {
                continue;
            }
            let w = 0.5 + 0.5 * math::cos(std::f32::consts::PI * d as f32 / reach);
            let p = if row[j as usize] > -199.0 {
                math::exp(row[j as usize] * (std::f32::consts::LN_10 / 10.0))
            } else {
                0.0
            };
            sum += w * p;
            weights += w;
        }
        *o = if sum > 1e-20 && weights > 0.0 {
            10.0 * math::log10(sum / weights)
        } else {
            -200.0
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SR: f64 = 48_000.0;
    const N: usize = 8_192;

    fn parts(bins: &[f32]) -> (Vec<f64>, Vec<f32>) {
        let (mut pre, mut log2k) = (Vec::new(), Vec::new());
        prefix(bins, &mut pre);
        log2_table(&mut log2k);
        (pre, log2k)
    }

    /// Equal power: a flat spectrum reads its own density in every column, at both widths,
    /// through the window and through the steps alike.
    #[test]
    fn a_flat_spectrum_reads_its_own_density() {
        let bins = vec![1e-3f32; N / 2 + 1];
        let (pre, log2k) = parts(&bins);
        for j in 0..COLS {
            for w in [AVG_OCT, HELD_OCT] {
                let hz = f64::from(col_hz(j));
                let d = density(&bins, &pre, &log2k, SR / N as f64, hz, w);
                assert!((d / 1e-3 - 1.0).abs() < 1e-4, "column {j}: {d}");
            }
        }
    }

    /// A pure tone's power spreads over the window round it — its whole power, over the
    /// window's equivalent width — and reaches no column whose window misses it.
    #[test]
    fn a_tone_spreads_over_its_window_and_no_further() {
        let k = 683usize; // ≈ 4 kHz
        let mut bins = vec![0f32; N / 2 + 1];
        bins[k] = 1.0;
        let (pre, log2k) = parts(&bins);
        let bin_hz = SR / N as f64;
        let (mut inside, mut outside) = (0, 0);
        for j in 0..COLS {
            let hz = f64::from(col_hz(j));
            let (lo, hi) = (
                hz * math::exp2(-AVG_OCT) / bin_hz,
                hz * math::exp2(AVG_OCT) / bin_hz,
            );
            let d = density(&bins, &pre, &log2k, bin_hz, hz, AVG_OCT);
            if hi < k as f64 - 0.5 || lo > k as f64 + 0.5 {
                outside += 1;
                assert_eq!(d, 0.0, "column {j} at {hz:.0} Hz reads the tone");
            } else {
                inside += 1;
                assert!(d > 0.0, "column {j} at {hz:.0} Hz misses the tone");
            }
        }
        assert!(
            inside >= 8 && outside > 250,
            "{inside} inside, {outside} outside"
        );
        // At the tone's own frequency: its power over the window's equivalent width in bins.
        let hz = k as f64 * bin_hz;
        let width = hz * (math::exp2(0.5 * AVG_OCT) - math::exp2(-0.5 * AVG_OCT)) / bin_hz;
        let d = density(&bins, &pre, &log2k, bin_hz, hz, AVG_OCT);
        assert!((d * width - 1.0).abs() < 0.03, "{d} × {width} bins");
    }

    /// Pink noise at a known level — equal-amplitude sines 1/24 octave apart, so four in
    /// every 1/6-octave band — through the real analysis, the slope at 3 dB an octave: every
    /// 1/6-octave band from 200 Hz to 10 kHz reads its band's power, 10·log10(4·a²), ±1 dB.
    #[test]
    fn pink_noise_reads_its_band_level_with_three_db_of_slope() {
        let mut v = View::new(SR as f32);
        let set = SpeculumSettings {
            fft_size: N,
            avg_ms: 3_000.0,
            slope_db: 3.0,
            hold: false,
            ..SpeculumSettings::default()
        };
        v.analysis.set(&set);
        let a = 0.01f32;
        // Phasors 1/24 octave apart from 100 Hz to 13 kHz, their phases spread.
        let tones: Vec<f64> = (0..170)
            .map(|i| 100.0 * math::exp2(i as f64 / 24.0))
            .collect();
        let mut ph: Vec<(f32, f32, f32, f32)> = tones
            .iter()
            .enumerate()
            .map(|(i, f)| {
                let (s0, c0) = math::sin_cos(i as f32 * 2.399);
                let (sd, cd) = math::sin_cos((std::f64::consts::TAU * f / SR) as f32);
                (c0, s0, cd, sd)
            })
            .collect();
        let block = 1_024;
        let mut x = vec![0f32; block];
        for _ in 0..(10.0 * SR) as usize / block {
            for s in x.iter_mut() {
                let mut sum = 0.0;
                for p in ph.iter_mut() {
                    sum += p.1;
                    let (c, s) = (p.0 * p.2 - p.1 * p.3, p.1 * p.2 + p.0 * p.3);
                    // Keep each phasor on the unit circle.
                    let g = 1.5 - 0.5 * (c * c + s * s);
                    (p.0, p.1) = (c * g, s * g);
                }
                *s = a * sum;
            }
            v.feed(&x, &x, None);
        }
        let mut sm = Smooth::default();
        assert!(sm.update(&v, &set));
        let want = 10.0 * math::log10(4.0 * a * a);
        let mut checked = 0;
        for j in 0..COLS {
            let hz = col_hz(j);
            if !(200.0..=10_000.0).contains(&hz) {
                continue;
            }
            checked += 1;
            let got = sm.avg[0][j];
            assert!(
                (got - want).abs() <= 1.0,
                "{hz:.0} Hz: {got:.2} dB, want {want:.2}"
            );
        }
        assert!(checked > 150, "{checked} columns");
        // Nothing redone without a new analysis (the display stops at rest).
        assert!(!sm.update(&v, &set));
    }

    /// The spectrogram's row smoothing keeps a flat row flat and spreads one loud band to
    /// its neighbours, never further than 1/6 octave.
    #[test]
    fn a_spectrogram_row_is_smoothed_over_a_sixth_of_an_octave() {
        use cantus_dsp::speculum::SPECTRO_BANDS;
        let mut out = [0f32; SPECTRO_BANDS];
        smooth_row(&[-30.0; SPECTRO_BANDS], &mut out);
        assert!(out.iter().all(|d| (d + 30.0).abs() < 1e-3), "{out:?}");
        let mut row = [-200.0f32; SPECTRO_BANDS];
        row[64] = 0.0;
        smooth_row(&row, &mut out);
        assert!(out[63] > -200.0 && out[65] > -200.0 && out[64] > out[63]);
        assert!(out[61] == -200.0 && out[67] == -200.0, "{:?}", &out[60..69]);
    }
}
