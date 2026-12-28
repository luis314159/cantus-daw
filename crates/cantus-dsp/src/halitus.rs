//! Halitus — the saxophone (round 51, ADR 0193): the modal saxophone of the winds' analysis
//! (`tools/soundlab/subjects/winds-sax/modal_sax.py`, its `LATEST`, v27) moved into the engine
//! as `docs/winds/port-plan.md` says. The Python is the reference and this reproduces it:
//!
//! 1. **The bore** per fingering, as modes fitted to its computed input impedance (generated
//!    data, [`data`]), voiced toward the note's harmonics under the lattice's cutoff and given
//!    the first-register balance (v25's [`data::VOICE_TOP`] and [`data::FIRST_DB`], fitted to
//!    the free takes alone: no number from UNSW's data since v25).
//! 2. **The reed loop** ([`reed`]) at twice the output rate, in `f64`: Kergomard's beating
//!    reed, the flow from Bernoulli's quadratic in closed form, the modes as bilinear biquads in
//!    parallel; decimated by scipy's own `resample_poly` filter (10 samples of latency).
//! 3. **The radiation** ([`bore`]): the mouthpiece pressure to a listener 1 m away through the
//!    bell and the open holes, with the dynamic's static tilt and the calibration curve folded
//!    in, 8 192 taps through Aula's zero-latency convolver; then the tilt that moves with the
//!    breath and the vibrato as a ladder of high shelves fitted to the reference's octave bands
//!    (plan §2, option B).
//! 4. **The player** ([`player`]): the tongued attack with its overshoot and push, the
//!    release the anechoic takes have (v27), the breath's wander, drift and sag, the lip's
//!    wander, the pitch's fluctuation, flutter and jitter, the turbulence in the reed channel
//!    («Aire» scales it), the colour's own wander, the jaw's vibrato — the reference's
//!    `controls`, streamed ([`noise`]: the Python draws its noises by FFT, so the engine matches
//!    them in distribution, not in bits); and the breath that leaks past the lips, heard beside
//!    the note (v23). Round 5's terms are per note ([`NoteTerms`]).
//!
//! A saxophone is monophonic: a new note tongues the reed shut on the one before (its bore and
//! radiation ring out) and starts its own attack; one that starts while the last is still held
//! is slurred (round 25: the reed sounds on while the bore's modes slide to the new fingering,
//! `voice::Voice::slur`), as a player's legato, unless `Settings::legato` is off. Growl,
//! subtone and the altissimo are not in the reference and are not invented here (plan §4).
//!
//! The voice runs at 48 kHz, the rate its radiation was computed at; at any other session rate
//! its output is resampled ([`resample`]).

#[path = "halitus_bore.rs"]
pub mod bore;
#[rustfmt::skip]
#[path = "halitus_data.rs"]
pub mod data;
#[path = "halitus_noise.rs"]
pub mod noise;
#[path = "halitus_player.rs"]
pub mod player;
#[path = "halitus_reed.rs"]
pub mod reed;
#[path = "halitus_resample.rs"]
pub mod resample;
#[rustfmt::skip]
#[path = "halitus_tuning.rs"]
pub mod tuning;
#[cfg(test)]
#[path = "halitus_cover_tests.rs"]
mod cover_tests;
#[cfg(test)]
#[path = "halitus_golden_tests.rs"]
mod golden_tests;
#[path = "halitus_guard.rs"]
pub mod guard;
#[cfg(test)]
#[path = "halitus_level_tests.rs"]
mod level_tests;
#[cfg(test)]
#[path = "halitus_tests.rs"]
mod tests;
#[cfg(test)]
#[path = "halitus_tests_engine.rs"]
mod tests_engine;
#[path = "halitus_unit.rs"]
mod unit;
#[path = "halitus_voice.rs"]
pub mod voice;

pub use guard::Shape as GuardShape;
pub use unit::{tel, Halitus};

/// The output rate the voice runs at (its radiation's).
pub const SR: f64 = 48_000.0;
/// The loop's rate.
pub const SR_LOOP: f64 = SR * data::OS as f64;
/// Loop samples between two control ticks (the reference recomputes the modes' detune every
/// 32 loop samples; every slow control is computed there and interpolated).
pub const TICK: usize = 32;
/// Output samples of latency: the decimator's half length (`resample_poly`'s filter is
/// centred; here it is causal).
pub const LATENCY: usize = 10;
/// The dynamics the reference renders, in order.
pub const DYNS: [&str; 5] = ["pp", "p", "mf", "f", "ff"];

/// One note's bore as fitted (before the voicing).
#[derive(Copy, Clone, Debug)]
pub struct NoteData {
    pub midi: u8,
    /// 1: the low register; 2: the second (the register hole open).
    pub register: u8,
    /// The mode nearest the note: what the tuning scales against.
    pub i_note: u8,
    /// The note's nominal frequency, Hz.
    pub f: f64,
    /// The note's own mode, Hz (unscaled).
    pub f_mode: f64,
    /// Each mode's angular frequency (rad/s), Q and weight; `d` the resistive term.
    pub w: &'static [f64],
    pub q: &'static [f64],
    pub c: &'static [f64],
    pub d: f64,
    /// v45: the reed under the lip's load at this note: resonance (Hz), damping (q_r) and the
    /// flow its motion displaces (s).
    pub reed: (f64, f64, f64),
    /// The moving tilt's ladder for this note.
    pub shelf: ShelfLadder,
}

/// Round 5's terms of one note at one dynamic (the reference's per-note tables, resolved by
/// the emitter; p reads pp's row and f ff's).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct NoteTerms {
    /// v21: the mouth pressure's offset on the dynamic's gamma.
    pub dgamma: f64,
    /// v22: the turbulence per note, dB (the jitter follows it down, never up).
    pub noise_db: f64,
    /// v24: the scales on the lip's (zeta) and the breath's (gamma) wander.
    pub wander_z: f64,
    pub wander_g: f64,
    /// v24: the colour's own wander, dB an octave rms: its 1/f part and its slow part.
    pub colour_fast: f64,
    pub colour_slow: f64,
    /// v23: the lip leak's two bands ([`data::LEAK_BANDS`]), dB re the held note; -200: none.
    pub leak_db: [f64; 2],
    /// v51: the air between the partials raised by the change the register curve makes in the
    /// note's radiated partials (dB; 0 without curves per register).
    pub air_db: f64,
    /// v52: the onset at the partials' level (dB), gone with [`data::ONSET_TAU`]; 0: none.
    pub onset_db: f64,
    /// v36, per note since v58: the onset's colour, −A e^(−t/τ) dB an octave from the tongue's
    /// release (A dB an octave, τ ms; A 0: none), turned about the note's power octave.
    pub oc_db: f64,
    pub oc_ms: f64,
    /// v58: the tongue's release lets a burst of air through: the turbulence up by A dB, gone
    /// as e^(−t/τ) after the release (full while the tongue holds the reed); A 0: none.
    pub burst_db: f64,
    pub burst_ms: f64,
    /// v64: the reed's rest opening re the version's, as the factor `a` the embouchure divides
    /// it by: the same mouth pressure `a` times nearer the closing pressure (the dynamic's gamma,
    /// with its offset, times `a`) and the channel's flow coefficient times `zeta_mul` (1 / √a,
    /// computed by the emitter). 1 and 1: none (every multiply then exact).
    pub rest: f64,
    pub zeta_mul: f64,
}

/// A calibration curve: dB at third-octave centres (interpolated in log frequency, held
/// beyond its ends).
#[derive(Copy, Clone, Debug)]
pub struct EqCurve {
    pub fc: &'static [f64],
    pub db: &'static [f64],
}

/// The high shelves standing in for the reference's octave bands: their centres in octaves
/// over the note, and their gains (dB) at each of [`data::DS_GRID`]'s tilts, row by row.
#[derive(Copy, Clone, Debug)]
pub struct ShelfLadder {
    pub pos: &'static [f64],
    pub gains: &'static [f64],
}

/// Which saxophone.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum Instrument {
    /// The alto in E♭: sounding D♭3 to A♭5 (MIDI 49–80).
    #[default]
    Alto,
    /// The tenor in B♭: sounding A♭2 to E♭5 (MIDI 44–75).
    Tenor,
}

impl Instrument {
    pub const ALL: [Instrument; 2] = [Instrument::Alto, Instrument::Tenor];

    pub fn from_index(v: f32) -> Instrument {
        if v.round() >= 1.0 {
            Instrument::Tenor
        } else {
            Instrument::Alto
        }
    }

    pub fn index(self) -> usize {
        match self {
            Instrument::Alto => 0,
            Instrument::Tenor => 1,
        }
    }

    /// The sounding range, MIDI keys (inclusive).
    pub fn range(self) -> (u8, u8) {
        match self {
            Instrument::Alto => (49, 80),
            Instrument::Tenor => (44, 75),
        }
    }

    pub fn notes(self) -> &'static [NoteData] {
        match self {
            Instrument::Alto => data::ALTO,
            Instrument::Tenor => data::TENOR,
        }
    }

    /// Round 5's terms of a key (held at the range's ends) at a dynamic (0 … 4: pp … ff).
    pub fn terms(self, midi: u8, d: usize) -> &'static NoteTerms {
        let t = match self {
            Instrument::Alto => data::ALTO_TERMS,
            Instrument::Tenor => data::TENOR_TERMS,
        };
        let i = (midi.saturating_sub(self.range().0) as usize).min(t.len() - 1);
        &t[i][d.min(4)]
    }

    /// The key a note plays: inside the range, or folded into it by octaves (a saxophone has
    /// no other notes; the telemetry says when it happened).
    pub fn fold(self, key: i32) -> u8 {
        let (lo, hi) = self.range();
        let mut k = key;
        while k < lo as i32 {
            k += 12;
        }
        while k > hi as i32 {
            k -= 12;
        }
        k as u8
    }
}

/// Where the dynamic comes from.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum DynSource {
    /// The note's velocity, at its start.
    #[default]
    Velocity,
    /// A breath controller (CC2), continuously.
    Breath,
    /// The expression pedal (CC11), continuously.
    Expression,
}

impl DynSource {
    pub fn from_index(v: f32) -> DynSource {
        match v.round() as i32 {
            1 => DynSource::Breath,
            2 => DynSource::Expression,
            _ => DynSource::Velocity,
        }
    }
}

/// The voice's settings: what the parameters say, in the DSP's units.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Settings {
    pub instrument: Instrument,
    /// «Aire»: the turbulence in the reed channel, dB over the reference's (0 … 12). At 0
    /// the multiply is skipped.
    pub aire_db: f64,
    /// The jaw's vibrato: depth in cents (0: none, the reference's own branch) and rate, Hz.
    pub vib_cents: f64,
    pub vib_rate: f64,
    /// Fine tuning, cents; transposition, semitones; the pitch bend's range, semitones.
    pub fine_ct: f64,
    pub transpose_st: i32,
    pub bend_st: f64,
    pub dyn_src: DynSource,
    /// The output's gain, dB.
    pub gain_db: f64,
    pub seed: u32,
    /// Round 25: a note that starts while the last is still held is slurred (the reed sounds
    /// on, the fingering changes), as a player's legato; off, every note is tongued.
    pub legato: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            instrument: Instrument::Alto,
            aire_db: 0.0,
            vib_cents: 0.0,
            vib_rate: data::VIB.1,
            fine_ct: 0.0,
            transpose_st: 0,
            bend_st: 2.0,
            dyn_src: DynSource::Velocity,
            gain_db: 0.0,
            seed: 0,
            legato: true,
        }
    }
}

/// The dynamic's position, 0 (pp) … 4 (ff), for a MIDI velocity: the anchors pp 32, p 48,
/// mf 64, f 88, ff 112, linear between them and held beyond.
pub fn dyn_of_velocity(velocity: f32) -> f64 {
    const AT: [f64; 5] = [32.0, 48.0, 64.0, 88.0, 112.0];
    let v = (velocity as f64 * 127.0).clamp(1.0, 127.0);
    if v <= AT[0] {
        return 0.0;
    }
    for i in 0..4 {
        if v <= AT[i + 1] {
            return i as f64 + (v - AT[i]) / (AT[i + 1] - AT[i]);
        }
    }
    4.0
}

/// The MIDI velocity (1 … 127) that plays exactly the dynamic `i` (0 pp … 4 ff).
pub fn velocity_of_dyn(i: usize) -> f32 {
    [32.0, 48.0, 64.0, 88.0, 112.0][i.min(4)] / 127.0
}
