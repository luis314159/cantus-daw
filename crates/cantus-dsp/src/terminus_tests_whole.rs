//! A whole recording on many threads is one unit's output, to the bit (round 51).

use super::whole::{cut, whole};
use super::*;

const SR: f32 = 8_000.0;

/// Something like a song, with loud and quiet parts: bass, hits, noise, and a rest.
fn song(frames: usize, ch: usize) -> Vec<f32> {
    let mut s = 0x2545_f491u32;
    let mut out = Vec::with_capacity(frames * ch);
    for i in 0..frames {
        let t = i as f32 / SR;
        let level = [1.0, 0.25, 1.6, 0.0, 0.9, 1.2][(t / 4.7) as usize % 6];
        let hit = math::exp(-12.0 * (t * 2.3).fract());
        for c in 0..ch {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            let n = s as f32 / u32::MAX as f32 * 2.0 - 1.0;
            let bass = math::sin(std::f32::consts::TAU * (55.0 + c as f32) * t);
            out.push(level * (0.4 * bass + 0.7 * hit * n + 0.05 * n));
        }
    }
    out
}

/// The live unit over it all, its meters on, in the host's blocks.
fn live(s: &LimSettings, x: &[f32], ch: usize, drive: f32) -> Vec<f32> {
    let mut t = Terminus::new(SR);
    t.set(s);
    t.reset();
    let (frames, late) = (x.len() / ch, t.latency());
    let side = |c: usize| -> Vec<f32> {
        (0..frames + late)
            .map(|f| x.get(f * ch + c).map_or(0.0, |v| v * drive))
            .collect()
    };
    let (mut l, mut r) = (side(0), side(ch - 1));
    for (l, r) in l.chunks_mut(256).zip(r.chunks_mut(256)) {
        t.process(l, r, None);
    }
    (late..frames + late)
        .flat_map(|f| [l[f], r[f]].into_iter().take(ch))
        .collect()
}

fn same(a: &[f32], b: &[f32], what: &str) {
    assert_eq!(a.len(), b.len(), "{what}");
    let first = a
        .iter()
        .zip(b)
        .position(|(a, b)| a.to_bits() != b.to_bits());
    assert_eq!(first, None, "{what}: the first sample that differs");
}

#[test]
fn on_any_number_of_threads_it_is_the_live_unit_to_the_bit() {
    let frames = (SR * 47.3) as usize;
    let mut again = 0;
    for ch in [1, 2] {
        let x = song(frames, ch);
        for style in [
            LimStyle::Clean,
            LimStyle::Punch,
            LimStyle::Loud,
            LimStyle::Bus,
            LimStyle::Safe,
        ] {
            for (true_peak, drive) in [(true, 2.5), (true, 0.3), (false, 2.5)] {
                let s = LimSettings {
                    style,
                    true_peak,
                    lookahead_ms: 5.0,
                    ..LimSettings::default()
                };
                let one = live(&s, &x, ch, drive);
                for threads in [1, 2, 3, 16] {
                    let (many, n) = cut(&s, SR, (&x, ch, drive), threads, &|| true).unwrap();
                    let what = format!("{style:?}, tp {true_peak}, {ch} ch, {threads} threads");
                    same(&one, &many, &what);
                    again += n;
                }
            }
        }
    }
    println!("stretches made again: {again}");
}

/// A peak so high that it is still being let go when the next unit starts: the joint does
/// not match, and the stretch is made again.
#[test]
fn a_joint_that_does_not_match_is_not_used() {
    let frames = (SR * 32.0) as usize;
    let mut x = song(frames, 2);
    x.iter_mut().for_each(|v| *v *= 0.05);
    for at in [8.95, 18.95] {
        let f = (SR * at) as usize;
        x[2 * f] = 90.0;
    }
    let s = LimSettings {
        style: LimStyle::Safe,
        lookahead_ms: 5.0,
        ..LimSettings::default()
    };
    let one = live(&s, &x, 2, 1.0);
    for threads in [2, 3] {
        let (many, again) = cut(&s, SR, (&x, 2, 1.0), threads, &|| true).unwrap();
        assert!(again > 0, "nothing was made again");
        same(&one, &many, "with a peak before the joint");
    }
}

/// What cannot be cut goes through one unit; nothing at all, a word to stop.
#[test]
fn what_cannot_be_cut_is_not_and_it_can_be_stopped() {
    let x = song((SR * 25.0) as usize, 2);
    for s in [
        LimSettings {
            clip: 0.5,
            ..LimSettings::default()
        },
        LimSettings {
            dc_filter: true,
            ..LimSettings::default()
        },
        LimSettings {
            monitor: Monitor::Match,
            ..LimSettings::default()
        },
        LimSettings {
            dither: DITHER_BITS.len() - 1,
            ..LimSettings::default()
        },
    ] {
        let many = whole(&s, SR, &x, 2, 2.0, 4, &|| true).unwrap();
        same(&live(&s, &x, 2, 2.0), &many, &format!("{s:?}"));
    }
    let s = LimSettings::default();
    assert_eq!(whole(&s, SR, &[], 2, 1.0, 4, &|| true), Some(vec![]));
    assert_eq!(whole(&s, SR, &x, 2, 1.0, 4, &|| false), None);
}
