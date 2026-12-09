//! The recorder on the strip's memory (round 47, ADR 0182): a ring of the last minutes of
//! what reached its slot, shared between the audio thread that writes it and the interface
//! and the take writer that read it — lock-free, built off the audio thread.
//!
//! - **Samples** are `f32` bits in `AtomicU32`s, interleaved left/right. The audio thread
//!   stores them `Relaxed` and publishes how many frames it has written (`written`,
//!   `Release`) at least every [`GUARD`] frames; a reader loads `written` (`Acquire`),
//!   copies, and keeps only the frames no later write can have reached (`valid_from`, read
//!   again after the copy). A reader never blocks the writer, and a frame is either the one
//!   written or reported lost.
//! - **Why the second read of `written` can be trusted** (a seqlock's pairing, which
//!   matters on ARM — x86 orders these anyway): the writer puts a release fence after each
//!   publish, before the samples that follow it. A reader that copied a sample written
//!   after such a fence and then passes its own acquire fence sees, at its second load of
//!   `written`, at least the frames published before that fence; the writer publishes at
//!   least every [`GUARD`] frames, so an overwritten sample is always among the frames the
//!   reader then drops (`valid_from`). The clock marks pair the same way.
//! - **The song's clock**: a mark each time the time the audio was played on the song stops
//!   following the frames (a start, a stop, a seek, a loop's wrap) — the ring's frame, the
//!   song's seconds there and whether it played (`MarkCell`). A frame's song time is its
//!   mark's plus the frames since, at the ring's rate.
//! - **Record / stop / arm**: the interface asks (`want`), the audio thread answers at its
//!   next block: a take's first frame (`rec_start`), its end (`rec_end`, `u64::MAX` while it
//!   runs), and a serial that counts the takes begun.
//!
//! The store ([`RecStore`]) is the live engine's own (`EngineHandle`): one ring per
//! recorder id, kept while the project is open so a recorder moved to another strip keeps
//! its memory, forgotten with the project (ADR 0149). A render never gets one.

use cantus_core::EffectId;
use std::collections::HashMap;
use std::sync::atomic::{fence, AtomicU32, AtomicU64, Ordering};
use std::sync::Arc;

/// The most frames the audio thread writes before it publishes them: a reader keeps clear
/// of this many frames at the ring's old end.
pub const GUARD: u64 = 64;
/// Clock marks a ring keeps.
pub const MARKS: usize = 1024;
/// Takes whose ends a ring remembers.
const ENDS: usize = 8;
/// The ring a recorder keeps with *always listening* off: long enough for a take to reach
/// the disk while it records, too short to go back for one.
pub const SHORT_SECONDS: f64 = 20.0;

/// What the interface asks of the audio thread.
const WANT_NONE: u32 = 0;
const WANT_RECORD: u32 = 1;
const WANT_ARM: u32 = 2;
const WANT_STOP: u32 = 3;

/// Where a recorder is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum RecState {
    /// Listening (always), no take running.
    Idle,
    /// A take starts at the first sample that passes the threshold.
    Armed,
    /// A take is running.
    Recording,
}

#[derive(Debug, Default)]
struct MarkCell {
    frame: AtomicU64,
    secs: AtomicU64,
    playing: AtomicU32,
}

/// A frame's place on the song: the song's seconds where it was played, or `None` when the
/// song was stopped (or the mark is gone).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Mark {
    pub frame: u64,
    pub secs: f64,
    pub playing: bool,
}

/// A recorder's memory.
#[derive(Debug)]
pub struct RecRing {
    rate: u32,
    cap: u64,
    /// The frames the recorder asked for (the memory cap may have granted fewer).
    asked: usize,
    data: Box<[AtomicU32]>,
    written: AtomicU64,
    marks: Box<[MarkCell]>,
    marks_n: AtomicU64,
    want: AtomicU32,
    state: AtomicU32,
    rec_start: AtomicU64,
    /// Each take's end by its serial (the last [`ENDS`] of them; `u64::MAX`: running), so a
    /// take begun right after another never hides where the other ended.
    ends: [AtomicU64; ENDS],
    serial: AtomicU64,
    /// The threshold *Arm* waits for, linear, as `f32` bits.
    thr: AtomicU32,
    /// The highest absolute sample since the interface last read it, per side (`f32` bits).
    peak: [AtomicU32; 2],
}

impl RecRing {
    /// A ring of `frames` stereo frames at `rate`, asked for `asked`. Allocates: off the
    /// audio thread.
    pub fn new(frames: usize, rate: u32, asked: usize) -> RecRing {
        let frames = frames.max(GUARD as usize * 4);
        RecRing {
            rate: rate.max(1),
            cap: frames as u64,
            asked,
            data: (0..frames * 2).map(|_| AtomicU32::new(0)).collect(),
            written: AtomicU64::new(0),
            marks: (0..MARKS).map(|_| MarkCell::default()).collect(),
            marks_n: AtomicU64::new(0),
            want: AtomicU32::new(WANT_NONE),
            state: AtomicU32::new(0),
            rec_start: AtomicU64::new(0),
            ends: std::array::from_fn(|_| AtomicU64::new(u64::MAX)),
            serial: AtomicU64::new(0),
            thr: AtomicU32::new(0.01f32.to_bits()),
            peak: [AtomicU32::new(0), AtomicU32::new(0)],
        }
    }

    pub fn rate(&self) -> u32 {
        self.rate
    }

    /// Frames it holds.
    pub fn capacity(&self) -> u64 {
        self.cap
    }

    /// The frames the recorder asked for.
    pub fn asked(&self) -> usize {
        self.asked
    }

    /// The bytes it takes.
    pub fn bytes(&self) -> u64 {
        self.cap * 8 + (MARKS as u64) * 24
    }

    /// Frames written since it was made.
    pub fn written(&self) -> u64 {
        self.written.load(Ordering::Acquire)
    }

    /// The oldest frame a reader can still trust, `written` frames in.
    pub fn valid_from_at(&self, written: u64) -> u64 {
        (written + GUARD).saturating_sub(self.cap)
    }

    /// The oldest frame a reader can trust now.
    pub fn valid_from(&self) -> u64 {
        self.valid_from_at(self.written())
    }

    // ---- the interface's side ----------------------------------------------------------

    /// Start a take at the next block.
    pub fn record(&self) {
        self.want.store(WANT_RECORD, Ordering::Release);
    }

    /// Start a take at the first sample over the threshold.
    pub fn arm(&self) {
        self.want.store(WANT_ARM, Ordering::Release);
    }

    /// End the take (or the arming) at the next block.
    pub fn stop(&self) {
        self.want.store(WANT_STOP, Ordering::Release);
    }

    pub fn state(&self) -> RecState {
        match self.state.load(Ordering::Acquire) {
            1 => RecState::Armed,
            2 => RecState::Recording,
            _ => RecState::Idle,
        }
    }

    /// The takes begun since the ring was made.
    pub fn serial(&self) -> u64 {
        self.serial.load(Ordering::Acquire)
    }

    /// The current (or last) take: its first frame, and its end once it has one.
    pub fn take_span(&self) -> (u64, Option<u64>) {
        let start = self.rec_start.load(Ordering::Acquire);
        (start, self.end_of(self.serial()))
    }

    /// Where take `serial` (1 for the first) ended, once it has; `None` while it runs (or
    /// for one too old to be known).
    pub fn end_of(&self, serial: u64) -> Option<u64> {
        let e = self.ends[(serial % ENDS as u64) as usize].load(Ordering::Acquire);
        (e != u64::MAX).then_some(e)
    }

    /// The highest absolute sample on each side since the last call (and forget it).
    pub fn take_peak(&self) -> [f32; 2] {
        [0, 1].map(|i| f32::from_bits(self.peak[i].swap(0, Ordering::AcqRel)))
    }

    /// Copy frames `[from, from + out.len() / 2)` (interleaved) into `out`; returns the first
    /// frame that is good (frames before it were overwritten while copying, or were never
    /// written, and are zero in `out`). `from + len` must not pass `written`.
    pub fn read(&self, from: u64, out: &mut [f32]) -> u64 {
        let frames = (out.len() / 2) as u64;
        let w1 = self.written();
        let end = (from + frames).min(w1);
        let lo = self.valid_from_at(w1).max(from);
        for f in from..from + frames {
            let k = ((f - from) * 2) as usize;
            if f < lo || f >= end {
                out[k] = 0.0;
                out[k + 1] = 0.0;
                continue;
            }
            let i = ((f % self.cap) * 2) as usize;
            out[k] = f32::from_bits(self.data[i].load(Ordering::Relaxed));
            out[k + 1] = f32::from_bits(self.data[i + 1].load(Ordering::Relaxed));
        }
        fence(Ordering::Acquire);
        let good = self.valid_from().max(from);
        for f in from..good.min(from + frames) {
            let k = ((f - from) * 2) as usize;
            out[k] = 0.0;
            out[k + 1] = 0.0;
        }
        good
    }

    /// The marks it still holds, oldest first.
    pub fn marks(&self) -> Vec<Mark> {
        let n1 = self.marks_n.load(Ordering::Acquire);
        let first = (n1 + 1).saturating_sub(MARKS as u64);
        let mut v: Vec<(u64, Mark)> = (first..n1)
            .map(|i| {
                let c = &self.marks[(i % MARKS as u64) as usize];
                let m = Mark {
                    frame: c.frame.load(Ordering::Relaxed),
                    secs: f64::from_bits(c.secs.load(Ordering::Relaxed)),
                    playing: c.playing.load(Ordering::Relaxed) != 0,
                };
                (i, m)
            })
            .collect();
        fence(Ordering::Acquire);
        let n2 = self.marks_n.load(Ordering::Acquire);
        let keep = (n2 + 1).saturating_sub(MARKS as u64);
        v.retain(|(i, _)| *i >= keep);
        v.into_iter().map(|(_, m)| m).collect()
    }

    /// Where on the song frame `f` was played (seconds), or `None`: played while stopped, or
    /// before the marks it holds.
    pub fn song_secs_at(&self, f: u64) -> Option<f64> {
        Self::secs_in(&self.marks(), f, self.rate)
    }

    /// [`Self::song_secs_at`] over marks already read.
    pub fn secs_in(marks: &[Mark], f: u64, rate: u32) -> Option<f64> {
        let m = marks.iter().rev().find(|m| m.frame <= f)?;
        m.playing
            .then(|| m.secs + (f - m.frame) as f64 / f64::from(rate.max(1)))
    }

    // ---- the audio thread's side (`super::strip_rec::Unit`) -----------------------------

    /// What the interface asked since the last block (and forget it).
    pub(crate) fn take_want(&self) -> u32 {
        self.want.swap(WANT_NONE, Ordering::AcqRel)
    }

    pub(crate) fn set_threshold(&self, linear: f32) {
        self.thr.store(linear.to_bits(), Ordering::Relaxed);
    }

    pub fn threshold(&self) -> f32 {
        f32::from_bits(self.thr.load(Ordering::Relaxed))
    }

    pub(crate) fn set_state(&self, s: RecState) {
        let v = match s {
            RecState::Idle => 0,
            RecState::Armed => 1,
            RecState::Recording => 2,
        };
        self.state.store(v, Ordering::Release);
    }

    pub(crate) fn begin_take(&self, at: u64) {
        let next = self.serial() + 1;
        self.ends[(next % ENDS as u64) as usize].store(u64::MAX, Ordering::Release);
        self.rec_start.store(at, Ordering::Release);
        self.serial.store(next, Ordering::Release);
    }

    pub(crate) fn end_take(&self, at: u64) {
        let s = self.serial();
        self.ends[(s % ENDS as u64) as usize].store(at, Ordering::Release);
    }

    pub(crate) fn mark(&self, frame: u64, secs: f64, playing: bool) {
        let n = self.marks_n.load(Ordering::Relaxed);
        let c = &self.marks[(n % MARKS as u64) as usize];
        c.frame.store(frame, Ordering::Relaxed);
        c.secs.store(secs.to_bits(), Ordering::Relaxed);
        c.playing.store(u32::from(playing), Ordering::Relaxed);
        self.marks_n.store(n + 1, Ordering::Release);
        // The marks' seqlock pairing (`publish`'s): a cell rewritten later is seen with
        // this count or a newer one, so `marks` drops it.
        fence(Ordering::Release);
    }

    /// Store frame `f`'s samples (not yet published).
    #[inline]
    pub(crate) fn put(&self, f: u64, l: f32, r: f32) {
        let i = ((f % self.cap) * 2) as usize;
        self.data[i].store(l.to_bits(), Ordering::Relaxed);
        self.data[i + 1].store(r.to_bits(), Ordering::Relaxed);
    }

    /// Publish every frame before `w`.
    ///
    /// The release fence after the store orders it before every sample written from here
    /// on: a reader that copies one of those later samples and passes its acquire fence
    /// (`read`) sees this `written` or a newer one, so it drops what was overwritten
    /// (module doc). A fence is no allocation, no lock, no wait (`rt_memory.rs`).
    #[inline]
    pub(crate) fn publish(&self, w: u64) {
        self.written.store(w, Ordering::Release);
        fence(Ordering::Release);
    }

    pub(crate) fn raise_peak(&self, l: f32, r: f32) {
        self.peak[0].fetch_max(l.abs().to_bits(), Ordering::AcqRel);
        self.peak[1].fetch_max(r.abs().to_bits(), Ordering::AcqRel);
    }

    /// A ring of `frames` for `asked` that keeps what `old` holds (as much of its newest as
    /// fits), its clock and its take — what a recorder whose length changed gets, so going
    /// from 5 to 10 minutes loses nothing. Off the audio thread. The old one's writer may
    /// still be running; what it writes after the copy is the new ring's loss.
    pub fn resized(old: &RecRing, frames: usize, asked: usize) -> RecRing {
        let new = RecRing::new(frames, old.rate, asked);
        let w = old.written();
        let from = old.valid_from_at(w).max(w.saturating_sub(new.cap - GUARD));
        let mut buf = vec![0.0f32; ((w - from) * 2) as usize];
        old.read(from, &mut buf);
        for (k, f) in (from..w).enumerate() {
            new.put(f, buf[k * 2], buf[k * 2 + 1]);
        }
        new.publish(w);
        for m in old.marks() {
            new.mark(m.frame, m.secs, m.playing);
        }
        new.rec_start
            .store(old.rec_start.load(Ordering::Acquire), Ordering::Release);
        for (n, o) in new.ends.iter().zip(&old.ends) {
            n.store(o.load(Ordering::Acquire), Ordering::Release);
        }
        new.serial.store(old.serial(), Ordering::Release);
        new.state
            .store(old.state.load(Ordering::Acquire), Ordering::Release);
        new.thr
            .store(old.thr.load(Ordering::Relaxed), Ordering::Relaxed);
        new
    }
}

/// The live engine's recorder memories, by recorder.
#[derive(Debug)]
pub struct RecStore {
    rings: HashMap<EffectId, Arc<RecRing>>,
    /// The most bytes every ring together may take (Settings ▸ Recording; `None`: no cap).
    cap_bytes: Option<u64>,
}

/// The default cap on every recorder's memory together: 2 GiB (ten recorders at five
/// minutes and 48 kHz take 1.1 GB).
pub const DEFAULT_CAP_BYTES: u64 = 2 << 30;

impl Default for RecStore {
    fn default() -> Self {
        RecStore {
            rings: HashMap::new(),
            cap_bytes: Some(DEFAULT_CAP_BYTES),
        }
    }
}

impl RecStore {
    /// The ring for `effect`, `frames` long (fewer when the cap would be passed; at least
    /// the short ring). A ring of another length keeps what the old one held.
    pub fn ring(&mut self, effect: EffectId, frames: usize, rate: u32) -> Arc<RecRing> {
        if let Some(r) = self.rings.get(&effect) {
            if r.asked() == frames && r.rate() == rate {
                return r.clone();
            }
        }
        let others: u64 = self
            .rings
            .iter()
            .filter(|(k, _)| **k != effect)
            .map(|(_, r)| r.bytes())
            .sum();
        let short = (SHORT_SECONDS * f64::from(rate)) as usize;
        let room = self
            .cap_bytes
            .map_or(u64::MAX, |c| c.saturating_sub(others) / 8);
        // Never more than asked; past the cap, still the short ring (or what was asked).
        let grant = (frames as u64).min(room.max(short as u64)) as usize;
        let ring = match self.rings.get(&effect) {
            Some(old) if old.rate() == rate => RecRing::resized(old, grant, frames),
            _ => RecRing::new(grant, rate, frames),
        };
        let ring = Arc::new(ring);
        self.rings.insert(effect, ring.clone());
        ring
    }

    /// The ring a recorder holds, if the live engine made one.
    pub fn get(&self, effect: EffectId) -> Option<Arc<RecRing>> {
        self.rings.get(&effect).cloned()
    }

    /// Every ring, by recorder.
    pub fn all(&self) -> impl Iterator<Item = (EffectId, &Arc<RecRing>)> {
        self.rings.iter().map(|(k, v)| (*k, v))
    }

    /// The bytes every ring takes.
    pub fn bytes(&self) -> u64 {
        self.rings.values().map(|r| r.bytes()).sum()
    }

    pub fn cap_bytes(&self) -> Option<u64> {
        self.cap_bytes
    }

    /// Settings ▸ Cache's cap (a ring already made keeps its length until it is asked
    /// for again).
    pub fn set_cap_bytes(&mut self, cap: Option<u64>) {
        self.cap_bytes = cap;
    }

    /// Let go of the rings of recorders no longer in the project (`keep` says which are).
    pub fn retain(&mut self, keep: impl Fn(EffectId) -> bool) {
        self.rings.retain(|k, _| keep(*k));
    }

    /// Another project: every ring goes (ADR 0149).
    pub fn forget(&mut self) {
        self.rings.clear();
    }
}
