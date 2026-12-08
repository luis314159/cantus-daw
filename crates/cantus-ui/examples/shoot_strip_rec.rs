//! The recorder on the strip's face without a screen (round 47, ADR 0182): its design
//! sheet for the owner.
//!
//! ```text
//! cargo run -p cantus-ui --example shoot_strip_rec -- [out-dir]
//! ```
//!
//! The recorder third in a strip's chain (after an EQ and a compressor), at twice the
//! pixels: the buffer listening with two takes kept, a take being recorded, and a take
//! chosen (trimmed, part of it selected) — each in Slate Lapis Night and Paper, English
//! and Spanish. Every shot runs the kit's text probe and prints any word cut.
//! `STRIP_REC_ONLY=a,b` shoots only the names holding one of those words. // r47:recorder

use cantus_core::EffectKind;
use cantus_engine::EngineHandle;
use cantus_ui::i18n::Locale;
use cantus_ui::kit::text::probe;
use cantus_ui::raster::shoot;
use cantus_ui::{views, welcome_project, CantusApp};
use std::path::{Path, PathBuf};

const KIND: EffectKind = EffectKind::Recorder;

#[derive(Copy, Clone, PartialEq)]
enum What {
    Buffer,
    Recording,
    Take,
}

impl What {
    fn word(self) -> &'static str {
        match self {
            What::Buffer => "buffer",
            What::Recording => "recording",
            What::Take => "take",
        }
    }
}

fn app_with(what: What) -> CantusApp {
    let mut app = CantusApp::from_parts(Some(welcome_project()), EngineHandle::dummy(), false);
    let strip = app
        .selected_track
        .and_then(|t| app.project().track(t))
        .and_then(|t| t.strip)
        .expect("a selected track's strip");
    app.add_effect(strip, EffectKind::Eq);
    app.add_effect(strip, EffectKind::Compressor);
    app.demo_editor("recorder");
    let (strip, effect, _) = app.fx.open.expect("the recorder is open");
    views::strip_rec::demo_feed_with(&mut app, what == What::Recording);
    if what == What::Take {
        let takes = cantus_ui::strip_rec::takes(&app, strip, effect);
        let t = takes.list.first().expect("a demo take").clone();
        let rate = 48_000;
        cantus_ui::strip_rec::trim(&mut app, strip, effect, t.id, rate / 4, t.frames - rate / 2);
        app.fx.strip_rec.show(effect, Some(t.id));
        app.fx.strip_rec.sel = Some((3 * rate, 7 * rate));
    }
    app.fx.pos = Some(egui::pos2(0.0, 0.0));
    app
}

fn context(dark: bool) -> egui::Context {
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let theme = if dark {
        cantus_ui::theme::slate_lapis_night()
    } else {
        cantus_ui::theme::slate_lapis_paper()
    };
    cantus_ui::theme::apply(&theme, &ctx);
    ctx
}

fn name(what: What, dark: bool, lang: Locale) -> String {
    format!(
        "recorder-{}-{}-{}.png",
        what.word(),
        if dark { "night" } else { "paper" },
        lang.code()
    )
}

fn take(dir: &Path, what: What, dark: bool, lang: Locale) {
    cantus_ui::i18n::set_locale(lang);
    let ctx = context(dark);
    let mut app = app_with(what);
    views::fx::frame::shell_of(KIND).set_scale(&ctx, 1.0);
    // The window's own margin around its designed size, so its hint line shows whole.
    let size = views::fx::frame::designed_size(KIND) + egui::vec2(16.0, 16.0);
    let path = dir.join(name(what, dark, lang));
    probe::start_clipped();
    shoot(&ctx, size, 2.0, 6, Some(&path), |root| {
        let ctx = root.ctx().clone();
        views::fx::window(&mut app, &ctx);
    });
    let cuts = probe::take();
    println!("{}", path.display());
    for c in cuts {
        println!("  CUT {:?} -> {:?} ({})", c.full, c.shown, c.how);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dir = args
        .first()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/shots/strip_rec"));
    std::fs::create_dir_all(&dir).expect("output dir");
    let only = std::env::var("STRIP_REC_ONLY").ok();
    let wanted = |n: &str| {
        only.as_ref()
            .is_none_or(|o| o.split(',').any(|p| n.contains(p)))
    };
    for what in [What::Buffer, What::Recording, What::Take] {
        for (dark, lang) in [
            (true, Locale::En),
            (false, Locale::Es),
            (true, Locale::Es),
            (false, Locale::En),
        ] {
            if wanted(&name(what, dark, lang)) {
                take(&dir, what, dark, lang);
            }
        }
    }
}
