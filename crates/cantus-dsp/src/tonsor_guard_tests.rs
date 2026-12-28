//! The guard through the unit that carries it: what it holds, on the material that got past
//! the first one, and what it must leave alone. The figures it was chosen on, over real
//! pieces, are in `docs/round51/tonsor-guard.md`.

use super::*;
use crate::aequalis::fft::Fft;
use crate::tonsor::{Curve, Tonsor, TonsorSettings};

const SR: f32 = 48_000.0;

fn noise(n: usize, seed: u32, amp: f32) -> Vec<f32> {
    let mut s = seed.wrapping_mul(2_654_435_761).max(1);
    (0..n)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            amp * ((s as f32 / u32::MAX as f32) * 2.0 - 1.0)
        })
        .collect()
}

/// A kick, a snare and a hat, eight hits a second: attacks and noise up to the band's edge.
fn drums(n: usize) -> Vec<f32> {
    let h = noise(n, 3, 1.0);
    (0..n)
        .map(|i| {
            let t = (i % 6_000) as f32 / SR;
            let hat = 0.25 * (h[i] - if i > 0 { h[i - 1] } else { 0.0 }) * math::exp(-t / 0.02);
            let hit = match (i / 6_000) % 4 {
                0 | 2 => {
                    let turns = 50.0 * t + 4.5 * (1.0 - math::exp(-t / 0.03));
                    0.9 * math::sin(std::f32::consts::TAU * turns) * math::exp(-t / 0.12)
                }
                1 => {
                    let drum = math::sin(std::f32::consts::TAU * 180.0 * t);
                    (0.6 * h[i] + 0.4 * drum) * math::exp(-t / 0.06)
                }
                _ => 0.0,
            };
            hit + hat
        })
        .collect()
}

/// The true peak by a Fourier transform of the whole: 8 points a sample and parabolas. It
/// sees up to half the sample rate, where the crate's reference (129 samples) goes blind.
fn exact_true_peak(x: &[f32]) -> f32 {
    const UP: usize = 8;
    const EDGE: usize = 1_024;
    let n = (x.len() + 2 * EDGE).next_power_of_two();
    let fft = Fft::new(n * UP);
    let (mut re, mut im) = (vec![0f32; n], vec![0f32; n]);
    re[EDGE..EDGE + x.len()].copy_from_slice(x);
    fft.run(&mut re, &mut im, false);
    let (mut ur, mut ui) = (vec![0f32; n * UP], vec![0f32; n * UP]);
    for k in 0..n / 2 {
        (ur[k], ui[k]) = (re[k], im[k]);
        if k > 0 {
            (ur[n * UP - k], ui[n * UP - k]) = (re[n - k], im[n - k]);
        }
    }
    // The bin at half the rate is shared by its two sides.
    ur[n / 2] = 0.5 * re[n / 2];
    ur[n * UP - n / 2] = 0.5 * re[n / 2];
    fft.run(&mut ur, &mut ui, true);
    let all = ur.windows(3).map(|w| vertex(w[0], w[1], w[2]));
    all.fold(0f32, f32::max) / n as f32
}

fn db(x: f32) -> f32 {
    20.0 * math::log10(x)
}

fn hot(drive_db: f32, oversampling: usize) -> TonsorSettings {
    TonsorSettings {
        drive_db,
        ceiling_db: -1.0,
        curve: Curve::Hard,
        oversampling,
        true_peak: true,
        ..TonsorSettings::default()
    }
}

fn play(s: &TonsorSettings, l: &[f32], r: &[f32], block: usize) -> (Vec<f32>, Vec<f32>) {
    let mut t = Tonsor::new(SR);
    t.set(s);
    t.reset();
    let (mut ol, mut or) = (l.to_vec(), r.to_vec());
    for (a, b) in ol.chunks_mut(block).zip(or.chunks_mut(block)) {
        t.process(a, b);
    }
    (ol, or)
}

/// The judge itself: a sine a hair under half the rate, whose samples never show its height.
#[test]
fn the_judge_sees_what_is_near_half_the_sample_rate() {
    let n = 16_384;
    let x: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f64 / n as f64;
            let fade = math::sin(std::f64::consts::PI * t);
            let wave = math::sin(std::f64::consts::PI * 0.98 * i as f64 + 0.2);
            (0.5 * fade * fade * wave) as f32
        })
        .collect();
    let read = db(exact_true_peak(&x) / 0.5);
    assert!(read.abs() < 0.02, "{read:+.3} dB");
}

/// The bar of the study: at a ceiling of −1 dB, nothing more than 0.1 dB over it, on noise
/// and on drums, driven +4 … +18 dB, at 1× and oversampled.
#[test]
fn true_peaks_stay_under_the_ceiling_on_noise_and_drums() {
    let n = 24_000;
    let c = math::db_to_gain(-1.0);
    let mut missed = Vec::new();
    for (name, l, r) in [
        ("noise", noise(n, 1, 1.0), noise(n, 2, 1.0)),
        ("drums", drums(n), drums(n)),
    ] {
        for drive in [4.0, 8.0, 18.0] {
            for os in [1, 4] {
                let (ol, or) = play(&hot(drive, os), &l, &r, 256);
                let over = db(exact_true_peak(&ol).max(exact_true_peak(&or)) / c);
                let case = format!("{name} {drive:+} dB, {os}x: {over:+.3} dB");
                eprintln!("{case}");
                // It holds the ceiling, and it does not hide under it.
                if !(-0.3..=0.1).contains(&over) {
                    missed.push(case);
                }
            }
        }
    }
    assert!(missed.is_empty(), "{missed:#?}");
}

/// A burst near the band's edge whose samples stay half a decibel under the ceiling while its
/// wave passes it by three quarters: nothing but the sound's own points can tell, and the
/// first guard let it all through.
#[test]
fn an_over_that_no_sample_shows_is_held() {
    let x: Vec<f32> = (0..8_000)
        .map(|i| {
            let t = i as f64 - 3_000.5;
            let swell = math::exp(-(t / 20.0) * (t / 20.0));
            (1.1 * swell * math::cos(std::f64::consts::TAU * 0.47 * t)) as f32
        })
        .collect();
    let peak = x.iter().fold(0f32, |m, v| m.max(v.abs()));
    assert!(peak < GUARD_AIM, "a sample shows it: {peak}");
    assert!(db(exact_true_peak(&x)) > 0.7);
    let s = TonsorSettings {
        true_peak: true,
        ..TonsorSettings::default()
    };
    let (ol, _) = play(&s, &x, &x, 64);
    let over = db(exact_true_peak(&ol));
    assert!(over <= 0.1, "{over:+.3} dB over");
}

/// With no true peak over the aim, what the input holds at the band's edge stays: the
/// output is the input delayed, to the bit.
#[test]
fn under_the_ceiling_noise_and_drums_come_out_to_the_bit() {
    for x in [noise(20_000, 9, 1.0), drums(20_000)] {
        let k = 0.95 / exact_true_peak(&x);
        let x: Vec<f32> = x.iter().map(|v| v * k).collect();
        for os in [1, 8] {
            let s = TonsorSettings {
                oversampling: os,
                true_peak: true,
                ..TonsorSettings::default()
            };
            let lat = crate::tonsor::latency_for(&s);
            let (ol, _) = play(&s, &x, &x, 333);
            assert!(ol[..lat].iter().all(|v| v.to_bits() == 0));
            assert!(
                ol[lat..]
                    .iter()
                    .zip(&x)
                    .all(|(a, b)| a.to_bits() == b.to_bits()),
                "{os}x"
            );
        }
    }
}

#[test]
fn what_it_holds_does_not_depend_on_the_blocks() {
    let (l, r) = (drums(16_000), noise(16_000, 4, 0.9));
    for os in [1, 4] {
        let (rl, rr) = play(&hot(9.0, os), &l, &r, 512);
        for block in [1usize, 7, 64, 1_000, 16_000] {
            let (ol, or) = play(&hot(9.0, os), &l, &r, block);
            assert!(
                ol.iter().zip(&rl).all(|(a, b)| a.to_bits() == b.to_bits())
                    && or.iter().zip(&rr).all(|(a, b)| a.to_bits() == b.to_bits()),
                "{os}x, blocks of {block}"
            );
        }
    }
}

/// The low-passed sound stays [`STAY_MS`] after the last over, then the input comes back to
/// the bit; until it has gone the unit does not rest.
#[test]
fn after_the_stay_the_input_is_back_to_the_bit() {
    let stay = (STAY_MS * 0.001 * SR) as usize;
    let loud = 3_000;
    let mut x = drums(loud);
    x.iter_mut().for_each(|v| *v = (*v * 3.0).clamp(-1.0, 1.0));
    x.extend(noise(stay + 6_000, 5, 0.3));
    let s = TonsorSettings {
        true_peak: true,
        ..TonsorSettings::default()
    };
    let (ol, _) = play(&s, &x, &x, 64);
    let same = |i: usize| ol[i + GUARD_LATENCY].to_bits() == x[i].to_bits();
    let window = HOLD_W + GUARD_W;
    assert!((loud + stay + window..x.len() - GUARD_LATENCY).all(same));
    let during = loud + window..loud + stay / 2;
    let changed = during.clone().filter(|i| !same(*i)).count();
    assert!(changed > during.len() / 2, "{changed} of {}", during.len());

    let mut t = Tonsor::new(SR);
    t.set(&s);
    t.reset();
    let (mut a, mut b) = (x[..loud].to_vec(), x[..loud].to_vec());
    t.process(&mut a, &mut b);
    let (mut a, mut b) = (vec![0f32; stay / 2], vec![0f32; stay / 2]);
    t.process(&mut a, &mut b);
    assert!(!t.at_rest() && t.rest_blocker().is_some());
    let (mut a, mut b) = (vec![0f32; stay], vec![0f32; stay]);
    t.process(&mut a, &mut b);
    assert!(t.at_rest());
}

/// The filters do what the guard counts on: the sound it plays is whole to 20 kHz at 48 kHz
/// and gone at the edge, and the reader's points are the wave's where that sound lives.
#[test]
fn the_filters_keep_the_band_and_read_it() {
    let f = Filters::new();
    let gain = |taps: &[f32], centre: f64, hz: f64| -> f64 {
        taps.iter()
            .enumerate()
            .map(|(i, t)| {
                let turns = hz * (i as f64 - centre);
                *t as f64 * math::cos(std::f64::consts::TAU * turns)
            })
            .sum()
    };
    let to_db = |g: f64| 20.0 * math::log10(g.abs().max(1e-9));
    let centre = (LOW_TAPS - 1 - LOW_HALF) as f64;
    for k in 0..=100 {
        let hz = k as f64 / 100.0 * 20.0 / 48.0;
        let low = to_db(gain(&f.low, centre, hz));
        assert!(low.abs() < 0.1, "{low:+.3} dB at {hz}");
        let near = gain(&f.near, NEAR as f64 - 0.5, hz);
        assert!((near - 1.0).abs() < 0.005, "near {near} at {hz}");
        // At twice the rate the same band is half as far up.
        let far = gain(&f.far, FAR as f64 - 0.5, hz / 2.0);
        assert!((far - 1.0).abs() < 0.005, "far {far} at {hz}");
    }
    assert!(to_db(gain(&f.low, centre, 0.4999)) < -20.0);
    // What was taken off need only be noticed, but close to the edge.
    let edge: Vec<f32> = EDGE_TAPS.iter().rev().chain(&EDGE_TAPS).copied().collect();
    for k in 0..=60 {
        let hz = 0.43 + 0.06 * k as f64 / 60.0;
        let read = gain(&edge, EDGE as f64 - 0.5, hz);
        assert!((read - 1.0).abs() < 0.2, "edge {read} at {hz}");
    }
}
