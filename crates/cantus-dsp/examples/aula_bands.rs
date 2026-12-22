//! Aula's own responses measured as a room acoustician would (round 51, `docs/round51/
//! aula-bands.md`): each of the fifteen built-in responses shaped as it plays (the unit's
//! defaults, at 48 kHz), at Damping 0 % (the default), 45 % and 100 %:
//!
//! - RT60 per octave band, 125 Hz … 8 kHz, by T30: the band's energy decay curve (Schroeder's
//!   backward integral of the squared response, every path's energy summed), a least-squares
//!   line from −5 to −35 dB, extrapolated to −60 dB (ISO 3382-1 §5.3, §A.2);
//! - the bass ratio (RT125 + RT250) / (RT500 + RT1k) (Beranek);
//! - RT(2k) / RT(mid) and RT(4k) / RT(mid), mid = the mean of 500 Hz and 1 kHz.
//!
//! The octave filters are Butterworth band-passes, fourth-order high-pass at fc/√2 and
//! fourth-order low-pass at fc·√2 (two biquads each, Q 0.5412 and 1.3066), run forward once.
//!
//! ```text
//! cargo run -p cantus-dsp --release --example aula_bands > bands.md
//! ```

use cantus_dsp::aula_gen::{factory, FACTORY};
use cantus_dsp::aula_shape::{shape, Shape};
use cantus_dsp::math;
use std::fmt::Write as _;

const SR: f32 = 48_000.0;
const BANDS: [f64; 7] = [125.0, 250.0, 500.0, 1_000.0, 2_000.0, 4_000.0, 8_000.0];

/// One RBJ biquad section (Q given), high- or low-pass, run over `x` in place.
fn section(x: &mut [f64], hz: f64, q: f64, high_pass: bool) {
    let w = 2.0 * std::f64::consts::PI * hz / SR as f64;
    let (s, c) = (math::sin(w), math::cos(w));
    let alpha = s / (2.0 * q);
    let (b0, b1, b2) = if high_pass {
        ((1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0)
    } else {
        ((1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0)
    };
    let a0 = 1.0 + alpha;
    let (a1, a2) = (-2.0 * c / a0, (1.0 - alpha) / a0);
    let (b0, b1, b2) = (b0 / a0, b1 / a0, b2 / a0);
    let (mut x1, mut x2, mut y1, mut y2) = (0.0f64, 0.0, 0.0, 0.0);
    for v in x.iter_mut() {
        let x0 = *v;
        let y0 = b0 * x0 + b1 * x1 + b2 * x2 - a1 * y1 - a2 * y2;
        x2 = x1;
        x1 = x0;
        y2 = y1;
        y1 = y0;
        *v = y0;
    }
}

/// `x` through the octave band at `fc`.
fn octave(x: &[f32], fc: f64) -> Vec<f64> {
    let mut y: Vec<f64> = x.iter().map(|v| *v as f64).collect();
    let r2 = std::f64::consts::SQRT_2;
    for q in [0.5412, 1.3066] {
        section(&mut y, fc / r2, q, true);
        section(&mut y, fc * r2, q, false);
    }
    y
}

/// T30 from an energy decay curve (dB, 0 at the start): the least-squares line over the
/// samples from −5 to −35 dB, as seconds to fall 60 dB. `None` when the curve never
/// reaches −35 dB.
fn t30(edc_db: &[f64]) -> Option<f64> {
    let start = edc_db.iter().position(|d| *d <= -5.0)?;
    let end = edc_db.iter().position(|d| *d <= -35.0)?;
    if end <= start + 2 {
        return None;
    }
    let n = (end - start) as f64;
    let (mut sx, mut sy, mut sxx, mut sxy) = (0.0, 0.0, 0.0, 0.0);
    for (i, d) in edc_db[start..end].iter().enumerate() {
        let t = (start + i) as f64 / SR as f64;
        sx += t;
        sy += d;
        sxx += t * t;
        sxy += t * d;
    }
    let slope = (n * sxy - sx * sy) / (n * sxx - sx * sx);
    (slope < 0.0).then_some(-60.0 / slope)
}

/// The response's RT60 per octave band (seconds; NaN where it cannot be measured).
fn rt_bands(channels: &[Vec<f32>]) -> [f64; 7] {
    let mut out = [f64::NAN; 7];
    for (b, fc) in BANDS.iter().enumerate() {
        let len = channels.iter().map(Vec::len).max().unwrap_or(0);
        let mut energy = vec![0.0f64; len];
        for c in channels {
            for (e, v) in energy.iter_mut().zip(octave(c, *fc)) {
                *e += v * v;
            }
        }
        // Schroeder: the energy still to come, from each sample to the end.
        let mut acc = 0.0;
        let mut edc = vec![0.0f64; len];
        for i in (0..len).rev() {
            acc += energy[i];
            edc[i] = acc;
        }
        let top = edc.first().copied().unwrap_or(0.0).max(1e-300);
        let db: Vec<f64> = edc
            .iter()
            .map(|e| 10.0 * math::log10((e / top).max(1e-30)))
            .collect();
        out[b] = t30(&db).unwrap_or(f64::NAN);
    }
    out
}

fn main() {
    let mut s = String::new();
    let _ = writeln!(
        s,
        "| response | damp | 125 | 250 | 500 | 1k | 2k | 4k | 8k | BR | 2k/mid | 4k/mid |"
    );
    let _ = writeln!(s, "|---|---|---|---|---|---|---|---|---|---|---|---|");
    for (i, f) in FACTORY.iter().enumerate() {
        let src = factory(i, SR);
        for damp in [0.0f32, 0.45, 1.0] {
            let sh = Shape {
                damp,
                ..Shape::default()
            };
            let ir = shape(&src, SR, &sh, true);
            let rt = rt_bands(&ir.channels);
            let mid = (rt[2] + rt[3]) / 2.0;
            let br = (rt[0] + rt[1]) / (rt[2] + rt[3]);
            let _ = write!(s, "| {} | {:.0} %", f.key, damp * 100.0);
            for v in rt {
                let _ = write!(s, " | {v:.2}");
            }
            let _ = writeln!(s, " | {br:.2} | {:.2} | {:.2} |", rt[4] / mid, rt[5] / mid);
        }
    }
    print!("{s}");
}
