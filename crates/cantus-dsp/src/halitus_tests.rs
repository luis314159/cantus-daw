//! Halitus's DSP tests: the data, the loop against the Python, the voice's pitch and octave.

use super::bore::{modes, rad_h, tables};
use super::reed::MAX_MODES;
use super::voice::MAX_SHELVES;
use super::*;

#[test]
fn every_note_has_its_data_and_fits_the_voice() {
    for inst in Instrument::ALL {
        let (lo, hi) = inst.range();
        let notes = inst.notes();
        assert_eq!(notes.len(), (hi - lo + 1) as usize);
        for (i, n) in notes.iter().enumerate() {
            assert_eq!(n.midi, lo + i as u8);
            assert!(
                n.w.len() <= MAX_MODES,
                "{inst:?} {} has {} modes",
                n.midi,
                n.w.len()
            );
            assert_eq!(n.w.len(), n.q.len());
            assert_eq!(n.w.len(), n.c.len());
            assert!(n.shelf.pos.len() <= MAX_SHELVES);
            assert_eq!(n.shelf.gains.len(), n.shelf.pos.len() * data::DS_GRID.len());
            let (norm, h) = rad_h(inst, n.midi).expect("radiation");
            assert_eq!(h.len(), data::NFIR / 2 + 1);
            assert!(norm > 0.0);
            for s in BoreSource::ALL {
                let (w, c) = modes(inst, n, s);
                assert_eq!(w.len(), n.w.len());
                assert!(c.iter().all(|v| *v >= 0.0));
            }
        }
    }
}

#[test]
fn the_unsw_constants_live_in_one_place_and_the_fallback_has_none() {
    assert_eq!(BoreSource::Unsw.voice_top(), (1014.0, 760.0));
    assert_eq!(BoreSource::Unsw.first_db(), 1.3);
    assert_eq!(BoreSource::Fallback.voice_top(), (2500.0, 2500.0));
    assert_eq!(BoreSource::Fallback.first_db(), 0.0);
    // the fallback's modes differ from v15's only where the voicing or the balance reach
    let n = &Instrument::Alto.notes()[56 - 49];
    let (wu, cu) = modes(Instrument::Alto, n, BoreSource::Unsw);
    let (wf, cf) = modes(Instrument::Alto, n, BoreSource::Fallback);
    assert_ne!(wu, wf);
    assert!(
        (cu[n.i_note as usize] / cf[n.i_note as usize] - crate::math::powf(10.0, 1.3 / 20.0)).abs()
            < 1e-12
    );
}

#[test]
fn the_tables_build() {
    let t = tables(BoreSource::SHIPPED);
    assert_eq!(t.inst(Instrument::Alto).notes.len(), 32);
    assert_eq!(t.inst(Instrument::Tenor).notes.len(), 32);
    assert!(t.breath.release_ticks() > 0);
}

/// The Python loop's output on closed-form inputs (`port/loop_ref.py`, with v18's tongue push
/// on the reed): P at 96 kHz and
/// `resample_poly`'s decimation of it.
fn loop_ref() -> (Vec<f64>, Vec<f64>) {
    let b = include_bytes!("halitus_loop_ref.bin");
    let n = u32::from_le_bytes(b[..4].try_into().unwrap()) as usize;
    let f = |i: usize| f64::from_le_bytes(b[4 + 8 * i..12 + 8 * i].try_into().unwrap());
    let p = (0..n).map(f).collect();
    let pm = (0..n / 2).map(|i| f(n + i)).collect();
    (p, pm)
}

#[test]
fn the_loop_and_the_decimation_reproduce_the_python_within_1e_9() {
    use super::reed::{Decimator, Reed};
    use crate::math;
    let (p_ref, pm_ref) = loop_ref();
    let n = p_ref.len();
    let note = &Instrument::Alto.notes()[61 - 49];
    let (w, c) = modes(Instrument::Alto, note, BoreSource::Unsw);
    let scale = note.f / note.f_mode;
    let w: Vec<f64> = w.iter().map(|x| x * scale).collect();
    let mut reed = Reed::new(96_000.0);
    reed.load(&w, note.q, &c, note.d);
    let mut dec = Decimator::default();
    let tau = std::f64::consts::TAU;
    let mut p = vec![0.0; n];
    for (i, pi) in p.iter_mut().enumerate() {
        let t = i as f64 / 96_000.0;
        if i % 32 == 0 {
            reed.detune(math::exp2(5.0 * math::sin(tau * 5.0 * t) / 1200.0));
        }
        let g = 0.52 * (i as f64 / 2400.0).min(1.0) * (1.0 + 0.01 * math::sin(tau * 3.0 * t));
        let z = 0.4 * (1.0 + 0.01 * math::sin(tau * 2.0 * t));
        let nz = 0.01 * math::sin(tau * 997.0 * t);
        let open = ((i as f64 - 960.0) / 384.0).clamp(0.0, 1.0);
        let tg = 0.03 + 0.97 * open;
        let push = 2.0 * (1.0 - open);
        *pi = reed.step(g, push, z, nz, tg);
    }
    let worst = p
        .iter()
        .zip(&p_ref)
        .map(|(a, b)| (a - b).abs())
        .fold(0.0, f64::max);
    let peak = p_ref.iter().fold(0.0f64, |m, v| m.max(v.abs()));
    assert!(peak > 0.1, "the reference sounds ({peak})");
    eprintln!("loop vs Python: worst {worst:e} (peak {peak})");
    assert!(worst < 1e-9, "the loop is {worst:e} from the Python's");
    // the decimation, causal: output j is the reference's j - LATENCY
    let mut worst_d = 0.0f64;
    for j in 0..n / 2 {
        let y = dec.push2(p[2 * j], p[2 * j + 1]);
        if j >= LATENCY {
            worst_d = worst_d.max((y - pm_ref[j - LATENCY]).abs());
        }
    }
    eprintln!("decimation vs resample_poly: worst {worst_d:e}");
    assert!(
        worst_d < 1e-9,
        "the decimation is {worst_d:e} from resample_poly's"
    );
}

#[test]
fn round_four_terms_follow_the_register_and_the_dynamic() {
    use super::player::Articulation;
    let a = |inst, midi, d| Articulation::of(inst, midi, d);
    // v16: the alto's loud turbulence −6 dB from MIDI 66 up, none at 61 and under, straight
    // between; nothing at mf and under, nothing on the tenor
    assert_eq!(a(Instrument::Alto, 68, 4.0).trim_db, -6.0);
    assert_eq!(a(Instrument::Alto, 61, 4.0).trim_db, 0.0);
    assert!((a(Instrument::Alto, 63, 3.0).trim_db + 2.4).abs() < 1e-12);
    assert_eq!(a(Instrument::Alto, 68, 2.0).trim_db, 0.0);
    assert!((a(Instrument::Alto, 68, 2.5).trim_db + 3.0).abs() < 1e-12);
    assert_eq!(a(Instrument::Tenor, 70, 4.0).trim_db, 0.0);
    // v18: the push at f and ff only, interpolated between mf and f
    assert_eq!(a(Instrument::Tenor, 50, 3.0).push, 2.0);
    assert_eq!(a(Instrument::Alto, 61, 2.0).push, 0.0);
    assert!((a(Instrument::Alto, 61, 2.25).push - 0.5).abs() < 1e-12);
    // v18: the alto's low accent, +3 dB at MIDI 58 and under, gone by 61, at f/ff only
    assert_eq!(a(Instrument::Alto, 56, 4.0).accent_db, 3.0);
    assert!((a(Instrument::Alto, 60, 4.0).accent_db - 1.0).abs() < 1e-12);
    assert_eq!(a(Instrument::Alto, 61, 4.0).accent_db, 0.0);
    assert_eq!(a(Instrument::Alto, 56, 2.0).accent_db, 0.0);
    assert_eq!(a(Instrument::Tenor, 46, 4.0).accent_db, 0.0);
}

#[test]
fn the_drift_is_slow_and_of_unit_deviation() {
    use super::noise::BandNoise;
    use super::player::FS_DRIFT;
    // v20's drift: unit-deviation noise under 0.15 Hz at 100 Hz (the reference's own rate)
    assert_eq!(FS_DRIFT, 100.0);
    let mut d = BandNoise::slow(data::DRIFT_HZ, FS_DRIFT);
    let mut var = 0.0;
    let mut step = 0.0;
    let mut last = 0.0;
    let seeds = 40u64;
    let n = 20_000;
    for s in 0..seeds {
        d.seed(1000 + s);
        for _ in 0..1000 {
            last = d.next();
        }
        for _ in 0..n {
            let x = d.next();
            var += x * x;
            step += (x - last) * (x - last);
            last = x;
        }
    }
    let sd = (var / (seeds as f64 * n as f64)).sqrt();
    let rms_step = (step / (seeds as f64 * n as f64)).sqrt();
    assert!((sd - 1.0).abs() < 0.1, "the drift's deviation {sd}");
    // a 0.15 Hz noise moves a hundredth of its deviation from one 10 ms step to the next
    assert!(rms_step < 0.02, "the drift steps {rms_step} a step");
}
