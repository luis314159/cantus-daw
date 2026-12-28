//! Aula pinned (round 51, `DSP_VERSION` 30, 26 on its branch; `docs/round51/aula-bands.md`): the change that
//! gave the halls their air moved no golden — none held Aula — so nothing would have caught
//! the next one. These do.
//!
//! A short fixed phrase (a click on the left, a two-partial tone in the middle, a burst of
//! seeded noise on the right, then silence) through an Aula at its starting preset — the
//! insert as a user gets it — on the concert hall, the cathedral, the plate and the spring:
//! the engine's own unit, its response built as the live engine builds it
//! (`EffectMemory::build`), 48 kHz, processed in blocks of 512 and of 333, which must agree
//! to the bit before the render is hashed (SHA-256 of the samples' little-endian bytes,
//! left then right).
//!
//! `CANTUS_GOLDEN_DUMP=<folder>` writes each render there (`aula_<room>.f32`, raw
//! little-endian, left block then right block), so a reviewed `DSP_VERSION` bump can state
//! how far each moved.

use cantus_core::{EffectKind, EffectSpec};
use cantus_engine::fx::aula as unit;
use cantus_engine::{EffectMemory, FxUnit};
use sha2::{Digest, Sha256};

const SR: f32 = 48_000.0;
/// The render's length: the phrase (1.2 s) and two seconds of its tail.
const SECONDS: f32 = 3.2;

/// The phrase, left and right.
fn phrase() -> (Vec<f32>, Vec<f32>) {
    let n = (SECONDS * SR) as usize;
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    // A click on the left.
    l[0] = 0.8;
    // A tone in the middle at 0.3 s: 220 Hz and its third partial, falling over 0.25 s.
    let at = (0.3 * SR) as usize;
    for i in 0..(0.25 * SR) as usize {
        let t = i as f32 / SR;
        let fall = cantus_dsp::math::exp(-t / 0.08);
        let v = 0.3
            * fall
            * (cantus_dsp::math::sin(std::f32::consts::TAU * 220.0 * t)
                + 0.4 * cantus_dsp::math::sin(std::f32::consts::TAU * 660.0 * t));
        l[at + i] += v;
        r[at + i] += v;
    }
    // A burst of seeded noise at 0.9 s, mostly on the right, 60 ms.
    let at = (0.9 * SR) as usize;
    let mut x: u64 = 0x2545_f491_4f6c_dd1d;
    for i in 0..(0.06 * SR) as usize {
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        let w = ((x >> 40) as f32 / (1u64 << 23) as f32 - 1.0) * 0.25;
        r[at + i] += w;
        l[at + i] += 0.3 * w;
    }
    (l, r)
}

/// The room `ir` at the insert's starting preset, through the engine's unit in `block`s:
/// left then right.
fn render(ir: f32, block: usize) -> Vec<f32> {
    let mut spec: EffectSpec = cantus_core::starting::starting_spec(EffectKind::Aula);
    spec.set("ir", ir).unwrap();
    let mut u = unit::Unit::new(SR);
    u.configure(&spec);
    if let Some(need) = u.memory_need() {
        let _ = u.supply(EffectMemory::build(need, SR));
    }
    let (mut l, mut r) = phrase();
    let n = l.len();
    let mut at = 0;
    while at < n {
        let end = (at + block).min(n);
        u.process(&mut l[at..end], &mut r[at..end], None);
        at = end;
    }
    l.extend_from_slice(&r);
    l
}

/// With `CANTUS_GOLDEN_DUMP=<folder>`, the render's samples there.
fn golden_dump(name: &str, samples: &[f32]) {
    if let Some(dir) = std::env::var_os("CANTUS_GOLDEN_DUMP") {
        let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        std::fs::write(
            std::path::Path::new(&dir).join(format!("{name}.f32")),
            bytes,
        )
        .expect("write the golden's samples");
    }
}

fn hash(samples: &[f32]) -> String {
    let mut h = Sha256::new();
    for s in samples {
        h.update(s.to_le_bytes());
    }
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

/// The pinned renders, by room: `(name, ir index, SHA-256)`. Pinned at `DSP_VERSION` 30 (26 on its branch).
const GOLDEN: [(&str, f32, &str); 4] = [
    (
        "concert",
        7.0,
        "18e25a0d10b829aef7ad1898c7fa06d2df6836dde88afaf5b464a17eacfda024",
    ),
    (
        "cathedral",
        9.0,
        "cddf4ae45e9882081f81d107957b7331f0b7aef66aee0d93abf1937810ec1aad",
    ),
    (
        "plate",
        10.0,
        "b9d52d0ab4aca0e3cf16d3214b25a90bedfe3737f0b913a35d4d548532d2a10c",
    ),
    (
        "spring",
        13.0,
        "7f3c5bcf81e80f76491f2c224b422950a30ec8db0e9097feafcc9b89a7bdad0f",
    ),
];

#[test]
fn aula_at_its_starting_preset_renders_as_pinned() {
    let mut moved = Vec::new();
    for (name, ir, want) in GOLDEN {
        let a = render(ir, 512);
        let b = render(ir, 333);
        assert!(a == b, "{name}: the render depends on the block size");
        let peak = a.iter().fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(peak > 0.01, "{name} is silent");
        golden_dump(&format!("aula_{name}"), &a);
        let got = hash(&a);
        if got != want {
            moved.push(format!("{name}: {got} (peak {peak:.4})"));
        }
    }
    assert!(
        moved.is_empty(),
        "Aula renders other bits: if that was meant, bump DSP_VERSION, state the size of the \
         change (CANTUS_GOLDEN_DUMP) and pin again:\n{}",
        moved.join("\n")
    );
}
