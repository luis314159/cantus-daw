//! r51:tympanum-knobs — Tympanum's knobs for the ear (ADR 0200): one piece struck again and
//! again at one strength, through the very `Unit` a song plays, at three positions of a
//! control — its low end, today's (a new kit's default) and its high end — soft and hard: six
//! short WAVs, level-matched per strength (the today render's RMS; each gain printed).
//!
//! ```text
//! cargo run -p cantus-engine --example tympanum_knobs -- <out_dir> <control> [kit] [model] [key]
//! ```
//!
//! `control` is `spread` (0 · 0.24 · 1) or `wires` (0 · 1 · 2); `kit` `studio` (default) or
//! `jazz`; `model` 1 (default), 2 or 3; `key` the piece's General MIDI key (38, the snare).
//! Files: `<control>-<low|today|high>-<soft|hard>.wav`, 48 kHz float, stereo.

use cantus_core::inst::tympanum::KIT_KEY;
use cantus_core::{InstrumentKind, NativeSpec};
use cantus_engine::inst::tympanum::{cache, Unit};
use cantus_engine::inst::{InstrumentUnit, NoteOn};
use std::path::PathBuf;

const RATE: usize = 48_000;
/// Eight strokes, 0.375 s apart (eighths at 80 BPM), and a second's ring.
const HITS: usize = 8;
const GAP: usize = 18_000;

fn piece_of(kit: &str, key: u8) -> Option<u16> {
    let def = cantus_core::inst::tympanum_kit::modelled_kit(kit)?;
    def.pieces
        .iter()
        .find(|p| p.articulations.iter().any(|a| a.key == key))
        .map(|p| p.index)
}

fn render(kit: &str, model: f32, key: u8, vel: u8, keyv: (&str, f32)) -> (Vec<f32>, Vec<f32>) {
    cache::warm_modelled(kit);
    let mut s = NativeSpec::new(InstrumentKind::AcousticDrums);
    s.set_text(KIT_KEY, Some(format!("model:{kit}"))).unwrap();
    s.set("model", model);
    s.set(keyv.0, keyv.1);
    let mut u = Unit::new(RATE as f32);
    u.configure(&s, &[]);
    let n = HITS * GAP + RATE;
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    let mut at = 0;
    for h in 0..HITS {
        let start = h * GAP;
        if start > at {
            u.process(&mut l[at..start], &mut r[at..start]);
            at = start;
        }
        u.note_on_seq(
            NoteOn {
                key,
                velocity: f32::from(vel) / 127.0,
                id: h as u64 + 1,
                channel: 9,
            },
            h as u32,
        );
    }
    u.process(&mut l[at..], &mut r[at..]);
    (l, r)
}

fn rms(l: &[f32], r: &[f32]) -> f64 {
    let e: f64 = l
        .iter()
        .chain(r)
        .map(|x| f64::from(*x) * f64::from(*x))
        .sum();
    (e / (l.len() + r.len()) as f64).sqrt()
}

fn write(path: &PathBuf, l: &[f32], r: &[f32], gain: f32) {
    let spec = hound::WavSpec {
        channels: 2,
        sample_rate: RATE as u32,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut w = hound::WavWriter::create(path, spec).expect("wav");
    for (a, b) in l.iter().zip(r) {
        w.write_sample(a * gain).unwrap();
        w.write_sample(b * gain).unwrap();
    }
    w.finalize().unwrap();
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let out = PathBuf::from(args.first().expect("out_dir"));
    let control = args.get(1).map_or("spread", String::as_str);
    let kit = args.get(2).map_or("studio", String::as_str);
    let model: f32 = args.get(3).map_or(1.0, |m| m.parse().expect("model"));
    let key: u8 = args.get(4).map_or(38, |k| k.parse().expect("key"));
    std::fs::create_dir_all(&out).unwrap();
    let piece = piece_of(kit, key).expect("a piece on that key");
    let (field, points) = match control {
        "spread" => ("spread", [0.0f32, cantus_core::inst::tympanum::SPREAD, 1.0]),
        "wires" => ("wires", [0.0f32, 1.0, 2.0]),
        other => panic!("no control {other}"),
    };
    let k = format!("p{piece}.{field}");
    for (strength, vel) in [("soft", 45u8), ("hard", 115)] {
        let renders: Vec<_> = points
            .iter()
            .map(|v| render(kit, model, key, vel, (&k, *v)))
            .collect();
        let target = rms(&renders[1].0, &renders[1].1);
        for ((name, v), (l, r)) in ["low", "today", "high"].iter().zip(points).zip(&renders) {
            let g = (target / rms(l, r).max(1e-12)) as f32;
            let file = out.join(format!("{control}-{name}-{strength}.wav"));
            write(&file, l, r, g);
            println!(
                "{} — {k} = {v}, velocity {vel}, level-matched by {:+.2} dB",
                file.display(),
                20.0 * cantus_dsp::math::log10(f64::from(g))
            );
        }
    }
}
