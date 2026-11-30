//! What a bake must be (BACKLOG §4c.3): the physics itself and not a model of it — so the
//! decisive test is that a baked take equals the live voice's own stroke **to the bit**, at
//! every layer and in order. The rest guard what the face promises: the level law across the
//! layers, a take that ends where the sound ends, the same bits twice, and a bake that is a
//! piece and never a mix.

use super::*;
use crate::pulsus::struck::kit::{Bank, Strike, KICK_TABLE, SNARE_TABLE, TOM_TABLES};
use crate::pulsus::LANE_FRAMES;

const SR: f32 = 48_000.0;

/// A small bake: two layers, two takes, short — the shape of every test here.
fn spec() -> BakeSpec {
    BakeSpec {
        velocities: vec![40, 110],
        takes: 2,
        longest_s: 1.5,
        ..BakeSpec::default()
    }
}

/// The same piece struck the same way by the kit itself, take after take from rest: what a
/// bake has to equal. **The stop rule is the bake's own**, written again here and not borrowed:
/// render until nothing sounds or the longest allowed — never by the level, or the piece would
/// reach the next stroke in another state.
fn live(table: u8, vel: u8, strokes: usize, s: &BakeSpec) -> Vec<Vec<f32>> {
    let frames = (s.longest_s * SR) as usize;
    let mut bank = Bank::new(SR);
    let mut out = Vec::new();
    for _ in 0..strokes {
        assert!(bank.strike(&Strike {
            table,
            piece: 0,
            bus: 0,
            vel: vel as f32,
            ratio: s.ratio,
            decay: s.decay,
            gain: s.gain,
        }));
        let (mut l, mut r) = (vec![0.0f32; LANE_FRAMES], vec![0.0f32; LANE_FRAMES]);
        let mut lane = Vec::new();
        while lane.len() < frames {
            let mut got = None;
            let sounded = bank.render(
                &mut l,
                &mut r,
                &mut |bus, left, _right| {
                    if bus == 0 {
                        got = Some(left.to_vec());
                    }
                },
                1.0,
            );
            match got {
                Some(x) => lane.extend_from_slice(&x),
                None => break,
            }
            if !sounded {
                break;
            }
        }
        out.push(lane);
    }
    out
}

/// **The one that matters.** A baked take is the live voice's own stroke, sample for sample:
/// every layer, every take in order, on the kick, the snare (its wires included) and a tom.
#[test]
fn a_baked_take_is_the_live_voices_own_stroke_to_the_bit() {
    let s = spec();
    for table in [KICK_TABLE, SNARE_TABLE, TOM_TABLES[0]] {
        let baked = bake(table, &s, SR).expect("the piece stands there");
        assert_eq!(baked.velocities, vec![40u8, 110]);
        assert_eq!(baked.per_layer, 2);
        for (layer, &vel) in baked.velocities.iter().enumerate() {
            let want = live(table, vel, s.takes, &s);
            for (k, want) in want.iter().enumerate() {
                let got = baked.take(layer, k);
                let n = got.len().min(want.len());
                assert!(n > 480, "table {table} layer {vel} take {k}: {n} frames");
                assert_eq!(
                    &got[..n],
                    &want[..n],
                    "table {table}, velocity {vel}, take {k}: the bake is not the stroke"
                );
            }
        }
    }
}

/// Two takes of one layer are two different strokes — the variation is the voice's own, drawn
/// from the piece's count of strokes and not from the sound — and the layers differ too.
#[test]
fn its_takes_differ_from_each_other_and_its_layers_from_each_other() {
    let baked = bake(KICK_TABLE, &spec(), SR).expect("the kick");
    assert!(
        baked.take(0, 0) != baked.take(0, 1),
        "two takes of a layer are the same stroke"
    );
    assert!(baked.take(0, 0) != baked.take(1, 0), "two layers are alike");
    // Beyond what was baked it repeats, and says so by doing it (the round robin §4c.3 names).
    assert_eq!(baked.take(0, 0), baked.take(0, 2), "the round robin wraps");
    assert_eq!(baked.take(0, 1), baked.take(0, 3));
}

/// A bake is made of what the piece does, so a harder layer is louder — the level law the
/// measured pieces follow within 1.5 dB, here between the layers themselves.
#[test]
fn a_harder_layer_is_louder() {
    let s = BakeSpec {
        velocities: vec![20, 60, 100, 127],
        takes: 1,
        longest_s: 1.0,
        ..BakeSpec::default()
    };
    for table in [KICK_TABLE, SNARE_TABLE] {
        let baked = bake(table, &s, SR).expect("the piece");
        let db = |x: &[f32]| {
            let e: f32 = x.iter().map(|v| v * v).sum();
            10.0 * crate::math::log10(e / x.len().max(1) as f32 + 1e-30)
        };
        let levels: Vec<f32> = (0..baked.velocities.len())
            .map(|l| db(baked.take(l, 0)))
            .collect();
        for w in levels.windows(2) {
            assert!(
                w[1] > w[0] + 0.5,
                "table {table}: the layers do not grow: {levels:?}"
            );
        }
    }
}

/// A take ends where the sound ends: it holds every sample above its floor and no long silence
/// after it, and it never runs past the longest it was allowed.
#[test]
fn a_take_ends_where_the_sound_does() {
    let s = BakeSpec {
        velocities: vec![110],
        takes: 1,
        longest_s: 2.0,
        floor_db: -80.0,
        ..BakeSpec::default()
    };
    let baked = bake(KICK_TABLE, &s, SR).expect("the kick");
    let t = baked.take(0, 0);
    assert!(t.len() <= (2.0 * SR) as usize, "{} frames", t.len());
    let peak = t.iter().fold(0.0f32, |a, v| a.max(v.abs()));
    let gate = peak * crate::math::powf(10.0, -80.0 / 20.0);
    let tail = (TAIL_MS * 0.001 * SR) as usize;
    let quiet = t.iter().rev().take_while(|v| v.abs() <= gate).count();
    assert!(
        quiet <= tail + 64,
        "{quiet} frames of silence kept, {tail} allowed"
    );
    // ...and what it kept is not silence: the last stretch over the floor is in it.
    assert!(peak > 1e-4, "the take is silent: peak {peak}");
}

/// The same bake twice is the same bake — on any machine, because the voice's own draws are
/// the piece's count of strokes and nothing else.
#[test]
fn baking_twice_gives_the_same_bits() {
    let s = spec();
    assert_eq!(bake(KICK_TABLE, &s, SR), bake(KICK_TABLE, &s, SR));
}

/// A bake is a piece, never a mix: baked alone, the kick holds nothing of a snare struck
/// beside it in the kit (the exchange between the pieces is the kit's, not the file's).
#[test]
fn a_bake_holds_only_its_own_piece() {
    let s = spec();
    let alone = bake(SNARE_TABLE, &s, SR).expect("the snare");
    // The same strokes in a kit where the kick sounds too: the snare's lane then answers it,
    // so the live lane and the bake differ — which is exactly what the bake must not carry.
    let mut bank = Bank::new(SR);
    assert!(bank.strike(&Strike {
        table: KICK_TABLE,
        piece: 0,
        bus: 0,
        vel: 127.0,
        ratio: 1.0,
        decay: 1.0,
        gain: 1.0,
    }));
    assert!(bank.strike(&Strike {
        table: SNARE_TABLE,
        piece: 0,
        bus: 1,
        vel: 40.0,
        ratio: 1.0,
        decay: 1.0,
        gain: 1.0,
    }));
    let (mut l, mut r) = (vec![0.0f32; LANE_FRAMES], vec![0.0f32; LANE_FRAMES]);
    let mut with_kick = Vec::new();
    while with_kick.len() < 4_800 {
        let mut got = None;
        bank.render(
            &mut l,
            &mut r,
            &mut |bus, left, _right| {
                if bus == 1 {
                    got = Some(left.to_vec());
                }
            },
            1.0,
        );
        match got {
            Some(x) => with_kick.extend_from_slice(&x),
            None => break,
        }
    }
    let baked = alone.take(0, 0);
    let n = with_kick.len().min(baked.len());
    assert!(n > 2_400, "{n} frames to compare");
    assert!(
        with_kick[..n] != baked[..n],
        "the snare sounds the same whether the kick is there or not"
    );
}

/// A table no struck piece stands in cannot be baked, and says so rather than baking silence.
#[test]
fn a_table_with_no_struck_piece_is_not_baked() {
    for table in [0u8, 1, 2, 3, 9, 42] {
        assert!(bake(table, &spec(), SR).is_none(), "table {table}");
    }
}

/// It says how far it has got, layer by layer, and it gives up where it is told to — whole or
/// nothing, never half a kit's worth of velocities (the face's progress and its *Stop*).
#[test]
fn it_says_how_far_it_has_got_and_stops_where_it_is_told() {
    let s = spec();
    let mut seen = Vec::new();
    let got = bake_with(KICK_TABLE, &s, SR, &mut |done, all| {
        seen.push((done, all));
        true
    });
    let all = s.velocities.len() * s.takes;
    assert_eq!(seen, vec![(0, all), (s.takes, all)], "one call a layer");
    // Told to stop at the second layer, it gives nothing back at all.
    assert_eq!(got, bake(KICK_TABLE, &s, SR), "the same bake either way");
    assert!(bake_with(KICK_TABLE, &s, SR, &mut |done, _| done == 0).is_none());
    assert!(bake_with(KICK_TABLE, &s, SR, &mut |_, _| false).is_none());
}

/// What the face must be able to say before it starts: how much it will hold — its sound and
/// the air beside it, which is the half that keeps the kit around it unchanged.
#[test]
fn it_says_how_much_it_holds() {
    let baked = bake(KICK_TABLE, &spec(), SR).expect("the kick");
    let bytes = baked.bytes();
    let takes: usize = (0..baked.velocities.len())
        .flat_map(|l| (0..baked.per_layer).map(move |k| (l, k)))
        .map(|(l, k)| baked.take(l, k).len() * 4)
        .sum();
    assert_eq!(bytes, 2 * takes, "the air is stored beside the sound");
    assert!(bytes > 4 * 4_800, "{bytes} bytes for four takes of a kick");
    // Sample for sample: a take and its air are one stroke.
    for l in 0..baked.velocities.len() {
        for k in 0..baked.per_layer {
            assert_eq!(baked.take(l, k).len(), baked.press(l, k).len());
        }
    }
}

/// A velocity between layers plays the layer at or under it, and one under the softest plays
/// the softest (what a sampled kit does, and what the measured pieces' law expects).
#[test]
fn a_velocity_plays_the_layer_at_or_under_it() {
    let baked = bake(KICK_TABLE, &spec(), SR).expect("the kick");
    assert_eq!(baked.layer_of(1), 0);
    assert_eq!(baked.layer_of(39), 0);
    assert_eq!(baked.layer_of(40), 0);
    assert_eq!(baked.layer_of(109), 0);
    assert_eq!(baked.layer_of(110), 1);
    assert_eq!(baked.layer_of(127), 1);
}

/// A velocity **between** layers is brought to the level its own velocity asks for, read
/// straight between the two layers' measured levels — what a sampled kit does inside a zone,
/// and the only way a ghost note is not several dB wrong. At a layer's own velocity the gain
/// is exactly 1, so a stroke there is still the live voice to the bit; nothing is
/// extrapolated past the softest or the hardest layer.
#[test]
fn a_velocity_between_layers_is_brought_to_its_own_level() {
    let s = BakeSpec {
        velocities: vec![40, 80, 120],
        takes: 1,
        longest_s: 0.6,
        ..BakeSpec::default()
    };
    let b = bake(KICK_TABLE, &s, SR).expect("the kick");
    assert_eq!(b.levels.len(), 3, "a level a layer");
    for w in b.levels.windows(2) {
        assert!(
            w[1] > w[0] + 0.5,
            "the layers' levels do not grow: {:?}",
            b.levels
        );
    }
    // exactly 1 where a layer stands, and under the softest and over the hardest
    for vel in [40u8, 80, 120, 127, 1, 39] {
        assert_eq!(b.gain_for(vel), 1.0, "velocity {vel}");
    }
    // between them: the level between the layers', to a hundredth of a dB
    for (vel, layer) in [(50u8, 0usize), (60, 0), (70, 0), (90, 1), (110, 1)] {
        let (a, c) = (b.velocities[layer], b.velocities[layer + 1]);
        let x = (vel - a) as f32 / (c - a) as f32;
        let want = b.levels[layer] + x * (b.levels[layer + 1] - b.levels[layer]);
        let got = b.levels[layer] + 20.0 * crate::math::log10(b.gain_for(vel));
        assert!(
            (got - want).abs() < 0.01,
            "velocity {vel}: {got:.2} dB where its velocity asks {want:.2}"
        );
        assert!(b.gain_for(vel) > 1.0, "velocity {vel} is not brought up");
    }
}
