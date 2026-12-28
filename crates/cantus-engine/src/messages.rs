//! Messages crossing the UI ⇄ audio-thread boundary. Everything here is `Send`, fixed-size
//! (no heap allocation in the audio thread) and travels over `rtrb` SPSC ring buffers.

use crate::effects::EffectUnit;
use cantus_core::{EffectId, Snapshot, StripId, Ticks, TrackId};
use std::sync::Arc;

/// The session view's messages and events (round 33, ADR 0076).
#[path = "session.rs"]
pub mod session;
pub use session::{ScenePhase, SessionEvent, SessionMsg, SlotPhase, MAX_SESSION_EVENTS};

/// Hard limits that let the audio thread pre-allocate everything (ADR 0005). A snapshot
/// with more is played up to the limit and the rest is refused and counted
/// (`EngineStats::refused_tracks`, `refused_strips`), never dropped silently.
pub const MAX_TRACKS: usize = 256;
/// Mixer strips the engine can hold, buffers preallocated for each.
pub const MAX_STRIPS: usize = 256;
// r37:fixes — the model refuses a split or a chain past these (`padout::Refusal::NoRoom`).
const _: () = assert!(
    MAX_TRACKS == cantus_core::padout::ENGINE_TRACKS
        && MAX_STRIPS == cantus_core::padout::ENGINE_STRIPS
);
pub const MAX_BLOCK_FRAMES: usize = 8192;
/// Most tracks that play the live notes besides the live track (multitrack MIDI
/// recording: every armed instrument track sounds).
pub const MAX_LIVE_ECHO: usize = 8;
// r47:inserts - no fixed number of inserts per strip any more (ADR 0181): a chain's room is
// `crate::chain_room`, made off the audio thread as songs need it.
/// Sends per strip, preallocated on the audio thread like everything else.
pub const MAX_SENDS_PER_STRIP: usize = cantus_core::MAX_SENDS;
/// Effect units the engine can hold before a snapshot claims them.
pub const MAX_PENDING_EFFECTS: usize = 256;
/// Messages the engine drains per block at most; the rest wait for the next block.
pub const MAX_MESSAGES_PER_BLOCK: usize = 256;
/// The recorder's ring: interleaved stereo samples, four seconds at 48 kHz. The UI drains
/// it every frame, so this is the slack for a UI that stalls, not a buffer that fills.
pub const CAPTURE_SAMPLES: usize = 48_000 * 2 * 4;
/// The analyser's ring: pairs of (input, output) mono samples of the effect being looked
/// at. Half a second of slack at 48 kHz.
pub const ANALYSER_SAMPLES: usize = 48_000;
/// Bands an EQ reports its dynamic gain for.
pub const METERED_EQ_BANDS: usize = cantus_core::EQ_BANDS;

/// What the mix recorder is taking: nothing, the master (after its fader and polarity,
/// before the metronome), or one strip after its fader.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum CaptureTarget {
    #[default]
    Off,
    Master,
    Strip(StripId),
}

/// A raw MIDI channel message (channel nibble kept in `status`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct MidiEvent {
    pub status: u8,
    pub data1: u8,
    pub data2: u8,
}

impl MidiEvent {
    pub fn note_on(pitch: u8, velocity: u8) -> Self {
        MidiEvent {
            status: 0x90,
            data1: pitch,
            data2: velocity,
        }
    }

    pub fn note_off(pitch: u8) -> Self {
        MidiEvent {
            status: 0x80,
            data1: pitch,
            data2: 0,
        }
    }
}

/// UI → engine.
#[derive(Debug)]
pub enum EngineMessage {
    /// r42:tuning — the MTS-ESP master's table (ADR 0156): read each block by the tracks
    /// whose tuning is `External`. The handle keeps every one it sent, so the audio thread
    /// never drops the last of one.
    SetExternalTuning(Arc<dyn crate::tuning::ExternalTuning>),
    /// Run an external unit's latency ping (ADR 0094): the transport must be stopped. The
    /// job comes back as [`EngineEvent::PingDone`], finished or refused. r36:external
    StartPing(Box<crate::external_ping::PingJob>),
    /// A freshly compiled project snapshot. The engine keeps it until the next one. Its
    /// graph plan is the engine's current one when the routing has not changed; otherwise
    /// the engine compiles it in place (allocation-free) — the UI sends
    /// [`Self::SetSnapshotPlanned`] instead when the routing changed.
    SetSnapshot(Arc<Snapshot>),
    /// A snapshot with its graph plan, compiled on the UI thread because its routing
    /// changed (`crate::graph::compile`, ADR 0031 §1.2). The plan it replaces comes back as
    /// [`EngineEvent::GarbagePlan`].
    SetSnapshotPlanned(Arc<Snapshot>, Box<crate::graph::GraphPlan>),
    /// The automation runtime for the snapshot that follows (ADR 0027), built by
    /// `crate::automation::Runtime::build`; `None` for a snapshot without automation. Must
    /// precede its snapshot. The one it replaces comes back as
    /// [`EngineEvent::GarbageAutomation`].
    Automation(Option<Box<crate::automation::Runtime>>),
    /// An effect instance for an id the engine has not seen yet. Must precede the
    /// snapshot that references it.
    AddEffect(Box<EffectUnit>),
    /// A new instance for an id the engine already runs (a hosted plug-in restarted, or
    /// taken out while it restarts): swapped in where the old one was, the old one stopped
    /// and handed back, and delay compensation planned again for the new latency.
    ReplaceEffect(Box<EffectUnit>),
    /// fx3:contract — a pedal built off the audio thread for a board the engine runs (ADR
    /// 0131): the board adopts it (`FxUnit::adopt`), or it comes back as
    /// [`EngineEvent::GarbageEffect`]. Must precede the snapshot whose board holds it.
    AddPedal {
        effect: EffectId,
        pedal: cantus_core::fx::tabula::PedalId,
        unit: Box<EffectUnit>,
    },
    /// fx3:contract — feed the open pedal editor's telemetry (`Meters::fx_pedal`) from
    /// this pedal of the analysed board ([`Self::SetAnalyser`]), or stop (`None`).
    SetAnalysedPedal(Option<cantus_core::fx::tabula::PedalId>),
    /// A native instrument's unit for one track (ADR 0023). Must precede the snapshot in
    /// which that track hosts that kind.
    AddInstrument(Box<crate::inst::NativeUnit>),
    /// A unit in place of the one the engine runs for the same track and kind (a hosted
    /// instrument restarted with another latency, ADR 0028): swapped in at once, the old
    /// one stopped and handed back, compensation planned again. Waits like
    /// [`Self::AddInstrument`] when no snapshot holds that track and kind yet.
    ReplaceInstrument(Box<crate::inst::NativeUnit>),
    /// A part a track slot holds only while its track uses it (ADR 0107) — a Pulsus kit, a
    /// note-effect chain — built off the audio thread (`crate::parts`) and sent before a
    /// snapshot that uses more of them than the engine holds, or in answer to
    /// [`EngineEvent::PartsNeed`]. The engine keeps every part it is given and moves them
    /// between its slots; it never frees one.
    AddPart(crate::parts::SlotPart),
    /// Track and strip slots' pass buffers (ADR 0107), sent before a snapshot with more
    /// tracks or strips than the engine has slots provisioned for, or in answer to
    /// [`EngineEvent::CellsNeed`]: swapped into the next bare slots, the bare ones handed
    /// back as [`EngineEvent::GarbageCells`].
    Cells(Box<crate::parts::SlotCells>),
    /// r47:inserts - room for longer chains on every strip slot and the master (ADR 0181),
    /// sent before a snapshot whose longest chain the engine has no room for, or in answer
    /// to [`EngineEvent::ChainNeed`]: swapped in between passes, the old room handed back
    /// as [`EngineEvent::GarbageChains`]. A room no larger than the engine's comes back
    /// untouched.
    ChainRoom(Box<crate::chain_room::ChainRoom>), // r47:inserts
    /// Report this track's instrument telemetry in `Meters::inst` (its editor is open).
    SetInstrumentProbe(Option<TrackId>),
    Play,
    Stop,
    /// Jump to an absolute position (works while playing or stopped).
    Seek(Ticks),
    /// Jump to a fractional tick: the one a whole sample of the song falls on, so a render
    /// started there meets every event on the sample a render from the top does (a range
    /// render's pre-roll, round 34, ADR 0083). // r34:listen
    SeekFrac(f64), // r34:listen
    /// Live note from the computer keyboard, played on the given track.
    NoteOn {
        track: TrackId,
        pitch: u8,
        velocity: u8,
    },
    NoteOff {
        track: TrackId,
        pitch: u8,
    },
    /// Raw MIDI (hardware inputs use a dedicated queue; this variant serves tests).
    Midi(MidiEvent),
    /// Track that receives hardware MIDI and is recorded into.
    SetLiveTrack(Option<TrackId>),
    /// The zone layout of the MPE input ports, `None` when no port is MPE (ADR 0080). // r33:mpe
    SetMpe(Option<cantus_core::model::note_expr::zones::MpeZones>), // r33:mpe
    /// Tracks that also play every live note (and controller) the live track gets: the
    /// armed instrument tracks of a recording pass, so each is heard as it is recorded
    /// into (multitrack MIDI recording, as Cubase and Logic do it). Only the live track's
    /// notes are reported back; an entry equal to the note's own track is skipped.
    SetLiveEcho([Option<TrackId>; MAX_LIVE_ECHO]),
    /// While recording, live notes are reported back as [`EngineEvent::NoteInput`].
    SetRecording(bool),
    /// Low-latency monitoring (round 29, ADR 0064 §4): on with the limit an insert's
    /// latency may reach on a monitored path (samples), or off (`None`).
    SetLowLatency(Option<u32>),
    /// Start, switch or stop the mix recorder. Samples go into the capture ring the
    /// processor was built with; without one this does nothing.
    SetCapture(CaptureTarget),
    /// Feed the analyser from this effect's input and output (the editor that is open), or
    /// stop feeding it.
    SetAnalyser(Option<EffectId>),
    /// r40:pads — *Hear the key* (ADR 0118): the keyed insert whose key the strip plays in
    /// place of its signal, or none. Monitor state: never saved, never in a render.
    SetHearKey(Option<EffectId>),
    /// Copy these Speculums' signals into the scope rings (ADR 0056): entry `i` feeds ring
    /// `i`; `None` leaves a ring idle. Every frame of a watched slot reaches its ring.
    WatchScopes([Option<EffectId>; crate::fx::speculum::MAX_SCOPES]),
    /// Scope ring `index`'s writing end (ADR 0107): made by the backend the first time a
    /// Speculum is watched in it, sent before the [`Self::WatchScopes`] that uses it — eight
    /// rings of 1 024 chunks were 4.4 MB held from the start whether a scope was ever looked
    /// at or not. Each index is sent once.
    ScopeRing {
        index: usize,
        ring: rtrb::Producer<crate::fx::speculum::ScopeChunk>,
    },
    /// Release every voice on every track immediately.
    Panic,
    /// Longer delay-compensation lines, answering [`EngineEvent::PdcNeed`]. The engine
    /// swaps them in for free short ones and sends those back as
    /// [`EngineEvent::GarbageLines`].
    PdcLines(Vec<crate::pdc::DelayLine>),
    /// Memory for one effect, answering [`EngineEvent::EffectNeed`]. The effect switches to
    /// the setting that needed it when it arrives; what it replaces comes back as
    /// [`EngineEvent::GarbageMemory`].
    EffectMemory {
        effect: EffectId,
        /// fx3:contract — for one of a board's pedals (`None`: the effect itself).
        pedal: Option<cantus_core::fx::tabula::PedalId>,
        memory: crate::effects::EffectMemory,
    },
    /// Rings for the armed tracks of the next recording pass (ADR 0025). The old set, if
    /// any, comes back as [`EngineEvent::GarbageRecorder`].
    AttachRecorder(Box<crate::recorder::RecordRings>),
    /// Stop writing into the rings and hand them back.
    DetachRecorder,
    /// Audition a sample from the browser (ADR 0030), replacing any audition playing;
    /// `None` fades the audition out. A sample the voice lets go of comes back as
    /// [`EngineEvent::GarbagePreview`].
    Preview(Option<(Arc<cantus_core::SampleData>, f32)>),
    /// The audition's level from now on, ramped in while it plays — never started again
    /// (round 39, fixes). // r39:fixes
    PreviewGain(f32),
    /// Where the take begins when recording starts with a count-in (`ClickMode::CountInOnly`
    /// clicks only before it); `None` when not counting in.
    SetRecordStart(Option<Ticks>),
    /// The devices' round trip (the output's latency and the input's), in frames: what
    /// was played in that time was played against the backing as it was (round 29's third
    /// review: a heard-latency move shifts a take only once the musician can hear it).
    SetDeviceRoundTrip(u32),
    /// The session view (round 33, ADR 0076): a launch, a release, a stop, back to the
    /// arrangement, a recording into a slot, arrangement record.
    Session(SessionMsg),
}

/// Peak meters for one block. Track order matches the snapshot's track order.
#[derive(Clone, Debug)]
pub struct Meters {
    pub master: [f32; 2],
    pub track_count: usize,
    /// Each track's own output, before its strip: what the arrangement header shows.
    pub tracks: [f32; MAX_TRACKS],
    pub strip_count: usize,
    /// Each strip after its fader: what the mixer shows (the louder of its two sides).
    pub strips: [f32; MAX_STRIPS],
    /// Each strip after its fader, left and right apart (r51:w-editors): a strip panned
    /// hard left reads on the left only. `strips` is the larger of the two, to the bit.
    pub strip_lr: [[f32; 2]; MAX_STRIPS],
    /// Each strip's compressor gain reduction, dB (positive): the deepest of its working
    /// compressors in the block, 0 without one.
    pub strip_gr: [f32; MAX_STRIPS],
    /// Each strip's delay compensation, in frames (ADR 0176): how much its own inserts
    /// delay it (`own`), and how long what enters it is held to line up with the latest
    /// path (`wait`, ADR 0018's arrival). What the input row's clock shows. // r46:input-well
    pub strip_own: [u32; MAX_STRIPS], // r46:input-well
    pub strip_wait: [u32; MAX_STRIPS], // r46:input-well
    /// The inserts low-latency monitoring bypasses (ADR 0064 §4), every one: each strip's, by
    /// their places in its chain, and the master's.
    pub strip_ll_off: [crate::processor::monitor::InsertSet; MAX_STRIPS],
    pub master_ll_off: crate::processor::monitor::InsertSet,
    /// The analysed EQ's dynamic gain per band, dB.
    pub eq_deltas: [f32; METERED_EQ_BANDS],
    /// The analysed compressor's last block: input peak, output peak (linear), and gain
    /// reduction (dB).
    pub comp: [f32; 3],
    /// The analysed plug-in's telemetry (`crate::fx::FxUnit::telemetry`).
    pub fx: crate::fx::Telemetry,
    /// Whose `fx` is: the unit's id and kind when it was read (`None` before any). The
    /// readings stay until the next analysed unit reports, so an editor opened on another
    /// effect, or on a unit replaced under the same id, is shown another kind's numbers
    /// until then unless it checks this (2026-11-27: Multiplex read another kind's slot 22
    /// as its sample rate, 1.52 Hz, and a clamp in its curve panicked in the soak).
    pub fx_of: Option<(cantus_core::EffectId, cantus_core::EffectKind)>,
    /// fx3:contract — the analysed board's open pedal's telemetry
    /// (`EngineMessage::SetAnalysedPedal`; `FxUnit::pedal_telemetry`).
    pub fx_pedal: crate::fx::Telemetry,
    /// The probed track's instrument telemetry (`crate::inst::InstrumentUnit::telemetry`).
    pub inst: crate::inst::Telemetry,
    /// Each input channel's peak this block (ADR 0025); the first `input_count` are live.
    pub input_count: usize,
    pub inputs: [f32; crate::recorder::MAX_INPUTS],
    /// The master chain's gain reduction, dB (positive), the deepest of its dynamics.
    pub master_gr: f32,
    /// The master's loudness as it leaves the master strip (ADR 0052): what the top bar's
    /// meter shows in its LUFS mode. Metering reads the mix and never writes it.
    pub master_loudness: MasterLoudness,
}

/// The master's loudness (BS.1770-4 / EBU R128, `cantus_dsp::terminus::loudness`): LUFS
/// momentary (400 ms), short-term (3 s) and integrated since playback started — minus
/// infinity until each has a window to measure — and the true peak of the last block,
/// linear (0 in silence).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct MasterLoudness {
    pub momentary: f32,
    pub short_term: f32,
    pub integrated: f32,
    pub true_peak: f32,
}

impl Default for MasterLoudness {
    fn default() -> Self {
        MasterLoudness {
            momentary: f32::NEG_INFINITY,
            short_term: f32::NEG_INFINITY,
            integrated: f32::NEG_INFINITY,
            true_peak: 0.0,
        }
    }
}

impl Default for Meters {
    fn default() -> Self {
        Meters {
            master: [0.0; 2],
            track_count: 0,
            tracks: [0.0; MAX_TRACKS],
            strip_count: 0,
            strips: [0.0; MAX_STRIPS],
            strip_lr: [[0.0; 2]; MAX_STRIPS], // r51:w-editors
            strip_gr: [0.0; MAX_STRIPS],
            strip_own: [0; MAX_STRIPS],  // r46:input-well
            strip_wait: [0; MAX_STRIPS], // r46:input-well
            strip_ll_off: [Default::default(); MAX_STRIPS],
            master_ll_off: Default::default(),
            eq_deltas: [0.0; METERED_EQ_BANDS],
            comp: [0.0; 3],
            fx: [0.0; crate::fx::TELEMETRY_LEN],
            fx_of: None,
            fx_pedal: [0.0; crate::fx::TELEMETRY_LEN], // fx3:contract
            inst: [0.0; crate::inst::TELEMETRY_LEN],
            input_count: 0,
            inputs: [0.0; crate::recorder::MAX_INPUTS],
            master_gr: 0.0,
            master_loudness: MasterLoudness::default(),
        }
    }
}

/// Real-time instrumentation (idea.md §12). Updated every block.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct EngineStats {
    pub sample_rate: f64,
    pub block_frames: usize,
    /// Wall time of the last callback in microseconds.
    pub last_block_us: f64,
    /// Worst callback since the stream started.
    pub max_block_us: f64,
    /// last_block_us / block budget. > 1.0 means the block overran.
    pub load: f32,
    pub overruns: u64,
    /// Messages the UI sent that could not be delivered (queue full).
    pub dropped_events: u64,
    pub active_voices: usize,
    pub blocks_processed: u64,
    /// Recorder samples dropped because the capture ring was full.
    pub capture_overruns: u64,
    /// Streamed voices that ended early because their sample's next block was not read
    /// from disk in time (ADR 0050 §5): each faded out over 5 ms.
    pub stream_late: u64,
    /// Notes that played only the start of a streamed sample, read faster than streaming
    /// serves (third review #9): decided at the note's start, the same offline.
    pub stream_cut: u64,
    /// Times streamed voices woke the stream reader: a non-blocking system call on the
    /// audio thread (`WakeByAddressSingle`, a futex wake, `semaphore_signal`), only when the
    /// reader is needed sooner than its next look (ADR 0050 §4, fourth review #1).
    pub stream_wakes: u64,
    /// Strip passes a pad's chain (ADR 0100 §6) rested: nothing came in, nothing rang and
    /// every insert was at rest, so none ran — what a chain at rest costs. // r37:drums
    pub chain_rests: u64, // r37:drums
    /// Strip passes any strip with inserts rested, pad chains included (round 38): nothing
    /// came in, no key, no note, nothing rang and every insert that runs was at rest.
    pub strip_rests: u64,
    /// Passes the master chain rested (round 38): a silent mix in and every insert at rest.
    pub master_rests: u64,
    /// Delay compensation: how far the output lags the engine's position, in samples —
    /// the latency of the slowest path to the master. The position the engine reports as
    /// heard (`EngineEvent::Position::heard`), the click and recorded notes all allow for
    /// it (ADR 0022).
    pub latency_samples: u64,
    /// Edges that needed compensation and found no free delay line.
    pub pdc_unserved: u64,
    /// Drum tracks waiting for a Pulsus kit (ADR 0107): zero wherever the parts are sent
    /// before the snapshot that needs them, as the application and every render do.
    pub kits_waiting: u64,
    /// Tracks with note effects waiting for their chain (ADR 0107), bypassed meanwhile:
    /// zero wherever the parts are sent ahead, as for kits.
    pub note_fx_waiting: u64,
    /// A snapshot waiting for its slots to be provisioned (1) or none (0): zero wherever the
    /// cells are sent ahead (ADR 0107).
    pub cells_waiting: u64,
    /// r47:inserts — strips routed to a device output this device has not: played on the
    /// master instead (ADR 0181 §7), for the interface to say so.
    pub outputs_fallen: u64,
    /// The input ring held more than its target (the input device's clock runs fast
    /// against the output's): frames thrown away to catch up (ADR 0025 §10).
    pub input_dropped: u64,
    /// The input ring ran short (the input's clock runs slow, or it stalled): frames the
    /// processor made up by holding the last one.
    pub input_repeated: u64,
    /// Recorded frames lost because a track's recording ring was full (the disk fell
    /// behind); each loss is also reported as `RecordMark::Overflow`.
    pub record_overflow: u64,
    /// How long the input frames the processor pops have waited since their buffer
    /// arrived, in frames, smoothed (`crate::devices::queue_wait`); 0 without an input.
    /// Part of the latency a recorded take is moved by (ADR 0025 §7).
    pub input_queue: f64,
    /// Every block's wall time since the processor was built (`crate::profile`): the
    /// callback's distribution, not just its last and worst.
    pub histogram: crate::profile::BlockHistogram,
    /// The latest block that overran, and the node that ran longest in it — the dropout
    /// detector's blame (`crate::profile::Dropout`).
    pub last_dropout: Option<crate::profile::Dropout>,
    /// The snapshot's tracks and strips past [`MAX_TRACKS`] and [`MAX_STRIPS`]: not
    /// played. Zero in every project the application can make; a file or an import with
    /// more is told, not silently cut.
    pub refused_tracks: u64,
    pub refused_strips: u64,
    /// Graph plans compiled on the audio thread (in place, allocation-free) because a
    /// snapshot whose routing changed came without one — a test, or a full queue. The
    /// application sends the plan, so this stays at zero there.
    pub plans_compiled: u64,
    /// System calls the real-time path makes by permission (the amended ADR 0005 rule 3):
    /// raising the callback's thread once per stream start (ADR 0031 R1), and from Phase 1
    /// the pool's idle → busy wakes.
    pub wakes: u64,
    /// Borrows of a node's state or output that failed (ADR 0031 §2.7): a scheduler bug if
    /// ever non-zero — the node was skipped as silence rather than waited for.
    pub schedule_conflicts: u64,
    /// The pool's live workers that have started (promoted themselves) and joined; 0 is
    /// the serial engine.
    pub workers: u32,
    /// The last block ran on the pool (`false`: the callback alone — no workers, the
    /// adaptive rule's quiet blocks, or one long chain).
    pub parallel: bool,
    /// Instruments' voice forks published to the pool (ADR 0038), and the voice jobs the
    /// pool's other threads took from them, since the processor was built.
    pub voice_forks: u64,
    pub voice_jobs_helped: u64,
    /// Low-latency monitoring as last planned (round 29, ADR 0064 §4).
    pub low_latency: crate::processor::monitor::LowLatency,
}

/// A live note the engine saw while recording, stamped with the position being **heard**
/// when it came in — where the player put it (ADR 0022).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct NoteInput {
    pub track: TrackId,
    pub tick: Ticks,
    pub pitch: u8,
    /// 0 = note off.
    pub velocity: u8,
    /// A note-off's release velocity (0 none given, ADR 0068).
    pub release: u8,
}

/// A live controller the engine saw while recording (ADR 0068): pitch bend, channel
/// pressure or a CC, as a lane's position (0…1, the bend's centre 0.5), stamped with the
/// position being heard — what a recorded clip's lanes are made of.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ControlInput {
    pub track: TrackId,
    pub tick: Ticks,
    pub kind: cantus_core::LaneKind,
    pub value: f32,
}

/// r50:notes — what an armed track received while recording (ADR 0191), and the lap of the loop
/// it was played in, counted from the recording's start: a clip's notes are told as they are
/// rendered, ahead of what is heard by the output's latency, so the lap cannot be told from the
/// heard position.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Received<T> {
    pub what: T,
    pub lap: u32,
    /// Played on the keyboard, not by the song: every lap has its own.
    pub live: bool,
}

/// r45:fix-engine (review A-H2) — a track's live choice (ADR 0172): what its live zone has
/// latched (`TechId::NONE`: the ordinario) and whether its pedal is down, as the engine plays
/// its next live note. Said at every change, recording or not, and once when the track's zone
/// first reaches the engine, so the interface's take starts from what is heard.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct LiveChoice {
    pub track: TrackId,
    pub latched: cantus_core::play_profile::TechId,
    pub pedal: bool,
}

/// Engine → UI.
#[derive(Debug)]
// The ring buffer's slots are sized for the largest variant, so every variant stays small
// (`an_event_is_small`): the block's meters, stats and modulators travel in their own
// mailbox (`crate::report`, ADR 0107).
pub enum EngineEvent {
    /// A ping ran (or was refused): its job, to be evaluated on the interface thread.
    /// r36:external
    PingDone(Box<crate::external_ping::PingJob>),
    Position {
        /// Where the engine is: what it is rendering now.
        tick: Ticks,
        /// What is being **heard** now: `tick` less the output's latency
        /// (`EngineStats::latency_samples`), held at the start point until the first sample
        /// of a new start has come out (ADR 0022). What the user is shown.
        heard: Ticks,
        playing: bool,
    },
    NoteInput(NoteInput),
    /// r50:notes — a note an armed track received from the one whose notes it takes, while
    /// recording, as it plays it (ADR 0191): its own track's alone, never another's.
    ReceivedNote(Received<NoteInput>),
    /// r50:notes — a controller it received the same way (a clip's lane, a plug-in's).
    ReceivedControl(Received<ControlInput>),
    /// r45:fix-engine (review A-H2) — a track's live choice changed ([`LiveChoice`]).
    LiveChoice {
        track: TrackId,
        latched: cantus_core::play_profile::TechId,
        pedal: bool,
    },
    /// A per-note value from an MPE controller while recording (ADR 0080). // r33:mpe
    ExprInput(crate::inst::mpe::ExprInput), // r33:mpe
    /// A live controller while recording (ADR 0068).
    ControlInput(ControlInput),
    /// A snapshot the engine no longer uses; the UI drops it (never the audio thread).
    Garbage(Arc<Snapshot>),
    /// An effect instance no snapshot references any more.
    GarbageEffect(Box<EffectUnit>),
    /// A native instrument's unit the engine no longer uses.
    GarbageInstrument(Box<crate::inst::NativeUnit>),
    /// Delay compensation needs `count` lines able to delay `delay` samples; answer with
    /// [`EngineMessage::PdcLines`] (`crate::pdc::lines_for`).
    PdcNeed {
        count: usize,
        delay: usize,
    },
    /// The installed snapshot uses more slot parts than the engine holds (ADR 0107):
    /// `kits` Pulsus kits and `note_fx` note-effect chains more. Answer with as many
    /// [`EngineMessage::AddPart`]; until they arrive those tracks play without them (a
    /// drum track silent, a note-effect chain bypassed). Only a sender that did not send
    /// the parts before the snapshot is ever asked.
    PartsNeed {
        kits: usize,
        note_fx: usize,
        /// r50:notes — feeds, for tracks whose notes others take (ADR 0191); those others
        /// hear nothing of them until they come.
        feeds: usize,
    },
    /// A part the engine had no room for (never, within the track limit); the UI drops it.
    GarbagePart(crate::parts::SlotPart),
    /// A snapshot needs `tracks` track and `strips` strip slots provisioned and the engine
    /// has fewer (ADR 0107): it waits, the one before it playing on and every other message
    /// handled, until [`EngineMessage::Cells`] brings them. Only a sender that did not send
    /// them before the snapshot is ever asked.
    CellsNeed {
        tracks: usize,
        strips: usize,
    },
    /// The bare slots' memory a provision swapped out; the UI drops it.
    GarbageCells(Box<crate::parts::SlotCells>),
    /// r47:inserts - a snapshot holds a chain of `inserts` the engine has no room for: it
    /// waits, the one before it playing on, until [`EngineMessage::ChainRoom`] brings room
    /// for that many (ADR 0181).
    ChainNeed {
        inserts: usize,
    }, // r47:inserts
    /// r47:inserts - the chains' room a larger one replaced (or one no larger than the
    /// engine's, unused); the UI drops it.
    GarbageChains(Box<crate::chain_room::ChainRoom>), // r47:inserts
    /// Delay lines swapped out of the pool; the UI drops them.
    GarbageLines(Vec<crate::pdc::DelayLine>),
    /// A unit's own editor moved a parameter (a hosted plug-in's window): the host turns
    /// these into commands, one undo step per gesture.
    FxParam {
        effect: EffectId,
        event: crate::fx::FxParamEvent,
    },
    /// A track's instrument's own editor moved a parameter (a hosted instrument's window,
    /// ADR 0028), as [`Self::FxParam`] is for an insert.
    InstParam {
        track: TrackId,
        event: crate::fx::FxParamEvent,
    },
    /// An effect's settings need memory it has not got (a linear-phase EQ's convolver);
    /// answer with [`EngineMessage::EffectMemory`] (`crate::effects::EffectMemory::build`).
    /// Until it arrives the effect keeps running its previous path.
    EffectNeed {
        effect: EffectId,
        /// fx3:contract — one of a board's pedals asks (`None`: the effect itself); the
        /// answer carries it back.
        pedal: Option<cantus_core::fx::tabula::PedalId>,
        need: crate::effects::NeedTicket,
    },
    /// Effect memory handed back; the UI drops it.
    GarbageMemory(crate::effects::EffectMemory),
    /// Where a recording pass is (`crate::recorder`).
    Record(crate::recorder::RecordMark),
    /// Recording rings handed back; the UI drops them.
    GarbageRecorder(Box<crate::recorder::RecordRings>),
    /// An audition's sample the engine let go of; the UI drops it.
    GarbagePreview(Arc<cantus_core::SampleData>),
    /// An automation runtime the engine no longer uses; the UI drops it.
    GarbageAutomation(Box<crate::automation::Runtime>),
    /// A graph plan the engine no longer uses; the UI drops it.
    GarbagePlan(Box<crate::graph::GraphPlan>),
    /// A change in the session view's state (round 33, ADR 0076).
    Session(SessionEvent),
}

#[cfg(test)]
mod size_tests {
    use super::*;

    /// ADR 0107: the event queue's slots are as large as its largest event, and the
    /// application's queue holds 4 096 of them — once 3 880 B each (15.9 MB), when the
    /// block's meters travelled in it. An event that needs more goes in a box.
    #[test]
    fn an_event_is_small() {
        let size = std::mem::size_of::<EngineEvent>();
        assert!(size <= 64, "an EngineEvent is {size} B");
        let size = std::mem::size_of::<EngineMessage>();
        assert!(size <= 160, "an EngineMessage is {size} B");
    }
}
