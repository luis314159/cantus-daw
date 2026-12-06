//! **The struck plate's resonator**: one exact step a sample, f32 poles, two observation lanes
//! (round 43/44, `research/cymbals-model7/design/DESIGN.md` §1.2, over the mode set its parent
//! builds).
//!
//! A mode is a complex one-pole, `z' = p z + j g F`, with `p = e^{(−σ + j ω_d)/fs}` rounded
//! once from f64 into f32 beside the kit. Read as `Re z`, that recurrence **is** the continuous
//! mode `ẍ + 2σẋ + ω₀²x = F φ/m` sampled: its impulse response is `g a^n sin(nθ)`, which is
//! `(1/fs)·e^{−σt} sin(ω_d t)/ω_d` at `t = n/fs` to the last bit of f32, so the discretisation
//! adds **no** frequency error at any rate and no decay error beyond f32's own. That is the
//! whole reason this is not Verlet, which is +88.5 cents sharp at 16 kHz at OS 2 and costs
//! 3.56 cores for the kit's five plates against 0.21 here (verify-theory; DESIGN §0.1).
//!
//! **One correction to the design, measured.** DESIGN §1.2 writes the input into the real
//! part — `zr' = pr·zr − pi·zi + g·F`. That lane answers an impulse with `g a^n cos(nθ)`
//! where the mode answers with `g a^n sin(nθ)`: a mode released from a displacement, not one
//! struck by a force. The two are in **quadrature**, so the real lane is `√2` of the peak away
//! from the continuous mode at every frequency — measured 1.414, +3.0 dB, flat from 79 Hz to
//! 11.2 kHz (`the_force_lane_is_the_impulse_invariant_one`), while the imaginary lane used here
//! matches it to **1.0e−5** of the peak, which is f32's own accumulation.
//!
//! The audible part is the attack. Under the real lane the first sample of force lands on every
//! mode at **full amplitude at once**, instead of each rising from zero over its own first
//! quarter period: on a 167-mode plate that one sample is **+5.5 dB over the whole plate's
//! peak**, a click the plate does not have. The imaginary lane is also a flop cheaper, since
//! nothing is added into `zr`.
//!
//! Off the audio thread: [`Bank::new`] allocates and poles. On it: a step, a strike's re-drive,
//! `voice` and the cull allocate nothing, lock nothing and iterate a bounded number of times.

use super::Mode;
use crate::math;

/// A mode is let go when **neither lane can hear it**: this share of the loudest sample the
/// bank has made, as an *amplitude*. The drum's own `LET_GO` is a share of energy; a plate's
/// modes are read through two weights, so the quantity that decides is what those weights make
/// of the state. With the ride's 1 395 modes the worst case a cull can cost the output is
/// `all × LET_GO` = 1.4e−8, **157 dB under** the peak — and the real figure is measured rather
/// than taken from that bound: on a 96-mode plate rendered twice, with the cull and without,
/// the worst sample moved **5.0e−11**, 206 dB under, against a bound of 9.6e−10
/// (`the_cull_cannot_be_heard`).
const LET_GO: f32 = 1e-11;
/// The cull is looked at on this grid of the **absolute** sample count, never per block: a
/// decision taken at a block boundary would make the render depend on how it was chunked
/// (`pulsus_struck.rs:1186` does exactly the same, for the same reason).
const LOOK_EVERY: u64 = 64;

/// How often the wander is stepped. The same grid as the cull and the field's gather.
const WOB_EVERY: u64 = 64;
/// The pole's radius never reaches 1. The margin left is 8× f32's own rounding at this
/// magnitude, so a step's arithmetic cannot out-pace the contraction.
///
/// It is a guard and not a parameter, and the margin is structural rather than lucky: the
/// longest mode the ride's law and its own decay scatter can draw is `14.9 × 1.637 = 24.4` s,
/// whose radius at 192 kHz — the rate that puts a pole closest to the circle — is
/// `1 − 1.47e−6`, and `no_mode_of_the_ride_is_clamped` measures `1 − 1.49e−6` over the whole
/// set at all four rates against this ceiling's `1 − 4.77e−7`, a factor of 3.1 inside it. What
/// the ceiling does bound is a T60 asked for past **75 s at 192 kHz** (300 s at 48 kHz), which
/// is past any cymbal; past that the rendered decay would be shorter than the one given, and
/// the clamp is what makes that a bounded error instead of a mode that never stops.
const RADIUS_MAX: f64 = 1.0 - 1.0 / 2_097_152.0;
/// What `voice` will accept: five octaves either way of the built set (table 1 asks for 10″
/// through 18″ from one voice, which is 0.8 of an octave) and a decay between a thousandth and
/// a thousand times the built one.
const RATIO_RANGE: (f64, f64) = (0.031_25, 32.0);
const DECAY_RANGE: (f64, f64) = (1.0e-3, 1.0e3);

/// One plate's modes, poled for one sample rate.
///
/// The modes are held in the order the ladder gave them — ascending in frequency — which for
/// every plate measured in round 43 is also descending in T60 (the ride rings 13.9 s at 710 Hz
/// and 0.98 s at 11.2 kHz). So the modes that fall silent first are at the end, and the cull
/// shrinks `n` from there, stopping at the first one that can still be heard. The per-mode
/// decay scatter (a factor 2.2 across p10–p90) puts neighbours locally out of order; stopping
/// at the first live mode is what makes that safe rather than wrong.
#[derive(Clone)]
pub(crate) struct Bank {
    rate: f64,
    /// Modes being stepped, and modes built. `n ≤ all`; a strike puts `n` back to `all`.
    n: usize,
    all: usize,
    /// The state: `z = x + j(ẋ + σx)/ω_d`, so `Re z` is the modal displacement.
    zr: Vec<f32>,
    zi: Vec<f32>,
    /// The pole, rounded once from f64.
    pr: Vec<f32>,
    pi: Vec<f32>,
    /// As built, for re-poling. These are the f32 values the poles were made from, so
    /// `voice(1, 1)` recomputes the same bits (DESIGN T‑9).
    hz: Vec<f32>,
    sig: Vec<f32>,
    /// What the strike puts in: `φ_strike/m`, 1/kg, so `force` is newtons.
    drive: Vec<f32>,
    /// What the pole puts in: `1/(fs ω_d)`. Together they are the step's one input weight.
    gain: Vec<f32>,
    g: Vec<f32>,
    /// The two observation weights, main (the close microphone) and side (the room). `w0` and
    /// `v0` are what was set; `w` and `v` are those times the wander, and equal to them when it
    /// is off.
    w: Vec<f32>,
    v: Vec<f32>,
    w0: Vec<f32>,
    v0: Vec<f32>,
    /// **The wander**: each mode's amplitude drifts slowly by a few decibels, which is this
    /// model's stand-in for modes trading energy through the plate's nonlinearity (`M22`: a
    /// stand-in carries an obligation, and the obligation here is the chain itself).
    ///
    /// It is the one mechanism that answers four measurements at once. On a synthetic set at
    /// this plate's density, with its measured decay scatter (x2.6) and level scatter (16 dB),
    /// a steady bank reads late-spectrum lumpiness 23.5 dB, modulation depth 0.11, modulation
    /// concentration 0.48 and slow share 0.04 - which is the render this replaced, to the
    /// second decimal. The same set with +-4 dB of wander reads 11.2, 0.20, 0.23 and 0.12,
    /// against the recording's 9.9, 0.19, 0.24 and 0.08.
    ///
    /// The decay and level scatter are what concentrated the modulation, not the mode set: a
    /// band whose partials die at different rates is ruled by its longest-lived one after a
    /// moment, and one pair beats at one rate. A wander breaks that without touching either.
    wob_s: Vec<f32>,
    wob_r: Vec<u32>,
    /// Decibels of wander (0 is off, and then the bank is bit-identical to one without it) and
    /// the follower's coefficient.
    wob_db: f32,
    wob_k: f32,
    /// `|w| + |v|`: how loud a mode can be in either lane, which is what the cull reads.
    reach: Vec<f32>,
    /// Which band of the field each mode belongs to (`u8::MAX` for none), labelled once when the
    /// bank is built, so gathering the energy the field is driven by is one pass and no search.
    fband: Vec<u8>,
    ratio: f64,
    decay: f64,
    peak: f32,
    samples: u64,
    /// The cull, on for the voice. Turning it off is how `the_cull_cannot_be_heard` measures
    /// what it costs: there is no other way to render the same plate without it.
    cull: bool,
}

/// The pole and the input gain of one mode at one rate, or `None` when the rate cannot carry
/// it (at or over Nyquist) or it is not an oscillator at all (`σ ≥ ω₀`, which no measured
/// plate reaches: the ride's slowest mode is 0.46 /s against 497 rad/s).
fn pole(hz: f64, sigma: f64, rate: f64) -> Option<(f32, f32, f32)> {
    if !hz.is_finite() || !sigma.is_finite() || !rate.is_finite() || hz <= 0.0 || rate <= 0.0 {
        return None;
    }
    if sigma < 0.0 {
        return None;
    }
    let w0 = std::f64::consts::TAU * hz;
    if sigma >= w0 {
        return None;
    }
    let wd = (w0 * w0 - sigma * sigma).sqrt();
    let theta = wd / rate;
    // 0.999 π and not π: a mode sitting on Nyquist has no sine left to carry it.
    if theta >= std::f64::consts::PI * 0.999 {
        return None;
    }
    let a = math::exp(-sigma / rate).min(RADIUS_MAX);
    let (s, c) = math::sin_cos(theta);
    let (mut pr, mut pi) = ((a * c) as f32, (a * s) as f32);
    // f32's rounding alone can put a pole on or outside the circle; pull it back in. One
    // rescale, exact in f64, and then the f32 pair is inside for good.
    let len2 = pr as f64 * pr as f64 + pi as f64 * pi as f64;
    if len2 >= RADIUS_MAX * RADIUS_MAX {
        let k = RADIUS_MAX / len2.sqrt();
        pr = (pr as f64 * k) as f32;
        pi = (pi as f64 * k) as f32;
    }
    Some((pr, pi, (1.0 / (wd * rate)) as f32))
}

/// Whether a mode at `hz` dying at `sigma` is one a bank at `rate` keeps ([`Bank::new`] leaves out
/// the rest): what a caller walking its own set beside the bank needs to know where a set ends.
pub(crate) fn playable(hz: f32, sigma: f32, rate: f64) -> bool {
    pole(hz as f64, sigma as f64, rate).is_some()
}

/// Mode `i`'s wander stream as it starts: one stream a mode, from the index alone, so the wander
/// is the same on every machine and does not depend on how many modes are still alive.
fn wob_seed(i: usize) -> u32 {
    let mut z = (i as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ 0x5DEE_CE66;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    ((z ^ (z >> 31)) as u32) | 1
}

impl Bank {
    /// At rest **and as new**: the wander back at its first draw too. What a kit's reset (a
    /// seek, a render's start) asks of a plate, where [`Self::rest`] is a plate that has only
    /// stopped ringing (round 45, the plate in the kit). Allocation-free.
    pub(crate) fn renew(&mut self) {
        self.rest();
        for i in 0..self.all {
            self.wob_r[i] = wob_seed(i);
            self.wob_s[i] = 0.0;
            self.w[i] = self.w0[i];
            self.v[i] = self.v0[i];
        }
    }

    /// Build `modes` for `rate`. Every mode the rate can carry is kept, in the order given;
    /// the rest are left out, so a 44.1 kHz bank of a set built to 30 kHz simply holds fewer
    /// modes than a 96 kHz one and plays the ones it holds identically.
    ///
    /// Off the audio thread: this is where a plate allocates.
    pub(crate) fn new(modes: &[Mode], rate: f64) -> Bank {
        let mut hz: Vec<f32> = Vec::with_capacity(modes.len());
        let mut sig: Vec<f32> = Vec::with_capacity(modes.len());
        for m in modes {
            // Decided by the same call that will pole it, so a mode is never kept and then
            // found unplayable.
            if pole(m.hz as f64, m.sigma as f64, rate).is_some() {
                hz.push(m.hz);
                sig.push(m.sigma);
            }
        }
        let all = hz.len();
        let mut b = Bank {
            rate,
            n: all,
            all,
            zr: vec![0.0; all],
            zi: vec![0.0; all],
            pr: vec![0.0; all],
            pi: vec![0.0; all],
            hz,
            sig,
            drive: vec![0.0; all],
            gain: vec![0.0; all],
            g: vec![0.0; all],
            w: vec![1.0; all],
            v: vec![0.0; all],
            w0: vec![1.0; all],
            v0: vec![0.0; all],
            wob_s: vec![0.0; all],
            wob_r: (0..all).map(wob_seed).collect(),
            wob_db: 0.0,
            wob_k: 0.0,
            reach: vec![1.0; all],
            fband: vec![u8::MAX; all],
            ratio: 1.0,
            decay: 1.0,
            peak: 0.0,
            samples: 0,
            cull: true,
        };
        b.repole();
        b.relabel();
        b
    }

    /// Label every mode with the field band it is in. Off the audio thread; `voice` calls it
    /// again, since a ratio moves a mode across a band's edge.
    fn relabel(&mut self) {
        for i in 0..self.all {
            let hz = self.hz[i] as f64 * self.ratio;
            self.fband[i] = match super::field::band_of(hz) {
                Some(b) if b < u8::MAX as usize => b as u8,
                _ => u8::MAX,
            };
        }
    }

    /// The modes' mean square per field band and per lane — what the band field is driven by.
    ///
    /// `sum w_i^2 |z_i|^2 / 2` over the modes of a band: the **energy**, which has no beating in
    /// it. A band's observed signal beats at 6-9 Hz against its neighbour, but that is
    /// interference at the microphone and not an oscillation of the modes, and driving a noise
    /// floor from the observed square made the plate "muy vibroso" - it doubled the shimmer.
    ///
    /// Reads only state the bank already holds, allocates nothing, and is meant for every
    /// `field::EVERY` samples (1.6 % of a 1 400-mode bank's own cost).
    pub(crate) fn band_energy(&self, near: &mut [f32], side: &mut [f32]) {
        near.fill(0.0);
        side.fill(0.0);
        for i in 0..self.n {
            let b = self.fband[i] as usize;
            if b >= near.len() {
                continue;
            }
            let z2 = 0.5 * (self.zr[i] * self.zr[i] + self.zi[i] * self.zi[i]);
            near[b] += self.w[i] * self.w[i] * z2;
            side[b] += self.v[i] * self.v[i] * z2;
        }
    }

    /// Whether this is a sample the field's energy should be gathered on — the **absolute**
    /// count, as the cull is, so a block boundary is not an event.
    pub(crate) fn gather_now(&self) -> bool {
        self.samples.is_multiple_of(super::field::EVERY)
    }

    /// Retune and re-damp the whole plate: `ratio` multiplies every frequency, `decay` every
    /// T60. At `1, 1` the stored poles come back **bit for bit**, which is what makes the
    /// splash a retuned crash for nothing (DESIGN section 1.2, T-9) — it is the same
    /// arithmetic on the same f32 values, not a re-derivation that happens to agree.
    pub(crate) fn voice(&mut self, ratio: f64, decay: f64) {
        self.ratio = if ratio.is_finite() {
            ratio.clamp(RATIO_RANGE.0, RATIO_RANGE.1)
        } else {
            1.0
        };
        self.decay = if decay.is_finite() {
            decay.clamp(DECAY_RANGE.0, DECAY_RANGE.1)
        } else {
            1.0
        };
        self.repole();
        self.relabel();
    }

    /// One pass over the built modes. Bounded and allocation-free: a `voice` on the audio
    /// thread is a loop of `all`, not a rebuild.
    fn repole(&mut self) {
        for i in 0..self.all {
            match pole(
                self.hz[i] as f64 * self.ratio,
                self.sig[i] as f64 / self.decay,
                self.rate,
            ) {
                Some((pr, pi, gain)) => {
                    self.pr[i] = pr;
                    self.pi[i] = pi;
                    self.gain[i] = gain;
                }
                // Carried past Nyquist by the ratio: **silenced, never aliased**. A pole at the
                // origin also empties whatever state the mode held, so it leaves no tail
                // behind at its old frequency.
                None => {
                    self.pr[i] = 0.0;
                    self.pi[i] = 0.0;
                    self.gain[i] = 0.0;
                }
            }
            self.g[i] = self.drive[i] * self.gain[i];
        }
    }

    /// Where the two microphones stand on mode `i`: `w` the close lane, `v` the side lane.
    /// Both are shape and not level — the strike's own force carries the level.
    pub(crate) fn set_lane(&mut self, i: usize, w: f32, v: f32) {
        if i < self.all {
            self.w[i] = w;
            self.v[i] = v;
            self.w0[i] = w;
            self.v0[i] = v;
            // From the base and not from the wandered value: the cull's floor is 1e-11 of the
            // peak and a few decibels of drift cannot reach it, so letting the wander move the
            // threshold would only make the cull depend on when it was asked.
            self.reach[i] = w.abs() + v.abs();
        }
    }

    /// What the strike puts into mode `i`: `phi_strike(zone, land)/m_i`, 1/kg, so the contact's
    /// force is newtons and `Re z` is metres.
    pub(crate) fn set_drive(&mut self, i: usize, drive: f32) {
        if i < self.all {
            self.drive[i] = drive;
            self.g[i] = drive * self.gain[i];
        }
    }

    /// How many decibels each mode's amplitude drifts, and how fast (the drift's corner, in
    /// hertz). Off at zero, and then nothing in `step` changes by a bit. Off the audio thread.
    pub(crate) fn set_wander(&mut self, db: f32, hz: f32) {
        self.wob_db = db.max(0.0);
        // A one-pole at `hz`, stepped once every `WOB_EVERY` samples.
        let dt = WOB_EVERY as f64 / self.rate;
        self.wob_k = if hz > 0.0 {
            math::exp(-core::f64::consts::TAU * hz as f64 * dt) as f32
        } else {
            0.0
        };
        if self.wob_db <= 0.0 {
            for i in 0..self.all {
                self.wob_s[i] = 0.0;
                self.w[i] = self.w0[i];
                self.v[i] = self.v0[i];
            }
        }
    }

    /// One step of the wander, every [`WOB_EVERY`] samples while a plate is ringing.
    fn wander(&mut self) {
        // `db/6.0206` turns decibels into octaves of amplitude, which is what `exp2` wants.
        let c = self.wob_db / 6.020_6;
        let k = self.wob_k;
        for i in 0..self.n {
            // A 32-bit xorshift a mode: the same bits everywhere, no shared state.
            let mut r = self.wob_r[i];
            r ^= r << 13;
            r ^= r >> 17;
            r ^= r << 5;
            self.wob_r[i] = r;
            let white = (r as f32 / u32::MAX as f32) * 2.0 - 1.0;
            // Smoothed, then scaled so the drift keeps the asked width whatever the corner is:
            // a one-pole on white noise has variance `(1-k)/(1+k)` of its input's.
            self.wob_s[i] = k * self.wob_s[i] + (1.0 - k) * white;
            let norm = ((1.0 + k) / (1.0 - k).max(1.0e-6)).sqrt();
            let gain = math::exp2(c * self.wob_s[i] * norm);
            self.w[i] = self.w0[i] * gain;
            self.v[i] = self.v0[i] * gain;
        }
    }

    /// Every mode is stepped again: a plate that has just been struck is a whole plate,
    /// wherever the cull had reached. Cheap — a culled mode's state was zeroed as it went.
    pub(crate) fn wake(&mut self) {
        self.n = self.all;
    }

    /// One sample. Returns the two lanes.
    ///
    /// 14 flop a ringing mode with both lanes, 10 when nothing drives it. The force is the
    /// contact's own, in newtons, shared by every mode and weighted by its own `g`.
    pub(crate) fn step(&mut self, force: f32) -> (f32, f32) {
        let n = self.n;
        let (zr, zi) = (&mut self.zr[..n], &mut self.zi[..n]);
        let (pr, pi, g) = (&self.pr[..n], &self.pi[..n], &self.g[..n]);
        let (w, v) = (&self.w[..n], &self.v[..n]);
        let mut main = 0.0f32;
        let mut side = 0.0f32;
        for i in 0..n {
            // The complex multiply, both halves reading the **old** state. The force enters the
            // imaginary half, so `Re z` answers it one sample later with a sine and not a
            // cosine — which is what makes this the impulse-invariant mode (see the header).
            let next = pr[i] * zr[i] - pi[i] * zi[i];
            zi[i] = pi[i] * zr[i] + pr[i] * zi[i] - g[i] * force;
            zr[i] = next;
            main += w[i] * next;
            side += v[i] * next;
        }
        let loud = main.abs();
        if loud > self.peak {
            self.peak = loud;
        }
        self.samples = self.samples.wrapping_add(1);
        // On the absolute grid, as the cull and the field's gather are, so a block boundary is
        // never an event.
        if self.wob_db > 0.0 && self.samples.is_multiple_of(WOB_EVERY) {
            self.wander();
        }
        // Only while nothing drives the plate, and only on the absolute grid.
        if self.cull && force == 0.0 && self.samples.is_multiple_of(LOOK_EVERY) {
            self.let_go();
        }
        (main, side)
    }

    /// The modes at the end that neither lane can hear any more are set to rest and left out.
    /// It stops at the first one that can still be heard, so a mode whose own decay scatter put
    /// it out of order is never dropped over a live neighbour.
    fn let_go(&mut self) {
        let floor = LET_GO * self.peak;
        while self.n > 0 {
            let i = self.n - 1;
            if self.reach[i] * math::hypot(self.zr[i], self.zi[i]) > floor {
                break;
            }
            (self.zr[i], self.zi[i]) = (0.0, 0.0);
            self.n = i;
        }
    }

    /// Back to silence, the whole plate live again. The poles, the lanes and the drive stay:
    /// this is a plate that has stopped ringing, not a different plate.
    pub(crate) fn rest(&mut self) {
        self.zr[..self.all].fill(0.0);
        self.zi[..self.all].fill(0.0);
        self.n = self.all;
        self.peak = 0.0;
        self.samples = 0;
    }

    /// Turn the cull off, so every built mode is stepped for as long as the plate is rendered.
    pub(crate) fn set_cull(&mut self, on: bool) {
        self.cull = on;
        if on {
            return;
        }
        self.n = self.all;
    }

    /// Modes stepped now, and modes built.
    pub(crate) fn live(&self) -> usize {
        self.n
    }
    pub(crate) fn built(&self) -> usize {
        self.all
    }
    pub(crate) fn rate(&self) -> f64 {
        self.rate
    }
    /// Mode `i` as it was built, before any `voice`.
    pub(crate) fn built_at(&self, i: usize) -> (f32, f32) {
        (self.hz[i], self.sig[i])
    }
    /// Its pole as it is being stepped.
    pub(crate) fn pole_at(&self, i: usize) -> (f32, f32) {
        (self.pr[i], self.pi[i])
    }
    /// Its two observation weights, and the input weight the step really uses.
    pub(crate) fn lane_at(&self, i: usize) -> (f32, f32) {
        (self.w[i], self.v[i])
    }
    pub(crate) fn g_at(&self, i: usize) -> f32 {
        self.g[i]
    }
    /// The loudest a live mode could still be in either lane — what the cull reads, and what
    /// "this plate has stopped" means.
    pub(crate) fn loudest(&self) -> f32 {
        let mut out = 0.0f32;
        for i in 0..self.n {
            out = out.max(self.reach[i] * math::hypot(self.zr[i], self.zi[i]));
        }
        out
    }
    /// `sum |z|^2` over the live modes, in f64. Every mode's own `|z|` shrinks by `|p| < 1`
    /// each step, so with nothing driving it this is **monotone** on a linear bank, and the
    /// only thing that could raise it is f32 arithmetic adding energy. That is what the
    /// passivity test watches (DESIGN T-21).
    pub(crate) fn energy(&self) -> f64 {
        let mut out = 0.0f64;
        for i in 0..self.n {
            out += self.zr[i] as f64 * self.zr[i] as f64 + self.zi[i] as f64 * self.zi[i] as f64;
        }
        out
    }
}

#[cfg(test)]
#[path = "pulsus_struck_plate_bank_tests.rs"]
mod tests;
