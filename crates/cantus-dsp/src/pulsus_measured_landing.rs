//! r51 (ADR 0200, amended after the owner's ear) — **Spread**: where on the head a measured
//! drum's stick lands, hit by hit.
//!
//! An off-centre stroke is no brighter or darker copy of a centre one: it drives other modes.
//! The head's (1,1), about 1.5 times the fundamental, which a centre stroke barely moves,
//! rises by 5–9 dB, the next centre-driven mode falls, the one after rises. What it changes
//! is measured band by band on the drum's own centre and off-centre strokes at one strength
//! (`tools/tympanum-fit/wires/landing_fit.py`): `Δ(f)`, dB. A hit that lands `x` of the way to
//! that off-centre spot (0 the centre, 1 the spot) moves each mode and band by `x · Δ(f)`.
//!
//! Only a drum with a measurement of its own has it (the jazz kit's snare and toms): one
//! drum's change does not predict another's (the study's transfer test failed), so every
//! other table ignores Spread, and the face says so.

use super::{CENTRES, NB};
use crate::math;

#[path = "pulsus_measured_landing_data.rs"]
mod data;

/// Table `id`'s measured landing, if it has one.
pub(crate) fn of(id: u8) -> Option<Landing> {
    match id {
        21 => Some(Landing(&data::T21)),
        // (the three toms were all measured off the same low tom)
        22 => Some(Landing(&data::T22)),
        23 => Some(Landing(&data::T23)),
        24 => Some(Landing(&data::T24)),
        _ => None,
    }
}

/// A drum's `Δ`, the softer half of the strengths and the harder.
#[derive(Copy, Clone)]
pub(crate) struct Landing(&'static [[i16; NB]; 2]);

/// How far off the centre Spread `s` (0 … 1) may land a hit, 1 being the measured off-centre
/// spot: a steady hand at the default (0.24: 0.30), the measured sloppy hand at 0.62, and at the
/// top twice the measured distance, towards the edge. Past 1 is **extrapolated** (the same
/// change, further), not measured: the owner asked for more at the top.
pub(crate) fn reach(s: f32) -> f32 {
    let s = s.clamp(0.0, 1.0);
    s + s * s
}

/// The two halves' middles, velocity (1 … 127); between them linear, past them held.
const VEL: (f32, f32) = (40.0, 100.0);

impl Landing {
    /// Band `b`'s change at `vel` for a hit `x` of the way off the centre, dB.
    pub(crate) fn band(self, x: f32, vel: f32, b: usize) -> f32 {
        let v = ((vel - VEL.0) / (VEL.1 - VEL.0)).clamp(0.0, 1.0);
        let (s, h) = (f32::from(self.0[0][b]), f32::from(self.0[1][b]));
        0.1 * x * (s + v * (h - s))
    }

    /// The change at `hz` (between the bands, by the octave; past the ends, the end's), dB.
    pub(crate) fn at(self, x: f32, vel: f32, hz: f32) -> f32 {
        let p = (4.0 * math::log2(hz.max(1.0) / CENTRES[0])).clamp(0.0, (NB - 1) as f32);
        let b = (p as usize).min(NB - 2);
        let (lo, hi) = (self.band(x, vel, b), self.band(x, vel, b + 1));
        lo + (p - b as f32) * (hi - lo)
    }
}
