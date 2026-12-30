//! Halitus in the app (round 51, ADR 0193): the device picker lists it in both languages;
//! choosing it through `CantusApp::assemble` and `apply_pick` adds a track that hosts a new
//! Halitus (an alto, its model stored); a MIDI note on that track plays through the real
//! engine wiring (a processor driven block by block) at its pitch **and in its octave** —
//! measured on the output; and the tenor's factory preset, applied as the browser applies
//! it, plays its own note in its octave through the same path. Round 25: two overlapping notes
//! drawn in a clip (as the piano roll draws them) are slurred — the level never falls as a
//! tongued change's does — and with the editor's legato switch set to tongued, they are not.

use cantus_core::{InstrumentKind, Project, Ticks, PPQ};
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::i18n::{set_thread_locale, Locale};
use cantus_ui::picker::{PickChoice, PickPurpose};
use cantus_ui::picker_catalog::{self, Category};
use cantus_ui::CantusApp;

#[test]
fn the_picker_lists_halitus_in_both_languages() {
    for (locale, what) in [
        (Locale::En, "Saxophone: alto and tenor"),
        (Locale::Es, "Saxofón: alto y tenor"),
    ] {
        set_thread_locale(locale);
        let devices = picker_catalog::build(std::iter::empty());
        let d = devices
            .iter()
            .find(|d| d.choice == PickChoice::Instrument(InstrumentKind::Reed))
            .unwrap_or_else(|| panic!("{locale:?}: Halitus is not in the picker"));
        assert_eq!(d.name, "Halitus");
        assert_eq!(d.what, what);
        assert_eq!(d.slug, Some("halitus"));
        assert!(d.in_category(Category::OtherInstruments));
    }
    assert!(InstrumentKind::Reed.ready());
}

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
    let song = Project::new("halitus");
    let app = CantusApp::assemble(&ctx, files, Some(song), engine, None, None, None, false);
    (app, proc_)
}

/// Play the song from the start for `seconds` through the processor: the output, mono.
fn play(app: &mut CantusApp, proc_: &mut cantus_engine::Processor, seconds: usize) -> Vec<f32> {
    app.sync_engine();
    app.seek(Ticks::ZERO);
    app.toggle_play();
    app.sync_engine();
    let frames = 48_000 * seconds;
    let mut out = Vec::with_capacity(frames * 2);
    let since = std::time::Instant::now();
    while out.len() < frames * 2 {
        let mut buf = vec![0f32; 512 * 2];
        proc_.process(&mut buf, 2);
        out.extend_from_slice(&buf);
        assert!(since.elapsed().as_secs() < 120, "the note never finished");
    }
    app.toggle_play();
    app.sync_engine();
    out.chunks_exact(2).map(|f| 0.5 * (f[0] + f[1])).collect()
}

/// The normalised autocorrelation of `x` at a fractional `lag`.
fn nacf(x: &[f32], lag: f64) -> f64 {
    let li = lag.floor() as usize;
    let fr = lag - li as f64;
    let (mut xy, mut xx, mut yy) = (0.0, 0.0, 0.0);
    for i in 0..x.len() - li - 1 {
        let a = x[i] as f64;
        let b = x[i + li] as f64 * (1.0 - fr) + x[i + li + 1] as f64 * fr;
        xy += a * b;
        xx += a * a;
        yy += b * b;
    }
    xy / (xx * yy).sqrt().max(1e-30)
}

/// The pitch near `want` Hz (the autocorrelation's peak within ±1.5 semitones), and the
/// autocorrelation at the period and at half of it: an octave up reads ~1 at the half,
/// an octave down reads low at the period.
fn pitch(x: &[f32], want: f64) -> (f64, f64, f64) {
    let t = 48_000.0 / want;
    let mut best = (t, -2.0);
    let mut lag = t / 1.09;
    while lag <= t * 1.09 {
        let v = nacf(x, lag);
        if v > best.1 {
            best = (lag, v);
        }
        lag += 0.02;
    }
    (48_000.0 / best.0, nacf(x, t), nacf(x, 0.5 * t))
}

fn cents(f: f64, want: f64) -> f64 {
    1200.0 * cantus_dsp::math::log2(f / want)
}

fn one_note(app: &mut CantusApp, track: cantus_core::TrackId, key: u8) {
    let mut p = app.project().clone();
    let mut c = p.make_clip("Note", Ticks::ZERO, Ticks::beats(4));
    c.notes
        .push(p.make_note(Ticks::ZERO, Ticks(2 * PPQ), key, 64));
    assert!(app.exec(cantus_core::Command::InsertClip {
        track,
        clip: Box::new(c)
    }));
}

fn check(mono: &[f32], key: u8, what: &str) {
    assert!(mono.iter().all(|x| x.is_finite()));
    let peak = mono.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    assert!(peak > 0.01 && peak < 1.0, "{what}: peak {peak}");
    let want = 440.0 * cantus_dsp::math::exp2((key as f64 - 69.0) / 12.0);
    // past the attack, well before the release (two beats at 60 BPM: 2 s)
    let (f, at_t, at_half) = pitch(&mono[24_000..84_000], want);
    let off = cents(f, want);
    println!(
        "{what}: {f:.2} Hz ({off:+.1} ct), nacf {at_t:.3} at the period, {at_half:.3} at half"
    );
    assert!(off.abs() < 8.0, "{what}: {off:+.1} cents");
    assert!(at_t > 0.9, "{what}: not its period ({at_t:.3})");
    assert!(at_half < 0.8, "{what}: an octave up ({at_half:.3})");
}

#[test]
fn choosing_halitus_adds_a_track_whose_note_sounds_at_its_pitch_and_octave() {
    let data = tempfile::tempdir().unwrap();
    let (mut app, mut proc_) = app_with_song(data.path());
    let before = app.project().tracks.len();
    let purpose = PickPurpose::AddInstrument { index: None };
    app.open_picker(purpose.clone());
    app.apply_pick(purpose, PickChoice::Instrument(InstrumentKind::Reed));
    app.picker = None;
    assert_eq!(app.project().tracks.len(), before + 1);
    let track = app.project().tracks.last().unwrap().id;
    let spec = app
        .project()
        .track(track)
        .and_then(|t| t.instrument.native())
        .cloned()
        .expect("a native instrument");
    assert_eq!(spec.kind, InstrumentKind::Reed);
    assert_eq!(
        spec.params.get("model"),
        Some(&cantus_core::inst::halitus::MODEL)
    );
    assert_eq!(spec.get("inst"), 0.0, "an alto");
    assert!(app.exec(cantus_core::Command::SetTempo { bpm: 60.0 }));

    // C#4 on the alto: the middle of its first register.
    one_note(&mut app, track, 61);
    let mono = play(&mut app, &mut proc_, 3);
    check(&mono, 61, "alto C#4");

    // The tenor's preset, applied as the preset browser applies it: D3 on the tenor.
    let tenor = cantus_ui::views::inst::halitus::FACTORY_PRESETS
        .iter()
        .find(|p| p.label_key == "halitus.preset.tenor")
        .expect("the tenor preset");
    let target = cantus_ui::views::inst::preset_spec(InstrumentKind::Reed, tenor);
    app.apply_inst_spec(track, &target, "cmd.fx_preset");
    let clip = app.project().track(track).unwrap().clips[0].id;
    assert!(app.exec(cantus_core::Command::RemoveClip { track, clip }));
    one_note(&mut app, track, 50);
    let mono = play(&mut app, &mut proc_, 3);
    check(&mono, 50, "tenor D3");
}

/// 5 ms levels (dB) of `x`.
fn levels(x: &[f32]) -> Vec<f64> {
    x.chunks(240)
        .map(|c| {
            let e = c.iter().map(|v| (*v as f64) * (*v as f64)).sum::<f64>() / c.len() as f64;
            10.0 * cantus_dsp::math::log10(e + 1e-20)
        })
        .collect()
}

/// The deepest 5 ms level within 120 ms after `at` s, re the 90 ms before it (dB).
fn dip(mono: &[f32], at: f64) -> f64 {
    let lv = levels(mono);
    let i = (at / 0.005) as usize;
    let before = lv[i - 18..i].iter().sum::<f64>() / 18.0;
    lv[i..i + 24].iter().cloned().fold(f64::INFINITY, f64::min) - before
}

#[test]
fn overlapping_notes_from_a_clip_are_slurred_and_the_switch_tongues_them() {
    let data = tempfile::tempdir().unwrap();
    let (mut app, mut proc_) = app_with_song(data.path());
    let purpose = PickPurpose::AddInstrument { index: None };
    app.open_picker(purpose.clone());
    app.apply_pick(purpose, PickChoice::Instrument(InstrumentKind::Reed));
    app.picker = None;
    let track = app.project().tracks.last().unwrap().id;
    assert!(app.exec(cantus_core::Command::SetTempo { bpm: 60.0 }));
    // C#4 for a beat and a half, D#4 from the first beat on: they overlap by half a beat, as
    // a player's legato is drawn in the piano roll
    let mut p = app.project().clone();
    let mut c = p.make_clip("Legato", Ticks::ZERO, Ticks::beats(4));
    c.notes
        .push(p.make_note(Ticks::ZERO, Ticks(3 * PPQ / 2), 61, 64));
    c.notes
        .push(p.make_note(Ticks(PPQ), Ticks(2 * PPQ), 63, 64));
    assert!(app.exec(cantus_core::Command::InsertClip {
        track,
        clip: Box::new(c)
    }));
    let slurred = play(&mut app, &mut proc_, 3);
    let ds = dip(&slurred, 1.0);
    let want = 440.0 * cantus_dsp::math::exp2((63.0 - 69.0) / 12.0);
    let (f, at_t, _) = pitch(&slurred[60_000..120_000], want);
    println!(
        "slurred: dip {ds:.1} dB, then {f:.2} Hz ({:+.1} ct)",
        cents(f, want)
    );
    assert!(
        cents(f, want).abs() < 8.0 && at_t > 0.9,
        "the slurred note's pitch"
    );

    // the editor's switch: tongued
    let spec = app
        .project()
        .track(track)
        .and_then(|t| t.instrument.native())
        .cloned()
        .expect("a native instrument");
    assert_eq!(spec.get("legato"), 1.0, "slurred by default");
    let mut target = spec.clone();
    target.set("legato", 0.0).unwrap();
    app.apply_inst_spec(track, &target, "cmd.fx_preset");
    let tongued = play(&mut app, &mut proc_, 3);
    let dt = dip(&tongued, 1.0);
    println!("tongued: dip {dt:.1} dB");
    assert!(ds > -6.0, "the slur dips {ds:.1} dB");
    assert!(ds > dt + 3.0, "slurred {ds:.1} dB, tongued {dt:.1} dB");
}

/// Round 30: one reed, one note, through the app. A staccato line drawn in a clip at velocity
/// 127 — the same key three times, then another, each note held 3/8 of a beat at 120 BPM (62 ms
/// gaps) — sounds every note anew and peaks no higher than one of its notes alone: a release
/// still sounding no longer sums with the next note.
#[test]
fn a_staccato_line_from_a_clip_sounds_each_note_and_peaks_as_one() {
    let data = tempfile::tempdir().unwrap();
    let (mut app, mut proc_) = app_with_song(data.path());
    let purpose = PickPurpose::AddInstrument { index: None };
    app.open_picker(purpose.clone());
    app.apply_pick(purpose, PickChoice::Instrument(InstrumentKind::Reed));
    app.picker = None;
    let track = app.project().tracks.last().unwrap().id;
    assert!(app.exec(cantus_core::Command::SetTempo { bpm: 120.0 }));
    let mut put = |app: &mut CantusApp, keys: &[u8]| {
        if let Some(clip) = app
            .project()
            .track(track)
            .unwrap()
            .clips
            .first()
            .map(|c| c.id)
        {
            assert!(app.exec(cantus_core::Command::RemoveClip { track, clip }));
        }
        let mut p = app.project().clone();
        let mut c = p.make_clip("Staccato", Ticks::ZERO, Ticks::beats(4));
        for (i, k) in keys.iter().enumerate() {
            c.notes
                .push(p.make_note(Ticks(i as i64 * PPQ / 2), Ticks(3 * PPQ / 8), *k, 127));
        }
        assert!(app.exec(cantus_core::Command::InsertClip {
            track,
            clip: Box::new(c)
        }));
        play(app, &mut proc_, 3)
    };
    let peak = |x: &[f32]| x.iter().fold(0f32, |m, v| m.max(v.abs()));
    let alone = put(&mut app, &[69]);
    let line = put(&mut app, &[69, 69, 69, 66]);
    let over = 20.0 * cantus_dsp::math::log10((peak(&line) / peak(&alone)) as f64);
    // each note's body, 50-150 ms after its start, re the note alone's
    let lv = levels(&line);
    let one = levels(&alone)[10..30].iter().sum::<f64>() / 20.0;
    for i in 0..4 {
        let at = i * 50; // 0.25 s in 5 ms levels
        let body = lv[at + 10..at + 30].iter().sum::<f64>() / 20.0 - one;
        println!("note {i}: body {body:+.1} dB re the note alone");
        assert!(body > -6.0, "note {i} did not sound anew ({body:+.1} dB)");
    }
    println!("the line peaks {over:+.2} dB over its note alone");
    assert!(over < 1.0, "the line peaks {over:+.1} dB over one note");
}
