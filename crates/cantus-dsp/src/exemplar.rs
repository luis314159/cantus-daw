//! Exemplar, the multisample sampler: its DSP (ADR 0023, `docs/instruments/exemplar.md`,
//! `research/instruments/sampler.md` §4 and §9).
//!
//! - **Zones** map keys × velocities to samples, in **groups**; a note starts one *layer*
//!   per zone it matches ([`voice`]), crossfaded by velocity and key, chosen by round robin
//!   or by a random number drawn from the note itself, so a render repeats exactly.
//! - **The resampler** ([`resample`], [`play`]) is alias-free by default: octave mip-maps,
//!   a windowed sinc at twice the output rate and a half-band decimator. At a ratio of
//!   exactly 1 it hands back the file's own samples, bit for bit.
//! - **Loops** (forward, ping-pong, backward; sustain or continuous) with linear or
//!   equal-power crossfades; **release triggers** that lose `rt_decay` dB per second held,
//!   optionally starting at the level the note had reached; exclusive groups (choke).
//!
//! No allocation after [`Exemplar::new`]: zones, layers and voices live in fixed tables,
//! and samples arrive as `Arc`s whose last owner is never the audio thread.

#[path = "exemplar_resample.rs"]
pub mod resample;

#[path = "exemplar_play.rs"]
pub mod play;

#[path = "exemplar_voice.rs"]
pub mod voice;

#[path = "exemplar_builtin.rs"]
pub mod builtin;

#[path = "exemplar_loop.rs"]
pub mod analysis;

#[path = "exemplar_stream.rs"]
pub mod stream;

#[path = "exemplar_engine.rs"]
mod engine;

// r42:strings-rec — the note's articulation and bow, the controller crossfade (ADR 0158).
#[path = "exemplar_art.rs"]
pub mod art;

#[cfg(test)]
#[path = "exemplar_art_tests.rs"]
mod art_tests;

// r45:roll — the plucked string's techniques (ADR 0171).
#[cfg(test)]
#[path = "exemplar_art_pluck_tests.rs"]
mod art_pluck_tests;

#[cfg(test)]
#[path = "exemplar_tests.rs"]
mod tests;

#[cfg(test)]
#[path = "exemplar_tests2.rs"]
mod tests2;

#[cfg(test)]
#[path = "exemplar_tests3.rs"]
mod tests3;

#[cfg(test)]
#[path = "exemplar_tests4.rs"]
mod tests4;

#[cfg(test)]
#[path = "exemplar_stream_tests.rs"]
mod stream_tests;

pub use engine::{crossfade, head_only_above, mix, note_random, LIVE_IDS};

pub use play::{LoopDir, Region, Source};
pub use resample::{halve, Quality, Reader, MAX_LEVELS};
pub use voice::{EnvShape, LayerInfo};

use crate::modmatrix::ModMatrix;
use crate::voices::{Allocator, PlayMode, MAX_VOICES};
use voice::Layer;

/// Zones an instrument can hold at most. r40:chorda-src — 1024 before round 40.
pub const MAX_ZONES: usize = 8192;
/// Zones [`Exemplar::new`] makes room for; [`Exemplar::with_zones`] makes more (ADR 0125).
pub const BASE_ZONES: usize = 1024;
/// Groups an instrument holds.
pub const MAX_GROUPS: usize = 64;
/// Layers sounding at once, all notes together (a stolen one fades out in its place).
pub const MAX_LAYERS: usize = 256;
/// Fade for a stolen or choked layer (ADR: at least 5 ms).
pub const STEAL_MS: f32 = 5.0;

/// Modulation sources, by index (the tags of `cantus_core::inst::modulation`).
pub const SOURCES: [&str; 21] = [
    "env1", "env2", "lfo1", "lfo2", "vel", "relvel", "key", "rnd", "macro1", "macro2", "macro3",
    "macro4", "macro5", "macro6", "macro7", "macro8", "mw", "at", "pb", "expr", "sus",
];
const SRC_GLOBAL: usize = 8;

/// Modulation targets, by index, with the span a depth of 1 covers in the target's unit.
pub const TARGETS: [(&str, f32); 9] = [
    ("gain", 60.0),
    ("pan", 200.0),
    ("tune", 200.0),
    ("transpose", 96.0),
    ("filter.cutoff", 9.97),
    ("filter.reso", 100.0),
    ("lfo1.pitch", 100.0),
    ("lfo1.rate", 12.0),
    ("lfo2.rate", 12.0),
];

pub fn source_index(tag: &str) -> Option<u16> {
    SOURCES.iter().position(|s| *s == tag).map(|i| i as u16)
}

pub fn target_index(key: &str) -> Option<u16> {
    TARGETS.iter().position(|t| t.0 == key).map(|i| i as u16)
}

/// The instrument's own settings, in musician's units.
#[derive(Clone, Debug, PartialEq)]
pub struct Globals {
    pub gain_db: f32,
    /// −1 … 1.
    pub pan: f32,
    pub transpose: f32,
    pub tune_ct: f32,
    /// Velocity → amplitude, −1 … 1 (1: amplitude follows velocity², SFZ's default).
    pub vel_amp: f32,
    pub voices: usize,
    pub mode: PlayMode,
    pub glide_ms: f32,
    pub bend_range: f32,
    pub quality: Quality,
    /// Amp and modulation envelopes, times in ms, sustain 0…1.
    pub amp: [f32; 5],
    pub env2: [f32; 4],
    /// 0 off, 1 low-pass, 2 band-pass, 3 high-pass.
    pub filter: u8,
    pub cutoff: f32,
    pub reso: f32,
    /// Cutoff follows the key, 0…1 (1: an octave per octave).
    pub filter_key: f32,
    /// Semitones of cutoff at full velocity.
    pub filter_vel: f32,
    /// Semitones of cutoff at full envelope 2.
    pub filter_env: f32,
    pub lfo_rate: [f32; 2],
    pub lfo_shape: [u8; 2],
    pub lfo1_delay_ms: f32,
    /// Vibrato depth from LFO 1, cents.
    pub vibrato_ct: f32,
    /// Sample start moved later by up to this many ms as velocity falls.
    pub start_vel_ms: f32,
    /// Keyswitch range (−1: none) and the switch in force before any is pressed.
    pub sw_lo: i16,
    pub sw_hi: i16,
    pub sw_default: i16,
    pub macros: [f32; 8],
    /// Round robin **in order** (round 28): a sequenced note's turn is its ordinal on the
    /// track ([`Exemplar::note_on_seq`]), so a roll never repeats a sample and a render from
    /// any point cycles as the whole render does there. Off — every Exemplar saved before
    /// — draws the turn from the note's id, as it always did.
    pub rr_in_order: bool,
    /// r42:strings-rec — the scripted legato (ADR 0158, `exemplar_legato.rs`): on, a note
    /// that starts while another sustained note is held crossfades out of it and glides from
    /// its pitch; off, only a note marked legato does. Then the crossfade and the glide, in ms
    /// for an interval of nothing (each lengthens by its twelfth per semitone, up to twice),
    /// and how far into its sample the new note starts (past its attack).
    pub legato: bool,
    pub legato_xf_ms: f32,
    pub legato_glide_ms: f32,
    pub legato_skip_ms: f32,
}

impl Default for Globals {
    fn default() -> Self {
        Globals {
            gain_db: 0.0,
            pan: 0.0,
            transpose: 0.0,
            tune_ct: 0.0,
            vel_amp: 1.0,
            voices: 32,
            mode: PlayMode::Poly,
            glide_ms: 0.0,
            bend_range: 2.0,
            quality: Quality::High,
            amp: [0.1, 0.1, 1_000.0, 1.0, 250.0],
            env2: [0.1, 500.0, 0.0, 250.0],
            filter: 0,
            cutoff: 20_000.0,
            reso: 0.0,
            filter_key: 0.0,
            filter_vel: 0.0,
            filter_env: 0.0,
            lfo_rate: [5.0, 0.5],
            lfo_shape: [0, 1],
            lfo1_delay_ms: 0.0,
            vibrato_ct: 0.0,
            start_vel_ms: 0.0,
            sw_lo: -1,
            sw_hi: -1,
            sw_default: -1,
            macros: [0.0; 8],
            // The parameter's default (`rr.order` = 1): an Exemplar saved before has it
            // written as 0 by the schema's migration.
            rr_in_order: true,
            legato: false,         // r42:strings-rec
            legato_xf_ms: 80.0,    // r42:strings-rec
            legato_glide_ms: 50.0, // r42:strings-rec
            legato_skip_ms: 0.0,   // r42:strings-rec
        }
    }
}

/// A group: levels added to its zones', and an envelope that overrides the instrument's
/// where set (`None`: follow the instrument).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct GroupParams {
    pub gain_db: f32,
    pub pan: f32,
    pub tune_ct: f32,
    /// attack, hold, decay (ms), sustain (0…1), release (ms).
    pub amp: [Option<f32>; 5],
    pub vel_amp: Option<f32>,
    /// Layers of this group sounding at once (0: no limit).
    pub poly: u8,
    pub mute: bool,
    /// r40:chorda-src — the output its zones play on (ADR 0123, 0125): 0 unless an
    /// instrument names outputs (a recorded piano's perspectives and noises, Decent
    /// Sampler's buses); [`Exemplar::process_outputs`] renders each on its own lane.
    pub out: u8,
}

/// When a zone starts.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum Trig {
    #[default]
    Attack,
    Release,
    First,
    Legato,
    ReleaseKey,
    /// When controller `cc` crosses into `cclo..=cchi` (pedal noises): no key plays it.
    Controller,
}

/// Live round-robin lanes counted at once (more fall back to a count per key).
pub const LIVE_LANES: usize = 128;

/// One zone, as the engine plays it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct ZoneParams {
    pub lo: u8,
    pub hi: u8,
    pub root: u8,
    pub vlo: u8,
    pub vhi: u8,
    pub tune_ct: f32,
    pub gain_db: f32,
    /// −1 … 1.
    pub pan: f32,
    /// Cents per key.
    pub keytrack: f32,
    pub group: u8,
    pub region: Region,
    pub one_shot: bool,
    /// Loops only while the key is held (then plays on to the end).
    pub sustain_loop: bool,
    /// Crossfade widths (velocity steps, keys) in and out.
    pub vfin: u8,
    pub vfout: u8,
    pub kfin: u8,
    pub kfout: u8,
    /// Crossfade curve: gain (amplitudes sum to 1) rather than power (squares do).
    pub fade_gain: bool,
    /// Round-robin position (1…) of `seqlen`.
    pub seq: u8,
    pub seqlen: u8,
    /// Plays when the note's random number is in `[rlo, rhi)`.
    pub rlo: f32,
    pub rhi: f32,
    pub trig: Trig,
    /// Release samples lose this many dB per second the note was held.
    pub rt_decay: f32,
    /// A release sample starts at the level the note had reached.
    pub rt_follow: bool,
    /// Exclusive class this zone belongs to, and the class that silences it (0: none).
    pub excl: u8,
    pub offby: u8,
    /// Silenced by a release rather than a 5 ms fade.
    pub off_normal: bool,
    /// Plays only while this keyswitch is in force (−1: always).
    pub sw: i16,
    pub delay_ms: f32,
    /// The zone's own low-pass, Hz (0: none) — Sectio's per-slice filter (ADR 0099).
    pub lpf_hz: f32,
    /// [`Trig::Controller`]: the controller and the range its value crosses into.
    pub cc: u8,
    pub cclo: u8,
    pub cchi: u8,
    /// r42:strings-rec — the articulation the zone plays (0: any; else
    /// `cantus_core::note_art::Articulation`'s index + 1) and its bow (0 any, 1 down, 2 up):
    /// a note that names one plays only the zones of it (`exemplar_art.rs`).
    pub art: u8,
    pub bow: u8,
    /// r42:strings-rec — a **continuous** crossfade by a controller (SFZ `xfin_loccN` …
    /// `xfout_hiccN`, `xf_cccurve`; ADR 0158): the controller (−1 none) and the ranges its
    /// value fades the zone in across and out across, 0…127; power (squares sum to 1) unless
    /// `xf_gain`. Followed while the note sounds, ramped sample by sample.
    pub xfcc: i16,
    pub xfin: [u8; 2],
    pub xfout: [u8; 2],
    pub xf_gain: bool,
}

impl Default for ZoneParams {
    fn default() -> Self {
        ZoneParams {
            lo: 0,
            hi: 127,
            root: 60,
            vlo: 1,
            vhi: 127,
            tune_ct: 0.0,
            gain_db: 0.0,
            pan: 0.0,
            keytrack: 100.0,
            group: 0,
            region: Region::default(),
            one_shot: false,
            sustain_loop: false,
            vfin: 0,
            vfout: 0,
            kfin: 0,
            kfout: 0,
            fade_gain: false,
            seq: 1,
            seqlen: 1,
            rlo: 0.0,
            rhi: 1.0,
            trig: Trig::Attack,
            rt_decay: 0.0,
            rt_follow: false,
            excl: 0,
            offby: 0,
            off_normal: false,
            sw: -1,
            delay_ms: 0.0,
            lpf_hz: 0.0,
            cc: 64,
            cclo: 64,
            cchi: 127,
            art: 0,            // r42:strings-rec
            bow: 0,            // r42:strings-rec
            xfcc: -1,          // r42:strings-rec
            xfin: [0, 0],      // r42:strings-rec
            xfout: [127, 127], // r42:strings-rec
            xf_gain: false,    // r42:strings-rec
        }
    }
}

/// What a voice slot remembers of its note.
#[derive(Copy, Clone, Debug, Default)]
struct Slot {
    key: u8,
    id: u64,
    vel: f32,
    /// Sample clock at the note-on (for release decay).
    start: u64,
    /// Round-robin index and random number drawn for the note.
    rr: u32,
    rnd: f32,
    /// Key still down (a pedal may still hold the note after it goes up).
    key_down: bool,
    /// Its release samples have been started.
    released: bool,
    /// The level the note's attack layers had reached when released.
    reached: f32,
    layers: u16,
    /// r42:strings-rec — the articulation its zones were chosen by (0: none, the keyswitch
    /// decides), its bow (0 none, 1 down, 2 up), what it plays (the articulation of its
    /// zones, 0 untagged), and whether a legato note has already crossfaded out of it.
    art: u8,
    bow: u8,
    kind: u8,
    legato_out: bool,
    /// r45:roll — its plucked-string techniques (ADR 0171); none on every other note.
    pluck: art::Pluck,
    /// r48:motor — the note's own pan (−1…1) and fine pitch in semitones (ADR 0188); 0 on
    /// every note without them.
    pan: f32,
    fine: f32,
}

/// The sampler.
#[derive(Clone, Debug)]
pub struct Exemplar {
    fs: f32,
    readers: [Reader; 4],
    globals: Globals,
    groups: Box<[GroupParams]>,
    zones: Box<[ZoneParams]>,
    sources: Box<[Source]>,
    /// Zones in play order (ascending index), `len` of them.
    order: Box<[u16]>,
    order_len: usize,
    layers: Box<[Layer]>,
    slots: [Slot; MAX_VOICES],
    alloc: Allocator,
    matrix: ModMatrix,
    /// Global controller values: mw, at, pb (semitones), expr, sus.
    mw: f32,
    at: f32,
    bend: f32,
    expr: f32,
    sus: f32,
    keyswitch: i16,
    /// Per-key counters for live notes' round robin.
    live_rr: [u32; 128],
    /// With round robin in order, live notes count by round-robin lane, as sequenced ones
    /// do (`RrLanes`, sound review 2): (lane, count), open addressing; lane 0 is empty.
    live_lanes: [(u64, u32); LIVE_LANES],
    /// Every controller's last value (0…127), the controllers some zone listens to (a bit
    /// each), and the controller triggers counted since the last stop — their round robin
    /// and random numbers.
    cc_last: [u8; 128],
    cc_listen: u128,
    cc_count: u32,
    clock: u64,
    serial: u64,
    stolen: u32,
    /// Keys held down (for the first and legato triggers).
    keys_down: u32,
    released_buf: [usize; MAX_VOICES],
    peak: f32,
    /// The parallel render (ADR 0038): a lane per sounding layer, whether each lane's layer
    /// ended in the span, and the layers that ended this block (told to the allocator in
    /// layer order at its end).
    lanes: crate::par::Lanes,
    lane_end: [u16; LANES],
    ended: Box<[bool]>,
    /// Where each layer reads a streamed sample (ADR 0050), the blocks each zone may start
    /// in beyond its head, and the late blocks counted.
    board: std::sync::Arc<stream::Board>,
    starts: std::sync::Arc<stream::Board>,
    late: u32,
    /// Notes that played their head only (too fast to stream: third review #9).
    cut: u32,
    /// Times its voices woke the stream reader (fourth review #1).
    wakes: u32,
    /// r42:tuning — each key's offset in semitones (ADR 0155), scaled by a zone's keytrack
    /// (a drum zone at 0 stays put), and the largest upward one (a streamed zone's mip
    /// reach).
    tuning: [f32; 128],
    tune_up: f32,
    /// r42:strings-rec — the articulation handed for the next note (its id, articulation
    /// and bow codes: `exemplar_art.rs`), the last bow played, and how far into their
    /// samples the layers being started begin (a legato note's, ms).
    pending_art: Option<(u64, u8, u8)>,
    bow_last: u8,
    start_skip_ms: f32,
    /// r45:roll — the plucked-string techniques handed for the next note (ADR 0171), and
    /// the key the last note started on (where a slide comes from).
    pending_pluck: Option<(u64, art::Pluck)>,
    last_key: Option<u8>,
    /// r48:motor — the pan and fine pitch handed for the next note (ADR 0188), and whether
    /// a note has come with one above its key (a streamed zone's reach).
    pending_step: Option<(u64, f32, f32)>,
    /// r48:motor — the pan and fine pitch of the notes held on its one voice, for going back.
    held_steps: crate::held_steps::HeldSteps,
    fine_up: bool,
}

/// The longest span one fork of the parallel render covers, in frames.
const SPAN: usize = 128;
/// Layers the parallel render gives a lane; with more sounding it renders serially.
const LANES: usize = 64;
