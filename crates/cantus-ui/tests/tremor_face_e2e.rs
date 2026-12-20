//! Tremor's amplifier end to end (round 51, ADR 0190's way), on the boot path: an app made
//! by `CantusApp::assemble`, Tremor inserted on a strip and its editor opened as a user
//! opens it, drawn by the app's own frame:
//!
//! - the amplifier is the face with nothing chosen, and every control of the editor is on
//!   it — the three modes on the selector (and the knob stepping them), the four big dials,
//!   the clock's rocker, the six shapes and the rear row, each change undone in one step;
//! - *Classic* chosen in the ⋯ menu brings the cards of before with the same controls, is
//!   kept in `settings.json` and worn by the next start; *The amplifier* brings it back;
//! - with *Units wear their own faces* off the menu offers no face, and the cards show.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::tremor::amp::Hits;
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
    /// The app as it starts, Tremor added to a track and its editor open.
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
        app.add_effect(strip, EffectKind::Tremolo);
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

    fn has(&self, text: &str) -> bool {
        self.words.iter().any(|(t, _)| t.eq_ignore_ascii_case(text))
    }

    fn word(&self, text: &str) -> Option<Rect> {
        self.words.iter().find(|(t, _)| t == text).map(|(_, r)| *r)
    }

    fn hits(&self) -> Hits {
        self.app.fx.tremor.amp.hits
    }

    /// A knob moved by a drag (up, or down when up moves nothing), then undone.
    fn nudge(&mut self, rect: Rect, key: &str) {
        let before = self.get(key);
        self.drag(rect.center(), Vec2::new(0.0, -70.0));
        if self.get(key) == before {
            self.drag(rect.center(), Vec2::new(0.0, 70.0));
        }
        assert_ne!(self.get(key), before, "{key} dragged");
        self.app.undo();
        assert_eq!(self.get(key), before, "{key} undone in one step");
        self.frames(1);
    }

    /// The names of the controls the next frame draws: the knobs (from their cells) and
    /// the stepped controls (from their learn offers), the modes' own names left out.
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
            .filter(|n| !["Tremolo", "Auto-pan", "Harmonic"].contains(&n.as_str()))
            .collect()
    }

    /// Open the ⋯ menu and choose the row that says `row`.
    fn choose(&mut self, row: &str) {
        let more = self.app.fx.tremor.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        let r = self.word(row).unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }
}

/// The controls every face of Tremor offers, by the name its menu and hint give them.
fn inventory() -> BTreeSet<String> {
    [
        "Mode",
        "Depth",
        "Sync",
        "Shape",
        "Note value",
        "Edge",
        "Swing",
        "Stereo phase",
        "Start phase",
        "Crossover",
        "Output",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect()
}

#[test]
fn the_amplifier_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(
        !face::classic("tremor"),
        "the amplifier with nothing chosen"
    );
    assert!(r.has("Intensity"), "the amplifier is shown");

    // Each mode by its name on the selector; the knob steps to the next. One undo each.
    for mode in [2usize, 1, 0] {
        let before = r.get("mode");
        r.click(r.hits().modes[mode].center());
        assert_eq!(r.get("mode"), mode as f32, "mode {mode}");
        r.app.undo();
        assert_eq!(r.get("mode"), before);
        r.app.redo();
        r.frames(1);
    }
    r.click(r.hits().selector.center());
    assert_eq!(r.get("mode"), 1.0, "the knob steps to the next");
    r.click(r.hits().selector.center());
    assert_eq!(r.get("mode"), 2.0, "Harmonic: the crossover is used");

    // The six shapes, each chosen by its key; square last (it has an edge).
    for i in [0usize, 1, 3, 4, 5, 2] {
        r.click(r.hits().shapes[i].center());
        assert_eq!(r.get("shape"), i as f32, "shape {i}");
    }
    // The clock: Sync, then the note value, the swing.
    r.click(r.hits().clock[1].center());
    assert_eq!(r.get("sync"), 1.0);
    assert_eq!(r.controls(), inventory(), "the amplifier's controls");

    // The big dials and the rear row.
    let h = r.hits();
    for (rect, key) in [
        (h.speed, "div"),
        (h.depth, "depth"),
        (h.edge, "edge"),
        (h.spread, "spread"),
        (h.swing, "swing"),
        (h.start, "offset"),
        (h.xover, "xover"),
        (h.out, "out"),
    ] {
        r.nudge(rect, key);
    }
    // Free again: the speed is the rate in Hz.
    r.click(r.hits().clock[0].center());
    assert_eq!(r.get("sync"), 0.0);
    let speed = r.hits().speed;
    r.nudge(speed, "rate");

    // Classic from the ⋯ menu: the cards of before, the same controls, kept.
    r.click(r.hits().clock[1].center());
    let amp = r.controls();
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("tremor"));
    assert!(!r.has("Intensity"), "the cards, not the amplifier");
    // The mode: the amplifier's selector offers it as «Mode», the cards as three keys named
    // by their places (filtered above); both reach the same `mode`.
    let mut same = amp.clone();
    same.remove("Mode");
    assert!(r.has("Auto-pan"), "the cards' mode keys");
    assert_eq!(r.controls(), same, "Classic's controls are the amplifier's");
    assert_eq!(
        r.app.settings.unit_views.get("tremor").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"tremor\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("tremor"), "kept across starts");
    assert!(!again.has("Intensity"));
    again.choose("The amplifier");
    again.frames(2);
    assert!(!face::classic("tremor"));
    assert!(again.has("Intensity"), "the amplifier again");

    // With faces off: the cards, and no face to choose.
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(!again.has("Intensity"));
    let more = again.app.fx.tremor.chrome.more_button.expect("the ⋯ key");
    again.click(more.center());
    assert!(again.word("The amplifier").is_none(), "no face rows");
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}
