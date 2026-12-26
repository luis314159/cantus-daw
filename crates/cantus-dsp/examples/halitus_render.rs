//! Halitus's renders for the Python side (`tools/soundlab/subjects/winds-sax/port/`): the
//! tuner, the comparison against `modal_sax.py` and `lab.py listen`. One request per line on
//! stdin, one `ok <path>` (or `err <why>`) per line on stdout, so one process (whose tables are
//! built once) serves a whole run:
//!
//! ```text
//! <inst alto|tenor> <midi> <dyn pp|p|mf|f|ff|0..4> <held s> <out.wav> [key=value ...]
//!   scale=<x> gamma=<x> level=<dB> [held=<dB> piv=<oct>]   (the tuner's override: the first
//!   three together; the held level and the pivot default to none and 0)
//!   vib=<cents> rate=<Hz> aire=<dB> tail=<s> seed=<n> rate_hz=<session rate> guard=0|1 gdrop gdip ghold gmax
//!   sag=0|1 leak=0|1   (v24's sag and v23's leak; off for the tuner's breath search)
//!   push=<x>           (the tongue's push, a trial's)
//!   vtilt=<x>          (the vibrato's colour tilt, a trial's; with vib=)
//!   vam=<dB> vamph=<deg> (the vibrato's level swing per 10 cents and its phase, a trial's)
//!   out=0|1            (round 30: 0, the default, takes the instrument's `OUTPUT_DB` back, so the
//!                       tools read the voice on its loudness law, the bits of DSP 49's renders;
//!                       1: the instrument as it is heard)
//! ```
//!
//! Each WAV is mono float at the session rate (48 kHz unless `rate_hz`), with the reference's
//! 0.1 s of silence before the note (less the voice's latency), so it lines up with a Python
//! render sample for sample. Beside each, `<out.wav>.guard` holds how many times the register
//! guard acted on the held note (`guard=0`: the guard off, for comparison), and (round 31)
//! `<out.wav>.info` the tube's scale, its move in cents, the mode the note sounds on (the one whose
//! frequency times the scale lies nearest the note) and the fingering's own mode and register.
//!
//! cargo run -p cantus-dsp --release --example halitus_render < requests.txt

#[path = "halitus_stamp/stamp.rs"]
mod stamp;

use cantus_dsp::halitus::bore::tables;
use cantus_dsp::halitus::{velocity_of_dyn, Halitus, Instrument, Settings, LATENCY};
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
    let (mut scale, mut gamma, mut level) = (None, None, None);
    let (mut held_db, mut piv) = (-200.0, 0.0);
    let (mut sag, mut leak) = (true, true);
    let mut s = Settings::default();
    // v27's release reaches -70 dB 1.0-1.4 s after the note-off
    let mut tail = 1.5;
    let mut seed = 0u32;
    let mut guard = true;
    let mut shape = cantus_dsp::halitus::GuardShape::default();
    let mut rate = 48_000.0f32;
    let mut push = None;
    let mut vtilt = None;
    let mut vam: Option<(f64, f64)> = None;
    let mut heard = false;
    for kv in &w[5..] {
        let (k, v) = kv.split_once('=').ok_or("k=v")?;
        let f = || v.parse::<f64>().map_err(|_| k.to_string());
        match k {
            "scale" => scale = Some(f()?),
            "gamma" => gamma = Some(f()?),
            "level" => level = Some(f()?),
            "held" => held_db = f()?,
            "piv" => piv = f()?,
            "sag" => sag = f()? != 0.0,
            "leak" => leak = f()? != 0.0,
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
            "push" => push = Some(f()?),
            "vtilt" => vtilt = Some(f()?),
            "vam" => vam = Some((f()?, vam.map_or(180.0, |a| a.1))),
            "vamph" => vam = Some((vam.map_or(0.0, |a| a.0), f()?)),
            "out" => heard = f()? != 0.0,
            "rate_hz" => rate = f()? as f32,
            _ => return Err(format!("unknown {k}")),
        }
    }
    s.instrument = inst;
    s.seed = seed;
    if !heard {
        s.gain_db = -cantus_dsp::halitus::data::OUTPUT_DB;
    }
    let mut c = Halitus::with_tables(rate, tables());
    c.set(&s);
    c.guard_off = !guard;
    c.sag_off = !sag;
    c.leak_off = !leak;
    c.push_override = push;
    c.vib_tilt_override = vtilt;
    c.vib_am_override = vam;
    if shape != cantus_dsp::halitus::GuardShape::default() {
        c.guard_shape = Some(shape);
    }
    if let (Some(a), Some(b), Some(l)) = (scale, gamma, level) {
        c.tune_override = Some([a, b, l, held_db, piv]);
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
    let mut tel = [0.0f32; cantus_dsp::halitus::tel::LEN];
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
            acted = acted.max(tel[cantus_dsp::halitus::tel::GUARD] as u32);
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
    // round 31: the tube's scale and the mode it sounds on, beside the render (every reading
    // can tell a note played on another register, the oboe's D5's fault)
    let tb = tables();
    let note = tb.inst(inst).note(midi);
    let sc = match c.tune_override {
        Some(o) => o[0],
        None => cantus_dsp::halitus::voice::by_dynamic(note, inst, d).scale,
    };
    let nd = note.data;
    let f = nd.f * cantus_dsp::math::exp2(s.fine_ct / 1200.0);
    let mode = (0..nd.w.len())
        .min_by(|&a, &b| {
            let da = cantus_dsp::math::ln(nd.w[a] / std::f64::consts::TAU * sc / f).abs();
            let db = cantus_dsp::math::ln(nd.w[b] / std::f64::consts::TAU * sc / f).abs();
            da.total_cmp(&db)
        })
        .unwrap_or(0);
    std::fs::write(
        format!("{out}.info"),
        format!(
            "{{\"scale\": {sc}, \"tube_cents\": {:.2}, \"mode\": {}, \"fingering_mode\": {}, \"register\": {}}}",
            1200.0 * cantus_dsp::math::log2(sc),
            mode + 1,
            nd.i_note + 1,
            nd.register
        ),
    )
    .map_err(|e| e.to_string())?;
    Ok(out.to_string())
}

fn main() {
    stamp::announce();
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
