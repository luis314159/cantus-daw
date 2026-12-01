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
}

/// The field, sounding.
#[derive(Clone, Debug)]
pub(crate) struct Field {
    bands: Vec<Band>,
    rng: u32,
    on: bool,
}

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
            });
        }
        Field {
            // Mixed before it is used, and only then forced odd. `(salt as u32) | 1` alone maps
            // 0x51E6 and 0x51E7 to the same state, so two plates next to each other in a kit
            // would share a field - which this file's own test caught.
            rng: {
                let mut z = salt ^ 0x9E37_79B9_7F4A_7C15;
                z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
                z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
                ((z ^ (z >> 31)) as u32) | 1
            },
            bands,
            on: true,
        }
    }

    /// Off, and then it adds exactly nothing — the null the design asks for (T‑6/T‑10).
    pub(crate) fn set_on(&mut self, on: bool) {
        self.on = on;
        if !on {
            self.rest();
        }
    }

    pub(crate) fn rest(&mut self) {
        for b in &mut self.bands {
            for m in 0..2 {
                b.noise[m].reset();
                b.want[m] = 0.0;
                b.env[m] = 0.0;
            }
        }
    }

    /// The modes' mean square in each band, per lane, as the bank gathered it. Called every
    /// [`EVERY`] samples off nothing but the state the bank already holds.
    pub(crate) fn drive(&mut self, near: &[f32], side: &[f32]) {
        for (i, b) in self.bands.iter_mut().enumerate() {
            b.want[0] = near.get(i).copied().unwrap_or(0.0) as f64;
            b.want[1] = side.get(i).copied().unwrap_or(0.0) as f64;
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
        for b in &mut self.bands {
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
                *o += n * b.env[m].sqrt() * b.ratio[m] as f64;
            }
        }
        (out[0] as f32, out[1] as f32)
    }
}

#[cfg(test)]
#[path = "pulsus_struck_plate_field_tests.rs"]
mod tests;
