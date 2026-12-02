//! What the plate's resonator must be (round 43/44). The mode set is held by
//! `pulsus_struck_plate_tests.rs`; these hold the thing that plays it.
//!
//! Three of them are the delivery's real gates. **The closed form**: a struck mode is
//! `g a^n sin(n theta)`, computed here in f64 from the same pole, so the recurrence is checked
//! against arithmetic it does not share rather than against itself. **The lane**: the design
//! writes the force into the real part and this measures what that costs, which is how the
//! correction in the module header was reached. **The rate**: the same mode set at
//! 44.1/48/96/192 kHz sounds the same frequency, which is the assertion that stops anyone
//! going back to Verlet (+88.5 cents at 16 kHz at OS 2).
//!
//! Every estimator here is pinned on a signal whose answer is known before it is believed
//! (`the_crossing_estimator_is_pinned_before_it_is_believed`,
//! `the_decay_estimator_is_pinned_before_it_is_believed`) — round 43 spent a day on an
//! Exemplar bug that a measurement believed too early had made worse.

use super::super::ride_data::RIDE_TOP;
use super::super::{ladder, Line, Mode, RIDE};
use super::{Bank, LET_GO, RADIUS_MAX};
use crate::math;

const RATES: [f64; 4] = [44_100.0, 48_000.0, 96_000.0, 192_000.0];
const SR: f64 = 48_000.0;

/// One mode, read in the main lane alone, driven by a unit force.
fn one(hz: f64, t60: f64, rate: f64) -> Bank {
    let m = [Mode {
        hz: hz as f32,
        sigma: (6.9078 / t60) as f32,
        pair: u32::MAX,
        near_db: f32::NAN,
        side_db: f32::NAN,
    }];
    let mut b = Bank::new(&m, rate);
    b.set_lane(0, 1.0, 0.0);
    b.set_drive(0, 1.0);
    b
}

/// A whole plate, every mode read in both lanes with a weight that depends only on which mode
/// it is (the real weights are the zone shapes, which are a later delivery; what these tests
/// need is that the lanes differ and that nothing is uniform).
fn plate(fmax: f64, rate: f64) -> Bank {
    let modes = ladder(&RIDE, fmax);
    let mut b = Bank::new(&modes, rate);
    for i in 0..b.built() {
        let (hz, _) = b.built_at(i);
        b.set_lane(i, 1.0 / (1.0 + hz / 2_000.0), 0.4 / (1.0 + hz / 500.0));
        b.set_drive(i, 1.0 + (i % 7) as f32 * 0.1);
    }
    b
}

/// A plate of modes that die quickly (2-11.5 kHz, T60 0.16-0.30 s), so a test can watch the
/// cull reach them. On the ride's own set nothing is culled in the first seconds and that is
/// right: its low end rings 15 s and the cull waits for 220 dB.
fn quick(rate: f64) -> Bank {
    let modes: Vec<Mode> = (0..96)
        .map(|i| Mode {
            hz: 2_000.0 + 100.0 * i as f32,
            sigma: 6.9078 / (0.30 - 0.001_5 * i as f32),
            pair: u32::MAX,
            near_db: f32::NAN,
            side_db: f32::NAN,
        })
        .collect();
    let mut b = Bank::new(&modes, rate);
    for i in 0..b.built() {
        b.set_lane(i, 1.0 / (1.0 + i as f32 * 0.01), 0.3);
        b.set_drive(i, 1.0 + (i % 5) as f32 * 0.1);
    }
    b
}

/// A unit force on the first sample, then nothing: the bank's impulse response, main lane.
fn hit(b: &mut Bank, n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| b.step(if i == 0 { 1.0 } else { 0.0 }).0)
        .collect()
}

/// The frequency a rendered signal really carries, from its own zero crossings: each crossing
/// linearly interpolated, then the crossing number regressed on its time. Nothing is windowed
/// and no spectrum is involved, so it shares no arithmetic with the recurrence it measures.
fn freq_of(x: &[f32], rate: f64) -> f64 {
    let mut t: Vec<f64> = Vec::new();
    for i in 1..x.len() {
        let (a, b) = (x[i - 1] as f64, x[i] as f64);
        if (a <= 0.0 && b > 0.0) || (a >= 0.0 && b < 0.0) {
            t.push(i as f64 - 1.0 + a / (a - b));
        }
    }
    if t.len() < 8 {
        return f64::NAN;
    }
    // k = 0, 1, 2 ... one half period apart. The slope of t against k is that half period.
    let n = t.len() as f64;
    let (kbar, tbar) = ((n - 1.0) * 0.5, t.iter().sum::<f64>() / n);
    let mut num = 0.0;
    let mut den = 0.0;
    for (k, tk) in t.iter().enumerate() {
        let dk = k as f64 - kbar;
        num += dk * (tk - tbar);
        den += dk * dk;
    }
    rate / (2.0 * num / den)
}

/// The T60 a rendered signal really carries: the log of its block RMS regressed on time over
/// the stretch from 3 dB under its peak to 45 dB under. RMS averages the phase away, so a
/// mode with three samples a period measures as cleanly as one with thirty.
fn t60_of(x: &[f32], rate: f64, hz: f64) -> f64 {
    let m = ((8.0 * rate / hz) as usize).max(64);
    let mut pts: Vec<(f64, f64)> = Vec::new();
    for (b, block) in x.chunks(m).enumerate() {
        let e = block.iter().map(|v| *v as f64 * *v as f64).sum::<f64>() / block.len() as f64;
        if e > 0.0 {
            pts.push(((b as f64 + 0.5) * m as f64 / rate, 0.5 * math::ln(e)));
        }
    }
    let top = pts.iter().map(|p| p.1).fold(f64::MIN, f64::max);
    // 3 dB and 45 dB under the peak, in the natural log the regression works in.
    let keep: Vec<(f64, f64)> = pts
        .into_iter()
        .filter(|p| p.1 < top - 0.345 && p.1 > top - 5.181)
        .collect();
    if keep.len() < 4 {
        return f64::NAN;
    }
    let n = keep.len() as f64;
    let xbar = keep.iter().map(|p| p.0).sum::<f64>() / n;
    let ybar = keep.iter().map(|p| p.1).sum::<f64>() / n;
    let mut num = 0.0;
    let mut den = 0.0;
    for (t, y) in &keep {
        num += (t - xbar) * (y - ybar);
        den += (t - xbar) * (t - xbar);
    }
    // sigma is the amplitude rate; T60 = 6.9078 / sigma, the whole crate's convention.
    6.9078 / (-num / den)
}

fn cents(a: f64, b: f64) -> f64 {
    1200.0 * math::log2(a / b)
}

/// **The instrument, before anything is measured with it.** A decaying sinusoid whose
/// frequency is known exactly, generated in f64 and rounded to f32 the way a render is: the
/// crossing estimator has to find it. Five frequencies (including 16 kHz at 44.1 kHz, where
/// there are 2.76 samples a period — the hardest case any of these tests will put to it) and
/// three decays.
#[test]
fn the_crossing_estimator_is_pinned_before_it_is_believed() {
    let mut worst: f64 = 0.0;
    for rate in RATES {
        for hz in [100.0, 1_000.0, 7_000.0, 16_000.0] {
            if hz > 0.45 * rate {
                continue;
            }
            for t60 in [0.5, 3.0, 14.0] {
                let sigma = 6.9078 / t60;
                let w0 = std::f64::consts::TAU * hz;
                let wd = (w0 * w0 - sigma * sigma).sqrt();
                let n = (0.4 * rate) as usize;
                let x: Vec<f32> = (0..n)
                    .map(|i| {
                        let t = i as f64 / rate;
                        (math::exp(-sigma * t) * math::sin(wd * t)) as f32
                    })
                    .collect();
                let got = freq_of(&x, rate);
                let want = wd / std::f64::consts::TAU;
                let err = cents(got, want).abs();
                worst = worst.max(err);
                assert!(
                    err < 0.01,
                    "the estimator is {err:.4} cents out on a signal it was given: \
                     {hz} Hz, T60 {t60} s, at {rate} Hz"
                );
            }
        }
    }
    println!("crossing estimator: worst {worst:.5} cents over 36 known signals");
}

/// The same for the decay, on the pairs it will actually be asked about: the ride's own law at
/// six frequencies, plus a crash's 5 s at 400 Hz and a hat's 0.3 s at 8 kHz. All of them hold
/// hundreds of periods inside one T60, which is the condition a block-RMS fit needs — a
/// hundred-hertz mode that died in 0.3 s would defeat it, and no plate has one.
#[test]
fn the_decay_estimator_is_pinned_before_it_is_believed() {
    let mut worst: f64 = 0.0;
    let mut pairs: Vec<(f64, f64)> = [100.0, 250.0, 630.0, 1_600.0, 4_000.0, 12_500.0]
        .iter()
        .map(|hz| (*hz, RIDE.t60(*hz)))
        .collect();
    pairs.push((400.0, 5.0));
    pairs.push((8_000.0, 0.3));
    for (hz, t60) in pairs {
        let sigma = 6.9078 / t60;
        let w0 = std::f64::consts::TAU * hz;
        let wd = (w0 * w0 - sigma * sigma).sqrt();
        let n = (1.3 * t60 * SR) as usize;
        let x: Vec<f32> = (0..n)
            .map(|i| {
                let t = i as f64 / SR;
                (math::exp(-sigma * t) * math::sin(wd * t)) as f32
            })
            .collect();
        let got = t60_of(&x, SR, hz);
        let err = (got / t60 - 1.0).abs();
        worst = worst.max(err);
        assert!(
            err < 0.005,
            "the decay estimator reads {got:.4} s for {t60:.3} s at {hz} Hz"
        );
    }
    println!(
        "decay estimator: worst {:.3} % over 8 known signals",
        worst * 100.0
    );
}

/// **The one that matters.** A struck mode is `g a^n sin(n theta)`. The reference is that
/// closed form, in f64, from the **same f32 pole** the bank steps — so what is compared is the
/// recurrence against arithmetic it does not share. The window is the first 2 000 samples: past
/// that the f32 pole's own angle error walks the phase apart, and how far is T-17's business,
/// not this test's.
#[test]
fn a_struck_mode_is_the_closed_form() {
    let mut worst: f64 = 0.0;
    for rate in RATES {
        for hz in [79.19, 440.0, 3_000.0, 11_200.0] {
            for t60 in [0.98, 13.9] {
                let mut b = one(hz, t60, rate);
                let (pr, pi) = b.pole_at(0);
                let x = hit(&mut b, 2_000);
                // The closed form, with no recurrence anywhere in it: the pole's own
                // radius and angle, and `g a^n sin(n theta)` evaluated term by term in f64.
                let (prd, pid) = (pr as f64, pi as f64);
                let a = (prd * prd + pid * pid).sqrt();
                let th = math::atan2(pid, prd);
                let sigma = 6.9078 / t60;
                let w0 = std::f64::consts::TAU * hz;
                let wd = (w0 * w0 - sigma * sigma).sqrt();
                let g = 1.0 / (wd * rate);
                let want: Vec<f64> = (0..x.len())
                    .map(|n| {
                        let n = n as f64;
                        g * math::exp(n * math::ln(a)) * math::sin(n * th)
                    })
                    .collect();
                let peak = want.iter().fold(0.0f64, |m, v| m.max(v.abs()));
                let err = x
                    .iter()
                    .zip(&want)
                    .fold(0.0f64, |m, (a, w)| m.max((*a as f64 - w).abs()))
                    / peak;
                worst = worst.max(err);
                assert!(
                    err < 2.0e-5,
                    "the recurrence is {err:.2e} of peak away from its own closed form: \
                     {hz} Hz, T60 {t60} s, at {rate} Hz"
                );
            }
        }
    }
    println!("closed form: worst {worst:.2e} of peak over 32 modes, f32 state and pole");
}

/// **The lane, measured.** DESIGN section 1.2 writes the force into the real part. Against the
/// continuous mode's own impulse response — `(1/fs) e^{-sigma t} sin(omega_d t)/omega_d`, which
/// is what "impulse-invariant" means and owes nothing to either recurrence — the imaginary lane
/// is the answer and the real lane is a different sound: it answers an impulse with a cosine,
/// so every mode starts at **full amplitude on the first sample** instead of rising from zero
/// over its own first quarter period.
///
/// This is the measurement behind the correction in the module header. It also prices the
/// consequence on a whole plate: the real lane's first sample is the sum of every mode's input
/// weight at once, which this prints in dB over the plate's own peak.
#[test]
fn the_force_lane_is_the_impulse_invariant_one() {
    let mut worst_right: f64 = 0.0;
    let mut least_wrong: f64 = f64::MAX;
    for hz in [79.19, 220.0, 440.0, 1_000.0, 3_000.0, 11_200.0] {
        let mut b = one(hz, 6.0, SR);
        let (pr, pi) = b.pole_at(0);
        let (hzf, sigf) = b.built_at(0);
        let w0 = std::f64::consts::TAU * hzf as f64;
        let sigma = sigf as f64;
        let wd = (w0 * w0 - sigma * sigma).sqrt();
        let g = 1.0 / (wd * SR);
        // The continuous mode, sampled. No recurrence of any kind.
        let n = 400;
        let want: Vec<f64> = (0..n)
            .map(|i| {
                let t = i as f64 / SR;
                math::exp(-sigma * t) * math::sin(wd * t) / (wd * SR)
            })
            .collect();
        let peak = want.iter().fold(0.0f64, |m, v| m.max(v.abs()));
        // What the bank does.
        let got = hit(&mut b, n);
        let right = got
            .iter()
            .zip(&want)
            .fold(0.0f64, |m, (a, w)| m.max((*a as f64 - w).abs()))
            / peak;
        // What the design's line does: the same pole, the same g, fed into the real part.
        let (mut zr, mut zi) = (0.0f64, 0.0f64);
        let mut wrong = 0.0f64;
        for (i, w) in want.iter().enumerate() {
            let f = if i == 0 { 1.0 } else { 0.0 };
            let next = pr as f64 * zr - pi as f64 * zi + g * f;
            zi = pi as f64 * zr + pr as f64 * zi;
            zr = next;
            wrong = wrong.max((zr - w).abs());
        }
        let wrong = wrong / peak;
        worst_right = worst_right.max(right);
        least_wrong = least_wrong.min(wrong);
        println!(
            "{hz:>8.0} Hz: imaginary lane {right:.2e} of peak, real lane {wrong:.3} \
             ({:+.1} dB)",
            20.0 * math::log10(wrong.max(1e-30))
        );
    }
    assert!(
        worst_right < 5.0e-5,
        "the imaginary lane is {worst_right:.2e} of peak away from the continuous mode"
    );
    assert!(
        least_wrong > 0.5,
        "the real lane is only {least_wrong:.3} of peak away, so this test is not separating \
         the two conventions and the header's claim is unsupported"
    );
    // And what it would do to a plate: the first sample of force lands on every mode at once.
    let mut p = plate(2_000.0, SR);
    let step: f64 = (0..p.built())
        .map(|i| p.lane_at(i).0 as f64 * p.g_at(i) as f64)
        .sum();
    let x = hit(&mut p, 24_000);
    let top = x.iter().fold(0.0f32, |m, v| m.max(v.abs())) as f64;
    println!(
        "a {} mode plate: the real lane's first sample is {:+.1} dB over the whole plate's peak",
        p.built(),
        20.0 * math::log10(step.abs() / top)
    );
    assert!(
        step.abs() > top,
        "the real lane's step ({step:.3e}) is not even over the plate's peak ({top:.3e}): \
         the consequence this reports is not there"
    );
}

/// Nothing in, nothing out — to the bit, with the whole plate built and both lanes on.
#[test]
fn no_force_touches_no_sample() {
    let mut b = plate(2_000.0, SR);
    for _ in 0..4_800 {
        let (m, s) = b.step(0.0);
        assert_eq!((m, s), (0.0, 0.0), "a plate at rest made a sample");
    }
    // And a plate whose strike puts nothing in is the same plate at rest.
    for i in 0..b.built() {
        b.set_drive(i, 0.0);
    }
    b.rest();
    for i in 0..4_800 {
        let (m, s) = b.step(if i < 8 { 100.0 } else { 0.0 });
        assert_eq!(
            (m, s),
            (0.0, 0.0),
            "a force with no drive behind it made a sample"
        );
    }
}

/// How it was chunked cannot change one bit: the cull is looked at on the absolute sample
/// count, so a block boundary is not an event.
#[test]
fn block_size_does_not_change_one_bit() {
    let force: Vec<f32> = (0..8_000)
        .map(|i| {
            if i < 12 {
                80.0 * (1.0 - i as f32 / 12.0)
            } else {
                0.0
            }
        })
        .collect();
    let mut b = plate(2_000.0, SR);
    let want = render(&mut b, &force, force.len());
    assert!(
        want.iter().any(|v| *v != 0.0),
        "the reference render is silent"
    );
    for block in [1usize, 7, 64, 480, 4_096] {
        let got = render(&mut b, &force, block);
        assert_eq!(got, want, "a block of {block} renders different bits");
    }
}

/// T-9: `voice(1, 1)` gives the stored poles back bit for bit, which is what makes the splash a
/// retuned crash for nothing.
#[test]
fn voice_at_one_gives_the_stored_poles_back_bit_for_bit() {
    for rate in RATES {
        let mut b = plate(16_000.0, rate);
        let before: Vec<(f32, f32)> = (0..b.built()).map(|i| b.pole_at(i)).collect();
        b.voice(2.0, 0.5);
        assert!(
            (0..b.built()).any(|i| b.pole_at(i) != before[i]),
            "voice(2, 0.5) moved nothing, so coming back proves nothing"
        );
        b.voice(1.0, 1.0);
        for (i, want) in before.iter().enumerate() {
            assert_eq!(
                b.pole_at(i),
                *want,
                "mode {i} came back with a different pole"
            );
        }
    }
}

/// T-17: the same mode set at 44.1 / 48 / 96 / 192 kHz sounds **the same frequency**. This is
/// the assertion that stops anyone going back to Verlet, which is +88.5 cents sharp at 16 kHz
/// at OS 2 and unstable at OS 1.
#[test]
fn every_rate_sounds_the_same_frequency() {
    let mut worst = (0.0f64, 0.0f64, 0.0f64);
    for hz in [79.19, 440.0, 3_000.0, 11_200.0, 16_000.0] {
        for rate in RATES {
            let mut b = one(hz, 6.0, rate);
            let (hzf, sigf) = b.built_at(0);
            let w0 = std::f64::consts::TAU * hzf as f64;
            let wd = (w0 * w0 - sigf as f64 * sigf as f64).sqrt() / std::f64::consts::TAU;
            let x = hit(&mut b, (0.5 * rate) as usize);
            let err = cents(freq_of(&x, rate), wd);
            if err.abs() > worst.0.abs() {
                worst = (err, hz, rate);
            }
            assert!(
                err.abs() < 0.1,
                "{hz} Hz at {rate} Hz sounds {err:+.4} cents off what it was built as"
            );
        }
    }
    println!(
        "rates: worst {:+.5} cents ({:.0} Hz at {:.0} Hz), against the 0.1 cent bar",
        worst.0, worst.1, worst.2
    );
}

/// T-18, the f32-pole test: the rendered T60 within **2 %** of the one specified, a mode a
/// third octave across the band. The pole's radius is rounded once into f32, which over a 13 s
/// ride drifts the decay about 0.33 dB — 0.55 % of T60, and this measures whether that is all
/// of it.
#[test]
fn the_rendered_decay_is_the_decay_it_was_given() {
    let mut worst = (0.0f64, 0.0f64);
    let mut hz = 100.0;
    while hz < 13_000.0 {
        let t60 = RIDE.t60(hz);
        let mut b = one(hz, t60, SR);
        let x = hit(&mut b, (1.3 * t60 * SR) as usize);
        let got = t60_of(&x, SR, hz);
        let err = got / t60 - 1.0;
        if err.abs() > worst.0.abs() {
            worst = (err, hz);
        }
        assert!(
            err.abs() < 0.02,
            "{hz:.0} Hz was built for {t60:.3} s and rings {got:.3} s ({:+.2} %)",
            err * 100.0
        );
        hz *= math::cbrt(2.0f64);
    }
    println!(
        "decay: worst {:+.2} % at {:.0} Hz, against the 2 % bar",
        worst.0 * 100.0,
        worst.1
    );
}

/// A rate carries the modes it can carry, and the ones it cannot are **left out** rather than
/// folded back down the band. The set is built to 30 kHz on purpose, so 44.1 kHz has to drop
/// about a fifth of it.
#[test]
fn a_rate_that_cannot_carry_a_mode_leaves_it_out() {
    let modes = ladder(&RIDE, 30_000.0);
    for rate in RATES {
        let b = Bank::new(&modes, rate);
        let kept: Vec<f32> = (0..b.built()).map(|i| b.built_at(i).0).collect();
        for hz in &kept {
            assert!(
                (*hz as f64) < 0.4995 * rate,
                "{hz} Hz is in the {rate} Hz bank, which cannot carry it"
            );
        }
        for m in &modes {
            if (m.hz as f64) < 0.499 * rate {
                assert!(
                    kept.contains(&m.hz),
                    "{} Hz is inside {rate} Hz and was dropped anyway",
                    m.hz
                );
            }
        }
        println!("{rate:>7.0} Hz: {} of {} modes", b.built(), modes.len());
    }
    let low = Bank::new(&modes, RATES[0]).built();
    let high = Bank::new(&modes, RATES[3]).built();
    assert!(
        low < high,
        "44.1 kHz kept as many modes as 192 kHz: nothing was dropped"
    );
    assert_eq!(high, modes.len(), "192 kHz dropped a mode it can carry");
}

/// A `ratio` that carries a mode past Nyquist **silences** it — and empties whatever it was
/// holding, so it leaves no tail at its old frequency.
#[test]
fn a_ratio_past_nyquist_silences_a_mode_instead_of_aliasing_it() {
    let mut b = one(11_200.0, 6.0, SR);
    let x = hit(&mut b, 480);
    assert!(
        x.iter().any(|v| *v != 0.0),
        "the mode is silent before the ratio moves it"
    );
    b.voice(4.0, 1.0);
    assert_eq!(
        b.pole_at(0),
        (0.0, 0.0),
        "44.8 kHz at 48 kHz is still being stepped"
    );
    // Two steps: the first empties the state through the pole at the origin, then nothing.
    b.step(0.0);
    for _ in 0..480 {
        assert_eq!(
            b.step(0.0),
            (0.0, 0.0),
            "a silenced mode is still making samples"
        );
    }
    // And it comes back, exactly as it was, when the ratio does.
    b.voice(1.0, 1.0);
    b.rest();
    assert_eq!(hit(&mut b, 480), x, "the mode came back different");
}

/// Render `force` in blocks of `block`, from rest, both lanes mixed so neither can hide.
fn render(b: &mut Bank, force: &[f32], block: usize) -> Vec<f32> {
    b.rest();
    let mut out = Vec::with_capacity(force.len());
    let mut i = 0;
    while i < force.len() {
        let n = block.min(force.len() - i);
        for k in 0..n {
            let (m, s) = b.step(force[i + k]);
            out.push(m + 0.25 * s);
        }
        i += n;
    }
    out
}

/// **What the cull costs, measured** — not taken from its own bound. The same plate rendered
/// with the cull and without it, and the difference against the peak. The bound is
/// `all x LET_GO`; what matters is the number.
#[test]
fn the_cull_cannot_be_heard() {
    let force: Vec<f32> = (0..72_000)
        .map(|i| {
            if i < 12 {
                80.0 * (1.0 - i as f32 / 12.0)
            } else {
                0.0
            }
        })
        .collect();
    let mut b = quick(SR);
    b.set_cull(false);
    let want = render(&mut b, &force, 480);
    let whole = b.live();
    b.set_cull(true);
    let got = render(&mut b, &force, 480);
    let peak = want.iter().fold(0.0f32, |m, v| m.max(v.abs())) as f64;
    let err = got
        .iter()
        .zip(&want)
        .fold(0.0f64, |m, (a, w)| m.max((*a as f64 - *w as f64).abs()))
        / peak;
    println!(
        "cull: {} of {whole} modes left live after 1.5 s, worst sample {err:.2e} of peak \
         ({:.0} dB under); the bound is {:.2e}",
        b.live(),
        -20.0 * math::log10(err.max(1e-30)),
        whole as f64 * LET_GO as f64
    );
    assert!(
        err < 1.0e-7,
        "the cull moved a sample by {err:.2e} of the peak"
    );
    assert!(
        b.live() < whole,
        "the cull never reached a mode, so this test measured nothing"
    );
}

/// T-21: once nothing drives it, the plate's net modal energy **never rises**. Every mode's own
/// `|z|` is multiplied by `|p| < 1` each step, so the only thing that could raise the sum is f32
/// arithmetic adding energy — which is what a resonator sitting a hair outside the unit circle
/// does, and what the radius ceiling is there to stop.
///
/// Two runs: the whole plate for 2 s, and its five longest modes for **60 s**, which is past
/// anything a cymbal does and far enough for a drift of 6e-8 a step to show.
#[test]
fn nothing_grows_however_long_it_rings() {
    let mut b = plate(2_000.0, SR);
    for i in 0..12 {
        b.step(80.0 * (1.0 - i as f32 / 12.0));
    }
    let mut last = b.energy();
    for k in 0..48_000u32 {
        b.step(0.0);
        if k.is_multiple_of(64) {
            let now = b.energy();
            assert!(
                now <= last,
                "the plate gained energy at sample {k}: {last:.6e} -> {now:.6e}"
            );
            last = now;
        }
    }
    let lows = ladder(&RIDE, 160.0);
    let mut b = Bank::new(&lows, SR);
    for i in 0..b.built() {
        b.set_drive(i, 1.0);
    }
    b.step(80.0);
    let mut last = b.energy();
    for k in 0..(60 * SR as u32) {
        b.step(0.0);
        if k.is_multiple_of(64) {
            let now = b.energy();
            assert!(
                now <= last,
                "the ride's lows gained energy at {:.2} s: {last:.6e} -> {now:.6e}",
                k as f64 / SR
            );
            last = now;
        }
    }
    println!(
        "60 s of the ride's {} lows: energy monotone throughout",
        b.built()
    );
}

/// The radius ceiling is a guard and not a parameter: no mode of a real plate reaches it at any
/// rate. If this ever fires, a spec has asked for a decay the f32 pole cannot hold and the
/// rendered T60 will be shorter than it was given.
#[test]
fn no_mode_of_the_ride_is_clamped() {
    let modes = ladder(&RIDE, 16_000.0);
    let mut closest = 0.0f64;
    for rate in RATES {
        let b = Bank::new(&modes, rate);
        for i in 0..b.built() {
            let (pr, pi) = b.pole_at(i);
            let (_, sig) = b.built_at(i);
            let got = (pr as f64 * pr as f64 + pi as f64 * pi as f64).sqrt();
            let want = math::exp(-(sig as f64) / rate);
            closest = closest.max(got);
            assert!(
                (got / want - 1.0).abs() < 1.0e-6,
                "mode {i} at {rate} Hz has radius {got} where its decay asks {want}"
            );
        }
    }
    assert!(
        closest < RADIUS_MAX,
        "a mode's radius reached the ceiling: {closest:.9} against {RADIUS_MAX:.9}"
    );
    println!(
        "the largest radius in the kit is {closest:.9}, the ceiling {RADIUS_MAX:.9}          (a factor {:.1} inside it)",
        (1.0 - closest) / (1.0 - RADIUS_MAX)
    );
}

/// A plate that has stopped is the plate it was: render, stop, render again, the same bits.
#[test]
fn rest_puts_it_back_where_new_did() {
    let force: Vec<f32> = (0..24_000)
        .map(|i| {
            if i < 12 {
                80.0 * (1.0 - i as f32 / 12.0)
            } else {
                0.0
            }
        })
        .collect();
    let mut b = plate(2_000.0, SR);
    let first = render(&mut b, &force, 128);
    let again = render(&mut b, &force, 128);
    assert_eq!(first, again, "the second stroke from rest is not the first");
}

/// The poles, pinned. A change to how a mode becomes a pole has to be **meant**: it moves this
/// number, and a `DSP_VERSION` row with the measured size of the change goes with it.
#[test]
fn the_poles_are_pinned() {
    let modes = ladder(&RIDE, 16_000.0);
    let b = Bank::new(&modes, SR);
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for i in 0..b.built() {
        let (pr, pi) = b.pole_at(i);
        for by in pr
            .to_bits()
            .to_le_bytes()
            .iter()
            .chain(&pi.to_bits().to_le_bytes())
        {
            h ^= *by as u64;
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    }
    println!(
        "the ride at 48 kHz: {} poles, fingerprint {h:#018x}",
        b.built()
    );
    assert_eq!(b.built(), 1_419, "the ride's mode count moved");
    assert_eq!(h, 0x9143_a1cf_6fb1_0b1c, "the ride's poles at 48 kHz moved");
}

/// A struck plate falls silent, and the cull gets all the way there.
#[test]
fn a_struck_plate_falls_silent() {
    let mut b = quick(SR);
    let whole = b.built();
    for i in 0..12 {
        b.step(80.0 * (1.0 - i as f32 / 12.0));
    }
    // Past 3.67 T60, which is the 220 dB the cull waits for.
    for _ in 0..(1.5 * SR) as usize {
        b.step(0.0);
    }
    println!(
        "after 1.5 s: {} of {whole} modes live, loudest {:.2e}",
        b.live(),
        b.loudest()
    );
    assert_eq!(
        b.live(),
        0,
        "{} of {whole} modes are still being stepped",
        b.live()
    );
    // And a strike brings the whole plate back.
    b.wake();
    assert_eq!(b.live(), whole, "a struck plate is not a whole plate again");
}

/// Half-octave bins of the levels one microphone measured for the identified lines, each bin's
/// **median**, read on log frequency between bin centres.
///
/// Every bin that holds a line counts, including the ones that hold only one. Requiring two was
/// tried and it threw away the whole low end — the lines under 300 Hz come one to a bin — so
/// the curve began at 300 Hz, which is the ride's **loudest** region, and every mode under
/// 300 Hz was then handed that level: the 79 Hz mode came out 40 dB over the line measured for
/// it. A median of one line is that line, which is still the only thing measured about its
/// band.
fn band_curve(pick: fn(&Line) -> f32, top: fn(&(f64, f32, f32)) -> f32) -> Vec<(f64, f64)> {
    let mut bins: Vec<(i64, Vec<f64>, Vec<f64>)> = Vec::new();
    for l in RIDE.lines {
        let v = pick(l);
        if !v.is_finite() {
            continue;
        }
        let b = (math::log2(l.hz / 63.0) * 2.0).floor() as i64;
        match bins.iter_mut().find(|(k, _, _)| *k == b) {
            Some((_, xs, fs)) => {
                xs.push(v as f64);
                fs.push(math::log2(l.hz));
            }
            None => bins.push((b, vec![v as f64], vec![math::log2(l.hz)])),
        }
    }
    bins.sort_by_key(|(b, _, _)| *b);
    bins.iter()
        .filter(|(_, xs, _)| !xs.is_empty())
        .map(|(_, xs, fs)| {
            let mut xs = xs.clone();
            xs.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
            // The mean of the two middle values when the count is even. Taking `xs[len/2]`
            // instead reads the **upper** of two, and the bin that sets this ride's whole scale
            // holds exactly two lines (0.0 and -22.0 dB at 300 Hz), so that slip put the curve
            // 11 dB high there and everything else 11 dB under it.
            let mid = if xs.len() % 2 == 1 {
                xs[xs.len() / 2]
            } else {
                0.5 * (xs[xs.len() / 2 - 1] + xs[xs.len() / 2])
            };
            // **The lines' own geometric mean, never the bin's centre.** This ride's lowest
            // measured line is at 251.14 Hz and its bin is centred on 212, so putting the bin's
            // centre on the x axis claimed a -23 dB level at 212 Hz where the plate has nothing,
            // and the lattice modes in the 198 Hz third octave came out **+29 dB** over the
            // recording. A bin says what its lines say, at the frequency they are at.
            let fbar = fs.iter().sum::<f64>() / fs.len() as f64;
            (math::exp2(fbar), mid)
        })
        // And over 2.9 kHz, where the lines stop, the **measured residual per mode** - a third
        // octave there is its own residual, so what a mode is worth is read straight off the
        // recording with the lines' energy already taken out. It falls about 12 dB an octave,
        // most of which is the stick's 160 us contact rather than the microphone, which is why
        // a render driven by a flat impulse wants exactly this product. The flat extrapolation
        // this replaces left the top octaves 7-10 dB loud against the hard take.
        .chain(RIDE_TOP.iter().filter_map(|r| {
            let v = top(r);
            v.is_finite().then_some((r.0, v as f64))
        }))
        .collect()
}

/// **The ceiling a mode no line reached may not pass**: the weakest level any line of its own
/// half-octave was measured at, per lane. Half-octave bins, as the median curve uses, so the two
/// are read off the same grouping.
///
/// This is the selection argument applied where it had been noticed and not acted on. An ESPRIT
/// finds a band's *strongest* partials — that is why they are the identified ones — so a mode it
/// did **not** find has to be under its detection floor in that band, and the weakest line it did
/// find is the best estimate of that floor. Without the ceiling the median curve plus 8.4 dB of
/// per-mode scatter lets a two-sigma draw land about 17 dB over the median, which is **above every
/// measured line nearby**: a generated mode becomes the loudest partial in its region.
///
/// That is exactly what the owner heard. At 1 104.4 Hz a generated pair drew the loudest line in
/// the whole 950–1 260 Hz region, with its partner 1.37 Hz away at −4 dB, so the band's envelope
/// wobbled at 1.5 Hz with 1.67 dB of depth where the recording's moves at 3.75 Hz with 1.23 —
/// the recording's band is crowded (its strong lines sit 1–3 Hz apart) and no single pair owns it.
fn band_floor(pick: fn(&Line) -> f32) -> Vec<(f64, f64)> {
    let mut bins: Vec<(i64, f64, Vec<f64>)> = Vec::new();
    for l in RIDE.lines {
        let v = pick(l);
        if !v.is_finite() {
            continue;
        }
        let b = (math::log2(l.hz / 63.0) * 2.0).floor() as i64;
        match bins.iter_mut().find(|(k, _, _)| *k == b) {
            Some((_, m, fs)) => {
                *m = m.min(v as f64);
                fs.push(math::log2(l.hz));
            }
            None => bins.push((b, v as f64, vec![math::log2(l.hz)])),
        }
    }
    bins.sort_by_key(|(b, _, _)| *b);
    bins.iter()
        .map(|(_, m, fs)| {
            let fbar = fs.iter().sum::<f64>() / fs.len() as f64;
            (math::exp2(fbar), *m)
        })
        .collect()
}

/// The curve at `hz`, held **flat** outside the lines — and that flat is the honest end of what
/// this render knows.
///
/// The lines stop at 3 kHz and a plate does not, so something has to stand above them. A slope
/// was tried first, from the top two bins, and it reads **+8.4 dB an octave**; over the top two
/// octaves of the data it reads +4.1. Both are the wrong answer for the same reason: ESPRIT
/// finds the *strongest* lines of a band, and a band higher up holds more modes, so the
/// strongest of many stands further over its band's median than the strongest of few. The
/// rising trend in the measured medians is that selection, not the plate — the same arithmetic
/// the identification report warns about. Carried to 16 kHz the +8.4 dB an octave made the top
/// octave the **loudest** in the render (centroid 15.6 kHz against the recording's 4.6).
///
/// So above the last bin the curve says what it measured last and claims no trend. **The top
/// end of a plate is therefore not determined by this render**, and that is the radiation
/// model's work, not a number to be guessed here.
fn read_curve(c: &[(f64, f64)], hz: f64) -> f64 {
    let n = c.len();
    if n == 0 {
        return 0.0;
    }
    if hz <= c[0].0 || n < 2 {
        return c[0].1;
    }
    if hz >= c[n - 1].0 {
        return c[n - 1].1;
    }
    for i in 1..n {
        if hz < c[i].0 {
            let x = math::log2(hz / c[i - 1].0) / math::log2(c[i].0 / c[i - 1].0);
            return c[i - 1].1 + x * (c[i].1 - c[i - 1].1);
        }
    }
    c[n - 1].1
}

/// **The first sound a Cantus plate has made** (by hand: `CANTUS_PLATE_DUMP=<folder>`).
///
/// The ride's generated mode set, played by the exact resonator, struck by a half-sine force of
/// 160 microseconds — which is the stick tip's own measured median contact width (159 us,
/// gap-speed) — and read through two lanes.
///
/// **What is in it, and what is not.** The mode set, its splits, its per-mode decay scatter and
/// the measured loss law are the real ones. Everything about *where* the plate is hit and
/// *where* it is heard is a stand-in until the zone shapes land:
///
/// - the force into mode `i` is `phi_i/m_i` with the modal mass from the geometry
///   (`rho h S / 2`, 1.1 kg for this ride) and `phi_i` drawn log-normally about 1 with the
///   **measured excitation scatter of 8.4 dB** a mode (gap-density) - a real statistic standing
///   in for a real shape;
/// - the tip's aperture: a Gaussian contact of 2 mm rms against the plate's own wavenumber
///   `k = (rho h omega^2/D)^{1/4}`. It turns out to take almost nothing off even at 16 kHz
///   (`k sigma_t` is 0.56 there, 0.86 of the drive), which is why a cymbal is bright: the
///   plate's wavelength at 16 kHz is 2.2 cm and a stick tip is millimetres. What shapes the
///   spectrum here is the force pulse's own 160 us and the loss law, not the tip;
/// - the close lane is a second draw of the same scatter and the side lane a third, each read
///   as an **acceleration** (`omega^2` times the modal displacement), because that is what any
///   microphone responds to. What is *not* in them is the rest of the microphone: a plate below
///   its coincidence frequency (14.7 kHz here) is a poor radiator and a near field dies as
///   `exp(-k d)` with `k` going as the square root of frequency, so the real weights roll the
///   top back off by an amount only the radiation model can give. `CANTUS_PLATE_DISPLACEMENT=1`
///   reads the displacement instead; the two **bracket** the answer, with the recording
///   between them.
///
/// **And one thing a linear plate cannot do yet**: a hard stroke and a soft one differ only in
/// level. The crash's chain, the arrest ceiling and the hat's contact ring are what make a
/// cymbal change colour with the stroke, and none of them is in this. So one level is rendered
/// and no "pp against ff" is offered, because it would be a fiction.
#[test]
#[ignore = "writes WAVs for the owner's ear: CANTUS_PLATE_DUMP=<folder>"]
fn the_rides_first_sound() {
    let Some(dir) = std::env::var_os("CANTUS_PLATE_DUMP") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).expect("the folder");

    let g = RIDE.geometry();
    // One mode's mass, from the geometry: half the plate's for a shape normalised to 1.
    let mass = RIDE.rho * g.h * g.s / 2.0;
    // To 20 kHz, not 16: the plate has modes up to the band's end and the recordings' loudest
    // octave is the top one.
    // Two knobs for the sweep, and **test-only**: the mode set's family count and its split are
    // the two numbers the modulation spectrum is fitted against, and sweeping them through a
    // rebuild a value costs half a minute each. The spec's own values are the defaults, so a
    // render with no environment set is the shipped voice to the bit.
    let num = |k: &str| -> Option<f64> {
        std::env::var_os(k)
            .and_then(|v| v.into_string().ok())
            .and_then(|v| v.trim().parse::<f64>().ok())
    };
    let mut spec = RIDE;
    if let Some(v) = num("CANTUS_PLATE_FAMILIES") {
        spec.families = v.max(1.0) as u32;
    }
    if let Some(v) = num("CANTUS_PLATE_SPLIT") {
        spec.split_hz = v;
    }
    if let Some(v) = num("CANTUS_PLATE_SPLIT_SPREAD") {
        spec.split_spread = v;
    }
    if let Some(v) = num("CANTUS_PLATE_SALT") {
        // Another draw of the same plate. Without this there is no way to know what a number in
        // the sweep is worth: if two salts of one setting differ as much as two settings do,
        // then picking the best setting is picking noise.
        spec.salt ^= v as u64;
    }
    let modes = ladder(&spec, 20_000.0);
    let mut b = Bank::new(&modes, SR);
    // The wander: decibels of slow amplitude drift a mode, and its corner in hertz. Zero is the
    // bank without it, to the bit.
    // The plate's own four, with the sweep's environment allowed to override them: that is how
    // they were chosen, and it is how the next question about them gets answered.
    b.set_wander(
        num("CANTUS_PLATE_WANDER_DB").unwrap_or(spec.wander_db) as f32,
        num("CANTUS_PLATE_WANDER_HZ").unwrap_or(spec.wander_hz) as f32,
    );
    // Three independent draws from the plate's own salt: the strike point, the close
    // microphone and the room. The measured 8.4 dB (gap-density) is the **net** per-mode
    // excitation scatter a recording shows, which is the strike and the microphone together, so
    // each of the two carries `8.4/sqrt(2)` and not 8.4 - putting the whole figure on each
    // would be 11.9 dB of net scatter, and the first render of this did exactly that: it drew
    // the 79 Hz line 4.8x in the close lane on top of its own drive and buried the plate under
    // a 15-second hum. Drawn as a sum of twelve uniforms, so it is a normal and not a box.
    let draw = |salt: u64, i: usize| -> f64 {
        let mut s = 0.0;
        for j in 0..12u64 {
            let mut z = (salt ^ (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15))
                .wrapping_add(j.wrapping_mul(0xA076_1D64_78BD_642F))
                .wrapping_add(0x9E37_79B9_7F4A_7C15);
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            s += ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64;
        }
        // mean 0, sd 1 (twelve uniforms have variance 1).
        s - 6.0
    };
    // **The weights are measured where a line reached the mode.** 88 of the ride's 94
    // identified lines carry a level the close microphone gave them and 71 one from the
    // overhead, and those levels are what a microphone *heard* - so they already hold the
    // `omega^2` of an acceleration, the plate's radiation and the mode's own cancellation at
    // the diaphragm, none of which this render could otherwise supply. Where no line reached a
    // mode, the local median of the lines that did stands in, plus the measured scatter.
    //
    // Set `CANTUS_PLATE_DRAWN=1` to ignore the measurements and weight every mode by
    // `omega^2` times a draw instead. That was the previous render, and it is kept because it
    // is what the owner heard when he said the rides did not sound like rides.
    let drawn = std::env::var_os("CANTUS_PLATE_DRAWN").is_some();
    let near_c = band_curve(|l| l.near_db, |r| r.1);
    let side_c = band_curve(|l| l.side_db, |r| r.2);
    // And the ceiling the scatter may not lift a mode past.
    let near_f = band_floor(|l| l.near_db);
    let side_f = band_floor(|l| l.side_db);
    assert_eq!(
        b.built(),
        modes.len(),
        "the bank dropped a mode, so the lanes cannot be set by index"
    );
    let sd = 8.4 / 8.685_889_638_065_035 / std::f64::consts::SQRT_2;
    for (i, m) in modes.iter().enumerate() {
        let (hz, _) = b.built_at(i);
        let hz = hz as f64;
        let w0 = std::f64::consts::TAU * hz;
        // The plate's own wavenumber, and a 2 mm Gaussian tip against it.
        let k = (RIDE.rho * g.h * w0 * w0 / g.d).sqrt().sqrt();
        let aperture = math::exp(-0.5 * (k * 0.002) * (k * 0.002));
        // **With a sign.** A mode shape takes both signs: at one radius `phi_i(r)` flips as the
        // mode's nodal rings multiply, and so does the weight the microphone gives it. A
        // log-normal draw is always positive, and with every mode driven from the same side of
        // zero the 1 747 of them add **coherently** at the attack (N) and incoherently
        // afterwards (sqrt N) - a 32 dB crest where the recording has 19, which is a click with
        // a thin tail and not a cymbal. The third-octave judge cannot see this at all: it reads
        // a magnitude spectrum per window and coherence is a matter of phase. A measured level
        // carries no phase either, so the sign is drawn even for a measured mode.
        let sign = |salt: u64| if draw(salt, i) > 0.0 { 1.0 } else { -1.0 };
        let phi = math::exp(sd * draw(0x51A1_0000, i)) * sign(0x51B1_0000);
        b.set_drive(i, (phi * aperture / mass) as f32);
        if drawn {
            let near = math::exp(sd * draw(0x51A2_0000, i)) * sign(0x51B2_0000);
            let room = math::exp(sd * draw(0x51A3_0000, i)) * sign(0x51B3_0000);
            let twice = (hz / 1_000.0) * (hz / 1_000.0);
            b.set_lane(i, (near * twice) as f32, (room * twice) as f32);
            continue;
        }
        // The lane is set so that **the mode comes out at the level that was measured**: the
        // bank answers a unit force impulse with `g`, so dividing it out leaves the weight the
        // microphone asked for. The force here is a 160 us pulse rather than an impulse, which
        // is within 2 dB of flat over the lines' whole range (79 Hz to 3 kHz) and falls steeply
        // above it - so over 5 kHz what is heard is the contact's own spectrum, deliberately
        // left in rather than divided out.
        let gi = b.g_at(i) as f64;
        let lane = |db: f64, salt: u64| -> f32 {
            if gi == 0.0 {
                return 0.0;
            }
            (math::powf(10.0f64, db / 20.0) / gi * sign(salt)) as f32
        };
        // A measured line keeps its measured level. A mode no line reached takes the local
        // median plus the measured scatter, **capped at the weakest line of its own half
        // octave**: it was not identified, so it cannot have been louder than the quietest thing
        // that was. Above 2.9 kHz there are no lines and nothing to cap against, so the residual
        // curve stands alone there.
        let cap = |f: &[(f64, f64)], v: f64| -> f64 {
            if f.is_empty() || hz > 2_900.0 {
                v
            } else {
                v.min(read_curve(f, hz) + 2.0)
            }
        };
        let near_db = if m.near_db.is_finite() {
            m.near_db as f64
        } else {
            cap(
                &near_f,
                read_curve(&near_c, hz) + 8.4 * draw(0x51A2_0000, i),
            )
        };
        let side_db = if m.side_db.is_finite() {
            m.side_db as f64
        } else {
            cap(
                &side_f,
                read_curve(&side_c, hz) + 8.4 * draw(0x51A3_0000, i),
            )
        };
        b.set_lane(i, lane(near_db, 0x51B2_0000), lane(side_db, 0x51B3_0000));
    }
    println!(
        "  weights: {} of {} modes measured; the close curve has {} bins, {:.0}-{:.0} Hz",
        modes.iter().filter(|m| m.near_db.is_finite()).count(),
        modes.len(),
        near_c.len(),
        near_c.first().map(|c| c.0).unwrap_or(0.0),
        near_c.last().map(|c| c.0).unwrap_or(0.0)
    );

    // What the stand-in drew for the five identified lines, printed because it is the part of
    // this render that is least like a plate: a real shape table sets these, and here each got
    // an independent 8.4 dB draw.
    for i in 0..5 {
        let (hz, _) = b.built_at(i);
        let (w, v) = b.lane_at(i);
        println!(
            "  low {hz:>8.2} Hz: drive {:.3e}, close {w:.3e}, room {v:.3e}",
            b.g_at(i)
        );
    }

    // **The force.** With drawn weights it is a half-sine of 160 us, the stick tip's own
    // measured median contact width, at 40 N - the physical stroke.
    //
    // With **measured** weights it is a single-sample impulse instead, and that is not a
    // shortcut: a measured level is what a microphone heard when a real stick hit the plate, so
    // it already carries the real contact's own spectrum. Putting my 160 us pulse in front of it
    // counts the contact **twice** - and the price is not small, since a half-sine of width `T`
    // has spectrum `(2T/pi) cos(pi f T)/(1 - (2 f T)^2)`, which is -3.5 dB at 4 kHz, -18.1 at
    // 8 kHz and -42.6 at 16 kHz relative to its own DC. That double count is what made the
    // measured render 10-20 dB dark above 500 Hz on its first try.
    let secs = 8.0;
    let n = (secs * SR) as usize;
    let width = if drawn { (160.0e-6 * SR) as usize } else { 1 };
    let mut live: Vec<(f64, usize)> = Vec::new();
    let mut fld = super::super::field::Field::new(SR, RIDE.salt);
    fld.set_on(std::env::var_os("CANTUS_PLATE_NOFIELD").is_none());
    fld.set_gains(
        num("CANTUS_PLATE_CLICK_DB").unwrap_or(spec.click_db),
        num("CANTUS_PLATE_FIELD_DB").unwrap_or(spec.floor_db),
    );
    let only = std::env::var_os("CANTUS_PLATE_FIELDONLY").is_some();
    let mut fe_near = vec![0.0f32; super::super::field::BANDS];
    let mut fe_side = vec![0.0f32; super::super::field::BANDS];
    let mut strike = |b: &mut Bank, at: &[usize], watch: bool| -> (Vec<f32>, Vec<f32>) {
        b.rest();
        fld.rest();
        let mut near = Vec::with_capacity(n);
        let mut room = Vec::with_capacity(n);
        for i in 0..n {
            let mut force = 0.0f32;
            for a in at {
                if i == *a {
                    b.wake();
                }
                if i == *a {
                    // The stick's own click, which is not a mode: it fires on the next gather,
                    // inside the contact itself.
                    fld.strike();
                }
                if i >= *a && i < a + width {
                    let u = (i - *a) as f64 / width as f64;
                    force += if width == 1 {
                        40.0
                    } else {
                        (40.0 * math::sin(std::f64::consts::PI * u)) as f32
                    };
                }
            }
            let (m, s) = b.step(force);
            // **The band field**, which is most of why a cymbal sounds like metal and not like a
            // bank of tones: a broadband floor 20-28 dB under each band's own modal level
            // (9-11 dB at the top octave), driven by the modes' **energy** so it inherits their
            // decay and none of their beating. `CANTUS_PLATE_NOFIELD=1` leaves it out, which is
            // what the owner heard when he said it still felt a little fake.
            // On the 64-sample grid, **and on the strike itself**: the click has to be at the
            // strike and not up to 64 samples after it, or its ring lands outside the
            // millisecond its level was measured in (that cost it 6 dB and a day). Keyed on the
            // absolute sample, so a block boundary is still not an event.
            if b.gather_now() || at.contains(&i) {
                b.band_energy(&mut fe_near, &mut fe_side);
                fld.drive(&fe_near, &fe_side);
            }
            let (fm, fs) = fld.tick();
            // `CANTUS_PLATE_FIELDONLY=1` writes the field without the modes, which is the only
            // way to measure what the field itself is doing inside a whole plate.
            if only {
                near.push(fm);
                room.push(fs);
            } else {
                near.push(m + fm);
                room.push(s + fs);
            }
            if watch && i % (SR as usize / 2) == 0 {
                live.push((i as f64 / SR, b.live()));
            }
        }
        (near, room)
    };
    // Two strokes 2 s apart, for the ear; and one stroke from the very start, which is what
    // `pair.py --plate` wants - its stretches run to 8 s and a second stroke would land in them.
    let (near, room) = strike(&mut b, &[(0.2 * SR) as usize, (2.2 * SR) as usize], true);
    let (lone, _) = strike(&mut b, &[(0.01 * SR) as usize], false);

    let norm = |x: &[f32]| -> Vec<f32> {
        let p = x.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        let k = if p > 0.0 { 0.5 / p } else { 0.0 };
        x.iter().map(|v| v * k).collect()
    };
    let write = |name: &str, x: &[f32]| {
        let mut out: Vec<u8> = Vec::with_capacity(44 + x.len() * 2);
        let bytes = (x.len() * 2) as u32;
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + bytes).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&(SR as u32).to_le_bytes());
        out.extend_from_slice(&((SR as u32) * 2).to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&bytes.to_le_bytes());
        for v in x {
            out.extend_from_slice(&((v.clamp(-1.0, 1.0) * 32_767.0) as i16).to_le_bytes());
        }
        std::fs::write(dir.join(name), out).expect("the WAV");
    };
    // The mix: the close lane with the room 6 dB under it, each at its own peak first, so what
    // is heard is the balance and not whichever draw came out louder.
    let pn = near.iter().fold(1e-30f32, |x, v| x.max(v.abs()));
    let pr = room.iter().fold(1e-30f32, |x, v| x.max(v.abs()));
    let mix: Vec<f32> = near
        .iter()
        .zip(&room)
        .map(|(m, s)| m / pn + 0.5 * s / pr)
        .collect();
    write("ride-un-golpe.wav", &norm(&lone));
    write("ride-cerca.wav", &norm(&near));
    write("ride-sala.wav", &norm(&room));
    write("ride-mezcla.wav", &norm(&mix));
    println!(
        "{} modes, {} s at {} Hz; modes live: {}",
        b.built(),
        secs,
        SR,
        live.iter()
            .map(|(t, k)| format!("{t:.1}s {k}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
    println!("written to {}", dir.display());
}
