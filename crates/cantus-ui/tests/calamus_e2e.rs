//! Calamus in the app (round 51, ADR 0193): the device picker lists it in both languages;
//! choosing it through `CantusApp::assemble` and `apply_pick` adds a track that hosts a new
//! Calamus (an alto, its model stored); a MIDI note on that track plays through the real
//! engine wiring (a processor driven block by block) at its pitch **and in its octave** —
//! measured on the output; and the tenor's factory preset, applied as the browser applies
//! it, plays its own note in its octave through the same path.

use cantus_core::{InstrumentKind, Project, Ticks, PPQ};
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::i18n::{set_thread_locale, Locale};
use cantus_ui::picker::{PickChoice, PickPurpose};
use cantus_ui::picker_catalog::{self, Category};
use cantus_ui::CantusApp;

#[test]
fn the_picker_lists_calamus_in_both_languages() {
    for (locale, what) in [
        (Locale::En, "Saxophone: alto and tenor"),
        (Locale::Es, "Saxofón: alto y tenor"),
    ] {
        set_thread_locale(locale);
        let devices = picker_catalog::build(std::iter::empty());
        let d = devices
            .iter()
            .find(|d| d.choice == PickChoice::Instrument(InstrumentKind::Reed))
            .unwrap_or_else(|| panic!("{locale:?}: Calamus is not in the picker"));
        assert_eq!(d.name, "Calamus");
        assert_eq!(d.what, what);
        assert_eq!(d.slug, Some("calamus"));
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
    let song = Project::new("calamus");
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
fn choosing_calamus_adds_a_track_whose_note_sounds_at_its_pitch_and_octave() {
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
        Some(&cantus_core::inst::calamus::MODEL)
    );
    assert_eq!(spec.get("inst"), 0.0, "an alto");
    assert!(app.exec(cantus_core::Command::SetTempo { bpm: 60.0 }));

    // C#4 on the alto: the middle of its first register.
    one_note(&mut app, track, 61);
    let mono = play(&mut app, &mut proc_, 3);
    check(&mono, 61, "alto C#4");

    // The tenor's preset, applied as the preset browser applies it: D3 on the tenor.
    let tenor = cantus_ui::views::inst::calamus::FACTORY_PRESETS
        .iter()
        .find(|p| p.label_key == "calamus.preset.tenor")
        .expect("the tenor preset");
    let target = cantus_ui::views::inst::preset_spec(InstrumentKind::Reed, tenor);
    app.apply_inst_spec(track, &target, "cmd.fx_preset");
    let clip = app.project().track(track).unwrap().clips[0].id;
    assert!(app.exec(cantus_core::Command::RemoveClip { track, clip }));
    one_note(&mut app, track, 50);
    let mono = play(&mut app, &mut proc_, 3);
    check(&mono, 50, "tenor D3");
}
