//! Arcus — the bowed string (round 42, ADR 0157): its DSP. A string in physical units —
//! its tension, mass and length, a bow pressing with a force in newtons and moving at a
//! speed in metres a second at a distance from the bridge — met by friction (the hyperbolic
//! law, or a contact temperature's), through Fides's body ([`crate::fides::body`]) and its
//! output stage. The cello and the double bass first; the violin and the viola in the same
//! engine ([`tables`]).
//!
//! **Playing.** A note is bowed (arco: an attack whose force and acceleration come from the
//! velocity, inside the region measured on this model), re-bowed in the other direction on a
//! string still ringing (détaché), slurred (legato: the finger moves at once, the bow goes on
//! — no latency), glided (portamento, only when asked), tremolo, or plucked (pizzicato:
//! Fides's pluck, [`crate::fides::exciter`], on the same string). The dynamic (bow speed,
//! force and contact point together) follows the velocity alone, or CC1 / CC11 / breath /
//! aftertouch / MPE pressure continuously; the vibrato is delayed and moves the string's
//! length, so the partials' amplitudes move through the body's modes.
//!
//! **Pitch.** A bowed string's pitch is not its free loop's (the stick and slip moves it):
//! a table measured offline per pitch × dynamic × contact point ([`pitch`]) corrects the
//! loop's length while the bow is drawn; a plucked or free string is exact.
//!
//! **Determinism and rest** are Fides's: every voice's control step on a grid of [`CTRL`]
//! samples from the stream's start (and once at the note's start), every random number a hash
//! of the seed, the key and the note's id; voices on the pool's lanes summed in voice order
//! (ADR 0038); a voice ends when its bow is off and its string is still, and [`Arcus::at_rest`]
//! is exact.

#[path = "arcus_bow.rs"] // r42 arcus-expr
pub mod bow; // r42 arcus-expr
#[path = "arcus_ear.rs"]
pub mod ear;
#[path = "arcus_eq.rs"]
pub mod eq;
#[path = "arcus_pitch.rs"]
pub mod pitch;
#[path = "arcus_play.rs"]
mod play;
#[path = "arcus_render.rs"]
mod render;
#[path = "arcus_shape.rs"] // r42 arcus-classical
pub mod shape; // r42 arcus-classical
#[path = "arcus_string.rs"]
pub mod string;
#[path = "arcus_sym.rs"] // r42 fiddle
pub mod sym; // r42 fiddle
#[path = "arcus_tables.rs"]
pub mod tables;
#[cfg(test)]
#[path = "arcus_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "arcus_tests_classical.rs"] // r42 arcus-classical
mod tests_classical;
#[cfg(test)]
#[path = "arcus_tests_expr.rs"] // r42 arcus-expr
#[allow(clippy::needless_range_loop, clippy::type_complexity)]
mod tests_expr;
#[cfg(test)]
#[path = "arcus_tests_fiddle.rs"] // r42 fiddle
mod tests_fiddle;
#[cfg(test)]
#[path = "arcus_tests_fix2.rs"] // r42 fix2-arcus
mod tests_fix2;
#[cfg(test)]
#[path = "arcus_tests_gate.rs"]
mod tests_gate;
#[cfg(test)]
#[path = "arcus_tests_gate2.rs"]
mod tests_gate2;
#[cfg(test)]
#[path = "arcus_tests_p4.rs"]
mod tests_p4;
#[cfg(test)]
#[path = "arcus_tests_p5.rs"] // r42:arcus-p5
#[allow(clippy::needless_range_loop, clippy::type_complexity)]
mod tests_p5;
#[cfg(test)]
#[path = "arcus_tests_p5_gate.rs"] // r42:arcus-p5
#[allow(clippy::needless_range_loop, clippy::type_complexity)]
mod tests_p5_gate;
#[cfg(test)]
#[path = "arcus_tests_p6.rs"] // r42:arcus-p6
#[allow(clippy::needless_range_loop, clippy::type_complexity)]
mod tests_p6;
#[cfg(test)]
#[path = "arcus_tests_pitch.rs"]
mod tests_pitch;
#[cfg(test)]
#[path = "arcus_tests_r45.rs"] // r45:roll — the harmonic and col legno (ADR 0171)
mod tests_r45;
#[cfg(test)]
#[path = "arcus_tests_rest.rs"] // r43:arcus-fix
mod tests_rest;
#[cfg(test)]
#[path = "arcus_tests_vib.rs"] // r42:arcus-p5
#[allow(clippy::needless_range_loop, clippy::type_complexity)]
mod tests_vib;
#[path = "arcus_upper.rs"] // r42:arcus-upper
pub mod upper; // r42:arcus-upper
#[cfg(test)]
#[path = "arcus_upper_tests.rs"] // r42:arcus-upper
mod upper_tests; // r42:arcus-upper
#[cfg(test)] // r42:arcus-upper
#[path = "arcus_upper_tests_gate.rs"] // r42:arcus-upper
mod upper_tests_gate; // r42:arcus-upper
#[cfg(test)] // r42:arcus-upper
#[path = "arcus_upper_tests_rate.rs"] // r42:arcus-upper
mod upper_tests_rate; // r42:arcus-upper
#[path = "arcus_voice.rs"]
pub mod voice;

use crate::fides::body::{Body, BodySettings, Output};
use crate::fides::FidesSettings;
use crate::lamina::voice::HammerShape;
use crate::par::Lanes;
use crate::voices::{Action, Allocator, PlayMode};
use string::Friction;
use tables::Instrument;
use voice::Voice;

/// The control grid, in samples from the start of the stream (Fides's).
pub const CTRL: usize = crate::fides::CTRL;
/// The most voices one instance plays (double and triple stops, a divisi of a few).
pub const MAX_VOICES: usize = 8;
/// Voices fading out after they were taken by a new note.
pub const GHOSTS: usize = 2;
/// The render's chunk.
pub const CHUNK: usize = 256;
/// r42:arcus-p5 — the vibrato's delay and rise by default, ms: a mf note's vibrato a quarter
/// in at about 0.2 s and full 0.2–0.3 s later, the players' medians (the study; round 42's
/// first 250 / 450 came in a quarter at 0.4 s).
pub const VIB_DELAY_MS: f32 = 130.0;
pub const VIB_ATTACK_MS: f32 = 330.0;

/// How a note is played: the instrument's technique, or a note's own articulation.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum Technique {
    #[default]
    Arco,
    Pizzicato,
    Tremolo,
}

impl Technique {
    pub const ALL: [Technique; 3] = [Technique::Arco, Technique::Pizzicato, Technique::Tremolo];

    pub fn from_index(i: f32) -> Technique {
        let k = (i.round().max(0.0) as usize).min(Self::ALL.len() - 1);
        Self::ALL[k]
    }
}

/// A note's own articulation (ADR 0158, handed in before its note-on).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Art {
    Sustain,
    Legato,
    Staccato,
    Spiccato,
    Pizzicato,
    Tremolo,
    /// r42 fiddle (ADR 0164) — the chop.
    Chop,
}

/// r45:roll — the stick's wood on the string (ADR 0171).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Wood {
    /// Struck with the stick.
    Battuto,
    /// Drawn with the stick.
    Tratto,
}

/// Which way the bow is drawn: down (from the frog) is `+`, up is `−`.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum BowDir {
    #[default]
    Down,
    Up,
}

/// r42 arcus-expr — everything a note says about how it is played (ADR 0158's articulation
/// and bow, ADR 0162's bow start, bow part and string), handed in before its note-on. Every
/// field `None`: the instrument decides.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub struct NoteHow {
    /// r45:roll — a natural harmonic's partial (ADR 0171: a touch node at `L/n`); 0 none.
    pub harmonic: u8,
    /// r45:roll — col legno (ADR 0171: the stick's wood on the string); `None`: the hair.
    pub wood: Option<Wood>,
    pub art: Option<Art>,
    pub bow: Option<BowDir>,
    pub start: Option<bow::Start>,
    pub part: Option<bow::Part>,
    /// The string, 0 the lowest (honoured where it reaches the note).
    pub string: Option<u8>,
    /// r42 arcus-classical — the look-ahead on playback (ADR 0166): the note's length in
    /// frames, and how many frames after its end the next note starts (negative: before it
    /// ends; `None`: no next note in sight). `None` for a live note.
    pub len: Option<u32>,
    pub next: Option<i32>,
}

/// How the bow's direction is chosen, in `bow.dir`'s order.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum DirMode {
    /// Alternating at every re-bow (a down-bow after a rest).
    #[default]
    Alternate,
    Down,
    Up,
}

impl DirMode {
    pub fn from_index(i: f32) -> DirMode {
        match i.round() as i32 {
            1 => DirMode::Down,
            2 => DirMode::Up,
            _ => DirMode::Alternate,
        }
    }
}

/// Which controller moves the dynamic, in `dyn.src`'s order.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum DynSource {
    /// Whichever of CC1, breath (CC2) and aftertouch moved last; CC11 scales it.
    #[default]
    Auto,
    ModWheel,
    Expression,
    Breath,
    Aftertouch,
    /// The velocity alone.
    Velocity,
}

impl DynSource {
    pub fn from_index(i: f32) -> DynSource {
        match i.round() as i32 {
            1 => DynSource::ModWheel,
            2 => DynSource::Expression,
            3 => DynSource::Breath,
            4 => DynSource::Aftertouch,
            5 => DynSource::Velocity,
            _ => DynSource::Auto,
        }
    }
}

/// Which controller moves the vibrato's depth, in `vib.src`'s order.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum VibSource {
    /// CC21 (delayed and automatic until it moves).
    #[default]
    Cc21,
    /// CC2 (breath), which then leaves the dynamic.
    Cc2,
    Aftertouch,
    /// Automatic only.
    Auto,
    /// r42:arcus-p5 — CC1 (the mod wheel), which then leaves the dynamic.
    ModWheel,
    /// r42:arcus-p5 — each note's own MPE pressure, which then leaves the dynamic.
    MpePressure,
}

impl VibSource {
    pub fn from_index(i: f32) -> VibSource {
        match i.round() as i32 {
            1 => VibSource::Cc2,
            2 => VibSource::Aftertouch,
            3 => VibSource::Auto,
            4 => VibSource::ModWheel,
            5 => VibSource::MpePressure,
            _ => VibSource::Cc21,
        }
    }
}

/// Everything the unit sets (`cantus_engine::inst::arcus::settings`).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ArcusSettings {
    /// The model a song was made with (ADR 0059's rule): 1, round 42's first; 2, matched to
    /// the recordings (`docs/round42/arcus-match.md`: the output's correction, the hair's
    /// noise, the pluck's ring). New instances store 2.
    pub model: u8,
    /// The match tool's own (`examples/arcus_match`): a match to try instead of the
    /// instrument's table (model 2 only). `None` everywhere else.
    pub matched: Option<tables::Match>,
    pub instrument: Instrument,
    pub technique: Technique,
    pub poly: usize,
    pub mode: PlayMode,
    /// The finger's move on a slur, ms (no latency: it starts at the note-on).
    pub finger_ms: f32,
    /// Portamento on a slur, ms (0: none — only when asked).
    pub porta_ms: f32,
    pub bend_st: f32,
    pub transpose_st: f32,
    pub fine_ct: f32,
    /// The dynamic with no controller and no velocity's share (0 pp … 1 ff).
    pub dynamic: f32,
    /// How much the velocity sets the dynamic (0 none … 1 all).
    pub vel_dyn: f32,
    /// How much the velocity sharpens the attack (force and acceleration).
    pub vel_attack: f32,
    pub dyn_src: DynSource,
    /// The contact point: −1 towards the fingerboard … +1 towards the bridge.
    pub bow_pos: f32,
    /// The force's place in its region, −1 … +1 around the dynamic's.
    pub bow_force: f32,
    /// The bow's speed, × (0.5 … 2).
    pub bow_speed: f32,
    /// The attack's time scale, × (0.25 … 4).
    pub bow_attack: f32,
    /// The bow lifting after the key, ms.
    pub bow_release_ms: f32,
    /// The bow-hair noise layer, dB around the measured level (−60 off).
    pub bow_noise_db: f32,
    pub friction: Friction,
    pub dir: DirMode,
    /// The bow change's time, ms.
    pub change_ms: f32,
    /// Tremolo strokes a second.
    pub trem_rate: f32,
    /// Vibrato: depth × the instrument's, rate × its, delay and onset (ms), wander (0…1).
    pub vib_depth: f32,
    pub vib_rate: f32,
    pub vib_delay_ms: f32,
    pub vib_attack_ms: f32,
    pub vib_var: f32,
    pub vib_src: VibSource,
    /// r42:arcus-p5 — how much the vibrato's extent follows the dynamic (model 2): 0 not at
    /// all, 1 as the players' (the study's), 2 twice.
    pub vib_dyn: f32,
    /// r42 arcus-expr — the player (ADR 0162, `bow`): 0 off (pass 6's instrument, to the
    /// bit), 1 on — the bow's place along the stick, the stroke's start from the string or the
    /// air, the fingering (an open string's pitch stopped below, shifts, no vibrato open),
    /// the bow slowed as it runs out and changed when it has, the vibrato by the passage.
    pub player: f32,
    /// r42 arcus-expr — how much the force follows the bow's place (the arm's weight at the
    /// frog, its lightness at the tip): 0 none, 1 the player's, 2 twice.
    pub bow_weight: f32,
    /// r42 fiddle (ADR 0164) — one bow on two strings: 0 off (each voice one string, to the
    /// bit), 1 on — two notes that start together on two strings are one voice's double stop
    /// under one bow (its speed, its hair's noise and its strokes shared, the force split by
    /// `tilt`), a note held under others is a drone on its own string, and a string the bow
    /// leaves at a crossing rings on under the next.
    pub pair: f32,
    /// r42 fiddle — a double stop's force on its lower string, a share (0.5 even: each string
    /// its own stroke's force; 1 all on the lower).
    pub tilt: f32,
    /// r42 fiddle — how far a double stop's interval moves from the tempered one to its just
    /// ratio (0 none … 1 just), the stopped string tuned to the open one.
    pub just: f32,
    /// r42 fiddle — the open strings ringing in sympathy through the bridge (0 none … 1 the
    /// instrument's measured coupling … 2 twice).
    pub sym: f32,
    /// r42 fiddle — the bow's grit (0 none … 1 a fiddler's): the hair's noise rising as the
    /// contact nears the bridge and the force nears Schelleng's upper limit.
    pub grit: f32,
    /// r42 fiddle — the bite (`bow.bite`, 0 … 1): how much of the grit a note gets, by its
    /// dynamic (velocity, CC1, aftertouch, MPE pressure): at 0.5 a soft note has none, an mf
    /// one about half, a loud or accented one all of it; 0 none at all, 1 all of it from mf
    /// up. With no grit it changes nothing.
    pub bite: f32,
    /// r42 fiddle — steel strings (0 the measured synthetic-core set … 1 steel): a sharper
    /// corner, less loss in the upper partials, a longer ring.
    pub steel: f32,
    /// r42 arcus-classical (`player.fiddle`, schema 87) — the player a fiddler (0 the
    /// classical player … 1 a fiddler, `shape::fiddler`): no longer read from the steel set.
    pub fiddle: f32,
    /// r42 fiddle — the strings' tuning (`tuning.strings`: 0 standard, 1 AEAE, 2 GDGD, 3 ADAE,
    /// 4 calico, 5 DDAD — the violin's; `upper::tables::CROSS`).
    pub cross: u8,
    /// r42 fiddle — the microphones (the violin's and the viola's body): 0 the pair (each side
    /// its own radiation above 700 Hz), 1 one close microphone (both sides alike: a mono sum
    /// loses nothing).
    pub mic: f32,
    /// r42 fiddle — a fiddle's bridge on the violin's and the viola's body (0 the measured
    /// violin's … 1: the bridge hill raised, the top falling sooner).
    pub bridge: f32,
    /// Pizzicato: where it is plucked (from the bridge), the finger's softness (ms), how
    /// long it rings (× the string's).
    pub pizz_pos: f32,
    pub pizz_soft_ms: f32,
    pub pizz_decay: f32,
    /// The string's decay × its table's.
    pub decay: f32,
    /// How long a stopped string rings once the bow has lifted and the key is up, s.
    pub ring_s: f32,
    /// MPE: pressure on the dynamic (0 … 1 its share), slide on the contact point.
    pub mpe_press: f32,
    pub mpe_slide: f32,
    pub body_mix: f32,
    pub body_size: f32,
    pub body_ring: f32,
    pub lowcut_hz: f32,
    pub highcut_hz: f32,
    pub gain_db: f32,
    pub seed: u32,
    /// The tools' override of the factor a voice runs at (`upper::factor_with`: 1, 2 or 4;
    /// `None`, the instrument's own). Never stored. // r42:arcus-upper
    pub oversample: Option<u8>, // r42:arcus-upper
    /// r42 arcus-classical — the tools' stroke shape to try instead of the measured one
    /// (`shape::KNOBS`). Never stored.
    pub shape_try: Option<shape::Knobs>,
}

impl Default for ArcusSettings {
    fn default() -> Self {
        ArcusSettings {
            model: 2,
            matched: None,
            instrument: Instrument::Cello,
            technique: Technique::Arco,
            poly: 4,
            mode: PlayMode::Legato,
            finger_ms: 30.0,
            porta_ms: 0.0,
            bend_st: 2.0,
            transpose_st: 0.0,
            fine_ct: 0.0,
            dynamic: 0.6,
            vel_dyn: 1.0,
            vel_attack: 0.5,
            dyn_src: DynSource::Auto,
            bow_pos: 0.0,
            bow_force: 0.0,
            bow_speed: 1.0,
            bow_attack: 1.0,
            bow_release_ms: 120.0,
            bow_noise_db: 0.0,
            friction: Friction::Hyperbolic,
            dir: DirMode::Alternate,
            change_ms: 25.0,
            trem_rate: 14.0,
            vib_depth: 1.0,
            vib_rate: 1.0,
            vib_delay_ms: VIB_DELAY_MS,   // r42:arcus-p5
            vib_attack_ms: VIB_ATTACK_MS, // r42:arcus-p5
            vib_var: 0.25,
            vib_src: VibSource::Cc21,
            vib_dyn: 1.0,    // r42:arcus-p5
            player: 1.0,     // r42 arcus-expr
            bow_weight: 1.0, // r42 arcus-expr
            pair: 0.0,       // r42 fiddle
            tilt: 0.5,       // r42 fiddle
            just: 0.0,       // r42 fiddle
            sym: 0.0,        // r42 fiddle
            grit: 0.0,       // r42 fiddle
            bite: 0.5,       // r42 fiddle
            steel: 0.0,      // r42 fiddle
            fiddle: 0.0,     // r42 arcus-classical
            cross: 0,        // r42 fiddle
            mic: 0.0,        // r42 fiddle
            bridge: 0.0,     // r42 fiddle
            pizz_pos: 0.22,
            pizz_soft_ms: 1.2,
            pizz_decay: 1.0,
            decay: 1.0,
            ring_s: 0.8,
            mpe_press: 1.0,
            mpe_slide: 0.5,
            body_mix: 1.0,
            body_size: 1.0,
            body_ring: 1.0,
            lowcut_hz: 10.0,
            highcut_hz: 20_000.0,
            gain_db: 0.0,
            seed: 0,
            oversample: None, // r42:arcus-upper
            shape_try: None,  // r42 arcus-classical
        }
    }
}

impl ArcusSettings {
    /// The match this model plays with: none for model 1.
    pub fn match_now(&self) -> tables::Match {
        if self.model < 2 {
            tables::NEUTRAL
        } else {
            self.matched.unwrap_or(self.instrument.spec().matched)
        }
    }

    /// The body's settings: the instrument's body at its size × the knob's.
    pub fn body(&self) -> BodySettings {
        let spec = self.instrument.spec();
        BodySettings {
            kind: spec.body,
            mix: self.body_mix,
            size: spec.body_size * self.body_size,
            decay: self.body_ring,
        }
    }

    /// Fides's output stage's settings (the cuts and the gain; no tremolo).
    fn output(&self) -> FidesSettings {
        FidesSettings {
            lowcut_hz: self.lowcut_hz,
            highcut_hz: self.highcut_hz,
            gain_db: self.gain_db + self.instrument.spec().trim_db,
            trem_depth: 0.0,
            ..FidesSettings::default()
        }
    }
}

/// The instance-wide controllers the voices read.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Controls {
    /// The dynamic's controller, once it has moved (0 … 1).
    pub dynamic: Option<f32>,
    /// CC11 in Auto (a scale on the dynamic, 1 until it moves).
    pub expression: f32,
    /// The vibrato's controller, once it has moved.
    pub vibrato: Option<f32>,
    /// The pitch bend, −1 … 1.
    pub bend: f32,
    /// CC65 (portamento on).
    pub porta: bool,
}

impl Default for Controls {
    fn default() -> Self {
        Controls {
            dynamic: None,
            expression: 1.0,
            vibrato: None,
            bend: 0.0,
            porta: false,
        }
    }
}

/// Telemetry slots (from the frame's own, 8).
pub mod tel {
    pub const INSTRUMENT: usize = 8;
    pub const TECHNIQUE: usize = 9;
    pub const KEY: usize = 10;
    pub const F0: usize = 11;
    pub const STRING: usize = 12;
    pub const BETA: usize = 13;
    pub const FORCE: usize = 14;
    pub const SPEED: usize = 15;
    pub const DIR: usize = 16;
    pub const DYNAMIC: usize = 17;
    pub const VIBRATO: usize = 18;
    pub const STICK: usize = 19;
    pub const PEAK: usize = 20;
    pub const CPU_NS: usize = 21;
    pub const ALIVE: usize = 22;
    pub const LEVEL: usize = 23;
    pub const FMIN: usize = 24;
    pub const FMAX: usize = 25;
    /// The dynamic asked of the newest voice (0 … 1), and its contact as `bow.pos` counts it
    /// (×; 0 with no bow on the string): what the knobs, the playing and the routes come to.
    pub const ASKED: usize = 26;
    pub const CONTACT: usize = 27;
    /// What of the playing takes a knob's place in them: a sum of the `BY_*` below.
    pub const OVER: usize = 28;
    /// A controller holds the dynamic.
    pub const BY_CONTROLLER: u32 = 1;
    /// The note's own pressure does.
    pub const BY_PRESSURE: u32 = 2;
    /// The expression pedal, short of its top, scales it down.
    pub const BY_PEDAL: u32 = 4;
    /// A controller, or the note's pressure, has the vibrato: no delay.
    pub const BY_VIBRATO: u32 = 8;
    /// The finger's slide moves the contact.
    pub const BY_SLIDE: u32 = 16;
}

/// The instrument.
#[derive(Clone, Debug)]
pub struct Arcus {
    sr: f32,
    s: ArcusSettings,
    voices: Vec<Voice>,
    alloc: Allocator,
    ctl: Controls,
    sustain: bool,
    clock: u64,
    lanes: Lanes,
    used: [bool; MAX_VOICES + GHOSTS],
    /// r43:arcus-fix — the voices that have played since the instance was last renewed
    /// ([`Arcus::renew_at_rest`]).
    worn: [bool; MAX_VOICES + GHOSTS],
    buf_l: Vec<f32>,
    buf_r: Vec<f32>,
    body: Body,
    /// The violin's and the viola's body (Fides's is off for them). // r42:arcus-upper
    upper_body: upper::body::UpperBody, // r42:arcus-upper
    /// The radiation's high-pass (r42:arcus-p5: a second-order Butterworth, its
    /// coefficients `b₀ b₁ b₂ a₁ a₂`; none when `b₀` is 0) and each side's state
    /// `(x₁, x₂, y₁, y₂)`.
    rad_c: [f32; 5],
    /// r42 arcus-classical — the air mode's second section (`InstrumentSpec::air_hz`: the
    /// first is then `rad_c` at its own Q), none when `b₀` is 0; the states `rad[2..4]`.
    rad_c2: [f32; 5],
    rad: [[f32; 4]; 4],
    /// r42 fiddle — the open strings in sympathy (`sym`; never live at 0).
    sym: sym::Sympathy,
    /// Model 2's correction on the output (`eq`).
    eq: eq::MatchEq,
    out: Output,
    hammer: HammerShape,
    hammer_area: f32,
    /// The track's tuning: semitones each key sits from 12-TET at A440 (ADR 0155).
    tuning: [f32; 128],
    /// The next note's own articulation and bow (ADR 0158) and its bow start, part and
    /// string (ADR 0162), by its id.
    pending: Option<(u64, NoteHow)>,
    /// r42 arcus-expr — the stream's sample at the last note-on (the passage's speed).
    last_on: Option<u64>,
    /// r42 arcus-classical — a fiddler's shuffle (`shape::shuffle`): the notes slurred into the
    /// bow so far and how many this bow takes.
    shuffle: (u8, u8),
    /// The bow's direction for the next re-bow, when alternating.
    next_dir: BowDir,
    /// The pitch table (`None`: no correction, for the tool that measures it).
    table: Option<&'static pitch::PitchTable>,
    stolen: u32,
    newest: usize,
    peak: f32,
    cpu_ns: f32,
}
