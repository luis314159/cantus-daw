//! The note under an effect, for its editor only (round 51: Vibrans's «A4 440.0 Hz»).
//!
//! The editor names the note actually being played, live, and «—» when none is. The audio
//! is not touched: the watcher reads the input, a few times a second it estimates the
//! fundamental with YIN (de Cheveigné & Kawahara 2002: the cumulative-mean-normalised
//! difference, its first dip under a threshold, a parabola through the dip) and the unit
//! publishes it in its telemetry.
//!
//! Real-time safe (ADR 0005): fixed arrays, no allocation, no lock. Cheap: the input is
//! averaged down to about 12 kHz first, and one estimate (256 samples × the lags from
//! 1.5 kHz down to 55 Hz) runs every ~85 ms — under a million multiply-adds a second,
//! spread evenly: the window is copied when an estimate starts and one lag is compared per
//! decimated sample after it, so no block pays for a whole estimate.
//! Deterministic: plain arithmetic, the same on every machine.

/// The decimated ring's length, and the window one estimate compares.
const RING: usize = 512;
const WINDOW: usize = 256;
/// The rate the input is averaged down to, Hz.
const RATE: f32 = 12_000.0;
/// The notes it names: from A1 (55 Hz) to about F♯6 (1.5 kHz).
const LOW_HZ: f32 = 55.0;
const HIGH_HZ: f32 = 1_500.0;
/// YIN's threshold: a dip under this is a period.
const THRESHOLD: f32 = 0.15;
/// Quieter than this (−50 dBFS) is no note.
const QUIET: f32 = 0.003_16;
/// Decimated samples between two estimates.
const EVERY: u32 = 1_024;

#[derive(Clone, Debug)]
pub struct PitchWatch {
    /// Input samples averaged into one decimated sample.
    down: u32,
    acc: f32,
    n: u32,
    ring: [f32; RING],
    pos: usize,
    /// Decimated samples since the last estimate.
    since: u32,
    /// The window and its lags, oldest first, and the difference function.
    work: [f32; RING],
    diff: [f32; RING],
    /// The lag compared next (0: no estimate under way), and the running sum of the lags.
    lag: usize,
    sum: f32,
    min_lag: usize,
    max_lag: usize,
    rate: f32,
    hz: f32,
}

impl PitchWatch {
    pub fn new(sample_rate: f32) -> PitchWatch {
        let down = (sample_rate / RATE).round().max(1.0) as u32;
        let rate = sample_rate / down as f32;
        let max_lag = ((rate / LOW_HZ) as usize).min(RING - WINDOW - 2);
        let min_lag = ((rate / HIGH_HZ) as usize).max(2);
        PitchWatch {
            down,
            acc: 0.0,
            n: 0,
            ring: [0.0; RING],
            pos: 0,
            since: 0,
            work: [0.0; RING],
            diff: [0.0; RING],
            lag: 0,
            sum: 0.0,
            min_lag,
            max_lag,
            rate,
            hz: 0.0,
        }
    }

    /// The fundamental now, Hz; 0 when no note is heard.
    pub fn hz(&self) -> f32 {
        self.hz
    }

    /// Back to no note heard.
    pub fn reset(&mut self) {
        self.acc = 0.0;
        self.n = 0;
        self.ring = [0.0; RING];
        self.pos = 0;
        self.since = 0;
        self.hz = 0.0;
        self.lag = 0;
        self.sum = 0.0;
    }

    /// One input sample (the channels' mean).
    #[inline]
    pub fn push(&mut self, x: f32) {
        self.acc += x;
        self.n += 1;
        if self.n < self.down {
            return;
        }
        self.ring[self.pos] = self.acc / self.down as f32;
        self.pos = (self.pos + 1) % RING;
        self.acc = 0.0;
        self.n = 0;
        self.since += 1;
        if self.since >= EVERY {
            self.since = 0;
            self.begin();
        }
        if self.lag > 0 {
            self.compare();
        }
    }

    /// YIN on the newest `WINDOW + max_lag` decimated samples.
    /// Starts an estimate: the window and its lags copied out of the ring, oldest first;
    /// a quiet window names no note at once.
    fn begin(&mut self) {
        let span = WINDOW + self.max_lag;
        let start = (self.pos + RING - span) % RING;
        let mut peak = 0f32;
        for j in 0..span {
            let v = self.ring[(start + j) % RING];
            self.work[j] = v;
            peak = peak.max(v.abs());
        }
        if peak < QUIET {
            self.hz = 0.0;
            self.lag = 0;
            return;
        }
        self.diff[0] = 1.0;
        self.sum = 0.0;
        self.lag = 1;
    }

    /// One lag of the cumulative-mean-normalised difference; after the last, the note.
    fn compare(&mut self) {
        let tau = self.lag;
        let x = &self.work;
        // Eight sums side by side: the compiler keeps the order of a float sum, so one sum
        // of 256 ran a sample at a time (54 % of the vibrato's own cost on a Mac).
        let mut sums = [0f32; 8];
        let (still, moved) = (&x[..WINDOW], &x[tau..tau + WINDOW]);
        for (a, b) in still.chunks_exact(8).zip(moved.chunks_exact(8)) {
            for ((s, a), b) in sums.iter_mut().zip(a).zip(b) {
                let e = a - b;
                *s += e * e;
            }
        }
        let d: f32 = sums.iter().sum();
        self.sum += d;
        self.diff[tau] = if self.sum > 0.0 {
            d * tau as f32 / self.sum
        } else {
            1.0
        };
        if tau < self.max_lag {
            self.lag += 1;
        } else {
            self.lag = 0;
            self.hz = self.pick();
        }
    }

    /// The first dip under the threshold, its bottom, and a parabola through it.
    fn pick(&self) -> f32 {
        let mut tau = self.min_lag;
        while tau < self.max_lag {
            if self.diff[tau] < THRESHOLD {
                while tau + 1 < self.max_lag && self.diff[tau + 1] < self.diff[tau] {
                    tau += 1;
                }
                break;
            }
            tau += 1;
        }
        if tau >= self.max_lag {
            return 0.0;
        }
        // A parabola through the dip and its neighbours.
        let (a, b, c) = (self.diff[tau - 1], self.diff[tau], self.diff[tau + 1]);
        let den = a + c - 2.0 * b;
        let shift = if den.abs() > 1e-12 {
            (0.5 * (a - c) / den).clamp(-0.5, 0.5)
        } else {
            0.0
        };
        self.rate / (tau as f32 + shift)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn heard(hz: f32, sr: f32, amp: f32) -> f32 {
        let mut w = PitchWatch::new(sr);
        let n = (sr * 0.3) as usize;
        for i in 0..n {
            let t = i as f32 / sr;
            let ph = core::f32::consts::TAU * hz * t;
            // A fundamental and two partials, as an instrument has.
            let x = crate::math::sin(ph)
                + 0.5 * crate::math::sin(2.0 * ph)
                + 0.25 * crate::math::sin(3.0 * ph);
            w.push(amp * x);
        }
        w.hz()
    }

    #[test]
    fn it_names_the_note_played() {
        for &(hz, sr) in &[
            (440.0, 48_000.0),
            (110.0, 44_100.0),
            (261.63, 96_000.0),
            (880.0, 48_000.0),
        ] {
            let got = heard(hz, sr, 0.5);
            let cents = 1200.0 * crate::math::log2(got / hz);
            assert!(
                cents.abs() < 5.0,
                "{hz} Hz at {sr}: heard {got} ({cents:.1} ct)"
            );
        }
    }

    #[test]
    fn silence_and_a_whisper_are_no_note() {
        assert_eq!(heard(440.0, 48_000.0, 0.0), 0.0);
        assert_eq!(heard(440.0, 48_000.0, 0.001), 0.0);
    }

    #[test]
    fn noise_is_no_note() {
        let mut w = PitchWatch::new(48_000.0);
        let mut s = 0x1234_5678u32;
        for _ in 0..20_000 {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            w.push((s as f32 / u32::MAX as f32 - 0.5) * 0.5);
        }
        assert_eq!(w.hz(), 0.0, "white noise named a note");
    }
}
