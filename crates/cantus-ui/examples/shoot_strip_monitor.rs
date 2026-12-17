//! Monitor on the mixer strip and the community in *About* (round 50), rendered headless
//! beside their approved boards (`docs/round50/design/monitor-A`, `about`).
//!
//! `cargo run -p cantus-ui --example shoot_strip_monitor [-- out_dir [case…]]`
//! writes `monitor-<theme>-<case>.png` and `about-<theme>-<case>.png` into `out_dir`
//! (default `target/shoot-monitor`).

use cantus_core::{Color, Command, MonitorMode, Project, StripId, TrackInput};
use cantus_engine::EngineHandle;
use cantus_ui::app::{CantusApp, CentralView};
use cantus_ui::i18n::{self, Locale};
use cantus_ui::kit::appearance::Mode;
use cantus_ui::raster;
use cantus_ui::views::mixer::{self, layout::WidthMode, Control};
use egui::{pos2, vec2, Pos2, Rect};
use std::path::{Path, PathBuf};

fn app(ctx: &egui::Context, dark: bool) -> CantusApp {
    cantus_ui::design::install_fonts(ctx);
    cantus_ui::design::install_style(ctx);
    let tmp = std::env::temp_dir().join("cantus-shoot-monitor");
    let mut app =
        CantusApp::from_parts(Some(Project::new("Escucha")), EngineHandle::dummy(), false);
    app.settings_path = tmp.join("settings.json");
    app.layouts_path = tmp.join("layouts.json");
    app.keymap_path = tmp.join("keymap.toml");
    app.appearance_path = tmp.join("appearance.json");
    app.appearance.mode = if dark { Mode::Dark } else { Mode::Light };
    app.attach(ctx);
    cantus_ui::audio_setup::demo::setup(&mut app);
    app.set_status(String::new());
    app
}

/// The board's four strips, and one whose two tracks differ.
fn band(app: &mut CantusApp) -> Vec<StripId> {
    let on = Some(MonitorMode::On);
    let (auto, off) = (Some(MonitorMode::Auto), Some(MonitorMode::Off));
    let mut strips = Vec::new();
    for (i, (name, mode, armed)) in [
        ("Bajo", None, false),
        ("Voz", auto, true),
        ("Guitarra", on, true),
        ("Coros", off, false),
        ("Palmas", auto, false),
        ("Pandero", off, false),
    ]
    .into_iter()
    .enumerate()
    {
        let mut t = app.bus.new_track(name.to_string());
        t.color = Color::PALETTE[(i * 3 + 1) % Color::PALETTE.len()];
        t.armed = armed;
        t.input = mode.map(|monitor| TrackInput {
            monitor,
            ..TrackInput::mono(0)
        });
        let id = t.id;
        let index = app.project().tracks.len();
        app.exec(Command::InsertTrack {
            index,
            track: Box::new(t),
        });
        strips.push(app.project().track(id).unwrap().strip.unwrap());
        if name == "Pandero" {
            app.exec(Command::SetTrackStrip {
                id,
                strip: Some(strips[4]),
            });
        }
    }
    strips.truncate(5);
    strips
}

fn crop(path: &Path, r: Rect, size: egui::Vec2, zoom: f32) {
    let r = r.intersect(Rect::from_min_size(Pos2::ZERO, size));
    let img = tiny_skia::Pixmap::load_png(path).expect("the picture just written");
    tiny_skia::IntRect::from_ltrb(
        (r.left() * zoom).round() as i32,
        (r.top() * zoom).round() as i32,
        (r.right() * zoom).round() as i32,
        (r.bottom() * zoom).round() as i32,
    )
    .and_then(|c| img.clone_rect(c))
    .expect("inside the window")
    .save_png(path)
    .expect("write the crop");
}

fn monitor(
    dir: &Path,
    dark: bool,
    name: &str,
    mode: WidthMode,
    locale: Locale,
    zoom: f32,
    menu: bool,
) {
    i18n::set_locale(locale);
    let ctx = egui::Context::default();
    let mut app = app(&ctx, dark);
    let strips = band(&mut app);
    app.show_central(CentralView::Mixer);
    app.workspace
        .toggle_fold(cantus_ui::views::workspace::Pane::Arrangement);
    mixer::set_width_mode(&mut app, mode);
    let theme = if dark { "dark" } else { "light" };
    let path = dir.join(format!("monitor-{theme}-{name}.png"));
    let size = vec2(1280.0, 800.0);
    raster::shoot(&ctx, size, zoom, 6, Some(&path), |root| app.frame(root));
    let at = |s: StripId, c: Control| mixer::control_rect(&ctx, Some(s), c).expect("drawn");
    let first = at(strips[0], Control::Mute);
    let last = at(strips[4], Control::Monitor);
    let left = first.left() - 4.0;
    let mut right = last.right() + 6.0;
    if menu {
        let h = at(strips[2], Control::Monitor);
        mixer::open_monitor_menu(&mut app, strips[2], pos2(last.right() + 30.0, h.top()));
        right += 340.0;
        raster::shoot(&ctx, size, zoom, 6, Some(&path), |root| app.frame(root));
    }
    let r = Rect::from_min_max(
        pos2(left, first.top() - 300.0),
        pos2(right, first.bottom() + 140.0),
    );
    crop(&path, r, size, zoom);
    println!("{}", path.display());
}

fn about(dir: &Path, dark: bool, name: &str, locale: Locale, zoom: f32) {
    i18n::set_locale(locale);
    let ctx = egui::Context::default();
    let mut app = app(&ctx, dark);
    app.show_about = true;
    let theme = if dark { "dark" } else { "light" };
    let path = dir.join(format!("about-{theme}-{name}.png"));
    // Tall enough for the window to show its band without a scroll.
    let size = vec2(720.0, 800.0);
    raster::shoot(&ctx, size, zoom, 8, Some(&path), |root| app.frame(root));
    println!("{}", path.display());
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = args.next().map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/shoot-monitor")
    });
    let only: Vec<String> = args.collect();
    let wanted = |n: &str| only.is_empty() || only.iter().any(|o| n.starts_with(o.as_str()));
    std::fs::create_dir_all(&dir).expect("create the output directory");
    let (es, en) = (Locale::Es, Locale::En);
    for dark in [true, false] {
        for (name, mode, locale, zoom, menu) in [
            ("large-es", WidthMode::Xl, es, 1.0, true),
            ("large-es-200", WidthMode::Xl, es, 2.0, true),
            ("wide-es", WidthMode::Wide, es, 1.0, false),
            ("wide-es-200", WidthMode::Wide, es, 2.0, false),
            ("compact-es", WidthMode::Compact, es, 1.0, false),
            ("compact-es-200", WidthMode::Compact, es, 2.0, false),
            ("large-en-75", WidthMode::Xl, en, 0.75, true),
        ] {
            if wanted(name) {
                monitor(&dir, dark, name, mode, locale, zoom, menu);
            }
        }
        for (name, locale, zoom) in [("es", es, 1.0), ("en", en, 1.0), ("es-200", es, 2.0)] {
            if wanted(&format!("about-{name}")) {
                about(&dir, dark, name, locale, zoom);
            }
        }
    }
}
