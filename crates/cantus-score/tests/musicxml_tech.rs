//! r45:roll-views — the techniques in MusicXML (ADR 0172), tested with files Cantus did not
//! write (`tests/outside/`, sources and licences in its `SOURCES.md`): the W3C Music
//! Notation CG's test suite and MuseScore Studio's exports. Each is read, its techniques
//! checked against what the file says, and written again by Cantus and read back the same.

use cantus_core::note_art::Bow;
use cantus_core::play_profile::{tech, NoteTech, Tech, TechId};
use cantus_core::tab::Tuning;
use cantus_core::tempo::TempoMap;
use cantus_score::build::{build, PartSource, Song};
use cantus_score::musicxml::{self, XmlOptions};
use cantus_score::musicxml_in::{self, Imported};
use cantus_score::read::SourceNote;

fn outside(name: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("outside")
        .join(name);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

fn read(name: &str) -> Imported {
    musicxml_in::read(&outside(name)).unwrap_or_else(|e| panic!("{name}: {e}"))
}

fn all(i: &Imported) -> Vec<NoteTech> {
    i.parts
        .iter()
        .flat_map(|p| p.notes.iter())
        .filter_map(|n| n.tech)
        .collect()
}

fn count(i: &Imported, id: TechId) -> usize {
    all(i).iter().filter(|t| t.has(id)).count()
}

fn value(i: &Imported, id: TechId) -> Vec<i16> {
    all(i).iter().filter_map(|t| t.value_of(id)).collect()
}

/// Cantus writes the imported parts again (each note its techniques, a fretted part its
/// tuning) and reads them back.
fn again(i: &Imported) -> Imported {
    let tempo = TempoMap::constant(120.0, cantus_core::time::TimeSignature::new(4, 4));
    let song = Song {
        title: "again".into(),
        composer: String::new(),
        tempo: &tempo,
        key: None,
    };
    let parts: Vec<PartSource> = i
        .parts
        .iter()
        .map(|p| {
            let notes: Vec<SourceNote> = p
                .notes
                .iter()
                .enumerate()
                .map(|(k, n)| SourceNote {
                    id: k as u64 + 1,
                    start: n.start,
                    len: n.len,
                    pitch: n.pitch,
                    velocity: n.velocity,
                })
                .collect();
            let settings = cantus_core::notation::ScoreSettings {
                tab: p.tab.clone(),
                ..Default::default()
            };
            PartSource {
                name: p.name.clone(),
                techs: p
                    .notes
                    .iter()
                    .enumerate()
                    .filter_map(|(k, n)| n.tech.map(|t| (k as u64 + 1, t)))
                    .collect(),
                notes,
                settings,
            }
        })
        .collect();
    let score = build(&song, &parts, None);
    let xml = musicxml::write(
        &score,
        &XmlOptions {
            software: "Cantus".into(),
            date: None,
        },
    );
    musicxml_in::read(&xml).unwrap_or_else(|e| panic!("{e}:\n{xml}"))
}

/// Each note's techniques by (start, pitch), the string left out where `strings` is false
/// (a file that names no string gets Cantus's fingering on the way back).
fn by_note(i: &Imported, strings: bool) -> Vec<(i64, u8, Option<NoteTech>)> {
    let mut v: Vec<_> = i
        .parts
        .iter()
        .flat_map(|p| p.notes.iter())
        .map(|n| {
            let t = n.tech.map(|mut t| {
                if !strings {
                    t.string = None;
                }
                t
            });
            (n.start, n.pitch, t.and_then(NoteTech::non_empty))
        })
        .collect();
    v.sort_by_key(|(s, p, _)| (*s, *p));
    v
}

#[test]
fn the_w3c_notations_file_reads_every_technique_cantus_has() {
    let i = read("32a-Notations.musicxml");
    let t = all(&i);
    let dir = |d| t.iter().filter(|x| x.dir == Some(d)).count();
    assert!(
        dir(Bow::Up) >= 1 && dir(Bow::Down) >= 1,
        "up-bow and down-bow"
    );
    assert!(count(&i, tech::HARMONIC) >= 1, "natural harmonics");
    assert!(
        count(&i, tech::HARMONIC_ARTIFICIAL) >= 1,
        "artificial harmonics"
    );
    assert_eq!(count(&i, tech::BARTOK), 1, "snap-pizzicato");
    assert_eq!(count(&i, tech::HAMMER_ON), 1, "the hammer-on's stop");
    assert_eq!(count(&i, tech::PULL_OFF), 1, "the pull-off's stop");
    assert_eq!(count(&i, tech::TAP), 2);
    assert!(t.iter().any(|x| x.string == Some(5)), "<string>5</string>");
    // Bends: 4 semitones up; 3 released (with the bar); a quarter-tone pre-bend released;
    // 3.5 released.
    assert_eq!(value(&i, tech::BEND), vec![400]);
    let mut rel = value(&i, tech::RELEASE_BEND);
    rel.sort_unstable();
    assert_eq!(rel, vec![50, 300, 350]);
    for id in [
        tech::STACCATO,
        tech::STACCATISSIMO,
        tech::SPICCATO,
        tech::SUSTAIN,
        tech::ACCENT,
        tech::MARCATO,
        tech::TREMOLO,
    ] {
        assert!(count(&i, id) >= 1, "{}", id.name());
    }
}

#[test]
fn the_w3c_arpeggios_read_as_strums_in_their_direction() {
    let i = read("32d-Arpeggio.musicxml");
    let t = all(&i);
    // `direction="up"` (from the lowest note) is a down stroke; three chords each way.
    let n = |d| t.iter().filter(|x| x.dir == Some(d)).count();
    assert!(n(Bow::Down) >= 3, "{t:?}");
    assert!(n(Bow::Up) >= 3, "{t:?}");
}

#[test]
fn the_w3c_tab_staves_agree_with_cantus_frets_and_tuning() {
    // Five parts, each with its own tuning in its <staff-details>: every <string>/<fret> the
    // file gives is the fret Cantus's tuning finds for the pitch.
    let src = outside("71e-TabStaves.musicxml");
    let i = musicxml_in::read(&src).unwrap();
    assert_eq!(
        i.parts[0].tab.clone().expect("the staff's tuning"),
        Tuning::standard(6),
        "E A D G B E, line 1 the low E"
    );
    let doc = roxmltree::Document::parse_with_options(
        &src,
        roxmltree::ParsingOptions {
            allow_dtd: true,
            ..Default::default()
        },
    )
    .unwrap();
    let mut checked = 0;
    for part in doc.descendants().filter(|n| n.has_tag_name("part")) {
        let tuning = part
            .descendants()
            .find(|n| n.has_tag_name("staff-details"))
            .and_then(cantus_score::musicxml_tech::read_tuning)
            .expect("each part's tuning");
        for n in part.descendants().filter(|n| n.has_tag_name("note")) {
            let num = |tag: &str| {
                n.descendants()
                    .find(|c| c.has_tag_name(tag))
                    .and_then(|c| c.text())
                    .and_then(|t| t.trim().parse::<i32>().ok())
            };
            let (Some(string), Some(fret)) = (num("string"), num("fret")) else {
                continue;
            };
            let step = n.descendants().find(|c| c.has_tag_name("step")).unwrap();
            let pc = match step.text().unwrap() {
                "C" => 0,
                "D" => 2,
                "E" => 4,
                "F" => 5,
                "G" => 7,
                "A" => 9,
                _ => 11,
            };
            let pitch = (num("octave").unwrap() + 1) * 12 + pc + num("alter").unwrap_or(0);
            assert_eq!(
                tuning.fret_on(pitch as u8, string as u8),
                Some(fret as u8),
                "pitch {pitch} on string {string} in {:?}",
                tuning.open
            );
            checked += 1;
        }
    }
    assert!(checked >= 20, "{checked} notes with a string and a fret");
}

#[test]
fn musescore_hammer_ons_pull_offs_and_strings_read_and_survive_cantus() {
    // One hammer-on and one pull-off, written twice (on the staff and on its tab, MuseScore's
    // linked staves): read once each, the tab lending its strings.
    let i = read("testHammerPull.xml");
    assert_eq!(count(&i, tech::HAMMER_ON), 1);
    assert_eq!(count(&i, tech::PULL_OFF), 1);
    assert_eq!(
        all(&i).iter().filter(|t| t.string.is_some()).count(),
        11,
        "every <string> read"
    );
    let back = again(&i);
    assert_eq!(by_note(&back, false), by_note(&i, false));
}

#[test]
fn musescore_bends_read_with_their_amounts_and_survive_cantus() {
    let i = read("testGuitarBends_ref.xml");
    let mut up = value(&i, tech::BEND);
    up.sort_unstable();
    // MuseScore's amounts: semitones, a release negative, a pre-bend released.
    assert_eq!(up, vec![50, 100, 100, 100, 100]);
    let mut down = value(&i, tech::RELEASE_BEND);
    down.sort_unstable();
    assert_eq!(down, vec![100, 100, 100, 200, 200]);
    let back = again(&i);
    assert_eq!(by_note(&back, true), by_note(&i, true));
}

#[test]
fn musescore_passage_words_carry_into_the_notes() {
    // MuseScore 4.4's export: a B4 after each word.
    let i = read("testInferredTechnique.xml");
    let stroke: Vec<Option<TechId>> = i.parts[0]
        .notes
        .iter()
        .map(|n| {
            n.tech
                .and_then(|t| t.get(cantus_core::play_profile::Group::Stroke))
                .map(|t| t.id)
        })
        .collect();
    let colour: Vec<Option<TechId>> = i.parts[0]
        .notes
        .iter()
        .map(|n| {
            n.tech
                .and_then(|t| t.get(cantus_core::play_profile::Group::Colour))
                .map(|t| t.id)
        })
        .collect();
    assert!(stroke.contains(&Some(tech::PIZZICATO)));
    assert!(stroke.contains(&Some(tech::COL_LEGNO)));
    assert!(colour.contains(&Some(tech::SUL_PONTICELLO)));
    assert!(colour.contains(&Some(tech::SUL_TASTO)));
    assert!(colour.contains(&Some(tech::CON_SORDINO)));
    // "pizz." then "normal": the note after "normal" is no longer pizzicato.
    let first_pizz = stroke
        .iter()
        .position(|s| *s == Some(tech::PIZZICATO))
        .unwrap();
    assert_eq!(stroke[first_pizz + 1], None, "{stroke:?}");
    let back = again(&i);
    assert_eq!(by_note(&back, true), by_note(&i, true));
}

#[test]
fn musescore_articulation_combinations_read_and_survive_cantus() {
    // MuseScore's articulations alone and together: an accent or a marcato with any duration
    // (the stress group, ADR 0170), a tenuto with a staccato as louré.
    let i = read("testArticulationCombination_ref.xml");
    let src = outside("testArticulationCombination_ref.xml");
    assert_eq!(count(&i, tech::ACCENT), src.matches("<accent").count());
    assert_eq!(
        count(&i, tech::MARCATO),
        src.matches("<strong-accent").count()
    );
    let both = all(&i)
        .iter()
        .filter(|t| t.has(tech::STACCATO) && (t.has(tech::ACCENT) || t.has(tech::MARCATO)))
        .count();
    assert!(both >= 1, "a staccato with its accent kept together");
    assert!(count(&i, tech::LOURE) >= 1, "tenuto with staccato is louré");
    let back = again(&i);
    assert_eq!(by_note(&back, true), by_note(&i, true));
}

/// Every technique Cantus has, on notes of a guitar part, written and read back exactly —
/// strings and frets included.
#[test]
fn every_cantus_technique_round_trips() {
    use cantus_core::play_profile::TECHS;
    let tempo = TempoMap::constant(120.0, cantus_core::time::TimeSignature::new(4, 4));
    let song = Song {
        title: "all".into(),
        composer: String::new(),
        tempo: &tempo,
        key: None,
    };
    let mut notes = Vec::new();
    let mut techs = std::collections::HashMap::new();
    for (k, d) in TECHS.iter().enumerate() {
        let id = k as u64 + 1;
        notes.push(SourceNote {
            id,
            start: k as i64 * 960,
            len: 960,
            pitch: 64,
            velocity: 90,
        });
        // A bend's amount travels as `<bend-alter>`; vibrato's depth, a slide's distance and
        // a harmonic's partial have no MusicXML element and stay the instrument's choice.
        let v = if d.id == tech::BEND || d.id == tech::RELEASE_BEND {
            150
        } else {
            0
        };
        let mut t = NoteTech::EMPTY.with(Tech::with(d.id, v));
        t.dir = (k % 3 == 0).then_some(Bow::Down);
        techs.insert(id, t);
    }
    let settings = cantus_core::notation::ScoreSettings {
        tab: Some(Tuning::standard(6)),
        ..Default::default()
    };
    let parts = vec![PartSource {
        name: "Guitar".into(),
        notes,
        settings,
        techs: techs.clone(),
    }];
    let score = build(&song, &parts, None);
    let xml = musicxml::write(
        &score,
        &XmlOptions {
            software: "Cantus".into(),
            date: None,
        },
    );
    assert!(
        xml.contains("<staff-tuning line=\"1\">"),
        "the tuning is written"
    );
    let back = musicxml_in::read(&xml).unwrap();
    let got = &back.parts[0].notes;
    assert_eq!(got.len(), TECHS.len());
    for (k, n) in got.iter().enumerate() {
        let want = techs[&(k as u64 + 1)];
        let mut got = n.tech.unwrap_or_default();
        // The string is Cantus's fingering, written for the tab and read back.
        assert!(got.string.is_some(), "{}: a string", TECHS[k].name);
        got.string = None;
        assert_eq!(got, want, "{}:\n{xml}", TECHS[k].name);
    }
}
