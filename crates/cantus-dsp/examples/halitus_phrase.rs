//! Halitus plays a phrase, for listening against a real take of the same notes (round 25: the
//! owner judges music, not only 3-s cuts). The notes from a text file, one per line:
//!
//! ```text
//! <on s> <off s> <midi> <velocity 0..1>
//! ```
//!
//! A note that starts before the last one's end is slurred (round 25), as the instrument
//! plays a player's legato; one that starts after it is tongued. `slur` (the tools' trials)
//! another slur length, `legato 0` every note tongued.
//! Writes a mono float WAV at 48 kHz, the last note's tail rung out for `tail` s.
//!
//! cargo run -p cantus-dsp --release --example halitus_phrase -- <alto|tenor> <notes.txt> <out.wav> [tail s] [seed] [fine cents] [slur ms] [legato 0|1] [slur loss] [slur dip] [register map 0|1] [guard dB guard ms] [split ring ring-fade ms]
//!
//! `fine` tunes the instrument as the take was tuned (a player a few cents off A 440).

#[path = "halitus_stamp/stamp.rs"]
mod stamp;

use cantus_dsp::halitus::bore::tables;
use cantus_dsp::halitus::{Halitus, Instrument, Settings};

fn main() {
    stamp::announce();
    let a: Vec<String> = std::env::args().collect();
    if a.len() < 4 {
        eprintln!(
            "usage: halitus_phrase <alto|tenor> <notes.txt> <out.wav> [tail s] [seed] [fine cents] [slur ms] [legato 0|1] [slur loss] [slur dip] [register map 0|1] [guard dB guard ms] [split ring ring-fade ms]"
        );
        std::process::exit(2);
    }
    let inst = if a[1] == "tenor" {
        Instrument::Tenor
    } else {
        Instrument::Alto
    };
    let tail: f64 = a.get(4).and_then(|v| v.parse().ok()).unwrap_or(1.5);
    let seed: u32 = a.get(5).and_then(|v| v.parse().ok()).unwrap_or(0);
    let fine_ct: f64 = a.get(6).and_then(|v| v.parse().ok()).unwrap_or(0.0);
    let slur_ms: Option<f64> = a
        .get(7)
        .and_then(|v| v.parse().ok())
        .filter(|v: &f64| *v > 0.0);
    let legato = a.get(8).map(|v| v != "0").unwrap_or(true);
    let slur_loss: Option<f64> = a.get(9).and_then(|v| v.parse().ok());
    let slur_dip: Option<f64> = a.get(10).and_then(|v| v.parse().ok());
    let text = std::fs::read_to_string(&a[2]).expect("read the notes");
    let sr = 48_000.0f64;
    // (frame, on?, midi, velocity, id)
    let mut ev: Vec<(usize, bool, u8, f32, u64)> = Vec::new();
    let mut end = 0usize;
    for (i, line) in text.lines().enumerate() {
        let w: Vec<&str> = line.split_whitespace().collect();
        if w.len() < 4 || w[0].starts_with('#') {
            continue;
        }
        let on: f64 = w[0].parse().expect("on");
        let off: f64 = w[1].parse().expect("off");
        let midi: u8 = w[2].parse().expect("midi");
        let vel: f32 = w[3].parse().expect("velocity");
        let id = i as u64 + 1;
        ev.push(((on * sr) as usize, true, midi, vel, id));
        ev.push(((off * sr) as usize, false, midi, vel, id));
        end = end.max((off * sr) as usize);
    }
    // at one frame, the note-off before the next note-on
    ev.sort_by_key(|e| (e.0, e.1));
    let total = end + (tail * sr) as usize;
    let s = Settings {
        instrument: inst,
        seed,
        fine_ct,
        legato,
        ..Settings::default()
    };
    let mut c = Halitus::with_tables(sr as f32, tables());
    c.set(&s);
    // round 25 part 5: the register key's mode map off (`0`), for the tools' comparison
    c.register_map_off = a.get(11).is_some_and(|v| v == "0");
    // and another guard: headroom dB, length ms (0: none)
    if let (Some(h), Some(l)) = (
        a.get(12).and_then(|v| v.parse::<f64>().ok()),
        a.get(13).and_then(|v| v.parse::<f64>().ok()),
    ) {
        c.lim_trial = Some((h, (l / 1000.0 * sr) as i64));
    }
    // and another handover: split, ring, ring fade (ms)
    let ms = |i: usize| a.get(i).and_then(|v| v.parse::<f64>().ok());
    if let (Some(sp), Some(rg), Some(rf)) = (ms(14), ms(15), ms(16)) {
        let n = |v: f64| ((v / 1000.0 * sr) as i64).max(1);
        c.hand_trial = Some((n(sp), n(rg), n(rf)));
    }
    c.slur_override = match (slur_ms, slur_loss, slur_dip) {
        (None, None, None) => None,
        (m, l, d) => Some((
            m.unwrap_or(cantus_dsp::halitus::data::SLUR_MS[inst.index()]),
            l.unwrap_or(cantus_dsp::halitus::data::SLUR_LOSS[inst.index()]),
            d.unwrap_or(cantus_dsp::halitus::data::SLUR_DIP[inst.index()]),
        )),
    };
    let (mut l, mut r) = (vec![0.0f32; 64], vec![0.0f32; 64]);
    let mut y = Vec::with_capacity(total);
    let (mut t, mut next) = (0usize, 0usize);
    while t < total {
        while next < ev.len() && ev[next].0 <= t {
            let (_, on, midi, vel, id) = ev[next];
            if on {
                c.note_on(midi, vel, id);
            } else {
                c.note_off(midi, id);
            }
            next += 1;
        }
        let mut n = 64.min(total - t);
        if next < ev.len() {
            n = n.min(ev[next].0.saturating_sub(t).max(1));
        }
        c.process(&mut l[..n], &mut r[..n]);
        y.extend_from_slice(&l[..n]);
        t += n;
    }
    let spec = hound::WavSpec {
        channels: 1,
        sample_rate: sr as u32,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    };
    let mut wr = hound::WavWriter::create(&a[3], spec).expect("create the WAV");
    for v in &y {
        wr.write_sample(*v).expect("write");
    }
    wr.finalize().expect("finish the WAV");
}
