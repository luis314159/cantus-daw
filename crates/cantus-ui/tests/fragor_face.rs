//! Fragor's face (round 49, ADR 0190), end to end on the boot path: an app made by
//! `CantusApp::assemble`, Fragor inserted the way the picker inserts it and its editor
//! opened as a user opens it; every global control found on the head, on *Classic* and with
//! the ends beside the pedals; controls worked with the pointer on the head; and the face,
//! the ends and the panel chosen from the ⋯ menu, kept through a restart. Its own test
//! binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::automate::probe;
use cantus_ui::raster::shoot_events;
use cantus_ui::views::fx::unit_view::{self, face};
use cantus_ui::{views, CantusApp};
use egui::{pos2, Event, Modifiers, PointerButton, Pos2, Vec2};
use std::cell::RefCell;
use std::collections::BTreeSet;
use std::rc::Rc;

const KIND: EffectKind = EffectKind::Pedal;

fn assemble() -> CantusApp {
    let files = Files::read(
        &cantus_ui::app::config_dir(),
        Some(cantus_ui::i18n::Locale::En),
    );
    CantusApp::assemble(
        &egui::Context::default(),
        files,
        None,
        EngineHandle::dummy(),
        None,
        None,
        None,
        false,
    )
}

fn ctx() -> egui::Context {
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    cantus_ui::theme::apply(&cantus_ui::theme::slate(), &ctx);
    views::fx::frame::shell_of(KIND).set_scale(&ctx, 1.0);
    ctx
}

fn size() -> Vec2 {
    views::fx::frame::designed_size(KIND)
}

/// Fragor on a track's strip, its editor open at the window's corner.
fn open(app: &mut CantusApp) -> (StripId, EffectId) {
    let mut p = Project::new("Fragor");
    let track = p.make_track("Keys");
    p.tracks.push(track);
    app.replace_project(p);
    let strip = app.project().tracks[0].strip.expect("a strip");
    app.add_effect(strip, KIND);
    let effect = app.project().strip(strip).unwrap().effects[0].id;
    app.open_effect_editor(strip, effect);
    app.fx.pos = Some(pos2(0.0, 0.0));
    (strip, effect)
}

fn frames(app: &mut CantusApp, n: usize, events: impl Fn(usize) -> Vec<Event>) {
    shoot_events(
        &ctx(),
        size(),
        1.0,
        n,
        None,
        |f, _| events(f),
        |ui| {
            let c = ui.ctx().clone();
            views::fx::window(app, &c)
        },
    );
}

fn settle(app: &mut CantusApp) {
    frames(app, 6, |_| Vec::new());
}

fn press(p: Pos2, pressed: bool) -> Event {
    Event::PointerButton {
        pos: p,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::default(),
    }
}

fn click(app: &mut CantusApp, at: Pos2) {
    frames(app, 10, |f| match f {
        2 => vec![Event::PointerMoved(at)],
        3 => vec![press(at, true)],
        4 => vec![press(at, false)],
        _ => Vec::new(),
    });
}

fn drag_up(app: &mut CantusApp, from: Pos2) {
    let to = from - egui::vec2(0.0, 40.0);
    frames(app, 14, |f| match f {
        2 => vec![Event::PointerMoved(from)],
        3 => vec![press(from, true)],
        4..=8 => vec![Event::PointerMoved(
            from + (to - from) * ((f - 3) as f32 / 5.0),
        )],
        9 => vec![press(to, false)],
        _ => Vec::new(),
    });
}

/// The ⋯ menu's row `at` (the editor's rows come first), clicked.
fn menu_pick(app: &mut CantusApp, at: usize) {
    let more = app
        .fx
        .fragor
        .chrome
        .more_button
        .expect("the ⋯ button is drawn");
    let rows: Rc<RefCell<Vec<egui::Rect>>> = Rc::default();
    let seen = rows.clone();
    shoot_events(
        &ctx(),
        size(),
        1.0,
        18,
        None,
        |f, _| {
            let row = || {
                let r = seen.borrow();
                assert!(!r.is_empty(), "the menu is drawn");
                r[at].center()
            };
            match f {
                2 => vec![Event::PointerMoved(more.center())],
                3 => vec![press(more.center(), true)],
                4 => vec![press(more.center(), false)],
                9 => vec![Event::PointerMoved(row())],
                10 => vec![press(row(), true)],
                11 => vec![press(row(), false)],
                _ => Vec::new(),
            }
        },
        |ui| {
            let c = ui.ctx().clone();
            views::fx::window(app, &c);
            let now = &app.fx.fragor.chrome.menu_rows;
            if !now.is_empty() {
                *rows.borrow_mut() = now.clone();
            }
        },
    );
}

/// The ⋯ menu's rows, Copy A/B first (the app's host offers it): on the head band, head,
/// Classic, panel band, brass, nickel, ends, then the colourways; on the board band, head,
/// Classic, then the colourways.
const HEAD_ROW: usize = 2;
const CLASSIC_ROW: usize = 3;
const NICKEL_ROW: usize = 6;
const ENDS_ROW: usize = 7;

/// The names of the controls a frame of the editor offers with their menus.
fn controls(app: &mut CantusApp) -> BTreeSet<String> {
    settle(app);
    probe::start();
    frames(app, 1, |_| Vec::new());
    let mut names: BTreeSet<String> = probe::take().into_iter().map(|(n, _)| n).collect();
    names.extend(probe::take_learn().into_iter().map(|(n, _)| n));
    names
}

fn inventory(spec: &EffectSpec) -> Vec<String> {
    let mut keys = vec!["gate", "in", "mix", "out", "os", "mono", "s1", "s2", "s3"];
    for i in 0..3 {
        let v = spec.get(cantus_core::fx::fragor::SLOTS[i]) as usize;
        if v > 0 {
            keys.push(cantus_core::fx::fragor::SWITCHES[v - 1]);
        }
    }
    keys.iter()
        .map(|k| cantus_ui::i18n::t(KIND.param(k).expect("a parameter").label_key))
        .collect()
}

#[test]
fn the_head_keeps_every_control_and_the_face_is_the_users() {
    let _theme_turn = theme_turn();
    let data = tempfile::tempdir().unwrap();
    std::env::set_var("CANTUS_DATA_DIR", data.path());
    std::fs::create_dir_all(cantus_ui::app::config_dir()).unwrap();
    let mut app = assemble();
    let (strip, effect) = open(&mut app);
    let value =
        |app: &CantusApp, key: &str| app.project().effect(strip, effect).unwrap().spec.get(key);
    let all = |app: &mut CantusApp, face: &str| {
        let names = controls(app);
        let want = inventory(&app.project().effect(strip, effect).unwrap().spec);
        let missing: Vec<&String> = want.iter().filter(|w| !names.contains(*w)).collect();
        assert!(
            missing.is_empty(),
            "{face}: {missing:?} not among {names:?}"
        );
    };

    // A new installation: the head, brass, no ends.
    settle(&mut app);
    assert!(views::fx::fragor::shows_head());
    assert!(app.settings.unit_views.is_empty());
    all(&mut app, "the head");

    // The panel's controls under the pointer, at the board's places (round 51: the knobs'
    // centres 56 pt under the 104-pt panel's top, 236).
    let gate = value(&app, "gate");
    drag_up(&mut app, pos2(232.0, 292.0));
    assert!(value(&app, "gate") > gate, "the gate's knob turns");
    app.undo();
    assert_eq!(value(&app, "gate"), gate, "one step");
    for (key, at) in [("in", 304.0), ("mix", 812.0), ("out", 888.0)] {
        let was = value(&app, key);
        drag_up(&mut app, pos2(at, 292.0));
        if key == "mix" {
            assert_eq!(value(&app, key), was, "the mix is at its top already");
        } else {
            assert!(value(&app, key) > was, "{key} turns");
        }
    }
    // The slide on its track (278 … 300), the toggle on its words' line (291).
    click(&mut app, pos2(585.0, 290.0));
    assert_eq!(value(&app, "os"), 2.0, "the slide to 8x");
    click(&mut app, pos2(720.0, 291.0));
    assert_eq!(value(&app, "mono"), 1.0, "the toggle to Mono");
    click(&mut app, pos2(660.0, 291.0));
    assert_eq!(value(&app, "mono"), 0.0, "and back");

    // Nickel, then the ends, from the menu: kept in the settings.
    menu_pick(&mut app, NICKEL_ROW);
    assert!(unit_view::is(face::FRAGOR_PANEL, face::NICKEL, "brass"));
    menu_pick(&mut app, ENDS_ROW);
    assert!(unit_view::is(face::FRAGOR_ENDS, face::ON, "off"));
    assert_eq!(
        app.settings
            .unit_views
            .get("fragor.ends")
            .map(String::as_str),
        Some("on")
    );
    all(&mut app, "the head with its ends");
    let out = value(&app, "out");
    drag_up(&mut app, pos2(1040.0, 580.0));
    assert!(value(&app, "out") > out, "Output in the Out unit");
    let input = value(&app, "in");
    drag_up(&mut app, pos2(100.0, 580.0));
    assert!(value(&app, "in") > input, "Input in the In unit");

    // Classic, from the menu: the board as before, every control on it.
    menu_pick(&mut app, CLASSIC_ROW);
    assert!(!views::fx::fragor::shows_head());
    assert_eq!(
        app.settings.unit_views.get("fragor").map(String::as_str),
        Some("classic")
    );
    all(&mut app, "Classic");

    // A restart: the thread forgets, the boot path reads the settings again.
    unit_view::set_views(std::iter::empty());
    assert!(views::fx::fragor::shows_head());
    let mut again = assemble();
    assert!(!views::fx::fragor::shows_head(), "applied by assemble");
    assert!(unit_view::is(face::FRAGOR_PANEL, face::NICKEL, "brass"));
    open(&mut again);
    settle(&mut again);
    menu_pick(&mut again, HEAD_ROW);
    assert!(views::fx::fragor::shows_head());
    unit_view::set_views(std::iter::empty());
}

/// The editor run frame by frame at 60 frames a second of simulated time, so egui tells a
/// double-click (two clicks within 0.3 s) from two clicks — `shoot_events` moves a quarter
/// second a frame.
struct Clock {
    ctx: egui::Context,
    t: f64,
}

impl Clock {
    fn new() -> Clock {
        Clock { ctx: ctx(), t: 0.0 }
    }

    fn frame(&mut self, app: &mut CantusApp, events: Vec<Event>) {
        self.t += 1.0 / 60.0;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, size())),
            time: Some(self.t),
            predicted_dt: 1.0 / 60.0,
            events,
            ..Default::default()
        };
        let mut out = self.ctx.run_ui(input, |ui| {
            let c = ui.ctx().clone();
            views::fx::window(app, &c)
        });
        out.textures_delta.clear();
    }

    fn idle(&mut self, app: &mut CantusApp, frames: usize) {
        for _ in 0..frames {
            self.frame(app, Vec::new());
        }
    }

    fn click(&mut self, app: &mut CantusApp, at: Pos2) {
        self.frame(app, vec![Event::PointerMoved(at)]);
        self.frame(app, vec![press(at, true)]);
        self.frame(app, vec![press(at, false)]);
        self.idle(app, 2);
    }

    /// A second of quiet first (egui counts a click as the third of a triple when the one
    /// before the last came within 0.6 s), then two clicks 1/60 s apart.
    fn double_click(&mut self, app: &mut CantusApp, at: Pos2) {
        self.idle(app, 60);
        self.frame(app, vec![Event::PointerMoved(at)]);
        for _ in 0..2 {
            self.frame(app, vec![press(at, true)]);
            self.frame(app, vec![press(at, false)]);
        }
        self.idle(app, 2);
    }
}

/// A double-click on the head's oversampling slide and on its channels' toggle takes each to
/// its default in ONE undo step, the click that began it included: one undo returns the
/// value from before its first click (round 51, the reading pass's ruling; batch 7's Arcus
/// pads fold the same way). On the boot path's app.
#[test]
fn a_double_click_on_the_slide_and_the_toggle_is_one_step() {
    let _theme_turn = theme_turn();
    let data = tempfile::tempdir().unwrap();
    std::env::set_var("CANTUS_DATA_DIR", data.path());
    std::fs::create_dir_all(cantus_ui::app::config_dir()).unwrap();
    unit_view::set_views(std::iter::empty());
    let mut app = assemble();
    let (strip, effect) = open(&mut app);
    let value =
        |app: &CantusApp, key: &str| app.project().effect(strip, effect).unwrap().spec.get(key);
    let steps = |app: &CantusApp| app.bus.history().len();
    let mut clock = Clock::new();
    clock.idle(&mut app, 10);
    assert!(views::fx::fragor::shows_head());

    // The slide: 8x by a click, then a double-click on 2x — its default (4x), one step.
    assert_eq!(value(&app, "os"), 1.0, "a new Fragor oversamples 4x");
    clock.click(&mut app, pos2(585.0, 290.0));
    assert_eq!(value(&app, "os"), 2.0, "a click takes the slide to 8x");
    let before = steps(&app);
    clock.double_click(&mut app, pos2(512.0, 290.0));
    assert_eq!(value(&app, "os"), 1.0, "the double-click: its default");
    assert_eq!(steps(&app), before + 1, "the double-click is one step");
    app.undo();
    assert_eq!(
        value(&app, "os"),
        2.0,
        "one undo: the value before the double-click's first click"
    );

    // The toggle: Mono by a click on its right, then a double-click on its boss — the first
    // click flips it, the second takes it to its default (Stereo); one step.
    clock.idle(&mut app, 60);
    clock.click(&mut app, pos2(720.0, 291.0));
    assert_eq!(value(&app, "mono"), 1.0, "a click takes the toggle to Mono");
    let before = steps(&app);
    clock.double_click(&mut app, pos2(690.0, 291.0));
    assert_eq!(value(&app, "mono"), 0.0, "the double-click: its default");
    assert_eq!(steps(&app), before + 1, "the double-click is one step");
    app.undo();
    assert_eq!(
        value(&app, "mono"),
        1.0,
        "one undo: the value before the double-click's first click"
    );
    unit_view::set_views(std::iter::empty());
}

/// Every text a frame of the window paints: its words (as set) and where.
fn painted(
    app: &mut CantusApp,
    locale: cantus_ui::i18n::Locale,
    k: f32,
) -> Vec<(String, egui::Rect)> {
    fn walk(s: &egui::Shape, out: &mut Vec<(String, egui::Rect)>) {
        match s {
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            egui::Shape::Text(t) => {
                let r = t.galley.rect.translate(t.pos.to_vec2());
                out.push((t.galley.text().to_string(), r));
            }
            _ => {}
        }
    }
    let ctx = ctx();
    cantus_ui::i18n::set_thread_locale(locale);
    views::fx::frame::shell_of(KIND).set_scale(&ctx, k);
    let size = size() * k;
    let mut found = Vec::new();
    for i in 0..8 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, size)),
            time: Some(i as f64 / 60.0),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let c = ui.ctx().clone();
            views::fx::window(app, &c)
        });
        out.textures_delta.clear();
        found.clear();
        out.shapes.iter().for_each(|c| walk(&c.shape, &mut found));
    }
    found
}

/// The head in every colourway, both languages, with and without its ends, an empty board
/// too: it paints, its words are those of the language, every text and every pedal lies
/// inside the window, the pedals do not overlap each other (nor the ends), and *Units wear
/// their own faces* off shows the board it was before.
#[test]
fn the_head_paints_in_every_state() {
    let _theme_turn = theme_turn();
    let mut app = CantusApp::from_parts(
        Some(cantus_ui::starter_project()),
        EngineHandle::dummy(),
        false,
    );
    app.demo_editor("fragor");
    views::fx::demo_feed(&mut app, KIND);
    app.fx.pos = Some(pos2(0.0, 0.0));
    let words = |texts: &[(String, egui::Rect)]| -> String {
        texts
            .iter()
            .map(|t| t.0.to_lowercase())
            .collect::<Vec<_>>()
            .join("|")
    };
    for (locale, wanted) in [
        (
            cantus_ui::i18n::Locale::En,
            [
                "one cycle",
                "harmonics",
                "oversampling",
                "channels",
                "gate",
                "input",
                "mix",
                "output",
                "shapes the sound",
            ],
        ),
        (
            cantus_ui::i18n::Locale::Es,
            [
                "un ciclo",
                "armónicos",
                "sobremuestreo",
                "canales",
                "puerta",
                "entrada",
                "mezcla",
                "salida",
                "dan forma al sonido",
            ],
        ),
    ] {
        for way in ["valve", "cream", "steel"] {
            cantus_ui::kit::skin::set_colourway("fragor", way);
            for ends in ["off", "on"] {
                unit_view::set_view(face::FRAGOR_ENDS, ends);
                for k in [1.0f32, 2.0] {
                    let texts = painted(&mut app, locale, k);
                    let at = format!("{locale:?} {way} ends {ends} at {k}");
                    let all = words(&texts);
                    for w in wanted {
                        assert!(all.contains(w), "{at}: no \"{w}\" painted in {all}");
                    }
                    let window = egui::Rect::from_min_size(Pos2::ZERO, size() * k).expand(1.0);
                    // The shell's footer (status line, latency, OUT) is not the face's.
                    for (s, r) in texts.iter().filter(|t| t.1.top() < (size().y - 24.0) * k) {
                        assert!(
                            window.contains_rect(*r),
                            "{at}: \"{s}\" at {r:?} leaves the window"
                        );
                        assert!(!s.contains('…'), "{at}: \"{s}\" is cut");
                    }
                    let rects: Vec<egui::Rect> = app
                        .fx
                        .fragor
                        .pedal_rects
                        .iter()
                        .flatten()
                        .copied()
                        .collect();
                    assert_eq!(rects.len(), 3, "{at}: three pedals");
                    for (i, r) in rects.iter().enumerate() {
                        assert!(
                            window.contains_rect(*r),
                            "{at}: pedal {i} at {r:?} leaves the window"
                        );
                        for o in &rects[i + 1..] {
                            let hit = r.intersect(*o);
                            assert!(
                                hit.width() < 1.0 || hit.height() < 1.0,
                                "{at}: pedals overlap at {hit:?}"
                            );
                        }
                    }
                }
            }
        }
    }
    unit_view::set_view(face::FRAGOR_ENDS, "off");
    cantus_ui::kit::skin::set_colourway("fragor", "valve");
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    // An empty board paints too.
    let (strip, effect, _) = app.fx.open.expect("open");
    let mut host = views::fx::host::DawHost::new(&mut app, strip, effect, "fragor");
    views::fx::host::FxHost::set_many(
        &mut host,
        &[("s1", 0.0), ("s2", 0.0), ("s3", 0.0)],
        "fragor.cmd.remove",
    );
    drop(host);
    let texts = painted(&mut app, cantus_ui::i18n::Locale::En, 1.0);
    assert!(
        words(&texts).contains("add") || !texts.is_empty(),
        "an empty board paints"
    );
    cantus_ui::kit::skin::set_enabled(false);
    assert!(!views::fx::fragor::shows_head());
    assert!(
        !painted(&mut app, cantus_ui::i18n::Locale::En, 1.0).is_empty(),
        "the board paints with the faces off"
    );
    cantus_ui::kit::skin::set_enabled(true);
    cantus_ui::kit::skin::set_colourways(std::iter::empty());
    unit_view::set_views(std::iter::empty());
}

/// Every text a frame of the window paints, where, and the smallest size it is set at (a
/// value's unit is set a size down from its number).
fn sized(
    app: &mut CantusApp,
    locale: cantus_ui::i18n::Locale,
    k: f32,
) -> Vec<(String, egui::Rect, f32)> {
    fn walk(s: &egui::Shape, out: &mut Vec<(String, egui::Rect, f32)>) {
        match s {
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            egui::Shape::Text(t) => {
                let r = t.galley.rect.translate(t.pos.to_vec2());
                let px = t
                    .galley
                    .job
                    .sections
                    .iter()
                    .map(|s| s.format.font_id.size)
                    .fold(f32::MAX, f32::min);
                out.push((t.galley.text().to_string(), r, px));
            }
            _ => {}
        }
    }
    let ctx = ctx();
    cantus_ui::i18n::set_thread_locale(locale);
    views::fx::frame::shell_of(KIND).set_scale(&ctx, k);
    let size = size() * k;
    let mut found = Vec::new();
    for i in 0..8 {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, size)),
            time: Some(i as f64 / 60.0),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let c = ui.ctx().clone();
            views::fx::window(app, &c)
        });
        out.textures_delta.clear();
        found.clear();
        out.shapes.iter().for_each(|c| walk(&c.shape, &mut found));
    }
    found
}

/// Round 51's polish of the head (batch 8, `docs/round51/faces8.md`), on the demo editor:
/// in both languages, brass and nickel, with and without the ends, at 100 and 200 %, every
/// word on the head — the glass's and the panel's — is set at 11 pt or more (a unit a size
/// down from its number included), none lies over another, every minus is a true one
/// (U+2212, never a hyphen), and the glass says what its cap and dot mean.
#[test]
fn the_polished_head_reads() {
    let _theme_turn = theme_turn();
    let mut app = CantusApp::from_parts(
        Some(cantus_ui::starter_project()),
        EngineHandle::dummy(),
        false,
    );
    app.demo_editor("fragor");
    views::fx::demo_feed(&mut app, KIND);
    app.fx.pos = Some(pos2(0.0, 0.0));
    for (locale, legend) in [
        (cantus_ui::i18n::Locale::En, "shapes the sound"),
        (cantus_ui::i18n::Locale::Es, "dan forma al sonido"),
    ] {
        for ends in ["off", "on"] {
            unit_view::set_view(face::FRAGOR_ENDS, ends);
            for metal in ["brass", face::NICKEL] {
                unit_view::set_view(face::FRAGOR_PANEL, metal);
                for k in [1.0f32, 2.0] {
                    let at = format!("{locale:?} ends {ends} {metal} at {k}");
                    let texts = sized(&mut app, locale, k);
                    // The head: under the shell's header (28 pt), above the case's foot
                    // (350 pt, round 51).
                    let head: Vec<&(String, egui::Rect, f32)> = texts
                        .iter()
                        .filter(|t| !t.0.trim().is_empty())
                        .filter(|t| t.1.center().y > 30.0 * k && t.1.center().y < 350.0 * k)
                        .collect();
                    assert!(
                        head.iter().any(|t| t.0 == legend),
                        "{at}: the glass's legend \"{legend}\" is not painted"
                    );
                    for (s, r, px) in &head {
                        assert!(
                            *px >= 11.0 * k - 0.05,
                            "{at}: \"{s}\" at {r:?} set at {px:.2} pt"
                        );
                        let hyphen = s
                            .chars()
                            .zip(s.chars().skip(1))
                            .any(|(a, b)| a == '-' && b.is_ascii_digit());
                        assert!(!hyphen, "{at}: \"{s}\" has a hyphen for a minus");
                    }
                    for (i, a) in head.iter().enumerate() {
                        for b in &head[i + 1..] {
                            let hit = a.1.intersect(b.1);
                            assert!(
                                hit.width() < 1.0 || hit.height() < 1.0,
                                "{at}: \"{}\" {:?} lies over \"{}\" {:?}",
                                a.0,
                                a.1,
                                b.0,
                                b.1
                            );
                        }
                    }
                }
            }
        }
    }
    unit_view::set_views(std::iter::empty());
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
}

/// Bypassed, the head leaves no reading standing (ADR 0106, round 51): with a note feeding
/// it, its panel shows its meters' readings; bypassed from the host, as the header's button
/// does, the same frame's panel shows «—» for both and no «dBFS»; back on, they return.
#[test]
fn the_bypassed_head_reads_nothing() {
    let _theme_turn = theme_turn();
    let mut app = CantusApp::from_parts(
        Some(cantus_ui::starter_project()),
        EngineHandle::dummy(),
        false,
    );
    app.demo_editor("fragor");
    views::fx::demo_feed(&mut app, KIND);
    app.fx.pos = Some(pos2(0.0, 0.0));
    unit_view::set_views(std::iter::empty());
    // The panel's words: between its top (236) and its foot (340).
    let panel = |app: &mut CantusApp| -> Vec<String> {
        sized(app, cantus_ui::i18n::Locale::En, 1.0)
            .into_iter()
            .filter(|t| t.1.center().y > 236.0 && t.1.center().y < 340.0)
            .map(|t| t.0)
            .collect()
    };
    let playing = panel(&mut app);
    assert!(
        playing.iter().filter(|w| w.contains("dBFS")).count() >= 2,
        "the meters read while it plays: {playing:?}"
    );
    let (strip, effect, _) = app.fx.open.expect("open");
    let set = |app: &mut CantusApp, on: bool| {
        let mut host = views::fx::host::DawHost::new(app, strip, effect, "fragor");
        views::fx::host::FxHost::set_bypassed(&mut host, on);
    };
    set(&mut app, true);
    let bypassed = panel(&mut app);
    assert!(
        !bypassed.iter().any(|w| w.contains("dBFS")),
        "bypassed, a reading stands: {bypassed:?}"
    );
    assert!(
        bypassed.iter().filter(|w| w.as_str() == "\u{2014}").count() >= 2,
        "bypassed, both meters show a dash: {bypassed:?}"
    );
    set(&mut app, false);
    let back = panel(&mut app);
    assert!(
        back.iter().filter(|w| w.contains("dBFS")).count() >= 2,
        "back on, the meters read again: {back:?}"
    );
}

/// One frame of the editor at 60 frames a second of simulated time: the shortest repaint it
/// asked for (`Duration::MAX`: none).
fn asked(app: &mut CantusApp, ctx: &egui::Context, i: usize) -> std::time::Duration {
    let input = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(Pos2::ZERO, size())),
        time: Some(i as f64 / 60.0),
        predicted_dt: 1.0 / 60.0,
        ..Default::default()
    };
    let mut out = ctx.run_ui(input, |ui| {
        let c = ui.ctx().clone();
        views::fx::window(app, &c)
    });
    out.textures_delta.clear();
    out.viewport_output
        .values()
        .map(|v| v.repaint_delay)
        .min()
        .unwrap_or(std::time::Duration::MAX)
}

/// Frames until ten in a row ask for none; the frame it rested at, or `None` within `cap`.
/// The glass's pictures are made on a thread: the wait is counted in frames, never in
/// milliseconds, so a slow runner only takes more of them (docs/RELEASING.md L3).
fn rest(app: &mut CantusApp, ctx: &egui::Context, from: usize, cap: usize) -> Option<usize> {
    let mut quiet = 0;
    for i in from..from + cap {
        if asked(app, ctx, i) == std::time::Duration::MAX {
            quiet += 1;
            if quiet == 10 {
                return Some(i);
            }
        } else {
            quiet = 0;
            // Room for the picture's thread, in real time, between asking frames.
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }
    None
}

/// The head moves while a note sounds and settles after it (the meters fall, the valves
/// cool, the lamps go out), and then rests completely: no frame asked for (round 51, the
/// coordinator's ruling). Also an editor whose telemetry the engine does not fill (ADR 0161:
/// all zeros), which once read 0 dBFS and kept the cables flowing for ever.
#[test]
fn the_head_rests_completely_after_a_note() {
    let _theme_turn = theme_turn();
    unit_view::set_views(std::iter::empty());
    for fed in [false, true] {
        let mut app = CantusApp::from_parts(
            Some(cantus_ui::starter_project()),
            EngineHandle::dummy(),
            false,
        );
        app.demo_editor("fragor");
        app.fx.pos = Some(pos2(0.0, 0.0));
        let ctx = ctx();
        let mut i = 0;
        if fed {
            views::fx::fragor::demo_feed_at(&mut app, 0.35);
            let moving = (0..30).any(|f| asked(&mut app, &ctx, f) < std::time::Duration::MAX);
            assert!(moving, "a sounding note moves the head");
            i = 30;
            // The note ends: the unit's own report of silence.
            views::fx::fragor::demo_feed_at(&mut app, 0.0);
        }
        let at = rest(&mut app, &ctx, i, 3_000);
        assert!(at.is_some(), "fed {fed}: the head never came to rest");
        let at = at.unwrap() + 1;
        for f in at..at + 30 {
            assert_eq!(
                asked(&mut app, &ctx, f),
                std::time::Duration::MAX,
                "fed {fed}: frame {f} asked for a repaint at rest"
            );
        }
        assert!(views::fx::fragor::shows_head());
    }
}

/// This binary's tests take turns (docs/RELEASING.md L5): `theme::apply` installs its palette
/// and the kit's tokens for the whole process, so a test applying a theme repainted another's
/// words mid-measure (beta.16's rehearsal, macOS: fx_limiter's dark demo cut "GAIN REDUCTION").
/// The app has one interface thread; only tests run several.
fn theme_turn() -> std::sync::MutexGuard<'static, ()> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    // Every test starts in the app's own look, whatever the test before it applied.
    cantus_ui::theme::apply(
        &cantus_ui::theme::default_theme(),
        &egui::Context::default(),
    );
    turn
}
