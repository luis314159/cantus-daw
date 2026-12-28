//! What the poly engine hears (round 51, Saltus's face «El salto»): **the notes of a
//! chord**, read from the vocoder's own analysis of its last frame. Telemetry only: the
//! audio path never reads it, so the output is the same to the bit whether it is asked or
//! not.
//!
//! The way is the harmonic sum's with its partials explained away (Klapuri's iterative
//! estimation, much reduced): every partial from A1 to C7 is a candidate fundamental, weighed
//! by the partials that sit on its harmonics (within 40 cents of its own measured frequency
//! times k, the k-th weighed 1/√k); the strongest is taken, its harmonics are taken
//! off the partials by the share a note's k-th harmonic usually has (its fundamental / k),
//! and the next is sought — until six are found or the next weighs under a quarter of the
//! first. A note's place is its fundamental's measured frequency (the vocoder's phase
//! advance, not its bin), against the reference A4.
//!
//! An octave doubled in a chord reads as its lower note (its upper is all harmonics of
//! the lower); that is the method's known limit, and the face shows what it names.

use crate::math;

/// The most notes the estimate reports.
pub const NOTES: usize = 6;
/// The partials it weighs: the strongest of the frame, up to this many.
pub const PARTIALS: usize = 48;
/// The harmonics a candidate is weighed on.
const HARMONICS: usize = 10;
/// The candidates' fundamentals: A1 (55 Hz) to C7 (2 093 Hz).
const LOW_HZ: f32 = 54.0;
const HIGH_HZ: f32 = 2_100.0;
/// How near a partial must be to a harmonic, cents.
const TOL_CENTS: f32 = 40.0;
/// No harmonic above this is weighed, Hz.
const TOP_HZ: f32 = 6_000.0;
/// A candidate's fundamental at least this share of the frame's strongest partial.
const FLOOR: f32 = 0.02;
/// A further note weighs at least this share of the first.
const SHARE: f32 = 0.25;

/// A partial: its frequency (Hz) and its magnitude.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Partial {
    pub hz: f32,
    pub mag: f32,
}

/// The strongest partials of a frame, kept as they are offered (no allocation).
#[derive(Copy, Clone, Debug)]
pub struct Strongest {
    p: [Partial; PARTIALS],
    n: usize,
}

impl Default for Strongest {
    fn default() -> Self {
        Strongest {
            p: [Partial::default(); PARTIALS],
            n: 0,
        }
    }
}

impl Strongest {
    /// Offer a partial: kept if there is room or it is stronger than the weakest kept.
    pub fn push(&mut self, hz: f32, mag: f32) {
        // A NaN is no partial either: only a real, positive one is kept.
        if !(mag.is_finite() && hz.is_finite() && mag > 0.0 && hz > 0.0) {
            return;
        }
        if self.n < PARTIALS {
            self.p[self.n] = Partial { hz, mag };
            self.n += 1;
            return;
        }
        let mut weakest = 0;
        for i in 1..PARTIALS {
            if self.p[i].mag < self.p[weakest].mag {
                weakest = i;
            }
        }
        if mag > self.p[weakest].mag {
            self.p[weakest] = Partial { hz, mag };
        }
    }

    /// The partials kept.
    pub fn partials(&mut self) -> &mut [Partial] {
        &mut self.p[..self.n]
    }
}

/// The partial nearest `hz` within the tolerance, if one is.
fn nearest(p: &[Partial], hz: f32) -> Option<usize> {
    let mut best: Option<(usize, f32)> = None;
    for (i, q) in p.iter().enumerate() {
        if q.mag <= 0.0 {
            continue;
        }
        let c = (1_200.0 * math::log2(q.hz / hz)).abs();
        if c <= TOL_CENTS && best.is_none_or(|(_, b)| c < b) {
            best = Some((i, c));
        }
    }
    best.map(|(i, _)| i)
}

/// The weight of the `h`-th harmonic: 1/√h.
fn weight(h: usize) -> f32 {
    1.0 / (h as f32).sqrt()
}

/// The notes `partials` hold (MIDI against `a4`, fractional), into `out` from low to
/// high; how many. The partials' magnitudes are spent as notes explain them.
pub fn notes(partials: &mut [Partial], a4: f32, out: &mut [f32; NOTES]) -> usize {
    let top = partials.iter().fold(0.0f32, |m, q| m.max(q.mag));
    if !(top.is_finite() && top > 0.0 && a4.is_finite() && a4 > 0.0) {
        return 0;
    }
    let mut n = 0;
    let mut first = 0.0f32;
    for round in 0..NOTES * 2 {
        if n == NOTES {
            break;
        }
        let mut best: Option<(f32, usize)> = None;
        for i0 in 0..partials.len() {
            let f0 = partials[i0].hz;
            if !(LOW_HZ..=HIGH_HZ).contains(&f0) || partials[i0].mag < FLOOR * top {
                continue;
            }
            let mut sal = partials[i0].mag;
            for h in 2..=HARMONICS {
                let fh = f0 * h as f32;
                if fh > TOP_HZ {
                    break;
                }
                if let Some(i) = nearest(partials, fh) {
                    sal += partials[i].mag * weight(h);
                }
            }
            if best.is_none_or(|(b, _)| sal > b) {
                best = Some((sal, i0));
            }
        }
        let Some((sal, i0)) = best else {
            break;
        };
        if round == 0 {
            first = sal;
        } else if sal < SHARE * first {
            break;
        }
        let hz = partials[i0].hz;
        let a1 = partials[i0].mag;
        let midi = 69.0 + 12.0 * math::log2(hz / a4);
        if !out[..n].iter().any(|o| (o - midi).abs() < 0.5) {
            out[n] = midi;
            n += 1;
        }
        // Explain its harmonics away: each loses what a note's k-th harmonic usually has.
        for h in 1..=HARMONICS {
            let fh = hz * h as f32;
            if fh > TOP_HZ {
                break;
            }
            if let Some(i) = nearest(partials, fh) {
                partials[i].mag = (partials[i].mag - a1 / h as f32).max(0.0);
            }
        }
    }
    out[..n].sort_by(f32::total_cmp);
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hz(m: f32) -> f32 {
        440.0 * math::exp2((m - 69.0) / 12.0)
    }

    /// Partials of `notes`, eight harmonics each at 1/k.
    fn chord(notes: &[f32]) -> Strongest {
        let mut s = Strongest::default();
        for &m in notes {
            for k in 1..=8 {
                s.push(hz(m) * k as f32, 1.0 / k as f32);
            }
        }
        s
    }

    fn read(s: &mut Strongest) -> Vec<i32> {
        let mut out = [0.0; NOTES];
        let n = notes(s.partials(), 440.0, &mut out);
        out[..n].iter().map(|m| m.round() as i32).collect()
    }

    #[test]
    fn a_triad_reads_as_its_three_notes() {
        assert_eq!(read(&mut chord(&[57.0, 60.0, 64.0])), [57, 60, 64]);
        assert_eq!(read(&mut chord(&[48.0, 52.0, 55.0])), [48, 52, 55]);
        assert_eq!(read(&mut chord(&[45.0, 52.0])), [45, 52]);
    }

    #[test]
    fn one_note_reads_as_itself_never_its_octaves() {
        for m in [40.0, 57.0, 64.0, 76.0] {
            assert_eq!(read(&mut chord(&[m])), [m as i32], "{m}");
        }
    }

    #[test]
    fn a_detuned_note_keeps_its_cents() {
        let mut s = chord(&[56.8]);
        let mut out = [0.0; NOTES];
        assert_eq!(notes(s.partials(), 440.0, &mut out), 1);
        assert!((out[0] - 56.8).abs() < 1e-3, "{}", out[0]);
    }

    #[test]
    fn nothing_heard_reads_no_note() {
        assert!(read(&mut Strongest::default()).is_empty());
    }

    #[test]
    fn the_strongest_are_kept() {
        let mut s = Strongest::default();
        for i in 0..PARTIALS * 2 {
            s.push(100.0 + i as f32, i as f32);
        }
        let kept = s.partials();
        assert_eq!(kept.len(), PARTIALS);
        assert!(kept.iter().all(|p| p.mag >= PARTIALS as f32));
    }
}
