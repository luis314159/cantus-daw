//! The exact reader against waves whose height is known, and against a transform of the
//! whole recording at once in f64, which shares nothing with it.

use super::*;
use std::f64::consts::{PI, TAU};

fn db(x: f32) -> f64 {
    20.0 * math::log10(f64::from(x))
}

fn read(x: &[f32], ch: usize) -> f32 {
    ExactPeak::new().read(x, ch, &mut || true).unwrap()
}

/// The sound between the samples, from the definition: every sample's own sinc, over the
/// whole recording, at `at` (samples).
fn sinc(x: &[f32], at: f64) -> f64 {
    x.iter()
        .enumerate()
        .map(|(i, v)| {
            let d = PI * (at - i as f64);
            f64::from(*v)
                * if d.abs() < 1e-9 {
                    1.0
                } else {
                    math::sin(d) / d
                }
        })
        .sum()
}

fn noise(n: usize, mut s: u64) -> Vec<f32> {
    (0..n)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 7;
            s ^= s << 17;
            ((s >> 11) as f64 / (1u64 << 53) as f64 * 2.0 - 1.0) as f32 * 0.5
        })
        .collect()
}

/// A sine, faded at its ends over 2 000 samples.
fn sine(cycles: f64, phase: f64, n: usize) -> Vec<f32> {
    (0..n)
        .map(|i| {
            let end = (i.min(n - 1 - i) as f64 / 2_000.0).min(1.0);
            (math::sin(TAU * cycles * i as f64 + phase) * (0.5 - 0.5 * math::cos(PI * end))) as f32
        })
        .collect()
}

/// A sine's height is its height whatever its samples miss: a quarter of the rate at 45°
/// (its samples 3 dB under), and up to a hundredth under half the rate, where the short
/// readers hear nothing.
#[test]
fn a_sine_reads_its_height_up_to_the_edge_of_the_band() {
    for (cycles, phase) in [
        (0.25, PI / 4.0),
        (0.01, 0.3),
        (0.123, 1.0),
        (0.46, 0.2),
        (0.49, 2.0),
    ] {
        let x = sine(cycles, phase, 90_000);
        let got = db(read(&x, 1));
        assert!(got.abs() < 0.002, "{cycles} of the rate: {got:.4} dB");
    }
}

/// White noise reaches the edge of the band; the highest point is found by the definition
/// around the block's own answer and is never higher than it.
#[test]
fn noise_reads_what_its_sincs_add_up_to() {
    for seed in [3u64, 0x9e37_79b9, 77] {
        let n = 6_000;
        let x = noise(n, seed);
        let mut top = 0f64;
        for i in 0..(n - 1) * 8 {
            let at = i as f64 / 8.0;
            // Only near a sample or a half-way point that is high: the rest cannot win.
            let k = i / 8;
            if x[k].abs().max(x[k + 1].abs()) < 0.25 {
                continue;
            }
            top = top.max(sinc(&x, at).abs());
        }
        let got = db(read(&x, 1));
        let grid = 20.0 * math::log10(top);
        assert!(
            got >= grid - 1e-4 && got < grid + 0.17,
            "{got:.4} dB, its sincs {grid:.4}"
        );
    }
}

/// Where the blocks fall changes nothing that can be measured, either channel is read, and
/// a stop is a stop.
#[test]
fn it_reads_every_block_and_either_channel() {
    let n = 3 * STEP + 777;
    let quiet: Vec<f32> = noise(n, 5).iter().map(|v| v * 0.1).collect();
    let hit = noise(64, 9);
    let mut want = None;
    for at in [0, 40, STEP - 30, STEP + 11, 2 * STEP - 64, n - 64] {
        let mut x = vec![0f32; n];
        x[at..at + 64].copy_from_slice(&hit);
        let alone = read(&x, 1);
        let w = *want.get_or_insert(alone);
        assert!((db(alone) - db(w)).abs() < 0.001, "at {at}");
        for side in 0..2 {
            let two: Vec<f32> = (0..n)
                .flat_map(|i| {
                    if side == 0 {
                        [x[i], quiet[i]]
                    } else {
                        [quiet[i], x[i]]
                    }
                })
                .collect();
            assert!((db(read(&two, 2)) - db(alone)).abs() < 0.001, "side {side}");
        }
    }
    let x = vec![0.5f32; n];
    let asked = std::sync::atomic::AtomicUsize::new(0);
    let go = || asked.fetch_add(1, std::sync::atomic::Ordering::Relaxed) < 1;
    assert_eq!(ExactPeak::new().read(&x, 1, &go), None);
    assert_eq!(asked.into_inner(), 2);
    assert_eq!(ExactPeak::new().read_on(4, &x, 1, &|| false), None);
    assert_eq!(read(&[], 2), 0.0);
    assert_eq!(read(&vec![0.0; n], 2), 0.0);
}

/// A top that falls between the points, in a block whose points all stand under what an
/// earlier block reached: it counts too. (Such a block was let go unread, and a long bright
/// song read up to 0.03 dB low.)
#[test]
fn a_top_between_the_points_of_a_later_block_is_not_lost() {
    let n = 4 * STEP;
    let burst = |x: &mut [f32], at: f64, high: f64| {
        for (i, v) in x.iter_mut().enumerate() {
            let d = i as f64 - at;
            *v += (high * math::exp(-d * d / 72.0) * math::cos(0.8 * PI * d)) as f32;
        }
    };
    let mut x = vec![0f32; n];
    burst(&mut x, (STEP / 2) as f64, 1.0);
    assert!((read(&x, 1) - 1.0).abs() < 1e-4);
    // Halfway between two of the eight points a sample: they reach 0.996 of it.
    // (The parabola through them is good to 0.002 dB.)
    burst(&mut x, (3 * STEP + STEP / 2) as f64 + 1.0 / 16.0, 1.008);
    let p = read(&x, 1);
    assert!((p - 1.008).abs() < 4e-4, "{p} for 1.008");
}

/// However many threads read it, and however soon a block is let go, the answer is that of
/// every block read to the end.
#[test]
fn threads_and_the_bar_change_nothing() {
    let n = 9 * STEP + 1_234;
    for seed in 1..5u64 {
        let x: Vec<f32> = noise(2 * n, seed)
            .iter()
            .enumerate()
            .map(|(i, v)| {
                // Louder and softer by turns; two stretches far under the rest.
                let part = i / (3 * STEP);
                v * [1.0, 0.7, 0.01, 0.99, 0.0, 1.0][(part + seed as usize) % 6]
            })
            .collect();
        let mut r = ExactPeak::new();
        let mut all = 0f32;
        for block in 0..n.div_ceil(STEP) {
            all = all.max(r.one(&x, 2, (block, 0), 0.0, &|| true).unwrap());
        }
        for threads in [1, 2, 5, 16] {
            let p = r.read_on(threads, &x, 2, &|| true).unwrap();
            assert_eq!(p.to_bits(), all.to_bits(), "seed {seed}, {threads} threads");
        }
    }
}

/// How long four minutes of a stereo song take to read.
#[test]
#[ignore = "timing: run in release with --ignored"]
fn four_minutes_of_stereo() {
    let x: Vec<f32> = noise(2 * 240 * 48_000, 21);
    let t = std::time::Instant::now();
    let p = read(&x, 2);
    println!("{:.2} dBTP in {:?}", db(p), t.elapsed());
}
