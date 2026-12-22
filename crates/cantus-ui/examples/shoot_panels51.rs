//! Round 51, the panels builder's screens in the app, beside their boards
//! (`docs/round51/window/{ajustes,peticion-logo,matriz,sesion,dialogos,menus}-A-*.png`):
//!
//! ```text
//! cargo run -p cantus-ui --example shoot_panels51 -- <dir> [case[,case…]] [--look=calm|night|paper] [--zoom=1|2] [--es]
//! ```
//!
//! Cases: `look` (Settings › Appearance › Look), `logo` (Logo and icon), `logo-own` (the
//! same with a studio's own logo uploaded), `matrix` (the routing matrix, the hand on a
//! send), `session` (the session view playing, the hand on an empty slot), `record`
//! (Prepare to record), `mastering` (the assistant with its proposal), `menu` (Edit open,
//! the hand on a row). Each is the whole 1600 × 900 window; a `.crop.json` beside it names
//! the element's rect in pixels, which `tools/design/r51window/beside.py` cuts and sets
//! beside the board.

use cantus_engine::EngineHandle;
use cantus_ui::kit::appearance::Mode;
use cantus_ui::views::workspace::Pane;
use cantus_ui::CantusApp;
use std::path::{Path, PathBuf};

#[path = "shots_common/studio.rs"]
mod studio;

const LOOKS: [(&str, &str, bool); 3] = [
    ("calm", "slate_lapis_calm", true),
    ("night", "slate_lapis_night", true),
    ("paper", "slate_lapis_paper", false),
];
const CASES: [&str; 8] = [
    "look",
    "logo",
    "logo-own",
    "matrix",
    "session",
    "record",
    "mastering",
    "menu",
];

/// A square studio logo: a ring and a bar on a deep ground, 512 px (generated, so no file
/// of anyone's is needed).
fn studio_logo(dir: &Path) -> PathBuf {
    use resvg::tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};
    let mut pix = Pixmap::new(512, 512).expect("pixmap");
    let mut paint = Paint::default();
    paint.set_color_rgba8(24, 32, 48, 255);
    let bg = PathBuilder::from_rect(
        resvg::tiny_skia::Rect::from_xywh(32.0, 32.0, 448.0, 448.0).unwrap(),
    );
    pix.fill_path(&bg, &paint, FillRule::Winding, Transform::identity(), None);
    paint.set_color_rgba8(236, 170, 70, 255);
    let ring = PathBuilder::from_circle(256.0, 256.0, 150.0).unwrap();
    pix.fill_path(
        &ring,
        &paint,
        FillRule::Winding,
        Transform::identity(),
        None,
    );
    paint.set_color_rgba8(24, 32, 48, 255);
    let hole = PathBuilder::from_circle(256.0, 256.0, 100.0).unwrap();
    pix.fill_path(
        &hole,
        &paint,
        FillRule::Winding,
        Transform::identity(),
        None,
    );
    paint.set_color_rgba8(120, 200, 220, 255);
    let bar = PathBuilder::from_rect(
        resvg::tiny_skia::Rect::from_xywh(236.0, 120.0, 40.0, 272.0).unwrap(),
    );
    pix.fill_path(&bar, &paint, FillRule::Winding, Transform::identity(), None);
    let path = dir.join("studio-logo.png");
    pix.save_png(&path).expect("logo");
    path
}

fn app_for(case: &str, tmp: &Path) -> CantusApp {
    let project = if case == "session" {
        cantus_ui::views::session::demo::project(8, 8)
    } else {
        cantus_ui::demos::startup_project()
    };
    let mut app = CantusApp::from_parts(Some(project), EngineHandle::dummy(), false);
    app.settings_path = tmp.join("settings.json");
    app.layouts_path = tmp.join("layouts.json");
    app.keymap_path = tmp.join("keymap.toml");
    app.appearance_path = tmp.join("appearance.json");
    if case == "session" {
        cantus_ui::views::session::demo::showcase(&mut app);
    }
    app
}

fn shoot(dir: &Path, case: &str, look: (&str, &str, bool), zoom: f32, es: bool) {
    cantus_ui::i18n::set_locale(if es {
        cantus_ui::i18n::Locale::Es
    } else {
        cantus_ui::i18n::Locale::En
    });
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let tmp = std::env::temp_dir().join(format!("cantus-shoot-panels51-{case}-{}", look.0));
    let _ = std::fs::remove_dir_all(&tmp);
    std::fs::create_dir_all(&tmp).expect("tmp");
    let mut app = app_for(case, &tmp);
    app.appearance.mode = if look.2 { Mode::Dark } else { Mode::Light };
    let mode = app.appearance.mode;
    app.appearance.assign(mode, format!("preset:{}", look.1));
    app.attach(&ctx);
    studio::studio(&mut app, 256);
    match case {
        "look" | "logo" | "logo-own" => {
            app.show_theme_editor = true;
            app.appearance_page.tab = if case == "look" {
                cantus_ui::views::appearance::Tab::Look
            } else {
                cantus_ui::views::appearance::Tab::Logo
            };
            if case == "logo-own" {
                let src = studio_logo(&tmp);
                cantus_ui::views::appearance_logo::start(&mut app, src);
            }
        }
        "matrix" => app.show_pane(Pane::Routing),
        "session" => app.show_pane(Pane::Session),
        "record" => app.record_mode_ask(),
        "mastering" => {
            cantus_ui::ai_tools::listen::panel::open(&mut app);
            cantus_ui::ai_tools::listen::panel::start(&mut app);
            // The proposal, by the panel's own worker.
            let t0 = std::time::Instant::now();
            while app.listen.panel.running.is_some() && t0.elapsed().as_secs() < 120 {
                cantus_ui::ai_tools::listen::panel::poll(&mut app, &ctx);
                std::thread::sleep(std::time::Duration::from_millis(50));
            }
        }
        _ => {}
    }
    let size = egui::vec2(1600.0, 900.0);
    let lang = if es { "es" } else { "en" };
    let pct = (zoom * 100.0) as u32;
    let path = dir.join(format!("panels-{case}-{}-{pct}-{lang}.png", look.0));
    let mut frames = 0usize;
    let hover: std::cell::Cell<Option<egui::Pos2>> = std::cell::Cell::new(None);
    let events = |f: usize, c: &egui::Context| {
        let mut ev = Vec::new();
        if f < 6 {
            return ev;
        }
        if case == "menu" && f == 6 {
            cantus_ui::views::transport::open_menu(c, 1);
        }
        if let Some(p) = hover.get() {
            ev.push(egui::Event::PointerMoved(p));
        }
        ev
    };
    cantus_ui::raster::shoot_events(&ctx, size, zoom, 24, Some(&path), events, |root| {
        frames += 1;
        let app = &mut app;
        app.frame(root);
        let c = root.ctx().clone();
        match case {
            "matrix" => {
                if let Some(g) = app.routing_view.geometry() {
                    // The hand on the cell of the second strip's send to the first return.
                    let cell = g.cell_rect(1, (g.cols - 2).min(g.cols - 1));
                    hover.set(Some(cell.center()));
                }
            }
            "session" => {
                if hover.get().is_none() {
                    hover.set(empty_slot(app).map(|r| r.center()));
                }
            }
            "menu" => {
                if let Some(r) = edit_menu(&c) {
                    // The hand on the fifth row (Copy, as board 12).
                    hover.set(Some(egui::pos2(
                        r.left() + 60.0,
                        r.top() + 5.0 + 24.0 * 3.0 + 9.0 + 12.0,
                    )));
                }
            }
            "logo-own" => {
                cantus_ui::views::appearance_logo::poll(app, &c);
            }
            _ => {}
        }
    });
    let area = match case {
        "look" | "logo" | "logo-own" => studio::area(&ctx, "cantus-appearance"),
        "record" => studio::area(&ctx, "cantus-record-ask"),
        "mastering" => studio::area(&ctx, "cantus-mastering"),
        "menu" => edit_menu(&ctx),
        "matrix" => app.routing_view.geometry().map(|g| {
            egui::Rect::from_min_max(
                egui::pos2(g.row_head.left(), g.col_head.top() - 34.0),
                egui::pos2(g.body.right() + 8.0, g.body.bottom() + 40.0),
            )
        }),
        "session" => app.session_view.geo.as_ref().map(|g| g.rect),
        _ => None,
    };
    studio::sidecar(&path, size, zoom, &[("element", area)]);
    println!("{}", path.display());
}

/// The Edit menu's sheet, when it is open.
fn edit_menu(c: &egui::Context) -> Option<egui::Rect> {
    c.memory(|m| m.area_rect(egui::Id::new(("toolbar-menu", 1usize)).with("popup")))
}

/// An empty slot of the session grid in view.
fn empty_slot(app: &CantusApp) -> Option<egui::Rect> {
    let g = app.session_view.geo.as_ref()?;
    let p = app.project();
    for (i, t) in g.tracks.iter().enumerate().skip(4) {
        for (j, sc) in g.scenes.iter().enumerate().skip(1) {
            let slot = cantus_core::session::SlotRef::new(*t, *sc);
            let armed = p.track(*t).is_some_and(|t| t.armed);
            if p.slot_clip(slot).is_none() && !armed {
                return Some(g.cell(i, j));
            }
        }
    }
    None
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().unwrap_or_else(|| "shots".into()));
    std::fs::create_dir_all(&dir).expect("dir");
    let mut cases: Vec<String> = CASES.iter().map(|s| s.to_string()).collect();
    let mut looks: Vec<(&str, &str, bool)> = LOOKS.to_vec();
    let mut zooms = vec![1.0f32, 2.0];
    let mut es = false;
    for a in args {
        if let Some(l) = a.strip_prefix("--look=") {
            looks.retain(|x| l.split(',').any(|w| w == x.0));
        } else if let Some(z) = a.strip_prefix("--zoom=") {
            zooms = z.split(',').filter_map(|v| v.parse().ok()).collect();
        } else if a == "--es" {
            es = true;
        } else {
            cases = a.split(',').map(str::to_string).collect();
        }
    }
    for case in &cases {
        for look in &looks {
            for z in &zooms {
                shoot(&dir, case, *look, *z, es);
            }
        }
    }
}
