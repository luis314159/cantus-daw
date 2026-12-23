//! Fides's plan face end to end (round 51, ADR 0190; `docs/round51/faces4.md`), on the boot
//! path: an app made by `CantusApp::assemble` with the real engine handle and processor, a
//! Fides on a track with the Marimba preset, its editor opened as a user opens it, Play view.
//!
//! - The plan is the Play view's face: every number it shows comes from the instrument
//!   (Contact, Decay, Release, Gain, where it is struck and heard, the partials' times by
//!   the DSP's law), and every control of the classic Play view is on it.
//! - A knob, a template, the body's lamp and the plan's handle change the real parameter,
//!   one undo step each.
//! - A note played through the real engine redraws the plan for its key and lights it on
//!   the face's keyboard, which plays too.
//! - *Classic* is chosen from the ⋯ menu and kept in the settings, and back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::Files;
use cantus_ui::views::inst::{fides, View};
use cantus_ui::CantusApp;
use std::collections::BTreeMap;
use std::path::Path;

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

/// The face is a process-wide setting: the tests take turns.
fn turn() -> std::sync::MutexGuard<'static, ()> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

struct Rig {
    app: CantusApp,
    proc_: Processor,
    ctx: egui::Context,
    t: f64,
    track: TrackId,
}

const SIZE: egui::Vec2 = egui::Vec2::new(1700.0, 1100.0);

impl Rig {
    fn new() -> Rig {
        cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
        cantus_ui::views::fx::unit_view::set_view("fides", fides::plan::NEW);
        let mut p = Project::new("Fides");
        let mut t = p.make_track("Keys");
        t.strip = Some(p.strips[0].id);
        t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Resonator));
        let track = t.id;
        p.tracks.push(t);
        let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
        let ctx = egui::Context::default();
        cantus_ui::design::install_fonts(&ctx);
        cantus_ui::design::install_style(&ctx);
        let (engine, proc_) = EngineHandle::manual(48_000.0);
        let app = CantusApp::assemble(&ctx, files, Some(p), engine, None, None, None, false);
        let mut r = Rig {
            app,
            proc_,
            ctx,
            t: 0.0,
            track,
        };
        // The board's instrument: the Marimba preset.
        fides::demo_setup(&mut r.app, track);
        // The engine plays here: no demo telemetry.
        r.app.inst.injected = None;
        r.app.open_inst_editor(track);
        r.app.inst.view = View::Play;
        r.idle(6);
        r
    }

    fn frame(&mut self, events: Vec<egui::Event>) {
        let mut buf = vec![0f32; 800 * 2];
        self.proc_.process(&mut buf, 2);
        self.t += 1.0 / 60.0;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SIZE)),
            time: Some(self.t),
            predicted_dt: 1.0 / 60.0,
            events,
            ..Default::default()
        };
        let app = &mut self.app;
        self.ctx
            .run_ui(input, |ui| app.frame(ui))
            .textures_delta
            .clear();
    }

    fn idle(&mut self, n: usize) {
        for _ in 0..n {
            self.frame(Vec::new());
        }
    }

    fn button(&mut self, at: egui::Pos2, pressed: bool) {
        self.frame(vec![egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: Default::default(),
        }]);
    }

    fn click(&mut self, at: egui::Pos2) {
        self.frame(vec![egui::Event::PointerMoved(at)]);
        self.button(at, true);
        self.button(at, false);
        self.idle(2);
    }

    /// A drag from `from` by `by`, in small steps.
    fn drag(&mut self, from: egui::Pos2, by: egui::Vec2) {
        self.frame(vec![egui::Event::PointerMoved(from)]);
        self.button(from, true);
        for i in 1..=10 {
            let at = from + by * (i as f32 / 10.0);
            self.frame(vec![egui::Event::PointerMoved(at)]);
        }
        self.button(from + by, false);
        self.idle(2);
    }

    fn hits(&self) -> &fides::plan::Hits {
        &self.app.inst.fides.hits
    }

    fn control(&self, name: &str) -> egui::Rect {
        self.hits()
            .control(name)
            .unwrap_or_else(|| panic!("no {name} on the face: {:?}", self.names()))
    }

    fn names(&self) -> Vec<String> {
        self.hits()
            .controls
            .iter()
            .map(|(n, _)| n.clone())
            .collect()
    }

    fn value(&self, key: &str) -> String {
        self.hits()
            .value(key)
            .unwrap_or_else(|| panic!("no {key} read on the face"))
            .to_string()
    }

    fn get(&self, key: &str) -> f32 {
        self.app.native_of(self.track).unwrap().get(key)
    }

    /// Every name the help line says as the pointer sweeps `area`.
    fn said(&mut self, area: egui::Rect) -> BTreeMap<String, egui::Pos2> {
        let mut out = BTreeMap::new();
        let mut y = area.top() + 3.0;
        while y < area.bottom() {
            let mut x = area.left() + 4.0;
            while x < area.right() {
                let at = egui::pos2(x, y);
                self.frame(vec![egui::Event::PointerMoved(at)]);
                let said = cantus_ui::kit::hint::read(&self.ctx, |h| h.map(|h| h.name.clone()));
                if let Some(name) = said {
                    out.entry(name).or_insert(at);
                }
                x += 14.0;
            }
            y += 8.0;
        }
        self.frame(vec![egui::Event::PointerGone]);
        out
    }

    fn view(&self) -> Option<&str> {
        self.app
            .settings
            .unit_views
            .get("fides")
            .map(String::as_str)
    }
}

#[test]
fn the_plan_shows_the_instrument_and_keeps_every_control() {
    let _turn = turn();
    let r = Rig::new();
    assert!(fides::plan::on(), "a new install wears the plan");
    assert!(r.hits().plan.is_positive(), "the plan drawn");
    // Its numbers are the Marimba preset's.
    for (key, text) in [
        ("exc.contact", "2.0 ms"),
        ("exc.vel_tone", "60 %"),
        ("exc.noise", "6 %"),
        ("exc.tone", "20.0 kHz"),
        ("exc.level", "+0.0 dB"),
        ("velocity", "80 %"),
        ("exc.pos", "40 %"),
        ("a.listen", "50 %"),
        ("a.decay", "1.40 s"),
        ("a.material", "35 %"),
        ("release", "60.00 s"),
        ("width", "50 %"),
        ("gain", "\u{2212}17.0 dB"),
        ("macro1", "0 %"),
    ] {
        assert_eq!(r.value(key), text, "{key}");
    }
    // The plan is drawn for C4 at rest, its partials' times by the DSP's law
    // (1.40 s · 3.99^−3(1 − 0.35)² for the second).
    assert_eq!(r.value("note"), "C4 \u{b7} 261.6 Hz");
    assert_eq!(r.value("a_line"), "A Marimba bar \u{b7} 8 partials");
    let times: Vec<&str> = r
        .hits()
        .values
        .iter()
        .filter(|(k, _)| k == "t60")
        .map(|(_, v)| v.as_str())
        .collect();
    assert_eq!(times, ["1.4 s", "0.24 s"]);
    assert_eq!(r.hits().rungs, 8, "the marimba's eight partials");
    // The inventory: every control of the classic Play view, here.
    let mut want: Vec<String> = [
        "exc.contact",
        "exc.vel_tone",
        "exc.noise",
        "exc.tone",
        "exc.level",
        "velocity",
        "noise.level",
        "mpe.slide",
        "exc.pos",
        "a.listen",
        "a.decay",
        "a.material",
        "a.inharm",
        "body.mix",
        "body.size",
        "body.decay",
        "body.lamp",
        "release",
        "width",
        "gain",
        "handle.exc.pos",
        "handle.a.listen",
        "macro1",
        "macro2",
        "macro3",
        "macro4",
        "menu.macros",
        "menu.mods",
        "src.env1",
        "src.lfo1",
        "src.mw",
        "src.sus",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    want.extend((0..6).map(|i| format!("exc.type={i}")));
    want.extend((0..12).map(|i| format!("a.type={i}")));
    want.extend((1..7).map(|i| format!("body.type={i}")));
    let names = r.names();
    let missing: Vec<&String> = want.iter().filter(|w| !names.contains(w)).collect();
    assert!(
        missing.is_empty(),
        "not on the face: {missing:?}\n{names:?}"
    );
}

#[test]
fn a_knob_a_template_the_lamp_and_the_handle_set_it_one_undo_step_each() {
    let _turn = turn();
    let mut r = Rig::new();
    let before = r.get("a.decay");
    let knob = r.control("a.decay");
    r.drag(
        knob.center() - egui::vec2(0.0, 20.0),
        egui::vec2(0.0, -40.0),
    );
    let after = r.get("a.decay");
    assert!(after > before * 1.2, "Decay turned up: {after}");
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("a.decay"), before, "one undo step");

    r.click(r.control("a.type=9").center());
    assert_eq!(r.get("a.type"), 9.0, "the bell chosen");
    assert!(r.value("a_line").contains("Bell"), "{}", r.value("a_line"));
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("a.type"), 2.0);

    // The body's lamp: on, the first body (none chosen yet); off again.
    assert_eq!(r.get("body.type"), 0.0);
    r.click(r.control("body.lamp").center());
    assert_eq!(r.get("body.type"), 1.0, "Guitar");
    r.click(r.control("body.type=5").center());
    assert_eq!(r.get("body.type"), 5.0, "Box");
    r.click(r.control("body.lamp").center());
    assert_eq!(r.get("body.type"), 0.0, "off");
    r.click(r.control("body.lamp").center());
    assert_eq!(r.get("body.type"), 5.0, "back to the last body");

    // The strike, dragged along the bar from its 40 % toward the end.
    let pos = r.get("exc.pos");
    let handle = r.control("handle.exc.pos");
    let from = egui::pos2(
        handle.left() + 6.0 + handle.width() * 0.4,
        handle.bottom() - 8.0,
    );
    r.drag(from, egui::vec2(-handle.width() * 0.25, 0.0));
    let moved = r.get("exc.pos");
    assert!(moved < pos - 0.1, "struck nearer the end: {moved}");
    assert!(r
        .value("exc.pos")
        .starts_with(&format!("{:.0}", moved * 100.0)));
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("exc.pos"), pos, "one undo step");
}

#[test]
fn a_note_redraws_the_plan_for_its_key_and_the_keyboard_plays() {
    let _turn = turn();
    let mut r = Rig::new();
    assert!(r.hits().lit.is_empty(), "nothing sounds at rest");
    r.app.engine.note_on(r.track, 72, 100);
    r.idle(8);
    assert!(r.value("note").starts_with("C5"), "{}", r.value("note"));
    assert!(r.hits().lit.contains(&72), "C5 lit on the keyboard");
    // Its partials ring shorter up there (key decay 0.6: 1.40 s · 2^−0.6).
    let first = r
        .hits()
        .values
        .iter()
        .find(|(k, _)| k == "t60")
        .map(|(_, v)| v.clone());
    assert_eq!(first.as_deref(), Some("0.92 s"));
    r.app.engine.note_off(r.track, 72);
    let mut frames = 0;
    while !r.hits().lit.is_empty() && frames < 1200 {
        r.idle(20);
        frames += 20;
    }
    assert!(r.hits().lit.is_empty(), "dark when the note has rung out");
    assert!(
        r.value("note").starts_with("C5"),
        "the plan keeps the last note"
    );

    let kb = r.hits().keyboard;
    let at = egui::pos2(kb.left() + kb.width() * 0.5, kb.bottom() - 4.0);
    r.frame(vec![egui::Event::PointerMoved(at)]);
    r.button(at, true);
    r.idle(6);
    assert_eq!(r.app.inst.held.len(), 1, "a key held");
    r.button(at, false);
    r.idle(2);
    assert!(r.app.inst.held.is_empty(), "let go");
}

#[test]
fn classic_is_chosen_from_the_menu_and_kept() {
    let _turn = turn();
    let mut r = Rig::new();
    let window = egui::Rect::from_min_size(
        r.hits().plan.min - egui::vec2(12.0, 34.0),
        egui::vec2(1040.0, 680.0),
    );
    choose_face(&mut r, window, "Classic");
    assert_eq!(r.view(), Some("classic"));
    assert!(!fides::plan::on());
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"fides\""), "{kept}");
    r.app.inst.fides.hits.plan = egui::Rect::NOTHING;
    r.idle(3);
    assert!(
        !r.hits().plan.is_positive(),
        "the classic cards, not the plan"
    );
    choose_face(&mut r, window, "Plan");
    assert_eq!(r.view(), Some("plan"));
    assert!(fides::plan::on());
    r.idle(3);
    assert!(r.hits().plan.is_positive());
}

/// Open the editor's ⋯ menu by clicking its key, and click the row that says `row`.
fn choose_face(r: &mut Rig, window: egui::Rect, row: &str) {
    let header =
        egui::Rect::from_min_max(window.min, egui::pos2(window.right(), window.top() + 28.0));
    let keys = r.said(header);
    let more = *keys
        .get("More")
        .unwrap_or_else(|| panic!("no ⋯ key in the header: {:?}", keys.keys()));
    r.click(more);
    r.idle(3);
    assert_eq!(
        r.app.inst.popup,
        cantus_ui::views::inst::Popup::More,
        "the key opened the menu"
    );
    let rows = r.said(egui::Rect::from_min_max(
        egui::pos2(window.left(), window.top()),
        egui::pos2(window.right() + 200.0, window.top() + 400.0),
    ));
    let at = *rows
        .get(row)
        .unwrap_or_else(|| panic!("no {row} in the menu: {:?}", rows.keys()));
    r.click(at);
    r.idle(3);
}
