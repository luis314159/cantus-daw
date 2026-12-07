//! r46:input-well — the strip's input: what a pick does, and the grouped menu (ADR 0176).

use super::*;
use cantus_core::{InstrumentSpec, Project};

/// A project with a synth on strip 1, an audio track on strip 2 taking In 1, and the rest
/// of the desk free; the app's demo device has eight inputs.
fn app() -> (CantusApp, StripId, StripId, StripId) {
    let mut p = Project::new("Band");
    let mut synth = p.make_track("Synth");
    synth.instrument = InstrumentSpec::default();
    let s1 = synth.strip.unwrap();
    p.tracks.push(synth);
    let mut voice = p.make_track("Voice");
    voice.input = Some(TrackInput::mono(0));
    let s2 = voice.strip.unwrap();
    p.tracks.push(voice);
    let s3 = p.first_free_strip().unwrap();
    let mut app = CantusApp::from_parts(Some(p), cantus_engine::EngineHandle::dummy(), false);
    app.rec.demo_inputs = Some(vec![0.0; 8]);
    (app, s1, s2, s3)
}

#[test]
fn a_strip_is_read_by_what_plays_into_it() {
    let (app, s1, s2, s3) = app();
    let p = app.project();
    assert_eq!(of(p, s1).kind, Kind::Instrument);
    assert_eq!(of(p, s2).kind, Kind::Audio);
    assert_eq!(of(p, s2).input, Some(TrackInput::mono(0)));
    assert_eq!(of(p, s3).kind, Kind::Empty);
    assert_eq!(of(p, StripId::MASTER).kind, Kind::Never);
}

#[test]
fn the_menu_lists_pairs_then_channels_then_none_and_routing() {
    let (app, _, s2, s3) = app();
    let rows = rows(&app, s3, 8, "Fake 8");
    let bands: Vec<&str> = rows
        .iter()
        .filter_map(|r| match r {
            Row::Band(b) => Some(b.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(bands.len(), 2);
    assert!(bands[0].starts_with("Fake 8") && bands[1].starts_with("Fake 8"));
    let picks: Vec<&Choice> = rows
        .iter()
        .filter_map(|r| match r {
            Row::Pick { choice, .. } => Some(choice),
            _ => None,
        })
        .collect();
    // Four pairs, eight channels, (none), Channels & routing.
    assert_eq!(picks.len(), 4 + 8 + 2);
    assert_eq!(*picks[0], Choice::Input(TrackInput::stereo(0)));
    assert_eq!(*picks[4], Choice::Input(TrackInput::mono(0)));
    assert_eq!(*picks[12], Choice::None);
    assert_eq!(*picks[13], Choice::Routing);
    // In 1 is the voice's: taken on strip 3's menu, named; In 1-2 overlaps it.
    let taken: Vec<bool> = rows
        .iter()
        .filter_map(|r| match r {
            Row::Pick { taken, .. } => Some(taken.is_some()),
            _ => None,
        })
        .collect();
    assert!(taken[0] && taken[4] && !taken[5]);
    // On the voice's own strip it is the current one, not taken.
    let own = rows_of(&app, s2);
    assert!(own.iter().any(|r| matches!(r,
        Row::Pick { choice: Choice::Input(i), current: true, taken: None, .. } if *i == TrackInput::mono(0))));
}

fn rows_of(app: &CantusApp, s: StripId) -> Vec<Row> {
    rows(app, s, 8, "Fake 8")
}

#[test]
fn no_device_says_so_and_still_offers_routing() {
    let (app, _, _, s3) = app();
    let rows = rows(&app, s3, 0, "x");
    assert_eq!(rows[0], Row::NoDevice);
    assert!(rows.iter().any(|r| matches!(
        r,
        Row::Pick {
            choice: Choice::Routing,
            ..
        }
    )));
}

#[test]
fn an_input_on_an_empty_strip_makes_an_armed_audio_track_in_one_step() {
    let (mut app, _, _, s3) = app();
    let before = app.project().clone();
    let n = app.project().tracks.len();
    apply(&mut app, s3, &Choice::Input(TrackInput::stereo(2)));
    let p = app.project();
    assert_eq!(p.tracks.len(), n + 1);
    let t = p
        .tracks
        .iter()
        .find(|t| t.strip == Some(s3))
        .expect("on the strip");
    assert_eq!(
        t.input.as_ref().map(|i| (i.first, i.stereo)),
        Some((2, true))
    );
    assert_eq!(t.input.as_ref().unwrap().monitor, MonitorMode::Auto);
    assert!(t.armed);
    assert_eq!(t.name, "In 3-4");
    assert_eq!(of(p, s3).kind, Kind::Audio);
    app.undo();
    assert_eq!(
        same_ids(app.project(), &before),
        before,
        "one undo step, exact"
    );
}

/// `p` with `before`'s id counter: ids handed out are never taken back (the bus's rule).
fn same_ids(p: &Project, before: &Project) -> Project {
    let mut p = p.clone();
    p.next_id = before.next_id;
    p
}

#[test]
fn an_input_on_an_instrument_strip_adds_an_audio_track_beside_it() {
    let (mut app, s1, _, _) = app();
    let synth = app.project().tracks[0].clone();
    apply(&mut app, s1, &Choice::Input(TrackInput::mono(4)));
    let p = app.project();
    assert_eq!(p.tracks_on_strip(s1).count(), 2);
    assert_eq!(
        p.track(synth.id),
        Some(&synth),
        "the instrument's track is untouched"
    );
    assert_eq!(of(p, s1).input, Some(TrackInput::mono(4)));
}

#[test]
fn an_input_on_an_audio_strip_keeps_its_monitor_and_trim() {
    let (mut app, _, s2, _) = app();
    let id = app.project().tracks[1].id;
    let mut i = TrackInput::mono(0);
    i.monitor = MonitorMode::On;
    i.trim_db = 3.0;
    app.exec(Command::SetTrackInput { id, input: Some(i) });
    apply(&mut app, s2, &Choice::Input(TrackInput::stereo(4)));
    let got = app.project().track(id).unwrap().input.clone().unwrap();
    assert_eq!(
        (got.first, got.stereo, got.monitor, got.trim_db),
        (4, true, MonitorMode::On, 3.0)
    );
    apply(&mut app, s2, &Choice::None);
    assert_eq!(app.project().track(id).unwrap().input, None);
    // ADR 0025's rule: a track with no input and no audio is no audio track, so the strip
    // reads as its instrument's again (ADR 0176 §3).
    assert_eq!(of(app.project(), s2).kind, Kind::Instrument);
}

#[test]
fn the_pickup_flips_the_recording_tracks_tap() {
    let (mut app, s1, s2, _) = app();
    assert!(
        pickup_command(app.project(), s1).is_none(),
        "no input, no pickup"
    );
    let cmd = pickup_command(app.project(), s2).unwrap();
    app.exec(cmd);
    assert_eq!(of(app.project(), s2).tap, RecordTap::AfterFx);
    app.exec(pickup_command(app.project(), s2).unwrap());
    assert_eq!(of(app.project(), s2).tap, RecordTap::BeforeFx);
}

#[test]
fn add_inputs_makes_a_strip_and_an_armed_track_each_in_one_step() {
    let (mut app, _, _, s3) = app();
    let before = app.project().clone();
    let free = before
        .strips
        .iter()
        .filter(|s| s.on_desk() && before.strip_is_free(s))
        .count();
    // More inputs than free strips: the rest get new strips.
    let picks: Vec<TrackInput> = (0..free as u16 + 2)
        .map(|i| TrackInput::mono(i % 8))
        .collect();
    let cmd = add_inputs_command(&mut app, &picks).unwrap();
    app.exec(cmd);
    let p = app.project();
    assert_eq!(p.tracks.len(), before.tracks.len() + picks.len());
    assert_eq!(p.strips.len(), before.strips.len() + 2);
    let added: Vec<&cantus_core::Track> = p.tracks[before.tracks.len()..].iter().collect();
    assert_eq!(added[0].strip, Some(s3), "the first free strip first");
    let mut strips: Vec<StripId> = added.iter().filter_map(|t| t.strip).collect();
    strips.dedup();
    assert_eq!(strips.len(), picks.len(), "a strip each");
    assert!(added.iter().all(|t| t.armed && t.input.is_some()));
    assert_eq!(app.bus.undo_label_key(), Some("cmd.add_inputs"));
    app.undo();
    assert_eq!(
        same_ids(app.project(), &before),
        before,
        "one undo step, exact"
    );
}

#[test]
fn the_ticks_come_back_pairs_first_and_are_cleared() {
    let _ = take_ticks();
    toggle_tick(&TrackInput::mono(3));
    toggle_tick(&TrackInput::stereo(0));
    toggle_tick(&TrackInput::mono(1));
    toggle_tick(&TrackInput::mono(3));
    assert_eq!(ticks(), 2);
    assert_eq!(
        take_ticks(),
        vec![TrackInput::stereo(0), TrackInput::mono(1)]
    );
    assert_eq!(ticks(), 0);
}
