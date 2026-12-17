//! What is held when something changes (the review of round 50): notes cut short behind the
//! playhead, an instrument swapped under an arpeggio, a link made or undone with a key down;
//! and what a take is told — its laps, and the controllers that were already in force.

use super::*;

/// The notes still sounding at the end of what a unit was told.
fn sounding(told: &[(u64, String)]) -> Vec<u8> {
    let mut on: Vec<u8> = Vec::new();
    for (_, s) in told {
        let mut w = s.split(' ');
        match (w.next(), w.next()) {
            (Some("on"), Some(k)) => on.push(k.parse().unwrap()),
            (Some("off"), Some(k)) => {
                let k: u8 = k.parse().unwrap();
                on.retain(|x| *x != k);
            }
            (Some("all"), _) => on.clear(),
            _ => {}
        }
    }
    on
}

/// One note of eight beats on the source, and nothing else.
fn held() -> Project {
    let mut p = layered(InstrumentKind::Fm);
    let c = &mut p.tracks[1].clips[0];
    c.lanes.clear();
    c.notes.truncate(1);
    c.notes[0].start = Ticks::ZERO;
    c.notes[0].length = Ticks::beats(8);
    c.notes[0].expr = None;
    p
}

#[test]
fn a_note_cut_short_behind_the_playhead_ends_in_the_follower_too() {
    let p = held();
    let mut short = p.clone();
    short.tracks[1].clips[0].notes[0].length = Ticks::beats(1);
    // The source played, and the source resting but for its notes.
    for rests in [false, true] {
        let mut e = Ears::new(&p, &[], false);
        e.rig.engine.play();
        e.rig.run(60_000);
        assert_eq!(sounding(&e.take(0)).len(), 1);
        let mut s = (*e.rig.engine.compile(&short, 2)).clone();
        s.tracks[1].notes_only = rests;
        e.rig.engine.set_snapshot(Arc::new(s));
        e.rig.run(2_000);
        let told = e.take(0);
        let ends = told.iter().filter(|t| t.1.starts_with("off")).count();
        assert_eq!(ends, 1, "rests {rests}: {told:?}");
    }
}

#[test]
fn an_instrument_swapped_under_an_arpeggio_hangs_no_layer() {
    let mut p = held();
    p.tracks[1].note_fx = vec![arp()];
    let mut e = Ears::new(&p, &[], false);
    e.rig.engine.play();
    e.rig.run(30_000);
    let mut told = e.take(0);
    assert!(told.len() > 2, "an arpeggio: {told:?}");
    // Another kind of instrument, its clip silenced: whatever still sounds now never ends.
    let mut q = e.song.clone();
    q.tracks[1].instrument = InstrumentSpec::Firmus(Default::default());
    q.tracks[1].clips[0].muted = true;
    e.rig.set(&q);
    e.rig.run(30_000);
    told.extend(e.take(0));
    assert!(sounding(&told).is_empty(), "{told:?}");
}

/// Letting go of a source ends the notes it gave and puts its controllers back to rest — and
/// cuts nothing the track plays of its own.
#[test]
fn letting_go_of_a_source_takes_back_what_it_gave_and_only_that() {
    let mut p = held();
    p.tracks[1].clips[0].lanes = vec![
        ClipLane::new(LaneKind::PitchBend, vec![pt(0.0, 1.0)]),
        ClipLane::new(LaneKind::Cc(11), vec![pt(0.0, 0.25)]),
    ];
    let mut own = p.make_clip("Own", Ticks::ZERO, Ticks::beats(8));
    let n = p.make_note(Ticks::ZERO, Ticks::beats(8), 90, 100);
    own.notes.push(n);
    p.tracks[0].clips.push(own);
    let mut e = Ears::new(&p, &[], false);
    e.rig.engine.play();
    e.rig.run(30_000);
    let mut told = e.take(0);
    assert_eq!(sounding(&told), [48, 90], "{told:?}");
    let mut q = e.song.clone();
    q.tracks[0].notes_from = None;
    e.rig.set(&q);
    e.rig.run(2_000);
    let after = e.take(0);
    told.extend(after.iter().cloned());
    assert_eq!(sounding(&told), [90], "its own note goes on: {after:?}");
    let last = |what: &str| after.iter().rev().find(|t| t.1.starts_with(what));
    assert_eq!(last("PitchBend").unwrap().1, "PitchBend 0.000");
    assert_eq!(last("Expression").unwrap().1, "Expression 1.000");
}

#[test]
fn a_key_held_on_a_track_that_begins_to_take_notes_is_let_go() {
    let mut p = layered(InstrumentKind::Fm);
    p.tracks[1].clips.clear();
    let from = p.tracks[0].notes_from.take();
    let (layer, source) = (p.tracks[0].id, p.tracks[1].id);
    let mut e = Ears::new(&p, &[], false);
    e.rig.engine.set_live_track(Some(source));
    e.rig.engine.set_live_echo(&[layer]);
    e.rig.run(64);
    e.clear();
    e.rig.engine.note_on(source, 62, 100);
    e.rig.run(300);
    let mut told = e.take(0);
    assert_eq!(sounding(&told), [62]);
    let mut q = e.song.clone();
    q.tracks[0].notes_from = from;
    e.rig.set(&q);
    e.rig.run(300);
    e.rig.engine.note_off(source, 62);
    e.rig.run(300);
    told.extend(e.take(0));
    assert!(sounding(&told).is_empty(), "{told:?}");
}

/// A layer with expression of its own, taken from in turn, on plug-ins that take offsets: what
/// each is told and where is the same at every block size, and nothing waits for what is told
/// ahead.
#[test]
fn expression_from_both_sides_is_told_in_the_order_of_its_samples() {
    let mut p = layered(InstrumentKind::Fm);
    let mut own = p.make_clip("Own", Ticks::ZERO, Ticks::beats(8));
    let mut n = p.make_note(Ticks::ZERO, Ticks::beats(8), 90, 100);
    n.expr = curve(3).boxed();
    own.notes.push(n);
    p.tracks[0].clips.push(own);
    let mut third = p.make_track("Third");
    third.notes_from = Some(NotesFrom::of(p.tracks[0].id));
    p.tracks.push(third);
    let told = |offsets: bool| {
        let mut e = Ears::new(&p, &[], offsets);
        e.clear();
        e.rig.engine.play();
        e.rig.run(90_000);
        assert_eq!(e.rig.engine.stats().dropped_events, 0);
        [0, 2].map(|t| {
            let mut told = e.take(t);
            // At one sample, the order of two tracks' values is nobody's.
            told.sort();
            told
        })
    };
    let (whole, cut) = (told(true), told(false));
    for (t, (a, b)) in whole.iter().zip(&cut).enumerate() {
        assert!(a.len() > 60, "track {t}");
        let d = a.iter().zip(b).position(|(x, y)| x != y);
        assert!(
            a.len() == b.len() && d.is_none(),
            "track {t}: {:?}",
            d.map(|i| (&a[i], &b[i]))
        );
    }
}

/// Around a loop, through a latency: each lap's notes are told with that lap, though the first
/// of a lap are played while the one before is still heard.
#[test]
fn a_received_note_says_the_lap_it_was_played_in() {
    let mut p = layered(InstrumentKind::Fm);
    p.loop_enabled = true;
    p.loop_region = Some(LoopRegion {
        start: Ticks::ZERO,
        end: Ticks::beats(2),
    });
    p.tracks[0].armed = true;
    let late = p.make_effect(EffectKind::Limiter);
    let mut strip = p.make_strip("Late");
    strip.effects.push(late);
    p.strips.push(strip);
    let source = p.tracks[1].id;
    let mut e = Ears::new(&p, &[], false);
    assert!(e.rig.engine.stats().latency_samples > 0);
    e.rig.engine.set_live_track(Some(source));
    let lap = (2.0 * 60.0 / p.tempo_bpm * SR) as usize;
    // From the start, and from the middle of the third lap: its own laps, from 0.
    for rolling in [false, true] {
        e.rig.engine.stop();
        e.rig.engine.seek(Ticks::ZERO);
        e.rig.run(64);
        if rolling {
            e.rig.engine.play();
            e.rig.run(lap * 2 + lap / 2);
        }
        let _ = e.rig.engine.take_received();
        e.rig.engine.set_recording(true);
        if !rolling {
            e.rig.engine.play();
        }
        e.rig.run(lap * 2 + lap / 4);
        let (took, _) = e.rig.engine.take_received();
        e.rig.engine.set_recording(false);
        let starts = |lap: u32| -> Vec<i64> {
            took.iter()
                .filter(|n| n.lap == lap && n.what.velocity > 0)
                .map(|n| n.what.tick.0)
                .collect()
        };
        let whole: Vec<i64> = p.tracks[1].clips[0]
            .notes
            .iter()
            .map(|n| n.start.0)
            .filter(|t| *t < Ticks::beats(2).0)
            .collect();
        assert_eq!(whole.len(), 4);
        assert_eq!(starts(1), whole, "rolling {rolling}: {took:?}");
        assert_eq!(starts(2)[0], 0, "rolling {rolling}");
        assert!(took.iter().all(|n| n.lap <= 3));
        if !rolling {
            assert_eq!(starts(0), whole);
        }
    }
}

/// A take that begins in the middle of a lane begins with its value, wherever the playback
/// began.
#[test]
fn a_take_begins_with_the_controllers_in_force() {
    let mut p = held();
    p.tracks[1].clips[0].lanes = vec![ClipLane::new(
        LaneKind::Cc(11),
        vec![pt(0.0, 0.25), pt(0.01, 0.25)],
    )];
    p.tracks[0].armed = true;
    for rolling in [false, true] {
        let mut e = Ears::new(&p, &[], false);
        e.rig.engine.seek(Ticks::beats(2));
        if rolling {
            e.rig.engine.play();
            e.rig.run(5_000);
        }
        e.rig.engine.set_recording(true);
        e.rig.engine.play();
        e.rig.run(5_000);
        let (_, took) = e.rig.engine.take_received();
        let first = took.first().unwrap_or_else(|| panic!("rolling {rolling}"));
        assert_eq!(first.what.kind, LaneKind::Cc(11));
        assert!((first.what.value - 0.25).abs() < 0.01, "{first:?}");
        assert!(first.what.tick >= Ticks::beats(2));
    }
}

/// From `notes_until` on a follower begins none of its source's notes; those it holds end.
#[test]
fn a_projection_says_where_a_recorded_layer_plays_its_own() {
    let p = layered(InstrumentKind::Fm);
    let mut e = Ears::new(&p, &[], false);
    let mut s = (*e.rig.engine.compile(&e.song, 2)).clone();
    s.tracks[0].notes_until = Some(Ticks::beats(2));
    e.rig.engine.set_snapshot(Arc::new(s));
    e.clear();
    e.rig.engine.play();
    e.rig.run(120_000);
    let (layer, source) = (e.take(0), e.take(1));
    let ons = |t: &[(u64, String)]| t.iter().filter(|x| x.1.starts_with("on")).count();
    assert_eq!(ons(&layer), 4, "{layer:?}");
    assert!(ons(&source) > 8);
    assert!(sounding(&layer).is_empty());
}
