//! Halitus's reed loop laid bare, for the comparison with the reference (round 11): one note's
//! loop inputs and its mouthpiece pressure at the loop's rate, sample by sample, as the voice
//! makes them (the player's ticks, the detune per tick, the tuning table's breath), without the
//! register guard, the decimation or the radiation. The Python side feeds the same inputs to
//! `modal_sax.loop` and compares (`docs/round51/sax.md`, *Round 11*).
//!
//! cargo run -p cantus-dsp --release --example halitus_trace -- <alto|tenor> <midi> <dyn 0..4> <seconds> <seed> <out.bin> [scale=x] [gamma=x] [push=x]
//!
//! The seed is a render's `seed=` (the unit's note seed for key `midi`, id 1). The file, little
//! endian: u32 n, u32 modes; f64 w[modes] (voiced and scaled), q[modes], c[modes], d, gamma;
//! then f64 arrays of n: g, push, zeta, noise, tongue, detune ratio, p.

use cantus_dsp::halitus::bore::tables;
use cantus_dsp::halitus::player::{Articulation, Player};
use cantus_dsp::halitus::reed::Reed;
use cantus_dsp::halitus::voice::by_dynamic_start;
use cantus_dsp::halitus::{Instrument, SR_LOOP, TICK};
use cantus_dsp::math;
use std::io::Write;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let inst = if a[1] == "tenor" {
        Instrument::Tenor
    } else {
        Instrument::Alto
    };
    let midi: u8 = a[2].parse().unwrap();
    let d: f64 = a[3].parse().unwrap();
    let secs: f64 = a[4].parse().unwrap();
    let seed: u64 = a[5].parse().unwrap();
    let out = &a[6];
    let kv = |k: &str| {
        a.iter()
            .find_map(|x| x.strip_prefix(&format!("{k}=")))
            .map(|v| v.parse::<f64>().unwrap())
    };
    let t = tables();
    let note = t.inst(inst).note(midi);
    let bd = by_dynamic_start(note, inst, d);
    let scale = kv("scale").unwrap_or(bd.scale);
    let gamma = kv("gamma").unwrap_or(bd.gamma);
    let w: Vec<f64> = note.w.iter().map(|x| x * scale).collect();
    let m = w.len().min(cantus_dsp::halitus::reed::MAX_MODES);
    let (q, c) = (&note.data.q[..m], &note.c[..m]);
    let mut reed = Reed::new(SR_LOOP);
    reed.load(&w[..m], q, c, note.data.d);
    let (wr_hz, qr, tau) = note.data.reed;
    reed.set_reed(wr_hz, qr, tau);
    let art = Articulation::of(inst, midi, d);
    let mut p = Player::new();
    // the render's note seed (`unit::note_seed`, key `midi`, id 1)
    let s = {
        let mut z = seed << 40 ^ (midi as u64) << 32 ^ 0x9E37_79B9_7F4A_7C15u64;
        z ^= z >> 31;
        z = z.wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z ^ (z >> 29)
    };
    p.start(gamma, 0.0, 0.0, 4.85, s, &art);
    if let Some(x) = kv("push") {
        p.set_push(x);
    }
    let ticks = (secs * SR_LOOP) as usize / TICK;
    let n = ticks * TICK;
    let mut cols: Vec<Vec<f64>> = (0..7).map(|_| Vec::with_capacity(n)).collect();
    for _ in 0..ticks {
        let k = p.tick(&t.breath);
        let ratio = math::exp2(k.cents / 1200.0);
        reed.detune(ratio);
        for i in 0..TICK {
            let (g, push, z, nz, tg) = p.sample(i);
            let pm = reed.step(g, push, z, nz, tg);
            for (col, v) in cols.iter_mut().zip([g, push, z, nz, tg, ratio, pm]) {
                col.push(v);
            }
        }
    }
    let mut b = Vec::with_capacity(8 + 8 * (3 * m + 2 + 7 * n));
    b.extend_from_slice(&(n as u32).to_le_bytes());
    b.extend_from_slice(&(m as u32).to_le_bytes());
    for v in w[..m].iter().chain(q).chain(c) {
        b.extend_from_slice(&v.to_le_bytes());
    }
    b.extend_from_slice(&note.data.d.to_le_bytes());
    b.extend_from_slice(&gamma.to_le_bytes());
    for col in &cols {
        for v in col {
            b.extend_from_slice(&v.to_le_bytes());
        }
    }
    std::fs::File::create(out).unwrap().write_all(&b).unwrap();
    println!(
        "wrote {out}: {n} samples, {m} modes, scale {scale:.6}, gamma {gamma:.6}, push {:.3}",
        art.push
    );
}
