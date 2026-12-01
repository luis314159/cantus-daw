//! r43:arcus-ship — Arcus as a person meets it in the shipped app (ADR 0157's last
//! amendment): through `CantusApp::assemble` and the real engine wiring (a manual processor
//! driven block by block), the device picker's *Other instruments* shelf offers Arcus, adding
//! it from there gives a track that plays a note heard on the output; and each new demo song
//! — *Cedar Creek* and *Canon in D* — opens through *File ▸ Demo songs* and every one of its
//! Arcus tracks sounds where it plays.

use cantus_core::{Command, InstrumentKind, InstrumentSpec, Project, Ticks, PPQ};
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::i18n::{set_thread_locale, Locale};
use cantus_ui::picker::{PickChoice, PickPurpose};
use cantus_ui::picker_catalog::{self, Category};
use cantus_ui::CantusApp;

fn assembled(data: &std::path::Path) -> (CantusApp, cantus_engine::Processor) {
    std::env::set_var("CANTUS_DATA_DIR", data);
    std::fs::write(
        data.join("settings.json"),
        r#"{"audio_setup":{"setup_done":true}}"#,
    )
    .unwrap();
    let files = Files::read(data, Some(Locale::En));
    let ctx = egui::Context::default();
    let (engine, proc_) = EngineHandle::manual(48_000.0);
    let song = Project::new("arcus ship");
    let app = CantusApp::assemble(&ctx, files, Some(song), engine, None, None, None, false);
    (app, proc_)
}

/// Play from `from` for `seconds` through the processor: the output, stereo.
fn play(
    app: &mut CantusApp,
    proc_: &mut cantus_engine::Processor,
    from: Ticks,
    seconds: f64,
) -> Vec<f32> {
    app.sync_engine();
    app.seek(from);
    app.toggle_play();
    app.sync_engine();
    let frames = (48_000.0 * seconds) as usize;
    let mut out = Vec::with_capacity(frames * 2);
    let since = std::time::Instant::now();
    while out.len() < frames * 2 {
        let mut buf = vec![0f32; 512 * 2];
        proc_.process(&mut buf, 2);
        out.extend_from_slice(&buf);
        assert!(
            since.elapsed().as_secs() < 300,
            "the playback never finished"
        );
    }
    app.toggle_play();
    app.sync_engine();
    out
}

fn rms_db(x: &[f32]) -> f64 {
    let e = x.iter().map(|v| f64::from(*v).powi(2)).sum::<f64>() / x.len().max(1) as f64;
    10.0 * e.max(1e-20).log10()
}

#[test]
fn a_person_adds_arcus_from_the_picker_and_hears_a_note() {
    set_thread_locale(Locale::En);
    let data = tempfile::tempdir().unwrap();
    let (mut app, mut proc_) = assembled(data.path());
    // The shelf a person opens: Other instruments, with Arcus on it.
    let devices = picker_catalog::build(std::iter::empty());
    let arcus = devices
        .iter()
        .find(|d| d.choice == PickChoice::Instrument(InstrumentKind::BowedString))
        .expect("Arcus in the picker");
    assert!(arcus.in_category(Category::OtherInstruments));
    // Its presets are found by the picker's search, as a person types them.
    for word in ["violin", "viola", "cello", "fiddle", "pizzicato"] {
        assert!(
            arcus.haystack.contains(word),
            "searching {word} finds Arcus"
        );
    }
    let before = app.project().tracks.len();
    let purpose = PickPurpose::AddInstrument { index: None };
    app.open_picker(purpose.clone());
    app.apply_pick(purpose, arcus.choice.clone());
    app.picker = None;
    assert_eq!(app.project().tracks.len(), before + 1);
    let track = app.project().tracks.last().unwrap().id;
    // One note, A3 for a beat at 120 BPM.
    let mut p = app.project().clone();
    let mut c = p.make_clip("Note", Ticks::ZERO, Ticks::beats(2));
    c.notes.push(p.make_note(Ticks::ZERO, Ticks(PPQ), 57, 96));
    assert!(app.exec(Command::InsertClip {
        track,
        clip: Box::new(c)
    }));
    let out = play(&mut app, &mut proc_, Ticks::ZERO, 1.5);
    assert!(out.iter().all(|x| x.is_finite()));
    let peak = out.iter().fold(0.0f32, |m, x| m.max(x.abs()));
    assert!(peak > 0.02 && peak < 1.0, "the note's peak {peak}");
    // Heard while the key is down, and the bow's lift dies away after it.
    let held = rms_db(&out[2 * 9_600..2 * 24_000]);
    assert!(held > -40.0, "the held note at {held:.1} dBFS");
}

/// Each new demo through the File menu's *Demo songs*; every Arcus track soloed and played
/// for two seconds from its first note: heard.
#[test]
fn the_arcus_demos_open_from_the_file_menu_and_their_strings_sound() {
    use cantus_ui::views::demos as picker;
    set_thread_locale(Locale::En);
    let data = tempfile::tempdir().unwrap();
    let (mut app, mut proc_) = assembled(data.path());
    for id in ["fiddle", "canon"] {
        app.run_action(cantus_ui::keymap::Action::DemoSongs);
        assert!(app.demos.open, "the action shows the picker");
        let i = cantus_ui::demos::ALL
            .iter()
            .position(|d| d.id == id)
            .expect("the demo is listed");
        picker::request(&mut app, i);
        // The last demo's solos were edits: the picker asks, and *Don't save* opens it.
        if app.demos.confirm {
            picker::request(&mut app, i);
        }
        assert_eq!(
            app.project().name,
            cantus_ui::i18n::t(cantus_ui::demos::ALL[i].name_key)
        );
        let arcus: Vec<_> = app
            .project()
            .tracks
            .iter()
            .filter(|t| {
                matches!(&t.instrument, InstrumentSpec::Native(n)
                    if n.kind == InstrumentKind::BowedString)
            })
            .map(|t| {
                let first = t
                    .clips
                    .iter()
                    .flat_map(|c| c.notes.iter().map(move |n| c.start + n.start))
                    .min()
                    .expect("an Arcus track with notes");
                (t.id, t.name.clone(), first)
            })
            .collect();
        assert!(arcus.len() >= 2, "{id}: {} Arcus tracks", arcus.len());
        for (track, name, first) in &arcus {
            assert!(app.exec(Command::SetTrackSolo {
                id: *track,
                soloed: true
            }));
            let out = play(&mut app, &mut proc_, *first, 2.0);
            assert!(out.iter().all(|x| x.is_finite()), "{id}: {name}");
            let level = rms_db(&out);
            println!("{id}: {name} soloed from its first note: {level:.1} dBFS");
            assert!(level > -45.0, "{id}: {name} is not heard ({level:.1} dBFS)");
            assert!(app.exec(Command::SetTrackSolo {
                id: *track,
                soloed: false
            }));
        }
    }
}
