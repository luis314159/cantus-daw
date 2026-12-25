//! r51:auto (ADR 0199) — the whole window with the docked mixer at the width its song leaves
//! it, beside the boards `docs/round51/window/mezclador-espacio-A-<n>-<look>.png`: 1920 × 1080
//! at 100 %, playing, the inspector open.
//!
//! `cargo run -p cantus-ui --example shoot_mixer51 -- <dir> [--look=calm|night|paper] [--tall=<pt>]
//! [--width=compact|wide|large] [--alone] [n…]` writes `mezclador-auto-<n>-<look>.png` for `n`
//! tracks (4, 9, 12, 24 and 60 unless given). `--width` fixes the docked choice, `--alone`
//! folds the arrangement (the mixer on its own), `--tall` the window's height.

use cantus_engine::{EngineHandle, Meters};
use cantus_ui::kit::appearance::Mode;
use cantus_ui::views::mixer::{self, layout::WidthMode};
use cantus_ui::views::workspace::Pane;
use cantus_ui::{raster, CantusApp};
use std::path::{Path, PathBuf};

#[path = "shots_common/board5.rs"]
mod board5;
#[path = "shots_common/desk51.rs"]
mod desk51;
#[path = "shots_common/studio.rs"]
mod studio;

const LOOKS: [(&str, &str, Mode); 3] = [
    ("calm", "slate_lapis_calm", Mode::Dark),
    ("night", "slate_lapis_night", Mode::Dark),
    ("paper", "slate_lapis_paper", Mode::Light),
];

/// The boards' levels, left and right, of the song's nine tracks; more tracks repeat them.
const LEVELS: [(f32, f32); 9] = [
    (-12.0, -12.4),
    (-13.5, -14.0),
    (-90.0, -90.0),
    (-15.0, -15.0),
    (-19.0, -20.0),
    (-90.0, -90.0),
    (-21.0, -20.2),
    (-5.2, -5.8),
    (-18.0, -19.5),
];

struct Ask {
    n: usize,
    look: usize,
    tall: f32,
    width: Option<WidthMode>,
    alone: bool,
}

fn meters(app: &CantusApp) -> Meters {
    let lin = cantus_core::db_to_linear;
    let p = app.project();
    let mut m = Meters {
        track_count: p.tracks.len() as _,
        strip_count: p.strips.len() as _,
        ..Meters::default()
    };
    for (i, s) in p.strips.iter().enumerate().take(m.strips.len()) {
        let at = p.tracks.iter().position(|t| t.strip == Some(s.id));
        let (l, r) = match (at, s.name.as_str()) {
            (Some(k), _) if p.tracks.len() == 4 => LEVELS[[0, 3, 4, 6][k]],
            (Some(k), _) if k < 9 => LEVELS[k],
            (Some(k), _) => [
                (-14.0, -15.0),
                (-18.0, -19.0),
                (-22.0, -23.0),
                (-16.0, -17.0),
                (-90.0, -90.0),
                (-25.0, -26.0),
            ][k % 6],
            (None, "Sala") => (-20.0, -19.4),
            (None, "Eco") => (-26.0, -25.0),
            _ => (-90.0, -90.0),
        };
        m.strip_lr[i] = [lin(l), lin(r)];
        m.strips[i] = lin(l.max(r));
        if let Some(k) = at.filter(|k| *k < m.tracks.len()) {
            m.tracks[k] = m.strips[i];
        }
    }
    m.master = [lin(-4.6), lin(-5.3)];
    m.master_loudness = cantus_engine::MasterLoudness {
        momentary: -9.1,
        short_term: -9.8,
        integrated: -10.4,
        true_peak: lin(-1.2),
    };
    m
}

fn shot(dir: &Path, tmp: &Path, ask: &Ask) -> PathBuf {
    cantus_ui::i18n::set_locale(cantus_ui::i18n::Locale::Es);
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let mut base = board5::board(tmp);
    if ask.n == 4 {
        // The boards' four: Bombo, Bajo, Acordes, Pad.
        let mut k = 0;
        base.tracks.retain(|_| {
            k += 1;
            [1, 4, 5, 7].contains(&k)
        });
    }
    let song = desk51::dress(base, ask.n);
    let mut app = CantusApp::from_parts(Some(song), EngineHandle::dummy(), false);
    // Never touch the user's files.
    app.settings_path = tmp.join("settings.json");
    app.layouts_path = tmp.join("layouts.json");
    app.keymap_path = tmp.join("keymap.toml");
    app.appearance_path = tmp.join("appearance.json");
    let (name, preset, mode) = LOOKS[ask.look];
    app.appearance.mode = mode;
    app.appearance.assign(mode, format!("preset:{preset}"));
    app.attach(&ctx);
    studio::studio(&mut app, 256);
    for s in app.project().audio_pool.clone() {
        let _ = app.peaks.lookup(&s, app.audio_base(), None);
    }
    app.peaks.wait_idle(std::time::Duration::from_secs(30));
    // Acordes chosen, as on the boards.
    let chords = app.project().tracks.iter().find(|t| t.name == "Acordes");
    if let Some((t, c)) = chords.and_then(|t| Some((t.id, t.clips.last()?.id))) {
        app.select_clip(t, c);
    }
    app.arrangement.px_per_beat = 18.5;
    app.arrangement.header_width = 190.0;
    if let Some(w) = ask.width {
        mixer::set_width_mode(&mut app, w);
    }
    if ask.alone {
        app.workspace.toggle_fold(Pane::Arrangement);
    }
    app.sync_engine();
    let size = egui::vec2(1920.0, ask.tall);
    let extra = match (ask.width, ask.alone) {
        (Some(w), a) => format!("-{w:?}{}", if a { "-alone" } else { "" }).to_lowercase(),
        (None, true) => "-alone".into(),
        (None, false) => String::new(),
    };
    let tall = if ask.tall == 1080.0 {
        String::new()
    } else {
        format!("-{:.0}", ask.tall)
    };
    let path = dir.join(format!("mezclador-auto-{}-{name}{extra}{tall}.png", ask.n));
    raster::shoot_at(
        &ctx,
        size,
        1.0,
        40,
        Some(&path),
        |_| None,
        |root| {
            app.engine.set_heard_for_tests(board5::bar(4.55), true);
            let m = meters(&app);
            app.engine.set_meters(m);
            app.frame(root);
        },
    );
    let (step, moving) = app.mixer.strip_step();
    println!(
        "{} — {step:?}{}, {} folded, desk {:.0} pt",
        path.display(),
        if moving { " (moving)" } else { "" },
        app.mixer.tucked(),
        app.mixer.desk_width()
    );
    path
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().unwrap_or_else(|| "shots".into()));
    let rest: Vec<String> = args.collect();
    std::fs::create_dir_all(&dir).expect("output dir");
    let tmp = std::env::temp_dir().join("cantus-shoot-mixer51");
    std::fs::create_dir_all(&tmp).expect("temp dir");
    let value = |key: &str| {
        rest.iter()
            .find_map(|a| a.strip_prefix(key).map(str::to_string))
    };
    let only = value("--look=");
    let width = value("--width=").map(|w| match w.as_str() {
        "compact" => WidthMode::Compact,
        "wide" => WidthMode::Wide,
        _ => WidthMode::Xl,
    });
    let tall = value("--tall=")
        .and_then(|t| t.parse().ok())
        .unwrap_or(1080.0);
    let mut counts: Vec<usize> = rest.iter().filter_map(|a| a.parse().ok()).collect();
    if counts.is_empty() {
        counts = vec![4, 9, 12, 24, 60];
    }
    for (look, (name, ..)) in LOOKS.iter().enumerate() {
        if only.as_deref().is_some_and(|o| o != *name) {
            continue;
        }
        for &n in &counts {
            shot(
                &dir,
                &tmp,
                &Ask {
                    n,
                    look,
                    tall,
                    width,
                    alone: rest.iter().any(|a| a == "--alone"),
                },
            );
        }
    }
}
