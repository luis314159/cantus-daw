//! Round 45, `looks` (ADR 0177): pictures of the looks from the FL study, each under the
//! choice named, on the song the program opens on, 1920 × 1080 (the interface at 125 % by
//! default, as a 1 920-px screen opens), for the owner and for the reviews.
//!
//! `cargo run -p cantus-ui --example shoot_looks -- <dir> [--lang=en|es] [--zoom=1|1.25|2]
//! [--paper] [--theme=<preset id>] [--head=equal|band|classic] [--icons=track|chosen]
//! [--mix=knob|hidden] [--title=calm|full] [--cards=faces|drawings]
//! [--culmen=sections|original] [--nitor=hero|original] [--comprimo=sections|original]
//! [--multiplex=sections|original] [--notes=letters|solfege] [case…]` writes
//! `<case>-<choices>-<lang>-<zoom>.png`.
//!
//! Cases: `mixer` (Wide, the arrangement folded, Chords chosen), `inspector` (the mixer
//! with Chords' inserts in the inspector, its compressor at 60 %), `dev-<name>` (an
//! effect's editor: `dev-culmen`, `dev-nitor`, `dev-comp`…; the title bar at rest),
//! `dev-<name>-hover` (the pointer on the title bar), `picker-fx` (Add an effect, the
//! pictures given time to be made), `settings-appearance` (the page scrolled to `--scroll`
//! points, default 0). `--icons-report` prints where each strip head drew its icon.

use cantus_engine::EngineHandle;
use cantus_ui::app::{CantusApp, CentralView};
use cantus_ui::kit::appearance::Mode;
use cantus_ui::picker::PickPurpose;
use cantus_ui::raster;
use cantus_ui::views;
use cantus_ui::views::mixer::layout::WidthMode;
use cantus_ui::views::owner_look_more as more;
use cantus_ui::views::workspace::Pane;
use cantus_ui::views::workspace_settings::{open, SettingsPage};
use egui::vec2;
use std::path::{Path, PathBuf};

#[path = "shots_common/studio.rs"]
mod studio;

const SIZE: (f32, f32) = (1920.0, 1080.0);

struct Look {
    paper: bool,
    theme: String,
    more: more::MoreLooks,
    tag: String,
    scroll: f32,
    /// Print where each strip head drew its icon, in the picture's pixels (`ICON <strip>
    /// <x>,<y>,<w>,<h> <id>`), for `tools/looks/icon_contrast.sh`.
    icons_report: bool,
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
    let mut m = more::MoreLooks::default();
    let mut tag = String::new();
    let mut note = |w: &str| {
        tag.push('-');
        tag.push_str(w);
    };
    if let Some(v) = value("--head=") {
        m.strip_head = match v.as_str() {
            "band" => more::StripHead::Band,
            "classic" => more::StripHead::Classic,
            _ => more::StripHead::Equal,
        };
        note(&format!("head_{v}"));
    }
    if let Some(v) = value("--icons=") {
        m.strip_icons = if v == "chosen" {
            more::StripIcons::Chosen
        } else {
            more::StripIcons::Track
        };
        note(&format!("icons_{v}"));
    }
    if let Some(v) = value("--mix=") {
        m.insert_mix = if v == "hidden" {
            more::InsertMix::Hidden
        } else {
            more::InsertMix::Knob
        };
        note(&format!("mix_{v}"));
    }
    if let Some(v) = value("--title=") {
        m.title_bar = if v == "full" {
            more::TitleBar::Full
        } else {
            more::TitleBar::Calm
        };
        note(&format!("title_{v}"));
    }
    if let Some(v) = value("--cards=") {
        m.picker_cards = if v == "drawings" {
            more::PickerCards::Drawings
        } else {
            more::PickerCards::Faces
        };
        note(&format!("cards_{v}"));
    }
    if let Some(v) = value("--culmen=") {
        m.culmen_knobs = if v == "original" {
            more::CulmenKnobs::Original
        } else {
            more::CulmenKnobs::Sections
        };
        note(&format!("culmen_{v}"));
    }
    if let Some(v) = value("--nitor=") {
        m.nitor_knob = if v == "original" {
            more::NitorKnob::Original
        } else {
            more::NitorKnob::Hero
        };
        note(&format!("nitor_{v}"));
    }
    if let Some(v) = value("--comprimo=") {
        m.comprimo_knobs = if v == "original" {
            more::CulmenKnobs::Original
        } else {
            more::CulmenKnobs::Sections
        };
        note(&format!("comprimo_{v}"));
    }
    if let Some(v) = value("--multiplex=") {
        m.multiplex_knobs = if v == "original" {
            more::CulmenKnobs::Original
        } else {
            more::CulmenKnobs::Sections
        };
        note(&format!("multiplex_{v}"));
    }
    if let Some(v) = value("--notes=") {
        m.note_names = if v == "solfege" {
            cantus_ui::note_names::NoteNames::Solfege
        } else {
            cantus_ui::note_names::NoteNames::Letters
        };
        note(&format!("notes_{v}"));
    }
    let look = Look {
        paper: rest.iter().any(|a| a == "--paper"),
        theme: value("--theme=").unwrap_or_default(),
        more: m,
        tag,
        scroll: value("--scroll=")
            .and_then(|v| v.parse().ok())
            .unwrap_or(0.0),
        icons_report: rest.iter().any(|a| a == "--icons-report"),
    };
    let cases: Vec<&str> = rest
        .iter()
        .filter(|a| !a.starts_with("--"))
        .map(String::as_str)
        .collect();
    for case in cases {
        println!("{}", window(&dir, case, es, zoom, &look).display());
    }
}

/// The Chords strip (the demo's), else the first with an insert.
fn chords_strip(app: &CantusApp) -> Option<cantus_core::StripId> {
    let p = app.project();
    p.strips
        .iter()
        .find(|s| s.name.to_lowercase().contains("chord"))
        .or_else(|| p.strips.iter().find(|s| !s.effects.is_empty()))
        .map(|s| s.id)
}

fn window(dir: &Path, case: &str, es: bool, zoom: f32, look: &Look) -> PathBuf {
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
    let tmp = std::env::temp_dir().join("cantus-shoot-looks");
    app.settings_path = tmp.join("settings.json");
    app.layouts_path = tmp.join("layouts.json");
    app.keymap_path = tmp.join("keymap.toml");
    app.appearance_path = tmp.join("appearance.json");
    app.appearance.mode = if look.paper { Mode::Light } else { Mode::Dark };
    if !look.theme.is_empty() {
        let mode = app.appearance.mode;
        app.appearance
            .assign(mode, format!("preset:{}", look.theme));
    }
    app.attach(&ctx);
    studio::studio(&mut app, 256);
    let mut next = app.settings.look.clone();
    next.more = look.more;
    views::owner_look::set(&mut app, next);
    let (mut fold, mut hover_title, mut frames_n) = (false, false, 30);
    let mut mix_at = None;
    match case {
        "mixer" | "inspector" => {
            app.show_central(CentralView::Mixer);
            views::mixer::set_width_mode(&mut app, WidthMode::Wide);
            fold = true;
            if let Some(strip) = chords_strip(&app) {
                if case == "inspector" {
                    app.show_pane(Pane::Inspector);
                    let first = app
                        .project()
                        .strip(strip)
                        .and_then(|s| s.effects.first().map(|e| e.id));
                    if let Some(effect) = first {
                        mix_at = Some((strip, effect));
                    }
                }
                app.select_strip(strip);
            }
        }
        "picker-fx" => {
            app.picker_view.thumbs.enable(None);
            if let Some(strip) = chords_strip(&app) {
                app.open_picker(PickPurpose::AddEffect { strip });
            }
            frames_n = 160;
        }
        "settings-appearance" => open(&mut app, SettingsPage::Appearance),
        k => {
            let k = match k.strip_suffix("-hover") {
                Some(k) => {
                    hover_title = true;
                    k
                }
                None => k,
            };
            if let Some(kind) = k.strip_prefix("dev-") {
                app.demo_editor(kind);
                if let Some((_, _, fx)) = app.fx.open {
                    views::fx::demo_feed(&mut app, fx);
                }
            }
        }
    }
    if let Some((strip, effect)) = mix_at {
        app.exec(cantus_core::Command::SetEffectMix {
            strip,
            effect,
            mix: 0.6,
        });
    }
    app.sync_engine();
    let mut audio = vec![0f32; 800 * 2];
    let points = vec2(SIZE.0 / zoom, SIZE.1 / zoom);
    let name = format!(
        "{case}{}{}{}-{}-{}",
        if look.paper { "-paper" } else { "" },
        if look.theme.is_empty() {
            String::new()
        } else {
            format!("-{}", look.theme)
        },
        look.tag,
        if es { "es" } else { "en" },
        (zoom * 100.0).round() as u32
    );
    let path = dir.join(format!("{name}.png"));
    let mut frames = 0;
    let scroll = look.scroll;
    raster::shoot_events(
        &ctx,
        points,
        zoom,
        frames_n,
        Some(&path),
        |f, _| {
            let mut ev = Vec::new();
            if hover_title && f > 10 {
                // On the editor's title bar, over its name (the window opens at its place).
                ev.push(egui::Event::PointerMoved(egui::pos2(points.x * 0.45, 66.0)));
            }
            if scroll > 0.0 && f == 8 {
                ev.push(egui::Event::PointerMoved(egui::pos2(
                    points.x * 0.5,
                    points.y * 0.5,
                )));
                ev.push(egui::Event::MouseWheel {
                    unit: egui::MouseWheelUnit::Point,
                    delta: vec2(0.0, -scroll),
                    phase: egui::TouchPhase::Move,
                    modifiers: egui::Modifiers::NONE,
                });
            }
            ev
        },
        |root| {
            frames += 1;
            if frames == 2 && fold {
                app.workspace.toggle_fold(Pane::Arrangement);
            }
            for _ in 0..3 {
                processor.process(&mut audio, 2);
            }
            app.frame(root);
        },
    );
    if look.icons_report {
        for (i, st) in app.project().strips.iter().enumerate() {
            if let Some((r, id)) = app.mixer.head_icon(st.id) {
                println!(
                    "ICON {} {},{},{},{} {id}",
                    i + 1,
                    (r.left() * zoom).floor() as i32 - 1,
                    (r.top() * zoom).floor() as i32 - 1,
                    (r.width() * zoom).ceil() as i32 + 2,
                    (r.height() * zoom).ceil() as i32 + 2,
                );
            }
        }
    }
    path
}
