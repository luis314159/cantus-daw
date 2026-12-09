//! r47:drummer (ADR 0183) — the drummer's tools through the engine: a row's feel at its
//! defaults is a null to the bit; a flam through Tympanum plays its own figure with the main
//! stroke on the note, and through a hosted kit (an `InstrumentUnit` standing in for the
//! plug-in's adapter, the path a hosted kit takes) Cantus's grace notes 30 ms before it; a
//! humanised row renders the same twice, offline as in real time; a row's swing moves only
//! that row; note repeat at 1/16 on 120 BPM lands to the sample; the openness lane reaches
//! the hosted kit as its map's CC 4. A real plug-in is the checklist's (Ronda 47).

use cantus_core::clip_lanes::{ClipLane, LaneKind};
use cantus_core::drumfeel::{DrumFeel, HatCc, RepeatVelocity, RowFeel, SwingGrid};
use cantus_core::inst::tympanum::KIT_KEY;
use cantus_core::play_profile::{tech, NoteTech};
use cantus_core::*;
use cantus_dsp::nulltest::assert_null;
use cantus_engine::inst::{self as einst, Controller, InstrumentUnit, NoteOn};
use cantus_engine::*;
use std::sync::{Arc, Mutex};

const SR: f64 = 48_000.0;

fn tympanum() -> InstrumentSpec {
    let mut s = NativeSpec::new(InstrumentKind::AcousticDrums);
    s.set_text(KIT_KEY, Some("model:studio".into())).unwrap();
    InstrumentSpec::Native(s)
}

/// A kit track at 120 BPM: a snare (38) on beat 1 with `snare`'s techniques, hats in
/// eighths (42) over two beats, a kick on beat 0.
fn groove(inst: InstrumentSpec, snare: Option<NoteTech>) -> Project {
    let mut p = Project::new("kit");
    p.tempo_bpm = 120.0;
    let mut t = p.make_track("Drums");
    t.instrument = inst;
    let mut c = p.make_clip("Groove", Ticks::ZERO, Ticks::beats(4));
    c.notes
        .push(p.make_note(Ticks::ZERO, Ticks(PPQ / 4), 36, 110));
    let mut n = p.make_note(Ticks::beats(1), Ticks(PPQ / 4), 38, 110);
    n.tech = snare;
    c.notes.push(n);
    for k in 0..4 {
        c.notes
            .push(p.make_note(Ticks(k * PPQ / 2), Ticks(PPQ / 8), 42, 80));
    }
    t.clips.push(c);
    p.tracks.push(t);
    p
}

fn opts(block: usize) -> RenderOptions {
    RenderOptions {
        end: Some(Ticks::beats(3)),
        tail_seconds: 0.3,
        block_frames: block,
        ..Default::default()
    }
}

fn offline(p: &Project, block: usize) -> Vec<f32> {
    render(Arc::new(Snapshot::compile(p, 1)), &opts(block))
        .unwrap()
        .samples
}

/// The first frame from `from` where either channel passes `level`.
fn onset(x: &[f32], from: usize, level: f32) -> Option<usize> {
    (from..x.len() / 2).find(|&i| x[2 * i].abs().max(x[2 * i + 1].abs()) > level)
}

fn peak(x: &[f32]) -> f32 {
    x.iter().fold(0.0f32, |m, v| m.max(v.abs()))
}

fn ms(frames: f64) -> f64 {
    frames / SR * 1000.0
}

fn set_feel(p: &mut Project, feel: DrumFeel) {
    let track = p.tracks[0].id;
    Command::SetDrumFeel {
        track,
        feel: Some(Box::new(feel)),
    }
    .apply(p)
    .unwrap();
}

#[test]
fn a_feel_at_its_defaults_and_a_row_with_no_notes_touch_no_sample() {
    let plain = groove(tympanum(), None);
    let base = offline(&plain, 256);
    assert!(peak(&base) > 0.01, "the groove sounds");
    // The plain map, and the crash's row swung (no crash is played).
    let mut p = plain.clone();
    let mut crash = RowFeel::new(49);
    crash.swing = 66;
    crash.timing_ms = 20;
    let mut feel = DrumFeel::new(p.tracks[0].id).with_row(crash);
    feel.hat = Some(HatCc::PLAIN);
    set_feel(&mut p, feel);
    assert_null(
        &base,
        &offline(&p, 256),
        0.0,
        "a feel that moves nothing played",
    );
    // A row's settings put back to straight: no row is kept.
    let f = DrumFeel::new(p.tracks[0].id).with_row(RowFeel::new(42));
    assert!(f.rows.is_empty());
}

#[test]
fn a_flam_through_tympanum_plays_its_figure_with_the_stroke_on_the_note() {
    let plain = offline(&groove(tympanum(), None), 256);
    let flam = offline(&groove(tympanum(), Some(NoteTech::of(tech::FLAM))), 256);
    // The snare is the only change: the first sample where the two differ is the grace.
    let beat = (SR / 2.0) as usize;
    let first_diff = (0..plain.len().min(flam.len()) / 2)
        .find(|&i| (plain[2 * i] - flam[2 * i]).abs() > 1e-4)
        .expect("the flam is heard");
    // The plain snare's own onset, against the same render without it.
    let no_snare = {
        let mut p = groove(tympanum(), None);
        p.tracks[0].clips[0].notes.retain(|n| n.pitch != 38);
        offline(&p, 256)
    };
    let snare_on = (0..plain.len() / 2)
        .find(|&i| (plain[2 * i] - no_snare[2 * i]).abs() > 1e-4)
        .expect("the snare is heard");
    let lead = ms(snare_on as f64 - first_diff as f64);
    // Tympanum's flam: its grace 18–28 ms before the stroke it lands on the note.
    assert!(
        (17.0..=29.5).contains(&lead),
        "the grace leads the written stroke by {lead:.1} ms"
    );
    assert!(
        snare_on >= beat,
        "the plain snare is on its beat or after (the mics' distance)"
    );
    // The main stroke: where the flam's snare first reaches half the plain snare's peak
    // (its first 50 ms), within a few ms of where the plain one does.
    let p_plain = peak(&plain[2 * snare_on..2 * (snare_on + 2400)]);
    let plain_half = onset(&plain, snare_on, 0.5 * p_plain).unwrap();
    let flam_half = onset(&flam, first_diff, 0.5 * p_plain).unwrap();
    let off = ms(flam_half as f64 - plain_half as f64).abs();
    assert!(off < 6.0, "the main stroke {off:.1} ms from the note");
    assert_null(
        &flam,
        &offline(&groove(tympanum(), Some(NoteTech::of(tech::FLAM))), 37),
        0.0,
        "block-size independent",
    );
}

/// What a hosted kit's unit was sent, sample by sample.
#[derive(Debug, Default)]
struct Log {
    /// (sample, key, velocity 1…127)
    ons: Vec<(u64, u8, u8)>,
    /// (sample, controller, value)
    controls: Vec<(u64, Controller, f32)>,
}

#[derive(Debug)]
struct Kit {
    log: Arc<Mutex<Log>>,
    at: u64,
}

impl InstrumentUnit for Kit {
    fn configure(&mut self, _spec: &NativeSpec, _assets: &einst::Assets) {}
    fn note_on(&mut self, n: NoteOn) {
        self.log
            .lock()
            .unwrap()
            .ons
            .push((self.at, n.key, n.velocity_u8()));
    }
    fn note_off(&mut self, _key: u8, _id: u64, _velocity: f32) {}
    fn controller(&mut self, c: Controller, value: f32) {
        self.log.lock().unwrap().controls.push((self.at, c, value));
    }
    fn all_notes_off(&mut self) {}
    fn reset(&mut self) {}
    fn process(&mut self, l: &mut [f32], _r: &mut [f32]) -> bool {
        self.at += l.len() as u64;
        false
    }
    fn active_voices(&self) -> usize {
        0
    }
    fn telemetry(&self) -> einst::Telemetry {
        [0.0; einst::TELEMETRY_LEN]
    }
}

/// `p` played by a stand-in for a hosted kit, in blocks of `block`, for three beats.
fn hosted(p: &Project, block: usize) -> Log {
    hosted_for(p, block, 3 * 24_000)
}

/// `p` played by a stand-in for a hosted kit, in blocks of `block`, for `total` samples.
fn hosted_for(p: &Project, block: usize, total: usize) -> Log {
    let log = Arc::new(Mutex::new(Log::default()));
    let (mut tx, rx_engine) = rtrb::RingBuffer::<EngineMessage>::new(64);
    let (tx_engine, mut rx) = rtrb::RingBuffer::<EngineEvent>::new(4096);
    let mut proc = Processor::without_midi(SR, rx_engine, tx_engine);
    let mut s = Snapshot::compile(p, 1);
    s.metronome = false;
    tx.push(EngineMessage::AddInstrument(Box::new(NativeUnit {
        track: p.tracks[0].id,
        kind: UnitKind::Native(InstrumentKind::Sampler),
        serial: 1,
        unit: Box::new(Kit {
            log: log.clone(),
            at: 0,
        }),
        automation: Default::default(),
    })))
    .unwrap();
    tx.push(EngineMessage::SetSnapshot(Arc::new(s))).unwrap();
    tx.push(EngineMessage::Seek(Ticks::ZERO)).unwrap();
    tx.push(EngineMessage::Play).unwrap();
    let mut done = 0;
    while done < total {
        let n = block.min(total - done);
        let mut buf = vec![0f32; n * 2];
        proc.process(&mut buf, 2);
        done += n;
        while rx.pop().is_ok() {}
    }
    let out = std::mem::take(&mut *log.lock().unwrap());
    out
}

fn sampler() -> InstrumentSpec {
    InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Sampler))
}

#[test]
fn a_flam_drag_and_roll_reach_a_hosted_kit_as_cantus_strokes_on_their_samples() {
    let beat = 24_000u64;
    let snares = |t: Option<NoteTech>, block: usize| -> Vec<(u64, u8)> {
        hosted(&groove(sampler(), t), block)
            .ons
            .into_iter()
            .filter(|o| o.1 == 38)
            .map(|o| (o.0, o.2))
            .collect()
    };
    // A flam: its grace 30 ms before the stroke (58 ticks: 30.2 ms), 0.45 of its velocity.
    let flam = snares(Some(NoteTech::of(tech::FLAM)), 128);
    assert_eq!(flam.len(), 2, "{flam:?}");
    assert_eq!(flam[1], (beat, 110), "the stroke on its beat");
    let lead = ms((beat - flam[0].0) as f64);
    assert!((lead - 30.0).abs() < 0.6, "the grace leads by {lead:.2} ms");
    assert_eq!(flam[0].1, 50, "0.45 of 110");
    // The same samples at any block size.
    assert_eq!(flam, snares(Some(NoteTech::of(tech::FLAM)), 37));
    // A drag: two graces, 40 and 20 ms before.
    let drag = snares(Some(NoteTech::of(tech::DRAG)), 128);
    assert_eq!(drag.len(), 3);
    assert!((ms((beat - drag[0].0) as f64) - 40.0).abs() < 0.6);
    assert!((ms((beat - drag[1].0) as f64) - 20.0).abs() < 0.6);
    // A roll a sixteenth long at 32nds: two strokes, 120 ticks (62.5 ms) apart.
    let roll = snares(Some(NoteTech::of(tech::ROLL)), 128);
    assert_eq!(
        roll.iter().map(|r| r.0).collect::<Vec<_>>(),
        [beat, beat + 3000]
    );
    assert_eq!((roll[0].1, roll[1].1), (110, 88));
}

#[test]
fn a_humanised_row_renders_the_same_twice_and_offline_as_in_real_time() {
    let mut p = groove(tympanum(), None);
    let mut hat = RowFeel::new(42);
    hat.timing_ms = 12;
    hat.level_pct = 25;
    hat.seed = 7;
    let feel = DrumFeel::new(p.tracks[0].id).with_row(hat);
    set_feel(&mut p, feel);
    let a = offline(&p, 256);
    assert_null(&a, &offline(&p, 256), 0.0, "the same seed, the same render");
    assert_null(&a, &offline(&p, 61), 0.0, "block-size independent");
    let plain = offline(&groove(tympanum(), None), 256);
    assert!(
        a.iter().zip(&plain).any(|(x, y)| (x - y).abs() > 1e-3),
        "the hats moved"
    );
    // Real time, in uneven blocks, against the offline render.
    let s = Arc::new(Snapshot::compile(&p, 1));
    let off = render(s.clone(), &opts(256)).unwrap();
    let (mut tx, rx_engine) = rtrb::RingBuffer::<EngineMessage>::new(64);
    let (tx_engine, mut rx) = rtrb::RingBuffer::<EngineEvent>::new(4096);
    let mut proc = Processor::without_midi(SR, rx_engine, tx_engine);
    let mut live = (*s).clone();
    live.loop_region = None;
    live.metronome = false;
    let live = Arc::new(live);
    for unit in cantus_engine::inst::units_for(&live, SR as f32, |_, _| false) {
        tx.push(EngineMessage::AddInstrument(unit)).unwrap();
    }
    tx.push(EngineMessage::Automation(AutomationRuntime::build(&live)))
        .unwrap();
    tx.push(EngineMessage::SetSnapshot(live)).unwrap();
    tx.push(EngineMessage::Seek(Ticks::ZERO)).unwrap();
    tx.push(EngineMessage::Play).unwrap();
    let total = off.frames();
    let mut out = Vec::with_capacity(total * 2);
    let sizes = [128usize, 333, 512, 96, 1024, 17, 5];
    let mut i = 0;
    while out.len() / 2 < total {
        let n = sizes[i % sizes.len()].min(total - out.len() / 2);
        i += 1;
        let mut buf = vec![0f32; n * 2];
        proc.process(&mut buf, 2);
        out.extend_from_slice(&buf);
        while rx.pop().is_ok() {}
    }
    assert_null(&off.samples, &out, 0.0, "real time vs offline");
}

#[test]
fn a_rows_swing_moves_only_that_row() {
    let mut p = groove(sampler(), None);
    let mut hat = RowFeel::new(42);
    hat.swing = 66;
    hat.grid = SwingGrid::Eighths;
    let feel = DrumFeel::new(p.tracks[0].id).with_row(hat);
    set_feel(&mut p, feel);
    let plain = hosted(&groove(sampler(), None), 128).ons;
    let swung = hosted(&p, 128).ons;
    let of = |v: &[(u64, u8, u8)], key: u8| -> Vec<u64> {
        v.iter().filter(|o| o.1 == key).map(|o| o.0).collect()
    };
    assert_eq!(of(&plain, 36), of(&swung, 36), "the kick stays");
    assert_eq!(of(&plain, 38), of(&swung, 38), "the snare stays");
    // The hats' off-beats at 66 % of the beat: 0.5 → 0.66 (960 · 0.66 = 633 ticks).
    let hats = of(&swung, 42);
    assert_eq!(of(&plain, 42), [0, 12_000, 24_000, 36_000]);
    assert_eq!(hats[0], 0);
    assert_eq!(hats[2], 24_000, "the beat never moves");
    assert_eq!(hats[1], 633 * 25, "633 ticks at 25 samples a tick");
    assert_eq!(hats[3], 24_000 + 633 * 25);
}

#[test]
fn note_repeat_at_a_sixteenth_on_120_bpm_lands_to_the_sample() {
    let mut p = Project::new("repeat");
    p.tempo_bpm = 120.0;
    let mut t = p.make_track("Drums");
    t.instrument = sampler();
    let mut c = p.make_clip("Repeat", Ticks::ZERO, Ticks::beats(2));
    for (at, len, v) in drumfeel::repeat(
        Ticks::beats(1),
        Ticks::beats(2),
        4,
        50,
        RepeatVelocity::Ramp { from: 60, to: 120 },
    ) {
        c.notes.push(p.make_note(at, len, 42, v));
    }
    t.clips.push(c);
    p.tracks.push(t);
    let ons = hosted(&p, 100).ons;
    assert_eq!(
        ons.iter().map(|o| o.0).collect::<Vec<_>>(),
        [24_000, 30_000, 36_000, 42_000],
        "a sixteenth is 6 000 samples at 120 BPM"
    );
    assert_eq!(
        ons.iter().map(|o| o.2).collect::<Vec<_>>(),
        [60, 80, 100, 120]
    );
}

#[test]
fn the_openness_lane_reaches_a_hosted_kit_as_its_maps_controller() {
    let lane = |p: &mut Project| {
        p.tracks[0].clips[0].lanes = vec![ClipLane::new(
            LaneKind::Cc(4),
            vec![
                AutoPoint::new(Ticks::ZERO, 0.0),
                AutoPoint::new(Ticks::beats(1), 1.0),
            ],
        )];
    };
    let cc4 = |log: &Log| -> Vec<(u64, f32)> {
        log.controls
            .iter()
            .filter(|c| c.1 == Controller::Cc(4))
            .map(|c| (c.0, c.2))
            .collect()
    };
    // No map: CC 4 as drawn, 0 closed … 1 open.
    let mut p = groove(sampler(), None);
    lane(&mut p);
    let plain = cc4(&hosted(&p, 128));
    assert_eq!(plain.first(), Some(&(0, 0.0)));
    assert!(
        plain.iter().any(|c| c.0 == 24_000 && c.1 == 1.0),
        "{plain:?}"
    );
    // Superior Drummer 3's map: 127 closed, 0 open — the same lane sent upside down.
    let track = p.tracks[0].id;
    let mut feel = DrumFeel::new(track);
    feel.hat = Some(HatCc {
        cc: 4,
        closed: 127,
        open: 0,
    });
    set_feel(&mut p, feel);
    let sd3 = cc4(&hosted(&p, 128));
    assert_eq!(sd3.len(), plain.len());
    // The start's chase sends the rest before the lane: closed on SD3's scale, not 0 (open).
    assert_eq!(sd3.first(), Some(&(0, 1.0)), "{sd3:?}");
    let s = Snapshot::compile(&p, 1);
    assert_eq!(
        s.tracks[0].rest_of(LaneKind::Cc(4)),
        1.0,
        "a stop leaves it closed"
    );
    assert_eq!(s.tracks[0].rest_of(LaneKind::Cc(1)), 0.0);
    for (a, b) in plain.iter().zip(&sd3) {
        assert_eq!(a.0, b.0);
        assert!((a.1 + b.1 - 1.0).abs() < 1e-6, "{a:?} {b:?}");
    }
    // A pedal on CC 2 (a TD-50X's choice), 90 closed: CC 4 is not sent at all.
    let mut feel = DrumFeel::new(track);
    feel.hat = Some(HatCc {
        cc: 2,
        closed: 90,
        open: 0,
    });
    set_feel(&mut p, feel);
    let log = hosted(&p, 128);
    assert!(cc4(&log).is_empty());
    let cc2: Vec<f32> = log
        .controls
        .iter()
        .filter(|c| c.1 == Controller::Cc(2))
        .map(|c| c.2)
        .collect();
    assert!(
        (cc2[0] - 90.0 / 127.0).abs() < 1e-6,
        "closed at 90: {cc2:?}"
    );
}

#[test]
fn the_openness_lane_reaches_tympanum_as_its_own_controller() {
    // Tympanum reads its openness on `hat.cc` (4): the lane passes as drawn; on another
    // controller, the lane follows it.
    let mut p = groove(tympanum(), None);
    p.tracks[0].clips[0].lanes = vec![ClipLane::new(
        LaneKind::Cc(4),
        vec![AutoPoint::new(Ticks::ZERO, 1.0)],
    )];
    let open = offline(&p, 256);
    let closed = offline(&groove(tympanum(), None), 256);
    assert!(
        open.iter().zip(&closed).any(|(a, b)| (a - b).abs() > 1e-3),
        "an open hat sounds otherwise"
    );
    assert!(Snapshot::compile(&p, 1).tracks[0]
        .controls
        .iter()
        .all(|c| c.kind == LaneKind::Cc(4)));
    if let InstrumentSpec::Native(n) = &mut p.tracks[0].instrument {
        let _ = n.set("hat.cc", 2.0);
    }
    let s = Snapshot::compile(&p, 1);
    assert!(!s.tracks[0].controls.is_empty());
    assert!(s.tracks[0]
        .controls
        .iter()
        .all(|c| c.kind == LaneKind::Cc(2)));
}

/// A real drummer's hi-hat pedal: bars of the Groove MIDI Dataset (Magenta, CC BY 4.0 —
/// `tests/outside/SOURCES.md`), played on a Roland TD-11, whose CC 4 says 90 closed and 0
/// open. Read independently of Cantus's reader (a plain SMF walk, the notes in SOURCES.md):
/// after the first pedal message every closed hat (42) is struck at 90, the open one (46) at
/// 0, the pedal's chick (44) at 18; a CC 4 of 26 at the file's tick 3 091 (480 a beat, 100
/// BPM) — Cantus's 6 182, the sample 185 460 at 48 kHz.
fn captured() -> (Project, Vec<(Ticks, LaneKind, f32)>) {
    let bytes = include_bytes!("outside/gmd-drummer3-s2-18_rock_100.mid");
    let file =
        cantus_project::midi::import::read(bytes, &cantus_project::midi::ImportOptions::default())
            .unwrap();
    assert!((file.tempo_bpm - 100.0).abs() < 1e-9);
    let drums = file.tracks.iter().find(|t| t.drums).unwrap();
    let mut p = Project::new("captured");
    p.tempo_bpm = file.tempo_bpm;
    let mut t = p.make_track("Drums");
    t.instrument = sampler();
    let mut c = p.make_clip("Take", Ticks::ZERO, Ticks::beats(9));
    for n in &drums.notes {
        c.notes
            .push(p.make_note(n.start, n.length, n.pitch, n.velocity));
    }
    t.clips.push(c);
    p.tracks.push(t);
    (p, drums.controls.clone())
}

/// The value of the kit's controller `cc` held at each strike of `key` after the first
/// pedal message: what the kit heard when the stick came down.
fn held(log: &Log, key: u8, cc: u8) -> Vec<f32> {
    log.ons
        .iter()
        .filter(|o| o.1 == key)
        .filter_map(|o| {
            log.controls
                .iter()
                .rfind(|c| c.1 == Controller::Cc(cc) && c.0 <= o.0 && c.0 > 0)
                .map(|c| c.2)
        })
        .collect()
}

#[test]
fn a_captured_hi_hat_pedal_reaches_a_hosted_kit_as_the_drummer_played_it() {
    let (mut p, controls) = captured();
    assert_eq!(
        controls.iter().filter(|c| c.1 == LaneKind::Cc(4)).count(),
        22,
        "every CC 4 of the file"
    );
    // As captured, no map: the kit hears the TD-11's own bytes, at their samples.
    p.tracks[0].clips[0].lanes = cantus_core::clip_lanes::edit::lanes_from_messages(&controls);
    let log = hosted_for(&p, 128, 240_000);
    let at = |v: u8| f32::from(v) / 127.0;
    assert_eq!(held(&log, 42, 4), vec![at(90); 10]);
    assert_eq!(held(&log, 46, 4), [at(0)]);
    assert_eq!(held(&log, 44, 4), [at(18)]);
    assert!(log.controls.contains(&(185_460, Controller::Cc(4), at(26))));

    // Stored as openness through the TD-11's map (90 closed, 0 open), as a take played on
    // it is: the lane reads closed at every closed hat, open at the open one.
    let roland = HatCc {
        cc: 4,
        closed: 90,
        open: 0,
    };
    let track = p.tracks[0].id;
    let mut feel = DrumFeel::new(track);
    feel.hat = Some(roland);
    let stored: Vec<(Ticks, LaneKind, f32)> = controls
        .iter()
        .map(|&(t, k, v)| {
            let (k, v) = cantus_core::drumfeel::hat_in(&p.tracks[0], Some(&feel), k, v);
            (t, k, v)
        })
        .collect();
    p.tracks[0].clips[0].lanes = cantus_core::clip_lanes::edit::lanes_from_messages(&stored);
    let lane = &p.tracks[0].clips[0].lanes[0];
    assert_eq!(lane.kind, LaneKind::Cc(4));
    // Played back to the same kit through the same map: the captured bytes again.
    set_feel(&mut p, feel.clone());
    let back = hosted_for(&p, 128, 240_000);
    let near = |v: &[f32], w: f32| v.iter().all(|x| (x - w).abs() < 1e-5);
    assert!(near(&held(&back, 42, 4), at(90)));
    assert!(near(&held(&back, 46, 4), at(0)));
    assert!(near(&held(&back, 44, 4), at(18)));
    // To a kit on Superior Drummer's scale (127 closed, 0 open): closed 127, open 0, the
    // chick at the TD-11's 18 of 90 open — 0.2 of the way.
    feel.hat = Some(HatCc {
        cc: 4,
        closed: 127,
        open: 0,
    });
    set_feel(&mut p, feel.clone());
    let sd3 = hosted_for(&p, 128, 240_000);
    assert!(near(&held(&sd3, 42, 4), 1.0));
    assert!(near(&held(&sd3, 46, 4), 0.0));
    assert!(near(&held(&sd3, 44, 4), 0.2), "{:?}", held(&sd3, 44, 4));
    assert_eq!(held(&sd3, 42, 4).len(), 10);
    // To Tympanum, on its own openness controller (0 closed … 1 open): the same lane — the
    // feel's map is a hosted kit's, and Tympanum keeps its own.
    p.tracks[0].instrument = tympanum();
    let s = Snapshot::compile(&p, 1);
    let ctl = &s.tracks[0].controls;
    let held_at = |tick: Ticks| {
        ctl.iter()
            .rfind(|c| c.kind == LaneKind::Cc(4) && c.tick <= tick)
            .map(|c| c.value)
    };
    let starts = |key: u8| -> Vec<Ticks> {
        p.tracks[0].clips[0]
            .notes
            .iter()
            .filter(|n| n.pitch == key && n.start > Ticks::ZERO)
            .map(|n| n.start)
            .collect()
    };
    assert!(starts(42)
        .iter()
        .all(|&t| held_at(t).is_some_and(|v| v.abs() < 1e-5)));
    assert!(starts(46)
        .iter()
        .all(|&t| held_at(t).is_some_and(|v| (v - 1.0).abs() < 1e-5)));
}

/// `p`'s first track played live by a stand-in for its kit (a Tympanum track: `hat_map`
/// reads its spec): `msgs` (CC number, value) sent one a block, what the kit was sent.
fn live(p: &Project, msgs: &[(u8, u8)]) -> Vec<(Controller, f32)> {
    let log = Arc::new(Mutex::new(Log::default()));
    let (mut tx, rx_engine) = rtrb::RingBuffer::<EngineMessage>::new(64);
    let (tx_engine, mut rx) = rtrb::RingBuffer::<EngineEvent>::new(4096);
    let (mut midi_tx, midi_rx) = rtrb::RingBuffer::<MidiEvent>::new(256);
    let mut proc = Processor::new(SR, rx_engine, tx_engine, midi_rx);
    let track = p.tracks[0].id;
    tx.push(EngineMessage::AddInstrument(Box::new(NativeUnit {
        track,
        kind: UnitKind::Native(InstrumentKind::AcousticDrums),
        serial: 1,
        unit: Box::new(Kit {
            log: log.clone(),
            at: 0,
        }),
        automation: Default::default(),
    })))
    .unwrap();
    tx.push(EngineMessage::SetSnapshot(Arc::new(Snapshot::compile(
        p, 1,
    ))))
    .unwrap();
    tx.push(EngineMessage::SetLiveTrack(Some(track))).unwrap();
    let mut buf = vec![0f32; 256];
    proc.process(&mut buf, 2);
    for &(cc, v) in msgs {
        midi_tx
            .push(MidiEvent {
                status: 0xB9,
                data1: cc,
                data2: v,
            })
            .unwrap();
        proc.process(&mut buf, 2);
        while rx.pop().is_ok() {}
    }
    let out = log
        .lock()
        .unwrap()
        .controls
        .iter()
        .map(|c| (c.1, c.2))
        .collect();
    out
}

#[test]
fn a_pedal_played_live_reaches_tympanum_as_the_same_pedal_recorded() {
    // A TD-style pedal (CC 4: 90 closed, 0 open) into Tympanum, the feel naming its scale.
    let td = HatCc {
        cc: 4,
        closed: 90,
        open: 0,
    };
    let stream = [(4u8, 90u8), (4, 45), (4, 0), (4, 18), (4, 90)];
    let mut p = groove(tympanum(), None);
    p.tracks[0].clips.clear();
    let track = p.tracks[0].id;
    let mut feel = DrumFeel::new(track);
    feel.hat = Some(td);
    set_feel(&mut p, feel.clone());
    let heard = live(&p, &stream);
    let openness: Vec<f32> = heard
        .iter()
        .filter(|c| c.0 == Controller::Cc(4))
        .map(|c| c.1)
        .collect();
    assert_eq!(openness.len(), stream.len(), "{heard:?}");
    // The same stream recorded (as the take stores it: `hat_in`) and played back.
    let recorded: Vec<(Ticks, LaneKind, f32)> = stream
        .iter()
        .enumerate()
        .map(|(i, &(cc, v))| {
            let (k, x) = cantus_core::drumfeel::hat_in(
                &p.tracks[0],
                Some(&feel),
                LaneKind::Cc(cc),
                f32::from(v) / 127.0,
            );
            (Ticks(i as i64 * 240), k, x)
        })
        .collect();
    let mut c = p.make_clip("Take", Ticks::ZERO, Ticks::beats(4));
    c.lanes = cantus_core::clip_lanes::edit::lanes_from_messages(&recorded);
    p.tracks[0].clips.push(c);
    let s = Snapshot::compile(&p, 1);
    let played: Vec<f32> = s.tracks[0]
        .controls
        .iter()
        .filter(|c| c.kind == LaneKind::Cc(4))
        .map(|c| c.value)
        .collect();
    for (k, o) in openness.iter().enumerate() {
        let at = Ticks(k as i64 * 240);
        let back = s.tracks[0]
            .controls
            .iter()
            .rfind(|c| c.kind == LaneKind::Cc(4) && c.tick <= at)
            .unwrap()
            .value;
        assert!(
            (o - back).abs() < 1e-6,
            "live {o} recorded {back} ({played:?})"
        );
    }
    // Closed is closed, open open, on Tympanum's own scale (0 closed … 1 open).
    assert!(openness[0].abs() < 1e-6 && (openness[2] - 1.0).abs() < 1e-6);
    assert!((openness[1] - 0.5).abs() < 1e-6 && (openness[3] - 0.8).abs() < 1e-6);
    // A hosted kit on the same map hears its pedal as it came: nothing converted.
    let mut h = groove(sampler(), None);
    h.tracks[0].clips.clear();
    let ht = h.tracks[0].id;
    let mut hf = DrumFeel::new(ht);
    hf.hat = Some(td);
    set_feel(&mut h, hf);
    assert!(Snapshot::compile(&h, 1).tracks[0].live_hat.is_none());
    assert_eq!(
        Snapshot::compile(&p, 1).tracks[0].live_controller(7, 0.5),
        None
    );
}

/// `p` played from `from` by a stand-in registered as `kind` (a Tympanum track plays its
/// figures: the compile reads the spec), in blocks of `block` for `total` samples; `swap_at`
/// sends the same snapshot again at that sample, as an edit under a playing transport does.
fn logged(
    p: &Project,
    kind: InstrumentKind,
    from: Ticks,
    block: usize,
    total: usize,
    swap_at: Option<usize>,
) -> Log {
    let log = Arc::new(Mutex::new(Log::default()));
    let (mut tx, rx_engine) = rtrb::RingBuffer::<EngineMessage>::new(64);
    let (tx_engine, mut rx) = rtrb::RingBuffer::<EngineEvent>::new(4096);
    let mut proc = Processor::without_midi(SR, rx_engine, tx_engine);
    let mut s = Snapshot::compile(p, 1);
    s.metronome = false;
    let s = Arc::new(s);
    tx.push(EngineMessage::AddInstrument(Box::new(NativeUnit {
        track: p.tracks[0].id,
        kind: UnitKind::Native(kind),
        serial: 1,
        unit: Box::new(Kit {
            log: log.clone(),
            at: 0,
        }),
        automation: Default::default(),
    })))
    .unwrap();
    tx.push(EngineMessage::SetSnapshot(s.clone())).unwrap();
    tx.push(EngineMessage::Seek(from)).unwrap();
    tx.push(EngineMessage::Play).unwrap();
    let mut done = 0;
    while done < total {
        let mut n = block.min(total - done);
        if let Some(at) = swap_at.filter(|&a| a > done) {
            n = n.min(at - done);
        }
        if swap_at == Some(done) {
            tx.push(EngineMessage::SetSnapshot(s.clone())).unwrap();
        }
        let mut buf = vec![0f32; n * 2];
        proc.process(&mut buf, 2);
        done += n;
        while rx.pop().is_ok() {}
    }
    let out = std::mem::take(&mut *log.lock().unwrap());
    out
}

/// The samples where `key` was struck.
fn struck(log: &Log, key: u8) -> Vec<u64> {
    log.ons.iter().filter(|o| o.1 == key).map(|o| o.0).collect()
}

#[test]
fn a_tympanum_flam_sounds_when_play_starts_on_it_and_on_every_pass_of_a_loop() {
    // The studio kit's flam (its figure on key 91) on beat 1 at 120 BPM.
    let beat = 24_000u64;
    let lead = (f64::from(rudiment::play::TYMPANUM_FLAM_LEAD_MS) / 1000.0 * SR).round() as u64;
    let p = groove(tympanum(), Some(NoteTech::of(tech::FLAM)));
    let kind = InstrumentKind::AcousticDrums;
    // From the top: the figure starts its lead before the beat.
    let top = struck(&logged(&p, kind, Ticks::ZERO, 256, 2 * 24_000, None), 91);
    assert_eq!(top.len(), 1, "{top:?}");
    // To the tick the figure's start rounds to (a tick is 25 samples at 120 BPM).
    assert!(top[0].abs_diff(beat - lead) <= 25, "{top:?}");
    // Play started on the note: the figure sounds at once (it was skipped).
    for block in [256, 37] {
        let on = struck(&logged(&p, kind, Ticks::beats(1), block, 24_000, None), 91);
        assert_eq!(on, [0], "block {block}");
    }
    // A loop of beats 1–2 entered from the top: once early on the way in, then at the start
    // of every pass after the wrap.
    let mut l = p.clone();
    l.loop_enabled = true;
    l.loop_region = Some(LoopRegion {
        start: Ticks::beats(1),
        end: Ticks::beats(3),
    });
    let passes = |block| {
        struck(
            &logged(&l, kind, Ticks::ZERO, block, 5 * 24_000 + 100, None),
            91,
        )
    };
    let got = passes(256);
    assert_eq!(got.len(), 3, "{got:?}");
    assert!(got[0].abs_diff(beat - lead) <= 25, "{got:?}");
    assert_eq!(&got[1..], [3 * beat, 5 * beat], "every pass after the wrap");
    assert_eq!(got, passes(37), "block-size independent");
    // An edit while it plays (the snapshot sent again just after the figure sounded, before
    // its beat) takes nothing up twice.
    let swapped = struck(
        &logged(
            &p,
            kind,
            Ticks::ZERO,
            256,
            2 * 24_000,
            Some((beat - lead / 2) as usize),
        ),
        91,
    );
    assert_eq!(swapped, top, "an edit does not strike it again");
}

#[test]
fn a_hit_pulled_early_sounds_from_its_beat_and_a_kick_on_tick_zero_at_every_seed() {
    let beat = 24_000u64;
    let kind = InstrumentKind::Sampler;
    for seed in 0..24 {
        let mut p = groove(sampler(), Some(NoteTech::of(tech::FLAM)));
        let mut kick = RowFeel::new(36);
        kick.timing_ms = drumfeel::MAX_TIMING_MS;
        kick.seed = seed;
        let mut snare = RowFeel::new(38);
        snare.timing_ms = drumfeel::MAX_TIMING_MS;
        snare.seed = seed;
        let feel = DrumFeel::new(p.tracks[0].id).with_row(kick).with_row(snare);
        set_feel(&mut p, feel);
        // From the top (as an export renders): the kick on tick 0 sounds, every seed.
        let top = logged(&p, kind, Ticks::ZERO, 256, 2 * 24_000, None);
        let k = struck(&top, 36);
        let late = (f64::from(drumfeel::MAX_TIMING_MS) / 1000.0 * SR) as u64;
        assert!(
            k.len() == 1 && k[0] <= late,
            "seed {seed}: the kick at the start {k:?}"
        );
        let snares: Vec<(u64, u8)> = top
            .ons
            .iter()
            .filter(|o| o.1 == 38)
            .map(|o| (o.0, o.2))
            .collect();
        assert_eq!(snares.len(), 2, "seed {seed}: {snares:?}");
        // From the snare's beat: its stroke sounds — at once if it was pulled early — and
        // its grace only if it falls after the start.
        let from = logged(&p, kind, Ticks::beats(1), 256, 24_000, None);
        let got: Vec<(u64, u8)> = from
            .ons
            .iter()
            .filter(|o| o.1 == 38)
            .map(|o| (o.0, o.2))
            .collect();
        let main = snares[1];
        let want_main = main.0.saturating_sub(beat);
        assert!(
            got.iter()
                .any(|g| g.1 == main.1 && g.0.abs_diff(want_main) <= 1),
            "seed {seed}: the stroke from its beat {got:?} (top {snares:?})"
        );
        let grace_after = snares[0].0 >= beat;
        assert_eq!(
            got.len(),
            1 + usize::from(grace_after),
            "seed {seed}: {got:?}"
        );
    }
}

#[test]
fn cantus_graces_before_a_start_are_not_heard_and_its_stroke_is() {
    // A flam on a plain kit: grace 30 ms early, stroke on the beat. From the beat, and on
    // every pass of a loop starting there, the stroke alone.
    let beat = 24_000u64;
    let p = groove(sampler(), Some(NoteTech::of(tech::FLAM)));
    let kind = InstrumentKind::Sampler;
    let from = logged(&p, kind, Ticks::beats(1), 256, 24_000, None);
    assert_eq!(struck(&from, 38), [0]);
    let mut l = p.clone();
    l.loop_enabled = true;
    l.loop_region = Some(LoopRegion {
        start: Ticks::beats(1),
        end: Ticks::beats(3),
    });
    let got = struck(
        &logged(&l, kind, Ticks::ZERO, 256, 5 * 24_000 + 100, None),
        38,
    );
    let lead = (0.030 * SR) as u64;
    assert_eq!(got.len(), 4, "{got:?}");
    assert!(
        got[0].abs_diff(beat - lead) <= 25,
        "the grace on the way in {got:?}"
    );
    assert_eq!(
        &got[1..],
        [beat, 3 * beat, 5 * beat],
        "then the stroke alone"
    );
}
