//! Halitus's player alone: its control ticks (the level's breath `r`, the colour's `rl`, the
//! colour's own wander `cw`) every quarter second of a held note, for a range of seeds — the
//! probe that tells a slow change in the level or the colour of a render from the loop's.
//!
//! cargo run -p cantus-dsp --release --example halitus_ticks -- <alto|tenor> <midi> <dyn 0..4> <seconds> <seeds> [nosag]

use cantus_dsp::halitus::bore::tables;
use cantus_dsp::halitus::player::{Articulation, Player, FS_CTRL};
use cantus_dsp::halitus::Instrument;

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
        p.start(0.52, 0.0, 0.0, 4.85, seed, &art);
        let (mut r, mut rl, mut cw) = (vec![], vec![], vec![]);
        for c in 0..n {
            let k = p.tick(&t.breath);
            for i in 0..cantus_dsp::halitus::TICK {
                p.sample(i);
            }
            if c % every == every / 2 {
                r.push(20.0 * (1.0 + k.r).log10());
                rl.push(20.0 * (1.0 + k.rl).log10());
                cw.push(k.cw);
            }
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
