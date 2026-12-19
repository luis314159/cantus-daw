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

use super::bore::Breath;
use super::data;
use super::noise::{BandNoise, Biquad, Pink};
use super::{SR_LOOP, TICK};
use crate::math;

/// The control rate, Hz.
pub const FS_CTRL: f64 = SR_LOOP / TICK as f64;
/// Control ticks of lead-in for the slow noises at a note's start (the reference keeps the
/// middle of a longer draw, so its wander is stationary from the first sample).
pub const WARM: usize = 900;

/// v10's release (`taper_tail`): the raised cosine to −20 dB, then on at its slope to −70 dB.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Taper {
    /// Where the cosine reaches 0.1, s after the note-off.
    pub tk: f64,
    /// The straight part's slope, dB/s.
    pub slope: f64,
    /// When the breath stops (−70 dB), s after the note-off.
    pub t_stop: f64,
}

impl Taper {
    pub fn new() -> Taper {
        let t = data::T_RELEASE;
        let uk = math::acos(2.0 * 0.1 - 1.0) / std::f64::consts::PI;
        let slope = 20.0 / std::f64::consts::LN_10
            * (0.5 * std::f64::consts::PI * math::sin(std::f64::consts::PI * uk) / t)
            / 0.1;
        let tk = uk * t;
        Taper {
            tk,
            slope,
            t_stop: tk + 50.0 / slope,
        }
    }

    /// The breath's fade `s` seconds after the note-off.
    pub fn fade(&self, s: f64) -> f64 {
        if s < 0.0 {
            return 1.0;
        }
        if s >= self.t_stop {
            return 0.0;
        }
        if s < self.tk {
            let u = (s / data::T_RELEASE).clamp(0.0, 1.0);
            0.5 + 0.5 * math::cos(std::f64::consts::PI * u)
        } else {
            0.1 * math::powf(10.0, -self.slope * (s - self.tk) / 20.0)
        }
    }
}

impl Default for Taper {
    fn default() -> Self {
        Taper::new()
    }
}

/// The breath's attack (`rise`), `s` seconds after the note's start: a raised cosine over
/// `t_attack` from the tongue's release.
pub fn rise(s: f64) -> f64 {
    let t_rel = data::TONGUE_MS / 1000.0;
    let r = ((s - t_rel) / data::T_ATTACK.max(1e-3)).clamp(0.0, 1.0);
    0.5 - 0.5 * math::cos(std::f64::consts::PI * r)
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
    /// The wander's share of the breath, through 30 and 8 Hz (twice each: |H|²).
    w30: [Biquad; 2],
    w8: [Biquad; 2],
    taper: Taper,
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
    pub vib_cents: f64,
    pub vib_rate: f64,
    // the tick's interpolation: the wanders at this tick and the next
    wg: (f64, f64),
    wz: (f64, f64),
    overshoot: f64,
    overshoot_k: f64,
    /// The breath accent (`ACCENT_*`): how far above the held breath the attack is blown
    /// (0: none, and the multiply skipped), and its hold and settle (s).
    accent: f64,
    pub accent_hold: f64,
    pub accent_settle: f64,
}

/// The breath accent. Where the table holds a note's octave only at a lower breath than the
/// reference's (low loud notes: the engine cannot re-render a note that slid, as the
/// reference's search does), the attack is still blown at the reference's breath, so the
/// note speaks as fast as the reference's, and the breath settles to the table's after it —
/// a player's push at the tongue's release. Held for `ACCENT_HOLD_S`, then a raised cosine
/// over `ACCENT_SETTLE_S`; past it, and on every note whose breath is the reference's or
/// more, the breath is untouched to the bit.
pub const ACCENT_HOLD_S: f64 = 0.06;
pub const ACCENT_SETTLE_S: f64 = 0.15;

impl Player {
    pub fn new() -> Player {
        let lp = |fc: f64| Biquad::butter(fc, FS_CTRL, false);
        Player {
            wander_g: Pink::new(data::FLUCT_HI, FS_CTRL),
            wander_z: Pink::new(data::FLUCT_HI, FS_CTRL),
            pitch: Pink::new(data::FLUCT_HI, FS_CTRL),
            flutter: BandNoise::new(8.0, 25.0, FS_CTRL),
            jitter: BandNoise::new(40.0, 1500.0, FS_CTRL),
            flow: BandNoise::new(data::NOISE_BAND.0, data::NOISE_BAND.1, SR_LOOP),
            w30: [lp(30.0), lp(30.0)],
            w8: [lp(data::LAW_HI), lp(data::LAW_HI)],
            taper: Taper::new(),
            t: 0,
            off: None,
            cut: None,
            g0: 0.0,
            g_target: 0.0,
            noise_gain: 0.0,
            vib_cents: 0.0,
            vib_rate: data::VIB.1,
            wg: (0.0, 0.0),
            wz: (0.0, 0.0),
            overshoot: 1.0,
            overshoot_k: math::exp(-1.0 / (0.04 * SR_LOOP)),
            accent: 0.0,
            accent_hold: ACCENT_HOLD_S,
            accent_settle: ACCENT_SETTLE_S,
        }
    }

    /// A new note: its mouth pressure, «Aire» (dB; 0 skips the multiply, as the reference
    /// does), the vibrato, and the seed its noises are drawn from.
    pub fn start(&mut self, gamma: f64, aire_db: f64, vib_cents: f64, vib_rate: f64, seed: u64) {
        self.t = 0;
        self.off = None;
        self.cut = None;
        self.g0 = gamma;
        self.g_target = gamma;
        self.accent = 0.0;
        let base = data::NOISE.max(data::SEED_NOISE);
        self.noise_gain = if aire_db != 0.0 {
            base * math::powf(10.0, aire_db / 20.0)
        } else {
            base
        };
        self.vib_cents = vib_cents;
        self.vib_rate = vib_rate;
        self.wander_g.seed(seed.wrapping_add(1));
        self.wander_z.seed(seed.wrapping_add(2));
        self.pitch.seed(seed.wrapping_add(3));
        self.flow.seed(seed.wrapping_add(4));
        self.flutter.seed(seed.wrapping_add(5));
        self.jitter.seed(seed.wrapping_add(6));
        self.wander_g.warm(WARM);
        self.wander_z.warm(WARM);
        self.pitch.warm(WARM);
        for _ in 0..WARM {
            self.flutter.next();
            self.jitter.next();
        }
        for q in self.w30.iter_mut().chain(self.w8.iter_mut()) {
            q.clear();
        }
        self.overshoot = 1.0;
        let wg = data::FLUCT_GAMMA * self.wander_g.next();
        let wz = data::FLUCT_ZETA * self.wander_z.next();
        self.wg = (wg, wg);
        self.wz = (wz, wz);
        // settle the wander's smoothing on its present value
        for q in self.w30.iter_mut().chain(self.w8.iter_mut()) {
            q.settle(wg);
        }
    }

    /// The note-off, now.
    pub fn release(&mut self) {
        if self.off.is_none() {
            self.off = Some(self.t);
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

    /// The attack blown at `reference` (the dynamic's own mouth pressure) when the note's is
    /// lower; nothing when it is not. Call after [`Player::start`].
    pub fn accent_to(&mut self, reference: f64) {
        self.accent = if self.g0 > 0.0 && reference > self.g0 {
            reference / self.g0 - 1.0
        } else {
            0.0
        };
    }

    /// The accent as a share of the held breath, either way (the tools' trials).
    pub fn set_accent(&mut self, share: f64) {
        self.accent = share;
    }

    /// Move the held mouth pressure (a controller moved the dynamic).
    pub fn set_gamma(&mut self, gamma: f64) {
        self.g_target = gamma;
    }

    /// The control tick at the note's present time (a multiple of [`TICK`]).
    pub fn tick(&mut self, breath: &Breath) -> Tick {
        let s = self.t as f64 / SR_LOOP;
        // the wanders: this tick's value is the one drawn ahead last tick
        let wg_next = data::FLUCT_GAMMA * self.wander_g.next();
        let wz_next = data::FLUCT_ZETA * self.wander_z.next();
        self.wg = (self.wg.1, wg_next);
        self.wz = (self.wz.1, wz_next);
        // a controller's move of the dynamic, smoothed over ~20 ms
        self.g0 += (self.g_target - self.g0) * (1.0 - math::exp(-1.0 / (0.02 * FS_CTRL)));
        let mut cents = data::FLUCT_CENTS * self.pitch.next()
            + data::FLUTTER_CENTS * self.flutter.next()
            + data::JITTER_CENTS * self.jitter.next();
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
        let mut done = false;
        if let Some(off) = self.off {
            let rc = ((self.t - off) / TICK as u64) as usize;
            let (f30, f8, end) = breath.release(rc);
            b30 *= f30;
            b8 *= f8;
            done = end;
        }
        Tick {
            cents,
            r: b30 * (1.0 + w30) - 1.0,
            rl: b8 * (1.0 + w8) - 1.0,
            vib,
            done,
        }
    }

    /// The loop's inputs for the next sample: (gamma, zeta, flow noise, tongue). `k` is the
    /// sample's place in its tick (0 … TICK − 1).
    #[inline]
    pub fn sample(&mut self, k: usize) -> (f64, f64, f64, f64) {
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
                (1.0 - (since - self.taper.t_stop - 0.02) / 0.02).clamp(0.0, 1.0)
            }
            None => 1.0,
        };
        let mut g = self.g0 * env * stop * (1.0 + wg);
        if self.accent != 0.0 && s < self.accent_hold + self.accent_settle {
            let u = ((s - self.accent_hold) / self.accent_settle).max(0.0);
            g *= 1.0 + self.accent * 0.5 * (1.0 + math::cos(std::f64::consts::PI * u));
        }
        let zeta = data::ZETA * (1.0 + wz);
        let noise = self.noise_gain * self.flow.next();
        let mut tongue =
            data::TONGUE_LEAK + (1.0 - data::TONGUE_LEAK) * ((s - t_rel) / 0.004).clamp(0.0, 1.0);
        if let Some(cut) = self.cut {
            // the tongue back on the reed, over the same 4 ms it took to leave it
            let since = (self.t - cut) as f64 / SR_LOOP;
            tongue *= (1.0 - since / 0.004).clamp(0.0, 1.0);
        }
        self.t += 1;
        (g, zeta, noise, tongue)
    }

    /// Whether the loop has been let go (gamma at zero for good, or the tongue shut).
    pub fn reed_stopped(&self) -> bool {
        let gone =
            |at: Option<u64>, after: f64| at.is_some_and(|a| (self.t - a) as f64 / SR_LOOP > after);
        gone(self.off, self.taper.t_stop + 0.04) || gone(self.cut, 0.004)
    }
}

impl Default for Player {
    fn default() -> Self {
        Player::new()
    }
}
