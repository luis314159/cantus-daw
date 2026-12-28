//! The unit's own rules (round 40 phase 3, after checkpoint B): the modelled studio kit's
//! acoustic voices render the same bits however the block is cut; every new key at its
//! default touches no sample; the *Feel* card's timing lands a hit on its own frame
//! whatever the block; the foot's chick can be turned off; each mic's peak is in the
//! telemetry at `METER_TEL + n`.

use super::*;
use crate::inst::{InstrumentUnit, NoteOn};
use cantus_core::inst::tympanum::KIT_KEY;
use cantus_core::InstrumentKind;

fn spec(keys: &[(&str, f32)]) -> NativeSpec {
    let mut s = NativeSpec::new(InstrumentKind::AcousticDrums);
    s.set_text(KIT_KEY, Some("model:studio".into())).unwrap();
    for (k, v) in keys {
        s.set(k, *v);
    }
    s
}

/// The groove's events: (frame, key, velocity 1…127) or a pedal move (key 0, CC4 value).
const EVENTS: [(usize, u8, u8); 10] = [
    (0, 36, 118),
    (0, 42, 90),
    (3_000, 38, 112),
    (6_000, 42, 60),
    (9_100, 45, 100),
    (12_000, 49, 120),
    (15_000, 0, 120),
    (15_050, 46, 100),
    (21_000, 0, 2),
    (24_000, 51, 96),
];

/// Render the groove through a fresh unit in blocks of `block`.
fn render(s: &NativeSpec, block: usize, frames: usize) -> (Vec<f32>, Vec<f32>, Unit) {
    render_events(s, &EVENTS, block, frames)
}

/// Render `events` through a fresh unit in blocks of `block`.
fn render_events(
    s: &NativeSpec,
    events: &[(usize, u8, u8)],
    block: usize,
    frames: usize,
) -> (Vec<f32>, Vec<f32>, Unit) {
    // The app warms the modelled kits with each snapshot (`cache::prepare`).
    cache::warm_modelled("studio");
    let mut u = Unit::new(48_000.0);
    u.configure(s, &[]);
    let (mut l, mut r) = (vec![0.0; frames], vec![0.0; frames]);
    let mut at = 0;
    let mut e = 0;
    let mut ord = [0u32; 128];
    while at < frames {
        while e < events.len() && events[e].0 <= at {
            let (_, key, v) = events[e];
            if key == 0 {
                u.controller(Controller::Cc(4), v as f32 / 127.0);
            } else {
                let o = ord[key as usize];
                ord[key as usize] += 1;
                u.note_on_seq(
                    NoteOn {
                        key,
                        velocity: v as f32 / 127.0,
                        id: e as u64 + 1,
                        channel: 9,
                    },
                    o,
                );
            }
            e += 1;
        }
        let next = events.get(e).map_or(frames, |x| x.0.min(frames));
        let end = (at + block).min(next.max(at + 1)).min(frames);
        u.process(&mut l[at..end], &mut r[at..end]);
        at = end;
    }
    (l, r, u)
}

#[test]
fn the_acoustic_kit_renders_the_same_bits_however_the_block_is_cut() {
    let s = spec(&[]);
    let n = 30_000;
    let (l, r, _) = render(&s, 512, n);
    assert!(l.iter().any(|x| x.abs() > 1e-3), "the kit sounds");
    for block in [1, 37, 64, 333] {
        let (l2, r2, _) = render(&s, block, n);
        assert!(l == l2 && r == r2, "block {block}");
    }
}

#[test]
fn every_new_key_at_its_default_touches_no_sample() {
    let n = 30_000;
    let (l, r, _) = render(&spec(&[]), 256, n);
    let defaults = spec(&[
        ("timing", 0.0),
        ("vary", 1.0),
        ("hat.chick", 1.0),
        ("tune", 0.0),
        ("ring", 1.0),
        ("floor", 0.0),
        ("walls", 0.0),
        ("rug", 0.0),
        ("humanize", 0.0),
        ("beater", 0.0),
        ("p1.pos", 0.0),
        ("p1.spread", cantus_core::inst::tympanum::SPREAD),
    ]);
    let (l2, r2, _) = render(&defaults, 256, n);
    assert!(l == l2 && r == r2);
    // And each, moved, does change it.
    for (k, v) in [
        ("tune", 2.0),
        ("ring", 0.5),
        ("humanize", 0.5),
        ("p1.pos", 0.8),
        ("walls", 8.0),
        ("beater", 1.0),
    ] {
        let (l3, _, _) = render(&spec(&[(k, v)]), 256, n);
        assert!(l3 != l, "{k} moved changes the sound");
    }
}

#[test]
fn the_feel_cards_timing_lands_each_hit_on_its_own_frame_whatever_the_block() {
    let s = spec(&[("timing", 12.0), ("seed", 7.0)]);
    let n = 30_000;
    let (l, r, _) = render(&s, 512, n);
    for block in [1, 64, 300] {
        let (l2, r2, _) = render(&s, block, n);
        assert!(l == l2 && r == r2, "block {block}");
    }
    let (plain, _, _) = render(&spec(&[]), 512, n);
    // Nothing comes early: up to the first hit's moment both are silent, and it is late.
    let first = |x: &[f32]| x.iter().position(|v| v.abs() > 1e-4).unwrap();
    assert!(first(&l) >= first(&plain));
    assert!(l != plain);
}

#[test]
fn the_foot_chick_can_be_turned_off() {
    let n = 30_000;
    let (on, _, _) = render(&spec(&[]), 256, n);
    let (off, _, _) = render(&spec(&[("hat.chick", 0.0)]), 256, n);
    // Identical until the pedal closes the open hat (frame 21 000), different after.
    assert_eq!(on[..21_000], off[..21_000]);
    assert!(on[21_000..] != off[21_000..]);
}

#[test]
fn each_mics_peak_is_in_the_telemetry() {
    let (_, _, u) = render(&spec(&[]), 512, 400);
    let t = u.telemetry();
    let count = u.outs.count;
    assert!(count >= 10, "the studio kit's mics: {count}");
    assert!(
        t[METER_TEL..METER_TEL + count].iter().any(|p| *p > 0.0),
        "{t:?}"
    );
    assert!(t[..METER_TEL].iter().all(|p| *p == 0.0));
}

/// A fresh studio unit.
fn unit() -> Unit {
    cache::warm_modelled("studio");
    let mut u = Unit::new(48_000.0);
    u.configure(&spec(&[]), &[]);
    u
}

fn hit(u: &mut Unit, key: u8, id: u64) {
    let note = NoteOn {
        key,
        velocity: 100.0 / 127.0,
        id,
        channel: 9,
    };
    u.note_on_seq(note, 0);
}

#[test]
fn a_flam_is_two_strokes_and_a_held_roll_ends_with_its_note() {
    // A flam: the grace now, the stroke 18–28 ms after, louder.
    let mut u = unit();
    hit(&mut u, 91, 7);
    assert_eq!(u.n_pending, 1);
    let (left, key, vel) = (u.pending[0].left, u.pending[0].key, u.pending[0].vel);
    let ms = left as f32 / 48.0;
    assert!(
        (18.0..=28.0).contains(&ms) && key == 91 && vel == 100,
        "{ms} ms, {vel}"
    );
    // A drag: two strokes still to come; a buzz: seven bounces, each softer.
    let mut u = unit();
    hit(&mut u, 92, 8);
    assert_eq!(u.n_pending, 2);
    let mut u = unit();
    hit(&mut u, 93, 9);
    assert_eq!(u.n_pending, 7);
    let mut v: Vec<(u32, u8)> = u.pending[..7].iter().map(|p| (p.left, p.vel)).collect();
    v.sort();
    assert!(v.windows(2).all(|w| w[1].1 <= w[0].1), "{v:?}");
    // A held roll: one stroke waits at a time (fix-e), the next scheduled as each sounds;
    // the note-off lets the waiting one go, and no more come.
    let mut u = unit();
    hit(&mut u, 94, 10);
    assert_eq!(u.n_pending, 1);
    let (mut l, mut r) = (vec![0.0; 9_600], vec![0.0; 9_600]);
    u.process(&mut l, &mut r);
    assert_eq!(u.n_pending, 1, "200 ms in: the next stroke waits");
    u.note_off(94, 10, 0.0);
    assert_eq!(u.n_pending, 0);
    // The plain stroke on the snare's centre waits for nothing.
    let mut u = unit();
    hit(&mut u, 38, 11);
    assert_eq!(u.n_pending, 0);
}

#[test]
fn a_recorded_kit_in_one_of_cantuss_rooms_gets_a_unit_with_aulas_response() {
    use crate::inst::UnitKind;
    use cantus_core::InstrumentSpec;
    let kind = |kit: &str, room: f32| {
        let mut s = NativeSpec::new(InstrumentKind::AcousticDrums);
        s.set_text(KIT_KEY, Some(kit.into())).unwrap();
        s.set("room", room);
        UnitKind::of(&InstrumentSpec::Native(s))
    };
    assert_eq!(
        kind("pack:x/kit", 2.0),
        Some(UnitKind::Drums { room: 2, delays: 0 })
    );
    assert_eq!(
        kind("pack:x/kit", 3.0),
        Some(UnitKind::Drums { room: 3, delays: 0 })
    );
    // Its own room, or a modelled kit (whose rooms are its model): the plain unit.
    let plain = Some(UnitKind::Native(InstrumentKind::AcousticDrums));
    assert_eq!(kind("pack:x/kit", 0.0), plain);
    assert_eq!(kind("model:studio", 2.0), plain);
    let u = Unit::with_room(48_000.0, 3);
    assert!(u.aula.is_some() && u.aula_room == 3);
    assert!(
        u.aula.as_deref().unwrap().at_rest(),
        "it starts silent and at rest"
    );
}

#[test]
fn an_output_delay_gets_a_unit_with_its_line_and_no_other() {
    use crate::inst::UnitKind;
    use cantus_core::InstrumentSpec;
    let mut s = NativeSpec::new(InstrumentKind::AcousticDrums);
    s.set_text(KIT_KEY, Some("model:studio".into())).unwrap();
    assert_eq!(
        UnitKind::of(&InstrumentSpec::Native(s.clone())),
        Some(UnitKind::Native(InstrumentKind::AcousticDrums)),
        "no delay: the plain unit, no line"
    );
    s.set("o2.delay", 3.0);
    assert_eq!(
        UnitKind::of(&InstrumentSpec::Native(s)),
        Some(UnitKind::Drums {
            room: 0,
            delays: 1 << 2
        })
    );
    let u = super::Unit::with_delays(48_000.0, 1 << 2);
    assert_eq!(
        u.outs.delay_mask(),
        1 << 2,
        "a line for output 2 and no other"
    );
    // The plain unit owns no line (fix-e's Outputs: a mic without a line is undelayed).
    let mut plain = super::Unit::new(48_000.0);
    assert_eq!(plain.outs.delay_mask(), 0);
    assert!(plain.outs.line(2).is_none());
}

/// The modelled kit's whole cost — Pulsus's model 5 voices *and* the virtual microphones'
/// paths, every mic on — for a busy groove (30 s): `cargo test --release -p cantus-engine
/// --lib full_kit_with_mics_cost -- --ignored --nocapture`. Prints the share of one core.
#[test]
#[ignore]
fn full_kit_with_mics_cost() {
    cache::warm_modelled("studio");
    let sixteenth = 6_000usize;
    let mut ev: Vec<(usize, u8, u8)> = Vec::new();
    for step in 0..240usize {
        let at = step * sixteenth;
        ev.push((
            at,
            if step % 16 == 14 { 46 } else { 42 },
            70 + (step % 4) as u8 * 15,
        ));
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
    }
    let n = 240 * sixteenth;
    // The best of five (a busy machine only ever adds).
    let mut best = f64::MAX;
    for _ in 0..5 {
        let mut u = Unit::new(48_000.0);
        u.configure(&spec(&[]), &[]);
        let (mut l, mut r) = (vec![0.0f32; 256], vec![0.0f32; 256]);
        let mut e = 0;
        let t = std::time::Instant::now();
        let mut at = 0;
        while at < n {
            while e < ev.len() && ev[e].0 <= at {
                let (_, key, v) = ev[e];
                u.note_on_seq(
                    NoteOn {
                        key,
                        velocity: v as f32 / 127.0,
                        id: e as u64 + 1,
                        channel: 9,
                    },
                    e as u32,
                );
                e += 1;
            }
            l.fill(0.0);
            r.fill(0.0);
            u.process(&mut l, &mut r);
            at += 256;
        }
        best = best.min(t.elapsed().as_secs_f64());
    }
    let secs = n as f64 / 48_000.0;
    eprintln!(
        "full modelled kit, every mic on: {:.1} % of a core",
        100.0 * best / secs
    );
}

/// drums-gen 3 — the cost test's groove (and the ride's bell, the floor tom) rendered through
/// each modelled kit, every mic on, written as interleaved f32 to `$CANTUS_TYMP_DUMP/<kit>.f32`:
/// a saving's before and after compared sample by sample (`cargo test --release -p
/// cantus-engine --lib full_kit_dump -- --ignored`).
#[test]
#[ignore]
fn full_kit_dump() {
    let Some(dir) = std::env::var_os("CANTUS_TYMP_DUMP") else {
        return;
    };
    let sixteenth = 6_000usize;
    let mut ev: Vec<(usize, u8, u8)> = Vec::new();
    for step in 0..96usize {
        let at = step * sixteenth;
        let hat = if step % 16 == 14 { 46 } else { 42 };
        ev.push((at, hat, 40 + (step % 4) as u8 * 29));
        if step % 8 == 0 {
            ev.push((at, 36, 60 + (step % 32) as u8 * 2));
        }
        if step % 8 == 4 {
            ev.push((at, 38, 50 + (step % 24) as u8 * 3));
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
            ev.push((at, 43, 70));
        }
        if step % 32 == 20 {
            ev.push((at, 53, 100));
        }
    }
    let n = 96 * sixteenth + 3 * 48_000;
    for kit in ["studio", "jazz"] {
        cache::warm_modelled(kit);
        let mut s = NativeSpec::new(InstrumentKind::AcousticDrums);
        s.set_text(KIT_KEY, Some(format!("model:{kit}"))).unwrap();
        let mut u = Unit::new(48_000.0);
        u.configure(&s, &[]);
        let (mut l, mut r) = (vec![0.0f32; 256], vec![0.0f32; 256]);
        let mut bytes = Vec::with_capacity(n * 8);
        let (mut e, mut at) = (0, 0);
        let mut ord = [0u32; 128];
        while at < n {
            while e < ev.len() && ev[e].0 <= at {
                let (_, key, v) = ev[e];
                let o = ord[key as usize];
                ord[key as usize] += 1;
                u.note_on_seq(
                    NoteOn {
                        key,
                        velocity: v as f32 / 127.0,
                        id: e as u64 + 1,
                        channel: 9,
                    },
                    o,
                );
                e += 1;
            }
            l.fill(0.0);
            r.fill(0.0);
            u.process(&mut l, &mut r);
            for (a, b) in l.iter().zip(&r) {
                bytes.extend_from_slice(&a.to_le_bytes());
                bytes.extend_from_slice(&b.to_le_bytes());
            }
            at += 256;
        }
        std::fs::write(std::path::Path::new(&dir).join(format!("{kit}.f32")), bytes).unwrap();
    }
}

/// drums-gen 3 — the cost split: the unit whole against model 5's voices alone (the rest is
/// the paths, the room, the outputs), and the paths counted.
#[test]
#[ignore]
fn cost_split() {
    cache::warm_modelled("studio");
    let sixteenth = 6_000usize;
    let mut ev: Vec<(usize, u8, u8)> = Vec::new();
    for step in 0..240usize {
        let at = step * sixteenth;
        ev.push((
            at,
            if step % 16 == 14 { 46 } else { 42 },
            70 + (step % 4) as u8 * 15,
        ));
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
    }
    let n = 240 * sixteenth;
    for (voices_only, ftz) in [(false, false), (false, true)] {
        let _guard = ftz.then(cantus_rt::DenormalGuard::new);
        let mut best = f64::MAX;
        for _ in 0..3 {
            let mut u = Unit::new(48_000.0);
            u.configure(&spec(&[]), &[]);
            if !voices_only {
                eprintln!("paths, live, groups: {:?}", u.model.path_stats());
            }
            let (mut l, mut r) = (vec![0.0f32; 256], vec![0.0f32; 256]);
            let (mut e, mut at) = (0, 0);
            let t = std::time::Instant::now();
            while at < n {
                while e < ev.len() && ev[e].0 <= at {
                    let (_, key, v) = ev[e];
                    u.note_on_seq(
                        NoteOn {
                            key,
                            velocity: v as f32 / 127.0,
                            id: e as u64 + 1,
                            channel: 9,
                        },
                        e as u32,
                    );
                    e += 1;
                }
                if voices_only {
                    u.model.pulsus.process_buses(256, &mut |_, _, _, _| {});
                } else {
                    l.fill(0.0);
                    r.fill(0.0);
                    u.process(&mut l, &mut r);
                }
                at += 256;
            }
            best = best.min(t.elapsed().as_secs_f64());
        }
        eprintln!(
            "{}{}: {:.1} % of a core",
            if voices_only {
                "voices alone"
            } else {
                "the unit whole"
            },
            if ftz {
                ", denormals flushed (as in the app)"
            } else {
                ""
            },
            100.0 * best / (n as f64 / 48_000.0)
        );
    }
}

/// drums-gen 3 — the paths of each piece, printed (`--nocapture`).
#[test]
#[ignore]
fn print_paths() {
    cache::warm_modelled("studio");
    let mut u = Unit::new(48_000.0);
    u.configure(&spec(&[]), &[]);
    for p in 0..10u8 {
        for q in u.model.paths_of(p) {
            eprintln!(
                "piece {p} mic {} ch {} delay {:7.2} gain {:8.5} main {} side {}",
                q.0, q.1, q.2, q.3, q.4, q.5
            );
        }
    }
}

/// drums-gen 3 — one hit's dry source (model 5's lane for its piece) and the unit's output,
/// `CANTUS_TYMP_DUMP=<dir>`: `<dir>/hit<key>.f32`, interleaved src main, src side, out L, out R.
#[test]
#[ignore]
fn dump_hit_source_and_output() {
    let Some(dir) = std::env::var_os("CANTUS_TYMP_DUMP") else {
        return;
    };
    cache::warm_modelled("studio");
    for key in [36u8, 38, 45, 43, 42, 51] {
        let n = 48_000 / 256;
        let mut src = vec![[0.0f32; 2]; n * 256];
        let mut u = Unit::new(48_000.0);
        u.configure(&spec(&[]), &[]);
        let on = NoteOn {
            key,
            velocity: 110.0 / 127.0,
            id: 1,
            channel: 9,
        };
        u.note_on_seq(on, 0);
        for b in 0..n {
            u.model.pulsus.process_buses(256, &mut |_, at, l, r| {
                for (i, (a, c)) in l.iter().zip(r).enumerate() {
                    src[b * 256 + at + i][0] += 0.5 * (a + c);
                    src[b * 256 + at + i][1] += 0.5 * (a - c);
                }
            });
        }
        let mut u = Unit::new(48_000.0);
        u.configure(&spec(&[]), &[]);
        u.note_on_seq(on, 0);
        let mut bytes = Vec::new();
        let (mut l, mut r) = (vec![0.0f32; 256], vec![0.0f32; 256]);
        for b in 0..n {
            l.fill(0.0);
            r.fill(0.0);
            u.process(&mut l, &mut r);
            for i in 0..256 {
                for v in [src[b * 256 + i][0], src[b * 256 + i][1], l[i], r[i]] {
                    bytes.extend_from_slice(&v.to_le_bytes());
                }
            }
        }
        std::fs::write(
            std::path::Path::new(&dir).join(format!("hit{key}.f32")),
            bytes,
        )
        .unwrap();
    }
}

/// drums-gen 3 — one hit through each mic alone (`o{m}.solo`), `<dir>/solo<key>_<m>.f32`
/// (L, R), and through the unit with `extra` keys (`CANTUS_TYMP_KEYS=k=v,…`) as `<dir>/keys<key>.f32`.
#[test]
#[ignore]
fn dump_hit_per_mic() {
    let Some(dir) = std::env::var_os("CANTUS_TYMP_DUMP") else {
        return;
    };
    cache::warm_modelled("studio");
    let extra: Vec<(String, f32)> = std::env::var("CANTUS_TYMP_KEYS")
        .unwrap_or_default()
        .split(',')
        .filter_map(|kv| kv.split_once('='))
        .filter_map(|(k, v)| Some((k.to_string(), v.parse().ok()?)))
        .collect();
    for key in [36u8, 45, 43] {
        for m in 0..13usize {
            let s = if m < 12 {
                let k = format!("o{m}.solo");
                spec(&[(k.as_str(), 1.0)])
            } else {
                let e: Vec<(&str, f32)> = extra.iter().map(|(k, v)| (k.as_str(), *v)).collect();
                spec(&e)
            };
            let mut u = Unit::new(48_000.0);
            u.configure(&s, &[]);
            u.note_on_seq(
                NoteOn {
                    key,
                    velocity: 110.0 / 127.0,
                    id: 1,
                    channel: 9,
                },
                0,
            );
            let mut bytes = Vec::new();
            let (mut l, mut r) = (vec![0.0f32; 256], vec![0.0f32; 256]);
            for _ in 0..(48_000 / 256) {
                l.fill(0.0);
                r.fill(0.0);
                u.process(&mut l, &mut r);
                for i in 0..256 {
                    bytes.extend_from_slice(&l[i].to_le_bytes());
                    bytes.extend_from_slice(&r[i].to_le_bytes());
                }
            }
            let name = if m < 12 {
                format!("solo{key}_{m}.f32")
            } else {
                format!("keys{key}.f32")
            };
            std::fs::write(std::path::Path::new(&dir).join(name), bytes).unwrap();
        }
    }
}

/// **The struck drum reaches a player, and only where it has a piece** (ADR 0168).
///
/// Every test of the struck voice so far built it inside `cantus-dsp` or called
/// `set_measured_gen` by hand. None reached it the way a song does - through a `Unit` and the
/// `model` key on its spec - which is exactly the failure `CLAUDE.md` names from round 36: a
/// voice with dozens of green tests that never sounded in the application. The key is
/// *set, never automated*: 1 plays the recorded tables, 2 their onsets through the stick's own
/// contact, 3 the struck pieces where one stands and 2's behaviour everywhere else.
///
/// The control is the cymbal. Between 2 and 3 a drum must change, because a struck piece takes
/// its place, and a cymbal must not change by a single bit, because none stands there - so a
/// difference on both would mean something else moved and the test would prove nothing. Since
/// the owner's blind test (2026-12-06, ADR 0174's third amendment) that holds for the ride too:
/// the struck plate is research only, and model 3's ride is model 2's recording to the bit.
#[test]
fn the_struck_pieces_reach_a_unit_through_the_model_key_and_only_the_drums() {
    cache::warm_modelled("studio");
    let render = |model: f32, key: u8| {
        let mut u = Unit::new(48_000.0);
        u.configure(&spec(&[("model", model)]), &[]);
        hit(&mut u, key, 1);
        let (mut l, mut r) = (vec![0.0f32; 24_000], vec![0.0f32; 24_000]);
        u.process(&mut l, &mut r);
        l.iter()
            .chain(&r)
            .map(|x| x.to_bits())
            .collect::<Vec<u32>>()
    };
    let loud = |x: &[u32]| x.iter().any(|b| f32::from_bits(*b).abs() > 1.0e-4);
    // The kick (36) and the snare (38) have struck pieces; the crash (49) has none, and the
    // ride's bow, bell and edge (51, 53, 59) play their recording again (ADR 0174, third
    // amendment: the owner told the struck plate from it, blind).
    for key in [36u8, 38, 49, 51, 53, 59] {
        for model in [1.0f32, 2.0, 3.0] {
            assert!(
                loud(&render(model, key)),
                "key {key} at model {model} made no sound at all"
            );
        }
    }
    for key in [36u8, 38] {
        assert!(
            render(2.0, key) != render(3.0, key),
            "key {key} sounds the same at model 3 as at model 2: the struck piece never played"
        );
    }
    // The ride's three zones are three recordings, not one.
    assert!(render(3.0, 51) != render(3.0, 53) && render(3.0, 51) != render(3.0, 59));
    for key in [49u8, 51, 53, 59] {
        assert_eq!(
            render(2.0, key),
            render(3.0, key),
            "key {key} changed between model 2 and 3, where no struck piece stands"
        );
    }
    // And what a new instance is given: the tables, so a beta ships the recorded kit by
    // default and the struck one is the player's choice (round 43's close).
    assert_eq!(
        cantus_core::InstrumentKind::AcousticDrums.stored_versions(),
        &[("model", 1.0f32)],
        "the default model changed: say so in docs/round43/tympanum.md and ADR 0168"
    );
}

// r45:tympanum — the golden through a `Unit` (ADR 0173).

/// FNV-1a over the samples' bits, little-endian (the same on every machine).
fn fnv(l: &[f32], r: &[f32]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for v in l.iter().chain(r) {
        for b in v.to_bits().to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h
}

/// The studio kit's groove (`EVENTS`: kick, snare, a tom, the hats with the pedal, the crash,
/// the ride) through a `Unit` at each `model` — the microphones, the room and the pieces as a
/// player hears them — pinned to the bit, at two block sizes that must agree first.
///
/// Model 3 is the struck kit (`DSP_VERSION` 25, ADR 0173): it moves on purpose as the plates
/// are wired into it (or taken out again), and each move is stated with its size. Models 1 and 2 are the recorded
/// tables and must **never** move here but on purpose: model 1 is what every new Tympanum plays
/// (ADR 0168), and the struck plates are not allowed to reach it by a single bit.
///
/// r51 (ADR 0200, `DSP_VERSION` 31, 27 on its branch): a new kit's drums land a little apart each hit (Spread
/// 0.24, heard since). So each model plays the groove twice: as a new kit does, and *still* —
/// every piece's spread at 0, what every song from before schema 110 holds — which must be
/// the code before Spread to the bit ([`GOLDEN_STILL`]). Model 3's studio kit is the struck
/// drums and the cymbals, which Spread never reaches: the same bits either way.
#[test]
fn each_model_s_groove_through_a_unit_is_pinned() {
    let n = 48_000;
    let (mut got, mut still) = (Vec::new(), Vec::new());
    for model in [1.0f32, 2.0, 3.0] {
        for at_rest in [false, true] {
            let mut keys = vec![("model", model)];
            if at_rest {
                keys.extend(
                    cantus_core::inst::tympanum::SPREAD_KEYS
                        .iter()
                        .map(|k| (*k, 0.0)),
                );
            }
            let s = spec(&keys);
            let (l, r, _) = render_events(&s, &GOLDEN_GROOVE, 64, n);
            let (l2, r2, _) = render_events(&s, &GOLDEN_GROOVE, 480, n);
            assert!(
                l == l2 && r == r2,
                "model {model}: blocks of 64 and 480 differ"
            );
            assert!(l.iter().any(|x| x.abs() > 1e-3), "model {model} is silent");
            if let Some(dir) = std::env::var_os("CANTUS_GOLDEN_DUMP") {
                let bytes: Vec<u8> = l
                    .iter()
                    .zip(&r)
                    .flat_map(|(a, b)| a.to_le_bytes().into_iter().chain(b.to_le_bytes()))
                    .collect();
                let dir = std::path::Path::new(&dir).join(if at_rest { "still" } else { "." });
                std::fs::create_dir_all(&dir).unwrap();
                std::fs::write(dir.join(format!("unit_model{model}.f32")), bytes).unwrap();
            }
            let h = fnv(&l, &r);
            eprintln!("model {model} groove (spread 0: {at_rest}): {h:#018x}");
            if at_rest {
                still.push(h);
            } else {
                got.push(h);
            }
        }
    }
    assert_eq!(
        still[..],
        GOLDEN_STILL[..],
        "at Spread 0 the groove moved: an older song (schema 110 writes every piece's spread \
         as 0) must play as it did, to the bit"
    );
    assert_eq!(
        got[..2],
        GOLDEN_UNIT[..2],
        "the recorded tables (models 1 and 2) moved: they must not, by a single bit, but on \
         purpose — with DSP_VERSION and the size of the change"
    );
    assert_eq!(
        got[2], GOLDEN_UNIT[2],
        "model 3 (the struck kit) moved: if that was meant, say so with DSP_VERSION and the size \
         of the change (CANTUS_GOLDEN_DUMP, tools/tympanum-phys/golden_delta.py)"
    );
    assert_eq!(
        got[2], still[2],
        "Spread reached model 3's struck drums or a cymbal"
    );
}

/// The golden's groove: every drum and every plate articulation of the studio kit — the kick,
/// the snare, two toms, the hat closed, open, pedalled shut and by the foot, both crashes, the
/// ride's bow, bell and edge — each piece struck at least twice, some into their own ring.
const GOLDEN_GROOVE: [(usize, u8, u8); 18] = [
    (0, 36, 118),
    (0, 42, 90),
    (3_000, 38, 112),
    (6_000, 42, 60),
    (6_000, 51, 70),
    (9_100, 45, 100),
    (12_000, 49, 120),
    (13_500, 53, 100),
    (15_000, 0, 120),
    (15_050, 46, 100),
    (18_000, 57, 90),
    (21_000, 0, 2),
    (24_000, 51, 96),
    (27_000, 59, 110),
    (30_000, 43, 90),
    (33_000, 44, 80),
    (36_000, 49, 60),
    (40_000, 51, 127),
];

/// Models 1, 2 and 3 — `DSP_VERSION` 25. Recorded 2026-12-05 from the code beta.19 and beta.20
/// shipped (no sample moved at the pinning: ADR 0173; model 3 was `0x9974_d521_dad3_1d6f`).
///
/// Model 3 re-blessed the same day for the struck ride (ADR 0174: the bow, the bell and the edge
/// struck under model 7): against the pinned groove, max |Δ| 0.63, RMS of Δ −23.8 dBFS, the
/// groove's RMS 0.1195 → 0.1274 (+0.55 dB) (`golden_delta.py`). Models 1 and 2 the same bits,
/// key 59 at zone −1 included.
///
/// Model 3 re-blessed back on 2026-12-06 (ADR 0174, third amendment): the owner told the struck
/// ride from the recording on every page of his blind test, so under model 7 the ride's bow, bell
/// and edge play the recorded tables again and the drums stay struck. Against the struck-ride
/// pin (`0x7b43_c50f_4211_de3c`): max |Δ| 0.63, RMS of Δ −23.8 dBFS, the groove's RMS
/// 0.1274 → 0.1195 (−0.55 dB) — the exact reverse of the move above, and the hash is the one
/// pinned before the ride was struck (`0x9974_d521_dad3_1d6f`). Models 1 and 2 the same bits.
const GOLDEN_STILL: [u64; 3] = [
    0xfb10_7f0c_a170_0a4e,
    0x3439_f0cb_21ea_4fd2,
    0x9974_d521_dad3_1d6f,
];

/// A new kit's groove since `DSP_VERSION` 31 (27 on its branch; r51, ADR 0200): [`GOLDEN_STILL`] with each drum's
/// hits landing apart (Spread at its default). Against [`GOLDEN_STILL`], measured with
/// `tools/tympanum-phys/golden_delta.py`: models 1 and 2 max |Δ| 0.019 / 0.020, RMS of Δ
/// −50.7 / −51.1 dBFS, their RMS +0.10 dB; model 3 the same bits.
const GOLDEN_UNIT: [u64; 3] = [
    0xde63_360f_d4e3_9e19,
    0x4568_3c48_4064_67de,
    0x9974_d521_dad3_1d6f,
];

/// **T-51, the mono-microphone test, turned round** (ADR 0174, third amendment): since the
/// owner's blind test (2026-12-06) model 3's ride is the recording again, so each microphone —
/// its own close microphone (8) and the mono room (11), which hear a recorded plate's *side*
/// alone, and the overhead pair (9) — hears **model 2's ride to the bit** at the bow, the bell
/// and the edge. A struck piece left standing in the ride's place would give the mono ones the
/// main instead (`one_source`), and this test would catch it.
#[test]
fn the_ride_under_model_3_is_the_recorded_ride_in_every_microphone() {
    cache::warm_modelled("studio");
    let solo = |model: f32, mic: usize, key: u8| {
        let solo = format!("o{mic}.solo");
        let mut u = Unit::new(48_000.0);
        u.configure(&spec(&[("model", model), (solo.as_str(), 1.0)]), &[]);
        hit(&mut u, key, 1);
        let (mut l, mut r) = (vec![0.0f32; 24_000], vec![0.0f32; 24_000]);
        u.process(&mut l, &mut r);
        (l, r)
    };
    let db = |x: &[f32]| {
        let e = x.iter().map(|v| v * v).sum::<f32>() / x.len() as f32;
        10.0 * cantus_dsp::math::log10(e.max(1e-30))
    };
    for (mic, name) in [
        (8usize, "the ride's microphone"),
        (11, "the mono room"),
        (9, "the overheads"),
    ] {
        for key in [51u8, 53, 59] {
            let (two, three) = (solo(2.0, mic, key), solo(3.0, mic, key));
            assert!(db(&three.0) > -90.0, "{name} does not hear key {key}");
            assert!(
                two == three,
                "{name}, key {key}: model 3's ride is not model 2's recording"
            );
        }
    }
}

// r51:tympanum-knobs — Spread heard (ADR 0200).

/// Spread through a `Unit`, as a song plays it: a drum's two hits of one strength differ hit
/// to hit at the default (each lands apart) and are one sound at 0; a cymbal's never hear
/// it; and model 3's studio drums (struck) never do either. The same groove at 0 is the code
/// before Spread to the bit — `each_model_s_groove_through_a_unit_is_pinned`'s
/// [`GOLDEN_STILL`].
#[test]
fn spread_scatters_a_drums_hits_and_never_a_cymbal_s() {
    use cantus_core::inst::tympanum::SPREAD_KEYS;
    let n = 48_000;
    // Two snares a beat apart, two crashes: each pair at one strength.
    let snares = [(0usize, 38u8, 100u8), (24_000, 38, 100)];
    let crashes = [(0usize, 49u8, 100u8), (24_000, 49, 100)];
    let still = |model: f32| {
        let mut k = vec![("model", model)];
        k.extend(SPREAD_KEYS.iter().map(|s| (*s, 0.0)));
        spec(&k)
    };
    for model in [1.0f32, 2.0] {
        let (a, _, _) = render_events(&spec(&[("model", model)]), &snares, 64, n);
        let (b, _, _) = render_events(&still(model), &snares, 64, n);
        assert!(
            a != b,
            "model {model}: the snare's hits land apart at the default"
        );
        // Wide open, the two hits of one strength are two sounds: the second's bands differ
        // from the first's by more than the model's own variation does at 0.
        let wide = spec(&[("model", model), ("p1.spread", 1.0)]);
        let (w, _, _) = render_events(&wide, &snares, 64, n);
        assert!(
            w != a && w != b,
            "model {model}: Spread 1 is its own scatter"
        );
        let (c, _, _) = render_events(&spec(&[("model", model)]), &crashes, 64, n);
        let (d, _, _) = render_events(&still(model), &crashes, 64, n);
        assert!(c == d, "model {model}: a crash never hears Spread");
    }
    // Model 3 on the studio kit: the snare is struck where its physics lands the stick.
    let (a, _, _) = render_events(&spec(&[("model", 3.0)]), &snares, 64, n);
    let (b, _, _) = render_events(&still(3.0), &snares, 64, n);
    assert!(a == b, "a struck snare never hears Spread");
}

/// A bake's identity (round 43's struck pieces baked) is the piece's tuning, ring and gain:
/// Spread and Wires reach no struck piece (ADR 0200), so neither moves a bake's key — a kit's
/// bakes are found again whatever the two knobs say. (Its `DSP_VERSION` is in the file's name:
/// 27 bakes each piece again once.)
#[test]
fn spread_and_wires_move_no_bake() {
    cache::warm_modelled("studio");
    let m = cache::modelled("studio").expect("the studio kit");
    let keys = |s: &NativeSpec| {
        let (pads, n) = pads_of(s, &m);
        pads[..n]
            .iter()
            .map(|(_, p)| {
                let b = crate::inst::tympanum_bake::spec_of(p);
                (b.ratio.to_bits(), b.decay.to_bits(), b.gain.to_bits())
            })
            .collect::<Vec<_>>()
    };
    let plain = spec(&[("model", 3.0)]);
    let moved = spec(&[
        ("model", 3.0),
        ("p0.spread", 1.0),
        ("p1.spread", 0.0),
        ("p1.wires", 2.0),
        ("p3.wires", 0.0),
    ]);
    assert_eq!(keys(&plain), keys(&moved));
}

/// Wires through a `Unit` (ADR 0200): on the jazz kit's snare, 1 is a new kit's sound to the
/// bit, 0 and 2 move it; the studio kit's snare (no measurement of its wires) and the jazz
/// kit's other pieces never hear it; under model 3 the jazz snare still does (it has no struck
/// snare standing in).
#[test]
fn wires_move_the_jazz_snare_alone() {
    let play = |kit: &str, model: f32, key: u8, wires: Option<f32>| {
        cache::warm_modelled(kit);
        let mut s = spec(&[("model", model)]);
        s.set_text(KIT_KEY, Some(format!("model:{kit}"))).unwrap();
        if let Some(w) = wires {
            s.set("p1.wires", w);
        }
        let mut u = Unit::new(48_000.0);
        u.configure(&s, &[]);
        hit(&mut u, key, 1);
        let (mut l, mut r) = (vec![0.0f32; 24_000], vec![0.0f32; 24_000]);
        u.process(&mut l, &mut r);
        (l, r)
    };
    for model in [1.0f32, 2.0, 3.0] {
        let plain = play("jazz", model, 38, None);
        assert!(
            plain == play("jazz", model, 38, Some(1.0)),
            "model {model}: 1 is the table"
        );
        assert!(
            plain != play("jazz", model, 38, Some(0.0)),
            "model {model}: snares off"
        );
        assert!(
            plain != play("jazz", model, 38, Some(2.0)),
            "model {model}: looser"
        );
        // The kick (another piece) never hears the snare's wires.
        assert!(play("jazz", model, 36, None) == play("jazz", model, 36, Some(0.0)));
    }
    for model in [1.0f32, 2.0] {
        let plain = play("studio", model, 38, None);
        assert!(
            plain == play("studio", model, 38, Some(0.0)),
            "the studio snare rests"
        );
    }
}
