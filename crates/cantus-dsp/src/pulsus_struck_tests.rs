//! Model 7's physics held to outside numbers and to its own conservation laws.

use super::*;

/// A 22-inch kick near the one identified off DRSKit's (`tools/tympanum-phys`).
fn kick() -> DrumSpec {
    DrumSpec {
        a: 0.279,
        depth: 0.48,
        batter: HeadSpec {
            sigma: 0.607,
            tension: 339.0,
            eh: 2.2e6,
            jmax: 40.0,
            mmax: 6,
            r_mic: 0.10,
            d_mic: 0.08,
            mic_near: 0.5,
            loss: 1.0,
            th_mic: 0.0,
            uneven: Vec::new(),
            jmix: 0.0,
        },
        resonant: HeadSpec {
            sigma: 0.801,
            tension: 2400.0,
            eh: 1.1e6,
            jmax: 40.0,
            mmax: 0,
            r_mic: 0.08,
            d_mic: 0.08,
            mic_near: 0.5,
            loss: 2.0,
            th_mic: 0.0,
            uneven: Vec::new(),
            jmix: 0.0,
        },
        port_r: 0.01,
        port_len: 0.001,
        port_res: 0.02,
        port_mix: 7.0,
        axial: 4,
        axial_loss: 0.05,
        cross: 0,
        cross_axial: 0,
        cross_j: 0.0,
        loss_hz: vec![30.0, 45.0, 70.0, 100.0, 130.0, 250.0, 800.0, 2500.0, 8000.0],
        loss_sigma: vec![2.8, 2.8, 4.0, 7.0, 10.0, 13.0, 17.0, 28.0, 45.0],
        loss_nl: 0.0,
        rad: [0.0; 2],
        rad_net: 0.0,
        beater: BeaterSpec {
            mass: 0.054,
            k: 2.64e6,
            alpha: 1.76,
            mu: 0.3,
            k_lin: 0.0,
            skin: 0.0,
            radius: 0.038,
            r_c0: 0.004,
            r_cmax: 0.03,
            r_s: 0.026,
            wander: 0.0,
        },
        field: field::FieldSpec::default(),
        wires: wires::WireSpec::default(),
        wire_field: field::FieldSpec::default(),
    }
}

/// A field on three bands, both microphones.
fn with_field(mut s: DrumSpec, direct: f64, tail: f64) -> DrumSpec {
    s.field = field::FieldSpec {
        hz: vec![1_000.0, 4_000.0, 10_000.0],
        direct: [vec![direct; 3], vec![direct; 3]],
        tail: [vec![tail; 3], vec![tail; 3]],
        tau: [vec![0.02; 3], vec![0.05; 3]],
        glow: [Vec::new(), Vec::new()],
        glow_pow: 1.0,
        glow_tau: 0.0,
        direct_pow: 1.0,
    };
    s
}

fn lossless(mut s: DrumSpec) -> DrumSpec {
    s.loss_sigma.iter_mut().for_each(|x| *x = 0.0);
    s.axial_loss = 0.0;
    s.rad = [0.0; 2];
    s.rad_net = 0.0;
    s.port_res = 0.0;
    s.beater.mu = 0.0;
    s
}

#[test]
fn the_bessel_zeros_are_the_published_ones() {
    // Fletcher & Rossing, The Physics of Musical Instruments, ch. 18: j_mn for the first
    // ten modes of an ideal membrane.
    let table: [(usize, usize, f64); 10] = [
        (0, 1, 2.405),
        (1, 1, 3.832),
        (2, 1, 5.136),
        (0, 2, 5.520),
        (3, 1, 6.380),
        (1, 2, 7.016),
        (4, 1, 7.588),
        (2, 2, 8.417),
        (0, 3, 8.654),
        (5, 1, 8.772),
    ];
    for (m, n, j) in table {
        let z = bessel::zeros(m, 12.0);
        assert!(
            (z[n - 1] - j).abs() < 6e-4,
            "j_{m}{n} = {} against {j}",
            z[n - 1]
        );
    }
    // Far out, McMahon's expansion for J_0: β + 1/(8β) − 124/(3 (8β)³), β = (n − ¼)π.
    let z = bessel::zeros(0, 200.0);
    for n in [20usize, 40, 60] {
        let b = (n as f64 - 0.25) * std::f64::consts::PI;
        let mc = b + 1.0 / (8.0 * b) - 124.0 / (3.0 * (8.0 * b) * (8.0 * b) * (8.0 * b));
        assert!(
            (z[n - 1] - mc).abs() < 1e-6,
            "j_0,{n} = {} against {mc}",
            z[n - 1]
        );
    }
    // and J itself against two tabulated values: J_0(1) and J_1(1)
    assert!((bessel::bessel_j(0, 1.0) - 0.765_197_686_557_966_6).abs() < 1e-12);
    assert!((bessel::bessel_j(1, 1.0) - 0.440_050_585_744_933_5).abs() < 1e-12);
}

/// Render `n` samples in chunks of `chunk`.
fn run(d: &mut Drum, n: usize, chunk: usize) -> (Vec<f32>, Vec<f32>) {
    let (mut b, mut f) = (vec![0.0f32; n], vec![0.0f32; n]);
    let mut at = 0;
    while at < n {
        let e = (at + chunk).min(n);
        d.render(&mut b[at..e], &mut f[at..e], 1.0);
        at = e;
    }
    (b, f)
}

#[test]
fn any_chunking_renders_the_same_bits() {
    let spec = kick();
    let mut whole = Drum::new(&spec, 48_000.0);
    whole.strike(3.0);
    let a = run(&mut whole, 4_800, 4_800);
    for chunk in [1usize, 7, 64, 480] {
        let mut d = Drum::new(&spec, 48_000.0);
        d.strike(3.0);
        let b = run(&mut d, 4_800, chunk);
        assert!(a.0 == b.0 && a.1 == b.1, "chunks of {chunk} differ");
    }
}

#[test]
fn a_lossless_drum_keeps_the_strokes_energy() {
    // Nothing dissipates: what the beater brought is in the drum and the beater, to the
    // integrator's own error, during the contact and after it — with the contact's disc held
    // at one size, and with a disc that grows with the compression (the face re-seats on the
    // head at each change of disc, the felt pressed as it was).
    for (v0, grow) in [
        (0.7, false),
        (3.0, false),
        (6.0, false),
        (0.7, true),
        (6.0, true),
    ] {
        let mut spec = lossless(kick());
        if !grow {
            spec.beater.r_cmax = spec.beater.r_c0;
        }
        let mut d = Drum::new(&spec, 48_000.0);
        d.strike(v0);
        let e0 = 0.5 * spec.beater.mass * v0 * v0;
        let mut left_with = None;
        let (mut b, mut f) = ([0.0f32; 16], [0.0f32; 16]);
        for _ in 0..600 {
            let was_on = d.in_contact();
            let before = d.energy();
            d.render(&mut b, &mut f, 1.0);
            if was_on && !d.in_contact() {
                // the beater leaves with part of it
                left_with = Some(e0 - d.energy());
                assert!(d.energy() <= before * 1.02);
            }
            let total = d.energy() + left_with.unwrap_or(0.0);
            let d = total / e0 - 1.0;
            assert!(
                d.abs() < 0.01,
                "v0 {v0} (growing disc: {grow}): {total} J of {e0} J"
            );
        }
        assert!(
            left_with.is_some(),
            "v0 {v0}: the beater never left the head"
        );
    }
}

#[test]
fn once_the_beater_has_left_the_energy_only_falls() {
    for v0 in [0.7, 3.0, 6.0] {
        let mut d = Drum::new(&kick(), 48_000.0);
        d.strike(v0);
        let (mut b, mut f) = ([0.0f32; 16], [0.0f32; 16]);
        let mut last = f64::MAX;
        let mut gone = 0;
        for _ in 0..1_500 {
            d.render(&mut b, &mut f, 1.0);
            if !d.in_contact() {
                gone += 1;
                let e = d.energy();
                assert!(e <= last * (1.0 + 1e-6), "v0 {v0}: {e} J after {last} J");
                last = e;
            }
        }
        assert!(gone > 1_000);
    }
}

#[test]
fn a_hertz_contact_on_a_rigid_head_lasts_what_the_law_says() {
    // A mass on F = K x^(3/2) against a target that does not move: x_max = (5 m v² / 4K)^(2/5)
    // and t_c = 2.943 x_max / v (Hertz), so t_c ∝ v^(−1/5).
    let mut spec = lossless(kick());
    spec.batter.sigma = 1e9;
    spec.resonant.sigma = 1e9;
    spec.beater.alpha = 1.5;
    spec.beater.k = 2.0e7;
    let mut times = Vec::new();
    for v0 in [1.0, 2.0, 4.0] {
        let mut d = Drum::new(&spec, 48_000.0);
        d.strike(v0);
        let (mut b, mut f) = ([0.0f32; 1], [0.0f32; 1]);
        let mut n = 0;
        while d.in_contact() && n < 48_000 {
            d.render(&mut b, &mut f, 1.0);
            n += 1;
        }
        let t = n as f64 / 48_000.0;
        let xmax = crate::math::powf(
            5.0 * spec.beater.mass * v0 * v0 / (4.0 * spec.beater.k),
            0.4,
        );
        let law = 2.943 * xmax / v0;
        assert!(
            (t / law - 1.0).abs() < 0.03,
            "v0 {v0}: {t} s against {law} s"
        );
        times.push(t);
    }
    let ratio = times[1] / times[0];
    assert!(
        (ratio - crate::math::powf(2.0f64, -0.2)).abs() < 0.02,
        "twice the speed: {ratio}"
    );
}

/// The batter's fundamental frequency ratio (its tension's) `ms` after a stroke at `v0`.
fn tension_ratio(v0: f64, ms: f64) -> f64 {
    let mut d = Drum::new(&kick(), 48_000.0);
    d.strike(v0);
    let n = (ms * 48.0) as usize;
    let _ = run(&mut d, n, 64);
    ((d.b.t0 + d.b.eh * d.b.stretch()) / d.b.t0).sqrt()
}

#[test]
fn a_hard_stroke_starts_sharp_and_a_soft_one_does_not_move() {
    // DRSKit's kick: 44 Hz at rest; a hard stroke 59 Hz over its first 80 ms, a soft one
    // 44.6 Hz (tools/tympanum-phys/look.py). The glide is the head's stretch: it grows
    // with the stroke and falls as the head's energy does.
    let soft = tension_ratio(0.3, 40.0);
    let hard = tension_ratio(5.5, 40.0);
    let hard_late = tension_ratio(5.5, 400.0);
    assert!(soft < 1.01, "a soft stroke moved the pitch by {soft}");
    assert!(hard > 1.15, "a hard stroke raised the pitch by only {hard}");
    assert!(
        hard_late < 1.0 + 0.3 * (hard - 1.0),
        "the glide did not fall: {hard_late}"
    );
}

#[test]
fn a_drum_left_alone_falls_silent_and_rests() {
    let mut d = Drum::new(&kick(), 48_000.0);
    d.strike(2.0);
    let (mut b, mut f) = (vec![0.0f32; 4_800], vec![0.0f32; 4_800]);
    let mut blocks = 0;
    while d.render(&mut b, &mut f, 1.0) && blocks < 600 {
        blocks += 1;
    }
    assert!(blocks < 600, "the drum never fell silent");
    assert!(!d.active());
    assert!(b.iter().chain(f.iter()).all(|x| x.is_finite()));
}

/// The identification tools' renderer (`tools/tympanum-phys/rust.py`): a drum from a file of
/// `name=value` lines (the prototype's names), struck once, its two microphones and the
/// contact's force written as interleaved little-endian `f32`. Not a test: it runs only when
/// asked for, with `CANTUS_STRUCK_PARAMS` and `CANTUS_STRUCK_OUT` set.
#[test]
#[ignore = "a renderer for tools/tympanum-phys, run with CANTUS_STRUCK_PARAMS set"]
fn render_from_a_parameter_file() {
    let (Ok(path), Ok(out)) = (
        std::env::var("CANTUS_STRUCK_PARAMS"),
        std::env::var("CANTUS_STRUCK_OUT"),
    ) else {
        return;
    };
    let text = std::fs::read_to_string(&path).expect("the parameter file");
    let mut kv = std::collections::BTreeMap::new();
    for line in text.lines() {
        if let Some((k, v)) = line.split_once('=') {
            kv.insert(k.trim().to_string(), v.trim().to_string());
        }
    }
    let num = |k: &str, d: f64| kv.get(k).and_then(|v| v.parse::<f64>().ok()).unwrap_or(d);
    let list = |k: &str| -> Vec<f64> {
        kv.get(k)
            .map(|v| v.split(',').filter_map(|x| x.trim().parse().ok()).collect())
            .unwrap_or_default()
    };
    let pairs = |k: &str| -> Vec<(f64, f64)> {
        list(k)
            .chunks(2)
            .map(|c| (c[0], c.get(1).copied().unwrap_or(0.0)))
            .collect()
    };
    let mut spec = kick();
    spec.a = num("a", spec.a);
    spec.depth = num("depth", spec.depth);
    spec.batter = HeadSpec {
        sigma: num("sigma_b", 0.6),
        tension: num("T_b", 1000.0),
        eh: num("eh_b", 1.4e6),
        jmax: num("jmax", 70.0),
        mmax: num("mmax", 10.0) as usize,
        r_mic: num("r_mic_b", 0.1),
        d_mic: num("d_mic_b", num("d_mic", 0.08)),
        mic_near: num("mic_near_b", num("mic_near", 0.5)),
        loss: num("loss_b", 1.0),
        th_mic: num("th_mic_b", 0.0),
        uneven: pairs("uneven_b"),
        jmix: num("jmix_b", 0.0),
    };
    spec.resonant = HeadSpec {
        sigma: num("sigma_r", 0.3),
        tension: num("T_r", 1000.0),
        eh: num("eh_r", 0.7e6),
        jmax: num("jmax_r", 70.0),
        mmax: num("mmax_r", 0.0) as usize,
        r_mic: num("r_mic_r", 0.08),
        d_mic: num("d_mic_r", num("d_mic", 0.08)),
        mic_near: num("mic_near_r", num("mic_near", 0.5)),
        loss: num("loss_r", 1.0),
        th_mic: num("th_mic_r", 0.0),
        uneven: pairs("uneven_r"),
        jmix: num("jmix_r", 0.0),
    };
    spec.port_r = num("port_r", 0.0);
    spec.port_len = num("port_len", 0.001);
    spec.port_res = num("port_res", 0.02);
    spec.port_mix = num("port_mix", 0.0);
    spec.axial = num("axial", 6.0) as usize;
    spec.axial_loss = num("axial_loss", 0.05);
    spec.cross = num("cross", 0.0) as usize;
    spec.cross_axial = num("cross_axial", 0.0) as usize;
    spec.cross_j = num("cross_j", 0.0);
    spec.loss_hz = list("loss_hz");
    spec.loss_sigma = list("loss_sigma");
    spec.loss_nl = num("loss_nl", 0.0);
    spec.rad = [num("rad_b", 0.0), num("rad_r", 0.0)];
    spec.rad_net = num("rad_net", 0.0);
    spec.field = field::FieldSpec {
        hz: list("field_hz"),
        direct: [list("field_direct_b"), list("field_direct_r")],
        tail: [list("field_tail_b"), list("field_tail_r")],
        tau: [list("field_tau_b"), list("field_tau_r")],
        glow: [list("field_glow_b"), list("field_glow_r")],
        glow_pow: num("field_glow_pow", 1.0),
        glow_tau: num("field_glow_tau", 0.0),
        direct_pow: num("field_direct_pow", 1.0),
    };
    spec.wires = wires::WireSpec {
        count: num("w_count", 0.0) as usize,
        span: num("w_span", 0.8),
        mass: num("w_mass", 0.003),
        k: num("w_k", 60.0),
        loss: num("w_loss", 0.05),
        press: num("w_press", 0.0005),
        k_c: num("w_kc", 3.0e4),
        mu_c: num("w_mu", 0.5),
        spread: num("w_spread", 0.3),
        jmax: num("w_jmax", 40.0),
    };
    spec.wire_field = field::FieldSpec {
        hz: list("wfield_hz"),
        direct: [list("wfield_direct_b"), list("wfield_direct_r")],
        tail: [list("wfield_tail_b"), list("wfield_tail_r")],
        tau: [list("wfield_tau_b"), list("wfield_tau_r")],
        glow: [Vec::new(), Vec::new()],
        glow_pow: 1.0,
        glow_tau: 0.0,
        direct_pow: num("wfield_direct_pow", 1.0),
    };
    spec.beater = BeaterSpec {
        mass: num("m_beater", 0.08),
        k: num("K", 2.6e6),
        alpha: num("alpha", 1.76),
        mu: num("mu", 0.3),
        k_lin: num("k_lin", 0.0),
        skin: num("skin", 0.0),
        radius: num("beater_R", 0.03),
        r_c0: num("r_c0", 0.004),
        r_cmax: num("r_cmax", 0.03),
        r_s: num("r_s", 0.03),
        wander: num("wander", 0.0),
    };
    let sr = 48_000.0f32;
    let n = (num("seconds", 0.5) * sr as f64) as usize;
    let mut d = Drum::new(&spec, sr);
    d.strike(num("v0", 3.0));
    let mut bytes = Vec::with_capacity(n * 20);
    for _ in 0..n {
        let (mut b, mut f) = ([0.0f32; 1], [0.0f32; 1]);
        d.render(&mut b, &mut f, 1.0);
        for x in [b[0], f[0], d.force as f32, d.power as f32, d.wire as f32] {
            bytes.extend_from_slice(&x.to_le_bytes());
        }
    }
    std::fs::write(&out, bytes).expect("the output file");
}

#[test]
fn a_field_at_zero_adds_nothing_to_the_bit() {
    let mut plain = Drum::new(&kick(), 48_000.0);
    let mut zero = Drum::new(&with_field(kick(), 0.0, 0.0), 48_000.0);
    plain.strike(4.0);
    zero.strike(4.0);
    let a = run(&mut plain, 9_600, 64);
    let b = run(&mut zero, 9_600, 64);
    assert!(a.0 == b.0 && a.1 == b.1);
}

#[test]
fn the_clicks_feed_is_the_force_itself_until_it_is_given_a_power() {
    // The null first: `direct_pow` at 1.0, and at the 0.0 that means 1.0, must leave every
    // sample exactly where it was - the click is the contact force through its bands and
    // nothing else. Then a power must brighten the click with the stroke and only with it.
    let render = |pow: f64, v: f64| {
        let mut spec = with_field(kick(), 1.0, 0.0);
        spec.field.direct_pow = pow;
        let mut drum = Drum::new(&spec, 48_000.0);
        drum.strike(v);
        run(&mut drum, 24_000, 64).0
    };
    let (one, zero) = (render(1.0, 4.0), render(0.0, 4.0));
    assert_eq!(one, zero, "0.0 must mean 1.0, to the bit");
    // a plain drum with no field at all, to measure what the click adds
    let bare = {
        let mut drum = Drum::new(&kick(), 48_000.0);
        drum.strike(4.0);
        run(&mut drum, 24_000, 64).0
    };
    let added = |x: &[f32]| -> f64 {
        let d: Vec<f64> = x.iter().zip(&bare).map(|(y, b)| (*y - *b) as f64).collect();
        (d[..960].iter().map(|v| v * v).sum::<f64>() / 960.0).sqrt()
    };
    assert!(added(&one) > 0.0, "the click must be audible at all");
    // and the power must change it: a contact force of hundreds of newtons squared is a
    // different pulse, and the band gains are refitted against the recording when it is used
    let two = render(2.0, 4.0);
    assert!(
        two != one,
        "a power of two must change the click (it is the feed, not a gain)"
    );
    // it belongs to the strike: once the stick has gone the click is over either way
    let late = |x: &[f32]| -> f64 {
        let d: Vec<f64> = x.iter().zip(&bare).map(|(y, b)| (*y - *b) as f64).collect();
        (d[12_000..].iter().map(|v| v * v).sum::<f64>() / 12_000.0).sqrt()
    };
    assert!(
        late(&two) < 1e-3 * added(&two),
        "the shaped click outlived the contact: {} against {}",
        late(&two),
        added(&two)
    );
}
#[test]
fn the_field_follows_the_force_and_dies_after_it() {
    // What the field adds: the render with it less the render without.
    let added = |direct: f64, tail: f64, chunk: usize| {
        let mut plain = Drum::new(&kick(), 48_000.0);
        let mut with = Drum::new(&with_field(kick(), direct, tail), 48_000.0);
        plain.strike(4.0);
        with.strike(4.0);
        let (a, b) = (
            run(&mut plain, 24_000, chunk),
            run(&mut with, 24_000, chunk),
        );
        let d: Vec<f64> =
            a.0.iter()
                .zip(&b.0)
                .map(|(x, y)| (*y - *x) as f64)
                .collect();
        d
    };
    let rms = |x: &[f64]| (x.iter().map(|v| v * v).sum::<f64>() / x.len() as f64).sqrt();
    // the direct part is linear in its gain ...
    let (one, two) = (added(1.0, 0.0, 64), added(2.0, 0.0, 64));
    let ratio = rms(&two[..960]) / rms(&one[..960]);
    assert!((ratio - 2.0).abs() < 0.02, "twice the gain gave {ratio}");
    // ... and is over with the contact (12 ms here) but for the filters' own ring
    assert!(rms(&one[2_400..4_800]) < 1e-3 * rms(&one[..960]));
    // the tail outlasts the contact and dies at its time constant (its energy by e each
    // 20 ms: some 50 dB from 30 ms to 250 ms)
    let tail = added(0.0, 1.0, 64);
    let (early, late) = (rms(&tail[960..1_920]), rms(&tail[12_000..24_000]));
    assert!(
        early > 0.0 && late < 5e-3 * early,
        "the tail: {early} then {late}"
    );
    // any chunking, the same noise
    assert!(tail == added(0.0, 1.0, 7));
}

/// The pure modes under `jmax`, both twins, and their masses and stiffnesses on a bare
/// head of unit density.
fn pure_modes(a: f64, mmax: usize, jmax: f64) -> (Vec<uneven::Pure>, Vec<f64>, Vec<f64>) {
    let mut modes = Vec::new();
    for m in 0..=mmax {
        for z in bessel::zeros(m, jmax) {
            modes.push((z, m as u8, false));
            if m > 0 {
                modes.push((z, m as u8, true));
            }
        }
    }
    let area = std::f64::consts::PI * a * a;
    let (mut mass, mut k0) = (Vec::new(), Vec::new());
    for &(j, m, _) in &modes {
        let jm1 = bessel::bessel_j(m as usize + 1, j);
        let norm = if m == 0 { jm1 * jm1 } else { 0.5 * jm1 * jm1 };
        mass.push(area * norm);
        k0.push(area * norm * (j / a) * (j / a));
    }
    (modes, mass, k0)
}

/// An outside law: a tension raised by the same share everywhere (the harmonic 0) raises
/// every mode's stiffness by that share and mixes nothing — `E = ε K₀`, which holds the
/// gradients, both quadratures and the modes' orthogonality at once.
#[test]
fn an_even_rise_of_the_tension_is_the_same_head_tighter() {
    let a = 0.279;
    let (modes, _, k0) = pure_modes(a, 5, 16.0);
    let n = modes.len();
    let e = uneven::stiffness(a, &modes, &[(0, 0.1, 0.0)]);
    for c in 0..n {
        for d in 0..n {
            let want = if c == d { 0.1 * k0[c] } else { 0.0 };
            assert!(
                (e[c * n + d] - want).abs() < 2e-4 * (k0[c] * k0[d]).sqrt(),
                "{:?} × {:?}: {} against {want}",
                modes[c],
                modes[d],
                e[c * n + d]
            );
        }
    }
}

/// A symmetric matrix with known axes (a rotation of a diagonal one) comes back: Jacobi.
#[test]
#[allow(clippy::needless_range_loop)]
fn jacobi_finds_a_known_matrix_s_axes() {
    let n = 5;
    let want = [1.0, 2.5, 2.5001, 7.0, 40.0];
    // an orthogonal matrix from Householder: Q = I − 2 w wᵀ
    let w = [0.1f64, -0.5, 0.3, 0.7, 0.4];
    let ww: f64 = w.iter().map(|x| x * x).sum();
    let q = |i: usize, j: usize| (if i == j { 1.0 } else { 0.0 }) - 2.0 * w[i] * w[j] / ww;
    let mut a = vec![0.0; n * n];
    for i in 0..n {
        for j in 0..n {
            for k in 0..n {
                a[i * n + j] += q(i, k) * want[k] * q(j, k);
            }
        }
    }
    let keep = a.clone();
    let (lambda, v) = uneven::eigen(&mut a, n);
    for k in 0..n {
        assert!((lambda[k] - want[k]).abs() < 1e-12, "{lambda:?}");
        // A v = λ v
        for i in 0..n {
            let av: f64 = (0..n).map(|j| keep[i * n + j] * v[j * n + k]).sum();
            assert!((av - lambda[k] * v[i * n + k]).abs() < 1e-11);
        }
    }
}

/// A head pulled unevenly: its twins part, and by first-order theory the mean of each pair
/// stays (the harmonic 2 moves the two (1,1) twins by equal and opposite amounts).
#[test]
fn an_uneven_pull_parts_the_twins_about_their_mean() {
    let a = 0.279;
    let (modes, mass, k0) = pure_modes(a, 4, 12.0);
    let mixed = uneven::mix(a, &modes, &mass, &k0, &[(2, 0.04, 0.3)]);
    // the pure (1,1): λ = (j/a)²
    let pure = (3.831_705_970_207_512f64 / a) * (3.831_705_970_207_512f64 / a);
    let near: Vec<f64> = mixed
        .lambda
        .iter()
        .copied()
        .filter(|l| (l / pure - 1.0).abs() < 0.05)
        .collect();
    assert_eq!(near.len(), 2, "{near:?}");
    let split = (near[1] - near[0]) / pure;
    let mean = 0.5 * (near[0] + near[1]) / pure - 1.0;
    assert!(split > 0.005 && split < 0.08, "the twins part by {split}");
    assert!(mean.abs() < 0.1 * split, "their mean moved by {mean}");
}

fn uneven_kick() -> DrumSpec {
    let mut s = kick();
    s.resonant.mmax = 4;
    s.resonant.uneven = vec![(0.10, 0.4), (0.08, 1.1), (0.05, 2.0)];
    s.resonant.jmix = 14.0;
    s.resonant.th_mic = 0.7;
    s.batter.uneven = vec![(0.05, 0.9), (0.04, 0.2)];
    s.batter.jmix = 12.0;
    s.batter.th_mic = 2.0;
    s
}

/// Uneven heads keep the laws: a lossless drum holds the stroke's energy, any chunking the
/// same bits.
#[test]
fn uneven_heads_keep_the_energy_and_the_bits() {
    let spec = lossless(uneven_kick());
    let mut d = Drum::new(&spec, 48_000.0);
    d.strike(4.0);
    let e0 = 0.5 * spec.beater.mass * 16.0;
    let mut left_with = None;
    let (mut b, mut f) = ([0.0f32; 16], [0.0f32; 16]);
    for _ in 0..600 {
        let was_on = d.in_contact();
        d.render(&mut b, &mut f, 1.0);
        if was_on && !d.in_contact() {
            // the beater leaves with part of it
            left_with = Some(e0 - d.energy());
        }
        let total = d.energy() + left_with.unwrap_or(0.0);
        assert!((total / e0 - 1.0).abs() < 0.01, "{total} J of {e0} J");
    }
    assert!(left_with.is_some_and(|e| e > 0.0 && e < e0));

    let spec = uneven_kick();
    let mut one = Drum::new(&spec, 48_000.0);
    let mut two = Drum::new(&spec, 48_000.0);
    one.strike(3.0);
    two.strike(3.0);
    let x = run(&mut one, 4096, 4096);
    let y = run(&mut two, 4096, 37);
    assert!(x == y, "an uneven drum renders differently in other chunks");
}

/// What the unevenness is for: the resonant head's modes with nodal diameters, which no
/// beater touches and a perfect head keeps at rest, move on an uneven one (they have a
/// volume now, and the shell's air pushes on it).
#[test]
fn an_uneven_resonant_head_rings_in_its_other_modes() {
    // the share of the resonant head's energy in the modes led by a pure m ≥ 1, 0.2 s on
    let share = |spec: &DrumSpec| -> f64 {
        let mut d = Drum::new(spec, 48_000.0);
        d.strike(3.0);
        let _ = run(&mut d, 9_600, 512);
        let e =
            |i: usize| d.r.mass[i] * d.r.v[i] * d.r.v[i] + d.r.t0 * d.r.k0[i] * d.r.q[i] * d.r.q[i];
        let all: f64 = (0..d.r.q.len()).map(e).sum();
        let other: f64 = (0..d.r.q.len()).filter(|&i| d.r.m[i] > 0).map(e).sum();
        other / all
    };
    let mut even = kick();
    even.resonant.mmax = 4;
    let mut rough = even.clone();
    rough.resonant.uneven = vec![(0.10, 0.4), (0.08, 1.1), (0.05, 2.0)];
    rough.resonant.jmix = 14.0;
    assert_eq!(share(&even), 0.0);
    let s = share(&rough);
    assert!(
        s > 1e-4 && s < 0.5,
        "the other modes hold {s} of the head's energy"
    );
}

/// All of its harmonics at zero is a perfect head, to the bit.
#[test]
fn an_unevenness_of_zero_is_the_perfect_head_to_the_bit() {
    let mut zero = kick();
    zero.batter.uneven = vec![(0.0, 1.0), (0.0, 0.5)];
    zero.batter.jmix = 12.0;
    zero.resonant.uneven = vec![(0.0, 0.0)];
    zero.resonant.jmix = 12.0;
    let mut one = Drum::new(&kick(), 48_000.0);
    let mut two = Drum::new(&zero, 48_000.0);
    one.strike(3.0);
    two.strike(3.0);
    assert!(run(&mut one, 4096, 256) == run(&mut two, 4096, 256));
}

/// Outside numbers: the first zeros of `J_m′` (Abramowitz & Stegun, table 9.5: 1.84118,
/// 3.05424, 4.20119, 5.31755) — a rigid tube's first cross modes at `j′ c / 2π a`.
#[test]
fn the_shells_cross_modes_are_the_published_zeros() {
    for (m, want) in [(1, 1.841_18), (2, 3.054_24), (3, 4.201_19), (4, 5.317_55)] {
        assert!(
            (bessel::dzero(m) - want).abs() < 1e-5,
            "j′_{m}1 = {}",
            bessel::dzero(m)
        );
    }
}

fn cross_kick() -> DrumSpec {
    let mut s = kick();
    s.port_r = 0.0;
    s.resonant.mmax = 4;
    s.beater.r_s = 0.07;
    s.cross = 3;
    s.cross_axial = 6;
    s.cross_j = 20.0;
    s
}

/// The shell's air modes with nodal diameters keep the laws (energy, any chunking), with
/// perfect heads and with uneven ones.
#[test]
fn the_cross_modes_keep_the_energy_and_the_bits() {
    for rough in [false, true] {
        let mut spec = lossless(cross_kick());
        if rough {
            spec.resonant.uneven = vec![(0.10, 0.4), (0.08, 1.1)];
            spec.resonant.jmix = 14.0;
            spec.batter.uneven = vec![(0.05, 0.9)];
            spec.batter.jmix = 12.0;
        }
        let mut d = Drum::new(&spec, 48_000.0);
        d.strike(4.0);
        let e0 = 0.5 * spec.beater.mass * 16.0;
        let mut left_with = None;
        let (mut b, mut f) = ([0.0f32; 16], [0.0f32; 16]);
        for _ in 0..600 {
            let was_on = d.in_contact();
            d.render(&mut b, &mut f, 1.0);
            if was_on && !d.in_contact() {
                left_with = Some(e0 - d.energy());
            }
            let total = d.energy() + left_with.unwrap_or(0.0);
            assert!(
                (total / e0 - 1.0).abs() < 0.01,
                "uneven {rough}: {total} J of {e0} J"
            );
        }
        let mut one = Drum::new(&spec, 48_000.0);
        let mut two = Drum::new(&spec, 48_000.0);
        one.strike(3.0);
        two.strike(3.0);
        assert!(run(&mut one, 2048, 2048) == run(&mut two, 2048, 37));
    }
}

/// What they are for: a stroke off the centre sets the batter's (1,1) going, and through
/// the shell's air the resonant head's modes with one nodal diameter — which nothing else
/// reaches on perfect heads — move.
#[test]
fn the_air_carries_a_nodal_diameter_from_head_to_head() {
    let moved = |spec: &DrumSpec| -> f64 {
        let mut d = Drum::new(spec, 48_000.0);
        d.strike(3.0);
        let _ = run(&mut d, 9_600, 512);
        (0..d.r.q.len())
            .filter(|&i| d.r.m[i] == 1)
            .map(|i| d.r.mass[i] * d.r.v[i] * d.r.v[i] + d.r.t0 * d.r.k0[i] * d.r.q[i] * d.r.q[i])
            .sum()
    };
    let with = cross_kick();
    let mut without = cross_kick();
    without.cross = 0;
    assert_eq!(moved(&without), 0.0);
    assert!(moved(&with) > 0.0);
    // ... and a stroke on the centre leaves them at rest either way
    let mut centred = cross_kick();
    centred.beater.r_s = 0.0;
    assert!(moved(&centred) < 1e-20 * moved(&with).max(1e-300) + 1e-30);
}

/// What a head loses to the air it pushes shortens the modes that move air and leaves a
/// mode with a nodal diameter alone; and with it the energy still only falls.
#[test]
fn the_air_takes_from_the_modes_that_move_it() {
    let ring = |rad: f64| -> (f64, f64) {
        let mut spec = lossless(cross_kick());
        spec.cross = 0;
        spec.rad = [rad, rad];
        let mut d = Drum::new(&spec, 48_000.0);
        d.strike(3.0);
        let _ = run(&mut d, 2_400, 512);
        let e = |d: &Drum, m0: bool| -> f64 {
            (0..d.b.q.len())
                .filter(|&i| (d.b.m[i] == 0) == m0)
                .map(|i| {
                    d.b.mass[i] * d.b.v[i] * d.b.v[i] + d.b.t0 * d.b.k0[i] * d.b.q[i] * d.b.q[i]
                })
                .sum()
        };
        let (a0, a1) = (e(&d, true), e(&d, false));
        let mut last = d.energy();
        for _ in 0..40 {
            let _ = run(&mut d, 512, 512);
            assert!(d.energy() <= last * 1.001);
            last = d.energy();
        }
        (e(&d, true) / a0, e(&d, false) / a1)
    };
    let (m0_free, m1_free) = ring(0.0);
    let (m0, m1) = ring(3_000.0);
    assert!(
        m0 < 0.5 * m0_free,
        "the modes that move air: {m0} against {m0_free}"
    );
    // (the stretch passes a little energy between the modes: not to the percent)
    assert!(
        m1 > 0.6 * m1_free,
        "the (m ≥ 1) modes: {m1} against {m1_free}"
    );
}

/// The felt's stiffness at the first touch keeps the energy law, and makes the stroke's
/// onset sharper: more of the force above 5 kHz, in proportion.
#[test]
fn a_felt_stiff_at_the_first_touch_clicks_and_keeps_the_energy() {
    let high = |k_lin: f64| -> (f64, f64) {
        let mut spec = lossless(kick());
        spec.beater.k_lin = k_lin;
        let mut d = Drum::new(&spec, 48_000.0);
        d.strike(3.0);
        let e0 = 0.5 * spec.beater.mass * 9.0;
        let (mut b, mut f) = ([0.0f32; 1], [0.0f32; 1]);
        let mut force = Vec::new();
        while d.in_contact() && force.len() < 4_800 {
            d.render(&mut b, &mut f, 1.0);
            force.push(d.force);
            if d.in_contact() {
                assert!((d.energy() / e0 - 1.0).abs() < 0.01);
            }
        }
        // the force's second difference: what is left of it far above the pulse's own rate
        let hf: f64 = force
            .windows(3)
            .map(|w| (w[2] - 2.0 * w[1] + w[0]) * (w[2] - 2.0 * w[1] + w[0]))
            .sum();
        let all: f64 = force.iter().map(|x| x * x).sum();
        (hf, all)
    };
    let (soft_hf, soft_all) = high(0.0);
    let (hard_hf, hard_all) = high(2.0e5);
    assert!(hard_hf / hard_all > 2.0 * soft_hf / soft_all);
}

/// The glow: fed by the heads' excess of tension, so a hard stroke has it and a soft one
/// next to none (it grows far faster than the stroke), and heads that do not stretch have
/// none, to the bit.
#[test]
fn the_glow_is_the_hard_strokes_own() {
    let rendered = |v0: f64, glow: f64, stretches: bool| -> Vec<f32> {
        let mut spec = kick();
        if !stretches {
            spec.batter.eh = 0.0;
            spec.resonant.eh = 0.0;
        }
        spec.field = field::FieldSpec {
            hz: vec![3_000.0, 6_000.0],
            direct: [vec![0.0; 2], vec![0.0; 2]],
            tail: [vec![0.0; 2], vec![0.0; 2]],
            tau: [vec![0.03; 2], vec![0.03; 2]],
            glow: [vec![glow; 2], vec![glow; 2]],
            glow_pow: 2.0,
            glow_tau: 0.0,
            direct_pow: 1.0,
        };
        let mut d = Drum::new(&spec, 48_000.0);
        d.strike(v0);
        run(&mut d, 9_600, 512).0
    };
    // (the glow's energy, the drum's own)
    let both = |v0: f64| -> (f64, f64) {
        let (with, bare) = (rendered(v0, 1.0, true), rendered(v0, 0.0, true));
        let glow = with
            .iter()
            .zip(&bare)
            .map(|(a, b)| ((a - b) as f64) * ((a - b) as f64))
            .sum::<f64>();
        (
            glow,
            bare.iter().map(|x| (*x as f64) * (*x as f64)).sum::<f64>(),
        )
    };
    let ((soft, soft_drum), (hard, hard_drum)) = (both(0.05), both(0.4));
    // eight times the speed: the glow grows by far more than the drum's own sound does
    assert!(
        soft > 0.0 && hard / soft > 10.0 * hard_drum / soft_drum,
        "glow ×{}, the drum ×{}",
        hard / soft,
        hard_drum / soft_drum
    );
    assert!(rendered(3.0, 1.0, false) == rendered(3.0, 0.0, false));
}

/// An absurd stroke on an absurd head (a stick at 60 m/s on a film a hundred times too
/// stiff) stays a sound: every sample finite, and the drum comes to rest.
#[test]
fn an_absurd_stroke_stays_finite() {
    let mut spec = kick();
    spec.a = 0.15;
    spec.batter.eh = 2.0e8;
    spec.resonant.eh = 2.0e8;
    spec.batter.jmax = 70.0;
    spec.beater.mass = 0.05;
    spec.beater.k = 3.0e9;
    spec.beater.alpha = 1.5;
    let mut d = Drum::new(&spec, 48_000.0);
    d.strike(60.0);
    let (back, front) = run(&mut d, 48_000, 512);
    assert!(back.iter().chain(&front).all(|x| x.is_finite()));
    assert!(d.energy().is_finite());
}

/// The drum as one source: with two heads alike, the mode in which they move together
/// pushes no air out and keeps its ring; the one in which they breathe loses it. And the
/// energy only falls.
#[test]
fn two_heads_moving_together_push_nothing_out() {
    let mut spec = lossless(kick());
    spec.port_r = 0.0;
    spec.resonant = spec.batter.clone();
    spec.beater.r_s = 0.0;
    spec.batter.mmax = 0;
    spec.resonant.mmax = 0;
    let ring = |rad_net: f64| -> (f64, f64) {
        let mut s = spec.clone();
        s.rad_net = rad_net;
        let mut d = Drum::new(&s, 48_000.0);
        d.strike(1.0);
        let _ = run(&mut d, 4_800, 512);
        // the heads' (0,1)s together and against each other (the batter's place is into the
        // drum, the resonant head's out of it: together is the same sign)
        let parts = |d: &Drum| {
            let (b, r) = (d.b.v[0], d.r.v[0]);
            ((b + r) * (b + r), (b - r) * (b - r))
        };
        let mut together = 0.0;
        let mut against = 0.0;
        let mut last = d.energy();
        for _ in 0..400 {
            let _ = run(&mut d, 48, 48);
            let (t, a) = parts(&d);
            together += t;
            against += a;
            assert!(d.energy() <= last * 1.001);
            last = d.energy();
        }
        (together, against)
    };
    let (t0, a0) = ring(0.0);
    let (t1, a1) = ring(3_000.0);
    assert!(a1 < 0.3 * a0, "breathing: {a1} against {a0}");
    assert!(t1 > 0.7 * t0, "together: {t1} against {t0}");
}

/// A stick: a light, stiff tip on a small head. With the loss a real tip's contact has the
/// stroke is one contact, not a chatter (a lossless tip on a head cut off at its upper modes
/// bounces a dozen times: the modes that would carry the tip's push away are not there);
/// with a contact damper as large as one likes it stays a sound; and a lossless one keeps
/// the stroke's energy within a few percent.
#[test]
fn a_stiff_stick_strikes_once() {
    let tom = |mu: f64| -> DrumSpec {
        let mut s = kick();
        s.a = 0.152;
        s.depth = 0.25;
        s.port_r = 0.0;
        (s.batter.tension, s.batter.sigma, s.batter.eh) = (950.0, 0.34, 1.3e6);
        (s.resonant.tension, s.resonant.sigma, s.resonant.eh) = (2300.0, 0.35, 1.4e6);
        s.batter.jmax = 70.0;
        s.batter.mmax = 10;
        s.beater = BeaterSpec {
            mass: 0.017,
            k: 3.0e8,
            alpha: 1.7,
            mu,
            k_lin: 0.0,
            skin: 0.0,
            radius: 0.007,
            r_c0: 0.003,
            r_cmax: 0.009,
            r_s: 0.03,
            wander: 0.0,
        };
        s
    };
    for (mu, v0) in [(0.0, 1.0), (0.0, 7.0), (2.0, 1.0), (2.0, 7.0), (20.0, 7.0)] {
        let spec = tom(mu);
        let mut d = Drum::new(&spec, 48_000.0);
        d.strike(v0);
        let (mut b, mut f) = ([0.0f32; 1], [0.0f32; 1]);
        let (mut contacts, mut was, mut top) = (0, false, 0.0f32);
        for _ in 0..4_800 {
            d.render(&mut b, &mut f, 1.0);
            assert!(b[0].is_finite() && d.force.is_finite());
            top = top.max(b[0].abs());
            let on = d.force > 0.0;
            if on && !was {
                contacts += 1;
            }
            was = on;
        }
        assert!(
            mu == 0.0 || contacts <= 2,
            "mu {mu}, {v0} m/s: {contacts} contacts"
        );
        assert!(top < 1.0e6, "mu {mu}, {v0} m/s: the microphone reads {top}");
    }
    let spec = lossless(tom(0.0));
    let mut d = Drum::new(&spec, 48_000.0);
    d.strike(5.0);
    let e0 = 0.5 * spec.beater.mass * 25.0;
    let mut left_with = None;
    let (mut b, mut f) = ([0.0f32; 16], [0.0f32; 16]);
    for _ in 0..300 {
        let was_on = d.in_contact();
        d.render(&mut b, &mut f, 1.0);
        if was_on && !d.in_contact() {
            left_with = Some(e0 - d.energy());
        }
        let total = d.energy() + left_with.unwrap_or(0.0);
        assert!((total / e0 - 1.0).abs() < 0.05, "{total} J of {e0} J");
    }
}

/// A snare near a real one: a 14-inch shell, a tight batter, a thin tighter snare-side head,
/// a stick, and the wires.
fn snare(wires: bool) -> DrumSpec {
    let mut s = kick();
    s.a = 0.178;
    s.depth = 0.15;
    s.port_r = 0.0;
    (s.batter.tension, s.batter.sigma, s.batter.eh) = (3_600.0, 0.35, 1.3e6);
    (s.resonant.tension, s.resonant.sigma, s.resonant.eh) = (2_600.0, 0.12, 0.5e6);
    s.batter.jmax = 50.0;
    s.resonant.jmax = 50.0;
    s.resonant.mmax = 4;
    s.beater = BeaterSpec {
        mass: 0.017,
        k: 3.0e8,
        alpha: 1.7,
        mu: 3.0,
        k_lin: 0.0,
        skin: 0.0,
        radius: 0.007,
        r_c0: 0.003,
        r_cmax: 0.009,
        r_s: 0.02,
        wander: 0.0,
    };
    if wires {
        s.wires = wires::WireSpec {
            count: 12,
            span: 0.8,
            mass: 0.003,
            k: 80.0,
            loss: 0.05,
            press: 0.0003,
            k_c: 3.0e4,
            mu_c: 0.5,
            spread: 0.3,
            jmax: 30.0,
        };
    }
    s
}

/// The wires at rest are at rest: a snare left alone makes no sound and holds no energy
/// (they press the head, and that press is where the drum stands).
#[test]
fn a_snare_left_alone_is_silent() {
    let mut d = Drum::new(&snare(true), 48_000.0);
    assert_eq!(d.energy(), 0.0);
    // (not struck: nothing to render; strike it with nothing and it must stay still)
    d.strike(0.0);
    let (back, front) = run(&mut d, 4_800, 512);
    assert!(back.iter().chain(&front).all(|x| x.abs() < 1e-12));
    assert!(d.energy().abs() < 1e-18);
}

/// A stroke on a snare: the wires are thrown off the head and fall back on it many times
/// (the buzz is their impacts), the energy only falls once the stick has left, any chunking
/// renders the same bits, and the drum comes to rest.
#[test]
fn the_wires_buzz_and_keep_the_laws() {
    let spec = snare(true);
    let mut d = Drum::new(&spec, 48_000.0);
    d.strike(5.0);
    let (mut b, mut f) = ([0.0f32; 16], [0.0f32; 16]);
    let mut last = f64::MAX;
    let (mut flights, mut was_off) = (0, false);
    // all the wires off the head at once: their force stands at minus the whole press
    let press: f64 = -0.999 * 12.0 * 80.0 * 0.0003 * 0.7;
    for _ in 0..1_200 {
        d.render(&mut b, &mut f, 1.0);
        assert!(b.iter().chain(&f).all(|x| x.is_finite()));
        let off = d.wire < 0.5 * press;
        if off && !was_off {
            flights += 1;
        }
        was_off = off;
        if !d.in_contact() {
            assert!(
                d.energy() <= last * 1.001,
                "the energy rose: {} after {last}",
                d.energy()
            );
            last = d.energy();
        }
    }
    assert!(flights >= 3, "the wires left the head {flights} times");
    let mut one = Drum::new(&spec, 48_000.0);
    let mut two = Drum::new(&spec, 48_000.0);
    one.strike(4.0);
    two.strike(4.0);
    assert!(run(&mut one, 4_096, 4_096) == run(&mut two, 4_096, 53));
    let mut d = Drum::new(&spec, 48_000.0);
    d.strike(3.0);
    let mut n = 0;
    while d.render(&mut b, &mut f, 1.0) && n < 48_000 * 30 / 16 {
        n += 1;
    }
    assert!(!d.active(), "the snare never came to rest");
}

/// The wires load the snare-side head: with them on, the heads ring shorter (no "boing");
/// lifted off the head, the drum is the drum without wires.
#[test]
fn the_wires_damp_the_head_and_lifted_they_are_not_there() {
    let ring = |spec: &DrumSpec| -> f64 {
        let mut d = Drum::new(spec, 48_000.0);
        d.strike(4.0);
        let _ = run(&mut d, 9_600, 512);
        d.b.energy() + d.r.energy()
    };
    let (with, without) = (ring(&snare(true)), ring(&snare(false)));
    assert!(
        with < 0.7 * without,
        "with wires {with} J, without {without} J"
    );
    let mut lifted = snare(true);
    lifted.wires.press = -0.01;
    let mut a = Drum::new(&lifted, 48_000.0);
    let mut b = Drum::new(&snare(false), 48_000.0);
    a.strike(4.0);
    b.strike(4.0);
    assert!(run(&mut a, 4_800, 512) == run(&mut b, 4_800, 512));
}

/// The contact's soft skin: a slow stroke begins gently and a fast one is through it at
/// once — the click's share of the force falls more for the soft stroke than for the hard
/// one — and a lossless stroke still keeps its energy.
#[test]
fn a_skin_takes_the_click_from_the_soft_stroke() {
    let click = |skin: f64, v0: f64| -> f64 {
        let mut spec = lossless(kick());
        spec.beater.skin = skin;
        let mut d = Drum::new(&spec, 48_000.0);
        d.strike(v0);
        let e0 = 0.5 * spec.beater.mass * v0 * v0;
        let (mut b, mut f) = ([0.0f32; 1], [0.0f32; 1]);
        let mut force = Vec::new();
        while d.in_contact() && force.len() < 9_600 {
            d.render(&mut b, &mut f, 1.0);
            force.push(d.force);
            if d.in_contact() {
                assert!(
                    (d.energy() / e0 - 1.0).abs() < 0.02,
                    "skin {skin}, {v0} m/s: {} of {e0} J",
                    d.energy()
                );
            }
        }
        let hf: f64 = force
            .windows(3)
            .map(|w| (w[2] - 2.0 * w[1] + w[0]) * (w[2] - 2.0 * w[1] + w[0]))
            .sum();
        let all: f64 = force.iter().map(|x| x * x).sum();
        hf / all
    };
    let soft = click(0.0005, 0.5) / click(0.0, 0.5);
    let hard = click(0.0005, 6.0) / click(0.0, 6.0);
    assert!(
        soft < 0.5,
        "the soft stroke's click with a skin: {soft} of what it was"
    );
    assert!(soft < 0.7 * hard, "soft {soft}, hard {hard}");
}

/// Where a stroke lands is what each mode gets: strokes at the landing places differ from
/// each other (and a stroke farther from the centre gives the modes with nodal diameters
/// more), the usual place is the stroke that does not wander, to the bit, and the laws hold
/// at every one.
#[test]
fn strokes_that_wander_differ_by_where_they_land() {
    let mut spec = kick();
    let still = spec.clone();
    spec.beater.wander = 0.02;
    let render = |spec: &DrumSpec, land: usize| -> Vec<f32> {
        let mut d = Drum::new(spec, 48_000.0);
        d.strike_at(3.0, land);
        run(&mut d, 4_800, 512).0
    };
    let usual = render(&spec, 0);
    assert!(
        usual == render(&still, 0),
        "the usual place is another stroke"
    );
    assert!(
        render(&still, 3) == usual,
        "a drum whose strokes do not wander has one place"
    );
    let mut seen = vec![usual];
    for land in 1..LANDS.len() {
        let x = render(&spec, land);
        assert!(x.iter().all(|v| v.is_finite()));
        assert!(
            seen.iter().all(|y| *y != x),
            "landing place {land} is another's stroke"
        );
        seen.push(x);
    }
    // and the energy law at the farthest place
    let lossless_spec = lossless(spec);
    let mut d = Drum::new(&lossless_spec, 48_000.0);
    d.strike_at(4.0, 4);
    let e0 = 0.5 * lossless_spec.beater.mass * 16.0;
    let (mut b, mut f) = ([0.0f32; 16], [0.0f32; 16]);
    while d.in_contact() {
        d.render(&mut b, &mut f, 1.0);
        if d.in_contact() {
            assert!((d.energy() / e0 - 1.0).abs() < 0.01);
        }
    }
}
