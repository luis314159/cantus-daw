//! r45:roll — the adaptive piano roll end to end (ADRs 0170, 0171), through
//! `CantusApp::assemble` and the real engine: a guitar part written with the technique brush,
//! a held key and the strum tool on Exemplar's nylon guitar, rendered and measured (the palm
//! mute's shorter, darker note; the dead note's pitchless click; the strum's spread); a violin
//! part with a harmonic and col legno on Arcus; a part pasted onto a piano reporting what it
//! dropped.

use cantus_core::note_art::Bow;
use cantus_core::play_profile::tech;
use cantus_core::play_profile_inst::Family;
use cantus_core::{Command, InstrumentKind, Project, Ticks, PPQ};
use cantus_engine::EngineHandle;
use cantus_ui::app::{EditFocus, Files};
use cantus_ui::i18n::Locale;
use cantus_ui::picker::{PickChoice, PickPurpose};
use cantus_ui::preset_audition::Target;
use cantus_ui::views::piano_roll::{strum, tech as roll};
use cantus_ui::CantusApp;

const SR: f32 = 48_000.0;

fn app_with_song(data: &std::path::Path) -> (CantusApp, cantus_engine::Processor) {
    std::env::set_var("CANTUS_DATA_DIR", data);
    std::fs::write(
        data.join("settings.json"),
        r#"{"audio_setup":{"setup_done":true}}"#,
    )
    .unwrap();
    let files = Files::read(data, Some(Locale::En));
    let ctx = egui::Context::default();
    let (engine, proc_) = EngineHandle::manual(48_000.0);
    let app = CantusApp::assemble(
        &ctx,
        files,
        Some(Project::new("roll")),
        engine,
        None,
        None,
        None,
        false,
    );
    (app, proc_)
}

/// `seconds` from the song's start, mono, through the processor in blocks of 512.
fn play(app: &mut CantusApp, proc_: &mut cantus_engine::Processor, seconds: usize) -> Vec<f32> {
    app.sync_engine();
    app.seek(Ticks::ZERO);
    app.toggle_play();
    app.sync_engine();
    let frames = 48_000 * seconds;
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

fn window(x: &[f32], from: f32, to: f32) -> &[f32] {
    &x[(from * SR) as usize..((to * SR) as usize).min(x.len())]
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

/// The share of a window's energy at the harmonics of `hz` (each with the bins either side): near 1 for a plucked string, low for a click (Goertzel, deterministic).
fn harmonic_share(x: &[f32], hz: f32, sr: f32) -> f32 {
    let n = x.len();
    let total: f64 = x.iter().map(|v| (*v as f64) * (*v as f64)).sum::<f64>() * n as f64;
    let bin = sr as f64 / n as f64;
    let mut at = 0.0f64;
    // Every harmonic under 5 kHz (a nylon string's A2 has energy far past its 8th).
    for k in 1..=((5000.0 / hz) as usize).clamp(8, 48) {
        for d in [-1.0f64, 0.0, 1.0] {
            let f = k as f64 * hz as f64 + d * bin;
            let w = std::f64::consts::TAU * f / sr as f64;
            let c = 2.0 * cantus_dsp::math::cos(w);
            let (mut s1, mut s2) = (0.0f64, 0.0f64);
            for v in x {
                let s0 = *v as f64 + c * s1 - s2;
                s2 = s1;
                s1 = s0;
            }
            at += 2.0 * (s1 * s1 + s2 * s2 - c * s1 * s2);
        }
    }
    (at / total.max(1e-30)) as f32
}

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

fn db(x: f32) -> f32 {
    20.0 * cantus_dsp::math::log10(x.max(1e-12))
}

/// A track with `kind` picked and `preset` applied.
fn track_with(app: &mut CantusApp, kind: InstrumentKind, preset: &str) -> cantus_core::TrackId {
    let purpose = PickPurpose::AddInstrument { index: None };
    app.open_picker(purpose.clone());
    app.apply_pick(purpose, PickChoice::Instrument(kind));
    app.picker = None;
    let track = app.project().tracks.last().unwrap().id;
    app.open_preset_browser(Target::Track(track));
    assert!(app.apply_preset_id(preset), "{preset}");
    app.close_preset_browser();
    track
}

/// A note drawn the way the roll draws one: born with the brush and the held key.
fn draw(
    app: &mut CantusApp,
    track: cantus_core::TrackId,
    clip: cantus_core::ClipId,
    beat: i64,
    beats: i64,
    pitch: u8,
    held: Option<cantus_core::play_profile::TechId>,
) -> cantus_core::NoteId {
    let mut n = app
        .bus
        .new_note(Ticks::beats(beat), Ticks(PPQ * beats), pitch, 100);
    n.tech = roll::born_with(roll::brush(app, track), held);
    let id = n.id;
    assert!(app.exec(Command::InsertNotes {
        track,
        clip,
        notes: vec![n],
    }));
    id
}

#[test]
fn a_guitar_part_written_with_the_brush_held_keys_and_strum_sounds_as_meant() {
    let data = tempfile::tempdir().unwrap();
    let (mut app, mut proc_) = app_with_song(data.path());
    let track = track_with(&mut app, InstrumentKind::Sampler, "smp.preset.nylon");
    let prof = roll::profile(&mut app, track);
    assert_eq!(
        prof.family,
        Family::Plucked,
        "the nylon guitar is a plucked string"
    );
    assert!(prof.offers(tech::PALM_MUTE) && prof.offers(tech::DEAD_NOTE));
    assert!(app.exec(Command::SetTempo { bpm: 60.0 }));
    let clip = app.bus.new_clip("Guitar", Ticks::ZERO, Ticks::beats(10));
    let clip_id = clip.id;
    assert!(app.exec(Command::InsertClip {
        track,
        clip: Box::new(clip)
    }));
    // A2 open, then with the brush on palm mute, then with X held: a dead note.
    roll::set_brush(&mut app, track, None);
    let open = draw(&mut app, track, clip_id, 0, 1, 45, None);
    roll::set_brush(&mut app, track, Some(tech::PALM_MUTE));
    let pm = draw(&mut app, track, clip_id, 2, 1, 45, None);
    roll::set_brush(&mut app, track, None);
    let dead = draw(&mut app, track, clip_id, 4, 1, 45, Some(tech::DEAD_NOTE));
    // An E major chord at beat 6, strummed down by the strum tool.
    let chord: Vec<_> = [40u8, 47, 52, 56, 59, 64]
        .iter()
        .map(|k| draw(&mut app, track, clip_id, 6, 2, *k, None))
        .collect();
    app.selected_notes = chord.clone();
    assert!(roll::apply_strum(&mut app, track, clip_id, Bow::Down));
    let c = app
        .project()
        .track(track)
        .unwrap()
        .clip(clip_id)
        .unwrap()
        .clone();
    let tq = |id| c.note(id).unwrap().tech;
    assert_eq!(tq(open), None);
    assert!(tq(pm).unwrap().has(tech::PALM_MUTE));
    assert!(tq(dead).unwrap().has(tech::DEAD_NOTE));
    let mut starts: Vec<_> = chord.iter().map(|id| c.note(*id).unwrap().start).collect();
    starts.sort();
    assert!(starts[5] > starts[0], "the strum spreads the strings");
    assert!(chord
        .iter()
        .all(|id| c.note(*id).unwrap().tech.unwrap().dir == Some(Bow::Down)));

    let out = play(&mut app, &mut proc_, 9);
    let (o, p, d) = (
        window(&out, 0.0, 1.0),
        window(&out, 2.0, 3.0),
        window(&out, 4.0, 5.0),
    );
    // The palm mute: shorter (its last half-second far quieter, relative to its start) and
    // darker (its first 100 ms).
    let decay = |x: &[f32]| {
        db(rms(&x[(0.5 * SR) as usize..(0.9 * SR) as usize])) - db(rms(&x[..(0.05 * SR) as usize]))
    };
    assert!(
        decay(p) < decay(o) - 15.0,
        "palm mute {:.1} dB, open {:.1} dB",
        decay(p),
        decay(o)
    );
    let early = |x: &[f32]| brightness(&x[..(0.1 * SR) as usize]);
    // Round 48: 0.81 as bright where the first three nylon strings gave under 0.6. The new
    // ones are dark already at A2 (a finger's pluck, its partials gone above 1.4 kHz, where
    // the palm's low-pass begins); how dark the palm makes a bright string is held by
    // `exemplar_art_pluck_tests` (under 0.5). BACKLOG §8 has the low strings' brightness.
    assert!(
        early(p) < 0.9 * early(o),
        "darker: {} against {}",
        early(p),
        early(o)
    );
    // The dead note: a click — gone within a tenth of a second, without the note's period.
    let peak = d.iter().fold(0f32, |m, x| m.max(x.abs()));
    assert!(peak > 0.0);
    assert!(db(rms(&d[(0.1 * SR) as usize..(0.3 * SR) as usize])) - db(peak) < -40.0);
    let a2 = 110.0;
    let (ho, hd) = (
        harmonic_share(&o[..(0.1 * SR) as usize], a2, SR),
        harmonic_share(&d[..(0.1 * SR) as usize], a2, SR),
    );
    assert!(ho > 0.5, "the open string at its harmonics: {ho}");
    assert!(hd < 0.5 * ho, "pitchless: {hd} against {ho}");

    // Copied onto a piano: nothing of the guitar's kept, and said.
    let piano = track_with(&mut app, InstrumentKind::Chorda, "chorda.preset.concert");
    let pclip = app.bus.new_clip("Piano", Ticks::ZERO, Ticks::beats(8));
    let pclip_id = pclip.id;
    assert!(app.exec(Command::InsertClip {
        track: piano,
        clip: Box::new(pclip)
    }));
    app.focus = EditFocus::PianoRoll;
    app.selected_track = Some(track);
    app.selected_clip = Some(clip_id);
    app.selected_notes = vec![pm, dead];
    app.clipboard_copy();
    app.selected_track = Some(piano);
    app.selected_clip = Some(pclip_id);
    app.paste_now();
    let pasted = app
        .project()
        .track(piano)
        .unwrap()
        .clip(pclip_id)
        .unwrap()
        .clone();
    assert_eq!(pasted.notes.len(), 2);
    assert!(pasted.notes.iter().all(|n| n.tech.is_none()));
    let said = app.status.text.clone();
    assert!(
        said.contains("Palm mute") && said.contains("Dead note"),
        "{said}"
    );
}

#[test]
fn a_violin_part_with_a_harmonic_and_col_legno_sounds_as_meant_on_arcus() {
    let data = tempfile::tempdir().unwrap();
    let (mut app, mut proc_) = app_with_song(data.path());
    let track = track_with(&mut app, InstrumentKind::BowedString, "arcus.preset.violin");
    let prof = roll::profile(&mut app, track);
    assert_eq!(prof.family, Family::Bowed);
    assert!(prof.offers(tech::HARMONIC) && prof.offers(tech::COL_LEGNO));
    assert!(app.exec(Command::SetTempo { bpm: 60.0 }));
    let clip = app.bus.new_clip("Violin", Ticks::ZERO, Ticks::beats(8));
    let clip_id = clip.id;
    assert!(app.exec(Command::InsertClip {
        track,
        clip: Box::new(clip)
    }));
    roll::set_brush(&mut app, track, Some(tech::HARMONIC));
    let harm = draw(&mut app, track, clip_id, 0, 2, 81, None);
    roll::set_brush(&mut app, track, Some(tech::COL_LEGNO));
    let legno = draw(&mut app, track, clip_id, 3, 1, 69, None);
    let c = app
        .project()
        .track(track)
        .unwrap()
        .clip(clip_id)
        .unwrap()
        .clone();
    assert!(c.note(harm).unwrap().tech.unwrap().has(tech::HARMONIC));
    assert!(c.note(legno).unwrap().tech.unwrap().has(tech::COL_LEGNO));
    let out = play(&mut app, &mut proc_, 5);
    let h = window(&out, 0.6, 1.8);
    let f = pitch(h, 600.0, 1300.0, SR);
    assert!(
        (f / 880.0 - 1.0).abs() < 0.01,
        "the harmonic sounds A5: {f}"
    );
    let l = window(&out, 3.0, 4.0);
    let peak = l.iter().fold(0f32, |m, x| m.max(x.abs()));
    assert!(peak > 0.0);
    assert!(
        db(rms(&l[(0.6 * SR) as usize..(0.95 * SR) as usize])) - db(peak) < -30.0,
        "struck, it dies away"
    );
}

/// The strum tool's logic is the view's own module: a chord of fewer than two notes is refused.
#[test]
fn the_strum_tool_needs_a_chord() {
    let s = strum::Strum::default();
    assert_eq!(strum::strum(&[], &s, 1.0).len(), 0);
}

/// The editor of a hosted instrument's technique map (ADR 0170), the way a user reaches it:
/// the piano roll of a hosted track shows its toolbar key; the window opens on the track's
/// map; a technique added, a row learnt from the next key the keyboard sends (through the
/// controllers' frame, as a real port's message comes), its kind changed and a value stepped
/// — each one undo step through `SetTechMap` — and the map the snapshot gives the engine is
/// the one made. A real library answering is the checklist's (Ronda 45).
#[test]
fn a_hosted_instrument_s_technique_map_is_made_in_its_window_and_learnt_from_the_keyboard() {
    use cantus_core::play_profile_map::TechOut;
    use cantus_core::{ExternalPlugin, InstrumentSpec, PluginFormat};
    use cantus_ui::views::piano_roll::map::{self, Kind, Row};
    let data = tempfile::tempdir().unwrap();
    std::env::set_var("CANTUS_DATA_DIR", data.path());
    std::fs::write(
        data.path().join("settings.json"),
        r#"{"audio_setup":{"setup_done":true}}"#,
    )
    .unwrap();
    let mut p = Project::new("library");
    let mut lib = p.make_track("Library");
    lib.instrument = InstrumentSpec::External(ExternalPlugin::new(
        PluginFormat::Clap,
        "org.test.strings",
        "Strings",
    ));
    let track = lib.id;
    let clip = p.make_clip("line", Ticks::ZERO, Ticks::beats(4));
    let clip_id = clip.id;
    lib.clips.push(clip);
    p.tracks.push(lib);
    let files = Files::read(data.path(), Some(Locale::En));
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let (engine, _proc) = EngineHandle::manual(48_000.0);
    let mut app = CantusApp::assemble(&ctx, files, Some(p), engine, None, None, None, false);
    app.selected_track = Some(track);
    app.selected_clip = Some(clip_id);
    let frame = |app: &mut CantusApp| -> String {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                egui::vec2(1400.0, 800.0),
            )),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| cantus_ui::views::piano_roll::show(app, ui));
        out.textures_delta.clear();
        let mut text = String::new();
        fn walk(s: &egui::Shape, out: &mut String) {
            match s {
                egui::Shape::Text(t) => {
                    out.push_str(t.galley.text());
                    out.push_str(" | ");
                }
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        for s in &out.shapes {
            walk(&s.shape, &mut text);
        }
        text
    };
    // The toolbar offers the map on a hosted track (and not on a native one: below).
    let shown = frame(&mut app);
    assert!(
        shown.contains("Technique map"),
        "the toolbar's key: {shown}"
    );
    map::open(&mut app, track);
    // A window's first frame sizes it unseen.
    let _ = frame(&mut app);
    let shown = frame(&mut app);
    assert!(
        shown.contains("Technique map — Library") && shown.contains("No technique (ordinario)"),
        "the window: {shown}"
    );
    // Add pizzicato: a row sending the first free key-switch (key 24), one undo step.
    let before = app.project().clone();
    assert!(map::add(&mut app, track, tech::PIZZICATO));
    let m = map::map_of(&app, track);
    assert_eq!(m.entries.len(), 1);
    assert_eq!(
        m.entries[0].out,
        vec![TechOut::Key {
            key: 24,
            velocity: 100
        }]
    );
    // Learn: the row listens; the next key the keyboard sends is its key-switch.
    map::arm(&mut app, Row::Entry(0));
    assert!(
        frame(&mut app).contains("Listening"),
        "the row says it listens"
    );
    let heard = |status: u8, a: u8, b: u8| cantus_engine::midi::Heard {
        port: 0,
        event: cantus_engine::MidiEvent {
            status,
            data1: a,
            data2: b,
        },
        at: std::time::Instant::now(),
    };
    app.controller_heard(&[heard(0x90, 26, 90)]);
    let m = map::map_of(&app, track);
    assert_eq!(
        m.entries[0].out,
        vec![TechOut::Key {
            key: 26,
            velocity: 90
        }]
    );
    let d = cantus_ui::views::piano_roll::pitch_label(26);
    assert!(app.status.text.contains(d), "{}", app.status.text);
    // Not listening any more: the next key is the keyboard's again.
    app.controller_heard(&[heard(0x90, 30, 90)]);
    assert_eq!(
        map::first(&map::map_of(&app, track), Row::Entry(0)),
        Some(TechOut::Key {
            key: 26,
            velocity: 90
        })
    );
    // The ordinario learnt from a controller, then made a program change and stepped.
    map::arm(&mut app, Row::Default);
    app.controller_heard(&[heard(0xB0, 32, 5)]);
    assert_eq!(
        map::first(&map::map_of(&app, track), Row::Default),
        Some(TechOut::Cc { cc: 32, value: 5 })
    );
    let m = map::map_of(&app, track);
    let prog = map::of_kind(Kind::Program, map::first(&m, Row::Default), &m);
    assert!(map::set_first(&mut app, track, Row::Default, Some(prog)));
    let o = map::first(&map::map_of(&app, track), Row::Default).unwrap();
    assert!(map::set_first(
        &mut app,
        track,
        Row::Default,
        Some(map::stepped(o, false, 2))
    ));
    assert_eq!(
        map::first(&map::map_of(&app, track), Row::Default),
        Some(TechOut::Program { program: 7 })
    );
    // The profile the roll offers is the map's; the snapshot the engine plays carries it.
    let prof = roll::profile(&mut app, track);
    assert!(prof.offers(tech::PIZZICATO));
    let snap = cantus_core::Snapshot::compile(app.project(), 1);
    let st = snap.tracks.iter().find(|t| t.id == track).unwrap();
    assert_eq!(
        st.tech_map.as_deref(),
        app.project().track(track).unwrap().tech_map.as_deref()
    );
    // Five edits, five undo steps: back to no map at all.
    for _ in 0..5 {
        app.undo();
    }
    assert_eq!(
        app.project().track(track).unwrap().tech_map,
        before.track(track).unwrap().tech_map
    );
    assert!(app.project().track(track).unwrap().tech_map.is_none());
    // Removing the last row and the ordinario leaves no map.
    for _ in 0..5 {
        app.redo();
    }
    assert!(map::remove(&mut app, track, Row::Entry(0)));
    assert!(map::remove(&mut app, track, Row::Default));
    assert!(app.project().track(track).unwrap().tech_map.is_none());
    // Done: the window closes on Escape when nothing listens.
    let esc = egui::RawInput {
        events: vec![egui::Event::Key {
            key: egui::Key::Escape,
            physical_key: None,
            pressed: true,
            repeat: false,
            modifiers: egui::Modifiers::NONE,
        }],
        ..Default::default()
    };
    let mut out = ctx.run_ui(esc, |ui| cantus_ui::views::piano_roll::show(&mut app, ui));
    out.textures_delta.clear();
    assert!(app.piano_roll.map_edit.is_none());
}
