//! Round 48, `desk` (ADR 0184): the desk's pictures beside the approved boards
//! (`docs/round48/design/desk/`) — the whole window headless, 1 px = 1 pt, in the boards'
//! three looks (Slate Lapis Calm, Intense and Paper).
//!
//! `cargo run -p cantus-ui --example shoot_desk -- <dir> [--look=calm|night|paper]
//! [--lang=en|es] [--zoom=1] [case…]` writes
//! `<case>-<look>-<lang>.png`. Cases: `mixer-wide`, `mixer-compact`, `mixer-large` (the song
//! dressed as board 4 dresses it: sixteen strips, 13 and 17–20 empty, 5 chosen, 1–4 going
//! to it, 7 automated, 8 muted, 11 armed), `rack`, and `knobs` (boards 1 and 2: every state
//! of the desk's knob and of the mini one, beside nothing else).

use cantus_core::{Color, Project, StripId};
use cantus_engine::EngineHandle;
use cantus_ui::app::{CantusApp, CentralView};
use cantus_ui::kit::appearance::Mode;
use cantus_ui::raster;
use cantus_ui::views::mixer::layout::WidthMode;
use cantus_ui::views::workspace::Pane;
use std::path::{Path, PathBuf};

#[path = "shots_common/studio.rs"]
mod studio;

const SIZE: (f32, f32) = (1920.0, 1080.0);
const LOOKS: [(&str, &str, bool); 3] = [
    ("calm", "slate_lapis_calm", true),
    ("night", "slate_lapis_night", true),
    ("paper", "slate_lapis_paper", false),
];

/// Board 4's strips: the name, the colour, the pan, the fader (dB); an empty name is an
/// empty strip.
const STRIPS: [(&str, u32, f32, f32); 20] = [
    ("Bombo", 0xEBB64D, 0.0, -4.0),
    ("Caja", 0xEBB64D, -0.1, -5.0),
    ("Hi-hat", 0xEBB64D, 0.3, -9.0),
    ("Toms", 0xEBB64D, 0.0, -8.0),
    ("Batería", 0xEBB64D, 0.0, -3.0),
    ("Bajo", 0x86B6F2, 0.0, -4.5),
    ("Acordes", 0x4FC6C0, -0.35, -9.5),
    ("Pad", 0x4FC6C0, 0.4, -12.0),
    ("Lead", 0xB99AF5, 0.1, -7.0),
    ("Arpa", 0xB99AF5, -0.25, -10.0),
    ("Voz", 0xEC9AC6, 0.0, -5.0),
    ("Coros", 0xEC9AC6, 0.0, -11.0),
    ("", 0, 0.0, 0.0),
    ("Sala", 0xA3D277, 0.0, -8.0),
    ("Eco", 0xA3D277, 0.0, -9.0),
    ("Voces", 0xEC9AC6, 0.0, -6.0),
    ("", 0, 0.0, 0.0),
    ("", 0, 0.0, 0.0),
    ("", 0, 0.0, 0.0),
    ("", 0, 0.0, 0.0),
];

/// The song the program opens on, its desk dressed as board 4's.
fn board() -> Project {
    let mut p = cantus_ui::demos::startup_project();
    while p.strips.len() < STRIPS.len() {
        let id = StripId(p.alloc_id());
        p.strips.push(cantus_core::MixerStrip::fresh(id));
    }
    let ids: Vec<StripId> = p.strips.iter().map(|s| s.id).collect();
    let (bus, hall, echo) = (ids[4], ids[13], ids[14]);
    for (i, (name, rgb, pan, gain)) in STRIPS.iter().enumerate() {
        let s = &mut p.strips[i];
        s.sends.clear();
        s.output = None;
        s.group = None;
        s.vcas.clear();
        if name.is_empty() {
            *s = cantus_core::MixerStrip::fresh(s.id);
            continue;
        }
        s.kind = Default::default();
        s.dock = Default::default();
        s.name = (*name).into();
        s.color = Some(Color {
            r: (rgb >> 16) as u8,
            g: (rgb >> 8) as u8,
            b: *rgb as u8,
        });
        s.pan = *pan;
        s.gain_db = *gain;
        s.muted = i == 7;
        s.soloed = false;
        if i < 4 {
            s.output = Some(bus);
        }
        if (6..12).contains(&i) {
            s.sends.push(cantus_core::Send::new(hall));
            s.sends.push(cantus_core::Send::new(echo));
        }
    }
    p.strips.truncate(STRIPS.len());
    p.strip_groups.clear();
    // Every strip with a name is fed: the tracks in turn, the buses left out.
    let fed: Vec<StripId> = (0..16)
        .filter(|i| ![4, 12, 13, 14].contains(i))
        .map(|i| ids[i])
        .collect();
    for (i, t) in p.tracks.iter_mut().enumerate() {
        let to = fed[i % fed.len()];
        t.strip = Some(to);
        t.armed = to == ids[10];
    }
    p
}

struct Look {
    name: &'static str,
    preset: &'static str,
    dark: bool,
    zoom: f32,
    es: bool,
}

fn window(dir: &Path, case: &str, look: &Look) -> PathBuf {
    cantus_ui::i18n::set_locale(if look.es {
        cantus_ui::i18n::Locale::Es
    } else {
        cantus_ui::i18n::Locale::En
    });
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let (engine, mut processor) = EngineHandle::manual(48_000.0);
    let rack = case == "rack";
    let project = if rack {
        cantus_ui::demos::startup_project()
    } else {
        board()
    };
    let mut app = CantusApp::from_parts(Some(project), engine, false);
    // Never touch the user's files.
    let tmp = std::env::temp_dir().join("cantus-shoot-desk");
    app.settings_path = tmp.join("settings.json");
    app.layouts_path = tmp.join("layouts.json");
    app.keymap_path = tmp.join("keymap.toml");
    app.appearance_path = tmp.join("appearance.json");
    app.appearance.mode = if look.dark { Mode::Dark } else { Mode::Light };
    let mode = app.appearance.mode;
    app.appearance
        .assign(mode, format!("preset:{}", look.preset));
    app.attach(&ctx);
    studio::studio(&mut app, 256);
    if rack {
        app.show_central(CentralView::ChannelRack);
    } else {
        app.show_central(CentralView::Mixer);
        let to = match case {
            "mixer-compact" => WidthMode::Compact,
            "mixer-large" => WidthMode::Xl,
            _ => WidthMode::Wide,
        };
        cantus_ui::views::mixer::set_width_mode(&mut app, to);
        let ids: Vec<StripId> = app.project().strips.iter().map(|s| s.id).collect();
        app.automate(cantus_core::AutoTarget::StripPan(ids[6]));
        app.select_strip(ids[4]);
    }
    app.sync_engine();
    app.toggle_play();
    let mut audio = vec![0f32; 800 * 2];
    let points = egui::vec2(SIZE.0 / look.zoom, SIZE.1 / look.zoom);
    let lang = if look.es { "es" } else { "en" };
    let path = dir.join(format!("{case}-{}-{lang}.png", look.name));
    let mut frames = 0;
    raster::shoot(&ctx, points, look.zoom, 30, Some(&path), |root| {
        frames += 1;
        if frames == 2 {
            app.workspace.toggle_fold(Pane::Arrangement);
        }
        for _ in 0..3 {
            processor.process(&mut audio, 2);
        }
        app.frame(root);
    });
    path
}

/// Boards 1 and 2, drawn by the app's own painters at 1:1 and 4:1: every state of the desk's
/// calm knob on its plate (Ø28, then Ø20) and of the plain mini one (the panel's, a strip's).
fn knobs(dir: &Path, look: &Look) -> PathBuf {
    use cantus_ui::kit::automate::Drivers;
    use cantus_ui::kit::knob::{KnobLook, KnobSize};
    use cantus_ui::kit::knob_calm::{self, Ground};
    use cantus_ui::kit::{with_brush, Fill, State, Style};
    use egui::{pos2, vec2, Rect};
    let (_, make) = cantus_ui::kit::appearance::PRESETS
        .iter()
        .find(|(k, _)| *k == look.preset)
        .expect("a preset");
    let t = make().kit_tokens();
    let path = dir.join(format!("knobs-{}.png", look.name));
    let ctx = egui::Context::default();
    let zoom = look.zoom;
    let auto = Drivers {
        clip: true,
        ..Drivers::default()
    };
    // At rest at the default, off it, hovered, held, automated, off, modulated.
    let states: [(f32, State, Drivers, bool); 7] = [
        (0.5, State::REST, Drivers::default(), false),
        (0.325, State::REST, Drivers::default(), false),
        (0.325, State::HOVER, Drivers::default(), false),
        (
            0.325,
            State {
                active: true,
                ..State::HOVER
            },
            Drivers::default(),
            false,
        ),
        (0.325, State::REST, auto, false),
        (
            0.325,
            State {
                disabled: true,
                ..State::REST
            },
            Drivers::default(),
            false,
        ),
        (0.325, State::REST, Drivers::default(), true),
    ];
    let size = vec2(520.0, 250.0);
    raster::shoot(&ctx, size, zoom, 3, Some(&path), |ui| {
        let s = Style::new(t);
        let painter = ui.painter().clone();
        with_brush(&painter, |b| {
            b.rect(
                Rect::from_min_size(pos2(0.0, 0.0), size),
                Fill::Solid(t.ink),
            );
            let rings = [(0.14, t.modulated)];
            let mut row = |y: f32, w: f32, h: f32, r: f32, inset: f32, corner: f32| {
                for (i, (v, st, d, m)) in states.iter().enumerate() {
                    let x = 10.0 + i as f32 * (w + 6.0);
                    let strip = Rect::from_min_size(pos2(x, y), vec2(w, h));
                    b.rect(strip, Fill::Solid(t.strip));
                    let ph = knob_calm::plate_height(r);
                    let plate =
                        Rect::from_min_size(pos2(x + inset, y + 20.0), vec2(w - 2.0 * inset, ph));
                    knob_calm::plate(b, plate, corner, &s);
                    let k = KnobLook {
                        rings: if *m { &rings } else { &[] },
                        live: m.then_some(v + 0.09),
                        ..KnobLook::new(KnobSize::Mini, *v, 0.5)
                    };
                    knob_calm::paint(b, plate.center(), &s, r, *st, &k, *d);
                }
            };
            row(10.0, 62.0, 90.0, 14.0, 5.0, 10.0);
            row(110.0, 32.0, 70.0, 10.0, 2.0, 8.0);
            for (j, (ground, fill)) in [(Ground::Panel, t.panel), (Ground::Strip, t.strip)]
                .into_iter()
                .enumerate()
            {
                let y = 190.0 + j as f32 * 30.0;
                b.rect(
                    Rect::from_min_size(pos2(10.0, y), vec2(500.0, 28.0)),
                    Fill::Solid(fill),
                );
                for (i, (v, st, d, m)) in states.iter().enumerate() {
                    let k = KnobLook {
                        rings: if *m { &rings } else { &[] },
                        ..KnobLook::new(KnobSize::Mini, *v, 0.5)
                    };
                    let c = pos2(30.0 + i as f32 * 38.0, y + 14.0);
                    knob_calm::paint_mini(b, c, &s, 8.5, ground, *st, &k, *d);
                }
            }
        });
    });
    path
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
    let only = value("--look=");
    let zoom = value("--zoom=").and_then(|z| z.parse().ok()).unwrap_or(1.0);
    let es = value("--lang=").as_deref() != Some("en");
    let named: Vec<&str> = rest
        .iter()
        .filter(|a| !a.starts_with("--"))
        .map(String::as_str)
        .collect();
    let cases = if named.is_empty() {
        vec!["mixer-wide", "mixer-compact", "rack"]
    } else {
        named
    };
    for case in cases {
        for (name, preset, dark) in LOOKS {
            if only.as_deref().is_some_and(|o| o != name) {
                continue;
            }
            let look = Look {
                name,
                preset,
                dark,
                zoom,
                es,
            };
            let path = if case == "knobs" {
                knobs(&dir, &look)
            } else {
                window(&dir, case, &look)
            };
            println!("{}", path.display());
        }
    }
}
