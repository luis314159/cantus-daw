//! Halitus's player alone: its control ticks (the level's breath `r`, the colour's `rl`, the
//! colour's own wander `cw`) every quarter second of a held note, for a range of seeds — the
//! probe that tells a slow change in the level or the colour of a render from the loop's.
//!
//! cargo run -p cantus-dsp --release --example halitus_ticks -- <alto|tenor> <midi> <dyn 0..4> <seconds> <seeds> [nosag] [noteseed] [stats]

use cantus_dsp::halitus::bore::tables;
use cantus_dsp::halitus::player::{Articulation, Player, FS_CTRL};
use cantus_dsp::halitus::Instrument;
use cantus_dsp::math;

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
    let seeds: u64 = a[5].parse().unwrap();
    let sag = !a.iter().any(|x| x == "nosag");
    let t = tables();
    let art = Articulation::of(inst, midi, d);
    let every = (0.25 * FS_CTRL) as usize;
    let n = (secs * FS_CTRL) as usize;
    for seed in 0..seeds {
        let mut p = Player::new();
        p.sag = sag;
        // `noteseed`: the seed a render's `seed=` gives the note (the unit's `note_seed`, key
        // and id 1), so a tick here is the render's tick
        let s = if a.iter().any(|x| x == "noteseed") {
            let mut z = seed << 40 ^ (midi as u64) << 32 ^ 0x9E37_79B9_7F4A_7C15u64;
            z ^= z >> 31;
            z = z.wrapping_mul(0xBF58_476D_1CE4_E5B9);
            z ^ (z >> 29)
        } else {
            seed
        };
        p.start(0.52, 0.0, 0.0, 4.85, s, &art);
        let (mut r, mut rl, mut cw) = (vec![], vec![], vec![]);
        let mut cw_all = Vec::with_capacity(n);
        for c in 0..n {
            let k = p.tick(&t.breath);
            cw_all.push(k.cw);
            for i in 0..cantus_dsp::halitus::TICK {
                p.sample(i);
            }
            if c % every == every / 2 {
                r.push(20.0 * math::log10(1.0 + k.r));
                rl.push(20.0 * math::log10(1.0 + k.rl));
                cw.push(k.cw);
            }
        }
        if a.iter().any(|x| x == "stats") {
            // the colour's wander over the whole run: its rms, and the rms of its 1 s means
            let all: Vec<f64> = cw_all.clone();
            let rms = (all.iter().map(|x| x * x).sum::<f64>() / all.len() as f64).sqrt();
            let per = FS_CTRL as usize;
            let means: Vec<f64> = all
                .chunks(per)
                .map(|c| c.iter().sum::<f64>() / c.len() as f64)
                .collect();
            let mr = (means.iter().map(|x| x * x).sum::<f64>() / means.len() as f64).sqrt();
            println!(
                "seed {seed} cw rms {rms:.3} (want {:.3}), 1 s means rms {mr:.3}",
                (art.colour_fast * art.colour_fast + art.colour_slow * art.colour_slow).sqrt()
            );
            continue;
        }
        let f = |v: &[f64]| {
            v.iter()
                .map(|x| format!("{x:+5.2}"))
                .collect::<Vec<_>>()
                .join(" ")
        };
        println!("seed {seed} r(dB)  {}", f(&r));
        println!("seed {seed} rl(dB) {}", f(&rl));
        println!("seed {seed} cw     {}", f(&cw));
    }
}
