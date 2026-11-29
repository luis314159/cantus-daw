//! Baking a struck piece (the owner, 2026-11-29; BACKLOG §4c.3): **the physical voice records
//! itself**, layer by layer and take by take, so a piece whose drum is finished costs what a
//! sample costs while the piece still being sculpted goes on being computed.
//!
//! **It drives the real bank.** A take is rendered by [`kit::Bank`] exactly as the kit plays
//! it — the same strike, the same lane, the same chunking — so a baked take *is* the physics,
//! bit for bit, and not a model of it. (Round 43 measured why that matters: a free parametric
//! fit of a recorded hit lands 4.37 dB per cell from it, further than a *different stroke of
//! the same drum*, which is the rung the owner rejected by ear. A bake must never be a fit.)
//!
//! **A take is a stroke, in order.** The struck voice's strokes differ because they wander by
//! their causes — where a stroke lands and how fast, drawn from the piece's own count — so take
//! *k* of a layer is the piece's *k*-th stroke and nothing is drawn on the sound. What a bake
//! cannot do follows from that and is written down, not hidden: after the takes it has, it
//! repeats where the live voice would go on varying; a stroke on a head that is still moving is
//! not in it; and the pieces do not hear each other here (a bake is one piece — never a mix:
//! it is rendered with the others silent, which is what makes it a piece's own file).
//!
//! **Offline only.** This allocates and runs for seconds: it belongs to a job beside the kit,
//! never to the audio thread.

use super::kit;
use crate::pulsus::measured::law::LAW_VELS;
use crate::pulsus::LANE_FRAMES;

/// How long a take must stay under the floor before it is over (ms).
const TAIL_MS: f32 = 20.0;

/// What to bake, and how finely.
#[derive(Clone, Debug, PartialEq)]
pub struct BakeSpec {
    /// The MIDI velocities to bake, one layer each: sorted, without repeats, 1–127.
    pub velocities: Vec<u8>,
    /// Takes a layer. The strokes differ by themselves; this is how many before it repeats.
    pub takes: usize,
    /// The piece as the kit would strike it: its tuning (a frequency ratio), its ring (its
    /// decays' factor) and its gain.
    pub ratio: f32,
    pub decay: f32,
    pub gain: f32,
    /// A take ends once it has been this far under its own peak for [`TAIL_MS`].
    pub floor_db: f32,
    /// And never runs longer than this, whatever it is still doing (s).
    pub longest_s: f32,
}

impl Default for BakeSpec {
    /// Eight layers of the level law's own velocities, three takes each: the grid a recorded
    /// kit is sampled on, from the physics instead of from a room.
    fn default() -> BakeSpec {
        BakeSpec {
            velocities: [1usize, 3, 5, 7, 9, 11, 13, 16]
                .iter()
                .map(|&i| LAW_VELS[i].round().clamp(1.0, 127.0) as u8)
                .collect(),
            takes: 3,
            ratio: 1.0,
            decay: 1.0,
            gain: 1.0,
            floor_db: -96.0,
            longest_s: 8.0,
        }
    }
}

impl BakeSpec {
    /// The velocities sorted, without repeats, each 1–127 — what a bake is actually made on.
    fn layers(&self) -> Vec<u8> {
        let mut v: Vec<u8> = self
            .velocities
            .iter()
            .map(|&x| x.clamp(1, 127))
            .collect::<std::collections::BTreeSet<u8>>()
            .into_iter()
            .collect();
        if v.is_empty() {
            v.push(100);
        }
        v
    }
}

/// A piece, baked: its layers and their takes, in the piece's own lane (one signal, its two
/// microphones already mixed by their gains — what the kit hands on).
#[derive(Clone, Debug, PartialEq)]
pub struct Baked {
    /// The velocity each layer was struck at, ascending.
    pub velocities: Vec<u8>,
    /// Takes a layer.
    pub per_layer: usize,
    /// `layer * per_layer + take`.
    takes: Vec<Vec<f32>>,
}

impl Baked {
    /// Take `k` of `layer` (both wrapped, so a stroke beyond what was baked repeats — the
    /// round robin that stands in for the live voice's endless variation).
    pub fn take(&self, layer: usize, k: usize) -> &[f32] {
        let layers = self.velocities.len().max(1);
        let l = layer.min(layers - 1);
        let t = if self.per_layer == 0 {
            0
        } else {
            k % self.per_layer
        };
        &self.takes[l * self.per_layer + t]
    }

    /// Which layer a velocity plays: the nearest baked one at or under it, else the softest.
    pub fn layer_of(&self, vel: u8) -> usize {
        self.velocities
            .iter()
            .rposition(|&v| v <= vel)
            .unwrap_or_default()
    }

    /// The samples it holds, in bytes (what the face must say before a bake starts).
    pub fn bytes(&self) -> usize {
        self.takes.iter().map(|t| t.len() * 4).sum()
    }

    /// The longest take, in frames.
    pub fn longest(&self) -> usize {
        self.takes.iter().map(|t| t.len()).max().unwrap_or(0)
    }
}

/// Bake the piece standing in `table`'s place, or `None` when none does.
///
/// Offline: it allocates and it renders seconds of sound per take.
pub fn bake(table: u8, spec: &BakeSpec, sr: f32) -> Option<Baked> {
    if !kit::stands_in(table) {
        return None;
    }
    let velocities = spec.layers();
    let per_layer = spec.takes.clamp(1, 16);
    let mut takes = Vec::with_capacity(velocities.len() * per_layer);
    for &vel in &velocities {
        // A layer is a bank of its own, struck from rest: take k is the piece's k-th stroke,
        // which is what makes a baked take the live voice's own stroke to the bit.
        let mut bank = kit::Bank::new(sr);
        for _ in 0..per_layer {
            takes.push(one_take(&mut bank, table, vel, spec, sr)?);
        }
    }
    Some(Baked {
        velocities,
        per_layer,
        takes,
    })
}

/// One stroke on a bank that is at rest, rendered until it is at rest again.
fn one_take(
    bank: &mut kit::Bank,
    table: u8,
    vel: u8,
    spec: &BakeSpec,
    sr: f32,
) -> Option<Vec<f32>> {
    let took = bank.strike(&kit::Strike {
        table,
        bus: 0,
        vel: vel as f32,
        ratio: spec.ratio,
        decay: spec.decay,
        gain: spec.gain,
    });
    if !took {
        return None;
    }
    let longest = ((spec.longest_s.max(0.05) * sr) as usize).max(LANE_FRAMES);
    let (mut l, mut r) = (vec![0.0f32; LANE_FRAMES], vec![0.0f32; LANE_FRAMES]);
    let mut out: Vec<f32> = Vec::with_capacity(sr as usize);
    let mut peak = 0.0f32;
    while out.len() < longest {
        let mut lane: Option<Vec<f32>> = None;
        let sounded = bank.render(
            &mut l,
            &mut r,
            &mut |bus, left, _right| {
                if bus == 0 {
                    lane = Some(left.to_vec());
                }
            },
            1.0,
        );
        match lane {
            Some(x) => {
                for &v in &x {
                    peak = peak.max(v.abs());
                }
                out.extend_from_slice(&x);
            }
            // Nothing sounded: the piece is at rest and the take is whole.
            None => break,
        }
        if !sounded {
            break;
        }
    }
    // The floor **trims what is stored and never stops the render**: a take must advance the
    // piece by the same samples whatever its level, or the next stroke would meet a drum in
    // another state — the snare's wires caught this (their second take differed from the live
    // voice's second stroke while the stop depended on the sound).
    let gate = (peak * crate::math::powf(10.0, spec.floor_db / 20.0)).max(f32::MIN_POSITIVE);
    let quiet = out
        .iter()
        .rev()
        .take_while(|v| v.abs() <= gate)
        .count()
        .min(out.len());
    let tail = ((TAIL_MS * 0.001 * sr) as usize).max(1);
    // Keep the tail that is still over the floor, and one stretch of it besides.
    let keep = out.len().saturating_sub(quiet.saturating_sub(tail));
    out.truncate(keep.max(1));
    Some(out)
}

#[cfg(test)]
#[path = "pulsus_struck_bake_tests.rs"]
mod tests;
