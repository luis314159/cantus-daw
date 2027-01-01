//! Round 51, the main window's editors beside their boards (`docs/round51/window/`): the
//! piano roll (`pianoroll-A`), the inspector (`inspector-AB`, left), the browser
//! (`navegador-AB`, left), the top bar (`barra-AB`, top), the tempo's parts
//! (`peticion-tempo`) and the keyboard's names (`peticion-teclado`) — in Slate Lapis Calm,
//! Night and Paper, at 100 % and 200 %, on the song the program opens on, playing.
//!
//! `cargo run -p cantus-ui --example shoot_editors51 -- <dir> [filter…]` writes
//! `editors-<screen>-<theme>-<100|200>.png`; a filter keeps the names containing it.

use cantus_engine::EngineHandle;
use cantus_ui::kit::appearance::Mode;
use cantus_ui::raster::{self, Canvas};
use cantus_ui::{demos, CantusApp};
use egui::{Pos2, Rect, Vec2};
use std::path::{Path, PathBuf};

#[path = "shots_common/studio.rs"]
mod studio;

const THEMES: [(&str, &str); 3] = [
    ("calm", "slate_lapis_calm"),
    ("night", "slate_lapis_night"),
    ("paper", "slate_lapis_paper"),
];

fn context() -> egui::Context {
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    ctx
}

/// The application on the song, in `preset`, with a working studio; never the user's files.
fn studio(ctx: &egui::Context, preset: &str, engine: EngineHandle) -> CantusApp {
    let dark = cantus_ui::kit::appearance::PRESETS
        .iter()
        .find(|(id, _)| *id == preset)
        .is_none_or(|(_, theme)| theme().dark);
    let mut app = CantusApp::from_parts(Some(demos::startup_project()), engine, false);
    let tmp = std::env::temp_dir().join("cantus-shoot-editors51");
    app.settings_path = tmp.join("settings.json");
    app.layouts_path = tmp.join("layouts.json");
    app.keymap_path = tmp.join("keymap.toml");
    app.appearance_path = tmp.join("appearance.json");
    app.appearance.mode = if dark { Mode::Dark } else { Mode::Light };
    let mode = app.appearance.mode;
    app.appearance.assign(mode, format!("preset:{preset}"));
    app.attach(ctx);
    studio::studio(&mut app, 256);
    app.samples.content_root = Some(tmp.join("Content"));
    app.settings.sample_folders.clear();
    app.settings.stage.hidden = true;
    app.set_status(String::new());
    app
}

/// The empty strips off the desk, the chords' strip selected, a few bars played.
fn ready(app: &mut CantusApp, processor: &mut cantus_engine::Processor) {
    let empty: Vec<_> = app
        .project()
        .strips
        .iter()
        .filter(|s| s.name.is_empty() && s.effects.is_empty())
        .map(|s| s.id)
        .collect();
    for id in empty {
        app.exec(cantus_core::Command::RemoveStrip { id });
    }
    if let Some(strip) = app.project().tracks.get(5).and_then(|t| t.strip) {
        app.select_strip(strip);
    }
    app.sync_engine();
    app.seek(cantus_core::Ticks::beats(6 * 4 + 2));
    app.toggle_play();
    let mut audio = vec![0f32; 800 * 2];
    for _ in 0..40 {
        processor.process(&mut audio, 2);
    }
}

/// The lead's clip (Lead in Drop), for the piano roll.
fn lead(app: &mut CantusApp) {
    let pick = app
        .project()
        .tracks
        .get(7)
        .and_then(|t| t.clips.first().map(|c| (t.id, c.id)));
    if let Some((t, c)) = pick {
        app.select_clip(t, c);
    }
}

type Draw = fn(&mut CantusApp, &mut egui::Ui);
type Pointer = fn(&CantusApp, usize) -> Option<Pos2>;

/// One view alone, `size` points at `ppp`, after `setup`; `pointer` hovers it.
fn alone(
    preset: &str,
    size: (f32, f32),
    ppp: f32,
    setup: fn(&mut CantusApp),
    draw: Draw,
    pointer: Pointer,
) -> Canvas {
    let ctx = context();
    let (engine, mut processor) = EngineHandle::manual(48_000.0);
    let mut app = studio(&ctx, preset, engine);
    ready(&mut app, &mut processor);
    setup(&mut app);
    let mut audio = vec![0f32; 800 * 2];
    let app = std::cell::RefCell::new(app);
    raster::shoot_events(
        &ctx,
        Vec2::new(size.0, size.1),
        ppp,
        12,
        None,
        |f, _| {
            pointer(&app.borrow(), f)
                .map(egui::Event::PointerMoved)
                .into_iter()
                .collect()
        },
        |root| {
            processor.process(&mut audio, 2);
            let mut a = app.borrow_mut();
            a.engine.poll();
            let fill = cantus_ui::kit::Style::current().t.panel;
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE.fill(fill))
                .show(root, |ui| draw(&mut a, ui));
        },
    )
}

/// The whole window, `size` points at `ppp`.
fn window(preset: &str, size: (f32, f32), ppp: f32, setup: fn(&mut CantusApp)) -> Canvas {
    let ctx = context();
    let (engine, mut processor) = EngineHandle::manual(48_000.0);
    let mut app = studio(&ctx, preset, engine);
    ready(&mut app, &mut processor);
    setup(&mut app);
    let mut audio = vec![0f32; 800 * 2];
    raster::shoot(&ctx, Vec2::new(size.0, size.1), ppp, 14, None, |root| {
        processor.process(&mut audio, 2);
        app.frame(root);
        if app.status.error {
            app.status.error = false;
            app.status.text.clear();
        }
    })
}

/// The lead's strip in the inspector: it sounds at the shot's place, so its meter is live.
fn lead_strip(app: &mut CantusApp) {
    if let Some(strip) = app.project().tracks.get(7).and_then(|t| t.strip) {
        app.select_strip(strip);
    }
}

/// A free strip in the inspector: nothing plays into it, its input in sight.
fn free_strip(app: &mut CantusApp) {
    // (`ready` took the empty strips off the desk.)
    let strip = app.bus.new_strip("");
    let (id, index) = (strip.id, app.project().strips.len());
    app.exec(cantus_core::Command::InsertStrip {
        index,
        strip: Box::new(strip),
    });
    app.select_strip(id);
}

/// The same strip once it records the interface's input 1.
fn audio_strip(app: &mut CantusApp) {
    use cantus_ui::views::input_well::{self as well, Choice};
    free_strip(app);
    if let Some(id) = app.selected_strip {
        well::apply(app, id, &Choice::Input(cantus_core::TrackInput::mono(0)));
        app.select_strip(id);
    }
}

fn none(_: &CantusApp, _: usize) -> Option<Pos2> {
    None
}
fn nothing(_: &mut CantusApp) {}

fn draw_roll(app: &mut CantusApp, ui: &mut egui::Ui) {
    cantus_ui::views::piano_roll::show(app, ui);
}
fn draw_inspector(app: &mut CantusApp, ui: &mut egui::Ui) {
    cantus_ui::views::inspector::show(app, ui);
}
fn draw_browser(app: &mut CantusApp, ui: &mut egui::Ui) {
    cantus_ui::views::samples_browser::show(app, ui);
}

/// The browser on the shot's sounds, a folder open, Pad Swell chosen.
fn sounds(app: &mut CantusApp) {
    let dir = cantus_ui::shot_scene::demo_sounds();
    app.settings.sample_folders.push(dir.clone());
    app.samples.open.insert(dir.clone());
    app.samples.refresh();
    app.samples.selected = Some(dir.join("Pad Swell F#m.wav"));
}

/// The keyboard with every key named (the request's «All»).
fn all_names(app: &mut CantusApp) {
    lead(app);
    cantus_ui::views::piano_roll::tech::set_key_names(app, true);
}

/// The pointer over the tempo's part `i` (4: none, 5: the metre's numerator, 6: its note).
fn on_part(app: &CantusApp, i: usize) -> Option<Pos2> {
    match i {
        0..=3 => Some(app.topbar.tempo_parts[i].center()),
        5 | 6 => Some(app.topbar.metre_parts[i - 5].center()),
        _ => None,
    }
}

fn save(canvas: &Canvas, crop: Option<Rect>, path: &Path) {
    let full = Rect::from_min_size(
        Pos2::ZERO,
        Vec2::new(canvas.width as f32, canvas.height as f32),
    );
    let r = crop.map_or(full, |c| c.intersect(full));
    let (x0, y0) = (r.min.x.round() as usize, r.min.y.round() as usize);
    let (w, h) = (r.width().round() as usize, r.height().round() as usize);
    let mut rgb = Vec::with_capacity(w * h * 3);
    for y in y0..y0 + h {
        for x in x0..x0 + w {
            rgb.extend_from_slice(&canvas.pixel(x, y)[..3]);
        }
    }
    let file = std::fs::File::create(path).expect("create the picture");
    let mut enc = png::Encoder::new(std::io::BufWriter::new(file), w as u32, h as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let mut writer = enc.write_header().expect("png header");
    writer.write_image_data(&rgb).expect("png data");
    println!("wrote {} ({w} x {h})", path.display());
}

fn run() {
    let mut args = std::env::args().skip(1);
    let dir = args.next().map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/round51/window/built")
    });
    let only: Vec<String> = args.collect();
    std::fs::create_dir_all(&dir).expect("output dir");
    let want = |n: &str| only.is_empty() || only.iter().any(|o| n.contains(o.as_str()));
    for (theme, preset) in THEMES {
        for (scale, ppp) in [("100", 1.0f32), ("200", 2.0)] {
            // r51:window — `CANTUS_SHOOT_LANG=es`: every look in Spanish, as the boards are.
            let all_es = std::env::var("CANTUS_SHOOT_LANG").is_ok_and(|l| l == "es");
            let lang = if theme == "paper" || all_es {
                cantus_ui::i18n::Locale::Es
            } else {
                cantus_ui::i18n::Locale::En
            };
            cantus_ui::i18n::set_locale(lang);
            let name = |screen: &str| format!("editors-{screen}-{theme}-{scale}");
            let n = name("roll");
            if want(&n) {
                let c = alone(preset, (1240.0, 640.0), ppp, lead, draw_roll, none);
                save(&c, None, &dir.join(format!("{n}.png")));
            }
            let n = name("keys");
            if want(&n) {
                let c = alone(preset, (1240.0, 640.0), ppp, all_names, draw_roll, none);
                let crop = Rect::from_min_size(Pos2::ZERO, Vec2::new(260.0, 640.0) * ppp);
                save(&c, Some(crop), &dir.join(format!("{n}.png")));
            }
            let n = name("inspector");
            if want(&n) {
                let c = alone(
                    preset,
                    (300.0, 900.0),
                    ppp,
                    lead_strip,
                    draw_inspector,
                    none,
                );
                save(&c, None, &dir.join(format!("{n}.png")));
            }
            for (screen, setup) in [
                ("free", free_strip as fn(&mut CantusApp)),
                ("audio", audio_strip),
            ] {
                let n = name(&format!("inspector-{screen}"));
                if want(&n) {
                    let c = alone(preset, (300.0, 900.0), ppp, setup, draw_inspector, none);
                    save(&c, None, &dir.join(format!("{n}.png")));
                }
            }
            let n = name("browser");
            if want(&n) {
                let c = alone(preset, (300.0, 1000.0), ppp, sounds, draw_browser, none);
                save(&c, None, &dir.join(format!("{n}.png")));
            }
            let n = name("topbar");
            if want(&n) {
                let c = window(preset, (1920.0, 1080.0), ppp, nothing);
                let crop = Rect::from_min_size(Pos2::ZERO, Vec2::new(1920.0, 44.0) * ppp);
                save(&c, Some(crop), &dir.join(format!("{n}.png")));
            }
            // The tempo with the pointer on each part, then the metre's two.
            for (i, part) in ["whole", "d1", "d2", "d3", "rest", "num", "den"]
                .iter()
                .enumerate()
            {
                let n = name(&format!("tempo-{part}"));
                if !want(&n) {
                    continue;
                }
                let ctx = context();
                let (engine, mut processor) = EngineHandle::manual(48_000.0);
                let mut app = studio(&ctx, preset, engine);
                ready(&mut app, &mut processor);
                let mut frame = 0usize;
                let at = std::cell::Cell::new(None);
                let c = raster::shoot_events(
                    &ctx,
                    Vec2::new(1920.0, 120.0),
                    ppp,
                    10,
                    None,
                    |_, _| {
                        at.get()
                            .map(egui::Event::PointerMoved)
                            .into_iter()
                            .collect()
                    },
                    |root| {
                        frame += 1;
                        app.frame(root);
                        if frame > 2 {
                            at.set(on_part(&app, i));
                        }
                    },
                );
                let well = app.topbar.tempo_well.unwrap_or(Rect::NOTHING);
                let crop = Rect::from_min_max(
                    Pos2::new(well.left() - 20.0, 0.0),
                    Pos2::new(well.right() + 120.0, 44.0),
                );
                let crop = Rect::from_min_max(crop.min * ppp, crop.max * ppp);
                save(&c, Some(crop), &dir.join(format!("{n}.png")));
            }
        }
    }
}

fn main() {
    std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(run)
        .expect("the shooting thread")
        .join()
        .expect("the shots");
}
