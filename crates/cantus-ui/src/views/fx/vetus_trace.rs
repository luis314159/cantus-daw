//! The wow and flutter as Vetus made them (round 51): the pitch of the last two
//! seconds, gathered from the unit's telemetry — a point every 5 ms, measured on the delay
//! it read (`cantus_dsp::vetus::pitch`). Nothing is worked out here from the settings: with
//! nothing playing no point comes, the trace holds and the face asks for no frame
//! (ADR 0192).

use cantus_dsp::modfx_clock::tel;
use cantus_dsp::vetus::pitch::{step, POINTS, WRAP};
use cantus_dsp::vetus::t;

/// The seconds kept.
pub const SPAN_S: f32 = 2.0;
/// How long the telemetry may stand still before the face rests.
const STALE_S: f64 = 0.25;
/// Under this peak at the input (dBFS) a stopped song has nothing to wobble.
const HEARD_DB: f32 = -90.0;
/// How often the figure of the speed is read again: digits that change every frame are not
/// read at all.
const FIGURE_S: f64 = 0.12;

/// The pitch heard, newest last; a gap (`NaN`) where the window was not told.
#[derive(Debug, Default)]
pub struct Trace {
    points: Vec<f32>,
    sample_rate: f32,
    /// The unit's count at the last point taken, and when the count last moved.
    seen: Option<u32>,
    moved_at: Option<f64>,
    live: bool,
    /// A picture's trace: held as heard until points come.
    kept: bool,
    /// The speed printed, cents, and when it was read.
    figure: Option<(f32, f64)>,
}

impl Trace {
    /// The points two seconds hold.
    pub fn span(&self) -> usize {
        let sr = self.sample_rate.max(8_000.0);
        (SPAN_S * sr / step(sr) as f32).round() as usize
    }

    /// Take what the telemetry brought since the last frame, at the clock's `now`.
    pub fn hear(&mut self, tl: &[f32; 64], now: f64) {
        let sr = tl[tel::SAMPLE_RATE];
        if sr <= 0.0 {
            self.live = false;
            return;
        }
        if sr != self.sample_rate {
            self.sample_rate = sr;
            self.points.clear();
        }
        let count = tl[t::PITCH_N].max(0.0) as u32 % WRAP;
        let sounds = tl[tel::PLAYING] > 0.5 || tl[tel::IN_PEAK] > HEARD_DB;
        let Some(seen) = self.seen.replace(count) else {
            // The window just opened: what came before it was not heard here.
            return;
        };
        let new = ((count + WRAP - seen) % WRAP) as usize;
        if new == 0 && self.kept {
            return;
        }
        self.kept = false;
        if new == 0 {
            let still = |at: f64| now - at > STALE_S || now < at;
            if self.moved_at.is_none_or(still) {
                self.live = false;
                self.figure = None;
            }
            return;
        }
        if !sounds {
            self.live = false;
            self.figure = None;
            return;
        }
        let span = self.span();
        // The unit stood still, or was not listened to: that stretch is a gap.
        let missed = if self.live {
            0
        } else {
            let away = self.moved_at.map_or(0.0, |at| (now - at).max(0.0));
            (away as f32 * sr / step(sr) as f32).round() as usize
        };
        let lost = new.saturating_sub(POINTS) + missed;
        for _ in 0..lost.min(span) {
            self.points.push(f32::NAN);
        }
        let last = &tl[t::PITCH..t::PITCH + POINTS];
        self.points
            .extend_from_slice(&last[POINTS - new.min(POINTS)..]);
        let over = self.points.len().saturating_sub(span);
        self.points.drain(..over);
        self.moved_at = Some(now);
        self.live = true;
        if self
            .figure
            .is_none_or(|(_, at)| now - at >= FIGURE_S || now < at)
        {
            self.figure = Some((last[POINTS - 1], now));
        }
    }

    /// Points are coming: frames wanted.
    pub fn live(&self) -> bool {
        self.live
    }

    /// The pitch now, cents, while it is heard.
    pub fn now(&self) -> Option<f32> {
        self.figure.map(|(v, _)| v)
    }

    /// The points, oldest first, the last at now; fewer than [`Trace::span`] while the two
    /// seconds fill.
    pub fn points(&self) -> &[f32] {
        &self.points
    }

    /// A picture's trace (no engine): as it stands, heard.
    pub fn keep(&mut self) {
        self.kept = true;
        self.live = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The telemetry after `count` points, the last ones `count`, `count − 1` … cents.
    fn told(count: u32, playing: bool, peak: f32) -> [f32; 64] {
        let mut tl = [0.0f32; 64];
        tl[tel::SAMPLE_RATE] = 48_000.0;
        tl[tel::PLAYING] = f32::from(u8::from(playing));
        tl[tel::IN_PEAK] = peak;
        tl[t::PITCH_N] = (count % WRAP) as f32;
        for i in 0..POINTS {
            tl[t::PITCH + i] = count as f32 - (POINTS - 1 - i) as f32;
        }
        tl
    }

    #[test]
    fn the_points_are_taken_once_each_and_two_seconds_are_kept() {
        let mut tr = Trace::default();
        tr.hear(&told(100, true, -10.0), 0.0);
        assert!(tr.points().is_empty() && !tr.live());
        let mut now = 0.0;
        for c in (103..=1_000).step_by(3) {
            now += 0.016;
            tr.hear(&told(c, true, -10.0), now);
        }
        assert!(tr.live());
        assert_eq!(tr.points().len(), 400, "two seconds of 5 ms");
        assert_eq!(tr.points().last(), Some(&1_000.0));
        assert!(tr.points().windows(2).all(|w| w[1] - w[0] == 1.0));
        // The same telemetry again adds nothing; a quarter of a second of it is stillness.
        let held = tr.points().to_vec();
        tr.hear(&told(1_000, true, -10.0), now + 0.1);
        assert!(tr.live() && tr.now().is_some());
        tr.hear(&told(1_000, true, -10.0), now + 0.4);
        assert!(!tr.live() && tr.now().is_none(), "still: no frame asked");
        assert_eq!(tr.points(), held);
    }

    #[test]
    fn a_stretch_not_told_is_a_gap_and_silence_moves_nothing() {
        let mut tr = Trace::default();
        tr.hear(&told(0, true, -10.0), 0.0);
        tr.hear(&told(10, true, -10.0), 0.05);
        // 50 points in one step: the first 14 were overwritten before this frame.
        tr.hear(&told(60, true, -10.0), 0.10);
        assert_eq!(tr.points().len(), 60);
        assert!(tr.points()[10..24].iter().all(|v| v.is_nan()));
        assert_eq!(tr.points()[24], 25.0);
        // A stopped song that hisses on: blocks run, nothing comes in, the trace holds.
        tr.hear(&told(70, false, -200.0), 0.15);
        assert!(!tr.live());
        assert_eq!(tr.points().len(), 60);
        // Played with the song stopped: heard, after the gap of the silence.
        tr.hear(&told(80, false, -20.0), 0.60);
        assert!(tr.live());
        assert_eq!(tr.points().last(), Some(&80.0));
        assert_eq!(tr.points().len(), 60 + 100 + 10);
        // The count comes round.
        tr.hear(&told(WRAP - 2, true, -20.0), 0.65);
        tr.hear(&told(WRAP + 1, true, -20.0), 0.70);
        assert_eq!(tr.points().last(), Some(&(WRAP as f32 + 1.0)));
    }
}
