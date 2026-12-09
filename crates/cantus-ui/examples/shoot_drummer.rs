//! r47:drummer — checkpoint 1's mock-up of the drummer's tools (ADR 0183, BACKLOG §6n item
//! 52), drawn with the real kit over the real drum grid: a Tympanum groove whose snare and
//! toms carry a flam, a drag, a ruff and a roll; how a rudiment reads (A where its strokes
//! sound, B the score's sign) and how it is chosen (the technique brush's menu); note repeat
//! (its card, and a run it wrote with a rising velocity); humanise and swing per row (A
//! numbers, B knobs, beside the keys); the hi-hat's openness (A a lane under the grid, B
//! shaded in its row). Night and Paper, English and Spanish, at 200 % (sharp, never a small
//! shot magnified):
//!
//! `cargo run -p cantus-ui --example shoot_drummer -- <dir> [filter…]`.
//!
//! The rudiments' looks are the real code (`drum_grid_paint::TechLook`, a setting); the cards,
//! the row column and the lane are drawn here with the kit's own painters until the owner
//! chooses.

use cantus_core::play_profile::{tech, NoteTech, Tech};
use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::i18n::{t, tf, Locale};
use cantus_ui::kit::{self, text, Brush, Fill, Style};
use cantus_ui::CantusApp;
use egui::{pos2, vec2, Align2, Color32, Id, Order, Pos2, Rect};
use std::path::PathBuf;

#[path = "shots_common/studio.rs"]
mod studio;

const SCENES: [&str; 7] = [
    "tech-a", "tech-b", "repeat", "rows-a", "rows-b", "hat-lane", "hat-row",
];

/// The row column's width (rows-a, rows-b), points.
const COL_W: f32 = 176.0;
/// The mock lane's height (hat-lane), points.
const LANE_H: f32 = 156.0;

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = PathBuf::from(args.next().unwrap_or_else(|| "shots".into()));
    let filters: Vec<String> = args.collect();
    std::fs::create_dir_all(&dir).expect("output dir");
    for scene in SCENES {
        for theme in ["night", "paper"] {
            for lang in [Locale::En, Locale::Es] {
                let name = format!("{scene}-{theme}-{}-200", lang.code());
                if !filters.is_empty() && !filters.iter().any(|f| name.contains(f.as_str())) {
                    continue;
                }
                cantus_ui::i18n::set_locale(lang);
                let path = dir.join(format!("{name}.png"));
                shoot(&path, scene, theme);
                println!("wrote {}", path.display());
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

/// The hi-hat's openness over the two bars (0 closed … 1 open), as points (beat, value): the
/// foot easing it open into the open hat on beat 4, closing, and a half-open wash in bar 2.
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

fn openness_at(beat: f32) -> f32 {
    let mut prev = OPENNESS[0];
    for p in OPENNESS {
        if p.0 >= beat {
            if p.0 == prev.0 {
                return p.1;
            }
            let u = (beat - prev.0) / (p.0 - prev.0);
            return prev.1 + (p.1 - prev.1) * u;
        }
        prev = p;
    }
    prev.1
}

fn shoot(path: &std::path::Path, scene: &str, theme: &str) {
    use cantus_ui::kit::appearance::Mode;
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let th = if theme == "paper" {
        cantus_ui::theme::default_light_theme()
    } else {
        cantus_ui::theme::default_theme()
    };
    cantus_ui::theme::apply(&th, &ctx);
    let mut app = CantusApp::from_parts(Some(groove(scene)), EngineHandle::dummy(), false);
    let tmp = std::env::temp_dir().join("cantus-shoot-drummer");
    app.settings_path = tmp.join("settings.json");
    app.layouts_path = tmp.join("layouts.json");
    app.keymap_path = tmp.join("keymap.toml");
    app.appearance_path = tmp.join("appearance.json");
    let (preset, mode) = if theme == "paper" {
        (cantus_ui::kit::appearance::DEFAULT_LIGHT, Mode::Light)
    } else {
        (cantus_ui::kit::appearance::DEFAULT_DARK, Mode::Dark)
    };
    app.appearance.mode = mode;
    app.appearance.assign(mode, format!("preset:{preset}"));
    app.attach(&ctx);
    studio::studio(&mut app, 256);
    app.settings.roll.drum_by_piece = true;
    app.settings.roll.drum_stroke.clear();
    app.settings.roll.drum_tech_look = u8::from(scene == "tech-b");
    let track = app.project().tracks[0].id;
    let c = app.project().tracks[0].clips[0].id;
    if scene.starts_with("tech") {
        cantus_ui::views::piano_roll::tech::set_brush(&mut app, track, Some(tech::FLAM));
    }
    app.select_clip(track, c);
    if scene == "repeat" {
        // The run the repeat just wrote, selected.
        app.selected_notes = app.project().tracks[0].clips[0]
            .notes
            .iter()
            .filter(|n| n.pitch == 42 && n.start.0 >= 22 * S16)
            .map(|n| n.id)
            .collect();
    }
    app.focus_piano_roll();
    let mut frame = 0;
    cantus_ui::raster::shoot(&ctx, vec2(1280.0, 820.0), 2.0, 8, Some(path), |root| {
        frame += 1;
        if frame == 2 {
            cantus_ui::views::piano_roll::fit_clip(&mut app, track, c);
        }
        if scene.starts_with("rows") && frame == 4 {
            app.piano_roll.scroll_beats = -(COL_W + 4.0) / app.piano_roll.px_per_beat;
        }
        if scene == "hat-lane" {
            egui::Panel::bottom("mock-lane")
                .exact_size(LANE_H)
                .frame(egui::Frame::NONE)
                .show(root, |ui| {
                    if frame >= 3 {
                        hat_lane(ui, &app);
                    }
                });
        }
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(root, |ui| cantus_ui::views::piano_roll::show(&mut app, ui));
        if frame < 3 {
            return;
        }
        let ctx = root.ctx().clone();
        match scene {
            "tech-a" | "tech-b" => {
                tech_menu(&ctx, &app, track);
                let k = if scene == "tech-a" {
                    "look_a"
                } else {
                    "look_b"
                };
                caption(&ctx, &app, mock(k));
            }
            "repeat" => repeat_card(&ctx, &app),
            "rows-a" | "rows-b" => {
                rows(&ctx, &app, scene == "rows-b");
                let k = if scene == "rows-a" {
                    "rows_a"
                } else {
                    "rows_b"
                };
                caption(&ctx, &app, mock(k));
            }
            "hat-lane" => caption(&ctx, &app, mock("lane_a")),
            "hat-row" => {
                hat_row(&ctx, &app);
                caption(&ctx, &app, mock("lane_b"));
            }
            _ => {}
        }
    });
}

/// Where the toolbar's *Technique* field and the place a *Repeat* field would take stand
/// (points; read off the first render).
const BRUSH_AT: Pos2 = pos2(MENU_X, MENU_Y);
const MENU_X: f32 = 206.0;
const MENU_Y: f32 = 26.0;

fn painter(ctx: &egui::Context, name: &str) -> egui::Painter {
    ctx.layer_painter(egui::LayerId::new(Order::Foreground, Id::new(name)))
}

fn label(b: &mut Brush, r: Rect, words: &str, role: text::Role, ink: Color32, align: Align2) {
    let s = Style::current();
    let tx = text::Text::new(words, role, ink)
        .caps(false)
        .align(align)
        .policy(text::Policy::Elide(text::Elide::End));
    let _ = text::paint(b, r, &tx, s.tk());
}

/// The scene's name, in a chip at the grid's lower right: which design the picture shows.
/// The mock-up's own captions (which look each picture shows), in the interface's
/// language: words of this example only, never the product's (the integrated review).
fn mock(key: &str) -> &'static str {
    let es = cantus_ui::i18n::locale() == Locale::Es;
    match (key, es) {
        ("look_a", false) => "A · the strokes where they sound",
        ("look_a", true) => "A · los golpes donde suenan",
        ("look_b", false) => "B · the score's sign",
        ("look_b", true) => "B · el signo de la partitura",
        ("rows_a", false) => "A · numbers beside the keys",
        ("rows_a", true) => "A · números junto a las teclas",
        ("rows_b", false) => "B · knobs beside the keys",
        ("rows_b", true) => "B · perillas junto a las teclas",
        ("lane_a", false) => "A · a lane under the grid",
        ("lane_a", true) => "A · un carril bajo la rejilla",
        ("lane_b", false) => "B · shaded in the hi-hat's row",
        ("lane_b", true) => "B · sombreado en la fila del hi-hat",
        _ => "",
    }
}

fn caption(ctx: &egui::Context, app: &CantusApp, words: &str) {
    let s = Style::current();
    let g = app.piano_roll.grid_rect;
    let w = 300.0;
    let r = Rect::from_min_size(pos2(g.right() - w - 12.0, g.bottom() - 34.0), vec2(w, 24.0));
    kit::with_brush(&painter(ctx, "mock-caption"), |b| {
        b.rrect(r, s.r(4.0), Fill::Solid(s.t.highlight));
        label(
            b,
            r.shrink2(vec2(10.0, 0.0)),
            words,
            text::Role::Control,
            s.t.highlight_glyph,
            Align2::CENTER_CENTER,
        );
    });
}

/// The technique brush's menu as the toolbar's field opens it (the real menu).
fn tech_menu(ctx: &egui::Context, app: &CantusApp, track: TrackId) {
    let prof = cantus_core::play_profile_inst::profile_of(
        &app.project().track(track).unwrap().instrument,
        None,
    );
    egui::Area::new(Id::new("mock-brush-menu"))
        .order(Order::Foreground)
        .fixed_pos(BRUSH_AT)
        .show(ctx, |ui| {
            let _ =
                cantus_ui::views::piano_roll::tech::brush_menu(ui, &prof, None, Some(tech::FLAM));
        });
}

fn card<R>(ctx: &egui::Context, id: &str, at: Pos2, f: impl FnOnce(&mut egui::Ui) -> R) {
    let s = Style::current();
    egui::Area::new(Id::new(id))
        .order(Order::Foreground)
        .fixed_pos(at)
        .show(ctx, |ui| {
            egui::Frame::NONE
                .fill(s.t.menu)
                .stroke(egui::Stroke::new(1.0, s.t.edge))
                .corner_radius(s.r(6.0))
                .inner_margin(12.0)
                .show(ui, |ui| {
                    f(ui);
                });
        });
}

fn row_caption(ui: &mut egui::Ui, words: &str, w: f32) {
    let s = Style::current();
    let (r, _) = ui.allocate_exact_size(vec2(w, 24.0), egui::Sense::hover());
    kit::with_brush(ui.painter(), |b| {
        label(
            b,
            r,
            words,
            text::Role::Label,
            s.t.text_dim,
            Align2::LEFT_CENTER,
        )
    });
}

fn title(ui: &mut egui::Ui, words: &str, w: f32) {
    let s = Style::current();
    let (r, _) = ui.allocate_exact_size(vec2(w, 24.0), egui::Sense::hover());
    kit::with_brush(ui.painter(), |b| {
        label(
            b,
            r,
            words,
            text::Role::Section,
            s.t.menu_text,
            Align2::LEFT_CENTER,
        )
    });
}

/// A card's closing words, a line for each part the words' « · » or « : » parts them into.
fn note_line(ui: &mut egui::Ui, words: &str, w: f32) {
    let s = Style::current();
    let parts: Vec<&str> = words.split(" · ").collect();
    for p in parts {
        let (r, _) = ui.allocate_exact_size(vec2(w, 18.0), egui::Sense::hover());
        kit::with_brush(ui.painter(), |b| {
            label(
                b,
                r,
                p,
                text::Role::Label,
                s.t.text_dim,
                Align2::LEFT_CENTER,
            )
        });
    }
}

/// Note repeat's card, as its toolbar field (*Repeat: 1/16*) opens it.
fn repeat_card(ctx: &egui::Context, app: &CantusApp) {
    use cantus_ui::kit::text::Src;
    let g = app.piano_roll.grid_rect;
    let field =
        ctx.data(|d| d.get_temp::<Rect>(Id::new(cantus_ui::views::piano_roll::tech::REPEAT_FIELD)));
    let at = field.map_or(pos2(g.right() - 470.0, g.top() + 10.0), |r| {
        pos2(r.left(), r.bottom() + 4.0)
    });
    card(ctx, "mock-repeat", at, |ui| {
        let lw = 92.0;
        let w = 336.0;
        title(ui, &t("drummer.repeat.title"), lw + w);
        ui.horizontal(|ui| {
            row_caption(ui, &t("drummer.repeat.rate"), lw);
            let mut sel = 2usize;
            let labels = [
                Src::Str("1/4"),
                Src::Str("1/8"),
                Src::Str("1/16"),
                Src::Str("1/32"),
            ];
            kit::widgets::segmented(ui, &mut sel, &labels, "rate", 220.0);
            let mut on = false;
            kit::widgets::led_button(ui, &mut on, Src::Key("drummer.repeat.triplet"), "t", 110.0);
        });
        ui.horizontal(|ui| {
            row_caption(ui, &t("drummer.repeat.gate"), lw);
            let mut sel = 2usize;
            let labels = [
                Src::Str("25 %"),
                Src::Str("50 %"),
                Src::Str("75 %"),
                Src::Str("100 %"),
            ];
            kit::widgets::segmented(ui, &mut sel, &labels, "gate", w);
        });
        ui.horizontal(|ui| {
            row_caption(ui, &t("drummer.repeat.velocity"), lw);
            let mut sel = 1usize;
            let labels = [
                Src::Key("drummer.repeat.vel_flat"),
                Src::Key("drummer.repeat.vel_up"),
                Src::Key("drummer.repeat.vel_down"),
                Src::Key("drummer.repeat.vel_press"),
            ];
            kit::widgets::segmented(ui, &mut sel, &labels, "vel", w);
        });
        ui.horizontal(|ui| {
            row_caption(ui, "", lw);
            let words = tf("drummer.repeat.range", &[("from", &58), ("to", &112)]);
            kit::widgets::readout(ui, &words, false, "range", 150.0);
        });
        ui.horizontal(|ui| {
            row_caption(ui, &t("drummer.row.swing"), lw);
            let mut on = true;
            kit::widgets::led_button(ui, &mut on, Src::Key("drummer.repeat.swing"), "sw", w);
        });
        note_line(ui, &t("drummer.repeat.how"), lw + w);
    });
}

/// Each row's feel in the mock-up: (key, swing %, humanise words).
fn feel_of(key: u8) -> (Option<u8>, Option<(u8, u8)>) {
    match key {
        42 | 44 | 46 => (Some(58), None),
        38 | 40 => (None, Some((6, 10))),
        36 | 35 => (None, Some((3, 6))),
        _ => (None, None),
    }
}

/// The row column beside the keys: each row's swing and humanise, as numbers (A) or knobs
/// (B); in A, the hi-hat row's card open.
fn rows(ctx: &egui::Context, app: &CantusApp, knobs: bool) {
    use cantus_ui::kit::knob;
    let s = Style::current();
    let g = app.piano_roll.grid_rect;
    let rows = app.piano_roll.shown_rows();
    let ys: Vec<f32> = rows
        .iter()
        .filter_map(|p| app.piano_roll.point_of(*p, 0.0).map(|q| q.y))
        .collect();
    if ys.len() < 2 || ys.len() != rows.len() {
        return;
    }
    let row_h = (ys[0] - ys[1]).abs();
    let col = Rect::from_min_max(
        pos2(g.left(), g.top() - 26.0),
        pos2(g.left() + COL_W, g.bottom()),
    );
    // The swing's cell, then the humanise's (its two numbers).
    let cols = [(0.0f32, 66.0f32), (66.0, COL_W - 66.0)];
    kit::with_brush(&painter(ctx, "mock-rows"), |b| {
        b.rect(col, Fill::Solid(s.t.panel));
        b.vline(col.right(), col.top(), col.bottom(), 1.0, s.t.edge);
        let head = Rect::from_min_size(col.min, vec2(COL_W, 26.0));
        b.rect(head, Fill::Solid(s.t.panel_raised));
        b.hline(head.left(), head.right(), head.bottom(), 1.0, s.t.edge);
        for (k, key) in ["drummer.row.swing", "drummer.row.humanise"]
            .iter()
            .enumerate()
        {
            let r = Rect::from_min_size(
                pos2(head.left() + cols[k].0, head.top()),
                vec2(cols[k].1, 26.0),
            );
            label(
                b,
                r,
                &t(key),
                text::Role::Micro,
                s.t.label,
                Align2::CENTER_CENTER,
            );
        }
        for (p, y) in rows.iter().zip(&ys) {
            let band = Rect::from_center_size(pos2(col.center().x, *y), vec2(COL_W, row_h));
            b.hline(band.left(), band.right(), band.bottom(), 1.0, s.t.grid);
            let (sw, hu) = feel_of(*p);
            let cells = [
                sw.map(|v| format!("{v} %")),
                hu.map(|(ms, pc)| format!("{ms} ms · {pc} %")),
            ];
            for (k, v) in cells.iter().enumerate() {
                let cell = Rect::from_center_size(
                    pos2(col.left() + cols[k].0 + cols[k].1 * 0.5, *y),
                    vec2(cols[k].1 - 8.0, (row_h - 8.0).clamp(14.0, 22.0)),
                );
                if knobs {
                    let val = match k {
                        0 => sw.map_or(0.0, |v| (f32::from(v) - 50.0) / 25.0),
                        _ => hu.map_or(0.0, |(ms, _)| f32::from(ms) / 20.0),
                    };
                    let c = pos2(cell.left() + 12.0, cell.center().y);
                    let look = knob::KnobLook::new(knob::KnobSize::Mini, val, 0.0);
                    knob::paint(b, c, &s, kit::State::REST, &look);
                    let words = v.clone().unwrap_or_else(|| t("drummer.row.none"));
                    let tr = Rect::from_min_max(pos2(c.x + 13.0, cell.top()), cell.max);
                    label(
                        b,
                        tr,
                        &words,
                        text::Role::Micro,
                        s.t.text_dim,
                        Align2::LEFT_CENTER,
                    );
                } else {
                    let words = v.clone().unwrap_or_else(|| t("drummer.row.none"));
                    let st = if v.is_some() {
                        kit::State::LIT
                    } else {
                        kit::State::REST
                    };
                    kit::well::readout(b, cell, &s, st, &words, true);
                }
            }
        }
    });
    if knobs {
        return;
    }
    // The hi-hat row's card, as a click on its numbers (or the key's *Row feel…*) opens it.
    let Some(hat) = rows.iter().position(|p| matches!(p, 42 | 44 | 46)) else {
        return;
    };
    let at = pos2(col.right() + 8.0, ys[hat] - 20.0);
    card(ctx, "mock-row-card", at, |ui| {
        use cantus_ui::kit::text::Src;
        let lw = 92.0;
        let w = 300.0;
        title(ui, &tf("drummer.row.title", &[("row", &"Hi-hat")]), lw + w);
        ui.horizontal(|ui| {
            row_caption(ui, &t("drummer.row.swing_grid"), lw);
            let mut sel = 1usize;
            let labels = [
                Src::Key("drummer.row.eighths"),
                Src::Key("drummer.row.sixteenths"),
            ];
            kit::widgets::segmented(ui, &mut sel, &labels, "grid", w);
        });
        ui.horizontal(|ui| {
            row_caption(ui, &t("drummer.row.swing"), lw);
            let mut sel = 2usize;
            let labels = [
                Src::Str("50 %"),
                Src::Str("54 %"),
                Src::Str("58 %"),
                Src::Str("62 %"),
                Src::Str("66 %"),
            ];
            kit::widgets::segmented(ui, &mut sel, &labels, "swing", w);
        });
        ui.horizontal(|ui| {
            row_caption(ui, &t("drummer.row.timing"), lw);
            let mut sel = 0usize;
            let labels = [
                Src::Str("0 ms"),
                Src::Str("3 ms"),
                Src::Str("6 ms"),
                Src::Str("10 ms"),
                Src::Str("15 ms"),
            ];
            kit::widgets::segmented(ui, &mut sel, &labels, "timing", w);
        });
        ui.horizontal(|ui| {
            row_caption(ui, &t("drummer.row.level"), lw);
            let mut sel = 0usize;
            let labels = [
                Src::Str("0 %"),
                Src::Str("5 %"),
                Src::Str("10 %"),
                Src::Str("20 %"),
            ];
            kit::widgets::segmented(ui, &mut sel, &labels, "level", w);
        });
        ui.horizontal(|ui| {
            row_caption(ui, &t("drummer.row.seed"), lw);
            let (resp, _) = kit::widgets::menu_field(ui, "3", true, false, "seed", 90.0);
            let _ = resp;
        });
        note_line(ui, &t("drummer.row.seed_tip"), lw + w);
    });
}

/// The x of a beat of the clip on the grid (the roll's own zoom and scroll).
fn x_of(app: &CantusApp, beat: f32) -> f32 {
    let v = &app.piano_roll;
    v.grid_rect.left() + (beat - v.scroll_beats) * v.px_per_beat
}

/// The hi-hat's hits in the clip: (beat, velocity, open).
fn hat_hits(app: &CantusApp) -> Vec<(f32, u8, bool)> {
    let c = &app.project().tracks[0].clips[0];
    c.notes
        .iter()
        .filter(|n| matches!(n.pitch, 42 | 44 | 46))
        .map(|n| (n.start.0 as f32 / PPQ as f32, n.velocity, n.pitch == 46))
        .collect()
}

/// A: the openness as a lane under the grid, on the grid's time, closed at the foot.
fn hat_lane(ui: &mut egui::Ui, app: &CantusApp) {
    let s = Style::current();
    let area = ui.max_rect();
    let g = app.piano_roll.grid_rect;
    let cell = Rect::from_min_max(area.min, pos2(g.left() - 1.0, area.bottom()));
    let body = Rect::from_min_max(
        pos2(g.left(), area.top() + 32.0),
        pos2(g.right(), area.bottom() - 8.0),
    );
    kit::with_brush(ui.painter(), |b| {
        b.rect(area, Fill::Solid(s.t.panel));
        b.hline(area.left(), area.right(), area.top() + 0.5, 1.0, s.t.edge);
        // The cell: its name, and the two ends of its scale.
        label(
            b,
            Rect::from_min_size(cell.min + vec2(10.0, 6.0), vec2(cell.width() - 16.0, 20.0)),
            &t("drummer.hat.lane"),
            text::Role::Section,
            s.t.text,
            Align2::LEFT_CENTER,
        );
        let scale_x = cell.right() - 8.0;
        for (key, y) in [
            ("drummer.hat.open", body.top() + 10.0),
            ("drummer.hat.half", body.center().y),
            ("drummer.hat.closed", body.bottom() - 10.0),
        ] {
            let r = Rect::from_min_max(pos2(cell.left() + 10.0, y - 9.0), pos2(scale_x, y + 9.0));
            label(
                b,
                r,
                &t(key),
                text::Role::Micro,
                s.t.text_dim,
                Align2::RIGHT_CENTER,
            );
        }
        b.rect(body, Fill::Solid(s.t.well));
        for f in [0.0f32, 0.5, 1.0] {
            let y = body.bottom() - f * body.height();
            b.hline(body.left(), body.right(), y, 1.0, s.t.grid);
        }
        let mut beat = 0.0f32;
        while beat <= 8.0 {
            let x = x_of(app, beat);
            let col = if beat % 4.0 == 0.0 {
                s.t.grid_bar
            } else {
                s.t.grid_strong
            };
            b.vline(x, body.top(), body.bottom(), 1.0, col);
            beat += 1.0;
        }
        // The curve and the area under it.
        let y_of = |v: f32| body.bottom() - v * body.height();
        let end = x_of(app, 8.0).min(body.right());
        let mut pts = Vec::new();
        let mut x = x_of(app, 0.0).max(body.left());
        while x <= end {
            let beat = app.piano_roll.scroll_beats + (x - g.left()) / app.piano_roll.px_per_beat;
            pts.push(pos2(x, y_of(openness_at(beat))));
            x += 2.0;
        }
        if pts.len() >= 2 {
            let fill = kit::color::with_alpha(s.t.highlight, 0.22);
            for p in &pts {
                b.rect(
                    Rect::from_min_max(pos2(p.x, p.y), pos2(p.x + 2.0, body.bottom())),
                    Fill::Solid(fill),
                );
            }
            b.polyline(&pts, 2.0, s.t.highlight);
        }
        // Where the hats are struck: a dot on the curve, a ring for the open hat.
        for (beat, vel, open) in hat_hits(app) {
            let c = pos2(x_of(app, beat), y_of(openness_at(beat)));
            let r = 2.5 + 2.5 * f32::from(vel) / 127.0;
            if open {
                b.circle_stroke(c, r + 1.5, 1.6, s.t.text);
            } else {
                b.dot(c, r, s.t.text);
            }
        }
        let foot = Rect::from_min_max(
            pos2(body.left() + 4.0, area.top() + 6.0),
            pos2(body.right() - 8.0, area.top() + 26.0),
        );
        label(
            b,
            foot,
            &t("drummer.hat.where"),
            text::Role::Micro,
            s.t.text_dim,
            Align2::LEFT_CENTER,
        );
    });
}

/// B: the openness shaded inside the hi-hat's own row, under its notes' marks.
fn hat_row(ctx: &egui::Context, app: &CantusApp) {
    let s = Style::current();
    let v = &app.piano_roll;
    let rows = v.shown_rows();
    let Some(hat) = rows.iter().find(|p| matches!(p, 42 | 44 | 46)).copied() else {
        return;
    };
    let ys: Vec<f32> = rows
        .iter()
        .filter_map(|p| v.point_of(*p, 0.0).map(|q| q.y))
        .collect();
    if ys.len() < 2 {
        return;
    }
    let row_h = (ys[0] - ys[1]).abs();
    let Some(c) = v.point_of(hat, 0.0) else {
        return;
    };
    let row = Rect::from_center_size(
        pos2(v.grid_rect.center().x, c.y),
        vec2(v.grid_rect.width(), row_h),
    );
    kit::with_brush(&painter(ctx, "mock-hat-row"), |b| {
        let end = x_of(app, 8.0).min(row.right());
        let mut x = x_of(app, 0.0).max(row.left());
        let mut top = Vec::new();
        while x <= end {
            let beat = v.scroll_beats + (x - v.grid_rect.left()) / v.px_per_beat;
            let y = row.bottom() - 2.0 - openness_at(beat) * (row.height() - 4.0);
            top.push(pos2(x, y));
            x += 2.0;
        }
        if top.len() >= 2 {
            let fill = kit::color::with_alpha(s.t.highlight, 0.16);
            for p in &top {
                b.rect(
                    Rect::from_min_max(pos2(p.x, p.y), pos2(p.x + 2.0, row.bottom() - 1.0)),
                    Fill::Solid(fill),
                );
            }
            b.polyline(&top, 1.5, kit::color::with_alpha(s.t.highlight, 0.9));
        }
    });
}
