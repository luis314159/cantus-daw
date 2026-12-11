//! The drum grid's *Calm rows* (round 48, ADR 0185; the owner's «Filas serenas», board
//! `docs/round48/design/drum-grid/A-final-*.png`): rows of 40 points with a flat header — a
//! 3-point mark in the family's colour, the name, the strokes' glyphs, M and S — one feel
//! column that speaks only where a value is set, beats shaded by turns, and the lanes in the
//! chosen row's colour. Everything here reads and draws; `drum_grid_notes.rs` draws the notes
//! and the lanes, `drum_grid_rows.rs` takes the pointer. Round 47's grid stays, a choice
//! (Settings ▸ Appearance ▸ *Drum grid* ▸ *Classic*).

use super::{paint, Axis, Geo};
use crate::app::CantusApp;
use crate::kit::color::{ensure_contrast, mix, over, shade, with_alpha};
use crate::kit::note_colours::{band, NoteColours, NoteSet};
use crate::kit::text::{self, Elide, Policy, Role, Text};
use crate::kit::{Brush, Fill, Style, Tok};
use crate::views::drum_grid_groups::LaneKind;
use crate::views::{beats_to_ticks, ticks_to_beats};
use cantus_core::drumfeel::{DrumFeel, RowState};
use cantus_core::{Clip, Ticks, TrackId};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};
use std::rc::Rc;

#[path = "drum_grid_notes.rs"]
pub mod notes;
#[path = "drum_grid_rows.rs"]
pub mod rows;

/// Settings' number for round 47's grid (`RollPrefs::drum_grid_look`); 0 the calm rows.
pub const CLASSIC: u8 = 1;

// The board's sizes, in points at 100 %.
/// A row's tallest, its header's width and the feel column's.
pub const ROW: f32 = 40.0;
pub const KEYS_W: f32 = 180.0;
pub const FEEL_W: f32 = 80.0;
/// The toolbar, the ruler (and the corner over the headers), the bar at the right.
pub const TOOLBAR_H: f32 = 32.0;
pub const HEAD_H: f32 = 24.0;
pub const VBAR_W: f32 = 10.0;
pub const HBAR_H: f32 = 6.0;
pub const SPLIT_H: f32 = 4.0;
/// Where a header's name starts, and what its two keys take at the right.
const NAME_X: f32 = 28.0;
const MS_W: f32 = 56.0;
/// A stroke's glyph, its step and the gap before the first.
const CHIP: f32 = 14.0;
const CHIP_STEP: f32 = 16.0;
const CHIP_GAP: f32 = 8.0;
/// The fold mark's room (a click left of it folds).
pub const FOLD_X: f32 = 26.0;

/// Whether the kit of this axis is drawn calm: the setting, on named rows.
pub fn on(app: &CantusApp, axis: &Axis) -> bool {
    axis.pads() && app.settings.roll.drum_grid_look != CLASSIC
}

/// Whether the track's toolbar is the calm grid's (it is laid out before the rows are).
pub fn on_track(app: &CantusApp, track: TrackId) -> bool {
    app.settings.roll.drum_grid_look != CLASSIC
        && app
            .project()
            .track(track)
            .is_some_and(crate::views::drum_grid::is_kit)
}

/// What the calm grid draws with this frame.
pub struct Calm {
    pub set: Rc<NoteSet>,
    pub colours: NoteColours,
    /// The chosen row, if it is on this axis.
    pub chosen: Option<usize>,
}

impl Calm {
    pub fn of(app: &CantusApp, axis: &Axis, track: TrackId, s: &Style) -> Calm {
        Calm {
            set: NoteSet::current(&s.t),
            colours: NoteColours::of(app.settings.roll.drum_note_colours),
            chosen: app
                .piano_roll
                .drum_row
                .filter(|(t, _)| *t == track)
                .and_then(|(_, p)| axis.lane_of(p)),
        }
    }
}

/// The theme's colours the grid spends, by the board's names.
pub struct Room {
    pub divider: Color32,
    pub recess: Color32,
    /// The placeholder's ink, read at 4.5:1 on the panel, the recess and the toolbar.
    pub soft: Color32,
    /// The chosen row's band over a ground.
    tint: Color32,
}

impl Room {
    pub fn of(s: &Style) -> Room {
        let t = &s.t;
        let recess = shade(t.panel, -0.03);
        let soft = crate::kit::color::ensure_contrast_all(
            t.placeholder,
            &[t.panel, recess, t.toolbar, t.row_white],
            4.5,
        );
        Room {
            divider: shade(t.panel, -0.15),
            recess,
            soft,
            tint: band(t),
        }
    }

    pub fn chosen(&self, ground: Color32) -> Color32 {
        over(self.tint, ground)
    }
}

// ---- the row headers ------------------------------------------------------------------

/// A header's name in its role: a stroke of an unfolded piece is quieter.
fn name_role(axis: &Axis, lane: usize) -> Role {
    match axis.group(lane) {
        Some(g) if g.kind == LaneKind::Child => Role::Label,
        _ => Role::Control,
    }
}

fn name_x(axis: &Axis, lane: usize) -> f32 {
    match axis.group(lane) {
        Some(g) if g.kind == LaneKind::Child => NAME_X + crate::views::drum_grid_paint::INDENT,
        _ => NAME_X,
    }
}

/// The headers' width, in points at 100 %: the board's, wider for a longer name (no word is
/// cut, ADR 0175).
pub fn keys_width(ctx: &egui::Context, axis: &Axis, s: &Style) -> f32 {
    (0..axis.len())
        .map(|l| {
            let tx = Text::new(axis.name_ref(l), name_role(axis, l), s.t.text).caps(false);
            let chips = axis.group(l).map_or(0, |g| g.legend.len()) as f32;
            let chips = if chips > 0.0 {
                CHIP_GAP + chips * CHIP_STEP
            } else {
                0.0
            };
            name_x(axis, l) + text::measure(ctx, &tx, s.tk()).x / s.k + chips + 10.0 + MS_W
        })
        .fold(KEYS_W, f32::max)
        .min(300.0)
}

/// A row's two keys (M, S) in its header's band; `None` when the row is too short for them.
pub fn ms_rects(header: Rect, s: &Style) -> Option<[Rect; 2]> {
    let side = (header.height() - s.s(2.0)).min(s.s(18.0));
    if side < s.s(12.0) {
        return None;
    }
    let at = |from_right: f32| {
        Rect::from_center_size(
            pos2(header.right() - s.s(from_right), header.center().y),
            vec2(s.s(18.0), side),
        )
    };
    Some([at(43.0), at(21.0)])
}

/// What a header shows of its row's M and S ([`rows::heard`]).
pub struct Headers<'a> {
    pub hover: Option<usize>,
    pub pointer: Option<Pos2>,
    pub heard: &'a [RowState],
}

/// The row headers: `keys` their column.
pub(in crate::views::piano_roll) fn headers(
    b: &mut Brush,
    geo: &Geo<'_>,
    keys: Rect,
    calm: &Calm,
    h: &Headers<'_>,
    s: &Style,
) {
    let t = &s.t;
    let room = Room::of(s);
    let keys = b.snap_rect(keys);
    b.register(
        keys,
        "drum_headers",
        &[
            Tok::Panel,
            Tok::Text,
            Tok::TextDim,
            Tok::Grid,
            Tok::Selection,
        ],
        &[],
    );
    b.rect(keys, Fill::Solid(t.panel));
    for (lane, r) in geo.lane_bands(keys.left(), keys.right()) {
        let r = b.snap_rect(r);
        let mut ground = t.panel;
        if calm.chosen == Some(lane) {
            ground = room.chosen(ground);
            b.rect(r, Fill::Solid(ground));
        } else if h.hover == Some(lane) {
            ground = mix(t.panel, t.text, 0.05);
            b.rect(r, Fill::Solid(ground));
        }
        b.hline(
            r.left(),
            r.right(),
            r.bottom() - 0.5 * b.px(),
            b.px(),
            t.grid,
        );
        if calm.chosen == Some(lane) {
            let edge = Rect::from_min_max(r.min, pos2(r.left() + s.s(2.0), r.bottom()));
            b.rect(edge, Fill::Solid(t.selection));
        }
        let heard = h.heard.get(lane).copied().unwrap_or_default();
        header(b, geo.axis, lane, r, ground, heard, calm, s);
        let head = geo.axis.is_head(lane);
        if let Some(ms) = ms_rects(r, s).filter(|_| !head) {
            for (i, kr) in ms.into_iter().enumerate() {
                let lit = if i == 0 { heard.muted } else { heard.soloed };
                let hot = h.pointer.is_some_and(|p| kr.contains(p));
                ms_key(b, kr, i, lit, hot, s);
            }
        }
    }
    let x = keys.right() - 0.5 * b.px();
    b.vline(x, keys.top(), keys.bottom(), b.px(), room.divider);
}

#[allow(clippy::too_many_arguments)]
fn header(
    b: &mut Brush,
    axis: &Axis,
    lane: usize,
    r: Rect,
    ground: Color32,
    heard: RowState,
    calm: &Calm,
    s: &Style,
) {
    let t = &s.t;
    let cy = r.center().y;
    let group = axis.group(lane);
    // The family's mark.
    let mark = Rect::from_center_size(
        pos2(r.left() + s.s(7.5), cy),
        vec2(s.s(3.0), r.height() * 0.6),
    );
    let mark_c = calm.set.row_mark(axis.family(lane));
    let mark_c = if heard.silent {
        mix(mark_c, ground, 0.55)
    } else {
        mark_c
    };
    b.rrect(b.snap_rect(mark), s.r(1.5), Fill::Solid(mark_c));
    if r.height() < 9.0 {
        return;
    }
    let dim = ensure_contrast(t.text_dim, ground, 4.5);
    if group.is_some_and(|g| g.folds()) {
        let open = group.is_some_and(|g| g.kind == LaneKind::Head);
        let h = (r.height() * 0.25).min(s.s(3.5));
        crate::views::drum_grid_paint::chevron(b, pos2(r.left() + s.s(18.0), cy), h, open, dim, s);
    }
    let left = r.left() + s.s(name_x(axis, lane));
    let chips = group.map_or(0, |g| g.legend.len()) as f32;
    let head = axis.is_head(lane);
    let keys_w = if ms_rects(r, s).is_some() && !head {
        s.s(MS_W)
    } else {
        s.s(6.0)
    };
    let chips_w = if chips > 0.0 {
        s.s(CHIP_GAP + chips * CHIP_STEP)
    } else {
        0.0
    };
    let right = (r.right() - keys_w - chips_w).max(left);
    let ink = if heard.silent { dim } else { t.text };
    let tx = Text::new(axis.name_ref(lane), name_role(axis, lane), ink)
        .caps(false)
        .align(Align2::LEFT_CENTER)
        .policy(Policy::Elide(Elide::Middle));
    let box_r = Rect::from_min_max(pos2(left, r.top()), pos2(right, r.bottom()));
    let painted = text::paint(b, box_r, &tx, s.tk());
    if let (Some(p), Some(g)) = (painted, group) {
        let mut x = p.rect.right() + s.s(CHIP_GAP);
        // The foot last, as a drummer reads a hi-hat's: open, then its pedal.
        let foot = |id: &String| id == "pedal";
        let marks = || g.legend_ids.iter().zip(&g.legend);
        let hands = marks().filter(|(id, _)| !foot(id));
        for (id, mark) in hands.chain(marks().filter(|(id, _)| foot(id))) {
            let cell = Rect::from_center_size(
                pos2(x + s.s(CHIP * 0.5), cy),
                vec2(s.s(CHIP), s.s(CHIP).min(r.height())),
            );
            stroke_glyph(b, cell, id, mark, dim, s);
            x += s.s(CHIP_STEP);
        }
    }
}

/// A row's M or S: a small well at rest, filled while it holds.
fn ms_key(b: &mut Brush, r: Rect, which: usize, lit: bool, hot: bool, s: &Style) {
    let t = &s.t;
    b.register(r, "drum_row_key", &[Tok::Well, Tok::Text], &[]);
    let r = b.snap_rect(r);
    let edge = crate::views::room::Room::of(t).edge;
    let fill = match (lit, which) {
        (true, 0) => crate::views::owner_look::mute_fill(t.text_dim, t.highlight),
        (true, _) => t.led,
        (false, _) if hot => mix(t.well, t.text, 0.08),
        _ => t.well,
    };
    b.rrect(r, s.r(3.0), Fill::Solid(if lit { fill } else { edge }));
    b.rrect(r.shrink(b.px()), s.r(2.0), Fill::Solid(fill));
    let ink = match (lit, hot) {
        (true, _) => crate::kit::color::on_fill(fill),
        (_, true) => t.text,
        _ => ensure_contrast(t.text_dim, t.well, 4.5),
    };
    let word = if which == 0 { "M" } else { "S" };
    let tx = Text::new(word, Role::Micro, ink).align(Align2::CENTER_CENTER);
    let _ = text::paint(b, r, &tx, s.tk());
}

/// A stroke's glyph in a header: the open hi-hat's ring, its pedal, a rim's arc… and, for a
/// stroke with no drawing of its own, its short mark.
pub fn stroke_glyph(b: &mut Brush, cell: Rect, id: &str, mark: &str, ink: Color32, s: &Style) {
    let c = cell.center();
    let k = cell.width() / CHIP;
    let w = 1.4 * k;
    let p = |x: f32, y: f32| pos2(c.x + (x - 7.0) * k, c.y + (y - 7.0) * k);
    let deg = |a: f32| a.to_radians();
    match id {
        "open" => b.circle_stroke(c, 4.0 * k, w, ink),
        "half" => {
            b.circle_stroke(c, 4.0 * k, w, ink);
            b.segment(p(7.0, 3.0), p(7.0, 11.0), w, ink, false);
        }
        "pedal" | "splash" => {
            b.segment(p(3.0, 11.0), p(11.0, 11.0), w, ink, false);
            b.segment(p(7.0, 11.0), p(7.0, 4.0), w, ink, false);
            if id == "splash" {
                b.segment(p(4.0, 5.5), p(5.5, 4.0), w, ink, true);
                b.segment(p(10.0, 5.5), p(8.5, 4.0), w, ink, true);
            }
        }
        "rimshot" => {
            b.arc(c, 4.5 * k, deg(200.0), deg(340.0), w, ink, false);
            b.dot(c, 1.4 * k, ink);
        }
        "sidestick" | "rimclick" | "rim" => {
            b.arc(c, 4.5 * k, deg(200.0), deg(340.0), w, ink, false);
            b.segment(p(4.0, 9.0), p(10.0, 9.0), w, ink, true);
        }
        "bell" => {
            b.arc(p(7.0, 9.0), 4.0 * k, deg(180.0), deg(360.0), w, ink, false);
            b.segment(p(2.0, 9.0), p(12.0, 9.0), w, ink, false);
        }
        "edge" => b.arc(p(7.0, 4.0), 4.5 * k, deg(25.0), deg(155.0), w, ink, false),
        "choke" | "mute" => {
            b.segment(p(4.0, 4.0), p(10.0, 10.0), w, ink, true);
            b.segment(p(4.0, 10.0), p(10.0, 4.0), w, ink, true);
        }
        "flam" => crate::views::drum_grid_paint::grace_sign(b, c, 11.0 * k, 1, ink),
        "drag" => crate::views::drum_grid_paint::grace_sign(b, c, 11.0 * k, 2, ink),
        "roll" | "buzz" | "press" => super::glyph::mark(
            b,
            c,
            10.0 * k,
            cantus_core::play_profile::Glyph::Slashes,
            ink,
        ),
        _ => {
            let tx = Text::new(mark, Role::Micro, ink)
                .caps(false)
                .align(Align2::CENTER_CENTER)
                .policy(Policy::Elide(Elide::End));
            let _ = text::paint(b, cell.expand2(vec2(1.0 * k, 0.0)), &tx, s.tk());
        }
    }
}

// ---- the corner, the feel column ------------------------------------------------------

/// The corner's *Rows* word and its well, at the left of `corner`.
pub fn corner_cells(corner: Rect, s: &Style) -> (Rect, Rect) {
    let well = Rect::from_min_size(
        pos2(corner.left() + s.s(48.0), corner.center().y - s.s(9.0)),
        vec2(s.s(28.0), s.s(18.0)),
    );
    let label = Rect::from_min_max(
        pos2(corner.left() + s.s(12.0), corner.top()),
        pos2(well.left() - s.s(4.0), corner.bottom()),
    );
    (well, label)
}

/// The corner over the headers: how many rows the grid shows; a click on the number opens
/// their heights, as the keyboard's.
pub fn corner(b: &mut Brush, corner: Rect, rows: usize, hover: bool, s: &Style) {
    let t = &s.t;
    let room = Room::of(s);
    let corner = b.snap_rect(corner);
    b.register(corner, "rows_corner", &[Tok::Panel, Tok::ValuePill], &[]);
    b.rect(corner, Fill::Solid(t.panel));
    let y = corner.bottom() - 0.5 * b.px();
    b.hline(corner.left(), corner.right(), y, b.px(), room.divider);
    let (well, label) = corner_cells(corner, s);
    let face = if hover {
        mix(t.value_pill, t.text, 0.06)
    } else {
        t.value_pill
    };
    b.rrect(b.snap_rect(well), s.r(3.0), Fill::Solid(face));
    let mut digits = crate::views::clips_chrome::Digits::default();
    let tx = Text::new(digits.fmt(rows as i64), Role::Value, t.text).align(Align2::RIGHT_CENTER);
    let _ = text::paint(b, well.shrink2(vec2(s.s(4.0), 0.0)), &tx, s.tk());
    let tx = Text::key("pianoroll.rows", Role::Label, t.text_dim)
        .caps(false)
        .align(Align2::LEFT_CENTER);
    if label.width() >= text::measure(b.ctx(), &tx, s.tk()).x {
        let _ = text::paint(b, label, &tx, s.tk());
    }
}

/// The feel column: one, «Swing · Hum.», with a value only where one is set.
#[allow(clippy::too_many_arguments)]
pub fn feel(
    b: &mut Brush,
    col: Rect,
    head: Rect,
    feel: Option<&DrumFeel>,
    axis: &Axis,
    rows: &[(usize, Rect)],
    chosen: Option<usize>,
    hover: Option<Pos2>,
    open: Option<usize>,
    s: &Style,
) {
    let t = &s.t;
    let room = Room::of(s);
    let (col, head) = (b.snap_rect(col), b.snap_rect(head));
    b.register(col, "drum_feel", &[Tok::Panel, Tok::ValuePill], &[]);
    b.rect(col, Fill::Solid(room.recess));
    b.rect(head, Fill::Solid(t.panel));
    let y = head.bottom() - 0.5 * b.px();
    b.hline(head.left(), head.right(), y, b.px(), room.divider);
    let tx = Text::key("drum_look.feel", Role::Micro, room.soft)
        .align(Align2::LEFT_CENTER)
        .policy(Policy::Elide(Elide::End));
    let hr = Rect::from_min_max(pos2(head.left() + s.s(4.0), head.top()), head.max);
    let _ = text::paint(b, hr, &tx, s.tk());
    for (lane, r) in rows {
        let r = b.snap_rect(*r);
        let mut ground = room.recess;
        if chosen == Some(*lane) {
            ground = room.chosen(ground);
            b.rect(r, Fill::Solid(ground));
        }
        b.hline(
            r.left(),
            r.right(),
            r.bottom() - 0.5 * b.px(),
            b.px(),
            t.grid,
        );
        let keys = crate::views::drum_grid_feel::lane_keys(axis, *lane);
        let Some(first) = keys.first().filter(|_| r.height() >= s.s(11.0)) else {
            continue; // an unfolded piece's head: its strokes have their own rows
        };
        let (swing, human) = crate::views::drum_grid_feel::words(feel.and_then(|f| f.row(*first)));
        let hot = hover.is_some_and(|p| r.contains(p)) || open == Some(*lane);
        let (value, kind) = match (swing, human) {
            (Some(a), None) => (a, "drum_look.feel.swing"),
            (None, Some(h)) => (h, "drum_look.feel.hum"),
            (Some(a), Some(h)) => {
                // Both: the swing and the timing; the card says them whole.
                let h = h.split(" \u{b7} ").next().unwrap_or("").to_string();
                (format!("{a} \u{b7} {h}"), "drum_look.feel")
            }
            (None, None) if hot => (crate::i18n::t("drummer.row.none"), ""),
            (None, None) => continue,
        };
        let ph = (r.height() - s.s(2.0)).min(s.s(20.0));
        let captioned = !kind.is_empty() && r.height() >= s.s(32.0);
        // The caption stays in its row: on a row under 40 points the pill rises to make room.
        let foot = (r.center().y + ph * 0.5).min(if captioned {
            r.bottom() - s.s(10.0)
        } else {
            r.bottom()
        });
        let pill = Rect::from_center_size(
            pos2(r.center().x, foot - ph * 0.5),
            vec2(s.s(FEEL_W - 12.0), ph),
        );
        let face = if hot {
            mix(t.value_pill, t.text, 0.06)
        } else {
            t.value_pill
        };
        b.rrect(b.snap_rect(pill), s.r(3.0), Fill::Solid(face));
        if open == Some(*lane) {
            b.rrect_stroke(b.snap_rect(pill), s.r(3.0), b.px(), t.highlight);
        }
        let tx = Text::new(&value, Role::Value, t.value_pill_text)
            .align(Align2::CENTER_CENTER)
            .policy(Policy::Elide(Elide::End));
        let _ = text::paint(b, pill.shrink2(vec2(s.s(2.0), 0.0)), &tx, s.tk());
        if captioned {
            let below = Rect::from_min_max(
                pos2(pill.left(), pill.bottom()),
                pos2(pill.right(), r.bottom()),
            );
            let ink = ensure_contrast(room.soft, ground, 4.5);
            let tx = Text::key(kind, Role::Micro, ink).align(Align2::CENTER_CENTER);
            let _ = text::paint(b, below, &tx, s.tk());
        }
    }
    let x = col.right() - 0.5 * b.px();
    b.vline(x, head.top(), col.bottom(), b.px(), room.divider);
}

// ---- the grid and its ruler -----------------------------------------------------------

/// The grid: one ground, the beats shaded by turns, the chosen row's band, the rows' and the
/// beats' lines, and the veil over what lies outside the clip.
#[allow(clippy::too_many_arguments)]
pub(in crate::views::piano_roll) fn grid(
    b: &mut Brush,
    app: &CantusApp,
    geo: &Geo<'_>,
    clip: &Clip,
    grid_ticks: Ticks,
    calm: &Calm,
    lit: Option<usize>,
    s: &Style,
) {
    let t = &s.t;
    let room = Room::of(s);
    let g = b.snap_rect(geo.grid);
    b.register(
        g,
        "drum_grid",
        &[
            Tok::RowWhite,
            Tok::RowBlack,
            Tok::Grid,
            Tok::GridStrong,
            Tok::GridBar,
        ],
        &[],
    );
    b.rect(g, Fill::Solid(t.row_white));
    let map = crate::views::bars::map(app.project());
    let one = map.is_one_metre();
    let ts = app.project().time_signature;
    let (bar, beat) = (ts.ticks_per_bar(), ts.ticks_per_beat());
    let last = beats_to_ticks(geo.beats(g.right()));
    // Every other beat of a bar (every other bar, once a beat is too narrow to tell).
    let beat_px = ticks_to_beats(beat) * geo.px_per_beat;
    let (unit, of) = if beat_px >= s.s(8.0) {
        (beat, (bar.0 / beat.0.max(1)).max(1))
    } else {
        (bar, 2)
    };
    if one && ticks_to_beats(unit) * geo.px_per_beat >= s.s(8.0) {
        let mut tick = beats_to_ticks(geo.beats(g.left()).max(0.0)).snap_floor(unit);
        while tick <= last {
            if (tick.0 / unit.0.max(1)).rem_euclid(of) % 2 == 1 {
                let r = Rect::from_min_max(
                    pos2(geo.x(ticks_to_beats(tick)).max(g.left()), g.top()),
                    pos2(
                        geo.x(ticks_to_beats(tick + unit)).min(g.right()),
                        g.bottom(),
                    ),
                );
                b.rect(b.snap_rect(r), Fill::Solid(t.row_black));
            }
            tick += unit;
        }
    }
    crate::kit::light::ambient(b, g, t);
    if one {
        let mut step = grid_ticks.max(Ticks(1));
        while ticks_to_beats(step) * geo.px_per_beat < 6.0 {
            step = step * 2;
        }
        let mut tick = beats_to_ticks(geo.beats(g.left()).max(0.0)).snap_floor(step);
        while tick <= last {
            let c = if tick.0 % bar.0 == 0 {
                t.grid_bar
            } else if tick.0 % beat.0 == 0 {
                t.grid_strong
            } else {
                t.grid
            };
            b.vline(geo.x(ticks_to_beats(tick)), g.top(), g.bottom(), b.px(), c);
            tick += step;
        }
    } else {
        paint::ladder(b, app, geo, g, clip, grid_ticks, s);
    }
    let bands = geo.lane_bands(g.left(), g.right());
    for (lane, r) in &bands {
        let r = b.snap_rect(*r);
        if calm.chosen == Some(*lane) {
            b.rect(r, Fill::Solid(room.tint));
        } else if lit == Some(*lane) {
            b.rect(r, Fill::Solid(with_alpha(t.selection, 0.06)));
        }
        if geo.axis.is_head(*lane) {
            b.rect(r, Fill::Solid(with_alpha(t.panel, 0.65)));
        }
        let y = r.bottom() - 0.5 * b.px();
        b.hline(g.left(), g.right(), y, b.px(), t.grid);
    }
    // Before and after the clip's content, as the keyboard's grid veils it.
    let veil = paint::GridInk::of(s).veil;
    let window = clip.period().map_or(clip.length, |p| p.min(clip.length));
    let start = geo.x(ticks_to_beats(clip.content_start()));
    let end = geo.x(ticks_to_beats(clip.content_start() + window));
    for (l, r) in [(g.left(), start), (end, g.right())] {
        if r > l && l < g.right() && r > g.left() {
            let v = Rect::from_min_max(
                pos2(l.max(g.left()), g.top()),
                pos2(r.min(g.right()), g.bottom()),
            );
            b.rect(b.snap_rect(v), Fill::Solid(veil));
        }
    }
}

/// The ruler: the bars' numbers in the text's ink, the beats' in the placeholder's, a tick
/// under each, the playhead a line through it. `rect` the ruler under its scroll bar.
#[allow(clippy::too_many_arguments)]
pub(in crate::views::piano_roll) fn ruler(
    b: &mut Brush,
    app: &CantusApp,
    geo: &Geo<'_>,
    rect: Rect,
    clip: &Clip,
    playhead: Option<f32>,
    s: &Style,
) {
    let t = &s.t;
    let room = Room::of(s);
    let map = crate::views::bars::map(app.project());
    if !map.is_one_metre() {
        paint::ruler(b, app, geo, rect, clip, playhead, s);
        return;
    }
    let rect = b.snap_rect(rect);
    b.register(
        rect,
        "piano_ruler",
        &[Tok::Panel, Tok::Text, Tok::Placeholder, Tok::Playhead],
        &[],
    );
    b.rect(rect, Fill::Solid(t.panel));
    let foot = rect.bottom() - 0.5 * b.px();
    b.hline(rect.left(), rect.right(), foot, b.px(), room.divider);
    let ts = app.project().time_signature;
    let (bar, beat) = (ts.ticks_per_bar(), ts.ticks_per_beat());
    let bar_px = ticks_to_beats(bar) * geo.px_per_beat;
    let mut per = 1i64;
    while bar_px * (per as f32) < super::RULER_LABEL_GAP * s.k {
        per *= 2;
    }
    let to_timeline = clip.start - clip.offset;
    let last = beats_to_ticks(geo.beats(rect.right()));
    let left = beats_to_ticks(geo.beats(rect.left()).max(0.0));
    let line = Rect::from_min_max(rect.min, pos2(rect.right(), rect.top() + s.s(13.0)));
    let mut digits = crate::views::clips_chrome::Digits::default();
    let beat_px = ticks_to_beats(beat) * geo.px_per_beat;
    if beat_px >= s.s(6.0) {
        let mut tick = left.snap_floor(beat);
        while tick <= last {
            if tick.0 % bar.0 != 0 {
                let x = geo.x(ticks_to_beats(tick));
                b.vline(
                    x,
                    rect.bottom() - s.s(10.0),
                    rect.bottom(),
                    b.px(),
                    t.grid_bar,
                );
                if beat_px >= s.s(34.0) {
                    let (n, bt, _) = ts.bbt(tick + to_timeline);
                    let tx = Text::new(digits.fmt_pair(n, bt), Role::Label, room.soft)
                        .caps(false)
                        .align(Align2::LEFT_CENTER);
                    let lr = Rect::from_min_max(
                        pos2(x + s.s(4.0), line.top()),
                        pos2(x + beat_px - 2.0, line.bottom()),
                    );
                    let _ = text::paint(b, lr, &tx, s.tk());
                }
            }
            tick += beat;
        }
    }
    let step = bar * per;
    let mut tick = (left + to_timeline).snap_floor(step) - to_timeline;
    while tick <= last {
        let x = geo.x(ticks_to_beats(tick));
        let (n, _, _) = ts.bbt(tick + to_timeline);
        b.vline(
            x,
            rect.bottom() - s.s(16.0),
            rect.bottom(),
            b.px(),
            room.soft,
        );
        let tx = Text::new(digits.fmt(n), Role::Label, t.text)
            .caps(false)
            .align(Align2::LEFT_CENTER);
        let lr = Rect::from_min_max(
            pos2(x + s.s(4.0), line.top()),
            pos2(x + bar_px * per as f32 - 2.0, line.bottom()),
        );
        let _ = text::paint(b, lr, &tx, s.tk());
        tick += step;
    }
    if let Some(x) = playhead.filter(|x| *x >= rect.left() && *x <= rect.right()) {
        b.vline(x, rect.top(), rect.bottom(), 2.0 * s.k, t.playhead);
    }
}

/// The splitter over the lanes: the board's dark seam with its three dots.
pub fn splitter(b: &mut Brush, r: Rect, hot: bool, s: &Style) {
    let room = Room::of(s);
    b.register(r, "splitter", &[Tok::Panel], &[]);
    let r = b.snap_rect(r);
    b.rect(r, Fill::Solid(if hot { s.t.focus } else { room.divider }));
    let ink = ensure_contrast(s.t.placeholder, room.divider, 3.0);
    for i in -1..=1 {
        let c = pos2(r.center().x + i as f32 * s.s(6.0), r.center().y);
        b.circle(c, s.s(1.0), Fill::Solid(ink));
    }
}
