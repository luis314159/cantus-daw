//! One note of the saxophone: the player into the reed loop at twice the rate, decimated,
//! radiated through the note's FIR for its dynamic, coloured by the moving tilt, its level
//! following the breath, and the breath that leaks past the lips beside it (the reference's
//! `synth`, streamed).

use super::bore::{layout, NoteTable, Tables};
use super::data;
use super::guard::Guard;
use super::noise::BandNoise;
use super::player::{Articulation, Player, Tick};
use super::reed::{Decimator, Reed, Shadow, MAX_MODES};
use super::{Instrument, SR, SR_LOOP, TICK};
use crate::aula_conv::{Convolver, State};
use crate::math;

/// Output samples per control tick.
pub const OUT_TICK: usize = TICK / data::OS;
/// A slur's radiation (round 25, part 4), in output samples: each note's radiation hears its
/// own fingering's pressure — the old one the fingering left, held still and driven by the
/// reed's flow ([`Shadow`]), until the slide is through; the new one the loop's, whose modes
/// are its own from there — handed over in [`SPLIT`] (10 ms, a raised cosine). The old one then
/// rings out what it heard for [`RING`] and fades over [`RING_FADE`] (round 25, part 5: 0 and
/// 5 ms, fitted on the calibration scales; part 4's 10 and 10 left two pitches sounding
/// together longer).
pub const SPLIT: i64 = 480;
pub const RING: i64 = 0;
pub const RING_FADE: i64 = 240;
/// The slur's level guard: the headroom over the louder note's held level (dB), held while the
/// two radiations overlap (round 25, part 5: the register key's mode map took away the
/// lingering old register that needed 80 ms), and its smoothing (1 ms level, the gain down in
/// 0.2 ms and back up over 5 ms).
pub const LIM_HEAD_DB: f64 = 0.0;
const LIM_A: f64 = 1.0 / 48.0;
const LIM_DOWN: f64 = 1.0 / 10.0;
const LIM_UP: f64 = 1.0 / 240.0;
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

    /// A slur's new note (round 25): its shelves' places and rows, the filters' states kept
    /// where a shelf carries on (zeroing them mid-note is a click); a shelf it adds starts
    /// silent.
    pub fn retune(&mut self, f: f64, pos: &'static [f64], gains: &'static [f64]) {
        let was = self.n;
        let n = pos.len().min(MAX_SHELVES);
        self.n = n;
        for (k, p) in pos[..n].iter().enumerate() {
            let w0 = 2.0 * std::f64::consts::PI * f * math::exp2(*p) / SR;
            let (s, c) = math::sin_cos(w0);
            self.sn[k] = s;
            self.cs[k] = c;
        }
        for s in self.s.iter_mut().take(n).skip(was) {
            *s = [0.0; 2];
        }
        self.gains = gains;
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
    /// The tuner's override of what the tables say: (the modes' scale, gamma, level dB, the
    /// held level dB, the pivot octave).
    pub tune: Option<[f64; 5]>,
}

/// What the note interpolates from its dynamic.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ByDynamic {
    /// The tuned modes' scale.
    pub scale: f64,
    /// The mouth pressure: the dynamic's gamma with v21's offset, times its tuned scale.
    pub gamma: f64,
    /// The level, dB.
    pub level_db: f64,
    /// The static tilt, dB an octave.
    pub tilt: f64,
    /// The held note's level (dB re full scale; v23's leak is relative to it).
    pub held_db: f64,
    /// The held note's power-weighted octave (v24's colour wander turns about it).
    pub piv: f64,
}

/// What a note of `inst` interpolates from its dynamic `d` (0 … 4).
pub fn by_dynamic(note: &NoteTable, inst: Instrument, d: f64) -> ByDynamic {
    let d = d.clamp(0.0, 4.0);
    let i = (d.floor() as usize).min(3);
    let a = d - i as f64;
    let lerp = |x: f64, y: f64| if a == 0.0 { x } else { x + (y - x) * a };
    let (t0, t1) = (note.tune[i], note.tune[i + 1]);
    let midi = note.data.midi;
    // v64: the rest opening's factor on the breath (1: none)
    let g = |c: usize| {
        let t = inst.terms(midi, c);
        (data::GAMMA[c] + t.dgamma) * t.rest
    };
    ByDynamic {
        scale: lerp(t0[0], t1[0]),
        gamma: lerp(g(i) * t0[1], g(i + 1) * t1[1]),
        level_db: lerp(t0[2], t1[2]),
        tilt: lerp(data::TILT[i], data::TILT[i + 1]),
        held_db: lerp(t0[3], t1[3]),
        piv: lerp(t0[4], t1[4]),
    }
}

/// The tuner's loudness per dynamic (LUFS, pp … ff: `tune_halitus.py`'s `TARGET_LUFS`, the real
/// saxophones' law): what the level steps by between two anchors when a start cannot blend them.
pub const LAW_LUFS: [f64; 5] = [-26.0, -21.0, -18.0, -15.0, -12.0];
/// Two neighbour dynamics whose modes' scales differ by more than this play two registers of
/// the bore (round 6's top notes on the scaled bore's lower mode beside the note's own).
pub const REGISTER_JUMP: f64 = 0.05;

/// What a note **starts** with at dynamic `d`: [`by_dynamic`], except between two anchors
/// that play different registers of the bore (tenor E♭5 mf at scale 0.98, f at 1.71). There a
/// blended scale is no note at all (round 12: between mf and f the voice sounded 489–738 Hz for
/// 622), so the nearer anchor's breath, scale, pivot and held level are taken whole, and its
/// level moved along the loudness law, so the loudness still rises with the velocity.
pub fn by_dynamic_start(note: &NoteTable, inst: Instrument, d: f64) -> ByDynamic {
    let bd = by_dynamic(note, inst, d);
    let d = d.clamp(0.0, 4.0);
    let i = (d.floor() as usize).min(3);
    let a = d - i as f64;
    let (t0, t1) = (note.tune[i], note.tune[i + 1]);
    if a == 0.0 || (t1[0] / t0[0] - 1.0).abs() <= REGISTER_JUMP {
        return bd;
    }
    let k = if a < 0.5 { i } else { i + 1 };
    let t = note.tune[k];
    let step = LAW_LUFS[i] + (LAW_LUFS[i + 1] - LAW_LUFS[i]) * a - LAW_LUFS[k];
    ByDynamic {
        scale: t[0],
        gamma: {
            let tk = inst.terms(note.data.midi, k);
            (data::GAMMA[k] + tk.dgamma) * tk.rest * t[1]
        },
        level_db: t[2] + step,
        tilt: bd.tilt,
        held_db: t[3] + step,
        piv: t[4],
    }
}

/// One voice.
#[derive(Clone, Debug)]
pub struct Voice {
    pub reed: Reed,
    dec: Decimator,
    pub player: Player,
    conv: Convolver,
    /// Round 25: the slurred note's radiation, beside the sounding one from the slur (see
    /// [`SPLIT`]); the two then trade places. The unit's one spare, lent for the slur (a slur
    /// allocates nothing, and the unit holds one more convolver, not one a voice: one reed,
    /// one slur at a time); idle once `xf` < 0, and taken back by the next slur that needs it
    /// ([`Voice::lend`]).
    conv2: Option<Convolver>,
    pm2: [f32; OUT_TICK],
    /// Output samples since the slur began (< 0: no handover under way).
    xf: i64,
    /// Round 25, part 4: the fingering the slur left, held still and driven by the flow, its
    /// own decimation and output; `sh_on` while the old radiation hears it.
    sh_a: Shadow,
    dec_a: Decimator,
    pa: [f32; OUT_TICK],
    sh_on: bool,
    /// Output samples from the slur to the handover (the slide's length).
    split_at: i64,
    ladder: Ladder,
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
    pub vib_tilt: f64,
    k: usize,
    prev: Tick,
    cur: Tick,
    pm: [f32; OUT_TICK],
    w_scaled: [f64; MAX_MODES],
    /// v56: the modes' weights when the note plays on the scaled bore (its own mode damped).
    c_scaled: [f64; MAX_MODES],
    /// The register guard (`halitus_guard.rs`).
    pub guard: Guard,
    f_note: f64,
    /// v24: the pivot octave the colour's wander turns about.
    piv: f64,
    /// v23: the lip leak's two bands and their gains (0: the band is off).
    leak: [BandNoise; 2],
    leak_gain: [f64; 2],
    held_db: f64,
    /// v23's leak off for the next notes (the tuner's search; never set by the engine).
    pub leak_off: bool,
    /// Round 25, part 5: the register key's mode map on a slur (the tools may turn it off).
    pub register_map: bool,
    /// Another guard (headroom dB, length in output samples; 0: none) — the tools' trials.
    pub lim_trial: Option<(f64, i64)>,
    /// The handover, (split, ring, ring fade) in output samples ([`SPLIT`], [`RING`],
    /// [`RING_FADE`]; the tools may change it).
    pub hand: (i64, i64, i64),
    /// v52: the onset at the partials' level: 10^(onset_db / 20) - 1 (0: none), its time constant
    /// (s) and the output samples since the note's start.
    onset_gain: f64,
    onset_tau: f64,
    n_out: u64,
    /// A slur's level, from the old note's to the new one's over the slur (`slur_x` < 0: none).
    slur_from: f64,
    slur_to: f64,
    slur_x: f64,
    slur_dx: f64,
    /// The slur's length under way, ms.
    slur_ms: f64,
    /// The breath's dip over a slur: −`dip_depth` at its middle, a sine over twice the slur
    /// (`dip_x` < 0: none), in output samples.
    dip_x: f64,
    dip_dx: f64,
    dip_depth: f64,
    /// A slur's guard on the radiated level (`lim_left` output samples to go; 0: none): the
    /// radiation's two transfer functions are each a note's, and the pressure between the
    /// notes meets neither (up to 20 dB apart at a partial), so for the slur the output's
    /// short-term level is held under the louder note's held level + [`LIM_HEAD_DB`].
    lim_left: i64,
    lim_cap: f64,
    lim_env: f64,
    lim_g: f64,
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
            conv2: None,
            pm2: [0.0; OUT_TICK],
            xf: -1,
            sh_a: Shadow::default(),
            dec_a: Decimator::default(),
            pa: [0.0; OUT_TICK],
            sh_on: false,
            split_at: 0,
            ladder: Ladder::default(),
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
            c_scaled: [0.0; MAX_MODES],
            guard: Guard::new(SR),
            f_note: 440.0,
            piv: 0.0,
            leak: data::LEAK_BANDS.map(|(lo, hi)| BandNoise::new(lo, hi, SR)),
            leak_gain: [0.0; 2],
            held_db: -200.0,
            leak_off: false,
            register_map: true,
            lim_trial: None,
            hand: (SPLIT, RING, RING_FADE),
            onset_gain: 0.0,
            onset_tau: 0.09,
            n_out: 0,
            slur_from: 1.0,
            slur_to: 1.0,
            slur_x: -1.0,
            slur_dx: 0.0,
            slur_ms: 25.0,
            dip_x: -1.0,
            dip_dx: 0.0,
            dip_depth: 0.0,
            lim_left: 0,
            lim_cap: 1.0,
            lim_env: 0.0,
            lim_g: 1.0,
        }
    }

    /// Start a note. No allocation: the kernels are shared, the state is the voice's own.
    pub fn start(&mut self, tables: &Tables, s: &Start, key: u8, id: u64, order: u64) {
        // round 25: a note starts on parts as good as a new voice's (a slur leaves a voice's
        // reed, player and shelves where its last note took them; rest leaves them near zero,
        // not at it). Plain values, no allocation; the tools' sag switch is kept.
        let sag = self.player.sag;
        self.player = Player::new();
        self.player.sag = sag;
        self.reed = Reed::new(SR_LOOP);
        self.ladder = Ladder::default();
        self.guard = Guard::new(SR);
        self.leak = data::LEAK_BANDS.map(|(lo, hi)| BandNoise::new(lo, hi, SR));
        let note = tables.inst(s.inst).note(s.midi);
        let mut bd = by_dynamic_start(note, s.inst, s.dynamic);
        if let Some([sc, g, l, h, pv]) = s.tune {
            (bd.scale, bd.gamma, bd.level_db, bd.held_db, bd.piv) = (sc, g, l, h, pv);
        }
        let (scale, gamma, level_db, tilt) = (bd.scale, bd.gamma, bd.level_db, bd.tilt);
        let n = note.w.len().min(MAX_MODES);
        for (o, w) in self.w_scaled[..n].iter_mut().zip(&note.w) {
            *o = w * scale;
        }
        // v56: on the scaled bore (the top notes' lower mode plays the note) the fingering's own
        // mode sits at ~1.7 f, between the first two partials, where the real body has no
        // resonance: its weight goes down by `SCALED_DB` (`modal_sax.synth`'s `scaled_db`)
        let sdb = data::SCALED_DB[s.inst.index()];
        let c: &[f64] = if sdb != 0.0 && scale > data::SCALED_AT {
            self.c_scaled[..n].copy_from_slice(&note.c[..n]);
            let i0 = note.data.i_note as usize;
            if i0 < n {
                self.c_scaled[i0] *= math::powf(10.0, sdb / 20.0);
            }
            &self.c_scaled[..n]
        } else {
            &note.c[..n]
        };
        self.reed
            .load(&self.w_scaled[..n], &note.data.q[..n], c, note.data.d);
        let (wr_hz, qr, tau) = note.data.reed;
        self.reed.set_reed(wr_hz, qr, tau);
        self.dec.clear();
        self.anchor = (s.dynamic.round() as usize).min(4);
        let onset_db = s.inst.terms(s.midi, self.anchor).onset_db;
        self.onset_gain = if onset_db != 0.0 {
            math::powf(10.0, onset_db / 20.0) - 1.0
        } else {
            0.0
        };
        // v60: a settle per note has its own time
        self.onset_tau = if data::SETTLE_NOTE[s.inst.index()][self.anchor].is_empty() {
            data::ONSET_TAU[s.inst.index()][self.anchor]
        } else {
            super::bore::settle_at(s.inst.index(), self.anchor, s.midi as f64).1 / 1000.0
        };
        self.n_out = 0;
        self.slur_x = -1.0;
        self.dip_x = -1.0;
        self.lim_left = 0;
        self.lim_g = 1.0;
        self.lim_env = 0.0;
        self.tilt_anchor = data::TILT[self.anchor];
        self.tilt_now = tilt;
        // back to the stream's start every note: a convolver at rest keeps its block grid's
        // phase, and a note on a voice whose last one was tongued shut fell on other blocks
        // and rounded differently from a new unit's (round 8). `reset` clears nothing at rest.
        self.conv.reset();
        self.xf = -1;
        self.sh_on = false;
        let _ = self.conv.supply(note.kernels[self.anchor].clone(), None);
        self.ladder
            .load(note.data.f, note.data.shelf.pos, note.data.shelf.gains);
        let art = Articulation::of(s.inst, s.midi, s.dynamic);
        self.player
            .start(gamma, s.aire_db, s.vib_cents, s.vib_rate, s.seed, &art);
        // round 30: the engine's own vibrato tilt (`VIB_TILT`), not the reference's `VIB.2`
        self.vib_tilt = if s.vib_cents != 0.0 {
            data::VIB_TILT[art.inst]
        } else {
            0.0
        };
        self.level = math::powf(10.0, level_db / 20.0);
        self.piv = bd.piv;
        self.held_db = bd.held_db;
        for (j, b) in self.leak.iter_mut().enumerate() {
            b.seed(s.seed.wrapping_add(9 + 2 * j as u64));
        }
        self.set_leak(&art);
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

    /// A slur (round 25): the next note without the tongue. The reed keeps vibrating while the
    /// fingering changes: the bore's modes slide to the new note's over [`data::SLUR_MS`] (a
    /// tone hole opening or closing, the modes' Q dipping by [`data::SLUR_LOSS`] mid-way;
    /// `trial`, the tools' trials: another length and loss), the
    /// oscillation follows them, and the breath, the level, the radiation and the round-5
    /// terms move to the new note's; the attack is not played again. No allocation.
    pub fn slur(
        &mut self,
        tables: &Tables,
        s: &Start,
        key: u8,
        id: u64,
        trial: Option<(f64, f64, f64)>,
        spare: &mut Option<Convolver>,
    ) {
        let k = s.inst.index();
        let (ms, loss, dip) =
            trial.unwrap_or((data::SLUR_MS[k], data::SLUR_LOSS[k], data::SLUR_DIP[k]));
        self.slur_ms = ms.max(1.0);
        self.dip_depth = dip.clamp(0.0, 0.5);
        self.dip_x = if self.dip_depth > 0.0 { 0.0 } else { -1.0 };
        self.dip_dx = 1000.0 / (2.0 * self.slur_ms * SR);
        let note = tables.inst(s.inst).note(s.midi);
        let mut bd = by_dynamic_start(note, s.inst, s.dynamic);
        if let Some([sc, g, l, h, pv]) = s.tune {
            (bd.scale, bd.gamma, bd.level_db, bd.held_db, bd.piv) = (sc, g, l, h, pv);
        }
        let n = note.w.len().min(MAX_MODES);
        for (o, w) in self.w_scaled[..n].iter_mut().zip(&note.w) {
            *o = w * bd.scale;
        }
        self.c_scaled[..n].copy_from_slice(&note.c[..n]);
        let sdb = data::SCALED_DB[s.inst.index()];
        if sdb != 0.0 && bd.scale > data::SCALED_AT {
            let i0 = note.data.i_note as usize;
            if i0 < n {
                self.c_scaled[i0] *= math::powf(10.0, sdb / 20.0);
            }
        }
        // the fingering left, held still where the loop has it, its pressure decimated alike
        self.sh_a.hold(&self.reed);
        self.dec_a = self.dec.clone();
        // round 25, part 5: across the register key the mode that plays moves to the mode that
        // will play (the one nearest each note's own pitch)
        let shift = if self.register_map {
            let tw = std::f64::consts::TAU;
            let from = self.reed.mode_near(tw * self.f_note) as isize;
            let mut to = 0;
            for (j, w) in self.w_scaled[..n].iter().enumerate() {
                if (w - tw * note.data.f).abs() < (self.w_scaled[to] - tw * note.data.f).abs() {
                    to = j;
                }
            }
            from - to as isize
        } else {
            0
        };
        self.reed.slur_to(
            &self.w_scaled[..n],
            &note.data.q[..n],
            &self.c_scaled[..n],
            note.data.d,
            loss.clamp(0.0, 0.95),
            note.data.reed,
            shift,
            note.data.f / self.f_note,
        );
        self.anchor = (s.dynamic.round() as usize).min(4);
        self.onset_gain = 0.0;
        self.tilt_anchor = data::TILT[self.anchor];
        self.tilt_now = bd.tilt;
        // the new radiation on a second convolver, crossfaded in once it has heard enough
        self.fade_to(note.kernels[self.anchor].clone(), spare);
        self.sh_on = self.xf >= 0;
        self.split_at = (self.slur_ms / 1000.0 * SR) as i64;
        self.ladder
            .retune(note.data.f, note.data.shelf.pos, note.data.shelf.gains);
        let art = Articulation::of(s.inst, s.midi, s.dynamic);
        self.player.set_dynamic(bd.gamma, &art);
        let to = math::powf(10.0, bd.level_db / 20.0);
        self.slur_from = self.level_now();
        self.slur_to = to;
        self.slur_x = 0.0;
        self.slur_dx = 1000.0 / (self.slur_ms * SR);
        self.level = to;
        // the guard on the level: the louder of the two notes' held levels, plus the headroom
        let held = self.held_db.max(bd.held_db);
        let (sp, rg, rf) = self.hand;
        let overlap = (self.slur_ms / 1000.0 * SR) as i64 + sp + rg + rf;
        let (head, len) = self.lim_trial.unwrap_or((LIM_HEAD_DB, overlap));
        if held > -100.0 && len > 0 {
            self.lim_cap = math::powf(10.0, (held + head) / 20.0);
            self.lim_left = len;
        }
        self.piv = bd.piv;
        self.held_db = bd.held_db;
        self.set_leak(&art);
        self.expr_cents = 0.0;
        self.key = key;
        self.id = id;
        self.midi = s.midi;
        self.f_note = note.data.f;
        self.guard.start(note.data.f);
    }

    /// The slur's radiation: a crossfade under way is finished at once (the faded-in convolver
    /// becomes the sounding one); the second (this voice's, or else `spare`) is cleared and
    /// given `kernel`. With neither (another voice's slur still fading), the sounding
    /// convolver takes the kernel itself, level by level.
    fn fade_to(
        &mut self,
        kernel: std::sync::Arc<crate::aula_kernel::Kernel>,
        spare: &mut Option<Convolver>,
    ) {
        if self.conv2.is_none() {
            self.conv2 = spare.take();
        }
        match &mut self.conv2 {
            Some(c2) => {
                if self.xf >= 0 {
                    std::mem::swap(&mut self.conv, c2);
                }
                c2.reset();
                let _ = c2.supply(kernel, None);
                self.xf = 0;
            }
            None => {
                let _ = self.conv.supply(kernel, None);
                self.xf = -1;
            }
        }
    }

    /// The spare convolver back from a voice whose slur has faded (none while one fades).
    pub fn lend(&mut self) -> Option<Convolver> {
        if self.xf < 0 {
            self.conv2.take()
        } else {
            None
        }
    }

    /// The output's level now: mid-slur, between the two notes'.
    fn level_now(&self) -> f64 {
        if self.slur_x < 0.0 {
            return self.level;
        }
        let e = 0.5 - 0.5 * math::cos(std::f64::consts::PI * self.slur_x);
        self.slur_from + (self.slur_to - self.slur_from) * e
    }

    /// Whether the note's breath still holds (not released): a slur can follow it.
    pub fn holding(&self) -> bool {
        self.active && !self.player.released()
    }

    /// A controller moved the dynamic while the note sounds: the mouth pressure, the level
    /// and the tilt follow (the note's FIR stays its start's).
    pub fn move_dynamic(&mut self, tables: &Tables, d: f64) {
        if !self.active {
            return;
        }
        let note = tables.inst(self.inst).note(self.midi);
        let bd = by_dynamic(note, self.inst, d);
        let art = Articulation::of(self.inst, self.midi, d);
        self.player.set_dynamic(bd.gamma, &art);
        self.level = math::powf(10.0, bd.level_db / 20.0);
        self.tilt_now = bd.tilt;
        self.piv = bd.piv;
        self.held_db = bd.held_db;
        self.set_leak(&art);
    }

    /// v23's leak gains: each band's re the held note, times the held note's level.
    fn set_leak(&mut self, art: &Articulation) {
        let held = if self.held_db > -100.0 && !self.leak_off {
            math::powf(10.0, self.held_db / 20.0)
        } else {
            0.0
        };
        self.leak_gain = art.leak.map(|g| g * held);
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
                let mut sa = [0.0; 2];
                // round 25: the breath dips while a slur changes the fingering
                let dip = if self.dip_x >= 0.0 {
                    let d = 1.0 - self.dip_depth * math::sin(std::f64::consts::PI * self.dip_x);
                    self.dip_x += self.dip_dx;
                    if self.dip_x >= 1.0 {
                        self.dip_x = -1.0;
                    }
                    d
                } else {
                    1.0
                };
                for (h, o) in ab.iter_mut().enumerate() {
                    let i = 2 * (k0 + j) + h;
                    let (mut g, push, z, n, t) = self.player.sample(i);
                    g *= dip;
                    if let Some(d) = self.guard.dip(i as f64 / SR_LOOP) {
                        g *= d;
                    }
                    *o = self.reed.step(g, push, z, n, t);
                    if self.sh_on {
                        let (du, u) = self.reed.flow();
                        sa[h] = self.sh_a.step(du, u);
                    }
                }
                self.pm[j] = self.dec.push2(ab[0], ab[1]) as f32;
                if self.sh_on {
                    self.pa[j] = self.dec_a.push2(sa[0], sa[1]) as f32;
                }
            }
            self.guard.listen(&self.pm[..run]);
            let fading = self.xf >= 0 && self.conv2.is_some();
            if fading {
                // each radiation hears its own fingering: the old the held one's pressure, the
                // new the loop's once the slide is through
                for j in 0..run {
                    let i = self.xf + j as i64 - self.split_at;
                    let va = if self.sh_on { self.pa[j] } else { self.pm[j] };
                    let vb = self.pm[j];
                    if i < 0 {
                        self.pm2[j] = 0.0;
                        self.pm[j] = va;
                    } else if i >= self.hand.0 {
                        self.pm2[j] = vb;
                        self.pm[j] = 0.0;
                    } else {
                        let x = i as f64 / self.hand.0 as f64;
                        let g = (0.5 - 0.5 * math::cos(std::f64::consts::PI * x)) as f32;
                        self.pm2[j] = g * vb;
                        self.pm[j] = (1.0 - g) * va;
                    }
                }
                if let Some(c2) = &mut self.conv2 {
                    c2.process_mono(&mut self.pm2[..run]);
                }
            }
            self.conv.process_mono(&mut self.pm[..run]);
            if fading {
                let (_, ring, ring_fade) = self.hand;
                let ring0 = self.split_at + self.hand.0 + ring;
                for j in 0..run {
                    let i = self.xf - ring0;
                    // the old radiation rings out, then fades; past it the new one alone, to
                    // the bit, wherever a block ends
                    if i >= ring_fade {
                        self.pm[j] = self.pm2[j];
                    } else if i > 0 {
                        let x = i as f64 / ring_fade as f64;
                        let g = (0.5 + 0.5 * math::cos(std::f64::consts::PI * x)) as f32;
                        self.pm[j] = self.pm2[j] + g * self.pm[j];
                    } else {
                        self.pm[j] += self.pm2[j];
                    }
                    self.xf += 1;
                }
                if self.xf >= ring0 + ring_fade {
                    if let Some(c2) = &mut self.conv2 {
                        std::mem::swap(&mut self.conv, c2);
                    }
                    self.xf = -1;
                    self.sh_on = false;
                }
            }
            let leaks = self.leak_gain[0] > 0.0 || self.leak_gain[1] > 0.0;
            for j in 0..run {
                let fr = (k0 + j) as f64 / OUT_TICK as f64;
                let r = self.prev.r + (self.cur.r - self.prev.r) * fr;
                let follow = (1.0 + r).max(0.0);
                let lv = if self.slur_x >= 0.0 {
                    let l = self.level_now();
                    self.slur_x += self.slur_dx;
                    if self.slur_x >= 1.0 {
                        self.slur_x = -1.0;
                    }
                    l
                } else {
                    self.level
                };
                let mut y = self.ladder.run(self.pm[j] as f64) * follow * lv;
                if self.lim_left > 0 {
                    // a short-term level (1 ms), and a gain that falls at once and rises over 5 ms
                    self.lim_env += LIM_A * (y * y - self.lim_env);
                    let rms = self.lim_env.sqrt();
                    let want = if rms > self.lim_cap {
                        self.lim_cap / rms
                    } else {
                        1.0
                    };
                    let k = if want < self.lim_g { LIM_DOWN } else { LIM_UP };
                    self.lim_g += k * (want - self.lim_g);
                    self.lim_left -= 1;
                    if self.lim_left == 0 {
                        self.lim_g = 1.0;
                    }
                    y *= self.lim_g;
                }
                if self.onset_gain != 0.0 {
                    // v52: full before the tongue lets go, gone with the settle's time after
                    let t = self.n_out as f64 / SR - data::TONGUE_MS / 1000.0;
                    y *= 1.0 + self.onset_gain * math::exp(-t.max(0.0) / self.onset_tau);
                }
                self.n_out += 1;
                if leaks {
                    // v23: the breath past the lips, beside the note, riding the breath
                    let b = (self.prev.b + (self.cur.b - self.prev.b) * fr).max(0.0);
                    for (n, g) in self.leak.iter_mut().zip(self.leak_gain) {
                        if g > 0.0 {
                            y += g * b * n.next();
                        }
                    }
                }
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
        let mut t = self.player.tick(&tables.breath);
        let ratio = math::exp2((t.cents + self.ext_cents) / 1200.0);
        if self.reed.sliding() {
            self.reed
                .slide(TICK as f64 / (self.slur_ms / 1000.0 * SR_LOOP));
        }
        self.reed.detune(ratio);
        if self.sh_on {
            self.sh_a.detune(ratio);
        }
        self.guard.tune(self.f_note * ratio);
        let ds = data::TILT_LAW * t.rl
            + self.vib_tilt * t.vib
            + t.cw
            + t.oc
            + (self.tilt_now - self.tilt_anchor);
        self.ladder.set(ds);
        // v24: the colour's wander turns about the pivot octave, so the level holds still;
        // v36: the onset's colour about it too (the power holds, the loudness dips with it)
        if t.cw != 0.0 || t.oc != 0.0 {
            let g = math::exp2(-(t.cw + t.oc) * self.piv * (std::f64::consts::LOG2_10 / 20.0));
            t.r = (1.0 + t.r) * g - 1.0;
        }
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
        self.xf < 0 && self.player.reed_stopped() && self.reed.quiet(1e-9) && self.conv.at_rest()
    }

    /// Silence at once (a reset, or a voice stolen).
    pub fn kill(&mut self) {
        self.active = false;
        self.reed.clear();
        self.dec.clear();
        self.conv.reset();
        if let Some(c2) = &mut self.conv2 {
            c2.reset();
        }
        self.xf = -1;
        self.sh_on = false;
    }

    pub fn instrument(&self) -> Instrument {
        self.inst
    }
}
