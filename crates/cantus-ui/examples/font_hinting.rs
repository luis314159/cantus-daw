//! r45:polish — small SemiBold at 125 % (round 44's review: the «i»'s dot and accents closed
//! onto their stems, «Equallzer», «Plano roll», «Origenes»): the words set in the faces the
//! kit uses, under each way the rasteriser can fit glyphs to the pixel grid, so the cure is
//! chosen on the pixels.
//!
//! `cargo run -p cantus-ui --example font_hinting -- <out-stem> [zoom]` writes one picture per
//! setting (`<out-stem>-0.png` hinting off, `-1` smooth normal — egui's default — `-2` smooth
//! light, `-3` smooth with linear metrics off, `-4` mono), each the same words in Title,
//! Label, Section and Micro, then in a unit's SemiBold lettering at those sizes.

use cantus_ui::design::role::Role;
use egui::epaint::text::{HintingTarget, SmoothHinting};
use egui::FontTweak;
use egui::{pos2, vec2, Align2, Color32, FontId};
use std::path::PathBuf;

const WORDS: &str = "Equalizer · Piano roll · Orígenes · Fase mínima · Armonía · Minima · Melodía";

fn main() {
    let mut args = std::env::args().skip(1);
    let out = args.next().unwrap_or_else(|| "font_hinting".into());
    let zoom: f32 = args.next().and_then(|z| z.parse().ok()).unwrap_or(1.25);
    let settings: [(&str, Option<bool>, HintingTarget); 5] = [
        ("hinting off", Some(false), HintingTarget::default()),
        (
            "smooth normal (egui default)",
            None,
            HintingTarget::default(),
        ),
        (
            "smooth light",
            Some(true),
            HintingTarget::Smooth(SmoothHinting {
                light: true,
                ..SmoothHinting::default()
            }),
        ),
        (
            "smooth, linear metrics off",
            Some(true),
            HintingTarget::Smooth(SmoothHinting {
                preserve_linear_metrics: false,
                ..SmoothHinting::default()
            }),
        ),
        ("mono", Some(true), HintingTarget::Mono),
    ];
    let roles = [Role::Title, Role::Label, Role::Section, Role::Micro];
    let band = 26.0 + roles.len() as f32 * 2.0 * 18.0;
    let size = vec2(820.0, band);
    for (n, (name, hinting, target)) in settings.into_iter().enumerate() {
        let ctx = egui::Context::default();
        let mut defs = cantus_ui::font_fallback::definitions();
        for data in defs.font_data.values_mut() {
            let d = std::sync::Arc::make_mut(data);
            d.tweak = FontTweak {
                hinting,
                hinting_target: target,
                ..d.tweak.clone()
            };
        }
        ctx.set_fonts(defs);
        cantus_ui::design::install_style(&ctx);
        cantus_ui::theme::apply(&cantus_ui::theme::default_theme(), &ctx);
        let path = PathBuf::from(format!("{out}-{n}.png"));
        cantus_ui::raster::shoot_events(
            &ctx,
            size,
            zoom,
            3,
            Some(&path),
            |_, _| Vec::new(),
            |ui| {
                let p = ui.painter();
                p.rect_filled(ui.max_rect(), 0.0, Color32::from_rgb(0x1b, 0x1e, 0x24));
                p.text(
                    pos2(8.0, 4.0),
                    Align2::LEFT_TOP,
                    name,
                    FontId::proportional(12.0),
                    Color32::from_rgb(0xe0, 0xb0, 0x50),
                );
                let fonts = roles.iter().map(|r| r.font(1.0)).chain(
                    roles
                        .iter()
                        .map(|r| r.lettered(cantus_ui::design::role::Weight::SemiBold, true, 1.0)),
                );
                for (i, f) in fonts.enumerate() {
                    p.text(
                        pos2(8.0, 24.0 + i as f32 * 18.0),
                        Align2::LEFT_TOP,
                        WORDS,
                        f,
                        Color32::from_rgb(0xe8, 0xea, 0xee),
                    );
                }
            },
        );
        println!("{}", path.display());
    }
}
