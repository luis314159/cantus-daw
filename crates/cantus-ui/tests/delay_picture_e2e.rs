//! Delay's tape echo says the truth (round 51, the polished board): what is **painted** — the
//! meshes the window hands the screen, at 200 % — held against the unit's own law and the
//! engine's own readings, on the boot path (`CantusApp::assemble`, the real engine handle,
//! Delay inserted and its editor opened as a user opens it):
//!
//! - each repeat's three bodies stand at what is left of its lows, of 4 kHz and of 8 kHz after
//!   its passes through the feedback and the tone (`pass_gain`);
//! - while the song plays, the tape under the play head carries what the echo plays now
//!   (`tel::ECHO_L/R`), and each stem is lit up to the input its time ago, by its fall;
//! - the feel keys say the time each makes at the song's tempo, and a press with the clock free
//!   makes the note its key showed; free, they lie flat on the plate;
//! - at the settings that crowd it — the shortest and the longest times, no feedback and all of
//!   it, no mix, a note the line cannot hold — every word is whole and none lies on another, in
//!   both languages;
//! - bypassed, the picture rests while the song goes on;
//! - with the longest buffer the settings offer, neither face rests between two reports;
//! - a handle pressed and held edits nothing; a drag is one undo step, a double-click another.
//!
//! No reading is fed by hand. Its own test binary: it points `CANTUS_DATA_DIR` at a temporary
//! folder.

use cantus_core::*;
use cantus_dsp::delay::tel;
use cantus_ui::i18n::Locale;
use cantus_ui::kit::color::{mix, with_alpha};
use cantus_ui::views::fx::delay;
use egui::{Color32, Event, Pos2, Rect, Vec2};
use std::collections::BTreeSet;

#[path = "delay_picture/rig.rs"]
mod rig;
use rig::*;

#[test]
fn each_repeats_bodies_stand_at_what_the_feedback_and_the_tone_leave() {
    let _turn = turn();
    let mut r = Rig::new();
    let p = paint();
    let ms = 300.0;
    let mut read = 0;
    for (fb, tone, ping) in [
        (0.6f32, 3_000.0f32, false),
        (0.6, 12_000.0, false),
        (0.8, 5_000.0, true),
    ] {
        r.set(&[
            ("sync", 0.0),
            ("time_ms", ms),
            ("feedback", fb),
            ("tone_hz", tone),
            ("ping_pong", f32::from(u8::from(ping))),
        ]);
        for n in 1..=5usize {
            let passes = (n - 1) as f32;
            for (ink, hz) in [
                (p.rust, None),
                (p.coral, Some(4_000.0)),
                (p.hot, Some(8_000.0)),
            ] {
                let lost = hz.map_or(0.0, |hz| db(delay::pass_gain(tone, SR, hz)));
                let want = height(passes * (db(fb) + lost));
                let ink = with_alpha(ink, 0.95);
                for up in [true, false] {
                    let y = if up {
                        (90.0, MID - 0.5)
                    } else {
                        (MID + 0.5, 260.0)
                    };
                    let drawn = r.painted(ink, x_of(n as f32 * ms / 1000.0, ms), 0.7, y);
                    let heard = !ping || up == (n % 2 == 1);
                    if !heard || want < 1.0 {
                        assert!(drawn.is_empty(), "repeat {n} at {hz:?}: not in this lane");
                        continue;
                    }
                    if want < 4.0 {
                        continue;
                    }
                    let tall = drawn.iter().fold(0.0f32, |m, y| m.max((y - MID).abs()));
                    assert!(
                        (tall - want).abs() < 1.2,
                        "feedback {fb}, tone {tone}: repeat {n} at {hz:?} stands {tall}, not {want}"
                    );
                    read += 1;
                }
            }
        }
    }
    assert!(read > 30, "{read} bodies read");
}

#[test]
fn under_the_play_head_the_tape_carries_what_the_echo_plays() {
    let _turn = turn();
    let mut r = Rig::new();
    let p = paint();
    let ms = 340.0;
    r.set(&[
        ("sync", 0.0),
        ("time_ms", ms),
        ("feedback", 0.0),
        ("tone_hz", 20_000.0),
        ("ping_pong", 0.0),
    ]);
    let edge = with_alpha(p.heard_lit, 0.9);
    // The level a trace's edge stands for, at board x `x` (nothing drawn: bare oxide).
    let level = |r: &Rig, x: f32, near: f32| {
        let ys = r.painted(edge, x, near, (TAPE - 17.0, TAPE - 0.05));
        let mean = ys.iter().sum::<f32>() / ys.len().max(1) as f32;
        let reach = if ys.is_empty() { 0.0 } else { TAPE - mean };
        (reach / 13.5).powf(1.0 / 0.78)
    };
    let head = x_of(ms / 1000.0, ms);
    assert_eq!(level(&r, head, 1.0), 0.0, "bare before anything plays");
    r.app.toggle_play();
    r.play(4.0);
    let (mut most, mut sound) = (0.0f32, 0.0f32);
    let (mut here, mut elsewhere, mut n) = (0.0f32, 0.0f32, 0.0f32);
    for _ in 0..(4.0 / STEP) as usize {
        sound = sound.max(r.step());
        let t = r.app.engine.meters().fx;
        let echo = t[tel::ECHO_L].max(t[tel::ECHO_R]).min(1.0);
        most = most.max(echo);
        here += (level(&r, head, 1.0) - echo).abs();
        // The same tape a fifth of a second later says something else.
        elsewhere += (level(&r, x_of(ms / 1000.0 + 0.2, ms), 2.5) - echo).abs();
        n += 1.0;
    }
    let (here, elsewhere) = (here / n, elsewhere / n);
    assert!(sound > 1e-3, "the song sounds: {sound}");
    assert!(most > 0.02, "the echo reports: {most}");
    assert!(
        here < 0.12 * most && 2.0 * here < elsewhere,
        "under the head {here}, beside it {elsewhere}, the echo's peak {most}"
    );
}

#[test]
fn each_stem_is_lit_by_what_its_repeat_carries_now() {
    let _turn = turn();
    let mut r = Rig::new();
    let p = paint();
    let (ms, fb) = (340.0, 0.7f32);
    r.set(&[
        ("sync", 0.0),
        ("time_ms", ms),
        ("feedback", fb),
        ("ping_pong", 1.0),
    ]);
    // The lit core of repeat `n`'s stem, its height in the lane it sounds in.
    let lit = |r: &Rig, n: usize| {
        let far = ((n - 1) as f32 / 5.0).min(1.0);
        let up = n % 2 == 1;
        let y = if up { (90.0, MID) } else { (MID, 260.0) };
        let x = x_of(n as f32 * ms / 1000.0, ms);
        let ys = r.painted(mix(p.hot, p.cool_lit, far), x, 2.0, y);
        ys.iter().fold(0.0f32, |m, y| m.max((y - MID).abs()))
    };
    for n in 1..=4 {
        assert_eq!(lit(&r, n), 0.0, "stem {n} dark before anything plays");
    }
    r.app.toggle_play();
    let mut heard: Vec<(f64, f32)> = Vec::new();
    let mut blocks = 0.0;
    let (mut sound, mut read, mut lights) = (0.0f32, 0, 0);
    for i in 0..(6.0 / STEP) as usize {
        let most = r.step();
        if i as f64 * STEP >= 4.0 {
            sound = sound.max(most);
        }
        let t = r.app.engine.meters().fx;
        if t[tel::BLOCKS] == blocks {
            continue;
        }
        if t[tel::BLOCKS] < blocks {
            heard.clear();
        }
        blocks = t[tel::BLOCKS];
        heard.push((r.t, t[tel::IN]));
        for n in 1..=4usize {
            let when = r.t - n as f64 * f64::from(ms) / 1000.0;
            let Some(i) = heard.iter().position(|(t, _)| *t > when).filter(|i| *i > 0) else {
                continue;
            };
            let ((t0, a), (t1, z)) = (heard[i - 1], heard[i]);
            if t1 - t0 > 0.1 {
                continue;
            }
            let carried = a + (z - a) * ((when - t0) / (t1 - t0)) as f32;
            let want = height(db(carried) + (n - 1) as f32 * db(fb));
            let drawn = lit(&r, n);
            // Under a thousandth the tape is silence; under a point of height no light.
            if carried < 2e-3 || want < 2.0 {
                assert!(drawn < 9.0, "repeat {n} carries {carried}, lit {drawn}");
                continue;
            }
            assert!(
                (drawn - want).abs() < 1.0,
                "repeat {n} carries {carried}: lit {drawn}, not {want}"
            );
            read += 1;
            lights += usize::from(drawn > 20.0);
        }
    }
    assert!(sound > 1e-3, "the song sounds: {sound}");
    assert!(
        read > 300 && lights > 100,
        "{read} stems read, {lights} bright"
    );
}

#[test]
fn the_feel_keys_say_their_times_and_lie_flat_with_the_clock_free() {
    let _turn = turn();
    let mut r = Rig::new();
    for (bpm, base) in [(120.0f64, 3usize), (97.0, 1), (97.0, 6), (40.0, 8)] {
        r.app.exec(Command::SetTempo { bpm });
        r.set(&[("sync", 1.0), ("note", (3 * base + 1) as f32)]);
        for feel in 0..3 {
            let want = time_words(delay::synced_ms(3 * base + feel, bpm));
            assert!(
                r.says(r.hits().feel[feel], &want),
                "{bpm} BPM, base {base}: key {feel} says {want}"
            );
        }
    }
    r.app.exec(Command::SetTempo { bpm: 120.0 });
    // The colours painted in an area, and those a key adds to the covering that lies under
    // everything (read at the window's left edge).
    let within = |r: &Rig, area: Rect| -> BTreeSet<[u8; 4]> {
        r.ink
            .iter()
            .filter(|(p, c)| c.a() > 0 && area.contains(*p))
            .map(|(_, c)| c.to_array())
            .collect()
    };
    let shades = |r: &Rig, feel: usize| {
        let key = r.hits().feel[feel];
        let k = key.width() / 60.0;
        let edge = Rect::from_min_max(
            Pos2::new(key.left() - (233.0 + 66.0 * feel as f32) * k, key.top()),
            Pos2::new(key.left() - (220.0 + 66.0 * feel as f32) * k, key.bottom()),
        );
        let under = within(r, edge);
        &within(r, key.expand(0.6)) - &under
    };
    r.set(&[("sync", 1.0), ("note", 10.0)]);
    for feel in 0..3 {
        let n = shades(&r, feel).len();
        assert!(n >= 4, "synced, key {feel} is a key: {n} shades");
    }
    // 420 ms at 120 BPM: the dotted eighth is the nearest note.
    r.set(&[("sync", 0.0), ("time_ms", 420.0)]);
    assert_eq!(delay::nearest_note(420.0, 120.0) % 3, 1);
    let flat: Vec<_> = (0..3).map(|i| shades(&r, i)).collect();
    assert_eq!(flat[0].len(), 1, "free: only the note's ink {:?}", flat[0]);
    assert_eq!(flat[0], flat[2], "the two not chosen in one ink");
    assert_eq!(flat[1].len(), 2, "the one Sync comes back to, outlined");
    assert!(flat[1].is_superset(&flat[0]));
    // A press makes the note its key showed.
    for feel in 0..3 {
        r.set(&[("sync", 0.0), ("time_ms", 420.0)]);
        let area = r.hits().feel[feel];
        let steps = r.steps();
        r.click(area.center());
        assert_eq!(r.get("sync"), 1.0, "a feel key turns the clock on");
        assert_eq!(r.steps(), steps + 1, "in one step");
        let note = r.get("note") as usize;
        assert_eq!(note % 3, feel);
        let made = time_words(delay::synced_ms(note, 120.0));
        r.app.undo();
        r.wait(1);
        assert!(r.says(area, &made), "key {feel} showed {made}");
        r.wait(20);
    }
}

#[test]
fn bypassed_the_picture_rests_while_the_song_goes_on() {
    let _turn = turn();
    let mut r = Rig::new();
    let p = paint();
    let moving = [
        with_alpha(p.heard_lit, 0.9),
        with_alpha(p.back_lit, 0.9),
        p.white,
    ];
    let on_glass = |r: &Rig| {
        let lit = |ink| {
            let ys = r.painted(ink, 0.5 * (X0 + X1), 430.0, (100.0, 312.0));
            ys.len()
        };
        // The dry stem's core is the first white over the middle line, at 0.
        let dry = r.painted(moving[2], X0, 2.0, (100.0, 250.0)).len();
        lit(moving[0]) + lit(moving[1]) + dry
    };
    r.app.toggle_play();
    r.play(2.0);
    let sound = r.play(2.0);
    assert!(sound > 1e-3, "the song sounds: {sound}");
    assert!(on_glass(&r) > 0, "the tape carries it");
    let bypass = |r: &mut Rig, bypass| {
        r.app.exec(Command::SetEffectBypass {
            strip: r.strip,
            effect: r.fx,
            bypass,
        });
    };
    bypass(&mut r, true);
    for _ in 0..40 {
        let _ = r.step();
        assert_eq!(on_glass(&r), 0, "bypassed: bare oxide, dark stems");
        assert!(!r.app.fx.delay.live, "and no frame asked for");
    }
    bypass(&mut r, false);
    r.play(1.5);
    assert!(on_glass(&r) > 0, "back in, it shows what is heard");
}

/// The longest buffer the settings offer reports every fifth or sixth frame of the screen: what
/// it said last stands until the next, and frames are asked for meanwhile. With no report at
/// all, the window rests.
#[test]
fn between_two_reports_of_the_longest_buffer_neither_face_rests() {
    let _turn = turn();
    let longest = cantus_ui::settings::BUFFER_SIZES.into_iter().max();
    let buffer = longest.unwrap() as usize;
    for face in ["tape", "classic"] {
        let mut r = Rig::new();
        r.app.set_unit_view("delay", face);
        r.set(&[("sync", 0.0), ("time_ms", 340.0), ("feedback", 0.7)]);
        r.app.toggle_play();
        let (mut sound, mut between, mut last) = (0.0f32, 0, false);
        for i in 0..480 {
            let came = r.glance(buffer);
            let live = r.app.fx.delay.live;
            if i >= 240 {
                match came {
                    Some(most) => sound = sound.max(most),
                    None => {
                        assert_eq!(live, last, "{face}, frame {i}: no news is no rest");
                        between += usize::from(live);
                    }
                }
                // Something is always on the tape; Classic's repeats go dark in turn.
                assert!(live || face == "classic", "frame {i}: the tape moves");
            }
            last = live;
        }
        assert!(sound > 1e-3, "{face}, the song sounds: {sound}");
        assert!(between > 60, "{face}: live on {between} frames between two");
        // Stopped: the window goes on, the engine's buffers do not.
        r.app.toggle_play();
        r.wait(20);
        assert!(!r.app.fx.delay.live, "{face}: at rest, no frame asked");
    }
}

#[test]
fn a_handle_edits_only_when_it_moves_and_in_one_step() {
    let _turn = turn();
    let mut r = Rig::new();
    r.set(&[("sync", 0.0), ("time_ms", 500.0), ("feedback", 0.7)]);
    let at = |r: &Rig, i: usize| {
        let h = r.hits();
        [h.time_handle, h.fb_handle, h.play_head][i].center()
    };
    for (i, key, by) in [
        (0, "time_ms", Vec2::new(60.0, 0.0)),
        (1, "feedback", Vec2::new(0.0, 25.0)),
        (2, "time_ms", Vec2::new(60.0, 0.0)),
    ] {
        // Pressed and held for more than a second, then let go: nothing.
        let (steps, before) = (r.steps(), r.get(key));
        let p = at(&r, i);
        r.frame(vec![Event::PointerMoved(p)], 0.05);
        r.frame(vec![Rig::button(p, true)], 0.05);
        r.wait(25);
        r.frame(vec![Rig::button(p, false)], 0.05);
        r.wait(25);
        assert_eq!((r.steps(), r.get(key)), (steps, before), "{key} held still");
        // Dragged: one step.
        r.drag(p, by);
        assert_ne!(r.get(key), before, "{key} dragged");
        assert_eq!(r.steps(), steps + 1, "{key}: one step");
        let moved = r.get(key);
        r.wait(25);
        // A double-click: the default, in one more.
        let p = at(&r, i);
        r.click(p);
        r.click(p);
        let def = EffectKind::Delay.param(key).unwrap().default;
        assert_eq!(r.get(key), def, "{key} back to its default");
        assert_eq!(r.steps(), steps + 2, "{key}: one step more");
        r.app.undo();
        assert_eq!(r.get(key), moved, "{key}: undone in one");
        r.app.undo();
        assert_eq!(r.get(key), before);
        r.wait(25);
    }
}

#[test]
fn every_word_is_whole_and_apart_at_the_settings_that_crowd_it() {
    let _turn = turn();
    let mut failures = Vec::new();
    for locale in [Locale::Es, Locale::En] {
        let mut r = Rig::speaking(locale);
        for (bpm, values) in [
            (
                120.0f64,
                vec![("sync", 0.0f32), ("time_ms", 1.0), ("feedback", 0.95)],
            ),
            (120.0, vec![("sync", 0.0), ("time_ms", 7.0), ("mix", 0.0)]),
            (
                120.0,
                vec![("sync", 0.0), ("time_ms", 462.0), ("feedback", 0.0)],
            ),
            (
                400.0,
                vec![("sync", 0.0), ("time_ms", 1_999.0), ("feedback", 0.95)],
            ),
            (
                120.0,
                vec![("sync", 1.0), ("note", 0.0), ("tone_hz", 200.0)],
            ),
            (
                120.0,
                vec![("sync", 1.0), ("note", 10.0), ("feedback", 0.3)],
            ),
            (
                120.0,
                vec![("sync", 1.0), ("note", 25.0), ("feedback", 0.95)],
            ),
            (
                20.0,
                vec![("sync", 1.0), ("note", 25.0), ("feedback", 0.95)],
            ),
            (20.0, vec![("sync", 1.0), ("note", 25.0), ("mix", 0.0)]),
        ] {
            r.app.exec(Command::SetTempo { bpm });
            r.set(&[("feedback", 0.42), ("mix", 0.2), ("tone_hz", 4_500.0)]);
            r.set(&values);
            let glass = r.hits().glass;
            let k = glass.width() / 952.0;
            let body = Rect::from_min_size(
                glass.min - Vec2::new(24.0, 18.0) * k,
                Vec2::new(1000.0, 588.0) * k,
            );
            let face: Vec<_> = r
                .words
                .iter()
                .filter(|(t, r)| !t.is_empty() && body.contains(r.center()))
                .collect();
            let tag = format!("{locale:?} {bpm} {values:?}");
            // A line box's middle: its leading is not the word.
            let row = |r: &Rect| r.shrink2(Vec2::new(0.5, r.height() * 0.25));
            for (i, (a, ra)) in face.iter().enumerate() {
                if a.ends_with('\u{2026}') || !body.contains_rect(*ra) {
                    failures.push(format!("{tag}: «{a}» is not whole"));
                }
                for (b, rb) in &face[i + 1..] {
                    let x = row(ra).intersect(row(rb));
                    if x.width() > 0.5 && x.height() > 0.5 {
                        failures.push(format!("{tag}: «{a}» on «{b}»"));
                    }
                }
            }
        }
    }
    cantus_ui::i18n::set_thread_locale(Locale::En);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}
