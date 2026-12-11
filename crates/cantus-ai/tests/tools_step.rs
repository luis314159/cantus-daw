//! r48:motor — a note's chance, repeats, pan and fine pitch through the MCP tools (ADR 0188):
//! written, read back as it is written, kept by a read and a replace, refused out of range.

mod support;

use cantus_ai::ToolError;
use cantus_core::note_step::NoteStep;
use serde_json::{json, Value};
use support::*;

#[test]
fn a_notes_step_is_written_read_and_survives_a_replace() {
    let mut h = host();
    let t = edit_ok(
        &mut h,
        "add_track",
        json!({"kind": "pulsus", "name": "Kit"}),
    );
    let track = id(&t, "track_id");
    let n = edit_ok(
        &mut h,
        "add_notes",
        json!({"track_id": track, "notes": [
            {"start": 0, "length": 1, "pitch": 36},
            {"start": 1, "length": 1, "pitch": 38, "chance": 60, "repeat": 3},
            {"start": 2, "length": 1, "pitch": 42, "pan": -40, "fine": 12, "chance": 100}
        ]}),
    );
    let clip = id(&n, "clip_id");
    let read = read_ok(&mut h, "get_clip_notes", json!({"clip_id": clip}));
    let list = read["notes"].as_array().unwrap();
    for k in ["chance", "repeat", "pan", "fine"] {
        assert!(list[0].get(k).is_none(), "an ordinary note says none");
    }
    assert_eq!(
        (&list[1]["chance"], &list[1]["repeat"]),
        (&json!(60), &json!(3))
    );
    assert!(list[2].get("chance").is_none());
    let back: Vec<Value> = list
        .iter()
        .map(|n| {
            let mut w = json!({
                "start": n["start"]["beats"],
                "length": n["length_beats"],
                "pitch": n["pitch"],
                "velocity": n["velocity"],
            });
            for k in ["chance", "repeat", "pan", "fine"] {
                if let Some(v) = n.get(k) {
                    w[k] = v.clone();
                }
            }
            w
        })
        .collect();
    edit_ok(
        &mut h,
        "replace_notes",
        json!({"clip_id": clip, "notes": back}),
    );
    let p = h.bus.project();
    let steps: Vec<_> = p
        .tracks
        .iter()
        .flat_map(|t| t.clips.iter())
        .flat_map(|c| c.notes.iter())
        .map(|n| n.step)
        .collect();
    let step = |chance, repeat, pan, fine| {
        Some(NoteStep {
            chance,
            repeat,
            pan,
            fine,
        })
    };
    assert_eq!(steps, vec![None, step(60, 3, 0, 0), step(100, 1, -40, 12)]);
    for bad in [
        json!({"chance": 101}),
        json!({"repeat": 0}),
        json!({"pan": 1.5}),
    ] {
        let mut note = json!({"start": 4, "length": 1, "pitch": 60});
        for (k, v) in bad.as_object().unwrap() {
            note[k] = v.clone();
        }
        match edit_err(
            &mut h,
            "add_notes",
            json!({"track_id": track, "notes": [note]}),
        ) {
            ToolError::BadArgument { .. } => {}
            e => panic!("{e:?}"),
        }
    }
}
