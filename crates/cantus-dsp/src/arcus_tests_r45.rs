//! r45:roll — Arcus's touched harmonic and col legno (ADR 0171): a note without them plays to
//! the bit as before; each measured on the violin.

use super::tables::Instrument;
use super::*;

const SR: f32 = 48_000.0;

fn violin() -> Arcus {
    let mut a = Arcus::new(SR);
    a.set(&ArcusSettings {
        instrument: Instrument::Violin,
        ..ArcusSettings::default()
    });
    a
}

/// One note at `key` played with `how`, `secs` long, in blocks of `block`.
fn render(key: u8, how: Option<NoteHow>, secs: f32, block: usize) -> Vec<f32> {
    let mut a = violin();
    if let Some(h) = how {
        a.note_how(3, h);
    }
    a.note_on(key, 0.6, 3);
    let frames = (secs * SR) as usize;
    let (mut l, mut r) = (vec![0.0; frames], vec![0.0; frames]);
    for at in (0..frames).step_by(block) {
        let n = block.min(frames - at);
        a.process(&mut l[at..at + n], &mut r[at..at + n]);
    }
    l
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

/// The share of the energy in the first difference: higher is brighter.
fn brightness(x: &[f32]) -> f32 {
    let d: f32 = x.windows(2).map(|w| (w[1] - w[0]) * (w[1] - w[0])).sum();
    d / x.iter().map(|v| v * v).sum::<f32>().max(1e-20)
}

/// The pitch of a window: the lag between `lo` and `hi` Hz with the highest normalised
/// autocorrelation, refined by a parabola (zero crossings count a plucked string's partials).
fn pitch(x: &[f32], lo: f32, hi: f32, sr: f32) -> f32 {
    let (min_lag, max_lag) = ((sr / hi).floor() as usize, (sr / lo).ceil() as usize);
    let n = x.len().saturating_sub(max_lag + 1);
    let r = |lag: usize| -> f64 {
        let (mut xy, mut xx, mut yy) = (0.0f64, 0.0f64, 0.0f64);
        for i in 0..n {
            let (a, b) = (x[i] as f64, x[i + lag] as f64);
            xy += a * b;
            xx += a * a;
            yy += b * b;
        }
        xy / (xx * yy).sqrt().max(1e-30)
    };
    let (mut best, mut at) = (f64::MIN, min_lag);
    for lag in min_lag..=max_lag {
        let v = r(lag);
        if v > best {
            best = v;
            at = lag;
        }
    }
    let (a, b, c) = (r(at - 1), best, r(at + 1));
    let d = (a - c) / (2.0 * (a - 2.0 * b + c)).min(-1e-12);
    sr / (at as f64 + d.clamp(-0.5, 0.5)) as f32
}

fn bits(x: &[f32]) -> Vec<u32> {
    x.iter().map(|v| v.to_bits()).collect()
}

#[test]
fn a_note_without_the_new_techniques_plays_to_the_bit_as_before() {
    for block in [256, 61] {
        let plain = render(69, None, 0.8, block);
        let empty = render(69, Some(NoteHow::default()), 0.8, block);
        assert_eq!(bits(&plain), bits(&empty), "block {block}");
    }
}

#[test]
fn a_touched_harmonic_sounds_its_pitch_without_vibrato_and_purer() {
    let plain = render(81, None, 1.2, 256);
    let harm = render(
        81,
        Some(NoteHow {
            harmonic: 2,
            ..NoteHow::default()
        }),
        1.2,
        256,
    );
    let w = |x: &[f32]| x[(0.5 * SR) as usize..(1.1 * SR) as usize].to_vec();
    assert!(rms(&w(&harm)) > 0.0);
    let f = pitch(&w(&harm), 600.0, 1300.0, SR);
    let a5 = 880.0;
    assert!((f / a5 - 1.0).abs() < 0.01, "sounds A5: {f}");
    // No vibrato: the pitch over short windows stays within two cents.
    let mut lo = f32::MAX;
    let mut hi = 0.0f32;
    for k in 0..12 {
        let at = (0.5 * SR) as usize + k * 2_400;
        let g = pitch(&harm[at..at + 2_400], 600.0, 1300.0, SR);
        lo = lo.min(g);
        hi = hi.max(g);
    }
    let cents = 1200.0 * crate::math::log2(hi / lo);
    assert!(cents < 4.0, "the harmonic wavers {cents:.1} cents");
    assert!(
        brightness(&w(&harm)) < brightness(&w(&plain)),
        "the bow far from the node's segment's bridge: purer"
    );
}

#[test]
fn col_legno_battuto_is_a_short_struck_note_and_tratto_a_thin_noisy_one() {
    let battuto = render(
        69,
        Some(NoteHow {
            wood: Some(Wood::Battuto),
            ..NoteHow::default()
        }),
        1.0,
        256,
    );
    let peak = battuto.iter().fold(0f32, |m, x| m.max(x.abs()));
    assert!(peak > 0.0, "it sounds");
    let late = rms(&battuto[(0.6 * SR) as usize..(0.9 * SR) as usize]);
    assert!(
        20.0 * crate::math::log10(late / peak) < -30.0,
        "struck, not bowed: it dies away"
    );
    let plain = render(69, None, 1.0, 256);
    let tratto = render(
        69,
        Some(NoteHow {
            wood: Some(Wood::Tratto),
            ..NoteHow::default()
        }),
        1.0,
        256,
    );
    let w = |x: &[f32]| x[(0.4 * SR) as usize..(0.9 * SR) as usize].to_vec();
    assert!(rms(&w(&tratto)) < rms(&w(&plain)), "thinner than the hair");
    assert_ne!(bits(&tratto), bits(&plain));
}
