//! Model 7's **contact field**: what the stroke's force puts in the air beyond the heads'
//! own modes — the click of the contact itself and the dense field it feeds (the shell, the
//! hardware, the heads' modes above the ones the drum integrates). In a recorded kick this
//! part stands in a fixed ratio to the contact force, band by band, from a mid stroke to a
//! hard one (`tools/tympanum-phys/residual.py`): a linear path from the force.
//!
//! Per third-octave band and per microphone:
//!
//! - **direct**: the force through the band's filter (the click: as long as the contact);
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

/// A third octave's Q.
const Q: f64 = 4.318;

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

#[derive(Clone, Debug)]
struct Band {
    force: Bp,
    noise: Bp,
    /// The band's noise brought to unit variance.
    norm: f64,
    direct: [f64; 2],
    tail: [f64; 2],
    /// The tail's energy per microphone and its decay per sample.
    e: [f64; 2],
    k: [f64; 2],
}

/// The field, sounding.
#[derive(Clone, Debug)]
pub(crate) struct Field {
    bands: Vec<Band>,
    rng: u32,
}

impl Field {
    /// Builds the field (allocates); bands above 0.45 of the rate are left out.
    pub(crate) fn new(spec: &FieldSpec, sr: f64) -> Field {
        let mut bands = Vec::new();
        let at = |v: &Vec<f64>, i: usize| v.get(i).copied().unwrap_or(0.0);
        for (i, &hz) in spec.hz.iter().enumerate() {
            if hz <= 0.0 || hz > 0.45 * sr {
                continue;
            }
            let mut probe = Bp::new(hz, sr);
            // white noise of unit variance through the band: its variance is the impulse
            // response's energy
            let mut energy = 0.0;
            let mut x = 1.0;
            for _ in 0..8192 {
                let y = probe.tick(x);
                energy += y * y;
                x = 0.0;
            }
            let k = |m: usize| {
                let tau = at(&spec.tau[m], i).max(1e-4);
                math::exp(-1.0 / (tau * sr))
            };
            bands.push(Band {
                force: Bp::new(hz, sr),
                noise: Bp::new(hz, sr),
                norm: 1.0 / energy.sqrt(),
                direct: [at(&spec.direct[0], i), at(&spec.direct[1], i)],
                tail: [at(&spec.tail[0], i), at(&spec.tail[1], i)],
                e: [0.0; 2],
                k: [k(0), k(1)],
            });
        }
        Field {
            bands,
            rng: 0x9E37_79B9,
        }
    }

    /// A new stroke: its own noise.
    pub(crate) fn seed(&mut self, seed: u32) {
        self.rng = seed | 1;
    }

    /// One output sample from the contact force (N): the two microphones' share.
    #[inline]
    pub(crate) fn tick(&mut self, force: f64) -> (f64, f64) {
        // one white sample of unit variance (uniform over ±√3), xorshift32
        self.rng ^= self.rng << 13;
        self.rng ^= self.rng >> 17;
        self.rng ^= self.rng << 5;
        let white = (self.rng as f64 / 2_147_483_648.0 - 1.0) * 1.732_050_807_568_877_2;
        let (mut a, mut b) = (0.0, 0.0);
        for band in &mut self.bands {
            let f = band.force.tick(force);
            let n = band.noise.tick(white) * band.norm;
            for m in 0..2 {
                band.e[m] = band.e[m] * band.k[m] + f * f;
            }
            a += band.direct[0] * f + band.tail[0] * n * band.e[0].sqrt();
            b += band.direct[1] * f + band.tail[1] * n * band.e[1].sqrt();
        }
        (a, b)
    }

    /// What it still holds, against the stroke's greatest force squared: under `floor`, it
    /// is silent.
    pub(crate) fn quiet(&self, floor: f64) -> bool {
        self.bands
            .iter()
            .all(|b| b.e[0] <= floor && b.e[1] <= floor)
    }

    pub(crate) fn reset(&mut self) {
        for b in &mut self.bands {
            b.force.z1 = 0.0;
            b.force.z2 = 0.0;
            b.noise.z1 = 0.0;
            b.noise.z2 = 0.0;
            b.e = [0.0; 2];
        }
    }
}
