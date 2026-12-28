//! Halitus through the engine (round 51, ADR 0193): a sax line renders the same at every
//! block size and twice over, at 48 and at 44.1 kHz; every key at its default is the absent
//! key's bits; the tuning at 12-TET is the same bits and a table moves the pitch; a breath
//! controller moves the dynamic; a note dies to exact silence and the unit rests as new; a
//! loud line keeps its headroom; a staccato line peaks no higher than its notes alone (round
//! 30: one reed, one note).

mod support;
use cantus_core::*;
use cantus_dsp::halitus::tel;
use cantus_dsp::nulltest::assert_null;
use cantus_engine::inst::halitus::Unit;
use cantus_engine::inst::{Controller, InstrumentUnit, NoteOn};
use cantus_engine::*;

const SR: f32 = 48_000.0;

fn halitus(set: &[(&str, f32)]) -> NativeSpec {
    let mut s = NativeSpec::new(InstrumentKind::Reed);
    for (k, v) in set {
        assert!(s.set(k, *v).is_some(), "no key {k}");
    }
    s
}

/// A line at 120 BPM: tongued notes, an overlap (the next note cuts the last), a repeated
/// key, a soft and a loud note, a key below the range.
fn line_project(spec: NativeSpec) -> Project {
    let mut p = Project::new("halitus");
    let mut t = p.make_track("Halitus");
    t.instrument = InstrumentSpec::Native(spec);
    let mut clip = p.make_clip("Line", Ticks::ZERO, Ticks::beats(8));
    let q = Ticks::QUARTER;
    for (start, len, pitch, vel) in [
        (0i64, 2i64, 61u8, 80u8),
        (2, 1, 64, 50),
        (3, 2, 66, 110),
        (4, 2, 68, 70), // overlaps the last: a new note tongues it shut
        (6, 1, 68, 40), // the same key again
        (7, 2, 40, 90), // below the alto: folded up an octave
    ] {
        clip.notes.push(p.make_note(q * start, q * len, pitch, vel));
    }
    t.clips.push(clip);
    p.tracks.push(t);
    p
}

fn render_block(p: &Project, block: usize, tail: f64) -> Vec<f32> {
    render_at(p, block, tail, 48_000)
}

fn render_at(p: &Project, block: usize, tail: f64, rate: u32) -> Vec<f32> {
    let opts = RenderOptions {
        sample_rate: rate,
        tail_seconds: tail,
        block_frames: block,
        ..Default::default()
    };
    render(std::sync::Arc::new(Snapshot::compile(p, 1)), &opts)
        .expect("render")
        .samples
}

#[test]
fn a_line_is_block_size_independent_and_deterministic_at_48_and_44_1_khz() {
    for (name, spec, rate) in [
        ("alto", halitus(&[]), 48_000u32),
        (
            "tenor, vibrato, air",
            halitus(&[("inst", 1.0), ("vib.depth", 12.0), ("aire", 6.0)]),
            48_000,
        ),
        ("alto at 44.1 kHz", halitus(&[]), 44_100),
    ] {
        let p = line_project(spec);
        let reference = render_at(&p, 512, 1.0, rate);
        assert!(reference.iter().all(|x| x.is_finite()), "{name}");
        assert!(reference.iter().any(|x| *x != 0.0), "{name} is silent");
        assert_null(
            &reference,
            &render_at(&p, 512, 1.0, rate),
            0.0,
            &format!("{name} twice"),
        );
        for block in [1usize, 37, 64, 4096] {
            assert_null(
                &reference,
                &render_at(&p, block, 1.0, rate),
                0.0,
                &format!("{name} at block size {block}"),
            );
        }
    }
}

#[test]
fn every_key_at_its_default_changes_no_sample() {
    let base = render_block(&line_project(halitus(&[])), 256, 0.5);
    for info in cantus_core::inst::halitus::PARAMS {
        let spec = halitus(&[(info.key, info.default)]);
        assert_null(
            &base,
            &render_block(&line_project(spec), 256, 0.5),
            0.0,
            info.key,
        );
    }
}

fn run(u: &mut Unit, frames: usize) -> (Vec<f32>, Vec<f32>) {
    let (mut l, mut r) = (vec![0.0; frames], vec![0.0; frames]);
    for at in (0..frames).step_by(128) {
        let n = 128.min(frames - at);
        u.process(&mut l[at..at + n], &mut r[at..at + n]);
    }
    (l, r)
}

fn note(key: u8, id: u64) -> NoteOn {
    NoteOn {
        key,
        velocity: 0.6,
        id,
        channel: 1,
    }
}

#[test]
fn the_tuning_at_12_tet_is_the_same_bits_and_a_table_moves_the_pitch() {
    let spec = halitus(&[]);
    let mut plain = Unit::new(SR);
    plain.configure(&spec, &[]);
    plain.note_on(note(61, 1));
    let a = run(&mut plain, 24_000);
    let mut equal = Unit::new(SR);
    equal.configure(&spec, &[]);
    equal.set_tuning(&cantus_core::tuning::TuningTable::EQUAL);
    equal.note_on(note(61, 1));
    assert_eq!(run(&mut equal, 24_000), a, "12-TET at A440 adds nothing");
    let mut t = [0.0f32; 128];
    t[61] = 0.31;
    let mut tuned = Unit::new(SR);
    tuned.configure(&spec, &[]);
    tuned.set_tuning(&cantus_core::tuning::TuningTable(t));
    tuned.note_on(note(61, 1));
    assert_ne!(run(&mut tuned, 24_000), a, "a table moves the pitch");
}

#[test]
fn a_breath_controller_moves_the_dynamic_when_chosen() {
    let mut by_vel = Unit::new(SR);
    by_vel.configure(&halitus(&[]), &[]);
    by_vel.note_on(note(61, 1));
    let _ = run(&mut by_vel, 4_800);
    by_vel.controller(Controller::Cc(2), 1.0);
    let _ = run(&mut by_vel, 9_600);
    let mut by_breath = Unit::new(SR);
    by_breath.configure(&halitus(&[("dyn.src", 1.0)]), &[]);
    by_breath.note_on(note(61, 1));
    let _ = run(&mut by_breath, 4_800);
    by_breath.controller(Controller::Cc(2), 1.0);
    let _ = run(&mut by_breath, 9_600);
    assert_eq!(
        by_breath.telemetry()[tel::DYNAMIC],
        4.0,
        "full breath is ff"
    );
    assert!(
        by_vel.telemetry()[tel::DYNAMIC] < 4.0,
        "velocity's dynamic ignores CC2"
    );
}

#[test]
fn a_note_dies_to_exact_silence_and_the_unit_rests_as_new() {
    for spec in [halitus(&[]), halitus(&[("inst", 1.0), ("vib.depth", 10.0)])] {
        let mut u = Unit::new(SR);
        u.configure(&spec, &[]);
        u.note_on(note(61, 1));
        let mut ran = 9_600;
        let _ = run(&mut u, ran);
        u.note_off(61, 1, 0.0);
        let mut rested = false;
        for _ in 0..40 {
            let _ = run(&mut u, 4800);
            ran += 4800;
            if u.at_rest() {
                let (l2, r2) = run(&mut u, 4800);
                ran += 4800;
                assert!(
                    l2.iter().chain(&r2).all(|x| *x == 0.0),
                    "at rest, not silent"
                );
                rested = true;
                break;
            }
        }
        assert!(rested, "never came to rest");
        let mut fresh = Unit::new(SR);
        fresh.configure(&spec, &[]);
        fresh.skip(ran);
        u.note_on(note(66, 2));
        fresh.note_on(note(66, 2));
        assert_eq!(run(&mut u, 9_600), run(&mut fresh, 9_600));
    }
}

#[test]
fn a_loud_line_keeps_its_headroom() {
    for spec in [halitus(&[]), halitus(&[("inst", 1.0)])] {
        let mut p = Project::new("loud");
        let mut t = p.make_track("Halitus");
        t.instrument = InstrumentSpec::Native(spec);
        let mut clip = p.make_clip("Loud", Ticks::ZERO, Ticks::beats(8));
        for (i, pitch) in [52u8, 59, 64, 71, 75].into_iter().enumerate() {
            let q = Ticks::QUARTER;
            clip.notes
                .push(p.make_note(q * (i as i64), q * 2, pitch, 127));
        }
        t.clips.push(clip);
        p.tracks.push(t);
        let out = render_block(&p, 512, 1.0);
        let peak = out.iter().fold(0f32, |m, x| m.max(x.abs()));
        assert!(peak < 1.0, "{peak}");
        println!(
            "loud line peak {:.1} dBFS",
            20.0 * cantus_dsp::math::log10(peak)
        );
    }
}

/// The cost of one sounding voice (plan §3: 1.5 % of a core at 48 kHz), timed beside a
/// reference — Arcus's cello, one bowed voice, a shipped modelled instrument — never against
/// a fixed figure (RELEASING L3): best of five, taking turns, after a warm-up. The absolute
/// figures are printed for the round's report.
#[test]
fn one_voice_costs_no_more_than_twice_a_bowed_cello_s() {
    fn ns_per_frame(make: &dyn Fn() -> Box<dyn InstrumentUnit>, key: u8) -> f64 {
        let mut u = make();
        u.note_on(NoteOn {
            key,
            velocity: 0.7,
            id: 1,
            channel: 1,
        });
        let (mut l, mut r) = (vec![0.0f32; 256], vec![0.0f32; 256]);
        for _ in 0..40 {
            u.process(&mut l, &mut r);
        }
        let blocks = 375; // two seconds
        let t = std::time::Instant::now();
        for _ in 0..blocks {
            u.process(&mut l, &mut r);
        }
        t.elapsed().as_nanos() as f64 / (blocks * 256) as f64
    }
    let halitus = || -> Box<dyn InstrumentUnit> {
        let mut u = Unit::new(SR);
        u.configure(&halitus(&[]), &[]);
        Box::new(u)
    };
    let arcus = || -> Box<dyn InstrumentUnit> {
        let mut u = cantus_engine::inst::arcus::Unit::new(SR);
        let mut s = NativeSpec::new(InstrumentKind::BowedString);
        s.set("mode", 1.0);
        u.configure(&s, &[]);
        Box::new(u)
    };
    let (mut c, mut a) = (f64::MAX, f64::MAX);
    for _ in 0..5 {
        c = c.min(ns_per_frame(&halitus, 61));
        a = a.min(ns_per_frame(&arcus, 57));
    }
    let frame_ns = 1e9 / SR as f64;
    println!(
        "one voice: Halitus {c:.0} ns/frame ({:.2} % of a core at 48 kHz), Arcus's cello {a:.0} ns/frame ({:.2} %), ratio {:.2}",
        100.0 * c / frame_ns,
        100.0 * a / frame_ns,
        c / a
    );
    assert!(
        c <= 2.0 * a,
        "Halitus {c:.0} ns/frame against Arcus's {a:.0}"
    );
}

/// Round 30, through the app's note path: one reed, one note. A staccato line at velocity 127
/// (eighths held 0.19 s, so each note starts 62 ms after the last one's note-off) peaks no
/// higher than its loudest note alone — a release still sounding no longer sums with the next
/// note — on both saxophones.
#[test]
fn a_staccato_line_peaks_no_higher_than_its_notes_alone() {
    let ppq = Ticks::QUARTER.raw();
    for inst in [0.0f32, 1.0] {
        let keys: &[u8] = if inst == 0.0 {
            &[61, 66, 69, 66, 61, 69]
        } else {
            &[52, 57, 60, 57, 52, 60]
        };
        let project = |notes: &[(i64, u8)]| {
            let mut p = Project::new("staccato");
            let mut t = p.make_track("Halitus");
            t.instrument = InstrumentSpec::Native(halitus(&[("inst", inst)]));
            let mut clip = p.make_clip("Line", Ticks::ZERO, Ticks::beats(8));
            for &(at, key) in notes {
                clip.notes.push(p.make_note(
                    Ticks::new(at * ppq / 2),
                    Ticks::new(ppq * 3 / 8),
                    key,
                    127,
                ));
            }
            t.clips.push(clip);
            p.tracks.push(t);
            p
        };
        let peak = |p: &Project| {
            render_block(p, 512, 1.0)
                .iter()
                .fold(0f32, |m, x| m.max(x.abs()))
        };
        let line: Vec<(i64, u8)> = keys
            .iter()
            .enumerate()
            .map(|(i, k)| (i as i64, *k))
            .collect();
        let whole = peak(&project(&line));
        let alone = keys
            .iter()
            .map(|k| peak(&project(&[(0, *k)])))
            .fold(0f32, f32::max);
        let over = 20.0 * cantus_dsp::math::log10((whole / alone) as f64);
        println!("inst {inst}: the line {over:+.2} dB over its loudest note alone");
        assert!(
            over < 1.0,
            "inst {inst}: the line peaks {over:+.1} dB over its notes alone"
        );
    }
}

/// Round 30: one reed, one note, and the notes keep their meaning. The sustain pedal holds no
/// note (on a wind it is a modulation source only): a line with it down is the line's bits.
/// Overlapping notes slur on the sounding voice, as before; with legato off, the new note
/// starts a voice and tongues the held one shut. A key repeated at its own note-off sounds anew,
/// its peak no higher over its own level than the first note's.
#[test]
fn the_pedal_holds_no_note_slurs_stay_slurs_and_a_repeat_sounds_anew() {
    for inst in [0.0f32, 1.0] {
        let key = if inst == 0.0 { 61 } else { 52 };
        let line = |pedal: bool, legato: f32| {
            let mut u = Unit::new(SR);
            u.configure(&halitus(&[("inst", inst), ("legato", legato)]), &[]);
            if pedal {
                u.controller(Controller::Sustain, 1.0);
            }
            let mut out = Vec::new();
            u.note_on(note(key, 1));
            out.extend(run(&mut u, 9_600).0);
            // the same key again at its own note-off
            u.note_off(key, 1, 0.0);
            u.note_on(note(key, 2));
            out.extend(run(&mut u, 9_600).0);
            // the next note over the held one
            let before = u.active_voices();
            u.note_on(note(key + 2, 3));
            let voices = u.active_voices() - before;
            out.extend(run(&mut u, 9_600).0);
            u.note_off(key, 2, 0.0);
            u.note_off(key + 2, 3, 0.0);
            out.extend(run(&mut u, 24_000).0);
            (out, voices)
        };
        let (plain, slur_voices) = line(false, 1.0);
        let (pedal, _) = line(true, 1.0);
        assert!(plain == pedal, "inst {inst}: the pedal changed the line");
        assert_eq!(slur_voices, 0, "inst {inst}: a slur starts no voice");
        let (_, tongued_voices) = line(false, 0.0);
        assert_eq!(
            tongued_voices, 1,
            "inst {inst}: tongued, a new voice; the held note rings out under it"
        );
        let peak = |x: &[f32]| x.iter().fold(0f32, |m, v| m.max(v.abs()));
        let rms = |x: &[f32]| {
            (x.iter().map(|v| (*v as f64) * (*v as f64)).sum::<f64>() / x.len() as f64).sqrt()
        };
        let first = &plain[..9_600];
        let again = &plain[9_600..19_200];
        let up = 20.0 * cantus_dsp::math::log10((peak(again) / peak(first)) as f64);
        let body =
            20.0 * cantus_dsp::math::log10(rms(&again[2_400..9_600]) / rms(&first[2_400..9_600]));
        println!("inst {inst}: the repeat peaks {up:+.2} dB re the first, its body {body:+.2} dB");
        // The tongued voice's bore and bell ring out under the repeat at the same pitch and add to
        // it: the tenor's repeat reads 1.2 dB over the first note here (an open fault, sax.md round
        // 30). What this holds is that the repeat peaks no higher over its own level than the first.
        assert!(
            up - body < 0.5,
            "inst {inst}: the repeat peaks {up:+.1} dB over the note, its body {body:+.1} dB"
        );
        assert!(
            body.abs() < 1.5,
            "inst {inst}: the repeat's body {body:+.1} dB"
        );
    }
}

/// One setting of the test below: its name, its controls and whether the breath is held at full.
type ControlSet<'a> = (&'a str, Vec<(&'a str, f32)>, bool);

/// Round 31: no setting of Halitus's own controls takes a single held note over 0 dBFS, as
/// heard (the instrument's gain at 0 dB): every key of both saxophones at full velocity, held
/// 2 s, plain, at the vibrato's 40-cent maximum (its slowest and fastest rate) with «Aire» at
/// its 12-dB maximum, and with the breath controller at full (the instrument's gain is the
/// one control that may, by its purpose, raise any instrument past it).
#[test]
fn no_control_setting_takes_a_held_note_over_0_dbfs() {
    let mut worst = (f32::MIN, String::new());
    for inst in [0.0f32, 1.0] {
        let (lo, hi) = if inst == 0.0 { (49u8, 80u8) } else { (44, 75) };
        let sets: [ControlSet; 4] = [
            ("plain", vec![], false),
            (
                "vib 40 ct 3 Hz, aire 12",
                vec![("vib.depth", 40.0), ("vib.rate", 3.0), ("aire", 12.0)],
                false,
            ),
            (
                "vib 40 ct 7 Hz, aire 12",
                vec![("vib.depth", 40.0), ("vib.rate", 7.0), ("aire", 12.0)],
                false,
            ),
            (
                "breath at full, vib 40 ct, aire 12",
                vec![("dyn.src", 1.0), ("vib.depth", 40.0), ("aire", 12.0)],
                true,
            ),
        ];
        for (name, set, breath) in &sets {
            let mut keys: Vec<(&str, f32)> = vec![("inst", inst)];
            keys.extend(set.iter().copied());
            for key in lo..=hi {
                let mut u = Unit::new(SR);
                u.configure(&halitus(&keys), &[]);
                if *breath {
                    u.controller(Controller::Cc(2), 1.0);
                }
                u.note_on(NoteOn {
                    key,
                    velocity: 1.0,
                    id: 1,
                    channel: 1,
                });
                let (l, r) = run(&mut u, 96_000);
                let peak = l.iter().chain(r.iter()).fold(0f32, |m, v| m.max(v.abs()));
                let db = 20.0 * cantus_dsp::math::log10(peak.max(1e-9) as f64) as f32;
                if db > worst.0 {
                    worst = (db, format!("inst {inst} key {key}, {name}"));
                }
                assert!(peak < 1.0, "inst {inst} key {key}, {name}: {db:+.2} dBFS");
            }
        }
    }
    println!("the highest held note: {:+.2} dBFS ({})", worst.0, worst.1);
}
