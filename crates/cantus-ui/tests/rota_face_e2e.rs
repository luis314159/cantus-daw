//! Rota's half-moon end to end (round 51's fourth batch, ADR 0190's way), on the boot path:
//! an app made by `CantusApp::assemble`, Rota inserted on a strip and its editor opened as a
//! user opens it, drawn by the app's own frame:
//!
//! - the half-moon is the face with nothing chosen, and every control of the editor is on
//!   it — the switch (a click on its side or its middle), Switched by notes, the horn's and
//!   the drum's slow and fast, the ramp, the microphones' angle, distance (their knobs and
//!   their handles on the glass) and balance, the back, the drive, the mix and the output —
//!   each change undone in one step; its words are the parameters' (the ramps' four times
//!   as the ramp scales them, the microphones' two readings);
//! - through the real engine, the rev counters, the trails and the dots on the ramps are
//!   the unit's telemetry: each needle at its rotor's speed, each trail its speed for 0.1 s;
//!   thrown to Fast the drum climbs its curve; when nothing new comes (no blocks, or the
//!   brake has parked both rotors) the glasses hold and the face asks for no frame;
//! - *Classic* in the ⋯ menu brings the display of before, kept in `settings.json` and worn
//!   by the next start; *Half-moon* brings it back; with *Units wear their own faces* off the
//!   menu offers no face.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::fx::rota::moon::{Hits, Now};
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
    /// The app as it starts, Rota added to a track and its editor open.
    fn new() -> Rig {
        Rig::with(cantus_ui::starter_project()).0
    }

    /// `project` as the app starts with it, the unit on its first track's strip, its
    /// editor open; the engine's processor to play it.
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
        app.add_effect(strip, EffectKind::Rotary);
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

    fn set(&mut self, key: &str, value: f32) {
        let (strip, effect) = (self.strip, self.fx);
        self.app.exec(Command::SetEffectParam {
            strip,
            effect,
            key: key.into(),
            value,
        });
    }

    /// A word painted, spaces aside, in any case.
    fn has(&self, text: &str) -> bool {
        let bare = |t: &str| t.replace([' ', '\u{a0}'], "");
        let want = bare(text);
        self.words
            .iter()
            .any(|(t, _)| bare(t).eq_ignore_ascii_case(&want))
    }

    fn word(&self, text: &str) -> Option<Rect> {
        self.words.iter().find(|(t, _)| t == text).map(|(_, r)| *r)
    }

    fn hits(&self) -> Hits {
        self.app.fx.rota.moon.hits
    }

    fn now(&self) -> Now {
        self.app.fx.rota.moon.now
    }

    /// A knob moved by a drag (up, or down when up moves nothing), then undone.
    fn nudge(&mut self, key: &str) {
        let rect = self.hits().knob(key);
        assert!(rect.is_positive(), "{key} drawn");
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
            .collect()
    }

    /// Open the ⋯ menu and choose the row that says `row`.
    fn choose(&mut self, row: &str) {
        let more = self.app.fx.rota.chrome.more_button.expect("the ⋯ key");
        self.click(more.center());
        assert!(self.word("Face").is_some() || self.word("FACE").is_some());
        let r = self
            .words
            .iter()
            .rev()
            .find(|(t, _)| t == row)
            .map(|(_, r)| *r)
            .unwrap_or_else(|| panic!("no row {row:?}"));
        self.click(r.center());
    }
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

#[test]
fn the_half_moon_holds_every_control_and_the_menu_keeps_the_face_chosen() {
    let mut r = Rig::new();
    assert!(!face::classic("rota"), "the half-moon with nothing chosen");
    assert!(
        r.has("From above") && r.has("Ramps: speed since the switch"),
        "the glasses are shown"
    );
    assert!(r.has("Trails: where each rotor was in the last 0.1 s"));
    assert!(
        r.has("Switched by notes") && r.has("Speed"),
        "the cheek's words"
    );
    assert!(!r.has("Cut away"), "not Classic's display");

    // Its words are the parameters': the ramps' times as the ramp scales them, the
    // microphones' readings, a knob's well.
    r.set("ramp", 2.0);
    r.set("spread", 90.0);
    r.set("dist", 100.0);
    r.set("hfast", 444.0);
    r.frames(2);
    assert!(r.has("2.00"), "the ramp's well");
    for t in [0.161f32 * 2.0, 0.321 * 2.0, 4.127 * 2.0, 1.371 * 2.0] {
        assert!(r.has(&format!("{t:.2} s")), "the time {t:.2} s");
    }
    assert!(
        r.has("90\u{b0}") && r.has("100 cm"),
        "the microphones' readings"
    );
    assert!(r.has("444"), "Horn fast's well");
    // The microphones stand where their knobs put them: 100 cm on the 100 cm ring.
    let h = r.hits();
    let [right, left] = h.mics;
    assert!(
        (right.y - left.y).abs() < 0.5 && right.x > left.x,
        "{right:?} {left:?}"
    );
    let c = h.above.center() - Vec2::new(0.0, 6.0);
    assert!(
        ((right - c).length() - 155.4).abs() < 1.5,
        "100 cm on its ring: {}",
        (right - c).length()
    );
    r.set("ramp", 1.0);
    r.set("spread", 120.0);
    r.set("dist", 60.0);
    r.set("hfast", 423.36);
    r.frames(2);

    // The half-moon: a click on its right side throws Fast, on its middle Stop, each one
    // undo step; the words lit follow it.
    assert_eq!(r.get("speed"), 1.0, "Chorale: Slow");
    r.click(r.hits().moon[2].center());
    assert_eq!(r.get("speed"), 2.0, "thrown to Fast");
    assert_eq!(r.now().speed, 2);
    assert!(r.has("up to Fast") && r.has("down to Slow"), "the legend");
    r.app.undo();
    assert_eq!(r.get("speed"), 1.0, "one step");
    r.frames(1);
    r.click(r.hits().moon[0].center());
    assert_eq!(r.get("speed"), 0.0, "the brake");
    r.frames(1);
    assert!(r.has("down to Stop"), "the brake's legend");
    r.app.undo();
    r.frames(1);
    // The rockers.
    r.click(r.hits().notes[0].center());
    assert_eq!(r.get("notes"), 0.0, "notes switch off");
    r.app.undo();
    assert_eq!(r.get("notes"), 1.0);
    r.frames(1);
    r.click(r.hits().open[1].center());
    assert_eq!(r.get("open"), 1.0, "the back open");
    r.app.undo();
    assert_eq!(r.get("open"), 0.0);
    r.frames(1);
    // The right microphone dragged further out: the distance grows, one undo step.
    let dist = r.get("dist");
    let [right, _] = r.hits().mics;
    let c = r.hits().above.center();
    let out = (right - c).normalized() * 30.0;
    r.drag(right, out);
    assert!(r.get("dist") > dist, "further: {dist} -> {}", r.get("dist"));
    r.app.undo();
    assert_eq!(r.get("dist"), dist, "one step");
    r.frames(1);
    // Every knob.
    for key in [
        "hslow", "hfast", "dslow", "dfast", "ramp", "spread", "dist", "balance", "drive", "mix",
        "out",
    ] {
        r.nudge(key);
    }
    let seen = r.controls();
    for name in [
        "Speed",
        "Notes switch speed",
        "Horn slow",
        "Horn fast",
        "Drum slow",
        "Drum fast",
        "Ramp time",
        "Horn against drum",
        "Microphone angle",
        "Microphone distance",
        "Cabinet back",
        "Drive",
        "Mix",
        "Output",
    ] {
        assert!(seen.contains(name), "{name} on the half-moon: {seen:?}");
    }

    // Classic from the ⋯ menu: the display of before, its controls all on the half-moon.
    r.choose("Classic");
    r.frames(2);
    assert!(face::classic("rota"));
    assert!(r.has("Cut away"), "Classic's display");
    let classic = r.controls();
    r.click(r.app.fx.rota.chrome.more_button.unwrap().center());
    r.frames(1);
    r.click(Pos2::new(5.0, 5.0));
    assert!(
        classic.is_subset(&seen),
        "Classic's controls are on the half-moon: {classic:?} vs {seen:?}"
    );
    assert_eq!(
        r.app.settings.unit_views.get("rota").map(String::as_str),
        Some("classic")
    );
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"rota\""), "{kept}");

    // The next start wears it.
    let mut again = Rig::new();
    assert!(face::classic("rota"), "kept across starts");
    assert!(again.has("Cut away"));
    again.choose("Half-moon");
    again.frames(2);
    assert!(!face::classic("rota"));
    assert!(
        again.has("From above") && !again.has("Cut away"),
        "the half-moon again"
    );

    // With faces off: Classic, and no face to choose.
    again.app.settings.unit_faces = false;
    again.app.apply_unit_faces();
    again.frames(2);
    assert!(again.has("Cut away"));
    let more = again.app.fx.rota.chrome.more_button.expect("the ⋯ key");
    again.click(more.center());
    assert!(again.word("Half-moon").is_none(), "no face rows");
    again.app.settings.unit_faces = true;
    again.app.apply_unit_faces();
}

/// Through the real engine: the needles, the trails and the ramps' dots are the unit's
/// telemetry; thrown to Fast the drum climbs its curve; with nothing new the face rests.
#[test]
fn the_rev_counters_trails_and_ramps_read_what_the_engine_runs() {
    use cantus_ui::views::fx::unit_view::set_view;
    set_view("rota", "moon");
    let (mut r, mut proc) = Rig::with(cantus_ui::starter_project());
    assert!(!r.now().heard, "nothing heard before the engine runs");
    // A second of blocks at Slow.
    for _ in 0..20 {
        heard(&mut proc, 5);
        r.frames(1);
    }
    let tel = r.app.fx_telemetry_of(r.fx, EffectKind::Rotary);
    use cantus_engine::fx::rota::{T_DRUM, T_HORN, T_SPEED};
    let now = r.now();
    assert!(now.heard, "heard");
    assert_eq!(now.horn, (tel[T_HORN], tel[T_HORN + 1]), "the horn as sent");
    assert_eq!(now.drum, (tel[T_DRUM], tel[T_DRUM + 1]), "the drum as sent");
    assert_eq!(now.speed, tel[T_SPEED] as usize);
    let trail = |rpm: f32| rpm / 60.0 * 0.1 * 360.0;
    assert!((now.trails.0 - trail(now.horn.1)).abs() < 0.01, "{now:?}");
    assert!((now.trails.1 - trail(now.drum.1)).abs() < 0.01, "{now:?}");
    assert!(r.app.fx.rota.moon.live(), "turning: the face wants frames");
    let before = r.now().horn.0;
    heard(&mut proc, 5);
    r.frames(1);
    assert_ne!(r.now().horn.0, before, "the horn turns with the engine");
    // Settled at Slow: both arrived, no «now» on the ramps.
    for _ in 0..12 {
        heard(&mut proc, 94);
        r.frames(1);
    }
    let settled = r.now();
    assert!((settled.horn.1 - 40.32).abs() < 0.6, "{settled:?}");
    assert!((settled.drum.1 - 36.0).abs() < 0.6, "{settled:?}");
    assert_eq!(settled.since, None, "arrived: no now line");

    // Thrown to Fast on the half-moon: half a second later the drum is on its way up, «now»
    // read back through the law where its speed is.
    r.click(r.hits().moon[2].center());
    assert_eq!(r.get("speed"), 2.0);
    for _ in 0..5 {
        heard(&mut proc, 10);
        r.frames(1);
    }
    let up = r.now();
    assert_eq!(up.speed, 2, "the switch as the unit has it");
    assert!(
        up.drum.1 > 40.0 && up.drum.1 < 300.0,
        "the drum climbs: {up:?}"
    );
    let t = up.since.expect("on its way: a now line");
    let law = 357.3 + (36.0 - 357.3) * (-t / 4.127f32).exp();
    assert!(
        (law - up.drum.1).abs() < 1.0,
        "the dot is on the drum's curve: {t} s, {up:?}"
    );
    assert!(r.has(&format!("now · {t:.1} s")), "the now line named");

    // No blocks: nothing new, the glasses hold and the face rests.
    for _ in 0..8 {
        r.frames(1);
    }
    let held = r.now();
    r.frames(6);
    assert_eq!(r.now(), held, "the glasses hold");
    assert!(
        !r.app.fx.rota.moon.live(),
        "at rest, the face asks for no frame"
    );

    // The brake parks both rotors: blocks run, the angles hold, the face rests.
    r.click(r.hits().moon[0].center());
    for _ in 0..40 {
        heard(&mut proc, 94);
        r.frames(1);
    }
    let parked = r.now();
    assert_eq!(
        (parked.horn.1, parked.drum.1),
        (0.0, 0.0),
        "parked: {parked:?}"
    );
    heard(&mut proc, 20);
    r.frames(8);
    assert_eq!(r.now().horn, parked.horn, "parked: the horn holds");
    assert!(!r.app.fx.rota.moon.live(), "parked: at rest");
}
