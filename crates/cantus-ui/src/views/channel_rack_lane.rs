//! A lane under a row of the rack (round 48, ADR 0187; idea RB1): a bar a lit step, drawn
//! and dragged in place — the steps' velocity or release, or (r48:motor, ADR 0188) their
//! chance, repeats, pan and fine pitch. Alt+click on a key opens
//! it and closes it (so does the arrow on the key under the pointer); several rows may have
//! theirs open at once. A lane is how the rack is being looked at, not the song's: it is
//! not saved.

use super::calm::{self, Scene};
use super::{chrome, Frame, Pattern, RackGeometry, RackRow, RowKind};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::hint::{self, Caps};
use crate::kit::menu::{Check, Item};
use crate::kit::popup_fit::PopupFit as _; // r51:window — issue #6
use crate::kit::text::{self, Elide, Policy, Role, Src, Text};
use crate::kit::{self, Brush, Fill, Style};
use cantus_core::note_step::{self, StepProp};
use cantus_core::{Command, MergeKey, Note, Pitch, Project, Ticks, TrackId};
use egui::{pos2, vec2, Align2, PointerButton, Rect, Sense};

/// A lane's height at 100 %.
pub(super) const H: f32 = 40.0;
/// Its line from its top, the tallest bar over it, a bar's width.
const BASE: f32 = 33.0;
const TALL: f32 = 26.0;
const BAR: f32 = 10.0;
/// The velocity a step is drawn at by hand: what a bar shows no number for.
const VELOCITY: i32 = 100;
/// The most steps on screen at once.
const MOST: usize = 2048;

/// What a lane edits.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Kind {
    #[default]
    Velocity,
    /// r48:motor — its chance, its repeats, its pan or its fine pitch.
    Step(StepProp),
    Release,
}

impl Kind {
    pub const ALL: [Kind; 6] = [
        Kind::Velocity,
        Kind::Step(StepProp::Chance),
        Kind::Step(StepProp::Repeat),
        Kind::Step(StepProp::Pan),
        Kind::Step(StepProp::Fine),
        Kind::Release,
    ];

    pub fn name_key(self) -> &'static str {
        match self {
            Kind::Velocity => "rack_look.lane.velocity",
            Kind::Step(p) => prop_key(p),
            Kind::Release => "rack_look.lane.release",
        }
    }

    /// Whether a track's instrument plays it: the ones its chooser offers.
    pub fn plays_on(self, project: &Project, track: TrackId) -> bool {
        match self {
            Kind::Step(p) => project.track(track).is_some_and(|t| p.plays_on(project, t)),
            _ => true,
        }
    }

    fn of(self, n: &Note) -> i32 {
        match self {
            Kind::Velocity => i32::from(n.velocity),
            Kind::Step(p) => n.step.unwrap_or_default().get(p),
            Kind::Release => i32::from(n.release),
        }
    }

    /// What a note drawn by hand has.
    fn default_value(self) -> i32 {
        match self {
            Kind::Velocity => VELOCITY,
            Kind::Step(p) => p.rest(),
            Kind::Release => 0,
        }
    }

    /// The least and the most it is drawn at.
    fn range(self) -> (i32, i32) {
        match self {
            Kind::Velocity => (1, 127),
            Kind::Step(p) => p.range(),
            Kind::Release => (0, 127),
        }
    }

    /// Two-sided: its bars stand on the lane's middle.
    fn centred(self) -> bool {
        self.range().0 < 0
    }

    /// How far up the lane a value is (a two-sided one's rest is half way).
    fn level(self, v: i32) -> f32 {
        let hi = self.range().1 as f32;
        if self.centred() {
            0.5 + 0.5 * v as f32 / hi
        } else {
            v as f32 / hi
        }
    }

    /// The value at a height of the lane; a two-sided one's middle catches.
    fn at(self, level: f32) -> i32 {
        let (lo, hi) = self.range();
        let v = if self.centred() {
            let v = (2.0 * level - 1.0) * hi as f32;
            if v.abs() < 5.0 {
                0.0
            } else {
                v
            }
        } else {
            level * hi as f32
        };
        (v.round() as i32).clamp(lo, hi)
    }

    /// Whether a bar is drawn full: a step as loud as a fresh one or more, sure to play,
    /// or changed at all.
    fn full(self, v: i32) -> bool {
        match self {
            Kind::Velocity | Kind::Release => v >= VELOCITY,
            Kind::Step(StepProp::Chance) => v >= 100,
            Kind::Step(p) => v != p.rest(),
        }
    }

    /// Which of two notes of a step its bar shows: the loudest; of the rest, the one
    /// further from an ordinary note.
    fn shows(self, a: i32, b: i32) -> i32 {
        match self {
            Kind::Step(p) if (b - p.rest()).abs() > (a - p.rest()).abs() => b,
            Kind::Step(_) => a,
            _ => a.max(b),
        }
    }

    /// A value as its bar says it: `100`, `60 %`, `×3`, `I40`, `+12`.
    fn words(self, v: i32, out: &mut String) {
        use std::fmt::Write as _;
        out.clear();
        let _ = match self {
            Kind::Velocity | Kind::Release => write!(out, "{v}"),
            Kind::Step(p) => {
                step_words(p, v, out);
                Ok(())
            }
        };
    }
}

/// A step property's name in a lane.
pub(in crate::views) fn prop_key(p: StepProp) -> &'static str {
    match p {
        StepProp::Chance => "rack_look.lane.chance",
        StepProp::Repeat => "rack_look.lane.repeat",
        StepProp::Pan => "rack_look.lane.pan",
        StepProp::Fine => "rack_look.lane.fine",
    }
}

/// A step property's value in words: `60 %`, `×3`, `I40`, `+12`.
pub(in crate::views) fn step_words(p: StepProp, v: i32, out: &mut String) {
    use std::fmt::Write as _;
    let _ = match p {
        StepProp::Chance => write!(out, "{v} %"),
        StepProp::Repeat => write!(out, "\u{d7}{v}"),
        StepProp::Pan => {
            crate::views::inspector::sheet::pan(v as f32 / 100.0, out);
            Ok(())
        }
        StepProp::Fine if v < 0 => write!(out, "\u{2212}{}", -v),
        StepProp::Fine => write!(out, "+{v}"),
    };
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
    let kind = open(app, of)?;
    // The instrument was changed for one that does not play it: the velocities.
    let plays = kind.plays_on(app.project(), track.id);
    Some((of, if plays { kind } else { Kind::Velocity }))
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
    // What the bars stand on: the lane's foot, or its middle where they go both ways.
    let foot = if kind.centred() {
        b.snap(base - 0.5 * tall)
    } else {
        base
    };
    b.hline(
        sc.cap(ri, first).left(),
        sc.cap(ri, last - 1).right(),
        foot + 0.5 * b.px(),
        b.px(),
        sc.d.lane_base,
    );
    // Each step's value, where it has a note.
    const NONE: i16 = i16::MIN;
    let mut values = [NONE; MOST];
    if let Some(clip) = sc.pattern.clip_on(track) {
        let pitch = super::shown_pitch(sc.app, sc.axes, sc.pattern, &row);
        let notes = clip.notes.iter();
        for n in notes.filter(|n| pitch.is_none_or(|p| p == n.pitch)) {
            clip.timeline_positions(n.start, at);
            for on in at.iter().copied() {
                let step = sc.pattern.index_of(on).filter(|i| *i >= first && *i < last);
                if let Some(v) = step.and_then(|i| values.get_mut(i - first)) {
                    let own = kind.of(n);
                    let seen = *v != NONE;
                    *v = if seen {
                        kind.shows(i32::from(*v), own)
                    } else {
                        own
                    } as i16;
                }
            }
        }
    }
    let mut words = String::new();
    for i in 0..last - first {
        if values[i] == NONE {
            continue;
        }
        let value = i32::from(values[i]);
        let cap = sc.cap(ri, first + i);
        let w = s.s(BAR).min(cap.width());
        let x = b.snap(cap.center().x - w * 0.5);
        let end = base - tall * kind.level(value);
        let bar = if kind.centred() && value < 0 {
            Rect::from_min_max(pos2(x, foot), pos2(x + w, end.max(foot + s.s(2.0))))
        } else {
            Rect::from_min_max(pos2(x, end.min(foot - s.s(2.0))), pos2(x + w, foot))
        };
        let full = kind.full(value);
        let ink = if full { sc.d.lane_full } else { sc.d.lane_low };
        b.rect(b.snap_rect(bar), Fill::Solid(ink));
        // Its number: under the hand; at rest where it is not a fresh step's and the next
        // step leaves it room.
        let held = sc.app.rack.lane_hover == Some((ri, first + i));
        let room = i + 1 >= last - first || values[i + 1] == NONE;
        let quiet = full && !matches!(kind, Kind::Step(_));
        let told = !quiet && value != kind.default_value() && room;
        if held || (told && sc.caps.step_w() >= 20.0) {
            kind.words(value, &mut words);
            let tx = Text::new(&words, Role::Label, sc.d.lane_ink)
                .align(Align2::LEFT_BOTTOM)
                .policy(Policy::Elide(Elide::End));
            let small = s.tk() * 10.0 / 11.0;
            let tw = text::measure(b.ctx(), &tx, small).x;
            let left = bar.right() + s.s(2.0);
            let y = if kind.centred() {
                // On its own side of the middle line.
                let under = if value < 0 { 12.0 } else { -1.0 };
                foot + s.s(under)
            } else {
                (base - s.s(1.0))
                    .min(bar.top() + s.s(12.0))
                    .max(lane.top() + s.s(14.0))
            };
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
        .show_fit(|ui| {
            // What this channel's instrument plays, and nothing else.
            let offered = Kind::ALL.map(|k| k.plays_on(app.project(), of.0).then_some(k));
            let items = offered.iter().flatten().map(|k| Item::Action {
                label: Src::Key(k.name_key()),
                check: Check::Radio(*k == kind),
                shortcut: None,
                submenu: false,
                enabled: true,
            });
            let items: Vec<Item<'_>> = items.collect();
            if let Some(i) = kit::widgets::menu_list(ui, &items, 140.0).1.clicked {
                let picked = offered.into_iter().flatten().nth(i);
                let lane = app.rack.lanes.iter_mut().find(|(o, _)| *o == of);
                if let (Some((_, k)), Some(picked)) = (lane, picked) {
                    *k = picked;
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
            kind.at(((base - p.y) / tall).clamp(0.0, 1.0))
        };
        // Every step between the last one and this, along the line the hand drew.
        let from = app.rack.lane_last.unwrap_or((step, value));
        let (a, z) = (from.0.min(step), from.0.max(step));
        for i in a..=z {
            let v = if from.0 == step {
                value
            } else {
                let f = (i as f32 - from.0 as f32) / (step as f32 - from.0 as f32);
                (from.1 as f32 + (value - from.1) as f32 * f).round() as i32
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
    value: i32,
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
    let (lo, hi) = kind.range();
    let value = value.clamp(lo, hi);
    let key = MergeKey::of(&("rack-lane", app.rack.stroke));
    if let Kind::Step(prop) = kind {
        let values: Vec<_> = ids.iter().map(|id| (*id, value)).collect();
        if let Some(c) = note_step::command_for(app.project(), track, clip, prop, &values) {
            app.exec_merging(c, key);
        }
        return;
    }
    if most == value {
        return;
    }
    let by = value - most;
    let notes: Vec<Note> = these()
        .map(|n| {
            let mut n = n.clone();
            match kind {
                Kind::Velocity => n.velocity = (i32::from(n.velocity) + by).clamp(1, 127) as u8,
                Kind::Release => n.release = value as u8,
                Kind::Step(_) => {}
            }
            n
        })
        .collect();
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
