//! r47:inserts — `set_strip`'s `output` on a strip that plays straight into an interface
//! output (ADR 0181 §7; review: the tool said it routed the strip while it kept playing on
//! outputs 3-4). The route given is the one the strip plays, one undo step back to the device.

mod support;

use cantus_ai::bridge::BareHost;
use cantus_core::{Command, DeviceOut, Origin, StripId};
use serde_json::json;
use support::*;

#[test]
fn set_strip_output_takes_a_strip_off_its_device_output() {
    let mut h = host();
    let ids: Vec<u64> = h.bus.project().strips.iter().map(|s| s.id.0).collect();
    let (strip, bus) = (ids[0], ids[4]);
    for (to, want) in [(json!(bus), Some(StripId(bus))), (json!("master"), None)] {
        h.bus
            .execute(
                Command::SetStripDeviceOut {
                    id: StripId(strip),
                    out: Some(DeviceOut::stereo(2)),
                },
                Origin::User,
            )
            .unwrap();
        // `edit_ok` checks that one undo gives the project back — on the device — and one
        // redo the route again.
        edit_ok(
            &mut h,
            "set_strip",
            json!({"strip_id": strip, "output": to}),
        );
        let s = h.bus.project().strip(StripId(strip)).unwrap();
        assert_eq!((s.output, s.device_out), (want, None), "{to}");
    }
}

/// r47 integration (inserts.md's gap): `get_mixer` says where a strip on a device output
/// plays — its channels, as `get_strip_outputs` writes them — not "master".
#[test]
fn get_mixer_reports_a_strips_device_output() {
    let mut h = host();
    let strip = h.bus.project().strips[0].id;
    let seen = |h: &mut BareHost| {
        let m = read_ok(h, "get_mixer", json!({}));
        m["strips"]
            .as_array()
            .unwrap()
            .iter()
            .find(|s| s["id"] == json!(strip.0))
            .unwrap()["output"]
            .clone()
    };
    assert_eq!(seen(&mut h), json!("master"));
    for (out, want) in [
        (DeviceOut::stereo(2), json!({"device": "3-4"})),
        (DeviceOut::mono(4), json!({"device": "5"})),
    ] {
        h.bus
            .execute(
                Command::SetStripDeviceOut {
                    id: strip,
                    out: Some(out),
                },
                Origin::User,
            )
            .unwrap();
        assert_eq!(seen(&mut h), want);
    }
}
