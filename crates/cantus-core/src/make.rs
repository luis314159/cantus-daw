//! **Made clips** (round 46, ADR 0180, schema 100): an audio clip that plays a render of a
//! generator's settings over a window of its source — a riser, a downlifter — the source and
//! the settings kept, so it stays editable for ever. The engine's `MakeService` renders it
//! off the audio thread (`cantus_engine::make`); the DSP is `cantus_dsp::riser`.
//!
//! A made clip is audio: its render's frame 0 is its content's first frame and it plays at
//! its natural speed, as an unwarped clip plays its file — so split, trim, slip, fades and
//! loops work on it as on any audio clip. A tempo change does not render it again; *Aim
//! again* (the panel) makes it for the tempo where it lies now.
//!
//! The provisional defaults (the owner's answers to ADR 0180's questions may change them)
//! are each one constant or one row of [`PRESETS`].

use crate::time::Ticks;
use serde::{Deserialize, Serialize};

/// Bumped when a render of the same settings would come out different: a cached render of
/// another version is made again.
pub const MAKE_VERSION: u32 = 1;

/// A new riser's length, bars (ADR 0180 Q2: provisional).
pub const DEFAULT_BARS: u32 = 2;
/// Where *Make…* aims a new riser (Q3: provisional).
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

/// What a made clip makes. Reverse swell, reverse, tape stop and stutter are BACKLOG §6m
/// item 47's next generators: each a variant here when it is built.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MakeKind {
    Riser(RiserSettings),
    /// The riser's mirror: the pitch falls, the filter closes, the space and level fade.
    Downlifter(RiserSettings),
}

impl MakeKind {
    pub fn label_key(&self) -> &'static str {
        match self {
            MakeKind::Riser(_) => "make.kind.riser",
            MakeKind::Downlifter(_) => "make.kind.downlifter",
        }
    }

    pub fn riser(&self) -> &RiserSettings {
        match self {
            MakeKind::Riser(r) | MakeKind::Downlifter(r) => r,
        }
    }

    pub fn riser_mut(&mut self) -> &mut RiserSettings {
        match self {
            MakeKind::Riser(r) | MakeKind::Downlifter(r) => r,
        }
    }
}

/// How the pitch moves (Q5).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum MakeVoice {
    /// Pitch and speed together (the classic riser).
    #[default]
    Tape,
    /// The formants and the timing kept (a sung line).
    Voice,
}

/// A riser's (or a downlifter's) settings. Defaults: ADR 0180 Q2, provisional.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RiserSettings {
    pub semitones: f32,
    pub tension: f32,
    pub voice: MakeVoice,
    pub filter_from_hz: f32,
    pub filter_to_hz: f32,
    pub resonance: f32,
    pub reverb: f32,
    pub delay: f32,
    pub delay_beats: f64,
    pub feedback: f32,
    pub width: f32,
    pub level_from_db: f32,
    pub silence_beats: f64,
}

impl Default for RiserSettings {
    fn default() -> Self {
        RiserSettings {
            semitones: 12.0,
            tension: 0.6,
            voice: MakeVoice::Tape,
            filter_from_hz: 250.0,
            filter_to_hz: cantus_dsp::riser::OPEN_HZ,
            resonance: 0.15,
            reverb: 0.4,
            delay: 0.25,
            delay_beats: 0.5,
            feedback: 0.45,
            width: 1.5,
            level_from_db: -12.0,
            silence_beats: 0.0,
        }
    }
}

impl RiserSettings {
    /// Every value in its range (a command refuses anything else).
    pub fn is_valid(&self) -> bool {
        let f = |v: f32, lo: f32, hi: f32| v.is_finite() && (lo..=hi).contains(&v);
        f(
            self.semitones,
            -cantus_dsp::riser::MAX_SEMITONES,
            cantus_dsp::riser::MAX_SEMITONES,
        ) && f(self.tension, -1.0, 1.0)
            && f(self.filter_from_hz, 20.0, cantus_dsp::riser::OPEN_HZ)
            && f(self.filter_to_hz, 20.0, cantus_dsp::riser::OPEN_HZ)
            && f(self.resonance, 0.0, 0.9)
            && f(self.reverb, 0.0, 1.0)
            && f(self.delay, 0.0, 1.0)
            && self.delay_beats.is_finite()
            && (1.0 / 64.0..=4.0).contains(&self.delay_beats)
            && f(self.feedback, 0.0, 0.9)
            && f(self.width, 0.0, 2.0)
            && f(self.level_from_db, -48.0, 0.0)
            && self.silence_beats.is_finite()
            && (0.0..=4.0).contains(&self.silence_beats)
    }

    /// The DSP's settings (`fall` for a downlifter).
    pub fn dsp(&self, fall: bool) -> cantus_dsp::riser::Riser {
        cantus_dsp::riser::Riser {
            semitones: self.semitones,
            tension: self.tension,
            voice: match self.voice {
                MakeVoice::Tape => cantus_dsp::riser::Voice::Tape,
                MakeVoice::Voice => cantus_dsp::riser::Voice::Formants,
            },
            filter_from_hz: self.filter_from_hz,
            filter_to_hz: self.filter_to_hz,
            resonance: self.resonance,
            reverb: self.reverb,
            delay: self.delay,
            delay_beats: self.delay_beats,
            feedback: self.feedback,
            width: self.width,
            level_from_db: self.level_from_db,
            silence_beats: self.silence_beats,
            fall,
        }
    }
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
            && self.kind.riser().is_valid()
    }

    /// The render's frames at `rate`.
    pub fn frames(&self, rate: u32) -> usize {
        (self.seconds * f64::from(rate)).round() as usize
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

/// A preset: its name's key and its settings (the owner's ear decides the values).
#[derive(Debug)]
pub struct Preset {
    pub key: &'static str,
    pub bars: u32,
    pub settings: fn() -> RiserSettings,
}

/// The riser's presets, *Classic* first (the default).
pub const PRESETS: [Preset; 5] = [
    Preset {
        key: "make.preset.classic",
        bars: 2,
        settings: RiserSettings::default,
    },
    Preset {
        key: "make.preset.vocal_lift",
        bars: 1,
        settings: || RiserSettings {
            semitones: 7.0,
            tension: 0.3,
            voice: MakeVoice::Voice,
            reverb: 0.3,
            delay: 0.2,
            ..RiserSettings::default()
        },
    },
    Preset {
        key: "make.preset.pre_drop",
        bars: 2,
        settings: || RiserSettings {
            silence_beats: 1.0,
            ..RiserSettings::default()
        },
    },
    Preset {
        key: "make.preset.wash",
        bars: 4,
        settings: || RiserSettings {
            reverb: 0.7,
            delay: 0.35,
            width: 1.8,
            tension: 0.8,
            ..RiserSettings::default()
        },
    },
    Preset {
        key: "make.preset.tight",
        bars: 1,
        settings: || RiserSettings {
            reverb: 0.0,
            delay: 0.0,
            width: 1.0,
            filter_from_hz: 600.0,
            ..RiserSettings::default()
        },
    },
];
