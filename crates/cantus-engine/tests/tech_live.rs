//! r45 fix-engine — the piano roll's first integrated review (`docs/round45/review-roll-1.md`),
//! the engine's findings, each reproduced through the real wiring (`EngineHandle::manual`, a
//! snapshot compiled from a project, live MIDI as a port sends it): a hosted instrument that
//! writes down what it hears (`Probe`) stands where a CLAP/VST3 library would.
//!
//! - A-H1: a live technique reaches the instrument through the track's note effects too.
//! - A-M2: live notes on a mapped hosted track send its map for the live zone's choice.
//! - A-M1: an edit that leaves the map as it was sends nothing again.
//! - A-H4: a map reaches only a hosted instrument; a restarted one hears it again.
//! - A-H2: the engine reports every change of a track's live choice, recording or not.
//! - A-L6: a slot taken over by another track starts at the ordinario.
//! - A-L5: an MPE controller's notes take the live zone too.

use cantus_core::notation::{LiveKey, LivePedal, LiveTech};
use cantus_core::play_profile::{tech, NoteTech, TechId};
use cantus_core::play_profile_map::{TechMap, TechMapEntry, TechOut};
use cantus_core::*;
use cantus_engine::inst::{Controller, InstrumentUnit, NativeUnit, NoteOn};
use cantus_engine::*;
use cantus_engine::{hosted_key, UnitKind};
use std::sync::{Arc, Mutex};

const SR: f64 = 48_000.0;

/// What the probe heard, in order.
#[derive(Clone, Debug, PartialEq)]
enum Ev {
    On { key: u8, id: u64 },
    Off { key: u8 },
    Tech { id: u64, tech: NoteTech },
    Cc { cc: u8, value: u8 },
    Program(u8),
}

/// A hosted instrument that writes down what it hears (a test may lock: this is no rt test).
#[derive(Debug)]
struct Probe(Arc<Mutex<Vec<Ev>>>);

impl InstrumentUnit for Probe {
    fn configure(
        &mut self,
        _spec: &cantus_core::inst::NativeSpec,
        _assets: &cantus_engine::inst::Assets,
    ) {
    }
    fn note_on(&mut self, note: NoteOn) {
        self.0.lock().unwrap().push(Ev::On {
            key: note.key,
            id: note.id,
        });
    }
    fn note_off(&mut self, key: u8, _id: u64, _velocity: f32) {
        self.0.lock().unwrap().push(Ev::Off { key });
    }
    fn note_tech(&mut self, id: u64, tech: NoteTech) {
        self.0.lock().unwrap().push(Ev::Tech { id, tech });
    }
    fn controller(&mut self, controller: Controller, value: f32) {
        if let Controller::Cc(cc) = controller {
            let value = (value * 127.0).round() as u8;
            self.0.lock().unwrap().push(Ev::Cc { cc, value });
        }
    }
    fn program(&mut self, program: u8) {
        self.0.lock().unwrap().push(Ev::Program(program));
    }
    fn all_notes_off(&mut self) {}
    fn reset(&mut self) {}
    fn process(&mut self, _left: &mut [f32], _right: &mut [f32]) -> bool {
        false
    }
    fn active_voices(&self) -> usize {
        0
    }
}

fn plugin(id: &str) -> ExternalPlugin {
    ExternalPlugin::new(PluginFormat::Clap, id, "Probe")
}

/// The map: pizzicato is CC 32 at 5, palm mute CC 32 at 9, the ordinario CC 32 at 0.
fn map() -> TechMap {
    TechMap {
        entries: vec![
            TechMapEntry {
                tech: tech::PIZZICATO,
                out: vec![TechOut::Cc { cc: 32, value: 5 }],
            },
            TechMapEntry {
                tech: tech::PALM_MUTE,
                out: vec![TechOut::Cc { cc: 32, value: 9 }],
            },
        ],
        default: vec![TechOut::Cc { cc: 32, value: 0 }],
        ..TechMap::default()
    }
}

/// A zone on keys 0 (the ordinario), 1 (pizzicato) and 2 (palm mute); the pedal CC 66 holds
/// a harmonic.
fn zone() -> LiveTech {
    LiveTech {
        keys: vec![
            LiveKey { key: 0, tech: None },
            LiveKey {
                key: 1,
                tech: Some("pizzicato".into()),
            },
            LiveKey {
                key: 2,
                tech: Some("palm_mute".into()),
            },
        ],
        pedal: Some(LivePedal {
            cc: 66,
            tech: "harmonic".into(),
        }),
    }
}

/// A probe's log, shared with the test.
type Log = Arc<Mutex<Vec<Ev>>>;

struct Rig {
    engine: EngineHandle,
    p: Processor,
    buf: Vec<f32>,
    heard: Arc<Mutex<Vec<Ev>>>,
    revision: u64,
    /// r45 fix-engine (review E2) — each hosted track's own log, when they are kept apart.
    logs: Option<Vec<(TrackId, Log)>>,
}

impl Rig {
    /// `project` playing, every hosted track's instrument a probe sharing one log, the
    /// live track `live`.
    fn new(project: &Project, live: Option<TrackId>) -> Rig {
        Self::with_logs(project, live, false)
    }

    /// [`Self::new`]; `apart`: each hosted track's probe writes its own log ([`Self::take_of`]).
    fn with_logs(project: &Project, live: Option<TrackId>, apart: bool) -> Rig {
        let (engine, p) = EngineHandle::manual(SR);
        let mut rig = Rig {
            engine,
            p,
            buf: vec![0.0; 256 * 2],
            heard: Arc::new(Mutex::new(Vec::new())),
            revision: 0,
            logs: apart.then(Vec::new),
        };
        rig.install(project);
        rig.engine.set_live_track(live);
        rig.blocks(4);
        rig
    }

    /// A new snapshot of `project`, a probe for each hosted track the engine does not know.
    fn install(&mut self, project: &Project) {
        for t in &project.tracks {
            if let InstrumentSpec::External(pl) = &t.instrument {
                let kind = UnitKind::Hosted(hosted_key(pl));
                if !self.engine.knows_instrument(t.id, kind) {
                    let log = match self.logs.as_mut() {
                        Some(logs) => {
                            let l = Arc::new(Mutex::new(Vec::new()));
                            logs.push((t.id, l.clone()));
                            l
                        }
                        None => self.heard.clone(),
                    };
                    let unit = NativeUnit::hosted(t.id, hosted_key(pl), Box::new(Probe(log)));
                    assert!(self.engine.add_instrument(unit));
                }
            }
        }
        self.revision += 1;
        let s = self.engine.compile(project, self.revision);
        self.engine.set_snapshot(s);
        self.blocks(1);
    }

    fn blocks(&mut self, n: usize) {
        for _ in 0..n {
            self.p.process(&mut self.buf, 2);
            self.engine.poll();
        }
    }

    fn midi(&mut self, status: u8, data1: u8, data2: u8) {
        self.engine.send(EngineMessage::Midi(MidiEvent {
            status,
            data1,
            data2,
        }));
        self.blocks(1);
    }

    /// What `track`'s probe heard (kept apart).
    fn take_of(&mut self, track: TrackId) -> Vec<Ev> {
        let logs = self.logs.as_ref().expect("logs kept apart");
        let l = &logs.iter().find(|(t, _)| *t == track).expect("a probe").1;
        std::mem::take(&mut *l.lock().unwrap())
    }

    fn take(&mut self) -> Vec<Ev> {
        std::mem::take(&mut *self.heard.lock().unwrap())
    }
}

/// A project of one hosted track (`name`'s plug-in) with the zone, the map or note effects.
fn hosted(with_zone: bool, with_map: bool, note_fx: bool) -> (Project, TrackId) {
    let mut p = Project::new("live");
    p.key = Some(Key::new(0, ScaleKind::Major));
    let mut t = p.make_track("Library");
    t.instrument = InstrumentSpec::External(plugin("test.probe"));
    if with_zone {
        t.score.live = Some(zone());
    }
    if with_map {
        t.tech_map = Some(Box::new(map()));
    }
    if note_fx {
        let id = cantus_core::notefx::NoteFxId(p.alloc_id());
        t.note_fx = vec![cantus_core::notefx::NoteEffect::new(
            id,
            cantus_core::notefx::NoteFxType::Scale,
        )];
    }
    let id = t.id;
    p.tracks.push(t);
    (p, id)
}

/// The technique handed with the note-on of `key`, if any (the tech before it, same id).
fn tech_of(heard: &[Ev], key: u8) -> Option<NoteTech> {
    let at = heard
        .iter()
        .position(|e| matches!(e, Ev::On { key: k, .. } if *k == key))
        .unwrap_or_else(|| panic!("key {key} sounded: {heard:?}"));
    let Ev::On { id, .. } = heard[at] else {
        unreachable!()
    };
    heard[..at].iter().rev().find_map(|e| match e {
        Ev::Tech { id: i, tech } if *i == id => Some(*tech),
        _ => None,
    })
}

/// A-H1 — the zone's palm mute reaches the instrument whether the track has note effects or
/// not: what is recorded (the take's notes carry it) is what is heard.
#[test]
fn a_live_technique_reaches_the_instrument_through_note_effects() {
    for fx in [false, true] {
        let (p, track) = hosted(true, false, fx);
        let mut rig = Rig::new(&p, Some(track));
        rig.midi(0x90, 2, 100); // the zone's palm mute
        rig.midi(0x80, 2, 0);
        rig.midi(0x90, 60, 100);
        rig.midi(0x80, 60, 0);
        let heard = rig.take();
        assert_eq!(
            tech_of(&heard, 60),
            Some(NoteTech::of(tech::PALM_MUTE)),
            "note effects {fx}: {heard:?}"
        );
        assert!(
            !heard.iter().any(|e| matches!(e, Ev::On { key: 2, .. })),
            "a zone key never sounds"
        );
    }
}

/// The CCs the probe heard, in order.
fn ccs(heard: &[Ev]) -> Vec<(u8, u8)> {
    heard
        .iter()
        .filter_map(|e| match e {
            Ev::Cc { cc, value } => Some((*cc, *value)),
            _ => None,
        })
        .collect()
}

/// A-M2 — a mapped hosted track with a live zone: each live note sends the map's messages
/// for what the zone chose (once per change, as a clip's notes do), with or without note
/// effects; the zone's own keys never reach the library.
#[test]
fn live_notes_on_a_mapped_hosted_track_send_the_map_for_the_zone_s_choice() {
    for fx in [false, true] {
        let (p, track) = hosted(true, true, fx);
        let mut rig = Rig::new(&p, Some(track));
        rig.midi(0x90, 1, 100); // pizzicato
        rig.midi(0x80, 1, 0);
        for key in [60, 62] {
            rig.midi(0x90, key, 100);
            rig.midi(0x80, key, 0);
        }
        rig.midi(0x90, 0, 100); // the ordinario
        rig.midi(0x90, 64, 100);
        rig.midi(0x80, 64, 0);
        let heard = rig.take();
        assert_eq!(
            ccs(&heard),
            vec![(32, 5), (32, 0)],
            "note effects {fx}: {heard:?}"
        );
        // The map's CC before the note it is for.
        let first_cc = heard.iter().position(|e| matches!(e, Ev::Cc { .. }));
        let first_on = heard.iter().position(|e| matches!(e, Ev::On { .. }));
        assert!(first_cc < first_on, "{heard:?}");
    }
}

/// A-M2's other side — without a live zone the player plays the library's own key-switches,
/// so live notes send nothing of the map (it would undo the switch he just pressed).
#[test]
fn without_a_live_zone_live_notes_leave_the_library_s_own_key_switches_alone() {
    let (p, track) = hosted(false, true, false);
    let mut rig = Rig::new(&p, Some(track));
    for key in [1, 60] {
        rig.midi(0x90, key, 100);
        rig.midi(0x80, key, 0);
    }
    let heard = rig.take();
    assert!(ccs(&heard).is_empty(), "{heard:?}");
    assert!(heard.iter().any(|e| matches!(e, Ev::On { key: 1, .. })));
}

/// A clip of four pizzicato notes a beat apart on the mapped hosted track.
fn pizz_song() -> (Project, TrackId) {
    let (mut p, track) = hosted(false, true, false);
    let mut c = p.make_clip("line", Ticks::ZERO, Ticks::beats(4));
    for i in 0..4 {
        let mut n = p.make_note(Ticks::beats(i), Ticks(400), 60, 100);
        n.tech = Some(NoteTech::of(tech::PIZZICATO));
        c.notes.push(n);
    }
    p.tracks[0].clips.push(c);
    (p, track)
}

/// 120 BPM, blocks of 256: a beat is 93.75 blocks.
const BEAT_BLOCKS: usize = 94;

/// A-M1 — an edit that leaves the map as it was (here the track's level) sends nothing
/// again: the map's messages go once per change, live as offline.
#[test]
fn an_edit_that_keeps_the_map_sends_nothing_again() {
    let (mut p, track) = pizz_song();
    let mut rig = Rig::new(&p, None);
    rig.engine.play();
    rig.blocks(BEAT_BLOCKS + BEAT_BLOCKS / 2);
    p.track_mut(track).unwrap().gain_db = -3.0;
    rig.install(&p);
    rig.blocks(3 * BEAT_BLOCKS);
    let heard = rig.take();
    assert_eq!(ccs(&heard), vec![(32, 5)], "{heard:?}");
    let ons = heard.iter().filter(|e| matches!(e, Ev::On { .. })).count();
    assert_eq!(ons, 4);
}

/// A-H4 — a restarted hosted instrument (a new unit for the same track) knows nothing of
/// the key-switch the old one was sent: the next note sends the map again.
#[test]
fn a_restarted_hosted_instrument_hears_the_map_again() {
    let (p, track) = pizz_song();
    let mut rig = Rig::new(&p, None);
    rig.engine.play();
    rig.blocks(BEAT_BLOCKS + BEAT_BLOCKS / 2);
    let unit = NativeUnit::hosted(
        track,
        hosted_key(&plugin("test.probe")),
        Box::new(Probe(rig.heard.clone())),
    );
    assert!(rig.engine.replace_instrument(unit));
    rig.blocks(BEAT_BLOCKS);
    let heard = rig.take();
    assert_eq!(ccs(&heard), vec![(32, 5), (32, 5)], "{heard:?}");
}

/// A-H2 — the engine says every change of a track's live choice, recording or not, and once
/// when the zone first reaches the engine, so the take starts from what is heard.
#[test]
fn every_change_of_the_live_choice_is_reported() {
    let (p, track) = hosted(true, false, false);
    let mut rig = Rig::new(&p, Some(track));
    let start = rig.engine.take_live_choices();
    assert_eq!(
        start,
        vec![LiveChoice {
            track,
            latched: TechId::NONE,
            pedal: false
        }],
        "the zone's first install"
    );
    rig.midi(0x90, 2, 100);
    rig.midi(0x80, 2, 0);
    rig.midi(0x90, 2, 100); // no change: nothing said
    rig.midi(0xB0, 66, 127);
    rig.midi(0xB0, 66, 100); // still down
    rig.midi(0x90, 0, 100);
    rig.midi(0xB0, 66, 0);
    let said = rig.engine.take_live_choices();
    let at = |latched, pedal| LiveChoice {
        track,
        latched,
        pedal,
    };
    assert_eq!(
        said,
        vec![
            at(tech::PALM_MUTE, false),
            at(tech::PALM_MUTE, true),
            at(TechId::NONE, true),
            at(TechId::NONE, false),
        ]
    );
    assert_eq!(rig.engine.live_choice(track), Some(at(TechId::NONE, false)));
    // Another snapshot of the same zone says nothing new.
    rig.install(&p);
    assert!(rig.engine.take_live_choices().is_empty());
}

/// A-L6 — a slot a vanished track leaves keeps nothing of its live choice for the track that
/// takes it next.
#[test]
fn a_reused_slot_starts_at_the_ordinario() {
    let (p, first) = hosted(true, false, false);
    let mut rig = Rig::new(&p, Some(first));
    rig.midi(0x90, 2, 100); // palm mute latched on the first track
    rig.midi(0x80, 2, 0);
    let mut q = p.clone();
    q.tracks.clear();
    rig.install(&q);
    let mut t = q.make_track("Next");
    t.instrument = InstrumentSpec::External(plugin("test.probe2"));
    t.score.live = Some(zone());
    let next = t.id;
    q.tracks.push(t);
    rig.install(&q);
    rig.engine.set_live_track(Some(next));
    rig.blocks(1);
    let _ = rig.engine.take_live_choices();
    rig.take();
    rig.midi(0x90, 60, 100);
    rig.midi(0x80, 60, 0);
    let heard = rig.take();
    assert_eq!(tech_of(&heard, 60), None, "{heard:?}");
}

/// A-L5 — an MPE controller's member-channel notes take the live zone as a keyboard's do:
/// its keys choose and never sound, its notes carry the choice.
#[test]
fn mpe_notes_take_the_live_zone() {
    use cantus_core::model::note_expr::zones::MpeZones;
    let (p, track) = hosted(true, true, false);
    let mut rig = Rig::new(&p, Some(track));
    rig.engine
        .send(EngineMessage::SetMpe(Some(MpeZones::standard())));
    rig.blocks(1);
    rig.midi(0x91, 2, 100); // palm mute, on a member channel
    rig.midi(0x81, 2, 0);
    rig.midi(0x92, 60, 100);
    rig.midi(0x82, 60, 0);
    let heard = rig.take();
    assert!(
        !heard.iter().any(|e| matches!(e, Ev::On { key: 2, .. })),
        "a zone key never sounds: {heard:?}"
    );
    assert_eq!(tech_of(&heard, 60), Some(NoteTech::of(tech::PALM_MUTE)));
    assert_eq!(ccs(&heard), vec![(32, 9)], "{heard:?}");
}

/// The second track of an echo test: its own zone (key 3 palm mute, key 4 the ordinario) and
/// the same map; returns it.
fn add_echo(p: &mut Project) -> TrackId {
    let mut t = p.make_track("Echo");
    t.instrument = InstrumentSpec::External(plugin("test.echo"));
    t.score.live = Some(LiveTech {
        keys: vec![
            LiveKey { key: 4, tech: None },
            LiveKey {
                key: 3,
                tech: Some("palm_mute".into()),
            },
        ],
        pedal: None,
    });
    t.tech_map = Some(Box::new(map()));
    let id = t.id;
    p.tracks.push(t);
    id
}

/// r45 fix-engine — the second review, E2: an echo track plays with its **own** zone's
/// latch (or none) and sends its own map for it — never the live track's choice, whose
/// technique ids mean other things on another track's map. A key of its own zone chooses on
/// it and never sounds there. The same for an MPE controller's notes.
#[test]
fn an_echo_track_plays_its_own_zone_s_choice() {
    use cantus_core::model::note_expr::zones::MpeZones;
    for mpe in [false, true] {
        let (mut p, live) = hosted(true, true, false);
        let echo = add_echo(&mut p);
        let mut rig = Rig::with_logs(&p, Some(live), true);
        rig.engine.set_live_echo(&[echo]);
        if mpe {
            rig.engine
                .send(EngineMessage::SetMpe(Some(MpeZones::standard())));
        }
        rig.blocks(1);
        let (on, off) = if mpe { (0x91, 0x81) } else { (0x90, 0x80) };
        rig.midi(on, 1, 100); // the live track's pizzicato: a choice on it alone
        rig.midi(off, 1, 0);
        rig.midi(on + 1, 60, 100);
        rig.midi(off + 1, 60, 0);
        let (a, b) = (rig.take_of(live), rig.take_of(echo));
        assert_eq!(
            tech_of(&a, 60),
            Some(NoteTech::of(tech::PIZZICATO)),
            "mpe {mpe}"
        );
        assert_eq!(ccs(&a), vec![(32, 5)], "mpe {mpe}: {a:?}");
        assert_eq!(
            tech_of(&b, 60),
            None,
            "mpe {mpe}: the echo's own latch: none"
        );
        assert_eq!(
            ccs(&b),
            vec![(32, 0)],
            "mpe {mpe}: its map's ordinario: {b:?}"
        );
        assert!(!b.iter().any(|e| matches!(e, Ev::On { key: 1, .. })));
        // The echo's own zone key: a choice there, a note on the live track.
        rig.midi(on, 3, 100);
        rig.midi(off, 3, 0);
        rig.midi(on + 1, 62, 100);
        rig.midi(off + 1, 62, 0);
        let (a, b) = (rig.take_of(live), rig.take_of(echo));
        assert!(
            a.iter().any(|e| matches!(e, Ev::On { key: 3, .. })),
            "mpe {mpe}"
        );
        assert!(
            !b.iter().any(|e| matches!(e, Ev::On { key: 3, .. })),
            "mpe {mpe}"
        );
        assert_eq!(tech_of(&a, 62), Some(NoteTech::of(tech::PIZZICATO)));
        assert_eq!(
            tech_of(&b, 62),
            Some(NoteTech::of(tech::PALM_MUTE)),
            "mpe {mpe}"
        );
        assert_eq!(ccs(&b), vec![(32, 9)], "mpe {mpe}: {b:?}");
    }
}

/// r45 fix-engine — the second review, E5: a live choice the full event ring dropped is said
/// at the next block with room, so the interface never stays out of step.
#[test]
fn a_live_choice_the_full_ring_dropped_is_said_again() {
    let (p, track) = hosted(true, false, false);
    let (mut tx, rx_engine) = rtrb::RingBuffer::<EngineMessage>::new(256);
    let (tx_engine, mut rx) = rtrb::RingBuffer::<EngineEvent>::new(16);
    let mut proc_ = Processor::without_midi(SR, rx_engine, tx_engine);
    tx.push(EngineMessage::SetSnapshot(Arc::new(Snapshot::compile(
        &p, 1,
    ))))
    .unwrap();
    tx.push(EngineMessage::SetLiveTrack(Some(track))).unwrap();
    let mut buf = vec![0f32; 256 * 2];
    let mut said: Vec<(TechId, bool)> = Vec::new();
    // Read what the engine says, answering what it asks (the slots a snapshot waits for).
    let read = |rx: &mut rtrb::Consumer<EngineEvent>,
                tx: &mut rtrb::Producer<EngineMessage>,
                proc_: &Processor,
                said: &mut Vec<(TechId, bool)>| {
        while let Ok(ev) = rx.pop() {
            match ev {
                EngineEvent::LiveChoice { latched, pedal, .. } => said.push((latched, pedal)),
                EngineEvent::CellsNeed { tracks, strips } => {
                    let (t, s) = proc_.slots_ready();
                    let cells = cantus_engine::parts::SlotCells::new(
                        48_000.0,
                        tracks.saturating_sub(t),
                        strips.saturating_sub(s),
                    );
                    let _ = tx.push(EngineMessage::Cells(Box::new(cells)));
                }
                _ => {}
            }
        }
    };
    for _ in 0..8 {
        proc_.process(&mut buf, 2);
        read(&mut rx, &mut tx, &proc_, &mut said);
    }
    assert_eq!(
        said,
        vec![(TechId::NONE, false)],
        "the zone's first install"
    );
    // The ring filled: nobody reads.
    let mut n = 0;
    while rx.slots() < 16 && n < 10_000 {
        proc_.process(&mut buf, 2);
        n += 1;
    }
    assert_eq!(rx.slots(), 16, "the ring is full");
    tx.push(EngineMessage::Midi(MidiEvent {
        status: 0x90,
        data1: 2,
        data2: 100,
    }))
    .unwrap();
    proc_.process(&mut buf, 2);
    said.clear();
    read(&mut rx, &mut tx, &proc_, &mut said);
    assert!(said.is_empty(), "dropped: the ring had no room");
    proc_.process(&mut buf, 2);
    read(&mut rx, &mut tx, &proc_, &mut said);
    assert_eq!(
        said,
        vec![(tech::PALM_MUTE, false)],
        "said at the next block"
    );
}
