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
            let (w, c) = modes(inst, n);
            assert_eq!(w.len(), n.w.len());
            assert!(c.iter().all(|v| *v >= 0.0));
        }
    }
}

#[test]
fn the_bore_is_voiced_by_v25s_free_constants_per_instrument() {
    // v25: fitted to the free takes alone (no number from UNSW's data)
    assert_eq!(data::VOICE_TOP, [1025.0, 760.0]);
    assert_eq!(data::FIRST_DB, [2.0, 1.3]);
    for (inst, midi) in [(Instrument::Alto, 56u8), (Instrument::Tenor, 50)] {
        let n = &inst.notes()[(midi - inst.range().0) as usize];
        assert_eq!(n.register, 1);
        let (_, c) = modes(inst, n);
        let i = n.i_note as usize;
        let want = crate::math::powf(10.0, data::FIRST_DB[inst.index()] / 20.0);
        assert!((c[i] / n.c[i] - want).abs() < 1e-12, "{inst:?} {midi}");
        // the other modes keep their weights
        assert!(c
            .iter()
            .zip(n.c)
            .enumerate()
            .all(|(j, (a, b))| j == i || a == b));
    }
}

#[test]
fn the_tables_build() {
    let t = tables();
    assert_eq!(t.inst(Instrument::Alto).notes.len(), 32);
    assert_eq!(t.inst(Instrument::Tenor).notes.len(), 32);
    for k in 0..3 {
        assert!(t.breath.release_ticks(k) > 0);
    }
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
    let (w, c) = modes(Instrument::Alto, note);
    let scale = note.f / note.f_mode;
    let w: Vec<f64> = w.iter().map(|x| x * scale).collect();
    let mut reed = Reed::new(96_000.0);
    reed.load(&w, note.q, &c, note.d);
    let (wr_hz, qr, tau) = note.reed;
    reed.set_reed(wr_hz, qr, tau);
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
    // v16's share of the turbulence's trim: v22's per-note dB taken out (as interpolated)
    let v16 = |inst: Instrument, midi: u8, d: f64| {
        let i = (d.floor() as usize).min(3);
        let f = d - i as f64;
        let (n0, n1) = (
            inst.terms(midi, i).noise_db,
            inst.terms(midi, i + 1).noise_db,
        );
        a(inst, midi, d).trim_db - (n0 + (n1 - n0) * f)
    };
    // v16: the alto's loud turbulence −6 dB from MIDI 66 up, none at 61 and under, straight
    // between; nothing at mf and under, nothing on the tenor
    assert!((v16(Instrument::Alto, 68, 4.0) + 6.0).abs() < 1e-12);
    assert!(v16(Instrument::Alto, 61, 4.0).abs() < 1e-12);
    assert!((v16(Instrument::Alto, 63, 3.0) + 2.4).abs() < 1e-12);
    assert!(v16(Instrument::Alto, 68, 2.0).abs() < 1e-12);
    assert!((v16(Instrument::Alto, 68, 2.5) + 3.0).abs() < 1e-12);
    assert!(v16(Instrument::Tenor, 70, 4.0).abs() < 1e-12);
    // v18's push, at every dynamic since v35 (round 8: a tongued attack at any; tenor B-flat 2
    // and C4 pp rose in 190-280 ms without it); round 6's low notes' push (the larger of it and
    // the dynamic's) is under it everywhere now
    assert_eq!(data::TONGUE_PUSH, [2.0; 5]);
    for d in [0.0, 1.0, 2.0, 2.25, 3.0, 4.0] {
        assert_eq!(a(Instrument::Alto, 61, d).push, 2.0);
        assert_eq!(a(Instrument::Tenor, 70, d).push, 2.0);
        assert_eq!(a(Instrument::Tenor, 44, d).push, 2.0);
    }
    // v18: the alto's low accent, +3 dB at MIDI 58 and under, gone by 61, at mf (v35), f, ff
    assert_eq!(a(Instrument::Alto, 56, 4.0).accent_db, 3.0);
    assert!((a(Instrument::Alto, 60, 4.0).accent_db - 1.0).abs() < 1e-12);
    assert_eq!(a(Instrument::Alto, 61, 4.0).accent_db, 0.0);
    assert_eq!(a(Instrument::Alto, 56, 2.0).accent_db, 3.0);
    assert_eq!(a(Instrument::Alto, 56, 1.0).accent_db, 0.0);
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

#[test]
fn round_five_terms_are_the_references_tables() {
    use super::player::Articulation;
    let t = |inst: Instrument, midi, d| *inst.terms(midi, d);
    let al = Instrument::Alto;
    let te = Instrument::Tenor;
    // v21: the soft second register's firmer breath; p reads pp's row, f ff's
    assert_eq!(t(al, 73, 0).dgamma, 0.02);
    assert_eq!(t(al, 78, 0).dgamma, 0.04);
    assert_eq!(t(al, 73, 2).dgamma, 0.03);
    assert_eq!(t(al, 68, 2).dgamma, 0.0);
    // (v60: the alto's low pp onset colour is pp's own, v62: its top pp's too; every other term
    // p reads from pp's row)
    assert_eq!(t(al, 66, 1), t(al, 66, 0));
    for m in [56u8, 73] {
        let (a0, a1) = (t(al, m, 0), t(al, m, 1));
        assert_eq!(
            (a1.dgamma, a1.noise_db, a1.leak_db),
            (a0.dgamma, a0.noise_db, a0.leak_db)
        );
        assert!(a0.oc_db > 0.0 && a1.oc_db == 0.0);
    }
    assert_eq!(t(al, 73, 3), t(al, 73, 4));
    assert_eq!(t(te, 50, 4).dgamma, 0.0);
    // v22: the turbulence per note; the jitter follows it down, never up
    assert_eq!(t(al, 56, 4).noise_db, 3.5);
    assert_eq!(t(te, 50, 4).noise_db, -5.3); // v41 (round 13): v22's -4.0 less the level added
                                             // v35 (round 8): where v32-v33's vents moved the air the bore carries out
    assert_eq!(t(al, 73, 2).noise_db, -13.0); // v61: 3 dB lower at 73 mf and ff; v64: mf 2 up
    assert_eq!(t(al, 73, 4).noise_db, -7.0);
    assert_eq!(t(al, 78, 4).noise_db, 0.5);
    assert_eq!(t(al, 78, 2).noise_db, -15.0);
    assert_eq!(t(te, 70, 2).noise_db, 1.5);
    assert_eq!(t(te, 70, 0).noise_db, -10.0);
    assert_eq!(t(te, 65, 0).noise_db, 4.0);
    let j = Articulation::of(al, 73, 2.0).jitter;
    assert!((j - crate::math::powf(10.0, -13.0 / 20.0)).abs() < 1e-12); // v64: 73 mf -13
    assert_eq!(Articulation::of(te, 50, 2.0).jitter, 1.0);
    // v23: the leak's bands, none where the table says -100 dB or under
    assert_eq!(t(al, 56, 2).leak_db, [-54.0, -45.0]);
    // v35: the alto A-flat 3 mf hiss raised, its neighbours as they were
    assert!((t(al, 57, 2).leak_db[1] + 64.8).abs() < 1e-9);
    assert_eq!(t(te, 70, 0).leak_db[1], -48.0);
    assert_eq!(t(al, 61, 2).leak_db, [-200.0, -200.0]);
    assert_eq!(t(te, 46, 0).leak_db, [-200.0, -39.0]);
    // v31 (round 7): tenor C3 and E3 f/ff at their own points; D3 keeps v23's low band alone
    assert_eq!(t(te, 48, 3).leak_db, [-35.0, -37.0]);
    assert_eq!(t(te, 52, 4).leak_db, [-44.0, -45.0]);
    assert_eq!(t(te, 50, 3).leak_db, [-47.0, -200.0]);
    assert_eq!(Articulation::of(al, 61, 2.0).leak, [0.0, 0.0]);
    // v24: the wanders' scales and the colour's depths (v58: the fast part x0.5 in the tenor's
    // first register)
    assert_eq!((t(al, 56, 4).wander_z, t(al, 56, 4).wander_g), (0.55, 0.0));
    assert_eq!(
        (t(te, 50, 4).colour_fast, t(te, 50, 4).colour_slow),
        (0.15 * 0.5, 0.25)
    );
    // between the classes everything is interpolated
    let m = Articulation::of(al, 56, 3.5);
    assert_eq!(m.wander_z, 0.55);
    assert_eq!(m.class, (2, 2, 0.0));
    assert_eq!(Articulation::of(al, 56, 1.5).class, (0, 1, 0.5));
}

#[test]
fn the_release_follows_the_anechoic_takes_breath_from_their_knee() {
    use super::bore::{release_fade, release_stop};
    use super::data::{REL_BREATH, REL_START};
    let db = |x: f64| crate::math::powf(10.0, x / 20.0);
    // v27: REL_IOWA_BREATH's knots, the loud class; round 30: read from the knee, the breath
    // re its level there (0.575 s in: between -2.7 dB at 0.5 and -4.9 at 0.6)
    assert_eq!(release_fade(2, -0.1), 1.0);
    assert_eq!(release_fade(2, 0.0), 1.0);
    let at = -2.7 + (-4.9 + 2.7) * (0.575 - 0.5) / 0.1;
    assert!((release_fade(2, 0.6 - 0.575) - db(-4.9 - at)).abs() < 1e-12);
    assert!((release_fade(2, 0.75 - 0.575) - db(-31.7 - at)).abs() < 1e-12);
    for k in 0..3 {
        // the stop is quick: the breath 3 dB down within 0.12 s of the note-off (it was 0.4 s)
        assert!(release_fade(k, 0.12) < db(-3.0), "class {k}");
        // carried on at the last slope to -70 dB re steady, then cut
        let last = REL_BREATH[k][REL_BREATH[k].len() - 1].1;
        let stop = release_stop(k);
        assert!((stop - (last - REL_START[k])).abs() < 1e-12);
        assert!(release_fade(k, stop - 1e-9) > 0.0);
        assert_eq!(release_fade(k, stop), 0.0);
    }
    assert!(release_stop(0) > release_stop(2));
}

#[test]
fn the_held_note_sags_about_its_pivot_and_holds_from_the_note_off_and_its_colour_does_not() {
    use super::player::{Articulation, Player, SAG_PIVOT};
    let tb = tables();
    let art = Articulation::of(Instrument::Alto, 61, 2.0);
    let (mut on, mut off) = (Player::new(), Player::new());
    off.sag = false;
    on.start(0.52, 0.0, 0.0, 5.0, 7, &art);
    off.start(0.52, 0.0, 0.0, 5.0, 7, &art);
    let ticks = (3.0 * super::player::FS_CTRL) as usize;
    let release_at = (2.0 * super::player::FS_CTRL) as usize;
    let mut worst = 0.0f64;
    for c in 0..ticks {
        if c == release_at {
            on.release();
            off.release();
        }
        let (a, b) = (on.tick(&tb.breath), off.tick(&tb.breath));
        for k in 0..TICK {
            on.sample(k);
            off.sample(k);
        }
        if b.b.abs() < 1e-6 {
            continue;
        }
        let s = (c * TICK) as f64 / SR_LOOP;
        let held = s.min(release_at as f64 / super::player::FS_CTRL);
        let want = crate::math::powf(10.0, data::DRIFT_SLOPE * (held - SAG_PIVOT) / 20.0);
        worst = worst.max((a.b / b.b - want).abs());
        // round 6: the level sags, the colour's breath does not
        assert_eq!(
            a.rl.to_bits(),
            b.rl.to_bits(),
            "the sag moved the colour at tick {c}"
        );
    }
    assert!(worst < 1e-9, "the sag is {worst:e} from its law");
}

#[test]
fn v29s_colour_follows_a_share_of_the_held_breath() {
    use super::player::{Articulation, Player, FS_CTRL};
    let tb = tables();
    let art = Articulation::of(Instrument::Alto, 61, 2.0);
    let ticks = (12.0 * FS_CTRL) as usize;
    let (mut r_s, mut rl_s, mut r_ss, mut rl_ss, mut m) = (0.0, 0.0, 0.0, 0.0, 0.0);
    for seed in 0..8u64 {
        let mut p = Player::new();
        p.sag = false;
        p.start(0.52, 0.0, 0.0, 5.0, 100 + seed, &art);
        for c in 0..ticks {
            let t = p.tick(&tb.breath);
            for k in 0..TICK {
                p.sample(k);
            }
            // the held part, past the attack: the level's and the colour's slow course
            if c as f64 > 1.0 * FS_CTRL {
                r_s += t.r;
                rl_s += t.rl;
                r_ss += t.r * t.r;
                rl_ss += t.rl * t.rl;
                m += 1.0;
            }
        }
    }
    let sd = |s: f64, ss: f64| (ss / m - (s / m) * (s / m)).sqrt();
    let share = sd(rl_s, rl_ss) / sd(r_s, r_ss);
    // the colour's breath carries COLOUR_HOLD of the held course the level's carries (their
    // low-passes differ, 8 Hz and 30 Hz, so the ratio is the share within a tenth)
    const _: () = assert!(data::COLOUR_HOLD < 1.0);
    assert!(
        (share - data::COLOUR_HOLD).abs() < 0.1,
        "the colour follows {share} of the level's held course, the reference {}",
        data::COLOUR_HOLD
    );
}

#[test]
fn v34s_breath_settles_on_the_level_only_and_the_tenor_not_at_pp() {
    use super::player::{Articulation, Player, FS_CTRL};
    let tb = tables();
    // mf: the level's breath comes in SETTLE's share under its held value and reaches it
    let (a, tau) = data::SETTLE[0][2];
    assert!(a > 0.0 && data::SETTLE[1][0].0 == 0.0 && data::SETTLE[1][1].0 == 0.0);
    // v36: the alto's pp swells in (its takes 6-13 dB under the held level at 25-50 ms); v60:
    // per note, slower low (TinySOL's pp rises in 130-670 ms); v63: the p settles 0.2 over 40 ms
    // to 73 (Weresax's tongued p rises in 16-50 ms), v36's 0.75 over 100 ms at 78, straight between
    assert!(data::SETTLE[0][1] == (0.2, 40.0) && !data::SETTLE_NOTE[0][0].is_empty());
    assert_eq!(super::bore::settle_at(0, 1, 50.0), (0.2, 40.0));
    assert_eq!(super::bore::settle_at(0, 1, 73.0), (0.2, 40.0));
    assert_eq!(super::bore::settle_at(0, 1, 78.0), (0.75, 100.0));
    let (a76, t76) = super::bore::settle_at(0, 1, 76.0);
    assert!(
        (a76 - 0.53).abs() < 1e-9 && (t76 - 76.0).abs() < 1e-9,
        "{a76} {t76}"
    );
    assert!(data::SETTLE_NOTE[1][1].is_empty() && data::SETTLE[1][1].0 == 0.0);
    assert_eq!(super::bore::settle_at(0, 0, 56.0), (0.8, 380.0));
    assert_eq!(super::bore::settle_at(0, 0, 50.0), (0.8, 380.0));
    let (a64, t64) = super::bore::settle_at(0, 0, 64.0);
    assert!(
        (a64 - 0.8).abs() < 1e-12 && (t64 - 96.0).abs() < 1e-9,
        "{t64}"
    );
    assert_eq!(super::bore::settle_at(0, 2, 64.0), data::SETTLE[0][2]);
    let art = Articulation::of(Instrument::Alto, 61, 2.0);
    let mut flat = art;
    flat.settle = [(0, 0.0), (1, 0.0)];
    let (mut on, mut off) = (Player::new(), Player::new());
    on.start(0.52, 0.0, 0.0, 5.0, 7, &art);
    off.start(0.52, 0.0, 0.0, 5.0, 7, &flat);
    let (mut dip, mut late) = (1.0f64, 0.0f64);
    for c in 0..(1.2 * FS_CTRL) as usize {
        let (x, y) = (on.tick(&tb.breath), off.tick(&tb.breath));
        for k in 0..TICK {
            on.sample(k);
            off.sample(k);
        }
        // the colour does not settle (round 8: its share slowed the listener's rises)
        assert_eq!(
            x.rl.to_bits(),
            y.rl.to_bits(),
            "the settle moved the colour at tick {c}"
        );
        if y.b > 0.5 {
            let q = x.b / y.b;
            dip = dip.min(q);
            if c as f64 > (0.1 + 6.0 * tau / 1000.0) * FS_CTRL {
                late = late.max((q - 1.0).abs());
            }
        }
    }
    assert!(
        dip < 1.0 - 0.5 * a && dip > 1.0 - 1.15 * a,
        "the level's breath dips to {dip}, a = {a}"
    );
    assert!(
        late < 5e-3,
        "the level's breath is {late} off its held value after the settle"
    );
    // the tenor's pp: none, to the bit
    let art = Articulation::of(Instrument::Tenor, 55, 0.0);
    let mut flat = art;
    flat.settle = [(0, 0.0), (1, 0.0)];
    let (mut on, mut off) = (Player::new(), Player::new());
    on.start(0.49, 0.0, 0.0, 5.0, 3, &art);
    off.start(0.49, 0.0, 0.0, 5.0, 3, &flat);
    for _ in 0..(0.5 * FS_CTRL) as usize {
        let (x, y) = (on.tick(&tb.breath), off.tick(&tb.breath));
        for k in 0..TICK {
            on.sample(k);
            off.sample(k);
        }
        assert_eq!(x.b.to_bits(), y.b.to_bits());
    }
}

/// v36 (round 9): the onset's colour at mf, −A e^(−t/τ) dB an octave from the tongue's
/// release (per note since v58); none at p, ff and the tenor's pp, to the bit (v60: the alto's
/// pp has its own); it touches neither the level's nor the colour's breath (the voice turns it
/// about the note's power octave).
#[test]
fn v36s_onset_colour_darkens_the_mf_onset_only() {
    use super::player::{Articulation, Player, FS_CTRL};
    let tb = tables();
    for inst in [Instrument::Alto, Instrument::Tenor] {
        let (lo, hi) = inst.range();
        for midi in lo..=hi {
            assert!(inst.terms(midi, 2).oc_db > 0.0 && inst.terms(midi, 2).oc_ms > 0.0);
            for d in [0usize, 1, 3, 4] {
                if d == 0 && inst == Instrument::Alto && midi < 64 {
                    // v60: the alto's low pp brightens late (TinySOL's upper partials 140-170
                    // ms after the first): 12 dB an octave at 56, 6 at 61, none from 64
                    let got = inst.terms(midi, d).oc_db;
                    let want = if midi <= 56 {
                        12.0
                    } else {
                        12.0 - 6.0 * (midi as f64 - 56.0) / 5.0
                    };
                    assert!(midi > 61 || (got - want).abs() < 1e-9, "{midi}: {got}");
                    assert_eq!(inst.terms(midi, d).oc_ms, 250.0);
                } else if d == 0 && inst == Instrument::Alto && midi > 70 {
                    // v62: and its top pp too (TinySOL's starts dark there): from 0 at 70 to 24
                    // dB an octave at 73 over 200 ms, 24 at 78 over 80 ms, held past it
                    let t = inst.terms(midi, d);
                    let m = midi.min(78) as f64;
                    let (want_db, want_ms) = if m <= 73.0 {
                        (8.0 * (m - 70.0), 200.0)
                    } else {
                        (24.0, 200.0 - 24.0 * (m - 73.0))
                    };
                    assert!((t.oc_db - want_db).abs() < 1e-9, "{midi}: {}", t.oc_db);
                    assert!((t.oc_ms - want_ms).abs() < 1e-9, "{midi}: {}", t.oc_ms);
                } else {
                    assert_eq!(inst.terms(midi, d).oc_db, 0.0);
                }
            }
        }
    }
    for (inst, midi, dynamic, on_) in [
        (Instrument::Tenor, 55u8, 2.0, true),
        (Instrument::Alto, 68, 2.0, true),
        (Instrument::Alto, 68, 4.0, false),
        (Instrument::Tenor, 46, 0.0, false),
    ] {
        let art = Articulation::of(inst, midi, dynamic);
        let (amp, tau) = (inst.terms(midi, 2).oc_db, inst.terms(midi, 2).oc_ms);
        let mut flat = art;
        flat.onset = [(50.0, 0.0), (50.0, 0.0)];
        let (mut on, mut off) = (Player::new(), Player::new());
        on.start(0.52, 0.0, 0.0, 5.0, 11, &art);
        off.start(0.52, 0.0, 0.0, 5.0, 11, &flat);
        for c in 0..(0.8 * FS_CTRL) as usize {
            let (x, y) = (on.tick(&tb.breath), off.tick(&tb.breath));
            for j in 0..TICK {
                on.sample(j);
                off.sample(j);
            }
            assert_eq!(
                (x.b.to_bits(), x.rl.to_bits()),
                (y.b.to_bits(), y.rl.to_bits())
            );
            assert_eq!(y.oc, 0.0);
            let s = c as f64 / FS_CTRL - data::TONGUE_MS / 1000.0;
            let want = if on_ {
                -amp * crate::math::exp(-s.max(0.0) / (tau / 1000.0))
            } else {
                0.0
            };
            assert!(
                (x.oc - want).abs() < 1e-12,
                "{midi} at tick {c}: {} against {want}",
                x.oc
            );
        }
    }
}

/// v37: the colour law's smoothing is critically damped — the attack's 8 Hz breath rises to its
/// held value and never past it (v7's Butterworth, run both ways, overshot 3.2 % about 80 ms
/// after the tongue's release, a +0.3 dB an octave brightening that was the filter's ring), and
/// the filter is still −3 dB at `LAW_HI` once, so the held colour's motion is kept.
#[test]
fn v37s_the_colour_law_rises_without_overshoot() {
    use super::noise::Biquad;
    use super::player::FS_CTRL;
    const _: () = assert!(data::LAW_CRIT);
    let tb = tables();
    let held = tb.breath.attack(usize::MAX).1;
    let (mut top, mut was) = (f64::MIN, f64::MIN);
    for c in 0..(1.4 * FS_CTRL) as usize {
        let (b30, b8) = tb.breath.attack(c);
        top = top.max(b30);
        assert!(b8 <= held + 1e-9, "tick {c}: {b8} over the held {held}");
        assert!(b8 >= was - 1e-12, "tick {c}: the law falls back");
        was = b8;
    }
    // the 30 Hz breath keeps its Butterworth (the level follows it, not the colour)
    assert!(top > held * 1.02, "{top} {held}");
    // −3 dB at fc once (the step response's two real poles), unit gain at DC
    let q = Biquad::crit(data::LAW_HI, FS_CTRL);
    assert!(((q.b0 + q.b1 + q.b2) / (1.0 + q.a1 + q.a2) - 1.0).abs() < 1e-12);
    let w = 2.0 * std::f64::consts::PI * data::LAW_HI / FS_CTRL;
    let (s1, c1) = crate::math::sin_cos(w);
    let (s2, c2) = crate::math::sin_cos(2.0 * w);
    let num = (q.b0 + q.b1 * c1 + q.b2 * c2, -(q.b1 * s1 + q.b2 * s2));
    let den = (1.0 + q.a1 * c1 + q.a2 * c2, -(q.a1 * s1 + q.a2 * s2));
    let g2 = (num.0 * num.0 + num.1 * num.1) / (den.0 * den.0 + den.1 * den.1);
    assert!((g2 - 0.5).abs() < 0.002, "{g2}");
}

/// v39 (round 11): the mf note blooms, then relaxes. Against the same player without it, the
/// level's breath is times 1 + a and the colour's times 1 + c from the release to t1, both back
/// to the bit after t2, the cosine between; at pp and ff, and between p and mf by the weight,
/// nothing else moves (the null).
#[test]
fn v39s_the_mf_note_blooms_then_relaxes() {
    use super::player::{Articulation, Player, FS_CTRL};
    let tb = tables();
    for k in [0usize, 1] {
        for d in [0usize, 1, 3, 4] {
            assert_eq!((data::BLOOM[k][d].0, data::BLOOM[k][d].1), (0.0, 0.0));
        }
        assert!(data::BLOOM[k][2].1 > 0.0);
    }
    assert!(data::BLOOM[1][2].0 > 0.0);
    for (inst, midi, dynamic, w) in [
        (Instrument::Tenor, 50u8, 2.0, 1.0),
        (Instrument::Alto, 61, 2.0, 1.0),
        (Instrument::Tenor, 55, 1.5, 0.5),
        (Instrument::Alto, 68, 4.0, 0.0),
        (Instrument::Tenor, 46, 0.0, 0.0),
    ] {
        let k = inst.index();
        let (a, c, t1, t2) = data::BLOOM[k][2];
        let art = Articulation::of(inst, midi, dynamic);
        let mut flat = art;
        flat.bloom = [(0, 0.0), (1, 0.0)];
        let (mut on, mut off) = (Player::new(), Player::new());
        on.start(0.52, 0.0, 0.0, 5.0, 13, &art);
        off.start(0.52, 0.0, 0.0, 5.0, 13, &flat);
        for n in 0..(2.4 * FS_CTRL) as usize {
            let (x, y) = (on.tick(&tb.breath), off.tick(&tb.breath));
            for j in 0..TICK {
                assert_eq!(on.sample(j), off.sample(j), "the loop's inputs moved");
            }
            let s = n as f64 / FS_CTRL - data::TONGUE_MS / 1000.0;
            let u = ((s - t1 / 1000.0) / ((t2 - t1) / 1000.0)).clamp(0.0, 1.0);
            let b = 0.5 + 0.5 * crate::math::cos(std::f64::consts::PI * u);
            if w == 0.0 || s > t2 / 1000.0 {
                assert_eq!(
                    (x.b.to_bits(), x.rl.to_bits()),
                    (y.b.to_bits(), y.rl.to_bits())
                );
                continue;
            }
            let (yb, yl) = (y.b, y.rl + 1.0);
            if yb > 0.2 {
                let want = 1.0 + w * a * b;
                assert!((x.b / yb - want).abs() < 1e-12, "level {} at {s}", x.b / yb);
            }
            if yl > 0.2 {
                let want = 1.0 + w * c * b;
                assert!(((x.rl + 1.0) / yl - want).abs() < 1e-12, "colour at {s}");
            }
        }
    }
}

#[test]
fn v40s_b_flat_2_loud_breath_sits_under_the_near_octave_reed() {
    // round 12: tenor B♭2 f and ff tuned again with v40's floor on the odd partials; at the
    // reference's map their breath 0.545-0.60 is the near-octave reed, 0.535 the octave, 0.47-0.52
    // the note's fundamental
    let note = tables().inst(Instrument::Tenor).note(46);
    for (k, d) in [(3usize, 3.0), (4, 4.0)] {
        let bd = super::voice::by_dynamic(note, Instrument::Tenor, d);
        assert!(bd.gamma < 0.53, "tenor 46 dynamic {k}: breath {}", bd.gamma);
    }
}

#[test]
fn v47s_reed_follows_the_lip_and_its_breath_holds_the_palm_keys() {
    use super::bore::eq_db;
    // v45: each note's reed under the lip there (Tonetti & Piana 2025's 250 g at the bottom note
    // to 1000 g at the top), its damping twice that foam lip's, its own flow shrinking as it
    // stiffens
    let tau = std::f64::consts::TAU;
    for inst in [Instrument::Alto, Instrument::Tenor] {
        let notes = inst.notes();
        let (lo, hi) = (&notes[0], &notes[notes.len() - 1]);
        assert!(
            (lo.reed.0 - 9.59e3 / tau).abs() < 1e-9,
            "{inst:?} bottom {:?}",
            lo.reed
        );
        assert!(
            (hi.reed.0 - 1.12e4 / tau).abs() < 1e-9,
            "{inst:?} top {:?}",
            hi.reed
        );
        assert!((lo.reed.1 - 0.216).abs() < 1e-12 && (hi.reed.1 - 0.3084).abs() < 1e-12);
        for w in notes.windows(2) {
            assert!(
                w[1].reed.0 >= w[0].reed.0 - 30.0,
                "{inst:?} {}: {:?}",
                w[1].midi,
                w[1].reed
            );
            assert!(
                w[1].reed.2 > 0.0 && w[1].reed.2 < 2e-5,
                "{inst:?} {}: {:?}",
                w[1].midi,
                w[1].reed
            );
        }
        assert!(hi.reed.2 < lo.reed.2);
    }
    // v46: the calibration fitted on v45; under 224 Hz the alto's change is its 224 Hz one
    let a = &data::ALTO_EQ[0];
    assert_eq!(a.fc[3], 224.49);
    assert!((eq_db(a, 224.49) - a.db[3]).abs() < 1e-12);
    // the turbulence is v41's
    let t = |midi, d| Instrument::Tenor.terms(midi, d).noise_db;
    assert_eq!((t(46, 4), t(46, 2), t(46, 0)), (-4.8, 2.3, 2.5));
    // v47: the tenor's palm keys at mf breathe firmer (70 +0.02, 71 +0.06, 72 +0.04), nothing else
    let g = |midi, d| Instrument::Tenor.terms(midi, d).dgamma;
    assert_eq!(
        (g(69, 2), g(70, 2), g(71, 2), g(72, 2), g(73, 2)),
        (0.0, 0.02, 0.06, 0.04, 0.0)
    );
    assert_eq!((g(71, 0), g(71, 4)), (0.0, 0.0));
    assert_eq!(data::VERSION, "v64");
}

#[test]
fn v64s_rest_opening_firms_the_altos_top_mf_and_nothing_else() {
    use super::voice::by_dynamic;
    // the alto's mf from 70 to 76: the rest opening's factor (1.18 from 71 to 75, half at 70 and 76)
    // on the breath, its 1 / sqrt on the flow coefficient; every other cell, and the tenor, 1 and 1
    // (77 at 1: from 1.05 its mf left the note's own bore for the scaled one, its p and f on their own)
    let r = |inst: Instrument, midi, d| {
        let t = inst.terms(midi, d);
        (t.rest, t.zeta_mul)
    };
    assert_eq!(r(Instrument::Alto, 73, 2).0, 1.18);
    let zm = r(Instrument::Alto, 73, 2).1;
    assert!((zm * zm * 1.18 - 1.0).abs() < 1e-15);
    assert_eq!(r(Instrument::Alto, 70, 2).0, 1.09);
    assert_eq!(r(Instrument::Alto, 76, 2).0, 1.09);
    for midi in 49..=80 {
        for d in 0..5 {
            if d == 2 && (70..=76).contains(&midi) {
                continue;
            }
            assert_eq!(r(Instrument::Alto, midi, d), (1.0, 1.0), "alto {midi} {d}");
        }
    }
    for midi in 44..=75 {
        for d in 0..5 {
            assert_eq!(
                r(Instrument::Tenor, midi, d),
                (1.0, 1.0),
                "tenor {midi} {d}"
            );
        }
    }
    // the breath the voice plays: the dynamic's gamma with its offset, times the factor, times the
    // tuned scale; f (3) reads ff's row, so it is untouched
    let tb = tables();
    let note = tb.inst(Instrument::Alto).note(73);
    let t = note.tune[2];
    let bd = by_dynamic(note, Instrument::Alto, 2.0);
    assert_eq!(bd.gamma, (data::GAMMA[2] + 0.03) * 1.18 * t[1]);
    let bd3 = by_dynamic(note, Instrument::Alto, 3.0);
    assert_eq!(
        bd3.gamma,
        (data::GAMMA[3] + Instrument::Alto.terms(73, 3).dgamma) * note.tune[3][1]
    );
}

#[test]
fn v52s_tenor_partials_take_their_register_curve_and_its_air_their_level() {
    use super::bore::partial_comb;
    // v49-v52: the tenor's curves per register (low to 50, high from 55), on its partials only
    const { assert!(data::EQ_PARTIALS) };
    assert_eq!(data::TENOR_EQ_SPAN, Some((50.0, 55.0)));
    assert_eq!(data::ALTO_EQ_SPAN, None);
    // the comb: 1 on each partial, nothing half way between them
    for k in [1.0, 2.0, 7.0, 30.0] {
        assert!(partial_comb(k * 116.54, 116.54) > 0.999_999);
        assert!(partial_comb((k + 0.5) * 116.54, 116.54) < 1e-12);
    }
    // the air and the onset per note: none on the alto, the measured change on the tenor, and
    // tenor B-flat 4 mf's air refitted on its takes (+1.67 measured, -3.7 to the takes' median)
    for midi in 49..=80 {
        for d in 0..5 {
            let t = Instrument::Alto.terms(midi, d);
            assert_eq!((t.air_db, t.onset_db), (0.0, 0.0));
        }
    }
    let t = Instrument::Tenor.terms(70, 2);
    assert!((t.onset_db - 1.67).abs() < 1e-12 && (t.air_db - (1.67 - 3.7)).abs() < 1e-12);
    let t = Instrument::Tenor.terms(55, 2);
    assert!((t.onset_db - 2.67).abs() < 1e-12 && t.air_db == t.onset_db);
}

#[test]
fn a_start_never_blends_two_registers_scales() {
    use super::voice::{by_dynamic, by_dynamic_start, LAW_LUFS, REGISTER_JUMP};
    let tb = tables();
    let mut jumps = 0;
    for inst in [Instrument::Alto, Instrument::Tenor] {
        let (lo, hi) = inst.range();
        for midi in lo..=hi {
            let note = tb.inst(inst).note(midi);
            for step in 0..=80 {
                let d = step as f64 / 20.0;
                let (a, b) = (by_dynamic(note, inst, d), by_dynamic_start(note, inst, d));
                let i = (d.floor() as usize).min(3);
                let (s0, s1) = (note.tune[i][0], note.tune[i + 1][0]);
                if (s1 / s0 - 1.0).abs() <= REGISTER_JUMP || d == i as f64 {
                    // no register between the anchors, or on one: the blend, to the bit
                    assert_eq!(a.scale.to_bits(), b.scale.to_bits(), "{inst:?} {midi} {d}");
                    assert_eq!(a.gamma.to_bits(), b.gamma.to_bits(), "{inst:?} {midi} {d}");
                    assert_eq!(
                        a.level_db.to_bits(),
                        b.level_db.to_bits(),
                        "{inst:?} {midi} {d}"
                    );
                    continue;
                }
                jumps += 1;
                // between two registers: the nearer anchor's scale, never a blend of them
                let k = if d - (i as f64) < 0.5 { i } else { i + 1 };
                assert_eq!(b.scale, note.tune[k][0], "{inst:?} {midi} {d}");
                let law = LAW_LUFS[i] + (LAW_LUFS[i + 1] - LAW_LUFS[i]) * (d - i as f64);
                assert!((b.level_db - (note.tune[k][2] + law - LAW_LUFS[k])).abs() < 1e-12);
            }
        }
    }
    // the table (round 15) had four such pairs: alto G5 pp-p and p-mf (the scaled bore's lower
    // mode 1.71, the note's own 0.98, 1.71) and tenor D5 and E♭5 f-ff (own mode 1.01 / 0.99,
    // lower mode 1.70 / 1.73 at ff). Round 29: alto G5 p on the scaled bore too (on its own it
    // sounded an octave low in the coverage map), so two are left, the tenor's
    assert_eq!(jumps, 40, "the places between two registers");
}

#[test]
fn v57s_air_has_its_own_curve_and_the_scaled_bore_its_mode_down() {
    use super::bore::tilt_filter;
    // v56: v55's air curve on the alto's f and ff alone; v57: the scaled bore's own mode -6 dB
    let ff = Some([0.64, 1.46, -1.27]);
    assert_eq!(data::AIR_SHAPE[0], [None, None, None, ff, ff]);
    assert_eq!(data::AIR_SHAPE[1], [None; 5]);
    assert_eq!((data::SCALED_AT, data::SCALED_DB), (1.3, [-6.0, -6.0]));
    // the curve acts between the partials and leaves them: on alto A-flat 3 ff's FIR, half way
    // between h3 and h4 (~730 Hz, between the bands' first two centres) the response moves by
    // nearly the curve there; on h3 itself by a fraction (the FIR's taper smooths the comb)
    let inst = Instrument::Alto;
    let nd = inst.notes().iter().find(|n| n.midi == 56).expect("alto 56");
    let eq = &data::ALTO_EQ[4];
    let spectrum = |ir: &[f64], f: f64| -> f64 {
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (k, v) in ir.iter().enumerate() {
            let ph = -2.0 * std::f64::consts::PI * f * k as f64 / 48_000.0;
            re += v * crate::math::cos(ph);
            im += v * crate::math::sin(ph);
        }
        10.0 * crate::math::log10(re * re + im * im)
    };
    let a = tilt_filter(inst, nd, data::TILT[4], Some(eq), None, None);
    let b = tilt_filter(inst, nd, data::TILT[4], Some(eq), None, ff.as_ref());
    let f0 = nd.f;
    let between = spectrum(&b, 3.5 * f0) - spectrum(&a, 3.5 * f0);
    let on = spectrum(&b, 3.0 * f0) - spectrum(&a, 3.0 * f0);
    let x = (crate::math::log2(3.5 * f0) - crate::math::log2(447.2))
        / (crate::math::log2(1414.2) - crate::math::log2(447.2));
    let want = 0.64 + (1.46 - 0.64) * x;
    assert!(
        (between - want).abs() < 0.35,
        "between: {between:.2} dB, the curve {want:.2}"
    );
    assert!(on.abs() < 0.6 * want, "on h3: {on:.2} dB");
}

/// v58 (round 25): the alto's tongue lets a burst of air through at mf (the
/// turbulence +12 dB, gone in 30 ms; v59: the tenor's too, from its 55, gone by 71), none at the
/// other dynamics; its
/// mf onset darker and longer to its 70 (6 dB an octave over 120 ms, v36's 3 / 80 ms by 73); the
/// colour's fast wander down in the first register. With no burst the player draws the
/// turbulence it drew before, to the bit.
#[test]
fn v58s_burst_onset_and_wander_per_note() {
    use super::player::{Articulation, Player};
    for midi in 49..=80u8 {
        for d in 0..5 {
            let t = Instrument::Alto.terms(midi, d);
            let want = if d == 2 { (12.0, 30.0) } else { (0.0, 30.0) };
            assert_eq!((t.burst_db, t.burst_ms), want, "alto {midi} {d}");
        }
    }
    // v59: the tenor's at mf alone, from its 55 to its 65, none to its D3 and from 71
    for midi in 44..=75u8 {
        for d in 0..5 {
            let b = Instrument::Tenor.terms(midi, d).burst_db;
            if d != 2 || midi <= 50 || midi >= 71 {
                assert_eq!(b, 0.0, "tenor {midi} {d}");
            } else if (55..=65).contains(&midi) {
                assert_eq!(b, 12.0, "tenor {midi} {d}");
            }
        }
    }
    let oc = |m: u8| {
        let t = Instrument::Alto.terms(m, 2);
        (t.oc_db, t.oc_ms)
    };
    assert_eq!(
        (oc(60), oc(70), oc(73), oc(78)),
        ((6.0, 120.0), (6.0, 120.0), (3.0, 80.0), (3.0, 80.0))
    );
    // the burst raises the flow noise at the release and is gone after it
    let art = Articulation::of(Instrument::Alto, 61, 2.0);
    let mut flat = art;
    flat.burst = [(30.0, 0.0), (30.0, 0.0)];
    let (mut a, mut b) = (Player::new(), Player::new());
    a.start(0.52, 0.0, 0.0, 5.0, 11, &art);
    b.start(0.52, 0.0, 0.0, 5.0, 11, &flat);
    let tb = tables();
    let (mut early, mut late) = (Vec::new(), Vec::new());
    for c in 0..(0.6 * super::player::FS_CTRL) as usize {
        a.tick(&tb.breath);
        b.tick(&tb.breath);
        for j in 0..TICK {
            let (na, nb) = (a.sample(j).3, b.sample(j).3);
            if nb != 0.0 {
                let r = na / nb;
                if c < 4 {
                    early.push(r);
                } else if c as f64 > 0.45 * super::player::FS_CTRL {
                    late.push(r);
                }
            }
        }
    }
    assert!(early.iter().all(|&r| r > 3.0), "the burst at the release");
    assert!(late.iter().all(|&r| r == 1.0), "gone after it, to the bit");
}

/// v61 (round 25, part 6): the alto's top notes' second partial, its lobe 8 dB down from 73 to
/// 76 and 4 at 78, none at 71, straight between; nothing else and no tenor note.
#[test]
fn v61s_partial_trim_is_the_alto_tops_second_partial() {
    assert!(data::HTRIM[1].is_empty());
    let [(k, pts)] = data::HTRIM[0] else {
        panic!("one trim on the alto")
    };
    assert_eq!(*k, 2);
    assert_eq!(super::bore::interp(70.0, pts), 0.0);
    assert_eq!(super::bore::interp(72.0, pts), -4.0);
    assert_eq!(super::bore::interp(75.0, pts), -8.0);
    // and half of it at 78, whose second partial sits only 3-13 dB over its takes'
    assert_eq!(super::bore::interp(78.0, pts), -4.0);
    assert_eq!(super::bore::interp(80.0, pts), -4.0);
}

/// Round 31: the vibrato's level swing is round 30's straight line to the takes' depth (11 cents)
/// to the bit, then leaves it with its slope and bends towards `VIB_KNEE.1`: it keeps growing
/// with the depth and never reaches the bound, on both saxophones.
#[test]
fn the_vibrato_s_swing_bends_past_the_takes_depth_and_stays_under_its_bound() {
    use super::player::vib_swing;
    let (knee, top) = data::VIB_KNEE;
    for (per10, _) in data::VIB_AM {
        let mut c = 0.0;
        while c <= knee {
            assert_eq!(vib_swing(per10, c), per10 * c / 10.0, "{per10} at {c} ct");
            c += 0.25;
        }
        let h = 1e-6;
        let slope = (vib_swing(per10, knee + h) - vib_swing(per10, knee)) / h;
        assert!(
            (slope - per10 / 10.0).abs() < 1e-4,
            "{per10}: slope {slope} at the knee"
        );
        let mut last = vib_swing(per10, knee);
        for i in 1..=290 {
            let v = vib_swing(per10, knee + i as f64 * 0.1);
            assert!(
                v > last && v < top,
                "{per10} at {} ct: {v}",
                knee + i as f64 * 0.1
            );
            last = v;
        }
    }
}
