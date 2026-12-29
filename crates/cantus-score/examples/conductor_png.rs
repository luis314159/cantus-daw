//! r51:conductor — a conductor's score to look at, and what a big one costs.
//!
//! ```text
//! cargo run -p cantus-score --example conductor_png -- <out.png> <width> <px-per-space> \
//!     <ink rrggbb[aa]> <selected rrggbb[aa]> [option]… [first-last id selected]…
//! cargo run -p cantus-score --example conductor_png -- cost
//! ```
//!
//! `--orchestra` draws nineteen parts instead of six, `--long` gives two of them long names,
//! `--braced` puts the piano inside the strings' bracket, `--moved=<semitones>` moves the selected notes.
//!
//! The picture is `samples::ensemble` played twice, wrapped to `<width>` spaces on a transparent ground,
//! with `<out>.map.txt` beside it: each system's edges, staves and ticks, and the heads.

use cantus_score::build::{build, PartSource, Song};
use cantus_score::conductor::{arrange, Order};
use cantus_score::layout::{engrave, Format, LayoutOptions};
use cantus_score::samples;
use cantus_score::text::TextMeasure;
use std::fmt::Write as _;
use std::time::Instant;
use tiny_skia::Color;

mod raster;

fn colour(s: &str) -> Color {
    let v = u32::from_str_radix(s, 16).expect("rrggbb");
    let (v, a) = if s.len() > 6 {
        (v >> 8, v as u8)
    } else {
        (v, 255)
    };
    Color::from_rgba8((v >> 16) as u8, (v >> 8) as u8, v as u8, a)
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let text = TextMeasure::new(Some(raster::faces()));
    if args.first().is_some_and(|a| a == "cost") {
        return cost(&text);
    }
    let mut p = samples::ensemble();
    let has = |o: &str| args.iter().any(|a| a == o);
    let ranges: Vec<(u64, u64)> = args[5..]
        .iter()
        .filter(|a| !a.starts_with("--"))
        .filter_map(|a| a.split_once('-'))
        .map(|(a, b)| (a.parse().expect("id"), b.parse().expect("id")))
        .collect();
    let chosen = |id: u64| ranges.iter().any(|r| (r.0..=r.1).contains(&id));
    if has("--orchestra") {
        p.parts.truncate(5);
        p.parts.splice(0..0, winds());
    }
    if has("--long") {
        p.parts[0].name = "Violines primeros con sordina en divisi".into();
        p.parts[4].name = "Contrabajos de cinco cuerdas y violonchelos graves".into();
    }
    let moved = args.iter().find_map(|a| a.strip_prefix("--moved="));
    if let Some(by) = moved.map(|m| m.parse::<i32>().expect("semitones")) {
        for n in p.parts.iter_mut().flat_map(|p| &mut p.notes) {
            if chosen(n.id) {
                n.pitch = (n.pitch as i32 + by) as u8;
            }
        }
    }
    let song = Song {
        title: p.title.into(),
        composer: "Cantus".into(),
        tempo: &p.tempo,
        key: p.key,
    };
    let parts: Vec<PartSource> = p.parts.iter().map(|s| again(s, 2, 10_000)).collect();
    let mut score = build(&song, &parts, None);
    arrange(&mut score, &[], Order::Song);
    if has("--braced") {
        score.groups[0].last = score.parts.len() - 1;
    }
    let width: f32 = args[1].parse().expect("the width");
    let k: f32 = args[2].parse().expect("the scale");
    let format = if width > 0.0 {
        Format::Wrap { width }
    } else {
        Format::Continuous
    };
    let e = engrave(
        &score,
        &LayoutOptions {
            format,
            text: text.clone(),
            header: false,
        },
    );
    let (ink, sel) = (colour(&args[3]), colour(&args[4]));
    let list = &e.pages[0].list;
    raster::render_with(list, k, &text, Color::TRANSPARENT, &|o| {
        if o.is_some_and(chosen) {
            sel
        } else {
            ink
        }
    })
    .save_png(&args[0])
    .expect("the picture");
    let mut map = String::new();
    for s in &e.pages[0].systems {
        let _ = writeln!(map, "system {} {} {} {}", s.x0, s.x1, s.top, s.bottom);
        let _ = writeln!(map, "staves {:?}", s.staff_tops);
        let _ = writeln!(map, "ticks {:?}", s.ticks);
        let bars = &score.bars[s.first_bar..=s.last_bar];
        let _ = writeln!(
            map,
            "bars {:?}",
            bars.iter().map(|b| b.start).collect::<Vec<_>>()
        );
        let _ = writeln!(map, "ink {} {}", s.ink.0, s.ink.1);
    }
    for it in &list.items {
        if let cantus_score::Item::Glyph {
            glyph,
            owner: Some(id),
            ..
        } = it
        {
            if glyph.name().starts_with("notehead") {
                let _ = writeln!(map, "head {id} {:?}", it.bounds());
            }
        }
    }
    std::fs::write(format!("{}.map.txt", args[0]), map).expect("the map");
}

/// Fourteen parts of winds, brass, timpani and harp over the strings' harmony.
fn winds() -> Vec<PartSource> {
    use cantus_core::notation::ScoreSettings;
    use cantus_core::play_profile::{tech, NoteTech};
    use cantus_score::read::SourceNote;
    const Q: i64 = 960;
    const D: [u8; 3] = [2, 6, 9];
    const G: [u8; 3] = [7, 11, 2];
    const A: [u8; 3] = [9, 1, 4];
    let chords = [D, [11, 2, 6], G, A, D, G, A, D];
    // The chord's note nearest `to`.
    let near = |bar: usize, to: i32| -> u8 {
        (to - 6..=to + 6)
            .filter(|p| chords[bar].contains(&((p % 12) as u8)))
            .min_by_key(|p| ((p - to).abs(), *p))
            .expect("a chord's note") as u8
    };
    // `(name, the first bar it plays, [(start, length, near this pitch)] of each bar)`.
    let h = |a, b| vec![(0, 2, a), (2, 2, b)];
    let w = |ps: &[i32]| ps.iter().map(|p| (0, 4, *p)).collect::<Vec<_>>();
    let lines: Vec<(&str, usize, Vec<(i64, i64, i32)>)> = vec![
        ("Flautín", 4, h(90, 93)),
        ("Flautas", 0, h(81, 85)),
        ("Oboes", 0, vec![(0, 3, 76), (3, 1, 74)]),
        ("Corno inglés", 2, w(&[64])),
        (
            "Clarinetes",
            0,
            vec![(0, 1, 62), (1, 1, 66), (2, 1, 69), (3, 1, 66)],
        ),
        ("Clarinete bajo", 0, w(&[47])),
        ("Fagotes", 0, h(50, 54)),
        ("Contrafagot", 4, w(&[38])),
        ("Trompas", 0, w(&[57, 62])),
        ("Trompetas", 4, vec![(0, 2, 69), (2, 1, 71), (3, 1, 74)]),
        ("Trombones", 4, w(&[50, 57])),
        ("Tuba", 4, w(&[38])),
        ("Timbales", 4, vec![(0, 1, 45), (2, 1, 45)]),
        ("Arpa", 0, Vec::new()),
    ];
    let harp: Vec<i32> = vec![38, 45, 50, 54, 62, 66, 69, 74];
    let mut out = Vec::new();
    for (k, (name, from, bar)) in lines.into_iter().enumerate() {
        let mut part = PartSource {
            name: name.into(),
            notes: Vec::new(),
            settings: ScoreSettings {
                dynamics: name != "Arpa",
                ..Default::default()
            },
            techs: Default::default(),
        };
        let mut id = 20_000 + 1000 * k as u64;
        for b in from..8 {
            let velocity = [54, 54, 70, 70, 92, 92, 70, 54][b];
            let mut put = |start: i64, len: i64, to: i32, slur: bool| {
                part.notes.push(SourceNote {
                    id,
                    start: b as i64 * 4 * Q + start,
                    len,
                    pitch: near(b, to),
                    velocity,
                });
                if slur {
                    part.techs.insert(id, NoteTech::of(tech::LEGATO));
                }
                id += 1;
            };
            for (s, l, to) in &bar {
                let brass = matches!(name, "Trompetas" | "Timbales");
                put(s * Q, l * Q, *to, *s > 0 && !brass);
            }
            for (i, to) in harp.iter().enumerate().filter(|_| name == "Arpa") {
                put(i as i64 * Q / 2, Q / 2, *to, false);
            }
        }
        out.push(part);
    }
    out
}

/// A part's eight bars `times` over, each repeat's ids `step` further on.
fn again(src: &PartSource, times: i64, step: u64) -> PartSource {
    let mut out = src.clone();
    out.notes.clear();
    out.techs.clear();
    for r in 0..times {
        for s in &src.notes {
            let mut m = *s;
            m.id += r as u64 * step;
            m.start += r * 8 * 4 * 960;
            out.notes.push(m);
            if let Some(t) = src.techs.get(&s.id) {
                out.techs.insert(m.id, *t);
            }
        }
    }
    out
}

/// The passage's strings and piano repeated into 40 parts of 200 bars: what the first
/// engraving after an edit costs, step by step.
fn cost(text: &TextMeasure) {
    let p = samples::ensemble();
    let song = Song {
        title: p.title.into(),
        composer: String::new(),
        tempo: &p.tempo,
        key: p.key,
    };
    for (n, bars) in [(6usize, 8i64), (7, 200), (24, 200), (40, 200)] {
        let parts: Vec<PartSource> = (0..n)
            .map(|k| again(&p.parts[k % p.parts.len()], bars / 8, 100_000))
            .collect();
        for format in [Format::Wrap { width: 180.0 }, Format::Continuous] {
            let mut best = [f64::MAX; 2];
            let mut items = 0;
            for _ in 0..5 {
                let t = Instant::now();
                let mut score = build(&song, &parts, None);
                arrange(&mut score, &[], Order::Song);
                best[0] = best[0].min(t.elapsed().as_secs_f64() * 1e3);
                let t = Instant::now();
                let e = engrave(
                    &score,
                    &LayoutOptions {
                        format,
                        text: text.clone(),
                        header: false,
                    },
                );
                best[1] = best[1].min(t.elapsed().as_secs_f64() * 1e3);
                items = e.pages[0].list.items.len();
            }
            println!(
                "{n} parts, {bars} bars, {format:?}: build {:.1} ms, engrave {:.1} ms, {items} items",
                best[0], best[1]
            );
        }
    }
}
