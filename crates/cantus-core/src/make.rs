//! **Made clips** (round 46, ADR 0180, schema 100): an audio clip that plays a render of a
//! generator's settings over a window of its source — a riser, a reverse swell, a
//! downlifter, a reverse, a tape stop, a stutter build — the source and the settings kept,
//! so it stays editable for ever. The engine's `MakeService` renders it off the audio thread
//! (`cantus_engine::make`); the DSP is `cantus_dsp::riser` and `cantus_dsp::makes`.
//!
//! A made clip is audio: its render's frame 0 is its content's first frame and it plays at
//! its natural speed, as an unwarped clip plays its file — so split, trim, slip, fades and
//! loops work on it as on any audio clip. A tempo change does not render it again; *Aim
//! again* (the panel) makes it for the tempo where it lies now.
//!
//! The defaults (the owner kept ADR 0180's answers on 2026-12-07; his ear on the listening page
//! may still move them) are each one constant or one row of a kind's presets.

use crate::time::Ticks;
use serde::{Deserialize, Serialize};

#[path = "make_kinds.rs"]
mod kinds;
pub use kinds::*;

/// Bumped when a render of the same settings would come out different: a cached render of
/// another version is made again.
pub const MAKE_VERSION: u32 = 2;

/// A new riser's length, bars (ADR 0180 Q2: the owner's C2, 2026-12-07).
pub const DEFAULT_BARS: u32 = 2;
/// Where *Make…* aims a new riser (Q3: the owner's C3, 2026-12-07).
pub const DEFAULT_AIM: Aim = Aim::Section;
/// The longest made clip, seconds.
pub const MAX_SECONDS: f64 = 120.0;

/// A made clip's generator and what it reads.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Make {
    pub kind: MakeKind,
    /// The source frames it reads, `[first, end)`, at the source's own rate.
    pub from: (i64, i64),
    /// The render's length, seconds.
    pub seconds: f64,
    /// A beat where it was made, seconds (the delay's note and the silence count in it).
    pub beat_s: f64,
}

impl Make {
    pub fn is_valid(&self) -> bool {
        self.from.0 >= 0
            && self.from.1 > self.from.0
            && self.seconds.is_finite()
            && self.seconds > 0.0
            && self.seconds <= MAX_SECONDS
            && self.beat_s.is_finite()
            && self.beat_s > 0.0
            && self.kind.is_valid()
    }

    /// The render's frames at `rate`.
    pub fn frames(&self, rate: u32) -> usize {
        (self.seconds * f64::from(rate)).round() as usize
    }

    /// The window's length, seconds, at the source's `rate`.
    pub fn window_s(&self, rate: u32) -> f64 {
        (self.from.1 - self.from.0) as f64 / f64::from(rate.max(1))
    }

    /// The length a window-long kind renders (a reverse, a tape stop: the window; a swell:
    /// its tail and, with the note, the window); `None` for a kind measured in bars.
    pub fn natural_seconds(&self, source_rate: u32) -> Option<f64> {
        let w = self.window_s(source_rate);
        match &self.kind {
            MakeKind::Reverse | MakeKind::TapeStop(_) => Some(w),
            MakeKind::Swell(s) => Some(s.beats * self.beat_s + if s.with_note { w } else { 0.0 }),
            _ => None,
        }
    }
}

/// Where a new riser ends (Q3).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Aim {
    /// The next section's start (else the next marker, else the playhead).
    Section,
    Marker,
    Playhead,
}

/// Where a riser made from a selection ending at `after` ends: the first section start
/// (or marker, or the playhead) at or after it, by `aim`, falling through in that order;
/// `None` when none is after it.
pub fn aim_end(p: &crate::Project, after: Ticks, playhead: Ticks, aim: Aim) -> Option<Ticks> {
    let section = p
        .sections
        .iter()
        .map(|s| s.start)
        .filter(|t| *t >= after)
        .min();
    let marker = p
        .markers
        .iter()
        .map(|m| m.tick)
        .filter(|t| *t >= after)
        .min();
    let head = (playhead >= after).then_some(playhead);
    match aim {
        Aim::Section => section.or(marker).or(head),
        Aim::Marker => marker.or(section).or(head),
        Aim::Playhead => head.or(section).or(marker),
    }
}

/// A preset: its name's key, its length in bars (the kinds measured in bars) and what it
/// makes (the owner's ear decides the values).
#[derive(Debug)]
pub struct Preset {
    pub key: &'static str,
    pub bars: u32,
    pub make: fn() -> MakeKind,
}

/// The riser's presets, *Classic* first (the default); `Kind::Riser.presets()` is this.
pub const PRESETS: &[Preset] = RISER_PRESETS;

/// A user's preset (*Save…*, stored per kind by the interface): a name and what it makes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct UserPreset {
    pub name: String,
    pub bars: u32,
    pub make: MakeKind,
}
