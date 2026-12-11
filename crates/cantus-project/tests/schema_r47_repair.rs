//! r47:recorder — round 47's three new fields repaired on load as a command would take them
//! (a hand edit, another tool's file): a recorder's takes (ADR 0182), a kit track's feel
//! (ADR 0183), a strip's device output (ADR 0181). Each case is the newest fixture edited
//! by hand, written and opened again.

use serde_json::{json, Value};
use std::path::{Path, PathBuf};

fn fixture() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(format!("v{}.cantus", cantus_project::SCHEMA_VERSION))
}

fn read() -> Value {
    serde_json::from_str(&std::fs::read_to_string(fixture()).unwrap()).unwrap()
}

/// The edited file, written and loaded (its integrity no longer holds: not checked).
fn load(v: &Value) -> cantus_core::Project {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("edited.cantus");
    std::fs::write(&path, serde_json::to_string_pretty(v).unwrap()).unwrap();
    cantus_project::load(&path, false).unwrap().project
}

/// The master's recorder slot in the JSON.
fn recorder(v: &mut Value) -> &mut Value {
    v["project"]["master"]["effects"]
        .as_array_mut()
        .unwrap()
        .iter_mut()
        .find(|e| e["spec"]["kind"] == "Recorder")
        .expect("the fixture's recorder")
}

fn takes_of(p: &cantus_core::Project) -> cantus_core::fx::strip_rec::Takes {
    p.master
        .effects
        .iter()
        .find(|e| e.spec.kind == cantus_core::EffectKind::Recorder)
        .and_then(|e| e.spec.takes.as_deref().cloned())
        .expect("its takes")
}

#[test]
fn the_fixture_as_written_needs_no_repair() {
    let p = load(&read());
    let t = takes_of(&p);
    assert_eq!(t.list.len(), 2);
    assert!(t.valid().is_ok());
    assert!(!p.drum_feel.is_empty());
    assert!(p.strips.iter().any(|s| s.device_out.is_some()));
}

#[test]
fn takes_on_a_slot_that_is_not_a_recorder_go() {
    let mut v = read();
    let takes = recorder(&mut v)["spec"]["takes"].clone();
    let limiter = &mut v["project"]["master"]["effects"][0];
    assert_ne!(limiter["spec"]["kind"], "Recorder");
    limiter["spec"]["takes"] = takes;
    let p = load(&v);
    assert!(p
        .all_effects()
        .filter(|(_, e)| e.spec.kind != cantus_core::EffectKind::Recorder)
        .all(|(_, e)| e.spec.takes.is_none()));
    assert_eq!(takes_of(&p).list.len(), 2, "the recorder's own stay");
}

#[test]
fn a_take_whose_file_is_not_in_the_pool_goes() {
    let mut v = read();
    recorder(&mut v)["spec"]["takes"]["list"][1]["source"] = json!(987_654_321u64);
    let t = takes_of(&load(&v));
    assert_eq!(t.list.len(), 1);
    assert!(t.valid().is_ok());
}

#[test]
fn an_invalid_take_list_keeps_only_what_a_command_would() {
    let mut v = read();
    let list = &mut recorder(&mut v)["spec"]["takes"];
    // A trim outside its file, an id twice, and `next` behind the ids.
    let mut bad = list["list"][0].clone();
    bad["first"] = json!(10);
    bad["end"] = json!(5);
    bad["id"] = json!(77);
    let twice = list["list"][0].clone();
    list["list"].as_array_mut().unwrap().push(bad);
    list["list"].as_array_mut().unwrap().push(twice);
    list["next"] = json!(0);
    let t = takes_of(&load(&v));
    assert_eq!(
        t.list.len(),
        2,
        "the bad trim and the second of an id dropped"
    );
    assert!(t.valid().is_ok(), "next past every id: {}", t.next);
}

#[test]
fn a_drum_feel_is_repaired_as_set_drum_feel_would_take_it() {
    let mut v = read();
    let feels = v["project"]["drum_feel"]
        .as_array_mut()
        .expect("the fixture's feel");
    let track = feels[0]["track"].clone();
    // Its rows out of order, a key twice, a swing past 75 %, a timing past 40 ms.
    feels[0]["rows"] = json!([
        {"key": 46, "swing": 90},
        {"key": 38, "timing_ms": 200},
        {"key": 38, "swing": 60},
        {"key": 200, "swing": 60}
    ]);
    // The same track again, and a track that is gone.
    feels.push(json!({"track": track, "rows": [{"key": 36, "swing": 66}]}));
    feels.push(json!({"track": 424_242_424u64, "rows": [{"key": 36, "swing": 66}]}));
    let p = load(&v);
    assert_eq!(p.drum_feel.len(), 1, "one feel, its track's first");
    let f = &p.drum_feel[0];
    assert!(f.is_valid(), "{f:?}");
    let keys: Vec<u8> = f.rows.iter().map(|r| r.key).collect();
    assert_eq!(keys, vec![38, 46], "sorted, one per key, none past 127");
    assert_eq!(f.row(46).unwrap().swing, cantus_core::drumfeel::MAX_SWING);
    assert_eq!(
        f.row(38).unwrap().timing_ms,
        cantus_core::drumfeel::MAX_TIMING_MS
    );
    // Clamped, the swing never moves a note back past an earlier one.
    use cantus_core::drumfeel::{swung, SwingGrid};
    let grid = SwingGrid::default();
    let swing = f.row(46).unwrap().swing;
    let at: Vec<i64> = (0..=4 * grid.step())
        .map(|t| swung(cantus_core::Ticks(t), swing, grid).0)
        .collect();
    assert!(
        at.windows(2).all(|w| w[0] <= w[1]),
        "monotonic at {swing} %"
    );
}

/// r48:kits (ADR 0189) — a row that is only muted or soloed is kept with the project; a file
/// from before says nothing of either, and every row sounds.
#[test]
fn a_row_s_mute_and_solo_are_kept_and_an_older_file_has_none() {
    let p = load(&read());
    assert!(p
        .drum_feel
        .iter()
        .all(|f| f.rows.iter().all(|r| !r.mute && !r.solo)));
    let mut v = read();
    v["project"]["drum_feel"][0]["rows"] = json!([
        {"key": 38, "mute": true},
        {"key": 42, "solo": true},
        {"key": 46}
    ]);
    let p = load(&v);
    let f = &p.drum_feel[0];
    let keys: Vec<u8> = f.rows.iter().map(|r| r.key).collect();
    assert_eq!(keys, vec![38, 42], "a row at its defaults goes, these stay");
    assert!(f.row(38).unwrap().mute && f.row(42).unwrap().solo);
    // Written and read again, the same.
    let text = serde_json::to_value(&p.drum_feel).unwrap();
    v["project"]["drum_feel"] = text;
    assert_eq!(load(&v).drum_feel, p.drum_feel);
}

#[test]
fn a_device_output_past_the_range_or_on_a_vca_is_dropped() {
    let mut v = read();
    let strips = v["project"]["strips"].as_array_mut().unwrap();
    let vca = strips
        .iter()
        .position(|s| s["kind"] == "Vca")
        .expect("the fixture's VCA");
    strips[vca]["device_out"] = json!({"first": 0, "stereo": true});
    let with = strips
        .iter()
        .position(|s| !s["device_out"].is_null() && s["kind"] != "Vca")
        .expect("a strip with an output");
    let keep = strips[with]["id"].clone();
    let other = strips
        .iter()
        .position(|s| s["device_out"].is_null() && s["kind"] != "Vca")
        .unwrap();
    let past = strips[other]["id"].clone();
    strips[other]["device_out"] = json!({"first": 4000, "stereo": false});
    let p = load(&v);
    let id = |j: &Value| cantus_core::StripId(j.as_u64().unwrap());
    assert!(p
        .strips
        .iter()
        .filter(|s| p.is_vca(s.id))
        .all(|s| s.device_out.is_none()));
    assert!(
        p.strip(id(&past)).unwrap().device_out.is_none(),
        "past the range"
    );
    assert!(
        p.strip(id(&keep)).unwrap().device_out.is_some(),
        "a good one stays"
    );
}
