//! The notes of one track playing another (round 50, ADR 0191): a follower plays exactly what
//! it would play with the same notes written in it — to the bit, at every block size, offline
//! and as the callback plays it, on the pool as serially, across a loop and a stop; before or
//! after the source's note effects; pedal, bend and per-note expression with them; the keyboard
//! too, each key once; and an armed follower records what it receives.
//!
//! **The twin.** `written(p)` is the same song with the source's clips copied into the follower
//! and no source: the note ids are the tags the engine gives taken notes, so even an instrument
//! that draws a note's randomness from its id must play the very same samples.

use cantus_core::clip_lanes::{ClipLane, LaneKind};
use cantus_core::model::note_expr::{ExprKind, ExprPoint, NoteExpr};
use cantus_core::notefx::{Arp, NoteEffect, NoteFxId, NoteFxKind};
use cantus_core::notes_from::{NoteTap, NotesFrom};
use cantus_core::*;
use cantus_engine::graph::{compile, NodeRef};
use cantus_engine::inst::{
    self as einst, Controller, InstrumentUnit, NativeUnit, NoteExpression, NoteOn, NoteOut,
    UnitKind,
};
use cantus_engine::*;
use std::sync::{Arc, Mutex};

// What is held when something changes, and what a take is told.
#[path = "notes_from/held.rs"]
mod held;

const SR: f64 = 48_000.0;
/// What a taken note's tag adds to its source's (`graph::feed::fed_tag`).
const FED: u64 = 1 << 62 | 1 << 27;

fn pt(beats: f64, value: f32) -> AutoPoint {
    AutoPoint::new(Ticks((beats * PPQ as f64) as i64), value)
}

fn curve(k: i64) -> NoteExpr {
    let st = |x: f64| ExprKind::Bend.store(x);
    NoteExpr {
        bend: (0..24)
            .map(|i| ExprPoint(i * 30, st(0.05 * ((i + k) % 7) as f64)))
            .collect(),
        pressure: vec![
            ExprPoint(0, ExprKind::Pressure.store(0.1)),
            ExprPoint(500, ExprKind::Pressure.store(0.9)),
        ],
        timbre: Vec::new(),
    }
    .normalised()
}

/// A phrase of overlapping notes over eight beats, with a bend, a pedal and a curve on every
/// other note: everything a clip can tell an instrument.
fn phrase(p: &mut Project) -> Clip {
    let mut c = p.make_clip("Phrase", Ticks::ZERO, Ticks::beats(8));
    for k in 0..16i64 {
        let pitch = [48u8, 60, 64, 67, 72, 55, 59][k as usize % 7];
        let start = Ticks(PPQ * k / 2 + (k % 3) * 7);
        let mut n = p.make_note(start, Ticks::beats(1), pitch, 70 + 3 * k as u8);
        n.release = (k * 7) as u8;
        if k % 2 == 0 {
            n.expr = curve(k).boxed();
        }
        c.notes.push(n);
    }
    c.lanes = vec![
        ClipLane::new(
            LaneKind::PitchBend,
            vec![pt(0.0, 0.5), pt(3.0, 0.8), pt(4.0, 0.5)],
        ),
        ClipLane::new(LaneKind::Cc(64), vec![pt(0.0, 0.0), pt(5.0, 1.0)]),
    ];
    c
}

/// A source playing [`phrase`], and a follower with no notes of its own on `kind`. The follower
/// is **first** in the song: the plan, not the order, makes it hear its source.
fn layered(kind: InstrumentKind) -> Project {
    let mut p = Project::new("notes from");
    p.tempo_bpm = 126.0;
    p.loop_enabled = false;
    let mut layer = p.make_track("Layer");
    layer.instrument = InstrumentSpec::Native(NativeSpec::new(kind));
    let mut source = p.make_track("Source");
    source.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Organ));
    let clip = phrase(&mut p);
    source.clips.push(clip);
    layer.notes_from = Some(NotesFrom::of(source.id));
    p.tracks.push(layer);
    p.tracks.push(source);
    p
}

/// The twin: what the first track takes, written in it.
fn written(p: &Project) -> Project {
    written_past(p, 1)
}

/// [`written`], for notes that come through `tracks` tracks: the tag counts each.
fn written_past(p: &Project, tracks: u64) -> Project {
    let mut q = p.clone();
    let from = q.tracks[0].notes_from.take().expect("a follower");
    let mut clips = q.track(from.track).unwrap().clips.clone();
    for c in &mut clips {
        c.id = ClipId(q.alloc_id());
        c.notes.retain_mut(|n| {
            n.id = NoteId(n.id.0.wrapping_add(FED.wrapping_mul(tracks)));
            match from.pitch(n.pitch) {
                Some(pitch) => {
                    n.pitch = pitch;
                    true
                }
                None => false,
            }
        });
    }
    q.tracks[0].clips = clips;
    q
}

fn snap(p: &Project) -> Arc<Snapshot> {
    Arc::new(Snapshot::compile(p, 1))
}

fn render_at(p: &Project, block: usize) -> Vec<f32> {
    let o = RenderOptions {
        tail_seconds: 0.5,
        end: Some(Ticks::beats(8)),
        block_frames: block,
        ..Default::default()
    };
    render(snap(p), &o).unwrap().samples
}

fn same_bits(a: &[f32], b: &[f32], what: &str) {
    assert_eq!(a.len(), b.len(), "{what}: lengths");
    let differs = |(x, y): (&f32, &f32)| x.to_bits() != y.to_bits();
    if let Some(i) = a.iter().zip(b).position(differs) {
        panic!("{what}: sample {i} differs: {} vs {}", a[i], b[i]);
    }
    assert!(a.iter().any(|x| *x != 0.0), "{what}: silent");
}

const KINDS: [InstrumentKind; 5] = [
    InstrumentKind::Analog,
    InstrumentKind::ElectricPiano,
    InstrumentKind::Fm,
    InstrumentKind::Wavetable,
    InstrumentKind::Bass,
];

#[test]
fn a_follower_plays_what_it_would_play_with_the_notes_written_in_it_to_the_bit() {
    for kind in KINDS {
        let p = layered(kind);
        let twin = render_at(&written(&p), 512);
        let mut alone = p.clone();
        alone.tracks[0].notes_from = None;
        assert_ne!(twin, render_at(&alone, 512), "{kind:?}: the layer is heard");
        for block in [1usize, 37, 512, 4096] {
            let what = format!("{kind:?}, block {block}");
            same_bits(&render_at(&p, block), &twin, &what);
        }
    }
}

#[test]
fn firmus_a_kit_and_a_transposed_layer_play_the_written_notes() {
    let mut p = layered(InstrumentKind::Analog);
    p.tracks[0].instrument = InstrumentSpec::Firmus(Default::default());
    same_bits(&render_at(&p, 333), &render_at(&written(&p), 512), "Firmus");
    // A kit draws its hits from where each note is and from its id.
    p.tracks[0].instrument = InstrumentSpec::Pulsus(PulsusParams::default());
    p.tracks[0].notes_from.as_mut().unwrap().transpose = -24;
    same_bits(&render_at(&p, 333), &render_at(&written(&p), 512), "a kit");
    // Up four octaves: the notes past the top of the keyboard are not played, nor ended.
    p.tracks[0].instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Fm));
    p.tracks[0].notes_from.as_mut().unwrap().transpose = 48;
    p.track_mut(p.tracks[1].id).unwrap().clips[0].notes[3].pitch = 100;
    same_bits(
        &render_at(&p, 333),
        &render_at(&written(&p), 512),
        "up four octaves",
    );
}

#[test]
fn a_chain_of_layers_and_a_mute_at_the_source_change_nothing() {
    let mut p = layered(InstrumentKind::Bass);
    let twin = render_at(&written_past(&p, 2), 512);
    // The source muted: its own sound goes, its notes do not.
    let source = p.tracks[1].id;
    p.track_mut(source).unwrap().muted = true;
    let mut lone = written(&p);
    lone.track_mut(source).unwrap().muted = true;
    same_bits(
        &render_at(&p, 512),
        &render_at(&lone, 512),
        "a muted source",
    );
    p.track_mut(source).unwrap().muted = false;
    // A silent track between them hands everything on.
    let mut middle = p.make_track("Middle");
    middle.notes_from = Some(NotesFrom::of(source));
    middle.muted = true;
    p.tracks[0].notes_from = Some(NotesFrom::of(middle.id));
    p.tracks.push(middle);
    let chained = render_at(&p, 256);
    same_bits(&chained, &twin, "through a track between");
}

fn arp() -> NoteEffect {
    NoteEffect {
        id: NoteFxId(900),
        enabled: true,
        kind: NoteFxKind::Arp(Arp {
            gate: 0.5,
            ..Arp::default()
        }),
    }
}

/// *As written* takes the notes before the source's arpeggio, *after its effects* the steps;
/// and a follower's own arpeggio plays what the same one plays on the notes written in it.
#[test]
fn the_tap_is_before_or_after_the_sources_note_effects_and_the_followers_own_follow_it() {
    let mut p = layered(InstrumentKind::Fm);
    let source = p.tracks[1].id;
    p.track_mut(source).unwrap().note_fx = vec![arp()];
    let with = |tap: NoteTap| {
        let mut q = p.clone();
        q.tracks[0].notes_from.as_mut().unwrap().tap = tap;
        q
    };
    let before = with(NoteTap::Written);
    same_bits(
        &render_at(&before, 100),
        &render_at(&written(&before), 512),
        "as written",
    );
    // After the arpeggio: what the follower would play with the arpeggio itself.
    let after = with(NoteTap::Played);
    let mut own = before.clone();
    own.tracks[0].note_fx = vec![arp()];
    let steps = render_at(&after, 512);
    same_bits(
        &render_at(&after, 64),
        &steps,
        "the steps, at another block",
    );
    same_bits(&render_at(&own, 512), &steps, "the follower's own arpeggio");
    assert_ne!(steps, render_at(&before, 512), "an arpeggio is heard");
}

/// A live song: the engine as the application drives it, in blocks of uneven sizes.
struct Rig {
    engine: EngineHandle,
    p: Processor,
    out: Vec<f32>,
    i: usize,
}

const SIZES: [usize; 7] = [128, 333, 512, 96, 1024, 17, 5];

impl Rig {
    /// Run for a moment before anything plays, as an application's engine has.
    fn new(p: &Project, workers: Option<usize>) -> Self {
        let mut r = Rig::fresh(p, workers);
        r.run(512);
        r.out.clear();
        r.i = 0;
        r
    }

    fn fresh(p: &Project, workers: Option<usize>) -> Self {
        let (engine, mut processor) = EngineHandle::manual(SR);
        if let Some(n) = workers {
            processor.set_workers(Workers::parallel(n));
        }
        let mut r = Rig {
            engine,
            p: processor,
            out: Vec::new(),
            i: 0,
        };
        r.set(p);
        r
    }

    fn set(&mut self, p: &Project) {
        let s = self.engine.compile(p, 1);
        self.engine.set_snapshot(s);
    }

    fn run(&mut self, frames: usize) -> &mut Self {
        let mut left = frames;
        while left > 0 {
            let n = SIZES[self.i % SIZES.len()].min(left);
            self.i += 1;
            left -= n;
            let mut buf = vec![0f32; n * 2];
            self.p.process(&mut buf, 2);
            self.engine.poll();
            self.out.extend_from_slice(&buf);
        }
        self
    }
}

#[test]
fn live_and_on_the_pool_it_plays_what_the_offline_render_plays() {
    let p = layered(InstrumentKind::Analog);
    let offline = render_at(&p, 512);
    let play = |mut r: Rig| {
        r.engine.seek(Ticks::ZERO);
        r.engine.play();
        r.run(offline.len() / 2);
        assert_eq!(r.engine.stats().schedule_conflicts, 0);
        assert_eq!(r.engine.stats().dropped_events, 0);
        r.out
    };
    // What ran before it played has moved on the parts that run free (an organ's wheels): then
    // it is compared with its twin.
    let twin = play(Rig::new(&written(&p), None));
    // A render stops at the song's end and lets it ring; a player plays on.
    let song = (8.0 * 60.0 / p.tempo_bpm * SR) as usize * 2;
    for workers in [None, Some(2), Some(3)] {
        let fresh = play(Rig::fresh(&p, workers));
        same_bits(&fresh[..song], &offline[..song], &format!("{workers:?}"));
        let live = play(Rig::new(&p, workers));
        same_bits(&live, &twin, &format!("{workers:?}, run before"));
    }
}

/// Around a short loop that cuts notes on both sides, through a seek, a stop and a start: as
/// the twin, and silent in the end.
#[test]
fn a_loop_a_seek_and_a_stop_leave_nothing_hanging() {
    let mut p = layered(InstrumentKind::Wavetable);
    p.loop_enabled = true;
    p.loop_region = Some(LoopRegion {
        start: Ticks(PPQ / 3),
        end: Ticks::beats(3),
    });
    let play = |p: &Project| {
        let mut r = Rig::new(p, None);
        r.engine.play();
        r.run(200_000);
        r.engine.seek(Ticks::beats(5));
        r.run(50_000);
        r.engine.stop();
        r.run(30_000);
        r.engine.play();
        r.run(40_000);
        r.engine.stop();
        r.run(480_000);
        r.out
    };
    let a = play(&p);
    same_bits(&a, &play(&written(&p)), "loop, seek, stop");
    let end = &a[a.len() - 2_000..];
    assert!(end.iter().all(|x| *x == 0.0), "something still sounds");
}

// ---- What a unit is told --------------------------------------------------------------------

type Told = Arc<Mutex<Vec<(u64, String)>>>;

/// An instrument that writes down what it is told and where, and may send notes out of every
/// block.
#[derive(Debug)]
struct Ear {
    told: Told,
    at: u64,
    /// Notes it makes: `(sample, note)`, sent out of the block that holds them.
    makes: Vec<(u64, NoteOut)>,
    out: Vec<NoteOut>,
    wanted: bool,
    offsets: bool,
}

impl Ear {
    fn tell(&self, s: String) {
        self.told.lock().unwrap().push((self.at, s));
    }
}

impl InstrumentUnit for Ear {
    fn configure(&mut self, _: &NativeSpec, _: &einst::Assets) {}
    fn note_on(&mut self, n: NoteOn) {
        self.tell(format!("on {} {:.2} ch{}", n.key, n.velocity, n.channel));
    }
    fn note_off(&mut self, key: u8, _: u64, _: f32) {
        self.tell(format!("off {key}"));
    }
    fn expression_at(&mut self, _: u64, e: NoteExpression, v: f32, offset: u32) {
        let at = self.at + u64::from(offset);
        self.told
            .lock()
            .unwrap()
            .push((at, format!("{e:?} {v:.4}")));
    }
    fn expression(&mut self, id: u64, e: NoteExpression, v: f32) {
        self.expression_at(id, e, v, 0);
    }
    fn expression_offsets(&self) -> bool {
        self.offsets
    }
    fn controller(&mut self, c: Controller, v: f32) {
        self.tell(format!("{c:?} {v:.3}"));
    }
    fn program(&mut self, p: u8) {
        self.tell(format!("program {p}"));
    }
    fn all_notes_off(&mut self) {
        self.tell("all off".into());
    }
    fn reset(&mut self) {}
    fn want_note_outs(&mut self, on: bool) {
        self.wanted = on;
    }
    fn note_outs(&self) -> &[NoteOut] {
        &self.out
    }
    fn clear_note_outs(&mut self) {
        self.out.clear();
    }
    fn process(&mut self, l: &mut [f32], _: &mut [f32]) -> bool {
        let end = self.at + l.len() as u64;
        for (at, o) in self.makes.iter().filter(|_| self.wanted) {
            if (self.at..end).contains(at) {
                let offset = (*at - self.at) as u32;
                self.out.push(match *o {
                    NoteOut::Note {
                        on,
                        key,
                        velocity,
                        release,
                        id,
                        ..
                    } => NoteOut::Note {
                        offset,
                        on,
                        key,
                        velocity,
                        release,
                        id,
                    },
                    NoteOut::Expression {
                        id,
                        expression,
                        value,
                        ..
                    } => NoteOut::Expression {
                        offset,
                        id,
                        expression,
                        value,
                    },
                    NoteOut::Control {
                        controller, value, ..
                    } => NoteOut::Control {
                        offset,
                        controller,
                        value,
                    },
                });
            }
        }
        self.at = end;
        false
    }
    fn active_voices(&self) -> usize {
        0
    }
}

/// A song whose every track is an [`Ear`]; what each was told, by track.
struct Ears {
    rig: Rig,
    /// The song it plays.
    song: Project,
    told: Vec<Told>,
}

impl Ears {
    fn new(p: &Project, makes: &[(usize, Vec<(u64, NoteOut)>)], offsets: bool) -> Self {
        let mut p = p.clone();
        for t in &mut p.tracks {
            t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Fm));
        }
        let mut rig = Rig::new(&p, None);
        let mut told = Vec::new();
        for (i, t) in p.tracks.iter().enumerate() {
            let log: Told = Default::default();
            told.push(log.clone());
            let makes = makes
                .iter()
                .find(|m| m.0 == i)
                .map_or(Vec::new(), |m| m.1.clone());
            rig.engine.replace_instrument(NativeUnit {
                track: t.id,
                kind: UnitKind::Native(InstrumentKind::Fm),
                serial: 1_000_000 + i as u64,
                unit: Box::new(Ear {
                    told: log,
                    at: 0,
                    makes,
                    out: Vec::with_capacity(64),
                    wanted: false,
                    offsets,
                }),
                automation: Default::default(),
            });
        }
        rig.set(&p);
        rig.run(128);
        Ears { rig, song: p, told }
    }

    fn take(&self, track: usize) -> Vec<(u64, String)> {
        std::mem::take(&mut *self.told[track].lock().unwrap())
    }

    fn clear(&self) {
        for t in &self.told {
            t.lock().unwrap().clear();
        }
    }

    fn midi(&mut self, status: u8, data1: u8, data2: u8) {
        self.rig.engine.send(EngineMessage::Midi(MidiEvent {
            status,
            data1,
            data2,
        }));
    }
}

/// Everything the source's unit is told, its follower's is: on the same sample, in the same
/// order — notes, pedal, bend, expression — whether the follower's takes offsets or not.
#[test]
fn the_followers_unit_is_told_all_the_sources_is_on_the_same_sample() {
    let p = layered(InstrumentKind::Fm);
    for offsets in [false, true] {
        let mut e = Ears::new(&p, &[], offsets);
        e.clear();
        e.rig.engine.play();
        e.rig.run(230_000);
        e.rig.engine.stop();
        e.rig.run(4_000);
        let by_time = |mut v: Vec<(u64, String)>| {
            v.sort();
            v
        };
        let (layer, source) = (by_time(e.take(0)), by_time(e.take(1)));
        assert!(source.len() > 200, "{}", source.len());
        assert_eq!(layer, source, "offsets {offsets}");
    }
}

/// The keyboard on the source, stopped and playing: its keys, pedal, wheel, pressure and
/// program reach the follower on the same sample; a key off ends both.
#[test]
fn the_keyboard_plays_the_layer_with_its_source() {
    let mut p = layered(InstrumentKind::Fm);
    p.track_mut(p.tracks[1].id).unwrap().clips.clear();
    let mut e = Ears::new(&p, &[], false);
    let source = p.tracks[1].id;
    e.rig.engine.set_live_track(Some(source));
    for playing in [false, true] {
        if playing {
            e.rig.engine.play();
            e.rig.run(700);
        }
        e.clear();
        e.midi(0x90, 60, 100);
        e.midi(0xB0, 64, 127);
        e.rig.run(400);
        e.midi(0xA0, 60, 90);
        e.midi(0xE0, 0, 80);
        e.midi(0xD0, 64, 0);
        e.midi(0xC0, 5, 0);
        e.rig.run(400);
        e.midi(0x80, 60, 30);
        e.midi(0xB0, 64, 0);
        e.rig.run(400);
        e.midi(0xB0, 123, 0);
        e.rig.run(400);
        let (layer, source) = (e.take(0), e.take(1));
        assert_eq!(layer, source, "playing {playing}");
        for what in [
            "on 60",
            "off 60",
            "Sustain 1",
            "Pressure",
            "program 5",
            "all off",
        ] {
            let n = layer.iter().filter(|t| t.1.starts_with(what)).count();
            assert!(n >= 1, "{what}: {layer:?}");
        }
    }
}

/// With the layer armed beside its source — or played itself while its source echoes it — each
/// key sounds in each track once.
#[test]
fn a_key_sounds_once_in_each_track_however_they_are_armed() {
    let mut p = layered(InstrumentKind::Fm);
    p.track_mut(p.tracks[1].id).unwrap().clips.clear();
    let (layer, source) = (p.tracks[0].id, p.tracks[1].id);
    for (live, echo) in [(source, layer), (layer, source)] {
        let mut e = Ears::new(&p, &[], false);
        e.rig.engine.set_live_track(Some(live));
        e.rig.engine.set_live_echo(&[echo]);
        e.rig.run(64);
        e.clear();
        e.rig.engine.note_on(live, 62, 100);
        e.rig.run(300);
        e.rig.engine.note_off(live, 62);
        e.rig.run(300);
        for t in 0..2 {
            let told: Vec<String> = e.take(t).into_iter().map(|t| t.1).collect();
            assert_eq!(
                told,
                ["on 62 0.79 ch0", "off 62"],
                "track {t}, live {live:?}"
            );
        }
    }
    // The layer played alone is played alone: its source hears nothing.
    let mut e = Ears::new(&p, &[], false);
    e.rig.engine.set_live_track(Some(layer));
    e.rig.run(64);
    e.clear();
    e.rig.engine.note_on(layer, 62, 100);
    e.rig.run(300);
    assert_eq!(e.take(0).len(), 1);
    assert_eq!(e.take(1).len(), 0);
}

/// What a plug-in makes reaches the track that takes it, where in the block it made it — and
/// nothing it was given does.
#[test]
fn a_plug_ins_own_notes_reach_the_track_that_takes_them_on_their_samples() {
    let mut p = layered(InstrumentKind::Fm);
    // A source with no plug-in gives what it plays (`Project::notes_source`): the tap is set on
    // the snapshot, as a hosted source's is.
    p.track_mut(p.tracks[1].id).unwrap().clips[0]
        .notes
        .truncate(1);
    let note = |on, key, id| NoteOut::Note {
        offset: 0,
        on,
        key,
        velocity: 90,
        release: 0,
        id,
    };
    let bend = NoteOut::Control {
        offset: 0,
        controller: Controller::PitchBend,
        value: 1.0,
    };
    let makes = vec![
        (1_000, note(true, 70, 1)),
        (1_777, bend),
        (3_001, note(false, 70, 1)),
        (3_001, note(true, 71, 2)),
        (9_000, note(false, 71, 2)),
    ];
    // Another track takes what the source plays, its curve told ahead of its samples: that
    // holds back nothing of what the plug-in makes.
    let mut other = p.make_track("Other");
    other.notes_from = Some(NotesFrom::of(p.tracks[1].id));
    p.tracks.push(other);
    let mut e = Ears::new(&p, &[(1, makes)], true);
    let mut s = (*e.rig.engine.compile(&e.song, 2)).clone();
    s.tracks[0].notes_from.as_mut().unwrap().tap = NoteTap::Generated;
    e.rig.engine.set_snapshot(Arc::new(s));
    e.clear();
    e.rig.engine.play();
    e.rig.run(12_000);
    let told: Vec<(u64, String)> = e
        .take(0)
        .into_iter()
        .filter(|t| !t.1.starts_with("all") && !t.1.starts_with("Sustain"))
        .collect();
    let want = [
        (1_000, "on 70 0.71 ch0"),
        (1_777, "PitchBend 1.000"),
        (3_001, "off 70"),
        (3_001, "on 71 0.71 ch0"),
        (9_000, "off 71"),
    ];
    assert_eq!(told, want.map(|(at, s)| (at, s.to_string())));
    let bends = e
        .take(2)
        .iter()
        .filter(|t| t.1.starts_with("Tuning"))
        .count();
    assert!(bends > 10, "{bends}");
}

/// Taking notes from elsewhere, or from nobody, lets go of what it held of them.
#[test]
fn changing_the_source_lets_go_of_what_was_held() {
    let p = layered(InstrumentKind::Fm);
    let mut e = Ears::new(&p, &[], false);
    e.rig.engine.play();
    e.rig.run(10_000);
    let mut changed = [p.clone(), p.clone(), p.clone()];
    changed[0].tracks[0].notes_from = None;
    changed[1].tracks[0].notes_from.as_mut().unwrap().transpose = 7;
    changed[2].tracks[0].notes_from.as_mut().unwrap().tap = NoteTap::Written;
    for (k, q) in changed.iter().enumerate() {
        e.rig.run(25_000);
        e.rig.set(q);
        // No note begins in this moment.
        e.rig.run(64);
        let told = e.take(0);
        let ends = told.iter().filter(|t| t.1.starts_with("off")).count();
        let starts = told.iter().filter(|t| t.1.starts_with("on")).count();
        assert!(starts > 0 && ends >= starts, "{k}: {told:?}");
        e.rig.set(&p);
        e.clear();
    }
    // The same again changes nothing.
    e.clear();
    e.rig.set(&p);
    e.rig.run(64);
    assert!(!e.take(0).iter().any(|t| t.1 == "all off"));
}

/// An armed follower is reported what it receives while the song is recorded: a clip's notes at
/// their own ticks, transposed as it plays them, and the keyboard's where they were heard.
#[test]
fn an_armed_follower_reports_the_notes_it_receives() {
    let mut p = layered(InstrumentKind::Fm);
    p.tracks[0].notes_from.as_mut().unwrap().transpose = 12;
    p.tracks[0].armed = true;
    let (layer, source) = (p.tracks[0].id, p.tracks[1].id);
    let mut e = Ears::new(&p, &[], false);
    e.rig.engine.set_live_track(Some(source));
    e.rig.engine.play();
    e.rig.engine.set_recording(true);
    e.rig.run(100_000);
    e.rig.engine.note_on(source, 40, 99);
    e.rig.run(2_000);
    e.rig.engine.note_off(source, 40);
    e.rig.run(2_000);
    let keys = e.rig.engine.take_note_inputs();
    let (took, _) = e.rig.engine.take_received();
    let took: Vec<NoteInput> = took.into_iter().map(|n| n.what).collect();
    assert_eq!(keys.len(), 2, "the keyboard, as ever: {keys:?}");
    assert!(keys.iter().all(|n| (n.track, n.pitch) == (source, 40)));
    assert!(took.iter().all(|n| n.track == layer));
    let received = took.iter().filter(|n| n.pitch == 52).count();
    assert_eq!(received, 2, "the keyboard, received");
    // The clip's starts, by the second at 126 BPM the song reached.
    let reached = e.rig.engine.engine_position();
    let want: Vec<(i64, u8)> = p.tracks[1].clips[0]
        .notes
        .iter()
        .filter(|n| n.start < reached)
        .map(|n| (n.start.0, n.pitch + 12))
        .collect();
    let got: Vec<(i64, u8)> = took
        .iter()
        .filter(|n| n.velocity > 0 && n.pitch != 52)
        .map(|n| (n.tick.0, n.pitch))
        .collect();
    assert!(want.len() > 5);
    assert_eq!(got, want);
    // Not recording, or not armed: nothing.
    e.rig.engine.set_recording(false);
    e.rig.run(20_000);
    assert!(e.rig.engine.take_received().0.is_empty());
}

/// A track only for its notes: following a source frozen on its own, whose render plays in its
/// place, changes nothing of what it hears.
#[test]
fn the_plan_runs_a_follower_after_its_source_and_an_insert_hears_the_track_it_names() {
    let mut p = layered(InstrumentKind::Fm);
    // The source's instrument hears a strip (ADR 0154), so it runs after that strip — and its
    // follower, first in the song, after it.
    let mut key = p.make_track("Key");
    let key_strip = p.make_strip("Key");
    key.strip = Some(key_strip.id);
    p.strips.push(key_strip.clone());
    let source = p.tracks[1].id;
    {
        let t = p.track_mut(source).unwrap();
        t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Resonator));
        t.sidechain = Some(key_strip.id);
    }
    // And an insert that hears the key track: by its node, wherever the plan put it.
    let listens = p.make_strip("Listens");
    let mut slot = p.make_effect(EffectKind::Gate);
    slot.midi_from = Some(key.id);
    let mut listens = listens;
    listens.effects.push(slot);
    p.strips.push(listens.clone());
    p.tracks.push(key);
    let s = Snapshot::compile(&p, 1);
    let plan = compile(&s);
    let node = |id: TrackId| plan.track_node(s.tracks.iter().position(|t| t.id == id).unwrap());
    let (layer, key) = (p.tracks[0].id, p.tracks[2].id);
    assert!(node(source) < node(layer));
    assert!(plan
        .successors(node(source))
        .contains(&(node(layer) as u32)));
    let strip = plan
        .nodes()
        .iter()
        .position(|n| matches!(n, NodeRef::Strip(i) if s.strips[*i as usize].id == listens.id))
        .unwrap();
    assert!(
        plan.successors(node(key)).contains(&(strip as u32)),
        "the insert waits for the track it hears"
    );
}

/// A song in which nobody follows holds no feed; one that does holds one a source, and gives it
/// back.
#[test]
fn only_a_followed_track_holds_a_feed() {
    let mut p = layered(InstrumentKind::Fm);
    let mut none = p.clone();
    none.tracks[0].notes_from = None;
    let mut r = Rig::new(&none, None);
    assert_eq!(r.p.parts_held().feeds, 0);
    r.set(&p);
    r.run(2_000);
    assert_eq!(r.p.parts_held().feeds, 1);
    // A second follower takes the same one.
    let mut more = p.make_track("More");
    more.notes_from = p.tracks[0].notes_from;
    p.tracks.push(more);
    r.set(&p);
    r.run(2_000);
    assert_eq!(r.p.parts_held().feeds, 1);
    assert_eq!(r.engine.stats().dropped_events, 0);
}
