//! r46:input-well — Schema 97 (round 46, ADR 0176 §4): a strip's own time offset,
//! `MixerStrip::delay_ms`. Every older fixture reads with every strip at 0 ms; the v97
//! fixture's first strip plays 12.5 ms later, and saving keeps it. A strip at 0 writes
//! nothing (the file of a song that never chose is the file it was).

use std::path::{Path, PathBuf};

fn fixture(v: u32) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("fixtures")
        .join(format!("v{v}.cantus"))
}

#[test]
fn every_older_fixture_reads_every_strip_at_no_offset() {
    for v in 1..97 {
        let path = fixture(v);
        if !path.exists() {
            continue;
        }
        let p = cantus_project::load(&path, false)
            .unwrap_or_else(|e| panic!("v{v}: {e:?}"))
            .project;
        assert!(p.strips.iter().all(|s| s.delay_ms == 0.0), "v{v}");
    }
}

#[test]
fn the_v97_fixture_plays_its_first_strip_later_and_keeps_it() {
    let p = cantus_project::load(&fixture(97), false).unwrap().project;
    assert_eq!(p.strips[0].delay_ms, 12.5);
    assert!(p.strips.iter().skip(1).all(|s| s.delay_ms == 0.0));
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("again.cantus");
    cantus_project::save(&p, &path, "test").unwrap();
    let back = cantus_project::load(&path, false).unwrap().project;
    assert_eq!(back, p);
    let text = std::fs::read_to_string(&path).unwrap();
    assert_eq!(
        text.matches("\"delay_ms\"").count(),
        1,
        "only the strip that chose"
    );
}

/// r46 integration (review B9): an offset past the range in a hand-edited file loads
/// clamped, as `SetStripDelay` clamps it — what the strip shows is what the engine plays.
#[test]
fn a_hand_edited_offset_past_the_range_loads_clamped() {
    let text = std::fs::read_to_string(fixture(97)).unwrap();
    let dir = tempfile::tempdir().unwrap();
    for (written, read) in [("5000", 100.0f32), ("-250.5", -100.0), ("-40", -40.0)] {
        let edited = text.replace("\"delay_ms\": 12.5", &format!("\"delay_ms\": {written}"));
        assert_ne!(edited, text, "the fixture holds the offset");
        let path = dir.path().join("edited.cantus");
        std::fs::write(&path, edited).unwrap();
        let p = cantus_project::load(&path, false).unwrap().project;
        assert_eq!(p.strips[0].delay_ms, read, "{written}");
    }
}
