//! The console's foot (`organ_console`): the macros as four numbered dials to a page, the
//! modulation sources as chips to drag onto a number, and the keyboard — the shell's own
//! data, gestures and menus, on the instrument's walnut.

use super::{caps, deep, mono, parts, sans, Face, Hits, Kit};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::color::mix;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State};
use crate::views::inst::frame::{self, KEYBOARD_RANGE};
use crate::views::inst::Popup;
use cantus_core::inst::modulation::{self as md, MACRO_KEYS};
use egui::{pos2, vec2, Align2, Rect, Sense};

type Board = (f32, f32, f32, f32);

/// A band's height, the macros' centres under its top.
const H: f32 = 88.0;
const DIAL_Y: f32 = 46.0;
/// A source's chip.
const CHIP_H: f32 = 26.0;
/// The macros to a page.
const PAGE: usize = 4;

/// Where the macros' and the modulation's cards stand on the board; one folded, the other
/// takes the row.
pub(super) fn rects(macros: bool, mods: bool, y: f32) -> (Option<Board>, Option<Board>) {
    match (macros, mods) {
        (true, true) => (Some((10.0, y, 590.0, H)), Some((608.0, y, 422.0, H))),
        (true, false) => (Some((10.0, y, 1020.0, H)), None),
        (false, true) => (None, Some((10.0, y, 1020.0, H))),
        (false, false) => (None, None),
    }
}

pub(super) fn macros_and_mods(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Kit<'_>,
    face: &mut Face,
    y: f32,
) {
    let (a, z) = rects(!app.inst.macros_closed, !app.inst.mods_closed, y);
    if let Some(r) = a {
        macros(app, ui, c, face, r);
    }
    if let Some(r) = z {
        mods(app, ui, c, &mut face.hits, r);
    }
}

/// A band's name; how wide it is.
fn name(ui: &egui::Ui, c: &Kit<'_>, (x, y): (f32, f32), key: &'static str) -> f32 {
    with_brush(ui.painter(), |b| {
        let words = caps(12.0, c.p.label, 0.12);
        let at = (x + 12.0, y + 22.0);
        c.put(b, words, at, Align2::LEFT_CENTER, Src::Key(key))
    })
}

/// The band's ••• key: what the editor shows and the face it wears (the shell's menu).
fn menu_key(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Kit<'_>,
    hits: &mut Hits,
    (x, y): (f32, f32),
    which: &str,
) {
    let p = &c.p;
    let r = c.m.r(x, y, 26.0, 14.0);
    let id = egui::Id::new(("organ-console-menu", which));
    let words = (t("face.organum.menu"), t("face.organum.menu_tip"));
    let resp = parts::press(ui, id, r, &words.0, &words.1);
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        let ground = if p.light {
            mix(p.wood0, p.white, 0.35)
        } else {
            deep(p, p.wood2, 0.35)
        };
        let ground = if st.hovered {
            mix(ground, p.acc, 0.2)
        } else {
            ground
        };
        c.rect(b, (x, y, 26.0, 14.0), 3.0, Fill::Solid(ground));
        c.outline(b, (x, y, 26.0, 14.0), 3.0, 0.6, p.edge);
        for i in 0..3 {
            let dot = c.m.p(x + 7.0 + i as f32 * 6.0, y + 7.0);
            b.circle(dot, 1.6 * c.m.k, Fill::Solid(p.label));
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

/// The macros' columns along `room` points, each a dial and its name `names` wide beside
/// it: even ones while every name fits, else shared out by what each needs.
fn columns(names: &[f32], room: f32) -> Vec<f32> {
    // From a dial's centre: 30 to its name (never less than its value, «100 %»), 10 clear of
    // the next dial's scale (28 out).
    let last = names.len().saturating_sub(1);
    let need = |(i, w): (usize, &f32)| 30.0 + w.max(37.0) + if i < last { 38.0 } else { 12.0 };
    let need: Vec<f32> = names.iter().enumerate().map(need).collect();
    let even = room / PAGE as f32;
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

/// The room a macro's name has in its column, `last` the row's last one: at its size while it
/// is no wider than this, else smaller, then cut.
fn name_room(step: f32, last: bool) -> f32 {
    step - 30.0 - if last { 6.0 } else { 34.0 }
}

fn macros(app: &mut CantusApp, ui: &mut egui::Ui, c: &Kit<'_>, face: &mut Face, r: Board) {
    let (x, y, w, _) = r;
    let p = &c.p;
    let ctx = ui.ctx().clone();
    name(ui, c, (x, y), "shell.macros");
    menu_key(app, ui, c, &mut face.hits, (x + 12.0, y + 32.0), "macros");
    let shown = frame::macros_shown(c.spec);
    let names = frame::macro_names(c.spec, &shown);
    let pages = shown.len().div_ceil(PAGE).max(1);
    face.macro_page = face.macro_page.min(pages - 1);
    if pages > 1 {
        turn_page(ui, c, face, (x, y), pages);
    }
    let page: Vec<(usize, &str)> = shown
        .iter()
        .copied()
        .zip(names.iter().map(String::as_str))
        .skip(face.macro_page * PAGE)
        .take(PAGE)
        .collect();
    let words = caps(11.5, p.label, 0.06);
    let wide: Vec<f32> = page
        .iter()
        .map(|(_, n)| c.tw(&ctx, &words, Src::Str(n)))
        .collect();
    let steps = columns(&wide, w - 110.0);
    let (mut cx, cy) = (x + 104.0, y + DIAL_Y);
    for (i, (macro_, said)) in page.iter().enumerate() {
        let key: &'static str = MACRO_KEYS[*macro_];
        let room = name_room(steps[i], i + 1 == page.len());
        let fit = c.fitted(&ctx, words, Src::Str(said), room);
        with_brush(ui.painter(), |b| {
            let at = (cx + 30.0, cy - 4.0);
            let tw = c.tw(&ctx, &fit, Src::Str(said)).min(room);
            fit.put(
                b,
                c.s,
                &c.m,
                at,
                tw + 2.0,
                Align2::LEFT_CENTER,
                Src::Str(said),
            );
        });
        parts::number(
            app,
            ui,
            c,
            &mut face.hits,
            key,
            parts::Look::Macro { cx, cy },
        );
        // Its name is the source, over the dial's cell: dragged onto a number, the macro
        // moves it.
        let label = c.m.r(cx + 30.0, cy - 17.0, room.max(24.0), 17.0);
        frame::drag_source(ui, label, key);
        face.hits.note(format!("src.{key}"), label);
        cx += steps[i];
    }
}

/// ‹ › beside the band's menu, when an instrument keeps more macros than a page holds.
fn turn_page(ui: &mut egui::Ui, c: &Kit<'_>, face: &mut Face, (x, y): (f32, f32), pages: usize) {
    let tip = tf(
        "face.organum.macro_page",
        &[
            ("n", &(face.macro_page + 1).to_string()),
            ("of", &pages.to_string()),
        ],
    );
    for (j, word) in ["\u{2039}", "\u{203a}"].into_iter().enumerate() {
        let r = c.m.r(x + 12.0 + j as f32 * 18.0, y + 52.0, 16.0, 18.0);
        let id = egui::Id::new(("organ-console-page", c.track.0, j));
        let resp = parts::press(ui, id, r, &t("shell.macros"), &tip);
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

fn mods(app: &mut CantusApp, ui: &mut egui::Ui, c: &Kit<'_>, hits: &mut Hits, r: Board) {
    let (x, y, w, _) = r;
    let head = name(ui, c, (x, y), "shell.modulation");
    menu_key(app, ui, c, hits, (x + 12.0, y + 32.0), "mods");
    let tags: Vec<&'static str> = c
        .spec
        .kind
        .sources()
        .iter()
        .copied()
        .filter(|t| !t.starts_with("macro") && md::source(t).is_some())
        .collect();
    // Four to a row, on the macros' middle line; what an organ adds later makes a second row,
    // the two about the same line.
    let rows = tags.len().min(8).div_ceil(4) as f32;
    let top = y + DIAL_Y - (rows * (CHIP_H + 6.0) - 6.0) * 0.5;
    let cx = x + 32.0 + head;
    let cw = (x + w - 12.0 - cx - 18.0) / 4.0;
    for (i, tag) in tags.into_iter().take(8).enumerate() {
        let at = (
            cx + (i % 4) as f32 * (cw + 6.0),
            top + (i / 4) as f32 * (CHIP_H + 6.0),
        );
        let chip = c.m.r(at.0, at.1, cw, CHIP_H);
        let count = md::connections(c.spec).filter(|k| k.src == tag).count();
        let hot = ui.rect_contains_pointer(chip);
        with_brush(ui.painter(), |b| source(b, c, at, cw, tag, count, hot));
        frame::drag_source(ui, chip, tag);
        hits.note(format!("src.{tag}"), chip);
    }
}

/// A source's chip: the gold bar, its word, how many numbers it moves.
fn source(
    b: &mut Brush,
    c: &Kit<'_>,
    (x, y): (f32, f32),
    w: f32,
    tag: &str,
    count: usize,
    hot: bool,
) {
    let p = &c.p;
    let lift = if hot { 0.08 } else { 0.0 };
    let ground = Fill::V(
        mix(p.wood1, p.white, 0.06 + lift),
        mix(deep(p, p.wood2, 0.2), p.white, lift),
    );
    c.rect(b, (x, y, w, CHIP_H), 3.0, ground);
    c.outline(b, (x, y, w, CHIP_H), 3.0, 0.8, p.edge);
    c.rect(b, (x + 3.0, y + 4.0, 3.0, 18.0), 1.0, Fill::Solid(p.chip));
    let word = frame::source_label(tag);
    let room = w - 18.0 - if count > 0 { 13.0 } else { 0.0 };
    let ctx = b.ctx().clone();
    let words = c.fitted(&ctx, sans(11.5, p.label, true), Src::Str(&word), room);
    let at = (x + 12.0, y + 17.0);
    let tw = c.tw(&ctx, &words, Src::Str(&word)).min(room);
    words.put(
        b,
        c.s,
        &c.m,
        at,
        tw + 2.0,
        Align2::LEFT_CENTER,
        Src::Str(&word),
    );
    if count > 0 {
        let n = count.min(9).to_string();
        let at = (x + w - 7.0, y + 17.0);
        let words = mono(11.0, p.dim, false);
        c.put(b, words, at, Align2::RIGHT_CENTER, Src::Str(&n));
    }
}

/// The keyboard, C2 … C7 as the shell's: the keys held lit; a click plays (lower on a key is
/// louder), a drag plays a run.
pub(super) fn keyboard(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Kit<'_>,
    hits: &mut Hits,
    y: f32,
) {
    let p = &c.p;
    let k = c.m.k;
    let (lo, hi) = KEYBOARD_RANGE;
    let bed = (12.0, y, 1016.0, 54.0);
    let keys = c.m.r(bed.0, bed.1, bed.2, bed.3);
    let held = app.inst.held.clone();
    let black = |n: u8| matches!(n % 12, 1 | 3 | 6 | 8 | 10);
    let whites = (lo..=hi).filter(|n| !black(*n)).count().max(1);
    let wk = keys.width() / whites as f32;
    with_brush(ui.painter(), |b| {
        let slip = (bed.0 - 2.0, bed.1 - 2.0, bed.2 + 4.0, bed.3 + 4.0);
        c.rect(b, slip, 4.0, Fill::Solid(deep(p, p.wood2, 0.4)));
        let mut x = keys.left();
        for n in (lo..=hi).filter(|n| !black(*n)) {
            let key = Rect::from_min_size(pos2(x, keys.top()), vec2(wk - k, keys.height()));
            let fill = if held.contains(&n) {
                Fill::V(mix(p.amber, p.white, 0.35), p.amber)
            } else {
                Fill::V(p.keys, deep(p, p.keys, 0.08))
            };
            b.rrect(key, 1.5 * k, fill);
            x += wk;
        }
        let mut x = keys.left();
        for n in lo..=hi {
            if !black(n) {
                x += wk;
                continue;
            }
            let key = Rect::from_min_size(
                pos2(x - wk * 0.32, keys.top()),
                vec2(wk * 0.64, keys.height() * 0.62),
            );
            let fill = if held.contains(&n) {
                Fill::V(p.amber, deep(p, p.amber, 0.35))
            } else {
                Fill::V(p.key_b, p.black)
            };
            b.rrect(key, 1.5 * k, fill);
        }
    });
    hits.keyboard = keys;
    crate::views::device_chrome::publish(
        ui.ctx(),
        crate::views::device_chrome::Spot::InstKeys(c.track),
        keys,
    );
    let id = egui::Id::new(("organ-console-keys", c.track.0));
    let resp = ui.interact(keys, id, Sense::click_and_drag());
    let resp = crate::views::hint::said_with(resp, || t("ux.hint.keyboard"));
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
            let down = ((q.y - keys.top()) / keys.height()).clamp(0.0, 1.0);
            let velocity = (40.0 + 87.0 * down).round() as u8;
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

    /// The board's even columns while the names fit; a long name takes room from the short
    /// ones, and the row never runs past the card.
    #[test]
    fn a_long_macro_name_widens_its_column() {
        assert_eq!(columns(&[36.0, 30.0, 38.0, 50.0], 480.0), vec![120.0; 4]);
        let names = [36.0, 90.0, 38.0, 74.0];
        let wide = columns(&names, 480.0);
        assert!(wide[1] > 150.0 && wide[0] < 120.0, "{wide:?}");
        // Every name whole in the room `macros` writes it in, and every value («100 %»).
        for (i, (step, name)) in wide.iter().zip(names).enumerate() {
            let room = name_room(*step, i == 3);
            assert!(
                room >= f32::max(name, 37.0),
                "{i}: {room} for {name}, {wide:?}"
            );
        }
        assert!(wide.iter().sum::<f32>() <= 480.1, "{wide:?}");
        let full = columns(&[150.0; 4], 480.0);
        assert!((full.iter().sum::<f32>() - 480.0).abs() < 0.1, "{full:?}");
    }
}
