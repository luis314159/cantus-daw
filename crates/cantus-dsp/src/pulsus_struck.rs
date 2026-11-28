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

#[cfg(test)]
#[path = "pulsus_struck_tests.rs"]
mod tests;

/// Air: density (kg/m³) and the speed of sound (m/s).
pub(crate) const RHO0: f64 = 1.2;
pub(crate) const C0: f64 = 343.0;
/// Integration steps per output sample.
pub(crate) const OS: u32 = 4;
/// Contact-disc radii the shapes are tabulated at.
const DISCS: usize = 24;
/// Steps between two looks at the disc's radius.
const DISC_EVERY: u32 = 16;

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
}

/// What strikes the batter head.
#[derive(Clone, Debug)]
pub(crate) struct BeaterSpec {
    pub mass: f64,
    /// `F = k x^alpha (1 + mu ẋ)`.
    pub k: f64,
    pub alpha: f64,
    pub mu: f64,
    /// The face's curvature radius (the disc grows as `√(R x)`), the disc's least and
    /// greatest radius, m.
    pub radius: f64,
    pub r_c0: f64,
    pub r_cmax: f64,
    /// Where it lands, m from the centre.
    pub r_s: f64,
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
    /// Loss `σ` (1/s) against frequency (Hz), interpolated on log frequency.
    pub loss_hz: Vec<f64>,
    pub loss_sigma: Vec<f64>,
    /// How much a head's losses grow with its stretch: `σ (1 + loss_nl (T / T₀ − 1))` — what
    /// a stretched head hands to its higher modes and to the air faster than a linear one
    /// (a recorded hard stroke falls about 2.5 times as fast as a soft one at first).
    pub loss_nl: f64,
    pub beater: BeaterSpec,
    /// The contact field (the click and the dense field the force feeds); empty: none.
    pub field: field::FieldSpec,
}

/// A head's modes and their state.
#[derive(Clone, Debug)]
pub(crate) struct Head {
    pub j: Vec<f64>,
    pub m: Vec<u8>,
    pub mass: Vec<f64>,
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
}

fn interp_loss(spec: &DrumSpec, hz: f64) -> f64 {
    let (xs, ys) = (&spec.loss_hz, &spec.loss_sigma);
    if xs.is_empty() || ys.len() != xs.len() {
        return 0.0;
    }
    if hz <= xs[0] {
        return ys[0];
    }
    for i in 1..xs.len() {
        if hz <= xs[i] {
            let t = math::ln(hz / xs[i - 1]) / math::ln(xs[i] / xs[i - 1]);
            return ys[i - 1] + t * (ys[i] - ys[i - 1]);
        }
    }
    ys[ys.len() - 1]
}

impl Head {
    fn new(spec: &DrumSpec, h: &HeadSpec) -> Head {
        let a = spec.a;
        let area = std::f64::consts::PI * a * a;
        let mut modes: Vec<(f64, u8)> = Vec::new();
        for m in 0..=h.mmax {
            for z in bessel::zeros(m, h.jmax) {
                modes.push((z, m as u8));
            }
        }
        modes.sort_by(|x, y| x.0.total_cmp(&y.0));
        let n = modes.len();
        let mut head = Head {
            j: Vec::with_capacity(n),
            m: Vec::with_capacity(n),
            mass: Vec::with_capacity(n),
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
        };
        let mut jv = Vec::new();
        for (j, m) in modes {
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
            let near = bessel::bessel_j(m_us, j * h.r_mic / a) * math::exp(-j * h.d_mic / a);
            head.j.push(j);
            head.m.push(m);
            head.mass.push(mass);
            head.k0.push(k0);
            head.s.push(area * vol);
            head.w.push((1.0 - h.mic_near) * vol + h.mic_near * near);
            head.sig.push(h.loss * interp_loss(spec, f0));
            head.f0.push(f0);
        }
        head
    }

    /// The head's relative stretch `ΔA / A₀`: half its mean squared slope.
    #[inline]
    pub(crate) fn stretch(&self) -> f64 {
        let mut e = 0.0;
        for (k, q) in self.k0.iter().zip(&self.q) {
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
    loss_nl: f64,
    /// The heads' tensions as built (batter, resonant) and the losses' scale: the piece's
    /// tuning and ring ([`Drum::voice`]).
    t_base: [f64; 2],
    loss_scale: f64,
    /// The beater: on the head or gone, its place (into the head positive) and speed.
    beater: BeaterSpec,
    on: bool,
    y: f64,
    vy: f64,
    /// The batter modes' shapes over the contact disc, `DISCS` radii, mode-major rows.
    discs: Vec<f64>,
    disc: usize,
    step: u32,
    pub force: f64,
    /// The contact field, and the force's sum over the output sample's steps.
    field: field::Field,
    force_sum: f64,
    force_peak: f64,
    strokes: u32,
    active: bool,
    /// The energy of the hardest stroke since it last rested, J.
    peak: f64,
}

impl Drum {
    /// Builds the drum (allocates; never on the audio thread).
    pub(crate) fn new(spec: &DrumSpec, sr: f32) -> Drum {
        let b = Head::new(spec, &spec.batter);
        let r = Head::new(spec, &spec.resonant);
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
        let n = b.j.len();
        let bt = &spec.beater;
        let mut discs = vec![0.0; DISCS * n];
        for d in 0..DISCS {
            let rc = bt.r_c0 + (bt.r_cmax - bt.r_c0) * d as f64 / (DISCS - 1) as f64;
            for i in 0..n {
                let k = b.j[i] / spec.a;
                let x = (k * rc).max(1e-9);
                // the shape at the disc's centre times the disc's low-pass 2 J₁(k r) / (k r)
                discs[d * n + i] =
                    bessel::bessel_j(b.m[i] as usize, k * bt.r_s) * 2.0 * bessel::bessel_j(1, x)
                        / x;
            }
        }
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
            loss_nl: spec.loss_nl,
            t_base: [spec.batter.tension, spec.resonant.tension],
            loss_scale: 1.0,
            beater: spec.beater.clone(),
            on: false,
            y: 0.0,
            vy: 0.0,
            discs,
            disc: 0,
            step: 0,
            force: 0.0,
            field: field::Field::new(&spec.field, sr as f64),
            force_sum: 0.0,
            force_peak: 0.0,
            strokes: 0,
            active: false,
            peak: 0.0,
        }
    }

    /// The beater sets off towards the head at `v0` m/s from where the head is now (a head
    /// still moving is met as it is). Allocation-free.
    pub(crate) fn strike(&mut self, v0: f64) {
        let n = self.b.j.len();
        self.disc = 0;
        self.y = dot(&self.discs[..n], &self.b.q);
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
        if self.on {
            e += 0.5 * self.beater.mass * self.vy * self.vy;
            // ... and what the felt holds while it is pressed: K x^(α+1) / (α+1)
            let n = self.b.j.len();
            let x = self.y - dot(&self.discs[self.disc * n..(self.disc + 1) * n], &self.b.q);
            if x > 0.0 {
                let al = self.beater.alpha;
                e += self.beater.k * math::powf(x, al + 1.0) / (al + 1.0);
            }
        }
        e
    }

    /// One integration step; returns the two microphones' samples (batter side, resonant
    /// side) at its end.
    #[inline]
    #[allow(clippy::needless_range_loop)] // one index over several of the head's rows
    fn advance(&mut self, dt: f64) -> (f64, f64) {
        let n = self.b.j.len();
        let h = 0.5 * dt;
        for i in 0..n {
            self.b.v[i] += h * self.b.acc[i];
            self.b.q[i] += dt * self.b.v[i];
        }
        for i in 0..self.r.q.len() {
            self.r.v[i] += h * self.r.acc[i];
            self.r.q[i] += dt * self.r.v[i];
        }
        self.vp += h * self.accp;
        self.xp += dt * self.vp;
        for q in 0..self.wn.len() {
            self.xiv[q] += h * self.xia[q];
            self.xi[q] += dt * self.xiv[q];
        }
        if self.on {
            self.y += dt * self.vy;
        }
        // forces
        let tb = self.b.t0 + self.b.eh * self.b.stretch();
        let tr = self.r.t0 + self.r.eh * self.r.stretch();
        let vb = dot(&self.b.s, &self.b.q);
        let vr = dot(&self.r.s, &self.r.q) + self.ap * self.xp;
        let pc = self.kair * (vb - vr);
        let (mut pb, mut pr) = (pc, pc);
        let vbd = dot(&self.b.s, &self.b.v);
        let vrd = dot(&self.r.s, &self.r.v) + self.ap * self.vp;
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
        let mut f = 0.0;
        let ph = &self.discs[self.disc * n..(self.disc + 1) * n];
        if self.on {
            let x = self.y - dot(ph, &self.b.q);
            if x > 0.0 {
                let bt = &self.beater;
                if self.step.is_multiple_of(DISC_EVERY) {
                    let rc = ((bt.radius * x).sqrt() + bt.r_c0).min(bt.r_cmax);
                    let span = (bt.r_cmax - bt.r_c0).max(1e-9);
                    let d = (((rc - bt.r_c0) / span * (DISCS - 1) as f64 + 0.5) as usize)
                        .min(DISCS - 1);
                    if d != self.disc {
                        // The head's mean place under the new disc is another: the face
                        // re-seats on it with the felt pressed as it was, so the change of
                        // disc neither stores nor frees energy.
                        self.disc = d;
                        self.y = x + dot(&self.discs[d * n..(d + 1) * n], &self.b.q);
                    }
                }
                let ph = &self.discs[self.disc * n..(self.disc + 1) * n];
                let xd = self.vy - dot(ph, &self.b.v);
                f = (bt.k * math::powf(x, bt.alpha) * (1.0 + bt.mu * xd)).max(0.0);
            } else if self.vy < 0.0 {
                // it has left the head, going back
                self.on = false;
            }
            self.vy -= dt * f / self.beater.mass;
        }
        self.force = f;
        let ph = &self.discs[self.disc * n..(self.disc + 1) * n];
        let (mut mb, mut mr) = (0.0, 0.0);
        let lb = 2.0 * self.loss_scale * (1.0 + self.loss_nl * (tb / self.b.t0 - 1.0));
        let lr = 2.0 * self.loss_scale * (1.0 + self.loss_nl * (tr / self.r.t0 - 1.0));
        for i in 0..n {
            let b = &mut self.b;
            b.acc[i] = (-tb * b.k0[i] * b.q[i] - b.s[i] * pb + ph[i] * f) / b.mass[i]
                - lb * b.sig[i] * b.v[i];
            b.v[i] += h * b.acc[i];
            mb += b.w[i] * b.acc[i];
        }
        for i in 0..self.r.q.len() {
            let r = &mut self.r;
            r.acc[i] = (-tr * r.k0[i] * r.q[i] + r.s[i] * pr) / r.mass[i] - lr * r.sig[i] * r.v[i];
            r.v[i] += h * r.acc[i];
            mr += r.w[i] * r.acc[i];
        }
        self.accp = if self.ap > 0.0 {
            (self.ap * pr - self.port_res * self.vp) / self.mp
        } else {
            0.0
        };
        self.vp += h * self.accp;
        for q in 0..self.wn.len() {
            self.xiv[q] += h * self.xia[q];
        }
        self.step = self.step.wrapping_add(1);
        // The batter-side microphone stands outside the drum: a head pushed in moves away
        // from it (a recorded stroke begins as a rarefaction there, a compression on the
        // resonant side).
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
        let dt = 1.0 / (self.sr * OS as f64);
        for i in 0..n {
            let mut out = (0.0, 0.0);
            self.force_sum = 0.0;
            for _ in 0..OS {
                out = self.advance(dt);
                self.force_sum += self.force;
            }
            let f = self.force_sum / OS as f64;
            self.force_peak = self.force_peak.max(f);
            let fld = self.field.tick(f);
            put(i, out.0 + fld.0, out.1 + fld.1);
            // Silence: 140 dB under the hardest stroke it holds (looked at every 64 samples,
            // counted from the drum's own steps: any chunking the same).
            if self.step.is_multiple_of(64 * OS)
                && !self.on
                && self.energy() < 1e-14 * self.peak
                && self.field.quiet(1e-14 * self.force_peak * self.force_peak)
            {
                self.reset();
                return false;
            }
        }
        true
    }

    /// At rest.
    pub(crate) fn reset(&mut self) {
        for h in [&mut self.b, &mut self.r] {
            h.q.iter_mut().for_each(|x| *x = 0.0);
            h.v.iter_mut().for_each(|x| *x = 0.0);
            h.acc.iter_mut().for_each(|x| *x = 0.0);
        }
        self.xi.iter_mut().for_each(|x| *x = 0.0);
        self.xiv.iter_mut().for_each(|x| *x = 0.0);
        self.xia.iter_mut().for_each(|x| *x = 0.0);
        (self.xp, self.vp, self.accp) = (0.0, 0.0, 0.0);
        self.on = false;
        self.active = false;
        self.force = 0.0;
        self.force_peak = 0.0;
        self.field.reset();
        self.peak = 0.0;
        self.step = 0;
    }
}
