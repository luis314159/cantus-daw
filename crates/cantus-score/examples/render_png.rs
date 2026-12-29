//! The reference rasteriser: a display list filled from the fonts' own outlines with
//! tiny-skia — no egui, so the engraving can be looked at seconds after a change.
//!
//! ```text
//! cargo run -p cantus-score --example render_png -- <dir> [passage] [px-per-space]
//! ```
//!
//! Writes `<passage>-wrap.png` (systems wrapped to 120 spaces) and `<passage>-page.png`
//! (the first A4 page) for each golden passage.

use cantus_score::build::{build, Song};
use cantus_score::layout::{engrave, Format, LayoutOptions, Paper};
use cantus_score::text::TextMeasure;

mod raster;
use raster::{faces, render};

fn main() {
    let dir = std::path::PathBuf::from(std::env::args().nth(1).unwrap_or_else(|| ".".into()));
    let only = std::env::args().nth(2).filter(|s| s != "all");
    let k: f32 = std::env::args()
        .nth(3)
        .and_then(|s| s.parse().ok())
        .unwrap_or(12.0);
    std::fs::create_dir_all(&dir).expect("the folder");
    let measure = TextMeasure::new(Some(faces()));
    // r45:tab-staff — and the bass written as its tablature alone.
    for p in cantus_score::samples::all()
        .into_iter()
        .chain([cantus_score::samples::bass_tab()])
    {
        if only.as_deref().is_some_and(|o| o != p.name) {
            continue;
        }
        let song = Song {
            title: p.title.into(),
            composer: "Cantus".into(),
            tempo: &p.tempo,
            key: p.key,
        };
        let score = build(&song, &p.parts, None);
        for (name, format, header) in [
            ("wrap", Format::Wrap { width: 120.0 }, false),
            ("page", Format::Pages(Paper::A4), true),
        ] {
            let e = engrave(
                &score,
                &LayoutOptions {
                    format,
                    text: measure.clone(),
                    header,
                },
            );
            let scale = if name == "page" { k * 0.6 } else { k };
            let pm = render(&e.pages[0].list, scale, &measure);
            let path = dir.join(format!("{}-{name}.png", p.name));
            pm.save_png(&path).expect("png");
            println!("{}", path.display());
        }
    }
}
