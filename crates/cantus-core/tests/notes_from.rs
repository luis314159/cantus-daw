//! The notes of one track playing another (round 50, ADR 0191): what `SetTrackNotesFrom`
//! takes and refuses, what removing a source does, the order it asks of the strips, what a
//! follower's modulators hear, and what freezing holds.

use cantus_core::freeze::{self, region, CannotFreeze, FreezeTarget};
use cantus_core::notes_from::{self, NoteTap, NotesFrom};
use cantus_core::*;

/// Three tracks, each on a strip of its own: keys (with a clip of two notes), strings, pad.
fn song() -> (CommandBus, [TrackId; 3]) {
    let mut bus = CommandBus::default();
    let mut q = bus.project().clone();
    let mut ids = [TrackId(0); 3];
    let mut made = Vec::new();
    for (i, name) in ["Keys", "Strings", "Pad"].into_iter().enumerate() {
        let mut t = q.make_track(name);
        t.strip = q.strips.get(i).map(|s| s.id);
        if i == 0 {
            let mut c = q.make_clip("Chords", Ticks(0), Ticks(PPQ * 4));
            for k in 0..2 {
                let n = q.make_note(Ticks(PPQ * k), Ticks(PPQ / 2), 60 + k as u8 * 4, 100);
                c.notes.push(n);
            }
            t.clips.push(c);
        }
        ids[i] = t.id;
        made.push(t);
    }
    bus.reserve_ids(q.next_id);
    for (index, t) in made.into_iter().enumerate() {
        bus.execute(
            Command::InsertTrack {
                index,
                track: Box::new(t),
            },
            Origin::User,
        )
        .expect("a track");
    }
    (bus, ids)
}

fn take(track: TrackId, source: TrackId) -> Command {
    Command::SetTrackNotesFrom {
        track,
        from: Some(NotesFrom::of(source)),
    }
}

fn run(bus: &mut CommandBus, c: Command) -> Result<(), CommandError> {
    bus.execute(c, Origin::User).map(|_| ())
}

#[test]
fn a_track_takes_anothers_notes_and_undo_gives_back_its_own() {
    let (mut bus, [keys, strings, _]) = song();
    let before = bus.project().clone();
    let from = NotesFrom {
        track: keys,
        tap: NoteTap::Written,
        transpose: 12,
    };
    run(
        &mut bus,
        Command::SetTrackNotesFrom {
            track: strings,
            from: Some(from),
        },
    )
    .expect("taken");
    assert_eq!(bus.project().notes_source(strings), Some(from));
    assert_eq!(
        Snapshot::compile(bus.project(), 1).tracks[1].notes_from,
        Some(from),
        "the engine is told"
    );
    bus.undo();
    assert_eq!(*bus.project(), before);
}

#[test]
fn a_loop_itself_a_missing_track_and_a_wild_transposition_are_refused() {
    let (mut bus, [keys, strings, pad]) = song();
    run(&mut bus, take(strings, keys)).unwrap();
    run(&mut bus, take(pad, strings)).unwrap();
    let p = bus.project().clone();
    for (who, whose) in [(keys, keys), (keys, strings), (keys, pad), (strings, pad)] {
        assert_eq!(
            run(&mut bus, take(who, whose)),
            Err(CommandError::NotesCycle(who)),
            "{who} from {whose}"
        );
        assert!(!p.can_take_notes(who, whose));
    }
    assert_eq!(
        run(&mut bus, take(keys, TrackId(9_999))),
        Err(CommandError::TrackNotFound(TrackId(9_999)))
    );
    let wild = Command::SetTrackNotesFrom {
        track: pad,
        from: Some(NotesFrom {
            transpose: 60,
            ..NotesFrom::of(keys)
        }),
    };
    assert!(matches!(
        run(&mut bus, wild),
        Err(CommandError::InvalidValue(_))
    ));
    assert_eq!(*bus.project(), p, "nothing moved");
    assert_eq!(
        p.notes_chain(pad)
            .iter()
            .map(|f| f.track)
            .collect::<Vec<_>>(),
        [strings, keys]
    );
}

#[test]
fn removing_the_source_lets_its_followers_go_and_undo_brings_both_back() {
    let (mut bus, [keys, strings, pad]) = song();
    run(&mut bus, take(strings, keys)).unwrap();
    run(&mut bus, take(pad, keys)).unwrap();
    let before = bus.project().clone();
    run(&mut bus, Command::RemoveTrack { id: keys }).unwrap();
    assert!(bus.project().tracks.iter().all(|t| t.notes_from.is_none()));
    bus.undo();
    assert_eq!(*bus.project(), before);
    bus.redo();
    assert!(bus.project().tracks.iter().all(|t| t.notes_from.is_none()));
}

/// A track above is keyed from a strip (ADR 0154): the one that takes its notes plays after
/// that strip too — it orders the strips, and every route that would loop is refused.
#[test]
fn a_keyed_source_orders_the_strips_of_the_tracks_below_it() {
    let (mut bus, [keys, strings, pad]) = song();
    let s: Vec<StripId> = bus.project().strips.iter().map(|s| s.id).collect();
    run(
        &mut bus,
        Command::SetInstrument {
            track: strings,
            spec: Box::new(InstrumentSpec::Native(NativeSpec::new(
                InstrumentKind::Resonator,
            ))),
        },
    )
    .unwrap();
    // Strings hears strip 3; the pad, on strip 2, takes the strings' notes.
    run(&mut bus, take(pad, strings)).unwrap();
    let key = |source| Command::SetTrackSidechain {
        track: strings,
        source,
    };
    assert!(
        matches!(
            run(&mut bus, key(Some(s[2]))),
            Err(CommandError::RoutingCycle(_))
        ),
        "the pad plays into it"
    );
    run(&mut bus, key(Some(s[3]))).unwrap();
    assert!(bus.project().downstream(s[3]).contains(&s[2]));
    // The pad into the key's strip, or the pad's strip into it: a loop.
    let to_key = Command::SetTrackStrip {
        id: pad,
        strip: Some(s[3]),
    };
    assert!(matches!(
        run(&mut bus, to_key),
        Err(CommandError::RoutingCycle(_))
    ));
    assert!(bus.project().routing_would_cycle(s[2], Some(s[3])));
    // And the notes last: the keys play into the key's strip, so they cannot follow.
    run(
        &mut bus,
        Command::SetTrackStrip {
            id: keys,
            strip: Some(s[3]),
        },
    )
    .unwrap();
    assert!(matches!(
        run(&mut bus, take(keys, pad)),
        Err(CommandError::RoutingCycle(_))
    ));
}

/// The strings keyed from strip 3 and the pad, a kit, taking their notes.
fn keyed_kit() -> (CommandBus, [TrackId; 3], Vec<StripId>) {
    let (mut bus, [keys, strings, pad]) = song();
    let s: Vec<StripId> = bus.project().strips.iter().map(|s| s.id).collect();
    let reson = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Resonator));
    let kit = InstrumentSpec::Pulsus(Default::default());
    for (track, spec) in [(strings, reson), (pad, kit)] {
        let spec = Box::new(spec);
        run(&mut bus, Command::SetInstrument { track, spec }).unwrap();
    }
    run(&mut bus, take(pad, strings)).unwrap();
    let key = Command::SetTrackSidechain {
        track: strings,
        source: Some(s[3]),
    };
    run(&mut bus, key).unwrap();
    (bus, [keys, strings, pad], s)
}

/// A pad's own output is a route like the track's (review of round 50): into the strip a track
/// above is keyed from, it is a loop — set on a pad, with a new pad, or with a whole kit.
#[test]
fn a_pads_own_output_may_not_reach_the_key_of_the_track_above() {
    let (mut bus, [_, _, kit], s) = keyed_kit();
    let before = bus.project().clone();
    let Some(spec) = before.track(kit).unwrap().instrument.pulsus().cloned() else {
        panic!("a kit");
    };
    let pad = spec.pads[0].clone();
    let out = |output| Command::SetPadOutput {
        track: kit,
        pad: pad.id,
        output,
    };
    let mut with = pad.clone();
    (with.id, with.pitch, with.output) = (PadId(0), 127, Some(s[3]));
    let mut whole = spec.clone();
    whole.pads[0].output = Some(s[3]);
    for c in [
        out(Some(s[3])),
        Command::InsertPad {
            track: kit,
            pad: Box::new(with),
        },
        Command::SetInstrument {
            track: kit,
            spec: Box::new(InstrumentSpec::Pulsus(whole)),
        },
    ] {
        let what = format!("{c:?}");
        let r = run(&mut bus, c);
        assert!(matches!(r, Err(CommandError::RoutingCycle(_))), "{what}");
    }
    assert_eq!(*bus.project(), before, "nothing of the refused is left");
    run(&mut bus, out(Some(s[4]))).expect("any other strip");
}

/// An insert that hears a track which plays after a key comes after that key too, so it has
/// the notes of the pass — unless that is a loop: then the sound's order stands.
#[test]
fn an_insert_hears_a_track_that_waits_for_a_key() {
    let (mut bus, [_, _, kit], s) = keyed_kit();
    let gate = |p: &mut Project, strip: StripId| {
        let mut e = p.make_effect(EffectKind::Gate);
        e.midi_from = Some(kit);
        let index = 0;
        Command::InsertEffect {
            strip,
            index,
            slot: Box::new(e),
        }
    };
    let order =
        |p: &Project| -> Vec<StripId> { p.strip_order().iter().map(|i| p.strips[*i].id).collect() };
    let at = |o: &[StripId], id| o.iter().position(|x| *x == id).unwrap();
    let plain = order(bus.project());
    assert!(at(&plain, s[0]) < at(&plain, s[3]));
    let mut q = bus.project().clone();
    let c = gate(&mut q, s[0]);
    bus.reserve_ids(q.next_id);
    run(&mut bus, c).unwrap();
    let o = order(bus.project());
    assert!(at(&o, s[3]) < at(&o, s[0]), "after the key: {o:?}");
    // On the key's own strip it cannot hear it: nothing else moves.
    let (mut bus, _, s) = keyed_kit();
    let mut q = bus.project().clone();
    let c = gate(&mut q, s[3]);
    bus.reserve_ids(q.next_id);
    run(&mut bus, c).unwrap();
    assert_eq!(order(bus.project()), plain);
}

#[test]
fn what_a_plug_in_generates_falls_back_when_there_is_none() {
    let (mut bus, [keys, strings, _]) = song();
    run(
        &mut bus,
        Command::SetTrackNotesFrom {
            track: strings,
            from: Some(NotesFrom {
                tap: NoteTap::Generated,
                ..NotesFrom::of(keys)
            }),
        },
    )
    .unwrap();
    let from = bus.project().notes_source(strings).expect("a source");
    assert_eq!(from.tap, NoteTap::Played);
}

#[test]
fn a_file_edited_by_hand_is_put_right() {
    let (bus, [keys, strings, pad]) = song();
    let mut p = bus.project().clone();
    p.track_mut(keys).unwrap().notes_from = Some(NotesFrom::of(strings));
    p.track_mut(strings).unwrap().notes_from = Some(NotesFrom::of(keys));
    p.track_mut(pad).unwrap().notes_from = Some(NotesFrom::of(TrackId(77_777)));
    // Before it is: nothing hangs, nothing loops.
    for t in [keys, strings, pad] {
        assert_eq!(p.notes_source(t), None);
        assert!(p.notes_chain(t).is_empty());
    }
    let _ = Snapshot::compile(&p, 1);
    assert_eq!(notes_from::repair_project(&mut p), 2);
    assert_eq!(p.notes_source(strings), Some(NotesFrom::of(keys)));
    assert_eq!(notes_from::repair_project(&mut p), 0, "repaired once");
}

#[test]
fn a_followers_modulators_hear_the_notes_it_takes_transposed() {
    let (mut bus, [keys, strings, _]) = song();
    run(
        &mut bus,
        Command::SetTrackNotesFrom {
            track: strings,
            from: Some(NotesFrom {
                transpose: 48,
                ..NotesFrom::of(keys)
            }),
        },
    )
    .unwrap();
    let p = bus.project();
    let snap = Snapshot::compile(p, 1);
    let of = |id| snap.track(id).map(|t| &t.events[..]);
    let heard = notes_from::heard_events(p, strings, &of);
    let ons: Vec<u8> = heard
        .iter()
        .filter(|e| e.is_on())
        .map(|e| e.pitch)
        .collect();
    assert_eq!(ons, [108, 112]);
    assert_eq!(heard.len(), 4, "each with its note-off");
    assert_eq!(notes_from::heard_events(p, keys, &of).len(), 4);
}

/// Freezing the follower holds its source's notes — an edit of them is refused — but not the
/// source's level, balance, mute or solo: it hears its notes, not its sound.
#[test]
fn freezing_a_follower_holds_the_sources_notes_and_not_its_mix() {
    let (mut bus, [keys, strings, pad]) = song();
    run(&mut bus, take(strings, keys)).unwrap();
    let target = FreezeTarget::Track(strings);
    let r = region(bus.project(), target);
    assert!(r.tracks.contains(&keys) && r.notes.contains(&keys));
    assert!(!r.tracks.contains(&pad));
    let c = freeze::freeze_commands(bus.project(), target).expect("freezes");
    run(&mut bus, c).unwrap();
    for c in [
        Command::SetTrackMute {
            id: keys,
            muted: true,
        },
        Command::SetTrackGain {
            id: keys,
            gain_db: -6.0,
        },
        Command::SetTrackSolo {
            id: keys,
            soloed: true,
        },
    ] {
        run(&mut bus, c).expect("the source's mix is free");
    }
    freeze::consistent(bus.project()).expect("the key held");
    let clip = bus.project().track(keys).unwrap().clips[0].id;
    for c in [
        Command::RemoveClip { track: keys, clip },
        Command::SetTrackNotesFrom {
            track: strings,
            from: None,
        },
        Command::RemoveTrack { id: keys },
    ] {
        assert_eq!(
            run(&mut bus, c.clone()),
            Err(CommandError::Frozen(target)),
            "{c:?}"
        );
    }
}

/// A frozen strip's region rests — but a track in it whose notes a live track takes still
/// runs for them; one whose plug-in's notes are taken runs whole, and does not freeze alone.
#[test]
fn a_resting_source_still_gives_its_notes() {
    let (mut bus, [keys, strings, _]) = song();
    let s = bus.project().track(keys).unwrap().strip.unwrap();
    run(&mut bus, take(strings, keys)).unwrap();
    let c = freeze::freeze_commands(bus.project(), FreezeTarget::Strip(s)).expect("freezes");
    run(&mut bus, c).unwrap();
    let d = freeze::dormant(bus.project(), &|_| true);
    assert!(d.notes.contains(&keys) && !d.tracks.contains(&keys));
    // What its plug-in generates: the whole track.
    let mut p = bus.project().clone();
    p.track_mut(keys).unwrap().instrument = InstrumentSpec::External(
        external::ExternalPlugin::new(external::PluginFormat::Clap, "x", "X"),
    );
    p.track_mut(strings).unwrap().notes_from = Some(NotesFrom {
        tap: NoteTap::Generated,
        ..NotesFrom::of(keys)
    });
    let d = freeze::dormant(&p, &|_| true);
    assert!(!d.notes.contains(&keys) && !d.tracks.contains(&keys));
    p.strip_mut(s).unwrap().frozen = None;
    assert_eq!(
        freeze::freeze_commands(&p, FreezeTarget::Track(keys)).err(),
        Some(CannotFreeze::NotesGenerated(strings))
    );
}
