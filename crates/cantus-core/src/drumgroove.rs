//! The drum groove library (round 46, ADR 0178; BACKLOG §6n items 49–50): patterns a
//! drummer plays — a verse, a chorus, a fill — written once, **kit-independent**, and laid
//! on any drum track at the song's tempo.
//!
//! Not to be confused with [`crate::groove`] (ADR 0069), a **timing feel** applied to a
//! clip. This module's [`DrumGroove`] is the notes themselves.
//!
//! **Rows are roles, not keys.** A hit names a [`Role`] — the kick, the snare's centre,
//! its rimshot or cross-stick, the hi-hat closed, half-open, open or by the foot, the toms
//! by height, the cymbals, a few hand percussions. Placement maps each role to the target
//! track's key through a [`crate::drumgroove_kit::KitMap`] (Tympanum's pieces and
//! articulations, General MIDI, the track's own drum names).
//!
//! **A hit keeps its grid place and its feel apart**: [`Hit::at`] is where it sits on the
//! written grid, [`Hit::shift`] how many ticks early or late the drummer plays it (swing,
//! a laid-back snare, a human hand). What sounds is [`Hit::time`]. *Vary* and the
//! validator read the grid; placement plays the time.
//!
//! The text format a person reads and diffs is [`crate::drumgroove_text`]; the built-in
//! library and its lookups are [`crate::drumgroove_lib`]; the four-limb validator is
//! [`crate::drumgroove_check`].

use crate::time::{Ticks, TimeSignature};
use serde::{Deserialize, Serialize};
use std::fmt;

/// What a hit strikes, independent of any kit. Stable forever once shipped: its
/// [`Role::id`] is what the text format and saved grooves write.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Role {
    Kick,
    Snare,
    /// A rimshot: the stick on the head and the rim at once.
    SnareRim,
    /// A cross-stick (side-stick): the stick laid on the head, its shaft on the rim.
    SnareCross,
    /// A flam: a soft grace by one hand just before the main stroke by the other.
    SnareFlam,
    /// A drag (ruff): two soft graces before the main stroke.
    SnareDrag,
    /// A buzz (press) stroke.
    SnareBuzz,
    HatClosed,
    /// The hi-hat half open: the sizzling "wash" of rock choruses.
    HatHalf,
    HatOpen,
    /// The hi-hat closed by the foot (the "chick").
    HatPedal,
    /// The foot opening and closing the plates so they clash and ring.
    HatSplash,
    /// The toms by height: 1 the highest rack tom … 4 the lowest floor tom.
    Tom1,
    Tom2,
    Tom3,
    Tom4,
    Crash,
    Crash2,
    Splash,
    China,
    /// The ride's bow (the time-keeping stroke).
    Ride,
    RideBell,
    /// The ride crashed on its edge.
    RideCrash,
    Clap,
    Cowbell,
    Tambourine,
    Shaker,
    /// A scraper: the güiro, Colombian cumbia's guacharaca.
    Guiro,
    CongaHigh,
    CongaLow,
    BongoHigh,
    BongoLow,
    TimbaleHigh,
    TimbaleLow,
    AgogoHigh,
    AgogoLow,
    Claves,
}

/// The piece a role belongs to: what the drum grid's grouped rows and the limb rules read.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum RolePiece {
    Kick,
    Snare,
    HiHat,
    Tom,
    Crash,
    Ride,
    Percussion,
}

/// One of a drummer's four limbs.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Limb {
    LeftHand,
    RightHand,
    LeftFoot,
    RightFoot,
}

impl Role {
    /// Every role, in the order the browser and the grid list them (top of a kit first).
    pub const ALL: [Role; 37] = [
        Role::Crash,
        Role::Crash2,
        Role::Splash,
        Role::China,
        Role::Ride,
        Role::RideBell,
        Role::RideCrash,
        Role::HatOpen,
        Role::HatHalf,
        Role::HatClosed,
        Role::HatPedal,
        Role::HatSplash,
        Role::Tom1,
        Role::Tom2,
        Role::Tom3,
        Role::Tom4,
        Role::Snare,
        Role::SnareRim,
        Role::SnareCross,
        Role::SnareFlam,
        Role::SnareDrag,
        Role::SnareBuzz,
        Role::Clap,
        Role::Kick,
        Role::Cowbell,
        Role::Tambourine,
        Role::Shaker,
        Role::Guiro,
        Role::CongaHigh,
        Role::CongaLow,
        Role::BongoHigh,
        Role::BongoLow,
        Role::TimbaleHigh,
        Role::TimbaleLow,
        Role::AgogoHigh,
        Role::AgogoLow,
        Role::Claves,
    ];

    /// Its stable id in the text format and in saved grooves (`snare.rim`, `hat.open`).
    pub fn id(self) -> &'static str {
        match self {
            Role::Kick => "kick",
            Role::Snare => "snare",
            Role::SnareRim => "snare.rim",
            Role::SnareCross => "snare.cross",
            Role::SnareFlam => "snare.flam",
            Role::SnareDrag => "snare.drag",
            Role::SnareBuzz => "snare.buzz",
            Role::HatClosed => "hat",
            Role::HatHalf => "hat.half",
            Role::HatOpen => "hat.open",
            Role::HatPedal => "hat.pedal",
            Role::HatSplash => "hat.splash",
            Role::Tom1 => "tom1",
            Role::Tom2 => "tom2",
            Role::Tom3 => "tom3",
            Role::Tom4 => "tom4",
            Role::Crash => "crash",
            Role::Crash2 => "crash2",
            Role::Splash => "splash",
            Role::China => "china",
            Role::Ride => "ride",
            Role::RideBell => "ride.bell",
            Role::RideCrash => "ride.crash",
            Role::Clap => "clap",
            Role::Cowbell => "cowbell",
            Role::Tambourine => "tambourine",
            Role::Shaker => "shaker",
            Role::Guiro => "guiro",
            Role::CongaHigh => "conga.high",
            Role::CongaLow => "conga.low",
            Role::BongoHigh => "bongo.high",
            Role::BongoLow => "bongo.low",
            Role::TimbaleHigh => "timbale.high",
            Role::TimbaleLow => "timbale.low",
            Role::AgogoHigh => "agogo.high",
            Role::AgogoLow => "agogo.low",
            Role::Claves => "claves",
        }
    }

    /// The role an id names.
    pub fn from_id(id: &str) -> Option<Role> {
        Role::ALL.iter().copied().find(|r| r.id() == id)
    }

    /// Its locale key (`grooves.role.<id>`, dots as underscores).
    pub fn label_key(self) -> String {
        format!("grooves.role.{}", self.id().replace('.', "_"))
    }

    pub fn piece(self) -> RolePiece {
        use Role::*;
        match self {
            Kick => RolePiece::Kick,
            Snare | SnareRim | SnareCross | SnareFlam | SnareDrag | SnareBuzz => RolePiece::Snare,
            HatClosed | HatHalf | HatOpen | HatPedal | HatSplash => RolePiece::HiHat,
            Tom1 | Tom2 | Tom3 | Tom4 => RolePiece::Tom,
            Crash | Crash2 | Splash | China => RolePiece::Crash,
            Ride | RideBell | RideCrash => RolePiece::Ride,
            _ => RolePiece::Percussion,
        }
    }

    /// Whether a foot plays it (the kick; the hi-hat's pedal and foot splash).
    pub fn is_foot(self) -> bool {
        matches!(self, Role::Kick | Role::HatPedal | Role::HatSplash)
    }

    /// Whether it takes both hands at once (a flam's or drag's grace by the other hand, a
    /// buzz roll).
    pub fn is_two_handed(self) -> bool {
        matches!(self, Role::SnareFlam | Role::SnareDrag | Role::SnareBuzz)
    }

    /// The limbs that may play it. `double_kick`: the groove is written for two bass-drum
    /// pedals (its tag `double-kick`), so the left foot plays kicks too.
    pub fn limbs(self, double_kick: bool) -> &'static [Limb] {
        match self {
            Role::Kick if double_kick => &[Limb::RightFoot, Limb::LeftFoot],
            Role::Kick => &[Limb::RightFoot],
            Role::HatPedal | Role::HatSplash => &[Limb::LeftFoot],
            _ => &[Limb::RightHand, Limb::LeftHand],
        }
    }

    /// Its key in General MIDI's drum map (GM2 for the shaker): the fallback for every kit
    /// and the map a `.mid` is read back through.
    pub fn gm_key(self) -> u8 {
        use Role::*;
        match self {
            Kick => 36,
            Snare => 38,
            SnareRim => 40,
            SnareCross => 37,
            SnareFlam | SnareDrag | SnareBuzz => 38,
            HatClosed => 42,
            HatHalf | HatOpen => 46,
            HatPedal | HatSplash => 44,
            Tom1 => 48,
            Tom2 => 45,
            Tom3 => 43,
            Tom4 => 41,
            Crash => 49,
            Crash2 => 57,
            Splash => 55,
            China => 52,
            Ride => 51,
            RideBell => 53,
            RideCrash => 59,
            Clap => 39,
            Cowbell => 56,
            Tambourine => 54,
            Shaker => 82,
            Guiro => 73,
            CongaHigh => 63,
            CongaLow => 64,
            BongoHigh => 60,
            BongoLow => 61,
            TimbaleHigh => 65,
            TimbaleLow => 66,
            AgogoHigh => 67,
            AgogoLow => 68,
            Claves => 75,
        }
    }
}

impl fmt::Display for Role {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.id())
    }
}

impl Serialize for Role {
    fn serialize<S: serde::Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(self.id())
    }
}

impl<'de> Deserialize<'de> for Role {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Role, D::Error> {
        let s = String::deserialize(d)?;
        Role::from_id(&s).ok_or_else(|| serde::de::Error::custom(format!("no drum role {s:?}")))
    }
}

/// One stroke of a groove.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Hit {
    /// Where it is written, from the groove's start (on its grid: a 16th, a triplet …).
    pub at: Ticks,
    /// How many ticks late (negative: early) it is played: the feel.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub shift: i16,
    /// 1 … 127.
    pub velocity: u8,
    pub role: Role,
}

fn is_zero(v: &i16) -> bool {
    *v == 0
}

impl Hit {
    /// When it sounds: its grid place and its feel.
    pub fn time(&self) -> Ticks {
        Ticks(self.at.0 + self.shift as i64)
    }
}

/// The part of a song a groove is for.
#[derive(Copy, Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum SectionKind {
    Intro,
    Verse,
    PreChorus,
    Chorus,
    Bridge,
    /// A fill: shorter than a phrase, leading into the next downbeat.
    Fill,
    Ending,
}

impl SectionKind {
    pub const ALL: [SectionKind; 7] = [
        SectionKind::Intro,
        SectionKind::Verse,
        SectionKind::PreChorus,
        SectionKind::Chorus,
        SectionKind::Bridge,
        SectionKind::Fill,
        SectionKind::Ending,
    ];

    /// Its id in the text format (`pre-chorus`).
    pub fn id(self) -> &'static str {
        match self {
            SectionKind::Intro => "intro",
            SectionKind::Verse => "verse",
            SectionKind::PreChorus => "pre-chorus",
            SectionKind::Chorus => "chorus",
            SectionKind::Bridge => "bridge",
            SectionKind::Fill => "fill",
            SectionKind::Ending => "ending",
        }
    }

    pub fn from_id(id: &str) -> Option<SectionKind> {
        SectionKind::ALL.iter().copied().find(|k| k.id() == id)
    }

    /// Its locale key (`grooves.kind.pre_chorus`).
    pub fn label_key(self) -> String {
        format!("grooves.kind.{}", self.id().replace('-', "_"))
    }

    /// The kind a song section's name suggests, in English or Spanish ("Verse 2", «Coro»,
    /// «Estribillo», "Outro"); `None` when the name says nothing a drummer would read.
    /// Song blocks (ADR 0179) start from it; the user can always pick another.
    pub fn from_section_name(name: &str) -> Option<SectionKind> {
        let n = name.trim().to_lowercase();
        let has = |words: &[&str]| words.iter().any(|w| n.starts_with(w));
        // Pre-chorus before chorus: "pre-chorus" does not start with "chorus", but
        // «precoro» must not read as «coro» either.
        if has(&[
            "pre-chorus",
            "prechorus",
            "pre chorus",
            "pre-coro",
            "precoro",
            "pre coro",
            "pre-estribillo",
            "preestribillo",
            "build",
        ]) {
            Some(SectionKind::PreChorus)
        } else if has(&["intro", "introducción", "introduccion"]) {
            Some(SectionKind::Intro)
        } else if has(&["verse", "verso", "estrofa"]) {
            Some(SectionKind::Verse)
        } else if has(&["chorus", "coro", "estribillo", "hook", "drop"]) {
            Some(SectionKind::Chorus)
        } else if has(&[
            "bridge",
            "puente",
            "breakdown",
            "interlude",
            "interludio",
            "solo",
        ]) {
            Some(SectionKind::Bridge)
        } else if has(&["fill", "relleno", "redoble"]) {
            Some(SectionKind::Fill)
        } else if has(&["outro", "ending", "end", "final", "coda", "cierre"]) {
            Some(SectionKind::Ending)
        } else {
            None
        }
    }
}

impl fmt::Display for SectionKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.id())
    }
}

/// Which notes a swing delays.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SwingOn {
    Eighths,
    Sixteenths,
}

impl SwingOn {
    /// The note it swings.
    pub fn rate(self) -> Ticks {
        match self {
            SwingOn::Eighths => Ticks::EIGHTH,
            SwingOn::Sixteenths => Ticks::SIXTEENTH,
        }
    }
}

/// How the groove's time is divided and felt.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Feel {
    /// Even subdivisions.
    Straight,
    /// Even subdivisions, every second one played late (MPC-style, 50 straight … 75):
    /// the delay is `(percent − 50) / 50 × rate` ticks, already in the hits' shifts.
    Swing { on: SwingOn, percent: u8 },
    /// Written in triplets: a shuffle, a 12/8, a jazz ride.
    Shuffle,
}

impl Feel {
    /// How late a swung step is, in ticks (0 for straight and shuffle).
    pub fn swing_delay(self) -> i64 {
        match self {
            Feel::Swing { on, percent } => {
                let pct = percent.clamp(50, 75) as i64;
                (pct - 50) * 2 * on.rate().0 / 100
            }
            _ => 0,
        }
    }

    /// Its id in the text format and the browser's filter: `straight`, `swing`,
    /// `shuffle`.
    pub fn family(self) -> &'static str {
        match self {
            Feel::Straight => "straight",
            Feel::Swing { .. } => "swing",
            Feel::Shuffle => "shuffle",
        }
    }
}

/// The tempos a groove is written for, BPM, inclusive.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct TempoRange {
    pub min: u16,
    pub max: u16,
}

impl TempoRange {
    pub fn contains(&self, bpm: f64) -> bool {
        bpm >= self.min as f64 && bpm <= self.max as f64
    }

    /// The tempo a preview plays at when the song's is outside the range: the nearest end.
    pub fn nearest(&self, bpm: f64) -> f64 {
        bpm.clamp(self.min as f64, self.max as f64)
    }
}

/// The lengths a fill comes in.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum FillLength {
    /// The last pulse of the bar (a beat in 4/4 and 3/4; a dotted quarter in 6/8 and 12/8).
    Beat,
    /// The last half of the bar (in 3/4, its last two beats; in 6/8 it is the last pulse,
    /// the same as [`FillLength::Beat`]).
    Half,
    Bar,
    TwoBars,
}

impl FillLength {
    pub const ALL: [FillLength; 4] = [
        FillLength::Beat,
        FillLength::Half,
        FillLength::Bar,
        FillLength::TwoBars,
    ];

    /// Its id in the text format.
    pub fn id(self) -> &'static str {
        match self {
            FillLength::Beat => "beat",
            FillLength::Half => "half",
            FillLength::Bar => "bar",
            FillLength::TwoBars => "2bars",
        }
    }

    pub fn from_id(id: &str) -> Option<FillLength> {
        FillLength::ALL.iter().copied().find(|l| l.id() == id)
    }

    /// Its length in ticks in a metre.
    pub fn ticks(self, meter: TimeSignature) -> Ticks {
        let bar = meter.ticks_per_bar();
        let pulse = pulse(meter);
        let pulses = (bar.0 / pulse.0).max(1);
        match self {
            FillLength::Beat => pulse,
            FillLength::Half => Ticks(pulse.0 * ((pulses + 1) / 2).clamp(1, pulses)),
            FillLength::Bar => bar,
            FillLength::TwoBars => Ticks(bar.0 * 2),
        }
    }

    /// The length a fill of `ticks` is, in a metre (the shortest that matches).
    pub fn of(ticks: Ticks, meter: TimeSignature) -> Option<FillLength> {
        FillLength::ALL
            .iter()
            .copied()
            .find(|l| l.ticks(meter) == ticks)
    }
}

/// A metre's pulse: its beat, or in a compound metre (6/8, 9/8, 12/8) the dotted beat
/// that groups three.
pub fn pulse(meter: TimeSignature) -> Ticks {
    let beat = meter.ticks_per_beat();
    if meter.denominator >= 8 && meter.numerator > 3 && meter.numerator.is_multiple_of(3) {
        Ticks(beat.0 * 3)
    } else {
        beat
    }
}

/// What the browser filters by and song blocks look up.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct GrooveMeta {
    /// The style's id (`rock`, `worship-68`, `bossa`); its name is the locale key
    /// `grooves.style.<id>`. A saved groove may name any style, or none (`""`).
    pub style: String,
    pub meter: TimeSignature,
    pub feel: Feel,
    pub tempo: TempoRange,
    pub kind: SectionKind,
    /// 1 (sparse, soft) … 5 (busy, loud).
    pub intensity: u8,
    /// Free words: `eighths`, `ghost-notes`, `four-on-the-floor`, `double-kick` (which the
    /// limb rule reads), `half-time` …
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tags: Vec<String>,
}

impl GrooveMeta {
    pub fn has_tag(&self, tag: &str) -> bool {
        self.tags.iter().any(|t| t == tag)
    }
}

/// One groove or fill.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct DrumGroove {
    /// Unique in its library: `rock/verse-a` built in, `mine/<file>` saved by the user.
    pub id: String,
    /// What the browser shows (the built-in ones in English; their locale key is
    /// `grooves.name.<style>.<name id>` when one exists, else this).
    pub name: String,
    pub meta: GrooveMeta,
    /// How long it is: whole bars, or a fill's [`FillLength`].
    pub length: Ticks,
    /// Sorted by time, then role.
    pub hits: Vec<Hit>,
}

impl DrumGroove {
    pub fn bar(&self) -> Ticks {
        self.meta.meter.ticks_per_bar()
    }

    /// Its length in bars (a fill of one beat in 4/4 is 0.25).
    pub fn bars(&self) -> f64 {
        self.length.0 as f64 / self.bar().0.max(1) as f64
    }

    pub fn is_fill(&self) -> bool {
        self.meta.kind == SectionKind::Fill
    }

    /// A fill's length, when it is one of the four.
    pub fn fill_length(&self) -> Option<FillLength> {
        FillLength::of(self.length, self.meta.meter)
    }

    /// Whether it is written for two bass-drum pedals.
    pub fn double_kick(&self) -> bool {
        self.meta.has_tag("double-kick")
    }

    /// The roles it uses, in [`Role::ALL`]'s order.
    pub fn roles(&self) -> Vec<Role> {
        Role::ALL
            .iter()
            .copied()
            .filter(|r| self.hits.iter().any(|h| h.role == *r))
            .collect()
    }

    /// Sort the hits by time, then role (the order every writer and test reads).
    pub fn sort(&mut self) {
        self.hits
            .sort_by_key(|h| (h.time(), h.at, h.role, h.velocity));
    }

    /// The part of the id after its library's prefix (`verse-a` of `rock/verse-a`).
    pub fn short_id(&self) -> &str {
        self.id.rsplit('/').next().unwrap_or(&self.id)
    }

    /// Whether it is from the user's own library.
    pub fn is_mine(&self) -> bool {
        self.id.starts_with(MINE)
    }
}

/// The prefix of a saved groove's id.
pub const MINE: &str = "mine/";

#[cfg(test)]
#[path = "drumgroove_tests.rs"]
mod tests;
