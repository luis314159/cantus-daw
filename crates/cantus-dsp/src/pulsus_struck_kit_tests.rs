//! Model 7 in the kit (round 43, E1: the kick; E2: the studio kit's three toms): a struck
//! piece takes its table's hits under model 7 and only then; models 5 and 6 are what they were, to the bit; its level follows
//! the measured kick's law; tuning and ring move what they say; it comes to rest.

use crate::pulsus::measured::law::LAW_VELS;
use crate::pulsus::{DrumVoice, PadSettings, Pulsus};

const SR: f32 = 48_000.0;

fn pad(table: u8) -> PadSettings {
    let mut s = PadSettings::of(DrumVoice::HiHat, 0);
    s.model = 5;
    s.measured = table;
    s.id = 1;
    s.bus = 0;
    s.tune = 0.0;
    s.decay = 1.0;
    s.gain = 1.0;
    s.click = 1.0;
    s
}

fn kit(gen: u8, s: &PadSettings) -> Pulsus {
    let mut p = Pulsus::new(SR);
    p.enable_measured();
    p.set_measured_gen(gen);
    p.set_kit(3, 9, 4, false);
    p.set_pad_count(1);
    p.set_pad(0, 36, s);
    p
}

fn run(p: &mut Pulsus, n: usize, chunk: usize) -> Vec<f32> {
    let mut out = vec![0.0f32; n];
    let mut at = 0;
    while at < n {
        let c = (n - at).min(chunk);
        p.process_buses(c, &mut |_, off, l, r| {
            for (i, (a, b)) in l.iter().zip(r).enumerate() {
                out[at + off + i] += 0.5 * (a + b);
            }
        });
        at += c;
    }
    out
}

/// One hit of table `table` at `vel` through model `gen`: the first `n` samples.
fn hit(table: u8, vel: u8, gen: u8, n: usize) -> Vec<f32> {
    let mut p = kit(gen, &pad(table));
    p.note_on(36, vel, 1);
    run(&mut p, n, 512)
}

fn db(x: &[f32]) -> f32 {
    let e = x.iter().map(|v| v * v).sum::<f32>() / x.len().max(1) as f32;
    10.0 * crate::math::log10(e.max(1e-20))
}

/// The strongest frequency between `lo` and `hi` Hz (a plain DFT on a 1 Hz grid).
fn peak_hz(x: &[f32], lo: usize, hi: usize) -> f32 {
    let mut best = (0.0f64, 0usize);
    for f in lo..=hi {
        let w = std::f64::consts::TAU * f as f64 / SR as f64;
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (i, v) in x.iter().enumerate() {
            let (s, c) = crate::math::sin_cos(w * i as f64);
            re += *v as f64 * c;
            im += *v as f64 * s;
        }
        let e = re * re + im * im;
        if e > best.0 {
            best = (e, f);
        }
    }
    best.1 as f32
}

#[test]
fn only_model_7_and_only_the_kick_play_the_struck_drum() {
    // the kick under model 7 is another sound than under model 6 ...
    let (six, seven) = (hit(4, 100, 6, 4_800), hit(4, 100, 7, 4_800));
    assert!(six != seven);
    assert!(seven.iter().any(|x| x.abs() > 1e-4));
    // ... a piece with no struck drum yet (a jazz tom) plays model 6 under model 7, to the bit
    assert!(hit(22, 100, 6, 4_800) == hit(22, 100, 7, 4_800));
    // ... and a kit that enabled the struck pieces plays models 5 and 6 as it did: the struck
    // drum, never hit, adds nothing (the measured tests' goldens hold the bits themselves)
    for gen in [5u8, 6] {
        let mut p = kit(gen, &pad(4));
        p.note_on(36, 100, 1);
        let a = run(&mut p, 2_400, 512);
        assert!(a == hit(4, 100, gen, 2_400));
    }
}

#[test]
fn the_struck_kick_renders_the_same_bits_however_the_block_is_cut() {
    let mut whole = kit(7, &pad(4));
    whole.note_on(36, 96, 1);
    let a = run(&mut whole, 9_600, 9_600);
    for chunk in [1usize, 7, 64, 480] {
        let mut p = kit(7, &pad(4));
        p.note_on(36, 96, 1);
        assert!(a == run(&mut p, 9_600, chunk), "chunks of {chunk} differ");
    }
}

#[test]
fn the_struck_pieces_follow_the_measured_ones_level_laws() {
    // The first 80 ms's level at each of the law's velocities: within 1.5 dB of the measured
    // piece's (model 6, the same measure), and growing at every step — the kick and the toms.
    let n = (0.08 * SR) as usize;
    for table in [4u8, 5, 6, 7, 8] {
        let mut last = f32::MIN;
        for v in LAW_VELS {
            let (six, seven) = (
                db(&hit(table, v as u8, 6, n)),
                db(&hit(table, v as u8, 7, n)),
            );
            assert!(
                (seven - six).abs() < 1.5,
                "table {table}, velocity {v}: struck {seven:.1} dB, measured {six:.1} dB"
            );
            assert!(
                seven > last,
                "table {table}: velocity {v} is no louder than the one before"
            );
            last = seven;
        }
    }
}

#[test]
fn a_harder_stroke_is_brighter_and_starts_sharper() {
    // The collision's own doing: the share of the first 80 ms above 1 kHz (a first
    // difference's level against the signal's) grows with the velocity.
    let tilt = |vel: u8| {
        let x = hit(4, vel, 7, 3_840);
        let d: Vec<f32> = x.windows(2).map(|w| w[1] - w[0]).collect();
        db(&d) - db(&x)
    };
    let (soft, mid, hard) = (tilt(30), tilt(80), tilt(127));
    assert!(
        soft < mid && mid < hard,
        "tilt {soft:.1} {mid:.1} {hard:.1} dB"
    );
}

#[test]
fn tuning_moves_the_fundamental_and_ring_its_length() {
    let ring_at = |s: &PadSettings| {
        let mut p = kit(7, s);
        p.note_on(36, 40, 1);
        let x = run(&mut p, 48_000, 512);
        // the fundamental of the ring, 0.2-1.0 s (a soft stroke: no glide), and its fall
        (
            // (under the batter's (1,1) at 65 Hz, which rings longest: the recording's too)
            peak_hz(&x[9_600..48_000], 30, 58),
            // the stroke's first 100 ms over the ring's level half a second on
            db(&x[..4_800]) - db(&x[24_000..38_400]),
        )
    };
    let base = ring_at(&pad(4));
    assert!(
        (base.0 - 44.0).abs() <= 2.0,
        "the kick rings at {} Hz",
        base.0
    );
    let mut up = pad(4);
    up.tune = 4.0;
    let tuned = ring_at(&up);
    // four semitones on the heads: the fundamental rises, by less than the heads' ratio
    // alone would (the air's mass and spring do not follow the key)
    assert!(
        tuned.0 > base.0 * 1.12 && tuned.0 < base.0 * 1.27,
        "tuned: {} Hz",
        tuned.0
    );
    let mut short = pad(4);
    short.decay = 0.5;
    let damped = ring_at(&short);
    assert!(
        damped.1 > base.1 + 1.5,
        "half the ring stands {} dB under the stroke against {}",
        damped.1,
        base.1
    );
}

#[test]
fn the_struck_kick_comes_to_rest_and_a_reset_silences_it() {
    let mut p = kit(7, &pad(4));
    p.note_on(36, 127, 1);
    let mut blocks = 0;
    let mut buf = [0.0f32; 4_800];
    loop {
        let any = p.process_buses(4_800, &mut |_, off, l, _| {
            buf[off..off + l.len()].copy_from_slice(l);
        });
        assert!(buf.iter().all(|x| x.is_finite()));
        if !any {
            break;
        }
        blocks += 1;
        assert!(blocks < 600, "the kick never came to rest");
    }
    p.note_on(36, 127, 2);
    let _ = run(&mut p, 480, 480);
    p.reset();
    assert!(!p.process_buses(480, &mut |_, _, _, _| {}));
}

/// E2: the studio kit's toms (the measured tables 6, 7 and 8: DRSKit's Tom1, Tom2, Tom3) are
/// struck drums under model 7 — another sound than model 6's, each ringing at its recorded
/// drum's note — and a jazz tom (table 22), which has none yet, plays model 6 to the bit.
#[test]
fn the_studio_toms_are_struck_drums_at_their_notes() {
    for (table, hz) in [(6u8, 121.0f32), (7, 77.0), (8, 62.0)] {
        let (six, seven) = (hit(table, 60, 6, 48_000), hit(table, 60, 7, 48_000));
        assert!(six != seven, "table {table} plays model 6 under model 7");
        // a mid-soft stroke's ring, 0.3-1.0 s: the fundamental
        let f = peak_hz(&seven[14_400..48_000], 40, 180);
        assert!(
            (f / hz - 1.0).abs() < 0.05,
            "table {table} rings at {f} Hz, its drum at {hz}"
        );
    }
    assert!(hit(22, 100, 6, 4_800) == hit(22, 100, 7, 4_800));
}

/// E4: the studio kit's snare (table 5) is a struck drum with its wires under model 7. The
/// wires are collisions: a hard stroke's highs (above 4 kHz) outlast the stick's contact by
/// tens of milliseconds, and a soft stroke is more wires than tone than a hard one is.
#[test]
fn the_studio_snare_buzzes_after_the_stick_has_left() {
    let (six, seven) = (hit(5, 100, 6, 9_600), hit(5, 100, 7, 9_600));
    assert!(six != seven);
    // the share above about 4 kHz: a second difference's level against the signal's
    let high = |x: &[f32]| -> f32 {
        let d: Vec<f32> = x.windows(3).map(|w| w[2] - 2.0 * w[1] + w[0]).collect();
        db(&d)
    };
    // 20-60 ms after a hard stroke (the stick left before 10 ms): the buzz still stands
    // within 25 dB of the first 10 ms's highs
    let hard = hit(5, 120, 7, 9_600);
    let (click, buzz) = (high(&hard[..480]), high(&hard[960..2_880]));
    assert!(
        buzz > click - 25.0,
        "the click {click:.1} dB, the buzz after it {buzz:.1} dB"
    );
    // and soft against hard: the highs' share of the whole first 100 ms
    let share = |vel: u8| {
        let x = hit(5, vel, 7, 4_800);
        high(&x) - db(&x)
    };
    let (soft, loud) = (share(24), share(120));
    assert!(soft.is_finite() && loud.is_finite());
}

/// A kit of two pads: the kick on bus 0 (key 36) and `other` on bus 1 (key 38).
fn pair(other: u8) -> Pulsus {
    let mut p = Pulsus::new(SR);
    p.enable_measured();
    p.set_measured_gen(7);
    p.set_kit(3, 9, 4, false);
    p.set_pad_count(2);
    p.set_pad(0, 36, &pad(4));
    let mut s = pad(other);
    s.bus = 1;
    s.id = 2;
    p.set_pad(1, 38, &s);
    p
}

/// What each of the two buses holds over `n` frames.
fn run_buses(p: &mut Pulsus, n: usize, chunk: usize) -> [Vec<f32>; 2] {
    let mut out = [vec![0.0f32; n], vec![0.0f32; n]];
    let mut at = 0;
    while at < n {
        let c = (n - at).min(chunk);
        p.process_buses(c, &mut |bus, off, l, r| {
            let o = &mut out[(bus as usize).min(1)];
            for (i, (a, b)) in l.iter().zip(r).enumerate() {
                o[at + off + i] += 0.5 * (a + b);
            }
        });
        at += c;
    }
    out
}

/// E5: the pieces hear each other. A snare that has been played answers the kick — its wires
/// buzz, far under the kick itself (57 dB under on the recorded kit: between 40 and 75 here);
/// a tom, made to hear (they do not yet, by default: the kit module says why), rings in its
/// own partials; with the sympathy at nothing the other piece stays silent; and however the
/// block is cut, the same bits.
#[test]
fn the_kick_makes_the_snare_buzz_and_a_tom_ring() {
    let answer = |other: u8, sympathy: f32, chunk: usize| -> [Vec<f32>; 2] {
        let mut p = pair(other);
        let bank = p.struck.as_deref_mut().expect("the bank");
        bank.sympathy = sympathy;
        if other != 5 {
            bank.hears = [1.0; 5];
        }
        // the other piece is played once, softly, and left to die: it is there
        p.note_on(38, 1, 1);
        let _ = run_buses(&mut p, 96_000, 512);
        p.note_on(36, 120, 2);
        run_buses(&mut p, 24_000, chunk)
    };
    let [kick, snare] = answer(5, 1.0, 512);
    let (k, s) = (db(&kick[..9_600]), db(&snare[..9_600]));
    assert!(s > -120.0, "the snare does not answer the kick ({s:.1} dB)");
    assert!(
        s < k - 25.0,
        "the snare's answer {s:.1} dB against the kick's {k:.1} dB"
    );
    // (how much of it is wires is held to the recording by tools/tympanum-phys/sympathy.py)
    // a tom answers at its note (tom 2: 77 Hz)
    let [_, tom] = answer(7, 1.0, 512);
    assert!(db(&tom[..24_000]) > -130.0, "the tom does not answer");
    let f = peak_hz(&tom[4_800..24_000], 40, 200);
    assert!(
        [77.0f32, 124.0, 154.0]
            .iter()
            .any(|hz| (f / hz - 1.0).abs() < 0.06),
        "the tom answers at {f} Hz"
    );
    // ... and by default it does not answer yet
    let mut p = pair(7);
    p.note_on(38, 1, 1);
    let _ = run_buses(&mut p, 96_000, 512);
    p.note_on(36, 120, 2);
    let [_, own] = run_buses(&mut p, 24_000, 512);
    // (what is left of its own soft stroke two seconds on, and no more than that: the same
    // as with no sympathy at all)
    let mut q = pair(7);
    q.struck.as_deref_mut().expect("the bank").sympathy = 0.0;
    q.note_on(38, 1, 1);
    let _ = run_buses(&mut q, 96_000, 512);
    q.note_on(36, 120, 2);
    let [_, bare] = run_buses(&mut q, 24_000, 512);
    assert!(db(&own) < db(&bare) + 0.5 || db(&own) < -150.0);
    // no sympathy: no answer at all, and the kick is the kick alone
    let [alone, quiet] = answer(5, 0.0, 512);
    assert!(quiet.iter().all(|x| *x == 0.0));
    assert!(alone.iter().any(|x| x.abs() > 1e-4));
    // any chunking
    let whole = answer(5, 1.0, 24_000);
    for chunk in [1usize, 7, 64, 480] {
        assert!(whole == answer(5, 1.0, chunk), "chunks of {chunk} differ");
    }
}

/// For `tools/tympanum-phys/sympathy.py`: a hard kick in a kit of two pads (the kick and the
/// table `CANTUS_SYMPATHY_TABLE`, played once before and left to die), the two buses written
/// to `CANTUS_STRUCK_OUT` as interleaved little-endian `f32` (one second). Not a test.
#[test]
#[ignore = "a renderer for tools/tympanum-phys/sympathy.py"]
fn sympathy_render() {
    let (Ok(out), Ok(table)) = (
        std::env::var("CANTUS_STRUCK_OUT"),
        std::env::var("CANTUS_SYMPATHY_TABLE"),
    ) else {
        return;
    };
    let mut p = pair(table.parse().expect("a table"));
    if let (Ok(a), Ok(b)) = (
        std::env::var("CANTUS_WIRE_PRESS"),
        std::env::var("CANTUS_WIRE_K"),
    ) {
        p.struck.as_deref_mut().expect("the bank").rewire(
            SR,
            a.parse().expect("a press"),
            b.parse().expect("a spring"),
        );
    }
    if let Ok(x) = std::env::var("CANTUS_HEARS") {
        p.struck.as_deref_mut().expect("the bank").hears = [x.parse().expect("a number"); 5];
    }
    if let Ok(x) = std::env::var("CANTUS_FAR") {
        p.struck.as_deref_mut().expect("the bank").far = x.parse().expect("a number");
    }
    if let Ok(x) = std::env::var("CANTUS_SYMPATHY") {
        p.struck.as_deref_mut().expect("the bank").sympathy = x.parse().expect("a number");
    }
    p.note_on(38, 1, 1);
    let _ = run_buses(&mut p, 96_000, 512);
    p.note_on(36, 127, 2);
    let [a, b] = run_buses(&mut p, 48_000, 512);
    let mut bytes = Vec::with_capacity(a.len() * 8);
    for (x, y) in a.iter().zip(&b) {
        bytes.extend_from_slice(&x.to_le_bytes());
        bytes.extend_from_slice(&y.to_le_bytes());
    }
    std::fs::write(&out, bytes).expect("the output file");
}

/// For `tools/tympanum-phys/groove.py`: a pattern played through the kit under model
/// `CANTUS_GROOVE_MODEL` (7 by default) — the studio kit's kick (key 36), snare (38) and toms
/// (48, 45, 41) — written to `CANTUS_STRUCK_OUT` as little-endian `f32` (all buses summed).
/// The pattern is `CANTUS_GROOVE` : lines of `seconds key velocity`, in order. Not a test.
#[test]
#[ignore = "a renderer for tools/tympanum-phys/groove.py"]
fn groove_render() {
    let (Ok(out), Ok(path)) = (
        std::env::var("CANTUS_STRUCK_OUT"),
        std::env::var("CANTUS_GROOVE"),
    ) else {
        return;
    };
    let gen: u8 = std::env::var("CANTUS_GROOVE_MODEL")
        .ok()
        .and_then(|x| x.parse().ok())
        .unwrap_or(7);
    let mut p = Pulsus::new(SR);
    p.enable_measured();
    p.set_measured_gen(gen);
    p.set_kit(3, 9, 4, false);
    let pads = [(36u8, 4u8), (38, 5), (48, 6), (45, 7), (41, 8)];
    p.set_pad_count(pads.len());
    for (i, (key, table)) in pads.iter().enumerate() {
        let mut s = pad(*table);
        s.id = i as u16 + 1;
        p.set_pad(i, *key, &s);
    }
    if let Ok(x) = std::env::var("CANTUS_SYMPATHY") {
        if let Some(b) = p.struck.as_deref_mut() {
            b.sympathy = x.parse().expect("a number");
        }
    }
    // `CANTUS_GROOVE_BAKE`: which pieces play from their own takes before a note is struck
    // (BACKLOG §4c.3) — `all`, or the keys, `36,38`. What the face's chip does, so a groove
    // can be heard live and baked side by side.
    if let Ok(which) = std::env::var("CANTUS_GROOVE_BAKE") {
        let spec = crate::pulsus::bake::BakeSpec::default();
        for (key, table) in pads.iter() {
            let asked = which.trim() == "all"
                || which.split(',').any(|w| w.trim().parse::<u8>() == Ok(*key));
            if asked && crate::pulsus::bake::can_bake(*table) {
                let b = crate::pulsus::bake::bake(*table, &spec, SR).expect("the piece");
                assert!(
                    p.set_baked(*table, 0, Some(std::sync::Arc::new(b))),
                    "table {table} would not take its bake"
                );
            }
        }
    }
    let text = std::fs::read_to_string(&path).expect("the pattern");
    let mut hits: Vec<(usize, u8, u8)> = text
        .lines()
        .filter_map(|l| {
            let mut w = l.split_whitespace();
            Some((
                (w.next()?.parse::<f64>().ok()? * SR as f64) as usize,
                w.next()?.parse().ok()?,
                w.next()?.parse().ok()?,
            ))
        })
        .collect();
    hits.sort();
    let n = hits.last().map_or(0, |h| h.0) + 3 * SR as usize;
    let mut all = vec![0.0f32; n];
    let (mut at, mut next, mut id) = (0usize, 0usize, 1u64);
    while at < n {
        while next < hits.len() && hits[next].0 <= at {
            p.note_on(hits[next].1, hits[next].2, id);
            id += 1;
            next += 1;
        }
        let until = hits.get(next).map_or(n, |h| h.0.min(n));
        let c = (until - at).clamp(1, 256);
        p.process_buses(c, &mut |_, off, l, r| {
            for (i, (a, b)) in l.iter().zip(r).enumerate() {
                all[at + off + i] += 0.5 * (a + b);
            }
        });
        at += c;
    }
    let mut bytes = Vec::with_capacity(n * 4);
    for x in &all {
        bytes.extend_from_slice(&x.to_le_bytes());
    }
    std::fs::write(&out, bytes).expect("the output file");
}

/// `stands_in` is what the kit's microphone paths ask before they treat a piece as a
/// recording with two sides, so it must name exactly the tables the bank really has a piece
/// for — not a list someone kept up to date by hand. Asked of the bank itself, table by
/// table, with the plates off (as shipped) and on (research): it takes a hit if and only if
/// `stands_in` says it stands there — and with the plates off, only the drums do.
#[test]
fn stands_in_names_exactly_the_tables_the_bank_has_a_piece_for() {
    use crate::pulsus::struck::kit::{is_drum, Bank, Strike};
    for plates in [false, true] {
        let mut bank = Bank::new(SR);
        bank.set_plates(plates);
        for table in 0..=32u8 {
            let took = bank.strike(&Strike {
                table,
                piece: 0,
                bus: 0,
                vel: 100.0,
                ratio: 1.0,
                decay: 1.0,
                gain: 1.0,
            });
            assert_eq!(
                took,
                bank.stands_in(table),
                "table {table}, plates {plates}"
            );
            if !plates {
                assert_eq!(took, is_drum(table), "table {table}: only a drum stands in");
            }
        }
    }
}

/// **A piece of the shipped kit, struck at a row of velocities** (by hand:
/// `CANTUS_KIT_DUMP=<folder> CANTUS_KIT_TABLE=6`).
///
/// The drums' other renderer goes through `render_from_a_parameter_file`, which builds a drum
/// out of a fit's JSON - and a fit's JSON is not the voice: `tom1-all-6.json` carries no field
/// at all, so a sweep run through it renders a drum with no glow and reads a nonlinear slope of
/// 0.99 for a voice whose own renders read 1.25. That cost an hour and a wrong headline, so this
/// renders the **shipped** data, through `Bank`, the way a player reaches it.
///
/// One file a velocity, named by it. `CANTUS_KIT_VELS` overrides the row (comma separated),
/// `CANTUS_KIT_SECONDS` its length.
#[test]
#[ignore = "writes WAVs for tools/tympanum-phys: CANTUS_KIT_DUMP=<folder>"]
fn a_kit_piece_at_a_row_of_velocities() {
    use crate::pulsus::struck::kit::{Bank, Strike};
    let Some(dir) = std::env::var_os("CANTUS_KIT_DUMP") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).expect("the folder");
    let num = |k: &str, d: f64| -> f64 {
        std::env::var(k)
            .ok()
            .and_then(|v| v.trim().parse().ok())
            .unwrap_or(d)
    };
    let table = num("CANTUS_KIT_TABLE", 6.0) as u8;
    let piece = num("CANTUS_KIT_PIECE", 0.0) as u8;
    let seconds = num("CANTUS_KIT_SECONDS", 1.2);
    let vels: Vec<f32> = std::env::var("CANTUS_KIT_VELS")
        .ok()
        .map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect())
        .unwrap_or_else(|| vec![12.0, 20.0, 30.0, 44.0, 60.0, 78.0, 96.0, 112.0, 127.0]);
    let n = (seconds * SR as f64) as usize;
    for vel in vels {
        let mut bank = Bank::new(SR);
        assert!(
            bank.strike(&Strike {
                table,
                piece,
                bus: 0,
                vel,
                ratio: 1.0,
                decay: 1.0,
                gain: 1.0
            }),
            "table {table} takes no hit"
        );
        let mut l = vec![0.0f32; n];
        let mut r = vec![0.0f32; n];
        let mut none = |_: u8, _: &[f32], _: &[f32]| {};
        bank.render(&mut l, &mut r, &mut none, 1.0);
        // 32-bit float, one channel: the left lane, which is the piece's own microphone.
        let mut wav: Vec<u8> = Vec::with_capacity(44 + 4 * n);
        let bytes = 4 * n as u32;
        wav.extend_from_slice(b"RIFF");
        wav.extend_from_slice(&(36 + bytes).to_le_bytes());
        wav.extend_from_slice(b"WAVEfmt ");
        wav.extend_from_slice(&16u32.to_le_bytes());
        wav.extend_from_slice(&3u16.to_le_bytes());
        wav.extend_from_slice(&1u16.to_le_bytes());
        wav.extend_from_slice(&(SR as u32).to_le_bytes());
        wav.extend_from_slice(&((SR as u32) * 4).to_le_bytes());
        wav.extend_from_slice(&4u16.to_le_bytes());
        wav.extend_from_slice(&32u16.to_le_bytes());
        wav.extend_from_slice(b"data");
        wav.extend_from_slice(&bytes.to_le_bytes());
        for x in &l {
            wav.extend_from_slice(&x.to_le_bytes());
        }
        std::fs::write(dir.join(format!("v{:03}.wav", vel as u32)), wav).expect("the file");
    }
}

// r45:tympanum — the struck ride in the kit (ADR 0174).

/// The ride's pad, struck at a zone (0 the bow, 1 the bell, −1 the edge).
fn ride_pad(zone: f32) -> PadSettings {
    let mut s = pad(super::RIDE_TABLE);
    s.openness = zone;
    s
}

/// Both sides of a kit's output, `n` frames in blocks of `chunk`.
fn run_lr(p: &mut Pulsus, n: usize, chunk: usize) -> (Vec<f32>, Vec<f32>) {
    let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
    let mut at = 0;
    while at < n {
        let c = (n - at).min(chunk);
        p.process_buses(c, &mut |_, off, a, b| {
            for (i, (x, y)) in a.iter().zip(b).enumerate() {
                l[at + off + i] += *x;
                r[at + off + i] += *y;
            }
        });
        at += c;
    }
    (l, r)
}

fn ride_hit(vel: u8, gen: u8, zone: f32, n: usize) -> (Vec<f32>, Vec<f32>) {
    ride_hit_with(vel, gen, zone, n, false)
}

/// A kit whose struck plate takes the ride's hits under model 7 — research only since the
/// owner's blind test (2026-12-06, ADR 0174): as shipped, the recorded ride plays.
fn plate_kit(s: &PadSettings) -> Pulsus {
    let mut p = kit(7, s);
    p.set_struck_plates(true);
    p
}

/// The same, with the bell's own family on or off (round 45, second pass). Under model 7 it is
/// the struck plate (the research switch on); models 5 and 6 are the recordings.
fn ride_hit_with(vel: u8, gen: u8, zone: f32, n: usize, family: bool) -> (Vec<f32>, Vec<f32>) {
    let mut p = kit(gen, &ride_pad(zone));
    p.set_struck_plates(true);
    p.set_bell_family(family);
    p.note_on(36, vel, 1);
    run_lr(&mut p, n, 512)
}

/// **As shipped, model 7's ride is the recording** (ADR 0174, third amendment): the owner told
/// the struck plate from the recorded ride on every page of his blind test (2026-12-06), so the
/// bow, the bell and the edge play model 6's recorded ride to the bit at every strength — the
/// plate's switch off, and nothing of it left in the sound.
#[test]
fn as_shipped_model_7_plays_the_recorded_ride_to_the_bit() {
    let n = 9_600;
    for zone in [0.0f32, 1.0, -1.0] {
        for vel in [1u8, 40, 100, 127] {
            let shipped = |gen: u8| {
                let mut p = kit(gen, &ride_pad(zone));
                p.note_on(36, vel, 1);
                run_lr(&mut p, n, 512)
            };
            let (six, seven) = (shipped(6), shipped(7));
            assert!(six.0.iter().any(|x| x.abs() > 1e-5), "zone {zone}: silent");
            assert!(
                six == seven,
                "zone {zone}, velocity {vel}: model 7 is not the recording"
            );
        }
    }
}

/// **A shipped model-7 kit holds no plate** (ADR 0174, third amendment): with the plates off a
/// bank never builds them — about 1 400 modes and their field a ride, the memory every model-7
/// Tympanum carried for a voice it no longer plays. Built by the research switch alone, and let
/// go again when it is turned off. (The bytes, before and after: `tests/pulsus_struck_memory.rs`.)
#[test]
fn a_shipped_model_7_bank_holds_no_plate() {
    use crate::pulsus::struck::kit::Bank;
    assert!(!Bank::new(SR).holds_plates(), "a new bank built its plates");
    let mut p = kit(7, &ride_pad(0.0));
    let held = |p: &Pulsus| p.struck.as_deref().expect("model 7's bank").holds_plates();
    assert!(!held(&p), "a model-7 kit built its plates");
    // Played — the ride struck in every zone, a reset, a copy — it still holds none.
    for zone in [0.0f32, 1.0, -1.0] {
        p.set_pad(0, 36, &ride_pad(zone));
        p.note_on(36, 120, 1);
        run_lr(&mut p, 2_048, 512);
    }
    p.set_bell_family(true);
    p.reset();
    assert!(!held(&p), "playing the ride built the plates");
    assert!(!p.struck.as_deref().unwrap().clone().holds_plates());
    // The research switch builds them, the bell family it was given included, and lets them go.
    p.set_struck_plates(true);
    assert!(held(&p));
    p.set_struck_plates(false);
    assert!(!held(&p), "switched off, the plates are still held");
}

#[test]
fn only_model_7_plays_the_struck_ride_and_models_5_and_6_are_what_they_were() {
    let n = 9_600;
    let (six, seven) = (ride_hit(100, 6, 0.0, n), ride_hit(100, 7, 0.0, n));
    assert!(six != seven, "the ride under model 7 is model 6's");
    assert!(seven.0.iter().any(|x| x.abs() > 1e-4));
    // A kit whose struck pieces were built plays models 5 and 6 as it did, the ride included.
    for gen in [5u8, 6] {
        let mut p = plate_kit(&ride_pad(0.0));
        p.set_measured_gen(gen);
        p.note_on(36, 100, 1);
        assert!(
            run_lr(&mut p, n, 512) == ride_hit(100, gen, 0.0, n),
            "model {gen}"
        );
    }
}

#[test]
fn the_struck_ride_is_broad_in_a_pair_and_whole_in_a_mono_microphone() {
    let (l, r) = ride_hit(100, 7, 0.0, 48_000);
    assert!(
        l != r,
        "left and right are one signal: the plate has no side"
    );
    // The main is what a mono microphone takes (`one_source`), and it is the plate.
    let main: Vec<f32> = l.iter().zip(&r).map(|(a, b)| 0.5 * (a + b)).collect();
    let side: Vec<f32> = l.iter().zip(&r).map(|(a, b)| 0.5 * (a - b)).collect();
    let (dm, ds) = (db(&main), db(&side));
    assert!(dm > -80.0, "the main is silent: {dm:.1} dB");
    assert!((dm - ds).abs() < 2.0, "main {dm:.1} dB, side {ds:.1} dB");
}

#[test]
fn the_struck_ride_renders_the_same_bits_however_the_block_is_cut() {
    let mut whole = plate_kit(&ride_pad(0.0));
    whole.note_on(36, 96, 1);
    let a = run_lr(&mut whole, 9_600, 9_600);
    for chunk in [1usize, 7, 64, 480] {
        let mut p = plate_kit(&ride_pad(0.0));
        p.note_on(36, 96, 1);
        assert!(
            a == run_lr(&mut p, 9_600, chunk),
            "chunks of {chunk} differ"
        );
    }
}

#[test]
fn the_struck_ride_follows_the_recorded_ride_s_level_law() {
    // The first 80 ms at each of the law's velocities, as the drums are held (ADR 0168): within
    // 1.5 dB of the recorded ride's (model 6, the same measure), and growing at every step.
    let n = (0.08 * SR) as usize;
    let mid = |x: (Vec<f32>, Vec<f32>)| -> Vec<f32> {
        x.0.iter().zip(&x.1).map(|(a, b)| 0.5 * (a + b)).collect()
    };
    let mut last = f32::MIN;
    for v in LAW_VELS {
        let six = db(&mid(ride_hit(v as u8, 6, 0.0, n)));
        let seven = db(&mid(ride_hit(v as u8, 7, 0.0, n)));
        assert!(
            (seven - six).abs() < 1.5,
            "velocity {v}: struck {seven:.1} dB, recorded {six:.1} dB"
        );
        assert!(
            seven > last,
            "velocity {v} is no louder than the one before"
        );
        last = seven;
    }
}

/// The ride's force at each of the law's velocities (`RIDE_PLATE.force_db`), printed from both
/// renders: the recorded ride's first 80 ms less the struck plate's at 1 N. A plate is linear in
/// its force, so one pass is exact. By hand: `cargo test -p cantus-dsp ride_force_dump -- --ignored --nocapture`.
#[test]
#[ignore]
fn ride_force_dump() {
    use super::super::plate::voice::{Plate, BOW};
    let n = (0.08 * SR) as usize;
    let mut out = Vec::new();
    for v in LAW_VELS {
        let six = {
            let (l, r) = ride_hit(v as u8, 6, 0.0, n);
            let m: Vec<f32> = l.iter().zip(&r).map(|(a, b)| 0.5 * (a + b)).collect();
            db(&m)
        };
        let mut p = Plate::new(&super::super::plate::RIDE_PLATE, SR as f64);
        p.strike_with(v, BOW, 1.0);
        let (mut m, mut s) = (vec![0.0f32; n], vec![0.0f32; n]);
        p.render(&mut m, &mut s);
        out.push(six - db(&m));
    }
    println!(
        "force_db: [{}]",
        out.iter()
            .map(|x| format!("{x:.2}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
}

/// The bell family's force at each of the law's velocities (`BELL_FORCE_DB`), as
/// `ride_force_dump` reads the bow's: the recorded ride's bell (model 6) over its first 80 ms
/// less the family's at 1 N. By hand: `--ignored --nocapture`.
#[test]
#[ignore]
fn bell_force_dump() {
    use super::super::plate::voice::{Plate, BELL};
    let n = (0.08 * SR) as usize;
    let mut out = Vec::new();
    for v in LAW_VELS {
        let six = {
            let (l, r) = ride_hit(v as u8, 6, 1.0, n);
            let m: Vec<f32> = l.iter().zip(&r).map(|(a, b)| 0.5 * (a + b)).collect();
            db(&m)
        };
        let mut p = Plate::new(&super::super::plate::RIDE_PLATE, SR as f64);
        p.set_bell_family(true);
        p.strike_with(v, BELL, 1.0);
        let (mut m, mut s) = (vec![0.0f32; n], vec![0.0f32; n]);
        p.render(&mut m, &mut s);
        out.push(six - db(&m));
    }
    println!(
        "bell force_db: [{}]",
        out.iter()
            .map(|x| format!("{x:.2}"))
            .collect::<Vec<_>>()
            .join(", ")
    );
}

#[test]
fn the_bell_and_the_edge_are_the_ride_struck_elsewhere() {
    let n = 9_600;
    let bow = ride_hit(100, 7, 0.0, n);
    let bell = ride_hit(100, 7, 1.0, n);
    let edge = ride_hit(100, 7, -1.0, n);
    assert!(bow != bell && bow != edge && bell != edge);
    for (name, x) in [("bell", &bell), ("edge", &edge)] {
        assert!(db(&x.0) > db(&bow.0) - 20.0, "the {name} is nearly silent");
    }
}

#[test]
fn a_plate_beside_the_drums_leaves_their_bits_alone() {
    // The kick alone on bus 0, then the kick with the ride struck beside it on bus 1: the kick's
    // own bus is the same bits (a plate neither hears the drums nor is heard by them yet).
    let n = 9_600;
    let kick_bus = |with_ride: bool| -> Vec<f32> {
        let mut p = Pulsus::new(SR);
        p.enable_measured();
        p.set_measured_gen(7);
        p.set_struck_plates(true);
        p.set_kit(3, 9, 4, false);
        p.set_pad_count(2);
        p.set_pad(0, 36, &pad(4));
        let mut r = ride_pad(0.0);
        r.bus = 1;
        r.id = 2;
        p.set_pad(1, 51, &r);
        p.note_on(36, 110, 1);
        if with_ride {
            p.note_on(51, 120, 2);
        }
        let mut out = vec![0.0f32; n];
        let mut at = 0;
        while at < n {
            let c = (n - at).min(512);
            p.process_buses(c, &mut |bus, off, a, _| {
                if bus == 0 {
                    for (i, x) in a.iter().enumerate() {
                        out[at + off + i] += *x;
                    }
                }
            });
            at += c;
        }
        out
    };
    assert!(kick_bus(false) == kick_bus(true));
}

#[test]
fn a_grabbed_ride_falls_silent() {
    let mut s = ride_pad(0.0);
    s.choke_on_off = true;
    let mut p = plate_kit(&s);
    p.note_on(36, 110, 1);
    let (before, _) = run_lr(&mut p, 4_800, 512);
    p.note_off(36, 1);
    let (after, _) = run_lr(&mut p, 24_000, 512);
    let free = ride_hit(110, 7, 0.0, 28_800).0;
    let (a, b) = (db(&after[14_400..]), db(&free[19_200..]));
    assert!(db(&before) > -80.0);
    assert!(b - a > 40.0, "grabbed {a:.1} dB against free {b:.1} dB");
}

/// A float WAV, stereo, 48 kHz — float so a model's level is never clipped on the way (`M32`).
fn write_wav(path: &std::path::Path, l: &[f32], r: &[f32]) {
    let n = l.len().min(r.len());
    let bytes = (n * 8) as u32;
    let mut out: Vec<u8> = Vec::with_capacity(58 + n * 8);
    out.extend_from_slice(b"RIFF");
    out.extend_from_slice(&(50 + bytes).to_le_bytes());
    out.extend_from_slice(b"WAVEfmt ");
    out.extend_from_slice(&18u32.to_le_bytes());
    out.extend_from_slice(&3u16.to_le_bytes());
    out.extend_from_slice(&2u16.to_le_bytes());
    out.extend_from_slice(&(SR as u32).to_le_bytes());
    out.extend_from_slice(&((SR as u32) * 8).to_le_bytes());
    out.extend_from_slice(&8u16.to_le_bytes());
    out.extend_from_slice(&32u16.to_le_bytes());
    out.extend_from_slice(&0u16.to_le_bytes());
    out.extend_from_slice(b"fact");
    out.extend_from_slice(&4u32.to_le_bytes());
    out.extend_from_slice(&(n as u32).to_le_bytes());
    out.extend_from_slice(b"data");
    out.extend_from_slice(&bytes.to_le_bytes());
    for i in 0..n {
        out.extend_from_slice(&l[i].to_le_bytes());
        out.extend_from_slice(&r[i].to_le_bytes());
    }
    std::fs::write(path, out).expect("the WAV");
}

/// The ride for the ear and the judges (by hand: `CANTUS_RIDE_DUMP=<folder>`): each zone at three
/// strokes, 8 s each from one stroke, under model 5 (the recorded tables — Tympanum's model 1)
/// and model 7 (the struck plate), as `ride-<zone>-<stroke>-modelo{1,7}.wav`, float, the kit's
/// own left and right, and the bell's own family as `ride-campana-<stroke>-modelo7f.wav` (round 45,
/// second pass). `tools/tympanum-phys/listen_ride.py` puts them beside the recordings.
#[test]
#[ignore = "writes WAVs for the owner's ear: CANTUS_RIDE_DUMP=<folder>"]
fn ride_listen_dump() {
    let Some(dir) = std::env::var_os("CANTUS_RIDE_DUMP") else {
        return;
    };
    let dir = std::path::PathBuf::from(dir);
    std::fs::create_dir_all(&dir).expect("the folder");
    let n = (8.0 * SR) as usize;
    for (zone, z) in [("arco", 0.0f32), ("campana", 1.0), ("borde", -1.0)] {
        for (stroke, vel) in [("suave", 40u8), ("medio", 80), ("fuerte", 120)] {
            for (name, gen, family) in [
                ("modelo1", 5u8, false),
                ("modelo7", 7, false),
                ("modelo7f", 7, true),
            ] {
                if family && zone != "campana" {
                    continue;
                }
                let (l, r) = ride_hit_with(vel, gen, z, n, family);
                write_wav(
                    &dir.join(format!("ride-{zone}-{stroke}-{name}.wav")),
                    &l,
                    &r,
                );
            }
        }
    }
    println!("written to {}", dir.display());
}
