//! Tabula: a pedal taken off at a glance (BACKLOG §6l.G item 46; round 45, `polish`), on the
//! boot path — an app made by `CantusApp::assemble` with the real engine handle, Tabula
//! inserted on a playing strip as the picker inserts it (the guitar rig), its window drawn
//! frame by frame with real pointer events: the ✕ on the pedal under the pointer, a pedal
//! dragged off the board, and the pedal's right-click menu (remove, duplicate, bypass, onto a
//! lane). Each gesture is one command and one step of undo; the board comes back whole.
//! And Fragor's five circuits stand on the guitar shelf of Tabula's picker.

use cantus_core::fx::tabula::{Path, PedalId};
use cantus_core::*;
use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::Files;
use cantus_ui::raster::shoot_events;
use cantus_ui::{views, CantusApp};
use egui::{Event, PointerButton, Pos2, Rect};
use std::path::Path as FsPath;

const KIND: EffectKind = EffectKind::Board;

fn data() -> &'static FsPath {
    static DIR: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("CANTUS_DATA_DIR", d.path());
        d
    })
    .path()
}

fn ctx() -> egui::Context {
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    cantus_ui::theme::apply(&cantus_ui::theme::default_theme(), &ctx);
    views::fx::frame::shell_of(KIND).set_scale(&ctx, 1.0);
    ctx
}

/// The app as it boots, a guitar riff on its one track, Tabula's rig on the track's strip
/// and its window open at the screen's corner.
fn open() -> (CantusApp, Processor, StripId, EffectId, egui::Vec2) {
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
    let (engine, proc_) = EngineHandle::manual(48_000.0);
    let mut app = CantusApp::assemble(
        &egui::Context::default(),
        files,
        None,
        engine,
        None,
        None,
        None,
        false,
    );
    let mut p = Project::new("Tabula");
    let mut track = p.make_track("Guitar");
    let mut clip = p.make_clip("Riff", Ticks::ZERO, Ticks::beats(4));
    clip.notes
        .push(p.make_note(Ticks::ZERO, Ticks::beats(4), 52, 112));
    track.clips.push(clip);
    p.tracks.push(track);
    app.replace_project(p);
    let strip = app.project().tracks[0].strip.expect("a strip");
    app.add_effect(strip, KIND);
    let effect = app.project().strip(strip).unwrap().effects[0].id;
    app.open_effect_editor(strip, effect);
    app.fx.pos = Some(egui::pos2(0.0, 0.0));
    let size = views::fx::frame::designed_size(KIND);
    settle(&mut app, size);
    (app, proc_, strip, effect, size)
}

fn window(app: &mut CantusApp, ui: &mut egui::Ui) {
    let c = ui.ctx().clone();
    views::fx::window(app, &c)
}

fn settle(app: &mut CantusApp, size: egui::Vec2) {
    shoot_events(
        &ctx(),
        size,
        1.0,
        6,
        None,
        |_, _| Vec::new(),
        |ui| window(app, ui),
    );
}

fn button(p: Pos2, b: PointerButton, pressed: bool) -> Event {
    Event::PointerButton {
        pos: p,
        button: b,
        pressed,
        modifiers: Default::default(),
    }
}

/// The pointer to `at`, a press and a release of `b` there; the window then settles (with
/// `keep`, the settled frame's shapes are kept for `raster::take_shapes`).
fn click_with(app: &mut CantusApp, size: egui::Vec2, at: Pos2, b: PointerButton, keep: bool) {
    shoot_events(
        &ctx(),
        size,
        1.0,
        10,
        None,
        |f, _| match f {
            4 => vec![Event::PointerMoved(at)],
            5 => vec![button(at, b, true)],
            6 => vec![button(at, b, false)],
            _ => Vec::new(),
        },
        |ui| window(app, ui),
    );
    cantus_ui::raster::keep_shapes(keep);
    // The pointer stays where it was: a menu opened by the click is drawn on the last frame.
    shoot_events(
        &ctx(),
        size,
        1.0,
        4,
        None,
        |f, _| {
            if f == 0 {
                vec![Event::PointerMoved(at)]
            } else {
                Vec::new()
            }
        },
        |ui| window(app, ui),
    );
}

fn drag(app: &mut CantusApp, size: egui::Vec2, from: Pos2, to: Pos2) {
    let steps = 12;
    let q = 4;
    shoot_events(
        &ctx(),
        size,
        1.0,
        q + steps + 6,
        None,
        |f, _| match f {
            f if f < q => Vec::new(),
            f if f == q => vec![Event::PointerMoved(from)],
            f if f == q + 1 => vec![button(from, PointerButton::Primary, true)],
            f if f < q + steps + 2 => {
                let t = (f - q - 1) as f32 / steps as f32;
                vec![Event::PointerMoved(from + (to - from) * t)]
            }
            f if f == q + steps + 2 => vec![button(to, PointerButton::Primary, false)],
            _ => Vec::new(),
        },
        |ui| window(app, ui),
    );
    settle(app, size);
}

fn spec(app: &CantusApp, strip: StripId, effect: EffectId) -> EffectSpec {
    app.project().effect(strip, effect).unwrap().spec.clone()
}

fn ids(app: &CantusApp, strip: StripId, effect: EffectId) -> Vec<PedalId> {
    spec(app, strip, effect)
        .pedals()
        .iter()
        .map(|p| p.id)
        .collect()
}

fn pedal_rect(app: &CantusApp, id: PedalId) -> Rect {
    app.fx
        .tabula
        .last_pedals
        .iter()
        .find(|x| x.0 == id)
        .map(|x| x.1)
        .expect("the pedal is on the board")
}

/// Where the last kept frame wrote `word`, the nearest such word to `near`.
fn word_at(word: &str, near: Pos2) -> Pos2 {
    fn walk(s: &egui::Shape, out: &mut Vec<(String, Rect)>) {
        match s {
            egui::Shape::Vec(v) => v.iter().for_each(|x| walk(x, out)),
            egui::Shape::Text(t) => out.push((
                t.galley.text().to_string(),
                t.galley.rect.translate(t.pos.to_vec2()),
            )),
            _ => {}
        }
    }
    let mut words = Vec::new();
    for c in cantus_ui::raster::take_shapes() {
        walk(&c.shape, &mut words);
    }
    cantus_ui::raster::keep_shapes(false);
    words
        .into_iter()
        .filter(|(w, _)| w == word)
        .map(|(_, r)| r.center())
        .min_by(|a, b| a.distance(near).total_cmp(&b.distance(near)))
        .unwrap_or_else(|| panic!("«{word}» is drawn"))
}

/// The pedal's menu, opened by a right-click on it, and its row `word` clicked.
fn menu_row(app: &mut CantusApp, size: egui::Vec2, id: PedalId, word: &str) {
    // The board drawn as it stands now (an undo since the last frame put a pedal back).
    settle(app, size);
    let at = pedal_rect(app, id).center();
    click_with(app, size, at, PointerButton::Secondary, true);
    assert_eq!(
        app.fx.tabula.menu.map(|m| m.0),
        Some(id),
        "a right-click opens the pedal's menu"
    );
    let row = word_at(word, at);
    click_with(app, size, row, PointerButton::Primary, false);
    assert!(
        app.fx.tabula.menu.is_none(),
        "the menu closes on its choice"
    );
}

#[test]
fn a_pedals_cross_takes_it_off_and_one_undo_brings_it_back() {
    let _theme_turn = theme_turn();
    let (mut app, _p, strip, effect, size) = open();
    let before = spec(&app, strip, effect);
    assert_eq!(before.pedals().len(), 4, "the guitar rig");
    let id = before.pedals()[1].id;
    let r = pedal_rect(&app, id);
    // The ✕ shows on the pedal under the pointer, in its top right corner.
    let x = egui::pos2(r.right() - 11.0, r.top() + 11.0);
    click_with(&mut app, size, x, PointerButton::Primary, false);
    assert!(!ids(&app, strip, effect).contains(&id), "the ✕ took it off");
    assert_eq!(ids(&app, strip, effect).len(), 3);
    app.undo();
    assert_eq!(
        spec(&app, strip, effect),
        before,
        "one undo: the board whole"
    );
}

#[test]
fn a_pedal_dragged_off_the_board_is_taken_off() {
    let _theme_turn = theme_turn();
    let (mut app, _p, strip, effect, size) = open();
    let before = spec(&app, strip, effect);
    let id = before.pedals()[2].id;
    let board = app.fx.tabula.last_board.expect("the board is drawn");
    let from = pedal_rect(&app, id).center();
    // Below the board, over the pedal's card: off the board, still in the window.
    let to = egui::pos2(from.x, board.bottom() + 40.0);
    assert!(!board.contains(to) && to.y < size.y);
    drag(&mut app, size, from, to);
    assert_eq!(ids(&app, strip, effect).len(), 3);
    assert!(
        !ids(&app, strip, effect).contains(&id),
        "dropped off: taken off"
    );
    app.undo();
    assert_eq!(
        spec(&app, strip, effect),
        before,
        "one undo: the board whole"
    );
    // A drop on the board still only moves it.
    let to = egui::pos2(board.left() + 30.0, from.y);
    drag(&mut app, size, from, to);
    assert_eq!(ids(&app, strip, effect).len(), 4, "moved, not taken off");
}

#[test]
fn a_pedals_menu_removes_duplicates_bypasses_and_splits_each_in_one_step() {
    let _theme_turn = theme_turn();
    let (mut app, _p, strip, effect, size) = open();
    let before = spec(&app, strip, effect);
    let id = before.pedals()[1].id;

    menu_row(&mut app, size, id, "Remove");
    assert!(!ids(&app, strip, effect).contains(&id), "Remove");
    app.undo();
    assert_eq!(spec(&app, strip, effect), before);

    menu_row(&mut app, size, id, "Duplicate");
    let after = spec(&app, strip, effect);
    assert_eq!(after.pedals().len(), 5, "Duplicate");
    let copy = &after.pedals()[2];
    assert_ne!(copy.id, id);
    assert_eq!(
        copy.spec,
        before.pedals()[1].spec,
        "the copy holds its values"
    );
    app.undo();
    assert_eq!(spec(&app, strip, effect), before);

    menu_row(&mut app, size, id, "Bypass");
    assert!(!spec(&app, strip, effect).pedals()[1].on, "Bypass");
    app.undo();
    assert_eq!(spec(&app, strip, effect), before);

    menu_row(&mut app, size, id, "Split: onto path A");
    assert_eq!(
        spec(&app, strip, effect).pedals()[1].path,
        Path::A,
        "onto a lane"
    );
    app.undo();
    assert_eq!(spec(&app, strip, effect), before);
}

#[test]
fn fragors_circuits_stand_on_the_guitar_shelf() {
    use cantus_ui::picker_catalog::Category;
    let shelves = views::fx::tabula::shelves();
    let guitar = shelves
        .iter()
        .find(|(c, _)| *c == Category::Guitar)
        .map(|(_, k)| k.clone())
        .expect("a guitar shelf");
    for k in [
        EffectKind::FragorOverdrive,
        EffectKind::FragorOpAmp,
        EffectKind::FragorSilicon,
        EffectKind::FragorFuzz,
        EffectKind::FragorMuff,
    ] {
        assert!(guitar.contains(&k), "{k:?} on the guitar shelf");
    }
    assert!(guitar.contains(&EffectKind::Amp), "beside Arca");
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
