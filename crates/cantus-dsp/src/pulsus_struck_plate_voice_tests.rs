//! The plate voice (round 45, ADR 0174): what the kit relies on, each measured on a render.

use super::*;
use crate::pulsus::struck::plate::RIDE_PLATE;

const SR: f64 = 48_000.0;

fn ride() -> Plate {
    Plate::new(&RIDE_PLATE, SR)
}

/// `n` frames of both lanes in blocks of `block`, with strokes `(frame, vel, zone)`.
fn play(
    p: &mut Plate,
    strokes: &[(usize, f32, usize)],
    n: usize,
    block: usize,
) -> (Vec<f32>, Vec<f32>) {
    let (mut m, mut s) = (vec![0.0f32; n], vec![0.0f32; n]);
    let mut at = 0;
    let mut e = 0;
    while at < n {
        while e < strokes.len() && strokes[e].0 <= at {
            p.strike(strokes[e].1, strokes[e].2);
            e += 1;
        }
        let next = strokes.get(e).map_or(n, |x| x.0.min(n));
        let end = (at + block).min(next.max(at + 1)).min(n);
        p.render(&mut m[at..end], &mut s[at..end]);
        at = end;
    }
    (m, s)
}

fn db(x: &[f32]) -> f64 {
    let e = x.iter().map(|v| (*v as f64) * (*v as f64)).sum::<f64>() / x.len().max(1) as f64;
    10.0 * math::log10(e.max(1e-30))
}

/// The energy of `x` between `lo` and `hi` Hz, dB: a Blackman-Harris-windowed DFT on a grid, a
/// test's own, slow and sure, and pinned below on the case it is asked about.
///
/// **The window is the measurement** (`M3`). The first version had none, and a rectangular window's
/// −13 dB sidelobes fill a band cut 12 dB from the leak of its neighbour: the edge's 315 Hz third
/// octave sits beside the ride's loudest line (344 Hz), so the render read 4.7 dB from a table it
/// followed. Its pin had used sinusoids on exact bins, which cannot leak, so it never saw it.
fn band_db(x: &[f32], lo: f64, hi: f64) -> f64 {
    let n = x.len();
    let tw = std::f64::consts::TAU / (n as f64 - 1.0);
    let win: Vec<f64> = (0..n)
        .map(|i| {
            let p = tw * i as f64;
            0.35875 - 0.48829 * math::cos(p) + 0.14128 * math::cos(2.0 * p)
                - 0.01168 * math::cos(3.0 * p)
        })
        .collect();
    let mut e = 0.0f64;
    let k0 = (lo * n as f64 / SR).ceil() as usize;
    let k1 = ((hi * n as f64 / SR).floor() as usize).min(n / 2);
    for k in k0..=k1 {
        let w = std::f64::consts::TAU * k as f64 / n as f64;
        let (mut re, mut im) = (0.0f64, 0.0f64);
        for (i, v) in x.iter().enumerate() {
            let (s, c) = math::sin_cos(w * i as f64);
            re += *v as f64 * win[i] * c;
            im += *v as f64 * win[i] * s;
        }
        e += re * re + im * im;
    }
    10.0 * math::log10(e.max(1e-30))
}

#[test]
fn the_band_estimator_is_pinned_before_it_is_believed() {
    // `M1`, on the case it is asked about: two sinusoids off the bins, 20 dB apart, each read in
    // its own band...
    let n = 3_840;
    let tone = |hz: f64, a: f64| -> Vec<f64> {
        (0..n)
            .map(|i| a * math::sin(std::f64::consts::TAU * hz * i as f64 / SR))
            .collect()
    };
    let mix = |parts: &[Vec<f64>]| -> Vec<f32> {
        (0..n)
            .map(|i| parts.iter().map(|p| p[i]).sum::<f64>() as f32)
            .collect()
    };
    let x = mix(&[tone(1_003.7, 1.0), tone(6_011.3, 0.1)]);
    let (a, b) = (band_db(&x, 800.0, 1_200.0), band_db(&x, 5_000.0, 7_000.0));
    assert!((a - b - 20.0).abs() < 0.3, "{a:.2} against {b:.2}");
    // ...and a third octave beside a loud line, empty itself, reads far under a band cut only
    // 12 dB: the 315 Hz band (281-354 Hz) against a line at 404.6 Hz, one of the ride's own.
    let lonely = mix(&[tone(404.6, 1.0)]);
    let (lo, hi) = (315.0 / math::exp2(1.0 / 6.0), 315.0 * math::exp2(1.0 / 6.0));
    let leak = band_db(&lonely, lo, hi) - band_db(&lonely, 380.0, 430.0);
    assert!(
        leak < -30.0,
        "the 404.6 Hz line leaks {leak:.1} dB into the 315 Hz band"
    );
}

#[test]
fn a_plate_never_struck_is_silent_and_renders_nothing() {
    let mut p = ride();
    let (mut m, mut s) = (vec![1.0f32; 480], vec![1.0f32; 480]);
    assert!(!p.render(&mut m, &mut s));
    assert!(!p.active());
}

#[test]
fn the_same_bits_however_the_block_is_cut() {
    let strokes = [
        (0, 90.0, BOW),
        (7_000, 60.0, BELL),
        (13_001, 127.0, EDGE),
        (20_000, 30.0, BOW),
    ];
    let n = 30_000;
    let a = play(&mut ride(), &strokes, n, n);
    assert!(a.0.iter().any(|v| v.abs() > 1e-4));
    for block in [1usize, 7, 64, 480] {
        assert!(
            play(&mut ride(), &strokes, n, block) == a,
            "blocks of {block} differ"
        );
    }
}

#[test]
fn the_side_lane_is_as_loud_as_the_main_and_not_the_same_signal() {
    let (m, s) = play(&mut ride(), &[(0, 100.0, BOW)], 96_000, 480);
    let (dm, ds) = (db(&m), db(&s));
    assert!((dm - ds).abs() < 1.5, "main {dm:.1} dB, side {ds:.1} dB");
    // Correlation well under 1: a pair hears a plate as broad, not as one point twice.
    let (mut xy, mut xx, mut yy) = (0.0f64, 0.0f64, 0.0f64);
    for (a, b) in m.iter().zip(&s) {
        xy += *a as f64 * *b as f64;
        xx += *a as f64 * *a as f64;
        yy += *b as f64 * *b as f64;
    }
    let r = xy / (xx * yy).sqrt();
    assert!(r.abs() < 0.5, "main and side correlate {r:.2}");
}

#[test]
fn a_harder_stroke_is_louder_and_brighter() {
    // The level law and the contact: the share over 5 kHz against 300 Hz-1 kHz in the first
    // 100 ms, at three velocities, rises with the stroke.
    let n = 4_800;
    let mut last = (f64::MIN, f64::MIN);
    for vel in [30.0f32, 80.0, 127.0] {
        let (m, _) = play(&mut ride(), &[(0, vel, BOW)], n, 480);
        let tilt = band_db(&m, 5_000.0, 16_000.0) - band_db(&m, 300.0, 1_000.0);
        let level = db(&m);
        eprintln!("velocity {vel}: level {level:.1} dB, tilt {tilt:.2} dB");
        assert!(level > last.0 + 3.0, "velocity {vel} is not louder");
        assert!(tilt > last.1, "velocity {vel} is not brighter");
        last = (level, tilt);
    }
}

#[test]
fn the_contact_is_the_reference_one_at_the_reference_velocity() {
    // So the measured weights are heard as measured where they were measured (`M19`).
    assert_eq!(Plate::contact_s(VEL_REF), T_REF);
    assert!(Plate::contact_s(127.0) < T_REF && Plate::contact_s(1.0) > T_REF);
    // Hertz: the speed spans x19.7, the contact x19.7^(1/5) = 1.82.
    let span = Plate::contact_s(1.0) / Plate::contact_s(127.0);
    assert!((span - math::powf(SPEED_SPAN, 0.2)).abs() < 1e-9, "{span}");
}

#[test]
fn a_hand_on_the_rim_stops_it_and_the_next_stroke_lifts_the_hand() {
    let n = 48_000;
    let (free, _) = play(&mut ride(), &[(0, 100.0, BOW)], n, 480);
    let mut p = ride();
    p.strike(100.0, BOW);
    let (mut m, mut s) = (vec![0.0f32; n], vec![0.0f32; n]);
    p.render(&mut m[..4_800], &mut s[..4_800]);
    p.choke();
    p.render(&mut m[4_800..], &mut s[4_800..]);
    let late = 14_400..24_000;
    let (a, b) = (db(&free[late.clone()]), db(&m[late]));
    assert!(
        a - b > 40.0,
        "a held plate {:.1} dB under a free one",
        a - b
    );
    // ...and struck again it rings as a free plate does.
    p.reset();
    let (again, _) = play(&mut p, &[(0, 100.0, BOW)], n, 480);
    let w = 24_000..48_000;
    assert!((db(&again[w.clone()]) - db(&free[w])).abs() < 0.5);
}

#[test]
fn a_zone_is_another_drive_of_the_same_plate() {
    let n = 9_600;
    let (bow, _) = play(&mut ride(), &[(0, 100.0, BOW)], n, 480);
    let (bell, _) = play(&mut ride(), &[(0, 100.0, BELL)], n, 480);
    let (edge, _) = play(&mut ride(), &[(0, 100.0, EDGE)], n, 480);
    assert!(bow != bell && bow != edge && bell != edge);
    // The zones' measured differences arrive in the render: over 20-100 ms, band by band where
    // the table has a value, the median error against the table. Its **null** (`M7`) is the same
    // plate struck with a zone that has no measured difference at all, only the strike point's
    // own redraw: what the scatter alone does to a band where a few modes rule it. A zone whose
    // table did not arrive would read the table's own size (6-13 dB at the edge's low bands).
    let mut null_def = RIDE_PLATE;
    null_def.zones[BELL] = ZoneShape {
        drive_db: &[],
        scatter_db: RIDE_PLATE.zones[BELL].scatter_db,
    };
    let (null, _) = play(&mut Plate::new(&null_def, SR), &[(0, 100.0, BELL)], n, 480);
    let w = 960..4_800;
    let median_err = |x: &[f32], table: &[(f64, f32)], zero: bool| -> f64 {
        let mut errs: Vec<f64> = table
            .iter()
            .filter(|(hz, _)| *hz >= 300.0 && *hz <= 8_000.0)
            .map(|&(hz, want)| {
                let (lo, hi) = (hz / math::exp2(1.0 / 6.0), hz * math::exp2(1.0 / 6.0));
                let got = band_db(&x[w.clone()], lo, hi) - band_db(&bow[w.clone()], lo, hi);
                (got - if zero { 0.0 } else { want as f64 }).abs()
            })
            .collect();
        errs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        errs[errs.len() / 2]
    };
    for (name, x, table) in [
        ("bell", &bell, super::super::zones_data::BELL),
        ("edge", &edge, super::super::zones_data::EDGE),
    ] {
        let (med, scatter, missing) = (
            median_err(x, table, false),
            median_err(&null, table, true),
            median_err(&bow, table, false),
        );
        eprintln!(
            "{name}: median |error| {med:.2} dB; the redraw alone {scatter:.2}; the table not \
             applied at all {missing:.2}"
        );
        assert!(
            med < scatter + 1.5,
            "{name}: {med:.1} dB from its table, where the redraw alone is {scatter:.1}"
        );
        // Where the table is larger than the scatter (the edge: 6-13 dB under 800 Hz), the render
        // must be nearer it than the bow is; the bell's table is mostly inside the scatter.
        if missing > scatter + 1.5 {
            assert!(
                missing > med,
                "{name}: the render is no nearer its table than the bow is"
            );
        }
    }
}

#[test]
fn a_plate_comes_to_rest_and_rests_as_new() {
    let mut p = ride();
    p.strike(127.0, BOW);
    let (mut m, mut s) = (vec![0.0f32; 4_800], vec![0.0f32; 4_800]);
    let mut secs = 0.0;
    while p.active() && secs < 90.0 {
        p.render(&mut m, &mut s);
        secs += 0.1;
    }
    eprintln!("the hardest stroke rests after {secs:.1} s");
    assert!(!p.active(), "still sounding after 90 s");
    assert!(secs > 8.0, "a ride stopped after {secs:.1} s");
    // Come to rest by itself it is the same plate (its modes go on wandering from where they
    // were, as a drum's strokes go on being counted); reset — a seek, a render's start — it is
    // a new plate, so a song renders the same bits from wherever it starts.
    p.reset();
    let (a, _) = play(&mut p, &[(0, 90.0, BOW)], 9_600, 480);
    let (b, _) = play(&mut ride(), &[(0, 90.0, BOW)], 9_600, 480);
    assert!(a == b);
}
