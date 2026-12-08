//! r47:drummer (ADR 0183) — a kit's hi-hat pedal played into a take is stored as the
//! openness lane through the track's map, a new take and an overdub alike, and played back
//! on the kit's own scale; a track with no map keeps what was played.

use cantus_core::audio::TakeMode;
use cantus_core::drumfeel::{DrumFeel, HatCc};
use cantus_core::{
    Command, CommandBus, InstrumentKind, InstrumentSpec, LaneKind, NativeSpec, Origin, Project,
    Snapshot, Ticks, TrackId,
};
use cantus_ui::record_pass::{self, PassPlan};
use cantus_ui::recording::{RecordedControl, RecordedNote};

/// A Roland module's pedal on CC 2: 90 closed, 0 open.
const ROLAND: HatCc = HatCc {
    cc: 2,
    closed: 90,
    open: 0,
};

fn kit(map: Option<HatCc>) -> (Project, TrackId) {
    let mut p = Project {
        tempo_bpm: 120.0,
        ..Default::default()
    };
    let mut t = p.make_track("Kit");
    t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Sampler));
    t.armed = true;
    let id = t.id;
    p.tracks.push(t);
    if let Some(map) = map {
        let mut feel = DrumFeel::new(id);
        feel.hat = Some(map);
        Command::SetDrumFeel {
            track: id,
            feel: Some(Box::new(feel)),
        }
        .apply(&mut p)
        .unwrap();
    }
    (p, id)
}

fn record(p: Project, t: TrackId, mode: TakeMode) -> Project {
    let mut plan = PassPlan::new(Ticks::ZERO);
    plan.midi_tracks = vec![t];
    plan.mode = mode;
    let pedal = |tick: i64, raw: u8| RecordedControl {
        tick: Ticks(tick),
        kind: LaneKind::Cc(2),
        value: f32::from(raw) / 127.0,
        pass: 0,
    };
    // Closed at the start, opened on the second eighth, closed again on the beat.
    plan.controls = vec![pedal(0, 90), pedal(480, 0), pedal(960, 90)];
    let hat = |start: i64, pitch: u8| RecordedNote {
        start: Ticks(start),
        length: Ticks(120),
        pitch,
        velocity: 90,
        pass: 0,
        release: 0,
        tech: None,
        expr: None,
    };
    let notes = [hat(0, 42), hat(480, 46), hat(960, 42)];
    let mut bus = CommandBus::new(p);
    let mut next = bus.project().next_id;
    let commands = {
        let mut ids = || {
            let id = next;
            next += 1;
            id
        };
        record_pass::build(bus.project(), &plan, &[], &notes, 0, &mut ids).expect("build")
    };
    bus.reserve_ids(next);
    bus.execute(
        Command::Batch {
            label_key: "cmd.record_take".into(),
            commands,
        },
        Origin::User,
    )
    .unwrap();
    bus.project().clone()
}

/// (tick, value) of the lane `kind` of the track's first clip.
fn lane(p: &Project, t: TrackId, kind: LaneKind) -> Vec<(i64, f32)> {
    let c = &p.track(t).unwrap().clips[0];
    c.lanes
        .iter()
        .filter(|l| l.kind == kind)
        .flat_map(|l| l.points.iter().map(|q| (q.tick.0, q.value)))
        .collect()
}

#[test]
fn a_pedal_played_on_a_mapped_kit_is_stored_as_openness_and_sent_back_as_played() {
    let (p, t) = kit(Some(ROLAND));
    let p = record(p, t, TakeMode::Stack);
    assert!(lane(&p, t, LaneKind::Cc(2)).is_empty(), "no CC 2 lane");
    let open = lane(&p, t, LaneKind::Cc(4));
    let at = |tick: i64| {
        open.iter()
            .filter(|q| q.0 <= tick)
            .last()
            .map(|q| q.1)
            .unwrap()
    };
    assert_eq!((at(0), at(480), at(960)), (0.0, 1.0, 0.0), "{open:?}");
    // Played back: CC 2 on the module's scale, as the pedal sent it.
    let s = Snapshot::compile(&p, 1);
    let sent: Vec<(i64, f32)> = s.tracks[0]
        .controls
        .iter()
        .filter(|c| c.kind == LaneKind::Cc(2))
        .map(|c| (c.tick.0, c.value))
        .collect();
    let back = |tick: i64| sent.iter().filter(|c| c.0 <= tick).last().unwrap().1;
    assert!((back(0) - 90.0 / 127.0).abs() < 1e-6);
    assert!(back(480).abs() < 1e-6);
    assert!((back(960) - 90.0 / 127.0).abs() < 1e-6);
    assert!(s.tracks[0]
        .controls
        .iter()
        .all(|c| c.kind != LaneKind::Cc(4)));
}

#[test]
fn an_overdub_on_a_mapped_kit_stores_the_pedal_once_through_the_map() {
    let (mut p, t) = kit(Some(ROLAND));
    let clip = p.make_clip("Groove", Ticks::ZERO, Ticks::beats(4));
    p.track_mut(t).unwrap().clips.push(clip);
    let p = record(p, t, TakeMode::Overdub);
    assert_eq!(p.track(t).unwrap().clips.len(), 1, "into the groove");
    let open = lane(&p, t, LaneKind::Cc(4));
    let at = |tick: i64| open.iter().filter(|q| q.0 <= tick).last().unwrap().1;
    assert_eq!((at(0), at(480), at(960)), (0.0, 1.0, 0.0), "{open:?}");
}

#[test]
fn a_kit_with_no_map_keeps_the_controller_it_was_played() {
    let (p, t) = kit(None);
    let p = record(p, t, TakeMode::Stack);
    assert!(lane(&p, t, LaneKind::Cc(4)).is_empty());
    let cc2 = lane(&p, t, LaneKind::Cc(2));
    assert!(cc2.iter().any(|q| q.0 == 480 && q.1 == 0.0), "{cc2:?}");
}
