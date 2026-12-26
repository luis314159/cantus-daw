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

impl Sound {
    /// The analyser's newest pairs, the cycle's phase at the last of them and the cycle's
    /// length in samples. `start`: the phase a cycle starts at where a note or a hit starts
    /// it again (*Notes*, *Audio*); `None` where the song leads it.
    pub fn feed(
        &mut self,
        pairs: &VecDeque<(f32, f32)>,
        phase_end: f32,
        span: f32,
        start: Option<f32>,
    ) {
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
        let since = start.map_or(whole, |s| ((phase_end - s).rem_euclid(1.0) * span) as usize);
        let mut b = [0.0f32; COLS];
        let mut a = [0.0f32; COLS];
        let mut hit = [false; COLS];
        for (j, (x, y)) in pairs.iter().rev().take(since).enumerate() {
            let ph = phase_end - j as f32 / span;
            let c = ((ph.rem_euclid(1.0) * COLS as f32) as usize).min(COLS - 1);
            b[c] = b[c].max(x.abs());
            a[c] = a[c].max(y.abs());
            hit[c] = true;
        }
        for c in 0..COLS {
            if hit[c] {
                self.before[c] = b[c];
                self.after[c] = a[c];
            }
        }
    }

    pub(super) fn any(&self) -> bool {
        self.before.iter().any(|v| *v > 1e-4)
    }

    /// Sample `i` of a cycle `span` samples long, heard before and after (a demo's feed).
    pub fn mark(&mut self, i: usize, span: usize, before: f32, after: f32) {
        let c = (i * COLS / span.max(1)).min(COLS - 1);
        self.before[c] = self.before[c].max(before.abs());
        self.after[c] = self.after[c].max(after.abs());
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

    /// A cycle a note or a hit starts again half-way: what sounded before the start stays
    /// where it was heard, and the second half's columns are left as they were.
    #[test]
    fn a_restart_leaves_the_rest_of_the_cycle_as_it_was() {
        const SPAN: usize = 1920; // ten samples a column
        for offset in [0.0f32, 0.25] {
            let mut sound = Sound::default();
            // A whole cycle at one half, then half of the next at a quarter…
            let mut pairs: VecDeque<(f32, f32)> = vec![(0.5, 0.5); SPAN].into();
            let end = (offset + 0.9999).fract();
            sound.feed(&pairs, end, SPAN as f32, Some(offset));
            assert!(sound.before.iter().all(|v| *v == 0.5), "a whole cycle");
            pairs.extend(vec![(0.25, 0.25); SPAN / 2]);
            sound.feed(&pairs, offset + 0.5, SPAN as f32, Some(offset));
            // … and a hit that starts it again, a quarter of a cycle ago.
            pairs.extend(vec![(1.0, 1.0); SPAN / 4]);
            sound.feed(&pairs, offset + 0.25, SPAN as f32, Some(offset));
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
}
