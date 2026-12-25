//! Gravis's bass face end to end (round 51, ADR 0190; `docs/round51/faces5.md`), on the boot
//! path: an app made by `CantusApp::assemble` with the real engine handle and processor, a
//! Gravis on a track with its demo's five-string J bass, its editor opened as a user opens
//! it, Play view.
//!
//! - The bass face is the Play view's face: the bass from above to scale, the comb of what
//!   the pickups hear (the model's own law), the faceplate; every control of the classic
//!   Play view is on it.
//! - A note played through the real engine lights its string from the bridge to the finger,
//!   names its fret, lights its key, and the comb is drawn for its length; the glass keeps
//!   it when the note has rung out.
//! - The pluck and both pickups drag along the string (one undo step each) and the comb
//!   follows.
//! - Each engine wears its own layout: the 808's hit with its drop and time handles, the
//!   synth's filter with its handle (cutoff and resonance in one undo step) and its accent
//!   sweep's switch.
//! - *Classic* is chosen from the ⋯ menu and kept in the settings, and back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::Files;
use cantus_ui::views::inst::{bass, View};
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
        cantus_ui::views::fx::unit_view::set_view("gravis", bass::amp::NEW);
        let mut p = Project::new("Gravis");
        let mut t = p.make_track("Bass");
        t.strip = Some(p.strips[0].id);
        t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Bass));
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
        // The board's instrument: the demo's five-string J bass.
        cantus_ui::views::inst::demo_setup(&mut r.app, track, InstrumentKind::Bass);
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

    fn hits(&self) -> &bass::amp::Hits {
        &self.app.inst.gravis.hits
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
            .get("gravis")
            .map(String::as_str)
    }

    /// Play `note` until the engine reports it, a few frames on.
    fn play(&mut self, note: u8) {
        self.app.engine.note_on(self.track, note, 100);
        self.idle(8);
    }

    /// Let `note` go and wait until the face is dark.
    fn release(&mut self, note: u8) {
        self.app.engine.note_off(self.track, note);
        let mut frames = 0;
        while !self.hits().lit.is_empty() && frames < 2400 {
            self.idle(20);
            frames += 20;
        }
        assert!(
            self.hits().lit.is_empty(),
            "dark when the note has rung out"
        );
    }
}

/// `a` and `b` differ somewhere by more than a tenth of a dB.
fn differ(a: &[f32], b: &[f32]) -> bool {
    a.len() != b.len() || a.iter().zip(b).any(|(x, y)| (x - y).abs() > 0.1)
}

/// The board's points to the screen's: the glass is 1 011 board points wide inside its edge.
fn k_of(r: &Rig) -> f32 {
    r.hits().glass.width() / 1011.0
}

#[test]
fn the_bass_face_shows_the_instrument_and_keeps_every_control() {
    let _turn = turn();
    let r = Rig::new();
    assert!(bass::amp::on(), "a new install wears the bass face");
    assert!(r.hits().glass.is_positive(), "the glass drawn");
    assert!(
        (k_of(&r) - 1.0).abs() < 0.02,
        "the board at 100 %: {}",
        k_of(&r)
    );
    // Its words are the instrument's: five strings on the demo's neck, the pluck and the
    // pickups where its parameters put them.
    let facts = r.value("facts");
    assert!(facts.starts_with("5 strings \u{b7} "), "{facts}");
    assert!(
        facts.contains(" mm \u{b7} ") && facts.contains("10th partial"),
        "{facts}"
    );
    assert_eq!(
        r.value("pluck"),
        format!("Pluck {:.0} mm", r.get("str.pluck"))
    );
    assert_eq!(r.value("pu1"), format!("Bridge {:.0} mm", r.get("str.pu1")));
    assert_eq!(r.value("pu2"), format!("Neck {:.0} mm", r.get("str.pu2")));
    assert_eq!(r.value("now"), "No note");
    // The comb: 24 partials by the law, the loudest at 0 dB, none under the floor.
    let comb = r.hits().partials.clone();
    assert_eq!(comb.len(), 24);
    let top = comb.iter().copied().fold(f32::MIN, f32::max);
    assert!(top.abs() < 1e-3, "{comb:?}");
    assert!(comb.iter().all(|d| *d >= -48.0), "{comb:?}");
    // The inventory: every control of the classic Play view, here.
    let mut want: Vec<String> = [
        "engine=0",
        "engine=1",
        "engine=2",
        "mode=0",
        "mode=1",
        "mode=2",
        "str.bright",
        "str.buzz",
        "str.hardness",
        "str.mute",
        "str.noise",
        "str.sustain",
        "str.release",
        "str.pu1_level",
        "str.pu2_level",
        "str.tone",
        "drive",
        "sub.level",
        "glide",
        "handle.pluck",
        "handle.pu1",
        "handle.pu2",
        "menu.macros",
        "menu.mods",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    for key in ["str.type", "str.technique", "drive.type"] {
        want.extend((0..4).map(|i| format!("{key}={i}")));
    }
    let names = r.names();
    let missing: Vec<&String> = want.iter().filter(|w| !names.contains(w)).collect();
    assert!(
        missing.is_empty(),
        "not on the face: {missing:?}\n{names:?}"
    );
    assert!(names.iter().any(|n| n.starts_with("macro")), "{names:?}");
    assert!(names.iter().any(|n| n.starts_with("src.")), "{names:?}");
}

#[test]
fn a_note_lights_its_string_to_the_finger_and_the_comb_follows_it() {
    let _turn = turn();
    let mut r = Rig::new();
    assert!(r.hits().lit.is_empty(), "nothing sounds at rest");
    let at_rest = r.hits().partials.clone();
    // F2 is no open string of the five-string: it is fretted.
    r.play(41);
    let now = r.value("now");
    assert!(now.starts_with("F2 \u{b7} 87.31 Hz \u{b7} fret "), "{now}");
    assert!(r.hits().lit.contains(&41), "F2 lit on the keyboard");
    let played = r.app.inst.gravis.last.expect("the note kept");
    assert!(played.fret >= 1.0, "{played:?}");
    let comb = r.hits().partials.clone();
    assert!(differ(&comb, &at_rest), "the comb of the shorter string");
    r.release(41);
    assert_eq!(r.value("now"), "No note");
    assert_eq!(
        r.app.inst.gravis.last,
        Some(played),
        "the glass keeps the note"
    );
    assert!(!differ(&r.hits().partials, &comb), "and its comb");

    // The face's keyboard plays too.
    let kb = r.hits().keyboard;
    let at = egui::pos2(kb.left() + kb.width() * 0.3, kb.bottom() - 4.0);
    r.frame(vec![egui::Event::PointerMoved(at)]);
    r.button(at, true);
    r.idle(6);
    assert_eq!(r.app.inst.held.len(), 1, "a key held");
    r.button(at, false);
    r.idle(2);
    assert!(r.app.inst.held.is_empty(), "let go");
}

#[test]
fn the_pluck_and_the_pickups_drag_along_the_string_one_undo_step_each() {
    let _turn = turn();
    let mut r = Rig::new();
    let k = k_of(&r);
    // 0.862 board points a mm: the bass is drawn to scale.
    for (handle, key, mm) in [
        ("handle.pluck", "str.pluck", 30.0f32),
        ("handle.pu1", "str.pu1", 20.0),
        ("handle.pu2", "str.pu2", -25.0),
    ] {
        let before = r.get(key);
        let comb = r.hits().partials.clone();
        let at = r.control(handle).center();
        r.drag(at, egui::vec2(mm * 0.862 * k, 0.0));
        let after = r.get(key);
        assert!(
            (after - (before + mm)).abs() <= 1.0,
            "{key}: {before} → {after}, {mm} mm"
        );
        assert!(differ(&r.hits().partials, &comb), "{key}: the comb follows");
        let word = if key == "str.pluck" {
            "pluck"
        } else if key == "str.pu1" {
            "pu1"
        } else {
            "pu2"
        };
        assert!(
            r.value(word).ends_with(&format!(" {after:.0} mm")),
            "{}",
            r.value(word)
        );
        r.app.undo();
        r.idle(2);
        assert_eq!(r.get(key), before, "{key}: one undo step");
        assert!(!differ(&r.hits().partials, &comb), "{key}: the comb back");
    }
    // A knob of the faceplate, one step too.
    let before = r.get("str.tone");
    let knob = r.control("str.tone");
    r.drag(knob.center() - egui::vec2(0.0, 30.0), egui::vec2(0.0, 40.0));
    assert!(r.get("str.tone") < before - 0.05, "Tone turned down");
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("str.tone"), before, "one undo step");
    // A pilot lamp: Flatwound.
    r.click(r.control("str.type=2").center());
    assert_eq!(r.get("str.type"), 2.0);
    r.app.undo();
    r.idle(2);
}

#[test]
fn each_engine_wears_its_own_layout() {
    let _turn = turn();
    let mut r = Rig::new();
    let k = k_of(&r);
    // The 808: the hit as it plays, its harmonics, its envelope and pitch knobs.
    r.click(r.control("engine=0").center());
    assert_eq!(r.get("engine"), 0.0);
    r.idle(2);
    for name in [
        "handle.drop",
        "handle.time",
        "808.decay",
        "808.pitch",
        "808.knock",
        "808.harmonics",
    ] {
        assert!(r.hits().control(name).is_some(), "{name}: {:?}", r.names());
    }
    assert!(
        r.hits().control("handle.pluck").is_none(),
        "the String's glass gone"
    );
    assert_eq!(r.hits().partials.len(), 8, "the 808's harmonics");
    assert!(
        r.value("facts").starts_with("A1 \u{b7} 55.00 Hz"),
        "{}",
        r.value("facts")
    );
    let before = r.get("808.pitch_time");
    let at = r.control("handle.time").center();
    r.drag(at, egui::vec2(60.0 * k, 0.0));
    assert!(r.get("808.pitch_time") > before + 5.0, "the drop slower");
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("808.pitch_time"), before, "one undo step");
    let before = r.get("808.pitch");
    let at = r.control("handle.drop").center();
    r.drag(at, egui::vec2(0.0, -20.0 * k));
    assert!(r.get("808.pitch") > before + 1.0, "the drop higher");
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("808.pitch"), before, "one undo step");
    r.play(33);
    assert!(r.value("now").starts_with("A1"), "{}", r.value("now"));
    r.release(33);

    // The synth: the filter and the wave through it.
    r.click(r.control("engine=1").center());
    assert_eq!(r.get("engine"), 1.0);
    r.idle(2);
    for name in [
        "handle.filter",
        "syn.cutoff",
        "syn.reso",
        "syn.accent_sweep",
        "syn.unison",
        "syn.wave=0",
        "syn.filter=1",
    ] {
        assert!(r.hits().control(name).is_some(), "{name}: {:?}", r.names());
    }
    let (cutoff, reso) = (r.get("syn.cutoff"), r.get("syn.reso"));
    let at = r.control("handle.filter").center();
    r.drag(at, egui::vec2(80.0 * k, -15.0 * k));
    assert!(r.get("syn.cutoff") > cutoff * 1.3, "the cutoff up");
    assert!(r.get("syn.reso") > reso, "the resonance up");
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("syn.cutoff"), cutoff, "one undo step: the cutoff");
    assert_eq!(r.get("syn.reso"), reso, "and the resonance");
    let sweep = r.get("syn.accent_sweep");
    r.click(r.control("syn.accent_sweep").center());
    assert_ne!(r.get("syn.accent_sweep"), sweep, "the sweep switched");
    r.app.undo();
    r.idle(2);
    let rest = r.hits().partials.clone();
    r.play(33);
    assert!(r.value("facts").contains("ms into"), "{}", r.value("facts"));
    assert!(
        differ(&r.hits().partials, &rest),
        "the harmonics through the filter now"
    );
    r.release(33);
}

#[test]
fn classic_is_chosen_from_the_menu_and_kept() {
    let _turn = turn();
    let mut r = Rig::new();
    let k = k_of(&r);
    let window = egui::Rect::from_min_size(
        r.hits().glass.min - egui::vec2(14.5, 70.5) * k,
        egui::vec2(1040.0, 708.0) * k,
    );
    choose_face(&mut r, window, "Classic");
    assert_eq!(r.view(), Some("classic"));
    assert!(!bass::amp::on());
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"gravis\""), "{kept}");
    r.app.inst.gravis.hits.glass = egui::Rect::NOTHING;
    r.idle(3);
    assert!(
        !r.hits().glass.is_positive(),
        "the classic cards, not the bass face"
    );
    choose_face(&mut r, window, "The bass");
    assert_eq!(r.view(), Some("bass"));
    assert!(bass::amp::on());
    r.idle(3);
    assert!(r.hits().glass.is_positive());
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

/// A macro's value typed: «35» is 35 % (the cell reads what is typed in the macro's unit, a
/// percentage; it once set 100 %).
#[test]
fn a_macro_typed_35_is_35_percent() {
    let _turn = turn();
    let mut r = Rig::new();
    let names = r.names();
    let key = names
        .iter()
        .find(|n| n.starts_with("macro") && n[5..].parse::<u8>().is_ok())
        .cloned()
        .unwrap_or_else(|| panic!("a macro on the face: {names:?}"));
    let cell = r.control(&key);
    // The macro's knob: the cell's left part (its name and value stand to the right).
    let knob = egui::pos2(cell.left() + cell.height() * 0.5, cell.center().y);
    r.type_into(knob, "35");
    let v = r.get(&key);
    assert!((v - 0.35).abs() < 0.006, "35 typed into {key} set {v}");
    assert_eq!(r.value(&key), "35 %");
}

/// A cell with a unit of its own (Release, in ms) reads what is typed in that unit, as it did
/// before a macro's typing went through its readout: the shared path has not moved.
#[test]
fn a_value_typed_into_a_cell_with_its_unit_is_read_in_it() {
    let _turn = turn();
    let mut r = Rig::new();
    let at = r.control("str.release").center();
    r.type_into(at, "300");
    let v = r.get("str.release");
    assert!((v - 300.0).abs() < 0.5, "300 typed into Release set {v}");
    r.type_into(at, "45 ms");
    let v = r.get("str.release");
    assert!((v - 45.0).abs() < 0.5, "45 ms typed into Release set {v}");
}
