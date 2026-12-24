//! What the algorithm face's glass draws under the patch: the partials its wires make **at
//! the strike** — every operator at its full level, so every index whole (Bessel's law
//! read off the sounding DSP) — told apart by carrier while the stacks share no modulator.
//!
//! The patch is rendered here by the very DSP the engine runs (as the classic spectrum is),
//! with each operator's envelope held at its peak, velocity and pan set aside: once whole,
//! for the guard's verdict and Carson's edge, and once per carrier with the other carriers
//! silent, so each stack's partials are its own. A Blackman–Harris window keeps a partial's
//! skirt 92 dB down (a Hann window's sidelobes would read as partials of their own above the
//! glass's −72 dB floor), and each peak is read between its bins. Levels are against one
//! sine at full level through the same voice: 0 dB is a carrier heard alone, so A at the
//! strike of the electric piano reads J₀(1.40) = −4.9 dB.

use cantus_core::inst::fm::{OPS, OUT_OFF};
use cantus_core::NativeSpec;
use cantus_dsp::modulus::{tel, Modulus, OpSettings, Patch, TimeEnvSettings, ENV_POINTS};

/// The analysis's length: 8192 points (5.9 Hz a bin at 48 kHz), so C2's harmonics stand
/// eleven bins apart, well clear of the window's main lobe (±4 bins).
pub const N: usize = 8192;
/// The glass's floor: partials quieter than this are not drawn.
pub const FLOOR_DB: f32 = -72.0;
/// The lowest frequency the glass draws.
pub const F_LO: f32 = 60.0;

/// One carrier's stack: the carrier, the operators that reach it (directly or through
/// others), and the partials it makes: (Hz, dB against a carrier heard alone).
#[derive(Clone, Debug, PartialEq)]
pub struct Stack {
    pub carrier: usize,
    pub mods: Vec<usize>,
    pub partials: Vec<(f32, f32)>,
}

/// The patch at the strike on one note.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Strike {
    /// One stack per carrier when they are told apart; otherwise one, the whole patch's,
    /// its carrier the first.
    pub stacks: Vec<Stack>,
    /// The stacks are told apart (one or two carriers, no operator shared).
    pub apart: bool,
    /// The whole patch's Carson bandwidth (Hz), oversampling factor and the guard's index
    /// scale (1 = untouched).
    pub bandwidth: f32,
    pub factor: f32,
    pub tame: f32,
}

/// The operators heard (on, sent to the output), in letter order.
pub fn carriers(p: &Patch) -> Vec<usize> {
    (0..OPS)
        .filter(|&o| p.ops[o].on && p.ops[o].out_db > OUT_OFF)
        .collect()
}

/// The operators that reach `carrier` through the matrix (on ones only), in letter order;
/// the carrier itself is not among them.
pub fn reach(p: &Patch, carrier: usize) -> Vec<usize> {
    let mut seen = [false; OPS];
    seen[carrier] = true;
    let mut todo = vec![carrier];
    while let Some(t) = todo.pop() {
        for (s, seen) in seen.iter_mut().enumerate() {
            if !*seen && s != t && p.ops[s].on && p.m[s][t] != 0.0 {
                *seen = true;
                todo.push(s);
            }
        }
    }
    (0..OPS).filter(|&o| seen[o] && o != carrier).collect()
}

/// Whether the carriers' stacks can be told apart: one or two of them, and no operator in
/// two stacks (a carrier modulating the other counts as shared).
pub fn apart(p: &Patch, heard: &[usize]) -> bool {
    match heard {
        [_] => true,
        [a, b] => {
            let (ra, rb) = (reach(p, *a), reach(p, *b));
            !ra.contains(b) && !rb.contains(a) && !ra.iter().any(|o| rb.contains(o))
        }
        _ => false,
    }
}

/// `p` at the strike: every operator's envelope held at its peak from the first sample, no
/// velocity or pan, one copy, no drift, no pitch envelope or vibrato.
pub fn strike_patch(p: &Patch) -> Patch {
    let held = TimeEnvSettings {
        n: 1,
        sus: 1,
        lp: 0,
        l0: 1.0,
        t: [0.001; ENV_POINTS],
        l: [1.0; ENV_POINTS],
        c: [0.0; ENV_POINTS],
        key_time: 0.0,
        vel_time: 0.0,
    };
    let mut q = p.clone();
    for op in q.ops.iter_mut() {
        op.dx = false;
        op.time = held;
        op.vel = 0.0;
        op.pan = 0.0;
    }
    q.unison = 1;
    q.drift = 0.0;
    q.glide = 0.0;
    q.penv_l = [0.0; 4];
    q.lfo1_pitch = 0.0;
    q.lfo1_amp = 0.0;
    q.env_macro = [0.0; 4];
    q
}

/// One sine at full level through `q`'s voice: the 0 dB the partials are read against.
fn reference(q: &Patch) -> Patch {
    let mut r = q.clone();
    r.m = [[0.0; OPS]; OPS];
    let held = q.ops[0].time;
    for op in r.ops.iter_mut() {
        *op = OpSettings {
            on: false,
            out_db: OUT_OFF,
            ..OpSettings::default()
        };
        op.time = held;
    }
    r.ops[0] = OpSettings {
        out_db: 0.0,
        vel: 0.0,
        ..OpSettings::default()
    };
    r.ops[0].time = held;
    r.bright = 0.0;
    r.harm = 0.0;
    r.detune_macro = 0.0;
    r
}

/// `q` with only `carrier` heard.
fn alone(q: &Patch, carrier: usize) -> Patch {
    let mut r = q.clone();
    for (o, op) in r.ops.iter_mut().enumerate() {
        if o != carrier {
            op.out_db = OUT_OFF;
        }
    }
    r
}

/// The 4-term Blackman–Harris window at `i` of `n`.
fn window(i: usize, n: usize) -> f32 {
    let x = std::f32::consts::TAU * i as f32 / n as f32;
    0.358_75 - 0.488_29 * x.cos() + 0.141_28 * (2.0 * x).cos() - 0.011_68 * (3.0 * x).cos()
}

/// Render one held note of `p` and return its spectrum (each bin's amplitude, a sine of
/// amplitude 1 reading 1) and the synth's telemetry.
fn render(p: &Patch, key: u8, rate: f32) -> (Vec<f32>, [f32; 64]) {
    let mut m = Modulus::new(rate);
    m.set_patch(p);
    m.note_on(key, 1, 1.0);
    let total = N + 2048;
    let (mut l, mut r) = (vec![0f32; total], vec![0f32; total]);
    for (a, b) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
        m.process(a, b);
    }
    let mut telemetry = [0f32; 64];
    m.telemetry(&mut telemetry);
    let start = total - N;
    let wsum: f32 = (0..N).map(|i| window(i, N)).sum();
    let mut re: Vec<f32> = (0..N)
        .map(|i| 0.5 * (l[start + i] + r[start + i]) * window(i, N))
        .collect();
    let mut im = vec![0f32; N];
    cantus_dsp::spectrum::fft(&mut re, &mut im);
    let amp = (0..N / 2)
        .map(|k| 2.0 * (re[k] * re[k] + im[k] * im[k]).sqrt() / wsum)
        .collect();
    (amp, telemetry)
}

/// The peaks of `amp` (local maxima, each read between its bins by a parabola through the
/// three around it in dB): (Hz, amplitude).
pub fn peaks(amp: &[f32], rate: f32) -> Vec<(f32, f32)> {
    let db = |a: f32| 20.0 * a.max(1e-9).log10();
    let bin = rate / N as f32;
    let mut out = Vec::new();
    for k in 2..amp.len().saturating_sub(2) {
        let (a, b, c) = (amp[k - 1], amp[k], amp[k + 1]);
        if !(b > a && b >= c) || b < 1e-6 {
            continue;
        }
        let (l, m, r) = (db(a), db(b), db(c));
        let den = l - 2.0 * m + r;
        let p = if den.abs() > 1e-9 {
            (0.5 * (l - r) / den).clamp(-0.5, 0.5)
        } else {
            0.0
        };
        let peak = m - 0.25 * (l - r) * p;
        out.push(((k as f32 + p) * bin, 10f32.powf(peak / 20.0)));
    }
    out
}

/// The partials of `amp` against `full` (a carrier heard alone), in dB, at or above the
/// floor and the glass's lowest frequency, below Nyquist.
fn partials(amp: &[f32], full: f32, rate: f32) -> Vec<(f32, f32)> {
    peaks(amp, rate)
        .into_iter()
        .map(|(f, a)| (f, 20.0 * (a / full).max(1e-9).log10()))
        .filter(|&(f, d)| d >= FLOOR_DB && f >= F_LO && f < rate * 0.5)
        .collect()
}

/// The patch of `spec` at the strike of `key`, rendered at `rate`.
pub fn strike(spec: &NativeSpec, key: u8, rate: f32) -> Strike {
    let p = cantus_engine::inst::fm::patch_of(spec);
    strike_of(&p, key, rate)
}

/// [`strike`] of a patch.
pub fn strike_of(p: &Patch, key: u8, rate: f32) -> Strike {
    let q = strike_patch(p);
    let heard = carriers(&q);
    let (whole, t) = render(&q, key, rate);
    let (refs, _) = render(&reference(&q), key, rate);
    let full = refs.iter().copied().fold(0.0f32, f32::max).max(1e-9);
    let mut out = Strike {
        stacks: Vec::new(),
        apart: false,
        bandwidth: t[tel::BANDWIDTH],
        factor: t[tel::FACTOR],
        tame: t[tel::TAME],
    };
    if heard.is_empty() {
        return out;
    }
    out.apart = apart(&q, &heard);
    if out.apart {
        for &c in &heard {
            let amp = if heard.len() == 1 {
                whole.clone()
            } else {
                render(&alone(&q, c), key, rate).0
            };
            out.stacks.push(Stack {
                carrier: c,
                mods: reach(&q, c),
                partials: partials(&amp, full, rate),
            });
        }
    } else {
        let mut mods: Vec<usize> = Vec::new();
        for &c in &heard {
            for o in reach(&q, c) {
                if !mods.contains(&o) && !heard.contains(&o) {
                    mods.push(o);
                }
            }
        }
        mods.sort_unstable();
        out.stacks.push(Stack {
            carrier: heard[0],
            mods,
            partials: partials(&whole, full, rate),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_core::InstrumentKind;

    /// J_n(x) by the integral (the board's law): 1/π ∫₀^π cos(nτ − x sin τ) dτ.
    fn bessel(n: i32, x: f64) -> f64 {
        let m = 2000;
        let mut tot = 0.0;
        for i in 0..=m {
            let t = std::f64::consts::PI * i as f64 / m as f64;
            let w = if i == 0 || i == m { 0.5 } else { 1.0 };
            tot += w * (n.abs() as f64 * t - x * t.sin()).cos();
        }
        let j = tot / m as f64;
        if n < 0 && n % 2 != 0 {
            -j
        } else {
            j
        }
    }

    fn epiano() -> NativeSpec {
        let p = crate::views::inst::factory_presets(InstrumentKind::Fm)
            .iter()
            .find(|p| p.label_key == "fm.preset.epiano")
            .expect("the electric piano preset");
        crate::views::inst::preset_spec(InstrumentKind::Fm, p)
    }

    fn near(st: &Stack, hz: f32) -> f32 {
        st.partials
            .iter()
            .filter(|(f, _)| (f - hz).abs() < hz * 0.01 + 3.0)
            .map(|(_, d)| *d)
            .fold(f32::MIN, f32::max)
    }

    #[test]
    fn the_electric_piano_at_the_strike_is_bessels_law() {
        let s = strike(&epiano(), 60, 48_000.0);
        assert!(s.apart, "A ← B and C ← D share nothing");
        assert_eq!(s.stacks.len(), 2);
        let (a, c) = (&s.stacks[0], &s.stacks[1]);
        assert_eq!((a.carrier, a.mods.clone()), (0, vec![1]));
        assert_eq!((c.carrier, c.mods.clone()), (2, vec![3]));
        let f0 = 261.63f32;
        let db = |x: f64| 20.0 * x.abs().log10() as f32;
        // A: ×1 under B's ×14 at index 1.40 — J₀ at the note, J±1 round 3.66 kHz.
        let want = db(bessel(0, 1.4));
        assert!((want + 4.93).abs() < 0.02, "{want}");
        assert!((near(a, f0) - want).abs() < 0.5, "A at C4: {}", near(a, f0));
        for (n, hz) in [(1, 15.0 * f0), (-1, 13.0 * f0), (2, 29.0 * f0)] {
            let w = db(bessel(n, 1.4));
            let got = near(a, hz);
            assert!((got - w).abs() < 0.8, "J{n}(1.4) at {hz} Hz: {got} vs {w}");
        }
        // C: ×1 under D's ×1 at 2.20, 4 dB lower: its second harmonic is J₁ + J₋₃ folded.
        let h2 = db(bessel(1, 2.2) - bessel(-3, 2.2)) - 4.0;
        assert!(
            (near(c, 2.0 * f0) - h2).abs() < 0.8,
            "C's 2nd: {} vs {h2}",
            near(c, 2.0 * f0)
        );
        // Carson: the widest band the voice makes.
        assert!(s.bandwidth > 1000.0, "{}", s.bandwidth);
    }

    #[test]
    fn stacks_that_share_a_modulator_are_drawn_as_one() {
        let mut p = Patch::default();
        p.ops[2].out_db = 0.0;
        p.m[1][0] = 1.5;
        p.m[1][2] = 1.0;
        let q = strike_patch(&p);
        let heard = carriers(&q);
        assert_eq!(heard, vec![0, 2]);
        assert!(!apart(&q, &heard), "B reaches both");
        let s = strike_of(&p, 60, 48_000.0);
        assert!(!s.apart);
        assert_eq!(s.stacks.len(), 1);
        assert_eq!(s.stacks[0].mods, vec![1]);
        // A lone sine reads 0 dB at its note.
        let mut lone = Patch::default();
        lone.ops[0].out_db = 0.0;
        let s = strike_of(&lone, 69, 48_000.0);
        let top = s.stacks[0]
            .partials
            .iter()
            .map(|p| p.1)
            .fold(f32::MIN, f32::max);
        assert!(top.abs() < 0.2, "a carrier alone at 0 dB: {top}");
    }
}
