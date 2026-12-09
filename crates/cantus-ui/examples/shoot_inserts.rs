//! Round 47, `inserts` (ADR 0181): pictures of the insert panel and the inspector's channel
//! sheet as the chain grows — 0, 2, 9, 14 or 32 inserts on a lead vocal — with the input
//! row's looks (*compact*: round 46's one line; *lines*: two lines with words; *labelled*:
//! three lines in label/value units) and the slot looks (*grow*: the used slots and one
//! empty; *ten*: ten until they fill). A demo interface of eight inputs whose channels are
//! named as a driver names them («Mic/Line 1» …).
//!
//! `cargo run -p cantus-ui --example shoot_inserts -- <dir> [--lang=en|es] [--zoom=2]
//! [--paper] [--n=0|2|9|14|32] [--slots=grow|ten|inspector] [--row=compact|lines|labelled]
//! [--offset] [--size=WxH] [--crop] [--map] [--outs=N] panel|inspector|output-menu…`
//! writes `<case>-<n>-<slots>-<row>[-offset][-paper]-<lang>-<zoom>.png` (and `-crop.png`:
//! the panel's or the inspector's region at the picture's own pixels, never magnified).
//! `--size` is the window in points (default 1100 × 640: a 1 366 × 768 laptop at 120 %, where 14 inserts scroll).
//! `output-menu`: the panel's output list open on an interface of `--outs` outputs (default
//! 32: ~50 rows, fitted to the window and scrolling; ADR 0181 §7), another strip on 3-4.

use cantus_core::audio::TrackInput;
use cantus_core::{Command, EffectKind, StripId};
use cantus_engine::EngineHandle;
use cantus_ui::app::{CantusApp, CentralView};
use cantus_ui::kit::appearance::Mode;
use cantus_ui::raster;
use cantus_ui::views;
use cantus_ui::views::input_well::row::RowLook;
use cantus_ui::views::mixer::layout::WidthMode;
use cantus_ui::views::mixer_inserts::Slots;
use cantus_ui::views::workspace::Pane;
use egui::vec2;
use std::path::{Path, PathBuf};

#[path = "shots_common/map.rs"]
mod map;
#[path = "shots_common/studio.rs"]
mod studio;

/// What a vocal chain holds, in order, as far as it goes (then the list starts again).
const CHAIN: [EffectKind; 16] = [
    EffectKind::Eq,
    EffectKind::Compressor,
    EffectKind::DeEsser,
    EffectKind::Gate,
    EffectKind::Saturator,
    EffectKind::AutoTune,
    EffectKind::Eq,
    EffectKind::Chorus,
    EffectKind::Delay,
    EffectKind::Reverb,
    EffectKind::Stereo,
    EffectKind::Transient,
    EffectKind::Compressor,
    EffectKind::Clipper,
    EffectKind::Limiter,
    EffectKind::Analyzer,
];

/// The demo interface's channel names, as an ASIO driver reports them.
const NAMES: [&str; 8] = [
    "Mic/Line 1",
    "Mic/Line 2",
    "Inst 3",
    "Inst 4",
    "Line 5",
    "Line 6",
    "S/PDIF L",
    "S/PDIF R",
];

#[derive(Copy, Clone)]
struct Opts {
    paper: bool,
    crop: bool,
    map: bool,
    offset: bool,
    n: usize,
    slots: Slots,
    row: RowLook,
    size: (f32, f32),
    outs: usize,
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
    let zoom: f32 = value("--zoom=").and_then(|z| z.parse().ok()).unwrap_or(2.0);
    let size = value("--size=")
        .and_then(|s| {
            let (w, h) = s.split_once('x')?;
            Some((w.parse().ok()?, h.parse().ok()?))
        })
        .unwrap_or((1100.0, 640.0));
    let o = Opts {
        paper: rest.iter().any(|a| a == "--paper"),
        crop: rest.iter().any(|a| a == "--crop"),
        map: rest.iter().any(|a| a == "--map"),
        offset: rest.iter().any(|a| a == "--offset"),
        n: value("--n=").and_then(|n| n.parse().ok()).unwrap_or(2),
        slots: match value("--slots=").as_deref() {
            Some("ten") => Slots::Ten,
            Some("inspector") => Slots::Inspector,
            _ => Slots::Grow,
        },
        row: match value("--row=").as_deref() {
            Some("compact") => RowLook::Compact,
            Some("labelled") => RowLook::Labelled,
            _ => RowLook::Lines,
        },
        size,
        outs: value("--outs=").and_then(|n| n.parse().ok()).unwrap_or(32),
    };
    raster::keep_shapes(o.map);
    for case in rest.iter().filter(|a| !a.starts_with("--")) {
        // `sheet-panel`, `sheet-inspector`: the crops for 0, 2, 9 and 14 inserts (or
        // `--ns=`) side by side in one picture, for the owner to compare at a glance.
        if let Some(of) = case.strip_prefix("sheet-") {
            let ns: Vec<usize> = value("--ns=")
                .unwrap_or_else(|| "0,2,9,14".into())
                .split(',')
                .filter_map(|n| n.parse().ok())
                .collect();
            println!("{}", sheet(&dir, of, &ns, es, zoom, &o).display());
            continue;
        }
        println!("{}", window(&dir, case, es, zoom, &o).display());
    }
}

/// The crops of `of` for each chain length in `ns`, side by side on the theme's ground.
fn sheet(dir: &Path, of: &str, ns: &[usize], es: bool, zoom: f32, o: &Opts) -> PathBuf {
    let mut crops = Vec::new();
    let mut first = None;
    for &n in ns {
        let one = Opts {
            n,
            crop: true,
            map: false,
            ..*o
        };
        let shot = window(dir, of, es, zoom, &one);
        let crop = shot.with_file_name(format!(
            "{}-crop.png",
            shot.file_stem().and_then(|s| s.to_str()).unwrap_or("shot")
        ));
        if let Ok(px) = tiny_skia::Pixmap::load_png(&crop) {
            crops.push(px);
        }
        first.get_or_insert(shot);
    }
    let gap = (24.0 * zoom) as u32;
    let w: u32 = crops.iter().map(|c| c.width()).sum::<u32>() + gap * (crops.len() as u32 + 1);
    let h: u32 = crops.iter().map(|c| c.height()).max().unwrap_or(1) + gap * 2;
    let mut out = tiny_skia::Pixmap::new(w.max(1), h.max(1)).expect("sheet size");
    let ground = if o.paper { 0.80 } else { 0.10 };
    out.fill(tiny_skia::Color::from_rgba(ground, ground, ground, 1.0).expect("ground"));
    let mut x = gap as i32;
    for c in &crops {
        out.draw_pixmap(
            x,
            gap as i32,
            c.as_ref(),
            &tiny_skia::PixmapPaint::default(),
            tiny_skia::Transform::identity(),
            None,
        );
        x += (c.width() + gap) as i32;
    }
    let stem = first
        .as_deref()
        .and_then(|p| p.file_stem())
        .and_then(|s| s.to_str())
        .unwrap_or("sheet")
        .to_string();
    // `panel-0-grow-lines-en-200` -> `sheet-panel-grow-lines-en-200`.
    let rest = stem.splitn(3, '-').nth(2).unwrap_or(&stem).to_string();
    let to = dir.join(format!("sheet-{of}-{rest}.png"));
    let _ = out.save_png(&to);
    to
}

/// The scene: a lead vocal on the first free strip (In 1, armed) with `n` inserts, a
/// compressor with look-ahead among them so the clock shows a delay; the demo's levels.
fn scene(app: &mut CantusApp, n: usize) -> StripId {
    app.rec.demo_inputs = Some(vec![0.42, 0.05, 0.3, 0.28, 0.0, 0.0, 0.0, 0.0]);
    app.audio_setup.demo = Some(cantus_ui::audio_setup::Live {
        live: true,
        driver: "ASIO".into(),
        device: "Scarlett 8i6 USB".into(),
        input: Some("Scarlett 8i6 USB".into()),
        rate: 48_000.0,
        block: 256,
        in_channels: 8,
        out_channels: 2,
        ..Default::default()
    });
    let p = app.project();
    let vocal = p
        .strips
        .iter()
        .find(|s| s.on_desk() && p.strip_is_free(s))
        .map(|s| s.id)
        .expect("a free strip");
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
    // The chain, laid straight into the project: past ten the add command refuses until
    // the model's limit goes (this round's step 2), and the picture is of the look.
    let mut project = app.project().clone();
    let slots: Vec<_> = (0..n)
        .map(|i| {
            let kind = CHAIN[i % CHAIN.len()];
            let mut slot = app.bus.new_effect(kind);
            if kind == EffectKind::Compressor {
                // A look-ahead is a latency: the clock shows it.
                let _ = slot.spec.set("look", 5.0);
            }
            slot
        })
        .collect();
    if let Some(st) = project.strips.iter_mut().find(|s| s.id == vocal) {
        st.effects = slots;
    }
    app.replace_project(project);
    vocal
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
    let tmp = std::env::temp_dir().join("cantus-shoot-inserts");
    app.settings_path = tmp.join("settings.json");
    app.layouts_path = tmp.join("layouts.json");
    app.keymap_path = tmp.join("keymap.toml");
    app.appearance_path = tmp.join("appearance.json");
    app.appearance.mode = if o.paper { Mode::Light } else { Mode::Dark };
    app.attach(&ctx);
    studio::studio(&mut app, 256);
    let vocal = scene(&mut app, o.n);
    let mut next = app.settings.look.clone();
    next.more.insert_slots = o.slots;
    next.more.input_row = o.row;
    views::owner_look::set(&mut app, next);
    if o.offset {
        app.exec(Command::SetStripDelay {
            id: vocal,
            delay_ms: -2.5,
        });
    }
    app.show_central(CentralView::Mixer);
    views::mixer::set_width_mode(&mut app, WidthMode::Wide);
    let inspector = case == "inspector";
    if inspector {
        app.show_pane(Pane::Inspector);
    } else {
        views::mixer::set_inserts_panel(&mut app, true);
    }
    let out_menu = case == "output-menu";
    if out_menu {
        app.engine.set_fake_outputs(o.outs, &[]);
        let other = app
            .project()
            .strips
            .iter()
            .find(|s| s.on_desk() && s.id != vocal)
            .map(|s| s.id);
        if let Some(c) = other.and_then(|x| {
            views::strip_outs::command(
                app.project(),
                x,
                views::strip_outs::Target::Device(cantus_core::DeviceOut::stereo(2)),
            )
        }) {
            app.exec(c);
        }
    }
    app.select_strip(vocal);
    app.sync_engine();
    let mut audio = vec![0f32; 800 * 2];
    let points = vec2(o.size.0, o.size.1);
    let name = format!(
        "{case}-{}-{}-{}{}{}-{}-{}",
        o.n,
        match o.slots {
            Slots::Grow => "grow",
            Slots::Ten => "ten",
            Slots::Inspector => "inspector",
        },
        match o.row {
            RowLook::Compact => "compact",
            RowLook::Lines => "lines",
            RowLook::Labelled => "labelled",
        },
        if o.offset { "-offset" } else { "" },
        if o.paper { "-paper" } else { "" },
        if es { "es" } else { "en" },
        (zoom * 100.0).round() as u32
    );
    let path = dir.join(format!("{name}.png"));
    let mut frames = 0;
    let names: Vec<String> = NAMES.iter().map(|s| s.to_string()).collect();
    raster::shoot_events(
        &ctx,
        points,
        zoom,
        40,
        Some(&path),
        |f, _| {
            let mut ev = Vec::new();
            if out_menu && f == 30 {
                if let Some(c) = views::input_well::row::drawn("insert-panel", "output", vocal)
                    .map(|r| r.center())
                {
                    ev.push(egui::Event::PointerMoved(c));
                    for pressed in [true, false] {
                        ev.push(egui::Event::PointerButton {
                            pos: c,
                            button: egui::PointerButton::Primary,
                            pressed,
                            modifiers: egui::Modifiers::NONE,
                        });
                    }
                }
            }
            ev
        },
        |root| {
            frames += 1;
            if frames == 2 {
                app.workspace.toggle_fold(Pane::Arrangement);
            }
            // The interface's own channel names (a driver's, or the user's from
            // *Channels & routing…*), where every input menu reads them.
            cantus_ui::audio_setup::names::set_inputs(&names);
            for _ in 0..3 {
                processor.process(&mut audio, 2);
            }
            app.frame(root);
        },
    );
    let salt = if inspector {
        "inspector"
    } else {
        "insert-panel"
    };
    if o.crop {
        crop(&path, salt, vocal, zoom, inspector, points);
    }
    let shapes = raster::take_shapes();
    if o.map && !shapes.is_empty() {
        let mut focus = egui::Rect::NOTHING;
        for r in views::input_well::row::drawn_all() {
            focus = focus.union(r.expand(4.0));
        }
        for i in 0..64 {
            if let Some(r) = views::mixer_inserts::slot_rect(i) {
                focus = focus.union(r);
            }
        }
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, points);
        map::write(&path, &shapes, zoom, focus.intersect(screen));
    }
    path
}

/// The panel's (or the inspector's) region of the picture at its own pixels: from the
/// input row up to the panel's head, down to the window's foot.
fn crop(path: &Path, salt: &str, strip: StripId, zoom: f32, inspector: bool, points: egui::Vec2) {
    // The row's whole width: the pickup, the input and the clock, whatever the look.
    let r = ["pickup", "input", "delay"]
        .iter()
        .filter_map(|part| views::input_well::row::drawn(salt, part, strip))
        .fold(egui::Rect::NOTHING, |a, b| a.union(b));
    if !r.is_positive() {
        return;
    }
    let Ok(img) = tiny_skia::Pixmap::load_png(path) else {
        return;
    };
    let (w, h) = (img.width() as f32, img.height() as f32);
    let (x0, y0, x1, y1) = if inspector {
        (r.left() - 16.0, r.top() - 90.0, r.right() + 16.0, points.y)
    } else {
        (r.left() - 10.0, r.top() - 34.0, r.right() + 10.0, points.y)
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
