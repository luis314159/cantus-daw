//! Round 50, ADR 0191 — what an armed layer records of the notes it receives, in the app and the
//! real engine wiring, with a latency in the mix: around a loop, merged into one clip, punched,
//! and into a session slot. (The review of round 50 found each of these wrong once.)

mod paths_rig;

use cantus_core::audio::{RecordSettings, TakeMode};
use cantus_core::notes_from::NotesFrom;
use cantus_core::session::*;
use cantus_core::*;
use cantus_engine::messages::SessionMsg;
use cantus_engine::{EngineMessage, Processor};
use paths_rig::*;

const BEAT: i64 = PPQ;

/// *Chords* plays a quarter note on every beat of sixteen, its pitch saying which; *Strings*,
/// armed, takes them. A limiter's look-ahead in the mix: what is rendered is ahead of what is
/// heard.
fn song(set: impl FnOnce(&mut Project)) -> (Rig, Processor, TrackId, TrackId) {
    let mut p = Project::new("layers");
    p.tempo_bpm = 120.0;
    p.loop_enabled = false;
    let mut a = p.make_track("Chords");
    let mut c = p.make_clip("phrase", Ticks::ZERO, Ticks::beats(16));
    for beat in 0..16 {
        let n = p.make_note(Ticks::beats(beat), Ticks::beats(1), 48 + beat as u8, 100);
        c.notes.push(n);
    }
    a.clips.push(c);
    let mut b = p.make_track("Strings");
    b.notes_from = Some(NotesFrom::of(a.id));
    b.armed = true;
    let ids = (a.id, b.id);
    p.tracks.push(a);
    p.tracks.push(b);
    let late = p.make_effect(EffectKind::Limiter);
    let mut strip = p.make_strip("Late");
    strip.effects.push(late);
    p.strips.push(strip);
    set(&mut p);
    let (mut r, mut proc_) = Rig::with_engine(p);
    r.app.select_track(ids.1);
    r.idle(4);
    run(&mut r, &mut proc_, 8);
    assert!(r.app.engine.stats().latency_samples > 0);
    (r, proc_, ids.0, ids.1)
}

/// Blocks of 256 frames, the window a frame after each third.
fn run(r: &mut Rig, proc_: &mut Processor, blocks: usize) {
    for i in 0..blocks {
        let mut buf = [0f32; 256 * 2];
        proc_.process(&mut buf, 2);
        if i % 3 == 0 {
            r.idle(1);
        }
    }
}

/// Run until the playhead heard has passed `tick`.
fn run_to(r: &mut Rig, proc_: &mut Processor, tick: i64) {
    for _ in 0..4_000 {
        if r.app.engine.position().0 >= tick {
            return;
        }
        run(r, proc_, 1);
        r.idle(1);
    }
    panic!("never reached {tick}");
}

fn run_around(r: &mut Rig, proc_: &mut Processor) {
    let mut last = r.app.engine.position();
    for _ in 0..4_000 {
        run(r, proc_, 1);
        r.idle(1);
        let now = r.app.engine.position();
        if now < last {
            return;
        }
        last = now;
    }
    panic!("never came round");
}

/// A clip's notes that its window plays: `(beat on the timeline, pitch)`.
fn heard(c: &Clip) -> Vec<(i64, u8)> {
    let mut out: Vec<(i64, u8)> = (c.notes.iter())
        .map(|n| (c.start + n.start - c.offset, n.pitch))
        .filter(|(at, _)| *at >= c.start && *at < c.end())
        .map(|(at, p)| {
            assert_eq!(at.0 % BEAT, 0, "on its beat: {at:?}");
            (at.0 / BEAT, p)
        })
        .collect();
    out.sort_unstable();
    out
}

fn four(p: &mut Project) {
    p.loop_enabled = true;
    p.loop_region = Some(LoopRegion {
        start: Ticks::ZERO,
        end: Ticks::beats(4),
    });
}

#[test]
fn each_lap_of_a_loop_is_a_take_with_all_its_notes() {
    let (mut r, mut e, _, b) = song(four);
    r.app.start_recording();
    run_around(&mut r, &mut e);
    run_around(&mut r, &mut e);
    run_to(&mut r, &mut e, 2 * BEAT + 100);
    r.app.stop_recording();
    let t = r.app.project().track(b).unwrap();
    assert_eq!(t.clips.len(), 3, "a take a lap");
    let mut takes: Vec<_> = (t.clips.iter()).map(heard).collect();
    takes.sort_by_key(|t| std::cmp::Reverse(t.len()));
    let whole = [(0, 48), (1, 49), (2, 50), (3, 51)];
    assert_eq!(takes[0], whole);
    assert_eq!(takes[1], whole);
    // The last, stopped in its third beat: what was heard of it, nothing rendered past it.
    assert_eq!(takes[2], whole[..3]);
    assert_eq!(t.notes_from, None);
}

/// Merged into one clip — *Overdub*, or a loop with its takes off — the song's notes go in once,
/// also when the recording began in the middle of the loop; the keys of every lap are all kept.
#[test]
fn merged_laps_keep_the_songs_notes_once_and_every_key() {
    for (mode, from) in [(TakeMode::Overdub, 0), (TakeMode::Stack, 2)] {
        let (mut r, mut e, a, b) = song(|p| {
            four(p);
            p.recording = RecordSettings {
                take_mode: mode,
                loop_takes: false,
                ..p.recording.clone()
            };
        });
        r.app.select_track(a);
        r.app.engine.set_live_track(Some(a));
        r.app.engine.seek(Ticks::beats(from));
        run(&mut r, &mut e, 2);
        r.app.start_recording();
        for lap in 0..2 {
            run_around(&mut r, &mut e);
            run_to(&mut r, &mut e, BEAT / 2);
            r.app.engine.note_on(a, 80 + lap, 100);
            run(&mut r, &mut e, 20);
            r.app.engine.note_off(a, 80 + lap);
            run(&mut r, &mut e, 20);
        }
        run_to(&mut r, &mut e, 3 * BEAT);
        r.app.stop_recording();
        let t = r.app.project().track(b).unwrap();
        assert_eq!(t.clips.len(), 1, "{mode:?}");
        let mut pitches: Vec<u8> = t.clips[0].notes.iter().map(|n| n.pitch).collect();
        pitches.sort_unstable();
        assert_eq!(pitches, [48, 49, 50, 51, 80, 81], "{mode:?} from {from}");
    }
}

/// A layer that received notes only before the punch recorded none of them: it goes on taking
/// them.
#[test]
fn notes_outside_the_punch_let_nothing_go() {
    let (mut r, mut e, a, b) = song(|p| {
        p.tracks[0].clips[0].notes.truncate(1);
        p.recording.punch_enabled = true;
        p.recording.punch = Some(LoopRegion {
            start: Ticks::beats(2),
            end: Ticks::beats(4),
        });
    });
    r.app.start_recording();
    run_to(&mut r, &mut e, 3 * BEAT);
    r.app.stop_recording();
    let t = r.app.project().track(b).unwrap();
    assert_eq!((t.clips.len(), t.notes_from), (0, Some(NotesFrom::of(a))));
}

/// Into a slot while the song plays: the first beat's note, rendered before the boundary is
/// heard, is there; and from the end of the recording its own clip plays the notes, its source
/// no more — once each.
#[test]
fn a_layer_recorded_into_a_slot_has_its_first_beat_and_plays_on_once() {
    let mut scene = SceneId(0);
    let (mut r, mut e, _, b) = song(|p| {
        scene = SceneId(p.alloc_id());
        p.session.scenes.push(Scene::new(scene, ""));
        p.session.settings.fixed_bars = Some(1);
    });
    let slot = SlotRef::new(b, scene);
    r.app.engine.play();
    run_to(&mut r, &mut e, BEAT);
    r.app
        .engine
        .send(EngineMessage::Session(SessionMsg::Record { slot }));
    r.idle(1);
    run_to(&mut r, &mut e, 8 * BEAT - 60);
    // Laid ahead: the projection says from where the layer plays its own.
    let own = r.app.own_notes_from();
    assert_eq!(own, Some((b, Ticks::beats(8))));
    run_to(&mut r, &mut e, 9 * BEAT);
    assert!(!r.app.is_recording());
    let p = r.app.project();
    let c = &p.slot_clip(slot).expect("recorded").clip;
    let mut got: Vec<(i64, u8)> = (c.notes.iter())
        .map(|n| (n.start.0 / BEAT, n.pitch))
        .collect();
    got.sort_unstable();
    assert_eq!(got, [(0, 52), (1, 53), (2, 54), (3, 55)]);
    assert_eq!(p.track(b).unwrap().notes_from, None);
}
