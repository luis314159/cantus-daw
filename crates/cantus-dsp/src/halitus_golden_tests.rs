//! **Halitus's golden** (round 51, ADR 0193, `DSP_VERSION` 37): what the saxophone sounds
//! like, pinned to the bit, so that no refactor can change it while every other test still
//! passes. Phrases through the instrument's own path (`Halitus`, the shipped tables and
//! tuning): the alto — a soft, a mezzo and a loud note, each starting over the last, then
//! released into its tail — slurred (round 25: legato, the default) and tongued (legato off);
//! and the tenor with the jaw's vibrato and «Aire», its dynamic moved by a breath controller,
//! at 44.1 kHz (the resampler inside the hash). Each at two block sizes, which must agree to
//! the bit before the hash is read.
//!
//! `CANTUS_GOLDEN_DUMP=<folder>` writes each render (`halitus_<name>.f32`, raw little-endian),
//! so a re-bless can state how far each golden moved.

use super::*;

/// FNV-1a over the samples' bits, little-endian: stable on every machine and every build.
fn hash(x: &[f32]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for v in x {
        for b in v.to_bits().to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h
}

/// An event: (frame, what).
#[derive(Copy, Clone)]
enum Ev {
    On(u8, f32, u64),
    Off(u8, u64),
    Cc(u8, f32),
}

fn play(s: &Settings, sr: f32, events: &[(usize, Ev)], n: usize, block: usize) -> Vec<f32> {
    let mut c = Halitus::new(sr);
    c.set(s);
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    let mut at = 0;
    let mut next = 0;
    while at < n {
        while next < events.len() && events[next].0 <= at {
            match events[next].1 {
                Ev::On(k, v, id) => c.note_on(k, v, id),
                Ev::Off(k, id) => c.note_off(k, id),
                Ev::Cc(cc, v) => c.controller(cc, v),
            }
            next += 1;
        }
        let mut end = (at + block).min(n);
        if next < events.len() {
            end = end.min(events[next].0.max(at + 1));
        }
        c.process(&mut l[at..end], &mut r[at..end]);
        at = end;
    }
    let mut out = l;
    out.extend_from_slice(&r);
    out
}

fn pinned(name: &str, s: &Settings, sr: f32, events: &[(usize, Ev)], n: usize) -> u64 {
    let a = play(s, sr, events, n, 64);
    let b = play(s, sr, events, n, 480);
    assert!(a == b, "{name}: blocks of 64 and 480 render other bits");
    assert!(a.iter().any(|v| v.abs() > 1.0e-3), "{name}: silent");
    if let Some(dir) = std::env::var_os("CANTUS_GOLDEN_DUMP") {
        let bytes: Vec<u8> = a.iter().flat_map(|s| s.to_le_bytes()).collect();
        std::fs::write(
            std::path::Path::new(&dir).join(format!("halitus_{name}.f32")),
            bytes,
        )
        .expect("write the golden's samples");
    }
    let h = hash(&a);
    eprintln!("halitus golden {name}: {h:#018x}");
    h
}

/// The hashes, recorded when `DSP_VERSION` became 33 (round 11, v39: the mf note blooms, then
/// relaxes). Against 32's: the alto phrase's difference -30.4 dB re its RMS (-13.83 -> -13.81
/// dBFS, max |Δ| 0.042), the tenor line's -25.5 dB (-14.53 -> -14.40 dBFS, max |Δ| 0.074); with
/// the bloom table at zero the voice renders 32's hashes to the bit. 32's:
/// 0x74eb_bce3_0740_c851 and 0x3580_900a_6664_ba49. `DSP_VERSION` 34 (round 12) moved neither.
/// The tenor's re-pinned when `DSP_VERSION` became 35 (round 13, v41: the tenor's calibration held
/// at its 178 Hz point below it, the turbulence and levels of 44-53 measured again; the line plays
/// 50): -14.40 -> -14.32 dBFS, max |Δ| 0.121, the difference -13.5 dB re the old; the alto's did
/// not move (no alto number changed). 33's tenor: 0x0242_1910_d93e_44c5.
/// Both re-pinned when `DSP_VERSION` became 36 (round 15, v47: each note's reed under the lip
/// and the flow its motion displaces, v46's calibration, the table tuned again): the loop's noise
/// takes another course, so both phrases decorrelate from 35's. The alto phrase -13.81 -> -13.67
/// dBFS, max |Δ| 0.985, the difference +2.4 dB re the old; the tenor line -14.32 -> -14.96 dBFS,
/// max |Δ| 1.067, the difference -2.6 dB re the old. 35's: 0x82d7_e22c_5abd_9ded and
/// 0x5341_c0bc_a27a_03c9.
/// The tenor's re-pinned when `DSP_VERSION` became 37 (round 22, v53: the tenor's calibration per
/// register on its partials, the air and the onset at the partials' level): -14.96 -> -14.78 dBFS,
/// max |Δ| 0.106, the difference -19.0 dB re the old; the alto's did not move (no alto number
/// changed). 36's tenor: 0x71d3_bc2a_092a_79c1.
/// The alto's re-pinned when `DSP_VERSION` became 39 (round 25, v57: the air's own curve between the
/// alto's f and ff partials, the scaled bore's own mode 6 dB down, the alto's f and ff levels moved
/// by what the air moves them): -13.67 -> -13.66 dBFS, max |Δ| 0.025, the difference -35.7 dB re
/// the old; with `AIR_SHAPE` and `SCALED_DB` empty the voice renders 38's hashes to the bit; the
/// tenor's did not move (the line plays 50). 38's alto: 0x54b9_d187_c49b_dd01.
/// Both re-pinned when `DSP_VERSION` became 40 (round 25, v58: the alto's burst of air at the
/// tongue's release, the onset's colour per note, the colour's fast wander down in the first
/// register): the alto phrase -13.66 -> -13.66 dBFS, max |Δ| 0.090, the difference -28.1 dB re
/// the old; the tenor line -14.78 -> -14.78 dBFS, max |Δ|
/// 0.036, -33.2 dB; with the old terms the voice renders 39's hashes to the bit. 39's:
/// 0x7af5_e765_b4b7_0d65 and 0x28e9_1af9_ebd0_4559.
/// `DSP_VERSION` 41 (round 25, the slur): the alto's notes start over the last, so with legato
/// on (the default) they are slurred: -13.66 -> -13.95 dBFS, max |Δ| 1.066, the difference
/// +0.6 dB re the old (another phrase); the same notes with legato off render 40's hash to
/// the bit, pinned beside it as the tongued alto; the tenor's line (one note) did not move.
/// `DSP_VERSION` 42 (round 25, part 4: each radiation hears its own fingering): the slurred
/// alto -13.95 -> -14.06 dBFS, max |Δ| 0.608, the difference -4.8 dB re the old; the tongued
/// alto and the tenor did not move. 41's slurred alto: 0xd865_8946_4ff6_761d.
/// `DSP_VERSION` 43 (round 25, part 5: slurs across the register key): the slurred alto
/// -14.06 -> -13.62 dBFS, max |Δ| 0.982, the difference +4.0 dB re the old (its slurs cross
/// the key); the tongued alto and the tenor did not move. 42's: 0xc520_de86_fbab_cf5d.
/// `DSP_VERSION` 44 (round 25, part 6, v60: the alto's pp onset): the phrase's soft notes swell
/// in per note: the slurred alto -13.62 -> -13.72 dBFS, max |Δ| 0.033, -30.5 dB re the old; the
/// tongued alto (legato off, no slur's code) -13.66 -> -13.66, max |Δ| 0.031, -32.3 dB — it no
/// longer pins 40's bits, the default sound moved under it; the tenor did not move. 43's:
/// 0xd15a_8737_9d18_b95d and 0x2398_b900_3f5f_9dbd.
/// `DSP_VERSION` 45 and 46 (v61, the top notes' second partial; v62, the top pp onsets) moved
/// none of the three: the phrase does not reach the alto's top notes.
/// `DSP_VERSION` 47 (round 28, v63: the alto's p settles 0.2 over 40 ms, its first note is p):
/// the slurred alto -13.72 -> -13.71 dBFS, max |Δ| 0.029, the difference -36.9 dB re the old; the
/// tongued alto -13.66 -> -13.65, max |Δ| 0.029, -37.0 dB; the tenor did not move. 46's:
/// 0xae20_cc2a_01bd_bf4d and 0xf17b_3922_0a36_8925.
/// `DSP_VERSION` 48 (v64, the alto's top mf) moved none of the three.
/// `DSP_VERSION` 49 (round 29b, the alto's level note to note, gain only): the phrase plays the
/// alto's middle, which the takes' profile puts 1-2 dB under the range's mean: the slurred alto
/// -13.71 -> -14.90 dBFS, max |Δ| 0.117, the difference -15.9 dB re the old; the tongued alto
/// -13.65 -> -14.90, max |Δ| 0.112, -15.9 dB; the tenor did not move. 48's:
/// 0x2496_637a_c28d_e035 and 0x2753_cc8b_1d9b_7455.
/// `DSP_VERSION` 50 (round 30: the output 6.5 dB down, the release from the takes' knee, the
/// vibrato's level without the colour tilt): every phrase is 49's times 10^(-6.5/20) up to its
/// note-off (the alto's two, sample 84 000) or its vibrato (the tenor's, sample 7 453); then the
/// shorter release (alto) and the vibrato's level (tenor) part. The slurred alto -14.90 -> -22.61
/// dBFS RMS (peak -4.32 -> -10.82), the tongued alto -14.90 -> -22.78 (-4.71 -> -11.21), the tenor
/// -14.78 -> -22.54 (-1.80 -> -9.01); against 49's times the constant the difference is -6.6, -6.1
/// and -5.8 dB. 49's: 0x6e69_1044_59f3_e0ed, 0x854a_5400_dddd_19d5 and 0x82ff_5268_6c7a_f2e5.
/// `DSP_VERSION` 51 (round 31: the vibrato's level swing bends past 11 cents towards
/// `VIB_KNEE`'s 2.4 dB): the two altos (no vibrato) to the bit; the tenor's 12-cent vibrato moves
/// past the knee: RMS -22.54 -> -22.54 dBFS, peak -9.01 -> -9.03, max |Δ| 0.001, the difference
/// -56.0 dB re the old. 50's tenor: 0x406c_2442_a17e_bb91.
const GOLDEN_ALTO: u64 = 0xa202_747e_7a4c_7165;
const GOLDEN_ALTO_TONGUED: u64 = 0x5165_acfe_7fdf_18cd;
const GOLDEN_TENOR: u64 = 0x6a00_7d64_c7c7_86b1;

#[test]
fn the_saxophone_renders_the_bits_it_is_pinned_to() {
    let line = [
        (0, Ev::On(61, 40.0 / 127.0, 1)),
        (24_000, Ev::On(66, 70.0 / 127.0, 2)),
        (48_000, Ev::On(56, 110.0 / 127.0, 3)),
        (84_000, Ev::Off(56, 3)),
    ];
    let alto = pinned("alto", &Settings::default(), 48_000.0, &line, 120_000);
    let tongued = Settings {
        legato: false,
        ..Settings::default()
    };
    let alto_tongued = pinned("alto_tongued", &tongued, 48_000.0, &line, 120_000);
    let tenor_s = Settings {
        instrument: Instrument::Tenor,
        vib_cents: 12.0,
        aire_db: 6.0,
        dyn_src: DynSource::Breath,
        ..Settings::default()
    };
    let mut ev = vec![(0usize, Ev::Cc(2, 0.3)), (10, Ev::On(50, 0.6, 1))];
    for i in 1..=10 {
        ev.push((i * 4_410, Ev::Cc(2, 0.3 + 0.06 * i as f32)));
    }
    ev.push((66_150, Ev::Off(50, 1)));
    let tenor = pinned("tenor", &tenor_s, 44_100.0, &ev, 100_000);
    assert_eq!(
        (alto, alto_tongued, tenor),
        (GOLDEN_ALTO, GOLDEN_ALTO_TONGUED, GOLDEN_TENOR),
        "the golden moved: a DSP_VERSION bump, on purpose"
    );
}
