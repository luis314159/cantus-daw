//! One note of the saxophone: the player into the reed loop at twice the rate, decimated,
//! radiated through the note's FIR for its dynamic, coloured by the moving tilt, its level
//! following the breath (the reference's `synth`, streamed).

use super::bore::{layout, NoteTable, Tables};
use super::data;
use super::guard::Guard;
use super::noise::BandNoise;
use super::player::{Player, Tick};
use super::reed::{Decimator, Reed, MAX_MODES};
use super::{Instrument, SR, SR_LOOP, TICK};
use crate::aula_conv::{Convolver, State};
use crate::math;

/// Output samples per control tick.
pub const OUT_TICK: usize = TICK / data::OS;
/// The most shelves a note's ladder has.
pub const MAX_SHELVES: usize = 24;

/// The moving tilt: high shelves whose gains follow the tilt `ds` (plan §2, option B).
#[derive(Clone, Debug)]
pub struct Ladder {
    n: usize,
    cs: [f64; MAX_SHELVES],
    sn: [f64; MAX_SHELVES],
    gains: &'static [f64],
    q: [[f64; 5]; MAX_SHELVES],
    s: [[f64; 2]; MAX_SHELVES],
    /// The tilt the coefficients were made for (NaN: none yet).
    ds: f64,
}

impl Default for Ladder {
    fn default() -> Self {
        Ladder {
            n: 0,
            cs: [0.0; MAX_SHELVES],
            sn: [0.0; MAX_SHELVES],
            gains: &[],
            q: [[1.0, 0.0, 0.0, 0.0, 0.0]; MAX_SHELVES],
            s: [[0.0; 2]; MAX_SHELVES],
            ds: f64::NAN,
        }
    }
}

impl Ladder {
    /// The ladder of a note (its shelves' places re its nominal frequency `f`).
    pub fn load(&mut self, f: f64, pos: &'static [f64], gains: &'static [f64]) {
        let n = pos.len().min(MAX_SHELVES);
        self.n = n;
        for (k, p) in pos[..n].iter().enumerate() {
            let w0 = 2.0 * std::f64::consts::PI * f * math::exp2(*p) / SR;
            let (s, c) = math::sin_cos(w0);
            self.sn[k] = s;
            self.cs[k] = c;
        }
        self.gains = gains;
        self.s = [[0.0; 2]; MAX_SHELVES];
        self.ds = f64::NAN;
    }

    /// Each shelf's gain (dB) at tilt `ds`: the fitted rows interpolated in `ds`, held at
    /// the grid's ends.
    pub fn gain(&self, k: usize, ds: f64) -> f64 {
        let g = &data::DS_GRID;
        let row = |r: usize| self.gains[r * self.n + k];
        if ds <= g[0] {
            return row(0) * ds / g[0];
        }
        let last = g.len() - 1;
        if ds >= g[last] {
            return row(last) * ds / g[last];
        }
        for r in 0..last {
            if ds <= g[r + 1] {
                let a = (ds - g[r]) / (g[r + 1] - g[r]);
                return row(r) + (row(r + 1) - row(r)) * a;
            }
        }
        row(last)
    }

    /// The coefficients for tilt `ds` (RBJ's high shelf, S = 1).
    pub fn set(&mut self, ds: f64) {
        if ds == self.ds {
            return;
        }
        self.ds = ds;
        for k in 0..self.n {
            let g = self.gain(k, ds);
            // sqrt(A) = 10^(g/80) as one exp2, and A its square (the shelves are retuned on
            // every tick the tilt moves: two powf a shelf were a tenth of the voice)
            let sa = math::exp2(g * (std::f64::consts::LOG2_10 / 80.0));
            let a = sa * sa;
            let (cs, sn) = (self.cs[k], self.sn[k]);
            let alpha = sn / 2.0 * std::f64::consts::SQRT_2;
            let t = 2.0 * sa * alpha;
            let b0 = a * ((a + 1.0) + (a - 1.0) * cs + t);
            let b1 = -2.0 * a * ((a - 1.0) + (a + 1.0) * cs);
            let b2 = a * ((a + 1.0) + (a - 1.0) * cs - t);
            let a0 = (a + 1.0) - (a - 1.0) * cs + t;
            let a1 = 2.0 * ((a - 1.0) - (a + 1.0) * cs);
            let a2 = (a + 1.0) - (a - 1.0) * cs - t;
            self.q[k] = [b0 / a0, b1 / a0, b2 / a0, a1 / a0, a2 / a0];
        }
    }

    #[inline]
    pub fn run(&mut self, x: f64) -> f64 {
        let mut y = x;
        for k in 0..self.n {
            let [b0, b1, b2, a1, a2] = self.q[k];
            let s = &mut self.s[k];
            let o = b0 * y + s[0];
            s[0] = b1 * y - a1 * o + s[1];
            s[1] = b2 * y - a2 * o;
            y = o;
        }
        y
    }
}

/// How a note was asked to sound: everything decided at its start.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Start {
    pub inst: Instrument,
    /// The key it plays (inside the range).
    pub midi: u8,
    /// The dynamic's place, 0 (pp) … 4 (ff).
    pub dynamic: f64,
    pub aire_db: f64,
    pub vib_cents: f64,
    pub vib_rate: f64,
    pub seed: u64,
    /// The tuner's override of what the tables say: (the modes' scale, gamma, level dB).
    pub tune: Option<[f64; 3]>,
}

/// What the note interpolates from its dynamic: the tuned scale, the mouth pressure, the
/// level (dB), the static tilt.
pub fn by_dynamic(note: &NoteTable, d: f64) -> (f64, f64, f64, f64) {
    let d = d.clamp(0.0, 4.0);
    let i = (d.floor() as usize).min(3);
    let a = d - i as f64;
    let lerp = |x: f64, y: f64| if a == 0.0 { x } else { x + (y - x) * a };
    let (t0, t1) = (note.tune[i], note.tune[i + 1]);
    let gamma = lerp(data::GAMMA[i] * t0[1], data::GAMMA[i + 1] * t1[1]);
    (
        lerp(t0[0], t1[0]),
        gamma,
        lerp(t0[2], t1[2]),
        lerp(data::TILT[i], data::TILT[i + 1]),
    )
}

/// The reference's mouth pressure at a dynamic (the table's breath scale left out).
pub fn reference_gamma(d: f64) -> f64 {
    let d = d.clamp(0.0, 4.0);
    let i = (d.floor() as usize).min(3);
    let a = d - i as f64;
    if a == 0.0 {
        data::GAMMA[i]
    } else {
        data::GAMMA[i] + (data::GAMMA[i + 1] - data::GAMMA[i]) * a
    }
}

/// One voice.
#[derive(Clone, Debug)]
pub struct Voice {
    pub reed: Reed,
    dec: Decimator,
    pub player: Player,
    conv: Convolver,
    ladder: Ladder,
    shimmer: BandNoise,
    pub active: bool,
    pub key: u8,
    pub id: u64,
    pub midi: u8,
    /// The age stamp the unit steals by.
    pub order: u64,
    inst: Instrument,
    /// The note's FIR (its dynamic's anchor) and its static tilt there.
    anchor: usize,
    tilt_anchor: f64,
    tilt_now: f64,
    level: f64,
    /// Cents from outside the player: the bend, the fine tune, the tuning table.
    pub ext_cents: f64,
    /// The note's own fine pitch (its tuning expression), cents.
    pub expr_cents: f64,
    vib_tilt: f64,
    k: usize,
    prev: Tick,
    cur: Tick,
    pm: [f32; OUT_TICK],
    w_scaled: [f64; MAX_MODES],
    /// The register guard (`calamus_guard.rs`).
    pub guard: Guard,
    f_note: f64,
}

impl Voice {
    pub fn new(tables: &Tables) -> Voice {
        let note = &tables.inst(Instrument::Alto).notes[0];
        let state = Box::new(State::new(layout()));
        Voice {
            reed: Reed::new(SR_LOOP),
            dec: Decimator::default(),
            player: Player::new(),
            conv: Convolver::new(state, note.kernels[2].clone()),
            ladder: Ladder::default(),
            shimmer: BandNoise::new(40.0, 1500.0, SR),
            active: false,
            key: 0,
            id: 0,
            midi: 0,
            order: 0,
            inst: Instrument::Alto,
            anchor: 2,
            tilt_anchor: 0.0,
            tilt_now: 0.0,
            level: 1.0,
            ext_cents: 0.0,
            expr_cents: 0.0,
            vib_tilt: 0.0,
            k: 0,
            prev: Tick::default(),
            cur: Tick::default(),
            pm: [0.0; OUT_TICK],
            w_scaled: [0.0; MAX_MODES],
            guard: Guard::new(SR),
            f_note: 440.0,
        }
    }

    /// Start a note. No allocation: the kernels are shared, the state is the voice's own.
    pub fn start(&mut self, tables: &Tables, s: &Start, key: u8, id: u64, order: u64) {
        let note = tables.inst(s.inst).note(s.midi);
        let (mut scale, mut gamma, mut level_db, tilt) = by_dynamic(note, s.dynamic);
        if let Some([sc, g, l]) = s.tune {
            (scale, gamma, level_db) = (sc, g, l);
        }
        let n = note.w.len().min(MAX_MODES);
        for (o, w) in self.w_scaled[..n].iter_mut().zip(&note.w) {
            *o = w * scale;
        }
        self.reed.load(
            &self.w_scaled[..n],
            &note.data.q[..n],
            &note.c[..n],
            note.data.d,
        );
        self.dec.clear();
        self.anchor = (s.dynamic.round() as usize).min(4);
        self.tilt_anchor = data::TILT[self.anchor];
        self.tilt_now = tilt;
        if !self.conv.at_rest() {
            self.conv.reset();
        }
        let _ = self.conv.supply(note.kernels[self.anchor].clone(), None);
        self.ladder
            .load(note.data.f, note.data.shelf.pos, note.data.shelf.gains);
        self.player
            .start(gamma, s.aire_db, s.vib_cents, s.vib_rate, s.seed);
        self.player.accent_to(reference_gamma(s.dynamic));
        self.shimmer.seed(s.seed.wrapping_add(7));
        self.vib_tilt = if s.vib_cents != 0.0 { data::VIB.2 } else { 0.0 };
        self.level = math::powf(10.0, level_db / 20.0);
        self.expr_cents = 0.0;
        self.active = true;
        self.key = key;
        self.id = id;
        self.midi = s.midi;
        self.order = order;
        self.inst = s.inst;
        self.k = 0;
        self.prev = Tick::default();
        self.cur = Tick::default();
        self.f_note = note.data.f;
        self.guard.start(note.data.f);
    }

    /// A controller moved the dynamic while the note sounds: the mouth pressure, the level
    /// and the tilt follow (the note's FIR stays its start's).
    pub fn move_dynamic(&mut self, tables: &Tables, d: f64) {
        if !self.active {
            return;
        }
        let note = tables.inst(self.inst).note(self.midi);
        let (_, gamma, level_db, tilt) = by_dynamic(note, d);
        self.player.set_gamma(gamma);
        self.level = math::powf(10.0, level_db / 20.0);
        self.tilt_now = tilt;
    }

    pub fn release(&mut self) {
        self.player.release();
    }

    pub fn cut(&mut self) {
        self.player.cut();
    }

    /// Render and add into `out`. Returns whether it wrote anything.
    pub fn render(&mut self, tables: &Tables, out: &mut [f32]) -> bool {
        if !self.active {
            return false;
        }
        let mut at = 0;
        while at < out.len() && self.active {
            if self.k == 0 {
                self.begin_tick(tables);
            }
            let run = (OUT_TICK - self.k).min(out.len() - at);
            let k0 = self.k;
            for j in 0..run {
                let mut ab = [0.0; 2];
                for (h, o) in ab.iter_mut().enumerate() {
                    let i = 2 * (k0 + j) + h;
                    let (mut g, z, n, t) = self.player.sample(i);
                    if let Some(d) = self.guard.dip(i as f64 / SR_LOOP) {
                        g *= d;
                    }
                    *o = self.reed.step(g, z, n, t);
                }
                self.pm[j] = self.dec.push2(ab[0], ab[1]) as f32;
            }
            self.guard.listen(&self.pm[..run]);
            self.conv.process_mono(&mut self.pm[..run]);
            for j in 0..run {
                let fr = (k0 + j) as f64 / OUT_TICK as f64;
                let r = self.prev.r + (self.cur.r - self.prev.r) * fr;
                let follow = (1.0 + r).max(0.0);
                let sh = 0.115_129_254_649_702_28 * data::SHIMMER_DB * self.shimmer.next();
                let shim = 1.0 + sh + 0.5 * sh * sh;
                let y = self.ladder.run(self.pm[j] as f64) * follow * shim * self.level;
                out[at + j] += y as f32;
            }
            at += run;
            self.k = (k0 + run) % OUT_TICK;
            if self.k == 0 {
                let releasing = self.player.released();
                self.guard.end_tick(OUT_TICK as f64 / SR, releasing);
            }
            if self.k == 0 && self.finished() {
                self.active = false;
            }
        }
        true
    }

    fn begin_tick(&mut self, tables: &Tables) {
        let t = self.player.tick(&tables.breath);
        let ratio = math::exp2((t.cents + self.ext_cents) / 1200.0);
        self.reed.detune(ratio);
        self.guard.tune(self.f_note * ratio);
        let ds = data::TILT_LAW * t.rl + self.vib_tilt * t.vib + (self.tilt_now - self.tilt_anchor);
        self.ladder.set(ds);
        self.prev = if self.cur == Tick::default() {
            t
        } else {
            self.cur
        };
        self.cur = t;
    }

    fn finished(&self) -> bool {
        if self.cur.done && self.prev.done {
            return true; // the breath has stopped: the level follows it to nothing
        }
        self.player.reed_stopped() && self.reed.quiet(1e-9) && self.conv.at_rest()
    }

    /// Silence at once (a reset, or a voice stolen).
    pub fn kill(&mut self) {
        self.active = false;
        self.reed.clear();
        self.dec.clear();
        self.conv.reset();
    }

    pub fn instrument(&self) -> Instrument {
        self.inst
    }
}
