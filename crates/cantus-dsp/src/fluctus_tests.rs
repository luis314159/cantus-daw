use super::*;

const SR: f32 = 48_000.0;

fn noise(n: usize, seed: u32) -> Vec<f32> {
    let mut s = seed | 1;
    (0..n)
        .map(|_| {
            s ^= s << 13;
            s ^= s >> 17;
            s ^= s << 5;
            (s as f32 / u32::MAX as f32 * 2.0 - 1.0) * 0.3
        })
        .collect()
}

fn same(a: &[f32], b: &[f32]) -> bool {
    a.len() == b.len() && a.iter().zip(b).all(|(x, y)| x.to_bits() == y.to_bits())
}

fn unit(s: &FluctusSettings) -> Fluctus {
    let mut f = Fluctus::new(SR, holds);
    f.set(s);
    f.reset();
    f
}

fn playing(samples: i64) -> Transport {
    Transport {
        playing: true,
        tempo_bpm: 128.0,
        samples,
    }
}

fn drive(
    f: &mut Fluctus,
    l: &mut [f32],
    r: &mut [f32],
    start: i64,
    mut split: impl FnMut() -> usize,
) {
    let n = l.len();
    let mut at = 0;
    while at < n {
        let b = split().clamp(1, n - at);
        f.set_transport(&playing(start + at as i64));
        f.process(&mut l[at..at + b], &mut r[at..at + b]);
        at += b;
    }
}

fn pump(depth: f32, smooth: f32) -> FluctusSettings {
    FluctusSettings {
        depth,
        smooth_ms: smooth,
        ..FluctusSettings::default()
    }
}

fn point(x: f32, y: f32) -> Option<CurvePoint> {
    Some(CurvePoint {
        x,
        y,
        tension: 0.0,
        shape: 0,
    })
}

#[test]
fn at_depth_zero_it_is_a_wire() {
    let x = noise(20_000, 1);
    let (mut l, mut r) = (x.clone(), x.clone());
    drive(&mut unit(&pump(0.0, 5.0)), &mut l, &mut r, 0, || 333);
    assert!(same(&l, &x) && same(&r, &x));
    let (mut l, mut r) = (x.clone(), x.clone());
    unit(&FluctusSettings::default()).process(&mut l, &mut r);
    assert!(same(&l, &x) && same(&r, &x), "the defaults");
}

#[test]
fn the_curve_is_read_between_its_points_and_wraps() {
    let mut pts = [None; POINTS];
    pts[3] = point(0.75, 0.0);
    pts[0] = point(0.25, 1.0);
    let c = Curve::new(&pts, linear);
    assert_eq!(c.points()[0].x, 0.25, "sorted by place");
    assert_eq!(c.at(0.25), 1.0);
    assert!((c.at(0.5) - 0.5).abs() < 1e-6);
    assert_eq!(c.at(0.75), 0.0);
    // From 0.75 the curve runs to 0.25 a cycle on: 0 → 1 over half a cycle.
    assert!((c.at(0.0) - 0.5).abs() < 1e-6);
    assert!((c.at(0.875) - 0.25).abs() < 1e-6);
    assert_eq!(
        Curve::new(&[None; POINTS], linear).at(0.3),
        1.0,
        "no point: full"
    );
}

/// The pump at full depth, no smoothing: the level is nothing on each beat and full from
/// half way, every beat of the song.
#[test]
fn the_pump_ducks_on_every_beat_of_the_song() {
    let s = pump(1.0, 0.0);
    let beat = (60.0 / 128.0 * SR) as usize;
    let mut l = vec![1.0f32; 4 * beat];
    let mut r = l.clone();
    drive(&mut unit(&s), &mut l, &mut r, 0, || 512);
    for b in 0..4 {
        assert!(
            l[b * beat + 1] < 0.01,
            "beat {b} starts ducked: {}",
            l[b * beat + 1]
        );
        assert!(
            (l[b * beat + beat * 3 / 4] - 1.0).abs() < 1e-6,
            "beat {b} recovers"
        );
    }
}

#[test]
fn smoothing_takes_the_click_out_of_the_wrap() {
    let beat = (60.0 / 128.0 * SR) as usize;
    let jump = |smooth: f32| {
        let mut l = vec![1.0f32; 2 * beat];
        let mut r = l.clone();
        drive(&mut unit(&pump(1.0, smooth)), &mut l, &mut r, 0, || 512);
        l.windows(2)
            .map(|w| (w[1] - w[0]).abs())
            .fold(0.0f32, f32::max)
    };
    assert!(jump(0.0) > 0.9, "without smoothing the wrap is a step");
    assert!(jump(2.0) < 0.02, "2 ms takes it out");
}

#[test]
fn it_is_the_same_at_every_split() {
    let s = FluctusSettings {
        depth: 0.9,
        beats: 0.25,
        offset: 0.3,
        smooth_ms: 4.0,
        out_db: -2.0,
        ..FluctusSettings::default()
    };
    let x = noise(30_000, 4);
    let (mut la, mut ra) = (x.clone(), x.clone());
    drive(&mut unit(&s), &mut la, &mut ra, 0, || 512);
    let mut k = 0usize;
    let (mut lb, mut rb) = (x.clone(), x.clone());
    drive(&mut unit(&s), &mut lb, &mut rb, 0, || {
        k += 1;
        [1, 7, 64, 4096, 129][k % 5]
    });
    assert!(same(&la, &lb) && same(&ra, &rb));
}

#[test]
fn skipping_is_processing_silence() {
    let mut a = unit(&pump(1.0, 10.0));
    assert!(a.at_rest());
    let mut b = a.clone();
    let (mut zl, mut zr) = (vec![0.0f32; 7_777], vec![0.0f32; 7_777]);
    a.process(&mut zl, &mut zr);
    assert!(zl.iter().chain(&zr).all(|v| v.to_bits() == 0));
    b.skip(7_777);
    let y = noise(9_000, 9);
    let (mut la, mut ra) = (y.clone(), y.clone());
    let (mut lb, mut rb) = (y.clone(), y);
    a.process(&mut la, &mut ra);
    b.process(&mut lb, &mut rb);
    assert!(same(&la, &lb) && same(&ra, &rb));
}

/// The automation's shapes as far as these tests need them: a hold (2) stays, the rest
/// run straight.
fn holds(shape: u8, _tension: f32, u: f32) -> f32 {
    if shape == 2 {
        0.0
    } else {
        u
    }
}

/// A render that starts at bar 5 — mid-cycle for a dotted quarter — with smoothing on and a
/// held curve: once the full render's glide has landed, the two are the same bits from the
/// first sample (the level starts on the curve, not gliding from phase 0).
#[test]
fn a_render_from_bar_five_mid_cycle_is_the_full_render_to_the_bit() {
    let bar5 = (16.0 * 60.0 / 128.0 * f64::from(SR)).round() as usize;
    let mut pts = [None; POINTS];
    pts[0] = Some(CurvePoint {
        x: 0.0,
        y: 0.2,
        tension: 0.0,
        shape: 2,
    });
    pts[1] = Some(CurvePoint {
        x: 0.4,
        y: 1.0,
        tension: 0.0,
        shape: 2,
    });
    let s = FluctusSettings {
        depth: 1.0,
        beats: 1.5,
        smooth_ms: 2.0,
        points: pts,
        ..FluctusSettings::default()
    };
    let x = noise(bar5 + 20_000, 7);
    let (mut lf, mut rf) = (x.clone(), x.clone());
    drive(&mut unit(&s), &mut lf, &mut rf, 0, || 480);
    let (mut lp, mut rp) = (x[bar5..].to_vec(), x[bar5..].to_vec());
    drive(&mut unit(&s), &mut lp, &mut rp, bar5 as i64, || 256);
    if let Some(i) = (0..lp.len()).find(|&i| lf[bar5 + i].to_bits() != lp[i].to_bits()) {
        panic!("first difference at {i}: {} vs {}", lf[bar5 + i], lp[i]);
    }
    assert!(same(&rf[bar5..], &rp));
}

#[test]
fn playback_from_mid_cycle_starts_on_the_curve() {
    let s = pump(1.0, 2.0);
    let mut live = unit(&s);
    // Two beats in (mid-cycle of a 1/1 length) after a while stopped.
    let mut s1 = s;
    s1.beats = 4.0;
    live.set(&s1);
    for _ in 0..20 {
        let (mut l, mut r) = (vec![0.0f32; 480], vec![0.0f32; 480]);
        live.set_transport(&Transport {
            playing: false,
            tempo_bpm: 128.0,
            samples: 0,
        });
        live.process(&mut l, &mut r);
    }
    let beat = (60.0 / 128.0 * f64::from(SR)).round() as i64;
    let mut l = vec![1.0f32; 64];
    let mut r = l.clone();
    drive(&mut live, &mut l, &mut r, 2 * beat, || 64);
    // At half the cycle the pump is held open: full at once, no glide up from the duck.
    assert_eq!(l[0], 1.0);
}

/// r51 (ADR 0196): a cycle a note or a hit starts again: full depth, no smoothing, the level
/// nothing at the cycle's start and rising in a line to full by its middle.
fn retrig(trigger: Trigger) -> FluctusSettings {
    let mut points = [None; POINTS];
    points[0] = point(0.0, 0.0);
    points[1] = point(0.5, 1.0);
    FluctusSettings {
        depth: 1.0,
        smooth_ms: 0.0,
        points,
        trigger,
        ..FluctusSettings::default()
    }
}

/// A steady input through `f` in blocks of `sizes` (cycled), `before` called with each
/// block's start and length first; the left channel out.
fn steady(
    f: &mut Fluctus,
    n: usize,
    sizes: &[usize],
    key: Option<&[f32]>,
    mut before: impl FnMut(&mut Fluctus, usize, usize),
) -> Vec<f32> {
    let (mut l, mut r) = (vec![1.0f32; n], vec![1.0f32; n]);
    let (mut at, mut k) = (0, 0);
    while at < n {
        let b = sizes[k % sizes.len()].clamp(1, n - at);
        k += 1;
        f.set_transport(&playing(at as i64));
        before(f, at, b);
        let kk = key.map(|x| (&x[at..at + b], &x[at..at + b]));
        f.process_keyed(&mut l[at..at + b], &mut r[at..at + b], kk);
        at += b;
    }
    l
}

/// r51 (ADR 0196): *Sync* is the unit as it was — at its defaults every sample passes
/// untouched, to the bit.
#[test]
fn sync_at_its_defaults_touches_no_sample() {
    let x = noise(20_000, 3);
    let s = FluctusSettings {
        trigger: Trigger::Sync,
        ..FluctusSettings::default()
    };
    let (mut l, mut r) = (x.clone(), x.clone());
    drive(&mut unit(&s), &mut l, &mut r, 0, || 333);
    assert!(same(&l, &x) && same(&r, &x));
}

/// r51 (ADR 0196): *Notes* starts the cycle on the note's own sample — not one before —
/// whatever the blocks, to the bit.
#[test]
fn a_note_starts_the_cycle_on_its_own_sample() {
    let n = 12_000;
    let notes = [1_000usize, 7_777];
    let render = |sizes: &[usize]| {
        steady(
            &mut unit(&retrig(Trigger::Notes)),
            n,
            sizes,
            None,
            |f, at, b| {
                for &t in &notes {
                    if t >= at && t < at + b {
                        f.note_on(t - at);
                    }
                }
            },
        )
    };
    let a = render(&[512]);
    for &t in &notes {
        assert_eq!(a[t], 0.0, "the cycle starts on the note's sample {t}");
        assert!(a[t - 1] > 0.05, "and not before it ({})", a[t - 1]);
    }
    for sizes in [&[1usize, 7, 333][..], &[4096]] {
        assert!(same(&render(sizes), &a), "{sizes:?}");
    }
}

/// r51 (ADR 0196): *Audio* starts the cycle within a few samples of a hit's rise in the
/// key, once (60 ms deaf after it), whatever the blocks, to the bit.
#[test]
fn a_hit_in_the_key_starts_the_cycle_where_it_rises() {
    let n = 24_000;
    let mut key = vec![0.0f32; n];
    for (i, v) in key.iter_mut().enumerate().take(9_400).skip(9_000) {
        *v = if (i / 12) % 2 == 0 { 0.8 } else { -0.8 };
    }
    let render = |sizes: &[usize]| {
        steady(
            &mut unit(&retrig(Trigger::Audio)),
            n,
            sizes,
            Some(&key[..]),
            |_, _, _| {},
        )
    };
    let a = render(&[512]);
    let start = (8_000..12_000)
        .find(|&i| a[i] == 0.0)
        .expect("the cycle starts at the hit");
    assert!(
        (9_000..9_010).contains(&start),
        "on the hit's rise: {start}"
    );
    assert!(
        a[start + 1..12_000].iter().all(|v| *v > 0.0),
        "one start for one hit"
    );
    for sizes in [&[1usize, 7, 333][..], &[4096]] {
        assert!(same(&render(sizes), &a), "{sizes:?}");
    }
    // Under the threshold, nothing starts it: the cycle runs on from the start.
    let mut quiet = key.clone();
    quiet.iter_mut().for_each(|v| *v *= 0.01);
    let q = steady(
        &mut unit(&retrig(Trigger::Audio)),
        n,
        &[512],
        Some(&quiet[..]),
        |_, _, _| {},
    );
    assert!(
        q[8_000..12_000].iter().all(|v| *v > 0.0),
        "a whisper starts nothing"
    );
}

/// r51 polish (ADR 0196 §4 as amended, ADR 0192): a retriggered cycle runs while it
/// sounds and parks after a whole cycle of silence — at rest, as a new unit is.
#[test]
fn a_retriggered_cycle_rests_after_a_cycle_of_silence() {
    for trigger in [Trigger::Notes, Trigger::Audio] {
        let mut f = unit(&retrig(trigger));
        assert!(f.at_rest(), "{trigger:?}: a new unit waits at its start");
        // Sounding: it runs, not at rest.
        let _ = steady(&mut f, 3_000, &[512], None, |f, at, _| {
            if at == 0 {
                f.note_on(10);
            }
        });
        assert!(!f.at_rest(), "{trigger:?}: sounding, it runs");
        // A cycle (one beat at 128 BPM: 22 500 samples) of silence, less a little: still
        // running; then over the cycle: parked and at rest.
        let mut quiet = |f: &mut Fluctus, n: usize| {
            let (mut l, mut r) = (vec![0.0f32; n], vec![0.0f32; n]);
            f.set_transport(&playing(0));
            f.process(&mut l, &mut r);
            assert!(l.iter().chain(&r).all(|v| *v == 0.0));
        };
        quiet(&mut f, 22_000);
        assert!(!f.at_rest(), "{trigger:?}: not yet a whole cycle");
        quiet(&mut f, 1_000);
        assert!(f.at_rest(), "{trigger:?}: {:?}", f.rest_blocker());
        quiet(&mut f, 5_000);
        assert!(f.at_rest(), "{trigger:?}: silence leaves it at rest");
    }
    assert!(unit(&FluctusSettings::default()).at_rest());
}

/// r51 polish: at rest a retriggered unit is as good as new, and skipping its silence is
/// processing it — to the bit, for notes and for sound that comes back without one.
#[test]
fn a_parked_cycle_is_a_new_one_and_skipping_is_silence() {
    for trigger in [Trigger::Notes, Trigger::Audio] {
        let s = retrig(trigger);
        let mut a = unit(&s);
        let history = noise(9_000, 7);
        let (mut l, mut r) = (history.clone(), history.clone());
        a.note_on(300);
        a.process(&mut l, &mut r);
        let (mut l, mut r) = (vec![0.0f32; 30_000], vec![0.0f32; 30_000]);
        a.process(&mut l, &mut r);
        assert!(a.at_rest(), "{trigger:?}: {:?}", a.rest_blocker());
        let mut d = a.clone();
        d.skip(4_321);
        let (mut l, mut r) = (vec![0.0f32; 4_321], vec![0.0f32; 4_321]);
        a.process(&mut l, &mut r);
        let mut c = unit(&s);
        c.skip(43_321);
        let back = noise(20_000, 11);
        let render = |f: &mut Fluctus| {
            let (mut l, mut r) = (back.clone(), back.clone());
            let mut at = 0;
            while at < l.len() {
                let b = 333.min(l.len() - at);
                if (at..at + b).contains(&6_000) {
                    f.note_on(6_000 - at);
                }
                f.process(&mut l[at..at + b], &mut r[at..at + b]);
                at += b;
            }
            l
        };
        let out = render(&mut a);
        assert!(same(&out, &render(&mut d)), "{trigger:?}: skipped");
        assert!(same(&out, &render(&mut c)), "{trigger:?}: new");
    }
}

/// r51 polish: a gap shorter than a cycle parks nothing — the cycle runs on through it
/// as it always did (the level after the gap is the curve's where the cycle has run to).
#[test]
fn a_short_gap_keeps_the_cycle_running() {
    let n = 30_000;
    let render = |gap: bool| {
        let mut f = unit(&retrig(Trigger::Notes));
        let (mut l, mut r) = (vec![1.0f32; n], vec![1.0f32; n]);
        if gap {
            l[2_000..12_000].fill(0.0);
            r[2_000..12_000].fill(0.0);
        }
        f.note_on(0);
        f.process(&mut l, &mut r);
        l
    };
    let (open, gapped) = (render(false), render(true));
    assert!(same(&open[12_000..], &gapped[12_000..]));
    assert!(gapped[2_000..12_000].iter().all(|v| *v == 0.0));
}

/// r51 polish: more notes in one block than the old list held (32) each start the cycle
/// on its own sample, whatever the blocks — nothing dropped, nothing allocated (a bit per
/// sample); a chord's notes on one sample are one start; a note past the block plays on
/// its last bit and panics nothing.
#[test]
fn any_number_of_notes_in_a_block_start_the_cycle() {
    let n = 8_192;
    // 100 notes, 40 to 80 samples apart, three on each sample (a chord).
    let mut notes = Vec::new();
    let mut t = 37usize;
    for i in 0..100 {
        notes.push(t);
        t += 40 + (i * 13) % 41;
    }
    let render = |sizes: &[usize]| {
        steady(
            &mut unit(&retrig(Trigger::Notes)),
            n,
            sizes,
            None,
            |f, at, b| {
                for &t in &notes {
                    if t >= at && t < at + b {
                        for _ in 0..3 {
                            f.note_on(t - at);
                        }
                    }
                }
            },
        )
    };
    let a = render(&[8_192]);
    for &t in &notes {
        assert_eq!(a[t], 0.0, "the note at {t} starts the cycle");
        assert!(a[t - 1] > 0.0, "and not before it");
    }
    for sizes in [&[1usize, 7, 333][..], &[512], &[4096]] {
        assert!(same(&render(sizes), &a), "{sizes:?}");
    }
    let mut f = unit(&retrig(Trigger::Notes));
    f.note_on(MAX_FRAMES * 3);
    let (mut l, mut r) = (vec![1.0f32; 64], vec![1.0f32; 64]);
    f.process(&mut l, &mut r);
    assert!(l.iter().all(|v| v.is_finite()));
}
