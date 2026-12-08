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
