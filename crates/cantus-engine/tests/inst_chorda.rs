//! Chorda through the engine: it plays, every parameter at its default changes no sample,
//! an offline render waits for the tuning it is asked for (and plays it), the soft pedal
//! and the sustain pedal arrive as controllers, and the unit at rest is as good as new.

use cantus_dsp::math;

mod support;
use cantus_core::*;
use cantus_dsp::chorda::design::Tuning;
use cantus_dsp::nulltest::assert_null;
use cantus_engine::inst::chorda::{self, tel, Unit, SOFT_CC};
use cantus_engine::inst::{Controller, InstrumentUnit, NoteOn};
use cantus_engine::*;
use std::sync::Arc;

const SR: f32 = 48_000.0;

fn piano_project(values: &[(&str, f32)], notes: &[(f64, f64, u8, u8)]) -> Project {
    let mut p = Project::new("chorda");
    p.tempo_bpm = 120.0;
    let mut t = p.make_track("Piano");
    let mut spec = NativeSpec::new(InstrumentKind::Chorda);
    for (k, v) in values {
        assert!(spec.set(k, *v).is_some(), "{k}");
    }
    t.instrument = InstrumentSpec::Native(spec);
    let mut clip = p.make_clip("Play", Ticks::ZERO, Ticks::beats(8));
    for (start, len, pitch, vel) in notes {
        let n = p.make_note(
            Ticks((start * Ticks::QUARTER.0 as f64) as i64),
            Ticks((len * Ticks::QUARTER.0 as f64) as i64),
            *pitch,
            *vel,
        );
        clip.notes.push(n);
    }
    t.clips.push(clip);
    p.tracks.push(t);
    p
}

fn render_of(p: &Project, tail: f64) -> Vec<f32> {
    let snap = Arc::new(Snapshot::compile(p, 1));
    render(
        snap,
        &RenderOptions {
            tail_seconds: tail,
            ..Default::default()
        },
    )
    .unwrap()
    .samples
}

const PHRASE: [(f64, f64, u8, u8); 5] = [
    (0.0, 2.0, 48, 90),
    (0.0, 2.0, 55, 80),
    (0.5, 1.0, 64, 100),
    (1.0, 1.0, 67, 70),
    (2.0, 1.0, 72, 110),
];

#[test]
fn it_plays_finite_and_in_headroom() {
    let out = render_of(&piano_project(&[], &PHRASE), 1.0);
    assert!(out.iter().all(|x| x.is_finite()));
    let peak = out.iter().fold(0f32, |m, x| m.max(x.abs()));
    assert!(peak > 0.01 && peak < 1.0, "peak {peak}");
}

/// r42 (`chorda-presets`): every voicing control at either end of its range, and all of them at
/// once at each end, plays finite and under full scale — a bass note, a chord, the top, the
/// pedal and releases.
#[test]
fn every_voicing_control_at_either_end_plays_finite() {
    let notes = [
        (0.0, 3.0, 24, 110),
        (0.0, 2.0, 48, 90),
        (0.0, 2.0, 55, 80),
        (0.5, 1.0, 64, 127),
        (1.0, 1.0, 96, 100),
        (1.5, 0.5, 108, 120),
    ];
    let keys: Vec<_> = cantus_core::inst::chorda::PARAMS
        .iter()
        .filter(|i| i.key.starts_with("voicing."))
        .collect();
    let check = |values: &[(&str, f32)], what: &str| {
        let out = render_of(&piano_project(values, &notes), 1.5);
        assert!(out.iter().all(|x| x.is_finite()), "{what}: not finite");
        let peak = out.iter().fold(0f32, |m, x| m.max(x.abs()));
        assert!(peak < 1.0, "{what}: peak {peak}");
    };
    for i in &keys {
        check(&[(i.key, i.min)], &format!("{} at {}", i.key, i.min));
        check(&[(i.key, i.max)], &format!("{} at {}", i.key, i.max));
    }
    let lo: Vec<(&str, f32)> = keys.iter().map(|i| (i.key, i.min)).collect();
    let hi: Vec<(&str, f32)> = keys.iter().map(|i| (i.key, i.max)).collect();
    check(&lo, "all at their least");
    check(&hi, "all at their most");
    // With the unison and the action pushed too (the honky-tonk's corner).
    let mut wild = hi.clone();
    wild.extend([
        ("unison", 8.0),
        ("hardness", 1.0),
        ("dynamics", 0.5),
        ("noise", 2.0),
    ]);
    check(&wild, "all at their most, the unison wide");
}

#[test]
fn every_parameter_at_its_default_changes_no_sample() {
    let reference = render_of(&piano_project(&[], &PHRASE), 0.5);
    for info in cantus_core::inst::chorda::PARAMS {
        let got = render_of(&piano_project(&[(info.key, info.default)], &PHRASE), 0.5);
        assert_null(&reference, &got, 0.0, info.key);
    }
}

/// The frequency of the strongest component near `hz` (zero crossings of a band around it
/// are too coarse for cents; a DFT search is enough for a few cents).
fn frequency_near(x: &[f64], fs: f64, hz: f64) -> f64 {
    let mut best = (0.0, hz);
    let mut f = hz * 0.98;
    while f < hz * 1.02 {
        let (mut re, mut im) = (0.0, 0.0);
        for (i, v) in x.iter().enumerate() {
            let (s, c) = math::sin_cos(std::f64::consts::TAU * f * i as f64 / fs);
            re += v * c;
            im += v * s;
        }
        let m = re * re + im * im;
        if m > best.0 {
            best = (m, f);
        }
        f += hz * 0.0002;
    }
    best.1
}

#[test]
fn an_offline_render_waits_for_its_tuning_and_plays_it() {
    // A4 at 442 Hz: a tuning nobody designed before this test, designed while the render
    // waits.
    let p = piano_project(&[("a4", 442.0)], &[(0.0, 4.0, 69, 100)]);
    let out = render_of(&p, 0.0);
    let left: Vec<f64> = out
        .chunks(2)
        .map(|f| f[0] as f64)
        .skip(4_800)
        .take(24_000)
        .collect();
    let f = frequency_near(&left, SR as f64, 442.0);
    let cents = 1200.0 * math::log2(f / 442.0);
    assert!(cents.abs() < 3.0, "A4 at {f:.2} Hz ({cents:+.1} cents)");
}

fn on(key: u8, velocity: f32, id: u64) -> NoteOn {
    NoteOn {
        key,
        velocity,
        id,
        channel: 0,
    }
}

/// A unit made once the reference keyboard is designed (a unit never waits for it: made
/// before, it is silent until it arrives).
fn unit() -> Unit {
    // The keyboard a new Chorda plays (model 2's own since `DSP_VERSION` 7), designed first.
    chorda::ensure(chorda::reference(), SR);
    Unit::new(SR)
}

fn play(u: &mut Unit, frames: usize) -> Vec<f32> {
    let (mut l, mut r) = (vec![0.0; frames], vec![0.0; frames]);
    for (a, b) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
        u.process(a, b);
    }
    l
}

#[test]
fn the_pedals_arrive_as_controllers() {
    let mut u = unit();
    u.controller(Controller::Sustain, 1.0);
    u.controller(Controller::Cc(SOFT_CC), 1.0);
    let t = u.telemetry();
    assert_eq!((t[tel::PEDAL], t[tel::SOFT]), (1.0, 1.0));
    assert!(!u.at_rest(), "a held pedal is not rest");
    u.controller(Controller::Sustain, 0.0);
    u.controller(Controller::Cc(SOFT_CC), 0.0);
    assert!(u.at_rest());
    assert_eq!(u.telemetry()[tel::DESIGNED], 1.0);
}

#[test]
fn at_rest_it_is_as_good_as_new() {
    let mut a = unit();
    a.note_on(on(72, 0.8, 1));
    play(&mut a, 4_800);
    a.note_off(72, 1, 0.0);
    let mut n = 0;
    while !a.at_rest() {
        play(&mut a, 4_800);
        n += 1;
        assert!(n < 200, "it never came to rest");
    }
    let mut b = unit();
    b.skip((n + 1) * 4_800);
    for u in [&mut a, &mut b] {
        u.note_on(on(60, 0.6, 7));
    }
    let (x, y) = (play(&mut a, 9_600), play(&mut b, 9_600));
    assert_null(&x, &y, 0.0, "the rested unit against a new one");
}

fn peak_db(x: &[f32]) -> f64 {
    let p = x.iter().fold(0f32, |m, v| m.max(v.abs())) as f64;
    20.0 * math::log10(p.max(1e-12))
}

#[test]
fn its_levels_leave_headroom_and_a_middle_c_is_heard() {
    // Both hands fortissimo, the pedal down: under full scale at the defaults.
    let mut u = unit();
    u.controller(Controller::Sustain, 1.0);
    for (i, k) in [21u8, 33, 45, 52, 57, 64, 69, 76, 88, 96]
        .iter()
        .enumerate()
    {
        u.note_on(on(*k, 1.0, i as u64 + 1));
    }
    let loud = peak_db(&play(&mut u, 48_000));
    // A mezzo-forte middle C: clearly heard, well under the top.
    let mut u = unit();
    u.note_on(on(60, 0.6, 1));
    let mf = peak_db(&play(&mut u, 24_000));
    eprintln!("ff both hands with pedal {loud:.1} dBFS, mf middle C {mf:.1} dBFS");
    // Model 2 (ADR 0098) stands 4 dB hotter than model 1 did, its output ceiling bending
    // the fortissimo chords' attacks under full scale. Since `DSP_VERSION` 7 (candidate 16)
    // the ceiling acts only from −1 dBFS and never passes 0.98 of full scale (−0.18 dBFS):
    // this chord, far louder than any of the reference's, meets it.
    let top = 20.0 * math::log10(0.98);
    assert!(loud <= top + 1e-6 && loud < 0.0, "{loud}");
    assert!(loud > -6.0, "the ceiling bends, it does not duck: {loud}");
    assert!((-30.0..-8.0).contains(&mf), "{mf}");
}

#[test]
#[ignore]
fn print_the_keys_levels() {
    for k in [21u8, 28, 33, 40, 45, 52, 57, 64, 69, 76, 81, 88, 96, 108] {
        let mut row = String::new();
        for v in [0.2f32, 0.5, 0.8, 1.0] {
            let mut u = unit();
            u.note_on(on(k, v, 1));
            let x = play(&mut u, 24_000);
            let rms =
                (x.iter().map(|s| (*s as f64) * (*s as f64)).sum::<f64>() / x.len() as f64).sqrt();
            row += &format!(
                "  v{v}: pk {:6.1} rms {:6.1}",
                peak_db(&x),
                20.0 * math::log10(rms.max(1e-12))
            );
        }
        eprintln!("key {k:3}{row}");
    }
}

/// The project played through the processor as the audio callback plays it (units sent
/// before the snapshot, blocks of changing size).
fn real_time(p: &Project, frames: usize) -> Vec<f32> {
    let snap = Arc::new(Snapshot::compile(p, 1));
    let (mut tx, rx) = rtrb::RingBuffer::<EngineMessage>::new(256);
    let (etx, mut erx) = rtrb::RingBuffer::<EngineEvent>::new(4096);
    let mut proc_ = Processor::without_midi(SR as f64, rx, etx);
    for unit in cantus_engine::inst::units_for(&snap, SR, |_, _| false) {
        tx.push(EngineMessage::AddInstrument(unit)).unwrap();
    }
    tx.push(EngineMessage::SetSnapshot(snap)).unwrap();
    proc_.settle();
    while let Ok(ev) = erx.pop() {
        if let EngineEvent::PdcNeed { count, delay } = ev {
            tx.push(EngineMessage::PdcLines(pdc::lines_for(count, delay)))
                .unwrap();
            proc_.settle();
        }
    }
    tx.push(EngineMessage::Seek(Ticks::ZERO)).unwrap();
    tx.push(EngineMessage::Play).unwrap();
    let sizes = [128usize, 333, 512, 96, 1024, 17];
    let mut out = Vec::with_capacity(frames * 2);
    let mut i = 0;
    while out.len() / 2 < frames {
        let n = sizes[i % sizes.len()].min(frames - out.len() / 2);
        i += 1;
        let mut buf = vec![0f32; n * 2];
        proc_.process(&mut buf, 2);
        out.extend_from_slice(&buf);
        while erx.pop().is_ok() {}
    }
    out
}

#[test]
fn offline_render_equals_real_time() {
    // The reference tuning, and one designed before playing (in real time a tuning still
    // being designed plays the reference one until it is ready; offline waits for it).
    chorda::ensure(
        Tuning {
            a4: 442.0,
            stretch: 1.0,
            stiffness: 1.0,
            ..Default::default()
        },
        SR,
    );
    for values in [vec![], vec![("a4", 442.0), ("hardness", 0.4)]] {
        let p = piano_project(&values, &PHRASE);
        let offline = render_of(&p, 0.5);
        let live = real_time(&p, offline.len() / 2);
        assert_null(
            &offline,
            &live,
            0.0,
            &format!("real time against offline {values:?}"),
        );
    }
}

fn a4_lane(p: &mut Project, from: f32, to: f32) {
    let track = p.tracks[0].id;
    let info = cantus_core::inst::chorda::param("a4").unwrap();
    let pos = |v: f32| (v - info.min) / (info.max - info.min);
    let c = p.make_automation_clip(
        "a4",
        AutoTarget::Instrument {
            track,
            key: "a4".into(),
        },
        Ticks::ZERO,
        Ticks::beats(4),
        vec![
            AutoPoint::new(Ticks::ZERO, pos(from)),
            AutoPoint::new(Ticks::beats(4), pos(to)),
        ],
    );
    p.tracks[0].clips.push(c);
}

#[test]
fn a_lane_on_the_tuning_is_inert_and_an_export_never_waits_for_it() {
    // A4 is set, never automated (ADR 0059): a clip on it changes nothing, and the export
    // finishes as quickly as without it.
    let plain = piano_project(&[], &PHRASE);
    let mut laned = plain.clone();
    a4_lane(&mut laned, 415.0, 466.0);
    let reference = render_of(&plain, 0.5);
    let t = std::time::Instant::now();
    let got = render_of(&laned, 0.5);
    assert!(t.elapsed().as_secs_f64() < 20.0, "{:?}", t.elapsed());
    assert_null(&reference, &got, 0.0, "a lane on A4");
}

/// Wait for the design of `tuning` at `fs`, however long the machine takes, and fail as soon
/// as it cannot come (r51:timing: a minute on the clock failed on a loaded machine, and could
/// not say whether the design was slow or lost). It is lost when the designer neither holds
/// it nor works on it nor has made it; the designer is stuck when it designs not one key
/// while this thread, under the same load, designs four keyboards' worth.
fn designed(tuning: Tuning, fs: f32) {
    let keys = cantus_dsp::chorda::tables::keyboard_for(&Tuning::default());
    let key = chorda::key_of(tuning, fs);
    let (mut seen, mut own) = (chorda::designer_work(), 0usize);
    while chorda::lookup(key).is_none() {
        assert!(
            chorda::is_asked(tuning, fs),
            "A4 {} at {fs} Hz was asked for and is lost: {:?}",
            tuning.a4,
            chorda::design(tuning, fs)
        );
        let k = &keys[own % keys.len()];
        std::hint::black_box(cantus_dsp::chorda::design::design(k.f0(), k.b, fs as f64));
        own += 1;
        let work = chorda::designer_work();
        if work != seen {
            (seen, own) = (work, 0);
        }
        assert!(
            own < 4 * keys.len(),
            "the designer is stuck: A4 {} at {fs} Hz is {:?}",
            tuning.a4,
            chorda::design(tuning, fs)
        );
    }
}

#[test]
fn a_unit_never_waits_for_its_keyboard() {
    // A sample rate nothing else in this binary uses: its reference keyboard is not
    // designed yet. The unit is made at once, silent and saying so, and plays once the
    // designer has made it.
    let fs = 46_000.0f32;
    let mut u = Unit::new(fs);
    // Nothing made here can have waited for a keyboard that is not made yet (r51:timing;
    // before, 500 ms on the clock: model 2 makes its body and room here, 118 ms once on a
    // loaded CI runner, and the design takes 1.6 s and more under no load at all).
    assert!(
        chorda::lookup(chorda::key_of(Tuning::default(), fs)).is_none(),
        "made with its keyboard still to come"
    );
    assert_eq!(u.telemetry()[tel::DESIGNED], 0.0, "designing");
    u.note_on(on(60, 0.8, 1));
    assert!(
        play(&mut u, 4_800).iter().all(|x| *x == 0.0),
        "silent meanwhile"
    );
    designed(Tuning::default(), fs);
    u.note_on(on(60, 0.8, 2));
    assert!(play(&mut u, 4_800).iter().any(|x| *x != 0.0), "it plays");
    assert_eq!(u.telemetry()[tel::DESIGNED], 1.0);
}

/// The designer's queue has its own test on a made-up clock (`inst::chorda`'s
/// `the_tuning_let_go_is_the_one_designed_and_is_never_lost`); this one is the whole path, a
/// snapshot a frame, on the real one.
#[test]
fn a_dragged_tuning_designs_only_where_it_settles() {
    // A knob dragged over 60 values of A4 in a quarter of a second (a snapshot a frame):
    // only the last is designed — never one design a frame.
    let fs = 45_000.0f32;
    let snap_at = |a4: f32| {
        let p = piano_project(&[("a4", a4)], &[]);
        Snapshot::compile(&p, 1)
    };
    let values: Vec<f32> = (0..60).map(|i| 430.0 + i as f32 * 0.25).collect();
    // When each was asked for: before the call, and once it had returned.
    let mut asked = Vec::with_capacity(values.len());
    for v in &values {
        let snap = snap_at(*v);
        let before = std::time::Instant::now();
        chorda::prepare(&snap, fs);
        asked.push((before, std::time::Instant::now()));
        std::thread::sleep(std::time::Duration::from_millis(4));
    }
    // The keyboard a new Chorda at that A4 asks for (model 2's own since `DSP_VERSION` 7:
    // its voicing's asymptotes and treble octaves).
    let tuning = |a4: f32| {
        let mut spec = NativeSpec::new(InstrumentKind::Chorda);
        spec.set("a4", a4);
        chorda::tuning_of(&chorda::values_of(&spec))
    };
    designed(tuning(*values.last().unwrap()), fs);
    // No tuning passed over is designed — but where the machine held this thread so long
    // between two frames that the knob did rest there: the designer may take a value only
    // `SETTLE` after it was asked for (`before` at the earliest) and until the next one took
    // its place (when that call had returned, at the latest).
    for (v, w) in values.windows(2).zip(asked.windows(2)) {
        let rested = w[1].1 - w[0].0;
        let made = chorda::lookup(chorda::key_of(tuning(v[0]), fs)).is_some();
        assert!(
            !made || rested >= chorda::SETTLE,
            "A4 {} was passed over after {rested:?} and designed",
            v[0]
        );
    }
}

// ---- the sustain pedal as a parameter (round 28, demo) ------------------------------------

/// Held down by its parameter (`pedal`, what an automation lane drives), the sustain pedal
/// plays exactly as controller 64 does; the higher of the two is the pedal.
#[test]
fn the_pedal_parameter_is_the_sustain_pedal() {
    let mut spec = NativeSpec::new(InstrumentKind::Chorda);
    spec.set("pedal", 1.0)
        .expect("Chorda has a pedal parameter");
    let mut by_param = unit();
    by_param.configure(&spec, &[]);
    let mut by_cc = unit();
    by_cc.configure(&NativeSpec::new(InstrumentKind::Chorda), &[]);
    by_cc.controller(Controller::Sustain, 1.0);
    assert_eq!(
        by_param.telemetry()[tel::PEDAL],
        1.0,
        "the pedal shows down"
    );
    let mut outs = Vec::new();
    for u in [&mut by_param, &mut by_cc] {
        u.note_on(on(60, 0.7, 1));
        u.note_on(on(64, 0.6, 2));
        let mut x = play(u, 9_600);
        u.note_off(60, 1, 0.0);
        u.note_off(64, 2, 0.0);
        x.extend(play(u, 24_000));
        outs.push(x);
    }
    assert_null(
        &outs[0],
        &outs[1],
        0.0,
        "the pedal parameter against controller 64",
    );
    // The controller lifted while the parameter holds: still down.
    by_param.controller(Controller::Sustain, 0.0);
    assert_eq!(
        by_param.telemetry()[tel::PEDAL],
        1.0,
        "the higher of the two plays"
    );
}

fn rms_db(x: &[f32]) -> f64 {
    let e = x.iter().map(|v| (*v as f64) * (*v as f64)).sum::<f64>() / x.len().max(1) as f64;
    10.0 * math::log10(e.max(1e-24))
}

/// A lane on the pedal: down while the phrase is released, the notes ring on; lifted, the
/// dampers fall and they stop.
#[test]
fn a_lane_on_the_pedal_holds_and_releases_the_strings() {
    let plain = piano_project(&[], &PHRASE);
    let mut pedalled = plain.clone();
    let track = pedalled.tracks[0].id;
    let mut down = AutoPoint::new(Ticks::ZERO, 1.0);
    down.shape = Shape::Hold;
    let mut up = AutoPoint::new(Ticks::beats(5), 0.0);
    up.shape = Shape::Hold;
    let c = pedalled.make_automation_clip(
        "pedal",
        AutoTarget::Instrument {
            track,
            key: "pedal".into(),
        },
        Ticks::ZERO,
        Ticks::beats(8),
        vec![down, up],
    );
    pedalled.tracks[0].clips.push(c);
    let (a, b) = (render_of(&plain, 0.5), render_of(&pedalled, 0.5));
    // Interleaved stereo at 48 kHz, 120 BPM: a beat is 48 000 samples.
    let beats = |x: &[f32], from: f64, to: f64| {
        let (i, j) = ((from * 48_000.0) as usize, (to * 48_000.0) as usize);
        x[i.min(x.len())..j.min(x.len())].to_vec()
    };
    let held = rms_db(&beats(&b, 4.0, 4.8)) - rms_db(&beats(&a, 4.0, 4.8));
    assert!(
        held > 12.0,
        "the pedal holds the released notes: {held:.1} dB"
    );
    let after = rms_db(&beats(&b, 7.0, 7.8)) - rms_db(&beats(&b, 4.0, 4.8));
    assert!(
        after < -20.0,
        "lifted, the dampers stop them: {after:.1} dB"
    );
}

/// Review of the first delivery (1): the project played after the engine has run idle for
/// seconds (the transport stopped) equals the offline render, to the bit — model 2's strike
/// variation is seeded from the notes, never from the unit's running clock.
#[test]
fn played_after_idling_it_equals_the_offline_render() {
    let p = piano_project(&[], &PHRASE);
    assert_eq!(
        p.tracks[0].instrument.native().map(|n| n.get("model")),
        Some(2.0)
    );
    let offline = render_of(&p, 0.5);
    let snap = Arc::new(Snapshot::compile(&p, 1));
    let (mut tx, rx) = rtrb::RingBuffer::<EngineMessage>::new(256);
    let (etx, mut erx) = rtrb::RingBuffer::<EngineEvent>::new(4096);
    let mut proc_ = Processor::without_midi(SR as f64, rx, etx);
    for unit in cantus_engine::inst::units_for(&snap, SR, |_, _| false) {
        tx.push(EngineMessage::AddInstrument(unit)).unwrap();
    }
    tx.push(EngineMessage::SetSnapshot(snap)).unwrap();
    proc_.settle();
    // Three seconds and a bit with the transport stopped.
    let mut idle = vec![0f32; 512 * 2];
    for _ in 0..(3 * 48_000 / 512 + 3) {
        proc_.process(&mut idle, 2);
        while erx.pop().is_ok() {}
    }
    tx.push(EngineMessage::Seek(Ticks::ZERO)).unwrap();
    tx.push(EngineMessage::Play).unwrap();
    let frames = offline.len() / 2;
    let mut live = Vec::with_capacity(frames * 2);
    while live.len() / 2 < frames {
        let n = 333.min(frames - live.len() / 2);
        let mut buf = vec![0f32; n * 2];
        proc_.process(&mut buf, 2);
        live.extend_from_slice(&buf);
        while erx.pop().is_ok() {}
    }
    assert_null(&offline, &live, 0.0, "played after idling");
}

/// Review of the first delivery (1): a range render (an export of a range, a freeze, a
/// bounce) equals the same span of the whole render when no note rings across its start.
#[test]
fn a_range_render_equals_the_same_span_of_the_whole() {
    let late: Vec<(f64, f64, u8, u8)> = PHRASE
        .iter()
        .map(|(s, l, k, v)| (s + 4.0, *l, *k, *v))
        .collect();
    let p = piano_project(&[], &late);
    let whole = render(
        Arc::new(Snapshot::compile(&p, 1)),
        &RenderOptions {
            tail_seconds: 0.5,
            ..Default::default()
        },
    )
    .unwrap()
    .samples;
    let part = render(
        Arc::new(Snapshot::compile(&p, 1)),
        &RenderOptions {
            start: Ticks::beats(2),
            tail_seconds: 0.5,
            ..Default::default()
        },
    )
    .unwrap()
    .samples;
    // Two beats at 120 BPM: one second, 48 000 frames.
    let from = 48_000 * 2;
    let n = part.len().min(whole.len() - from);
    assert_null(&whole[from..from + n], &part[..n], 0.0, "a range render");
}
