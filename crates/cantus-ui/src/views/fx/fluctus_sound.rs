//! What Fluctus's glass is told of the sound: one cycle of it before and after, column by
//! column, placed by the cycle's phase, and which of the two cycles drawn the phase is in.

use std::collections::VecDeque;

/// Columns of one cycle's sound.
pub const COLS: usize = 192;

/// One cycle's sound, column by column: the input's peak and the output's.
#[derive(Clone, Debug)]
pub struct Sound {
    pub before: [f32; COLS],
    pub after: [f32; COLS],
    /// The last pairs taken (their count and the newest's bits), so each comes once.
    sig: (usize, u64),
}

impl Default for Sound {
    fn default() -> Self {
        Sound {
            before: [0.0; COLS],
            after: [0.0; COLS],
            sig: (0, 0),
        }
    }
}

/// Where the analyser's newest pair falls, and what the pairs are placed by.
#[derive(Copy, Clone, Debug)]
pub struct Cycle {
    /// The cycle's phase at the newest pair.
    pub phase: f32,
    /// The cycle's length in samples.
    pub span: f32,
    /// The phase a cycle starts at where a note or a hit starts it again (*Notes*, *Audio*);
    /// `None` where the song leads it.
    pub start: Option<f32>,
    /// Output's gain, taken off what leaves: what is left of the sound is the level's alone.
    pub gain: f32,
}

impl Sound {
    /// Take the analyser's newest pairs, placed by `cycle`.
    pub fn feed(&mut self, pairs: &VecDeque<(f32, f32)>, cycle: Cycle) {
        let Cycle {
            phase,
            span,
            start,
            gain,
        } = cycle;
        let sig = (
            pairs.len(),
            pairs.back().map_or(0, |p| {
                (u64::from(p.0.to_bits()) << 32) | u64::from(p.1.to_bits())
            }),
        );
        if pairs.is_empty() || sig == self.sig || span < 1.0 {
            return;
        }
        self.sig = sig;
        // A start breaks the count back from the phase now: only what sounded since it has a
        // place. (Gone round since, this takes fewer than it could: some columns wait for the
        // next reading, none is false.)
        let whole = pairs.len();
        let since = start.map_or(whole, |s| ((phase - s).rem_euclid(1.0) * span) as usize);
        let mut b = [0.0f32; COLS];
        let mut a = [0.0f32; COLS];
        let mut hit = [false; COLS];
        for (j, (x, y)) in pairs.iter().rev().take(since).enumerate() {
            let ph = phase - j as f32 / span;
            let c = ((ph.rem_euclid(1.0) * COLS as f32) as usize).min(COLS - 1);
            b[c] = b[c].max(x.abs());
            a[c] = a[c].max(y.abs() / gain.max(1e-6));
            hit[c] = true;
        }
        for c in 0..COLS {
            if hit[c] {
                self.before[c] = b[c];
                self.after[c] = a[c];
            }
        }
    }

    /// What came in and what is left of it over the loudest moment of what came in (1), so
    /// both stand on one scale under the curve; `None` with nothing heard.
    pub fn shares(&self) -> Option<([f32; COLS], [f32; COLS])> {
        let peak = self.before.iter().fold(0.0f32, |a, v| a.max(*v));
        let share = |v: f32| (v / peak).min(1.0);
        (peak > 1e-4).then(|| (self.before.map(share), self.after.map(share)))
    }

    /// Nothing heard: the pairs taken so far are not read again.
    pub fn clear(&mut self) {
        self.before = [0.0; COLS];
        self.after = [0.0; COLS];
    }

    /// Sample `i` of a cycle `span` samples long, heard before and after (a demo's feed),
    /// Output's `gain` taken off what leaves as [`Sound::feed`] takes it (r51 faces8 fix: the
    /// pictures drew After over the curve by Output's +1 dB, and cut it at the glass's head).
    pub fn mark(&mut self, i: usize, span: usize, before: f32, after: f32, gain: f32) {
        let c = (i * COLS / span.max(1)).min(COLS - 1);
        self.before[c] = self.before[c].max(before.abs());
        self.after[c] = self.after[c].max(after.abs() / gain.max(1e-6));
    }

    /// Keep what is marked: the analyser's pairs taken so far are not read again.
    pub fn hold(&mut self) {
        self.sig = (0, 1);
    }
}

/// Which of the two cycles drawn the phase `ph` is in, `cycles` the song's place in cycles.
/// The phase carries the Offset and the song's place does not, so the cycle is counted from
/// both; rounded, it also forgives the few samples between the two readings.
pub fn side_of(cycles: f64, offset: f32, ph: f32) -> usize {
    ((cycles + f64::from(offset) - f64::from(ph)).round() as i64).rem_euclid(2) as usize
}

#[cfg(test)]
mod tests {
    use super::*;

    /// r51 faces8 fix — the demo's marks, as the pictures take them, with Output up 6 dB: what
    /// is left still follows the level the curve gives (After is the shape's, never Output's).
    #[test]
    fn marked_with_output_up_what_is_left_follows_the_curve() {
        use cantus_dsp::fluctus::{Fluctus, FluctusSettings};
        use cantus_dsp::modfx_clock::Transport;
        const SPAN: usize = 24_000;
        let fs = FluctusSettings {
            depth: 0.9,
            out_db: 6.0,
            ..FluctusSettings::default()
        };
        let mut d = Fluctus::new(48_000.0, cantus_engine::fx::fluctus::shape_at);
        d.set(&fs);
        d.reset();
        d.set_transport(&Transport {
            playing: true,
            tempo_bpm: 120.0,
            samples: 0,
        });
        let gain = cantus_dsp::math::db_to_gain(fs.out_db);
        let mut sound = Sound::default();
        for pass in 0..2 {
            let (mut l, mut r) = (vec![0.5f32; SPAN], vec![0.5f32; SPAN]);
            for (l, r) in l.chunks_mut(480).zip(r.chunks_mut(480)) {
                d.process(l, r);
            }
            if pass == 1 {
                for (i, y) in l.iter().enumerate() {
                    sound.mark(i, SPAN, 0.5, *y, gain);
                }
            }
        }
        let (before, left) = sound.shares().expect("a tone heard");
        assert!(before.iter().all(|v| *v == 1.0), "the tone is its loudest");
        let level = super::super::level::given(&fs, 500.0);
        for (c, left) in left.iter().enumerate() {
            let (u0, u1) = (c as f32 / COLS as f32, (c + 1) as f32 / COLS as f32);
            let most = level
                .iter()
                .filter(|q| q[0] >= u0 - 1e-3 && q[0] <= u1 + 1e-3)
                .fold(0.0f32, |a, q| a.max(q[1]));
            assert!(*left <= most + 0.01, "column {c}: {left} over {most}");
            assert!(*left > most - 0.15, "column {c}: {left} under {most}");
        }
    }

    /// The head goes on along both cycles with any Offset: it never jumps back.
    #[test]
    fn the_head_never_jumps_back() {
        for offset in [0.0f32, 0.02, 0.25, 0.5, 0.98] {
            for i in 0..400 {
                let cycles = (f64::from(i) + 0.5) / 100.0;
                let at = cycles + f64::from(offset);
                let ph = at.fract() as f32;
                let head = side_of(cycles, offset, ph) as f64 + f64::from(ph);
                assert!(
                    (head - at.rem_euclid(2.0)).abs() < 1e-4,
                    "{offset} at {cycles}: {head}"
                );
            }
        }
    }

    /// A cycle of `SPAN` samples a note starts at `offset`, now at `phase`.
    fn again(phase: f32, offset: f32) -> Cycle {
        Cycle {
            phase,
            span: SPAN as f32,
            start: Some(offset),
            gain: 1.0,
        }
    }
    const SPAN: usize = 1920; // ten samples a column

    /// A cycle a note or a hit starts again half-way: what sounded before the start stays
    /// where it was heard, and the second half's columns are left as they were.
    #[test]
    fn a_restart_leaves_the_rest_of_the_cycle_as_it_was() {
        for offset in [0.0f32, 0.25] {
            let mut sound = Sound::default();
            // A whole cycle at one half, then half of the next at a quarter…
            let mut pairs: VecDeque<(f32, f32)> = vec![(0.5, 0.5); SPAN].into();
            sound.feed(&pairs, again((offset + 0.9999).fract(), offset));
            assert!(sound.before.iter().all(|v| *v == 0.5), "a whole cycle");
            pairs.extend(vec![(0.25, 0.25); SPAN / 2]);
            sound.feed(&pairs, again(offset + 0.5, offset));
            // … and a hit that starts it again, a quarter of a cycle ago.
            pairs.extend(vec![(1.0, 1.0); SPAN / 4]);
            sound.feed(&pairs, again(offset + 0.25, offset));
            let first = (offset * COLS as f32) as usize;
            // The columns at the edge of a part share a sample with their neighbours.
            for (part, want) in [(1..47, 1.0), (49..95, 0.25), (97..191, 0.5)] {
                for c in part {
                    let at = (first + c) % COLS;
                    assert_eq!(sound.before[at], want, "offset {offset}, column {at}");
                    assert_eq!(sound.after[at], want, "offset {offset}, column {at}");
                }
            }
        }
    }

    /// With Output up 12 dB what is left still stands under the level the unit gives: the
    /// gain after the curve is taken off the picture, never the curve's own work.
    #[test]
    fn with_output_up_what_is_left_stays_under_the_level() {
        use cantus_dsp::fluctus::{Fluctus, FluctusSettings};
        use cantus_dsp::modfx_clock::Transport;
        const SPAN: usize = 24_000;
        let fs = FluctusSettings {
            depth: 0.9,
            out_db: 12.0,
            ..FluctusSettings::default()
        };
        let mut d = Fluctus::new(48_000.0, cantus_engine::fx::fluctus::shape_at);
        d.set(&fs);
        d.reset();
        d.set_transport(&Transport {
            playing: true,
            tempo_bpm: 120.0,
            samples: 0,
        });
        let mut pairs = VecDeque::new();
        for _ in 0..2 {
            pairs.clear();
            let (mut l, mut r) = (vec![0.5f32; SPAN], vec![0.5f32; SPAN]);
            for (l, r) in l.chunks_mut(480).zip(r.chunks_mut(480)) {
                d.process(l, r);
            }
            pairs.extend(l.iter().map(|y| (0.5, *y)));
        }
        let mut sound = Sound::default();
        sound.feed(
            &pairs,
            Cycle {
                phase: 0.99999,
                span: SPAN as f32,
                start: None,
                gain: cantus_dsp::math::db_to_gain(fs.out_db),
            },
        );
        let (before, left) = sound.shares().expect("a tone heard");
        assert!(before.iter().all(|v| *v == 1.0), "the tone is its loudest");
        let level = super::super::level::given(&fs, 500.0);
        for (c, left) in left.iter().enumerate() {
            let (u0, u1) = (c as f32 / COLS as f32, (c + 1) as f32 / COLS as f32);
            let most = level
                .iter()
                .filter(|q| q[0] >= u0 - 1e-3 && q[0] <= u1 + 1e-3)
                .fold(0.0f32, |a, q| a.max(q[1]));
            assert!(*left <= most + 0.01, "column {c}: {left} over {most}");
            assert!(*left > most - 0.15, "column {c}: {left} under {most}");
        }
    }
}
