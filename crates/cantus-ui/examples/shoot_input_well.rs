//! Round 46, `input-well` (ADR 0176): pictures of a strip's input — the insert panel's input
//! row and output, the inspector's input row, the grouped input menu, the strip's well — on
//! the song the program opens on, with a demo interface of eight inputs, 1920 × 1080 (the
//! interface at 125 % by default, as a 1 920-px screen opens).
//!
//! `cargo run -p cantus-ui --example shoot_input_well -- <dir> [--lang=en|es]
//! [--zoom=1|1.25|2] [--paper] [--well] [--crop] [--map] [case…]` writes `<case>[-paper][-well]-<lang>-<zoom>.png`.
//!
//! Cases: `panel` (the mixer, the insert panel on, the lead vocal's strip chosen: armed, In 1,
//! its level, a compressor with look-ahead so the clock shows a delay), `panel-menu` (the
//! panel's input menu open on a free strip), `inspector` (the inspector beside the mixer, the
//! vocal's strip chosen), `inspector-menu` (its menu open), `instrument` (the panel on an
//! instrument's strip), `panel-delay` / `inspector-delay` (the clock's popover open, the
//! strip offset −2.5 ms by hand). `--crop` also writes the panel's or the inspector's region alone at
//! the picture's own pixels (`<name>-crop.png`), never magnified.

use cantus_core::audio::TrackInput;
use cantus_core::{Command, EffectKind, StripId};
use cantus_engine::EngineHandle;
use cantus_ui::app::{CantusApp, CentralView};
use cantus_ui::kit::appearance::Mode;
use cantus_ui::raster;
use cantus_ui::views;
use cantus_ui::views::mixer::layout::WidthMode;
use cantus_ui::views::workspace::Pane;
use egui::{pos2, vec2};
use std::path::{Path, PathBuf};

#[path = "shots_common/map.rs"]
mod map;
#[path = "shots_common/studio.rs"]
mod studio;

const SIZE: (f32, f32) = (1920.0, 1080.0);

struct Opts {
    paper: bool,
    well: bool,
    crop: bool,
    /// Write `<name>.map.json` and `<name>.ground.png` beside each shot, for
    /// `tools/shots/check_displays.py` (ADR 0175): the words of the rows, menus and wells.
    map: bool,
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().unwrap_or_else(|| "shots".into()));
    let rest: Vec<String> = args.collect();
    std::fs::create_dir_all(&dir).expect("output dir");
    let value = |key: &str| {
        rest.iter()
            .find_map(|a| a.strip_prefix(key).map(str::to_string))
    };
    let es = value("--lang=").as_deref() == Some("es");
    let zoom: f32 = value("--zoom=")
        .and_then(|z| z.parse().ok())
        .unwrap_or(cantus_ui::screen_scale::AT_1920);
    let o = Opts {
        paper: rest.iter().any(|a| a == "--paper"),
        well: rest.iter().any(|a| a == "--well"),
        crop: rest.iter().any(|a| a == "--crop"),
        map: rest.iter().any(|a| a == "--map"),
    };
    raster::keep_shapes(o.map);
    for case in rest.iter().filter(|a| !a.starts_with("--")) {
        println!("{}", window(&dir, case, es, zoom, &o).display());
    }
}

/// The scene: a lead vocal on the first free strip (In 1, armed, a compressor with
/// look-ahead and an EQ), a guitar on In 3-4 on the next; the demo device's levels.
fn scene(app: &mut CantusApp) -> (StripId, StripId, Option<StripId>) {
    app.rec.demo_inputs = Some(vec![0.42, 0.05, 0.3, 0.28, 0.0, 0.0, 0.0, 0.0]);
    app.audio_setup.demo = Some(cantus_ui::audio_setup::Live {
        live: true,
        driver: "ASIO".into(),
        device: "ASIO4ALL v2".into(),
        input: Some("ASIO4ALL v2".into()),
        rate: 48_000.0,
        block: 256,
        in_channels: 8,
        out_channels: 2,
        ..Default::default()
    });
    let free = |app: &CantusApp| {
        let p = app.project();
        p.strips
            .iter()
            .find(|s| s.on_desk() && p.strip_is_free(s))
            .map(|s| s.id)
    };
    let vocal = free(app).expect("a free strip");
    views::input_well::apply(
        app,
        vocal,
        &views::input_well::Choice::Input(TrackInput::mono(0)),
    );
    let tid = app.project().tracks_on_strip(vocal).next().unwrap().id;
    app.exec(Command::SetTrackName {
        id: tid,
        name: "Lead vocal".into(),
    });
    for kind in [EffectKind::Eq, EffectKind::Compressor] {
        let mut slot = app.bus.new_effect(kind);
        if kind == EffectKind::Compressor {
            // A look-ahead is a latency: the clock shows it.
            let _ = slot.spec.set("look", 5.0);
        }
        let index = app.project().strip(vocal).map_or(0, |s| s.effects.len());
        app.exec(Command::InsertEffect {
            strip: vocal,
            index,
            slot: Box::new(slot),
        });
    }
    let guitar = free(app).expect("a second free strip");
    views::input_well::apply(
        app,
        guitar,
        &views::input_well::Choice::Input(TrackInput::stereo(2)),
    );
    let tid = app.project().tracks_on_strip(guitar).next().unwrap().id;
    app.exec(Command::SetTrackName {
        id: tid,
        name: "Guitar".into(),
    });
    let empty = free(app);
    (vocal, guitar, empty)
}

/// The first strip an instrument plays into.
fn instrument_strip(app: &CantusApp) -> Option<StripId> {
    let p = app.project();
    p.strips
        .iter()
        .find(|s| views::input_well::of(p, s.id).kind == views::input_well::Kind::Instrument)
        .map(|s| s.id)
}

fn window(dir: &Path, case: &str, es: bool, zoom: f32, o: &Opts) -> PathBuf {
    cantus_ui::i18n::set_locale(if es {
        cantus_ui::i18n::Locale::Es
    } else {
        cantus_ui::i18n::Locale::En
    });
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let (engine, mut processor) = EngineHandle::manual(48_000.0);
    let mut app = CantusApp::from_parts(Some(cantus_ui::demos::startup_project()), engine, false);
    // Never touch the user's files.
    let tmp = std::env::temp_dir().join("cantus-shoot-input-well");
    app.settings_path = tmp.join("settings.json");
    app.layouts_path = tmp.join("layouts.json");
    app.keymap_path = tmp.join("keymap.toml");
    app.appearance_path = tmp.join("appearance.json");
    app.appearance.mode = if o.paper { Mode::Light } else { Mode::Dark };
    app.attach(&ctx);
    studio::studio(&mut app, 256);
    let (vocal, _guitar, empty) = scene(&mut app);
    if o.well {
        let mut next = app.settings.look.clone();
        next.more.input_well = views::owner_look_more::InputWell::Shown;
        views::owner_look::set(&mut app, next);
    }
    app.show_central(CentralView::Mixer);
    views::mixer::set_width_mode(&mut app, WidthMode::Wide);
    let inspector = case.starts_with("inspector");
    if inspector {
        app.show_pane(Pane::Inspector);
    } else {
        views::mixer::set_inserts_panel(&mut app, true);
    }
    let chosen = match case {
        "panel-menu" => empty.unwrap_or(vocal),
        "instrument" => instrument_strip(&app).unwrap_or(vocal),
        _ => vocal,
    };
    app.select_strip(chosen);
    let salt = if inspector {
        "inspector"
    } else {
        "insert-panel"
    };
    let menu = case.ends_with("-menu");
    // `inspector-delay`, `panel-delay`: the clock's popover open, an offset set by hand.
    let delay = case.ends_with("-delay");
    if delay {
        app.exec(Command::SetStripDelay {
            id: chosen,
            delay_ms: -2.5,
        });
    }
    let part = if delay { "delay" } else { "input" };
    app.sync_engine();
    let mut audio = vec![0f32; 800 * 2];
    let points = vec2(SIZE.0 / zoom, SIZE.1 / zoom);
    let name = format!(
        "{case}{}{}-{}-{}",
        if o.paper { "-paper" } else { "" },
        if o.well { "-well" } else { "" },
        if es { "es" } else { "en" },
        (zoom * 100.0).round() as u32
    );
    let path = dir.join(format!("{name}.png"));
    let mut frames = 0;
    let mut at = None;
    raster::shoot_events(
        &ctx,
        points,
        zoom,
        60,
        Some(&path),
        |f, _| {
            let mut ev = Vec::new();
            if (menu || delay) && f == 30 {
                if let Some(r) = views::input_well::row::drawn(salt, part, chosen) {
                    let c = r.center();
                    at = Some(c);
                    ev.push(egui::Event::PointerMoved(c));
                    ev.push(egui::Event::PointerButton {
                        pos: c,
                        button: egui::PointerButton::Primary,
                        pressed: true,
                        modifiers: egui::Modifiers::NONE,
                    });
                    ev.push(egui::Event::PointerButton {
                        pos: c,
                        button: egui::PointerButton::Primary,
                        pressed: false,
                        modifiers: egui::Modifiers::NONE,
                    });
                }
            }
            if menu && f == 34 {
                // Rest the pointer on the menu's third pair, as a hand choosing.
                if let Some(c) = at {
                    ev.push(egui::Event::PointerMoved(pos2(c.x, c.y + 92.0)));
                }
            }
            ev
        },
        |root| {
            frames += 1;
            if frames == 2 {
                app.workspace.toggle_fold(Pane::Arrangement);
            }
            for _ in 0..3 {
                processor.process(&mut audio, 2);
            }
            app.frame(root);
        },
    );
    if o.crop {
        crop(&path, &app, salt, chosen, zoom, inspector);
    }
    let shapes = raster::take_shapes();
    if o.map && !shapes.is_empty() {
        // Judged: what this round drew — the rows, the wells — and an open menu.
        let mut focus = egui::Rect::NOTHING;
        for r in views::input_well::row::drawn_all() {
            focus = focus.union(r.expand(4.0));
        }
        if menu || delay {
            if let Some(r) = ctx.memory(|m| {
                m.areas()
                    .top_layer_id(egui::Order::Foreground)
                    .and_then(|l| m.area_rect(l.id))
            }) {
                focus = focus.union(r);
            }
        }
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, points);
        map::write(&path, &shapes, zoom, focus.intersect(screen));
    }
    path
}

/// The panel's (or the inspector's) region of the picture at its own pixels.
fn crop(path: &Path, _app: &CantusApp, salt: &str, strip: StripId, zoom: f32, inspector: bool) {
    let Some(r) = views::input_well::row::drawn(salt, "input", strip) else {
        return;
    };
    let Ok(img) = tiny_skia::Pixmap::load_png(path) else {
        return;
    };
    let (w, h) = (img.width() as f32, img.height() as f32);
    let (x0, y0, x1, y1) = if inspector {
        (
            r.left() - 20.0,
            r.top() - 100.0,
            r.right() + 20.0,
            r.top() + 620.0,
        )
    } else {
        (
            r.left() - 60.0,
            r.top() - 60.0,
            r.left() + 330.0,
            r.top() + 900.0,
        )
    };
    let px = |v: f32, m: f32| (v * zoom).clamp(0.0, m) as u32;
    let (x0, y0, x1, y1) = (px(x0, w), px(y0, h), px(x1, w), px(y1, h));
    if x1 <= x0 || y1 <= y0 {
        return;
    }
    let Some(out) = tiny_skia::IntRect::from_xywh(x0 as i32, y0 as i32, x1 - x0, y1 - y0)
        .and_then(|r| img.clone_rect(r))
    else {
        return;
    };
    let to = path.with_file_name(format!(
        "{}-crop.png",
        path.file_stem().and_then(|s| s.to_str()).unwrap_or("shot")
    ));
    let _ = out.save_png(to);
}
