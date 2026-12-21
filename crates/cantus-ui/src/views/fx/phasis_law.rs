//! Phasis's notch law and its sweep over time, as the DSP plays them (round 51's face,
//! `docs/round51/faces2.md`, «Barrido»): the face's map and its response now draw from
//! here, nothing else.
//!
//! **The DSP's law, not the textbook's.** Each stage is Zavalishin's TPT first-order
//! all-pass (`2·LP − x`): the bilinear transform of the analog all-pass prewarped at its
//! frequency, so its phase at `f` is `−2·atan(tan(π·f/fs) / g)`, `g = tan(π·fc/fs)`. The
//! dry and the cascade cancel where the cascade's phase is `−(2k − 1)·π`; for `N` stages
//! tuned together that is
//!
//! ```text
//! tan(π·f_k/fs) = tan(π·fc/fs) · tan((2k − 1)·90°/N)
//! ```
//!
//! — the board's `f_k = fc·tan((2k − 1)·90°/N)` (the analog law) bent toward Nyquist: at
//! 48 kHz, fc 2.15 kHz and four stages the upper notch is at 5.04 kHz, not 5.2. The
//! feedback goes round the loop through one sample (`A / (1 − fb·z⁻¹·A)`), which moves the
//! notches a little more; so with feedback each notch is the response's own minimum,
//! found between the cascade's neighbouring peaks. The Uni-Vibe's four stages are tuned
//! apart by their lamp: their notches are where their phases add up to the same law.

use cantus_dsp::math as M;
use cantus_dsp::modfx_clock::Clock;
use cantus_dsp::modfx_lfo::{self, Lfo, LfoSettings, Rate};
use cantus_dsp::phasis::{self, vibe, PhasisSettings, PhasisStyle, MAX_STAGES};

/// Most notches: one for every two stages.
pub const MAX_NOTCHES: usize = MAX_STAGES / 2;

/// A notch shallower than this (dB) is not one: the mix or the circuit makes none.
pub const DEEP: f32 = -3.0;

/// The stages at one instant: their count and each one's `g = tan(π·f/fs)`.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Stages {
    pub n: usize,
    pub g: [f64; MAX_STAGES],
    /// All tuned together (the classic): the notches have a closed form.
    pub together: bool,
}

/// `g` of a stage at `hz`, as the DSP clamps it (never past 0.45·fs).
fn g_of(hz: f64, fs: f64) -> f64 {
    let hz = hz.clamp(1e-3, 0.45 * fs);
    M::tan(std::f64::consts::PI * hz / fs)
}

impl Stages {
    /// The classic: `n` stages at `fc`.
    pub fn classic(fc: f32, n: usize, fs: f64) -> Stages {
        let g = g_of(f64::from(fc), fs);
        Stages {
            n: n.clamp(2, MAX_STAGES),
            g: [g; MAX_STAGES],
            together: true,
        }
    }

    /// The lamp vibe's four stages for its cells' `light` (0 … 1).
    pub fn vibe(light: f32, fs: f64) -> Stages {
        let mut g = [0.0; MAX_STAGES];
        let light = f64::from(light.clamp(0.0, 1.0));
        for (k, gk) in g.iter_mut().enumerate().take(vibe::STAGES) {
            let (lo, hi) = (
                M::ln(f64::from(vibe::R_MIN[k])),
                M::ln(f64::from(vibe::R_MAX[k])),
            );
            let r = M::exp(lo + (hi - lo) * (1.0 - light));
            let hz = 1.0 / (std::f64::consts::TAU * r * f64::from(vibe::CAPS[k]));
            *gk = g_of(hz, fs);
        }
        Stages {
            n: vibe::STAGES,
            g,
            together: false,
        }
    }

    /// The lamp vibe's light from its first stage's frequency (the telemetry's): the cell's
    /// resistance on its log scale.
    pub fn vibe_light(stage0_hz: f32) -> f32 {
        let r = 1.0
            / (std::f64::consts::TAU * f64::from(stage0_hz.max(1e-3)) * f64::from(vibe::CAPS[0]));
        let (lo, hi) = (
            M::ln(f64::from(vibe::R_MIN[0])),
            M::ln(f64::from(vibe::R_MAX[0])),
        );
        (1.0 - (M::ln(r) - lo) / (hi - lo)).clamp(0.0, 1.0) as f32
    }

    /// The first stage's frequency, Hz.
    pub fn hz(&self, fs: f64) -> f32 {
        (M::atan(self.g[0]) * fs / std::f64::consts::PI) as f32
    }

    /// The cascade's phase at `t = tan(π·f/fs)` (radians, falling from 0).
    fn phase(&self, t: f64) -> f64 {
        let mut p = 0.0;
        for g in &self.g[..self.n] {
            p -= 2.0 * M::atan(t / g);
        }
        p
    }

    /// The `t` where the cascade's phase is `−j·π` (`j` ≥ 1, below `n`).
    fn t_at(&self, j: usize) -> f64 {
        if self.together {
            let a = std::f64::consts::FRAC_PI_2 * j as f64 / self.n as f64;
            return if j >= self.n {
                f64::INFINITY
            } else {
                self.g[0] * M::tan(a)
            };
        }
        let want = -(j as f64) * std::f64::consts::PI;
        let (mut a, mut b) = (-14.0f64, 14.0f64); // ln t
        for _ in 0..60 {
            let mid = 0.5 * (a + b);
            if self.phase(M::exp(mid)) > want {
                a = mid;
            } else {
                b = mid;
            }
        }
        M::exp(0.5 * (a + b))
    }
}

/// What the stages are mixed with: the dry and wet gains, the feedback and the Output
/// trim after them (dB).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Mix {
    pub dry: f64,
    pub wet: f64,
    pub fb: f64,
    pub fs: f64,
    pub out_db: f32,
}

impl Mix {
    pub fn of(ps: &PhasisSettings, fs: f64) -> Mix {
        let (gd, gw) = cantus_dsp::concentus::mix_gains(ps.mix.clamp(0.0, 1.0));
        Mix {
            dry: f64::from(gd),
            wet: f64::from(gw),
            fb: if ps.style == PhasisStyle::Classic {
                f64::from(ps.feedback.clamp(-0.95, 0.95))
            } else {
                0.0
            },
            fs,
            out_db: ps.out_db,
        }
    }
}

type C = (f64, f64);

fn mul(a: C, b: C) -> C {
    (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0)
}

fn div(a: C, b: C) -> C {
    let d = b.0 * b.0 + b.1 * b.1;
    ((a.0 * b.0 + a.1 * b.1) / d, (a.1 * b.0 - a.0 * b.1) / d)
}

/// `z⁻¹` at `f` Hz.
pub fn z1(f: f64, fs: f64) -> C {
    let w = std::f64::consts::TAU * f.min(0.4999 * fs) / fs;
    let (s, c) = M::sin_cos(w);
    (c, -s)
}

/// |H|² at `z⁻¹ = z`: `dry + wet·A/(1 − fb·z⁻¹·A)`, `A` the stages' cascade, each
/// `(z⁻¹ − c)/(1 − c·z⁻¹)` with `c = (1 − g)/(1 + g)` — the TPT all-pass's transfer.
pub fn power(st: &Stages, mx: &Mix, z: C) -> f64 {
    let mut a = (1.0, 0.0);
    let mut last = (f64::NAN, (0.0, 0.0));
    for &g in &st.g[..st.n] {
        if g != last.0 {
            let c = (1.0 - g) / (1.0 + g);
            last = (g, div((z.0 - c, z.1), (1.0 - c * z.0, -c * z.1)));
        }
        a = mul(a, last.1);
    }
    let za = mul(z, a);
    let wet = div(a, (1.0 - mx.fb * za.0, -mx.fb * za.1));
    let y = (mx.dry + mx.wet * wet.0, mx.wet * wet.1);
    y.0 * y.0 + y.1 * y.1
}

/// The response in dB at `f` Hz, the Output trim in.
pub fn db(st: &Stages, mx: &Mix, f: f64) -> f32 {
    bare_db(st, mx, f) + mx.out_db
}

/// The response in dB at `f` Hz before the Output trim: how deep a notch is.
fn bare_db(st: &Stages, mx: &Mix, f: f64) -> f32 {
    (10.0 * M::log10(power(st, mx, z1(f, mx.fs)).max(1e-12))) as f32
}

fn f_of(t: f64, fs: f64) -> f64 {
    M::atan(t) * fs / std::f64::consts::PI
}

/// The notches the stages make now, low to high (Hz), into `out`; how many. With no
/// feedback each is the law's exact root; with feedback, the response's minimum between
/// the cascade's two neighbouring peaks. A notch shallower than [`DEEP`] is none.
pub fn notches(st: &Stages, mx: &Mix, out: &mut [f32; MAX_NOTCHES]) -> usize {
    let fs = mx.fs;
    let mut n = 0;
    for k in 1..=st.n / 2 {
        let mut f = f_of(st.t_at(2 * k - 1), fs);
        if mx.fb != 0.0 {
            // The lowest point between the peaks either side: a coarse scan in log
            // frequency (the search must not be drawn to Nyquist, where the feedback's
            // one-sample delay turns the phase), then a golden section round it.
            let lo = if k == 1 {
                f * 1e-3
            } else {
                f_of(st.t_at(2 * k - 2), fs)
            };
            let hi = f_of(st.t_at(2 * k), fs).min(0.4999 * fs);
            let (la, lb) = (M::ln(lo.max(1.0)), M::ln(hi.max(lo.max(1.0) * 1.0001)));
            let p = |u: f64| power(st, mx, z1(M::exp(u), fs));
            const SCAN: usize = 48;
            let step = (lb - la) / SCAN as f64;
            let mut best = (f64::INFINITY, 0);
            for i in 0..=SCAN {
                let v = p(la + step * i as f64);
                if v < best.0 {
                    best = (v, i);
                }
            }
            let (mut a, mut b) = (
                la + step * best.1.saturating_sub(1) as f64,
                la + step * (best.1 + 1).min(SCAN) as f64,
            );
            let r = 0.618_033_988_749_895;
            let (mut c, mut d) = (b - r * (b - a), a + r * (b - a));
            let (mut pc, mut pd) = (p(c), p(d));
            for _ in 0..40 {
                if pc < pd {
                    b = d;
                    d = c;
                    pd = pc;
                    c = b - r * (b - a);
                    pc = p(c);
                } else {
                    a = c;
                    c = d;
                    pc = pd;
                    d = a + r * (b - a);
                    pd = p(d);
                }
            }
            f = M::exp(0.5 * (a + b));
        }
        if f >= 0.4999 * fs {
            continue;
        }
        if bare_db(st, mx, f) <= DEEP {
            out[n] = f as f32;
            n += 1;
        }
    }
    n
}

/// The LFO as the DSP plays it, at a position in cycles: −1 … 1, left and right.
pub struct Wave {
    lfo: Lfo,
    set: LfoSettings,
    spread: f64,
}

impl Wave {
    pub fn new(ps: &PhasisSettings) -> Wave {
        let mut lfo = Lfo::new(48_000.0);
        lfo.set(&ps.lfo, &Clock::new());
        Wave {
            lfo,
            set: ps.lfo,
            spread: f64::from(ps.spread.clamp(0.0, 0.5)),
        }
    }

    /// Left and right at `c` cycles.
    pub fn at(&self, c: f64) -> (f32, f32) {
        let s = &self.set;
        let (p, n) = self.lfo.phase_at(c);
        let (q, m) = self.lfo.phase_at(c + self.spread);
        (
            modfx_lfo::wave(s.shape, p, n, s.edge, s.seed),
            modfx_lfo::wave(s.shape, q, m, s.edge, s.seed),
        )
    }
}

/// How long the map's two cycles last, seconds: the free rate, or the note value at the
/// song's `tempo`.
pub fn two_cycles(lfo: &LfoSettings, tempo: f64) -> f64 {
    match lfo.rate {
        Rate::Hz(hz) => 2.0 / hz.max(1e-3),
        Rate::Beats(b) => 2.0 * b * 60.0 / tempo.max(1.0),
    }
}

/// Columns across the map's two cycles, and rows up its frequency axis (20 Hz … 20 kHz).
pub const COLS: usize = 181;
pub const ROWS: usize = 125;
pub const F_LO: f64 = 20.0;
pub const F_HI: f64 = 20_000.0;

/// Row `j`'s frequency.
pub fn row_hz(j: usize) -> f64 {
    F_LO * M::powf(F_HI / F_LO, j as f64 / (ROWS - 1) as f64)
}

/// The map: two cycles of the stages, the notches they make, the level everywhere —
/// made from the settings when they change, never per frame.
#[derive(Clone, Debug)]
pub struct Sweep {
    /// What it was made from: the settings, the rate and the tempo.
    pub key: (PhasisSettings, f32, f32),
    pub mix: Mix,
    /// Each column's stages, left and right.
    pub left: Vec<Stages>,
    pub right: Vec<Stages>,
    /// Each column's notches (Hz; 0 where none), left and right.
    pub notch_l: Vec<[f32; MAX_NOTCHES]>,
    pub notch_r: Vec<[f32; MAX_NOTCHES]>,
    /// The level (dB), column by column, each column's rows bottom up.
    pub level: Vec<f32>,
    /// The two cycles' length, seconds.
    pub secs: f64,
    /// Made how many times (the painter's cache keys on it).
    pub made: u64,
}

impl Sweep {
    /// Whether it still shows `ps` at `fs` and `tempo`.
    pub fn shows(&self, ps: &PhasisSettings, fs: f32, tempo: f32) -> bool {
        self.key == (*ps, fs, tempo)
    }

    /// The map of `ps` at `fs` (the song at `tempo` when synced).
    pub fn of(ps: &PhasisSettings, fs: f32, tempo: f32, made: u64) -> Sweep {
        let fsd = f64::from(fs);
        let mix = Mix::of(ps, fsd);
        let wave = Wave::new(ps);
        let mut left = Vec::with_capacity(COLS);
        let mut right = Vec::with_capacity(COLS);
        let c_of = |i: usize| 2.0 * i as f64 / (COLS - 1) as f64;
        match ps.style {
            PhasisStyle::Classic => {
                let top = 0.45 * fs;
                let lo = ps.lo_hz.clamp(10.0, top);
                let hi = ps.hi_hz.clamp(10.0, top);
                let (lo, hi) = (lo.min(hi), hi.max(lo));
                for i in 0..COLS {
                    let (l, r) = wave.at(c_of(i));
                    left.push(Stages::classic(phasis::sweep_hz(lo, hi, l), ps.stages, fsd));
                    right.push(Stages::classic(phasis::sweep_hz(lo, hi, r), ps.stages, fsd));
                }
            }
            PhasisStyle::Vibe => {
                let (l, r) = lamp_sweep(ps, &wave, two_cycles(&ps.lfo, f64::from(tempo)));
                left.extend(l.iter().map(|&g| Stages::vibe(g, fsd)));
                right.extend(r.iter().map(|&g| Stages::vibe(g, fsd)));
            }
        }
        let mut notch_l = Vec::with_capacity(COLS);
        let mut notch_r = Vec::with_capacity(COLS);
        for (sl, sr) in left.iter().zip(&right) {
            let mut a = [0.0; MAX_NOTCHES];
            notches(sl, &mix, &mut a);
            notch_l.push(a);
            let mut b = [0.0; MAX_NOTCHES];
            notches(sr, &mix, &mut b);
            notch_r.push(b);
        }
        let zs: Vec<C> = (0..ROWS).map(|j| z1(row_hz(j), fsd)).collect();
        let mut level = Vec::with_capacity(COLS * ROWS);
        for st in &left {
            for z in &zs {
                level.push((10.0 * M::log10(power(st, &mix, *z).max(1e-12))) as f32 + mix.out_db);
            }
        }
        Sweep {
            key: (*ps, fs, tempo),
            mix,
            left,
            right,
            notch_l,
            notch_r,
            level,
            secs: two_cycles(&ps.lfo, f64::from(tempo)),
            made,
        }
    }
}

/// The lamp vibe's cells' light at each column, left and right: the DSP's own lamp and
/// cells driven by the LFO, settled first, then through the two cycles drawn.
fn lamp_sweep(ps: &PhasisSettings, wave: &Wave, secs: f64) -> (Vec<f32>, Vec<f32>) {
    let period = (secs * 0.5).max(1e-3);
    // Steps a cycle: at least one a millisecond, at most 20 000 (a 50 s cycle at 2.5 ms:
    // the cells' slowest constant is 60 ms).
    let per = (period * 1_000.0).clamp(2.0 * COLS as f64, 20_000.0);
    let rate = (per / period) as f32;
    let mut lamp = vibe::Vibe::new(rate);
    let warm = (0.5 / period).ceil().clamp(2.0, 50.0);
    let total = ((warm + 2.0) * per) as usize;
    let k = ps.intensity;
    let (mut l, mut r) = (Vec::with_capacity(COLS), Vec::with_capacity(COLS));
    let mut next = 0usize;
    for step in 0..=total {
        let c = step as f64 / per - warm;
        let (ml, mr) = wave.at(c);
        lamp.drive(0, ml, k);
        lamp.drive(1, mr, k);
        while next < COLS && c >= 2.0 * next as f64 / (COLS - 1) as f64 - 1e-9 {
            l.push(lamp.lamps[0].light);
            r.push(lamp.lamps[1].light);
            next += 1;
        }
    }
    while l.len() < COLS {
        l.push(lamp.lamps[0].light);
        r.push(lamp.lamps[1].light);
    }
    (l, r)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn classic(stages: usize, fb: f32) -> PhasisSettings {
        PhasisSettings {
            stages,
            mix: 0.5,
            lo_hz: 300.0,
            hi_hz: 3_000.0,
            feedback: fb,
            ..PhasisSettings::default()
        }
    }

    /// The board's analog law and the DSP's: the same far below Nyquist, the DSP's bent
    /// down near it (the bilinear transform's warp).
    #[test]
    fn the_law_is_the_analog_law_bent_toward_nyquist() {
        let fs = 48_000.0;
        let mx = Mix::of(&classic(4, 0.0), fs);
        let mut out = [0.0; MAX_NOTCHES];
        let st = Stages::classic(100.0, 4, fs);
        assert_eq!(notches(&st, &mx, &mut out), 2);
        let analog = [100.0 * 0.414_213_56, 100.0 * 2.414_213_6];
        for (a, b) in out[..2].iter().zip(analog) {
            assert!((a - b).abs() < 0.01 * b, "{a} vs {b}");
        }
        let st = Stages::classic(2_154.0, 4, fs);
        notches(&st, &mx, &mut out);
        assert!((out[1] - 5_039.0).abs() < 5.0, "{}", out[1]);
        assert!(out[1] < 2_154.0 * 2.414 - 100.0, "below the analog 5.2 kHz");
    }

    /// Each notch is the response's minimum: a hair either side is louder, with and
    /// without feedback, for the classic and the lamp vibe.
    #[test]
    fn each_notch_is_the_responses_minimum() {
        let fs = 48_000.0;
        for (stages, fb) in [(4, 0.0), (4, 0.5), (8, -0.6), (12, 0.9), (2, 0.3)] {
            let ps = classic(stages, fb);
            let mx = Mix::of(&ps, fs);
            for fc in [80.0f32, 700.0, 4_000.0] {
                let st = Stages::classic(fc, stages, fs);
                let mut out = [0.0; MAX_NOTCHES];
                let n = notches(&st, &mx, &mut out);
                if fb >= 0.0 {
                    assert!(n >= 1, "{stages} {fb} {fc}");
                } else if n == 0 {
                    // Negative feedback at an even mix fills the notches in (the wet
                    // path's gain at the half-turn is 1/(1 + fb) > 1): no point of the
                    // response may reach the notch depth then.
                    let deepest = (0..2_000)
                        .map(|i| db(&st, &mx, 20.0 * M::powf(1_000.0, i as f64 / 2_000.0)))
                        .fold(f32::INFINITY, f32::min);
                    assert!(deepest > DEEP, "{stages} {fb} {fc}: {deepest} dB");
                }
                for f in &out[..n] {
                    let f = f64::from(*f);
                    let at = db(&st, &mx, f);
                    assert!(
                        at <= db(&st, &mx, f * 1.003) + 1e-3,
                        "{stages} {fb} {fc} {f}"
                    );
                    assert!(
                        at <= db(&st, &mx, f / 1.003) + 1e-3,
                        "{stages} {fb} {fc} {f}"
                    );
                }
            }
        }
        let mut ps = classic(4, 0.0);
        ps.style = PhasisStyle::Vibe;
        let mx = Mix::of(&ps, fs);
        for light in [0.05f32, 0.4, 0.9] {
            let st = Stages::vibe(light, fs);
            let mut out = [0.0; MAX_NOTCHES];
            let n = notches(&st, &mx, &mut out);
            assert_eq!(n, 2, "{light}");
            for f in &out[..n] {
                let f = f64::from(*f);
                assert!(db(&st, &mx, f) < -40.0, "a null at {f}");
            }
        }
    }

    /// The vibe's light comes back from its first stage's frequency.
    #[test]
    fn the_lamps_light_comes_back_from_its_first_stage() {
        for light in [0.0f32, 0.2, 0.55, 1.0] {
            let st = Stages::vibe(light, 192_000.0);
            let back = Stages::vibe_light(st.hz(192_000.0));
            assert!((back - light).abs() < 1e-4, "{light} {back}");
        }
    }

    /// The response drawn is the one played: sines through the DSP held at a frequency.
    #[test]
    fn the_response_is_the_one_the_dsp_plays() {
        let fs = 48_000.0f64;
        for (stages, fb) in [(4usize, 0.0f32), (6, 0.5), (10, -0.7)] {
            let mut ps = classic(stages, fb);
            ps.lfo.rate = Rate::Hz(0.0);
            let fc = phasis::sweep_hz(300.0, 3_000.0, 0.0);
            let st = Stages::classic(fc, stages, fs);
            let mx = Mix::of(&ps, fs);
            for f in [150.0f64, 900.0, 2_500.0, 7_000.0] {
                let mut u = phasis::Phasis::new(48_000.0);
                u.set(&ps);
                u.reset();
                let w = std::f64::consts::TAU * f / fs;
                let x: Vec<f32> = (0..24_000)
                    .map(|i| M::sin((w * i as f64) % std::f64::consts::TAU) as f32)
                    .collect();
                let (mut l, mut r) = (x.clone(), x);
                u.process(&mut l, &mut r);
                let peak = l[12_000..].iter().fold(0.0f32, |m, v| m.max(v.abs()));
                let heard = 20.0 * M::log10(peak.max(1e-9));
                let drawn = db(&st, &mx, f);
                assert!(
                    (heard - drawn).abs() < 0.3 || (drawn < -30.0 && heard < -25.0),
                    "{stages} {fb} {f}: {heard} heard, {drawn} drawn"
                );
            }
        }
    }
}
