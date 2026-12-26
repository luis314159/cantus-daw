//! Impetus's two readings, as its glass draws them: a strike through the unit's own law at
//! the settings of now ([`Hit`]) and the last three seconds as the audio made them
//! ([`Reel`]).

use cantus_dsp::dynfx_meter::{col_wrap, new_columns, COL_COUNT, COL_LEN};
use cantus_dsp::dynfx_transient::{Diff, DiffTimes};
use cantus_dsp::impetus::{gain_db, ImpetusSettings, COL_KEPT, COL_READINGS};
use cantus_dsp::math::{cos, db_to_gain, exp, log10};
use std::collections::VecDeque;

// ---- the test hit ------------------------------------------------------------------------

/// The points of the hit's picture, close together at its start, and what it spans.
pub const POINTS: usize = 241;
pub const SPAN_MS: f32 = 400.0;
/// The rate the hit is run at, and its samples.
pub const HIT_RATE: f32 = 48_000.0;
pub const HIT_LEN: usize = 19_200;
/// The first point past the strike itself (3/8 of the axis, 56 ms), where Sustain is read.
const TAIL: usize = (POINTS - 1) * 3 / 8;

/// The strike's level at sample `i`: up in a millisecond, down at once, then ringing. A
/// level, not a wave: no crests to join, no noise.
pub fn level(i: usize) -> f32 {
    let t = i as f32 / HIT_RATE;
    let rise = 0.5 - 0.5 * cos(std::f32::consts::PI * (t / 0.001).min(1.0));
    rise * (0.50 * exp(-t / 0.016) + 0.38 * exp(-t / 0.14))
}

/// The sample the picture's point `k` reads: the time opens at the start, a square root.
pub fn sample_of(k: usize) -> usize {
    let along = k as f32 / (POINTS - 1) as f32;
    (along * along * (HIT_LEN - 1) as f32) as usize
}

/// The strike through the unit's law: its level in and out (linear) and the gain between
/// them (dB) at [`POINTS`] points, and what the two knobs did to it in decibels. Output is
/// left out and the band is the whole of it: it stands for what the chosen band hears.
#[derive(Clone, Debug)]
pub struct Hit {
    made: Option<[f32; 4]>,
    pub level: [f32; POINTS],
    pub shaped: [f32; POINTS],
    pub gain: [f32; POINTS],
    /// How much louder its peak comes out, dB.
    pub rise: f32,
    /// How far its tail is lifted or let down, dB: the extreme past the strike.
    pub tail: f32,
}

impl Default for Hit {
    fn default() -> Self {
        Hit {
            made: None,
            level: [0.0; POINTS],
            shaped: [0.0; POINTS],
            gain: [0.0; POINTS],
            rise: 0.0,
            tail: 0.0,
        }
    }
}

impl Hit {
    /// Run it again when one of the four controls that shape it moved.
    pub fn follow(&mut self, is: &ImpetusSettings) {
        let asked = [is.attack, is.sustain, is.speed_ms, is.length_ms];
        if self.made == Some(asked) {
            return;
        }
        self.made = Some(asked);
        let times = DiffTimes::new(is.speed_ms, is.length_ms, HIT_RATE);
        let mut diff = Diff::default();
        let (mut most_in, mut most_out) = (0.0f32, 0.0f32);
        let (mut at, mut heard) = (0, 0);
        for i in 0..HIT_LEN {
            let x = level(i);
            let (onset, tail) = diff.run(x, &times);
            let db = gain_db(is.attack, is.sustain, onset, tail);
            // (As the unit does: at 0 dB no sample is touched.)
            let y = if db == 0.0 { x } else { x * db_to_gain(db) };
            most_in = most_in.max(x);
            most_out = most_out.max(y);
            while at < POINTS && sample_of(at) == i {
                (self.level[at], self.shaped[at]) = (x, y);
                at += 1;
            }
            // The very first sample is before the strike: there is nothing to gain there.
            while heard < POINTS && sample_of(heard).max(2) == i {
                self.gain[heard] = db;
                heard += 1;
            }
        }
        self.rise = 20.0 * log10(most_out / most_in);
        let ring = self.gain[TAIL..].iter().copied();
        self.tail = if is.sustain < 0.0 {
            ring.fold(f32::MAX, f32::min)
        } else {
            ring.fold(f32::MIN, f32::max)
        };
    }

    /// The loudest it is, in or out.
    pub fn peak(&self) -> f32 {
        let all = self.level.iter().chain(&self.shaped);
        all.fold(0.0f32, |a, v| a.max(*v))
    }

    /// The most gain it takes, either way, dB.
    pub fn reach(&self) -> f32 {
        self.gain.iter().fold(0.0f32, |a, v| a.max(v.abs()))
    }
}

// ---- the last three seconds ----------------------------------------------------------------

/// A column of the unit's: the input's peak, the gain's highest and lowest (dB), and the
/// peak after the shaping, before Output and whatever Δ plays.
pub type Column = [f32; COL_READINGS];

/// How long the live picture is, s, and the most columns it takes (384 kHz).
pub const SECONDS: f32 = 3.0;
const MOST: usize = 2_304;

/// The unit's columns in order, whatever the frame rate; the ones a stall lost are blank,
/// so what is left of "now" is where it happened.
#[derive(Clone, Debug, Default)]
pub struct Reel {
    cols: VecDeque<Column>,
    last: Option<u32>,
}

impl Reel {
    /// The columns three seconds take at the rate `sr`: always 512 samples each.
    pub fn span(sr: f32) -> usize {
        ((SECONDS * sr / COL_LEN as f32) as usize).clamp(2, MOST)
    }

    /// Take the columns of `tel` not seen yet.
    pub fn update(&mut self, tel: &[f32; 64]) {
        if let Some(last) = self.last {
            let round = col_wrap(COL_KEPT);
            let gone = (tel[COL_COUNT] as u32 % round + round - last) % round;
            let lost = (gone as usize).saturating_sub(COL_KEPT).min(MOST);
            for _ in 0..lost {
                self.push([0.0; COL_READINGS]);
            }
        }
        let last = self.last;
        let push = |c| self.push(c);
        self.last = Some(new_columns::<COL_READINGS, COL_KEPT>(tel, last, push));
    }

    fn push(&mut self, c: Column) {
        if self.cols.len() == MOST {
            self.cols.pop_front();
        }
        self.cols.push_back(c);
    }

    /// The last `n` columns, the oldest first; silence where the unit had not played yet.
    pub fn last(&self, n: usize) -> impl Iterator<Item = Column> + '_ {
        let have = self.cols.len().min(n);
        std::iter::repeat_n([0.0; COL_READINGS], n - have)
            .chain(self.cols.iter().skip(self.cols.len() - have).copied())
    }

    /// The loudest of the last `n` columns in or out, and the most gain in them, dB.
    pub fn most(&self, n: usize) -> (f32, f32) {
        self.last(n).fold((0.0f32, 0.0f32), |(peak, reach), c| {
            (peak.max(c[0]).max(c[3]), reach.max(c[1]).max(-c[2]))
        })
    }

    /// Nothing drawn any more; the count goes on, so no old column comes back.
    pub fn clear(&mut self) {
        self.cols.clear();
    }
}
