//! Fluctus's shape library (ADR 0194) at the editor's side: Factory | Mine, each shape a
//! small glass with its name under it, «Save shape» at the foot. A tile puts its shape on the
//! curve (one step of undo); the shape the curve is now is ringed.

use super::super::library as lib;
use super::parts::{cap, keys, Keys, Mark, Pen, Place};
use super::{shape_now, Editor};
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State as Look};
use crate::views::fx::board::Words;
use crate::views::fx::host::FxHost;
use crate::views::fx::{board_parts as parts, frame};
use cantus_core::fx::fluctus::POINTS;
use cantus_core::fx::fluctus_shapes::{self as shapes, ShapePoint, FACTORY};
use cantus_dsp::fluctus::{Curve, CurvePoint, FluctusSettings};
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense};

/// The shelf's left end and width; its tabs' top.
const X: f32 = 28.0;
const W: f32 = 170.0;
const TABS: f32 = 50.0;
/// A tile: its width, its glass's height, its name's baseline under its top; the gap beside.
const TILE: (f32, f32, f32) = (80.0, 39.0, 53.0);
const ASIDE: f32 = 90.0;
/// Factory: the first group's name, a row of tiles, what a group leaves under it.
const FIRST: f32 = 95.0;
const ROW: f32 = 61.0;
const AFTER: f32 = 14.0;
/// Mine: its first tile, a row, and the rows shown.
const MINE: (f32, f32) = (90.0, 64.0);
const SHOWN: usize = 4;
/// «Save shape».
const SAVE: Place = (X, 400.0, W, 28.0);

/// The shelf and what is on it.
pub(super) fn shelf(
    host: &mut dyn FxHost,
    ed: &mut Editor,
    ui: &mut egui::Ui,
    pen: Pen<'_>,
    fs: &FluctusSettings,
) {
    let q = Keys {
        id: "fluctus-lib-tab",
        at: (X, TABS, W, 26.0),
        widths: &[W * 0.5; 2],
        marks: &[
            Mark::Key("fluctus.lib.factory"),
            Mark::Key("fluctus.lib.mine"),
        ],
        on: Some(usize::from(ed.mine)),
        size: 11.5,
        glass: false,
    };
    let (picked, resps) = keys(ui, pen, &q, &mut ed.hits.tabs);
    // r51 integration (fd4939f16, kept on the polished face): the help line names each tab
    // and says what it holds (`ux_help_line`).
    for (r, (name, tip)) in resps.iter().zip([
        ("fluctus.lib.factory", "fluctus.lib.factory_tab_tip"),
        ("fluctus.lib.mine", "fluctus.lib.mine_tab_tip"),
    ]) {
        if r.hovered() {
            hint::set_text(ui.ctx(), frame::tr(name), frame::tr(tip), Caps::NONE);
        }
    }
    if let Some(i) = picked {
        ed.mine = i == 1;
        ed.first = 0;
        ed.roll = 0.0;
    }
    if ed.mine && ed.user.is_none() {
        ed.user = Some(lib::read_dir(&lib::user_dir()).0);
    }
    let now = shape_now(fs);
    ed.hits.tiles = [Rect::NOTHING; 8];
    let chosen = if ed.mine {
        mine(ed, ui, pen, &now)
    } else {
        factory(ed, ui, pen, &now)
    };
    if let Some(points) = chosen {
        let edits = shapes::shape_edits(&points);
        host.apply(&edits, "cmd.fluctus_shape", None);
    }
    save(ed, ui, pen, &now);
}

/// The factory's shapes in their groups; the one chosen.
fn factory(
    ed: &mut Editor,
    ui: &mut egui::Ui,
    pen: Pen<'_>,
    now: &[ShapePoint],
) -> Option<Vec<ShapePoint>> {
    let mut chosen = None;
    let mut y = FIRST;
    let mut i = 0;
    while i < FACTORY.len() {
        let group = FACTORY[i].group_key;
        let n = FACTORY[i..]
            .iter()
            .take_while(|f| f.group_key == group)
            .count();
        with_brush(ui.painter(), |b| {
            let size = (11.0, 0.12);
            let left = Align2::LEFT_CENTER;
            cap(b, pen, (X, y), W, left, size, pen.p.dim, group);
        });
        for (j, f) in FACTORY[i..i + n].iter().enumerate() {
            let at = (
                X + (j % 2) as f32 * ASIDE,
                y + 7.0 + (j / 2) as f32 * ROW,
                f.points,
            );
            let on = shapes::matches(now, f.points);
            let name = Src::Key(f.name_key);
            let (r, resp) = tile(ui, pen, at, name, on, ("fluctus-tile", f.id));
            if let Some(hit) = ed.hits.tiles.get_mut(i + j) {
                *hit = r;
            }
            if resp.clicked() && !on {
                chosen = Some(f.points.to_vec());
            }
            if resp.hovered() {
                let name = frame::tr(f.name_key);
                hint::set_text(ui.ctx(), name, frame::tr("fluctus.lib.tip"), Caps::NONE);
            }
        }
        y += n.div_ceil(2) as f32 * ROW + AFTER;
        i += n;
    }
    chosen
}

/// The user's own shapes, scrolled a row at a time; the one chosen. Right-click takes one out
/// of the library (its file; never a project).
fn mine(
    ed: &mut Editor,
    ui: &mut egui::Ui,
    pen: Pen<'_>,
    now: &[ShapePoint],
) -> Option<Vec<ShapePoint>> {
    let (m, p) = (pen.m, pen.p);
    let mut chosen = None;
    let mut gone = false;
    let user = ed.user.as_deref().unwrap_or(&[]);
    let rows = user.len().div_ceil(2);
    let last = rows.saturating_sub(SHOWN);
    ed.first = ed.first.min(last);
    let area = m.r(X, 80.0, W + 6.0, 310.0);
    let over = ui.rect_contains_pointer(area);
    if over && last > 0 {
        // A row for every half a row the wheel turns.
        ed.roll += ui.input(|i| i.smooth_scroll_delta.y);
        let row = MINE.1 * 0.5 * m.k;
        while ed.roll <= -row {
            ed.roll += row;
            ed.first = (ed.first + 1).min(last);
        }
        while ed.roll >= row {
            ed.roll -= row;
            ed.first = ed.first.saturating_sub(1);
        }
    }
    if user.is_empty() {
        with_brush(ui.painter(), |b| {
            let words = Words::new(11.0, p.dim).weight(Weight::Medium);
            let at = (X + W * 0.5, TABS + 120.0);
            let said = Src::Key("fluctus.lib.none_short");
            words.put(b, pen.s, m, at, W, Align2::CENTER_CENTER, said);
        });
        if over {
            let name = frame::tr("fluctus.lib.mine");
            hint::set_text(ui.ctx(), name, frame::tr("fluctus.lib.none"), Caps::NONE);
        }
    }
    let shown = user.iter().skip(ed.first * 2).take(SHOWN * 2);
    for (j, (u, hit)) in shown.zip(ed.hits.tiles.iter_mut()).enumerate() {
        let at = (
            X + (j % 2) as f32 * ASIDE,
            MINE.0 + (j / 2) as f32 * MINE.1,
            u.points.as_slice(),
        );
        let on = shapes::matches(now, &u.points);
        let id = ("fluctus-mine", u.file.as_str());
        let (r, resp) = tile(ui, pen, at, Src::Str(&u.name), on, id);
        *hit = r;
        if resp.clicked() && !on {
            chosen = Some(u.points.clone());
        }
        if resp.hovered() {
            let tip = frame::tr("fluctus.lib.mine_tip");
            hint::set_text(ui.ctx(), &u.name, tip, Caps::NONE);
        }
        if resp.secondary_clicked() {
            let _ = lib::delete(&lib::user_dir(), &u.file);
            gone = true;
        }
    }
    if last > 0 {
        // Between the tiles and the glass: where the shelf is in all its rows.
        let track = m.r(X + W + 4.0, MINE.0, 3.0, 296.0);
        let share = |n: usize| track.height() * n as f32 / rows as f32;
        let thumb = Rect::from_min_size(
            pos2(track.left(), track.top() + share(ed.first)),
            vec2(track.width(), share(SHOWN)),
        );
        with_brush(ui.painter(), |b| {
            let r = 1.5 * m.k;
            b.rrect(track, r, Fill::Solid(with_alpha(p.dash, 0.25)));
            b.rrect(thumb, r, Fill::Solid(with_alpha(p.dash, 0.8)));
        });
    }
    // Read the folder again on the next frame.
    if gone {
        ed.user = None;
    }
    chosen
}

/// A shape's curve.
fn shape_curve(points: &[ShapePoint]) -> Curve {
    let mut arr = [None; POINTS];
    for (slot, q) in arr.iter_mut().zip(points) {
        *slot = Some(CurvePoint {
            x: q[0],
            y: q[1],
            tension: q[2],
            shape: q[3] as u8,
        });
    }
    Curve::new(&arr, cantus_engine::fx::fluctus::shape_at)
}

/// A shape's tile at `(x, y)`, pressed as one: where it is, and its response.
fn tile(
    ui: &mut egui::Ui,
    pen: Pen<'_>,
    (x, y, points): (f32, f32, &[ShapePoint]),
    name: Src<'_>,
    on: bool,
    id: (&'static str, &str),
) -> (Rect, egui::Response) {
    let r = pen.m.r(x, y, TILE.0, TILE.2 + 3.0);
    let resp = ui.interact(r, ui.id().with(id), Sense::click());
    resp.widget_info(|| {
        let said = match name {
            Src::Key(key) => crate::i18n::t(key),
            Src::Str(name) => name.to_string(),
        };
        egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, said)
    });
    let st = Look::of(&resp, false).lit(on);
    with_brush(ui.painter(), |b| {
        picture(b, pen, pen.m.r(x, y, TILE.0, TILE.1), points, st);
        let weight = if on { Weight::SemiBold } else { Weight::Medium };
        let ink = if on { pen.p.ink } else { pen.p.label };
        let words = Words::new(11.0, ink).weight(weight);
        let at = (x + TILE.0 * 0.5, y + TILE.2);
        let mid = Align2::CENTER_CENTER;
        words.put(b, pen.s, pen.m, at, TILE.0 + 8.0, mid, name);
        if st.focused {
            focus_ring(b, r, 4.0 * pen.m.k, pen.s);
        }
    });
    (r, resp)
}

/// A shape on a small glass at `r`: quarters of its cycle, the light under its line, its
/// line; the chosen one ringed.
fn picture(b: &mut Brush, pen: Pen<'_>, r: Rect, points: &[ShapePoint], st: Look) {
    let (p, k) = (pen.p, pen.m.k);
    if st.lit {
        let ring = r.expand(2.5 * k);
        b.rrect(ring, 6.0 * k, Fill::Solid(with_alpha(p.acc, 0.30)));
    }
    b.rrect(r, 4.0 * k, Fill::V(p.gl_t, p.gl_b));
    let edge = match st {
        Look { lit: true, .. } => p.acc,
        Look { hovered: true, .. } => p.g_dim,
        _ if p.light => p.tile_edge,
        _ => p.edge,
    };
    b.rrect_stroke(r, 4.0 * k, if st.lit { 1.6 } else { 1.0 } * k, edge);
    let g = Rect::from_min_max(r.min + vec2(6.0, 7.0) * k, r.max - vec2(6.0, 6.0) * k);
    for i in 1..4 {
        let x = g.left() + g.width() * i as f32 / 4.0;
        b.vline(x, g.top(), g.bottom(), k, p.grid);
    }
    // Sixty-fourths, so a jump on any note value stands on its place, upright.
    const N: usize = 64;
    let c = shape_curve(points);
    let mut line = [Pos2::ZERO; 2 * N + 2];
    let mut n = 0;
    let mut last = None;
    for i in 0..=N {
        let u = i as f32 / N as f32;
        let v = c.at(u.min(0.9999));
        let at = pos2(g.left() + g.width() * u, g.bottom() - g.height() * v);
        if let Some(y) = last.filter(|y: &f32| (at.y - y).abs() > g.height() * 0.3) {
            line[n] = pos2(at.x, y);
            n += 1;
        }
        line[n] = at;
        n += 1;
        last = Some(at.y);
    }
    let line = &line[..n];
    let light = |y: f32| 0.08 + 0.42 * ((g.bottom() - y) / g.height()).clamp(0.0, 1.0);
    b.grid(n, 2, |i, j| {
        let at = line[i];
        let y = if j == 0 { at.y } else { g.bottom() };
        (pos2(at.x, y), with_alpha(p.pink, light(y)))
    });
    b.polyline(line, 1.6 * k, if st.lit { p.pink } else { p.tile_line });
}

/// The foot: the curve kept as a shape of the user's own.
fn save(ed: &mut Editor, ui: &mut egui::Ui, pen: Pen<'_>, now: &[ShapePoint]) {
    let (m, p) = (pen.m, pen.p);
    let k = m.k;
    let (x, y, w, h) = SAVE;
    let r = m.r(x, y, w, h);
    ed.hits.save = r;
    let name = frame::tr("fluctus.lib.save");
    let resp = ui.interact(r, ui.id().with("fluctus-save"), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let st = Look::of(&resp, false);
    with_brush(ui.painter(), |b| {
        let radius = 4.5 * k;
        let shade = with_alpha(p.black, if p.light { 0.15 } else { 0.30 });
        b.rrect(r.translate(vec2(0.0, 1.5 * k)), radius, Fill::Solid(shade));
        let up = if st.hovered { 0.08 } else { 0.0 };
        let face = Fill::V(mix(p.btn0, p.white, up), mix(p.btn1, p.white, up));
        b.rrect(r, radius, face);
        let edge = if st.hovered { p.acc } else { p.well_edge };
        b.rrect_stroke(r, radius, k, edge);
        let lip = with_alpha(p.white, if p.light { 0.9 } else { 0.14 });
        let (x0, x1) = (r.left() + 5.0 * k, r.right() - 5.0 * k);
        b.hline(x0, x1, r.top() + 1.3 * k, k, lip);
        // The sign and the word, centred as one.
        let words = Words::new(11.5, p.btn_ink).strong();
        let word = Src::Key("fluctus.lib.save");
        let wide = parts::width(b, pen.s, m, &words, word);
        let left = x + (w - wide - 18.0) * 0.5;
        let c = m.p(left + 4.5, y + 14.0);
        let arm = 4.5 * k;
        for d in [vec2(arm, 0.0), vec2(0.0, arm)] {
            b.segment(c - d, c + d, 2.0 * k, p.acc_t, false);
        }
        let at = (left + 18.0, y + 18.2);
        words.put(b, pen.s, m, at, wide + 4.0, Align2::LEFT_CENTER, word);
        if st.focused {
            focus_ring(b, r, radius, pen.s);
        }
    });
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            name,
            frame::tr("fluctus.lib.save_tip"),
            Caps::NONE,
        );
    }
    if resp.clicked() {
        let dir = lib::user_dir();
        let taken = lib::read_dir(&dir).0;
        let name = lib::next_name(frame::tr("fluctus.lib.my"), &taken);
        if lib::save(&dir, &name, now).is_ok() {
            ed.mine = true;
            ed.user = None;
        }
    }
}
