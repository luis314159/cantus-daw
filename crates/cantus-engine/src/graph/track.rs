//! A **track node** (ADR 0031 §1.1): the slot's instrument, its event cursor, its audio
//! clips and monitored input, its level and balance, its delay line; it writes its
//! **output** for the pass (what its strip, or the master, gathers), its peak, its stem
//! and the notes it plays into its outbox.
//!
//! A track splits its pass only at **its own** events: the instrument receives each note
//! between two `process` calls at exactly the sample the serial engine gave it, and its
//! calls are no longer also cut at every other track's events — a split every native unit
//! is required to be indifferent to (`inst_contract.rs`).
//!
//! It runs on whichever thread of the pool takes it (`graph/exec.rs`): its state, output
//! and outbox are its own cells, and everything else it reads is the pass's frame.

use super::ctx::PassCtx;
use super::exec::{Nodes, Outgoing, PoolPar, PushEvent, Scratch};
use super::feed_run::{self, Ears, Heard};
use super::*;
use crate::automation::Ramp;
use crate::profile::Node;
use std::sync::atomic::Ordering::Relaxed;

/// r45:roll — a slot's `tech_sent` before any message was sent, and for the map's default.
pub const TECH_UNSENT: u16 = u16::MAX;
const TECH_DEFAULT: u16 = u16::MAX - 1;
/// r45:roll — the ids a technique map's key-switch notes take (never a clip's or a live note's).
const TECH_KEY_IDS: u64 = 0x7EC0_0000_0000_0000;

/// A track slot's state: its instruments, its place in its events, its channel, and what
/// the control phase resolved for it (its line, whether effects hear it, its input).
pub(crate) struct TrackSlot {
    pub id: Option<TrackId>,
    pub instrument: SlotInstrument,
    pub synth: Firmus,
    /// Its drum machine, once its track hosts Pulsus and a kit was given (ADR 0107).
    pub drums: crate::pulsus_kit::SlotKit,
    /// The native instrument's unit, delivered by `AddInstrument`; `None` while the track
    /// hosts Firmus or Pulsus. Unlike Firmus it is not preallocated per slot: a native
    /// instrument can be large (a sampler, a piano), so it is built off the audio thread
    /// and swapped in.
    pub native: Option<Box<NativeUnit>>,
    /// Index into the snapshot track's events of the next event to fire.
    pub next_event: usize,
    /// Index into the snapshot track's controller events of the next to fire (ADR 0068).
    pub next_control: usize,
    pub next_expr: usize, // r33:mpe — the next per-note expression event (ADR 0080)
    pub gain: f32,
    pub pan: f32,
    pub audible: bool,
    /// The strip slot this track feeds; `None` is the master.
    pub strip: Option<usize>,
    /// r41:fides-input — the strip slot its instrument hears as its input (ADR 0154): its
    /// key's post-fader output, this pass. Set only when the plan runs that strip first.
    pub key: Option<usize>,
    /// The block's peak, and the block it belongs to.
    pub peak: f32,
    pub peak_block: u64,
    /// fx/final — frames in a row its native instrument has written nothing (exact zero:
    /// `InstrumentUnit::process` false) to its main output and has no outputs of its own:
    /// at `Play` from stop a unit with no voice, silent this long, starts again as new
    /// (`Processor::snap_idle_synths`).
    pub inst_quiet: u64,
    /// Some insert hears this track's notes (ADR 0022): they go into its outbox.
    pub listened: bool,
    /// r50:notes — some track takes its notes (ADR 0191): it writes its feed. And whose notes
    /// it takes itself, when the plan runs that track first.
    pub followed: bool,
    pub follow: Option<crate::graph::feed::Follow>,
    /// r50:notes — what it holds of what it took.
    pub taken: crate::graph::feed::Taken,
    /// Its compensation line (`Edge::Track`).
    pub line: Option<usize>,
    /// Its input (ADR 0025).
    pub input: rec::TrackInputSlot,
    /// Automated level and balance ramping (ADR 0027).
    pub gain_ramp: Option<Ramp>,
    pub pan_ramp: Option<Ramp>,
    /// Frozen on its own (ADR 0064): the render it plays in place of its instrument and
    /// clips, and where its reader is.
    pub frozen: Option<Arc<crate::freeze::FrozenHandle>>,
    /// Frozen but played live for the moment (a solo, review 3): its render, whose board it
    /// keeps at the playhead without reading it.
    pub parked: Option<Arc<crate::freeze::FrozenHandle>>,
    pub frozen_place: crate::freeze::ReadPlace,
    /// It rests (ADR 0064): not run.
    pub rest: bool,
    /// It rests but for its notes (ADR 0064, review 2): its events go on to what hears them;
    /// its instrument is not played, its output is silence.
    pub notes_only: bool,
    /// The delay it keeps before its level (`Track::lateness`, schema 38), at the engine's
    /// rate: its source goes through its line ([`Self::source_line`]) and it is reported as
    /// its own (review 3: the audio itself stays on the grid).
    pub lateness: usize,
    /// The latency of the hardware that belongs to this track (ADR 0094): an external
    /// instrument's or effect's measured trip (plus its trim), at the engine's rate. Its
    /// audio returns this late on its own, so it is reported as the track's own latency (the
    /// rest of the mix waits for it) and delays nothing itself. r36:external
    pub external: usize,
    /// Its instrument is outboard (ADR 0094): its notes go to the MIDI-out thread and the
    /// instrument here is not played. r36:external
    pub outboard: bool,
    /// r45:roll — a hosted instrument's technique map (ADR 0170), from the snapshot, and
    /// which of its messages it sent last ([`TECH_UNSENT`]: none yet, so the next note sends).
    pub tech_map: Option<std::sync::Arc<cantus_core::play_profile_map::TechMap>>,
    pub tech_sent: u16,
    /// r45 fix-engine (review A-M2) — the track has a live key-switch zone (ADR 0172): its
    /// live notes send its map for the zone's choice, as a clip's notes send theirs. Without
    /// one, live notes leave the library's own key-switches alone.
    pub live_zoned: bool,
    /// An external effect's send (ADR 0094 §5): the interface output channel it goes out of
    /// and whether it is a pair. The track's source is written to `send_l`/`send_r` for the
    /// pass and mixed into the device's output after it ([`Processor::ext_send_mix`]); the
    /// return is the track's input. r36:external
    pub send: Option<(usize, bool)>,
    pub send_l: Vec<f32>,
    pub send_r: Vec<f32>,
    /// Something was written to the send this pass (it is cleared when mixed).
    pub send_dirty: bool,
    /// Its note effects (ADR 0069), consulted only while a stage is on: a chain while its
    /// track has note effects (ADR 0107, `crate::parts`), `None` otherwise — and for the
    /// instant its outputs are being played.
    pub notefx: Option<Box<crate::notefx::Chain>>,
    /// r48:motor — the notes their chance has left out of the pass playing (ADR 0188).
    pub left_out: super::chance::LeftOut,
    /// r48:motor — the pan and fine pitch of the notes held, given back to a one-voice
    /// instrument that goes back to one (ADR 0188).
    pub held_steps: cantus_dsp::held_steps::HeldSteps,
    /// The line that delays its source by `lateness` (`Edge::Source`).
    pub source_line: Option<usize>,
    /// Its instrument's other outputs, or the bus it carries as a tap (ADR 0100). // r37:drums
    pub outs: crate::padout::Outs, // r37:drums
    /// r42:tuning — the table its instrument plays in (ADR 0155), and whether it is the
    /// MTS-ESP master's (refreshed each live block, ADR 0156).
    pub tuning: cantus_core::tuning::TuningTable,
    pub tuning_external: bool,
    /// r42 fix-engine — it plays the master's table read live (not the compiled one): when
    /// the master goes, the compiled table comes back (review correctness 8).
    pub tuning_live: bool,
    /// r42 fix-engine — its hosted instrument reads MTS-ESP itself (`TuningBy::MtsEsp`), and
    /// what MTS-ESP gives it now (ADR 0156): the unit is handed only the rest of the table.
    pub tuning_by_mts: bool,
    pub tuning_heard: Option<cantus_core::tuning::TuningTable>,
    /// r42 fix-engine — its instrument leaves unmapped keys to each zone (Exemplar: a zone
    /// at keytrack 0, a drum kit's, plays every key; review correctness 6).
    pub tuning_per_zone: bool,
}

impl TrackSlot {
    pub fn new(sample_rate: f32) -> Self {
        Self::with_room(sample_rate, PASS_FRAMES)
    }

    /// A slot not provisioned yet (ADR 0107): its pass buffers empty, nothing of them
    /// allocated. No track is given one until it is provisioned (`Processor::provision`).
    pub fn bare(sample_rate: f32) -> Self {
        Self::with_room(sample_rate, 0)
    }

    fn with_room(sample_rate: f32, frames: usize) -> Self {
        TrackSlot {
            id: None,
            instrument: SlotInstrument::Firmus,
            synth: Firmus::new(sample_rate),
            drums: crate::pulsus_kit::SlotKit::empty(),
            native: None,
            next_event: 0,
            next_control: 0,
            next_expr: 0, // r33:mpe
            gain: 1.0,
            pan: 0.0,
            audible: true,
            strip: None,
            key: None, // r41:fides-input
            peak: 0.0,
            peak_block: 0,
            inst_quiet: 0,
            listened: false,
            followed: false, // r50:notes
            follow: None,    // r50:notes
            taken: Default::default(),
            line: None,
            input: rec::TrackInputSlot::default(),
            gain_ramp: None,
            pan_ramp: None,
            frozen: None,
            parked: None,
            frozen_place: crate::freeze::ReadPlace::default(),
            rest: false,
            notes_only: false,
            lateness: 0,
            external: 0,               // r36:external
            outboard: false,           // r36:external
            tech_map: None,            // r45:roll
            tech_sent: TECH_UNSENT,    // r45:roll
            live_zoned: false,         // r45 fix-engine
            send: None,                // r36:external
            send_l: vec![0.0; frames], // r36:external
            send_r: vec![0.0; frames], // r36:external
            send_dirty: false,         // r36:external
            source_line: None,
            left_out: super::chance::LeftOut::default(), // r48:motor
            held_steps: Default::default(),              // r48:motor
            notefx: None, // ADR 0107: given while its track has note effects
            outs: if frames == 0 {
                crate::padout::Outs::bare()
            } else {
                crate::padout::Outs::new()
            }, // r37:drums
            tuning: cantus_core::tuning::TuningTable::EQUAL, // r42:tuning
            tuning_external: false, // r42:tuning
            tuning_live: false, // r42 fix-engine
            tuning_by_mts: false, // r42 fix-engine
            tuning_heard: None, // r42 fix-engine
            tuning_per_zone: false, // r42 fix-engine
        }
    }

    /// r42:tuning — hand `table` to whichever instrument it holds (each keeps its own copy
    /// and does nothing when it is the one it has): Firmus, the native or hosted unit.
    /// Pulsus is unpitched. No allocation.
    ///
    /// r42 fix-engine: a hosted instrument that reads MTS-ESP itself is handed only what
    /// MTS-ESP does not give it ([`crate::tuning::beyond`]; review correctness 1).
    pub fn set_tuning(&mut self, table: &cantus_core::tuning::TuningTable) {
        self.tuning = *table;
        self.synth.set_tuning(&table.0);
        if let Some(n) = self.native.as_mut() {
            match self.tuning_heard.as_ref().filter(|_| self.tuning_by_mts) {
                Some(heard) => n.unit.set_tuning(&crate::tuning::beyond(table, heard)),
                None => n.unit.set_tuning(table),
            }
        }
    }

    /// r42:tuning — a key its keyboard map leaves unmapped sounds nothing; fix-engine: an
    /// instrument that decides per zone (Exemplar) is given it.
    #[inline]
    pub fn unmapped(&self, key: u8) -> bool {
        !self.tuning_per_zone && !self.tuning.sounds(key)
    }

    /// r42 fix-engine — what MTS-ESP gives its clients now (ADR 0156): a hosted instrument
    /// that reads it is handed the rest of its table again when it changed. No allocation.
    pub fn set_heard(&mut self, heard: Option<&cantus_core::tuning::TuningTable>) {
        if !self.tuning_by_mts || self.tuning_heard.as_ref() == heard {
            return;
        }
        self.tuning_heard = heard.copied();
        let t = self.tuning;
        self.set_tuning(&t);
    }

    /// Whether its instrument is played: not while it is frozen, rests, or runs for its
    /// notes alone (ADR 0064).
    #[inline]
    pub fn plays(&self) -> bool {
        self.frozen.is_none() && !self.notes_only && !self.rest
    }

    pub fn note_on(&mut self, pitch: u8, velocity: u8, tag: u64) {
        if self.outboard {
            return; // r36:external
        }
        if self.unmapped(pitch) {
            return; // r42:tuning — a key its keyboard map leaves unmapped sounds nothing
        }
        match self.instrument {
            SlotInstrument::Firmus => self.synth.note_on(pitch, velocity, tag),
            SlotInstrument::Pulsus => self.drums.note_on(pitch, velocity, tag),
            SlotInstrument::Tap => {} // r37:drums — a tap plays no notes
            SlotInstrument::Native => {
                if let Some(n) = self.native.as_mut() {
                    n.unit.note_on(NoteOn {
                        key: pitch,
                        velocity: velocity as f32 / 127.0,
                        id: native_id(pitch, tag),
                        channel: 0,
                    });
                }
            }
        }
    }

    /// r42:strings-rec — how the clip's note tagged `tag` that starts next is played (ADR
    /// 0158): handed to a native instrument just before its note-on (`InstrumentUnit::
    /// note_art`); a hosted plug-in, Firmus and a kit hear nothing (no standard carries it).
    ///
    /// r45:roll — the note's techniques (ADR 0170): `InstrumentUnit::note_tech`, whose default
    /// hands the bowed view to `note_art` as before.
    pub fn note_tech(&mut self, pitch: u8, tag: u64, tech: cantus_core::play_profile::NoteTech) {
        if self.outboard || self.instrument != SlotInstrument::Native {
            return;
        }
        if let Some(n) = self.native.as_mut() {
            n.unit.note_tech(native_id(pitch, tag), tech);
        }
    }

    /// r42 arcus-classical — the clip's note tagged `tag` that starts next lasts `len` frames,
    /// the track's next note `next` frames after its end (`InstrumentUnit::note_len`, ADR
    /// 0166): handed to a native instrument just before its note-on.
    pub fn note_len(&mut self, pitch: u8, tag: u64, len: u32, next: Option<i32>) {
        if self.outboard || self.instrument != SlotInstrument::Native {
            return;
        }
        if let Some(n) = self.native.as_mut() {
            n.unit.note_len(native_id(pitch, tag), len, next);
        }
    }

    /// r45:roll — before a clip's note-on on a hosted instrument with a technique map (ADR
    /// 0170): the messages of the first entry the note holds (else the map's default), sent
    /// only when they differ from the last sent — a key-switch pressed and let go, a CC, a
    /// program change. On the audio thread: no allocation (the map is the snapshot's).
    pub fn send_tech_map(&mut self, tech: Option<&cantus_core::play_profile::NoteTech>) {
        use cantus_core::play_profile_map::TechOut;
        if self.instrument != SlotInstrument::Native {
            return;
        }
        let Some(map) = self.tech_map.clone() else {
            return;
        };
        let which = tech
            .and_then(|n| map.entries.iter().position(|e| n.has(e.tech)))
            .map_or(TECH_DEFAULT, |i| i as u16);
        if which == self.tech_sent {
            return;
        }
        self.tech_sent = which;
        let outs = match map.entries.get(which as usize) {
            Some(e) => &e.out[..],
            None => &map.default[..],
        };
        let Some(n) = self.native.as_mut() else {
            return;
        };
        for o in outs {
            match *o {
                TechOut::Key { key, velocity } => {
                    let id = TECH_KEY_IDS | u64::from(key);
                    n.unit.note_on(NoteOn {
                        key,
                        velocity: f32::from(velocity) / 127.0,
                        id,
                        channel: 0,
                    });
                    n.unit.note_off(key, id, 0.0);
                }
                TechOut::Cc { cc, value } => n
                    .unit
                    .controller(Controller::Cc(cc), f32::from(value) / 127.0),
                TechOut::Program { program } => n.unit.program(program),
            }
        }
    }

    /// r45 fix-engine (reviews A-H1, A-M2) — a live note-on with the live zone's choice: the
    /// track's map for it (a track with a zone), the technique (a native instrument), the
    /// note. Every live path plays through here, with or without note effects.
    pub fn live_note_on(
        &mut self,
        pitch: u8,
        velocity: u8,
        tag: u64,
        tech: Option<cantus_core::play_profile::NoteTech>,
    ) {
        if self.live_zoned {
            self.send_tech_map(tech.as_ref());
        }
        if let Some(t) = tech {
            self.note_tech(pitch, tag, t);
        }
        self.note_on(pitch, velocity, tag);
    }

    /// A clip's note-on with its ordinal on the track ([`crate::inst::InstrumentUnit::note_on_seq`]).
    pub fn note_on_seq(&mut self, pitch: u8, velocity: u8, tag: u64, ordinal: u32) {
        if self.outboard {
            return; // r36:external
        }
        if self.unmapped(pitch) {
            return; // r42:tuning
        }
        match self.instrument {
            SlotInstrument::Native => {
                if let Some(n) = self.native.as_mut() {
                    n.unit.note_on_seq(
                        NoteOn {
                            key: pitch,
                            velocity: velocity as f32 / 127.0,
                            id: native_id(pitch, tag),
                            channel: 0,
                        },
                        ordinal,
                    );
                }
            }
            _ => self.note_on(pitch, velocity, tag),
        }
    }

    /// Release a note; `release` is its release velocity (0 none given, ADR 0068).
    pub fn note_off(&mut self, pitch: u8, tag: u64, release: u8) {
        match self.instrument {
            SlotInstrument::Firmus => self.synth.note_off(pitch, tag),
            SlotInstrument::Pulsus => self.drums.note_off(pitch, tag),
            SlotInstrument::Tap => {} // r37:drums
            SlotInstrument::Native => {
                if let Some(n) = self.native.as_mut() {
                    let id = native_id(pitch, tag);
                    n.unit.note_off(pitch, id, f32::from(release) / 127.0);
                    // r48:motor — the one voice may be back on a note still held: its own
                    // pan and pitch again (a note still sounding has them already).
                    self.held_steps.let_go(id);
                    if !self.held_steps.held().is_empty() && n.unit.one_voice() {
                        use crate::inst::NoteExpression;
                        for &(id, pan, fine) in self.held_steps.held() {
                            if fine != 0.0 {
                                n.unit.expression(id, NoteExpression::Tuning, fine);
                            }
                            if pan != 0.0 {
                                n.unit.expression(id, NoteExpression::Pan, pan);
                            }
                        }
                    }
                }
            }
        }
    }

    /// A channel-wide controller from live MIDI. Firmus reads none; Pulsus reads its
    /// hi-hat pedal (a plain CC, CC4 by default).
    pub fn controller(&mut self, controller: Controller, value: f32) {
        if let (SlotInstrument::Pulsus, Controller::Cc(n)) = (self.instrument, controller) {
            self.drums.controller(n, value);
        }
        if let (SlotInstrument::Native, Some(n)) = (self.instrument, self.native.as_mut()) {
            n.unit.controller(controller, value);
        }
    }

    /// A live key's expression (polyphonic pressure, round 29): the note the live key
    /// sounds, by its id. Firmus and Pulsus read none.
    pub fn expression_live(
        &mut self,
        pitch: u8,
        expression: crate::inst::NoteExpression,
        value: f32,
    ) {
        if let (SlotInstrument::Native, Some(n)) = (self.instrument, self.native.as_mut()) {
            n.unit.expression(
                native_id(pitch, crate::processor::LIVE_TAG),
                expression,
                value,
            );
        }
    }

    /// A live program change (round 29): a native unit's to take or leave.
    pub fn program(&mut self, program: u8) {
        if let (SlotInstrument::Native, Some(n)) = (self.instrument, self.native.as_mut()) {
            n.unit.program(program);
        }
    }

    /// Every note stops: the instrument's, and what its note effects hold or schedule
    /// (ADR 0069).
    pub fn all_notes_off(&mut self) {
        self.taken.quiet(); // r50:notes
        self.tech_sent = TECH_UNSENT; // r45:roll — after a stop or a seek, the next note sends
        self.left_out.clear(); // r48:motor
        self.instrument_notes_off();
        if let Some(c) = self.notefx.as_mut() {
            c.reset();
        }
    }

    /// The instrument's notes stop (its note effects keep what they hold).
    pub fn instrument_notes_off(&mut self) {
        self.held_steps.clear(); // r48:motor
        match self.instrument {
            SlotInstrument::Firmus => self.synth.all_notes_off(),
            SlotInstrument::Pulsus => self.drums.all_notes_off(),
            SlotInstrument::Tap => {} // r37:drums
            SlotInstrument::Native => {
                if let Some(n) = self.native.as_mut() {
                    n.unit.all_notes_off();
                }
            }
        }
    }

    /// Hard reset. Both engines, not just the live one: a slot that has just changed
    /// instrument must not keep the other one's tail waiting to be heard again.
    pub fn reset(&mut self) {
        self.taken.quiet(); // r50:notes
        self.tech_sent = TECH_UNSENT; // r45:roll
        self.left_out.clear(); // r48:motor
        self.held_steps.clear(); // r48:motor
        self.synth.reset();
        self.drums.reset();
        if let Some(n) = self.native.as_mut() {
            n.unit.reset();
        }
        if let Some(c) = self.notefx.as_mut() {
            c.reset();
        }
    }

    // --- note effects (round 31, ADR 0069) ------------------------------------------------

    /// Whether its notes go through its note effects (some stage is on).
    #[inline]
    pub fn fx_active(&self) -> bool {
        self.notefx.as_ref().is_some_and(|c| c.is_active())
    }

    /// The snapshot's chain and key. A chain that changed shape starts afresh, and what it
    /// was sounding is let go on the instrument — and it says so.
    pub fn configure_notefx(
        &mut self,
        chain: &[cantus_core::notefx::NoteEffect],
        key: Option<cantus_core::Key>,
    ) -> bool {
        let flush = self
            .notefx
            .as_mut()
            .is_some_and(|c| c.configure(chain, key));
        if flush {
            self.instrument_notes_off();
        }
        flush
    }

    /// One parameter of a note effect (automation, a modulator).
    pub fn set_notefx_param(&mut self, stage: usize, param: usize, v: f32) {
        if let Some(c) = self.notefx.as_mut() {
            c.set_param(stage, param, v);
        }
    }

    /// Through its note effects: `input` (if any) at `now`, then whatever `is_due` says is
    /// due; each note out of them played on the instrument (unless frozen or resting but
    /// for its notes) and handed to `heard` (the inserts and the tracks that listen) with its
    /// time and its tick. `tick` is where the song is while stopped (rolling, each note is at
    /// its own tick), for a kit's seeded hits. Returns the outputs that found no room.
    pub fn fx_play(
        &mut self,
        now: crate::notefx::Now,
        input: Option<(crate::notefx::Now, crate::notefx::Msg)>,
        is_due: impl Fn(crate::notefx::Due) -> bool,
        tick: i64,
        mut heard: impl FnMut(f64, i64, &crate::notefx::Msg),
    ) -> u64 {
        let Some(mut chain) = self.notefx.take() else {
            return 0;
        };
        if let Some((at, m)) = input {
            chain.input(at, m);
        }
        chain.run_due(now, is_due);
        let plays = self.plays();
        for (at, m) in chain.take() {
            let tick = if now.rolling { at.round() as i64 } else { tick };
            if plays {
                self.sound(m, tick, None, 0);
            }
            heard(*at, tick, m);
        }
        let dropped = chain.take_dropped();
        self.notefx = Some(chain);
        dropped
    }

    /// The next time its note effects need the track to stop and play (an arpeggio's step
    /// or note-off).
    pub fn fx_next_due(&self) -> Option<crate::notefx::Due> {
        self.notefx.as_ref().and_then(|c| c.next_due())
    }

    /// A note out of the note effects, or of the track whose notes this one takes (ADR 0191),
    /// on the instrument: a clip's as a sequenced note (a kit's seeded hit) with its look-ahead
    /// (ADR 0166), a live one as live — on its own `channel` when it is an MPE note's.
    pub fn sound(
        &mut self,
        m: &crate::notefx::Msg,
        tick: i64,
        ahead: Option<(u32, Option<i32>)>,
        channel: u8,
    ) {
        if !m.on {
            // r31 automation: the release velocity rides with the note (`m.release`).
            self.note_off(m.pitch, m.tag, m.release);
        } else if m.live && channel > 0 && self.instrument == SlotInstrument::Native {
            // An MPE note keeps its channel where an instrument hears channels; its end comes
            // under this same tag.
            self.note_on_mpe_tech(m.pitch, m.velocity, m.tag, channel, m.tech); // r50:notes
        } else if m.live {
            // r45 fix-engine (review A-H1): a live note out of the note effects keeps the live
            // zone's technique, as one played straight does.
            self.live_note_on(m.pitch, m.velocity, m.tag, m.tech);
        } else if self.instrument == SlotInstrument::Pulsus {
            let hit = cantus_dsp::pulsus::Hit {
                id: m.tag,
                tick,
                ordinal: m.ordinal,
                sequenced: true,
                pan: m.step.map_or(0, |s| s.pan),   // r48:motor
                fine: m.step.map_or(0, |s| s.fine), // r48:motor
            };
            self.drums.trigger(m.pitch, m.velocity, hit);
        } else {
            self.send_tech_map(m.tech.as_ref()); // r45:roll
            if let Some(t) = m.tech {
                self.note_tech(m.pitch, m.tag, t); // r45:roll (r42:strings-rec)
            }
            if let Some((len, next)) = ahead {
                self.note_len(m.pitch, m.tag, len, next); // r50:notes (ADR 0166)
            }
            self.note_on_step(m.pitch, m.velocity, m.tag, m.ordinal, m.step); // r48:motor
        }
    }

    /// r48:motor — a clip's note-on with its own pan and fine pitch (ADR 0188): handed to
    /// the instrument as its voice starts; none, [`Self::note_on_seq`] as it was.
    pub fn note_on_step(
        &mut self,
        pitch: u8,
        velocity: u8,
        tag: u64,
        ordinal: u32,
        step: Option<cantus_core::note_step::StepPlay>,
    ) {
        let Some(p) = step.filter(|p| p.voiced()) else {
            return self.note_on_seq(pitch, velocity, tag, ordinal);
        };
        match self.instrument {
            SlotInstrument::Firmus if !self.outboard && !self.unmapped(pitch) => {
                self.synth.note_on_fine(pitch, velocity, tag, p.semitones())
            }
            SlotInstrument::Native if !self.outboard && !self.unmapped(pitch) => {
                let id = native_id(pitch, tag);
                let told = match self.native.as_mut() {
                    Some(n) => n.unit.note_step(id, p.pan(), p.semitones()),
                    None => return,
                };
                self.note_on_seq(pitch, velocity, tag, ordinal);
                if let (false, Some(n)) = (told, self.native.as_mut()) {
                    use crate::inst::NoteExpression;
                    self.held_steps.hold(id, p.pan(), p.semitones());
                    if p.fine != 0 {
                        n.unit.expression(id, NoteExpression::Tuning, p.semitones());
                    }
                    if p.pan != 0 {
                        n.unit.expression(id, NoteExpression::Pan, p.pan());
                    }
                }
            }
            _ => self.note_on_seq(pitch, velocity, tag, ordinal),
        }
    }
    pub fn active_voices(&self) -> usize {
        match self.instrument {
            SlotInstrument::Firmus => self.synth.active_voices(),
            SlotInstrument::Pulsus => self.drums.active_voices(),
            SlotInstrument::Tap => 0, // r37:drums
            SlotInstrument::Native => self.native.as_ref().map_or(0, |n| n.unit.active_voices()),
        }
    }

    /// The instrument's latency, which the track leaves at (ADR 0028) — while it plays a
    /// frozen render, the latency the render was made with (ADR 0064).
    pub fn latency(&self) -> usize {
        if let Some(h) = self.frozen.as_ref() {
            return h.latency;
        }
        // The delay it keeps (a bounce's, schema 38) and its instrument's.
        self.lateness
            + self.external // r36:external
            + match self.instrument {
                SlotInstrument::Native => self.native.as_ref().map_or(0, |n| n.unit.latency()),
                SlotInstrument::Firmus | SlotInstrument::Pulsus | SlotInstrument::Tap => 0,
            }
    }
}

/// A track slot's output for the current pass: the leveled (and, with compensation,
/// delayed) signal its strip or the master adds as it is. `active` is false when the track
/// was idle the whole pass — nothing to add.
#[derive(Clone)]
pub(crate) struct TrackOut {
    pub active: bool,
    pub l: Vec<f32>,
    pub r: Vec<f32>,
}

impl TrackOut {
    pub fn new() -> Self {
        TrackOut {
            active: false,
            l: vec![0.0; PASS_FRAMES],
            r: vec![0.0; PASS_FRAMES],
        }
    }

    /// A slot not provisioned yet (ADR 0107): nothing allocated.
    pub fn bare() -> Self {
        TrackOut {
            active: false,
            l: Vec::new(),
            r: Vec::new(),
        }
    }
}

/// Run snapshot track `ti` (in slot `slot`) over the pass: its events fire at their
/// samples, and the instrument renders between them.
pub(crate) fn run_track(nodes: &Nodes, ctx: &PassCtx, ti: usize, slot: usize, sc: &mut Scratch) {
    sc.prof.enter(Node::Track(slot));
    let cells = &nodes.tracks[slot];
    let Some(mut s) = nodes.track(slot) else {
        return;
    };
    let Some(mut out) = cells.out.try_borrow_mut() else {
        nodes.conflict();
        return;
    };
    out.active = false;
    if s.peak_block != ctx.block {
        s.peak = 0.0;
        s.peak_block = ctx.block;
    }
    let track = ctx.snapshot.as_deref().and_then(|snap| snap.tracks.get(ti));
    if s.outs.count > 0 {
        mirror(nodes, &s); // r37:drums
    }
    if let Some(track) = track {
        let mut ears = Ears::of(nodes, slot, s.listened, s.followed);
        // r50:notes — the track whose notes it takes ran before it (ADR 0191): its feed is
        // whole.
        let source = s
            .follow
            .and_then(|f| nodes.read(&nodes.tracks[f.source].feed));
        let source = source.as_deref().and_then(|f| f.as_deref());
        let (n, p0) = (ctx.n, ctx.p0);
        let playing = ctx.transport.is_playing();
        // Its note effects are consulted only while one is on (ADR 0069).
        let fx = s.fx_active();
        let base = ctx.clock + p0 as u64;
        let mut sub = 0usize;
        while sub < n {
            let mut end = n;
            let at = base + sub as u64;
            if let Some(f) = source {
                feed_run::take(
                    nodes,
                    &ctx.transport,
                    track,
                    &mut s,
                    &mut ears,
                    f,
                    base,
                    sub,
                    fx,
                );
            }
            if playing {
                // The clips' controller lanes (ADR 0068), on the same clock as the notes.
                let ctl_off = |c: &cantus_core::CtlEvent| {
                    (ctx.transport.samples_until(c.tick.0 as f64) as usize).saturating_sub(sub)
                };
                while let Some(ev) = track.events.get(s.next_event) {
                    // Counted from the transport's integer sample, so the same at any split.
                    let off = (ctx.transport.samples_until(ev.tick.0 as f64) as usize)
                        .saturating_sub(sub);
                    if off == 0 {
                        // Controllers due now go before a note-on due now (ADR 0068).
                        if ev.is_on() && !track.controls.is_empty() {
                            super::track_controls::due(&mut s, track, &ctl_off, &mut |c, v| {
                                ears.control(at, c, v)
                            });
                        }
                        // r48:motor — a note its chance leaves out of this pass (ADR
                        // 0188): neither it nor its note-off goes anywhere.
                        if !s.left_out.plays(ev, ctx.transport.pass()) {
                            s.next_event += 1;
                            continue;
                        }
                        // Into its note effects (ADR 0069), unless the clip is baked: what
                        // they sound is played after this sample's events, below.
                        if fx && !track.direct.get(s.next_event).copied().unwrap_or(false) {
                            let now = crate::notefx::play::now_at(&ctx.transport, base, sub);
                            let input = (
                                crate::notefx::play::at_event(now, ev),
                                crate::notefx::play::msg_of(ev),
                                ev.tick.0,
                            );
                            fx_step(
                                nodes,
                                &ctx.transport,
                                &mut s,
                                &mut ears,
                                base,
                                sub,
                                Some(input),
                            );
                            s.next_event += 1;
                            continue;
                        }
                        // Frozen (ADR 0064), the instrument is not played: its render is.
                        // The notes still go to the inserts that hear them — and only
                        // they, for a track resting but for its notes (review 2).
                        let plays = s.frozen.is_none() && !s.notes_only;
                        // r42 arcus-classical: the note's length and the next note's distance,
                        // for a native instrument (ADR 0166) — its own, or (r50:notes) one on
                        // a track that takes its notes.
                        let native = plays && s.instrument == SlotInstrument::Native;
                        let ahead = if ev.is_on() && (native || ears.followed()) {
                            crate::processor::look_ahead(
                                &track.events,
                                s.next_event,
                                &ctx.transport,
                            )
                        } else {
                            None
                        };
                        if plays {
                            fire(&mut s, ev, ahead.filter(|_| native));
                        }
                        s.next_event += 1;
                        let heard = Heard {
                            m: &crate::notefx::play::msg_of(ev),
                            ahead,
                            channel: 0,
                        };
                        ears.note(
                            at,
                            ev.tick.0 as f64,
                            ev.tick.0,
                            crate::graph::feed::BOTH,
                            heard,
                        );
                    } else {
                        end = end.min(sub + off);
                        break;
                    }
                }
                if !track.controls.is_empty() {
                    let next = super::track_controls::due(&mut s, track, &ctl_off, &mut |c, v| {
                        ears.control(at, c, v)
                    });
                    if let Some(d) = next {
                        end = end.min(sub + d);
                    }
                }
            }
            // Its note effects (ADR 0069): what they have due here, and the track stops
            // again at their next step or note-off.
            if fx {
                fx_step(nodes, &ctx.transport, &mut s, &mut ears, base, sub, None);
                if let Some(o) = s
                    .fx_next_due()
                    .and_then(|d| crate::notefx::play::offset_of(&ctx.transport, base, d))
                {
                    if o > sub {
                        end = end.min(o);
                    }
                }
            }
            // r50:notes — up to the next entry of the source's feed, before its own expression
            // is handed ahead: never past where the segment ends.
            let own = playing && !track.expr.is_empty();
            if let Some(f) = source {
                end = feed_run::next(&mut s, &mut ears, f, own, base, sub, end);
            }
            // r33:mpe — per-note expression, last before the segment (ADR 0080)
            if own {
                let t = &ctx.transport;
                end = crate::inst::expr_play::due(&mut s, track, t, sub, end, &mut |ev, off| {
                    ears.tell(
                        at + off as u64,
                        crate::graph::feed::What::Expr {
                            tag: ev.note.0,
                            e: crate::inst::expr_play::expression_of(ev.kind),
                            v: ev.value,
                        },
                    )
                });
            }
            if !s.notes_only {
                track_segment(
                    nodes, ctx, track, slot, &mut s, &mut out, &mut ears, sc, sub, end,
                );
            }
            sub = end;
        }
    }
    nodes.track_peak[slot].store(s.peak.to_bits(), Relaxed);
    // r37:drums — a tap's sound is its source's too: the kit's meter shows all its pads
    // (a peak is never negative, so its bits order as its values do).
    if let Some(src) = s.outs.source {
        if let Some(p) = nodes.track_peak.get(src) {
            p.fetch_max(s.peak.to_bits(), Relaxed);
        }
    }
    let voices = s.active_voices();
    nodes.track_voices[slot].store(voices as u32, Relaxed);
    // Divisible only while there is something to split: two voices or more on a unit that
    // splits them. Sticky until the next clustering reads it (`rebuild_map` clears it), so
    // a chord between two clusterings still counts (ADR 0038 §6).
    if voices >= 2
        && matches!(s.instrument, SlotInstrument::Native)
        && s.native.as_ref().is_some_and(|n| n.unit.splits_voices())
    {
        nodes.track_splits[slot].store(true, Relaxed);
    }
}

/// r50:notes — the notes a hosted plug-in sent out of the segment of `frames` it just
/// rendered, which starts at engine sample `at` (ADR 0191): into the track's feed. With nobody
/// to take them the unit collects none (`Processor::link_feeds`).
fn generated(
    unit: &mut dyn crate::inst::InstrumentUnit,
    ears: &mut Ears,
    t: &crate::transport::Transport,
    at: u64,
    frames: usize,
) {
    use crate::inst::NoteOut;
    for o in unit.note_outs() {
        let off = (o.offset() as usize).min(frames.saturating_sub(1)) as u64;
        let here = at + off;
        match *o {
            NoteOut::Note {
                on,
                key,
                velocity,
                release,
                id,
                ..
            } => {
                let song = t.position_at(t.samples() + off);
                let mut m = crate::notefx::Msg::on(key, velocity, id);
                (m.on, m.release) = (on, release);
                let pos = if t.is_playing() { song } else { here as f64 };
                let tick = song.round() as i64;
                ears.note(
                    here,
                    pos,
                    tick,
                    crate::graph::feed::GENERATED,
                    Heard::plain(&m),
                );
            }
            NoteOut::Expression {
                id,
                expression,
                value,
                ..
            } => ears.tell_tap(
                here,
                crate::graph::feed::GENERATED,
                crate::graph::feed::What::Expr {
                    tag: id,
                    e: expression,
                    v: value,
                },
            ),
            NoteOut::Control {
                controller, value, ..
            } => ears.tell_tap(
                here,
                crate::graph::feed::GENERATED,
                crate::graph::feed::What::Control(controller, value),
            ),
        }
    }
    unit.clear_note_outs();
}

/// One call into the track's note effects at offset `sub` of the pass (ADR 0069): an input
/// (a clip event; nothing is fired with it, so every event of a sample is in before a step
/// there plays), or what is due by `sub`. What comes out is played and goes to who hears the
/// track ([`Ears`]), at this sample. The input comes with the tick it is recorded at.
pub(crate) fn fx_step(
    nodes: &Nodes,
    t: &crate::transport::Transport,
    s: &mut TrackSlot,
    ears: &mut Ears,
    base: u64,
    sub: usize,
    input: Option<(crate::notefx::Now, crate::notefx::Msg, i64)>,
) {
    use crate::notefx::play;
    let now = play::now_at(t, base, sub);
    let firing = input.is_none();
    let at = base + sub as u64;
    if let Some((from, m, tick)) = &input {
        feed_run::written(ears, at, from.pos, *tick, m);
    }
    let lost = s.fx_play(
        now,
        input.map(|(from, m, _)| (from, m)),
        |d| firing && play::is_due(t, base, sub, d),
        t.position_at(t.samples() + sub as u64).round() as i64,
        |pos, tick, m| ears.note(at, pos, tick, crate::graph::feed::PLAYED, Heard::plain(m)),
    );
    if lost > 0 {
        nodes.dropped.fetch_add(lost, Relaxed);
    }
}

// r37:drums — instruments with several outputs (ADR 0100). ---------------------------------

/// One lane of a source's bus `bus`, `off` frames into the segment that starts `sub` frames
/// into the pass: bus 0 (or a bus whose tap the engine could not hold) into the track's own
/// `l`/`r`, any other into its tap. Returns whether it went into the track's own.
#[allow(clippy::too_many_arguments)]
fn feed_bus(
    nodes: &Nodes,
    pass: u64,
    outs: &crate::padout::Outs,
    sub: usize,
    bus: u8,
    off: usize,
    a: &[f32],
    b: &[f32],
    l: &mut [f32],
    r: &mut [f32],
) -> bool {
    if bus != 0 && feed_tap(nodes, pass, outs, sub, bus, off, a, b) {
        return false;
    }
    for (o, x) in l[off..off + a.len()].iter_mut().zip(a) {
        *o += *x;
    }
    for (o, x) in r[off..off + b.len()].iter_mut().zip(b) {
        *o += *x;
    }
    true
}

/// Bus `bus` (1 and up) into its tap's buffer; `false` when it has none.
#[allow(clippy::too_many_arguments)]
fn feed_tap(
    nodes: &Nodes,
    pass: u64,
    outs: &crate::padout::Outs,
    sub: usize,
    bus: u8,
    off: usize,
    a: &[f32],
    b: &[f32],
) -> bool {
    let Some(slot) = outs.tap(bus as usize) else {
        return false;
    };
    // The tap waits for its source (the plan's edge): its cell is free.
    if let Some(mut t) = nodes.track(slot) {
        t.outs.feed(pass, sub + off, a, b);
    }
    true
}

/// A source hands its taps its channel's level, balance, audibility and their ramps: the
/// channel's own level is every output's (ADR 0100).
fn mirror(nodes: &Nodes, s: &TrackSlot) {
    for bus in 1..=s.outs.count {
        if let Some(slot) = s.outs.tap(bus) {
            if let Some(mut t) = nodes.track(slot) {
                t.gain = s.gain;
                t.pan = s.pan;
                t.audible = s.audible;
                t.gain_ramp = s.gain_ramp;
                t.pan_ramp = s.pan_ramp;
            }
        }
    }
}

/// The track's own segment `[sub, end)` of the pass: instrument, clips and input, level
/// and balance, line, output.
#[allow(clippy::too_many_arguments)]
fn track_segment(
    nodes: &Nodes,
    ctx: &PassCtx,
    track: &cantus_core::TrackSnapshot,
    slot: usize,
    s: &mut TrackSlot,
    out: &mut TrackOut,
    ears: &mut Ears,
    sc: &mut Scratch,
    sub: usize,
    end: usize,
) {
    let m = end - sub;
    let done = ctx.p0 + sub;
    // The transport at the segment's first sample. A pass never crosses a loop wrap, so
    // this is the pass's transport moved on, never wrapped.
    let mut transport = ctx.transport.clone();
    transport.advance(sub as u64);
    let Scratch {
        mono,
        buf_l,
        buf_r,
        events,
        inter,
        ..
    } = sc;
    let mono = &mut mono[..m];
    let l = &mut buf_l[..m];
    let r = &mut buf_r[..m];
    // Played live while frozen (review 3): its render's blocks kept at the playhead.
    if s.frozen.is_none() {
        if let Some(h) = s.parked.clone() {
            crate::freeze::point(&h, &mut s.frozen_place, crate::freeze::frame_at(&transport));
        }
    }
    // Frozen on its own (ADR 0064): the render, in place of the instrument, the clips and
    // the input, then the same level and balance as live.
    if let Some(h) = s.frozen.clone() {
        let from = crate::freeze::frame_at(&transport);
        let playing = transport.is_playing();
        crate::freeze::point(&h, &mut s.frozen_place, from);
        let sounding = playing && from + (m as i64) > 0 && from < h.frames as i64;
        if sounding {
            let late = crate::freeze::read(&h, from, l, r, inter, ctx.offline);
            if late > 0 {
                nodes.stream_late.fetch_add(late as u64, Relaxed);
            }
        }
        return track_level(
            nodes, ctx, slot, s, out, l, r, sub, end, &transport, sounding,
        );
    }
    // Firmus is mono and is copied into both channels; Pulsus writes stereo directly,
    // because its pads are panned inside the instrument.
    let has_signal = match s.instrument {
        SlotInstrument::Firmus => {
            mono.iter_mut().for_each(|x| *x = 0.0);
            let sig = s.synth.process_add(mono);
            if sig {
                l.copy_from_slice(mono);
                r.copy_from_slice(mono);
            }
            sig
        }
        SlotInstrument::Pulsus => {
            l.iter_mut().for_each(|x| *x = 0.0);
            r.iter_mut().for_each(|x| *x = 0.0);
            if s.outs.count == 0 {
                s.drums.process_add(l, r)
            } else {
                // r37:drums — every bus in one sweep, the others into their taps (ADR 0100).
                let (drums, outs) = (&mut s.drums, &s.outs);
                let mut main = false;
                drums.process_buses(m, &mut |bus, off, a, b| {
                    main |= feed_bus(nodes, ctx.pass, outs, sub, bus, off, a, b, l, r);
                });
                main
            }
        }
        // r37:drums — a tap: what its source rendered into its bus this pass (ADR 0100).
        SlotInstrument::Tap => s.outs.take(ctx.pass, sub, l, r),
        SlotInstrument::Native => {
            l.iter_mut().for_each(|x| *x = 0.0);
            r.iter_mut().for_each(|x| *x = 0.0);
            let id = s.id;
            let outs = &s.outs; // r37:drums
            match s.native.as_mut() {
                Some(u) => {
                    // Where the song is at this segment's first sample, for the units
                    // that follow it (a hosted synth's arpeggiator).
                    let position = song_position_of(&transport, &ctx.snapshot, ctx.sample_rate);
                    u.unit.set_position(&position);
                    // A hosted instrument's automation in this segment, at its offsets
                    // into it (ADR 0057).
                    {
                        let crate::inst::NativeUnit {
                            unit, automation, ..
                        } = &mut **u;
                        automation.deliver(sub, end, |o, id, v| unit.automate(o, id, v));
                    }
                    let par = PoolPar {
                        forks: &nodes.forks,
                        on: ctx.split_voices,
                    };
                    // r41:fides-input — keyed (ADR 0154): its key's post-fader output, this
                    // pass, in mono — silence if that strip made none.
                    let keyed = match s.key.filter(|_| outs.count == 0) {
                        Some(k) => {
                            match nodes.read(&nodes.strips[k].key) {
                                Some(b) if b.pass == ctx.pass => {
                                    for (i, x) in mono.iter_mut().enumerate() {
                                        *x = (b.l[sub + i] + b.r[sub + i]) * 0.5;
                                    }
                                }
                                _ => mono.fill(0.0),
                            }
                            true
                        }
                        None => false,
                    };
                    // r37:drums — a unit with outputs of its own renders them in one sweep.
                    let sig = if keyed {
                        u.unit.process_input(l, r, mono, &par)
                    } else if outs.count == 0 {
                        u.unit.process_par(l, r, &par)
                    } else {
                        u.unit.process_buses(l, r, &mut |bus, off, a, b| {
                            feed_tap(nodes, ctx.pass, outs, sub, bus, off, a, b);
                        })
                    };
                    // r50:notes — the notes it made itself, to the tracks that take them
                    // (ADR 0191), each where in the segment it made it.
                    let at = ctx.clock + done as u64;
                    generated(&mut *u.unit, ears, &transport, at, m);
                    let late = u.unit.take_late_reads();
                    if late > 0 {
                        nodes.stream_late.fetch_add(late as u64, Relaxed);
                    }
                    // What found no room on its way into it, automated or not (review 2).
                    let lost = u.automation.take_dropped() + u.unit.take_dropped();
                    if lost > 0 {
                        nodes.dropped.fetch_add(lost, Relaxed);
                    }
                    let cut = u.unit.take_cut_notes();
                    if cut > 0 {
                        nodes.stream_cut.fetch_add(cut as u64, Relaxed);
                    }
                    let wakes = u.unit.take_stream_wakes();
                    if wakes > 0 {
                        nodes.stream_wakes.fetch_add(wakes as u64, Relaxed);
                    }
                    if ctx.probed.is_some() && ctx.probed == id {
                        match nodes.probe.try_borrow_mut() {
                            Some(mut p) => *p = Some(u.unit.telemetry()),
                            None => nodes.conflict(),
                        }
                    }
                    // A hosted instrument's own window: its gestures go to the host
                    // (ADR 0028), after the pass.
                    if let Some(track) = id {
                        for event in u.unit.param_events() {
                            if !events.push_event(Outgoing::Inst {
                                track,
                                event: *event,
                            }) {
                                nodes.drop_event();
                            }
                        }
                        u.unit.clear_param_events();
                    }
                    sig
                }
                None => false,
            }
        }
    };
    // fx/final — how long its native instrument has been silent (its outputs of its own
    // aside: a bus may sound while the main is silent, so such a unit never counts). A unit
    // may say it wrote when it wrote zeros (Chorda's stage runs on with no voice): with no
    // voice the samples themselves are looked at.
    if s.instrument == SlotInstrument::Native {
        let silent = s.outs.count == 0
            && (!has_signal
                || (s
                    .native
                    .as_ref()
                    .is_some_and(|n| n.unit.active_voices() == 0)
                    && l.iter().chain(r.iter()).all(|v| *v == 0.0)));
        s.inst_quiet = if silent {
            s.inst_quiet.saturating_add(m as u64)
        } else {
            0
        };
    }
    // Audio clips join the instrument's output, before the channel's level (ADR 0025 §3).
    let mut has_signal = rec::add_track_audio(
        None,
        &s.input,
        Some(track),
        has_signal,
        done,
        l,
        r,
        &transport,
        ctx.recording,
    );
    // The delay the track keeps (a bounce's, review 3): everything its source plays goes
    // through its line; what it monitors does not (heard as soon as it can be).
    if let Some(li) = s.source_line {
        if has_signal || nodes.line_ringing(Some(li)) {
            if !has_signal {
                l.iter_mut().for_each(|x| *x = 0.0);
                r.iter_mut().for_each(|x| *x = 0.0);
            }
            if let Some(mut line) = nodes.line(li) {
                line.run(l, r);
            }
            has_signal = true;
        }
    }
    // An external effect (ADR 0094 §5): the source goes out of the interface and is not heard
    // here; what comes back is the track's input, joined below. r36:external
    if let Some((_, stereo)) = s.send {
        if has_signal {
            let (sl, sr) = (&mut s.send_l[sub..end], &mut s.send_r[sub..end]);
            if stereo {
                sl.copy_from_slice(l);
                sr.copy_from_slice(r);
            } else {
                for ((o, a), b) in sl.iter_mut().zip(l.iter()).zip(r.iter()) {
                    *o = (a + b) * 0.5;
                }
            }
            s.send_dirty = true;
        }
        has_signal = false;
    }
    // The monitored input joins it, before the channel's level (ADR 0025 §4).
    let has_signal = {
        let input = if s.input.has {
            let b = nodes.input.try_borrow();
            if b.is_none() {
                nodes.conflict();
            }
            b
        } else {
            None
        };
        rec::add_track_audio(
            input.as_deref(),
            &s.input,
            None,
            has_signal,
            done,
            l,
            r,
            &transport,
            ctx.recording,
        )
    };
    track_level(
        nodes, ctx, slot, s, out, l, r, sub, end, &transport, has_signal,
    );
}

/// The track's segment after its source: its level and balance, its line, its output. A
/// freeze's or a bounce's render taps the source here (ADR 0064).
#[allow(clippy::too_many_arguments)]
fn track_level(
    nodes: &Nodes,
    ctx: &PassCtx,
    slot: usize,
    s: &mut TrackSlot,
    out: &mut TrackOut,
    l: &mut [f32],
    r: &mut [f32],
    sub: usize,
    end: usize,
    transport: &crate::transport::Transport,
    has_signal: bool,
) {
    let m = end - sub;
    let done = ctx.p0 + sub;
    if ctx.tap {
        match nodes.tap.try_borrow_mut() {
            Some(mut tap) => {
                if let Some(tap) = tap.as_mut() {
                    if has_signal {
                        tap.track_source(slot, done, l, r);
                    }
                }
            }
            None => nodes.conflict(),
        }
    }
    let line = s.line;
    let line_ringing = nodes.line_ringing(line);
    if !has_signal && !line_ringing {
        // Idle: nothing to mix, nothing to meter. What the pass already holds of this
        // track keeps its place; this stretch of it is silence.
        if out.active {
            out.l[sub..end].iter_mut().for_each(|x| *x = 0.0);
            out.r[sub..end].iter_mut().for_each(|x| *x = 0.0);
        }
        return;
    }
    if !out.active {
        out.l[..sub].iter_mut().for_each(|x| *x = 0.0);
        out.r[..sub].iter_mut().for_each(|x| *x = 0.0);
        out.active = true;
    }
    if !has_signal {
        // Idle, but its compensation line still holds what it played.
        l.iter_mut().for_each(|x| *x = 0.0);
        r.iter_mut().for_each(|x| *x = 0.0);
    }
    // The channel's own level and balance — not the pan law, which is applied once,
    // at the strip. At their defaults these are exactly unity.
    let (bl, br) = balance_gains(s.pan);
    let g = if s.audible { s.gain } else { 0.0 };
    let (mut gl, mut gr) = (g * bl, g * br);
    // Automated level or balance ramping (ADR 0027): applied here, sample by sample,
    // and what follows is at unity.
    if let Some(k0) = ctx.k0(transport.samples()) {
        if auto::ramp_track(s, k0, l, r) {
            (gl, gr) = (1.0, 1.0);
        }
    }
    if ctx.tap {
        match nodes.tap.try_borrow_mut() {
            Some(mut tap) => {
                if let Some(tap) = tap.as_mut() {
                    tap.track(slot, done, l, r, gl, gr);
                    // r37:drums — a tap's stem is its source's too: a track's stem is its
                    // instrument's every output (ADR 0100).
                    // r37:fixes — one into a pad's chain joins as the chain's output.
                    if let Some(src) = s.outs.source.filter(|_| !s.outs.into_chain) {
                        tap.track_add(src, done, l, r, gl, gr);
                    }
                }
            }
            None => nodes.conflict(),
        }
    }
    // A delayed edge: the level and balance first, then the line; what comes out is
    // added at unity (a multiplication by 1.0 changes nothing).
    if let Some(li) = line {
        for i in 0..m {
            l[i] *= gl;
            r[i] *= gr;
        }
        if let Some(mut line) = nodes.line(li) {
            line.run(l, r);
        }
        (gl, gr) = (1.0, 1.0);
    }
    // The output: exactly the product the serial engine added into its strip.
    let mut peak = s.peak;
    let (ol, or) = (&mut out.l[sub..end], &mut out.r[sub..end]);
    for i in 0..m {
        let sl = l[i] * gl;
        let sr = r[i] * gr;
        peak = peak.max(sl.abs()).max(sr.abs());
        ol[i] = sl;
        or[i] = sr;
    }
    s.peak = peak;
    // Into the master: the stems' Direct sum, as the master takes it (review 3).
    if ctx.tap && s.strip.is_none() {
        match nodes.tap.try_borrow_mut() {
            Some(mut tap) => {
                if let Some(tap) = tap.as_mut() {
                    tap.direct(done, ol, or);
                }
            }
            None => nodes.conflict(),
        }
    }
}
