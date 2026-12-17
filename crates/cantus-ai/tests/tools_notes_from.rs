//! r50:notes — a track that takes another's notes through the MCP tools (ADR 0191): set, read
//! back, let go, and refused where it can give nothing or would never end.

mod support;

use serde_json::json;
use support::*;

#[test]
fn a_track_takes_anothers_notes_and_an_audio_track_has_none_to_give() {
    let mut h = host();
    let add = |h: &mut _, kind: &str, name: &str| {
        let t = edit_ok(h, "add_track", json!({"kind": kind, "name": name}));
        id(&t, "track_id")
    };
    let chords = add(&mut h, "firmus", "Chords");
    let strings = add(&mut h, "firmus", "Strings");
    edit_ok(
        &mut h,
        "set_track",
        json!({"track_id": strings, "notes_from_track_id": chords,
               "notes_from_tap": "written", "notes_from_transpose": 12}),
    );
    let t = h
        .bus
        .project()
        .track(cantus_core::TrackId(strings))
        .unwrap();
    let from = t.notes_from.expect("it takes them");
    assert_eq!((from.track.0, from.transpose), (chords, 12));
    // Round in a circle.
    edit_err(
        &mut h,
        "set_track",
        json!({"track_id": chords, "notes_from_track_id": strings}),
    );
    // From a track of audio: it has no notes (it was accepted, and the layer was silent).
    let mut voice = h.bus.new_track("Voice");
    voice.input = Some(cantus_core::TrackInput::mono(0));
    let vocals = voice.id.0;
    let insert = cantus_core::Command::InsertTrack {
        index: 2,
        track: Box::new(voice),
    };
    h.bus.execute(insert, cantus_core::Origin::User).unwrap();
    let e = edit_err(
        &mut h,
        "set_track",
        json!({"track_id": strings, "notes_from_track_id": vocals}),
    );
    assert!(format!("{e:?}").contains("audio"), "{e:?}");
    edit_ok(
        &mut h,
        "set_track",
        json!({"track_id": strings, "notes_from_track_id": null}),
    );
    let t = h
        .bus
        .project()
        .track(cantus_core::TrackId(strings))
        .unwrap();
    assert_eq!(t.notes_from, None);
}
