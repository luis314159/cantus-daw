//! The sky's accounts: they add up to what is measured, climb by the real intervals, stop
//! when the voices take nothing, keep the clock over a pause, and rest.

use super::*;
use cantus_core::EffectKind;

fn spec(kv: &[(&str, f32)]) -> EffectSpec {
    let mut s = cantus_core::starting::starting_spec(EffectKind::Shimmer);
    for (k, v) in kv {
        s.set(k, *v).unwrap();
    }
    s
}

fn reading(level_db: f32, fed: f32, took: [f32; 2]) -> Reading {
    Reading {
        seen: true,
        level_db,
        fed,
        took,
        gave: took,
        ..Reading::default()
    }
}

/// The whole of row `j`, dBFS.
fn whole(t: &Tail) -> f32 {
    10.0 * math::log10(t.at.iter().sum::<f32>())
}

#[test]
fn what_climbs_goes_by_the_voices_intervals_and_the_whole_is_what_was_measured() {
    let sp = spec(&[("pa", 7.0), ("pb", -12.0), ("pblvl", 0.5)]);
    let mut rs = vec![reading(-20.0, 400.0, [0.5, 0.25]); 15];
    rs.extend(vec![reading(-20.0, 0.0, [0.5, 0.25]); 90]);
    let mut t = Tail::default();
    t.seed(&rs, &sp);
    assert_eq!(t.len(), 105);
    assert!(whole(&t).abs() < 1e-3, "the shares add up");
    // Three seconds at 0.75 taken a second leave exp(−2.25) of the sound where it was.
    let stayed = t.at[REACH as usize];
    // (1 × 7 − … never lands back on 0 in so few steps: 12 fifths down 7 octaves.)
    assert!(
        (stayed / math::exp(-2.25f32) - 1.0).abs() < 0.05,
        "what the voices took left its pitch: {stayed}"
    );
    for (st, want) in [
        (7, true),
        (14, true),
        (-12, true),
        (-5, true),
        (12, false),
        (1, false),
    ] {
        assert_eq!(t.peak(st) > 0.0, want, "{st} st");
    }
    assert!(t.width(104, 0) < t.width(20, 0));
    assert!((t.width(10, 0) - width_of(-20.0)).abs() < 0.02);
}

#[test]
fn nothing_climbs_when_the_voices_take_nothing() {
    let sp = spec(&[("freeze", 1.0)]);
    let mut t = Tail::default();
    t.seed(&vec![reading(-20.0, 0.0, [0.0; 2]); 200], &sp);
    assert!((-REACH..=REACH).all(|st| (t.peak(st) > 0.0) == (st == 0)));
    assert_eq!(climb_rate(&sp, &t.tank(&sp, 48_000.0)), 0.0);
    // And a tone that gives nothing back lets nothing arrive.
    let sp = spec(&[]);
    let mut r = reading(-20.0, 0.0, [0.5, 0.0]);
    r.gave = [0.0; 2];
    t.seed(&vec![r; 200], &sp);
    assert_eq!(t.peak(12), 0.0);
}

#[test]
fn it_rests_in_silence_and_the_pause_comes_back_dark() {
    let sp = spec(&[]);
    let mut t = Tail::default();
    let mut now = 10.0;
    let mut say = |t: &mut Tail, level: f32, frames: usize, now: &mut f64| {
        for i in 0..frames {
            *now += 1.0 / 60.0;
            // The meter never repeats itself while blocks run.
            t.hear(
                &reading(level + (i % 7) as f32 * 1e-3, 1.0, [0.5, 0.0]),
                &sp,
                *now,
            );
        }
    };
    say(&mut t, -20.0, 60, &mut now);
    assert!(t.live());
    assert!(
        (29..=31).contains(&t.len()),
        "a second is thirty rows: {}",
        t.len()
    );
    // Under the glass's floor: held, whatever the blocks say.
    say(&mut t, -90.0, 60, &mut now);
    let held = t.len();
    assert!(!t.live() && held <= 31);
    // A telemetry that stops moving (the song stopped, the device closed) holds too.
    let same = reading(-20.0, 1.0, [0.5, 0.0]);
    for _ in 0..60 {
        now += 1.0 / 60.0;
        t.hear(&same, &sp, now);
    }
    assert!(!t.live());
    // Sound again: the silence between is there, dark.
    let before = t.len();
    say(&mut t, -20.0, 30, &mut now);
    assert!(t.live() && t.len() > before + 15);
    let dark = (0..t.len()).filter(|j| t.width(*j, 0) == 0.0).count();
    // The second under the floor, and what was left of the next once the meter was stale.
    assert!((45..=60).contains(&dark), "the pauses' rows: {dark}");
    assert!(t.width(t.len() - 1, 0) > 0.0);
}

#[test]
fn the_lanes_are_the_voices_steps() {
    let named = |kv: &[(&str, f32)]| {
        let l = Lanes::of(&spec(kv));
        (
            l.named().iter().map(|n| n.0).collect::<Vec<_>>(),
            l.lo,
            l.hi,
        )
    };
    assert_eq!(named(&[]), (vec![0, 12, 24, 36, 48], 0, 48));
    assert_eq!(named(&[("pa", 7.0)]), (vec![0, 7, 14, 21, 28], 0, 28));
    assert_eq!(named(&[("pa", 36.0)]), (vec![0, 36, 72], 0, 72));
    assert_eq!(
        named(&[("pa", -12.0)]),
        (vec![0, -12, -24, -36, -48], -48, 0)
    );
    assert_eq!(named(&[("pa", 0.0)]), (vec![0, 12, 24, 36, 48], 0, 48));
    let l = Lanes::of(&spec(&[("pblvl", 0.8)]));
    assert_eq!(l.named().len(), 9);
    assert!(l.second(7) && l.second(19) && !l.second(24) && !l.second(0));
    assert_eq!(l.voices, [Some(12), Some(7)]);
}

/// The tank worked out here is the one the engine reports.
#[test]
fn the_tank_as_set_is_the_engine_s() {
    use cantus_engine::fx::caelum::{t as tel, Unit};
    use cantus_engine::FxUnit as _;
    let sp = spec(&[("size", 0.3), ("ldec", 2.0), ("lines", 0.0)]);
    let mut u = Unit::new(48_000.0);
    u.configure(&sp);
    u.reset();
    u.process(&mut [0.0; 64], &mut [0.0; 64], None);
    let out = u.telemetry();
    let t = Tail::default().tank(&sp, 48_000.0);
    assert_eq!(t.achieved[..], out[tel::ACHIEVED..tel::ACHIEVED + 8]);
    assert!((t.line_ms - out[tel::LINE]).abs() < 0.01);
}
