//! r47:drummer (ADR 0183) — the drummer's rudiments in MusicXML 4.0: a flam's, a drag's and a
//! ruff's grace notes and a roll's strokes, written, checked by an XML parser Cantus did not
//! write (`roxmltree`) against the W3C elements, and read back; the W3C suite's own grace
//! notes (`tests/outside/24a-GraceNotes.musicxml`, a melody's ornaments) read as no rudiment.

use cantus_core::play_profile::{tech, NoteTech, Tech};
use cantus_core::tempo::TempoMap;
use cantus_score::build::{build, PartSource, Song};
use cantus_score::musicxml::{self, XmlOptions};
use cantus_score::musicxml_in;
use cantus_score::read::SourceNote;

/// A snare (D4 written, MIDI 38 as the kit's key) with each rudiment, a beat apart.
fn kit_part() -> (String, Vec<Option<NoteTech>>) {
    let tempo = TempoMap::constant(96.0, cantus_core::time::TimeSignature::new(4, 4));
    let song = Song {
        title: "rudiments".into(),
        composer: String::new(),
        tempo: &tempo,
        key: None,
    };
    let techs = [
        None,
        Some(NoteTech::of(tech::FLAM)),
        Some(NoteTech::of(tech::DRAG)),
        Some(NoteTech::of(tech::RUFF)),
        Some(NoteTech::of(tech::ROLL)),
        Some(NoteTech::of(tech::FLAM).with(Tech::of(tech::ACCENT))),
    ];
    let mut notes = Vec::new();
    let mut map = std::collections::HashMap::new();
    for (k, t) in techs.iter().enumerate() {
        let id = k as u64 + 1;
        notes.push(SourceNote {
            id,
            start: k as i64 * 960,
            len: 960,
            pitch: 62,
            velocity: 100,
        });
        if let Some(t) = t {
            map.insert(id, *t);
        }
    }
    let parts = vec![PartSource {
        name: "Snare".into(),
        notes,
        settings: Default::default(),
        techs: map,
    }];
    let score = build(&song, &parts, None);
    let xml = musicxml::write(
        &score,
        &XmlOptions {
            software: "Cantus".into(),
            date: None,
        },
    );
    (xml, techs.to_vec())
}

#[test]
fn a_flam_drag_and_ruff_are_grace_notes_and_a_roll_its_strokes() {
    let (xml, _) = kit_part();
    let doc = roxmltree::Document::parse_with_options(
        &xml,
        roxmltree::ParsingOptions {
            allow_dtd: true,
            ..Default::default()
        },
    )
    .expect("well-formed MusicXML");
    // Each note in order: (grace?, slash?, beams, its step and octave, its tremolo marks,
    // its other-technical words).
    let notes: Vec<_> = doc
        .descendants()
        .filter(|n| n.has_tag_name("note"))
        .map(|n| {
            let grace = n.children().find(|c| c.has_tag_name("grace"));
            let pitch = n.children().find(|c| c.has_tag_name("pitch")).map(|p| {
                let t = |name: &str| {
                    p.children()
                        .find(|c| c.has_tag_name(name))
                        .and_then(|c| c.text())
                        .unwrap_or("")
                        .to_string()
                };
                format!("{}{}", t("step"), t("octave"))
            });
            let beams = n.children().filter(|c| c.has_tag_name("beam")).count();
            let tremolo = n
                .descendants()
                .find(|c| c.has_tag_name("tremolo"))
                .map(|c| {
                    (
                        c.attribute("type").map(str::to_string),
                        c.text().map(str::to_string),
                    )
                });
            let other: Vec<String> = n
                .descendants()
                .filter(|c| c.has_tag_name("other-technical"))
                .filter_map(|c| c.text().map(str::to_string))
                .collect();
            let has_duration = n.children().any(|c| c.has_tag_name("duration"));
            (
                grace.is_some(),
                grace.and_then(|g| g.attribute("slash")) == Some("yes"),
                beams,
                pitch,
                tremolo,
                other,
                has_duration,
            )
        })
        .filter(|n| n.3.is_some())
        .collect();
    let graces = |from: usize, n: usize| &notes[from..from + n];
    // The plain note; the flam's one slashed grace; the drag's two and the ruff's three, beamed.
    assert!(!notes[0].0);
    let flam = graces(1, 1);
    assert!(
        flam[0].0 && flam[0].1 && flam[0].2 == 0 && !flam[0].6,
        "{flam:?}"
    );
    assert_eq!(
        flam[0].3.as_deref(),
        Some("D4"),
        "the grace is the stroke's pitch"
    );
    assert!(
        !notes[2].0 && notes[2].5.is_empty(),
        "the flam's own note says nothing more"
    );
    let drag = graces(3, 2);
    assert!(drag.iter().all(|g| g.0 && !g.1 && g.2 == 2), "{drag:?}");
    let ruff = graces(6, 3);
    assert!(ruff.iter().all(|g| g.0 && !g.1 && g.2 == 2), "{ruff:?}");
    let roll = &notes[10];
    assert!(!roll.0);
    assert_eq!(
        roll.4,
        Some((Some("single".to_string()), Some("3".to_string())))
    );
    assert_eq!(roll.5, ["roll"]);
}

#[test]
fn the_rudiments_read_back_as_written() {
    let (xml, want) = kit_part();
    let back = musicxml_in::read(&xml).unwrap();
    let got: Vec<_> = back.parts[0].notes.iter().map(|n| n.tech).collect();
    assert_eq!(got, want);
    let starts: Vec<i64> = back.parts[0].notes.iter().map(|n| n.start).collect();
    assert_eq!(starts.len(), 6, "a grace is no note of its own");
}

#[test]
fn a_melodys_grace_notes_from_the_w3c_suite_are_no_rudiment() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("outside")
        .join("24a-GraceNotes.musicxml");
    let src = std::fs::read_to_string(path).unwrap();
    let i = musicxml_in::read(&src).unwrap();
    let notes = &i.parts[0].notes;
    // The file's sounding notes, counted by an outside parser: its graces (each of another
    // pitch than the note it leads into) and its rest are none.
    let doc = roxmltree::Document::parse_with_options(
        &src,
        roxmltree::ParsingOptions {
            allow_dtd: true,
            ..Default::default()
        },
    )
    .unwrap();
    let sounding = doc
        .descendants()
        .filter(|n| n.has_tag_name("note"))
        .filter(|n| !n.children().any(|c| c.has_tag_name("grace")))
        .filter(|n| n.children().any(|c| c.has_tag_name("pitch")))
        .count();
    assert_eq!(sounding, 12);
    assert_eq!(notes.len(), sounding, "the graces are left out");
    assert!(
        notes
            .iter()
            .all(|n| cantus_core::rudiment::of(n.tech.as_ref()).is_none()),
        "{:?}",
        notes.iter().map(|n| n.tech).collect::<Vec<_>>()
    );
}
