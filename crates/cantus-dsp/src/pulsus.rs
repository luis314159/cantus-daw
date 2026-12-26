//! **Pulsus** — the built-in drum instrument. Pulsus II since round 17.
//!
//! Pads are arranged by pitch, each with its own voice, tuning, level, pan and **choke
//! group**. Named like Firmus: *pulsus* is the Latin for a beat, a striking.
//!
//! ## The voices
//!
//! - **Kick**: Pulsus I's sine with a two-stage pitch fall and a noise click; an **808**
//!   (a resonator that rings down on its own, a little sweep, the *sigh* as it fades);
//!   a **909** (a saw shaped to a near-sine, a deep fast pitch fall, a click of noise and
//!   pulse).
//! - **Snare**: Pulsus I's two tuned bodies and noise with its own decay; a **modal**
//!   snare (the head's membrane modes, wires that rattle while the head moves, a tail).
//! - **Metal**: the 808's six squares through a band-pass and a high-pass (the hat); the
//!   **808 cymbal** (the same six through two bands with their own decays); the **808
//!   cowbell** (two squares, a band-pass, a two-stage decay); a **modal cymbal** (a dense
//!   inharmonic bank and a shimmer that swells before it decays).
//! - **Clap**: band-passed noise re-triggered a few times, then the room.
//! - **Tom**: a modal bank — membrane, bar, wood, plate or bell — struck at a position
//!   with a mallet of a hardness, with the tension glide of a real head.
//! - **Sample**: a file, or up to sixteen velocity-zoned, round-robin layers. Layers ride
//!   along on a synthesized pad too (a synth body with a sampled click).
//!
//! Every voice goes through one **section**: an attack–hold–decay envelope with a curve,
//! a pitch envelope, a filter that follows the envelope, 2× oversampled drive, a transient
//! shaper, velocity to level, tone, pitch and decay, and a choke with its own fade.
//!
//! ## Model 1 and model 2
//!
//! A kit carries a model ([`Pulsus::set_kit`]). **Model 1** is Pulsus I, kept bit-exact so
//! an old project sounds exactly as it did — with its two defects: noise seeded from a
//! per-pad hit count that a seek resets, and a kick based on 45 Hz, 52 cents sharp of F1.
//! **Model 2** seeds everything a hit chooses from the note (its tick, its id, the pad and
//! the kit's seed), so a render from bar 5 equals bars 5… of a render from the top, and
//! tunes the kick so Tune 0 is F1 (43.65 Hz). Model 2 also lets drive reach every voice.
//!
//! ## Choke groups are not a refinement
//!
//! An open hi-hat that a closed hi-hat does not cut is not a hi-hat. Triggering a pad
//! fades every sounding voice in its group over that voice's own fade time; a pad can
//! also be limited to a number of voices (one is a self-choke), and choked by its own
//! note-off.
//!
//! ## Determinism
//!
//! Parameters are captured at the hit, so there is no smoother whose trajectory could
//! depend on where the host split the buffer; time-varying parts (the filter's envelope,
//! the modal glide) update on a grid counted from the hit, never from a block.

use crate::math;
use std::sync::Arc;

#[path = "pulsus_acoustic.rs"]
mod acoustic;
#[path = "pulsus_measured.rs"]
pub(crate) mod measured;
#[path = "pulsus_modal.rs"]
mod modal;
#[path = "pulsus_render.rs"]
mod render;
#[path = "pulsus_shape.rs"]
mod shape;
#[path = "pulsus_start.rs"]
mod start;
// r43:tympanum — model 7, the struck drum.
#[path = "pulsus_struck.rs"]
pub(crate) mod struck;
/// Baking a struck piece — the physical voice recording itself, for a piece whose drum is
/// finished to cost what a sample costs (BACKLOG §4c.3). **Offline**: it allocates and runs
/// for seconds, so it belongs to a job beside the kit and never to the audio thread.
pub use struck::bake;
#[path = "pulsus_voice.rs"]
mod voice;

use shape::{half_band_taps, HALF_TAPS};
use voice::Voice;

/// Pads a kit can have. A pad is a pitch, so this is also the widest a channel rack gets.
pub const MAX_PADS: usize = 32;
/// Simultaneously sounding drums in a model 2 kit (modal voices and layers need room).
pub const MAX_DRUM_VOICES: usize = 48;
/// Pulsus I's pool, which a model 1 kit keeps so it steals exactly as it did.
pub const LEGACY_VOICES: usize = 24;
/// Sample layers per pad, preallocated.
pub const MAX_LAYERS: usize = 16;
/// The length of the lane a pad's voices are summed in (Pulsus III, ADR 0100): a call is
/// cut into chunks of it, which changes no sample (each voice renders sample by sample).
pub const LANE_FRAMES: usize = 256;
/// Where an instrument hands one of its outputs' lanes (ADR 0100): `(bus, offset, left,
/// right)`, the lane `offset` frames into the call, to be added into that bus.
pub type BusOut<'a> = dyn FnMut(u8, usize, &[f32], &[f32]) + 'a;
/// The first kit model that sums each pad on its own lane, the lanes in pad order: what
/// lets a kit split to strips sum to itself to the bit (ADR 0100).
pub const LANES_MODEL: u8 = 3;
/// Where a model 2 kick sits at Tune 0: F1.
pub const KICK_F1_HZ: f32 = 43.653_53;
/// Where a model 1 kick sat: 45 Hz, 52 cents sharp of F1.
pub const KICK_LEGACY_HZ: f32 = 45.0;

/// Which voice a pad is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum DrumVoice {
    Kick,
    Snare,
    /// The metal voice: hat, 808 cymbal, 808 cowbell, modal cymbal.
    HiHat,
    Sample,
    Clap,
    Tom,
}

/// A decoded sample the kit can play: shared frames, so handing one to the audio thread
/// is an atomic increment and never a copy.
///
/// The kit holds one per pad and per layer, and every sounding voice holds a clone of the
/// one it started on, so replacing a sample mid-hit cannot pull the buffer out from under
/// it. The loader's cache (`cantus_engine::samples`) keeps one for the life of the session
/// so that an `Arc` dropped here is never the last.
#[derive(Clone, Debug)]
pub struct SampleRef {
    pub frames: Arc<[f32]>,
    pub rate: f32,
    /// 1 or 2; interleaved when 2.
    pub channels: usize,
}

impl SampleRef {
    pub fn len_frames(&self) -> usize {
        self.frames.len() / self.channels.max(1)
    }

    /// Both channels at a fractional frame position, linearly interpolated (Pulsus I,
    /// model 1). A mono sample answers the same value twice.
    #[inline]
    fn at(&self, pos: f64) -> (f32, f32) {
        let n = self.len_frames();
        if n == 0 {
            return (0.0, 0.0);
        }
        let i = pos.floor() as usize;
        let frac = (pos - i as f64) as f32;
        let j = (i + 1).min(n - 1);
        let ch = self.channels.max(1);
        let l0 = self.frames[i * ch];
        let l1 = self.frames[j * ch];
        let l = l0 + (l1 - l0) * frac;
        if ch >= 2 {
            let r0 = self.frames[i * ch + 1];
            let r1 = self.frames[j * ch + 1];
            (l, r0 + (r1 - r0) * frac)
        } else {
            (l, l)
        }
    }

    /// Both channels by 4-point, 3rd-order Hermite interpolation (model 2): a drum tuned
    /// up an octave no longer rings with the images linear interpolation leaves.
    #[inline]
    fn at_hermite(&self, pos: f64) -> (f32, f32) {
        let n = self.len_frames();
        if n == 0 {
            return (0.0, 0.0);
        }
        let i = pos.floor() as isize;
        let t = (pos - i as f64) as f32;
        let ch = self.channels.max(1);
        let get = |k: isize, c: usize| -> f32 {
            if k < 0 || k as usize >= n {
                0.0
            } else {
                self.frames[k as usize * ch + c.min(ch - 1)]
            }
        };
        let h = |c: usize| {
            let (xm1, x0, x1, x2) = (get(i - 1, c), get(i, c), get(i + 1, c), get(i + 2, c));
            let c1 = 0.5 * (x1 - xm1);
            let c2 = xm1 - 2.5 * x0 + 2.0 * x1 - 0.5 * x2;
            let c3 = 0.5 * (x2 - xm1) + 1.5 * (x0 - x1);
            ((c3 * t + c2) * t + c1) * t + x0
        };
        let l = h(0);
        if ch >= 2 {
            (l, h(1))
        } else {
            (l, l)
        }
    }
}

/// One sample layer of a pad, as the engine hands it over.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct LayerSettings {
    pub vel_lo: u8,
    pub vel_hi: u8,
    pub xfade: u8,
    /// Semitones on top of the pad's.
    pub tune: f32,
    /// Linear.
    pub gain: f32,
    pub pan: f32,
    /// Seconds into the file.
    pub start: f32,
    pub reverse: bool,
}

impl Default for LayerSettings {
    fn default() -> Self {
        LayerSettings {
            vel_lo: 1,
            vel_hi: 127,
            xfade: 0,
            tune: 0.0,
            gain: 1.0,
            pan: 0.0,
            start: 0.0,
            reverse: false,
        }
    }
}

impl LayerSettings {
    /// Equal-power velocity gain; the same law as `cantus_core::PadLayer::velocity_gain`.
    pub fn velocity_gain(&self, velocity: f32) -> f32 {
        let lo = self.vel_lo.min(self.vel_hi) as f32 - 0.5;
        let hi = self.vel_lo.max(self.vel_hi) as f32 + 0.5;
        let w = self.xfade as f32;
        let fade = |d: f32| -> f32 {
            if w <= 0.0 {
                return if d >= 0.0 { 1.0 } else { 0.0 };
            }
            math::sin((d / w + 0.5).clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2)
        };
        let fade_in = if self.vel_lo.min(self.vel_hi) <= 1 {
            1.0
        } else {
            fade(velocity - lo)
        };
        let fade_out = if self.vel_lo.max(self.vel_hi) >= 127 {
            1.0
        } else {
            fade(hi - velocity)
        };
        fade_in * fade_out
    }
}

/// Where a hit comes from: the note's id, its tick and its ordinal (the how-many-th hit
/// of its pitch on the track, from the top of the piece). Live input has no tick and
/// counts its own ordinals.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Hit {
    pub id: u64,
    pub tick: i64,
    pub ordinal: u32,
    /// From the sequencer (reproducible), as opposed to a key pressed live.
    pub sequenced: bool,
    /// r48:motor — the note's own pan (−100…100, added to its pad's) and fine pitch (cents,
    /// ADR 0188). Both 0 touch nothing.
    pub pan: i8,
    pub fine: i8,
}

/// One pad's sound. Mirrored from `cantus_core::DrumPad` by the engine
/// (`cantus_engine::pulsus_kit`) so this crate stays free of internal dependencies.
///
/// Fields a voice does not use are ignored by it. Pulsus II's fields default to the value
/// that changes no sample.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct PadSettings {
    pub voice: DrumVoice,
    /// Semitones. Tunes every frequency in the voice at once.
    pub tune: f32,
    /// Main amplitude decay to −60 dB, in seconds.
    pub decay: f32,
    /// Kick: how far the pitch falls, in semitones.
    pub pitch_drop: f32,
    /// Kick: how fast it falls (to −60 dB of the drop), in seconds.
    pub pitch_decay: f32,
    /// Kick: level of the click transient, 0..=1.
    pub click: f32,
    /// Saturation. Zero is *exactly* clean. A model 1 kit applies it to the kick only.
    pub drive: f32,
    /// Snare: the noise's own decay, in seconds.
    pub noise_decay: f32,
    /// Where the voice's noise or partials sit, Hz.
    pub tone: f32,
    /// Snare: 0 is all body, 1 is all noise.
    pub mix: f32,
    /// Metal: the high-pass that follows the band-pass, Hz.
    pub hp_cutoff: f32,
    /// The user's level trim, linear. Unity is the pad's designed level.
    pub gain: f32,
    /// −1 hard left ..= 1 hard right.
    pub pan: f32,
    /// Choke group. Zero is none.
    pub choke: u8,
    // ---- Pulsus II ------------------------------------------------------------------
    /// The pad's identity in its kit (seeds, round robin, choke on note-off).
    pub id: u16,
    pub model: u8,
    /// Which output the pad plays into: 0 is the kit's own; the engine's multi-out reads
    /// the others ([`Pulsus::process_add_bus`]).
    pub bus: u8,
    pub attack: f32,
    pub hold: f32,
    pub curve: f32,
    /// Semitones and seconds.
    pub pitch_env: f32,
    pub pitch_env_time: f32,
    /// 0 off, 1 low-pass, 2 high-pass, 3 band-pass.
    pub filter: u8,
    pub cutoff: f32,
    pub resonance: f32,
    pub filter_env: f32,
    /// dB.
    pub trans_attack: f32,
    pub trans_sustain: f32,
    pub drive_mode: u8,
    /// Degrees.
    pub phase: f32,
    /// Percent, percent, semitones, percent.
    pub vel_level: f32,
    pub vel_tone: f32,
    pub vel_pitch: f32,
    pub vel_decay: f32,
    /// Seconds.
    pub choke_fade: f32,
    pub choke_on_off: bool,
    pub polyphony: u8,
    /// 0 off, 1 cycle, 2 random, 3 no-repeat.
    pub round_robin: u8,
    pub pedal: bool,
    pub openness: f32,
    pub open_decay: f32,
    pub sigh: f32,
    pub wires: f32,
    pub material: u8,
    pub modes: u8,
    pub damping: f32,
    pub position: f32,
    pub hardness: f32,
    pub glide: f32,
    pub shell: f32,
    pub band_mix: f32,
    /// Seconds.
    pub swell: f32,
    pub bursts: u8,
    /// Seconds.
    pub spacing: f32,
    pub q: f32,
    /// How many of the pad's layers are set.
    pub layer_count: u8,
    /// Model 4 (Tympanum's acoustic voices): how far each hit's strike point strays, 0 … 1.
    pub scatter: f32,
    /// Model 5 (Tympanum's measured cymbals and hats): the table it plays (0 none; 1 the
    /// crash, 2 the hi-hat, 3 the ride, 4 the kick, 5 the snare, 6–8 the toms), with
    /// [`MEASURED_FOOT`] for the hat's foot. A ride's or a snare's `openness` is its zone
    /// (the ride: 0 the bow, 1 the bell; the snare: 0 the head, 0.5 the rimshot, 1 the
    /// sidestick); `click` scales the stick's burst (a kick's beater).
    pub measured: u8,
}

/// A model 5 pad's foot (the pedal's chick), in [`PadSettings::measured`].
pub const MEASURED_FOOT: u8 = 0x80;

impl PadSettings {
    pub fn kick() -> Self {
        PadSettings {
            voice: DrumVoice::Kick,
            tune: 0.0,
            decay: 0.36,
            pitch_drop: 15.5,
            pitch_decay: 0.04,
            click: 0.35,
            drive: 0.2,
            noise_decay: 0.2,
            tone: 1_800.0,
            mix: 0.5,
            hp_cutoff: 7_000.0,
            gain: 1.0,
            pan: 0.0,
            choke: 0,
            id: 0,
            model: 0,
            bus: 0,
            attack: 0.0,
            hold: 0.0,
            curve: 0.0,
            pitch_env: 0.0,
            pitch_env_time: 0.05,
            filter: 0,
            cutoff: 1_000.0,
            resonance: 0.1,
            filter_env: 0.0,
            trans_attack: 0.0,
            trans_sustain: 0.0,
            drive_mode: 0,
            phase: 0.0,
            vel_level: 100.0,
            vel_tone: 50.0,
            vel_pitch: 0.0,
            vel_decay: 0.0,
            choke_fade: 0.004,
            choke_on_off: false,
            polyphony: 0,
            round_robin: 0,
            pedal: false,
            openness: 0.0,
            open_decay: 1.2,
            sigh: 0.3,
            wires: 0.5,
            material: 0,
            modes: 12,
            damping: 0.5,
            position: 0.3,
            hardness: 0.5,
            glide: 1.0,
            shell: 0.5,
            band_mix: 0.5,
            swell: 0.04,
            bursts: 4,
            spacing: 0.01,
            q: 2.0,
            layer_count: 0,
            scatter: 0.06,
            measured: 0,
        }
    }

    pub fn snare() -> Self {
        PadSettings {
            voice: DrumVoice::Snare,
            decay: 0.13,
            noise_decay: 0.19,
            tone: 1_900.0,
            mix: 0.55,
            ..PadSettings::kick()
        }
    }

    pub fn hat(decay: f32) -> Self {
        PadSettings {
            voice: DrumVoice::HiHat,
            decay,
            tone: 9_500.0,
            hp_cutoff: 7_000.0,
            ..PadSettings::kick()
        }
    }

    /// A voice and model at its designed numbers, for tests and the editor's previews.
    pub fn of(voice: DrumVoice, model: u8) -> Self {
        let base = match voice {
            DrumVoice::Snare => PadSettings::snare(),
            DrumVoice::HiHat => PadSettings::hat(0.06),
            _ => PadSettings::kick(),
        };
        PadSettings {
            voice,
            model,
            drive: if voice == DrumVoice::Kick { 0.2 } else { 0.0 },
            ..base
        }
    }
}

impl Default for PadSettings {
    fn default() -> Self {
        PadSettings::kick()
    }
}

/// How loud each shape is before the pad's own trim: the kit's internal balance, kept here
/// so "0 dB" means **as designed** on every pad, and headroom — the loudest pad at full
/// velocity peaks around −6 dBFS.
#[inline]
fn voice_level(voice: DrumVoice, model: u8) -> f32 {
    match (voice, model) {
        // A sample arrives at the level it was recorded at.
        (DrumVoice::Sample, _) => 1.0,
        // Model 4 (Tympanum's acoustic drums and cymbals) levels itself inside.
        (_, 4) => 0.5,
        (DrumVoice::Kick, 0) => 0.50,
        (DrumVoice::Kick, 1) => 0.52,
        (DrumVoice::Kick, _) => 0.48,
        (DrumVoice::Snare, 0) => 0.40,
        (DrumVoice::Snare, _) => 0.185,
        (DrumVoice::HiHat, 0) => 0.25,
        (DrumVoice::HiHat, 1) => 0.135,
        (DrumVoice::HiHat, 2) => 0.32,
        (DrumVoice::HiHat, _) => 0.22,
        (DrumVoice::Clap, _) => 0.48,
        (DrumVoice::Tom, _) => 0.225,
    }
}

/// The kit. Owns a fixed voice pool, a fixed pad table and a fixed layer table; allocates
/// nothing after construction.
#[derive(Clone, Debug)]
pub struct Pulsus {
    sample_rate: f32,
    /// 1 = Pulsus I (bit-exact), 2 = Pulsus II.
    version: u8,
    seed: u32,
    hat_cc: u8,
    hat_invert: bool,
    /// The foot's chick when the pedal closes a ringing hat (Tympanum's `hat.chick`).
    pub chick: bool,
    /// Which model a measured piece plays (Tympanum's `model`): 5, or 6 — a drum's onset
    /// through the stick's contact (ADR 0124's seventh amendment) —, or 7: the pieces that
    /// have a struck drum ([`struck::kit`], round 43: the kick, the snare, the toms) play it,
    /// the others model 6. Set it through [`Self::set_measured_gen`], which is what brings the
    /// struck pieces into being: assigning it here would leave them unallocated and silent.
    measured_gen: u8,
    pads: [PadSettings; MAX_PADS],
    pitches: [u8; MAX_PADS],
    /// One per pad; `None` for a pad that is not a sample or whose file is not loaded.
    samples: Vec<Option<SampleRef>>,
    /// `MAX_LAYERS` per pad, pad-major.
    layers: Vec<LayerSettings>,
    layer_samples: Vec<Option<SampleRef>>,
    pad_count: usize,
    voices: Vec<Voice>,
    counter: u64,
    /// Hits per pad since the last reset: model 1's noise seed.
    hits: [u32; MAX_PADS],
    /// Live hits per pad: the ordinal of a hit that has none from the sequencer.
    live: [u32; MAX_PADS],
    /// The hi-hat pedal's openness, once one has arrived.
    pedal: Option<f32>,
    taps: [f32; HALF_TAPS],
    /// The kit's own gain (ADR 0100 §8): 1.0 is exactly unity and touches nothing.
    gain: f32,
    /// One pad's voices, summed before they join their output (Pulsus III).
    lane_l: Vec<f32>,
    lane_r: Vec<f32>,
    /// Model 5's pieces (Tympanum's measured cymbals), once a kit enables them.
    measured: Option<Box<measured::Bank>>,
    /// Model 7's pieces (the struck drums), allocated with the measured ones.
    struck: Option<Box<struck::kit::Bank>>,
}

impl Pulsus {
    pub fn new(sample_rate: f32) -> Self {
        Pulsus {
            sample_rate,
            version: 1,
            seed: 1,
            hat_cc: 4,
            hat_invert: false,
            chick: true,
            measured_gen: 5,
            pads: [PadSettings::kick(); MAX_PADS],
            pitches: [0; MAX_PADS],
            samples: vec![None; MAX_PADS],
            layers: vec![LayerSettings::default(); MAX_PADS * MAX_LAYERS],
            layer_samples: vec![None; MAX_PADS * MAX_LAYERS],
            pad_count: 0,
            voices: (0..MAX_DRUM_VOICES)
                .map(|_| Voice::new(sample_rate))
                .collect(),
            counter: 0,
            hits: [0; MAX_PADS],
            live: [0; MAX_PADS],
            pedal: None,
            taps: half_band_taps(),
            gain: 1.0,
            lane_l: vec![0.0; LANE_FRAMES],
            lane_r: vec![0.0; LANE_FRAMES],
            measured: None,
            struck: None,
        }
    }

    pub fn sample_rate(&self) -> f32 {
        self.sample_rate
    }

    pub fn pad_count(&self) -> usize {
        self.pad_count
    }

    /// The kit's model, seed and hi-hat pedal controller. Called once per snapshot.
    /// Give every voice the state model 4 (Tympanum's acoustic drums and cymbals) plays
    /// with. Allocates: call it with the kit, never on the audio thread. A kit that never
    /// calls it plays a model 4 pad as silence.
    pub fn enable_acoustic(&mut self) {
        for v in &mut self.voices {
            if v.ac.is_none() {
                v.ac = Some(Box::new(acoustic::Acoustic::new(self.sample_rate)));
            }
        }
    }

    /// Give the kit model 5's pieces (Tympanum's measured cymbals and hats). Allocates:
    /// with the kit, never on the audio thread. Without it a model 5 pad is silent.
    pub fn enable_measured(&mut self) {
        if self.measured.is_none() {
            self.measured = Some(Box::new(measured::Bank::new(self.sample_rate)));
        }
    }

    /// Which generation the measured pads play: 5 the tables as they were recorded, 6 their
    /// onsets through the stick's own contact, 7 the **struck** pieces where one stands in a
    /// table's place (ADR 0168). **Allocates** the struck pieces the first time it reaches 7 —
    /// so call it with the kit, never on the audio thread — and not before: their modes and
    /// their landing-place tables are about 1.8 MB a unit, which every Tympanum used to carry
    /// whatever it played (the checkpoints' budget test caught it, round 43).
    pub fn set_measured_gen(&mut self, gen: u8) {
        self.measured_gen = gen;
        if gen >= 7 && self.struck.is_none() {
            self.struck = Some(Box::new(struck::kit::Bank::new(self.sample_rate)));
        }
    }

    // r45:tympanum — the bell family (round 45, second pass).
    /// Whether the struck ride's bell plays the bell's own family of modes (round 45, second
    /// pass) instead of the bow's modes driven as the bell zone's table says. Off until the
    /// owner has heard both; a no-op before model 7 has built the struck pieces. Off the audio
    /// thread, with the kit.
    pub fn set_bell_family(&mut self, on: bool) {
        if let Some(b) = self.struck.as_mut() {
            b.set_bell_family(on);
        }
    }

    // r45:tympanum — the plates back to the recordings (ADR 0174, third amendment).
    /// Whether the struck plates take their tables' hits under model 7 — **off**: the owner told
    /// the struck ride from the recording blind (2026-12-06), so the cymbals play their recorded
    /// tables until a plate passes his ear. Research only (the plate's tests and the `tune`
    /// feature, `research/cymbals-model7/next-plan.md`), never a user setting. A no-op before
    /// model 7 has built the struck pieces; off the audio thread, with the kit, before its pads.
    /// **Allocates** the plates when turned on (a shipped bank never builds them, ~306 KB a
    /// ride) and frees them when turned off.
    #[cfg(any(test, feature = "tune"))]
    pub fn set_struck_plates(&mut self, on: bool) {
        if let Some(b) = self.struck.as_mut() {
            b.set_plates(on);
        }
    }

    /// Whether a struck piece takes this measured table's hits (model 7, and a piece stands
    /// there): what the kit's microphone paths ask before they hear a table as one object.
    pub fn struck_stands_in(&self, table: u8) -> bool {
        self.measured_gen >= 7 && self.struck.as_deref().is_some_and(|k| k.stands_in(table))
    }

    /// What [`Self::set_measured_gen`] was given.
    pub fn measured_gen(&self) -> u8 {
        self.measured_gen
    }

    /// Give the struck piece standing in `table`'s place its **bake** — what it recorded of
    /// itself ([`bake`], BACKLOG §4c.3) — so it costs what a sample costs; `None` gives the
    /// live voice back. `false` when model 7 is not on or no piece stands there.
    ///
    /// **Off the audio thread, with the kit**: the `Arc` it drops could be freed here. Keep a
    /// clone of every bake handed over for as long as the kit plays (the hybrid residual's
    /// rule, `tympanum_hybrid`), and the drop is never the last.
    pub fn set_baked(
        &mut self,
        table: u8,
        piece: u8,
        b: Option<std::sync::Arc<bake::Baked>>,
    ) -> bool {
        match self.struck.as_deref_mut() {
            Some(k) => k.set_baked(table, piece, b),
            None => false,
        }
    }

    /// Whether this kit piece is playing a bake.
    pub fn is_baked(&self, table: u8, piece: u8) -> bool {
        self.struck
            .as_deref()
            .is_some_and(|k| k.baked(table, piece))
    }

    /// A hit on a measured pad under model 7: the struck piece standing in its table's
    /// place takes it, if there is one.
    fn strike_struck(&mut self, s: &PadSettings, velocity: u8, openness: f32) -> bool {
        if self.measured_gen < 7 {
            return false;
        }
        let Some(k) = self.struck.as_deref_mut() else {
            return false;
        };
        // r45:tympanum — where it lands on a plate (a ride's zone); nothing to a drum.
        k.strike_at(
            &struck::kit::Strike {
                table: s.measured & !MEASURED_FOOT,
                // Which piece of the kit it is: two toms that ask for one table are two drums.
                piece: s.bus,
                bus: s.bus,
                vel: velocity.clamp(1, 127) as f32,
                ratio: math::exp2(s.tune / 12.0),
                decay: s.decay,
                gain: s.gain,
            },
            openness,
        )
    }

    /// A hand on the struck plate standing in this pad's table's place (model 7), if one is.
    fn grab_struck(&mut self, s: &PadSettings) {
        if self.measured_gen < 7 {
            return;
        }
        if let Some(k) = self.struck.as_deref_mut() {
            k.grab(s.measured & !MEASURED_FOOT, s.bus);
        }
    }

    pub fn set_kit(&mut self, version: u8, seed: u32, hat_cc: u8, hat_invert: bool) {
        self.version = version.max(1);
        self.seed = seed;
        self.hat_cc = hat_cc;
        self.hat_invert = hat_invert;
    }

    pub fn version(&self) -> u8 {
        self.version
    }

    /// How many pads the kit has. Called once per snapshot from the audio thread, which is
    /// why the table is fixed-size and written in place rather than replaced.
    pub fn set_pad_count(&mut self, n: usize) {
        self.pad_count = n.min(MAX_PADS);
    }

    pub fn set_pad(&mut self, index: usize, pitch: u8, settings: &PadSettings) {
        if index >= MAX_PADS {
            return;
        }
        self.pitches[index] = pitch;
        self.pads[index] = *settings;
        // A pad's ringing voices follow it to its output and its place (Pulsus III): a
        // pad is heard where it is routed now, all of it, and sums on its own lane.
        for v in &mut self.voices {
            if v.active && v.pad_id == settings.id {
                v.bus = settings.bus;
                v.pad = index as u8;
            }
        }
    }

    /// The kit's own gain, linear (ADR 0100 §8). Model 3 applies it to each pad's lane
    /// before the sum — so a split kit is still its unsplit self to the bit — and models 1
    /// and 2 to each voice; at 1.0 nothing is multiplied.
    pub fn set_gain(&mut self, gain: f32) {
        self.gain = if gain.is_finite() { gain.max(0.0) } else { 1.0 };
    }

    /// Whether the kit sums each pad on its own lane (model 3 and later, ADR 0100).
    pub fn lanes(&self) -> bool {
        self.version >= LANES_MODEL
    }

    /// Give a pad its sample (or take it away). An `Arc` clone in, an `Arc` drop out.
    pub fn set_sample(&mut self, index: usize, sample: Option<SampleRef>) {
        if index < MAX_PADS {
            self.samples[index] = sample;
        }
    }

    /// Set layer `layer` of pad `index`. The pad's `layer_count` says how many are used.
    pub fn set_layer(
        &mut self,
        index: usize,
        layer: usize,
        settings: &LayerSettings,
        sample: Option<SampleRef>,
    ) {
        if index < MAX_PADS && layer < MAX_LAYERS {
            let at = index * MAX_LAYERS + layer;
            self.layers[at] = *settings;
            self.layer_samples[at] = sample;
        }
    }

    pub fn active_voices(&self) -> usize {
        self.voices.iter().filter(|v| v.active).count()
    }

    fn pad_of(&self, pitch: u8) -> Option<usize> {
        (0..self.pad_count).find(|i| self.pitches[*i] == pitch)
    }

    /// r48:motor — the bus of the pad on `pitch` (a Tympanum pad's piece).
    pub fn bus_of(&self, pitch: u8) -> Option<u8> {
        self.pad_of(pitch).map(|i| self.pads[i].bus)
    }

    /// The openness a hit on `pitch` would strike with now (the pedal's for a hi-hat pad,
    /// else the pad's own): what Tympanum's hybrid voice chooses a hat's state by.
    /// r40:drums-hyb
    pub fn hat_openness(&self, pitch: u8) -> f32 {
        match self.pad_of(pitch) {
            Some(i) if self.pads[i].pedal => self.pedal.unwrap_or(self.pads[i].openness),
            Some(i) => self.pads[i].openness,
            None => 0.0,
        }
    }

    fn voice_limit(&self) -> usize {
        if self.version <= 1 {
            LEGACY_VOICES
        } else {
            MAX_DRUM_VOICES
        }
    }

    /// Trigger the pad mapped to `pitch` from live input (or a caller with no note
    /// position). A pitch with no pad is silently ignored — a kit is not a keyboard.
    pub fn note_on(&mut self, pitch: u8, velocity: u8, tag: u64) {
        self.trigger(
            pitch,
            velocity,
            Hit {
                id: tag,
                ..Hit::default()
            },
        );
    }

    /// Trigger the pad mapped to `pitch` for a note at a known place in the piece.
    pub fn trigger(&mut self, pitch: u8, velocity: u8, hit: Hit) {
        let Some(pad) = self.pad_of(pitch) else {
            return;
        };
        self.counter += 1;
        let counter = self.counter;
        self.hits[pad] = self.hits[pad].wrapping_add(1);
        let legacy_hit = self.hits[pad];
        let mut s = self.pads[pad];
        // r48:motor — the note's own pan and pitch (ADR 0188).
        if hit.pan != 0 {
            s.pan = (s.pan + f32::from(hit.pan) / 100.0).clamp(-1.0, 1.0);
        }
        if hit.fine != 0 {
            s.tune += f32::from(hit.fine) / 100.0;
        }
        // The choke runs before the voice is allocated, so a pad can cut its own earlier
        // hit and then take the voice it freed. Each choked voice fades over its own
        // pad's time (Pulsus I's 4 ms unless the pad says otherwise).
        if s.choke != 0 {
            for v in &mut self.voices {
                if v.active && v.choke == s.choke {
                    v.choke_now();
                }
            }
        }
        if s.polyphony > 0 {
            self.limit_polyphony(s.id, s.polyphony as usize);
        }
        let ordinal = if hit.sequenced {
            hit.ordinal
        } else {
            self.live[pad] = self.live[pad].wrapping_add(1);
            self.live[pad] - 1
        };
        let where_ = if hit.sequenced {
            hit.tick
        } else {
            counter as i64
        };
        let ctx = start::HitCtx {
            legacy: self.version <= 1,
            pad_index: pad,
            legacy_hit,
            seed: shape::hit_seed(self.seed, s.id, where_, hit.id),
            velocity,
            age: counter,
            note_id: hit.id,
            openness: if s.pedal {
                self.pedal.unwrap_or(s.openness)
            } else {
                s.openness
            },
        };
        if s.model == 5 {
            if s.measured & MEASURED_FOOT == 0 && self.strike_struck(&s, velocity, ctx.openness) {
                return;
            }
            // A measured piece: its object takes the hit (and chokes its own ring).
            if let Some(m) = self.measured.as_deref_mut() {
                m.strike(&measured::Strike {
                    table: s.measured & !MEASURED_FOOT,
                    bus: s.bus,
                    vel: velocity.clamp(1, 127) as f32,
                    openness: ctx.openness,
                    foot: s.measured & MEASURED_FOOT != 0,
                    seed: ctx.seed,
                    ratio: math::exp2(s.tune / 12.0),
                    decay: s.decay,
                    gain: s.gain,
                    click: s.click,
                    tilt: s.position,
                    spread: s.scatter,
                    wires: s.wires,
                    gen: self.measured_gen.min(6),
                });
            }
            return;
        }
        let has_layers = s.layer_count > 0;
        // A sample pad with layers plays the layers; every other pad plays its voice, and
        // its layers ride along.
        if !(s.voice == DrumVoice::Sample && has_layers) {
            let idx = self.pick_voice();
            let sample = self.samples[pad].clone();
            self.voices[idx].start(&s, &ctx, sample, self.sample_rate);
        }
        if has_layers {
            self.start_layers(pad, &s, &ctx, ordinal);
        }
    }

    /// Voices a pad already holds beyond its polyphony fade out, oldest first.
    fn limit_polyphony(&mut self, id: u16, poly: usize) {
        loop {
            let mut count = 0;
            let mut oldest: Option<usize> = None;
            for (i, v) in self.voices.iter().enumerate() {
                if v.active && v.primary && !v.choking && v.pad_id == id {
                    count += 1;
                    if oldest.is_none_or(|o| self.voices[o].age > v.age) {
                        oldest = Some(i);
                    }
                }
            }
            match oldest {
                Some(o) if count >= poly => {
                    let note = self.voices[o].note_id;
                    // A hit's layers go with it.
                    for v in &mut self.voices {
                        if v.active && v.pad_id == id && v.note_id == note && !v.choking {
                            v.choke_now();
                        }
                    }
                }
                _ => return,
            }
        }
    }

    fn start_layers(&mut self, pad: usize, s: &PadSettings, ctx: &start::HitCtx, ordinal: u32) {
        let n = (s.layer_count as usize).min(MAX_LAYERS);
        let base = pad * MAX_LAYERS;
        let vel = ctx.velocity.clamp(1, 127) as f32;
        let mut first = true;
        for k in 0..n {
            let zone = self.layers[base + k];
            let key = (zone.vel_lo, zone.vel_hi);
            // Each zone once, at its first layer.
            if (0..k).any(|j| {
                let o = self.layers[base + j];
                (o.vel_lo, o.vel_hi) == key
            }) {
                continue;
            }
            let g = zone.velocity_gain(vel);
            if g <= 0.0 {
                continue;
            }
            let members = (k..n).filter(|j| {
                let o = self.layers[base + j];
                (o.vel_lo, o.vel_hi) == key
            });
            let count = members.clone().count();
            let pick = if s.round_robin == 0 {
                None
            } else {
                let seed = shape::mix64(
                    ((self.seed as u64) << 24) ^ ((s.id as u64) << 8) ^ zone.vel_lo as u64,
                );
                Some(shape::round_robin(s.round_robin, count, ordinal, seed))
            };
            for (m, j) in members.enumerate() {
                if pick.is_some_and(|p| p != m) {
                    continue;
                }
                let Some(sample) = self.layer_samples[base + j].clone() else {
                    continue;
                };
                let layer = self.layers[base + j];
                let idx = self.pick_voice();
                let primary = first && s.voice == DrumVoice::Sample;
                self.voices[idx].start_layer(s, ctx, &layer, g, sample, primary, self.sample_rate);
                first = false;
            }
        }
    }

    /// A note-off chokes the pad's hit when the pad asks for it (a held pedal, a cymbal
    /// grabbed). Otherwise a drum has no note-off worth aiming at.
    pub fn note_off(&mut self, pitch: u8, tag: u64) {
        let Some(pad) = self.pad_of(pitch) else {
            return;
        };
        let s = self.pads[pad];
        if !s.choke_on_off {
            return;
        }
        if s.model == 5 {
            if let Some(m) = self.measured.as_deref_mut() {
                m.choke_bus(s.bus, s.measured & !MEASURED_FOOT);
            }
            self.grab_struck(&s);
            return;
        }
        for v in &mut self.voices {
            if v.active && v.pad_id == s.id && v.note_id == tag && !v.choking {
                v.choke_now();
            }
        }
    }

    /// A controller from live MIDI, value 0…1. The kit's hi-hat pedal (CC4 unless the kit
    /// says otherwise) opens and closes every metal pad that follows it, continuously; a
    /// pedal closing on a ringing hat chokes it with the foot's chick.
    pub fn controller(&mut self, cc: u8, value: f32) {
        if cc != self.hat_cc || !value.is_finite() {
            return;
        }
        let v = value.clamp(0.0, 1.0);
        let open = if self.hat_invert { 1.0 - v } else { v };
        let before = self.pedal.replace(open);
        let closing = before.is_some_and(|b| b >= 0.35) && open < 0.1;
        let mut chick = [false; MAX_PADS];
        for voice in &mut self.voices {
            if !voice.active || !voice.pedal || voice.choking {
                continue;
            }
            if closing {
                voice.choke_now();
                if let Some(i) = (0..self.pad_count).find(|i| self.pads[*i].id == voice.pad_id) {
                    chick[i] = true;
                }
            } else {
                voice.set_openness(open);
            }
        }
        // Model 5's hats: the pedal closing chokes a ringing hat, and its foot claps.
        if let Some(m) = self.measured.as_deref_mut() {
            if closing {
                // One chick per hat (its closed and open pads share the piece).
                for i in 0..self.pad_count {
                    let p = &self.pads[i];
                    let first = !(0..i).any(|j| {
                        chick[j] && self.pads[j].bus == p.bus && self.pads[j].measured == p.measured
                    });
                    if p.model == 5 && p.pedal && first && m.ringing(p.bus, p.measured) {
                        chick[i] = true;
                    }
                }
            }
            m.pedal(open);
        }
        if closing && self.chick {
            let speed = before.unwrap_or(1.0) - open;
            let velocity = (40.0 + 70.0 * speed).clamp(1.0, 127.0) as u8;
            for (i, hit) in chick.iter().enumerate().take(self.pad_count) {
                if *hit {
                    self.chick(i, velocity);
                }
            }
        }
    }

    /// The foot closing the hats: a short, closed hit of the pad.
    fn chick(&mut self, pad: usize, velocity: u8) {
        self.counter += 1;
        let mut s = self.pads[pad];
        if s.model == 5 {
            let seed = shape::hit_seed(self.seed, s.id, self.counter as i64, u64::MAX - 1);
            if let Some(m) = self.measured.as_deref_mut() {
                m.strike(&measured::Strike {
                    table: s.measured & !MEASURED_FOOT,
                    bus: s.bus,
                    vel: velocity as f32,
                    openness: 0.0,
                    foot: true,
                    seed,
                    ratio: math::exp2(s.tune / 12.0),
                    decay: s.decay,
                    gain: s.gain,
                    click: s.click,
                    tilt: s.position,
                    // (the foot is no stick: it lands where it lands)
                    spread: 0.0,
                    wires: 1.0,
                    gen: self.measured_gen.min(6),
                });
            }
            return;
        }
        s.openness = 0.0;
        s.pedal = false;
        s.decay = s.decay.min(0.035);
        s.choke = 0;
        s.layer_count = 0;
        let ctx = start::HitCtx {
            legacy: self.version <= 1,
            pad_index: pad,
            legacy_hit: 0,
            seed: shape::hit_seed(self.seed, s.id, self.counter as i64, u64::MAX - 1),
            velocity,
            age: self.counter,
            note_id: u64::MAX - 1,
            openness: 0.0,
        };
        let idx = self.pick_voice();
        self.voices[idx].start(&s, &ctx, None, self.sample_rate);
        // The chick is itself in the pad's group, so the next open hit cuts it.
        self.voices[idx].choke = self.pads[pad].choke;
    }

    /// Transport stop, a seek, a loop wrap: every note is released. One-shots have no gate to
    /// release, so their tails ring out; a pad that chokes on its note-off (a cymbal grabbed)
    /// is let go exactly as its note-off would let it go — its note-off will not come now
    /// (round 37: it rang on past a stop, held).
    pub fn all_notes_off(&mut self) {
        if let Some(m) = self.measured.as_deref_mut() {
            for p in &self.pads[..self.pad_count] {
                if p.model == 5 && p.choke_on_off {
                    m.choke_bus(p.bus, p.measured & !MEASURED_FOOT);
                }
            }
        }
        if self.measured_gen >= 7 {
            if let Some(k) = self.struck.as_deref_mut() {
                for p in &self.pads[..self.pad_count] {
                    if p.model == 5 && p.choke_on_off {
                        k.grab(p.measured & !MEASURED_FOOT, p.bus);
                    }
                }
            }
        }
        for v in &mut self.voices {
            if !v.active || v.choking {
                continue;
            }
            let pad = &self.pads[(v.pad as usize).min(MAX_PADS - 1)];
            if pad.id == v.pad_id && pad.choke_on_off {
                v.choke_now();
            }
        }
    }

    /// Hard reset: silence immediately and clear every voice (seek, render start).
    pub fn reset(&mut self) {
        for v in &mut self.voices {
            v.silence();
        }
        if let Some(m) = self.measured.as_deref_mut() {
            m.silence();
        }
        if let Some(k) = self.struck.as_deref_mut() {
            k.silence();
        }
        self.forget_hits();
    }

    /// Forget the live hits counted so far (the next unsequenced hit is drawn as a new
    /// unit's first): what a unit that has come to rest does, so it is as good as new
    /// (Tympanum, round 40's close). No allocation.
    pub fn forget_hits(&mut self) {
        self.counter = 0;
        self.hits = [0; MAX_PADS];
        self.live = [0; MAX_PADS];
    }

    fn pick_voice(&self) -> usize {
        let pool = &self.voices[..self.voice_limit()];
        if let Some(i) = pool.iter().position(|v| !v.active) {
            return i;
        }
        // Steal the quietest voice rather than the oldest: a kick's tail is worth more
        // than a hat that has all but finished, whichever of the two started first.
        pool.iter()
            .enumerate()
            .min_by(|(_, a), (_, b)| {
                a.amp
                    .partial_cmp(&b.amp)
                    .unwrap_or(std::cmp::Ordering::Equal)
                    .then_with(|| a.age.cmp(&b.age))
            })
            .map(|(i, _)| i)
            .unwrap_or(0)
    }

    /// Render into `left`/`right`, **adding**. Returns `false` when nothing was added.
    ///
    /// Stereo, because a pad carries its own pan: a kit is a dozen sources on one track,
    /// and placing them relative to each other is part of the instrument. A model 3 kit
    /// sums each pad on its own lane and the lanes in pad order ([`Self::process_buses`]),
    /// whatever its outputs; older models sum every voice in voice order, as they always did.
    pub fn process_add(&mut self, left: &mut [f32], right: &mut [f32]) -> bool {
        if self.lanes() {
            let n = left.len().min(right.len());
            let (left, right) = (&mut left[..n], &mut right[..n]);
            return self.process_buses(n, &mut |_, at, a, b| {
                add_into(&mut left[at..at + a.len()], a);
                add_into(&mut right[at..at + b.len()], b);
            });
        }
        self.process_add_bus(None, left, right)
    }

    /// Render `n` frames lane by lane (Pulsus III, ADR 0100): for each stretch of up to
    /// [`LANE_FRAMES`], each pad's voices in voice order into a lane that starts at +0.0,
    /// then `out(bus, offset, left, right)` with that lane — pads in kit order, so a kit
    /// whose pads all play into one output and a kit whose pads each play into their own
    /// receive the very same lanes, in the very same order. Each voice is rendered exactly
    /// once. Returns whether any lane was given. No allocation.
    pub fn process_buses(&mut self, n: usize, out: &mut BusOut<'_>) -> bool {
        let measured = self.measured.as_deref().is_some_and(|m| m.any())
            || self.struck.as_deref().is_some_and(|k| k.any());
        if n == 0 || (!measured && !self.voices.iter().any(|v| v.active)) {
            return false;
        }
        let taps = &self.taps;
        let mut any = false;
        let mut at = 0;
        while at < n {
            let c = (n - at).min(LANE_FRAMES);
            for pad in 0..MAX_PADS as u8 {
                // The pad's voices on one bus; a voice still ringing on another (a pad
                // removed under it) closes the lane and opens the next.
                let mut lane: Option<u8> = None;
                for v in self.voices.iter_mut() {
                    if !v.active || v.pad != pad {
                        continue;
                    }
                    if lane.is_some_and(|b| b != v.bus) {
                        if let Some(b) = lane {
                            scale(&mut self.lane_l[..c], &mut self.lane_r[..c], self.gain);
                            out(b, at, &self.lane_l[..c], &self.lane_r[..c]);
                        }
                        lane = None;
                    }
                    if lane.is_none() {
                        self.lane_l[..c].iter_mut().for_each(|x| *x = 0.0);
                        self.lane_r[..c].iter_mut().for_each(|x| *x = 0.0);
                        lane = Some(v.bus);
                        any = true;
                    }
                    for (l, r) in self.lane_l[..c].iter_mut().zip(self.lane_r[..c].iter_mut()) {
                        let Some((a, b)) = v.render(taps) else {
                            break;
                        };
                        *l += a * v.gain_l;
                        *r += b * v.gain_r;
                        if !v.advance() {
                            break;
                        }
                    }
                }
                if let Some(b) = lane {
                    scale(&mut self.lane_l[..c], &mut self.lane_r[..c], self.gain);
                    out(b, at, &self.lane_l[..c], &self.lane_r[..c]);
                }
            }
            // Model 5's pieces after the pads, in object order, each on its own lane: its
            // main plus and less its side (a plate heard from two sides).
            if let Some(m) = self.measured.as_deref_mut() {
                let g = self.gain;
                any |= m.render(
                    &mut self.lane_l[..c],
                    &mut self.lane_r[..c],
                    &mut |bus, l, r| out(bus, at, l, r),
                    g,
                );
            }
            // Model 7's struck pieces after them, each on its own lane.
            if let Some(k) = self.struck.as_deref_mut() {
                let g = self.gain;
                any |= k.render(
                    &mut self.lane_l[..c],
                    &mut self.lane_r[..c],
                    &mut |bus, l, r| out(bus, at, l, r),
                    g,
                );
            }
            at += c;
        }
        any
    }

    /// Render only the voices of pads on output `bus` (`None`: every voice), in voice
    /// order — the sum of models 1 and 2. The engine's per-pad outputs use
    /// [`Self::process_buses`], which renders every bus in one sweep.
    pub fn process_add_bus(
        &mut self,
        bus: Option<u8>,
        left: &mut [f32],
        right: &mut [f32],
    ) -> bool {
        let n = left.len().min(right.len());
        if n == 0
            || !self
                .voices
                .iter()
                .any(|v| v.active && bus.is_none_or(|b| v.bus == b))
        {
            return false;
        }
        let taps = &self.taps;
        let g = self.gain;
        for v in &mut self.voices {
            if !v.active || bus.is_some_and(|b| v.bus != b) {
                continue;
            }
            // The kit's gain on each voice (models 1 and 2 have no lanes); at unity the
            // very same products as before.
            let (gl, gr) = if g == 1.0 {
                (v.gain_l, v.gain_r)
            } else {
                (v.gain_l * g, v.gain_r * g)
            };
            for (l, r) in left[..n].iter_mut().zip(right[..n].iter_mut()) {
                let Some((a, b)) = v.render(taps) else {
                    break;
                };
                *l += a * gl;
                *r += b * gr;
                if !v.advance() {
                    break;
                }
            }
        }
        true
    }
}

/// A lane times the kit's gain; nothing at unity.
#[inline]
fn scale(l: &mut [f32], r: &mut [f32], g: f32) {
    if g != 1.0 {
        l.iter_mut().for_each(|x| *x *= g);
        r.iter_mut().for_each(|x| *x *= g);
    }
}

/// `into[i] += from[i]`.
#[inline]
fn add_into(into: &mut [f32], from: &[f32]) {
    for (o, x) in into.iter_mut().zip(from) {
        *o += *x;
    }
}

#[cfg(test)]
#[path = "pulsus_lanes_tests.rs"]
mod lanes_tests;
#[cfg(test)]
#[path = "pulsus_legacy_tests.rs"]
mod legacy_tests;
#[cfg(test)]
#[path = "pulsus_tests.rs"]
mod tests;
