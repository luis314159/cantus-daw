//! What a **baked piece** must be once it is playing in the kit (BACKLOG §4c.3): the live
//! voice's own strokes, to the bit, through the kit's own path — and, because a take keeps
//! the air the piece pushed out, the pieces beside it must not change by one sample either.
//! What it cannot do is here as well, held by a test instead of only written down: a baked
//! piece does not answer the others.

use super::*;
use crate::pulsus::struck::kit::{Bank, Strike, KICK_TABLE, SNARE_TABLE, TOM_TABLES};
use crate::pulsus::LANE_FRAMES;
use std::sync::Arc;

const SR: f32 = 48_000.0;

fn spec() -> BakeSpec {
    BakeSpec {
        velocities: vec![40, 110],
        takes: 3,
        longest_s: 1.5,
        ..BakeSpec::default()
    }
}

/// Two signals, sample for sample — saying *where* they part and by how much, never dumping
/// them (a lane is a hundred thousand numbers).
#[track_caller]
fn same(got: &[f32], want: &[f32], what: &str) {
    assert_eq!(got.len(), want.len(), "{what}: lengths");
    if let Some(i) = (0..got.len()).find(|&i| got[i] != want[i]) {
        let d = 20.0 * crate::math::log10((got[i] - want[i]).abs() + 1e-30);
        panic!(
            "{what}: they part at {i} of {} — {} against {} ({d:.1} dB apart)",
            got.len(),
            got[i],
            want[i]
        );
    }
}

fn hit(table: u8, bus: u8, vel: f32) -> Strike {
    Strike {
        table,
        piece: 0,
        bus,
        vel,
        ratio: 1.0,
        decay: 1.0,
        gain: 1.0,
    }
}

/// Strike a piece `strokes` times, each from the last one's end, and give each stroke's lane.
/// The stop rule is the bake's: render until nothing sounds or the longest allowed — **never
/// by the level**, or the piece would reach the next stroke in another state.
fn strokes_of(bank: &mut Bank, table: u8, vel: f32, strokes: usize, s: &BakeSpec) -> Vec<Vec<f32>> {
    let frames = (s.longest_s * SR) as usize;
    let mut out = Vec::new();
    for _ in 0..strokes {
        assert!(bank.strike(&hit(table, 0, vel)));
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

/// A bank whose piece plays its bake.
fn baked_bank(table: u8, s: &BakeSpec) -> (Bank, Arc<Baked>) {
    let b = Arc::new(bake(table, s, SR).expect("the piece stands there"));
    let mut bank = Bank::new(SR);
    assert!(bank.set_baked(table, 0, Some(b.clone())));
    assert!(bank.baked(table, 0));
    (bank, b)
}

/// **The one that matters here.** A piece playing its bake gives the live voice's own strokes,
/// sample for sample, through the kit's own render — on the kick, the snare and a tom, stroke
/// after stroke in order, at a soft layer and a hard one.
#[test]
fn a_baked_piece_plays_the_live_voices_own_strokes_to_the_bit() {
    let s = spec();
    for table in [KICK_TABLE, SNARE_TABLE, TOM_TABLES[0]] {
        for vel in [40.0, 110.0] {
            let live = strokes_of(&mut Bank::new(SR), table, vel, s.takes, &s);
            let (mut bank, b) = baked_bank(table, &s);
            let got = strokes_of(&mut bank, table, vel, s.takes, &s);
            let layer = b.layer_of(vel as u8);
            for (k, (a, w)) in got.iter().zip(&live).enumerate() {
                // For every sample the take holds — and it holds every sample over its floor,
                // where the live voice goes on below it (`a_take_ends_where_the_sound_does`).
                let n = b.take(layer, k).len();
                assert!(n > 480, "table {table} vel {vel} stroke {k}: {n} frames");
                assert!(
                    a.len() >= n && w.len() >= n,
                    "the lanes are shorter than {n}"
                );
                same(
                    &a[..n],
                    &w[..n],
                    &format!("table {table}, velocity {vel}, stroke {k}"),
                );
            }
        }
    }
}

/// Play a kit's two pieces together and give the lane of the piece on `bus`.
fn together(bank: &mut Bank, first: Strike, second: Strike, frames: usize, bus: u8) -> Vec<f32> {
    assert!(bank.strike(&first));
    assert!(bank.strike(&second));
    let (mut l, mut r) = (vec![0.0f32; LANE_FRAMES], vec![0.0f32; LANE_FRAMES]);
    let mut lane = Vec::new();
    while lane.len() < frames {
        let mut got = None;
        bank.render(
            &mut l,
            &mut r,
            &mut |b, left, _right| {
                if b == bus {
                    got = Some(left.to_vec());
                }
            },
            1.0,
        );
        match got {
            Some(x) => lane.extend_from_slice(&x),
            None => lane.extend(std::iter::repeat_n(0.0, LANE_FRAMES)),
        }
    }
    lane
}

/// **A baked piece still drives the others.** The snare's wires buzz under the kick because
/// the kick pushes air at them; a take keeps that air, so baking the kick leaves the live
/// snare's own sound unchanged to the bit — the half of a bake no sampler has.
#[test]
fn a_baked_kick_leaves_a_live_snares_buzz_to_the_bit() {
    let s = spec();
    let kick = hit(KICK_TABLE, 0, 110.0);
    let snare = hit(SNARE_TABLE, 1, 40.0);
    let n = 24_000;
    let live = together(&mut Bank::new(SR), kick, snare, n, 1);
    let (mut bank, _b) = baked_bank(KICK_TABLE, &s);
    let with_bake = together(&mut bank, kick, snare, n, 1);
    assert!(live.iter().any(|x| *x != 0.0), "the snare is silent");
    assert_eq!(
        with_bake, live,
        "the live snare sounds different under a baked kick"
    );
}

/// And what a bake cannot do, held here rather than only written down: a baked piece does not
/// **answer** the others — a baked snare under a kick is its own take and nothing else, where
/// the live one buzzes. (So the snare is the last piece to bake, and the kick the first.)
#[test]
fn a_baked_piece_does_not_answer_the_others() {
    let s = spec();
    let kick = hit(KICK_TABLE, 0, 110.0);
    let snare = hit(SNARE_TABLE, 1, 40.0);
    let n = 24_000;
    let live = together(&mut Bank::new(SR), kick, snare, n, 1);
    let (mut bank, b) = baked_bank(SNARE_TABLE, &s);
    let baked = together(&mut bank, kick, snare, n, 1);
    let take = b.take(b.layer_of(40), 0);
    let m = take.len().min(baked.len());
    assert_eq!(&baked[..m], &take[..m], "a baked snare is not its own take");
    assert!(
        baked[..m] != live[..m],
        "the live snare does not answer the kick either: nothing is being compared"
    );
}

/// However the blocks are cut, the same bits: a baked piece reads its take by the sample it
/// has reached, never by where a call happens to end.
#[test]
fn the_same_bits_however_the_block_is_cut() {
    let s = spec();
    let whole = |chunk: usize| {
        let (mut bank, _b) = baked_bank(KICK_TABLE, &s);
        assert!(bank.strike(&hit(KICK_TABLE, 0, 110.0)));
        let (mut l, mut r) = (vec![0.0f32; chunk], vec![0.0f32; chunk]);
        let mut lane = Vec::new();
        while lane.len() < 24_000 {
            let mut got = None;
            bank.render(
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
                None => lane.extend(std::iter::repeat_n(0.0, chunk)),
            }
        }
        lane.truncate(24_000);
        lane
    };
    let want = whole(LANE_FRAMES);
    for chunk in [1usize, 17, 64, 128, 250] {
        assert_eq!(whole(chunk), want, "in blocks of {chunk}");
    }
}

/// The velocity picks its layer and the strokes go round the takes in order — the same rule
/// the live voice's own variation follows, which is what the bake was made from.
#[test]
fn a_velocity_picks_its_layer_and_the_strokes_go_round() {
    let s = spec();
    let (mut bank, b) = baked_bank(KICK_TABLE, &s);
    let one = |bank: &mut Bank, vel: f32| {
        assert!(bank.strike(&hit(KICK_TABLE, 0, vel)));
        let (mut l, mut r) = (vec![0.0f32; LANE_FRAMES], vec![0.0f32; LANE_FRAMES]);
        let mut got = Vec::new();
        bank.render(
            &mut l,
            &mut r,
            &mut |bus, left, _right| {
                if bus == 0 {
                    got = left.to_vec();
                }
            },
            1.0,
        );
        got
    };
    // A soft stroke, then two more: takes 0, 1, 2 of the soft layer, then round again.
    for k in 0..5usize {
        let got = one(&mut bank, 40.0);
        let want = &b.take(0, k)[..LANE_FRAMES];
        same(&got, want, &format!("stroke {k}, soft (take {})", k % 3));
        // (let it end before the next one, so the takes do not pile up)
        let (mut l, mut r) = (vec![0.0f32; LANE_FRAMES], vec![0.0f32; LANE_FRAMES]);
        for _ in 0..((1.5 * SR) as usize / LANE_FRAMES) {
            bank.render(&mut l, &mut r, &mut |_, _, _| {}, 1.0);
        }
    }
    // A harder stroke is the hard layer's take — and at the take the piece's own count of
    // strokes has reached (five so far), because the bake's take *k* is its *k*-th stroke:
    // the round robin is the piece's, not each layer's.
    let hard = one(&mut bank, 110.0);
    same(
        &hard,
        &b.take(1, 5)[..LANE_FRAMES],
        "the sixth stroke, hard",
    );
}

/// Taking the bake back gives the live voice again, from rest — a piece is never left half
/// baked (the owner edits a drum and hears it computed again, which is the default policy).
#[test]
fn taking_the_bake_back_gives_the_live_voice_again() {
    let s = spec();
    let (mut bank, _b) = baked_bank(KICK_TABLE, &s);
    assert!(bank.strike(&hit(KICK_TABLE, 0, 110.0)));
    assert!(bank.any(), "a baked take is sounding");
    assert!(bank.set_baked(KICK_TABLE, 0, None));
    assert!(!bank.baked(KICK_TABLE, 0));
    assert!(
        !bank.any(),
        "the take goes on sounding after its bake is gone"
    );
    // ...and from here it is the live voice, as if the bake had never been there.
    let want = strokes_of(&mut Bank::new(SR), KICK_TABLE, 110.0, 1, &s);
    let got = strokes_of(&mut bank, KICK_TABLE, 110.0, 1, &s);
    let n = got[0].len().min(want[0].len());
    assert!(n > 480);
    assert_eq!(&got[0][..n], &want[0][..n]);
}

/// **Two kit pieces that ask for one table are two drums.** A kit may hold more toms than
/// there are struck tom drums — the studio kit's four toms pick their table by diameter, so
/// two of them both ask for table 6 — and if they shared one place, the second's stroke would
/// re-tune the first while it still rang, and neither could be baked without the other. Each
/// takes a place of its own, and a stroke on one leaves the other's ring untouched, to the bit.
#[test]
fn two_pieces_asking_for_one_table_are_two_drums() {
    let table = TOM_TABLES[0];
    let one = |bank: &mut Bank, piece: u8, vel: f32| {
        assert!(bank.strike(&Strike {
            table,
            piece,
            bus: piece,
            vel,
            ratio: 1.0,
            decay: 1.0,
            gain: 1.0,
        }));
    };
    // Piece 2 alone, rendered a while: what its ring is.
    let lane_of = |bank: &mut Bank, bus: u8, frames: usize| {
        let (mut l, mut r) = (vec![0.0f32; LANE_FRAMES], vec![0.0f32; LANE_FRAMES]);
        let mut lane = Vec::new();
        while lane.len() < frames {
            let mut got = None;
            bank.render(
                &mut l,
                &mut r,
                &mut |b, left, _right| {
                    if b == bus {
                        got = Some(left.to_vec());
                    }
                },
                1.0,
            );
            match got {
                Some(x) => lane.extend_from_slice(&x),
                None => lane.extend(std::iter::repeat_n(0.0, LANE_FRAMES)),
            }
        }
        lane
    };
    let mut alone = Bank::new(SR);
    one(&mut alone, 2, 110.0);
    let want = lane_of(&mut alone, 2, 24_000);

    // The same, with piece 3 struck in the middle of it: piece 2's ring is its own.
    let mut both = Bank::new(SR);
    one(&mut both, 2, 110.0);
    let first = lane_of(&mut both, 2, 4_800);
    one(&mut both, 3, 110.0);
    let rest = lane_of(&mut both, 2, 19_200);
    let got: Vec<f32> = first.into_iter().chain(rest).collect();
    let n = got.len().min(want.len());
    assert!(n > 12_000, "{n} frames");
    same(
        &got[..n],
        &want[..n],
        "the other tom disturbed this one's ring",
    );
    // ...and the two really are both sounding, on their own buses.
    assert!(lane_of(&mut both, 3, 2_400).iter().any(|x| *x != 0.0));
}

/// And each of them is baked on its own: a bake belongs to a kit piece, not to a table.
#[test]
fn each_of_two_pieces_on_one_table_is_baked_on_its_own() {
    let s = spec();
    let table = TOM_TABLES[0];
    let b = Arc::new(bake(table, &s, SR).expect("the tom"));
    let mut bank = Bank::new(SR);
    assert!(bank.set_baked(table, 2, Some(b)));
    assert!(bank.baked(table, 2), "piece 2 is baked");
    assert!(!bank.baked(table, 3), "piece 3 was baked with it");
    assert!(
        bank.set_baked(table, 3, None),
        "piece 3 takes its own place"
    );
    assert!(bank.baked(table, 2), "piece 3 took piece 2's bake away");
}

/// What a bake **weighs**, at each floor it could stop at and for each piece: `cargo test
/// --release -p cantus-dsp --lib bake_weight -- --ignored --nocapture`. What the default's
/// floor was chosen by, and what the face promises before it starts.
#[test]
#[ignore]
fn bake_weight() {
    for table in [KICK_TABLE, SNARE_TABLE, TOM_TABLES[0], TOM_TABLES[2]] {
        let mut line = format!("table {table}:");
        for floor in [-96.0f32, -84.0, -72.0, -60.0] {
            let s = BakeSpec {
                floor_db: floor,
                ..BakeSpec::default()
            };
            let b = bake(table, &s, SR).expect("the piece");
            line += &format!(
                "  {floor:.0} dB → {:.1} MB (longest {:.2} s)",
                b.bytes() as f64 / (1024.0 * 1024.0),
                b.longest() as f32 / SR
            );
        }
        println!("{line}");
    }
}

/// What a bake is **for**: `cargo test --release -p cantus-dsp --lib baked_cost -- --ignored
/// --nocapture`. A busy kick, thirty seconds, live and then baked — measured in one run, each
/// best of three, so the two readings are a comparison and not two afternoons (RELEASING L3).
/// Round 43 measured the struck kit at 106.8 % of a core: this is the share a finished piece
/// gives back.
#[test]
#[ignore]
fn baked_cost() {
    use crate::pulsus::{DrumVoice, PadSettings, Pulsus};
    let s = BakeSpec {
        velocities: vec![40, 70, 100, 127],
        takes: 3,
        longest_s: 2.0,
        ..BakeSpec::default()
    };
    let baked = Arc::new(bake(KICK_TABLE, &s, SR).expect("the kick"));
    let kit = |on: bool| {
        let mut p = Pulsus::new(SR);
        p.enable_measured();
        p.set_measured_gen(7);
        p.set_kit(3, 5, 4, false);
        p.set_pad_count(1);
        let mut pad = PadSettings::of(DrumVoice::HiHat, 0);
        (pad.model, pad.measured, pad.id, pad.bus) = (5, KICK_TABLE, 1, 0);
        (pad.tune, pad.decay, pad.gain, pad.click) = (0.0, 1.0, 1.0, 1.0);
        p.set_pad(0, 36, &pad);
        if on {
            assert!(p.set_baked(KICK_TABLE, 0, Some(baked.clone())));
        }
        p
    };
    let seconds = 30.0f64;
    let run = |on: bool| {
        let mut best = f64::MAX;
        for _ in 0..3 {
            let mut p = kit(on);
            let mut tag = 0u64;
            let blocks = (seconds * SR as f64 / LANE_FRAMES as f64) as usize;
            let t = std::time::Instant::now();
            for i in 0..blocks {
                // a four-on-the-floor at 120 bpm: a stroke every half second
                if i % ((0.5 * SR as f64 / LANE_FRAMES as f64) as usize).max(1) == 0 {
                    tag += 1;
                    p.note_on(36, 100 + (tag % 3) as u8 * 9, tag);
                }
                p.process_buses(LANE_FRAMES, &mut |_, _, a, _| {
                    std::hint::black_box(a.first());
                });
            }
            best = best.min(t.elapsed().as_secs_f64());
        }
        best
    };
    let live = run(false);
    let played = run(true);
    println!(
        "the kick, 30 s: live {:.2} % of a core, baked {:.2} % — {:.0}× cheaper",
        100.0 * live / seconds,
        100.0 * played / seconds,
        live / played.max(1e-9)
    );
    assert!(
        played < live * 0.25,
        "a baked piece costs {:.0} % of the live one",
        100.0 * played / live
    );
}

/// Two strokes closer than a take is long ring over each other, as a sampler's voices do —
/// what the live voice does instead (the same heads, still moving) a bake cannot hold.
#[test]
fn strokes_closer_than_a_take_ring_over_each_other() {
    let s = spec();
    let (mut bank, _b) = baked_bank(KICK_TABLE, &s);
    let (mut l, mut r) = (vec![0.0f32; LANE_FRAMES], vec![0.0f32; LANE_FRAMES]);
    let mut lane = Vec::new();
    let mut take = |bank: &mut Bank, lane: &mut Vec<f32>| {
        let mut got = None;
        bank.render(
            &mut l,
            &mut r,
            &mut |bus, left, _right| {
                if bus == 0 {
                    got = Some(left.to_vec());
                }
            },
            1.0,
        );
        lane.extend_from_slice(&got.unwrap_or_else(|| vec![0.0; LANE_FRAMES]));
    };
    assert!(bank.strike(&hit(KICK_TABLE, 0, 110.0)));
    for _ in 0..4 {
        take(&mut bank, &mut lane);
    }
    let alone = lane.len();
    assert!(bank.strike(&hit(KICK_TABLE, 0, 110.0)));
    for _ in 0..4 {
        take(&mut bank, &mut lane);
    }
    // The second stroke is added to the first one's tail: the stretch after it is not the
    // tail alone (and nothing is cut off, as a one-voice piece would do).
    let (first, second) = (&lane[..alone], &lane[alone..]);
    assert!(first.iter().any(|x| x.abs() > 1.0e-3));
    assert!(
        second.iter().fold(0.0f32, |a, x| a.max(x.abs())) > 1.0e-2,
        "the second stroke is not there"
    );
}

/// What the **whole kit** costs, live and baked: `cargo test --release -p cantus-dsp --lib
/// baked_kit_cost -- --ignored --nocapture`. The studio kit's five struck pieces playing the
/// rock groove of `tools/tympanum-phys/groove.py` for thirty seconds, measured in one run and
/// each best of three (RELEASING L3), so the two readings compare. This is the number the
/// owner asked the feature for: what a finished kit gives back to the processor.
#[test]
#[ignore]
fn baked_kit_cost() {
    use crate::pulsus::{DrumVoice, PadSettings, Pulsus};
    // (sixteenth, key, velocity): two bars at 96 bpm with ghost notes and a fill, looped.
    const GROOVE: [(f64, u8, u8); 31] = [
        (0.0, 36, 118),
        (4.0, 38, 112),
        (6.0, 36, 70),
        (7.0, 38, 30),
        (8.0, 36, 115),
        (10.0, 36, 92),
        (12.0, 38, 115),
        (14.0, 38, 26),
        (15.0, 38, 36),
        (16.0, 36, 118),
        (19.0, 36, 88),
        (20.0, 38, 112),
        (22.0, 38, 28),
        (23.0, 38, 40),
        (24.0, 36, 115),
        (26.0, 38, 96),
        (28.0, 48, 108),
        (29.0, 48, 96),
        (30.0, 45, 112),
        (31.0, 41, 116),
        (32.0, 36, 124),
        (32.0, 38, 120),
        (36.0, 38, 60),
        (38.0, 38, 80),
        (40.0, 36, 110),
        (40.0, 48, 100),
        (42.0, 45, 104),
        (44.0, 41, 110),
        (46.0, 41, 118),
        (48.0, 36, 126),
        (52.0, 38, 112),
    ];
    const PADS: [(u8, u8); 5] = [
        (36, KICK_TABLE),
        (38, SNARE_TABLE),
        (48, TOM_TABLES[0]),
        (45, TOM_TABLES[1]),
        (41, TOM_TABLES[2]),
    ];
    let s = BakeSpec::default();
    let baked: Vec<(u8, Arc<Baked>)> = PADS
        .iter()
        .map(|(_, t)| (*t, Arc::new(bake(*t, &s, SR).expect("the piece"))))
        .collect();
    let held: f64 = baked
        .iter()
        .map(|(_, b)| b.bytes() as f64 / (1024.0 * 1024.0))
        .sum();
    let kit = |on: bool| {
        let mut p = Pulsus::new(SR);
        p.enable_measured();
        p.set_measured_gen(7);
        p.set_kit(3, 9, 4, false);
        p.set_pad_count(PADS.len());
        for (i, (key, table)) in PADS.iter().enumerate() {
            let mut pad = PadSettings::of(DrumVoice::HiHat, 0);
            (pad.model, pad.measured, pad.id, pad.bus) = (5, *table, i as u16 + 1, 0);
            (pad.tune, pad.decay, pad.gain, pad.click) = (0.0, 1.0, 1.0, 1.0);
            p.set_pad(i, *key, &pad);
        }
        if on {
            for (t, b) in &baked {
                assert!(p.set_baked(*t, 0, Some(b.clone())), "table {t}");
            }
        }
        p
    };
    let seconds = 30.0f64;
    // a sixteenth at 96 bpm, in frames, and the loop's length
    let step = 60.0 / 96.0 / 4.0 * SR as f64;
    let bar = 64.0 * step;
    let run = |on: bool| {
        let mut best = f64::MAX;
        for _ in 0..3 {
            let mut p = kit(on);
            let frames = (seconds * SR as f64) as usize;
            let mut hits: Vec<(usize, u8, u8)> = Vec::new();
            let mut round = 0usize;
            while (round as f64) * bar < frames as f64 {
                for (sixteenth, key, vel) in GROOVE {
                    hits.push(((round as f64 * bar + sixteenth * step) as usize, key, vel));
                }
                round += 1;
            }
            hits.sort();
            let (mut at, mut next, mut tag) = (0usize, 0usize, 0u64);
            let t = std::time::Instant::now();
            while at < frames {
                while next < hits.len() && hits[next].0 <= at {
                    tag += 1;
                    p.note_on(hits[next].1, hits[next].2, tag);
                    next += 1;
                }
                p.process_buses(LANE_FRAMES, &mut |_, _, a, _| {
                    std::hint::black_box(a.first());
                });
                at += LANE_FRAMES;
            }
            best = best.min(t.elapsed().as_secs_f64());
        }
        best
    };
    let live = run(false);
    let played = run(true);
    println!(
        "the five-piece kit, the rock groove, 30 s: live {:.2} % of a core, baked {:.2} % — \
         {:.0}× cheaper, holding {held:.0} MB",
        100.0 * live / seconds,
        100.0 * played / seconds,
        live / played.max(1e-9)
    );
    assert!(
        played < live * 0.35,
        "a baked kit costs {:.0} % of the live one",
        100.0 * played / live
    );
}
