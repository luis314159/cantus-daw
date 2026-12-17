//! The notes a hosted plug-in makes, played by another track (round 50, ADR 0191), through the
//! whole host: the test synth sends every note it is given out again a fifth higher, and the
//! track that takes what the plug-in plays sounds, to the bit, as with those fifths written.

mod support;
use cantus_core::notes_from::{NoteTap, NotesFrom};
use cantus_core::*;
use cantus_engine::{render_with_instruments, RenderOptions};
use support::*;

const FRAMES: usize = 96_000;

/// The chord's track and a second one, both on the test synth. The second takes the first's
/// notes at `tap`; with `None` it has no source and its `clips` are the chord a fifth up.
fn rig(tap: Option<NoteTap>) -> Rig {
    let mut p = chord_project();
    let source = p.tracks[0].id;
    let mut layer = p.make_track("Layer");
    match tap {
        Some(tap) => {
            layer.notes_from = Some(NotesFrom {
                tap,
                ..NotesFrom::of(source)
            })
        }
        None => {
            let mut clips = p.tracks[0].clips.clone();
            for c in &mut clips {
                c.id = ClipId(p.alloc_id());
                for n in &mut c.notes {
                    n.id = NoteId(p.alloc_id());
                    n.pitch += 7;
                }
            }
            layer.clips = clips;
        }
    }
    let layer_id = layer.id;
    p.tracks.push(layer);
    let mut rig = Rig::new(p, host_with_synth());
    rig.set_synth(source);
    rig.set_synth(layer_id);
    rig.settle();
    rig
}

#[test]
fn a_hosted_instruments_own_notes_play_the_track_that_takes_them() {
    let mut twin = rig(None);
    let mut layered = rig(Some(NoteTap::Generated));
    let written = twin.play(FRAMES, 256);
    assert!(peak(&written) > 0.05);
    for block in [256, 64, 1000] {
        let played = layered.play(FRAMES, block);
        assert_eq!(differing(&played, &written), 0, "block {block}");
        layered.settle();
    }
    assert_eq!(layered.engine.stats().dropped_events, 0);
    // And what it plays itself is another sound: the tap is heard.
    let unison = rig(Some(NoteTap::Played)).play(FRAMES, 256);
    assert!(differing(&unison, &written) > 0);
}

/// The bounce is what was heard: the render's own instances are asked for their notes too.
#[test]
fn an_offline_render_plays_the_notes_a_plug_in_makes() {
    let mut layered = rig(Some(NoteTap::Generated));
    let played = layered.play(FRAMES, 256);
    let units = layered.host.render_instruments(layered.bus.project(), SR);
    assert_eq!(units.len(), 2);
    let snapshot = std::sync::Arc::new(Snapshot::compile(layered.bus.project(), 1));
    let opts = RenderOptions {
        block_frames: 333,
        tail_seconds: 1.0,
        ..Default::default()
    };
    let rendered = render_with_instruments(snapshot, &opts, Vec::new(), units)
        .unwrap()
        .samples;
    layered.host.finish_render();
    assert_eq!(differing(&played, &rendered[..played.len()]), 0);
}

/// Stopped in the middle of the chord: the source's plug-in lets its notes go, and so does who
/// took them — nothing sounds on.
#[test]
fn a_stop_lets_go_of_the_notes_a_plug_in_made() {
    let mut layered = rig(Some(NoteTap::Generated));
    layered.play(30_000, 256);
    layered.settle();
    assert_eq!(peak(&layered.block(4_096)), 0.0);
}
