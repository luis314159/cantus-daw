//! r45:tab-staff — the rhythmic tablature staff (ADR 0172's amendment): what the engraving
//! draws (the strings, the numbers on them with their lines cut, the rhythm under the staff
//! in the staff's beam groups, the techniques in tablature form, the bracket), and MusicXML's
//! linked tab staff written and read — with Cantus's own passages and with files Cantus did
//! not write (`tests/outside/`: the W3C suite's `71e-TabStaves`, MuseScore's tab exports).

use cantus_core::notation::{ScoreSettings, TabStaff};
use cantus_core::play_profile::NoteTech;
use cantus_core::tempo::TempoMap;
use cantus_score::build::{build, PartSource, Song};
use cantus_score::display::{DisplayList, Item, FIGURE_HEIGHT};
use cantus_score::layout::tab::{self, FRET_SIZE, GAP};
use cantus_score::layout::{engrave, Engraved, Format, LayoutOptions, SystemMap};
use cantus_score::musicxml::{self, XmlOptions};
use cantus_score::musicxml_in::{self, Imported};
use cantus_score::read::SourceNote;
use cantus_score::text::{Face, TextFaces, TextMeasure};
use cantus_score::{samples, Glyph, Score};

static REGULAR: &[u8] = include_bytes!("../../cantus-ui/assets/fonts/IBMPlexSans-Regular.ttf");
static BOLD: &[u8] = include_bytes!("../../cantus-ui/assets/fonts/IBMPlexSans-SemiBold.ttf");
static ITALIC: &[u8] =
    include_bytes!("../../cantus-ui/assets/fonts/IBMPlexSansCondensed-Italic.ttf");

fn measure() -> TextMeasure {
    TextMeasure::new(Some(TextFaces {
        regular: REGULAR,
        bold: BOLD,
        italic: ITALIC,
    }))
}

fn score_of(p: &samples::Passage) -> Score {
    let song = Song {
        title: p.title.into(),
        composer: String::new(),
        tempo: &p.tempo,
        key: p.key,
    };
    build(&song, &p.parts, None)
}

fn engraved(p: &samples::Passage, format: Format) -> Engraved {
    engrave(
        &score_of(p),
        &LayoutOptions {
            format,
            text: measure(),
            header: false,
        },
    )
}

/// A system's tablature staff: its top, its strings.
fn tab_of(s: &SystemMap) -> Option<(f32, u8)> {
    s.staff_tops
        .iter()
        .zip(&s.tab_lines)
        .find_map(|(t, l)| l.map(|l| (*t, l)))
}

/// The numbers on the page: text, centre x, baseline, owner.
fn frets(list: &DisplayList) -> Vec<(String, f32, f32, u64)> {
    list.items
        .iter()
        .filter_map(|i| match i {
            Item::Fret {
                text, x, y, owner, ..
            } => Some((text.clone(), *x, *y, owner.unwrap_or(0))),
            _ => None,
        })
        .collect()
}

/// A number's box with the real faces' width.
fn fret_box(t: &str, x: f32, y: f32) -> [f32; 4] {
    let w = measure().width(t, FRET_SIZE, Face::Regular);
    [x - w / 2.0, y - FRET_SIZE * FIGURE_HEIGHT, x + w / 2.0, y]
}

#[test]
fn the_guitar_part_has_its_tab_under_its_staff_with_the_lanes_frets() {
    let p = samples::guitar();
    let e = engraved(&p, format_wrap());
    let page = &e.pages[0];
    let sys = &page.systems[0];
    assert_eq!(sys.tab_lines, vec![None, Some(6)], "a staff, then its tab");
    let (top, n) = tab_of(sys).unwrap();
    assert_eq!(n, 6);
    // The strings: six lines 1.5 spaces apart, cut where the numbers stand.
    let ys: Vec<f32> = (0..6).map(|k| top + k as f32 * GAP).collect();
    for y in &ys {
        assert!(
            page.list.items.iter().any(
                |i| matches!(i, Item::Line { y0, y1, x0, x1, .. } if (y0 - y).abs() < 1e-3 && (y1 - y).abs() < 1e-3 && x1 > x0)
            ),
            "a line at {y}"
        );
    }
    // The numbers the tab lane shows, by note: (id, text, string). The hammer-on stays on
    // the low E (its fifth fret), the strum's chord is the open E minor, the bend is on the
    // B string it names, the harmonic is <12>, the dead note x, the held note's continuation
    // in parentheses.
    let fs = frets(&page.list);
    let at = |id: u64| -> Vec<(String, u8)> {
        fs.iter()
            .filter(|f| f.3 == id)
            .map(|f| {
                let s = ((f.2 - FRET_SIZE * FIGURE_HEIGHT / 2.0 - top) / GAP).round() as u8 + 1;
                (f.0.clone(), s)
            })
            .collect()
    };
    let one = |t: &str, s: u8| vec![(t.to_string(), s)];
    for id in 1..=4 {
        assert_eq!(at(id), one("0", 6), "palm-muted E {id}");
    }
    assert_eq!(at(5), one("x", 6));
    assert_eq!(at(6), one("3", 6));
    assert_eq!(at(7), one("5", 6), "hammered on: the same string");
    assert_eq!(at(8), one("3", 6));
    let chord: Vec<(String, u8)> = (9..=14).flat_map(at).collect();
    assert_eq!(
        chord,
        [("0", 6), ("2", 5), ("2", 4), ("0", 3), ("0", 2), ("0", 1)]
            .iter()
            .map(|(t, s)| (t.to_string(), *s))
            .collect::<Vec<_>>()
    );
    assert_eq!(at(19), one("7", 2), "the bend on the string it names");
    assert_eq!(at(20), one("5", 1));
    assert_eq!(at(21), one("7", 1));
    assert_eq!(at(22), one("<12>", 1));
    let held = at(29);
    assert_eq!(held, vec![("3".into(), 1), ("(3)".into(), 1)], "{held:?}");
    // Every number centred on its line, under its notehead, its line cut round it.
    for (t, x, y, id) in &fs {
        let line_y = y - FRET_SIZE * FIGURE_HEIGHT / 2.0;
        assert!(ys.iter().any(|l| (l - line_y).abs() < 1e-3), "{t} at {y}");
        // Its head: the nearest of its note's (a tied note has two).
        let head = page
            .list
            .items
            .iter()
            .filter_map(|i| match i {
                Item::Glyph {
                    glyph,
                    x: hx,
                    owner: Some(o),
                    ..
                } if o == id && glyph.name().starts_with("notehead") => {
                    Some(hx + glyph.width() / 2.0)
                }
                _ => None,
            })
            .min_by(|a, b| (a - x).abs().total_cmp(&(b - x).abs()));
        let hx = head.expect("its notehead");
        assert!(
            (hx - x).abs() < 0.12,
            "{t} (#{id}) at {x}, its head at {hx}"
        );
        let b = fret_box(t, *x, *y);
        for it in &page.list.items {
            if let Item::Line { x0, y0, x1, y1, .. } = it {
                if (y0 - line_y).abs() < 1e-3 && (y1 - line_y).abs() < 1e-3 {
                    assert!(
                        *x1 <= b[0] + 1e-3 || *x0 >= b[2] - 1e-3,
                        "{t}'s line runs through it: {x0}..{x1} over {b:?}"
                    );
                }
            }
        }
    }
    // No two numbers touch.
    for (i, a) in fs.iter().enumerate() {
        for b in &fs[i + 1..] {
            let (p, q) = (fret_box(&a.0, a.1, a.2), fret_box(&b.0, b.1, b.2));
            let ov = (p[2].min(q[2]) - p[0].max(q[0])).max(0.0)
                * (p[3].min(q[3]) - p[1].max(q[1])).max(0.0);
            assert!(ov < 1e-4, "{a:?} touches {b:?}");
        }
    }
}

fn format_wrap() -> Format {
    Format::Wrap { width: 120.0 }
}

#[test]
fn the_tabs_rhythm_is_the_staffs_and_its_stems_clear_the_numbers() {
    let p = samples::guitar();
    let e = engraved(&p, format_wrap());
    let page = &e.pages[0];
    let sys = &page.systems[0];
    let (top, n) = tab_of(sys).unwrap();
    let bottom = top + tab::height(n);
    let staff_bottom = sys.staff_tops[0] + 4.0;
    let fs = frets(&page.list);
    let lowest_number = fs.iter().map(|f| f.2).fold(f32::MIN, f32::max);
    // Stems under the tab start below its last line and every number.
    let tab_stems: Vec<(f32, f32, f32)> = page
        .list
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Line {
                x0,
                y0,
                x1,
                y1,
                owner: Some(_),
                ..
            } if (x0 - x1).abs() < 1e-4 && *y0 > bottom - 1e-3 => Some((*x0, *y0, *y1)),
            _ => None,
        })
        .collect();
    assert!(!tab_stems.is_empty());
    for (x, y0, y1) in &tab_stems {
        assert!(
            *y0 >= bottom + 0.5 && *y0 > lowest_number + 0.3,
            "{x}: {y0}"
        );
        assert!(y1 > y0);
    }
    // One stem per upper-voice chord that is not a whole note: 8 eighths, 2 strums, 4
    // quarters, 4 sixteenths, 2 eighths, the held half and its continuation.
    assert_eq!(tab_stems.len(), 8 + 2 + 4 + 4 + 2 + 2, "{tab_stems:?}");
    // The beams: the tab's are the staff's groups, level by level.
    let beams = |lo: f32, hi: f32| -> Vec<(f32, f32)> {
        let mut v: Vec<(f32, f32)> = page
            .list
            .items
            .iter()
            .filter_map(|i| match i {
                Item::Beam { x0, x1, y0, .. } if *y0 > lo && *y0 < hi => Some((*x0, *x1)),
                _ => None,
            })
            .collect();
        v.sort_by(|a, b| a.0.total_cmp(&b.0));
        v
    };
    let staff = beams(sys.staff_tops[0] - 10.0, staff_bottom + 6.0);
    let under = beams(bottom, bottom + 10.0);
    assert_eq!(staff.len(), under.len(), "{staff:?} / {under:?}");
    for (a, b) in staff.iter().zip(&under) {
        // The same notes: each beam spans the same columns (the tab's stems at the heads'
        // middles, the staff's at their sides).
        assert!(
            (a.0 - b.0).abs() < 1.3 && (a.1 - b.1).abs() < 1.3,
            "{a:?} {b:?}"
        );
    }
    // Flat, as tablature beams are.
    for it in &page.list.items {
        if let Item::Beam { y0, y1, .. } = it {
            if *y0 > bottom {
                assert!((y0 - y1).abs() < 1e-4);
            }
        }
    }
}

fn texts(list: &DisplayList) -> Vec<(String, f32, f32)> {
    list.items
        .iter()
        .filter_map(|i| match i {
            Item::Text { text, x, y, .. } => Some((text.clone(), *x, *y)),
            _ => None,
        })
        .collect()
}

fn glyph_count(list: &DisplayList, g: Glyph) -> usize {
    list.items
        .iter()
        .filter(|i| matches!(i, Item::Glyph { glyph, .. } if *glyph == g))
        .count()
}

#[test]
fn the_techniques_are_drawn_in_tablature_form_once() {
    let p = samples::guitar();
    let e = engraved(&p, format_wrap());
    let page = &e.pages[0];
    let sys = &page.systems[0];
    let (top, _) = tab_of(sys).unwrap();
    let ts = texts(&page.list);
    let count = |w: &str| ts.iter().filter(|t| t.0 == w).count();
    // P.M., H, P and the bend's amount once each, over the tab (between the staves).
    for w in ["P.M.", "H", "P", "full"] {
        assert_eq!(count(w), 1, "{w}: {ts:?}");
        let y = ts.iter().find(|t| t.0 == w).unwrap().2;
        assert!(y < top && y > sys.staff_tops[0] + 4.0, "{w} at {y}");
    }
    assert!(page
        .list
        .items
        .iter()
        .any(|i| matches!(i, Item::Dashed { y0, .. } if *y0 < top)));
    // The hammer-on's and pull-off's arcs on the low E; the bend's curve.
    let curves: Vec<[[f32; 2]; 4]> = page
        .list
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Curve { p, .. } if p[0][1] > top - 2.0 => Some(*p),
            _ => None,
        })
        .collect();
    assert_eq!(curves.len(), 3, "two arcs and a bend: {curves:?}");
    // The strums' arrows, down (pointing up) then up (pointing down); the bend's arrow.
    assert_eq!(glyph_count(&page.list, Glyph::ArrowheadBlackUp), 2);
    assert_eq!(glyph_count(&page.list, Glyph::ArrowheadBlackDown), 1);
    // Vibrato's wave over the held note; the TAB clef; the bracket.
    assert!(glyph_count(&page.list, Glyph::GuitarVibratoStroke) >= 2);
    assert_eq!(glyph_count(&page.list, Glyph::SixStringTabClef), 1);
    assert_eq!(glyph_count(&page.list, Glyph::BracketTop), 1);
    assert_eq!(glyph_count(&page.list, Glyph::BracketBottom), 1);
    assert!(!page
        .list
        .items
        .iter()
        .any(|i| matches!(i, Item::Brace { .. })));
    // The slide's straight line between 5 and 7 rises.
    let fs = frets(&page.list);
    let x5 = fs.iter().find(|f| f.3 == 20).unwrap().1;
    let x7 = fs.iter().find(|f| f.3 == 21).unwrap().1;
    assert!(page.list.items.iter().any(|i| matches!(i,
        Item::Line { x0, y0, x1, y1, owner: None, .. }
            if *x0 > x5 && *x1 < x7 && y1 < y0 && (y0 - top).abs() < 1.0)));
}

#[test]
fn the_staff_alone_keeps_the_guitar_words_and_draws_no_tab() {
    let mut p = samples::guitar();
    p.parts[0].settings.tab_staff = Some(TabStaff::Staff);
    let e = engraved(&p, format_wrap());
    let page = &e.pages[0];
    assert!(page.systems.iter().all(|s| s.tab_lines == vec![None]));
    assert!(frets(&page.list).is_empty());
    assert_eq!(
        texts(&page.list).iter().filter(|t| t.0 == "P.M.").count(),
        1
    );
    assert_eq!(glyph_count(&page.list, Glyph::SixStringTabClef), 0);
}

#[test]
fn a_bass_written_as_tab_alone_has_four_strings_and_no_staff() {
    let p = samples::bass_tab();
    for format in [format_wrap(), Format::Continuous] {
        let e = engraved(&p, format);
        let page = &e.pages[0];
        for s in &page.systems {
            assert_eq!(s.tab_lines, vec![Some(4)]);
        }
        assert_eq!(glyph_count(&page.list, Glyph::FourStringTabClef), 1);
        assert!(!page.list.items.iter().any(
            |i| matches!(i, Item::Glyph { glyph, .. } if glyph.name().starts_with("notehead"))
        ));
        let fs = frets(&page.list);
        assert_eq!(fs.len(), p.parts[0].notes.len());
        // E1 open on the fourth string, the B under it on the third string's second fret.
        let top = page.systems[0].staff_tops[0];
        let s_of = |f: &(String, f32, f32, u64)| {
            ((f.2 - FRET_SIZE * FIGURE_HEIGHT / 2.0 - top) / GAP).round() as u8 + 1
        };
        assert_eq!((fs[0].0.as_str(), s_of(&fs[0])), ("0", 4));
        assert_eq!((fs[3].0.as_str(), s_of(&fs[3])), ("2", 3));
        // A click on a number finds its note.
        let (t, x, y, id) = &fs[1];
        let b = fret_box(t, *x, *y);
        assert_eq!(page.list.note_at(*x, (b[1] + b[3]) / 2.0, 0.5), Some(*id));
    }
}

#[test]
fn the_pdf_carries_both_staves() {
    let p = samples::guitar();
    let score = score_of(&p);
    let e = engrave(
        &score,
        &LayoutOptions {
            format: Format::Pages(cantus_score::layout::Paper::A4),
            text: measure(),
            header: true,
        },
    );
    assert_eq!(e.pages[0].systems[0].tab_lines, vec![None, Some(6)]);
    let faces = TextFaces {
        regular: REGULAR,
        bold: BOLD,
        italic: ITALIC,
    };
    let pdf = cantus_score::pdf::write(&e, &cantus_score::layout::Paper::A4, faces, "Guitar", "")
        .unwrap();
    assert!(pdf.starts_with(b"%PDF-"));
    // The numbers and the marks' words are set in the text face: an independent reader
    // (lopdf) finds them again through the ToUnicode maps.
    let doc = lopdf::Document::load_mem(&pdf).expect("lopdf reads it");
    let text = doc.extract_text(&[1]).unwrap_or_default();
    for w in ["<12>", "(3)", "P.M.", "full", "x"] {
        assert!(text.contains(w), "{w} in {text:?}");
    }
    // Every note's number, and the held note's continuation.
    assert_eq!(frets(&e.pages[0].list).len(), p.parts[0].notes.len() + 1);
}

// ---------------------------------------------------------------------------------------
// MusicXML: the linked tab staff, written and read.

fn outside(name: &str) -> String {
    let p = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("outside")
        .join(name);
    std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
}

/// Cantus writes the imported parts again, each written as the file wrote it (its tab
/// staff, its tuning, its notes' techniques), and the XML it wrote.
fn again(i: &Imported) -> (String, Imported) {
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
        .map(|p| PartSource {
            name: p.name.clone(),
            notes: p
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
                .collect(),
            settings: ScoreSettings {
                tab: p.tab.clone(),
                tab_staff: p.tab_staff,
                ..Default::default()
            },
            techs: p
                .notes
                .iter()
                .enumerate()
                .filter_map(|(k, n)| n.tech.map(|t| (k as u64 + 1, t)))
                .collect(),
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
    let back = musicxml_in::read(&xml).unwrap_or_else(|e| panic!("{e}:\n{xml}"));
    (xml, back)
}

/// A note as read: start, length, pitch, techniques.
type Played = (i64, i64, u8, Option<NoteTech>);

/// Every note: start, length, pitch, techniques (with its string). A note written twice at
/// once on one string (71e's fourth part strikes its open A twice in one chord) is one
/// sound: a staff shows it once, and so does Cantus.
fn notes_of(i: &Imported) -> Vec<Vec<Played>> {
    i.parts
        .iter()
        .map(|p| {
            let mut v: Vec<_> = p
                .notes
                .iter()
                .map(|n| {
                    (
                        n.start,
                        n.len,
                        n.pitch,
                        n.tech.and_then(NoteTech::non_empty),
                    )
                })
                .collect();
            v.sort_by_key(|n| (n.0, n.2));
            v.dedup();
            v
        })
        .collect()
}

#[test]
fn the_w3c_tab_staves_read_as_tab_alone_and_come_back_whole() {
    let i = musicxml_in::read(&outside("71e-TabStaves.musicxml")).unwrap();
    assert!(i.parts.len() >= 5);
    for p in &i.parts {
        assert_eq!(p.tab_staff, Some(TabStaff::TabOnly), "{}", p.name);
        assert!(p.tab.is_some(), "{}", p.name);
    }
    let (xml, back) = again(&i);
    assert!(!xml.contains("<staves>"), "one staff each");
    assert_eq!(xml.matches("<sign>TAB</sign>").count(), i.parts.len());
    assert!(xml.contains("<staff-lines>6</staff-lines>"));
    assert!(
        xml.contains("<staff-lines>4</staff-lines>"),
        "the bass's four"
    );
    for (a, b) in i.parts.iter().zip(&back.parts) {
        assert_eq!(b.tab_staff, Some(TabStaff::TabOnly));
        assert_eq!(a.tab, b.tab, "{}'s tuning", a.name);
    }
    same_notes(&notes_of(&back), &notes_of(&i), "71e");
}

/// The same notes, part by part — the first difference named.
fn same_notes(got: &[Vec<Played>], want: &[Vec<Played>], what: &str) {
    assert_eq!(got.len(), want.len(), "{what}: parts");
    for (k, (g, w)) in got.iter().zip(want).enumerate() {
        for (a, b) in g.iter().zip(w) {
            assert_eq!(
                a,
                b,
                "{what}, part {k}: {:?} / {:?}",
                (a.0, a.1, a.2, a.3.map(|t| (t.words(), t.string))),
                (b.0, b.1, b.2, b.3.map(|t| (t.words(), t.string)))
            );
        }
        assert_eq!(g.len(), w.len(), "{what}, part {k}: notes");
    }
}

fn linked_round_trip(name: &str) {
    let i = musicxml_in::read(&outside(name)).unwrap();
    assert_eq!(i.parts[0].tab_staff, Some(TabStaff::StaffAndTab), "{name}");
    let (xml, back) = again(&i);
    assert!(xml.contains("<staves>2</staves>"), "{name}");
    assert!(xml.contains("<clef number=\"2\">\n          <sign>TAB</sign>"));
    assert!(xml.contains("<staff-details number=\"2\">\n          <staff-lines>6</staff-lines>"));
    // Every note written twice, the tab's with its string and fret.
    let on_tab = xml
        .split("<note")
        .filter(|n| n.contains("<staff>2</staff>") && n.contains("<pitch>"))
        .collect::<Vec<_>>();
    assert!(!on_tab.is_empty());
    assert!(on_tab
        .iter()
        .all(|n| n.contains("<string>") && n.contains("<fret>")));
    assert_eq!(back.parts[0].tab_staff, Some(TabStaff::StaffAndTab));
    assert_eq!(back.parts[0].tab, i.parts[0].tab);
    same_notes(&notes_of(&back), &notes_of(&i), name);
}

#[test]
fn musescore_tab_exports_round_trip() {
    // A staff with its linked tab (MuseScore's hammer-ons and pull-offs).
    linked_round_trip("testHammerPull.xml");
    // A tab alone (MuseScore's bends).
    let i = musicxml_in::read(&outside("testGuitarBends_ref.xml")).unwrap();
    assert_eq!(i.parts[0].tab_staff, Some(TabStaff::TabOnly));
    let (xml, back) = again(&i);
    assert!(!xml.contains("<staves>"));
    assert!(xml.contains("<sign>TAB</sign>"));
    assert_eq!(back.parts[0].tab_staff, Some(TabStaff::TabOnly));
    same_notes(&notes_of(&back), &notes_of(&i), "bends");
}

#[test]
fn cantus_guitar_part_writes_its_linked_tab_and_reads_back_the_same() {
    let p = samples::guitar();
    let score = score_of(&p);
    let xml = musicxml::write(
        &score,
        &XmlOptions {
            software: "Cantus".into(),
            date: None,
        },
    );
    let back = musicxml_in::read(&xml).unwrap();
    let part = &back.parts[0];
    assert_eq!(part.tab_staff, Some(TabStaff::StaffAndTab));
    assert_eq!(part.tab, p.parts[0].settings.tab);
    // The notes once each (the held note's tie on the tab is not a second note).
    let mut want: Vec<(i64, i64, u8)> = p.parts[0]
        .notes
        .iter()
        .map(|n| (n.start, n.len, n.pitch))
        .collect();
    want.sort_by_key(|n| (n.0, n.2));
    let mut got: Vec<(i64, i64, u8)> = part
        .notes
        .iter()
        .map(|n| (n.start, n.len, n.pitch))
        .collect();
    got.sort_by_key(|n| (n.0, n.2));
    assert_eq!(got, want);
    // Each note's string is the one the tab staff drew.
    let e = engraved(&p, format_wrap());
    let top = tab_of(&e.pages[0].systems[0]).unwrap().0;
    for f in frets(&e.pages[0].list)
        .iter()
        .filter(|f| !f.0.starts_with('('))
    {
        let s = ((f.2 - FRET_SIZE * FIGURE_HEIGHT / 2.0 - top) / GAP).round() as u8 + 1;
        let src = p.parts[0].notes.iter().find(|n| n.id == f.3).unwrap();
        let read = part
            .notes
            .iter()
            .find(|n| n.start == src.start && n.pitch == src.pitch)
            .unwrap();
        assert_eq!(read.tech.and_then(|t| t.string), Some(s), "{f:?}");
    }
    // A staff alone writes no tab staff; the tab alone no staff.
    for (shown, staves, tab_clefs) in [(TabStaff::Staff, false, 0), (TabStaff::TabOnly, false, 1)] {
        let mut q = samples::guitar();
        q.parts[0].settings.tab_staff = Some(shown);
        let xml = musicxml::write(&score_of(&q), &XmlOptions::default());
        assert_eq!(xml.contains("<staves>"), staves);
        assert_eq!(xml.matches("<sign>TAB</sign>").count(), tab_clefs);
        let back = musicxml_in::read(&xml).unwrap();
        assert_eq!(back.parts[0].tab_staff, Some(shown));
    }
}

#[test]
fn a_strum_spread_by_the_strum_tool_reads_as_one_chord() {
    // The strum tool spreads a chord's notes over up to a thirty-second (each string a few
    // ticks after the last): the staff and the tab still show one chord, nothing tied.
    let mut p = samples::guitar();
    for (k, n) in p.parts[0]
        .notes
        .iter_mut()
        .filter(|n| (9..=14).contains(&n.id))
        .enumerate()
    {
        let d = k as i64 * 22;
        n.start += d;
        n.len -= d;
    }
    let e = engraved(&p, format_wrap());
    let list = &e.pages[0].list;
    let xs: Vec<i64> = list
        .items
        .iter()
        .filter_map(|i| match i {
            Item::Glyph {
                glyph,
                x,
                owner: Some(o),
                ..
            } if (9..=14).contains(o) && glyph.name().starts_with("notehead") => {
                Some((x * 100.0).round() as i64)
            }
            _ => None,
        })
        .collect();
    assert_eq!(xs.len(), 6, "one head each: {xs:?}");
    let fs = frets(list);
    let chord: Vec<&(String, f32, f32, u64)> =
        fs.iter().filter(|f| (9..=14).contains(&f.3)).collect();
    assert_eq!(chord.len(), 6);
    assert!(chord
        .iter()
        .all(|f| (f.1 - chord[0].1).abs() < 1e-4 && !f.0.starts_with('(')));
}
