//! The blade's data held to the unit's: what is red is input minus output, the five seconds
//! fall in the same columns at any frame rate and through the count's wrap, and at rest
//! nothing old is left.

use super::*;

const WRAP: f64 = 16_777_216.0;

/// The strip after `secs` of a unit at `sr` that cut 6 dB from 2 s on for its 50 ms hold,
/// drawn `fps` times a second, its count standing at `start` when the editor opened.
fn drawn(fps: f64, sr: f32, start: f64, secs: f64) -> Strip {
    let mut strip = Strip::default();
    for i in 0..=(secs * fps).round() as usize {
        let t = i as f64 / fps;
        let count = (start + (t * f64::from(sr)).round()).rem_euclid(WRAP);
        let cut = if (2.0..2.05).contains(&t) { 6.0 } else { 0.0 };
        strip.push(count as f32, cut, sr);
    }
    strip
}

fn lit(strip: &Strip) -> Vec<usize> {
    let lit = strip.iter().enumerate().filter(|(_, v)| *v > 0.0);
    lit.map(|(i, _)| i).collect()
}

#[test]
fn the_strip_fills_in_the_same_columns_at_any_frame_rate_and_through_the_wrap() {
    // At 4 s, what was cut at 2.0 … 2.05 s is 2 s old: 132 columns from the right end.
    let place = Strip::N - 1 - 132;
    for sr in [44_100.0f32, 48_000.0, 96_000.0] {
        for fps in [20.0, 25.0, 60.0, 144.0] {
            // From a round count, and with the wrap a second, two and three after the start.
            let before = |s: f64| WRAP - s * f64::from(sr);
            for start in [0.0, 512.0, before(1.0), before(2.02), before(3.0)] {
                let strip = drawn(fps, sr, start, 4.0);
                let lit = lit(&strip);
                let what = format!("{fps} fps, {sr} Hz, from {start}: {lit:?}");
                let (Some(a), Some(z)) = (lit.first(), lit.last()) else {
                    panic!("the cut is lost: {what}");
                };
                // A slow screen's columns are as wide as its frames, and no wider.
                let frame = (Strip::PER_S / fps).ceil() as usize;
                assert!(*a + frame >= place && *a <= place + frame, "{what}");
                assert!(*z >= place && *z <= place + 4 + frame, "{what}");
                assert_eq!(lit.len(), z - a + 1, "one cut, not several: {what}");
                assert_eq!(strip.max(), 6.0);
                assert_eq!(strip.range(), 6.0);
            }
        }
    }
    // Five seconds on it has left the strip.
    assert_eq!(drawn(60.0, 48_000.0, 0.0, 7.2).max(), 0.0);
}

#[test]
fn what_no_frame_read_is_not_invented() {
    let mut strip = Strip::default();
    strip.push(0.0, 3.0, 48_000.0);
    // Two seconds with the editor closed, then a cut read once.
    strip.push(96_000.0, 9.0, 48_000.0);
    let cols: Vec<f32> = strip.iter().collect();
    let n = Strip::N;
    assert!(cols[n - 4..].iter().all(|v| *v == 9.0));
    assert!(cols[n - 132..n - 4].iter().all(|v| *v == 0.0));
    assert_eq!(cols[n - 1 - 132], 3.0, "the old reading keeps its time");
    assert_eq!(strip.range(), 12.0);
    // The same count again is the same reading.
    strip.push(96_000.0, 24.0, 48_000.0);
    assert_eq!(strip.max(), 9.0);
}

/// The analyser's pairs of `x` driven by 2 into a hard ceiling at 0.5, played at half level
/// `late` samples later; with `delta` what the unit plays then is what it took off.
fn pairs(x: impl Fn(usize) -> f32, late: usize, delta: bool) -> VecDeque<(f32, f32)> {
    let n = WAVE * PER + late;
    let out = |i: usize| {
        let driven = x(i) * 2.0;
        let cut = driven.clamp(-0.5, 0.5);
        (if delta { cut - driven } else { cut }) * 0.5
    };
    let y = |i: usize| if i < late { 0.0 } else { out(i - late) };
    (0..n).map(|i| (x(i), y(i))).collect()
}

#[test]
fn what_is_red_is_input_minus_output() {
    let x = |i: usize| 0.4 * cantus_dsp::math::sin(i as f32 * 0.01) + 0.1;
    let mut wave = Wave::default();
    wave.fill(&pairs(x, 91, false), 91, 2.0, 0.5, false);
    let mut most = 0.0f32;
    for (c, p) in wave.points().iter().enumerate() {
        let seen = (c * PER..(c + 1) * PER).map(|i| x(i) * 2.0);
        let hi = seen.clone().fold(f32::MIN, f32::max);
        let lo = seen.fold(f32::MAX, f32::min);
        assert!((p.in_hi - hi).abs() < 1e-6 && (p.in_lo - lo).abs() < 1e-6);
        let (up, down) = p.taken();
        assert!((up - (hi - 0.5).max(0.0)).abs() < 1e-6, "{c}: {p:?}");
        assert!((down - (-0.5 - lo).max(0.0)).abs() < 1e-6, "{c}: {p:?}");
        most = most.max(up);
    }
    assert!((most - 0.5).abs() < 1e-3, "the tops are cut: {most}");
    // Hearing the difference the picture is the same (ADR 0195).
    let mut heard = Wave::default();
    heard.fill(&pairs(x, 91, true), 91, 2.0, 0.5, true);
    for (a, b) in wave.points().iter().zip(heard.points()) {
        assert!((a.out_hi - b.out_hi).abs() < 1e-6 && (a.out_lo - b.out_lo).abs() < 1e-6);
    }
}

#[test]
fn a_wave_on_one_side_is_drawn_there() {
    let mut wave = Wave::default();
    wave.fill(
        &pairs(|i| 0.1 + 0.05 * (i % 2) as f32, 0, false),
        0,
        2.0,
        0.5,
        false,
    );
    for p in wave.points() {
        for v in [p.in_hi, p.in_lo, p.out_hi, p.out_lo] {
            assert!(scope::y_of(v) < scope::MID, "{p:?} on or under the middle");
        }
        assert!(p.in_lo > 0.19 && p.in_hi > p.in_lo);
        assert_eq!(p.taken(), (0.0, 0.0));
    }
    // Fewer pairs than the scope holds: what is missing is silence, at the left.
    let short: VecDeque<_> = std::iter::repeat_n((0.2f32, 0.2f32), 10 * PER + 7).collect();
    wave.fill(&short, 0, 1.0, 1.0, false);
    let filled = wave.points().iter().filter(|p| p.in_hi > 0.0).count();
    assert_eq!(filled, 10);
    assert!(wave.points()[WAVE - 10..].iter().all(|p| p.in_hi > 0.0));
}

#[test]
fn the_wave_says_its_own_time_at_any_rate() {
    // The plot holds 16 384 samples: a third of a second at 48 kHz, 85 ms at 192.
    for (sr, every, n) in [
        (44_100.0, 2, 3),
        (48_000.0, 2, 3),
        (96_000.0, 1, 3),
        (192_000.0, 1, 1),
    ] {
        let div = scope::division(sr);
        assert_eq!(scope::timed(div), (every, n), "{sr} Hz");
        let points = (every * n) as f32 * 0.05 * sr / PER as f32;
        assert!(points <= (WAVE - 1) as f32, "{sr} Hz: a time off the plot");
    }
}

#[test]
fn the_curve_drawn_is_the_units() {
    let ts = TonsorSettings {
        ceiling_db: -3.0,
        knee_db: 4.0,
        ..TonsorSettings::default()
    };
    let plain = TonsorSettings {
        drive_db: 0.0,
        out_db: 0.0,
        match_gain: false,
        ..ts
    };
    for i in 0..=60 {
        let db = -24.0 + 0.5 * i as f32;
        let (seen, unit) = (scope::bent(&ts, db), super::super::transfer(&plain, db));
        assert!((seen - unit).abs() < 1e-4, "{db}: {seen} for {unit}");
        assert!(seen <= -3.0 + 1e-3);
    }
}

#[test]
fn at_rest_nothing_old_is_left() {
    let rates = Rates::default();
    let mut tel_now = [0.0f32; 64];
    tel_now[tel::SAMPLE_RATE] = 48_000.0;
    tel_now[tel::SAMPLES] = 4_800.0;
    tel_now[tel::REDUCTION] = 2.0;
    tel_now[tel::GUARD] = 3.5;
    tel_now[tel::IN_PEAK] = 4.0;
    tel_now[tel::OUT_PEAK] = -0.5;
    let playing = || {
        let mut b = Blade::default();
        b.hear(&tel_now, &rates, 48_000.0, false, 1.0);
        let pairs = pairs(|i| (i % 2) as f32 * 0.5, 0, false);
        b.wave.fill(&pairs, 0, 2.0, 0.5, false);
        assert!(b.now.live && b.live());
        // The number, the meter and the strip's last column are the same cut.
        assert_eq!(b.now.cut, 3.5);
        assert_eq!(b.strip.iter().last(), Some(3.5));
        b
    };
    let rested = |b: &Blade, why: &str| {
        assert_eq!(b.now, Now::default(), "{why}");
        assert_eq!(b.strip.max(), 0.0, "{why}");
        assert_eq!(b.wave.peak(), 0.0, "{why}");
        assert!(!b.live(), "{why}: no frame asked for");
    };
    let mut b = playing();
    b.hear(&tel_now, &rates, 48_000.0, true, 1.02);
    rested(&b, "bypassed");
    let mut b = playing();
    for i in 1..=30 {
        b.hear(&tel_now, &rates, 48_000.0, false, 1.0 + f64::from(i) / 60.0);
    }
    rested(&b, "stopped");
    // And it wakes with the next block.
    tel_now[tel::SAMPLES] += 512.0;
    b.hear(&tel_now, &rates, 48_000.0, false, 2.0);
    assert!(b.now.live && b.live());
    let mut b = Blade::default();
    b.hear(&[0.0; 64], &rates, 48_000.0, false, 1.0);
    rested(&b, "never played");
}
