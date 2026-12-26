//! The tape echo's handles (round 51): the first repeat's head and the play head for the time,
//! a ring on the third repeat for the feedback, with their words on one line over the lanes.

use super::super::super::board::{Map, Words};
use super::super::super::frame;
use super::super::super::host::FxHost;
use super::super::{note_name, synced_ms};
use super::{
    db_at, height, to_db, whole, width, word, write_time, Fall, Geo, Tape, GLASS, HEADS, LANE, MID,
    NAMES, OXIDE1, TOP, X0, X1,
};
use crate::kit::color::with_alpha;
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::DelayInk;
use crate::kit::text::Src;
use crate::kit::{Brush, Style};
use cantus_dsp::delay::{sync, DelaySettings};
use cantus_dsp::math;
use egui::{Pos2, Rect, Sense, Vec2};
use std::fmt::Write as _;

/// Which handle a drag on the screen holds.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) enum Grip {
    Time,
    Feedback,
}

/// A drag on a handle: what it began from, how far the pointer has taken it (Shift counts a
/// fifth of the way), and the span it holds still.
#[derive(Copy, Clone, Debug)]
pub(super) struct Drag {
    grip: Grip,
    last: Pos2,
    by: Vec2,
    time_ms: f32,
    feedback: f32,
    pub span: f32,
    gesture: u64,
}

/// The highest feedback the parameter takes, and the longest free time.
const FB_MAX: f32 = 0.95;
const TIME_MAX: f32 = 2_000.0;

/// Where the feedback's ring stands: on the third repeat's head in the upper lane (it has
/// fallen by the feedback twice there); on the middle line when nothing repeats. None while the
/// third repeat's time is off the plot (a drag of the time holds the span).
fn ring(g: &Geo, ds: &DelaySettings) -> Option<(f32, f32)> {
    let t = 3.0 * ds.time_ms.max(1.0) / 1000.0;
    let y = MID - height(2.0 * to_db(ds.feedback));
    g.holds(t).then(|| (g.x(t), y))
}

/// The time's board x, held on the plot.
fn time_x(g: &Geo, ds: &DelaySettings) -> f32 {
    g.x(ds.time_ms.max(1.0) / 1000.0).min(X1)
}

/// The nearest note value to `ms` at `bpm` with the feel `feel` (a drag and the dial move the
/// base, the keys the feel).
pub(super) fn nearest_base(ms: f32, bpm: f64, feel: usize) -> usize {
    let ms = f64::from(ms.max(0.1));
    (0..9)
        .map(|base| 3 * base + feel)
        .min_by(|a, b| {
            let d = |i: &usize| math::ln(f64::from(synced_ms(*i, bpm)) / ms).abs();
            d(a).total_cmp(&d(b))
        })
        .unwrap_or(sync::DEFAULT_NOTE)
}

/// The handles as controls: the time across (a note value with the song's clock) by the first
/// repeat's head or the play head under it, the feedback up and down; one undo step a drag and
/// none until the pointer moves, Shift fine, a double-click the default. The grip under the
/// hand.
pub(super) fn interact(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    m: &Map,
    tape: &mut Tape,
    g: &Geo,
    ds: &DelaySettings,
    bpm: f64,
) -> Option<Grip> {
    let x = time_x(g, ds);
    let around = |(x, y): (f32, f32)| m.r(x - 12.0, y - 12.0, 24.0, 24.0);
    tape.hits.time_handle = around((x, TOP));
    tape.hits.fb_handle = ring(g, ds).map_or(Rect::NOTHING, around);
    tape.hits.play_head = m.r(x - 12.0, HEADS, 24.0, OXIDE1 - HEADS);
    let mut hot = tape.drag.map(|d| d.grip);
    for (grip, r, id) in [
        (Grip::Time, tape.hits.play_head, 0u8),
        (Grip::Feedback, tape.hits.fb_handle, 1),
        (Grip::Time, tape.hits.time_handle, 2),
    ] {
        if !r.is_positive() {
            // The handle left the plot under the hand (the song's tempo moved): the drag ends.
            if tape.drag.is_some_and(|d| d.grip == grip) {
                tape.drag = None;
                host.end_gesture();
            }
            continue;
        }
        let id = ui.id().with(("delay-tape-handle", id));
        let resp = ui.interact(r, id, Sense::click_and_drag());
        let (name, how) = match grip {
            Grip::Time => ("face.delay.time_handle", "face.delay.time_how"),
            Grip::Feedback => ("face.delay.fb_handle", "face.delay.fb_how"),
        };
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(egui::WidgetType::Slider, true, frame::tr(name))
        });
        if resp.drag_started() {
            let from = ui.input(|i| i.pointer.press_origin());
            if let Some(last) = from.or(resp.interact_pointer_pos()) {
                tape.gesture += 1;
                tape.drag = Some(Drag {
                    grip,
                    last,
                    by: Vec2::ZERO,
                    time_ms: ds.time_ms,
                    feedback: ds.feedback,
                    span: g.span,
                    gesture: tape.gesture,
                });
            }
        }
        if let (Some(d), Some(at), true) = (
            tape.drag.as_mut().filter(|d| d.grip == grip),
            resp.interact_pointer_pos(),
            resp.dragged(),
        ) {
            // A hand held still moves nothing, however long it holds.
            if at != d.last {
                let fine = ui.input(|i| i.modifiers.shift);
                d.by += (at - d.last) / m.k * if fine { 0.2 } else { 1.0 };
                d.last = at;
                let d = *d;
                drag_to(host, g, &d, ds, bpm);
            }
        }
        if resp.drag_stopped() && tape.drag.is_some_and(|d| d.grip == grip) {
            tape.drag = None;
            host.end_gesture();
        }
        if resp.double_clicked() {
            let key = match grip {
                Grip::Time if ds.sync => "note",
                Grip::Time => "time_ms",
                Grip::Feedback => "feedback",
            };
            let def = host.spec().kind.param(key).map_or(0.0, |i| i.default);
            if host.spec().get(key) != def {
                host.apply(&[(key, Some(def))], "cmd.delay_echoes", None);
            }
        }
        if resp.hovered() || tape.drag.is_some_and(|d| d.grip == grip) {
            hint::set_text(ui.ctx(), frame::tr(name), frame::tr(how), Caps::NONE);
            hot = hot.or(Some(grip));
        }
    }
    hot
}

/// The drag's values: the time follows the hand across, the feedback the third repeat's height.
fn drag_to(host: &mut dyn FxHost, g: &Geo, d: &Drag, ds: &DelaySettings, bpm: f64) {
    let along = match d.grip {
        Grip::Time => d.by.x,
        Grip::Feedback => d.by.y,
    };
    if along == 0.0 {
        return;
    }
    let (key, v) = match d.grip {
        Grip::Time => {
            let x = g.x(d.time_ms / 1000.0) + d.by.x;
            let ms = (g.t(x) * 1000.0).max(1.0);
            if ds.sync {
                let note = nearest_base(ms, bpm, ds.note % 3);
                if note == ds.note {
                    return;
                }
                ("note", note as f32)
            } else {
                let ms = (ms.min(TIME_MAX) * 10.0).round() / 10.0;
                if ms == ds.time_ms {
                    return;
                }
                ("time_ms", ms)
            }
        }
        Grip::Feedback => {
            let h = height(2.0 * to_db(d.feedback)) - d.by.y;
            // The third repeat has fallen twice: half its fall is the feedback's.
            let fb = if h <= 0.0 {
                0.0
            } else {
                math::powf(10.0, db_at(h.min(LANE)) / 40.0).min(FB_MAX)
            };
            let fb = (fb * 1000.0).round() / 1000.0;
            if fb == ds.feedback {
                return;
            }
            ("feedback", fb)
        }
    };
    host.apply(&[(key, Some(v))], "cmd.delay_echoes", Some(d.gesture));
}

/// A name and its value on the handles' line, from board x `x`.
struct Tag {
    name: Words,
    value: Words,
}

impl Tag {
    /// The room between the name and its value.
    const GAP: f32 = 9.0;

    fn width(&self, b: &Brush, s: &Style, m: &Map, key: &str, value: &str) -> f32 {
        let name = width(b, s, m, &self.name, Src::Key(key));
        name + Tag::GAP + width(b, s, m, &self.value, Src::Str(value))
    }

    fn put(&self, b: &mut Brush, s: &Style, m: &Map, x: f32, key: &str, value: &str) {
        let at = word(b, s, m, &self.name, (x, NAMES), Src::Key(key)) + Tag::GAP;
        word(b, s, m, &self.value, (at, NAMES), Src::Str(value));
    }
}

/// The handles over the echoes and what they read, on one line over the lanes: the dry sound,
/// the time, the feedback. The Feedback words wait past the Time's when the third repeat stands
/// close, their leader bent to it; a pair near the plot's end reads from its handle's left.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    g: &Geo,
    ds: &DelaySettings,
    fall: &Fall,
    hot: Option<Grip>,
    buf: &mut String,
) {
    let k = m.k;
    let x = time_x(g, ds);
    let name = Words::new(11.0, p.ph_dim).strong().caps(0.88);
    let tag = Tag {
        name,
        value: Words::new(12.0, p.white).mono_strong(),
    };
    // The dry sound's name, while the time's handle leaves it room.
    let dry = Src::Key("face.delay.dry");
    if X0 - 1.0 + width(b, s, m, &name, dry) + 6.0 <= x - 10.0 {
        word(b, s, m, &name, (X0 - 1.0, NAMES), dry);
    }
    // The time: the first repeat's head, white in a coral ring with its halo.
    let halo = if hot == Some(Grip::Time) { 0.5 } else { 0.28 };
    let c = m.p(x, TOP);
    b.dot(c, 10.0 * k, with_alpha(p.coral, halo));
    b.dot(c, 6.0 * k, p.white);
    b.circle_stroke(c, 6.0 * k, 2.2 * k, p.coral);
    // What follows on the line stops before the meters' word.
    let end = GLASS.0 + GLASS.2 - 60.0;
    let key = "face.delay.time";
    buf.clear();
    if ds.sync {
        whole(buf, note_name(ds.note));
        whole(buf, " \u{b7} ");
    }
    write_time(buf, ds.time_ms);
    let wide = tag.width(b, s, m, key, buf);
    let from = beside(x, 12.0, wide, end);
    tag.put(b, s, m, from, key, buf);
    let taken = from + wide;
    // The feedback: a ring on the third repeat's head.
    let Some((fx, fy)) = ring(g, ds) else {
        return;
    };
    let key = "face.delay.feedback";
    buf.clear();
    let _ = write!(buf, "{:.0}\u{a0}%", fall.feedback * 100.0);
    let wide = tag.width(b, s, m, key, buf);
    let at = beside(fx, 8.0, wide, end);
    let (foot, line) = (fy - 8.0, with_alpha(p.ph_dim, 0.8));
    let at = if at < taken + 18.0 {
        let to = taken + 18.0;
        let y = NAMES + 3.5;
        let bent = [m.p(fx, foot.max(y)), m.p(fx, y), m.p(to - 5.0, y)];
        b.segment(bent[0], bent[1], k, line, false);
        b.segment(bent[1], bent[2], k, line, false);
        to
    } else {
        b.segment(m.p(fx, NAMES - 8.0), m.p(fx, foot), k, line, false);
        at
    };
    let c = m.p(fx, fy);
    let halo = if hot == Some(Grip::Feedback) {
        0.28
    } else {
        0.10
    };
    b.dot(c, 9.0 * k, with_alpha(p.white, halo));
    b.dot(c, 5.6 * k, p.screen);
    b.circle_stroke(c, 5.6 * k, 2.1 * k, p.white);
    tag.put(b, s, m, at, key, buf);
}

/// Where words `wide` start beside a handle at `x`, `gap` clear of it: after it, or before it
/// when they would pass `end`.
fn beside(x: f32, gap: f32, wide: f32, end: f32) -> f32 {
    if x + gap + wide <= end {
        x + gap
    } else {
        x - gap - wide
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The ring stands where the feedback, fallen twice, is on the lanes' scale; dragging it
    /// back to a height gives that feedback back.
    #[test]
    fn the_ring_reads_the_feedback_it_is_dragged_to() {
        let g = Geo { span: 3.0 };
        for fb in [0.05f32, 0.2, 0.42, 0.6, 0.95] {
            let ds = DelaySettings {
                feedback: fb,
                ..DelaySettings::default()
            };
            let (_, y) = ring(&g, &ds).expect("on the plot");
            let back = math::powf(10.0, db_at(MID - y) / 40.0);
            assert!((back - fb).abs() < 1e-3, "{fb}: {back}");
        }
        let none = DelaySettings {
            feedback: 0.0,
            ..DelaySettings::default()
        };
        assert_eq!(
            ring(&g, &none).map(|(_, y)| y),
            Some(MID),
            "nothing repeats"
        );
    }
}
