//! Tremor's amplifier says the truth (round 51, the polished board): what is **painted** — the
//! meshes the window hands the screen, at 200 % — held against the unit's own law and the
//! engine's own readings, on the boot path (`CantusApp::assemble`, the real engine handle,
//! Tremor inserted and its editor opened as a user opens it):
//!
//! - the curves are drawn at the level the unit plays, in dB, over the milliseconds they take;
//! - while the song plays the pen stands where the song is in its two cycles, at the level the
//!   unit gives there, with Start and Swing; the jewel is as bright as that level;
//! - silent, the pens are lifted; stopped or bypassed, there are none, the jewel is dark and
//!   no frame is asked for; between two reports of the longest buffer, nothing rests;
//! - the dip is told in dB, or as the two sides' places;
//! - at the settings that crowd it every word is whole and none lies on another, in both
//!   languages;
//! - a dial pressed and held edits nothing; a drag is one undo step, a double-click another;
//!   a dial not used now cannot be moved.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_dsp::modfx_clock::tel;
use cantus_dsp::tremor::T_CYCLE;
use cantus_ui::i18n::Locale;
use cantus_ui::kit::color::mix;
use cantus_ui::kit::skin::boards::{TremorInk, TremorPal, TREMOR_ROOMS};
use cantus_ui::kit::tokens;
use cantus_ui::views::fx::tremor::{self, amp::Hits};
use cantus_ui::CantusApp;
use egui::{Pos2, Rect};

#[path = "mod_picture/rig.rs"]
mod rig;
use rig::*;

/// The plot on the board (`docs/round51/polish/tremor-build.md`).
const X0: f32 = 76.0;
const X1: f32 = 904.0;
const TOP: f32 = 86.0;
const BOT: f32 = 264.0;

fn paint() -> TremorInk {
    TremorPal::pick(&TREMOR_ROOMS, &tokens::current())
}

fn amplifier(locale: Locale) -> Rig {
    let subject = Subject {
        kind: EffectKind::Tremolo,
        view: ("tremor", "amp"),
        place: |app| (app.fx.tremor.amp.hits.chart, (X0, TOP, X1 - X0)),
        ground: || paint().tolex0,
    };
    Rig::new(subject, locale)
}

fn hits(app: &CantusApp) -> Hits {
    app.fx.tremor.amp.hits
}

/// A gain's height on the plot.
fn y_of(g: f32) -> f32 {
    BOT - (BOT - TOP) * g
}

/// The brightest opaque ink in the middle of the jewel: its green.
fn jewel(r: &Rig) -> f32 {
    let c = r.at(115.0, 465.0);
    let near = 0.5 * r.k();
    let lit = r
        .ink
        .iter()
        .filter(|(p, v)| v.a() == 255 && p.distance(c) < near);
    lit.fold(0.0f32, |m, (_, v)| m.max(f32::from(v.g())))
}

/// What [`jewel`] reads when the lamp lets `g` through.
fn lamp(p: &TremorInk, g: f32) -> f32 {
    // The middle of the stone, 0.32 of its radius from the light's spot.
    let t = 0.16f32.hypot(0.28) / 1.44 / 0.42;
    let hot = mix(p.unlit0, p.jewel0, g);
    f32::from(mix(hot, mix(p.unlit1, p.jewel1, g), t).g())
}

#[test]
fn the_curves_stand_at_the_level_the_unit_plays() {
    let _turn = turn();
    let mut r = amplifier(Locale::En);
    let p = paint();
    for (mode, depth, spread) in [
        (0.0f32, 0.75f32, 90.0f32),
        (1.0, 0.6, 90.0),
        (2.0, 0.9, 0.0),
    ] {
        r.set(&[
            ("mode", mode),
            ("depth", depth),
            ("shape", 0.0),
            ("sync", 0.0),
            ("rate", 2.0),
            ("offset", 30.0),
            ("spread", spread),
        ]);
        let spec = r.app.project().effect(r.strip, r.fx).unwrap().spec.clone();
        let ts = cantus_engine::fx::tremor::settings(&spec);
        for i in 1..20 {
            let c = f64::from(i) * 0.1;
            let x = X0 + (X1 - X0) * 0.5 * c as f32;
            let (left, right) = tremor::movement_at(&ts, c);
            for (ink, v) in [(p.trace_l, left), (p.trace_r, right)] {
                let want = y_of(0.5 + 0.5 * v);
                let ys = r.painted(ink, x, 0.7, (want - 6.0, want + 6.0));
                assert!(!ys.is_empty(), "mode {mode}: no line at {c} cycles");
                let mean = ys.iter().sum::<f32>() / ys.len() as f32;
                assert!(
                    (mean - want).abs() < 2.0,
                    "mode {mode}, {c} cycles: drawn at {mean}, not {want}"
                );
            }
        }
    }
    // Both channels as one: one line, one name.
    let body = r.body();
    r.set(&[("mode", 0.0), ("spread", 90.0)]);
    assert!(r.says(body, "Left") && r.says(body, "Right"));
    r.set(&[("spread", 0.0)]);
    assert!(r.says(body, "Left and right"));
    assert!(r.painted(p.trace_r, 490.0, 400.0, (TOP, BOT)).is_empty());
}

#[test]
fn the_pen_goes_over_both_cycles_where_the_song_is() {
    let _turn = turn();
    let mut r = amplifier(Locale::En);
    let p = paint();
    let depth = 0.8;
    // A cycle a beat, the second of each pair late, the start a third in: the song's four
    // seconds are four pairs, so the loop's seam falls on a pair's.
    r.set(&[
        ("sync", 1.0),
        ("div", 8.0),
        ("shape", 0.0),
        ("swing", 0.6),
        ("offset", 120.0),
        ("spread", 0.0),
        ("depth", depth),
    ]);
    assert!(!hits(&r.app).head.x.is_finite(), "no pen before it plays");
    r.app.toggle_play();
    r.play(4.0);
    let (mut sound, mut read, mut halves) = (0.0f32, 0, [0; 2]);
    let (mut dimmest, mut brightest) = (255.0f32, 0.0f32);
    for _ in 0..(4.0 / STEP) as usize {
        sound = sound.max(r.step());
        let t = r.told();
        let head = hits(&r.app).head;
        assert!(head.is_finite(), "the song plays, the pen is on the chart");
        let (x, y) = r.board(head);
        let place = f64::from((x - X0) / (X1 - X0) * 2.0);
        assert!((0.0..=2.0).contains(&place), "{place}");
        // The unit speaks at its block's end: within two blocks of the engine's place.
        let off = (place - r.beats()).rem_euclid(2.0);
        let off = off.min(2.0 - off);
        assert!(off < 0.06, "the pen at {place}, the song at {}", r.beats());
        halves[usize::from(place >= 1.0)] += 1;
        // At the level the unit gives there, and the jewel as bright.
        let g = 1.0 - depth * (0.5 - 0.5 * t[tel::MOD_L]);
        assert!(
            (y - y_of(g)).abs() < 4.0,
            "the pen at {y}, the level {}",
            y_of(g)
        );
        let lit = jewel(&r);
        if t[tel::IN_PEAK] > -120.0 {
            assert!((lit - lamp(&p, g)).abs() < 8.0, "{lit} at a level of {g}");
            dimmest = dimmest.min(lit);
            brightest = brightest.max(lit);
            read += 1;
        }
    }
    assert!(sound > 1e-3, "the song sounds: {sound}");
    assert!(read > 60, "{read} frames heard something");
    assert!(halves.iter().all(|n| *n > 60), "over both: {halves:?}");
    assert!(brightest > dimmest + 60.0, "{dimmest} … {brightest}");
}

#[test]
fn it_rests_when_the_song_stops_and_when_it_is_bypassed() {
    let _turn = turn();
    let mut r = amplifier(Locale::En);
    let p = paint();
    let dark = lamp(&p, 0.0);
    let resting = |r: &Rig, why: &str| {
        assert!(!hits(&r.app).head.x.is_finite(), "{why}: no pen");
        assert!((jewel(r) - dark).abs() < 3.0, "{why}: the jewel is dark");
        assert!(!r.app.fx.tremor.amp.moving(), "{why}: no frame asked for");
    };
    resting(&r, "at the start");
    r.app.toggle_play();
    r.play(2.0);
    assert!(hits(&r.app).head.is_finite());
    r.bypass(true);
    for i in 0..60 {
        r.step();
        if i > 1 {
            resting(&r, "bypassed");
        }
    }
    r.bypass(false);
    let sound = r.play(4.0);
    assert!(sound > 1e-3, "the song sounds: {sound}");
    assert!(hits(&r.app).head.is_finite(), "back in");
    // Stopped: the window goes on, the engine's blocks do not.
    r.app.toggle_play();
    r.wait(20);
    resting(&r, "stopped");
    let face = |r: &Rig| {
        let body = r.body();
        let ink = r.ink.iter().filter(|(p, _)| body.contains(*p));
        ink.copied().collect::<Vec<_>>()
    };
    let still = face(&r);
    r.wait(10);
    assert!(face(&r) == still, "nothing moves");
}

#[test]
fn between_two_reports_of_the_longest_buffer_it_does_not_rest() {
    let _turn = turn();
    let mut r = amplifier(Locale::En);
    r.set(&[("depth", 0.5)]);
    r.outlasts_the_longest_buffer(
        |app| app.fx.tremor.amp.moving(),
        |app| app.fx.tremor.amp.hits.head,
    );
}

/// One state only a reading can tell: the unit runs and hears nothing.
#[test]
fn over_silence_the_pen_is_lifted() {
    let _turn = turn();
    let mut r = amplifier(Locale::En);
    let p = paint();
    r.set(&[("spread", 0.0), ("depth", 0.5)]);
    let mut t = [0.0f32; 64];
    t[tel::SAMPLE_RATE] = SR;
    t[tel::TEMPO] = 120.0;
    t[tel::PHASE_L] = 0.25;
    t[T_CYCLE] = 1.0;
    for (peak, hollow) in [(-200.0f32, true), (-12.0, false)] {
        t[tel::IN_PEAK] = peak;
        for _ in 0..3 {
            t[tel::BLOCKS] += 1.0;
            r.app.fx.injected = Some(t);
            r.wait(1);
        }
        let head = hits(&r.app).head;
        assert!(r.board(head).0 > 0.5 * (X0 + X1), "in the second cycle");
        // A lifted pen is filled with the paper.
        let paper = r.round(p.paper0, head, 4.8, 5.7);
        assert_eq!(paper > 0, hollow, "at {peak} dB: {paper}");
        let lit = jewel(&r) > lamp(&p, 0.0) + 5.0;
        assert_eq!(lit, !hollow, "the jewel at {peak} dB");
    }
}

/// A picture with no engine (the screenshots', the first frame after `demo_feed`) shows the
/// unit at work, and holds still.
#[test]
fn a_still_picture_shows_the_pen_from_its_first_frame() {
    let _turn = turn();
    let mut r = amplifier(Locale::En);
    r.set(&[("depth", 0.75)]);
    // As before the window's first frame.
    r.app.fx.tremor = Default::default();
    cantus_ui::views::fx::demo_feed(&mut r.app, EffectKind::Tremolo);
    r.wait(1);
    assert!(hits(&r.app).head.is_finite(), "the pen");
    r.wait(30);
    assert!(hits(&r.app).head.is_finite(), "and it stays");
    assert!(!r.app.fx.tremor.amp.moving(), "asking for nothing");
}

#[test]
fn the_chart_is_read_in_decibels_and_milliseconds() {
    let _turn = turn();
    let mut r = amplifier(Locale::En);
    let body = r.body();
    let chart = |r: &Rig| Rect::from_min_max(r.at(24.0, 48.0), r.at(976.0, 290.0));
    for (values, words) in [
        (
            vec![("mode", 0.0f32), ("depth", 0.75f32)],
            vec!["Dip", "\u{2212}12 dB"],
        ),
        (vec![("depth", 0.5)], vec!["\u{2212}6.0 dB"]),
        (vec![("depth", 1.0)], vec!["Silent"]),
        (
            vec![("mode", 1.0), ("depth", 0.6)],
            vec!["R 60 %", "L 60 %", "Pan over two cycles"],
        ),
        (vec![("depth", 0.1)], vec!["\u{b1}10 %"]),
        (
            vec![("depth", 0.0)],
            vec!["Depth is 0 %: the sound passes untouched"],
        ),
        // Half notes with swing at 120: a second each, the pair's middle moved a quarter.
        (
            vec![("sync", 1.0), ("div", 5.0), ("swing", 0.5)],
            vec![
                "0",
                "625",
                "1250",
                "1625",
                "2000",
                "ms",
                "1/2 \u{b7} 120 BPM",
            ],
        ),
        (vec![("div", 9.0)], vec!["1/8D \u{b7} 120 BPM"]),
        (
            vec![("sync", 0.0), ("rate", 0.05)],
            vec!["10.0", "20.0", "30.0", "40.0", "s", "0.05 Hz"],
        ),
    ] {
        r.set(&values);
        for word in words {
            let said = r.says(chart(&r), word)
                || r.says(chart(&r), &word.to_uppercase())
                || r.says(chart(&r), &word.to_lowercase());
            assert!(said, "{values:?}: no {word:?}");
        }
        assert!(body.contains(r.at(500.0, 300.0)));
    }
    // The dip stands at its own height.
    r.set(&[("mode", 0.0), ("depth", 0.5), ("sync", 0.0)]);
    let dip = r.words.iter().find(|(t, _)| t == "\u{2212}6.0dB");
    let y = r.board(dip.expect("the dip").1.center()).1;
    assert!((y - y_of(0.5)).abs() < 4.0, "at {y}, not {}", y_of(0.5));
    let mut es = amplifier(Locale::Es);
    es.set(&[("sync", 1.0), ("div", 9.0)]);
    let said = es.says(chart(&es), "1/8P \u{b7} 120 BPM");
    cantus_ui::i18n::set_thread_locale(Locale::En);
    assert!(said, "a dotted eighth in Spanish");
}

#[test]
fn every_word_is_whole_and_apart_at_the_settings_that_crowd_it() {
    let _turn = turn();
    let mut failures = Vec::new();
    for locale in [Locale::Es, Locale::En] {
        let mut r = amplifier(locale);
        let free = ("sync", 0.0f32);
        let sync = ("sync", 1.0f32);
        for (bpm, values) in [
            (120.0f64, vec![free, ("rate", 0.05f32), ("depth", 1.0)]),
            (120.0, vec![free, ("rate", 0.2002), ("depth", 0.02)]),
            (120.0, vec![free, ("rate", 0.2001), ("depth", 0.29)]),
            (120.0, vec![free, ("rate", 20.0), ("depth", 0.7)]),
            (400.0, vec![sync, ("div", 16.0), ("swing", 1.0)]),
            (20.0, vec![sync, ("div", 0.0), ("swing", 1.0)]),
            (128.5, vec![sync, ("div", 12.0), ("depth", 0.0)]),
            (120.0, vec![("mode", 1.0), free, ("depth", 0.12)]),
            (120.0, vec![("mode", 1.0), free, ("depth", 0.119)]),
            (120.0, vec![("mode", 1.0), sync, ("depth", 1.0)]),
            (120.0, vec![("mode", 2.0), sync, ("depth", 0.9)]),
            (
                120.0,
                vec![("spread", 0.0), ("out", -24.0), ("xover", 4_000.0)],
            ),
            (
                120.0,
                vec![("spread", 180.0), ("out", 0.0), ("offset", 360.0)],
            ),
        ] {
            r.app.exec(Command::SetTempo { bpm });
            r.set(&[("mode", 0.0), ("depth", 0.5), ("shape", 5.0)]);
            r.set(&values);
            for bad in r.crowded() {
                failures.push(format!("{locale:?} {bpm} {values:?}: {bad}"));
            }
        }
        // While it plays, the pen among the words of the title row.
        r.app.exec(Command::SetTempo { bpm: 120.0 });
        r.app.toggle_play();
        for _ in 0..30 {
            r.step();
            failures.extend(r.crowded().into_iter().map(|b| format!("playing: {b}")));
        }
    }
    cantus_ui::i18n::set_thread_locale(Locale::En);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_dial_edits_only_when_it_moves_and_in_one_step() {
    let _turn = turn();
    let mut r = amplifier(Locale::En);
    r.set(&[
        ("mode", 2.0),
        ("sync", 0.0),
        ("shape", 2.0),
        ("rate", 3.0),
        ("depth", 0.4),
        ("edge", 0.6),
        ("spread", 60.0),
        ("offset", 200.0),
        ("xover", 1_000.0),
        ("out", -4.0),
        ("swing", 0.3),
        ("div", 6.0),
    ]);
    r.wait(20);
    r.holds_its_gestures("rate", |a| hits(a).speed);
    r.holds_its_gestures("depth", |a| hits(a).depth);
    r.holds_its_gestures("spread", |a| hits(a).spread);
    r.holds_its_gestures("edge", |a| hits(a).edge);
    r.holds_its_gestures("xover", |a| hits(a).xover);
    r.holds_its_gestures("offset", |a| hits(a).start);
    r.holds_its_gestures("out", |a| hits(a).out);
    // Free, there is no pair to swing; a sine has no edge; one band, no crossover.
    r.is_out_of_use("swing", |a| hits(a).swing);
    r.set(&[("sync", 1.0), ("shape", 0.0), ("mode", 0.0)]);
    r.holds_its_gestures("swing", |a| hits(a).swing);
    r.holds_its_gestures("div", |a| hits(a).speed);
    r.is_out_of_use("edge", |a| hits(a).edge);
    r.is_out_of_use("xover", |a| hits(a).xover);
}

/// The mode's words, the rocker and the shapes answer where they are drawn, and stand apart.
#[test]
fn the_keys_stand_apart() {
    let _turn = turn();
    let r = amplifier(Locale::En);
    let h = hits(&r.app);
    let mut all: Vec<Rect> = Vec::new();
    all.extend(h.clock);
    all.extend(h.shapes);
    all.extend([h.speed, h.depth, h.spread, h.edge]);
    all.extend([h.xover, h.swing, h.start, h.out]);
    for (i, a) in all.iter().enumerate() {
        assert!(r.body().contains_rect(*a), "{a:?} leaves the face");
        for b in &all[i + 1..] {
            let x = a.intersect(*b);
            let apart = x.width() <= 0.01 || x.height() <= 0.01;
            assert!(apart, "{a:?} on {b:?}");
        }
    }
    let on: Vec<Pos2> = h.modes.iter().map(Rect::center).collect();
    for (word, c) in ["TREMOLO", "AUTO-PAN", "HARMONIC"].iter().zip(on) {
        let area = Rect::from_center_size(c, egui::Vec2::splat(12.0 * r.k()));
        assert!(r.says(area, word), "{word} on its key");
    }
}
