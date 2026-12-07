//! r46:grooves — the Grooves panel without a screen (ADR 0178): the panel docked at the
//! left of a song with a Tympanum drum track, rock opened by section and a verse groove
//! chosen and playing (`panel`); a groove being dragged onto the drum track, its ghost where
//! it lands (`drag`); the panel filtered to fills (`fills`); *Save as groove* asking for its
//! name, style, section and tags (`save`); the foot's *Heard on* list open (`through`); the
//! View menu and its *Panels ▸* page (`viewmenu`, `viewpanels`).
//!
//! `cargo run -p cantus-ui --example shoot_grooves -- <out-dir> [es] [light] [z1.25|z2] [kind=…]`
//! (Slate Lapis Calm, the default dark theme; `light`: Slate Lapis Paper).

use cantus_core::Ticks;
use cantus_engine::EngineHandle;
use cantus_ui::raster::shoot_events;
use cantus_ui::{starter_project, CantusApp};
use std::cell::Cell;
use std::path::PathBuf;

const W: f32 = 1500.0;
const H: f32 = 900.0;

fn project() -> cantus_core::Project {
    let mut p = starter_project();
    for t in &mut p.tracks {
        t.clips.clear();
    }
    p.tracks[0].name = "Batería".into();
    p.tracks[0].instrument = cantus_ui::grooves::tympanum_spec();
    p.tempo_bpm = 120.0;
    let mut bass = p.make_track("Bajo");
    let mut c = p.make_clip("Bajo", Ticks::beats(32), Ticks::beats(16));
    for i in 0..8 {
        let n = p.make_note(
            Ticks::beats(32 + i * 2),
            Ticks::beats(2),
            36 + (i % 3) as u8 * 5,
            100,
        );
        c.notes.push(n);
    }
    bass.clips.push(c);
    p.tracks.push(bass);
    p
}

fn context() -> egui::Context {
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    ctx
}

fn app(ctx: &egui::Context, light: bool) -> CantusApp {
    use cantus_ui::kit::appearance::Mode;
    let mut a = CantusApp::from_parts(Some(project()), EngineHandle::dummy(), false);
    let tmp = std::env::temp_dir().join("cantus-shoot-grooves");
    a.settings_path = tmp.join("settings.json");
    a.layouts_path = tmp.join("layouts.json");
    a.keymap_path = tmp.join("keymap.toml");
    a.appearance_path = tmp.join("appearance.json");
    a.appearance.mode = if light { Mode::Light } else { Mode::Dark };
    let preset = if light {
        "slate_lapis_paper"
    } else {
        "slate_lapis_calm"
    };
    a.appearance
        .assign(a.appearance.mode, format!("preset:{preset}"));
    a.attach(ctx);
    // The user's library: none (a clean folder), so the shelves are Cantus's own.
    a.grooves.user.clear();
    a.grooves.loaded = true;
    let drums = a.project().tracks[0].id;
    a.select_track(drums);
    a.show_pane(cantus_ui::views::workspace::Pane::Grooves);
    a.grooves.open.insert("rock".into());
    a.grooves.selected = Some("rock/verse-b".into());
    a.focus_arrangement();
    a.set_status(String::new());
    a
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let dir = PathBuf::from(args.first().cloned().unwrap_or_else(|| "shots".into()));
    let spanish = args.iter().any(|a| a == "es");
    let light = args.iter().any(|a| a == "light");
    let zoom: f32 = args
        .iter()
        .find_map(|a| a.strip_prefix('z').and_then(|z| z.parse().ok()))
        .unwrap_or(1.0);
    let only: Option<&str> = args
        .iter()
        .find_map(|a| a.strip_prefix("kind=").map(|k| k as &str));
    std::fs::create_dir_all(&dir).expect("output dir");
    let (locale, mut suffix) = if spanish {
        (cantus_ui::i18n::Locale::Es, "-es".to_string())
    } else {
        (cantus_ui::i18n::Locale::En, "-en".to_string())
    };
    suffix.push_str(if light { "-paper" } else { "-night" });
    suffix.push_str(&format!("-{}", (zoom * 100.0).round()));
    cantus_ui::i18n::set_locale(locale);
    for kind in [
        "panel",
        "drag",
        "fills",
        "save",
        "through",
        "viewmenu",
        "viewpanels",
    ] {
        if only.is_some_and(|o| o != kind) {
            continue;
        }
        let ctx = context();
        let mut a = app(&ctx, light);
        match kind {
            "panel" => {
                // As it looks while the chosen groove plays (the render is not waited for).
                a.grooves.preview.playing = Some("rock/verse-b".into());
                a.grooves.preview.period = 2.0;
                a.grooves.preview.started =
                    std::time::Instant::now().checked_sub(std::time::Duration::from_millis(1240));
            }
            "fills" => {
                a.grooves.kind = Some(cantus_core::drumgroove::SectionKind::Fill);
                a.grooves.open.insert("worship".into());
                a.grooves.selected = Some("rock/fill-bar-a".into());
            }
            "through" => {
                // The foot's list open: a new Tympanum, the song's drum tracks.
                let mut kit = a.bus.new_track("Pulsus".to_string());
                kit.instrument =
                    cantus_core::InstrumentSpec::Pulsus(cantus_core::pads::PulsusParams::studio());
                let index = a.project().tracks.len();
                a.exec(cantus_core::Command::InsertTrack {
                    index,
                    track: Box::new(kit),
                });
                let drums = a.project().tracks[0].id;
                a.select_track(drums);
                a.grooves.through_open = true;
            }
            "save" => {
                let drums = a.project().tracks[0].id;
                let g = a.groove("rock/verse-c").unwrap();
                let (track, clip) = a.place_groove(&g, drums, Ticks::beats(16)).unwrap();
                cantus_ui::views::grooves_save::ask_from_clip(&mut a, track, clip, false);
                if let Some(st) = a.grooves.save.as_mut() {
                    st.name = if spanish {
                        "Mi verso con aro".into()
                    } else {
                        "My cross-stick verse".into()
                    };
                    st.style = Some("rock".into());
                    st.tags = if spanish {
                        "aro suave".into()
                    } else {
                        "rim soft".into()
                    };
                }
            }
            _ => {}
        }
        let row: Cell<Option<egui::Pos2>> = Cell::new(None);
        let drop: Cell<Option<egui::Pos2>> = Cell::new(None);
        let path = dir.join(format!("grooves-{kind}{suffix}.png"));
        shoot_events(
            &ctx,
            egui::vec2(W, H),
            zoom,
            18,
            Some(&path),
            |frame, ctx| {
                // The View menu, on its first page or on *Panels ▸*.
                if kind.starts_with("view") {
                    if kind == "viewpanels" {
                        ctx.data_mut(|d| d.insert_temp(egui::Id::new("view-menu-panels"), true));
                    }
                    cantus_ui::views::transport::open_menu(ctx, 3);
                    return Vec::new();
                }
                if kind != "drag" || !(6..=16).contains(&frame) {
                    return Vec::new();
                }
                match (row.get(), drop.get()) {
                    (Some(from), Some(to)) => {
                        let p = from + (to - from) * ((frame - 6) as f32 / 10.0);
                        let mut ev = vec![egui::Event::PointerMoved(p)];
                        if frame == 6 {
                            ev.push(egui::Event::PointerButton {
                                pos: p,
                                button: egui::PointerButton::Primary,
                                pressed: true,
                                modifiers: egui::Modifiers::NONE,
                            });
                        }
                        ev
                    }
                    _ => Vec::new(),
                }
            },
            |root| {
                let mut frame = eframe::Frame::_new_kittest();
                eframe::App::ui(&mut a, root, &mut frame);
                if row.get().is_none() {
                    let r = a.grooves.rects.iter().find(|(r, _)| {
                        *r == cantus_ui::views::grooves::Row::Groove("rock/verse-a".into())
                    });
                    row.set(r.map(|(_, r)| egui::pos2(r.center().x - 40.0, r.center().y)));
                }
                if let Some(g) = a.arrangement.geometry() {
                    drop.set(Some(egui::pos2(g.x(16.5), g.row_y(0))));
                }
            },
        );
        println!("wrote {}", path.display());
    }
}
