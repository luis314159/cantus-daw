//! Freezing (round 29, ADR 0064): the content key, the freeze commands and their exact
//! inverses, and the edit lock — what a frozen sound refuses and what stays live.

use cantus_core::freeze::{self, CannotFreeze, FreezeTarget};
use cantus_core::*;

/// A song: a synth on its own strip with a delay; a drum track and a bass track into a bus
/// strip with a compressor keyed from a "kick" strip; a reverb return fed by a send from
/// the synth strip; a lonely track straight to the master.
struct Song {
    bus: CommandBus,
    synth: TrackId,
    synth_strip: StripId,
    delay: EffectId,
    drums: TrackId,
    bass: TrackId,
    group: StripId,
    comp: EffectId,
    kick_strip: StripId,
    kick: TrackId,
    reverb: StripId,
    lonely: TrackId,
}

fn song() -> Song {
    let mut p = Project::new("Freeze");
    let ids: Vec<StripId> = p.strips.iter().map(|s| s.id).collect();
    let (synth_strip, group, kick_strip, reverb) = (ids[0], ids[1], ids[2], ids[3]);
    let add = |p: &mut Project, name: &str, strip: Option<StripId>| {
        let mut t = p.make_track(name);
        t.strip = strip;
        let mut c = p.make_clip(name, Ticks::ZERO, Ticks::beats(8));
        let n = p.make_note(Ticks::ZERO, Ticks::QUARTER, 60, 100);
        c.notes.push(n);
        t.clips.push(c);
        let id = t.id;
        p.tracks.push(t);
        id
    };
    let synth = add(&mut p, "Synth", Some(synth_strip));
    let drums = add(&mut p, "Drums", Some(group));
    let bass = add(&mut p, "Bass", Some(group));
    let kick = add(&mut p, "Kick", Some(kick_strip));
    let lonely = add(&mut p, "Lonely", None);
    let delay = p.make_effect(EffectKind::Delay);
    let delay_id = delay.id;
    p.strip_mut(synth_strip).unwrap().effects.push(delay);
    let mut comp = p.make_effect(EffectKind::Compressor);
    comp.sidechain = Some(kick_strip);
    let comp_id = comp.id;
    p.strip_mut(group).unwrap().effects.push(comp);
    p.strip_mut(synth_strip).unwrap().sends.push(Send {
        to: reverb,
        level: 0.5,
        enabled: true,
        tap: SendTap::Post,
    });
    Song {
        bus: CommandBus::new(p),
        synth,
        synth_strip,
        delay: delay_id,
        drums,
        bass,
        group,
        comp: comp_id,
        kick_strip,
        kick,
        reverb,
        lonely,
    }
}

fn key(bus: &CommandBus, t: FreezeTarget) -> String {
    freeze::content_key(bus.project(), t).unwrap()
}

fn freeze(bus: &mut CommandBus, t: FreezeTarget) {
    let cmd = freeze::freeze_commands(bus.project(), t).unwrap();
    bus.execute(cmd, Origin::User).unwrap();
    assert!(bus.project().frozen(t).is_some());
}

fn refused_by(bus: &mut CommandBus, cmd: Command) -> Option<FreezeTarget> {
    let before = bus.project().clone();
    match bus.execute(cmd, Origin::User) {
        Err(CommandError::Frozen(t)) => {
            assert_eq!(bus.project(), &before, "a refusal changes nothing");
            Some(t)
        }
        Err(e) => panic!("refused for another reason: {e}"),
        Ok(_) => None,
    }
}

#[test]
fn the_content_key_is_sha256_hex_and_stable() {
    let s = song();
    let k = key(&s.bus, FreezeTarget::Strip(s.group));
    assert_eq!(k.len(), 64);
    assert!(k
        .bytes()
        .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()));
    assert_eq!(k, key(&s.bus, FreezeTarget::Strip(s.group)));
    // A copy of the project (through its file) keys the same.
    let json = serde_json::to_string(s.bus.project()).unwrap();
    let back: Project = serde_json::from_str(&json).unwrap();
    assert_eq!(
        freeze::content_key(&back, FreezeTarget::Strip(s.group)).unwrap(),
        k
    );
    assert_ne!(k, key(&s.bus, FreezeTarget::Strip(s.synth_strip)));
    assert_ne!(
        key(&s.bus, FreezeTarget::Track(s.synth)),
        key(&s.bus, FreezeTarget::Strip(s.synth_strip))
    );
}

/// Apply `cmd` to a copy and say whether `target`'s key moved.
fn moves(s: &Song, target: FreezeTarget, cmd: Command) -> bool {
    let mut p = s.bus.project().clone();
    let before = freeze::content_key(&p, target).unwrap();
    cmd.apply(&mut p).expect("applies");
    freeze::content_key(&p, target).unwrap() != before
}

#[test]
fn the_key_changes_for_what_changes_the_sound_and_for_nothing_else() {
    let s = song();
    let group = FreezeTarget::Strip(s.group);
    // What the strip gathers and its chain: the key moves.
    assert!(moves(
        &s,
        group,
        Command::SetTrackGain {
            id: s.drums,
            gain_db: -3.0
        }
    ));
    assert!(moves(
        &s,
        group,
        Command::SetTrackMute {
            id: s.bass,
            muted: true
        }
    ));
    assert!(moves(
        &s,
        group,
        Command::SetInstrumentParam {
            track: s.bass,
            param: FirmusParam::Cutoff.into(),
            value: 900.0,
        }
    ));
    assert!(moves(
        &s,
        group,
        Command::SetEffectParam {
            strip: s.group,
            effect: s.comp,
            key: "ratio".into(),
            value: 8.0,
        }
    ));
    assert!(moves(
        &s,
        group,
        Command::SetStripPhaseInvert {
            id: s.group,
            invert: true
        }
    ));
    // The key's strip, through the compressor's sidechain.
    assert!(moves(
        &s,
        group,
        Command::SetStripGain {
            id: s.kick_strip,
            gain_db: -6.0
        }
    ));
    assert!(moves(
        &s,
        group,
        Command::SetTrackGain {
            id: s.kick,
            gain_db: -6.0
        }
    ));
    assert!(moves(&s, group, Command::SetTempo { bpm: 97.0 }));
    // The strip's own mix stays live: its fader, pan, width, mute, solo, where it goes.
    for cmd in [
        Command::SetStripGain {
            id: s.group,
            gain_db: -6.0,
        },
        Command::SetStripPan {
            id: s.group,
            pan: 0.4,
        },
        Command::SetStripWidth {
            id: s.group,
            width: 0.5,
        },
        Command::SetStripMute {
            id: s.group,
            muted: true,
        },
        Command::SetStripSolo {
            id: s.group,
            soloed: true,
        },
        Command::SetStripOutput {
            id: s.group,
            output: Some(s.reverb),
        },
        Command::SetStripName {
            id: s.group,
            name: "Rhythm".into(),
        },
        Command::SetStripColor {
            id: s.group,
            color: Some(Color::PALETTE[3]),
        },
        Command::SetTrackName {
            id: s.drums,
            name: "Kit".into(),
        },
        Command::SetTrackColor {
            id: s.bass,
            color: Color::PALETTE[5],
        },
        Command::SetTrackHeight {
            id: s.bass,
            height: 2.0,
        },
        // A mode changes what a pass writes, never what plays (ADR 0068).
        Command::SetTrackAutoMode {
            track: s.drums,
            mode: cantus_core::automation::AutoMode::Latch,
        },
        Command::SetMasterAutoMode {
            mode: cantus_core::automation::AutoMode::Touch,
        },
        Command::SetTrackSolo {
            id: s.bass,
            soloed: true,
        },
        // Elsewhere.
        Command::SetTrackGain {
            id: s.lonely,
            gain_db: -9.0,
        },
        Command::SetStripGain {
            id: s.synth_strip,
            gain_db: -9.0,
        },
        Command::SetEffectParam {
            strip: s.synth_strip,
            effect: s.delay,
            key: "feedback".into(),
            value: 0.7,
        },
        Command::SetMasterGain { gain_db: -2.0 },
        Command::SetLoopEnabled { enabled: true },
        Command::SetMetronome { enabled: true },
    ] {
        let label = format!("{cmd:?}");
        assert!(!moves(&s, group, cmd), "{label} moved the key");
    }
    // A frozen track's own level and balance are live, its notes are not.
    let synth = FreezeTarget::Track(s.synth);
    assert!(!moves(
        &s,
        synth,
        Command::SetTrackGain {
            id: s.synth,
            gain_db: -4.0
        }
    ));
    assert!(!moves(
        &s,
        synth,
        Command::SetTrackPan {
            id: s.synth,
            pan: -0.3
        }
    ));
    assert!(!moves(
        &s,
        synth,
        Command::SetTrackStrip {
            id: s.synth,
            strip: None
        }
    ));
    assert!(!moves(
        &s,
        synth,
        Command::SetEffectParam {
            strip: s.synth_strip,
            effect: s.delay,
            key: "feedback".into(),
            value: 0.7,
        }
    ));
    let clip = s.bus.project().track(s.synth).unwrap().clips[0].id;
    assert!(moves(
        &s,
        synth,
        Command::SetClipMute {
            track: s.synth,
            clip,
            muted: true
        }
    ));
}

#[test]
fn freezing_and_unfreezing_are_one_undo_step_each_and_exact() {
    let mut s = song();
    let before = s.bus.project().clone();
    let target = FreezeTarget::Strip(s.group);
    freeze(&mut s.bus, target);
    assert_eq!(
        s.bus.project().frozen(target).unwrap().content,
        freeze::content_key(&before, target).unwrap()
    );
    assert!(freeze::consistent(s.bus.project()).is_ok());
    s.bus
        .execute(freeze::unfreeze_command(target), Origin::User)
        .unwrap();
    assert!(s.bus.project().frozen(target).is_none());
    s.bus.undo().unwrap();
    assert!(
        s.bus.project().frozen(target).is_some(),
        "the undo of an unfreeze freezes"
    );
    s.bus.undo().unwrap();
    assert_eq!(s.bus.project(), &before);
    // A key that is not the target's is refused.
    let wrong = Command::SetStripFrozen {
        strip: s.group,
        frozen: Some(Frozen {
            content: "0".repeat(64),
        }),
    };
    assert!(matches!(
        s.bus.execute(wrong, Origin::User),
        Err(CommandError::InvalidValue(_))
    ));
    assert_eq!(
        s.bus.project().frozen(target),
        None,
        "nothing frozen by a wrong key"
    );
    // A frozen state goes to the file and comes back; a live one writes nothing.
    let live = serde_json::to_string(s.bus.project()).unwrap();
    assert!(
        !live.contains("frozen"),
        "a project without freezing writes no field"
    );
    freeze(&mut s.bus, target);
    let json = serde_json::to_string(s.bus.project()).unwrap();
    let back: Project = serde_json::from_str(&json).unwrap();
    assert_eq!(&back, s.bus.project());
}

#[test]
fn a_frozen_strip_refuses_what_would_change_its_sound_and_names_itself() {
    let mut s = song();
    let target = FreezeTarget::Strip(s.group);
    freeze(&mut s.bus, target);
    let clip = s.bus.project().track(s.drums).unwrap().clips[0].id;
    let note = s.bus.project().track(s.drums).unwrap().clips[0].notes[0].clone();
    let refused = [
        Command::SetTrackGain {
            id: s.drums,
            gain_db: -3.0,
        },
        Command::SetTrackMute {
            id: s.bass,
            muted: true,
        },
        Command::SetTrackSolo {
            id: s.bass,
            soloed: true,
        },
        Command::SetInstrumentParam {
            track: s.bass,
            param: FirmusParam::Cutoff.into(),
            value: 900.0,
        },
        Command::SetEffectParam {
            strip: s.group,
            effect: s.comp,
            key: "ratio".into(),
            value: 8.0,
        },
        Command::SetEffectBypass {
            strip: s.group,
            effect: s.comp,
            bypass: true,
        },
        Command::SetStripEq {
            id: s.group,
            band: 0,
            field: EqField::Gain,
            value: 3.0,
        },
        Command::SetStripFxEnabled {
            id: s.group,
            enabled: false,
        },
        Command::SetNotes {
            track: s.drums,
            clip,
            notes: vec![Note {
                velocity: 30,
                ..note
            }],
        },
        Command::SetClipMute {
            track: s.drums,
            clip,
            muted: true,
        },
        Command::SetTrackStrip {
            id: s.lonely,
            strip: Some(s.group),
        },
        Command::SetTrackStrip {
            id: s.drums,
            strip: None,
        },
        Command::SetTrackArmed {
            id: s.bass,
            armed: true,
        },
        // The key's strip and its track.
        Command::SetStripGain {
            id: s.kick_strip,
            gain_db: -6.0,
        },
        Command::SetTrackGain {
            id: s.kick,
            gain_db: -6.0,
        },
        // A send into it.
        Command::InsertStripSend {
            id: s.synth_strip,
            index: 0,
            send: Send {
                to: s.group,
                level: 0.3,
                enabled: true,
                tap: SendTap::Post,
            },
        },
        // Project-wide: checked after, undone.
        Command::SetTempo { bpm: 97.0 },
    ];
    for cmd in refused {
        let label = format!("{cmd:?}");
        assert_eq!(
            refused_by(&mut s.bus, cmd),
            Some(target),
            "{label} was not refused"
        );
    }
    assert!(freeze::consistent(s.bus.project()).is_ok());
    // Live: the strip's own mix, and everything outside.
    let allowed = [
        Command::SetStripGain {
            id: s.group,
            gain_db: -6.0,
        },
        Command::SetStripPan {
            id: s.group,
            pan: 0.4,
        },
        Command::SetStripWidth {
            id: s.group,
            width: 0.5,
        },
        Command::SetStripMute {
            id: s.group,
            muted: true,
        },
        Command::SetStripSolo {
            id: s.group,
            soloed: true,
        },
        Command::InsertStripSend {
            id: s.group,
            index: 0,
            send: Send {
                to: s.reverb,
                level: 0.3,
                enabled: true,
                tap: SendTap::Post,
            },
        },
        Command::SetStripName {
            id: s.group,
            name: "Rhythm".into(),
        },
        Command::SetTrackName {
            id: s.drums,
            name: "Kit".into(),
        },
        Command::SetTrackSolo {
            id: s.lonely,
            soloed: true,
        },
        Command::SetTrackGain {
            id: s.synth,
            gain_db: -2.0,
        },
        Command::SetEffectParam {
            strip: s.synth_strip,
            effect: s.delay,
            key: "feedback".into(),
            value: 0.7,
        },
        Command::SetMasterGain { gain_db: -1.0 },
        Command::SetLoopEnabled { enabled: true },
    ];
    for cmd in allowed {
        let label = format!("{cmd:?}");
        assert_eq!(refused_by(&mut s.bus, cmd), None, "{label} was refused");
    }
    assert!(freeze::consistent(s.bus.project()).is_ok());
    // Unfrozen, the same edits go through.
    s.bus
        .execute(freeze::unfreeze_command(target), Origin::User)
        .unwrap();
    assert_eq!(
        refused_by(
            &mut s.bus,
            Command::SetTrackGain {
                id: s.drums,
                gain_db: -3.0
            }
        ),
        None
    );
    assert_eq!(
        refused_by(&mut s.bus, Command::SetTempo { bpm: 97.0 }),
        None
    );
}

#[test]
fn a_frozen_track_keeps_its_level_live_and_locks_its_source() {
    let mut s = song();
    let target = FreezeTarget::Track(s.synth);
    freeze(&mut s.bus, target);
    let clip = s.bus.project().track(s.synth).unwrap().clips[0].id;
    for cmd in [
        Command::SetClipBounds {
            track: s.synth,
            clip,
            start: Ticks::beats(1),
            length: Ticks::beats(4),
        },
        Command::SetInstrumentParam {
            track: s.synth,
            param: FirmusParam::Cutoff.into(),
            value: 900.0,
        },
        Command::SetTrackArmed {
            id: s.synth,
            armed: true,
        },
    ] {
        let label = format!("{cmd:?}");
        assert_eq!(refused_by(&mut s.bus, cmd), Some(target), "{label}");
    }
    for cmd in [
        Command::SetTrackGain {
            id: s.synth,
            gain_db: -4.0,
        },
        Command::SetTrackPan {
            id: s.synth,
            pan: 0.3,
        },
        Command::SetTrackMute {
            id: s.synth,
            muted: true,
        },
        Command::SetTrackSolo {
            id: s.synth,
            soloed: true,
        },
        Command::SetTrackStrip {
            id: s.synth,
            strip: Some(s.group),
        },
        // The strip's inserts are after the track's source.
        Command::SetEffectParam {
            strip: s.synth_strip,
            effect: s.delay,
            key: "feedback".into(),
            value: 0.7,
        },
    ] {
        let label = format!("{cmd:?}");
        assert_eq!(refused_by(&mut s.bus, cmd), None, "{label}");
    }
}

#[test]
fn freezing_disarms_the_region_in_the_same_step_and_refuses_a_live_input() {
    let mut s = song();
    s.bus
        .execute(
            Command::SetTrackArmed {
                id: s.bass,
                armed: true,
            },
            Origin::User,
        )
        .unwrap();
    let before = s.bus.project().clone();
    let target = FreezeTarget::Strip(s.group);
    freeze(&mut s.bus, target);
    assert!(!s.bus.project().track(s.bass).unwrap().armed);
    s.bus.undo().unwrap();
    assert_eq!(s.bus.project(), &before, "one undo step");
    let mut input = TrackInput::mono(0);
    input.monitor = MonitorMode::On;
    s.bus
        .execute(
            Command::SetTrackInput {
                id: s.drums,
                input: Some(input),
            },
            Origin::User,
        )
        .unwrap();
    assert_eq!(
        freeze::freeze_commands(s.bus.project(), target),
        Err(CannotFreeze::Monitoring(s.drums))
    );
}

#[test]
fn freeze_on_a_track_freezes_its_own_strip_or_its_source() {
    let s = song();
    let p = s.bus.project();
    assert_eq!(
        p.freeze_target_of_track(s.synth),
        Some(FreezeTarget::Strip(s.synth_strip))
    );
    assert_eq!(
        p.freeze_target_of_track(s.drums),
        Some(FreezeTarget::Track(s.drums))
    );
    assert_eq!(
        p.freeze_target_of_track(s.lonely),
        Some(FreezeTarget::Track(s.lonely))
    );
}

#[test]
fn what_rests_is_the_region_but_what_a_live_insert_listens_to() {
    let mut s = song();
    freeze(&mut s.bus, FreezeTarget::Strip(s.group));
    let p = s.bus.project();
    let d = freeze::dormant(p, &|_| true);
    assert!(d.roots.contains(&s.group));
    assert!(d.tracks.contains(&s.drums) && d.tracks.contains(&s.bass));
    // The kick strip keys the group but plays to the master too: it runs (review 1).
    assert!(!d.strips.contains(&s.kick_strip) && !d.tracks.contains(&s.kick));
    assert!(!d.tracks.contains(&s.synth) && !d.tracks.contains(&s.lonely));
    // Nothing rests while the render is not at hand.
    assert!(freeze::dormant(p, &|_| false).is_empty());
    // Played into the group only, the kick is heard nowhere but in the render: it rests.
    let mut p = p.clone();
    p.strip_mut(s.kick_strip).unwrap().output = Some(s.group);
    let d = freeze::dormant(&p, &|_| true);
    assert!(d.strips.contains(&s.kick_strip) && d.tracks.contains(&s.kick));
    // It also keys the synth strip's insert, which runs: the kick runs.
    let mut gate = p.make_effect(EffectKind::Gate);
    gate.sidechain = Some(s.kick_strip);
    p.strip_mut(s.synth_strip).unwrap().effects.push(gate);
    let d = freeze::dormant(&p, &|_| true);
    assert!(!d.strips.contains(&s.kick_strip) && !d.tracks.contains(&s.kick));
    assert!(d.tracks.contains(&s.drums));
    // Pattern mode plays every chain live.
    p.pattern_mode = true;
    assert!(freeze::dormant(&p, &|_| true).is_empty());
}

// r35:dancer — a dancer's own track is not frozen: it makes no sound, and frozen its unit
// would stop (ADR 0087).
#[test]
fn a_dancers_own_track_is_not_frozen() {
    let mut s = song();
    let mut p = s.bus.project().clone();
    p.track_mut(s.lonely).unwrap().instrument =
        InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Dancer));
    s.bus = CommandBus::new(p);
    assert_eq!(
        freeze::freeze_commands(s.bus.project(), FreezeTarget::Track(s.lonely)),
        Err(CannotFreeze::Dancer(s.lonely))
    );
}

// r35:dancer — a dancer in a frozen region still runs: the screen watches it (ADR 0087).
#[test]
fn a_dancer_inside_a_frozen_region_never_rests() {
    let mut s = song();
    freeze(&mut s.bus, FreezeTarget::Strip(s.group));
    let mut p = s.bus.project().clone();
    p.track_mut(s.bass).unwrap().instrument =
        InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Dancer));
    let d = freeze::dormant(&p, &|_| true);
    assert!(!d.tracks.contains(&s.bass) && !d.notes.contains(&s.bass));
    assert!(d.tracks.contains(&s.drums), "the rest of the region rests");
}

#[test]
fn a_playing_frozen_strip_loses_its_chain_in_the_snapshot_and_its_region_rests() {
    let mut s = song();
    freeze(&mut s.bus, FreezeTarget::Strip(s.group));
    s.bus
        .execute(
            Command::SetStripPhaseInvert {
                id: s.synth_strip,
                invert: true,
            },
            Origin::User,
        )
        .unwrap();
    let p = s.bus.project();
    let mut snap = Snapshot::compile(p, 1);
    let gi = p.strip_index(s.group).unwrap();
    assert!(snap.strips[gi].frozen.is_some());
    assert!(
        !snap.strips[gi].effects.is_empty(),
        "live until its render is attached"
    );
    // Not attached: settling changes nothing.
    let live = snap.clone();
    freeze::settle(p, &mut snap);
    assert_eq!(snap, live);
    // Attached.
    snap.strips[gi].frozen.as_mut().unwrap().audio =
        Some(std::sync::Arc::new(freeze::FrozenAudio {
            key: "k".into(),
            rate: 48_000,
            frames: 10,
            reader: StreamRef(std::sync::Arc::new(())),
        }));
    freeze::settle(p, &mut snap);
    assert!(snap.strips[gi].effects.is_empty() && snap.strips[gi].eq.is_flat());
    let si = p.strip_index(s.synth_strip).unwrap();
    assert!(
        snap.strips[si].phase_invert,
        "another strip keeps its chain"
    );
    let ti = |t: TrackId| p.track_index(t).unwrap();
    assert!(snap.tracks[ti(s.drums)].rest && snap.tracks[ti(s.bass)].rest);
    assert!(!snap.tracks[ti(s.synth)].rest);
    // The kick keys the group but plays to the master: it runs.
    let ki = p.strip_index(s.kick_strip).unwrap();
    assert!(!snap.strips[ki].rest && !snap.tracks[ti(s.kick)].rest);
    assert!(!snap.strips[gi].rest);
}

#[test]
fn a_solo_elsewhere_silences_a_playing_frozen_strip() {
    let mut s = song();
    freeze(&mut s.bus, FreezeTarget::Strip(s.group));
    s.bus
        .execute(
            Command::SetTrackSolo {
                id: s.lonely,
                soloed: true,
            },
            Origin::User,
        )
        .unwrap();
    let p = s.bus.project();
    let mut snap = Snapshot::compile(p, 1);
    let gi = p.strip_index(s.group).unwrap();
    assert!(
        !snap.strips[gi].muted,
        "live, the solo silences its tracks instead"
    );
    snap.strips[gi].frozen.as_mut().unwrap().audio =
        Some(std::sync::Arc::new(freeze::FrozenAudio {
            key: "k".into(),
            rate: 48_000,
            frames: 10,
            reader: StreamRef(std::sync::Arc::new(())),
        }));
    freeze::settle(p, &mut snap);
    assert!(snap.strips[gi].muted);
}

#[test]
fn pattern_mode_plays_frozen_chains_live() {
    let mut s = song();
    freeze(&mut s.bus, FreezeTarget::Strip(s.group));
    let p = cantus_core::pattern::audition(s.bus.project(), None);
    assert!(!p.any_frozen());
}

#[test]
fn a_modulator_driving_a_frozen_insert_is_locked_and_one_following_a_region_strip_wakes_it() {
    let mut s = song();
    let mut lfo = Modulator::new(ModulatorId(s.bus.alloc_id()), ModKind::Lfo);
    lfo.routes.push(ModRoute {
        target: AutoTarget::Effect {
            effect: s.comp,
            key: "ratio".into(),
        },
        depth: 0.2,
    });
    let lfo_id = lfo.id;
    s.bus
        .execute(
            Command::InsertModulator {
                host: ModHost::Strip(s.group),
                index: 0,
                modulator: Box::new(lfo.clone()),
            },
            Origin::User,
        )
        .unwrap();
    freeze(&mut s.bus, FreezeTarget::Strip(s.group));
    let mut faster = lfo.clone();
    faster.amount = 0.5;
    assert_eq!(
        refused_by(
            &mut s.bus,
            Command::SetModulator {
                modulator: Box::new(faster)
            }
        ),
        Some(FreezeTarget::Strip(s.group))
    );
    assert_eq!(
        refused_by(&mut s.bus, Command::RemoveModulator { id: lfo_id }),
        Some(FreezeTarget::Strip(s.group))
    );
    // A follower of the bass's strip driving the synth's delay (live): the bus runs.
    let mut f = Modulator::new(ModulatorId(s.bus.alloc_id()), ModKind::Follower);
    if let ModSource::Follower(src) = &mut f.source {
        src.listen = cantus_core::modulator::Listen::Strip(s.group);
    }
    f.routes.push(ModRoute {
        target: AutoTarget::Effect {
            effect: s.delay,
            key: "feedback".into(),
        },
        depth: 0.3,
    });
    let mut p = s.bus.project().clone();
    p.strip_mut(s.synth_strip).unwrap().modulators.push(f);
    let d = freeze::dormant(&p, &|_| true);
    assert!(
        d.roots.contains(&s.group),
        "the frozen strip itself plays its render"
    );
    assert!(d.tracks.contains(&s.drums), "its region still rests");
}

// ---- review 1 ---------------------------------------------------------------------------

/// A follower on `host` listening to `listen`, driving `target`.
fn follower(
    bus: &mut CommandBus,
    host: ModHost,
    listen: cantus_core::modulator::Listen,
    target: AutoTarget,
) {
    let mut f = Modulator::new(ModulatorId(bus.alloc_id()), ModKind::Follower);
    if let ModSource::Follower(src) = &mut f.source {
        src.listen = listen;
    }
    f.routes.push(ModRoute { target, depth: 0.3 });
    bus.execute(
        Command::InsertModulator {
            host,
            index: 0,
            modulator: Box::new(f),
        },
        Origin::User,
    )
    .unwrap();
}

#[test]
fn a_frozen_return_or_keyed_bus_never_silences_what_also_plays_live() {
    // A return fed by a send from a strip that plays to the master.
    let mut s = song();
    freeze(&mut s.bus, FreezeTarget::Strip(s.reverb));
    let d = freeze::dormant(s.bus.project(), &|_| true);
    assert!(d.roots.contains(&s.reverb));
    assert!(!d.strips.contains(&s.synth_strip) && !d.tracks.contains(&s.synth));
    // A vocoder's note source that plays to the master on its own.
    let mut s = song();
    let mut p = s.bus.project().clone();
    let mut voc = p.make_effect(EffectKind::Gate);
    voc.midi_from = Some(s.lonely);
    p.strip_mut(s.group).unwrap().effects.push(voc);
    s.bus = CommandBus::new(p);
    freeze(&mut s.bus, FreezeTarget::Strip(s.group));
    assert!(
        freeze::region(s.bus.project(), FreezeTarget::Strip(s.group))
            .tracks
            .contains(&s.lonely)
    );
    let d = freeze::dormant(s.bus.project(), &|_| true);
    assert!(!d.tracks.contains(&s.lonely), "the note source plays on");
    assert!(
        d.tracks.contains(&s.drums),
        "what only the group hears rests"
    );
}

#[test]
fn a_live_follower_of_a_region_strip_wakes_it_and_what_it_gathers() {
    let mut s = song();
    // A percussion strip into the group, with a track of its own.
    let mut p = s.bus.project().clone();
    let perc_strip = p.strips[4].id;
    p.strip_mut(perc_strip).unwrap().output = Some(s.group);
    let mut perc = p.make_track("Perc");
    perc.strip = Some(perc_strip);
    let perc_id = perc.id;
    p.tracks.push(perc);
    s.bus = CommandBus::new(p);
    freeze(&mut s.bus, FreezeTarget::Strip(s.group));
    let d = freeze::dormant(s.bus.project(), &|_| true);
    assert!(d.strips.contains(&perc_strip) && d.tracks.contains(&perc_id));
    // A follower on the synth strip (live) listens to the percussion strip.
    let delay = s.delay;
    follower(
        &mut s.bus,
        ModHost::Strip(s.synth_strip),
        cantus_core::modulator::Listen::Strip(perc_strip),
        AutoTarget::Effect {
            effect: delay,
            key: "feedback".into(),
        },
    );
    let d = freeze::dormant(s.bus.project(), &|_| true);
    assert!(!d.strips.contains(&perc_strip), "the strip it follows runs");
    assert!(!d.tracks.contains(&perc_id), "and what that strip gathers");
    assert!(
        d.tracks.contains(&s.drums),
        "the rest of the region still rests"
    );
}

#[test]
fn a_frozen_tracks_region_takes_in_the_audio_its_modulators_follow() {
    let mut s = song();
    let drums = s.drums;
    follower(
        &mut s.bus,
        ModHost::Track(drums),
        cantus_core::modulator::Listen::Strip(s.kick_strip),
        AutoTarget::Instrument {
            track: drums,
            key: "cutoff".into(),
        },
    );
    let target = FreezeTarget::Track(drums);
    let r = freeze::region(s.bus.project(), target);
    assert!(r.strips.contains(&s.kick_strip) && r.tracks.contains(&s.kick));
    assert!(!r.hears_root);
    // The kick's notes are in its sound.
    let kick_clip = s.bus.project().track(s.kick).unwrap().clips[0].id;
    let note = s.bus.project().track(s.kick).unwrap().clips[0].notes[0].clone();
    let mut moved = note.clone();
    moved.pitch = 61;
    let edit = Command::SetNotes {
        track: s.kick,
        clip: kick_clip,
        notes: vec![moved],
    };
    assert!(moves(&s, target, edit.clone()));
    freeze(&mut s.bus, target);
    assert_eq!(refused_by(&mut s.bus, edit), Some(target));
    assert_eq!(
        refused_by(
            &mut s.bus,
            Command::SetTrackGain {
                id: s.kick,
                gain_db: -4.0
            }
        ),
        Some(target)
    );
    // Its own level stays live.
    assert_eq!(
        refused_by(
            &mut s.bus,
            Command::SetTrackGain {
                id: drums,
                gain_db: -4.0
            }
        ),
        None
    );
    assert!(freeze::consistent(s.bus.project()).is_ok());
}

#[test]
fn a_follower_of_the_frozen_strip_itself_locks_its_fader() {
    let mut s = song();
    let comp = s.comp;
    follower(
        &mut s.bus,
        ModHost::Strip(s.group),
        cantus_core::modulator::Listen::Strip(s.group),
        AutoTarget::Effect {
            effect: comp,
            key: "threshold".into(),
        },
    );
    let target = FreezeTarget::Strip(s.group);
    assert!(freeze::region(s.bus.project(), target).hears_root);
    let fader = Command::SetStripGain {
        id: s.group,
        gain_db: -6.0,
    };
    assert!(moves(&s, target, fader.clone()), "the fader is heard");
    freeze(&mut s.bus, target);
    assert_eq!(refused_by(&mut s.bus, fader), Some(target));
    assert!(freeze::consistent(s.bus.project()).is_ok());
}

#[test]
fn a_frozen_strips_only_track_keeps_its_mute_and_solo_live() {
    let mut s = song();
    let target = FreezeTarget::Strip(s.synth_strip);
    assert_eq!(freeze::region(s.bus.project(), target).own, Some(s.synth));
    assert_eq!(
        freeze::region(s.bus.project(), FreezeTarget::Strip(s.group)).own,
        None
    );
    freeze(&mut s.bus, target);
    let key_before = key(&s.bus, target);
    assert_eq!(
        refused_by(
            &mut s.bus,
            Command::SetTrackMute {
                id: s.synth,
                muted: true,
            }
        ),
        None
    );
    assert_eq!(key(&s.bus, target), key_before);
    assert!(freeze::consistent(s.bus.project()).is_ok());
    // Muted: the strip is silenced while it plays its render.
    assert_eq!(
        freeze::solo_play(s.bus.project(), target),
        freeze::SoloPlay::Silenced
    );
    s.bus.undo().unwrap();
    assert_eq!(
        freeze::solo_play(s.bus.project(), target),
        freeze::SoloPlay::Render
    );
    // A solo elsewhere silences it; its own solo does not.
    s.bus
        .execute(
            Command::SetTrackSolo {
                id: s.lonely,
                soloed: true,
            },
            Origin::User,
        )
        .unwrap();
    assert_eq!(
        freeze::solo_play(s.bus.project(), target),
        freeze::SoloPlay::Silenced
    );
    assert_eq!(
        refused_by(
            &mut s.bus,
            Command::SetTrackSolo {
                id: s.synth,
                soloed: true,
            }
        ),
        None
    );
    assert_eq!(
        freeze::solo_play(s.bus.project(), target),
        freeze::SoloPlay::Render
    );
    assert_eq!(key(&s.bus, target), key_before);
    // Its level is inside the render.
    assert_eq!(
        refused_by(
            &mut s.bus,
            Command::SetTrackGain {
                id: s.synth,
                gain_db: -3.0
            }
        ),
        Some(target)
    );
    // The render is made unmuted and unsoloed.
    let mut p = s.bus.project().clone();
    p.track_mut(s.synth).unwrap().muted = true;
    freeze::neutral(&mut p, target);
    assert!(!p.track(s.synth).unwrap().muted && !p.any_solo());
}

#[test]
fn freezing_a_region_with_a_solo_inside_is_refused_and_a_solo_elsewhere_is_not() {
    let mut s = song();
    let target = FreezeTarget::Strip(s.group);
    s.bus
        .execute(
            Command::SetTrackSolo {
                id: s.drums,
                soloed: true,
            },
            Origin::User,
        )
        .unwrap();
    assert_eq!(
        freeze::freeze_commands(s.bus.project(), target),
        Err(CannotFreeze::SoloedTrack(s.drums))
    );
    s.bus.undo().unwrap();
    s.bus
        .execute(
            Command::SetStripSolo {
                id: s.kick_strip,
                soloed: true,
            },
            Origin::User,
        )
        .unwrap();
    assert_eq!(
        freeze::freeze_commands(s.bus.project(), target),
        Err(CannotFreeze::SoloedStrip(s.kick_strip))
    );
    s.bus.undo().unwrap();
    // Elsewhere, or the frozen strip itself: allowed (the render is made unsoloed).
    for cmd in [
        Command::SetTrackSolo {
            id: s.lonely,
            soloed: true,
        },
        Command::SetStripSolo {
            id: s.group,
            soloed: true,
        },
    ] {
        s.bus.execute(cmd, Origin::User).unwrap();
    }
    assert!(freeze::freeze_commands(s.bus.project(), target).is_ok());
}

#[test]
fn moving_strips_and_tracks_keeps_every_key_or_is_refused() {
    let mut s = song();
    let target = FreezeTarget::Strip(s.group);
    freeze(&mut s.bus, target);
    // The frozen strip itself moved on the desk: nothing to hear.
    let before = key(&s.bus, target);
    assert_eq!(
        refused_by(
            &mut s.bus,
            Command::MoveStrip {
                id: s.group,
                index: 6
            }
        ),
        None
    );
    assert_eq!(key(&s.bus, target), before);
    // A track elsewhere moved.
    assert_eq!(
        refused_by(
            &mut s.bus,
            Command::MoveTrack {
                id: s.lonely,
                index: 0
            }
        ),
        None
    );
    assert!(freeze::consistent(s.bus.project()).is_ok());
    // A strip of the region moved (the order of the group's sums): refused.
    assert_eq!(
        refused_by(
            &mut s.bus,
            Command::MoveStrip {
                id: s.kick_strip,
                index: 8
            }
        ),
        Some(target)
    );
    // Two automation clips of one target on two tracks: their tracks' order is nothing
    // to hear unless they start together.
    let mut p = s.bus.project().clone();
    let comp = s.comp;
    let auto = |p: &mut Project, at: Ticks, v: f32| {
        let mut c = p.make_clip("ratio", at, Ticks::beats(4));
        c.automation = Some(Automation::new(
            AutoTarget::Effect {
                effect: comp,
                key: "ratio".into(),
            },
            vec![AutoPoint::new(Ticks::ZERO, v)],
        ));
        c
    };
    let a = auto(&mut p, Ticks::ZERO, 0.5);
    let b = auto(&mut p, Ticks::beats(8), 0.5);
    p.track_mut(s.lonely).unwrap().clips.push(a);
    p.track_mut(s.synth).unwrap().clips.push(b);
    let swap = |p: &mut Project| {
        let x = p.track_index(s.lonely).unwrap();
        let y = p.track_index(s.synth).unwrap();
        p.tracks.swap(x, y);
    };
    let k1 = freeze::content_key(&p, target).unwrap();
    swap(&mut p);
    assert_eq!(freeze::content_key(&p, target).unwrap(), k1);
    // Starting together, the later track wins: their order is in the key.
    let c = auto(&mut p, Ticks::ZERO, 0.9);
    p.track_mut(s.synth).unwrap().clips.push(c);
    let k2 = freeze::content_key(&p, target).unwrap();
    swap(&mut p);
    assert_ne!(freeze::content_key(&p, target).unwrap(), k2);
}

#[test]
fn a_frozen_takes_file_moved_by_saving_rekeys_its_freeze_in_the_same_step() {
    let mut s = song();
    let mut p = s.bus.project().clone();
    let id = AudioSourceId(p.alloc_id());
    p.audio_pool.push(AudioSource {
        id,
        name: "take".into(),
        path: "C:/scratch/take 1.wav".into(),
        sample_rate: 48_000,
        channels: 1,
        frames: 48_000,
        sha256: None,
        recorded: true,
    });
    let clip = p.make_audio_clip("take", id, Ticks::ZERO, Ticks::beats(4));
    p.track_mut(s.synth).unwrap().clips.push(clip);
    s.bus = CommandBus::new(p);
    let target = FreezeTarget::Strip(s.synth_strip);
    freeze(&mut s.bus, target);
    let path = Command::SetAudioSourcePath {
        id,
        path: "Audio/take 1.wav".into(),
    };
    // On its own the move is refused: the path is in the key.
    assert_eq!(refused_by(&mut s.bus, path.clone()), Some(target));
    let old = key(&s.bus, target);
    let (batch, moved) = freeze::rekeyed(s.bus.project(), "cmd.collect_audio", vec![path]);
    assert_eq!(moved.len(), 1);
    assert_eq!((moved[0].0, moved[0].1.as_str()), (target, old.as_str()));
    s.bus.execute(batch, Origin::User).unwrap();
    assert_eq!(
        s.bus.project().audio_source(id).unwrap().path,
        "Audio/take 1.wav"
    );
    assert_eq!(
        s.bus.project().frozen(target).unwrap().content,
        moved[0].2,
        "frozen still, with its new key"
    );
    assert!(freeze::consistent(s.bus.project()).is_ok());
    // One undo step back to where it was.
    s.bus.undo().unwrap();
    assert_eq!(s.bus.project().frozen(target).unwrap().content, old);
    assert!(freeze::consistent(s.bus.project()).is_ok());
}

// ---- review 2 ---------------------------------------------------------------------------

#[test]
fn a_follower_of_a_bus_the_frozen_strip_plays_into_locks_its_fader() {
    let mut s = song();
    // The synth's strip plays into the group; a follower of the group drives its delay.
    let mut p = s.bus.project().clone();
    p.strip_mut(s.synth_strip).unwrap().output = Some(s.group);
    s.bus = CommandBus::new(p);
    let delay = s.delay;
    follower(
        &mut s.bus,
        ModHost::Strip(s.synth_strip),
        cantus_core::modulator::Listen::Strip(s.group),
        AutoTarget::Effect {
            effect: delay,
            key: "feedback".into(),
        },
    );
    let target = FreezeTarget::Strip(s.synth_strip);
    assert!(freeze::region(s.bus.project(), target).hears_root);
    let fader = Command::SetStripGain {
        id: s.synth_strip,
        gain_db: -6.0,
    };
    assert!(moves(&s, target, fader.clone()), "its fader is heard");
    freeze(&mut s.bus, target);
    assert_eq!(refused_by(&mut s.bus, fader), Some(target));
}

#[test]
fn the_pan_law_is_in_the_key_of_a_frozen_strip_heard_by_its_own_follower() {
    let mut s = song();
    let delay = s.delay;
    follower(
        &mut s.bus,
        ModHost::Strip(s.synth_strip),
        cantus_core::modulator::Listen::Host,
        AutoTarget::Effect {
            effect: delay,
            key: "feedback".into(),
        },
    );
    let target = FreezeTarget::Strip(s.synth_strip);
    let r = freeze::region(s.bus.project(), target);
    assert!(r.hears_root && r.strips.len() == 1);
    assert!(moves(
        &s,
        target,
        Command::SetPanLaw {
            law: PanLaw::ZeroDb
        }
    ));
}

#[test]
fn a_frozen_track_heard_by_its_own_follower_cannot_be_frozen_soloed() {
    let mut s = song();
    let drums = s.drums;
    follower(
        &mut s.bus,
        ModHost::Track(drums),
        cantus_core::modulator::Listen::Strip(s.group),
        AutoTarget::Instrument {
            track: drums,
            key: "cutoff".into(),
        },
    );
    s.bus
        .execute(
            Command::SetTrackSolo {
                id: drums,
                soloed: true,
            },
            Origin::User,
        )
        .unwrap();
    let target = FreezeTarget::Track(drums);
    assert!(freeze::region(s.bus.project(), target).hears_root);
    assert_eq!(
        freeze::freeze_commands(s.bus.project(), target),
        Err(CannotFreeze::SoloedTrack(drums))
    );
}

#[test]
fn a_frozen_strips_only_track_can_be_moved_among_the_others() {
    let mut s = song();
    let target = FreezeTarget::Strip(s.synth_strip);
    freeze(&mut s.bus, target);
    let before = key(&s.bus, target);
    assert_eq!(
        refused_by(
            &mut s.bus,
            Command::MoveTrack {
                id: s.synth,
                index: 3
            }
        ),
        None
    );
    assert_eq!(key(&s.bus, target), before);
    // Two tracks summed by one strip keep their order in the key.
    let group = FreezeTarget::Strip(s.group);
    let mut p = s.bus.project().clone();
    let k1 = freeze::content_key(&p, group).unwrap();
    let (a, b) = (
        p.track_index(s.drums).unwrap(),
        p.track_index(s.bass).unwrap(),
    );
    p.tracks.swap(a, b);
    assert_ne!(freeze::content_key(&p, group).unwrap(), k1);
}

#[test]
fn a_solo_that_silences_part_of_a_region_plays_it_live() {
    let mut s = song();
    let group = FreezeTarget::Strip(s.group);
    let synth = FreezeTarget::Strip(s.synth_strip);
    freeze(&mut s.bus, group);
    freeze(&mut s.bus, synth);
    let solo = |bus: &mut CommandBus, cmd: Command| {
        bus.execute(cmd, Origin::User).unwrap();
    };
    assert_eq!(
        freeze::solo_play(s.bus.project(), group),
        freeze::SoloPlay::Render
    );
    // A track elsewhere soloed: everything the group gathers is silent: muted.
    solo(
        &mut s.bus,
        Command::SetTrackSolo {
            id: s.lonely,
            soloed: true,
        },
    );
    assert_eq!(
        freeze::solo_play(s.bus.project(), group),
        freeze::SoloPlay::Silenced
    );
    s.bus.undo().unwrap();
    // The group soloed on the desk: its kick key (a strip that only keys it) goes silent
    // live, which its render cannot follow.
    solo(
        &mut s.bus,
        Command::SetStripSolo {
            id: s.group,
            soloed: true,
        },
    );
    assert_eq!(
        freeze::solo_play(s.bus.project(), group),
        freeze::SoloPlay::Live
    );
    let snap = Snapshot::compile(s.bus.project(), 1);
    let gi = s.bus.project().strip_index(s.group).unwrap();
    assert!(
        snap.strips[gi]
            .frozen
            .as_ref()
            .is_some_and(|f| f.live && !f.plays()),
        "played live"
    );
    s.bus.undo().unwrap();
    // The synth strip's only track soloed: nothing else in its region: its render.
    solo(
        &mut s.bus,
        Command::SetTrackSolo {
            id: s.synth,
            soloed: true,
        },
    );
    assert_eq!(
        freeze::solo_play(s.bus.project(), synth),
        freeze::SoloPlay::Render
    );
}

#[test]
fn a_send_that_carries_nothing_and_a_note_source_do_not_wake_a_region() {
    let mut s = song();
    // A strip into the group, with a send to the reverb switched off.
    let mut p = s.bus.project().clone();
    let perc_strip = p.strips[4].id;
    p.strip_mut(perc_strip).unwrap().output = Some(s.group);
    p.strip_mut(perc_strip).unwrap().sends.push(Send {
        to: s.reverb,
        level: 0.6,
        enabled: false,
        tap: SendTap::Post,
    });
    // The bass's notes heard by an insert on the synth's strip (live).
    let mut gate = p.make_effect(EffectKind::Gate);
    gate.midi_from = Some(s.bass);
    p.strip_mut(s.synth_strip).unwrap().effects.push(gate);
    s.bus = CommandBus::new(p);
    freeze(&mut s.bus, FreezeTarget::Strip(s.group));
    let d = freeze::dormant(s.bus.project(), &|_| true);
    assert!(d.strips.contains(&perc_strip), "an off send is no way out");
    assert!(d.notes.contains(&s.bass), "the bass's notes run");
    assert!(!d.tracks.contains(&s.bass) && d.instrument_rests(s.bass));
}

// ---- review 3 ---------------------------------------------------------------------

fn solo_track(bus: &mut CommandBus, id: TrackId) {
    bus.execute(Command::SetTrackSolo { id, soloed: true }, Origin::User)
        .unwrap();
}

#[test]
fn an_unrelated_strip_solo_silences_a_frozen_bus_without_thawing_it() {
    // The group (keyed from the kick strip) frozen; the synth's strip soloed on the desk:
    // the group is not heard at all — its render muted, nothing of it woken.
    let mut s = song();
    let group = FreezeTarget::Strip(s.group);
    freeze(&mut s.bus, group);
    s.bus
        .execute(
            Command::SetStripSolo {
                id: s.synth_strip,
                soloed: true,
            },
            Origin::User,
        )
        .unwrap();
    assert_eq!(
        freeze::solo_play(s.bus.project(), group),
        freeze::SoloPlay::Silenced
    );
}

#[test]
fn muting_a_keyed_frozen_strips_only_input_silences_it() {
    // The synth's strip keyed from the kick strip, frozen; its only input muted (live).
    let mut s = song();
    let mut p = s.bus.project().clone();
    let mut comp = p.make_effect(EffectKind::Compressor);
    comp.sidechain = Some(s.kick_strip);
    p.strip_mut(s.synth_strip).unwrap().effects.push(comp);
    s.bus = CommandBus::new(p);
    let target = FreezeTarget::Strip(s.synth_strip);
    freeze(&mut s.bus, target);
    s.bus
        .execute(
            Command::SetTrackMute {
                id: s.synth,
                muted: true,
            },
            Origin::User,
        )
        .unwrap();
    assert_eq!(
        freeze::solo_play(s.bus.project(), target),
        freeze::SoloPlay::Silenced,
        "its chain would only process silence"
    );
}

#[test]
fn a_frozen_track_silenced_by_a_solo_plays_its_render() {
    // The drums frozen as a source, with a follower of the kick strip on its instrument:
    // its region holds the kick. Another track soloed: the drums are not heard anyway.
    let mut s = song();
    follower(
        &mut s.bus,
        ModHost::Track(s.drums),
        cantus_core::modulator::Listen::Strip(s.kick_strip),
        AutoTarget::Instrument {
            track: s.drums,
            key: "cutoff".into(),
        },
    );
    let target = FreezeTarget::Track(s.drums);
    freeze(&mut s.bus, target);
    solo_track(&mut s.bus, s.lonely);
    assert_eq!(
        freeze::solo_play(s.bus.project(), target),
        freeze::SoloPlay::Render,
        "its own level silences it"
    );
}

#[test]
fn a_note_source_silenced_by_a_solo_does_not_thaw_a_frozen_strip() {
    // The synth's strip hears the lonely track's notes through a gate; frozen. Its own
    // track soloed (live): the lonely track is silenced, but its notes still reach the gate.
    let mut s = song();
    let mut p = s.bus.project().clone();
    let mut gate = p.make_effect(EffectKind::Gate);
    gate.midi_from = Some(s.lonely);
    p.strip_mut(s.synth_strip).unwrap().effects.push(gate);
    s.bus = CommandBus::new(p);
    let target = FreezeTarget::Strip(s.synth_strip);
    freeze(&mut s.bus, target);
    solo_track(&mut s.bus, s.synth);
    assert_eq!(
        freeze::solo_play(s.bus.project(), target),
        freeze::SoloPlay::Render
    );
}

#[test]
fn a_target_played_live_keeps_its_render_in_the_snapshot() {
    // The group soloed on the desk: its key goes silent, so it plays live — but its render
    // stays in the snapshot (marked live), so going back to it finds its blocks.
    let mut s = song();
    let group = FreezeTarget::Strip(s.group);
    freeze(&mut s.bus, group);
    s.bus
        .execute(
            Command::SetStripSolo {
                id: s.group,
                soloed: true,
            },
            Origin::User,
        )
        .unwrap();
    assert_eq!(
        freeze::solo_play(s.bus.project(), group),
        freeze::SoloPlay::Live
    );
    let snap = Snapshot::compile(s.bus.project(), 1);
    let gi = s.bus.project().strip_index(s.group).unwrap();
    let f = snap.strips[gi].frozen.as_ref().expect("kept");
    assert!(f.live && !f.plays());
}

#[test]
fn the_keys_an_undo_wants_include_removed_frozen_tracks_strips_and_projects() {
    let mut s = song();
    let track = FreezeTarget::Track(s.lonely);
    freeze(&mut s.bus, track);
    let k_track = key(&s.bus, track);
    let strip = FreezeTarget::Strip(s.reverb);
    freeze(&mut s.bus, strip);
    let k_strip = key(&s.bus, strip);
    let keys = |c: &Command| {
        let mut out = std::collections::BTreeSet::new();
        freeze::keys_in(c, &mut out);
        out
    };
    let p = s.bus.project().clone();
    let t = p.track(s.lonely).unwrap().clone();
    let st = p.strip(s.reverb).unwrap().clone();
    // A removed frozen track's undo is an InsertTrack holding it frozen.
    assert!(keys(&Command::InsertTrack {
        index: 0,
        track: Box::new(t)
    })
    .contains(&k_track));
    assert!(keys(&Command::InsertStrip {
        index: 0,
        strip: Box::new(st)
    })
    .contains(&k_strip));
    let all = keys(&Command::ReplaceProject {
        project: Box::new(p),
    });
    assert!(all.contains(&k_track) && all.contains(&k_strip));
}

#[test]
fn a_track_delay_a_bounce_could_not_have_kept_is_refused_and_repaired() {
    let bad = Lateness {
        frames: 1_000_000_000_000_000,
        rate: 1,
    };
    let good = Lateness {
        frames: 4_608,
        rate: 48_000,
    };
    assert!(!bad.is_valid() && good.is_valid());
    assert_eq!(bad.at(48_000.0), 0, "never into the plan");
    assert_eq!(good.at(96_000.0), 9_216);
    let mut s = song();
    // Set and cleared, each the other's exact inverse; a bad one refused.
    s.bus
        .execute(
            Command::SetTrackLateness {
                id: s.lonely,
                lateness: Some(good),
            },
            Origin::User,
        )
        .unwrap();
    assert_eq!(
        s.bus.project().track(s.lonely).unwrap().lateness,
        Some(good)
    );
    s.bus.undo().unwrap();
    assert_eq!(s.bus.project().track(s.lonely).unwrap().lateness, None);
    assert!(s
        .bus
        .execute(
            Command::SetTrackLateness {
                id: s.lonely,
                lateness: Some(bad),
            },
            Origin::User,
        )
        .is_err());
    let mut t = s.bus.project().track(s.lonely).unwrap().clone();
    t.id = TrackId(s.bus.alloc_id());
    t.lateness = Some(bad);
    assert!(s
        .bus
        .execute(
            Command::InsertTrack {
                index: 0,
                track: Box::new(t),
            },
            Origin::User,
        )
        .is_err());
    // A file holding one: dropped on load.
    let mut p = s.bus.project().clone();
    p.tracks[0].lateness = Some(bad);
    p.tracks[1].lateness = Some(good);
    assert_eq!(p.repair_lateness(), 1);
    assert_eq!(p.tracks[0].lateness, None);
    assert_eq!(p.tracks[1].lateness, Some(good));
}

#[test]
fn a_track_delay_is_locked_inside_a_frozen_region() {
    let mut s = song();
    freeze(&mut s.bus, FreezeTarget::Strip(s.group));
    assert_eq!(
        refused_by(
            &mut s.bus,
            Command::SetTrackLateness {
                id: s.drums,
                lateness: Some(Lateness {
                    frames: 100,
                    rate: 48_000
                }),
            }
        ),
        Some(FreezeTarget::Strip(s.group))
    );
}

/// r41 review: since ADR 0153 an effect can follow the song's key — Nitor on `key` 0 (its
/// default), alone or as a board's pedal — and then the key is part of what a frozen strip
/// sounds like: a key change is refused while it is frozen (it would reuse a render tuned
/// to the old key), and the content key moves with it. A Nitor on a key of its own leaves
/// the key out, as every other effect does.
#[test]
fn an_effect_following_the_song_s_key_puts_the_key_in_the_freeze() {
    let in_c = Some(Key::new(0, ScaleKind::Major));
    let in_g = Some(Key::new(7, ScaleKind::Major));
    let with = |spec: EffectSpec| {
        let s = song();
        let mut p = s.bus.project().clone();
        let mut slot = p.make_effect(spec.kind);
        slot.spec = spec;
        p.strip_mut(s.synth_strip).unwrap().effects.push(slot);
        p.key = in_c;
        (CommandBus::new(p), s.synth_strip)
    };
    let nitor = EffectSpec::new(EffectKind::Enhancer);
    assert!(nitor.reads_song_key(), "Nitor follows the song by default");
    let mut fixed = nitor.clone();
    fixed.set("key", 3.0).unwrap();
    assert!(!fixed.reads_song_key());
    let mut board = EffectSpec::new(EffectKind::Board);
    board.board = Some(Box::new(Board {
        pedals: vec![Pedal::new(PedalId(0), nitor.clone())],
        macros: Vec::new(),
    }));
    assert!(
        board.reads_song_key(),
        "a board whose pedal follows the song"
    );
    for (what, spec, follows) in [
        ("Nitor", nitor, true),
        ("a board's Nitor", board, true),
        ("Nitor on its own key", fixed, false),
    ] {
        let (mut bus, strip) = with(spec);
        let t = FreezeTarget::Strip(strip);
        let before = key(&bus, t);
        let mut moved = bus.project().clone();
        moved.key = in_g;
        let after = freeze::content_key(&moved, t).unwrap();
        assert_eq!(before != after, follows, "{what}: the content key");
        freeze(&mut bus, t);
        let refused = refused_by(&mut bus, Command::SetProjectKey { key: in_g });
        assert_eq!(
            refused.is_some(),
            follows,
            "{what}: a key change while frozen"
        );
        assert_eq!(freeze::consistent(bus.project()), Ok(()), "{what}");
    }
}

/// r41:fuzz-two — seed 378 of the main undo fuzz: a frozen strip's own pan law set (a side
/// stream's `SetStripPanLaw`) moved its key without a refusal, and the next command was
/// blamed. The law is applied after the tap, with the strip's pan (ADR 0100 §3): it stays
/// live with the pan — outside the key — unless something in the region hears the strip;
/// a region strip's law is locked as its pan is.
#[test]
fn a_frozen_strips_own_pan_law_stays_live_with_its_pan_and_a_region_strips_is_locked() {
    let mut s = song();
    let target = FreezeTarget::Strip(s.group);
    let before = key(&s.bus, target);
    for law in [Some(PanLaw::ZeroDb), Some(PanLaw::Minus6dB), None] {
        let mut p = s.bus.project().clone();
        Command::SetStripPanLaw { id: s.group, law }
            .apply(&mut p)
            .unwrap();
        assert_eq!(
            freeze::content_key(&p, target).unwrap(),
            before,
            "{law:?}: the root's law is no part of its frozen sound"
        );
    }
    freeze(&mut s.bus, target);
    for law in [Some(PanLaw::ZeroDb), None] {
        assert_eq!(
            refused_by(&mut s.bus, Command::SetStripPanLaw { id: s.group, law }),
            None,
            "{law:?}: the frozen strip's own law stays live"
        );
        assert_eq!(freeze::consistent(s.bus.project()), Ok(()), "{law:?}");
    }
    // A strip of the region (the key's): its law places what the bus gathers.
    assert_eq!(
        refused_by(
            &mut s.bus,
            Command::SetStripPanLaw {
                id: s.kick_strip,
                law: Some(PanLaw::ZeroDb),
            }
        ),
        Some(target)
    );
    // Heard by its own follower, the root's pan is in its sound, and so is its law.
    let mut s = song();
    let delay = s.delay;
    follower(
        &mut s.bus,
        ModHost::Strip(s.synth_strip),
        cantus_core::modulator::Listen::Host,
        AutoTarget::Effect {
            effect: delay,
            key: "feedback".into(),
        },
    );
    let heard = FreezeTarget::Strip(s.synth_strip);
    assert!(moves(
        &s,
        heard,
        Command::SetStripPanLaw {
            id: s.synth_strip,
            law: Some(PanLaw::ZeroDb),
        }
    ));
    freeze(&mut s.bus, heard);
    assert_eq!(
        refused_by(
            &mut s.bus,
            Command::SetStripPanLaw {
                id: s.synth_strip,
                law: Some(PanLaw::ZeroDb),
            }
        ),
        Some(heard)
    );
    assert_eq!(freeze::consistent(s.bus.project()), Ok(()));
}

/// r41:fuzz-two — the audit seed 378 asked for: every clip-level edit of a track a frozen
/// strip gathers is refused, the project unchanged — on the clip itself and through a linked
/// sibling on a track outside the region (an edit through one changes them all); the same
/// edits on a clip of its own outside go through.
#[test]
fn every_clip_edit_that_reaches_a_frozen_region_is_refused_directly_or_through_a_sibling() {
    let s = song();
    let mut p = s.bus.project().clone();
    let link = LinkId(p.alloc_id());
    let drums_clip = p.track(s.drums).unwrap().clips[0].id;
    let mut twin = p.track(s.drums).unwrap().clips[0].clone();
    twin.id = ClipId(p.alloc_id());
    twin.start = Ticks::beats(16);
    twin.link = Some(link);
    let twin_id = twin.id;
    p.track_mut(s.drums).unwrap().clips[0].link = Some(link);
    p.track_mut(s.lonely).unwrap().clips.push(twin);
    // A clip of the lonely track's own, outside every region.
    let own = p.track(s.lonely).unwrap().clips[0].id;
    let mut bus = CommandBus::new(p);
    links::check(bus.project()).unwrap();
    let target = FreezeTarget::Strip(s.group);
    freeze(&mut bus, target);
    let swing = cantus_core::groove::GrooveSource::builtins()
        .next()
        .unwrap();
    let edits = |track: TrackId, clip: ClipId, note: &Note| -> Vec<Command> {
        vec![
            Command::SetClipSkipNoteFx {
                track,
                clip,
                skip: true,
            },
            Command::SetClipGroove {
                track,
                clip,
                groove: Some(cantus_core::groove::ClipGroove::new(swing)),
            },
            Command::SetClipMute {
                track,
                clip,
                muted: true,
            },
            Command::SetClipBounds {
                track,
                clip,
                start: Ticks::beats(1),
                length: Ticks::beats(4),
            },
            Command::SetClipOffset {
                track,
                clip,
                offset: Ticks::QUARTER,
            },
            Command::SetClipLoop {
                track,
                clip,
                content_length: Some(Ticks::beats(2)),
            },
            Command::SetClipLanes {
                track,
                clip,
                lanes: vec![ClipLane::new(
                    LaneKind::Cc(1),
                    vec![AutoPoint::new(Ticks::ZERO, 0.5)],
                )],
            },
            Command::SetClipLane {
                track,
                clip,
                lane: 1,
            },
            Command::SetNotes {
                track,
                clip,
                notes: vec![Note {
                    velocity: 30,
                    ..note.clone()
                }],
            },
            Command::InsertNotes {
                track,
                clip,
                notes: vec![Note {
                    id: NoteId(9_999),
                    pitch: 64,
                    ..note.clone()
                }],
            },
            Command::RemoveNotes {
                track,
                clip,
                ids: vec![note.id],
            },
            Command::SetClipLink {
                track,
                clip,
                link: None,
            },
            Command::RemoveClip { track, clip },
        ]
    };
    let note = bus.project().track(s.drums).unwrap().clips[0].notes[0].clone();
    for (what, track, clip) in [
        ("the region's clip", s.drums, drums_clip),
        ("its sibling outside", s.lonely, twin_id),
    ] {
        for cmd in edits(track, clip, &note) {
            let label = format!("{what}: {cmd:?}");
            assert_eq!(
                refused_by(&mut bus, cmd),
                Some(target),
                "{label} was not refused"
            );
        }
        assert_eq!(
            refused_by(
                &mut bus,
                Command::MoveClipToTrack {
                    from: track,
                    to: s.synth,
                    clip,
                }
            ),
            Some(target),
            "{what}: moved away"
        );
    }
    // Into the region from outside.
    assert_eq!(
        refused_by(
            &mut bus,
            Command::MoveClipToTrack {
                from: s.lonely,
                to: s.bass,
                clip: own,
            }
        ),
        Some(target)
    );
    assert_eq!(freeze::consistent(bus.project()), Ok(()));
    // The lonely track's own clip is nothing the frozen strip hears.
    let own_note = bus.project().track(s.lonely).unwrap().clips[0].notes[0].clone();
    let mut applied = 0;
    for cmd in edits(s.lonely, own, &own_note) {
        let label = format!("{cmd:?}");
        let mut probe = bus.project().clone();
        if cmd.clone().apply(&mut probe).is_err() {
            continue; // refused for its own reason, not a freeze
        }
        assert_eq!(refused_by(&mut bus, cmd), None, "{label} was refused");
        assert_eq!(freeze::consistent(bus.project()), Ok(()), "{label}");
        applied += 1;
    }
    assert!(applied >= 10, "the outside edits applied: {applied}");
}

/// r42 fix-engine (review correctness 4, ADR 0155): a frozen render made in one tuning is
/// not kept under another. The project's tuning moves the key of every region whose tracks
/// follow it; a song key a temperament follows moves it too; a track in its own `Equal` does
/// not; and at the default every key is the one it was before round 42.
#[test]
fn the_key_follows_the_tuning_its_tracks_play_in() {
    use cantus_core::tuning::{Temperament, TrackTuning, Tuning, TuningSystem};
    let s = song();
    let werck = |follow| Tuning {
        a4_hz: 415.0,
        system: TuningSystem::Temperament {
            id: Temperament::WerckmeisterIii,
            key: 3,
            follow_song_key: follow,
        },
        map: None,
    };
    let synth = FreezeTarget::Track(s.synth);
    let set = |t: Tuning| Command::SetProjectTuning {
        tuning: Box::new(t),
    };
    assert!(moves(&s, synth, set(werck(false))), "the project's tuning");
    assert!(moves(&s, FreezeTarget::Strip(s.group), set(werck(false))));
    // The default is the subject as it was: setting it changes nothing.
    assert!(!moves(&s, synth, set(Tuning::default())));
    // A track in plain 12-TET does not hear the project's tuning.
    let mut equal = song();
    equal
        .bus
        .execute(
            Command::SetTrackTuning {
                track: equal.synth,
                tuning: TrackTuning::Equal,
            },
            Origin::User,
        )
        .unwrap();
    assert!(!moves(&equal, synth, set(werck(false))));
    // A temperament that follows the song's key: the key moves it.
    let mut follows = song();
    follows.bus.execute(set(werck(true)), Origin::User).unwrap();
    let key = |root| Command::SetProjectKey {
        key: Some(cantus_core::scale::Key::new(
            root,
            cantus_core::scale::ScaleKind::Major,
        )),
    };
    follows.bus.execute(key(0), Origin::User).unwrap();
    assert!(moves(&follows, synth, key(7)), "rotated to G");
    // Without one, the song's key is nothing the synth hears.
    assert!(!moves(&s, synth, key(7)));
}

/// r42 fix2-model (review 10, ADR 0156): which frozen targets play the MTS-ESP master's
/// table — what the interface makes again when the master moves.
#[test]
fn a_target_follows_the_master_only_where_its_region_plays_external() {
    use cantus_core::tuning::{TrackTuning, Tuning, TuningSystem};
    let mut p = Project::new("ext");
    for name in ["a", "b"] {
        let t = p.make_track(name);
        p.tracks.push(t);
    }
    let (a, b) = (p.tracks[0].id, p.tracks[1].id);
    let ext = Tuning {
        system: TuningSystem::External,
        ..Tuning::default()
    };
    let follows = |p: &Project, t| freeze::follows_external(p, FreezeTarget::Track(t));
    assert!(!follows(&p, a), "equal temperament");
    p.tuning = ext.clone();
    assert!(follows(&p, a), "the project's External, followed");
    p.tracks[1].tuning = TrackTuning::Equal;
    assert!(!follows(&p, b), "a track in Equal ignores it");
    p.tuning = Tuning::default();
    p.tracks[1].tuning = TrackTuning::Own { tuning: ext };
    assert!(follows(&p, b), "its own External");
    assert!(!follows(&p, a));
}

/// r48:motor (ADR 0189) — a track's muted rows are a kit's: naming its keys makes it one, so
/// on a frozen track with muted rows that is refused, as is taking the names away. With no
/// row muted, how a part is written never changes what it plays.
#[test]
fn naming_a_frozen_tracks_keys_is_refused_where_it_wakes_muted_rows() {
    use cantus_core::drumfeel::{DrumFeel, RowFeel};
    let named = |s: &Song, on: bool| Command::SetTrackScore {
        track: s.lonely,
        settings: notation::ScoreSettings {
            drum_names: on
                .then(|| notation::DrumName {
                    key: 60,
                    name: "Boom".into(),
                })
                .into_iter()
                .collect(),
            ..Default::default()
        },
    };
    let target = |s: &Song| FreezeTarget::Track(s.lonely);
    let muted = |s: &Song| {
        let mut row = RowFeel::new(60);
        row.mute = true;
        Command::SetDrumFeel {
            track: s.lonely,
            feel: Some(Box::new(DrumFeel::new(s.lonely).with_row(row))),
        }
    };
    // No row muted: free, frozen or not.
    let mut s = song();
    let t = target(&s);
    assert!(!moves(&s, t, named(&s, true)));
    freeze(&mut s.bus, t);
    let c = named(&s, true);
    assert_eq!(refused_by(&mut s.bus, c), None);
    // A muted row, the keys named after: it would fall silent.
    let mut s = song();
    let c = muted(&s);
    s.bus.execute(c, Origin::User).unwrap();
    assert!(moves(&s, t, named(&s, true)));
    freeze(&mut s.bus, t);
    let c = named(&s, true);
    assert_eq!(refused_by(&mut s.bus, c), Some(t));
    // Named before: taking them away would wake it; another name changes nothing.
    let mut s = song();
    for c in [muted(&s), named(&s, true)] {
        s.bus.execute(c, Origin::User).unwrap();
    }
    freeze(&mut s.bus, t);
    let c = named(&s, false);
    assert_eq!(refused_by(&mut s.bus, c), Some(t));
    let mut c = named(&s, true);
    if let Command::SetTrackScore { settings, .. } = &mut c {
        settings.drum_names[0].name = "Crack".into();
    }
    assert_eq!(refused_by(&mut s.bus, c), None);
}
