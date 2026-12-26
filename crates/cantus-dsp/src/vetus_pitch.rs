//! Vetus's pitch as it is heard (round 51), for its editor's trace: every
//! 5 ms of the song, how far the wobble moved the pitch over them, measured on the delay
//! the unit just read — nothing here is read back by the sound.
//!
//! A line read `d` samples late plays at `1 − Δd` of its speed while `d` moves: a delay
//! that grows reads slower. A jump of the clock (a seek, a loop's wrap) is no pitch: the
//! delay's jump with it is left out of the measure.

use crate::math;

/// The points kept for the telemetry: 180 ms, more than a block of 8 192 samples.
pub const POINTS: usize = 36;
/// The count of points wraps here.
pub const WRAP: u32 = 1 << 20;

/// Samples a point is measured over.
pub fn step(sample_rate: f32) -> u32 {
    (sample_rate * 0.005).round().max(1.0) as u32
}

#[derive(Clone, Debug)]
pub struct Pitch {
    step: u32,
    /// Samples since `from`.
    n: u32,
    /// The delay the point being measured started at (`None`: at the next sample).
    from: Option<f32>,
    /// The last sample's delay, and whether the clock jumped after it.
    last: f32,
    jumped: bool,
    count: u32,
    /// Where the next point goes; the points round it, cents.
    at: usize,
    ring: [f32; POINTS],
}

impl Pitch {
    pub fn new(sample_rate: f32) -> Pitch {
        Pitch {
            step: step(sample_rate),
            n: 0,
            from: None,
            last: 0.0,
            jumped: false,
            count: 0,
            at: 0,
            ring: [0.0; POINTS],
        }
    }

    /// One sample read `delay` samples late (0: straight through).
    #[inline]
    pub fn push(&mut self, delay: f32) {
        let last = std::mem::replace(&mut self.last, delay);
        let Some(mut from) = self.from else {
            self.from = Some(delay);
            self.n = 0;
            self.jumped = false;
            return;
        };
        if self.jumped {
            self.jumped = false;
            from += delay - last;
            self.from = Some(from);
        }
        self.n += 1;
        if self.n < self.step {
            return;
        }
        self.n = 0;
        self.from = Some(delay);
        self.ring[self.at] = if delay == from {
            0.0
        } else {
            let speed = 1.0 - (delay - from) / self.step as f32;
            1200.0 * math::log2(speed.clamp(0.25, 4.0))
        };
        self.at = (self.at + 1) % POINTS;
        self.count = (self.count + 1) % WRAP;
    }

    /// The clock jumped: the delay's jump with it, at the next sample, is not a pitch.
    pub fn jump(&mut self) {
        self.jumped = true;
    }

    pub fn reset(&mut self) {
        self.from = None;
        self.jumped = false;
        self.n = 0;
        self.count = 0;
        self.at = 0;
        self.ring = [0.0; POINTS];
    }

    /// The points measured so far (modulo [`WRAP`]).
    pub fn count(&self) -> u32 {
        self.count
    }

    /// The last [`POINTS`] points into `out`, oldest first.
    pub fn write(&self, out: &mut [f32]) {
        let (new, old) = self.ring.split_at(self.at);
        for (o, v) in out.iter_mut().zip(old.iter().chain(new)) {
            *o = *v;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{t, Vetus, VetusSettings};
    use super::*;
    use crate::modfx_clock::Transport;
    use crate::modfx_lfo::Rate as LfoRate;

    const SR: f32 = 48_000.0;

    /// The points an editor gathers from the telemetry of `secs` of a playing song,
    /// `block` samples at a time, by their count.
    fn gathered(s: &VetusSettings, block: usize, secs: usize) -> Vec<f32> {
        let mut v = Vetus::new(SR);
        v.set(s);
        v.reset();
        let mut tel = [0.0f32; 64];
        let (mut seen, mut out) = (0usize, Vec::new());
        let n = secs * SR as usize;
        let mut at = 0;
        while at < n {
            let m = block.min(n - at);
            let (mut l, mut r) = (vec![0.1f32; m], vec![0.1f32; m]);
            v.set_transport(&Transport {
                playing: true,
                tempo_bpm: 120.0,
                samples: at as i64,
            });
            v.process(&mut l, &mut r);
            v.telemetry(&mut tel);
            let count = tel[t::PITCH_N] as usize;
            let new = count - seen;
            assert!(new <= POINTS, "{new} points in a block of {block}");
            out.extend_from_slice(&tel[t::PITCH + POINTS - new..t::PITCH + POINTS]);
            seen = count;
            at += m;
        }
        out
    }

    fn wow_only(ct: f32) -> VetusSettings {
        VetusSettings {
            wob_on: true,
            wow_ct: ct,
            wow_rate: LfoRate::Hz(1.0),
            drift: 0.0,
            flut_ct: 0.0,
            ..VetusSettings::default()
        }
    }

    /// A wow of 20 cents at 1 Hz is a trace of ±20 cents that comes round once a second —
    /// what `the_wow_swings_the_pitch_by_its_cents` measures in the sound.
    #[test]
    fn the_points_are_the_pitch_heard() {
        let p = gathered(&wow_only(20.0), 256, 4);
        assert_eq!(p.len(), 799, "a point every 5 ms after the first");
        let late = &p[200..];
        let hi = late.iter().fold(f32::MIN, |a, b| a.max(*b));
        let lo = late.iter().fold(f32::MAX, |a, b| a.min(*b));
        assert!((hi - 20.0).abs() < 0.7, "up {hi}");
        assert!((lo + 20.0).abs() < 0.7, "down {lo}");
        for (a, b) in late.iter().zip(&late[200..]) {
            assert!((a - b).abs() < 0.3, "{a} and {b}, a turn apart");
        }
    }

    /// The same points whatever the block, the flutter over the wandering wow included;
    /// with the module off, and with nothing to wobble, exactly 0.
    #[test]
    fn the_points_do_not_depend_on_the_block() {
        let s = VetusSettings {
            flut_ct: 6.0,
            drift: 0.5,
            ..wow_only(18.0)
        };
        let whole = gathered(&s, 480, 2);
        for block in [64, 333, 4_096, 8_192] {
            let other = gathered(&s, block, 2);
            assert_eq!(whole.len(), other.len());
            for (i, (a, b)) in whole.iter().zip(&other).enumerate() {
                assert!((a - b).abs() < 0.05, "block {block}, point {i}: {a}, {b}");
            }
        }
        let off = VetusSettings { wob_on: false, ..s };
        assert!(gathered(&off, 480, 1).iter().all(|c| *c == 0.0));
        assert!(gathered(&wow_only(0.0), 480, 1).iter().all(|c| *c == 0.0));
    }

    /// A seek is not a pitch: the points after it stay within what the wobble does.
    #[test]
    fn a_seek_leaves_no_spike() {
        let mut v = Vetus::new(SR);
        // In beats, so a seek moves the wow: two beats at 120 a minute, a turn a second.
        v.set(&VetusSettings {
            wow_rate: LfoRate::Beats(2.0),
            ..wow_only(20.0)
        });
        v.reset();
        let mut tel = [0.0f32; 64];
        for (k, at) in [0i64, 480, 960, 30_000, 30_480, 7_000, 7_480]
            .iter()
            .enumerate()
        {
            let (mut l, mut r) = ([0.1f32; 480], [0.1f32; 480]);
            v.set_transport(&Transport {
                playing: true,
                tempo_bpm: 120.0,
                samples: *at,
            });
            v.process(&mut l, &mut r);
            v.telemetry(&mut tel);
            let most = tel[t::PITCH..t::PITCH + POINTS]
                .iter()
                .fold(0.0f32, |m, c| m.max(c.abs()));
            assert!(most < 21.0, "{most} cents in block {k}");
        }
    }
}
