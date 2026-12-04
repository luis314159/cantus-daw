//! Round 44, candidate 19 (`docs/round44/piano-dynamic-law.md`, `docs/round44/chorda-c19.md`):
//! **a piano's dynamic law**, held where a real one's is. Two recorded grands at three microphone
//! positions open about two decibels of top for every decibel of body across a note's
//! velocities — the slope of the energy over 2 kHz against the energy under it reads 2.4–3.4
//! from C2 to C4 — and candidate 18 opened about one. These hold candidate 19's answer the way
//! the voicing lab measured it: the bass and the middle steeper, the hardest stroke untouched,
//! the top octave candidate 18's own.

use super::tests_engine::{perform, Ev};
use super::tests_voicing3::piano_for;
use super::voicing::Voicing;
use crate::math;

const FS: f64 = 48_000.0;
/// The band split and the band's top (`tools/tympanum-phys/nonlinear.py`'s).
const SPLIT: f64 = 2_000.0;
const TOP: f64 = 12_000.0;
/// One window from the onset: 341 ms, a power of two for the crate's FFT.
const N: usize = 16_384;
/// The velocities the law is read over: the lab's sweep from 30 (its first clean rung).
const VELS: [f32; 8] = [30.0, 45.0, 60.0, 75.0, 90.0, 105.0, 120.0, 127.0];

/// One stroke of `key` at MIDI velocity `vel`: its energy under the split and between the split
/// and the top, in dB, over the window from its onset (the first sample over 3 % of the peak).
fn bands(v: Voicing, key: u8, vel: f32) -> (f64, f64) {
    let frames = N + 4_800;
    let (l, r) = perform(
        &mut piano_for(v),
        &[(0, Ev::On(key, vel / 127.0, 1))],
        frames,
        256,
        1,
    );
    let x: Vec<f64> = l
        .iter()
        .zip(&r)
        .map(|(a, b)| 0.5 * (*a + *b) as f64)
        .collect();
    let peak = x.iter().fold(0.0f64, |m, s| m.max(s.abs()));
    assert!(peak > 0.0, "key {key} at {vel} made no sound");
    let at = x.iter().position(|s| s.abs() > 0.03 * peak).unwrap_or(0);
    let mut re = vec![0.0f32; N];
    let mut im = vec![0.0f32; N];
    for (i, s) in x[at..].iter().take(N).enumerate() {
        let w = 0.5 - 0.5 * math::cos(std::f64::consts::TAU * i as f64 / (N - 1) as f64);
        re[i] = (s * w) as f32;
    }
    crate::spectrum::fft(&mut re, &mut im);
    let (mut lo, mut hi) = (0.0f64, 0.0f64);
    for k in 1..N / 2 {
        let f = k as f64 * FS / N as f64;
        let (a, b) = (re[k] as f64, im[k] as f64);
        let e = a * a + b * b;
        if f < SPLIT {
            lo += e;
        } else if f < TOP {
            hi += e;
        }
    }
    (10.0 * math::log10(lo), 10.0 * math::log10(hi))
}

/// Candidate 18 at candidate 19's level (`output` trimmed 0.77 dB, `DSP_VERSION` 24): what the
/// tests below compare with, so they hold the voicing's change and not the level's.
fn c18_level() -> Voicing {
    let mut v = Voicing::c18();
    v.output = Voicing::shipped().output;
    v
}

/// The law: the least-squares slope of the high band on the low one across [`VELS`].
fn law(v: Voicing, key: u8) -> f64 {
    let pts: Vec<(f64, f64)> = VELS.iter().map(|&vel| bands(v, key, vel)).collect();
    let n = pts.len() as f64;
    let (mx, my) = (
        pts.iter().map(|p| p.0).sum::<f64>() / n,
        pts.iter().map(|p| p.1).sum::<f64>() / n,
    );
    let sxy: f64 = pts.iter().map(|p| (p.0 - mx) * (p.1 - my)).sum();
    let sxx: f64 = pts.iter().map(|p| (p.0 - mx) * (p.0 - mx)).sum();
    sxy / sxx
}

#[test]
fn the_bass_and_the_middle_open_up_with_the_stroke_the_way_a_piano_does() {
    // The voicing lab through the engine, 0-400 ms: C2 2.54, C3 2.39 for candidate 19; 2.20,
    // 2.12 for candidate 18; the grands 2.78-3.25 and 2.44-3.39. This test's own FFT read 0.2's
    // felt at 2.86 and 2.61 against the lab's 2.85 and 2.70: the two agree to a tenth.
    for (key, at_least, gain) in [(36u8, 2.4, 0.25), (48, 2.2, 0.15)] {
        let (now, was) = (law(Voicing::shipped(), key), law(Voicing::c18(), key));
        eprintln!("key {key}: the law {was:.2} (candidate 18) -> {now:.2} (shipped)");
        assert!(
            now >= at_least,
            "key {key}: the law {now:.2} is under {at_least}"
        );
        assert!(
            now - was >= gain,
            "key {key}: the law moved {:.2} from candidate 18's, under {gain}",
            now - was
        );
    }
}

#[test]
fn the_hardest_stroke_is_candidate_18s_and_the_soft_one_louder_not_brighter() {
    // `felt_soft` fades to none by velocity 115 and `vmin` moves the slowest hammer alone, so a
    // stroke at 127 is candidate 18's to the bit.
    for key in [36u8, 48, 60] {
        let (now, was) = (
            bands(Voicing::shipped(), key, 127.0),
            bands(c18_level(), key, 127.0),
        );
        assert_eq!(now, was, "key {key}: the hardest stroke moved");
    }
    // At a fixed velocity the softer felt and the faster slowest hammer nearly cancel in colour
    // (felt_soft 0.5: C2 at velocity 30 -46.4 -> -46.7 dB), and the stroke is louder: the ladder is
    // shorter, so each decibel of it carries more colour. That is the law, and it is *at a matched
    // loudness* that the soft stroke is darker (`docs/round44/chorda-c19.md`). Held here: louder,
    // and not brighter by a decibel.
    for key in [36u8, 48, 60] {
        let (now, was) = (
            bands(Voicing::shipped(), key, 30.0),
            bands(c18_level(), key, 30.0),
        );
        let (bn, bw) = (now.1 - now.0, was.1 - was.0);
        eprintln!(
            "key {key} at 30: under 2 kHz {:+.1} dB, the balance {bw:+.1} -> {bn:+.1} dB",
            now.0 - was.0
        );
        assert!(now.0 > was.0, "key {key}: the soft stroke is not louder");
        assert!(
            bn - bw < 1.0,
            "key {key}: the soft stroke's balance {bw:+.1} -> {bn:+.1} dB"
        );
    }
}

#[test]
fn the_top_octave_is_candidate_18s() {
    // The owner's standing word on C7-C8. `vmin_treble` halves what `vmin` doubled, so the slowest
    // hammer there is candidate 18's to a rounding of its product; `felt_soft` is none there.
    for key in [96u8, 102, 108] {
        for vel in [0.3f32, 0.7, 1.0] {
            let ev = [(0, Ev::On(key, vel, 1))];
            let (nl, nr) = perform(&mut piano_for(Voicing::shipped()), &ev, 24_000, 256, 1);
            let (wl, wr) = perform(&mut piano_for(c18_level()), &ev, 24_000, 256, 1);
            let d: f64 = nl
                .iter()
                .zip(&wl)
                .chain(nr.iter().zip(&wr))
                .map(|(a, b)| {
                    let d = (*a - *b) as f64;
                    d * d
                })
                .sum();
            let e: f64 = wl
                .iter()
                .chain(&wr)
                .map(|a| (*a as f64) * (*a as f64))
                .sum();
            assert!(e > 0.0, "key {key} at {vel} made no sound");
            let db = 10.0 * math::log10(d.max(1e-300) / e);
            assert!(
                db < -100.0,
                "key {key} at {vel}: {db:.1} dB from candidate 18's"
            );
        }
    }
}

#[test]
fn the_level_is_trimmed_by_what_the_slowest_hammer_added() {
    // The factory presets on the browser's phrase: +0.77 dB mean from candidate 18 to 19 before
    // the trim (`docs/round44/chorda-c19.md`, *The level*). A gain and nothing else: every other
    // number of the voicing is candidate 18's with 19's spec over it.
    let (now, was) = (Voicing::shipped().output, Voicing::c18().output);
    let db = 20.0 * math::log10(now / was);
    assert!((db + 0.77).abs() < 1e-9, "the trim is {db:+.4} dB");
}
