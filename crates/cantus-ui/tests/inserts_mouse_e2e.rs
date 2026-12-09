//! r47:inserts — an 11th and a 12th insert added by mouse, heard, and undone (ADR 0181 §4,
//! §6): on a strip whose chain already holds ten, the insert panel's empty slot is clicked,
//! the device picker opens, Libra is typed and its tile double-clicked — twice. The real
//! engine (`EngineHandle::manual`, the processor run by hand) plays the strip through both:
//! muting either one silences the strip, so each is in the signal path. Ctrl+Z takes back
//! the mutes and the two inserts, one step each, and the strip sounds through ten again.
//!
//! Through `CantusApp::assemble` (`paths_rig`), the panel's look as the owner chose it
//! (*Grow*: the inserts and one empty slot).

mod paths_rig;

use cantus_core::{Command, EffectKind, StripId};
use cantus_engine::Processor;
use cantus_ui::app::CentralView;
use cantus_ui::views::mixer_inserts;
use egui::{Key, Modifiers, Vec2};
use paths_rig::*;

fn chain_len(r: &Rig, s: StripId) -> usize {
    r.app.project().effects_of(s).map_or(0, |e| e.len())
}

/// The output's energy over `blocks` blocks of 800 frames.
fn energy(r: &mut Rig, proc_: &mut Processor, blocks: usize) -> f64 {
    let mut out = vec![0f32; 800 * 2];
    let mut e = 0.0f64;
    for i in 0..blocks {
        if i % 8 == 0 {
            r.idle(1);
        }
        proc_.process(&mut out, 2);
        e += out
            .iter()
            .map(|x| f64::from(*x) * f64::from(*x))
            .sum::<f64>();
    }
    e
}

/// The insert panel's empty slot clicked, Libra typed into the picker and its tile
/// double-clicked: the chain grows by one.
fn add_libra_by_mouse(r: &mut Rig, s: StripId) {
    let n = chain_len(r, s);
    r.idle(3);
    let slot = mixer_inserts::slot_rect(n).expect("the panel's empty slot is drawn");
    r.click(slot.center());
    r.idle(3);
    assert!(r.app.picker.is_some(), "the empty slot opens the picker");
    r.type_text("Libra");
    r.idle(4);
    // The one tile the search leaves, in the grid (left of the details, which name it too).
    let grid = egui::Rect::from_min_max(egui::pos2(480.0, 140.0), egui::pos2(1320.0, 900.0));
    let tile = r.must_in("Libra", grid);
    r.double_click(tile.center());
    r.idle(4);
    assert_eq!(
        chain_len(r, s),
        n + 1,
        "the picked unit lands at the chain's end"
    );
    let last = r
        .app
        .project()
        .effects_of(s)
        .and_then(|e| e.last())
        .unwrap();
    assert_eq!(last.spec.kind, EffectKind::Utility);
}

fn set_mute(r: &mut Rig, s: StripId, i: usize, on: bool) {
    let effect = r.app.project().effects_of(s).unwrap()[i].id;
    r.app.exec(Command::SetEffectParam {
        strip: s,
        effect,
        key: "mute".into(),
        value: if on { 1.0 } else { 0.0 },
    });
    r.app.end_gesture();
}

#[test]
fn an_eleventh_and_a_twelfth_insert_are_added_by_mouse_heard_and_undone() {
    let (mut r, mut proc_) = Rig::with_engine(cantus_ui::welcome_project());
    r.screen = Some(Physical::maximised(Vec2::new(1920.0, 1080.0), 1.0));
    let p = r.app.project();
    let first = p.tracks[0].id;
    let s = p.tracks[0].strip.expect("the first track has a strip");
    let others: Vec<_> = p.tracks.iter().skip(1).map(|t| t.id).collect();
    // Only the first track sounds; its strip holds ten inserts (equalisers at rest).
    for id in others {
        r.app.exec(Command::SetTrackMute { id, muted: true });
    }
    while chain_len(&r, s) < 10 {
        let slot = r.app.new_insert(EffectKind::Eq);
        let index = chain_len(&r, s);
        r.app.exec(Command::InsertEffect {
            strip: s,
            index,
            slot: Box::new(slot),
        });
    }
    r.app.end_gesture();
    r.app.select_track(first);
    r.app.select_strip(s);
    r.app.show_central(CentralView::Mixer);
    cantus_ui::views::mixer::set_inserts_panel(&mut r.app, true);
    r.idle(4);
    r.app.toggle_play();
    let ten = energy(&mut r, &mut proc_, 120);
    assert!(ten > 1e-3, "the strip sounds through ten inserts: {ten}");

    add_libra_by_mouse(&mut r, s);
    add_libra_by_mouse(&mut r, s);
    assert_eq!(chain_len(&r, s), 12);
    let twelve = energy(&mut r, &mut proc_, 120);
    assert!(twelve > 1e-3, "and through twelve: {twelve}");

    // Each of the two is in the signal path: muting it silences the strip.
    for i in [11, 10] {
        set_mute(&mut r, s, i, true);
        let _ = energy(&mut r, &mut proc_, 8); // past the change's ramp
        let muted = energy(&mut r, &mut proc_, 120);
        assert!(
            muted < twelve * 1e-6,
            "insert {} muted, the strip is silent: {muted} vs {twelve}",
            i + 1
        );
        set_mute(&mut r, s, i, false);
    }

    // Ctrl+Z: the four mute steps, then the twelfth, then the eleventh.
    for _ in 0..4 {
        r.key(Key::Z, Modifiers::COMMAND);
    }
    r.idle(3);
    assert_eq!(chain_len(&r, s), 12, "the mutes undone, the inserts stay");
    r.key(Key::Z, Modifiers::COMMAND);
    r.idle(3);
    assert_eq!(chain_len(&r, s), 11, "the twelfth undone in one step");
    r.key(Key::Z, Modifiers::COMMAND);
    r.idle(3);
    assert_eq!(chain_len(&r, s), 10, "the eleventh undone in one step");
    let back = energy(&mut r, &mut proc_, 120);
    assert!(back > 1e-3, "the strip sounds through ten again: {back}");
}
