//! r47:drummer — the drum feel and the rudiments in the project file (schema 103, ADR 0183):
//! the v103 fixture opens with its kit's feel (two rows and a hi-hat map) and its flams and
//! rolls as techniques, compiles to grace notes and strokes, and saves and opens the same;
//! every older fixture opens with neither.

use cantus_core::play_profile::tech;
use cantus_core::*;

fn fixtures() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures")
}

fn open(name: &str) -> Project {
    let text = std::fs::read_to_string(fixtures().join(name)).unwrap();
    cantus_project::parse(&text, true)
        .unwrap_or_else(|e| panic!("{name}: {e}"))
        .file
        .project
}

// The schema that carries the feel (ADR 0183), held at compile time.
const _: () = assert!(cantus_project::SCHEMA_VERSION >= 103);

/// Every rudiment written on `p`'s notes, as (technique, value).
fn rudiments(p: &Project) -> Vec<(play_profile::TechId, i16)> {
    p.tracks
        .iter()
        .flat_map(|t| t.clips.iter())
        .flat_map(|c| c.notes.iter())
        .filter_map(|n| rudiment::of(n.tech.as_ref()))
        .collect()
}

#[test]
fn the_v103_fixture_opens_with_its_drum_feel_and_its_rudiments() {
    let p = open("v103.cantus");
    assert_eq!(p.drum_feel.len(), 1, "{:?}", p.drum_feel);
    let feel = &p.drum_feel[0];
    let track = p.track(feel.track).expect("the feel names a track there");
    assert_eq!(track.name, "Drums");
    let snare = feel.row(38).expect("the snare's row");
    assert_eq!(
        (snare.timing_ms, snare.level_pct, snare.seed, snare.swing),
        (6, 10, 3, 50)
    );
    let hat = feel.row(42).expect("the closed hat's row");
    assert_eq!((hat.swing, hat.timing_ms), (58, 0));
    assert_eq!(
        feel.hat,
        Some(drumfeel::HatCc {
            cc: 4,
            closed: 127,
            open: 0
        })
    );
    // Its flams and its rolls at six strokes a beat, on the snare.
    let r = rudiments(&p);
    assert!(!r.is_empty());
    assert!(r.contains(&(tech::FLAM, 0)), "{r:?}");
    assert!(r.contains(&(tech::ROLL, 6)), "{r:?}");
    assert!(r
        .iter()
        .all(|x| *x == (tech::FLAM, 0) || *x == (tech::ROLL, 6)));
    // Compiled, its rudiments are more strokes than the same notes played plain.
    let i = p.track_index(feel.track).unwrap();
    let ons = |p: &Project| {
        Snapshot::compile(p, 1).tracks[i]
            .events
            .iter()
            .filter(|e| e.is_on())
            .count()
    };
    let mut plain = p.clone();
    for n in plain.tracks[i]
        .clips
        .iter_mut()
        .flat_map(|c| c.notes.iter_mut())
    {
        n.tech = None;
    }
    let (with, without) = (ons(&p), ons(&plain));
    assert!(with > without, "{with} strokes, {without} played plain");
    // Saved and opened again: the same feel, the same techniques.
    let text = cantus_project::ProjectFile::wrap(p.clone(), "test")
        .unwrap()
        .to_json()
        .unwrap();
    let back = cantus_project::parse(&text, true).unwrap().file.project;
    assert_eq!(back.drum_feel, p.drum_feel);
    assert_eq!(rudiments(&back), r);
}

#[test]
fn every_older_fixture_opens_with_no_drum_feel_and_no_rudiment() {
    let mut seen = 0;
    for v in 1..103u32 {
        let name = format!("v{v}.cantus");
        if !fixtures().join(&name).exists() {
            continue;
        }
        let p = open(&name);
        assert!(p.drum_feel.is_empty(), "{name}: a drum feel");
        assert!(rudiments(&p).is_empty(), "{name}: a rudiment");
        seen += 1;
    }
    assert!(seen > 80, "only {seen} older fixtures found");
}
