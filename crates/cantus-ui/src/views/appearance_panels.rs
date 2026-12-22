//! The appearance page's three tabs and its popups (see `appearance.rs`).

use super::appearance::{change, editing_mode};
use super::workspace_widgets as w;
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::appearance::{self as appearance, Mode, PRESETS};
use crate::kit::knob::KnobSize;
use crate::kit::menu::Item;
use crate::kit::text::{self, Elide, Policy, Role, Src, Text};
use crate::kit::tokens::{self, Density};
use crate::kit::widgets::{menu_field, Param};
use crate::kit::{with_brush, Group, Style, Tok};
use egui::{Align2, Context, Id, Order, Pos2, Rect, Sense, Ui, Vec2};
use std::fmt::Write as _;

/// The role pickers (FL's Theme page): the colours that carry a meaning, by name, in board
/// 8's order (three to a row).
const ROLES: [(&str, Tok); 12] = [
    ("appearance51.role.selection", Tok::Selection),
    ("appearance51.role.highlight", Tok::Highlight),
    ("appearance51.role.focus", Tok::Focus),
    ("appearance51.role.record", Tok::Danger),
    ("appearance51.role.led", Tok::Led),
    ("appearance51.role.brand", Tok::Brand),
    ("appearance51.role.meter_low", Tok::MeterLow),
    ("appearance51.role.meter_mid", Tok::MeterMid),
    ("appearance51.role.meter_high", Tok::MeterHigh),
    ("appearance51.role.steps_odd", Tok::StepOddLit),
    ("appearance51.role.steps_even", Tok::StepEvenLit),
    ("appearance51.role.text", Tok::Text),
];

fn base_name(app: &CantusApp, base: &str) -> String {
    if let Some(id) = base.strip_prefix("preset:") {
        if !PRESETS.iter().any(|(p, _)| *p == id) {
            return id.to_string();
        }
        return t(&appearance::preset_name_key(id));
    }
    let _ = app;
    base.strip_prefix("user:").unwrap_or(base).to_string()
}

/// **Look** (round 51, board 8 «Ajuste con vista»): the mode and each mode's theme; the
/// theme's knobs and its form as the desk's calm knobs, each named in full with its value in
/// a well; the colours with a meaning as a 3 × 4 grid; and beside them, where the page is
/// wide enough, a live miniature of the window.
pub fn look(app: &mut CantusApp, ui: &mut Ui) {
    let s = Style::current();
    let k = s.k;
    ui.horizontal(|ui| {
        w::row_label_left(ui, "theme.mode", 106.0, 24.0);
        let mut sel = match app.appearance.mode {
            Mode::Dark => 0,
            Mode::Light => 1,
            Mode::System => 2,
        };
        let labels = [
            Src::Key("theme.mode.dark"),
            Src::Key("theme.mode.light"),
            Src::Key("theme.mode.system"),
        ];
        if crate::kit::chips::chips(ui, &mut sel, &labels, true, &t("theme.mode")).changed() {
            let m = [Mode::Dark, Mode::Light, Mode::System][sel];
            change(app, |a| a.mode = m);
        }
    });
    for (mode, key) in [
        (Mode::Dark, "workspace.appearance.base_dark"),
        (Mode::Light, "workspace.appearance.base_light"),
    ] {
        ui.horizontal(|ui| {
            w::row_label_left(ui, key, 106.0, 24.0);
            let name = base_name(app, &app.appearance.slot(mode).base);
            let fw = (ui.available_width() / k - 8.0).clamp(80.0, 300.0);
            let (resp, clicks) = menu_field(ui, &name, false, false, &t(key), fw);
            if clicks.open {
                app.appearance_page.base_menu = Some((mode, resp.rect.left_bottom()));
            }
        });
    }
    let mode = editing_mode(app);
    let showing = base_name(app, &app.appearance.slot(mode).base);
    let mode_name = t(match mode {
        Mode::Dark => "theme.mode.dark",
        _ => "theme.mode.light",
    });
    caption(
        ui,
        &tf(
            "workspace.appearance.editing",
            &[("mode", &mode_name), ("theme", &showing)],
        ),
    );
    ui.add_space(6.0 * k);
    // The knobs and the swatches on the left; the miniature on the right when it fits.
    let full = ui.available_width();
    let left_w = LEFT_W * k;
    let beside = full >= left_w + 24.0 * k + 300.0 * k;
    let top = ui.cursor().min;
    let left = ui
        .allocate_ui_with_layout(
            Vec2::new(if beside { left_w } else { full }, 0.0),
            egui::Layout::top_down(egui::Align::Min),
            |ui| {
                ui.set_width(if beside { left_w } else { full });
                knobs_and_colours(app, ui, mode);
            },
        )
        .response
        .rect;
    if beside {
        let x = top.x + left_w + 24.0 * k;
        let w_ = (full - left_w - 24.0 * k).min(420.0 * k);
        let r = Rect::from_min_size(Pos2::new(x, top.y), Vec2::new(w_, left.height()));
        miniature_at(ui, r);
    } else {
        ui.add_space(8.0 * k);
        let (r, _) = ui.allocate_exact_size(
            Vec2::new(full, (full * 0.62).min(300.0 * k) + 44.0 * k),
            Sense::hover(),
        );
        miniature_at(ui, r);
    }
}

/// The left column's width at 100 %: five knob units of 90 and their margins.
const LEFT_W: f32 = 470.0;
/// A knob unit: its width and height at 100 % (board 8: label, Ø28 knob, value well).
const UNIT: Vec2 = Vec2::new(90.0, 88.0);

/// The theme's knobs, its form and the colours with a meaning.
fn knobs_and_colours(app: &mut CantusApp, ui: &mut Ui, mode: Mode) {
    let s = Style::current();
    let k = s.k;
    // FL's knobs: they move the whole ladder at once.
    crate::kit::dialog_parts::head(ui, &t("workspace.appearance.adjust"));
    let base = app
        .appearance
        .base_theme(&app.appearance.slot(mode).base, mode);
    let mut knobs = app.appearance.slot(mode).knobs.unwrap_or(base.knobs);
    let before = knobs;
    let pct = |v: f32, b: &mut String| {
        let _ = write!(b, "{:+.0} %", v * 100.0);
    };
    // r51:panels — a row's knobs first, then all its words and wells in one pass: the kit's
    // atlas and the font's texture alternate once a row, not once a knob (draw calls).
    let mut units = Vec::with_capacity(5);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        units.push(knob_unit(
            ui,
            &mut knobs.hue,
            -180.0..=180.0,
            "theme.knobs.hue",
            |v, b| {
                let _ = write!(b, "{v:+.0}°");
            },
        ));
        units.push(knob_unit(
            ui,
            &mut knobs.saturation,
            -1.0..=1.0,
            "theme.knobs.saturation",
            pct,
        ));
        units.push(knob_unit(
            ui,
            &mut knobs.brightness,
            -1.0..=1.0,
            "theme.knobs.brightness",
            pct,
        ));
        units.push(knob_unit(
            ui,
            &mut knobs.contrast,
            -1.0..=1.0,
            "theme.knobs.contrast",
            pct,
        ));
        units.push(knob_unit(
            ui,
            &mut knobs.text,
            -1.0..=1.0,
            "theme.knobs.text",
            pct,
        ));
    });
    paint_units(ui, &units);
    if knobs != before {
        change(app, |a| a.slot_mut(mode).knobs = Some(knobs));
    }
    crate::kit::dialog_parts::head(ui, &t("workspace.appearance.form"));
    let mut form = app.appearance.slot(mode).form.unwrap_or(base.form);
    let before = form;
    let mut units = Vec::with_capacity(3);
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        let pct = |v: f32, b: &mut String| {
            let _ = write!(b, "{:.0} %", v * 100.0);
        };
        units.push(knob_unit(
            ui,
            &mut form.depth,
            0.0..=1.5,
            "theme.form.depth",
            pct,
        ));
        units.push(knob_unit(
            ui,
            &mut form.roundness,
            0.0..=2.5,
            "theme.form.roundness",
            pct,
        ));
        units.push(knob_unit(
            ui,
            &mut form.text_size,
            0.8..=1.4,
            "theme.form.text_size",
            pct,
        ));
        ui.add_space(10.0 * k);
        ui.vertical(|ui| {
            ui.add_space(10.0 * k);
            w::row_label_left(ui, "theme.form.density", 120.0, 22.0);
            let mut d = match form.density {
                Density::Compact => 0,
                Density::Normal => 1,
                Density::Comfortable => 2,
            };
            let labels = [
                Src::Key("theme.form.density.compact"),
                Src::Key("theme.form.density.normal"),
                Src::Key("theme.form.density.comfortable"),
            ];
            if crate::kit::chips::chips(ui, &mut d, &labels, true, &t("theme.form.density"))
                .changed()
            {
                form.density = [Density::Compact, Density::Normal, Density::Comfortable][d];
            }
        });
    });
    paint_units(ui, &units);
    if form != before {
        change(app, |a| a.slot_mut(mode).form = Some(form));
    }
    crate::kit::dialog_parts::head(ui, &t("workspace.appearance.roles"));
    let tokens = tokens::current();
    let overrides = app.appearance.slot(mode).overrides.clone();
    let col_w = (ui.available_width() / 3.0).min(156.0 * k);
    // The twelve as one grid in one brush (swatches, then their names): two draw calls.
    let (grid, _) = ui.allocate_exact_size(Vec2::new(col_w * 3.0, 34.0 * k * 4.0), Sense::hover());
    let mut cells = Vec::with_capacity(ROLES.len());
    for (i, (key, tok)) in ROLES.iter().enumerate() {
        let cell = Rect::from_min_size(
            Pos2::new(
                grid.left() + (i % 3) as f32 * col_w,
                grid.top() + (i / 3) as f32 * 34.0 * k,
            ),
            Vec2::new(col_w, 34.0 * k),
        );
        let sw = Rect::from_min_size(
            Pos2::new(cell.left(), cell.center().y - 14.0 * k),
            Vec2::splat(28.0 * k),
        );
        let resp = ui.interact(sw, Id::new(("cantus-meaning", i)), Sense::click());
        let name = t(key);
        if resp.hovered() {
            crate::kit::hint::set_text(ui.ctx(), &name, "", crate::kit::hint::Caps::NONE);
        }
        if resp.clicked() {
            app.appearance_page.editing = Some((*tok, resp.rect.right_top()));
        }
        cells.push((cell, sw, name, *tok, resp.hovered()));
    }
    with_brush(ui.painter(), |b| {
        for (cell, sw, name, tok, hovered) in &cells {
            let c = tokens.get(*tok).to_opaque();
            b.register(*sw, "swatch", w::SWATCH_TOKENS, &[]);
            let r = b.snap_rect(*sw);
            let rad = s.r(3.0);
            b.rrect(
                r,
                rad,
                crate::kit::Fill::Solid(crate::kit::color::shade(
                    s.t.edge,
                    if *hovered { 0.1 } else { 0.0 },
                )),
            );
            b.rrect(
                r.shrink(b.px()),
                (rad - b.px()).max(0.0),
                crate::kit::Fill::Solid(c),
            );
            if overrides.contains_key(tok.key()) {
                b.circle(
                    Pos2::new(r.right() - 4.0 * k, r.top() + 4.0 * k),
                    2.5 * k,
                    crate::kit::Fill::Solid(crate::kit::color::on_fill(c)),
                );
            }
            let nr = Rect::from_min_max(
                Pos2::new(sw.right() + 8.0 * k, cell.top()),
                Pos2::new(cell.right() - 4.0 * k, cell.bottom()),
            );
            let _ = text::paint(
                b,
                nr,
                &Text::new(name, Role::Body, s.t.text)
                    .align(Align2::LEFT_CENTER)
                    .policy(Policy::Elide(Elide::End)),
                s.tk(),
            );
        }
    });
    ui.add_space(4.0 * k);
    ui.horizontal(|ui| {
        if w::button(
            ui,
            Src::Key("theme.reset_all"),
            0.0,
            !app.appearance.slot(mode).is_pristine(),
        )
        .clicked()
        {
            change(app, |a| a.reset_all(mode));
        }
    });
}

/// A knob unit's words and well, painted after its row's knobs ([`paint_units`]).
struct Unit {
    label: Rect,
    well: Rect,
    name: String,
    value: String,
}

/// A theme knob as board 8 draws it: its name in full, the desk's calm knob (Ø28), its value
/// in a well. Drag, wheel-less (the page scrolls), double-click to the default. The knob is
/// painted here; its name and value by [`paint_units`] with the rest of the row.
fn knob_unit(
    ui: &mut Ui,
    v: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    key: &'static str,
    fmt: impl Fn(f32, &mut String),
) -> Unit {
    let s = Style::current();
    let k = s.k;
    let default = if key.starts_with("theme.form") {
        1.0
    } else {
        0.0
    };
    let (rect, _) = ui.allocate_exact_size(UNIT * k, Sense::hover());
    let label = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 16.0 * k));
    let size = (KnobSize::M.diameter() + 6.0) * k;
    let knob = Rect::from_center_size(
        Pos2::new(rect.center().x, rect.top() + 39.0 * k),
        Vec2::splat(size),
    );
    let well = Rect::from_center_size(
        Pos2::new(rect.center().x, rect.top() + 75.0 * k),
        Vec2::new(60.0 * k, 18.0 * k),
    );
    let name = t(key);
    crate::kit::knob_slate::desk_next(crate::kit::knob_slate::DeskKnob::Flat, None);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(knob));
    Param::new(v, range, default)
        .format(&fmt)
        .size(KnobSize::M)
        .name(&name)
        .show(&mut child);
    let mut value = String::new();
    fmt(*v, &mut value);
    Unit {
        label,
        well,
        name,
        value,
    }
}

/// A row of knob units' names, wells and values, in one brush.
fn paint_units(ui: &Ui, units: &[Unit]) {
    let s = Style::current();
    with_brush(ui.painter(), |b| {
        for u in units {
            let _ = text::paint(
                b,
                u.label,
                &Text::new(&u.name, Role::Label, s.t.text_dim)
                    .caps(false)
                    .align(Align2::CENTER_CENTER)
                    .policy(Policy::Elide(Elide::End)),
                s.tk(),
            );
            let wr = b.snap_rect(u.well);
            b.rrect(wr, s.r(3.0), crate::kit::Fill::Solid(s.t.well));
            let _ = text::paint(
                b,
                wr,
                &Text::new(&u.value, Role::Value, s.t.text).align(Align2::CENTER_CENTER),
                s.tk(),
            );
        }
    });
}

/// «Así se ve»: the miniature with its title above and its line below, in `r`.
fn miniature_at(ui: &mut Ui, r: Rect) {
    let s = Style::current();
    let k = s.k;
    let band = Rect::from_min_size(r.min, Vec2::new(r.width(), 22.0 * k));
    let h = (r.width() * 0.63).min(r.height() - 50.0 * k).max(120.0 * k);
    let pic = Rect::from_min_size(
        Pos2::new(r.left(), band.bottom() + 4.0 * k),
        Vec2::new(r.width(), h),
    );
    with_brush(ui.painter(), |b| {
        let _ = text::paint(
            b,
            band,
            &Text::key("appearance51.mini", Role::Section, s.t.text).align(Align2::LEFT_CENTER),
            s.tk(),
        );
        b.register(pic, "appearance_miniature", MINI_TOKENS, &[]);
        super::appearance_look::paint_window(b, pic, &s.t, k);
        let _ = text::paint(
            b,
            Rect::from_min_size(
                Pos2::new(pic.left(), pic.bottom() + 6.0 * k),
                Vec2::new(pic.width(), 16.0 * k),
            ),
            &Text::key("appearance51.mini.hint", Role::Label, s.t.text_dim)
                .align(Align2::LEFT_CENTER)
                .policy(Policy::Elide(Elide::End)),
            s.tk(),
        );
    });
}

/// The tokens the miniature paints with.
const MINI_TOKENS: &[Tok] = &[
    Tok::Ink,
    Tok::Toolbar,
    Tok::PanelRaised,
    Tok::Strip,
    Tok::Edge,
    Tok::MeterLow,
    Tok::HueDynamics,
    Tok::HueSource,
    Tok::HueTone,
    Tok::HueMod,
    Tok::HueSpace,
];

/// A dim line of explanation, in a box.
fn caption(ui: &mut Ui, s: &str) {
    let st = Style::current();
    let (rect, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0 * st.k), Sense::hover());
    with_brush(ui.painter(), |b| {
        let _ = text::paint(
            b,
            rect,
            &Text::new(s, Role::Label, st.t.text_dim)
                .align(Align2::LEFT_CENTER)
                .policy(Policy::Elide(Elide::End)),
            st.tk(),
        );
    });
}

/// **Colours**: every token, searchable and grouped; or the picked element's.
pub fn colours(app: &mut CantusApp, ui: &mut Ui) {
    let s = Style::current();
    let k = s.k;
    let mode = editing_mode(app);
    ui.horizontal(|ui| {
        let fw = (ui.available_width() / k - 118.0).max(120.0);
        let mut q = std::mem::take(&mut app.appearance_page.search);
        w::text_field(
            ui,
            egui::Id::new("theme-search"),
            &mut q,
            "theme.search",
            fw,
        );
        app.appearance_page.search = q;
        if w::button(ui, Src::Key("theme.inspect"), 110.0, true).clicked() {
            app.toggle_pick();
        }
    });
    let picked: Option<Vec<Tok>> = app
        .appearance_page
        .picked
        .as_ref()
        .map(|item| item.all_tokens().collect());
    if let Some(item) = app.appearance_page.picked {
        ui.horizontal(|ui| {
            caption_inline(
                ui,
                &tf("workspace.appearance.picked", &[("part", &item.part)]),
            );
            if w::button(ui, Src::Key("workspace.appearance.show_all"), 0.0, true).clicked() {
                app.appearance_page.picked = None;
            }
        });
    }
    let found: Vec<Tok> = match &picked {
        Some(list) => list.clone(),
        None => tokens::search(&app.appearance_page.search),
    };
    let current = tokens::current();
    let overrides = app.appearance.slot(mode).overrides.clone();
    for group in Group::ALL {
        let in_group: Vec<Tok> = found
            .iter()
            .copied()
            .filter(|t| t.group() == group)
            .collect();
        if in_group.is_empty() {
            continue;
        }
        let band = w::band(ui, Src::Key(group_key(group)));
        // "Reset this group" at the band's right end.
        let any = in_group.iter().any(|t| overrides.contains_key(t.key()));
        if any {
            let r = Rect::from_min_max(
                Pos2::new(band.right() - 110.0 * k, band.top() + 1.0),
                Pos2::new(band.right() - 4.0 * k, band.bottom() - 1.0),
            );
            let resp = ui.interact(r, Id::new(("reset-group", group)), Sense::click());
            with_brush(ui.painter(), |b| {
                let _ = text::paint(
                    b,
                    r,
                    &Text::key(
                        "theme.reset_group",
                        Role::Label,
                        if resp.hovered() {
                            s.t.text
                        } else {
                            s.t.text_dim
                        },
                    )
                    .align(Align2::RIGHT_CENTER)
                    .policy(Policy::Elide(Elide::End)),
                    s.tk(),
                );
            });
            if resp.clicked() {
                change(app, |a| a.reset_group(mode, group));
            }
        }
        for tok in in_group {
            token_row(
                app,
                ui,
                tok,
                current.get(tok),
                overrides.contains_key(tok.key()),
                mode,
            );
        }
    }
    if found.is_empty() {
        caption(ui, &t("workspace.appearance.none_found"));
    }
}

fn group_key(g: Group) -> &'static str {
    match g {
        Group::Surfaces => "kit.group.surface",
        Group::Lines => "kit.group.lines",
        Group::Text => "kit.group.text",
        Group::Accents => "kit.group.accent",
        Group::Meters => "kit.group.meters",
        Group::Mixer => "kit.group.mixer",
        Group::Knobs => "kit.group.knob",
        Group::Devices => "kit.group.device",
        Group::Steps => "kit.group.steps",
        Group::Keys => "kit.group.keys",
        Group::Menus => "kit.group.menu",
        Group::Hues => "kit.group.hue",
        Group::Depth => "kit.group.depth",
        Group::Editors => "kit.group.editor",
    }
}

fn caption_inline(ui: &mut Ui, s: &str) {
    let st = Style::current();
    let w = text::measure(ui.ctx(), &Text::new(s, Role::Label, st.t.text_dim), st.tk()).x;
    let (rect, _) = ui.allocate_exact_size(Vec2::new(w + 4.0, 22.0 * st.k), Sense::hover());
    with_brush(ui.painter(), |b| {
        let _ = text::paint(
            b,
            rect,
            &Text::new(s, Role::Label, st.t.text_dim).align(Align2::LEFT_CENTER),
            st.tk(),
        );
    });
}

/// One token: its swatch, its name, its key, and its reset when it is the user's.
fn token_row(
    app: &mut CantusApp,
    ui: &mut Ui,
    tok: Tok,
    c: egui::Color32,
    changed: bool,
    mode: Mode,
) {
    let s = Style::current();
    let k = s.k;
    let name = t(&tok.name_key());
    ui.horizontal(|ui| {
        let r = w::swatch(ui, c, Vec2::new(30.0, 20.0), changed, &name);
        if r.clicked() {
            app.appearance_page.editing = Some((tok, r.rect.right_top()));
        }
        let avail = ui.available_width();
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(avail - 28.0 * k, 22.0 * k), Sense::hover());
        with_brush(ui.painter(), |b| {
            let key_w = (rect.width() * 0.42).min(170.0 * k);
            let nr = Rect::from_min_max(
                rect.min,
                Pos2::new(rect.right() - key_w - 6.0 * k, rect.bottom()),
            );
            let kr = Rect::from_min_max(Pos2::new(rect.right() - key_w, rect.top()), rect.max);
            let _ = text::paint(
                b,
                nr,
                &Text::new(&name, Role::Body, s.t.text)
                    .align(Align2::LEFT_CENTER)
                    .policy(Policy::Elide(Elide::End)),
                s.tk(),
            );
            let _ = text::paint(
                b,
                kr,
                &Text::new(tok.key(), Role::Micro, s.t.text_dim)
                    .caps(false)
                    .align(Align2::RIGHT_CENTER)
                    .policy(Policy::Elide(Elide::Middle)),
                s.tk(),
            );
        });
        if changed
            && w::glyph_key(
                ui,
                crate::kit::glyph::Glyph::Undo,
                false,
                20.0,
                &t("theme.reset_token"),
            )
            .clicked()
        {
            change(app, |a| a.reset_token(mode, tok));
        }
    });
}

/// **Themes**: save, duplicate, delete, share and import; the faders' cap and the desk's knob
/// (the logo and the icon moved to *Logo and icon*, round 51).
pub fn themes(app: &mut CantusApp, ui: &mut Ui) {
    let s = Style::current();
    let k = s.k;
    let mode = editing_mode(app);
    w::band(ui, Src::Key("workspace.appearance.save"));
    ui.horizontal(|ui| {
        let fw = (ui.available_width() / k - 100.0).max(120.0);
        let mut name = std::mem::take(&mut app.appearance_page.name);
        w::text_field(
            ui,
            egui::Id::new("theme-name"),
            &mut name,
            "workspace.appearance.theme_name",
            fw,
        );
        let ok = !name.trim().is_empty();
        if w::button(ui, Src::Key("theme.save_as"), 92.0, ok).clicked() {
            let n = name.trim().to_string();
            change(app, |a| {
                a.save_as(mode, &n);
            });
            name.clear();
        }
        app.appearance_page.name = name;
    });
    w::band(ui, Src::Key("workspace.appearance.yours"));
    let names: Vec<String> = app
        .appearance
        .themes
        .iter()
        .map(|t| t.name.clone())
        .collect();
    if names.is_empty() {
        caption(ui, &t("workspace.appearance.no_themes"));
    }
    for name in names {
        theme_row(app, ui, &name, &format!("user:{name}"), true);
    }
    w::band(ui, Src::Key("workspace.appearance.presets"));
    for (id, _) in PRESETS {
        let base = format!("preset:{id}");
        let label = base_name(app, &base);
        theme_row(app, ui, &label, &base, false);
    }
    ui.horizontal(|ui| {
        if w::button(ui, Src::Key("theme.import"), 0.0, true).clicked() {
            import(app);
        }
        if w::button(ui, Src::Key("theme.export"), 0.0, true).clicked() {
            let theme = app.appearance.resolve_mode(mode);
            export(app, &theme);
        }
        if w::button(ui, Src::Key("menu.open_theme_file"), 0.0, true).clicked() {
            app.reveal_theme_file();
        }
    });
    if let Some((m, err)) = app.appearance_page.message.clone() {
        let st = Style::current();
        let (rect, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 18.0 * k), Sense::hover());
        with_brush(ui.painter(), |b| {
            let _ = text::paint(
                b,
                rect,
                &Text::new(
                    &m,
                    Role::Label,
                    if err { st.t.danger } else { st.t.text_dim },
                )
                .align(Align2::LEFT_CENTER)
                .policy(Policy::Elide(Elide::End)),
                st.tk(),
            );
        });
    }

    super::appearance_look::fader_section(app, ui); // r37:finish
}

/// One theme: its name, and what can be done with it.
fn theme_row(app: &mut CantusApp, ui: &mut Ui, label: &str, base: &str, own: bool) {
    let s = Style::current();
    let k = s.k;
    let preview = super::appearance_look::preview_tokens(app, base);
    ui.horizontal(|ui| {
        let used_dark = app.appearance.dark.base == base;
        let used_light = app.appearance.light.base == base;
        let (chip, resp) = ui.allocate_exact_size(Vec2::new(64.0 * k, 38.0 * k), Sense::hover());
        with_brush(ui.painter(), |b| {
            super::appearance_look::paint_preview(b, chip, &preview, k);
        });
        resp.on_hover_text(tf("look.preview", &[("name", &label)]));
        let (rect, _) = ui.allocate_exact_size(Vec2::new(150.0 * k, 38.0 * k), Sense::hover());
        with_brush(ui.painter(), |b| {
            let _ = text::paint(
                b,
                rect,
                &Text::new(label, Role::Body, s.t.text)
                    .align(Align2::LEFT_CENTER)
                    .policy(Policy::Elide(Elide::Middle)),
                s.tk(),
            );
        });
        if w::button(ui, Src::Key("theme.mode.dark"), 64.0, !used_dark).clicked() {
            let b = base.to_string();
            change(app, |a| a.assign(Mode::Dark, b));
        }
        if w::button(ui, Src::Key("theme.mode.light"), 64.0, !used_light).clicked() {
            let b = base.to_string();
            change(app, |a| a.assign(Mode::Light, b));
        }
        if w::button(ui, Src::Key("theme.duplicate"), 0.0, true).clicked() {
            let mut n = 2;
            let stem = label.to_string();
            let mut name = tf("workspace.appearance.copy_of", &[("name", &stem)]);
            while app.appearance.themes.iter().any(|t| t.name == name) {
                name = format!(
                    "{} {n}",
                    tf("workspace.appearance.copy_of", &[("name", &stem)])
                );
                n += 1;
            }
            let b = base.to_string();
            change(app, |a| {
                a.duplicate(&b, &name);
            });
        }
        if own && w::button(ui, Src::Key("theme.delete"), 0.0, true).clicked() {
            let name = label.to_string();
            change(app, |a| a.delete(&name));
        }
    });
}

fn import(app: &mut CantusApp) {
    let Some(path) = rfd::FileDialog::new()
        .add_filter("JSON", &["json"])
        .pick_file()
    else {
        return;
    };
    let result = std::fs::read_to_string(&path).map_err(|e| e.to_string());
    let mut out = None;
    change(app, |a| {
        out = Some(result.and_then(|json| a.import(&json)));
    });
    app.appearance_page.message = match out {
        Some(Ok(name)) => Some((
            tf("workspace.appearance.imported", &[("name", &name)]),
            false,
        )),
        Some(Err(e)) => Some((e, true)),
        None => None,
    };
}

fn export(app: &mut CantusApp, theme: &crate::theme::Theme) {
    let Some(path) = rfd::FileDialog::new()
        .add_filter("JSON", &["json"])
        .set_file_name(format!("{}.json", theme.name))
        .save_file()
    else {
        return;
    };
    app.appearance_page.message = Some(
        match std::fs::write(&path, appearance::export_theme(theme)) {
            Ok(()) => (
                tf(
                    "workspace.appearance.exported",
                    &[("path", &path.display())],
                ),
                false,
            ),
            Err(e) => (e.to_string(), true),
        },
    );
}

/// The colour picker of the token being edited, and the base theme menu.
pub fn popups(app: &mut CantusApp, ctx: &Context) {
    let s = Style::current();
    let mode = editing_mode(app);
    if let Some((tok, at)) = app.appearance_page.editing {
        let mut c = tokens::current().get(tok);
        let mut close = false;
        let area = egui::Area::new(Id::new("cantus-colour-picker"))
            .order(Order::Foreground)
            .fixed_pos(at + Vec2::new(8.0, 0.0))
            .constrain(true)
            .show(ctx, |ui| {
                egui::Frame::NONE
                    .fill(s.t.menu)
                    .corner_radius(s.r(6.0))
                    .inner_margin(10.0 * s.k)
                    .show(ui, |ui| {
                        ui.set_max_width(260.0 * s.k);
                        let name = t(&tok.name_key());
                        caption(ui, &name);
                        if egui::widgets::color_picker::color_picker_color32(
                            ui,
                            &mut c,
                            egui::widgets::color_picker::Alpha::Opaque,
                        ) {
                            change(app, |a| a.set_token(mode, tok, c));
                        }
                        ui.horizontal(|ui| {
                            if w::button(ui, Src::Key("theme.reset_token"), 0.0, true).clicked() {
                                change(app, |a| a.reset_token(mode, tok));
                            }
                            if w::button(ui, Src::Key("workspace.close"), 0.0, true).clicked() {
                                close = true;
                            }
                        });
                    });
            });
        let outside = ctx.input(|i| i.pointer.any_pressed())
            && !ctx
                .pointer_interact_pos()
                .is_some_and(|p| area.response.rect.contains(p));
        if close || outside || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            app.appearance_page.editing = None;
        }
    }
    if let Some((for_mode, at)) = app.appearance_page.base_menu {
        let mut bases: Vec<String> = PRESETS
            .iter()
            .map(|(id, _)| format!("preset:{id}"))
            .collect();
        bases.extend(
            app.appearance
                .themes
                .iter()
                .map(|t| format!("user:{}", t.name)),
        );
        let labels: Vec<String> = bases.iter().map(|b| base_name(app, b)).collect();
        let current = app.appearance.slot(for_mode).base.clone();
        let items: Vec<Item<'_>> = labels
            .iter()
            .zip(&bases)
            .map(|(l, b)| Item::Action {
                label: Src::Str(l),
                check: crate::kit::menu::Check::Radio(*b == current),
                shortcut: None,
                submenu: false,
                enabled: true,
            })
            .collect();
        // Each row carries its theme's swatch at the right, painted with that theme's own
        // tokens as the Themes tab's rows are (round 26); the menu is as wide as its
        // longest name plus the swatch, so no name runs under one.
        let previews: Vec<crate::kit::Tokens> = bases
            .iter()
            .map(|b| super::appearance_look::preview_tokens(app, b))
            .collect();
        let k = s.k;
        let sw = Vec2::new(40.0 * k, 16.0 * k);
        let names_w = labels
            .iter()
            .map(|l| text::measure(ctx, &Text::new(l, Role::Body, s.t.menu_text), s.tk()).x)
            .fold(0.0f32, f32::max);
        let width = (22.0 * k + names_w + 16.0 * k + sw.x + 10.0 * k).max(220.0 * k);
        let mut chosen = None;
        let mut swatches: Vec<(String, Rect)> = Vec::with_capacity(bases.len());
        let area = egui::Area::new(Id::new("cantus-base-menu"))
            .order(Order::Foreground)
            .fixed_pos(at)
            .constrain(true)
            .show(ctx, |ui| {
                // The menu's sheet (a bare area has no frame to be it: round 39's lists in a
                // popup paint their rows only).
                crate::kit::automate::frame().show(ui, |ui| {
                    // r51:window — inside the window (issue #6).
                    crate::kit::menu::fit(ui, |ui| {
                        let (resp, c) = crate::kit::widgets::menu_list(ui, &items, width);
                        chosen = c.clicked;
                        with_brush(ui.painter(), |b| {
                            for (i, t) in previews.iter().enumerate() {
                                let row = crate::kit::menu::row(resp.rect, &items, s.d(1.0), i);
                                let r = Rect::from_center_size(
                                    Pos2::new(row.right() - 6.0 * k - sw.x * 0.5, row.center().y),
                                    sw,
                                );
                                super::appearance_look::paint_preview(b, r, t, k * 0.5);
                                swatches.push((bases[i].clone(), r));
                            }
                        });
                    });
                });
            });
        ctx.data_mut(|d| d.insert_temp(swatches_id(), swatches));
        let outside = ctx.input(|i| i.pointer.any_pressed())
            && !ctx
                .pointer_interact_pos()
                .is_some_and(|p| area.response.rect.contains(p));
        if let Some(i) = chosen {
            let b = bases[i].clone();
            change(app, |a| a.assign(for_mode, b));
        }
        if chosen.is_some() || outside || ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            app.appearance_page.base_menu = None;
        }
    }
}

fn swatches_id() -> Id {
    Id::new("cantus-base-menu-swatches")
}

/// Where the open base-theme menu painted each theme's swatch last frame, by its base
/// (`preset:<id>` / `user:<name>`) — for tests and tools.
pub fn base_menu_swatches(ctx: &Context) -> Vec<(String, Rect)> {
    ctx.data(|d| d.get_temp::<Vec<(String, Rect)>>(swatches_id()))
        .unwrap_or_default()
}
