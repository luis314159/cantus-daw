//! Model 7, **struck** (round 43): a drum as the thing that is hit, not as what a recording
//! of it measured (`docs/round43/tympanum-plan.md`; the prototype it is written from is
//! `tools/tympanum-phys/head.py`).
//!
//! - **Two heads**, each a set of the circular membrane's Bessel modes `(m, n)`, every mode
//!   carrying the mass of the air that moves with it, and one tension per head that rises
//!   with the head's stretch (Berger's form of the von Kármán plate: the pitch glide, which
//!   follows the head's energy — Avanzini, Marogna & Bank, JASA 2012).
//! - **The shell's air** between them: a spring on the heads' volume displacement (the
//!   `m = 0` modes couple into the doublets a two-headed drum has — Avanzini & Marogna,
//!   IEEE TASLP 2010) and the column's axial modes as masses on springs; a vent or port as a
//!   plug of air.
//! - **The beater or stick**: a mass meeting the batter head through a Hunt–Crossley contact
//!   `F = K x^α (1 + μ ẋ)` (Hunt & Crossley 1975), spread over a disc that grows with the
//!   compression. The force is the collision's own: its length, its onset and how both
//!   change with the stroke's speed are not parameters.
//! - **Microphones**: the heads' volume acceleration (the monopole that carries) and the
//!   near field under the mic, which dies with distance as `exp(−k d)` — a membrane's waves
//!   are far slower than sound.
//!
//! Integrated by velocity Verlet at [`OS`] times the output rate, in `f64`, with
//! `cantus_dsp::math` only: the same bits on every machine and for any chunking. Everything
//! is allocated by [`Drum::new`]; a strike and the render allocate nothing.

use crate::math;

#[path = "pulsus_struck_bessel.rs"]
pub(crate) mod bessel;
#[path = "pulsus_struck_field.rs"]
pub(crate) mod field;
#[path = "pulsus_struck_kit.rs"]
pub(crate) mod kit;
/// The struck plate's mode set: a cymbal's modes are generated from laws and the lines the
/// recordings could give, never listed (round 43/44, `research/cymbals-model7/`).
#[path = "pulsus_struck_plate.rs"]
pub(crate) mod plate;

/// Baking a piece: the physical voice recording itself (BACKLOG §4c.3).
#[path = "pulsus_struck_bake.rs"]
pub mod bake;
#[path = "pulsus_struck_uneven.rs"]
pub(crate) mod uneven;
#[path = "pulsus_struck_wires.rs"]
pub(crate) mod wires;

#[cfg(test)]
#[path = "pulsus_struck_tests.rs"]
mod tests;
// r45:tympanum — model 7's golden (ADR 0173).
#[cfg(test)]
#[path = "pulsus_struck_golden_tests.rs"]
mod golden_tests;

/// Air: density (kg/m³) and the speed of sound (m/s).
pub(crate) const RHO0: f64 = 1.2;
pub(crate) const C0: f64 = 343.0;
/// Integration steps per output sample while the beater is on the head (the contact is
/// stiff and short), and once it has left (the heads alone: their highest mode is a tenth
/// of the rate).
pub(crate) const OS: u32 = 4;
pub(crate) const OS_FREE: u32 = 2;
/// A mode is let go when it holds less than this share of the hardest stroke's energy
/// (110 dB under): the upper modes die in a few tenths of a second, and a drum that rings
/// on its few long partials should cost what those cost.
const LET_GO: f64 = 1e-11;
/// Contact-disc radii the shapes are tabulated at.
const DISCS: usize = 24;
/// Where a stroke may land about its usual place, in units of the beater's `wander`: no two
/// strokes of a hand or a foot fall on the same spot, and where a head is struck is what
/// each of its modes gets. The first is the usual place itself.
pub(crate) const LANDS: [f64; 5] = [0.0, -0.7, 0.7, -1.4, 1.4];

/// One head.
#[derive(Clone, Debug)]
pub(crate) struct HeadSpec {
    /// Surface density, kg/m²; tension at rest, N/m; the film's `E h / (1 − ν²)`, N/m.
    pub sigma: f64,
    pub tension: f64,
    pub eh: f64,
    /// Modes with `j_mn < jmax` and `m ≤ mmax`.
    pub jmax: f64,
    pub mmax: usize,
    /// Where its microphone stands: radius from the centre and distance from the head, m;
    /// and the near field's share of its signal (the rest the volume term).
    pub r_mic: f64,
    pub d_mic: f64,
    pub mic_near: f64,
    /// Its loss against the drum's curve.
    pub loss: f64,
    /// Where its microphone stands around the head, radians from the stroke's radius.
    pub th_mic: f64,
    /// The pull's unevenness around the hoop: harmonic `p = 1, 2, …` as `(ε_p, φ_p)`, the
    /// tension `T₀ (1 + Σ ε_p (r/a)^p cos(p θ − φ_p))`; and the modes it mixes (`j < jmix`).
    /// Empty, all zero or `jmix` 0: a perfect head (`pulsus_struck_uneven.rs`).
    pub uneven: Vec<(f64, f64)>,
    pub jmix: f64,
}

/// What strikes the batter head.
#[derive(Clone, Debug)]
pub(crate) struct BeaterSpec {
    pub mass: f64,
    /// `F = (k x^alpha + k_lin x) (1 + mu ẋ)`: the felt, and the stiffness it has at the
    /// first touch. A pure power law begins too gently: a recorded stroke's click above
    /// 5 kHz lasts under 6 ms and grows as the stroke's speed does, which is a force that
    /// begins as `k_lin v t`.
    pub k: f64,
    pub alpha: f64,
    pub mu: f64,
    pub k_lin: f64,
    /// The soft skin of the contact, m: the fuzz of a felt, the coating of a head. Under it
    /// the surfaces only settle on each other — the law sees `√(x² + s²) − s` for the
    /// compression `x` — so a slow stroke begins gently however hard the body under the skin
    /// is, and a fast one is through it at once. A recorded soft stroke has far less of a
    /// click than its speed alone would leave it. 0: none.
    pub skin: f64,
    /// The face's curvature radius (the disc grows as `√(R x)`), the disc's least and
    /// greatest radius, m.
    pub radius: f64,
    pub r_c0: f64,
    pub r_cmax: f64,
    /// Where it lands, m from the centre, and how far from there a stroke may fall, m (the
    /// spread of a player's strokes; 0: always the same spot).
    pub r_s: f64,
    pub wander: f64,
}

/// A two-headed drum.
#[derive(Clone, Debug)]
pub(crate) struct DrumSpec {
    /// The heads' radius and the shell's depth, m.
    pub a: f64,
    pub depth: f64,
    pub batter: HeadSpec,
    pub resonant: HeadSpec,
    /// The port (or vent): radius (0 none), length, resistance (N·s/m), and how much of its
    /// volume acceleration the front mic hears against the resonant head's.
    pub port_r: f64,
    pub port_len: f64,
    pub port_res: f64,
    pub port_mix: f64,
    /// The air column's axial modes, and their loss (a share of critical).
    pub axial: usize,
    pub axial_loss: f64,
    /// The shell's air modes with nodal diameters: `m = 1 ..= cross`, `cross_axial` of each
    /// along the shell, meeting the heads' modes under `cross_j` (0: none).
    pub cross: usize,
    pub cross_axial: usize,
    pub cross_j: f64,
    /// Loss `σ` (1/s) against frequency (Hz), interpolated on log frequency.
    pub loss_hz: Vec<f64>,
    pub loss_sigma: Vec<f64>,
    /// How much a head's losses grow with its stretch: `σ (1 + loss_nl (T / T₀ − 1))` — what
    /// a stretched head hands to its higher modes and to the air faster than a linear one
    /// (a recorded hard stroke falls about 2.5 times as fast as a soft one at first).
    pub loss_nl: f64,
    /// What each head (batter, resonant) loses to the air it pushes: a resistance on its
    /// volume velocity, Pa·s/m³. A mode that moves no air — every one with a nodal
    /// diameter on a perfect head — loses nothing by it: on a recorded kick the (1,1) rings
    /// 6 s where the fundamental rings 2.5.
    pub rad: [f64; 2],
    /// What the drum as a whole loses as a source of sound: a resistance on the volume it
    /// pushes out *in all* (one head's less the other's), Pa·s/m³. Two heads moving
    /// together push nothing out — a tom's fundamental, which rings for seconds — and two
    /// heads breathing push twice.
    pub rad_net: f64,
    pub beater: BeaterSpec,
    /// The contact field (the click and the dense field the force feeds); empty: none.
    pub field: field::FieldSpec,
    /// A snare's wires on the resonant head (none: `count` 0), and what their impacts put
    /// in the air (the field's click, fed by the wires' force).
    pub wires: wires::WireSpec,
    pub wire_field: field::FieldSpec,
}

/// A head's modes and their state.
#[derive(Clone, Debug)]
pub(crate) struct Head {
    pub j: Vec<f64>,
    pub m: Vec<u8>,
    pub mass: Vec<f64>,
    /// `1 / mass`.
    inv: Vec<f64>,
    /// Stiffness per unit tension.
    pub k0: Vec<f64>,
    /// Volume displacement per unit modal displacement, m².
    pub s: Vec<f64>,
    /// Each mode's weight at this head's microphone (per unit acceleration).
    pub w: Vec<f64>,
    pub sig: Vec<f64>,
    /// The mode's frequency at rest, in the air but uncoupled, Hz.
    pub f0: Vec<f64>,
    pub q: Vec<f64>,
    pub v: Vec<f64>,
    pub acc: Vec<f64>,
    pub t0: f64,
    pub eh: f64,
    pub area: f64,
    /// The pure modes it was built from, and (an uneven head) which of them were mixed and
    /// how: `mix_u[c * k + i]`, the pure `mix_sel[c]`'s share in the mode `mix_sel[i]`.
    pub pure: Vec<uneven::Pure>,
    mix_sel: Vec<usize>,
    mix_u: Vec<f64>,
    /// What the shell's air modes with nodal diameters push each mode with, this step.
    ext: Vec<f64>,
    /// The modes still sounding: the first `n` (the rest have died and rest at zero).
    pub n: usize,
    /// The modes never let go while the drum only answers another's sound (0: none kept).
    keep: usize,
    /// Its stiffest mode's `k₀ / m` (its `ω²` per unit tension).
    lam: f64,
}

/// A test-only multiplier on the loss above a frequency, so the head's top end can be fitted
/// against `nonlinear.py` and `hidecay` without a rebuild a value. Absent from a shipped build.
#[cfg(test)]
fn loss_hi() -> (f64, f64) {
    let e = |k: &str, d: f64| -> f64 {
        std::env::var(k)
            .ok()
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(d)
    };
    (e("CANTUS_LOSS_HI", 1.0), e("CANTUS_LOSS_HI_FROM", 1000.0))
}

#[cfg(not(test))]
fn loss_hi() -> (f64, f64) {
    (1.0, 1000.0)
}

fn interp_loss(spec: &DrumSpec, hz: f64) -> f64 {
    let (hi, from) = loss_hi();
    let lift = if hi != 1.0 && hz > from {
        // ramped in over an octave, so no mode sees a step
        1.0 + (hi - 1.0) * (math::log2(hz / from)).min(1.0)
    } else {
        1.0
    };
    let (xs, ys) = (&spec.loss_hz, &spec.loss_sigma);
    if xs.is_empty() || ys.len() != xs.len() {
        return 0.0;
    }
    if hz <= xs[0] {
        return lift * ys[0];
    }
    for i in 1..xs.len() {
        if hz <= xs[i] {
            let t = math::ln(hz / xs[i - 1]) / math::ln(xs[i] / xs[i - 1]);
            return lift * (ys[i - 1] + t * (ys[i] - ys[i - 1]));
        }
    }
    lift * ys[ys.len() - 1]
}

impl Head {
    /// The head's modes, and (for a head that is struck) their shapes over the contact's
    /// discs, disc-major rows.
    fn new(spec: &DrumSpec, h: &HeadSpec, strike: Option<&BeaterSpec>) -> (Head, Vec<f64>) {
        let a = spec.a;
        let area = std::f64::consts::PI * a * a;
        let mixing = h.jmix > 0.0 && h.uneven.iter().any(|x| x.0 != 0.0);
        // The pure modes: the cosine twin of each (the one a stroke on the θ = 0 radius
        // excites); under `jmix` on an uneven head the sine twin as well.
        let mut modes: Vec<uneven::Pure> = Vec::new();
        for m in 0..=h.mmax {
            for z in bessel::zeros(m, h.jmax) {
                modes.push((z, m as u8, false));
            }
        }
        modes.sort_by(|x, y| x.0.total_cmp(&y.0));
        if mixing {
            let mut all = Vec::with_capacity(2 * modes.len());
            for &(z, m, _) in &modes {
                all.push((z, m, false));
                if m > 0 && z < h.jmix {
                    all.push((z, m, true));
                }
            }
            modes = all;
        }
        let n = modes.len();
        let mut head = Head {
            j: Vec::with_capacity(n),
            m: Vec::with_capacity(n),
            mass: Vec::with_capacity(n),
            inv: Vec::new(),
            k0: Vec::with_capacity(n),
            s: Vec::with_capacity(n),
            w: Vec::with_capacity(n),
            sig: Vec::with_capacity(n),
            f0: Vec::with_capacity(n),
            q: vec![0.0; n],
            v: vec![0.0; n],
            acc: vec![0.0; n],
            t0: h.tension,
            eh: h.eh,
            area,
            pure: modes.clone(),
            mix_sel: Vec::new(),
            mix_u: Vec::new(),
            ext: vec![0.0; n],
            n,
            keep: 0,
            lam: 1.0,
        };
        let mut jv = Vec::new();
        for &(j, m, sine) in &modes {
            let m_us = m as usize;
            bessel::bessel_j_all(m_us + 1, j, &mut jv);
            let jm1 = jv[m_us + 1];
            // ∫φ² over the head, over its area: J_{m+1}(j)² (half that for m ≥ 1).
            let norm = if m == 0 { jm1 * jm1 } else { 0.5 * jm1 * jm1 };
            let vol = if m == 0 { 2.0 * jv[1] / j } else { 0.0 };
            // The air moving with the head, both sides: about ρ₀ / k a side.
            let sig = h.sigma + 2.0 * RHO0 * a / j;
            let mass = sig * area * norm;
            let k0 = area * norm * (j / a) * (j / a);
            let f0 = (h.tension * k0 / mass).sqrt() / std::f64::consts::TAU;
            let mut near = bessel::bessel_j(m_us, j * h.r_mic / a) * math::exp(-j * h.d_mic / a);
            // where the microphone stands around the head (0: on the stroke's radius)
            if sine {
                near *= math::sin(m as f64 * h.th_mic);
            } else if h.th_mic != 0.0 {
                near *= math::cos(m as f64 * h.th_mic);
            }
            head.j.push(j);
            head.m.push(m);
            head.mass.push(mass);
            head.k0.push(k0);
            head.s.push(area * vol);
            head.w.push((1.0 - h.mic_near) * vol + h.mic_near * near);
            head.sig.push(h.loss * interp_loss(spec, f0));
            head.f0.push(f0);
        }
        let mut discs = Vec::new();
        if let Some(bt) = strike {
            // one table a landing place (one in all when the strokes do not wander)
            let lands = if bt.wander > 0.0 { LANDS.len() } else { 1 };
            discs = vec![0.0; lands * DISCS * n];
            for row in 0..lands * DISCS {
                let (land, d) = (row / DISCS, row % DISCS);
                let r_s = (bt.r_s + LANDS[land] * bt.wander).abs().min(0.9 * a);
                let rc = bt.r_c0 + (bt.r_cmax - bt.r_c0) * d as f64 / (DISCS - 1) as f64;
                for i in 0..n {
                    if modes[i].2 {
                        continue; // a sine twin has a node under the stroke
                    }
                    let k = head.j[i] / a;
                    let x = (k * rc).max(1e-9);
                    // the shape at the disc's centre times the disc's low-pass 2 J₁(k r) / (k r)
                    discs[row * n + i] = bessel::bessel_j(head.m[i] as usize, k * r_s)
                        * 2.0
                        * bessel::bessel_j(1, x)
                        / x;
                }
            }
        }
        if mixing {
            head.mix(spec, h, &modes, &mut discs);
        }
        head.inv = head.mass.iter().map(|m| 1.0 / m).collect();
        head.lam = head
            .k0
            .iter()
            .zip(&head.inv)
            .map(|(k, i)| k * i)
            .fold(1e-300, f64::max);
        (head, discs)
    }

    /// The uneven head's own modes in place of the pure ones under `jmix`
    /// (`pulsus_struck_uneven.rs`).
    fn mix(&mut self, spec: &DrumSpec, h: &HeadSpec, modes: &[uneven::Pure], discs: &mut [f64]) {
        let n = modes.len();
        let sel: Vec<usize> = (0..n).filter(|&i| modes[i].0 < h.jmix).collect();
        let k = sel.len();
        if k < 2 {
            return;
        }
        let pure: Vec<uneven::Pure> = sel.iter().map(|&i| modes[i]).collect();
        let mass: Vec<f64> = sel.iter().map(|&i| self.mass[i]).collect();
        let k0: Vec<f64> = sel.iter().map(|&i| self.k0[i]).collect();
        let harmonics: Vec<(usize, f64, f64)> = h
            .uneven
            .iter()
            .enumerate()
            .map(|(p, &(eps, phi))| (p + 1, eps, phi))
            .collect();
        let mixed = uneven::mix(spec.a, &pure, &mass, &k0, &harmonics);
        let (s0, w0) = (self.s.clone(), self.w.clone());
        let (j0, m0) = (self.j.clone(), self.m.clone());
        let d0 = discs.to_vec();
        for (i, &at) in sel.iter().enumerate() {
            let (mut s, mut w) = (0.0, 0.0);
            for (c, &from) in sel.iter().enumerate() {
                let u = mixed.u[c * k + i];
                s += u * s0[from];
                w += u * w0[from];
            }
            let lead = sel[mixed.lead[i]];
            let f0 = (h.tension * mixed.lambda[i]).max(0.0).sqrt() / std::f64::consts::TAU;
            self.j[at] = j0[lead];
            self.m[at] = m0[lead];
            self.mass[at] = 1.0;
            self.k0[at] = mixed.lambda[i];
            self.s[at] = s;
            self.w[at] = w;
            self.f0[at] = f0;
            self.sig[at] = h.loss * interp_loss(spec, f0);
            if !discs.is_empty() {
                for d in 0..discs.len() / n {
                    let mut ph = 0.0;
                    for (c, &from) in sel.iter().enumerate() {
                        ph += mixed.u[c * k + i] * d0[d * n + from];
                    }
                    discs[d * n + at] = ph;
                }
            }
        }
        self.mix_sel = sel;
        self.mix_u = mixed.u;
    }

    /// A quantity given per pure mode (a shape's integral), per mode of the head as it is.
    fn through_mix(&self, pure: &[f64]) -> Vec<f64> {
        let mut out = pure.to_vec();
        let k = self.mix_sel.len();
        for (i, &at) in self.mix_sel.iter().enumerate() {
            let mut s = 0.0;
            for (c, &from) in self.mix_sel.iter().enumerate() {
                s += self.mix_u[c * k + i] * pure[from];
            }
            out[at] = s;
        }
        out
    }

    /// The head's relative stretch `ΔA / A₀`: half its mean squared slope.
    #[inline]
    pub(crate) fn stretch(&self) -> f64 {
        let mut e = 0.0;
        for (k, q) in self.k0[..self.n].iter().zip(&self.q[..self.n]) {
            e += k * q * q;
        }
        0.5 * e / self.area
    }

    fn energy(&self) -> f64 {
        let mut e = 0.0;
        for i in 0..self.q.len() {
            e += 0.5 * self.mass[i] * self.v[i] * self.v[i]
                + 0.5 * self.t0 * self.k0[i] * self.q[i] * self.q[i];
        }
        let st = self.stretch();
        e + 0.5 * self.eh * self.area * st * st
    }
}

/// One of the shell's air modes with nodal diameters: `J_m(j′ r/a) · cos mθ (or sin) ·
/// cos(l π z / L)`, `j′` the first zero of `J_m′` (the wall is rigid). Under its own
/// frequency it is air shuttling from one side of the shell to the other — a mass on the
/// heads' modes of the same `m` and the path by which a head's `(1,1)` drives the other
/// head's.
#[derive(Clone, Debug)]
struct Cross {
    /// The heads' modes its shape across the shell meets (index, `∫ψ φ dS`): the same for
    /// every one of its modes along the shell, so the sums over the heads are made once.
    b: Vec<(u32, f64)>,
    r: Vec<(u32, f64)>,
    along: Vec<Along>,
}

/// One of a cross shape's modes along the shell: `ω²`, the stiffness `ρ c² / ∫ψ² dV`, the
/// sign at the resonant head, the air's place in it, its speed and acceleration.
#[derive(Clone, Copy, Debug)]
struct Along {
    w2: f64,
    kappa: f64,
    sgn: f64,
    /// `1 / ω`.
    lossw: f64,
    xi: f64,
    xiv: f64,
    xia: f64,
}

impl Cross {
    /// The air modes for `m = 1 ..= spec.cross`, `l = 0 .. spec.cross_axial`, both twins
    /// where a head has both.
    fn build(spec: &DrumSpec, b: &Head, r: &Head) -> Vec<Cross> {
        const NR: usize = 256;
        let a = spec.a;
        let mut out = Vec::new();
        let mut jv = Vec::new();
        for m in 1..=spec.cross {
            let jd = bessel::dzero(m);
            // the air mode's radial shape at the quadrature's radii, and ∫R² r dr
            let mut shape = [0.0; NR];
            let mut norm = 0.0;
            let dr = a / NR as f64;
            for (k, s) in shape.iter_mut().enumerate() {
                let x = (k as f64 + 0.5) / NR as f64;
                *s = bessel::bessel_j(m, jd * x);
                norm += *s * *s * x * a * dr;
            }
            for sine in [false, true] {
                // ∫ψ φ dS for each pure mode of this m and twin, then through the head's mix
                let meet = |h: &Head, jv: &mut Vec<f64>| -> Vec<(u32, f64)> {
                    let n = h.pure.len();
                    let mut c = vec![0.0; n];
                    let mut any = false;
                    for (i, &(j, pm, ps)) in h.pure.iter().enumerate() {
                        if pm as usize != m || ps != sine || j > spec.cross_j {
                            continue;
                        }
                        let mut s = 0.0;
                        for (k, sh) in shape.iter().enumerate() {
                            let x = (k as f64 + 0.5) / NR as f64;
                            bessel::bessel_j_all(m, j * x, jv);
                            s += sh * jv[m] * x * a * dr;
                        }
                        c[i] = std::f64::consts::PI * s;
                        any = true;
                    }
                    if !any {
                        return Vec::new();
                    }
                    let c = h.through_mix(&c);
                    let top = c.iter().fold(0.0f64, |t, x| t.max(x.abs()));
                    c.iter()
                        .enumerate()
                        .filter(|(_, x)| x.abs() > 1e-4 * top)
                        .map(|(i, x)| (i as u32, *x))
                        .collect()
                };
                let (cb, cr) = (meet(b, &mut jv), meet(r, &mut jv));
                if cb.is_empty() && cr.is_empty() {
                    continue;
                }
                let mut along = Vec::new();
                for l in 0..spec.cross_axial {
                    let kz = std::f64::consts::PI * l as f64 / spec.depth;
                    let kr = jd / a;
                    let vol =
                        std::f64::consts::PI * norm * spec.depth * if l == 0 { 1.0 } else { 0.5 };
                    along.push(Along {
                        w2: C0 * C0 * (kr * kr + kz * kz),
                        kappa: RHO0 * C0 * C0 / vol,
                        sgn: if l % 2 == 0 { 1.0 } else { -1.0 },
                        lossw: 1.0 / (C0 * (kr * kr + kz * kz).sqrt()),
                        xi: 0.0,
                        xiv: 0.0,
                        xia: 0.0,
                    });
                }
                out.push(Cross {
                    b: cb,
                    r: cr,
                    along,
                });
            }
        }
        out
    }

    /// What each head puts into its shape: `∫ w ψ dS` (batter into the shell positive,
    /// resonant out of it positive).
    #[inline]
    fn drive(&self, qb: &[f64], qr: &[f64]) -> (f64, f64) {
        let (mut ub, mut ur) = (0.0, 0.0);
        for &(i, c) in &self.b {
            ub += c * qb[i as usize];
        }
        for &(i, c) in &self.r {
            ur += c * qr[i as usize];
        }
        (ub, ur)
    }
}

#[inline]
fn dot(a: &[f64], b: &[f64]) -> f64 {
    let mut s = [0.0f64; 4];
    let n = a.len().min(b.len());
    let mut i = 0;
    while i + 4 <= n {
        for k in 0..4 {
            s[k] += a[i + k] * b[i + k];
        }
        i += 4;
    }
    let mut t = (s[0] + s[1]) + (s[2] + s[3]);
    while i < n {
        t += a[i] * b[i];
        i += 1;
    }
    t
}

/// The drum, sounding.
#[derive(Clone, Debug)]
pub(crate) struct Drum {
    pub b: Head,
    pub r: Head,
    sr: f64,
    kair: f64,
    /// The port's area, its plug's mass, its place and speed.
    ap: f64,
    mp: f64,
    port_res: f64,
    port_mix: f64,
    xp: f64,
    vp: f64,
    accp: f64,
    /// The column's axial modes: angular frequency, sign at the resonant head, the air's
    /// place in each (ξ), its speed and acceleration; mass `2 κ / ω²`.
    wn: Vec<f64>,
    sgn: Vec<f64>,
    xi: Vec<f64>,
    xiv: Vec<f64>,
    xia: Vec<f64>,
    axial_loss: f64,
    cross: Vec<Cross>,
    rad: [f64; 2],
    rad_net: f64,
    loss_nl: f64,
    /// The heads' tensions as built (batter, resonant) and the losses' scale: the piece's
    /// tuning and ring ([`Drum::voice`]).
    t_base: [f64; 2],
    loss_scale: f64,
    /// The beater: on the head or gone, its felt's compression and its speed.
    beater: BeaterSpec,
    on: bool,
    x: f64,
    /// The work the felt has taken this stroke, J, and where it was last read (`x`, `κ`).
    felt_work: f64,
    felt_last: (f64, f64),
    vy: f64,
    /// The batter modes' shapes over the contact disc, `DISCS` radii, mode-major rows.
    discs: Vec<f64>,
    /// What a unit force over each tabulated disc does to the head's acceleration under
    /// it: `Σ φ² / m`.
    gdisc: Vec<f64>,
    /// The shapes over the disc as it is now, and which landing place's table is read.
    ph: Vec<f64>,
    land: usize,
    step: u32,
    /// Output samples since it last rested.
    samples: u32,
    pub force: f64,
    /// The heads' excess of tension, squared and summed (what feeds the field's glow).
    pub power: f64,
    /// The air the drum pushes out in all, as a volume acceleration (m³/s²): what another
    /// piece of the kit hears of it as a pressure `ρ₀ Q̈ / 4π d`. And the other pieces' sound
    /// on this drum's heads, Pa (batter side, resonant side).
    pub radiated: f64,
    press: (f64, f64),
    glow_pow: f64,
    /// The contact field, and the force's sum over the output sample's steps.
    field: field::Field,
    wires: wires::Wires,
    wfield: field::Field,
    wire_sum: f64,
    /// The wires' force, the output sample's mean (about their press at rest), N.
    pub wire: f64,
    force_sum: f64,
    force_peak: f64,
    strokes: u32,
    active: bool,
    /// The energy of the hardest stroke since it last rested, J.
    peak: f64,
}

#[cfg(test)]
fn loss_nl_scale() -> f64 {
    std::env::var("CANTUS_LOSS_NL")
        .ok()
        .and_then(|v| v.trim().parse().ok())
        .unwrap_or(1.0)
}

#[cfg(not(test))]
fn loss_nl_scale() -> f64 {
    1.0
}

impl Drum {
    /// Builds the drum (allocates; never on the audio thread).
    pub(crate) fn new(spec: &DrumSpec, sr: f32) -> Drum {
        let (b, discs) = Head::new(spec, &spec.batter, Some(&spec.beater));
        let (r, _) = Head::new(spec, &spec.resonant, None);
        let area = std::f64::consts::PI * spec.a * spec.a;
        let vol = area * spec.depth;
        let ap = if spec.port_r > 0.0 {
            std::f64::consts::PI * spec.port_r * spec.port_r
        } else {
            0.0
        };
        let mp = if ap > 0.0 {
            RHO0 * ap * (spec.port_len + 1.7 * spec.port_r)
        } else {
            1.0
        };
        let wires = wires::Wires::new(spec, &spec.wires, &r);
        let nb = b.j.len();
        let gdisc: Vec<f64> = (0..discs.len() / nb.max(1))
            .map(|d| {
                (0..nb)
                    .map(|i| discs[d * nb + i] * discs[d * nb + i] * b.inv[i])
                    .sum()
            })
            .collect();
        let cross = if spec.cross > 0 && spec.cross_axial > 0 {
            Cross::build(spec, &b, &r)
        } else {
            Vec::new()
        };
        let wn: Vec<f64> = (1..=spec.axial)
            .map(|q| std::f64::consts::PI * C0 * q as f64 / spec.depth)
            .collect();
        let sgn: Vec<f64> = (1..=spec.axial)
            .map(|q| if q % 2 == 0 { 1.0 } else { -1.0 })
            .collect();
        Drum {
            b,
            r,
            sr: sr as f64,
            kair: RHO0 * C0 * C0 / vol,
            ap,
            mp,
            port_res: spec.port_res,
            port_mix: spec.port_mix,
            xp: 0.0,
            vp: 0.0,
            accp: 0.0,
            xi: vec![0.0; wn.len()],
            xiv: vec![0.0; wn.len()],
            xia: vec![0.0; wn.len()],
            wn,
            sgn,
            axial_loss: spec.axial_loss,
            cross,
            rad: spec.rad,
            rad_net: spec.rad_net,
            // A test-only multiplier, so the nonlinear loss can be swept against
            // `nonlinear.py` without a rebuild a value. It does not exist in a shipped build.
            loss_nl: spec.loss_nl * loss_nl_scale(),
            t_base: [spec.batter.tension, spec.resonant.tension],
            loss_scale: 1.0,
            beater: spec.beater.clone(),
            on: false,
            x: 0.0,
            felt_work: 0.0,
            felt_last: (0.0, 0.0),
            vy: 0.0,
            ph: discs[..nb].to_vec(),
            land: 0,
            gdisc,
            discs,
            step: 0,
            samples: 0,
            force: 0.0,
            power: 0.0,
            radiated: 0.0,
            press: (0.0, 0.0),
            glow_pow: if spec.field.glow_pow > 0.0 {
                spec.field.glow_pow
            } else {
                1.0
            },
            field: field::Field::new(&spec.field, sr as f64),
            wfield: field::Field::new(&spec.wire_field, sr as f64),
            wires,
            wire_sum: 0.0,
            wire: 0.0,
            force_sum: 0.0,
            force_peak: 0.0,
            strokes: 0,
            active: false,
            peak: 0.0,
        }
    }

    /// The beater sets off towards the head at `v0` m/s from where the head is now (a head
    /// still moving is met as it is), at the usual place. Allocation-free. (The kit always
    /// says where a stroke lands, so this one is the tests' own.)
    #[cfg(test)]
    pub(crate) fn strike(&mut self, v0: f64) {
        self.strike_at(v0, 0);
    }

    /// The beater sets off as above, at one of the landing places (`LANDS`, index 0 being the
    /// usual place — the only one where the strokes do not wander). Allocation-free.
    pub(crate) fn strike_at(&mut self, v0: f64, land: usize) {
        let n = self.b.j.len();
        self.land = if self.discs.len() >= LANDS.len() * DISCS * n {
            land.min(LANDS.len() - 1)
        } else {
            0
        };
        self.b.n = self.b.j.len();
        self.r.n = self.r.j.len();
        (self.b.keep, self.r.keep) = (0, 0);
        // the face on the head as it is, the felt not yet pressed
        let first = self.land * DISCS * n;
        self.ph.copy_from_slice(&self.discs[first..first + n]);
        self.x = 0.0;
        self.felt_work = 0.0;
        self.felt_last = (0.0, 0.0);
        self.vy = v0;
        self.on = true;
        self.active = true;
        self.strokes = self.strokes.wrapping_add(1);
        self.field
            .seed(0x9E37_79B9u32.wrapping_mul(self.strokes) ^ self.step);
        self.peak = self.peak.max(0.5 * self.beater.mass * v0 * v0);
    }

    pub(crate) fn active(&self) -> bool {
        self.active
    }

    /// The drum begins to answer another's sound: it sounds without a stroke, keeping its
    /// low modes (those under `j` 20) for as long as it only answers. A drum already
    /// sounding is left as it is. Allocation-free.
    pub(crate) fn wake(&mut self) {
        if self.active {
            return;
        }
        self.active = true;
        // (its rest is measured against a soft stroke's energy: a millijoule)
        self.peak = self.peak.max(1.0e-3);
        for h in [&mut self.b, &mut self.r] {
            h.keep = h.j.iter().take_while(|j| **j < 20.0).count().max(1);
        }
    }

    /// The other pieces' sound on the heads' outer faces for the samples to come, Pa.
    #[inline]
    pub(crate) fn hear(&mut self, batter: f64, resonant: f64) {
        self.press = (batter, resonant);
    }

    /// The piece's tuning and ring: every head's tension times `ratio²` (the heads'
    /// partials times `ratio`; the air's stay where the shell puts them, as on a drum tuned
    /// with its key) and every loss over `ring`. At 1 and 1 nothing changes, to the bit.
    /// Allocation-free.
    pub(crate) fn voice(&mut self, ratio: f64, ring: f64) {
        let ratio = if ratio.is_finite() && ratio > 0.0 {
            ratio
        } else {
            1.0
        };
        let ring = if ring.is_finite() && ring > 0.0 {
            ring
        } else {
            1.0
        };
        self.b.t0 = self.t_base[0] * ratio * ratio;
        self.r.t0 = self.t_base[1] * ratio * ratio;
        self.loss_scale = 1.0 / ring;
    }

    /// The beater is on its way or on the head.
    #[cfg(test)]
    pub(crate) fn in_contact(&self) -> bool {
        self.on
    }

    /// Everything the drum holds, J: the heads (with the stretch's potential), the air's
    /// spring and column, the port's plug, and the beater and its felt while it is in play.
    pub(crate) fn energy(&self) -> f64 {
        let vb = dot(&self.b.s, &self.b.q);
        let vr = dot(&self.r.s, &self.r.q) + self.ap * self.xp;
        let dv = vb - vr;
        let mut e = self.b.energy() + self.r.energy() + 0.5 * self.kair * dv * dv;
        if self.ap > 0.0 {
            e += 0.5 * self.mp * self.vp * self.vp;
        }
        for q in 0..self.wn.len() {
            let u = vb - self.sgn[q] * vr - self.xi[q];
            let m = 2.0 * self.kair / (self.wn[q] * self.wn[q]);
            e += self.kair * u * u + 0.5 * m * self.xiv[q] * self.xiv[q];
        }
        for c in &self.cross {
            let (ub, ur) = c.drive(&self.b.q, &self.r.q);
            for a in &c.along {
                let u = ub - a.sgn * ur - a.xi;
                e += 0.5 * a.kappa * u * u + 0.5 * a.kappa / a.w2 * a.xiv * a.xiv;
            }
        }
        e += self.wires.energy(&self.r.q);
        if self.on {
            e += 0.5 * self.beater.mass * self.vy * self.vy;
            // ... and what the felt holds while it is pressed: K x^(α+1) / (α+1)
            let x = self.x;
            if self.beater.skin > 0.0 {
                // (no closed form under a skin: the work the felt took, as it was taken)
                e += self.felt_work.max(0.0);
            } else if x > 0.0 {
                let al = self.beater.alpha;
                e += self.beater.k * math::powf(x, al + 1.0) / (al + 1.0)
                    + 0.5 * self.beater.k_lin * x * x;
            }
        }
        e
    }

    /// What feeds the field's glow: the heads' excess of tension, squared and summed,
    /// `Σ (T / T₀ − 1)²`. A stretched head scatters its low modes' energy into the dense
    /// upper ones; on a recorded kick the highs after the click follow the square of the
    /// tension's excess (read off the pitch's glide) through 350 ms and from the mid stroke
    /// to the hard one — the fourth power of the stroke.
    fn nl_power(&self) -> f64 {
        let mut p = 0.0;
        for h in [&self.b, &self.r] {
            let x = h.eh * h.stretch() / h.t0;
            p += x * x;
        }
        // ... to the power the recording asks (about 2: the highs grow 12–16 dB where the
        // tension's excess grows 3–4)
        if self.glow_pow == 1.0 || p <= 0.0 {
            p
        } else {
            math::powf(p, self.glow_pow)
        }
    }

    /// One integration step; returns the two microphones' samples (batter side, resonant
    /// side) at its end.
    #[inline]
    #[allow(clippy::needless_range_loop)] // one index over several of the head's rows
    fn advance(&mut self, dt: f64) -> (f64, f64) {
        let (n, nr, all) = (self.b.n, self.r.n, self.b.j.len());
        let h = 0.5 * dt;
        // the half kick and the drift, and in the same pass what the forces need of the new
        // state: each head's stretch, its volume and volume velocity, the face's speed
        let (mut eb, mut vb, mut vbd, mut pv) = (0.0, 0.0, 0.0, 0.0);
        {
            let b = &mut self.b;
            let ph = &self.ph;
            for i in 0..n {
                let v = b.v[i] + h * b.acc[i];
                let q = b.q[i] + dt * v;
                b.v[i] = v;
                b.q[i] = q;
                eb += b.k0[i] * q * q;
                vb += b.s[i] * q;
                vbd += b.s[i] * v;
                pv += ph[i] * v;
            }
        }
        let (mut er, mut vrq, mut vrh) = (0.0, 0.0, 0.0);
        {
            let r = &mut self.r;
            for i in 0..nr {
                let v = r.v[i] + h * r.acc[i];
                let q = r.q[i] + dt * v;
                r.v[i] = v;
                r.q[i] = q;
                er += r.k0[i] * q * q;
                vrq += r.s[i] * q;
                vrh += r.s[i] * v;
            }
        }
        self.vp += h * self.accp;
        self.xp += dt * self.vp;
        for q in 0..self.wn.len() {
            self.xiv[q] += h * self.xia[q];
            self.xi[q] += dt * self.xiv[q];
        }
        for c in &mut self.cross {
            for a in &mut c.along {
                a.xiv += h * a.xia;
                a.xi += dt * a.xiv;
            }
        }
        self.wires.drift(h, dt);
        if self.on {
            // the felt's compression follows the face's speed against the head's under it
            self.x += dt * (self.vy - pv);
        }
        // forces
        // (no head is let to stretch so far that its highest mode outruns the step: an
        // absurd stroke on an absurd head must stay a sound, never a number that is none)
        let stiffest = 1.0 / (dt * dt);
        let tb = (self.b.t0 + self.b.eh * (0.5 * eb / self.b.area)).min(stiffest / self.b.lam);
        let tr = (self.r.t0 + self.r.eh * (0.5 * er / self.r.area)).min(stiffest / self.r.lam);
        let vr = vrq + self.ap * self.xp;
        let pc = self.kair * (vb - vr);
        let (mut pb, mut pr) = (pc, pc);
        let vrd = vrh + self.ap * self.vp;
        // the air each head pushes takes from it
        pb += self.rad[0] * self.loss_scale * vbd;
        pr -= self.rad[1] * self.loss_scale * vrh;
        // ... and the drum as one source: the volume pushed out in all
        let net = self.rad_net * self.loss_scale * (vbd - vrh);
        pb += net;
        pr += net;
        // ... and the other pieces' sound on the heads' outer faces
        if self.press != (0.0, 0.0) {
            pb -= self.press.0;
            pr -= self.press.1;
        }
        for q in 0..self.wn.len() {
            // P_n = 2 κ (U_n − ξ_n), with a damper beside the spring (the loss is on the
            // pressure's own rate: the column moving with the heads far under its resonance
            // loses nothing); the column's air: m ξ̈ = P_n
            let pn = 2.0
                * self.kair
                * ((vb - self.sgn[q] * vr - self.xi[q])
                    + self.axial_loss / self.wn[q] * (vbd - self.sgn[q] * vrd - self.xiv[q]));
            let m = 2.0 * self.kair / (self.wn[q] * self.wn[q]);
            self.xia[q] = pn / m;
            pb += pn;
            pr += self.sgn[q] * pn;
        }
        if !self.cross.is_empty() || !self.wires.is_empty() {
            self.b.ext[..n].iter_mut().for_each(|x| *x = 0.0);
            self.r.ext.iter_mut().for_each(|x| *x = 0.0);
        }
        if !self.wires.is_empty() {
            let r = &mut self.r;
            self.wires.collide(&r.q, &r.v, &mut r.ext, h, dt);
        }
        if !self.cross.is_empty() {
            for c in &mut self.cross {
                // P = κ (U − ξ), a damper beside the spring as the column's; the air: ξ̈ = ω² (U − ξ) …
                let (ub, ur) = c.drive(&self.b.q, &self.r.q);
                let (ubd, urd) = c.drive(&self.b.v, &self.r.v);
                let (mut pb, mut pr) = (0.0, 0.0);
                for a in &mut c.along {
                    let u = ub - a.sgn * ur - a.xi;
                    let ud = ubd - a.sgn * urd - a.xiv;
                    let p = a.kappa * (u + self.axial_loss * a.lossw * ud);
                    a.xia = p * a.w2 / a.kappa;
                    pb += p;
                    pr += a.sgn * p;
                }
                for &(i, k) in &c.b {
                    self.b.ext[i as usize] -= k * pb;
                }
                for &(i, k) in &c.r {
                    self.r.ext[i as usize] += k * pr;
                }
            }
        }
        let mut f = 0.0;
        if self.on {
            let x = self.x;
            if x > 0.0 {
                let bt = &self.beater;
                // The disc under the face grows with the compression, and the modes' shapes
                // over it go with it without a step: between two tabulated discs, their
                // blend. (A disc that changed in steps put a click at every step: 40 dB of
                // highs through the whole contact that no felt makes.)
                let rc = ((bt.radius * x).sqrt() + bt.r_c0).min(bt.r_cmax);
                let span = (bt.r_cmax - bt.r_c0).max(1e-9);
                let pos = ((rc - bt.r_c0) / span).clamp(0.0, 1.0) * (DISCS - 1) as f64;
                let d = (pos as usize).min(DISCS - 2);
                let t = pos - d as f64;
                let row = self.land * DISCS + d;
                let (lo, hi) = (
                    &self.discs[row * all..(row + 1) * all],
                    &self.discs[(row + 1) * all..(row + 2) * all],
                );
                for i in 0..n {
                    self.ph[i] = lo[i] + t * (hi[i] - lo[i]);
                }
                let xd = self.vy - dot(&self.ph[..n], &self.b.v[..n]);
                // The contact's law, taken half a step ahead of itself. A stick's tip is
                // stiff and the head under it light: an explicit spring there stands at the
                // step's edge of stability (the tip chattered, twenty contacts a stroke and
                // 40 dB of highs no stroke has) and an explicit damper beyond it. So the
                // force is the law's at where this step leaves the felt, to first order:
                // `F = κ (1 + μ ẋ) / (1 + (½ κ′ dt² + κ μ dt) G)`, `G` what a unit force
                // does to the gap's acceleration (the beater's `1/m` and the head's under
                // the disc). One division, no iteration; for a felt on a kick the
                // correction is a part in a thousand.
                // (under the skin: the law's compression and its slope against the gap's)
                let (xe, slope) = if bt.skin > 0.0 {
                    let r = (x * x + bt.skin * bt.skin).sqrt();
                    (r - bt.skin, x / r)
                } else {
                    (x, 1.0)
                };
                let kap = bt.k * math::powf(xe, bt.alpha) + bt.k_lin * xe;
                let dkap = (bt.alpha * bt.k * math::powf(xe, bt.alpha - 1.0) + bt.k_lin) * slope;
                self.felt_work += 0.5 * (self.felt_last.1 + kap) * (x - self.felt_last.0);
                self.felt_last = (x, kap);
                let g =
                    1.0 / bt.mass + self.gdisc[row] + t * (self.gdisc[row + 1] - self.gdisc[row]);
                f = (kap * (1.0 + bt.mu * xd)
                    / (1.0 + (0.5 * dkap * dt * dt + kap * bt.mu * dt) * g))
                    .max(0.0);
            } else if self.vy < 0.0 {
                // it has left the head, going back
                self.on = false;
            }
            self.vy -= dt * f / self.beater.mass;
        }
        self.force = f;
        let ph = &self.ph;
        let (mut mb, mut mr) = (0.0, 0.0);
        let mut pushed = 0.0;
        let lb = 2.0 * self.loss_scale * (1.0 + self.loss_nl * (tb / self.b.t0 - 1.0));
        let lr = 2.0 * self.loss_scale * (1.0 + self.loss_nl * (tr / self.r.t0 - 1.0));
        for i in 0..n {
            let b = &mut self.b;
            b.acc[i] = (-tb * b.k0[i] * b.q[i] - b.s[i] * pb + ph[i] * f + b.ext[i]) * b.inv[i]
                - lb * b.sig[i] * b.v[i];
            b.v[i] += h * b.acc[i];
            mb += b.w[i] * b.acc[i];
            pushed -= b.s[i] * b.acc[i];
        }
        for i in 0..nr {
            let r = &mut self.r;
            r.acc[i] = (-tr * r.k0[i] * r.q[i] + r.s[i] * pr + r.ext[i]) * r.inv[i]
                - lr * r.sig[i] * r.v[i];
            r.v[i] += h * r.acc[i];
            mr += r.w[i] * r.acc[i];
            pushed += r.s[i] * r.acc[i];
        }
        self.accp = if self.ap > 0.0 {
            // (the plug's resistance taken at the half kick's end: a pin-hole vent's plug
            // weighs micrograms, and an explicit resistance on it ran away)
            (self.ap * pr - self.port_res * self.vp) / (self.mp + h * self.port_res)
        } else {
            0.0
        };
        self.vp += h * self.accp;
        for q in 0..self.wn.len() {
            self.xiv[q] += h * self.xia[q];
        }
        for c in &mut self.cross {
            for a in &mut c.along {
                a.xiv += h * a.xia;
            }
        }
        self.step = self.step.wrapping_add(1);
        // The batter-side microphone stands outside the drum: a head pushed in moves away
        // from it (a recorded stroke begins as a rarefaction there, a compression on the
        // resonant side).
        self.radiated = pushed + self.ap * self.accp;
        (-mb, mr + self.port_mix * self.accp * self.ap / self.r.area)
    }

    /// Render `back.len()` samples, **adding** the batter-side microphone to `back` and the
    /// resonant-side one to `front`. Returns whether the drum still sounds.
    #[cfg(test)]
    pub(crate) fn render(&mut self, back: &mut [f32], front: &mut [f32], gain: f32) -> bool {
        let n = back.len().min(front.len());
        self.render_with(n, |i, b, f| {
            back[i] += b as f32 * gain;
            front[i] += f as f32 * gain;
        })
    }

    /// [`Self::render_mix`] for a drum among others: `press[i]` the others' sound on its
    /// heads at each sample (Pa: the batter side whole, the resonant side `far` of it), and
    /// `pushed[i]` what it pushes out itself (written, not added).
    pub(crate) fn render_among(
        &mut self,
        out: &mut [f32],
        gb: f32,
        gr: f32,
        press: &[f32],
        far: f32,
        pushed: &mut [f32],
    ) -> bool {
        pushed.iter_mut().for_each(|x| *x = 0.0);
        if !self.active {
            return false;
        }
        let n = out.len().min(press.len()).min(pushed.len());
        let mut alive = true;
        for i in 0..n {
            self.hear(press[i] as f64, (far * press[i]) as f64);
            alive = self.render_with(1, |_, b, f| {
                out[i] += b as f32 * gb + f as f32 * gr;
            });
            pushed[i] = self.radiated as f32;
            if !alive {
                break;
            }
        }
        self.hear(0.0, 0.0);
        alive
    }

    /// Render `out.len()` samples, **adding** the two microphones as one signal: the
    /// batter side times `gb` plus the resonant side times `gr`.
    pub(crate) fn render_mix(&mut self, out: &mut [f32], gb: f32, gr: f32) -> bool {
        self.render_with(out.len(), |i, b, f| {
            out[i] += b as f32 * gb + f as f32 * gr;
        })
    }

    fn render_with(&mut self, n: usize, mut put: impl FnMut(usize, f64, f64)) -> bool {
        if !self.active {
            return false;
        }
        for i in 0..n {
            let mut out = (0.0, 0.0);
            self.force_sum = 0.0;
            // (decided at the sample's start: the beater leaving within it changes nothing)
            let os = if self.on { OS } else { OS_FREE };
            let dt = 1.0 / (self.sr * os as f64);
            for _ in 0..os {
                out = self.advance(dt);
                self.force_sum += self.force;
                self.wire_sum += self.wires.force;
            }
            self.samples = self.samples.wrapping_add(1);
            let f = self.force_sum / os as f64;
            self.force_peak = self.force_peak.max(f);
            self.power = self.nl_power();
            let fld = self.field.tick(f, self.power);
            self.wire = self.wire_sum / os as f64;
            self.wire_sum = 0.0;
            let wf = if self.wires.is_empty() {
                (0.0, 0.0)
            } else {
                self.wfield.tick(self.wire, 0.0)
            };
            put(i, out.0 + fld.0 + wf.0, out.1 + fld.1 + wf.1);
            // Silence: 140 dB under the hardest stroke it holds (looked at every 64 samples,
            // counted from the drum's own steps: any chunking the same).
            if self.samples.is_multiple_of(64) && !self.on {
                self.let_go();
            }
            if self.samples.is_multiple_of(64)
                && !self.on
                && self.energy() < 1e-14 * self.peak
                && self.field.quiet(1e-14 * self.force_peak * self.force_peak)
                && self
                    .wfield
                    .quiet((1e-14 * self.force_peak * self.force_peak).max(1e-20))
            {
                self.reset();
                return false;
            }
        }
        true
    }

    /// The modes at each head's upper end that have died are set to rest and left out.
    fn let_go(&mut self) {
        let floor = LET_GO * self.peak;
        for h in [&mut self.b, &mut self.r] {
            while h.n > h.keep.max(1) {
                let i = h.n - 1;
                if h.mass[i] * h.v[i] * h.v[i] + h.t0 * h.k0[i] * h.q[i] * h.q[i] > floor {
                    break;
                }
                (h.q[i], h.v[i], h.acc[i]) = (0.0, 0.0, 0.0);
                h.n = i;
            }
        }
    }

    /// At rest.
    pub(crate) fn reset(&mut self) {
        self.b.n = self.b.j.len();
        self.r.n = self.r.j.len();
        (self.b.keep, self.r.keep) = (0, 0);
        (self.radiated, self.press) = (0.0, (0.0, 0.0));
        self.samples = 0;
        for h in [&mut self.b, &mut self.r] {
            h.q.iter_mut().for_each(|x| *x = 0.0);
            h.v.iter_mut().for_each(|x| *x = 0.0);
            h.acc.iter_mut().for_each(|x| *x = 0.0);
        }
        self.xi.iter_mut().for_each(|x| *x = 0.0);
        self.xiv.iter_mut().for_each(|x| *x = 0.0);
        self.xia.iter_mut().for_each(|x| *x = 0.0);
        for c in &mut self.cross {
            for a in &mut c.along {
                (a.xi, a.xiv, a.xia) = (0.0, 0.0, 0.0);
            }
        }
        (self.xp, self.vp, self.accp) = (0.0, 0.0, 0.0);
        self.on = false;
        self.active = false;
        self.force = 0.0;
        self.force_peak = 0.0;
        self.field.reset();
        self.wfield.reset();
        self.wires.reset();
        (self.wire, self.wire_sum) = (0.0, 0.0);
        self.peak = 0.0;
        self.step = 0;
    }
}
