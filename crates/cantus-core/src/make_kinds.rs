//! The made clips' kinds, their settings and their presets (ADR 0180 §4, §6) — `make.rs`'s
//! half that grows with each generator. The tabs' order is [`Kind::ALL`]'s.

use serde::{Deserialize, Serialize};

/// What a made clip makes.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum MakeKind {
    Riser(RiserSettings),
    /// The riser's mirror: the pitch falls, the filter closes, the space and level fade.
    Downlifter(RiserSettings),
    /// The reverse reverb swell: the tail before the note, the note dry.
    Swell(SwellSettings),
    /// The window backwards.
    Reverse,
    /// The window played, then slowed to a stop over its last beats.
    TapeStop(TapeStopSettings),
    /// The window's first slice repeated, faster and faster.
    Stutter(StutterSettings),
}

/// A kind, without its settings: the panel's tabs, in the mock-up's order.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Kind {
    Riser,
    Swell,
    Downlifter,
    Reverse,
    TapeStop,
    Stutter,
}

/// How a kind's length is set.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Length {
    /// In bars, aimed to end on a target (riser, downlifter, stutter).
    Bars,
    /// The window's own (reverse, tape stop) or the swell's tail and the window.
    Window,
}

impl Kind {
    pub const ALL: [Kind; 6] = [
        Kind::Riser,
        Kind::Swell,
        Kind::Downlifter,
        Kind::Reverse,
        Kind::TapeStop,
        Kind::Stutter,
    ];

    pub fn label_key(self) -> &'static str {
        match self {
            Kind::Riser => "make.kind.riser",
            Kind::Swell => "make.kind.swell",
            Kind::Downlifter => "make.kind.downlifter",
            Kind::Reverse => "make.kind.reverse",
            Kind::TapeStop => "make.kind.tape_stop",
            Kind::Stutter => "make.kind.stutter",
        }
    }

    /// The file name a user's presets of this kind are kept under.
    pub fn id(self) -> &'static str {
        match self {
            Kind::Riser => "riser",
            Kind::Swell => "swell",
            Kind::Downlifter => "downlifter",
            Kind::Reverse => "reverse",
            Kind::TapeStop => "tape_stop",
            Kind::Stutter => "stutter",
        }
    }

    pub fn presets(self) -> &'static [super::Preset] {
        match self {
            Kind::Riser => RISER_PRESETS,
            Kind::Swell => SWELL_PRESETS,
            Kind::Downlifter => DOWNLIFTER_PRESETS,
            Kind::Reverse => REVERSE_PRESETS,
            Kind::TapeStop => TAPE_STOP_PRESETS,
            Kind::Stutter => STUTTER_PRESETS,
        }
    }

    pub fn length(self) -> Length {
        match self {
            Kind::Riser | Kind::Downlifter | Kind::Stutter => Length::Bars,
            _ => Length::Window,
        }
    }

    /// The kind's default (its first preset).
    pub fn default_make(self) -> MakeKind {
        (self.presets()[0].make)()
    }
}

impl MakeKind {
    pub fn kind(&self) -> Kind {
        match self {
            MakeKind::Riser(_) => Kind::Riser,
            MakeKind::Downlifter(_) => Kind::Downlifter,
            MakeKind::Swell(_) => Kind::Swell,
            MakeKind::Reverse => Kind::Reverse,
            MakeKind::TapeStop(_) => Kind::TapeStop,
            MakeKind::Stutter(_) => Kind::Stutter,
        }
    }

    pub fn label_key(&self) -> &'static str {
        self.kind().label_key()
    }

    /// A riser's or a downlifter's settings.
    pub fn riser(&self) -> Option<&RiserSettings> {
        match self {
            MakeKind::Riser(r) | MakeKind::Downlifter(r) => Some(r),
            _ => None,
        }
    }

    pub fn riser_mut(&mut self) -> Option<&mut RiserSettings> {
        match self {
            MakeKind::Riser(r) | MakeKind::Downlifter(r) => Some(r),
            _ => None,
        }
    }

    pub fn is_valid(&self) -> bool {
        match self {
            MakeKind::Riser(r) | MakeKind::Downlifter(r) => r.is_valid(),
            MakeKind::Swell(s) => s.is_valid(),
            MakeKind::Reverse => true,
            MakeKind::TapeStop(t) => t.is_valid(),
            MakeKind::Stutter(s) => s.is_valid(),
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

/// A riser's (or a downlifter's) settings. Defaults: ADR 0180 Q2, kept by the owner
/// (2026-12-07) until his ear says otherwise.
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

fn ok(v: f32, lo: f32, hi: f32) -> bool {
    v.is_finite() && (lo..=hi).contains(&v)
}

fn ok64(v: f64, lo: f64, hi: f64) -> bool {
    v.is_finite() && (lo..=hi).contains(&v)
}

/// The reverse swell's settings (provisional).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SwellSettings {
    /// The tail before the note, beats.
    pub beats: f64,
    pub size: f32,
    pub damping: f32,
    pub level_db: f32,
    pub with_note: bool,
}

impl Default for SwellSettings {
    fn default() -> Self {
        SwellSettings {
            beats: 2.0,
            size: 0.85,
            damping: 0.35,
            level_db: 0.0,
            with_note: true,
        }
    }
}

impl SwellSettings {
    pub fn is_valid(&self) -> bool {
        ok64(self.beats, 0.25, 16.0)
            && ok(self.size, 0.0, 1.0)
            && ok(self.damping, 0.0, 1.0)
            && ok(self.level_db, -24.0, 12.0)
    }

    pub fn dsp(&self) -> cantus_dsp::makes::Swell {
        cantus_dsp::makes::Swell {
            beats: self.beats,
            size: self.size,
            damping: self.damping,
            level_db: self.level_db,
            with_note: self.with_note,
        }
    }
}

/// The tape stop's settings (provisional).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct TapeStopSettings {
    /// The stop's length at the window's end, beats.
    pub beats: f64,
    /// The pitch at the stop, semitones.
    pub depth: f32,
    pub tension: f32,
}

impl Default for TapeStopSettings {
    fn default() -> Self {
        TapeStopSettings {
            beats: 1.0,
            depth: -36.0,
            tension: 0.0,
        }
    }
}

impl TapeStopSettings {
    pub fn is_valid(&self) -> bool {
        ok64(self.beats, 0.0, 16.0) && ok(self.depth, -60.0, -1.0) && ok(self.tension, -1.0, 1.0)
    }

    pub fn dsp(&self) -> cantus_dsp::makes::TapeStop {
        cantus_dsp::makes::TapeStop {
            beats: self.beats,
            depth: self.depth,
            tension: self.tension,
        }
    }
}

/// The stutter build's settings (provisional).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct StutterSettings {
    /// The first step, beats (1: quarters).
    pub start_beats: f64,
    /// How many rates, each twice the one before.
    pub steps: u8,
    pub gate: f32,
    pub level_from_db: f32,
}

impl Default for StutterSettings {
    fn default() -> Self {
        StutterSettings {
            start_beats: 1.0,
            steps: 4,
            gate: 0.85,
            level_from_db: 0.0,
        }
    }
}

impl StutterSettings {
    pub fn is_valid(&self) -> bool {
        ok64(self.start_beats, 1.0 / 16.0, 4.0)
            && (1..=6).contains(&self.steps)
            && ok(self.gate, 0.05, 1.0)
            && ok(self.level_from_db, -48.0, 0.0)
    }

    pub fn dsp(&self) -> cantus_dsp::makes::Stutter {
        cantus_dsp::makes::Stutter {
            start_beats: self.start_beats,
            steps: self.steps,
            gate: self.gate,
            level_from_db: self.level_from_db,
        }
    }
}

use super::Preset;

/// The riser's presets, *Classic* first (the default).
pub const RISER_PRESETS: &[Preset] = &[
    Preset {
        key: "make.preset.classic",
        bars: 2,
        make: || MakeKind::Riser(RiserSettings::default()),
    },
    Preset {
        key: "make.preset.vocal_lift",
        bars: 1,
        make: || {
            MakeKind::Riser(RiserSettings {
                semitones: 7.0,
                tension: 0.3,
                voice: MakeVoice::Voice,
                reverb: 0.3,
                delay: 0.2,
                ..RiserSettings::default()
            })
        },
    },
    Preset {
        key: "make.preset.pre_drop",
        bars: 2,
        make: || {
            MakeKind::Riser(RiserSettings {
                silence_beats: 1.0,
                ..RiserSettings::default()
            })
        },
    },
    Preset {
        key: "make.preset.wash",
        bars: 4,
        make: || {
            MakeKind::Riser(RiserSettings {
                reverb: 0.7,
                delay: 0.35,
                width: 1.8,
                tension: 0.8,
                ..RiserSettings::default()
            })
        },
    },
    Preset {
        key: "make.preset.tight",
        bars: 1,
        make: || {
            MakeKind::Riser(RiserSettings {
                reverb: 0.0,
                delay: 0.0,
                width: 1.0,
                filter_from_hz: 600.0,
                ..RiserSettings::default()
            })
        },
    },
];

pub const DOWNLIFTER_PRESETS: &[Preset] = &[
    Preset {
        key: "make.preset.down_classic",
        bars: 2,
        make: || MakeKind::Downlifter(RiserSettings::default()),
    },
    Preset {
        key: "make.preset.down_drop",
        bars: 1,
        make: || {
            MakeKind::Downlifter(RiserSettings {
                semitones: 24.0,
                tension: -0.4,
                reverb: 0.5,
                ..RiserSettings::default()
            })
        },
    },
];

pub const SWELL_PRESETS: &[Preset] = &[
    Preset {
        key: "make.preset.swell_classic",
        bars: 1,
        make: || MakeKind::Swell(SwellSettings::default()),
    },
    Preset {
        key: "make.preset.swell_long",
        bars: 1,
        make: || {
            MakeKind::Swell(SwellSettings {
                beats: 4.0,
                size: 0.95,
                ..SwellSettings::default()
            })
        },
    },
    Preset {
        key: "make.preset.swell_alone",
        bars: 1,
        make: || {
            MakeKind::Swell(SwellSettings {
                with_note: false,
                ..SwellSettings::default()
            })
        },
    },
];

pub const REVERSE_PRESETS: &[Preset] = &[Preset {
    key: "make.preset.reverse",
    bars: 1,
    make: || MakeKind::Reverse,
}];

pub const TAPE_STOP_PRESETS: &[Preset] = &[
    Preset {
        key: "make.preset.stop_beat",
        bars: 1,
        make: || MakeKind::TapeStop(TapeStopSettings::default()),
    },
    Preset {
        key: "make.preset.stop_half",
        bars: 1,
        make: || {
            MakeKind::TapeStop(TapeStopSettings {
                beats: 2.0,
                ..TapeStopSettings::default()
            })
        },
    },
    Preset {
        key: "make.preset.stop_bar",
        bars: 1,
        make: || {
            MakeKind::TapeStop(TapeStopSettings {
                beats: 4.0,
                depth: -48.0,
                tension: 0.4,
            })
        },
    },
];

pub const STUTTER_PRESETS: &[Preset] = &[
    Preset {
        key: "make.preset.stutter_bar",
        bars: 1,
        make: || MakeKind::Stutter(StutterSettings::default()),
    },
    Preset {
        key: "make.preset.stutter_two",
        bars: 2,
        make: || {
            MakeKind::Stutter(StutterSettings {
                steps: 5,
                level_from_db: -9.0,
                ..StutterSettings::default()
            })
        },
    },
    Preset {
        key: "make.preset.stutter_gate",
        bars: 1,
        make: || {
            MakeKind::Stutter(StutterSettings {
                start_beats: 0.5,
                steps: 3,
                gate: 0.5,
                ..StutterSettings::default()
            })
        },
    },
];
