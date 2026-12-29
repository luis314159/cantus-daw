//! Model 5's rules: silent without its state and at rest, the same bits however a block is
//! cut, one object per piece (a re-strike adds to the ring), a hat's closed stroke and its
//! pedal choke the open ring, a harder hit louder and brighter, every piece comes to rest.

use super::super::{DrumVoice, PadSettings, Pulsus, MEASURED_FOOT};

#[test]
fn the_tables_blob_reads_and_round_trips_to_the_byte() {
    let blob = include_bytes!("pulsus_measured.bin");
    let t = super::data::decode(blob).expect("this build reads its own blob");
    assert!(t.len() >= 8, "crash, hat, ride, kick, snare, three toms");
    assert!(
        super::data::encode(&t) == blob.as_slice(),
        "decode then encode: the same bytes"
    );
    // A blob of another version is refused, not misread.
    let mut other = blob.to_vec();
    other[4] = 9;
    assert!(super::data::decode(&other).is_none());
    assert!(super::data::decode(&blob[..blob.len() - 1]).is_none());
}

/// The owner's "iuuu" (drums-gen 2): no layer's band swells after its peak — 40 of 128
/// layers rose 11-22 dB between 2.2 and 3.2 s, once per hit, a whistle as the cymbal died.
#[test]
fn no_band_swells_after_its_peak() {
    let blob = include_bytes!("pulsus_measured.bin");
    let tables = super::data::decode(blob).expect("this build reads its own blob");
    let mut swells = Vec::new();
    for t in &tables {
        for (si, s) in t.states.iter().enumerate() {
            for l in &s.layers {
                for b in 0..super::NB {
                    let e = &l.env[b * super::NBP..(b + 1) * super::NBP];
                    let peak = (0..super::NBP)
                        .max_by(|&i, &j| e[i].total_cmp(&e[j]))
                        .unwrap_or(0);
                    for k in peak + 1..super::NBP {
                        if e[k] > e[k - 1] + 0.02 {
                            swells.push((t.id, si, l.vel, b, k, e[k] - e[k - 1]));
                        }
                    }
                }
            }
        }
    }
    assert!(
        swells.is_empty(),
        "bands rising after their peak: {swells:?}"
    );
}

const SR: f32 = 48_000.0;

fn pad(table: u8, id: u16, bus: u8) -> PadSettings {
    let mut s = PadSettings::of(DrumVoice::HiHat, 0);
    s.model = 5;
    s.measured = table;
    s.id = id;
    s.bus = bus;
    s.tune = 0.0;
    s.decay = 1.0;
    s.gain = 1.0;
    s.click = 1.0;
    s.pedal = table & !MEASURED_FOOT == 2;
    s
}

/// A kit of the crash (key 49), the closed and open hat (42, 46) and its foot (44).
fn kit(on: bool) -> Pulsus {
    let mut p = Pulsus::new(SR);
    if on {
        p.enable_measured();
    }
    p.set_kit(3, 7, 4, false);
    p.set_pad_count(4);
    p.set_pad(0, 49, &pad(1, 1, 0));
    let mut closed = pad(2, 2, 1);
    closed.openness = 0.0;
    p.set_pad(1, 42, &closed);
    let mut open = pad(2, 3, 1);
    open.openness = 0.95;
    p.set_pad(2, 46, &open);
    p.set_pad(3, 44, &pad(2 | MEASURED_FOOT, 4, 1));
    p
}

/// `events` (frame, key, velocity; key 0 a pedal move to `velocity / 127`) rendered in
/// blocks of `block`: the summed lanes.
fn play(p: &mut Pulsus, events: &[(usize, u8, u8)], n: usize, block: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; n];
    let mut at = 0;
    let mut e = 0;
    while at < n {
        while e < events.len() && events[e].0 <= at {
            let (_, key, vel) = events[e];
            if key == 0 {
                p.controller(4, vel as f32 / 127.0);
            } else {
                p.note_on(key, vel, e as u64 + 1);
            }
            e += 1;
        }
        let next = events.get(e).map_or(n, |x| x.0.max(at + 1));
        let c = (n - at).min(block).min(next - at);
        p.process_buses(c, &mut |_, off, l, r| {
            for (i, (a, b)) in l.iter().zip(r).enumerate() {
                out[at + off + i] += 0.5 * (a + b);
            }
        });
        at += c;
    }
    out
}

fn rms(x: &[f32]) -> f32 {
    (x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32).sqrt()
}

/// Spectral centroid by zero crossings' proxy: the first difference's RMS over the RMS.
fn brightness(x: &[f32]) -> f32 {
    let d: Vec<f32> = x.windows(2).map(|w| w[1] - w[0]).collect();
    rms(&d) / rms(x).max(1e-20)
}

const GROOVE: [(usize, u8, u8); 9] = [
    (100, 49, 110),
    (2_000, 42, 80),
    (9_000, 46, 100),
    (15_000, 42, 70),
    (21_000, 49, 60),
    (21_000, 46, 127),
    (30_000, 0, 0),
    (31_000, 44, 90),
    (40_000, 42, 127),
];

#[test]
fn silent_without_its_state_and_at_rest() {
    let mut p = kit(false);
    let x = play(&mut p, &GROOVE, 50_000, 256);
    assert!(
        x.iter().all(|v| *v == 0.0),
        "a model 5 pad without its bank is silent"
    );
    let mut p = kit(true);
    let mut called = false;
    assert!(!p.process_buses(512, &mut |_, _, _, _| called = true));
    assert!(!called, "nothing struck, nothing rendered");
}

#[test]
fn the_same_bits_however_the_block_is_cut() {
    let base = play(&mut kit(true), &GROOVE, 60_000, 512);
    assert!(rms(&base) > 1e-4, "it sounds");
    for block in [1, 37, 64, 256, 333] {
        let x = play(&mut kit(true), &GROOVE, 60_000, block);
        assert!(x == base, "block {block} differs");
    }
}

#[test]
fn a_restrike_adds_to_the_ring_on_one_object() {
    let mut p = kit(true);
    let two = play(&mut p, &[(0, 49, 100), (24_000, 49, 100)], 48_000, 512);
    let m = p.measured.as_deref().unwrap();
    assert_eq!(
        m.objects.iter().filter(|o| o.active).count(),
        1,
        "one crash"
    );
    let one = play(&mut kit(true), &[(0, 49, 100)], 48_000, 512);
    // After the second hit, the crash rings louder than the first alone at that time.
    assert!(rms(&two[30_000..48_000]) > 1.3 * rms(&one[30_000..48_000]));
}

#[test]
fn a_crash_struck_while_it_rings_blooms_brighter() {
    // A 80 a second after a 127 adds more than a 80 on its own would (in power, and in its
    // highs): the ring's energy blooms the new hit.
    let first = play(&mut kit(true), &[(0, 49, 127)], 72_000, 512);
    let both = play(
        &mut kit(true),
        &[(0, 49, 127), (48_000, 49, 80)],
        72_000,
        512,
    );
    let alone = play(&mut kit(true), &[(48_000, 49, 80)], 72_000, 512);
    let w = 48_000..52_800;
    let p = |x: &[f32]| rms(x) * rms(x);
    let hi = |x: &[f32]| {
        let d: Vec<f32> = x.windows(2).map(|w| w[1] - w[0]).collect();
        p(&d)
    };
    assert!(p(&both[w.clone()]) > 1.1 * (p(&first[w.clone()]) + p(&alone[w.clone()])));
    assert!(hi(&both[w.clone()]) > 1.1 * (hi(&first[w.clone()]) + hi(&alone[w])));
}

#[test]
fn a_closed_stroke_and_the_pedal_choke_the_open_hat() {
    let open = play(&mut kit(true), &[(0, 46, 110)], 40_000, 256);
    let closed = play(
        &mut kit(true),
        &[(0, 46, 110), (9_600, 42, 40)],
        40_000,
        256,
    );
    let pedal = play(
        &mut kit(true),
        &[(0, 0, 127), (1, 46, 110), (9_600, 0, 0)],
        40_000,
        256,
    );
    let late = 9_600 + 9_600..40_000;
    assert!(rms(&open[late.clone()]) > 1e-4);
    assert!(
        rms(&closed[late.clone()]) < 0.05 * rms(&open[late.clone()]),
        "closed stroke chokes"
    );
    assert!(
        rms(&pedal[late.clone()]) < 0.05 * rms(&open[late]),
        "the pedal chokes"
    );
    // The foot claps as it closes on the ringing hat.
    assert!(rms(&pedal[9_600..10_600]) > rms(&pedal[late_frames()]));
}

fn late_frames() -> std::ops::Range<usize> {
    30_000..40_000
}

#[test]
fn harder_is_louder_and_brighter() {
    for key in [49u8, 42, 46] {
        let soft = play(&mut kit(true), &[(0, key, 40)], 24_000, 512);
        let hard = play(&mut kit(true), &[(0, key, 127)], 24_000, 512);
        let w = 0..4_800;
        assert!(
            rms(&hard[w.clone()]) > 3.0 * rms(&soft[w.clone()]),
            "key {key} louder"
        );
        // The crash's colour climbs with the force (DRSKit's 2.2 → 5 kHz); the recorded
        // hats' does not, so neither do the tables'.
        if key == 49 {
            assert!(
                brightness(&hard[w.clone()]) > brightness(&soft[w]),
                "brighter"
            );
        }
    }
}

#[test]
fn every_piece_comes_to_rest() {
    let mut p = kit(true);
    play(&mut p, &GROOVE, 60_000, 512);
    // The crash's longest mode rings some seconds: a minute is far past it.
    for _ in 0..(60.0 * SR) as usize / 4_096 {
        p.process_buses(4_096, &mut |_, _, _, _| {});
    }
    assert!(!p.measured.as_deref().unwrap().any(), "all at rest");
    assert!(!p.process_buses(512, &mut |_, _, _, _| {}));
}

/// The cost of a busy groove's cymbals (16th-note hats opening every bar, a crash every
/// bar, 30 s): run with `cargo test --release -p cantus-dsp --lib busy_groove -- --ignored
/// --nocapture`. Prints the share of one core.
#[test]
#[ignore]
fn busy_groove_cost() {
    let mut ev = Vec::new();
    let sixteenth = 6_000; // 120 bpm
    for step in 0..240usize {
        let at = step * sixteenth;
        let key = if step % 16 == 14 { 46 } else { 42 };
        ev.push((at, key, 70 + (step % 4) as u8 * 15));
        if step % 16 == 0 {
            ev.push((at, 49, 110));
        }
    }
    let n = 240 * sixteenth;
    let t = std::time::Instant::now();
    let x = play(&mut kit(true), &ev, n, 256);
    let s = t.elapsed().as_secs_f64();
    eprintln!(
        "busy groove: {:.2} s of sound in {:.3} s: {:.1} % of a core (rms {:.4})",
        n as f64 / SR as f64,
        s,
        100.0 * s / (n as f64 / SR as f64),
        rms(&x)
    );
}

/// The drums: the kick (36), the snare's head, rim and stick (38, 40, 37), a tom (45).
fn drums() -> Pulsus {
    let mut p = Pulsus::new(SR);
    p.enable_measured();
    p.set_kit(3, 9, 4, false);
    p.set_pad_count(5);
    p.set_pad(0, 36, &pad(4, 1, 0));
    for (i, (key, zone)) in [(38u8, 0.0f32), (40, 0.5), (37, 1.0)].iter().enumerate() {
        let mut s = pad(5, 2 + i as u16, 1);
        s.openness = *zone;
        p.set_pad(1 + i, *key, &s);
    }
    p.set_pad(4, 45, &pad(6, 5, 2));
    p
}

/// Zero crossings per second of `x` (its pitch, for a drum's low ring).
fn crossings(x: &[f32]) -> f32 {
    let n = x
        .windows(2)
        .filter(|w| (w[0] < 0.0) != (w[1] < 0.0))
        .count();
    n as f32 * SR / x.len() as f32 / 2.0
}

#[test]
fn the_drums_render_the_same_bits_however_cut_and_come_to_rest() {
    let ev = [
        (0, 36, 110),
        (6_000, 38, 100),
        (12_000, 40, 120),
        (18_000, 37, 90),
        (24_000, 45, 127),
        (30_000, 36, 60),
    ];
    let base = play(&mut drums(), &ev, 72_000, 512);
    assert!(rms(&base) > 1e-4);
    for block in [1, 37, 333] {
        assert!(
            play(&mut drums(), &ev, 72_000, block) == base,
            "block {block}"
        );
    }
    let mut p = drums();
    play(&mut p, &ev, 72_000, 512);
    for _ in 0..(40.0 * SR) as usize / 4_096 {
        p.process_buses(4_096, &mut |_, _, _, _| {});
    }
    assert!(!p.measured.as_deref().unwrap().any(), "at rest");
}

#[test]
fn a_hard_tom_starts_sharp_and_falls() {
    // The low ring, a one-pole low-pass at 250 Hz twice: its pitch early above its pitch late.
    let x = play(&mut drums(), &[(0, 45, 127)], 48_000, 512);
    let a = 1.0 - crate::math::exp(-std::f32::consts::TAU * 250.0 / SR);
    let (mut y1, mut y2) = (0.0f32, 0.0f32);
    let lo: Vec<f32> = x
        .iter()
        .map(|v| {
            y1 += a * (v - y1);
            y2 += a * (y1 - y2);
            y2
        })
        .collect();
    let early = crossings(&lo[480..4_800]);
    let late = crossings(&lo[14_400..28_800]);
    assert!(early > late * 1.02, "early {early} Hz, late {late} Hz");
}

/// A drum's onset is its head's push, the same hit after hit (round 40, drums-gen: each
/// mode's phase and early part measured, blob version 2): two hard kicks' first 6 ms below
/// ~300 Hz nearly the same shape, though every hit draws its own variation — where random
/// phases (version 1) made each a different smear.
#[test]
fn a_drum_starts_with_the_same_push_each_hit() {
    let k = super::table(4).expect("the kick");
    assert!(
        k.states[0]
            .layers
            .iter()
            .all(|l| l.ets > 0.0 && l.ph.len() == k.hz.len()),
        "the studio kick's layers carry their onset"
    );
    let low = |x: &[f32]| {
        let a = 1.0 - crate::math::exp(-std::f32::consts::TAU * 300.0 / SR);
        let (mut y1, mut y2) = (0.0f32, 0.0f32);
        x.iter()
            .map(|v| {
                y1 += a * (v - y1);
                y2 += a * (y1 - y2);
                y2
            })
            .collect::<Vec<f32>>()
    };
    // Two kicks a second apart, each a hit of its own (another note, another draw).
    let x = play(
        &mut drums(),
        &[(0, 36, 120), (48_000, 36, 120)],
        96_000,
        512,
    );
    let (a, b) = (low(&x[..288]), low(&x[48_000..48_288]));
    let dot: f32 = a.iter().zip(&b).map(|(p, q)| p * q).sum();
    let corr = dot / (rms(&a) * rms(&b) * a.len() as f32).max(1e-30);
    assert!(corr > 0.8, "the two pushes' correlation {corr}");
}

/// The cost of a busy full kit (kick, snare, toms, hats, crash, ride; 16ths, 30 s), and of
/// each piece alone: `cargo test --release -p cantus-dsp --lib full_kit_cost -- --ignored
/// --nocapture`. Prints the share of one core, **for every generation in one run** — 5 and 6
/// the measured tables, 7 the struck pieces where they stand (round 43: it had never been run
/// at 7, so every per-piece cost in the plan and in the cymbals' study was generation 5's, and
/// a reading taken on another day on another machine is not a comparison).
#[test]
#[ignore]
fn full_kit_cost() {
    let pieces: [(u8, u8, u8, f32); 9] = [
        (36, 4, 0, 0.0),
        (38, 5, 1, 0.0),
        (45, 6, 2, 0.0),
        (43, 7, 3, 0.0),
        (42, 2, 4, 0.0),
        (46, 2, 4, 0.95),
        (49, 1, 5, 0.0),
        (51, 3, 6, 0.0),
        (53, 3, 6, 1.0),
    ];
    let kit = |gen: u8| {
        let mut p = Pulsus::new(SR);
        p.enable_measured();
        p.set_measured_gen(gen);
        p.set_kit(3, 5, 4, false);
        p.set_pad_count(pieces.len());
        for (i, (key, table, bus, open)) in pieces.iter().enumerate() {
            let mut s = pad(*table, i as u16 + 1, *bus);
            s.openness = *open;
            s.pedal = false;
            p.set_pad(i, *key, &s);
        }
        p
    };
    let sixteenth = 6_000;
    let mut ev = Vec::new();
    for step in 0..240usize {
        let at = step * sixteenth;
        let v = 70 + (step % 4) as u8 * 15;
        ev.push((at, if step % 16 == 14 { 46 } else { 42 }, v));
        if step % 8 == 0 {
            ev.push((at, 36, 110));
        }
        if step % 8 == 4 {
            ev.push((at, 38, 115));
        }
        if step % 4 == 2 {
            ev.push((at, 51, 90));
        }
        if step % 32 == 0 {
            ev.push((at, 49, 120));
        }
        if step % 32 == 28 {
            ev.push((at, 45, 110));
        }
        if step % 32 == 30 {
            ev.push((at, 43, 110));
        }
        if step % 64 == 60 {
            ev.push((at, 53, 100));
        }
    }
    let n = 240 * sixteenth;
    let secs = n as f64 / SR as f64;
    for gen in [5u8, 6, 7] {
        // The best of five (a busy machine only ever adds).
        let best = (0..5)
            .map(|_| {
                let t = std::time::Instant::now();
                play(&mut kit(gen), &ev, n, 256);
                t.elapsed().as_secs_f64()
            })
            .fold(f64::MAX, f64::min);
        eprintln!(
            "full kit, generation {gen}: {:.1} % of a core",
            100.0 * best / secs
        );
        for key in [36u8, 38, 45, 42, 49, 51] {
            let only: Vec<_> = ev
                .iter()
                .copied()
                .filter(|e| e.1 == key || (key == 42 && e.1 == 46) || (key == 51 && e.1 == 53))
                .collect();
            let best = (0..3)
                .map(|_| {
                    let t = std::time::Instant::now();
                    play(&mut kit(gen), &only, n, 256);
                    t.elapsed().as_secs_f64()
                })
                .fold(f64::MAX, f64::min);
            eprintln!("  key {key}: {:.2} %", 100.0 * best / secs);
        }
    }
}

/// drums-gen 3 — where a cymbal's cost goes: its modes, its bands' filters (main and side),
/// the whole render; ns per sample, one piece struck every half second.
#[test]
#[ignore]
fn cost_breakdown() {
    use super::{Bank, Strike};
    for (name, table) in [
        ("ride", 3u8),
        ("crash", 1),
        ("hat", 2),
        ("kick", 4),
        ("snare", 5),
    ] {
        let mut b = Bank::new(SR);
        let strike = |b: &mut Bank, seed: u64| {
            b.strike(&Strike {
                table,
                bus: 0,
                vel: 100.0,
                openness: 0.0,
                foot: false,
                seed,
                ratio: 1.0,
                decay: 1.0,
                gain: 1.0,
                click: 1.0,
                tilt: 0.0,
                spread: 0.0,
                wires: 1.0,
                gen: 5,
            })
        };
        let (mut l, mut r) = (vec![0.0f32; 256], vec![0.0f32; 256]);
        let n = 48_000 * 4;
        let mut whole = 0.0;
        let mut at = 0;
        let t = std::time::Instant::now();
        while at < n {
            if at % 24_064 == 0 {
                strike(&mut b, at as u64 + 1);
            }
            b.render(&mut l, &mut r, &mut |_, _, _| {}, 1.0);
            at += 256;
            whole += l[0] as f64;
        }
        let total = t.elapsed().as_secs_f64() * 1e9 / n as f64;
        let coefs = super::tick::BankCoefs {
            sr: b.sr,
            nbands: b.nbands,
            side_from: 20,
            low_to: 15,
            lp: &b.drum_lp,
            b0: &b.b0,
            a1: &b.a1,
            a2: &b.a2,
            norm: &b.norm,
        };
        let o = &mut b.objects[0];
        let live: usize = o
            .banks
            .iter()
            .map(|k| k.live.iter().filter(|x| **x).count())
            .sum();
        let flive: usize = o
            .banks
            .iter()
            .map(|k| k.flive.iter().filter(|x| **x).count())
            .sum();
        let m = 4_800;
        let mut s = 0.0;
        let (mut modes, mut bands) = (f64::MAX, f64::MAX);
        let (lo, hi) = (o.blo, o.bhi);
        for _ in 0..9 {
            let t = std::time::Instant::now();
            for _ in 0..m {
                s += o.modes().0;
            }
            modes = modes.min(t.elapsed().as_secs_f64() * 1e9 / m as f64);
            let t = std::time::Instant::now();
            for i in 0..m {
                super::tick::pair(&mut o.z, &mut o.vz, &coefs, i as f32 * 1e-6, lo, hi);
                super::tick::pair(&mut o.y, &mut o.vy, &coefs, i as f32 * 1e-6, lo, hi);
                s += o.vz[lo] + o.vy[lo];
            }
            bands = bands.min(t.elapsed().as_secs_f64() * 1e9 / m as f64);
        }
        eprintln!(
            "{name:6} whole {total:6.1} ns/sample · modes {modes:6.1} ({live} + {flive} blocks of {}) · bands {bands:6.1} ({lo}..{hi}) [{s:.1e} {whole:.1e}]",
            o.n
        );
    }
}

/// drums-gen 3 — one measured piece's dry source (main, side), for the measures:
/// `CANTUS_SOURCE_DUMP=<dir>`; each table 1–8 and 17–24 at velocities 40/80/110/127, one
/// second each, interleaved f32 main/side, `<dir>/t<id>.f32`.
#[test]
#[ignore]
fn dump_source() {
    let Some(dir) = std::env::var_os("CANTUS_SOURCE_DUMP") else {
        return;
    };
    use super::{Bank, Strike};
    for table in (1u8..=8).chain(17..=24) {
        let mut bytes = Vec::new();
        for vel in [40.0f32, 80.0, 110.0, 127.0] {
            let mut b = Bank::new(SR);
            b.strike(&Strike {
                table,
                bus: 0,
                vel,
                openness: 0.0,
                foot: false,
                seed: 7,
                ratio: 1.0,
                decay: 1.0,
                gain: 1.0,
                click: 1.0,
                tilt: 0.0,
                spread: 0.0,
                wires: 1.0,
                gen: 5,
            });
            let (mut l, mut r) = (vec![0.0f32; 256], vec![0.0f32; 256]);
            for _ in 0..(48_000 / 256) {
                let mut lane = (vec![0.0f32; 256], vec![0.0f32; 256]);
                b.render(
                    &mut l,
                    &mut r,
                    &mut |_, a, c| {
                        lane.0.copy_from_slice(a);
                        lane.1.copy_from_slice(c);
                    },
                    1.0,
                );
                for (a, c) in lane.0.iter().zip(&lane.1) {
                    bytes.extend_from_slice(&(0.5 * (a + c)).to_le_bytes());
                    bytes.extend_from_slice(&(0.5 * (a - c)).to_le_bytes());
                }
            }
        }
        std::fs::write(
            std::path::Path::new(&dir).join(format!("t{table}.f32")),
            bytes,
        )
        .unwrap();
    }
}

/// A sine of `hz` through `f` (one sample at a time), its steady RMS over its input's, dB.
fn gain_db(hz: f32, mut f: impl FnMut(f32) -> f32) -> f32 {
    let (mut ei, mut eo) = (0.0f64, 0.0f64);
    for i in 0..96_000 {
        let x = crate::math::sin(std::f32::consts::TAU * hz * i as f32 / SR);
        let y = f(x);
        if i >= 48_000 {
            ei += f64::from(x * x);
            eo += f64::from(y * y);
        }
    }
    (10.0 * crate::math::log10(eo / ei)) as f32
}

/// drums-gen 3 (cues 4 and 5): a tom's noise bands are high-passed under its fundamental
/// (eighth order) and its low bands low-passed over a kilohertz; a cymbal's bands under
/// 90 Hz; a snare's, a kick's and the studio floor tom's left as they were.
#[test]
fn a_drums_noise_rests_under_its_fundamental_and_its_low_bands_under_its_highs() {
    use super::{Bank, Strike};
    let strike = |b: &mut Bank, table: u8| {
        b.strike(&Strike {
            table,
            bus: 0,
            vel: 100.0,
            openness: 0.0,
            foot: false,
            seed: 1,
            ratio: 1.0,
            decay: 1.0,
            gain: 1.0,
            click: 1.0,
            tilt: 0.0,
            spread: 0.0,
            wires: 1.0,
            gen: 5,
        })
    };
    let mut b = Bank::new(SR);
    strike(&mut b, 7);
    let o = b.objects[0].clone();
    let f0 = super::table(7).expect("a tom").low_hz;
    assert!(f0 > 50.0 && f0 < 200.0, "a tom's fundamental: {f0} Hz");
    assert!(o.split && (o.hp_hz - f0).abs() < 1e-3, "{} Hz", o.hp_hz);
    let hp = |hz: f32| {
        let mut z = [0.0f32; 8];
        gain_db(hz, |x| super::tick::high_pass(&o.hp, &mut z, x))
    };
    assert!(hp(0.4 * f0) < -60.0, "{} dB", hp(0.4 * f0));
    assert!(hp(2.0 * f0).abs() < 0.5, "{} dB", hp(2.0 * f0));
    let lp = |hz: f32| {
        let mut z = [0.0f32; 4];
        gain_db(hz, |x| super::tick::low_pass(&b.drum_lp, &mut z, x))
    };
    assert!(lp(4_000.0) < -40.0, "{} dB", lp(4_000.0));
    assert!(lp(400.0).abs() < 0.5, "{} dB", lp(400.0));
    for (table, split, hp) in [
        (1u8, false, true),
        (3, false, true),
        (4, false, false),
        (5, false, false),
        (8, false, false),
        (24, true, true),
    ] {
        let mut b = Bank::new(SR);
        strike(&mut b, table);
        let o = &b.objects[0];
        assert_eq!(o.split, split, "table {table}");
        assert_eq!(o.hp_hz > 0.0, hp, "table {table}: {} Hz", o.hp_hz);
    }
}

/// Every table's level against velocity, through Pulsus (round 42, tympanum-real): the first
/// 80 ms's RMS of three hits (three seeds) at each of the law's velocities — what
/// `tools/tympanum-real/law.py` reads (each table's law applied: run it with an empty `LAW` to
/// read the tables as they are). Run with `cargo test --release -p
/// cantus-dsp --lib level_law_dump -- --ignored --nocapture`.
#[test]
#[ignore]
fn level_law_dump() {
    // (r42:tympanum-real: and model 6's drums, `six NN:`, with `LAW6` as it is)
    let runs = [1u8, 2, 3, 4, 5, 6, 7, 8, 17, 18, 19, 20, 21, 22, 23, 24]
        .into_iter()
        .map(|t| (t, 5u8))
        .chain(
            [4u8, 5, 6, 7, 8, 20, 21, 22, 23, 24]
                .into_iter()
                .map(|t| (t, 6u8)),
        );
    for (table, gen) in runs {
        if super::table(table).is_none() {
            continue;
        }
        let mut line = if gen == 6 {
            format!("six {table:2}:")
        } else {
            format!("table {table:2}:")
        };
        for v in super::law::LAW_VELS {
            let vel = v as u8;
            let mut e = 0.0f32;
            for id in 0..3u64 {
                let mut p = Pulsus::new(SR);
                p.enable_measured();
                p.set_measured_gen(gen);
                p.set_kit(3, 9, 4, false);
                p.set_pad_count(1);
                p.set_pad(0, 60, &pad(table, 1, 0));
                let mut out = vec![0.0f32; 3_840];
                let mut at = 0;
                p.note_on(60, vel, id + 1);
                while at < out.len() {
                    let c = (out.len() - at).min(512);
                    p.process_buses(c, &mut |_, off, l, r| {
                        for (i, (a, b)) in l.iter().zip(r).enumerate() {
                            out[at + off + i] += 0.5 * (a + b);
                        }
                    });
                    at += c;
                }
                let r = rms(&out);
                e += r * r;
            }
            line += &format!(
                " {vel}:{:.1}",
                10.0 * crate::math::log10((e / 3.0).max(1e-20))
            );
        }
        eprintln!("{line}");
    }
}

/// One hit of table `table` at `vel` (seed `id`): its first 80 ms's RMS, dB.
fn first_80ms_db(table: u8, vel: u8, id: u64) -> f32 {
    let mut p = Pulsus::new(SR);
    p.enable_measured();
    p.set_kit(3, 9, 4, false);
    p.set_pad_count(1);
    p.set_pad(0, 60, &pad(table, 1, 0));
    p.note_on(60, vel, id);
    let mut out = vec![0.0f32; 3_840];
    let mut at = 0;
    while at < out.len() {
        let c = (out.len() - at).min(512);
        p.process_buses(c, &mut |_, off, l, r| {
            for (i, (a, b)) in l.iter().zip(r).enumerate() {
                out[at + off + i] += 0.5 * (a + b);
            }
        });
        at += c;
    }
    20.0 * crate::math::log10(rms(&out).max(1e-10))
}

/// The level law (r42:tympanum-real): every measured table grows with the velocity at every
/// step (none falls by more than a hit's own variation) — the studio kick at 48 was louder than at 64 and as loud as at 80 — and spans at least
/// 12 dB from 16 to 127.
#[test]
fn every_table_grows_with_velocity_at_every_step() {
    for (table, _) in super::law::LAW {
        let lv: Vec<f32> = [16u8, 32, 48, 64, 80, 96, 112, 127]
            .iter()
            .map(|&v| 0.5 * (first_80ms_db(*table, v, 1) + first_80ms_db(*table, v, 2)))
            .collect();
        for w in lv.windows(2) {
            // (a hit's own variation, ± ~1.5 dB a mode, leaves a flat step within 1 dB)
            assert!(w[1] > w[0] - 1.0, "table {table}: {lv:?}");
        }
        assert!(
            lv[7] - lv[0] >= 12.0,
            "table {table} spans {:.1} dB",
            lv[7] - lv[0]
        );
    }
}

/// The law (r42:tympanum-real) is linear between its velocities, exact at them, and a table
/// without one adds nothing — every such table's hit as before, to the bit.
#[test]
fn the_level_law_interpolates_and_a_table_without_one_adds_nothing() {
    use super::law::{law_db, LAW, LAW_VELS};
    assert_eq!(law_db(200, 64.0), 0.0);
    let (id, c) = LAW[0];
    for (i, v) in LAW_VELS.iter().enumerate() {
        assert!((law_db(id, *v) - 0.01 * c[i] as f32).abs() < 1e-5);
    }
    let mid = law_db(id, 0.5 * (LAW_VELS[3] + LAW_VELS[4]));
    assert!((mid - 0.005 * (c[3] + c[4]) as f32).abs() < 1e-4);
    // clamped outside the range
    assert_eq!(law_db(id, 0.0), law_db(id, 1.0));
    assert_eq!(law_db(id, 200.0), law_db(id, 127.0));
}

/// The jazz toms' burst (r42:tympanum-real): a table listed in `BURST` at 0 plays no burst,
/// every other keeps its own.
#[test]
fn a_table_without_its_burst_and_every_other_with_its_own() {
    use super::law::burst;
    assert_eq!(burst(22), 0.0);
    for id in [1u8, 4, 5, 6, 17, 20, 21, 23] {
        assert_eq!(burst(id), 1.0);
    }
}

// r42:tympanum-real — model 6, the drums' onset.
#[path = "pulsus_measured_onset_tests.rs"]
mod onset_tests;

/// r51 (ADR 0200, amended after the owner's ear) — Spread: a measured drum's hit lands
/// `spread · u` of the way to its measured off-centre spot, `u` from the hit's own seed. At 0
/// every hit is as measured, to the bit (the null the migration leans on); above, one seed is
/// one sound and two seeds two; a drum with no landing of its own (the studio set, a kick), a
/// cymbal and a hat never hear it.
#[test]
fn spread_scatters_a_drums_landing_by_its_seed_and_nothing_else() {
    use super::{Bank, Strike};
    let play = |table: u8, seed: u64, tilt: f32, spread: f32, gen: u8| {
        let mut b = Bank::new(SR);
        b.strike(&Strike {
            table,
            bus: 0,
            vel: 100.0,
            openness: 0.0,
            foot: false,
            seed,
            ratio: 1.0,
            decay: 1.0,
            gain: 1.0,
            click: 1.0,
            tilt,
            spread,
            wires: 1.0,
            gen,
        });
        let (mut l, mut r) = (vec![0.0f32; 12_000], vec![0.0f32; 12_000]);
        b.render(&mut l, &mut r, &mut |_, _, _| {}, 1.0);
        (l, r)
    };
    for gen in [5u8, 6] {
        // The jazz set's snare and toms: the drums with a landing of their own.
        for table in [21u8, 22, 23, 24] {
            let at = play(table, 9, 0.3, 0.0, gen);
            assert!(at.0.iter().any(|x| x.abs() > 1e-4), "table {table} sounds");
            // Spread 0 is the tilt's own hit, to the bit (a negative spread is no spread).
            assert!(
                play(table, 9, 0.3, 0.0, gen) == at,
                "table {table}: one hit, one sound"
            );
            assert!(
                play(table, 9, 0.3, -0.5, gen) == at,
                "table {table}: below 0 is 0"
            );
            let a = play(table, 9, 0.3, 1.0, gen);
            assert!(a != at, "table {table}: spread moves the landing");
            assert!(
                a == play(table, 9, 0.3, 1.0, gen),
                "table {table}: the seed decides"
            );
            assert!(
                a != play(table, 10, 0.3, 1.0, gen),
                "table {table}: two seeds, two"
            );
        }
        // Every other drum, the plates and the hat: untouched.
        for table in [1u8, 2, 3, 4, 5, 6, 7, 8, 17, 18, 19, 20] {
            if super::table(table).is_none() {
                continue;
            }
            assert!(
                play(table, 9, 0.3, 1.0, gen) == play(table, 9, 0.3, 0.0, gen),
                "table {table}: no landing, no Spread"
            );
        }
    }
}

/// r51 (ADR 0200) — Wires: the jazz snare's (table 21) away from 1 moves the stroke, at 1 it
/// is the table to the bit (the null the default and every older song lean on); 0 takes the
/// buzz out of the highs and keeps the stick and the low head; 2 adds to them; under 1 a
/// soft stroke loses its buzz before a hard one (the knee); every other table — the studio
/// snare included — ignores it.
#[test]
fn wires_move_the_jazz_snare_and_nothing_else() {
    use super::{Bank, Strike};
    let play = |table: u8, vel: f32, wires: f32| {
        let mut b = Bank::new(SR);
        b.strike(&Strike {
            table,
            bus: 0,
            vel,
            openness: 0.0,
            foot: false,
            seed: 3,
            ratio: 1.0,
            decay: 1.0,
            gain: 1.0,
            click: 1.0,
            tilt: 0.0,
            spread: 0.0,
            wires,
            gen: 5,
        });
        let (mut l, mut r) = (vec![0.0f32; 24_000], vec![0.0f32; 24_000]);
        b.render(&mut l, &mut r, &mut |_, _, _| {}, 1.0);
        l
    };
    // Energy over 4–16 kHz (a crude high-pass: the first difference twice) and under 1 kHz
    // (a one-pole low-pass), 20–300 ms after the strike.
    let highs = |x: &[f32]| -> f64 {
        let (a, b) = (960, 14_400);
        (a..b)
            .map(|i| {
                let d = x[i] - 2.0 * x[i - 1] + x[i - 2];
                f64::from(d * d)
            })
            .sum()
    };
    let lows = |x: &[f32]| -> f64 {
        let mut y = 0.0f32;
        let mut e = 0.0f64;
        for (i, v) in x.iter().enumerate().take(14_400) {
            y += 0.06 * (v - y);
            if i >= 960 {
                e += f64::from(y * y);
            }
        }
        e
    };
    if super::table(21).is_none() {
        return;
    }
    for vel in [30.0f32, 100.0] {
        let on = play(21, vel, 1.0);
        assert!(on == play(21, vel, 1.0));
        let off = play(21, vel, 0.0);
        let loose = play(21, vel, 2.0);
        let db = |a: f64, b: f64| 10.0 * crate::math::log10(a / b);
        let (h_off, h_loose) = (db(highs(&off), highs(&on)), db(highs(&loose), highs(&on)));
        assert!(
            h_off < -10.0,
            "vel {vel}: snares off, the highs {h_off:.1} dB"
        );
        assert!(h_loose > 1.0, "vel {vel}: loose, the highs {h_loose:.1} dB");
        let l_off = db(lows(&off), lows(&on));
        assert!(
            l_off.abs() < 3.0,
            "vel {vel}: the head's lows {l_off:.1} dB"
        );
        let l_loose = db(lows(&loose), lows(&on));
        assert!(
            l_loose.abs() < 3.0,
            "vel {vel}: loose, the head's lows {l_loose:.1} dB"
        );
        assert!(
            loose.iter().all(|v| v.is_finite() && v.abs() < 4.0),
            "vel {vel}: bounded"
        );
    }
    // Looser, a soft stroke's wires are heard at once and stay a real snare's (the study's bar
    // of 2026-12-28): 25–130 ms after the strike the octave 2–4 kHz rises 5 dB or more, 4–8 kHz
    // 2 dB or more, and no octave rises over 12.
    let octave = |x: &[f32], lo: f64| -> f64 {
        const FFT: usize = 8_192;
        let (a, n) = (1_200, 5_040);
        let (mut re, mut im) = (vec![0.0f32; FFT], vec![0.0f32; FFT]);
        for i in 0..n {
            let w = crate::math::sin(std::f32::consts::PI * (i as f32 + 0.5) / n as f32);
            re[i] = x[a + i] * w * w;
        }
        crate::spectrum::fft(&mut re, &mut im);
        (1..FFT / 2)
            .filter(|&k| {
                let f = k as f64 * f64::from(SR) / FFT as f64;
                f >= lo && f < 2.0 * lo
            })
            .map(|k| {
                crate::math::powi(f64::from(re[k]), 2) + crate::math::powi(f64::from(im[k]), 2)
            })
            .sum()
    };
    let (one, two) = (play(21, 45.0, 1.0), play(21, 45.0, 2.0));
    let rise = [500.0, 1_000.0, 2_000.0, 4_000.0, 8_000.0]
        .map(|lo| 10.0 * crate::math::log10(octave(&two, lo) / octave(&one, lo)));
    println!("loose wires, soft: {rise:.1?} dB an octave from 500 Hz");
    assert!(rise[2] >= 5.0 && rise[3] >= 2.0, "{rise:.1?}");
    assert!(rise.iter().all(|r| *r <= 12.0), "{rise:.1?}");
    // Tighter: a soft stroke loses its buzz before a hard one.
    let lost = |vel: f32| {
        10.0 * crate::math::log10(highs(&play(21, vel, 0.5)) / highs(&play(21, vel, 1.0)))
    };
    assert!(
        lost(25.0) < lost(110.0) - 3.0,
        "{} vs {}",
        lost(25.0),
        lost(110.0)
    );
    // Every other table: untouched.
    for table in [5u8, 4, 22, 17, 19] {
        if super::table(table).is_some() {
            assert!(
                play(table, 90.0, 0.0) == play(table, 90.0, 1.0),
                "table {table}"
            );
        }
    }
}

/// The bar's second and third conditions (`docs/round51/tympanum-knobs/study.md`, «The bar for
/// the new law», amended), read as the recordings were (`landing_fit.py`: 200 ms, the second half faded,
/// the octaves of one spectrum): at Spread 0.618, where a hit may land as far as the measured
/// off-centre spot (`landing::reach`), the hits of one strength differ, octave by octave,
/// as a real sloppy hand's do — within 1 dB in at least 6 of the 8 octaves, soft and hard — and
/// the default adds at most 0.5 dB to any octave. The real hand's: the careful drummer's
/// deviation and a uniform wander over the measured centre-to-off-centre change.
#[test]
fn spread_s_top_is_a_real_sloppy_hand_and_its_default_a_steady_one() {
    use super::{Bank, Strike};
    /// The change off the centre, soft and hard, and the careful drummer's deviation, an octave
    /// from 63 Hz each (dB, `landing-fit.json`).
    type Real = ([f64; 8], [f64; 8], [f64; 8]);
    const SNARE: Real = (
        [2.05, 0.35, 2.06, -3.12, -0.17, 0.27, 0.48, 0.16],
        [1.99, -0.10, 2.65, -3.32, 0.32, 0.06, -0.23, -0.48],
        [0.41, 0.24, 0.48, 0.35, 0.54, 0.53, 0.45, 0.43],
    );
    const TOM: Real = (
        [-0.22, 0.35, -2.53, 1.02, 3.49, 1.40, 0.37, 1.86],
        [0.55, -0.74, -3.74, 3.42, 6.15, 5.90, 5.13, 4.79],
        [0.23, 0.50, 1.16, 0.85, 0.79, 1.03, 1.39, 1.45],
    );
    const HITS: u64 = 32;
    const N: usize = 9_600;
    const FFT: usize = 32_768;
    let octaves = |table: u8, vel: f32, seed: u64, spread: f32| -> [f64; 8] {
        let mut b = Bank::new(SR);
        b.strike(&Strike {
            table,
            bus: 0,
            vel,
            openness: 0.0,
            foot: false,
            seed: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15),
            ratio: 1.0,
            decay: 1.0,
            gain: 1.0,
            click: 1.0,
            tilt: 0.0,
            spread,
            wires: 1.0,
            gen: 6,
        });
        let (mut l, mut r) = (vec![0.0f32; N], vec![0.0f32; N]);
        b.render(&mut l, &mut r, &mut |_, _, _| {}, 1.0);
        let (mut re, mut im) = (vec![0.0f32; FFT], vec![0.0f32; FFT]);
        for i in 0..N {
            let fade = (i.saturating_sub(N / 2)) as f32 / (N / 2) as f32;
            let w = crate::math::powi(crate::math::cos(std::f32::consts::FRAC_PI_2 * fade), 2);
            re[i] = (l[i] + r[i]) * w;
        }
        crate::spectrum::fft(&mut re, &mut im);
        let mut e = [0.0f64; 8];
        for k in 1..FFT / 2 {
            let o = crate::math::log2(k as f64 * f64::from(SR) / FFT as f64 / 62.5).floor();
            if (0.0..8.0).contains(&o) {
                e[o as usize] +=
                    crate::math::powi(f64::from(re[k]), 2) + crate::math::powi(f64::from(im[k]), 2);
            }
        }
        e.map(|p| 10.0 * crate::math::log10(p + 1e-20))
    };
    let deviation = |table: u8, vel: f32, spread: f32| -> [f64; 8] {
        let all: Vec<_> = (1..=HITS).map(|s| octaves(table, vel, s, spread)).collect();
        std::array::from_fn(|o| {
            let m = all.iter().map(|x| x[o]).sum::<f64>() / HITS as f64;
            (all.iter()
                .map(|x| crate::math::powi(x[o] - m, 2))
                .sum::<f64>()
                / (HITS - 1) as f64)
                .sqrt()
        })
    };
    let mut bad = String::new();
    for (table, (soft, hard, careful)) in [(21u8, SNARE), (22, TOM), (23, TOM), (24, TOM)] {
        for (vel, delta) in [(40.0, soft), (100.0, hard)] {
            let (still, usual, top) = (
                deviation(table, vel, 0.0),
                deviation(table, vel, 0.24),
                deviation(table, vel, 0.618),
            );
            let real: [f64; 8] = std::array::from_fn(|o| {
                (crate::math::powi(careful[o], 2) + crate::math::powi(delta[o], 2) / 12.0).sqrt()
            });
            let near = (0..8).filter(|&o| (top[o] - real[o]).abs() <= 1.0).count();
            let added = (0..8).map(|o| usual[o] - still[o]).fold(f64::MIN, f64::max);
            let line = format!(
                "table {table} at {vel}: still {still:.2?}\n  default {usual:.2?}\n  top {top:.2?}\n  real {real:.2?}\n  near {near} of 8, the default adds {added:.2} dB\n"
            );
            println!("{line}");
            if near < 6 || added > 0.5 {
                bad += &line;
            }
        }
    }
    assert!(bad.is_empty(), "{bad}");
}

/// The landing's calibration: the jazz drums' strokes as raw f32 mono, for
/// `tools/tympanum-fit/wires/landing_fit.py` (`CANTUS_LANDING_DUMP=<dir>`; Spread from
/// `CANTUS_LANDING_SPREAD`, 0 unless set).
#[test]
#[ignore = "a tool: writes the strokes the landing is calibrated on"]
fn landing_strokes_for_the_fit() {
    use super::{Bank, Strike};
    let Ok(dir) = std::env::var("CANTUS_LANDING_DUMP") else {
        return;
    };
    let spread = std::env::var("CANTUS_LANDING_SPREAD")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(0.0f32);
    for table in 21u8..=24 {
        for vel in [40.0f32, 100.0] {
            let mut out = Vec::new();
            for seed in 1..=32u64 {
                let mut b = Bank::new(SR);
                b.strike(&Strike {
                    table,
                    bus: 0,
                    vel,
                    openness: 0.0,
                    foot: false,
                    seed: seed.wrapping_mul(0x9E37_79B9_7F4A_7C15),
                    ratio: 1.0,
                    decay: 1.0,
                    gain: 1.0,
                    click: 1.0,
                    tilt: 0.0,
                    spread,
                    wires: 1.0,
                    gen: 6,
                });
                let (mut l, mut r) = (vec![0.0f32; 17_640], vec![0.0f32; 17_640]);
                b.render(&mut l, &mut r, &mut |_, _, _| {}, 1.0);
                for (a, c) in l.iter().zip(&r) {
                    out.extend_from_slice(&(a + c).to_le_bytes());
                }
            }
            std::fs::write(format!("{dir}/{table}-{vel}.f32"), out).unwrap();
        }
    }
}
