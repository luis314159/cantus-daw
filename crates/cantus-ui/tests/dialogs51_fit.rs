//! Round 51, board 11 «Primero lo que importa»: every dialog in the pattern fits — opened
//! through `CantusApp::assemble` (`paths_rig`) the way the app opens it, in English and in
//! Spanish, its sheet is whole inside the window and not one of its words is cut, shortened
//! or clipped. One test per dialog, so a failure names it.

mod paths_rig;

use cantus_core::Ticks;
use cantus_ui::views::workspace::Pane;
use egui::{Id, Rect};
use paths_rig::*;
use std::path::Path;

fn turn() -> std::sync::MutexGuard<'static, ()> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

/// A second of a 220 Hz tone, mono.
fn wav(path: &Path) {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: 48_000,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut w = hound::WavWriter::create(path, spec).unwrap();
    for i in 0..48_000 {
        let x = (i as f32 * 220.0 * std::f32::consts::TAU / 48_000.0).sin() * 0.5;
        w.write_sample((x * 32767.0) as i16).unwrap();
    }
    w.finalize().unwrap();
}

/// An audio clip imported onto a track of its own; its track and clip.
fn audio_clip(r: &mut Rig, dir: &Path) -> (cantus_core::TrackId, cantus_core::ClipId) {
    let f = dir.join("tone.wav");
    wav(&f);
    assert_eq!(r.app.import_audio(&[f], Ticks::ZERO, None), 1);
    let (t, c) = r.app.clip_selection()[0];
    r.idle(3);
    (t, c)
}

/// Open the dialog with `open`, then: the area `id` is drawn whole inside the window, and no
/// word painted in it is cut — in English and in Spanish.
fn fits(name: &str, id: Id, open: impl Fn(&mut Rig, &Path)) {
    let _t = turn();
    for locale in [cantus_ui::i18n::Locale::En, cantus_ui::i18n::Locale::Es] {
        let dir = tempfile::tempdir().unwrap();
        let mut r = Rig::new(cantus_ui::demos::startup_project());
        cantus_ui::i18n::set_thread_locale(locale);
        r.idle(3);
        // What the window shows without the dialog: its own words are not the dialog's.
        let before: Vec<(String, Rect)> =
            r.texts.iter().map(|p| (p.text.clone(), p.rect)).collect();
        cantus_ui::kit::text::probe::start();
        r.idle(1);
        let cut_before = cantus_ui::kit::text::probe::take();
        open(&mut r, dir.path());
        r.idle(8);
        // The kit's own word for a cut: what it would have said whole against what it showed.
        cantus_ui::kit::text::probe::start();
        r.idle(1);
        let cuts = cantus_ui::kit::text::probe::take();
        let area = r
            .ctx
            .memory(|m| m.area_rect(id))
            .unwrap_or_else(|| panic!("{name} {locale:?}: not drawn"));
        let window = Rect::from_min_size(egui::Pos2::ZERO, r.size);
        assert!(
            window.expand(1.0).contains_rect(area),
            "{name} {locale:?}: {area:?} is not whole in the window"
        );
        let mut cut = Vec::new();
        for p in &r.texts {
            if !area.intersects(p.rect) || !area.contains(p.rect.center()) {
                continue;
            }
            // The dialog's own words: clipped to it (a window, a list in it) or, in an area
            // of the whole screen, to the screen; a panel's words under it are clipped to
            // the panel.
            let screen = Rect::from_min_size(egui::Pos2::ZERO, r.size);
            let own =
                area.expand(2.0).contains_rect(p.clip) || p.clip.expand(1.0).contains_rect(screen);
            if !own {
                continue;
            }
            if before.iter().any(|(t, r)| *t == p.text && *r == p.rect) {
                continue;
            }
            // Shortened by its room, or running out of the sheet (a word scrolled out of a
            // list's view is in a list, not cut).
            if p.elided || !area.expand(1.0).contains_rect(p.rect) {
                cut.push(p.text.clone());
            }
        }
        for c in cuts {
            let was = cut_before
                .iter()
                .any(|b| b.full == c.full && b.rect == c.rect);
            if !was && area.contains(c.rect.center()) && c.how != "short" {
                cut.push(format!("{} ({}: {:?})", c.full, c.how, c.shown));
            }
        }
        assert!(cut.is_empty(), "{name} {locale:?}: cut words {cut:?}");
    }
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
}

#[test]
fn unsaved_fits() {
    fits("unsaved", Id::new("cantus-unsaved"), |r, _| {
        r.app.unsaved_prompt = Some(cantus_ui::views::unsaved::Then::New);
    });
}

#[test]
fn recovery_fits() {
    fits("recovery", Id::new("cantus-recovery"), |r, dir| {
        use cantus_ui::recovery_restore::{Item, Offer};
        r.app.recovery = Some(Offer {
            items: vec![Item {
                orphan: cantus_ui::recovery::Orphan {
                    journal: Default::default(),
                    json: dir.join("gone.json"),
                },
                name: "Song".into(),
                project_path: Some(dir.join("Song.cantus")),
                autosave: None,
                autosaved_at: None,
                crashed: true,
                passes: Vec::new(),
            }],
        });
    });
}

#[test]
fn template_name_fits() {
    fits("template name", Id::new("cantus-template-name"), |r, _| {
        r.app.run_action(cantus_ui::keymap::Action::SaveAsTemplate);
    });
}

#[test]
fn layout_name_fits() {
    fits("layout name", Id::new("cantus-layout-name"), |r, _| {
        r.app.naming_layout = Some("Mix A".into());
    });
}

#[test]
fn quantise_audio_fits() {
    fits(
        "quantise audio",
        Id::new("cantus-warp-quantise"),
        |r, dir| {
            let c = audio_clip(r, dir);
            r.app.open_quantise(vec![c]);
        },
    );
}

#[test]
fn grooves_save_fits() {
    fits("save groove", Id::new("cantus-grooves-save"), |r, _| {
        let t = r.app.project().tracks[0].id;
        let mut c = r.app.project().tracks[0].clips.first().cloned();
        if c.is_none() {
            let mut p = r.app.project().clone();
            let mut clip = p.make_clip("Beat", Ticks::ZERO, Ticks(3840));
            clip.notes
                .push(p.make_note(Ticks::ZERO, Ticks(120), 36, 110));
            r.app.exec(cantus_core::Command::InsertClip {
                track: t,
                clip: Box::new(clip.clone()),
            });
            c = Some(clip);
        }
        cantus_ui::views::grooves_save::ask_from_clip(&mut r.app, t, c.unwrap().id, false);
    });
}

#[test]
fn dance_import_fits() {
    use cantus_dance::import::samples;
    fits("dance import", Id::new("cantus-dance-import"), |r, dir| {
        let track = r.app.project().tracks[0].id;
        r.app.exec(cantus_core::Command::SetInstrument {
            track,
            spec: Box::new(cantus_core::InstrumentSpec::Native(
                cantus_core::NativeSpec::new(cantus_core::InstrumentKind::Dancer),
            )),
        });
        samples::write(dir, &samples::dotlottie("Sunny")).unwrap();
        cantus_ui::dance_import::begin(&mut r.app, track, dir.join("Sunny.lottie"), None);
        cantus_ui::dance_import::poll(&mut r.app, true);
    });
}

#[test]
fn export_fits() {
    fits("export", Id::new("cantus-export"), |r, _| {
        cantus_ui::views::export::open(&mut r.app, None);
    });
}

#[test]
fn convert_to_midi_fits() {
    fits("convert to MIDI", Id::new("cantus-transcribe"), |r, dir| {
        let (t, c) = audio_clip(r, dir);
        cantus_ui::transcribe_ui::run::open(&mut r.app, t, c);
    });
}

#[test]
fn separate_stems_fits() {
    fits(
        "separate stems",
        Id::new("cantus-stems-dialog"),
        |r, dir| {
            let (t, c) = audio_clip(r, dir);
            r.app.stems.dialog = Some(cantus_ui::stems_ui::Target::Clips(vec![(t, c)]));
        },
    );
}

#[test]
fn midi_export_fits() {
    fits("export MIDI", Id::new("cantus-midi-export"), |r, _| {
        r.app.interop.midi_export = Some(cantus_ui::views::interop::MidiExportDialog {
            scope: cantus_ui::views::interop::MidiScope::Song,
            ppq: 960,
            played: true,
            tuning: false,
        });
    });
}

#[test]
fn midi_import_fits() {
    fits("import MIDI", Id::new("cantus-midi-import"), |r, dir| {
        let path = dir.join("song.mid");
        assert!(cantus_ui::views::interop::export_midi_with(
            &mut r.app,
            &path,
            cantus_ui::views::interop::MidiScope::Song,
            960,
            false,
            false,
        ));
        cantus_ui::views::interop::open_midi_import(&mut r.app, &path);
    });
}

#[test]
fn interop_report_fits() {
    fits(
        "interop report",
        Id::new("cantus-interop-report"),
        |r, _| {
            r.app.interop.report = Some(cantus_ui::views::interop::ReportWindow {
                title: cantus_ui::i18n::t("panels51.dialog.report_title"),
                report: Default::default(),
            });
        },
    );
}

#[test]
fn content_window_fits() {
    fits("packs", Id::new("cantus-content"), |r, _| {
        r.app.samples.window.open = true;
    });
}

#[test]
fn clip_make_fits() {
    fits("make", Id::new("cantus-clip-make"), |r, dir| {
        let (t, c) = audio_clip(r, dir);
        r.app.select_clip(t, c);
        r.app.make_riser();
    });
}

#[test]
fn prepare_to_record_fits() {
    fits("prepare to record", Id::new("cantus-record-ask"), |r, _| {
        r.app.record_mode_ask();
    });
}

#[test]
fn mastering_fits() {
    fits("mastering", Id::new("cantus-mastering"), |r, _| {
        r.app.show_pane(Pane::Mixer);
        cantus_ui::ai_tools::listen::panel::open(&mut r.app);
    });
}
