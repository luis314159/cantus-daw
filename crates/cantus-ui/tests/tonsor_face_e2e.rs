//! Tonsor's blade end to end (round 51, ADR 0190's way), on the boot path: an app made
//! by `CantusApp::assemble`, Tonsor inserted on a strip and its editor opened as a user
//! opens it, drawn by the app's own frame:
//!
//! - the blade is the face with nothing chosen, and every control of the editor is on it —
//!   the curve's three places, the bats, the oversampling, the four capped knobs and the
//!   ceiling dragged on the scope, each change undone in one step;
//! - *Classic* in the ⋯ menu brings the cards of before with the same controls, kept in
//!   `settings.json` and worn by the next start; *The blade* brings it back;
//! - with *Units wear their own faces* off the menu offers no face.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::tonsor::blade::Hits;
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
    /// The app as it starts, Tonsor added to a track and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it, the unit on its first track's strip, its
    /// editor open; the engine's processor to play it (r51, ADR 0195).
    fn with(project: Project) -> (Rig, cantus_engine::Processor) {
        cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
        let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
        let ctx = egui::Context::default();
        cantus_ui::design::install_fonts(&ctx);
        cantus_ui::design::install_style(&ctx);
        let (engine, proc) = EngineHandle::manual(48_000.0);
        let mut app =
            CantusApp::assemble(&ctx, files, Some(project), engine, None, None, None, false);
        let strip = app.project().tracks[0].strip.expect("a strip");
        app.add_effect(strip, EffectKind::Clipper);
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
        (r, proc)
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
        self.app.fx.tonsor.blade.hits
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
        let more = self.app.fx.tonsor.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        let r = self.word(row).unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }
}

#[test]
fn the_blade_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(!face::classic("tonsor"), "the blade with nothing chosen");
    assert!(r.has("Cut now"), "the blade is shown");

    // The curve's three places on its bat, one undo each.
    for c in [0usize, 2, 1] {
        let before = r.get("curve");
        r.click(r.hits().curves[c].center());
        assert_eq!(r.get("curve"), c as f32, "curve {c}");
        if before != c as f32 {
            r.app.undo();
            assert_eq!(r.get("curve"), before);
            r.app.redo();
        }
        r.frames(1);
    }
    // The bats' nuts toggle.
    for (rect, key) in [(r.hits().matched, "match"), (r.hits().true_peak, "tp")] {
        let before = r.get(key);
        r.click(rect.center());
        assert_ne!(r.get(key), before, "{key} toggled");
        r.app.undo();
        assert_eq!(r.get(key), before, "{key} undone");
    }
    // The oversampling: the third of five.
    let os = r.hits().os;
    r.click(os.lerp_inside(Vec2::new(0.5, 0.5)));
    assert_eq!(r.get("os"), 2.0, "4×");
    // The knobs.
    let h = r.hits();
    for (rect, key) in [
        (h.drive, "drive"),
        (h.knee, "knee"),
        (h.ceil, "ceil"),
        (h.out, "out"),
    ] {
        r.nudge(rect, key);
    }
    // The ceiling dragged on the scope: down lowers it; one step of undo.
    let before = r.get("ceil");
    let grab = r.hits().handle.center();
    r.drag(grab, Vec2::new(0.0, 30.0));
    assert!(
        r.get("ceil") < before,
        "ceiling down: {} → {}",
        before,
        r.get("ceil")
    );
    r.app.undo();
    assert_eq!(r.get("ceil"), before, "one step of undo");

    let blade = r.controls();
    for name in [
        "Drive",
        "Ceiling",
        "Knee",
        "Output",
        "Curve",
        "Oversampling",
    ] {
        assert!(blade.contains(name), "{name} in {blade:?}");
    }
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("tonsor"));
    assert!(!r.has("Cut now"), "the cards, not the blade");
    assert_eq!(r.controls(), blade, "Classic's controls are the blade's");
    assert_eq!(
        r.app.settings.unit_views.get("tonsor").map(String::as_str),
        Some("classic")
    );
    let mut again = Rig::new();
    assert!(face::classic("tonsor"), "kept across starts");
    again.choose("The blade");
    again.frames(2);
    assert!(!face::classic("tonsor"));
    assert!(again.has("Cut now"), "the blade again");
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(!again.has("Cut now"));
    let more = again.app.fx.tonsor.chrome.more_button.expect("the ⋯ key");
    again.click(more.center());
    assert!(again.word("The blade").is_none(), "no face rows");
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}

/// The loudest sample the engine's output carries over `blocks` blocks of 512.
fn heard(proc: &mut cantus_engine::Processor, blocks: usize) -> f32 {
    let mut out = vec![0f32; 512 * 2];
    let mut most = 0f32;
    for _ in 0..blocks {
        out.iter_mut().for_each(|x| *x = 0.0);
        proc.process(&mut out, 2);
        most = out.iter().fold(most, |m, x| m.max(x.abs()));
    }
    most
}

/// r51 (ADR 0195): the «Δ Listen to difference» key, clicked on the face, through the real
/// engine: a band's first part alone, Tonsor on its strip — with nothing over the ceiling
/// the difference is silence, driven into it it is heard, and undo gives the part back.
#[test]
fn the_delta_key_plays_only_the_difference_through_the_engine() {
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
    let others: Vec<StripId> = r
        .app
        .project()
        .strips
        .iter()
        .map(|s| s.id)
        .filter(|s| *s != r.strip)
        .collect();
    for s in others {
        r.app.exec(Command::SetStripMute { id: s, muted: true });
    }
    // Nothing over the ceiling: the drive 12 dB down.
    let (strip, effect) = (r.strip, r.fx);
    r.app.exec(Command::SetEffectParam {
        strip,
        effect,
        key: "drive".into(),
        value: -12.0,
    });
    r.app.toggle_play();
    r.frames(2);
    assert!(heard(&mut proc, 60) > 1e-3, "the part plays");
    let key = r.hits().delta;
    assert!(key.is_positive(), "the key is drawn");
    let group = r.hits().delta_box;
    assert!(
        group.shrink(4.0).contains_rect(key),
        "the key inside its group, with a margin: {key:?} in {group:?}"
    );
    r.click(key.center());
    assert_eq!(r.get("delta"), 1.0, "the key turns it on");
    r.frames(2);
    assert!(
        heard(&mut proc, 60) < 1e-7,
        "nothing over the ceiling: the difference is silence"
    );
    r.app.exec(Command::SetEffectParam {
        strip,
        effect,
        key: "drive".into(),
        value: 18.0,
    });
    r.frames(2);
    assert!(
        heard(&mut proc, 60) > 1e-3,
        "driven into it: the difference is heard"
    );
    r.app.undo();
    r.app.undo();
    assert_eq!(r.get("delta"), 0.0, "one undo each");
    r.frames(2);
    assert!(heard(&mut proc, 60) > 1e-3, "the part again");
}
