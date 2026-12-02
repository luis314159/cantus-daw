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
        tightest_pair.is_finite() && tightest_pair > 0.0,
        "no split pair at all ({tightest_pair:.3} Hz)"
    );
    // The floor is a numerical guard now, not a measured one, and `hz` is an `f32`: one step at
    // 20 kHz is 0.0020 Hz, so a clamp to 0.02 can only land within a step of it. What this holds
    // is that no two modes share a frequency - two identical poles would ring as one of twice
    // the weight - and that the guard is applied to within one step of the top of the band.
    assert!(
        worst >= RIDE.min_gap_hz - 0.0021,
        "two modes {worst:.4} Hz apart, under the guard of {}",
        RIDE.min_gap_hz
    );
    // The pairs' own centres are **K interleaved repelled families**: their gaps scatter far
    // more than a lattice's and still nothing like a Poisson draw (whose sd/mean is 1). For
    // K families of Wigner spacings the superposition's sd/mean is 0.53, 0.69, 0.77 and 0.81
    // at K = 1, 2, 3, 4 (simulated at this density over this range, twelve draws each), so
    // this holds the value the spec's own K gives and not a ceiling.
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
    let want_sd = match RIDE.families {
        1 => 0.53,
        2 => 0.69,
        3 => 0.77,
        _ => 0.81,
    };
    assert!(
        (sd / mean - want_sd).abs() < 0.08,
        "the centres' gaps scatter sd/mean {:.2} where {} interleaved repelled families give          {want_sd:.2} (1.0 would be a Poisson draw, 0.33 the lattice this replaced)",
        sd / mean,
        RIDE.families
    );
    // **And the gaps reach into the band a listener hears as a wobble**, which is the whole
    // reason the lattice was replaced. A beat at r Hz needs two modes r Hz apart, so with every
    // centre 22.9 Hz from the next to within +-40 % the only beats under 13 Hz a render could
    // make were the doublet splits - one law, one rate - and `gates.py` read the wobble's
    // concentration at 0.53 where the recording is 0.24. Three families put 28 % of the centre
    // gaps under 10 Hz and 14 % under 5; the lattice put **none** under 13.7 by construction.
    let small = gaps.iter().filter(|g| **g < 10.0).count() as f64 / gaps.len() as f64;
    assert!(
        small > 0.15,
        "only {:.1} % of the centre gaps are under 10 Hz, so the wobble has nowhere to come          from but the splits ({} families)",
        100.0 * small,
        RIDE.families
    );
    // And the density is the plate's own: two modes a pair, so the pairs come at half of it.
    let want = 2.0 / RIDE.geometry().per_hz;
    assert!(
        (mean - want).abs() / want < 0.02,
        "the pairs come every {mean:.2} Hz where the plate's density asks for {want:.2}"
    );
}

/// Every generated mode is a **split pair**, and the law is a constant number of **hertz** with a
/// wide spread — a median of 2.5 Hz over a p10–p90 of a factor 12 — never a fraction of the
/// frequency.
///
/// **Two things were wrong before this, and the second is subtler than the first.**
///
/// The first law was a constant *fraction*, 0.81 %, which at 3 kHz is 24 Hz of beat where the
/// plate gives about one: 27 times too fast, roughness instead of shimmer. The study's own
/// envelope data settled the shape — the beat is **flat in frequency**, a log–log slope of 0.081
/// against 1.0 for a fraction, and constant hertz holds it at sd/mean 0.52 where a fraction reads
/// 0.91.
///
/// The second was the **median and the spread**, and the mistake was in how they were read. The
/// measured beats are bimodal, and I took "the pair" to be the population under 2.5 Hz and fitted
/// to that: median 0.86 Hz, p10–p90 a factor 5. But cutting at 2.5 Hz **truncates the
/// distribution by construction**, so the fit could only reproduce its lower half — and then
/// every one of the ride's 628 pairs beat between 0.4 and 2 Hz, which the owner heard at once as
/// "una vibración lenta". A wider law with a higher median is *consistent* with that measurement,
/// because only its lower part was ever visible: with a median of 2.5 Hz over a factor 12, the
/// part of the law that falls under 2.5 Hz still has a median near 1 Hz, which is what the data
/// shows.
///
/// What chose the numbers is the measure the ear actually averages — the **whole signal's
/// envelope wobble**, decay removed, by rate. The recording puts 22–24 % of its wobble under 2 Hz;
/// the 0.86 Hz law put **36 %** there and this one puts **21 %**.
///
/// Said plainly, because two instruments disagree: `plate_beats`'s count of probe points showing a
/// slow beat prefers the narrow law (29 % against the recording's 35 %, where this one gives 11).
/// That instrument's other population — the "fast" one it reads at 13 Hz — **did not move when the
/// modal density was raised 30 %**, so it is not measuring the mode spacing it was thought to, and
/// it is the weaker witness. The envelope wobble and the owner's ear agree with each other.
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
        (all / RIDE.split_hz - 1.0).abs() < 0.15,
        "the pairs' median split is {all:.3} Hz where the law says {:.2}",
        RIDE.split_hz
    );
    // **Flat in frequency**, which is the whole disagreement with a fraction: a constant fraction
    // would put the top decade sixteen times over the bottom one.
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
    // The part of the law that the study could see — the beats under 2.5 Hz — must still have the
    // median it measured, about 1 Hz. This is the constraint the wider law has to keep, and the
    // reason it is allowed to be wider at all.
    let seen = median(splits.iter().map(|s| s.1).filter(|v| *v < 2.5).collect());
    assert!(
        (0.7..1.6).contains(&seen),
        "the pairs that beat under 2.5 Hz have a median of {seen:.2} Hz where the study measured \
         0.86-1.00"
    );
    // The spread, as the factor its p10-p90 spans.
    let mut hz: Vec<f64> = splits.iter().map(|s| s.1).collect();
    hz.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    let span = hz[(0.9 * hz.len() as f64) as usize] / hz[(0.1 * hz.len() as f64) as usize];
    assert!(
        (span / RIDE.split_spread - 1.0).abs() < 0.35,
        "one pair's split strays by a factor {span:.2} where the law says {:.1}",
        RIDE.split_spread
    );
    // **The ceiling now bites, in the tail, and that is physics rather than a surprise**: a pair's
    // two members must not reach its neighbours, so a split stops at half the spacing. With a
    // median of 2.5 Hz over a factor 12 the top of the draw reaches past 11.4 Hz, and the share it
    // touches is measured here rather than assumed. If it ever reached a quarter of the pairs the
    // law and the lattice would be describing the same thing and the model would need rethinking.
    let cap = RIDE.split_cap * step;
    let capped = splits.iter().filter(|s| s.1 >= cap - 1.0e-3).count();
    assert!(
        capped * 10 < splits.len(),
        "{capped} of {} pairs are at the ceiling of {cap:.1} Hz",
        splits.len()
    );
    // In cents, which is what an ear hears as the hum's wobble.
    println!(
        "{} pairs: median {all:.2} Hz, {low:.2} at 200-600 and {high:.2} at 2-6 kHz, p10-p90 a \
         factor {span:.1}, {capped} at the {cap:.1} Hz ceiling; the part under 2.5 Hz has a \
         median of {seen:.2} Hz",
        splits.len()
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
    // **The density is the plate's, the exact count below a cut is not.** With an even lattice
    // every salt gave the same count below any frequency, because the positions were fixed and
    // only the jitter moved. The families draw their gaps, so the number below a cut carries a
    // real fluctuation - the same one a measured instrument has, since Weyl's count is an
    // average and a spectrum is rigid about it rather than glued to it. What a salt may not do
    // is change the plate: the total over the whole range is fixed before a gap is drawn, and
    // the count below 8 kHz may differ by a part in a hundred, not by a part in ten.
    let drift = (c.len() as f64 - a.len() as f64).abs() / a.len() as f64;
    assert!(
        drift < 0.02,
        "another salt moved the mode count by {:.1} % ({} against {})",
        100.0 * drift,
        c.len(),
        a.len()
    );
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

/// **How many gaps the repulsion pinned, and what they beat at.** A gap of exactly the floor is a
/// pair of modes beating at exactly that rate, and many of them at the *same* rate is a coherent
/// slow wobble over the whole spectrum - which is not what a plate does and is what the owner
/// heard as "una vibracion lenta".
#[test]
fn the_repulsion_does_not_pin_a_crowd_of_gaps_at_one_rate() {
    let modes = ladder(&RIDE, 16_000.0);
    let floor = RIDE.min_gap_hz as f32;
    let mut pinned = 0usize;
    let mut pairs = 0usize;
    let mut slow: Vec<f64> = Vec::new();
    for w in modes.windows(2) {
        let gap = (w[1].hz - w[0].hz) as f64;
        let within = w[0].pair != u32::MAX && w[0].pair == w[1].pair;
        if within {
            pairs += 1;
        }
        if gap < 2.0 {
            slow.push(gap);
        }
        // Pinned: the repulsion set it, so it sits on the floor to the bit.
        if !within && (w[1].hz - w[0].hz - floor).abs() < 1.0e-4 {
            pinned += 1;
        }
    }
    slow.sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));
    println!(
        "{} modes: {pairs} within-pair gaps, {pinned} gaps pinned at the {floor} Hz floor,          {} gaps under 2 Hz (median {:.2} Hz)",
        modes.len(),
        slow.len(),
        slow.get(slow.len() / 2).copied().unwrap_or(0.0)
    );
    assert!(
        pinned * 20 < modes.len(),
        "{pinned} of {} gaps are pinned at exactly {floor} Hz: that many modes beating at one          rate is a coherent slow wobble over the whole spectrum, which a plate does not have",
        modes.len()
    );
}
