//! The export dialog, drawn with the kit (ADR 0024, ADR 0033 §7): a floating panel over a
//! dimmed room, its title row, the presets as cards down the left, the choices in banded
//! rows on the right (what, format and quality, rate, channels, dither, loudness, tags),
//! and a footer with the progress and the buttons. No stock egui widget: segments, menu
//! fields, lamps, wells and caps.

use super::audio_parts as parts;
use super::export::{self as ex};
use super::workspace_widgets as w;
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::glyph::Glyph;
use crate::kit::menu::{Check, Item};
use crate::kit::popup_fit::PopupFit as _; // r51:window — issue #6
use crate::kit::text::{self, Elide, Policy, Role, Src, Text};
use crate::kit::{band, well, with_brush, Fill, State, Style, Tok};
use cantus_export::{ExportSettings, Preset, Scope};
use egui::{Align2, Id, Pos2, Rect, Response, Sense, Ui, Vec2};

/// The window at 100 %.
pub const SIZE: Vec2 = Vec2::new(820.0, 740.0);
/// The presets' column.
const LEFT: f32 = 210.0;
/// A row's caption column.
pub(super) const CAPTION: f32 = 118.0;

/// The dialog, when open.
pub fn show(app: &mut CantusApp, ctx: &egui::Context) {
    if app.export.dialog.is_none() {
        return;
    }
    ctx.data_mut(|d| d.remove::<Geo>(geo_id()));
    // A menu left open behind the dialog when it opened (a clip's context menu) goes: it
    // would sit under the veil and take Esc and Enter.
    if std::mem::take(&mut app.export.fresh) {
        egui::Popup::close_all(ctx);
    }
    // A list open as the frame starts takes Esc for itself, and a tag being typed takes
    // Enter (egui closes the one and lets go of the other during the frame — a single-line
    // field gives up its focus on the Enter that confirms it — so both are asked before
    // anything is drawn).
    let list_open = egui::Popup::is_any_open(ctx);
    let typing = ctx.egui_wants_keyboard_input() || crate::kit::field::active(ctx);
    let s = Style::current();
    let k = s.k;
    let screen = ctx.content_rect();
    let busy = app.export.busy();
    if busy {
        ctx.request_repaint_after(std::time::Duration::from_millis(50));
    }
    egui::Area::new(Id::new("cantus-export-veil"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            let (r, _) = ui.allocate_exact_size(screen.size(), Sense::click());
            with_brush(ui.painter(), |b| {
                b.rect(r, Fill::Solid(super::workspace_settings::scrim_fill(&s)))
            });
        });
    let size = (SIZE * k).min(screen.size() - Vec2::splat(24.0));
    let rect = Rect::from_center_size(screen.center(), size);
    let mut close = false;
    egui::Area::new(layer().id)
        .order(egui::Order::Foreground)
        .fixed_pos(rect.min)
        .show(ctx, |ui| {
            ui.set_min_size(size);
            parts::panel(ui, rect, &s);
            let head = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 44.0 * k));
            if super::workspace_settings::title(ui, head, &s, Glyph::Send, "export_audio.title") {
                close = true;
            }
            // r51:panels — board 11: one sentence under the title; a status line, then the
            // footer band (Esc at the left, Cancel and Export at the right).
            let lead = Rect::from_min_max(
                Pos2::new(rect.left() + 18.0 * k, head.bottom() + 4.0 * k),
                Pos2::new(rect.right() - 18.0 * k, head.bottom() + 24.0 * k),
            );
            with_brush(ui.painter(), |b| {
                let _ = text::paint(
                    b,
                    lead,
                    &Text::key("panels51.dialog.export.lead", Role::Label, s.t.text_dim)
                        .align(Align2::LEFT_CENTER)
                        .policy(Policy::Elide(Elide::End)),
                    s.tk(),
                );
            });
            let foot = Rect::from_min_max(
                Pos2::new(
                    rect.left() + 18.0 * k,
                    rect.bottom() - 14.0 * k - s.s(crate::kit::dialog::HEIGHT) - 38.0 * k,
                ),
                Pos2::new(rect.right() - 18.0 * k, rect.bottom()),
            );
            let left = Rect::from_min_max(
                Pos2::new(rect.left() + 18.0 * k, lead.bottom() + 8.0 * k),
                Pos2::new(rect.left() + (18.0 + LEFT) * k, foot.top() - 4.0 * k),
            );
            let right = Rect::from_min_max(
                Pos2::new(left.right() + 20.0 * k, left.top()),
                Pos2::new(rect.right() - 18.0 * k, left.bottom()),
            );
            with_brush(ui.painter(), |b| {
                // r39:el-topbar — the presets on the window's base, as Settings' pages.
                let side = Rect::from_min_max(
                    Pos2::new(rect.left(), lead.bottom() + 4.0 * k),
                    Pos2::new(left.right() + 10.0 * k, rect.bottom()),
                );
                super::workspace_settings::side_ground(b, side, &s);
            });
            let mut d = app.export.dialog.clone().unwrap_or_default();
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(left));
            child.add_enabled_ui(!busy, |ui| presets(ui, &mut d));
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(right));
            egui::ScrollArea::vertical()
                .id_salt("cantus-export-body")
                .auto_shrink([false, false])
                .max_height(right.height())
                .show(&mut child, |ui| {
                    ui.set_width(right.width() - 12.0 * k);
                    ui.spacing_mut().item_spacing = Vec2::new(8.0 * k, 6.0 * k);
                    ui.add_enabled_ui(!busy, |ui| {
                        super::export_rows::body(app, ui, &mut d);
                    });
                });
            app.export.dialog = Some(d);
            if footer(app, ui, foot, rect) {
                close = true;
            }
        });
    // Over the veil and the window's own menus, every frame; its lists are sublayers of
    // it (see `pick`), so they stay on top of it.
    ctx.move_to_top(layer());
    // Esc in a tag is the tag's alone (final review): it puts the words back, the dialog
    // stays.
    let escape = !list_open && !typing && ctx.input(|i| i.key_pressed(egui::Key::Escape));
    // Enter exports, as the button does — unless a tag is being typed or a list is open.
    let enter = !list_open
        && !typing
        && !ctx.egui_wants_keyboard_input()
        && ctx.input(|i| i.key_pressed(egui::Key::Enter));
    if enter && !app.export.busy() && app.export.dialog.is_some() {
        app.export.enter_pressed += 1;
        ex::choose_and_start(app);
    } else if (close || escape) && !app.export.busy() {
        ex::close(app);
    }
}

/// The dialog's layer.
fn layer() -> egui::LayerId {
    egui::LayerId::new(egui::Order::Foreground, Id::new("cantus-export"))
}

/// Where the dialog drew its controls this frame, by name: a row's control by its
/// caption key, a segment as `key#i`, the open list's items as `list#i`, the presets as
/// `preset#i`, the footer's buttons as `button.export` / `button.close` / `button.stop`.
/// The tests click through it.
type Geo = Vec<(String, Rect)>;

fn geo_id() -> Id {
    Id::new("cantus-export-geo")
}

/// Where `name` was drawn in the last frame of the dialog.
pub fn geo(ctx: &egui::Context, name: &str) -> Option<Rect> {
    ctx.data(|d| d.get_temp::<Geo>(geo_id()))
        .unwrap_or_default()
        .into_iter()
        .rev()
        .find(|(n, _)| n == name)
        .map(|(_, r)| r)
}

/// Every name drawn in the last frame of the dialog.
pub fn geo_names(ctx: &egui::Context) -> Vec<String> {
    ctx.data(|d| d.get_temp::<Geo>(geo_id()))
        .unwrap_or_default()
        .into_iter()
        .map(|(n, _)| n)
        .collect()
}

pub(super) fn put(ui: &Ui, name: impl Into<String>, r: Rect) {
    let name = name.into();
    ui.ctx()
        .data_mut(|d| d.get_temp_mut_or_default::<Geo>(geo_id()).push((name, r)));
}

/// The presets as cards, and *Custom* lit when the choices match none.
fn presets(ui: &mut Ui, d: &mut ExportSettings) {
    // r51:panels — board 11: the presets as choice cards, each with what it gives; the one
    // for this export marked (Streaming for a mix, Stems for mastering for stems).
    use crate::kit::dialog_parts::{cards_at, Card};
    band_row(ui, "export_audio.band.presets");
    let current = d.preset();
    let recommended = if d.scope == Scope::Stems {
        Preset::MasteringStems
    } else {
        Preset::Streaming
    };
    let mut cards: Vec<Card> = Preset::ALL
        .iter()
        .map(|p| {
            let (name, _) = p.keys();
            Card {
                word: t(name),
                line: t(consequence(*p)),
                recommended: *p == recommended,
                enabled: true,
            }
        })
        .collect();
    cards.push(Card {
        word: t("export_audio.preset.custom"),
        line: t("panels51.export.preset.custom"),
        recommended: false,
        enabled: true,
    });
    let mut sel = current
        .and_then(|c| Preset::ALL.iter().position(|p| *p == c))
        .unwrap_or(Preset::ALL.len());
    let (changed, rects) = cards_at(
        ui,
        Id::new("cantus-export-presets"),
        "",
        &mut sel,
        &cards,
        1,
        true,
    );
    for (p, r) in Preset::ALL.iter().zip(&rects) {
        put(ui, format!("preset#{}", *p as u8), *r);
    }
    if changed {
        if let Some(p) = Preset::ALL.get(sel) {
            *d = p.apply(d);
        }
    }
    // A hint on the hand: the preset's settings in full.
    if let Some(i) = ui
        .ctx()
        .pointer_hover_pos()
        .and_then(|at| rects.iter().position(|r| r.contains(at)))
    {
        if let Some(p) = Preset::ALL.get(i) {
            crate::kit::hint::set_text(
                ui.ctx(),
                &t(p.keys().0),
                &t(p.keys().1),
                Default::default(),
            );
        }
    }
}

/// What a preset gives, in a line.
fn consequence(p: Preset) -> &'static str {
    match p {
        Preset::Streaming => "panels51.export.preset.streaming",
        Preset::Cd => "panels51.export.preset.cd",
        Preset::MasteringStems => "panels51.export.preset.stems",
        Preset::Podcast => "panels51.export.preset.podcast",
    }
}

/// A band naming the rows under it.
pub(super) fn band_row(ui: &mut Ui, key: &str) {
    let s = Style::current();
    ui.add_space(4.0 * s.k);
    let (r, _) = ui.allocate_exact_size(
        Vec2::new(ui.available_width(), s.d(band::BAND)),
        Sense::hover(),
    );
    with_brush(ui.painter(), |b| {
        if s.t.system.recessed() {
            // r39:el-topbar — `dir-a`: a section is its title, 11 SemiBold ink 3, title case.
            let ink = crate::kit::color::ensure_contrast_all(
                s.t.placeholder,
                &[s.t.toolbar, s.t.panel],
                4.5,
            );
            let _ = text::paint(
                b,
                r,
                &Text::key(key, Role::Section, ink).align(Align2::LEFT_BOTTOM),
                s.tk(),
            );
        } else {
            band::section(b, r, &s, State::REST, Src::Key(key), None, false)
        }
    });
}

/// A caption on the left and the row's control to its right; returns the control's
/// response.
pub(super) fn row<R>(ui: &mut Ui, key: &str, add: impl FnOnce(&mut Ui) -> R) -> R {
    let s = Style::current();
    ui.horizontal(|ui| {
        w::row_label(ui, key, CAPTION, 24.0);
        ui.add_space(6.0 * s.k);
        add(ui)
    })
    .inner
}

/// A list of choices opened from a menu field; returns the one clicked.
pub(super) fn pick<T: Copy + PartialEq>(
    field: &Response,
    options: &[(T, String)],
    current: T,
) -> Option<T> {
    let mut chosen = None;
    egui::Popup::menu(field)
        .frame(egui::Frame::NONE)
        .show_fit(|ui| {
            // The list is in the foreground like the dialog, which moves itself to the
            // top every frame: as a sublayer it is drawn — and clicked — just above it.
            ui.ctx().set_sublayer(layer(), ui.layer_id());
            let items: Vec<Item<'_>> = options
                .iter()
                .map(|(v, label)| Item::Action {
                    label: Src::Str(label),
                    check: Check::Radio(*v == current),
                    shortcut: None,
                    submenu: false,
                    enabled: true,
                })
                .collect();
            let width = field.rect.width().max(160.0);
            let (resp, clicks) = crate::kit::widgets::menu_list(ui, &items, width);
            let k = Style::current().d(1.0);
            for i in 0..items.len() {
                put(
                    ui,
                    format!("list#{i}"),
                    crate::kit::menu::row(resp.rect, &items, k, i),
                );
            }
            if let Some(i) = clicks.clicked {
                chosen = Some(options[i].0);
                ui.close();
            }
        });
    chosen
}

/// The footer: the progress (or how the last export ended) and the buttons. Returns
/// whether the dialog should close.
fn footer(app: &mut CantusApp, ui: &mut Ui, rect: Rect, sheet: Rect) -> bool {
    let s = Style::current();
    let k = s.k;
    let status = Rect::from_min_max(rect.min, Pos2::new(rect.right(), rect.top() + 22.0 * k));
    let busy = app.export.busy();
    if let Some((phase, fraction)) = app.export.progress() {
        let time = ui.input(|i| i.time);
        with_brush(ui.painter(), |b| {
            progress(b, status, &s, &t(phase), fraction, time)
        });
    } else if let Some(last) = &app.export.last {
        let (msg, warn) = match last {
            Ok(m) => (m.as_str(), false),
            Err(m) => (m.as_str(), true),
        };
        with_brush(ui.painter(), |b| {
            let _ = text::paint(
                b,
                status,
                &Text::new(
                    msg,
                    Role::Body,
                    if warn { s.t.danger } else { s.t.text_dim },
                )
                .align(Align2::LEFT_CENTER)
                .policy(Policy::Elide(Elide::Middle)),
                s.tk(),
            );
        });
    }
    let mut child = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(Rect::from_min_max(
                Pos2::new(rect.left(), status.bottom() - 10.0 * k),
                rect.max,
            ))
            .layout(egui::Layout::top_down(egui::Align::Min)),
    );
    child.set_clip_rect(sheet.shrink(1.0));
    let mut close = false;
    if busy {
        let p = crate::kit::dialog_parts::footer_with(
            &mut child,
            None,
            None,
            Some(&t("export_audio.stop")),
            true,
        );
        if let Some(r) = p.primary_rect {
            put(&child, "button.stop", r);
        }
        if p.primary {
            ex::stop(app);
        }
    } else {
        let d = app.export.dialog.clone().unwrap_or_default();
        let label = if d.scope == Scope::Stems {
            t("export_audio.export_stems")
        } else {
            t("export_audio.export")
        };
        let close_label = if app.export.last.is_some() {
            t("export_audio.close")
        } else {
            t("export_audio.cancel")
        };
        let p = crate::kit::dialog_parts::footer(&mut child, None, &close_label, &label, true);
        if let Some(r) = p.primary_rect {
            put(&child, "button.export", r);
        }
        if let Some(r) = p.cancel_rect {
            put(&child, "button.close", r);
        }
        if p.primary {
            ex::choose_and_start(app);
        }
        // Esc is the window's to take (a tag being typed keeps it).
        close = p.cancel && !child.input(|i| i.key_pressed(egui::Key::Escape));
    }
    close
}

/// A progress bar in a well: filled to `fraction` in the selection colour with the phase
/// and the percentage over it, or — when the render cannot say how far it is — a lit
/// block gliding along it.
pub(super) fn progress(
    b: &mut crate::kit::Brush,
    r: Rect,
    s: &Style,
    phase: &str,
    fraction: Option<f32>,
    time: f64,
) {
    b.register(
        r,
        "export-progress",
        &[Tok::Well, Tok::Selection, Tok::Text],
        &[],
    );
    if s.t.system.recessed() {
        progress_slate(b, r, s, phase, fraction, time);
        return;
    }
    well::paint(b, r, s, State::REST, None);
    let inner = r.shrink(s.s(2.0));
    let fill = crate::kit::color::with_alpha(s.t.selection, 0.55);
    let label = match fraction {
        Some(f) => {
            let f = f.clamp(0.0, 1.0);
            let w = inner.width() * f;
            b.rrect(
                Rect::from_min_size(inner.min, Vec2::new(w, inner.height())),
                s.r(1.5),
                Fill::Solid(fill),
            );
            format!("{phase}  {:.0} %", f * 100.0)
        }
        None => {
            let span = inner.width() * 0.22;
            let phase_t = (time * 0.6).fract() as f32;
            let x = inner.left() + (inner.width() + span) * phase_t - span;
            let block = Rect::from_min_max(
                Pos2::new(x.max(inner.left()), inner.top()),
                Pos2::new((x + span).min(inner.right()), inner.bottom()),
            );
            if block.width() > 0.0 {
                b.rrect(block, s.r(1.5), Fill::Solid(fill));
            }
            phase.to_string()
        }
    };
    let _ = text::paint(
        b,
        r,
        &Text::new(&label, Role::Value, s.t.text).align(Align2::CENTER_CENTER),
        s.tk(),
    );
}

/// The exporting state as `dir-a` draws it (round 39): the phase in 12 Medium, how far at
/// the right, a 4-px accent bar in its groove under them — or, when the render cannot say
/// how far it is, a lit block gliding along the groove. // r39:el-topbar
fn progress_slate(
    b: &mut crate::kit::Brush,
    r: Rect,
    s: &Style,
    phase: &str,
    fraction: Option<f32>,
    time: f64,
) {
    let k = s.k;
    let words = Rect::from_min_max(r.min, Pos2::new(r.right(), r.center().y + 2.0 * k));
    let groove = Rect::from_min_size(
        Pos2::new(r.left(), r.center().y + 5.0 * k),
        Vec2::new(r.width(), 4.0 * k),
    );
    let groove = b.snap_rect(groove);
    b.rrect(groove, 2.0 * k, Fill::Solid(s.t.well));
    match fraction {
        Some(f) => {
            let f = f.clamp(0.0, 1.0);
            let lit =
                Rect::from_min_size(groove.min, Vec2::new(groove.width() * f, groove.height()));
            b.rrect(lit, 2.0 * k, Fill::Solid(s.t.highlight));
            let pct = format!("{:.0} %", f * 100.0);
            let _ = text::paint(
                b,
                words,
                &Text::new(&pct, Role::Control, s.t.text).align(Align2::RIGHT_CENTER),
                s.tk(),
            );
        }
        None => {
            let span = groove.width() * 0.22;
            let t = (time * 0.6).fract() as f32;
            let x = groove.left() + (groove.width() + span) * t - span;
            let block = Rect::from_min_max(
                Pos2::new(x.max(groove.left()), groove.top()),
                Pos2::new((x + span).min(groove.right()), groove.bottom()),
            );
            if block.width() > 0.0 {
                b.rrect(block, 2.0 * k, Fill::Solid(s.t.highlight));
            }
        }
    }
    let _ = text::paint(
        b,
        Rect::from_min_max(
            words.min,
            Pos2::new(words.right() - 48.0 * k, words.bottom()),
        ),
        &Text::new(phase, Role::Control, s.t.text)
            .align(Align2::LEFT_CENTER)
            .policy(Policy::Elide(Elide::End)),
        s.tk(),
    );
}
