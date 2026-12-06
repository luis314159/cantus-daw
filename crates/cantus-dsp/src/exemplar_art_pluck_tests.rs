//! r45:roll — the plucked string's techniques (ADR 0171), on Exemplar's own built-in pluck:
//! a note without any plays to the bit as before; each technique measured.

use super::art::{Connect, Pluck};
use super::*;

const FS: f32 = 48_000.0;

fn guitar() -> Exemplar {
    let pluck = builtin::get(builtin::index_of("pluck_c4").unwrap()).unwrap();
    let mut e = Exemplar::new(FS);
    e.set_globals(&Globals {
        amp: [0.1, 0.1, 1_000.0, 1.0, 30.0],
        vel_amp: 0.0,
        ..Globals::default()
    });
    e.put_zone(
        0,
        &ZoneParams {
            lo: 36,
            hi: 84,
            root: 60,
            ..ZoneParams::default()
        },
        &pluck.source(),
    );
    e
}

/// Left channel, in blocks of `block`.
fn render(e: &mut Exemplar, frames: usize, block: usize) -> Vec<f32> {
    let mut out = Vec::with_capacity(frames);
    let (mut l, mut r) = (vec![0.0; block], vec![0.0; block]);
    while out.len() < frames {
        let n = block.min(frames - out.len());
        l[..n].fill(0.0);
        r[..n].fill(0.0);
        e.process(&mut l[..n], &mut r[..n]);
        out.extend_from_slice(&l[..n]);
    }
    out
}

/// One note at `key` with these techniques (none: no call at all), `secs` long.
fn note(key: u8, p: Option<Pluck>, secs: f32, block: usize) -> Vec<f32> {
    let mut e = guitar();
    if let Some(p) = p {
        e.note_pluck(7, p);
    }
    e.note_on(key, 0.8, 7);
    render(&mut e, (secs * FS) as usize, block)
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

/// The share of the signal's energy in its first difference: higher is brighter.
fn brightness(x: &[f32]) -> f32 {
    let d: f32 = x.windows(2).map(|w| (w[1] - w[0]) * (w[1] - w[0])).sum();
    d / x.iter().map(|v| v * v).sum::<f32>().max(1e-20)
}

/// The pitch of a window: the lag between `lo` and `hi` Hz with the highest normalised
/// autocorrelation, refined by a parabola (zero crossings count a plucked string's partials).
fn pitch(x: &[f32], lo: f32, hi: f32, sr: f32) -> f32 {
    let (min_lag, max_lag) = ((sr / hi).floor() as usize, (sr / lo).ceil() as usize);
    let n = x.len().saturating_sub(max_lag + 1);
    let r = |lag: usize| -> f64 {
        let (mut xy, mut xx, mut yy) = (0.0f64, 0.0f64, 0.0f64);
        for i in 0..n {
            let (a, b) = (x[i] as f64, x[i + lag] as f64);
            xy += a * b;
            xx += a * a;
            yy += b * b;
        }
        xy / (xx * yy).sqrt().max(1e-30)
    };
    let (mut best, mut at) = (f64::MIN, min_lag);
    for lag in min_lag..=max_lag {
        let v = r(lag);
        if v > best {
            best = v;
            at = lag;
        }
    }
    let (a, b, c) = (r(at - 1), best, r(at + 1));
    let d = (a - c) / (2.0 * (a - 2.0 * b + c)).min(-1e-12);
    sr / (at as f64 + d.clamp(-0.5, 0.5)) as f32
}

/// The normalised autocorrelation at `hz`'s period over the first 30 ms (as
/// `tools/roll/measure.py`'s clarity): near 1 for a pitched note, near 0 for a click.
fn clarity(x: &[f32], hz: f32, sr: f32) -> f32 {
    let lag = (sr / hz).round() as usize;
    let w = &x[..(0.03 * sr) as usize + lag];
    let (u, v) = (&w[..w.len() - lag], &w[lag..]);
    let (mut uv, mut uu, mut vv) = (0.0f64, 0.0f64, 0.0f64);
    for (a, b) in u.iter().zip(v) {
        let (a, b) = (*a as f64, *b as f64);
        uv += a * b;
        uu += a * a;
        vv += b * b;
    }
    (uv / (uu * vv).sqrt().max(1e-30)) as f32
}

fn hz(key: f32) -> f32 {
    440.0 * crate::math::exp2((key - 69.0) / 12.0)
}

#[test]
fn a_note_without_techniques_plays_to_the_bit_as_before() {
    for block in [64, 37, 512] {
        let before = note(52, None, 1.0, block);
        let empty = note(52, Some(Pluck::default()), 1.0, block);
        assert_eq!(
            before.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
            empty.iter().map(|x| x.to_bits()).collect::<Vec<_>>(),
            "block {block}"
        );
    }
}

#[test]
fn techniques_are_the_same_at_every_block_size() {
    let p = Pluck {
        palm: true,
        bend_ct: 200,
        ..Pluck::default()
    };
    let a = note(52, Some(p), 0.6, 64);
    let b = note(52, Some(p), 0.6, 37);
    assert_eq!(a, b);
}

#[test]
fn a_palm_mute_is_shorter_and_darker() {
    let open = note(45, None, 1.0, 64);
    let pm = note(
        45,
        Some(Pluck {
            palm: true,
            ..Pluck::default()
        }),
        1.0,
        64,
    );
    let w = |x: &[f32], a: f32, b: f32| x[(a * FS) as usize..(b * FS) as usize].to_vec();
    let (o_start, p_start) = (rms(&w(&open, 0.0, 0.05)), rms(&w(&pm, 0.0, 0.05)));
    let (o_late, p_late) = (rms(&w(&open, 0.4, 0.5)), rms(&w(&pm, 0.4, 0.5)));
    // Down at least 20 dB more than the open string by 0.4 s.
    let drop = 20.0 * crate::math::log10((p_late / p_start) / (o_late / o_start));
    assert!(drop < -20.0, "palm mute decays {drop:.1} dB more");
    let (bo, bp) = (
        brightness(&w(&open, 0.0, 0.1)),
        brightness(&w(&pm, 0.0, 0.1)),
    );
    assert!(bp < 0.5 * bo, "darker: {bp:.4} against {bo:.4}");
    // Still the note.
    assert!((pitch(&w(&pm, 0.01, 0.1), hz(40.0), hz(50.0), FS) / hz(45.0) - 1.0).abs() < 0.02);
}

#[test]
fn a_dead_note_is_a_short_pitchless_click() {
    let open = note(45, None, 0.5, 64);
    let dead = note(
        45,
        Some(Pluck {
            dead: true,
            ..Pluck::default()
        }),
        0.5,
        64,
    );
    let peak = dead.iter().fold(0f32, |m, x| m.max(x.abs()));
    assert!(peak > 0.0);
    let tail = rms(&dead[(0.06 * FS) as usize..(0.1 * FS) as usize]);
    assert!(
        20.0 * crate::math::log10(tail / peak) < -40.0,
        "gone by 60 ms"
    );
    // Pitchless: its periodicity at the note's period over the first 30 ms (the normalised
    // autocorrelation `tools/roll/measure.py` reads; a recorded nylon chuck has no period,
    // the open string's is 0.98). A harmonic share over so short a window cannot tell: its
    // bins either side of eight harmonics of A2 cover most of a dull thump's band.
    let c_dead = clarity(&dead, hz(45.0), FS);
    let c_open = clarity(&open, hz(45.0), FS);
    println!("dead note periodicity {c_dead:.2}, open {c_open:.2}");
    assert!(c_open > 0.9, "the open string is periodic: {c_open}");
    assert!(c_dead <= 0.2, "the dead note is not: {c_dead}");
}

#[test]
fn a_natural_harmonic_has_no_pick_attack_and_sounds_its_pitch() {
    let open = note(64, None, 0.5, 64);
    let harm = note(
        64,
        Some(Pluck {
            harmonic: 2,
            ..Pluck::default()
        }),
        0.5,
        64,
    );
    let w = |x: &[f32]| x[(0.02 * FS) as usize..(0.2 * FS) as usize].to_vec();
    // As bright against the plucked note at its pitch as the recording: SpeedY's nylon 12th-fret
    // harmonic against the open string an octave down, octave-corrected, is 1.40
    // (`tools/roll/measure.py`, `docs/round45/roll.md`); held within ±25 %.
    let ratio = brightness(&w(&harm)) / brightness(&w(&open));
    println!("harmonic brightness against the plucked note: {ratio:.2}");
    assert!((1.05..=1.75).contains(&ratio), "{ratio}");
    let f = pitch(&w(&harm), hz(58.0), hz(70.0), FS);
    assert!((f / hz(64.0) - 1.0).abs() < 0.01, "{f}");
    // No pick transient: the first millisecond is quiet against the next ten.
    let one = rms(&harm[..48]);
    let ten = rms(&harm[48..528]);
    assert!(one < 0.5 * ten, "{one} against {ten}");
}

#[test]
fn a_slide_glides_from_the_note_before_and_a_bend_rises_a_whole_tone() {
    // A slide from 52 to 57.
    let mut e = guitar();
    e.note_on(52, 0.8, 1);
    let _ = render(&mut e, (0.3 * FS) as usize, 64);
    e.note_pluck(
        2,
        Pluck {
            connect: Connect::Slide,
            ..Pluck::default()
        },
    );
    e.note_on(57, 0.8, 2);
    let x = render(&mut e, (0.4 * FS) as usize, 64);
    let start = pitch(
        &x[(0.012 * FS) as usize..(0.03 * FS) as usize],
        hz(48.0),
        hz(60.0),
        FS,
    );
    let end = pitch(
        &x[(0.2 * FS) as usize..(0.35 * FS) as usize],
        hz(52.0),
        hz(62.0),
        FS,
    );
    assert!(start < hz(55.0), "starts low: {start}");
    assert!((end / hz(57.0) - 1.0).abs() < 0.01, "arrives: {end}");
    // A bend of 200 cents.
    let b = note(
        57,
        Some(Pluck {
            bend_ct: 200,
            ..Pluck::default()
        }),
        0.6,
        64,
    );
    let early = pitch(
        &b[(0.005 * FS) as usize..(0.03 * FS) as usize],
        hz(54.0),
        hz(62.0),
        FS,
    );
    let late = pitch(
        &b[(0.3 * FS) as usize..(0.5 * FS) as usize],
        hz(54.0),
        hz(62.0),
        FS,
    );
    assert!(early < hz(58.0), "{early}");
    assert!(
        (late / hz(59.0) - 1.0).abs() < 0.01,
        "bent a whole tone: {late}"
    );
}

#[test]
fn a_hammer_on_has_no_pick_attack_and_ends_the_note_before() {
    let plucked = note(57, None, 0.2, 64);
    let mut e = guitar();
    e.note_on(55, 0.8, 1);
    let _ = render(&mut e, (0.3 * FS) as usize, 64);
    e.note_pluck(
        2,
        Pluck {
            connect: Connect::Hammer,
            ..Pluck::default()
        },
    );
    e.note_on(57, 0.8, 2);
    let x = render(&mut e, (0.2 * FS) as usize, 64);
    let edge = |y: &[f32]| brightness(&y[..(0.005 * FS) as usize]);
    assert!(edge(&x) < 0.7 * edge(&plucked), "no pick transient");
    // The earlier note is gone: one voice sounds after 10 ms.
    let f = pitch(
        &x[(0.02 * FS) as usize..(0.15 * FS) as usize],
        hz(50.0),
        hz(62.0),
        FS,
    );
    assert!((f / hz(57.0) - 1.0).abs() < 0.01, "{f}");
}

/// Whether note `id` still sounds (a layer of it active and not fading).
fn sounding(e: &Exemplar, id: u64) -> bool {
    e.layers
        .iter()
        .any(|l| l.active && l.id == id && l.fade_step == 0.0)
}

/// A note-on with these techniques (none: no call).
fn on(e: &mut Exemplar, key: u8, id: u64, p: Pluck) {
    if p != Pluck::default() {
        e.note_pluck(id, p);
    }
    e.note_on(key, 0.8, id);
}

fn hammer(string: u8) -> Pluck {
    Pluck {
        connect: Connect::Hammer,
        string,
        ..Pluck::default()
    }
}

/// Review A-M3: a connected note ends the note on its own string — not the latest one.
#[test]
fn a_hammer_on_ends_the_note_on_its_string_not_the_latest() {
    let mut e = guitar();
    on(
        &mut e,
        55,
        1,
        Pluck {
            string: 3,
            ..Pluck::default()
        },
    );
    let _ = render(&mut e, 960, 64);
    on(
        &mut e,
        64,
        2,
        Pluck {
            string: 1,
            ..Pluck::default()
        },
    );
    let _ = render(&mut e, 960, 64);
    on(&mut e, 57, 3, hammer(3));
    let _ = render(&mut e, 960, 64);
    assert!(!sounding(&e, 1), "the string-3 note it hammers from ends");
    assert!(sounding(&e, 2), "string 1 rings on");
    assert!(sounding(&e, 3));
}

/// Review A-M3: with no string, a hammer-on after a strummed chord ends the chord's note just
/// under it (the string it is fretted on), never the strum's last, highest string.
#[test]
fn a_hammer_on_after_a_strum_ends_the_note_just_under_it() {
    let mut e = guitar();
    for (i, k) in [40u8, 47, 52, 56, 59, 64].into_iter().enumerate() {
        on(&mut e, k, 10 + i as u64, Pluck::default());
        let _ = render(&mut e, 480, 64);
    }
    on(&mut e, 57, 20, hammer(0));
    let _ = render(&mut e, 960, 64);
    assert!(!sounding(&e, 13), "G#3 (56) is the note hammered from");
    for id in [10u64, 11, 12, 14, 15] {
        assert!(sounding(&e, id), "note {id} rings on");
    }
}

/// Review A-M3: a double stop hammered on: each new note ends its own string's note, never
/// the other new note (they start together).
#[test]
fn a_double_stop_hammer_on_keeps_both_notes() {
    let mut e = guitar();
    on(&mut e, 52, 1, Pluck::default());
    on(&mut e, 55, 2, Pluck::default());
    let _ = render(&mut e, 960, 64);
    on(&mut e, 54, 3, hammer(0));
    on(&mut e, 57, 4, hammer(0));
    let _ = render(&mut e, 960, 64);
    assert!(
        sounding(&e, 3) && sounding(&e, 4),
        "both hammered notes sound"
    );
    assert!(
        !sounding(&e, 1) && !sounding(&e, 2),
        "both notes hammered from end"
    );
    // A pull-off comes from above: 57 and 54 pulled off to 55 and 52.
    on(
        &mut e,
        52,
        5,
        Pluck {
            connect: Connect::Pull,
            ..Pluck::default()
        },
    );
    on(
        &mut e,
        55,
        6,
        Pluck {
            connect: Connect::Pull,
            ..Pluck::default()
        },
    );
    let _ = render(&mut e, 960, 64);
    assert!(sounding(&e, 5) && sounding(&e, 6));
    assert!(!sounding(&e, 3) && !sounding(&e, 4));
}

/// Review A-L1: a release sample never plays the attack's techniques (a dead note's scrape
/// again at the key's release, a slide's glide on its release sample).
#[test]
fn release_layers_do_not_run_the_attack_techniques() {
    let pluck = builtin::get(builtin::index_of("pluck_c4").unwrap()).unwrap();
    let mut e = guitar();
    e.put_zone(
        1,
        &ZoneParams {
            lo: 36,
            hi: 84,
            root: 60,
            trig: Trig::Release,
            ..ZoneParams::default()
        },
        &pluck.source(),
    );
    on(
        &mut e,
        45,
        7,
        Pluck {
            dead: true,
            ..Pluck::default()
        },
    );
    let _ = render(&mut e, 2_400, 64);
    e.note_off(45, 7, 0.5);
    let _ = render(&mut e, 64, 64);
    let rel: Vec<_> = e
        .layers
        .iter()
        .filter(|l| l.active && l.zone == 1)
        .collect();
    assert!(!rel.is_empty(), "the release sample plays");
    assert!(
        rel.iter().all(|l| !l.guit.on && l.glide == 0.0),
        "without the attack's techniques"
    );
}

/// Review A-L2: an absurd slide or bend (out of any range the model gives) is held to the
/// DSP's own range: the output stays finite.
#[test]
fn absurd_technique_values_stay_finite() {
    for p in [
        Pluck {
            connect: Connect::Slide,
            slide: 30_000,
            ..Pluck::default()
        },
        Pluck {
            connect: Connect::Slide,
            slide: -30_000,
            ..Pluck::default()
        },
        Pluck {
            bend_ct: i16::MAX,
            ..Pluck::default()
        },
        Pluck {
            release_ct: i16::MIN,
            ..Pluck::default()
        },
    ] {
        let x = note(52, Some(p), 0.3, 64);
        assert!(x.iter().all(|v| v.is_finite()), "{p:?}");
    }
}
