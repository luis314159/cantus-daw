//! The other generators held to what defines each (ADR 0180 §6): the swell's tail before
//! the onset with the note dry, the reverse to the bit, the tape stop's fall to its depth
//! within a cent with the stop where set, the stutter's repeats on its grid and bit-equal to
//! the slice; each deterministic.

use super::*;

const SR: f32 = 48_000.0;
const BEAT: f64 = 24_000.0;

fn sine(f: f64, n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| (0.5 * math::sin(std::f64::consts::TAU * f * i as f64 / f64::from(SR))) as f32)
        .collect()
}

fn noise(n: usize) -> Vec<f32> {
    let mut seed = 99u32;
    (0..n)
        .map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed as f32 / u32::MAX as f32) - 0.5
        })
        .collect()
}

/// A note: silence, then a decaying tone from frame `at`.
fn note(n: usize, at: usize) -> Vec<f32> {
    (0..n)
        .map(|i| {
            if i < at {
                0.0
            } else {
                let t = (i - at) as f64 / f64::from(SR);
                (0.6 * math::sin(std::f64::consts::TAU * 330.0 * t) * math::exp(-t * 3.0)) as f32
            }
        })
        .collect()
}

fn rms(x: &[f32]) -> f64 {
    (x.iter().map(|v| f64::from(*v) * f64::from(*v)).sum::<f64>() / x.len().max(1) as f64).sqrt()
}

/// The quadratic phase fit of the riser's tests (pinned there to 0.1 cent).
fn end_freq(x: &[f32], cycles: usize) -> f64 {
    let mut ts = Vec::new();
    for i in 1..x.len() {
        if x[i - 1] < 0.0 && x[i] >= 0.0 {
            let (a, b) = (f64::from(x[i - 1]), f64::from(x[i]));
            ts.push((i - 1) as f64 + a / (a - b));
        }
    }
    let ts = &ts[ts.len() - cycles..];
    let te = (x.len() - 1) as f64;
    let mut m = [[0.0f64; 3]; 3];
    let mut v = [0.0f64; 3];
    for (k, &t) in ts.iter().enumerate() {
        let u = (t - te) / f64::from(SR);
        let p = [1.0, u, u * u];
        for r in 0..3 {
            for c in 0..3 {
                m[r][c] += p[r] * p[c];
            }
            v[r] += p[r] * k as f64;
        }
    }
    let det = |a: [[f64; 3]; 3]| {
        a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
            - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
            + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0])
    };
    let mut m1 = m;
    for r in 0..3 {
        m1[r][1] = v[r];
    }
    det(m1) / det(m)
}

#[test]
fn the_reverse_is_the_window_backwards_to_the_bit() {
    let a = noise(10_001);
    let b: Vec<f32> = a.iter().map(|v| v * 0.5).collect();
    let [l, r] = reverse(&[&a, &b]);
    for i in 0..a.len() {
        assert_eq!(l[i].to_bits(), a[a.len() - 1 - i].to_bits());
        assert_eq!(r[i].to_bits(), b[b.len() - 1 - i].to_bits());
    }
}

#[test]
fn the_swell_rises_into_the_onset_and_the_note_is_dry() {
    let src = note(48_000, 0);
    let s = Swell {
        beats: 2.0,
        size: 0.85,
        damping: 0.35,
        level_db: 0.0,
        with_note: true,
    };
    let [l, r] = swell(&[&src], SR, &s, BEAT);
    let pre = swell_frames(&s, BEAT);
    assert_eq!(pre, 48_000);
    assert_eq!(l.len(), pre + src.len());
    // The note itself: the window, dry, to the bit, from the onset.
    for i in 0..src.len() {
        assert_eq!(l[pre + i].to_bits(), src[i].to_bits(), "frame {i}");
        assert_eq!(r[pre + i].to_bits(), src[i].to_bits());
    }
    // The tail rises: its last tenth before the onset louder than its first.
    let q = pre / 10;
    let (a, b) = (rms(&l[q..2 * q]), rms(&l[pre - q..pre]));
    assert!(b > 3.0 * a && b > 1e-3, "rises: {a} → {b}");
    // Without the note: the swell alone, the same samples.
    let [l2, _] = swell(
        &[&src],
        SR,
        &Swell {
            with_note: false,
            ..s
        },
        BEAT,
    );
    assert_eq!(l2.len(), pre);
    assert!(l2.iter().zip(&l).all(|(x, y)| x.to_bits() == y.to_bits()));
}

#[test]
fn the_tape_stop_plays_the_window_then_falls_to_its_depth_within_a_cent() {
    let src = sine(440.0, 192_000);
    let t = TapeStop {
        beats: 2.0,
        depth: -12.0,
        tension: 0.0,
    };
    let len = 96_000;
    let [l, _] = tape_stop(&[&src], SR, &t, len, BEAT);
    let at = len - 48_000;
    // Before the stop: the window to the bit.
    for i in 0..at {
        assert_eq!(l[i].to_bits(), src[i].to_bits(), "frame {i}");
    }
    // At the stop (its last sample): an octave down, within a cent.
    let f = end_freq(&l[..len], 12);
    let cents = 1200.0 * math::log2(f / 220.0);
    assert!(cents.abs() < 1.0, "{f} Hz, {cents} cents");
    assert_eq!(l.len(), len, "the stop lands where set: the clip's end");
}

#[test]
fn the_stutter_repeats_the_slice_on_its_grid_gated() {
    let src = noise(48_000);
    let s = Stutter {
        start_beats: 1.0,
        steps: 4,
        gate: 0.5,
        level_from_db: 0.0,
    };
    let len = 96_000; // a bar at 120 BPM
    let [l, r] = stutter(&[&src], &s, len, BEAT);
    let grid = stutter_grid(&s, len, BEAT);
    assert_eq!(
        grid.iter().map(|g| g.2).collect::<Vec<_>>(),
        vec![24_000, 12_000, 6_000, 3_000],
        "quarter, eighth, sixteenth, thirty-second"
    );
    for (from, to, step) in grid {
        let sound = step / 2;
        let mut at = from;
        while at < to {
            for k in 0..step.min(to - at) {
                let want = if k < sound { src[k] } else { 0.0 };
                assert_eq!(l[at + k].to_bits(), want.to_bits(), "frame {}", at + k);
                assert_eq!(r[at + k].to_bits(), want.to_bits());
            }
            at += step;
        }
    }
}

#[test]
fn every_generator_is_deterministic() {
    let src = sine(261.6, 30_000);
    let a = swell(
        &[&src],
        SR,
        &Swell {
            beats: 1.0,
            size: 0.9,
            damping: 0.3,
            level_db: -3.0,
            with_note: true,
        },
        BEAT,
    );
    let b = swell(
        &[&src],
        SR,
        &Swell {
            beats: 1.0,
            size: 0.9,
            damping: 0.3,
            level_db: -3.0,
            with_note: true,
        },
        BEAT,
    );
    assert!(a[0]
        .iter()
        .zip(&b[0])
        .all(|(x, y)| x.to_bits() == y.to_bits()));
    let t = TapeStop {
        beats: 1.0,
        depth: -36.0,
        tension: 0.5,
    };
    let a = tape_stop(&[&src], SR, &t, 60_000, BEAT);
    let b = tape_stop(&[&src], SR, &t, 60_000, BEAT);
    assert!(a[0]
        .iter()
        .zip(&b[0])
        .all(|(x, y)| x.to_bits() == y.to_bits()));
    let s = Stutter {
        start_beats: 0.5,
        steps: 3,
        gate: 0.8,
        level_from_db: -6.0,
    };
    let a = stutter(&[&src], &s, 48_000, BEAT);
    let b = stutter(&[&src], &s, 48_000, BEAT);
    assert!(a[0]
        .iter()
        .zip(&b[0])
        .all(|(x, y)| x.to_bits() == y.to_bits()));
}

#[test]
fn a_tape_stop_of_no_beats_is_the_window_to_the_bit() {
    let src = noise(20_000);
    let [l, _] = tape_stop(
        &[&src],
        SR,
        &TapeStop {
            beats: 0.0,
            depth: -24.0,
            tension: 0.0,
        },
        20_000,
        BEAT,
    );
    assert!(l.iter().zip(&src).all(|(x, y)| x.to_bits() == y.to_bits()));
}
