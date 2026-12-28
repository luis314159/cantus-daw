//! Terminus's true-peak ceiling as an exact meter reads it (round 51,
//! `docs/round51/terminus-ceiling.md`): what the safety stage holds on the material that
//! got past it, and what it must leave as it was. The figures it was chosen on, over real
//! pieces, are in that document.

use super::*;
use crate::true_peak_exact::ExactPeak;

const SR: f32 = 48_000.0;

fn noise(n: usize, seed: u32) -> Vec<f32> {
    let mut s = seed.wrapping_mul(2_654_435_761).max(1);
    (0..n)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            (s as f32 / u32::MAX as f32) * 2.0 - 1.0
        })
        .collect()
}

/// A kick, a snare and a hat, eight hits a second: attacks and noise up to the band's edge.
fn drums(n: usize) -> Vec<f32> {
    let h = noise(n, 3);
    (0..n)
        .map(|i| {
            let t = (i % 6_000) as f32 / SR;
            let hat = 0.25 * (h[i] - if i > 0 { h[i - 1] } else { 0.0 }) * math::exp(-t / 0.02);
            let hit = match (i / 6_000) % 4 {
                0 | 2 => {
                    let turns = 50.0 * t + 4.5 * (1.0 - math::exp(-t / 0.03));
                    0.9 * math::sin(std::f32::consts::TAU * turns) * math::exp(-t / 0.12)
                }
                1 => {
                    let drum = math::sin(std::f32::consts::TAU * 180.0 * t);
                    (0.6 * h[i] + 0.4 * drum) * math::exp(-t / 0.06)
                }
                _ => 0.0,
            };
            hit + hat
        })
        .collect()
}

/// A bass, a chord and a swell: nothing above 3 kHz.
fn low_music(n: usize) -> Vec<f32> {
    let tau = std::f32::consts::TAU;
    (0..n)
        .map(|i| {
            let t = i as f32 / SR;
            let swell = 0.6 + 0.4 * math::sin(tau * 1.5 * t);
            let chord = [220.0, 277.2, 329.6, 1_318.5, 2_637.0]
                .iter()
                .enumerate()
                .map(|(k, hz)| math::sin(tau * hz * t + k as f32) / (2.0 + k as f32))
                .sum::<f32>();
            swell * (0.5 * math::sin(tau * 55.0 * t) + 0.35 * chord)
        })
        .collect()
}

fn play(s: &LimSettings, l: &[f32], r: &[f32], block: usize) -> (Vec<f32>, Vec<f32>) {
    let mut t = Terminus::new(SR);
    t.set(s);
    t.reset();
    let (mut a, mut b) = (l.to_vec(), r.to_vec());
    for (x, y) in a.chunks_mut(block).zip(b.chunks_mut(block)) {
        t.process(x, y, None);
    }
    (a, b)
}

fn exact(l: &[f32], r: &[f32]) -> f32 {
    let both: Vec<f32> = l.iter().zip(r).flat_map(|(a, b)| [*a, *b]).collect();
    ExactPeak::new()
        .read(&both, 2, &mut || true)
        .expect("never told to stop")
}

fn set(style: LimStyle, gain_db: f32, clip: f32, true_peak: bool) -> LimSettings {
    LimSettings {
        style,
        gain_db,
        clip,
        ceiling_db: -1.0,
        true_peak,
        ..LimSettings::default()
    }
}

/// The bar: at a ceiling of −1 dB an exact meter reads no more than 0.05 dB over it on
/// drums, and 0.1 on white noise, in every style, driven +4 … +18 dB.
#[test]
fn an_exact_meter_reads_the_ceiling_held() {
    let n = 36_000;
    let mut missed = Vec::new();
    for (name, l, r, most) in [
        ("noise", noise(n, 1), noise(n, 2), 0.1),
        ("drums", drums(n), drums(n), 0.05),
    ] {
        for (style, clip) in [
            (LimStyle::Clean, 0.0),
            (LimStyle::Punch, 0.0),
            (LimStyle::Loud, 0.0),
            (LimStyle::Bus, 0.0),
            (LimStyle::Safe, 0.0),
            (LimStyle::Loud, 1.0),
        ] {
            for gain in [4.0, 8.0, 18.0] {
                let (a, b) = play(&set(style, gain, clip, true), &l, &r, 512);
                let over = db(exact(&a, &b)) + 1.0;
                let case = format!("{name}, {style:?}, clipper {clip}, {gain:+} dB: {over:+.3} dB");
                eprintln!("{case}");
                if !(-0.3..=most).contains(&over) {
                    missed.push(case);
                }
            }
        }
    }
    assert!(missed.is_empty(), "{} missed: {missed:#?}", missed.len());
}

/// What comes out, past the delay, as one number.
fn print(s: &LimSettings, l: &[f32], r: &[f32]) -> u64 {
    let (a, b) = play(s, l, r, 333);
    let from = latency_of(s, SR);
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    for v in a[from..from + 30_000].iter().chain(&b[from..from + 30_000]) {
        h = (h ^ v.to_bits() as u64).wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// Never within 0.05 dB of the ceiling, never touched; and with True peak off nothing is
/// other than it was. The numbers were printed by the unit as it stood before this stage
/// was added to it (`DSP_VERSION` 27).
#[test]
fn what_is_not_over_comes_out_as_it_did_before() {
    let n = 32_000;
    let at = |x: Vec<f32>, under: f32| {
        let k = math::db_to_gain(-1.0 - under) / exact(&x, &x);
        x.iter().map(|v| v * k).collect::<Vec<f32>>()
    };
    let (d, w, low) = (
        at(drums(n), 0.05),
        at(noise(n, 9), 0.05),
        at(low_music(n), 1.0),
    );
    let (clean, loud) = (LimStyle::Clean, LimStyle::Loud);
    let cases = [
        (
            "drums at the edge, Clean",
            set(clean, 0.0, 0.0, true),
            &d,
            BEFORE[0],
        ),
        (
            "drums at the edge, clipper",
            set(loud, 0.0, 1.0, true),
            &d,
            BEFORE[1],
        ),
        (
            "noise at the edge, Clean",
            set(clean, 0.0, 0.0, true),
            &w,
            BEFORE[2],
        ),
        (
            "low music +8, Clean",
            set(clean, 8.0, 0.0, true),
            &low,
            BEFORE[3],
        ),
        (
            "low music +8, Bus",
            set(LimStyle::Bus, 8.0, 0.0, true),
            &low,
            BEFORE[4],
        ),
        (
            "drums +8, True peak off",
            set(loud, 8.0, 1.0, false),
            &d,
            BEFORE[5],
        ),
        (
            "noise +18, True peak off",
            set(clean, 18.0, 0.0, false),
            &w,
            BEFORE[6],
        ),
    ];
    let mut changed = Vec::new();
    for (name, s, x, was) in cases {
        let is = print(&s, x, x);
        eprintln!("{name}: 0x{is:016x}");
        if is != was {
            changed.push(name);
        }
    }
    assert!(changed.is_empty(), "changed: {changed:?}");
}

const BEFORE: [u64; 7] = [
    0xd2ad_ccb3_6207_f85d,
    0x7391_1216_90fc_eb35,
    0xb35e_88ea_92e1_6765,
    0xe1cb_fae2_e0d2_7ae5,
    0xe832_18b4_8dc5_fc7d,
    0xd5f0_37f8_e97c_0549,
    0xfdc7_8d80_66b6_a805,
];

#[test]
fn what_it_holds_does_not_depend_on_the_blocks() {
    let (l, r) = (drums(20_000), noise(20_000, 4));
    let s = set(LimStyle::Loud, 9.0, 1.0, true);
    let (rl, rr) = play(&s, &l, &r, 512);
    for block in [1usize, 7, 64, 1_000, 20_000] {
        let (a, b) = play(&s, &l, &r, block);
        assert!(
            a.iter().zip(&rl).all(|(x, y)| x.to_bits() == y.to_bits())
                && b.iter().zip(&rr).all(|(x, y)| x.to_bits() == y.to_bits()),
            "blocks of {block}"
        );
    }
}

/// The pieces of `band` against Tonsor's reader, which goes sample by sample and was
/// followed step by step in the study: the same low-passed sound, and the same levels
/// wherever one of them is over.
#[test]
fn the_band_hears_what_tonsors_reader_hears() {
    use crate::tonsor_guard::{Filters, Reader, LEVEL_DELAY};
    let n = 6_000;
    let x = [drums(n), noise(n, 5)];
    let (f, act) = (Filters::new(), 0.6f32);
    let mut one = [Reader::new(), Reader::new()];
    let mut band = band::Band::new(SR);
    let (mut at, mut over) = (0, 0);
    for piece in [1usize, 64, 7, 33, 64, 64, 2].iter().cycle() {
        if at + piece > n {
            break;
        }
        band.hear([&x[0][at..at + piece], &x[1][at..at + piece]], act);
        for i in 0..*piece {
            let r = [0, 1].map(|ch| one[ch].push(x[ch][at + i], &f));
            let was = [r[0][1].max(r[1][1]), r[0][2].max(r[1][2])];
            let (is, soft) = band.heard(i, *piece);
            for ch in 0..2 {
                assert!(
                    (soft[ch] - r[ch][0]).abs() < 2e-6,
                    "the sound at {}",
                    at + i
                );
            }
            for (is, was) in is.iter().zip(was) {
                let over_here = was > act * 1.01;
                over += usize::from(over_here);
                assert!(
                    (is - was).abs() < 5e-6 || (!over_here && *is <= act * 1.01),
                    "the level at {}: {is} for {was}",
                    (at + i).saturating_sub(LEVEL_DELAY)
                );
            }
        }
        at += piece;
    }
    assert!(over > 1_000, "{over} levels over");
}

/// The low-passed sound stays 250 ms after the last over; until it has gone the unit does
/// not rest, and then it is a new one.
#[test]
fn it_rests_once_the_last_over_is_long_past() {
    let s = set(LimStyle::Loud, 9.0, 0.0, true);
    let mut t = Terminus::new(SR);
    t.set(&s);
    t.reset();
    let (mut a, mut b) = (drums(9_000), noise(9_000, 8));
    t.process(&mut a, &mut b, None);
    let quiet = |t: &mut Terminus, n: usize| {
        let (mut a, mut b) = (vec![0f32; n], vec![0f32; n]);
        t.process(&mut a, &mut b, None);
        a.iter().chain(&b).fold(0f32, |m, v| m.max(v.abs()))
    };
    quiet(&mut t, 9_000);
    assert!(!t.safe_band.is_clear(), "it stays a quarter of a second");
    quiet(&mut t, 9_000);
    assert!(t.safe_band.is_clear());
    // The envelope and the loudness window take longer.
    assert_eq!(quiet(&mut t, 48_000 * 12), 0.0);
    assert!(t.at_rest(), "{:?}", t.rest_blocker());
}

#[test]
fn true_peak_takes_130_samples() {
    for look in [0.0, 2.0] {
        let s = |true_peak| LimSettings {
            lookahead_ms: look,
            true_peak,
            ..LimSettings::default()
        };
        assert_eq!(latency_of(&s(true), SR) - latency_of(&s(false), SR), 130);
    }
}
