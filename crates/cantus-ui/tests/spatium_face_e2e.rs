//! Spatium's vault end to end (round 51's fifth batch, ADR 0190's way), on the boot path:
//! an app made by `CantusApp::assemble`, Spatium inserted on a strip the way the picker
//! inserts it and its editor opened as a user opens it, drawn by the app's own frame:
//!
//! - the vault is the face with nothing chosen, and every control of the editor is on it —
//!   the four styles, Freeze, the knobs of the room, the reflections, the ducking and the
//!   output — each change undone in one step; its words are the parameters';
//! - the glass is an editor: the roof between the handles drags Decay, a double-click in
//!   the vault makes a decay band whose handle drags its decay, a double-click on the EQ
//!   lane makes a post band and a click near it chooses it (the card becomes that band's);
//!   Plate and Spring hide the early reflections' sill; the time axis steps to 10 and 30 s
//!   for long halls;
//! - the measured decay is the tail that went through the real unit, in the legend;
//! - *Classic* in the ⋯ menu brings the cards of before, kept in `settings.json` and worn
//!   by the next start; *The vault* brings it back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::fx::space::{decay_key, post_key};
use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::space::vault::Hits;
use cantus_ui::views::fx::space::Curve;
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1600.0, 1000.0);
/// The vault's title: only the vault has it.
const VAULT: &str = "Decay by frequency";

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
    words: Vec<(String, Rect)>,
}

impl Rig {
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
        // The unit at its defaults: no bands, Room (ADR 0071's neutral insert).
        app.settings.insert_neutral = true;
        app.add_effect(strip, EffectKind::Space);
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

    fn button(p: Pos2, pressed: bool, modifiers: Modifiers) -> Event {
        Event::PointerButton {
            pos: p,
            button: PointerButton::Primary,
            pressed,
            modifiers,
        }
    }

    fn click(&mut self, p: Pos2) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Self::button(p, true, Modifiers::NONE)]);
        self.frame(vec![Self::button(p, false, Modifiers::NONE)]);
        self.frames(2);
    }

    fn double_click(&mut self, p: Pos2) {
        // A second's pause first: egui counts a click as a third (and no double-click) when
        // the click before the last came under 0.6 s ago, wherever it was.
        self.t += 1.0;
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Event::PointerMoved(p)]);
        for _ in 0..2 {
            self.frame(vec![Self::button(p, true, Modifiers::NONE)]);
            self.frame(vec![Self::button(p, false, Modifiers::NONE)]);
        }
        self.frames(2);
    }

    fn drag(&mut self, p: Pos2, by: Vec2) {
        self.frame(vec![Event::PointerMoved(p)]);
        self.frame(vec![Self::button(p, true, Modifiers::NONE)]);
        for i in 1..=4 {
            self.frame(vec![Event::PointerMoved(p + by * (i as f32 / 4.0))]);
        }
        self.frame(vec![Self::button(p + by, false, Modifiers::NONE)]);
        self.frames(1);
    }

    fn get(&self, key: &str) -> f32 {
        self.app
            .project()
            .effect(self.strip, self.fx)
            .unwrap()
            .spec
            .get(key)
    }

    fn set(&mut self, key: &str, value: f32) {
        let (strip, effect) = (self.strip, self.fx);
        self.app.exec(Command::SetEffectParam {
            strip,
            effect,
            key: key.into(),
            value,
        });
    }

    fn has(&self, text: &str) -> bool {
        self.words.iter().any(|(t, _)| t.eq_ignore_ascii_case(text))
    }

    /// `text` drawn, spaces aside (the kit sets a tick's unit a hair from its number).
    fn tight(&self, text: &str) -> bool {
        let want = text.replace([' ', '\u{a0}'], "");
        self.words
            .iter()
            .any(|(t, _)| t.replace([' ', '\u{a0}'], "") == want)
    }

    fn word(&self, text: &str) -> Option<Rect> {
        self.words.iter().find(|(t, _)| t == text).map(|(_, r)| *r)
    }

    fn all(&self) -> Vec<&str> {
        self.words.iter().map(|(t, _)| t.as_str()).collect()
    }

    fn hits(&self) -> Hits {
        self.app.fx.space.vault.hits
    }

    /// The decay bands in use.
    fn used(&self, post: bool) -> Vec<usize> {
        (0..6)
            .filter(|n| {
                let key = if post {
                    post_key(*n, "used")
                } else {
                    decay_key(*n, "used")
                };
                self.get(&key) > 0.5
            })
            .collect()
    }

    /// A knob moved by a drag (up, or down when up moves nothing), then undone.
    fn nudge(&mut self, rect: Rect, key: &str) {
        let before = self.get(key);
        let at = rect.center() + Vec2::new(0.0, -0.1 * rect.height());
        self.drag(at, Vec2::new(0.0, -70.0));
        if self.get(key) == before {
            self.drag(at, Vec2::new(0.0, 70.0));
        }
        assert_ne!(self.get(key), before, "{key} dragged");
        self.app.undo();
        assert_eq!(self.get(key), before, "{key} undone in one step");
        self.frames(1);
    }

    /// The names of the controls the next frame draws.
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

    fn choose(&mut self, row: &str) {
        let more = self.app.fx.space.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        let r = self.word(row).unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }
}

/// The board's scale on screen.
fn scale(r: &Rig) -> f32 {
    r.hits().glass.width() / 752.0
}

#[test]
fn the_vault_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let _turn = turn();
    let mut r = Rig::new();
    // A face another test left chosen in the settings is not this test's start.
    r.app.set_unit_view("spatium", "vault");
    r.frames(2);
    assert!(!face::classic("spatium"), "the vault with nothing chosen");
    assert!(r.has(VAULT), "the vault is shown: {:?}", r.all());
    for w in [
        "Room",
        "Plate",
        "Vintage",
        "Spring",
        "Early reflections",
        "Ducking",
        "Output",
    ] {
        assert!(r.has(w), "«{w}» on the face: {:?}", r.all());
    }
    // Its words are the parameters'.
    r.set("decay", 2.5);
    r.set("predelay", 40.0);
    r.frames(2);
    for w in ["2.50", "40"] {
        assert!(
            r.words.iter().any(|(t, _)| t.starts_with(w)),
            "«{w}» on the face: {:?}",
            r.all()
        );
    }
    r.app.undo();
    r.app.undo();
    r.frames(2);

    // The styles, Freeze: one step each.
    r.click(r.hits().styles[2].center());
    assert_eq!(r.get("style"), 2.0, "Vintage chosen");
    r.app.undo();
    assert_eq!(r.get("style"), 0.0, "one undo step");
    r.frames(2);
    r.click(r.hits().freeze.center());
    assert_eq!(r.get("freeze"), 1.0);
    r.app.undo();
    assert_eq!(r.get("freeze"), 0.0);
    r.frames(2);

    // The knobs (the band's three wait for a band).
    let h = r.hits();
    assert_eq!(h.knobs[3], Rect::NOTHING, "no band, no band knobs");
    for (i, key) in [
        (0, "space"),
        (1, "decay"),
        (2, "predelay"),
        (6, "er"),
        (7, "er_size"),
        (8, "distance"),
        (9, "character"),
        (10, "bright"),
        (11, "duck"),
        (12, "duck_thr"),
        (13, "duck_att"),
        (14, "duck_rel"),
        (15, "width"),
        (16, "mix"),
    ] {
        r.nudge(h.knobs[i], key);
    }

    // Classic from the ⋯ menu: the cards of before, kept.
    let vault = r.controls();
    for name in ["Space", "Decay", "Pre-delay", "Mix", "Width", "Freeze"] {
        assert!(vault.contains(name), "{name} on the vault: {vault:?}");
    }
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("spatium"));
    assert!(!r.has(VAULT), "the cards, not the vault");
    assert!(r.has("Decay curve"), "Classic's tabs: {:?}", r.all());
    assert_eq!(
        r.app.settings.unit_views.get("spatium").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"spatium\""), "{kept}");

    // The next start wears it; the vault comes back from the menu.
    let mut again = Rig::new();
    assert!(face::classic("spatium"), "kept across starts");
    again.frames(1);
    assert!(!again.has(VAULT));
    again.choose("The vault");
    again.frames(2);
    assert!(!face::classic("spatium"));
    assert!(again.has(VAULT), "the vault again");
}

/// The glass is an editor: the roof drags Decay, a double-click makes a band whose handle
/// drags its decay, the EQ lane's band is chosen by a click near it and the card becomes
/// its; Plate hides the early sill; the time axis steps for long halls; the measured decay
/// is the tail that went through the real unit.
#[test]
fn the_glass_edits_the_decay_by_frequency() {
    let _turn = turn();
    let mut r = Rig::new();
    r.app.set_unit_view("spatium", "vault");
    r.frames(2);
    assert!(r.has(VAULT), "{:?}", r.all());
    let k = scale(&r);

    // The roof between the handles: up, a longer decay; one undo step.
    let before = r.get("decay");
    let roof = r.hits().roof;
    assert_ne!(roof, Pos2::ZERO, "a point on the roof");
    r.drag(roof, Vec2::new(0.0, -30.0 * k));
    assert!(
        r.get("decay") > before * 1.1,
        "{} from {before}",
        r.get("decay")
    );
    r.app.undo();
    assert_eq!(r.get("decay"), before, "the drag undone in one step");
    r.frames(2);

    // A double-click under the roof makes a decay band there, chosen, on the card.
    assert!(r.used(false).is_empty(), "no decay band yet");
    assert!(
        r.has("Add one with a double-click"),
        "the empty card says how: {:?}",
        r.all()
    );
    let roof = r.hits().roof;
    r.double_click(roof + Vec2::new(0.0, 40.0 * k));
    let made = r.used(false);
    assert_eq!(made.len(), 1, "one band made");
    let n = made[0];
    assert_eq!(r.app.fx.space.selected, Some((Curve::Decay, n)));
    assert!(r.has("Decay band"), "{:?}", r.all());
    assert_ne!(r.hits().knobs[3], Rect::NOTHING, "the band's knobs");
    // Its handle: up lengthens the decay at its frequency.
    let mult = decay_key(n, "mult");
    let was = r.get(&mult);
    let dot = r.hits().decay[n];
    assert_ne!(dot, Pos2::ZERO, "its handle on the roof");
    r.drag(dot, Vec2::new(0.0, -25.0 * k));
    assert!(r.get(&mult) > was * 1.05, "{} from {was}", r.get(&mult));
    r.app.undo();
    assert_eq!(r.get(&mult), was, "one undo step");
    r.frames(2);

    // A double-click on the EQ lane makes a post band; a click near it chooses it.
    assert!(r.used(true).is_empty());
    let lane = r.hits().lane;
    r.double_click(lane.lerp_inside(Vec2::new(0.7, 0.5)));
    let posts = r.used(true);
    assert_eq!(posts.len(), 1, "one post band made");
    let e = posts[0];
    r.click(r.hits().decay[n]);
    assert_eq!(r.app.fx.space.selected, Some((Curve::Decay, n)));
    let at = r.hits().post[e];
    assert_ne!(at, Pos2::ZERO);
    r.click(Pos2::new(at.x + 12.0 * k, lane.center().y));
    assert_eq!(
        r.app.fx.space.selected,
        Some((Curve::Post, e)),
        "the lane's band chosen"
    );
    assert!(r.has("EQ band"), "the card is the EQ band's: {:?}", r.all());

    // Plate and Spring have no early reflections: the sill goes.
    assert_ne!(r.hits().early, Pos2::ZERO, "Room's sill");
    r.click(r.hits().styles[1].center());
    assert_eq!(r.get("style"), 1.0);
    assert_eq!(r.hits().early, Pos2::ZERO, "no sill on Plate");
    r.app.undo();
    r.frames(2);
    assert_ne!(r.hits().early, Pos2::ZERO, "back on Room");

    // Long halls: the time axis steps to 10 and 30 s.
    assert!(r.tight("5 s"), "{:?}", r.all());
    // 6 s: the lows' longest (×1.25 here) still under 10.
    r.set("decay", 6.0);
    r.frames(2);
    assert!(r.tight("10 s") && !r.tight("5 s"), "{:?}", r.all());
    r.set("decay", 20.0);
    r.frames(2);
    assert!(r.tight("30 s"), "{:?}", r.all());
    r.app.undo();
    r.app.undo();
    r.frames(2);

    // The measured decay: the tail that went through the real unit, in the legend.
    cantus_ui::views::fx::demo_feed(&mut r.app, EffectKind::Space);
    r.frames(2);
    let m = r.app.fx.space.capture.measured.clone().expect("measured");
    let bb = m.broadband.expect("a broadband decay");
    let want = format!("measured {bb:.2} s");
    assert!(r.tight(&want), "«{want}»: {:?}", r.all());
}
