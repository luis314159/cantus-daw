//! Audio I/O backend (cpal) and the UI-side [`EngineHandle`].
//!
//! The handle is the only thing the rest of the application touches: it owns the stream,
//! the message producer and the event consumer, caches the latest engine state, and keeps
//! effect instances in sync with the snapshots it sends.

use crate::effects::EffectUnit;
use crate::inst::UnitKind;
use crate::messages::*;
use crate::midi::MidiSender;
use crate::processor::Processor;
use crate::samples::SampleCache;
use cantus_core::{EffectId, Project, Snapshot, Ticks, TrackId};
use cpal::traits::{DeviceTrait, StreamTrait};
use rtrb::{Consumer, Producer, RingBuffer};
use std::collections::HashMap;
use std::sync::Arc;
use thiserror::Error;

const MESSAGE_QUEUE: usize = 1024;
const EVENT_QUEUE: usize = 4096;
const MIDI_QUEUE: usize = 1024;
/// r45:fix-engine (A-H2) — live choices kept for an interface that does not take them.
pub const MAX_LIVE_CHOICES: usize = 1024;

#[derive(Debug, Error)]
pub enum EngineError {
    #[error("no output device available")]
    NoOutputDevice,
    #[error("device configuration error: {0}")]
    Config(String),
    #[error("stream error: {0}")]
    Stream(String),
}

#[derive(Clone, Debug, PartialEq)]
pub struct DeviceInfo {
    pub name: String,
    pub is_default: bool,
}

/// Enumerate output devices for a settings dialog (the default driver; see
/// [`crate::devices::output_devices_on`] for another).
pub fn output_devices() -> Vec<DeviceInfo> {
    crate::devices::output_devices_on(None)
}

/// Requested stream settings. `None` means "device default".
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AudioConfig {
    /// The driver type by cpal's host name ("WASAPI", "ASIO"); `None` is the default.
    pub driver: Option<String>,
    pub device_name: Option<String>,
    /// The device recorded from (ADR 0025); `None` is the default input, and an empty
    /// string opens no input at all.
    pub input_device_name: Option<String>,
    pub sample_rate: Option<u32>,
    pub buffer_frames: Option<u32>,
    /// Live workers helping the audio callback (ADR 0031 §2.1); `None` is the machine's
    /// default (performance cores minus two), `Some(0)` the callback alone.
    pub workers: Option<usize>,
}

/// The longest a waiting Exemplar zone table is held back, from the first change that
/// waited (ADR 0050 §6, fourth review #2).
pub const HOLD_BOUND: std::time::Duration = std::time::Duration::from_millis(250);

pub struct EngineHandle {
    tx: Producer<EngineMessage>,
    rx: Consumer<EngineEvent>,
    /// The block's reports (ADR 0107): meters, stats, the modulators' values.
    reports: Option<crate::report::Reports>,
    midi: MidiSender,
    _stream: Option<cpal::Stream>,
    pub device_name: String,
    pub sample_rate: f64,
    pub channels: usize,
    /// What is being heard (ADR 0022): what [`Self::position`] returns.
    position: Ticks,
    /// Where the engine is, ahead of what is heard by the output's latency.
    engine_position: Ticks,
    playing: bool,
    /// r40:pads — the keyed insert whose key the live engine plays (*Hear the key*).
    hear_key: Option<cantus_core::EffectId>,
    meters: Meters,
    /// The modulators' live values (ADR 0057).
    modulation: crate::modulator::ModTelemetry,
    stats: EngineStats,
    send_failures: u64,
    /// Effect ids whose unit currently lives in the engine, with where the unit is (`None`:
    /// delivered by the host, placed by the next snapshot) and its kind. r41:ids — an id
    /// alone names another insert once another project is in place (ids start again from
    /// 1 in every project): a slot is known only where it is and as what it is.
    known_effects: HashMap<EffectId, (Option<cantus_core::StripId>, cantus_core::EffectKind)>,
    /// fx3:tabula — the pedals of the boards the engine runs (ADR 0131).
    known_pedals: crate::fx::tabula::KnownPedals,
    /// r47:recorder — the recorders' memories (ADR 0182): only the live engine has them.
    strip_recs: crate::fx::strip_rec_ring::RecStore, // r47:recorder
    /// r51:aula-air — where the Aula store's worker leaves the responses this engine's units
    /// asked for (made off the interface's thread: a hall with the air takes up to a tenth
    /// of a second).
    aula_ready: crate::fx::aula_store::Inbox,
    /// For each track hosting a native or hosted instrument, the kind and serial of the
    /// unit the engine holds (or has been sent) for it.
    known_instruments: HashMap<TrackId, (UnitKind, u64)>,
    /// Slot parts sent to the engine (ADR 0107) — Pulsus kits, note-effect chains — which
    /// keeps every one: what it holds.
    parts_sent: crate::parts::Needed,
    /// Track and strip slots the engine has provisioned (ADR 0107), with what was sent.
    cells_sent: (usize, usize),
    /// r47:inserts - the chains' room the engine has (or been sent), ADR 0181.
    chain_sent: usize,
    /// Start-up compensation lines sent ahead of snapshots (ADR 0107): the engine holds at
    /// least this many lines, for good.
    pdc_lines: usize,
    dance_feeds: crate::dance::DanceFeeds, // r35:dancer — a dancer's feed, by track (ADR 0087)
    /// Every sample any snapshot has referenced, for the life of the session.
    pub samples: SampleCache,
    /// Where frozen renders are and the ones opened (ADR 0064): every snapshot compiled
    /// here plays the renders at hand.
    pub frozen: crate::freeze::FrozenStore,
    /// The newest snapshot, while some Exemplar's new zone table waits for its starts to be
    /// read ([`Self::set_snapshot`]), and since when it has waited (an absolute bound).
    pending: Option<Arc<Snapshot>>,
    pending_since: Option<std::time::Instant>,
    /// Zone tables sent before their starts were read, the bound reached (counted).
    tables_late: u64,
    /// Offline renders compiled before every pitch or warp render was in (counted).
    renders_late: u64,
    /// How long an offline render's compile waits for each pitch or warp render pass
    /// (five minutes; a test shortens it).
    render_patience: Option<std::time::Duration>,
    /// Snapshots compiled (tests: nothing is recompiled every frame while one waits).
    compiles: u64,
    note_inputs: Vec<NoteInput>,
    /// r50:notes — what armed followers received (ADR 0191).
    received: (
        Vec<Received<NoteInput>>,
        Vec<Received<crate::messages::ControlInput>>,
    ),
    /// r45:fix-engine (A-H2) — live choices said since the last take (the newest
    /// [`MAX_LIVE_CHOICES`] kept), and each track's last.
    live_choices: std::collections::VecDeque<crate::messages::LiveChoice>,
    live_choice_now: std::collections::HashMap<TrackId, crate::messages::LiveChoice>,
    session_events: Vec<crate::messages::SessionEvent>, // r33:session
    session_msgs: Vec<crate::messages::SessionMsg>,     // r33:session
    // r36:external
    #[allow(clippy::vec_box)]
    pings: Vec<Box<crate::external_ping::PingJob>>,
    // r36:external — the units that can play and the interface's round trip (ADR 0094)
    pub(crate) external_presence: Option<crate::external_presence::ExternalPresence>,
    // r33:session
    /// How many stops were sent: the conductor's launch from stop gives up waiting for the
    /// engine to play when one was (ADR 0076 §7).
    stops: u64,
    /// Live controllers recorded since the last take (ADR 0068).
    control_inputs: Vec<crate::messages::ControlInput>,
    expr_inputs: Vec<crate::inst::mpe::ExprInput>, // r33:mpe
    /// Seeks sent since the handle was made (ADR 0068): a write pass tells a jump of the
    /// playhead from a slow frame by it.
    seeks: u64,
    /// The consumer end of the mix recorder's ring; `None` without an audio device.
    capture: Option<Consumer<f32>>,
    capture_target: CaptureTarget,
    /// The consumer end of the analyser's ring.
    analyser: Option<Consumer<f32>>,
    /// The consumer ends of the scope rings (ADR 0056), which Speculum watches each, and
    /// which were asked for since the last [`Self::release_unwatched_scopes`]. A ring is made
    /// the first time a Speculum is watched in its place (ADR 0107); `None` until then.
    scopes: Vec<Option<Consumer<crate::fx::speculum::ScopeChunk>>>,
    pub(crate) master_tap: Option<crate::master_tap::MasterTapReader>, // r35:stage
    scope_ids: [Option<EffectId>; crate::fx::speculum::MAX_SCOPES],
    scope_seen: [bool; crate::fx::speculum::MAX_SCOPES],
    /// The analysed compressor's meter, the maxima of every block since the last take.
    comp_peak: [f32; 3],
    /// What hosted plug-ins' own windows did since the last take (ADR 0019).
    fx_params: Vec<(EffectId, crate::fx::FxParamEvent)>,
    /// What hosted instruments' own windows did (ADR 0028), oldest first.
    inst_params: Vec<(TrackId, crate::fx::FxParamEvent)>,
    /// Recording's state on this side (`crate::recorder`).
    pub(crate) rec: crate::recorder::HandleRecorder,
    /// r47:inserts — the output channels' own names as the driver gives them (ADR 0181 §7),
    /// one per channel, empty where it names none.
    pub(crate) output_names: Vec<String>,
    /// The devices' side: the driver, the input stream, latencies, the loopback probe.
    pub(crate) dev: crate::devices::HandleDevices,
    sync: Option<crate::transport::sync::SyncHandle>, // r33:sync
    /// r42:tuning — the MTS-ESP master (ADR 0156) compiles read for `External` tracks, and
    /// every one sent to the engine (kept, so the audio thread never drops the last).
    external_tuning: Arc<dyn crate::tuning::ExternalTuning>,
    external_sent: Vec<Arc<dyn crate::tuning::ExternalTuning>>,
}

impl std::fmt::Debug for EngineHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("EngineHandle")
            .field("device", &self.device_name)
            .field("sample_rate", &self.sample_rate)
            .field("position", &self.position)
            .finish()
    }
}

impl EngineHandle {
    /// Open the output device and start the audio thread, and the input next to it
    /// (ADR 0025): the driver `config.driver` names (the system's default when it is not
    /// there), the output device, and the input device at the output's rate. An input
    /// that cannot open leaves the output running and says why ([`Self::input_error`]).
    pub fn start(config: &AudioConfig) -> Result<Self, EngineError> {
        let host = crate::devices::host(config.driver.as_deref());
        let device = crate::devices::pick_output(host, config.device_name.as_deref())
            .map_err(EngineError::Config)?;
        let device_name = crate::devices::name_of(&device).unwrap_or_default();
        // macOS: the pool's workers join this device's I/O workgroup (ADR 0066); else nothing.
        cantus_rt::thread::use_device_workgroup(Some(&device_name));
        let default = device
            .default_output_config()
            .map_err(|e| EngineError::Config(crate::devices::describe_error(&e)))?;
        let channels = default.channels().max(1) as usize;
        // The rate asked for when the device can run at it, else its own — read back and
        // shown, never assumed (round 21: an ASIO driver may refuse, or report none).
        let (sample_rate, rate_refused) =
            crate::devices::output_rate(host, &device, &default, config.sample_rate);
        // `f32` when the device plays it at this rate, its own format otherwise (ASIO
        // devices often take only integers).
        let format = if default.sample_format() == cpal::SampleFormat::F32
            || device.supported_output_configs().is_ok_and(|mut it| {
                it.any(|r| {
                    r.sample_format() == cpal::SampleFormat::F32
                        && r.channels() as usize == channels
                        && r.contains_rate(sample_rate)
                })
            }) {
            cpal::SampleFormat::F32
        } else {
            default.sample_format()
        };
        let stream_config = cpal::StreamConfig {
            channels: channels as u16,
            sample_rate,
            // A size the device cannot take is left to the driver (and shown as it runs).
            buffer_size: crate::devices::buffer_request(
                config.buffer_frames,
                default.buffer_size(),
            ),
        };

        let (tx, rx_engine) = RingBuffer::<EngineMessage>::new(MESSAGE_QUEUE);
        let (tx_engine, rx) = RingBuffer::<EngineEvent>::new(EVENT_QUEUE);
        let (midi_tx, midi_rx) = RingBuffer::<MidiEvent>::new(MIDI_QUEUE);
        // The process leaves EcoQoS before any audio runs (ADR 0031 R1): a throttled core
        // under the pool's workers or the callback is a dropout. Process-wide, idempotent.
        static ECO: std::sync::Once = std::sync::Once::new();
        ECO.call_once(|| {
            log::info!(
                "real-time: {}",
                cantus_rt::thread::opt_out_of_power_throttling()
            )
        });
        // r40:pads — no compensation line at start (ADR 0120 §7): this handle sends the
        // lines each snapshot can need ahead of it (`pdc_lines` below starts at 0).
        let mut processor = Box::new(Processor::with_lines(
            sample_rate as f64,
            rx_engine,
            tx_engine,
            midi_rx,
            0,
        ));
        let reports = processor.take_reports();
        // The pool (ADR 0031 §2): its workers start now and wait for the stream's first
        // block, which tells them the period; each joins once it has promoted itself.
        processor.set_workers(match config.workers {
            None => crate::processor::Workers::auto(),
            Some(n) => crate::processor::Workers::live(n),
        });
        let (capture_tx, capture_rx) = RingBuffer::<f32>::new(CAPTURE_SAMPLES);
        processor.attach_capture(capture_tx);
        let analyser_rx = analyser_ring(&mut processor);
        let (tap_tx, tap_rx) = crate::master_tap::pair(); // r35:stage
        processor.attach_master_tap(tap_tx); // r35:stage
                                             // The callback's first block raises its own thread (ADR 0031 R1; nothing on ASIO).
        processor.promote_on_first_block(crate::processor::AudioHost::from_driver_name(
            host.id().name(),
        ));

        // The input, at the output's rate, into the processor's ring.
        let telemetry = Arc::new(crate::devices::DeviceTelemetry::default());
        let (sync_port, sync) = crate::transport::sync::pair(); // r33:sync
        processor.attach_sync(sync_port, Some(telemetry.clone())); // r33:sync
        let mut rec = crate::recorder::HandleRecorder::default();
        let (plan, mut input_error) =
            match crate::devices::plan_input(host, config, &device, sample_rate) {
                Ok(p) => (p, None),
                Err(e) => (None, Some(e)),
            };
        let (plan, probe_input) = match plan {
            Some((plan, rings)) => {
                processor.attach_input(rings.ring, plan.channels);
                processor.attach_input_clock(telemetry.input_clock.clone());
                (Some(plan), Some(rings.probe))
            }
            None => (None, None),
        };
        let (probe_tx, probe_rx) = RingBuffer::new(2);
        let (done_tx, done_rx) = RingBuffer::new(2);
        let routing = Arc::new(crate::routing::OutputRouting::default());
        processor.prepare_device_outs(); // r47:inserts — outputs 1-2 kept aside (ADR 0181 §7)
        let driver = crate::devices::OutputDriver {
            processor,
            channels,
            rate: sample_rate as f64,
            telemetry: telemetry.clone(),
            probe: crate::loopback::ProbeSlot {
                incoming: probe_rx,
                done: done_tx,
                input: probe_input,
                active: None,
                telemetry: telemetry.clone(),
            },
            scratch: Vec::new(),
            latency: Default::default(),
            routing: routing.clone(),
            tone: Default::default(),
        };
        // Both directions are built first, then started (round 21): an ASIO driver then
        // creates the buffers of both in one `ASIOCreateBuffers` before its first
        // `ASIOStart` (the patched cpal, third_party/README.md) instead of stopping and
        // rebuilding a running driver when the input is added — which stalled Realtek's
        // driver. WASAPI does not mind the order. The output still starts first, and an
        // input that cannot open or start leaves it running and says why.
        let stream = crate::devices::build_output(&device, stream_config, format, driver)
            .map_err(EngineError::Stream)?;
        let input = plan.and_then(|plan| {
            let (name, channels) = (plan.name.clone(), plan.channels);
            let names = plan.channel_names.clone(); // r47:inserts
            match plan.build(&telemetry, sample_rate) {
                Ok(stream) => Some((stream, name, channels, names)),
                Err(e) => {
                    input_error = Some(e);
                    None
                }
            }
        });
        let opened = std::time::Instant::now();
        stream
            .play()
            .map_err(|e| EngineError::Stream(crate::devices::describe_error(&e)))?;
        // If the input cannot start, the processor keeps a ring nothing fills (silence)
        // and the handle reports no input.
        let input_stream = input.and_then(|(stream, name, channels, names)| match stream.play() {
            Ok(()) => {
                log::info!("audio input: {name} @ {sample_rate} Hz, {channels} ch");
                rec.input_name = Some(name);
                rec.input_channels = channels;
                rec.input_names = names; // r47:inserts
                Some(stream)
            }
            Err(e) => {
                input_error = Some(format!("{name}: {}", crate::devices::describe_error(&e)));
                None
            }
        });
        if let Some(e) = &input_error {
            log::warn!("audio input: {e}");
        }
        let stream_buffer = stream.buffer_size().ok().filter(|n| *n > 0);
        let driver_name = host.id().name().to_string();
        log::info!(
            "audio started: {driver_name} {device_name} @ {sample_rate} Hz, {channels} ch, {format}, buffer {stream_buffer:?} (asked {:?})",
            config.buffer_frames
        );
        // A device just plugged back in that Windows refused to this thread's COM apartment
        // (third_party/README.md): told once it opened all the same.
        #[cfg(windows)]
        if let n @ 1.. = cpal::cantus_apartment::asked_again() {
            log::info!("audio: {n} calls asked again off the thread's COM apartment");
        }

        let output_names = crate::devices::output_channel_names(&device, channels); // r47:inserts
        let mut handle = EngineHandle {
            output_names, // r47:inserts
            tx,
            rx,
            reports,
            midi: MidiSender::new(midi_tx),
            _stream: Some(stream),
            device_name,
            sample_rate: sample_rate as f64,
            channels,
            position: Ticks::ZERO,
            engine_position: Ticks::ZERO,
            playing: false,
            hear_key: None, // r40:pads
            meters: Meters::default(),
            modulation: Default::default(),
            stats: EngineStats::default(),
            send_failures: 0,
            known_effects: HashMap::new(),
            known_pedals: Default::default(), // fx3:tabula
            strip_recs: Default::default(),   // r47:recorder
            aula_ready: Default::default(),   // r51:aula-air
            known_instruments: HashMap::new(),
            parts_sent: Default::default(),
            cells_sent: (crate::parts::START_TRACKS, crate::parts::START_STRIPS),
            chain_sent: crate::chain_room::START_CHAIN, // r47:inserts
            pdc_lines: 0, // r40:pads — its processor starts with none (ADR 0120 §7)
            dance_feeds: Default::default(), // r35:dancer
            samples: SampleCache::new(),
            frozen: crate::freeze::FrozenStore::default(),
            pending: None,
            pending_since: None,
            tables_late: 0,
            renders_late: 0,
            render_patience: None,
            compiles: 0,
            note_inputs: Vec::new(),
            received: Default::default(),        // r50:notes
            live_choices: Default::default(),    // r45:fix-engine
            live_choice_now: Default::default(), // r45:fix-engine
            session_events: Vec::new(),          // r33:session
            session_msgs: Vec::new(),            // r33:session
            stops: 0,                            // r33:session
            // r36:external
            pings: Vec::new(),
            // r36:external
            external_presence: None,
            control_inputs: Vec::new(),
            expr_inputs: Vec::new(), // r33:mpe
            seeks: 0,
            capture: Some(capture_rx),
            capture_target: CaptureTarget::Off,
            analyser: Some(analyser_rx),
            scopes: scope_rings(),
            master_tap: Some(tap_rx), // r35:stage
            scope_ids: [None; crate::fx::speculum::MAX_SCOPES],
            scope_seen: [false; crate::fx::speculum::MAX_SCOPES],
            comp_peak: [0.0; 3],
            fx_params: Vec::new(),
            inst_params: Vec::new(),
            rec,
            dev: Default::default(),
            sync: Some(sync),                              // r33:sync
            external_tuning: crate::tuning::no_external(), // r42:tuning
            external_sent: Vec::new(),                     // r42:tuning
        };
        handle.dev = crate::devices::HandleDevices {
            driver: driver_name,
            buffer_frames: config.buffer_frames,
            input_error,
            telemetry: Some(telemetry),
            input_stream,
            probe_tx: Some(probe_tx),
            probe_back: Some(done_rx),
            probe_sent: None,
            opened: Some(opened),
            stream_buffer,
            rate_refused,
            // r50:desk — what it supports, for a recovery (ADR 0192)
            own_rate: Some(default.sample_rate()),
            buffer_range: match default.buffer_size() {
                cpal::SupportedBufferSize::Range { min, max } => Some((*min, *max)),
                cpal::SupportedBufferSize::Unknown => None,
            },
            pretend: false,
            routing: Some(routing),
        };
        Ok(handle)
    }

    /// A handle and the processor behind it, with no audio device: the caller drives the
    /// processor (`Processor::process`) wherever it likes — a test standing in for the
    /// audio callback, so everything from the UI's side through the engine runs for real.
    pub fn manual(sample_rate: f64) -> (Self, Processor) {
        Self::manual_with_lines(sample_rate, crate::pdc::START_LINES)
    }

    /// r40:pads — [`Self::manual`] whose processor starts with `lines` compensation lines,
    /// the handle knowing it: `0` is the application's engine (ADR 0120 §7), which is sent
    /// every line a snapshot can need ahead of it.
    pub fn manual_with_lines(sample_rate: f64, lines: usize) -> (Self, Processor) {
        let (tx, rx_engine) = RingBuffer::<EngineMessage>::new(MESSAGE_QUEUE);
        let (tx_engine, rx) = RingBuffer::<EngineEvent>::new(EVENT_QUEUE);
        let mut processor = Processor::without_midi_lines(sample_rate, rx_engine, tx_engine, lines);
        let mut handle = Self::dummy();
        handle.pdc_lines = lines.min(crate::pdc::POOL);
        handle.tx = tx;
        handle.rx = rx;
        handle.reports = processor.take_reports();
        handle.sample_rate = sample_rate;
        handle.scopes = scope_rings();
        // The analyser's ring as the device's engine has it: an open editor reads the pairs
        // its unit hears through the real wiring in a test too (round 51).
        handle.analyser = Some(analyser_ring(&mut processor));
        let (tap_tx, tap_rx) = crate::master_tap::pair(); // r35:stage
        processor.attach_master_tap(tap_tx); // r35:stage
        handle.master_tap = Some(tap_rx); // r35:stage
        let (sync_port, sync) = crate::transport::sync::pair(); // r33:sync
        processor.attach_sync(sync_port, None); // r33:sync
        handle.sync = Some(sync); // r33:sync
        (handle, processor)
    }

    /// A handle with no audio device (headless / tests / no sound card). Messages are
    /// accepted and silently discarded when the queue fills.
    pub fn dummy() -> Self {
        let (tx, _rx_engine) = RingBuffer::<EngineMessage>::new(MESSAGE_QUEUE);
        let (_tx_engine, rx) = RingBuffer::<EngineEvent>::new(EVENT_QUEUE);
        let (midi_tx, _midi_rx) = RingBuffer::<MidiEvent>::new(MIDI_QUEUE);
        EngineHandle {
            tx,
            rx,
            reports: None,
            midi: MidiSender::new(midi_tx),
            _stream: None,
            device_name: "none".into(),
            sample_rate: 48_000.0,
            channels: 2,
            position: Ticks::ZERO,
            engine_position: Ticks::ZERO,
            playing: false,
            hear_key: None, // r40:pads
            meters: Meters::default(),
            modulation: Default::default(),
            stats: EngineStats::default(),
            send_failures: 0,
            known_effects: HashMap::new(),
            known_pedals: Default::default(), // fx3:tabula
            strip_recs: Default::default(),   // r47:recorder
            aula_ready: Default::default(),   // r51:aula-air
            known_instruments: HashMap::new(),
            parts_sent: Default::default(),
            cells_sent: (crate::parts::START_TRACKS, crate::parts::START_STRIPS),
            chain_sent: crate::chain_room::START_CHAIN, // r47:inserts
            pdc_lines: crate::pdc::START_LINES,
            dance_feeds: Default::default(), // r35:dancer
            samples: SampleCache::new(),
            frozen: crate::freeze::FrozenStore::default(),
            pending: None,
            pending_since: None,
            tables_late: 0,
            renders_late: 0,
            render_patience: None,
            compiles: 0,
            note_inputs: Vec::new(),
            received: Default::default(),        // r50:notes
            live_choices: Default::default(),    // r45:fix-engine
            live_choice_now: Default::default(), // r45:fix-engine
            session_events: Vec::new(),          // r33:session
            session_msgs: Vec::new(),            // r33:session
            stops: 0,                            // r33:session
            // r36:external
            pings: Vec::new(),
            // r36:external
            external_presence: None,
            control_inputs: Vec::new(),
            expr_inputs: Vec::new(), // r33:mpe
            seeks: 0,
            capture: None,
            capture_target: CaptureTarget::Off,
            analyser: None,
            scopes: Vec::new(),
            master_tap: None, // r35:stage
            scope_ids: [None; crate::fx::speculum::MAX_SCOPES],
            scope_seen: [false; crate::fx::speculum::MAX_SCOPES],
            comp_peak: [0.0; 3],
            fx_params: Vec::new(),
            inst_params: Vec::new(),
            rec: Default::default(),
            output_names: crate::devices::names_for(Vec::new(), 2), // r47:inserts
            dev: Default::default(),
            sync: None,                                    // r33:sync
            external_tuning: crate::tuning::no_external(), // r42:tuning
            external_sent: Vec::new(),                     // r42:tuning
        }
    }

    /// r42:tuning — the MTS-ESP link (ADR 0156; `tuning-face` implements it in
    /// `crate::mts`): tracks whose tuning is `External` read the master's table through it,
    /// once per live block, and every snapshot compiled from now on (an offline render's
    /// among them) takes the table it reads at its compile. Call from the main thread.
    pub fn set_external_tuning(&mut self, ext: Arc<dyn crate::tuning::ExternalTuning>) {
        self.external_tuning = ext.clone();
        self.external_sent.push(ext.clone());
        self.send(EngineMessage::SetExternalTuning(ext));
    }

    /// r42 fix-engine — the MTS-ESP link this engine follows (`NoExternal` until one is
    /// given): the boot's and an audio restart's tests read it.
    pub fn external_tuning(&self) -> &Arc<dyn crate::tuning::ExternalTuning> {
        &self.external_tuning
    }

    /// Deliver a unit built elsewhere (a hosted plug-in, ADR 0019) for an effect id the
    /// engine does not run yet. Call before [`Self::set_snapshot`] with the snapshot that
    /// holds the slot, which then leaves it alone.
    pub fn add_unit(&mut self, unit: EffectUnit) -> bool {
        let (id, kind) = (unit.id, unit.kind);
        if self
            .tx
            .push(EngineMessage::AddEffect(Box::new(unit)))
            .is_ok()
        {
            self.known_effects.insert(id, (None, kind)); // r41:ids — placed by the snapshot
            true
        } else {
            self.send_failures += 1;
            false
        }
    }

    /// Swap a new unit in for the one the engine runs with the same id; the old one comes
    /// back as garbage and the id stays known.
    pub fn replace_unit(&mut self, unit: EffectUnit) -> bool {
        let (id, kind) = (unit.id, unit.kind);
        if self
            .tx
            .push(EngineMessage::ReplaceEffect(Box::new(unit)))
            .is_ok()
        {
            // r41:ids — in the place of its predecessor.
            let place = self.known_effects.get(&id).and_then(|k| k.0);
            self.known_effects.insert(id, (place, kind));
            true
        } else {
            self.send_failures += 1;
            false
        }
    }

    /// r41:ids — another project takes the place of the open one (opening a file, a demo,
    /// *New*, a recovery). Its ids start again from 1, so every id this handle knows may
    /// name something else now: the effects, Tabula's pedals and the instruments the engine
    /// holds are forgotten, and the next snapshot sends a fresh unit for each — the engine
    /// takes a delivered unit over one it holds, so nothing of the old project is taken
    /// over (BACKLOG §1: Aurora's master EQ, never sent after Neon Tide). A snapshot that
    /// waited is the old project's and never goes; nothing is cut against the old one or
    /// keeps its zones; the key heard, the analyser and the scopes watched let go; every
    /// voice is released.
    pub fn forget_project(&mut self) {
        self.known_effects.clear();
        self.known_pedals = Default::default();
        self.strip_recs.forget(); // r47:recorder
        self.known_instruments.clear();
        self.dance_feeds.retain(|_, _| false);
        self.pending = None;
        self.pending_since = None;
        self.rec.snapshot = None;
        self.fx_params.clear();
        self.inst_params.clear();
        if self.hear_key.is_some() {
            self.set_hear_key(None);
        }
        self.set_analyser(None);
        if self.scope_ids.iter().any(Option::is_some) {
            self.scope_ids = [None; crate::fx::speculum::MAX_SCOPES];
            self.send(EngineMessage::WatchScopes(self.scope_ids));
        }
        self.panic();
    }

    /// r47:recorder — a recorder's memory, once the live engine has given it one (ADR 0182).
    pub fn strip_rec(&self, id: EffectId) -> Option<Arc<crate::fx::strip_rec_ring::RecRing>> {
        self.strip_recs.get(id)
    }

    /// r47:recorder — every recorder's memory: what they take together, the cap, and the
    /// rings of recorders no longer in the project let go.
    pub fn strip_recs_mut(&mut self) -> &mut crate::fx::strip_rec_ring::RecStore {
        &mut self.strip_recs
    }

    /// r47:recorder — every recorder's memory, read (Settings' figure).
    pub fn strip_recs(&self) -> &crate::fx::strip_rec_ring::RecStore {
        &self.strip_recs
    }

    /// Whether the engine has (or is about to get) a unit for this effect.
    pub fn knows_effect(&self, id: EffectId) -> bool {
        self.known_effects.contains_key(&id)
    }

    /// What hosted plug-ins' own windows did since the last call, oldest first.
    pub fn take_fx_params(&mut self) -> Vec<(EffectId, crate::fx::FxParamEvent)> {
        std::mem::take(&mut self.fx_params)
    }

    /// What hosted instruments' own windows did since the last call, oldest first.
    pub fn take_inst_params(&mut self) -> Vec<(TrackId, crate::fx::FxParamEvent)> {
        std::mem::take(&mut self.inst_params)
    }

    /// Deliver an instrument unit built elsewhere (a hosted plug-in, ADR 0028) for a track.
    /// Call before [`Self::set_snapshot`] with the snapshot in which the track hosts it,
    /// which then leaves that track alone.
    pub fn add_instrument(&mut self, unit: crate::inst::NativeUnit) -> bool {
        let (track, kind, serial) = (unit.track, unit.kind, unit.serial);
        if self
            .tx
            .push(EngineMessage::AddInstrument(Box::new(unit)))
            .is_ok()
        {
            self.known_instruments.insert(track, (kind, serial));
            true
        } else {
            self.send_failures += 1;
            false
        }
    }

    /// Swap a new unit in for the one the engine runs for the same track and kind (a
    /// hosted instrument restarted); the old one comes back as garbage.
    pub fn replace_instrument(&mut self, unit: crate::inst::NativeUnit) -> bool {
        let (track, kind, serial) = (unit.track, unit.kind, unit.serial);
        if self
            .tx
            .push(EngineMessage::ReplaceInstrument(Box::new(unit)))
            .is_ok()
        {
            self.known_instruments.insert(track, (kind, serial));
            true
        } else {
            self.send_failures += 1;
            false
        }
    }

    // r35:dancer
    /// The feed of the dancer the engine runs (or is about to) on `track` (ADR 0087): what
    /// the interface draws from. `None` for a track with no dancer.
    pub fn dance_feed(&self, track: TrackId) -> Option<Arc<crate::dance::DanceFeed>> {
        let serial = self.known_instruments.get(&track).map(|k| k.1); // r35:dancer
        self.dance_feeds.get(track, serial) // r35:dancer
    } // r35:dancer

    /// Whether the engine has (or is about to get) a unit of `kind` for `track`.
    pub fn knows_instrument(&self, track: TrackId, kind: UnitKind) -> bool {
        self.known_instruments.get(&track).map(|k| k.0) == Some(kind)
    }

    /// The analysed compressor's input peak, output peak (linear) and gain reduction (dB),
    /// the largest of every block since the last call. A frame reads one value however
    /// many blocks went by, and a transient in any of them is kept.
    pub fn take_comp_meter(&mut self) -> [f32; 3] {
        std::mem::take(&mut self.comp_peak)
    }

    /// r40:pads — *Hear the key* (ADR 0118): the keyed insert `effect`'s strip plays its key
    /// in place of its own signal, until set to another or to none. Only the live engine
    /// hears it: a render is another processor.
    pub fn set_hear_key(&mut self, effect: Option<cantus_core::EffectId>) {
        self.hear_key = effect;
        self.send(EngineMessage::SetHearKey(effect));
    }

    /// r40:pads — the keyed insert whose key the live engine is playing, if any.
    pub fn hear_key(&self) -> Option<cantus_core::EffectId> {
        self.hear_key
    }

    /// Point the analyser at an effect (the editor that is open), or at nothing.
    pub fn set_analyser(&mut self, effect: Option<cantus_core::EffectId>) {
        if let Some(a) = self.analyser.as_mut() {
            while a.pop().is_ok() {}
        }
        self.send(EngineMessage::SetAnalyser(effect));
    }

    /// Watch a Speculum (ADR 0056): from the next block its signal comes to a scope ring of
    /// its own, every frame of it. Ask every UI frame it is shown;
    /// [`Self::release_unwatched_scopes`] frees what nobody asked for. False when there is no
    /// ring for it: no audio device, or eight already watched.
    pub fn watch_scope(&mut self, effect: EffectId) -> bool {
        use crate::fx::speculum::MAX_SCOPES;
        if self.scopes.len() < MAX_SCOPES {
            return false;
        }
        if let Some(i) = self.scope_ids.iter().position(|s| *s == Some(effect)) {
            self.scope_seen[i] = true;
            return true;
        }
        let Some(i) = self.scope_ids.iter().position(Option::is_none) else {
            return false;
        };
        // Its ring, made the first time this place is watched (ADR 0107), sent before the
        // watch; what an earlier watcher left in it is not this one's.
        if self.scopes[i].is_none() {
            let (ring, reader) = RingBuffer::<crate::fx::speculum::ScopeChunk>::new(
                crate::fx::speculum::SCOPE_CHUNKS,
            );
            if self
                .tx
                .push(EngineMessage::ScopeRing { index: i, ring })
                .is_err()
            {
                self.send_failures += 1;
                return false;
            }
            self.scopes[i] = Some(reader);
        }
        if let Some(r) = self.scopes[i].as_mut() {
            while r.pop().is_ok() {}
        }
        self.scope_ids[i] = Some(effect);
        self.scope_seen[i] = true;
        self.send(EngineMessage::WatchScopes(self.scope_ids));
        true
    }

    /// Free the scope rings no Speculum asked for since the last call (once a UI frame).
    pub fn release_unwatched_scopes(&mut self) {
        let mut changed = false;
        for (id, seen) in self.scope_ids.iter_mut().zip(self.scope_seen.iter_mut()) {
            if id.is_some() && !*seen {
                *id = None;
                changed = true;
            }
            *seen = false;
        }
        if changed {
            self.send(EngineMessage::WatchScopes(self.scope_ids));
        }
    }

    /// The Speculums watched now.
    pub fn watched_scopes(&self) -> impl Iterator<Item = EffectId> + '_ {
        self.scope_ids.iter().flatten().copied()
    }

    /// The chunks of `effect`'s signal that came since the last call, oldest first; returns
    /// the frames a full ring lost among them (the editor says its measurements have a gap).
    /// Chunks a ring still held from a Speculum it served before are dropped.
    pub fn drain_scope(
        &mut self,
        effect: EffectId,
        mut f: impl FnMut(&crate::fx::speculum::ScopeChunk),
    ) -> u64 {
        let Some(i) = self.scope_ids.iter().position(|s| *s == Some(effect)) else {
            return 0;
        };
        let Some(ring) = self.scopes[i].as_mut() else {
            return 0;
        };
        let n = ring.slots();
        let mut lost = 0u64;
        for _ in 0..n {
            match ring.pop() {
                Ok(c) if c.owner == effect => {
                    lost += u64::from(c.lost);
                    f(&c);
                }
                Ok(_) => {}
                Err(_) => break,
            }
        }
        lost
    }

    /// Chunks waiting in scope ring `i` (tests: a ring nobody watches stays empty).
    #[doc(hidden)]
    pub fn scope_ring_len(&self, i: usize) -> usize {
        self.scopes
            .get(i)
            .and_then(Option::as_ref)
            .map_or(0, |r| r.slots())
    }

    /// Move the analyser's (input, output) pairs into `out`. Called once a frame.
    pub fn drain_analyser(&mut self, out: &mut Vec<f32>) -> usize {
        let Some(a) = self.analyser.as_mut() else {
            return 0;
        };
        let n = a.slots();
        for _ in 0..n {
            match a.pop() {
                Ok(x) => out.push(x),
                Err(_) => break,
            }
        }
        n
    }

    /// Point the mix recorder at the master, a strip, or nothing. Whatever was waiting
    /// in the ring from the last target is thrown away first, so a take never starts
    /// with the tail of another.
    pub fn set_capture(&mut self, target: CaptureTarget) {
        if let Some(c) = self.capture.as_mut() {
            while c.pop().is_ok() {}
        }
        self.capture_target = target;
        self.send(EngineMessage::SetCapture(target));
    }

    pub fn capture_target(&self) -> CaptureTarget {
        self.capture_target
    }

    /// Move every recorded sample (interleaved stereo) into `out`. Called once a frame.
    pub fn drain_capture(&mut self, out: &mut Vec<f32>) -> usize {
        let Some(c) = self.capture.as_mut() else {
            return 0;
        };
        let n = c.slots();
        out.reserve(n);
        for _ in 0..n {
            match c.pop() {
                Ok(x) => out.push(x),
                Err(_) => break,
            }
        }
        n
    }

    /// Whether this handle can record at all (a real audio device is open).
    pub fn can_capture(&self) -> bool {
        self.capture.is_some()
    }

    pub fn is_live(&self) -> bool {
        self._stream.is_some()
    }

    /// The sync seam's far end (round 33, ADR 0078): the source and the MIDI-out thread
    /// take it once. `None` without an audio device, or once taken.
    pub fn take_sync(&mut self) -> Option<crate::transport::sync::SyncHandle> {
        // r33:sync
        self.sync.take() // r33:sync
    } // r33:sync

    /// Sender for hardware MIDI threads (see [`crate::midi::MidiInputs`]).
    pub fn midi_sender(&self) -> MidiSender {
        self.midi.clone()
    }

    pub fn send(&mut self, msg: EngineMessage) {
        // The session's presses go to the conductor beside the handle, which plays them as
        // projections (ADR 0076 §7), never to the audio thread. // r33:session
        if let EngineMessage::Session(m) = msg {
            self.session_msgs.push(m); // r33:session
            return; // r33:session
        } // r33:session
        if matches!(msg, EngineMessage::Stop) {
            self.stops += 1; // r33:session
        }
        if self.tx.push(msg).is_err() {
            self.send_failures += 1;
        }
    }

    /// Compile the project into a snapshot with its sample files attached.
    ///
    /// The one way the application should make a snapshot it means to *play* — here or
    /// offline — because `Snapshot::compile` on its own leaves every sample pad silent.
    /// Files that cannot be read are reported and the pad stays silent; a project must
    /// never fail to play because a sample moved.
    pub fn compile(&mut self, project: &Project, revision: u64) -> Arc<Snapshot> {
        self.compile_as(project, revision, false)
    }

    /// [`Self::compile`]; `render`: for an offline render (its frozen renders read with
    /// boards of their own).
    /// [`Self::compile`], reusing what `prev` (compiled from `prev`'s project) compiled for
    /// every track that did not change — the session's projections (ADR 0076 §7). // r33:session
    pub fn compile_reusing(
        &mut self,
        project: &Project,
        revision: u64,
        prev: Option<(&Project, &Snapshot)>,
    ) -> Arc<Snapshot> {
        self.compile_from(project, revision, false, prev) // r33:session
    } // r33:session

    fn compile_as(&mut self, project: &Project, revision: u64, render: bool) -> Arc<Snapshot> {
        self.compile_from(project, revision, render, None) // r33:session
    } // r33:session

    fn compile_from(
        &mut self,
        project: &Project,
        revision: u64,
        render: bool,
        prev: Option<(&Project, &Snapshot)>, // r33:session
    ) -> Arc<Snapshot> {
        // A live engine loads audio sources in the background (ADR 0025 §9); a manual
        // one (tests, renders) at once.
        if self.is_live() {
            self.samples.set_background(true);
            // Exemplar streams its long samples from disk (ADR 0050).
            self.samples.set_streaming(true);
        }
        self.compiles += 1;
        // Pitch renders are made on the pitch service's worker, never on this thread —
        // with a device or without (ADR 0054, review 1).
        self.samples.set_pitch_background(true);
        // A render's compile never takes the playing snapshot's warp renders away.
        self.samples.set_offline(render);
        let mut snapshot = Snapshot::compile_reusing(project, revision, prev); // r33:session
        crate::tuning::fill_external(&mut snapshot, &*self.external_tuning); // r42:tuning
        if render {
            // r36:external — an offline render plays no gear; live, units not available give
            // no link and trips are re-based (ADR 0094)
            crate::external_presence::strip(&mut snapshot);
        } else if let Some(p) = &self.external_presence {
            crate::external_presence::apply(&mut snapshot, p);
        }
        for (path, err) in self.samples.attach(&mut snapshot) {
            log::warn!("sample {}: {err}", path.display());
        }
        // r39:conv — Aula's responses from files, read before an engine asks for a kernel.
        let samples = &self.samples;
        for (path, err) in crate::fx::aula_store::prepare(&snapshot, &|p| samples.resolve(p)) {
            log::warn!("impulse response {}: {err}", path.display());
        }
        // Audio clips' sources, at the device's rate (ADR 0025 §9).
        let rate = self.sample_rate.round() as u32;
        // fxc:comparatio — Comparatio's references, read off the audio thread; a render
        // hears the mix, never a reference (ADR 0143).
        let background = self.samples.background();
        let samples = &self.samples;
        for (path, err) in crate::fx::comparatio_store::prepare(
            &mut snapshot,
            &|p| samples.resolve(p),
            rate,
            render,
            background,
        ) {
            log::warn!("reference {}: {err}", path.display());
        }
        for (path, err) in self.samples.attach_audio(&mut snapshot, rate) {
            log::warn!("audio {}: {err}", path.display());
        }
        // r33:session: the session's audio, loaded before any of it is launched (ADR 0076).
        self.samples.preload_session(project, rate);
        if !render {
            self.samples.preload_session_warps(project, rate);
        }
        // Frozen strips and tracks whose render is at hand play it (ADR 0064).
        if project.any_frozen() {
            self.frozen.attach(project, &mut snapshot, rate, render);
        } else if !render {
            // Nothing frozen: every render opened is let go (review 1).
            self.frozen.let_go_all();
        }
        // r33:session
        // The notes the snapshot playing started and this one ends sooner: what the engine
        // ends at once if it installs this behind their new end (ADR 0076 §7).
        if !render && self.playing {
            if let Some(old) = &self.rec.snapshot {
                snapshot.cut_from(old, self.engine_position);
            }
        }
        Arc::new(snapshot)
    }

    /// [`Self::compile`] for a preset audition (round 37, ADR 0101): as for a render, but it
    /// never waits for a file still loading — that plays silent, and the browser falls back
    /// to a source of its own. The interface thread calls it, so it must not block. // r37:library
    pub fn compile_for_audition(&mut self, project: &Project, revision: u64) -> Arc<Snapshot> {
        self.compile_as(project, revision, true) // r37:library
    } // r37:library

    /// [`Self::compile`] for an offline render (export, stems): first waits for every
    /// instrument file still loading in the background, so the render plays what playing
    /// will once they are in — never the silence of a zone still on its way (ADR 0050 §7).
    pub fn compile_for_render(&mut self, project: &Project, revision: u64) -> Arc<Snapshot> {
        let _ = self.compile_as(project, revision, true);
        self.samples.wait_assets();
        // And the audio sources the compile asked for in the background (review 3: a file
        // tried again, or opened a moment ago, played as silence in a freeze or a bounce).
        let patience_audio = self
            .render_patience
            .unwrap_or(std::time::Duration::from_secs(300));
        if !self.samples.wait_audio(patience_audio) {
            self.renders_late += 1;
        }
        // And the pitch renders the first compile asked for (ADR 0054): the file holds the
        // edits, never the take as sung.
        let patience = self
            .render_patience
            .unwrap_or(std::time::Duration::from_secs(300));
        self.samples.wait_pitch(patience);
        let mut complete = self.samples.wait_pitch(std::time::Duration::ZERO);
        // r46:clip-make — and the made clips' renders (ADR 0180): the file holds the
        // riser as set, never its source or an older render. The compile below attaches them.
        complete &= self.samples.wait_make(patience);
        // And the warp renders (ADR 0061), asked once the pitch renders they read are in:
        // the file holds the full renders, never a bridge. A compile may ask for renders
        // the one before did not (a loop's last piece, a render a foreign project's
        // compile let go of): compiled again until one asks for nothing new.
        for _ in 0..4 {
            let _ = self.compile_as(project, revision, true);
            if self.samples.warp_pending() == 0 {
                break;
            }
            complete &= self.samples.wait_warp(patience);
        }
        let snapshot = self.compile_as(project, revision, true);
        if !complete || self.samples.warp_pending() > 0 {
            // Counted, and said: the render would carry a bridge or a pitch edit's source.
            self.renders_late += 1;
            log::warn!("an offline render compiled before every pitch or warp render was in");
        }
        snapshot
    }

    /// Offline renders ([`Self::compile_for_render`]) compiled before every pitch or warp
    /// render was in (their patience ran out): every caller compares it before and after
    /// and says so (the interface's `say_late`).
    pub fn renders_late(&self) -> u64 {
        self.renders_late
    }

    /// How long an offline render's compile waits for renders (tests: a short patience).
    #[doc(hidden)]
    pub fn set_render_patience(&mut self, patience: std::time::Duration) {
        self.render_patience = Some(patience);
    }

    /// Send a snapshot, first delivering units for any effect the engine does not have. It
    /// goes at once — mute, transport, arming, tempo, every other edit — except the new zone
    /// tables of Exemplars whose new starts are not read yet: those tracks keep the zones
    /// they had until the blocks are in the pool, so a note right after the edit plays as
    /// in memory (third review #6, fourth #2). They wait at most [`HOLD_BOUND`] from the
    /// first change that waited — never restarted by later ones — and then go anyway
    /// (counted: [`Self::tables_late`]); [`Self::flush_pending`] sends them, every frame,
    /// without compiling anything.
    pub fn set_snapshot(&mut self, snapshot: Arc<Snapshot>) {
        let unready = self.samples.unready_tracks();
        if unready.is_empty() {
            self.pending = None;
            self.pending_since = None;
            self.send_snapshot(snapshot);
            return;
        }
        let since = *self
            .pending_since
            .get_or_insert_with(std::time::Instant::now);
        if since.elapsed() >= HOLD_BOUND {
            self.pending = None;
            self.pending_since = None;
            self.tables_late += 1;
            self.send_snapshot(snapshot);
            return;
        }
        let now = self.with_previous_zones(&snapshot, &unready);
        self.pending = Some(snapshot);
        self.send_snapshot(now);
    }

    /// Send the newest snapshot, its waiting zone tables included, once their starts are
    /// read or the bound is reached (every frame; no compile). Returns whether one still
    /// waits.
    pub fn flush_pending(&mut self) -> bool {
        if self.pending.is_none() {
            return false;
        }
        let late = self
            .pending_since
            .is_some_and(|t| t.elapsed() >= HOLD_BOUND);
        if late || self.samples.starts_ready() {
            if late {
                self.tables_late += 1;
            }
            self.pending_since = None;
            if let Some(s) = self.pending.take() {
                self.send_snapshot(s);
            }
        }
        self.pending.is_some()
    }

    /// `snapshot` with the zone tables of `tracks` as the last snapshot sent had them (the
    /// zones' parameters and texts, and their samples); everything else as it is.
    fn with_previous_zones(
        &self,
        snapshot: &Arc<Snapshot>,
        tracks: &[cantus_core::TrackId],
    ) -> Arc<Snapshot> {
        use cantus_core::inst::sampler::zone_key;
        let Some(before) = self.rec.snapshot.as_ref() else {
            return snapshot.clone();
        };
        let mut s = (**snapshot).clone();
        for t in s.tracks.iter_mut().filter(|t| tracks.contains(&t.id)) {
            let Some(old) = before.tracks.iter().find(|o| o.id == t.id) else {
                continue;
            };
            let (
                cantus_core::InstrumentSpec::Native(new),
                cantus_core::InstrumentSpec::Native(was),
            ) = (&mut t.instrument, &old.instrument)
            else {
                continue;
            };
            if new.kind != was.kind {
                continue;
            }
            new.params.retain(|k, _| zone_key(k).is_none());
            new.params.extend(
                was.params
                    .iter()
                    .filter(|(k, _)| zone_key(k).is_some())
                    .map(|(k, v)| (k.clone(), *v)),
            );
            new.text.retain(|k, _| zone_key(k).is_none());
            new.text.extend(
                was.text
                    .iter()
                    .filter(|(k, _)| zone_key(k).is_some())
                    .map(|(k, v)| (k.clone(), v.clone())),
            );
            t.assets.clone_from(&old.assets);
        }
        Arc::new(s)
    }

    /// The last snapshot sent to the engine (tests).
    pub fn sent_snapshot(&self) -> Option<&Arc<Snapshot>> {
        self.rec.snapshot.as_ref()
    }

    /// Zone tables sent before their starts were read, the bound reached.
    pub fn tables_late(&self) -> u64 {
        self.tables_late
    }

    /// Snapshots compiled since the start.
    pub fn compiles(&self) -> u64 {
        self.compiles
    }

    /// Whether a snapshot waits for its zones' starts.
    pub fn snapshot_pending(&self) -> bool {
        self.pending.is_some()
    }

    fn send_snapshot(&mut self, snapshot: Arc<Snapshot>) {
        // An effect this snapshot no longer has is forgotten now, not when the engine hands
        // its unit back: a remove and its undo in quick succession then send a fresh unit
        // with the undo's snapshot (round 22, the soak builder's E1).
        // r41:ids — and one it holds with another place or kind is another insert (another
        // project's, whose ids started again from 1): forgotten, sent fresh.
        self.known_effects.retain(|id, (place, kind)| {
            placed_effects(&snapshot)
                .any(|(at, s)| s.id == *id && s.spec.kind == *kind && place.is_none_or(|p| p == at))
        });
        // fx3:tabula — the boards sent whole now bring their pedals.
        let whole: Vec<EffectId> = snapshot
            .effect_slots()
            .filter(|s| !self.known_effects.contains_key(&s.id))
            .map(|s| s.id)
            .collect();
        // The strips' inserts and the master's (ADR 0026).
        for (at, slot) in placed_effects(&snapshot) {
            if let Some(known) = self.known_effects.get_mut(&slot.id) {
                known.0 = Some(at); // r41:ids — a delivered unit's place, now known
                continue;
            }
            let unit = EffectUnit::new(slot, self.sample_rate as f32);
            if self
                .tx
                .push(EngineMessage::AddEffect(Box::new(unit)))
                .is_ok()
            {
                self.known_effects
                    .insert(slot.id, (Some(at), slot.spec.kind));
            } else {
                self.send_failures += 1;
            }
        }
        // fx3:tabula — Tabula's pedals (ADR 0131): each pedal a board the engine runs lacks,
        // built here and sent before the snapshot that names it.
        let slots: Vec<&cantus_core::EffectSlot> = snapshot.effect_slots().collect();
        let sr = self.sample_rate as f32;
        for (effect, pedal, unit) in self
            .known_pedals
            .update(&slots, |id| whole.contains(&id), sr)
        {
            let msg = EngineMessage::AddPedal {
                effect,
                pedal,
                unit,
            };
            if self.tx.push(msg).is_err() {
                self.send_failures += 1;
                self.known_pedals.forget(effect, pedal);
            }
        }
        // Native instruments: a track that no longer hosts one (or is gone) forgets its
        // unit — the engine hands it back as the snapshot lands — and a track that needs one
        // it has not been sent gets it first.
        self.known_instruments.retain(|track, (kind, _)| {
            snapshot
                .tracks
                .iter()
                .any(|t| t.id == *track && UnitKind::of_track(&snapshot, t) == Some(*kind))
        });
        let known = &self.known_instruments; // r35:dancer
        self.dance_feeds
            .retain(|t, s| known.get(&t).map(|k| k.1) == Some(s)); // r35:dancer
        let units = crate::inst::units_for(&snapshot, self.sample_rate as f32, |track, kind| {
            self.known_instruments.get(&track).map(|k| k.0) == Some(kind) // r40:chorda-src
        });
        for unit in units {
            let (track, kind, serial) = (unit.track, unit.kind, unit.serial);
            let feed = unit.unit.dance_feed(); // r35:dancer
            if self.tx.push(EngineMessage::AddInstrument(unit)).is_ok() {
                self.known_instruments.insert(track, (kind, serial));
                self.dance_feeds.insert(track, serial, feed); // r35:dancer
            } else {
                self.send_failures += 1;
            }
        }
        // Slot parts (ADR 0107): a kit per drum track, a chain per track with note effects,
        // built here; the engine keeps every one, so only what it lacks is sent.
        self.send_parts(crate::parts::needed(&snapshot));
        // Its slots' pass buffers (ADR 0107): the engine provisions slots as songs grow.
        self.send_cells(crate::parts::cells_needed(&snapshot));
        // r47:inserts - and room for its longest chain, before it lands (ADR 0181).
        self.send_chain_room(crate::chain_room::longest(&snapshot));
        // Compensation lines (ADR 0107): the engine's pool starts empty and is held to as
        // many lines as this snapshot can need, before it lands — none for a song nothing
        // in which can have latency.
        let lines = crate::pdc::lines_needed(&snapshot);
        if lines > self.pdc_lines {
            let fresh = crate::pdc::short_lines(lines - self.pdc_lines);
            if self.tx.push(EngineMessage::PdcLines(fresh)).is_ok() {
                self.pdc_lines = lines;
            } else {
                self.send_failures += 1;
            }
        }
        // The graph's plan (ADR 0031 §1.2) is compiled here, off the audio thread, and only
        // when the routing differs from the last snapshot sent: a knob turn sends none.
        let key = crate::graph::topology_key(&snapshot);
        let routed = self
            .rec
            .snapshot
            .as_ref()
            .is_some_and(|s| crate::graph::topology_key(s) == key);
        self.rec.snapshot = Some(snapshot.clone());
        // The automation's runtime first: the engine pairs it with the snapshot (ADR 0027).
        self.send(EngineMessage::Automation(
            crate::automation::Runtime::build(&snapshot),
        ));
        if routed {
            self.send(EngineMessage::SetSnapshot(snapshot));
        } else {
            let plan = crate::graph::compile(&snapshot);
            self.send(EngineMessage::SetSnapshotPlanned(snapshot, plan));
        }
    }

    /// Send parts until the engine holds `need` of each (ADR 0107). A part the queue had no
    /// room for is not counted: the engine asks for it (`EngineEvent::PartsNeed`).
    fn send_parts(&mut self, need: crate::parts::Needed) {
        let max = crate::messages::MAX_TRACKS;
        let sr = self.sample_rate as f32;
        while self.parts_sent.kits < need.kits.min(max) {
            if self
                .tx
                .push(EngineMessage::AddPart(crate::parts::kit(sr)))
                .is_err()
            {
                self.send_failures += 1;
                break;
            }
            self.parts_sent.kits += 1;
        }
        while self.parts_sent.note_fx < need.note_fx.min(max) {
            if self
                .tx
                .push(EngineMessage::AddPart(crate::parts::note_fx()))
                .is_err()
            {
                self.send_failures += 1;
                break;
            }
            self.parts_sent.note_fx += 1;
        }
        // r50:notes (ADR 0191)
        while self.parts_sent.feeds < need.feeds.min(max) {
            if self
                .tx
                .push(EngineMessage::AddPart(crate::parts::feed()))
                .is_err()
            {
                self.send_failures += 1;
                break;
            }
            self.parts_sent.feeds += 1;
        }
    }

    /// Provision slots until the engine has `need` track and strip slots (ADR 0107). A send
    /// the queue had no room for is not counted: the engine asks for it.
    fn send_cells(&mut self, need: (usize, usize)) {
        let more = (
            need.0.saturating_sub(self.cells_sent.0),
            need.1.saturating_sub(self.cells_sent.1),
        );
        if more == (0, 0) {
            return;
        }
        let cells = crate::parts::SlotCells::new(self.sample_rate as f32, more.0, more.1);
        if self.tx.push(EngineMessage::Cells(Box::new(cells))).is_ok() {
            self.cells_sent = (self.cells_sent.0 + more.0, self.cells_sent.1 + more.1);
        } else {
            self.send_failures += 1;
        }
    }

    /// r47:inserts - room for chains of `inserts` on every strip slot and the master (ADR
    /// 0181), when the engine has less. A send the queue had no room for is not counted:
    /// the engine asks for it (`EngineEvent::ChainNeed`).
    fn send_chain_room(&mut self, inserts: usize) {
        if inserts <= self.chain_sent {
            return;
        }
        let cap = crate::chain_room::room_for(inserts);
        let room = crate::chain_room::ChainRoom::new(cap, crate::messages::MAX_STRIPS);
        if self
            .tx
            .push(EngineMessage::ChainRoom(Box::new(room)))
            .is_ok()
        {
            self.chain_sent = cap;
        } else {
            self.send_failures += 1;
        }
    }

    /// r47:inserts - the chains' room the engine has (or been sent).
    pub fn chain_room_sent(&self) -> usize {
        self.chain_sent
    }

    /// The track and strip slots the engine has provisioned (or been sent).
    pub fn slots_sent(&self) -> (usize, usize) {
        self.cells_sent
    }

    /// The slot parts sent to the engine, which holds every one (ADR 0107).
    pub fn parts_sent(&self) -> crate::parts::Needed {
        self.parts_sent
    }

    /// Ask for one track's instrument telemetry (its editor is open), or for none.
    pub fn set_instrument_probe(&mut self, track: Option<TrackId>) {
        self.send(EngineMessage::SetInstrumentProbe(track));
    }

    pub fn play(&mut self) {
        self.send(EngineMessage::Play);
    }

    pub fn stop(&mut self) {
        self.send(EngineMessage::Stop);
    }

    pub fn seek(&mut self, tick: Ticks) {
        self.position = tick;
        self.engine_position = tick;
        self.seeks += 1;
        self.send(EngineMessage::Seek(tick));
    }

    /// Audition a decoded sample through the output (the sample browser), or fade the
    /// audition out with `None`.
    pub fn preview(&mut self, sample: Option<(Arc<cantus_core::SampleData>, f32)>) {
        self.send(EngineMessage::Preview(sample));
    }

    /// The audition's level from now on, ramped in while it plays. // r39:fixes
    pub fn set_preview_gain(&mut self, gain: f32) {
        self.send(EngineMessage::PreviewGain(gain));
    }

    pub fn note_on(&mut self, track: TrackId, pitch: u8, velocity: u8) {
        self.send(EngineMessage::NoteOn {
            track,
            pitch,
            velocity,
        });
    }

    pub fn note_off(&mut self, track: TrackId, pitch: u8) {
        self.send(EngineMessage::NoteOff { track, pitch });
    }

    pub fn set_live_track(&mut self, track: Option<TrackId>) {
        self.send(EngineMessage::SetLiveTrack(track));
    }

    /// Tracks that play the live notes too (the armed instrument tracks of a recording
    /// pass); empty for none. At most `MAX_LIVE_ECHO` are taken.
    pub fn set_live_echo(&mut self, tracks: &[TrackId]) {
        let mut a = [None; crate::messages::MAX_LIVE_ECHO];
        for (o, t) in a.iter_mut().zip(tracks) {
            *o = Some(*t);
        }
        self.send(EngineMessage::SetLiveEcho(a));
    }

    pub fn set_recording(&mut self, on: bool) {
        self.send(EngineMessage::SetRecording(on));
    }

    pub fn panic(&mut self) {
        self.send(EngineMessage::Panic);
    }

    /// Drain events from the audio thread. Call once per UI frame. Returns how many
    /// events were processed.
    pub fn poll(&mut self) -> usize {
        self.sync_devices();
        // r51:aula-air — the responses the Aula store's worker made since the last poll.
        for (effect, pedal, m) in crate::fx::aula_store::take_ready(&self.aula_ready) {
            self.send(EngineMessage::EffectMemory {
                effect,
                pedal,
                memory: crate::effects::EffectMemory::Aula(Box::new(m)),
            });
        }
        let mut n = 0;
        // The master's true peak is the highest of every block drained, not the last's
        // (ADR 0052, review 1).
        let mut true_peak: Option<f32> = None;
        while let Ok(ev) = self.rx.pop() {
            n += 1;
            match ev {
                EngineEvent::Position {
                    tick,
                    heard,
                    playing,
                } => {
                    self.position = heard;
                    self.engine_position = tick;
                    self.playing = playing;
                }
                EngineEvent::NoteInput(note) => self.note_inputs.push(note),
                EngineEvent::ReceivedNote(note) => self.received.0.push(note), // r50:notes
                EngineEvent::ReceivedControl(c) => self.received.1.push(c),
                // r45:fix-engine (A-H2)
                EngineEvent::LiveChoice {
                    track,
                    latched,
                    pedal,
                } => {
                    let c = crate::messages::LiveChoice {
                        track,
                        latched,
                        pedal,
                    };
                    if self.live_choices.len() >= MAX_LIVE_CHOICES {
                        self.live_choices.pop_front();
                    }
                    self.live_choices.push_back(c);
                    self.live_choice_now.insert(track, c);
                }
                EngineEvent::Session(e) => self.session_events.push(e), // r33:session
                EngineEvent::ControlInput(c) => self.control_inputs.push(c),
                EngineEvent::ExprInput(e) => self.expr_inputs.push(e), // r33:mpe
                EngineEvent::Garbage(old) => drop(old),
                EngineEvent::GarbageEffect(unit) => {
                    // A replaced unit's id lives on in its successor; so does one whose id the
                    // last snapshot sent still has (a new unit went with it).
                    // r41:ids — of its kind: a unit another project's insert left with this
                    // id is not the one sent for it now.
                    let resent = self.rec.snapshot.as_ref().is_some_and(|s| {
                        s.effect_slots()
                            .any(|e| e.id == unit.id && e.spec.kind == unit.kind)
                    });
                    let ours = self
                        .known_effects
                        .get(&unit.id)
                        .is_some_and(|k| k.1 == unit.kind);
                    if !unit.replaced && !resent && ours {
                        self.known_effects.remove(&unit.id);
                    }
                    drop(unit);
                }
                EngineEvent::FxParam { effect, event } => self.fx_params.push((effect, event)),
                EngineEvent::InstParam { track, event } => self.inst_params.push((track, event)),
                EngineEvent::GarbageInstrument(unit) => {
                    // Only forget it if it is the unit we think the engine holds: a unit
                    // replaced long ago can come back after its successor was sent.
                    if self.known_instruments.get(&unit.track).map(|k| k.1) == Some(unit.serial) {
                        self.known_instruments.remove(&unit.track);
                    }
                    drop(unit);
                }
                EngineEvent::PdcNeed { count, delay } => {
                    let lines = crate::pdc::lines_for(count, delay);
                    self.send(EngineMessage::PdcLines(lines));
                }
                EngineEvent::GarbageLines(lines) => drop(lines),
                // ADR 0107: parts the engine lacked (a send that found the queue full).
                EngineEvent::PartsNeed {
                    kits,
                    note_fx,
                    feeds,
                } => {
                    let s = self.parts_sent;
                    self.send_parts(crate::parts::Needed {
                        kits: s.kits + kits,
                        note_fx: s.note_fx + note_fx,
                        feeds: s.feeds + feeds,
                    })
                }
                EngineEvent::GarbagePart(part) => drop(part),
                EngineEvent::CellsNeed { tracks, strips } => self.send_cells((tracks, strips)),
                EngineEvent::GarbageCells(cells) => drop(cells),
                // r47:inserts - ADR 0181.
                EngineEvent::ChainNeed { inserts } => {
                    // Asked: what was sent did not arrive (a full queue) — send it again.
                    self.chain_sent = self.chain_sent.min(inserts.saturating_sub(1));
                    self.send_chain_room(inserts);
                }
                EngineEvent::GarbageChains(room) => drop(room),
                EngineEvent::PingDone(job) => self.pings.push(job), // r36:external
                EngineEvent::EffectNeed {
                    effect,
                    pedal,
                    need,
                } => {
                    // fxc:comparatio — the live answer: a Comparatio's reference too.
                    let memory = match need.need() {
                        // r51:aula-air — Aula's response made on the store's worker, off
                        // this (the interface's) thread; a later poll sends it.
                        crate::effects::MemoryNeed::Aula(n) => {
                            crate::fx::aula_store::build_later(
                                &self.aula_ready,
                                effect,
                                pedal,
                                n,
                                self.sample_rate as f32,
                            );
                            continue;
                        }
                        // r47:recorder — a recorder's ring, from the live engine's store.
                        crate::effects::MemoryNeed::StripRec(n) => {
                            crate::effects::EffectMemory::StripRec(Some(self.strip_recs.ring(
                                n.effect,
                                n.frames,
                                self.sample_rate.round() as u32,
                            )))
                        } // r47:recorder
                        other => {
                            crate::effects::EffectMemory::build_live(other, self.sample_rate as f32)
                        }
                    };
                    self.send(EngineMessage::EffectMemory {
                        effect,
                        pedal,
                        memory,
                    });
                }
                EngineEvent::GarbageMemory(memory) => drop(memory),
                EngineEvent::Record(mark) => self.rec.mark(mark),
                EngineEvent::GarbageRecorder(rings) => self.rec.rings_back(rings),
                EngineEvent::GarbagePreview(sample) => drop(sample),
                EngineEvent::GarbageAutomation(rt) => drop(rt),
                EngineEvent::GarbagePlan(plan) => drop(plan),
            }
        }
        // The blocks' reports (ADR 0107), each folded as its own event was.
        if let Some(mut reports) = self.reports.take() {
            n += reports.drain(|r| {
                let m = &r.meters;
                for (p, v) in self.comp_peak.iter_mut().zip(m.comp) {
                    *p = p.max(v);
                }
                self.rec.meter(m);
                let tp = m.master_loudness.true_peak;
                true_peak = Some(true_peak.map_or(tp, |p| p.max(tp)));
                self.meters.clone_from(m);
                self.rec.engine_latency(&r.stats);
                self.stats = r.stats;
                if let Some(t) = r.modulation {
                    self.modulation = t;
                }
            });
            self.reports = Some(reports);
        }
        if let Some(tp) = true_peak {
            self.meters.master_loudness.true_peak = tp;
        }
        n
    }

    /// How many seeks were sent (ADR 0068).
    pub fn seeks(&self) -> u64 {
        self.seeks
    }

    /// The session's presses sent since the last call, for the conductor (ADR 0076). // r33:session
    /// Start a unit's latency ping (ADR 0094). The transport is stopped first by the caller.
    pub fn start_ping(&mut self, job: Box<crate::external_ping::PingJob>) {
        self.send(EngineMessage::StartPing(job)); // r36:external
    }

    /// The pings that finished since the last call, each to be evaluated
    /// ([`crate::external_ping::PingJob::evaluate`]). r36:external
    #[allow(clippy::vec_box)]
    pub fn take_pings(&mut self) -> Vec<Box<crate::external_ping::PingJob>> {
        std::mem::take(&mut self.pings)
    }

    pub fn take_session_msgs(&mut self) -> Vec<crate::messages::SessionMsg> {
        std::mem::take(&mut self.session_msgs) // r33:session
    } // r33:session

    /// A change of the session's state, for the view (the conductor tells them). // r33:session
    pub fn push_session_event(&mut self, e: crate::messages::SessionEvent) {
        self.session_events.push(e); // r33:session
    } // r33:session

    /// The session view's changes since the last call, in order (ADR 0076). // r33:session
    pub fn take_session_events(&mut self) -> Vec<crate::messages::SessionEvent> {
        std::mem::take(&mut self.session_events) // r33:session
    } // r33:session

    /// r45:fix-engine (review A-H2) — every change of a track's live choice since the last
    /// call, oldest first (the newest [`MAX_LIVE_CHOICES`] when nobody took them).
    pub fn take_live_choices(&mut self) -> Vec<crate::messages::LiveChoice> {
        self.live_choices.drain(..).collect()
    }

    /// r45:fix-engine (review A-H2) — `track`'s live choice as the engine last said it: what
    /// its next live note is played with. `None` before its zone reached the engine.
    pub fn live_choice(&self, track: TrackId) -> Option<crate::messages::LiveChoice> {
        self.live_choice_now.get(&track).copied()
    }

    /// Live notes recorded since the last call.
    pub fn take_note_inputs(&mut self) -> Vec<NoteInput> {
        std::mem::take(&mut self.note_inputs)
    }

    /// r50:notes — the notes and the controllers armed tracks received from the tracks whose
    /// notes they take, while recording (ADR 0191): each names the track that received it.
    #[allow(clippy::type_complexity)]
    pub fn take_received(
        &mut self,
    ) -> (
        Vec<Received<NoteInput>>,
        Vec<Received<crate::messages::ControlInput>>,
    ) {
        std::mem::take(&mut self.received)
    }

    /// Live controllers recorded since the last call (ADR 0068).
    pub fn take_control_inputs(&mut self) -> Vec<crate::messages::ControlInput> {
        std::mem::take(&mut self.control_inputs)
    }

    /// Per-note values from an MPE controller recorded since the last call (ADR 0080). // r33:mpe
    pub fn take_expr_inputs(&mut self) -> Vec<crate::inst::mpe::ExprInput> {
        std::mem::take(&mut self.expr_inputs) // r33:mpe
    }

    /// Per-note values as if the engine had reported them (tests and tools). // r33:mpe
    pub fn inject_expr_inputs(&mut self, e: &[crate::inst::mpe::ExprInput]) {
        self.expr_inputs.extend_from_slice(e);
    }

    /// The position being **heard**: the engine's own less the output's latency (ADR
    /// 0022). The transport readout, the playhead and anything placed "at the playhead"
    /// read this, so what is shown is what is heard.
    pub fn position(&self) -> Ticks {
        self.position
    }

    /// Where the engine is rendering, ahead of [`Self::position`] by the latency.
    pub fn engine_position(&self) -> Ticks {
        self.engine_position
    }

    pub fn is_playing(&self) -> bool {
        self.playing
    }

    // r33:session
    /// How many stops were sent through this handle.
    pub fn stops(&self) -> u64 {
        self.stops
    }

    pub fn meters(&self) -> &Meters {
        &self.meters
    }

    /// Readings as if the engine had sent them, for the dummy engine's tests and screenshots
    /// (it sends none); a running engine's next report replaces them.
    /// Where the engine is heard and whether it plays, as if it had reported it, for the
    /// dummy engine's tests (round 29: a controller's move recorded at its message's time).
    #[doc(hidden)]
    pub fn set_heard_for_tests(&mut self, position: Ticks, playing: bool) {
        self.position = position;
        self.engine_position = position;
        self.playing = playing;
    }

    #[doc(hidden)]
    pub fn set_meters(&mut self, meters: Meters) {
        self.meters = meters;
    }

    /// The modulators' live values, as the engine last reported them (ADR 0057).
    pub fn modulation(&self) -> &crate::modulator::ModTelemetry {
        &self.modulation
    }

    pub fn stats(&self) -> &EngineStats {
        &self.stats
    }

    pub fn send_failures(&self) -> u64 {
        self.send_failures
    }

    pub fn known_effect_count(&self) -> usize {
        self.known_effects.len()
    }

    pub fn known_instrument_count(&self) -> usize {
        self.known_instruments.len()
    }
}

/// The scope rings' places (ADR 0056), every one empty (ADR 0107): a ring is made off the
/// audio thread the first time a Speculum is watched in it ([`EngineHandle::watch_scope`]).
fn scope_rings() -> Vec<Option<Consumer<crate::fx::speculum::ScopeChunk>>> {
    (0..crate::fx::speculum::MAX_SCOPES).map(|_| None).collect()
}

/// r41:ids — every insert of `snapshot` with the chain that holds it: the strips', then the
/// master's ([`cantus_core::StripId::MASTER`]).
fn placed_effects(
    snapshot: &Snapshot,
) -> impl Iterator<Item = (cantus_core::StripId, &cantus_core::EffectSlot)> {
    snapshot
        .strips
        .iter()
        .flat_map(|st| st.effects.iter().map(move |e| (st.id, e)))
        .chain(
            snapshot
                .master_effects
                .iter()
                .map(|e| (cantus_core::StripId::MASTER, e)),
        )
}

/// The analyser's ring (ANALYSER_SAMPLES, allocated here, before the processor moves to
/// its thread), its producer given to `processor`: the one way both the device's engine
/// and a manual one get theirs, so the two cannot drift.
fn analyser_ring(processor: &mut Processor) -> Consumer<f32> {
    let (tx, rx) = RingBuffer::<f32>::new(ANALYSER_SAMPLES);
    processor.attach_analyser(tx);
    rx
}
