//! r47:drummer (ADR 0183) — the rudiments end to end, through `CantusApp::assemble` and the
//! real engine played in real time: on a kit track the roll's technique field offers the
//! four rudiments; a flam and a roll painted with it (the menu's pick sets the brush, a
//! drawn note is born with it — the path the roll's paint and draw take) sound as meant —
//! on a General MIDI kit (Pulsus, Cantus's grace notes: the path a hosted kit takes) the
//! flam's grace 30 ms early and the roll's eight strokes 75 ms apart, measured on the
//! render; on Tympanum its own flam, sounding before the beat.

use cantus_core::pads::PulsusParams;
use cantus_core::play_profile::tech;
use cantus_core::play_profile_inst::Family;
use cantus_core::{Command, InstrumentSpec, Project, Ticks, TrackId, PPQ};
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::i18n::Locale;
use cantus_ui::views::piano_roll::tech as roll;
use cantus_ui::CantusApp;

const SR: usize = 48_000;
const SNARE: u8 = 38;
/// 100 BPM: a beat is 0.6 s, 28 800 samples.
const BPM: f64 = 100.0;
const BEAT: usize = 28_800;

/// One test at a time: they share the data folder.
fn turn() -> std::sync::MutexGuard<'static, ()> {
    static M: std::sync::Mutex<()> = std::sync::Mutex::new(());
    M.lock().unwrap_or_else(|e| e.into_inner())
}

fn boot(inst: InstrumentSpec) -> (CantusApp, cantus_engine::Processor, TrackId) {
    static DIR: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    let data = DIR
        .get_or_init(|| {
            let d = tempfile::tempdir().unwrap();
            std::env::set_var("CANTUS_DATA_DIR", d.path());
            std::fs::write(
                d.path().join("settings.json"),
                r#"{"audio_setup":{"setup_done":true}}"#,
            )
            .unwrap();
            d
        })
        .path();
    let mut p = Project::new("drummer");
    p.tempo_bpm = BPM;
    let mut t = p.make_track("Drums");
    t.instrument = inst;
    let track = t.id;
    p.tracks.push(t);
    let files = Files::read(data, Some(Locale::En));
    let ctx = egui::Context::default();
    let (engine, proc_) = EngineHandle::manual(48_000.0);
    let app = CantusApp::assemble(&ctx, files, Some(p), engine, None, None, None, false);
    (app, proc_, track)
}

/// `seconds` from the song's start, mono, through the processor in blocks of 512.
fn play(app: &mut CantusApp, proc_: &mut cantus_engine::Processor, seconds: f64) -> Vec<f32> {
    app.sync_engine();
    app.seek(Ticks::ZERO);
    app.toggle_play();
    app.sync_engine();
    let frames = (SR as f64 * seconds) as usize;
    let mut out = Vec::with_capacity(frames * 2);
    while out.len() < frames * 2 {
        let mut buf = vec![0f32; 512 * 2];
        proc_.process(&mut buf, 2);
        out.extend_from_slice(&buf);
    }
    app.toggle_play();
    app.sync_engine();
    out.chunks_exact(2).map(|f| 0.5 * (f[0] + f[1])).collect()
}

/// A snare drawn as the roll draws one: born with the brush.
fn draw(app: &mut CantusApp, track: TrackId, clip: cantus_core::ClipId, at: Ticks, len: Ticks) {
    let mut n = app.bus.new_note(at, len, SNARE, 110);
    n.tech = roll::born_with(roll::brush(app, track), None);
    assert!(app.exec(Command::InsertNotes {
        track,
        clip,
        notes: vec![n],
    }));
}

/// A kit track with a flam on beat 1 and a beat-long roll on beat 3 (`with` false: the
/// same two snares plain); the render.
fn take(inst: InstrumentSpec, with: bool) -> Vec<f32> {
    let (mut app, mut proc_, track) = boot(inst);
    let prof = roll::profile(&mut app, track);
    assert_eq!(prof.family, Family::Drums);
    for r in [tech::FLAM, tech::DRAG, tech::RUFF, tech::ROLL] {
        assert!(prof.offers(r), "the technique field offers {r:?}");
    }
    let clip = app.bus.new_clip("Snare", Ticks::ZERO, Ticks::beats(4));
    let clip_id = clip.id;
    assert!(app.exec(Command::InsertClip {
        track,
        clip: Box::new(clip)
    }));
    roll::set_brush(&mut app, track, with.then_some(tech::FLAM));
    draw(&mut app, track, clip_id, Ticks::beats(1), Ticks(PPQ / 4));
    roll::set_brush(&mut app, track, with.then_some(tech::ROLL));
    draw(&mut app, track, clip_id, Ticks::beats(3), Ticks(PPQ));
    let notes = &app
        .project()
        .track(track)
        .unwrap()
        .clip(clip_id)
        .unwrap()
        .notes;
    if with {
        assert!(notes[0].tech.unwrap().has(tech::FLAM));
        assert!(notes[1].tech.unwrap().has(tech::ROLL));
    } else {
        assert!(notes.iter().all(|n| n.tech.is_none()));
    }
    play(&mut app, &mut proc_, 4.5)
}

/// Onsets: 1 ms windows whose energy jumps eightfold over the 10 ms before and passes
/// `floor`, 20 ms apart at least; in samples.
fn onsets(x: &[f32], from: usize, to: usize, floor: f32) -> Vec<usize> {
    let w = 48;
    let e: Vec<f32> = (from / w..to / w)
        .map(|i| x[i * w..(i + 1) * w].iter().map(|v| v * v).sum::<f32>())
        .collect();
    let mut out: Vec<usize> = Vec::new();
    for i in 10..e.len() {
        let before = e[i - 10..i].iter().sum::<f32>() / 10.0;
        if e[i] > floor && e[i] > 8.0 * before.max(1e-12) {
            let at = from + i * w;
            if out.last().is_none_or(|l| at - l >= 20 * w) {
                out.push(at);
            }
        }
    }
    out
}

fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0f32, |m, v| m.max(v.abs()))
}

fn ms(samples: f64) -> f64 {
    samples * 1000.0 / SR as f64
}

#[test]
fn a_flam_and_a_roll_painted_on_a_general_midi_kit_sound_as_grace_notes_and_strokes() {
    let _t = turn();
    let gm = || InstrumentSpec::Pulsus(PulsusParams::studio());
    let plain = take(gm(), false);
    let x = take(gm(), true);
    let floor = 1e-3 * peak(&plain).powi(2) * 48.0;
    // The plain snare on beat 1 starts on its beat; the flam's grace 30 ms before it.
    let p1 = onsets(&plain, BEAT - 4_800, BEAT + 4_800, floor);
    let f1 = onsets(&x, BEAT - 4_800, BEAT + 4_800, floor);
    assert_eq!(p1.len(), 1, "{p1:?}");
    assert!(
        p1[0].abs_diff(BEAT) <= 96,
        "the plain stroke on its beat: {}",
        p1[0]
    );
    assert_eq!(f1.len(), 2, "a grace and its stroke: {f1:?}");
    let lead = ms((BEAT as f64) - f1[0] as f64);
    assert!(
        (lead - 30.0).abs() <= 2.0,
        "the grace leads by {lead:.1} ms"
    );
    assert!(
        f1[1].abs_diff(BEAT) <= 96,
        "the stroke on its beat: {}",
        f1[1]
    );
    // The roll over beat 3: eight strokes at 32nds, 75 ms apart (100 BPM).
    let r = onsets(&x, 3 * BEAT - 2_400, 4 * BEAT - 1_000, floor);
    assert_eq!(r.len(), 8, "{r:?}");
    for w in r.windows(2) {
        let gap = ms((w[1] - w[0]) as f64);
        assert!(
            (gap - 75.0).abs() <= 2.0,
            "strokes {gap:.1} ms apart: {r:?}"
        );
    }
    let plain_roll = onsets(&plain, 3 * BEAT - 2_400, 4 * BEAT - 1_000, floor);
    assert_eq!(plain_roll.len(), 1, "unrolled: one stroke {plain_roll:?}");
}

#[test]
fn a_flam_painted_on_tympanum_plays_its_own_stroke_before_the_beat() {
    let _t = turn();
    let plain = take(cantus_ui::grooves::tympanum_spec(), false);
    let x = take(cantus_ui::grooves::tympanum_spec(), true);
    // Before beat 1 the plain take is silent; the flam's grace sounds there (its figure's
    // lead, 17–30 ms), and the roll keeps sounding over the whole of beat 3.
    assert!(peak(&plain) > 0.01, "Tympanum sounds: {}", peak(&plain));
    let early = |y: &[f32]| peak(&y[BEAT - (0.035 * SR as f64) as usize..BEAT - 480]);
    assert!(early(&plain) < 1e-4, "plain: silent before the beat");
    assert!(
        early(&x) > 0.05 * peak(&plain),
        "the flam's grace before the beat: {} against {}",
        early(&x),
        peak(&plain)
    );
    let late = |y: &[f32]| peak(&y[3 * BEAT + BEAT / 2..4 * BEAT - 480]);
    assert!(
        late(&x) > 3.0 * late(&plain),
        "the roll still sounding late in its beat: {} against {}",
        late(&x),
        late(&plain)
    );
}

/// The integrated review: *Duplicate track* (the track menu's item) copied clips and note
/// effects but not the drum feel — the copy played straight. Now the feel goes with it, in
/// the same undo step, and the copy's strokes land where the original's do.
#[test]
fn a_duplicated_track_keeps_its_drum_feel_in_one_undo_step() {
    use cantus_core::drumfeel::{DrumFeel, RowFeel};
    let _t = turn();
    let (mut app, _proc, track) = boot(InstrumentSpec::Pulsus(PulsusParams::studio()));
    let clip = app.bus.new_clip("Hats", Ticks::ZERO, Ticks::beats(2));
    let clip_id = clip.id;
    assert!(app.exec(Command::InsertClip {
        track,
        clip: Box::new(clip)
    }));
    let hats = (0..4)
        .map(|k| app.bus.new_note(Ticks(k * PPQ / 2), Ticks(PPQ / 4), 42, 90))
        .collect();
    assert!(app.exec(Command::InsertNotes {
        track,
        clip: clip_id,
        notes: hats,
    }));
    let mut row = RowFeel::new(42);
    row.swing = 66;
    row.grid = cantus_core::drumfeel::SwingGrid::Eighths;
    // (No humanise: it draws from each note's id, and the copy's notes have their own.)
    assert!(app.exec(Command::SetDrumFeel {
        track,
        feel: Some(Box::new(DrumFeel::new(track).with_row(row))),
    }));
    let before = app.project().clone();
    cantus_ui::views::arrangement::menus::duplicate(&mut app, track);
    let p = app.project();
    assert_eq!(p.tracks.len(), 2);
    let copy = p.tracks[1].id;
    let feel = cantus_core::drumfeel::feel_of(p, copy).expect("the copy keeps the feel");
    assert_eq!(
        feel.rows,
        cantus_core::drumfeel::feel_of(p, track).unwrap().rows
    );
    // It plays as the original: the same strokes at the same ticks.
    let s = cantus_core::Snapshot::compile(p, 1);
    let ticks = |i: usize| {
        s.tracks[i]
            .events
            .iter()
            .map(|e| e.tick)
            .collect::<Vec<_>>()
    };
    assert_eq!(ticks(0), ticks(1));
    let second = s.tracks[1]
        .events
        .iter()
        .filter(|e| e.is_on())
        .nth(1)
        .unwrap();
    assert!(
        second.tick > Ticks(PPQ / 2 + 100),
        "the second hat swung late, not straight: {:?}",
        second.tick
    );
    // One undo takes the copy and its feel away together.
    app.undo();
    let mut back = app.project().clone();
    back.next_id = before.next_id; // ids handed out are never handed back
    assert_eq!(back, before);
}
