//! r43:arcus-fix — Arcus at rest (ADR 0157's amendment of round 43): a rested instance writes
//! exact zeros, comes to rest after any history (a choke of a note held under a slur once left
//! a voice bowing for ever), and plays its next notes to the bit as a new instance skipped as
//! far and handed the same controllers — at every block size.
//!
//! The controllers are the player's input, not the instrument's memory: a mod wheel moved to
//! 0 is still the dynamic's (`Controls::dynamic`, *once it has moved*), so the new twin is
//! handed the controllers where the history left them, as the kind-wide contract's twins are
//! (`cantus-engine/tests/inst_contract.rs`, `last_controls`).

use super::tables::Instrument;
use super::tests::{first_difference, variety, SR};
use super::*;

/// What a history does to the instance.
#[derive(Copy, Clone, Debug)]
enum Do {
    On(u8, f32, u64),
    Off(u8, u64),
    Choke(u8, u64),
    Art(u64, Option<Art>, Option<BowDir>),
    Cc(u8, f32),
    Bend(f32),
    Sustain(bool),
    Press(u64, f32),
    AllOff,
}

fn apply(f: &mut Arcus, d: Do) {
    match d {
        Do::On(k, v, id) => f.note_on(k, v, id),
        Do::Off(k, id) => f.note_off(k, id),
        Do::Choke(k, id) => f.choke(k, id),
        Do::Art(id, a, b) => f.note_art(id, a, b),
        Do::Cc(w, v) => f.controller(w, v),
        Do::Bend(st) => f.pitch_bend(st),
        Do::Sustain(down) => f.sustain(down),
        Do::Press(id, v) => f.expression(id, 1, v),
        Do::AllOff => f.all_notes_off(),
    }
}

/// A small deterministic generator (xorshift64*).
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 >> 12;
        self.0 ^= self.0 << 25;
        self.0 ^= self.0 >> 27;
        self.0.wrapping_mul(0x2545_f491_4f6c_dd1d)
    }
    fn range(&mut self, lo: usize, hi: usize) -> usize {
        lo + (self.next() % (hi - lo + 1) as u64) as usize
    }
    fn unit(&mut self) -> f32 {
        (self.next() >> 40) as f32 / (1u64 << 24) as f32
    }
}

/// A history of `frames`: notes on and off, chokes, slurs and strokes by their art,
/// controllers, the pedal, pressure, an all-notes-off now and then — every note let go and
/// every controller back at 0 by its end ([`finals`]).
fn history(frames: usize, seed: u64) -> Vec<(usize, Do)> {
    let mut rng = Rng(seed | 1);
    let mut ev = Vec::new();
    let mut held: Vec<(u8, u64)> = Vec::new();
    let mut id = 100 + seed % 1000;
    let mut f = 0;
    let arts = [
        None,
        Some(Art::Legato),
        Some(Art::Staccato),
        Some(Art::Spiccato),
        Some(Art::Pizzicato),
        Some(Art::Tremolo),
        Some(Art::Chop),
        Some(Art::Sustain),
    ];
    while f < frames * 3 / 4 {
        match rng.range(0, 99) {
            0..=39 if held.len() < 6 => {
                id += 1;
                let key = rng.range(28, 96) as u8;
                let art = arts[rng.range(0, arts.len() - 1)];
                if art.is_some() || rng.range(0, 3) == 0 {
                    let bow = match rng.range(0, 2) {
                        0 => None,
                        1 => Some(BowDir::Down),
                        _ => Some(BowDir::Up),
                    };
                    ev.push((f, Do::Art(id, art, bow)));
                }
                ev.push((f, Do::On(key, 0.05 + 0.95 * rng.unit(), id)));
                held.push((key, id));
            }
            40..=69 if !held.is_empty() => {
                let (key, id) = held.remove(rng.range(0, held.len() - 1));
                if rng.range(0, 3) == 0 {
                    ev.push((f, Do::Choke(key, id)));
                } else {
                    ev.push((f, Do::Off(key, id)));
                }
            }
            70..=84 => {
                let d = match rng.range(0, 5) {
                    0 => Do::Bend(rng.unit() * 4.0 - 2.0),
                    1 => Do::Sustain(rng.range(0, 1) == 0),
                    w => Do::Cc((w - 2) as u8, rng.unit()),
                };
                ev.push((f, d));
            }
            85..=94 if !held.is_empty() => {
                let (_, nid) = held[rng.range(0, held.len() - 1)];
                ev.push((f, Do::Press(nid, rng.unit())));
            }
            99 => {
                ev.push((f, Do::AllOff));
                held.clear();
            }
            _ => {}
        }
        f += rng.range(1, 6_000);
    }
    let end = frames * 3 / 4;
    for (key, id) in held {
        ev.push((end, Do::Off(key, id)));
    }
    for d in finals() {
        ev.push((end, d));
    }
    ev
}

/// Where every history leaves the controllers.
fn finals() -> [Do; 6] {
    [
        Do::Sustain(false),
        Do::Bend(0.0),
        Do::Cc(0, 0.0),
        Do::Cc(1, 0.0),
        Do::Cc(2, 0.0),
        Do::Cc(3, 0.0),
    ]
}

/// Play `score` from frame 0 for `frames`, its blocks cut by `block` and at every event,
/// added into the returned buffers.
fn play(
    f: &mut Arcus,
    score: &[(usize, Do)],
    frames: usize,
    block: &mut dyn FnMut() -> usize,
) -> (Vec<f32>, Vec<f32>) {
    let (mut l, mut r) = (vec![0.0f32; frames], vec![0.0f32; frames]);
    let (mut at, mut e) = (0, 0);
    while at < frames {
        while e < score.len() && score[e].0 <= at {
            apply(f, score[e].1);
            e += 1;
        }
        let next = score.get(e).map_or(frames, |x| x.0.max(at + 1));
        let n = block().max(1).min(next - at).min(frames - at);
        f.process(&mut l[at..at + n], &mut r[at..at + n]);
        at += n;
    }
    (l, r)
}

/// Silence in blocks until the instance rests (at most `cap` frames): the frames it took.
fn rest(f: &mut Arcus, cap: usize, block: &mut dyn FnMut() -> usize) -> Option<usize> {
    let mut l = vec![0.0f32; 4096];
    let mut r = vec![0.0f32; 4096];
    let mut n = 0;
    while !f.at_rest() {
        if n > cap {
            return None;
        }
        let b = block().clamp(1, 4096);
        l[..b].fill(0.0);
        r[..b].fill(0.0);
        f.process(&mut l[..b], &mut r[..b]);
        n += b;
    }
    Some(n)
}

/// The phrase after the rest: a bowed note, a slur, a pluck, a tremolo, a re-bow.
fn wake() -> Vec<(usize, Do)> {
    vec![
        (64, Do::On(50, 0.7, 9_001)),
        (6_000, Do::Art(9_002, Some(Art::Legato), None)),
        (6_000, Do::On(53, 0.6, 9_002)),
        (6_100, Do::Off(50, 9_001)),
        (12_000, Do::Off(53, 9_002)),
        (13_000, Do::Art(9_003, Some(Art::Pizzicato), None)),
        (13_000, Do::On(45, 0.8, 9_003)),
        (15_000, Do::Off(45, 9_003)),
        (16_000, Do::Art(9_004, Some(Art::Tremolo), None)),
        (16_000, Do::On(62, 0.5, 9_004)),
        (22_000, Do::Off(62, 9_004)),
        (22_500, Do::On(62, 0.9, 9_005)),
        (27_000, Do::Off(62, 9_005)),
    ]
}

/// The settings the rest is held on: the variety's, a fiddler's pair (one bow on two
/// strings, a drone, sympathy) and the four instruments at their defaults.
fn settings() -> Vec<ArcusSettings> {
    let mut v = variety();
    for inst in Instrument::ALL {
        v.push(ArcusSettings {
            instrument: inst,
            ..ArcusSettings::default()
        });
    }
    v.push(ArcusSettings {
        instrument: Instrument::Violin,
        mode: crate::voices::PlayMode::Mono,
        pair: 1.0,
        sym: 1.0,
        fiddle: 1.0,
        grit: 1.0,
        ..ArcusSettings::default()
    });
    v.push(ArcusSettings {
        instrument: Instrument::Cello,
        mode: crate::voices::PlayMode::Legato,
        pair: 1.0,
        ..ArcusSettings::default()
    });
    v
}

/// The longest silence any history may need to rest: the longest ring at these settings is
/// a pizzicato's on the bass and the sympathy's open strings, a few seconds.
const CAP: usize = 30 * 48_000;

#[test]
fn a_default_arcus_at_rest_writes_exact_zeros_at_every_block_size() {
    for s in [ArcusSettings::default()].iter().chain(settings().iter()) {
        let mut f = Arcus::new(SR);
        f.set(s);
        assert!(f.at_rest(), "{s:?}: a new instance rests");
        for n in [1usize, 7, 64, 256, 1000, 4096] {
            let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
            assert!(!f.process(&mut l, &mut r), "{s:?}: a rested block wrote");
            assert!(l.iter().chain(&r).all(|x| x.to_bits() == 0));
            assert!(f.at_rest());
        }
        // … and played, then come to rest, the same exact zeros.
        let score = history(48_000, 7);
        let _ = play(&mut f, &score, 48_000, &mut || 256);
        assert!(rest(&mut f, CAP, &mut || 256).is_some(), "{s:?}: no rest");
        for n in [1usize, 300, 4096] {
            let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
            assert!(!f.process(&mut l, &mut r));
            assert!(l.iter().chain(&r).all(|x| x.to_bits() == 0));
            assert!(f.at_rest());
        }
    }
}

#[test]
fn a_note_choked_under_a_slur_lets_the_instrument_rest() {
    // The contract's history, reduced: a legato cello holds A, slurs to B, lets B go (the
    // voice stays on B; the allocator goes back to A) and A is choked. Before r43:arcus-fix
    // the allocator kept A for ever and the voice bowed on.
    let mut f = Arcus::new(SR);
    f.set(&ArcusSettings::default());
    let score = vec![
        (0, Do::On(46, 0.7, 1)),
        (4_800, Do::On(53, 0.7, 2)),
        (9_600, Do::Off(53, 2)),
        (14_400, Do::Choke(46, 1)),
        (20_000, Do::On(50, 0.7, 3)),
        (30_000, Do::Off(50, 3)),
    ];
    let _ = play(&mut f, &score, 40_000, &mut || 256);
    let took = rest(&mut f, CAP, &mut || 256);
    assert!(took.is_some(), "the cello bows on after the choke");
    // A double stop's second string choked (one bow on two strings) lets go too.
    let mut f = Arcus::new(SR);
    f.set(&ArcusSettings {
        mode: crate::voices::PlayMode::Mono,
        pair: 1.0,
        ..ArcusSettings::default()
    });
    let score = vec![
        (0, Do::On(50, 0.7, 1)),
        (0, Do::On(57, 0.7, 2)),
        (9_600, Do::Choke(57, 2)),
        (14_400, Do::Off(50, 1)),
    ];
    let _ = play(&mut f, &score, 20_000, &mut || 256);
    assert!(
        rest(&mut f, CAP, &mut || 256).is_some(),
        "the double stop rings on"
    );
}

/// Play `history`, rest, then `wake()`; the new twin skipped as far, handed the same
/// controllers, then `wake()`. Both runs' blocks from `seed`.
fn rested_and_new(s: &ArcusSettings, seed: u64, block: usize) -> Result<(), String> {
    let mut rng = Rng(seed.wrapping_mul(31) | 1);
    let mut blocks = move || {
        if block > 0 {
            block
        } else {
            rng.range(1, 1500)
        }
    };
    let len = 24_000 + (seed as usize % 5) * 12_000;
    let score = history(len, seed);
    let mut a = Arcus::new(SR);
    a.set(s);
    let _ = play(&mut a, &score, len, &mut blocks);
    let Some(waited) = rest(&mut a, CAP, &mut blocks) else {
        return Err(format!("no rest within {} s", CAP / 48_000));
    };
    let mut b = Arcus::new(SR);
    b.set(s);
    b.skip(len + waited);
    for d in finals() {
        apply(&mut b, d);
    }
    if !b.at_rest() {
        return Err("the new twin, handed the controllers, is not at rest".into());
    }
    let w = wake();
    let out_a = play(&mut a, &w, 36_000, &mut blocks);
    let out_b = play(&mut b, &w, 36_000, &mut blocks);
    if !out_a.0.iter().any(|x| *x != 0.0) {
        return Err("the wake is silent".into());
    }
    match first_difference(&out_a, &out_b) {
        None => Ok(()),
        Some(i) => Err(format!(
            "the rested instance differs from a new one at frame {i}: {:e} against {:e}",
            out_a.0[i], out_b.0[i]
        )),
    }
}

#[test]
fn after_any_history_and_rest_the_next_notes_are_a_new_instance_s_to_the_bit() {
    let mut bad = Vec::new();
    for (i, s) in settings().iter().enumerate() {
        for k in 0..4u64 {
            let seed = 0x5eed_0000 + 97 * i as u64 + k;
            if let Err(e) = rested_and_new(s, seed, 0) {
                bad.push(format!(
                    "{:?} {:?} {:?} (seed {seed}): {e}",
                    s.instrument, s.technique, s.mode
                ));
            }
        }
    }
    assert!(bad.is_empty(), "{}", bad.join("\n"));
}

#[test]
fn the_rest_and_the_wake_are_the_same_bits_at_every_block_size() {
    // One history, its silence and the wake rendered as one stream at fixed frames, in
    // blocks of 1, 37, 256 and 4096 and random ones: the same bits, and at rest at the end.
    for s in [
        ArcusSettings::default(),
        ArcusSettings {
            instrument: Instrument::Violin,
            mode: crate::voices::PlayMode::Mono,
            pair: 1.0,
            sym: 1.0,
            ..ArcusSettings::default()
        },
    ] {
        let mut score = history(30_000, 11);
        // (Ten seconds of silence: the violin's open strings in sympathy ring longest.)
        let wake_at = 30_000 + 10 * 48_000;
        score.extend(wake().into_iter().map(|(f, d)| (f + wake_at, d)));
        let frames = wake_at + 36_000 + 10 * 48_000;
        let run = |b: usize| {
            let mut f = Arcus::new(SR);
            f.set(&s);
            let mut rng = Rng(99);
            let mut blocks = || if b > 0 { b } else { rng.range(1, 3000) };
            let out = play(&mut f, &score, frames, &mut blocks);
            (out, f.at_rest())
        };
        let (reference, rested) = run(256);
        assert!(rested, "{:?}: not at rest at the end", s.instrument);
        for b in [1usize, 37, 4096, 0] {
            let (out, rested_b) = run(b);
            assert_eq!(
                first_difference(&reference, &out),
                None,
                "{:?}: blocks of {b}",
                s.instrument
            );
            assert_eq!(rested, rested_b);
        }
    }
}

/// Everything an instance holds but its telemetry (the peak, the CPU, the stolen count), the
/// pool's scratch lanes and the pitch table's reference: what makes its next note.
fn state(f: &Arcus) -> String {
    format!(
        "{:?}
{:?}
{:?}
{:?} {:?} {:?}
{:?}
{:?}
{:?}
{:?}
{:?} {:?} {:?}
{:?}
{:?}
{:?}
{:?}
{:?} {:?} {:?} {:?} {:?} {:?}",
        f.s,
        f.voices,
        f.alloc,
        f.ctl,
        f.sustain,
        f.clock,
        f.buf_l,
        f.buf_r,
        f.body,
        f.upper_body,
        f.rad_c,
        f.rad_c2,
        f.rad,
        f.sym,
        f.eq,
        f.out,
        f.tuning,
        f.pending,
        f.last_on,
        f.shuffle,
        f.next_dir,
        f.newest,
        f.worn,
    )
}

#[test]
fn a_rested_instance_renewed_holds_what_a_new_one_holds() {
    // The strongest form of "as good as new": every field (to its Debug's digits, which
    // round-trip) is a new instance's, skipped as far and handed the same controllers — a
    // field a renewal forgets to restore fails here before it moves a sample.
    for (i, s) in settings().iter().enumerate() {
        let seed = 0x5eed_0000 + 97 * i as u64;
        let len = 24_000 + (seed as usize % 5) * 12_000;
        let score = history(len, seed);
        let mut a = Arcus::new(SR);
        a.set(s);
        let _ = play(&mut a, &score, len, &mut || 256);
        let waited = rest(&mut a, CAP, &mut || 256).expect("a rest");
        a.renew_at_rest();
        let mut b = Arcus::new(SR);
        b.set(s);
        b.skip(len + waited);
        for d in finals() {
            apply(&mut b, d);
        }
        let (sa, sb) = (state(&a), state(&b));
        if sa != sb {
            let at = sa
                .bytes()
                .zip(sb.bytes())
                .position(|(x, y)| x != y)
                .unwrap_or(sa.len().min(sb.len()));
            let from = at.saturating_sub(300);
            panic!(
                "{:?} {:?}: the renewed instance differs from a new one near
{}
---- new ----
{}",
                s.instrument,
                s.technique,
                &sa[from..(at + 200).min(sa.len())],
                &sb[from..(at + 200).min(sb.len())]
            );
        }
        // … and a reset one too.
        let mut c = Arcus::new(SR);
        c.set(s);
        let _ = play(&mut c, &score, len, &mut || 256);
        c.reset();
        c.skip(len + waited);
        for d in finals() {
            apply(&mut c, d);
        }
        assert_eq!(state(&c), sb, "{:?}: a reset instance", s.instrument);
    }
}

/// What the telemetry says of the knobs the playing takes the place of (round 51): the dynamic
/// and the contact in force, and by what, are the ones the voice bows with.
#[test]
fn the_telemetry_names_what_the_playing_takes_the_place_of() {
    let new = |vel_dyn: f32| {
        let mut s = ArcusSettings {
            dynamic: 0.6,
            vel_dyn,
            mpe_slide: 0.5,
            ..ArcusSettings::default()
        };
        s.instrument = Instrument::Cello;
        let mut a = Arcus::new(SR);
        a.set(&s);
        a
    };
    let read = |a: &mut Arcus| {
        let _ = play(a, &[], 512, &mut || 256);
        let mut t = [0.0f32; 64];
        a.telemetry(&mut t);
        (t[tel::ASKED], t[tel::CONTACT], t[tel::OVER] as u32)
    };
    let near = |a: f32, b: f32, what: &str| assert!((a - b).abs() < 1e-4, "{what}: {a}, not {b}");

    // Nothing sounds: nothing said.
    assert_eq!(read(&mut new(0.0)), (0.0, 0.0, 0));
    // The knob's own, with the velocity out of it; half of each; the velocity alone.
    for (share, want) in [(0.0, 0.6), (0.5, 0.4), (1.0, 0.2)] {
        let mut a = new(share);
        a.note_on(50, 0.2, 1);
        let (asked, contact, over) = read(&mut a);
        near(asked, want, "the velocity's share");
        near(contact, 1.0, "the contact at its knob");
        assert_eq!(over, 0, "a note alone takes nothing by a controller");
    }
    // Each hand on it, one after the other.
    let mut a = new(0.0);
    a.note_on(50, 0.8, 1);
    a.controller(1, 0.5);
    let (asked, _, over) = read(&mut a);
    near(asked, 0.3, "the pedal at a half");
    assert_eq!(over, tel::BY_PEDAL);
    a.controller(1, 1.0);
    a.controller(0, 0.25);
    let (asked, _, over) = read(&mut a);
    near(asked, 0.25, "the mod wheel");
    assert_eq!(over, tel::BY_CONTROLLER);
    a.expression(1, 1, 0.9);
    let (asked, _, over) = read(&mut a);
    near(asked, 0.9, "the note's pressure");
    assert_eq!(over, tel::BY_CONTROLLER | tel::BY_PRESSURE);
    // The finger up the key: half of a slide of one half is a quarter of the way out.
    a.expression(1, 2, 0.75);
    let (_, contact, over) = read(&mut a);
    near(contact, 0.917_004, "the slide: two to the minus an eighth");
    assert_ne!(over & tel::BY_SLIDE, 0);
    a.expression(1, 2, 0.5);
    a.controller(4, 0.7);
    let (_, contact, over) = read(&mut a);
    near(contact, 1.0, "the finger back in the middle");
    assert_eq!(over & (tel::BY_SLIDE | tel::BY_VIBRATO), tel::BY_VIBRATO);

    // A pluck has no bow on the string, so no contact.
    let mut a = new(0.0);
    a.note_art(1, Some(Art::Pizzicato), None);
    a.note_on(50, 0.8, 1);
    a.expression(1, 2, 0.9);
    let (_, contact, over) = read(&mut a);
    assert_eq!((contact, over & tel::BY_SLIDE), (0.0, 0));
}
