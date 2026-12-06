//! r45 fix-engine — the piano roll's first integrated review (`docs/round45/review-roll-1.md`),
//! MusicXML's findings C-1, C-2, C-6 and C-7, tested with bytes from outside Cantus: the W3C
//! Music Notation CG's suite (`tests/outside/`) and passages written as MuseScore Studio 4.4
//! exports them (its `<direction>` words, its `<ornaments>`; the shape of
//! `tests/outside/testInferredTechnique.xml`).

use cantus_core::note_art::Bow;
use cantus_core::play_profile::{tech, Group, NoteTech, TechId};
use cantus_core::tempo::TempoMap;
use cantus_score::build::{build, PartSource, Song};
use cantus_score::musicxml::{self, XmlOptions};
use cantus_score::musicxml_in;
use cantus_score::read::SourceNote;

fn outside(name: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("outside")
        .join(name);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// A one-part score of quarter-note B4s, each `body` a measure's content as MuseScore 4.4
/// writes it.
fn score(measures: &[&str]) -> String {
    let mut x = String::from(
        r#"<?xml version="1.0" encoding="UTF-8" standalone="no"?>
<!DOCTYPE score-partwise PUBLIC "-//Recordare//DTD MusicXML 4.0 Partwise//EN" "http://www.musicxml.org/dtds/partwise.dtd">
<score-partwise version="4.0">
  <identification><encoding><software>MuseScore 4.4.0</software></encoding></identification>
  <part-list><score-part id="P1"><part-name>Violin</part-name></score-part></part-list>
  <part id="P1">
"#,
    );
    for (i, m) in measures.iter().enumerate() {
        x.push_str(&format!("    <measure number=\"{}\">\n", i + 1));
        if i == 0 {
            x.push_str("      <attributes><divisions>1</divisions><time><beats>4</beats><beat-type>4</beat-type></time><clef><sign>G</sign><line>2</line></clef></attributes>\n");
        }
        x.push_str(m);
        x.push_str("    </measure>\n");
    }
    x.push_str("  </part>\n</score-partwise>\n");
    x
}

fn words(w: &str) -> String {
    format!(
        "      <direction placement=\"above\"><direction-type><words relative-y=\"10\">{w}</words></direction-type></direction>\n"
    )
}

fn note(notations: &str) -> String {
    let n = if notations.is_empty() {
        String::new()
    } else {
        format!("<notations>{notations}</notations>")
    };
    format!("      <note><pitch><step>B</step><octave>4</octave></pitch><duration>1</duration><voice>1</voice><type>quarter</type>{n}</note>\n")
}

fn techs(xml: &str) -> Vec<Option<NoteTech>> {
    let i = musicxml_in::read(xml).unwrap_or_else(|e| panic!("{e}:\n{xml}"));
    i.parts[0].notes.iter().map(|n| n.tech).collect()
}

fn colour(t: &Option<NoteTech>) -> Option<TechId> {
    t.and_then(|t| t.get(Group::Colour)).map(|t| t.id)
}

/// C-1 — *ord.*, *nat.* and *normal* end sul ponticello, sul tasto and flautando (Gould,
/// *Behind Bars*, pp. 401–408: *ord.* returns to the ordinary position); a mute stays until
/// *senza sord.*.
#[test]
fn ord_nat_and_normal_cancel_the_bow_s_position() {
    let m = [
        format!(
            "{}{}{}{}",
            words("sul pont."),
            note(""),
            words("ord."),
            note("")
        ),
        format!(
            "{}{}{}{}",
            words("sul tasto"),
            note(""),
            words("nat."),
            note("")
        ),
        format!(
            "{}{}{}{}",
            words("flaut."),
            note(""),
            words("normal"),
            note("")
        ),
        format!(
            "{}{}{}{}",
            words("con sord."),
            note(""),
            words("ord."),
            note("")
        ),
    ];
    let m: Vec<&str> = m.iter().map(String::as_str).collect();
    let t = techs(&score(&m));
    let c: Vec<Option<TechId>> = t.iter().map(colour).collect();
    assert_eq!(
        c,
        vec![
            Some(tech::SUL_PONTICELLO),
            None,
            Some(tech::SUL_TASTO),
            None,
            Some(tech::FLAUTANDO),
            None,
            Some(tech::CON_SORDINO),
            Some(tech::CON_SORDINO),
        ]
    );
}

/// A part of one chord (three notes, a down stroke or bow) written by Cantus.
fn chord_xml(fretted: bool) -> String {
    let tempo = TempoMap::constant(120.0, cantus_core::time::TimeSignature::new(4, 4));
    let song = Song {
        title: "chord".into(),
        composer: String::new(),
        tempo: &tempo,
        key: None,
    };
    let pitches = [55u8, 62, 71];
    let notes: Vec<SourceNote> = pitches
        .iter()
        .enumerate()
        .map(|(k, p)| SourceNote {
            id: k as u64 + 1,
            start: 0,
            len: cantus_core::time::PPQ,
            pitch: *p,
            velocity: 90,
        })
        .collect();
    let mut t = NoteTech::EMPTY;
    t.dir = Some(Bow::Down);
    let settings = cantus_core::notation::ScoreSettings {
        tab: fretted.then(|| cantus_core::tab::Tuning::standard(6)),
        ..Default::default()
    };
    let part = PartSource {
        name: "P".into(),
        techs: (1..=3u64).map(|id| (id, t)).collect(),
        notes,
        settings,
    };
    let score = build(&song, &[part], None);
    musicxml::write(
        &score,
        &XmlOptions {
            software: "Cantus".into(),
            date: None,
        },
    )
}

/// C-2 — a bowed chord keeps its bow mark (`<down-bow/>`); only a fretted part's chord is
/// a strum (`<arpeggiate>`, a down stroke sounding upward).
#[test]
fn a_bowed_chord_is_written_with_its_bow_and_a_strum_with_its_arpeggio() {
    let bowed = chord_xml(false);
    assert!(!bowed.contains("<arpeggiate"), "{bowed}");
    assert!(bowed.contains("<down-bow/>"), "{bowed}");
    let back = musicxml_in::read(&bowed).unwrap();
    assert!(back.parts[0]
        .notes
        .iter()
        .all(|n| n.tech.and_then(|t| t.dir) == Some(Bow::Down)));
    let strum = chord_xml(true);
    assert!(strum.contains("<arpeggiate direction=\"up\"/>"), "{strum}");
}

/// C-6 — the W3C suite's wavy line runs over three notes (start, continue, stop): each of
/// them is played with vibrato, not only the first.
#[test]
fn a_wavy_line_marks_every_note_under_it() {
    let i = musicxml_in::read(&outside("32a-Notations.musicxml")).unwrap();
    let n = i
        .parts
        .iter()
        .flat_map(|p| p.notes.iter())
        .filter(|n| n.tech.is_some_and(|t| t.has(tech::VIBRATO)))
        .count();
    assert_eq!(n, 3);
}

/// C-6 — a trill's line (MuseScore writes `<trill-mark/>` with the line's start beside it) is
/// a trill, not vibrato; a plain wavy line over the next notes is vibrato.
#[test]
fn a_trill_line_is_not_read_as_vibrato() {
    let m = [
        format!(
            "{}{}{}",
            note(r#"<ornaments><trill-mark/><wavy-line type="start" number="1"/></ornaments>"#),
            note(""),
            note(r#"<ornaments><wavy-line type="stop" number="1"/></ornaments>"#),
        ),
        format!(
            "{}{}{}",
            note(r#"<ornaments><wavy-line type="start" number="1"/></ornaments>"#),
            note(r#"<ornaments><wavy-line type="stop" number="1"/></ornaments>"#),
            note(""),
        ),
    ];
    let m: Vec<&str> = m.iter().map(String::as_str).collect();
    let v: Vec<bool> = techs(&score(&m))
        .iter()
        .map(|t| t.is_some_and(|t| t.has(tech::VIBRATO)))
        .collect();
    assert_eq!(v, vec![false, false, false, true, true, false]);
}

/// C-7 — `<string>` is read as written for any string a tuning holds (a seven-, eight- or
/// nine-string guitar's), never clamped to 7; a number no instrument has is ignored.
#[test]
fn strings_are_read_as_written() {
    let s = |n: &str| format!("<technical><string>{n}</string></technical>");
    let m = [format!(
        "{}{}{}{}",
        note(&s("2")),
        note(&s("8")),
        note(&s("9")),
        note(&s("0"))
    )];
    let m: Vec<&str> = m.iter().map(String::as_str).collect();
    let strings: Vec<Option<u8>> = techs(&score(&m))
        .iter()
        .map(|t| t.and_then(|t| t.string))
        .collect();
    assert_eq!(strings, vec![Some(2), Some(8), Some(9), None]);
}
