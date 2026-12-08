//! The format-free heart of an exported plug-in: what the CLAP and VST3 layers share.
//!
//! - [`Shared`] is the instance's state both threads see: every parameter's value as an
//!   atomic, the latency the running effect reports, the telemetry for an editor.
//! - [`Processor`] is the audio thread's: the engine's own [`EffectUnit`] — the same code
//!   that runs an insert inside Cantus, reading the same `EffectSpec` — and the rule for
//!   when a parameter change takes effect.
//!
//! **When a change takes effect.** Every one of the seven DSPs updates its coefficients,
//! glides and detectors on a grid of [`GRID`] samples counted from the start of the
//! stream, not from the start of a block — that is what makes them independent of the
//! block size. A parameter change is applied the same way: at the first grid point at or
//! after its time. So a change lands at the same sample whatever blocks the host cuts,
//! the output is identical at any block size, and the unit is reconfigured at most once
//! per 16 samples however dense the automation.
//!
//! **The audio thread** (ADR 0005): `Processor::process` never allocates, locks or
//! blocks. Everything it touches is built in `Processor::new`, on the main thread.

use crate::desc::{self, Descriptor};
use crate::params::{self, Table};
use cantus_core::{EffectId, EffectSlot, EffectSpec};
use cantus_engine::{EffectUnit, FxNote, SongPosition, Telemetry, TELEMETRY_LEN};
use rtrb::{Consumer, Producer, RingBuffer};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

/// Samples between the points where parameter changes take effect: the DSPs' own update
/// grid (`cantus_dsp::aequalis::UPDATE` and its siblings).
pub const GRID: u64 = 16;

/// The longest piece the DSP is handed at once. Hosts may send any block; the DSP is
/// block-size independent, so cutting is invisible, and it bounds the bypass line.
pub const MAX_CHUNK: usize = 4096;

/// Transport changes a block can carry (CLAP sends one per tempo change, seek or wrap).
const MOVES: usize = 16;

/// fx/final — how far (samples, at the host's tempo) the host's song may stand from where
/// the last block left it before the move is a jump (a seek, a loop's wrap the host did not
/// announce), not the rounding of its beats or a tempo changed inside the last block.
pub const JUMP_SAMPLES: f64 = 64.0;

/// How long the bypass takes to cross-fade, in seconds.
const BYPASS_FADE_S: f32 = 0.010;

/// The longest latency the bypass can keep, in seconds. Aequalis's linear phase at its
/// highest resolution is the longest of the family, 352 ms.
const BYPASS_MAX_DELAY_S: f32 = 0.5;

/// One parameter change for the audio thread, in the table's terms.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ParamEvent {
    /// Sample offset in the block.
    pub offset: u32,
    /// Index into the plug-in's [`Table`].
    pub index: u32,
    /// The plain value (already converted from the standard's form), or for a
    /// modulation the offset added to it, in CLAP's units for that parameter
    /// (`Param::to_clap`).
    pub value: f32,
    /// A CLAP modulation: an offset on top of the automated value, not a new value.
    pub modulation: bool,
}

/// A note from the host for a kind that hears notes (`EffectKind::takes_notes`: Tonus's
/// targets, Porta's MIDI trigger — ADR 0022), at a sample offset in the block: CLAP's note
/// port, VST3's event bus.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct NoteIn {
    pub offset: u32,
    pub note: FxNote,
}

/// Notes one block can carry; beyond, the rest are dropped but an all-notes-off is kept.
pub const NOTE_CAPACITY: usize = 1024;

/// Keep a note in a buffer reserved for [`NOTE_CAPACITY`]: never allocates; when full,
/// only an all-notes-off still gets in (over the last note), so nothing stays stuck.
/// Whether the note got in: a caller whose note-off did not sends an all-notes-off instead.
pub fn push_note(out: &mut Vec<NoteIn>, n: NoteIn) -> bool {
    if out.len() < out.capacity() {
        out.push(n);
        true
    } else if n.note == FxNote::AllOff {
        match out.last_mut() {
            Some(last) => {
                *last = n;
                true
            }
            None => false,
        }
    } else {
        false
    }
}

/// The host's transport at the start of a block, as either standard gives it (CLAP's
/// `clap_event_transport`, VST3's `ProcessContext`): what a synced unit follows in another
/// DAW (ADR 0055). Fields a host does not fill are `None`.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct HostTransport {
    pub playing: bool,
    /// BPM, when the host says.
    pub tempo: Option<f64>,
    /// Quarter notes from the song's start, when the host says.
    pub beats: Option<f64>,
    /// The current bar's start, quarter notes.
    pub bar_start: Option<f64>,
    pub time_sig: Option<(u16, u16)>,
    /// The loop, quarter notes, while it is on.
    pub loop_beats: Option<(f64, f64)>,
    /// The song position in seconds, when the host gives that and not the beats (CLAP's
    /// seconds timeline, VST3's `projectTimeSamples`).
    pub seconds: Option<f64>,
}

impl HostTransport {
    /// The tempo the units play at: the host's when it is a real one, else 120.
    pub fn tempo_or_default(&self) -> f64 {
        self.tempo
            .filter(|t| t.is_finite() && *t > 0.0)
            .unwrap_or(cantus_dsp::modfx_clock::DEFAULT_TEMPO)
    }

    /// The beats at the block's start: the host's, or its seconds at its tempo.
    fn start_beats(&self) -> Option<f64> {
        match self.beats.filter(|b| b.is_finite()) {
            Some(b) => Some(b),
            None => {
                let tempo = self.tempo.filter(|t| t.is_finite() && *t > 0.0)?;
                self.seconds
                    .filter(|s| s.is_finite())
                    .map(|s| s * tempo / 60.0)
            }
        }
    }

    /// The loop, in samples from the block's start: (where it first wraps, its length).
    /// `None` without a loop, while stopped, or when the block starts past its end.
    fn wraps(&self, sample_rate: f64) -> Option<(usize, usize)> {
        let (ls, le) = self.loop_beats?;
        let b = self.start_beats()?;
        if !self.playing || le <= ls || b >= le {
            return None;
        }
        let inc = self.tempo_or_default() / (60.0 * sample_rate);
        let first = ((le - b) / inc).ceil().max(1.0) as usize;
        let len = ((le - ls) / inc).round().max(1.0) as usize;
        Some((first, len))
    }

    /// The first place after `offset` (samples from the block's start) where the host's
    /// loop wraps: a chunk must end there, as the engine never lets a pass cross a wrap.
    pub fn wrap_after(&self, offset: usize, sample_rate: f64) -> Option<usize> {
        let (first, len) = self.wraps(sample_rate)?;
        Some(if offset < first {
            first
        } else {
            first + ((offset - first) / len + 1) * len
        })
    }

    /// The engine's song position `offset` samples into a block that starts where `self`
    /// says, at `sample_rate`; `stream` is the samples since activation **at the block's
    /// start**, the timeline when the host gives none.
    pub fn position(&self, offset: usize, sample_rate: f64, stream: u64) -> SongPosition {
        let tempo = self.tempo_or_default();
        let inc = tempo / (60.0 * sample_rate);
        let to_samples = |beats: f64| (beats * 60.0 / tempo * sample_rate).round() as i64;
        let (beats, samples) = match self.start_beats() {
            // The block's start in samples at this tempo, then whole samples on from it:
            // the same integers whatever the block is cut into; past the loop's end, the
            // same from the loop's start.
            Some(b) => match (self.playing, self.wraps(sample_rate)) {
                (true, Some((first, len))) if offset >= first => {
                    let (ls, _) = self.loop_beats.unwrap_or_default();
                    let k = (offset - first) % len;
                    (ls + k as f64 * inc, to_samples(ls) + k as i64)
                }
                (true, _) => (b + offset as f64 * inc, to_samples(b) + offset as i64),
                (false, _) => (b, to_samples(b)),
            },
            None => {
                // Seconds and no tempo: the song in samples; no timeline at all: the stream.
                let base = match self.seconds.filter(|s| s.is_finite()) {
                    Some(sec) => (sec * sample_rate).round() as i64,
                    None => stream as i64,
                };
                let s = base + if self.playing { offset as i64 } else { 0 };
                (s as f64 * inc, s)
            }
        };
        let (num, den) = self.time_sig.unwrap_or((4, 4));
        let bar = f64::from(num.max(1)) * 4.0 / f64::from(den.max(1));
        let host_bar = self.bar_start.filter(|_| offset == 0);
        SongPosition {
            playing: self.playing,
            tempo_bpm: tempo,
            // The host's tempo is read once a block; a ramp arrives as a new tempo each
            // block (the clock re-anchors from the beats then, ADR 0060).
            tempo_inc: 0.0,
            tempo_now: tempo,
            beats,
            samples,
            project_samples: samples,
            seconds: match self.seconds.filter(|s| s.is_finite()) {
                Some(sec) => {
                    sec + if self.playing {
                        offset as f64 / sample_rate
                    } else {
                        0.0
                    }
                }
                None => beats * 60.0 / tempo,
            },
            bar_start_beats: host_bar.unwrap_or((beats / bar).floor() * bar),
            bar_number: (host_bar.unwrap_or(beats) / bar).floor() as i32,
            loop_seconds: self
                .loop_beats
                .map(|(a, b)| (a * 60.0 / tempo, b * 60.0 / tempo)),
            time_sig_num: num,
            time_sig_den: den,
            loop_beats: self.loop_beats,
            // Inside another host the effect is one insert that hears its own time: no
            // lateness to fold by (`SongPosition::earlier` is the Cantus engine's).
            wrap: None,
        }
    }
}

/// The host's transport as the audio thread last saw it, in atomics an editor reads (its
/// bar lines, a synced display's playhead).
#[derive(Debug, Default)]
struct HostView {
    /// A transport has been seen.
    known: AtomicBool,
    playing: AtomicBool,
    /// `f64` bits.
    tempo: AtomicU64,
    beats: AtomicU64,
    /// The host gives a timeline (beats or seconds): the beats mean something.
    timeline: AtomicBool,
    /// `f64` bits: the song at the last block's last frame (Speculum's clock).
    last_beats: AtomicU64,
    /// Numerator in the high half, denominator in the low.
    sig: AtomicU32,
    /// The frames the analyser tap had taken when the block ended: the last frame's place
    /// in the tap's stream, so an editor dates the frames it drained, not the block the
    /// host ran since (review 2).
    tapped_at: AtomicU64,
    /// A sequence lock over the fields above: odd while the audio thread writes them, so
    /// an editor reads one block's view whole (the audio thread never waits).
    seq: AtomicU32,
}

/// What an editor reads of the host's transport: as it is at the end of the last block.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct HostSeen {
    pub playing: bool,
    /// The tempo the units play at (the host's, or 120 when it gives none or a wrong one).
    pub tempo: f64,
    /// Quarter notes from the song's start; `None` when the host gives no timeline.
    pub beats: Option<f64>,
    /// At the last block's last frame: the newest frame an editor has drained
    /// (Speculum's clock); `None` when the host gives no timeline.
    pub last_beats: Option<f64>,
    pub time_sig: (u16, u16),
}

/// One thing a plug-in's own editor did, in the plug-in's parameter indices, for the
/// format layer to apply and tell the host (CLAP output events, VST3's handler).
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Edit {
    Begin(u32),
    /// A plain value.
    Value(u32, f32),
    End(u32),
}

/// What both threads see of one instance.
#[derive(Debug)]
pub struct Shared {
    pub desc: &'static Descriptor,
    pub table: &'static Table,
    /// Every parameter's current plain value, as `f32` bits. Written by the main thread
    /// (state, the editor, a host setting values while inactive) and by the audio thread
    /// (the host's automation), so a host or an editor reading it sees what plays.
    values: Box<[AtomicU32]>,
    /// Bumped each time the main thread changes values: the audio thread then takes all
    /// of them at its next grid point.
    generation: AtomicU32,
    /// The latency the running unit reports, samples.
    latency: AtomicU32,
    /// Set by the audio thread when the latency changed; the format layer tells the host
    /// from the main thread and clears it.
    latency_changed: AtomicBool,
    /// The editor is open: publish telemetry.
    pub editor_open: AtomicBool,
    /// fx/final — the host renders offline (CLAP's `clap.render`, set on the main thread;
    /// VST3 says it with every block): a switch into it starts a render, which snaps.
    pub offline: AtomicBool,
    telemetry: [AtomicU32; TELEMETRY_LEN],
    /// Blocks published since the start, so an editor can tell new telemetry from old.
    pub telemetry_serial: AtomicU32,
    /// The sample rate of the last activation, `f32` bits (0 before the first).
    sample_rate: AtomicU32,
    /// The host's transport as the audio thread last saw it, for an editor.
    host: HostView,
    /// The analyser tap's ring: (input, output) mono pairs from the audio thread to an
    /// open editor. Each end is lent out — the producer to the running [`Processor`], the
    /// consumer to the editor — and given back when they go; the lock is only ever taken
    /// on the main thread, when one of them is made or dropped.
    pairs: Mutex<TapEnds>,
    /// Speculum's frames its tap could not take (the editor drained too late), since the
    /// editor last asked (ADR 0056, review 1).
    pub scope_lost: AtomicU64,
    /// fx:lapsus — Lapsus's banks, posted to the processor (`crate::lapsus_bank`).
    pub lapsus: crate::lapsus_bank::BankPost,
    /// fx3:tabula — Tabula's board, posted to the processor (`crate::board_post`).
    pub board: crate::board_post::BoardPost,
    /// fxa:fractus — Fractus's lanes, posted to the processor as Lapsus's banks are.
    pub fractus: crate::lapsus_bank::ContentPost<cantus_core::fx::fractus::Pattern>,
    /// fxb:cedo — Cedo's drawn shape, posted to the processor as Lapsus's banks are
    /// (`None`: the classic pump).
    pub cedo: crate::lapsus_bank::ContentPost<cantus_core::fx::cedo::Shape>,
    /// fxc:comparatio — Comparatio's references: the list, the file compared posted to the
    /// processor, the host's offline render (`crate::comparatio_post`).
    pub comparatio: crate::comparatio_post::RefPost,
    /// Frames the analyser tap has taken since the instance was made: an editor's count
    /// of what it drained is measured against it ([`Self::clock_of_drained`]).
    pub tapped: AtomicU64,
}

/// The analyser tap's two ends, each here while nobody has it.
type TapEnds = (Option<Producer<(f32, f32)>>, Option<Consumer<(f32, f32)>>);

/// Pairs the tap's ring holds: about a third of a second at 48 kHz, more than an editor
/// frame ever waits.
pub const PAIRS: usize = 16_384;

impl Shared {
    pub fn new(desc: &'static Descriptor) -> Arc<Shared> {
        let table = params::table(desc.kind);
        // A fresh instance starts on its unit's starting preset (round 31, ADR 0071), as an
        // insert in Cantus does — another DAW inserting it hears it at once. Each
        // parameter's default (what a host resets to) stays the null of ADR 0018.
        let start = cantus_core::starting::starting_preset(desc.kind);
        // fxa:fractus — Fractus starts on a whole spec (its lanes too): its values from it.
        let start_spec = (desc.kind == cantus_core::EffectKind::Glitch)
            .then(cantus_core::fx::fractus::last_beat_stutter);
        let initial = |p: &params::Param| {
            if let Some(v) = start_spec
                .as_ref()
                .filter(|_| p.role == params::Role::Spec)
                .and_then(|s| s.params.get(p.key))
            {
                return p.clamp(f64::from(*v));
            }
            start
                .and_then(|s| {
                    s.params
                        .iter()
                        .find(|(k, _)| *k == p.key && p.role == params::Role::Spec)
                })
                .map_or(p.default, |(_, v)| p.clamp(f64::from(*v)))
        };
        let shared = Arc::new(Shared {
            desc,
            table,
            values: table
                .params
                .iter()
                .map(|p| AtomicU32::new(initial(p).to_bits()))
                .collect(),
            generation: AtomicU32::new(0),
            latency: AtomicU32::new(0),
            latency_changed: AtomicBool::new(false),
            editor_open: AtomicBool::new(false),
            offline: AtomicBool::new(false),
            telemetry: [const { AtomicU32::new(0) }; TELEMETRY_LEN],
            telemetry_serial: AtomicU32::new(0),
            sample_rate: AtomicU32::new(0),
            host: HostView::default(),
            pairs: {
                let (tx, rx) = RingBuffer::new(PAIRS);
                Mutex::new((Some(tx), Some(rx)))
            },
            scope_lost: AtomicU64::new(0),
            cedo: Default::default(),       // fxb:cedo
            lapsus: Default::default(),     // fx:lapsus
            board: Default::default(),      // fx3:tabula
            fractus: Default::default(),    // fxa:fractus
            comparatio: Default::default(), // fxc:comparatio
            tapped: AtomicU64::new(0),
        });
        // fxa:fractus — a fresh Fractus starts on its starting spec's lanes (ADR 0071): the
        // last beat of each bar stutters.
        if desc.kind == cantus_core::EffectKind::Glitch {
            shared
                .fractus
                .set(cantus_core::fx::fractus::last_beat_stutter().fractus);
        }
        // fx3:tabula — a fresh board starts on the guitar rig (ADR 0071, the owner's).
        if desc.kind == cantus_core::EffectKind::Board {
            shared
                .board
                .set(cantus_core::fx::tabula::guitar_rig().board, 48_000.0);
        }
        shared
    }

    /// The consumer end of the analyser tap, for an editor (main thread).
    pub fn take_pairs(&self) -> Option<Consumer<(f32, f32)>> {
        self.pairs.lock().ok().and_then(|mut p| p.1.take())
    }

    /// Give the consumer end back when the editor closes (main thread).
    pub fn return_pairs(&self, rx: Consumer<(f32, f32)>) {
        if let Ok(mut p) = self.pairs.lock() {
            p.1 = Some(rx);
        }
    }

    /// The host's transport as the audio thread last saw it; `None` until a host gave one,
    /// or once it stopped giving one.
    pub fn host_transport(&self) -> Option<HostSeen> {
        let h = &self.host;
        h.known.load(Ordering::Acquire).then(|| {
            let sig = h.sig.load(Ordering::Relaxed);
            HostSeen {
                playing: h.playing.load(Ordering::Relaxed),
                tempo: f64::from_bits(h.tempo.load(Ordering::Relaxed)),
                beats: h
                    .timeline
                    .load(Ordering::Relaxed)
                    .then(|| f64::from_bits(h.beats.load(Ordering::Relaxed))),
                last_beats: h
                    .timeline
                    .load(Ordering::Relaxed)
                    .then(|| f64::from_bits(h.last_beats.load(Ordering::Relaxed))),
                time_sig: ((sig >> 16) as u16, (sig & 0xFFFF) as u16),
            }
        })
    }

    /// The song's place of the tap's frame number `drained − 1` — the newest an editor
    /// has drained, counting from the tap's start — and the tempo, while the host plays a
    /// timeline: the last block's last frame moved back (or on) by the frames between.
    /// The clock travels with the frames (review 2: read apart, it dated the host's
    /// newest block, ahead of the frames or behind them). `None` while a block's view is
    /// being written, after a few tries.
    pub fn clock_of_drained(&self, drained: u64) -> Option<(f64, f64)> {
        let h = &self.host;
        for _ in 0..8 {
            let s1 = h.seq.load(Ordering::Acquire);
            if s1 % 2 == 1 {
                std::hint::spin_loop();
                continue;
            }
            let known = h.known.load(Ordering::Relaxed);
            let playing = h.playing.load(Ordering::Relaxed);
            let timeline = h.timeline.load(Ordering::Relaxed);
            let tempo = f64::from_bits(h.tempo.load(Ordering::Relaxed));
            let last = f64::from_bits(h.last_beats.load(Ordering::Relaxed));
            let at = h.tapped_at.load(Ordering::Relaxed);
            std::sync::atomic::fence(Ordering::Acquire);
            if h.seq.load(Ordering::Relaxed) != s1 {
                continue;
            }
            if !(known && playing && timeline && tempo > 0.0) {
                return None;
            }
            let sr = f64::from(self.sample_rate()).max(1.0);
            let between = at as f64 - drained as f64;
            return Some((last - between * tempo / 60.0 / sr, tempo));
        }
        None
    }

    /// The audio thread's view of the host's transport at the end of a block: the
    /// position the units reached, at the tempo they play, and `last`, the beat of the
    /// block's last frame when it had one (no allocation, no lock).
    fn publish_transport(&self, p: &SongPosition, last: Option<f64>, timeline: bool) {
        let h = &self.host;
        let s = h.seq.load(Ordering::Relaxed);
        h.seq.store(s.wrapping_add(1), Ordering::Relaxed);
        std::sync::atomic::fence(Ordering::Release);
        h.playing.store(p.playing, Ordering::Relaxed);
        h.tempo.store(p.tempo_bpm.to_bits(), Ordering::Relaxed);
        h.beats.store(p.beats.to_bits(), Ordering::Relaxed);
        h.timeline.store(timeline, Ordering::Relaxed);
        h.sig.store(
            (u32::from(p.time_sig_num) << 16) | u32::from(p.time_sig_den),
            Ordering::Relaxed,
        );
        // The block's last frame, read where it was (a block ending on the host's loop end
        // has its end position wrapped already: one frame before that would be a whole
        // loop early — integration review); with no frame, one frame before the end.
        let last = last.unwrap_or_else(|| {
            let sr = f64::from(self.sample_rate()).max(1.0);
            let frame = if p.playing {
                p.tempo_bpm / 60.0 / sr
            } else {
                0.0
            };
            p.beats - frame
        });
        h.last_beats.store(last.to_bits(), Ordering::Relaxed);
        h.tapped_at
            .store(self.tapped.load(Ordering::Relaxed), Ordering::Relaxed);
        h.known.store(true, Ordering::Release);
        h.seq.store(s.wrapping_add(2), Ordering::Release);
    }

    /// The host gave no transport for the last block.
    fn forget_transport(&self) {
        self.host.known.store(false, Ordering::Release);
    }

    /// The sample rate of the last activation (0 before the first).
    pub fn sample_rate(&self) -> f32 {
        f32::from_bits(self.sample_rate.load(Ordering::Relaxed))
    }

    /// How long the output goes on after the input stops, samples: the reverb's decay
    /// (to 90 dB down, half again its 60 dB time), infinite while frozen (or, Caelum's,
    /// infinite); the latency for the others. `u32::MAX` is infinite in both standards.
    pub fn tail_samples(&self) -> u32 {
        let latency = self.latency();
        let kind = self.table.kind;
        if !matches!(
            kind,
            cantus_core::EffectKind::Space | cantus_core::EffectKind::Shimmer
        ) {
            return latency;
        }
        let get = |key: &str| {
            self.table
                .by_key(key)
                .map(|p| self.value(p.index))
                .unwrap_or(0.0)
        };
        if get("freeze") >= 0.5 || get("inf") >= 0.5 {
            return u32::MAX;
        }
        let seconds = if kind == cantus_core::EffectKind::Shimmer {
            // fxa:caelum — the pre-delay (its note at the host's tempo when synced, the
            // longest note at the slowest tempo a host gives when that is unknown) and the
            // bloom's swell come before the decay.
            let pre = match cantus_engine::fx::caelum::sync_beats(get("psync")) {
                Some(beats) => {
                    let tempo = f64::from_bits(self.host.tempo.load(Ordering::Relaxed));
                    let tempo = if tempo > 0.0 { tempo as f32 } else { 20.0 };
                    cantus_dsp::caelum::sync_ms(beats, tempo)
                }
                None => get("pre"),
            };
            get("decay") * 1.5 + (pre + get("bloom")) / 1_000.0 + 0.05
        } else {
            get("decay") * 1.5 + get("predelay") / 1_000.0 + 0.05
        };
        let samples = (seconds * self.sample_rate()) as u64 + latency as u64;
        samples.min(i32::MAX as u64 - 1) as u32
    }

    pub fn value(&self, index: usize) -> f32 {
        f32::from_bits(self.values[index].load(Ordering::Relaxed))
    }

    pub fn values(&self) -> Vec<f32> {
        (0..self.values.len()).map(|i| self.value(i)).collect()
    }

    /// A value set on the main thread: clamped, stored, and taken by the audio thread at
    /// its next grid point. Returns what was stored.
    pub fn set_value(&self, index: usize, value: f64) -> f32 {
        let v = self.table.params[index].clamp(value);
        self.values[index].store(v.to_bits(), Ordering::Relaxed);
        self.generation.fetch_add(1, Ordering::Release);
        v
    }

    /// A value the host already holds (VST3's controller echo): stored for display only;
    /// the audio thread gets it from the host's own stream of changes.
    pub fn show_value(&self, index: usize, value: f64) -> f32 {
        let v = self.table.params[index].clamp(value);
        self.values[index].store(v.to_bits(), Ordering::Relaxed);
        v
    }

    /// Replace every value (a state load), as one change.
    pub fn set_all(&self, values: &[f32]) {
        for (i, v) in values.iter().enumerate().take(self.values.len()) {
            self.values[i].store(v.to_bits(), Ordering::Relaxed);
        }
        self.generation.fetch_add(1, Ordering::Release);
    }

    /// The state to save: `EffectSpec` JSON (`crate::state`).
    pub fn save_state(&self) -> Vec<u8> {
        // fxb:cedo — Cedo's shape beside the values.
        if self.table.kind == cantus_core::EffectKind::Ducker {
            let shape = self.cedo.get();
            return crate::state::save_spec_with(self.table, &self.values(), |s| s.cedo = shape);
        }
        // fx:lapsus — the bank beside the values.
        // fx3:tabula — and the board.
        let bytes = crate::state::save_spec_extras(
            self.table,
            &self.values(),
            self.lapsus.get().as_deref(),
            self.board.get().as_deref(),
            self.fractus.get().as_deref(), // fxa:fractus
        );
        // fxc:comparatio — the references by path, size and hash (never their audio).
        if self.table.kind == cantus_core::EffectKind::Reference {
            let (refs, ir) = self.comparatio.get();
            return crate::state::with_references(&bytes, refs.as_ref(), ir.as_ref());
        }
        bytes
    }

    pub fn load_state(&self, bytes: &[u8]) -> Result<(), String> {
        let values = crate::state::load(self.table, bytes)?;
        if self.table.kind == cantus_core::EffectKind::TimeShaper {
            self.lapsus.set(crate::state::load_bank(bytes)); // fx:lapsus
        }
        if self.table.kind == cantus_core::EffectKind::Glitch {
            self.fractus.set(crate::state::load_fractus(bytes)); // fxa:fractus
        }
        if self.table.kind == cantus_core::EffectKind::Ducker {
            self.cedo.set(crate::state::load_cedo(bytes)); // fxb:cedo
        }
        if self.table.kind == cantus_core::EffectKind::Reference {
            // fxc:comparatio — the references, read again from their paths.
            let (refs, ir) = crate::state::load_references(bytes);
            self.comparatio.set(refs, ir);
        }
        if self.table.kind == cantus_core::EffectKind::Board {
            // fx3:tabula — the whole board: its new pedals built here, for the processor.
            self.board
                .set(crate::state::load_board(bytes), self.sample_rate().max(1.0));
        }
        self.set_all(&values);
        Ok(())
    }

    /// The latency the effect reports now, samples.
    pub fn latency(&self) -> u32 {
        self.latency.load(Ordering::Acquire)
    }

    /// Whether the latency changed since the last call (and clear it).
    pub fn take_latency_change(&self) -> bool {
        self.latency_changed.swap(false, Ordering::AcqRel)
    }

    /// The last telemetry the audio thread published (zeros before the first block).
    pub fn telemetry(&self) -> Telemetry {
        let mut t = [0.0; TELEMETRY_LEN];
        for (o, a) in t.iter_mut().zip(&self.telemetry) {
            *o = f32::from_bits(a.load(Ordering::Relaxed));
        }
        t
    }

    /// The spec the current values make — what a DAW slot would hold.
    pub fn spec(&self) -> EffectSpec {
        let mut s = spec_of(self.table, &self.values());
        s.lapsus = self.lapsus.get(); // fx:lapsus
        s.board = self.board.get(); // fx3:tabula
        s.fractus = self.fractus.get(); // fxa:fractus
        s.cedo = self.cedo.get(); // fxb:cedo
        if self.table.kind == cantus_core::EffectKind::Reference {
            // fxc:comparatio
            let (refs, ir) = self.comparatio.get();
            s.refs = refs.map(Box::new);
            s.ir = ir.map(Box::new);
        }
        s
    }
}

/// An `EffectSpec` with every one of the table's keys present, so that later changes are
/// writes into existing entries and never an insertion (which would allocate).
fn spec_of(table: &Table, values: &[f32]) -> EffectSpec {
    let params: BTreeMap<String, f32> = table.params[..table.spec_count]
        .iter()
        .map(|p| (p.key.to_string(), values[p.index]))
        .collect();
    EffectSpec {
        kind: table.kind,
        params,
        // Our own effects are native kinds, never a hosted plug-in.
        external: None,
        ir: None,      // r39:conv
        lapsus: None,  // fx:lapsus (the bank: phase B)
        board: None,   // fx3:contract (a board's content: the tabula builder's)
        fractus: None, // fxa:contract (Fractus's lanes: phase B)
        cedo: None,    // fxb:contract (Cedo's shape: phase B)
        refs: None,    // fxc:comparatio (its references: posted beside, `comparatio_post`)
        takes: None,   // r47:recorder (a recorder's takes stay in the project)
    }
}

/// The soft bypass: the input delayed by the effect's latency, cross-faded in, so a
/// bypass changes neither the timing nor the host's compensation (ADR 0018 wanted this
/// for the DAW too). The effect keeps running underneath, so un-bypassing does not click.
#[derive(Debug)]
struct Bypass {
    ring: [Box<[f32]>; 2],
    mask: usize,
    write: usize,
    /// 0 = the effect, 1 = the dry signal.
    gain: f32,
    target: f32,
    step: f32,
}

impl Bypass {
    fn new(sample_rate: f32) -> Bypass {
        let len = ((sample_rate * BYPASS_MAX_DELAY_S) as usize + MAX_CHUNK).next_power_of_two();
        Bypass {
            ring: [
                vec![0.0; len].into_boxed_slice(),
                vec![0.0; len].into_boxed_slice(),
            ],
            mask: len - 1,
            write: 0,
            gain: 0.0,
            target: 0.0,
            step: 1.0 / (BYPASS_FADE_S * sample_rate).max(1.0),
        }
    }

    /// The longest delay it can keep.
    fn max_delay(&self) -> usize {
        self.mask + 1 - MAX_CHUNK
    }

    /// Keep the input (before the effect touches it).
    fn push(&mut self, l: &[f32], r: &[f32]) {
        let n = l.len();
        let at = self.write;
        let first = n.min(self.mask + 1 - at);
        for (ch, src) in [l, r].into_iter().enumerate() {
            self.ring[ch][at..at + first].copy_from_slice(&src[..first]);
            self.ring[ch][..n - first].copy_from_slice(&src[first..n]);
        }
        self.write = (at + n) & self.mask;
    }

    fn active(&self) -> bool {
        self.gain > 0.0 || self.target > 0.0
    }

    /// Mix the delayed input into the effect's output (after [`Bypass::push`] of the
    /// same samples).
    fn mix(&mut self, l: &mut [f32], r: &mut [f32], delay: usize) {
        let n = l.len();
        let delay = delay.min(self.max_delay());
        let start = self.write.wrapping_sub(n).wrapping_sub(delay) & self.mask;
        for i in 0..n {
            if self.gain != self.target {
                self.gain = if self.target > self.gain {
                    (self.gain + self.step).min(self.target)
                } else {
                    (self.gain - self.step).max(self.target)
                };
            }
            let at = (start + i) & self.mask;
            let g = self.gain;
            if g >= 1.0 {
                l[i] = self.ring[0][at];
                r[i] = self.ring[1][at];
            } else {
                l[i] += (self.ring[0][at] - l[i]) * g;
                r[i] += (self.ring[1][at] - r[i]) * g;
            }
        }
    }
}

/// fx/final — whether the host's song at `to` jumped from where it was left (`left`:
/// playing, and its beats, at the same sample): playback starting from stop, or a playing
/// song standing more than [`JUMP_SAMPLES`] from where it should be (a seek, a loop's wrap).
/// A stop is not a jump, nor is a song without a timeline moving.
fn jumped(left: Option<(bool, Option<f64>)>, to: &HostTransport, sample_rate: f64) -> bool {
    if !to.playing {
        return false;
    }
    match left {
        Some((false, _)) => true,
        Some((true, Some(was))) => match to.start_beats() {
            Some(now) => {
                let beat = to.tempo_or_default() / (60.0 * sample_rate.max(1.0));
                (now - was).abs() > JUMP_SAMPLES * beat
            }
            None => false,
        },
        _ => false,
    }
}

/// The audio thread's half of an instance.
#[derive(Debug)]
pub struct Processor {
    shared: Arc<Shared>,
    unit: EffectUnit,
    spec: EffectSpec,
    /// The values the host set (plain), one per parameter.
    base: Box<[f32]>,
    /// CLAP modulation on top of `base`, one per parameter.
    modulation: Box<[f32]>,
    /// `base` changed since the unit was last configured.
    dirty: bool,
    /// Samples since the stream started: the DSP's grid is counted from here.
    pos: u64,
    seen_generation: u32,
    latency: usize,
    sidechain: bool,
    bypass: Bypass,
    /// The analyser tap, lent by [`Shared`] while this processor lives.
    pairs: Option<Producer<(f32, f32)>>,
    /// Memory built off the audio thread for what the unit asks while it runs (Aula's
    /// kernels, ADR 0112). // r39:conv
    memory: Option<crate::memory::Memory>,
    /// fx:lapsus — the bank's rings while this processor lives, and a bank that could not
    /// go back yet.
    lapsus: Option<(
        rtrb::Consumer<crate::lapsus_bank::Post>,
        Producer<crate::lapsus_bank::Post>,
    )>,
    lapsus_held: Option<crate::lapsus_bank::Post>,
    /// fxa:fractus — the lanes' rings while this processor lives, and lanes that could not
    /// go back yet.
    #[allow(clippy::type_complexity)]
    fractus: Option<(
        rtrb::Consumer<crate::lapsus_bank::Posted<cantus_core::fx::fractus::Pattern>>,
        Producer<crate::lapsus_bank::Posted<cantus_core::fx::fractus::Pattern>>,
    )>,
    fractus_held: Option<crate::lapsus_bank::Posted<cantus_core::fx::fractus::Pattern>>,
    /// fxb:cedo — the shape's rings while this processor lives, and a shape that could not
    /// go back yet.
    #[allow(clippy::type_complexity)]
    cedo: Option<(
        rtrb::Consumer<crate::lapsus_bank::Posted<cantus_core::fx::cedo::Shape>>,
        Producer<crate::lapsus_bank::Posted<cantus_core::fx::cedo::Shape>>,
    )>,
    cedo_held: Option<crate::lapsus_bank::Posted<cantus_core::fx::cedo::Shape>>,
    /// fxc:comparatio — the file compared's rings while this processor lives, and a post
    /// that could not go back yet.
    #[allow(clippy::type_complexity)]
    comparatio: Option<(
        rtrb::Consumer<crate::lapsus_bank::Posted<cantus_core::IrFile>>,
        Producer<crate::lapsus_bank::Posted<cantus_core::IrFile>>,
    )>,
    comparatio_held: Option<crate::lapsus_bank::Posted<cantus_core::IrFile>>,
    /// fxc:comparatio — the host renders offline (seen at the last pull): the mix heard.
    comparatio_offline: bool,
    /// fx3:tabula — the board's rings while this processor lives, and a post that could not
    /// go back yet.
    board: Option<crate::board_post::Lent>,
    board_held: Option<crate::board_post::Post>,
    /// The host's transport at the start of the current block, when it gives one.
    transport: Option<HostTransport>,
    /// Transports the host sent inside the block (CLAP events): offset, transport.
    moves: [(u32, HostTransport); MOVES],
    n_moves: usize,
    /// The last block's beats and where it began, and the tempo found from them, for a host
    /// that gives beats but no tempo.
    last_beats: Option<(f64, u64)>,
    found_tempo: Option<f64>,
    /// A reading too far from `found_tempo` to believe at once: believed when the next
    /// block reads the same (a tempo change), forgotten when it does not (a seek).
    new_tempo: Option<f64>,
    /// fx/final — the host's song jumped (a start from stop, a seek, a loop's wrap), the
    /// plug-in was activated or reset, or an offline render began: at the next grid point,
    /// once the values in force are configured, the unit takes them at once
    /// (`EffectUnit::snap`) and the bypass lands — no glide from where it was. Never set by
    /// a parameter change: one while playing still glides (ADR 0027, amended).
    snap_due: bool,
    /// Where the last block left the host's song: playing, and its beats there when the
    /// host gives a timeline (`None`: no transport seen).
    left: Option<(bool, Option<f64>)>,
    /// The render mode last seen (offline or not).
    offline: bool,
}

impl Drop for Processor {
    fn drop(&mut self) {
        // Main thread (deactivation): the tap's producer goes back for the next one.
        if let (Some(tx), Ok(mut p)) = (self.pairs.take(), self.shared.pairs.lock()) {
            p.0 = Some(tx);
        }
        // fx:lapsus
        if let Some((rx, gtx)) = self.lapsus.take() {
            self.shared.lapsus.give_back(Some(rx), Some(gtx));
        }
        drop(self.lapsus_held.take());
        // fxa:fractus
        if let Some((rx, gtx)) = self.fractus.take() {
            self.shared.fractus.give_back(Some(rx), Some(gtx));
        }
        drop(self.fractus_held.take());
        // fxb:cedo
        if let Some((rx, gtx)) = self.cedo.take() {
            self.shared.cedo.give_back(Some(rx), Some(gtx));
        }
        drop(self.cedo_held.take());
        // fxc:comparatio
        if let Some((rx, gtx)) = self.comparatio.take() {
            self.shared.comparatio.file.give_back(Some(rx), Some(gtx));
        }
        drop(self.comparatio_held.take());
        // fx3:tabula
        if let Some(l) = self.board.take() {
            self.shared.board.give_back(l);
        }
        drop(self.board_held.take());
    }
}

impl Processor {
    /// Build the effect for a sample rate. Main thread: this is where memory is taken.
    pub fn new(shared: Arc<Shared>, sample_rate: f32) -> Processor {
        let table = shared.table;
        let seen_generation = shared.generation.load(Ordering::Acquire);
        let base: Box<[f32]> = shared.values().into_boxed_slice();
        let mut spec = spec_of(table, &base);
        spec.lapsus = shared.lapsus.get(); // fx:lapsus
        spec.board = shared.board.get(); // fx3:tabula
        spec.fractus = shared.fractus.get(); // fxa:fractus
        spec.cedo = shared.cedo.get(); // fxb:cedo
        if table.kind == cantus_core::EffectKind::Reference {
            // fxc:comparatio — the file compared, read at this rate on its own thread.
            shared.comparatio.activate(sample_rate);
            spec.ir = shared.comparatio.file.get();
            // Stored here, on the main thread, so the audio thread's offline switch writes
            // it in place (`configure`).
            spec.ensure("listen");
            if shared.comparatio.offline() {
                let _ = spec.set("listen", cantus_core::fx::comparatio::LISTEN_MIX);
            }
        }
        cantus_core::fx::tabula::apply_macros(&mut spec); // fx3:tabula
        let slot = EffectSlot {
            id: EffectId(0),
            bypass: false,
            spec: spec.clone(),
            mix: 1.0,
            sidechain: None,
            midi_from: None,
        };
        let mut unit = EffectUnit::new(&slot, sample_rate);
        // Inside Cantus, an EQ's linear-phase buffers arrive from the UI thread when its
        // mode asks for them (ADR 0022). A plug-in has no such thread to answer on the
        // audio thread's behalf, and a host may automate the mode at any sample: so the
        // EQ is given room for the largest resolution here, once, and every switch after
        // is real-time safe (about 4 MB per instance, as the DAW's EQ held before).
        if unit.kind == cantus_core::EffectKind::Eq {
            let most =
                cantus_engine::MemoryNeed::EqLinear(cantus_dsp::aequalis::Resolution::VeryHigh);
            drop(unit.supply(cantus_engine::EffectMemory::build(most, sample_rate)));
        }
        // fxa:fractus — Fractus's DSP (8.6 MB at 48 kHz: its history, capture and cloud) is
        // built here, at activation on the main thread, whatever its settings: a host may
        // paint a lane, raise the cloud or send a note at any sample after, and the audio
        // thread never builds it. A wire until then costs nothing more than the memory.
        if unit.kind == cantus_core::EffectKind::Glitch {
            drop(unit.supply(cantus_engine::EffectMemory::build(
                cantus_engine::MemoryNeed::Fractus,
                sample_rate,
            )));
        }
        shared
            .sample_rate
            .store(sample_rate.to_bits(), Ordering::Relaxed);
        let latency = unit.latency();
        shared.latency.store(latency as u32, Ordering::Release);
        let mut bypass = Bypass::new(sample_rate);
        bypass.target = if base[table.bypass] >= 0.5 { 1.0 } else { 0.0 };
        bypass.gain = bypass.target;
        let pairs = shared.pairs.lock().ok().and_then(|mut p| p.0.take());
        // r39:conv; r40:delay — Delay's longer line for a synced time (ADR 0119).
        let memory = matches!(
            unit.kind,
            cantus_core::EffectKind::Aula
                | cantus_core::EffectKind::Delay
                | cantus_core::EffectKind::Board // fx3:tabula
                | cantus_core::EffectKind::Reference // fxc:comparatio
                | cantus_core::EffectKind::TimeShaper // fx:lapsus
        )
        .then(|| crate::memory::Memory::start(sample_rate));
        let mut memory = memory;
        let comparatio = (unit.kind == cantus_core::EffectKind::Reference)
            .then(|| shared.comparatio.file.lend())
            .flatten(); // fxc:comparatio
                        // fxc:comparatio — the reference a state named is asked for at once (the builder
                        // waits on its own thread for the store to have read it).
        if unit.kind == cantus_core::EffectKind::Reference {
            if let Some(m) = memory.as_mut() {
                m.ask(&mut unit);
            }
        }
        let lapsus = (unit.kind == cantus_core::EffectKind::TimeShaper)
            .then(|| shared.lapsus.lend())
            .flatten(); // fx:lapsus
        let fractus = (unit.kind == cantus_core::EffectKind::Glitch)
            .then(|| shared.fractus.lend())
            .flatten(); // fxa:fractus
        let board = (unit.kind == cantus_core::EffectKind::Board)
            .then(|| shared.board.lend(spec.board.as_deref()))
            .flatten(); // fx3:tabula
        let cedo = (unit.kind == cantus_core::EffectKind::Ducker)
            .then(|| shared.cedo.lend())
            .flatten(); // fxb:cedo
        Processor {
            board,
            board_held: None,
            pairs,
            memory,
            lapsus,
            lapsus_held: None,
            fractus,    // fxa:fractus
            comparatio, // fxc:comparatio
            comparatio_held: None,
            comparatio_offline: table.kind == cantus_core::EffectKind::Reference
                && shared.comparatio.offline(),
            fractus_held: None, // fxa:fractus
            cedo,               // fxb:cedo
            cedo_held: None,    // fxb:cedo
            transport: None,
            moves: [(0, HostTransport::default()); MOVES],
            n_moves: 0,
            last_beats: None,
            found_tempo: None,
            new_tempo: None,
            snap_due: true,
            left: None,
            offline: false,
            modulation: vec![0.0; base.len()].into_boxed_slice(),
            sidechain: base[table.sidechain] >= 0.5,
            shared,
            unit,
            spec,
            base,
            dirty: false,
            pos: 0,
            seen_generation,
            latency,
            bypass,
        }
    }

    /// The host's transport at the start of the next block (`None`: the host gave none,
    /// and the units keep their own time). Audio thread; no allocation.
    pub fn set_transport(&mut self, t: Option<HostTransport>) {
        // A host that gives beats but no tempo: the tempo is how far the beats moved since
        // the last block, so the units do not step at every block.
        let t = t.map(|mut t| {
            if t.tempo.filter(|v| v.is_finite() && *v > 0.0).is_none() && t.playing {
                if let (Some(b), Some((b0, p0))) = (t.beats, self.last_beats) {
                    let samples = self.pos.saturating_sub(p0) as f64;
                    let sr = f64::from(self.shared.sample_rate());
                    if samples > 0.0 && b > b0 && sr > 0.0 {
                        self.believe_tempo((b - b0) / samples * 60.0 * sr);
                    }
                }
                t.tempo = self.found_tempo;
            }
            self.last_beats = t.beats.filter(|b| b.is_finite()).map(|b| (b, self.pos));
            t
        });
        if let Some(t) = &t {
            let sr = f64::from(self.shared.sample_rate());
            if jumped(self.left, t, sr) {
                self.snap_due = true;
            }
        }
        self.transport = t;
        self.n_moves = 0;
    }

    /// fx/final — the host's render mode (VST3's `processMode`, CLAP's `clap.render`):
    /// switching into offline starts a render, so the unit snaps at its first grid point.
    /// Audio thread; no allocation.
    pub fn set_offline(&mut self, offline: bool) {
        if offline && !self.offline {
            self.snap_due = true;
        }
        self.offline = offline;
    }

    /// A tempo read from how far the host's beats moved. A seek reads as an absurd tempo
    /// for one block: a reading is believed only within the DAW's tempo range, and only
    /// near the tempo found before (half to twice it) or when two blocks running agree —
    /// a seek never repeats, a tempo change does.
    fn believe_tempo(&mut self, reading: f64) {
        use cantus_core::time::{MAX_BPM, MIN_BPM};
        let near = |a: f64, b: f64, ratio: f64| a <= b * ratio && b <= a * ratio;
        if !(MIN_BPM..=MAX_BPM).contains(&reading) {
            self.new_tempo = None;
            return;
        }
        let agreed = self.new_tempo.is_some_and(|n| near(reading, n, 1.05));
        match self.found_tempo {
            Some(found) if !near(reading, found, 2.0) && !agreed => {
                self.new_tempo = Some(reading);
            }
            _ => {
                self.found_tempo = Some(reading);
                self.new_tempo = None;
            }
        }
    }

    /// A transport the host sends inside the next block (CLAP's transport event), taking
    /// effect `offset` samples in. Audio thread; no allocation (a few are kept; more are
    /// dropped, keeping the last). Called after [`Self::set_transport`]: a missing tempo is
    /// the one found from the beats, as the block's start has it, and the next block's
    /// tempo is measured from this event's beats, not across it.
    pub fn push_transport_event(&mut self, offset: u32, mut t: HostTransport) {
        if t.playing && t.tempo.filter(|v| v.is_finite() && *v > 0.0).is_none() {
            t.tempo = self
                .found_tempo
                .or_else(|| self.transport.and_then(|s| s.tempo));
        }
        if let Some(b) = t.beats.filter(|b| b.is_finite()) {
            self.last_beats = Some((b, self.pos + u64::from(offset)));
        }
        if self.n_moves < self.moves.len() {
            self.moves[self.n_moves] = (offset, t);
            self.n_moves += 1;
        } else if let Some(last) = self.moves.last_mut() {
            *last = (offset, t);
        }
    }

    pub fn shared(&self) -> &Arc<Shared> {
        &self.shared
    }

    /// Samples of delay the effect adds now.
    pub fn latency(&self) -> usize {
        self.latency
    }

    /// Back to the start of a stream: silence in every line, the grid at zero.
    pub fn reset(&mut self) {
        self.unit.reset();
        self.snap_due = true;
        self.left = None;
        self.pos = 0;
        for ch in &mut self.bypass.ring {
            ch.fill(0.0);
        }
        self.bypass.gain = self.bypass.target;
    }

    /// Take values now, outside a block (CLAP's `flush` between blocks).
    pub fn flush(&mut self, events: &[ParamEvent]) {
        self.pull_main();
        for ev in events {
            self.apply(ev);
        }
        if self.dirty {
            self.configure();
        }
    }

    fn apply(&mut self, ev: &ParamEvent) {
        let i = ev.index as usize;
        if i >= self.base.len() {
            return;
        }
        let p = &self.shared.table.params[i];
        if ev.modulation {
            self.modulation[i] = if ev.value.is_finite() { ev.value } else { 0.0 };
        } else {
            let v = p.clamp(ev.value as f64);
            self.base[i] = v;
            self.shared.values[i].store(v.to_bits(), Ordering::Relaxed);
        }
        self.dirty = true;
    }

    /// Take everything the main thread changed since the last look.
    fn pull_main(&mut self) {
        let offline = self.shared.offline.load(Ordering::Relaxed);
        if offline != self.offline {
            self.set_offline(offline);
        }
        // fx:lapsus — a bank the main thread posted, swapped in (the old one goes back).
        if let Some((rx, gtx)) = self.lapsus.as_mut() {
            if crate::lapsus_bank::take_newest(
                rx,
                gtx,
                &mut self.lapsus_held,
                &mut self.spec.lapsus,
            ) {
                self.dirty = true;
            }
        }
        // fxc:comparatio — a host that starts or stops rendering offline.
        if self.shared.table.kind == cantus_core::EffectKind::Reference {
            let offline = self.shared.comparatio.offline();
            if offline != self.comparatio_offline {
                self.comparatio_offline = offline;
                self.dirty = true;
            }
        }
        // fxc:comparatio — the file compared, posted by the main thread, swapped in.
        if let Some((rx, gtx)) = self.comparatio.as_mut() {
            if crate::lapsus_bank::take_newest(
                rx,
                gtx,
                &mut self.comparatio_held,
                &mut self.spec.ir,
            ) {
                self.dirty = true;
            }
        }
        // fxa:fractus — lanes the main thread posted, swapped in (the old ones go back).
        if let Some((rx, gtx)) = self.fractus.as_mut() {
            if crate::lapsus_bank::take_newest(
                rx,
                gtx,
                &mut self.fractus_held,
                &mut self.spec.fractus,
            ) {
                self.dirty = true;
            }
        }
        // fxb:cedo — a shape the main thread posted, swapped in (the old one goes back).
        if let Some((rx, gtx)) = self.cedo.as_mut() {
            if crate::lapsus_bank::take_newest(rx, gtx, &mut self.cedo_held, &mut self.spec.cedo) {
                self.dirty = true;
            }
        }
        // fx3:tabula — a board the main thread posted: its new pedals adopted, swapped in.
        if let Some(l) = self.board.as_mut() {
            if crate::board_post::take_newest(
                l,
                &mut self.board_held,
                &mut self.unit,
                &mut self.spec,
            ) {
                self.dirty = true;
            }
        }
        let g = self.shared.generation.load(Ordering::Acquire);
        if g != self.seen_generation {
            self.seen_generation = g;
            for (i, b) in self.base.iter_mut().enumerate() {
                *b = self.shared.value(i);
            }
            self.dirty = true;
            // A state (or values) set before the first sample is where the effect
            // *starts*, as the DAW's insert starts on its settings: configured, then reset,
            // so nothing glides from the defaults (a reverb's pre-delay sweeping from
            // 20 ms to 12 ms at the top of the song). Hosts commonly load state after
            // activating; this is what makes that the same as loading it before.
            if self.pos == 0 {
                self.configure();
                self.unit.reset();
                self.bypass.gain = self.bypass.target;
            }
        }
    }

    /// Hand the current values to the unit. Allocation-free: every key already exists
    /// in `spec`, and the table knows their order.
    fn configure(&mut self) {
        let table = self.shared.table;
        for (slot, &i) in self.spec.params.values_mut().zip(&table.spec_order) {
            let m = self.modulation[i];
            *slot = if m == 0.0 {
                self.base[i]
            } else {
                // A modulation is in the standard's units: through the knob's position
                // for a parameter CLAP sees that way.
                let p = &table.params[i];
                p.from_clap(p.to_clap(self.base[i]) + m as f64)
            };
        }
        // fx3:tabula — macros win.
        cantus_core::fx::tabula::apply_macros(&mut self.spec);
        // fxc:comparatio — a host's offline render hears the mix, never the reference (as
        // every render in Cantus), as `pull_main` last saw the host's mode. Written in place:
        // `listen` is one of the table's keys, stored since `spec_of` (`EffectSpec::set`
        // would make a `String` of the key — an allocation on the audio thread at the
        // offline render's first block, ADR 0005).
        if self.comparatio_offline {
            if let Some(v) = self.spec.value_mut("listen") {
                *v = cantus_core::fx::comparatio::LISTEN_MIX;
            }
        }
        self.unit.configure(&self.spec);
        if let Some(m) = self.memory.as_mut() {
            m.ask(&mut self.unit); // r39:conv
        }
        self.sidechain = self.base[table.sidechain] >= 0.5;
        self.bypass.target = if self.base[table.bypass] >= 0.5 {
            1.0
        } else {
            0.0
        };
        let latency = self.unit.latency();
        if latency != self.latency {
            self.latency = latency;
            self.shared.latency.store(latency as u32, Ordering::Release);
            self.shared.latency_changed.store(true, Ordering::Release);
        }
        self.dirty = false;
    }

    /// Process one block in place. `events` are sorted by offset; each takes effect at
    /// the first grid point at or after it (see the module).
    pub fn process(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        key: Option<(&[f32], &[f32])>,
        events: &[ParamEvent],
    ) {
        self.process_with_notes(left, right, key, events, &[]);
    }

    /// [`Self::process`] with the host's notes (sorted by offset), each handed to the unit
    /// at its own sample — as the engine hands a slot its track's notes (ADR 0022).
    pub fn process_with_notes(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        key: Option<(&[f32], &[f32])>,
        events: &[ParamEvent],
        notes: &[NoteIn],
    ) {
        let n = left.len().min(right.len());
        let mut next_note = 0usize;
        let key = key.filter(|(a, b)| a.len() >= n && b.len() >= n);
        self.pull_main();
        if let Some(m) = self.memory.as_mut() {
            m.deliver(&mut self.unit); // r39:conv
        }
        let block_start = self.pos;
        let mut s = 0usize;
        let mut next = 0usize;
        let sr = f64::from(self.shared.sample_rate());
        let (mut cur, mut cur_at, mut mv) = (self.transport, 0usize, 0usize);
        let n_moves = self.n_moves;
        while s < n {
            while mv < n_moves && self.moves[mv].0 as usize <= s {
                let to = self.moves[mv].1;
                // fx/final — a transport inside the block that moves the song (a start, a
                // seek) is a jump, as one at the block's start is.
                let was = cur.map(|c| {
                    let at = s - cur_at;
                    let beats = c
                        .start_beats()
                        .map(|_| c.position(at, sr, block_start + cur_at as u64).beats);
                    (c.playing, beats)
                });
                if jumped(was, &to, sr) {
                    self.snap_due = true;
                }
                cur = Some(to);
                cur_at = self.moves[mv].0 as usize;
                mv += 1;
            }
            if self.pos.is_multiple_of(GRID) {
                while next < events.len() && events[next].offset as usize <= s {
                    self.apply(&events[next]);
                    next += 1;
                }
                if self.dirty {
                    self.configure();
                }
                if self.snap_due {
                    // After the values in force are configured: taken at once.
                    self.snap_due = false;
                    self.unit.snap();
                    self.bypass.gain = self.bypass.target;
                }
            }
            let to_grid = (GRID - self.pos % GRID) as usize;
            let end = if self.dirty || self.snap_due {
                s + to_grid
            } else if let Some(ev) = events.get(next) {
                let e = ev.offset as usize;
                if e <= s {
                    s + to_grid
                } else {
                    let at = (block_start + e as u64).div_ceil(GRID) * GRID;
                    (at - block_start) as usize
                }
            } else {
                n
            };
            let end = end.min(n).min(s + MAX_CHUNK);
            // Where the host's song is: a transport it sent inside the block takes over at
            // its sample, and no chunk crosses one or the host's loop end.
            let mut end = end;
            if mv < n_moves {
                end = end.min((self.moves[mv].0 as usize).max(s + 1));
            }
            let mut wrap = None;
            if let Some(t) = &cur {
                if let Some(w) = t.wrap_after(s - cur_at, sr) {
                    end = end.min(cur_at + w);
                    wrap = Some(cur_at + w);
                }
                let p = t.position(s - cur_at, sr, block_start + cur_at as u64);
                self.unit.set_position(&p);
            }
            // The notes in this piece, at their offsets in it (a note past the block's
            // end, which a host should not send, plays at its last sample).
            while let Some(nt) = notes.get(next_note) {
                let at = (nt.offset as usize).min(n - 1);
                if at >= end {
                    break;
                }
                self.unit.note(at.saturating_sub(s), nt.note);
                next_note += 1;
            }
            let k = key.map(|(a, b)| (&a[s..end], &b[s..end]));
            self.run(&mut left[s..end], &mut right[s..end], k);
            self.pos += (end - s) as u64;
            s = end;
            // fx/final — the host's loop wraps here: the song jumps back to its start.
            if wrap == Some(end) && end < n {
                self.snap_due = true;
            }
        }
        // Changes later than the block's last grid point: in force at the next one.
        for ev in &events[next..] {
            self.apply(ev);
        }
        // Notes of a call with no audio: at the start of the next block.
        for nt in &notes[next_note..] {
            self.unit.note(0, nt.note);
        }
        // The editor sees where the song is at the block's end.
        match &cur {
            Some(t) => {
                let p = t.position(n - cur_at, sr, block_start + cur_at as u64);
                // fx/final — where the next block should find the song.
                self.left = Some((t.playing, t.start_beats().map(|_| p.beats)));
                let last = (n > cur_at).then(|| {
                    t.position(n - 1 - cur_at, sr, block_start + cur_at as u64)
                        .beats
                });
                let timeline = t.start_beats().is_some() || t.seconds.is_some();
                self.shared.publish_transport(&p, last, timeline);
            }
            None => {
                self.left = None;
                self.shared.forget_transport();
            }
        }
        self.n_moves = 0;
        if self.shared.editor_open.load(Ordering::Relaxed) {
            self.publish_telemetry();
        }
    }

    fn run(&mut self, l: &mut [f32], r: &mut [f32], key: Option<(&[f32], &[f32])>) {
        let key = if self.sidechain { key } else { None };
        let tap = self.shared.editor_open.load(Ordering::Relaxed);
        // The input is kept only where something will read it: the bypass (which needs
        // the last `latency` samples of it, or this block's while it fades) and the tap.
        if self.latency > 0 || self.bypass.active() || tap {
            self.bypass.push(l, r);
        }
        self.unit.process_keyed(l, r, key);
        if self.bypass.active() {
            self.bypass.mix(l, r, self.latency);
        }
        if tap {
            self.tap(l, r);
        }
    }

    /// (input, output) mono pairs for an open editor's analyser, as the engine's tap
    /// makes them; a full ring drops the rest of the block (it is a picture).
    fn tap(&mut self, l: &[f32], r: &[f32]) {
        let Some(tx) = self.pairs.as_mut() else {
            return;
        };
        let n = l.len();
        // Speculum is a pass-through and measures stereo (ADR 0056): its pairs are the
        // frames themselves, left and right, every one of them.
        if self.shared.desc.kind == cantus_core::EffectKind::Analyzer {
            let mut taken = 0u64;
            for i in 0..n {
                if tx.slots() == 0 {
                    self.shared
                        .scope_lost
                        .fetch_add((n - i) as u64, Ordering::Relaxed);
                    break;
                }
                let _ = tx.push((l[i], r[i]));
                taken += 1;
            }
            self.shared.tapped.fetch_add(taken, Ordering::Relaxed);
            return;
        }
        let b = &self.bypass;
        let start = b.write.wrapping_sub(n) & b.mask;
        for i in 0..n {
            if tx.slots() == 0 {
                break;
            }
            let at = (start + i) & b.mask;
            let x = (b.ring[0][at] + b.ring[1][at]) * 0.5;
            let _ = tx.push((x, (l[i] + r[i]) * 0.5));
        }
    }

    fn publish_telemetry(&self) {
        if let Some(t) = self.unit.telemetry() {
            for (a, v) in self.shared.telemetry.iter().zip(t) {
                a.store(v.to_bits(), Ordering::Relaxed);
            }
            self.shared.telemetry_serial.fetch_add(1, Ordering::Release);
        }
    }
}

/// A fresh instance of a compiled plug-in, by CLAP id (tests and the format layers).
pub fn shared_for(clap_id: &str) -> Option<Arc<Shared>> {
    desc::by_clap_id(clap_id).map(Shared::new)
}
