//! Arcus's face «Bow» end to end (round 51, ADR 0190; `docs/round51/faces7.md`), on the boot
//! path: an app made by `CantusApp::assemble` with the real engine handle and processor, an
//! Arcus on a track, its editor opened as a user opens it, Play view.
//!
//! - The face is the Play view's: the instrument's picture stands at the board's place and
//!   size, every control of the classic Play view is on it, and each value is inside its
//!   plate.
//! - A tile, a way to play, a knob, the bow's point and the pluck's set the real parameter,
//!   one undo step each; a double-click puts each back at its default in one.
//! - The macros, the sources and the keyboard are the shell's, drawn by the face: a macro
//!   turns, a source is dragged onto a number, a band folds by its name, a key played in the
//!   window sounds and the note the engine plays lights its key.
//! - The picture is framed the same at every scale of the window.
//! - What the pictures say is what the engine does: with a real note bowed, the point is the
//!   bow's reported contact and force and the wedge passes through the limits the voice
//!   reports, on the four instruments; a tremolo's strokes sit under the wedge; a pluck has
//!   no bow; the vibrato drawn is the vibrato played (its delay, its depth, its rate). The
//!   force's axis holds every force the voice's bowing gives, with the knobs at their ends;
//!   a region's name is whole and in its region, or not there. Under a held note the point
//!   and the wedge follow the Dynamic knob to where the engine takes the bow.
//! - A macro's value is painted whole, its unit too, at every scale and in both languages.
//! - A click places the bow's point on the diagram and the pluck's on its string, one step
//!   each; on the scene a click moves nothing, and nowhere does the button held in place. A
//!   double-click is one undo step wherever it lands, its first click in it.
//! - Where the playing takes a knob's place — the velocity, a controller, the pedal, a slide —
//!   its dot stands at the value the engine bows with, and the help line says what gives it.
//! - Two modulations' rings round a knob stand 4 board points clear of every word, in both
//!   languages.
//! - *Classic* is chosen from the ⋯ menu and kept in the settings, and back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_dsp::arcus::tel;
use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::Files;
use cantus_ui::views::inst::arcus::front;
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
}

const SIZE: egui::Vec2 = egui::Vec2::new(1700.0, 1100.0);

impl Rig {
    fn new() -> Rig {
        cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
        cantus_ui::views::fx::unit_view::set_view(front::UNIT, front::NEW);
        let mut p = Project::new("Arcus");
        let mut t = p.make_track("Cello");
        t.strip = Some(p.strips[0].id);
        t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::BowedString));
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
        out.textures_delta.clear();
        shapes
    }

    /// The words painted with their middle in `area`: each with its ink and its clip.
    fn words(&mut self, area: egui::Rect) -> Vec<(String, egui::Rect, egui::Rect)> {
        type Word = (String, egui::Rect, egui::Rect);
        fn walk(s: &egui::Shape, clip: egui::Rect, out: &mut Vec<Word>) {
            match s {
                egui::Shape::Text(t) => {
                    let ink = t.visual_bounding_rect();
                    out.push((t.galley.text().to_string(), ink, clip));
                }
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        for s in self.shapes(Vec::new(), egui::Modifiers::NONE) {
            walk(&s.shape, s.clip_rect, &mut out);
        }
        out.retain(|(_, r, _)| area.contains(r.center()));
        out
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
        &self.app.inst.arcus_front.hits
    }

    fn set(&mut self, key: &str, value: f32) {
        self.app.set_inst_value(self.track, key, value, false);
        self.idle(2);
    }

    fn tele(&self, slot: usize) -> f32 {
        self.app.inst_telemetry()[slot]
    }

    /// `key` played at `vel` and held until the engine reports it.
    fn play(&mut self, key: u8, vel: u8) {
        let since = std::time::Instant::now();
        self.app.engine.note_on(self.track, key, vel);
        while !(self.tele(tel::ALIVE) > 0.5 && self.tele(tel::KEY) == f32::from(key)) {
            self.idle(1);
            assert!(since.elapsed().as_secs() < 180, "{key} never sounded");
        }
    }

    /// `key` let go, and the string left to stop (no key is reported any more).
    fn stop(&mut self, key: u8) {
        self.app.engine.note_off(self.track, key);
        let since = std::time::Instant::now();
        while self.tele(tel::KEY) >= 0.0 {
            self.idle(4);
            assert!(since.elapsed().as_secs() < 180, "{key} never stopped");
        }
        self.idle(2);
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

    /// The number `key` reads, without its unit.
    fn num(&self, key: &str) -> f32 {
        let said = self.value(key);
        let digits: String = said
            .replace('\u{2212}', "-")
            .chars()
            .take_while(|c| c.is_ascii_digit() || matches!(c, '-' | '+' | '.'))
            .collect();
        digits
            .parse()
            .unwrap_or_else(|_| panic!("{key} reads {said:?}"))
    }

    fn spec(&self) -> NativeSpec {
        self.app.native_of(self.track).unwrap()
    }

    fn get(&self, key: &str) -> f32 {
        self.spec().get(key)
    }

    /// A board point, in screen points.
    fn k(&self) -> f32 {
        self.hits().picture.width() / 592.0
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
        let size =
            cantus_ui::views::inst::editor_size(InstrumentKind::BowedString) * scale + around;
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
        self.hits().picture.min + egui::vec2(x - 9.0, y - 62.0) * self.k()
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

    fn view(&self) -> Option<&str> {
        self.app
            .settings
            .unit_views
            .get(front::UNIT)
            .map(String::as_str)
    }
}

/// The number `text` begins with.
fn figure(text: &str) -> f32 {
    text.parse().unwrap_or_else(|_| panic!("{text:?}"))
}

#[test]
fn the_face_shows_the_instrument_and_keeps_every_control() {
    let _turn = turn();
    let mut r = Rig::new();
    assert!(front::on(), "a new install wears the bow");
    // The window opens with a few points to spare round the board, and what it is taller by is
    // the picture's (and the diagram's), as when it is made taller by hand.
    let key = cantus_ui::views::inst::editor_id(r.track).value();
    let (window, _) =
        cantus_ui::views::workspace_device::shown(&r.ctx, key).expect("the editor drew");
    let body = window.size() - egui::vec2(0.0, 28.0 + 24.0);
    let k = body.x / 1040.0;
    let spare = body.y - 628.0 * k;
    assert!((0.0..14.0).contains(&spare), "wide as the board: {body:?}");
    let picture = r.hits().picture.size();
    assert!((picture.x - 592.0 * k).abs() < 1.1, "{picture:?}, {k}");
    let tall = 429.0 * k + spare;
    assert!((picture.y - tall).abs() < 1.1, "{picture:?}, {tall} tall");
    // In a window of the board's own shape, everything in the board's place.
    r.scale(1.0);
    let picture = r.hits().picture;
    let ratio = picture.width() / picture.height();
    assert!((ratio - 592.0 / 429.0).abs() < 0.01, "{picture:?}");
    // The knobs read the instrument.
    for k in ["dyn", "vib.depth", "body.mix"] {
        let want = r.get(k) * 100.0;
        assert!((r.num(k) - want).abs() < 0.6, "{k}: {}", r.value(k));
    }
    assert!((r.num("vib.delay") - r.get("vib.delay")).abs() < 0.6);
    assert!((r.num("gain") - r.get("gain")).abs() < 0.06);
    // The inventory: every control of the classic Play view, each inside its plate (the
    // board's plates, x 611 … 1032).
    let plates = [
        (
            36.0,
            131.0,
            &[
                "inst.0", "inst.1", "inst.2", "inst.3", "tech.0", "tech.1", "tech.2",
            ][..],
        ),
        (
            137.0,
            277.0,
            &["dyn", "bow.pos", "bow.force", "bow.speed", "glass"][..],
        ),
        (283.0, 375.0, &["vib.depth", "vib.rate", "vib.delay"][..]),
        (
            381.0,
            496.0,
            &["body.mix", "body.size", "body.ring", "ring", "gain"][..],
        ),
    ];
    for (top, foot, names) in plates {
        let plate = egui::Rect::from_min_max(r.at(611.0, top), r.at(1032.0, foot));
        for n in names {
            let c = r.control(n);
            assert!(
                plate.shrink(2.0 * r.k()).contains_rect(c),
                "{n} {c:?} in its plate {plate:?}"
            );
            // A value's well stands 8 board points clear of the plate's foot: read from the
            // picture's corner, which the face puts on a whole pixel, so to half of one.
            if n.contains("vib") || n.starts_with("body") || *n == "ring" || *n == "gain" {
                let clear = (plate.bottom() - c.bottom()) / r.k();
                let pixel = 1.0 / (r.ctx.pixels_per_point() * r.k());
                assert!(clear > 8.0 - 0.5 * pixel, "{n}: {clear} over the foot");
            }
        }
    }
    // The two columns' names and wells begin on one line each: their cells end together.
    for pair in [["dyn", "bow.pos"], ["bow.force", "bow.speed"]] {
        let [a, z] = pair.map(|n| r.control(n).right());
        assert!((a - z).abs() < 0.1, "{pair:?}: {a} and {z}");
    }
    // The bands and the keyboard under them, the board's places.
    for (n, x0, x1, y0, y1) in [
        ("macro1", 8.0, 694.0, 502.0, 588.0),
        ("macro4", 8.0, 694.0, 502.0, 588.0),
        ("menu.macros", 8.0, 694.0, 502.0, 588.0),
        ("src.mw", 700.0, 1032.0, 502.0, 588.0),
        ("src.sus", 700.0, 1032.0, 502.0, 588.0),
        ("menu.mods", 700.0, 1032.0, 502.0, 588.0),
        ("keys", 8.0, 1032.0, 594.0, 648.0),
    ] {
        let plate = egui::Rect::from_min_max(r.at(x0, y0), r.at(x1, y1));
        let c = r.control(n);
        assert!(plate.contains_rect(c), "{n} {c:?} in {plate:?}");
    }
    // The read-out over the picture, whole.
    assert!(picture.contains_rect(r.hits().caption), "the read-out");
    // The three regions of the diagram are named, at rest, at the defaults.
    for name in ["raucous", "speaks", "surface"] {
        let key = format!("face.arcus.{name}");
        assert!(r.hits().value(&key).is_some(), "{name} is named");
    }
    // No two controls meet, but a macro's name, the source it is dragged by, over its own
    // knob's cell: beside the knob and above the value, so neither is under it.
    let all: Vec<(String, egui::Rect)> = r.hits().controls.clone();
    for (i, (a, ra)) in all.iter().enumerate() {
        for (b, rb) in &all[i + 1..] {
            if a.starts_with("macro") && *b == format!("src.{a}") {
                // The cell's middle is 28 points in, on the knob's, whose radius is 20.
                let knob = ra.left() + 48.0 * r.k();
                assert!(rb.left() > knob, "{b} {rb:?} beside its knob, {ra:?}");
                let value = ra.center().y;
                assert!(rb.bottom() < value + 0.6, "{b} {rb:?} over its value");
                continue;
            }
            let over = ra.shrink(0.6).intersect(rb.shrink(0.6));
            assert!(!over.is_positive(), "{a} {ra:?} over {b} {rb:?}");
        }
    }
    assert_eq!(r.hits().value("glass.pluck"), None, "a bow, not a pluck");
}

#[test]
fn tiles_keys_knobs_and_the_bow_s_point_set_it_one_undo_step_each() {
    let _turn = turn();
    let mut r = Rig::new();
    for i in [2, 1, 3] {
        r.press(&format!("inst.{i}"));
        assert_eq!(r.get("inst"), i as f32);
        r.undo();
        assert_eq!(r.get("inst"), 0.0, "one undo step");
    }
    for i in [1, 2] {
        r.press(&format!("tech.{i}"));
        assert_eq!(r.get("tech"), i as f32);
        r.undo();
        assert_eq!(r.get("tech"), 0.0, "one undo step");
    }
    for key in [
        "dyn",
        "bow.speed",
        "vib.depth",
        "vib.rate",
        "body.ring",
        "ring",
        "gain",
    ] {
        let before = r.get(key);
        let q = r.control(key);
        let from = egui::pos2(q.left() + 16.0 * r.k(), q.top() + 18.0 * r.k());
        r.drag(from, egui::vec2(0.0, -24.0));
        assert!(r.get(key) > before, "{key} turned up: {}", r.get(key));
        r.undo();
        assert_eq!(r.get(key), before, "{key}: one undo step");
    }
    // The bow's point goes where it is dragged: the contact and the force together.
    let from = r.hits().dot.expect("the bow at rest on the diagram");
    let by = egui::vec2(9.0, -5.0) * r.k();
    r.drag(from, by);
    let (pos, force) = (r.get("bow.pos"), r.get("bow.force"));
    assert!(
        pos > 1.05 && force > 1.05,
        "moved: \u{d7} {pos}, \u{d7} {force}"
    );
    let now = r.hits().dot.expect("still there");
    assert!(
        (now - from - by).length() < 1.5,
        "{now:?}, dragged to {:?}",
        from + by
    );
    r.undo();
    assert_eq!(
        (r.get("bow.pos"), r.get("bow.force")),
        (1.0, 1.0),
        "one undo step for the two"
    );
    // A drag on the scene moves the two as well, and it is one step too.
    let picture = r.hits().picture;
    r.drag(picture.center(), egui::vec2(60.0, -50.0) * r.k());
    let (pos, force) = (r.get("bow.pos"), r.get("bow.force"));
    assert!(
        pos > 1.03 && force > 1.03,
        "the scene's drag: \u{d7} {pos}, \u{d7} {force}"
    );
    r.undo();
    assert_eq!(
        (r.get("bow.pos"), r.get("bow.force")),
        (1.0, 1.0),
        "one undo step for the scene's drag"
    );
    // The pluck's too.
    r.set("tech", 1.0);
    assert_eq!(r.value("glass.pluck"), "22 %");
    let from = r.hits().dot.expect("the pluck's place");
    r.drag(from, egui::vec2(20.0 * r.k(), 0.0));
    assert!(r.get("pizz.pos") > 0.3, "{}", r.get("pizz.pos"));
    let said = format!("{:.0} %", 100.0 * r.get("pizz.pos"));
    assert_eq!(r.value("glass.pluck"), said);
    r.undo();
    assert!((r.get("pizz.pos") - 0.22).abs() < 1e-6, "one undo step");
}

#[test]
fn a_double_click_on_each_kind_of_control_takes_its_default() {
    let _turn = turn();
    let mut r = Rig::new();
    let home = |key: &str| InstrumentKind::BowedString.param(key).unwrap().default;
    for (key, away) in [
        ("dyn", 0.31),
        ("bow.speed", 1.4),
        ("vib.delay", 400.0),
        ("gain", -7.0),
        ("macro2", 0.4),
    ] {
        r.set(key, away);
        let q = r.control(key);
        // On the knob itself: a side knob's cell runs on over its well.
        let at = egui::pos2(q.left() + 22.0 * r.k(), q.top() + 22.0 * r.k());
        let steps = r.steps();
        r.double_click(at);
        assert_eq!(r.get(key), home(key), "{key}");
        assert_eq!(r.steps(), steps + 1, "{key}: one step");
    }
    // The bow's point: the contact and the force together.
    r.set("bow.pos", 1.2);
    r.set("bow.force", 0.8);
    let steps = r.steps();
    let dot = r.hits().dot.expect("the bow at rest on the diagram");
    r.double_click(dot);
    assert_eq!((r.get("bow.pos"), r.get("bow.force")), (1.0, 1.0));
    assert_eq!(r.steps(), steps + 1, "the point: one step");
    r.undo();
    // The scene, dragged for the same two, and the diagram away from the point: one step
    // that undone brings back what was there before the first click.
    let plot = r.hits().plot;
    let away = plot.left_top() + egui::vec2(12.0, 12.0) * r.k();
    for (at, what) in [(r.hits().picture.center(), "scene"), (away, "diagram")] {
        let steps = r.steps();
        r.double_click(at);
        let now = (r.get("bow.pos"), r.get("bow.force"));
        assert_eq!(now, (1.0, 1.0), "{what}");
        assert_eq!(r.steps(), steps + 1, "{what}: one step");
        r.undo();
        let was = (r.get("bow.pos"), r.get("bow.force"));
        assert_eq!(was, (1.2, 0.8), "{what}: as before the first click");
    }
    // The pluck, on its point and away from it.
    r.set("tech", 1.0);
    r.set("pizz.pos", 0.4);
    let dot = r.hits().dot.expect("the pluck's place");
    for at in [dot, dot - egui::vec2(60.0, 0.0) * r.k()] {
        let steps = r.steps();
        r.double_click(at);
        assert_eq!(r.get("pizz.pos"), home("pizz.pos"));
        assert_eq!(r.steps(), steps + 1, "the pluck: one step");
        r.undo();
        assert_eq!(r.get("pizz.pos"), 0.4, "the pluck: as before");
    }
}

/// A click places the point on the glass, one step each; on the scene it moves nothing; and
/// the button held in place moves nothing anywhere.
#[test]
fn a_click_places_the_point_on_the_glass_and_nothing_on_the_scene() {
    let _turn = turn();
    let mut r = Rig::new();
    r.set("pizz.pos", 0.4);
    let now = |r: &Rig| ["bow.pos", "bow.force", "pizz.pos"].map(|k| r.get(k));
    for (tech, by, drag) in [
        (
            0.0,
            [egui::vec2(-12.0, -4.0), egui::vec2(10.0, 3.0)],
            egui::vec2(9.0, -5.0),
        ),
        (
            1.0,
            [egui::vec2(-30.0, 0.0), egui::vec2(24.0, 0.0)],
            egui::vec2(-20.0, 0.0),
        ),
    ] {
        r.set("tech", tech);
        let was = now(&r);
        // On the scene: nothing, and nothing held down in place, on the glass neither.
        let steps = r.steps();
        let picture = r.hits().picture.center();
        r.idle(30);
        r.click(picture);
        let far = r.hits().dot.expect("the point") + by[0] * r.k();
        for at in [picture, far] {
            // Well past what egui still counts as a click.
            r.idle(30);
            r.frame(vec![egui::Event::PointerMoved(at)]);
            r.button(at, true);
            r.idle(90);
            r.button(at, false);
            r.idle(2);
        }
        assert_eq!(now(&r), was, "way of playing {tech}: the scene, and held");
        assert_eq!(r.steps(), steps, "way of playing {tech}: no step");
        // On the glass: the point goes there, each click a step of its own.
        for (i, by) in by.into_iter().enumerate() {
            let to = r.hits().dot.expect("the point") + by * r.k();
            r.idle(30);
            r.click(to);
            let dot = r.hits().dot.expect("still there");
            assert!((dot - to).length() < 1.5, "{tech}: {dot:?}, clicked {to:?}");
            assert_eq!(r.steps(), steps + i + 1, "way of playing {tech}: its step");
        }
        // On the point itself: it stays, no step.
        let (there, dot) = (now(&r), r.hits().dot.expect("the point"));
        r.idle(30);
        r.click(dot);
        assert_eq!((now(&r), r.steps()), (there, steps + 2), "on the point");
        // A drag after a click is a step more, and so is a double-click.
        r.drag(dot, drag * r.k());
        assert_eq!(r.steps(), steps + 3, "way of playing {tech}: the drag");
        let moved = now(&r);
        let far = r.hits().dot.expect("the point") + by[0] * r.k();
        r.double_click(far);
        assert_eq!(
            r.steps(),
            steps + 4,
            "way of playing {tech}: the double-click"
        );
        r.undo();
        assert_eq!(
            now(&r),
            moved,
            "way of playing {tech}: back before both clicks"
        );
        for _ in 0..3 {
            r.undo();
        }
        assert_eq!(now(&r), was, "way of playing {tech}: all undone");
    }
}

/// The force's axis covers what the voice's bowing gives on every instrument (the violin's
/// cross-tunings too): every note at every dynamic, the Force, Contact and Bow speed knobs
/// from end to end, by the voice's own law; a soft note held long, which eases to 0.4 of its
/// force, at any Force; and the real engine's softest and loudest notes stand inside it.
#[test]
fn the_force_axis_holds_every_force_the_engine_bows_with() {
    use cantus_dsp::arcus::tables::Instrument;
    use cantus_dsp::arcus::upper::tables::CROSS;
    use cantus_dsp::arcus::upper::{factor, force_trim, speed_scale};
    use cantus_dsp::arcus::voice::bowing;
    let _turn = turn();
    let mut r = Rig::new();
    let ends = |key: &str| {
        let info = InstrumentKind::BowedString.param(key).unwrap();
        (info.min, info.max)
    };
    let (pos, force, speed) = (ends("bow.pos"), ends("bow.force"), ends("bow.speed"));
    for (n, inst) in Instrument::ALL.into_iter().enumerate() {
        r.set("inst", n as f32);
        let axis = r.value("glass.axis");
        let (foot, top) = axis.split_once(' ').expect("its two ends");
        let (foot, top): (f64, f64) = (foot.parse().unwrap(), top.parse().unwrap());
        let (mut least, mut most) = (f64::MAX, 0.0f64);
        // The least with only the Force knob moved.
        let mut soft = f64::MAX;
        let crosses = if inst == Instrument::Violin {
            CROSS.len()
        } else {
            1
        };
        for cross in 0..crosses {
            let spec = inst.spec_crossed(cross as u8);
            for key in spec.bottom()..=spec.top {
                let st = &spec.strings[spec.string_for(f32::from(key))];
                let hz = 440.0 * 2f64.powf((f64::from(key) - 69.0) / 12.0);
                let period = 48_000.0 * factor(inst) as f64 / hz;
                for d in 0..=10 {
                    for p in [pos.0, 1.0, pos.1] {
                        for f in [force.0, force.1] {
                            for v in [speed.0, 1.0, speed.1] {
                                let bw = bowing(
                                    spec,
                                    f64::from(d) / 10.0,
                                    (-2.0 * f64::from(p).log2()).clamp(-1.0, 1.0),
                                    f64::from(f).log2() + force_trim(inst, st.open_hz(), hz),
                                    f64::from(v) * speed_scale(inst, st.open_hz(), hz),
                                    st.z0(),
                                    period,
                                );
                                least = least.min(bw.force);
                                most = most.max(bw.force);
                                if p == 1.0 && v == 1.0 {
                                    soft = soft.min(bw.force);
                                }
                            }
                        }
                    }
                }
            }
        }
        let what = format!("{inst:?}: {least:.3} to {most:.2} N on {foot} to {top}");
        eprintln!("{what}");
        assert!(foot * 1.05 < least && most * 1.05 < top, "{what}");
        assert!(foot < soft * 0.4, "held long, from {soft:.3}: {what}");
        // No wider than it needs: a third of a decade in all.
        assert!((top / foot) / (most / least) < 2.0, "{what}");
        // Played, Force from end to end: where the held note's force stands (the middle of a
        // second's frames: the bow's changes and lifts pass through less).
        let spec = inst.spec();
        for (key, vel, f) in [
            (spec.bottom() + 2, 127, force.1),
            (spec.top - 2, 1, force.0),
        ] {
            r.set("bow.force", f);
            r.play(key, vel);
            r.idle(24);
            let mut held: Vec<f32> = (0..60)
                .map(|_| {
                    r.idle(1);
                    r.tele(tel::FORCE)
                })
                .collect();
            held.sort_by(f32::total_cmp);
            let n = f64::from(held[30]);
            assert!(n > foot && n < top, "{inst:?} {key}: {n} N off {axis}");
            r.stop(key);
        }
        r.set("bow.force", 1.0);
    }
}

/// A region's name stands whole inside the plot, in its region, clear of the point and of
/// the other names — or is not there: *speaks* has no room at the softest dynamic. At the
/// default one it is there on the four instruments, 4 points short of the right edge. No
/// line of the grid runs into a name: each is broken round it. On the same card the second
/// column's knobs' names end 11 points or more inside its edge.
#[test]
fn a_region_s_name_is_whole_in_its_region_or_not_there() {
    use cantus_ui::i18n::{set_thread_locale, Locale};
    let _turn = turn();
    let mut r = Rig::new();
    let (mut seen, mut broken) = (0, 0);
    for lang in [Locale::En, Locale::Es] {
        set_thread_locale(lang);
        r.idle(2);
        let end = r.at(1032.0, 0.0).x - 11.0 * r.k();
        for (key, word) in [
            ("bow.force", "arcus.bow.force"),
            ("bow.speed", "arcus.bow.speed.short"),
        ] {
            let q = r.control(key);
            // The names' half of the row, over the wells.
            let over = egui::Rect::from_min_max(q.min, egui::pos2(end + 40.0, q.center().y));
            let words = r.words(over);
            let word = cantus_ui::i18n::t(word);
            let ink = words
                .iter()
                .find(|(w, ..)| *w == word)
                .map(|(_, ink, _)| *ink);
            let ink = ink.unwrap_or_else(|| panic!("{lang:?}, {key}: {word} in {words:?}"));
            assert!(
                ink.right() <= end + 0.1,
                "{word}: {ink:?}, the card to {end}"
            );
        }
        for inst in 0..4 {
            r.set("inst", inst as f32);
            for d in 0..=5 {
                r.set("dyn", d as f32 / 5.0);
                let k = r.k();
                let plot = r.hits().plot;
                let dot = r.hits().dot.expect("the bow at rest");
                let axis = r.value("glass.axis");
                let (foot, top) = axis.split_once(' ').expect("its two ends");
                let (foot, top): (f32, f32) = (foot.parse().unwrap(), top.parse().unwrap());
                let num = |key: &str| figure(&r.value(key));
                let (beta, lo, hi) = (num("glass.beta"), num("glass.lo"), num("glass.hi"));
                // The limits' own law away from the point: β^−1.5 under, β^−0.23 over.
                let limits = |x: f32| {
                    let u = (x - plot.left()) / plot.width();
                    let b = 0.02 * 17.5f32.powf(u) / beta;
                    let over = hi * b.powf(-0.23);
                    let y = |n: f32| {
                        plot.bottom() - plot.height() * (n / foot).ln() / (top / foot).ln()
                    };
                    (y((lo * b.powf(-1.5)).min(over)), y(over))
                };
                let names = r.hits().names.clone();
                let what = format!("{lang:?}, instrument {inst}, dynamic {d}/5: {names:?}");
                let grid = r.hits().grid.clone();
                for line in &grid {
                    let line = egui::Rect::from_two_pos(line[0], line[1]);
                    assert!(plot.expand(0.1).contains_rect(line), "{line:?}: {what}");
                    for (key, q) in &names {
                        let clear = !q.expand(2.0 * k).intersects(line);
                        assert!(clear, "{key} on the grid's {line:?}: {what}");
                    }
                }
                // Broken, not left out: the four contacts and the forces are all there.
                let across = |l: &&[egui::Pos2; 2]| l[0].x != l[1].x;
                let mut forces: Vec<f32> = grid.iter().filter(across).map(|l| l[0].y).collect();
                let mut contacts: Vec<f32> =
                    grid.iter().filter(|l| !across(l)).map(|l| l[0].x).collect();
                forces.dedup();
                contacts.dedup();
                assert_eq!(contacts.len(), 4, "{what}: {grid:?}");
                assert_eq!(forces.len(), [5, 4, 4, 5][inst], "{what}: {grid:?}");
                broken += usize::from(grid.len() > contacts.len() + forces.len());
                for (i, (key, q)) in names.iter().enumerate() {
                    seen += 1;
                    let room = plot.expand2(egui::vec2(4.5, 4.5) * k);
                    assert!(room.contains_rect(*q), "{key} whole: {what}");
                    let edge = plot.right() - 4.0 * k;
                    assert!(q.right() <= edge + 0.1, "{key} off the edge: {what}");
                    let near = q.clamp(dot);
                    assert!(
                        (near - dot).length() > 9.0 * k,
                        "{key} off the point: {what}"
                    );
                    for (_, other) in &names[i + 1..] {
                        assert!(!q.intersects(*other), "{key}: {what}");
                    }
                    for x in [q.left(), q.right()] {
                        let (under, over) = limits(x);
                        let fits = match *key {
                            "face.arcus.raucous" => q.bottom() < over,
                            "face.arcus.speaks" => q.top() > over && q.bottom() < under,
                            _ => q.top() > under,
                        };
                        assert!(fits, "{key} in its region at {x}: {what}");
                    }
                }
                let speaks = names.iter().any(|(n, _)| *n == "face.arcus.speaks");
                if d == 0 && lang == Locale::En {
                    assert!(!speaks, "no room for it, so it is hidden: {what}");
                }
                if d >= 3 {
                    assert!(speaks, "the default dynamic has room for it: {what}");
                }
            }
        }
    }
    set_thread_locale(Locale::En);
    assert!(seen > 90, "{seen} names seen");
    assert!(broken > 8, "a name stood on a line {broken} times");
}

#[test]
fn the_bands_are_the_shell_s_macros_sources_and_keys() {
    let _turn = turn();
    let mut r = Rig::new();
    // A macro turns, one undo step, and reads a percentage.
    let at = r.control("macro1").center();
    let steps = r.steps();
    r.drag(at, egui::vec2(0.0, -30.0));
    let v = r.get("macro1");
    assert!(v > 0.05, "the macro turned up: {v}");
    assert!((r.num("macro1") - 100.0 * v).abs() < 0.6);
    assert_eq!(r.steps(), steps + 1, "one step");
    r.undo();
    assert_eq!(r.get("macro1"), 0.0);
    // The mod wheel, dragged onto the bow's speed, moves it.
    let joined = |r: &Rig| {
        let spec = r.spec();
        let n = cantus_core::inst::modulation::connections(&spec)
            .filter(|c| c.src == "mw" && c.dst == "bow.speed")
            .count();
        n
    };
    assert_eq!(joined(&r), 0);
    let from = r.control("src.mw").center();
    let q = r.control("bow.speed");
    let to = egui::pos2(q.left() + 22.0 * r.k(), q.top() + 22.0 * r.k());
    r.drag(from, to - from);
    assert_eq!(joined(&r), 1, "connected");
    r.undo();
    assert_eq!(joined(&r), 0);
    // A band's name folds it and opens it again; the picture takes nothing while the other
    // is open, and the two rows' room when both are folded.
    let tall = r.hits().picture.height();
    r.press("band.macros");
    assert!(r.app.inst.macros_closed);
    assert!(r.hits().control("macro1").is_none(), "folded");
    assert!((r.hits().picture.height() - tall).abs() < 0.5);
    r.press("band.mods");
    assert!(r.app.inst.mods_closed);
    assert!(r.hits().picture.height() > tall + 40.0, "their room");
    r.press("band.macros");
    r.press("band.mods");
    assert!(!r.app.inst.macros_closed && !r.app.inst.mods_closed);
    assert!((r.hits().picture.height() - tall).abs() < 0.5, "as it was");
    // The band's menu is the editor's.
    r.press("menu.mods");
    assert_eq!(r.app.inst.popup, cantus_ui::views::inst::Popup::More);
    r.app.inst.popup = cantus_ui::views::inst::Popup::default();
    r.idle(2);
    // A key pressed in the window sounds: the engine reports it, and it is the one lit.
    assert!(r.hits().value("keys.sounding").is_none(), "at rest");
    let kb = r.control("keys");
    let at = egui::pos2(kb.left() + kb.width() * 0.4, kb.bottom() - 4.0);
    r.frame(vec![egui::Event::PointerMoved(at)]);
    r.button(at, true);
    let since = std::time::Instant::now();
    let held = loop {
        r.idle(1);
        if let Some(n) = r.app.inst.held.first().copied() {
            if r.tele(tel::KEY) == f32::from(n) && r.tele(tel::FORCE) > 0.0 {
                break n;
            }
        }
        assert!(since.elapsed().as_secs() < 180, "the key never sounded");
    };
    r.idle(1);
    assert_eq!(r.value("keys.sounding"), held.to_string());
    r.button(at, false);
    r.idle(1);
    assert!(r.app.inst.held.is_empty(), "let go");
    r.stop(held);
    assert!(r.hits().value("keys.sounding").is_none(), "silent again");
}

/// A macro reads its number and its unit whole, at every scale of the window and in both
/// languages: neither its cell's clip nor its next neighbour cuts them.
#[test]
fn a_macro_s_value_is_whole_with_its_unit() {
    use cantus_ui::i18n::{set_thread_locale, Locale};
    let _turn = turn();
    let mut r = Rig::new();
    r.screen = egui::vec2(3400.0, 2200.0);
    for lang in [Locale::En, Locale::Es] {
        set_thread_locale(lang);
        for scale in [0.75, 1.0, 2.0] {
            r.scale(scale);
            for (value, want) in [(0.0, "0%"), (1.0, "100%")] {
                r.set("macro1", value);
                let cell = r.control("macro1");
                let name = r.control("src.macro1");
                let under = egui::Rect::from_min_max(
                    egui::pos2(name.left(), name.bottom()),
                    cell.right_bottom(),
                );
                let words = r.words(under);
                let what = format!("{lang:?} at {scale}: {words:?} in {cell:?}");
                assert_eq!(words.len(), 1, "one value: {what}");
                let (said, ink, clip) = &words[0];
                let said: String = said.chars().filter(|c| !c.is_whitespace()).collect();
                assert_eq!(said, want, "{what}");
                assert!(clip.contains_rect(*ink), "cut: {what}");
                assert!(cell.expand(0.5).contains_rect(*ink), "in its cell: {what}");
            }
        }
    }
    set_thread_locale(Locale::En);
}

/// The instrument takes the same share of the picture in a small window and in a large one.
#[test]
fn the_picture_is_framed_the_same_at_every_scale() {
    let _turn = turn();
    let mut r = Rig::new();
    r.screen = egui::vec2(3400.0, 2200.0);
    cantus_ui::scene::set_blocking(true);
    let mut seen = Vec::new();
    for scale in [0.75, 1.0, 1.5] {
        r.scale(scale);
        let size = r.hits().picture.size();
        let built = r.app.inst.arcus_scenes[&r.track.0]
            .0
            .built()
            .expect("built");
        assert!((built.size - size).length() < 2.0, "{scale}: built for it");
        let (cam, w) = (&built.cam, built.size);
        seen.push((size.x, [cam.s / w.x, cam.ox / w.x, cam.oy / w.y]));
    }
    cantus_ui::scene::set_blocking(false);
    assert!(seen[2].0 > 1.5 * seen[0].0, "three sizes: {seen:?}");
    for (x, share) in &seen {
        for (a, b) in share.iter().zip(&seen[1].1) {
            assert!((a / b - 1.0).abs() < 0.01, "{x} wide: {share:?}, {seen:?}");
        }
    }
}

/// The point and the wedge are the voice's, note by note, on the four instruments.
#[test]
fn the_diagram_is_the_bow_the_engine_plays() {
    let _turn = turn();
    let mut r = Rig::new();
    for (inst, key) in [(0.0, 57), (1.0, 38), (2.0, 74), (3.0, 62)] {
        r.set("inst", inst);
        for vel in [40, 110] {
            r.play(key, vel);
            r.idle(24);
            assert_eq!(r.tele(tel::INSTRUMENT), inst);
            let bow = (r.tele(tel::BETA), r.tele(tel::FORCE));
            let want = (r.tele(tel::FMIN), r.tele(tel::FMAX));
            let what = format!("instrument {inst}, velocity {vel}");
            assert!(bow.1 > 0.0 && want.1 > want.0, "{what}: {bow:?} {want:?}");
            let read = |k: &str| figure(&r.value(k));
            assert!((read("glass.beta") - bow.0).abs() < 1e-3, "{what}");
            assert!((read("glass.force") - bow.1).abs() < 1e-3, "{what}");
            let (lo, hi) = (read("glass.lo"), read("glass.hi"));
            assert!((hi / want.1 - 1.0).abs() < 0.01, "{what}: {hi} {want:?}");
            assert!((lo / want.0 - 1.0).abs() < 0.02, "{what}: {lo} {want:?}");
            // The point stands where its numbers are on the axes.
            let plot = r.hits().plot;
            let dot = r.hits().dot.expect("the bow on the string");
            let (foot, top) = [
                (0.1f32, 50.0f32),
                (0.25, 110.0),
                (0.017, 10.0),
                (0.024, 15.0),
            ][inst as usize];
            let u = (bow.0 / 0.02).ln() / 17.5f32.ln();
            let v = (bow.1 / foot).ln() / (top / foot).ln();
            let at = egui::pos2(
                plot.left() + u * plot.width(),
                plot.bottom() - v * plot.height(),
            );
            assert!(plot.shrink(1.0).contains(at), "{what}: off the axes {at:?}");
            assert!((dot - at).length() < 1.0, "{what}: {dot:?} not {at:?}");
            r.stop(key);
        }
    }
}

/// Under a held note the knob moves the bow, and the diagram with it: Dynamic dragged to 0,
/// the point and the wedge go where the engine reports them, on the four instruments. (A
/// note's own velocity is its dynamic by default, *Velocity → dynamic* at 100 %: the knob
/// has the share that leaves, here all of it.)
#[test]
fn the_diagram_follows_dynamic_under_a_held_note() {
    let _turn = turn();
    let mut r = Rig::new();
    r.set("vel.dyn", 0.0);
    // The middle of forty frames: the bow's changes and lifts pass between.
    let middle = |r: &mut Rig, what: &str| -> [f32; 7] {
        let mut seen: [Vec<f32>; 7] = Default::default();
        for _ in 0..40 {
            r.idle(1);
            let told = [tel::BETA, tel::FORCE].map(|s| r.tele(s));
            let read = ["glass.beta", "glass.force"].map(|k| figure(&r.value(k)));
            for (said, told) in read.into_iter().zip(told) {
                assert!((said - told).abs() < 1e-3, "{what}: {said}, not {told}");
            }
            let Some(dot) = r.hits().dot else { continue };
            let limits = ["glass.lo", "glass.hi"].map(|k| figure(&r.value(k)));
            // The wedge passes through the limits the voice reports: their shares, one.
            let (lo, hi) = (r.tele(tel::FMIN), r.tele(tel::FMAX));
            let shares = [limits[0] / lo.max(1e-6), limits[1] / hi.max(1e-6)];
            let all = [
                told[0], told[1], limits[0], limits[1], dot.x, shares[0], shares[1],
            ];
            for (list, v) in seen.iter_mut().zip(all) {
                list.push(v);
            }
        }
        assert!(seen[0].len() > 20, "{what}: the bow on the string");
        seen.map(|mut v| {
            v.sort_by(f32::total_cmp);
            v[v.len() / 2]
        })
    };
    for (inst, key) in [(0.0, 57), (1.0, 38), (2.0, 74), (3.0, 62)] {
        r.set("inst", inst);
        r.set("dyn", 0.6);
        r.play(key, 100);
        r.idle(24);
        let before = middle(&mut r, &format!("instrument {inst}, at 60 %"));
        let q = r.control("dyn");
        let from = egui::pos2(q.left() + 26.0 * r.k(), q.center().y);
        r.drag(from, egui::vec2(0.0, 600.0));
        assert_eq!(r.get("dyn"), 0.0, "the knob at its foot");
        r.idle(24);
        let what = format!("instrument {inst}, at 0 %");
        assert!(r.tele(tel::ALIVE) > 0.5, "{what}: the note still sounds");
        assert!(r.tele(tel::DYNAMIC) < 0.01, "{what}: the bow took it");
        let after = middle(&mut r, &what);
        for share in [before[5], before[6], after[5], after[6]] {
            assert!((share - 1.0).abs() < 0.02, "{what}: the wedge, {share}");
        }
        // Softer: the bow further from the bridge and lighter, the region lower.
        let what = format!("{what}: {after:?}, from {before:?}");
        assert!(after[0] > 1.15 * before[0], "the contact, {what}");
        assert!(after[1] < 0.75 * before[1], "the force, {what}");
        assert!(after[2] < 0.9 * before[2], "the wedge's foot, {what}");
        assert!(after[3] < 0.85 * before[3], "the wedge's top, {what}");
        assert!(after[4] > before[4] + 5.0 * r.k(), "the point, {what}");
        r.stop(key);
    }
}

#[test]
fn a_tremolo_s_strokes_are_light_and_a_pluck_has_no_bow() {
    let _turn = turn();
    let mut r = Rig::new();
    r.set("tech", 2.0);
    assert!(r.hits().dot.is_none(), "at rest only the contact is known");
    r.play(57, 90);
    let (mut under, mut seen) = (0, 0);
    for _ in 0..60 {
        r.idle(1);
        assert!((figure(&r.value("glass.force")) - r.tele(tel::FORCE)).abs() < 1e-3);
        if r.hits().dot.is_some() {
            seen += 1;
            under += usize::from(r.tele(tel::FORCE) < r.tele(tel::FMIN));
        }
    }
    assert!(seen > 20, "the strokes' point: {seen} of 60 frames");
    assert!(
        under * 10 >= seen * 8,
        "light: {under} of {seen} under the wedge"
    );
    r.stop(57);

    r.set("tech", 1.0);
    r.play(57, 90);
    r.idle(4);
    assert_eq!(r.tele(tel::FORCE), 0.0, "no bow on a plucked string");
    assert!(r.hits().value("glass.force").is_none());
    assert_eq!(r.value("glass.pluck"), "22 %");
    assert_eq!(r.value("vib.said"), "no vibrato");
    r.stop(57);
    // A note bowed by the setting again.
    r.set("tech", 0.0);
    assert!(r.hits().dot.is_some());
}

/// The vibrato drawn is the vibrato played: silent for the delay, then its depth and rate.
#[test]
fn the_first_second_is_the_note_s_own_vibrato() {
    let _turn = turn();
    let mut r = Rig::new();
    // Without the wander no picture can know.
    r.set("vib.var", 0.0);
    for (key, vel, delay, rate) in [(57, 70, 300.0, 1.0), (62, 115, 130.0, 1.3)] {
        r.set("vib.delay", delay);
        r.set("vib.rate", rate);
        r.app.engine.note_on(r.track, key, vel);
        let mut heard = Vec::new();
        let since = std::time::Instant::now();
        while heard.len() < 120 {
            r.idle(1);
            if r.tele(tel::ALIVE) > 0.5 && r.tele(tel::KEY) == f32::from(key) {
                heard.push(r.tele(tel::VIBRATO));
            }
            assert!(since.elapsed().as_secs() < 180, "{key} never sounded");
        }
        let fs = cantus_engine::inst::arcus::settings(&r.spec());
        let v = front::vib::Vib::of(
            &fs,
            front::vib::Note {
                key: f32::from(key),
                dynamic: r.tele(tel::DYNAMIC),
            },
        );
        // Frame `i` ends (i + 1) sixtieths of a second into the note.
        let t = |i: usize| (i + 1) as f32 / 60.0;
        for (i, y) in heard.iter().enumerate() {
            let most = v.reach(t(i) + 0.018) + 0.05;
            assert!(y.abs() <= most, "{key} at {:.3} s: {y} over {most}", t(i));
        }
        let first = heard
            .iter()
            .position(|y| y.abs() > 0.1)
            .expect("it vibrates");
        assert!(
            (t(first) - v.delay).abs() < 0.12,
            "{key}: from {:.3} s, drawn from {:.3} s",
            t(first),
            v.delay
        );
        // Settled, over the last second: its depth, and its rate by the rising zeros.
        let late = &heard[60..];
        let deep = late.iter().fold(0f32, |m, y| m.max(y.abs()));
        assert!(
            (deep / v.cents - 1.0).abs() < 0.05,
            "{key}: {deep} ct, {v:?}"
        );
        let rising: Vec<f32> = (1..late.len())
            .filter(|&i| late[i - 1] < 0.0 && late[i] >= 0.0)
            .map(|i| i as f32 - late[i] / (late[i] - late[i - 1]))
            .collect();
        let cycles = (rising.len() - 1) as f32;
        let hz = 60.0 * cycles / (rising[rising.len() - 1] - rising[0]);
        assert!((hz / v.hz - 1.0).abs() < 0.03, "{key}: {hz} Hz, {v:?}");
        // And the words over the picture say it.
        let said = format!("\u{b1}{:.0} ct \u{b7} {:.1} Hz", v.cents, v.hz);
        assert_eq!(r.value("vib.said"), said);
        r.stop(key);
    }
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
    assert!(kept.contains("\"arcus\""), "{kept}");
    r.app.inst.arcus_front.hits = front::Hits::default();
    r.idle(3);
    assert!(
        !r.hits().picture.is_positive(),
        "the classic cards, not the bow"
    );
    choose_face(&mut r, window, "Bow");
    assert_eq!(r.view(), Some("bow"));
    assert!(front::on());
    r.idle(3);
    assert!(r.hits().picture.is_positive());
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

/// The playing takes a knob's place and the knob says so, with a real note and a keyboard's
/// controllers through the engine: the dot stands at the value the engine bows with, and the
/// help line says what gives it, in both languages. At rest there is no dot.
#[test]
fn a_knob_the_playing_takes_the_place_of_shows_what_is_in_force() {
    use cantus_ui::i18n::{set_thread_locale, Locale};
    let _turn = turn();
    let mut r = Rig::new();
    r.app.select_track(r.track);
    let live = |r: &Rig, key: &str| {
        let all = &r.hits().live;
        all.iter().find(|(k, _)| k == key).map(|(_, v)| *v)
    };
    let is = |r: &Rig, key: &str, want: f32, what: &str| {
        let v = live(r, key).unwrap_or_else(|| panic!("{what}: no dot on {key}"));
        assert!((v - want).abs() < 6e-3, "{what}: {v}, not {want}");
    };
    let dynamic = |r: &Rig| r.control("dyn").center();

    // At rest no dot, and the help line already says who sets the dynamic by default.
    r.set("dyn", 0.6);
    assert_eq!(r.hits().live, Vec::new(), "at rest");
    let at = dynamic(&r);
    let said = r.told(at);
    assert!(said.contains("velocity sets it, not the knob"), "{said}");
    assert!(!said.contains("Sounding"), "{said}");

    // The knob's own: nothing takes its place, so no dot under a note either.
    r.set("vel.dyn", 0.0);
    r.play(57, 100);
    r.idle(6);
    assert_eq!(r.hits().live, Vec::new(), "the knob plays");
    // The velocity's share.
    r.set("vel.dyn", 1.0);
    r.idle(6);
    is(&r, "dyn", r.tele(tel::ASKED), "what the engine says");
    is(&r, "dyn", 100.0 / 127.0, "the velocity");
    let said = r.told(at);
    assert!(said.contains("Sounding at 79"), "{said}");
    r.set("vel.dyn", 0.5);
    r.idle(6);
    let said = r.told(at);
    assert!(said.contains("50 % of it is the notes"), "{said}");

    // The mod wheel, then the pedal over it.
    r.controller(1, 32);
    is(&r, "dyn", 32.0 / 127.0, "the mod wheel");
    r.controller(11, 64);
    is(&r, "dyn", 32.0 / 127.0 * 64.0 / 127.0, "the pedal");
    for (lang, by, pedal) in [
        (Locale::En, "A controller holds", "expression pedal (CC11)"),
        (
            Locale::Es,
            "Un controlador lleva la din\u{e1}mica",
            "pedal de expresi\u{f3}n (CC11)",
        ),
    ] {
        set_thread_locale(lang);
        r.idle(2);
        let said = r.told(at);
        assert!(said.contains(by) && said.contains(pedal), "{said}");
    }
    set_thread_locale(Locale::En);
    // The vibrato's own controller brings it in at once.
    assert_eq!(live(&r, "vib.delay"), None);
    r.set("vib.delay", 400.0);
    r.controller(21, 100);
    is(&r, "vib.delay", 0.0, "the vibrato's controller");
    let said = r.told(r.control("vib.delay").center());
    assert!(said.contains("comes in with no delay"), "{said}");
    r.stop(57);
    assert_eq!(r.hits().live, Vec::new(), "at rest again");

    // A finger's slide on the key, as the engine reports it.
    let mut t = r.app.inst_telemetry();
    t[0] = 1.0;
    t[tel::ALIVE] = 1.0;
    t[tel::KEY] = 57.0;
    t[tel::ASKED] = 0.6;
    t[tel::CONTACT] = 1.3;
    t[tel::OVER] = tel::BY_SLIDE as f32;
    r.app.inst.injected = Some(t);
    r.idle(3);
    is(&r, "bow.pos", 1.3, "the slide");
    let said = r.told(r.control("bow.pos").center());
    assert!(said.contains("slide on the key"), "{said}");
}

/// Two modulations on a knob draw two rings round it, whole when they carry it from end to
/// end: none comes within 4 board points of any word, in either language.
#[test]
fn two_modulations_rings_stand_clear_of_every_word() {
    use cantus_core::inst::modulation::{connections, free_slot, SLOTS};
    use cantus_ui::i18n::{set_thread_locale, Locale};
    type Ink = Vec<(egui::Pos2, egui::Color32)>;
    // A vertex as painted, to tell a frame's from the one before.
    fn mark((at, c): &(egui::Pos2, egui::Color32)) -> (u32, u32, egui::Color32) {
        (at.x.to_bits(), at.y.to_bits(), *c)
    }
    fn walk(s: &egui::Shape, clip: egui::Rect, out: &mut Ink) {
        match s {
            egui::Shape::Mesh(m) => out.extend(
                m.vertices
                    .iter()
                    .filter(|v| clip.contains(v.pos))
                    .map(|v| (v.pos, v.color)),
            ),
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, out)),
            _ => {}
        }
    }
    fn ink(r: &mut Rig) -> Ink {
        let mut out = Ink::new();
        for s in r.shapes(Vec::new(), egui::Modifiers::NONE) {
            walk(&s.shape, s.clip_rect, &mut out);
        }
        out
    }
    let _turn = turn();
    let mut r = Rig::new();
    let kind = InstrumentKind::BowedString;
    let keys: Vec<String> = r
        .names()
        .into_iter()
        .filter(|n| kind.param(n).is_some() && kind.modulatable(n) && r.hits().value(n).is_some())
        .collect();
    for key in [
        "dyn",
        "bow.pos",
        "bow.force",
        "bow.speed",
        "vib.rate",
        "gain",
    ] {
        assert!(keys.iter().any(|k| k == key), "{key} in {keys:?}");
    }
    let mut least = (f32::MAX, String::new());
    for lang in [Locale::En, Locale::Es] {
        set_thread_locale(lang);
        for key in &keys {
            // The modulations the sound comes with, off: the two are the test's own.
            let spec = r.spec();
            for made in connections(&spec).filter(|c| c.dst == key.as_str()) {
                r.app.remove_modulation(r.track, made.slot);
            }
            // From the knob's foot, a depth of one: the ring is whole.
            r.set(key, kind.param(key).unwrap().min);
            r.idle(2);
            let before = ink(&mut r);
            let steps = r.steps();
            for source in ["lfo1", "vel"] {
                let slot = free_slot(&r.spec()).expect("a free slot") - 1;
                r.app.connect_modulation(r.track, source, key);
                r.set(SLOTS[slot].amt, 1.0);
            }
            let spec = r.spec();
            let made = connections(&spec).filter(|c| c.dst == key.as_str() && c.amount == 1.0);
            assert_eq!(made.count(), 2, "{lang:?} {key}: two whole modulations");
            r.idle(2);
            // The rings: what is painted near the knob that was not there. The knob stands
            // where it stood and nothing sounds, so all else in the cell is as it was.
            let k = r.k();
            let cell = r.control(key);
            let was: std::collections::HashSet<_> = before.iter().map(mark).collect();
            let rings: Vec<egui::Pos2> = ink(&mut r)
                .into_iter()
                .filter(|v| {
                    v.1.a() > 0 && cell.expand(20.0 * k).contains(v.0) && !was.contains(&mark(v))
                })
                .map(|(at, _)| at)
                .collect();
            let what = format!("{lang:?} {key}");
            assert!(
                rings.len() > 100,
                "{what}: two rings, {} points",
                rings.len()
            );
            let ring = egui::Rect::from_points(&rings);
            assert!(ring.width() > 36.0 * k, "{what}: whole, {ring:?}");
            let words = r.words(egui::Rect::EVERYTHING);
            assert!(words.len() > 20, "{what}: the face's words");
            for (word, rect, _) in &words {
                for at in &rings {
                    let gap = rect.distance_to_pos(*at) / k;
                    if gap < least.0 {
                        least = (gap, format!("{what}: \u{ab}{word}\u{bb}"));
                    }
                }
            }
            while r.steps() > steps {
                r.undo();
            }
        }
    }
    set_thread_locale(Locale::En);
    println!("least: {least:?}");
    assert!(
        least.0 >= 4.0,
        "{:.2} board points from {}",
        least.0,
        least.1
    );
}
