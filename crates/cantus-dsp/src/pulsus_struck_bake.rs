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
//! not in it; and a baked piece cannot **answer** the others (what the kick's sound does to a
//! snare's wires depends on where those wires were, which no file can hold) — so the snare is
//! the last piece to bake and the kick the first.
//!
//! **But a baked piece still drives the others.** Beside its sound, a take keeps the air the
//! piece pushed out while it was rendered — the model's own `ρ₀ Q̈ / 4π` source, what the other
//! pieces hear through [`kit::Bank`]'s exchange — so a baked kick leaves a live snare's buzz
//! under it unchanged, to the bit. A bake is still one piece and never a mix: it is rendered
//! with the others silent, which is what makes it a piece's own file.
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
            // Where a sampled kit trims, with headroom: −72 dB under the stroke's own peak is
            // under anything else in a mix, and the take is the live voice to the bit
            // everywhere above it. Measured (`bake_weight`, round 43): at −96 dB a kick is
            // 70 MB and a floor tom 60; at −72 dB a kick 23.7 MB, a snare 5, a rack tom 15
            // and a floor tom 39.
            //
            // The kick ran the whole five seconds here until its tail was measured against two
            // recorded kits and its low losses fitted again with the tail in the judge
            // (`docs/round43/tympanum.md`, BACKLOG §4c.3 item 4): it now comes to rest in
            // 3.33 s, which is the piece telling the truth about itself and not a trim.
            floor_db: -72.0,
            longest_s: 5.0,
        }
    }
}

impl BakeSpec {
    /// Takes a layer, as a bake really makes them: at least one, at most sixteen. Part of a
    /// bake's identity for the same reason [`Self::layers`] is.
    pub fn per_layer(&self) -> usize {
        self.takes.clamp(1, 16)
    }

    /// The velocities sorted, without repeats, each 1–127 — what a bake is actually made on.
    ///
    /// Public because a bake's **identity** has to be the grid it was really made on and not
    /// the one that was asked for: the engine's cache names a file by this (`tympanum_bake_disk`),
    /// so two specs that differ only in what these floors fix are one file and one sound.
    pub fn layers(&self) -> Vec<u8> {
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
/// microphones already mixed by their gains — what the kit hands on), each with the air the
/// piece pushed out while it sounded.
#[derive(Clone, Debug, PartialEq)]
pub struct Baked {
    /// The velocity each layer was struck at, ascending.
    pub velocities: Vec<u8>,
    /// Takes a layer.
    pub per_layer: usize,
    /// The piece as it was when this was baked: its tuning, its ring and its gain. A kit
    /// asking for any of them otherwise is asking for a sound this file does not hold —
    /// which is a re-bake, never a resampling (a drum tuned down is not its own sound
    /// played slower).
    pub ratio: f32,
    pub decay: f32,
    pub gain: f32,
    /// Each layer's own level, dB, from its first take's first 80 ms — the piece's own level
    /// law, measured on the bake itself and no table beside it. A velocity between two layers
    /// is played from the layer under it **brought to the level its own velocity asks for**
    /// (`gain_for`), as a sampled kit scales inside a zone; at a layer's velocity the gain is
    /// exactly 1, so a stroke there is still the live voice to the bit.
    pub levels: Vec<f32>,
    /// `layer * per_layer + take`.
    takes: Vec<Vec<f32>>,
    /// The same, the air each take pushed out (`ρ₀ Q̈ / 4π`'s `Q̈`, the model's own units):
    /// what the other pieces of the kit hear.
    press: Vec<Vec<f32>>,
}

impl Baked {
    /// Where take `k` of `layer` is (both wrapped, so a stroke beyond what was baked repeats
    /// — the round robin that stands in for the live voice's endless variation).
    pub fn index(&self, layer: usize, k: usize) -> usize {
        let layers = self.velocities.len().max(1);
        let l = layer.min(layers - 1);
        let t = if self.per_layer == 0 {
            0
        } else {
            k % self.per_layer
        };
        l * self.per_layer + t
    }

    /// Take `k` of `layer`.
    pub fn take(&self, layer: usize, k: usize) -> &[f32] {
        &self.takes[self.index(layer, k)]
    }

    /// The air take `k` of `layer` pushed out, sample for sample beside it.
    pub fn press(&self, layer: usize, k: usize) -> &[f32] {
        &self.press[self.index(layer, k)]
    }

    /// Take `i` ([`Self::index`]) and the air it pushed out — what a piece plays from.
    pub fn nth(&self, i: usize) -> (&[f32], &[f32]) {
        let i = i.min(self.takes.len().saturating_sub(1));
        (&self.takes[i], &self.press[i])
    }

    /// How many takes it holds in all.
    pub fn count(&self) -> usize {
        self.takes.len()
    }

    /// Which layer a velocity plays: the nearest baked one at or under it, else the softest.
    pub fn layer_of(&self, vel: u8) -> usize {
        self.velocities
            .iter()
            .rposition(|&v| v <= vel)
            .unwrap_or_default()
    }

    /// What a take of `layer_of(vel)` must be multiplied by to stand at the level velocity
    /// `vel` asks for: the levels of the layer under it and the one over it, read straight
    /// between them on the velocity. Exactly 1 at a layer's own velocity, 1 under the softest
    /// layer and over the hardest (nothing is extrapolated), and 1 with no levels measured.
    ///
    /// Why: a groove's ghost notes fall between layers. Measured on the rock groove of
    /// `tools/tympanum-phys/bake_demo.py`, the worst stroke stood **7.9 dB** under the live
    /// voice's — a ghost note at velocity 36 playing the 24 layer — which is a sampled kit's
    /// oldest audible flaw and has no business in a bake of the physics.
    pub fn gain_for(&self, vel: u8) -> f32 {
        let l = self.layer_of(vel);
        if self.levels.len() != self.velocities.len() || l + 1 >= self.velocities.len() {
            return 1.0;
        }
        let (a, b) = (self.velocities[l], self.velocities[l + 1]);
        if vel <= a || b <= a {
            return 1.0;
        }
        let x = (vel - a) as f32 / (b - a) as f32;
        let want = self.levels[l] + x * (self.levels[l + 1] - self.levels[l]);
        crate::math::powf(10.0, (want - self.levels[l]) / 20.0)
    }

    /// Whether it holds the piece a kit is asking for, or was baked at another tuning or ring
    /// (then it is stale: the piece has to be baked again, or played live).
    pub fn holds(&self, ratio: f32, decay: f32) -> bool {
        (self.ratio - ratio).abs() <= 1.0e-6 && (self.decay - decay).abs() <= 1.0e-6
    }

    /// The samples it holds, in bytes (what the face must say before a bake starts) — its
    /// sound and the air beside it.
    pub fn bytes(&self) -> usize {
        self.takes
            .iter()
            .chain(&self.press)
            .map(|t| t.len() * 4)
            .sum()
    }

    /// The longest take, in frames.
    pub fn longest(&self) -> usize {
        self.takes.iter().map(|t| t.len()).max().unwrap_or(0)
    }

    /// A bake put back together from what was written out: its layers, their takes and the
    /// air beside each one. `None` unless every length agrees — a bake read from a file is
    /// refused rather than played half (the engine's `inst::tympanum_bake_disk`, BACKLOG
    /// §4c.3, which is its only caller: nothing here opens a file).
    ///
    /// It takes the samples themselves and nothing derived from them, so a bake that comes
    /// back from disk is the one that was baked, bit for bit; the levels are written out with
    /// it rather than measured again, because measuring them again from an already trimmed
    /// take is not the same arithmetic.
    #[allow(clippy::too_many_arguments)]
    pub fn from_parts(
        velocities: Vec<u8>,
        per_layer: usize,
        ratio: f32,
        decay: f32,
        gain: f32,
        levels: Vec<f32>,
        takes: Vec<Vec<f32>>,
        press: Vec<Vec<f32>>,
    ) -> Option<Baked> {
        let layers = velocities.len();
        if layers == 0 || per_layer == 0 || levels.len() != layers {
            return None;
        }
        if takes.len() != layers * per_layer || press.len() != takes.len() {
            return None;
        }
        // A take and the air it pushed out are played together, sample for sample.
        if takes.iter().zip(&press).any(|(t, a)| t.len() != a.len()) {
            return None;
        }
        // Ascending and without repeats, as `layers()` makes them: `layer_of` reads them so.
        if velocities.windows(2).any(|w| w[0] >= w[1]) {
            return None;
        }
        Some(Baked {
            velocities,
            per_layer,
            ratio,
            decay,
            gain,
            levels,
            takes,
            press,
        })
    }
}

/// Whether a struck piece stands in `table`'s place, and so whether it can be baked at all —
/// what the face asks before it offers a piece (a hi-hat under model 7 is still a table).
pub fn can_bake(table: u8) -> bool {
    // r45:tympanum — the drums only: a struck plate (research only since 2026-12-06, ADR
    // 0174) would be baked once its takes held both lanes.
    kit::is_drum(table)
}

/// How many of a kit's pieces this table holds at once, each its own drum (0: none at all).
/// A kit with more toms than a tom table has places would put two of them on one drum.
pub fn places(table: u8) -> usize {
    kit::places(table)
}

/// Bake the piece standing in `table`'s place, or `None` when none does.
///
/// Offline: it allocates and it renders seconds of sound per take.
pub fn bake(table: u8, spec: &BakeSpec, sr: f32) -> Option<Baked> {
    bake_with(table, spec, sr, &mut |_, _| true)
}

/// The same, layer by layer: `on(done, all)` is called before each layer with how many takes
/// are behind it, and a `false` from it gives up (`None` — a bake is whole or it is nothing).
/// What the face's progress and its *Stop* are made of.
pub fn bake_with(
    table: u8,
    spec: &BakeSpec,
    sr: f32,
    on: &mut dyn FnMut(usize, usize) -> bool,
) -> Option<Baked> {
    if !can_bake(table) {
        return None;
    }
    let velocities = spec.layers();
    let per_layer = spec.per_layer();
    let mut takes = Vec::with_capacity(velocities.len() * per_layer);
    let mut press = Vec::with_capacity(velocities.len() * per_layer);
    let all = velocities.len() * per_layer;
    for &vel in &velocities {
        if !on(takes.len(), all) {
            return None;
        }
        // A layer is a bank of its own, struck from rest: take k is the piece's k-th stroke,
        // which is what makes a baked take the live voice's own stroke to the bit.
        let mut bank = kit::Bank::new(sr);
        for _ in 0..per_layer {
            let (sound, air) = one_take(&mut bank, table, vel, spec, sr)?;
            takes.push(sound);
            press.push(air);
        }
    }
    // Each layer's level from its first take's first 80 ms, as the pieces' own level law is
    // measured (`emit_kick.py`), so a velocity between layers can be brought to it.
    let window = (0.08 * sr) as usize;
    let levels = (0..velocities.len())
        .map(|l| {
            let x = &takes[l * per_layer];
            let n = x.len().min(window).max(1);
            let e: f32 = x[..n].iter().map(|v| v * v).sum::<f32>() / n as f32;
            10.0 * crate::math::log10(e + 1.0e-30)
        })
        .collect();
    Some(Baked {
        velocities,
        per_layer,
        ratio: spec.ratio,
        decay: spec.decay,
        gain: spec.gain,
        levels,
        takes,
        press,
    })
}

/// One stroke on a bank that is at rest, rendered until it is at rest again: its sound, and
/// the air it pushed out beside it.
fn one_take(
    bank: &mut kit::Bank,
    table: u8,
    vel: u8,
    spec: &BakeSpec,
    sr: f32,
) -> Option<(Vec<f32>, Vec<f32>)> {
    let took = bank.strike(&kit::Strike {
        table,
        // A bank of its own, so its first place is this piece's.
        piece: 0,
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
    let mut air: Vec<f32> = Vec::with_capacity(sr as usize);
    let mut peak = 0.0f32;
    while out.len() < longest {
        let mut lane: Option<Vec<f32>> = None;
        // The kit's own render, tapped: the same path the kit plays, so what is stored is
        // what it plays — and the air this piece pushed out, which the others hear.
        let sounded = bank.render_tapped(
            &mut l,
            &mut r,
            &mut |bus, left, _right| {
                if bus == 0 {
                    lane = Some(left.to_vec());
                }
            },
            1.0,
            table,
            &mut air,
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
    let keep = (out.len().saturating_sub(quiet.saturating_sub(tail))).max(1);
    out.truncate(keep);
    // The air is stored beside the sound, sample for sample: a piece plays the two together.
    air.resize(keep, 0.0);
    Some((out, air))
}

#[cfg(test)]
#[path = "pulsus_struck_bake_tests.rs"]
mod tests;

/// What a baked piece must be once it plays in the kit.
#[cfg(test)]
#[path = "pulsus_struck_baked_tests.rs"]
mod voice_tests;
