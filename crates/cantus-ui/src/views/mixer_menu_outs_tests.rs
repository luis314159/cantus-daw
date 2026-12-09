//! r47:inserts — the mixer's right-click *Output* submenu and its routes against a strip on a
//! device output (ADR 0181 §7; review: the submenu showed *Master* ticked, choosing it did
//! nothing, choosing a strip stored the route while the strip kept playing on 3-4). The
//! submenu lists the panel's rows — the device's outputs with the current one ticked — and
//! every choice is the route the strip plays, one undo step, undone to the device again.

use super::*;
use cantus_core::{DeviceOut, Project};

fn app() -> (CantusApp, Vec<StripId>) {
    crate::i18n::default_thread_locale(crate::i18n::Locale::En);
    let p = Project::new("Outs");
    let ids = p.strips.iter().map(|s| s.id).collect();
    let mut engine = cantus_engine::EngineHandle::dummy();
    engine.set_fake_outputs(8, &[]);
    (CantusApp::from_parts(Some(p), engine, false), ids)
}

fn entries_of(v: &MixerView, app: &CantusApp, s: StripId) -> Vec<Entry> {
    let mut e = Vec::new();
    sub_entries(v, app, Sub::Output(s), &mut e);
    e
}

fn ticked(e: &[Entry]) -> Vec<String> {
    e.iter()
        .filter(|x| x.check == radio(true))
        .map(|x| match &x.label {
            Label::Key(k) => k.to_string(),
            Label::Own(s) => s.clone(),
        })
        .collect()
}

fn to_device(app: &mut CantusApp, s: StripId, d: DeviceOut) {
    let mut v = MixerView::default();
    apply(&mut v, app, Act::DeviceOut(s, d));
    app.end_gesture();
}

#[test]
fn the_output_submenu_lists_the_interfaces_outputs_and_ticks_the_one_played() {
    let (mut app, s) = app();
    let v = MixerView::default();
    let e = entries_of(&v, &app, s[0]);
    assert_eq!(ticked(&e), vec!["mixer.master".to_string()]);
    let devices: Vec<DeviceOut> = e
        .iter()
        .filter_map(|x| match x.then {
            Then::Act(Act::DeviceOut(_, d)) => Some(d),
            _ => None,
        })
        .collect();
    assert_eq!(devices.len(), 4 + 8, "four pairs and eight channels");
    // A handle without a stream names itself «none»: the bands say *Interface*.
    let bands: Vec<&str> = e
        .iter()
        .filter_map(|x| match (&x.kind, &x.label) {
            (Kind::Band, Label::Own(b)) => Some(b.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(bands, ["Interface · stereo", "Interface · mono"]);
    to_device(&mut app, s[0], DeviceOut::stereo(2));
    let e = entries_of(&v, &app, s[0]);
    assert_eq!(
        ticked(&e),
        vec!["Out 3-4".to_string()],
        "the device output, not Master"
    );
    // Another strip sees 3-4 taken by the first.
    let e = entries_of(&v, &app, s[1]);
    let taken = e
        .iter()
        .find(|x| matches!(x.then, Then::Act(Act::DeviceOut(_, d)) if d == DeviceOut::stereo(2)))
        .unwrap();
    assert!(taken.taken && taken.shortcut.is_some());
}

#[test]
fn every_route_from_the_menus_leaves_the_device_output_in_one_undo_step() {
    let (mut app, s) = app();
    let mut v = MixerView::default();
    let d = DeviceOut::stereo(2);
    for act in [
        Act::Output(s[0], None),
        Act::Output(s[0], Some(s[3])),
        // The strip menu's *Route to this strip only* and *Route to the master*.
        Act::Output(s[0], Some(s[4])),
    ] {
        to_device(&mut app, s[0], d);
        let before = app.project().clone();
        let want = match act {
            Act::Output(_, o) => o,
            _ => unreachable!(),
        };
        apply(&mut v, &mut app, act);
        app.end_gesture();
        let st = app.project().strip(s[0]).unwrap();
        assert_eq!((st.output, st.device_out), (want, None), "{want:?}");
        assert!(app.bus.undo().is_some(), "one step");
        assert!(app.project() == &before, "undone: on the device again");
        assert!(app.bus.redo().is_some());
    }
    // The strip menu's checks: on the device, neither *only to* nor *to the master*.
    to_device(&mut app, s[0], d);
    app.select_strip(s[0]);
    let e = entries(&v, &app, Menu::Arrow(s[3]));
    for key in ["mixer.menu.route_only", "mixer.menu.route_master"] {
        let x = e
            .iter()
            .find(|x| matches!(x.label, Label::Key(k) if k == key))
            .expect(key);
        assert_ne!(x.check, radio(true), "{key}");
    }
}

#[test]
fn the_desks_gesture_and_the_cable_plan_route_a_strip_off_the_device() {
    use crate::routing_actions::{Gesture, Outcome};
    let (mut app, s) = app();
    let d = DeviceOut::stereo(4);
    // Ctrl + the gesture onto the master: not "already there".
    to_device(&mut app, s[0], d);
    app.select_strip(s[0]);
    assert_eq!(
        app.route_gesture(s[0], StripId::MASTER, Gesture::Output),
        Outcome::Done
    );
    let st = app.project().strip(s[0]).unwrap();
    assert_eq!((st.output, st.device_out), (None, None));
    // And onto a strip.
    to_device(&mut app, s[0], d);
    assert_eq!(
        app.route_gesture(s[0], s[2], Gesture::Output),
        Outcome::Done
    );
    let st = app.project().strip(s[0]).unwrap();
    assert_eq!((st.output, st.device_out), (Some(s[2]), None));
    assert!(app.bus.undo().is_some());
    assert_eq!(app.project().strip(s[0]).unwrap().device_out, Some(d));
}
