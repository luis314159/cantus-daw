//! r47:drummer — the drummer's grid controls as built (ADR 0183 §7, the owner's picks of
//! 2026-12-08), on a Tympanum groove whose snare and toms carry a flam, a drag, a ruff and a
//! roll: each row's swing and humanise beside the keys (`grid`), the hi-hat row's card
//! opened by a click on its numbers (`row-card`), note repeat's card opened from the
//! toolbar over a rising run it wrote (`repeat`), the hi-hat openness lane under the grid
//! (in every roll scene), the rudiments in the score's sign (`look-b`, the setting's other
//! choice), and Settings ▸ Appearance's row with its live preview (`setting`, both looks).
//! Calm, Night and Paper, English and Spanish, at 100 % and 150 %; each shot with its map and
//! ground for `tools/shots/check_displays.py`:
//!
//! r48:drum (ADR 0185) — the calm rows: the approved board's own groove with the hi-hat
//! chosen (`board`), its other three note colourings (`board-accent`, `-neutral`,
//! `-velocity`), round 47's grid (`classic`), the toolbar's "⋯" menu (`menu`), an unfolded
//! snare over a muted kick, two hats selected (`open`), and Settings ▸ Appearance's two rows on a wide and on a narrow page
//! (`look-wide`, `look-narrow`).
//!
//! `cargo run -p cantus-ui --example shoot_drummer -- <dir> [filter…]`.

use cantus_core::clip_lanes::{ClipLane, LaneKind};
use cantus_core::drumfeel::{DrumFeel, RowFeel, SwingGrid, OPENNESS_CC};
use cantus_core::play_profile::{tech, NoteTech, Tech};
use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::i18n::Locale;
use cantus_ui::CantusApp;
use egui::{pos2, vec2, Event, Modifiers, PointerButton, Pos2};
use std::cell::Cell;
use std::path::PathBuf;
use std::rc::Rc;

#[path = "shots_common/studio.rs"]
mod studio;

#[path = "shots_common/map.rs"]
mod map;

const SCENES: [&str; 15] = [
    "board",
    "board-accent",
    "board-neutral",
    "board-velocity",
    "classic",
    "menu",
    "open",
    "look-wide",
    "look-narrow",
    "grid",
    "row-card",
    "repeat",
    "look-b",
    "setting-a",
    "setting-b",
];

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().unwrap_or_else(|| "shots".into()));
    let filters: Vec<String> = args.collect();
    std::fs::create_dir_all(&dir).expect("output dir");
    for scene in SCENES {
        for theme in ["calm", "night", "paper"] {
            for lang in [Locale::En, Locale::Es] {
                for zoom in [100u32, 150] {
                    let name = format!("{scene}-{theme}-{}-{zoom}", lang.code());
                    if !filters.is_empty() && !filters.iter().any(|f| name.contains(f.as_str())) {
                        continue;
                    }
                    cantus_ui::i18n::set_locale(lang);
                    let path = dir.join(format!("{name}.png"));
                    shoot(&path, scene, theme, zoom as f32 / 100.0);
                    println!("wrote {}", path.display());
                }
            }
        }
    }
}

const S16: i64 = PPQ / 4;

fn with(t: cantus_core::play_profile::TechId, v: i16) -> Option<NoteTech> {
    Some(NoteTech::EMPTY.with(Tech::with(t, v)))
}

/// Two bars at 96 BPM: a backbeat with a flam on 2, a rim-shot flam on 4, a drag, a ruff on
/// the high tom into a snare roll, the hats in eighths (or, for note repeat, a run of
/// sixteenths it wrote, rising).
fn groove(scene: &str) -> Project {
    let mut p = Project::new("Drums");
    p.tempo_bpm = 96.0;
    let mut t = p.make_track("Kit");
    t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::AcousticDrums));
    let mut c = p.make_clip("Groove", Ticks::ZERO, Ticks::beats(8));
    let hit =
        |p: &mut Project, c: &mut Clip, k: u8, step: i64, len: i64, v: u8, tq: Option<NoteTech>| {
            let mut n = p.make_note(Ticks(S16 * step), Ticks(S16 * len), k, v);
            n.tech = tq;
            c.notes.push(n);
        };
    for s in [0, 6, 8, 16, 22, 24] {
        hit(&mut p, &mut c, 36, s, 1, 112, None);
    }
    hit(&mut p, &mut c, 38, 4, 1, 108, with(tech::FLAM, 0));
    hit(&mut p, &mut c, 40, 12, 1, 116, with(tech::FLAM, 0));
    hit(&mut p, &mut c, 38, 15, 1, 46, None);
    hit(&mut p, &mut c, 38, 20, 1, 104, with(tech::DRAG, 0));
    hit(&mut p, &mut c, 48, 26, 2, 100, with(tech::RUFF, 0));
    hit(&mut p, &mut c, 38, 28, 4, 92, with(tech::ROLL, 0));
    hit(&mut p, &mut c, 49, 0, 2, 104, None);
    if scene == "repeat" {
        for s in [0, 2, 4, 6, 8, 10, 12, 14, 16, 18, 20] {
            hit(&mut p, &mut c, 42, s, 1, 82, None);
        }
        // What the repeat wrote: sixteenths at a 75 % gate, rising 58 → 112.
        for (i, s) in (22..32).enumerate() {
            let v = 58 + (54 * i / 9) as u8;
            let mut n = p.make_note(Ticks(S16 * s), Ticks(S16 * 3 / 4), 42, v);
            n.tech = None;
            c.notes.push(n);
        }
    } else {
        for s in [0, 2, 4, 6, 8, 10, 12, 16, 18, 20, 22, 24, 26] {
            hit(&mut p, &mut c, 42, s, 1, 84, None);
        }
        hit(&mut p, &mut c, 46, 14, 2, 92, None);
        hit(&mut p, &mut c, 44, 28, 1, 70, None);
        hit(&mut p, &mut c, 44, 30, 1, 70, None);
    }
    for (k, s) in [(45, 30), (43, 31)] {
        hit(&mut p, &mut c, k, s, 1, 100, None);
    }
    c.notes.sort_by_key(|n| (n.start, n.pitch));
    t.clips.push(c);
    p.tracks.push(t);
    p
}

/// The approved board's groove (`docs/round48/design/drum-grid/A-final-*.png`): its notes, its
/// velocities, step by step.
fn board() -> Project {
    let mut p = Project::new("Drums");
    p.tempo_bpm = 96.0;
    let mut t = p.make_track("Kit");
    t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::AcousticDrums));
    let mut c = p.make_clip("Groove", Ticks::ZERO, Ticks::beats(8));
    let flam = || with(tech::FLAM, 0);
    type Hit = (u8, i64, i64, u8, Option<NoteTech>);
    let mut hits: Vec<Hit> = vec![
        (49, 0, 2, 118, None),
        (48, 26, 2, 104, flam()),
        (45, 30, 1, 96, None),
        (43, 31, 1, 92, None),
        (46, 14, 2, 96, None),
        (44, 28, 1, 100, None),
        (44, 30, 1, 96, None),
        (38, 4, 1, 112, flam()),
        (40, 12, 1, 100, None),
        (38, 15, 1, 46, None),
        (38, 20, 1, 108, flam()),
        (38, 28, 4, 90, with(tech::ROLL, 0)),
    ];
    for (s, v) in [
        (0, 112u8),
        (2, 70),
        (4, 104),
        (6, 72),
        (8, 110),
        (10, 66),
        (12, 100),
        (16, 112),
        (18, 70),
        (20, 104),
        (22, 68),
        (24, 108),
        (26, 74),
    ] {
        hits.push((42, s, 1, v, None));
    }
    for (s, v) in [
        (0, 120u8),
        (6, 100),
        (8, 110),
        (16, 120),
        (22, 96),
        (24, 104),
    ] {
        hits.push((36, s, 1, v, None));
    }
    for (k, s, l, v, q) in hits {
        let mut n = p.make_note(Ticks(S16 * s), Ticks(S16 * l), k, v);
        n.tech = q;
        c.notes.push(n);
    }
    c.notes.sort_by_key(|n| (n.start, n.pitch));
    t.clips.push(c);
    p.tracks.push(t);
    p
}

/// The board's hi-hat curve (step, openness).
const BOARD_HAT: [(f32, f32); 10] = [
    (0.0, 0.08),
    (14.0, 0.12),
    (17.0, 0.9),
    (20.0, 0.9),
    (22.0, 0.15),
    (25.0, 0.3),
    (30.0, 0.32),
    (31.0, 0.55),
    (33.0, 0.55),
    (36.0, 0.0),
];

/// The hi-hat's openness over the two bars (0 closed … 1 open), as points (beat, value).
const OPENNESS: [(f32, f32); 10] = [
    (0.0, 0.08),
    (2.5, 0.12),
    (3.3, 0.85),
    (3.75, 0.85),
    (4.0, 0.1),
    (4.6, 0.32),
    (5.9, 0.36),
    (6.0, 0.55),
    (6.9, 0.55),
    (7.0, 0.0),
];

/// The groove's feel: the hats swung on the sixteenths, the snare and the kick humanised.
fn feel(track: TrackId) -> DrumFeel {
    let row = |key: u8, f: &dyn Fn(&mut RowFeel)| {
        let mut r = RowFeel::new(key);
        f(&mut r);
        r
    };
    DrumFeel::new(track)
        .with_row(row(42, &|r| {
            r.swing = 58;
            r.grid = SwingGrid::Sixteenths;
        }))
        .with_row(row(38, &|r| {
            r.timing_ms = 6;
            r.level_pct = 10;
            r.seed = 2;
        }))
        .with_row(row(36, &|r| {
            r.timing_ms = 3;
            r.level_pct = 5;
        }))
}

fn shoot(path: &std::path::Path, scene: &str, theme: &str, zoom: f32) {
    use cantus_ui::kit::appearance::Mode;
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let th = if theme == "paper" {
        cantus_ui::theme::default_light_theme()
    } else if theme == "night" {
        cantus_ui::theme::slate_lapis_night()
    } else {
        cantus_ui::theme::default_theme()
    };
    cantus_ui::theme::apply(&th, &ctx);
    let on_board = scene.starts_with("board") || matches!(scene, "menu" | "open");
    let mut p = if on_board { board() } else { groove(scene) };
    let track = p.tracks[0].id;
    p.tracks[0].clips[0].lanes = vec![ClipLane::new(
        LaneKind::Cc(OPENNESS_CC),
        if on_board {
            BOARD_HAT
                .iter()
                .map(|(st, v)| AutoPoint::new(Ticks((st * S16 as f32) as i64), *v))
                .collect()
        } else {
            OPENNESS
                .iter()
                .map(|(b, v)| AutoPoint::new(Ticks((b * PPQ as f32) as i64), *v))
                .collect()
        },
    )];
    let mut app = CantusApp::from_parts(Some(p), EngineHandle::dummy(), false);
    let tmp = std::env::temp_dir().join("cantus-shoot-drummer");
    app.settings_path = tmp.join("settings.json");
    app.layouts_path = tmp.join("layouts.json");
    app.keymap_path = tmp.join("keymap.toml");
    app.appearance_path = tmp.join("appearance.json");
    let (preset, mode) = if theme == "paper" {
        (cantus_ui::kit::appearance::DEFAULT_LIGHT, Mode::Light)
    } else if theme == "night" {
        ("slate_lapis_night", Mode::Dark)
    } else {
        (cantus_ui::kit::appearance::DEFAULT_DARK, Mode::Dark)
    };
    app.appearance.mode = mode;
    app.appearance.assign(mode, format!("preset:{preset}"));
    app.attach(&ctx);
    studio::studio(&mut app, 256);
    app.settings.roll.drum_by_piece = true;
    app.settings.roll.drum_stroke.clear();
    app.settings.roll.drum_tech_look = u8::from(scene.ends_with("-b"));
    app.settings.roll.drum_repeat = 4;
    app.settings.roll.drum_repeat_gate = 75;
    app.settings.roll.drum_repeat_vel = 1;
    assert!(app.exec(Command::SetDrumFeel {
        track,
        feel: Some(Box::new(feel(track))),
    }));
    let c = app.project().tracks[0].clips[0].id;
    app.select_clip(track, c);
    app.focus_piano_roll();
    if scene == "open" {
        // r48:drum — every state at once: an unfolded piece, a muted row, notes selected.
        use cantus_ui::views::{drum_grid_groups as gg, piano_roll as pr};
        let t = app.project().track(track).unwrap();
        let snare = gg::pieces(t)
            .unwrap()
            .into_iter()
            .find(|p| p.has(38))
            .unwrap();
        gg::set_open(&mut app, track, &snare.id, true);
        let axis = pr::axis_for(&app, track, c);
        let kick = axis.lane_of(36).unwrap();
        assert!(pr::calm::rows::toggle(
            &mut app, &axis, kick, false, track, c
        ));
        let notes = &app.project().tracks[0].clips[0].notes;
        app.selected_notes = notes
            .iter()
            .filter(|n| n.pitch == 42)
            .take(2)
            .map(|n| n.id)
            .collect();
    }
    app.piano_roll.vel_h = 150.0;
    // r48:drum — the board's: the hi-hat chosen, its lanes 188 points tall.
    app.settings.roll.drum_grid_look = u8::from(scene == "classic");
    app.settings.roll.drum_note_colours = match scene {
        "board-accent" => 0,
        "board-neutral" => 1,
        "board-velocity" => 3,
        _ => 2,
    };
    if on_board {
        app.piano_roll.drum_row = Some((track, 42));
        app.piano_roll.vel_h = 188.0;
        app.settings.roll.drum_tech_look = 0;
    }
    let size = if scene == "look-wide" {
        vec2(920.0, 300.0)
    } else if scene == "look-narrow" {
        vec2(360.0, 760.0)
    } else if scene.starts_with("setting") {
        vec2(1100.0, 110.0)
    } else {
        vec2(1280.0, 820.0)
    };
    // Where this scene clicks (read off the frame before): the hi-hat row's numbers, the
    // toolbar's *Repeat* field.
    let target: Rc<Cell<Option<Pos2>>> = Rc::new(Cell::new(None));
    let aim = target.clone();
    let click = |frame: usize, _: &egui::Context| -> Vec<Event> {
        let Some(at) = aim.get() else {
            return Vec::new();
        };
        match frame {
            5 => vec![Event::PointerMoved(at)],
            6 | 7 => vec![Event::PointerButton {
                pos: at,
                button: PointerButton::Primary,
                pressed: frame == 6,
                modifiers: Modifiers::NONE,
            }],
            8 => vec![Event::PointerMoved(pos2(4.0, size.y - 4.0))],
            _ => Vec::new(),
        }
    };
    cantus_ui::raster::keep_shapes(true);
    let mut frame = 0;
    cantus_ui::raster::shoot_events(&ctx, size, zoom, 12, Some(path), click, |root| {
        frame += 1;
        if frame == 2
            && !scene.starts_with("setting")
            && !scene.starts_with("look-w")
            && !scene.starts_with("look-n")
        {
            cantus_ui::views::piano_roll::fit_clip(&mut app, track, c);
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(root, |ui| {
                if scene == "look-wide" || scene == "look-narrow" {
                    // r48:drum — the page's own width, on the dialog's face.
                    let s = cantus_ui::kit::Style::current();
                    ui.painter().rect_filled(ui.max_rect(), 0.0, s.t.menu);
                    let page = ui.max_rect().shrink2(vec2(24.0, 16.0));
                    let mut page = ui.new_child(egui::UiBuilder::new().max_rect(page));
                    cantus_ui::views::appearance_preview::within_page(&mut page, |ui| {
                        cantus_ui::views::drum_grid_look::settings(&mut app, ui)
                    });
                } else if scene.starts_with("setting") {
                    let s = cantus_ui::kit::Style::current();
                    ui.painter().rect_filled(ui.max_rect(), 0.0, s.t.panel);
                    ui.add_space(30.0);
                    cantus_ui::views::drum_grid_paint::look_setting(&mut app, ui, 150.0);
                } else {
                    cantus_ui::views::piano_roll::show(&mut app, ui);
                }
            });
        if frame == 4 {
            let g = app.piano_roll.grid_rect;
            let at = match scene {
                "row-card" => app.piano_roll.point_of(42, 0.0).map(|p| {
                    // r48:drum: the calm rows' one column.
                    pos2(
                        g.left() - cantus_ui::views::piano_roll::calm::FEEL_W * 0.5,
                        p.y,
                    )
                }),
                "repeat" => root.ctx().data(|d| {
                    d.get_temp::<egui::Rect>(egui::Id::new(
                        cantus_ui::views::piano_roll::tech::REPEAT_FIELD,
                    ))
                    .map(|r| r.center())
                }),
                // r48:drum
                "menu" => root.ctx().data(|d| {
                    d.get_temp::<egui::Rect>(egui::Id::new(
                        cantus_ui::views::piano_roll::drum_bar::MORE_KEY,
                    ))
                    .map(|r| r.center())
                }),
                _ => None,
            };
            target.set(at);
        }
    });
    let shapes = cantus_ui::raster::take_shapes();
    let screen = egui::Rect::from_min_size(Pos2::ZERO, size);
    // A card's shot judges the card: the topmost area and what was painted in it (the
    // words under an opaque card are covered, not colliding with it — the dialogs' way in
    // `shoot_clip_make`). The other scenes judge the whole screen.
    let card = matches!(scene, "row-card" | "repeat" | "menu")
        .then(|| {
            ctx.memory(|m| {
                m.areas()
                    .top_layer_id(egui::Order::Foreground)
                    .and_then(|l| m.area_rect(l.id))
            })
        })
        .flatten();
    let (from, focus) = match card {
        Some(r) => {
            let inside = |c: &egui::epaint::ClippedShape| r.expand(4.0).contains_rect(c.clip_rect);
            let from = shapes.iter().rposition(|c| !inside(c)).map_or(0, |i| i + 1);
            (from, r.intersect(screen))
        }
        None => (0, screen),
    };
    map::write(path, &shapes[from..], zoom, focus);
    cantus_ui::raster::keep_shapes(false);
}
