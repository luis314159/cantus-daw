//! Round 45, `looks` (ADR 0177 §8; the owner's second answers, 2026-12-05): *Note names*,
//! C D E… (the default in both languages) or Do Re Mi…, through `CantusApp::assemble` on
//! the demo song the program opens with — chosen by a click on its preview's name in
//! Settings ▸ Appearance, seen where notes are named, and kept across a restart.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::{CentralView, Files};
use cantus_ui::note_names::NoteNames;
use cantus_ui::views::workspace::Pane;
use cantus_ui::views::workspace_settings::{open, SettingsPage};
use cantus_ui::CantusApp;
use egui::{vec2, Event, Pos2, Rect};
use std::path::Path;

struct Rig {
    app: CantusApp,
    ctx: egui::Context,
    proc: Processor,
    t: f64,
    pointer: Option<Pos2>,
}

fn data() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("settings.json"),
        r#"{"audio_setup":{"setup_done":true}}"#,
    )
    .unwrap();
    d
}

static SERIAL: std::sync::Mutex<()> = std::sync::Mutex::new(());

fn serial() -> std::sync::MutexGuard<'static, ()> {
    SERIAL.lock().unwrap_or_else(|e| e.into_inner())
}

fn boot(dir: &Path) -> Rig {
    std::env::set_var("CANTUS_DATA_DIR", dir);
    let files = Files::read(dir, Some(cantus_ui::i18n::Locale::En));
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let (engine, proc) = EngineHandle::manual(48_000.0);
    let mut app = CantusApp::assemble(
        &ctx,
        files,
        Some(cantus_ui::demos::startup_project()),
        engine,
        None,
        None,
        None,
        false,
    );
    app.workflow.start.close();
    let mut r = Rig {
        app,
        ctx,
        proc,
        t: 0.0,
        pointer: None,
    };
    r.frames(4);
    r
}

impl Rig {
    fn frame(&mut self, events: Vec<Event>) -> Vec<(String, Rect)> {
        self.t += 1.0 / 60.0;
        let mut audio = vec![0f32; 800 * 2];
        self.proc.process(&mut audio, 2);
        let mut ev = Vec::new();
        if let Some(p) = self.pointer {
            ev.push(Event::PointerMoved(p));
        }
        ev.extend(events);
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1920.0, 1080.0))),
            time: Some(self.t),
            predicted_dt: 1.0 / 60.0,
            events: ev,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| {
            let mut frame = eframe::Frame::_new_kittest();
            eframe::App::ui(app, ui, &mut frame);
        });
        out.textures_delta.clear();
        fn walk(shape: &egui::Shape, clip: Rect, out: &mut Vec<(String, Rect)>) {
            match shape {
                egui::Shape::Text(t) => out.push((
                    t.galley.text().to_string(),
                    t.galley.rect.translate(t.pos.to_vec2()).intersect(clip),
                )),
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, out)),
                _ => {}
            }
        }
        let mut v = Vec::new();
        for c in &out.shapes {
            walk(&c.shape, c.clip_rect, &mut v);
        }
        v
    }

    fn frames(&mut self, n: usize) -> Vec<(String, Rect)> {
        let mut t = Vec::new();
        for _ in 0..n {
            t = self.frame(Vec::new());
        }
        t
    }

    fn click(&mut self, at: Pos2) {
        self.pointer = Some(at);
        self.frame(Vec::new());
        for pressed in [true, false] {
            self.frame(vec![Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: Default::default(),
            }]);
        }
        self.pointer = None;
        self.frames(2);
    }

    /// Click the painted words `word` where they are seen; wheel the page until they are.
    fn click_word(&mut self, word: &str) {
        let mut last: Option<Pos2> = None;
        for _ in 0..80 {
            let texts = self.frames(1);
            if let Some(at) = texts
                .iter()
                .rev()
                .find(|(t, r)| t == word && r.is_positive())
                .map(|(_, r)| r.center())
            {
                if last == Some(at) {
                    self.click(at);
                    return;
                }
                last = Some(at);
                continue;
            }
            self.pointer = Some(Pos2::new(960.0, 540.0));
            self.frame(vec![Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: vec2(0.0, -3.0),
                phase: egui::TouchPhase::Move,
                modifiers: egui::Modifiers::NONE,
            }]);
        }
        panic!("{word:?} never came into view");
    }

    fn choose(&mut self, word: &str) {
        open(&mut self.app, SettingsPage::Appearance);
        self.frames(30);
        let was = self.app.settings.look.clone();
        for _ in 0..8 {
            self.click_word(word);
            self.frames(3);
            if self.app.settings.look != was {
                break;
            }
        }
        assert_ne!(
            self.app.settings.look, was,
            "choose({word:?}) changed nothing"
        );
        self.app.show_settings = false;
        self.frames(3);
    }

    /// The Chords clip chosen in the arrangement, with every note of it selected: the
    /// inspector names its pitch range.
    fn chords_notes(&mut self) {
        let p = self.app.project();
        let (t, c, notes) = p
            .tracks
            .iter()
            .filter(|t| t.name.to_lowercase().contains("chord"))
            .find_map(|t| {
                t.clips
                    .iter()
                    .find(|c| !c.notes.is_empty())
                    .map(|c| (t.id, c.id, c.notes.iter().map(|n| n.id).collect::<Vec<_>>()))
            })
            .expect("the demo's Chords clip");
        self.app.select_clip(t, c);
        self.app.show_central(CentralView::PianoRoll);
        self.app.show_pane(Pane::Inspector);
        cantus_ui::views::piano_roll::fit_clip(&mut self.app, t, c);
        self.app.selected_notes = notes.into_iter().collect();
        self.frames(6);
    }
}

fn has(texts: &[(String, Rect)], needle: &str) -> bool {
    texts
        .iter()
        .any(|(t, r)| t.contains(needle) && r.is_positive())
}

#[test]
fn note_names_are_chosen_in_appearance_seen_where_notes_are_named_and_kept() {
    let _one = serial();
    let dir = data();
    let mut r = boot(dir.path());
    assert_eq!(
        r.app.settings.look.more.note_names,
        NoteNames::Letters,
        "C D E… by default"
    );
    r.chords_notes();
    let texts = r.frames(2);
    // The inspector's pitch range of the selected notes, in letters.
    let letters: Vec<&String> = texts
        .iter()
        .map(|t| &t.0)
        .filter(|t| t.contains('\u{2013}'))
        .collect();
    assert!(
        texts
            .iter()
            .any(|(t, _)| t.contains('4') && (t.starts_with('C') || t.starts_with('E'))),
        "a letter name in the inspector: {letters:?}"
    );
    r.choose("Do Re Mi…");
    assert_eq!(r.app.settings.look.more.note_names, NoteNames::Solfege);
    assert_eq!(
        cantus_ui::note_names::name(60),
        "Do4",
        "the painters read it"
    );
    r.chords_notes();
    let texts = r.frames(2);
    assert!(
        ["Do", "Re", "Mi", "Fa", "Sol", "La", "Si"]
            .iter()
            .any(|s| has(&texts, &format!("{s}4"))),
        "a solfège name where the notes are named: {:?}",
        texts
            .iter()
            .map(|t| &t.0)
            .filter(|t| t.contains('4'))
            .collect::<Vec<_>>()
    );
    drop(r);
    let mut r = boot(dir.path());
    assert_eq!(
        r.app.settings.look.more.note_names,
        NoteNames::Solfege,
        "kept across a restart"
    );
    assert_eq!(cantus_ui::note_names::name(60), "Do4");
    r.choose("C D E…");
    assert_eq!(cantus_ui::note_names::name(60), "C4");
}

/// The piano roll's keys say «Do4» once the user names notes Do Re Mi. The roll's files are
/// `roll`'s builder's: this passes once its key names go through `note_names` (the call
/// sites are listed in `docs/round45/looks.md`); the integrator lifts the `ignore` then.
#[test]
#[ignore = "needs roll's piano_roll.rs to name its keys through note_names (round 45 integration)"]
fn the_piano_rolls_keys_say_do4() {
    let _one = serial();
    let dir = data();
    let mut r = boot(dir.path());
    r.chords_notes();
    assert!(has(&r.frames(2), "C4"), "the roll's keys in letters");
    r.choose("Do Re Mi…");
    r.chords_notes();
    let texts = r.frames(2);
    assert!(has(&texts, "Do4"), "the roll's keys say Do4");
    assert!(!texts.iter().any(|(t, _)| t == "C4"), "and no key says C4");
}
