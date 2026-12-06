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
fn a_touched_harmonic_sounds_its_pitch_without_vibrato_as_bright_as_recorded() {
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
    // As bright against arco as a recorded harmonic against the same player's arco (Poppy
    // Crum's G4, CC0: 1.03 over the first 100 ms, about 1.3 held — `tools/roll/measure.py`),
    // within the held figure's ±25 % or at most a quarter darker than arco.
    let held = brightness(&w(&harm)) / brightness(&w(&plain));
    println!("harmonic held brightness against arco {held:.2}");
    assert!((0.75..=1.63).contains(&held), "{held}");
}

/// The normalised autocorrelation at `hz`'s period over `x` (`tools/roll/measure.py`'s
/// clarity): near 1 for a periodic tone, low for noise.
fn clarity(x: &[f32], hz: f32) -> f32 {
    let lag = (SR / hz).round() as usize;
    let (u, v) = (&x[..x.len() - lag], &x[lag..]);
    let (mut uv, mut uu, mut vv) = (0.0f64, 0.0f64, 0.0f64);
    for (a, b) in u.iter().zip(v) {
        let (a, b) = (*a as f64, *b as f64);
        uv += a * b;
        uu += a * a;
        vv += b * b;
    }
    (uv / (uu * vv).sqrt().max(1e-30)) as f32
}

/// From where it reaches a twentieth of its peak.
fn from_onset(x: &[f32]) -> &[f32] {
    let peak = x.iter().fold(0f32, |m, v| m.max(v.abs()));
    let at = x.iter().position(|v| v.abs() > 0.05 * peak).unwrap_or(0);
    &x[at..]
}

#[test]
fn a_touched_harmonic_speaks_cleanly_from_its_attack() {
    // Bowed with the stopped string's attack force, the touched string was noise for its first
    // 100 ms (3.3 times as bright as arco, periodicity 0.10): its attack is the touched
    // bowing's now. The recording's first 100 ms: 1.03 as bright as arco, periodic (0.92).
    let plain = render(81, None, 0.6, 256);
    let harm = render(
        81,
        Some(NoteHow {
            harmonic: 2,
            ..NoteHow::default()
        }),
        0.6,
        256,
    );
    let (p, h) = (from_onset(&plain), from_onset(&harm));
    let first = (0.1 * SR) as usize;
    let b = brightness(&h[..first]) / brightness(&p[..first]);
    let (ch, cp) = (
        clarity(&h[..(0.03 * SR) as usize + 55], 880.0),
        clarity(&p[..(0.03 * SR) as usize + 55], 880.0),
    );
    println!("harmonic attack: brightness against arco {b:.2}, periodicity {ch:.2} (arco {cp:.2})");
    assert!(
        b <= 1.03 * 1.25,
        "its first 100 ms as bright as arco's: {b}"
    );
    assert!(
        ch >= cp - 0.15,
        "as periodic as arco's attack: {ch} against {cp}"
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

/// The pitch's spread in cents over twelve 50 ms windows of `x` from `from` s.
fn waver(x: &[f32], from: f32, lo: f32, hi: f32) -> f32 {
    let (mut a, mut b) = (f32::MAX, 0.0f32);
    for k in 0..12 {
        let at = (from * SR) as usize + k * 2_400;
        let g = pitch(&x[at..at + 2_400], lo, hi, SR);
        a = a.min(g);
        b = b.max(g);
    }
    1200.0 * crate::math::log2(b / a)
}

/// Two overlapping notes, the second slurred from the first (legato), each with its `how`.
fn slurred(first: (u8, NoteHow), second: (u8, NoteHow)) -> Vec<f32> {
    let mut a = violin();
    let frames = (2.4 * SR) as usize;
    let (mut l, mut r) = (vec![0.0; frames], vec![0.0; frames]);
    a.note_how(1, first.1);
    a.note_on(first.0, 0.6, 1);
    let mid = (1.0 * SR) as usize;
    a.process(&mut l[..mid], &mut r[..mid]);
    a.note_how(2, second.1);
    a.note_on(second.0, 0.6, 2);
    a.note_off(first.0, 1);
    a.process(&mut l[mid..], &mut r[mid..]);
    l
}

/// Review A-M4: a slurred note takes its own harmonic (no vibrato, the touched bowing) — and a
/// plain note slurred out of a harmonic leaves the touch (its vibrato comes back).
#[test]
fn a_slur_takes_the_new_note_s_harmonic_and_leaves_the_old_one_s() {
    let harm = NoteHow {
        harmonic: 2,
        ..NoteHow::default()
    };
    let into = slurred((76, NoteHow::default()), (81, harm));
    let w_into = waver(&into, 1.6, 600.0, 1300.0);
    let out = slurred((81, harm), (76, NoteHow::default()));
    let w_out = waver(&out, 1.6, 450.0, 900.0);
    let plain = slurred((81, NoteHow::default()), (76, NoteHow::default()));
    let w_plain = waver(&plain, 1.6, 450.0, 900.0);
    println!(
        "slurred into a harmonic {w_into:.1} cents; out of one {w_out:.1}; plain {w_plain:.1}"
    );
    assert!(
        w_into < 4.0,
        "the slurred harmonic wavers {w_into:.1} cents"
    );
    assert!(
        w_plain > 8.0,
        "a plain slurred note has its vibrato: {w_plain:.1}"
    );
    assert!(
        w_out > 0.5 * w_plain,
        "out of a harmonic, the vibrato is back: {w_out:.1}"
    );
}
