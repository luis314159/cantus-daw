//! Calamus's renders for the Python side (`tools/soundlab/subjects/winds-sax/port/`): the
//! tuner, the comparison against `modal_sax.py` and `lab.py listen`. One request per line on
//! stdin, one `ok <path>` (or `err <why>`) per line on stdout, so one process (whose tables are
//! built once) serves a whole run:
//!
//! ```text
//! <inst alto|tenor> <midi> <dyn pp|p|mf|f|ff|0..4> <held s> <out.wav> [key=value ...]
//!   source=unsw|fallback  scale=<x> gamma=<x> level=<dB>   (the tuner's override, all three)
//!   vib=<cents> rate=<Hz> aire=<dB> tail=<s> seed=<n> rate_hz=<session rate> guard=0|1 gdrop gdip ghold gmax ahold asettle ashare
//! ```
//!
//! Each WAV is mono float at the session rate (48 kHz unless `rate_hz`), with the reference's
//! 0.1 s of silence before the note (less the voice's latency), so it lines up with a Python
//! render sample for sample. Beside each, `<out.wav>.guard` holds how many times the register
//! guard acted on the held note (`guard=0`: the guard off, for comparison).
//!
//! cargo run -p cantus-dsp --release --example calamus_render < requests.txt

use cantus_dsp::calamus::bore::tables;
use cantus_dsp::calamus::{velocity_of_dyn, BoreSource, Calamus, Instrument, Settings, LATENCY};
use std::io::{BufRead, Write};

fn dyn_index(s: &str) -> Option<f64> {
    match s {
        "pp" => Some(0.0),
        "p" => Some(1.0),
        "mf" => Some(2.0),
        "f" => Some(3.0),
        "ff" => Some(4.0),
        _ => s.parse::<f64>().ok(),
    }
}

fn render(line: &str) -> Result<String, String> {
    let w: Vec<&str> = line.split_whitespace().collect();
    if w.len() < 5 {
        return Err("want: inst midi dyn held out [k=v...]".into());
    }
    let inst = match w[0] {
        "alto" => Instrument::Alto,
        "tenor" => Instrument::Tenor,
        x => return Err(format!("instrument {x}")),
    };
    let midi: u8 = w[1].parse().map_err(|_| "midi")?;
    let d = dyn_index(w[2]).ok_or("dyn")?;
    let held: f64 = w[3].parse().map_err(|_| "held")?;
    let out = w[4];
    let mut source = BoreSource::Unsw;
    let (mut scale, mut gamma, mut level) = (None, None, None);
    let mut s = Settings::default();
    let mut tail = 0.6;
    let mut seed = 0u32;
    let mut guard = true;
    let mut shape = cantus_dsp::calamus::GuardShape::default();
    let mut accent = (f64::NAN, f64::NAN);
    let mut share = None;
    let mut rate = 48_000.0f32;
    for kv in &w[5..] {
        let (k, v) = kv.split_once('=').ok_or("k=v")?;
        let f = || v.parse::<f64>().map_err(|_| k.to_string());
        match k {
            "source" => {
                source = if v == "fallback" {
                    BoreSource::Fallback
                } else {
                    BoreSource::Unsw
                }
            }
            "scale" => scale = Some(f()?),
            "gamma" => gamma = Some(f()?),
            "level" => level = Some(f()?),
            "vib" => s.vib_cents = f()?,
            "rate" => s.vib_rate = f()?,
            "aire" => s.aire_db = f()?,
            "tail" => tail = f()?,
            "seed" => seed = f()? as u32,
            "guard" => guard = f()? != 0.0,
            "gdrop" => shape.drop_db = f()?,
            "gdip" => shape.dip = f()?,
            "ghold" => shape.hold_s = f()?,
            "gmax" => shape.max_acts = f()? as u32,
            "ahold" => accent.0 = f()?,
            "asettle" => accent.1 = f()?,
            "ashare" => share = Some(f()?),
            "rate_hz" => rate = f()? as f32,
            _ => return Err(format!("unknown {k}")),
        }
    }
    s.instrument = inst;
    s.seed = seed;
    let mut c = Calamus::with_tables(rate, tables(source));
    c.set(&s);
    c.guard_off = !guard;
    if shape != cantus_dsp::calamus::GuardShape::default() {
        c.guard_shape = Some(shape);
    }
    if !accent.0.is_nan() || !accent.1.is_nan() {
        let (h, s) = (
            if accent.0.is_nan() {
                cantus_dsp::calamus::ACCENT_HOLD_S
            } else {
                accent.0
            },
            if accent.1.is_nan() {
                cantus_dsp::calamus::ACCENT_SETTLE_S
            } else {
                accent.1
            },
        );
        c.accent_shape = Some((h, s));
    }
    c.accent_share = share;
    if let (Some(a), Some(b), Some(l)) = (scale, gamma, level) {
        c.tune_override = Some([a, b, l]);
    }
    // the dynamic: an anchor's own velocity, or a place between them
    let vel = if d.fract() == 0.0 {
        velocity_of_dyn(d as usize)
    } else {
        let i = d.floor() as usize;
        let (a, b) = (velocity_of_dyn(i), velocity_of_dyn(i + 1));
        a + (b - a) * d.fract() as f32
    };
    let sr = rate as f64;
    let pre = ((0.1 * sr) as usize).saturating_sub((LATENCY as f64 * sr / 48_000.0) as usize);
    let on = (held * sr) as usize;
    let total = on + ((tail + 0.2) * sr) as usize;
    let mut y = vec![0.0f32; pre];
    let mut l = vec![0.0f32; 64];
    let mut r = vec![0.0f32; 64];
    let mut t = 0usize;
    let mut tel = [0.0f32; cantus_dsp::calamus::tel::LEN];
    let mut acted = 0u32;
    c.note_on(midi, vel, 1);
    while t < total {
        let n = 64
            .min(total - t)
            .min(if t < on { on - t } else { usize::MAX });
        if t == on {
            c.note_off(midi, 1);
        }
        c.process(&mut l[..n], &mut r[..n]);
        if t < on {
            c.telemetry(&mut tel);
            acted = acted.max(tel[cantus_dsp::calamus::tel::GUARD] as u32);
        }
        y.extend_from_slice(&l[..n]);
        t += n;
    }
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: rate as u32,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut wr = hound::WavWriter::create(out, spec).map_err(|e| e.to_string())?;
    for v in &y {
        wr.write_sample(*v).map_err(|e| e.to_string())?;
    }
    wr.finalize().map_err(|e| e.to_string())?;
    // the register guard's acts on the held note, beside the render (the gate reads it)
    std::fs::write(format!("{out}.guard"), acted.to_string()).map_err(|e| e.to_string())?;
    Ok(out.to_string())
}

fn main() {
    let stdin = std::io::stdin();
    let mut so = std::io::stdout();
    for line in stdin.lock().lines() {
        let Ok(line) = line else { break };
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        if line == "quit" {
            break;
        }
        match render(line) {
            Ok(p) => writeln!(so, "ok {p}").ok(),
            Err(e) => writeln!(so, "err {e}").ok(),
        };
        so.flush().ok();
    }
}
