//! r48:motor (ADR 0188): the step's own rules, and what a snapshot compiles of it.

use super::*;
use crate::model::note_expr::{ExprKind, ExprPoint, NoteExpr, BEND_UNIT};
use crate::snapshot::{NoteEvent, Snapshot};
use crate::time::PPQ;

/// One track, one clip of four beats, `notes` as `(start, length, pitch)`.
fn song(notes: &[(i64, i64, u8)]) -> Project {
    let mut p = Project::new("step");
    let t = p.make_track("T");
    p.tracks.push(t);
    let mut c = p.make_clip("C", Ticks(0), Ticks::beats(4));
    for &(at, len, pitch) in notes {
        let n = p.make_note(Ticks(at), Ticks(len), pitch, 100);
        c.notes.push(n);
    }
    p.tracks[0].clips.push(c);
    p
}

fn set(p: &mut Project, i: usize, f: impl FnOnce(&mut NoteStep)) {
    let mut s = NoteStep::PLAIN;
    f(&mut s);
    p.tracks[0].clips[0].notes[i].step = s.stored();
}

fn events(p: &Project) -> Vec<NoteEvent> {
    Snapshot::compile(p, 1).tracks[0].events.clone()
}

fn ons(p: &Project) -> Vec<NoteEvent> {
    events(p).into_iter().filter(|e| e.is_on()).collect()
}

#[test]
fn the_four_defaults_are_no_step_and_are_not_written() {
    assert_eq!(NoteStep::PLAIN.stored(), None);
    for p in StepProp::ALL {
        let (lo, hi) = p.range();
        assert!((lo..=hi).contains(&p.rest()));
        for v in [lo, hi] {
            let s = NoteStep::PLAIN.with(p, v);
            assert!(s.is_valid());
            assert_eq!(s.get(p), v);
            assert_eq!(s.stored().is_none(), v == p.rest());
        }
        assert_eq!(NoteStep::PLAIN.with(p, hi + 50).get(p), hi);
        assert_eq!(NoteStep::PLAIN.with(p, lo - 50).get(p), lo);
    }
    let mut p = song(&[(0, 240, 60)]);
    let plain = serde_json::to_value(&p.tracks[0].clips[0].notes[0]).unwrap();
    assert!(plain.get("step").is_none(), "{plain}");
    set(&mut p, 0, |s| s.fine = -7);
    let n = serde_json::to_value(&p.tracks[0].clips[0].notes[0]).unwrap();
    assert_eq!(n["step"], serde_json::json!({ "fine": -7 }));
    let back: Note = serde_json::from_value(n).unwrap();
    assert_eq!(back, p.tracks[0].clips[0].notes[0]);
}

/// The null rule: a song with no step compiles the very events it did, and one whose steps
/// are all at their defaults compiles the same.
#[test]
fn a_song_without_steps_carries_none() {
    let p = song(&[(0, 240, 60), (480, 240, 64)]);
    assert!(events(&p).iter().all(|e| e.step.is_none()));
    let mut q = p.clone();
    for n in &mut q.tracks[0].clips[0].notes {
        n.step = Some(NoteStep::PLAIN);
    }
    assert_eq!(events(&q), events(&p));
}

#[test]
fn a_chance_is_drawn_the_same_each_time_and_anew_each_pass() {
    let p = |chance, dice| StepPlay {
        chance,
        pan: 0,
        fine: 0,
        dice,
    };
    for pass in 0..200 {
        assert!(p(100, 7).plays(pass));
        assert!(!p(0, 7).plays(pass));
    }
    // About as often as it says, over passes and over notes.
    for chance in [10u8, 50, 90] {
        let by_pass = (0..2000).filter(|k| p(chance, 99).plays(*k)).count();
        let by_note = (0..2000u64).filter(|k| p(chance, mix(*k)).plays(0)).count();
        for n in [by_pass, by_note] {
            let want = 20 * usize::from(chance);
            assert!(n.abs_diff(want) < 100, "{chance} %: {n} of 2000");
        }
    }
    // A note that plays at a chance plays at every higher one.
    for d in 0..200u64 {
        let first = (0..=100).find(|c| p(*c, mix(d)).plays(3)).unwrap();
        assert!((first..=100).all(|c| p(c, mix(d)).plays(3)));
    }
}

/// A chance moves no other note's ordinal, tick or tag: only its own events say it.
#[test]
fn a_chance_changes_nothing_of_the_other_notes() {
    let plain = song(&[(0, 240, 60), (480, 240, 60), (960, 240, 60)]);
    let mut p = plain.clone();
    set(&mut p, 1, |s| s.chance = 50);
    let (a, b) = (events(&plain), events(&p));
    assert_eq!(a.len(), b.len());
    for (x, y) in a.iter().zip(&b) {
        let mut y = *y;
        assert_eq!(y.step.is_some(), y.note == p.tracks[0].clips[0].notes[1].id);
        y.step = None;
        assert_eq!(*x, y);
    }
    // Its note-off draws what its note-on does.
    let s: Vec<_> = b.iter().filter_map(|e| e.step).collect();
    assert_eq!((s.len(), s[0]), (2, s[1]));
}

#[test]
fn a_repeat_is_equal_strikes_of_the_notes_length() {
    let mut p = song(&[(0, 960, 60), (PPQ * 2, 240, 62)]);
    set(&mut p, 0, |s| s.repeat = 3);
    let e = events(&p);
    let of: Vec<(i64, bool)> = e
        .iter()
        .filter(|e| e.pitch == 60)
        .map(|e| (e.tick.0, e.is_on()))
        .collect();
    assert_eq!(
        of,
        vec![
            (0, true),
            (320, false),
            (320, true),
            (640, false),
            (640, true),
            (960, false)
        ]
    );
    let on = ons(&p);
    let tags: std::collections::BTreeSet<u64> = on.iter().map(|e| e.note.0).collect();
    assert_eq!(tags.len(), on.len(), "each strike its own voice");
    assert_eq!(on[0].note, p.tracks[0].clips[0].notes[0].id);
    assert_eq!(
        on.iter().map(|e| e.ordinal).collect::<Vec<_>>(),
        [0, 1, 2, 0]
    );
    // As many ticks as it has, whatever the count; a strike of no length is not one.
    for len in 1..20 {
        for repeat in 1..=MAX_REPEAT {
            let s = NoteStep {
                repeat,
                ..NoteStep::PLAIN
            };
            let v: Vec<_> = strikes(Some(s), Ticks(len)).collect();
            assert_eq!(v.iter().map(|x| x.2 .0).sum::<i64>(), len);
            assert!(v.iter().all(|x| x.2 .0 > 0));
        }
    }
}

/// Every strike of a repeated note draws one chance: the note plays, or it does not.
#[test]
fn a_repeated_note_is_one_draw() {
    let mut p = song(&[(0, 960, 60)]);
    set(&mut p, 0, |s| {
        s.repeat = 4;
        s.chance = 50;
    });
    let dice: std::collections::BTreeSet<u64> =
        ons(&p).iter().map(|e| e.step.unwrap().dice).collect();
    assert_eq!(dice.len(), 1);
}

/// A clip cut short cuts the strikes past its end, as it cuts a note.
#[test]
fn a_strike_past_the_clips_end_is_not_heard() {
    let mut p = song(&[(0, 960, 60)]);
    set(&mut p, 0, |s| s.repeat = 4);
    p.tracks[0].clips[0].length = Ticks(500);
    let e = events(&p);
    assert_eq!(ons(&p).len(), 3);
    assert!(e.iter().all(|e| e.tick.0 <= 500));
}

/// A looping clip's repetitions draw their own chances, and a linked copy its own.
#[test]
fn each_place_a_note_is_heard_draws_its_own_chance() {
    let mut p = song(&[(0, 240, 60)]);
    set(&mut p, 0, |s| s.chance = 50);
    p.tracks[0].clips[0].content_length = Some(Ticks(480));
    let mut copy = p.tracks[0].clips[0].clone();
    copy.id = ClipId(9_000);
    copy.start = Ticks::beats(4);
    p.tracks[0].clips.push(copy);
    let dice: std::collections::BTreeSet<u64> =
        ons(&p).iter().map(|e| e.step.unwrap().dice).collect();
    assert_eq!(dice.len(), ons(&p).len());
}

/// A bend drawn by hand keeps its shape across the strikes, its fine pitch under it; a note
/// with a fine pitch alone adds nothing to the stream (the voice is told as it starts).
#[test]
fn a_fine_pitch_goes_under_a_bend_drawn_by_hand() {
    let mut p = song(&[(0, 960, 60), (PPQ * 2, 240, 62)]);
    p.tracks[0].clips[0].notes[0].expr = NoteExpr {
        bend: vec![ExprPoint(0, 0), ExprPoint(960, 2 * BEND_UNIT)],
        ..NoteExpr::default()
    }
    .boxed();
    set(&mut p, 1, |s| s.fine = 50);
    let before = Snapshot::compile(&p, 1).tracks[0].expr.clone();
    assert!(before
        .iter()
        .all(|e| e.note == p.tracks[0].clips[0].notes[0].id));
    set(&mut p, 0, |s| s.fine = 50);
    let after = Snapshot::compile(&p, 1).tracks[0].expr.clone();
    assert_eq!(before.len(), after.len());
    for (a, b) in before.iter().zip(&after) {
        assert_eq!((a.tick, a.kind), (b.tick, ExprKind::Bend));
        assert!((b.value - a.value - 0.5).abs() < 1e-6);
    }
    // Split in two strikes: the second goes on where the first is, under its own tag.
    set(&mut p, 0, |s| s.repeat = 2);
    let s = Snapshot::compile(&p, 1);
    let second = ons(&p)[1];
    let first_value = s.tracks[0]
        .expr
        .iter()
        .find(|e| e.note == second.note)
        .unwrap();
    assert_eq!((first_value.tick, first_value.value), (Ticks(480), 1.0));
}

#[test]
fn the_command_is_whole_or_refused_and_its_inverse_exact() {
    let mut p = song(&[(0, 240, 60), (480, 240, 64)]);
    let before = p.clone();
    let (t, c) = (p.tracks[0].id, p.tracks[0].clips[0].id);
    let ids: Vec<NoteId> = p.tracks[0].clips[0].notes.iter().map(|n| n.id).collect();
    let cmd = command_for(&p, t, c, StepProp::Pan, &[(ids[0], -40), (ids[1], 0)]).unwrap();
    let back = cmd.apply(&mut p).unwrap();
    assert_eq!(p.tracks[0].clips[0].notes[0].step.unwrap().pan, -40);
    assert_eq!(p.tracks[0].clips[0].notes[1].step, None, "already there");
    let again = back.apply(&mut p).unwrap();
    assert_eq!(p.tracks, before.tracks);
    again.apply(&mut p).unwrap();
    assert!(command_for(&p, t, c, StepProp::Pan, &[(ids[0], -40)]).is_none());
    let after = p.clone();
    let bad = NoteStep {
        repeat: 9,
        ..NoteStep::PLAIN
    };
    for steps in [
        vec![(ids[1], None), (ids[1], None)],
        vec![(ids[1], None), (NoteId(9_999), None)],
        vec![(ids[1], Some(bad))],
    ] {
        let r = Command::SetNoteSteps {
            track: t,
            clip: c,
            prop: StepProp::Fine,
            steps,
        };
        assert!(r.apply(&mut p).is_err());
        assert_eq!(p.tracks, after.tracks, "refused whole");
    }
}

#[test]
fn a_hand_edited_step_is_put_right() {
    let mut p = song(&[(0, 240, 60), (480, 240, 64), (960, 240, 67)]);
    let n = &mut p.tracks[0].clips[0].notes;
    n[0].step = Some(NoteStep {
        chance: 200,
        repeat: 0,
        pan: -128,
        fine: 0,
    });
    n[1].step = Some(NoteStep::PLAIN);
    n[2].step = Some(NoteStep {
        fine: 12,
        ..NoteStep::PLAIN
    });
    assert_eq!(repair_project(&mut p), 2);
    let n = &p.tracks[0].clips[0].notes;
    assert_eq!(
        n[0].step,
        Some(NoteStep {
            pan: -100,
            ..NoteStep::PLAIN
        })
    );
    assert_eq!(n[1].step, None);
    assert_eq!(repair_project(&mut p), 0);
}

/// A choice an instrument cannot play is not offered.
#[test]
fn an_instrument_is_offered_what_it_plays() {
    use crate::{InstrumentKind, NativeSpec, PulsusParams};
    let mut p = song(&[]);
    let offered = |p: &Project| {
        StepProp::ALL
            .into_iter()
            .filter(|s| s.plays_on(p, &p.tracks[0]))
            .collect::<Vec<_>>()
    };
    use StepProp::*;
    p.tracks[0].instrument = InstrumentSpec::Pulsus(PulsusParams::default());
    assert_eq!(offered(&p), StepProp::ALL);
    p.tracks[0].instrument = InstrumentSpec::Firmus(Default::default());
    assert_eq!(offered(&p), [Chance, Repeat, Fine]);
    for (k, want) in [
        (InstrumentKind::Sampler, &StepProp::ALL[..]),
        (InstrumentKind::AcousticDrums, &StepProp::ALL[..]),
        (InstrumentKind::Bass, &[Chance, Repeat, Fine][..]),
        (InstrumentKind::Organ, &[Chance, Repeat][..]),
    ] {
        p.tracks[0].instrument = InstrumentSpec::Native(NativeSpec::new(k));
        assert_eq!(offered(&p), want, "{k:?}");
    }
}
