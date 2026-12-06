//! r45 fix-engine — the roll's first review, B-M2: Gravis's String engine plays a note on the
//! string the note names (the tab's `NoteTech::string`, MusicXML's numbering, 1 the highest)
//! when that string sounds it, else on its own fingering's string — so the tab never shows a
//! string the bass does not play. Through the engine: a snapshot compiled from a project,
//! played by the processor, Gravis's own telemetry naming the string sounding (`tel::STRING`,
//! lowest string 0), and the audio.
//!
//! A note without a named string plays as before, to the bit (the Gravis goldens and the
//! null tests in `inst_bass.rs` stay as they were; here: a technique without a string, and
//! block sizes).

use cantus_core::play_profile::{tech, NoteTech};
use cantus_core::*;
use cantus_engine::inst::bass::tel;
use cantus_engine::*;
use std::sync::Arc;

const SR: f64 = 48_000.0;

/// A Gravis on its String engine (4 strings E A D G: 28 33 38 43, low first), one note of
/// `pitch` a beat long, naming `string` when given (and a palm-mute technique when `other`).
fn song(pitch: u8, string: Option<u8>, other: bool) -> (Project, TrackId) {
    let mut p = Project::new("gravis");
    let mut t = p.make_track("Bass");
    let mut spec = cantus_core::inst::NativeSpec::new(InstrumentKind::Bass);
    spec.set("engine", 2.0);
    t.instrument = InstrumentSpec::Native(spec);
    let mut c = p.make_clip("line", Ticks::ZERO, Ticks::beats(2));
    let mut n = p.make_note(Ticks::ZERO, Ticks::beats(1), pitch, 100);
    let mut te = if other {
        NoteTech::of(tech::PALM_MUTE)
    } else {
        NoteTech::EMPTY
    };
    te.string = string;
    n.tech = te.non_empty();
    c.notes.push(n);
    t.clips.push(c);
    let id = t.id;
    p.tracks.push(t);
    (p, id)
}

/// The string Gravis reports sounding a quarter of a second into the note, through the
/// live engine.
fn sounding_string(p: &Project, track: TrackId) -> f32 {
    let (mut engine, mut proc_) = EngineHandle::manual(SR);
    let snap = engine.compile(p, 1);
    engine.set_snapshot(snap);
    engine.set_instrument_probe(Some(track));
    let mut buf = vec![0f32; 512 * 2];
    for _ in 0..4 {
        proc_.process(&mut buf, 2);
        engine.poll();
    }
    engine.play();
    for _ in 0..24 {
        proc_.process(&mut buf, 2);
        engine.poll();
    }
    engine.meters().inst[tel::STRING]
}

fn offline(p: &Project, block: usize) -> Vec<f32> {
    let opts = RenderOptions {
        end: Some(Ticks::beats(2)),
        block_frames: block,
        tail_seconds: 0.0,
        ..Default::default()
    };
    render(Arc::new(Snapshot::compile(p, 1)), &opts)
        .unwrap()
        .samples
}

fn bits(x: &[f32]) -> Vec<u32> {
    x.iter().map(|v| v.to_bits()).collect()
}

#[test]
fn a_note_named_on_a_string_sounds_from_that_string() {
    // D2 (38): the open D string by Gravis's own fingering; named on the A string (3), its
    // fifth fret; on the E string (4), its tenth.
    let (p, t) = song(38, None, false);
    let own = sounding_string(&p, t);
    assert_eq!(own, 2.0, "Gravis's own choice: the open D");
    for (named, index) in [(3u8, 1.0f32), (4, 0.0)] {
        let (p, t) = song(38, Some(named), false);
        assert_eq!(sounding_string(&p, t), index, "string {named}");
    }
    // Another string, another sound: the same pitch fretted on the A string is not the open D.
    let open = offline(&song(38, None, false).0, 256);
    let fretted = offline(&song(38, Some(3), false).0, 256);
    assert!(open.iter().any(|v| *v != 0.0));
    assert_ne!(bits(&open), bits(&fretted));
}

#[test]
fn a_string_that_cannot_sound_the_note_leaves_gravis_its_own_choice() {
    // A1 (33) on the G string (1, open 43): below it. Gravis plays it where it would.
    let (p, t) = song(33, None, false);
    let own = sounding_string(&p, t);
    let (q, u) = song(33, Some(1), false);
    assert_eq!(sounding_string(&q, u), own);
    assert_eq!(bits(&offline(&q, 256)), bits(&offline(&p, 256)));
    // A string the bass does not have (a fifth on a four-string): the same.
    let (q, _) = song(33, Some(5), false);
    assert_eq!(bits(&offline(&q, 256)), bits(&offline(&p, 256)));
}

#[test]
fn a_note_naming_no_string_plays_as_before_at_every_block_size() {
    // A technique Gravis does not play, without a string: not a sample moves.
    let plain = offline(&song(38, None, false).0, 256);
    let marked = offline(&song(38, None, true).0, 256);
    assert_eq!(bits(&plain), bits(&marked));
    // A named string is block-size independent, to the bit.
    let named = offline(&song(38, Some(4), false).0, 256);
    for block in [61, 512, 1024] {
        assert_eq!(
            bits(&offline(&song(38, Some(4), false).0, block)),
            bits(&named)
        );
    }
}
