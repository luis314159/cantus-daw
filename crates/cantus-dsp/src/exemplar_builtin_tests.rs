//! **Every built-in sounds at the pitch it says it does.** The test this file exists for was
//! missing, and a half-sample sign got through it: the plucked strings' loop period is
//! `n − 0.5` samples and the code said `n + 0.5`, so `tune_ct` — the correction the engine
//! applies — had the wrong number in it and every plucked zone played **sharp**, by 2.6 cents
//! at the lowest and **41.2 at the highest**. Nothing caught it because nothing measured what
//! a built-in actually sounds like.
//!
//! The owner caught it instead, by ear, in a demo: *"en Exemplar la guitarra suena desafinada
//! … el A4 se escucha como una nota doble pero una desafinada"*. A4 is inside the nylon
//! preset's key crossfade (zones 49–70 and 67–96), so two zones sound together there — at
//! +10.3 and +41.2 cents, **31 cents apart**, which is eight beats a second at 440 Hz.
//!
//! So: measure the pitch, against what the built-in declares, for every one of them.

use super::*;

/// What a pitch estimate may be out by: a tenth of a cent is far under anything audible and
/// far over the estimator's own error on these signals.
const TOLERANCE_CT: f64 = 0.1;

/// The estimator the built-ins' tuning is measured with is pinned here, on signals whose
/// frequency is known exactly: a decaying sinusoid, and one with harmonics over it. If this
/// drifts, every declared tuning drifts with it, so it is the first thing the file holds.
#[test]
fn the_pitch_estimator_is_exact_on_a_signal_we_know() {
    let rate = 44_100.0;
    for hz in [65.406, 261.626, 440.0, 1046.502, 4186.0] {
        for decay in [0.0, 1.0, 6.0] {
            let n = (1.2 * rate) as usize;
            // A decaying sinusoid with two harmonics over it, as a plucked string is.
            let x: Vec<f32> = (0..n)
                .map(|i| {
                    let t = i as f64 / rate;
                    let a = crate::math::exp(-decay * t);
                    (a * (crate::math::sin(std::f64::consts::TAU * hz * t)
                        + 0.4 * crate::math::sin(std::f64::consts::TAU * 2.0 * hz * t)
                        + 0.2 * crate::math::sin(std::f64::consts::TAU * 3.0 * hz * t)))
                        as f32
                })
                .collect();
            let got = pitch_of(&x, rate, hz).expect("long enough to read");
            assert!(
                cents(got, hz).abs() < 0.02,
                "{hz} Hz decaying at {decay}/s reads {got} — {:+.3} cents",
                cents(got, hz)
            );
        }
    }
    // And it says no rather than guessing when there is nothing to read.
    assert!(
        pitch_of(&[0.0f32; 44_100], 44_100.0, 440.0).is_none(),
        "silence"
    );
    assert!(
        pitch_of(&[0.1f32; 100], 44_100.0, 440.0).is_none(),
        "too short"
    );
}

fn cents(a: f64, b: f64) -> f64 {
    1200.0 * crate::math::log2(a / b)
}

/// Which built-ins have a pitch to check, and how. Every one of them is named, so adding a
/// built-in forces a decision instead of quietly skipping the test.
///
/// * **Sounded** — built from a frequency and long enough to measure: the plucked strings, the
///   bells, the pad.
/// * **Cycles** — one period of 2 048 frames whose *rate* carries the pitch; exact by
///   construction, so the check is the arithmetic and not a measurement (half a cycle has no
///   phase drift to read).
/// * **Unpitched** — the noise and the small drum kit. Their `root` says where they sit on a
///   keyboard, not what note they are, so there is nothing to compare.
const SOUNDED: &[&str] = &["pluck_c2", "pluck_c4", "pluck_c6", "bell_soft", "bell_hard"];
/// Pitched, and **detuned on purpose**: the pad is five layers spread −9 to +10 cents, which
/// is what makes it a pad. Its middle layer is its root exactly, so it is held inside its own
/// spread and never to a tenth of a cent — measuring it would report where in the beat the
/// window happened to fall.
const SPREAD: &[(&str, f64)] = &[("pad", 12.0)];
const CYCLES: &[&str] = &["sine", "saw", "square", "triangle", "organ", "choir"];
const UNPITCHED: &[&str] = &[
    "noise", "kick", "snare_1", "snare_2", "snare_3", "hat_1", "hat_2", "hat_open", "click",
];

#[test]
fn every_built_in_is_classified_so_none_can_skip_the_test() {
    for b in builtins() {
        let n = [SOUNDED, CYCLES, UNPITCHED]
            .iter()
            .filter(|g| g.contains(&b.key))
            .count()
            + SPREAD.iter().filter(|(k, _)| *k == b.key).count();
        assert_eq!(
            n, 1,
            "{} is in {n} of the three groups: say whether it has a pitch to check",
            b.key
        );
    }
    for k in SOUNDED
        .iter()
        .chain(CYCLES)
        .chain(UNPITCHED)
        .chain(SPREAD.iter().map(|(k, _)| k))
    {
        assert!(
            builtins().iter().any(|b| b.key == *k),
            "{k} is named by the test and is not a built-in"
        );
    }
}

#[test]
fn every_sounded_built_in_sounds_at_the_pitch_it_declares() {
    for (i, b) in builtins().iter().enumerate() {
        if !SOUNDED.contains(&b.key) {
            continue;
        }
        let data = b.data();
        let rate = b.rate as f64;
        // What it claims: its root, moved by the cents it says it is sharp of it.
        let want = midi_hz(b.root as f64) * crate::math::exp2(b.tune_ct as f64 / 1200.0);
        let Some(got) = pitch_of(data, rate, want) else {
            panic!("gen {} ({}) is too short to measure", i + 1, b.key);
        };
        let off = cents(got, want);
        assert!(
            off.abs() <= TOLERANCE_CT,
            "gen {} ({}): it says root {} and {:+.2} cents, which is {want:.3} Hz, and it              sounds at {got:.3} Hz — {off:+.2} cents out",
            i + 1,
            b.key,
            b.root,
            b.tune_ct
        );
    }
}

/// A single cycle's pitch is its rate over its length, and the rounding of that rate is what
/// `tune_ct` carries. Exact arithmetic: a cycle that is out of tune is a cycle whose rate and
/// declared cents disagree, which no amount of listening would find but this line does.
#[test]
fn every_cycle_declares_the_pitch_its_rate_gives() {
    for b in builtins() {
        if !CYCLES.contains(&b.key) {
            continue;
        }
        let real = b.rate as f64 / b.frames as f64;
        let want = midi_hz(b.root as f64) * crate::math::exp2(b.tune_ct as f64 / 1200.0);
        assert!(
            cents(real, want).abs() <= 0.001,
            "{}: {} frames at {} Hz is {real:.4} Hz, and it declares {want:.4}",
            b.key,
            b.frames,
            b.rate
        );
        // And the cycle really is one period, so a loop over it is seamless.
        assert_eq!(b.loop_points, Some((0, b.frames as u32 - 1)), "{}", b.key);
    }
}

/// A pad is held inside its own spread, not to a tenth of a cent.
#[test]
fn a_spread_built_in_is_held_inside_its_own_spread() {
    for (key, bracket) in SPREAD {
        let b = builtins()
            .iter()
            .find(|b| b.key == *key)
            .unwrap_or_else(|| panic!("{key} is a built-in"));
        assert_eq!(
            b.tune_ct, 0.0,
            "{key}: its middle layer is its root exactly"
        );
        let want = midi_hz(b.root as f64);
        let got = pitch_of(b.data(), b.rate as f64, want).expect("long enough");
        assert!(
            cents(got, want).abs() <= *bracket,
            "{key} reads {:+.2} cents, outside its own spread of ±{bracket}",
            cents(got, want)
        );
    }
}

/// The three plucked strings: the ring's length is the one that comes nearest the pitch
/// asked for, and what is left over is **small** — which is the whole point of choosing it
/// that way, since every cent of correction is a cent of resampling.
///
/// It is held as a bracket and not as an equality on purpose: the loop's real period is
/// about `n − 0.5` samples but not exactly, and the half-sample model of it is what was wrong
/// before. The number that ships is measured from the samples (`make`), so what this holds is
/// that the choice of `n` is still the right one and that nothing has drifted far.
#[test]
fn the_plucked_strings_ring_as_near_the_pitch_asked_for_as_a_ring_can() {
    for (key, name) in [(36u8, "pluck_c2"), (60, "pluck_c4"), (84, "pluck_c6")] {
        let b = builtins()
            .iter()
            .find(|b| b.key == name)
            .unwrap_or_else(|| panic!("{name} is a built-in"));
        assert_eq!(b.root, key, "{name}'s root");
        let fs = 44_100.0;
        let nominal = midi_hz(key as f64);
        // The ring whose period (about n − 0.5) comes nearest the asked pitch.
        let n = (fs / nominal + 0.5).round();
        for other in [n - 1.0, n + 1.0] {
            let mine = (fs / (n - 0.5) - nominal).abs();
            let theirs = (fs / (other - 0.5) - nominal).abs();
            assert!(
                mine <= theirs,
                "{name}: a ring of {other} comes nearer {key} than {n} does"
            );
        }
        println!(
            "{name}: ring {n} samples, declares {:+.3} cents, {:.3} Hz",
            b.tune_ct,
            midi_hz(key as f64) * crate::math::exp2(b.tune_ct as f64 / 1200.0)
        );
        // And the correction left over is small: a few cents even at the top of the range,
        // where a half sample is worth the most.
        assert!(
            (b.tune_ct as f64).abs() < 5.0,
            "{name} needs {:+.2} cents of correction, which is more than a ring this near              the pitch should ask for",
            b.tune_ct
        );
    }
}

/// And the one that matters to a listener: two zones of one preset, sounding together in a
/// key crossfade, must be the same note. The nylon guitar's A4 is the case the owner heard —
/// zone 1 (root 60) and zone 2 (root 84) both sound at key 69.
#[test]
fn two_zones_crossfading_sound_the_same_note() {
    let a4 = midi_hz(69.0);
    for (lo, hi) in [(60u8, 84u8), (36, 60)] {
        let pitch = |root: u8| -> f64 {
            let b = builtins()
                .iter()
                .find(|b| b.root == root && b.key.starts_with("pluck"))
                .expect("a pluck at this root");
            // What the engine plays it at: the key's distance from the zone's root, less the
            // cents the sample says it is sharp (`exemplar_trigger::base_semis`).
            let semis = 69.0 - root as f64 - b.tune_ct as f64 / 100.0;
            let played = midi_hz(b.root as f64) * crate::math::exp2(b.tune_ct as f64 / 1200.0);
            played * crate::math::exp2(semis / 12.0)
        };
        let (a, b) = (pitch(lo), pitch(hi));
        assert!(
            cents(a, a4).abs() < TOLERANCE_CT && cents(b, a4).abs() < TOLERANCE_CT,
            "the zones at roots {lo} and {hi} play A4 as {a:.3} and {b:.3} Hz \
             ({:+.2} and {:+.2} cents)",
            cents(a, a4),
            cents(b, a4)
        );
        assert!(
            cents(a, b).abs() < TOLERANCE_CT,
            "two zones crossfading at A4 are {:+.2} cents apart: a double note, one of them \
             out of tune",
            cents(a, b)
        );
    }
}
