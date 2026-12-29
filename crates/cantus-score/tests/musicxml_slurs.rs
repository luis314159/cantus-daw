//! r51:conductor (ADR 0202, public issue #4) — slurs in MusicXML. Read from a file Cantus did
//! not write (the W3C Music Notation CG's `33c-Spanners-Slurs`, `tests/outside/`), and
//! Cantus's own checked against that file's elements and read back.

use cantus_core::play_profile::{tech, NoteTech, Tech, TechId};
use cantus_core::tempo::TempoMap;
use cantus_score::build::{build, PartSource, Song};
use cantus_score::layout::slurs;
use cantus_score::musicxml::{self, XmlOptions};
use cantus_score::musicxml_in::{self, InNote};
use cantus_score::read::SourceNote;

const Q: i64 = 960;

fn outside(name: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/outside")
        .join(name);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn notes(xml: &str) -> Vec<InNote> {
    let i = musicxml_in::read(xml).unwrap_or_else(|e| panic!("{e}:\n{xml}"));
    i.parts.into_iter().flat_map(|p| p.notes).collect()
}

/// `(start in quarters, pitch)` of the notes with a technique.
fn with(ns: &[InNote], id: TechId) -> Vec<(i64, u8)> {
    ns.iter()
        .filter(|n| n.tech.is_some_and(|t| t.has(id)))
        .map(|n| (n.start / Q, n.pitch))
        .collect()
}

fn write(ns: &[InNote]) -> String {
    let tempo = TempoMap::constant(120.0, cantus_core::time::TimeSignature::new(4, 4));
    let song = Song {
        title: "Slurs".into(),
        composer: String::new(),
        tempo: &tempo,
        key: None,
    };
    let part = PartSource {
        name: "Violin".into(),
        notes: ns
            .iter()
            .enumerate()
            .map(|(k, n)| SourceNote {
                id: k as u64 + 1,
                start: n.start,
                len: n.len,
                pitch: n.pitch,
                velocity: n.velocity,
            })
            .collect(),
        settings: Default::default(),
        techs: ns
            .iter()
            .enumerate()
            .filter_map(|(k, n)| Some((k as u64 + 1, n.tech?)))
            .collect(),
    };
    let score = build(&song, &[part], None);
    let drawn: usize = score.parts[0]
        .staves
        .iter()
        .map(|s| slurs::of(s, &score.parts[0].techs).len())
        .sum();
    let xml = musicxml::write(
        &score,
        &XmlOptions {
            software: "Cantus".into(),
            date: None,
        },
    );
    for kind in ["start", "stop"] {
        assert_eq!(
            slur_ends(&xml, kind).len(),
            drawn,
            "every slur of the page has its {kind}:\n{xml}"
        );
    }
    xml
}

/// The `<slur>`s of a kind, by an outside parser: their parent's name and their number.
fn slur_ends(xml: &str, kind: &str) -> Vec<(String, String)> {
    let opts = roxmltree::ParsingOptions {
        allow_dtd: true,
        ..Default::default()
    };
    let doc = roxmltree::Document::parse_with_options(xml, opts).unwrap();
    doc.descendants()
        .filter(|n| n.has_tag_name("slur") && n.attribute("type") == Some(kind))
        .map(|n| {
            (
                n.parent().unwrap().tag_name().name().to_string(),
                n.attribute("number").unwrap_or("").to_string(),
            )
        })
        .collect()
}

fn line(ps: &[(u8, Option<NoteTech>)]) -> Vec<InNote> {
    ps.iter()
        .enumerate()
        .map(|(i, (pitch, tech))| InNote {
            start: i as i64 * Q,
            len: Q,
            pitch: *pitch,
            velocity: 80,
            tech: *tech,
        })
        .collect()
}

#[test]
fn the_w3c_slurs_file_reads_as_legato() {
    let ns = notes(&outside("33c-Spanners-Slurs.musicxml"));
    // Bar 1: three slurs, each starting where the last ends. Bar 2: one over all four with
    // another inside. Bar 3: from the lower voice's first note to the upper voice's third
    // beat, whose stop the file writes before its start; the last G is under none.
    assert_eq!(
        with(&ns, tech::LEGATO),
        [
            (1, 72),
            (2, 69),
            (3, 67),
            (5, 72),
            (6, 69),
            (7, 67),
            (9, 72),
            (10, 69)
        ]
    );
}

#[test]
fn what_cantus_writes_has_the_outside_files_form_and_comes_back() {
    let ns = notes(&outside("33c-Spanners-Slurs.musicxml"));
    let theirs = slur_ends(&outside("33c-Spanners-Slurs.musicxml"), "start");
    let xml = write(&ns);
    let ours = slur_ends(&xml, "start");
    assert!(!ours.is_empty());
    for (parent, number) in &ours {
        assert_eq!(*parent, theirs[0].0, "a slur is in a note's notations");
        assert!((1..=16).contains(&number.parse::<u32>().unwrap()));
    }
    let back = notes(&xml);
    assert_eq!(with(&back, tech::LEGATO), with(&ns, tech::LEGATO));
}

/// The slur alone says it: with every word about legato taken out of the file (as another
/// program writes one), the notes are still joined.
#[test]
fn the_slur_alone_brings_legato_back() {
    let l = Some(NoteTech::of(tech::LEGATO));
    let ns = line(&[(60, None), (62, l), (64, l), (65, None)]);
    let xml = write(&ns);
    let bare: String = xml
        .lines()
        .filter(|l| !l.contains("other-technical"))
        .map(|l| format!("{l}\n"))
        .collect();
    assert_ne!(
        bare, xml,
        "Cantus still names the technique for its own reader"
    );
    assert_eq!(with(&notes(&bare), tech::LEGATO), [(1, 62), (2, 64)]);
}

/// A staccato under another program's slur stays a staccato, a hammer-on a hammer-on; a
/// slur nothing closes and one from a grace note to its own note join nothing.
#[test]
fn a_slur_never_changes_what_a_note_already_says() {
    let note = |step: &str, notations: &str| {
        format!(
            "<note><pitch><step>{step}</step><octave>4</octave></pitch><duration>1</duration>\
             <voice>1</voice><type>quarter</type><notations>{notations}</notations></note>"
        )
    };
    let score = |body: &str| {
        format!(
            "<score-partwise version=\"4.0\"><part-list><score-part id=\"P1\"><part-name>V\
             </part-name></score-part></part-list><part id=\"P1\"><measure number=\"1\">\
             <attributes><divisions>1</divisions></attributes>{body}</measure></part>\
             </score-partwise>"
        )
    };
    let ns = notes(&score(
        &[
            note("C", "<slur type=\"start\"/>"),
            note("D", "<articulations><staccato/></articulations>"),
            note("E", "<technical><hammer-on type=\"stop\"/></technical>"),
            note("F", "<slur type=\"stop\"/>"),
            note("G", "<slur type=\"start\"/>"),
            note("A", ""),
        ]
        .concat(),
    ));
    assert_eq!(with(&ns, tech::STACCATO), [(1, 62)]);
    assert_eq!(with(&ns, tech::HAMMER_ON), [(2, 64)]);
    assert_eq!(with(&ns, tech::LEGATO), [(3, 65)]);
    let grace = "<note><grace/><pitch><step>B</step><octave>4</octave></pitch><voice>1</voice>\
                 <notations><slur type=\"start\"/></notations></note>";
    let ns = notes(&score(
        &[
            note("C", ""),
            grace.to_string(),
            note("D", "<slur type=\"stop\"/>"),
        ]
        .concat(),
    ));
    assert_eq!(with(&ns, tech::LEGATO), []);
}

/// Two voices slurred at once keep their own numbers, so neither's end closes the other.
#[test]
fn two_voices_slurred_at_once_keep_their_own_ends() {
    let l = Some(NoteTech::EMPTY.with(Tech::of(tech::LEGATO)));
    let mut ns = line(&[(76, None), (77, l), (79, l), (81, l)]);
    for (k, (pitch, tech)) in [(60, None), (62, l)].into_iter().enumerate() {
        ns.push(InNote {
            start: k as i64 * 2 * Q,
            len: 2 * Q,
            pitch,
            velocity: 80,
            tech,
        });
    }
    ns.sort_by_key(|n| (n.start, n.pitch));
    let xml = write(&ns);
    let mut numbers: Vec<_> = slur_ends(&xml, "start").into_iter().map(|s| s.1).collect();
    numbers.sort();
    numbers.dedup();
    assert_eq!(numbers.len(), 2, "{xml}");
    assert_eq!(
        with(&notes(&xml), tech::LEGATO),
        [(1, 77), (2, 62), (2, 79), (3, 81)]
    );
}

/// Sibelius numbers the voices from 1 on every staff of a part (`testVoiceMapper2.xml`, as
/// MuseScore keeps it): the right hand's slur is not the left hand's. The file has no slur of
/// its own, so its right hand's second voice (F4, G4) is given one in the W3C file's form.
#[test]
fn a_voice_number_used_again_on_the_other_staff_is_another_line() {
    let xml = outside("testVoiceMapper2.xml").replace("\r\n", "\n");
    // From the `from`th note of the file to the `to`th, right hand and left counted as written.
    let slurred = |xml: &str, from: usize, to: usize| {
        let mut out = String::new();
        for (i, note) in xml.split_inclusive("</note>").enumerate() {
            let kind = match i {
                _ if i == from => "start",
                _ if i == to => "stop",
                _ => {
                    out.push_str(note);
                    continue;
                }
            };
            let mark = format!("<notations><slur number=\"1\" type=\"{kind}\"/></notations>");
            out.push_str(&note.replace("</note>", &format!("{mark}</note>")));
        }
        out
    };
    assert!(with(&notes(&xml), tech::LEGATO).is_empty());
    let ns = notes(&slurred(&xml, 1, 2));
    assert_eq!(ns.len(), 6);
    // G4 on the third beat, and not the left hand's B2 there, its second voice's too.
    assert_eq!(with(&ns, tech::LEGATO), [(2, 67)]);
    // The same bar twice, the slur from its first F4 to the second G4: of the notes between,
    // the right hand's two and none of the left's.
    let bar = xml.find("<measure").unwrap()..xml.find("</measure>").unwrap() + 10;
    let twice = xml.replacen("</measure>", &format!("</measure>{}", &xml[bar]), 1);
    let ns = notes(&slurred(&twice, 1, 8));
    assert_eq!(ns.len(), 12);
    assert_eq!(with(&ns, tech::LEGATO), [(2, 67), (4, 65), (6, 67)]);
}

/// A line that crosses to the other staff under its slur is still one line: the W3C suite's
/// `43i` keeps voice 2 through both, and its own first and last notes are given the slur.
#[test]
fn a_line_that_changes_staff_stays_under_its_slur() {
    let xml = outside("43i-MultiStaff-StaffChange-SingleVoice.musicxml").replace("\r\n", "\n");
    let before = notes(&xml);
    let (first, last) = (xml.find("</note>").unwrap(), xml.rfind("</note>").unwrap());
    let mark = |kind: &str| format!("<notations><slur number=\"1\" type=\"{kind}\"/></notations>");
    let slurred = [
        &xml[..first],
        &mark("start"),
        &xml[first..last],
        &mark("stop"),
        &xml[last..],
    ]
    .concat();
    let ns = notes(&slurred);
    let legato = with(&ns, tech::LEGATO);
    let first = before.iter().map(|n| n.start).min().unwrap();
    let after = before.iter().filter(|n| n.start > first).count();
    assert_eq!(legato.len(), after, "{legato:?} of {before:?}");
}
