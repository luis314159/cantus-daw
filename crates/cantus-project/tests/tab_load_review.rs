//! r45 fix-engine — the roll's first review, A-L3: "tab tuning from a file is unvalidated".
//! A song file whose tablature tuning no command would store (twelve strings, a capo past the
//! neck) loads with that tuning dropped — the load's repair of score settings (ADR 0075)
//! already covers it — so no fingering ever meets it.

#[test]
fn a_hand_edited_tuning_past_the_limits_is_dropped_on_load() {
    let mut p = cantus_core::Project::new("tab");
    let t = p.make_track("Guitar");
    p.tracks.push(t);
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join("tab.cantus");
    cantus_project::save(&p, &path, "test").unwrap();
    let text = std::fs::read_to_string(&path).unwrap();
    for (open, capo) in [(vec![40u8; 12], 0u8), (vec![64, 59, 55, 50, 45, 40], 30)] {
        let mut json: serde_json::Value = serde_json::from_str(&text).unwrap();
        let track = &mut json["project"]["tracks"][0];
        assert!(track.is_object(), "the file's layout");
        let score = track
            .as_object_mut()
            .unwrap()
            .entry("score")
            .or_insert_with(|| serde_json::json!({}));
        score["tab"] = serde_json::json!({ "open": open, "capo": capo });
        let r = cantus_project::parse(&serde_json::to_string(&json).unwrap(), false).unwrap();
        assert_eq!(
            r.file.project.tracks[0].score.tab, None,
            "{open:?} capo {capo}"
        );
    }
}
