//! **Model 7's golden** (round 45, ADR 0173, `DSP_VERSION` 25): what a struck piece sounds like,
//! pinned to the bit, so that no refactor can change it while every other test still passes.
//!
//! Until this file model 7 had internal consistency — a baked take is the live stroke to the
//! bit, any chunking renders the same bits, a control at its default touches nothing — and no
//! stored answer: nothing said what a struck drum *is*, so a change to the contact, the wires or
//! the field could pass the whole suite (`docs/round43/tympanum.md`, "What model 7 is not guarded
//! by"). Here every struck piece is rendered through the kit's own path (`Pulsus`, model 7) and
//! hashed:
//!
//! - **each piece alone, live**, three strokes at three velocities (soft, mezzo, the hardest),
//!   each struck while the last still rings — so the wander between strokes, the contact at
//!   three speeds and the restrike are all inside the hash;
//! - **each piece baked** (ADR 0169), on a small bake of two layers and two takes, struck at
//!   both layers, between them (the in-zone level correction) and again past the takes (the
//!   takes coming round);
//! - **the whole kit at once**, the pieces hearing each other (the kick's air in the snare's
//!   wires);
//!
//! and every one of them **at two block sizes, which must agree to the bit before the hash is
//! read**, so the golden can never pin a chunking artefact.
//!
//! What it does not cover is said in ADR 0173: the plates join it as they are wired into the
//! kit, and the engine's own path (the microphones, the room, a `Unit`) is pinned beside the
//! unit's tests (`cantus-engine`'s `tympanum_tests.rs`, `model_3_s_groove_is_pinned`).
//!
//! `CANTUS_GOLDEN_DUMP=<folder>` writes each render (`m7_<name>.f32`, raw little-endian), so a
//! re-bless can state how far each golden moved (`tools/tympanum-phys/golden_delta.py`).

use crate::pulsus::bake::{bake, BakeSpec};
use crate::pulsus::{DrumVoice, PadSettings, Pulsus};
use std::sync::Arc;

const SR: f32 = 48_000.0;

/// The struck pieces: (name, the measured table whose place it takes, its key).
const PIECES: [(&str, u8, u8); 5] = [
    ("kick", 4, 36),
    ("snare", 5, 38),
    ("tom1", 6, 48),
    ("tom2", 7, 45),
    ("tom3", 8, 41),
];

fn pad(table: u8, bus: u8) -> PadSettings {
    let mut s = PadSettings::of(DrumVoice::HiHat, 0);
    s.model = 5;
    s.measured = table;
    s.id = 1 + bus as u16;
    s.bus = bus;
    s.tune = 0.0;
    s.decay = 1.0;
    s.gain = 1.0;
    s.click = 1.0;
    s
}

/// A model 7 kit of the given pieces, each on its own bus (bus = its index here).
fn kit(pieces: &[(u8, u8)]) -> Pulsus {
    let mut p = Pulsus::new(SR);
    p.enable_measured();
    p.set_measured_gen(7);
    p.set_kit(3, 9, 4, false);
    p.set_pad_count(pieces.len());
    for (i, (table, key)) in pieces.iter().enumerate() {
        p.set_pad(i, *key, &pad(*table, i as u8));
    }
    p
}

/// Play `events` — (frame, key, velocity) — over `n` frames in blocks of `block`, every bus
/// into its own buffer, interleaved bus by bus: `out[bus][2 * frame + {0, 1}]`.
fn play(
    p: &mut Pulsus,
    events: &[(usize, u8, u8)],
    n: usize,
    block: usize,
    buses: usize,
) -> Vec<Vec<f32>> {
    let mut out = vec![vec![0.0f32; 2 * n]; buses];
    let mut at = 0;
    let mut e = 0;
    let mut tag = 1u64;
    while at < n {
        while e < events.len() && events[e].0 <= at {
            p.note_on(events[e].1, events[e].2, tag);
            tag += 1;
            e += 1;
        }
        let next = events.get(e).map_or(n, |x| x.0.min(n));
        let end = (at + block).min(next.max(at + 1)).min(n);
        p.process_buses(end - at, &mut |bus, off, l, r| {
            let o = &mut out[(bus as usize).min(buses - 1)];
            for (i, (a, b)) in l.iter().zip(r).enumerate() {
                o[2 * (at + off + i)] += *a;
                o[2 * (at + off + i) + 1] += *b;
            }
        });
        at = end;
    }
    out
}

/// FNV-1a over the samples' bits, little-endian: stable on every machine and every build.
fn hash(x: &[Vec<f32>]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for lane in x {
        for v in lane {
            for b in v.to_bits().to_le_bytes() {
                h ^= b as u64;
                h = h.wrapping_mul(0x0000_0100_0000_01b3);
            }
        }
    }
    h
}

/// `CANTUS_GOLDEN_DUMP=<folder>`: the render's samples, bus after bus.
fn dump(name: &str, x: &[Vec<f32>]) {
    if let Some(dir) = std::env::var_os("CANTUS_GOLDEN_DUMP") {
        let bytes: Vec<u8> = x
            .iter()
            .flat_map(|l| l.iter().flat_map(|s| s.to_le_bytes()))
            .collect();
        std::fs::write(
            std::path::Path::new(&dir).join(format!("m7_{name}.f32")),
            bytes,
        )
        .expect("write the golden's samples");
    }
}

/// Render at two block sizes, insist they agree to the bit, and give the hash.
fn pinned(
    name: &str,
    mut make: impl FnMut() -> Pulsus,
    events: &[(usize, u8, u8)],
    n: usize,
    buses: usize,
) -> u64 {
    let a = play(&mut make(), events, n, 64, buses);
    let b = play(&mut make(), events, n, 480, buses);
    assert!(
        a == b,
        "{name}: blocks of 64 and of 480 render other bits — a golden of either would pin the chunking"
    );
    assert!(
        a.iter().flatten().any(|v| v.abs() > 1.0e-4),
        "{name}: silent"
    );
    dump(name, &a);
    let h = hash(&a);
    eprintln!("model 7 golden {name}: {h:#018x}");
    h
}

/// Three strokes, soft, mezzo and the hardest, each struck while the last still rings.
fn strokes(key: u8) -> [(usize, u8, u8); 3] {
    [(0, key, 30), (12_000, key, 80), (24_000, key, 127)]
}

/// The small bake the golden is made on: two layers, two takes, short — what a bake is, at a
/// size a test can afford.
fn small_bake() -> BakeSpec {
    BakeSpec {
        velocities: vec![40, 110],
        takes: 2,
        longest_s: 0.6,
        ..BakeSpec::default()
    }
}

/// (name, live, baked) for each piece, and the whole kit — `DSP_VERSION` 25.
///
/// Recorded 2026-12-05 on `r45/tympanum` from the struck voice exactly as beta.19 and beta.20
/// shipped it (`git diff 4ab2c5dec -- crates/cantus-dsp/src/pulsus*.rs` is empty): **no sample
/// moved** at the commit that pinned it, so the size of that change is zero by construction.
const GOLDEN_PIECES: [(&str, u64, u64); 5] = [
    ("kick", 0xe966_5d11_c5f2_1c05, 0xbbb3_3514_0a66_65f1),
    ("snare", 0x4cc1_a8ed_6b08_9d01, 0x02f0_9944_1363_866d),
    ("tom1", 0x0ec1_6905_7437_56bd, 0xd129_76a3_ffa7_e1c1),
    ("tom2", 0x2b02_fc82_46cb_d649, 0xc769_1ddb_7e1d_b579),
    ("tom3", 0x69f8_318e_6749_8fa1, 0xfb5b_cdbe_07a8_c1d1),
];
/// The five pieces together, hearing each other — recorded with [`GOLDEN_PIECES`].
const GOLDEN_KIT: u64 = 0x3b51_1910_bd3a_eb31;

#[test]
fn each_struck_piece_renders_the_bits_it_is_pinned_to_live_and_baked() {
    let mut got = Vec::new();
    for (name, table, key) in PIECES {
        let live = pinned(
            &format!("{name}_live"),
            || kit(&[(table, key)]),
            &strokes(key),
            36_000,
            1,
        );
        let b = Arc::new(bake(table, &small_bake(), SR).expect("a struck piece stands there"));
        let baked = pinned(
            &format!("{name}_baked"),
            || {
                let mut p = kit(&[(table, key)]);
                assert!(p.set_baked(table, 0, Some(b.clone())));
                p
            },
            // both layers, one between them, and the takes coming round
            &[
                (0, key, 40),
                (9_600, key, 110),
                (19_200, key, 75),
                (28_800, key, 40),
            ],
            36_000,
            1,
        );
        got.push((name, live, baked));
    }
    let want: Vec<(&str, u64, u64)> = GOLDEN_PIECES.to_vec();
    assert_eq!(
        got, want,
        "model 7's struck pieces render other bits: if that was meant, bump DSP_VERSION and state \
         the size of the change (CANTUS_GOLDEN_DUMP, tools/tympanum-phys/golden_delta.py)"
    );
}

#[test]
fn the_struck_kit_together_renders_the_bits_it_is_pinned_to() {
    let pieces: Vec<(u8, u8)> = PIECES.iter().map(|p| (p.1, p.2)).collect();
    // A fill over the kit: the kick under everything (its air reaches the snare's wires), the
    // snare's backbeat, the three toms down, a flam on the snare.
    let events = [
        (0, 36, 120),
        (0, 38, 30),
        (6_000, 36, 90),
        (12_000, 38, 118),
        (12_480, 38, 60),
        (18_000, 48, 100),
        (21_000, 45, 100),
        (24_000, 41, 110),
        (24_000, 36, 127),
        (30_000, 38, 96),
    ];
    let h = pinned("kit", || kit(&pieces), &events, 42_000, pieces.len());
    assert_eq!(
        h, GOLDEN_KIT,
        "model 7's kit renders other bits: if that was meant, bump DSP_VERSION and state the size \
         of the change (CANTUS_GOLDEN_DUMP, tools/tympanum-phys/golden_delta.py)"
    );
}
