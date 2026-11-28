//! Model 7's pieces in a kit: the drums that are **struck** ([`super::Drum`]) standing where
//! the measured pieces stand, each on its pad's output. A piece is one drum — struck again
//! while it rings, it is the same heads the beater meets, still moving.
//!
//! Round 43, delivery E1: the kick (the measured table 4's place). The other pieces stay
//! measured until their own deliveries.
//!
//! The velocity is the beater's speed: [`kick_data::SPEED`] gives the speed at each of the
//! level law's velocities, chosen so that the struck kick's level follows the measured
//! kick's from the softest stroke to the hardest (`tools/tympanum-phys/emit_kick.py`). What
//! changes with the stroke beyond the level — the contact's length, the glide, the click —
//! is the collision's own.

use super::Drum;
use crate::math;
use crate::pulsus::measured::law::LAW_VELS;

#[path = "pulsus_struck_kick_data.rs"]
pub(crate) mod kick_data;

/// The measured table whose place the struck kick takes.
pub(crate) const KICK_TABLE: u8 = 4;

/// Where a piece's lane goes: `(bus, left, right)`.
pub(crate) type LaneOut<'a> = dyn FnMut(u8, &[f32], &[f32]) + 'a;

/// A hit on a struck piece.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Strike {
    pub table: u8,
    pub bus: u8,
    /// MIDI velocity, 1–127.
    pub vel: f32,
    /// The piece's tuning (a frequency ratio), ring (its decays' factor) and gain.
    pub ratio: f32,
    pub decay: f32,
    pub gain: f32,
}

struct Piece {
    table: u8,
    bus: u8,
    gain: f32,
    drum: Drum,
}

/// Every struck piece of a kit.
pub(crate) struct Bank {
    pieces: Vec<Piece>,
}

/// The beater's speed (m/s) at a velocity: [`kick_data::SPEED`] on a logarithmic scale
/// between the law's velocities.
pub(crate) fn speed(vel: f32) -> f64 {
    let v = vel.clamp(LAW_VELS[0], LAW_VELS[LAW_VELS.len() - 1]);
    let j = LAW_VELS
        .iter()
        .position(|x| *x >= v)
        .unwrap_or(LAW_VELS.len() - 1)
        .max(1);
    let x = ((v - LAW_VELS[j - 1]) / (LAW_VELS[j] - LAW_VELS[j - 1])) as f64;
    let (a, b) = (kick_data::SPEED[j - 1], kick_data::SPEED[j]);
    a * math::exp(x * math::ln(b / a))
}

impl Bank {
    /// Allocates every piece: with the kit, never on the audio thread.
    pub(crate) fn new(sr: f32) -> Bank {
        let sr = if sr > 0.0 { sr } else { 48_000.0 };
        Bank {
            pieces: vec![Piece {
                table: KICK_TABLE,
                bus: 0,
                gain: 1.0,
                drum: Drum::new(&kick_data::spec(), sr),
            }],
        }
    }

    /// A hit; `false` when no struck piece stands in the table's place. Allocation-free.
    pub(crate) fn strike(&mut self, h: &Strike) -> bool {
        let Some(p) = self.pieces.iter_mut().find(|p| p.table == h.table) else {
            return false;
        };
        p.bus = h.bus;
        p.gain = h.gain;
        p.drum.voice(h.ratio as f64, h.decay as f64);
        p.drum.strike(speed(h.vel));
        true
    }

    pub(crate) fn any(&self) -> bool {
        self.pieces.iter().any(|p| p.drum.active())
    }

    pub(crate) fn silence(&mut self) {
        for p in &mut self.pieces {
            p.drum.reset();
        }
    }

    /// Render `left.len()` frames: each sounding piece into the lane (cleared first; a drum's
    /// close microphones are one signal, the same on both sides), then `out(bus, left, right)`.
    /// Returns whether any lane was given.
    pub(crate) fn render(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        out: &mut LaneOut<'_>,
        gain: f32,
    ) -> bool {
        let mut any = false;
        for p in &mut self.pieces {
            if !p.drum.active() {
                continue;
            }
            left.iter_mut().for_each(|x| *x = 0.0);
            let g = p.gain * gain;
            p.drum
                .render_mix(left, kick_data::GAIN[0] * g, kick_data::GAIN[1] * g);
            right.copy_from_slice(left);
            out(p.bus, left, right);
            any = true;
        }
        any
    }
}

impl std::fmt::Debug for Bank {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "struck::kit::Bank({} pieces)", self.pieces.len())
    }
}

impl Clone for Bank {
    fn clone(&self) -> Bank {
        Bank {
            pieces: self
                .pieces
                .iter()
                .map(|p| Piece {
                    table: p.table,
                    bus: p.bus,
                    gain: p.gain,
                    drum: p.drum.clone(),
                })
                .collect(),
        }
    }
}

#[cfg(test)]
#[path = "pulsus_struck_kit_tests.rs"]
mod tests;
