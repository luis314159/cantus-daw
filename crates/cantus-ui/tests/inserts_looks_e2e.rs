//! Round 47, `inserts` (ADR 0181 §6; the owner's answers of 2026-12-08): the insert panel's
//! looks, reached the way a user reaches them — `CantusApp::assemble` on the demo song, a
//! click on each preview's name in Settings ▸ Appearance:
//! - *Grow with the chain* (his A, the default): the inserts and one empty slot;
//! - *Ten slots* (his B): ten slots until they fill;
//! - *Inspector only* (his third option): no slots in the panel, one row saying how many
//!   inserts there are and where, which shows the inspector when clicked;
//! - the input row's three looks in his order (A two lines, the default; B labelled; C one
//!   line), each kept across a restart.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::{CentralView, Files};
use cantus_ui::views::input_well::row::RowLook;
use cantus_ui::views::mixer_inserts::{self, Slots};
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
    size: egui::Vec2,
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

fn boot(dir: &Path) -> Rig {
    std::env::set_var("CANTUS_DATA_DIR", dir);
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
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
        size: vec2(1920.0, 1080.0),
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
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, self.size)),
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
        self.frames(2);
    }

    /// Click the painted words `word` where they are seen (the topmost); a word scrolled out
    /// of the page is wheeled into view first.
    fn click_word(&mut self, word: &str) {
        let mut last: Option<Pos2> = None;
        for _ in 0..160 {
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
            assert!(
                texts.iter().any(|(t, _)| t == word),
                "{word:?} is not painted"
            );
            self.pointer = Some(Pos2::new(self.size.x * 0.5, self.size.y * 0.5));
            self.frame(vec![Event::MouseWheel {
                unit: egui::MouseWheelUnit::Line,
                delta: vec2(0.0, -3.0),
                phase: egui::TouchPhase::Move,
                modifiers: egui::Modifiers::NONE,
            }]);
        }
        panic!("{word:?} never came into view");
    }

    /// Settings ▸ Appearance open, the preview named `word` clicked, Settings closed.
    fn choose(&mut self, word: &str) {
        open(&mut self.app, SettingsPage::Appearance);
        self.frames(30);
        let was = self.app.settings.look.clone();
        let mut changed = false;
        for _ in 0..8 {
            self.click_word(word);
            self.frames(3);
            if self.app.settings.look != was {
                changed = true;
                break;
            }
        }
        assert!(changed, "choose({word:?}): eight clicks changed nothing");
        self.app.show_settings = false;
        self.frames(3);
    }

    /// The mixer with its insert panel, on the demo's first strip with inserts: its id and
    /// how many inserts it has.
    fn panel(&mut self) -> usize {
        self.app.show_central(CentralView::Mixer);
        cantus_ui::views::mixer::set_inserts_panel(&mut self.app, true);
        let p = self.app.project();
        let (strip, n) = p
            .strips
            .iter()
            .find(|s| !s.effects.is_empty())
            .map(|s| (s.id, s.effects.len()))
            .expect("the demo has a strip with inserts");
        self.app.select_strip(strip);
        self.frames(6);
        n
    }
}

#[test]
fn the_insert_panels_looks_are_chosen_by_their_previews_and_read_as_they_say() {
    let dir = data();
    let mut r = boot(dir.path());
    let m = r.app.settings.look.more;
    assert_eq!(m.insert_slots, Slots::Grow, "his A by default");
    assert_eq!(m.input_row, RowLook::Lines, "his A by default");

    // Grow: the inserts and one empty slot after them.
    let n = r.panel();
    assert!(mixer_inserts::slot_rect(n).is_some(), "the slot to fill");
    assert!(
        mixer_inserts::slot_rect(n + 1).is_none(),
        "one empty slot only"
    );
    assert!(mixer_inserts::note_rect().is_none());

    // Ten: ten slots until they fill.
    r.choose("Ten slots");
    assert_eq!(r.app.settings.look.more.insert_slots, Slots::Ten);
    r.panel();
    assert!(mixer_inserts::slot_rect(mixer_inserts::TEN - 1).is_some());

    // Inspector only: no slots, one row that says so and shows the inspector.
    r.choose("Inspector only");
    assert_eq!(r.app.settings.look.more.insert_slots, Slots::Inspector);
    r.app.workspace.hide(Pane::Inspector);
    r.panel();
    let texts = r.frames(1);
    assert!(
        mixer_inserts::slot_rect(0).is_none(),
        "no slots in the panel"
    );
    let note = mixer_inserts::note_rect().expect("the panel's row");
    let words = if n == 1 {
        "1 insert, in the inspector".to_string()
    } else {
        format!("{n} inserts, in the inspector")
    };
    let seen = texts
        .iter()
        .find(|(t, _)| *t == words)
        .unwrap_or_else(|| panic!("{words:?} is not painted"));
    assert!(note.contains(seen.1.center()), "the words are the row's");
    assert!(!r.app.workspace.is_visible(Pane::Inspector));
    r.click(note.center());
    r.frames(4);
    assert!(
        r.app.workspace.is_visible(Pane::Inspector),
        "a click on the row shows the inspector"
    );

    // The input row's looks, in his order.
    for (word, look) in [
        ("Labelled", RowLook::Labelled),
        ("One line", RowLook::Compact),
    ] {
        r.choose(word);
        assert_eq!(r.app.settings.look.more.input_row, look, "{word}");
    }
    let m = r.app.settings.look.more;
    assert_eq!(
        cantus_ui::views::owner_look_more::now(),
        m,
        "the painters read it"
    );
    drop(r);
    let mut r = boot(dir.path());
    assert_eq!(r.app.settings.look.more, m, "kept across a restart");
    // And back to his picks.
    r.choose("Two lines");
    r.choose("Grow with the chain");
    let m = r.app.settings.look.more;
    assert_eq!((m.insert_slots, m.input_row), (Slots::Grow, RowLook::Lines));
}
