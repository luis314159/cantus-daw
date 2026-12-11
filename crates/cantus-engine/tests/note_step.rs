//! r48:motor (ADR 0188) — a note's chance, repeats, pan and fine pitch through the engine:
//! the notes that have none are the same to the bit beside one that has; a chance is the
//! same each render, plays from the top as it exports and varies a loop pass by pass, and a
//! note left out is left out whole; a repeated note is the notes it stands for; pan and fine
//! pitch reach each instrument's voice as it starts; nothing depends on the block's size,
//! the workers or real time.

use cantus_core::model::note_expr::{ExprKind, ExprPoint, NoteExpr};
use cantus_core::note_step::NoteStep;
use cantus_core::*;
use cantus_dsp::nulltest::assert_null;
use cantus_engine::inst::{self as einst, InstrumentUnit, NoteExpression, NoteOn};
use cantus_engine::*;
use std::sync::{Arc, Mutex};

const SR: f64 = 48_000.0;
/// Frames of a beat at 120 BPM.
const BEAT: usize = 24_000;

fn native(kind: InstrumentKind) -> InstrumentSpec {
    InstrumentSpec::Native(NativeSpec::new(kind))
}

/// An Exemplar of one built-in sine over every key.
fn exemplar() -> InstrumentSpec {
    let mut s = NativeSpec::new(InstrumentKind::Sampler);
    s.set("z0.gen", 1.0);
    s.set("z0.mode", 2.0);
    InstrumentSpec::Native(s)
}

fn tympanum() -> InstrumentSpec {
    let mut s = NativeSpec::new(InstrumentKind::AcousticDrums);
    s.set_text(
        cantus_core::inst::tympanum::KIT_KEY,
        Some("model:studio".into()),
    )
    .unwrap();
    InstrumentSpec::Native(s)
}

fn pulsus() -> InstrumentSpec {
    InstrumentSpec::Pulsus(PulsusParams::default())
}

/// One track at 120 BPM, `notes` as `(beat, length in beats, key)` in a clip of eight beats.
fn song(inst: InstrumentSpec, notes: &[(f64, f64, u8)]) -> Project {
    let mut p = Project::new("step");
    p.tempo_bpm = 120.0;
    let mut t = p.make_track("T");
    t.instrument = inst;
    let mut c = p.make_clip("C", Ticks::ZERO, Ticks::beats(8));
    let ticks = |b: f64| Ticks((b * PPQ as f64) as i64);
    for &(at, len, key) in notes {
        let n = p.make_note(ticks(at), ticks(len), key, 100);
        c.notes.push(n);
    }
    t.clips.push(c);
    p.tracks.push(t);
    p
}

fn set(p: &mut Project, note: usize, f: impl FnOnce(&mut NoteStep)) {
    let n = &mut p.tracks[0].clips[0].notes[note];
    let mut s = n.step.unwrap_or_default();
    f(&mut s);
    n.step = s.stored();
}

fn opts(block: usize) -> RenderOptions {
    RenderOptions {
        end: Some(Ticks::beats(8)),
        tail_seconds: 0.5,
        block_frames: block,
        ..Default::default()
    }
}

fn offline(p: &Project, block: usize) -> Vec<f32> {
    render(Arc::new(Snapshot::compile(p, 1)), &opts(block))
        .unwrap()
        .samples
}

/// The energy of each channel between two beats.
fn sides(x: &[f32], from: f64, to: f64) -> (f64, f64) {
    let (a, b) = ((from * BEAT as f64) as usize, (to * BEAT as f64) as usize);
    let mut e = (0.0, 0.0);
    for f in x[2 * a..2 * b].chunks(2) {
        e.0 += f64::from(f[0]) * f64::from(f[0]);
        e.1 += f64::from(f[1]) * f64::from(f[1]);
    }
    e
}

/// Every instrument that gives a note its own pan, its own fine pitch or both.
fn playing() -> Vec<(&'static str, InstrumentSpec, u8, [bool; 2])> {
    use InstrumentKind as K;
    vec![
        (
            "Firmus",
            InstrumentSpec::Firmus(Default::default()),
            57,
            [false, true],
        ),
        ("Pulsus", pulsus(), 38, [true, true]),
        ("Exemplar", exemplar(), 57, [true, true]),
        ("Tympanum", tympanum(), 38, [true, true]),
        ("Unda", native(K::Wavetable), 57, [true, true]),
        ("Calor", native(K::Analog), 57, [true, true]),
        ("Modulus", native(K::Fm), 57, [true, true]),
        ("Gravis", native(K::Bass), 45, [false, true]),
        ("Fides", native(K::Resonator), 57, [false, true]),
        ("Arcus", native(K::BowedString), 57, [false, true]),
    ]
}

/// The table the lanes are offered by says what this file measures.
#[test]
fn what_is_offered_is_what_is_played() {
    use cantus_core::note_step::StepProp;
    for (name, inst, _, [pan, fine]) in playing() {
        let p = song(inst, &[]);
        let t = &p.tracks[0];
        assert_eq!(StepProp::Pan.plays_on(&p, t), pan, "{name}");
        assert_eq!(StepProp::Fine.plays_on(&p, t), fine, "{name}");
    }
}

/// The null: beside a note with every property, the notes before it are theirs to the bit;
/// a step of four defaults is none at all.
#[test]
fn the_notes_without_a_step_are_the_same_to_the_bit() {
    for (name, inst, key, _) in playing() {
        let plain = song(inst, &[(0.0, 0.5, key), (1.0, 0.5, key), (4.0, 1.0, key)]);
        let a = offline(&plain, 256);
        assert!(a.iter().any(|x| x.abs() > 1e-3), "{name} sounds");
        let mut p = plain.clone();
        set(&mut p, 2, |s| (s.pan, s.fine) = (-60, 40));
        let b = offline(&p, 256);
        let before = 2 * 4 * BEAT;
        assert_null(&a[..before], &b[..before], 0.0, name);
        assert!(a[before..] != b[before..], "{name}: the step is heard");
        for n in &mut p.tracks[0].clips[0].notes {
            n.step = Some(NoteStep::PLAIN);
        }
        assert_null(&a, &offline(&p, 256), 0.0, name);
    }
}

#[test]
fn a_notes_pan_stands_its_voice_where_it_says() {
    for (name, inst, key, [pan, _]) in playing() {
        if !pan {
            continue;
        }
        let notes = [(0.0, 0.5, key), (2.0, 0.5, key), (4.0, 0.5, key)];
        let mut p = song(inst, &notes);
        set(&mut p, 0, |s| s.pan = -100);
        set(&mut p, 2, |s| s.pan = 100);
        let x = offline(&p, 256);
        let of = |beat: f64| {
            let (l, r) = sides(&x, beat, beat + 0.5);
            10.0 * cantus_dsp::math::log10((l + 1e-12) / (r + 1e-12))
        };
        let (left, mid, right) = (of(0.0), of(2.0), of(4.0));
        assert!(
            left > mid + 6.0,
            "{name}: {left:.1} dB left, {mid:.1} in the middle"
        );
        assert!(
            right < mid - 6.0,
            "{name}: {right:.1} dB right, {mid:.1} in the middle"
        );
    }
}

/// The fine pitch is the pitch: a hundred cents up is the next key, where the key is only a
/// pitch; and for an instrument that reads a note's expression, what a bend drawn by hand at
/// the same height does, to the bit.
#[test]
fn a_fine_pitch_is_its_cents() {
    let up = |inst: InstrumentSpec| {
        let mut p = song(inst.clone(), &[(0.0, 1.0, 57)]);
        set(&mut p, 0, |s| s.fine = 100);
        (
            offline(&p, 256),
            offline(&song(inst, &[(0.0, 1.0, 58)]), 256),
        )
    };
    // (Its filter follows the key, as it does under a bend: kept still here.)
    let (a, b) = up(InstrumentSpec::Firmus(FirmusParams {
        key_track: 0.0,
        ..Default::default()
    }));
    assert_null(&a, &b, 0.0, "Firmus");
    let (a, b) = up(exemplar());
    assert_null(&a, &b, 1e-5, "Exemplar");
    for (name, inst, key, _) in playing().into_iter().skip(4) {
        let plain = song(inst, &[(0.0, 1.0, key), (2.0, 1.0, key)]);
        let mut fine = plain.clone();
        set(&mut fine, 1, |s| s.fine = -30);
        let mut bent = plain.clone();
        bent.tracks[0].clips[0].notes[1].expr = NoteExpr {
            bend: vec![ExprPoint(0, ExprKind::Bend.store(-0.3))],
            ..NoteExpr::default()
        }
        .boxed();
        let (a, b) = (offline(&fine, 256), offline(&bent, 256));
        assert_null(&a, &b, 0.0, name);
        assert!(a != offline(&plain, 256), "{name}: heard");
        // And the two together are their sum.
        set(&mut bent, 1, |s| s.fine = -30);
        let mut sum = plain.clone();
        sum.tracks[0].clips[0].notes[1].expr = NoteExpr {
            bend: vec![ExprPoint(0, ExprKind::Bend.store(-0.6))],
            ..NoteExpr::default()
        }
        .boxed();
        assert_null(&offline(&bent, 256), &offline(&sum, 256), 1e-4, name);
    }
}

/// What a mono instrument plays connected, as `(name, instrument, key)`.
fn connected(pan: bool) -> Vec<(&'static str, InstrumentSpec, u8)> {
    use InstrumentKind as K;
    let legato = |kind, mode: &str| {
        let mut s = NativeSpec::new(kind);
        s.set(mode, 2.0);
        s
    };
    let mut sampler = legato(K::Sampler, "mode");
    sampler.set("z0.gen", 1.0);
    sampler.set("z0.mode", 2.0);
    sampler.set("z0.root", 24.0); // the cycle's own key
    let mut v = vec![
        ("Unda", legato(K::Wavetable, "voice.mode"), 57),
        ("Calor", legato(K::Analog, "voice.mode"), 57),
        ("Modulus", legato(K::Fm, "mode"), 57),
        ("Exemplar", sampler, 57),
    ];
    if !pan {
        // (Bass's mode 0 is the connected one.)
        v.push(("Gravis", NativeSpec::new(K::Bass), 45));
        v.push(("Fides", legato(K::Resonator, "mode"), 57));
        v.push(("Arcus", legato(K::BowedString, "mode"), 57));
    }
    v.into_iter()
        .map(|(n, s, k)| (n, InstrumentSpec::Native(s), k))
        .collect()
}

/// How far from `key` the note heard between two beats is, in cents: where its own
/// frequency is strongest.
fn cents_off(x: &[f32], from: f64, to: f64, key: u8) -> i32 {
    use cantus_dsp::math;
    let (a, b) = ((from * BEAT as f64) as usize, (to * BEAT as f64) as usize);
    let m: Vec<f64> = x[2 * a..2 * b]
        .chunks(2)
        .map(|f| f64::from(f[0] + f[1]))
        .collect();
    let power = |c: i32| {
        let st = f64::from(key) - 69.0 + f64::from(c) / 100.0;
        let w = std::f64::consts::TAU * 440.0 * math::powf(2.0, st / 12.0) / SR;
        let (mut re, mut im) = (0.0, 0.0);
        for (i, v) in m.iter().enumerate() {
            let h = 0.5 - 0.5 * math::cos(std::f64::consts::TAU * i as f64 / m.len() as f64);
            re += v * h * math::cos(w * i as f64);
            im += v * h * math::sin(w * i as f64);
        }
        re * re + im * im
    };
    (-30..=30)
        .map(|c| c * 5)
        .max_by(|a, b| power(*a).total_cmp(&power(*b)))
        .unwrap()
}

/// A connected note has its own pan, never the one of the note it came from; and the note
/// it goes back to has its own again.
#[test]
fn a_connected_note_stands_where_it_says() {
    let mut wrong = Vec::new();
    for (name, inst, key) in connected(true) {
        let heard = |pans: [i8; 2], len: f64, from: f64| {
            let notes = [(0.0, len, key), (1.0, 1.0, key + 5)];
            let mut p = song(inst.clone(), &notes);
            set(&mut p, 0, |s| s.pan = pans[0]);
            set(&mut p, 1, |s| s.pan = pans[1]);
            let (l, r) = sides(&offline(&p, 256), from, from + 0.4);
            10.0 * cantus_dsp::math::log10((l + 1e-12) / (r + 1e-12))
        };
        // The first ends under the second; then the first held past it.
        for (len, from) in [(1.5, 1.55), (4.0, 1.55)] {
            let plain = heard([0, 0], len, from);
            let after = heard([-100, 0], len, from);
            if (after - plain).abs() > 1.0 {
                wrong.push(format!(
                    "{name}: {after:.1} dB left after a note on the left"
                ));
            }
            let own = heard([-100, 100], len, from);
            if own > plain - 6.0 {
                wrong.push(format!("{name}: {own:.1} dB: not its own"));
            }
        }
        let back = heard([-100, 0], 4.0, 2.5) - heard([0, 0], 4.0, 2.5);
        if back < 6.0 {
            wrong.push(format!("{name}: back to the first, {back:.1} dB left"));
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// The same of its fine pitch.
#[test]
fn a_connected_note_has_its_own_pitch() {
    let mut wrong = Vec::new();
    for (name, inst, key) in connected(false) {
        let heard = |fines: [i8; 2], from: f64, at: u8| {
            let notes = [(0.0, 4.0, key), (1.0, 1.0, key + 5)];
            let mut p = song(inst.clone(), &notes);
            set(&mut p, 0, |s| s.fine = fines[0]);
            set(&mut p, 1, |s| s.fine = fines[1]);
            cents_off(&offline(&p, 256), from, from + 0.4, at)
        };
        let plain = heard([0, 0], 1.55, key + 5);
        let after = heard([100, 0], 1.55, key + 5);
        if (after - plain).abs() > 15 {
            wrong.push(format!(
                "{name}: {after} cents after a sharp note, {plain} after none"
            ));
        }
        let own = heard([100, -50], 1.55, key + 5);
        if (own - plain + 50).abs() > 15 {
            wrong.push(format!("{name}: {own} cents, not its own"));
        }
        // (Fides and Arcus do not go back to a note held.)
        if !matches!(name, "Fides" | "Arcus") {
            let back = heard([100, 0], 2.5, key) - heard([0, 0], 2.5, key);
            if (back - 100).abs() > 15 {
                wrong.push(format!("{name}: back at {back} cents"));
            }
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

/// A copy of the engine taken while two connected notes are held has the pan and the pitch
/// of both: from its checkpoint, the note gone back to is the whole render's to the bit.
#[test]
fn a_copied_engine_goes_back_to_the_held_notes_own_step() {
    use cantus_engine::listen::{listen, Checkpoints, ListenOptions, Resumed};
    let mut spec = NativeSpec::new(InstrumentKind::Wavetable);
    spec.set("voice.mode", 2.0);
    let notes = [(0.0, 4.0, 57), (1.0, 1.0, 62)];
    let mut p = song(InstrumentSpec::Native(spec), &notes);
    set(&mut p, 0, |s| (s.pan, s.fine) = (-100, 50));
    let snap = Snapshot::compile(&p, 1);
    let at = Ticks(PPQ * 3 / 2);
    let mut kept = Checkpoints::default();
    let mut hear = |start: Ticks| {
        let o = ListenOptions {
            start,
            end: Some(Ticks::beats(8)),
            tail_seconds: 0.5,
            keep_audio: true,
            sections: vec![at],
            ..Default::default()
        };
        listen(&snap, &o, Vec::new(), Vec::new(), &mut kept, &mut |_| true).unwrap()
    };
    let whole = hear(Ticks::ZERO).audio;
    let (l, r) = sides(&whole, 2.5, 3.5);
    assert!(l > r * 100.0, "back on the left: {l} {r}");
    let from = hear(at);
    assert_eq!(from.resumed, Resumed::Checkpoint(at));
    let rest = &whole[BEAT * 3 / 2 * 2..];
    assert_eq!(from.audio.len(), rest.len());
    let first = from.audio.iter().zip(rest).position(|(a, b)| a != b);
    assert_eq!(first, None, "the first sample that differs");
}

/// Repeated four times, a note is four notes of a quarter of its length.
#[test]
fn a_repeated_note_is_the_notes_it_stands_for() {
    let firmus = || InstrumentSpec::Firmus(Default::default());
    let mut p = song(firmus(), &[(0.0, 1.0, 57), (3.0, 1.0, 60)]);
    set(&mut p, 0, |s| s.repeat = 4);
    let four = [0.0, 0.25, 0.5, 0.75].map(|b| (b, 0.25, 57u8));
    let mut notes = four.to_vec();
    notes.push((3.0, 1.0, 60));
    let q = song(firmus(), &notes);
    assert_null(&offline(&p, 256), &offline(&q, 256), 0.0, "a repeat");
}

// ---- The chance ------------------------------------------------------------------------

/// What an instrument heard: `(sample, what, note id, value)`.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Heard {
    On(u64),
    Off(u64),
    Step(u64, f32, f32),
    Value(u64, NoteExpression, f32),
}

#[derive(Debug)]
struct Ear {
    log: Arc<Mutex<Vec<(u64, Heard)>>>,
    at: u64,
    /// Whether it takes a note's step itself.
    takes: bool,
}

impl Ear {
    fn hear(&mut self, h: Heard) {
        self.log.lock().unwrap().push((self.at, h));
    }
}

impl InstrumentUnit for Ear {
    fn configure(&mut self, _spec: &NativeSpec, _assets: &einst::Assets) {}
    fn note_step(&mut self, id: u64, pan: f32, fine: f32) -> bool {
        if self.takes {
            self.hear(Heard::Step(id, pan, fine));
        }
        self.takes
    }
    fn note_on(&mut self, note: NoteOn) {
        self.hear(Heard::On(note.id));
    }
    fn note_off(&mut self, _key: u8, id: u64, _velocity: f32) {
        self.hear(Heard::Off(id));
    }
    fn expression(&mut self, id: u64, e: NoteExpression, value: f32) {
        self.hear(Heard::Value(id, e, value));
    }
    fn all_notes_off(&mut self) {}
    fn reset(&mut self) {}
    fn process(&mut self, l: &mut [f32], _r: &mut [f32]) -> bool {
        self.at += l.len() as u64;
        false
    }
    fn active_voices(&self) -> usize {
        0
    }
}

/// A processor whose one track's instrument is an ear.
struct Rig {
    p: Processor,
    tx: rtrb::Producer<EngineMessage>,
    rx: rtrb::Consumer<EngineEvent>,
    log: Arc<Mutex<Vec<(u64, Heard)>>>,
}

impl Rig {
    fn new(p: &Project, takes: bool) -> Rig {
        let log = Arc::new(Mutex::new(Vec::new()));
        let (tx, rx_engine) = rtrb::RingBuffer::<EngineMessage>::new(64);
        let (tx_engine, rx) = rtrb::RingBuffer::<EngineEvent>::new(4096);
        let proc = Processor::without_midi(SR, rx_engine, tx_engine);
        let mut r = Rig {
            p: proc,
            tx,
            rx,
            log: log.clone(),
        };
        r.tx.push(EngineMessage::AddInstrument(Box::new(NativeUnit {
            track: p.tracks[0].id,
            kind: UnitKind::Native(InstrumentKind::Wavetable),
            serial: 1,
            unit: Box::new(Ear { log, at: 0, takes }),
            automation: Default::default(),
        })))
        .unwrap();
        r.snapshot(p);
        r
    }

    fn snapshot(&mut self, p: &Project) {
        let mut s = Snapshot::compile(p, 1);
        s.metronome = false;
        let m = EngineMessage::SetSnapshot(Arc::new(s));
        self.tx.push(m).unwrap();
    }

    fn start(&mut self, at: Ticks) {
        self.tx.push(EngineMessage::Seek(at)).unwrap();
        self.tx.push(EngineMessage::Play).unwrap();
    }

    fn run(&mut self, frames: usize, block: usize) {
        let mut done = 0;
        while done < frames {
            let n = block.min(frames - done);
            let mut buf = vec![0f32; n * 2];
            self.p.process(&mut buf, 2);
            done += n;
            while self.rx.pop().is_ok() {}
        }
    }

    fn heard(&self) -> Vec<(u64, Heard)> {
        self.log.lock().unwrap().clone()
    }

    fn ons(&self) -> Vec<(u64, u64)> {
        let h = self.heard();
        h.iter()
            .filter_map(|(at, h)| match h {
                Heard::On(id) => Some((*at, *id)),
                _ => None,
            })
            .collect()
    }
}

/// Sixteen notes over eight beats, each with `chance`.
fn chances(chance: u8) -> Project {
    let notes: Vec<_> = (0..16).map(|k| (k as f64 * 0.5, 0.25, 57u8)).collect();
    let mut p = song(native(InstrumentKind::Wavetable), &notes);
    for n in &mut p.tracks[0].clips[0].notes {
        n.step = NoteStep {
            chance,
            ..NoteStep::PLAIN
        }
        .stored();
    }
    p
}

/// The notes of `p`'s first track the draw lets through in pass `pass`.
fn drawn(p: &Project, pass: u32) -> Vec<u64> {
    Snapshot::compile(p, 1).tracks[0]
        .events
        .iter()
        .filter(|e| e.is_on() && e.step.is_none_or(|s| s.plays(pass)))
        .map(|e| e.note.0)
        .collect()
}

#[test]
fn a_note_left_out_is_left_out_whole() {
    let mut p = chances(0);
    set(&mut p, 3, |s| s.chance = 100);
    for block in [37, 512] {
        let mut r = Rig::new(&p, false);
        r.start(Ticks::ZERO);
        r.run(8 * BEAT, block);
        let h = r.heard();
        let id = p.tracks[0].clips[0].notes[3].id.0;
        assert_eq!(
            h,
            vec![
                (BEAT as u64 * 3 / 2, Heard::On(id)),
                (BEAT as u64 * 7 / 4, Heard::Off(id)),
            ]
        );
    }
}

/// An export is the same file each time and what a play from the top sounds, whatever the
/// blocks; a play started mid-song (or an export of a range) draws every note it plays as
/// the export does.
#[test]
fn a_chance_is_the_exports_from_wherever_it_is_played() {
    let p = chances(50);
    let want = drawn(&p, 0);
    assert!((3..14).contains(&want.len()), "{} of 16", want.len());
    let a = offline(&p, 256);
    for block in [1, 37, 1024] {
        assert_null(&a, &offline(&p, block), 0.0, "the export again");
    }
    let ids = |r: &Rig| r.ons().iter().map(|x| x.1).collect::<Vec<u64>>();
    let mut r = Rig::new(&p, false);
    r.start(Ticks::ZERO);
    r.run(8 * BEAT, 333);
    assert_eq!(ids(&r), want);
    let mut r = Rig::new(&p, false);
    r.start(Ticks::beats(4));
    r.run(4 * BEAT, 333);
    let second_half: Vec<u64> = p.tracks[0].clips[0].notes[8..]
        .iter()
        .map(|n| n.id.0)
        .collect();
    let late: Vec<u64> = want
        .into_iter()
        .filter(|id| second_half.contains(id))
        .collect();
    assert_eq!(ids(&r), late);
}

/// A loop is a fresh draw each pass: its first pass the export's, then as the count of
/// passes says; a seek, or a stop and a start, begins the count again.
#[test]
fn a_loop_varies_from_pass_to_pass() {
    let mut p = chances(50);
    p.loop_enabled = true;
    p.loop_region = Some(LoopRegion {
        start: Ticks::ZERO,
        end: Ticks::beats(8),
    });
    let passes = 6u32;
    let mut r = Rig::new(&p, false);
    r.start(Ticks::ZERO);
    r.run(8 * BEAT * passes as usize, 480);
    let ons = r.ons();
    let mut seen = std::collections::BTreeSet::new();
    for pass in 0..passes {
        let (a, b) = (
            u64::from(pass) * 8 * BEAT as u64,
            u64::from(pass + 1) * 8 * BEAT as u64,
        );
        let got: Vec<u64> = ons
            .iter()
            .filter(|(at, _)| (a..b).contains(at))
            .map(|x| x.1)
            .collect();
        assert_eq!(got, drawn(&p, pass), "pass {pass}");
        seen.insert(got);
    }
    assert!(
        seen.len() >= 5,
        "{} different passes of {passes}",
        seen.len()
    );
    // Every note-on has its note-off or is cut by the wrap: no note-off without one.
    let h = r.heard();
    let offs = h.iter().filter(|(_, h)| matches!(h, Heard::Off(_))).count();
    assert!(offs <= ons.len());
    // A seek starts the count again.
    let before = ons.len();
    r.start(Ticks::ZERO);
    r.run(8 * BEAT, 480);
    let again: Vec<u64> = r.ons()[before..].iter().map(|x| x.1).collect();
    assert_eq!(again, drawn(&p, 0));
}

/// Edited while it would sound, a note left out sends no stray note-off, and one that sounds
/// keeps its own.
#[test]
fn an_edit_under_a_note_left_out_sends_no_stray_note_off() {
    for (from, to) in [(0u8, 100u8), (100, 0)] {
        let mut p = song(native(InstrumentKind::Wavetable), &[(0.0, 2.0, 57)]);
        set(&mut p, 0, |s| s.chance = from);
        let mut r = Rig::new(&p, false);
        r.start(Ticks::ZERO);
        r.run(BEAT, 256);
        set(&mut p, 0, |s| s.chance = to);
        r.snapshot(&p);
        r.run(2 * BEAT, 256);
        let h = r.heard();
        let want = usize::from(from == 100);
        let count = |f: fn(&Heard) -> bool| h.iter().filter(|(_, x)| f(x)).count();
        assert_eq!(count(|x| matches!(x, Heard::On(_))), want, "{h:?}");
        assert_eq!(count(|x| matches!(x, Heard::Off(_))), want, "{h:?}");
    }
}

/// A chance takes no turn from the round robin: the note that plays after one left out is
/// the sample it was.
#[test]
fn a_note_left_out_keeps_the_others_turns() {
    // A kit seeds each hit by its ordinal: the third snare is its own to the bit.
    let notes = [(0.0, 0.25, 38u8), (2.0, 0.25, 38), (4.0, 0.25, 38)];
    for inst in [pulsus(), exemplar()] {
        let plain = song(inst, &notes);
        let mut p = plain.clone();
        set(&mut p, 1, |s| s.chance = 0);
        let (a, b) = (offline(&plain, 256), offline(&p, 256));
        let (from, to) = (2 * 2 * BEAT, 2 * 3 * BEAT);
        assert!(b[from..to].iter().all(|x| x.abs() < 1e-4), "left out");
        assert_null(&a[2 * from..], &b[2 * from..], 1e-6, "the third");
        assert_null(&a[..from], &b[..from], 0.0, "the first");
    }
}

/// Through a note effect: the note left out never reaches it, the one that plays keeps its
/// pan and its pitch.
#[test]
fn a_note_effect_is_given_only_the_notes_that_play() {
    use cantus_core::notefx::{NoteEffect, NoteFxId, NoteFxType};
    let mut p = song(
        native(InstrumentKind::Wavetable),
        &[(0.0, 0.5, 57), (1.0, 0.5, 57)],
    );
    set(&mut p, 0, |s| s.chance = 0);
    set(&mut p, 1, |s| (s.pan, s.fine) = (25, -10));
    let id = NoteFxId(p.alloc_id());
    p.tracks[0].note_fx = vec![NoteEffect::new(id, NoteFxType::Scale)];
    let mut r = Rig::new(&p, true);
    r.start(Ticks::ZERO);
    r.run(2 * BEAT, 100);
    let h = r.heard();
    assert_eq!(h.len(), 3, "{h:?}");
    assert!(
        matches!(h[0].1, Heard::Step(_, pan, fine) if pan == 0.25 && fine == -0.1),
        "{h:?}"
    );
    assert_eq!(h[1].0, BEAT as u64);
}

/// A unit that does not take a note's step itself is given it as the note's expression,
/// right after its note-on.
#[test]
fn a_step_reaches_a_unit_one_way_or_the_other() {
    let mut p = song(native(InstrumentKind::Wavetable), &[(1.0, 0.5, 57)]);
    set(&mut p, 0, |s| (s.pan, s.fine) = (-50, 25));
    let id = p.tracks[0].clips[0].notes[0].id.0;
    let run = |takes| {
        let mut r = Rig::new(&p, takes);
        r.start(Ticks::ZERO);
        r.run(BEAT + 100, 64);
        r.heard().into_iter().map(|x| x.1).collect::<Vec<_>>()
    };
    assert_eq!(run(true), vec![Heard::Step(id, -0.5, 0.25), Heard::On(id)]);
    assert_eq!(
        run(false),
        vec![
            Heard::On(id),
            Heard::Value(id, NoteExpression::Tuning, 0.25),
            Heard::Value(id, NoteExpression::Pan, -0.5),
        ]
    );
}

// ---- The engine's invariants -----------------------------------------------------------

/// A track of every instrument, each playing eight notes with every property.
fn every() -> Project {
    let mut p = Project::new("every");
    p.tempo_bpm = 120.0;
    for (k, (_, inst, key, _)) in playing().into_iter().enumerate() {
        let notes: Vec<_> = (0..8).map(|i| (i as f64 * 0.75, 0.5, key)).collect();
        let mut q = song(inst, &notes);
        for (i, n) in q.tracks[0].clips[0].notes.iter_mut().enumerate() {
            let (i, k) = (i as i32, k as i32);
            n.step = NoteStep {
                chance: 60 + (i * 5) as u8,
                repeat: 1 + (i % 3) as u8,
                pan: ((i * 37 + k * 11) % 201 - 100) as i8,
                fine: ((i * 53 + k * 7) % 201 - 100) as i8,
            }
            .stored();
        }
        let mut t = q.tracks.remove(0);
        t.id = TrackId(p.alloc_id());
        t.clips[0].id = ClipId(p.alloc_id());
        for n in &mut t.clips[0].notes {
            n.id = NoteId(p.alloc_id());
        }
        p.tracks.push(t);
    }
    p
}

#[test]
fn the_blocks_and_the_workers_change_no_sample() {
    let p = every();
    let want = offline(&p, 256);
    for block in [37, 64, 1024] {
        assert_null(&want, &offline(&p, block), 0.0, &format!("block {block}"));
    }
    for workers in [Workers::SERIAL, Workers::parallel(3)] {
        let snap = Arc::new(Snapshot::compile(&p, 1));
        let (mut tx, rx_engine) = rtrb::RingBuffer::<EngineMessage>::new(64);
        let (tx_engine, mut rx) = rtrb::RingBuffer::<EngineEvent>::new(4096);
        let mut proc = Processor::without_midi(SR, rx_engine, tx_engine);
        proc.set_workers(workers);
        proc.hold_parts_for(&snap);
        for unit in einst::units_for(&snap, SR as f32, |_, _| false) {
            tx.push(EngineMessage::AddInstrument(unit)).unwrap();
        }
        tx.push(EngineMessage::Automation(AutomationRuntime::build(&snap)))
            .unwrap();
        tx.push(EngineMessage::SetSnapshot(snap)).unwrap();
        tx.push(EngineMessage::Seek(Ticks::ZERO)).unwrap();
        tx.push(EngineMessage::Play).unwrap();
        let total = want.len() / 2;
        let mut out = Vec::with_capacity(want.len());
        let sizes = [128usize, 333, 512, 96, 1024, 17, 5];
        let mut i = 0;
        while out.len() / 2 < total {
            let n = sizes[i % sizes.len()].min(total - out.len() / 2);
            i += 1;
            let mut buf = vec![0f32; n * 2];
            proc.process(&mut buf, 2);
            out.extend_from_slice(&buf);
            while rx.pop().is_ok() {}
        }
        let played = 2 * 8 * BEAT;
        assert_null(&want[..played], &out[..played], 0.0, "real time");
    }
}
