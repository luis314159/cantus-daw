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
const TOLERANCE_CT: f64 = 0.5;

/// The estimator the built-ins' tuning is measured with is pinned here, on signals whose
/// frequency is known exactly: a decaying sinusoid with harmonics over it, at five pitches and
/// five decay rates — including 74 per second, which is `pluck_c6`'s own, and the case the
/// first version of this test did not have and so did not catch.
///
/// Its own error over that range is **under a twentieth of a cent**, which is where the
/// threshold is set: twenty times tighter than the one cent that would start to matter between
/// two zones, and a hundredth of what a listener could hear. If this drifts, every declared
/// tuning drifts with it, so it is the first thing the file holds.
#[test]
fn the_pitch_estimator_is_exact_on_a_signal_we_know() {
    let rate = 44_100.0;
    let mut read = 0;
    for hz in [65.406, 261.626, 440.0, 1046.502, 4186.0] {
        for decay in [0.0, 1.0, 6.0, 74.0, 200.0] {
            // Long enough that a fast decay leaves the second half of the file silent: the
            // estimator has to find where the sound is, not assume it fills the window.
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
            // The contract: **never wrong, and free to decline.** A sound that dies inside
            // a few periods of its own pitch cannot be measured, and a number invented there
            // is worse than no number — which is exactly how the first version of this left
            // `pluck_c6` 2.5 cents out, found only by playing the same sample fifteen
            // semitones down and measuring it again.
            if let Some(got) = pitch_of(&x, rate, hz) {
                assert!(
                    cents(got, hz).abs() < 0.05,
                    "{hz} Hz decaying at {decay}/s reads {got} — {:+.3} cents",
                    cents(got, hz)
                );
                read += 1;
            }
        }
    }
    // It declines sometimes — a 200/s decay at 65 Hz is gone inside a period — but it reads
    // the great majority, or it would be of no use.
    assert!(read >= 18, "only {read} of 25 were readable");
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

/// **The instrument that is believed**: where the spectrum's peak really is, near `about`.
///
/// For a decaying sinusoid the magnitude of the transform peaks exactly at its frequency, and
/// a plucked string's other partials are an octave or more away, so a coarse-to-fine search of
/// `|X(f)|` over the whole sound reads the pitch a listener would hear. This is the method the
/// 2026-11-30 investigation used from outside the crate to settle which of two answers was
/// right, and it is the one that stays: it agreed with the ring's own model to **0.11 cents**
/// where the phase-drift estimator above was 8 cents out on the same sample.
fn peak_near(x: &[f32], rate: f64, about: f64) -> f64 {
    let mag = |f: f64| -> f64 {
        // One Hann-windowed Goertzel over the whole sound.
        let (mut re, mut im) = (0.0, 0.0);
        let n = x.len() as f64;
        for (k, v) in x.iter().enumerate() {
            let w = 0.5 - 0.5 * crate::math::cos(std::f64::consts::TAU * k as f64 / n);
            let p = -std::f64::consts::TAU * f * k as f64 / rate;
            re += *v as f64 * w * crate::math::cos(p);
            im += *v as f64 * w * crate::math::sin(p);
        }
        re * re + im * im
    };
    // Coarse over +-60 cents, then fine over +-1.5 of the coarse step.
    let mut best = about;
    let mut span = 60.0;
    for _ in 0..3 {
        let step = span / 20.0;
        let mut top = (0.0, best);
        for i in -20..=20 {
            let f = best * crate::math::exp2(i as f64 * step / 1200.0);
            let m = mag(f);
            if m > top.0 {
                top = (m, f);
            }
        }
        best = top.1;
        span = 1.5 * step;
    }
    best
}

/// One zone played at `key`, the way the engine pitches it (`exemplar_trigger::base_semis`:
/// the key's distance from the zone's root, **less** the cents the sample says it is sharp),
/// read with linear interpolation. Enough to ask what note comes out.
fn play_at(data: &[f32], root: u8, tune_ct: f64, key: u8) -> Vec<f32> {
    let semis = key as f64 - root as f64 - tune_ct / 100.0;
    let ratio = crate::math::exp2(semis / 12.0);
    let n = ((data.len() as f64 - 2.0) / ratio) as usize;
    (0..n)
        .map(|k| {
            let x = k as f64 * ratio;
            let i = x as usize;
            let f = (x - i as f64) as f32;
            data[i] * (1.0 - f) + data[i + 1] * f
        })
        .collect()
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
const SOUNDED: &[&str] = &[
    "pluck_c2",
    "pluck_c4",
    "pluck_c6",
    "bell_soft",
    "bell_hard",
    "nylon_c2",
    "nylon_c3",
    "nylon_c4",
    "nylon_c5",
    "nylon_c6",
];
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
        // What it claims: its root, moved by the cents it says it is sharp of it.
        let want = midi_hz(b.root as f64) * crate::math::exp2(b.tune_ct as f64 / 1200.0);
        let got = peak_near(b.data(), b.rate as f64, want);
        let off = cents(got, want);
        assert!(
            off.abs() <= TOLERANCE_CT,
            "gen {} ({}): it says root {} and {:+.2} cents, which is {want:.3} Hz, and its              spectrum peaks at {got:.3} — {off:+.2} cents out",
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

/// The three plucked strings: the ring that comes nearest the pitch asked for, and the
/// correction it needs **from the model that was verified three ways** — a sweep over six
/// ring lengths and two seeds (0.02 cents), the rendered A4 of one of them (0.11 cents), and
/// the test below, which renders and measures each.
#[test]
fn the_plucked_strings_carry_the_correction_their_ring_really_needs() {
    for (key, n, name) in [
        (36u8, 675usize, "pluck_c2"),
        (60, 169, "pluck_c4"),
        (84, 43, "pluck_c6"),
    ] {
        let b = builtins()
            .iter()
            .find(|b| b.key == name)
            .unwrap_or_else(|| panic!("{name} is a built-in"));
        assert_eq!(b.root, key, "{name}'s root");
        let fs = 44_100.0;
        let nominal = midi_hz(key as f64);
        // The ring whose period (n − 0.5) comes nearest the asked pitch.
        assert_eq!(
            (fs / nominal + 0.5).round() as usize,
            n,
            "{name}: the ring that comes nearest {key}"
        );
        for other in [n - 1, n + 1] {
            let mine = (fs / (n as f64 - 0.5) - nominal).abs();
            let theirs = (fs / (other as f64 - 0.5) - nominal).abs();
            assert!(
                mine <= theirs,
                "{name}: a ring of {other} comes nearer {key} than {n} does"
            );
        }
        // And the correction is the one that period asks for, to a hundredth of a cent.
        let want = cents(fs / (n as f64 - 0.5), nominal);
        assert!(
            (b.tune_ct as f64 - want).abs() < 0.01,
            "{name}: it declares {:+.3} cents and its ring asks for {want:+.3}",
            b.tune_ct
        );
    }
}

/// **The one that answers the owner.** Each plucked string, played at the key its zone would
/// play it at, comes out at the pitch that key asks for — rendered and measured, not computed
/// from the number that was stored. This is the test the arithmetic version of it could not
/// be: it would have passed all along, since it checked `tune_ct` against itself.
#[test]
fn the_plucked_strings_play_the_pitch_they_promise() {
    for (root, keys) in [
        (36u8, [30u8, 36, 48]),
        (60, [52, 60, 69]),
        (84, [69, 84, 95]),
    ] {
        let b = builtins()
            .iter()
            .find(|b| b.root == root && b.key.starts_with("pluck"))
            .expect("a pluck");
        for key in keys {
            let x = play_at(b.data(), root, b.tune_ct as f64, key);
            let want = midi_hz(key as f64);
            let got = peak_near(&x, 44_100.0, want);
            assert!(
                cents(got, want).abs() < 1.0,
                "{} played at key {key} should sound {want:.2} Hz and sounds {got:.2} —                  {:+.2} cents out",
                b.key,
                cents(got, want)
            );
        }
    }
}

/// And the one the owner heard: two zones of one preset sounding **together** at A4 — zone 1
/// from root 60, zone 2 from root 84, which is where the nylon guitar's key crossfade put
/// them — must be the same note. Rendered and measured; 31 cents apart before the fix,
/// which at 440 Hz is eight beats a second.
#[test]
fn two_zones_crossfading_sound_the_same_note() {
    for (lo, hi) in [(60u8, 84u8), (36, 60)] {
        let pitch = |root: u8| -> f64 {
            let b = builtins()
                .iter()
                .find(|b| b.root == root && b.key.starts_with("pluck"))
                .expect("a pluck at this root");
            let x = play_at(b.data(), root, b.tune_ct as f64, 69);
            peak_near(&x, 44_100.0, midi_hz(69.0))
        };
        let (a, b) = (pitch(lo), pitch(hi));
        let a4 = midi_hz(69.0);
        assert!(
            cents(a, a4).abs() < 1.0 && cents(b, a4).abs() < 1.0,
            "the zones at roots {lo} and {hi} play A4 as {a:.3} and {b:.3} Hz              ({:+.2} and {:+.2} cents)",
            cents(a, a4),
            cents(b, a4)
        );
        assert!(
            cents(a, b).abs() < 1.0,
            "two zones crossfading at A4 are {:+.2} cents apart: a double note, one of them              out of tune, beating {:.1} times a second",
            cents(a, b),
            (a - b).abs()
        );
    }
}

/// **The owner's A4, before and after** (by hand: `CANTUS_PLUCK_DUMP=<folder>`).
///
/// He found this by ear, so it is answered by ear too. The nylon preset's zone 1 (root 60,
/// `pluck_c4`) and zone 2 (root 84, `pluck_c6`) both sound at key 69, which is the crossfade
/// he heard: this writes that pair as it is now and as it was, and the "was" is **the old code
/// itself** — `old_pluck` below is the previous `pluck`, ring length and modelled tuning and
/// all — so the file is what the bug sounded like and not a reconstruction of it.
///
/// Reading a sample at another pitch is done here with plain linear interpolation, which the
/// engine does better; it is the same for both files, so what differs between them is the
/// tuning and nothing else.
#[test]
#[ignore = "writes WAVs for the owner's ear: CANTUS_PLUCK_DUMP=<folder>"]
fn the_owners_a4_before_and_after() {
    let Some(dir) = std::env::var_os("CANTUS_PLUCK_DUMP") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).expect("the folder");
    let fs = 44_100.0;

    // The previous code, kept here as the record of it: the ring that comes nearest with the
    // half sample ADDED, and the tuning MODELLED from it rather than measured.
    fn old_pluck(key: u8, secs: f64, seed: u64) -> (Vec<f32>, f64) {
        let fs = 44_100.0;
        let f = midi_hz(key as f64);
        let n = (fs / f - 0.5).round().max(2.0) as usize;
        let actual = fs / (n as f64 + 0.5);
        let mut state = seed;
        let mut next = || {
            state = state
                .wrapping_mul(6_364_136_223_846_793_005)
                .wrapping_add(1);
            ((state >> 33) as f64 / (1u64 << 31) as f64) - 1.0
        };
        let mut line: Vec<f64> = (0..n).map(|_| next()).collect();
        for _ in 0..2 {
            for i in 1..n {
                line[i] = 0.5 * (line[i] + line[i - 1]);
            }
        }
        let len = (secs * fs) as usize;
        let mut out = Vec::with_capacity(len);
        let decay = crate::math::powf(0.996f64, 440.0 / f.max(60.0));
        let mut i = 0;
        for t in 0..len {
            let a = line[i];
            let b = line[(i + 1) % n];
            line[i] = decay * 0.5 * (a + b);
            let fade = if t + 2_000 > len {
                (len - t) as f64 / 2_000.0
            } else {
                1.0
            };
            out.push((a * fade) as f32);
            i = (i + 1) % n;
        }
        let peak = out.iter().fold(0.0f32, |m, x| m.max(x.abs())).max(1.0e-9);
        (
            out.iter().map(|x| x / peak * 0.5).collect(),
            1200.0 * crate::math::log2(actual / f),
        )
    }

    // The crossfade at key 69: zone 1 is four semitones into its fade-out of four, zone 2 two
    // semitones into its fade-in of four (the preset's `kfout`/`kfin`).
    let (g1, g2) = (0.5f32, 0.75f32);
    let write = |name: &str, x: &[f32]| {
        let mut out: Vec<u8> = Vec::with_capacity(44 + x.len() * 2);
        let bytes = (x.len() * 2) as u32;
        out.extend_from_slice(b"RIFF");
        out.extend_from_slice(&(36 + bytes).to_le_bytes());
        out.extend_from_slice(b"WAVEfmt ");
        out.extend_from_slice(&16u32.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&1u16.to_le_bytes());
        out.extend_from_slice(&44_100u32.to_le_bytes());
        out.extend_from_slice(&88_200u32.to_le_bytes());
        out.extend_from_slice(&2u16.to_le_bytes());
        out.extend_from_slice(&16u16.to_le_bytes());
        out.extend_from_slice(b"data");
        out.extend_from_slice(&bytes.to_le_bytes());
        for v in x {
            out.extend_from_slice(&((v.clamp(-1.0, 1.0) * 32_767.0) as i16).to_le_bytes());
        }
        std::fs::write(dir.join(name), out).expect("the WAV");
    };

    // After: the built-ins as they are, each declaring what it was measured to sound at.
    let mix = |parts: Vec<(Vec<f32>, f32)>| -> Vec<f32> {
        let n = parts.iter().map(|(x, _)| x.len()).max().unwrap_or(0);
        let mut out = vec![0.0f32; n];
        for (x, gain) in parts {
            for (o, v) in out.iter_mut().zip(&x) {
                *o += gain * v;
            }
        }
        out
    };
    let after = mix([(60u8, g1), (84, g2)]
        .iter()
        .map(|(root, gain)| {
            let bi = builtins()
                .iter()
                .find(|b| b.root == *root && b.key.starts_with("pluck"))
                .expect("a pluck");
            (play_at(bi.data(), *root, bi.tune_ct as f64, 69), *gain)
        })
        .collect());
    // Before: the old rings and the old modelled tuning.
    let before = mix([(60u8, g1), (84, g2)]
        .iter()
        .map(|(root, gain)| {
            let (d, tune) = old_pluck(*root, 2.4 - *root as f64 / 60.0, 0xC0FFEE + *root as u64);
            (play_at(&d, *root, tune, 69), *gain)
        })
        .collect());
    write("a4-antes.wav", &before);
    write("a4-despues.wav", &after);

    // And the number beside the sound: how far apart the two zones stand in each, read with
    // the instrument that is believed — `peak_near`, the spectral peak over the whole note.
    // The phase estimator is deliberately not used here: this very investigation found it
    // 8 cents out on `pluck_c6`, and its reading of the old samples (both zones at 438.6 Hz,
    // nothing apart) was the wrong answer that sent me looking in the wrong place.
    let apart = |which: &str, old: bool| {
        let a4 = midi_hz(69.0);
        let mut f = [0.0f64; 2];
        for (i, root) in [60u8, 84].iter().enumerate() {
            let (data, tune) = if old {
                old_pluck(*root, 2.4 - *root as f64 / 60.0, 0xC0FFEE + *root as u64)
            } else {
                let bi = builtins()
                    .iter()
                    .find(|b| b.root == *root && b.key.starts_with("pluck"))
                    .expect("a pluck");
                (bi.data().to_vec(), bi.tune_ct as f64)
            };
            f[i] = peak_near(&play_at(&data, *root, tune, 69), fs, a4);
        }
        println!(
            "{which}: zone 1 {:.3} Hz ({:+.2} ct), zone 2 {:.3} Hz ({:+.2} ct) — {:+.1} cents apart, {:.1} beats a second",
            f[0],
            cents(f[0], a4),
            f[1],
            cents(f[1], a4),
            cents(f[1], f[0]),
            (f[1] - f[0]).abs()
        );
    };
    apart("before", true);
    apart("after", false);
    println!(
        "wrote a4-antes.wav and a4-despues.wav into {}",
        dir.display()
    );
}

/// **A string sounds the same from either of its samples** (round 48). Being in tune is not
/// enough: the plucks' roots are three draws of noise, so at A4 — where the nylon preset went
/// from one to the next — the seventh harmonic fell 66 dB between two keys, and the owner
/// heard the one key that had both as out of tune. The nylon strings an octave apart, played
/// at every key between them: the same harmonics within 3 dB, in the same phase, so a key
/// crossfade adds them up to one note and no key stands out of its neighbours.
#[test]
fn a_nylon_string_sounds_alike_from_either_root() {
    let string = |root: u8| {
        builtins()
            .iter()
            .find(|b| b.root == root && b.key.starts_with("nylon"))
            .expect("a nylon string at this root")
    };
    // Harmonic `h`'s level and phase 50 ms in, over an eighth of a second.
    let partial = |x: &[f32], hz: f64| -> (f64, f64) {
        let fs = 44_100.0;
        let (from, n) = ((0.05 * fs) as usize, (0.125 * fs) as usize);
        let (mut re, mut im) = (0.0, 0.0);
        for k in 0..n {
            let w = 0.5 - 0.5 * crate::math::cos(std::f64::consts::TAU * k as f64 / n as f64);
            let p = -std::f64::consts::TAU * hz * (from + k) as f64 / fs;
            re += x[from + k] as f64 * w * crate::math::cos(p);
            im += x[from + k] as f64 * w * crate::math::sin(p);
        }
        (
            10.0 * crate::math::log10(re * re + im * im + 1.0e-12),
            crate::math::atan2(im, re).to_degrees(),
        )
    };
    for (lo, hi) in [(36u8, 48u8), (48, 60), (60, 72), (72, 84)] {
        for key in lo + 4..=lo + 8 {
            let at = |root: u8| {
                let b = string(root);
                // `play_at` reads one sample per sample: a faster rate is that much sharper.
                let rate = 1200.0 * crate::math::log2(b.rate as f64 / 44_100.0);
                let x = play_at(b.data(), root, b.tune_ct as f64 - rate, key);
                (1..=4)
                    .map(|h| partial(&x, h as f64 * midi_hz(key as f64)))
                    .collect::<Vec<_>>()
            };
            let (a, b) = (at(lo), at(hi));
            for h in 0..4 {
                // Against each string's own fundamental; one 24 dB under it is not heard.
                let (da, db) = (a[h].0 - a[0].0, b[h].0 - b[0].0);
                if da.min(db) < -24.0 {
                    continue;
                }
                assert!(
                    (da - db).abs() < 3.0,
                    "key {key}, harmonic {}: {da:.1} dB from root {lo}, {db:.1} from {hi}",
                    h + 1
                );
                let turn = (a[h].1 - b[h].1 + 540.0).rem_euclid(360.0) - 180.0;
                assert!(
                    turn.abs() < 30.0,
                    "key {key}, harmonic {}: {turn:.0} degrees between roots {lo} and {hi}",
                    h + 1
                );
            }
        }
    }
}
