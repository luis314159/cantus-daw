//! Vibrans's pitch ribbon says the truth (round 51, the polished board): what is **painted** —
//! the meshes the window hands the screen, at 200 % — held against the unit's own law and the
//! engine's own readings, on the boot path (`CantusApp::assemble`, the real engine handle,
//! Vibrans inserted and its editor opened as a user opens it):
//!
//! - the ribbon's edges are the pitch the unit plays, in cents, over the seconds from the note;
//!   its surface wears the colour of the channel above; the dry note shows as its share;
//! - while the song plays the beads stand in the measured cycle where the song is, at the
//!   pitch the unit makes there, and on the rise while the depth arrives; the note heard is
//!   named;
//! - in silence, stopped or bypassed there are no beads and no note, and no frame is asked for;
//!   between two reports of the longest buffer, nothing rests;
//! - at the settings that crowd it every word is whole and none lies on another, in both
//!   languages;
//! - a knob pressed and held edits nothing; a drag is one undo step, a double-click another;
//!   the handle sets two things in one step, a slow drag adds up, a double-click resets both.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_dsp::modfx_clock::tel;
use cantus_dsp::vibrans::{T_PITCH, T_RISE};
use cantus_ui::i18n::Locale;
use cantus_ui::kit::color::with_alpha;
use cantus_ui::kit::skin::boards::{VibransInk, VibransPal, VIBRANS_ROOMS};
use cantus_ui::kit::tokens;
use cantus_ui::views::fx::vibrans::{self, ribbon::note_of, ribbon::Hits};
use cantus_ui::CantusApp;
use egui::{Event, Rect, Vec2};

#[path = "mod_picture/rig.rs"]
mod rig;
use rig::*;

/// The plot on the board (`docs/round51/polish/vibrans-build.md`).
const PX0: f32 = 80.0;
const PX1: f32 = 956.0;
const CY: f32 = 217.0;
const H: f32 = 105.0;

fn paint() -> VibransInk {
    VibransPal::pick(&VIBRANS_ROOMS, &tokens::current())
}

fn ribbon(locale: Locale) -> Rig {
    let subject = Subject {
        kind: EffectKind::Vibrato,
        view: ("vibrans", "ribbon"),
        place: |app| (app.fx.vibrans.ribbon.hits.ribbon, (28.0, 68.0, 944.0)),
        ground: || paint().deck,
    };
    Rig::new(subject, locale)
}

fn hits(app: &CantusApp) -> Hits {
    app.fx.vibrans.ribbon.hits
}

/// The board's x of `t` seconds from the note in a picture `total` seconds across.
fn x_of(t: f64, total: f64) -> f32 {
    PX0 + (PX1 - PX0) * ((t + 0.085 * total) / total) as f32
}

/// The seconds from the note at the board's x.
fn t_of(x: f32, total: f64) -> f64 {
    f64::from((x - PX0) / (PX1 - PX0)) * total - 0.085 * total
}

/// Where the words over the ribbon are, and the note's well.
fn over(r: &Rig) -> Rect {
    Rect::from_min_max(r.at(28.0, 76.0), r.at(972.0, 97.0))
}

fn well(r: &Rig) -> Rect {
    Rect::from_min_max(r.at(838.0, 42.0), r.at(972.0, 65.0))
}

/// `word` in `area`, as it is written or in capitals.
fn told(r: &Rig, area: Rect, word: &str) -> bool {
    r.says(area, word) || r.says(area, &word.to_uppercase())
}

#[test]
fn the_ribbon_is_the_pitch_the_unit_plays() {
    let _turn = turn();
    let mut r = ribbon(Locale::En);
    let p = paint();
    // Two cycles a second and no rise: 1.4 seconds across.
    let total = 1.4;
    for (depth, cents, shape) in [
        (35.0f32, 50.0f32, 0.0f32),
        (80.0, 100.0, 0.0),
        (30.0, 50.0, 1.0),
    ] {
        r.set(&[
            ("depth", depth),
            ("shape", shape),
            ("sync", 0.0),
            ("rate", 2.0),
            ("rise", 0.0),
            ("spread", 90.0),
            ("mix", 1.0),
        ]);
        let spec = r.app.project().effect(r.strip, r.fx).unwrap().spec.clone();
        let vs = cantus_engine::fx::vibrans::settings(&spec);
        for i in 0..11 {
            // Off the triangle's jumps, which are at quarters of a cycle.
            let t = 0.04 + 0.11 * f64::from(i);
            let (left, right) = vibrans::pitch_at(&vs, 2.0 * t);
            if shape == 1.0 && ((2.0 * t) % 0.25 < 0.03 || (2.0 * t) % 0.25 > 0.22) {
                continue;
            }
            let x = x_of(t, total);
            for (ink, v) in [(p.wave, left), (p.wave2, right)] {
                let want = CY - v * depth * H / cents;
                let ys = r.painted(ink, x, 0.8, (want - 7.0, want + 7.0));
                assert!(!ys.is_empty(), "{depth} ct, {shape}: no edge at {t} s");
                let mean = ys.iter().sum::<f32>() / ys.len() as f32;
                assert!(
                    (mean - want).abs() < 2.5,
                    "{depth} ct, {shape}, {t} s: drawn at {mean}, not {want}"
                );
            }
        }
    }
    // The surface: violet where the left is above, amber where the right is (a quarter ahead).
    r.set(&[("shape", 0.0), ("depth", 35.0)]);
    let violet = with_alpha(p.face0, p.fop0 * 0.72);
    let amber = with_alpha(p.face1, p.fop1 * 0.72);
    for (cycle, up, down) in [(0.625, violet, amber), (1.125, amber, violet)] {
        let x = x_of(cycle / 2.0, total);
        let middle = (CY - 0.2, CY + 0.2);
        assert!(!r.painted(up, x, 1.0, middle).is_empty(), "at {cycle}");
        assert!(r.painted(down, x, 1.0, middle).is_empty(), "at {cycle}");
    }
    // Together they are one line.
    r.set(&[("spread", 0.0)]);
    let all = (CY - H, CY + H);
    assert!(r.painted(p.wave2, 500.0, 440.0, all).is_empty());
    assert!(r.painted(violet, 500.0, 440.0, all).is_empty());
}

#[test]
fn the_dry_note_shows_as_its_share() {
    let _turn = turn();
    let mut r = ribbon(Locale::En);
    let p = paint();
    let title = |r: &Rig| Rect::from_min_max(r.at(16.0, 42.0), r.at(836.0, 65.0));
    r.set(&[("mix", 1.0), ("depth", 35.0)]);
    assert!(!r.says(title(&r), "Dry"), "nothing dry is heard");
    r.set(&[("mix", 0.6)]);
    assert!(r.says(title(&r), "Dry"));
    let line = |r: &Rig, share: f32| {
        let ink = with_alpha(p.l_ink, share);
        r.painted(ink, PX1, 2.0, (CY - 2.0, CY + 2.0)).len()
    };
    assert!(line(&r, 0.25 + 0.75 * (1.0 - 0.6f32)) > 0, "as strong");
    // And the ribbon as faint as what is left.
    let wet = with_alpha(p.wave, 0.30 + 0.70 * 0.6f32);
    assert!(!r.painted(wet, 500.0, 300.0, (CY - H, CY + H)).is_empty());
    r.set(&[("mix", 0.0)]);
    assert!(line(&r, 1.0) > 0, "all of it");
}

#[test]
fn the_beads_stand_where_the_song_is() {
    let _turn = turn();
    let mut r = ribbon(Locale::En);
    let depth = 40.0f32;
    // A cycle a beat, half a second; the depth takes half a second to arrive.
    let (rise, f) = (0.5f64, 2.0f64);
    r.set(&[
        ("sync", 1.0),
        ("div", 8.0),
        ("shape", 0.0),
        ("rise", 500.0),
        ("spread", 90.0),
        ("depth", depth),
        ("mix", 1.0),
    ]);
    let total = 1.4f64.max((rise + 0.12) / 0.62).max(rise + 0.12 + 1.75 / f);
    assert!(!hits(&r.app).head.x.is_finite(), "no bead before it plays");
    r.app.toggle_play();
    let (mut sound, mut arriving, mut whole) = (0.0f32, 0, 0);
    let (mut lowest, mut highest) = (f32::INFINITY, f32::NEG_INFINITY);
    let mut names = std::collections::BTreeSet::new();
    for i in 0..(8.0 / STEP) as usize {
        sound = sound.max(r.step());
        let t = r.told();
        let head = hits(&r.app).head;
        if t[tel::IN_PEAK] <= -120.0 || t[tel::BLOCKS] < 3.0 {
            continue;
        }
        assert!(head.is_finite(), "frame {i}: the song plays");
        let (x, y) = r.board(head);
        let at = t_of(x, total);
        if t[T_RISE] < 1.0 {
            // On the rise, its height under the cone.
            let want = f64::from(t[T_RISE]) * rise;
            assert!((at - want).abs() < 0.01, "at {at}, the rise at {want}");
            let far = t[T_RISE] * depth * H / 50.0;
            assert!((y - CY).abs() <= far + 1.0, "{y} with {far} arrived");
            arriving += 1;
        } else {
            // In a cycle after the rise, as far into it as the song is into its beat.
            assert!(at >= rise, "{at}");
            let off = (at * f - r.beats()).rem_euclid(1.0);
            let off = off.min(1.0 - off);
            assert!(off < 0.06, "{} into it, the song {}", at * f, r.beats());
            let turn = std::f64::consts::TAU * f64::from(t[tel::PHASE_L]);
            let pitch = -cantus_dsp::math::cos(turn) as f32;
            let want = CY - pitch * depth * H / 50.0;
            assert!((y - want).abs() < 1.5, "a bead at {y}, the pitch {want}");
            (lowest, highest) = (lowest.min(y), highest.max(y));
            whole += 1;
        }
        // The note heard, by its name.
        let hz = t[T_PITCH];
        if hz > 0.0 {
            let (name, octave) = note_of(hz);
            let name = format!("{name}{octave}");
            assert!(r.says(well(&r), &name), "{hz} Hz is {name}");
            assert!(r.says(well(&r), &format!("{hz:.1}")));
            names.insert(name);
        } else {
            assert!(r.says(well(&r), "\u{2014}"));
        }
    }
    assert!(sound > 1e-3, "the song sounds: {sound}");
    assert!(arriving > 5, "{arriving} frames on the rise");
    assert!(whole > 100, "{whole} at full depth");
    assert!(highest - lowest > 1.8 * depth * H / 50.0, "crest to trough");
    for name in ["A4", "C5"] {
        assert!(names.contains(name), "{name} in {names:?}");
    }
}

#[test]
fn it_rests_when_the_song_stops_and_when_it_is_bypassed() {
    let _turn = turn();
    let mut r = ribbon(Locale::En);
    r.set(&[("depth", 35.0), ("spread", 60.0)]);
    let resting = |r: &Rig, why: &str| {
        assert!(!hits(&r.app).head.x.is_finite(), "{why}: no bead");
        assert!(r.says(well(r), "\u{2014}"), "{why}: no note");
        assert!(!r.app.fx.vibrans.ribbon.moving(), "{why}: no frame asked");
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
    let mut r = ribbon(Locale::En);
    r.set(&[("depth", 35.0)]);
    r.outlasts_the_longest_buffer(
        |app| app.fx.vibrans.ribbon.moving(),
        |app| app.fx.vibrans.ribbon.hits.head,
    );
}

/// One state only a reading can tell: the unit runs and hears nothing.
#[test]
fn over_silence_there_are_no_beads() {
    let _turn = turn();
    let mut r = ribbon(Locale::En);
    r.set(&[("depth", 35.0), ("sync", 0.0), ("rise", 400.0)]);
    let mut t = [0.0f32; 64];
    t[tel::SAMPLE_RATE] = SR;
    t[tel::TEMPO] = 120.0;
    t[tel::PHASE_L] = 0.25;
    t[tel::PHASE_R] = 0.25;
    t[T_RISE] = 1.0;
    t[T_PITCH] = 440.0;
    for (peak, heard) in [(-200.0f32, false), (-12.0, true)] {
        t[tel::IN_PEAK] = peak;
        for _ in 0..3 {
            t[tel::BLOCKS] += 1.0;
            r.app.fx.injected = Some(t);
            r.wait(1);
        }
        assert_eq!(hits(&r.app).head.is_finite(), heard, "at {peak} dB");
        assert_eq!(r.says(well(&r), "A4"), heard, "at {peak} dB");
    }
}

/// A picture with no engine (the screenshots', the first frame after `demo_feed`) shows the
/// unit at work, and holds still.
#[test]
fn a_still_picture_shows_the_beads_from_its_first_frame() {
    let _turn = turn();
    let mut r = ribbon(Locale::En);
    r.set(&[("depth", 35.0)]);
    // As before the window's first frame.
    r.app.fx.vibrans = Default::default();
    cantus_ui::views::fx::demo_feed(&mut r.app, EffectKind::Vibrato);
    r.wait(1);
    assert!(hits(&r.app).head.is_finite(), "the beads");
    r.wait(30);
    assert!(hits(&r.app).head.is_finite(), "and they stay");
    assert!(r.says(well(&r), "A4"), "the note it was fed");
    assert!(!r.app.fx.vibrans.ribbon.moving(), "asking for nothing");
}

#[test]
fn the_ribbon_is_read_in_cents_and_seconds_from_the_note() {
    let _turn = turn();
    let mut r = ribbon(Locale::En);
    let axis = |r: &Rig| Rect::from_min_max(r.at(28.0, 68.0), r.at(80.0, 340.0));
    let time = |r: &Rig| Rect::from_min_max(r.at(80.0, 338.0), r.at(972.0, 358.0));
    r.app.exec(Command::SetTempo { bpm: 120.0 });
    let base = [
        ("sync", 0.0f32),
        ("rate", 5.5f32),
        ("shape", 0.0),
        ("rise", 400.0),
        ("depth", 35.0),
    ];
    r.set(&base);
    for word in ["+50", "+25", "0", "\u{2212}25", "\u{2212}50", "cents"] {
        assert!(r.says(axis(&r), word), "{word} on the axis");
    }
    for word in ["0", "0.2", "0.4", "1.0", "1.2", "s"] {
        assert!(r.says(time(&r), word), "{word} on the time");
    }
    for (values, words) in [
        (
            vec![("rate", 5.5f32)],
            vec![
                "Rise",
                "400",
                "ms",
                "One cycle",
                "182",
                "Depth",
                "\u{b1}35",
                "ct",
            ],
        ),
        (vec![("rise", 0.0)], vec!["One cycle", "182"]),
        (vec![("sync", 1.0), ("div", 11.0)], vec!["1/8", "250", "ms"]),
        (vec![("div", 9.0)], vec!["1/8D", "375"]),
        (vec![("div", 0.0)], vec!["8/1", "16.0", "s"]),
        (
            vec![("depth", 0.0)],
            vec!["Depth is 0 ct: the sound passes untouched"],
        ),
    ] {
        r.set(&values);
        for word in words {
            assert!(told(&r, over(&r), word), "{values:?}: no {word:?}");
        }
    }
    assert!(!told(&r, over(&r), "One cycle"), "nothing to measure");
    r.set(&base);
    r.set(&[("rise", 0.0), ("depth", 60.0)]);
    assert!(!told(&r, over(&r), "Rise"), "no rise, no measure of it");
    assert!(r.says(axis(&r), "+100"), "the deeper scale");
    let mut es = ribbon(Locale::Es);
    es.set(&base);
    es.set(&[("sync", 1.0), ("div", 9.0)]);
    let said = ["1/8P", "Un ciclo", "Subida"].map(|w| told(&es, over(&es), w));
    cantus_ui::i18n::set_thread_locale(Locale::En);
    assert_eq!(said, [true; 3], "in Spanish");
}

#[test]
fn every_word_is_whole_and_apart_at_the_settings_that_crowd_it() {
    let _turn = turn();
    let mut failures = Vec::new();
    for locale in [Locale::Es, Locale::En] {
        let mut r = ribbon(locale);
        let free = ("sync", 0.0f32);
        let sync = ("sync", 1.0f32);
        for (bpm, values) in [
            (120.0f64, vec![free, ("rate", 0.2f32), ("rise", 0.0)]),
            (120.0, vec![free, ("rate", 0.2), ("rise", 2000.0)]),
            (120.0, vec![free, ("rate", 15.0), ("rise", 2000.0)]),
            (120.0, vec![free, ("rate", 15.0), ("rise", 5.0)]),
            (120.0, vec![free, ("rate", 0.74), ("rise", 2000.0)]),
            (20.0, vec![sync, ("div", 0.0), ("rise", 400.0)]),
            (300.0, vec![sync, ("div", 16.0), ("rise", 100.0)]),
            (104.0, vec![sync, ("div", 12.0), ("shape", 1.0)]),
            (77.0, vec![sync, ("div", 6.0), ("rise", 1200.0)]),
            (120.0, vec![("depth", 0.0), ("mix", 0.4)]),
            (120.0, vec![("depth", 1.0), ("mix", 0.4)]),
            (120.0, vec![("spread", 180.0), ("out", -24.0)]),
        ] {
            r.app.exec(Command::SetTempo { bpm });
            r.set(&[
                ("shape", 0.0),
                ("depth", 100.0),
                ("mix", 1.0),
                ("spread", 0.0),
                ("out", 24.0),
                ("rise", 400.0),
            ]);
            r.set(&values);
            for bad in r.crowded() {
                failures.push(format!("{locale:?} {bpm} {values:?}: {bad}"));
            }
        }
        // While it plays, the note heard beside its name and the keys.
        r.app.exec(Command::SetTempo { bpm: 120.0 });
        r.set(&[("mix", 0.5)]);
        r.app.toggle_play();
        for _ in 0..60 {
            r.step();
            failures.extend(r.crowded().into_iter().map(|b| format!("playing: {b}")));
        }
    }
    cantus_ui::i18n::set_thread_locale(Locale::En);
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[test]
fn a_knob_edits_only_when_it_moves_and_in_one_step() {
    let _turn = turn();
    let mut r = ribbon(Locale::En);
    r.set(&[
        ("sync", 0.0),
        ("rate", 3.0),
        ("depth", 40.0),
        ("rise", 600.0),
        ("spread", 60.0),
        ("mix", 0.4),
        ("out", -4.0),
        ("div", 6.0),
    ]);
    r.wait(20);
    r.holds_its_gestures("rate", |a| hits(a).rate);
    r.holds_its_gestures("depth", |a| hits(a).depth);
    r.holds_its_gestures("rise", |a| hits(a).rise);
    r.holds_its_gestures("spread", |a| hits(a).spread);
    r.holds_its_gestures("mix", |a| hits(a).mix);
    r.holds_its_gestures("out", |a| hits(a).out);
    r.set(&[("sync", 1.0)]);
    r.holds_its_gestures("div", |a| hits(a).rate);
}

#[test]
fn the_handle_sets_two_things_in_one_step_and_a_slow_drag_adds_up() {
    let _turn = turn();
    let mut r = ribbon(Locale::En);
    r.set(&[
        ("sync", 0.0),
        ("rate", 5.5),
        ("depth", 20.0),
        ("rise", 300.0),
    ]);
    let handle = |r: &Rig| hits(&r.app).handle.center();
    // It stands at the end of the rise and the top of the depth.
    let (x, y) = r.board(handle(&r));
    assert!((x - x_of(0.3, 1.4)).abs() < 0.5, "{x}");
    assert!((y - (CY - 20.0 * H / 50.0)).abs() < 0.5, "{y}");
    let steps = r.steps();
    // Pressed and held: nothing.
    let p = handle(&r);
    r.frame(vec![Event::PointerMoved(p)], 0.05);
    r.frame(vec![Rig::button(p, true)], 0.05);
    r.wait(25);
    r.frame(vec![Rig::button(p, false)], 0.05);
    r.wait(25);
    assert_eq!(r.steps(), steps, "held");
    let k = r.k();
    r.drag(p, Vec2::new(60.0, -40.0) * k);
    assert!(r.get("rise") > 320.0 && r.get("depth") > 25.0, "both grew");
    assert_eq!(r.steps(), steps + 1, "one step");
    r.app.undo();
    assert_eq!((r.get("rise"), r.get("depth")), (300.0, 20.0));
    r.wait(25);
    // Forty steps of a quarter of a point, each less than a cent: ten points, 4.8 cents.
    let p = handle(&r);
    r.frame(vec![Event::PointerMoved(p)], 0.05);
    r.frame(vec![Rig::button(p, true)], 0.05);
    let far = p + Vec2::new(0.0, -8.0);
    r.frame(vec![Event::PointerMoved(far)], 0.05);
    let from = r.get("depth");
    for i in 1..=40 {
        let at = far - Vec2::new(0.0, 0.25 * k * i as f32);
        r.frame(vec![Event::PointerMoved(at)], 0.05);
    }
    let to = far - Vec2::new(0.0, 10.0 * k);
    r.frame(vec![Rig::button(to, false)], 0.05);
    r.wait(1);
    let grown = r.get("depth") - from;
    assert!((3.5..=6.0).contains(&grown), "{grown} cents of 4.8");
    assert_eq!(r.get("rise"), 300.0, "straight up");
    assert_eq!(r.steps(), steps + 1);
}

#[test]
fn a_double_click_on_the_handle_resets_both_in_one_step() {
    let _turn = turn();
    let mut r = ribbon(Locale::En);
    let info = |key| EffectKind::Vibrato.param(key).unwrap().default;
    let def = (info("rise"), info("depth"));
    for (rise, depth) in [(300.0, 20.0), (def.0, 45.0)] {
        r.set(&[("sync", 0.0), ("rise", rise), ("depth", depth)]);
        r.wait(25);
        let steps = r.steps();
        let p = hits(&r.app).handle.center();
        r.click(p);
        assert_eq!(r.steps(), steps, "a click alone edits nothing");
        r.click(p);
        assert_eq!((r.get("rise"), r.get("depth")), def);
        assert_eq!(r.steps(), steps + 1, "both in one step");
        r.app.undo();
        assert_eq!((r.get("rise"), r.get("depth")), (rise, depth));
    }
    // At their defaults already: nothing to undo.
    r.set(&[("rise", def.0), ("depth", def.1)]);
    r.wait(25);
    let steps = r.steps();
    let p = hits(&r.app).handle.center();
    r.click(p);
    r.click(p);
    assert_eq!(r.steps(), steps, "already there");
}

/// The keys and the knobs answer where they are drawn, and stand apart.
#[test]
fn the_controls_stand_apart() {
    let _turn = turn();
    let r = ribbon(Locale::En);
    let h = hits(&r.app);
    let mut all: Vec<Rect> = Vec::new();
    all.extend(h.clock);
    all.extend(h.shapes);
    all.extend([h.spread, h.rise, h.rate, h.depth, h.mix, h.out]);
    for (i, a) in all.iter().enumerate() {
        assert!(r.body().contains_rect(*a), "{a:?} leaves the face");
        for b in &all[i + 1..] {
            let x = a.intersect(*b);
            let apart = x.width() <= 0.01 || x.height() <= 0.01;
            assert!(apart, "{a:?} on {b:?}");
        }
    }
    for (word, area) in ["Free", "Sync", "Sine", "Triangle"]
        .iter()
        .zip(h.clock.into_iter().chain(h.shapes))
    {
        assert!(r.says(area, word), "{word} on its key");
    }
}
