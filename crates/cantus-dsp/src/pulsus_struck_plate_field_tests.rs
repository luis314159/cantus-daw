//! What the plate's band field must be. The one that matters is the last:
//! **the statistic the field exists for**, measured on a rendered signal rather than asserted
//! from the settings — a sparse modal bank reads over 20 dB a cell and DRSKit's ride reads
//! 9–10.5, and the field has to put it there.
//!
//! The field is driven by the modes' **energy** per band and not by the sound they make, because
//! a band's observed signal beats at 6–9 Hz against its neighbour and a follower that tracks that
//! doubles the shimmer (the owner heard the first version as "muy vibroso"). So these tests drive
//! it the way the bank does: a mean square a band, gathered every [`EVERY`] samples.

use super::super::bank::Bank;
use super::super::Mode;
use super::{band_of, Field, BANDS, EVERY, FLOOR};
use crate::math;

const SR: f64 = 48_000.0;

/// What `read` gives at a band centre, recomputed from the table so a test does not ask the code
/// what the code thinks.
fn floor_at(hz: f64) -> f64 {
    let n = FLOOR.len();
    if hz <= FLOOR[0].0 {
        return FLOOR[0].1 as f64;
    }
    if hz >= FLOOR[n - 1].0 {
        return FLOOR[n - 1].1 as f64;
    }
    for k in 1..n {
        if hz < FLOOR[k].0 {
            let x = math::log2(hz / FLOOR[k - 1].0) / math::log2(FLOOR[k].0 / FLOOR[k - 1].0);
            return FLOOR[k - 1].1 as f64 + x * (FLOOR[k].1 - FLOOR[k - 1].1) as f64;
        }
    }
    FLOOR[n - 1].1 as f64
}

/// Drive one band to a mean square and collect the field's close lane.
fn hold(f: &mut Field, band: usize, ms: f64, secs: f64) -> Vec<f32> {
    let mut near = vec![0.0f32; BANDS];
    let side = vec![0.0f32; BANDS];
    near[band] = ms as f32;
    f.drive(&near, &side);
    (0..(secs * SR) as usize).map(|_| f.tick().0).collect()
}

/// Off, and it adds nothing — not approximately, exactly.
#[test]
fn off_adds_nothing() {
    let mut f = Field::new(SR, 0x51E1);
    f.set_on(false);
    let near = vec![1.0f32; BANDS];
    f.drive(&near, &near);
    for _ in 0..4_800 {
        assert_eq!(f.tick(), (0.0, 0.0), "the field spoke while off");
    }
}

/// Nothing driving it is silence out, to the bit.
#[test]
fn nothing_driving_it_is_silence() {
    let mut f = Field::new(SR, 0x51E2);
    for _ in 0..4_800 {
        assert_eq!(f.tick(), (0.0, 0.0));
    }
}

/// A band whose modes have gone makes no noise: the field leaves with the band rather than
/// hissing on.
#[test]
fn a_band_that_has_died_makes_no_noise() {
    let mut f = Field::new(SR, 0x51E3);
    let out = hold(&mut f, 9, 1.0, 0.2);
    let loudest = out.iter().fold(0.0f32, |m, v| m.max(v.abs()));
    assert!(loudest > 1.0e-3, "the field never spoke: {loudest:.2e}");
    let zero = vec![0.0f32; BANDS];
    f.drive(&zero, &zero);
    // Forty time constants go by unmeasured, because the maximum over a window is the level at
    // its START: measuring from ten would read 7e-3 of the peak and say nothing about where it is
    // going.
    for _ in 0..(40.0 * 0.005 * SR) as usize {
        f.tick();
    }
    let mut late = 0.0f32;
    for _ in 0..4_800 {
        late = late.max(f.tick().0.abs());
    }
    assert!(
        late < 1.0e-6 * loudest,
        "the field is still hissing at {late:.2e} against a peak of {loudest:.2e}"
    );
}

/// **The floor is the level that was measured.** A band driven to a known mean square and the
/// field's own output measured against it. Driven by energy rather than by a tone, nothing leaks
/// between bands, so this is a tight test and not a 3 dB one.
#[test]
fn the_floor_is_the_level_that_was_measured() {
    let mut worst = 0.0f64;
    for i in 0..BANDS {
        let hz = 200.0 * math::exp2(i as f64 / 3.0);
        let want = floor_at(hz);
        let mut f = Field::new(SR, 0x51E4);
        let out = hold(&mut f, i, 1.0, 1.0);
        let keep = &out[out.len() / 2..];
        let got = keep.iter().map(|v| *v as f64 * *v as f64).sum::<f64>() / keep.len() as f64;
        let db = 10.0 * math::log10(got);
        let err = db - want;
        worst = worst.max(err.abs());
        assert!(
            err.abs() < 1.5,
            "at {hz:.0} Hz the field plays {db:.1} dB under the band where the measurement says \
             {want:.1}"
        );
    }
    println!("the floor is within {worst:.2} dB of the measured table in all {BANDS} bands");
}

/// A frequency belongs to one band and the edges meet: no mode falls through and none is counted
/// twice, which is what makes the energy the field is driven by the band's own.
#[test]
fn every_frequency_belongs_to_one_band() {
    assert_eq!(band_of(200.0), Some(0));
    assert_eq!(band_of(100.0), None, "under the field's range");
    assert_eq!(band_of(20_000.0), None, "over it");
    let mut seen = vec![0usize; BANDS];
    let mut hz = 180.0;
    while hz < 14_000.0 {
        if let Some(b) = band_of(hz) {
            seen[b] += 1;
        }
        hz *= 1.000_5;
    }
    assert!(seen.iter().all(|c| *c > 0), "a band got nothing: {seen:?}");
    for i in 1..BANDS {
        // The boundary itself, not a rounded constant times the centre: `200 * 2^((i-1/2)/3)`.
        // A truncated 2^(-1/6) lands a hair under it and then belongs to the band below, which
        // is correct behaviour and a wrong test.
        let edge = 200.0 * math::exp2((i as f64 - 0.5) / 3.0);
        assert_eq!(
            band_of(edge),
            Some(i),
            "the edge at {edge:.1} Hz is not in {i}"
        );
        assert_eq!(
            band_of(edge * 0.999_9),
            Some(i - 1),
            "just under the edge at {edge:.1} Hz falls through"
        );
    }
}

/// How it was chunked cannot change one bit — the energy is gathered on the absolute count.
#[test]
fn block_size_does_not_change_one_bit() {
    let render = |block: usize| -> Vec<f32> {
        let mut f = Field::new(SR, 0x51E5);
        let mut out = Vec::with_capacity(24_000);
        let mut i = 0usize;
        while i < 24_000 {
            let n = block.min(24_000 - i);
            for k in 0..n {
                let s = (i + k) as u64;
                if s.is_multiple_of(EVERY) {
                    let t = s as f64 / SR;
                    let mut near = vec![0.0f32; BANDS];
                    for (b, v) in near.iter_mut().enumerate() {
                        *v = (math::exp(-3.0 * t) / (1.0 + b as f64)) as f32;
                    }
                    f.drive(&near, &near);
                }
                let (a, b) = f.tick();
                out.push(a + b);
            }
            i += n;
        }
        out
    };
    let want = render(24_000);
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

/// The same salt is the same field; another salt is another one. `(salt as u32) | 1` mapped
/// 0x51E6 and 0x51E7 to the same state, so two plates in one kit would have shared a field.
#[test]
fn the_same_salt_is_the_same_field() {
    let go = |salt: u64| -> Vec<f32> {
        let mut f = Field::new(SR, salt);
        hold(&mut f, 9, 1.0, 0.1)
    };
    assert_eq!(go(0x51E6), go(0x51E6), "one salt gave two fields");
    assert_ne!(go(0x51E6), go(0x51E7), "two salts gave one field");
}

/// The bands cover what was measured, at the resolution the drums' field uses.
#[test]
fn the_bands_cover_the_measured_range() {
    assert_eq!(
        Field::new(SR, 1).bands(),
        BANDS,
        "a band was dropped at 48 kHz"
    );
    assert_eq!(Field::new(44_100.0, 1).bands(), BANDS);
    assert!(Field::new(22_050.0, 1).bands() < BANDS);
}

/// **The one that matters.** The statistic the field exists for, measured on a signal rendered
/// through the real bank and the real field: the standard deviation of `10 log10 |X|²` over a
/// 50 Hz cell, which is 5.57 dB for a dense complex-Gaussian field, **20–23 dB** for this round's
/// modal bank alone and **9–10.5** on DRSKit's ride.
///
/// The spectrum is read by Goertzel at the cell's own resolution, so this test owes nothing to a
/// transform library.
#[test]
fn the_field_puts_the_late_spectrum_where_the_recording_is() {
    let secs = 3.0;
    let start = 0.8;
    let n = ((start + secs) * SR) as usize;
    // Drawn from a count, as the crate does.
    let draw = |i: u64| -> f64 {
        let mut z = i
            .wrapping_mul(0x9E37_79B9_7F4A_7C15)
            .wrapping_add(0x1234_5678_9ABC_DEF0);
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        ((z ^ (z >> 31)) >> 11) as f64 / (1u64 << 53) as f64
    };
    // A band of the plate's own shape: pairs every 22.86 Hz split 0.86, T60 13 s with the
    // measured factor-2.2 spread.
    let mut modes: Vec<Mode> = Vec::new();
    let mut k = 0u64;
    let mut c = 700.0;
    while c < 1_500.0 {
        let f0 = c + 0.4 * 22.86 * (2.0 * draw(k) - 1.0);
        for s in [-0.43, 0.43] {
            k += 1;
            let t60 = 13.0 * math::exp(math::ln(2.2) / 0.8 * (draw(k + 9_000) - 0.5));
            modes.push(Mode {
                hz: (f0 + s) as f32,
                sigma: (6.9078 / t60) as f32,
                pair: 0,
                near_db: f32::NAN,
                side_db: f32::NAN,
            });
        }
        k += 1;
        c += 22.86;
    }
    let run = |on: bool| -> Vec<f32> {
        let mut b = Bank::new(&modes, SR);
        for i in 0..b.built() {
            let amp = math::exp(8.4 / 8.6859 * (draw(i as u64 + 7_000) - 0.5) * 2.0);
            b.set_lane(i, amp as f32, 0.0);
            b.set_drive(i, 1.0);
        }
        let mut f = Field::new(SR, 0x51E8);
        f.set_on(on);
        let mut near = vec![0.0f32; BANDS];
        let mut side = vec![0.0f32; BANDS];
        (0..n)
            .map(|i| {
                let force = if i == 0 { 1.0e6 } else { 0.0 };
                let (m, _) = b.step(force);
                if b.gather_now() {
                    b.band_energy(&mut near, &mut side);
                    f.drive(&near, &side);
                }
                m + f.tick().0
            })
            .collect()
    };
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
    let bare = sd(&run(false));
    let fed = sd(&run(true));
    println!(
        "a 50 Hz cell of the late spectrum: {bare:.1} dB from the bank alone, {fed:.1} dB with \
         the field (DRSKit's ride reads 9-10.5, a dense field 5.57)"
    );
    assert!(
        bare > 16.0,
        "the bank alone reads {bare:.1} dB, so this test is not measuring what it claims"
    );
    assert!(
        (7.0..13.0).contains(&fed),
        "with the field the cell reads {fed:.1} dB where the recording reads 9-10.5"
    );
}

/// **The bands add up.** Every band driven to the same energy, and the field's **total** mean
/// square against what the floors say it should be: with band `i` playing noise at amplitude
/// ratio `r_i` from independent draws, the total is `sum r_i^2` and nothing else. One number, no
/// spectral units to get wrong, and it is the invariant a per-band test cannot see — each of
/// those drives one band alone, and what this catches is the nineteen of them adding up wrong.
///
/// Three wrong metrics came before this one and they are worth naming, because each is a trap
/// this project has fallen into before. A **single Goertzel bin** of noise is chi-squared with
/// two degrees of freedom and swings ±5 dB on its own, which read 35 dB of "ripple" that was the
/// measurement — the same trap the round's withdrawn 6 Hz split came out of. **Density at a
/// band's centre** read 18 dB, with the top bands 8 dB low: a band-pass at 12.8 kHz on a 48 kHz
/// rate is 5.8 kHz wide, so its energy is right and spread, and the middle of it reads the
/// spreading. And a hand-rolled **integral of a Goertzel** over each band mixes units and read
/// +27 dB. The field's *shape* is held where it belongs, end to end: the render's third octaves
/// against DRSKit's own, which come out within 1.7-3.4 dB from 250 Hz to 16 kHz with the field in
/// (`plate_field.py`, `pair.py --plate --match --above 160`).
#[test]
fn the_bands_add_up() {
    let mut f = Field::new(SR, 0x51EA);
    let near = vec![1.0f32; BANDS];
    f.drive(&near, &near);
    let n = (4.0 * SR) as usize;
    let x: Vec<f32> = (0..n).map(|_| f.tick().0).collect();
    let got = x[n / 2..]
        .iter()
        .map(|v| *v as f64 * *v as f64)
        .sum::<f64>()
        / (n - n / 2) as f64;
    let mut want = 0.0;
    for i in 0..BANDS {
        let hz = 200.0 * math::exp2(i as f64 / 3.0);
        if hz > 0.45 * SR {
            break;
        }
        want += math::powf(10.0f64, floor_at(hz) / 10.0);
    }
    let db = 10.0 * math::log10(got / want);
    println!(
        "nineteen bands at the same energy: the field's total is {:+.2} dB against the sum of          its floors",
        db
    );
    // Neighbouring bands overlap at about -3 dB each, so a little of each lands inside the next
    // and the total runs slightly over. A decibel and a half is that; three would be the levels
    // not adding.
    assert!(
        db.abs() < 1.5,
        "the field's total is {db:+.2} dB against the sum of its floors: the bands do not add up"
    );
}

/// **The click is the measured share of the band's own modal energy.** Not a level of its own:
/// the share and the strike together fix it, and both the click and the modes are linear in the
/// force, so one set of measured ratios holds for a whisper and for a crash.
///
/// Measured as the energy the click adds, with the tail's own taken out by rendering twice,
/// against `share x modal energy x CLICK_WINDOW`. The share is over the **first millisecond**: a
/// first version of this table calibrated it against a 20 ms Hann-windowed row, which attenuates
/// the first millisecond almost to nothing and so asked for twenty times the energy - the render
/// came out 7-8 dB over in 0-2 ms, with its crest at 22.5 dB where the recording is 16.7 and its
/// attack centroid at 8 950 Hz where the recording is 4 067.
#[test]
fn the_click_is_the_share_that_was_measured() {
    let mut worst = 0.0f64;
    for i in 0..BANDS {
        let hz = 200.0 * math::exp2(i as f64 / 3.0);
        let share = math::powf(10.0f64, super::click_at(hz) / 10.0);
        // Only the bands the click is really for. Where the share is tiny — the ramp from
        // nothing under a kilohertz — the click is a few per cent of the band and what this
        // measurement can resolve is set by the **cross term** between the click and the tail,
        // which has no mean but is larger than the thing being measured. Reading -1.0 dB there is
        // the noise of the method, not the level, so the test does not pretend to hold it.
        if share < 0.1 {
            continue;
        }
        let ms = 1.0f64;
        // The measurement window is long enough to catch the whole ring of the band's filter
        // (a third octave at 1.4 kHz rings about 1.5 ms); the SHARE is over `CLICK_WINDOW`, the
        // first millisecond, which is where a click lives and the only window that can see one.
        // A hundred milliseconds: long enough to hold the whole ring of the lowest band that has
        // a click (a third octave at 1.4 kHz rings about 1.5 ms, but the probe that normalises it
        // integrates 8 192 samples, so the window has to be generous or the test reads the
        // truncation and not the level).
        let n = (0.100 * SR) as usize;
        let go = |strike: bool| -> f64 {
            let mut f = Field::new(SR, 0x51EB);
            if strike {
                f.strike();
            }
            let mut near = vec![0.0f32; BANDS];
            near[i] = ms as f32;
            f.drive(&near, &near);
            (0..n)
                .map(|_| {
                    let v = f.tick().0 as f64;
                    v * v
                })
                .sum()
        };
        let added = go(true) - go(false);
        let want = share * ms * super::CLICK_WINDOW * SR;
        let db = 10.0 * math::log10(added.max(1e-300) / want);
        worst = worst.max(db.abs());
        assert!(
            db.abs() < 1.0,
            "at {hz:.0} Hz the click adds {db:+.2} dB against the share it was measured to be"
        );
    }
    println!("the click is within {worst:.2} dB of its measured share in every band that has one");
}

/// And with no strike it adds nothing: the click is an event, not a level.
#[test]
fn no_strike_is_no_click() {
    let mut a = Field::new(SR, 0x51EC);
    let mut b = Field::new(SR, 0x51EC);
    b.strike();
    let near = vec![1.0f32; BANDS];
    a.drive(&near, &near);
    b.drive(&near, &near);
    let mut differs = false;
    for _ in 0..(0.1 * SR) as usize {
        let (x, _) = a.tick();
        let (y, _) = b.tick();
        if x != y {
            differs = true;
        }
    }
    assert!(
        differs,
        "the strike changed nothing, so this test proves nothing"
    );
    // And a field that is never struck is the tail alone, which `the_bands_add_up` already pins.
    let mut c = Field::new(SR, 0x51EC);
    c.drive(&near, &near);
    let mut d = Field::new(SR, 0x51EC);
    d.drive(&near, &near);
    for _ in 0..4_800 {
        assert_eq!(c.tick(), d.tick(), "two unstruck fields differ");
    }
}
