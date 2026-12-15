//! Concentus's wheel end to end (round 49, ADR 0190), on the boot path: an app made by
//! `CantusApp::assemble`, Concentus inserted on a strip and its editor opened as a user
//! opens it, drawn by the app's own frame:
//!
//! - the wheel is the face with nothing chosen, and every control of the editor is on it —
//!   each of the eight model keys chooses its model, the hub drags Mix, the foot's Free and
//!   Sync, waves and knobs set their parameters, each change undone in one step;
//! - *Classic* chosen in the ⋯ menu brings the face of before with the same controls, is
//!   kept in `settings.json` and worn by the next start; *The wheel* brings the wheel back;
//! - with *Units wear their own faces* off the menu offers no face, and the plain cards show.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1600.0, 1000.0);

fn data() -> &'static Path {
    static DIR: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("CANTUS_DATA_DIR", d.path());
        std::fs::write(
            d.path().join("settings.json"),
            r#"{"audio_setup":{"setup_done":true},"start_page_at_start":false}"#,
        )
        .unwrap();
        d
    })
    .path()
}

struct Rig {
    app: CantusApp,
    ctx: egui::Context,
    t: f64,
    strip: StripId,
    fx: EffectId,
    /// The last frame's words and where they are.
    words: Vec<(String, Rect)>,
}

impl Rig {
    /// The app as it starts, Concentus added to a track and its editor open.
    fn new() -> Rig {
        cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
        let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
        let ctx = egui::Context::default();
        cantus_ui::design::install_fonts(&ctx);
        cantus_ui::design::install_style(&ctx);
        let (engine, _proc) = EngineHandle::manual(48_000.0);
        let mut app = CantusApp::assemble(
            &ctx,
            files,
            Some(cantus_ui::starter_project()),
            engine,
            None,
            None,
            None,
            false,
        );
        let strip = app.project().tracks[0].strip.expect("a strip");
        app.add_effect(strip, EffectKind::Chorus);
        let fx = app
            .project()
            .strip(strip)
            .unwrap()
            .effects
            .last()
            .unwrap()
            .id;
        app.open_effect_editor(strip, fx);
        let mut r = Rig {
            app,
            ctx,
            t: 0.0,
            strip,
            fx,
            words: Vec::new(),
        };
        r.frames(4);
        r
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.t += 0.05;
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
            time: Some(self.t),
            predicted_dt: 1.0 / 60.0,
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        let mut out = self.ctx.run_ui(input, |ui| app.frame(ui));
        out.textures_delta.clear();
        fn walk(shape: &egui::Shape, out: &mut Vec<(String, Rect)>) {
            match shape {
                egui::Shape::Text(t) => out.push((
                    t.galley.text().to_string(),
                    t.galley.rect.translate(t.pos.to_vec2()),
                )),
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        self.words.clear();
        for c in &out.shapes {
            walk(&c.shape, &mut self.words);
        }
    }

    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.frame(Vec::new());
        }
    }

    fn button(p: Pos2, pressed: bool) -> Event {
        Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed,
            modifiers: Modifiers::NONE,
        }
    }

    fn click(&mut self, p: Pos2) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Self::button(p, true)]);
        self.frame(vec![Self::button(p, false)]);
        self.frames(2);
    }

    /// A drag of `by` from `p`.
    fn drag(&mut self, p: Pos2, by: Vec2) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Self::button(p, true)]);
        for i in 1..=4 {
            self.frame(vec![Event::PointerMoved(p + by * (i as f32 / 4.0))]);
        }
        self.frame(vec![Self::button(p + by, false)]);
        self.frames(2);
    }

    fn get(&self, key: &str) -> f32 {
        self.app
            .project()
            .effect(self.strip, self.fx)
            .unwrap()
            .spec
            .get(key)
    }

    fn word(&self, text: &str) -> Option<Rect> {
        self.words.iter().find(|(t, _)| t == text).map(|(_, r)| *r)
    }

    /// The names of the controls the next frame draws: the knobs (from their cells) and
    /// the stepped controls (from their learn offers).
    fn controls(&mut self) -> BTreeSet<String> {
        probe::start();
        self.frame(Vec::new());
        let knobs = probe::take().into_iter().map(|(n, _)| n);
        let stepped = probe::take_learn().into_iter().map(|(n, _)| n);
        knobs
            .chain(stepped)
            .filter(|n| {
                !["desk:", "spot:", "inspector.", "param."]
                    .iter()
                    .any(|p| n.starts_with(p))
            })
            .filter(|n| !MODELS.contains(&n.as_str()))
            .collect()
    }

    /// The model keys the probe sees (radios, by the model's name).
    fn model_keys(&mut self) -> usize {
        probe::start();
        self.frame(Vec::new());
        let _ = probe::take();
        probe::take_learn()
            .into_iter()
            .filter(|(n, _)| MODELS.contains(&n.as_str()))
            .count()
    }

    /// Open the ⋯ menu and choose the row that says `row`.
    fn choose(&mut self, row: &str) {
        let more = self.app.fx.concentus.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        let r = self.word(row).unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }
}

const MODELS: [&str; 8] = [
    "Classic I",
    "Classic II",
    "Classic I+II",
    "Spatial 1",
    "Spatial 2",
    "Spatial 3",
    "Spatial 4",
    "Free voices",
];

/// Every control of the editor, by the name its menu and hint give it.
fn inventory() -> BTreeSet<String> {
    [
        "Mix", "Sync", "Shape", "Rate", "Voices", "Delay", "Depth", "Width", "Tone", "Output",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

#[test]
fn the_wheel_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(!face::classic("concentus"), "the wheel with nothing chosen");
    assert!(r.word("over two cycles").is_some(), "the wheel is shown");

    // Every model key chooses its model; one undo each.
    for mode in [1usize, 0, 3, 6, 2, 4, 5, 7] {
        let before = r.get("mode");
        let key = r.app.fx.concentus.wheel.hits.models[mode];
        r.click(key.center());
        assert_eq!(r.get("mode"), mode as f32, "model {mode}");
        r.app.undo();
        assert_eq!(r.get("mode"), before);
        r.app.redo();
        r.frames(1);
    }
    // Free voices: every knob of the foot is the user's. The inventory, whole.
    assert_eq!(r.get("mode"), 7.0);
    assert_eq!(r.model_keys(), 8, "the eight model keys");
    assert_eq!(r.controls(), inventory(), "the wheel's controls");

    // The hub drags Mix.
    let mix = r.get("mix");
    let hub = r.app.fx.concentus.wheel.hits.mix.center();
    r.drag(hub, Vec2::new(0.0, -60.0));
    assert!(r.get("mix") > mix, "Mix up: {} → {}", mix, r.get("mix"));
    r.app.undo();
    assert_eq!(r.get("mix"), mix, "one step of undo");

    // The foot's knobs.
    let hits = r.app.fx.concentus.wheel.hits;
    for (rect, key) in [
        (hits.rate, "rate"),
        (hits.voices, "voices"),
        (hits.delay, "delay"),
        (hits.depth, "depth"),
        (hits.width, "spread"),
        (hits.tone, "tone"),
        (hits.out, "out"),
    ] {
        let before = r.get(key);
        // Tone and Width start at the top of their travel: down moves every one of them.
        let up = !matches!(key, "tone" | "spread");
        r.drag(rect.center(), Vec2::new(0.0, if up { -80.0 } else { 80.0 }));
        assert_ne!(r.get(key), before, "{key} dragged");
        r.app.undo();
        assert_eq!(r.get(key), before, "{key} undone");
        r.frames(1);
    }
    // Sync (the right half of its switch), then a wave (the left one: Sine).
    let sync = r.app.fx.concentus.wheel.hits.sync;
    r.click(sync.lerp_inside(Vec2::new(0.75, 0.5)));
    assert_eq!(r.get("sync"), 1.0);
    let shapes = r.app.fx.concentus.wheel.hits.shapes;
    r.click(shapes.lerp_inside(Vec2::new(0.25, 0.5)));
    assert_eq!(r.get("shape"), 0.0);
    r.click(shapes.lerp_inside(Vec2::new(0.75, 0.5)));
    assert_eq!(r.get("shape"), 1.0);
    r.click(sync.lerp_inside(Vec2::new(0.25, 0.5)));
    assert_eq!(r.get("sync"), 0.0);

    // Classic from the ⋯ menu: the cards of before, the same controls, kept.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("concentus"));
    assert!(
        r.word("over two cycles").is_none(),
        "the cards, not the wheel"
    );
    assert!(
        r.words
            .iter()
            .any(|(w, _)| w.to_lowercase() == "each voice's delay over two cycles"),
        "the classic card's title"
    );
    assert_eq!(r.controls(), inventory(), "Classic's controls");
    assert_eq!(
        r.app
            .settings
            .unit_views
            .get("concentus")
            .map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"concentus\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("concentus"), "kept across starts");
    assert!(again.word("over two cycles").is_none());
    again.choose("The wheel");
    again.frames(2);
    assert!(!face::classic("concentus"));
    assert!(again.word("over two cycles").is_some(), "the wheel again");

    // With faces off: the plain cards, and no face to choose.
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(again.word("over two cycles").is_none());
    let more = again
        .app
        .fx
        .concentus
        .chrome
        .more_button
        .expect("the ⋯ key");
    again.click(more.center());
    assert!(again.word("The wheel").is_none(), "no face rows");
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}
