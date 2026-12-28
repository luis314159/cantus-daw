//! Round 29b: the dynamics keep their order at every note. DSP 52's first build put the alto's
//! mf at 72-77 on the loudness law while its p and f there sat under it, and mf came out louder
//! than f at four notes with every other gate green. Here every semitone of both saxophones is
//! played held at p, mf and f (velocities 48, 64, 88) on the instrument as a user plays it, and
//! its held loudness read through BS.1770's K-weighting (0.4-1.2 s): mf must be over p and f
//! over mf, each step inside what the takes show.
//!
//! The bounds come from one session each (one player, one desk, one gain): Weresax's alto p to f
//! spans 1.5-6.0 dB, TinySOL's mf to ff 3.7-11.3 and pp to mf 3.1-17.9, so one step of the law's
//! (p to mf, mf to f) is at least half the smallest span and at most half the largest:
//! 0.75-9 dB (`rust-work/r25/tools/levelpass29.py`).

use super::*;
use crate::terminus::loudness::KWeighting;

const RATE: f32 = 48_000.0;
const STEP_MIN_DB: f64 = 0.75;
const STEP_MAX_DB: f64 = 9.0;

fn held_lufs(inst: Instrument, midi: u8, velocity: f32) -> f64 {
    let mut c = Halitus::new(RATE);
    c.set(&Settings {
        instrument: inst,
        seed: 1,
        ..Settings::default()
    });
    let n = (1.2 * RATE as f64) as usize;
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    let mut at = 0;
    while at < n {
        if at == 0 {
            c.note_on(midi, velocity, 1);
        }
        let end = (at + 64).min(n);
        c.process(&mut l[at..end], &mut r[at..end]);
        at = end;
    }
    let mut k = KWeighting::new(RATE);
    let from = (0.4 * RATE as f64) as usize;
    let mut sum = 0.0;
    for (i, &x) in l.iter().enumerate() {
        let y = k.tick(x as f64);
        if i >= from {
            sum += y * y;
        }
    }
    -0.691 + 10.0 * crate::math::log10(sum / (n - from) as f64 + 1e-30)
}

#[test]
fn every_note_is_louder_at_mf_than_at_p_and_at_f_than_at_mf() {
    let mut bad = Vec::new();
    for inst in [Instrument::Alto, Instrument::Tenor] {
        let (lo, hi) = inst.range();
        for midi in lo..=hi {
            let [p, mf, f] = [48.0f32, 64.0, 88.0].map(|v| held_lufs(inst, midi, v / 127.0));
            for (name, step) in [("p to mf", mf - p), ("mf to f", f - mf)] {
                if !(STEP_MIN_DB..=STEP_MAX_DB).contains(&step) {
                    bad.push(format!("{inst:?} {midi} {name} {step:+.2} dB (p {p:.1}, mf {mf:.1}, f {f:.1} LUFS)"));
                }
            }
        }
    }
    assert!(
        bad.is_empty(),
        "steps outside {STEP_MIN_DB}-{STEP_MAX_DB} dB:\n{}",
        bad.join("\n")
    );
}
