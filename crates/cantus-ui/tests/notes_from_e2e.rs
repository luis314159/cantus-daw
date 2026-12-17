//! Round 50, ADR 0191, through `CantusApp::assemble` and the real engine wiring: the notes of
//! one track playing another reached as a user reaches them — *Notes from* in the inspector
//! and its list, the mark on the header, *Add a layer…* in the track's menu and the picker,
//! *Write the notes it receives*, an armed layer recording what it hears — and heard.

mod paths_rig;

use cantus_core::notes_from::NotesFrom;
use cantus_core::{Command, Project, Ticks, TrackId};
use cantus_engine::Processor;
use cantus_ui::picker::{PickChoice, PickPurpose};
use egui::{pos2, Rect};
use paths_rig::*;

/// *Chords* with a bar of notes, *Strings* with none, both on Firmus.
fn song() -> (Project, TrackId, TrackId) {
    let mut p = Project::new("layers");
    p.tempo_bpm = 120.0;
    p.loop_enabled = false;
    let mut a = p.make_track("Chords");
    let mut c = p.make_clip("phrase", Ticks::ZERO, Ticks::beats(8));
    for beat in [0, 2, 4, 6] {
        c.notes
            .push(p.make_note(Ticks::beats(beat), Ticks::beats(1), 60, 100));
    }
    a.clips.push(c);
    let b = p.make_track("Strings");
    let ids = (a.id, b.id);
    p.tracks.push(a);
    p.tracks.push(b);
    (p, ids.0, ids.1)
}

fn rig() -> (Rig, Processor, TrackId, TrackId) {
    let (p, a, b) = song();
    let (mut r, proc_) = Rig::with_engine(p);
    r.app.select_track(b);
    r.idle(4);
    (r, proc_, a, b)
}

/// Run the engine `blocks` blocks, the window a frame every third, and return what is heard.
fn run(r: &mut Rig, proc_: &mut Processor, blocks: usize) -> f32 {
    let mut peak = 0.0f32;
    for i in 0..blocks {
        let mut buf = [0f32; 512 * 2];
        proc_.process(&mut buf, 2);
        peak = buf.iter().fold(peak, |m, x| m.max(x.abs()));
        if i % 3 == 0 {
            r.idle(1);
        }
    }
    peak
}

fn inspector(r: &Rig) -> Rect {
    let label = r.must("Notes from");
    Rect::from_min_max(pos2(label.left() - 8.0, 0.0), r.size.to_pos2())
}

fn source(r: &Rig, t: TrackId) -> Option<TrackId> {
    (r.app.project().track(t).unwrap().notes_from).map(|f| f.track)
}

#[test]
fn the_inspector_s_list_gives_a_track_another_s_notes_and_they_sound() {
    let (mut r, mut proc_, a, b) = rig();
    // The source silenced: what is heard is the layer.
    r.app.exec(Command::SetTrackMute { id: a, muted: true });
    r.app.sync_engine();
    r.app.toggle_play();
    assert!(run(&mut r, &mut proc_, 60) < 1e-6, "nothing to play yet");
    r.app.toggle_play();
    run(&mut r, &mut proc_, 40);

    let at = inspector(&r);
    let field = r.must_in("This track", at);
    r.click(field.center());
    r.idle(2);
    r.shot("notes-from-list");
    let row = r.must("The notes of another track");
    let chords = r.must_in(
        "Chords",
        Rect::from_min_size(row.min, egui::vec2(400.0, 200.0)),
    );
    r.click(chords.center());
    r.idle(3);
    assert_eq!(source(&r, b), Some(a));
    assert!(r.app.notes_from.menu.is_none(), "the list closes");
    r.must_in("Takes", inspector(&r));
    r.shot("notes-from-rows");

    r.app.seek(Ticks::ZERO);
    r.app.sync_engine();
    r.app.toggle_play();
    assert!(run(&mut r, &mut proc_, 60) > 0.01, "the layer is heard");
    r.app.toggle_play();
    run(&mut r, &mut proc_, 4);

    // One step back, and it plays its own again.
    r.app.undo();
    assert_eq!(source(&r, b), None);
}

#[test]
fn the_header_names_the_source_and_its_mark_opens_the_same_list() {
    let (mut r, _proc, a, b) = rig();
    let hit = |r: &Rig, t: TrackId| {
        let hits = r.app.arrangement.header_hits();
        *hits.iter().find(|h| h.track == t).expect("its header")
    };
    assert_eq!(hit(&r, b).from, None);
    r.app.take_notes_from(b, Some(a));
    r.idle(3);
    let mark = hit(&r, b).from.expect("the mark");
    assert!(hit(&r, b).row.contains_rect(mark));
    assert_eq!(hit(&r, a).from, None);
    r.must_in("Chords", mark.expand(4.0));
    r.click(mark.center());
    r.idle(2);
    assert_eq!(r.app.notes_from.menu.map(|m| m.0), Some(b));
    // *This track*, from there: its own notes again.
    let others = r.must("The notes of another track");
    let above = Rect::from_min_max(
        pos2(others.left() - 20.0, others.top() - 60.0),
        pos2(others.right() + 120.0, others.top()),
    );
    let own = r.must_in("This track", above);
    r.click(own.center());
    r.idle(3);
    assert_eq!(source(&r, b), None);
    assert_eq!(hit(&r, b).from, None);
}

#[test]
fn a_layer_is_one_step_and_lands_under_its_source() {
    let (mut r, _proc, a, _) = rig();
    let steps = r.app.bus.history().len();
    r.app.add_layer(a);
    r.idle(3);
    assert!(r.texts.iter().any(|t| t.text.contains("Add a layer")));
    r.app
        .apply_pick(PickPurpose::AddLayer { source: a }, PickChoice::Firmus);
    r.idle(3);
    let p = r.app.project();
    assert_eq!(p.tracks.len(), 3);
    let layer = &p.tracks[1];
    assert_eq!(layer.name, "Chords \u{b7} layer");
    assert_eq!(layer.notes_from, Some(NotesFrom::of(a)));
    assert_eq!(r.app.selected_track, Some(layer.id));
    assert_eq!(r.app.bus.history().len(), steps + 1);
    r.app.undo();
    assert_eq!(r.app.project().tracks.len(), 2);
}

#[test]
fn writing_what_it_receives_leaves_each_note_once() {
    let (mut r, _proc, a, b) = rig();
    r.app.take_notes_from(b, Some(a));
    assert!(r.app.write_received_notes(b));
    let p = r.app.project();
    let notes = |t: TrackId| p.track(t).unwrap().clips[0].notes.len();
    assert_eq!((source(&r, b), notes(a), notes(b)), (None, 4, 4));
    r.app.undo();
    assert_eq!(source(&r, b), Some(a));
    assert!(r.app.project().track(b).unwrap().clips.is_empty());
}

/// An armed layer keeps what it heard, where it heard it, and plays it from then on alone.
#[test]
fn an_armed_layer_records_the_notes_it_receives() {
    let (mut r, mut proc_, a, b) = rig();
    r.app.take_notes_from(b, Some(a));
    r.app.toggle_arm(b, true);
    r.app.sync_engine();
    r.idle(2);
    run(&mut r, &mut proc_, 4);
    r.app.start_recording();
    // Four beats and a half at 120 BPM: three notes begun, the third still held.
    run(&mut r, &mut proc_, 211);
    r.app.stop_recording();
    r.idle(2);
    let t = r.app.project().track(b).unwrap();
    assert_eq!(t.notes_from, None, "it lets go: each note sounds once");
    let mut heard: Vec<(i64, i64, u8)> = (t.clips.iter())
        .flat_map(|c| {
            (c.notes.iter()).map(|n| ((c.start + n.start - c.offset).0, n.length.0, n.pitch))
        })
        .collect();
    heard.sort_unstable();
    let beat = Ticks::beats(1).0;
    assert_eq!(heard.len(), 3, "{heard:?}");
    for (i, (start, length, pitch)) in heard.iter().enumerate() {
        assert_eq!((*start, *pitch), (2 * beat * i as i64, 60), "{heard:?}");
        assert!(*length > 0 && *length <= beat, "{heard:?}");
    }
    assert_eq!((heard[0].1, heard[1].1), (beat, beat));
    // One step: the take and the letting go.
    r.app.undo();
    let t = r.app.project().track(b).unwrap();
    assert_eq!((t.clips.len(), t.notes_from), (0, Some(NotesFrom::of(a))));
}

/// The keyboard plays the source; the armed layer keeps what reached it, once.
#[test]
fn keys_that_reach_a_layer_through_its_source_are_recorded_once() {
    let (mut r, mut proc_, a, b) = rig();
    r.app.take_notes_from(b, Some(a));
    let clip = r.app.project().track(a).unwrap().clips[0].id;
    r.app.exec(Command::RemoveClip { track: a, clip });
    for t in [a, b] {
        if !r.app.project().track(t).unwrap().armed {
            r.app.toggle_arm(t, false);
        }
    }
    r.app.select_track(a);
    r.idle(2);
    r.app.start_recording();
    run(&mut r, &mut proc_, 20);
    r.app.engine.note_on(a, 67, 100);
    run(&mut r, &mut proc_, 20);
    r.app.engine.note_off(a, 67);
    run(&mut r, &mut proc_, 20);
    r.app.stop_recording();
    let p = r.app.project();
    for t in [a, b] {
        let n: Vec<u8> = (p.track(t).unwrap().clips.iter())
            .flat_map(|c| c.notes.iter().map(|n| n.pitch))
            .collect();
        assert_eq!(n, [67], "{:?}", p.track(t).unwrap().name);
    }
}
