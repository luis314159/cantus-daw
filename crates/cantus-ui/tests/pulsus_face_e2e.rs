//! Pulsus's hit face end to end (round 51, ADR 0190; `docs/round51/faces4.md`), on the boot
//! path: an app made by `CantusApp::assemble` with the real engine handle and processor, a
//! Pulsus kit (the studio kit) on a track, its window opened as a user opens it, Edit view.
//!
//! - The face is the Edit view's: every number it shows is the selected pad's (the kick's
//!   Tune, Decay, Level, Pan, its character, envelope, filter and shape), the display's
//!   readout is the tail's pitch, the keys are the kit's pads in its order with the
//!   selected one lit and the hats' choke group on one bus; every control of the classic
//!   Edit view's top cards is on it, and the rest scrolls under the fold.
//! - A knob, a handle on the display's rails, a stepper and a key change the real kit, one
//!   undo step each; a key selects its pad and the face follows it.
//! - Nothing moves at rest.
//! - *Classic* is chosen from the ⋯ menu and kept in the settings, and back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::Files;
use cantus_ui::views::pulsus_editor::{self, face, View};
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
    /// The words painted on the last frame, and where.
    texts: Vec<(String, egui::Rect)>,
}

const SIZE: egui::Vec2 = egui::Vec2::new(1700.0, 1100.0);

impl Rig {
    fn new() -> Rig {
        cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
        cantus_ui::views::fx::unit_view::set_view("pulsus", face::NEW);
        let mut p = Project::new("Pulsus");
        let mut t = p.make_track("Drums");
        t.strip = Some(p.strips[0].id);
        t.instrument = InstrumentSpec::Pulsus(PulsusParams::studio());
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
            texts: Vec::new(),
        };
        // As a user opens it: the track's instrument window, then its Edit view.
        r.app.open_instrument_window(track);
        r.idle(4);
        r.app.pulsus.view = View::Edit;
        r.idle(4);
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
        let mut full = self.ctx.run_ui(input, |ui| app.frame(ui));
        full.textures_delta.clear();
        fn walk(shape: &egui::Shape, out: &mut Vec<(String, egui::Rect)>) {
            match shape {
                egui::Shape::Text(t) => out.push((
                    t.galley.text().to_string(),
                    t.galley.rect.translate(t.pos.to_vec2()),
                )),
                egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
                _ => {}
            }
        }
        self.texts.clear();
        for c in &full.shapes {
            walk(&c.shape, &mut self.texts);
        }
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

    fn hits(&self) -> &face::Hits {
        &self.app.pulsus.face.hits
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
            .unwrap_or_else(|| panic!("no {key} read on the face: {:?}", self.hits().values))
            .to_string()
    }

    fn kit(&self) -> PulsusParams {
        self.app
            .project()
            .track(self.track)
            .unwrap()
            .instrument
            .pulsus()
            .unwrap()
            .clone()
    }

    fn pad(&self, pitch: u8) -> DrumPad {
        self.kit()
            .pads
            .into_iter()
            .find(|p| p.pitch == pitch)
            .unwrap()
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
            .get("pulsus")
            .map(String::as_str)
    }

    /// Where the word `text` was painted on the last frame.
    fn text(&self, text: &str) -> Option<egui::Rect> {
        self.texts.iter().find(|(t, _)| t == text).map(|(_, r)| *r)
    }
}

#[test]
fn the_face_shows_the_kick_and_keeps_every_control() {
    let _turn = turn();
    let r = Rig::new();
    assert!(face::on(), "a new install wears the hit face");
    assert!(r.hits().board.is_positive(), "the board drawn");
    // The kick's numbers, as the studio kit sets them (the board's).
    for (key, text) in [
        ("Tune", "+0.0 st"),
        ("Decay", "360 ms"),
        ("Level", "+0.0 dB"),
        ("Pan", "C"),
        ("PitchDrop", "+15.5 st"),
        ("PitchDecay", "40 ms"),
        ("Click", "35 %"),
        ("Phase", "0\u{b0}"),
        ("Tone", "2.40 kHz"),
        ("Attack", "0.0 ms"),
        ("Hold", "0.0 ms"),
        ("Curve", "+0.00"),
        ("Cutoff", "1.00 kHz"),
        ("Resonance", "10 %"),
        ("FilterEnv", "+0.0 st"),
        ("TransAttack", "+0.0 dB"),
        ("TransSustain", "+0.0 dB"),
        ("Drive", "20 %"),
        ("voice", "Kick"),
        ("model", "Pulsus"),
        ("filter", "Off"),
        ("shape", "Soft"),
        ("kit_model", "Model 3 \u{b7} Pulsus III"),
    ] {
        assert_eq!(r.value(key), text, "{key}");
    }
    // The display reads what the tail is tuned to: Tune 0 on a model 3 kick is F1.
    let readout = r.value("readout");
    assert!(readout.starts_with("Kick"), "{readout}");
    assert!(readout.contains("43.7 Hz = F1"), "{readout}");
    // The keys: the kit's fourteen pads in its order, the kick lit, the hats on one bus.
    let order: Vec<u8> = r.kit().pads.iter().map(|p| p.pitch).collect();
    assert_eq!(r.hits().keys, order);
    assert_eq!(r.hits().lit, Some(36));
    assert_eq!(r.hits().buses, vec![vec![42u8, 44, 46]]);
    // The heroes and the pitch's drop meet the handles they move.
    for lead in ["Tune", "Decay", "PitchDrop"] {
        assert!(
            r.hits().leads.iter().any(|l| l == lead),
            "no lead from {lead}: {:?}",
            r.hits().leads
        );
    }
    let t = r.control("Tune");
    let handle_t = r.control("handle.T");
    assert!(
        (t.center().y - handle_t.center().y).abs() < 30.0,
        "Tune level with its T handle: {t:?} {handle_t:?}"
    );
    let d = r.control("Decay");
    let handle_d = r.control("handle.D");
    assert!(
        (d.center().x - handle_d.center().x).abs() < 1.0,
        "Decay straight under its D handle: {d:?} {handle_d:?}"
    );
    // The inventory: every control of the classic Edit view's top cards, here.
    let mut want: Vec<String> = [
        "Tune",
        "Decay",
        "Level",
        "Pan",
        "PitchDrop",
        "PitchDecay",
        "Click",
        "Phase",
        "Tone",
        "Attack",
        "Hold",
        "Curve",
        "Cutoff",
        "Resonance",
        "FilterEnv",
        "TransAttack",
        "TransSustain",
        "Drive",
        "voice",
        "model",
        "filter",
        "shape",
        "add_pad",
        "chain",
        "vfd",
        "handle.A",
        "handle.H",
        "handle.D",
        "handle.P",
        "handle.T",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    want.extend(order.iter().map(|p| format!("pad.{p}")));
    let names = r.names();
    let missing: Vec<&String> = want.iter().filter(|w| !names.contains(w)).collect();
    assert!(
        missing.is_empty(),
        "not on the face: {missing:?}\n{names:?}"
    );
    // What scrolls under the fold is named, and there: the velocity and the kit's cards.
    let fold = r.value("fold");
    assert!(fold.starts_with("Below: Velocity"), "{fold}");
    assert!(fold.ends_with("Kit"), "{fold}");
}

#[test]
fn a_knob_a_handle_a_stepper_and_a_key_set_it_one_undo_step_each() {
    let _turn = turn();
    let mut r = Rig::new();
    // Tune, the hero: dragged up, the kick tuned up; one undo step.
    let before = r.pad(36).tune;
    let knob = r.control("Tune");
    r.drag(
        knob.center() - egui::vec2(0.0, 20.0),
        egui::vec2(0.0, -40.0),
    );
    assert!(
        r.pad(36).tune > before + 1.0,
        "tuned up: {}",
        r.pad(36).tune
    );
    assert_eq!(r.value("Tune"), {
        let mut s = String::new();
        let v = r.pad(36).tune;
        s.push_str(&format!("{v:+.1} st").replace('-', "\u{2212}"));
        s
    });
    r.app.undo();
    r.idle(2);
    assert_eq!(r.pad(36).tune, before, "one undo step");

    // The D handle on the time rail: dragged right, the decay longer.
    let decay = r.pad(36).decay;
    let h = r.control("handle.D");
    r.drag(h.center(), egui::vec2(30.0, 0.0));
    assert!(r.pad(36).decay > decay * 1.2, "longer: {}", r.pad(36).decay);
    r.app.undo();
    r.idle(2);
    assert_eq!(r.pad(36).decay, decay, "one undo step");

    // The T handle on the pitch rail: dragged up, the tail higher.
    let h = r.control("handle.T");
    r.drag(h.center(), egui::vec2(0.0, -20.0));
    assert!(r.pad(36).tune > 3.0, "the tail up: {}", r.pad(36).tune);
    r.app.undo();
    r.idle(2);
    assert_eq!(r.pad(36).tune, before);

    // The filter's stepper: its right chevron picks the next type, its knobs come alive.
    let f = r.control("filter");
    r.click(egui::pos2(f.right() - 6.0, f.center().y));
    assert_eq!(r.pad(36).filter, 1, "the low-pass");
    assert_ne!(r.value("filter"), "Off");
    r.app.undo();
    r.idle(2);
    assert_eq!(r.pad(36).filter, 0);

    // A key: the snare selected, lit, and the face is the snare's.
    let k = r.control("pad.38");
    r.click(k.center());
    r.idle(2);
    assert_eq!(r.hits().lit, Some(38));
    assert_eq!(r.value("voice"), "Snare");
    assert!(
        r.value("readout").starts_with("Snare"),
        "{}",
        r.value("readout")
    );
    // Its pitch envelope sits where the kick's drop did, its leads still drawn.
    for name in ["PitchEnv", "PitchEnvTime", "handle.P", "handle.T"] {
        r.control(name);
    }
    // And a knob there edits the snare.
    let level = r.pad(38).level_db;
    let knob = r.control("Level");
    r.drag(
        knob.center() - egui::vec2(0.0, 14.0),
        egui::vec2(0.0, -30.0),
    );
    assert!(r.pad(38).level_db > level, "the snare louder");
    assert_eq!(r.pad(36).level_db, 0.0, "the kick untouched");
}

#[test]
fn the_chain_line_adds_an_insert_and_the_key_counts_it() {
    let _turn = turn();
    let mut r = Rig::new();
    let chain = r.control("chain");
    r.click(chain.center());
    let compressor = cantus_ui::i18n::t(EffectKind::Compressor.name_key());
    let item = r
        .text(&compressor)
        .unwrap_or_else(|| panic!("no {compressor} in the list"))
        .center();
    r.click(item);
    r.idle(2);
    let kick = r.pad(36);
    let fx = padout::chain_effects(r.app.project(), &kick);
    assert_eq!(fx.len(), 1, "the kick's chain holds the compressor");
    assert_eq!(fx[0].spec.kind, EffectKind::Compressor);
    // The key counts it, and the fold names the chain now under it.
    assert!(r.text("FX1").is_some(), "the kick's key counts its insert");
    assert!(r.value("fold").contains("Chain"), "{}", r.value("fold"));
    r.app.undo();
    r.idle(2);
    let kick = r.pad(36);
    assert!(
        padout::chain_effects(r.app.project(), &kick).is_empty(),
        "one undo step"
    );
}

#[test]
fn nothing_moves_at_rest() {
    let _turn = turn();
    let mut r = Rig::new();
    r.idle(4);
    let a = r.hits().values.clone();
    let rects: Vec<egui::Rect> = r.hits().controls.iter().map(|(_, q)| *q).collect();
    r.idle(30);
    assert_eq!(r.hits().values, a, "the words stay");
    let now: Vec<egui::Rect> = r.hits().controls.iter().map(|(_, q)| *q).collect();
    assert_eq!(now, rects, "the parts stay");
}

#[test]
fn classic_is_chosen_from_the_menu_and_kept() {
    let _turn = turn();
    let mut r = Rig::new();
    let board = r.hits().board;
    let window = egui::Rect::from_min_size(
        board.min - egui::vec2(0.0, 28.0),
        egui::vec2(board.width(), 680.0),
    );
    choose_face(&mut r, window, "Classic");
    assert_eq!(r.view(), Some("classic"));
    assert!(!face::on());
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"pulsus\""), "{kept}");
    r.app.pulsus.face.hits.board = egui::Rect::NOTHING;
    r.idle(3);
    assert!(
        !r.hits().board.is_positive(),
        "the classic cards, not the face"
    );
    assert!(
        r.text("VOICE").is_some() || r.text("Voice").is_some(),
        "the classic voice card"
    );
    choose_face(&mut r, window, "Hit");
    assert_eq!(r.view(), Some("hit"));
    assert!(face::on());
    r.idle(3);
    assert!(r.hits().board.is_positive());
    // The menu's rows, as the kit's ⋯ lists them: the faces' band and its two.
    let rows = pulsus_editor::more_rows();
    assert!(rows.contains(&pulsus_editor::MoreRow::Face(face::NEW)));
    assert_eq!(rows.last(), Some(&pulsus_editor::MoreRow::Close));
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
    r.idle(2);
    assert_eq!(
        r.app.pulsus.popup,
        pulsus_editor::Popup::More,
        "the key opened the menu"
    );
    let at = r
        .text(row)
        .unwrap_or_else(|| panic!("no {row} in the menu: {:?}", r.texts))
        .center();
    r.click(at);
    r.idle(3);
}
