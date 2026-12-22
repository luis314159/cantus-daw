//! One pattern for every dialog (round 51, board 11 «Primero lo que importa», approved
//! 2026-12-21): what matters first.
//!
//! 1. **The title and one sentence** of what will happen ([`lead`]).
//! 2. **The numbers as tiles** ([`tiles`]): the value large, its unit beside it, what it is
//!    under it; a before → after pair carries its unit and meaning under it.
//! 3. **Choices as cards** ([`cards`]): each its word and its consequence in one line, the
//!    chosen one framed in the selection, the recommended one marked.
//! 4. **«Details» folded** ([`details`]): the rest, for whoever wants it.
//! 5. **The footer** ([`footer`]): Esc and the secondary action at the left, Cancel and the
//!    primary at the right.
//!
//! The dialogs that follow it next (Export, Record, Packs, Stems, Audio to MIDI, Modulators,
//! the plug-in scan…) are listed in `docs/round51/window/panels.md`.

use super::color::{mix, with_alpha};
use super::dialog::{self, Kind};
use super::text::{self, Elide, Policy, Role, Text};
use super::{with_brush, Fill, Style, Tok};
use egui::{Align2, Id, Pos2, Rect, Sense, Ui, Vec2};

/// The tokens the pattern's parts paint with (for inspect mode).
pub const TOKENS: &[Tok] = &[
    Tok::PanelRaised,
    Tok::Text,
    Tok::TextDim,
    Tok::Selection,
    Tok::Brand,
    Tok::Placeholder,
    Tok::Menu,
    Tok::Toolbar,
];

/// A tile's height, a card's, at 100 %.
pub const TILE_H: f32 = 60.0;
pub const CARD_H: f32 = 54.0;
/// Between tiles and between cards.
pub const GAP: f32 = 8.0;

/// A tile's ground: the dialog's sheet a step toward the text.
pub fn tile_fill(s: &Style) -> egui::Color32 {
    mix(s.t.menu, s.t.text, if s.t.dark { 0.06 } else { 0.05 })
}

/// The one sentence under the title: what will happen, in the secondary ink, broken at the
/// dialog's width.
pub fn lead(ui: &mut Ui, words: &str) {
    para(ui, words, Style::current().t.text_dim);
}

/// A paragraph in `ink`, broken at the width.
pub fn para(ui: &mut Ui, words: &str, ink: egui::Color32) {
    let s = Style::current();
    let w = ui.available_width().max(s.s(200.0));
    let lines = super::prose::wrap(ui.ctx(), words, Role::Label, s.tk(), w);
    let (r, _) = ui.allocate_exact_size(Vec2::new(w, lines.height()), Sense::hover());
    with_brush(ui.painter(), |b| {
        let _ = super::prose::paint(b, r, &lines, Role::Label, s.tk(), ink, Align2::LEFT_TOP);
    });
}

/// A section's title inside a dialog (never a bar): Section, the text's ink.
pub fn head(ui: &mut Ui, words: &str) {
    let s = Style::current();
    let (r, _) = ui.allocate_exact_size(Vec2::new(ui.available_width(), s.s(20.0)), Sense::hover());
    with_brush(ui.painter(), |b| {
        let _ = text::paint(
            b,
            r,
            &Text::new(words, Role::Section, s.t.text)
                .align(Align2::LEFT_CENTER)
                .policy(Policy::Elide(Elide::End)),
            s.tk(),
        );
    });
}

/// A number that matters.
#[derive(Clone, Debug, PartialEq)]
pub struct Tile {
    /// «8», «179», «−23.7 → −14.0».
    pub value: String,
    /// «strips», «MB», «LUFS».
    pub unit: String,
    /// What it is: «rendered, 31 s each».
    pub what: String,
}

/// The tiles in one row, as wide as the dialog; returns their rects.
pub fn tiles(ui: &mut Ui, items: &[Tile]) -> Vec<Rect> {
    let s = Style::current();
    let k = s.k;
    let w = ui.available_width();
    let n = items.len().max(1) as f32;
    let tw = (w - (n - 1.0) * GAP * k) / n;
    // What each number is wraps rather than being cut; the row is as tall as its tallest.
    let whats: Vec<String> = items
        .iter()
        .map(|it| {
            if it.value.contains('→') && !it.unit.is_empty() {
                format!("{} · {}", it.unit, it.what)
            } else {
                it.what.clone()
            }
        })
        .collect();
    let what_lines: Vec<_> = whats
        .iter()
        .map(|w_| super::prose::wrap(ui.ctx(), w_, Role::Label, s.tk(), (tw - 20.0 * k).max(40.0)))
        .collect();
    let h = what_lines
        .iter()
        .map(|l| 38.0 * k + l.height() + 8.0 * k)
        .fold(TILE_H * k, f32::max);
    let (row, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
    let mut out = Vec::with_capacity(items.len());
    with_brush(ui.painter(), |b| {
        b.register(row, "dialog_tiles", TOKENS, &[]);
        for (i, it) in items.iter().enumerate() {
            let r = b.snap_rect(Rect::from_min_size(
                Pos2::new(row.left() + i as f32 * (tw + GAP * k), row.top()),
                Vec2::new(tw, row.height()),
            ));
            b.rrect(r, s.r(6.0), Fill::Solid(tile_fill(&s)));
            let pair = it.value.contains('→');
            let value = Rect::from_min_size(
                r.min + Vec2::new(12.0 * k, 6.0 * k),
                Vec2::new(tw - 20.0 * k, 28.0 * k),
            );
            let painted = text::paint(
                b,
                value,
                &Text::new(&it.value, Role::Hero, s.t.text)
                    .align(Align2::LEFT_CENTER)
                    .policy(Policy::Elide(Elide::End)),
                s.tk(),
            );
            if !(pair || it.unit.is_empty()) {
                let x = painted.map_or(value.left(), |p| p.rect.right()) + 5.0 * k;
                let ur = Rect::from_min_max(
                    Pos2::new(x, value.top() + 6.0 * k),
                    Pos2::new(r.right() - 8.0 * k, value.bottom()),
                );
                let _ = text::paint(
                    b,
                    ur,
                    &Text::new(&it.unit, Role::Label, s.t.text_dim)
                        .align(Align2::LEFT_CENTER)
                        .policy(Policy::Elide(Elide::End)),
                    s.tk(),
                );
            }
            let under = Rect::from_min_size(
                r.min + Vec2::new(12.0 * k, 38.0 * k),
                Vec2::new(tw - 20.0 * k, what_lines[i].height()),
            );
            let _ = super::prose::paint(
                b,
                under,
                &what_lines[i],
                Role::Label,
                s.tk(),
                s.t.text_dim,
                Align2::LEFT_TOP,
            );
            out.push(r);
        }
    });
    out
}

/// A choice.
#[derive(Clone, Debug, PartialEq)]
pub struct Card {
    pub word: String,
    /// Its consequence, in a line (it wraps when the card is narrow).
    pub line: String,
    pub recommended: bool,
    pub enabled: bool,
}

/// The cards of one choice under their title, two to a row; `sel` the chosen one. Returns
/// whether a click changed it.
pub fn cards(ui: &mut Ui, id: Id, title: &str, sel: &mut usize, items: &[Card]) -> bool {
    cards_in(ui, id, title, sel, items, 2).0
}

/// [`cards`] `per_row` to a row (one, down a narrow column); also where each card was drawn.
/// A `sel` past the last card chooses none.
pub fn cards_in(
    ui: &mut Ui,
    id: Id,
    title: &str,
    sel: &mut usize,
    items: &[Card],
    per_row: usize,
) -> (bool, Vec<Rect>) {
    cards_at(ui, id, title, sel, items, per_row, false)
}

/// [`cards_in`] on a side column's ground (`raised`): a light look lifts each card to the
/// dialog's own face, which reads as a sheet on the grey; a dark one keeps the tile's tint.
pub fn cards_at(
    ui: &mut Ui,
    id: Id,
    title: &str,
    sel: &mut usize,
    items: &[Card],
    per_row: usize,
    raised: bool,
) -> (bool, Vec<Rect>) {
    let s = Style::current();
    let k = s.k;
    let base = if raised && !s.t.dark {
        s.t.menu
    } else {
        tile_fill(&s)
    };
    if !title.is_empty() {
        head(ui, title);
    }
    let w = ui.available_width();
    let per_row = per_row.max(1).min(items.len().max(1));
    let cw = (w - (per_row as f32 - 1.0) * GAP * k) / per_row as f32;
    let rows = items.len().div_ceil(per_row);
    // Each consequence wraps rather than being cut; a row is as tall as its tallest card.
    let line_w = (cw - 38.0 * k).max(40.0);
    let lines: Vec<_> = items
        .iter()
        .map(|c| super::prose::wrap(ui.ctx(), &c.line, Role::Label, s.tk(), line_w))
        .collect();
    let row_h: Vec<f32> = (0..rows)
        .map(|row| {
            (0..per_row)
                .filter_map(|col| lines.get(row * per_row + col))
                .map(|l| 30.0 * k + l.height() + 8.0 * k)
                .fold(CARD_H * k, f32::max)
        })
        .collect();
    let total: f32 = row_h.iter().sum::<f32>() + rows.saturating_sub(1) as f32 * GAP * k;
    let (area, _) = ui.allocate_exact_size(Vec2::new(w, total), Sense::hover());
    let mut changed = false;
    let mut rects = Vec::with_capacity(items.len());
    let rec_word = crate::i18n::t("panels51.dialog.recommended");
    for (i, c) in items.iter().enumerate() {
        let (col, row) = (i % per_row, i / per_row);
        let top: f32 = row_h[..row].iter().sum::<f32>() + row as f32 * GAP * k;
        let r = Rect::from_min_size(
            Pos2::new(area.left() + col as f32 * (cw + GAP * k), area.top() + top),
            Vec2::new(cw, row_h[row]),
        );
        rects.push(r);
        let resp = ui.interact(
            r,
            id.with(i),
            if c.enabled {
                Sense::click()
            } else {
                Sense::hover()
            },
        );
        let resp = crate::views::hint::said_with(resp, || c.word.clone());
        if resp.clicked() && c.enabled && *sel != i {
            *sel = i;
            changed = true;
        }
        let on = *sel == i;
        with_brush(ui.painter(), |b| {
            b.register(r, "dialog_card", TOKENS, &[]);
            let rr = b.snap_rect(r);
            let fill = if resp.hovered() && c.enabled && !on {
                mix(base, s.t.text, 0.05)
            } else {
                base
            };
            b.rrect(rr, s.r(6.0), Fill::Solid(fill));
            if on {
                b.rrect_stroke(rr.shrink(0.75 * k), s.r(6.0), 1.5 * k, s.t.selection);
            }
            let ink = if c.enabled { s.t.text } else { s.t.disabled };
            let dim = if c.enabled {
                s.t.text_dim
            } else {
                s.t.disabled
            };
            let dot = Pos2::new(rr.left() + 16.0 * k, rr.top() + 16.0 * k);
            b.circle_stroke(dot, 6.0 * k, 1.5 * k, if on { s.t.selection } else { dim });
            if on {
                b.circle(dot, 3.0 * k, Fill::Solid(s.t.selection));
            }
            let mut right = rr.right() - 8.0 * k;
            if c.recommended {
                let tt = Text::new(&rec_word, Role::Label, s.t.text).align(Align2::CENTER_CENTER);
                let pw = text::measure(b.ctx(), &tt, s.tk()).x + 12.0 * k;
                let pill = Rect::from_min_size(
                    Pos2::new(right - pw, rr.top() + 7.0 * k),
                    Vec2::new(pw, 16.0 * k),
                );
                b.rrect(pill, 8.0 * k, Fill::Solid(with_alpha(s.t.brand, 0.25)));
                let _ = text::paint(b, pill, &tt, s.tk());
                right = pill.left() - 6.0 * k;
            }
            let word = Rect::from_min_max(
                Pos2::new(rr.left() + 30.0 * k, rr.top() + 6.0 * k),
                Pos2::new(right, rr.top() + 26.0 * k),
            );
            let _ = text::paint(
                b,
                word,
                &Text::new(&c.word, Role::Control, ink)
                    .align(Align2::LEFT_CENTER)
                    .policy(Policy::Elide(Elide::End)),
                s.tk(),
            );
            let at = Rect::from_min_size(
                Pos2::new(rr.left() + 30.0 * k, rr.top() + 27.0 * k),
                Vec2::new(line_w, lines[i].height()),
            );
            let _ =
                super::prose::paint(b, at, &lines[i], Role::Label, s.tk(), dim, Align2::LEFT_TOP);
        });
    }
    (changed, rects)
}

/// «› Details: …» folded; a click opens it and `body` is laid out under it. Returns whether
/// it is open.
pub fn details(ui: &mut Ui, id: Id, summary: &str, body: impl FnOnce(&mut Ui)) -> bool {
    details_at(ui, id, summary, body).0
}

/// [`details`], and where its «› Details» line was drawn (tests and tools click it).
pub fn details_at(ui: &mut Ui, id: Id, summary: &str, body: impl FnOnce(&mut Ui)) -> (bool, Rect) {
    let s = Style::current();
    let k = s.k;
    let open_id = id.with("open");
    let mut open = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(open_id))
        .unwrap_or(false);
    let words = crate::i18n::tf("panels51.dialog.details", &[("what", &summary)]);
    let w = ui.available_width();
    let lines = super::prose::wrap(ui.ctx(), &words, Role::Label, s.tk(), w - 16.0 * k);
    let (r, resp) =
        ui.allocate_exact_size(Vec2::new(w, lines.height().max(18.0 * k)), Sense::click());
    let resp = crate::views::hint::said_with(resp, || words.clone());
    if resp.clicked() {
        open = !open;
        ui.ctx().data_mut(|d| d.insert_temp(open_id, open));
    }
    with_brush(ui.painter(), |b| {
        let ink = if resp.hovered() {
            s.t.text
        } else {
            s.t.text_dim
        };
        let c = Pos2::new(r.left() + 4.0 * k, r.top() + 8.0 * k);
        let h = 3.5 * k;
        let pts = if open {
            [
                Pos2::new(c.x - h, c.y - h * 0.5),
                Pos2::new(c.x, c.y + h * 0.5),
                Pos2::new(c.x + h, c.y - h * 0.5),
            ]
        } else {
            [
                Pos2::new(c.x - h * 0.5, c.y - h),
                Pos2::new(c.x + h * 0.5, c.y),
                Pos2::new(c.x - h * 0.5, c.y + h),
            ]
        };
        b.polyline(&pts, 1.25 * k, ink);
        let tr = Rect::from_min_max(Pos2::new(r.left() + 16.0 * k, r.top()), r.max);
        let _ = super::prose::paint(b, tr, &lines, Role::Label, s.tk(), ink, Align2::LEFT_TOP);
    });
    if open {
        ui.indent(id.with("body"), body);
    }
    (open, r)
}

/// What the footer's buttons did.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Pressed {
    pub primary: bool,
    pub secondary: bool,
    pub cancel: bool,
    /// Where the keys were drawn (tests and tools find them by these).
    pub primary_rect: Option<Rect>,
    pub secondary_rect: Option<Rect>,
    pub cancel_rect: Option<Rect>,
}

/// The footer: «Esc cancels» and the secondary action at the left; Cancel and the primary
/// at the right, in the accent. Esc presses Cancel. In a recessed family the band runs to
/// the dialog's edges under a line.
pub fn footer(
    ui: &mut Ui,
    secondary: Option<&str>,
    cancel: &str,
    primary: &str,
    primary_enabled: bool,
) -> Pressed {
    footer_with(ui, secondary, Some(cancel), Some(primary), primary_enabled)
}

/// [`footer`] with any of its keys left out: no `cancel`, no «Esc cancels» and Esc does
/// nothing (a question that must be answered); no `primary` (a dialog whose action is in its
/// body, ending with Close).
pub fn footer_with(
    ui: &mut Ui,
    secondary: Option<&str>,
    cancel: Option<&str>,
    primary: Option<&str>,
    primary_enabled: bool,
) -> Pressed {
    let s = Style::current();
    let k = s.k;
    let mut out = Pressed::default();
    ui.add_space(s.s(if s.t.system.recessed() { 26.0 } else { 8.0 }));
    let w = ui.available_width();
    let (row, _) = ui.allocate_exact_size(Vec2::new(w, s.s(dialog::HEIGHT)), Sense::hover());
    if s.t.system.recessed() {
        // The band to the sheet's edges (its insets are 20 at the sides, 14 at the foot).
        let full = Rect::from_min_max(
            Pos2::new(row.left() - 20.0, row.top() - s.s(14.0)),
            Pos2::new(row.right() + 20.0, row.bottom() + 14.0),
        );
        // Within the dialog's sheet: a caller in an `Area` clips its footer's ui to it.
        let painter = ui
            .painter()
            .with_clip_rect(full.expand(1.0).intersect(ui.clip_rect()));
        with_brush(&painter, |b| {
            b.rect(
                full.shrink2(Vec2::new(1.0, 0.0)),
                Fill::Solid(mix(s.t.menu, s.t.toolbar, 0.65)),
            );
            b.hline(
                full.left(),
                full.right(),
                b.snap_mid(full.top()),
                b.px(),
                mix(s.t.menu, super::color::opaque(s.t.inner_shadow), 0.4),
            );
        });
    }
    let put = |ui: &mut Ui, r: Rect, words: &str, kind: Kind, enabled: bool| {
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(r));
        dialog::button_ui(&mut child, words, kind, enabled)
    };
    // The right end: the primary, then Cancel before it.
    let mut right = row.right();
    if let Some(p) = primary {
        let pw = dialog::width(ui.ctx(), &s, super::text::Src::Str(p), false, false);
        let pr = Rect::from_min_size(
            Pos2::new(right - pw, row.top()),
            Vec2::new(pw, row.height()),
        );
        out.primary = put(ui, pr, p, Kind::Primary, primary_enabled);
        out.primary_rect = Some(pr);
        right = pr.left() - 10.0 * k;
    }
    if let Some(c) = cancel {
        let cw = dialog::width(ui.ctx(), &s, super::text::Src::Str(c), false, false);
        let cr = Rect::from_min_size(
            Pos2::new(right - cw, row.top()),
            Vec2::new(cw, row.height()),
        );
        out.cancel = put(ui, cr, c, Kind::Secondary, true);
        out.cancel_rect = Some(cr);
        right = cr.left() - 10.0 * k;
    }
    // The left end: Esc cancels (when there is a Cancel), then the secondary action.
    let mut x = row.left();
    if cancel.is_some() {
        let esc = crate::i18n::t("panels51.dialog.esc");
        with_brush(ui.painter(), |b| {
            let at = Pos2::new(x, row.center().y);
            let kw = dialog::keycap(b, at, &s, "Esc");
            let tt = Text::new(&esc, Role::Label, s.t.text_dim).align(Align2::LEFT_CENTER);
            let tw = text::measure(b.ctx(), &tt, s.tk()).x;
            let r = Rect::from_min_size(
                Pos2::new(x + kw + 6.0 * k, row.top()),
                Vec2::new(tw + 2.0, row.height()),
            );
            let _ = text::paint(b, r, &tt, s.tk());
            x = r.right() + 18.0 * k;
        });
    }
    if let Some(sec) = secondary {
        let sw = dialog::width(ui.ctx(), &s, super::text::Src::Str(sec), false, false);
        // Beside Esc where it fits, else in Esc's place.
        let at = if x + sw < right { x } else { row.left() };
        let r = Rect::from_min_size(Pos2::new(at, row.top()), Vec2::new(sw, row.height()));
        out.secondary = put(ui, r, sec, Kind::Quiet, true);
        out.secondary_rect = Some(r);
    }
    if cancel.is_some() && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        out.cancel = true;
    }
    out
}
