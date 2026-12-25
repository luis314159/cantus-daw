//! Caelum's house tests: the null, the block sizes, the exact rest and its twins, the
//! latency, freeze, infinite, and every factory space stable. The measurements of the
//! reverb itself are in `caelum_tests_measure.rs`.

use super::presets;
use super::*;

pub(super) const FS: f32 = 48_000.0;

pub(super) fn noise(seed: &mut u32) -> f32 {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 17;
    *seed ^= *seed << 5;
    (*seed as f32 / u32::MAX as f32) * 2.0 - 1.0
}

/// A test signal: bursts of noise and tones with silences between.
pub(super) fn program(n: usize, seed: u32) -> (Vec<f32>, Vec<f32>) {
    let mut seed = seed.max(1);
    let mut l = vec![0.0; n];
    let mut r = vec![0.0; n];
    for i in 0..n {
        let on = (i / 9_000) % 3 != 2;
        let t = i as f32 / FS;
        if on {
            l[i] = 0.3 * noise(&mut seed) + 0.3 * math::sin(t * 440.0 * std::f32::consts::TAU);
            r[i] = 0.3 * noise(&mut seed) + 0.2 * math::sin(t * 330.0 * std::f32::consts::TAU);
        }
    }
    (l, r)
}

pub(super) fn unit(s: &CaelumSettings) -> Caelum {
    let mut c = Caelum::new(FS);
    c.set(s);
    c.reset();
    c
}

/// Run a whole signal through in blocks of `block`; `change` is applied at its sample.
pub(super) fn render(
    c: &mut Caelum,
    l: &[f32],
    r: &[f32],
    block: usize,
    key: Option<(&[f32], &[f32])>,
    change: Option<(usize, &CaelumSettings)>,
) -> (Vec<f32>, Vec<f32>) {
    let mut ol = l.to_vec();
    let mut or = r.to_vec();
    let mut pos = 0;
    while pos < l.len() {
        let mut m = block.min(l.len() - pos);
        if let Some((at, s)) = change {
            if pos == at {
                c.set(s);
            } else if pos < at && pos + m > at {
                m = at - pos;
            }
        }
        let k = key.map(|(kl, kr)| (&kl[pos..pos + m], &kr[pos..pos + m]));
        c.process(&mut ol[pos..pos + m], &mut or[pos..pos + m], k);
        pos += m;
    }
    (ol, or)
}

pub(super) fn same(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

fn heavy() -> CaelumSettings {
    CaelumSettings {
        shimmer: 0.8,
        pitch_b_level: 1.0,
        bloom_ms: 900.0,
        duck_db: 18.0,
        low_cut_hz: 150.0,
        high_cut_hz: 9_000.0,
        width: 1.4,
        mod_depth: 1.0,
        ..presets::fifth_cathedral()
    }
}

#[test]
fn mix_zero_is_a_null_to_the_bit() {
    let (l, r) = program(96_000, 3);
    for (name, s) in [
        ("defaults", CaelumSettings::default()),
        (
            "heavy at mix 0",
            CaelumSettings {
                mix: 0.0,
                ..heavy()
            },
        ),
        (
            "infinite, frozen, mix 0",
            CaelumSettings {
                mix: 0.0,
                freeze: true,
                ..presets::endless_ascent()
            },
        ),
    ] {
        let mut c = unit(&s);
        let (ol, or) = render(&mut c, &l, &r, 256, None, None);
        assert!(same(&ol, &l) && same(&or, &r), "{name}: not a null");
    }
    assert_eq!(
        CaelumSettings::default().mix,
        0.0,
        "the defaults are a null"
    );
}

#[test]
fn the_output_does_not_depend_on_the_block_size() {
    let (l, r) = program(72_000, 5);
    let (kl, kr) = program(72_000, 11);
    let moved = CaelumSettings {
        size: 0.3,
        decay_s: 2.0,
        shimmer: 0.2,
        pitch_a: -12.0,
        freeze: true,
        lines: Lines::Eight,
        ..heavy()
    };
    for (name, s, keyed) in [
        ("starting", presets::starting(), false),
        ("heavy, keyed", heavy(), true),
        ("bloom pad", presets::bloom_pad(), false),
        ("light (8 lines)", presets::light_shimmer(), false),
    ] {
        let key = keyed.then_some((&kl[..], &kr[..]));
        block_sizes_agree(name, &s, &l, &r, key, &moved);
    }
    // Infinite engaged mid-way, on a playing tail and on a dying one, its sustain moved.
    let (dl, dr) = (
        [&l[..20_000], &vec![0.0f32; 52_000][..]].concat(),
        [&r[..20_000], &vec![0.0f32; 52_000][..]].concat(),
    );
    for (name, s, sus) in [
        ("starting, engaged", presets::starting(), 1.0),
        ("heavy, engaged at sustain 40 %", heavy(), 0.4),
    ] {
        let engaged = CaelumSettings {
            infinite: true,
            sustain: sus,
            ..s
        };
        block_sizes_agree(name, &s, &l, &r, None, &engaged);
        block_sizes_agree(name, &s, &dl, &dr, None, &engaged);
        let moved = CaelumSettings {
            sustain: 0.3,
            ..engaged
        };
        block_sizes_agree(name, &engaged, &dl, &dr, None, &moved);
    }
}

fn block_sizes_agree(
    name: &str,
    s: &CaelumSettings,
    l: &[f32],
    r: &[f32],
    key: Option<(&[f32], &[f32])>,
    moved: &CaelumSettings,
) {
    {
        let mut reference: Option<(Vec<f32>, Vec<f32>)> = None;
        for block in [1usize, 37, 64, 512] {
            let mut c = unit(s);
            let out = render(&mut c, l, r, block, key, Some((30_000, moved)));
            match &reference {
                None => reference = Some(out),
                Some(want) => assert!(
                    same(&out.0, &want.0) && same(&out.1, &want.1),
                    "{name}: block {block} differs"
                ),
            }
        }
    }
}

#[test]
fn the_latency_is_zero_and_the_dry_is_not_delayed() {
    let mut c = unit(&CaelumSettings {
        mix: 0.25,
        predelay_ms: 0.0,
        ..presets::starting()
    });
    assert_eq!(c.latency(), 0);
    let mut l = vec![0.0f32; 4_800];
    let mut r = vec![0.0f32; 4_800];
    l[0] = 1.0;
    r[0] = 1.0;
    c.process(&mut l, &mut r, None);
    // The dry at unity on the first sample; the wet starts after the diffusers.
    assert_eq!(l[0], 1.0);
    let first_wet = l[1..].iter().position(|v| *v != 0.0).map(|p| p + 1);
    eprintln!("the wet starts {first_wet:?} samples in");
    assert!(first_wet.unwrap_or(0) >= 100);
}

#[test]
fn a_synced_pre_delay_is_its_note_at_the_tempo() {
    assert_eq!(sync_ms(1.0, 120.0), 500.0);
    assert!((sync_ms(0.5, 90.0) - 1000.0 / 3.0).abs() < 1e-3);
    assert_eq!(sync_ms(4.0, 60.0), input::MAX_PREDELAY_MS);
}

/// Feed, silence until it says it is at rest, then four twins agree (the engine's
/// `fx_contract` rule, here on the DSP alone): `a` keeps processing zeros (zeros out, at
/// rest throughout), `d` is skipped, `b` is reset and skipped as far, `c` is new and
/// skipped as far; music again, and all four give the same bits.
fn twins(name: &str, s: &CaelumSettings, cap_s: f32) -> usize {
    let (l, r) = program(30_000, 17);
    let mk = || unit(s);
    let (mut a, mut b, mut d) = (mk(), mk(), mk());
    for u in [&mut a, &mut b, &mut d] {
        render(u, &l, &r, 333, None, None);
    }
    let mut silent = 0usize;
    let mut tail = Vec::new();
    while !a.at_rest() {
        assert!(
            (silent as f32) < cap_s * FS,
            "{name}: not at rest after {cap_s} s of silence ({:?})",
            a.rest_blocker()
        );
        let z = vec![0.0f32; 480];
        let mut first = None;
        for u in [&mut a, &mut b, &mut d] {
            let out = render(u, &z, &z, 480, None, None);
            first.get_or_insert(out);
        }
        if let Some((ol, or)) = first {
            let pk = ol.iter().chain(&or).fold(0.0f32, |m, v| m.max(v.abs()));
            tail.push(pk);
        }
        silent += 480;
        assert_eq!(a.at_rest(), b.at_rest());
    }
    // The last block that carried anything, before the drain left only zeros.
    let last = tail
        .iter()
        .rev()
        .find(|p| **p > 0.0)
        .copied()
        .unwrap_or(0.0);
    eprintln!(
        "{name}: at rest after {:.2} s of silence; the last sound before it {:.1} dBFS",
        silent as f32 / FS,
        20.0 * math::log10(last.max(1e-30))
    );
    assert!(last < 1e-5, "{name}: the drain cut a tail at {last}");
    let k = 12_345;
    let z = vec![0.0f32; k];
    let (zl, zr) = render(&mut a, &z, &z, 100, None, None);
    assert!(
        zl.iter().chain(&zr).all(|v| *v == 0.0),
        "{name}: silence gave sound"
    );
    assert!(a.at_rest(), "{name}: silence left it not at rest");
    let total = l.len() + silent + k;
    d.skip(k);
    b.reset();
    b.skip(total);
    let mut c = mk();
    c.skip(total);
    assert!(d.at_rest() && b.at_rest() && c.at_rest(), "{name}");
    let (l2, r2) = program(40_000, 23);
    let want = render(&mut a, &l2, &r2, 512, None, None);
    for (who, u) in [("skipped", &mut d), ("reset", &mut b), ("new", &mut c)] {
        let got = render(u, &l2, &r2, 77, None, None);
        assert!(
            same(&got.0, &want.0) && same(&got.1, &want.1),
            "{name}: the {who} twin differs"
        );
    }
    silent
}

#[test]
fn it_comes_to_rest_exactly_and_its_twins_agree() {
    twins("defaults (mix 0)", &CaelumSettings::default(), 40.0);
    twins("starting", &presets::starting(), 60.0);
    twins("glass plate", &presets::glass_plate(), 30.0);
    twins("bloom pad", &presets::bloom_pad(), 60.0);
    twins("ducked vocal", &presets::ducked_vocal(), 30.0);
    twins("light (8 lines)", &presets::light_shimmer(), 40.0);
    // An infinite wash let go (Sustain 0 %: the climb carries it out) drains and rests.
    twins(
        "infinite at sustain 0",
        &CaelumSettings {
            sustain: 0.0,
            shimmer: 1.0,
            pitch_b_level: 1.0,
            ..presets::endless_ascent()
        },
        120.0,
    );
}

#[test]
fn a_new_unit_is_at_rest_even_infinite_or_frozen() {
    for s in [presets::endless_ascent(), presets::freeze_swell()] {
        let mut c = unit(&CaelumSettings { freeze: true, ..s });
        assert!(c.at_rest(), "{:?}", c.rest_blocker());
        c.skip(100_000);
        assert!(c.at_rest());
    }
}

#[test]
fn infinite_never_comes_to_rest_while_it_holds() {
    let (l, r) = program(48_000, 9);
    for s in [presets::endless_ascent(), presets::freeze_swell()] {
        let mut c = unit(&s);
        render(&mut c, &l, &r, 512, None, None);
        let z = vec![0.0f32; 48_000 * 10];
        let (ol, _) = render(&mut c, &z, &z, 512, None, None);
        assert!(!c.at_rest());
        let last = ol[ol.len() - 4_800..]
            .iter()
            .fold(0.0f32, |m, v| m.max(v.abs()));
        assert!(last > 1e-3, "infinite let go: {last}");
    }
}

/// Freeze shuts the input out: notes played into a frozen wash do not reach the wet.
#[test]
fn freeze_holds_and_lets_nothing_in() {
    let s = CaelumSettings {
        mix: 1.0,
        ..presets::freeze_swell()
    };
    let mut held = unit(&s);
    let mut fresh = unit(&s);
    let (l, r) = program(48_000, 31);
    render(&mut held, &l, &r, 256, None, None);
    render(&mut fresh, &l, &r, 256, None, None);
    let frozen = CaelumSettings { freeze: true, ..s };
    held.set(&frozen);
    fresh.set(&frozen);
    let z = vec![0.0f32; 24_000];
    render(&mut held, &z, &z, 256, None, None);
    render(&mut fresh, &z, &z, 256, None, None);
    let (nl, nr) = program(48_000, 77);
    let zz = vec![0.0f32; 48_000];
    let (hl, _) = render(&mut held, &nl, &nr, 256, None, None);
    let (fl, _) = render(&mut fresh, &zz, &zz, 256, None, None);
    // Mix 1: the output is the wet alone, and the new notes are not in it.
    let diff = hl
        .iter()
        .zip(&fl)
        .fold(0.0f32, |m, (a, b)| m.max((a - b).abs()));
    eprintln!("what new notes changed in a frozen wet: {diff:e}");
    assert_eq!(diff, 0.0);
}

#[test]
fn every_factory_space_is_stable_and_sounds() {
    let (l, r) = program(48_000 * 6, 41);
    let list = presets::factory();
    assert!(list.len() >= 10);
    for p in &list {
        let mut c = unit(&p.settings);
        let (ol, or) = render(&mut c, &l, &r, 512, None, None);
        let pk = ol.iter().chain(&or).fold(0.0f32, |m, v| m.max(v.abs()));
        let wet: f32 = ol.iter().zip(&l).map(|(a, b)| (a - b) * (a - b)).sum();
        eprintln!("{:<20} peak {:+.1} dBFS", p.name, 20.0 * math::log10(pk));
        assert!(pk.is_finite() && pk < 4.0, "{}: peak {pk}", p.name);
        assert!(wet > 1.0, "{}: makes no sound", p.name);
        assert!(p.settings.mix > 0.0);
    }
    assert_eq!(presets::starting(), list[0].settings);
}

/// Round 51: what the editor's sky is drawn from, against the sound itself. The level is the
/// wet's own RMS; the energy that comes in stops with the input; what the voices take is
/// their channels' share of the lines (two of sixteen each, by the amount), what they give
/// back is all of it with the loop's tone open and less with it narrow; nothing moves with
/// the shimmer off or the tank frozen; and it all falls to an exact zero at rest.
#[test]
fn the_meter_tells_the_tail_s_level_and_the_energy_s_traffic() {
    let base = CaelumSettings {
        size: 0.5,
        decay_s: 3.0,
        high_decay: 1.0,
        shimmer: 0.6,
        pitch_b_level: 0.5,
        shimmer_low_hz: 20.0,
        shimmer_high_hz: 20_000.0,
        mix: 1.0,
        ..CaelumSettings::default()
    };
    let n = (4.0 * FS) as usize;
    let mut seed = 77;
    let input: Vec<f32> = (0..n).map(|_| 0.1 * noise(&mut seed)).collect();
    // The unit after four seconds of noise, the last half second's readings averaged, and
    // that half second's RMS (both sides).
    let run = |s: &CaelumSettings| {
        let mut c = unit(s);
        let (mut l, mut r) = (input.clone(), input.clone());
        for (i, x) in r.iter_mut().enumerate() {
            *x *= if i % 2 == 0 { 1.0 } else { -1.0 };
        }
        let mut sum = CaelumMeter::default();
        let mut k = 0.0;
        for at in (0..n).step_by(480) {
            c.process(&mut l[at..at + 480], &mut r[at..at + 480], None);
            if at >= n - 24_000 {
                let m = c.meter();
                sum.level_db += m.level_db;
                sum.fed += m.fed;
                for v in 0..2 {
                    sum.took[v] += m.took[v];
                    sum.gave[v] += m.gave[v];
                }
                k += 1.0;
            }
        }
        let p: f32 = l[n - 24_000..]
            .iter()
            .chain(&r[n - 24_000..])
            .map(|x| x * x)
            .sum::<f32>()
            / 48_000.0;
        sum.level_db /= k;
        sum.fed /= k;
        sum.took = sum.took.map(|x| x / k);
        sum.gave = sum.gave.map(|x| x / k);
        (c, sum, 10.0 * math::log10(p))
    };

    let (mut c, m, rms) = run(&base);
    assert!(
        (m.level_db - rms).abs() < 1.0,
        "the level is the wet's: {} against {rms}",
        m.level_db
    );
    let pass = FS / c.design().mean_loop();
    // The voices take from the lines after the pass's own decay (60 dB in three seconds).
    let kept = math::powf(10f32, -6.0 / (3.0 * pass));
    let law = 0.6 * 2.0 / 16.0 * pass * kept;
    for (v, share) in [(0, 1.0), (1, 0.5)] {
        let want = law * share;
        assert!(
            (m.took[v] / want - 1.0).abs() < 0.15,
            "voice {v} takes its channels' share: {} against {want} a second",
            m.took[v]
        );
        assert!(
            (0.6..1.3).contains(&(m.gave[v] / m.took[v])),
            "and gives it back: {} of {}",
            m.gave[v],
            m.took[v]
        );
    }
    // A steady tail takes in what it loses: 60 dB in three seconds, and the energy each
    // sample spends in the all-passes and the shifters.
    let loses = 6.0 * std::f32::consts::LN_10 / 3.0;
    assert!(
        (0.6..1.6).contains(&(m.fed / loses)),
        "what comes in holds it: {} against {loses} a second",
        m.fed
    );

    // The input stops: nothing comes in, and the unit drains to an exact zero.
    let mut quiet = 0;
    while !c.at_rest() {
        let (mut l, mut r) = ([0.0; 480], [0.0; 480]);
        c.process(&mut l, &mut r, None);
        quiet += 1;
        if quiet == 200 {
            let m = c.meter();
            assert!(m.fed < 1e-3, "nothing comes in: {}", m.fed);
            assert!(m.took[0] > 0.5 * law, "the climb goes on: {m:?}");
        }
        assert!(quiet < 6_000, "it comes to rest");
    }
    let m = c.meter();
    assert_eq!((m.fed, m.took, m.gave), (0.0, [0.0; 2], [0.0; 2]));
    assert_eq!(m.level_db, -200.0);

    // A narrow tone in the loop gives back less than was taken.
    let (_, m, _) = run(&CaelumSettings {
        shimmer_high_hz: 1_500.0,
        ..base
    });
    assert!(m.gave[0] < 0.5 * m.took[0], "the tone takes: {m:?}");

    // No shimmer, no traffic; a second voice at nothing takes nothing.
    let (_, m, _) = run(&CaelumSettings {
        shimmer: 0.0,
        ..base
    });
    assert_eq!((m.took, m.gave), ([0.0; 2], [0.0; 2]));
    let (mut c, m, _) = run(&CaelumSettings {
        pitch_b_level: 0.0,
        ..base
    });
    assert_eq!((m.took[1], m.gave[1]), (0.0, 0.0));
    assert!(m.took[0] > 0.0);

    // Frozen: it takes nothing and nothing climbs, and its level holds.
    let before = c.meter().level_db;
    c.set(&CaelumSettings {
        freeze: true,
        ..base
    });
    for at in (0..n / 2).step_by(480) {
        let (mut l, mut r) = (input[at..at + 480].to_vec(), input[at..at + 480].to_vec());
        c.process(&mut l, &mut r, None);
    }
    let m = c.meter();
    assert!(
        m.fed < 1e-3 && m.took[0] < 1e-3 && m.took[1] < 1e-3,
        "{m:?}"
    );
    assert!((m.level_db - before).abs() < 3.0, "{} {before}", m.level_db);
}
