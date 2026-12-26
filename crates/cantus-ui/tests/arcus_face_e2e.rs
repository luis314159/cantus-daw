//! Arcus's face «Bow» end to end (round 51, ADR 0190; `docs/round51/faces7.md`), on the boot
//! path: an app made by `CantusApp::assemble` with the real engine handle and processor, an
//! Arcus on a track, its editor opened as a user opens it, Play view.
//!
//! - The face is the Play view's: the instrument's picture stands at the board's place and
//!   size, every control of the classic Play view is on it, and each value is inside its
//!   plate.
//! - A tile, a way to play, a knob, the bow's point and the pluck's set the real parameter,
//!   one undo step each.
//! - What the pictures say is what the engine does: with a real note bowed, the point is the
//!   bow's reported contact and force and the wedge passes through the limits the voice
//!   reports, on the four instruments; a tremolo's strokes sit under the wedge; a pluck has
//!   no bow; the vibrato drawn is the vibrato played (its delay, its depth, its rate).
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
    let r = Rig::new();
    assert!(front::on(), "a new install wears the bow");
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
            282.0,
            &["dyn", "bow.pos", "bow.force", "bow.speed", "glass"][..],
        ),
        (288.0, 378.0, &["vib.depth", "vib.rate", "vib.delay"][..]),
        (
            384.0,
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
        }
    }
    // No two controls meet.
    let all: Vec<(String, egui::Rect)> = r.hits().controls.clone();
    for (i, (a, ra)) in all.iter().enumerate() {
        for (b, rb) in &all[i + 1..] {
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
            let foot = [0.1f32, 0.3, 0.05, 0.05][inst as usize];
            let u = (bow.0 / 0.02).ln() / 17.5f32.ln();
            let v = (bow.1 / foot).ln() / 100f32.ln();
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
