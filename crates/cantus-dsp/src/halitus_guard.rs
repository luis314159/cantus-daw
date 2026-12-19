//! The register guard: what a player does when the reed jumps to the octave. The reference
//! re-renders a note at another breath until it holds its octave (`modal_sax.render`'s search
//! with `octave_check`); an instrument cannot, and its noises are seeded anew on every note,
//! so a low note at a loud dynamic can catch the bore's second mode on one note in several
//! (round 51: alto 56 ff on six seeds of eight at 8 s). The guard listens to the mouthpiece's
//! pressure at the note's frequency and at its octave; when the fundamental has fallen
//! `DROP_DB` under the octave for `HOLD_S`, it eases the breath by `DIP` for a moment — the
//! player's lip and air letting the upper regime go — and lets it back.
//!
//! It only listens until it acts: a note that never jumps renders the same bits as without it
//! (the multiply is skipped while the dip is 1).

use crate::math;

/// The octave over the fundamental, dB, held this long, before the guard acts.
pub const DROP_DB: f64 = 12.0;
pub const HOLD_S: f64 = 0.03;
/// Not in the first moments of a note (its attack sorts itself out).
pub const SETTLE_S: f64 = 0.12;
/// The breath's dip: depth, fall, hold and return (s), and the rest before another.
// 0.7: at 0.8, alto 56 ff still jumped on 3 seeds of 16 with both its acts spent, and
// tenor 46 pp on 1; at 0.7, none of the hard notes (alto 56 f/ff, tenor 46 pp/mf/ff, tenor
// 50 f/ff) on 16 seeds, and no more acts on the notes that fade (round 51's sweep).
pub const DIP: f64 = 0.7;
pub const FALL_S: f64 = 0.004;
pub const HOLD_DIP_S: f64 = 0.03;
pub const RISE_S: f64 = 0.03;
pub const REST_S: f64 = 0.2;
/// The most times it acts on one note. A note whose fundamental fades slowly on its own (tenor
/// 46 at mf, round 51: −10 dB of odd harmonics by 8 s without the guard) is no jump the dip
/// can undo, and dipping it again and again pushes it the rest of the way (24 acts, −31 dB);
/// a player who has tried twice stops fighting the reed.
pub const MAX_ACTS: u32 = 2;

/// What the guard does, the constants above unless the tools try others
/// (`Halitus::guard_shape`; never set by the engine).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shape {
    pub drop_db: f64,
    pub dip: f64,
    pub hold_s: f64,
    pub max_acts: u32,
}

impl Default for Shape {
    fn default() -> Shape {
        Shape {
            drop_db: DROP_DB,
            dip: DIP,
            hold_s: HOLD_DIP_S,
            max_acts: MAX_ACTS,
        }
    }
}

/// A band-pass (RBJ, constant 0 dB peak), f64.
#[derive(Clone, Debug, Default)]
struct Band {
    b0: f64,
    b2: f64,
    a1: f64,
    a2: f64,
    x1: f64,
    x2: f64,
    y1: f64,
    y2: f64,
}

impl Band {
    fn set(&mut self, f: f64, q: f64, sr: f64) {
        let w = 2.0 * std::f64::consts::PI * (f / sr).min(0.45);
        let (s, c) = (math::sin(w), math::cos(w));
        let alpha = s / (2.0 * q);
        let a0 = 1.0 + alpha;
        self.b0 = alpha / a0;
        self.b2 = -alpha / a0;
        self.a1 = -2.0 * c / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    fn clear(&mut self) {
        (self.x1, self.x2, self.y1, self.y2) = (0.0, 0.0, 0.0, 0.0);
    }

    #[inline]
    fn run(&mut self, x: f64) -> f64 {
        let y = self.b0 * x + self.b2 * self.x2 - self.a1 * self.y1 - self.a2 * self.y2;
        (self.x2, self.x1, self.y2, self.y1) = (self.x1, x, self.y1, y);
        y
    }
}

/// The guard of one voice, run at the output rate (48 kHz) on the mouthpiece's pressure.
#[derive(Clone, Debug, Default)]
pub struct Guard {
    sr: f64,
    f: f64,
    b1: Band,
    b2: Band,
    e1: f64,
    e2: f64,
    a: f64,
    /// Seconds since the note began, the condition's run, the dip's clock (< 0: none).
    t: f64,
    run: f64,
    dip_t: f64,
    rest: f64,
    /// How many times it acted on this note (telemetry and tests).
    pub acted: u32,
    /// Never act (the tuner's and the gate's comparison; never set by the engine).
    pub off: bool,
    pub shape: Shape,
}

impl Guard {
    pub fn new(sr: f64) -> Guard {
        Guard {
            sr,
            a: 1.0 - math::exp(-1.0 / (0.02 * sr)),
            dip_t: -1.0,
            ..Guard::default()
        }
    }

    /// A new note at `f` Hz.
    pub fn start(&mut self, f: f64) {
        self.f = 0.0;
        self.tune(f);
        self.b1.clear();
        self.b2.clear();
        (self.e1, self.e2, self.t, self.run, self.rest) = (0.0, 0.0, 0.0, 0.0, 0.0);
        self.dip_t = -1.0;
        self.acted = 0;
    }

    /// The note's sounding frequency moved (the bend, the tuning): the bands follow when it
    /// moved by more than half a percent.
    pub fn tune(&mut self, f: f64) {
        if self.f > 0.0 && (f / self.f - 1.0).abs() < 0.005 {
            return;
        }
        self.f = f;
        self.b1.set(f, 6.0, self.sr);
        self.b2.set(2.0 * f, 6.0, self.sr);
    }

    /// Listen to output samples of the mouthpiece's pressure (any chunk of a tick).
    #[inline]
    pub fn listen(&mut self, p: &[f32]) {
        for &x in p {
            let x = x as f64;
            let (u, v) = (self.b1.run(x), self.b2.run(x));
            self.e1 += self.a * (u * u - self.e1);
            self.e2 += self.a * (v * v - self.e2);
        }
    }

    /// A tick of `dt` seconds is over: the dip moves on, and the guard decides (only here,
    /// so the decision does not depend on how a host cuts its blocks).
    pub fn end_tick(&mut self, dt: f64, releasing: bool) {
        self.t += dt;
        self.rest = (self.rest - dt).max(0.0);
        if self.dip_t >= 0.0 {
            self.dip_t += dt;
            if self.dip_t >= FALL_S + self.shape.hold_s + RISE_S {
                self.dip_t = -1.0;
                self.rest = REST_S;
            }
            return;
        }
        if self.off
            || releasing
            || self.t < SETTLE_S
            || self.rest > 0.0
            || self.acted >= self.shape.max_acts
        {
            self.run = 0.0;
            return;
        }
        let jumped =
            self.e2 > 1e-14 && self.e1 * math::powf(10.0, self.shape.drop_db / 10.0) < self.e2;
        self.run = if jumped { self.run + dt } else { 0.0 };
        if self.run >= HOLD_S {
            self.dip_t = 0.0;
            self.run = 0.0;
            self.acted += 1;
        }
    }

    /// The breath's factor at `s` seconds into the current tick (`s` ≥ 0), or `None` when the
    /// guard is not acting (the breath untouched, to the bit).
    #[inline]
    pub fn dip(&self, s: f64) -> Option<f64> {
        if self.dip_t < 0.0 {
            return None;
        }
        let t = self.dip_t + s;
        let (dip, hold) = (self.shape.dip, self.shape.hold_s);
        let d = 1.0 - dip;
        Some(if t < FALL_S {
            1.0 - d * t / FALL_S
        } else if t < FALL_S + hold {
            dip
        } else {
            dip + d * ((t - FALL_S - hold) / RISE_S).min(1.0)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sine(f: f64, n: usize, at: usize) -> Vec<f32> {
        (0..n)
            .map(|i| {
                (0.3 * math::sin(2.0 * std::f64::consts::PI * f * (at + i) as f64 / 48_000.0))
                    as f32
            })
            .collect()
    }

    /// Feed `f` Hz for `secs` seconds a tick at a time; how many times it acted.
    fn feed(g: &mut Guard, f: f64, secs: f64) -> u32 {
        let ticks = (secs * 48_000.0 / 16.0) as usize;
        for k in 0..ticks {
            g.listen(&sine(f, 16, 16 * k));
            g.end_tick(16.0 / 48_000.0, false);
        }
        g.acted
    }

    #[test]
    fn it_never_acts_on_the_note_and_acts_on_its_octave_once_settled() {
        let mut g = Guard::new(48_000.0);
        g.start(220.0);
        assert_eq!(feed(&mut g, 220.0, 3.0), 0, "the note itself");
        assert!(g.dip(0.0).is_none());
        let mut g = Guard::new(48_000.0);
        g.start(220.0);
        assert_eq!(feed(&mut g, 440.0, 0.1), 0, "not in the attack");
        assert_eq!(feed(&mut g, 440.0, 0.06), 1, "past the attack, held 30 ms");
        // the dip: down to DIP and back, then a rest before another
        assert!(g.dip(0.0).is_some());
        assert_eq!(feed(&mut g, 440.0, FALL_S + HOLD_DIP_S + RISE_S + 0.001), 1);
        assert!(g.dip(0.0).is_none());
        assert_eq!(feed(&mut g, 440.0, REST_S - 0.01), 1, "resting");
        assert_eq!(feed(&mut g, 440.0, 0.06), 2);
        // and no more: a note that keeps falling to its octave is not fought for ever
        assert_eq!(feed(&mut g, 440.0, 2.0), MAX_ACTS);
        assert!(g.dip(0.0).is_none());
    }

    #[test]
    fn the_dip_falls_holds_and_returns() {
        let mut g = Guard::new(48_000.0);
        g.start(220.0);
        // up to the tick it acts on (feeding on would carry the dip past its fall)
        let mut k = 0;
        while g.acted == 0 {
            g.listen(&sine(440.0, 16, 16 * k));
            g.end_tick(16.0 / 48_000.0, false);
            k += 1;
            assert!(k < 48_000, "it never acted");
        }
        let d = |g: &Guard, s: f64| g.dip(s).unwrap();
        // just after acting: falling from 1 toward DIP
        assert!(d(&g, 0.0) <= 1.0 && d(&g, 0.0) > DIP);
        assert!((d(&g, FALL_S + 0.01) - DIP).abs() < 1e-12);
        assert!((d(&g, FALL_S + HOLD_DIP_S + RISE_S) - 1.0).abs() < 1e-12);
    }
}
