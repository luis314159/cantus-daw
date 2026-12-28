//! r48:motor — the piano roll's and the drum grid's lanes of a note's **chance, repeats, pan
//! and fine pitch** (ADR 0188): the rack's four choices, a stem a note. Added from the
//! velocity row's **+**, where only what the instrument plays is offered; a row is how the
//! notes are being looked at, so its **×** hides it and touches nothing.
//!
//! A press or a drag sets each note it passes to the pointer's height; pressed on one of
//! several selected notes, they all take it. The right button gives back an ordinary note's.

use super::calm::{self, Calm};
use super::paint::{self, GridInk, NoteInk};
use super::{clip_of, Geo, SelSet};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::hint::{self, Caps};
use crate::kit::tokens::Function;
use crate::kit::{Brush, Fill, Style, Tok};
use crate::views::channel_rack::lane::step_words;
use crate::views::{beats_to_ticks, ticks_to_beats};
use cantus_core::note_step::{self, StepProp};
use cantus_core::{Clip, ClipId, MergeKey, NoteId, Ticks, TrackId};
use egui::{pos2, vec2, Color32, PointerButton, Rect};

/// How near its stem a press finds a note.
const NEAR: f32 = 5.0;

/// A stroke under way: its number, the notes it edits whole (pressed on a selection), and
/// the last point it passed.
#[derive(Clone, Debug)]
pub(super) struct Stroke {
    prop: StepProp,
    whole: bool,
    last: Option<(f32, i32)>,
}

/// Where a lane draws its values: the top, the foot, and what its stems stand on.
#[derive(Copy, Clone)]
struct Scale {
    top: f32,
    foot: f32,
    lo: i32,
    hi: i32,
}

impl Scale {
    fn of(p: StepProp, lane: Rect, k: f32) -> Scale {
        let (lo, hi) = p.range();
        Scale {
            top: lane.top() + 8.0 * k,
            foot: lane.bottom() - 3.0 * k,
            lo: lo.min(0),
            hi,
        }
    }

    fn y(&self, v: i32) -> f32 {
        let f = (v - self.lo) as f32 / (self.hi - self.lo) as f32;
        self.foot - (self.foot - self.top) * f
    }

    fn at(&self, p: StepProp, y: f32) -> i32 {
        let f = ((self.foot - y) / (self.foot - self.top).max(1.0)).clamp(0.0, 1.0);
        let v = (self.lo as f32 + f * (self.hi - self.lo) as f32).round() as i32;
        // A two-sided one's middle catches.
        let v = if self.lo < 0 && v.abs() < 5 { 0 } else { v };
        let (lo, hi) = p.range();
        v.clamp(lo, hi)
    }
}

fn value_of(n: &cantus_core::Note, p: StepProp) -> i32 {
    n.step.unwrap_or_default().get(p)
}

/// A lane's stems: an ordinary two-sided value is a ring on the middle line.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    b: &mut Brush,
    app: &CantusApp,
    geo: &Geo<'_>,
    lane: Rect,
    clip: &Clip,
    p: StepProp,
    (sel, ids): (&SelSet, &[NoteId]),
    track_color: Color32,
    grid_ticks: Ticks,
    look: Option<&Calm>,
    s: &Style,
) {
    let t = &s.t;
    let lane = b.snap_rect(lane);
    let gi = GridInk::of(s);
    let ground = if look.is_some() {
        t.row_white
    } else {
        gi.white
    };
    b.register(lane, "velocity_lane", &[Tok::RowWhite], &[]);
    b.rect(lane, Fill::Solid(ground));
    if look.is_none() {
        paint::ladder(b, app, geo, lane, clip, grid_ticks, s);
    }
    let sc = Scale::of(p, lane, s.k);
    let foot = b.snap(sc.y(0));
    b.hline(
        lane.left(),
        lane.right(),
        foot + 0.5 * b.px(),
        b.px(),
        gi.beat,
    );
    let ink = NoteInk::of(track_color, s);
    let room = crate::views::room::Room::of(t);
    let end = beats_to_ticks(geo.beats(lane.right()));
    let from = beats_to_ticks(geo.beats(lane.left())) - Ticks::beats(64);
    let first = clip.notes.partition_point(|n| n.start < from);
    let caps = geo.px_per_beat >= 12.0;
    for n in &clip.notes[first..] {
        if n.start > end {
            break;
        }
        let picked = sel.contains(ids, n.id);
        let chosen = look.and_then(|c| c.chosen);
        if !calm::notes::in_lane(geo, chosen, n, picked) {
            continue;
        }
        let x = geo.x(ticks_to_beats(n.start)) + geo.stem;
        if x < lane.left() - 6.0 {
            continue;
        }
        let (stem, cap) = match look {
            _ if n.muted => (t.disabled, t.disabled),
            Some(c) => {
                let row = geo.axis.lane_of(n.pitch);
                let f = row.map_or(Function::Output, |l| geo.axis.family(l));
                c.set.lane(c.colours, f)
            }
            None if picked => (ink.selected_mark(), room.ink1),
            None => (ink.fill(1.0), ink.fill(1.0)),
        };
        let cap = if picked { room.ink1 } else { cap };
        // r51:theme — the notes' own selected colour, in its ring (`NoteInk::stem_inside`).
        let pale = picked && look.is_none() && !n.muted && ink.is_pale();
        let cap = if pale { ink.ring } else { cap };
        let v = value_of(n, p);
        let w = b
            .snap(if picked { 3.0 * s.k } else { 2.0 * s.k })
            .max(b.px());
        let x = b.snap(x - 0.5 * w);
        if sc.lo < 0 && v == 0 {
            b.circle_stroke(pos2(x + 0.5 * w, foot), 2.5 * s.k, b.px(), cap);
            continue;
        }
        let y = b.snap(sc.y(v));
        let (a, z) = (y.min(foot), y.max(foot));
        b.rect(
            Rect::from_min_max(pos2(x, a), pos2(x + w, z.max(a + b.px()))),
            Fill::Solid(stem),
        );
        let px = b.px();
        if let Some(own) = ink.stem_inside(w, px).filter(|_| pale) {
            // Its edge at the value's end; none on the line it stands on.
            let (a, z) = if y <= foot { (a + px, z) } else { (a, z - px) };
            let inside = Rect::from_min_max(pos2(x + px, a), pos2(x + w - px, z.max(a)));
            b.rect(inside, Fill::Solid(own));
        }
        if caps {
            let up = y <= foot;
            let cy = if up { y + 1.5 * s.k } else { y - 1.5 * s.k };
            let c = Rect::from_center_size(pos2(x + 0.5 * w, cy), vec2(8.0 * s.k, 3.0 * s.k));
            let c = b.snap_rect(c);
            b.rrect(c, s.k, Fill::Solid(cap));
            if pale {
                b.rrect(c.shrink(px), s.k, Fill::Solid(ink.selected()));
            }
        }
    }
}

/// Presses and drags in a lane's body.
#[allow(clippy::too_many_arguments)]
pub(super) fn input(
    app: &mut CantusApp,
    ui: &egui::Ui,
    geo: &Geo<'_>,
    body: Rect,
    resp: &egui::Response,
    p: StepProp,
    track: TrackId,
    clip: ClipId,
) {
    let sc = Scale::of(p, body, Style::current().k);
    let at = resp.interact_pointer_pos().or(resp.hover_pos());
    let row = app.piano_roll.drum_row.filter(|_| geo.calm);
    let chosen = row
        .filter(|(t, _)| *t == track)
        .and_then(|(_, pitch)| geo.axis.lane_of(pitch));
    let draws = [PointerButton::Primary, PointerButton::Secondary];
    let down = ui.input(|i| draws.iter().any(|b| i.pointer.button_down(*b)));
    let pressed = resp.is_pointer_button_down_on() && down;
    if resp.hovered() {
        let mut words = String::new();
        let v = at.and_then(|q| under(app, geo, track, clip, chosen, q.x));
        if let Some((_, v)) = v {
            step_words(p, value(app, track, clip, v, p), &mut words);
        }
        hint::set_text(ui.ctx(), &t("rack_look.lane.roll_tip"), &words, Caps::NONE);
    }
    if pressed && ui.input(|i| draws.iter().any(|b| i.pointer.button_pressed(*b))) {
        let hit = at.and_then(|q| under(app, geo, track, clip, chosen, q.x));
        let whole = hit.is_some_and(|(_, id)| {
            app.selected_notes.len() > 1 && app.selected_notes.contains(&id)
        });
        app.piano_roll.lanes.stroke += 1;
        app.piano_roll.lanes.step_drag = Some(Stroke {
            prop: p,
            whole,
            last: None,
        });
    }
    let mine = app.piano_roll.lanes.step_drag.as_ref();
    let Some(stroke) = mine.filter(|d| d.prop == p).cloned() else {
        return;
    };
    let drawn = pressed || draws.iter().any(|b| resp.dragged_by(*b));
    if let (true, Some(q)) = (drawn, at) {
        let back = ui.input(|i| i.pointer.secondary_down());
        let v = if back { p.rest() } else { sc.at(p, q.y) };
        let values = if stroke.whole {
            app.selected_notes.iter().map(|id| (*id, v)).collect()
        } else {
            let from = stroke.last.unwrap_or((q.x, v));
            passed(app, geo, track, clip, chosen, from, (q.x, v))
        };
        if let Some(c) = note_step::command_for(app.project(), track, clip, p, &values) {
            let key = MergeKey::of(&("roll-step", app.piano_roll.lanes.stroke));
            app.exec_merging(c, key);
        }
        if let Some(d) = &mut app.piano_roll.lanes.step_drag {
            d.last = Some((q.x, v));
        }
    }
    if !down {
        app.piano_roll.lanes.step_drag = None;
        app.end_gesture();
    }
}

fn value(app: &CantusApp, track: TrackId, clip: ClipId, id: NoteId, p: StepProp) -> i32 {
    let n = clip_of(app, track, clip).and_then(|c| c.note(id));
    n.map_or(p.rest(), |n| value_of(n, p))
}

/// The notes a lane shows, with where their stems stand.
fn stems<'a>(
    app: &'a CantusApp,
    geo: &'a Geo<'a>,
    track: TrackId,
    clip: ClipId,
    chosen: Option<usize>,
) -> impl Iterator<Item = (f32, NoteId)> + 'a {
    let notes = clip_of(app, track, clip).map_or(&[][..], |c| c.notes.as_slice());
    notes
        .iter()
        .filter(move |n| {
            let picked = app.selected_notes.contains(&n.id);
            calm::notes::in_lane(geo, chosen, n, picked)
        })
        .map(move |n| (geo.x(ticks_to_beats(n.start)) + geo.stem, n.id))
}

/// The note whose stem is under `x`: the nearest, the last drawn of several.
fn under(
    app: &CantusApp,
    geo: &Geo<'_>,
    track: TrackId,
    clip: ClipId,
    chosen: Option<usize>,
    x: f32,
) -> Option<(f32, NoteId)> {
    stems(app, geo, track, clip, chosen)
        .map(|(sx, id)| ((sx - x).abs(), id))
        .filter(|(d, _)| *d <= NEAR)
        .fold(None, |best: Option<(f32, NoteId)>, n| match best {
            Some(b) if b.0 < n.0 => Some(b),
            _ => Some(n),
        })
}

/// Every note a stroke passes between two points, each at the height of the line between
/// them; of several at one place, the last drawn, or the selected ones.
fn passed(
    app: &CantusApp,
    geo: &Geo<'_>,
    track: TrackId,
    clip: ClipId,
    chosen: Option<usize>,
    (x0, v0): (f32, i32),
    (x1, v1): (f32, i32),
) -> Vec<(NoteId, i32)> {
    let (a, z) = (x0.min(x1), x0.max(x1));
    let mut out: Vec<(f32, NoteId, bool)> = Vec::new();
    for (sx, id) in stems(app, geo, track, clip, chosen) {
        if sx < a - NEAR || sx > z + NEAR {
            continue;
        }
        let picked = app.selected_notes.contains(&id);
        let same = out.iter().position(|(o, _, _)| (*o - sx).abs() < 0.5);
        match same {
            Some(i) if picked && out[i].2 => out.push((sx, id, picked)),
            Some(i) if picked || !out[i].2 => out[i] = (sx, id, picked),
            Some(_) => {}
            None => out.push((sx, id, picked)),
        }
    }
    out.into_iter()
        .map(|(sx, id, _)| {
            let f = if (x1 - x0).abs() < 1.0 {
                1.0
            } else {
                ((sx - x0) / (x1 - x0)).clamp(0.0, 1.0)
            };
            (id, (v0 as f32 + (v1 - v0) as f32 * f).round() as i32)
        })
        .collect()
}
