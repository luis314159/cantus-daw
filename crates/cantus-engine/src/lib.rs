//! # cantus-engine
//!
//! The real-time audio engine. [`Processor`] runs on the audio thread and follows the
//! rules in ADR 0005; [`EngineHandle`] is what the application talks to; [`render`]
//! drives the same processor offline for bit-identical bounces; [`midi`] feeds hardware
//! MIDI into the engine from its own threads.

// Every `unsafe` the engine needs (OS calls, the pool's cells) lives in `cantus-rt`.
#![forbid(unsafe_code)]

pub mod automation;
pub mod backend;
pub mod chain_room; // r47:inserts — room for chains of any length (ADR 0181)
mod clip_env;
pub mod dance; // r35 contract — what a dancer tells the screen (ADR 0087)
pub mod device_check; // r50:desk — a recovery's side of the devices (ADR 0192)
pub mod devices;
pub mod effects;
pub mod external_out; // r36:external (ADR 0094): the units' MIDI ports
pub mod external_ping; // r36:external (ADR 0094)
pub mod external_presence; // r36:external (ADR 0094): availability and re-based trips
pub mod external_sysex; // r36:external (ADR 0095): a surface's SysEx
pub mod freeze;
pub mod fx;
pub mod graph;
pub mod hotplug;
pub mod inst;
pub mod listen; // r34:listen — range renders, analysis taps, checkpoints (ADR 0083)
pub mod loopback;
pub mod make; // r46:clip-make (ADR 0180): made clips' renders
pub mod master_tap; // r35:stage — the master for the stage's visualiser (ADR 0091)
pub mod messages;
pub mod midi;
pub mod modulator;
pub mod mts; // r42:tuning-face — ExternalTuning on MTS-ESP (ADR 0156)
pub mod need_mailbox; // integration of round 39: a request too large for the event (ADR 0112)
pub mod notefx;
pub mod padout; // r37:drums (ADR 0100): instruments with several outputs
pub mod parts; // r39:memory — what a track slot holds only while its track uses it (ADR 0107)
pub mod pdc;
pub mod pitch;
pub mod preview;
pub mod processor;
pub mod profile;
pub mod pulsus_kit;
pub mod record_mode; // r36:record — the baked master (ADR 0092 §3)
pub mod recorder;
pub mod render;
pub mod report; // r39:memory — the block's report in a mailbox of its own (ADR 0107)
pub mod routing;
pub mod samples;
pub mod sched;
pub mod stems;
pub mod transport;
pub mod tuning; // r42:contract (ADR 0155, 0156): the tuning's engine side and the MTS-ESP seam
pub mod warp;

pub use automation::Runtime as AutomationRuntime;
pub use backend::{output_devices, AudioConfig, DeviceInfo, EngineError, EngineHandle};
pub use devices::{DeviceLatency, DeviceState, DriverInfo, InputDeviceInfo};
pub use effects::{
    comp_settings, delay_settings, eq_bands, EffectMemory, EffectUnit, MemoryNeed, NeedTicket,
}; // r40:delay: delay_settings
pub use fx::{FxNote, FxParamEvent, FxUnit, SongPosition, Telemetry, Wire, TELEMETRY_LEN};
pub use inst::{
    hosted_key, Controller, InstrumentUnit, NativeUnit, NoteExpression, NoteOn, UnitKind,
};
pub use loopback::{LoopbackError, LoopbackResult};
pub use messages::{
    CaptureTarget, ControlInput, EngineEvent, EngineMessage, EngineStats, LiveChoice,
    MasterLoudness, Meters, MidiEvent, NoteInput, Received, ANALYSER_SAMPLES, CAPTURE_SAMPLES,
    MAX_BLOCK_FRAMES, MAX_LIVE_ECHO, MAX_SENDS_PER_STRIP, MAX_STRIPS, MAX_TRACKS,
};
pub use midi::{list_ports, Heard, MidiInputs, MidiOutputs, MidiSender, MidiTap};
pub use processor::monitor::{InsertSet, LowLatency};
pub use processor::{Processor, Workers};
pub use profile::{BlockHistogram, Culprit, Dropout};
pub use recorder::{
    FinishedTake, LivePeaks, RecordLatency, RecordMark, RecordRings, MAX_INPUTS, PEAK_FRAMES,
};
pub use render::{
    render, render_to_wav, render_with_instruments, render_with_progress, render_with_units,
    write_wav, RenderError, RenderOptions, RenderProgress, Rendered,
};
pub use samples::{ClipRender, SampleCache, SampleStatus}; // r36:ara: ClipRender
pub use stems::{
    render_stems, render_stems_hosted, render_stems_to_folder, render_stems_to_folder_with,
    stem_file_name, Stem, StemOptions, StemSource, StemSpec, StemsDone, StemsError,
};
pub use transport::Transport;
