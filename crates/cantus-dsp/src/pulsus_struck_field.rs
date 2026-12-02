//! Model 7's **contact field**: what the stroke's force puts in the air beyond the heads'
//! own modes — the click of the contact itself and the dense field it feeds (the shell, the
//! hardware, the heads' modes above the ones the drum integrates). In a recorded kick this
//! part stands in a fixed ratio to the contact force, band by band, from a mid stroke to a
//! hard one (`tools/tympanum-phys/residual.py`): a linear path from the force.
//!
//! Per third-octave band and per microphone:
//!
//! - **direct**: the force through the band's filter (the click: as long as the contact);
//! - **glow**: the band's own noise at the level of an energy fed by *the heads' excess of
//!   tension, squared*: a head stretched by a hard stroke scatters its low modes' energy
//!   into the dense upper ones. It grows as the fourth power of the stroke — the
//!   recording's highs after 20 ms grow 12 dB where the click grows 6 —, dies as the
//!   pitch settles, and a soft stroke has none;
//! - **tail**: the band's own noise at the level of an energy the force's band feeds and
//!   that dies with the band's time constant (a dense field has no partials to hear).
//!
//! The force is the collision's, so a harder felt or a faster stroke changes this part by
//! itself. With every gain at zero the field adds exactly nothing.

use crate::math;

/// The field's measure: bands, and per microphone (0 batter side, 1 resonant side) each
/// band's direct gain, tail gain and tail time constant (s).
#[derive(Clone, Debug, Default)]
pub(crate) struct FieldSpec {
    pub hz: Vec<f64>,
    pub direct: [Vec<f64>; 2],
    pub tail: [Vec<f64>; 2],
    pub tau: [Vec<f64>; 2],
    /// The glow's gain per band (its time constant the tail's).
    pub glow: [Vec<f64>; 2],
    /// The power the glow's feed is raised to (0: 1).
    pub glow_pow: f64,
    /// **The power the click's feed is raised to** (0 or 1: the force itself). The glow has
    /// had one since it was fitted and the click never did, which makes the click's brightness
    /// exactly as steep as the contact force's own - and on a tight head that is not steep at
    /// all. Measured over nine speeds in the first 20 ms, the snare's contact force reads 0.94
    /// where its recording reads 1.81, while the kick's reads 2.60 against 2.50: the one piece
    /// whose heads are tight is the one whose click cannot brighten. Raised to `p`, the feed's
    /// high band grows about `p` times as fast with the stroke, and the strike it belongs to is
    /// the first twenty milliseconds and nothing after.
    pub direct_pow: f64,
    /// **How fast the glow forgets**, in seconds. Zero means it forgets at the tail's own rate,
    /// which is what every piece shipped with and which is wrong: the tail is the band ringing
    /// down over seconds, and the nonlinearity that feeds the glow lives only while the head is
    /// deflected. Measured through `Bank` on the shipped tom 1 over nine velocities, the slope
    /// of the high band against the low one reads 1.16 and 1.24 in the 150-400 and 400-900 ms
    /// windows where the drum itself reads **0.96 and 0.21** - the model is still making highs
    /// out of lows half a second after the stick has gone. A glow with its own short time
    /// constant stops when the deflection does.
    ///
    /// It is chosen per piece by the hardest stroke's decay shape, not by the level law: a long
    /// one steepens the law and ruins the decay, and at the 25 ms the law alone asked for, tom 1's
    /// hard stroke sat 17 dB too loud 60-150 ms in. Read against the shape it has a real minimum
    /// (`tools/tympanum-phys/kit_law.py --glow-tau <piece>`): 8 ms for tom 1 and tom 3, 15 ms for
    /// the kick, which the fitter's own per-band taus bracket on all three and name on two.
    pub glow_tau: f64,
}

/// A band-pass section (RBJ, peak gain 1) and its state (transposed direct form II).
#[derive(Clone, Copy, Debug, Default)]
struct Bp {
    b0: f64,
    a1: f64,
    a2: f64,
    z1: f64,
    z2: f64,
}

/// Sections a band is made of, and each one's Q: three in a row are a third octave wide at
/// −3 dB (`4.318 · √(2^⅓ − 1)`) and fall 18 dB an octave on each side. One section falls
/// 6: a band at 1 kHz then stands only 33 dB down at 10 kHz, and fifteen bands of noise
/// through such skirts are a hiss over the whole spectrum — a snare's wires, not a kick.
const SECTIONS: usize = 3;
const Q: f64 = 2.201;

impl Bp {
    fn new(hz: f64, sr: f64) -> Bp {
        let w = std::f64::consts::TAU * hz / sr;
        let (s, c) = math::sin_cos(w);
        let alpha = s / (2.0 * Q);
        Bp {
            b0: alpha / (1.0 + alpha),
            a1: -2.0 * c / (1.0 + alpha),
            a2: (1.0 - alpha) / (1.0 + alpha),
            z1: 0.0,
            z2: 0.0,
        }
    }

    #[inline]
    fn tick(&mut self, x: f64) -> f64 {
        // b = [b0, 0, −b0]
        let y = self.b0 * x + self.z1;
        self.z1 = -self.a1 * y + self.z2;
        self.z2 = -self.b0 * x - self.a2 * y;
        y
    }
}

/// A band: its sections in a row.
///
/// `pub(crate)` so the **plate's** own field uses this band-pass and not a second one: the
/// skirts are the reason it is three sections (one falls 6 dB an octave, and fifteen bands of
/// noise through such skirts are a hiss over the whole spectrum), and that reasoning should not
/// have to be rediscovered per instrument.
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Third([Bp; SECTIONS]);

impl Third {
    pub(crate) fn new(hz: f64, sr: f64) -> Third {
        Third([Bp::new(hz, sr); SECTIONS])
    }

    /// White noise of unit variance through this band comes out with this variance, so dividing
    /// by its square root brings a band's noise back to unit variance.
    pub(crate) fn energy(hz: f64, sr: f64) -> f64 {
        let mut probe = Third::new(hz, sr);
        let mut e = 0.0;
        let mut x = 1.0;
        for _ in 0..8192 {
            let y = probe.tick(x);
            e += y * y;
            x = 0.0;
        }
        e
    }

    #[inline]
    pub(crate) fn tick(&mut self, x: f64) -> f64 {
        let mut y = x;
        for s in &mut self.0 {
            y = s.tick(y);
        }
        y
    }

    pub(crate) fn reset(&mut self) {
        for s in &mut self.0 {
            s.z1 = 0.0;
            s.z2 = 0.0;
        }
    }
}

#[derive(Clone, Debug)]
struct Band {
    force: Third,
    noise: Third,
    /// The band's noise brought to unit variance.
    norm: f64,
    direct: [f64; 2],
    tail: [f64; 2],
    glow: [f64; 2],
    /// The glow's energy per microphone.
    g: [f64; 2],
    /// The tail's energy per microphone and its decay per sample.
    e: [f64; 2],
    k: [f64; 2],
    /// The glow's own decay per sample: `k` when `glow_tau` is zero.
    gk: [f64; 2],
}

/// The field, sounding.
#[derive(Clone, Debug)]
pub(crate) struct Field {
    bands: Vec<Band>,
    rng: u32,
    /// The power the click's feed is raised to; exactly 1.0 leaves the force untouched.
    direct_pow: f64,
    /// The greatest power the glow was fed since the field last rested.
    power_peak: f64,
}

impl Field {
    /// Builds the field (allocates); bands above 0.45 of the rate are left out.
    pub(crate) fn new(spec: &FieldSpec, sr: f64) -> Field {
        let mut bands = Vec::new();
        // Test-only knobs, so the glow can be swept against `nonlinear.py` without a rebuild a
        // value. They do not exist in a shipped build.
        #[cfg(test)]
        let env = |k: &str, d: f64| -> f64 {
            std::env::var(k)
                .ok()
                .and_then(|v| v.trim().parse().ok())
                .unwrap_or(d)
        };
        #[cfg(not(test))]
        let env = |_: &str, d: f64| -> f64 { d };
        let glow_tau = env("CANTUS_GLOW_TAU", spec.glow_tau);
        let glow_scale = env("CANTUS_GLOW_GAIN", 1.0);
        // The tail's gain and its decay, for the bands over `TAIL_FROM`: the voice's 2-12 kHz
        // band rings 218-311 ms where twenty-six recorded takes of the same tom ring 80-122.
        let tail_scale = env("CANTUS_TAIL_GAIN", 1.0);
        let tail_tau = env("CANTUS_TAIL_TAU", 1.0);
        let tail_from = env("CANTUS_TAIL_FROM", 2000.0);
        let direct_scale = env("CANTUS_DIRECT_GAIN", 1.0);
        let direct_pow = env("CANTUS_DIRECT_POW", spec.direct_pow);
        let at = |v: &Vec<f64>, i: usize| v.get(i).copied().unwrap_or(0.0);
        for (i, &hz) in spec.hz.iter().enumerate() {
            if hz <= 0.0 || hz > 0.45 * sr {
                continue;
            }
            let mut probe = Third::new(hz, sr);
            // white noise of unit variance through the band: its variance is the impulse
            // response's energy
            let mut energy = 0.0;
            let mut x = 1.0;
            for _ in 0..8192 {
                let y = probe.tick(x);
                energy += y * y;
                x = 0.0;
            }
            let hot = hz >= tail_from;
            let k = |m: usize| {
                let mut tau = at(&spec.tau[m], i).max(1e-4);
                if hot {
                    tau *= tail_tau;
                }
                math::exp(-1.0 / (tau.max(1e-4) * sr))
            };
            bands.push(Band {
                force: Third::new(hz, sr),
                noise: Third::new(hz, sr),
                norm: 1.0 / energy.sqrt(),
                direct: [
                    if hot { direct_scale } else { 1.0 } * at(&spec.direct[0], i),
                    if hot { direct_scale } else { 1.0 } * at(&spec.direct[1], i),
                ],
                tail: [
                    if hot { tail_scale } else { 1.0 } * at(&spec.tail[0], i),
                    if hot { tail_scale } else { 1.0 } * at(&spec.tail[1], i),
                ],
                glow: [
                    glow_scale * at(&spec.glow[0], i),
                    glow_scale * at(&spec.glow[1], i),
                ],
                g: [0.0; 2],
                e: [0.0; 2],
                k: [k(0), k(1)],
                gk: if glow_tau > 0.0 {
                    let gk = math::exp(-1.0 / (glow_tau * sr));
                    [gk, gk]
                } else {
                    [k(0), k(1)]
                },
            });
        }
        Field {
            bands,
            direct_pow: if direct_pow > 0.0 { direct_pow } else { 1.0 },
            rng: 0x9E37_79B9,
            power_peak: 0.0,
        }
    }

    /// A new stroke: its own noise.
    pub(crate) fn seed(&mut self, seed: u32) {
        self.rng = seed | 1;
    }

    /// One output sample from the contact force (N): the two microphones' share.
    #[inline]
    pub(crate) fn tick(&mut self, force: f64, power: f64) -> (f64, f64) {
        // one white sample of unit variance (uniform over ±√3), xorshift32
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        let white = (self.rng as f64 / 2_147_483_648.0 - 1.0) * 1.732_050_807_568_877_2;
        self.power_peak = self.power_peak.max(power);
        // The click's feed, shaped once for every band: a contact that stiffens as it is
        // driven makes a briefer and brighter pulse, and the force itself carries none of
        // that on a tight head. `1.0` is the force, to the bit.
        let force = if self.direct_pow == 1.0 {
            force
        } else {
            math::powf(force.max(0.0), self.direct_pow)
        };
        let (mut a, mut b) = (0.0, 0.0);
        for band in &mut self.bands {
            // (a force of exactly nothing would let the sections' states fall into the
            // subnormals, where arithmetic is a hundred times slower: 1e-30 N keeps them out)
            let f = band.force.tick(force + 1e-30);
            let n = band.noise.tick(white) * band.norm;
            for m in 0..2 {
                band.e[m] = band.e[m] * band.k[m] + f * f;
            }
            for m in 0..2 {
                band.g[m] = band.g[m] * band.gk[m] + power;
            }
            a += band.direct[0] * f
                + n * (band.tail[0] * band.e[0].sqrt() + band.glow[0] * band.g[0].sqrt());
            b += band.direct[1] * f
                + n * (band.tail[1] * band.e[1].sqrt() + band.glow[1] * band.g[1].sqrt());
        }
        (a, b)
    }

    /// What it still holds, against the stroke's greatest force squared: under `floor`, it
    /// is silent.
    pub(crate) fn quiet(&self, floor: f64) -> bool {
        self.bands
            .iter()
            .all(|b| b.e[0] <= floor && b.e[1] <= floor)
            && self
                .bands
                .iter()
                .all(|b| b.g[0] <= 1e-12 * self.power_peak && b.g[1] <= 1e-12 * self.power_peak)
    }

    pub(crate) fn reset(&mut self) {
        self.power_peak = 0.0;
        for b in &mut self.bands {
            b.force.reset();
            b.noise.reset();
            b.e = [0.0; 2];
            b.g = [0.0; 2];
        }
    }
}
