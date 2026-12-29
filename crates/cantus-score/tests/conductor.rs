//! r51:conductor (ADR 0202, public issue #4) — several parts as one conductor's score: the
//! sections' brackets and bar lines, the short names, slurs from the Legato technique, and
//! that a part's own score engraves as it did.

#[path = "../examples/raster/mod.rs"]
#[allow(dead_code)]
mod raster;

use cantus_score::build::{build, Song};
use cantus_score::conductor::{arrange, Order};
use cantus_score::display::{Anchor, Item};
use cantus_score::layout::slurs::{self, Slur};
use cantus_score::layout::{engrave, Engraved, Format, LayoutOptions, Paper};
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
