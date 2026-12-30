//! r51:conductor (ADR 0202, public issue #4) — several parts as one conductor's score: the
//! sections' brackets and bar lines, the short names, slurs from the Legato technique, and
//! that a part's own score engraves as it did.

#[path = "../examples/raster/mod.rs"]
#[allow(dead_code)]
mod raster;

use cantus_score::build::{build, Builder, Song};
use cantus_score::conductor::{arrange, Order, Section};
use cantus_score::display::{Anchor, Item};
use cantus_score::layout::slurs::{self, Slur};
use cantus_score::layout::{engrave, Engraved, Format, LayoutOptions, Paper};
use cantus_score::model::Clef;
use cantus_score::text::TextMeasure;
use cantus_score::{samples, Glyph, Score};

fn score(p: &samples::Passage) -> Score {
    let song = Song {
        title: p.title.into(),
        composer: "Cantus".into(),
        tempo: &p.tempo,
        key: p.key,
    };
    build(&song, &p.parts, None)
}

fn engraved(s: &Score, format: Format) -> Engraved {
    engrave(
        s,
        &LayoutOptions {
            format,
            text: TextMeasure::new(Some(raster::faces())),
            header: matches!(format, Format::Pages(_)),
        },
    )
}

fn conductor() -> Score {
    let mut s = score(&samples::ensemble());
    arrange(&mut s, &[], Order::Song);
    s
}

const WRAP: Format = Format::Wrap { width: 150.0 };

#[test]
fn the_ensemble_matches_its_golden() {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/golden");
    for (kind, format) in [("wrap", WRAP), ("a4", Format::Pages(Paper::A4))] {
        let got = engraved(&conductor(), format).dump();
        let path = dir.join(format!("ensemble-{kind}.txt"));
        if std::env::var_os("CANTUS_SCORE_BLESS").is_some() {
            std::fs::write(&path, &got).unwrap();
            continue;
        }
        let want = std::fs::read_to_string(&path)
            .expect("bless with CANTUS_SCORE_BLESS=1")
            .replace("\r\n", "\n");
        assert!(want == got, "{} differs", path.display());
    }
}

/// Unarranged, the parts stack as the song's PDF always wrote them: no bracket, no joined
/// bar line, no short name.
#[test]
fn a_score_nothing_arranged_has_no_brackets() {
    let e = engraved(&score(&samples::ensemble()), WRAP);
    assert!(!e.pages[0].list.items.iter().any(|i| matches!(
        i,
        Item::Glyph {
            glyph: Glyph::BracketTop,
            ..
        }
    ) || matches!(i, Item::Text { text, .. } if text == "Vln. I")));
}

#[test]
fn sections_are_bracketed_with_their_bar_lines_and_later_systems_named_short() {
    let e = engraved(&conductor(), WRAP);
    let page = &e.pages[0];
    assert!(page.systems.len() > 1, "wrapped");
    let texts = |s: &str| {
        page.list
            .items
            .iter()
            .filter(|i| matches!(i, Item::Text { text, .. } if text == s))
            .count()
    };
    assert_eq!(
        (texts("Violines I"), texts("Vln. I")),
        (1, page.systems.len() - 1)
    );
    let tops = page
        .list
        .items
        .iter()
        .filter(|i| {
            matches!(
                i,
                Item::Glyph {
                    glyph: Glyph::BracketTop,
                    ..
                }
            )
        })
        .count();
    assert_eq!(
        tops,
        page.systems.len(),
        "one bracket a system: the strings"
    );
    for sys in &page.systems {
        // The strings' bar lines run from the violins to the basses; the piano's its own.
        let (top, bottom) = (sys.staff_tops[0], sys.staff_tops[4] + 4.0);
        let lines = |y0: f32, y1: f32| {
            page.list
                .items
                .iter()
                .filter(|i| {
                    matches!(i, Item::Line { x0, x1, y0: a, y1: b, w, .. }
                    if x0 == x1 && *w < 0.2 && *x0 > sys.x0 + 1.0
                        && (a - y0).abs() < 1e-3 && (b - y1).abs() < 1e-3)
                })
                .count()
        };
        let bars = sys.last_bar - sys.first_bar + 1;
        assert!(lines(top, bottom) >= bars, "the strings' bar lines");
        assert!(lines(sys.staff_tops[5], sys.bottom) >= bars, "the piano's");
        // Names and brackets stay on the page.
        let measure = TextMeasure::new(Some(raster::faces()));
        for i in &page.list.items {
            let left = match i {
                // A text's own bounds are an estimate: measured here.
                Item::Text {
                    text,
                    x,
                    size,
                    face,
                    anchor: Anchor::Right,
                    ..
                } => x - measure.width(text, *size, *face),
                _ => i.bounds()[0],
            };
            assert!(left > 0.0, "{i:?} starts off the page");
        }
    }
}

/// The systems' items are the page's, in order: what a painter skips by.
#[test]
fn each_system_knows_its_items() {
    let page = &engraved(&conductor(), Format::Wrap { width: 90.0 }).pages[0];
    let mut at = 0;
    for s in &page.systems {
        assert_eq!(s.items.0, at);
        at = s.items.1;
        // Its first staff's top line is among them.
        assert!(page.list.items[s.items.0..s.items.1].iter().any(
            |i| matches!(i, Item::Line { y0, y1, .. } if y0 == y1 && (y0 - s.top).abs() < 1e-3)
        ));
    }
    assert_eq!(at, page.list.items.len());
}

#[test]
fn slurs_follow_the_legato_technique() {
    let s = conductor();
    let of = |k: usize| slurs::of(&s.parts[k].staves[0], &s.parts[k].techs);
    // Violins I: four two-bar phrases, each from its bow to the next.
    assert_eq!(of(0).len(), 4);
    assert_eq!(
        of(0)[0],
        Slur {
            from: (0, 0, 0),
            to: (1, 0, 2)
        }
    );
    // Violas: two to a bar, the last bar's one note alone.
    assert_eq!(of(2).len(), 14);
    // Pizzicato basses and the piano: none.
    assert!(of(4).is_empty() && of(5).is_empty());
    // A repeated pitch is struck again: never under a slur, which would read as a tie.
    let v2 = of(1);
    assert!(v2.iter().all(|s| s.from != s.to));
}

/// *pizz.* is said once, however many systems it runs through, and a plain note after it
/// says *arco*.
#[test]
fn a_run_of_pizzicato_is_said_once_and_ended() {
    for format in [WRAP, Format::Wrap { width: 60.0 }, Format::Continuous] {
        let e = engraved(&conductor(), format);
        let said = |w: &str| {
            let items = &e.pages[0].list.items;
            let is = |i: &&Item| matches!(i, Item::Text { text, .. } if text == w);
            items.iter().filter(is).count()
        };
        assert_eq!((said("pizz."), said("arco")), (1, 1), "{format:?}");
    }
}

/// A piano's dynamics stand between its staves, over the right hand's rest too.
#[test]
fn a_pianos_dynamics_stand_between_its_staves() {
    let s = conductor();
    let marks = |k: usize| {
        let bars = &s.parts[5].staves[k].bars;
        bars.iter()
            .flat_map(|b| &b.voices)
            .flat_map(|v| &v.events)
            .filter(|e| e.dynamic.is_some())
            .count()
    };
    assert!(marks(0) >= 4);
    assert_eq!(marks(1), 0);
}

/// Every slur clears the heads it covers, and both halves of one a system breaks are drawn.
#[test]
fn slurs_clear_the_notes_under_them() {
    for format in [WRAP, Format::Wrap { width: 70.0 }, Format::Continuous] {
        let e = engraved(&conductor(), format);
        let list = &e.pages[0].list;
        let heads: Vec<[f32; 4]> = list
            .items
            .iter()
            .filter(|i| {
                matches!(
                    i,
                    Item::Glyph {
                        glyph: Glyph::NoteheadBlack | Glyph::NoteheadHalf,
                        ..
                    }
                )
            })
            .map(|i| i.bounds())
            .collect();
        let mut seen = 0;
        for it in &list.items {
            let Item::Curve { p, owner: None, .. } = it else {
                continue;
            };
            seen += 1;
            for i in 0..=60 {
                let t = i as f32 / 60.0;
                let u = 1.0 - t;
                let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
                let at = |k: usize| (0..4).map(|j| w[j] * p[j][k]).sum::<f32>();
                let (x, y) = (at(0), at(1));
                let hit = heads
                    .iter()
                    .find(|b| x > b[0] && x < b[2] && y > b[1] - 0.05 && y < b[3] + 0.05);
                assert!(
                    hit.is_none(),
                    "{format:?}: a slur at {x} {y} crosses {hit:?}"
                );
            }
        }
        assert!(seen >= 4 + 14, "{format:?}: {seen} slurs");
    }
}

/// After an edit only the parts it touched are read again, and the score is the one a whole
/// build gives.
#[test]
fn the_builder_reads_again_only_what_changed() {
    let p = samples::ensemble();
    let song = Song {
        title: p.title.into(),
        composer: "Cantus".into(),
        tempo: &p.tempo,
        key: p.key,
    };
    let mut b = Builder::default();
    let mut parts = p.parts.clone();
    assert!(b.build(&song, parts.clone(), None) == build(&song, &parts, None));
    assert_eq!(b.read, parts.len());
    // Nothing changed.
    assert!(b.build(&song, parts.clone(), None) == build(&song, &parts, None));
    assert_eq!(b.read, 0);
    // One note a step up.
    parts[1].notes[0].pitch += 1;
    assert!(b.build(&song, parts.clone(), None) == build(&song, &parts, None));
    assert_eq!(b.read, 1);
    // A part taken out, and two that change places.
    parts.remove(0);
    parts.swap(0, 2);
    assert!(b.build(&song, parts.clone(), None) == build(&song, &parts, None));
    assert_eq!(b.read, 0);
    // The key, the metre and the range are every part's.
    let g = Song {
        key: Some(cantus_core::Key::new(7, cantus_core::ScaleKind::Major)),
        title: song.title.clone(),
        composer: song.composer.clone(),
        tempo: song.tempo,
    };
    assert!(b.build(&g, parts.clone(), None) == build(&g, &parts, None));
    assert_eq!(b.read, parts.len());
    let half = Some((0, 4 * 4 * 960));
    assert!(b.build(&g, parts.clone(), half) == build(&g, &parts, half));
    assert_eq!(b.read, parts.len());
    // An edit that makes the piece a bar longer changes every part's rests.
    let last = parts[0]
        .notes
        .iter()
        .map(|n| n.start + n.len)
        .max()
        .unwrap();
    let whole = b.build(&g, parts.clone(), None).bars.len();
    parts[0].notes.last_mut().unwrap().start = last + 4 * 960;
    let longer = b.build(&g, parts.clone(), None);
    assert!(longer.bars.len() > whole);
    assert!(longer == build(&g, &parts, None));
}

/// The ranges a painter takes for a window hold every item whose ink is in it, in order, and
/// leave out the systems that are not.
#[test]
fn a_window_takes_the_systems_whose_ink_it_shows() {
    let e = engraved(&conductor(), WRAP);
    let page = &e.pages[0];
    assert!(page.systems.len() > 1, "one system proves nothing");
    let all = page.list.items.len();
    for (y0, y1) in [
        (-1.0e6, 1.0e6),
        (0.0, 5.0),
        (page.systems[1].top, page.systems[1].top + 1.0),
        (page.systems[0].bottom + 1.0, page.systems[0].bottom + 3.0),
        (1.0e6, 2.0e6),
    ] {
        let ranges = page.visible(y0, y1);
        assert!(ranges.windows(2).all(|w| w[0].end < w[1].start), "in order");
        let taken = |i: usize| ranges.iter().any(|r| r.contains(&i));
        for (i, it) in page.list.items.iter().enumerate() {
            let b = it.bounds();
            assert!(b[3] < y0 || b[1] > y1 || taken(i), "item {i} left out");
        }
    }
    let of = |y0, y1| page.visible(y0, y1).iter().map(|r| r.len()).sum::<usize>();
    assert_eq!(of(-1.0e6, 1.0e6), all);
    let first = of(page.systems[0].top, page.systems[0].top + 1.0);
    assert!(first < all, "the second system was not skipped");
}

/// A box takes the heads it touches on every staff, once each, whichever corner it began at.
#[test]
fn a_box_takes_heads_across_the_staves() {
    let e = engraved(&conductor(), WRAP);
    let page = &e.pages[0];
    let s = &page.systems[0];
    let every = page
        .list
        .notes_in((s.x0 - 50.0, s.top - 20.0), (s.x1 + 50.0, s.bottom + 20.0));
    let mut parts: Vec<u64> = every.iter().map(|id| id / 1000).collect();
    parts.dedup();
    parts.sort_unstable();
    parts.dedup();
    assert!(parts.len() >= 5, "heads of {parts:?} only");
    let once: std::collections::HashSet<_> = every.iter().collect();
    assert_eq!(once.len(), every.len());
    // A box round one head: that note.
    let id = every[every.len() / 2];
    let b = page
        .list
        .of_note(id)
        .find(|i| {
            matches!(
                i,
                Item::Glyph {
                    glyph: Glyph::NoteheadBlack | Glyph::NoteheadHalf | Glyph::NoteheadWhole,
                    ..
                }
            )
        })
        .unwrap()
        .bounds();
    let (cx, cy) = ((b[0] + b[2]) / 2.0, (b[1] + b[3]) / 2.0);
    let (p, q) = ((cx - 0.05, cy - 0.05), (cx + 0.05, cy + 0.05));
    assert!(page.list.notes_in(p, q).contains(&id));
    assert_eq!(page.list.notes_in(p, q), page.list.notes_in(q, p));
    assert!(page
        .list
        .notes_in((-90.0, -90.0), (-80.0, -80.0))
        .is_empty());
}

/// A keyboard inside a bracketed section (two staves of one part among the strings): its
/// brace stands next to its staves, the section's bracket outside it, the names outside both.
#[test]
fn a_brace_inside_a_section_stands_within_its_bracket() {
    let mut s = score(&samples::ensemble());
    s.parts.truncate(6);
    arrange(&mut s, &[Some(Section::Strings); 6], Order::Song);
    s.groups[0].last = 5;
    let e = engraved(&s, WRAP);
    let page = &e.pages[0];
    for sys in &page.systems {
        let inside = |i: &&Item| {
            let b = i.bounds();
            b[3] > sys.top - 1.0 && b[1] < sys.bottom + 1.0
        };
        let items = page.list.items.iter().filter(inside);
        let brace = items.clone().find(|i| matches!(i, Item::Brace { .. }));
        let brace = brace.expect("a brace").bounds();
        assert!(brace[2] < sys.x0, "clear of the staves");
        let thick = |i: &&Item| matches!(i, Item::Line { x0, x1, w, .. } if x0 == x1 && *w > 0.4 && *x0 < sys.x0);
        let bracket = items.clone().find(thick).expect("a bracket").bounds();
        assert!(bracket[2] < brace[0], "{bracket:?} against {brace:?}");
        for i in items {
            if let Item::Text {
                x,
                anchor: Anchor::Right,
                ..
            } = i
            {
                assert!(*x < bracket[0], "a name over the bracket");
            }
        }
    }
}

fn of_glyph(page: &cantus_score::layout::Page, is: impl Fn(Glyph) -> bool) -> Vec<[f32; 4]> {
    page.list
        .items
        .iter()
        .filter(|i| matches!(i, Item::Glyph { glyph, .. } if is(*glyph)))
        .map(|i| i.bounds())
        .collect()
}

fn is_dynamic(g: Glyph) -> bool {
    g.name().starts_with("dynamic")
}

/// Gould, *Behind Bars*: a dynamic is centred on its note, clear of the bar line; those of a
/// staff read along one line; a keyboard's stand between its staves.
#[test]
fn dynamics_stand_where_a_player_looks_for_them() {
    for format in [WRAP, Format::Wrap { width: 201.0 }] {
        let e = engraved(&conductor(), format);
        let page = &e.pages[0];
        let marks = of_glyph(page, is_dynamic);
        let heads = of_glyph(page, |g| g.name().starts_with("notehead"));
        let bars: Vec<[f32; 4]> = page
            .list
            .items
            .iter()
            .filter(|i| matches!(i, Item::Line { x0, x1, y0, y1, owner: None, w, .. } if x0 == x1 && *w < 0.2 && y1 - y0 > 3.9))
            .map(|i| i.bounds())
            .collect();
        for sys in &page.systems {
            for (si, top) in sys.staff_tops.iter().enumerate() {
                let next = sys
                    .staff_tops
                    .get(si + 1)
                    .copied()
                    .unwrap_or(sys.bottom + 8.0);
                let here = |b: &&[f32; 4]| b[1] > top + 4.0 && b[3] < next;
                let row: Vec<&[f32; 4]> = marks.iter().filter(here).collect();
                if row.is_empty() {
                    continue;
                }
                // `f` hangs lower than `p`: by the middle of the letters.
                let mid = |b: &[f32; 4]| (b[1] + b[3]) / 2.0;
                let (lo, hi) = row.iter().fold((f32::MAX, f32::MIN), |(a, z), b| {
                    (a.min(mid(b)), z.max(mid(b)))
                });
                assert!(hi - lo < 1.0, "staff {si}: {lo} to {hi}");
                for b in &row {
                    let cx = (b[0] + b[2]) / 2.0;
                    let near = heads
                        .iter()
                        .filter(|h| h[1] > top - 6.0 && h[3] < next + 6.0)
                        .map(|h| ((h[0] + h[2]) / 2.0 - cx).abs())
                        .fold(f32::MAX, f32::min);
                    assert!(near < 0.5, "staff {si}: {near} off its note");
                    for l in &bars {
                        let apart = l[2] < b[0] - 0.15 || l[0] > b[2] + 0.15;
                        assert!(apart || l[3] < b[1] || l[1] > b[3], "{b:?} on {l:?}");
                    }
                }
                if si == 5 {
                    let middle = (top + 4.0 + next) / 2.0;
                    for b in &row {
                        assert!(
                            (mid(b) - middle).abs() < 1.6,
                            "{b:?} is not between the hands"
                        );
                    }
                }
            }
        }
    }
}

/// The tempo stands over the time signature, and over whatever the first note carries.
#[test]
fn the_tempo_is_over_the_time_signature() {
    let e = engraved(&conductor(), WRAP);
    let page = &e.pages[0];
    let note = of_glyph(page, |g| g == Glyph::MetNoteQuarterUp)[0];
    let sig = of_glyph(page, |g| g == Glyph::time_digit(4))[0];
    assert!((note[0] - sig[0]).abs() < 0.3, "{note:?} over {sig:?}");
    let bow = of_glyph(page, |g| g.name().starts_with("strings"))[0];
    assert!(note[3] < bow[1], "{note:?} on the bow {bow:?}");
}

/// A slur's tip lying along a staff line reads as a thick line, not as a slur.
#[test]
fn slurs_end_in_the_white() {
    let e = engraved(&conductor(), Format::Wrap { width: 201.0 });
    let page = &e.pages[0];
    let lines: Vec<f32> = page
        .systems
        .iter()
        .flat_map(|s| &s.staff_tops)
        .flat_map(|t| (0..5).map(move |k| t + k as f32))
        .collect();
    let mut tips = 0;
    for i in &page.list.items {
        if let Item::Curve { p, owner: None, .. } = i {
            for y in [p[0][1], p[3][1]] {
                tips += 1;
                let off = lines.iter().map(|l| (l - y).abs()).fold(f32::MAX, f32::min);
                assert!(off > 0.2, "a tip at {y} is {off} from a line");
            }
        }
    }
    assert!(tips > 30);
}

/// The names never take the staves' room: a narrow page starts with the short ones, a long
/// name goes on two lines, and one no page could hold is cut with an ellipsis.
#[test]
fn names_leave_the_staves_their_room() {
    let measure = TextMeasure::new(Some(raster::faces()));
    let names = |s: &Score, width: f32| -> Vec<(String, f32)> {
        let e = engraved(s, Format::Wrap { width });
        let page = &e.pages[0];
        let first = page.systems[0].bottom;
        page.list
            .items
            .iter()
            .filter_map(|i| match i {
                Item::Text {
                    text,
                    x,
                    y,
                    size,
                    face,
                    anchor: Anchor::Right,
                } if *y < first => {
                    let left = x - measure.width(text, *size, *face);
                    assert!(left > 0.0, "{text} starts at {left}");
                    Some((text.clone(), page.systems[0].x0))
                }
                _ => None,
            })
            .collect()
    };
    let mut s = conductor();
    let wide = names(&s, 201.0);
    assert_eq!(wide[0].0, "Violines I");
    let narrow = names(&s, 92.0);
    assert_eq!(narrow[0].0, "Vln. I");
    assert!(narrow[0].1 < 14.0, "the staves start at {}", narrow[0].1);
    s.parts[0].name = "Violines primeros con sordina en divisi".into();
    s.parts[1].name = "Donaudampfschifffahrtselektrizitätenhauptbetriebswerk".into();
    let long: Vec<String> = names(&s, 201.0).into_iter().map(|n| n.0).collect();
    let lines = ["Violines primeros", "con sordina en divisi"];
    assert_eq!(long[..2], lines);
    assert!(
        long[2].ends_with('…') && long[2].chars().count() > 10,
        "{}",
        long[2]
    );
}

/// A flute in its everyday octave is read in the plain treble clef, ledger lines and all; a
/// piccolo written where it sounds gets the octave clef.
#[test]
fn a_flute_reads_the_plain_treble_clef() {
    let clef = |lo: u8, hi: u8| {
        let mut p = samples::ensemble();
        p.parts.truncate(1);
        for (i, n) in p.parts[0].notes.iter_mut().enumerate() {
            n.pitch = if i % 2 == 0 { lo } else { hi };
        }
        score(&p).parts[0].staves[0].clef
    };
    assert_eq!(clef(81, 86), Clef::Treble);
    assert_eq!(clef(90, 95), Clef::Treble8va);
}

/// The ensemble's dynamics, staff by staff and system by system, stand at one height: none of
/// its notes is low enough to push one alone out of its row.
#[test]
fn a_staffs_dynamics_are_one_row() {
    for width in [85.5, 150.0, 189.0, 201.0] {
        let e = engraved(&conductor(), Format::Wrap { width });
        let page = &e.pages[0];
        for sys in &page.systems {
            for (si, top) in sys.staff_tops.iter().enumerate() {
                let next = sys.staff_tops.get(si + 1).copied();
                let under = *top + 4.0..next.unwrap_or(sys.bottom + 8.0);
                let mut row: Vec<f32> = page
                    .list
                    .items
                    .iter()
                    .filter_map(|i| match i {
                        Item::Glyph { glyph, y, .. } if is_dynamic(*glyph) => Some(*y),
                        _ => None,
                    })
                    .filter(|y| under.contains(y))
                    .collect();
                row.dedup_by(|a, b| (*a - *b).abs() < 0.01);
                assert!(row.len() < 2, "width {width}, staff {si}: {row:?}");
            }
        }
    }
}

/// The marking a line of `(start, length, velocity)` in quarters gets, with its bar from 1.
fn levels(line: &[(i64, i64, u8)]) -> Vec<(usize, &'static str)> {
    use cantus_score::{build::PartSource, read::SourceNote};
    let song = samples::ensemble();
    let notes = line.iter().enumerate().map(|(i, &(s, l, velocity))| {
        let (start, len) = (s * 960, l * 960);
        SourceNote {
            id: i as u64 + 1,
            start,
            len,
            pitch: 69 + (i % 2) as u8,
            velocity,
        }
    });
    let part = PartSource {
        name: "Oboe".into(),
        notes: notes.collect(),
        settings: cantus_core::notation::ScoreSettings {
            dynamics: true,
            ..Default::default()
        },
        techs: Default::default(),
    };
    let s = score(&samples::Passage {
        parts: vec![part],
        ..song
    });
    marked(&s, 0)
}

fn marked(s: &Score, part: usize) -> Vec<(usize, &'static str)> {
    let mut out: Vec<(usize, &'static str)> = Vec::new();
    for st in &s.parts[part].staves {
        for (b, bar) in st.bars.iter().enumerate() {
            let events = bar.voices.iter().flat_map(|v| &v.events);
            out.extend(events.filter_map(|e| Some((b + 1, e.dynamic?.name()))));
        }
    }
    out
}

/// A level one step away is written when the next attack confirms it, or when the note that
/// holds it is long enough to be the level itself. A short note alone is an accent.
#[test]
fn a_level_held_by_one_long_note_is_written() {
    let run = |from: i64, n: i64, v: u8| (from..from + n).map(move |s| (s, 1, v));
    // A whole note before rests, and one at the end.
    assert_eq!(
        levels(&[(0, 4, 70), (4, 4, 54), (16, 4, 92), (20, 4, 92)]),
        [(1, "mp"), (2, "p"), (5, "f")]
    );
    assert_eq!(
        levels(&[(0, 4, 70), (4, 4, 70), (8, 4, 54)]).last(),
        Some(&(3, "p"))
    );
    // Held over a bar line, its written notes tied.
    let tied: Vec<_> = run(0, 7, 70).chain([(7, 4, 54)]).collect();
    assert_eq!(levels(&tied), [(1, "mp"), (2, "p")]);
    // Half a bar that ends the phrase; the same half with the line going on is an accent.
    let end: Vec<_> = run(0, 6, 70).chain([(6, 2, 54)]).collect();
    assert_eq!(levels(&end), [(1, "mp"), (2, "p")]);
    let on: Vec<_> = end.iter().copied().chain(run(8, 4, 70)).collect();
    assert_eq!(levels(&on), [(1, "mp")]);
    // One soft or loud quarter in a run, between rests, or last.
    let run_of = |k: i64, every: i64, n: i64| -> Vec<(i64, i64, u8)> {
        (0..n)
            .map(|i| (i * every, 1, if i == k { 54 } else { 70 }))
            .collect()
    };
    for line in [run_of(3, 1, 8), run_of(3, 2, 8), run_of(7, 1, 8)] {
        assert_eq!(levels(&line), [(1, "mp")], "{line:?}");
    }
    // Long notes played by hand around the border of two levels.
    let near = [57, 55, 58, 54, 57, 55];
    let near: Vec<_> = (0..6).map(|b| (b * 4, 4, near[b as usize])).collect();
    assert_eq!(levels(&near), [(1, "mp")]);
}

/// In the orchestra every part that comes down in bar 8 says so, whatever it plays there.
#[test]
fn every_part_that_comes_down_says_so() {
    let mut p = samples::ensemble();
    p.parts.extend(samples::winds());
    let s = score(&p);
    for (k, src) in p
        .parts
        .iter()
        .enumerate()
        .filter(|(_, x)| x.settings.dynamics)
    {
        let plays = |b: i64| src.notes.iter().any(|n| n.start / (4 * 960) == b);
        if plays(6) && plays(7) {
            assert!(
                marked(&s, k).contains(&(8, "p")),
                "{}: {:?}",
                src.name,
                marked(&s, k)
            );
        }
    }
}
