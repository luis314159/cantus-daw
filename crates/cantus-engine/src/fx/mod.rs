//! The plug-in contract on the engine side: one [`FxUnit`] per plug-in, in a module of its
//! own, so a plug-in is owned by its files and the processor never learns its name.
//!
//! `EffectUnit` (`crate::effects`) holds a `Box<dyn FxUnit>` for every kind made here. The
//! box is built on the UI thread and handed to the audio thread, which only calls these
//! methods; none of them may allocate, lock or block (ADR 0005).

use cantus_core::{EffectKind, EffectSpec};

pub mod anulus;
pub mod aula; // r39:conv
pub mod aula_load; // r39:conv
pub mod aula_store; // r39:conv
pub mod concentus;
pub mod deesser;
pub mod discrimen;
pub mod flexus;
pub mod fluctus;
pub mod gate;
pub mod impetus;
pub mod limiter;
pub mod maximizer;
pub mod modfx;
pub mod multiband;
pub mod phasis;
pub mod saturator;
pub mod space;
pub mod speculum;
pub mod stereo;
pub mod tonsor;
pub mod tonus;
pub mod translatio;
pub mod tremor;
pub mod vibrans;

// fx3:contract — the side round's wave 3 (ADRs 0131–0134).
pub mod arca; // fx3:contract
pub mod rota; // fx3:contract
pub mod saltus; // fx3:contract
pub mod tabula; // fx3:contract

// fxa:contract — the side round's wave A (ADRs 0136–0138).
pub mod caelum; // fxa:contract
pub mod fractus; // fxa:contract
pub mod loquax; // fxa:contract

// fxb:contract — the side round's wave B (ADRs 0139–0141).
pub mod cedo; // fxb:contract
pub mod lenis; // fxb:contract
pub mod vinculum; // fxb:contract

// fxc:contract — the side round's wave C (ADRs 0142–0143).
pub mod comparatio; // fxc:contract
pub mod comparatio_store; // fxc:comparatio
pub mod purus; // fxc:contract

// r41:contract — round 41 (ADRs 0151, 0152).
pub mod fragor_pedal; // r41:contract
pub mod nitor; // r41:contract

// r47:recorder — the recorder on the strip (ADR 0182).
pub mod strip_rec; // r47:recorder
pub mod strip_rec_ring; // r47:recorder
pub mod strip_rec_take; // r47:recorder

use crate::effects::EffectUnit;
use cantus_core::fx::tabula::PedalId;

// fx:contract — the fx side round's five units (ADRs 0127–0130).
pub mod cribrum; // fx:contract
pub mod fragor; // fx:contract
pub mod lapsus; // fx:contract
pub mod libra; // fx:contract
pub mod vetus; // fx:contract

/// Numbers a plug-in reports to its editor each block: meters, gain reduction per band,
/// loudness — whatever its display needs. Their meaning is the plug-in's own; they travel
/// in `Meters::fx` for the effect whose editor is open.
pub const TELEMETRY_LEN: usize = 64;
pub type Telemetry = [f32; TELEMETRY_LEN];

/// A note an effect hears from the track its slot listens to
/// (`cantus_core::EffectSlot::midi_from`, ADR 0022).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum FxNote {
    On {
        pitch: u8,
        velocity: u8,
    },
    Off {
        pitch: u8,
    },
    /// Every note stops: the transport stopped, sought or wrapped a loop.
    AllOff,
}

pub trait FxUnit: Send + std::fmt::Debug {
    /// A copy of this unit with all its state, to resume a render from (a range render's
    /// checkpoint, round 34, ADR 0083). `None`: its state cannot be copied (a hosted
    /// plug-in) and the range render pre-rolls instead.
    fn fork(&self) -> Option<Box<dyn FxUnit>> {
        None
    } // r34:listen
    /// New parameter values. Called on the audio thread with each snapshot: read the spec,
    /// set the DSP, never allocate. Changes should glide where a jump would click.
    fn configure(&mut self, spec: &EffectSpec);
    /// r41:contract (ADR 0153) — the song's key, handed with each snapshot right after
    /// [`Self::configure`] (and to every pedal of a board): what a unit that follows the
    /// song reads (Nitor's low end). `None`: the song has none. Called on the audio thread:
    /// keep it, never allocate. Default: nothing listens, nothing changes.
    fn set_song_key(&mut self, key: Option<cantus_core::scale::Key>) {
        let _ = key;
    }
    /// r42:tuning (ADR 0155) — the tuning of the strip's track (or the project's, on a bus
    /// or the master), handed with the song's key: where a pitched effect's notes sit
    /// (Tonus's targets, Saltus's harmony, Nitor's tonic, Loquax's carrier). Audio thread:
    /// keep it, never allocate. Default: nothing is pitched, nothing changes.
    fn set_tuning(&mut self, table: &cantus_core::tuning::TuningTable) {
        let _ = table;
    }
    /// Process a stereo block in place; `key` is the sidechain when one is routed.
    fn process(&mut self, left: &mut [f32], right: &mut [f32], key: Option<(&[f32], &[f32])>);
    fn reset(&mut self);
    /// fx/final — the playhead jumped (a start, a seek, a loop's wrap): every value the last
    /// [`Self::configure`] set is taken at once, with no glide from where it was, so a render
    /// that starts mid-song is the whole render from there (and offline is real time). What
    /// the unit holds of the sound (tails, lines, envelopes) is kept. No allocation.
    /// Default: nothing glides.
    fn snap(&mut self) {}
    /// True when the unit is **at rest** (ADR 0031 §5.1). Exactly:
    ///
    /// 1. silent input (silent key, no note) gives exact zeros out and leaves it at rest;
    /// 2. **suspension is exact**: skipping those calls — telling the unit with
    ///    [`skip`](Self::skip) — changes no sample of what follows, whatever input and
    ///    whatever parameter changes come next;
    /// 3. **it is as good as new**: it renders exactly what a freshly reset unit with the same
    ///    configuration renders (that unit [`skip`](Self::skip)ped as far as this one has run,
    ///    so their counters agree) for any input, as long as the parameters stay as they
    ///    are. A unit whose memory outlives silence (a loudness match that holds its level)
    ///    may differ from a new one only after a parameter moves.
    ///
    /// **Exact, never a guess**: a unit that cannot prove it — a free-running LFO, a
    /// smoother still gliding, noise that advances on silence — says `false`. Cheap: the
    /// engine may ask once per block, so a unit keeps counters rather than scanning long
    /// lines. Default `false`: nothing is ever skipped until a unit opts in. Checked for
    /// every native kind by the twin tests (`tests/fx_contract.rs`).
    fn at_rest(&self) -> bool {
        false
    }
    /// Why the unit is not at rest, when it can say: the first condition that fails, by
    /// name — for the tests and a profiler that shows why a node keeps running. `None`
    /// exactly when [`Self::at_rest`] is true.
    fn rest_blocker(&self) -> Option<&'static str> {
        (!self.at_rest()).then_some("not at rest")
    }
    /// The engine did not call `process` for `frames` samples of silence (silent key, no
    /// note) because the unit was [at rest](Self::at_rest): advance whatever counts samples
    /// — a ring's write position, the grid a unit updates its coefficients on, a meter's
    /// columns — exactly as processing silence would have. Cheap (no audio is rendered), no
    /// allocation. Called only while at rest (a new unit is, when its kind can rest); it
    /// stays at rest. Default: nothing counts.
    fn skip(&mut self, frames: usize) {
        let _ = frames;
    }
    /// A unit that hears a track's notes (ADR 0022) keeps its strip running, so it can take
    /// each note on its sample (round 38). One whose [`Self::at_rest`] already counts what it
    /// heard — at rest, a note wakes it from its own sample and nothing held keeps it
    /// sounding — may answer `true`: its strip then rests on a pass that brings it no note
    /// (r51 polish, ADR 0196 §4). Default `false`.
    fn rests_between_notes(&self) -> bool {
        false
    }
    /// Samples of delay the unit adds, for delay compensation.
    fn latency(&self) -> usize {
        0
    }
    /// What the editor draws, refreshed each block.
    fn telemetry(&self) -> Telemetry {
        [0.0; TELEMETRY_LEN]
    }
    /// The gain reduction a dynamics unit applies now, dB (positive): what the master's
    /// reduction meter (`Meters::master_gr`, ADR 0026) shows. Default: none.
    fn gain_reduction_db(&self) -> Option<f32> {
        None
    }

    // ---- For units the engine did not build: hosted plug-ins (ADR 0019). Every one has
    // ---- a default, so a native unit ignores them.

    /// Where the song is, before each `process`: for a unit that follows tempo.
    fn set_position(&mut self, position: &SongPosition) {
        let _ = position;
    }
    /// Whether the unit reads the song position ([`Self::set_position`]): only such a
    /// unit is told it, and only its lateness cuts the passes at its own tempo steps
    /// (review 2, finding 10 — a unit that ignores the song costs nothing there). Every
    /// unit that overrides `set_position` says `true`.
    fn follows_song(&self) -> bool {
        false
    }
    /// What the unit's own editor did in the last `process` calls (a hosted plug-in's
    /// window moving a parameter), oldest first. The processor forwards each as
    /// `EngineEvent::FxParam` and then calls [`Self::clear_param_events`].
    fn param_events(&self) -> &[FxParamEvent] {
        &[]
    }
    fn clear_param_events(&mut self) {}
    /// Called on the audio thread just before the unit is handed back to be dropped:
    /// `process` is not called again. A hosted plug-in stops processing here.
    fn stop(&mut self) {}

    /// A note from the slot's MIDI source, `offset` samples into the next `process` call
    /// (always inside it): sample-accurate whatever the block size, already delayed by
    /// the host to line up with the audio arriving at this slot. Called on the audio
    /// thread before that `process`; must not allocate. Default: ignored.
    fn note(&mut self, offset: usize, note: FxNote) {
        let _ = (offset, note);
    }

    /// A hosted plug-in's parameter `id` driven by automation or modulators (ADR 0057),
    /// `offset` samples into the next `process` call (always inside it), in time order.
    /// Called on the audio thread before that `process`; must not allocate. A native unit
    /// is configured through its parameter set instead. Default: ignored.
    fn automate(&mut self, offset: usize, id: u32, value: HostedValue) {
        let _ = (offset, id, value);
    }

    /// The engine's automation was planned again (a new snapshot): from the next control
    /// point on, a parameter this unit is not sent [`Self::automate`] for is the project's
    /// own again. Default: ignored.
    fn automation_replanned(&mut self) {}

    /// Changes for the plug-in that found no room on the way (its event lists full) since
    /// the last time this was asked: the engine counts them in
    /// `EngineStats::dropped_events`. Default: none.
    fn take_dropped(&mut self) -> u64 {
        0
    }

    // r39:conv — memory built off the audio thread for a unit behind the contract (ADR
    // 0022's path, which only the EQ used before): Aula's kernels (ADR 0112).

    /// Memory the unit's settings need and it has not got. Allocation-free. Default: none.
    fn memory_need(&self) -> Option<crate::effects::MemoryNeed> {
        None
    }

    /// Memory built for the unit; what comes back (what it replaced, or what it could not
    /// use) is freed off the audio thread. No allocation. Default: handed back unused.
    fn supply(
        &mut self,
        memory: crate::effects::EffectMemory,
    ) -> Option<crate::effects::EffectMemory> {
        Some(memory)
    }

    // fx3:contract — Tabula, the pedalboard (ADR 0131): a unit that holds units. Every one
    // has a default, so every other unit ignores them.

    /// A pedal built off the audio thread for this board (`EngineMessage::AddPedal`): kept,
    /// or handed back (`Some`) to be dropped off the audio thread (`GarbageEffect`) — a
    /// board without room, or any other unit. No allocation. Default: handed back.
    fn adopt(&mut self, pedal: PedalId, unit: Box<EffectUnit>) -> Option<Box<EffectUnit>> {
        let _ = pedal;
        Some(unit)
    }

    /// A pedal that has faded out since the last call, to be dropped off the audio thread
    /// (`GarbageEffect`); the processor drains it until `None`. Default: none.
    fn take_retired(&mut self) -> Option<Box<EffectUnit>> {
        None
    }

    /// The units inside this one (a board's pedals), so the processor asks and supplies
    /// their memory (`EngineEvent::EffectNeed`'s `pedal`). Default: none.
    fn pedals_mut(&mut self) -> &mut [tabula::Kid] {
        &mut []
    }

    /// The song position for a unit that holds others: `late(d)` is the position `d`
    /// samples later than the board hears it — the board's own lateness plus `d`, the
    /// latency inside the board before a pedal, exact across tempo maps (`earlier_in`;
    /// fx3:tabula). Called before each `process` when [`Self::follows_song`]; must not
    /// allocate. Default: ignored.
    fn set_position_late(&mut self, late: &dyn Fn(usize) -> SongPosition) {
        let _ = late;
    }

    /// What the editor of one pedal draws (`EngineMessage::SetAnalysedPedal`), refreshed
    /// each block; `None` for a pedal the unit does not hold. Default: none.
    fn pedal_telemetry(&self, pedal: PedalId) -> Option<Telemetry> {
        let _ = pedal;
        None
    }
}

/// What automation and modulation ask of a hosted parameter (ADR 0057), in the plug-in's
/// **normalised** domain (0…1 of its range): the automated position (`NaN`: nothing
/// automates it here, the project's own value is the base) and the modulators' sum, which
/// the unit adds to the base and clamps.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct HostedValue {
    pub pos: f32,
    pub modulation: f32,
}

impl HostedValue {
    /// Nothing drives the parameter here: the project's own value.
    pub const RELEASED: HostedValue = HostedValue {
        pos: f32::NAN,
        modulation: 0.0,
    };

    /// Whether it leaves the parameter to the project.
    pub fn is_released(&self) -> bool {
        !self.pos.is_finite() && self.modulation == 0.0
    }
}

/// A parameter change made by a unit's own editor, by the unit's parameter id: a gesture's
/// start, a value, a gesture's end. The host records them as commands, one undo step per
/// gesture.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum FxParamEvent {
    Begin(u32),
    Value(u32, f64),
    End(u32),
}

/// The song position at the start of a block, for units that follow the host's tempo.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct SongPosition {
    pub playing: bool,
    /// The tempo of this block: the tempo at the playhead, held for one step of a ramp
    /// (ADR 0060 §4: a ramp is told in steps of `RAMP_STEP` ticks, each starting a pass).
    pub tempo_bpm: f64,
    /// How fast the tempo moves inside a ramp, in BPM per sample (CLAP's `tempo_inc`);
    /// 0 while it holds.
    pub tempo_inc: f64,
    /// The tempo exactly at the block's first sample (inside a ramp, the ramp's value
    /// there, which `tempo_inc` moves on from): what a hosted plug-in is told (review 1).
    pub tempo_now: f64,
    /// Quarter notes from the song start.
    pub beats: f64,
    /// Samples from the song start at the current tempo: the beats as samples at
    /// `tempo_bpm` — what a synced phase counts (the modulation family's clock). Inside a
    /// ramp, counted on from the step's start, so it moves one per sample within a step.
    pub samples: i64,
    /// Seconds from the song start through the tempo map: the real time a host's
    /// `song_pos_seconds` reports.
    pub seconds: f64,
    /// The real samples from the song start through the tempo map, rounded once: a host's
    /// sample clock (VST3's `projectTimeSamples`). At one tempo the expression every
    /// project before round 29 told, which `seconds` (CLAP's round-28 expression there)
    /// would round differently (review 2, finding 13).
    pub project_samples: i64,
    /// Start of the current bar, in quarter notes.
    pub bar_start_beats: f64,
    /// The current bar's index from bar 1 (0-based), counted through every metre change.
    pub bar_number: i32,
    pub time_sig_num: u16,
    pub time_sig_den: u16,
    /// The loop, in quarter notes, when looping.
    pub loop_beats: Option<(f64, f64)>,
    /// The loop in song seconds (through the tempo map), when looping.
    pub loop_seconds: Option<(f64, f64)>,
    /// After a loop wrap (none since the start or a seek): the wraps the audio a late
    /// insert hears may lie behind. What [`Self::earlier`] folds by — exactly where the
    /// engine cuts its passes.
    pub wrap: Option<Wraps>,
}

/// How many of a loop's last passes [`Wraps`] keeps the exact lengths of: an insert later
/// than that many passes counts the ones before at the loop's length at the current tempo
/// (ADR 0057, as fix5 amended it).
pub const PASSES_KEPT: usize = 32;

/// A loop's wraps since the transport started or was moved, as the audio reaching a late
/// insert lies behind them (review of fix3: folded only after a wrap; review of fix4: no
/// further back than the wraps played, by the passes' real lengths; review of fix5: each
/// stretch ends where the playhead really was when it wrapped — the loop's end, or where a
/// forced wrap found it).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Wraps {
    /// Samples played since the last wrap.
    pub since: u64,
    /// The pass playing, in samples: those played and those left to the loop's end
    /// (`u64::MAX` with no loop ahead: turned off or moved past the playhead).
    pub pass: u64,
    /// Wraps since the start or the seek (saturating): the stretch before the first is
    /// the song before the loop, played straight through.
    pub count: u32,
    /// The loop's length in samples at the current tempo, for passes older than the
    /// kept ones.
    pub loop_samples: f64,
    /// The loop's end, in quarter notes: where the passes older than the kept ones end.
    pub loop_end: f64,
    /// Where the stretch before the first wrap ended, in quarter notes.
    lead_end: f64,
    /// The last full passes, a ring with the newest at `head`: their lengths in samples
    /// and where each ended, in quarter notes.
    past: [u32; PASSES_KEPT],
    ends: [f64; PASSES_KEPT],
    head: u8,
}

impl Wraps {
    /// The first wrap, `since` samples ago, the playhead at `end` (quarter notes) when it
    /// wrapped; the pass playing is `pass` samples of a loop `loop_samples` long, ending
    /// at `loop_end`.
    pub fn first(since: u64, pass: u64, end: f64, loop_samples: f64, loop_end: f64) -> Wraps {
        Wraps {
            since,
            pass,
            count: 1,
            loop_samples,
            loop_end,
            lead_end: end,
            past: [0; PASSES_KEPT],
            ends: [0.0; PASSES_KEPT],
            head: 0,
        }
    }

    /// Another wrap now, the playhead at `end` (quarter notes), ending a pass `since`
    /// samples long.
    pub fn wrap(&mut self, end: f64) {
        self.head = ((self.head as usize + 1) % PASSES_KEPT) as u8;
        self.past[self.head as usize] = u32::try_from(self.since).unwrap_or(u32::MAX);
        self.ends[self.head as usize] = end;
        self.count = self.count.saturating_add(1);
        self.since = 0;
    }

    /// Full passes kept.
    fn kept(&self) -> u32 {
        (self.count - 1).min(PASSES_KEPT as u32)
    }

    /// The ring's index of the full pass `j` before the one playing (1: the last).
    fn at(&self, j: u32) -> usize {
        (self.head as usize + PASSES_KEPT - (j as usize - 1)) % PASSES_KEPT
    }

    /// Samples from the start of the passes older than the kept ones to `m` passes before
    /// it, at the loop's length now (the transport carries its sub-sample remainder, so
    /// the real wraps are within a sample of these while the tempo holds).
    fn older(&self, m: u64) -> u64 {
        (m as f64 * self.loop_samples.max(1.0)).round() as u64
    }

    /// Where the audio `back` samples before now lies: `None` in the pass playing (from
    /// the last wrap on), otherwise how many samples before the wrap that ends its stretch
    /// (1 … that stretch's length; before the first wrap, the song before the loop) and
    /// where the playhead was at that wrap, in quarter notes.
    pub fn locate(&self, back: u64) -> Option<(u64, f64)> {
        if back <= self.since {
            return None;
        }
        let mut r = back - self.since;
        let full = self.count.saturating_sub(1);
        let kept = self.kept();
        let mut j = 1;
        while j <= kept {
            let i = self.at(j);
            let p = u64::from(self.past[i]);
            if r <= p {
                return Some((r, self.ends[i]));
            }
            r -= p;
            j += 1;
        }
        // Older than the kept passes: whole passes at the loop's length now, no further
        // back than the wraps played.
        let left = u64::from(full - kept);
        if left == 0 {
            return Some((r, self.lead_end));
        }
        let mut m = ((r as f64 / self.loop_samples.max(1.0)) as u64).min(left);
        while m > 0 && self.older(m) >= r {
            m -= 1;
        }
        while m < left && self.older(m + 1) < r {
            m += 1;
        }
        let end = if m == left {
            self.lead_end
        } else {
            self.loop_end
        };
        Some((r - self.older(m), end))
    }

    /// [`Self::locate`]'s samples before the wrap alone.
    pub fn before_wrap(&self, back: u64) -> Option<u64> {
        self.locate(back).map(|(r, _)| r)
    }
}

impl SongPosition {
    /// Where the song was `frames` samples earlier at this tempo: what an insert hears
    /// when the audio reaching it is that late against the transport (delay compensation
    /// and the inserts before it; integration review — a synced LFO led the audio it
    /// shapes by the slot's latency). Inside a loop, a moment before a wrap is the end of
    /// the stretch that wrap ended — the pass before, or before the first wrap the song
    /// leading into the loop, played straight (review of fix3: no fold on the first
    /// entry; review of fix4: never back through more wraps than were played), the wraps
    /// placed at the samples the engine cut its passes ([`Wraps::before_wrap`]).
    /// Unchanged at 0 and while stopped (nothing plays: the parked playhead is where it
    /// was), to the bit.
    pub fn earlier_in(
        &self,
        frames: usize,
        sample_rate: f64,
        map: &cantus_core::TempoMap,
    ) -> SongPosition {
        if map.is_constant() && map.is_one_metre() {
            return self.earlier(frames, sample_rate);
        }
        if frames == 0 || !self.playing {
            return *self;
        }
        let ppq = cantus_core::PPQ as f64;
        let (tick, _) = heard_tick(
            map,
            self.beats * ppq,
            self.wrap.as_ref(),
            frames as u64,
            sample_rate,
        );
        SongPosition {
            loop_beats: self.loop_beats,
            loop_seconds: self.loop_seconds,
            wrap: self.wrap,
            ..position_at_tick(map, tick, true, sample_rate)
        }
    }

    /// [`Self::earlier_in`] at one tempo and one metre: the constant arithmetic.
    pub fn earlier(&self, frames: usize, sample_rate: f64) -> SongPosition {
        if frames == 0 || !self.playing {
            return *self;
        }
        let per_sample = self.tempo_bpm / 60.0 / sample_rate.max(1.0);
        let mut beats = self.beats - frames as f64 * per_sample;
        if let Some((r, end)) = self.wrap.and_then(|w| w.locate(frames as u64)) {
            beats = end - r as f64 * per_sample;
        }
        let bar = f64::from(self.time_sig_num.max(1)) * 4.0 / f64::from(self.time_sig_den.max(1));
        let samples = (beats * 60.0 / self.tempo_bpm.max(1e-9) * sample_rate).round() as i64;
        SongPosition {
            beats,
            samples,
            project_samples: samples,
            seconds: beats * (60.0 / self.tempo_bpm),
            bar_start_beats: (beats / bar).floor() * bar,
            bar_number: (beats / bar).floor() as i32,
            ..*self
        }
    }
}

/// Where the song is at `tick` through `map` (ADR 0060), for a unit that follows it: the
/// tempo of the step that holds `tick`, the beats, the beats as samples at that tempo
/// counted on from the step's start, the real seconds, the bar and the metre in force.
/// The loop and its wraps are the caller's.
pub fn position_at_tick(
    map: &cantus_core::TempoMap,
    tick: f64,
    playing: bool,
    sample_rate: f64,
) -> SongPosition {
    position_at_step(
        map,
        tick,
        step_of(map, tick, sample_rate),
        playing,
        sample_rate,
    )
}

/// The start of the tempo step that holds `tick` — a step whose boundary `tick` is a
/// hair short of (the rounding of a position reached by the engine's own samples) counts
/// as reached, so a pass cut there is in the new step at every block size (review 1).
/// "A hair" is the engine's own rounding of a cut, a millionth of a **sample** at the
/// tempo there (review 2, finding 11: a millionth of a tick told a late unit its step a
/// sample before the pass was cut for it at a slow tempo).
pub fn step_of(map: &cantus_core::TempoMap, tick: f64, sample_rate: f64) -> f64 {
    let ppq = cantus_core::PPQ as f64;
    match map.next_step_after(tick) {
        Some(n) if n - tick < 1e-6 * map.bpm_at(tick) * ppq / (60.0 * sample_rate.max(1.0)) => n,
        _ => map.step_start(tick),
    }
}

/// The tick a unit `late` samples behind the transport (at `now`) hears: after a loop's
/// wrap folded through it (`Wraps::locate`: the end of the pass before, `r` samples back
/// from its end), otherwise counted back through the map — and that fold, `(r, end tick)`.
/// One rule for the position a late unit is told ([`SongPosition::earlier_in`]) and the
/// transport's cut at its steps (`Transport::samples_until_step_late`), so the two never
/// disagree (review 2, findings 4 and 9).
pub fn heard_tick(
    map: &cantus_core::TempoMap,
    now: f64,
    wrap: Option<&Wraps>,
    late: u64,
    sample_rate: f64,
) -> (f64, Option<(u64, f64)>) {
    let sr = sample_rate.max(1.0);
    match wrap.and_then(|w| w.locate(late)) {
        Some((r, end)) => {
            let end = end * cantus_core::PPQ as f64;
            (
                map.tick_after_seconds(end, -(r as f64) / sr),
                Some((r, end)),
            )
        }
        None => (map.tick_after_seconds(now, -(late as f64) / sr), None),
    }
}

/// [`position_at_tick`] with the step's start given (the transport knows it to the
/// sample).
pub fn position_at_step(
    map: &cantus_core::TempoMap,
    tick: f64,
    step: f64,
    playing: bool,
    sample_rate: f64,
) -> SongPosition {
    let ppq = cantus_core::PPQ as f64;
    let beats = tick / ppq;
    let tempo = map.bpm_at(step);
    let sig = map.signature_at(cantus_core::Ticks(tick.floor() as i64));
    // Inside a ramp: the step's beats as samples at its tempo, then one per sample.
    let samples = if map.in_ramp(step) {
        step / ppq * 60.0 / tempo * sample_rate + map.seconds_between_f64(step, tick) * sample_rate
    } else {
        beats * 60.0 / tempo.max(1e-9) * sample_rate
    };
    SongPosition {
        playing,
        tempo_bpm: tempo,
        tempo_inc: map.slope_at(tick) * map.bpm_at(tick) * ppq / (60.0 * sample_rate.max(1.0)),
        tempo_now: map.bpm_at(tick),
        beats,
        samples: samples.round() as i64,
        seconds: map.seconds_at(tick),
        project_samples: (map.seconds_at(tick) * sample_rate).round() as i64,
        bar_start_beats: map.bar_start(cantus_core::Ticks(tick.floor() as i64)).0 as f64 / ppq,
        bar_number: (map.bbt(cantus_core::Ticks(tick.floor() as i64)).0 - 1) as i32,
        time_sig_num: u16::from(sig.numerator),
        time_sig_den: u16::from(sig.denominator),
        loop_beats: None,
        loop_seconds: None,
        wrap: None,
    }
}

/// A unit that passes audio through untouched: a hosted plug-in that is missing on this
/// machine, or one the engine was given no unit for.
#[derive(Clone, Debug, Default)]
pub struct Wire;

impl FxUnit for Wire {
    fn fork(&self) -> Option<Box<dyn FxUnit>> {
        Some(Box::new(self.clone()))
    } // r34:listen
    fn configure(&mut self, _spec: &EffectSpec) {}
    fn process(&mut self, _l: &mut [f32], _r: &mut [f32], _key: Option<(&[f32], &[f32])>) {}
    fn reset(&mut self) {}
}

/// The unit for a kind whose DSP lives behind this contract; `None` for the kinds the
/// engine handles directly (delay, reverb, EQ, compressor).
pub fn make(kind: EffectKind, sample_rate: f32) -> Option<Box<dyn FxUnit>> {
    Some(match kind {
        EffectKind::Limiter => Box::new(limiter::Unit::new(sample_rate)),
        EffectKind::Space => Box::new(space::Unit::new(sample_rate)),
        EffectKind::Multiband => Box::new(multiband::Unit::new(sample_rate)),
        EffectKind::DeEsser => Box::new(deesser::Unit::new(sample_rate)),
        EffectKind::Gate => Box::new(gate::Unit::new(sample_rate)),
        EffectKind::Saturator => Box::new(saturator::Unit::new(sample_rate)),
        EffectKind::Stereo => Box::new(stereo::Unit::new(sample_rate)),
        EffectKind::Maximizer => Box::new(maximizer::Unit::new(sample_rate)),
        // Hosted: the host delivers the real unit (`EngineHandle::add_unit`); without one
        // the slot is a wire.
        EffectKind::Chorus => Box::new(concentus::Unit::new(sample_rate)),
        EffectKind::Flanger => Box::new(flexus::Unit::new(sample_rate)),
        EffectKind::Phaser => Box::new(phasis::Unit::new(sample_rate)),
        EffectKind::Tremolo => Box::new(tremor::Unit::new(sample_rate)),
        EffectKind::Vibrato => Box::new(vibrans::Unit::new(sample_rate)),
        EffectKind::RingMod => Box::new(anulus::Unit::new(sample_rate)),
        EffectKind::FreqShift => Box::new(translatio::Unit::new(sample_rate)),
        EffectKind::VolumeShaper => Box::new(fluctus::Unit::new(sample_rate)),
        EffectKind::Clipper => Box::new(tonsor::Unit::new(sample_rate)),
        EffectKind::Transient => Box::new(impetus::Unit::new(sample_rate)),
        EffectKind::TransientSplit => Box::new(discrimen::Unit::new(sample_rate)),
        EffectKind::Analyzer => Box::new(speculum::Unit::new(sample_rate)),
        EffectKind::AutoTune => Box::new(tonus::Unit::new(sample_rate)),
        EffectKind::Aula => Box::new(aula::Unit::new(sample_rate)), // r39:conv
        EffectKind::AutoFilter => Box::new(cribrum::Unit::new(sample_rate)), // fx:contract
        EffectKind::Pedal => Box::new(fragor::Unit::new(sample_rate)), // fx:contract
        EffectKind::TimeShaper => Box::new(lapsus::Unit::new(sample_rate)), // fx:contract
        EffectKind::LoFi => Box::new(vetus::Unit::new(sample_rate)), // fx:contract
        EffectKind::Utility => Box::new(libra::Unit::new(sample_rate)), // fx:contract
        // fx3:contract — a board from its kind alone is an empty one (`EffectUnit::new`
        // builds its pedals with `tabula::Unit::build`).
        EffectKind::Board => Box::new(tabula::Unit::new(sample_rate)), // fx3:contract
        EffectKind::PitchShift => Box::new(saltus::Unit::new(sample_rate)), // fx3:contract
        EffectKind::Rotary => Box::new(rota::Unit::new(sample_rate)),  // fx3:contract
        EffectKind::Amp => Box::new(arca::Unit::new(sample_rate)),     // fx3:contract
        EffectKind::Vocoder => Box::new(loquax::Unit::new(sample_rate)), // fxa:contract
        EffectKind::Glitch => Box::new(fractus::Unit::new(sample_rate)), // fxa:contract
        EffectKind::Shimmer => Box::new(caelum::Unit::new(sample_rate)), // fxa:contract
        EffectKind::BusCompressor => Box::new(vinculum::Unit::new(sample_rate)), // fxb:contract
        EffectKind::ResonanceSuppressor => Box::new(lenis::Unit::new(sample_rate)), // fxb:contract
        EffectKind::Ducker => Box::new(cedo::Unit::new(sample_rate)),  // fxb:contract
        EffectKind::Repair => Box::new(purus::Unit::new(sample_rate)), // fxc:contract
        EffectKind::Reference => Box::new(comparatio::Unit::new(sample_rate)), // fxc:contract
        EffectKind::Enhancer => Box::new(nitor::Unit::new(sample_rate)), // r41:contract
        // r41:contract — Fragor's five circuits, each a board-only pedal of its own.
        EffectKind::FragorOverdrive
        | EffectKind::FragorOpAmp
        | EffectKind::FragorSilicon
        | EffectKind::FragorFuzz
        | EffectKind::FragorMuff => Box::new(fragor_pedal::Unit::new(
            kind.fragor_circuit().unwrap_or(0),
            sample_rate,
        )), // r41:contract
        EffectKind::External => Box::new(Wire),
        // r47:recorder — from its kind alone, a recorder with no id (`EffectUnit::new` gives
        // it its own): it asks for no ring of anyone's.
        EffectKind::Recorder => {
            Box::new(strip_rec::Unit::new(cantus_core::EffectId(0), sample_rate))
        } // r47:recorder
        _ => return None,
    })
}

#[cfg(test)]
mod position_tests {
    use super::SongPosition;

    #[test]
    fn earlier_moves_back_at_the_tempo_and_folds_into_the_loop() {
        let p = SongPosition {
            playing: true,
            tempo_bpm: 120.0,
            beats: 8.25,
            samples: 198_000,
            project_samples: 198_000,
            tempo_inc: 0.0,
            tempo_now: 120.0,
            seconds: 4.125,
            bar_start_beats: 8.0,
            bar_number: 2,
            loop_seconds: Some((4.0, 8.0)),
            time_sig_num: 4,
            time_sig_den: 4,
            loop_beats: Some((8.0, 16.0)),
            // A quarter beat (6 000 samples) after a wrap, the pass 8 beats long.
            wrap: Some(super::Wraps::first(6_000, 192_000, 16.0, 192_000.0, 16.0)),
        };
        assert_eq!(p.earlier(0, 48_000.0), p);
        // 12 000 samples at 120 BPM are half a beat: before the loop's start, so the end
        // of the pass before.
        let e = p.earlier(12_000, 48_000.0);
        assert!((e.beats - 15.75).abs() < 1e-12, "{}", e.beats);
        assert_eq!(e.bar_start_beats, 12.0);
        assert_eq!(e.samples, 378_000);
        let free = SongPosition {
            loop_beats: None,
            ..p
        };
        let e = free.earlier(6_000, 48_000.0);
        assert!((e.beats - 8.0).abs() < 1e-12);
        assert_eq!(e.bar_start_beats, 8.0);
    }

    /// Review of fix3: on the first entry into the loop (no wrap yet) the audio a late
    /// insert hears is from before the loop — no fold; an insert later than the loop is
    /// long folds as many passes back as it reaches; a stopped transport is not moved
    /// (parked on a bar line, or at zero: never negative). Review of fix4: no further
    /// back than the wraps played — after one wrap, audio from before it is the song
    /// leading into the loop, played straight.
    #[test]
    fn earlier_folds_only_after_a_wrap_and_never_moves_a_stopped_playhead() {
        let p = SongPosition {
            playing: true,
            tempo_bpm: 120.0,
            beats: 8.25,
            samples: 198_000,
            project_samples: 198_000,
            tempo_inc: 0.0,
            tempo_now: 120.0,
            seconds: 4.125,
            bar_start_beats: 8.0,
            bar_number: 2,
            loop_seconds: Some((4.0, 8.0)),
            time_sig_num: 4,
            time_sig_den: 4,
            loop_beats: Some((8.0, 16.0)),
            wrap: None,
        };
        let e = p.earlier(12_000, 48_000.0);
        assert!((e.beats - 7.75).abs() < 1e-12, "first entry: {}", e.beats);
        // A loop of one beat (24 000 samples), 6 000 samples after a wrap, an insert
        // 60 000 samples late: 54 000 before the wrap.
        let after = |passes: &[u64]| {
            let mut w = super::Wraps::first(0, 24_000, 9.0, 24_000.0, 9.0);
            for &len in passes {
                w.since = len;
                w.wrap(9.0);
            }
            w.since = 6_000;
            SongPosition {
                loop_beats: Some((8.0, 9.0)),
                wrap: Some(w),
                ..p
            }
            .earlier(60_000, 48_000.0)
            .beats
        };
        // One wrap only: the audio is from the song before the loop, 2¼ beats before the
        // loop's end where the lead-in reached it (it played 8 → 9 straight): 6.75.
        let e = after(&[]);
        assert!((e - 6.75).abs() < 1e-9, "one wrap: {e}");
        // Two: one pass back, then the lead-in.
        let e = after(&[24_000]);
        assert!((e - 7.75).abs() < 1e-9, "two wraps: {e}");
        // Three or more: three passes back, inside the loop.
        for n in [2, 3, 40] {
            let e = after(&vec![24_000; n]);
            assert!((e - 8.75).abs() < 1e-9, "{} wraps: {e}", n + 1);
        }
        // Passes of their real lengths, not the one playing's: a pass a sample longer
        // moves the wrap the audio crosses by that sample.
        let mut w = super::Wraps::first(0, 24_000, 9.0, 24_000.0, 9.0);
        for len in [24_001, 24_001] {
            w.since = len;
            w.wrap(9.0);
        }
        w.since = 6_000;
        assert_eq!(
            w.before_wrap(6_000),
            None,
            "the wrap itself is the pass playing's"
        );
        assert_eq!(w.before_wrap(6_001), Some(1));
        assert_eq!(w.before_wrap(6_000 + 24_001), Some(24_001));
        assert_eq!(w.before_wrap(6_000 + 24_002), Some(1), "the pass before");
        assert_eq!(
            w.before_wrap(6_000 + 48_002 + 5),
            Some(5),
            "the lead-in: as far back as it goes"
        );
        assert_eq!(w.before_wrap(6_000 + 48_002 + 500_000), Some(500_000));
        for beats in [16.0, 0.0] {
            let parked = SongPosition {
                playing: false,
                beats,
                samples: (beats * 24_000.0) as i64,
                bar_start_beats: beats,
                ..p
            };
            assert_eq!(parked.earlier(240, 48_000.0), parked);
        }
    }
}
