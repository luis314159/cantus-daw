//! Lamina's tine face end to end (round 51, ADR 0190; `docs/round51/faces4.md`), on the boot
//! path: an app made by `CantusApp::assemble` with the real engine handle and processor, a
//! Lamina on a track with its demo's Suitcase preset, its editor opened as a user opens it,
//! Play view.
//!
//! - The tine face is the Play view's face: every number it shows comes from the instrument
//!   (the rail's knobs, the gap and offset, the hammer's strike, the lift point, the tine's
//!   length for the key by the DSP's law), and every control of the classic Play view is on
//!   it.
//! - A knob, the engine's and the tremolo's rockers, the pole piece and the lift point
//!   change the real parameter, one undo step each.
//! - A note played through the real engine redraws the glass for its key and its swing (the
//!   harmonics the pickup's law makes of it), lights it on the face's keyboard, which plays
//!   too; the glass keeps it when the note has rung out.
//! - *Classic* is chosen from the ⋯ menu and kept in the settings, and back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::Files;
use cantus_ui::views::inst::{epiano, View};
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
        cantus_ui::views::fx::unit_view::set_view("lamina", epiano::tine::NEW);
        let mut p = Project::new("Lamina");
        let mut t = p.make_track("Keys");
        t.strip = Some(p.strips[0].id);
        t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::ElectricPiano));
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
        // The board's instrument: the demo's Suitcase preset.
        cantus_ui::views::inst::demo_setup(&mut r.app, track, InstrumentKind::ElectricPiano);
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

    fn hits(&self) -> &epiano::tine::Hits {
        &self.app.inst.lamina.hits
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
            .get("lamina")
            .map(String::as_str)
    }
}

/// The face's reading of `key`, its no-break spaces as spaces.
fn plain(r: &Rig, key: &str) -> String {
    r.value(key).replace('\u{a0}', " ")
}

#[test]
fn the_tine_face_shows_the_instrument_and_keeps_every_control() {
    let _turn = turn();
    let r = Rig::new();
    assert!(epiano::tine::on(), "a new install wears the tine face");
    assert!(r.hits().glass.is_positive(), "the glass drawn");
    // Its numbers are the Suitcase preset's.
    for (key, text) in [
        ("hard", "50 %"),
        ("tine.decay", "8.00 s"),
        ("tine.bell", "\u{2212}12.0 dB"),
        ("drive", "25 %"),
        ("bass", "+0.0 dB"),
        ("treble", "+0.0 dB"),
        ("trem.rate", "4.80 Hz"),
        ("trem.depth", "55 %"),
        ("dynamics", "40 dB"),
        ("gain", "+0.2 dB"),
        ("pedal.lift", "35 %"),
        ("macro1", "0 %"),
        ("gap", "1.60 mm"),
        ("offset", "+0.60 mm"),
    ] {
        assert_eq!(plain(&r, key), text, "{key}");
    }
    // Nothing played yet: C4, its tine 64 mm by the cantilever's law, struck at 8 % of it,
    // swinging as a full-velocity strike would (2.00 mm at C4, the DSP's own estimate).
    assert_eq!(plain(&r, "note"), "C4 (261.6 Hz): a 64 mm tine");
    assert_eq!(plain(&r, "hammer"), "hammer \u{b7} 5.1 mm (8 %)");
    assert_eq!(
        plain(&r, "swing"),
        "full-velocity swing \u{b1}2.00 mm, drawn \u{d7}5"
    );
    // The harmonics are the flux law's of that swing (gap 1.60, offset +0.60): a 2 mm swing
    // makes the second as strong as the first (+0.8 dB) — the bark —, the third −4.8 dB.
    let hs = &r.hits().harmonics;
    assert_eq!(hs.len(), 5);
    assert!(hs[0].abs() < 1e-3, "{hs:?}");
    assert!(
        (hs[1] - 0.8).abs() < 0.3 && (hs[2] + 4.8).abs() < 0.3,
        "{hs:?}"
    );
    assert_eq!(plain(&r, "bark"), "2nd +1 dB: the bark");
    // The pedal up and the engine idle: the dampers rest on the tines.
    assert_eq!(plain(&r, "pedal"), "0 %");
    assert_eq!(plain(&r, "dampers"), "100 %");
    // The inventory: every control of the classic Play view, here.
    let want = [
        "engine=0",
        "engine=1",
        "hard",
        "tine.decay",
        "tine.bell",
        "drive",
        "bass",
        "treble",
        "trem.mode=0",
        "trem.mode=1",
        "trem.mode=2",
        "trem.rate",
        "trem.depth",
        "dynamics",
        "gain",
        "pedal.lift",
        "handle.pole",
        "handle.lift",
        "macro1",
        "macro2",
        "macro3",
        "macro4",
        "menu.macros",
        "menu.mods",
        "src.vel",
        "src.key",
        "src.mw",
        "src.at",
        "src.pb",
        "src.expr",
        "src.sus",
    ];
    let names = r.names();
    let missing: Vec<&&str> = want
        .iter()
        .filter(|w| !names.iter().any(|n| n == *w))
        .collect();
    assert!(
        missing.is_empty(),
        "not on the face: {missing:?}\n{names:?}"
    );
}

#[test]
fn knobs_rockers_and_handles_set_it_one_undo_step_each() {
    let _turn = turn();
    let mut r = Rig::new();
    let before = r.get("drive");
    let knob = r.control("drive");
    r.drag(
        knob.center() - egui::vec2(0.0, 20.0),
        egui::vec2(0.0, -40.0),
    );
    let after = r.get("drive");
    assert!(after > before + 0.1, "Drive turned up: {after}");
    assert_eq!(plain(&r, "drive"), format!("{:.0} %", after * 100.0));
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("drive"), before, "one undo step");

    // The tremolo's rocker: Amplitude; the engine's: the reed, its own resonator knobs.
    r.click(r.control("trem.mode=2").center());
    assert_eq!(r.get("trem.mode"), 2.0, "Amplitude");
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("trem.mode"), 0.0);
    r.click(r.control("engine=1").center());
    assert_eq!(r.get("engine"), 1.0, "the reed");
    r.idle(2);
    assert!(
        plain(&r, "note").contains("mm reed"),
        "{}",
        plain(&r, "note")
    );
    assert!(
        r.hits().control("reed.overtones").is_some(),
        "the reed's knobs"
    );
    assert!(r.hits().control("tine.bell").is_none());
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("engine"), 0.0);

    // The pole piece: sideways the offset, down the gap; each drag one step.
    let (gap, off) = (r.get("tine.gap"), r.get("tine.align"));
    let pole = r.control("handle.pole");
    r.drag(pole.center(), egui::vec2(-23.0, 0.0));
    let moved = r.get("tine.align");
    assert!((moved - (off - 1.0)).abs() < 0.08, "a mm across: {moved}");
    assert_eq!(r.get("tine.gap"), gap, "the gap kept");
    assert_eq!(
        plain(&r, "offset"),
        format!("{moved:+.2} mm").replace('-', "\u{2212}")
    );
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("tine.align"), off, "one undo step");
    let pole = r.control("handle.pole");
    r.drag(pole.center(), egui::vec2(0.0, 11.5));
    let wider = r.get("tine.gap");
    assert!(
        (wider - (gap + 0.5)).abs() < 0.08,
        "half a mm wider: {wider}"
    );
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("tine.gap"), gap);

    // The lift point, dragged along the pedal's travel.
    let lift = r.get("pedal.lift");
    let handle = r.control("handle.lift");
    r.drag(handle.center(), egui::vec2(48.0, 0.0));
    let later = r.get("pedal.lift");
    assert!(later > lift + 0.1, "lifts later: {later}");
    assert_eq!(plain(&r, "pedal.lift"), format!("{:.0} %", later * 100.0));
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("pedal.lift"), lift, "one undo step");
}

#[test]
fn a_note_redraws_the_glass_for_its_key_and_swing_and_the_keyboard_plays() {
    let _turn = turn();
    let mut r = Rig::new();
    assert!(r.hits().lit.is_empty(), "nothing sounds at rest");
    let at_rest = r.hits().harmonics.clone();
    r.app.engine.note_on(r.track, 72, 110);
    r.idle(8);
    assert!(
        plain(&r, "note").starts_with("C5 (523.3 Hz), the key last played: a 45 mm tine"),
        "{}",
        plain(&r, "note")
    );
    assert!(r.hits().lit.contains(&72), "C5 lit on the keyboard");
    let swing = plain(&r, "swing");
    assert!(swing.starts_with("swing \u{b1}"), "{swing}");
    let mm: f32 = swing["swing \u{b1}".len()..]
        .split(' ')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    // The engine's own swing, under C5's full-velocity one (1.4 mm by the DSP's estimate).
    assert!(mm > 0.2 && mm < 1.45, "{mm}");
    assert_ne!(r.hits().harmonics, at_rest, "the harmonics of this swing");
    r.app.engine.note_off(r.track, 72);
    let mut frames = 0;
    while !r.hits().lit.is_empty() && frames < 1200 {
        r.idle(20);
        frames += 20;
    }
    assert!(r.hits().lit.is_empty(), "dark when the note has rung out");
    assert!(
        plain(&r, "note").starts_with("C5"),
        "the glass keeps the last note"
    );
    assert_eq!(plain(&r, "swing"), swing, "and its swing");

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
        r.hits().glass.min - egui::vec2(15.0, 37.0),
        egui::vec2(1040.0, 680.0),
    );
    choose_face(&mut r, window, "Classic");
    assert_eq!(r.view(), Some("classic"));
    assert!(!epiano::tine::on());
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"lamina\""), "{kept}");
    r.app.inst.lamina.hits.glass = egui::Rect::NOTHING;
    r.idle(3);
    assert!(
        !r.hits().glass.is_positive(),
        "the classic cards, not the tine face"
    );
    choose_face(&mut r, window, "Tine and pickup");
    assert_eq!(r.view(), Some("tine"));
    assert!(epiano::tine::on());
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
    assert_eq!(plain(&r, &key), "35 %");
}
