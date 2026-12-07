//! r46:clip-make — the made clips' listening page (ADR 0180 §4, §6): every preset of every
//! kind (riser, swell, downlifter, reverse, tape stop, stutter) rendered on three sources —
//! a pad, a sung line, a drum loop — through the very DSP a made clip plays
//! (`cantus_dsp::riser`), at 120 BPM and 48 kHz, with an `index.html` to listen from.
//!
//! ```text
//! cargo run -p cantus-engine --example riser_listen -- [out_dir]
//! ```
//!
//! The default folder is `F:\projects\cantus-work\listen\r46-clip-make` (out of git). The
//! sources are synthetic (nothing is read from the machine): the owner tries his own in the
//! app (*Make… riser* on any clip).

use cantus_core::make::{Kind, Make};
use std::f64::consts::TAU;
use std::path::{Path, PathBuf};

const RATE: u32 = 48_000;
const BEAT: f64 = 24_000.0; // 120 BPM

fn sin(x: f64) -> f64 {
    cantus_dsp::math::sin(x)
}

/// A pad: a minor chord of detuned saws through a soft low-pass, two seconds.
fn pad() -> Vec<f32> {
    let n = RATE as usize * 2;
    let freqs = [220.0, 261.63, 329.63, 440.0];
    let mut lp = 0.0f64;
    (0..n)
        .map(|i| {
            let t = i as f64 / f64::from(RATE);
            let mut v = 0.0;
            for f in freqs {
                for d in [-0.004, 0.004] {
                    let ph = (f * (1.0 + d) * t).fract();
                    v += 2.0 * ph - 1.0;
                }
            }
            lp += (v * 0.06 - lp) * 0.08;
            let env = (t * 4.0).min(1.0);
            (lp * env) as f32
        })
        .collect()
}

/// A sung line: three syllables of a harmonic tone with vibrato, two seconds.
fn vocal() -> Vec<f32> {
    let n = RATE as usize * 2;
    let notes = [
        (0.05, 0.6, 220.0),
        (0.7, 1.25, 246.94),
        (1.35, 1.95, 261.63),
    ];
    (0..n)
        .map(|i| {
            let t = i as f64 / f64::from(RATE);
            let Some(&(a, b, f)) = notes.iter().find(|(a, b, _)| t >= *a && t < *b) else {
                return 0.0;
            };
            let u = (t - a) / (b - a);
            let env = (u * 10.0).min(1.0) * ((1.0 - u) * 6.0).min(1.0);
            let vib = 1.0 + 0.006 * sin(TAU * 5.5 * t);
            let formant = [1.0, 0.8, 0.5, 0.35, 0.5, 0.25, 0.12];
            let v: f64 = formant
                .iter()
                .enumerate()
                .map(|(h, g)| g * sin(TAU * f * vib * (h + 1) as f64 * t))
                .sum();
            (v * env * 0.18) as f32
        })
        .collect()
}

/// A drum loop: kick on the beats, snare on two and four, eighth hats — one bar.
fn drums() -> Vec<f32> {
    let n = RATE as usize * 2;
    let beat = RATE as usize / 2;
    let mut seed = 7u32;
    let mut rnd = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        f64::from(seed) / f64::from(u32::MAX) * 2.0 - 1.0
    };
    (0..n)
        .map(|i| {
            let tb = (i % beat) as f64 / f64::from(RATE);
            let kick = sin(TAU * (50.0 + 90.0 * cantus_dsp::math::exp(-tb * 30.0)) * tb)
                * cantus_dsp::math::exp(-tb * 9.0);
            let snare = if (i / beat) % 2 == 1 {
                rnd() * cantus_dsp::math::exp(-tb * 22.0) * 0.5
            } else {
                0.0
            };
            let te = (i % (beat / 2)) as f64 / f64::from(RATE);
            let hat = rnd() * cantus_dsp::math::exp(-te * 70.0) * 0.15;
            ((kick * 0.8 + snare + hat) * 0.6) as f32
        })
        .collect()
}

/// Written as 24-bit WAV; a render that peaks over −1 dBFS is turned down to it (the page
/// says which), so nothing in the page is clipped by the file format. Returns the gain.
fn write(path: &Path, l: &[f32], r: &[f32]) -> f32 {
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: RATE,
        bits_per_sample: 24,
        sample_format: hound::SampleFormat::Int,
    };
    let peak = l.iter().chain(r).fold(0.0f32, |m, v| m.max(v.abs()));
    let g = if peak > 0.891 { 0.891 / peak } else { 1.0 };
    let mut w = hound::WavWriter::create(path, spec).expect("wav");
    for (a, b) in l.iter().zip(r) {
        for v in [a, b] {
            w.write_sample((v.clamp(-1.0, 1.0) * 8_388_607.0) as i32)
                .expect("sample");
        }
    }
    w.finalize().expect("finalize");
    g
}

fn main() {
    let out = std::env::args()
        .nth(1)
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"F:\projects\cantus-work\listen\r46-clip-make"));
    std::fs::create_dir_all(&out).expect("out dir");
    let sources: [(&str, &str, Vec<f32>); 3] = [
        ("pad", "Pad (acorde)", pad()),
        ("vocal", "Voz (frase cantada)", vocal()),
        ("drums", "Batería (un compás)", drums()),
    ];
    let mut html = String::from(
        "<!doctype html><meta charset=utf-8><title>Ronda 46 · Hacer…</title>         <style>body{font:15px system-ui;margin:2em;background:#151b26;color:#e9ecf1}         td,th{padding:.4em .8em;text-align:left}audio{width:240px}h2{margin-top:2em}</style>         <h1>Hacer… — los seis generadores y sus presets</h1><p>Cada preset sobre tres fuentes          sintéticas, a 120 BPM, por el mismo camino que un clip hecho (el render del motor). La          primera columna es la fuente. Escucha si los valores por defecto (el primer preset de          cada uno) te gustan.</p>",
    );
    // The sources, as files: what a made clip reads.
    for (tag, _, src) in &sources {
        let _ = write(&out.join(format!("{tag}-source.wav")), src, src);
    }
    for kind in Kind::ALL {
        let title = kind.id();
        html.push_str(&format!(
            "<h2>{title}</h2><table><tr><th>Fuente</th><th>original</th>"
        ));
        for p in kind.presets() {
            let name = p.key.trim_start_matches("make.preset.");
            html.push_str(&format!("<th>{name}</th>"));
        }
        html.push_str("</tr>");
        for (tag, label, src) in &sources {
            let file = format!("{tag}-source.wav");
            html.push_str(&format!(
                "<tr><td>{label}</td><td><audio controls src=\"{file}\"></audio></td>"
            ));
            for p in kind.presets() {
                let mk = (p.make)();
                let beat_s = BEAT / f64::from(RATE);
                let mut make = Make {
                    kind: mk,
                    from: (0, src.len() as i64),
                    seconds: f64::from(p.bars) * 4.0 * beat_s,
                    beat_s,
                };
                if let Some(n) = make.natural_seconds(RATE) {
                    make.seconds = n;
                }
                let d = cantus_engine::make::render_make(&out.join(&file), &make, RATE, RATE)
                    .expect("render");
                let l: Vec<f32> = d.frames.iter().step_by(2).copied().collect();
                let r: Vec<f32> = d.frames.iter().skip(1).step_by(2).copied().collect();
                let name = p.key.trim_start_matches("make.preset.");
                let out_file = format!("{tag}-{title}-{name}.wav");
                let g = write(&out.join(&out_file), &l, &r);
                let note = if g < 1.0 {
                    format!(
                        "<br><small>bajado {:.1} dB (pasaba de −1 dBFS)</small>",
                        20.0 * cantus_dsp::math::log10(g)
                    )
                } else {
                    String::new()
                };
                html.push_str(&format!(
                    "<td><audio controls src=\"{out_file}\"></audio>{note}</td>"
                ));
            }
            html.push_str("</tr>");
        }
        html.push_str("</table>");
    }
    std::fs::write(out.join("index.html"), html).expect("index");
    println!("wrote {}", out.display());
}
