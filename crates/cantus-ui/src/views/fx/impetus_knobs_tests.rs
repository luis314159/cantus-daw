//! The glass held to the unit's own law: lime for what is added and violet for what is taken
//! whichever knob does it, the times' marks where the times are, both windows on scales that
//! hold them, the last three seconds in their places at any frame rate, and at rest nothing
//! old left.

use super::glass::{self, Scale};
use super::hit::{sample_of, HIT_RATE, POINTS, SPAN_MS};
use super::*;
use cantus_dsp::dynfx_meter::{col_wrap, COL_AT};
use cantus_dsp::impetus::{COL_KEPT, COL_READINGS};
use egui::{pos2, Color32};

fn with(attack: f32, sustain: f32, speed_ms: f32, length_ms: f32) -> ImpetusSettings {
    ImpetusSettings {
        attack,
        sustain,
        speed_ms,
        length_ms,
        ..ImpetusSettings::default()
    }
}

fn struck(is: &ImpetusSettings) -> Hit {
    let mut hit = Hit::default();
    hit.follow(is);
    hit
}

/// The board's window at 100 %, and its paint.
fn board() -> (Map, ImpetusInk) {
    let body = Rect::from_min_size(pos2(0.0, 28.0), vec2(1000.0, 588.0));
    let slate = &IMPETUS_ROOMS[0];
    (Map::of(body), ImpetusPal::between(slate, slate, 0.0, false))
}

/// The vertices `paint` leaves, and their inks.
fn painted(paint: impl Fn(&mut Brush, &Style)) -> Vec<(Pos2, Color32)> {
    let ctx = egui::Context::default();
    crate::design::install_fonts(&ctx);
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1000.0, 640.0))),
        ..Default::default()
    };
    let s = Style::current();
    let mut out = ctx.run_ui(input, |ui| with_brush(ui.painter(), |b| paint(b, &s)));
    out.textures_delta.clear();
    fn walk(shape: &egui::Shape, out: &mut Vec<(Pos2, Color32)>) {
        match shape {
            egui::Shape::Mesh(m) => out.extend(m.vertices.iter().map(|v| (v.pos, v.color))),
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut seen = Vec::new();
    for c in &out.shapes {
        walk(&c.shape, &mut seen);
    }
    seen
}

/// `c` is `ink`, as strong or as faint as it may be.
fn of(c: Color32, ink: Color32) -> bool {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    let near = |x: u8, y: u8| x.abs_diff(y) <= 6;
    a > 40 && near(r, ink.r()) && near(g, ink.g()) && near(b, ink.b())
}

/// The runs the glass fills on `hit`, and which of them it calls added: the ones with a
/// gain in them (where nothing changes there is no area). The first points are the silence
/// before the strike.
fn changed(hit: &Hit) -> Vec<(std::ops::Range<usize>, bool)> {
    let mut runs = Vec::new();
    let added = |i: usize| hit.shaped[i + 4] >= hit.level[i + 4];
    glass::changes(POINTS - 4, added, |r, more| {
        let gains = &hit.gain[r.start + 4..r.end + 4];
        if gains.iter().any(|g| g.abs() > 0.05) {
            runs.push((r, more));
        }
    });
    runs
}

#[test]
fn lime_is_what_is_added_and_violet_what_is_taken_on_either_knob() {
    // A knob each time, up and down.
    for (is, first) in [
        (with(0.8, 0.0, 10.0, 220.0), true),
        (with(-0.8, 0.0, 10.0, 220.0), false),
        (with(0.0, 0.8, 10.0, 220.0), true),
        (with(0.0, -0.8, 10.0, 220.0), false),
    ] {
        let hit = struck(&is);
        let runs = changed(&hit);
        assert_eq!(runs.len(), 1, "{is:?}: {runs:?}");
        assert_eq!(runs[0].1, first, "{is:?}: {runs:?}");
    }
    // Both at once: the strike lifted in lime, then the tail let down in violet.
    let hit = struck(&with(0.6, -0.4, 10.0, 220.0));
    let runs = changed(&hit);
    assert_eq!(runs.len(), 2, "{runs:?}");
    assert!(runs[0].1 && !runs[1].1, "{runs:?}");
    assert_eq!(runs[0].0.end - 1, runs[1].0.start, "no gap between them");

    // And as painted: over the gain's zero in lime, under it in violet.
    let (m, p) = board();
    let line = |db: f32| [pos2(100.0, 250.0 - db), pos2(300.0, 250.0 - db)];
    let up = painted(|b, _| glass::gains(b, &m, &p, &line(9.0), &line(0.0)));
    assert!(up.len() >= 4 && up.iter().all(|v| of(v.1, p.lime)));
    assert!(up.iter().all(|v| v.0.y <= 250.1));
    let down = painted(|b, _| glass::gains(b, &m, &p, &line(0.0), &line(-9.0)));
    assert!(down.len() >= 4 && down.iter().all(|v| of(v.1, p.violet)));
    assert!(down.iter().all(|v| v.0.y >= 249.9));
}

/// The numbers written on the glass are the ones measured on the drawn strike.
#[test]
fn the_decibels_written_are_the_strikes_own() {
    let peak = |v: &[f32]| v.iter().fold(0.0f32, |a, x| a.max(*x));
    for is in [
        with(0.6, -0.4, 10.0, 220.0),
        with(-1.0, 1.0, 3.0, 800.0),
        with(0.3, 0.0, 50.0, 20.0),
    ] {
        let hit = struck(&is);
        let rise = 20.0 * (peak(&hit.shaped) / peak(&hit.level)).log10();
        // (The points are some of the samples: the peak itself may fall between two.)
        assert!(
            (rise - hit.rise).abs() < 0.4,
            "{is:?}: {rise}, {}",
            hit.rise
        );
        let tail = &hit.gain[90..];
        assert!(tail.contains(&hit.tail), "{is:?}: {}", hit.tail);
        let past = |v: &f32| {
            if is.sustain < 0.0 {
                *v >= hit.tail
            } else {
                *v <= hit.tail
            }
        };
        assert!(tail.iter().all(past), "{is:?}: the extreme of the tail");
    }
    let idle = struck(&with(0.0, 0.0, 10.0, 220.0));
    assert_eq!(idle.level, idle.shaped, "at 0 % the two lines are one");
    assert_eq!((idle.rise, idle.tail, idle.reach()), (0.0, 0.0, 0.0));
}

#[test]
fn speed_and_length_are_marked_at_their_values() {
    // The axis: a square root of the time, the board's own places, held at its end.
    for (ms, x) in [
        (0.0, 85.0),
        (10.0, 145.7),
        (50.0, 220.8),
        (100.0, 277.0),
        (200.0, 356.5),
        (400.0, 469.0),
        (1_000.0, 469.0),
    ] {
        assert!((glass::x_of(ms) - x).abs() < 0.06, "{ms} ms");
    }
    // The picture's points are on the same axis as the marks.
    for k in [0, 60, 120, 240] {
        let ms = sample_of(k) as f32 / HIT_RATE * 1_000.0;
        let x = 85.0 + 384.0 * k as f32 / (POINTS - 1) as f32;
        assert!(ms <= SPAN_MS && (glass::x_of(ms) - x).abs() < 1.0, "{k}");
    }
    let (m, p) = board();
    for (speed, length) in [(1.0, 220.0), (10.0, 90.0), (50.0, 1_000.0)] {
        // Attack adds (lime), Sustain takes (violet): each mark in its knob's colour.
        let is = with(0.5, -0.5, speed, length);
        let seen = painted(|b, s| glass::marks(b, s, &m, &p, &is));
        for (ms, ink) in [(speed, p.lime), (length, p.violet)] {
            let x = m.p(glass::x_of(ms), 0.0).x;
            let of_it: Vec<Pos2> = seen.iter().filter(|v| of(v.1, ink)).map(|v| v.0).collect();
            assert!(!of_it.is_empty(), "{ms} ms: no mark");
            for at in of_it {
                assert!(
                    (at.x - x).abs() < 6.0,
                    "{ms} ms: its mark at {at:?}, not {x}"
                );
            }
        }
    }
}

#[test]
fn both_windows_read_on_one_scale_that_holds_them() {
    let quiet = struck(&with(0.0, 0.0, 10.0, 220.0));
    let mut reel = Reel::default();
    let scale = Scale::of(&quiet, &reel, 281);
    assert_eq!(
        (scale.full, scale.range),
        (1.06, 6.0),
        "full scale at least"
    );
    // A loud second in the live window moves both.
    let mut tel = [0.0f32; 64];
    tell(&mut tel, 1, |_| [0.5, 13.0, -2.0, 3.0]);
    reel.update(&tel);
    let scale = Scale::of(&quiet, &reel, 281);
    assert_eq!((scale.full, scale.range), (1.06 * 3.0, 18.0));
    assert!((scale.level(0.0) - 200.0).abs() < 1e-3);
    assert!((scale.level(3.0) - (200.0 - 120.0 / 1.06f32.sqrt())).abs() < 1e-3);
    // Both of Impetus's knobs at their ends: the strike is held whole.
    let loud = struck(&with(1.0, 1.0, 50.0, 1_000.0));
    let scale = Scale::of(&loud, &reel, 281);
    assert!(loud.peak() < scale.full && loud.reach() <= scale.range);

    // The lines never crowd their figures, and are the board's at its own scale.
    let rows = |full: f32| {
        let (rows, n) = Scale { full, range: 6.0 }.rows();
        rows[..n].to_vec()
    };
    assert_eq!(rows(4.677), [0, 12, -12, -24, -6]);
    assert_eq!(rows(1.06), [0, -12, -24, -6]);
    for i in 0..200 {
        let full = 1.06 * 1.02f32.powi(i);
        let scale = Scale { full, range: 6.0 };
        let y: Vec<f32> = rows(full)
            .iter()
            .map(|db| scale.level(10f32.powf(*db as f32 / 20.0)))
            .collect();
        for (i, a) in y.iter().enumerate() {
            assert!(
                (glass::TOP..glass::BASE - 8.99).contains(a),
                "{full}: {y:?}"
            );
            assert!(
                y[..i].iter().all(|b| (a - b).abs() > 10.99),
                "{full}: {y:?}"
            );
        }
    }
}

/// Telemetry with `count` columns finished, column `c` (from 0) holding `f(c)`.
fn tell(tel: &mut [f32; 64], count: u32, f: impl Fn(u32) -> [f32; COL_READINGS]) {
    tel[tel::SAMPLE_RATE] = 48_000.0;
    tel[COL_COUNT] = (count % col_wrap(COL_KEPT)) as f32;
    for c in count.saturating_sub(COL_KEPT as u32)..count {
        let at = COL_AT + COL_READINGS * (c as usize % COL_KEPT);
        tel[at..at + COL_READINGS].copy_from_slice(&f(c));
    }
}

/// Every column in its place whatever the frame rate and through the count's wrap; a stall
/// longer than the ring leaves blanks where it was, and what followed stays where it is.
#[test]
fn the_last_seconds_fall_in_the_same_places_at_any_frame_rate() {
    let mark = |c: u32| [(c % 997) as f32, 1.0, -1.0, (c % 13) as f32];
    let start = col_wrap(COL_KEPT) - 500;
    let end = start + 900;
    let drawn = |steps: &[u32]| {
        let mut reel = Reel::default();
        let mut tel = [0.0f32; 64];
        let mut count = start;
        for step in steps.iter().cycle() {
            tell(&mut tel, count, mark);
            reel.update(&tel);
            if count == end {
                break;
            }
            count = (count + step).min(end);
        }
        reel.last(281).collect::<Vec<_>>()
    };
    let every: Vec<_> = (end - 281..end).map(mark).collect();
    for steps in [&[1][..], &[2], &[3, 1, 5], &[12], &[0, 7]] {
        assert_eq!(drawn(steps), every, "{steps:?} columns a frame");
    }
    // Forty columns at once: the ring kept the last twelve of them.
    let stalled = {
        let mut reel = Reel::default();
        let mut tel = [0.0f32; 64];
        for count in [start, start + 10, start + 50, start + 60] {
            tell(&mut tel, count, mark);
            reel.update(&tel);
        }
        reel.last(60).collect::<Vec<_>>()
    };
    for (i, c) in stalled.iter().enumerate() {
        let lost = (10..38).contains(&i);
        let want = if lost {
            [0.0; 4]
        } else {
            mark(start + i as u32)
        };
        assert_eq!(*c, want, "column {i}");
    }
    assert_eq!(Reel::span(48_000.0), 281);
    assert_eq!(Reel::span(96_000.0), 562);
}

#[test]
fn at_rest_nothing_old_is_left_but_the_test_hit() {
    let is = with(0.6, -0.4, 10.0, 220.0);
    let mut knobs = Knobs::default();
    let mut tel = [0.0f32; 64];
    let loud = |_: u32| [0.8, 9.0, -3.0, 1.2];
    let mut hear = |knobs: &mut Knobs, count: u32, off: bool, t: f64| {
        tell(&mut tel, count, loud);
        tel[tel::GAIN_MAX] = 9.0;
        tel[tel::IN_PEAK] = -2.0;
        tel[tel::OUT_PEAK] = 1.0;
        knobs.hear(&tel, &is, 48_000.0, off, t);
    };
    hear(&mut knobs, 5, false, 0.0);
    assert!(knobs.now.live && knobs.live(), "{:?}", knobs.now);
    assert_eq!(knobs.reel.most(281), (1.2, 9.0));
    let strike = knobs.hit.peak();
    assert!(strike > 1.0);
    // Bypassed: at once, though the count goes on.
    hear(&mut knobs, 8, true, 0.02);
    assert_eq!(knobs.now, Now::default());
    assert!(!knobs.live());
    assert_eq!(knobs.reel.most(281), (0.0, 0.0));
    assert_eq!(knobs.hit.peak(), strike, "the test hit needs no sound");
    // Back: only what the unit did since.
    hear(&mut knobs, 10, false, 0.04);
    let shown = knobs.reel.last(281).filter(|c| c[0] > 0.0).count();
    assert_eq!(shown, 5, "the columns after the last one seen");
    // No block any more: a quarter of a second, and the picture rests.
    let mut t = 0.04;
    while knobs.now.live {
        t += 1.0 / 60.0;
        assert!(t < 1.0, "it never rests");
        hear(&mut knobs, 10, false, t);
    }
    assert!(t > 0.25 && !knobs.live());
    assert_eq!(knobs.reel.most(281), (0.0, 0.0));
}

#[test]
fn the_meters_and_the_words_say_what_is_measured() {
    for (db, up) in [(0.0, 1.0), (6.0, 1.0), (-48.0, 0.0), (-120.0, 0.0)] {
        assert_eq!(controls::up_the_bar(db), up, "{db} dB");
    }
    let half = controls::up_the_bar(-12.0);
    assert!((half - (1.0 - 0.25f32.powf(0.72))).abs() < 1e-5, "{half}");
    let say = |most: f32, least: f32| {
        let mut buf = String::new();
        let now = Now {
            most,
            least,
            ..Now::default()
        };
        glass::say_now(&now, &mut buf);
        buf
    };
    assert_eq!(say(0.0, 0.0), "0.0\u{a0}/\u{a0}0.0\u{a0}dB");
    assert_eq!(say(14.4, 5.0), "+14.4\u{a0}/\u{a0}\u{2212}5.0\u{a0}dB");
}
