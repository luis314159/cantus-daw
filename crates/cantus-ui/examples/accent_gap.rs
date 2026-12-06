//! r45:polish — where a small bold weight closes its accents (round 44's review: «Equallzer»,
//! «Plano roll», «Orígenes» — the «i»'s dot and the acute fused onto their stems in SemiBold
//! at 125 %). Sets «i», «í» and «Í» in every bundled SemiBold and Medium file, at each pixel
//! size from 7 to 24 px by half pixels, through egui's own rasteriser, hinted as the app hints
//! and then unhinted,
//! on one picture; `tools/fonts/accent_gap.py` reads it and says, per file, the smallest size
//! from which the dot and the accents stand clear of their stems at every larger size.
//!
//! `cargo run -p cantus-ui --example accent_gap -- <out.png>` (then
//! `python tools/fonts/accent_gap.py <out.png>`). The layout (rows, cells, sizes) is the
//! script's too: change both together.

use egui::{pos2, vec2, Align2, Color32, FontFamily, FontId};
use std::path::PathBuf;
use std::sync::Arc;

/// The files measured: (`font_data` key, bytes). Plex's are the bundled Condensed and Sans.
const FILES: [(&str, &[u8]); 10] = [
    (
        "gap-barlow-regular",
        include_bytes!("../assets/fonts/BarlowSemiCondensed-Regular.ttf"),
    ),
    (
        "gap-barlow-semibold",
        include_bytes!("../assets/fonts/BarlowSemiCondensed-SemiBold.ttf"),
    ),
    (
        "gap-barlow-medium",
        include_bytes!("../assets/fonts/BarlowSemiCondensed-Medium.ttf"),
    ),
    (
        "gap-sofia-650",
        include_bytes!("../assets/fonts/SofiaSansSemiCondensed-SemiBold650.ttf"),
    ),
    (
        "gap-sofia-600",
        include_bytes!("../assets/fonts/SofiaSansSemiCondensed-SemiBold.ttf"),
    ),
    (
        "gap-sofia-500",
        include_bytes!("../assets/fonts/SofiaSansSemiCondensed-Medium.ttf"),
    ),
    (
        "gap-plexcond-semibold",
        include_bytes!("../assets/fonts/IBMPlexSansCondensed-SemiBold.ttf"),
    ),
    (
        "gap-plexcond-medium",
        include_bytes!("../assets/fonts/IBMPlexSansCondensed-Medium.ttf"),
    ),
    (
        "gap-plexsans-semibold",
        include_bytes!("../assets/fonts/IBMPlexSans-SemiBold.ttf"),
    ),
    (
        "gap-plexcond-regular",
        include_bytes!("../assets/fonts/IBMPlexSansCondensed-Regular.ttf"),
    ),
];
const GLYPHS: [&str; 3] = ["i", "\u{ed}", "\u{cd}"];
const CELL: f32 = 40.0;
const FIRST_PX: f32 = 7.0;
const STEPS: usize = 35; // 7.0 … 24.0 by 0.5

fn main() {
    let out = PathBuf::from(
        std::env::args()
            .nth(1)
            .unwrap_or_else(|| "accent_gap.png".into()),
    );
    let ctx = egui::Context::default();
    let mut defs = cantus_ui::font_fallback::definitions();
    // The app's hinting: every file takes the tweak the proportional family's first has.
    let tweak = defs
        .families
        .get(&FontFamily::Proportional)
        .and_then(|c| c.first())
        .and_then(|k| defs.font_data.get(k))
        .map(|d| d.tweak.clone())
        .unwrap_or_default();
    // Each file twice: as the app hints it, then unhinted (`<key>-nohint`).
    for (key, bytes) in FILES {
        for (name, hinting) in [
            (key.to_string(), tweak.hinting),
            (format!("{key}-nohint"), Some(false)),
        ] {
            let mut d = egui::FontData::from_static(bytes);
            d.tweak = egui::FontTweak {
                y_offset_factor: 0.0,
                hinting,
                ..tweak.clone()
            };
            defs.font_data.insert(name.clone(), Arc::new(d));
            defs.families
                .insert(FontFamily::Name(name.clone().into()), vec![name]);
        }
    }
    ctx.set_fonts(defs);
    let names: Vec<String> = FILES
        .iter()
        .map(|(k, _)| k.to_string())
        .chain(FILES.iter().map(|(k, _)| format!("{k}-nohint")))
        .collect();
    let rows = names.len() * GLYPHS.len();
    let size = vec2(CELL * STEPS as f32, CELL * rows as f32);
    cantus_ui::raster::shoot_events(
        &ctx,
        size,
        1.0,
        3,
        Some(&out),
        |_, _| Vec::new(),
        |ui| {
            let p = ui.painter();
            p.rect_filled(ui.max_rect(), 0.0, Color32::BLACK);
            for (f, key) in names.iter().enumerate() {
                for (g, glyph) in GLYPHS.iter().enumerate() {
                    let row = f * GLYPHS.len() + g;
                    for step in 0..STEPS {
                        let px = FIRST_PX + step as f32 * 0.5;
                        p.text(
                            pos2(step as f32 * CELL + 14.0, row as f32 * CELL + 6.0),
                            Align2::LEFT_TOP,
                            glyph,
                            FontId::new(px, FontFamily::Name(key.as_str().into())),
                            Color32::WHITE,
                        );
                    }
                }
            }
        },
    );
    for key in &names {
        println!("{key}");
    }
    println!("{}", out.display());
}
