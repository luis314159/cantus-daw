//! What the plate's mode set must be — written before the voice that plays it, because every
//! one of these is a number somebody measured and the set is the only place they meet.
//!
//! Each test names the measurement it holds. Where a number is **assumed** rather than
//! measured (the split's ceiling above about 2.5 kHz), the test says so and holds the shape
//! instead of a value.

use super::*;

/// The same plate with **no measured lines**, so the lattice's own statistics can be measured
/// on the lattice. The real `RIDE` anchors 90 lines onto it, and an anchored mode is measured
/// rather than generated — it leaves its pair with one member and its split is whatever the
/// recording said. Tests about what the *generator* makes use this; tests about the anchoring's
/// bookkeeping use `RIDE`.
fn bare() -> Spec {
    Spec {
        lines: &[],
        ..RIDE.clone()
    }
}

/// What the design derives for this ride from its two measured numbers (DESIGN.md §1.3's own
/// table): h̄ 1.223 mm, D 17.1 N·m, 87.5 modes a kilohertz, Z 107.5 N·s/m, f_c 14.7 kHz.
#[test]
fn the_geometry_is_what_the_two_measured_numbers_give() {
    let g = RIDE.geometry();
    let near = |got: f64, want: f64, tol: f64, what: &str| {
        assert!(
            (got - want).abs() <= tol,
            "{what}: {got} against the design's {want}"
        );
    };
    assert_eq!(RIDE.key, "ride", "the plate the design's table names");
    near(g.a, 0.254, 1.0e-9, "the radius of a 20-inch plate");
    // A cymbal is not flat: its surface is 4 % over the disc's, and the thickness that
    // carries the modal density is 0.94 of the one the mass gives.
    near(
        g.s,
        1.04 * std::f64::consts::PI * 0.254 * 0.254,
        1.0e-9,
        "the surface, m2",
    );
    near(
        g.h_harm / g.h,
        0.94,
        1.0e-12,
        "the thickness that carries the density",
    );
    near(
        g.h * 1000.0,
        1.223,
        0.002,
        "the thickness the mass implies, mm",
    );
    near(g.d, 17.1, 0.1, "the bending stiffness, N m");
    near(g.per_hz * 1000.0, 87.5, 0.5, "the modes a kilohertz");
    near(g.z, 107.5, 1.0, "the wave impedance, N s/m");
    near(g.fc / 1000.0, 14.7, 0.1, "the coincidence frequency, kHz");
}

/// The decay, held against the measurements that **disagreed with the law**, and against the
/// law where it still rules.
///
/// Round 43 shipped a single band-fitted law, `1/T60 = 0.0671 + 2.342e-7 f^1.54`, and it rings
/// 251 Hz for **14.6 s where that mode dies in 3.6**. Three measurements said so and two were
/// explained away before the third was believed:
///
/// 1. `tail.py` read **6.3 s at 180 Hz** against the law's 14.5, and the earlier version of this
///    very test wrote that off as the stand and the bleed;
/// 2. the study's **per-line T60s** were refused on their aggregate spread, 4.4 to 45.6 s, which
///    looks like noise — but read *per line* they are steady across fourteen takes and three
///    microphones (251 Hz: 3.6 s from 18 rows; 295: 3.95 from 19; 344: 5.6 from 20) and every
///    wild value belongs to one near-floor line at 96.53 Hz, whose envelope never falls far
///    enough to fit. Judging a population when the question is about each line is how that was
///    missed;
/// 3. the owner's ear: "se escucha muy grave".
///
/// So the decay is now the **measured per-mode curve** where it reaches, and the band law only
/// above it. The two are not rivals: a band's envelope on a real plate is fed by its neighbours,
/// which is DESIGN §1.5's own prediction — "on a linear bank band-T30 equals per-mode T60; on a
/// real plate it does not" — so `tail.py`'s band figures and the per-line figures are both right
/// about different things, and 710 Hz is where they happen to agree.
#[test]
fn the_decay_is_what_the_modes_measured_not_what_the_bands_did() {
    let t = |hz: f64| RIDE.t60(hz);
    // The curve, read back at its own points.
    for &(hz, want) in RIDE.decay {
        assert!(
            (t(hz) - want as f64).abs() < 0.02,
            "the curve reads {:.2} s at {hz} Hz where it says {want}",
            t(hz)
        );
    }
    // **The finding**: four times shorter than the law where this ride is loudest.
    let (a, b, c) = RIDE.loss;
    let law = |hz: f64| 1.0 / (a + b * crate::math::powf(hz, c));
    assert!(
        law(251.0) / t(251.0) > 2.5,
        "the law gives {:.1} s at 251 Hz and the curve {:.1}: the correction is not in",
        law(251.0),
        t(251.0)
    );
    // And the shape the measurement really has: short at the bottom, a maximum near 850 Hz,
    // falling above it. The old test asserted "nearly flat below a kilohertz", which was the
    // band law's shape and not the plate's.
    assert!(
        t(850.0) / t(212.0) > 2.0,
        "850 Hz rings {:.1} s and 212 Hz {:.1}: the low end should be the short one",
        t(850.0),
        t(212.0)
    );
    // `tail.py`'s two band readings, now that the curve carries the low end: 6.3 s at 180 Hz
    // and 13.93 at 710. Both land on the curve, and the first is the one the law could not.
    assert!(
        (t(180.0) / 6.3 - 1.0).abs() < 0.3,
        "the curve gives {:.1} s at 180 Hz where tail.py measured 6.3",
        t(180.0)
    );
    assert!(
        (t(710.0) / 13.93 - 1.0).abs() < 0.15,
        "the curve gives {:.1} s at 710 Hz where tail.py measured 13.93",
        t(710.0)
    );
    // The top octave is taken as measured, never extrapolated by the law — which over-predicts
    // 16 kHz by 1.3-2.2x, and a sizzle ringing twice too long is the most audible error a ride
    // can have.
    assert!((t(11_200.0) - 0.98).abs() < 1.0e-9);
    assert!(t(16_000.0) <= 0.98 + 1.0e-9, "nothing above rings longer");
    assert!(
        t(850.0) / t(11_200.0) > 10.0,
        "850 Hz rings {:.1} s and 11.2 kHz {:.2} s, a factor of {:.1}",
        t(850.0),
        t(11_200.0),
        t(850.0) / t(11_200.0)
    );
    // Monotone from a kilohertz and a half up: every step shorter than the one below it.
    let mut prev = t(1700.0);
    for hz in [2400.0, 3400.0, 5600.0, 11_200.0] {
        let now = t(hz);
        assert!(
            now < prev,
            "{hz} Hz rings {now:.2} s against {prev:.2} s below it"
        );
        prev = now;
    }
    // The hand-over to the law has a step, and it is named rather than smoothed: the curve's
    // last point against the law at the same frequency.
    let last = RIDE.decay.last().expect("a curve").0;
    println!(
        "the curve hands over at {last:.0} Hz: {:.2} s against the law's {:.2} ({:+.0} %)",
        t(last),
        law(last),
        100.0 * (t(last) / law(last) - 1.0)
    );
}

/// The lattice: **never a Poisson draw**. The measured gap distributions have sd/mean well
/// under 1 and zero gaps under 0.5 Hz in 40 of 40 band cells, where a Poisson draw at this
/// density would put a third of the modes within a hertz of a neighbour.
#[test]
fn the_lattice_is_jittered_and_never_poisson() {
    let spec = bare();
    let modes = ladder(&spec, 16_000.0);
    assert!(modes.len() > 1000, "{} modes", modes.len());
    // Ascending, and nothing closer than the measured floor — **between different modes**. The
    // two members of one split pair are the exception and the only one: they are a degenerate
    // mode pulled apart by 0.86 Hz, and the envelope data has pairs at 0.42 Hz, under the floor.
    // Level repulsion is between modes free to avoid each other, and the 0.5 Hz floor comes from
    // an analysis that cannot resolve a sub-hertz pair at all.
    let mut worst = f64::INFINITY;
    let mut tightest_pair = f64::INFINITY;
    for w in modes.windows(2) {
        let gap = (w[1].hz - w[0].hz) as f64;
        assert!(gap >= 0.0, "the set is not sorted");
        if w[0].pair != u32::MAX && w[0].pair == w[1].pair {
            tightest_pair = tightest_pair.min(gap);
            continue;
        }
        worst = worst.min(gap);
    }
    assert!(
        tightest_pair < RIDE.min_gap_hz,
        "no pair is tighter than the repulsion floor ({tightest_pair:.3} Hz), so this test          cannot tell whether the floor is being applied to pairs"
    );
    assert!(
        worst >= RIDE.min_gap_hz - 1.0e-4,
        "two modes {worst:.3} Hz apart, under the measured floor of {}",
        RIDE.min_gap_hz
    );
    // The pairs' own centres are a lattice: their gaps scatter, but nothing like a Poisson
    // draw (whose sd/mean is 1). A jitter uniform on +-0.4 of the step makes the gap between
    // two centres `step + j1 - j2`, whose sd is sqrt(2) * 0.8 * step / sqrt(12) = 0.33 step,
    // so that is what this holds — the value, not just a ceiling.
    //
    // The centres are gathered **by their pair number** and never by which modes sit next to
    // each other: level repulsion can push a third mode between a pair's two members, and
    // reading the pairs off adjacency missed those and read sd/mean 0.51 for a lattice that
    // is really 0.33.
    let mut by_pair: std::collections::BTreeMap<u32, Vec<f64>> = std::collections::BTreeMap::new();
    for m in modes.iter().filter(|m| m.pair != u32::MAX) {
        by_pair.entry(m.pair).or_default().push(m.hz as f64);
    }
    assert!(
        by_pair.values().all(|v| v.len() <= 2),
        "a pair with more than two modes"
    );
    let mut centres: Vec<f64> = by_pair
        .values()
        .filter(|v| v.len() == 2)
        .map(|v| 0.5 * (v[0] + v[1]))
        .collect();
    centres.sort_by(|a, b| a.partial_cmp(b).unwrap());
    assert!(centres.len() > 500, "{} pairs", centres.len());
    let gaps: Vec<f64> = centres.windows(2).map(|w| w[1] - w[0]).collect();
    let mean = gaps.iter().sum::<f64>() / gaps.len() as f64;
    let sd = (gaps.iter().map(|g| (g - mean) * (g - mean)).sum::<f64>() / gaps.len() as f64).sqrt();
    let want_sd = (2.0f64).sqrt() * 2.0 * RIDE.jitter / (12.0f64).sqrt();
    assert!(
        (sd / mean - want_sd).abs() < 0.05,
        "the pairs' gaps scatter sd/mean {:.2} where a jitter of +-{:.0} % of the step gives          {want_sd:.2} (1.0 would be a Poisson draw)",
        sd / mean,
        100.0 * RIDE.jitter
    );
    // And the density is the plate's own: two modes a pair, so the pairs come at half of it.
    let want = 2.0 / RIDE.geometry().per_hz;
    assert!(
        (mean - want).abs() / want < 0.02,
        "the pairs come every {mean:.2} Hz where the plate's density asks for {want:.2}"
    );
}

/// Every generated mode is a **split pair**, by the hertz the study's own envelope data
/// measured: a median of **0.86 Hz, flat in frequency**, with a p10–p90 spanning a factor of 5
/// (0.42 to 2.1 Hz). Without the splits the hum is dead; with the wrong law it buzzes.
///
/// This test replaces one that held a constant **fraction** of 0.81 %, fitted from nine pairs of
/// identified lines at 115–480 Hz and shipped. At 3 kHz that law gives 24 Hz of beat where the
/// measurement gives 0.9 — **27 times too fast**, roughness instead of shimmer — and the owner
/// heard it. The fit was on the wrong thing: an ESPRIT over 0.15–2.15 s windows, clustered at
/// 0.35 %, cannot resolve a 0.86 Hz pair at 300 Hz, so what it offered as pairs were splits of a
/// hertz or more, which the beat data shows to be the beat against the **neighbouring mode**
/// (6–9 Hz, where the Weyl spacing's own nearest neighbour sits).
///
/// So this test holds three things the old one could not: the **flatness** in frequency, which
/// is the whole disagreement; the spread, which is what makes one pair's shimmer differ from the
/// next's; and the ceiling never biting, which is what tells you the law is the right shape.
#[test]
fn every_generated_mode_is_a_pair_split_by_the_measured_hertz() {
    let spec = bare();
    let modes = ladder(&spec, 16_000.0);
    let step = 2.0 / RIDE.geometry().per_hz;
    let mut splits: Vec<(f64, f64)> = Vec::new();
    let mut i = 0;
    while i + 1 < modes.len() {
        if modes[i].pair != u32::MAX && modes[i + 1].pair == modes[i].pair {
            let (lo, hi) = (modes[i].hz as f64, modes[i + 1].hz as f64);
            splits.push((0.5 * (lo + hi), hi - lo));
            i += 2;
        } else {
            i += 1;
        }
    }
    assert!(splits.len() > 500, "only {} pairs", splits.len());
    let median = |mut v: Vec<f64>| -> f64 {
        v.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
        v[v.len() / 2]
    };
    let all = median(splits.iter().map(|s| s.1).collect());
    assert!(
        (all / RIDE.split_hz - 1.0).abs() < 0.12,
        "the pairs' median split is {all:.3} Hz where the measurement says {:.2}",
        RIDE.split_hz
    );
    // **Flat in frequency.** The measured medians by band are 0.75, 1.36, 1.19, 0.85, 0.87 Hz
    // from 200 Hz to 3.2 kHz, a log–log slope of 0.081; a constant fraction would put the top
    // band 16 times over the bottom one. Held at a factor of 1.5 between the lowest decade of
    // the set and a decade ten times higher, which no fraction can pass.
    let low = median(
        splits
            .iter()
            .filter(|s| (200.0..600.0).contains(&s.0))
            .map(|s| s.1)
            .collect(),
    );
    let high = median(
        splits
            .iter()
            .filter(|s| (2_000.0..6_000.0).contains(&s.0))
            .map(|s| s.1)
            .collect(),
    );
    assert!(
        (high / low).max(low / high) < 1.5,
        "a pair splits {low:.3} Hz at 200-600 Hz and {high:.3} Hz at 2-6 kHz: the law is not \
         flat, and a constant fraction would read a factor 10 here"
    );
    // The spread, as the factor its p10-p90 spans (the measurement: 0.42 to 2.1 Hz, a 5).
    let mut hz: Vec<f64> = splits.iter().map(|s| s.1).collect();
    hz.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let span = hz[(0.9 * hz.len() as f64) as usize] / hz[(0.1 * hz.len() as f64) as usize];
    assert!(
        (span / RIDE.split_spread - 1.0).abs() < 0.25,
        "one pair's split strays by a factor {span:.2} where the measurement spans {:.1}",
        RIDE.split_spread
    );
    // The ceiling is a guard and never bites: 0.86 Hz against a 22.9 Hz pair spacing. The law
    // it replaced needed the ceiling from 1.4 kHz up, and needing it was the warning.
    let worst = splits.iter().fold(0.0f64, |m, s| m.max(s.1));
    assert!(
        worst < 0.45 * RIDE.split_cap * step,
        "a pair splits {worst:.2} Hz against a ceiling of {:.2}: the ceiling is doing work, \
         which a constant hertz should never need",
        RIDE.split_cap * step
    );
    // In cents, which is what an ear hears as the hum's wobble: ride-data measured the ride's
    // hum wobbling 3.7-8.5 dB at **1-5 cents** of split, and a constant 0.86 Hz is 4.3 cents at
    // 344 Hz and 1.5 at 1 kHz. That agreement is between two measurements that share nothing.
    for (lo, hi, want) in [(300.0, 400.0, 4.3), (900.0, 1_100.0, 1.5)] {
        let c = median(
            splits
                .iter()
                .filter(|s| (lo..hi).contains(&s.0))
                .map(|s| 1200.0 * crate::math::log2(1.0 + s.1 / s.0))
                .collect(),
        );
        assert!(
            (c - want).abs() < 1.0,
            "a pair at {lo:.0}-{hi:.0} Hz reads {c:.1} cents where 0.86 Hz is {want}"
        );
    }
    println!(
        "{} pairs: median {all:.3} Hz, {low:.3} at 200-600 and {high:.3} at 2-6 kHz, \
         p10-p90 a factor {span:.2}, worst {worst:.2} Hz of a {:.1} Hz ceiling",
        splits.len(),
        RIDE.split_cap * step
    );
}

/// **Every line the recordings gave is in the set, at the frequency and with the weights that
/// were measured** — splits and all. The 114.94/116.05 pair of this ride is one mode split
/// 16.6 cents, so nothing may split it again.
///
/// The first version of this file kept the five lines under 160 Hz and generated the rest. The
/// owner heard the result and said the rides did not sound like rides, and the arithmetic says
/// why: these levels, summed per octave, give take 09's octave shape within 1–4 dB from 250 Hz
/// to 2 kHz, the 13 dB notch at 1 kHz included, and the ride's loudest octave rests on one line
/// at 344.2 Hz. So this test is the one that would catch that mistake being made again.
#[test]
fn every_identified_line_is_in_the_set_as_it_was_measured() {
    let modes = ladder(&RIDE, 16_000.0);
    assert!(RIDE.lines.len() >= 90, "only {} lines", RIDE.lines.len());
    for l in RIDE.lines {
        let found = modes
            .iter()
            .find(|m| ((m.hz as f64) - l.hz).abs() < 1.0e-3)
            .unwrap_or_else(|| panic!("the identified line at {} Hz is not in the set", l.hz));
        assert_eq!(found.pair, u32::MAX, "an identified line was split again");
        // Its measured weights came with it, bit for bit, NANs and all.
        assert_eq!(
            found.near_db.to_bits(),
            l.near_db.to_bits(),
            "the line at {} Hz lost the close microphone's weight",
            l.hz
        );
        assert_eq!(found.side_db.to_bits(), l.side_db.to_bits());
    }
    // Nothing generated reaches down into the lines that stand alone under the lattice.
    let lowest_generated = modes
        .iter()
        .filter(|m| m.pair != u32::MAX)
        .map(|m| m.hz as f64)
        .fold(f64::INFINITY, f64::min);
    assert!(
        lowest_generated > RIDE.lows_to - 2.0,
        "the lattice starts at {lowest_generated:.1} Hz, under the lines it should begin above"
    );
}

/// **Anchoring moves modes, it never adds them**, so the plate's own modal density is exactly
/// what the lattice built. That matters because the lines *cluster*: eighteen of them between
/// 251 and 465 Hz is a line every 11.9 Hz against a pair every 22.9, so adding them would have
/// put the density half again over the plate's own — while eighteen **modes** is just what
/// 214 Hz of this ride holds, which is the first independent check that the identified lines and
/// the Weyl count agree.
///
/// And the furthest a line has to reach for a mode says whether the lattice was dense enough to
/// carry them at all.
#[test]
fn anchoring_moves_modes_and_never_adds_them() {
    let g = RIDE.geometry();
    let bare = {
        // The same spec with no lines at all: the lattice alone.
        let mut spec = RIDE.clone();
        spec.lines = &[];
        ladder(&spec, 16_000.0).len()
    };
    let (modes, shift) = ladder_with_shift(&RIDE, 16_000.0);
    let under = RIDE.lines.iter().filter(|l| l.hz < RIDE.lows_to).count();
    assert_eq!(
        modes.len(),
        bare + under,
        "anchoring changed the mode count: {} against the lattice's {bare} plus the {under} \
         lines that stand under it",
        modes.len()
    );
    // **How far a line has to reach is a measurement about the data, and it says the lines
    // cluster past the plate's average density**: six of them sit between 344 and 373 Hz, a
    // span the Weyl count gives 2.5 modes. That is allowed — a modal density is an average and
    // level repulsion sets a floor on the gaps, not a ceiling — but it means some line takes a
    // mode a couple of spacings away and leaves a thin spot there. The bound here is three
    // spacings, which is what the ride needs, and the median is printed because that is the
    // number that says whether the distortion is local or everywhere.
    //
    // The alternative was to merge lines the data cannot separate. Their own `f_spread_hz`
    // only merges **7 of the 94** and leaves the cluster standing, so it does not answer this.
    let step = 2.0 / g.per_hz;
    assert!(
        shift < 3.0 * step,
        "a line reached {shift:.1} Hz for a mode where the pairs are {step:.1} Hz apart"
    );
    // The accounting, exactly: every lattice mode a line took is a mode that no longer carries
    // a pair number.
    let anchored = RIDE
        .lines
        .iter()
        .filter(|l| l.hz >= RIDE.lows_to && l.hz < 16_000.0)
        .count();
    let still = modes.iter().filter(|m| m.pair != u32::MAX).count();
    assert_eq!(
        still,
        modes.len() - under - anchored,
        "the anchored modes and the lattice's do not add up"
    );
    // The measured ones are a real share of the set, not a rounding error.
    let measured = modes.iter().filter(|m| m.near_db.is_finite()).count();
    assert!(
        measured >= 85,
        "only {measured} modes carry a measured weight"
    );
    println!(
        "{} modes, {measured} measured, {anchored} lines anchored; the furthest a line reached \
         is {shift:.2} Hz where the pairs are {step:.1} Hz apart",
        modes.len()
    );
}

/// A single mode's decay strays from its band's law by the factor the measurements span
/// (p10–p90 over 2.0–2.6), and the two members of a pair stray **separately** — which is
/// what makes a beat fade unevenly instead of ringing like one voice.
#[test]
fn each_mode_strays_from_its_bands_law_as_the_measurements_do() {
    let spec = bare();
    let modes = ladder(&spec, 16_000.0);
    let mut ratios: Vec<f64> = Vec::new();
    let mut pair_differs = 0;
    let mut i = 0;
    while i < modes.len() {
        let m = modes[i];
        let law = 6.9078 / spec.t60(m.hz as f64);
        ratios.push(m.sigma as f64 / law);
        if i + 1 < modes.len() && m.pair != u32::MAX && modes[i + 1].pair == m.pair {
            if (modes[i + 1].sigma - m.sigma).abs() > 1.0e-6 {
                pair_differs += 1;
            }
            i += 2;
        } else {
            i += 1;
        }
    }
    ratios.sort_by(|a, b| a.partial_cmp(b).unwrap());
    let p10 = ratios[ratios.len() / 10];
    let p90 = ratios[ratios.len() * 9 / 10];
    assert!(
        (p90 / p10 - RIDE.loss_scatter).abs() / RIDE.loss_scatter < 0.15,
        "the per-mode scatter spans a factor {:.2} where the measurements span {:.2}",
        p90 / p10,
        RIDE.loss_scatter
    );
    // Centred on the law: the scatter must not move the band's own decay.
    let mid = ratios[ratios.len() / 2];
    assert!(
        (mid - 1.0).abs() < 0.05,
        "the scatter moves the band's decay: its middle is {mid:.3} of the law"
    );
    assert!(
        pair_differs > 400,
        "only {pair_differs} pairs decay unevenly: a pair that fades as one voice has no beat"
    );
}

/// Deterministic: every draw comes from a count and a salt, so the set is the same twice and
/// a different plate is a different set. (The platform half of this is `cantus_dsp::math`
/// and integer arithmetic only, which the crate's clippy rule enforces.)
#[test]
fn the_set_is_the_same_twice_and_another_salt_is_another_plate() {
    let a = ladder(&RIDE, 8000.0);
    let b = ladder(&RIDE, 8000.0);
    // Compared **bit for bit** and not with `==`: a mode no line reached carries `NAN` weights,
    // and a NAN is not equal to itself, so `assert_eq!` on the modes would fail on a set that
    // is in fact identical.
    assert_eq!(a.len(), b.len(), "two builds of one plate differ in length");
    let bits = |m: &Mode| {
        (
            m.hz.to_bits(),
            m.sigma.to_bits(),
            m.pair,
            m.near_db.to_bits(),
            m.side_db.to_bits(),
        )
    };
    for (x, y) in a.iter().zip(&b) {
        assert_eq!(bits(x), bits(y), "two builds of one plate differ");
    }
    assert_eq!(fingerprint(&a), fingerprint(&b));
    let other = Spec {
        salt: RIDE.salt ^ 0xABCD,
        ..RIDE.clone()
    };
    let c = ladder(&other, 8000.0);
    assert_eq!(c.len(), a.len(), "another salt changed the mode count");
    assert_ne!(
        fingerprint(&c),
        fingerprint(&a),
        "another salt is the same plate"
    );
    // And a shorter build is a prefix of a longer one's low end: the set does not depend on
    // where it was cut off.
    let short = ladder(&RIDE, 4000.0);
    let n = short.len();
    assert!(n > 100);
    for (x, y) in short[..n - 2].iter().zip(&a[..n - 2]) {
        assert_eq!(bits(x), bits(y), "the set depends on where it ends");
    }
}
