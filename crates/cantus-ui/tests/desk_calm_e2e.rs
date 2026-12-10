//! Round 48, `desk` (ADR 0184), through `CantusApp::assemble`: the calm knob is what the
//! mixer draws and the plain mini one what the rack draws, until the user chooses another
//! finish or a high-contrast theme; *Track colour* is 10 %, kept across a restart.

mod paths_rig;

use cantus_ui::app::CentralView;
use cantus_ui::kit::appearance::Mode;
use cantus_ui::kit::desk_tokens::{self, TrackColour};
use cantus_ui::kit::inspect;
use cantus_ui::kit::knob_slate::{KnobChoice, KnobFinish, LightLine};
use cantus_ui::views::mixer::{control_rect, Control};
use cantus_ui::views::owner_look;
use cantus_ui::views::workspace::Pane;
use paths_rig::*;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The knobs' choice is the process's: one test at a time.
fn serial() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    ONE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// How many knobs of the part `part` the view drew last.
fn drawn(r: &mut Rig, part: &str) -> usize {
    r.idle(3);
    inspect::items(&r.ctx)
        .iter()
        .filter(|i| i.part == part)
        .count()
}

fn mixer(r: &mut Rig) {
    r.app.workspace.reveal(Pane::Mixer);
    r.idle(3);
}

fn rack(r: &mut Rig) {
    r.app.show_central(CentralView::ChannelRack);
    r.idle(3);
}

fn finish(r: &mut Rig, finish: KnobFinish) {
    let mut next = r.app.settings.look.clone();
    for dark in [false, true] {
        next.set_knobs(
            dark,
            KnobChoice {
                finish,
                line: LightLine::None,
            },
        );
    }
    owner_look::set(&mut r.app, next);
}

#[test]
fn the_mixer_and_the_rack_draw_the_calm_knobs_until_the_user_says_otherwise() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = Rig::in_dir(tmp.path(), Some(cantus_ui::welcome_project()));
    r.idle(4);
    inspect::set_enabled(&r.ctx, true);
    for mode in [Mode::Dark, Mode::Light] {
        r.app.appearance.mode = mode;
        r.app.apply_appearance();
        mixer(&mut r);
        assert!(drawn(&mut r, "knob_calm") > 0, "{mode:?}: the mixer's");
        assert_eq!(drawn(&mut r, "knob_desk"), 0, "{mode:?}: no sphere");
        rack(&mut r);
        assert!(drawn(&mut r, "knob_mini_calm") > 0, "{mode:?}: the rack's");
    }
    // Glow: both as they were.
    finish(&mut r, KnobFinish::Glow);
    assert_eq!(drawn(&mut r, "knob_mini_calm"), 0, "the rack follows");
    mixer(&mut r);
    assert_eq!(drawn(&mut r, "knob_calm"), 0);
    assert!(drawn(&mut r, "knob_desk") > 0, "the sphere again");
    // Calma, and a high-contrast theme: its classic knob.
    finish(&mut r, KnobFinish::Calm);
    assert!(drawn(&mut r, "knob_calm") > 0);
    r.app.appearance.mode = Mode::Dark;
    r.app
        .appearance
        .assign(Mode::Dark, "preset:contrast".to_string());
    r.app.apply_appearance();
    assert_eq!(drawn(&mut r, "knob_calm"), 0, "high contrast keeps its own");
    rack(&mut r);
    assert_eq!(drawn(&mut r, "knob_mini_calm"), 0);
}

/// Held and dragged, the pan knob says its value in a pill over its plate, and the pan moves.
#[test]
fn a_dragged_pan_knob_says_its_value_over_its_plate() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = Rig::in_dir(tmp.path(), Some(cantus_ui::welcome_project()));
    r.idle(4);
    finish(&mut r, KnobFinish::Calm);
    mixer(&mut r);
    let s = r.app.project().tracks[0].strip.expect("a strip");
    let at = control_rect(&r.ctx, Some(s), Control::Pan)
        .expect("the pan knob")
        .center();
    let button = |pressed: bool, pos: egui::Pos2| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: NONE,
    };
    r.hover(at);
    r.frame(vec![button(true, at)]);
    for i in 1..=8 {
        r.pointer = at - egui::vec2(0.0, 5.0 * i as f32);
        r.idle(1);
    }
    r.idle(1);
    let pan = r.app.project().strip(s).expect("it").pan;
    assert!(pan > 0.05, "dragged up, to the right: {pan}");
    let want = format!("{}{:.0}", cantus_ui::i18n::side_right(), pan * 100.0);
    let over = r.texts.iter().any(|t| {
        t.text.trim() == want && (t.rect.center().x - at.x).abs() < 4.0 && t.rect.bottom() < at.y
    });
    assert!(over, "“{want}” over the knob");
    let end = r.pointer;
    r.frame(vec![button(false, end)]);
    r.idle(3);
    assert!(
        !r.texts
            .iter()
            .any(|t| t.text.trim() == want && (t.rect.center().x - at.x).abs() < 4.0),
        "gone when let go"
    );
}

#[test]
fn track_colour_is_ten_per_cent_until_chosen_and_kept_across_a_restart() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = Rig::in_dir(tmp.path(), Some(cantus_ui::welcome_project()));
    r.idle(4);
    assert_eq!(desk_tokens::track_colour(), TrackColour::Soft);
    let mut next = r.app.settings.look.clone();
    next.desk.track_colour = TrackColour::Strong;
    owner_look::set(&mut r.app, next);
    assert_eq!(desk_tokens::track_colour(), TrackColour::Strong);
    r.close_window();
    drop(r);
    desk_tokens::set_track_colour(TrackColour::Soft);
    let mut r = Rig::in_dir(tmp.path(), Some(cantus_ui::welcome_project()));
    r.idle(2);
    assert_eq!(r.app.settings.look.desk.track_colour, TrackColour::Strong);
    assert_eq!(
        desk_tokens::track_colour(),
        TrackColour::Strong,
        "the painters read it at start"
    );
}
