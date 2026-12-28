//! # cantus-core
//!
//! The heart of Cantus: musical time, the project model, the command bus and playback
//! snapshots. This crate has **no I/O and no threads**; it is pure data and logic so it can
//! be tested exhaustively and embedded anywhere (the UI, the AI layer, scripts, tests).
//!
//! See `docs/adr/0004-command-bus.md`.

#![forbid(unsafe_code)]
#![warn(missing_debug_implementations)]

pub mod ara; // r36:ara (ADR 0097)
pub mod arrange; // r39:arrange (ADR 0113): sections, folders, lane modes
pub mod audio;
pub mod audio_edit; // r36:editor — the audio editor's edits as pure functions (ADR 0096)
pub mod audio_time;
pub mod automation;
pub mod bus;
pub mod chord_name; // r48:kits (ADR 0189): what a clip's chords are called
pub mod clip_gain;
pub mod clip_lanes;
pub mod clipboard;
pub mod command;
pub mod command_board; // fx3:contract (ADR 0131): Tabula's board commands // fx3:tabula — pub: apply_to_spec, referenced_ids
pub mod comp;
pub mod controller;
pub mod crossfade;
pub mod drumfeel; // r47:drummer (ADR 0183): each row's swing and humanise, the hat's map
pub mod drumgroove; // r46:grooves (ADR 0178): the drum groove library's model
pub mod drumgroove_capture; // r46:grooves
pub mod drumgroove_check; // r46:grooves
pub mod drumgroove_kit; // r46:grooves
pub mod drumgroove_lib; // r46:grooves
pub mod drumgroove_text; // r46:grooves
pub mod drumsong; // r46:drum-song (ADR 0179): song blocks for drums
pub mod drumsong_vary; // r46:drum-song: Vary
pub mod effect;
pub mod external;
pub mod external_emulation; // r36:external (ADR 0095): virtual MCU and HUI units
pub mod external_hui; // r36:external
pub mod external_mcu; // r36:external
pub mod external_surface; // r36:external
pub mod external_unit; // r36:external (ADR 0094)
mod external_unit_cmd; // r36:external
pub mod freeze;
pub mod fx;
pub mod groove;
pub mod harmony; // r34:tools (ADR 0082): chords, charts, voicings, the music linter
pub mod inst;
pub mod inst_out; // r40:p3 (ADR 0123): an instrument's named outputs — mics, perspectives, pads
pub mod instrument;
pub mod links;
pub mod make; // r46:clip-make (ADR 0180): made clips — a riser over a source, re-rendered
pub mod mix_cmd; // r36:mix (ADR 0093)
pub mod mix_scene; // r36:mix
pub mod mix_snap; // r36:mix
pub mod model;
pub mod modulator;
pub mod notation;
pub mod note_art; // r42:contract (ADR 0158): the note's articulation and bow
pub mod note_step; // r48:motor (ADR 0188): its chance, repeat, pan and fine pitch
pub mod notefx;
mod notefx_cmd;
pub mod notes_from; // r50:notes (ADR 0191): the notes of one track playing another
pub mod padout; // r37:drums (ADR 0100): instruments with several outputs, split to strips
pub mod pads;
pub mod pattern;
pub mod pitch;
pub mod play_profile; // r45:roll (ADR 0170): the note's techniques
pub mod play_profile_inst; // r45:roll (ADR 0170): each instrument's playing profile
pub mod play_profile_map; // r45:roll (ADR 0170): a hosted instrument's technique map
pub mod rec_tap; // r40:pads (ADR 0118): Record before FX · after FX
pub mod record_mode; // r36:record (ADR 0092): the recording mode's plan and edit lock
pub mod ripple; // r40:ripple (ADR 0116): insert and delete time, the section drag
pub mod ripple_bars; // r40:ripple
pub mod ripple_cues; // r40:fix-d (R2-B2): the mixer's scenes kept through a time edit
mod ripple_marks; // r40:ripple
pub mod ripple_mode; // r40:ripple
pub mod ripple_tempo; // r40:ripple
pub mod routing;
pub mod rudiment; // r47:drummer (ADR 0183): flams, drags, ruffs and rolls as strokes
pub mod scale;
pub mod sectio; // r37:piano (ADR 0099): Exemplar's slicer
pub mod sectio_ops; // r37:piano
pub mod session; // r33:session (ADR 0076)
pub mod snapshot;
pub mod starting;
pub mod starting_user; // fx3:start
pub mod tab; // r45:roll-views (ADR 0172): tablature, the tuning and the fingering rule
pub mod tempo;
pub mod time;
pub mod tuning; // r42:contract (ADR 0155): the project's tuning
pub mod tuning_cmd; // r42:contract
pub mod tuning_mts; // r42:tuning — the MIDI Tuning Standard, read and written
pub mod tuning_scala; // r42:tuning — Scala `.scl` and `.kbm`, read and written
pub mod tuning_temper; // r42:tuning — the named temperaments' tables
pub mod vca; // r36:mix
pub mod warp;

pub use arrange::{ArrangeCommand, FolderId, LaneMode, Section, SectionId, TrackFolder}; // r39:arrange
pub use audio::{
    AudioRegion,
    AudioSource,
    ClickMode,
    ClickSound,
    DeviceOut,
    FadeCurve,
    MonitorMode,
    Provenance,
    RecordSettings,
    SourceMarker,
    SourceMarks,
    SourceRegion, // r36:editor
    TakeMode,
    TrackInput,
    MAX_DEVICE_OUT, // r47:inserts
};
pub use automation::{AutoLane, AutoMode, AutoPoint, AutoRange, AutoTarget, Automation, Shape};
pub use bus::{AuditEntry, AuditKind, CommandBus, HistoryEntry, HistoryMark, MergeKey};
pub use clip_lanes::{ClipLane, CtlEvent, LaneKind};
pub use command::{Command, CommandError, Origin};
pub use effect::{
    eq_key, EffectKind, EffectParamInfo, EffectSlot, EffectSpec, ExternalPlugin, PluginFormat,
    PluginState, EQ_BANDS, EQ_BAND_FIELDS,
};
pub use external::PluginIsolation;
pub use external_unit::{ExternalLink, ExternalUnit, ExternalUnitId}; // r36:external
pub use freeze::{FreezeTarget, Frozen};
pub use fx::aula::IrFile; // r39:conv
pub use fx::tabula::{Board, Pedal, PedalId}; // fx3:contract
pub use groove::{ClipGroove, Groove, GrooveId, GrooveSource, SwingGrid};
pub use inst::{InstParamInfo, InstrumentKind, NativeSpec};
pub use inst_out::{OutputFamily, OutputId, OutputSlot}; // r40:p3
pub use instrument::{
    FirmusParam, FirmusParams, InstrumentParam, InstrumentSpec, ParamInfo, Waveform,
};
pub use model::STRIP_DELAY_MAX_MS; // r46:input-well
pub use model::{
    apply_width, balance_gains, db_to_linear, linear_to_db, pan_gains, pitch_name, pitch_to_hz,
    AudioSourceId, Clip, ClipId, ClipWindow, Color, Dock, EffectId, EqBand, EqField, GroupId,
    Lateness, LinkId, LoopRegion, Master, MixerStrip, ModulatorId, Note, NoteId, PanLaw, Pitch,
    Project, Send, SendTap, StripEq, StripGroup, StripId, Track, TrackColours, TrackIcon, TrackId,
    Velocity, DEFAULT_RIGHT_DOCK, DEFAULT_STRIPS, EQ_MAX_GAIN_DB, EQ_MAX_HZ, EQ_MAX_Q, EQ_MIN_HZ,
    EQ_MIN_Q, MAX_GAIN_DB, MAX_INSERTS, MAX_SENDS, MAX_TRACK_HEIGHT, MAX_WIDTH, MIN_GAIN_DB,
    MIN_TRACK_HEIGHT,
};
pub use modulator::{ModHost, ModKind, ModRoute, ModSource, Modulator};
pub use notation::{ClefChoice, ReadingGrid, ScoreSettings, StaffChoice};
pub use notefx::{NoteEffect, NoteFxId, NoteFxKind, NoteFxType};
pub use pads::{
    DrumPad, KitField, KitSettings, Lanes, PadField, PadId, PadLayer, PadParamInfo, PadVoice,
    PulsusParams, RoundRobin, SampleData, StreamRef, CHOKE_GROUPS, MAX_LAYERS, PULSUS_MODEL,
};
pub use rec_tap::RecordTap; // r40:pads
pub use scale::{Key, ScaleKind};
pub use snapshot::{AudioClipSnapshot, NoteEvent, Snapshot, StripSnapshot, TrackSnapshot};
pub use tempo::{Marker, MarkerId, MetreChange, TempoMap, TempoPoint};
pub use time::{Ticks, TimeSignature, PPQ};
