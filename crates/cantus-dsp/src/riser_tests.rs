//! The riser held to its measurements (ADR 0180 §4), each estimator pinned first on a signal
//! whose answer is known (MODELLING M1).

use super::*;

const SR: f32 = 48_000.0;

fn sine(f: f64, n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| (0.5 * math::sin(std::f64::consts::TAU * f * i as f64 / f64::from(SR))) as f32)
        .collect()
}

/// The instantaneous frequency at the end of `x`: the upward zero crossings of its last
/// `cycles` periods, their cycle index fitted as a quadratic in time (the phase), its slope
/// at the last sample. Resolves a glide's frequency at a point, not over a window.
fn end_freq(x: &[f32], cycles: usize) -> f64 {
    let mut ts = Vec::new();
    for i in 1..x.len() {
        if x[i - 1] < 0.0 && x[i] >= 0.0 {
            let a = f64::from(x[i - 1]);
            let b = f64::from(x[i]);
            ts.push((i - 1) as f64 + a / (a - b));
        }
    }
    let ts = &ts[ts.len() - cycles..];
    let t_end = (x.len() - 1) as f64;
    // Least squares of k = c0 + c1 u + c2 u², u = t − t_end (seconds).
    let mut m = [[0.0f64; 3]; 3];
    let mut v = [0.0f64; 3];
    for (k, &t) in ts.iter().enumerate() {
        let u = (t - t_end) / f64::from(SR);
        let p = [1.0, u, u * u];
        for r in 0..3 {
            for c in 0..3 {
                m[r][c] += p[r] * p[c];
            }
            v[r] += p[r] * k as f64;
        }
    }
    // Solve 3×3 by Cramer.
    let det = |a: [[f64; 3]; 3]| {
        a[0][0] * (a[1][1] * a[2][2] - a[1][2] * a[2][1])
            - a[0][1] * (a[1][0] * a[2][2] - a[1][2] * a[2][0])
            + a[0][2] * (a[1][0] * a[2][1] - a[1][1] * a[2][0])
    };
    let d = det(m);
    let mut m1 = m;
    for r in 0..3 {
        m1[r][1] = v[r];
    }
    det(m1) / d
}

fn cents(a: f64, b: f64) -> f64 {
    1200.0 * math::log2(a / b)
}

/// The rms frequency from the first difference: `2 sin(π f / sr)` is a sine's ratio of
/// difference to signal rms. It rises with the spectral centroid.
fn rms_freq(x: &[f32]) -> f64 {
    let e: f64 = x.iter().map(|v| f64::from(*v) * f64::from(*v)).sum();
    let d: f64 = x
        .windows(2)
        .map(|w| f64::from(w[1] - w[0]) * f64::from(w[1] - w[0]))
        .sum();
    let ratio = (d / e.max(1e-30)).sqrt();
    math::asin((ratio / 2.0).min(1.0)) * f64::from(SR) / std::f64::consts::PI
}

#[test]
fn the_end_frequency_estimator_is_pinned_on_known_glides() {
    // Exponential glides 440 → 880 Hz over 2 s with the riser's own curves: the phase is
    // integrated exactly, so the frequency at the last sample is known.
    for tension in [0.0f32, 0.6, 1.0] {
        let n = 96_000usize;
        let mut ph = 0.0f64;
        let mut x = Vec::with_capacity(n);
        let mut last = 0.0;
        for i in 0..n {
            let c = curve(i as f64 / (n - 1) as f64, tension);
            let f = 440.0 * math::exp2(c);
            x.push((0.5 * math::sin(std::f64::consts::TAU * ph)) as f32);
            ph += f / f64::from(SR);
            last = f;
        }
        let got = end_freq(&x, 12);
        assert!(
            cents(got, last).abs() < 0.1,
            "tension {tension}: {got} vs {last}"
        );
    }
}

#[test]
fn the_rms_frequency_is_pinned_on_sines() {
    for f in [200.0, 1_000.0, 5_000.0] {
        let got = rms_freq(&sine(f, 48_000));
        assert!((got / f - 1.0).abs() < 0.002, "{f}: {got}");
    }
}

#[test]
fn the_pitch_at_the_end_is_within_a_cent_of_its_setting() {
    // Four seconds: longer than any of these reads, so no loop's wrap is measured (the
    // loop is held apart, below).
    let src = sine(440.0, 192_000);
    for (st, tension, fall) in [
        (12.0f32, 0.6f32, false),
        (7.0, 0.0, false),
        (12.0, 0.3, true),
    ] {
        let r = Riser {
            semitones: st,
            tension,
            fall,
            ..Riser::null()
        };
        let len = 96_000;
        let [l, _] = render(&[&src], SR, &r, len, 24_000.0);
        let ramp = (CUT_RAMP_S * f64::from(SR)).round() as usize;
        let body = &l[..len - ramp - 1];
        let want = 440.0 * math::exp2(f64::from(if fall { -st } else { st }) / 12.0);
        let got = end_freq(body, 12);
        assert!(
            cents(got, want).abs() < 1.0,
            "{st} st, fall {fall}: {got} vs {want}"
        );
    }
}

#[test]
fn the_silence_before_the_cut_is_zero_to_the_bit() {
    let src = sine(330.0, 30_000);
    let r = Riser {
        semitones: 12.0,
        reverb: 0.5,
        delay: 0.3,
        width: 1.5,
        level_from_db: -12.0,
        filter_from_hz: 300.0,
        silence_beats: 1.0,
        ..Riser::null()
    };
    let len = 96_000;
    let beat = 24_000.0;
    let [l, rr] = render(&[&src], SR, &r, len, beat);
    let quiet = len - beat as usize;
    assert!(l[quiet..]
        .iter()
        .chain(&rr[quiet..])
        .all(|v| v.to_bits() == 0));
    assert!(l[quiet - 2_000..quiet - 100].iter().any(|v| v.abs() > 1e-3));
}

#[test]
fn the_null_is_the_source_to_the_bit_but_for_the_cut() {
    let src: Vec<f32> = (0..50_000)
        .map(|i| ((i * 7919) % 2001) as f32 / 2000.0 - 0.5)
        .collect();
    let len = 40_000;
    let [l, r] = render(&[&src], SR, &Riser::null(), len, 24_000.0);
    let ramp = (CUT_RAMP_S * f64::from(SR)).round() as usize;
    for t in 0..len - ramp {
        assert_eq!(l[t].to_bits(), src[t].to_bits(), "frame {t}");
        assert_eq!(r[t].to_bits(), src[t].to_bits(), "frame {t}");
    }
    for k in 0..ramp {
        let t = len - ramp + k;
        let g = (ramp - k) as f32 / (ramp + 1) as f32;
        assert_eq!(l[t].to_bits(), (src[t] * g).to_bits());
    }
}

#[test]
fn the_filter_opens_and_a_fall_closes_it() {
    let mut seed = 22_222u32;
    let noise: Vec<f32> = (0..96_000)
        .map(|_| {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed as f32 / u32::MAX as f32) * 2.0 - 1.0
        })
        .collect();
    let r = Riser {
        filter_from_hz: 250.0,
        ..Riser::null()
    };
    let len = 96_000;
    let [l, _] = render(&[&noise], SR, &r, len, 24_000.0);
    let q = len / 4;
    let (a, b) = (rms_freq(&l[..q]), rms_freq(&l[len - 2 * q..len - q]));
    assert!(b > 4.0 * a, "opens: {a} → {b}");
    let f = Riser { fall: true, ..r };
    let [l, _] = render(&[&noise], SR, &f, len, 24_000.0);
    let (a, b) = (rms_freq(&l[..q]), rms_freq(&l[len - 2 * q..len - q]));
    assert!(a > 4.0 * b, "closes: {a} → {b}");
}

#[test]
fn the_space_and_the_level_grow_with_the_curve() {
    let src = sine(500.0, 12_000);
    let r = Riser {
        level_from_db: -12.0,
        reverb: 0.4,
        delay: 0.25,
        ..Riser::null()
    };
    let len = 96_000;
    let [l, _] = render(&[&src], SR, &r, len, 24_000.0);
    let rms = |x: &[f32]| (x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32).sqrt();
    assert!(rms(&l[len - 12_000..len - 2_000]) > 2.5 * rms(&l[2_000..12_000]));
}

#[test]
fn a_render_is_deterministic() {
    let src = sine(261.6, 20_000);
    let r = Riser {
        semitones: 12.0,
        tension: 0.6,
        filter_from_hz: 250.0,
        resonance: 0.15,
        reverb: 0.4,
        delay: 0.25,
        width: 1.5,
        level_from_db: -12.0,
        ..Riser::null()
    };
    let a = render(&[&src, &src], SR, &r, 48_000, 24_000.0);
    let b = render(&[&src, &src], SR, &r, 48_000, 24_000.0);
    assert!(a[0]
        .iter()
        .zip(&b[0])
        .all(|(x, y)| x.to_bits() == y.to_bits()));
}

#[test]
fn a_looped_window_has_no_step_at_its_wraps() {
    let src = sine(100.0, 4_800); // ten periods: the wrap is in phase
    let out = looped(&src, 20_000, SR);
    assert_eq!(out.len(), 20_000);
    let step = out
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0f32, f32::max);
    let own = src
        .windows(2)
        .map(|w| (w[1] - w[0]).abs())
        .fold(0.0f32, f32::max);
    assert!(step <= own * 1.05, "{step} vs {own}");
    // Long enough: the window itself.
    assert_eq!(looped(&src, 100, SR), src);
}

#[test]
fn the_voice_mode_rises_too() {
    let src = sine(220.0, 48_000);
    let r = Riser {
        semitones: 7.0,
        voice: Voice::Formants,
        ..Riser::null()
    };
    let len = 72_000;
    let [l, _] = render(&[&src], SR, &r, len, 24_000.0);
    // `measured_f0` reads the mean over its window's last three quarters: the glide there
    // is centred 2 312 frames before the end, x = 0.968 of the rise.
    let x = 1.0 - 2_312.0 / (len - 1) as f64;
    let want = 220.0 * math::exp2(7.0 * x / 12.0);
    let got = crate::pitch::testkit::measured_f0(&l[len - 6_000..len - 100], SR, want as f32);
    assert!(cents(f64::from(got), want).abs() < 10.0, "{got} vs {want}");
}
