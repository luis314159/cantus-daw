//! What Caelum's sky remembers (round 51): how loud the tail has been at every pitch over
//! the last eight seconds.
//!
//! The tank mixes everything it holds, so no meter can read "the part that has climbed two
//! octaves" by itself. What the engine does measure, thirty times a second here, is the
//! whole of it and its traffic: the tail's level, the energy that comes in, what each
//! shimmer voice takes out of the lines and what it gives back at its own pitch
//! (`cantus_dsp::caelum::tank::Flow`). This keeps the accounts: what comes in enters at the
//! pitch it was played (0 st); what a voice takes is taken evenly from every pitch and put
//! back an interval away; the whole always adds up to the level measured. A frozen tank
//! moves nothing because its voices take nothing; a settled infinite wash stops climbing
//! for the same reason.
//!
//! Rows are on the clock, a thirtieth of a second each. When nothing sounds the memory
//! holds and asks for no frame (ADR 0106); the pause is put back, dark, when sound returns,
//! so "eight seconds ago" is always eight seconds ago.

use super::display::Reading;
use cantus_core::EffectSpec;
use cantus_dsp::caelum::tank::{self, Decay, TankDesign};
use cantus_dsp::caelum::{Lines, OCTAVES};
use cantus_dsp::math;
use std::collections::VecDeque;

/// Rows kept: eight seconds of them.
pub const KEPT: usize = 240;
/// A row's time, s.
pub const ROW_S: f64 = 1.0 / 30.0;
/// The furthest a pitch is followed, semitones either way (six octaves: past it the loop's
/// tone has nothing left to give back).
pub const REACH: i32 = 72;
/// The pitches followed.
pub const PITCHES: usize = 2 * REACH as usize + 1;
/// The level a band is widest at, the wet's RMS in dBFS, and the span down to nothing.
pub const FULL_DB: f32 = -12.0;
pub const SPAN_DB: f32 = 48.0;
/// Rows an input is remembered while it crosses the lines (the longest, half as long again).
const WAIT: usize = 28;
/// How long the telemetry may hold before it is taken as stopped (a large buffer's blocks
/// come a few frames apart), s.
const STALE_S: f64 = 0.25;

/// A row: how wide the band at each pitch is, 0 (−60 dBFS and under) … 255 (−12 and over).
type Row = [u8; PITCHES];

/// The tank as set: worked out by the unit's own design when a setting that decides it
/// moves.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Tank {
    /// The decay achieved at each octave, 63 Hz … 8 kHz, s (`f32::INFINITY` held).
    pub achieved: [f32; 8],
    /// The lines' mean length, ms, and the whole loop a pass takes, s.
    pub line_ms: f32,
    pub pass_s: f32,
}

/// What decides a [`Tank`]: size, decay, infinite, the damping's four, the lines, the rate.
type TankKey = [f32; 9];

/// See the module's notes.
#[derive(Debug)]
pub struct Tail {
    rows: VecDeque<Row>,
    /// Rows ever written: a row keeps its number as it moves across the glass.
    count: u64,
    /// The share of the tail at each pitch now (they add to 1, or are all 0).
    at: [f32; PITCHES],
    /// The energy that came in over the last rows, newest last: it reaches the lines' ends,
    /// where the level is measured, a line's length later.
    coming: VecDeque<f32>,
    /// Each pitch's widest over the rows.
    peak: Row,
    /// The last telemetry seen, and when it last changed.
    last: Option<Reading>,
    moved_at: Option<f64>,
    /// The clock at the newest row, and whether sound was being followed then.
    row_at: f64,
    live: bool,
    tank: Option<(TankKey, Tank)>,
}

impl Default for Tail {
    fn default() -> Self {
        Tail {
            rows: VecDeque::new(),
            count: 0,
            at: [0.0; PITCHES],
            coming: VecDeque::new(),
            peak: [0; PITCHES],
            last: None,
            moved_at: None,
            row_at: 0.0,
            live: false,
            tank: None,
        }
    }
}

/// Where `st` semitones is in a row.
fn slot(st: i32) -> Option<usize> {
    (-REACH..=REACH)
        .contains(&st)
        .then(|| (st + REACH) as usize)
}

/// The two voices' intervals, whole semitones.
fn voices(spec: &EffectSpec) -> [i32; 2] {
    [spec.get("pa"), spec.get("pb")].map(|v| v.round() as i32)
}

/// A level as a band's width, 0 … 1.
pub fn width_of(db: f32) -> f32 {
    ((db - (FULL_DB - SPAN_DB)) / SPAN_DB).clamp(0.0, 1.0)
}

impl Tail {
    /// The tail is followed: sound in the tank, or on its way in, and the telemetry moving.
    pub fn live(&self) -> bool {
        self.live
    }

    /// The number of row 0 since the first ever kept.
    pub fn first(&self) -> u64 {
        self.count - self.rows.len() as u64
    }

    pub fn len(&self) -> usize {
        self.rows.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rows.is_empty()
    }

    /// The band's width at `st` in row `j` (0 the oldest), 0 … 1.
    pub fn width(&self, j: usize, st: i32) -> f32 {
        match (self.rows.get(j), slot(st)) {
            (Some(r), Some(i)) => f32::from(r[i]) / 255.0,
            _ => 0.0,
        }
    }

    /// The widest the band at `st` has been over the rows, 0 … 1.
    pub fn peak(&self, st: i32) -> f32 {
        slot(st).map_or(0.0, |i| f32::from(self.peak[i]) / 255.0)
    }

    /// The row the oldest sound still in sight came in at: the first lit after a dark one
    /// (`None`: it was sounding already, or nothing has).
    pub fn onset(&self) -> Option<usize> {
        let lit = |r: &Row| r.iter().any(|v| *v > 0);
        let dark = self.rows.iter().position(|r| !lit(r))?;
        (dark..self.rows.len()).find(|j| lit(&self.rows[*j]))
    }

    /// This frame's telemetry at `now` (seconds): as many rows as the clock has moved.
    pub fn hear(&mut self, r: &Reading, spec: &EffectSpec, now: f64) {
        if r.seen && self.last.as_ref() != Some(r) {
            self.last = Some(*r);
            self.moved_at = Some(now);
        }
        let moving = self
            .moved_at
            .is_some_and(|t| (0.0..=STALE_S).contains(&(now - t)));
        let sounds = r.level_db > FULL_DB - SPAN_DB || r.input > 1e-3 || r.duck_db > 0.05;
        let live = r.seen && moving && sounds;
        if !live {
            self.live = false;
            return;
        }
        if self.rows.is_empty() || now < self.row_at {
            self.row_at = now - ROW_S;
        }
        let due = ((now - self.row_at) / ROW_S + 1e-3).floor().max(0.0);
        let n = (due as usize).min(KEPT);
        self.row_at += due * ROW_S;
        for _ in 0..n {
            if self.live {
                self.step(r, spec);
            } else {
                // The pause that was held through.
                self.push([0; PITCHES]);
            }
        }
        if !self.live {
            self.at = [0.0; PITCHES];
            self.coming.clear();
            self.live = true;
        }
    }

    /// The rows filled at once from readings a thirtieth of a second apart (the shots'
    /// demo), the last of them already seen.
    pub fn seed(&mut self, readings: &[Reading], spec: &EffectSpec) {
        *self = Tail::default();
        for r in readings {
            self.step(r, spec);
        }
        self.last = readings.last().copied();
    }

    /// The accounts moved on by one row, and the row written.
    fn step(&mut self, r: &Reading, spec: &EffectSpec) {
        let dt = ROW_S as f32;
        let [a, b] = r.took.map(|x| x.max(0.0) * dt);
        let gone = 1.0 - math::exp(-(a + b));
        let scale = if a + b > 0.0 { gone / (a + b) } else { 0.0 };
        let mut next = self.at.map(|x| x * (1.0 - gone));
        for (v, st) in voices(spec).into_iter().enumerate() {
            let took = [a, b][v] * scale;
            if took <= 0.0 {
                continue;
            }
            let back = took * (r.gave[v] / r.took[v]).clamp(0.0, 1.0);
            for (i, x) in self.at.iter().enumerate() {
                if *x > 0.0 {
                    if let Some(to) = slot(i as i32 - REACH + st) {
                        next[to] += x * back;
                    }
                }
            }
        }
        let sum: f32 = next.iter().sum();
        let new = if sum > 1e-9 { self.arrived(r, dt) } else { 1.0 };
        for x in next.iter_mut() {
            *x *= if sum > 1e-9 { (1.0 - new) / sum } else { 0.0 };
        }
        next[REACH as usize] += new;
        if r.level_db <= -150.0 {
            next = [0.0; PITCHES];
        }
        self.at = next;
        let row = next.map(|x| {
            if x <= 1e-9 {
                return 0;
            }
            (width_of(r.level_db + 10.0 * math::log10(x)) * 255.0).round() as u8
        });
        self.push(row);
    }

    /// The share of the tail that has just come in: what went into the lines half a line to
    /// a line and a half ago (they differ in length), over what the level says is held now.
    fn arrived(&mut self, r: &Reading, dt: f32) -> f32 {
        let held = math::exp(r.level_db.max(-150.0) * std::f32::consts::LN_10 / 10.0);
        if self.coming.len() >= WAIT {
            self.coming.pop_front();
        }
        self.coming.push_back(r.fed.max(0.0) * dt * held);
        let line = r.line_ms.max(0.0) / 1_000.0 / dt;
        let (a, z) = ((line * 0.5).round() as usize, (line * 1.5).round() as usize);
        let came: f32 = (a..=z)
            .filter_map(|lag| self.coming.iter().rev().nth(lag))
            .sum();
        (came / (z - a + 1) as f32 / held).clamp(0.0, 1.0)
    }

    fn push(&mut self, row: Row) {
        if self.rows.len() >= KEPT {
            self.rows.pop_front();
        }
        self.rows.push_back(row);
        self.count += 1;
        self.peak = [0; PITCHES];
        for r in &self.rows {
            for (p, v) in self.peak.iter_mut().zip(r) {
                *p = (*p).max(*v);
            }
        }
    }

    /// The tank `spec` sets, at `sr`: the DSP's own design, kept until a setting moves it.
    pub fn tank(&mut self, spec: &EffectSpec, sr: f32) -> Tank {
        let get = |k| spec.get(k);
        let sr = sr.max(8_000.0);
        let key = [
            get("size"),
            get("decay"),
            get("inf"),
            get("hhz"),
            get("hdec"),
            get("lhz"),
            get("ldec"),
            get("lines"),
            sr,
        ];
        if let Some((k, t)) = &self.tank {
            if *k == key {
                return *t;
            }
        }
        let lines = Lines::from_index(usize::from(get("lines") >= 0.5));
        let decay = Decay {
            t60_s: get("decay"),
            infinite: get("inf") >= 0.5,
            high_hz: get("hhz"),
            high_ratio: get("hdec"),
            low_hz: get("lhz"),
            low_ratio: get("ldec"),
        };
        let ap = tank::allpass_totals(&tank::allpass_lengths(sr));
        let d = TankDesign::new(sr, lines.count(), get("size"), &decay, &ap);
        let mean = d.lengths[..d.lines].iter().sum::<f32>() / d.lines as f32;
        let t = Tank {
            achieved: OCTAVES.map(|hz| d.achieved_t60(hz)),
            line_ms: mean / sr * 1_000.0,
            pass_s: d.mean_loop() / sr,
        };
        self.tank = Some((key, t));
        t
    }
}

/// The pitches the sky names: the voices' steps, and the scale they stand on.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Lanes {
    /// Each named pitch and whether it is the second voice's.
    named: [(i32, bool); 9],
    n: usize,
    pub lo: i32,
    pub hi: i32,
    /// The voices' intervals; the second only while it is heard.
    pub voices: [Option<i32>; 2],
}

impl Lanes {
    /// The sound itself, four steps of the first voice, and of the second while it is
    /// heard; octaves up to +48 when neither moves the pitch.
    pub fn of(spec: &EffectSpec) -> Lanes {
        let [a, b] = voices(spec);
        let b_on = spec.get("pblvl") > 0.01;
        let mut l = Lanes {
            named: [(0, false); 9],
            n: 1,
            lo: 0,
            hi: 0,
            voices: [(a != 0).then_some(a), (b_on && b != 0).then_some(b)],
        };
        for (v, second) in [(l.voices[0], false), (l.voices[1], true)] {
            for k in 1..=4 {
                l.name(v.unwrap_or(0) * k, second);
            }
        }
        if l.n == 1 {
            for k in 1..=4 {
                l.name(12 * k, false);
            }
        }
        l
    }

    fn name(&mut self, st: i32, second: bool) {
        if slot(st).is_none() || self.named().iter().any(|(s, _)| *s == st) {
            return;
        }
        self.named[self.n] = (st, second);
        self.n += 1;
        self.lo = self.lo.min(st);
        self.hi = self.hi.max(st);
    }

    pub fn named(&self) -> &[(i32, bool)] {
        &self.named[..self.n]
    }

    /// Whether what sounds at `st` came by the second voice (it is on no step of the
    /// first).
    pub fn second(&self, st: i32) -> bool {
        match self.voices {
            [_, None] => false,
            [Some(a), _] => st % a != 0 || st / a < 0,
            [None, _] => st != 0,
        }
    }
}

/// How fast a note climbs on average, semitones a second: what the voices take of the tank
/// a pass (two of its eight or sixteen lines each, by the amount) times their intervals. 0 with
/// the shimmer off and while frozen.
pub fn climb_rate(spec: &EffectSpec, tank: &Tank) -> f32 {
    if spec.get("freeze") >= 0.5 {
        return 0.0;
    }
    let [a, b] = voices(spec).map(|v| v as f32);
    let level = spec.get("pblvl").clamp(0.0, 1.0);
    let share = if spec.get("lines") >= 0.5 { 8.0 } else { 4.0 };
    spec.get("shim").clamp(0.0, 1.0) / share / tank.pass_s.max(1e-3) * (a + level * b)
}

#[cfg(test)]
#[path = "caelum_tail_tests.rs"]
mod tests;
