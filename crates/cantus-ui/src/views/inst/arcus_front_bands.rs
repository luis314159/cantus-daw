//! The foot of Arcus's face (a child of `views::inst::arcus::front`): the macros, the
//! modulation's sources and the keyboard, in the face's maple and lettering — the shell's
//! own data, gestures and menus. A band's name folds it to its name and opens it again; the
//! key that sounds is lit from the engine's report, the ones the hand holds with it.

use super::draw::Now;
use super::parts::{self, heading, id, mono, sans, tw, wood, Cx};
use super::{Face, Hits};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::color::mix;
use crate::kit::hint::{self, Caps};
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State};
use crate::views::hint::said_with;
use crate::views::inst::frame::{self, KEYBOARD_RANGE};
use crate::views::inst::Popup;
use cantus_core::inst::modulation::{self as md, MACRO_KEYS};
use egui::{pos2, vec2, Align2, Rect, Sense};

type Board = (f32, f32, f32, f32);

/// An open band's height, a folded one's, and the folded one's width beside an open one.
const OPEN: f32 = 86.0;
const FOLDED: f32 = 26.0;
const FOLDED_W: f32 = 170.0;
/// The keyboard's height, and the macros to a page.
pub(super) const KEYS: f32 = 54.0;
const PAGE: usize = 4;

/// The bands' row, board points high, by which are open.
pub(super) fn height(macros: bool, mods: bool) -> f32 {
    if macros || mods {
        OPEN
    } else {
        FOLDED
    }
}

/// The macros' and the modulation's plates along `w` at `y`: the board's 686 and 332, a
/// wider window shared by them; one folded, the other takes what it leaves.
fn rects(macros: bool, mods: bool, y: f32, w: f32) -> (Board, Board) {
    let h = height(macros, mods);
    let first = if macros == mods {
        686.0 + (w - 1024.0) * 0.67
    } else if macros {
        w - 6.0 - FOLDED_W
    } else {
        FOLDED_W
    };
    ((8.0, y, first, h), (14.0 + first, y, w - 6.0 - first, h))
}

/// The two bands along `w` at `y`.
pub(super) fn row(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    face: &mut Face,
    (y, w): (f32, f32),
) {
    let (macros_open, mods_open) = (!app.inst.macros_closed, !app.inst.mods_closed);
    let (a, z) = rects(macros_open, mods_open, y, w);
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

/// A band's plate, its name and its menu (what the editor shows and the face it wears): a
/// click on the name folds or opens it. Whether it was clicked.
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
    // The rule stops short of the menu's three dots (and of the pages' arrows).
    let end = if open { 46.0 } else { 24.0 };
    let turns = open && which == "macros" && frame::macros_shown(c.spec).len() > PAGE;
    let end = if turns { end + 40.0 } else { end };
    with_brush(ui.painter(), |b| {
        wood(b, c, (x, y, w, h), h);
        heading(b, c, (x + 12.0, y + 18.0, w - end), &t(word), "");
    });
    let bar = if open {
        c.m.r(x, y, w - end, 25.0)
    } else {
        c.m.r(x, y, w, h)
    };
    let resp = ui.interact(bar, id(c.track, ("band", which)), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, t(word)));
    let resp = said_with(resp, || t(tip));
    if resp.has_focus() {
        with_brush(ui.painter(), |b| focus_ring(b, bar, 5.0 * c.m.k, c.s));
    }
    hits.note(format!("band.{which}"), bar);
    if open {
        menu(app, ui, c, hits, (x + w - 32.0, y + 6.0), which);
    }
    resp.clicked()
}

/// A click target with its name and tip on the help line.
fn press(ui: &mut egui::Ui, id: egui::Id, r: Rect, name: &str, tip: &str) -> egui::Response {
    let resp = ui.interact(r, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, tip, Caps::NONE);
    }
    resp
}

/// The band's three dots at the end of its rule: the editor's own menu.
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
        let ink = if st.hovered { c.p.acc } else { c.p.label };
        for i in 0..3 {
            let dot = c.m.p(x + 6.0 + 6.0 * i as f32, y + 8.0);
            b.circle(dot, 1.9 * c.m.k, Fill::Solid(ink));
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
            let ink = if st.hovered { c.p.ink } else { c.p.dim };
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

/// From a macro's column: its knob's middle at 25, its name from 60, 10 clear after it.
const KNOB: f32 = 25.0;
const NAME: f32 = KNOB + parts::MACRO_NAME;
const AFTER: f32 = 10.0;

/// The macros' columns along `room`: even ones, as the board, while every name fits, else
/// shared out by what each needs.
fn columns(names: &[f32], room: f32) -> Vec<f32> {
    let even = room / PAGE as f32;
    // A name's place is never narrower than its value under it («100 %»).
    let need: Vec<f32> = names.iter().map(|w| NAME + w.max(37.0) + AFTER).collect();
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
    let (x, y, w, _) = r;
    let ctx = ui.ctx().clone();
    let shown = frame::macros_shown(c.spec);
    let names = frame::macro_names(c.spec, &shown);
    let pages = shown.len().div_ceil(PAGE).max(1);
    face.macro_page = face.macro_page.min(pages - 1);
    if pages > 1 {
        turn(ui, c, face, (x + w - 70.0, y + 5.0), pages);
    }
    let words = sans(11.5, c.p.label, true).caps(11.5 * 0.04);
    let page: Vec<(usize, &str, f32)> = shown
        .iter()
        .zip(&names)
        .skip(face.macro_page * PAGE)
        .take(PAGE)
        .map(|(m, n)| (*m, n.as_str(), tw(&ctx, c, &words, n)))
        .collect();
    let wide: Vec<f32> = page.iter().map(|(_, _, w)| *w).collect();
    let steps = columns(&wide, w - 26.0);
    let mut left = x + 18.0;
    for ((m, said, long), step) in page.into_iter().zip(steps) {
        let key: &'static str = MACRO_KEYS[m];
        let (nx, cy) = (left + NAME, y + 54.0);
        let room = step - NAME - AFTER;
        with_brush(ui.painter(), |b| {
            let at = (nx, cy - 3.0);
            let wide = long.min(room) + 2.0;
            words.put(b, c.s, c.m, at, wide, Align2::LEFT_CENTER, Src::Str(said));
        });
        parts::macro_knob(app, ui, c, &mut face.hits, (key, said), (left + KNOB, cy));
        // After the knob's cell, so it lies over it: the name is dragged, not turned.
        let label =
            c.m.r(nx - 2.0, cy - 15.0, long.min(room).max(24.0) + 4.0, 15.0);
        frame::drag_source(ui, label, key);
        face.hits.note(format!("src.{key}"), label);
        left += step;
    }
}

/// The sources an instrument of this kind has besides its macros, a chip each: dragged onto
/// a number, it moves it. In one row as the board while the words fit, else in two.
fn mods(ui: &mut egui::Ui, c: &Cx<'_>, hits: &mut Hits, (x, y, w, _): Board) {
    let ctx = ui.ctx().clone();
    let word = sans(11.5, c.p.ink, true);
    let figure = mono(11.0, c.p.dim);
    let chips: Vec<(&'static str, String, usize)> = c
        .spec
        .kind
        .sources()
        .iter()
        .filter(|tag| !tag.starts_with("macro") && md::source(tag).is_some())
        .map(|tag| {
            let count = md::connections(c.spec).filter(|k| k.src == *tag).count();
            (*tag, frame::source_label(tag), count)
        })
        .collect();
    let need = chips.iter().fold(0f32, |most, (_, said, count)| {
        let more = if *count > 0 { 12.0 } else { 0.0 };
        most.max(tw(&ctx, c, &word, said) + 15.0 + more)
    });
    let n = chips.len().max(1);
    let step = (w - 24.0) / n as f32;
    let two = need > step - 6.0;
    let (across, step) = if two {
        let a = n.div_ceil(2);
        (a, (w - 24.0) / a as f32)
    } else {
        (n, step)
    };
    for (i, (tag, said, count)) in chips.into_iter().enumerate() {
        let cx = x + 12.0 + (i % across) as f32 * step;
        let (cy, h) = if two {
            (y + 30.0 + 26.0 * (i / across) as f32, 22.0)
        } else {
            (y + 42.0, 24.0)
        };
        let r = (cx, cy, step - 6.0, h);
        let chip = c.m.r(r.0, r.1, r.2, r.3);
        let hot = ui.rect_contains_pointer(chip);
        with_brush(ui.painter(), |b| {
            ground(b, c, r, tag, hot);
            let at = (cx + 11.0, cy + h * 0.5 + 4.2);
            parts::put(b, c, word, at, Align2::LEFT_CENTER, &said);
            if count > 0 {
                let at = (cx + r.2 - 5.0, at.1);
                let n = count.min(9).to_string();
                parts::put(b, c, figure, at, Align2::RIGHT_CENTER, &n);
            }
        });
        frame::drag_source(ui, chip, tag);
        hits.note(format!("src.{tag}"), chip);
    }
}

/// A source's chip under its word: its ground, and its family's colour down its side.
fn ground(b: &mut Brush, c: &Cx<'_>, (x, y, w, h): Board, tag: &str, hot: bool) {
    let (p, k) = (c.p, c.m.k);
    let r = c.m.r(x, y, w, h);
    let base = if p.light {
        mix(p.plate, p.white, 0.5)
    } else {
        mix(p.plate, p.black, 0.25)
    };
    let base = if hot { mix(base, p.acc, 0.15) } else { base };
    b.rrect(r, 3.0 * k, Fill::Solid(base));
    b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.edge);
    let bar = c.m.r(x + 4.0, y + 4.0, 2.6, h - 8.0);
    b.rrect(bar, k, Fill::Solid(frame::source_color(tag)));
}

/// The keyboard along `w` at `y`, C2 … C7 as the shell's: a click plays (lower on a key is
/// louder), a drag plays a run; lit, the keys the hand holds and the one that sounds.
pub(super) fn keyboard(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    face: &mut Face,
    (y, w): (f32, f32),
    now: &Now,
) {
    let (p, k) = (c.p, c.m.k);
    let (lo, hi) = KEYBOARD_RANGE;
    let keys = c.m.r(12.0, y + 4.0, w - 8.0, KEYS - 6.0);
    let sounding = now.live.then(|| now.key.round().clamp(0.0, 127.0) as u8);
    let held = &app.inst.held;
    let lit = |n: u8| held.contains(&n) || sounding == Some(n);
    let black = |n: u8| matches!(n % 12, 1 | 3 | 6 | 8 | 10);
    let whites = (lo..=hi).filter(|n| !black(*n)).count().max(1);
    let wk = keys.width() / whites as f32;
    with_brush(ui.painter(), |b| {
        let bed = if p.light {
            p.case_hi
        } else {
            mix(p.plate, p.black, 0.35)
        };
        b.rrect(c.m.r(8.0, y, w, KEYS), 5.0 * k, Fill::Solid(bed));
        let mut x = keys.left();
        for n in (lo..=hi).filter(|n| !black(*n)) {
            let min = pos2(x + 0.5 * k, keys.top());
            let key = Rect::from_min_size(min, vec2(wk - k, keys.height()));
            let fill = if lit(n) {
                Fill::V(mix(p.acc, p.white, 0.35), p.acc)
            } else {
                Fill::V(p.key_w, mix(p.key_w, p.black, 0.08))
            };
            b.rrect(key, 2.0 * k, fill);
            x += wk;
        }
        let mut x = keys.left();
        for n in lo..=hi {
            if !black(n) {
                x += wk;
                continue;
            }
            let min = pos2(x - wk * 0.3, keys.top());
            let key = Rect::from_min_size(min, vec2(wk * 0.6, keys.height() * 0.6));
            let fill = if lit(n) {
                Fill::V(p.acc, mix(p.acc, p.black, 0.35))
            } else {
                Fill::V(mix(p.key_b, p.white, 0.2), p.key_b)
            };
            b.rrect(key, 1.5 * k, fill);
        }
    });
    face.hits.note("keys", keys);
    if let Some(n) = sounding {
        face.hits.read("keys.sounding", n.to_string());
    }
    crate::views::device_chrome::publish(
        ui.ctx(),
        crate::views::device_chrome::Spot::InstKeys(c.track),
        keys,
    );
    let resp = ui.interact(keys, id(c.track, "keys"), Sense::click_and_drag());
    let resp = said_with(resp, || t("ux.hint.keyboard"));
    let pointer = resp.interact_pointer_pos();
    let down = resp.is_pointer_button_down_on();
    let under = pointer.and_then(|q| frame::key_at(keys, q));
    let playing = app.inst.held.first().copied();
    if down && under != playing {
        if let Some(n) = playing {
            app.engine.note_off(c.track, n);
            app.inst.held.clear();
        }
        if let (Some(n), Some(q)) = (under, pointer) {
            let low = ((q.y - keys.top()) / keys.height()).clamp(0.0, 1.0);
            let velocity = (40.0 + 87.0 * low).round() as u8;
            app.engine.note_on(c.track, n, velocity);
            app.inst.held.push(n);
        }
    } else if !down {
        for n in std::mem::take(&mut app.inst.held) {
            app.engine.note_off(c.track, n);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The board's split and its even columns; a folded band leaves its room to the other.
    #[test]
    fn the_bands_share_the_board_s_row() {
        let (a, z) = rects(true, true, 502.0, 1024.0);
        assert_eq!(a, (8.0, 502.0, 686.0, 86.0));
        assert_eq!(z, (700.0, 502.0, 332.0, 86.0));
        for (macros, mods) in [(true, false), (false, true), (false, false)] {
            let (a, z) = rects(macros, mods, 502.0, 1200.0);
            assert_eq!(a.0 + a.2 + 6.0, z.0);
            assert!((z.0 + z.2 - 1208.0).abs() < 0.01, "{z:?}");
            assert_eq!(a.3, height(macros, mods));
        }
        assert_eq!(columns(&[70.0, 60.0, 30.0, 50.0], 660.0), vec![165.0; 4]);
        let wide = columns(&[140.0, 40.0, 30.0, 50.0], 660.0);
        assert!(wide[0] >= 208.0 && wide.iter().sum::<f32>() <= 660.1);
        let full = columns(&[150.0; 4], 660.0);
        assert!((full.iter().sum::<f32>() - 660.0).abs() < 0.1, "{full:?}");
    }
}
