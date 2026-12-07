//! r46:clip-make — *Clip from selection* and *Make…* without a screen (ADR 0180).
//!
//! ```text
//! cargo run -p cantus-ui --example shoot_clip_make -- <out_dir> [case…]
//! ```
//!
//! The whole window in the default theme (Slate Lapis Calm at night, Slate Lapis Paper by
//! day), English and Spanish (`CANTUS_SHOOT_LANG=es`), at 100 % (1280 × 720) and 125 %
//! (1920 × 1080): a song with a verse and a chorus, a sung phrase on its own track, the time
//! selection over two of its bars. Cases: `window` (the song, the mock-up's background),
//! `panel` (*Make… riser* made of those bars, its panel open over the window).
//! The audio is synthesised into a temporary folder; nothing is read from the machine.

use cantus_core::arrange::{Section, SectionId};
use cantus_core::make::Kind;
use cantus_core::{AudioSource, AudioSourceId, Color, Project, Ticks};
use cantus_engine::EngineHandle;
use cantus_ui::kit::appearance::Mode;
use cantus_ui::{raster, CantusApp};
use std::f32::consts::TAU;
use std::path::{Path, PathBuf};
use std::time::Duration;

#[path = "shots_common/map.rs"]
mod map;

const RATE: u32 = 48_000;

fn bar(n: i64) -> Ticks {
    Ticks(Ticks::beats(4).0 * n)
}

/// A sung phrase: syllables of a harmonic tone with vibrato, rests between them.
fn vocal(path: &Path, seconds: f32) {
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: RATE,
        bits_per_sample: 16,
        sample_format: hound::SampleFormat::Int,
    };
    let mut w = hound::WavWriter::create(path, spec).expect("wav");
    let notes = [
        (0.1, 0.9, 220.0f32),
        (1.0, 1.7, 247.0),
        (2.1, 3.3, 262.0),
        (4.0, 5.1, 247.0),
        (5.5, 7.5, 220.0),
    ];
    let frames = (RATE as f32 * seconds) as usize;
    for i in 0..frames {
        let t = i as f32 / RATE as f32;
        let tt = t % 8.0;
        let v = match notes.iter().find(|(a, b, _)| tt >= *a && tt < *b) {
            Some(&(a, b, f)) => {
                let u = (tt - a) / (b - a);
                let env = (u * 12.0).min(1.0) * ((1.0 - u) * 6.0).min(1.0);
                let vib = 1.0 + 0.006 * (TAU * 5.5 * t).sin();
                (1..6)
                    .map(|h| (TAU * f * vib * h as f32 * t).sin() / h as f32)
                    .sum::<f32>()
                    * env
                    * 0.32
            }
            None => 0.0,
        };
        w.write_sample((v.clamp(-1.0, 1.0) * 32767.0) as i16)
            .expect("sample");
    }
    w.finalize().expect("finalize");
}

/// The demo song with a verse and a chorus, and a sung phrase on its own track.
fn song(dir: &Path) -> Project {
    let mut p = cantus_ui::demos::startup_project();
    p.tempo_bpm = 120.0;
    p.sections.clear();
    for (from, len, name) in [(0, 8, "Verso"), (8, 8, "Estribillo")] {
        let id = SectionId(p.alloc_id());
        p.sections.push(Section {
            id,
            start: bar(from),
            length: bar(len),
            name: name.into(),
            color: None,
        });
    }
    let path = dir.join("voz.wav");
    vocal(&path, 16.0);
    let id = AudioSourceId(p.alloc_id());
    p.audio_pool.push(AudioSource {
        id,
        name: "Voz principal".into(),
        path: path.to_string_lossy().into_owned(),
        sample_rate: RATE,
        channels: 1,
        frames: RATE as u64 * 16,
        sha256: None,
        recorded: false,
    });
    let mut t = p.make_track("Voz principal");
    t.color = Color::PALETTE[5];
    let c = p.make_audio_clip("Voz principal", id, bar(0), bar(8));
    t.clips.push(c);
    p.tracks.insert(0, t);
    p
}

#[derive(Clone, Copy)]
struct Opts {
    panel: bool,
    /// The kind the panel shows (the riser when `None`).
    kind: Option<Kind>,
    /// Also the map and the ground for the display checker (ADR 0175).
    map: bool,
}

#[allow(clippy::too_many_arguments)]
fn shoot(dir: &Path, tmp: &Path, name: &str, dark: bool, size: (f32, f32), zoom: f32, opts: Opts) {
    let panel = opts.panel;
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let mut app = CantusApp::from_parts(Some(song(tmp)), EngineHandle::dummy(), false);
    app.settings_path = tmp.join("settings.json");
    app.layouts_path = tmp.join("layouts.json");
    app.keymap_path = tmp.join("keymap.toml");
    app.appearance_path = tmp.join("appearance.json");
    app.appearance.mode = if dark { Mode::Dark } else { Mode::Light };
    app.attach(&ctx);
    for s in app.project().audio_pool.clone() {
        let _ = app.peaks.lookup(&s, app.audio_base(), None);
    }
    app.peaks.wait_idle(Duration::from_secs(30));
    if let Some(t) = app.project().tracks.first().map(|t| t.id) {
        app.select_track(t);
    }
    app.time_selection = Some((bar(4), bar(6)));
    app.last_selection = cantus_ui::clipboard::SelKind::Time;
    if panel {
        // *Make… riser* over the two bars: the riser ends on the chorus, its panel open.
        app.make_riser();
        app.engine.samples.set_pitch_background(false);
        if let Some(kind) = opts.kind {
            if let Some((t, c)) = cantus_ui::views::clip_make_panel::editing() {
                let bars = kind.presets()[0].bars;
                cantus_ui::clip_make::lay_kind(
                    &mut app,
                    t,
                    c,
                    cantus_core::make::Aim::Section,
                    kind.default_make(),
                    bars,
                    None,
                );
            }
        }
        app.sync_engine();
    }
    let (w, h) = size;
    let points = egui::vec2(w / zoom, h / zoom);
    let path = dir.join(format!("{name}.png"));
    // The made clip's render in, so the picture draws it (not the source while it waits).
    if panel {
        app.sync_engine();
        // An offline compile attaches the made clip's render (and waits for it).
        let project = app.project().clone();
        let _ = app.engine.compile_for_render(&project, 1);
    }
    raster::keep_shapes(opts.map);
    raster::shoot(&ctx, points, zoom, 8, Some(&path), |root| app.frame(root));
    if opts.map {
        let shapes = raster::take_shapes();
        let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, points);
        // The panel: the topmost window (the dialogs' order).
        let focus = ctx
            .memory(|m| {
                m.areas()
                    .top_layer_id(egui::Order::Foreground)
                    .and_then(|l| m.area_rect(l.id))
            })
            .unwrap_or(screen);
        // What lies under the dialogs' scrim (the window behind the panel, dimmed) is not
        // the panel's: only the shapes painted after the scrim are judged.
        let from = shapes
            .iter()
            .rposition(|c| match &c.shape {
                egui::Shape::Rect(r) => r.rect.contains_rect(screen.shrink(1.0)),
                _ => false,
            })
            .map_or(0, |i| i + 1);
        map::write(&path, &shapes[from..], zoom, focus.intersect(screen));
        raster::keep_shapes(false);
    }
    cantus_ui::views::clip_make_panel::close();
    println!("{}", path.display());
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = args
        .next()
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/shoot-clip-make"));
    let only: Vec<String> = args.collect();
    std::fs::create_dir_all(&dir).expect("create the output directory");
    let lang = match std::env::var("CANTUS_SHOOT_LANG").as_deref() {
        Ok("es") => cantus_ui::i18n::Locale::Es,
        _ => cantus_ui::i18n::Locale::En,
    };
    cantus_ui::i18n::set_locale(lang);
    let tag = if lang == cantus_ui::i18n::Locale::Es {
        "es"
    } else {
        "en"
    };
    let tmp = std::env::temp_dir().join(format!("cantus-shoot-clip-make-{}", std::process::id()));
    std::fs::create_dir_all(&tmp).expect("temp dir");
    let want = |c: &str| only.is_empty() || only.iter().any(|o| o == c);
    if want("window") {
        for (light, dark) in [("night", true), ("paper", false)] {
            for (zoom_tag, size, zoom) in [
                ("100", (1280.0, 720.0), 1.0),
                ("125", (1920.0, 1080.0), 1.25),
            ] {
                let name = format!("window-{light}-{tag}-{zoom_tag}");
                let opts = Opts {
                    panel: false,
                    kind: None,
                    map: false,
                };
                shoot(&dir, &tmp, &name, dark, size, zoom, opts);
            }
        }
    }
    if want("panel") {
        for (light, dark) in [("night", true), ("paper", false)] {
            for (zoom_tag, size, zoom) in [
                ("100", (1280.0, 760.0), 1.0),
                ("125", (1920.0, 1080.0), 1.25),
            ] {
                let name = format!("panel-{light}-{tag}-{zoom_tag}");
                let opts = Opts {
                    panel: true,
                    kind: None,
                    map: false,
                };
                shoot(&dir, &tmp, &name, dark, size, zoom, opts);
            }
        }
    }
    // `kinds`: the panel on each of the other five kinds (Night, 125 %).
    if want("kinds") {
        for kind in Kind::ALL.into_iter().skip(1) {
            let name = format!("kind-{}-night-{tag}-125", kind.id());
            let opts = Opts {
                panel: true,
                kind: Some(kind),
                map: false,
            };
            shoot(&dir, &tmp, &name, true, (1920.0, 1080.0), 1.25, opts);
        }
    }
    // `check`: the shots the display checker reads (each with its map and ground): the
    // riser in both lights, every kind, and the window at its least size.
    if want("check") {
        let opts = Opts {
            panel: true,
            kind: None,
            map: true,
        };
        shoot(
            &dir,
            &tmp,
            &format!("check-riser-night-{tag}-125"),
            true,
            (1920.0, 1080.0),
            1.25,
            opts,
        );
        shoot(
            &dir,
            &tmp,
            &format!("check-riser-paper-{tag}-100"),
            false,
            (1280.0, 760.0),
            1.0,
            opts,
        );
        let least = cantus_ui::views::clip_make_panel::MIN + egui::vec2(16.0, 16.0);
        shoot(
            &dir,
            &tmp,
            &format!("check-least-night-{tag}-100"),
            true,
            (least.x, least.y),
            1.0,
            opts,
        );
        for kind in Kind::ALL.into_iter().skip(1) {
            let opts = Opts {
                panel: true,
                kind: Some(kind),
                map: true,
            };
            shoot(
                &dir,
                &tmp,
                &format!("check-{}-night-{tag}-125", kind.id()),
                true,
                (1920.0, 1080.0),
                1.25,
                opts,
            );
        }
    }
    let _ = std::fs::remove_dir_all(&tmp);
}
