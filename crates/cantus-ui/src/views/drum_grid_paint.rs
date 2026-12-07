//! r46:drum-song — the grouped drum grid drawn (ADR 0179; the owner's mock-up in
//! `docs/round46/drum-song/`): a piece's key with its fold mark and its name, an unfolded
//! piece's strokes indented under it, a folded key's legend of the strokes it holds; the
//! lane of an unfolded piece's head, the line between two pieces; and how a stroke reads on
//! a folded row ([`StrokeLook`]).

use super::drum_grid_groups::{set_open, GLane, LaneKind, StrokeLook, STROKE_LOOK};
use super::piano_roll::Axis;
use crate::app::CantusApp;
use crate::kit::color::{mix, with_alpha};
use crate::kit::light::{self, RaisedOpts};
use crate::kit::text::{self, Elide, Policy, Role, Text};
use crate::kit::{Brush, Fill, Style};
use cantus_core::TrackId;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};

/// How far an unfolded piece's strokes stand in, and the fold mark's room, in points.
pub const INDENT: f32 = 12.0;
pub const FOLD_W: f32 = 16.0;

/// The width a grouped lane's key needs past its name, in points (at 100 %): the fold mark,
/// the indent, the legend.
pub fn extra_w(axis: &Axis, lane: usize, s: &Style, ctx: &egui::Context) -> f32 {
    let Some(g) = axis.group(lane) else {
        return 0.0;
    };
    match g.kind {
        LaneKind::Single => 0.0,
        LaneKind::Child => INDENT,
        LaneKind::Head => FOLD_W,
        LaneKind::Folded => FOLD_W + legend_w(&g.legend, s, ctx) / s.k,
    }
}

fn chip_w(m: &str, s: &Style, ctx: &egui::Context) -> f32 {
    let tx = Text::new(m, Role::Micro, s.t.text).caps(false);
    text::measure(ctx, &tx, s.tk()).x + s.s(6.0)
}

fn legend_w(legend: &[String], s: &Style, ctx: &egui::Context) -> f32 {
    if legend.is_empty() {
        return 0.0;
    }
    legend
        .iter()
        .map(|m| chip_w(m, s, ctx) + s.s(3.0))
        .sum::<f32>()
        + s.s(4.0)
}

/// A grouped lane's key: the light key (indented for a stroke), the fold mark, the name, the
/// legend. `base` the key's fill, `ink` its text.
#[allow(clippy::too_many_arguments)]
pub fn key(
    b: &mut Brush,
    r: Rect,
    g: &GLane,
    name: &str,
    base: Color32,
    ink: Color32,
    depth: f32,
    s: &Style,
) {
    let mut key = r.shrink2(vec2(1.0, 0.5));
    if g.kind == LaneKind::Child {
        // The thread that ties a piece's strokes to it.
        let x = r.left() + s.s(INDENT * 0.5);
        b.vline(
            b.snap_mid(x),
            r.top(),
            r.bottom(),
            s.s(1.0).max(b.px()),
            with_alpha(ink, 0.35),
        );
        key.min.x += s.s(INDENT);
    }
    light::raised(
        b,
        key,
        s.r(2.0),
        base,
        RaisedOpts {
            drop: false,
            k: s.k,
            depth,
            ..Default::default()
        },
    );
    let mut text_r = key.shrink2(vec2(s.s(6.0), 0.0));
    if g.folds() {
        let c = pos2(key.left() + s.s(9.0), key.center().y);
        chevron(
            b,
            c,
            s.s(3.5),
            g.kind == LaneKind::Head,
            with_alpha(ink, 0.75),
            s,
        );
        text_r.min.x = key.left() + s.s(FOLD_W + 1.0);
    }
    if g.kind == LaneKind::Folded && !g.legend.is_empty() {
        let mut x = text_r.right();
        for m in g.legend.iter().rev() {
            let w = chip_w(m, s, b.ctx());
            let h = (key.height() * 0.62).min(s.s(14.0));
            let chip = Rect::from_min_max(
                pos2(x - w, key.center().y - h / 2.0),
                pos2(x, key.center().y + h / 2.0),
            );
            b.rrect(chip, s.r(2.0), Fill::Solid(with_alpha(ink, 0.12)));
            let tx = Text::new(m, Role::Micro, ink)
                .caps(false)
                .align(Align2::CENTER_CENTER);
            let _ = text::paint(b, chip, &tx, s.tk());
            x -= w + s.s(3.0);
        }
        text_r.max.x = x - s.s(1.0);
    }
    if r.height() >= 9.0 {
        let role = if g.folds() {
            Role::Section
        } else {
            Role::Label
        };
        let tx = Text::new(name, role, ink)
            .caps(false)
            .align(Align2::LEFT_CENTER)
            .policy(Policy::Elide(Elide::Middle));
        let _ = text::paint(b, text_r, &tx, s.tk());
    }
}

/// The fold mark: ▸ folded, ▾ unfolded, a thin chevron round `c`.
fn chevron(b: &mut Brush, c: Pos2, h: f32, open: bool, color: Color32, s: &Style) {
    let pts = if open {
        [
            pos2(c.x - h, c.y - h * 0.5),
            pos2(c.x, c.y + h * 0.5),
            pos2(c.x + h, c.y - h * 0.5),
        ]
    } else {
        [
            pos2(c.x - h * 0.5, c.y - h),
            pos2(c.x + h * 0.5, c.y),
            pos2(c.x - h * 0.5, c.y + h),
        ]
    };
    b.polyline(&pts, s.s(1.4), color);
}

/// Under a grouped lane: an unfolded piece's head lane quieter than the rows (nothing is
/// drawn on it), and a line over a piece's top lane parting it from the piece above.
pub fn lane_under(b: &mut Brush, row: Rect, g: &GLane, head_fill: Color32, line: Color32) {
    if g.kind == LaneKind::Head {
        b.rect(row, Fill::Solid(head_fill));
    }
    if g.top {
        b.hline(
            row.left(),
            row.right(),
            row.top() + 0.5 * b.px(),
            b.px(),
            line,
        );
    }
}

/// Whether a folded lane's note at `key` is drawn with its piece's name (no: only the
/// strokes past the main one carry a mark).
pub fn plain_label(g: &GLane) -> bool {
    g.kind != LaneKind::Folded
}

/// A note of `key` on a grouped lane: on a folded lane, a stroke past the main one reads as
/// [`STROKE_LOOK`] says. `fill` the note's fill, `ink` its name's colour, `room` the
/// grid's ground (for the hollow shades).
#[allow(clippy::too_many_arguments)]
pub fn note_mark(
    b: &mut Brush,
    r: Rect,
    g: &GLane,
    key: u8,
    fill: Color32,
    ink: Color32,
    room: Color32,
    s: &Style,
) {
    if g.kind != LaneKind::Folded {
        return;
    }
    let Some(st) = g.stroke(key) else {
        return;
    };
    if st.index == 0 || r.width() < s.s(6.0) || r.height() < s.s(6.0) {
        return;
    }
    match STROKE_LOOK {
        StrokeLook::Mark => {
            let tx = Text::new(&st.mark, Role::Micro, ink)
                .caps(false)
                .align(Align2::CENTER_CENTER);
            // The mark whole or not at all; a note too narrow for it keeps its colour.
            if text::measure(b.ctx(), &tx, s.tk()).x <= r.width() - s.s(2.0) {
                let _ = text::paint(b, r, &tx, s.tk());
            }
        }
        StrokeLook::Shade => shade(b, r, st.index, fill, room, s),
        StrokeLook::Sign => sign(b, r, &st.id, ink, s),
    }
}

/// B: the strokes past the main one hollow, lighter, striped or half full.
fn shade(b: &mut Brush, r: Rect, index: usize, fill: Color32, room: Color32, s: &Style) {
    let inner = r.shrink(s.s(1.6));
    match index % 4 {
        1 => b.rrect(inner, s.r(1.0), Fill::Solid(room)),
        2 => b.rrect(inner, s.r(1.0), Fill::Solid(mix(fill, room, 0.5))),
        3 => {
            b.rrect(inner, s.r(1.0), Fill::Solid(room));
            let step = s.s(4.0);
            let mut x = inner.left() - inner.height();
            while x < inner.right() {
                let a = pos2(
                    x.max(inner.left()),
                    inner.bottom() - (x.max(inner.left()) - x),
                );
                let e = (x + inner.height()).min(inner.right());
                b.segment(a, pos2(e, inner.bottom() - (e - x)), s.s(1.2), fill, false);
                x += step;
            }
        }
        _ => {
            b.rrect(inner, s.r(1.0), Fill::Solid(room));
            b.rect(
                Rect::from_min_max(pos2(inner.left(), inner.center().y), inner.max),
                Fill::Solid(fill),
            );
        }
    }
}

/// C: drum notation's sign for the stroke, drawn on the note.
fn sign(b: &mut Brush, r: Rect, id: &str, ink: Color32, s: &Style) {
    let c = r.center();
    let h = (r.height().min(r.width()) * 0.32).max(s.s(2.0));
    let w = s.s(1.3);
    match id {
        "open" => b.circle_stroke(c, h, w, ink),
        "rimshot" => {
            b.circle_stroke(c, h, w, ink);
            b.segment(
                pos2(c.x - h * 1.2, c.y + h * 1.2),
                pos2(c.x + h * 1.2, c.y - h * 1.2),
                w,
                ink,
                true,
            );
        }
        "sidestick" => {
            b.circle_stroke(c, h * 1.15, w, ink);
            let q = h * 0.6;
            b.segment(pos2(c.x - q, c.y - q), pos2(c.x + q, c.y + q), w, ink, true);
            b.segment(pos2(c.x - q, c.y + q), pos2(c.x + q, c.y - q), w, ink, true);
        }
        "bell" => b.polyline(
            &[
                pos2(c.x, c.y - h),
                pos2(c.x + h, c.y),
                pos2(c.x, c.y + h),
                pos2(c.x - h, c.y),
                pos2(c.x, c.y - h),
            ],
            w,
            ink,
        ),
        "roll" | "buzz" | "press" => {
            let n = if id == "roll" { 3 } else { 1 };
            for i in 0..n {
                let y = c.y + (i as f32 - (n - 1) as f32 / 2.0) * h * 0.8;
                b.segment(
                    pos2(c.x - h, y + h * 0.3),
                    pos2(c.x + h, y - h * 0.3),
                    w,
                    ink,
                    true,
                );
            }
        }
        "flam" | "drag" => {
            let n = if id == "flam" { 1 } else { 2 };
            for i in 0..n {
                let x = r.left() + s.s(3.0) + i as f32 * h * 1.4;
                b.dot(pos2(x, c.y + h * 0.4), h * 0.45, ink);
                b.segment(
                    pos2(x + h * 0.4, c.y + h * 0.4),
                    pos2(x + h * 0.4, c.y - h),
                    w * 0.8,
                    ink,
                    false,
                );
            }
        }
        _ => {
            // Every other stroke: a cross (the hi-hat's foot, a choke, a stroke of the kit's own).
            let q = h * 0.8;
            b.segment(pos2(c.x - q, c.y - q), pos2(c.x + q, c.y + q), w, ink, true);
            b.segment(pos2(c.x - q, c.y + q), pos2(c.x + q, c.y - q), w, ink, true);
        }
    }
}

/// A click on a grouped key: a head anywhere, or a folded key's fold mark, folds or unfolds
/// its piece (one undo step); `false` when the click is the key's own (it plays the row).
pub fn key_click(
    app: &mut CantusApp,
    axis: &Axis,
    lane: usize,
    keys: Rect,
    pos: Pos2,
    s: &Style,
    track: TrackId,
) -> bool {
    let Some(g) = axis.group(lane) else {
        return false;
    };
    let on_mark = pos.x <= keys.left() + s.s(FOLD_W + 2.0);
    let open = match g.kind {
        LaneKind::Head => false,
        LaneKind::Folded if on_mark => true,
        _ => return false,
    };
    let piece = g.piece.clone();
    set_open(app, track, &piece, open);
    true
}
