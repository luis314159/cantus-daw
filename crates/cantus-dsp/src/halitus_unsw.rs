//! The two voice constants that derive from UNSW's measured tenor (Chen, Smith & Wolfe 2009,
//! the Music Acoustics site), kept here and nowhere else (`docs/winds/port-plan.md` §6, ADR
//! 0193). The site states **no licence** for its data: the owner is asking the authors. Until
//! they answer, either source can ship — [`BoreSource::Unsw`] is the reference the owner
//! heard (v15), [`BoreSource::Fallback`] is the plan's fallback, v10's colour with v12's
//! calibration, whose numbers owe nothing to UNSW.
//!
//! - `voice_top` (v11): the modes are pulled 70 % of the way onto the note's harmonics only
//!   under the tone-hole lattice's cutoff, where UNSW's tenor resonances stop being harmonic
//!   (760 Hz tenor; the alto's scaled by the bodies' size, 1 014 Hz). The fallback voices to
//!   2.5 kHz, as v10 did.
//! - `first_db` (v15): in the first register the note's own resonance 1.3 dB stronger against
//!   the next, UNSW's second-against-first peak against the computed bore's (median of three
//!   notes). The fallback leaves the computed bore as it is.

/// Which voicing constants (and with them which calibration and tuning tables) the voice
/// uses.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum BoreSource {
    /// v15, as the owner heard it: UNSW-derived `voice_top` and `first_db`.
    #[default]
    Unsw,
    /// v10's colour with v12's calibration: nothing derived from UNSW.
    Fallback,
}

impl BoreSource {
    pub const ALL: [BoreSource; 2] = [BoreSource::Unsw, BoreSource::Fallback];

    /// The source a build ships by default. The owner's decision once the authors answer:
    /// flip this one constant (and nothing else) to ship the fallback.
    pub const SHIPPED: BoreSource = BoreSource::Unsw;

    /// Where the voicing stops, Hz: (alto, tenor).
    pub fn voice_top(self) -> (f64, f64) {
        match self {
            // v11: UNSW's tenor lattice cutoff (760 ± 250 Hz) and the alto's scaled by f_low
            BoreSource::Unsw => (1014.0, 760.0),
            // v10: the plain voicing to 2.5 kHz
            BoreSource::Fallback => (2500.0, 2500.0),
        }
    }

    /// The note's own resonance against the next in the first register, dB.
    pub fn first_db(self) -> f64 {
        match self {
            // v15: UNSW's measured second-against-first peak, against the computed bore's
            BoreSource::Unsw => 1.3,
            BoreSource::Fallback => 0.0,
        }
    }

    /// Whether the calibration curves are v19's (the UNSW voicing's: v14's, with the alto's
    /// loud class moved by Iowa's anechoic pairs) or v12's.
    pub fn uses_v19_eq(self) -> bool {
        self == BoreSource::Unsw
    }

    pub fn index(self) -> usize {
        match self {
            BoreSource::Unsw => 0,
            BoreSource::Fallback => 1,
        }
    }
}
