//! r47:inserts — a strip on a device output and the routes made the older ways (ADR 0181 §7;
//! review: once `device_out` was set, every path but the output menu's stored an `output`
//! the strip did not play). `SetStripOutput` leaves the device output, its inverse puts it
//! back; the desk's Ctrl gesture onto the master is a change, not "already there"; the
//! plans the desk, the drag and the matrix issue play where they say.

use cantus_core::routing::{plan, RouteKind, RouteRefusal};
use cantus_core::*;

fn project() -> (Project, Vec<StripId>) {
    let p = Project::new("Outs");
    let ids = p.strips.iter().map(|s| s.id).collect();
    (p, ids)
}

fn on_device(p: &mut Project, s: StripId, d: DeviceOut) {
    Command::SetStripDeviceOut {
        id: s,
        out: Some(d),
    }
    .apply(p)
    .unwrap();
}

fn plays(p: &Project, s: StripId) -> (Option<StripId>, Option<DeviceOut>) {
    let st = p.strip(s).unwrap();
    (st.output, st.device_out)
}

#[test]
fn routing_a_strip_leaves_its_device_output_and_undo_puts_it_back() {
    let (mut p, s) = project();
    let d = DeviceOut::stereo(2);
    for output in [None, Some(s[3])] {
        on_device(&mut p, s[0], d);
        let before = p.clone();
        let inverse = Command::SetStripOutput { id: s[0], output }
            .apply(&mut p)
            .unwrap();
        assert_eq!(plays(&p, s[0]), (output, None), "{output:?}");
        // The snapshot plays the route chosen.
        let snap = Snapshot::compile(&p, 0);
        assert_eq!(snap.strips[0].device_out, None);
        assert_eq!(snap.strips[0].output, output.and_then(|o| p.strip_index(o)));
        inverse.apply(&mut p).unwrap();
        assert!(p == before, "the inverse is exact: on the device again");
    }
    // A strip on no device output: the command as it always was.
    let (mut q, s) = project();
    let inverse = Command::SetStripOutput {
        id: s[0],
        output: Some(s[1]),
    }
    .apply(&mut q)
    .unwrap();
    assert!(matches!(
        inverse,
        Command::SetStripOutput { output: None, .. }
    ));
}

#[test]
fn the_gesture_onto_the_master_or_a_strip_is_a_change_from_a_device_output() {
    let (mut p, s) = project();
    on_device(&mut p, s[0], DeviceOut::mono(5));
    assert_eq!(
        p.route_check(s[0], StripId::MASTER, RouteKind::Output),
        Ok(())
    );
    // Even onto the strip its stale `output` names.
    p.strip_mut(s[0]).unwrap().output = Some(s[2]);
    assert_eq!(p.route_check(s[0], s[2], RouteKind::Output), Ok(()));
    let (mut p, s) = project();
    on_device(&mut p, s[0], DeviceOut::mono(5));
    for to in [StripId::MASTER, s[2]] {
        let mut q = p.clone();
        let before = q.clone();
        let cmd = plan::replace_outputs(&q, &[s[0]], to).expect("a change");
        let inverse = cmd.apply(&mut q).unwrap();
        let want = (!to.is_master()).then_some(to);
        assert_eq!(plays(&q, s[0]), (want, None));
        inverse.apply(&mut q).unwrap();
        assert!(q == before);
    }
    // Without a device output, the master is still "already there".
    let (p, s) = project();
    assert_eq!(
        p.route_check(s[0], StripId::MASTER, RouteKind::Output),
        Err(RouteRefusal::AlreadyThere)
    );
}

#[test]
fn a_bus_of_many_strips_routes_each_off_its_device_in_one_step() {
    let (mut p, s) = project();
    on_device(&mut p, s[0], DeviceOut::stereo(2));
    on_device(&mut p, s[1], DeviceOut::stereo(2));
    let before = p.clone();
    let cmd = plan::replace_outputs(&p, &[s[0], s[1], s[2]], s[5]).unwrap();
    let inverse = cmd.apply(&mut p).unwrap();
    for x in &s[..3] {
        assert_eq!(plays(&p, *x), (Some(s[5]), None));
    }
    inverse.apply(&mut p).unwrap();
    assert!(p == before);
}
