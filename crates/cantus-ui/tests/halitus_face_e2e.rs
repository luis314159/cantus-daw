//! Halitus's face end to end (round 51, ADR 0190's way; `docs/round51/halitus-face.md`), on
//! the boot path: an app made by `CantusApp::assemble` with the real engine handle and
//! processor, a Halitus on a track, its editor opened as a user opens it.
//!
//! - Play and Edit show the face, with every control of the classic cards on them.
//! - A note played through the engine lights the keys its player holds, by the published
//!   chart, on the instrument and in the fingering, and names itself and the written note;
//!   let go, every key is free again. On the alto and on the tenor.
//! - Each control and each gesture on the pictures moves its parameter, one undo step; a
//!   press that does not move changes nothing; a double-click takes the default in one step.
//! - The tube played by hand sounds the note whose hole is there, the engine says so, and
//!   letting go, or leaving the window, frees it.
//! - Both languages; the note names the user chose; *Classic* from the menu and back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_dsp::halitus::tel;
use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::Files;
use cantus_ui::i18n::{set_thread_locale, Locale};
use cantus_ui::views::inst::halitus::front;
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
    screen: egui::Vec2,
    /// What a screen would hold: the textures sent so far, and the last frame's shapes.
    textures: cantus_ui::raster::Textures,
    painted: Vec<egui::epaint::ClippedShape>,
}

const SIZE: egui::Vec2 = egui::Vec2::new(1700.0, 1100.0);

impl Rig {
    fn new() -> Rig {
        cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
        cantus_ui::views::fx::unit_view::set_view(front::UNIT, front::NEW);
        // The pictures are made at once, not on a worker: the tests look at them.
        cantus_ui::scene::set_blocking(true);
        let mut p = Project::new("Halitus");
        let mut t = p.make_track("Sax");
        t.strip = Some(p.strips[0].id);
        t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Reed));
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
            screen: SIZE,
            textures: Default::default(),
            painted: Vec::new(),
        };
        r.app.open_inst_editor(track);
        r.app.inst.view = View::Play;
        r.idle(6);
        r
    }

    fn frame(&mut self, events: Vec<egui::Event>) {
        self.frame_mods(events, egui::Modifiers::NONE);
    }

    /// One frame with `events`, the modifiers held first (as egui-winit sends them).
    fn frame_mods(&mut self, events: Vec<egui::Event>, modifiers: egui::Modifiers) {
        self.shapes(events, modifiers);
    }

    /// The same frame, and what it painted on the editor's own layer: the app behind it is not
    /// the face's.
    fn shapes(
        &mut self,
        mut events: Vec<egui::Event>,
        modifiers: egui::Modifiers,
    ) -> Vec<egui::epaint::ClippedShape> {
        events.insert(0, egui::Event::ModifiersChanged(modifiers));
        let mut buf = vec![0f32; 800 * 2];
        self.proc_.process(&mut buf, 2);
        self.t += 1.0 / 60.0;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, self.screen)),
            time: Some(self.t),
            predicted_dt: 1.0 / 60.0,
            events,
            ..Default::default()
        };
        let at = self.hits().picture.center();
        let app = &mut self.app;
        let mut shapes = Vec::new();
        let mut out = self.ctx.run_ui(input, |ui| {
            app.frame(ui);
            shapes.clear();
            if let Some(layer) = ui.ctx().layer_id_at(at) {
                ui.ctx().graphics(|g| {
                    shapes.extend(
                        g.get(layer)
                            .into_iter()
                            .flat_map(|l| l.all_entries().cloned()),
                    );
                });
            }
        });
        self.textures.update(&out.textures_delta);
        out.textures_delta.clear();
        self.painted = out.shapes;
        shapes
    }

    /// The last frame's pixels, one a point, as a screen shows them.
    fn canvas(&self) -> cantus_ui::raster::Canvas {
        let prims = self.ctx.tessellate(self.painted.clone(), 1.0);
        let (w, h) = (self.screen.x as usize, self.screen.y as usize);
        let mut c = cantus_ui::raster::Canvas::new(w, h, egui::Color32::BLACK);
        c.paint(&prims, &self.textures, 1.0);
        c
    }

    /// `key` on instrument `inst` as the engine would report it, held still.
    fn told(&mut self, inst: usize, key: u8, dynamic: f32) {
        let mut t = [0.0; cantus_engine::TELEMETRY_LEN];
        (t[0], t[1]) = (1.0, 1.0);
        t[tel::ALIVE] = 1.0;
        t[tel::INSTRUMENT] = inst as f32;
        t[tel::KEY] = f32::from(key);
        t[tel::DYNAMIC] = dynamic;
        self.app.inst.injected = Some(t);
        self.idle(2);
    }

    fn idle(&mut self, n: usize) {
        for _ in 0..n {
            self.frame(Vec::new());
        }
    }

    fn idle_mods(&mut self, n: usize, modifiers: egui::Modifiers) {
        for _ in 0..n {
            self.frame_mods(Vec::new(), modifiers);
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

    /// Click the control named `name`.
    fn press(&mut self, name: &str) {
        let at = self.control(name).center();
        self.click(at);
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

    /// How many steps the project's undo history holds.
    fn steps(&self) -> usize {
        self.app.bus.history().len()
    }

    fn undo(&mut self) {
        self.app.undo();
        self.idle(2);
    }

    fn hits(&self) -> &front::Hits {
        &self.app.inst.halitus_front.hits
    }

    fn set(&mut self, key: &str, value: f32) {
        self.app.set_inst_value(self.track, key, value, false);
        self.idle(2);
    }

    fn tele(&self, slot: usize) -> f32 {
        self.app.inst_telemetry()[slot]
    }

    /// `key` played at `vel` and held until the engine reports `sounds`.
    fn play(&mut self, key: u8, vel: u8, sounds: u8) {
        self.app.engine.note_on(self.track, key, vel);
        self.until_sounds(sounds);
    }

    fn until_sounds(&mut self, key: u8) {
        let since = std::time::Instant::now();
        while !(self.tele(tel::ALIVE) > 0.5 && self.tele(tel::KEY) == f32::from(key)) {
            self.idle(1);
            assert!(since.elapsed().as_secs() < 180, "{key} never sounded");
        }
        self.idle(2);
    }

    fn until_silent(&mut self) {
        let since = std::time::Instant::now();
        // (`ALIVE` is the unit's, not a note's: a note let go is no key.)
        while self.tele(tel::KEY) > 0.0 {
            self.idle(2);
            assert!(since.elapsed().as_secs() < 180, "the note never stopped");
        }
        self.idle(2);
    }

    /// `key` let go, and the reed left to stop.
    fn stop(&mut self, key: u8) {
        self.app.engine.note_off(self.track, key);
        self.until_silent();
    }

    /// The fingers shown on the instrument and in the chart, each sorted.
    fn fingers(&self) -> (Vec<&'static str>, Vec<&'static str>) {
        let sorted = |v: &[&'static str]| {
            let mut v = v.to_vec();
            v.sort_unstable();
            v
        };
        (sorted(&self.hits().marks), sorted(&self.hits().fingers))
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

    fn spec(&self) -> NativeSpec {
        self.app.native_of(self.track).unwrap()
    }

    fn get(&self, key: &str) -> f32 {
        self.spec().get(key)
    }

    /// A board point, in screen points.
    fn k(&self) -> f32 {
        // (By the keyboard, which both views have.)
        self.control("keys").width() / 1016.0
    }

    /// The editor's window at `scale`.
    fn scale(&mut self, scale: f32) {
        // The workspace gives the window its size when it opens, and a scale chosen after that
        // leaves it: closed, and open again at the new one, on the board's own shape.
        use cantus_ui::views::workspace_device as device;
        let key = cantus_ui::views::inst::editor_id(self.track).value();
        let place = device::place_of(&self.ctx, key).expect("the editor floats");
        let (window, _) = device::shown(&self.ctx, key).expect("the editor drew");
        let around = place.size() - window.size() + egui::vec2(1.0, 1.0);
        let area = device::workspace_area(&self.ctx).expect("the workspace");
        let size = cantus_ui::views::inst::editor_size(InstrumentKind::Reed) * scale + around;
        assert!(
            area.width() > size.x + 16.0 && area.height() > size.y + 16.0,
            "{scale}: {size} in {area:?}"
        );
        let view = self.app.inst.view;
        self.app.close_inst_editor();
        self.idle(3);
        cantus_ui::kit::shell::Shell::new(("inst", self.track.0)).set_scale(&self.ctx, scale);
        let at = egui::Rect::from_min_size(area.min + egui::vec2(8.0, 8.0), size);
        device::remember_place(&self.ctx, key, at);
        self.app.open_inst_editor(self.track);
        self.app.inst.view = view;
        self.idle(12);
        let k = self.k();
        assert!((k / scale - 1.0).abs() < 0.01, "{scale}: the board at {k}");
    }

    /// The board's point (`x`, `y`) on the screen, by where the picture stands.
    fn at(&self, x: f32, y: f32) -> egui::Pos2 {
        self.hits().picture.min + egui::vec2(x - 10.5, y - 38.5) * self.k()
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

    /// How many points of the footer's output meter are lit, and how many it has.
    fn meter(&self) -> (f32, f32) {
        use cantus_ui::kit::shell::FOOTER;
        let key = cantus_ui::views::inst::editor_id(self.track).value();
        let shown = cantus_ui::views::workspace_device::shown(&self.ctx, key);
        let (window, _) = shown.expect("the editor drew");
        let k = self.k();
        // Where `kit::shell::paint_footer` puts it: 64 by 8 points, left of the grip.
        let right = window.right() - 23.0 * k;
        let middle = window.bottom() - 0.5 * FOOTER * k;
        let across = (right - 64.0 * k).round() as usize + 2..right.round() as usize - 2;
        let c = self.canvas();
        // Unlit, a row of its well is one colour from end to end: its last point's.
        let lit = |y: usize| {
            let well = c.pixel(across.end - 1, y);
            across.clone().filter(|&x| c.pixel(x, y) != well).count()
        };
        let rows = (middle - 3.0 * k) as usize..(middle + 3.0 * k) as usize;
        (rows.map(lit).max().unwrap() as f32, across.len() as f32)
    }

    fn view(&self) -> Option<&str> {
        self.app
            .settings
            .unit_views
            .get(front::UNIT)
            .map(String::as_str)
    }
}

/// The parameters of the face, as its controls name them.
const KNOBS: [&str; 8] = [
    "aire",
    "vib.depth",
    "vib.rate",
    "bend",
    "transpose",
    "fine",
    "gain",
    "seed",
];
const CHOICES: [(&str, usize); 3] = [("inst", 2), ("legato", 2), ("dyn.src", 3)];

#[test]
fn play_and_edit_show_the_face_with_every_control() {
    let _turn = turn();
    let mut r = Rig::new();
    for view in [View::Play, View::Edit] {
        r.app.inst.view = view;
        r.idle(4);
        for key in KNOBS {
            assert!(r.control(key).is_positive(), "{view:?}: {key}");
        }
        for (key, n) in CHOICES {
            for i in 0..n {
                r.control(&format!("{key}.{i}"));
            }
        }
        for name in ["die", "breath.bead", "vib.bead", "keys", "hairpin"] {
            assert!(r.control(name).is_positive(), "{view:?}: {name}");
        }
    }
    r.app.inst.view = View::Play;
    r.idle(4);
    assert!(r.hits().ready, "the picture is there");
    assert!(r.hits().picture.is_positive());
    for name in ["band.macros", "band.mods", "macro1", "src.mw", "chart"] {
        r.control(name);
    }
    // The ranges, by the instrument's own.
    assert_eq!(r.value("range.0"), "C\u{266f}3 \u{2013} A\u{266d}5");
    assert_eq!(r.value("range.1"), "A\u{266d}2 \u{2013} E\u{266d}5");
}

/// The engine's note lights what the published chart says its player holds, and nothing is lit
/// at rest. The fingers named here are read from the chart, not from the program's table.
#[test]
fn a_note_lights_the_keys_its_player_holds_and_frees_them() {
    let _turn = turn();
    let mut r = Rig::new();
    let none: Vec<&str> = Vec::new();
    // The instrument; the key; the note; the note its player reads; the fingers.
    type Case = (f32, u8, &'static str, &'static str, &'static [&'static str]);
    let cases: [Case; 5] = [
        (0.0, 58, "B\u{266d}3", "written G4", &["t1", "t2", "t3"]),
        (
            0.0,
            65,
            "F4",
            "written D5",
            &["r1", "r2", "r3", "t1", "t2", "t3", "tOct"],
        ),
        (0.0, 77, "F5", "written D6", &["palmD", "tOct"]),
        (1.0, 55, "G3", "written A4", &["t1", "t2"]),
        (
            1.0,
            46,
            "B\u{266d}2",
            "written C4",
            &["r1", "r2", "r3", "t1", "t2", "t3", "tC"],
        ),
    ];
    for (inst, key, name, written, held) in cases {
        r.set("inst", inst);
        assert_eq!(r.fingers(), (none.clone(), none.clone()), "at rest");
        assert_eq!(r.hits().value("note"), None, "at rest");
        r.play(key, 90, key);
        assert_eq!(r.value("note"), name);
        assert_eq!(r.value("written"), written);
        assert_eq!(r.value("keys.sounding"), key.to_string());
        let (marks, chart) = r.fingers();
        assert_eq!(chart, held, "{name} in the chart");
        assert_eq!(marks, held, "{name} on the instrument");
        r.stop(key);
        assert_eq!(r.fingers(), (none.clone(), none.clone()), "let go");
        assert_eq!(r.hits().value("note"), None, "let go");
    }
}

/// A run of notes with no rest between shows each one's fingering in turn, the last one's
/// only: no key is left lit.
#[test]
fn a_run_leaves_no_key_lit() {
    let _turn = turn();
    let mut r = Rig::new();
    let mut last = None;
    for key in [58u8, 60, 62, 63, 65, 77, 49] {
        r.app.engine.note_on(r.track, key, 80);
        if let Some(before) = last.replace(key) {
            r.app.engine.note_off(r.track, before);
        }
        r.until_sounds(key);
        let f = cantus_ui::views::inst::halitus::fingers::of(0, key);
        let mut want: Vec<&str> = f.touches().collect();
        want.sort_unstable();
        assert_eq!(r.fingers().1, want, "{key}");
    }
    r.stop(49);
    assert!(r.fingers().1.is_empty() && r.fingers().0.is_empty());
}

/// Over all sixty-four notes of the two instruments, as the engine reports them: the marks on
/// the instrument are the chart's, by name, none missing and none over, and each is wide
/// enough to read. (That the table under them is the published chart's is `halitus_fingers`'
/// own test.)
#[test]
fn every_note_s_marks_are_its_chart_s() {
    use cantus_ui::views::inst::halitus::{art, fingers};
    let _turn = turn();
    let mut r = Rig::new();
    let mut seen = 0;
    for (inst, keys) in [(0, 49..=80u8), (1, 44..=75)] {
        r.set("inst", inst as f32);
        for key in keys {
            r.told(inst, key, 2.0);
            let (marks, chart) = r.fingers();
            assert_eq!(marks, chart, "{inst} {key}");
            let mut want: Vec<&str> = fingers::of(inst, key).touches().collect();
            want.sort_unstable();
            assert_eq!(chart, want, "{inst} {key}");
            seen += 1;
        }
        r.app.inst.injected = None;
        r.idle(2);
        for (name, [.., half]) in art::places(inst).touches {
            assert!(2.0 * half >= 7.8, "{inst} {name}: {half}");
        }
    }
    assert_eq!(seen, 64);
}

/// The breath as it reaches the screen: a note lights the tube in its colour as far as its
/// first open hole and leaves the rest of it as it was; and it runs behind the keywork, whose
/// pixels are the same whatever the breath.
#[test]
fn the_breath_reaches_the_first_open_hole_behind_the_keys() {
    use cantus_ui::views::inst::halitus::front::scene::{bore, end_of, hole};
    use cantus_ui::views::inst::halitus::{art, fingers};
    let _turn = turn();
    let mut r = Rig::new();
    r.screen = egui::vec2(2300.0, 1600.0);
    r.idle(2);
    r.scale(2.0);
    for (inst, keys) in [(0, [50u8, 55, 60, 63, 70]), (1, [45, 50, 55, 58, 65])] {
        r.set("inst", inst as f32);
        r.set("aire", 0.0);
        let pictures = art::Rest::load(inst).expect("its pictures");
        let mut keywork = art::Held::new(std::sync::Arc::new(pictures));
        let rest = r.canvas();
        let st = r.hits().stage.expect("the stage");
        for key in keys {
            r.set("aire", 0.0);
            r.told(inst, key, 4.0);
            let loud = r.canvas();
            let f = fingers::of(inst, key);
            let end = end_of(inst, f.first);
            // The keywork's share of each pixel, its keys pressed.
            let down = f.down().map(|n| keywork.rest.bit(n)).fold(0, |a, b| a | b);
            keywork.hold(down);
            let covers = |x: usize, y: usize| keywork.pixel(x, y).1;
            // How much bluer the tube's middle is, where the keywork does not cover it and no
            // open hole's own light falls.
            let gain = |s: f32| {
                let [x, y, _] = bore(inst, s);
                let (px, py) = ((x * 2.0) as usize, (y * 2.0) as usize);
                let far = |name: &str| {
                    let h = hole(inst, name);
                    h.is_none_or(|h| (egui::vec2(h[0] - x, h[1] - y)).length() > 40.0)
                };
                let open = fingers::LADDER.iter().filter(|(n, _)| f.open(n));
                let clear = s < end || open.clone().all(|(n, _)| far(n));
                if covers(px, py) > 40 || !clear {
                    return None;
                }
                let q = st.p(x, y);
                let (a, b) = (
                    rest.pixel(q.x as usize, q.y as usize),
                    loud.pixel(q.x as usize, q.y as usize),
                );
                let blue = |c: [u8; 4]| f32::from(c[2]) - f32::from(c[0]);
                Some(blue(b) - blue(a))
            };
            let mean = |lo: f32, hi: f32| {
                let n = ((hi - lo) / 0.25).max(0.0) as usize;
                let all: Vec<f32> = (0..n).filter_map(|i| gain(lo + 0.25 * i as f32)).collect();
                (all.iter().sum::<f32>() / all.len().max(1) as f32, all.len())
            };
            let (lit, n) = mean(4.0, end - 3.0);
            assert!(n > 20 && lit > 25.0, "{inst} {key}: {lit} over {n}");
            let bell = end_of(inst, fingers::BELL.0);
            let (after, n) = mean(end + 3.0, bell);
            println!("{inst} {key}: {lit:.0} lit, {after:.0} after the hole ({n})");
            assert!(after < 0.2 * lit, "{inst} {key}: {after} after the hole");

            // The keywork over it, with the softest breath and with the loudest and noisiest:
            // well inside its keys and rods. On their outline a pixel of the screen is a mean of
            // the picture's (it is drawn a little smaller), the lit tube beside them included.
            r.set("aire", 12.0);
            r.told(inst, key, 0.0);
            let soft = r.canvas();
            let (mut same, mut worst, mut moved) = (0, 0, Vec::new());
            for y in (3..art::PIXELS[1] - 3).step_by(3) {
                for x in (3..art::PIXELS[0] - 6).step_by(3) {
                    let round = |i: usize| covers(x + i % 5 - 2, y + i / 5 - 2) == 255;
                    if !(0..25).all(round) {
                        continue;
                    }
                    let q = st.o + egui::vec2(x as f32 + 0.5, y as f32 + 0.5) * (st.k() / 2.0);
                    let at = (q.x as usize, q.y as usize);
                    let (a, b) = (loud.pixel(at.0, at.1), soft.pixel(at.0, at.1));
                    let off = (0..3).map(|i| a[i].abs_diff(b[i])).max().unwrap();
                    (same, worst) = (same + 1, worst.max(off));
                    if off > 2 {
                        moved.push((x, y, off));
                    }
                }
            }
            assert!(same > 500, "{inst} {key}: {same} pixels of keywork");
            println!(
                "{inst} {key}: {} of {same} moved at {}",
                moved.len(),
                st.k()
            );
            assert!(
                moved.is_empty(),
                "{inst} {key}: the keywork moved by {worst}: {moved:?}"
            );
        }
        r.app.inst.injected = None;
    }
}

/// The reed swings further the louder the note, and stands still with none.
#[test]
fn the_reed_swings_with_the_dynamic() {
    let _turn = turn();
    let mut r = Rig::new();
    for inst in [0, 1] {
        r.set("inst", inst as f32);
        let key = [61, 51][inst];
        let (mut last, mut soft) = (0.0, 0.0);
        for dynamic in 0..5 {
            r.told(inst, key, dynamic as f32);
            let swing: f32 = r.value("reed.swing").parse().unwrap();
            // (At its loudest it may already open as far as it can.)
            assert!(swing >= last, "{inst} {dynamic}: {swing} after {last}");
            if dynamic == 0 {
                soft = swing;
            }
            last = swing;
        }
        assert!(last > 1.3 * soft, "{inst}: {soft} at pp, {last} at ff");
        r.app.inst.injected = None;
        r.idle(2);
        assert_eq!(r.hits().value("reed.swing"), None);
    }
}

/// Transposed, and out of its range: what is shown is what sounds.
#[test]
fn a_transposed_and_a_folded_note_show_what_sounds() {
    let _turn = turn();
    let mut r = Rig::new();
    r.set("transpose", 3.0);
    r.play(58, 90, 61);
    assert_eq!(r.value("note"), "C\u{266f}4");
    r.stop(58);
    r.set("transpose", 0.0);
    r.play(36, 90, 60);
    assert_eq!(r.value("note"), "C4");
    assert!(!r.value("folded").is_empty());
    r.stop(36);
}

#[test]
fn each_control_moves_its_parameter_one_undo_step_each() {
    let _turn = turn();
    let mut r = Rig::new();
    for view in [View::Play, View::Edit] {
        r.app.inst.view = view;
        r.idle(4);
        for (key, n) in CHOICES {
            let was = r.get(key);
            for i in (0..n).filter(|i| *i as f32 != was) {
                let steps = r.steps();
                r.press(&format!("{key}.{i}"));
                assert_eq!(r.get(key), i as f32, "{view:?} {key}");
                assert_eq!(r.steps(), steps + 1, "{view:?} {key}");
                r.undo();
                assert_eq!(r.get(key), was, "{view:?} {key}: one undo step");
            }
        }
        for key in KNOBS {
            let (was, steps) = (r.get(key), r.steps());
            let q = r.control(key);
            // On the knob: at the left of a cell, over the middle of a column.
            let at = match q.width() > 1.6 * q.height() {
                true => egui::pos2(q.left() + 0.5 * q.height(), q.center().y),
                false => egui::pos2(q.center().x, q.top() + 0.3 * q.height()),
            };
            r.drag(at, egui::vec2(0.0, -24.0));
            assert!(r.get(key) > was, "{view:?} {key}: {}", r.get(key));
            assert_eq!(r.steps(), steps + 1, "{view:?} {key}: one step");
            r.undo();
            assert_eq!(r.get(key), was, "{view:?} {key}: one undo step");
        }
        // The die throws another player, each throw its own step.
        let steps = r.steps();
        r.press("die");
        let one = r.get("seed");
        r.press("die");
        assert!(one != 0.0 && r.get("seed") != one, "{view:?}");
        assert_eq!(r.steps(), steps + 2, "{view:?}");
        r.undo();
        r.undo();
        assert_eq!(r.get("seed"), 0.0);
    }
}

#[test]
fn the_beads_the_mouthpiece_and_the_bell_turn_their_controls() {
    let _turn = turn();
    let mut r = Rig::new();
    // (Where; the drag, board points; what moves and which way.)
    type Case = (&'static str, (f32, f32), &'static [(&'static str, f32)]);
    let picture: [Case; 4] = [
        ("mouthpiece", (12.0, 6.0), &[("fine", 1.0)]),
        ("mouthpiece", (-12.0, -6.0), &[("fine", -1.0)]),
        ("bell", (0.0, 20.0), &[("gain", -1.0)]),
        ("bell", (0.0, -20.0), &[("gain", 1.0)]),
    ];
    let beads: [Case; 2] = [
        ("breath.bead", (40.0, 0.0), &[("aire", 0.0)]),
        (
            "vib.bead",
            (14.0, -14.0),
            &[("vib.depth", 1.0), ("vib.rate", 0.0)],
        ),
    ];
    for (view, cases) in [
        (View::Play, &picture[..]),
        (View::Play, &beads[..]),
        (View::Edit, &beads[..]),
    ] {
        r.app.inst.view = view;
        r.idle(4);
        for (name, by, moves) in cases {
            let at = r.control(name).center();
            let was: Vec<f32> = moves.iter().map(|(key, _)| r.get(key)).collect();
            let steps = r.steps();
            // Pressed and let go in place: nothing.
            r.click(at);
            assert_eq!(r.steps(), steps, "{view:?} {name}: a press alone");
            r.idle(42);
            let k = r.k();
            r.drag(at, egui::vec2(by.0, by.1) * k);
            // Only what the gesture holds moves, the way it was drawn.
            for ((key, way), was) in moves.iter().zip(&was) {
                let now = r.get(key);
                assert_ne!(now, *was, "{view:?} {name}: {key} did not move");
                assert!((now - was) * way >= 0.0, "{view:?} {name}: {key} {now}");
            }
            assert_eq!(r.steps(), steps + 1, "{view:?} {name}: one step");
            // The bead goes where the hand took it.
            if name.ends_with("bead") {
                let now = r.control(name).center();
                let gone = (now - at) / k;
                assert!(
                    // (The breath's rises a little as it goes in.)
                    (gone.x - by.0).abs() < 3.0 && (gone.y - by.1).abs() < 6.0,
                    "{view:?} {name}: {gone:?}, dragged {by:?}"
                );
            }
            // A double-click takes the default, one step, and undone it is as it was.
            let set: Vec<f32> = moves.iter().map(|(key, _)| r.get(key)).collect();
            let at = r.control(name).center();
            r.double_click(at);
            for (key, _) in *moves {
                let def = InstrumentKind::Reed.param(key).unwrap().default;
                assert_eq!(r.get(key), def, "{view:?} {name}: {key} at home");
            }
            assert_eq!(r.steps(), steps + 2, "{view:?} {name}: home in one step");
            r.undo();
            let back: Vec<f32> = moves.iter().map(|(key, _)| r.get(key)).collect();
            assert_eq!(back, set, "{view:?} {name}: home undone");
            r.undo();
            let back: Vec<f32> = moves.iter().map(|(key, _)| r.get(key)).collect();
            assert_eq!(back, was, "{view:?} {name}: the drag undone");
        }
    }
}

/// The tube under the hand, on both instruments: the note whose hole is there sounds in the
/// engine; along the tube the next one follows; let go it stops; the document is not touched.
#[test]
fn the_tube_is_played_by_hand() {
    let _turn = turn();
    let mut r = Rig::new();
    for (inst, notes, up) in [(0.0, [60u8, 56, 63], 60u8), (1.0, [55, 51, 58], 55)] {
        r.set("inst", inst);
        let steps = r.steps();
        let at = |r: &Rig, n: u8| r.control(&format!("tube.{n}")).center();
        let from = at(&r, notes[0]);
        r.frame(vec![egui::Event::PointerMoved(from)]);
        r.button(from, true);
        for n in notes {
            let q = at(&r, n);
            r.frame(vec![egui::Event::PointerMoved(q)]);
            r.until_sounds(n);
            assert_eq!(r.app.inst.held, vec![n], "one note at a time");
        }
        let q = at(&r, notes[2]);
        r.button(q, false);
        r.until_silent();
        assert!(r.app.inst.held.is_empty());
        // Shift adds the octave key.
        let q = at(&r, up);
        let shift = egui::Modifiers::SHIFT;
        r.frame(vec![egui::Event::PointerMoved(q)]);
        r.frame_mods(
            vec![egui::Event::PointerButton {
                pos: q,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: shift,
            }],
            shift,
        );
        r.idle_mods(1, shift);
        assert_eq!(r.app.inst.held, vec![up + 12]);
        // And leaving the window lets go.
        r.frame(vec![egui::Event::PointerGone]);
        assert!(r.app.inst.held.is_empty());
        r.until_silent();
        r.button(q, false);
        r.idle(4);
        assert_eq!(r.steps(), steps, "playing changes nothing in the document");
    }
    // Transposed, the hole pressed still sounds its own note.
    r.set("inst", 0.0);
    r.set("transpose", 5.0);
    let q = r.control("tube.60").center();
    r.frame(vec![egui::Event::PointerMoved(q)]);
    r.button(q, true);
    r.until_sounds(60);
    r.button(q, false);
    r.until_silent();
}

/// The keyboard under the board sounds its keys, in Play and in Edit.
#[test]
fn the_keyboard_plays() {
    let _turn = turn();
    let mut r = Rig::new();
    for view in [View::Play, View::Edit] {
        r.app.inst.view = view;
        r.idle(4);
        let keys = r.control("keys");
        // The whites from C2: the thirty-six to C7. G3 is the twelfth.
        let at = egui::pos2(
            keys.left() + keys.width() * 11.5 / 36.0,
            keys.bottom() - 4.0,
        );
        r.frame(vec![egui::Event::PointerMoved(at)]);
        r.button(at, true);
        r.until_sounds(55);
        r.button(at, false);
        r.until_silent();
    }
}

#[test]
fn both_languages_and_the_user_s_note_names() {
    use cantus_ui::note_names::NoteNames;
    let _turn = turn();
    let mut r = Rig::new();
    let read = |r: &Rig| (r.value("note"), r.value("written"));
    let is = |r: &Rig, note: &str, written: &str| {
        assert_eq!(read(r), (note.to_string(), written.to_string()));
    };
    r.play(69, 90, 69);
    is(&r, "A4", "written F\u{266f}5");
    set_thread_locale(Locale::Es);
    r.idle(3);
    is(&r, "A4", "escrita F\u{266f}5");
    let named = |r: &mut Rig, names| {
        let mut look = r.app.settings.look.clone();
        look.more.note_names = names;
        cantus_ui::views::owner_look::set(&mut r.app, look);
    };
    named(&mut r, NoteNames::Solfege);
    r.idle(3);
    is(&r, "La4", "escrita Fa\u{266f}5");
    named(&mut r, NoteNames::Letters);
    set_thread_locale(Locale::En);
    r.idle(3);
    r.stop(69);
    // The chart says what it is when the pointer is on it, in both.
    for (locale, said) in [(Locale::En, "Fingering:"), (Locale::Es, "Digitaci\u{f3}n:")] {
        set_thread_locale(locale);
        r.idle(2);
        let at = r.control("chart").center();
        r.frame(vec![egui::Event::PointerMoved(at)]);
        r.idle(2);
        let hint =
            cantus_ui::kit::hint::read(&r.ctx, |h| h.map(|h| format!("{} {}", h.name, h.value)));
        assert!(
            hint.as_deref().is_some_and(|h| h.contains(said)),
            "{hint:?}"
        );
        r.frame(vec![egui::Event::PointerGone]);
    }
    set_thread_locale(Locale::En);
}

#[test]
fn classic_is_chosen_from_the_menu_and_kept() {
    let _turn = turn();
    let mut r = Rig::new();
    let window = egui::Rect::from_min_size(r.at(0.0, 0.0), egui::vec2(1040.0, 680.0) * r.k());
    choose_face(&mut r, window, "Classic");
    assert_eq!(r.view(), Some("classic"));
    assert!(!front::on());
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"halitus\""), "{kept}");
    r.app.inst.halitus_front.hits = front::Hits::default();
    r.idle(3);
    assert!(!r.hits().picture.is_positive(), "the classic cards");
    choose_face(&mut r, window, "On stage");
    assert_eq!(r.view(), Some(front::NEW));
    r.idle(3);
    assert!(r.hits().picture.is_positive());
}

/// The board is the same at every scale of the window, and the picture stands in it.
#[test]
fn the_board_keeps_its_shape_at_every_scale() {
    let _turn = turn();
    let mut r = Rig::new();
    let mut seen: Vec<(f32, f32)> = Vec::new();
    r.screen = egui::vec2(2300.0, 1600.0);
    r.idle(2);
    for scale in [0.75, 1.0, 2.0] {
        r.scale(scale);
        assert!(r.hits().ready);
        let st = r.hits().stage.expect("the stage");
        let d = r.hits().picture;
        let at = (st.o - d.min) / d.size();
        seen.push((at.x, at.y));
        let kept = r.app.inst.halitus_stands.get(&r.track.0).expect("a stand");
        let want = kept.art.shows().expect("its picture");
        assert_eq!(
            want.size[0] as f32,
            st.size.x.round(),
            "{scale}: a dot a pixel"
        );
    }
    // The hand finds the same parts at each of them.
    for scale in [0.75, 1.25, 1.5, 2.0] {
        r.scale(scale);
        for (name, by, key) in [
            ("mouthpiece", (12.0, 6.0), "fine"),
            ("bell", (0.0, -20.0), "gain"),
        ] {
            let at = r.control(name).center();
            r.drag(at, egui::vec2(by.0, by.1) * scale);
            assert!(r.get(key) > 0.0, "{scale}: {name}");
            r.undo();
            assert_eq!(r.get(key), 0.0, "{scale}: {name}");
        }
        let at = r.control("tube.60").center();
        r.frame(vec![egui::Event::PointerMoved(at)]);
        r.button(at, true);
        assert_eq!(r.app.inst.held, vec![60], "{scale}");
        r.button(at, false);
        assert!(r.app.inst.held.is_empty(), "{scale}");
        r.until_silent();
    }
    for q in &seen {
        assert!((q.0 - seen[1].0).abs() < 0.01 && (q.1 - seen[1].1).abs() < 0.01);
    }
}

/// The pictures go when the editor closes.
#[test]
fn a_closed_editor_keeps_no_picture() {
    let _turn = turn();
    let mut r = Rig::new();
    assert_eq!(r.app.inst.halitus_stands.len(), 1);
    r.app.close_inst_editor();
    r.idle(3);
    assert!(r.app.inst.halitus_stands.is_empty());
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

/// The footer's meter reads the track's own level while a note sounds, at the length its
/// decibels give, and is empty again when the note is over.
#[test]
fn the_footer_s_meter_shows_the_level_of_the_note() {
    let _turn = turn();
    let mut r = Rig::new();
    assert_eq!(r.meter().0, 0.0, "at rest");
    for vel in [40, 100] {
        r.play(69, vel, 69);
        // Past the attack: a held note's level.
        r.idle(30);
        let i = r.app.project().tracks.iter().position(|t| t.id == r.track);
        let peak = r.app.engine.meters().tracks[i.unwrap()];
        let db = cantus_core::linear_to_db(peak);
        let (lit, all) = r.meter();
        println!("A4 at {vel}: {db:.1} dB, {lit} of {all} points lit");
        assert!((-50.0..0.0).contains(&db), "{vel}: {db} dB");
        let share = cantus_ui::kit::meter::pos_of_db(db);
        assert!(
            (lit - share * all).abs() <= 2.5,
            "{vel}: {db:.1} dB lights {lit} of {all} points"
        );
        r.stop(69);
        // (The bell rings on for a moment.)
        r.idle(60);
        assert_eq!(r.meter().0, 0.0, "let go");
    }
}

/// The window and its chip in the tray wear Halitus's emblem.
#[test]
fn the_window_wears_a_saxophone() {
    use cantus_ui::kit::glyph::Glyph;
    let _turn = turn();
    let r = Rig::new();
    let key = cantus_ui::views::inst::editor_id(r.track).value();
    let worn = cantus_ui::views::workspace_device::emblem_of(&r.ctx, key);
    assert_eq!(worn, Glyph::Saxophone);
}
