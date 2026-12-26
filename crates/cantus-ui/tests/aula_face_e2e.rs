//! Aula's hall plaque end to end (round 51's second batch, ADR 0190's way), on the boot
//! path: an app made by `CantusApp::assemble`, Aula inserted on a strip the way the picker
//! inserts it and its editor opened as a user opens it, drawn by the app's own frame:
//!
//! - the plaque is the face with nothing chosen, and every control of the editor is on it —
//!   the rooms (by group), Reverse, the five handles on the glass (pre-delay, attack, decay,
//!   gate, length) and the eight knobs — each change undone in one step; a handle follows
//!   the pointer, Shift drags a tenth as far, a double-click sets its default; its words are
//!   the parameters' («60 ms», «70 %», «−60 dB»);
//! - the glass draws the response the unit plays: the store's picture of the source as
//!   shaped (its lows and highs), the source as loaded as its ghost, the length's handle at
//!   the kept response's end, the decay's on its edge; with nothing changed it is not made
//!   again (ADR 0192); the Tone inset's curves are the cuts' and the damping's;
//! - through the real engine, the kernel the parameters ask for is built and the title row
//!   stops saying so;
//! - *Classic* in the ⋯ menu brings the cards of before with the same controls, kept in
//!   `settings.json` and worn by the next start; *The hall plaque* brings it back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::aula::glass::{self, Grip};
use cantus_ui::views::fx::aula::plaque::Hits;
use cantus_ui::views::fx::unit_view::face;
use cantus_ui::CantusApp;
use egui::{Event, Modifiers, PointerButton, Pos2, Rect, Vec2};
use std::collections::BTreeSet;
use std::path::Path;

const SCREEN: Vec2 = Vec2::new(1600.0, 1000.0);
/// The rooms' group tab: only the plaque has it.
const PLAQUE: &str = "Plates & springs";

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
    words: Vec<(String, Rect)>,
}

impl Rig {
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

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
        app.add_effect(strip, EffectKind::Aula);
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

    /// `n` frames, then more until the Aula store's worker has nothing left to draw or
    /// make (round 51: the pictures and the responses are made off the frame), and always
    /// one more that takes what it made.
    fn frames(&mut self, n: usize) {
        for _ in 0..n {
            self.frame(Vec::new());
        }
        for _ in 0..2000 {
            if !cantus_engine::fx::aula_store::pending() {
                break;
            }
            std::thread::sleep(std::time::Duration::from_millis(5));
            self.frame(Vec::new());
        }
        // Always one more: a job finished after the last frame looked is taken here.
        self.frame(Vec::new());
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

    /// A drag of `by` from `p`, with `modifiers` held.
    fn drag_with(&mut self, p: Pos2, by: Vec2, modifiers: Modifiers) {
        self.frame(vec![
            Event::ModifiersChanged(modifiers),
            Event::PointerMoved(p),
        ]);
        self.frame(vec![Self::button(p, true, modifiers)]);
        for i in 1..=4 {
            self.frame(vec![Event::PointerMoved(p + by * (i as f32 / 4.0))]);
        }
        self.frame(vec![Self::button(p + by, false, modifiers)]);
        self.frame(vec![Event::ModifiersChanged(Modifiers::NONE)]);
        self.frames(1);
    }

    fn drag(&mut self, p: Pos2, by: Vec2) {
        self.drag_with(p, by, Modifiers::NONE);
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

    fn word(&self, text: &str) -> Option<Rect> {
        self.words.iter().find(|(t, _)| t == text).map(|(_, r)| *r)
    }

    fn hits(&self) -> Hits {
        self.app.fx.aula.plaque.hits
    }

    /// Handle `g`'s dot on screen.
    fn dot(&self, g: Grip) -> Pos2 {
        self.app.fx.aula.plaque.glass.dots[Grip::ALL.iter().position(|x| *x == g).unwrap()]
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
        let more = self.app.fx.aula.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        let r = self.word(row).unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }
}

/// The board's scale on screen.
fn scale(r: &Rig) -> f32 {
    r.hits().glass.width() / glass::GLASS.2
}

#[test]
fn the_plaque_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(!face::classic("aula"), "the plaque with nothing chosen");
    assert!(r.has(PLAQUE), "the plaque is shown");
    assert!(
        r.has("Space and output") && r.has("Halls") && r.has("Load file"),
        "its words"
    );
    assert!(
        r.has("Concert hall"),
        "the room playing, in the title and lit"
    );

    // Its words are the parameters'.
    for (k, v) in [
        ("predelay", 60.0),
        ("attack", 120.0),
        ("decay", 0.7),
        ("gate", -60.0),
        ("length", 0.5),
        ("stretch", 1.1),
        ("mix", 0.25),
        ("high", 9_000.0),
    ] {
        r.set(k, v);
    }
    r.frames(2);
    // A chip's value and its unit are one galley, the unit set apart by its own spacing.
    for w in [
        "60ms",
        "120ms",
        "70%",
        "\u{2212}60dB",
        "50%",
        "110",
        "25",
        "9.0",
        "kHz",
    ] {
        assert!(
            r.has(w),
            "«{w}» on the face: {:?}",
            r.words.iter().map(|(t, _)| t.as_str()).collect::<Vec<_>>()
        );
    }
    // The title row: the format and the response's length as shaped, the store's.
    let kept = r.app.fx.aula.plaque.glass.shaped.as_ref().unwrap().seconds;
    assert!(
        r.has(&format!("\u{b7} true stereo \u{b7} {kept:.2} s")),
        "the subtitle: {:?}",
        r.app.fx.aula.plaque.title
    );

    // The rooms: Halls shown (the hall plays), another group by its tab, a plate plays it.
    assert_eq!(r.hits().room_ir, [5, 6, 7, 8, 9]);
    r.click(r.hits().tabs[0].center());
    assert_eq!(r.hits().room_ir, [0, 1, 2, 3, 4], "the rooms' group shown");
    assert!(r.has("Studio room") && r.has("0.4s"));
    assert_eq!(r.get("ir"), 7.0, "a tab plays nothing");
    r.click(r.hits().rooms[2].center());
    assert_eq!(r.get("ir"), 2.0, "the wood room plays");
    assert!(r.has("Wood room"));
    r.app.undo();
    r.frames(2);
    assert_eq!(r.get("ir"), 7.0, "one undo step");
    assert_eq!(
        r.hits().room_ir,
        [5, 6, 7, 8, 9],
        "the group of the room playing again"
    );

    // Reverse: a key in the glass's title row.
    r.click(r.hits().reverse.center());
    assert_eq!(r.get("reverse"), 1.0);
    r.app.undo();
    assert_eq!(r.get("reverse"), 0.0, "one undo step");
    r.frames(2);

    // The handles: each follows the pointer, one undo step each.
    let k = scale(&r);
    let g = r
        .app
        .fx
        .aula
        .plaque
        .glass
        .geo(&r.app.project().effect(r.strip, r.fx).unwrap().spec);
    let pxs = (1062.0 - 74.0) / g.span * k; // screen points per second
    let before = r.get("predelay");
    let at = r.dot(Grip::Predelay);
    r.drag(at, Vec2::new(0.1 * pxs, 0.0));
    assert!(
        (r.get("predelay") - before - 100.0).abs() <= 1.0,
        "100 ms across: {}",
        r.get("predelay")
    );
    let moved = r.dot(Grip::Predelay);
    assert!(
        (moved.x - at.x - 0.1 * pxs).abs() < 1.5,
        "the handle followed"
    );
    r.app.undo();
    assert_eq!(r.get("predelay"), before, "the drag undone in one step");
    r.frames(2);
    // Shift: a tenth as far.
    let at = r.dot(Grip::Predelay);
    r.drag_with(at, Vec2::new(0.1 * pxs, 0.0), Modifiers::SHIFT);
    assert!(
        (r.get("predelay") - before - 10.0).abs() <= 0.2,
        "10 ms finely: {}",
        r.get("predelay")
    );
    r.app.undo();
    r.frames(2);
    // A double-click: the default.
    r.double_click(r.dot(Grip::Predelay));
    assert_eq!(r.get("predelay"), 0.0, "double-click for the default");
    r.app.undo();
    assert_eq!(r.get("predelay"), before);
    r.frames(2);

    let before = r.get("attack");
    let at = r.dot(Grip::Attack);
    r.drag(at, Vec2::new(0.05 * pxs, 0.0));
    assert!(
        (r.get("attack") - before - 50.0).abs() <= 1.0,
        "{}",
        r.get("attack")
    );
    r.app.undo();
    assert_eq!(r.get("attack"), before);
    r.frames(2);

    let g = r
        .app
        .fx
        .aula
        .plaque
        .glass
        .geo(&r.app.project().effect(r.strip, r.fx).unwrap().spec);
    let before = r.get("length");
    let at = r.dot(Grip::Length);
    r.drag(at, Vec2::new(-0.25 * g.gated * pxs, 0.0));
    assert!(
        (r.get("length") - (before - 0.25)).abs() <= 0.005,
        "{}",
        r.get("length")
    );
    r.app.undo();
    assert_eq!(r.get("length"), before);
    r.frames(2);

    // The decay: down shortens the tail; −60 dB × 0.4 × (1/d − 1) at its handle.
    let before = r.get("decay");
    let at = r.dot(Grip::Decay);
    let per_db = (332.0 - 108.0) / 72.0 * k;
    r.drag(at, Vec2::new(0.0, 6.0 * per_db));
    let want = 1.0 / (1.0 + (24.0 * (1.0 / before - 1.0) + 6.0) / 24.0);
    assert!(
        (r.get("decay") - want).abs() <= 0.003,
        "{} against {want}",
        r.get("decay")
    );
    r.app.undo();
    assert_eq!(r.get("decay"), before);
    r.frames(2);

    // The gate: up 12 dB, then below the floor for off.
    let at = r.dot(Grip::Gate);
    r.drag(at, Vec2::new(0.0, -12.0 * per_db));
    assert_eq!(r.get("gate"), -48.0, "the gate raised");
    r.app.undo();
    assert_eq!(r.get("gate"), -60.0);
    r.frames(2);
    let at = r.dot(Grip::Gate);
    let offs = |r: &Rig| r.words.iter().filter(|(t, _)| t == "Off").count();
    let was = offs(&r);
    r.drag(at, Vec2::new(0.0, 40.0 * per_db));
    assert_eq!(r.get("gate"), -120.0, "below the floor: off");
    assert_eq!(offs(&r), was + 1, "the gate's chip says so");
    r.app.undo();
    r.frames(2);

    // The knobs.
    let h = r.hits();
    for (i, key) in [
        "stretch", "predelay", "low", "high", "damp", "width", "mix", "level",
    ]
    .into_iter()
    .enumerate()
    {
        r.nudge(h.knobs[i], key);
    }

    // Classic from the ⋯ menu: the cards of before, the same controls, kept.
    let plaque = r.controls();
    for name in [
        "Response",
        "Reverse",
        "Pre-delay",
        "Attack",
        "Decay",
        "Gate",
        "Length",
        "Stretch",
        "Low cut",
        "High cut",
        "Damping",
        "Width",
        "Mix",
        "Level",
    ] {
        assert!(plaque.contains(name), "{name} on the plaque: {plaque:?}");
    }
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("aula"));
    assert!(!r.has(PLAQUE), "the cards, not the plaque");
    assert_eq!(r.controls(), plaque, "Classic's controls are the plaque's");
    assert_eq!(
        r.app.settings.unit_views.get("aula").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"aula\""), "{kept}");

    // The next start wears it; the plaque comes back from the menu.
    let mut again = Rig::new();
    assert!(face::classic("aula"), "kept across starts");
    assert!(!again.has(PLAQUE));
    again.choose("The hall plaque");
    again.frames(2);
    assert!(!face::classic("aula"));
    assert!(again.has(PLAQUE), "the plaque again");
}

/// The glass draws the response the unit plays: the store's picture of the room as shaped
/// (its lows and its highs), the room as loaded as the ghost; the handles where the DSP puts
/// what they do; nothing made again while nothing changes; the Tone inset's curves are the
/// cuts' and the damping's.
#[test]
fn the_glass_draws_the_response_the_unit_plays() {
    use cantus_engine::fx::aula as unit;
    use cantus_engine::fx::aula_store;
    let mut r = Rig::new();
    for (k, v) in [
        ("predelay", 60.0),
        ("damp", 0.6),
        ("low", 120.0),
        ("high", 9_000.0),
    ] {
        r.set(k, v);
    }
    r.frames(2);
    let spec = r.app.project().effect(r.strip, r.fx).unwrap().spec.clone();
    let want = unit::want(&spec);
    let gl = &r.app.fx.aula.plaque.glass;
    let shaped = gl.shaped.clone().expect("the picture");
    let store = aula_store::outline(want.0, want.1);
    assert!(shaped.found && shaped.paths == 4, "the hall, true stereo");
    assert_eq!(&*shaped.peaks, &*store.peaks, "the store's picture of it");
    assert_eq!(&*shaped.lows, &*store.lows);
    let orig = gl.orig.clone().unwrap();
    let raw = aula_store::outline(want.0, aula_store::shape_bits(&Default::default()));
    assert_eq!(&*orig.peaks, &*raw.peaks, "the ghost is the room as loaded");
    // Damped, the highs die sooner than the lows.
    let fall = |v: &[f32]| {
        let n = v.len();
        v[n / 2..n / 2 + 40].iter().sum::<f32>() / v[4..44].iter().sum::<f32>()
    };
    assert!(
        fall(&shaped.highs) < 0.5 * fall(&shaped.lows),
        "{} {}",
        fall(&shaped.highs),
        fall(&shaped.lows)
    );

    // The length's handle at the kept response's end; the pre-delay's at its start.
    let k = scale(&r);
    let g = gl.geo(&spec);
    let gx = |t: f32| r.hits().glass.left() + (g.x(t) - glass::GLASS.0) * k;
    assert!((r.dot(Grip::Length).x - gx(0.06 + shaped.seconds)).abs() < 0.5);
    assert!((r.dot(Grip::Predelay).x - gx(0.06)).abs() < 0.5);
    // Half the length: half the response kept, the handle where it ends.
    r.set("length", 0.5);
    r.frames(2);
    let half = r.app.fx.aula.plaque.glass.shaped.clone().unwrap();
    assert!(
        (half.seconds - 0.5 * shaped.seconds).abs() < 0.01,
        "{} {}",
        half.seconds,
        shaped.seconds
    );
    let g2 = r
        .app
        .fx
        .aula
        .plaque
        .glass
        .geo(&r.app.project().effect(r.strip, r.fx).unwrap().spec);
    assert!(
        (g2.gated - shaped.seconds).abs() < 0.01,
        "the length is a share of the whole"
    );
    // The gate shortens what is kept.
    r.set("length", 1.0);
    r.set("gate", -30.0);
    r.frames(2);
    let gated = r.app.fx.aula.plaque.glass.shaped.clone().unwrap();
    assert!(
        gated.seconds < 0.8 * shaped.seconds,
        "{} {}",
        gated.seconds,
        shaped.seconds
    );
    // Nothing changes: nothing is made again (ADR 0192).
    let a = r.app.fx.aula.plaque.glass.shaped.clone().unwrap();
    r.frames(6);
    let b = r.app.fx.aula.plaque.glass.shaped.clone().unwrap();
    assert!(
        std::sync::Arc::ptr_eq(&a.peaks, &b.peaks),
        "the same picture"
    );

    // The Tone inset: −3 dB at each cut (12 dB per octave), flat between them; a second
    // later the damping's fall, in proportion to frequency.
    let spec = r.app.project().effect(r.strip, r.fx).unwrap().spec.clone();
    let sr = 48_000.0;
    assert!((glass::tone_db(&spec, sr, 120.0, 0.0) + 3.01).abs() < 0.1);
    assert!((glass::tone_db(&spec, sr, 9_000.0, 0.0) + 3.0).abs() < 0.3);
    assert!(glass::tone_db(&spec, sr, 1_000.0, 0.0).abs() < 0.1);
    assert!(
        (glass::tone_db(&spec, sr, 60.0, 0.0) + 12.3).abs() < 0.5,
        "an octave under: −12"
    );
    let g = r.app.fx.aula.plaque.glass.geo(&spec);
    let frac = glass::frac_at(&g, 1.0);
    let late = glass::tone_db(&spec, sr, 3_000.0, frac) - glass::tone_db(&spec, sr, 3_000.0, 0.0);
    assert!((late + 48.0 * 0.6 * frac * 0.25).abs() < 1e-3, "{late}");
    assert!(r.has("at 1 s") || r.has("at the end"));

    // Reverse: the response played from its end, the decay's handle across. (The gate
    // off: the whole tail kept, so the swell peaks in the corner the inset sits in.)
    r.set("gate", -120.0);
    r.set("reverse", 1.0);
    r.frames(2);
    let g = r
        .app
        .fx
        .aula
        .plaque
        .glass
        .geo(&r.app.project().effect(r.strip, r.fx).unwrap().spec);
    assert!(g.reverse && (glass::frac_at(&g, 0.0) - 1.0).abs() < 1e-6);
    // The swell peaks in the top right: the Tone inset moves to the quiet top left, and no
    // handle's chip lies on it.
    let h = r.hits();
    let k = scale(&r);
    let gl = &r.app.fx.aula.plaque.glass;
    let at = (h.inset.left() - h.glass.left()) / k + glass::GLASS.0;
    assert!(
        gl.inset_cover(glass::INSET.0).1 > 0,
        "the swell reaches into the corner: {:?}",
        gl.inset_cover(glass::INSET.0)
    );
    assert_eq!(
        gl.inset_cover(at).1,
        0,
        "the inset covers none of the response as shaped: at {at}, {:?}",
        h.inset
    );
    let o = h.glass.min - Vec2::new(glass::GLASS.0, glass::GLASS.1) * k;
    for c in r.app.fx.aula.plaque.glass.chips {
        let c = Rect::from_min_size(o + c.min.to_vec2() * k, c.size() * k);
        assert!(
            !c.intersects(h.inset),
            "a chip {c:?} on the inset {:?}",
            h.inset
        );
    }
}

/// Through the real engine: Aula on a strip that plays; the kernel the parameters ask for
/// is built, and the title row stops saying it is being built.
#[test]
fn the_engine_builds_the_response_the_glass_shows() {
    use cantus_ui::views::fx::unit_view::set_view;
    set_view("aula", "plaque");
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
    r.set("decay", 0.5);
    r.app.toggle_play();
    let spec = r.app.project().effect(r.strip, r.fx).unwrap().spec.clone();
    let (source, bits) = cantus_engine::fx::aula::want(&spec);
    let rate = r.app.engine.sample_rate as f32;
    let mut out = vec![0f32; 512 * 2];
    let mut ready = false;
    for _ in 0..400 {
        for _ in 0..4 {
            proc.process(&mut out, 2);
        }
        r.frames(1);
        let t = r.app.fx_telemetry_of(r.fx, EffectKind::Aula);
        // The response the parameters ask for (the decay just set), built and playing.
        if t[cantus_dsp::aula::T_PATHS] > 0.0
            && t[cantus_engine::fx::aula::T_READY] == 1.0
            && cantus_engine::fx::aula_store::built(source, bits, rate).is_some()
        {
            ready = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(ready, "the kernel asked for was built");
    r.frames(2);
    // The glass now draws the lows and highs of the response as built to play: measured at
    // the engine's rate, the store's own.
    let built = cantus_engine::fx::aula_store::built(source, bits, rate).expect("in the store");
    let fine = r
        .app
        .fx
        .aula
        .plaque
        .glass
        .fine
        .clone()
        .expect("the glass took them");
    assert!(std::sync::Arc::ptr_eq(&fine.lows, &built.lows));
    assert!(std::sync::Arc::ptr_eq(&fine.highs, &built.highs));
    assert_eq!(fine.rate, rate.to_bits());
    assert!(
        !r.has("Building the response\u{2026}"),
        "the title row says nothing of it"
    );
    r.app.toggle_play();
}

/// Choosing a room never makes the frame wait for its picture (round 51: the cathedral's
/// response takes a long while to make, even at the outlines' rate). The frames from the
/// click on to the next two are timed against frames at rest timed beside them, and the
/// work a waiting frame would have done — making the cathedral at the outlines' rate,
/// timed beside it too (RELEASING L3: never a fixed time): the click's frames may not cost
/// half of that more than a frame at rest. Then the picture arrives on its own.
#[test]
fn choosing_a_room_never_makes_the_frame_wait() {
    use std::time::Instant;
    let mut r = Rig::new();
    r.frames(4);
    let timed = |r: &mut Rig, events: Vec<Event>| {
        let t0 = Instant::now();
        r.frame(events);
        t0.elapsed().as_secs_f64()
    };
    let median = |mut v: Vec<f64>| {
        v.sort_by(f64::total_cmp);
        v[v.len() / 2]
    };
    // The halls' tab, then the cathedral's plate (no test in this binary shows it before).
    r.click(r.hits().tabs[1].center());
    let h = r.hits();
    let at = h
        .room_ir
        .iter()
        .position(|i| *i == 9)
        .expect("the cathedral's plate");
    let p = h.rooms[at].center();
    let before = median((0..9).map(|_| timed(&mut r, Vec::new())).collect());
    r.frame(vec![Event::PointerMoved(p)]);
    r.frame(vec![Rig::button(p, true, Modifiers::NONE)]);
    let click = [
        timed(&mut r, vec![Rig::button(p, false, Modifiers::NONE)]),
        timed(&mut r, Vec::new()),
        timed(&mut r, Vec::new()),
    ]
    .into_iter()
    .fold(0.0f64, f64::max);
    assert_eq!(r.get("ir"), 9.0, "the cathedral chosen");
    let after = median((0..9).map(|_| timed(&mut r, Vec::new())).collect());
    // What a frame that waited would have made: the cathedral at the outlines' rate.
    let make = (0..3)
        .map(|_| {
            let t0 = Instant::now();
            std::hint::black_box(cantus_dsp::aula_gen::factory(9, 12_000.0));
            t0.elapsed().as_secs_f64()
        })
        .fold(f64::MAX, f64::min);
    let rest = before.max(after);
    assert!(
        click - rest < 0.5 * make,
        "the click's frames {:.1} ms against {:.1} ms at rest: they waited for the \
         cathedral ({:.1} ms to make)",
        click * 1e3,
        rest * 1e3,
        make * 1e3
    );
    // The picture arrives without anything else asked.
    let want = cantus_engine::fx::aula::want(&r.app.project().effect(r.strip, r.fx).unwrap().spec);
    let mut arrived = false;
    for _ in 0..1000 {
        r.frame(Vec::new());
        let gl = &r.app.fx.aula.plaque.glass;
        if gl.shaped.as_ref().is_some_and(|o| o.found)
            && cantus_engine::fx::aula_store::outline_now(want.0, want.1)
                .is_some_and(|o| Some(o.seconds) == gl.shaped.as_ref().map(|s| s.seconds))
        {
            arrived = true;
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(arrived, "the cathedral's picture never came");
}
