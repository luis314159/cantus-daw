//! **The plate's band field**: the broadband part of a cymbal, which is most of why one sounds
//! like metal rather than like a bank of tones (round 43/44).
//!
//! A plate of pure decaying sinusoids sounds synthetic however good its mode set is, and round 43
//! measured why. The crash study's own statistic — the standard deviation of `10 log10 |X|²` in
//! 50 Hz cells of the late spectrum, **5.57 dB** for a dense complex-Gaussian field — reads
//! **9–10.5 dB** on DRSKit's ride and **20–23** on this round's render before this file existed.
//! Nothing in a modal bank closes that: four times the Weyl density moves it 4 dB, and removing
//! every scatter, every split and shortening the decay tenfold move it less. A sum of pure lines
//! read through a 3 s window puts its energy in a handful of 0.33 Hz bins of a 150-bin cell, and
//! that is a 25 dB spread whatever the modes do.
//!
//! What closes it is energy **between** the lines, and the recording says how much: a broadband
//! floor **20–28 dB under the partials from 200 Hz to 6.4 kHz, and 9–11 dB under at 6.4–12.8 kHz**
//! — so the top octave is nearly all noise, which is a ride's sizzle. A level of −25 dB is almost
//! nothing to hear on its own and decisive as a texture
//! (`research/cymbals-model7/reports/measured-identification-limit.md`,
//! `tools/tympanum-phys/plate_field.py`).
//!
//! **Driven by the modes' own energy, band by band** — not by the sound they make. The first
//! version of this file tapped the lane signal through a band-pass and followed its square, and
//! the owner heard the result as "muy vibroso": a band's observed signal **beats** at 6–9 Hz
//! against its neighbour, a 20 ms follower passes 75 % of a 7 Hz wobble, and the noise then
//! wobbled with it and doubled the shimmer the modes already have.
//!
//! The beating is **interference at the microphone**, not an oscillation of the modes' energy:
//! two modes beating do not trade energy, they only add differently at the diaphragm. What feeds
//! a cascade is the energy, so this reads `sum w_i^2 |z_i|^2` over the modes of each band -
//! smooth by construction, with no beating in it at all - and plays its noise at the measured
//! ratio of that. The field still inherits every band's decay from the modes that are in it, with
//! no second decay law and no bookkeeping, and a band with no modes left makes no noise. It is
//! also **cheaper**: the two taps a band are gone, and the energy is gathered once every 64
//! samples.
//!
//! **What this is not.** It is a *parallel* path: it does not take the energy it plays out of the
//! modes, so it is not the energy-conserving chain the design plans (§2). It is a measured
//! stand-in for the chain's **spectral** effect, built because the level is measured and the cost
//! is 3 % of the bank. When the chain lands, this field's ratios have to be **re-measured
//! against it** and may well go to zero; the test that keeps that honest is that the statistic
//! is a measurement of the render and not a setting.
//!
//! **And the click.** A cymbal's attack over 8 kHz is 10-11 dB louder than its modes can make it
//! and the excess is gone by 100 ms: that is the stick itself, wood on bronze radiating while the
//! ~160 us contact lasts, and not a plate mode at all. The drums' field has carried such a term
//! from the start ("direct: the force through the band's filter (the click: as long as the
//! contact)") and this plate's had only the tail, which the owner heard as something still a
//! little strange after everything else was right.
//!
//! Measured the same way, as what the recording leaves over the model: per third octave, on three
//! takes, with the level matched on the 500 Hz-6.3 kHz group where the attack already agreed -
//! **+5 to +6 dB over the modes, nearly flat from 1.4 to 11.3 kHz, and over in a millisecond** -
//! a short broad click, not a bright one. Measured unwindowed and onset-aligned on three takes,
//! which agree within 1.6 dB in the top band
//! (`research/cymbals-model7/reports/measured-identification-limit.md`).
//!
//! It is **self-calibrating**, which is what keeps it honest at every velocity: the click's energy
//! in a band is that measured *share* of the band's own modal energy at the strike, and both are
//! linear in the force, so one set of measured ratios holds for a whisper and for a crash.
//!
//! Nothing here allocates, locks or iterates unboundedly once [`Field::new`] has run, and with
//! every ratio at zero it adds exactly nothing, to the bit.

use super::super::field::Third;

/// Third octaves, 200 Hz to 12.7 kHz: the bands the floor was measured in, at the resolution the
/// drums' field already uses.
pub(crate) const BANDS: usize = 19;

/// The measured floor per octave, in dB under the band's own modal level, for the close lane and
/// the side lane — read on log frequency between these points.
///
/// From `plate_field.py` on DRSKit's `Ride_tip` takes 09 and 15 through the calibration that
/// turns the statistic into a level. The two takes agree within 2–6 dB, and the shape — a floor
/// that **rises with frequency** — is the signature of an energy cascade: energy flows up, so the
/// top bands carry proportionally more of it.
/// **The click**, in dB over the band's own modal energy in the **first millisecond** — measured
/// unwindowed and onset-aligned, against the same band at 20-100 ms, on three takes.
///
/// | 0-1 ms | 5.7-11.3 kHz | 2.8-5.7 kHz | 1.4-2.8 kHz |
/// |---|---|---|---|
/// | recording | -14.6 / -16.0 / -16.2 dB | -19.0 / -21.2 / -20.1 | -18.4 / -20.1 / -24.0 |
/// | the modes alone | -22.2 | -25.1 | -26.0 |
///
/// So the excess is **+5 to +6 dB, nearly flat from 1.4 to 11.3 kHz**, and it is over in a
/// millisecond: a short, broad click and not a bright one.
///
/// **The window is the whole of it, and the first version of this table got it wrong by 18 dB.**
/// That one was derived from the 0-20 ms row of `pair.py`, which Hann-windows the segment and so
/// attenuates the first millisecond almost to nothing - it cannot see a click at all, in either
/// file. Calibrating a 1 ms event against a 20 ms window asked for twenty times the energy, and
/// the render came out 7-8 dB over the recording in 0-2 ms with its crest at 22.5 dB where the
/// recording is 16.7 and its attack centroid at 8 950 Hz where the recording is 4 067. Two
/// statistics that were already right went wrong, which is what said the number was and not the
/// mechanism.
///
/// Zero under a kilohertz: a millisecond is one cycle there and nothing can be measured in it.
const CLICK: &[(f64, f32)] = &[
    (1_000.0, -60.0),
    (1_414.0, 5.9),
    (4_000.0, 5.0),
    (8_000.0, 6.2),
    (11_300.0, 6.2),
];

const FLOOR: &[(f64, f32, f32)] = &[
    (283.0, -26.5, -26.5),
    (566.0, -24.0, -24.0),
    (1131.0, -24.0, -24.0),
    (2263.0, -27.0, -27.0),
    (4525.0, -22.0, -22.0),
    (9051.0, -10.0, -10.0),
];

/// One band of the field.
#[derive(Clone, Copy, Debug)]
struct Band {
    /// This band's noise.
    noise: [Third; 2],
    /// What brings that noise back to unit variance.
    norm: f64,
    /// The measured floor, as an amplitude ratio.
    ratio: [f32; 2],
    /// Where the modes' energy in this band is going, and where the follower is now. The target
    /// is already smooth, so the follower is only there to keep a strike from stepping.
    want: [f64; 2],
    env: [f64; 2],
    k: f64,
    /// The click: this band's own filter for it, shared by the lanes because it is one physical
    /// event, the measured share of the band's modal energy, and the impulse response's energy,
    /// which is what turns that share into an amplitude.
    click: Third,
    share: f64,
    ir: f64,
    /// The impulse waiting to be struck into `click`. It is held rather than fired inside
    /// `drive`, because the **first sample** of a band-pass's impulse response is the largest and
    /// firing it there would throw it away: `drive` returns nothing and `tick` is what reads the
    /// filter. That cost 1.4 dB of the click's energy until this file's own test measured it.
    pending: f64,
    // r45:tympanum — the bell's attack (round 45, second pass).
    /// **The glow**: a burst of this band's noise that a bell stroke sets off and that dies on
    /// its own time constant - its energy at the strike a measured share of the band's modal
    /// energy, as the click's is, so it holds at every velocity. Its filter, that share, its
    /// per-sample decay and where its amplitude is now.
    glow: Third,
    glow_share: f64,
    glow_k: f64,
    glow_amp: f64,
}

/// The field, sounding.
#[derive(Clone, Debug)]
pub(crate) struct Field {
    bands: Vec<Band>,
    rng: u32,
    /// Where `rng` starts, so [`Field::renew`] can put it back.
    rng0: u32,
    on: bool,
    /// A strike is waiting for the energy that tells the click how loud to be. It fires on the
    /// first [`Field::drive`] after the strike, which is at most [`EVERY`] samples later - under
    /// a millisecond and a half, and inside the contact itself.
    armed: bool,
    rate: f64,
    /// Energy multipliers, 1.0 unless the sweep's environment says otherwise.
    click_gain: f64,
    level_gain: f32,
    /// The glow's own noise (so a plate that never glows draws exactly what it drew before),
    /// where it starts, whether a stroke has asked for one and whether one is sounding.
    glow_rng: u32,
    glow_rng0: u32,
    glow_armed: bool,
    glow_live: bool,
    /// Where a glow is let go: 120 dB under the loudest band it started with.
    glow_floor: f64,
}

/// The window the click's share was measured over: the **first millisecond**, unwindowed and
/// onset-aligned, which is where a click lives and the only window that can see one.
const CLICK_WINDOW: f64 = 0.001;

/// The follower's time constant. It is **not** there to reject the beating any more — the energy
/// it follows has none — only to keep a strike from stepping the noise on in one sample, so it is
/// short: 5 ms against the shortest decay a plate has (3.6 s) is nothing.
const TAU: f64 = 0.005;

/// How often the modes' energy is gathered, in samples. On the **absolute** count, as the bank's
/// own cull is, so a block boundary is not an event.
pub(crate) const EVERY: u64 = 64;

/// Which band a frequency belongs to, or `None` outside the field's range. A pure function of the
/// frequency, so the bank can label every mode once when it is built.
pub(crate) fn band_of(hz: f64) -> Option<usize> {
    if hz <= 0.0 {
        return None;
    }
    // Bands are centred on `200 * 2^(i/3)`, and this **partitions** the axis: one `floor` of the
    // shifted index, so every frequency belongs to exactly one band and the edges belong to the
    // band above. Choosing the nearest centre and then testing a range does not partition - at a
    // band's exact lower edge the rounding picks the band below and a strict `<` on its upper
    // edge drops the frequency altogether, which is a mode falling through, and this file's own
    // test caught it at 224.5 Hz.
    let i = (3.0 * crate::math::log2(hz / 200.0) + 0.5).floor();
    if i < 0.0 || i >= BANDS as f64 {
        return None;
    }
    Some(i as usize)
}

/// The click's share at `hz`, read on log frequency and held flat outside the table.
fn click_at(hz: f64) -> f64 {
    let n = CLICK.len();
    if hz <= CLICK[0].0 {
        return CLICK[0].1 as f64;
    }
    if hz >= CLICK[n - 1].0 {
        return CLICK[n - 1].1 as f64;
    }
    for i in 1..n {
        if hz < CLICK[i].0 {
            let x = crate::math::log2(hz / CLICK[i - 1].0)
                / crate::math::log2(CLICK[i].0 / CLICK[i - 1].0);
            return CLICK[i - 1].1 as f64 + x * (CLICK[i].1 - CLICK[i - 1].1) as f64;
        }
    }
    CLICK[n - 1].1 as f64
}

fn read(hz: f64, pick: fn(&(f64, f32, f32)) -> f32) -> f32 {
    let n = FLOOR.len();
    if hz <= FLOOR[0].0 {
        return pick(&FLOOR[0]);
    }
    if hz >= FLOOR[n - 1].0 {
        return pick(&FLOOR[n - 1]);
    }
    for i in 1..n {
        if hz < FLOOR[i].0 {
            let x = (crate::math::log2(hz / FLOOR[i - 1].0)
                / crate::math::log2(FLOOR[i].0 / FLOOR[i - 1].0)) as f32;
            return pick(&FLOOR[i - 1]) + x * (pick(&FLOOR[i]) - pick(&FLOOR[i - 1]));
        }
    }
    pick(&FLOOR[n - 1])
}

impl Field {
    /// Builds the field for `rate` (allocates). Bands over 0.45 of the rate are left out, so a
    /// 44.1 kHz plate simply has fewer of them.
    pub(crate) fn new(rate: f64, salt: u64) -> Field {
        let mut bands = Vec::with_capacity(BANDS);
        for i in 0..BANDS {
            let hz = 200.0 * crate::math::exp2(i as f64 / 3.0);
            if hz > 0.45 * rate {
                continue;
            }
            let e = Third::energy(hz, rate);
            bands.push(Band {
                noise: [Third::new(hz, rate); 2],
                norm: if e > 0.0 { 1.0 / e.sqrt() } else { 0.0 },
                ratio: [
                    crate::math::powf(10.0f32, read(hz, |f| f.1) / 20.0),
                    crate::math::powf(10.0f32, read(hz, |f| f.2) / 20.0),
                ],
                want: [0.0; 2],
                env: [0.0; 2],
                k: crate::math::exp(-1.0 / (TAU * rate)),
                click: Third::new(hz, rate),
                pending: 0.0,
                glow: Third::new(hz, rate),
                glow_share: 0.0,
                glow_k: 0.0,
                glow_amp: 0.0,
                share: crate::math::powf(10.0f64, click_at(hz) / 10.0),
                ir: e,
            });
        }
        // Mixed before it is used, and only then forced odd. `(salt as u32) | 1` alone maps
        // 0x51E6 and 0x51E7 to the same state, so two plates next to each other in a kit would
        // share a field - which this file's own test caught.
        let rng = {
            let mut z = salt ^ 0x9E37_79B9_7F4A_7C15;
            z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
            ((z ^ (z >> 31)) as u32) | 1
        };
        let glow_rng = rng.rotate_left(16) ^ 0x6A09_E667 | 1;
        Field {
            glow_rng,
            glow_rng0: glow_rng,
            glow_armed: false,
            glow_live: false,
            glow_floor: 0.0,
            rng,
            rng0: rng,
            bands,
            on: true,
            armed: false,
            rate,
            click_gain: 1.0,
            level_gain: 1.0,
        }
    }

    /// The plate's own two gains: decibels on the strike's click, and decibels on the noise
    /// floor, where `-60` or under means the floor is off and only the click is left. Both are
    /// `Spec` values (`click_db`, `floor_db`), and both default to 0 dB so a field built and
    /// never told is the one that was measured.
    pub(crate) fn set_gains(&mut self, click_db: f64, floor_db: f64) {
        // The click is calibrated as an energy, so its decibels are over ten.
        self.click_gain = crate::math::powf(10.0f64, click_db / 10.0);
        self.level_gain = if floor_db <= -60.0 {
            0.0
        } else {
            crate::math::powf(10.0f32, floor_db as f32 / 20.0)
        };
    }

    /// Off, and then it adds exactly nothing — the null the design asks for (T‑6/T‑10).
    pub(crate) fn set_on(&mut self, on: bool) {
        self.on = on;
        if !on {
            self.rest();
        }
    }

    /// At rest and as new: its noise back at its first draw (a kit's reset, round 45).
    pub(crate) fn renew(&mut self) {
        self.rest();
        self.rng = self.rng0;
        self.glow_rng = self.glow_rng0;
    }

    /// The glow a stroke can set off, per band: `(Hz, share dB, tau ms)` read at each band's
    /// centre within a sixth of an octave, nothing elsewhere. Off the audio thread; an empty
    /// table is no glow, and then nothing here differs by a bit.
    pub(crate) fn set_glow(&mut self, table: &[(f64, f32, f32)]) {
        let rate = self.rate;
        for (i, b) in self.bands.iter_mut().enumerate() {
            let hz = 200.0 * crate::math::exp2(i as f64 / 3.0);
            let near = table
                .iter()
                .find(|r| crate::math::log2(r.0 / hz).abs() < 1.0 / 6.0);
            (b.glow_share, b.glow_k) = match near {
                Some(&(_, db, ms)) if ms > 0.0 => (
                    crate::math::powf(10.0f64, db as f64 / 10.0),
                    crate::math::exp(-1.0 / (ms as f64 * 1.0e-3 * rate)),
                ),
                _ => (0.0, 0.0),
            };
        }
    }

    /// A stroke that glows: the burst is set on the next [`Field::drive`], from the energy it
    /// reads there, as the click is.
    pub(crate) fn strike_glow(&mut self) {
        self.glow_armed = true;
    }

    pub(crate) fn rest(&mut self) {
        self.armed = false;
        self.glow_armed = false;
        self.glow_live = false;
        for b in &mut self.bands {
            b.glow.reset();
            b.glow_amp = 0.0;
            b.click.reset();
            b.pending = 0.0;
            for m in 0..2 {
                b.noise[m].reset();
                b.want[m] = 0.0;
                b.env[m] = 0.0;
            }
        }
    }

    /// The plate has been struck: the click fires on the next [`Field::drive`], which is what
    /// tells it how loud to be.
    pub(crate) fn strike(&mut self) {
        self.armed = true;
    }

    /// The modes' mean square in each band, per lane, as the bank gathered it. Called every
    /// [`EVERY`] samples off nothing but the state the bank already holds.
    pub(crate) fn drive(&mut self, near: &[f32], side: &[f32]) {
        let fire = self.armed;
        let rate = self.rate;
        self.armed = false;
        for (i, b) in self.bands.iter_mut().enumerate() {
            b.want[0] = near.get(i).copied().unwrap_or(0.0) as f64;
            b.want[1] = side.get(i).copied().unwrap_or(0.0) as f64;
            if !fire || b.share <= 0.0 || b.ir <= 0.0 || b.want[0] <= 0.0 {
                continue;
            }
            // The click's energy is `share` times the band's own modal energy over the window the
            // share was measured in (20 ms), and an impulse of amplitude `a` through this band
            // carries `a^2 * ir`. So the amplitude follows from the measurement and the strike,
            // with no level of its own to get wrong.
            let want = b.share * self.click_gain * b.want[0] * CLICK_WINDOW * rate;
            b.pending = (want / b.ir).sqrt();
        }
        if self.glow_armed {
            self.glow_armed = false;
            let mut top = 0.0f64;
            for b in &mut self.bands {
                if b.glow_share > 0.0 && b.want[0] > 0.0 {
                    b.glow_amp = (b.glow_share * b.want[0]).sqrt();
                    top = top.max(b.glow_amp);
                    self.glow_live = true;
                }
            }
            self.glow_floor = top * 1.0e-6;
        }
    }

    pub(crate) fn bands(&self) -> usize {
        self.bands.len()
    }

    /// One sample: the field's addition to each lane, from the energy [`Field::drive`] last gave
    /// it. 2 x 19 band-passes of three sections each — about 2 % of what a 1 400-mode bank costs.
    pub(crate) fn tick(&mut self) -> (f32, f32) {
        if !self.on {
            return (0.0, 0.0);
        }
        let mut out = [0.0f64; 2];
        let level = self.level_gain as f64;
        for b in &mut self.bands {
            // The click rings out of its own filter, one event for both lanes.
            let c = b.click.tick(b.pending);
            b.pending = 0.0;
            out[0] += c;
            out[1] += c;
            for (m, o) in out.iter_mut().enumerate() {
                b.env[m] = b.k * b.env[m] + (1.0 - b.k) * b.want[m];
                if b.ratio[m] == 0.0 || b.env[m] <= 0.0 {
                    continue;
                }
                // A 32-bit xorshift: the same bits on every machine, from a count and a salt.
                self.rng ^= self.rng << 13;
                self.rng ^= self.rng >> 17;
                self.rng ^= self.rng << 5;
                let w = (self.rng as f64 / u32::MAX as f64) * 2.0 - 1.0;
                let n = b.noise[m].tick(w) * b.norm * 1.732_050_8;
                *o += n * b.env[m].sqrt() * b.ratio[m] as f64 * level;
            }
        }
        if self.glow_live {
            // One event for both lanes, as the click is. It ends when every band is 120 dB under
            // the loudest one's start.
            let mut g = 0.0f64;
            let mut any = false;
            for b in &mut self.bands {
                if b.glow_amp <= 0.0 {
                    continue;
                }
                self.glow_rng ^= self.glow_rng << 13;
                self.glow_rng ^= self.glow_rng >> 17;
                self.glow_rng ^= self.glow_rng << 5;
                let w = (self.glow_rng as f64 / u32::MAX as f64) * 2.0 - 1.0;
                g += b.glow.tick(w) * b.norm * 1.732_050_8 * b.glow_amp;
                b.glow_amp *= b.glow_k;
                if b.glow_amp < self.glow_floor {
                    b.glow_amp = 0.0;
                } else {
                    any = true;
                }
            }
            self.glow_live = any;
            out[0] += g;
            out[1] += g;
        }
        (out[0] as f32, out[1] as f32)
    }
}

#[cfg(test)]
#[path = "pulsus_struck_plate_field_tests.rs"]
mod tests;
