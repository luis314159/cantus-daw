//! What the tape echo heard lately (round 51): the input's level a reading a block, from the
//! unit's telemetry, and that history laid along the picture's time axis — the tape under the
//! heads, and what each repeat carries now, which is the same table read at its time.

use super::{Fall, SILENT};
use cantus_dsp::math;
use std::collections::VecDeque;

/// Seconds of the input's level kept: the longest span whose tape is whole.
const KEEP_S: f64 = 16.5;
/// A reading stands for the one after it for at most this long: two of the longest buffers the
/// settings offer (4096 samples, 93 ms at 44.1 kHz) and a frame lost, not a rest.
const HOLD_S: f64 = 0.25;
/// The table's finest step: a frame's reading.
const FRAME_S: f32 = 1.0 / 60.0;
/// The table's steps across the plot at most, while a repeat's time is longer than one.
const STEPS: f32 = 282.0;
/// The steps at most when it is not (a drag to a short time holds the span of a long one).
const FINE: f32 = 600.0;

#[derive(Debug, Default)]
pub(super) struct Lately {
    /// (the window's clock, the input's level), oldest first.
    heard: VecDeque<(f64, f32)>,
    /// The table's step, in seconds: a whole number of them make the time between repeats, so
    /// the play head and every repeat's stem stand on one.
    step: f32,
    /// The steps the plot shows (0: nothing heard).
    shown: usize,
    /// The input's level by age, and what the feedback wrote back at that age.
    input: Vec<f32>,
    back: Vec<f32>,
}

impl Lately {
    pub fn push(&mut self, at: f64, level: f32) {
        self.heard.push_back((at, level));
        while self.heard.front().is_some_and(|(t, _)| at - *t > KEEP_S) {
            self.heard.pop_front();
        }
    }

    pub fn clear(&mut self) {
        self.heard.clear();
        self.shown = 0;
    }

    /// The input's level at `when`: between two readings the line that joins them, and nothing
    /// where nobody listened.
    fn level(&self, when: f64) -> f32 {
        let i = self.heard.partition_point(|(t, _)| *t <= when);
        let Some(&(t0, v0)) = i.checked_sub(1).and_then(|i| self.heard.get(i)) else {
            return 0.0;
        };
        match self.heard.get(i) {
            Some(&(t1, v1)) if t1 - t0 <= HOLD_S => {
                v0 + (v1 - v0) * ((when - t0) / (t1 - t0)) as f32
            }
            _ if when - t0 <= HOLD_S => v0,
            _ => 0.0,
        }
    }

    /// The loudest reading between `from` and `to` (a step longer than a reading hides none).
    fn loudest(&self, from: f64, to: f64) -> f32 {
        let i = self.heard.partition_point(|(t, _)| *t <= from);
        let near = self.heard.iter().skip(i).take_while(|(t, _)| *t <= to);
        near.fold(0.0f32, |m, (_, v)| m.max(*v))
    }

    /// Lay the history along `span` seconds as it stood at `now` (none: nothing heard): the
    /// input by age and, from it, what the feedback wrote back — max over k ≥ 1 of the input
    /// k times earlier, by the feedback to the k.
    pub fn lay(&mut self, now: Option<f64>, span: f32, fall: &Fall) {
        self.shown = 0;
        let Some(now) = now else {
            return;
        };
        let time = fall.time;
        let coarse = (span / STEPS).max(FRAME_S);
        let (step, per, gain) = if time >= coarse {
            let per = (time / coarse).ceil();
            (time / per, per as usize, fall.feedback)
        } else {
            let many = (span / (time * FINE)).ceil().max(1.0);
            (time * many, 1, math::powf(fall.feedback, many))
        };
        self.step = step;
        self.shown = (span / step * (1.0 + 1e-5)) as usize;
        // As far back as a repeat still heard at the plot's end comes from.
        let far = (span + fall.heard as f32 * time).min(KEEP_S as f32);
        let n = ((far / step) as usize + 1).max(self.shown + 2);
        let half = 0.5 * f64::from(step);
        let mut input = std::mem::take(&mut self.input);
        input.clear();
        input.extend((0..n).map(|i| {
            let when = now - i as f64 * f64::from(step);
            let mut v = self.level(when);
            if step > FRAME_S * 1.001 {
                v = v.max(self.loudest(when - half, when + half));
            }
            audible(v)
        }));
        self.back.clear();
        self.back.resize(n, 0.0);
        for i in (0..n.saturating_sub(per)).rev() {
            self.back[i] = audible(gain * input[i + per].max(self.back[i + per]));
        }
        self.input = input;
    }

    /// What the tape holds `age` seconds from the record head: what repeat `age / time` plays
    /// now, before its fall.
    pub fn carried(&self, age: f32) -> f32 {
        if self.shown == 0 {
            return 0.0;
        }
        let i = (age / self.step).round() as usize;
        self.input.get(i).copied().unwrap_or(0.0)
    }

    /// The two histories across `span` seconds, as (age, level) by step, the last one at the
    /// span's end: the input, and what was written back.
    pub fn along(&self, back: bool, span: f32) -> impl Iterator<Item = (f32, f32)> + '_ {
        let list = if back { &self.back } else { &self.input };
        let last = self.shown;
        let end = span / self.step - last as f32;
        let whole = (0..=last).map(move |i| (i as f32 * self.step, list[i]));
        let rest = (last > 0 && end > 0.01).then(|| {
            let (a, z) = (list[last], list[last + 1]);
            (span, a + (z - a) * end.min(1.0))
        });
        whole.chain(rest).take(if last == 0 { 0 } else { last + 2 })
    }

    /// Whether anything heard still stands on the plot's tape.
    pub fn sounding(&self) -> bool {
        self.along(false, self.shown as f32 * self.step)
            .chain(self.along(true, self.shown as f32 * self.step))
            .any(|(_, v)| v > 0.0)
    }
}

/// A level the lanes can show; anything quieter is silence.
fn audible(v: f32) -> f32 {
    if v > SILENT {
        v
    } else {
        0.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A steady sound reported a buffer at a time, seen by a 60 Hz screen that drops a frame
    /// now and then, is one steady trace.
    #[test]
    fn the_longest_buffer_leaves_no_hole_on_the_tape() {
        let longest = crate::settings::BUFFER_SIZES.into_iter().max().unwrap();
        let buffer = f64::from(longest) / 44_100.0;
        let mut l = Lately::default();
        let mut end = 0.0;
        for i in 1..=30 {
            let late = if i % 5 == 0 { 2.0 } else { 1.0 };
            end = ((f64::from(i) * buffer * 60.0).ceil() + late) / 60.0;
            l.push(end, 0.5);
        }
        for i in 0..200 {
            let when = end - f64::from(i) * 0.01;
            assert_eq!(l.level(when), 0.5, "{when} s");
        }
        // A rest is a hole.
        l.push(end + 1.0, 0.5);
        assert_eq!(l.level(end + 0.5), 0.0);
    }
}
