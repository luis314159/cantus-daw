//! The audio-thread processor. Owns every voice, buffer and queue it needs; after
//! construction it never allocates, locks, logs or panics (ADR 0005).
//!
//! Signal flow: **track** (instrument → channel gain/balance) → its **strip** (polarity →
//! swap → inserts, each through its slot's dry/wet → the strip's EQ → width → gain/pan
//! through the pan law → mute) → the strip it feeds, or the master (width → gain/balance
//! → polarity) — **and**, post-fader, a copy at each send's level into the strip the
//! send names.
//!
//! **A graph, run by a pool** (ADR 0031 §1–§2, `crate::graph`, `crate::sched`). This file
//! and its children are the control phase and the glue: messages, MIDI, the input ring,
//! recording marks, the transport, snapshots and delay compensation; then each block is
//! cut into **passes** (at loop wraps, automation control points and every `PASS_FRAMES`),
//! and in each pass every node runs once — the tracks (`graph/track.rs`) and the strips
//! (`graph/strip.rs`) on whichever thread of the pool takes them, each gathering its inputs
//! in the canonical order from what its predecessors left (`graph/gather.rs`); then the
//! master (`graph/master.rs`) on the callback. Who runs which node, and when, cannot
//! change a sample: the pool's output is the serial engine's, to the bit.
//!
//! **State lives in cells** (`graph/exec.rs`): each node's state, outputs and each
//! worker's scratch behind try-only cells shared with the pool. The control phase reaches
//! them between passes; a borrow that fails there or in a node is a scheduler bug, counted
//! in `EngineStats::schedule_conflicts` and skipped, never waited on.
//!
//! Firmus renders mono and is copied into both channels; Pulsus renders **stereo**,
//! because a pad carries its own pan and a kit is a dozen sources on one channel. From
//! the track's own gain onwards the two are the same signal path.
//!
//! Polarity sits at the *input* of a channel, where a console's Ø switch is, so that what
//! comes out of the strip is the whole channel inverted — inserts and all. On the master
//! it sits at the very end, which is the same place for the same reason: it is the last
//! thing before the output.

use crate::effects::EffectUnit;
use crate::graph::notes::Listener;
use crate::graph::{GraphPlan, PASS_FRAMES};
use crate::inst::{Controller, NativeUnit, NoteOn, UnitKind};
use crate::messages::*;
use crate::transport::Transport;
use cantus_core::{
    apply_width, balance_gains, EffectId, InstrumentSpec, NoteEvent, PanLaw, SendTap, Snapshot,
    StripId, TrackId,
};
use cantus_dsp::{ChannelEq, Click, Firmus, FirmusSettings, Pulsus, Wave};
use rtrb::{Consumer, Producer, RingBuffer};
use std::sync::Arc;
use std::time::Instant;

/// Automation (ADR 0027): control points, ramps, configured copies.
#[path = "processor_auto.rs"]
mod auto;
// The session on the audio thread: installs on the control grid (ADR 0076).
/// The notes a track's chances leave out (ADR 0188). // r48:motor
#[path = "graph/chance.rs"]
pub(crate) mod chance;
/// The graph's tasks: clustering, ranks, the serial hint.
#[path = "graph/cluster.rs"]
pub(crate) mod cluster;
/// What a pass reads: its context and the task map.
#[path = "graph/ctx.rs"]
pub(crate) mod ctx;
/// Every node's cells, as the pool shares them; the engine's `sched::Graph`.
#[path = "graph/exec.rs"]
pub(crate) mod exec;
#[path = "graph/feed_run.rs"]
pub(crate) mod feed_run; // r50:notes — a track's notes into another track (ADR 0191)
/// The master node: its chain's state and installation (ADR 0026).
#[path = "graph/master.rs"]
mod master;
/// The master node's pass: gather, chain, strip, take, click.
#[path = "graph/master_run.rs"]
mod master_run;
/// Messages, MIDI and live notes.
#[path = "processor_monitor.rs"]
pub(crate) mod monitor;
#[path = "session_rt.rs"]
mod session_rt;

/// Snapshots, delay compensation, chains, and handing things back.
#[path = "processor_feeds.rs"] // r50:notes
mod feeds; // r50:notes — a track's notes into another track, between passes (ADR 0191)
#[path = "processor_livetech.rs"] // r45:roll-views
mod livetech; // r45:roll-views (ADR 0172): the live zone's keys and pedal
#[path = "processor_msg.rs"]
mod msg;
#[path = "processor_outs.rs"] // r47:inserts
mod outs; // r47:inserts — strips straight to the interface's outputs (ADR 0181 §7)
#[path = "processor_parts.rs"]
pub(crate) mod parts_rt;
/// The block: passes, the pool, and what is folded back after each.
#[path = "processor_pass.rs"]
mod pass;
/// The pool: how many workers, their start, the schedule fuzz's hook.
#[path = "processor_pool.rs"]
mod pool;
/// Input, monitoring, recording and audio clips (ADR 0025).
#[path = "processor_rec.rs"]
pub(crate) mod rec;
/// Calls into `cantus-rt` (FTZ/DAZ, the callback's priority), behind one small seam.
#[path = "graph/rt_shim.rs"]
mod rt_shim;
#[path = "processor_snap.rs"]
mod snap;

#[path = "listen_fork.rs"] // r34:listen
mod listen_fork; // r34:listen
pub(crate) use listen_fork::Cells;
pub use listen_fork::Refusal; // r34:listen // r34:listen
#[path = "processor_ext.rs"] // r36:external
mod ext_midi; // r36:external
/// The strip nodes: state, gather and outputs.
#[path = "graph/strip.rs"]
pub(crate) mod strip;
/// A strip node's chain and outputs.
#[path = "graph/strip_run.rs"]
mod strip_run;
#[path = "processor_sync.rs"] // r33:sync
mod sync_run; // r33:sync
/// The track nodes.
#[path = "graph/track.rs"]
pub(crate) mod track;
/// The clips' controller lanes into the track nodes' instruments (ADR 0068).
#[path = "graph/track_controls.rs"]
pub(crate) mod track_controls;
#[path = "processor_tuning.rs"] // r42:tuning
pub(crate) mod tuning_rt; // r42:tuning

use exec::Nodes;
use master::MasterStrip;
pub use pool::{default_workers, on_worker_start, Workers, MAX_WORKERS};
pub use rt_shim::AudioHost;
use strip::{StripOut, StripSlot};
use track::{TrackOut, TrackSlot};

/// Tag used for live (keyboard/MIDI) notes so they never collide with sequenced note ids.
pub(crate) const LIVE_TAG: u64 = u64::MAX;
/// How many snapshots we can hold back when the garbage queue is full.
const PENDING_GARBAGE: usize = 8;
/// MIDI events drained per block at most.
const MAX_MIDI_PER_BLOCK: usize = 512;
/// Inserts that may hear a track's notes at once (ADR 0022): ten for every strip and the
/// master — a project-wide pool, not a chain's length (r47:inserts, ADR 0181: a chain is
/// as long as it needs; a song with more than 2 570 inserts listening to notes is not one
/// anybody makes, and the rest would hear none, counted in `dropped_events`).
pub(crate) const MAX_LISTENERS: usize = (MAX_STRIPS + 1) * crate::chain_room::START_CHAIN;
/// r47:inserts - distinct insert latenesses kept for a loop's wrap (`scope_delays`): the
/// same pool's size; only distinct values are kept.
pub(crate) const MAX_LATES: usize = (MAX_STRIPS + 1) * crate::chain_room::START_CHAIN;

/// Which of the slot's instruments is the live one.
///
/// A slot holds **both** engines rather than a boxed trait object, because switching a
/// track's instrument must not allocate on the audio thread — and neither must the
/// snapshot that carries the switch. It costs a few kilobytes per slot and buys a rule
/// that cannot be broken by accident (ADR 0005).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(crate) enum SlotInstrument {
    Firmus,
    Pulsus,
    /// A native instrument's unit (ADR 0023), in `TrackSlot::native`.
    Native,
    /// One of another track's outputs (ADR 0100): plays what its source renders into its
    /// bus (`TrackSlot::outs`), nothing of its own. // r37:drums
    Tap,
}

/// The pool the processor drives, when it has workers.
type EnginePool = crate::sched::Pool<Nodes, crate::sched::ChaseLev, crate::sched::DynChaos>;

#[allow(clippy::vec_box)]
pub struct Processor {
    sample_rate: f64,
    rx: Consumer<EngineMessage>,
    tx: Producer<EngineEvent>,
    midi_rx: Consumer<MidiEvent>,
    snapshot: Option<Arc<Snapshot>>,
    /// A snapshot that arrived while playing off the automation's grid, with its plan: it
    /// is installed on the grid (`session_rt.rs`, ADR 0076 §7).
    deferred: Option<(Arc<Snapshot>, Option<Box<GraphPlan>>)>,
    pending_garbage: Vec<Arc<Snapshot>>,
    /// Effect units received but not yet claimed by a snapshot.
    incoming_effects: Vec<Box<EffectUnit>>,
    /// Scratch space while re-ordering a track's chain (never grows past one chain).
    scratch_effects: Vec<Box<EffectUnit>>,
    /// r47:inserts - a chain's hard bypasses while it is re-ordered, as long as the room.
    scratch_off: Vec<(EffectId, bool)>,
    /// r47:inserts - the inserts every chain has room for (ADR 0181), and the room last
    /// asked for (`EngineEvent::ChainNeed`).
    chain_cap: usize,
    chain_asked: usize,
    /// Native instrument units received but not yet claimed by a snapshot.
    incoming_instruments: Vec<Box<NativeUnit>>,
    /// The parts a slot holds only while its track uses them — Pulsus kits, note-effect
    /// chains — that are in no slot now (ADR 0107, `processor_parts.rs`).
    parts: parts_rt::Spares,
    /// Track and strip slots provisioned (ADR 0107): the first `ready` of each have their
    /// pass buffers; a track or strip is only ever given one of them.
    ready: (usize, usize),
    /// A snapshot waiting for slots to be provisioned, with its plan; the slots last asked
    /// for (`EngineEvent::CellsNeed`).
    cells_wait: Option<(Arc<Snapshot>, Option<Box<GraphPlan>>)>,
    cells_asked: (usize, usize),
    /// The track whose instrument reports telemetry (its editor is open).
    probed: Option<TrackId>,
    transport: Transport,
    /// Every node's cells (`graph/exec.rs`), shared with the pool's workers.
    nodes: Arc<Nodes>,
    /// The pool (ADR 0031 §2), when this processor has workers; `None` is `W = 0`, the
    /// serial engine on the callback alone.
    pool: Option<EnginePool>,
    /// Each slot's track and strip id, mirrored here so the control phase finds a slot
    /// without borrowing every node.
    track_ids: Box<[Option<TrackId>; MAX_TRACKS]>,
    strip_ids: Box<[Option<StripId>; MAX_STRIPS]>,
    /// Snapshot track index → slot index.
    track_to_slot: Vec<usize>,
    /// Snapshot strip index → strip slot index.
    strip_to_slot: Vec<usize>,
    /// Strip slots in processing order, from the plan.
    strip_play_order: Vec<usize>,
    /// The graph (ADR 0031 §1.2): nodes, order, canonical inputs. Compiled on the UI
    /// thread and sent with its snapshot, or compiled here in place when one arrives
    /// without (`graph::plan`).
    plan: Box<GraphPlan>,
    /// The tasks the pool runs (clusters, ranks), and whether the task map must be
    /// resolved again before the next pass (a plan, a slot or a line changed).
    topo: cluster::TaskTopo,
    map_dirty: bool,
    /// When the tasks were last clustered (blocks), and each slot's measured cost (ns per
    /// block, smoothed): what clustering and ranks are made of.
    clustered_at: u64,
    clustered_costs: bool,
    track_cost: [f32; MAX_TRACKS],
    strip_cost: [f32; MAX_STRIPS],
    /// Scratch: each plan node's cost, for the clustering.
    node_cost: Vec<f64>,
    /// The work the pool reported over this block's passes (the adaptive rule's load),
    /// the pool's wakes already counted, and the fuzz's schedule seed.
    block_work: u64,
    pool_wakes: u64,
    shuffle: Option<u64>,
    /// Instruments may split their voices over the pool (ADR 0038); `CANTUS_VOICE_SPLIT=0`
    /// or [`Processor::set_voice_split`] turns it off (the same bits either way).
    split_voices: bool,
    /// An offline render: frozen renders' readers wait for their blocks (ADR 0064).
    offline: bool,
    /// r42:tuning — the MTS-ESP master (ADR 0156), read each live block by the tracks that
    /// follow it; an offline render plays the table its snapshot was compiled with.
    external_tuning: Arc<dyn crate::tuning::ExternalTuning>,
    /// Low-latency monitoring (ADR 0064 §4): the insert limit in samples, when on.
    low_latency: Option<usize>,
    /// The meters say which inserts the last plan bypasses (`name_ll_off`).
    ll_named: bool,
    click: Click,
    /// The browser's audition voice, mixed after the master strip like the click.
    preview: crate::preview::Preview,
    metronome: bool,
    next_beat_tick: f64,
    live_track: Option<TrackId>,
    /// Tracks that play the live notes too (`EngineMessage::SetLiveEcho`).
    live_echo: [Option<TrackId>; crate::messages::MAX_LIVE_ECHO],
    /// r45:roll-views — each slot's live technique (the zone's latch, the pedal), and the one
    /// the live note being sounded carries (ADR 0172).
    live_choice: [livetech::LiveChoice; MAX_TRACKS], // r45:roll-views
    live_tech_now: Option<cantus_core::play_profile::NoteTech>, // r45:roll-views
    mpe: msg::mpe_live::MpeLive,                                // r33:mpe — live MPE (ADR 0080)
    recording: bool,
    /// r50:notes — the pass of the loop the recording began in (ADR 0191).
    lap_from: u32,
    stats: EngineStats,
    meters: Box<Meters>,
    /// The block's report on its way out (ADR 0107): meters, stats and the modulators'
    /// values, in a mailbox of their own; its reading end until someone takes it.
    reports: crate::report::Outbox,
    reports_in: Option<crate::report::Reports>,
    /// The modulators' values made this block, for its report.
    modulation: Option<crate::modulator::ModTelemetry>,
    /// Whether `transport.playing` was true on the previous block (to emit note-offs).
    was_playing: bool,
    capture_target: CaptureTarget,
    /// The strip slot being captured, resolved when the target or the snapshot changes.
    capture_slot: Option<usize>,
    /// The effect the analyser looks at.
    analysed: Option<cantus_core::EffectId>,
    /// r40:pads — the keyed insert whose key its strip plays (*Hear the key*, ADR 0118).
    hear_key: Option<cantus_core::EffectId>,
    /// fx3:contract — the analysed board's pedal whose editor is open.
    analysed_pedal: Option<cantus_core::fx::tabula::PedalId>,
    /// fx3:tabula — where the boards run, for handing back their faded pedals.
    boards: crate::fx::tabula::Boards,
    /// The Speculums whose signals go to the scope rings (ADR 0056).
    scoped: [Option<cantus_core::EffectId>; crate::fx::speculum::MAX_SCOPES],
    /// How late each watched Speculum's signal is against the transport (`scope_delays`).
    scoped_delay: [usize; crate::fx::speculum::MAX_SCOPES],
    /// The master's samples for the stage's visualiser (ADR 0091). // r35:stage
    pub(crate) master_tap: crate::master_tap::MasterTap, // r35:stage
    /// Every distinct non-zero lateness of an insert (`EffectUnit::late`, `scope_delays`),
    /// the first `late_n` of it: after a loop wrap each insert's own wrap is that many
    /// samples later, and a pass is cut there so it hears the loop's start exactly at
    /// every block size (review of fix3). Allocated once, filled on the audio thread.
    lates: Box<[usize]>,
    late_n: usize,
    /// The same for the inserts that follow the song (`EffectUnit::follows_song`, and a
    /// watched Speculum, which dates its frames): only their steps cut passes inside a
    /// ramp (review 2, finding 10), the first `follow_n`.
    follow_lates: Box<[usize]>,
    follow_n: usize,
    /// fix-a (A-M3): an effect may be moving memory in or holding some to give back:
    /// `msg::sweep_spent` looks after each block while it is.
    fx_busy: bool,
    /// Delay compensation (`crate::pdc`): the planner of the lines the nodes run.
    pdc: Box<crate::pdc::Compensation>,
    /// Scratch for the callback's own delayed edges (the click, a silent take).
    /// The master's loudness meter, fed after the master strip (ADR 0052).
    master_loud: Box<master_run::MasterLoud>,
    edge_l: Vec<f32>,
    edge_r: Vec<f32>,
    /// How late each strip slot's fader output is against the timeline, in samples: the
    /// compensation it waits for plus its own inserts' latency (ADR 0018's `P`).
    strip_post: Box<[usize; MAX_STRIPS]>,
    /// Each strip slot's input arrival, as planned (ADR 0018's `A`).
    strip_arrive: Box<[usize; MAX_STRIPS]>,
    /// r46:input-well — each strip slot's own time offset, in frames (ADR 0176 §4):
    /// positive later than the mix, negative earlier; planned by `compensate`.
    strip_offset: Box<[i64; MAX_STRIPS]>, // r46:input-well
    /// r47:inserts — each strip slot's device output, as the snapshot asks (ADR 0181 §7);
    /// `any_direct` when one does; the device's channel count this block; and outputs 1–2
    /// kept aside past the callback's routing (empty but on the device's processor, the
    /// only one that plays them).
    strip_direct: Box<[Option<cantus_core::DeviceOut>; MAX_STRIPS]>, // r47:inserts
    any_direct: bool,    // r47:inserts
    out_channels: usize, // r47:inserts
    held_outs: Vec<f32>, // r47:inserts
    held_used: bool,     // r47:inserts
    /// A render's floor under one snapshot strip's arrival (index, frames): a bounce
    /// through its inserts enters the chain as late as it did live (review 3).
    arrive_floor: Option<(usize, usize)>,
    /// What reaches the master arrives this late, as planned (before its chain).
    master_arrive: usize,
    /// The inserts' and instruments' latencies when compensation was last planned, as one
    /// number (`Self::latency_signature`): a pass that finds another re-plans (ADR 0056).
    latency_sig: u64,
    /// The click's line (the output's latency) and the captured strip's (its path to the
    /// master), so both come out with the music they belong to (ADR 0022).
    click_line: Option<usize>,
    capture_line: Option<usize>,
    /// Samples played since the last start or seek: until the output's latency has passed,
    /// what is heard is still the start point (ADR 0022).
    played: u64,
    /// MIDI into effects (ADR 0022, `graph::notes`): how many listeners the cells hold,
    /// the last plan's (so a re-plan keeps their cursors), and which track slots have one.
    /// The notes themselves wait in the tracks' outboxes.
    listener_count: usize,
    listeners_prev: Vec<Listener>,
    listened: [bool; MAX_TRACKS],
    /// r50:notes — some track takes another's notes (ADR 0191): with none, nothing of it runs.
    any_follow: bool,
    /// Samples processed before the current block: the clock notes to effects are timed
    /// on. `note_at` is the time of notes sent outside the passes (live notes,
    /// all-notes-off).
    clock: u64,
    note_at: u64,
    /// Blocks and passes run (the stamps nodes compare against).
    block: u64,
    pass: u64,
    /// Whether the last block ran on the pool (for the blame's critical path).
    last_parallel: bool,
    /// The first block after a stream starts promotes the callback's thread
    /// (`cantus_rt::promote_callback`, ADR 0031 R1), on the driver API the stream set.
    promote: Option<AudioHost>,
    /// FTZ/DAZ inside `process` (on; off only for the test that compares the two).
    flush_denormals: bool,
    /// The input stream's end and the recording rings (ADR 0025, `crate::recorder`).
    pub(crate) input: crate::recorder::InputPort,
    pub(crate) record_rings: Option<Box<crate::recorder::RecordRings>>,
    /// Input and recording state.
    live: Box<rec::Live>,
    /// The master's insert chain (ADR 0026, `graph/master.rs`).
    master: master::MasterChain,
    /// The recording mode's baked master (ADR 0092 §3). // r36:record
    pub(crate) master_bake: crate::record_mode::MasterBake, // r36:record
    /// Automation (ADR 0027, `processor_auto.rs`).
    auto: auto::AutoState,
    /// Where each block's time goes, and who overran it (`crate::profile`).
    prof: crate::profile::Profiler,
    sync: Option<Box<sync_run::SyncRun>>, // r33:sync
    // r36:external
    ext: Box<ext_midi::ExtMidi>,
}

impl Processor {
    /// A processor with [`crate::pdc::START_LINES`] compensation lines: what drives one
    /// without sending lines ahead of its snapshots (a test, the bench, a render's) needs.
    pub fn new(
        sample_rate: f64,
        rx: Consumer<EngineMessage>,
        tx: Producer<EngineEvent>,
        midi_rx: Consumer<MidiEvent>,
    ) -> Self {
        Self::with_lines(sample_rate, rx, tx, midi_rx, crate::pdc::START_LINES)
    }

    /// r40:pads — [`Self::new`] with `lines` compensation lines at start (ADR 0120 §7). The
    /// application's engine starts with none: its handle sends the lines a snapshot can
    /// need ahead of it (`pdc::lines_needed`, ADR 0107 §3), off the audio thread, and a
    /// longer delay still grows the pool as it always did.
    pub fn with_lines(
        sample_rate: f64,
        rx: Consumer<EngineMessage>,
        tx: Producer<EngineEvent>,
        midi_rx: Consumer<MidiEvent>,
        lines: usize,
    ) -> Self {
        let ready = (crate::parts::START_TRACKS, crate::parts::START_STRIPS); // ADR 0107
        Self::with_cells(
            sample_rate,
            rx,
            tx,
            midi_rx,
            (MAX_TRACKS, MAX_STRIPS),
            ready,
            lines,
        )
    }

    // r34:listen — a range render's checkpoint keeps the cells its song uses (ADR 0083).
    /// [`Self::new`] with only the first `tracks` track and `strips` strip cells
    /// (`Nodes::with_cells`): a checkpoint's processor, copied from, never played. The first
    /// `ready` of each are provisioned (ADR 0107).
    pub(crate) fn with_cells(
        sample_rate: f64,
        rx: Consumer<EngineMessage>,
        tx: Producer<EngineEvent>,
        midi_rx: Consumer<MidiEvent>,
        cells: (usize, usize),
        ready: (usize, usize),
        lines: usize,
    ) -> Self {
        let sr = sample_rate as f32;
        let pdc = Box::new(crate::pdc::Compensation::with_lines(lines)); // r40:pads
        let (reports, reports_in) = crate::report::mailbox();
        let workers = pool::Workers::from_env();
        let nodes = Arc::new(Nodes::with_cells(
            sample_rate,
            pool::SLOTS,
            pdc.lines.clone(),
            cells,
            ready,
        ));
        let mut p = Processor {
            sample_rate,
            rx,
            tx,
            midi_rx,
            snapshot: None,
            deferred: None,
            pending_garbage: Vec::with_capacity(PENDING_GARBAGE),
            incoming_effects: Vec::with_capacity(MAX_PENDING_EFFECTS),
            scratch_effects: Vec::with_capacity(crate::chain_room::START_CHAIN), // r47:inserts
            scratch_off: Vec::with_capacity(crate::chain_room::START_CHAIN),     // r47:inserts
            chain_cap: crate::chain_room::START_CHAIN,                           // r47:inserts
            chain_asked: 0,                                                      // r47:inserts
            incoming_instruments: Vec::with_capacity(MAX_TRACKS),
            parts: parts_rt::Spares::new(),
            ready,
            cells_wait: None,
            cells_asked: (0, 0),
            probed: None,
            transport: Transport::new(sample_rate),
            nodes,
            pool: None,
            track_ids: Box::new([None; MAX_TRACKS]),
            strip_ids: Box::new([None; MAX_STRIPS]),
            track_to_slot: Vec::with_capacity(MAX_TRACKS),
            strip_to_slot: Vec::with_capacity(MAX_STRIPS),
            strip_play_order: Vec::with_capacity(MAX_STRIPS),
            plan: Box::new(GraphPlan::new()),
            topo: cluster::TaskTopo::new(),
            map_dirty: true,
            clustered_at: 0,
            clustered_costs: false,
            track_cost: [0.0; MAX_TRACKS],
            strip_cost: [0.0; MAX_STRIPS],
            node_cost: Vec::with_capacity(crate::graph::MAX_NODES),
            block_work: 0,
            pool_wakes: 0,
            shuffle: None,
            split_voices: std::env::var("CANTUS_VOICE_SPLIT").map_or(true, |v| v.trim() != "0"),
            offline: false,
            external_tuning: crate::tuning::no_external(), // r42:tuning; fix-engine: never freed here
            master_bake: Default::default(),               // r36:record
            low_latency: None,
            ll_named: false,
            click: Click::new(sr),
            preview: crate::preview::Preview::new(sample_rate),
            metronome: false,
            next_beat_tick: 0.0,
            live_track: None,
            live_echo: [None; crate::messages::MAX_LIVE_ECHO],
            live_choice: [Default::default(); MAX_TRACKS], // r45:roll-views
            live_tech_now: None,                           // r45:roll-views
            mpe: Default::default(),                       // r33:mpe
            recording: false,
            lap_from: 0, // r50:notes
            stats: EngineStats {
                sample_rate,
                ..Default::default()
            },
            meters: Box::default(),
            reports,
            reports_in: Some(reports_in),
            modulation: None,
            was_playing: false,
            capture_target: CaptureTarget::Off,
            capture_slot: None,
            analysed: None,
            hear_key: None,             // r40:pads
            analysed_pedal: None,       // fx3:contract
            boards: Default::default(), // fx3:tabula
            scoped: [None; crate::fx::speculum::MAX_SCOPES],
            scoped_delay: [0; crate::fx::speculum::MAX_SCOPES],
            master_tap: Default::default(),               // r35:stage
            lates: vec![0; MAX_LATES].into_boxed_slice(), // r47:inserts
            late_n: 0,
            follow_lates: vec![0; MAX_LATES].into_boxed_slice(), // r47:inserts
            follow_n: 0,
            fx_busy: false,
            pdc,
            master_loud: Box::new(master_run::MasterLoud::new(sr)),
            edge_l: vec![0.0; PASS_FRAMES],
            edge_r: vec![0.0; PASS_FRAMES],
            strip_post: Box::new([0; MAX_STRIPS]),
            strip_arrive: Box::new([0; MAX_STRIPS]),
            strip_offset: Box::new([0; MAX_STRIPS]), // r46:input-well
            strip_direct: Box::new([None; MAX_STRIPS]), // r47:inserts
            any_direct: false,                       // r47:inserts
            out_channels: 2,                         // r47:inserts
            held_outs: Vec::new(),                   // r47:inserts
            held_used: false,                        // r47:inserts
            arrive_floor: None,
            master_arrive: 0,
            latency_sig: 0,
            click_line: None,
            capture_line: None,
            played: 0,
            listener_count: 0,
            listeners_prev: Vec::with_capacity(MAX_LISTENERS),
            listened: [false; MAX_TRACKS],
            any_follow: false, // r50:notes
            clock: 0,
            note_at: 0,
            block: 0,
            pass: 0,
            last_parallel: false,
            promote: None,
            flush_denormals: true,
            input: Default::default(),
            record_rings: None,
            live: Box::new(rec::Live::new()),
            master: master::MasterChain::new(),
            auto: auto::AutoState::new(),
            prof: crate::profile::Profiler::new(),
            sync: None, // r33:sync
            // r36:external
            ext: Box::default(),
        };
        p.prefault();
        p.set_workers(workers);
        p
    }

    /// Touch the callback's own buffers once, here on the thread that builds the
    /// processor, so the audio thread never takes their first page faults (ADR 0031 R11);
    /// the nodes' were touched when they were built.
    fn prefault(&mut self) {
        for v in [
            &mut self.edge_l,
            &mut self.edge_r,
            &mut self.master.buf_l,
            &mut self.master.buf_r,
            &mut self.master.dry_l,
            &mut self.master.dry_r,
        ] {
            exec::touch(v);
        }
        // The master meter's histograms (review 1: ADR 0031 R11).
        self.master_loud.prefault();
    }

    /// Ask the first block to promote the calling (callback) thread for the driver API
    /// `host` (ADR 0031 R1). For the device code that builds the output stream; never the
    /// offline renderer, the stems, the bench or the tests, which must not touch thread
    /// priority.
    pub fn promote_on_first_block(&mut self, host: AudioHost) {
        self.promote = Some(host);
    }

    /// Flush denormals inside `process` (on, always, in the application). Off exists for
    /// `tests/ftz.rs`, which renders the null corpus both ways and compares the bits.
    #[doc(hidden)]
    pub fn set_flush_denormals(&mut self, on: bool) {
        self.flush_denormals = on;
    }

    /// Switch the per-node profiler on or off (on by default; the offline renderer turns
    /// it off). Off, no node is blamed; the block histogram is kept either way.
    pub fn set_profiling(&mut self, on: bool) {
        self.prof.set_on(on);
    }

    /// An offline render (round 29, ADR 0064): a frozen render's reader waits for its
    /// blocks instead of playing silence where one is late. Never in real time.
    pub fn set_offline(&mut self, on: bool) {
        let changed = self.offline != on;
        self.offline = on;
        if changed {
            self.ext_offline_changed(); // r36:external — an offline render plays no gear
        }
    }

    /// Let the heavy instruments split their voices over the pool's threads (ADR 0038; on
    /// by default). The output is the same bits either way — a switch for measuring. A
    /// change re-clusters at the next block, so the serial hint matches it at once.
    pub fn set_voice_split(&mut self, on: bool) {
        if self.split_voices != on {
            self.split_voices = on;
            self.map_dirty = true;
        }
    }

    pub fn voice_split(&self) -> bool {
        self.split_voices
    }

    /// Whether the current clustering holds the plan to one thread (one long chain — the
    /// critical path above 80 % of the cost — with no instrument splitting its voices, ADR
    /// 0038 §6); `Mode::Auto` honours it. For tests and the bench.
    pub fn plan_held_serial(&self) -> bool {
        crate::sched::Topology::serial_hint(&self.topo)
    }

    /// Whether the current clustering found a track whose instrument had two voices or more
    /// since the clustering before (ADR 0038 §6), the one thing that may keep a single long
    /// chain parallel. Unlike [`Self::plan_held_serial`] it reads no measured time. For tests.
    pub fn plan_divisible(&self) -> bool {
        self.topo.divisible
    }

    /// Where the blocks' time went, node by node, since the totals were last reset — what
    /// the benchmark reports as hot spots.
    pub fn profiler(&self) -> &crate::profile::Profiler {
        &self.prof
    }

    pub fn profiler_mut(&mut self) -> &mut crate::profile::Profiler {
        &mut self.prof
    }

    /// The project's name for a profiler node, as the snapshot now stands.
    pub fn culprit(&self, node: crate::profile::Node) -> crate::profile::Culprit {
        use crate::profile::{Culprit, Node};
        match node {
            Node::Engine => None,
            Node::Track(s) => self
                .track_ids
                .get(s)
                .copied()
                .flatten()
                .map(Culprit::Instrument),
            Node::Strip(s) => self.strip_ids.get(s).copied().flatten().map(Culprit::Strip),
            Node::Insert(s, i) => {
                let strip = self.strip_ids.get(s).copied().flatten();
                let effect = self
                    .nodes
                    .strip(s)
                    .and_then(|st| st.effects.get(i).map(|e| e.id));
                strip.zip(effect).map(|(strip, effect)| Culprit::Insert {
                    strip,
                    effect,
                    index: i as u8,
                })
            }
            Node::MasterInsert(i) => self.master_effect(i).map(|effect| Culprit::MasterInsert {
                effect,
                index: i as u8,
            }),
        }
        .unwrap_or(Culprit::Engine)
    }

    /// The song position being **heard** now, in ticks: the engine's position less the
    /// output's latency (ADR 0022). Exactly the position the engine was at `latency`
    /// samples ago; after a start or a seek, the start point until its first sample has
    /// come out; across a loop wrap, counted back through the wraps played as a late
    /// insert's song position is (`Wraps::before_wrap`; review of fix5: it folded by the
    /// loop's length through passes never played, and on a first entry after a tempo
    /// change; review of fix6: through the wraps played, whatever the loop is now). Stopped,
    /// the engine's position.
    pub fn heard_position_f64(&self) -> f64 {
        let t = &self.transport;
        let latency = self.pdc.total as u64;
        if latency == 0 || !t.is_playing() {
            return t.position_f64();
        }
        let back = latency.min(self.played);
        if let Some(x) = t.position_back(back) {
            return x;
        }
        // The playhead wrapped (or was moved) within the last `back` samples: back through
        // the map (ADR 0060), the constant arithmetic where the tempo holds.
        let x = t.tick_before(t.position_f64(), back);
        match t.wraps_played().and_then(|w| w.locate(back)) {
            Some((r, end)) => t.tick_before(end * cantus_core::PPQ as f64, r),
            None => x,
        }
    }

    /// [`Self::heard_position_f64`] as whole ticks, rounded down like
    /// `Transport::position`.
    pub fn heard_position(&self) -> cantus_core::Ticks {
        cantus_core::Ticks(self.heard_position_f64().floor() as i64)
    }

    /// Copy every track's and strip's output into `tap` as it is mixed (`crate::stems`).
    /// For an offline render: the tap is allocated by the caller, off the audio thread.
    /// While a tap is attached the graph runs on the callback alone: its direct sum is
    /// taken in track order.
    pub fn attach_stem_tap(&mut self, tap: Box<crate::stems::StemTap>) {
        match self.nodes.tap.try_borrow_mut() {
            Some(mut t) => *t = Some(tap),
            None => self.nodes.conflict(),
        }
    }

    /// The stem tap, between blocks.
    pub fn stem_tap(&self) -> Option<StemTapRef<'_>> {
        let t = self.nodes.tap.try_borrow_mut()?;
        t.is_some().then_some(StemTapRef(t))
    }

    /// The slot a snapshot track plays in.
    pub fn track_slot(&self, index: usize) -> Option<usize> {
        self.track_to_slot.get(index).copied()
    }

    /// The slot a snapshot strip plays in.
    pub fn strip_slot(&self, index: usize) -> Option<usize> {
        self.strip_to_slot.get(index).copied()
    }

    /// How many samples a snapshot track's source lags the timeline: its instrument's
    /// latency (ADR 0028; none while it plays a frozen render).
    pub fn track_latency(&self, index: usize) -> usize {
        self.track_slot(index)
            .and_then(|s| self.nodes.track(s).map(|t| t.latency()))
            .unwrap_or(0)
    }

    /// How late an insert's audio is against the transport (`EffectUnit::late`: what a
    /// tempo-synced unit and a watched Speculum are dated by), if it is on a strip.
    pub fn effect_late(&self, id: EffectId) -> Option<usize> {
        (0..MAX_STRIPS).find_map(|slot| {
            let st = self.nodes.strip(slot)?;
            st.effects.iter().find(|e| e.id == id).map(|e| e.late)
        })
    }

    /// How many samples a snapshot strip's fader output lags the timeline.
    pub fn strip_latency(&self, index: usize) -> usize {
        self.strip_slot(index)
            .map(|s| self.strip_post[s])
            .unwrap_or(0)
    }

    /// How many samples what enters a snapshot strip's chain lags the timeline: the
    /// compensation it waits for (ADR 0018's `A`).
    pub fn strip_arrival(&self, index: usize) -> usize {
        self.strip_slot(index)
            .map(|s| self.strip_arrive[s])
            .unwrap_or(0)
    }

    /// How late what reaches the master is, before its chain (the stems' Direct sum is
    /// trimmed by it).
    pub fn master_arrival(&self) -> usize {
        self.master_arrive
    }

    /// An offline render's floor under snapshot strip `index`'s arrival (`None`: none),
    /// planned with the next snapshot: what enters its chain waits at least `frames`
    /// (a bounce through a strip's inserts whose other inputs it left out, review 3).
    pub fn set_arrive_floor(&mut self, floor: Option<(usize, usize)>) {
        self.arrive_floor = floor;
    }

    /// Give the processor the producer end of the analyser's ring (see
    /// [`ANALYSER_SAMPLES`]).
    pub fn attach_analyser(&mut self, producer: Producer<f32>) {
        match self.nodes.analysis.try_borrow_mut() {
            Some(mut a) => a.ring = Some(producer),
            None => self.nodes.conflict(),
        }
    }

    /// Give the processor the producer ends of the scope rings, one per watchable Speculum
    /// (ADR 0056; `EngineHandle::watch_scope`). Extra producers are ignored.
    pub fn attach_scopes(&mut self, producers: Vec<Producer<crate::fx::speculum::ScopeChunk>>) {
        for (cell, p) in self.nodes.scopes.iter().zip(producers) {
            match cell.try_borrow_mut() {
                Some(mut t) => t.ring = Some(p),
                None => self.nodes.conflict(),
            }
        }
    }

    /// The input stream's ring (interleaved, `channels` per frame): what the processor
    /// monitors and records from (ADR 0025). Contract: stored; the engine builder reads it.
    pub fn attach_input(&mut self, consumer: rtrb::Consumer<f32>, channels: usize) {
        self.input = crate::recorder::InputPort {
            ring: Some(consumer),
            channels,
            clock: None,
        };
    }

    /// The live input stream's clock, so the processor can tell how long the frames it
    /// pops have waited (`EngineStats::input_queue`, ADR 0025 §7). Set after
    /// [`Self::attach_input`].
    pub fn attach_input_clock(&mut self, clock: Arc<crate::devices::InputClock>) {
        self.input.clock = Some(clock);
    }

    /// Give the processor the producer end of the mix recorder's ring (see
    /// [`CAPTURE_SAMPLES`]). Built on the UI side before the processor moves to the audio
    /// thread, so nothing is allocated there.
    pub fn attach_capture(&mut self, producer: Producer<f32>) {
        match self.nodes.capture.try_borrow_mut() {
            Some(mut c) => c.ring = Some(producer),
            None => self.nodes.conflict(),
        }
    }

    fn resolve_capture(&mut self) {
        self.capture_slot = match self.capture_target {
            CaptureTarget::Strip(id) => self.strip_slot_for(id),
            _ => None,
        };
    }

    /// A processor with no hardware MIDI queue (tests, offline render).
    pub fn without_midi(
        sample_rate: f64,
        rx: Consumer<EngineMessage>,
        tx: Producer<EngineEvent>,
    ) -> Self {
        Self::without_midi_lines(sample_rate, rx, tx, crate::pdc::START_LINES)
    }

    /// r40:pads — [`Self::without_midi`] with `lines` compensation lines at start (ADR 0120
    /// §7): `0` for a handle that sends them ahead of its snapshots.
    pub fn without_midi_lines(
        sample_rate: f64,
        rx: Consumer<EngineMessage>,
        tx: Producer<EngineEvent>,
        lines: usize,
    ) -> Self {
        let (_p, c) = RingBuffer::<MidiEvent>::new(1);
        // The producer is dropped: the consumer simply stays empty forever.
        Self::with_lines(sample_rate, rx, tx, c, lines)
    }

    pub fn transport(&self) -> &Transport {
        &self.transport
    }

    pub fn stats(&self) -> &EngineStats {
        &self.stats
    }

    /// r41:ids — what every chain runs, in its order: `(its strip — the master's as
    /// `StripId::MASTER` —, the insert's id, its unit's kind)`. Allocates: read between
    /// blocks, by the tests.
    #[doc(hidden)]
    pub fn held_effects(&self) -> Vec<(StripId, cantus_core::EffectId, cantus_core::EffectKind)> {
        let mut out = Vec::new();
        for (i, id) in self.strip_ids.iter().enumerate() {
            let Some(id) = *id else {
                continue;
            };
            if let Some(s) = self.nodes.strip(i) {
                out.extend(s.effects.iter().map(|e| (id, e.id, e.kind)));
            }
        }
        out.extend(
            self.master
                .effects
                .iter()
                .map(|e| (StripId::MASTER, e.id, e.kind)),
        );
        out
    }

    /// Why each insert that is not at rest is not (ADR 0031 §5.1): `(strip, insert's place,
    /// the unit's first failing condition)`, the master's as `StripId::MASTER`. Read between
    /// blocks — the tests and a profiler that shows what keeps a desk running.
    #[doc(hidden)]
    pub fn rest_blockers(&self) -> Vec<(StripId, usize, &'static str)> {
        let mut v = Vec::new();
        for slot in 0..self.nodes.strips.len() {
            if let Some(st) = self.nodes.strip(slot) {
                if let Some(id) = st.id {
                    for (i, e) in st.effects.iter().enumerate() {
                        if let Some(b) = e.rest_blocker() {
                            v.push((id, i, b));
                        }
                    }
                }
            }
        }
        for (i, e) in self.master.effects.iter().enumerate() {
            if let Some(b) = e.rest_blocker() {
                v.push((StripId::MASTER, i, b));
            }
        }
        v
    }

    /// For the twin tests (round 38): `true` keeps every strip with inserts and the master
    /// chain running over silence, as before they could rest — the reference a resting
    /// engine must match to the bit. Never set by the application.
    #[doc(hidden)]
    pub fn set_never_rest(&self, on: bool) {
        self.nodes
            .never_rest
            .store(on, std::sync::atomic::Ordering::Relaxed);
    }

    fn slot_for(&self, track: TrackId) -> Option<usize> {
        self.track_ids.iter().position(|s| *s == Some(track))
    }

    fn strip_slot_for(&self, strip: StripId) -> Option<usize> {
        self.strip_ids.iter().position(|s| *s == Some(strip))
    }
}

/// The stem tap, borrowed between blocks (`Processor::stem_tap`).
pub struct StemTapRef<'a>(cantus_rt::cell::NodeMut<'a, Option<Box<crate::stems::StemTap>>>);

impl std::ops::Deref for StemTapRef<'_> {
    type Target = crate::stems::StemTap;
    fn deref(&self) -> &crate::stems::StemTap {
        match self.0.as_deref() {
            Some(t) => t,
            // `Processor::stem_tap` hands out a `StemTapRef` only over a tap.
            None => unreachable!("a StemTapRef holds a tap"),
        }
    }
}

impl Processor {
    /// Render one block of interleaved output with `channels` channels.
    /// Called from the audio callback (or the offline renderer).
    pub fn process(&mut self, output: &mut [f32], channels: usize) {
        // Denormals flushed to zero for the whole block, the caller's mode restored when it
        // ends (ADR 0031 §5.2): the callback, the offline render, the stems, the bench and
        // every test then run in the same floating-point mode. The pool's workers hold
        // their own guard for their whole life.
        let _ftz = self.flush_denormals.then(rt_shim::DenormalGuard::new);
        let started = Instant::now();
        self.prof.begin(started);
        let channels = channels.max(1);
        self.note_out_channels(channels); // r47:inserts
        let frames = (output.len() / channels).min(MAX_BLOCK_FRAMES);
        // The first block after a stream start raises the callback's own thread (R1): one
        // system call per stream start, counted as the amended ADR 0005 rule 3 asks.
        if let Some(host) = self.promote.take() {
            let period = std::time::Duration::from_secs_f64(frames as f64 / self.sample_rate);
            if rt_shim::promote_callback(host, period) {
                self.stats.wakes += 1;
            }
        }
        // The pool learns the device period (its workers start on the first one).
        if frames > 0 {
            if let Some(pool) = self.pool.as_mut() {
                pool.set_period(std::time::Duration::from_secs_f64(
                    frames as f64 / self.sample_rate,
                ));
            }
        }
        output.iter_mut().for_each(|s| *s = 0.0);
        // Notes sent before the first segment (live notes, a stop, a seek) are this
        // block's first sample.
        self.note_at = self.clock;

        self.drain_messages();
        self.refresh_external_tuning(); // r42:tuning
        self.sync_block(frames); // r33:sync
        self.propose_scene_tempos(frames); // r33:session
        self.drain_midi();
        self.retry_garbage();
        self.read_input(frames);
        self.ping_input(frames); // r36:external
        self.record_block_start();

        if self.was_playing && !self.transport.is_playing() {
            self.release_all();
        }
        self.was_playing = self.transport.is_playing();

        self.block += 1;
        self.render(output, channels, frames);
        self.ping_output(output, channels, frames); // r36:external
        if let Some(done) = self.preview.mix(output, channels, frames) {
            self.give_back_preview(done);
        }
        self.after_block(started, frames);

        // Report. If the UI is not draining, dropping these is harmless.
        let _ = self.tx.push(EngineEvent::Position {
            tick: self.transport.position(),
            heard: self.heard_position(),
            playing: self.transport.is_playing(),
        });
        // The meters, the stats and the modulators' values in their own mailbox (ADR
        // 0107). The meters' true peak starts again only once a report got through: a
        // block folded into the next one loses no over.
        let modulation = self.modulation.take();
        if self.reports.post(&self.meters, &self.stats, modulation) {
            self.master_loud.sent();
        }
    }

    /// The reading end of the block's reports (ADR 0107), for whoever shows them — the
    /// backend takes it when it builds the processor. `None` once taken.
    pub fn take_reports(&mut self) -> Option<crate::report::Reports> {
        self.reports_in.take()
    }

    /// The last block's meters, as its report carried them (a test's look).
    pub fn meters(&self) -> &Meters {
        &self.meters
    }

    /// Handle every pending message now, outside a block — for an offline render, which
    /// must have its delay lines before the first sample it keeps.
    /// The passes run so far (every pass is a whole graph run): the measurements' and the
    /// tests' count of what cutting passes costs.
    pub fn passes_run(&self) -> u64 {
        self.pass
    }

    pub fn settle(&mut self) {
        loop {
            // Outside a block a snapshot waits for no grid (review finding 11).
            if let Some((snap, plan)) = self.deferred.take() {
                self.install_snapshot(snap, plan);
            }
            if self.rx.is_empty() {
                break;
            }
            self.drain_messages();
        }
    }
}

/// Where the song is at `transport`'s sample, for the units that follow it.
pub(crate) fn song_position_of(
    transport: &Transport,
    snapshot: &Option<Arc<Snapshot>>,
    sample_rate: f64,
) -> crate::fx::SongPosition {
    let ppq = cantus_core::PPQ as f64;
    let loop_beats = transport
        .loop_region()
        .map(|l| (l.start.0 as f64 / ppq, l.end.0 as f64 / ppq));
    let map = transport.map();
    if !transport.following() && !(map.is_constant() && map.is_one_metre()) {
        // r33:sync
        // Through the tempo map (ADR 0060): the step's tempo, real seconds, the bar of the
        // metre in force.
        let tick = transport.position_f64();
        return crate::fx::SongPosition {
            loop_beats,
            loop_seconds: transport.loop_region().map(|l| {
                (
                    map.seconds_at(l.start.0 as f64),
                    map.seconds_at(l.end.0 as f64),
                )
            }),
            wrap: transport.wraps_played(),
            ..crate::fx::position_at_step(
                map,
                tick,
                transport.step_tick(),
                transport.is_playing(),
                sample_rate,
            )
        };
    }
    // One tempo and one metre: the arithmetic every project before round 29 played by.
    let tempo = transport.bpm();
    let beats = transport.position_f64() / ppq;
    let (num, den) = snapshot
        .as_ref()
        .map(|s| (s.time_signature.numerator, s.time_signature.denominator))
        .unwrap_or((4, 4));
    let bar = f64::from(num.max(1)) * 4.0 / f64::from(den.max(1));
    crate::fx::SongPosition {
        playing: transport.is_playing(),
        tempo_bpm: tempo,
        tempo_inc: 0.0,
        tempo_now: tempo,
        beats,
        samples: (beats * 60.0 / tempo.max(1e-9) * sample_rate).round() as i64,
        // A host's sample clock (VST3's `projectTimeSamples`) is the one it was before
        // round 29 (review 1), and CLAP's seconds round 28's expression (review 2).
        project_samples: (beats * 60.0 / tempo.max(1e-9) * sample_rate).round() as i64,
        seconds: beats * (60.0 / tempo),
        bar_start_beats: (beats / bar).floor() * bar,
        bar_number: (beats / bar).floor() as i32,
        time_sig_num: u16::from(num),
        time_sig_den: u16::from(den),
        loop_seconds: loop_beats.map(|(a, b)| (a * (60.0 / tempo), b * (60.0 / tempo))),
        loop_beats,
        wrap: transport.wraps_played(),
    }
}

/// The id a native instrument sees for a note. Live input carries one tag for every key,
/// so it is made unique per key here: a unit may rely on an id naming one sounding note.
pub(crate) fn native_id(pitch: u8, tag: u64) -> u64 {
    if tag == LIVE_TAG {
        LIVE_TAG - 1 - pitch as u64
    } else {
        tag
    }
}

/// A MIDI controller or pitch bend as the instrument contract names it, scaled.
fn controller_of(ev: &MidiEvent) -> Option<(Controller, f32)> {
    match ev.status & 0xF0 {
        0xE0 => {
            let raw = ((ev.data2 as i32) << 7 | ev.data1 as i32) - 8192;
            Some((Controller::PitchBend, raw as f32 / 8192.0 * 2.0))
        }
        // Channel pressure (round 29): one data byte.
        0xD0 => Some((Controller::Pressure, f32::from(ev.data1) / 127.0)),
        0xB0 => {
            let v = ev.data2 as f32 / 127.0;
            Some(match ev.data1 {
                1 => (Controller::ModWheel, v),
                11 => (Controller::Expression, v),
                64 => (Controller::Sustain, v),
                n => (Controller::Cc(n), v),
            })
        }
        _ => None,
    }
}

/// r42 arcus-classical (ADR 0166) — how many of a track's events after a note-on the look-ahead
/// reads for its note-off and the next note (a bound: a note whose end lies further on, under
/// a long run of others, is handed no length, as a live note is).
pub const LOOK_AHEAD: usize = 256;

/// r42 arcus-classical — the look-ahead of the note-on `events[at]` (`InstrumentUnit::
/// note_len`): its length in frames and the frames from its end to the track's next note-on
/// (a later tick than its own: a chord's notes are not its next). Read from the snapshot's
/// sorted events by the transport's tempo map, so the same at every block size, offline and in
/// real time; no allocation, a bounded scan. `None` when its note-off is not within
/// [`LOOK_AHEAD`] events.
pub(crate) fn look_ahead(
    events: &[NoteEvent],
    at: usize,
    transport: &Transport,
) -> Option<(u32, Option<i32>)> {
    let on = events.get(at)?;
    if !on.is_on() {
        return None;
    }
    let s_on = transport.samples_until(on.tick.0 as f64);
    let mut off = None;
    let mut next = None;
    for ev in events.iter().skip(at + 1).take(LOOK_AHEAD) {
        if ev.is_on() {
            // r48:motor — a note its chance leaves out of this pass is not the next.
            let plays = || ev.step.is_none_or(|s| s.plays(transport.pass()));
            if next.is_none() && ev.tick > on.tick && plays() {
                next = Some(transport.samples_until(ev.tick.0 as f64));
            }
        } else if off.is_none() && ev.note == on.note && ev.pitch == on.pitch {
            off = Some(transport.samples_until(ev.tick.0 as f64));
        }
        if off.is_some() && next.is_some() {
            break;
        }
    }
    let off = off?;
    let len = off.saturating_sub(s_on).min(u32::MAX as u64) as u32;
    let next = next.map(|n| (n as i64 - off as i64).clamp(i32::MIN as i64, i32::MAX as i64) as i32);
    Some((len, next))
}

#[inline]
pub(crate) fn fire(slot: &mut TrackSlot, ev: &NoteEvent, ahead: Option<(u32, Option<i32>)>) {
    if slot.outboard {
        return; // r36:external (ADR 0094): the synth is not in the computer
    }
    if ev.is_on() && slot.instrument == SlotInstrument::Pulsus {
        // A kit seeds what a hit chooses from where the note is (Pulsus II).
        let hit = cantus_dsp::pulsus::Hit {
            id: ev.note.0,
            tick: ev.tick.0,
            ordinal: ev.ordinal,
            sequenced: true,
            pan: ev.step.map_or(0, |s| s.pan),   // r48:motor
            fine: ev.step.map_or(0, |s| s.fine), // r48:motor
        };
        slot.drums.trigger(ev.pitch, ev.velocity, hit);
    } else if ev.is_on() {
        slot.send_tech_map(ev.tech.as_ref()); // r45:roll (ADR 0170)
        if let Some(t) = ev.tech {
            slot.note_tech(ev.pitch, ev.note.0, t); // r45:roll (ADR 0170; r42:strings-rec)
        }
        if let Some((len, next)) = ahead {
            slot.note_len(ev.pitch, ev.note.0, len, next); // r42 arcus-classical (ADR 0166)
        }
        slot.note_on_step(ev.pitch, ev.velocity, ev.note.0, ev.ordinal, ev.step);
    // r48:motor
    } else {
        slot.note_off(ev.pitch, ev.note.0, ev.release);
    }
}

/// Point the slot at the instrument the snapshot says the track hosts, and hand it its
/// parameters.
///
/// Switching instruments resets **both** engines rather than only the one being left:
/// what is on the way out has to stop, and what is on the way in must not start from
/// whatever state it was in when the track last used it.
fn apply_instrument(
    slot: &mut TrackSlot,
    spec: &InstrumentSpec,
    samples: &[Option<Arc<cantus_core::SampleData>>],
    assets: &crate::inst::Assets,
    tuning: &cantus_core::snapshot::TrackTuningSnap, // r42:tuning
    heard: Option<&cantus_core::tuning::TuningTable>, // r42 fix-engine — MTS-ESP's table
) {
    let wanted = match spec {
        InstrumentSpec::Firmus(_) => SlotInstrument::Firmus,
        InstrumentSpec::Pulsus(_) => SlotInstrument::Pulsus,
        InstrumentSpec::Native(_) | InstrumentSpec::External(_) => SlotInstrument::Native,
    };
    if slot.instrument != wanted {
        slot.reset();
        slot.instrument = wanted;
    }
    match spec {
        InstrumentSpec::Native(n) => {
            if let Some(u) = slot.native.as_mut() {
                // r42 fix-engine (review correctness 10): Exemplar sizes its streamed zones'
                // mip levels in `configure`, so it knows the tuning's reach first.
                if n.kind == cantus_core::InstrumentKind::Sampler {
                    u.unit.set_tuning(&tuning.table);
                }
                u.unit.configure(n, assets);
            }
        }
        // A hosted plug-in (ADR 0028): its values, diffed against what it holds.
        InstrumentSpec::External(p) => {
            if let Some(u) = slot.native.as_mut() {
                u.unit.configure_hosted(p);
            }
        }
        InstrumentSpec::Firmus(p) => slot.synth.set_settings(&to_settings(p)),
        // Written into the kit's fixed tables in place: this runs on the audio thread,
        // once per snapshot, and must not allocate (ADR 0005). The snapshot carries the
        // decoded audio (`SampleCache::attach`).
        // A slot whose kit has not been given yet is configured when it is (ADR 0107).
        InstrumentSpec::Pulsus(k) => {
            if let Some(d) = slot.drums.get() {
                crate::pulsus_kit::configure(d, k, samples);
            }
        }
    }
    // r42:tuning — the track's tuning after every configure (ADR 0155): a unit swapped in
    // since, or configured afresh, plays in it at once.
    // An unpitched instrument (Pulsus, Tympanum, the dancer) plays every key as it is: no
    // keyboard map silences a drum.
    let unpitched = match spec {
        InstrumentSpec::Pulsus(_) => true,
        InstrumentSpec::Native(n) => matches!(
            n.kind,
            cantus_core::InstrumentKind::AcousticDrums | cantus_core::InstrumentKind::Dancer
        ),
        _ => false,
    };
    // r42 fix-engine — a hosted instrument that reads MTS-ESP itself hears only the rest
    // of the table (ADR 0156).
    slot.tuning_by_mts = matches!(
        spec,
        InstrumentSpec::External(p) if p.tuning_by == cantus_core::external::TuningBy::MtsEsp
    );
    slot.tuning_heard = heard.copied().filter(|_| slot.tuning_by_mts);
    slot.tuning_live = false;
    slot.tuning_per_zone = matches!(
        spec,
        InstrumentSpec::Native(n) if n.kind == cantus_core::InstrumentKind::Sampler
    );
    if unpitched {
        slot.tuning_external = false;
        slot.set_tuning(&cantus_core::tuning::TuningTable::EQUAL);
    } else {
        slot.tuning_external = tuning.external;
        slot.set_tuning(&tuning.table);
    }
}

fn to_settings(p: &cantus_core::FirmusParams) -> FirmusSettings {
    FirmusSettings {
        osc1_wave: wave(p.osc1_wave),
        osc2_wave: wave(p.osc2_wave),
        osc2_semitones: p.osc2_semitones,
        osc2_detune_cents: p.osc2_detune_cents,
        osc_mix: p.osc_mix,
        cutoff_hz: p.cutoff_hz,
        resonance: p.resonance,
        filter_env_octaves: p.filter_env_octaves,
        key_track: p.key_track,
        amp_attack_s: p.amp_attack_s,
        amp_decay_s: p.amp_decay_s,
        amp_sustain: p.amp_sustain,
        amp_release_s: p.amp_release_s,
        filter_attack_s: p.filter_attack_s,
        filter_decay_s: p.filter_decay_s,
        filter_sustain: p.filter_sustain,
        filter_release_s: p.filter_release_s,
        gain_db: p.gain_db,
    }
}

fn wave(w: cantus_core::Waveform) -> Wave {
    match w {
        cantus_core::Waveform::Sine => Wave::Sine,
        cantus_core::Waveform::Triangle => Wave::Triangle,
        cantus_core::Waveform::Saw => Wave::Saw,
        cantus_core::Waveform::Square => Wave::Square,
    }
}

#[cfg(test)]
mod stack_size {
    use super::*;

    /// Round 39's start-up crash (`thread 'main' has overflowed its stack`, Windows' 1 MB
    /// main thread): the processor — 63.6 KB inline then — is built on the thread that opens
    /// the device and moved by value through `EngineHandle::start` and cpal's generic stream
    /// builders, a frame of one or more copies each (1 MB of frames in the release build).
    /// Its large parts live on the heap now, and the output driver holds it boxed; these
    /// bounds keep a large value from sliding back in.
    #[test]
    fn the_processor_and_its_driver_are_small_to_move() {
        let processor = std::mem::size_of::<Processor>();
        let driver = std::mem::size_of::<crate::devices::OutputDriver>();
        eprintln!("Processor {processor} B, OutputDriver {driver} B");
        assert!(processor <= 16 << 10, "Processor is {processor} B inline");
        assert!(driver <= 1 << 10, "OutputDriver is {driver} B inline");
    }
}
