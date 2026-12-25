//! Unda's frame face end to end (round 51, ADR 0190; `docs/round51/faces5.md`), on the boot
//! path: an app made by `CantusApp::assemble` with the real engine handle and processor, an
//! Unda on a track with its demo's Glass Choir, its editor opened as a user opens it, Play
//! view.
//!
//! - The frame face is the Play view's face: three oscillator tabs, Position as the hero,
//!   the table in perspective on the glass, the filter and the amp envelope under it; every
//!   control of the classic Play view is on it.
//! - Notes played through the real engine light their keys, the frame the newest voice
//!   plays is named on the glass («sounding now») and under Position («now N»).
//! - Partes and Grana show their own picture in Play — the partials, the grains — and the
//!   switch brings the table back.
//! - Position scrubs (one undo step), a tab chooses its oscillator.
//! - *Classic* is chosen from the ⋯ menu and kept in the settings, and back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::Files;
use cantus_ui::views::inst::{wavetable, View};
use cantus_ui::CantusApp;
use std::collections::BTreeMap;
use std::path::Path;
use wavetable::front::Picture;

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
        cantus_ui::views::fx::unit_view::set_view("unda", wavetable::front::NEW);
        let mut p = Project::new("Unda");
        let mut t = p.make_track("Synth");
        t.strip = Some(p.strips[0].id);
        t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Wavetable));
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
        // The board's preset: Glass Choir (Vowels at frame 8, an LFO on the position).
        cantus_ui::views::inst::demo_setup(&mut r.app, track, InstrumentKind::Wavetable);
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

    /// Ctrl+click at `at` (the cell's typing field opens), `text` typed and Enter.
    fn type_into(&mut self, at: egui::Pos2, text: &str) {
        let cmd = egui::Modifiers::COMMAND;
        let mut ev = vec![
            egui::Event::ModifiersChanged(cmd),
            egui::Event::PointerMoved(at),
        ];
        self.frame(std::mem::take(&mut ev));
        for pressed in [true, false] {
            self.frame(vec![
                egui::Event::ModifiersChanged(cmd),
                egui::Event::PointerButton {
                    pos: at,
                    button: egui::PointerButton::Primary,
                    pressed,
                    modifiers: cmd,
                },
            ]);
        }
        self.frame(vec![egui::Event::ModifiersChanged(egui::Modifiers::NONE)]);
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

    fn hits(&self) -> &wavetable::front::Hits {
        &self.app.inst.wavetable.front.hits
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

    fn set(&mut self, key: &str, v: f32) {
        self.app.set_inst_value(self.track, key, v, false);
        self.idle(3);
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
        self.app.settings.unit_views.get("unda").map(String::as_str)
    }

    /// Play `notes` until the engine reports them, a few frames on.
    fn play(&mut self, notes: &[u8]) {
        for n in notes {
            self.app.engine.note_on(self.track, *n, 100);
        }
        self.idle(10);
    }

    /// Let `notes` go and wait until the keyboard is dark.
    fn release(&mut self, notes: &[u8]) {
        for n in notes {
            self.app.engine.note_off(self.track, *n);
        }
        let mut frames = 0;
        while !self.hits().lit.is_empty() && frames < 3600 {
            self.idle(20);
            frames += 20;
        }
        assert!(
            self.hits().lit.is_empty(),
            "dark when the notes have rung out"
        );
    }
}

/// The board's points to the screen's: the keyboard's keys are 1 008 board points wide.
fn k_of(r: &Rig) -> f32 {
    r.hits().keyboard.width() / 1008.0
}

#[test]
fn the_frame_face_shows_the_table_and_keeps_every_control() {
    let _turn = turn();
    let r = Rig::new();
    assert!(wavetable::front::on(), "a new install wears the frame face");
    assert!(r.hits().glass.is_positive(), "the glass drawn");
    assert!(
        (k_of(&r) - 1.0).abs() < 0.02,
        "the board at 100 %: {}",
        k_of(&r)
    );
    assert_eq!(r.hits().picture, Picture::Table, "the table in perspective");
    // Glass Choir: Vowels, Position at frame 8 of 25, nothing sounding.
    assert_eq!(r.value("pos"), "8/25");
    assert_eq!(r.value("table"), "Vowels");
    assert_eq!(r.value("legend.0"), "set: frame 8");
    assert!(
        r.hits().value("legend.1").is_none(),
        "nothing sounds: no magenta"
    );
    assert!(r.hits().value("now").is_none());
    assert_eq!(r.hits().sounding, None);
    assert_eq!(r.value("view"), "3D");
    assert_eq!(r.value("tab.0.sub"), "8 / 25");
    // What moves Position is named under it: LFO1, ±25 %.
    assert_eq!(r.value("mover.osc1.pos"), "LFO1 ±25 %");
    // The inventory: every control of the classic Play view, here.
    let want = [
        "tab.0",
        "tab.1",
        "tab.2",
        "power.0",
        "power.1",
        "power.2",
        "osc1.pos",
        "osc1.warp1.amt",
        "osc1.warp2.amt",
        "osc1.detune",
        "osc1.level",
        "table.menu",
        "table.prev",
        "table.next",
        "view.0",
        "view.1",
        "scrub",
        "flt1.on",
        "type.menu",
        "type.prev",
        "type.next",
        "handle.filter",
        "flt1.cutoff",
        "flt1.res",
        "flt1.drive",
        "flt1.key",
        "flt1.mix",
        "handle.env",
        "env1.a",
        "env1.d",
        "env1.s",
        "env1.r",
        "voice.vel",
        "menu.macros",
        "menu.mods",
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
    assert!(names.iter().any(|n| n.starts_with("macro")), "{names:?}");
    assert!(names.iter().any(|n| n.starts_with("src.")), "{names:?}");
}

#[test]
fn notes_light_their_keys_and_the_sounding_frame_is_named() {
    let _turn = turn();
    let mut r = Rig::new();
    assert!(r.hits().lit.is_empty(), "nothing sounds at rest");
    r.play(&[48, 55, 60, 64]);
    // The engine's own keys light the keyboard (tel::KEYS), not only the held ones.
    assert!(r.app.inst.held.is_empty(), "no key held on the face");
    for n in [48u8, 55, 60, 64] {
        assert!(r.hits().lit.contains(&n), "{n} lit: {:?}", r.hits().lit);
    }
    // The newest voice's frame in magenta: on the glass and under Position (the LFO moves it).
    let k = r
        .hits()
        .sounding
        .expect("the sounding frame named on the glass");
    assert!(k < 25, "{k}");
    assert_eq!(
        r.value("legend.1"),
        format!("sounding now: frame {}", k + 1)
    );
    let now = r.value("now");
    assert!(now.starts_with("now "), "{now}");
    // The envelope's level now, on its graph.
    assert!(r.value("env.now").ends_with(" %"), "{}", r.value("env.now"));
    r.release(&[48, 55, 60, 64]);
    assert_eq!(r.hits().sounding, None, "the magenta gone with the notes");
}

#[test]
fn partes_and_grana_show_their_picture_in_play_and_the_switch_brings_the_table() {
    let _turn = turn();
    let mut r = Rig::new();
    // Partes: the partials where they sound.
    r.set("osc1.engine", 1.0);
    assert_eq!(r.hits().picture, Picture::Partials);
    let n = r.get("osc1.partials").round() as usize;
    assert_eq!(r.hits().partials.len(), n, "every partial drawn");
    assert_eq!(r.value("view"), "Partials");
    assert_eq!(r.value("legend.0"), format!("the {n} partials"));
    for name in ["osc1.tilt", "osc1.oddeven", "osc1.stretch", "osc1.level"] {
        assert!(r.hits().control(name).is_some(), "{name}: {:?}", r.names());
    }
    assert!(
        r.hits().control("osc1.warp1.amt").is_none(),
        "the warps are the table's"
    );
    // A stretched partial is off its harmonic.
    r.set("osc1.stretch", 0.035);
    let parts = r.hits().partials.clone();
    assert!(
        parts[4].0 > 5.0 + 0.01,
        "the fifth partial stretched up: {parts:?}"
    );
    // The switch: the table back, and again the partials.
    r.click(r.control("view.1").center());
    assert_eq!(r.hits().picture, Picture::Table);
    assert_eq!(r.value("view"), "Table");
    r.click(r.control("view.0").center());
    assert_eq!(r.hits().picture, Picture::Partials);

    // Grana: the grains over time.
    r.set("osc1.engine", 2.0);
    assert_eq!(r.hits().picture, Picture::Grains);
    assert_eq!(r.value("view"), "Grains");
    assert!(r.hits().grains > 10, "a cloud: {}", r.hits().grains);
    let fewer = r.hits().grains;
    r.set("osc1.density", r.get("osc1.density") * 2.0);
    assert!(
        r.hits().grains > fewer,
        "denser: {} > {fewer}",
        r.hits().grains
    );
    for name in ["osc1.density", "osc1.glen", "osc1.spray", "osc1.level"] {
        assert!(r.hits().control(name).is_some(), "{name}: {:?}", r.names());
    }
    assert!(r
        .value("caption")
        .starts_with("How much the grains add up to: "));
    r.click(r.control("view.1").center());
    assert_eq!(r.hits().picture, Picture::Table);
    // The wavetable's own switch is 3D | 2D.
    r.set("osc1.engine", 0.0);
    assert_eq!(r.value("view"), "3D");
    r.click(r.control("view.1").center());
    assert_eq!(r.hits().picture, Picture::Flat);
    assert!(r.app.inst.wavetable.flat[0]);
    r.click(r.control("view.0").center());
    assert_eq!(r.hits().picture, Picture::Table);
}

#[test]
fn position_scrubs_in_one_undo_step_and_a_tab_chooses_its_oscillator() {
    let _turn = turn();
    let mut r = Rig::new();
    let k = k_of(&r);
    let before = r.get("osc1.pos");
    let at = r.control("scrub").center();
    r.drag(at, egui::vec2(0.0, -60.0 * k));
    let after = r.get("osc1.pos");
    assert!(after > before + 0.1, "up the table: {before} → {after}");
    assert_ne!(r.value("pos"), "8/25");
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("osc1.pos"), before, "one undo step");
    // The hero ring turns it too.
    let ring = r.control("osc1.pos");
    r.drag(ring.center(), egui::vec2(0.0, -40.0));
    assert!(r.get("osc1.pos") > before, "the ring turned up");
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("osc1.pos"), before, "one undo step");
    // A warp knob: Bend + at 45 % bends the front cycle (dashed: before).
    r.set("osc1.warp1", 2.0);
    r.set("osc1.warp1.amt", 0.45);
    assert_eq!(
        r.value("caption"),
        "One cycle, after the warps · Bend + 45 %, dashed: before"
    );
    // The second tab: OSC 2 on the glass and in the column.
    r.click(r.control("tab.1").center());
    assert_eq!(r.app.inst.wavetable.osc, 1);
    assert!(r.hits().control("osc2.pos").is_some(), "{:?}", r.names());
    // Its switch turns it on or off, one step.
    let on = r.get("osc2.on");
    r.click(r.control("power.1").center());
    assert_ne!(r.get("osc2.on"), on);
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("osc2.on"), on);
}

#[test]
fn the_filter_handle_moves_cutoff_and_resonance_in_one_step() {
    let _turn = turn();
    let mut r = Rig::new();
    let k = k_of(&r);
    let (cutoff, res) = (r.get("flt1.cutoff"), r.get("flt1.res"));
    let plot = r.control("handle.filter");
    // The handle follows the pointer: across the plot is the cutoff, up the resonance.
    r.drag(plot.center(), egui::vec2(plot.width() * 0.4, -12.0 * k));
    let high = r.get("flt1.cutoff");
    assert!(r.get("flt1.res") > res, "the resonance up");
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("flt1.cutoff"), cutoff, "one undo step: the cutoff");
    assert_eq!(r.get("flt1.res"), res, "and the resonance");
    r.drag(plot.center(), egui::vec2(-plot.width() * 0.4, 0.0));
    let low = r.get("flt1.cutoff");
    assert!(high > low * 4.0, "right is higher: {low} → {high}");
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("flt1.cutoff"), cutoff);
}

#[test]
fn classic_is_chosen_from_the_menu_and_kept() {
    let _turn = turn();
    let mut r = Rig::new();
    let k = k_of(&r);
    // The window: the keyboard's keys start 16 board points in, 619 down from its top.
    let kb = r.hits().keyboard;
    let window = egui::Rect::from_min_size(
        kb.min - egui::vec2(16.0, 619.0) * k,
        egui::vec2(1040.0, 708.0) * k,
    );
    choose_face(&mut r, window, "Classic");
    assert_eq!(r.view(), Some("classic"));
    assert!(!wavetable::front::on());
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"unda\""), "{kept}");
    r.app.inst.wavetable.front.hits.glass = egui::Rect::NOTHING;
    r.idle(3);
    assert!(
        !r.hits().glass.is_positive(),
        "the classic cards, not the frame face"
    );
    choose_face(&mut r, window, "The frame");
    assert_eq!(r.view(), Some("frame"));
    assert!(wavetable::front::on());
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

/// The densest cloud's cost per frame, beside the table's timed in the same run (a
/// measurement, run with `--ignored`; docs/RELEASING.md L3: no fixed milliseconds).
#[test]
#[ignore]
fn the_densest_cloud_costs_about_what_the_table_costs() {
    let _turn = turn();
    let mut r = Rig::new();
    let time = |r: &mut Rig, engine: f32| {
        r.set("osc1.engine", engine);
        r.set("osc1.density", 200.0);
        r.set("osc1.glen", 0.5);
        r.idle(10);
        let mut best = f64::MAX;
        for _ in 0..5 {
            let t0 = std::time::Instant::now();
            r.idle(30);
            best = best.min(t0.elapsed().as_secs_f64() * 1000.0 / 30.0);
        }
        best
    };
    let table = time(&mut r, 0.0);
    let cloud = time(&mut r, 2.0);
    assert!(r.hits().grains >= 500, "{}", r.hits().grains);
    println!(
        "unda frame: table {table:.2} ms, densest cloud ({} grains) {cloud:.2} ms, ratio {:.2}",
        r.hits().grains,
        cloud / table
    );
}

/// Unda's macros are cells with no unit of their own (`.unit` is never set on the frame
/// face): the words typed are read through the readout, «35 %», so «35» and «35 %» are 35 %,
/// «0» the bottom and «100» the top — it once set 100 % for «35». A number with a unit in
/// its readout (the cutoff, «300 Hz») is read in that unit the same way.
#[test]
fn a_macro_without_a_unit_reads_what_is_typed_as_its_readout_does() {
    let _turn = turn();
    let mut r = Rig::new();
    let names = r.names();
    let key = names
        .iter()
        .find(|n| n.starts_with("macro") && n[5..].parse::<u8>().is_ok())
        .cloned()
        .unwrap_or_else(|| panic!("a macro on the face: {names:?}"));
    let cell = r.control(&key);
    let knob = egui::pos2(cell.left() + cell.height() * 0.5, cell.center().y);
    for (typed, want, read) in [
        ("35", 0.35f32, "35 %"),
        ("0", 0.0, "0 %"),
        ("35 %", 0.35, "35 %"),
        ("100", 1.0, "100 %"),
    ] {
        r.type_into(knob, typed);
        let v = r.get(&key);
        assert!(
            (v - want).abs() < 0.006,
            "«{typed}» typed into {key} set {v}"
        );
        assert_eq!(r.value(&key), read, "«{typed}» typed into {key}");
    }
    r.set("flt1.cutoff", 300.0);
    let at = r.control("flt1.cutoff").center();
    r.type_into(at, "440");
    let v = r.get("flt1.cutoff");
    assert!((v - 440.0).abs() < 2.0, "440 typed into the cutoff set {v}");
}
