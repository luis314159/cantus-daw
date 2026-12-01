//! What the plate's band field must be. The one that matters is the last:
//! **the statistic the field exists for**, measured on a rendered signal rather than asserted
//! from the settings — a sparse modal bank reads over 20 dB a cell and the recording reads
//! 9–10.5, and the field has to put it there.

use super::{Field, BANDS, FLOOR, TAU};
use crate::math;

const SR: f64 = 48_000.0;

/// Off, and it adds nothing — not approximately, exactly.
#[test]
fn off_adds_nothing() {
    let mut f = Field::new(SR, 0x51E1);
    f.set_on(false);
    for i in 0..4_800 {
        let x = math::sin(0.1 * i as f64) as f32;
        assert_eq!(f.tick(x, 0.5 * x), (0.0, 0.0), "the field spoke while off");
    }
}

/// And from rest, silence in is silence out to the bit: the follower starts at zero, so there is
/// nothing for the noise to be scaled by.
#[test]
fn silence_in_is_silence_out() {
    let mut f = Field::new(SR, 0x51E2);
    for _ in 0..4_800 {
        assert_eq!(f.tick(0.0, 0.0), (0.0, 0.0));
    }
}

/// A band with nothing left in it falls silent: feed it, stop, and the field goes away with the
/// band rather than hissing on.
#[test]
fn a_band_that_has_died_makes_no_noise() {
    let mut f = Field::new(SR, 0x51E3);
    let mut loudest = 0.0f32;
    for i in 0..9_600 {
        let x = math::sin(std::f64::consts::TAU * 1_000.0 * i as f64 / SR) as f32;
        let (a, _) = f.tick(x, x);
        loudest = loudest.max(a.abs());
    }
    assert!(loudest > 1.0e-3, "the field never spoke: {loudest:.2e}");
    // Ten follower time constants of silence, then thirty more. The follower is geometric, so
    // "silent" is a time and this names it: the level falls by `exp(-t/2 tau)` in amplitude, so
    // 40 tau is 1e-9 and 10 tau only 7e-3 - a 20 ms follower does not go quiet in 100 ms, and an
    // earlier version of this test asked it to.
    let mut after = 0.0f32;
    for _ in 0..(10.0 * TAU * SR) as usize {
        let (a, _) = f.tick(0.0, 0.0);
        after = after.max(a.abs());
    }
    // Thirty more of silence go by unmeasured, because the max over a window is the level at
    // its START: measuring from 10 tau reads 7e-3 and says nothing about where it is going.
    for _ in 0..(30.0 * TAU * SR) as usize {
        f.tick(0.0, 0.0);
    }
    let mut late = 0.0f32;
    for _ in 0..(10.0 * TAU * SR) as usize {
        let (a, _) = f.tick(0.0, 0.0);
        late = late.max(a.abs());
    }
    assert!(
        late < 1.0e-6 * loudest,
        "the field is still hissing at {late:.2e} against a peak of {loudest:.2e}"
    );
    assert!(after >= late, "the follower is not falling");
}

/// **The floor is the level that was measured.** A tone at a band's own centre, held until the
/// follower has settled, and the field's output measured against it: it must come out at the
/// measured dB for that band, which is what every number in this file is for.
#[test]
fn the_floor_is_the_level_that_was_measured() {
    let mut worst = 0.0f64;
    for &(hz, want, _) in FLOOR {
        if hz > 0.45 * SR {
            continue;
        }
        let mut f = Field::new(SR, 0x51E4);
        let n = (2.0 * SR) as usize;
        let mut sig = 0.0f64;
        let mut got = 0.0f64;
        for i in 0..n {
            let x = math::sin(std::f64::consts::TAU * hz * i as f64 / SR) as f32;
            let (a, _) = f.tick(x, 0.0);
            // The first half is the follower settling; the second is the measurement.
            if i >= n / 2 {
                sig += x as f64 * x as f64;
                got += a as f64 * a as f64;
            }
        }
        let db = 10.0 * math::log10(got / sig);
        // A tone sits at one band's centre and leaks into its neighbours, which read it through
        // their own skirts and add their own noise, so the measured floor comes out a little over
        // the band's own. 3 dB is the room for that; 6 would hide a wrong table.
        let err = db - want as f64;
        worst = worst.max(err.abs());
        assert!(
            err.abs() < 3.0,
            "at {hz:.0} Hz the field plays {db:.1} dB under the tone where the measurement says \
             {want:.1}"
        );
    }
    println!("the floor is within {worst:.1} dB of the measured table at every band centre");
}

/// How it was chunked cannot change one bit.
#[test]
fn block_size_does_not_change_one_bit() {
    let force: Vec<f32> = (0..24_000)
        .map(|i| {
            let t = i as f64 / SR;
            (math::exp(-3.0 * t) * math::sin(std::f64::consts::TAU * 700.0 * t)) as f32
        })
        .collect();
    let render = |block: usize| -> Vec<f32> {
        let mut f = Field::new(SR, 0x51E5);
        let mut out = Vec::with_capacity(force.len());
        let mut i = 0;
        while i < force.len() {
            let n = block.min(force.len() - i);
            for k in 0..n {
                let (a, b) = f.tick(force[i + k], 0.5 * force[i + k]);
                out.push(a + b);
            }
            i += n;
        }
        out
    };
    let want = render(force.len());
    assert!(
        want.iter().any(|v| *v != 0.0),
        "the reference render is silent"
    );
    for block in [1usize, 7, 64, 480, 4_096] {
        assert_eq!(
            render(block),
            want,
            "a block of {block} renders different bits"
        );
    }
}

/// The same salt is the same field; another salt is another one. (The platform half is
/// `cantus_dsp::math` and integer arithmetic only, which the crate's clippy rule enforces.)
#[test]
fn the_same_salt_is_the_same_field() {
    let go = |salt: u64| -> Vec<f32> {
        let mut f = Field::new(SR, salt);
        (0..4_800)
            .map(|i| {
                let x = math::sin(std::f64::consts::TAU * 900.0 * i as f64 / SR) as f32;
                f.tick(x, x).0
            })
            .collect()
    };
    assert_eq!(go(0x51E6), go(0x51E6), "one salt gave two fields");
    assert_ne!(go(0x51E6), go(0x51E7), "two salts gave one field");
}

/// The bands cover what was measured, at the resolution the drums' field uses.
#[test]
fn the_bands_cover_the_measured_range() {
    let f = Field::new(SR, 1);
    assert_eq!(f.bands(), BANDS, "a band was dropped at 48 kHz");
    // 44.1 kHz keeps them all too (the top band is 12.7 kHz, under 0.45 of the rate); 22.05 kHz
    // has to drop some, and dropping rather than aliasing is the point.
    assert_eq!(Field::new(44_100.0, 1).bands(), BANDS);
    assert!(Field::new(22_050.0, 1).bands() < BANDS);
}

/// **The one that matters.** The statistic the field exists for, measured on a rendered signal:
/// the standard deviation of `10 log10 |X|²` over a 50 Hz cell, which is 5.57 dB for a dense
/// complex-Gaussian field, **20–23 dB** for the round's modal bank alone and **9–10.5** on
/// DRSKit's ride. The field has to move it from the first to the second.
///
/// The spectrum is read by Goertzel at the cell's own resolution rather than by an FFT, so this
/// test owes nothing to a transform library.
#[test]
fn the_field_puts_the_late_spectrum_where_the_recording_is() {
    let secs = 3.0;
    let start = 0.8;
    let n = ((start + secs) * SR) as usize;
    // A band of the plate's own shape: pairs every 22.86 Hz split 0.86, levels scattered 8.4 dB,
    // T60 13 s with the measured factor-2.2 spread. Drawn from a count, as the crate does.
    let draw = |i: u64| -> f64 {
        let mut z = i
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .wrapping_add(0x1234_5678_9ABC_DEF0);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    };
    let mut modes: Vec<(f64, f64, f64)> = Vec::new();
    let mut k = 0u64;
    let mut c = 700.0;
    while c < 1_500.0 {
        let f0 = c + 0.4 * 22.86 * (2.0 * draw(k) - 1.0);
        for s in [-0.43, 0.43] {
            k += 1;
            let amp = math::exp(8.4 / 8.6859 * (draw(k + 7_000) - 0.5) * 2.0);
            k += 1;
            let t60 = 13.0 * math::exp(math::ln(2.2) / 0.8 * (draw(k + 9_000) - 0.5));
            modes.push((f0 + s, amp, t60));
        }
        k += 1;
        c += 22.86;
    }
    let bank: Vec<f32> = (0..n)
        .map(|i| {
            let t = i as f64 / SR;
            let mut y = 0.0;
            for (f0, a, t60) in &modes {
                y += a * math::exp(-6.9078 * t / t60) * math::sin(std::f64::consts::TAU * f0 * t);
            }
            (y / modes.len() as f64) as f32
        })
        .collect();
    let mut f = Field::new(SR, 0x51E8);
    let with: Vec<f32> = bank
        .iter()
        .map(|x| {
            let (a, _) = f.tick(*x, 0.0);
            *x + a
        })
        .collect();
    // The cell: 1 000-1 050 Hz read every 0.33 Hz, which is the resolution a 3 s window has.
    let sd = |x: &[f32]| -> f64 {
        let seg = &x[(start * SR) as usize..];
        let mut v: Vec<f64> = Vec::new();
        let mut hz = 1_000.0;
        while hz < 1_050.0 {
            let w = std::f64::consts::TAU * hz / SR;
            let (mut s1, mut s2) = (0.0f64, 0.0f64);
            let c2 = 2.0 * math::cos(w);
            for (i, z) in seg.iter().enumerate() {
                // Hann, so one line does not smear over the whole cell.
                let win = 0.5
                    - 0.5 * math::cos(std::f64::consts::TAU * i as f64 / (seg.len() - 1) as f64);
                let s0 = *z as f64 * win + c2 * s1 - s2;
                s2 = s1;
                s1 = s0;
            }
            let mag2 = s1 * s1 + s2 * s2 - c2 * s1 * s2;
            v.push(10.0 * math::log10(mag2.max(1e-300)));
            hz += 1.0 / 3.0;
        }
        let mean = v.iter().sum::<f64>() / v.len() as f64;
        (v.iter().map(|z| (z - mean) * (z - mean)).sum::<f64>() / v.len() as f64).sqrt()
    };
    let bare = sd(&bank);
    let fed = sd(&with);
    println!("the late spectrum in a 50 Hz cell: {bare:.1} dB a bank alone, {fed:.1} dB with the field (DRSKit's ride reads 9-10.5, a dense field 5.57)");
    assert!(
        bare > 16.0,
        "the bank alone reads {bare:.1} dB, so this test is not measuring what it claims"
    );
    assert!(
        (7.0..13.0).contains(&fed),
        "with the field the cell reads {fed:.1} dB where the recording reads 9-10.5"
    );
}
