//! Round 48, `arrange` (ADR 0186): the arrangement beside board
//! `docs/round48/design/desk/5v2-arrangement-*` — the same ten rows, 1 px = 1 pt, in the
//! board's three looks.
//!
//! `cargo run -p cantus-ui --example shoot_arrange48 -- <dir> [--look=calm|night|paper|<preset>]
//! [--lang=en|es] [--zoom=1] [case…]` writes `<case>-<look>-<lang>.png`. Cases: `rest`,
//! `playing`, `drag`, `tall` (rows of 56), `window`, `window-playing`.

use cantus_core::{ClipId, Ticks, TrackId};
use cantus_engine::{EngineHandle, Meters};
use cantus_ui::kit::appearance::Mode;
use cantus_ui::{raster, views, CantusApp};
use std::path::{Path, PathBuf};

#[path = "shots_common/board5.rs"]
mod board5;
#[path = "shots_common/studio.rs"]
mod studio;

const LOOKS: [(&str, &str, bool); 3] = [
    ("calm", "slate_lapis_calm", true),
    ("night", "slate_lapis_night", true),
    ("paper", "slate_lapis_paper", false),
];

struct Look {
    name: String,
    preset: String,
    dark: bool,
    zoom: f32,
    es: bool,
}

/// The board's song in the look's own hues, as the board draws it.
fn song(tmp: &Path, look: &Look) -> cantus_core::Project {
    let mut p = board5::board(tmp);
    let make = cantus_ui::kit::appearance::PRESETS
        .iter()
        .find(|(id, _)| *id == look.preset)
        .map(|(_, make)| make)
        .expect("a preset");
    let t = make().kit_tokens();
    let of = |c: egui::Color32| cantus_core::Color {
        r: c.r(),
        g: c.g(),
        b: c.b(),
    };
    let hues = [
        t.hue_dynamics,
        t.hue_dynamics,
        t.hue_dynamics,
        t.hue_source,
        t.hue_output,
        t.hue_mod,
        t.hue_tone,
        t.hue_space,
        t.hue_source,
    ];
    for (track, hue) in p.tracks.iter_mut().zip(hues) {
        track.color = of(hue);
    }
    p
}

/// The clip of `track` (by its place) that is its `n`th.
fn at(app: &CantusApp, track: usize, n: usize) -> (TrackId, ClipId, Ticks) {
    let t = &app.project().tracks[track];
    (t.id, t.clips[n].id, t.clips[n].start)
}

fn shot(dir: &Path, tmp: &Path, case: &str, look: &Look) -> PathBuf {
    cantus_ui::i18n::set_locale(if look.es {
        cantus_ui::i18n::Locale::Es
    } else {
        cantus_ui::i18n::Locale::En
    });
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let mut app = CantusApp::from_parts(Some(song(tmp, look)), EngineHandle::dummy(), false);
    // Never touch the user's files.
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
    for s in app.project().audio_pool.clone() {
        let _ = app.peaks.lookup(&s, app.audio_base(), None);
    }
    app.peaks.wait_idle(std::time::Duration::from_secs(30));
    let (t, c, _) = at(&app, 4, 1);
    app.select_clip(t, c);
    app.arrangement.px_per_beat = 18.5;
    app.arrangement.header_width = 190.0;
    let whole = case.starts_with("window");
    let playing = case.ends_with("playing");
    match case {
        "tall" => {
            app.arrangement.track_height = 56.0;
            app.arrangement.scroll_beats = 16.0;
            app.arrangement.scroll_y = 4.0 * 56.0;
        }
        "drag" => {
            let (t, c, start) = at(&app, 8, 0);
            app.select_clip(t, c);
            app.arrangement.shoot_move((t, c), start, Ticks::beats(8));
        }
        _ => {}
    }
    app.sync_engine();
    let points = if whole {
        egui::vec2(1920.0 / look.zoom, 1080.0 / look.zoom)
    } else {
        egui::vec2(856.0, 560.0)
    };
    let lang = if look.es { "es" } else { "en" };
    let path = dir.join(format!("{case}-{}-{lang}.png", look.name));
    raster::shoot(&ctx, points, look.zoom, 10, Some(&path), |root| {
        if playing {
            // Bar 5.6, and the board's levels (its vocal past full scale).
            app.engine.set_heard_for_tests(board5::bar(4.55), true);
            let mut m = Meters {
                track_count: 10,
                strip_count: 10,
                ..Meters::default()
            };
            for (i, db) in [
                -13.0f32, -16.0, -90.0, -21.0, -33.0, -90.0, -36.0, 0.5, -34.0,
            ]
            .into_iter()
            .enumerate()
            {
                m.tracks[i] = cantus_core::db_to_linear(db);
                m.strips[i] = m.tracks[i];
            }
            app.engine.set_meters(m);
        }
        if whole {
            app.frame(root);
        } else {
            egui::CentralPanel::default()
                .frame(egui::Frame::NONE)
                .show(root, |ui| views::arrangement::show(&mut app, ui));
        }
    });
    path
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().unwrap_or_else(|| "shots".into()));
    let rest: Vec<String> = args.collect();
    std::fs::create_dir_all(&dir).expect("output dir");
    let tmp = std::env::temp_dir().join("cantus-shoot-arrange48");
    std::fs::create_dir_all(&tmp).expect("temp dir");
    let value = |key: &str| {
        rest.iter()
            .find_map(|a| a.strip_prefix(key).map(str::to_string))
    };
    let only = value("--look=");
    let zoom = value("--zoom=").and_then(|z| z.parse().ok()).unwrap_or(1.0);
    let es = value("--lang=").as_deref() != Some("en");
    let mut cases: Vec<&str> = rest
        .iter()
        .filter(|a| !a.starts_with("--"))
        .map(String::as_str)
        .collect();
    if cases.is_empty() {
        cases = vec!["rest", "playing", "drag", "tall"];
    }
    for case in cases {
        let mut looks: Vec<(String, String, bool)> = LOOKS
            .iter()
            .map(|(n, p, d)| (n.to_string(), p.to_string(), *d))
            .filter(|(n, _, _)| only.as_deref().is_none_or(|o| o == n))
            .collect();
        if let (true, Some(o)) = (looks.is_empty(), only.as_ref()) {
            // Any shipped theme, by its id.
            let dark = cantus_ui::kit::appearance::PRESETS
                .iter()
                .find(|(id, _)| id == o)
                .is_none_or(|(_, make)| make().kit_tokens().dark);
            looks.push((o.clone(), o.clone(), dark));
        }
        for (name, preset, dark) in looks {
            let look = Look {
                name,
                preset,
                dark,
                zoom,
                es,
            };
            println!("{}", shot(&dir, &tmp, case, &look).display());
        }
    }
}
