//! Organum's console face end to end (round 51, ADR 0190; `docs/round51/faces7.md`), on the
//! boot path: an app made by `CantusApp::assemble` with the real engine handle and
//! processor, an Organum on a track with its demo's jazz trio, its editor opened as a user
//! opens it, Play view.
//!
//! - The console is the Play view's face; every control of the classic Play view is on it.
//! - A drawbar dragged to a stop is one undo step, and «What it sounds on a C4» follows it
//!   by the drawbar law; the percussion's harmonic, its level and the 1′ it takes too.
//! - The tabs, the pilots, the selector, the rotary's handles and the dials set what they
//!   name; a macro and a dial are typed in their unit.
//! - A drag on each kind of control is one entry in the undo history; a double-click takes
//!   each to its default, one entry again.
//! - A note through the real engine strikes the percussion and turns the rotors, which stand
//!   when it is over; Stop runs them down on the face.
//! - While the processor's own output carries the note, what the face shows moving is what
//!   the engine reads: the rotors, the percussion, the scanner's pickup.
//! - The expression pedal and the mod wheel take the Swell's place and the speed's, and both
//!   say so: a dot at the value in force, and why in the help line.
//! - The keyboard plays. *Classic* is chosen from the ⋯ menu and kept, and back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::inst::organ::tel;
use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::Files;
use cantus_ui::views::inst::organ::console;
use cantus_ui::views::inst::View;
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
    /// The processor's last block, its highest sample.
    out: f32,
}

/// A drawbar's stop to the next, in board points.
const STEP: f32 = 24.5;

const SIZE: egui::Vec2 = egui::Vec2::new(1700.0, 1100.0);

impl Rig {
    fn new() -> Rig {
        cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
        cantus_ui::views::fx::unit_view::set_view(console::UNIT, console::NEW);
        let mut p = Project::new("Organum");
        let mut t = p.make_track("Organ");
        t.strip = Some(p.strips[0].id);
        t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Organ));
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
            out: 0.0,
        };
        // The board's instrument: the demo's jazz trio, the rotors fast.
        cantus_ui::views::inst::demo_setup(&mut r.app, track, InstrumentKind::Organ);
        // The engine plays here: no demo telemetry.
        r.app.inst.injected = None;
        r.app.open_inst_editor(track);
        r.app.inst.view = View::Play;
        r.idle(6);
        r
    }

    fn frame(&mut self, events: Vec<egui::Event>) {
        self.frame_mods(events, egui::Modifiers::NONE);
    }

    /// One frame with `events`, the modifiers held first (as egui-winit sends them).
    fn frame_mods(&mut self, mut events: Vec<egui::Event>, modifiers: egui::Modifiers) {
        events.insert(0, egui::Event::ModifiersChanged(modifiers));
        let mut buf = vec![0f32; 800 * 2];
        self.proc_.process(&mut buf, 2);
        self.out = buf.iter().fold(0.0, |m, s| m.max(s.abs()));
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

    /// Ctrl+click at `at` (the cell's typing field opens), `text` typed and Enter.
    fn type_into(&mut self, at: egui::Pos2, text: &str) {
        let cmd = egui::Modifiers::COMMAND;
        self.frame_mods(vec![egui::Event::PointerMoved(at)], cmd);
        for pressed in [true, false] {
            let ev = egui::Event::PointerButton {
                pos: at,
                button: egui::PointerButton::Primary,
                pressed,
                modifiers: cmd,
            };
            self.frame_mods(vec![ev], cmd);
        }
        self.idle(2);
        for ch in text.chars() {
            self.frame(vec![egui::Event::Text(ch.to_string())]);
        }
        for pressed in [true, false] {
            self.frame(vec![egui::Event::Key {
                key: egui::Key::Enter,
                physical_key: None,
                pressed,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }]);
        }
        self.idle(3);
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

    fn hits(&self) -> &console::Hits {
        &self.app.inst.organ.console.hits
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
            .replace('\u{a0}', " ")
    }

    fn get(&self, key: &str) -> f32 {
        self.app.native_of(self.track).unwrap().get(key)
    }

    /// How many steps the project's undo history holds.
    fn steps(&self) -> usize {
        self.app.bus.history().len()
    }

    fn set(&mut self, key: &str, v: f32) {
        self.app.set_inst_value(self.track, key, v, false);
        self.idle(2);
        assert_eq!(self.get(key), v, "{key} set");
    }

    fn default_of(&self, key: &str) -> f32 {
        InstrumentKind::Organ.param(key).unwrap().default
    }

    /// Two quick clicks at `at`.
    fn double_click(&mut self, at: egui::Pos2) {
        // 0.7 s first: egui counts a click as the third of a triple, not the second of a double,
        // when the click before the last one came within 0.6 s, wherever it was.
        self.idle(42);
        self.frame(vec![egui::Event::PointerMoved(at)]);
        for _ in 0..2 {
            self.button(at, true);
            self.button(at, false);
        }
        self.idle(2);
    }

    /// Controller `cc` at `value` from a keyboard, to the track chosen, by the engine's
    /// messages (a handle with no device has no port's queue).
    fn controller(&mut self, cc: u8, value: u8) {
        let ev = cantus_engine::MidiEvent {
            status: 0xB0,
            data1: cc,
            data2: value,
        };
        let midi = cantus_engine::EngineMessage::Midi(ev);
        self.app.engine.send(midi);
        self.idle(6);
    }

    /// What the help line says of the value under the pointer at `at`.
    fn told(&mut self, at: egui::Pos2) -> String {
        self.frame(vec![egui::Event::PointerMoved(at)]);
        self.idle(2);
        let said = cantus_ui::kit::hint::read(&self.ctx, |h| h.map(|h| h.value.clone()));
        self.frame(vec![egui::Event::PointerGone]);
        said.unwrap_or_default().replace('\u{a0}', " ")
    }

    /// The middle of the vibrato's selector.
    fn selector(&self) -> egui::Pos2 {
        self.control("vib").min + egui::vec2(52.0, 46.0) * self.k()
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
            .get(console::UNIT)
            .map(String::as_str)
    }

    /// The board's points to the screen's.
    fn k(&self) -> f32 {
        self.hits().board.width() / 1040.0
    }

    fn turning(&self) -> console::Turning {
        self.app.inst.organ.console.turning.expect("drawn")
    }

    /// The project's undo, and the face after it.
    fn undo(&mut self) {
        self.app.undo();
        self.idle(2);
    }

    /// Wait until `done`, up to `secs` of the engine's time.
    fn until(&mut self, secs: usize, what: &str, done: impl Fn(&Rig) -> bool) {
        for _ in 0..secs * 6 {
            if done(self) {
                return;
            }
            self.idle(10);
        }
        panic!("{what}: not in {secs} s; {:?}", self.turning());
    }
}

fn near(a: Option<f32>, b: f32) -> bool {
    a.is_some_and(|a| (a - b).abs() < 0.05)
}

#[test]
fn the_console_shows_the_instrument_and_keeps_every_control() {
    let _turn = turn();
    let r = Rig::new();
    assert!(console::on(), "a new install wears the console");
    assert!(r.hits().board.is_positive(), "the board drawn");
    assert!((r.k() - 1.0).abs() < 0.02, "the board at 100 %: {}", r.k());
    assert_eq!(r.value("registration"), "88 8000 000");
    assert_eq!(r.value("sound"), "What it sounds on a C4");
    assert!(
        r.value("percussion")
            .starts_with("Decay to \u{2212}60 dB in "),
        "{}",
        r.value("percussion")
    );
    let mut want: Vec<String> = (1..=9).map(|i| format!("u{i}")).collect();
    for key in ["perc.harm", "perc.decay", "perc.vol"] {
        want.extend((0..2).map(|i| format!("{key}={i}")));
    }
    want.extend((0..3).map(|i| format!("rot.speed={i}")));
    want.extend((1..=4).map(|i| format!("macro{i}")));
    want.extend(
        [
            "perc",
            "perc.steal",
            "rot.out",
            "vib",
            "vib.upper",
            "vib.lower",
            "swell",
            "drive",
            "click",
            "bright",
            "leak",
            "click.rel",
            "lvl.upper",
            "lvl.lower",
            "gain",
            "handle.mic_l",
            "handle.mic_r",
            "handle.brake",
            "menu.macros",
            "menu.mods",
            "src.mw",
            "src.expr",
            "src.at",
            "src.sus",
        ]
        .map(String::from),
    );
    let names = r.names();
    let missing: Vec<&String> = want.iter().filter(|w| !names.contains(w)).collect();
    assert!(
        missing.is_empty(),
        "not on the face: {missing:?}\n{names:?}"
    );
    // The sources' chips on the macros' middle line, clear of their menu's key and of one
    // another.
    let middle = r.control("macro1").center().y;
    let mut left = r.control("menu.mods").right();
    for tag in ["src.mw", "src.expr", "src.at", "src.sus"] {
        let chip = r.control(tag);
        assert!((chip.center().y - middle).abs() < 0.6, "{tag}: {chip:?}");
        assert!(chip.left() > left + 5.0, "{tag}: {chip:?} after {left}");
        left = chip.right();
    }
}

#[test]
fn a_drawbar_dragged_is_one_step_and_the_chart_follows_the_law() {
    let _turn = turn();
    let mut r = Rig::new();
    let drop = r.get("perc.drop");
    let c = r.hits().columns;
    assert!(near(c[2].bar_db, 0.0) && near(c[2].heard_db, drop), "{c:?}");
    assert_eq!(c[3].bar_db, None, "the 4\u{2032} pushed in");
    assert!(
        near(c[4].perc_db, 0.0),
        "the 3rd harmonic at the 2\u{2154}\u{2032}"
    );
    assert!(c[8].taken, "the percussion takes the 1\u{2032}");
    // The 4′ from the rail to its sixth stop, by its tip.
    let (k, slot) = (r.k(), r.control("u4"));
    let tip = egui::pos2(slot.center().x, slot.top() + 24.0 * k);
    r.drag(tip, egui::vec2(0.0, 6.0 * STEP * k));
    assert_eq!(r.get("u4"), 6.0);
    assert_eq!(r.value("registration"), "88 8600 000");
    assert!(
        near(r.hits().columns[3].bar_db, -6.0),
        "8 is 0 dB, 3 dB a step"
    );
    r.undo();
    assert_eq!(r.get("u4"), 0.0, "one undo step");
    assert_eq!(r.hits().columns[3].bar_db, None);
    // A click on a stop pulls the bar there.
    r.click(tip + egui::vec2(0.0, 3.0 * STEP * k));
    assert_eq!(r.get("u4"), 3.0);
    assert!(near(r.hits().columns[3].bar_db, -15.0));
    r.undo();
    assert_eq!(r.get("u4"), 0.0);
}

#[test]
fn the_tabs_the_pilots_and_the_selector_set_what_they_name() {
    let _turn = turn();
    let mut r = Rig::new();
    // The percussion's harmonic: the 2nd stands in the 4′'s column.
    r.click(r.control("perc.harm=0").center());
    assert_eq!(r.get("perc.harm"), 0.0);
    let c = r.hits().columns;
    assert!(near(c[3].perc_db, 0.0) && c[4].perc_db.is_none(), "{c:?}");
    r.undo();
    assert_eq!(r.get("perc.harm"), 1.0, "one undo step");
    // Soft: its own level, and the drawbars whole.
    r.click(r.control("perc.vol=1").center());
    let c = r.hits().columns;
    assert!(near(c[4].perc_db, r.get("perc.soft")), "{c:?}");
    assert!(near(c[2].heard_db, 0.0), "{c:?}");
    r.undo();
    r.click(r.control("perc.steal").center());
    assert_eq!(r.get("perc.steal"), 0.0);
    assert!(!r.hits().columns[8].taken);
    r.undo();
    // The pilots.
    r.click(r.control("perc").center());
    assert_eq!(r.get("perc"), 0.0);
    let c = r.hits().columns;
    assert!(c.iter().all(|c| c.perc_db.is_none()), "{c:?}");
    r.undo();
    r.click(r.control("rot.out").center());
    assert_eq!(r.get("rot.out"), 1.0, "the rotary taken off the output");
    r.undo();
    assert_eq!(r.get("rot.out"), 0.0);
    // The selector: its fourth stop, C1, up and right of its middle.
    assert!(
        r.value("scanner").starts_with("C3: "),
        "{}",
        r.value("scanner")
    );
    assert_eq!(r.hits().pickup, None, "no manual goes through it");
    let (k, middle) = (r.k(), r.selector());
    let a = (150.0f32 + 3.0 * 48.0).to_radians();
    r.click(middle + egui::vec2(a.cos(), a.sin()) * 27.0 * k);
    assert_eq!(r.get("vib"), 3.0);
    let says = r.value("scanner");
    assert!(says.starts_with("C1: sweeps 0.22 ms"), "{says}");
    r.undo();
    assert_eq!(r.get("vib"), 5.0, "one undo step");
    r.click(r.control("vib.upper").center());
    assert_eq!(r.get("vib.upper"), 1.0);
    assert!(
        r.hits().pickup.is_some(),
        "the upper manual goes through it"
    );
    r.undo();
}

#[test]
fn the_rotary_s_handles_move_the_microphones_and_the_brake() {
    let _turn = turn();
    let mut r = Rig::new();
    let k = r.k();
    let (spread, dist, brake) = (r.get("rot.spread"), r.get("rot.dist"), r.get("rot.brake"));
    let mic = r.control("handle.mic_r");
    let at = mic.min + egui::vec2(9.0, 9.0) * k;
    r.drag(at, egui::vec2(-20.0, 12.0) * k);
    assert!(r.get("rot.spread") < spread, "the pair closer: {spread}");
    assert!(r.get("rot.dist") > dist, "and further out: {dist}");
    r.undo();
    assert_eq!(
        (r.get("rot.spread"), r.get("rot.dist")),
        (spread, dist),
        "one undo step"
    );
    let horn = r.control("handle.brake").center();
    r.drag(horn, egui::vec2(30.0 * k, 0.0));
    assert_ne!(r.get("rot.brake"), brake);
    r.undo();
    assert_eq!(r.get("rot.brake"), brake, "one undo step");
    // A dial, one step too.
    let drive = r.get("drive");
    let dial = r.control("drive").center();
    r.drag(dial, egui::vec2(0.0, -40.0));
    assert!(r.get("drive") > drive + 0.05);
    r.undo();
    assert_eq!(r.get("drive"), drive, "one undo step");
}

/// The two numbers a microphone's handle moves were set one after the other: a slanted drag
/// left an undo step at every frame.
#[test]
fn a_drag_on_each_kind_of_control_is_one_step() {
    let _turn = turn();
    let mut r = Rig::new();
    let k = r.k();
    let bar = r.control("u4");
    let bar = egui::pos2(bar.center().x, bar.top() + 24.0 * k);
    let mic = |r: &Rig, side: &str| r.control(side).min + egui::vec2(9.0, 9.0) * k;
    // Round the selector, from a stop to the ones over it.
    let a = 150.0f32.to_radians();
    let stop = r.selector() + egui::vec2(a.cos(), a.sin()) * 24.0 * k;
    let drags: [(&str, egui::Pos2, egui::Vec2, &[&str]); 7] = [
        ("a drawbar", bar, egui::vec2(0.0, 7.0 * STEP * k), &["u4"]),
        (
            "a dial",
            r.control("drive").center(),
            egui::vec2(0.0, -60.0),
            &["drive"],
        ),
        (
            "a macro",
            r.control("macro1").center(),
            egui::vec2(0.0, -60.0),
            &["macro1"],
        ),
        ("the selector", stop, egui::vec2(18.0, -30.0) * k, &["vib"]),
        (
            "the left microphone",
            mic(&r, "handle.mic_l"),
            egui::vec2(20.0, 14.0) * k,
            &["rot.spread", "rot.dist"],
        ),
        (
            "the right microphone",
            mic(&r, "handle.mic_r"),
            egui::vec2(-20.0, 14.0) * k,
            &["rot.spread", "rot.dist"],
        ),
        (
            "the brake",
            r.control("handle.brake").center(),
            egui::vec2(30.0, 0.0) * k,
            &["rot.brake"],
        ),
    ];
    for (what, from, by, keys) in drags {
        let was: Vec<f32> = keys.iter().map(|key| r.get(key)).collect();
        let steps = r.steps();
        r.drag(from, by);
        for (key, was) in keys.iter().zip(&was) {
            assert_ne!(r.get(key), *was, "{what}: {key} moved");
        }
        assert_eq!(r.steps(), steps + 1, "{what}: one step");
        r.undo();
        let now: Vec<f32> = keys.iter().map(|key| r.get(key)).collect();
        assert_eq!(now, was, "{what}: one undo takes it back");
        r.idle(30);
    }
}

/// (Tabs, pilots and the two «Through it» keys are switches: a click is all they take.)
#[test]
fn a_double_click_on_each_kind_of_control_takes_its_default() {
    let _turn = turn();
    let mut r = Rig::new();
    let k = r.k();
    // Where the bar stands, so that the first of the two clicks moves nothing.
    r.set("u4", 5.0);
    let bar = r.control("u4");
    let bar = egui::pos2(bar.center().x, bar.top() + (24.0 + 5.0 * STEP) * k);
    r.set("drive", 0.77);
    r.set("macro1", 0.4);
    r.set("vib", 1.0);
    r.set("rot.brake", 200.0);
    r.set("rot.spread", 33.0);
    r.set("rot.dist", 151.0);
    let mic = r.control("handle.mic_l").min + egui::vec2(9.0, 9.0) * k;
    let places: [(&str, egui::Pos2, &[&str]); 6] = [
        ("a drawbar", bar, &["u4"]),
        ("a dial", r.control("drive").center(), &["drive"]),
        ("a macro", r.control("macro1").center(), &["macro1"]),
        // Its very middle: a click there points at no stop.
        ("the selector", r.selector(), &["vib"]),
        ("a microphone", mic, &["rot.spread", "rot.dist"]),
        (
            "the brake",
            r.control("handle.brake").center(),
            &["rot.brake"],
        ),
    ];
    for (what, at, keys) in places {
        for key in keys {
            assert_ne!(r.get(key), r.default_of(key), "{what}: {key} away from it");
        }
        let steps = r.steps();
        r.double_click(at);
        for key in keys {
            assert_eq!(r.get(key), r.default_of(key), "{what}: {key}");
        }
        assert_eq!(r.steps(), steps + 1, "{what}: one step");
    }
}

#[test]
fn what_is_typed_is_read_in_its_unit() {
    let _turn = turn();
    let mut r = Rig::new();
    r.type_into(r.control("macro1").center(), "35");
    assert!(
        (r.get("macro1") - 0.35).abs() < 0.006,
        "{}",
        r.get("macro1")
    );
    assert_eq!(r.value("macro1"), "35 %");
    r.type_into(r.control("click").center(), "-12");
    assert!((r.get("click") + 12.0).abs() < 0.05, "{}", r.get("click"));
    assert!(
        r.value("click").starts_with("\u{2212}12"),
        "{}",
        r.value("click")
    );
    r.type_into(r.control("swell").center(), "80");
    assert!((r.get("swell") - 0.8).abs() < 0.006, "{}", r.get("swell"));
}

#[test]
fn a_note_strikes_the_percussion_and_turns_the_rotors_until_it_is_over() {
    let _turn = turn();
    let mut r = Rig::new();
    let fast = r.get("rot.horn_fast");
    // The drum's own rise is seconds long: a quick one, not to wait for it.
    r.app.set_inst_value(r.track, "rot.drum_up", 0.5, false);
    r.until(60, "the rotors up to speed", |r| {
        let t = r.turning();
        (t.horn_rpm - t.horn_to).abs() < 0.4 && (t.drum_rpm - t.drum_to).abs() < 0.4
    });
    assert!((r.turning().horn_to - fast).abs() < 0.5, "Fast is chosen");
    assert_eq!(r.hits().percussion, None, "nothing struck");
    // At rest the face is still, though the engine's rotors go on turning.
    r.idle(4);
    let still = r.turning();
    let engine = r.app.inst_telemetry()[tel::HORN_ANGLE];
    r.idle(5);
    assert_ne!(r.app.inst_telemetry()[tel::HORN_ANGLE], engine);
    let t = r.turning();
    assert_eq!(
        (t.horn, t.drum, t.scanner),
        (still.horn, still.drum, still.scanner)
    );
    // C5 on the upper manual: the percussion strikes and falls, the rotors are seen to turn.
    r.app.engine.note_on(r.track, 72, 100);
    r.idle(5);
    let struck = r.hits().percussion.expect("struck");
    let horn = r.turning().horn;
    r.idle(12);
    let later = r.hits().percussion.unwrap_or(0.0);
    assert!(later < struck, "falling: {struck} \u{2192} {later}");
    assert_ne!(r.turning().horn, horn, "the horn turns");
    r.app.engine.note_off(r.track, 72);
    r.until(20, "still again", |r| {
        let t = r.app.inst_telemetry();
        t[0] == 0.0 && t[tel::PEAK_L].max(t[tel::PEAK_R]) < 1e-5 && t[tel::PERC] < 1e-3
    });
    r.idle(2);
    let horn = r.turning().horn;
    r.idle(7);
    assert_eq!(r.turning().horn, horn, "still when it is over");
    // Stop, with nothing sounding: the face shows them run down.
    r.click(r.control("rot.speed=0").center());
    r.idle(6);
    let t = r.turning();
    assert_eq!(t.horn_to, 0.0);
    assert!(t.horn_rpm < fast - 1.0, "running down: {}", t.horn_rpm);
    assert!(
        r.value("organ.horn").ends_with("\u{2192} 0"),
        "{}",
        r.value("organ.horn")
    );
}

/// What moves on the face is the engine's word while sound comes out of the processor. The
/// face reads the telemetry the engine published before the frame, so each reading is
/// compared with what stood then.
#[test]
fn the_face_moves_from_the_engine_s_readings_while_it_sounds() {
    let _turn = turn();
    let mut r = Rig::new();
    r.set("vib.upper", 1.0);
    r.set("rot.drum_up", 0.5);
    r.until(60, "the rotors up to speed", |r| {
        let t = r.turning();
        (t.horn_rpm - t.horn_to).abs() < 0.4 && (t.drum_rpm - t.drum_to).abs() < 0.4
    });
    assert!(r.out < 1e-4, "silent before the note: {}", r.out);
    r.app.engine.note_on(r.track, 72, 100);
    r.idle(5);
    let (mut loud, mut seen) = (0.0f32, Vec::new());
    for _ in 0..24 {
        r.idle(1);
        loud = loud.max(r.out);
        let (t, now) = (r.app.inst_telemetry(), r.turning());
        assert!(t[tel::ALIVE] > 0.5 && t[tel::PEAK_L] > 0.0, "it sounds");
        assert_eq!(now.scanner, t[tel::SCANNER].clamp(0.0, 1.0));
        assert_eq!(now.horn_rpm, t[tel::HORN_RPM]);
        assert_eq!(now.drum_rpm, t[tel::DRUM_RPM]);
        assert_eq!(now.horn, t[tel::HORN_ANGLE]);
        assert_eq!(now.drum, t[tel::DRUM_ANGLE]);
        assert_eq!(r.hits().pickup, Some(now.scanner));
        let struck = Some(t[tel::PERC].min(1.0)).filter(|e| *e > 1e-3);
        assert_eq!(r.hits().percussion, struck);
        seen.push((now, t[tel::PERC]));
    }
    assert!(loud > 1e-3, "heard at the processor's output: {loud}");
    let (first, last) = (seen[0], seen[seen.len() - 1]);
    assert!(last.1 < first.1, "the percussion falls: {first:?} {last:?}");
    let moves = |of: fn(&console::Turning) -> f32| {
        let changed = seen.windows(2).filter(|w| of(&w[0].0) != of(&w[1].0));
        changed.count()
    };
    let (horn, drum) = (moves(|t| t.horn), moves(|t| t.drum));
    let scanner = moves(|t| t.scanner);
    assert!(
        horn > 6 && drum > 6 && scanner > 6,
        "of 23 frames the horn moved in {horn}, the drum in {drum}, the pickup in {scanner}"
    );
}

#[test]
fn the_console_s_keyboard_plays() {
    let _turn = turn();
    let mut r = Rig::new();
    let kb = r.hits().keyboard;
    let at = egui::pos2(kb.left() + kb.width() * 0.6, kb.bottom() - 4.0);
    r.frame(vec![egui::Event::PointerMoved(at)]);
    r.button(at, true);
    r.idle(6);
    assert_eq!(r.app.inst.held.len(), 1, "a key held");
    assert!(r.app.inst_telemetry()[0] > 0.0, "and it sounds");
    r.button(at, false);
    r.idle(2);
    assert!(r.app.inst.held.is_empty(), "let go");
}

/// The macros, the modulation and the keyboard folded from the ⋯ menu: the board closes up
/// and its cards grow into the room.
#[test]
fn what_the_menu_folds_leaves_no_hole() {
    let _turn = turn();
    let mut r = Rig::new();
    r.app.inst.keyboard = Some(false);
    r.app.inst.macros_closed = true;
    r.idle(2);
    let names = r.names();
    assert!(!names.iter().any(|n| n.starts_with("macro")), "{names:?}");
    assert!(names.iter().any(|n| n == "src.mw"), "{names:?}");
    assert!(!r.hits().keyboard.is_positive());
    r.app.inst.mods_closed = true;
    r.idle(2);
    assert!(!r.names().iter().any(|n| n.starts_with("src.")));
    r.app.inst.keyboard = Some(true);
    r.idle(2);
    assert!(r.hits().keyboard.is_positive());
    assert!(
        r.hits().board.contains_rect(r.hits().keyboard),
        "the keyboard closes up under the cards"
    );
}

#[test]
fn classic_is_chosen_from_the_menu_and_kept() {
    let _turn = turn();
    let mut r = Rig::new();
    let k = r.k();
    let window = egui::Rect::from_min_size(
        r.hits().board.min - egui::vec2(0.0, 28.0) * k,
        egui::vec2(1040.0, 680.0) * k,
    );
    choose_face(&mut r, window, "Classic");
    assert_eq!(r.view(), Some("classic"));
    assert!(!console::on());
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"organum\""), "{kept}");
    r.app.inst.organ.console.hits.board = egui::Rect::NOTHING;
    r.idle(3);
    assert!(!r.hits().board.is_positive(), "the classic cards");
    choose_face(&mut r, window, "The console");
    assert_eq!(r.view(), Some("console"));
    assert!(console::on());
    r.idle(3);
    assert!(r.hits().board.is_positive());
}

/// The words drawn in `area`: what is painted, its size, and whether its clip shows it whole.
fn drawn(r: &mut Rig, area: egui::Rect) -> Vec<(String, f32, bool)> {
    fn walk(
        s: &egui::Shape,
        clip: egui::Rect,
        area: egui::Rect,
        out: &mut Vec<(String, f32, bool)>,
    ) {
        match s {
            egui::Shape::Text(t) => {
                let ink = t.visual_bounding_rect();
                if area.contains(ink.center()) {
                    let size = t.galley.job.sections[0].format.font_id.size;
                    let whole = clip.expand(0.5).contains_rect(ink);
                    out.push((t.galley.text().to_uppercase(), size, whole));
                }
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, area, out)),
            _ => {}
        }
    }
    r.t += 1.0 / 60.0;
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SIZE)),
        time: Some(r.t),
        predicted_dt: 1.0 / 60.0,
        ..Default::default()
    };
    let at = r.hits().board.center();
    let mut shapes = Vec::new();
    let app = &mut r.app;
    let mut full = r.ctx.run_ui(input, |ui| {
        app.frame(ui);
        shapes.clear();
        if let Some(layer) = ui.ctx().layer_id_at(at) {
            ui.ctx().graphics(|g| {
                let list = g.get(layer).into_iter();
                shapes.extend(list.flat_map(|l| l.all_entries().cloned()));
            });
        }
    });
    full.textures_delta.clear();
    let mut out = Vec::new();
    for s in &shapes {
        walk(&s.shape, s.clip_rect, area, &mut out);
    }
    out
}

/// A macro's name is drawn whole and at its own size, though a longer one beside it takes
/// room from its column: the factory's four in both languages, and a longer one typed.
#[test]
fn a_macro_s_name_is_neither_cut_nor_shrunk_as_the_columns_share_the_row() {
    let _turn = turn();
    let mut r = Rig::new();
    let key = |m: usize| format!("macro{m}.name");
    let name = |r: &mut Rig, names: [&str; 4]| {
        for (m, n) in names.iter().enumerate() {
            let text = Some((*n).to_string());
            r.app.set_inst_text(r.track, &key(m + 1), text);
        }
        r.idle(3);
    };
    let own: Vec<String> = (1..=4)
        .map(|m| {
            let spec = r.app.native_of(r.track).unwrap();
            spec.text(&key(m))
                .expect("the factory names it")
                .to_string()
        })
        .collect();
    let own: [&str; 4] = std::array::from_fn(|i| own[i].as_str());
    // One letter is never made smaller: its size is a name's own.
    name(&mut r, ["A", "B", "C", "D"]);
    let at = r.control("src.macro1");
    let size = drawn(&mut r, at)[0].1;
    use cantus_ui::i18n::Locale;
    let typed = ["Drive", "Key click", "Click", "Brilliance"];
    for (locale, names) in [(Locale::En, own), (Locale::Es, own), (Locale::En, typed)] {
        cantus_ui::i18n::set_thread_locale(locale);
        name(&mut r, names);
        for (m, stored) in names.iter().enumerate() {
            let at = r.control(&format!("src.macro{}", m + 1));
            let said = cantus_ui::views::inst::macro_name(stored).to_uppercase();
            let got = drawn(&mut r, at);
            assert_eq!(got, [(said, size, true)], "{locale:?}, macro {}", m + 1);
        }
    }
    cantus_ui::i18n::set_thread_locale(Locale::En);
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

/// The playing takes a control's place and the control says so: the expression pedal turns the
/// Swell down and its knob shows the dot of the value in force; the mod wheel past half way
/// turns Slow into Fast and the dot stands on the tab in force. The help line says both.
#[test]
fn what_the_pedal_and_the_wheel_take_the_place_of_says_so() {
    let _turn = turn();
    let mut r = Rig::new();
    r.app.select_track(r.track);
    r.set("rot.speed", 1.0);
    r.set("swell", 0.8);
    r.app.engine.note_on(r.track, 60, 100);
    r.idle(8);
    assert_eq!(r.hits().live, Vec::new(), "each at its own");

    r.controller(11, 64);
    let want = 0.8 * 64.0 / 127.0;
    let live = r.hits().live.clone();
    assert_eq!(live.len(), 1, "{live:?}");
    assert_eq!(live[0].0, "swell");
    assert!((live[0].1 - want).abs() < 5e-3, "{live:?}, not {want}");
    assert_eq!(r.get("swell"), 0.8, "the knob is where it was set");
    let said = r.told(r.control("swell").center());
    assert!(said.contains("Sounding at 40"), "{said}");
    assert!(said.contains("expression pedal (CC11)"), "{said}");
    r.controller(11, 127);
    assert_eq!(r.hits().live, Vec::new(), "the pedal at its top");

    r.controller(1, 127);
    assert_eq!(r.hits().live, vec![("rot.speed".to_string(), 2.0)]);
    assert_eq!(r.get("rot.speed"), 1.0, "Slow is still the one chosen");
    let said = r.told(r.control("rot.speed=1").center());
    assert!(said.contains("Turning at Fast now"), "{said}");
    assert!(said.contains("mod wheel"), "{said}");
    r.controller(1, 0);
    assert_eq!(r.hits().live, Vec::new(), "the wheel back");
}
