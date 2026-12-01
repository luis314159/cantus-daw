//! Model 7's **snare wires**: coiled steel strands stretched across the snare-side head,
//! lying on it. They are what makes a snare a snare, and they are a collision: the head
//! throws them off and they fall back on it, again and again, for as long as the head moves
//! more than their press lets it. Nothing here is a noise generator — the buzz is the wires'
//! own impacts; it stops when the head has calmed, sooner when they are pressed harder, and a
//! soft stroke is nearly all wires because the head's own tone is so little.
//!
//! The strands are lumped into contact points along their line (a diameter of the head).
//! Each point is a mass on a weak spring (the strand's tension), pressed against the head by
//! `press` (how far it would sink into the head's place if the head were not there), meeting
//! the head through a one-sided spring with loss. Everything is written about the pressed
//! rest: at rest no force acts and nothing moves. While a point touches, it loads the head
//! (the wires damp the snare-side head: no "boing"); when the head outruns it, it flies.
//!
//! The contact is taken half a step ahead of itself as the stick's is (one division, no
//! iteration): a light wire on a light head is as stiff a pair as a drum has.

use super::bessel;
use super::{DrumSpec, Head};

/// The wires.
#[derive(Clone, Debug, Default)]
pub(crate) struct WireSpec {
    /// Contact points along the wires' line (0: no wires), and the line's half-length as a
    /// share of the head's radius.
    pub count: usize,
    pub span: f64,
    /// A point's mass (kg), its spring to rest (N/m), its loss (a share of critical).
    pub mass: f64,
    pub k: f64,
    pub loss: f64,
    /// How far the wires are pressed into the head's place (m): the strainer. Negative: lifted
    /// off (the snare "off").
    pub press: f64,
    /// The contact: stiffness (N/m) and loss (s/m).
    pub k_c: f64,
    pub mu_c: f64,
    /// How unlike the points are (0–1: their masses and presses spread by this share).
    pub spread: f64,
    /// The head's modes the wires feel (`j` under this).
    pub jmax: f64,
}

#[derive(Clone, Debug)]
struct Point {
    /// The head's modes' shapes at the point (the first `nw` modes).
    phi: Vec<f64>,
    /// What a unit force at the point does to the gap's acceleration.
    g: f64,
    m: f64,
    k: f64,
    c: f64,
    /// The force at rest and the contact's compression at rest.
    f_eq: f64,
    gap_eq: f64,
    y: f64,
    v: f64,
    a: f64,
}

/// The wires on a head, sounding.
#[derive(Clone, Debug, Default)]
pub(crate) struct Wires {
    pts: Vec<Point>,
    nw: usize,
    k_c: f64,
    mu_c: f64,
    /// What the wires' impacts add up to this step, N (about the press at rest).
    pub force: f64,
}

/// A number in −1..1 from an index (the points' spread: the same on every machine).
fn hash(i: usize, salt: u32) -> f64 {
    let mut x = (i as u32).wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    x as f64 / 2_147_483_648.0 - 1.0
}

impl Wires {
    /// The wires on `head` (the snare-side head). Allocates.
    pub(crate) fn new(spec: &DrumSpec, w: &WireSpec, head: &Head) -> Wires {
        if w.count == 0 || w.mass <= 0.0 || w.k_c <= 0.0 {
            return Wires::default();
        }
        // the modes they feel: a prefix of the head's (sorted by j; the mixed ones first)
        let nw = head.pure.iter().take_while(|p| p.0 < w.jmax).count().max(1);
        let n = head.pure.len();
        let mut pts = Vec::with_capacity(w.count);
        for k in 0..w.count {
            // along the line, −span..span of the radius, never on the centre's node line alone
            let u = if w.count == 1 {
                0.3
            } else {
                -1.0 + 2.0 * (k as f64 + 0.5) / w.count as f64
            };
            let r = u * w.span.clamp(0.05, 0.98);
            // each pure mode's shape at (|r|, θ = 0 or π): the sine twins have a node there
            let mut shape = vec![0.0; n];
            for (i, &(j, m, sine)) in head.pure.iter().enumerate() {
                if sine || j >= w.jmax {
                    continue;
                }
                let v = bessel::bessel_j(m as usize, j * r.abs());
                shape[i] = if r < 0.0 && m % 2 == 1 { -v } else { v };
            }
            let phi: Vec<f64> = head.through_mix(&shape)[..nw].to_vec();
            let g_head: f64 = (0..nw).map(|i| phi[i] * phi[i] / head.mass[i]).sum();
            let m = w.mass * (1.0 + w.spread * hash(k, 1)).max(0.2);
            let press = w.press * (1.0 + w.spread * hash(k, 2));
            let f_eq = (w.k * press).max(0.0);
            pts.push(Point {
                phi,
                g: 1.0 / m + g_head,
                m,
                k: w.k,
                c: 2.0 * w.loss * (w.k * m).sqrt(),
                f_eq,
                // lifted off: the gap at rest is the lift itself (negative)
                gap_eq: if press >= 0.0 { f_eq / w.k_c } else { press },
                y: 0.0,
                v: 0.0,
                a: 0.0,
            });
        }
        let _ = spec;
        Wires {
            pts,
            nw,
            k_c: w.k_c,
            mu_c: w.mu_c,
            force: 0.0,
        }
    }

    pub(crate) fn is_empty(&self) -> bool {
        self.pts.is_empty()
    }

    /// The half kick and the drift.
    #[inline]
    pub(crate) fn drift(&mut self, h: f64, dt: f64) {
        for p in &mut self.pts {
            p.v += h * p.a;
            p.y += dt * p.v;
        }
    }

    /// The contacts: what each point does to the head (`ext`, added) and the head to it, and
    /// the second half kick.
    #[allow(clippy::needless_range_loop)] // one index over the head's rows and the point's
    #[inline]
    pub(crate) fn collide(&mut self, q: &[f64], v: &[f64], ext: &mut [f64], h: f64, dt: f64) {
        let nw = self.nw.min(q.len());
        let mut sum = 0.0;
        for p in &mut self.pts {
            let (mut u, mut ud) = (0.0, 0.0);
            for i in 0..nw {
                u += p.phi[i] * q[i];
                ud += p.phi[i] * v[i];
            }
            let gap = u - p.y + p.gap_eq;
            let df = if gap > 0.0 {
                let more = self.k_c * (gap - p.gap_eq);
                let stiff =
                    1.0 + (0.5 * self.k_c * dt * dt + self.k_c * gap * self.mu_c * dt) * p.g;
                (p.f_eq + more * (1.0 + self.mu_c * (ud - p.v)) / stiff).max(0.0) - p.f_eq
            } else {
                -p.f_eq
            };
            for i in 0..nw {
                ext[i] -= df * p.phi[i];
            }
            p.a = (-p.k * p.y - p.c * p.v + df) / p.m;
            p.v += h * p.a;
            sum += df;
        }
        self.force = sum;
    }

    /// What the wires hold, J (nothing at rest), the head's modes at `q`.
    #[allow(clippy::needless_range_loop)] // one index over the head's rows and the point's
    pub(crate) fn energy(&self, q: &[f64]) -> f64 {
        let nw = self.nw.min(q.len());
        let mut e = 0.0;
        for p in &self.pts {
            let u: f64 = (0..nw).map(|i| p.phi[i] * q[i]).sum();
            let gap = u - p.y + p.gap_eq;
            let touch = if gap > 0.0 {
                0.5 * self.k_c * gap * gap
            } else {
                0.0
            };
            let rest = if p.gap_eq > 0.0 {
                0.5 * self.k_c * p.gap_eq * p.gap_eq
            } else {
                0.0
            };
            e += 0.5 * p.m * p.v * p.v + 0.5 * p.k * p.y * p.y + touch - p.f_eq * (u - p.y) - rest;
        }
        e
    }

    pub(crate) fn reset(&mut self) {
        for p in &mut self.pts {
            (p.y, p.v, p.a) = (0.0, 0.0, 0.0);
        }
        self.force = 0.0;
    }
}
