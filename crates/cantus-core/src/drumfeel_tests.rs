use super::*;

#[test]
fn straight_swing_and_no_humanise_move_nothing_to_the_bit() {
    for t in [-961, 0, 1, 239, 240, 241, 480, 719, 960, 123_457] {
        assert_eq!(swung(Ticks(t), STRAIGHT, SwingGrid::Sixteenths), Ticks(t));
        assert_eq!(swung(Ticks(t), STRAIGHT, SwingGrid::Eighths), Ticks(t));
    }
    let row = RowFeel::new(42);
    assert!(row.is_default());
    assert_eq!(humanise(&row, NoteId(7), Ticks(240)), (0.0, 1.0));
}

#[test]
fn swing_moves_the_off_beat_and_never_the_beat() {
    // 66 % on sixteenths: the off-beat 240 lands at 480 · 0.66 = 316 (316.8 floored).
    assert_eq!(swung(Ticks(240), 66, SwingGrid::Sixteenths), Ticks(316));
    assert_eq!(swung(Ticks(0), 66, SwingGrid::Sixteenths), Ticks(0));
    assert_eq!(swung(Ticks(480), 66, SwingGrid::Sixteenths), Ticks(480));
    assert_eq!(
        swung(Ticks(960 + 240), 66, SwingGrid::Sixteenths),
        Ticks(960 + 316)
    );
    // On eighths the sixteenths' off-beat is not an off-beat: it moves only in proportion.
    assert_eq!(swung(Ticks(480), 60, SwingGrid::Eighths), Ticks(576));
    assert_eq!(swung(Ticks(960), 60, SwingGrid::Eighths), Ticks(960));
    // Order is kept.
    let mut last = i64::MIN;
    for t in 0..2000 {
        let s = swung(Ticks(t), 75, SwingGrid::Sixteenths).0;
        assert!(s >= last);
        last = s;
    }
}

#[test]
fn humanise_with_a_seed_is_the_same_every_time_and_differs_by_seed() {
    let mut row = RowFeel::new(38);
    row.timing_ms = 10;
    row.level_pct = 20;
    row.seed = 3;
    let a: Vec<_> = (0..64)
        .map(|k| humanise(&row, NoteId(k), Ticks(k as i64 * 240)))
        .collect();
    let b: Vec<_> = (0..64)
        .map(|k| humanise(&row, NoteId(k), Ticks(k as i64 * 240)))
        .collect();
    assert_eq!(a, b);
    assert!(a
        .iter()
        .all(|(t, l)| t.abs() <= 10.0 && (0.8..=1.2).contains(l)));
    assert!(a.iter().any(|(t, _)| t.abs() > 2.0), "it moves");
    row.seed = 4;
    let c: Vec<_> = (0..64)
        .map(|k| humanise(&row, NoteId(k), Ticks(k as i64 * 240)))
        .collect();
    assert_ne!(a, c, "another variation");
}

#[test]
fn note_repeat_at_a_sixteenth_stands_on_the_grid_to_the_tick() {
    let r = repeat(
        Ticks(960),
        Ticks(1920),
        4,
        75,
        RepeatVelocity::Ramp { from: 58, to: 112 },
    );
    let starts: Vec<i64> = r.iter().map(|s| s.0 .0).collect();
    assert_eq!(starts, [960, 1200, 1440, 1680]);
    assert!(r.iter().all(|s| s.1 == Ticks(180)));
    assert_eq!((r[0].2, r[3].2), (58, 112));
    // Triplet eighths: 320 ticks apart.
    let t = repeat(Ticks(0), Ticks(960), 3, 50, RepeatVelocity::Flat(90));
    assert_eq!(t.iter().map(|s| s.0 .0).collect::<Vec<_>>(), [0, 320, 640]);
    assert!(repeat(Ticks(5), Ticks(5), 4, 50, RepeatVelocity::Flat(90)).is_empty());
}

#[test]
fn a_feel_keeps_its_rows_sorted_and_drops_the_defaults() {
    let mut row = RowFeel::new(42);
    row.swing = 58;
    let f = DrumFeel::new(TrackId(1)).with_row(row);
    let mut snare = RowFeel::new(38);
    snare.timing_ms = 6;
    let f = f.with_row(snare);
    assert_eq!(f.rows.iter().map(|r| r.key).collect::<Vec<_>>(), [38, 42]);
    assert!(f.is_valid());
    let f = f.with_row(RowFeel::new(42));
    assert_eq!(f.rows.len(), 1);
    assert_eq!(f.row(38).map(|r| r.timing_ms), Some(6));
    let mut bad = RowFeel::new(38);
    bad.swing = 80;
    assert!(!bad.is_valid());
}

#[test]
fn the_hat_map_turns_openness_into_each_kits_value() {
    assert_eq!(HatCc::PLAIN.value(0.0), 0.0);
    assert_eq!(HatCc::PLAIN.value(1.0), 1.0);
    // Superior Drummer 3's way: 127 closed.
    let sd3 = HatCc {
        cc: 4,
        closed: 127,
        open: 0,
    };
    assert_eq!(sd3.value(0.0), 1.0);
    assert_eq!(sd3.value(1.0), 0.0);
    // A TD-02: 90 closed … 0 open.
    let td = HatCc {
        cc: 4,
        closed: 90,
        open: 0,
    };
    assert!((td.value(0.0) - 90.0 / 127.0).abs() < 1e-6);
    // Read back: every value the kit can send is the openness it was sent for.
    for map in [HatCc::PLAIN, sd3, td] {
        for k in 0..=20 {
            let o = k as f32 / 20.0;
            assert!((map.openness(map.value(o)) - o).abs() < 1e-5, "{map:?} {o}");
        }
    }
    // Past the map's range (a TD-02 sending 100): still closed.
    assert_eq!(td.openness(100.0 / 127.0), 0.0);
    let flat = HatCc {
        cc: 4,
        closed: 64,
        open: 64,
    };
    assert_eq!(flat.openness(0.3), 0.0);
}

#[test]
fn a_pedal_played_in_is_stored_as_openness_through_the_tracks_map() {
    use crate::clip_lanes::LaneKind;
    let mut p = crate::Project::new("kit");
    let mut track = p.make_track("Drums");
    track.instrument =
        crate::InstrumentSpec::Native(crate::NativeSpec::new(crate::InstrumentKind::Sampler));
    let t = track.id;
    // No map: as it came.
    assert_eq!(
        hat_in(&track, None, LaneKind::Cc(4), 0.7),
        (LaneKind::Cc(4), 0.7)
    );
    assert_eq!(hat_rest(&track, None), None);
    // A Roland module's pedal on CC 2, 90 closed: CC 2 becomes the openness lane.
    let mut feel = DrumFeel::new(t);
    feel.hat = Some(HatCc {
        cc: 2,
        closed: 90,
        open: 0,
    });
    let (k, v) = hat_in(&track, Some(&feel), LaneKind::Cc(2), 90.0 / 127.0);
    assert_eq!((k, v), (LaneKind::Cc(4), 0.0));
    let (_, v) = hat_in(&track, Some(&feel), LaneKind::Cc(2), 0.0);
    assert_eq!(v, 1.0);
    assert_eq!(
        hat_in(&track, Some(&feel), LaneKind::Cc(4), 0.5),
        (LaneKind::Cc(4), 0.5),
        "CC 4 is not this kit's pedal"
    );
    let (k, v) = hat_rest(&track, Some(&feel)).unwrap();
    assert_eq!(k, LaneKind::Cc(2));
    assert!((v - 90.0 / 127.0).abs() < 1e-6, "rests closed");
}

#[test]
fn on_tympanum_the_feels_map_is_the_e_kits_scale_and_tympanum_keeps_its_own() {
    use crate::clip_lanes::LaneKind;
    let mut p = crate::Project::new("kit");
    let mut track = p.make_track("Drums");
    track.instrument =
        crate::InstrumentSpec::Native(crate::NativeSpec::new(crate::InstrumentKind::AcousticDrums));
    // No map: Tympanum's own controller, its own scale — nothing to convert live.
    assert_eq!(live_hat(&track, None), None);
    let mut feel = DrumFeel::new(track.id);
    feel.hat = Some(HatCc {
        cc: 4,
        closed: 90,
        open: 0,
    });
    // A TD pedal: 90 is closed, stored as openness 0; sent to Tympanum at 0.
    assert_eq!(
        hat_in(&track, Some(&feel), LaneKind::Cc(4), 90.0 / 127.0),
        (LaneKind::Cc(4), 0.0)
    );
    let (input, output) = live_hat(&track, Some(&feel)).unwrap();
    assert_eq!((input.closed, output), (90, HatCc::PLAIN));
    // The kit's own output stays Tympanum's: the feel's map is not sent to it.
    assert_eq!(hat_map(&track, Some(&feel)), None);
}

/// A one-track project at 120 BPM: `notes` (start, key, technique) of a sixteenth each.
fn kit_song(
    inst: crate::instrument::InstrumentSpec,
    notes: &[(Ticks, u8, Option<crate::play_profile::NoteTech>)],
) -> crate::model::Project {
    let mut p = crate::model::Project::new("kit");
    p.tempo_bpm = 120.0;
    let mut t = p.make_track("Drums");
    t.instrument = inst;
    let mut c = p.make_clip("Groove", Ticks::ZERO, Ticks::beats(4));
    for &(at, key, tq) in notes {
        let mut n = p.make_note(at, Ticks(crate::time::PPQ / 4), key, 100);
        n.tech = tq;
        c.notes.push(n);
    }
    t.clips.push(c);
    p.tracks.push(t);
    p
}

fn tympanum() -> crate::instrument::InstrumentSpec {
    let mut s = crate::inst::NativeSpec::new(crate::InstrumentKind::AcousticDrums);
    s.set_text(crate::inst::tympanum::KIT_KEY, Some("model:studio".into()))
        .unwrap();
    crate::instrument::InstrumentSpec::Native(s)
}

#[test]
fn a_stroke_written_at_a_start_that_sounds_before_it_is_taken_up_there() {
    use crate::play_profile::{tech, NoteTech};
    let beat = Ticks::beats(1);
    // Tympanum's flam: one event, its figure, 23 ms before the note it carries.
    let p = kit_song(tympanum(), &[(beat, 38, Some(NoteTech::of(tech::FLAM)))]);
    let s = crate::snapshot::Snapshot::compile(&p, 1);
    let t = &s.tracks[0];
    let on = t.events.iter().position(|e| e.is_on()).unwrap();
    assert!(t.events[on].tick < beat, "the figure starts early");
    assert_eq!(t.pulled, [(on as u32, beat)], "written on the note");
    assert_eq!(
        t.first_event_at_or_after(beat),
        on + 1,
        "the old lookup missed it"
    );
    assert_eq!(
        t.first_event_due_from(beat),
        on,
        "a start on the note takes it up"
    );
    assert_eq!(
        t.first_event_due_from(beat + Ticks(1)),
        on + 1,
        "after it: not again"
    );
    assert_eq!(t.first_event_due_from(Ticks::ZERO), 0);
    // Cantus's own flam on a plain kit: the grace is written before the stroke, so a start
    // on the stroke plays the stroke alone — and no list is kept (nothing sounds early).
    let sampler = crate::instrument::InstrumentSpec::Native(crate::inst::NativeSpec::new(
        crate::InstrumentKind::Sampler,
    ));
    let p = kit_song(
        sampler.clone(),
        &[(beat, 38, Some(NoteTech::of(tech::FLAM)))],
    );
    let s = crate::snapshot::Snapshot::compile(&p, 1);
    let t = &s.tracks[0];
    assert!(t.pulled.is_empty());
    let from = t.first_event_due_from(beat);
    assert_eq!(t.events[from].tick, beat, "the stroke, not its grace");
    // A grace that would fall before the song's start is not played; its stroke is.
    let p = kit_song(
        sampler.clone(),
        &[(Ticks::ZERO, 38, Some(NoteTech::of(tech::DRAG)))],
    );
    let s = crate::snapshot::Snapshot::compile(&p, 1);
    let ons: Vec<_> = s.tracks[0].events.iter().filter(|e| e.is_on()).collect();
    assert_eq!(ons.len(), 1, "{ons:?}");
    assert_eq!(ons[0].tick, Ticks::ZERO);
    // A humanised kick on tick 0 never goes before it, at any seed; one pulled early
    // elsewhere is taken up by a start where it was written, a grace before it is not.
    for seed in 0..64 {
        let mut p = kit_song(
            sampler.clone(),
            &[
                (Ticks::ZERO, 36, None),
                (beat, 38, Some(NoteTech::of(tech::FLAM))),
            ],
        );
        let mut kick = RowFeel::new(36);
        kick.timing_ms = MAX_TIMING_MS;
        kick.seed = seed;
        let mut snare = RowFeel::new(38);
        snare.timing_ms = MAX_TIMING_MS;
        snare.seed = seed;
        let feel = DrumFeel::new(p.tracks[0].id).with_row(kick).with_row(snare);
        p.drum_feel.push(feel);
        let s = crate::snapshot::Snapshot::compile(&p, 1);
        let t = &s.tracks[0];
        assert!(
            t.events.iter().all(|e| e.tick >= Ticks::ZERO),
            "seed {seed}"
        );
        let from = t.first_event_due_from(beat);
        let at = |v: u8| {
            t.events
                .iter()
                .position(|e| e.is_on() && e.pitch == 38 && e.velocity == v)
                .unwrap()
        };
        let (main, grace) = (at(100), at(45));
        assert!(main >= from, "seed {seed}: the stroke plays from its beat");
        assert_eq!(
            grace >= from,
            t.events[grace].tick >= beat,
            "seed {seed}: its grace only when it falls after the start"
        );
    }
}

// ---- M and S (r48:kits, ADR 0189) ----------------------------------------------------------

/// A kit track of one clip: a kick, a snare and a hat a beat. `inst`: what plays it.
fn rows_song(inst: crate::InstrumentSpec) -> (Project, TrackId) {
    let mut p = Project::new("Kit");
    let mut t = p.make_track("Kit");
    t.instrument = inst;
    let mut c = p.make_clip("A", Ticks::ZERO, Ticks::beats(4));
    for (b, k) in [(0, 36), (1, 38), (2, 42)] {
        c.notes
            .push(p.make_note(Ticks::beats(b), Ticks(240), k, 100));
    }
    t.clips.push(c);
    let id = t.id;
    p.tracks.push(t);
    (p, id)
}

/// An Exemplar that plays as a kit.
fn sampled() -> crate::InstrumentSpec {
    let mut s = crate::inst::NativeSpec::new(crate::InstrumentKind::Sampler);
    s.params.insert("kit".into(), 1.0);
    crate::InstrumentSpec::Native(s)
}

fn pulsus() -> crate::InstrumentSpec {
    crate::InstrumentSpec::Pulsus(crate::pads::PulsusParams::studio())
}

/// The keys played, in order.
fn played(p: &Project) -> Vec<u8> {
    let s = crate::Snapshot::compile(p, 1);
    s.tracks[0]
        .events
        .iter()
        .filter(|e| e.is_on())
        .map(|e| e.pitch)
        .collect()
}

#[test]
fn a_muted_row_is_kept_though_it_moves_nothing_and_is_silent() {
    let mut row = RowFeel::new(38);
    row.mute = true;
    assert!(row.is_still() && !row.is_default());
    let f = DrumFeel::new(TrackId(1)).with_row(row);
    assert_eq!(f.rows.len(), 1);
    assert!(f.is_valid());
    assert_eq!(f.silent_keys(), 1 << 38);
    // Its swing reset, its M stays; its M off, it goes.
    let swung = RowFeel { swing: 60, ..row };
    assert_eq!(swung.stilled(), row);
    assert!(f.with_row(RowFeel::new(38)).is_empty());
    // A row with neither writes neither: a feel of before round 48 is the same text.
    let mut old = RowFeel::new(42);
    old.swing = 58;
    let text = serde_json::to_string(&old).unwrap();
    assert_eq!(text, r#"{"key":42,"swing":58}"#);
    assert_eq!(serde_json::from_str::<RowFeel>(&text).unwrap(), old);
}

#[test]
fn m_and_s_decide_what_is_heard_on_every_kind_of_kit() {
    for inst in [tympanum(), pulsus(), sampled()] {
        let (p, t) = rows_song(inst);
        assert_eq!(played(&p), [36, 38, 42]);
        let mut bus = crate::CommandBus::new(p.clone());
        let press = |bus: &mut crate::CommandBus, c: Option<crate::Command>| {
            bus.execute(c.expect("it changes something"), crate::Origin::User)
                .unwrap();
        };
        let c = mute_row(bus.project(), t, &[38], true);
        press(&mut bus, c);
        assert_eq!(played(bus.project()), [36, 42]);
        assert!(row_state(bus.project(), t, &[38]).muted);
        assert_eq!(
            bus.project().tracks[0].clips,
            p.tracks[0].clips,
            "no note touched"
        );
        // A solo: the hat alone; a muted row soloed stays muted, as a track.
        let c = solo_row(bus.project(), t, &[42], true);
        press(&mut bus, c);
        assert_eq!(played(bus.project()), [42]);
        assert!(row_state(bus.project(), t, &[36]).silent);
        let c = solo_row(bus.project(), t, &[38], true);
        press(&mut bus, c);
        assert_eq!(played(bus.project()), [42]);
        // Back out: what was muted is muted still, what was not sounds.
        for k in [42, 38] {
            let c = solo_row(bus.project(), t, &[k], false);
            press(&mut bus, c);
        }
        assert_eq!(played(bus.project()), [36, 42]);
        let c = mute_row(bus.project(), t, &[38], false);
        press(&mut bus, c);
        assert!(bus.project().drum_feel.is_empty());
        assert_eq!(played(bus.project()), [36, 38, 42]);
        assert!(mute_row(bus.project(), t, &[38], false).is_none());
        // One undo step each.
        for _ in 0..6 {
            bus.undo().unwrap();
        }
        assert_eq!(bus.project().tracks, p.tracks);
        assert!(bus.project().drum_feel.is_empty());
    }
}

/// A silent row's notes are silent whatever each step asks for: its repeats, its chance and
/// what is drawn over it (ADR 0188 beside ADR 0189).
#[test]
fn a_silent_rows_repeats_and_curves_are_silent_too() {
    let (mut p, t) = rows_song(tympanum());
    let n = &mut p.tracks[0].clips[0].notes[1];
    n.step = crate::note_step::NoteStep {
        repeat: 4,
        ..crate::note_step::NoteStep::PLAIN
    }
    .stored();
    let expr = crate::model::note_expr::NoteExpr {
        bend: vec![crate::model::note_expr::ExprPoint(0, 100)],
        ..Default::default()
    };
    n.expr = expr.boxed();
    assert_eq!(played(&p), [36, 38, 38, 38, 38, 42]);
    let mut bus = crate::CommandBus::new(p);
    let c = mute_row(bus.project(), t, &[38], true).unwrap();
    bus.execute(c, crate::Origin::User).unwrap();
    assert_eq!(played(bus.project()), [36, 42]);
    let s = crate::Snapshot::compile(bus.project(), 1);
    assert!(s.tracks[0].expr.is_empty(), "nothing bent");
}

/// On Pulsus the row's M is the pad's own mute: the rack's lamp, the kit's face and the
/// grid's M are one state, whichever set it.
#[test]
fn a_pulsus_pads_mute_is_its_rows() {
    let (p, t) = rows_song(pulsus());
    let mut bus = crate::CommandBus::new(p);
    let c = mute_row(bus.project(), t, &[38], true).unwrap();
    bus.execute(c, crate::Origin::User).unwrap();
    let kit = |p: &Project| p.tracks[0].instrument.pulsus().unwrap().clone();
    let k = kit(bus.project());
    assert!(k.pads[k.index_of_pitch(38).unwrap()].muted);
    assert!(bus.project().drum_feel.is_empty());
    // And one an assistant muted in the feel comes back whole with the key.
    let mut row = RowFeel::new(38);
    row.mute = true;
    let feel = Some(Box::new(DrumFeel::new(t).with_row(row)));
    bus.execute(
        crate::Command::SetDrumFeel { track: t, feel },
        crate::Origin::Ai,
    )
    .unwrap();
    let c = mute_row(bus.project(), t, &[38], false).unwrap();
    bus.execute(c, crate::Origin::User).unwrap();
    assert_eq!(row_state(bus.project(), t, &[38]), RowState::default());
    assert_eq!(played(bus.project()), [36, 38, 42]);
}

#[test]
fn a_lamps_click_makes_a_row_heard_or_silent() {
    for inst in [tympanum(), pulsus(), sampled()] {
        let (p, t) = rows_song(inst);
        let mut bus = crate::CommandBus::new(p);
        let click = |bus: &mut crate::CommandBus, k: u8| {
            let c = toggle_heard(bus.project(), t, &[k]).unwrap();
            bus.execute(c, crate::Origin::User).unwrap();
        };
        click(&mut bus, 38);
        assert_eq!(played(bus.project()), [36, 42]);
        let c = solo_row(bus.project(), t, &[36], true).unwrap();
        bus.execute(c, crate::Origin::User).unwrap();
        assert_eq!(played(bus.project()), [36]);
        // Muted and out of the solo: one click and it is heard.
        click(&mut bus, 38);
        assert_eq!(played(bus.project()), [36, 38]);
        click(&mut bus, 42);
        assert_eq!(played(bus.project()), [36, 38, 42]);
        click(&mut bus, 36);
        assert_eq!(played(bus.project()), [38, 42]);
    }
}

/// A song's feel outlives its kit swapped for another instrument: what it silenced does not.
#[test]
fn a_kits_mutes_do_not_silence_a_piano() {
    let (mut p, t) = rows_song(tympanum());
    let c = solo_row(&p, t, &[36], true).unwrap();
    let mut bus = crate::CommandBus::new(p.clone());
    bus.execute(c, crate::Origin::User).unwrap();
    p = bus.project().clone();
    assert_eq!(played(&p), [36]);
    p.tracks[0].instrument = crate::InstrumentSpec::default();
    assert_eq!(played(&p), [36, 38, 42]);
    // Named by the user, a hosted or plain instrument is a kit again.
    p.tracks[0].score.drum_names = vec![crate::notation::DrumName {
        key: 36,
        name: "Kick".into(),
    }];
    assert_eq!(played(&p), [36]);
}

/// r48:motor — what a kit keeps silent is asked in one place: a Pulsus pad muted on its own
/// face is in it with the rows' M and S (the roll, the rack, the writers read it there).
#[test]
fn a_pad_muted_on_its_face_is_one_of_the_silent_keys() {
    let (p, t) = rows_song(pulsus());
    let mut bus = crate::CommandBus::new(p);
    let of = |p: &Project| silent_keys(p.track(t).unwrap(), feel_of(p, t));
    assert_eq!(of(bus.project()), 0);
    let c = mute_row(bus.project(), t, &[38], true).unwrap();
    bus.execute(c, crate::Origin::User).unwrap();
    assert!(feel_of(bus.project(), t).is_none(), "the pad's own");
    assert_eq!(of(bus.project()), 1 << 38);
    assert_eq!(played(bus.project()), [36, 42]);
    let c = solo_row(bus.project(), t, &[42], true).unwrap();
    bus.execute(c, crate::Origin::User).unwrap();
    assert_eq!(of(bus.project()), !(1 << 42));
}
