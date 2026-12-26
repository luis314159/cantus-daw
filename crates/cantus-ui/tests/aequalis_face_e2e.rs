//! Aequalis's tab end to end (round 51's sixth batch, ADR 0190's way), on the boot path:
//! an app made by `CantusApp::assemble`, the EQ inserted on a strip and its editor opened as
//! a user opens it, drawn by the app's own frame:
//!
//! - «The tab» is the face with nothing chosen: today's display whole over the selected
//!   band's strip, whose tab stands under the band's dot (and follows it when it moves);
//!   the band's heroes, its switches and its dynamics are on the strip, each change one
//!   step of undo; the analyser's legend is its toggle; Scale reads «100 %»;
//! - with nothing moving (no sound, no gesture) the face asks for no frame (ADR 0192);
//! - *Classic* brings the display with its cards of before; «The tab» brings it back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_dsp::EqShape;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::views::fx::unit_view::{face, set_view};
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1800.0, 1200.0);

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

/// The tests take turns: they share the settings file, as two windows of Cantus do.
fn turn() -> std::sync::MutexGuard<'static, ()> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

struct Rig {
    app: CantusApp,
    ctx: egui::Context,
    t: f64,
    strip: StripId,
    fx: EffectId,
    /// The last frame's words.
    words: Vec<String>,
}

impl Rig {
    /// The app as it starts, an EQ on its first track with a bell at 1 kHz (+6 dB) chosen,
    /// its editor open.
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
        app.add_effect(strip, EffectKind::Eq);
        let fx = app
            .project()
            .strip(strip)
            .unwrap()
            .effects
            .last()
            .unwrap()
            .id;
        let mut r = Rig {
            app,
            ctx,
            t: 0.0,
            strip,
            fx,
            words: Vec::new(),
        };
        r.frames(3);
        r.app.open_effect_editor(strip, fx);
        r.app.fx.pos = Some(Pos2::new(10.0, 10.0));
        r.app.add_eq_band(strip, fx, EqShape::Bell, 1_000.0, 6.0);
        r.frames(2);
        let band = (0..24)
            .find(|b| r.get(&format!("b{b}.used")) > 0.5)
            .expect("the band made");
        r.app.eq_editor.selection.clear();
        r.app.eq_editor.selection.insert(band);
        r.app.eq_editor.primary = Some(band);
        r.frames(3);
        r
    }

    fn frame(&mut self, events: Vec<Event>) {
        self.t += 1.0 / 60.0;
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
        fn walk(shape: &egui::Shape, out: &mut Vec<String>) {
            match shape {
                egui::Shape::Text(t) => out.push(t.galley.text().to_string()),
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
        for i in 1..=6 {
            self.frame(vec![Event::PointerMoved(p + by * (i as f32 / 6.0))]);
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

    fn spec(&self) -> EffectSpec {
        self.app
            .project()
            .effect(self.strip, self.fx)
            .unwrap()
            .spec
            .clone()
    }

    /// Where the face put `name` this frame.
    fn hit(&self, name: &str) -> Rect {
        self.app
            .eq_editor
            .tab
            .hits
            .get(name)
            .unwrap_or_else(|| panic!("the tab drew no {name:?}"))
    }

    /// A word painted, spaces aside (a value's unit is set apart from its number).
    fn has(&self, text: &str) -> bool {
        let bare = |t: &str| t.replace([' ', '\u{a0}'], "");
        let want = bare(text);
        self.words
            .iter()
            .any(|t| bare(t).eq_ignore_ascii_case(&want))
    }

    fn band(&self) -> usize {
        self.app.eq_editor.primary.expect("a band chosen")
    }
}

/// The tab is the face with nothing chosen: the strip edits the chosen band, its tab under
/// the band's dot — and after a drag of its Freq, under the dot where it went; one undo
/// puts the band back. The legend toggles the analyser's lines; Scale reads «100 %».
#[test]
fn the_tab_stands_under_its_band_and_edits_it() {
    let _turn = turn();
    set_view("aequalis", "tab");
    let mut r = Rig::new();
    let b = r.band();
    let dot = r
        .app
        .eq_editor
        .dot_pos(&r.spec(), b)
        .expect("the band's dot drawn");
    let ear = r.hit("ear");
    assert!(
        (ear.center().x - dot.x).abs() < 1.0,
        "the tab {ear:?} under its dot {dot:?}"
    );
    assert!(r.hit("glass").contains(dot), "the dot on the glass");
    assert!(ear.top() > dot.y, "the tab under the glass");
    for name in [
        "hero.freq",
        "hero.gain",
        "hero.q",
        "power",
        "shape",
        "place",
        "solo",
        "dynamic",
        "gq",
        "legend.in",
        "tool.mode",
        "output.scale",
    ] {
        let _ = r.hit(name);
    }
    assert!(r.has("Band 1"), "the strip names its band: {:?}", r.words);
    assert!(r.has("100 %"), "Scale reads 100 %: {:?}", r.words);
    assert!(
        !r.words
            .iter()
            .any(|w| w.contains("Threshold -") || w.contains("Threshold \u{2212}")),
        "the mini display's threshold word is gone"
    );

    // Freq, dragged up: higher, in one step of undo, and the tab follows the dot.
    let freq = format!("b{b}.freq");
    let before = r.get(&freq);
    let hero = r.hit("hero.freq");
    r.drag(hero.center(), Vec2::new(0.0, -60.0));
    let after = r.get(&freq);
    assert!(after > before * 1.05, "Freq rose: {before} → {after}");
    r.frames(2);
    let dot = r.app.eq_editor.dot_pos(&r.spec(), b).unwrap();
    let ear = r.hit("ear");
    assert!(
        (ear.center().x - dot.x).abs() < 1.0,
        "the tab followed its dot: {ear:?} {dot:?}"
    );
    r.app.undo();
    r.frames(2);
    assert!(
        (r.get(&freq) - before).abs() < 1e-3,
        "one undo puts it back"
    );

    // Dynamic on from the strip: the band's own switch.
    let dyn_key = format!("b{b}.dyn");
    assert_eq!(r.get(&dyn_key), 0.0);
    let d = r.hit("dynamic");
    r.click(d.center());
    assert_eq!(r.get(&dyn_key), 1.0, "Dynamic switched on");
    r.app.undo();
    r.frames(2);
    assert_eq!(r.get(&dyn_key), 0.0, "and back in one step");

    // The legend is the analyser's toggle.
    assert!(r.app.eq_editor.show.pre);
    let chip = r.hit("legend.in");
    r.click(chip.center());
    assert!(!r.app.eq_editor.show.pre, "In hidden from its legend");
    r.click(chip.center());
    assert!(r.app.eq_editor.show.pre, "and shown again");
}

/// Silent, still, nothing open: the tab asks for no frame; *Classic* brings the cards of
/// before (their analyser card says Pre and Post), «The tab» brings the strip back.
#[test]
fn the_tab_rests_and_classic_is_one_choice_away() {
    let _turn = turn();
    set_view("aequalis", "tab");
    let mut r = Rig::new();
    r.frames(12);
    assert!(
        !r.app.eq_editor.tab.live(),
        "a still, silent EQ asks for no frame"
    );
    set_view("aequalis", face::CLASSIC);
    r.frames(3);
    assert!(
        r.has("Pre") && r.has("Post"),
        "Classic's cards: {:?}",
        r.words
    );
    set_view("aequalis", "tab");
    r.frames(3);
    assert!(!r.has("Pre"), "the tab has no analyser card");
    let _ = r.hit("ear");
}
