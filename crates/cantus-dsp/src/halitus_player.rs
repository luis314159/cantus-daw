//! The player (the reference's `controls`), streamed: what the reed loop reads each sample —
//! the mouth pressure gamma, the embouchure zeta, the flow noise, the tongue's opening — and
//! each control tick — the modes' detune in cents, and the breath that the level and the
//! colour follow.
//!
//! Time here is the note's: loop samples from its start (the reference's `t - PRE`). The
//! deterministic shapes are the reference's closed forms; the breath's smoothing, which the
//! reference does with a zero-phase `filtfilt`, comes from tables computed the same way at
//! load ([`super::bore::Breath`]) for the attack and the release, with the wander's share
//! filtered causally with the same magnitude.
//!
//! Round 4 (v16–v20): no shimmer, the jitter halved, the turbulence trimmed by the register
//! (v16); the breath's and the pitch's wander low-passed at 3 Hz, the breath's a quarter as
//! deep and the embouchure's three times (v17); the tongue's push on the reed and the low
//! notes' accent (v18); a slow drift on the breath the level and the colour follow (v20).
//!
//! Round 5 (v21–v27): per note, the mouth pressure's offset (v21, in the voice's
//! [`super::voice::by_dynamic`]), the turbulence with the jitter following it down (v22), the
//! lip's and the breath's wander scaled and the colour's own wander (v24); the held note's sag
//! (v24); and the release the anechoic takes have (v27).
//!
//! Round 7 (v29): of the held note's slow course (the breath's wander and the drift) the colour
//! follows only [`data::COLOUR_HOLD`] of the law; the attack, the accent and the release keep
//! all of it.

use super::bore::{release_stop, settle_at, Breath};
use super::data;
use super::noise::{BandNoise, Biquad, Pink};
use super::{Instrument, SR_LOOP, TICK};
use crate::math;

/// The control rate, Hz.
pub const FS_CTRL: f64 = SR_LOOP / TICK as f64;
/// Control ticks of lead-in for the slow noises at a note's start (the reference keeps the
/// middle of a longer draw, so its wander is stationary from the first sample).
pub const WARM: usize = 900;
/// v20's drift is drawn at 100 Hz (as the reference draws it) every this many ticks, and
/// interpolated between.
pub const DRIFT_EVERY: usize = 30;
/// The drift's rate, Hz.
pub const FS_DRIFT: f64 = FS_CTRL / DRIFT_EVERY as f64;
/// The drift's lead-in, drift steps (10 s: its 0.15 Hz filter forgets its start).
pub const DRIFT_WARM: usize = 1000;
/// v24's sag turns about this many seconds after the onset (the reference turns it about the
/// held part's middle, which a note that is still playing does not know; 1.25 s is the deep
/// renders' middle, `docs/winds/port-plan.md` §8.1), and holds from the note-off.
pub const SAG_PIVOT: f64 = 1.25;
/// v24's colour wander: its slow part's low-pass, Hz (drawn at [`FS_DRIFT`] as the drift).
pub const COLOUR_SLOW_HZ: f64 = 1.0;

/// A note's round-4 and round-5 terms, from its instrument, key and dynamic (each per-dynamic
/// table interpolated over the continuous dynamic as the others are).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Articulation {
    /// v16's turbulence trim and v22's turbulence per note, dB.
    pub trim_db: f64,
    /// v22: the jitter's gain (the turbulence's where that is cut, never over 1).
    pub jitter: f64,
    /// v24: the scales on the lip's and the breath's wander.
    pub wander_z: f64,
    pub wander_g: f64,
    /// v24: the colour's own wander, dB an octave rms (its 1/f part, its slow part).
    pub colour_fast: f64,
    pub colour_slow: f64,
    /// v23: the lip leak's two bands, their gain re the held note (0: none).
    pub leak: [f64; 2],
    /// v27: the release's dynamic classes and the share of the second.
    pub class: (usize, usize, f64),
    /// v18's tongue push on the reed (the mouth pressure's units), let go with the tongue.
    pub push: f64,
    /// v18's low notes' accent on the breath the level follows, dB.
    pub accent_db: f64,
    /// The instrument's index (the accent's decay is the instrument's).
    pub inst: usize,
    /// v34: the breath's settle after the tongue's release, on the level only: the two
    /// neighbour dynamics (pp … ff as 0 … 4) and the share of each, already weighted.
    pub settle: [(usize, f64); 2],
    /// v60: the note's place from its instrument's lowest (the settle per note's curve).
    pub note: usize,
    /// v36: the onset's colour, the two neighbour dynamics' τ (ms) and amplitude (dB an
    /// octave, already weighted; per note since v58); the tilt is −A e^(−t/τ) from the
    /// tongue's release.
    pub onset: [(f64, f64); 2],
    /// v58: the burst of air at the tongue's release, the two neighbour dynamics' τ (ms) and dB
    /// (already weighted): the turbulence times 10^(Σ A e^(−t/τ) / 20), t from the release.
    pub burst: [(f64, f64); 2],
    /// v39: the held note's bloom, the two neighbour dynamics and the weight of each (their
    /// shares and times in [`data::BLOOM`]).
    pub bloom: [(usize, f64); 2],
    /// v64: the reed channel's flow coefficient re [`data::ZETA`] (the rest opening's 1 / √a);
    /// 1: none.
    pub zeta_mul: f64,
}

impl Articulation {
    pub fn of(inst: Instrument, midi: u8, dynamic: f64) -> Articulation {
        let d = dynamic.clamp(0.0, 4.0);
        let i = (d.floor() as usize).min(3);
        let a = d - i as f64;
        let lerp = |x: f64, y: f64| if a == 0.0 { x } else { x + (y - x) * a };
        let m = midi as f64;
        let k = inst.index();
        let trim = |c: usize| {
            let (db, from, to) = data::NOISE_TRIM[k][c];
            db * ((m - from) / (to - from)).clamp(0.0, 1.0)
        };
        let (acc_db, _, full, zero, on) = data::ACCENT_LOW[k];
        let accent = |c: usize| on[c] * acc_db * ((zero - m) / (zero - full)).clamp(0.0, 1.0);
        let (t0, t1) = (inst.terms(midi, i), inst.terms(midi, i + 1));
        let db = |x: f64| math::powf(10.0, x / 20.0);
        let jit = |x: f64| if x < 0.0 { db(x) } else { 1.0 };
        let leak = |j: usize| {
            let g = |x: f64| if x > -100.0 { db(x) } else { 0.0 };
            lerp(g(t0.leak_db[j]), g(t1.leak_db[j]))
        };
        let (c0, c1) = (data::CLASS_OF[i], data::CLASS_OF[i + 1]);
        Articulation {
            trim_db: lerp(trim(i) + t0.noise_db, trim(i + 1) + t1.noise_db),
            jitter: lerp(jit(t0.noise_db), jit(t1.noise_db)),
            wander_z: lerp(t0.wander_z, t1.wander_z),
            wander_g: lerp(t0.wander_g, t1.wander_g),
            colour_fast: lerp(t0.colour_fast, t1.colour_fast),
            colour_slow: lerp(t0.colour_slow, t1.colour_slow),
            leak: [leak(0), leak(1)],
            class: if c0 == c1 { (c0, c0, 0.0) } else { (c0, c1, a) },
            push: {
                // round 6: the low notes' push at every dynamic, the larger of the two
                let (lp, full, gone) = data::LOW_PUSH[k];
                let low = lp * ((gone - m) / (gone - full)).clamp(0.0, 1.0);
                lerp(data::TONGUE_PUSH[i], data::TONGUE_PUSH[i + 1]).max(low)
            },
            accent_db: lerp(accent(i), accent(i + 1)),
            inst: k,
            settle: [
                (i, settle_at(k, i, m).0 * (1.0 - a)),
                (i + 1, settle_at(k, i + 1, m).0 * a),
            ],
            note: midi.saturating_sub(inst.range().0) as usize,
            onset: [(t0.oc_ms, t0.oc_db * (1.0 - a)), (t1.oc_ms, t1.oc_db * a)],
            burst: [
                (t0.burst_ms, t0.burst_db * (1.0 - a)),
                (t1.burst_ms, t1.burst_db * a),
            ],
            bloom: [(i, 1.0 - a), (i + 1, a)],
            zeta_mul: lerp(t0.zeta_mul, t1.zeta_mul),
        }
    }

    /// When the breath stops after the note-off (the later of the two classes'), s.
    pub fn release_stop(&self) -> f64 {
        release_stop(self.class.0).max(release_stop(self.class.1))
    }
}

impl Default for Articulation {
    fn default() -> Self {
        Articulation {
            trim_db: 0.0,
            jitter: 1.0,
            wander_z: 1.0,
            wander_g: 1.0,
            colour_fast: 0.0,
            colour_slow: 0.0,
            leak: [0.0; 2],
            class: (1, 1, 0.0),
            push: 0.0,
            accent_db: 0.0,
            inst: 0,
            settle: [(0, 0.0), (1, 0.0)],
            note: 0,
            onset: [(50.0, 0.0), (50.0, 0.0)],
            burst: [(30.0, 0.0), (30.0, 0.0)],
            bloom: [(0, 0.0), (1, 0.0)],
            zeta_mul: 1.0,
        }
    }
}

/// The breath's attack (`rise`), `s` seconds after the note's start: a raised cosine over
/// `t_attack` from the tongue's release.
pub fn rise(s: f64) -> f64 {
    let t_rel = data::TONGUE_MS / 1000.0;
    let r = ((s - t_rel) / data::T_ATTACK.max(1e-3)).clamp(0.0, 1.0);
    0.5 - 0.5 * math::cos(std::f64::consts::PI * r)
}

/// Round 31: the level's swing (dB, the wave's amplitude) for `per10` dB per 10 cents at `cents`:
/// the straight line to `VIB_KNEE.0` cents (the takes' depths; the same bits as round 30), then
/// leaving it with its slope and bending towards `VIB_KNEE.1` dB, so more vibrato still swings
/// more and never past the takes' swing.
pub fn vib_swing(per10: f64, cents: f64) -> f64 {
    let (knee, top) = data::VIB_KNEE;
    let k = per10 * cents / 10.0;
    if cents <= knee {
        return k;
    }
    let at = per10 * knee / 10.0;
    if at >= top {
        return at;
    }
    let room = top - at;
    top - room * math::exp(-(per10 / 10.0) * (cents - knee) / room)
}

/// The jaw's vibrato wave at `s` seconds after the note's start (the reference's
/// `vib_wave`): it starts after 0.25 s and grows over 0.4 s.
pub fn vib_wave(s: f64, rate: f64) -> f64 {
    let t = s - 0.25;
    if t <= 0.0 {
        return 0.0;
    }
    math::sin(2.0 * std::f64::consts::PI * rate * t) * (t / 0.4).clamp(0.0, 1.0)
}

/// What one control tick hands the voice.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Tick {
    /// The modes' detune, cents (the player's own; the bend and the tuning come on top).
    pub cents: f64,
    /// The breath re its held value, through 30 Hz (`r`, the level) and 8 Hz (`rl`, the
    /// colour), zero-phase as the reference smooths them.
    pub r: f64,
    pub rl: f64,
    /// The vibrato's wave (for its antiphase tilt), 0 when off.
    pub vib: f64,
    /// v24: the colour's own wander, dB an octave (turned about the note's pivot octave).
    pub cw: f64,
    /// v36: the onset's colour, dB an octave (≤ 0; turned about the note's loudness octave).
    pub oc: f64,
    /// The breath the level follows (30 Hz), without the colour's share: v23's leak rides it.
    pub b: f64,
    /// Whether the breath has stopped for good: the voice may end once its tail has rung.
    pub done: bool,
}

/// One voice's player.
#[derive(Clone, Debug)]
pub struct Player {
    // the noises (the reference's seed + 1 … + 7)
    wander_g: Pink,
    wander_z: Pink,
    pitch: Pink,
    flutter: BandNoise,
    jitter: BandNoise,
    flow: BandNoise,
    /// v17: the breath's and the pitch's wander through 3 Hz (twice each: |H|²).
    lp_g: [Biquad; 2],
    lp_c: [Biquad; 2],
    /// v20: the slow drift, at [`FS_DRIFT`], unit deviation; this step's and the next.
    drift: BandNoise,
    dr: (f64, f64),
    dc: usize,
    /// The wander's share of the breath, through 30 and 8 Hz (twice each: |H|²).
    w30: [Biquad; 2],
    w8: [Biquad; 2],
    /// v24: the colour's wander, its 1/f part and its slow part (at [`FS_DRIFT`], this step's
    /// and the next, on the drift's counter).
    colour: Pink,
    cslow: BandNoise,
    cs: (f64, f64),
    /// The round-5 terms the note plays with (the wanders' scales, the jitter's gain, the
    /// colour's depths, the release's classes).
    art: Articulation,
    /// When the breath stops after the note-off, s (the release's classes').
    t_stop: f64,
    /// v24's sag on (off only for the tuner's breath search, as the reference's).
    pub sag: bool,
    // the note
    /// Loop samples since the note's start.
    pub t: u64,
    /// The note-off's loop sample, if it came.
    off: Option<u64>,
    /// A tongue-stop's loop sample (a new note cut this one).
    cut: Option<u64>,
    /// The mouth pressure for the held note (the dynamic's gamma times its tuned scale),
    /// smoothed toward `g_target` when the dynamic moves with a controller.
    g0: f64,
    g_target: f64,
    noise_gain: f64,
    /// «Aire» on the turbulence (its gain), and v16's trim, smoothed toward its target as the
    /// mouth pressure is.
    aire: f64,
    trim: f64,
    trim_target: f64,
    /// v64: the flow coefficient's factor, smoothed toward its target as the mouth pressure is.
    zm: f64,
    zm_target: f64,
    /// v18: the tongue's push, and the accent's gain − 1 and its instrument.
    push: f64,
    accent: f64,
    acc_inst: usize,
    pub vib_cents: f64,
    pub vib_rate: f64,
    /// Round 30: the vibrato's swing of the level, (dB per 10 cents, phase re the pitch's wave,
    /// degrees) (`data::VIB_AM`; 0 with the vibrato off): a gain on the output, no phase moved.
    vib_am: (f64, f64),
    /// Round 31: the swing's gain at this depth, dB (`vib_swing`).
    vib_k: f64,
    // the tick's interpolation: the wanders at this tick and the next
    wg: (f64, f64),
    wz: (f64, f64),
    overshoot: f64,
    overshoot_k: f64,
}

impl Player {
    pub fn new() -> Player {
        let lp = |fc: f64| Biquad::butter(fc, FS_CTRL, false);
        let law = |fc: f64| Biquad::law(fc, FS_CTRL);
        Player {
            wander_g: Pink::new(data::FLUCT_HI, FS_CTRL),
            wander_z: Pink::new(data::FLUCT_HI, FS_CTRL),
            pitch: Pink::new(data::FLUCT_HI, FS_CTRL),
            flutter: BandNoise::new(8.0, 25.0, FS_CTRL),
            jitter: BandNoise::new(40.0, 1500.0, FS_CTRL),
            flow: BandNoise::new(data::NOISE_BAND.0, data::NOISE_BAND.1, SR_LOOP),
            lp_g: [lp(data::FLUCT_LP), lp(data::FLUCT_LP)],
            lp_c: [lp(data::FLUCT_LP), lp(data::FLUCT_LP)],
            drift: BandNoise::slow(data::DRIFT_HZ, FS_DRIFT),
            dr: (0.0, 0.0),
            dc: 0,
            w30: [lp(30.0), lp(30.0)],
            w8: [law(data::LAW_HI), law(data::LAW_HI)],
            colour: Pink::new(data::FLUCT_HI, FS_CTRL),
            cslow: BandNoise::slow(COLOUR_SLOW_HZ, FS_DRIFT),
            cs: (0.0, 0.0),
            art: Articulation::default(),
            t_stop: release_stop(1),
            sag: true,
            t: 0,
            off: None,
            cut: None,
            g0: 0.0,
            g_target: 0.0,
            noise_gain: 0.0,
            aire: 1.0,
            trim: 1.0,
            trim_target: 1.0,
            zm: 1.0,
            zm_target: 1.0,
            push: 0.0,
            accent: 0.0,
            acc_inst: 0,
            vib_cents: 0.0,
            vib_rate: data::VIB.1,
            vib_am: (0.0, 0.0),
            vib_k: 0.0,
            wg: (0.0, 0.0),
            wz: (0.0, 0.0),
            overshoot: 1.0,
            overshoot_k: math::exp(-1.0 / (0.04 * SR_LOOP)),
        }
    }

    /// A new note: its mouth pressure, «Aire» (dB; 0 skips the multiply, as the reference
    /// does), the vibrato, the seed its noises are drawn from, and its round-4 terms.
    pub fn start(
        &mut self,
        gamma: f64,
        aire_db: f64,
        vib_cents: f64,
        vib_rate: f64,
        seed: u64,
        art: &Articulation,
    ) {
        self.t = 0;
        self.off = None;
        self.cut = None;
        self.g0 = gamma;
        self.g_target = gamma;
        let db = |x: f64| {
            if x != 0.0 {
                math::powf(10.0, x / 20.0)
            } else {
                1.0
            }
        };
        self.aire = db(aire_db);
        self.trim = db(art.trim_db);
        self.trim_target = self.trim;
        self.zm = art.zeta_mul;
        self.zm_target = art.zeta_mul;
        self.noise_gain = data::NOISE.max(data::SEED_NOISE) * self.aire * self.trim;
        self.push = art.push;
        self.accent = if art.accent_db != 0.0 {
            db(art.accent_db) - 1.0
        } else {
            0.0
        };
        self.acc_inst = art.inst;
        self.art = *art;
        self.t_stop = art.release_stop();
        self.vib_cents = vib_cents;
        self.vib_rate = vib_rate;
        self.vib_am = if vib_cents != 0.0 {
            data::VIB_AM[art.inst]
        } else {
            (0.0, 0.0)
        };
        self.vib_k = vib_swing(self.vib_am.0, vib_cents);
        self.wander_g.seed(seed.wrapping_add(1));
        self.wander_z.seed(seed.wrapping_add(2));
        self.pitch.seed(seed.wrapping_add(3));
        self.flow.seed(seed.wrapping_add(4));
        self.flutter.seed(seed.wrapping_add(5));
        self.jitter.seed(seed.wrapping_add(6));
        self.drift.seed(seed.wrapping_add(8));
        self.colour.seed(seed.wrapping_add(10));
        self.cslow.seed(seed.wrapping_add(12));
        self.colour.warm(WARM);
        self.wander_g.warm(WARM);
        self.wander_z.warm(WARM);
        self.pitch.warm(WARM);
        for _ in 0..WARM {
            self.flutter.next();
            self.jitter.next();
        }
        for _ in 0..DRIFT_WARM {
            self.drift.next();
        }
        let d0 = self.drift.next();
        self.dr = (d0, self.drift.next());
        for _ in 0..DRIFT_WARM {
            self.cslow.next();
        }
        let c0 = self.cslow.next();
        self.cs = (c0, self.cslow.next());
        self.dc = 0;
        for q in self.w30.iter_mut().chain(self.w8.iter_mut()) {
            q.clear();
        }
        self.overshoot = 1.0;
        // the 3 Hz filters start settled on their noise's present value (no lead-in of their
        // own: the pinks' warm-up is the lead-in)
        let g = self.wander_g.next();
        let c = self.pitch.next();
        for q in &mut self.lp_g {
            q.settle(g);
        }
        for q in &mut self.lp_c {
            q.settle(c);
        }
        let wg = data::FLUCT_GAMMA * art.wander_g * lp2(&mut self.lp_g, g);
        lp2(&mut self.lp_c, c);
        let wz = data::FLUCT_ZETA * art.wander_z * self.wander_z.next();
        self.wg = (wg, wg);
        self.wz = (wz, wz);
        // settle the wander's smoothing on its present value
        for q in self.w30.iter_mut().chain(self.w8.iter_mut()) {
            q.settle(wg);
        }
    }

    /// Another tongue push for this note (the tools' trials; the engine never calls it).
    pub fn set_push(&mut self, push: f64) {
        self.push = push;
    }

    /// The note-off, now.
    pub fn release(&mut self) {
        if self.off.is_none() {
            self.off = Some(self.t);
        }
    }

    /// A trial's swing of the level with the vibrato (dB per 10 cents, degrees; the tools'): only
    /// while the vibrato is on.
    pub fn set_vib_am(&mut self, x: (f64, f64)) {
        if self.vib_cents != 0.0 {
            self.vib_am = x;
            self.vib_k = vib_swing(x.0, self.vib_cents);
        }
    }

    /// The tongue stops the reed now (a new note cuts this one).
    pub fn cut(&mut self) {
        if self.cut.is_none() {
            self.cut = Some(self.t);
        }
    }

    pub fn released(&self) -> bool {
        self.off.is_some() || self.cut.is_some()
    }

    /// Move the held mouth pressure, the turbulence's trim and the round-5 terms (a controller
    /// moved the dynamic). The push and the accent belong to the attack and stay the note's
    /// start's.
    pub fn set_dynamic(&mut self, gamma: f64, art: &Articulation) {
        self.g_target = gamma;
        self.zm_target = art.zeta_mul;
        self.art = Articulation {
            push: self.art.push,
            accent_db: self.art.accent_db,
            settle: self.art.settle,
            onset: self.art.onset,
            burst: self.art.burst,
            ..*art
        };
        if self.off.is_none() {
            self.t_stop = art.release_stop();
        }
        self.trim_target = if art.trim_db != 0.0 {
            math::powf(10.0, art.trim_db / 20.0)
        } else {
            1.0
        };
    }

    /// The control tick at the note's present time (a multiple of [`TICK`]).
    pub fn tick(&mut self, breath: &Breath) -> Tick {
        let s = self.t as f64 / SR_LOOP;
        // the wanders: this tick's value is the one drawn ahead last tick
        let wg_next =
            data::FLUCT_GAMMA * self.art.wander_g * lp2(&mut self.lp_g, self.wander_g.next());
        let wz_next = data::FLUCT_ZETA * self.art.wander_z * self.wander_z.next();
        self.wg = (self.wg.1, wg_next);
        self.wz = (self.wz.1, wz_next);
        // a controller's move of the dynamic, smoothed over ~20 ms
        let k = 1.0 - math::exp(-1.0 / (0.02 * FS_CTRL));
        self.g0 += (self.g_target - self.g0) * k;
        if self.trim != self.trim_target {
            self.trim += (self.trim_target - self.trim) * k;
            self.noise_gain = data::NOISE.max(data::SEED_NOISE) * self.aire * self.trim;
        }
        if self.zm != self.zm_target {
            self.zm += (self.zm_target - self.zm) * k;
        }
        // v20's drift, drawn at 100 Hz and interpolated
        let fr = self.dc as f64 / DRIFT_EVERY as f64;
        let dv = self.dr.0 + (self.dr.1 - self.dr.0) * fr;
        let cs = self.cs.0 + (self.cs.1 - self.cs.0) * fr;
        self.dc += 1;
        if self.dc == DRIFT_EVERY {
            self.dc = 0;
            self.dr = (self.dr.1, self.drift.next());
            self.cs = (self.cs.1, self.cslow.next());
        }
        let db = std::f64::consts::LOG2_10 / 20.0;
        let drift = math::exp2(data::DRIFT_DB * db * dv);
        // v24: the held note sags about its pivot, held from the note-off. Round 6: on the
        // level's breath only, not the colour's. Carried by the colour's law too it darkened
        // the held note -0.56 dB/s (the level over 1.5 kHz less the level under it; the
        // ladder's median), where 99 TinySOL alto takes darken -0.16 and 46 VCSL tenor takes
        // -0.11, and it doubled the level's fall (-0.45 dB/s against the takes' -0.18/-0.22):
        // the long clips started 2-5 dB over their middle (02's attack peak +5.3 dB re steady,
        // its takes +0.5..+2.9).
        let sag = if self.sag {
            let held = match self.off.or(self.cut) {
                Some(off) => s.min(off as f64 / SR_LOOP),
                None => s,
            };
            math::exp2(data::DRIFT_SLOPE * db * (held - SAG_PIVOT))
        } else {
            1.0
        };
        // v24: the colour's own wander, dB an octave
        let cw = self.art.colour_fast * self.colour.next() + self.art.colour_slow * cs;
        let mut cents = data::FLUCT_CENTS * lp2(&mut self.lp_c, self.pitch.next())
            + data::FLUTTER_CENTS * self.flutter.next()
            + data::JITTER_CENTS * self.art.jitter * self.jitter.next();
        let vib = if self.vib_cents != 0.0 {
            let v = vib_wave(s, self.vib_rate);
            cents += self.vib_cents * v;
            v
        } else {
            0.0
        };
        let wg = self.wg.0;
        let mut w30 = wg;
        for q in &mut self.w30 {
            w30 = q.run(w30);
        }
        let mut w8 = wg;
        for q in &mut self.w8 {
            w8 = q.run(w8);
        }
        let c = (self.t / TICK as u64) as usize;
        let (mut b30, mut b8) = breath.attack(c);
        if self.accent != 0.0 {
            let (k30, k8) = breath.accent(self.acc_inst, c);
            b30 += self.accent * k30;
            b8 += self.accent * k8;
        }
        // v34: the breath settles after the tongue lets it go; the level follows it, the
        // colour does not (the colour's share slowed the attacks' loudness, round 8)
        for &(d, a) in &self.art.settle {
            if a != 0.0 {
                b30 -= a * breath.settle(self.art.inst, d, c, self.art.note);
            }
        }
        // v39: the held note blooms, then relaxes: flat from the release to t1, a raised cosine
        // to nothing at t2, on the level's breath and (by its own share) the colour's
        let (mut bl, mut bc) = (0.0, 0.0);
        for &(d, a) in &self.art.bloom {
            let (l, cs, t1, t2) = data::BLOOM[self.art.inst][d];
            if a != 0.0 && (l != 0.0 || cs != 0.0) {
                let u = (s - data::TONGUE_MS / 1000.0 - t1 / 1000.0) / ((t2 - t1) / 1000.0);
                let w = 0.5 + 0.5 * math::cos(std::f64::consts::PI * u.clamp(0.0, 1.0));
                bl += a * l * w;
                bc += a * cs * w;
            }
        }
        if bl != 0.0 {
            b30 *= 1.0 + bl;
        }
        if bc != 0.0 {
            b8 *= 1.0 + bc;
        }
        let mut done = false;
        if let Some(off) = self.off {
            let rc = ((self.t - off) / TICK as u64) as usize;
            let (k0, k1, a) = self.art.class;
            let (mut f30, mut f8, mut end) = breath.release(k0, rc);
            if k1 != k0 {
                let (g30, g8, e1) = breath.release(k1, rc);
                f30 += (g30 - f30) * a;
                f8 += (g8 - f8) * a;
                end = end && e1;
            }
            b30 *= f30;
            b8 *= f8;
            done = end;
        }
        let b = b30 * (1.0 + w30) * drift * sag;
        // v29: of the held note's slow course the colour follows only the law's share
        // `COLOUR_HOLD`: following all of it, the colour moved 1.2-1.3 dB a dB of level where the
        // takes' move 0.5-0.6, and amplified the drift's course at the onset (a swell)
        let hold = 1.0 + data::COLOUR_HOLD * ((1.0 + w8) * drift - 1.0);
        // v36: the onset's colour, from the tongue's release
        let mut oc = 0.0;
        for &(ms, a) in &self.art.onset {
            if a != 0.0 {
                let tau = ms / 1000.0;
                oc -= a * math::exp(-(s - data::TONGUE_MS / 1000.0).max(0.0) / tau);
            }
        }
        // round 30: the vibrato's swing of the level, a gain (its phase a time shift of the wave)
        let b = if self.vib_am.0 != 0.0 {
            let lead = self.vib_am.1 / 360.0 / self.vib_rate;
            let db = self.vib_k * vib_wave(s + lead, self.vib_rate);
            b * math::exp2(db * (std::f64::consts::LOG2_10 / 20.0))
        } else {
            b
        };
        Tick {
            cents,
            r: b - 1.0,
            rl: b8 * hold - 1.0,
            vib,
            cw,
            oc,
            b,
            done,
        }
    }

    /// The loop's inputs for the next sample: (gamma, the tongue's push, zeta, flow noise,
    /// tongue). `k` is the sample's place in its tick (0 … TICK − 1).
    #[inline]
    pub fn sample(&mut self, k: usize) -> (f64, f64, f64, f64, f64) {
        let s = self.t as f64 / SR_LOOP;
        let fr = k as f64 / TICK as f64;
        let wg = self.wg.0 + (self.wg.1 - self.wg.0) * fr;
        let wz = self.wz.0 + (self.wz.1 - self.wz.0) * fr;
        // the tongued attack: the pressure builds behind the tongue, overshoots, settles
        let t_rel = data::TONGUE_MS / 1000.0;
        let ramp = (s / data::T_ATTACK).clamp(0.0, 1.0);
        let env = if s < t_rel {
            ramp * (1.0 + data::OVERSHOOT)
        } else {
            let e = ramp * (1.0 + data::OVERSHOOT * self.overshoot);
            if self.overshoot > 1e-15 {
                self.overshoot *= self.overshoot_k;
            } else {
                self.overshoot = 0.0;
            }
            e
        };
        // the loop let go 20 ms after the breath stops, over 20 ms
        let stop = match self.off {
            Some(off) => {
                let since = (self.t - off) as f64 / SR_LOOP;
                (1.0 - (since - self.t_stop - 0.02) / 0.02).clamp(0.0, 1.0)
            }
            None => 1.0,
        };
        let g = self.g0 * env * stop * (1.0 + wg);
        let zeta = data::ZETA * self.zm * (1.0 + wz);
        let mut noise = self.noise_gain * self.flow.next();
        // v58: the burst of air at the tongue's release, until it has gone (12 time constants)
        if self.art.burst[0].1 != 0.0 || self.art.burst[1].1 != 0.0 {
            let since = (s - t_rel).max(0.0);
            let mut db = 0.0;
            for &(ms, a) in &self.art.burst {
                if a != 0.0 && since < 0.012 * ms {
                    db += a * math::exp(-since / (ms / 1000.0));
                }
            }
            if db != 0.0 {
                noise *= math::powf(10.0, db / 20.0);
            }
        }
        let open = ((s - t_rel) / (data::TONGUE_OPEN_MS / 1000.0)).clamp(0.0, 1.0);
        let mut tongue = data::TONGUE_LEAK + (1.0 - data::TONGUE_LEAK) * open;
        // v18: the tongue holds the reed shut while the pressure builds, let go as it opens
        let push = self.push * (1.0 - open);
        if let Some(cut) = self.cut {
            // the tongue back on the reed, over the same 4 ms it took to leave it
            let since = (self.t - cut) as f64 / SR_LOOP;
            tongue *= (1.0 - since / 0.004).clamp(0.0, 1.0);
        }
        self.t += 1;
        (g, push, zeta, noise, tongue)
    }

    /// Whether the loop has been let go (gamma at zero for good, or the tongue shut).
    pub fn reed_stopped(&self) -> bool {
        let gone =
            |at: Option<u64>, after: f64| at.is_some_and(|a| (self.t - a) as f64 / SR_LOOP > after);
        gone(self.off, self.t_stop + 0.04) || gone(self.cut, 0.004)
    }
}

/// A pair of biquads in cascade (`filtfilt`'s magnitude, causal).
#[inline]
fn lp2(q: &mut [Biquad; 2], x: f64) -> f64 {
    let y = q[0].run(x);
    q[1].run(y)
}

impl Default for Player {
    fn default() -> Self {
        Player::new()
    }
}
