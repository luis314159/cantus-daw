//! The laws Gravis's face draws (round 51, the bass face; `docs/round51/faces5.md` «Gravis»),
//! ported from the instrument's own DSP so the pictures are what plays:
//!
//! - **What the pickups hear** (`gravis_string`): partial `n` of a string plucked at the
//!   fraction β of its vibrating length is excited as `|sin nπβ| / n` (the pluck's comb over
//!   the triangle's 1/n² displacement, heard as velocity, ×n), and each pickup at γ hears
//!   `level · sin nπγ`; the two pickups sum before the magnitude. The notches are where
//!   `nβ` (or `nγ`) is whole. The stiffness stretches partial `n` by
//!   `√((1 + B n²)/(1 + B))`.
//! - **The 808's hit** (`gravis_808`): the drop is `pitch_st` falling 60 dB in `pitch_ms`,
//!   the knock 24 st × Knock falling 60 dB in 8 ms, the sigh 2.5 st × Sigh in 700 ms; the
//!   wave is the voice's own recurrence (its `Voice808`, the click left out), the envelope
//!   its AHDSR.
//! - **The synth's oscillators**: one cycle of each wave and its harmonics' levels relative
//!   to the fundamental.
//!
//! Nothing here reads the engine: the face hands it the parameters and the telemetry.

use cantus_dsp::gravis::e808::{Settings808, Voice808, HARMONICS, KNOCK_MS, KNOCK_ST};
use cantus_dsp::gravis::e808::{SIGH_MS, SIGH_ST};
use cantus_dsp::gravis::string::{b_open, comb, fret_mm, StringSettings, StringType};
use cantus_dsp::gravis::synth::Wave;
use cantus_dsp::gravis::voice::EnvTimes;

/// The partials the comb draws.
pub const PARTIALS: usize = 24;
/// The comb's floor, dB under the loudest.
pub const FLOOR_DB: f32 = -48.0;
/// ln 1000: a fall of 60 dB.
const LN1000: f32 = 6.907_755;

// ---- the string ------------------------------------------------------------------------------

/// The vibrating length when `fret` (fractional) is held, mm.
pub fn vib_mm(scale_mm: f32, fret: f32) -> f32 {
    fret_mm(scale_mm as f64, fret.max(0.0) as f64) as f32
}

/// What the pickups hear of partials 1…24, dB under the loudest, floored at −48: the
/// display's law (`gravis_string`), for a pluck and two pickups (mm from the bridge, the
/// pickups at their levels) on a vibrating length `vib` mm. A pickup past the finger hears
/// nothing.
pub fn partials(pluck: f32, pu: [f32; 2], level: [f32; 2], vib: f32) -> [f32; PARTIALS] {
    let vib = vib.max(1.0) as f64;
    let beta = (pluck as f64 / vib).clamp(0.0, 1.0);
    let mut raw = [0.0f64; PARTIALS];
    for (i, r) in raw.iter_mut().enumerate() {
        let n = i + 1;
        let excite = comb(n, beta) / n as f64;
        let heard: f64 = (0..2)
            .map(|j| {
                let g = pu[j] as f64 / vib;
                if g >= 1.0 {
                    0.0
                } else {
                    level[j] as f64 * (n as f64 * std::f64::consts::PI * g).sin()
                }
            })
            .sum();
        *r = excite * heard.abs();
    }
    let top = raw.iter().copied().fold(1e-12, f64::max);
    raw.map(|v| ((20.0 * (v / top).max(1e-9).log10()) as f32).max(FLOOR_DB))
}

/// Where a point `mm` from the bridge silences partials on a vibrating length `vib`: the
/// (fractional) partial numbers `k·vib/mm` up to 24.5, at most 24 of them.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Notches {
    pub at: [f32; PARTIALS],
    pub n: usize,
}

impl Notches {
    pub fn of(mm: f32, vib: f32) -> Notches {
        let mut out = Notches::default();
        if mm <= 0.0 || mm >= vib {
            return out;
        }
        let step = vib / mm;
        let mut k = 1.0;
        while k * step < PARTIALS as f32 + 0.5 && out.n < PARTIALS {
            out.at[out.n] = k * step;
            out.n += 1;
            k += 1.0;
        }
        out
    }

    pub fn iter(&self) -> impl Iterator<Item = f32> + '_ {
        self.at[..self.n].iter().copied()
    }
}

/// The stiffness of the note played on open string `open` (a MIDI note) stopped to `vib`
/// mm of a `scale` mm string: the DSP's open-string B over the shorter length, times the
/// Stiffness control and the winding's share (the classic display's readout).
pub fn stiffness_b(s: &StringSettings, open: f32, vib: f32) -> f64 {
    let kind = match s.kind {
        StringType::Round => 1.0,
        StringType::Half => 0.85,
        StringType::Flat => 0.7,
        StringType::Tape => 0.4,
    };
    b_open(open) * (s.scale_mm as f64 / vib.max(1.0) as f64).powi(2) * s.stiffness as f64 * kind
}

/// How far the stiffness stretches partial `n`, cents.
pub fn stretch_ct(b: f64, n: f64) -> f64 {
    1200.0 * ((1.0 + b * n * n) / (1.0 + b)).sqrt().log2()
}

/// A string's gauge as the board draws it, px at 100 %, by its open note (B0 3.3 … G2 1.1).
pub fn gauge(open: f32) -> f32 {
    const AT: [(f32, f32); 5] = [
        (23.0, 3.3),
        (28.0, 2.6),
        (33.0, 2.0),
        (38.0, 1.6),
        (43.0, 1.1),
    ];
    if open <= AT[0].0 {
        return AT[0].1;
    }
    for w in AT.windows(2) {
        let ((n0, g0), (n1, g1)) = (w[0], w[1]);
        if open <= n1 {
            return g0 + (g1 - g0) * (open - n0) / (n1 - n0);
        }
    }
    AT[4].1
}

// ---- the 808 ---------------------------------------------------------------------------------

/// The drop alone `ms` into the note, semitones: `pitch_st` falling 60 dB in `pitch_ms`.
pub fn drop_st(e: &Settings808, ms: f32) -> f32 {
    if e.pitch_st <= 0.0 {
        return 0.0;
    }
    e.pitch_st * (-LN1000 * ms.max(0.0) / e.pitch_ms.max(1.0)).exp()
}

/// The knock's share `ms` into the note: 24 st × Knock falling 60 dB in 8 ms.
pub fn knock_st(e: &Settings808, ms: f32) -> f32 {
    KNOCK_ST * e.knock * (-LN1000 * ms.max(0.0) / KNOCK_MS).exp()
}

/// The sigh's share: 2.5 st × Sigh falling 60 dB in 700 ms.
pub fn sigh_st(e: &Settings808, ms: f32) -> f32 {
    SIGH_ST * e.sigh * (-LN1000 * ms.max(0.0) / SIGH_MS).exp()
}

/// The amplitude envelope `ms` after the key went down and was held: a straight attack, the
/// hold, the decay falling 60 dB towards the sustain in `decay_ms`.
pub fn env_held(t: &EnvTimes, ms: f32) -> f32 {
    let a = t.attack_ms.max(0.0);
    if ms < a {
        return ms / a.max(1e-3);
    }
    let after = ms - a - t.hold_ms.max(0.0);
    if after <= 0.0 {
        return 1.0;
    }
    t.sustain + (1.0 - t.sustain) * (-LN1000 * after / t.decay_ms.max(1.0)).exp()
}

/// The level `ms` after a key let go at level `from`: 60 dB in `release_ms`.
pub fn env_released(t: &EnvTimes, from: f32, ms: f32) -> f32 {
    from * (-LN1000 * ms.max(0.0) / t.release_ms.max(1.0)).exp()
}

/// The hit as the voice plays it, its click left out, before the drive: `(ms, level)` every
/// `decimate` samples of `ms_end` at `sr`, the note at `base_hz`; and its peak.
pub fn hit(
    e: &Settings808,
    base_hz: f64,
    sr: f32,
    ms_end: f32,
    decimate: usize,
) -> (Vec<(f32, f32)>, f32) {
    let mut s = *e;
    s.click = 0.0;
    let harm = s.harmonic_levels();
    let mut v = Voice808::default();
    v.start(&s, sr, 1.0, Some(0), 0);
    let n = (ms_end * 0.001 * sr) as usize;
    let mut out = Vec::with_capacity(n / decimate.max(1) + 1);
    let mut peak = 1e-6f32;
    for i in 0..n {
        let (y, _) = v.next(&s, &harm, base_hz, sr, 2, 0);
        peak = peak.max(y.abs());
        if i % decimate.max(1) == 0 {
            out.push((i as f32 * 1000.0 / sr, y));
        }
    }
    (out, peak)
}

/// The 808's harmonics 1…8 relative to the fundamental, dB (the fundamental 0 dB; a
/// harmonic at nothing is −∞, left out by the caller).
pub fn harmonics_db(e: &Settings808) -> [f32; HARMONICS] {
    let a = e.harmonic_levels();
    let mut out = [f32::NEG_INFINITY; HARMONICS];
    out[0] = 0.0;
    for n in 2..=HARMONICS {
        if a[n] > 0.0 {
            out[n - 1] = 20.0 * a[n].log10();
        }
    }
    out
}

// ---- the synth -------------------------------------------------------------------------------

/// One cycle of `wave` at phase `ph` (0…1), −1 … 1, as the board draws it (a saw rising, a
/// square high first, a pulse high for `pw` of the cycle, a triangle).
pub fn cycle(wave: Wave, pw: f32, ph: f32) -> f32 {
    let ph = ph.rem_euclid(1.0);
    match wave {
        Wave::Saw => 2.0 * ph - 1.0,
        Wave::Square => {
            if ph < 0.5 {
                1.0
            } else {
                -1.0
            }
        }
        Wave::Pulse => {
            if ph < pw.clamp(0.05, 0.95) {
                1.0
            } else {
                -1.0
            }
        }
        Wave::Triangle => {
            if ph < 0.5 {
                4.0 * ph - 1.0
            } else {
                3.0 - 4.0 * ph
            }
        }
    }
}

/// Harmonic `n`'s level relative to the fundamental's, for `wave` (a saw 1/n; a square its
/// odd ones 1/n; a pulse of width `pw` |sin nπpw| / (n |sin πpw|); a triangle its odd ones
/// 1/n²).
pub fn harmonic(wave: Wave, pw: f32, n: usize) -> f32 {
    let nf = n as f32;
    match wave {
        Wave::Saw => 1.0 / nf,
        Wave::Square => {
            if n % 2 == 1 {
                1.0 / nf
            } else {
                0.0
            }
        }
        Wave::Pulse => {
            let w = pw.clamp(0.05, 0.95);
            let one = (std::f32::consts::PI * w).sin().abs().max(1e-6);
            (nf * std::f32::consts::PI * w).sin().abs() / (nf * one)
        }
        Wave::Triangle => {
            if n % 2 == 1 {
                1.0 / (nf * nf)
            } else {
                0.0
            }
        }
    }
}

/// Seconds a value of `ms` reads as on an axis: a round span at least `ms` long (1, 2, 4,
/// 6, 8, 10 s, …), seconds.
pub fn round_span_s(ms: f32) -> f32 {
    let s = (ms / 1000.0).max(0.5);
    for step in [1.0, 2.0, 4.0, 6.0, 8.0, 10.0, 15.0, 20.0, 30.0] {
        if s <= step + 1e-3 {
            return step;
        }
    }
    s.ceil()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The board's state (j_bridge, D2 at fret 5): the partials the pickups hear match the
    /// board's ladder (`gravis.py`'s `ladder`), the stretch its readout.
    #[test]
    fn the_partials_and_the_stretch_are_the_board_s() {
        let vib = vib_mm(864.0, 5.0);
        let lv = partials(95.0, [60.0, 159.0], [1.0, 0.35], vib);
        // The loudest is 0 dB; the 8th sits in the pluck's first notch (β = 95/647: n ≈ 6.8).
        assert_eq!(lv.iter().copied().fold(f32::MIN, f32::max), 0.0);
        assert!(lv.iter().all(|v| *v >= FLOOR_DB));
        let pl = Notches::of(95.0, vib);
        assert!((pl.at[0] - vib / 95.0).abs() < 1e-4 && pl.n == 3, "{pl:?}");
        let s = StringSettings {
            scale_mm: 864.0,
            ..StringSettings::default()
        };
        let b = stiffness_b(&s, 33.0, vib);
        assert!((b - 4.0e-4).abs() < 0.06e-4, "{b:e}");
        let ct = stretch_ct(b, 10.0);
        assert!((ct - 34.0).abs() < 1.0, "{ct}");
    }

    /// A pickup past the finger hears nothing; a pluck at the bridge excites nothing — the
    /// law never divides by zero.
    #[test]
    fn the_law_has_no_holes() {
        let lv = partials(0.0, [60.0, 900.0], [1.0, 1.0], 600.0);
        assert!(lv.iter().all(|v| v.is_finite()));
        assert_eq!(Notches::of(700.0, 600.0).n, 0);
    }

    /// The 808's drop lands where its time says (60 dB down at `pitch_ms`), the knock is gone
    /// in 8 ms, and the voice's own wave starts at its phase 0.
    #[test]
    fn the_808_s_laws_are_the_voice_s() {
        let e = Settings808 {
            pitch_st: 12.0,
            pitch_ms: 40.0,
            knock: 0.2,
            ..Settings808::default()
        };
        assert!((drop_st(&e, 0.0) - 12.0).abs() < 1e-5);
        assert!((drop_st(&e, 40.0) - 0.012).abs() < 1e-4);
        assert!((knock_st(&e, 0.0) - 4.8).abs() < 1e-5);
        assert!(knock_st(&e, 8.0) < 0.005);
        let (w, peak) = hit(&e, 55.0, 12_000.0, 100.0, 4);
        assert_eq!(w.len(), 300);
        assert!(w[0].1.abs() < 1e-6 && peak > 0.3, "{peak}");
        let h = harmonics_db(&Settings808 {
            harmonics: 0.3,
            ..e
        });
        assert_eq!(h[0], 0.0);
        assert!(h[1] > -20.0 && h[1] < -10.0, "{h:?}");
    }

    #[test]
    fn the_envelopes_and_the_waves() {
        let t = EnvTimes {
            attack_ms: 1.0,
            hold_ms: 0.0,
            decay_ms: 3000.0,
            sustain: 0.7,
            release_ms: 400.0,
        };
        assert!((env_held(&t, 1.0) - 1.0).abs() < 1e-6);
        assert!((env_held(&t, 3001.0) - 0.7003).abs() < 1e-3);
        assert!((env_released(&t, 0.7, 400.0) - 0.0007).abs() < 1e-5);
        assert_eq!(cycle(Wave::Saw, 0.5, 0.0), -1.0);
        assert_eq!(harmonic(Wave::Square, 0.5, 2), 0.0);
        assert!((harmonic(Wave::Pulse, 0.5, 3) - 1.0 / 3.0).abs() < 1e-5);
        assert_eq!(round_span_s(3400.0), 4.0);
    }
}
