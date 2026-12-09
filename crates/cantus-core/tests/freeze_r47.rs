//! r47:drummer — round 47's fields in the freeze key (ADR 0064, ADR 0183; the integrated
//! review): a track's drum feel moves what it plays (keyed, and locked while frozen); a
//! recorder's kept takes change no sample (left out, so renaming one on a frozen strip
//! refuses nothing after it); a frozen root's output delay and device output are its own
//! live controls (left out, as its fader is).

use cantus_core::drumfeel::{DrumFeel, RowFeel};
use cantus_core::freeze::{self, FreezeTarget};
use cantus_core::fx::strip_rec::{RecTake, Takes};
use cantus_core::*;

/// A drum track on its own strip, the strip with a recorder.
struct Song {
    bus: CommandBus,
    drums: TrackId,
    strip: StripId,
    recorder: EffectId,
    /// An effect made for the master (not on it), with an id of its own.
    spare: EffectSlot,
}

fn song() -> Song {
    let mut p = Project::new("Freeze r47");
    let strip = p.strips[0].id;
    let mut t = p.make_track("Drums");
    t.strip = Some(strip);
    let mut c = p.make_clip("Groove", Ticks::ZERO, Ticks::beats(4));
    for k in 0..8 {
        c.notes
            .push(p.make_note(Ticks(k * PPQ / 2), Ticks(PPQ / 4), 42, 90));
    }
    t.clips.push(c);
    let drums = t.id;
    p.tracks.push(t);
    let rec = p.make_effect(EffectKind::Recorder);
    let recorder = rec.id;
    p.strip_mut(strip).unwrap().effects.push(rec);
    let spare = p.make_effect(EffectKind::Limiter);
    // The takes' files, in the pool (a take names one there).
    for k in 0..2u64 {
        p.audio_pool.push(AudioSource {
            id: AudioSourceId(100 + k),
            name: format!("take {k}"),
            path: format!("C:/rec/take {k}.wav"),
            sample_rate: 48_000,
            channels: 2,
            frames: 48_000,
            sha256: None,
            recorded: true,
        });
    }
    Song {
        bus: CommandBus::new(p),
        drums,
        strip,
        recorder,
        spare,
    }
}

fn freeze(bus: &mut CommandBus, t: FreezeTarget) {
    let cmd = freeze::freeze_commands(bus.project(), t).unwrap();
    bus.execute(cmd, Origin::User).unwrap();
    assert!(bus.project().frozen(t).is_some());
}

fn unfreeze(bus: &mut CommandBus, t: FreezeTarget) {
    bus.execute(freeze::unfreeze_command(t), Origin::User)
        .unwrap();
    assert!(bus.project().frozen(t).is_none());
}

fn swung(track: TrackId, swing: u8) -> Command {
    let mut row = RowFeel::new(42);
    row.swing = swing;
    Command::SetDrumFeel {
        track,
        feel: Some(Box::new(DrumFeel::new(track).with_row(row))),
    }
}

fn refused(bus: &mut CommandBus, cmd: Command) -> bool {
    let before = bus.project().clone();
    match bus.execute(cmd, Origin::User) {
        Err(CommandError::Frozen(_)) => {
            assert_eq!(bus.project(), &before, "a refusal changes nothing");
            true
        }
        Err(e) => panic!("refused for another reason: {e}"),
        Ok(_) => false,
    }
}

#[test]
fn a_tracks_drum_feel_is_in_the_key_and_locked_while_it_is_frozen() {
    let mut s = song();
    let (track, strip) = (FreezeTarget::Track(s.drums), FreezeTarget::Strip(s.strip));
    let plain = freeze::content_key(s.bus.project(), track).unwrap();
    // A feel moves the key of every render holding the track: its own, and its strip's.
    let strip_plain = freeze::content_key(s.bus.project(), strip).unwrap();
    s.bus.execute(swung(s.drums, 62), Origin::User).unwrap();
    let swung62 = freeze::content_key(s.bus.project(), track).unwrap();
    assert_ne!(swung62, plain);
    assert_ne!(
        freeze::content_key(s.bus.project(), strip).unwrap(),
        strip_plain
    );
    // Frozen, the feel is locked: a swing change is refused, naming the track.
    freeze(&mut s.bus, track);
    assert!(refused(&mut s.bus, swung(s.drums, 58)));
    assert!(refused(
        &mut s.bus,
        Command::SetDrumFeel {
            track: s.drums,
            feel: None
        }
    ));
    assert_eq!(freeze::consistent(s.bus.project()), Ok(()));
    // Unfrozen, changed, frozen again: another key — the old render is not reused.
    unfreeze(&mut s.bus, track);
    s.bus.execute(swung(s.drums, 58), Origin::User).unwrap();
    freeze(&mut s.bus, track);
    let again = s.bus.project().frozen(track).unwrap().content.clone();
    assert_ne!(again, swung62, "a new key for the new swing");
    // Undone to 62 % (unfreeze, the change, the freeze): the first key back, exactly.
    for _ in 0..3 {
        s.bus.undo().unwrap();
    }
    assert_eq!(
        freeze::content_key(s.bus.project(), track).unwrap(),
        swung62
    );
    // A track with no feel keys as before this round: no `drum_feel` in its subject.
    let mut q = song();
    let subject = freeze::subject(q.bus.project(), track_of(&q)).unwrap();
    assert!(!subject.to_string().contains("drum_feel"));
    q.bus.execute(swung(q.drums, 62), Origin::User).unwrap();
    let subject = freeze::subject(q.bus.project(), track_of(&q)).unwrap();
    assert!(subject.to_string().contains("drum_feel"));
}

fn track_of(s: &Song) -> FreezeTarget {
    FreezeTarget::Track(s.drums)
}

fn takes(names: &[&str]) -> Option<Box<Takes>> {
    Some(Box::new(Takes {
        list: names
            .iter()
            .enumerate()
            .map(|(k, n)| RecTake {
                id: k as u32,
                source: AudioSourceId(100 + k as u64),
                name: (*n).into(),
                at: None,
                frames: 48_000,
                first: 0,
                end: 48_000,
                gain_db: 0.0,
            })
            .collect(),
        next: names.len() as u32,
    }))
}

#[test]
fn a_recorders_takes_on_a_frozen_strip_change_no_key_and_refuse_nothing_after() {
    let mut s = song();
    let strip = FreezeTarget::Strip(s.strip);
    s.bus
        .execute(
            Command::SetRecTakes {
                strip: s.strip,
                effect: s.recorder,
                takes: takes(&["Toma 1"]),
            },
            Origin::User,
        )
        .unwrap();
    let before = freeze::content_key(s.bus.project(), strip).unwrap();
    freeze(&mut s.bus, strip);
    // A take named, another kept, one trimmed: the strip's sound is the same.
    for t in [takes(&["Riff"]), takes(&["Riff", "Toma 2"]), None] {
        s.bus
            .execute(
                Command::SetRecTakes {
                    strip: s.strip,
                    effect: s.recorder,
                    takes: t,
                },
                Origin::User,
            )
            .unwrap();
        assert_eq!(freeze::consistent(s.bus.project()), Ok(()));
        assert_eq!(freeze::content_key(s.bus.project(), strip).unwrap(), before);
    }
    // And a project-wide edit after it is not refused as frozen (it was: the key had moved).
    let bpm = s.bus.project().tempo_bpm;
    assert!(!refused(&mut s.bus, Command::SetTempo { bpm }));
    let limiter = s.spare.clone();
    assert!(!refused(
        &mut s.bus,
        Command::InsertEffect {
            strip: StripId::MASTER,
            index: 0,
            slot: Box::new(limiter),
        }
    ));
    assert_eq!(freeze::consistent(s.bus.project()), Ok(()));
}

#[test]
fn a_frozen_roots_output_delay_and_device_out_stay_live() {
    let mut s = song();
    let strip = FreezeTarget::Strip(s.strip);
    freeze(&mut s.bus, strip);
    let key = s.bus.project().frozen(strip).unwrap().content.clone();
    for cmd in [
        Command::SetStripDeviceOut {
            id: s.strip,
            out: Some(audio::DeviceOut::mono(3)),
        },
        Command::SetStripDelay {
            id: s.strip,
            delay_ms: 12.5,
        },
    ] {
        assert!(!refused(&mut s.bus, cmd), "its own live control");
        assert_eq!(freeze::consistent(s.bus.project()), Ok(()));
        assert_eq!(freeze::content_key(s.bus.project(), strip).unwrap(), key);
    }
    // A project-wide edit after them is judged on its own, not refused for a key they moved.
    let bpm = s.bus.project().tempo_bpm;
    assert!(!refused(&mut s.bus, Command::SetTempo { bpm }));
}

/// The undo fuzz (seed 23 of the drum-feel side fuzz, once it met frozen sounds): a frozen
/// track with a feel removed, and the removal undone — the track came back frozen before its
/// feel did, its key did not match, and the undo was refused. Now it comes back unfrozen, its
/// feel is put back, and it is frozen again under the same key, in one step.
#[test]
fn a_removed_frozen_track_with_a_feel_comes_back_frozen_with_it() {
    let mut s = song();
    let track = FreezeTarget::Track(s.drums);
    s.bus.execute(swung(s.drums, 62), Origin::User).unwrap();
    freeze(&mut s.bus, track);
    let before = s.bus.project().clone();
    s.bus
        .execute(Command::RemoveTrack { id: s.drums }, Origin::User)
        .unwrap();
    assert!(s.bus.project().drum_feel.is_empty());
    assert!(s.bus.undo().is_some(), "the removal undoes");
    assert_eq!(
        s.bus.project(),
        &before,
        "exactly as it was: frozen, with its feel"
    );
    assert_eq!(freeze::consistent(s.bus.project()), Ok(()));
    assert!(s.bus.redo().is_some());
    assert!(s.bus.project().track(s.drums).is_none());
    assert!(s.bus.undo().is_some());
    assert_eq!(s.bus.project(), &before);
}
