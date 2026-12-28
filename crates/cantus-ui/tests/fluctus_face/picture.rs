//! What Fluctus's glass shows of the song, through the real engine; and at rest, nothing.

use super::*;

/// A bar at 120 beats a minute, in the engine's blocks of 512.
const BAR: usize = 188;

/// The song playing through the real engine with an Offset and Output up: the head stands
/// where the engine's phase is and its bead at the level the engine gives, on and on along
/// both cycles; what is left of the sound never stands over what came in; the song's beat is
/// marked in *Sync* and the start in *Audio*, whose head stays in the first cycle. Bypassed
/// the face rests at once, and stopped it rests with the sound as last heard.
#[test]
fn the_head_and_the_sound_are_the_engines_and_at_rest_nothing_moves() {
    use cantus_dsp::fluctus::T_LEVEL;
    use cantus_dsp::modfx_clock::tel;
    let _turn = turn();
    let band = cantus_ui::preset_audition::source_project(cantus_ui::preset_tags::Role::Bus);
    let (mut r, mut proc) = Rig::with(band);
    r.app.set_unit_view("fluctus", "editor");
    r.looped();
    r.alone();
    r.set(&[
        ("depth", 0.8),
        ("smooth", 5.0),
        ("div", 8.0),
        ("offset", 0.25),
        ("out", 6.0),
    ]);
    r.frames(2);
    // The word under the glass, not another of the desk's.
    let marked = |r: &Rig, word: &str| {
        let plot = r.hits().plot;
        r.words.iter().any(|(text, at)| {
            let c = at.center();
            text == word
                && plot.x_range().contains(c.x)
                && c.y > plot.bottom()
                && c.y < plot.bottom() + plot.height() * 0.2
        })
    };
    assert!(marked(&r, "Beat") && !marked(&r, "Start"), "{:?}", r.words);
    r.app.toggle_play();
    r.frames(2);
    heard(&mut proc, BAR);
    assert!(heard(&mut proc, BAR) > 1e-3, "the part plays");
    r.run(&mut proc, 40);
    let (mut last, mut went, mut tempo) = (None::<f32>, 0.0f32, 120.0f32);
    for _ in 0..80 {
        r.run(&mut proc, 1);
        let told = r.app.fx_telemetry_of(r.fx, EffectKind::VolumeShaper);
        let now = r.app.fx.fluctus.face.now;
        assert!(r.moving(), "playing, it asks for frames");
        let [at, level] = now.head.expect("a head while the song plays");
        assert!((0.0..2.0).contains(&at), "{at}");
        assert!((at.fract() - told[tel::PHASE_L]).abs() < 2e-3, "{at}");
        assert_eq!(level, told[T_LEVEL], "the bead is the engine's level");
        // Five blocks a frame: the head goes on by as much, never a cycle back.
        if let Some(before) = last {
            let gone = (at - before).rem_euclid(2.0);
            assert!(gone < 0.4, "{before} to {at}: it jumps");
            went += gone;
        }
        last = Some(at);
        tempo = told[tel::TEMPO];
    }
    let song = 79.0 * 5.0 * 512.0 / (60.0 / tempo * 48_000.0);
    assert!((went / song - 1.0).abs() < 0.05, "{went} cycles of {song}");
    let sound = r.app.fx.fluctus.face.sound.clone();
    let most = sound.before.iter().fold(0.0f32, |a, v| a.max(*v));
    assert!(most > 1e-3, "the part on the glass: {most}");
    for (c, (before, after)) in sound.before.iter().zip(&sound.after).enumerate() {
        assert!(*after <= before * 1.001 + 1e-6, "{c}: {after} of {before}");
    }
    // What the engine's own curve allows, column by column: its level run as the engine runs
    // it (the depth, the smoothing's glide) over steady cycles, the least and the most gain
    // any sample of the column gets. A column's peak after over its peak before lies between
    // them; a column's neighbours are let in for the phase's rounding at a block's end.
    // Every column heard counts, not only the loud ones: with the Offset at a quarter the
    // part's loud hit stands a quarter into the curve, so the dip at its start falls in the
    // quiet tail before it (round 7: all 192 columns within the curve, 12 under 0.6, none
    // above a tenth of the loudest).
    let spec = r.app.project().effect(r.strip, r.fx).unwrap().spec.clone();
    let cols = sound.before.len();
    let (lo, hi) = engine_gains(&spec, tempo, cols);
    let heard = |c: usize| sound.before[c] > 1e-4;
    let near = |c: usize, g: &[f32], pick: fn(f32, f32) -> f32| {
        [(c + cols - 1) % cols, c, (c + 1) % cols]
            .iter()
            .fold(g[c], |a, n| pick(a, g[*n]))
    };
    for c in (0..cols).filter(|c| heard(*c)) {
        let share = sound.after[c] / sound.before[c];
        let (least, most_g) = (near(c, &lo[..], f32::min), near(c, &hi[..], f32::max));
        assert!(
            share >= least - 0.02 && share <= most_g + 0.02,
            "{c}: after {share} of before, the engine's curve {least} … {most_g}"
        );
    }
    // The curve takes something away: every column heard the curve holds under 0.6 is drawn
    // under it, and none it never takes there.
    let shaped = (0..cols).filter(|c| heard(*c) && sound.after[*c] < 0.6 * sound.before[*c]);
    let sure = (0..cols).filter(|c| heard(*c) && near(*c, &hi[..], f32::max) < 0.6);
    let can = (0..cols).filter(|c| heard(*c) && near(*c, &lo[..], f32::min) < 0.6);
    let (shaped, sure, can) = (shaped.count(), sure.count(), can.count());
    assert!(
        sure >= 5,
        "the curve at 0.8 holds {sure} columns heard under 0.6"
    );
    assert!(
        (sure..=can).contains(&shaped),
        "the curve takes something away: {shaped} columns, the engine's {sure} … {can}"
    );

    // Bypassed: its resting state at once, though the song goes on.
    let (strip, effect) = (r.strip, r.fx);
    let bypass = |bypass| Command::SetEffectBypass {
        strip,
        effect,
        bypass,
    };
    r.app.exec(bypass(true));
    r.run(&mut proc, 3);
    let face = &r.app.fx.fluctus.face;
    assert!(face.now.head.is_none() && !face.live(), "{:?}", face.now);
    assert!(face.sound.before.iter().all(|v| *v == 0.0), "no old sound");
    assert!(!r.moving(), "bypassed, it asks for no frame");
    r.app.exec(bypass(false));
    r.run(&mut proc, 40);
    assert!(
        r.app.fx.fluctus.face.now.head.is_some() && r.moving(),
        "and back"
    );

    // Stopped: no head, no frame asked, and the sound stays as last heard.
    r.app.toggle_play();
    r.run(&mut proc, 200);
    let face = &r.app.fx.fluctus.face;
    assert!(face.now.head.is_none() && !face.live(), "{:?}", face.now);
    assert!(!r.moving(), "in silence it asks for none");
    let kept = face.sound.before.iter().filter(|v| **v > 0.0).count();
    assert!(kept > 96, "the sound as last heard: {kept} columns");
    let before = face.sound.before;
    r.run(&mut proc, 60);
    assert_eq!(r.app.fx.fluctus.face.sound.before, before, "and it stays");

    // In Audio the head stays in the one cycle there is, and the mark is where it starts.
    r.set(&[("trigger", 2.0)]);
    r.app.toggle_play();
    r.run(&mut proc, 40);
    assert!(marked(&r, "Start") && !marked(&r, "Beat"), "{:?}", r.words);
    let mut seen = 0;
    for _ in 0..60 {
        r.run(&mut proc, 1);
        let told = r.app.fx_telemetry_of(r.fx, EffectKind::VolumeShaper);
        if let Some([at, level]) = r.app.fx.fluctus.face.now.head {
            assert!(at < 1.0 && (at - told[tel::PHASE_L]).abs() < 2e-3, "{at}");
            assert_eq!(level, told[T_LEVEL]);
            seen += 1;
        }
    }
    assert!(seen > 10, "a head while something sounds: {seen} of 60");
    // With no block at all (no device) it rests too, a quarter of a second later.
    r.frames(24);
    let face = &r.app.fx.fluctus.face;
    assert!(
        !face.now.fresh && !face.live(),
        "the last block is long gone"
    );
}

/// The glass's tip says which line is which where the pointer is on one, and how to edit the
/// curve elsewhere; what is out of use says why.
#[test]
fn the_tips_tell_the_two_lines_apart_and_say_why_a_control_is_idle() {
    let _turn = turn();
    let mut r = Rig::new();
    r.app.set_unit_view("fluctus", "editor");
    r.set(&[("p0.s", 2.0), ("p0.y", 0.5), ("p1.x", 0.5), ("p1.y", 1.0)]);
    r.frames(2);
    let tip = |r: &mut Rig, at: Pos2| {
        r.frame(vec![Event::PointerMoved(at)]);
        r.frame(vec![Event::PointerMoved(at)]);
        let hint = cantus_ui::kit::hint::current(&r.ctx).expect("a tip");
        (hint.name, hint.value)
    };
    let h = r.hits();
    let at = |u: f32, v: f32| {
        let (x, y) = (h.plot.width() * u * 0.5, h.plot.height() * v);
        h.plot.left_bottom() + Vec2::new(x, -y)
    };
    let lines = "The fine line is the shape you draw; the bold one, the level it gives with \
                 Depth and Smoothing";
    // Half-way along the first segment, held at 50 %: the shape; with Depth at 90 % the
    // level it gives is 55 %; and in the second cycle, the same.
    for (u, v) in [(0.25, 0.5), (0.25, 0.55), (1.25, 0.55)] {
        assert_eq!(tip(&mut r, at(u, v)).0, lines, "on a line, at {u}, {v}");
    }
    let (name, how) = tip(&mut r, at(0.25, 0.8));
    assert_eq!(name, "Level over two cycles");
    assert!(how.starts_with("Drag a point"), "{how}");
    for (place, why) in [
        (h.tension, "A Hold segment keeps its level"),
        (h.thresh, "Only Audio listens for hits"),
        (h.source, "Only Audio listens for hits"),
    ] {
        let (name, said) = tip(&mut r, place.center());
        assert!(said.starts_with(why), "{name}: {said}");
    }
}

/// The least and the most gain each of the picture's `cols` columns gets from the engine's own
/// curve for `spec` at `tempo`: Fluctus's level as its DSP glides it, at steady state (three
/// cycles in), Output's gain left out as the picture leaves it out.
fn engine_gains(spec: &EffectSpec, tempo: f32, cols: usize) -> (Vec<f32>, Vec<f32>) {
    use cantus_dsp::fluctus::Curve;
    let fs = cantus_engine::fx::fluctus::settings(spec);
    let curve = Curve::new(&fs.points, cantus_engine::fx::fluctus::shape_at);
    let span = (fs.beats * 60.0 / f64::from(tempo) * 48_000.0).round() as usize;
    let n = fs.smooth_ms.clamp(0.0, 50.0) * 0.001 * 48_000.0;
    let k = if n < 1.0 {
        1.0
    } else {
        1.0 - cantus_dsp::math::exp(-1.0 / n)
    };
    let (mut lo, mut hi) = (vec![f32::MAX; cols], vec![f32::MIN; cols]);
    let mut level = 1.0f32;
    for cycle in 0..4 {
        for i in 0..span {
            let phase = i as f32 / span as f32;
            let target = 1.0 - fs.depth * (1.0 - curve.at(phase));
            level += (target - level) * k;
            if cycle == 3 {
                let c = ((phase * cols as f32) as usize).min(cols - 1);
                lo[c] = lo[c].min(level);
                hi[c] = hi[c].max(level);
            }
        }
    }
    (lo, hi)
}
