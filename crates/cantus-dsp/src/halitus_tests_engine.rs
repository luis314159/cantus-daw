//! Halitus as an instrument: null tests, block-size independence, the pitch and the octave,
//! the session's rate, the fold into the range, the rest.

use super::*;

/// Render `secs` of `c` in blocks of `block`, a note `key` at `vel` (0 … 1) from 0 and
/// released at `off` seconds; the events land where the blocks are cut, whatever their size.
fn render(
    c: &mut Halitus,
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
        let mut c = Halitus::new(48_000.0);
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
    let mut c = Halitus::new(44_100.0);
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
            let mut c = Halitus::new(sr);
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
        &mut Halitus::new(48_000.0),
        48_000.0,
        61,
        0.6,
        0.5,
        0.8,
        128,
    );
    let mut c = Halitus::new(48_000.0);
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
        let mut c = Halitus::new(48_000.0);
        c.set(&s);
        let x = render(&mut c, 48_000.0, 61, 0.6, 0.5, 0.8, 128);
        assert!(x != plain, "{s:?}");
    }
}

#[test]
fn the_velocity_is_the_dynamic_soft_to_loud() {
    let rms = |v: f32| {
        let x = render(
            &mut Halitus::new(48_000.0),
            48_000.0,
            61,
            v / 127.0,
            1.0,
            1.0,
            256,
        );
        let s = &x[12_000..48_000];
        (s.iter().map(|v| (*v as f64) * (*v as f64)).sum::<f64>() / s.len() as f64).sqrt()
    };
    let (pp, mf, ff) = (rms(32.0), rms(64.0), rms(112.0));
    assert!(pp < mf && mf < ff, "{pp} {mf} {ff}");
    // the level law's ends, pp −26 and ff −12 LUFS: some 14 dB apart (RMS reads near)
    let span = 20.0 * crate::math::log10(ff / pp);
    assert!((8.0..20.0).contains(&span), "{span:.1} dB");
}

#[test]
fn a_key_below_the_range_is_folded_into_it_by_octaves() {
    let mut c = Halitus::new(48_000.0);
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
    let mut c = Halitus::new(48_000.0);
    let mut map = [0.0f32; 128];
    map[61] = f32::NAN;
    c.set_tuning(&map);
    let x = render(&mut c, 48_000.0, 61, 0.6, 0.1, 0.5, 256);
    assert!(x.iter().all(|v| *v == 0.0));
    assert!(c.at_rest());
    let mut c = Halitus::new(48_000.0);
    let x = render(&mut c, 48_000.0, 61, 0.6, 0.5, 4.0, 256);
    assert!(c.at_rest(), "still sounding 3.5 s after the release");
    assert!(x[3 * 48_000..].iter().all(|v| *v == 0.0));
}

/// Round 8: a note on a unit that has played and come to rest is the same note, to the bit,
/// as on a new unit. A note tongued shut by the next ends when its reed and its radiation's
/// convolver are quiet; the convolver keeps its block grid's phase while it rests, and the
/// voice's next note did not take it back to the stream's start, so its FFT blocks fell
/// elsewhere and rounded differently (`inst_contract`'s at-rest twin caught it on a random
/// instrument).
#[test]
fn a_note_after_rest_is_a_new_units_note_to_the_bit() {
    for (k1, k2, vel, cut) in [
        (61u8, 66u8, 0.6f32, 14_411),
        (46, 50, 0.4, 9_001),
        (73, 68, 0.9, 20_003),
    ] {
        let mut a = Halitus::new(48_000.0);
        let mut l = vec![0.0f32; cut];
        let mut r = l.clone();
        a.note_on(k1, vel, 1);
        a.process(&mut l, &mut r);
        // the next note tongues the first shut, and is released
        a.note_on(k2, vel, 2);
        let mut l = vec![0.0f32; 12_007];
        let mut r = l.clone();
        a.process(&mut l, &mut r);
        a.note_off(k2, 2);
        for _ in 0..8 {
            let mut l = vec![0.0f32; 48_000];
            let mut r = l.clone();
            a.process(&mut l, &mut r);
        }
        assert!(a.at_rest());
        let mut b = Halitus::new(48_000.0);
        let note = |u: &mut Halitus| {
            let (mut l, mut r) = (vec![0.0f32; 48_000], vec![0.0f32; 48_000]);
            u.note_on(k1, vel, 9);
            u.process(&mut l, &mut r);
            l
        };
        let (x, y) = (note(&mut a), note(&mut b));
        let first = x
            .iter()
            .zip(&y)
            .position(|(p, q)| p.to_bits() != q.to_bits());
        assert_eq!(first, None, "{k1} after {k2}: differs from frame {first:?}");
    }
}

#[test]
fn a_new_note_tongues_the_last_one_shut() {
    let mut c = Halitus::new(48_000.0);
    // round 25: over a held note it would be slurred; with legato off, tongued
    c.set(&Settings {
        legato: false,
        ..Settings::default()
    });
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

/// 5 ms levels (dB) of `x`.
fn levels(x: &[f32]) -> Vec<f64> {
    x.chunks(240)
        .map(|c| {
            10.0 * crate::math::log10(
                c.iter().map(|v| (*v as f64) * (*v as f64)).sum::<f64>() / c.len() as f64 + 1e-20,
            )
        })
        .collect()
}

/// Two notes, the second from 0.75 s, the first released at `off` s (over the second's start
/// when it is later), `legato` on or off.
fn two_notes(legato: bool, off: f64, block: usize) -> Vec<f32> {
    let mut c = Halitus::new(48_000.0);
    c.set(&Settings {
        legato,
        ..Settings::default()
    });
    let n = 96_000;
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    let ev = [(0usize, 0u8), (36_000, 1), ((off * 48_000.0) as usize, 2)];
    let mut at = 0;
    while at < n {
        for &(f, what) in &ev {
            if f == at {
                match what {
                    0 => c.note_on(61, 0.6, 1),
                    1 => c.note_on(63, 0.6, 2),
                    _ => c.note_off(61, 1),
                }
            }
        }
        let mut end = (at + block).min(n);
        for &(f, _) in &ev {
            if f > at && f < end {
                end = f;
            }
        }
        c.process(&mut l[at..end], &mut r[at..end]);
        at = end;
    }
    l
}

/// Round 25: a note that starts while the last is held is slurred — the reed sounds on, so
/// the level never falls as a tongued change's does — and it settles at its own pitch; the
/// first note's release afterwards does not stop it. Its render does not depend on the
/// block size, to the bit.
#[test]
fn a_note_over_a_held_one_is_slurred_and_settles_at_its_pitch() {
    let slur = two_notes(true, 0.8, 64);
    let tongued = two_notes(false, 0.8, 64);
    let dip = |x: &[f32]| {
        let lv = levels(x);
        let before = lv[130..148].iter().sum::<f64>() / 18.0;
        let low = lv[148..170].iter().cloned().fold(f64::INFINITY, f64::min);
        low - before
    };
    let (ds, dt) = (dip(&slur), dip(&tongued));
    assert!(ds > -6.0, "the slur dips {ds:.1} dB");
    assert!(ds > dt + 3.0, "slurred {ds:.1} dB, tongued {dt:.1} dB");
    let (f, at_t, _) = pitch(&slur[48_000..90_000], 48_000.0, hz(63));
    assert!(
        cents(f, hz(63)).abs() < 8.0 && at_t > 0.9,
        "{f:.2} {at_t:.3}"
    );
    let lv = levels(&slur);
    assert!(
        lv[350] > lv[150] - 6.0,
        "the first note's release stopped the slurred one"
    );
    assert!(
        slur == two_notes(true, 0.8, 480),
        "the slur depends on the block size"
    );
}

/// Notes that do not overlap are tongued, legato on or off: the same bits.
#[test]
fn legato_moves_no_note_that_does_not_overlap() {
    assert!(two_notes(true, 0.7, 64) == two_notes(false, 0.7, 64));
}

/// The register guard (round 51): alto A♭3 ff, the note the first table let jump to the
/// octave on six seeds of eight at 8 s, now holds its octave on every one of eight seeds for
/// 8 s; and where the guard acts, the render is still the same at every block size.
#[test]
fn a_low_loud_note_holds_its_octave_on_every_seed() {
    let mut acted = Vec::new();
    for seed in 0..8u32 {
        let mut c = Halitus::new(48_000.0);
        c.set(&Settings {
            seed,
            ..Settings::default()
        });
        let x = render(&mut c, 48_000.0, 56, 112.0 / 127.0, 8.6, 8.6, 512);
        let mut t = [0.0f32; tel::LEN];
        c.telemetry(&mut t);
        acted.push(t[tel::GUARD]);
        for (a, b) in [(1.0, 3.0), (3.0, 5.5), (5.5, 8.0)] {
            let seg = &x[(a * 48_000.0) as usize..(b * 48_000.0) as usize];
            let (f, at_t, at_half) = pitch(seg, 48_000.0, hz(56));
            assert!(
                cents(f, hz(56)).abs() < 8.0 && at_t > 0.9 && at_half < 0.8,
                "seed {seed}, {a}-{b} s: {f:.2} Hz, nacf {at_t:.3} / {at_half:.3} (guard acted {})",
                t[tel::GUARD]
            );
        }
    }
    eprintln!("alto 56 ff: the guard acted {acted:?} times on seeds 0-7");
    // where it acts, the chunking does not matter
    if let Some(seed) = acted.iter().position(|n| *n > 0.0) {
        let s = Settings {
            seed: seed as u32,
            ..Settings::default()
        };
        let mut runs = Vec::new();
        for block in [1usize, 37, 512] {
            let mut c = Halitus::new(48_000.0);
            c.set(&s);
            runs.push(render(&mut c, 48_000.0, 56, 112.0 / 127.0, 8.6, 8.6, block));
        }
        assert!(
            runs[1] == runs[0] && runs[2] == runs[0],
            "seed {seed}: the guard's act depends on the block"
        );
    }
}

/// The guard only listens on a note that keeps its octave: it never acts on the ladder's
/// middle notes.
#[test]
fn the_guard_stays_out_of_notes_that_hold() {
    for (inst, key) in [
        (Instrument::Alto, 61u8),
        (Instrument::Alto, 68),
        (Instrument::Tenor, 55),
    ] {
        for v in [32.0f32, 64.0, 112.0] {
            let mut c = Halitus::new(48_000.0);
            c.set(&Settings {
                instrument: inst,
                ..Settings::default()
            });
            let _ = render(&mut c, 48_000.0, key, v / 127.0, 3.0, 3.0, 256);
            let mut t = [0.0f32; tel::LEN];
            c.telemetry(&mut t);
            assert_eq!(t[tel::GUARD], 0.0, "{inst:?} {key} at {v}");
        }
    }
}

/// The fundamental's share of a held note's harmonics (dB): the DFT at each partial up to 8 kHz
/// over `x`, the first's power re all of theirs.
fn fundamental_share(x: &[f32], sr: f64, f: f64) -> f64 {
    let mut parts = Vec::new();
    let mut h = 1.0;
    while h * f < 8_000.0 {
        let w = 2.0 * std::f64::consts::PI * h * f / sr;
        let (mut re, mut im) = (0.0, 0.0);
        for (i, v) in x.iter().enumerate() {
            let a = w * i as f64;
            re += *v as f64 * crate::math::cos(a);
            im -= *v as f64 * crate::math::sin(a);
        }
        parts.push(re * re + im * im);
        h += 1.0;
    }
    10.0 * crate::math::log10(parts[0] / parts.iter().sum::<f64>())
}

/// Round 13 (v41): the tenor's lowest notes carry their fundamental as their takes do. The
/// calibration curve had lifted it 10-13 dB (fitted while these notes played the octave), and
/// tenor B-flat 2 held it at -2 to -4 dB of its harmonics where 16 takes of SaxTimbre, VCSL
/// and Good-sounds read -10.5 to -17; the octave still holds.
#[test]
fn v41s_tenor_b_flat_2_carries_its_fundamental_as_its_takes_do() {
    let f = hz(46);
    for vel in [64.0f32 / 127.0, 112.0 / 127.0] {
        let mut c = Halitus::new(48_000.0);
        c.set(&Settings {
            instrument: Instrument::Tenor,
            ..Settings::default()
        });
        let x = render(&mut c, 48_000.0, 46, vel, 1.6, 1.6, 256);
        let seg = &x[24_000..72_000];
        let share = fundamental_share(seg, 48_000.0, f);
        assert!(
            (-18.0..-8.0).contains(&share),
            "velocity {vel}: the fundamental {share:+.1} dB of the harmonics"
        );
        let (p, at_t, at_half) = pitch(seg, 48_000.0, f);
        assert!(
            cents(p, f).abs() < 8.0 && at_t > 0.9 && at_half < 0.8,
            "velocity {vel}: {p:.2} Hz, nacf {at_t:.3} / {at_half:.3}"
        );
    }
}

/// Round 30: one reed, one note. A note tongued 60 ms after the last one's note-off stops that
/// note's release (it went on under the new note, and the two summed 5-6 dB over either): the
/// second note peaks no higher than it does alone, and the first one's reed is cut.
#[test]
fn a_tongued_note_stops_the_last_one_s_release() {
    for inst in [Instrument::Alto, Instrument::Tenor] {
        let key = if inst == Instrument::Alto { 69 } else { 60 };
        let s = Settings {
            instrument: inst,
            seed: 13,
            ..Settings::default()
        };
        let sr = 48_000usize;
        let (on2, off1) = ((0.30 * sr as f64) as usize, (0.24 * sr as f64) as usize);
        let n = (0.9 * sr as f64) as usize;
        let mut pair = Halitus::new(48_000.0);
        pair.set(&s);
        let (mut a, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
        pair.note_on(key, 1.0, 1);
        pair.process(&mut a[..off1], &mut r[..off1]);
        pair.note_off(key, 1);
        pair.process(&mut a[off1..on2], &mut r[off1..on2]);
        pair.note_on(key, 1.0, 2);
        pair.process(&mut a[on2..], &mut r[on2..]);
        let mut alone = Halitus::new(48_000.0);
        alone.set(&s);
        let mut b = vec![0.0f32; n - on2];
        let mut rb = vec![0.0f32; n - on2];
        alone.note_on(key, 1.0, 2);
        alone.process(&mut b, &mut rb);
        let peak = |x: &[f32]| x.iter().fold(0.0f32, |m, v| m.max(v.abs())) as f64;
        let db = |x: f64| 20.0 * crate::math::log10(x);
        let (p2, p1) = (peak(&a[on2..]), peak(&b));
        assert!(
            db(p2 / p1) < 0.5,
            "{inst:?}: {:.1} dB over the note alone",
            db(p2 / p1)
        );
        // 50 ms after the second note starts, the first one's sound is the bore ringing out:
        // the pair and the note alone differ by less than the note alone's own level
        let w = (0.05 * sr as f64) as usize..(0.25 * sr as f64) as usize;
        let rms = |x: &[f32]| {
            (x.iter().map(|v| *v as f64 * *v as f64).sum::<f64>() / x.len() as f64).sqrt()
        };
        let diff: Vec<f32> = a[on2..][w.clone()]
            .iter()
            .zip(&b[w.clone()])
            .map(|(x, y)| x - y)
            .collect();
        assert!(
            db(rms(&diff) / rms(&b[w])) < -12.0,
            "{inst:?}: the last note still sounds under the new one"
        );
    }
}
