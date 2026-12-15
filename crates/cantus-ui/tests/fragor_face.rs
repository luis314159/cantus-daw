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

    // The panel's controls under the pointer, at the board's places.
    let gate = value(&app, "gate");
    drag_up(&mut app, pos2(232.0, 298.0));
    assert!(value(&app, "gate") > gate, "the gate's knob turns");
    app.undo();
    assert_eq!(value(&app, "gate"), gate, "one step");
    for (key, at) in [("in", 302.0), ("mix", 812.0), ("out", 888.0)] {
        let was = value(&app, key);
        drag_up(&mut app, pos2(at, 298.0));
        if key == "mix" {
            assert_eq!(value(&app, key), was, "the mix is at its top already");
        } else {
            assert!(value(&app, key) > was, "{key} turns");
        }
    }
    click(&mut app, pos2(585.0, 300.0));
    assert_eq!(value(&app, "os"), 2.0, "the slide to 8x");
    click(&mut app, pos2(720.0, 299.0));
    assert_eq!(value(&app, "mono"), 1.0, "the toggle to Mono");
    click(&mut app, pos2(660.0, 299.0));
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
