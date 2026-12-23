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

/// A mode's ringing amplitude² from its two past outputs and its recursion (`None` when its
/// poles are not a resonance's): (x1² + a2 x2² + a1 x1 x2) / sin²θ, cos θ = −a1 / (2 √a2).
fn ringing(x1: f64, x2: f64, a1: f64, a2: f64) -> Option<f64> {
    if a2 <= 0.0 {
        return None;
    }
    let s2 = 1.0 - a1 * a1 / (4.0 * a2);
    if s2 <= 1e-12 {
        return None;
    }
    Some((x1 * x1 + a2 * x2 * x2 + a1 * x1 * x2) / s2)
}

/// The most modes a note has (the tenor's lowest: 35).
pub const MAX_MODES: usize = 40;

/// What leaving a mode without a partner costs when a slur across the register key pairs the
/// old modes with the new ([`Reed::remap`]): ln 1.22, so two modes further apart than ln 1.5
/// (a fifth) are not one mode moving.
pub const REMAP_ALONE: f64 = 0.2;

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
    /// A slur (round 25): the fingering changes under a sounding reed. The modes move from
    /// `from` to `to` (frequencies in log, Q and weight straight, the direct term too) while
    /// the reed, the flow and every mode's state carry on; `morph` is how far (0 … 1), `None`
    /// when no slur is under way.
    from_w: [f64; MAX_MODES],
    from_q: [f64; MAX_MODES],
    from_c: [f64; MAX_MODES],
    to_w: [f64; MAX_MODES],
    to_q: [f64; MAX_MODES],
    to_c: [f64; MAX_MODES],
    from_d: f64,
    to_d: f64,
    morph: Option<f64>,
    /// The slur's losses: mid-way the modes' Q falls to (1 − `loss`) of the straight line (a
    /// tone hole half open radiates and rubs, both fingerings' resonances weak), back at the ends.
    loss: f64,
    /// The next `detune` follows a slide: each mode's ringing keeps its amplitude across the
    /// new coefficients (its state rescaled), as a resonance that moves does not jump.
    keep: bool,
    /// The reed's own (resonance Hz, damping, flow time) now, and a slur's from and to: the
    /// lip's hold moves with the fingering rather than at once.
    rp: (f64, f64, f64),
    from_rp: (f64, f64, f64),
    to_rp: (f64, f64, f64),
    /// The last sample's flow change (round 25, part 4: the fingering a slur leaves hears
    /// the same flow, [`Shadow`]).
    du: f64,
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
            from_w: [0.0; MAX_MODES],
            from_q: [1.0; MAX_MODES],
            from_c: [0.0; MAX_MODES],
            to_w: [0.0; MAX_MODES],
            to_q: [1.0; MAX_MODES],
            to_c: [0.0; MAX_MODES],
            from_d: 0.0,
            to_d: 0.0,
            morph: None,
            loss: 0.0,
            keep: false,
            rp: (data::WR_HZ, data::QR, 0.0),
            from_rp: (data::WR_HZ, data::QR, 0.0),
            to_rp: (data::WR_HZ, data::QR, 0.0),
            du: 0.0,
        }
    }

    /// The last sample's flow change and flow.
    pub fn flow(&self) -> (f64, f64) {
        (self.du, self.u1)
    }

    /// The note's own reed (v45): its resonance (Hz) and damping (q_r), and the flow its motion
    /// displaces (`tau`, s).
    pub fn set_reed(&mut self, wr_hz: f64, qr: f64, tau: f64) {
        self.rp = (wr_hz, qr, tau);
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
        self.morph = None;
        self.clear();
        self.detune(1.0);
    }

    /// A slur to another fingering: the modes `w` (voiced and scaled), `q` and `c` and the
    /// direct term `d` are where the bore will be once the slur is through ([`Reed::slide`]
    /// moves them there); the reed and every mode's state carry on. A mode the new fingering
    /// lacks fades out where it stands; one the old lacked fades in at its own place. `loss`:
    /// how far the modes' Q falls mid-way; `reed`, the new note's own reed (resonance Hz,
    /// damping, flow time), reached along the slide. `shift` (round 25, part 5): the mode that
    /// plays moves by this many places (the register key: its vent adds a resonance under the
    /// note, or takes it away). Non-zero, the old modes are paired with the new by the partial
    /// each one carries (`ratio`, the new pitch over the old) rather than by place
    /// ([`Reed::remap`]); zero, by place, as before.
    #[allow(clippy::too_many_arguments)]
    pub fn slur_to(
        &mut self,
        w: &[f64],
        q: &[f64],
        c: &[f64],
        d: f64,
        loss: f64,
        reed: (f64, f64, f64),
        shift: isize,
        ratio: f64,
    ) {
        self.loss = loss;
        self.from_rp = self.rp;
        self.to_rp = reed;
        if shift != 0 {
            self.remap(&w[..w.len().min(MAX_MODES)], ratio);
        }
        let nb = w.len().min(MAX_MODES);
        let n = self.n.max(nb);
        for j in 0..n {
            // (a mode `remap` left empty has no frequency yet: it starts at the new one's)
            let had = j < self.n && self.w[j] > 0.0;
            let has = j < nb;
            self.from_w[j] = if had { self.w[j] } else { w[j] };
            self.from_q[j] = if had { self.q[j] } else { q[j] };
            self.from_c[j] = if had { self.c[j] } else { 0.0 };
            self.to_w[j] = if has { w[j] } else { self.w[j] };
            self.to_q[j] = if has { q[j] } else { self.q[j] };
            self.to_c[j] = if has { c[j] } else { 0.0 };
        }
        self.from_d = self.d;
        self.to_d = d;
        self.n = n;
        self.morph = Some(0.0);
        self.set_place(0.0);
    }

    /// Pair the old modes with the new ones `w` by the partial each carries — each in order, a
    /// pair costing the log of the ratio of their frequencies over their notes' (the old ones
    /// times `ratio`, the new pitch over the old) and a mode left alone [`REMAP_ALONE`] (so a
    /// pair further apart than 2 × that is no pair): the old note's second partial's resonance
    /// goes to the new note's, not to the second register's inharmonic one beside it, which
    /// would seed a regime at half the pitch — and reorder the old modes (frequencies, Q, weights,
    /// coefficients and states) so each sits at its partner's place. The old modes without a
    /// partner follow at the end (they fade out); the new ones without one start silent at their
    /// own place (`slur_to` fills them in: `from_c` 0). No allocation.
    fn remap(&mut self, w: &[f64], ratio: f64) {
        let (na, nb) = (self.n, w.len());
        let mut cost = [[0.0f64; MAX_MODES + 1]; MAX_MODES + 1];
        let mut step = [[0u8; MAX_MODES + 1]; MAX_MODES + 1];
        for i in 0..=na {
            for j in 0..=nb {
                if i == 0 && j == 0 {
                    continue;
                }
                let mut best = (f64::INFINITY, 0u8);
                if i > 0 {
                    best = (cost[i - 1][j] + REMAP_ALONE, 1);
                }
                if j > 0 && cost[i][j - 1] + REMAP_ALONE < best.0 {
                    best = (cost[i][j - 1] + REMAP_ALONE, 2);
                }
                if i > 0 && j > 0 && self.w[i - 1] > 0.0 && w[j - 1] > 0.0 {
                    let c = cost[i - 1][j - 1] + math::ln(self.w[i - 1] * ratio / w[j - 1]).abs();
                    if c < best.0 {
                        best = (c, 3);
                    }
                }
                cost[i][j] = best.0;
                step[i][j] = best.1;
            }
        }
        // the partner of each new mode (an old index, or none), back from the end
        let mut partner = [usize::MAX; MAX_MODES];
        let mut used = [false; MAX_MODES];
        let (mut i, mut j) = (na, nb);
        while i > 0 || j > 0 {
            match step[i][j] {
                3 => {
                    partner[j - 1] = i - 1;
                    used[i - 1] = true;
                    i -= 1;
                    j -= 1;
                }
                1 => i -= 1,
                _ => j -= 1,
            }
        }
        let old = (
            self.w, self.q, self.c, self.b0, self.a1, self.a2, self.p1, self.p2,
        );
        let put = |r: &mut Reed, k: usize, i: Option<usize>| match i {
            Some(i) => {
                r.w[k] = old.0[i];
                r.q[k] = old.1[i];
                r.c[k] = old.2[i];
                r.b0[k] = old.3[i];
                r.a1[k] = old.4[i];
                r.a2[k] = old.5[i];
                r.p1[k] = old.6[i];
                r.p2[k] = old.7[i];
            }
            None => {
                // a mode the old fingering lacked: silent, no weight (`slur_to` places it)
                r.w[k] = 0.0;
                r.q[k] = 1.0;
                r.c[k] = 0.0;
                r.b0[k] = 0.0;
                r.a1[k] = 0.0;
                r.a2[k] = 0.0;
                r.p1[k] = 0.0;
                r.p2[k] = 0.0;
            }
        };
        let mut k = 0;
        for &pj in partner.iter().take(nb) {
            put(self, k, (pj != usize::MAX).then_some(pj));
            k += 1;
        }
        for (i, u) in used.iter().enumerate().take(na) {
            if !u && k < MAX_MODES {
                put(self, k, Some(i));
                k += 1;
            }
        }
        for j in k..MAX_MODES {
            put(self, j, None);
        }
        self.n = k;
        self.ahead = false;
    }

    /// The mode nearest `w` (rad/s), of the ones sounding.
    pub fn mode_near(&self, w: f64) -> usize {
        let mut best = 0;
        for j in 1..self.n {
            if (self.w[j] - w).abs() < (self.w[best] - w).abs() {
                best = j;
            }
        }
        best
    }

    /// Whether a slur is under way.
    pub fn sliding(&self) -> bool {
        self.morph.is_some()
    }

    /// Move a slur on by `dx` of its length (the voice calls it once a control tick, before
    /// `detune`): the fingering's opening follows a raised cosine. At its end the modes are
    /// the new note's, and the ones it lacks are dropped.
    pub fn slide(&mut self, dx: f64) {
        let Some(x) = self.morph else { return };
        self.keep = true;
        let x = (x + dx).min(1.0);
        let e = 0.5 - 0.5 * math::cos(std::f64::consts::PI * x);
        self.set_place(e);
        if x >= 1.0 {
            self.morph = None;
            while self.n > 0 && self.c[self.n - 1] == 0.0 && self.to_c[self.n - 1] == 0.0 {
                self.n -= 1;
                let j = self.n;
                self.w[j] = 0.0;
                self.q[j] = 1.0;
                self.b0[j] = 0.0;
                self.a1[j] = 0.0;
                self.a2[j] = 0.0;
                self.p1[j] = 0.0;
                self.p2[j] = 0.0;
            }
        } else {
            self.morph = Some(x);
        }
    }

    fn set_place(&mut self, e: f64) {
        let damp = 1.0 - self.loss * math::sin(std::f64::consts::PI * e);
        for j in 0..self.n {
            self.w[j] = self.from_w[j] * math::powf(self.to_w[j] / self.from_w[j], e);
            self.q[j] = (self.from_q[j] + (self.to_q[j] - self.from_q[j]) * e) * damp;
            self.c[j] = self.from_c[j] + (self.to_c[j] - self.from_c[j]) * e;
        }

        self.d = self.from_d + (self.to_d - self.from_d) * e;
        let (a, b) = (self.from_rp, self.to_rp);
        if a != b {
            self.set_reed(
                a.0 * math::powf(b.0 / a.0, e),
                a.1 + (b.1 - a.1) * e,
                a.2 + (b.2 - a.2) * e,
            );
        }
        self.ahead = false;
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
        let keep = std::mem::take(&mut self.keep);
        for j in 0..self.n {
            // a slide: the ringing's amplitude before the coefficients move (the quadratic
            // invariant of x[n] = -a1 x[n-1] - a2 x[n-2], over sin² of its angle)
            let amp = if keep {
                ringing(self.p1[j], self.p2[j], self.a1[j], self.a2[j])
            } else {
                None
            };
            let w = self.w[j] * ratio;
            let k = w / math::tan(w * t / 2.0);
            let bw = w / self.q[j];
            let a0 = k * k + bw * k + w * w;
            let b0 = self.c[j] * k / a0;
            self.b0[j] = b0;
            self.a1[j] = (2.0 * w * w - 2.0 * k * k) / a0;
            self.a2[j] = (k * k - bw * k + w * w) / a0;
            if let Some(before) = amp {
                if let Some(now) = ringing(self.p1[j], self.p2[j], self.a1[j], self.a2[j]) {
                    if now > 0.0 {
                        let g = (before / now).sqrt();
                        self.p1[j] *= g;
                        self.p2[j] *= g;
                    }
                }
            }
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
        self.du = du;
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

/// The fingering a slur leaves, held still (round 25, part 4): its bore's modes, driven by the
/// reed's flow as the loop makes it. A note's radiation is the bell's pressure over the
/// mouthpiece's (H = Z_t / Z_in, its poles at its own Z_in's zeros); fed the loop's pressure
/// while the loop's modes move to another fingering, it rings at those poles, which no longer
/// cancel. Fed the pressure its own fingering makes of the same flow, H·Z_in is the bell's own
/// transfer, Z_t·u, and nothing rings that should not.
#[derive(Clone, Debug)]
pub struct Shadow {
    n: usize,
    sr: f64,
    w: [f64; MAX_MODES],
    q: [f64; MAX_MODES],
    c: [f64; MAX_MODES],
    d: f64,
    b0: [f64; MAX_MODES],
    a1: [f64; MAX_MODES],
    a2: [f64; MAX_MODES],
    p1: [f64; MAX_MODES],
    p2: [f64; MAX_MODES],
}

impl Default for Shadow {
    fn default() -> Shadow {
        Shadow {
            n: 0,
            sr: 1.0,
            w: [0.0; MAX_MODES],
            q: [1.0; MAX_MODES],
            c: [0.0; MAX_MODES],
            d: 0.0,
            b0: [0.0; MAX_MODES],
            a1: [0.0; MAX_MODES],
            a2: [0.0; MAX_MODES],
            p1: [0.0; MAX_MODES],
            p2: [0.0; MAX_MODES],
        }
    }
}

impl Shadow {
    /// The fingering the loop holds now, its states as they are (call it before
    /// [`Reed::slur_to`]).
    pub fn hold(&mut self, r: &Reed) {
        self.n = r.n;
        self.sr = r.sr;
        self.w = r.w;
        self.q = r.q;
        self.c = r.c;
        self.d = r.d;
        self.b0 = r.b0;
        self.a1 = r.a1;
        self.a2 = r.a2;
        self.p1 = r.p1;
        self.p2 = r.p2;
    }

    /// The biquads at `ratio` (the loop's detune: the vibrato and the bends move it too).
    pub fn detune(&mut self, ratio: f64) {
        let t = 1.0 / self.sr;
        for j in 0..self.n {
            let w = self.w[j] * ratio;
            let k = w / math::tan(w * t / 2.0);
            let bw = w / self.q[j];
            let a0 = k * k + bw * k + w * w;
            self.b0[j] = self.c[j] * k / a0;
            self.a1[j] = (2.0 * w * w - 2.0 * k * k) / a0;
            self.a2[j] = (k * k - bw * k + w * w) / a0;
        }
    }

    /// One loop sample: the mouthpiece pressure this fingering makes of the flow change `du`
    /// and the flow `u`.
    #[inline]
    pub fn step(&mut self, du: f64, u: f64) -> f64 {
        let mut p = 0.0;
        for j in 0..self.n {
            let pn = self.b0[j] * du - (self.a1[j] * self.p1[j] + self.a2[j] * self.p2[j]);
            self.p2[j] = self.p1[j];
            self.p1[j] = pn;
            p += pn;
        }
        p + self.d * u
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
