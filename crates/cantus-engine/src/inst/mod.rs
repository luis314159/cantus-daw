//! The instrument contract on the engine side (ADR 0023): one [`InstrumentUnit`] per native
//! instrument, in a module of its own, so an instrument is owned by its files and the
//! processor never learns its name. The twin of `crate::fx` for effects.
//!
//! A unit is built off the audio thread ([`make`]), delivered in an
//! [`EngineMessage::AddInstrument`](crate::EngineMessage::AddInstrument) *before* the
//! snapshot that needs it, and handed back as garbage when the track stops hosting it.
//! Every method is called on the audio thread and must not allocate, lock, block or panic
//! (ADR 0005).
//!
//! **Timing.** The processor splits each block at event times, so a note arrives *between*
//! calls to [`InstrumentUnit::process`]: a note-on is sample-accurate without an offset,
//! and a unit never sees a block longer than `MAX_BLOCK_FRAMES`.
//!
//! **Notes** carry an id (the clip note's id, or a live-input tag) so a note-off, a choke
//! or a per-note expression addresses one voice even when two notes share a key — CLAP's
//! note id and VST3's note id map onto it one to one.

use cantus_core::{
    ExternalPlugin, InstrumentKind, InstrumentSpec, NativeSpec, SampleData, TrackId,
};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

pub mod analog;
pub mod arcus; // r42:contract (ADR 0157): the bowed string's unit — arcus
pub mod bass;
pub mod calamus; // r51:sax (ADR 0193): the saxophone's unit
pub mod chorda;
pub mod dancer;
pub mod epiano;
pub mod expr_play;
pub mod fides; // r41:contract (ADR 0150): the resonator instrument's unit — fides
pub mod fm;
pub mod mpe;
pub mod organ;
pub mod sampler;
pub mod stream;
pub mod stream_cache;
pub mod tympanum; // r40:p3 (ADR 0124): the acoustic drummer's unit — tymp-engine
#[path = "tympanum_bake.rs"]
pub mod tympanum_bake; // r43:tympanum — a piece baked: its own freeze (BACKLOG §4c.3)
#[path = "tympanum_bake_disk.rs"]
pub mod tympanum_bake_disk; // r43:tympanum — and kept between sessions (§4c.3 item 1)
#[path = "tympanum_hybrid.rs"]
pub mod tympanum_hybrid; // r40:drums-hyb (ADR 0124 amended): the hybrid voice's residuals
pub mod wavetable;

/// Numbers an instrument reports to its editor each block: voices, envelope stages, the
/// modulation a knob is receiving — whatever its display animates. Their meaning is the
/// instrument's own; they travel in `Meters::inst` for the track whose editor is open.
pub const TELEMETRY_LEN: usize = crate::fx::TELEMETRY_LEN;
pub type Telemetry = [f32; TELEMETRY_LEN];

/// Decoded audio for the asset keys of a [`NativeSpec`] (`NativeSpec::assets`), as
/// `(key, audio)` in key order. `None` is a file that could not be read: its sound is
/// silence, never an error on the audio thread.
pub type Assets = [(String, Option<Arc<SampleData>>)];

/// Find one asset by key.
pub fn asset<'a>(assets: &'a Assets, key: &str) -> Option<&'a Arc<SampleData>> {
    assets
        .iter()
        .find(|(k, _)| k == key)
        .and_then(|(_, a)| a.as_ref())
}

/// A note starting.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct NoteOn {
    pub key: u8,
    /// 0 < velocity ≤ 1. A clip's 1…127 arrives as `v / 127`.
    pub velocity: f32,
    /// Stable for the note's life: note-offs, chokes and expressions name it.
    pub id: u64,
    /// MIDI channel 0…15 (MPE: one note per channel).
    pub channel: u8,
}

impl NoteOn {
    /// The MIDI velocity this came from, 1…127 (for engines written against MIDI).
    pub fn velocity_u8(&self) -> u8 {
        (self.velocity * 127.0).round().clamp(1.0, 127.0) as u8
    }
}

/// A per-note expression — the intersection of CLAP's and VST3's, which is also
/// `cantus_host::NoteExpression`, so a hosted instrument and a native one read the same
/// stream.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum NoteExpression {
    /// Semitones from the note's key (MPE pitch bend, CLAP tuning).
    Tuning,
    /// 0…1 (poly aftertouch, MPE pressure).
    Pressure,
    /// 0…1 (MPE slide / CC74, CLAP brightness).
    Brightness,
    /// −1…1.
    Pan,
    /// Linear gain 0…4.
    Volume,
    /// 0…1.
    Vibrato,
    /// 0…1.
    Expression,
}

/// A channel-wide controller.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Controller {
    /// Semitones (the instrument's own bend range is its business; this is already scaled
    /// to ±2 by the processor for plain MIDI).
    PitchBend,
    /// 0…1.
    ModWheel,
    /// 0 up, 1 down; values between are half-pedalling.
    Sustain,
    /// 0…1 channel pressure.
    Pressure,
    /// 0…1 (CC11).
    Expression,
    /// Any other CC, 0…1, by number.
    Cc(u8),
}

/// r50:notes — what a hosted plug-in sends out of a segment (ADR 0191): the notes and the
/// controllers an arpeggiator, a sequencer or a chord generator makes, `offset` samples into
/// the segment just rendered.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum NoteOut {
    Note {
        offset: u32,
        on: bool,
        key: u8,
        /// A start's velocity, 1…127.
        velocity: u8,
        /// An end's release velocity, 0…127.
        release: u8,
        /// Pairs an end with its start.
        id: u64,
    },
    /// A value for the sounding note `id`.
    Expression {
        offset: u32,
        id: u64,
        expression: NoteExpression,
        value: f32,
    },
    Control {
        offset: u32,
        controller: Controller,
        value: f32,
    },
}

impl NoteOut {
    pub fn offset(&self) -> u32 {
        match *self {
            NoteOut::Note { offset, .. }
            | NoteOut::Expression { offset, .. }
            | NoteOut::Control { offset, .. } => offset,
        }
    }
}

pub trait InstrumentUnit: Send + std::fmt::Debug {
    /// A copy of this unit with all its state, to resume a render from (a range render's
    /// checkpoint, round 34, ADR 0083). `None`: its state cannot be copied (a hosted
    /// plug-in, a voice streaming from disk) and the range render pre-rolls instead.
    fn fork(&self) -> Option<Box<dyn InstrumentUnit>> {
        None
    } // r34:listen
    /// New parameter values and assets. Called on the audio thread with each snapshot:
    /// read the spec, set the DSP, never allocate. Changes should glide where a jump
    /// would click.
    fn configure(&mut self, spec: &NativeSpec, assets: &Assets);
    /// fix-e — the automation moved only `keys` (each in `spec`, the rest as the last
    /// configure saw it): a unit that can set those alone, cheaply, does so and returns
    /// true — **the very state [`Self::configure`] would reach**, to the bit. On the audio
    /// thread at every control point a lane moves, so a full configure (every file, zone
    /// or path walked) is kept for keys that change what the unit is. Default: false (the
    /// caller configures).
    fn configure_keys(&mut self, spec: &NativeSpec, assets: &Assets, keys: &[String]) -> bool {
        let _ = (spec, assets, keys);
        false
    }
    fn note_on(&mut self, note: NoteOn);
    /// A note from a clip, with its ordinal: how many note-ons of its pitch come before it
    /// on the track (`NoteEvent::ordinal`), so an instrument that cycles (a sampler's round
    /// robin) cycles the same way from any start. Default: [`Self::note_on`].
    fn note_on_seq(&mut self, note: NoteOn, ordinal: u32) {
        let _ = ordinal;
        self.note_on(note);
    }
    /// Release the note with this id (or, for id-less input, the key).
    fn note_off(&mut self, key: u8, id: u64, velocity: f32);
    /// Stop the note at once, as a choke group does. Defaults to a release.
    fn choke(&mut self, key: u8, id: u64) {
        self.note_off(key, id, 0.0);
    }
    fn expression(&mut self, _id: u64, _expression: NoteExpression, _value: f32) {}
    /// A per-note expression `offset` samples into the next `process` call (ADR 0080), for a
    /// unit whose [`Self::expression_offsets`] is true; the default (never called otherwise)
    /// is [`Self::expression`].
    fn expression_at(&mut self, id: u64, expression: NoteExpression, value: f32, offset: u32) {
        let _ = offset;
        self.expression(id, expression, value);
    }
    /// Whether the track should hand this unit a segment's expression ahead, each value with
    /// its sample offset ([`Self::expression_at`]), instead of splitting the segment at every
    /// value (ADR 0080): a hosted plug-in, whose block a moving bend would otherwise cut every
    /// few milliseconds. Default `false`.
    fn expression_offsets(&self) -> bool {
        false
    }
    fn controller(&mut self, _controller: Controller, _value: f32) {}
    /// r42:contract — the track's tuning (ADR 0155): the semitones each key sits from 12-TET
    /// at A440, added where the unit's key first becomes a pitch (`docs/round42/pitch-map.md`).
    /// Called on the audio thread after [`Self::configure`] with each snapshot, and each block
    /// for a track that follows the MTS-ESP master; never allocate. At
    /// [`TuningTable::EQUAL`](cantus_core::tuning::TuningTable::EQUAL) the unit's output is
    /// unchanged to the bit. Default: nothing (an unpitched unit).
    fn set_tuning(&mut self, table: &cantus_core::tuning::TuningTable) {
        let _ = table;
    }
    /// r42:contract — how the note `id` that starts next is played (ADR 0158): its
    /// articulation and bow, handed just before its [`Self::note_on`]. A note without one
    /// gets no call. Default: nothing (the unit decides).
    fn note_art(&mut self, id: u64, art: cantus_core::note_art::NoteArt) {
        let _ = (id, art);
    }
    /// r45:roll — the techniques of the note `id` that starts next (ADR 0170): handed just
    /// before its [`Self::note_on`], on the audio thread (`NoteTech` is `Copy`: never
    /// allocate). A note without one gets no call. The default hands the bowed view —
    /// the articulation and bow of ADR 0158, when the note holds one of the seven — to
    /// [`Self::note_art`], exactly as before round 45; an instrument that plays more
    /// techniques (Arcus, Exemplar's plucked strings — ADR 0171) reads them here.
    fn note_tech(&mut self, id: u64, tech: cantus_core::play_profile::NoteTech) {
        if let Some(a) = tech.art() {
            self.note_art(id, a);
        }
    }
    /// r48:motor — the pan (−1…1) and the fine pitch (semitones, −1…1) of the note `id` that
    /// starts next (ADR 0188), handed just before its [`Self::note_on`] on the audio thread;
    /// a note with neither gets no call. `false` — the default — says the unit does not take
    /// them here: the note is then given them as its expression (tuning, pan) right after
    /// its note-on.
    fn note_step(&mut self, id: u64, pan: f32, fine: f32) -> bool {
        let _ = (id, pan, fine);
        false
    }
    /// r48:motor — whether it plays one voice, which goes back to a note still held when the
    /// one over it is let go: the track then gives it that note's pan and fine pitch again
    /// (ADR 0188). Only a unit that takes them as expression is asked.
    fn one_voice(&self) -> bool {
        false
    }
    /// r42 arcus-classical — the look-ahead a player needs (ADR 0166): the clip's note `id`
    /// that starts next is `len` frames long, and the next note on the track starts `next`
    /// frames after its end (negative: before it ends; `None`: none within
    /// `processor::LOOK_AHEAD` events). Handed just before its note-on, after
    /// [`Self::note_art`], on playback — offline and in real time alike (read from the
    /// snapshot's sorted events: no latency, no allocation); a live note or one out of the
    /// note effects gets no call. Default: nothing.
    fn note_len(&mut self, id: u64, len: u32, next: Option<i32>) {
        let _ = (id, len, next);
    }
    /// r50:notes — whether a track takes what this unit sends out as notes
    /// ([`Self::note_outs`], ADR 0191): told with each snapshot. Default: nothing (a native
    /// instrument sends none).
    fn want_note_outs(&mut self, on: bool) {
        let _ = on;
    }
    /// r50:notes — what it sent out of the last `process` call, in time order; kept while
    /// [`Self::want_note_outs`] says somebody takes it. Read on the audio thread: never
    /// allocate.
    fn note_outs(&self) -> &[NoteOut] {
        &[]
    }
    fn clear_note_outs(&mut self) {}
    /// A program change from live MIDI (round 29, ADR 0062): a hosted instrument hears it
    /// as MIDI; a native one has no programs. Default: nothing.
    fn program(&mut self, _program: u8) {}
    /// Release every voice (transport stop, a seek, loop wrap — ADR 0028). Tails may ring,
    /// so a play started again at once begins over what the last one released.
    fn all_notes_off(&mut self);
    /// Silence at once and forget every tail (panic, the instrument switched, frozen or
    /// thawed, a slot taken by another track). A seek releases; it does not reset.
    fn reset(&mut self);
    /// fx/final — the playhead jumped (a start, a seek, a loop's wrap): every value the
    /// last [`Self::configure`] set is taken at once, with no glide from where it was, so a
    /// render that starts mid-song is the whole render from there. Voices, tails and
    /// envelopes are kept. No allocation. Default: nothing glides.
    fn snap(&mut self) {}
    /// fx/final — playback starts from stop (or a sync start): an instrument that sounds no
    /// voice ([`Self::active_voices`] 0) snaps ([`Self::snap`]), so a unit configured again
    /// since it last ran — a song replaced, the same track id kept — does not glide from the
    /// old settings into its first note, where a render's new unit takes them at once. A
    /// unit sounding a voice keeps its glide. No allocation.
    fn snap_idle(&mut self) {
        if self.active_voices() == 0 {
            self.snap();
        }
    }
    /// Render one segment **added** into `left`/`right` (the caller zeroes them). Returns
    /// whether anything was written; `false` lets the processor skip an idle track, so it
    /// must only be `false` when the output is exactly zero.
    fn process(&mut self, left: &mut [f32], right: &mut [f32]) -> bool;
    /// [`Self::process`] with a way to run the unit's voices on the pool's other threads
    /// (ADR 0038). **The same bits as `process`**, whatever `par` does — each voice into
    /// its own lane, the lanes summed in voice order. Default: `process`.
    fn process_par(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        par: &dyn cantus_dsp::par::Parallel,
    ) -> bool {
        let _ = par;
        self.process(left, right)
    }
    /// r41:fides-input — [`Self::process_par`] for a unit whose track is keyed from a strip
    /// (ADR 0154): `input`, mono and as long as the call, is that strip's post-fader output
    /// this segment. The same rules as `process`. Called only for a kind that takes a
    /// sidechain (`InstrumentKind::takes_sidechain`); the default ignores it.
    fn process_input(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        input: &[f32],
        par: &dyn cantus_dsp::par::Parallel,
    ) -> bool {
        let _ = input;
        self.process_par(left, right, par)
    }
    // ---- Round 37 (ADR 0100): instruments with several outputs. // r37:drums

    /// [`Self::process`] for a unit that plays into more than its track's strip (an
    /// Exemplar kit's microphones, the next user of Pulsus III's contract): its main output
    /// **added** into `left`/`right` as `process` does, and each other output `k ≥ 1`
    /// handed to `out(k, offset, left, right)` — `offset` frames into this call, any number
    /// of calls per output, each adding — which the engine sends through that output's
    /// strip. Called instead of `process` only when the track's spec names outputs
    /// (`InstrumentSpec::output_strips`); returns what `process` returns for the main
    /// output. The same rules as `process`: no allocation, the same bits at any split.
    /// Default: everything on the main output.
    fn process_buses(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        out: &mut cantus_dsp::pulsus::BusOut<'_>,
    ) -> bool {
        let _ = out;
        self.process(left, right)
    }
    /// Whether the unit's [`Self::process_par`] can split its voices, so the pool should not
    /// hold a block on one thread because this unit is most of it (when the unit is quiet
    /// the adaptive rule does that anyway). Default `false`.
    fn splits_voices(&self) -> bool {
        false
    }
    /// True when the unit is **at rest** (ADR 0031 §5.1). Exactly:
    ///
    /// 1. with no note, expression or controller arriving, `process` writes nothing
    ///    (returns `false`) and leaves it at rest;
    /// 2. **suspension is exact**: skipping those calls — telling the unit with
    ///    [`skip`](Self::skip) — changes no sample of what follows, whatever is played and
    ///    whatever parameter changes come next;
    /// 3. **it is as good as new**: it renders exactly what a freshly reset unit with the same
    ///    configuration renders (that unit skipped as far as this one has run) for anything
    ///    played, as long as the parameters stay as they are.
    ///
    /// Stricter than [`Self::process`] returning `false`: a unit can be silent with a
    /// filter still ringing below the flush threshold, a glide in flight, a held
    /// controller or a free-running LFO whose phase would differ after a skip — none of
    /// those is at rest. Cheap: the engine may ask once per block. Default `false`.
    /// Checked for every native kind by the twin tests (`tests/inst_contract.rs`).
    fn at_rest(&self) -> bool {
        false
    }
    /// The engine did not call `process` for `frames` samples because the unit was
    /// [at rest](Self::at_rest) and nothing arrived: advance whatever counts samples,
    /// exactly as processing would have. Cheap, no allocation. Called only while at rest (a
    /// new unit is, when its kind can rest); it stays at rest. Default: nothing counts.
    fn skip(&mut self, frames: usize) {
        let _ = frames;
    }
    fn active_voices(&self) -> usize;
    /// Samples of delay between a note and its sound, for delay compensation.
    fn latency(&self) -> usize {
        0
    }
    /// What the editor draws, refreshed each block.
    fn telemetry(&self) -> Telemetry {
        [0.0; TELEMETRY_LEN]
    }

    // ---- Additions (round 20, ADR 0028), each with a default, so a native unit is
    // ---- unchanged. A hosted CLAP/VST3 instrument (`cantus_host`) uses all of them.

    /// The values of a hosted instrument's spec ([`InstrumentSpec::External`]), with each
    /// snapshot, in place of [`Self::configure`]. Audio thread, no allocation.
    fn configure_hosted(&mut self, _plugin: &ExternalPlugin) {}
    /// Where the song is, before each segment is processed (tempo, position, loop).
    fn set_position(&mut self, _position: &crate::fx::SongPosition) {}
    /// A hosted instrument's parameter driven by automation or modulators (ADR 0057),
    /// `offset` samples into the next `process` call: [`crate::fx::FxUnit::automate`]'s
    /// twin. Default: ignored.
    fn automate(&mut self, _offset: usize, _id: u32, _value: crate::fx::HostedValue) {}
    /// [`crate::fx::FxUnit::automation_replanned`]'s twin.
    fn automation_replanned(&mut self) {}
    /// Changes for a hosted plug-in that found no room on the way since the last time
    /// this was asked (counted in `EngineStats::dropped_events`). Default: none.
    fn take_dropped(&mut self) -> u64 {
        0
    }
    /// What the instrument's own editor did during the last `process` (a hosted plug-in's
    /// window): gestures and values for the host to record as commands.
    fn param_events(&self) -> &[crate::fx::FxParamEvent] {
        &[]
    }
    fn clear_param_events(&mut self) {}
    /// It will not be processed again: called on the audio thread before the unit is
    /// handed back (a hosted plug-in stops processing here, as its standard asks).
    fn stop(&mut self) {}

    // ---- Round 26 (ADR 0050): streaming from disk.

    /// An offline render (export, stems): wait for whatever is read from disk rather than
    /// fade it out, so offline = real time. Called before the unit is sent.
    fn set_offline(&mut self, _offline: bool) {}
    /// Voices that ended early since the last call because their sample's next block was
    /// not read in time (real time only); the engine counts them in
    /// `EngineStats::stream_late`.
    fn take_late_reads(&mut self) -> u32 {
        0
    }

    /// Notes that played only the start of a streamed sample — read faster than streaming
    /// serves (third review #9) — since the last call; `EngineStats::stream_cut`. The same
    /// offline and in real time, never late.
    fn take_cut_notes(&mut self) -> u32 {
        0
    }

    /// Times its voices woke the stream reader (a counted non-blocking system call on the
    /// audio thread: ADR 0050 §4) since the last call; `EngineStats::stream_wakes`.
    fn take_stream_wakes(&mut self) -> u32 {
        0
    }

    // ---- Round 35 (ADR 0087): what a dancer tells the screen.

    /// The feed a dancer's unit publishes its frames into (`crate::dance`), taken off the
    /// audio thread before the unit is sent — the interface reads it, a video export reads
    /// its timeline. `None` for every unit that draws nothing.
    fn dance_feed(&self) -> Option<Arc<crate::dance::DanceFeed>> {
        None
    }
}

/// What a unit is, as the processor matches it against what a snapshot's track hosts: a
/// native kind, or a hosted plug-in (ADR 0028) named by [`hosted_key`].
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum UnitKind {
    Native(InstrumentKind),
    Hosted(u64),
    // r40:chorda-src (ADR 0125)
    /// An Exemplar unit built for what its snapshot asks beyond the plain one: room for
    /// more zones than every Exemplar holds (`sampler::BASE_ZONES`, the snapshot's
    /// `sampler::CAPACITY_KEY`), a delay line for each output whose `o{n}.delay` is not 0
    /// (`delays`, a bit per output) and the added room (`room.add`). Built off the audio
    /// thread and swapped in with the snapshot; an instrument that needs other lines or a
    /// room gets a new one the same way. A plain Exemplar owns none of them.
    Exemplar {
        zones: u32,
        delays: u32,
        room: bool,
    },
    // r40:tymp-engine (ADR 0124); fix-e (ADR 0123 §3)
    /// A Tympanum built for what its snapshot asks beyond the plain one: its recorded kit
    /// in Cantus's room `room` (1 Small, 2 Studio, 3 Hall — Aula's response of that room;
    /// 0 none) and a delay line for each output in `delays` (a bit per output: its delay
    /// set, or a lane drives it). Built off the audio thread and swapped in with the
    /// snapshot (a room or a line changed builds the next one the same way); a plain
    /// Tympanum owns no line and no room.
    Drums {
        room: u8,
        delays: u32,
    },
}

impl UnitKind {
    /// The unit a track's instrument needs; `None` for Firmus and Pulsus, which every slot
    /// holds already. Its automation is not counted ([`Self::of_track`] counts it).
    pub fn of(spec: &InstrumentSpec) -> Option<UnitKind> {
        Self::of_with(spec, 0)
    }

    /// fix-e — the unit `track` of `snapshot` needs, its automation counted: an output
    /// whose delay a lane drives has its line from the start, even at 0 (ADR 0123 §3).
    /// Read without allocating (the audio thread asks too).
    pub fn of_track(
        snapshot: &cantus_core::Snapshot,
        track: &cantus_core::TrackSnapshot,
    ) -> Option<UnitKind> {
        Self::of_with(
            &track.instrument,
            sampler::outs::automated_delays(&snapshot.automation, track.id),
        )
    }

    /// The unit `spec` needs with lines also for the outputs in `automated`.
    fn of_with(spec: &InstrumentSpec, automated: u32) -> Option<UnitKind> {
        match spec {
            // r40:chorda-src — an Exemplar sized beyond the base, with delay lines or a
            // room (read without allocating).
            InstrumentSpec::Native(n) if n.kind == InstrumentKind::Sampler => {
                let zones = match n.params.get(cantus_core::inst::sampler::CAPACITY_KEY) {
                    Some(c) if *c as usize > cantus_core::inst::sampler::BASE_ZONES => *c as u32,
                    _ => cantus_core::inst::sampler::BASE_ZONES as u32,
                };
                let delays = sampler::outs::delay_mask(n) | automated;
                let room = sampler::outs::wants_room(n);
                Some(
                    if zones as usize == cantus_core::inst::sampler::BASE_ZONES
                        && delays == 0
                        && !room
                    {
                        UnitKind::Native(InstrumentKind::Sampler)
                    } else {
                        UnitKind::Exemplar {
                            zones,
                            delays,
                            room,
                        }
                    },
                )
            }
            // r40:tymp-engine — a recorded kit in one of Cantus's rooms; fix-e — an output
            // delayed or automated (read without allocating: the audio thread asks too).
            InstrumentSpec::Native(n) if n.kind == InstrumentKind::AcousticDrums => {
                let room = tympanum::recorded_room(n).unwrap_or(0);
                let delays = sampler::outs::delay_mask(n) | automated;
                Some(if room == 0 && delays == 0 {
                    UnitKind::Native(InstrumentKind::AcousticDrums)
                } else {
                    UnitKind::Drums { room, delays }
                })
            }
            InstrumentSpec::Native(n) => Some(UnitKind::Native(n.kind)),
            InstrumentSpec::External(p) => Some(UnitKind::Hosted(hosted_key(p))),
            InstrumentSpec::Firmus(_) | InstrumentSpec::Pulsus(_) => None,
        }
    }

    pub fn native(self) -> Option<InstrumentKind> {
        match self {
            UnitKind::Native(k) => Some(k),
            UnitKind::Exemplar { .. } => Some(InstrumentKind::Sampler), // r40:chorda-src
            UnitKind::Drums { .. } => Some(InstrumentKind::AcousticDrums), // r40:tymp-engine
            UnitKind::Hosted(_) => None,
        }
    }
}

/// A hosted plug-in's name as the engine matches it: FNV-1a over its format and id. Two
/// plug-ins share a key only if they share format and id, which is what makes them the
/// same plug-in. No allocation, so the audio thread computes it from a snapshot.
pub fn hosted_key(plugin: &ExternalPlugin) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let format = match plugin.format {
        cantus_core::PluginFormat::Clap => 1u8,
        cantus_core::PluginFormat::Vst3 => 2u8,
    };
    for b in std::iter::once(format).chain(plugin.id.bytes()) {
        h ^= u64::from(b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h
}

/// A unit on its way to the audio thread, labelled with the track and kind it was built
/// for, so the processor can match it against a snapshot without asking it anything.
#[derive(Debug)]
pub struct NativeUnit {
    pub track: TrackId,
    /// A native kind, or a hosted plug-in (ADR 0028).
    pub kind: UnitKind,
    /// Unique per unit ever built, so the backend can tell a unit handed back late from
    /// the one the engine holds now.
    pub serial: u64,
    pub unit: Box<dyn InstrumentUnit>,
    /// A hosted instrument's timed parameter changes for the next pass (ADR 0057): room
    /// only for a hosted unit.
    pub automation: crate::modulator::AutoQueue,
}

static NEXT_SERIAL: AtomicU64 = AtomicU64::new(1);

impl NativeUnit {
    // r34:listen — a range render's checkpoint (ADR 0083).
    /// A copy of this unit with all its state, or `None` when its state cannot be copied.
    pub fn fork(&self) -> Option<NativeUnit> {
        Some(NativeUnit {
            track: self.track,
            kind: self.kind,
            serial: self.serial,
            unit: self.unit.fork()?,
            automation: self.automation.clone(),
        })
    }

    /// Build a unit for `track`. Allocates: never on the audio thread.
    pub fn new(track: TrackId, kind: InstrumentKind, sample_rate: f32) -> Self {
        NativeUnit {
            track,
            kind: UnitKind::Native(kind),
            serial: next_serial(),
            unit: make(kind, sample_rate),
            automation: crate::modulator::AutoQueue::default(),
        }
    }

    // r40:chorda-src
    /// Build the unit a snapshot's track needs (`UnitKind::of`): a native kind's, or an
    /// Exemplar with room for more zones. `None` for a hosted plug-in, built elsewhere.
    pub fn of_kind(track: TrackId, kind: UnitKind, sample_rate: f32) -> Option<Self> {
        let unit: Box<dyn InstrumentUnit> = match kind {
            UnitKind::Native(k) => make(k, sample_rate),
            UnitKind::Exemplar {
                zones,
                delays,
                room,
            } => Box::new(sampler::Unit::with(
                sample_rate,
                zones as usize,
                delays,
                room,
            )),
            UnitKind::Drums { room, delays } => {
                Box::new(tympanum::Unit::with(sample_rate, room, delays))
            }
            UnitKind::Hosted(_) => return None,
        };
        Some(NativeUnit {
            track,
            kind,
            serial: next_serial(),
            unit,
            automation: crate::modulator::AutoQueue::default(),
        })
    }

    /// A unit built elsewhere — a hosted plug-in's adapter (`cantus_host`, ADR 0028) — for
    /// the plug-in named by `key` ([`hosted_key`]).
    pub fn hosted(track: TrackId, key: u64, unit: Box<dyn InstrumentUnit>) -> Self {
        NativeUnit {
            track,
            kind: UnitKind::Hosted(key),
            serial: next_serial(),
            unit,
            automation: crate::modulator::AutoQueue::with_capacity(crate::modulator::HOSTED_QUEUE),
        }
    }
}

/// A serial no unit has had.
pub fn next_serial() -> u64 {
    NEXT_SERIAL.fetch_add(1, Ordering::Relaxed)
}

/// Build the unit for a kind. Main or worker thread: this allocates.
pub fn make(kind: InstrumentKind, sample_rate: f32) -> Box<dyn InstrumentUnit> {
    match kind {
        InstrumentKind::Wavetable => Box::new(wavetable::Unit::new(sample_rate)),
        InstrumentKind::Analog => Box::new(analog::Unit::new(sample_rate)),
        InstrumentKind::Fm => Box::new(fm::Unit::new(sample_rate)),
        InstrumentKind::Sampler => Box::new(sampler::Unit::new(sample_rate)),
        InstrumentKind::Bass => Box::new(bass::Unit::new(sample_rate)),
        InstrumentKind::ElectricPiano => Box::new(epiano::Unit::new(sample_rate)),
        InstrumentKind::Organ => Box::new(organ::Unit::new(sample_rate)),
        InstrumentKind::Chorda => Box::new(chorda::Unit::new(sample_rate)),
        InstrumentKind::Dancer => Box::new(dancer::Unit::new(sample_rate)),
        InstrumentKind::AcousticDrums => Box::new(tympanum::Unit::new(sample_rate)), // r40:p3
        InstrumentKind::Resonator => Box::new(fides::Unit::new(sample_rate)),        // r41:contract
        InstrumentKind::BowedString => Box::new(arcus::Unit::new(sample_rate)),      // r42:contract
        InstrumentKind::Reed => Box::new(calamus::Unit::new(sample_rate)),           // r51:sax
    }
}

/// The units a snapshot needs that `have` does not account for: one per track hosting a
/// native instrument whose `(track, kind)` is not in `have`. What the backend and the
/// offline renderer both send before a snapshot. Boxed, because each travels in its own
/// message and the message stays small.
#[allow(clippy::vec_box)]
pub fn units_for(
    snapshot: &cantus_core::Snapshot,
    sample_rate: f32,
    have: impl Fn(TrackId, UnitKind) -> bool,
) -> Vec<Box<NativeUnit>> {
    prepare_assets(snapshot);
    chorda::prepare(snapshot, sample_rate);
    tympanum::cache::prepare(snapshot); // r40:tymp-engine — the kits ready before configure
    tympanum_hybrid::prepare(snapshot); // r40:drums-hyb — the hybrid kits' residuals
    tympanum_bake::prepare(snapshot, sample_rate); // r43:tympanum — the baked pieces
    snapshot
        .tracks
        .iter()
        .filter_map(|t| {
            t.instrument.native()?;
            // r40:chorda-src — matched by unit kind: an Exemplar's room for zones with it.
            let kind = UnitKind::of_track(snapshot, t)?;
            if have(t.id, kind) {
                return None;
            }
            NativeUnit::of_kind(t.id, kind, sample_rate).map(Box::new)
        })
        .collect()
}

/// Let a kind derive what it needs from its decoded assets (a wavetable's mip levels) or its
/// numbers (the built-in sounds Exemplar's zones name) here, off the audio thread, before the snapshot that carries them is sent — so
/// `configure` only looks the result up. [`units_for`] calls it, which is the one place
/// both the backend and the offline renderer pass through with every snapshot.
pub fn prepare_assets(snapshot: &cantus_core::Snapshot) {
    for t in &snapshot.tracks {
        if let Some(n) = t.instrument.native() {
            if n.kind == InstrumentKind::Wavetable {
                wavetable::prepare(n, &t.assets);
            }
            // r48: whatever the kind, so no path to an Exemplar's unit needs listing here.
            for (_, gen) in n.params.iter().filter(|(k, _)| k.ends_with(".gen")) {
                let _ = cantus_dsp::exemplar::builtin::get(*gen as u8);
            }
        }
    }
}
