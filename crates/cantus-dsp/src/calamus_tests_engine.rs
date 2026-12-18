//! Calamus as an instrument: null tests, block-size independence, the pitch and the octave,
//! the session's rate, the fold into the range, the rest.

use super::*;

/// Render `secs` of `c` in blocks of `block`, a note `key` at `vel` (0 … 1) from 0 and
/// released at `off` seconds; the events land where the blocks are cut, whatever their size.
fn render(
    c: &mut Calamus,
    sr: f32,
    key: u8,
    vel: f32,
    off: f64,
    secs: f64,
    block: usize,
) -> Vec<f32> {
    let n = (secs * sr as f64) as usize;
    let off_at = (off * sr as f64) as usize;
    let mut out = vec![0.0f32; n];
    let mut r = vec![0.0f32; n];
    c.note_on(key, vel, 1);
    let mut at = 0;
    while at < n {
        let mut end = (at + block).min(n);
        if at < off_at && end > off_at {
            end = off_at;
        }
        if at == off_at {
            c.note_off(key, 1);
        }
        c.process(&mut out[at..end], &mut r[at..end]);
        at = end;
    }
    out
}

/// The normalised autocorrelation of `x` at `lag` (fractional lags read between samples).
fn nacf(x: &[f32], lag: f64) -> f64 {
    let li = lag.floor() as usize;
    let fr = lag - li as f64;
    let n = x.len() - li - 1;
    let (mut xy, mut xx, mut yy) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let a = x[i] as f64;
        let b = x[i + li] as f64 * (1.0 - fr) + x[i + li + 1] as f64 * fr;
        xy += a * b;
        xx += a * a;
        yy += b * b;
    }
    xy / (xx * yy).sqrt().max(1e-30)
}

/// The pitch near `f_expect` (within a semitone and a half) by the autocorrelation's peak,
/// and the autocorrelation at the expected period and at half of it: a note an octave up
/// reads ~1 at the half period, one an octave down reads low at the period.
fn pitch(x: &[f32], sr: f64, f_expect: f64) -> (f64, f64, f64) {
    let t = sr / f_expect;
    let (lo, hi) = (t / 1.09, t * 1.09);
    let mut best = (t, -2.0);
    let mut lag = lo;
    while lag <= hi {
        let v = nacf(x, lag);
        if v > best.1 {
            best = (lag, v);
        }
        lag += 0.05;
    }
    (sr / best.0, nacf(x, t), nacf(x, t * 0.5))
}

fn cents(a: f64, b: f64) -> f64 {
    1200.0 * crate::math::log2(a / b)
}

fn hz(key: u8) -> f64 {
    440.0 * crate::math::exp2((key as f64 - 69.0) / 12.0)
}

#[test]
fn a_held_note_sounds_its_pitch_in_its_octave_on_both_instruments() {
    for (inst, key) in [(0.0, 61u8), (0.0, 56), (1.0, 50), (1.0, 60)] {
        let mut c = Calamus::new(48_000.0);
        c.set(&Settings {
            instrument: Instrument::from_index(inst),
            ..Settings::default()
        });
        let x = render(&mut c, 48_000.0, key, 64.0 / 127.0, 1.6, 1.6, 256);
        let seg = &x[24_000..72_000];
        let (f, at_t, at_half) = pitch(seg, 48_000.0, hz(key));
        let off = cents(f, hz(key));
        assert!(off.abs() < 8.0, "{inst} {key}: {f:.2} Hz, {off:+.1} cents");
        assert!(at_t > 0.9, "{inst} {key}: nacf at the period {at_t:.3}");
        assert!(
            at_half < 0.8,
            "{inst} {key}: an octave up? nacf at half {at_half:.3}"
        );
    }
}

#[test]
fn the_same_note_at_44_1_khz_sounds_the_same_pitch() {
    let mut c = Calamus::new(44_100.0);
    let x = render(&mut c, 44_100.0, 61, 64.0 / 127.0, 1.6, 1.6, 128);
    let (f, at_t, at_half) = pitch(&x[22_050..66_150], 44_100.0, hz(61));
    assert!(cents(f, hz(61)).abs() < 8.0, "{f:.2} Hz");
    assert!(at_t > 0.9 && at_half < 0.8, "{at_t:.3} {at_half:.3}");
}

#[test]
fn the_output_does_not_depend_on_the_block_size_to_the_bit() {
    for sr in [48_000.0f32, 44_100.0] {
        let mut runs = Vec::new();
        for block in [1usize, 37, 64, 512, 2048] {
            let mut c = Calamus::new(sr);
            runs.push((block, render(&mut c, sr, 61, 0.7, 0.6, 1.0, block)));
        }
        for (b, x) in &runs[1..] {
            assert!(
                x.iter()
                    .zip(&runs[0].1)
                    .all(|(a, b)| a.to_bits() == b.to_bits()),
                "{sr} Hz: block {b} differs from block 1"
            );
        }
        assert!(runs[0].1.iter().any(|v| *v != 0.0));
    }
}

#[test]
fn every_colour_control_at_its_default_is_the_default_to_the_bit() {
    let base = Settings::default();
    let plain = render(
        &mut Calamus::new(48_000.0),
        48_000.0,
        61,
        0.6,
        0.5,
        0.8,
        128,
    );
    let mut c = Calamus::new(48_000.0);
    c.set(&Settings {
        aire_db: 0.0,
        vib_cents: 0.0,
        fine_ct: 0.0,
        transpose_st: 0,
        gain_db: 0.0,
        ..base
    });
    c.set_tuning(&[0.0; 128]);
    c.pitch_bend(0.0);
    let same = render(&mut c, 48_000.0, 61, 0.6, 0.5, 0.8, 128);
    assert!(plain
        .iter()
        .zip(&same)
        .all(|(a, b)| a.to_bits() == b.to_bits()));
    // and each one, moved, changes the sound
    for s in [
        Settings {
            aire_db: 6.0,
            ..base
        },
        Settings {
            vib_cents: 10.0,
            ..base
        },
        Settings {
            fine_ct: 10.0,
            ..base
        },
        Settings {
            gain_db: -6.0,
            ..base
        },
    ] {
        let mut c = Calamus::new(48_000.0);
        c.set(&s);
        let x = render(&mut c, 48_000.0, 61, 0.6, 0.5, 0.8, 128);
        assert!(x != plain, "{s:?}");
    }
}

#[test]
fn the_velocity_is_the_dynamic_soft_to_loud() {
    let rms = |v: f32| {
        let x = render(
            &mut Calamus::new(48_000.0),
            48_000.0,
            61,
            v / 127.0,
            1.0,
            1.0,
            256,
        );
        let s = &x[12_000..48_000];
        (s.iter().map(|v| (*v as f64).powi(2)).sum::<f64>() / s.len() as f64).sqrt()
    };
    let (pp, mf, ff) = (rms(32.0), rms(64.0), rms(112.0));
    assert!(pp < mf && mf < ff, "{pp} {mf} {ff}");
    // the level law's ends, pp −26 and ff −12 LUFS: some 14 dB apart (RMS reads near)
    let span = 20.0 * crate::math::log10(ff / pp);
    assert!((8.0..20.0).contains(&span), "{span:.1} dB");
}

#[test]
fn a_key_below_the_range_is_folded_into_it_by_octaves() {
    let mut c = Calamus::new(48_000.0);
    let x = render(&mut c, 48_000.0, 37, 0.5, 1.6, 1.6, 256);
    let mut t = [0.0f32; tel::LEN];
    c.note_on(37, 0.5, 2);
    c.telemetry(&mut t);
    assert_eq!(t[tel::KEY], 49.0);
    assert_eq!(t[tel::FOLDED], 1.0);
    let (f, _, _) = pitch(&x[24_000..72_000], 48_000.0, hz(49));
    assert!(cents(f, hz(49)).abs() < 8.0, "{f:.2}");
}

#[test]
fn an_unmapped_key_plays_nothing_and_a_released_note_comes_to_rest() {
    let mut c = Calamus::new(48_000.0);
    let mut map = [0.0f32; 128];
    map[61] = f32::NAN;
    c.set_tuning(&map);
    let x = render(&mut c, 48_000.0, 61, 0.6, 0.1, 0.5, 256);
    assert!(x.iter().all(|v| *v == 0.0));
    assert!(c.at_rest());
    let mut c = Calamus::new(48_000.0);
    let x = render(&mut c, 48_000.0, 61, 0.6, 0.5, 4.0, 256);
    assert!(c.at_rest(), "still sounding 3.5 s after the release");
    assert!(x[3 * 48_000..].iter().all(|v| *v == 0.0));
}

#[test]
fn a_new_note_tongues_the_last_one_shut() {
    let mut c = Calamus::new(48_000.0);
    let (mut l, mut r) = (vec![0.0f32; 24_000], vec![0.0f32; 24_000]);
    c.note_on(61, 0.6, 1);
    c.process(&mut l, &mut r);
    c.note_on(66, 0.6, 2);
    let (mut l, mut r) = (vec![0.0f32; 48_000], vec![0.0f32; 48_000]);
    c.process(&mut l, &mut r);
    let mut t = [0.0f32; tel::LEN];
    c.telemetry(&mut t);
    assert_eq!(t[tel::KEY], 66.0);
    let (f, at_t, _) = pitch(&l[12_000..], 48_000.0, hz(66));
    assert!(
        cents(f, hz(66)).abs() < 8.0 && at_t > 0.9,
        "{f:.2} {at_t:.3}"
    );
}
