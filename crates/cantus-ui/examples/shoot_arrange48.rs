//! Round 48, `arrange` (ADR 0186): the arrangement beside board
//! `docs/round48/design/desk/5v2-arrangement-*` — the same ten rows, 1 px = 1 pt, in the
//! board's three looks.
//!
//! `cargo run -p cantus-ui --example shoot_arrange48 -- <dir> [--look=calm|night|paper|<preset>]
//! [--lang=en|es] [--zoom=1] [--classic] [case…]` writes `<case>-<look>-<lang>.png`. Cases:
//! `rest`, `playing`, `drag`, `tall` (rows of 56), `window`, `window-playing`, r51:desk
//! `board51-playing` and `board51-window-playing` (board «Regla que guía»: eleven bars, the
//! song's end, a loop of bars 3–7), `hover` (a
//! header), `hover-copies`, `hover-curve`, `hover-voice`, `states` (the board's eight headers);
//! r48:kits — `chords` (rows of 56, the chords on their clips), `chords-far` (from so far
//! that the clips say their key), `chords-always` (rows of 44, the setting at *Always*).
//! `--classic` draws round 47's dress.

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
    classic: bool,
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
    let mut app = CantusApp::from_parts(Some(board5::board(tmp)), EngineHandle::dummy(), false);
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
    if look.classic {
        let mut l = app.settings.look.clone();
        l.arrange.dress = views::arrangement::look::Dress::Classic;
        views::owner_look::set(&mut app, l);
    }
    studio::studio(&mut app, 256);
    for s in app.project().audio_pool.clone() {
        let _ = app.peaks.lookup(&s, app.audio_base(), None);
    }
    app.peaks.wait_idle(std::time::Duration::from_secs(30));
    let (t, c, _) = at(&app, 4, 1);
    app.select_clip(t, c);
    app.arrangement.px_per_beat = 18.5;
    app.arrangement.header_width = 190.0;
    let whole = case.starts_with("window") || case.starts_with("board51-window");
    let playing = case.ends_with("playing");
    match case {
        "tall" => {
            app.arrangement.track_height = 56.0;
            app.arrangement.scroll_beats = 16.0;
            app.arrangement.scroll_y = 4.0 * 56.0;
        }
        c if c.starts_with("chords") => {
            let key = cantus_core::scale::Key::new(9, cantus_core::scale::ScaleKind::Minor);
            app.exec(cantus_core::Command::SetProjectKey { key: Some(key) });
            let tall = if c == "chords-always" { 44.0 } else { 56.0 };
            app.arrangement.track_height = tall;
            app.arrangement.scroll_y = 3.0 * tall;
            match c {
                "chords-far" => {
                    // «La m», as the board's: the notes by their names in Spanish.
                    app.arrangement.px_per_beat = 8.0;
                    let mut l = app.settings.look.clone();
                    l.more.note_names = cantus_ui::note_names::NoteNames::Solfege;
                    views::owner_look::set(&mut app, l);
                }
                "chords-always" => {
                    let mut l = app.settings.look.clone();
                    l.arrange.chords = views::arrangement::look::ChordNames::Always;
                    views::owner_look::set(&mut app, l);
                }
                _ => app.arrangement.scroll_beats = 6.0,
            }
        }
        "board51-playing" | "board51-window-playing" => {
            // r51:desk — board «Regla que guía»'s view: eleven bars across, the song's end
            // in sight, a loop of bars 3–7 on.
            app.arrangement.px_per_beat = 15.0;
            let bar = app.project().time_signature.ticks_per_bar();
            app.exec(cantus_core::Command::SetLoopRegion {
                region: Some(cantus_core::LoopRegion {
                    start: Ticks(bar.0 * 2),
                    end: Ticks(bar.0 * 6),
                }),
            });
            app.exec(cantus_core::Command::SetLoopEnabled { enabled: true });
        }
        "drag" => {
            // The board's: one copy after it, and where it lands is free.
            let (t, gone, _) = at(&app, 8, 1);
            app.exec(cantus_core::Command::RemoveClip {
                track: t,
                clip: gone,
            });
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
    let aim = std::cell::Cell::new(None);
    let pointer = |frame: usize| aim.get().filter(|_| frame > 3);
    raster::shoot_at(&ctx, points, look.zoom, 10, Some(&path), pointer, |root| {
        aim.set(aimed(&app, case));
        if playing {
            // Bar 5.6, and the board's levels (its vocal past full scale).
            app.engine.set_heard_for_tests(board5::bar(4.55), true);
            let mut m = Meters {
                track_count: 10,
                strip_count: 10,
                ..Meters::default()
            };
            // Each track's level, left and right (r51:window: the strips read their two
            // sides apart since `Meters::strip_lr`; a mono source is the same on both, the
            // stereo ones — the chords, the pad, the harp — differ).
            for (i, (l, r)) in [
                (-13.0f32, -13.0f32),
                (-16.0, -16.0),
                (-90.0, -90.0),
                (-21.0, -21.0),
                (-33.0, -35.5),
                (-90.0, -90.0),
                (-37.5, -36.0),
                (0.5, 0.5),
                (-34.0, -38.0),
            ]
            .into_iter()
            .enumerate()
            {
                let (l, r) = (cantus_core::db_to_linear(l), cantus_core::db_to_linear(r));
                m.tracks[i] = l.max(r);
                m.strips[i] = l.max(r);
                m.strip_lr[i] = [l, r];
            }
            // The master: the mix, the vocal on top of it, a shade louder on the left.
            m.master = [
                cantus_core::db_to_linear(-4.6),
                cantus_core::db_to_linear(-5.3),
            ];
            // Its loudness, the board's «−9,8 LUFS» short-term.
            m.master_loudness = cantus_engine::MasterLoudness {
                momentary: -9.1,
                short_term: -9.8,
                integrated: -10.4,
                true_peak: cantus_core::db_to_linear(-1.2),
            };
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

/// Where the pointer is in a hover case.
fn aimed(app: &CantusApp, case: &str) -> Option<egui::Pos2> {
    let geo = app.arrangement.geometry()?;
    let x = |beats: f32| geo.x(beats);
    Some(match case {
        "hover" => egui::pos2(geo.left - 90.0, geo.row_y(1)),
        "hover-copies" => egui::pos2(x(8.0) + 60.0, geo.rows[8].top + 8.0),
        "hover-voice" => egui::pos2(x(17.0), geo.rows[7].top + 30.0),
        "hover-curve" => {
            let r = geo.rows[8];
            egui::pos2(x(32.0), r.top + r.height + 26.0)
        }
        _ => return None,
    })
}

/// The board's eight states of one header, drawn by the view's own painter.
fn states(dir: &Path, look: &Look) -> PathBuf {
    use cantus_ui::kit::{with_brush, Fill, Style};
    use cantus_ui::views::arrangement::head::{self, Look as Head};
    use egui::{pos2, vec2, Rect};
    let (_, make) = cantus_ui::kit::appearance::PRESETS
        .iter()
        .find(|(k, _)| *k == look.preset)
        .expect("a preset");
    let t = make().kit_tokens();
    let path = dir.join(format!("states-{}.png", look.name));
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    let mut p = cantus_core::Project::new("");
    let mut track = p.make_track("Bajo");
    let c = t.hue_source;
    track.color = cantus_core::Color {
        r: c.r(),
        g: c.g(),
        b: c.b(),
    };
    let at_rest = Head::default();
    let (h, sel) = (
        Head {
            hovered: true,
            ..at_rest
        },
        Head {
            selected: true,
            ..at_rest
        },
    );
    let auto = Head {
        lanes: true,
        ..at_rest
    };
    // Muted, soloed, armed, as the board's row.
    let all: [(Head, [bool; 3]); 8] = [
        (at_rest, [false; 3]),
        (h, [false; 3]),
        (at_rest, [true, false, false]),
        (at_rest, [false, true, false]),
        (at_rest, [false, false, true]),
        (auto, [false; 3]),
        (sel, [false; 3]),
        (at_rest, [true, false, true]),
    ];
    let size = vec2(1208.0, 52.0);
    raster::shoot(&ctx, size, look.zoom, 3, Some(&path), |ui| {
        let s = Style::new(t);
        let painter = ui.painter().clone();
        with_brush(&painter, |b| {
            b.rect(
                Rect::from_min_size(pos2(0.0, 0.0), size),
                Fill::Solid(t.ink),
            );
            for (i, (l, [m, so, a])) in all.iter().enumerate() {
                let row = Rect::from_min_size(pos2(151.0 * i as f32, 4.0), vec2(143.0, 44.0));
                let mut tr = track.clone();
                (tr.muted, tr.soloed, tr.armed) = (*m, *so, *a);
                let r = head::rects(row, 0, 4, false, &s);
                head::track(b, &r, &tr, "4", "Fides", "", "", "", "", *l, &s);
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
    let tmp = std::env::temp_dir().join("cantus-shoot-arrange48");
    std::fs::create_dir_all(&tmp).expect("temp dir");
    let value = |key: &str| {
        rest.iter()
            .find_map(|a| a.strip_prefix(key).map(str::to_string))
    };
    let only = value("--look=");
    let zoom = value("--zoom=").and_then(|z| z.parse().ok()).unwrap_or(1.0);
    let classic = rest.iter().any(|a| a == "--classic");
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
                classic,
            };
            let path = if case == "states" {
                states(&dir, &look)
            } else {
                shot(&dir, &tmp, case, &look)
            };
            println!("{}", path.display());
        }
    }
}
