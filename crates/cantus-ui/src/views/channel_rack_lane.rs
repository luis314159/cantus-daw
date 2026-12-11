//! A lane under a row of the rack (round 48, ADR 0187; idea RB1): a bar a lit step, drawn
//! and dragged in place — the steps' velocity, or their release. Alt+click on a key opens
//! it and closes it (so does the arrow on the key under the pointer); several rows may have
//! theirs open at once. A lane is how the rack is being looked at, not the song's: it is
//! not saved.

use super::calm::{self, Scene};
use super::{chrome, Frame, Pattern, RackGeometry, RackRow, RowKind};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::hint::{self, Caps};
use crate::kit::menu::{Check, Item};
use crate::kit::text::{self, Elide, Policy, Role, Src, Text};
use crate::kit::{self, Brush, Fill, Style};
use cantus_core::{Command, MergeKey, Note, Pitch, Ticks, TrackId};
use egui::{pos2, vec2, Align2, PointerButton, Rect, Sense};

/// A lane's height at 100 %.
pub(super) const H: f32 = 40.0;
/// Its line from its top, the tallest bar over it, a bar's width.
const BASE: f32 = 33.0;
const TALL: f32 = 26.0;
const BAR: f32 = 10.0;
/// The velocity a step is drawn at by hand: what a bar shows no number for.
const VELOCITY: u8 = 100;
/// The most steps on screen at once.
const MOST: usize = 2048;

/// What a lane edits.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Velocity,
    Release,
}

impl Kind {
    pub const ALL: [Kind; 2] = [Kind::Velocity, Kind::Release];

    pub fn name_key(self) -> &'static str {
        match self {
            Kind::Velocity => "rack_look.lane.velocity",
            Kind::Release => "rack_look.lane.release",
        }
    }

    fn of(self, n: &Note) -> u8 {
        match self {
            Kind::Velocity => n.velocity,
            Kind::Release => n.release,
        }
    }

    /// What a note drawn by hand has.
    fn default_value(self) -> u8 {
        match self {
            Kind::Velocity => VELOCITY,
            Kind::Release => 0,
        }
    }
}

/// The row a lane belongs to: its track, and a kit's pad by its pitch.
pub type Of = (TrackId, Option<Pitch>);

/// Open a row's lane on its velocities, or close it.
pub(super) fn toggle(app: &mut CantusApp, of: Of) {
    let before = app.rack.lanes.len();
    app.rack.lanes.retain(|(o, _)| *o != of);
    if app.rack.lanes.len() == before {
        app.rack.lanes.push((of, Kind::Velocity));
    }
}

/// Whether a row's lane is open, and on what.
pub(super) fn open(app: &CantusApp, of: Of) -> Option<Kind> {
    let found = app.rack.lanes.iter().find(|(o, _)| *o == of);
    found.map(|(_, k)| *k)
}

/// The lane of a laid-out row, if it has one.
fn of_row(app: &CantusApp, axes: &[super::Axis], row: &RackRow) -> Option<(Of, Kind)> {
    let track = app.project().tracks.get(row.track)?;
    let pitch = match row.kind {
        RowKind::Track => None,
        RowKind::Pad => Some(axes.get(row.track)?.pitch(row.lane?)),
    };
    let of = (track.id, pitch);
    open(app, of).map(|k| (of, k))
}

/// The line a lane's bars stand on, and the height of the tallest.
fn measures(lane: Rect) -> (f32, f32) {
    let k = lane.height() / H;
    (lane.top() + BASE * k, TALL * k)
}

/// The bars of a row's lane.
pub(super) fn bars(
    b: &mut Brush,
    sc: &Scene<'_>,
    ri: usize,
    lane: Rect,
    (first, last): (usize, usize),
    at: &mut Vec<Ticks>,
    s: &Style,
) {
    let row = sc.geo.rows[ri];
    let (Some((_, kind)), Some(track)) = (
        of_row(sc.app, sc.axes, &row),
        sc.app.project().tracks.get(row.track),
    ) else {
        return;
    };
    let last = last.min(first + MOST);
    if last <= first {
        return;
    }
    let (base, tall) = measures(lane);
    let base = b.snap(base);
    b.hline(
        sc.cap(ri, first).left(),
        sc.cap(ri, last - 1).right(),
        base + 0.5 * b.px(),
        b.px(),
        sc.d.lane_base,
    );
    // Each step's value, 0 for none: the loudest of its notes.
    let mut values = [0u16; MOST];
    if let Some(clip) = sc.pattern.clip_on(track) {
        let pitch = super::shown_pitch(sc.app, sc.axes, sc.pattern, &row);
        let notes = clip.notes.iter();
        for n in notes.filter(|n| pitch.is_none_or(|p| p == n.pitch)) {
            clip.timeline_positions(n.start, at);
            for on in at.iter().copied() {
                let step = sc.pattern.index_of(on).filter(|i| *i >= first && *i < last);
                if let Some(v) = step.and_then(|i| values.get_mut(i - first)) {
                    *v = (*v).max(u16::from(kind.of(n)) + 1);
                }
            }
        }
    }
    let mut digits = chrome::Digits::default();
    for i in 0..last - first {
        let Some(value) = values[i].checked_sub(1) else {
            continue;
        };
        let cap = sc.cap(ri, first + i);
        let w = s.s(BAR).min(cap.width());
        let h = (tall * f32::from(value) / 127.0).max(s.s(2.0));
        let x = b.snap(cap.center().x - w * 0.5);
        let bar = Rect::from_min_max(pos2(x, base - h), pos2(x + w, base));
        let full = value >= u16::from(VELOCITY);
        let ink = if full { sc.d.lane_full } else { sc.d.lane_low };
        b.rect(b.snap_rect(bar), Fill::Solid(ink));
        // Its number: under the hand; at rest where it is not a fresh step's and the next
        // step leaves it room.
        let held = sc.app.rack.lane_hover == Some((ri, first + i));
        let room = i + 1 >= last - first || values[i + 1] == 0;
        let told = !full && value != u16::from(kind.default_value()) && room;
        if held || (told && sc.caps.step_w() >= 20.0) {
            let tx = Text::new(digits.fmt(i64::from(value)), Role::Label, sc.d.lane_ink)
                .align(Align2::LEFT_BOTTOM)
                .policy(Policy::Elide(Elide::End));
            let small = s.tk() * 10.0 / 11.0;
            let tw = text::measure(b.ctx(), &tx, small).x;
            let left = bar.right() + s.s(2.0);
            let y = (base - s.s(1.0))
                .min(bar.top() + s.s(12.0))
                .max(lane.top() + s.s(14.0));
            let r = Rect::from_min_max(pos2(left, y - s.s(12.0)), pos2(left + tw + 1.0, y));
            if held && !room {
                // Over the next bar: on the lane's own ground.
                b.rrect(r.expand2(vec2(1.0, 0.0)), s.r(2.0), Fill::Solid(sc.d.lane));
            }
            let _ = text::paint(b, r, &tx, small);
        }
    }
}

/// The lanes' own controls: what each edits, at its left, and the drag over its bars.
pub(super) fn show(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    f: &Frame,
    geo: &RackGeometry,
    pattern: Pattern,
    s: &Style,
) {
    app.rack.lane_hover = None;
    app.rack.lane_rects.clear();
    for (ri, row) in geo.rows.iter().enumerate() {
        if row.lane_h <= 0.0 {
            continue;
        }
        let y0 = row.top + row.height;
        let axes = std::mem::take(&mut app.rack.scratch.axes);
        let found = of_row(app, &axes, row);
        app.rack.scratch.axes = axes;
        let Some((of, kind)) = found else {
            continue;
        };
        let head = Rect::from_min_max(
            pos2(f.channels.left(), y0),
            pos2(f.channels.right(), y0 + row.lane_h),
        );
        let lane = Rect::from_min_max(
            pos2(f.grid.left(), y0),
            pos2(f.grid.right(), y0 + row.lane_h),
        );
        if lane.bottom() <= f.grid.top() || lane.top() >= f.grid.bottom() {
            continue;
        }
        app.rack.lane_rects.push((of, lane));
        chooser(app, ui, head, f.channels, of, kind, s);
        drag(app, ui, lane, f.grid, geo, pattern, (ri, of, kind));
    }
}

/// «Lane  Velocity ▾», under the key.
fn chooser(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    head: Rect,
    column: Rect,
    of: Of,
    kind: Kind,
    s: &Style,
) {
    let d = kit::desk_tokens::of(&s.t);
    let (label, value) = (t("rack_look.lane"), t(kind.name_key()));
    let w = super::head::unit_width(ui.ctx(), &label, &value, true, s);
    // Under its row's key: a pad's stands further in.
    let x = s.s(if of.1.is_some() { 116.0 } else { 100.0 });
    let r = Rect::from_min_size(
        pos2(head.left() + x, head.center().y - s.s(10.0)),
        vec2(w.min(head.width() - x - s.s(4.0)), s.s(20.0)),
    );
    let hot = r.expand2(vec2(s.s(4.0), 0.0)).intersect(column);
    let resp = ui.interact(
        hot,
        ui.id().with(("rack-lane-kind", of.0 .0, of.1)),
        Sense::click(),
    );
    kit::with_brush(&ui.painter().with_clip_rect(column), |b| {
        let inks = (d.lane_ink, d.lane_text);
        super::head::unit(b, r, (&label, &value), resp.hovered(), true, inks, s);
        if !resp.hovered() {
            // Its arrow at rest too: nothing else says that the word is a choice.
            calm::arrow(b, pos2(r.right() - s.s(5.0), r.center().y), true, inks.1, s);
        }
    });
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            chrome::word("rack_look.lane.tip"),
            "",
            Caps {
                menu: true,
                ..Caps::NONE
            },
        );
    }
    egui::Popup::menu(&resp)
        .frame(egui::Frame::NONE)
        .show(|ui| {
            let items = Kind::ALL.map(|k| Item::Action {
                label: Src::Key(k.name_key()),
                check: Check::Radio(k == kind),
                shortcut: None,
                submenu: false,
                enabled: true,
            });
            if let Some(i) = kit::widgets::menu_list(ui, &items, 140.0).1.clicked {
                if let Some((_, k)) = app.rack.lanes.iter_mut().find(|(o, _)| *o == of) {
                    *k = Kind::ALL[i];
                }
                ui.close();
            }
        });
}

/// A press or a drag over the bars: each step it passes takes the pointer's height; the
/// right button gives back a fresh step's value.
fn drag(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    lane: Rect,
    grid: Rect,
    geo: &RackGeometry,
    pattern: Pattern,
    (ri, of, kind): (usize, Of, Kind),
) {
    let seen = lane.intersect(grid);
    let id = ui.id().with(("rack-lane", of.0 .0, of.1));
    let resp = ui.interact(seen, id, Sense::click_and_drag());
    let at = resp.interact_pointer_pos().or(resp.hover_pos());
    let step = at.and_then(|p| geo.step_at(p.x));
    if resp.hovered() || resp.dragged() {
        app.rack.lane_hover = step.map(|i| (ri, i));
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            chrome::word("rack_look.lane.hint"),
            "",
            Caps::NONE,
        );
    }
    // The two buttons that draw, and no other: the middle one scrolls the list.
    let draws = [PointerButton::Primary, PointerButton::Secondary];
    let pressed = resp.is_pointer_button_down_on()
        && ui.input(|i| draws.iter().any(|b| i.pointer.button_down(*b)));
    if pressed && ui.input(|i| draws.iter().any(|b| i.pointer.button_pressed(*b))) {
        app.focus_piano_roll();
        app.rack.stroke += 1;
        app.rack.lane_last = None;
        // What the row's steps are now, to the end of the stroke: a melodic row's note is
        // the lowest it plays, which the stroke itself (or a take) may change.
        app.rack.lane_pitch = geo
            .rows
            .get(ri)
            .and_then(|r| super::row_pitch(app, &pattern, r));
    }
    let drawn = pressed || draws.iter().any(|b| resp.dragged_by(*b));
    if let (true, Some(p), Some(step)) = (drawn, at, step) {
        let (base, tall) = measures(lane);
        let back =
            resp.dragged_by(PointerButton::Secondary) || ui.input(|i| i.pointer.secondary_down());
        let value = if back {
            kind.default_value()
        } else {
            (((base - p.y) / tall).clamp(0.0, 1.0) * 127.0).round() as u8
        };
        // Every step between the last one and this, along the line the hand drew.
        let from = app.rack.lane_last.unwrap_or((step, value));
        let (a, z) = (from.0.min(step), from.0.max(step));
        for i in a..=z {
            let v = if from.0 == step {
                value
            } else {
                let f = (i as f32 - from.0 as f32) / (step as f32 - from.0 as f32);
                (f32::from(from.1) + (f32::from(value) - f32::from(from.1)) * f).round() as u8
            };
            set(app, geo, &pattern, (ri, i), kind, v);
        }
        app.rack.lane_last = Some((step, value));
    }
    if resp.drag_stopped() || resp.clicked() || resp.secondary_clicked() {
        app.rack.lane_last = None;
        app.end_gesture();
    }
}

/// Give a step's notes a value: the loudest takes it, a chord keeps its notes' distances.
fn set(
    app: &mut CantusApp,
    geo: &RackGeometry,
    pattern: &Pattern,
    (ri, step): (usize, usize),
    kind: Kind,
    value: u8,
) {
    let Some(pitch) = app.rack.lane_pitch else {
        return;
    };
    let Some((track, clip, ids)) = super::step_notes_of(app, geo, pattern, (ri, pitch), step)
    else {
        return;
    };
    let Some(c) = app.project().track(track).and_then(|t| t.clip(clip)) else {
        return;
    };
    let these = || c.notes.iter().filter(|n| ids.contains(&n.id));
    let Some(most) = these().map(|n| kind.of(n)).max() else {
        return;
    };
    let value = match kind {
        Kind::Velocity => value.max(1),
        Kind::Release => value,
    };
    if most == value {
        return;
    }
    let by = i32::from(value) - i32::from(most);
    let notes: Vec<Note> = these()
        .map(|n| {
            let mut n = n.clone();
            match kind {
                Kind::Velocity => n.velocity = (i32::from(n.velocity) + by).clamp(1, 127) as u8,
                Kind::Release => n.release = value,
            }
            n
        })
        .collect();
    let key = MergeKey::of(&("rack-lane", app.rack.stroke));
    app.exec_merging(Command::SetNotes { track, clip, notes }, key);
}

/// Where a row's key is while its lane's arrow shows: Alt+click on it, or a click on the
/// arrow, opens the lane.
pub(super) fn opener(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    key: Rect,
    of: Of,
    hovered: bool,
    s: &Style,
) -> bool {
    if !hovered && open(app, of).is_none() {
        return false;
    }
    let r = calm::lane_arrow(key, s);
    let resp = ui.interact(
        r,
        ui.id().with(("rack-lane-arrow", of.0 .0, of.1)),
        Sense::click(),
    );
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            chrome::word("rack_look.lane.open"),
            "",
            Caps::NONE,
        );
    }
    if resp.clicked() {
        toggle(app, of);
        return true;
    }
    false
}
