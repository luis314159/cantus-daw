//! Vibrans's pitch ribbon end to end (round 51, ADR 0190's way), on the boot path: an app
//! made by `CantusApp::assemble`, Vibrans inserted on a strip and its editor opened as a
//! user opens it, drawn by the app's own frame:
//!
//! - the ribbon is the face with nothing chosen, and every control of the editor is on it —
//!   the clock and the shape keys, Stereo, Rise, Rate (or the note value), Depth, Mix and
//!   Output, each change undone in one step; the handle on the ribbon sets the rise and the
//!   depth in one step;
//! - the note heard now is named from the unit's telemetry, and a dash with none;
//! - *Classic* in the ⋯ menu brings the cards of before with the same controls, kept in
//!   `settings.json` and worn by the next start; *The pitch ribbon* brings it back;
//! - with *Units wear their own faces* off the menu offers no face.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::views::fx::vibrans::ribbon::Hits;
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
    /// The app as it starts, Vibrans added to a track and its editor open.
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
        app.add_effect(strip, EffectKind::Vibrato);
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
        self.app.fx.vibrans.ribbon.hits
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
    /// the stepped controls (from their learn offers), .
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
            .collect()
    }

    /// Open the ⋯ menu and choose the row that says `row`.
    fn choose(&mut self, row: &str) {
        let more = self.app.fx.vibrans.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        let r = self.word(row).unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }
}

#[test]
fn the_ribbon_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(!face::classic("vibrans"), "the ribbon with nothing chosen");
    assert!(r.has("Pitch on a held note"), "the ribbon is shown");

    // The clock and the shape: keys, each one step of undo.
    r.click(r.hits().clock[1].center());
    assert_eq!(r.get("sync"), 1.0, "Sync");
    r.app.undo();
    assert_eq!(r.get("sync"), 0.0, "one step of undo");
    r.click(r.hits().shapes[1].center());
    assert_eq!(r.get("shape"), 1.0, "Triangle");
    r.app.undo();
    assert_eq!(r.get("shape"), 0.0);
    let h = r.hits();
    for (rect, key) in [
        (h.spread, "spread"),
        (h.rise, "rise"),
        (h.rate, "rate"),
        (h.depth, "depth"),
        (h.mix, "mix"),
        (h.out, "out"),
    ] {
        r.nudge(rect, key);
    }

    // The handle: up and right sets the depth and the rise, both in one step.
    let (rise, depth) = (r.get("rise"), r.get("depth"));
    r.drag(r.hits().handle.center(), Vec2::new(60.0, -40.0));
    assert!(r.get("rise") > rise, "the rise grew");
    assert!(r.get("depth") > depth, "the depth grew");
    r.app.undo();
    assert_eq!((r.get("rise"), r.get("depth")), (rise, depth), "one step");

    // The note heard now: a dash with none, its name and frequency when one is heard.
    r.frames(1);
    assert!(r.has("\u{2014}"), "a dash with no note");
    let mut t = [0.0f32; 64];
    t[cantus_dsp::modfx_clock::tel::IN_PEAK] = -12.0;
    t[cantus_dsp::vibrans::T_PITCH] = 440.0;
    // Blocks that come, as an engine's: the first alone may be an old reading.
    for block in 1..=3 {
        t[cantus_dsp::modfx_clock::tel::BLOCKS] = block as f32;
        r.app.fx.injected = Some(t);
        r.frames(1);
    }
    assert!(r.has("A4"), "the note's name");
    assert!(
        r.has("440.0"),
        "its frequency: {:?}",
        r.words
            .iter()
            .filter(|(w, _)| w.contains("Hz") || w.contains("440"))
            .collect::<Vec<_>>()
    );
    t[cantus_dsp::vibrans::T_PITCH] = 0.0;
    t[cantus_dsp::modfx_clock::tel::BLOCKS] = 4.0;
    r.app.fx.injected = Some(t);
    r.frames(2);
    assert!(!r.has("A4"), "no note at rest");
    r.app.fx.injected = None;

    let knobs = r.controls();
    for name in ["Depth", "Rise", "Rate", "Mix", "Output", "Sync", "Shape"] {
        assert!(knobs.contains(name), "{name} in {knobs:?}");
    }
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("vibrans"));
    assert!(!r.has("Pitch on a held note"), "the cards, not the ribbon");
    assert_eq!(r.controls(), knobs, "Classic's controls are the ribbon's");
    let mut again = Rig::new();
    assert!(face::classic("vibrans"), "kept across starts");
    again.choose("The pitch ribbon");
    again.frames(2);
    assert!(!face::classic("vibrans"));
    assert!(again.has("Pitch on a held note"), "the ribbon again");
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(!again.has("Pitch on a held note"));
    let more = again.app.fx.vibrans.chrome.more_button.expect("the ⋯ key");
    again.click(more.center());
    assert!(again.word("The pitch ribbon").is_none(), "no face rows");
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}
