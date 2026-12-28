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
//! cargo run -p cantus-dsp --example aula_bands [-- --only concert,stone] [--damp 0]
//!     [--rt concert=2.8,2.2,2.1] [--time] [--compare]
//! ```

use cantus_dsp::aula_gen::{factory_from, FACTORY};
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
    // `--only a,b` (keys), `--damp 0,1` (instead of 0, 45 and 100 %), `--rt key=lo,mid,hi`
    // (a description tried before it joins the set), `--time` (the generator's time).
    let args: Vec<String> = std::env::args().skip(1).collect();
    let value = |flag: &str| -> Vec<String> {
        args.windows(2)
            .filter(|w| w[0] == flag)
            .map(|w| w[1].clone())
            .collect()
    };
    let only: Vec<String> = value("--only")
        .iter()
        .flat_map(|v| v.split(',').map(str::to_string).collect::<Vec<_>>())
        .collect();
    let damps: Vec<f32> = value("--damp")
        .first()
        .map(|v| v.split(',').map(|d| d.parse().expect("--damp")).collect())
        .unwrap_or_else(|| vec![0.0, 0.45, 1.0]);
    let rts: Vec<(String, [f32; 3])> = value("--rt")
        .iter()
        .map(|v| {
            let (k, t) = v.split_once('=').expect("--rt key=lo,mid,hi");
            let t: Vec<f32> = t.split(',').map(|x| x.parse().expect("--rt")).collect();
            (k.to_string(), [t[0], t[1], t[2]])
        })
        .collect();
    let time = args.iter().any(|a| a == "--time");
    if args.iter().any(|a| a == "--compare") {
        compare();
        return;
    }
    let mut s = String::new();
    let _ = writeln!(
        s,
        "| response | damp | 125 | 250 | 500 | 1k | 2k | 4k | 8k | BR | 2k/mid | 4k/mid | 8k/mid |{}",
        if time { " build ms |" } else { "" }
    );
    let _ = writeln!(
        s,
        "|---|---|---|---|---|---|---|---|---|---|---|---|---|{}",
        if time { "---|" } else { "" }
    );
    for f in FACTORY.iter() {
        if !only.is_empty() && !only.iter().any(|k| k.as_str() == f.key) {
            continue;
        }
        let mut f = *f;
        if let Some((_, rt)) = rts.iter().find(|(k, _)| k.as_str() == f.key) {
            f.rt = *rt;
        }
        let src = factory_from(&f, SR);
        // The generator's time: the median of five runs at 48 kHz.
        let build_ms = time.then(|| {
            let mut t: Vec<f64> = (0..5)
                .map(|_| {
                    let t0 = std::time::Instant::now();
                    std::hint::black_box(factory_from(&f, SR));
                    t0.elapsed().as_secs_f64() * 1000.0
                })
                .collect();
            t.sort_by(f64::total_cmp);
            t[2]
        });
        for damp in &damps {
            let sh = Shape {
                damp: *damp,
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
            let _ = write!(
                s,
                " | {br:.2} | {:.2} | {:.2} | {:.2} |",
                rt[4] / mid,
                rt[5] / mid,
                rt[6] / mid
            );
            if let Some(ms) = build_ms {
                let _ = write!(s, " {ms:.1} |");
            }
            let _ = writeln!(s);
        }
    }
    print!("{s}");
}

/// Round 51's descriptions before the air (`DSP_VERSION` 25): the responses that changed.
const BEFORE: [(&str, [f32; 3]); 7] = [
    ("wood", [0.7, 0.55, 0.35]),
    ("live", [1.0, 0.9, 0.6]),
    ("chamber", [1.4, 1.3, 0.9]),
    ("stone", [1.9, 1.8, 1.4]),
    ("concert", [2.6, 2.2, 1.4]),
    ("large", [3.4, 3.0, 2.0]),
    ("cathedral", [7.0, 6.0, 3.5]),
];

/// `--compare`: each changed response shaped at the defaults (48 kHz) before and after —
/// the largest difference, the difference's RMS (dBFS), each one's RMS, how much louder it
/// makes music (pink noise, K-weighted; as it plays, and before its `trim_db`) — and the
/// unchanged ones checked to the bit against the first generator.
fn compare() {
    let rms = |v: &[f32]| {
        let e: f64 = v.iter().map(|x| f64::from(*x) * f64::from(*x)).sum();
        (e / v.len().max(1) as f64).sqrt()
    };
    let db = |x: f64| 20.0 * math::log10(x.max(1e-12));
    println!(
        "| response | max abs diff | RMS of diff | RMS before | RMS after | length s | music | untrimmed |"
    );
    println!("|---|---|---|---|---|---|---|---|");
    for f in FACTORY.iter() {
        let before = match BEFORE.iter().find(|(k, _)| *k == f.key) {
            Some((_, rt)) => cantus_dsp::aula_gen::Factory {
                air: false,
                rt: *rt,
                ..*f
            },
            None => {
                let same = cantus_dsp::aula_gen::Factory { air: false, ..*f };
                assert!(
                    factory_from(&same, SR) == factory_from(f, SR),
                    "{} moved",
                    f.key
                );
                continue;
            }
        };
        let a = shape(&factory_from(&before, SR), SR, &Shape::default(), true);
        // After, as it plays: at its level after the normalisation.
        let mut b = shape(&factory_from(f, SR), SR, &Shape::default(), true);
        let gain = math::db_to_gain(f.trim_db);
        b.channels.iter_mut().flatten().for_each(|v| *v *= gain);
        let (mut all_a, mut all_b, mut diff) = (Vec::new(), Vec::new(), Vec::new());
        let mut peak = 0.0f32;
        for (ca, cb) in a.channels.iter().zip(&b.channels) {
            let n = ca.len().max(cb.len());
            for i in 0..n {
                let (x, y) = (
                    ca.get(i).copied().unwrap_or(0.0),
                    cb.get(i).copied().unwrap_or(0.0),
                );
                all_a.push(x);
                all_b.push(y);
                diff.push(y - x);
                peak = peak.max((y - x).abs());
            }
        }
        println!(
            "| {} | {:.4} | {:.1} dBFS | {:.1} dBFS | {:.1} dBFS | {:.2} → {:.2} | {:+.2} dB | {:+.2} dB |",
            f.key,
            peak,
            db(rms(&diff)),
            db(rms(&all_a)),
            db(rms(&all_b)),
            a.seconds(),
            b.seconds(),
            music_db(&b.channels) - music_db(&a.channels),
            music_db(&b.channels) - music_db(&a.channels) - f64::from(f.trim_db)
        );
    }
}

/// How loud the response makes music, dB (relative): a centred source's two sides (paths
/// 0 + 2 and 1 + 3), each through a pink filter (Kellett's, −3 dB an octave) and BS.1770's
/// K-weighting, their energy summed — the wet's loudness on pink noise, up to a constant.
fn music_db(ch: &[Vec<f32>]) -> f64 {
    use cantus_dsp::terminus::loudness::KWeighting;
    let n = ch.iter().map(Vec::len).max().unwrap_or(0) + SR as usize;
    let mut e = 0.0f64;
    for (a, b) in [(0usize, 2usize), (1, 3)] {
        let mut k = KWeighting::new(SR);
        let mut p = [0.0f64; 7];
        for i in 0..n {
            let at = |c: usize| f64::from(ch.get(c).and_then(|v| v.get(i)).copied().unwrap_or(0.0));
            let w = at(a) + at(b);
            p[0] = 0.99886 * p[0] + w * 0.055_517_9;
            p[1] = 0.99332 * p[1] + w * 0.075_075_9;
            p[2] = 0.96900 * p[2] + w * 0.153_852;
            p[3] = 0.86650 * p[3] + w * 0.310_485_6;
            p[4] = 0.55000 * p[4] + w * 0.532_952_2;
            p[5] = -0.7616 * p[5] - w * 0.016_898;
            let pink = p[0] + p[1] + p[2] + p[3] + p[4] + p[5] + p[6] + w * 0.5362;
            p[6] = w * 0.115_926;
            let y = k.tick(pink);
            e += y * y;
        }
    }
    10.0 * math::log10(e.max(1e-300))
}
