//! Tympanum's own face end to end (round 49, ADR 0190), on the boot path: an app made by
//! `CantusApp::assemble` with the real engine handle and processor.
//!
//! - The editor opens on the *Proscenium* face; every control the classic editor names on
//!   the help line is named on it too (Kit and Mixer views), one is changed on each face
//!   through the same command, and the face is chosen from the ⋯ menu and kept in the
//!   settings.
//! - A modelled kit's name is painted on its bass drum on the new face only; a recorded
//!   kit's and the classic face's are bare.
//! - r51 faces8, the polished face: the piece's *From centre* is a real slider and the
//!   console's Kit knobs turn, each gesture one undo step; Damping's Spanish name in the
//!   Sound cell is the locale's short form.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder. Each test's
//! app reads and writes its own settings in a folder of its own, and the face is a
//! thread's own state (`unit_view`'s choices are per thread, each test runs on its own):
//! no test sees another's face or choice, whatever the order and however many run at once.

use cantus_core::*;
use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::Files;
use cantus_ui::views::inst::{tympanum, View};
use cantus_ui::CantusApp;
use std::collections::BTreeMap;
use std::path::Path;

/// The process's data folder (`CANTUS_DATA_DIR`, set once): what the app reads from
/// there besides its settings. The settings are each rig's own ([`settings_dir`]).
fn data() -> &'static Path {
    static DIR: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("CANTUS_DATA_DIR", d.path());
        d
    })
    .path()
}

/// A fresh settings folder for one rig: a set-up install with no face chosen, so a test
/// starts clean whatever another test chose (or left behind when it failed).
fn settings_dir() -> tempfile::TempDir {
    let d = tempfile::tempdir().unwrap();
    std::fs::write(
        d.path().join("settings.json"),
        r#"{"audio_setup":{"setup_done":true},"start_page_at_start":false}"#,
    )
    .unwrap();
    d
}

struct Rig {
    app: CantusApp,
    /// This rig's own settings folder (kept alive as long as the rig).
    dir: tempfile::TempDir,
    proc_: Processor,
    ctx: egui::Context,
    t: f64,
    drums: TrackId,
}

const SIZE: egui::Vec2 = egui::Vec2::new(1600.0, 1000.0);

impl Rig {
    fn new() -> Rig {
        let mut p = Project::new("Tympanum");
        let mut t = p.make_track("Drums");
        t.strip = Some(p.strips[0].id);
        t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::AcousticDrums));
        let drums = t.id;
        p.tracks.push(t);
        data();
        let dir = settings_dir();
        let files = Files::read(dir.path(), Some(cantus_ui::i18n::Locale::En));
        let ctx = egui::Context::default();
        cantus_ui::design::install_fonts(&ctx);
        cantus_ui::design::install_style(&ctx);
        let (engine, proc_) = EngineHandle::manual(48_000.0);
        let app = CantusApp::assemble(&ctx, files, Some(p), engine, None, None, None, false);
        let mut r = Rig {
            app,
            dir,
            proc_,
            ctx,
            t: 0.0,
            drums,
        };
        r.app.open_inst_editor(drums);
        r.app.inst.view = View::Play;
        r.idle(4);
        r
    }

    /// A rig wearing the classic face, chosen inside the test from its clean start.
    fn classic() -> Rig {
        let mut r = Rig::new();
        r.app.set_unit_view("tympanum", "classic");
        r.idle(3);
        assert!(!tympanum::face::on(), "the classic face");
        r
    }

    /// A rig wearing the polished face, chosen inside the test from its clean start.
    fn polished() -> Rig {
        let mut r = Rig::new();
        r.app.set_unit_view("tympanum", "proscenium");
        r.idle(3);
        assert!(tympanum::face::on(), "the polished face");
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

    /// A press at `from`, the pointer carried to `to` in a few steps, the release there.
    fn drag(&mut self, from: egui::Pos2, to: egui::Pos2) {
        self.frame(vec![egui::Event::PointerMoved(from)]);
        self.button(from, true);
        for i in 1..=6 {
            let at = from + (to - from) * (i as f32 / 6.0);
            self.frame(vec![egui::Event::PointerMoved(at)]);
        }
        self.button(to, false);
        self.idle(2);
    }

    /// Every name the help line says as the pointer sweeps `area`, with a point that says
    /// it.
    fn names(&mut self, area: egui::Rect) -> BTreeMap<String, egui::Pos2> {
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
                x += 18.0;
            }
            y += 10.0;
        }
        self.frame(vec![egui::Event::PointerGone]);
        out
    }

    fn view(&self) -> Option<&str> {
        self.app
            .settings
            .unit_views
            .get("tympanum")
            .map(String::as_str)
    }
}

/// The part of the window the editor stands in (sweeping the whole window would take
/// minutes): from the Kit view's kits list and picture, with its header and its foot.
fn editor_area(r: &Rig) -> egui::Rect {
    let list = tympanum::kits::model_7_switch_rect(&r.ctx, r.drums).expect("the list");
    let pic = tympanum::stage::picture_rect(&r.ctx, r.drums).expect("the picture");
    egui::Rect::from_min_max(
        egui::pos2(list.left() - 24.0, pic.top() - 48.0),
        egui::pos2(pic.right() + 300.0, pic.bottom() + 220.0),
    )
    .intersect(egui::Rect::from_min_size(egui::Pos2::ZERO, SIZE))
}

/// Each control's name, without the value the help line says after it.
fn bare(names: &BTreeMap<String, egui::Pos2>) -> BTreeMap<String, egui::Pos2> {
    names
        .iter()
        .map(|(n, at)| (n.split(" \u{b7} ").next().unwrap_or(n).to_string(), *at))
        .collect()
}

/// The controls of the classic Kit view, by the words the help line says for them (the
/// struck drums chosen, so the baked pieces' row is among them).
const KIT_CONTROLS: &[&str] = &[
    "Timing",
    "Strength",
    "Tune",
    "Damping",
    "Wires",
    "Level",
    "Ring",
    "Tight",
    "Closed",
    "Half",
    "Open",
    "Kick on C2",
    "Snare on D2",
    // Round 51: note names carry the signs (♯ ♭, the editors' formatter).
    "Hi-hat on F\u{266f}2",
    "Ride on D\u{266f}3",
    "Centre on D2",
    "A kit Cantus models",
    "A kit recorded",
    "Search the kits",
    "Content window",
    "On an edit",
    "Kick: computed",
    "Write this whole kit",
    "The struck drums",
];

#[test]
fn the_face_keeps_every_control_and_is_chosen_from_the_menu() {
    let mut r = Rig::new();
    assert!(tympanum::face::on(), "a new install wears the Proscenium");
    assert_eq!(r.view(), None);
    // One control changed on the new face: the model 7 switch. Both faces are then swept
    // with the struck drums playing, the state with the most controls (the baked pieces).
    let at = tympanum::kits::model_7_switch_rect(&r.ctx, r.drums).expect("the switch");
    r.click(at.center());
    let model = r.app.native_of(r.drums).unwrap().get("model");
    assert_eq!(model, 3.0, "model 7 chosen on the new face");

    let area = editor_area(&r);
    let new_kit = r.names(area);
    r.app.inst.view = View::Mixer;
    r.idle(3);
    let new_mixer = r.names(area);
    r.app.inst.view = View::Play;
    r.idle(3);

    // The ⋯ menu's Face: Classic.
    choose_face(&mut r, "Classic");
    assert_eq!(r.view(), Some("classic"));
    assert!(!tympanum::face::on());
    let area = editor_area(&r);
    let old_kit = r.names(area);
    r.app.inst.view = View::Mixer;
    r.idle(3);
    let old_mixer = r.names(area);
    r.app.inst.view = View::Play;
    r.idle(3);
    let at = tympanum::kits::model_7_switch_rect(&r.ctx, r.drums).expect("the switch");
    r.click(at.center());
    let model = r.app.native_of(r.drums).unwrap().get("model");
    assert_eq!(
        model, 1.0,
        "and let go on the classic face: the same command"
    );

    // Nothing the classic editor names is missing on the new face.
    let mut missing = Vec::new();
    for (what, old, new) in [
        ("Kit", &old_kit, &new_kit),
        ("Mixer", &old_mixer, &new_mixer),
    ] {
        let new = bare(new);
        for name in bare(old).keys() {
            if !new.contains_key(name) {
                missing.push(format!("{what}: {name}"));
            }
        }
    }
    assert!(
        missing.is_empty(),
        "on the classic face only:\n{}\nnew face says:\n{:?}",
        missing.join("\n"),
        bare(&new_kit).keys().collect::<Vec<_>>()
    );
    let said = bare(&new_kit);
    for name in KIT_CONTROLS {
        assert!(
            said.keys().any(|k| k.contains(name)),
            "{name} is not named on the new face: {:?}",
            said.keys().collect::<Vec<_>>()
        );
    }

    // Back to its own face, and the choice is kept for the next start.
    choose_face(&mut r, "Proscenium");
    assert_eq!(r.view(), Some("proscenium"));
    assert!(tympanum::face::on());
    let kept = std::fs::read_to_string(r.dir.path().join("settings.json")).unwrap();
    assert!(kept.contains("proscenium"), "{kept}");
}

/// Open the editor's ⋯ menu by clicking its key, and click the row that says `row`.
fn choose_face(r: &mut Rig, row: &str) {
    let area = editor_area(r);
    // The ⋯ key is in the editor's header, over the picture: sweep that band.
    let header = egui::Rect::from_min_max(
        egui::pos2(area.left(), area.top()),
        egui::pos2(SIZE.x, area.top() + 70.0),
    );
    let keys = r.names(header);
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
    let rows = r.names(area);
    let at = *rows
        .get(row)
        .unwrap_or_else(|| panic!("no {row} in the menu: {:?}", rows.keys()));
    r.click(at);
    r.idle(2);
}

#[test]
fn only_a_modelled_kit_on_its_own_face_wears_its_name() {
    let studio = cantus_core::inst::tympanum_kit::modelled_kit("studio").unwrap();
    let mut recorded = studio.clone();
    recorded.modelled = false;
    let view = |id: &str| cantus_ui::views::fx::unit_view::set_view("tympanum", id);
    view("proscenium");
    assert_eq!(
        tympanum::face::painted_name(&studio).as_deref(),
        Some("STUDIO MAPLE")
    );
    assert_eq!(tympanum::face::painted_name(&recorded), None);
    assert!(!tympanum::face::tag_line(&studio).contains("Studio Maple"));
    assert!(tympanum::face::tag_line(&recorded).starts_with("Studio Maple"));
    view("classic");
    assert_eq!(tympanum::face::painted_name(&studio), None);
    assert_eq!(tympanum::face::skin().key, "inst.tympanum");
    view("proscenium");
    assert_eq!(tympanum::face::skin().key, "inst.tympanum.stage");
    cantus_ui::kit::skin::set_enabled(false);
    assert!(
        !tympanum::face::on(),
        "units' faces off: the classic editor"
    );
    assert_eq!(tympanum::face::painted_name(&studio), None);
    cantus_ui::kit::skin::set_enabled(true);
}

/// The name reaches the picture itself, in both renderers: the scene the stage builds for a
/// modelled kit carries it, and drawn (vector) or photographed (per pixel) the picture with
/// it differs from the one without; on Classic the scene carries none.
#[test]
fn the_name_reaches_both_pictures() {
    use cantus_ui::scene::{self, backend, SceneBackend, Subject};
    let studio = cantus_core::inst::tympanum_kit::modelled_kit("studio").unwrap();
    let spec = NativeSpec::new(InstrumentKind::AcousticDrums);
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    cantus_ui::views::fx::unit_view::set_view("tympanum", "proscenium");
    let s = cantus_ui::kit::Style::current();
    let lk = tympanum::Look::default();
    let named = tympanum::stage::view(&studio, &spec, &lk, false, None, &s);
    let Subject::Kit { name, .. } = &named.subject else {
        panic!("a kit");
    };
    assert_eq!(name.as_deref(), Some("STUDIO MAPLE"));
    let mut bare = named.clone();
    if let Subject::Kit { name, .. } = &mut bare.subject {
        *name = None;
    }
    let size = egui::vec2(420.0, 260.0);
    // Drawn.
    backend::set_default(SceneBackend::Vector);
    let (a, b) = (
        scene::stats(&named, size).ops,
        scene::stats(&bare, size).ops,
    );
    assert!(
        a > b + 50,
        "the vector picture draws the letters: {a} vs {b}"
    );
    assert!(scene::image(&named, size, 1.0).pixels != scene::image(&bare, size, 1.0).pixels);
    // Photographic.
    cantus_ui::views::inst::chorda::scene::hybrid::register();
    backend::set_default(SceneBackend::PerPixel);
    assert!(
        scene::image(&named, size, 1.0).pixels != scene::image(&bare, size, 1.0).pixels,
        "the photographic picture paints the letters"
    );
    backend::set_default(SceneBackend::Vector);
    // Classic: the scene has no name.
    cantus_ui::views::fx::unit_view::set_view("tympanum", "classic");
    let plain = tympanum::stage::view(&studio, &spec, &lk, false, None, &s);
    let Subject::Kit { name, .. } = &plain.subject else {
        panic!("a kit");
    };
    assert!(name.is_none());
    cantus_ui::views::fx::unit_view::set_view("tympanum", "proscenium");
}

/// r51 faces8 — the polished face (`docs/round51/faces8/tympanum-A*`): where the snare is
/// struck is a real slider now (a drag along its row moves `p1.pos` to the bar's end, the
/// whole drag one undo step), and the console — 10 taller, under the row — keeps its Kit
/// knobs: *Ring* dragged up turns `ring`, one undo step.
#[test]
fn the_polished_face_s_sliders_and_knobs_move_their_values_in_one_step() {
    let mut r = Rig::polished();
    let value = |r: &Rig, key: &str| r.app.native_of(r.drums).unwrap().get(key);

    // From centre: its row is 35 tall at 100 %, the bar 26 under its top, its thumb's travel
    // ending some 57 short of the row's right (the well, 6, half a thumb): a drag to 50 short
    // carries it to the end.
    let row = tympanum::face::struck_slider_rect(&r.ctx, r.drums).expect("the slider is drawn");
    let k = row.height() / 35.0;
    let y = row.top() + 26.0 * k;
    assert_eq!(value(&r, "p1.pos"), 0.0, "the snare at its own spot");
    r.drag(
        egui::pos2(row.left() + 2.0 * k, y),
        egui::pos2(row.right() - 50.0 * k, y),
    );
    assert!(
        value(&r, "p1.pos") > 0.9,
        "dragged to the bar's end: {}",
        value(&r, "p1.pos")
    );
    r.app.undo();
    assert_eq!(
        value(&r, "p1.pos"),
        0.0,
        "one undo step takes the drag back"
    );

    // The console under the row, and its Kit knobs.
    let console = tympanum::face::console_rect(&r.ctx, r.drums).expect("the console");
    let pic = tympanum::stage::picture_rect(&r.ctx, r.drums).expect("the picture");
    assert!(console.top() > pic.bottom(), "{console:?} under {pic:?}");
    let said = bare(&r.names(console));
    for name in [
        "Timing", "Strength", "Tight", "Open", "Tune", "Ring", "Level",
    ] {
        assert!(
            said.keys().any(|k| k.contains(name)),
            "{name} on the console: {:?}",
            said.keys()
        );
    }
    let ring = said["Ring"];
    assert_eq!(value(&r, "ring"), 1.0);
    r.drag(ring, ring - egui::vec2(0.0, 40.0));
    assert!(
        value(&r, "ring") > 1.1,
        "Ring turned: {}",
        value(&r, "ring")
    );
    r.app.undo();
    assert_eq!(value(&r, "ring"), 1.0, "one undo step takes the turn back");
}

/// r51 faces8 — Damping's name in the polished face's Sound cell: the locale's own short
/// form in Spanish (`make.damping`'s «Amortig.»: «Amortiguación» touched its neighbours in
/// the cells as wide as their words), the full word in English.
#[test]
fn damping_has_its_short_spanish_name_on_the_polished_face() {
    use cantus_ui::i18n::{t_in, Locale};
    assert_eq!(t_in(Locale::Es, "tympanum.damp.short"), "Amortig.");
    assert_eq!(t_in(Locale::En, "tympanum.damp.short"), "Damping");
    assert_eq!(
        t_in(Locale::Es, "tympanum.damp.short"),
        t_in(Locale::Es, "make.damping"),
        "the locale's own short form"
    );
}

/// r51 faces8 reading pass — the struck sliders (*From centre*, *Spread*) keep the gesture
/// rules: a click alone and a press held still change nothing (no step to undo either), a
/// whole drag is one step, a double-click — a second after anything else — sets the
/// default in one step.
#[test]
fn the_struck_sliders_edit_only_when_moved_and_reset_on_double_click() {
    let mut r = Rig::polished();
    let value = |r: &Rig, key: &str| r.app.native_of(r.drums).unwrap().get(key);
    let first = tympanum::face::struck_slider_rect(&r.ctx, r.drums).expect("the slider is drawn");
    let k = first.height() / 35.0;
    for (i, key) in ["p1.pos", "p1.spread"].into_iter().enumerate() {
        let row = first.translate(egui::vec2(0.0, 36.0 * k * i as f32));
        let y = row.top() + 26.0 * k;
        let mid = egui::pos2(row.left() + row.width() * 0.4, y);
        let start = value(&r, key);
        r.drag(
            egui::pos2(row.left() + 2.0 * k, y),
            egui::pos2(row.right() - 50.0 * k, y),
        );
        let dragged = value(&r, key);
        assert!(dragged > start + 0.5, "{key} dragged: {start} -> {dragged}");

        // A click alone, then a press held still past egui's drag delay: nothing.
        r.idle(60);
        r.click(mid);
        assert_eq!(value(&r, key), dragged, "{key}: a click alone is no edit");
        r.idle(60);
        r.frame(vec![egui::Event::PointerMoved(mid)]);
        r.button(mid, true);
        r.idle(45);
        r.button(mid, false);
        r.idle(2);
        assert_eq!(
            value(&r, key),
            dragged,
            "{key}: a press held still is no edit"
        );

        // A double-click a second after: the default, one step.
        r.idle(60);
        r.frame(vec![egui::Event::PointerMoved(mid)]);
        for _ in 0..2 {
            r.button(mid, true);
            r.button(mid, false);
        }
        r.idle(2);
        assert_eq!(
            value(&r, key),
            start,
            "{key}: a double-click sets the default"
        );
        r.app.undo();
        assert_eq!(
            value(&r, key),
            dragged,
            "{key}: one step takes the reset back"
        );
        r.app.undo();
        assert_eq!(
            value(&r, key),
            start,
            "{key}: the next step is the drag's (the click and the press left none)"
        );
        r.idle(60);
    }
}

/// r51 faces8 fix — the struck head's spot and its figures agree: with *From centre* at
/// «+0 %» and no hit yet (*Last hit* a dash) the head shows no spot off its centre (the
/// offset counts from the piece's own spot, so the face draws the last hit's spot only);
/// a hit right of the centre puts the spot there.
#[test]
fn the_struck_spot_agrees_with_from_centre_and_the_last_hit() {
    struck_spot_case(Rig::polished(), "polished");
}

/// The same reading on the classic face: one rule draws the spot on both (the coordinator's
/// ruling of 2026-12-27 — a spot at the wrong place is a wrong reading, not a style).
#[test]
fn the_classic_face_draws_the_same_struck_spot() {
    struck_spot_case(Rig::classic(), "classic");
}

fn struck_spot_case(mut r: Rig, face: &str) {
    assert_eq!(
        r.app.native_of(r.drums).unwrap().get("p1.pos"),
        0.0,
        "From centre at +0 %"
    );
    let (head, spot) = tympanum::face::struck_head(&r.ctx, r.drums).expect("the head is drawn");
    // No hit yet (*Last hit* a dash): no spot at all, so none stands off the centre beside
    // the «+0 %».
    assert_eq!(spot, None, "{face}: no hit yet, no spot on {head:?}");

    // A hit right of the centre: the spot is drawn there.
    let at = head.center() + egui::vec2(head.width() * 0.25, 0.0);
    r.click(at);
    let (head, spot) = tympanum::face::struck_head(&r.ctx, r.drums).expect("the head is drawn");
    let q = spot.unwrap_or_else(|| panic!("{face}: a hit draws its spot"));
    assert!(
        q.x > head.center().x + 2.0 && (q.y - head.center().y).abs() <= 1.0,
        "{face}: the spot right of the centre where the hit landed: {q:?} on {head:?}"
    );
}

/// r51 faces8 — a control the engine does not hear in the kit's present state says so on the
/// help line (`docs/round51/faces8-tympanum-build.md`, «What the engine ignores»): on the
/// face, on the studio kit's model 1, *From centre* does not and *Spread* does (its drums have
/// no off-centre recording, ADR 0200 amended); on the jazz kit Spread's tip says what it does
/// in a musician's words; then each state the table names, through the face's own rule.
#[test]
fn a_control_the_engine_does_not_hear_says_so_on_the_help_line() {
    use cantus_core::inst::tympanum_kit::PieceKind;
    let mut r = Rig::polished();
    let said = r.names(editor_area(&r));
    let line = |name: &str| {
        said.keys()
            .find(|k| k.starts_with(name))
            .unwrap_or_else(|| panic!("{name} on the face: {:?}", said.keys()))
            .clone()
    };
    assert!(
        line("Spread").contains("changes nothing"),
        "{}",
        line("Spread")
    );
    for live in ["From centre", "Ring", "Tune"] {
        assert!(!line(live).contains("changes nothing"), "{}", line(live));
    }

    use tympanum::def::{def_of, idle_key};
    let mut spec = NativeSpec::new(InstrumentKind::AcousticDrums);
    // The studio kit, model 1: Ring and From centre heard; Never twice, Wires and Spread not.
    assert_eq!(idle_key(&spec, "ring"), None);
    assert_eq!(idle_key(&spec, "tune"), None);
    assert_eq!(idle_key(&spec, "p1.pos"), None);
    assert_eq!(idle_key(&spec, "p1.damp"), None);
    assert_eq!(
        idle_key(&spec, "p1.spread"),
        Some("tympanum.idle.spread_unmeasured"),
        "the studio kit was not recorded off the centre"
    );
    assert_eq!(idle_key(&spec, "vary"), Some("tympanum.idle.vary_modelled"));
    assert_eq!(
        idle_key(&spec, "p1.wires"),
        Some("tympanum.idle.wires"),
        "the studio snare was recorded with its wires on only"
    );
    let cymbal = def_of(&spec)
        .pieces
        .iter()
        .find(|p| p.kind == PieceKind::Crash)
        .expect("the studio kit's crash")
        .index;
    assert_eq!(
        idle_key(&spec, &format!("p{cymbal}.spread")),
        Some("tympanum.idle.spread_cymbal")
    );
    // Model 7: the struck snare lands where its physics says; a cymbal still tilts.
    spec.set("model", 3.0);
    assert_eq!(
        idle_key(&spec, "p1.pos"),
        Some("tympanum.idle.pos_struck"),
        "the studio kit's snare is struck under model 7"
    );
    assert_eq!(
        idle_key(&spec, "p1.spread"),
        Some("tympanum.idle.spread_struck")
    );
    let def = def_of(&spec);
    let crash = def
        .pieces
        .iter()
        .find(|p| p.kind == PieceKind::Crash)
        .expect("the studio kit's crash")
        .index;
    assert_eq!(
        idle_key(&spec, &format!("p{crash}.pos")),
        None,
        "a crash keeps its table"
    );
    // The jazz kit has no struck drum: model 7 leaves its snare's tilt.
    spec.set_text("kit", Some("model:jazz".into())).unwrap();
    assert_eq!(idle_key(&spec, "p1.pos"), None);
    assert_eq!(
        idle_key(&spec, "p1.spread"),
        None,
        "the jazz snare scatters under model 7"
    );
    let jazz = def_of(&spec);
    for p in &jazz.pieces {
        let want = match p.kind {
            PieceKind::Snare | PieceKind::RackTom | PieceKind::FloorTom => None,
            PieceKind::Kick => Some("tympanum.idle.spread_unmeasured"),
            _ => Some("tympanum.idle.spread_cymbal"),
        };
        let key = format!("p{}.spread", p.index);
        assert_eq!(idle_key(&spec, &key), want, "{key}: {:?}", p.kind);
    }
    assert_eq!(
        idle_key(&spec, "p1.wires"),
        None,
        "the jazz snare's wires are measured"
    );
    spec.set("model", 1.0);
    assert_eq!(idle_key(&spec, "p1.wires"), None);
    spec.set_text("kit", Some("model:studio".into())).unwrap();
    spec.set("model", 3.0);
    assert_eq!(
        idle_key(&spec, "p1.wires"),
        Some("tympanum.idle.wires_struck")
    );
    spec.set_text("kit", Some("model:jazz".into())).unwrap();
    // A recorded kit: no ring, no tilt; its takes vary.
    spec.set_text("kit", Some("pack:somepack/somekit".into()))
        .unwrap();
    assert_eq!(idle_key(&spec, "ring"), Some("tympanum.idle.ring_recorded"));
    assert_eq!(
        idle_key(&spec, "p1.pos"),
        Some("tympanum.idle.pos_recorded")
    );
    assert_eq!(
        idle_key(&spec, "p1.spread"),
        Some("tympanum.idle.pos_recorded")
    );
    assert_eq!(
        idle_key(&spec, "p1.wires"),
        Some("tympanum.idle.wires_recorded")
    );
    assert_eq!(idle_key(&spec, "vary"), None);
    assert_eq!(idle_key(&spec, "p1.tune"), None);
    assert_eq!(idle_key(&spec, "p1.damp"), None);
    use cantus_ui::i18n::{t_in, Locale};
    for key in [
        "tympanum.idle.ring_recorded",
        "tympanum.idle.vary_modelled",
        "tympanum.idle.wires",
        "tympanum.idle.wires_struck",
        "tympanum.idle.wires_recorded",
        "tympanum.what.wires",
        "tympanum.idle.spread_cymbal",
        "tympanum.idle.spread_struck",
        "tympanum.idle.spread_unmeasured",
        "tympanum.what.spread",
        "tympanum.idle.pos_recorded",
        "tympanum.idle.pos_struck",
    ] {
        let (en, es) = (t_in(Locale::En, key), t_in(Locale::Es, key));
        assert!(en != key && es != en, "{key}: {en} / {es}");
    }
}
