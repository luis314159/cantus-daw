//! r47:drummer (ADR 0183) — the drummer's MCP tools: a kit's feel read and set by row and
//! its hi-hat map, note repeat writing real notes to the tick, and the four rudiments set
//! and read back as techniques; each mutating call one undo step that gives back the
//! project exactly (`support::edit`).

mod support;

use cantus_ai::ToolError;
use cantus_core::drumfeel::{HatCc, SwingGrid};
use cantus_core::TrackId;
use serde_json::json;
use support::*;

fn kit(h: &mut cantus_ai::bridge::BareHost, kind: &str) -> u64 {
    let t = edit_ok(h, "add_track", json!({"kind": kind, "name": "Kit"}));
    id(&t, "track_id")
}

#[test]
fn a_rows_feel_is_set_by_name_merged_and_read_back() {
    let mut h = host();
    let track = kit(&mut h, "tympanum");
    let empty =
        read_ok(&mut h, "get_play_profile", json!({"track_id": track}))["drum_feel"].clone();
    assert_eq!(empty["rows"], json!([]));
    assert_eq!(
        empty["hat"]["own"], true,
        "Tympanum hears its own controller"
    );
    assert_eq!(empty["hat"]["cc"], 4);
    assert_eq!(empty["limits"]["swing"], json!([50, 75]));
    edit_ok(
        &mut h,
        "set_drum_feel",
        json!({"track_id": track, "rows": [
            {"key": "closed_hat", "swing": 62, "grid": "1/8"},
            {"key": 38, "timing_ms": 6, "level_pct": 10, "seed": 3}
        ]}),
    );
    // A second call changes one field of one row; the rest stays.
    edit_ok(
        &mut h,
        "set_drum_feel",
        json!({"track_id": track, "rows": [{"key": 42, "swing": 58}]}),
    );
    let p = h.bus.project();
    let f = cantus_core::drumfeel::feel_of(p, TrackId(track)).unwrap();
    let hat = f.row(42).unwrap();
    assert_eq!((hat.swing, hat.grid), (58, SwingGrid::Eighths));
    assert_eq!(
        f.row(38).map(|r| (r.timing_ms, r.level_pct, r.seed)),
        Some((6, 10, 3))
    );
    let read = read_ok(&mut h, "get_play_profile", json!({"track_id": track}))["drum_feel"].clone();
    let rows = read["rows"].as_array().unwrap();
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["key"], 38, "sorted by key");
    assert_eq!(rows[1]["grid"], "1/8");
    assert!(rows[1]["name"].as_str().is_some_and(|n| !n.is_empty()));
    // Back to its defaults, a row goes; with none left the feel goes.
    edit_ok(
        &mut h,
        "set_drum_feel",
        json!({"track_id": track, "rows": [{"key": 42, "swing": 50}, {"key": 38, "timing_ms": 0, "level_pct": 0}]}),
    );
    assert!(h.bus.project().drum_feel.is_empty());
}

/// r48:kits — a row muted or soloed through the tool is the grid's own M or S (ADR 0189).
#[test]
fn a_row_is_muted_and_soloed_and_read_back() {
    let mut h = host();
    let track = kit(&mut h, "tympanum");
    edit_ok(
        &mut h,
        "set_drum_feel",
        json!({"track_id": track, "rows": [
            {"key": 38, "mute": true},
            {"key": 42, "solo": true}
        ]}),
    );
    let p = h.bus.project();
    let state = |k| cantus_core::drumfeel::row_state(p, TrackId(track), &[k]);
    assert!(state(38).muted && state(38).silent);
    assert!(state(42).soloed && !state(42).silent);
    assert!(state(36).silent, "a solo keeps the others out");
    let read = read_ok(&mut h, "get_play_profile", json!({"track_id": track}))["drum_feel"].clone();
    assert_eq!(read["rows"][0]["mute"], true);
    assert_eq!(read["rows"][1]["solo"], true);
    edit_ok(
        &mut h,
        "set_drum_feel",
        json!({"track_id": track, "rows": [
            {"key": 38, "mute": false},
            {"key": 42, "solo": false}
        ]}),
    );
    assert!(h.bus.project().drum_feel.is_empty());
}

#[test]
fn a_feel_out_of_range_or_an_unknown_pad_is_refused_whole() {
    let mut h = host();
    let track = kit(&mut h, "tympanum");
    for (args, field) in [
        (
            json!({"track_id": track, "rows": [{"key": 42, "swing": 80}]}),
            "swing",
        ),
        (
            json!({"track_id": track, "rows": [{"key": 42, "timing_ms": 41}]}),
            "timing_ms",
        ),
        (
            json!({"track_id": track, "rows": [{"key": 42, "level_pct": 51}]}),
            "level_pct",
        ),
        (
            json!({"track_id": track, "rows": [{"key": "cowbell bell"}]}),
            "key",
        ),
        (
            json!({"track_id": track, "rows": [{"key": 42, "grid": "1/4"}]}),
            "grid",
        ),
        (
            json!({"track_id": track, "hat": {"cc": 120, "closed": 0, "open": 127}}),
            "cc",
        ),
        (json!({"track_id": track}), "rows"),
    ] {
        match edit_err(&mut h, "set_drum_feel", args.clone()) {
            ToolError::BadArgument { name, .. } => assert!(name.contains(field), "{args}: {name}"),
            e => panic!("{args}: {e:?}"),
        }
    }
}

#[test]
fn a_hosted_kits_hi_hat_map_is_set_and_taken_away() {
    let mut h = host();
    let track = kit(&mut h, "exemplar");
    assert_eq!(
        read_ok(&mut h, "get_play_profile", json!({"track_id": track}))["drum_feel"]["hat"],
        json!(null),
        "no map: CC 4 as drawn"
    );
    edit_ok(
        &mut h,
        "set_drum_feel",
        json!({"track_id": track, "hat": {"cc": 4, "closed": 127, "open": 0}}),
    );
    let f = cantus_core::drumfeel::feel_of(h.bus.project(), TrackId(track)).unwrap();
    assert_eq!(
        f.hat,
        Some(HatCc {
            cc: 4,
            closed: 127,
            open: 0
        })
    );
    let read = read_ok(&mut h, "get_play_profile", json!({"track_id": track}))["drum_feel"].clone();
    assert_eq!(
        read["hat"],
        json!({"cc": 4, "closed": 127, "open": 0, "own": false})
    );
    edit_ok(
        &mut h,
        "set_drum_feel",
        json!({"track_id": track, "hat": null}),
    );
    assert!(h.bus.project().drum_feel.is_empty());
}

#[test]
fn note_repeat_writes_real_notes_on_the_rate_to_the_tick() {
    let mut h = host();
    let track = kit(&mut h, "tympanum");
    // A beat of sixteenths from beat 1, ramping 60 → 120, each stroke half its step.
    let r = edit_ok(
        &mut h,
        "repeat_notes",
        json!({"track_id": track, "pad": "snare", "from": 1, "to": 2, "rate": 4, "ramp": {"from": 60, "to": 120}}),
    );
    let clip = id(&r, "clip_id");
    assert_eq!(r["note_ids"].as_array().unwrap().len(), 4);
    let p = h.bus.project();
    let c = p
        .tracks
        .iter()
        .flat_map(|t| &t.clips)
        .find(|c| c.id.0 == clip)
        .unwrap();
    let at = |n: &cantus_core::Note| c.start - c.offset + n.start;
    let got: Vec<(i64, i64, u8, u8)> = c
        .notes
        .iter()
        .map(|n| (at(n).0, n.length.0, n.pitch, n.velocity))
        .collect();
    assert_eq!(
        got,
        [
            (960, 120, 38, 60),
            (1200, 120, 38, 80),
            (1440, 120, 38, 100),
            (1680, 120, 38, 120)
        ]
    );
    // Triplets of eighths into the same clip, at one velocity, a full gate.
    edit_ok(
        &mut h,
        "repeat_notes",
        json!({"track_id": track, "pad": 42, "from": 2, "to": 3, "rate": 3, "gate_pct": 100, "velocity": 90, "clip_id": clip}),
    );
    let p = h.bus.project();
    let c = p.tracks[0].clips.iter().find(|c| c.id.0 == clip).unwrap();
    let hats: Vec<(i64, i64)> = c
        .notes
        .iter()
        .filter(|n| n.pitch == 42)
        .map(|n| ((c.start - c.offset + n.start).0, n.length.0))
        .collect();
    assert_eq!(hats, [(1920, 320), (2240, 320), (2560, 320)]);
    // A rate it does not offer, an empty stretch, both velocity and ramp: refused.
    for args in [
        json!({"track_id": track, "pad": 38, "from": 0, "to": 1, "rate": 5}),
        json!({"track_id": track, "pad": 38, "from": 1, "to": 1, "rate": 4}),
        json!({"track_id": track, "pad": 38, "from": 0, "to": 1, "rate": 4, "velocity": 90, "ramp": {"from": 1, "to": 2}}),
    ] {
        assert!(matches!(
            edit_err(&mut h, "repeat_notes", args),
            ToolError::BadArgument { .. }
        ));
    }
}

#[test]
fn the_rudiments_are_set_as_techniques_on_a_kit_and_a_named_hosted_kit() {
    let mut h = host();
    let track = kit(&mut h, "tympanum");
    let prof = read_ok(&mut h, "get_play_profile", json!({"track_id": track}));
    let names: Vec<&str> = prof["techniques"]
        .as_array()
        .unwrap()
        .iter()
        .map(|t| t["name"].as_str().unwrap())
        .collect();
    for r in ["flam", "drag", "ruff", "roll"] {
        assert!(names.contains(&r), "{r} in {names:?}");
    }
    let n = edit_ok(
        &mut h,
        "add_notes",
        json!({"track_id": track, "notes": [
            {"start": 0, "length": 0.25, "pitch": 38},
            {"start": 1, "length": 0.25, "pitch": 38},
            {"start": 2, "length": 1, "pitch": 38}
        ]}),
    );
    let clip = id(&n, "clip_id");
    let ids: Vec<u64> = n["note_ids"]
        .as_array()
        .unwrap()
        .iter()
        .map(|v| v.as_u64().unwrap())
        .collect();
    edit_ok(
        &mut h,
        "set_note_techniques",
        json!({"clip_id": clip, "notes": [
            {"note_id": ids[0], "tech": ["flam"]},
            {"note_id": ids[1], "tech": ["drag"]},
            {"note_id": ids[2], "tech": ["roll"]}
        ]}),
    );
    let back = read_ok(&mut h, "get_note_techniques", json!({"clip_id": clip}));
    let words: Vec<String> = back["notes"]
        .as_array()
        .unwrap()
        .iter()
        .map(|n| n["tech"].to_string())
        .collect();
    assert_eq!(words, [r#"["flam"]"#, r#"["drag"]"#, r#"["roll"]"#]);

    // A hosted (here a sampler) track the user named as a kit offers them too; unnamed,
    // it does not.
    let other = kit(&mut h, "exemplar");
    let n = edit_ok(
        &mut h,
        "add_notes",
        json!({"track_id": other, "notes": [{"start": 0, "length": 0.25, "pitch": 38}]}),
    );
    let (clip, note) = (id(&n, "clip_id"), n["note_ids"][0].as_u64().unwrap());
    let flam = json!({"clip_id": clip, "notes": [{"note_id": note, "tech": ["flam"]}]});
    assert!(matches!(
        edit_err(&mut h, "set_note_techniques", flam.clone()),
        ToolError::BadArgument { .. }
    ));
    let mut p = h.bus.project().clone();
    p.tracks
        .iter_mut()
        .find(|t| t.id.0 == other)
        .unwrap()
        .score
        .drum_names
        .push(cantus_core::notation::DrumName {
            key: 38,
            name: "Snare".into(),
        });
    h.bus = cantus_core::CommandBus::new(p);
    edit_ok(&mut h, "set_note_techniques", flam);
}

/// r48:motor — a Pulsus pad's own mute is its row's M here too: read, and undone by
/// `mute: false`.
#[test]
fn a_pad_muted_on_its_face_is_read_and_unmuted() {
    use cantus_core::drumfeel::{mute_row, row_state};
    let mut h = host();
    let track = kit(&mut h, "pulsus");
    let t = TrackId(track);
    let on_face = mute_row(h.bus.project(), t, &[38], true).unwrap();
    h.bus.execute(on_face, cantus_core::Origin::User).unwrap();
    assert!(h.bus.project().drum_feel.is_empty(), "the pad's own");
    let rows = |h: &mut cantus_ai::bridge::BareHost| {
        read_ok(h, "get_play_profile", json!({"track_id": track}))["drum_feel"]["rows"].clone()
    };
    let read = rows(&mut h);
    let snare = read.as_array().unwrap().iter().find(|r| r["key"] == 38);
    let snare = snare.unwrap_or_else(|| panic!("the pad's row: {read}"));
    assert_eq!(snare["mute"], true);
    let set = |h: &mut cantus_ai::bridge::BareHost, row| {
        edit_ok(
            h,
            "set_drum_feel",
            json!({"track_id": track, "rows": [row]}),
        )
    };
    set(&mut h, json!({"key": 38, "mute": false}));
    assert_eq!(row_state(h.bus.project(), t, &[38]), Default::default());
    assert_eq!(rows(&mut h), json!([]));
    // Muted here, it is the pad's: one state, the rack's lamp and the grid's M.
    set(&mut h, json!({"key": 38, "mute": true, "swing": 60}));
    assert!(row_state(h.bus.project(), t, &[38]).muted);
    let f = cantus_core::drumfeel::feel_of(h.bus.project(), t).unwrap();
    assert!(f.row(38).is_some_and(|r| !r.mute && r.swing == 60));
    assert_eq!(rows(&mut h)[0]["mute"], true);
    // A field not given leaves it.
    set(&mut h, json!({"key": 38, "swing": 50}));
    assert!(row_state(h.bus.project(), t, &[38]).muted);
}
