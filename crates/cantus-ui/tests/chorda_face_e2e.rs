//! Chorda's music desk end to end (round 51, ADR 0190; `docs/round51/faces7.md`), on the
//! boot path: an app made by `CantusApp::assemble` with the real engine handle and
//! processor, a Chorda on a track with its demo's concert grand, its editor opened as a user
//! opens it, Play view.
//!
//! - The desk is the Play view's face: what it shows is the instrument's (the knobs, the
//!   lid's angle, where you listen, the five microphones' levels, the pedals, the dampers on
//!   the strings by the voice's own law), the scene stands in the frame at the board's
//!   place, and every control of the classic Play view is on it.
//! - A knob, the lid's tip, the listener's dot, a microphone's fader and a pedal set the
//!   real parameter, one undo step each; the lid's stops and the places on the stage are
//!   clicked; a value is typed in what it reads (the lid in degrees); a double-click takes
//!   each kind of control to its default, one step; two drags of the lid on the picture are
//!   two steps.
//! - The piano takes the same share of its picture at every scale, its four menus stand in
//!   one row in both languages at the smallest one, evenly apart; the fallboard's groups
//!   keep the same margins, its names on one line and its wells on another; every download
//!   says its size the same way, ending where the rules do; the pedals' names and values
//!   are whole and apart.
//! - The source list switches the model, folds the previous one, filters, scrolls to
//!   *Install from a file…*, opens the content window, and plays a recorded piano that is on
//!   disk — whose own microphones the faders then are. On a small
//!   screen, where the letters are larger than the board's, its words are still whole.
//! - The keyboard plays, and a note the engine plays lights its key; the pedals and the
//!   dampers follow the player's feet (controllers 64 and 67) through the engine.
//! - *Classic* is chosen from the ⋯ menu and kept in the settings, and back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::inst::chorda_source::{self as cs, SourceChoice};
use cantus_core::inst_out::{key, OutputField};
use cantus_core::*;
use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::Files;
use cantus_ui::views::inst::chorda::{desk, view as scene_view};
use cantus_ui::views::inst::View;
use cantus_ui::CantusApp;
use std::collections::BTreeMap;
use std::path::Path;

/// The Salamander's pack, the recorded piano a new Chorda is offered first.
const SALAMANDER: &str = "salamander-grand-piano";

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
    /// The content folder: each rig's own.
    content: tempfile::TempDir,
    /// The screen, points, and its pixels to a point.
    screen: egui::Vec2,
    ppp: f32,
}

const SIZE: egui::Vec2 = egui::Vec2::new(1700.0, 1100.0);

impl Rig {
    fn new() -> Rig {
        cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
        cantus_ui::views::fx::unit_view::set_view(desk::UNIT, desk::NEW);
        let mut p = Project::new("Chorda");
        let mut t = p.make_track("Piano");
        t.strip = Some(p.strips[0].id);
        t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Chorda));
        let track = t.id;
        p.tracks.push(t);
        let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
        let ctx = egui::Context::default();
        cantus_ui::design::install_fonts(&ctx);
        cantus_ui::design::install_style(&ctx);
        let (engine, proc_) = EngineHandle::manual(48_000.0);
        let mut app = CantusApp::assemble(&ctx, files, Some(p), engine, None, None, None, false);
        let content = tempfile::tempdir().unwrap();
        app.samples.content_root = Some(content.path().to_path_buf());
        let mut r = Rig {
            app,
            proc_,
            ctx,
            t: 0.0,
            track,
            content,
            screen: SIZE,
            ppp: 1.0,
        };
        // The board's instrument: the demo's concert grand.
        cantus_ui::views::inst::demo_setup(&mut r.app, track, InstrumentKind::Chorda);
        // The engine plays here: no demo telemetry.
        r.app.inst.injected = None;
        r.app.open_inst_editor(track);
        r.app.inst.view = View::Play;
        r.idle(6);
        r
    }

    /// The Salamander as if it had been downloaded: its receipt, and its instrument file
    /// with one short sample in place of its hundreds.
    fn with_salamander(&mut self) {
        let dir = self.content.path().join(SALAMANDER);
        let pack = self
            .app
            .samples
            .content()
            .manifest()
            .pack(SALAMANDER)
            .expect("in the manifest")
            .clone();
        std::fs::create_dir_all(&dir).unwrap();
        let spec = hound::WavSpec {
            channels: 2,
            sample_rate: 48_000,
            bits_per_sample: 24,
            sample_format: hound::SampleFormat::Int,
        };
        let mut w = hound::WavWriter::create(dir.join("c4.wav"), spec).unwrap();
        for i in 0..24_000 {
            let v = (i as f32 * 261.63 / 48_000.0 * std::f32::consts::TAU).sin() * 0.3;
            for _ in 0..2 {
                w.write_sample((v * 8_388_607.0) as i32).unwrap();
            }
        }
        w.finalize().unwrap();
        let sfz = "<region> sample=c4.wav lokey=0 hikey=127 pitch_keycenter=60\n";
        for i in &pack.instruments {
            std::fs::write(dir.join(&i.file), sfz).unwrap();
        }
        let receipt = cantus_content::Receipt {
            id: pack.id.clone(),
            version: pack.version,
            name: pack.name.clone(),
            licence: pack.licence.clone(),
            licence_url: pack.licence_url.clone(),
            licence_file: pack.licence_file.clone(),
            credits: pack.credits.clone(),
            attribution: pack.attribution.clone(),
            instruments: pack.instruments.clone(),
            installed_at: 0,
            files: 2,
            bytes: 742_000_000,
        };
        std::fs::write(
            dir.join(cantus_content::install::RECEIPT),
            serde_json::to_string(&receipt).unwrap(),
        )
        .unwrap();
        let manifest = self.app.samples.content().manifest().clone();
        let m = cantus_content::Manager::new(self.content.path(), manifest);
        self.app.samples.set_content(m);
        self.idle(3);
    }

    fn frame(&mut self, events: Vec<egui::Event>) {
        self.frame_mods(events, egui::Modifiers::NONE);
    }

    /// One frame with `events`, the modifiers held first (as egui-winit sends them).
    fn frame_mods(&mut self, events: Vec<egui::Event>, modifiers: egui::Modifiers) {
        self.shapes(events, modifiers);
    }

    /// [`Self::frame_mods`], and what it painted on the editor's own layer: the app behind it
    /// is not the face's.
    fn shapes(
        &mut self,
        mut events: Vec<egui::Event>,
        modifiers: egui::Modifiers,
    ) -> Vec<egui::epaint::ClippedShape> {
        events.insert(0, egui::Event::ModifiersChanged(modifiers));
        let mut buf = vec![0f32; 800 * 2];
        self.proc_.process(&mut buf, 2);
        self.t += 1.0 / 60.0;
        let mut viewports = egui::ViewportIdMap::default();
        viewports.insert(
            egui::ViewportId::ROOT,
            egui::ViewportInfo {
                native_pixels_per_point: Some(self.ppp),
                ..Default::default()
            },
        );
        let input = egui::RawInput {
            viewports,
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

    /// The words painted in `area` and their ink, those their clip hides left out.
    fn words(&mut self, area: egui::Rect) -> Vec<(String, egui::Rect)> {
        fn walk(s: &egui::Shape, clip: egui::Rect, out: &mut Vec<(String, egui::Rect)>) {
            match s {
                egui::Shape::Text(t) => {
                    let ink = t.visual_bounding_rect();
                    if clip.contains(ink.center()) {
                        out.push((t.galley.text().to_string(), ink));
                    }
                }
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        for s in self.shapes(Vec::new(), egui::Modifiers::NONE) {
            walk(&s.shape, s.clip_rect, &mut out);
        }
        out.retain(|(_, r)| area.contains(r.center()));
        out
    }

    /// The words painted in `area` and the baseline each stands on.
    fn lines(&mut self, area: egui::Rect) -> Vec<(String, f32)> {
        fn walk(s: &egui::Shape, out: &mut Vec<(String, egui::Rect, f32)>) {
            match s {
                egui::Shape::Text(t) => {
                    let row = t.galley.rows.first();
                    if let Some((r, g)) = row.and_then(|r| Some((r, r.row.glyphs.first()?))) {
                        let said = t.galley.text().to_string();
                        let line = t.pos.y + r.pos.y + g.pos.y;
                        out.push((said, t.visual_bounding_rect(), line));
                    }
                }
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        let mut out = Vec::new();
        for s in self.shapes(Vec::new(), egui::Modifiers::NONE) {
            walk(&s.shape, &mut out);
        }
        out.into_iter()
            .filter(|(_, r, _)| area.contains(r.center()))
            .map(|(said, _, line)| (said, line))
            .collect()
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

    fn undo(&mut self) {
        self.app.undo();
        self.idle(2);
    }

    fn set(&mut self, key: &str, value: f32) {
        self.app.set_inst_value(self.track, key, value, false);
        self.idle(2);
    }

    /// Two clicks in a row at `at`.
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
        let size = cantus_ui::views::inst::editor_size(InstrumentKind::Chorda) * scale + around;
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

    /// Controller `cc` at `value` from a keyboard, to the track chosen. By the engine's
    /// messages: a handle with no device (`EngineHandle::manual`) has no port's queue, only a
    /// sender whose other end is gone.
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

    /// A point of the lid on the picture with the lid under it for a few points more, clear
    /// of the menus.
    fn on_lid(&self) -> egui::Pos2 {
        let pic = scene_view::picture_rect(&self.ctx, self.track).expect("the scene drew");
        let over = scene_view::overlay_rects(&self.ctx, self.track);
        let sc = self.app.inst.chorda.scene_of(self.track).expect("a scene");
        let lid = |q: egui::Pos2| sc.pick(pic, q) == Some(cantus_ui::scene::Picked::Lid);
        (0..120)
            .flat_map(|j| (0..200).map(move |i| (i, j)))
            .map(|(i, j)| {
                let share = egui::vec2((i as f32 + 0.5) / 200.0, (j as f32 + 0.5) / 120.0);
                pic.min + share * pic.size()
            })
            .find(|q| {
                !over.iter().any(|o| o.expand(4.0).contains(*q))
                    && [0.0, 4.0, 8.0, 12.0]
                        .iter()
                        .all(|d| lid(*q + egui::vec2(0.0, *d)))
            })
            .expect("the lid on the picture")
    }

    fn hits(&self) -> &desk::Hits {
        &self.app.inst.chorda.desk.hits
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

    /// The board's point (`x`, `y`) on the screen, by where the picture stands.
    fn at(&self, x: f32, y: f32) -> egui::Pos2 {
        let q = self.hits().picture;
        q.min + egui::vec2(x - 261.0, y - 62.0) * self.k()
    }

    /// A board point, in screen points.
    fn k(&self) -> f32 {
        self.hits().picture.width() / 597.0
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
            .get(desk::UNIT)
            .map(String::as_str)
    }
}

/// The model's microphones' level keys.
fn levels() -> Vec<String> {
    cs::model_outputs()
        .iter()
        .map(|o| key(o.id, OutputField::Level))
        .collect()
}

/// The dampers' contact at `pedal`, worked out apart from the code: the voice's smooth step
/// from 15 % to 65 % of the travel.
fn contact(pedal: f32) -> f32 {
    let t = ((pedal - 0.15) / 0.5).clamp(0.0, 1.0);
    1.0 - t * t * (3.0 - 2.0 * t)
}

#[test]
fn the_desk_shows_the_instrument_and_keeps_every_control() {
    let _turn = turn();
    let r = Rig::new();
    assert!(desk::on(), "a new install wears the music desk");
    // The scene stands in the frame, where the board has it.
    let picture = r.hits().picture;
    assert!(picture.is_positive(), "the picture drawn");
    let ratio = picture.width() / picture.height();
    assert!((ratio - 597.0 / 397.0).abs() < 0.01, "{picture:?}");
    let scene = scene_view::picture_rect(&r.ctx, r.track).expect("the scene drew");
    for (a, b) in [
        (scene.min.x, picture.min.x),
        (scene.min.y, picture.min.y),
        (scene.max.x, picture.max.x),
        (scene.max.y, picture.max.y),
    ] {
        assert!((a - b).abs() <= 1.5, "the scene {scene:?} in {picture:?}");
    }
    // The knobs read the instrument.
    for k in ["hardness", "dynamics", "sympathy", "body", "decay"] {
        let want = r.get(k) * 100.0;
        assert!((r.num(k) - want).abs() < 0.6, "{k}: {}", r.value(k));
    }
    for k in ["tilt", "gain"] {
        assert!((r.num(k) - r.get(k)).abs() < 0.06, "{k}: {}", r.value(k));
    }
    assert!(r.value("gain").starts_with("+4.8"), "the concert grand's");
    assert!(!r.value("vel.curve").is_empty());
    // The lid in the scene's degrees: open on its full stick, 36.
    assert_eq!(r.value("lid"), format!("{:.0}\u{b0}", r.get("lid") * 36.0));
    assert!((r.num("persp") - r.get("persp") * 100.0).abs() < 0.6);
    // The model's five microphones at the mixer's levels.
    let levels = levels();
    assert_eq!(levels.len(), 5);
    for l in &levels {
        assert!(
            (r.num(l) - r.get(l)).abs() < 0.06,
            "{l} reads {}",
            r.value(l)
        );
        assert!(r.value(l).ends_with(" dB"), "{l} reads {}", r.value(l));
    }
    // The note under them says what is so: while the model plays them together, that.
    let together = r.value("mics.note") == "For now the model plays them together.";
    assert_eq!(together, !cs::MODEL_RENDERS_OUTPUTS);
    // The pedal up: the dampers rest whole on the strings.
    assert_eq!(r.value("pedal.now"), "0%");
    assert_eq!(r.value("dampers.now"), "100 %");
    // The inventory: every control of the classic Play view, here.
    let mut want: Vec<String> = [
        "hardness",
        "dynamics",
        "vel.curve",
        "sympathy",
        "body",
        "decay",
        "tilt",
        "gain",
        "lid",
        "lid.0",
        "lid.1",
        "lid.2",
        "persp",
        "persp.0",
        "persp.1",
        "persp.2",
        "mixer",
        "pedal",
        "una",
        "damper",
        "dampers",
        "tab.0",
        "tab.1",
        "tab.2",
        "model.2",
        "previous",
        "manage",
    ]
    .map(String::from)
    .to_vec();
    want.extend(levels);
    want.push(format!("row.{SALAMANDER}"));
    want.push(format!("get.{SALAMANDER}"));
    let names = r.names();
    let missing: Vec<&String> = want.iter().filter(|w| !names.contains(w)).collect();
    assert!(
        missing.is_empty(),
        "not on the face: {missing:?}\n{names:?}"
    );
    // The scene keeps its own four menus and its key over the picture.
    let over = scene_view::overlay_rects(&r.ctx, r.track);
    assert!(over.len() >= 3, "the piano, its finish, the mics, the room");
    for o in &over {
        assert!(picture.expand(1.0).contains_rect(*o), "{o:?} in the frame");
    }
}

#[test]
fn knobs_lid_listener_faders_and_pedals_set_it_one_undo_step_each() {
    let _turn = turn();
    let mut r = Rig::new();
    // A knob.
    let before = r.get("hardness");
    let knob = r.control("hardness");
    r.drag(
        knob.center() - egui::vec2(0.0, 20.0),
        egui::vec2(0.0, -40.0),
    );
    let after = r.get("hardness");
    assert!(after > before + 0.1, "Hardness turned up: {after}");
    assert!((r.num("hardness") - after * 100.0).abs() < 0.6);
    r.undo();
    assert_eq!(r.get("hardness"), before, "one undo step");

    // The lid's tip, dragged round its hinge from the full stick to ten degrees.
    let tip = |r: &Rig, degrees: f32| {
        let a = degrees.to_radians();
        r.at(925.0 + 96.0 * a.cos(), 178.0 - 96.0 * a.sin())
    };
    r.app.set_inst_value(r.track, "lid", 1.0, false);
    r.idle(2);
    let (from, to) = (tip(&r, 36.0), tip(&r, 10.0));
    r.drag(from, to - from);
    assert!((r.get("lid") * 36.0 - 10.0).abs() < 0.8, "{}", r.get("lid"));
    assert_eq!(r.value("lid"), "10\u{b0}");
    r.undo();
    assert_eq!(r.get("lid"), 1.0, "one undo step");
    // Near the short stick it rests on it.
    let to = tip(&r, 19.0);
    r.drag(from, to - from);
    assert!(
        (r.get("lid") * 36.0 - 20.0).abs() < 1e-3,
        "{}",
        r.get("lid")
    );
    r.undo();
    // Its stops, clicked.
    r.press("lid.0");
    assert_eq!(r.get("lid"), 0.0, "closed");
    r.press("lid.1");
    assert!((r.get("lid") - 20.0 / 36.0).abs() < 1e-4, "the short stick");
    r.undo();
    r.undo();
    assert_eq!(r.get("lid"), 1.0);

    // Where you listen: the dot follows the pointer along the stage; a place is clicked.
    let was = r.get("persp");
    let from = r.at(889.0 + 204.0 * was, 254.0);
    let to = r.at(889.0 + 204.0 * 0.8, 254.0);
    r.drag(from, to - from);
    assert!((r.get("persp") - 0.8).abs() < 0.01, "{}", r.get("persp"));
    r.undo();
    assert_eq!(r.get("persp"), was, "one undo step");
    r.press("persp.2");
    assert_eq!(r.get("persp"), 1.0, "the audience");
    r.undo();

    // A microphone's fader: up to the law's end, +6 dB; down to its foot, silence.
    let l = levels()[1].clone();
    let mid = r.control(&l).center();
    r.drag(mid, egui::vec2(500.0 * r.k(), 0.0));
    assert!(
        (r.get(&l) - 6.0).abs() < 1e-3,
        "the end is +6: {}",
        r.get(&l)
    );
    r.undo();
    assert_eq!(r.get(&l), 0.0, "one undo step");
    r.drag(mid, egui::vec2(-500.0 * r.k(), 0.0));
    assert!(r.get(&l) <= -95.9, "{}", r.get(&l));
    assert!(r.value(&l).contains('\u{221e}'), "{}", r.value(&l));
    r.undo();

    // The pedal follows the pointer; the dampers' dot follows the pedal by the voice's law.
    let lane = r.control("pedal.lane");
    r.drag(lane.left_center(), egui::vec2(lane.width() * 0.5, 0.0));
    let pedal = r.get("pedal");
    assert!((pedal - 0.5).abs() < 0.01, "{pedal}");
    assert_eq!(r.value("pedal.now"), "50%");
    let want = contact(pedal) * 100.0;
    assert!(
        (r.num("dampers.now") - want).abs() < 0.6,
        "{} for {want}",
        r.value("dampers.now")
    );
    r.undo();
    assert_eq!(r.get("pedal"), 0.0, "one undo step");
    for k in ["una", "damper"] {
        let was = r.get(k);
        let c = r.control(&format!("{k}.lane"));
        r.drag(c.right_center(), egui::vec2(-c.width() * 0.5, 0.0));
        assert!((r.get(k) - 0.5).abs() < 0.03, "{k}: {}", r.get(k));
        r.undo();
        assert_eq!(r.get(k), was, "{k}: one undo step");
    }
    // Taken by its name a row moves from where it is, and does not jump to the pointer.
    r.set("una", 0.5);
    let (row, lane) = (r.control("una"), r.control("una.lane"));
    let from = egui::pos2(row.left() + 6.0 * r.k(), row.center().y);
    r.drag(from, egui::vec2(lane.width() * 0.2, 0.0));
    let now = r.get("una");
    assert!(now > 0.6 && now < 0.72, "by its name: {now}");
}

#[test]
fn a_value_is_typed_in_what_it_reads_and_a_double_click_resets_it() {
    let _turn = turn();
    let mut r = Rig::new();
    let at = r.control("lid").center();
    r.type_into(at, "18");
    assert!(
        (r.get("lid") * 36.0 - 18.0).abs() < 0.1,
        "18 typed set {} degrees",
        r.get("lid") * 36.0
    );
    let l = levels()[2].clone();
    let at = r.control(&l).center();
    r.type_into(at, "-6");
    assert!((r.get(&l) + 6.0).abs() < 0.01, "{}", r.get(&l));
    assert!((r.num(&l) + 6.0).abs() < 0.06, "{}", r.value(&l));
    let at = r.control("persp").center();
    r.type_into(at, "60");
    assert!((r.get("persp") - 0.6).abs() < 0.006, "{}", r.get("persp"));
    // Double-click: back to the default, one step, on each kind of control.
    let mut keys: Vec<String> = [
        "hardness", "dynamics", "gain", "lid", "persp", "pedal", "una", "damper",
    ]
    .map(String::from)
    .to_vec();
    keys.push(l);
    for k in keys {
        let info = InstrumentKind::Chorda.param(&k).expect("a parameter");
        let (min, max, home) = (info.min, info.max, info.default);
        let near = min + (max - min) * 0.3;
        let away = if (near - home).abs() < 0.05 * (max - min) {
            min + (max - min) * 0.6
        } else {
            near
        };
        r.set(&k, away);
        assert_ne!(r.get(&k), home, "{k}");
        let steps = r.steps();
        let at = r.control(&k).center();
        r.double_click(at);
        assert_eq!(r.get(&k), home, "{k}: its default");
        assert_eq!(r.steps(), steps + 1, "{k}: one step");
        r.undo();
        assert_eq!(r.get(&k), away, "{k}: undone");
    }
}

#[test]
fn each_drag_of_the_lid_on_the_picture_is_a_step() {
    let _turn = turn();
    cantus_ui::scene::set_blocking(true);
    let mut r = Rig::new();
    r.set("lid", 1.0);
    r.idle(40);
    let steps = r.steps();
    let from = r.on_lid();
    r.drag(from, egui::vec2(0.0, 40.0 * r.k()));
    let first = r.get("lid");
    assert!(first < 1.0, "the lid came down: {first}");
    assert_eq!(r.steps(), steps + 1, "the first drag: one step");
    // Its glide over, dragged again: a step of its own, not the first one's.
    r.idle(40);
    let from = r.on_lid();
    let by = if first > 0.4 { 30.0 } else { -30.0 };
    r.drag(from, egui::vec2(0.0, by * r.k()));
    assert_ne!(r.get("lid"), first, "dragged again");
    assert_eq!(r.steps(), steps + 2, "the second drag: another");
    r.undo();
    assert_eq!(r.get("lid"), first);
    r.undo();
    assert_eq!(r.get("lid"), 1.0);
    cantus_ui::scene::set_blocking(false);
}

#[test]
fn the_piano_is_framed_the_same_at_every_scale() {
    let _turn = turn();
    cantus_ui::scene::set_blocking(true);
    let mut r = Rig::new();
    r.screen = egui::vec2(3400.0, 2200.0);
    let mut seen = Vec::new();
    for scale in [0.75, 1.0, 1.5] {
        r.scale(scale);
        let size = r.hits().picture.size();
        let scene = r.app.inst.chorda.scene_of(r.track).expect("a scene");
        let built = scene.built().expect("built");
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

/// The picture's four menus — the piano, its finish, the room, *Show mics* — in one row with
/// even gaps and their words whole, with every piano, finish and room.
fn four_in_a_row(r: &mut Rig, said: &str) {
    use cantus_core::inst::chorda_look::{Body, Finish, BODY_KEY, FINISH_KEY};
    use cantus_core::inst::room_look::{RoomKind, ROOM_KEY};
    use cantus_ui::i18n::t;
    use cantus_ui::kit::widgets;
    // Every room beside the longest names, then the other names beside the longest room.
    let mut looks: Vec<(Body, Finish, RoomKind)> = RoomKind::ALL
        .iter()
        .map(|room| (Body::Concert, Finish::White, *room))
        .collect();
    looks.extend([
        (Body::Grand, Finish::Black, RoomKind::Stage),
        (Body::Parlour, Finish::Walnut, RoomKind::Stage),
        (Body::Upright, Finish::Rosewood, RoomKind::Stage),
        (Body::Concert, Finish::Maple, RoomKind::Stage),
    ]);
    for (body, finish, room) in looks {
        for (key, name) in [
            (BODY_KEY, body.key()),
            (FINISH_KEY, finish.key()),
            (ROOM_KEY, room.key()),
        ] {
            r.app.set_inst_text(r.track, key, Some(name.to_string()));
        }
        r.idle(2);
        widgets::record_fields(true);
        r.idle(1);
        let fields = widgets::take_fields();
        widgets::record_fields(false);
        let said = format!("{said}, {body:?}, {finish:?}, {room:?}");
        let over = scene_view::overlay_rects(&r.ctx, r.track);
        assert!(over.len() >= 3, "{said}: {over:?}");
        let (mics, chip, picture) = (over[1], over[2], r.hits().picture);
        let names = [t(body.label_key()), t(finish.label_key())];
        let field = |name: &String| {
            let f = fields
                .iter()
                .find(|(at, word)| word == name && picture.contains_rect(*at));
            f.unwrap_or_else(|| panic!("{said}: {name} in {fields:?}"))
                .0
        };
        let row = [field(&names[0]), field(&names[1]), chip, mics];
        let gaps = [0, 1, 2].map(|i: usize| row[i + 1].left() - row[i].right());
        for (at, gap) in row.iter().zip(gaps) {
            assert!((at.top() - mics.top()).abs() < 1.0, "{said}: {row:?}");
            assert!(gap > 5.0 * r.k(), "{said}: {gaps:?}");
            assert!((gap - gaps[0]).abs() < 1.1, "{said}: {gaps:?}");
        }
        // Whole: each word as it is written, inside its own box.
        let words = r.words(row[0].union(mics));
        let [body, finish] = names;
        for (word, at) in [
            (body, row[0]),
            (finish, row[1]),
            (t("scene.room"), chip),
            (t(room.label_key()), chip),
            (t("scene.mics"), mics),
        ] {
            let whole = words
                .iter()
                .any(|(w, ink)| *w == word && at.contains_rect(*ink));
            assert!(whole, "{said}: {word:?} whole in {at:?}: {words:?}");
        }
    }
}

#[test]
fn the_four_menus_stand_in_one_row_and_the_groups_keep_their_margins() {
    let _turn = turn();
    // Small screens at 200 %: the window is shrunk to fit, its letters by steps.
    for lang in [cantus_ui::i18n::Locale::En, cantus_ui::i18n::Locale::Es] {
        for screen in [egui::vec2(960.0, 540.0), egui::vec2(821.0, 462.0)] {
            let mut r = Rig::new();
            (r.screen, r.ppp) = (screen, 2.0);
            cantus_ui::i18n::set_thread_locale(lang);
            r.idle(12);
            assert!(r.k() < 0.7, "{lang:?}: shrunk to the screen: {}", r.k());
            let said = format!("{lang:?} on {screen:?}, at {}", r.k());
            four_in_a_row(&mut r, &said);
        }
    }
    let mut r = Rig::new();
    r.screen = egui::vec2(3400.0, 2200.0);
    r.idle(12);
    for lang in [cantus_ui::i18n::Locale::En, cantus_ui::i18n::Locale::Es] {
        cantus_ui::i18n::set_thread_locale(lang);
        for scale in [2.0, 1.25, 0.9, 0.75, 1.0] {
            r.scale(scale);
            four_in_a_row(&mut r, &format!("{lang:?} at {scale}"));
        }
        // The fallboard's groups, each between its rules or the board's ends.
        for (model, ends, groups) in [
            (
                2.0,
                [256.0, 489.0, 709.0, 863.0],
                [
                    &["hardness", "dynamics", "vel.curve"][..],
                    &["sympathy", "body", "decay"],
                    &["tilt", "gain"],
                ],
            ),
            (
                1.0,
                [256.0, 456.0, 650.0, 863.0],
                [
                    &["hardness", "dynamics", "vel.curve"][..],
                    &["sympathy", "body", "decay"],
                    &["tilt", "width", "gain"],
                ],
            ),
        ] {
            r.set("model", model);
            r.idle(3);
            for (i, names) in groups.iter().enumerate() {
                let mut x = r.at(ends[i], 0.0).x + 11.0 * r.k();
                for n in *names {
                    let c = r.control(n);
                    assert!(c.left() > x, "{n} of model {model}: {c:?} after {x}");
                    x = c.right() + 3.0 * r.k();
                }
                let end = r.at(ends[i + 1], 0.0).x - 11.0 * r.k();
                let last = r.control(names[names.len() - 1]);
                assert!(last.right() < end, "model {model}: {last:?} before {end}");
            }
            // One line of wells and one of names, the large knob's too.
            let foot = r.control("hardness").bottom();
            for n in groups.iter().flat_map(|g| g.iter()) {
                let c = r.control(n);
                assert!((c.bottom() - foot).abs() < 0.6, "{n}'s well: {c:?}, {foot}");
            }
            let band = egui::Rect::from_min_max(r.at(256.0, 541.0), r.at(863.0, 561.0));
            let names: Vec<String> = groups
                .iter()
                .flat_map(|g| g.iter())
                .map(|n| InstrumentKind::Chorda.param(n).unwrap().label_key)
                .flat_map(|key| [key.to_string(), format!("{key}.short")])
                .map(|key| cantus_ui::i18n::t(&key))
                .collect();
            let mut lines: Vec<f32> = r
                .lines(band)
                .into_iter()
                .filter(|(word, _)| names.contains(word))
                .map(|(_, line)| line)
                .collect();
            let all = groups.iter().map(|g| g.len()).sum::<usize>();
            assert_eq!(lines.len(), all, "{lang:?}: every name in {band:?}");
            lines.sort_by(f32::total_cmp);
            assert!(lines[all - 1] - lines[0] < 1.1, "{lang:?}: {lines:?}");
        }
        r.set("model", 2.0);
        // Every download in one form, its size, ending where the rules end.
        let gets: Vec<String> = r
            .names()
            .into_iter()
            .filter(|n| n.starts_with("get."))
            .collect();
        assert!(gets.len() > 1, "{:?}", r.names());
        for n in &gets {
            let said = r.value(n);
            let (size, unit) = said.split_once(' ').expect("a size and its unit");
            assert!(size.parse::<f32>().is_ok(), "{n} says {said}");
            assert!(["MB", "GB"].contains(&unit), "{n} says {said}");
            let end = r.at(238.0, 0.0).x;
            assert!((r.control(n).right() - end).abs() < 0.6, "{n}");
        }
    }
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
}

/// The three panels' titles stand on one line, and the picture's black edge is clear of its
/// own title's descenders (*p*, *y*) by 2 points of the board or more — on a small screen
/// too, where the letters are a tenth larger than the board's.
#[test]
fn the_picture_s_title_is_clear_of_its_frame_and_level_with_the_others() {
    use cantus_ui::i18n::{set_thread_locale, t, Locale};
    fn check(r: &mut Rig, said: &str) {
        let k = r.k();
        let edge = r.hits().picture.top() - 2.5 * k;
        let titles = egui::Rect::from_min_max(r.at(8.0, 36.0), r.at(1111.0, 62.0));
        let title = t("chorda.scene");
        let words = r.words(titles);
        let ink = words.iter().find(|(word, _)| *word == title);
        let ink = ink
            .unwrap_or_else(|| panic!("{said}: {title:?} in {words:?}"))
            .1;
        let gap = (edge - ink.bottom()) / k;
        assert!(gap >= 2.0, "{said}: {gap} over the picture's edge");
        let names = [
            title,
            t("chorda_source.title"),
            t("chorda_source.play.title"),
        ];
        let mut feet: Vec<f32> = r
            .lines(titles)
            .into_iter()
            .filter(|(word, _)| names.contains(word))
            .map(|(_, line)| line)
            .collect();
        assert_eq!(feet.len(), 3, "{said}: {names:?} in {words:?}");
        feet.sort_by(f32::total_cmp);
        assert!(feet[2] - feet[0] < 1.1, "{said}: one line: {feet:?}");
    }
    let _turn = turn();
    for lang in [Locale::En, Locale::Es] {
        let mut r = Rig::new();
        r.screen = egui::vec2(3400.0, 2200.0);
        set_thread_locale(lang);
        r.idle(12);
        for scale in [0.75, 1.0, 1.25, 1.5, 2.0] {
            r.scale(scale);
            check(&mut r, &format!("{lang:?} at {scale}"));
        }
        // A 1080-line screen at 200 %.
        let mut r = Rig::new();
        (r.screen, r.ppp) = (egui::vec2(960.0, 540.0), 2.0);
        set_thread_locale(lang);
        r.idle(12);
        assert!(r.k() < 0.7, "{lang:?}: shrunk to the screen: {}", r.k());
        check(&mut r, &format!("{lang:?}, small screen"));
    }
    set_thread_locale(Locale::En);
}

/// The pedals, a row each: the name whole, the slider clear of it and of the value, in both
/// languages at every scale of the window. The dampers' words stand beside the half pedal's
/// shade, not across its edge.
#[test]
fn the_pedals_names_and_values_are_whole_and_apart() {
    use cantus_ui::i18n::{set_thread_locale, t, Locale};
    let _turn = turn();
    let mut r = Rig::new();
    r.screen = egui::vec2(3400.0, 2200.0);
    for lang in [Locale::En, Locale::Es] {
        set_thread_locale(lang);
        for scale in [0.75, 1.0, 2.0] {
            r.scale(scale);
            for (key, name) in [
                ("pedal", "chorda_source.play.sustain"),
                ("una", "chorda_source.play.soft"),
                ("damper", "chorda.damper"),
            ] {
                r.set(key, 1.0);
                let (row, lane) = (r.control(key), r.control(&format!("{key}.lane")));
                let words = r.words(row);
                let k = r.k();
                let what = format!("{lang:?} at {scale}, {key}: {words:?}, {lane:?}");
                let name = t(name);
                let ink = words.iter().find(|(w, _)| *w == name);
                let (_, ink) = ink.unwrap_or_else(|| panic!("{name} whole: {what}"));
                assert!(ink.left() > row.left() - 1.0, "{what}");
                assert!(lane.left() - ink.right() > 9.0 * k, "{what}");
                let value = words.iter().find(|(w, _)| w.starts_with("100"));
                let (_, value) = value.unwrap_or_else(|| panic!("its value: {what}"));
                assert!(value.left() - lane.right() > 9.0 * k, "{what}");
            }
            let rows = ["pedal", "una", "damper"].map(|k| r.control(k));
            for pair in rows.windows(2) {
                assert!(pair[1].top() >= pair[0].bottom() - 0.6, "{rows:?}");
            }
            let well = r.control("dampers");
            let shade = well.left() + well.width() * 0.65;
            let said = t("face.chorda.on_strings");
            let part = |w: &str| said.split(' ').any(|s| w.split(' ').any(|p| p == s));
            let words = r.words(well);
            let mut seen = 0;
            for (word, ink) in words.iter().filter(|(w, _)| part(w)) {
                seen += word.split(' ').count();
                let clear = ink.left() > shade + 2.0 * r.k() && well.contains_rect(*ink);
                assert!(clear, "{lang:?} at {scale}: {word:?} {ink:?}, {shade}");
            }
            assert_eq!(seen, said.split(' ').count(), "{lang:?}: {words:?}");
        }
    }
    set_thread_locale(Locale::En);
}

/// On a small screen (a 1080-line one at 200 %) the window is shrunk to fit and its letters
/// are up to a tenth larger than the board's: the list's words still stand whole, a long
/// name on two lines, and none on another.
#[test]
fn the_source_list_s_words_are_whole_on_a_small_screen() {
    use cantus_ui::i18n::{set_thread_locale, t, Locale};
    let _turn = turn();
    let mut r = Rig::new();
    r.screen = egui::vec2(960.0, 540.0);
    for (lang, name) in [
        (Locale::En, "Accurate-Salamander Grand Piano"),
        (Locale::Es, "Piano de cola Accurate-Salamander"),
    ] {
        set_thread_locale(lang);
        r.idle(12);
        assert!(r.k() < 0.7, "{lang:?}: shrunk to the screen: {}", r.k());
        let list = egui::Rect::from_min_max(r.at(8.0, 104.0), r.at(252.0, 606.0));
        // To the top, then down the list, a little at a time.
        let mut seen: Vec<String> = Vec::new();
        for (delta, times) in [(400.0, 8), (-20.0, 40)] {
            for _ in 0..times {
                r.frame(vec![
                    egui::Event::PointerMoved(list.center()),
                    egui::Event::MouseWheel {
                        unit: egui::MouseWheelUnit::Point,
                        delta: egui::vec2(0.0, delta),
                        phase: egui::TouchPhase::Move,
                        modifiers: Default::default(),
                    },
                ]);
                r.idle(4);
                let words = r.words(list);
                for (i, (word, at)) in words.iter().enumerate() {
                    for (other, by) in &words[i + 1..] {
                        let both = at.intersect(*by);
                        let over = both.width() > 0.5 && both.height() > 0.5;
                        assert!(!over, "{lang:?}: {word:?} {at:?} on {other:?} {by:?}");
                    }
                }
                seen.extend(words.into_iter().map(|(word, _)| word));
            }
        }
        // Whole: the only words that end in an ellipsis are the keys' own.
        let keys = [
            "chorda_source.choose_mics",
            "chorda_source.install_file",
            "chorda_source.manage",
        ]
        .map(t);
        for word in &seen {
            let cut = word.ends_with('\u{2026}') && !keys.contains(word);
            assert!(!cut, "{lang:?}: {word:?} cut");
        }
        let line = |words: &str| seen.iter().any(|w| w == words);
        let two = |words: &str| {
            words
                .match_indices(' ')
                .any(|(i, _)| line(&words[..i]) && line(&words[i + 1..]))
        };
        assert!(line(name) || two(name), "{lang:?}: {name} whole: {seen:?}");
        assert!(line("Ivy Audio \u{b7} Steinway B"), "{lang:?}: {seen:?}");
        let note = t("chorda_source.modelled_note");
        let short = t("chorda_source.modelled_note.short");
        assert!(line(&note) || line(&short), "{lang:?}: {seen:?}");
    }
    set_thread_locale(Locale::En);
}

#[test]
fn the_source_list_switches_folds_filters_scrolls_and_opens() {
    let _turn = turn();
    let mut r = Rig::new();
    assert_eq!(r.get("model"), 2.0);
    // The previous model, under its fold.
    assert!(r.hits().control("model.1").is_none(), "folded");
    r.press("previous");
    r.press("model.1");
    assert_eq!(r.get("model"), 1.0, "Chorda 1 plays");
    // The first model keeps its width at the output.
    assert!(r.hits().control("width").is_some());
    r.undo();
    assert_eq!(r.get("model"), 2.0, "one undo step");
    assert!(r.hits().control("width").is_none());
    r.press("previous");
    // The filters.
    r.press("tab.2");
    assert!(r.hits().control("model.2").is_some());
    let row = format!("row.{SALAMANDER}");
    assert!(r.hits().control(&row).is_none(), "modelled only");
    r.press("tab.1");
    assert!(r.hits().control("model.2").is_none(), "recorded only");
    assert!(r.hits().control(&row).is_some());
    r.press("tab.0");
    // The wheel brings the foot of the list: the pages and Install from a file.
    let over = r.control(&row).center();
    r.frame(vec![egui::Event::PointerMoved(over)]);
    for _ in 0..12 {
        r.frame(vec![egui::Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: egui::vec2(0.0, -120.0),
            phase: egui::TouchPhase::Move,
            modifiers: Default::default(),
        }]);
        r.idle(4);
    }
    for name in ["page.0", "page.1", "install"] {
        let c = r.control(name);
        assert!(
            c.bottom() <= r.at(0.0, 608.0).y,
            "{name} in the list: {c:?}"
        );
    }
    // Manage opens the content window; the mixer's words its view.
    assert!(!r.app.samples.window.open);
    r.press("manage");
    assert!(r.app.samples.window.open, "the content window");
    r.app.samples.window.open = false;
    r.idle(2);
    r.press("mixer");
    assert_eq!(r.app.inst.view, View::Mixer);
}

#[test]
fn a_recorded_piano_on_disk_is_played_and_the_faders_are_its_microphones() {
    let _turn = turn();
    let mut r = Rig::new();
    r.with_salamander();
    let row = format!("row.{SALAMANDER}");
    assert!(
        r.hits().control(&format!("get.{SALAMANDER}")).is_none(),
        "nothing to get"
    );
    assert!(r.hits().control(&format!("is.{SALAMANDER}")).is_some());
    let at = r.control(&row).left_center() + egui::vec2(20.0, 0.0);
    r.click(at);
    let SourceChoice::Recorded(p) = cs::current_choice(&r.spec()) else {
        panic!("the recorded piano does not play");
    };
    assert_eq!(p.pack, SALAMANDER);
    r.idle(2);
    let outs = cs::outputs(&r.spec());
    assert!(!outs.is_empty());
    for o in &outs {
        let l = key(o.id, OutputField::Level);
        assert!(r.hits().control(&l).is_some(), "{} has its fader", o.name);
    }
    for l in levels().iter().skip(outs.len()) {
        assert!(r.hits().control(l).is_none(), "not the model's {l}");
    }
    r.undo();
    assert_eq!(cs::current_choice(&r.spec()), SourceChoice::Model(2));
    for l in levels() {
        assert!(r.hits().control(&l).is_some(), "the model's {l} again");
    }
}

#[test]
fn the_keyboard_plays_and_a_note_lights_its_key() {
    let _turn = turn();
    let mut r = Rig::new();
    assert!(r.hits().lit.is_empty(), "nothing sounds at rest");
    let kb = r.hits().keyboard;
    let at = egui::pos2(kb.left() + kb.width() * 0.5, kb.bottom() - 4.0);
    r.frame(vec![egui::Event::PointerMoved(at)]);
    r.button(at, true);
    r.idle(3);
    assert_eq!(r.app.inst.held.len(), 1, "a key held");
    assert_eq!(r.hits().lit.first(), r.app.inst.held.first(), "and lit");
    r.button(at, false);
    r.idle(2);
    assert!(r.app.inst.held.is_empty(), "let go");
    // A note the engine plays (once its strings are designed) lights its key too.
    let since = std::time::Instant::now();
    loop {
        r.app.engine.note_on(r.track, 72, 100);
        r.idle(6);
        if r.hits().lit.contains(&72) {
            break;
        }
        assert!(since.elapsed().as_secs() < 180, "C5 never lit");
        r.app.engine.note_off(r.track, 72);
        r.idle(2);
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    assert!(r.app.inst.held.is_empty(), "lit by the engine, not a hand");
    let peak = r.app.inst_telemetry()[cantus_engine::inst::chorda::tel::PEAK_L];
    assert!(peak > 0.0, "and it sounds");

    // The player's feet, while it sounds: the pedals and the dampers show where they are as
    // the engine has them; nothing is set in the song.
    r.app.select_track(r.track);
    r.set("una", 0.2);
    let steps = r.steps();
    let said = |a: &str, b: &str| (a.to_string(), b.to_string());
    assert_eq!(r.value("pedal.now"), "0%");
    r.controller(64, 127);
    assert_eq!(r.value("pedal.now"), "100%");
    assert_eq!(r.value("dampers.now"), "0 %");
    r.controller(64, 51);
    let foot = 51.0 / 127.0;
    assert!((r.num("pedal.now") - foot * 100.0).abs() < 0.6);
    let want = contact(foot) * 100.0;
    assert!((r.num("dampers.now") - want).abs() < 0.6, "for {want}");
    // Soft's row is its depth and stays; the foot is a dot of its own on it.
    assert_eq!((r.value("una.now"), r.value("una.foot")), said("20%", "0%"));
    r.controller(67, 127);
    assert_eq!(
        (r.value("una.now"), r.value("una.foot")),
        said("20%", "100%")
    );
    r.controller(67, 0);
    r.controller(64, 0);
    assert_eq!((r.value("una.now"), r.value("una.foot")), said("20%", "0%"));
    assert_eq!(r.value("pedal.now"), "0%");
    assert_eq!(r.value("dampers.now"), "100 %");
    assert_eq!((r.get("pedal"), r.steps()), (0.0, steps), "only shown");
}

#[test]
fn classic_is_chosen_from_the_menu_and_kept() {
    let _turn = turn();
    let mut r = Rig::new();
    let window = egui::Rect::from_min_size(r.at(0.0, 0.0), egui::vec2(1119.0, 680.0) * r.k());
    choose_face(&mut r, window, "Classic");
    assert_eq!(r.view(), Some("classic"));
    assert!(!desk::on());
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"chorda\""), "{kept}");
    r.app.inst.chorda.desk.hits = desk::Hits::default();
    r.idle(3);
    assert!(
        !r.hits().picture.is_positive(),
        "the classic cards, not the desk"
    );
    choose_face(&mut r, window, "Music desk");
    assert_eq!(r.view(), Some("desk"));
    assert!(desk::on());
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
