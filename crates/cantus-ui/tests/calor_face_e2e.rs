//! Calor's chain face end to end (round 51, ADR 0190; `docs/round51/faces5.md`), on the boot
//! path: an app made by `CantusApp::assemble` with the real engine handle and processor, a
//! Calor on a track with its demo's warm patch, its editor opened as a user opens it, Play
//! view.
//!
//! - The chain is the Play view's face: every number it shows comes from the instrument (the
//!   deck's knobs and rockers, the Condition's stop and seed, the filter's readout and the
//!   bass it loses by the DSP's law, the cards' bars from the engine's trims), and every
//!   control of the classic Play view is on it.
//! - A knob, a rocker, the filter's handle and a card change the real parameter, one undo
//!   step each; with a state-variable filter the Slope rockers are the morph's middle, with a
//!   Sallen-Key they go.
//! - Notes played through the real engine light their cards and keys, put the newest voice's
//!   cutoff on the curve and its place on the envelope; at rest all of it is dark again.
//! - *Classic* is chosen from the ⋯ menu and kept in the settings, and back.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::Files;
use cantus_ui::views::inst::{analog, View};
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
        cantus_ui::views::fx::unit_view::set_view("calor", analog::chain::NEW);
        let mut p = Project::new("Calor");
        let mut t = p.make_track("Keys");
        t.strip = Some(p.strips[0].id);
        t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Analog));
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
        // The board's instrument: the demo's warm patch (cutoff 1.40 kHz, resonance 62 %,
        // Worn, unison 2, chorus I, the Brightness macro on the cutoff).
        cantus_ui::views::inst::demo_setup(&mut r.app, track, InstrumentKind::Analog);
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

    fn double_click(&mut self, at: egui::Pos2) {
        // A second's pause first: the clicks before (a frame is 1/60 s here) would make egui
        // count this pair as a triple click.
        self.t += 1.0;
        self.frame(vec![egui::Event::PointerMoved(at)]);
        self.button(at, true);
        self.button(at, false);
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

    fn hits(&self) -> &analog::chain::Hits {
        &self.app.inst.analog.chain.hits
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
            .get("calor")
            .map(String::as_str)
    }
}

#[test]
fn the_chain_shows_the_instrument_and_keeps_every_control() {
    let _turn = turn();
    let r = Rig::new();
    assert!(analog::chain::on(), "a new install wears the chain");
    assert!(r.hits().filter.is_positive(), "the filter's scope drawn");
    // Its numbers are the demo patch's, as the classic cells write them.
    for (key, text) in [
        ("vcf.cutoff", "1.40 kHz"),
        ("vcf.reso", "62 %"),
        ("vcf.env", "+2.5 oct"),
        ("analog.condition", "40 %"),
        ("voice.stack", "2"),
        ("macro1", "0 %"),
        ("stop", "Worn"),
    ] {
        assert_eq!(r.value(key), text, "{key}");
    }
    // The readout and the bass loss are the DSP's law's for this filter.
    let readout = r.value("readout");
    assert!(
        readout.starts_with("1.40 kHz F6 +4 ct") && readout.ends_with("resonance 62 %"),
        "{readout}"
    );
    let spec = r.app.native_of(r.track).unwrap();
    let fs = cantus_engine::inst::analog::settings(&spec).filter;
    let loss = cantus_dsp::va::response::bass_loss_db(&fs);
    assert_eq!(
        r.value("bass"),
        format!("bass {loss:.1} dB").replace('-', "\u{2212}")
    );
    assert!((loss + 3.8).abs() < 0.06, "the board's −3.8 dB: {loss}");
    // The cards' bars are the engine's trims (seed, re-rolls, Condition).
    let s = cantus_engine::inst::analog::settings(&spec);
    let v = s.card_variance();
    let bars = &r.hits().bars;
    assert_eq!(bars.len(), 16);
    for (c, b) in bars.iter().enumerate() {
        let tr = cantus_dsp::va::card_trims(s.seed, c, s.rolls[c], &v);
        assert_eq!(*b, tr.osc_cents, "card {}", c + 1);
    }
    // At rest nothing is lit, nothing moves.
    assert!(r.hits().lamps.is_empty() && r.hits().live.is_none());
    assert!(r.hits().env_now.is_none());
    // The inventory: every control of the classic Play view, here.
    let mut want: Vec<String> = [
        "vcf.model=0",
        "vcf.model=4",
        "vcf.cutoff",
        "vcf.reso",
        "vcf.slope=0",
        "vcf.slope=3",
        "vcf.rev=0",
        "vcf.rev=2",
        "vcf.env",
        "vcf.drive",
        "vcf.bass_comp",
        "vcf.key",
        "analog.condition",
        "reroll_all",
        "calibrate",
        "env2.a",
        "env2.d",
        "env2.s",
        "env2.r",
        "glide.time",
        "voice.stack",
        "voice.stack_detune",
        "chorus.mode=0",
        "chorus.mode=3",
        "chorus.mix",
        "quality=0",
        "quality=2",
        "gain",
        "macro1",
        "menu.macros",
        "menu.mods",
        "src.env1",
        "src.lfo2",
        "src.vel",
        "src.mpe.bend",
        "src.mw",
        "src.sus",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    want.extend((1..=16).map(|c| format!("card.{c}")));
    let names = r.names();
    let missing: Vec<&String> = want.iter().filter(|w| !names.contains(w)).collect();
    assert!(
        missing.is_empty(),
        "not on the face: {missing:?}\n{names:?}"
    );
}

#[test]
fn knobs_rockers_the_handle_and_cards_set_it_one_undo_step_each() {
    let _turn = turn();
    let mut r = Rig::new();
    // A hero knob.
    let before = r.get("vcf.reso");
    let knob = r.control("vcf.reso");
    r.drag(
        knob.center() - egui::vec2(0.0, 30.0),
        egui::vec2(0.0, -40.0),
    );
    let after = r.get("vcf.reso");
    assert!(after > before + 0.05, "Resonance turned up: {after}");
    assert_eq!(r.value("vcf.reso"), format!("{:.0} %", after * 100.0));
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("vcf.reso"), before, "one undo step");

    // The slope: 12 dB is two poles.
    r.click(r.control("vcf.slope=1").center());
    assert_eq!(r.get("vcf.slope"), 2.0, "12 dB");
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get("vcf.slope"), 4.0);
    // A state-variable filter: the rockers are the morph's middle.
    r.click(r.control("vcf.model=3").center());
    assert_eq!(r.get("vcf.model"), 3.0, "SVF");
    r.idle(2);
    assert!(
        r.hits().control("vcf.mid=1").is_some(),
        "the morph's middle"
    );
    assert!(r.hits().control("vcf.slope=0").is_none(), "no slope");
    r.click(r.control("vcf.mid=1").center());
    assert_eq!(r.get("vcf.mid"), 1.0, "band-pass");
    // A Sallen-Key: two-pole, neither.
    r.click(r.control("vcf.model=4").center());
    r.idle(2);
    assert!(r.hits().control("vcf.mid=0").is_none());
    assert!(r.hits().control("vcf.slope=0").is_none());
    assert!(r.hits().control("vcf.rev=1").is_some(), "Circuit stays");
    for _ in 0..3 {
        r.app.undo();
    }
    r.idle(2);
    assert_eq!(r.get("vcf.model"), 0.0, "back to the ladder");

    // The handle: across is the cutoff, one undo step for the drag.
    let fc = r.get("vcf.cutoff");
    let h = r.hits().handle;
    r.drag(h, egui::vec2(60.0, 0.0));
    let moved = r.get("vcf.cutoff");
    assert!(moved > fc * 1.3, "the cutoff up: {fc} → {moved}");
    r.app.undo();
    r.idle(2);
    assert!((r.get("vcf.cutoff") - fc).abs() < 1e-3, "one undo step");

    // A card: double-click re-rolls it, alone; a click chooses it and gives the deck its keys.
    let roll = cantus_core::inst::analog::CARD_ROLL_KEYS[5];
    let was = r.get(roll);
    r.double_click(r.control("card.6").center());
    assert_ne!(r.get(roll), was, "card 6 re-rolled");
    r.app.undo();
    r.idle(2);
    assert_eq!(r.get(roll), was, "one undo step");
    r.app.inst.analog.selected_card = None;
    r.click(r.control("card.3").center());
    r.idle(2);
    assert_eq!(r.app.inst.analog.selected_card, Some(2));
    let roll3 = cantus_core::inst::analog::CARD_ROLL_KEYS[2];
    let was3 = r.get(roll3);
    r.click(r.control("reroll_card").center());
    assert_ne!(r.get(roll3), was3, "card 3 re-rolled from its key");
    assert!(
        r.hits().control("reroll_all").is_none(),
        "the card's keys, not the set's"
    );
}

#[test]
fn notes_light_cards_keys_the_live_cutoff_and_the_envelope_and_rest_is_dark() {
    let _turn = turn();
    let mut r = Rig::new();
    assert!(r.hits().lit.is_empty(), "nothing sounds at rest");
    r.app.engine.note_on(r.track, 60, 110);
    r.app.engine.note_on(r.track, 64, 100);
    r.idle(10);
    let keys: Vec<u8> = r.hits().lamps.iter().map(|(_, k)| *k).collect();
    assert!(
        keys.contains(&60) && keys.contains(&64),
        "the cards playing C4 and E4 lit: {keys:?}"
    );
    assert!(r.hits().lit.contains(&60) && r.hits().lit.contains(&64));
    let live = r
        .hits()
        .live
        .expect("the newest voice's cutoff on the curve");
    assert!(r.hits().filter.contains(live));
    let now = r.hits().env_now.expect("the newest voice on the envelope");
    assert!(r.hits().amp.contains(now));
    r.app.engine.note_off(r.track, 60);
    r.app.engine.note_off(r.track, 64);
    let mut frames = 0;
    while !r.hits().lamps.is_empty() && frames < 1200 {
        r.idle(20);
        frames += 20;
    }
    r.idle(4);
    assert!(
        r.hits().lamps.is_empty(),
        "dark when the notes have rung out"
    );
    assert!(r.hits().live.is_none(), "no live cutoff at rest");
    assert!(r.hits().env_now.is_none(), "no envelope dot at rest");

    // The face's keyboard plays.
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
        r.hits().cards.min - egui::vec2(20.0, 70.0),
        egui::vec2(1040.0, 680.0),
    );
    choose_face(&mut r, window, "Classic");
    assert_eq!(r.view(), Some("classic"));
    assert!(!analog::chain::on());
    let kept = std::fs::read_to_string(data().join("settings.json")).unwrap();
    assert!(kept.contains("\"calor\""), "{kept}");
    r.app.inst.analog.chain.hits.filter = egui::Rect::NOTHING;
    r.idle(3);
    assert!(
        !r.hits().filter.is_positive(),
        "the classic cards, not the chain"
    );
    choose_face(&mut r, window, "Chain");
    assert_eq!(r.view(), Some("chain"));
    assert!(analog::chain::on());
    r.idle(3);
    assert!(r.hits().filter.is_positive());
}

/// The bands' own ⋯ keys open the editor's menu, and it stays open: the click that opened it
/// is not one beside it. The same key again closes it.
#[test]
fn a_band_s_menu_key_opens_the_editor_s_menu_and_closes_it() {
    use cantus_ui::views::inst::Popup;
    let _turn = turn();
    let mut r = Rig::new();
    for name in ["menu.macros", "menu.mods"] {
        assert_eq!(r.app.inst.popup, Popup::None);
        let at = r.control(name).center();
        r.click(at);
        r.idle(3);
        assert_eq!(r.app.inst.popup, Popup::More, "{name} opened it");
        r.click(at);
        r.idle(3);
        assert_eq!(r.app.inst.popup, Popup::None, "{name} closed it");
    }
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
