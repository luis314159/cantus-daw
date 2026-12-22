//! Exemplar's station face end to end (round 51, ADR 0190; `docs/round51/faces3.md`), on the
//! boot path: an app made by `CantusApp::assemble` with the real engine handle and
//! processor, an Exemplar on a track, its editor opened as a user opens it, Edit view.
//!
//! - The station is the Edit view's face: every number it shows comes from the instrument
//!   (the chosen zone's gain, keys, root, loop), and every control of the classic Edit view
//!   is on it (the inventory the review asked for: SOFT, FIT and the rest).
//! - A gesture on a ring and a lamp changes the real field, one undo step each.
//! - Notes played through the real engine light their zones on the map and their playheads
//!   on the sample; the face's own keyboard plays.
//! - *Classic* is chosen from the ⋯ menu and kept in the settings, and back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::Files;
use cantus_ui::views::inst::{sampler, View};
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
        let mut p = Project::new("Exemplar");
        let mut t = p.make_track("Keys");
        t.strip = Some(p.strips[0].id);
        t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Sampler));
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
        // The factory instrument the shots show: five plucked roots, two bells, the pad.
        sampler::demo_setup(&mut r.app, track);
        r.app.open_inst_editor(track);
        r.app.inst.view = View::Edit;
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

    fn hits(&self) -> &sampler::station::Hits {
        &self.app.inst.sampler.station.hits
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

    fn zone(&self) -> usize {
        self.app.inst.sampler.selected.expect("a zone chosen")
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
            .get("exemplar")
            .map(String::as_str)
    }
}

#[test]
fn the_station_shows_the_instrument_and_keeps_every_control() {
    let _turn = turn();
    let mut r = Rig::new();
    assert!(sampler::station::on(), "a new install wears the station");
    assert!(r.hits().map.is_positive(), "the map drawn");
    let n = r.zone();
    let z = |f: &str| format!("z{n}.{f}");
    // Its numbers are the instrument's: the pad, keys C0–B0, root C3, +5.5 dB, a loop.
    assert_eq!(r.hits().value(&z("gain")), Some("+5.5 dB"));
    assert_eq!(r.hits().value(&z("lo")), Some("C0"));
    assert_eq!(r.hits().value(&z("hi")), Some("B0"));
    assert_eq!(r.hits().value(&z("root")), Some("C3"));
    assert_eq!(r.hits().value(&z("xf")), Some("250 ms"));
    assert_eq!(r.hits().value(&z("mode")), Some("Continuous"));
    assert_eq!(r.hits().value(&z("lpf")), Some("Off"));
    // The inventory: every control of the classic Edit view's zone, sample and seam cards
    // and its files row, here.
    let fields = [
        "lo", "hi", "vlo", "vhi", "root", "key", "group", "delay", "tune", "gain", "pan", "vfin",
        "vfout", "kfin", "kfout", "rtdecay", "seq", "seqlen", "rlo", "rhi", "excl", "offby", "sw",
        "lpf", "trig", "rtfollow", "offmode", "mode", "dir", "xf", "fc", "start", "end", "ls",
        "le", "rev", "lxc", "art", "bow", "xfcc", "xfinlo", "xfinhi", "xfoutlo", "xfouthi",
        "xfcurve",
    ];
    let names = r.names();
    let mut missing: Vec<String> = fields
        .iter()
        .map(|f| z(f))
        .filter(|k| !names.contains(k))
        .collect();
    for action in [
        "fit",
        "import",
        "export",
        "kit",
        "rr.order.0",
        "rr.order.1",
        "quality.0",
        "quality.1",
        "quality.2",
        "quality.3",
        "remove",
        "find",
        "snap",
        "map",
        "wave",
        "keyboard",
        "zone_step.0",
        "zone_step.1",
        "macro1",
        "macro2",
        "src.env1",
        "src.lfo1",
        "src.mw",
    ] {
        if !names.iter().any(|x| x == action) {
            missing.push(action.to_string());
        }
    }
    assert!(
        missing.is_empty(),
        "not on the face: {missing:?}\n{names:?}"
    );
}

#[test]
fn a_ring_and_a_lamp_set_the_zone_one_undo_step_each() {
    let _turn = turn();
    let mut r = Rig::new();
    let n = r.zone();
    let gain = format!("z{n}.gain");
    let before = r.get(&gain);
    assert_eq!(before, 5.5);
    let ring = r.control(&gain);
    r.drag(
        ring.center() - egui::vec2(0.0, 12.0),
        egui::vec2(0.0, -40.0),
    );
    let after = r.get(&gain);
    assert!(after > before + 1.0, "the ring raised the gain: {after}");
    assert_eq!(
        r.hits()
            .value(&gain)
            .map(|s| s.contains(&format!("{after:+.1}"))),
        Some(true)
    );
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get(&gain), before, "one undo step");

    let follow = format!("z{n}.rtfollow");
    assert_eq!(r.get(&follow), 0.0);
    let lamp = r.control(&follow);
    r.click(lamp.center());
    assert_eq!(r.get(&follow), 1.0, "Follow lit");
    let soft = format!("z{n}.offmode");
    r.click(r.control(&soft).center());
    assert_eq!(r.get(&soft), 1.0, "Soft lit");
    r.app.undo();
    r.app.undo();
    r.idle(2);
    assert_eq!((r.get(&follow), r.get(&soft)), (0.0, 0.0));

    // The quality's pills and Drum rows set the instrument's own.
    r.click(r.control("quality.3").center());
    assert_eq!(r.get("quality"), 3.0);
    r.click(r.control("kit").center());
    assert_eq!(r.get("kit"), 1.0);
    // ‹ › step to the next zone; the inspector follows.
    r.click(r.control("zone_step.1").center());
    assert_ne!(r.zone(), n, "the next zone chosen");
}

#[test]
fn notes_played_light_their_zones_and_the_keyboard_plays() {
    let _turn = turn();
    let mut r = Rig::new();
    assert!(r.hits().lit.is_empty(), "nothing sounds at rest");
    // A note through the real engine: the zone that holds C4 lights.
    r.app.engine.note_on(r.track, 60, 100);
    r.idle(8);
    let spec = r.app.native_of(r.track).unwrap();
    let zones = cantus_core::inst::sampler::zones(&spec);
    let lit = r.hits().lit.clone();
    assert!(!lit.is_empty(), "the engine's sounding zone lit on the map");
    for zi in &lit {
        let z = zones.iter().find(|(i, _)| i == zi).unwrap().1.clone();
        assert!(z.lo() <= 60 && 60 <= z.hi(), "zone {zi} holds the note");
    }
    // Its zone chosen, the sample shows its playhead.
    r.app.inst.sampler.selected = Some(lit[0]);
    r.app.inst.sampler.view = None;
    r.idle(8);
    assert!(r.hits().heads > 0, "the playhead on the sample");
    r.app.engine.note_off(r.track, 60);
    // Its release rings 600 ms: within ten seconds of sound the zone is dark.
    let mut frames = 0;
    while !r.hits().lit.is_empty() && frames < 600 {
        r.idle(10);
        frames += 10;
    }
    assert!(
        r.hits().lit.is_empty(),
        "the zone goes dark when the note ends"
    );

    // The face's own keyboard plays the instrument.
    let kb = r.hits().keyboard;
    let at = egui::pos2(kb.left() + kb.width() * 0.5, kb.bottom() - 4.0);
    r.frame(vec![egui::Event::PointerMoved(at)]);
    r.button(at, true);
    r.idle(6);
    assert_eq!(r.app.inst.held.len(), 1, "a key held");
    assert!(!r.hits().lit.is_empty(), "and its zone sounds");
    r.button(at, false);
    r.idle(2);
    assert!(r.app.inst.held.is_empty(), "let go");
}

#[test]
fn classic_is_chosen_from_the_menu_and_kept() {
    let _turn = turn();
    let mut r = Rig::new();
    assert_eq!(r.view(), None);
    choose_face(&mut r, "Classic");
    assert_eq!(r.view(), Some("classic"));
    assert!(!sampler::station::on());
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"exemplar\""), "{kept}");
    // The classic Edit view draws its cards: the station's map is not drawn again.
    r.app.inst.sampler.station.hits.map = egui::Rect::NOTHING;
    r.idle(3);
    assert!(
        !r.hits().map.is_positive(),
        "the classic cards, not the station"
    );
    choose_face(&mut r, "Station");
    assert_eq!(r.view(), Some("station"));
    assert!(sampler::station::on());
    r.idle(3);
    assert!(r.hits().map.is_positive());
}

/// Open the editor's ⋯ menu by clicking its key, and click the row that says `row`.
fn choose_face(r: &mut Rig, row: &str) {
    let map = r.hits().map;
    let window = if map.is_positive() {
        egui::Rect::from_min_size(map.min - egui::vec2(44.0, 102.0), egui::vec2(1040.0, 680.0))
    } else {
        r.app.inst.sampler.station.hits.map = egui::Rect::NOTHING;
        egui::Rect::from_min_size(*LAST.lock().unwrap(), egui::vec2(1040.0, 680.0))
    };
    *LAST.lock().unwrap() = window.min;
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

static LAST: std::sync::Mutex<egui::Pos2> = std::sync::Mutex::new(egui::Pos2::ZERO);
