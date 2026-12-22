//! The reed on the modal bore (the reference's `loop` and `biquads`), in `f64`, and the
//! decimation by 2 (`resample_poly`'s own filter, made causal).
//!
//! Kergomard's dimensionless reed: pressures re the closing pressure, the flow re it over the
//! bore's characteristic impedance; gamma the mouth pressure, zeta the embouchure. A one-mass
//! reed under its resonance, driven by the past pressure and stopped on the lay (x = −1);
//! Bernoulli's flow through the opening; each mode a bilinear biquad prewarped at its own
//! frequency, so the pressure is p = V u + W with W from the past, and u is solved in closed
//! form from the quadratic, taking the root that avoids cancellation on both signs of g − W
//! (Guillemain, Kergomard & Voinier 2005). Since v45 the reed is the note's own (its resonance,
//! damping and equivalent volume under the lip's load there) and its motion displaces a flow of
//! its own, −τ dx/dt, which stops when the reed stops on the lay. The poles of a Q-30 mode at 100 Hz sit 3e-3 from the
//! unit circle at 96 kHz, so everything here is `f64` (plan §2).

use super::data;
use crate::math;

/// The most modes a note has (the tenor's lowest: 35).
pub const MAX_MODES: usize = 40;

/// The reed and the bore's modes for one note.
#[derive(Clone, Debug)]
pub struct Reed {
    n: usize,
    sr: f64,
    w: [f64; MAX_MODES],
    q: [f64; MAX_MODES],
    c: [f64; MAX_MODES],
    d: f64,
    b0: [f64; MAX_MODES],
    a1: [f64; MAX_MODES],
    a2: [f64; MAX_MODES],
    /// Σ b0 + d, and Σ b2 (= −Σ b0).
    v: f64,
    sb2: f64,
    p1: [f64; MAX_MODES],
    p2: [f64; MAX_MODES],
    /// Each mode's past (a1·p1 + a2·p2), kept from the sample's first pass for its second.
    past: [f64; MAX_MODES],
    /// The next sample's pasts already summed (four lanes), made by this sample's second pass
    /// while its values are at hand: the same products in the same order, so the same bits.
    /// False after anything that moves the coefficients or the states (load, detune, clear).
    ahead: bool,
    ahead_lane: [f64; 4],
    u1: f64,
    u2: f64,
    x1: f64,
    x2: f64,
    pp: f64,
    c1: f64,
    c2: f64,
    den: f64,
    /// The reed's own flow: its equivalent volume over the mouthpiece's section and the speed
    /// of sound (s); 0 leaves Bernoulli's flow alone.
    tau: f64,
}

impl Reed {
    /// A silent reed at loop rate `sr`, with the reference's default resonance and damping
    /// until a note loads its own.
    pub fn new(sr: f64) -> Reed {
        let (c1, c2) = reed_coef(sr, data::WR_HZ, data::QR);
        Reed {
            n: 0,
            sr,
            w: [0.0; MAX_MODES],
            q: [1.0; MAX_MODES],
            c: [0.0; MAX_MODES],
            d: 0.0,
            b0: [0.0; MAX_MODES],
            a1: [0.0; MAX_MODES],
            a2: [0.0; MAX_MODES],
            v: 0.0,
            sb2: 0.0,
            p1: [0.0; MAX_MODES],
            p2: [0.0; MAX_MODES],
            past: [0.0; MAX_MODES],
            ahead: false,
            ahead_lane: [0.0; 4],
            u1: 0.0,
            u2: 0.0,
            x1: 0.0,
            x2: 0.0,
            pp: 0.0,
            c1,
            c2,
            den: c1 + c2,
            tau: 0.0,
        }
    }

    /// The note's own reed (v45): its resonance (Hz) and damping (q_r), and the flow its motion
    /// displaces (`tau`, s).
    pub fn set_reed(&mut self, wr_hz: f64, qr: f64, tau: f64) {
        let (c1, c2) = reed_coef(self.sr, wr_hz, qr);
        self.c1 = c1;
        self.c2 = c2;
        self.den = c1 + c2;
        self.tau = tau;
    }

    /// The modes of a note (`w` already voiced and scaled), the state cleared, the biquads at
    /// no detune.
    pub fn load(&mut self, w: &[f64], q: &[f64], c: &[f64], d: f64) {
        let n = w.len().min(MAX_MODES);
        self.n = n;
        self.w[..n].copy_from_slice(&w[..n]);
        self.q[..n].copy_from_slice(&q[..n]);
        self.c[..n].copy_from_slice(&c[..n]);
        // the modes past `n` silent: `step` runs in fours, over them too
        self.w[n..].fill(0.0);
        self.q[n..].fill(1.0);
        self.c[n..].fill(0.0);
        self.b0[n..].fill(0.0);
        self.a1[n..].fill(0.0);
        self.a2[n..].fill(0.0);
        self.d = d;
        self.clear();
        self.detune(1.0);
    }

    /// Silence: every state to zero (the modes stay).
    pub fn clear(&mut self) {
        self.p1 = [0.0; MAX_MODES];
        self.p2 = [0.0; MAX_MODES];
        self.ahead = false;
        self.u1 = 0.0;
        self.u2 = 0.0;
        self.x1 = 0.0;
        self.x2 = 0.0;
        self.pp = 0.0;
    }

    pub fn modes(&self) -> usize {
        self.n
    }

    /// The biquads for the modes' frequencies times `ratio` (the reference's `biquads(w *
    /// detune, ...)`): one tan per mode.
    pub fn detune(&mut self, ratio: f64) {
        let t = 1.0 / self.sr;
        let mut sb0 = 0.0;
        let mut sb2 = 0.0;
        for j in 0..self.n {
            let w = self.w[j] * ratio;
            let k = w / math::tan(w * t / 2.0);
            let bw = w / self.q[j];
            let a0 = k * k + bw * k + w * w;
            let b0 = self.c[j] * k / a0;
            self.b0[j] = b0;
            self.a1[j] = (2.0 * w * w - 2.0 * k * k) / a0;
            self.a2[j] = (k * k - bw * k + w * w) / a0;
            sb0 += b0;
            sb2 += -self.c[j] * k / a0;
        }
        self.v = sb0 + self.d;
        self.sb2 = sb2;
        self.ahead = false;
    }

    /// One loop sample: the mouth pressure `g`, the tongue's push on the reed (v18: in the
    /// reed's forcing only, not in the flow; 0 adds nothing), the embouchure `zeta`, the
    /// relative flow noise and the share of the opening the tongue leaves. Returns the
    /// mouthpiece pressure.
    #[inline]
    #[allow(clippy::needless_range_loop)] // the lanes, indexed alike in several arrays
    pub fn step(&mut self, g: f64, push: f64, zeta: f64, noise: f64, tongue: f64) -> f64 {
        let c1 = self.c1;
        let c2 = self.c2;
        let gf = g + push;
        let mut x = ((self.pp - gf) - self.x1 * (1.0 - 2.0 * c1) - self.x2 * (c1 - c2)) / self.den;
        let x_prev = self.x1;
        if x < -1.0 {
            x = -1.0;
            self.x1 = -1.0; // it stops on the lay
        }
        // In fours (MAX_MODES is a multiple of 4; the modes past `n` are silent), four sums
        // side by side: the loop is a chain of additions, and one sum waits on each.
        let n4 = (self.n + 3) & !3;
        if !self.ahead {
            let mut lane = [0.0f64; 4];
            let (a1, a2) = (&self.a1[..n4], &self.a2[..n4]);
            let (p1, p2) = (&self.p1[..n4], &self.p2[..n4]);
            let past = &mut self.past[..n4];
            // in exact fours, so the lanes carry no bounds checks
            let quads = a1.chunks_exact(4).zip(a2.chunks_exact(4));
            let quads = quads.zip(p1.chunks_exact(4).zip(p2.chunks_exact(4)));
            for (((a1, a2), (p1, p2)), past) in quads.zip(past.chunks_exact_mut(4)) {
                for l in 0..4 {
                    let v = a1[l] * p1[l] + a2[l] * p2[l];
                    past[l] = v;
                    lane[l] += v;
                }
            }
            self.ahead_lane = lane;
        }
        let lane = self.ahead_lane;
        let mut w_past = self.sb2 * self.u2 - ((lane[0] + lane[1]) + (lane[2] + lane[3]));
        // the flow the reed's own motion displaces: none while the tongue holds it shut (a new
        // note's tongue-stop takes the opening share to exactly 0; the reference's tongue leaks)
        let flows = self.tau != 0.0 && tongue != 0.0;
        let ur = if flows {
            -self.tau * self.sr * (x - x_prev)
        } else {
            0.0
        };
        if flows {
            w_past += self.v * ur;
        }
        let y = 1.0 + x;
        let a = zeta * (if y > 0.0 { y } else { 0.0 }) * tongue * (1.0 + noise);
        let u = if a <= 0.0 {
            0.0
        } else {
            let a2v = a * a * self.v;
            let dg = g - w_past;
            if dg >= 0.0 {
                0.5 * (-a2v + (a2v * a2v + 4.0 * a * a * dg).sqrt())
            } else {
                0.5 * (a2v - (a2v * a2v - 4.0 * a * a * dg).sqrt())
            }
        };
        let u = if flows { u + ur } else { u };
        let du = u - self.u2;
        let mut lane = [0.0f64; 4];
        let mut next = [0.0f64; 4];
        {
            let (a1, a2, b0) = (&self.a1[..n4], &self.a2[..n4], &self.b0[..n4]);
            let past = &mut self.past[..n4];
            let (p1, p2) = (&mut self.p1[..n4], &mut self.p2[..n4]);
            let coef = b0
                .chunks_exact(4)
                .zip(a1.chunks_exact(4).zip(a2.chunks_exact(4)));
            let state = past.chunks_exact_mut(4);
            let state = state.zip(p1.chunks_exact_mut(4).zip(p2.chunks_exact_mut(4)));
            for ((b0, (a1, a2)), (past, (p1, p2))) in coef.zip(state) {
                for l in 0..4 {
                    let pn = b0[l] * du - past[l];
                    let old = p1[l];
                    p2[l] = old;
                    p1[l] = pn;
                    lane[l] += pn;
                    // the next sample's first pass, done here
                    let v = a1[l] * pn + a2[l] * old;
                    past[l] = v;
                    next[l] += v;
                }
            }
        }
        self.ahead_lane = next;
        self.ahead = true;
        let p = (lane[0] + lane[1]) + (lane[2] + lane[3]);
        let p = p + self.d * u;
        self.u2 = self.u1;
        self.u1 = u;
        self.x2 = self.x1;
        self.x1 = x;
        self.pp = p;
        p
    }

    /// Whether everything in the loop has died away to below `floor`.
    pub fn quiet(&self, floor: f64) -> bool {
        self.pp.abs() < floor
            && self.p1[..self.n].iter().all(|v| v.abs() < floor)
            && self.p2[..self.n].iter().all(|v| v.abs() < floor)
    }
}

/// The reed's two coefficients (1 / (w_r T)^2 and q_r / (2 w_r T)) at loop rate `sr`.
fn reed_coef(sr: f64, wr_hz: f64, qr: f64) -> (f64, f64) {
    let wr = 2.0 * std::f64::consts::PI * wr_hz;
    let t = 1.0 / sr;
    (1.0 / (wr * wr * t * t), qr / (2.0 * wr * t))
}

/// The decimation by 2: scipy's `resample_poly(x, 1, 2)` filter ([`data::DECIM`]), causal —
/// output k is the reference's sample k − [`super::LATENCY`].
#[derive(Clone, Debug)]
pub struct Decimator {
    ring: [f64; 64],
    at: usize,
}

impl Default for Decimator {
    fn default() -> Self {
        Decimator {
            ring: [0.0; 64],
            at: 0,
        }
    }
}

impl Decimator {
    /// Two loop samples in, one output sample out.
    #[inline]
    pub fn push2(&mut self, a: f64, b: f64) -> f64 {
        self.ring[self.at & 63] = a;
        self.ring[(self.at + 1) & 63] = b;
        self.at = (self.at + 2) & 63;
        // the newest sample (b) is x[2k + 1]; the filter's centre lands on x[2k - 20], so
        // y = sum h[i] x[2k - i] with x[2k] = a
        let newest_even = (self.at + 64 - 2) & 63;
        let x = |i: usize| self.ring[(newest_even + 64 - i) & 63];
        // A half-band: the taps at even distances from the centre are zero (the table holds
        // them as rounding, 1e-17 and under), and the rest symmetric, so each pair of inputs
        // shares one product: 10 and the centre instead of 41.
        const C: usize = (data::DECIM.len() - 1) / 2;
        let mut s = data::DECIM[C] * x(C);
        for i in (1..C).step_by(2) {
            s += data::DECIM[i] * (x(i) + x(2 * C - i));
        }
        s
    }

    pub fn clear(&mut self) {
        self.ring = [0.0; 64];
        self.at = 0;
    }
}
