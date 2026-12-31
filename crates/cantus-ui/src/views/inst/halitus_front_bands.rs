//! The foot of Halitus's face (a child of `views::inst::halitus::front`): the macros, the
//! modulation's sources and the keyboard, in the face's petrol — the shell's own data,
//! gestures and menus. A band's name folds it to its name and opens it again; the key that
//! sounds is lit from the engine's report, and a brass line lies over the keys the instrument
//! reaches, the others dimmed.

use super::parts::{self, card, id, mono, sans, tw, Board, Cx};
use super::{Face, Hits, Now};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::color::mix;
use crate::kit::hint::{self, Caps};
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Fill, State};
use crate::views::hint::said_with;
use crate::views::inst::frame::{self, KEYBOARD_RANGE};
use crate::views::inst::Popup;
use cantus_core::inst::modulation::{self as md, MACRO_KEYS};
use egui::{pos2, vec2, Align2, Rect, Sense};

/// An open band's height, a folded one's, and the folded one's width beside an open one.
const OPEN: f32 = 96.0;
const FOLDED: f32 = 28.0;
const FOLDED_W: f32 = 118.0;
/// The keyboard's height, and the macros to a page.
pub(super) const KEYS: f32 = 57.0;
const PAGE: usize = 4;

/// The bands' row, board points high, by which are open.
pub(super) fn height(macros: bool, mods: bool) -> f32 {
    if macros || mods {
        OPEN
    } else {
        FOLDED
    }
}

/// The macros' and the modulation's cards from `x` along `w` at `y`: the board's 404 and 161;
/// one folded, the other takes what it leaves.
fn rects(macros: bool, mods: bool, (x, y, w): (f32, f32, f32)) -> (Board, Board) {
    let h = height(macros, mods);
    let first = if macros == mods {
        w - 6.0 - 161.0
    } else if macros {
        w - 6.0 - FOLDED_W
    } else {
        FOLDED_W
    };
    ((x, y, first, h), (x + first + 6.0, y, w - 6.0 - first, h))
}

/// The two bands from `x` along `w` at `y`.
pub(super) fn row(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    face: &mut Face,
    place: (f32, f32, f32),
) {
    let (macros_open, mods_open) = (!app.inst.macros_closed, !app.inst.mods_closed);
    let (a, z) = rects(macros_open, mods_open, place);
    if name(app, ui, c, &mut face.hits, a, "macros", macros_open) {
        app.inst.macros_closed = macros_open;
    }
    if macros_open {
        macros(app, ui, c, face, a);
    }
    if name(app, ui, c, &mut face.hits, z, "mods", mods_open) {
        app.inst.mods_closed = mods_open;
    }
    if mods_open {
        mods(ui, c, &mut face.hits, z);
    }
}

/// A band's card, its name and its menu (what the editor shows and the face it wears): a click
/// on the name folds or opens it. Whether it was clicked.
fn name(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    (x, y, w, h): Board,
    which: &'static str,
    open: bool,
) -> bool {
    let (word, tip) = if which == "macros" {
        ("shell.macros", "ux.hint.fold_macros")
    } else {
        ("shell.modulation", "ux.hint.fold_mods")
    };
    with_brush(ui.painter(), |b| {
        card(b, c, (x, y, w, h), &t(word));
    });
    let turns = open && which == "macros" && frame::macros_shown(c.spec).len() > PAGE;
    let end = if turns { 78.0 } else { 38.0 };
    let bar = if open {
        c.m.r(x, y, w - end, 26.0)
    } else {
        c.m.r(x, y, w, h.min(FOLDED))
    };
    let resp = ui.interact(bar, id(c.track, ("band", which)), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, t(word)));
    let resp = said_with(resp, || t(tip));
    if resp.has_focus() {
        with_brush(ui.painter(), |b| focus_ring(b, bar, 5.0 * c.m.k, c.s));
    }
    hits.note(format!("band.{which}"), bar);
    if open {
        menu(app, ui, c, hits, (x + w - 31.0, y + 6.0), which);
    }
    resp.clicked()
}

/// A click target with its name and tip on the help line.
pub(super) fn press(
    ui: &mut egui::Ui,
    id: egui::Id,
    r: Rect,
    name: &str,
    tip: &str,
) -> egui::Response {
    let resp = ui.interact(r, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, tip, Caps::NONE);
    }
    resp
}

/// The band's three dots at the end of its name's line: the editor's own menu.
fn menu(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    (x, y): (f32, f32),
    which: &'static str,
) {
    let r = c.m.r(x, y, 24.0, 16.0);
    let words = (t("face.arcus.menu"), t("face.arcus.menu_tip"));
    let resp = press(ui, id(c.track, ("menu", which)), r, &words.0, &words.1);
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        let ink = if st.hovered { c.p.accent } else { c.p.text };
        for i in 0..3 {
            let dot = c.m.p(x + 7.0 + 5.0 * i as f32, y + 8.0);
            b.circle(dot, 1.7 * c.m.k, Fill::Solid(ink));
        }
        if st.focused {
            focus_ring(b, r, 3.0 * c.m.k, c.s);
        }
    });
    if resp.clicked() {
        app.inst.popup = Popup::More;
        app.inst.popup_from = Some(r);
    }
    hits.note(format!("menu.{which}"), r);
}

/// ‹ › before the menu, when an instrument keeps more macros than a page holds.
fn turn(ui: &mut egui::Ui, c: &Cx<'_>, face: &mut Face, (x, y): (f32, f32), pages: usize) {
    let tip = tf(
        "face.arcus.macro_page",
        &[("n", &(face.macro_page + 1)), ("of", &pages)],
    );
    for (j, word) in ["\u{2039}", "\u{203a}"].into_iter().enumerate() {
        let r = c.m.r(x + 18.0 * j as f32, y, 16.0, 18.0);
        let resp = press(ui, id(c.track, ("page", j)), r, &t("shell.macros"), &tip);
        let st = State::of(&resp, false);
        with_brush(ui.painter(), |b| {
            let ink = if st.hovered { c.p.title } else { c.p.dim };
            let words = sans(15.0, ink, true);
            words.put_in(b, c.s, c.m.tk, r, egui::Align::Center, Src::Str(word));
            if st.focused {
                focus_ring(b, r, 3.0 * c.m.k, c.s);
            }
        });
        if resp.clicked() {
            let by = if j == 0 { pages - 1 } else { 1 };
            face.macro_page = (face.macro_page + by) % pages;
        }
        face.hits.note(format!("macro_page.{j}"), r);
    }
}

/// From a macro's column: its knob's middle at 26, its name after it, clear of the next one's
/// ring (which starts 5 into its own column).
const KNOB: f32 = 26.0;
const NAME: f32 = KNOB + parts::MACRO_NAME;
const AFTER: f32 = 2.5;

/// The macros' columns along `room`: even ones, as the board, while every name fits, else
/// shared out by what each needs.
fn columns(names: &[f32], room: f32) -> Vec<f32> {
    let even = room / PAGE as f32;
    // A name's place is never narrower than its value under it («100 %»).
    let need: Vec<f32> = names.iter().map(|w| NAME + w.max(35.0) + AFTER).collect();
    if need.iter().all(|n| *n <= even) {
        return vec![even; names.len()];
    }
    let total: f32 = need.iter().sum();
    if total <= room {
        let more = (room - total) / names.len() as f32;
        need.iter().map(|n| n + more).collect()
    } else {
        need.iter().map(|n| n * room / total).collect()
    }
}

/// The macros, four to a page: the face's knob, the macro's own name — it is the source,
/// dragged onto a number the macro moves it — and its value.
fn macros(app: &mut CantusApp, ui: &mut egui::Ui, c: &Cx<'_>, face: &mut Face, r: Board) {
    let (x, y, w, h) = r;
    let ctx = ui.ctx().clone();
    let shown = frame::macros_shown(c.spec);
    let names = frame::macro_names(c.spec, &shown);
    let pages = shown.len().div_ceil(PAGE).max(1);
    face.macro_page = face.macro_page.min(pages - 1);
    if pages > 1 {
        turn(ui, c, face, (x + w - 71.0, y + 5.0), pages);
    }
    let words = sans(11.5, c.p.text, false);
    let page: Vec<(usize, &str, f32)> = shown
        .iter()
        .zip(&names)
        .skip(face.macro_page * PAGE)
        .take(PAGE)
        .map(|(m, n)| (*m, n.as_str(), tw(&ctx, c, &words, n)))
        .collect();
    let wide: Vec<f32> = page.iter().map(|(_, _, w)| *w).collect();
    let steps = columns(&wide, w - 16.0);
    let mut left = x + 8.0;
    for ((m, said, long), step) in page.into_iter().zip(steps) {
        let key: &'static str = MACRO_KEYS[m];
        let (nx, cy) = (left + NAME, y + h - 32.0);
        let room = step - NAME - AFTER;
        with_brush(ui.painter(), |b| {
            let at = (nx, cy - 5.0);
            let wide = long.min(room) + 2.0;
            words.put(b, c.s, c.m, at, wide, Align2::LEFT_CENTER, Src::Str(said));
        });
        parts::macro_knob(app, ui, c, &mut face.hits, (key, said), (left + KNOB, cy));
        // After the knob's cell, so it lies over it: the name is dragged, not turned.
        let label =
            c.m.r(nx - 2.0, cy - 17.0, long.min(room).max(24.0) + 4.0, 15.0);
        frame::drag_source(ui, label, key);
        face.hits.note(format!("src.{key}"), label);
        left += step;
    }
}

/// The sources an instrument of this kind has besides its macros, a chip each: dragged onto
/// a number, it moves it. In one row while the words fit, else in two (the board's).
fn mods(ui: &mut egui::Ui, c: &Cx<'_>, hits: &mut Hits, (x, y, w, _): Board) {
    const GAP: f32 = 6.0;
    let ctx = ui.ctx().clone();
    let word = sans(11.0, c.p.text, true);
    let figure = mono(11.0, c.p.dim);
    let chips: Vec<(&'static str, String, usize, f32)> = c
        .spec
        .kind
        .sources()
        .iter()
        .filter(|tag| !tag.starts_with("macro") && md::source(tag).is_some())
        .map(|tag| {
            let count = md::connections(c.spec).filter(|k| k.src == *tag).count();
            let said = frame::source_label(tag);
            let need = tw(&ctx, c, &word, &said) + if count > 0 { 27.0 } else { 17.0 };
            (*tag, said, count, need)
        })
        .collect();
    let n = chips.len().max(1);
    let room = w - 20.0;
    let need: f32 = chips.iter().map(|q| q.3 + GAP).sum::<f32>() - GAP;
    // Two rows: as many over as the board's three of five, the rest under.
    let (across, two) = if need <= room {
        (n, false)
    } else {
        (n.div_ceil(2), true)
    };
    for (row, line) in chips.chunks(across).enumerate() {
        let share = (room - GAP * (line.len() - 1) as f32) / line.len() as f32;
        // Even ones while each word fits its share, else by what each needs.
        let even = line.iter().all(|q| q.3 <= share);
        let total: f32 = line.iter().map(|q| q.3).sum();
        let free = room - GAP * (line.len() - 1) as f32;
        let mut cx = x + 10.0;
        for (tag, said, count, need) in line {
            let wide = if even { share } else { need * free / total };
            let (cy, h) = if two {
                (y + 30.0 + 31.0 * row as f32, 25.0)
            } else {
                (y + 44.0, 25.0)
            };
            let chip = c.m.r(cx, cy, wide, h);
            let hot = ui.rect_contains_pointer(chip);
            with_brush(ui.painter(), |b| {
                let (p, k) = (c.p, c.m.k);
                let ground = if hot {
                    mix(p.well, p.accent, 0.18)
                } else {
                    p.well
                };
                b.rrect(chip, 4.0 * k, Fill::Solid(ground));
                b.rrect_stroke(chip, 4.0 * k, k, p.well_edge);
                let bar = c.m.r(cx + 5.0, cy + 6.0, 2.5, h - 12.0);
                b.rrect(bar, k, Fill::Solid(p.src_ctl));
                let (at, base) = (cx + 0.5 * wide, cy + 16.5);
                if *count > 0 {
                    parts::put(b, c, word, (at - 2.0, base), Align2::CENTER_CENTER, said);
                    let figures = (*count).min(9).to_string();
                    let at = (cx + wide - 4.0, base);
                    parts::put(b, c, figure, at, Align2::RIGHT_CENTER, &figures);
                } else {
                    parts::put(b, c, word, (at + 3.0, base), Align2::CENTER_CENTER, said);
                }
            });
            frame::drag_source(ui, chip, tag);
            hits.note(format!("src.{tag}"), chip);
            cx += wide + GAP;
        }
    }
}

/// Whether `n` is a black key.
fn black(n: u8) -> bool {
    matches!(n % 12, 1 | 3 | 6 | 8 | 10)
}

/// The keyboard along `w` at `y`, C2 … C7 as the shell's: a click plays (lower on a key is
/// louder), a drag plays a run; lit, the keys the hand holds and the one that sounds; over
/// them the instrument's range. The note the hand asks for now.
pub(super) fn keyboard(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    (y, w): (f32, f32),
    now: &Now,
) -> Option<(u8, u8)> {
    let (p, k) = (c.p, c.m.k);
    let (lo, hi) = KEYBOARD_RANGE;
    let keys = c.m.r(12.0, y + 7.0, w - 8.0, KEYS - 11.0);
    let held = &app.inst.held;
    let lit = |n: u8| held.contains(&n) || now.key == Some(n);
    let (first, last) = super::super::range(now.inst);
    let reach = |n: u8| (first..=last).contains(&n);
    let whites = (lo..=hi).filter(|n| !black(*n)).count().max(1);
    let wk = keys.width() / whites as f32;
    // The box of key `n` (a black one's reaches over its neighbours).
    let place = |n: u8| {
        let before = (lo..n).filter(|n| !black(*n)).count() as f32;
        let x = keys.left() + wk * before;
        if black(n) {
            let size = vec2(wk * 0.6, keys.height() * 0.6);
            Rect::from_min_size(pos2(x - wk * 0.3, keys.top()), size)
        } else {
            let size = vec2(wk - k, keys.height());
            Rect::from_min_size(pos2(x + 0.5 * k, keys.top()), size)
        }
    };
    let line = Rect::from_min_max(
        pos2(place(first.max(lo)).left(), c.m.p(0.0, y + 3.0).y),
        pos2(place(last.min(hi)).right(), c.m.p(0.0, y + 5.0).y),
    );
    with_brush(ui.painter(), |b| {
        let bed = c.m.r(8.0, y, w, KEYS);
        b.rrect(bed, 5.0 * k, Fill::Solid(p.chrome));
        b.rrect_stroke(bed, 5.0 * k, k, p.edge);
        for n in (lo..=hi).filter(|n| !black(*n)) {
            let ink = if lit(n) {
                if p.light {
                    p.key_lit
                } else {
                    p.ice
                }
            } else if reach(n) {
                p.key_w
            } else {
                mix(p.key_w, p.chrome, 0.55)
            };
            b.rrect(place(n), 2.0 * k, Fill::Solid(ink));
        }
        for n in (lo..=hi).filter(|n| black(*n)) {
            let ink = if lit(n) {
                p.key_lit_b
            } else if reach(n) {
                p.key_b
            } else {
                mix(p.key_b, p.chrome, 0.5)
            };
            b.rrect(place(n), 1.5 * k, Fill::Solid(ink));
        }
        // (Paper's brass is too pale over its light bed: 2.7:1.)
        let brass = if p.light { p.accent } else { p.trim };
        b.rrect(line, k, Fill::Solid(brass));
    });
    hits.note("keys", keys);
    hits.note("range", line);
    if let Some(n) = now.key {
        hits.read("keys.sounding", n.to_string());
    }
    crate::views::device_chrome::publish(
        ui.ctx(),
        crate::views::device_chrome::Spot::InstKeys(c.track),
        keys,
    );
    let resp = ui.interact(keys, id(c.track, "keys"), Sense::click_and_drag());
    let resp = said_with(resp, || t("ux.hint.keyboard"));
    if !resp.is_pointer_button_down_on() {
        return None;
    }
    let q = resp.interact_pointer_pos()?;
    let low = ((q.y - keys.top()) / keys.height()).clamp(0.0, 1.0);
    let velocity = (40.0 + 87.0 * low).round() as u8;
    frame::key_at(keys, q).map(|n| (n, velocity))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The board's split and its even columns; a folded band leaves its room to the other.
    #[test]
    fn the_bands_share_the_board_s_row() {
        let (a, z) = rects(true, true, (461.0, 492.0, 571.0));
        assert_eq!(a, (461.0, 492.0, 404.0, 96.0));
        assert_eq!(z, (871.0, 492.0, 161.0, 96.0));
        for (macros, mods) in [(true, false), (false, true), (false, false)] {
            let (a, z) = rects(macros, mods, (461.0, 492.0, 571.0));
            assert_eq!(a.0 + a.2 + 6.0, z.0);
            assert!((z.0 + z.2 - 1032.0).abs() < 0.01, "{z:?}");
            assert_eq!(a.3, height(macros, mods));
        }
        assert_eq!(columns(&[34.0, 30.0, 20.0, 34.0], 388.0), vec![97.0; 4]);
        let wide = columns(&[80.0, 30.0, 20.0, 34.0], 388.0);
        assert!(
            wide[0] > 125.0 && wide.iter().all(|w| *w > 80.0),
            "{wide:?}"
        );
        assert!(wide.iter().sum::<f32>() <= 388.1);
    }
}
