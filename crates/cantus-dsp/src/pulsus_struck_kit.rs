//! Model 7's pieces in a kit: the drums that are **struck** ([`super::Drum`]) standing where
//! the measured pieces stand, each on its pad's output. A piece is one drum — struck again
//! while it rings, it is the same heads the beater meets, still moving.
//!
//! Round 43: the studio kit's kick (delivery E1, the measured table 4's place), its three
//! toms (E2: tables 6, 7 and 8) and its snare with its wires (E4: table 5). The other pieces
//! stay measured until their own deliveries.
//!
//! The velocity is the beater's or the stick's speed: each piece's `SPEED` gives it at each
//! of the level law's velocities, chosen so that the struck piece's level follows the
//! measured one's from the softest stroke to the hardest (`tools/tympanum-phys/emit_kick.py`). What
//! changes with the stroke beyond the level — the contact's length, the glide, the click —
//! is the collision's own.
//!
//! **The pieces hear each other** (E5): what a drum pushes out reaches the others' heads as
//! a sound pressure `ρ₀ Q̈ / 4π d` — the model's own units, nothing fitted — a little later
//! (64 samples: about half a metre of air), and they answer: the kick makes the snare's
//! wires buzz, as a kit does. A piece answers once it has been played in the kit (a pad that
//! is never struck is not assumed to be there).
//!
//! How much each piece hears is held to the recorded kit's microphones during its kick
//! (`tools/tympanum-phys/sympathy.py`): the snare hears 0.078 of the pressure this simple
//! source gives — then its wires' buzz under a hard kick stands about 57 dB under the kick,
//! as recorded (at the whole of it, tens of decibels too loud: the kick's click reaches the
//! snare far weaker than a bare monopole's, and the wires answer at a threshold). The toms' answers are **not on yet**: with the same
//! pressure on both heads the model's toms 2 and 3 ring at their notes within 3 dB of the
//! recorded ones, but their other partials answer wrongly (tom 2's 154 Hz 35 dB too loud,
//! its 124 Hz 25 dB too soft) and tom 1, which hardly answers in the recording, rings
//! 47 dB too loud — the recorded answers are led by the modes a wave passing *across* a
//! head drives, which this exchange does not make. Until it does, they stay silent.

use super::Drum;
use crate::math;
use crate::pulsus::measured::law::LAW_VELS;

#[path = "pulsus_struck_kick_data.rs"]
pub(crate) mod kick_data;
#[path = "pulsus_struck_snare_data.rs"]
pub(crate) mod snare_data;
#[path = "pulsus_struck_tom1_data.rs"]
pub(crate) mod tom1_data;
#[path = "pulsus_struck_tom2_data.rs"]
pub(crate) mod tom2_data;
#[path = "pulsus_struck_tom3_data.rs"]
pub(crate) mod tom3_data;

/// The measured tables whose places the struck pieces take: the studio kit's kick and its
/// three toms (DRSKit's Tom1, Tom2, Tom3).
pub(crate) const KICK_TABLE: u8 = 4;
pub(crate) const SNARE_TABLE: u8 = 5;
pub(crate) const TOM_TABLES: [u8; 3] = [6, 7, 8];

/// Whether a struck piece stands in this measured table's place — asked by the kit's
/// microphone paths, which treat a recorded table as two sides of a plate and give a mono
/// microphone that side alone. A struck piece is ONE object: it has no other side, so a
/// path that asked it for one would hear nothing at all (`tympanum_model::one_source`).
/// Held to the bank's own pieces by a test, so the two cannot drift apart.
pub(crate) fn stands_in(table: u8) -> bool {
    table == KICK_TABLE || table == SNARE_TABLE || TOM_TABLES.contains(&table)
}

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

/// Samples between a piece pushing air and the others hearing it (and the grain of the
/// exchange: counted on the bank's own clock, so any chunking renders the same bits).
const AIR: usize = 64;
/// Frames a lane holds (Pulsus renders in lanes of at most this many).
const LANE: usize = crate::pulsus::LANE_FRAMES;
/// Where the five pieces stand, m between each pair (kick, snare, tom 1, tom 2, tom 3): an
/// ordinary five-piece kit.
const APART: [[f32; 5]; 5] = [
    [0.0, 0.60, 0.45, 0.50, 0.80],
    [0.60, 0.0, 0.45, 0.60, 1.00],
    [0.45, 0.45, 0.0, 0.35, 0.90],
    [0.50, 0.60, 0.35, 0.0, 0.70],
    [0.80, 1.00, 0.90, 0.70, 0.0],
];
/// How much of the sound on a drum's near head reaches its far one (the shell shades it).
const FAR: f32 = 0.6;
/// How much of the others' sound each piece hears (kick, snare, tom 1, tom 2, tom 3): see
/// the module's note.
const HEARS: [f32; 5] = [0.0, 0.078, 0.0, 0.0, 0.0];

struct Piece {
    table: u8,
    bus: u8,
    gain: f32,
    /// It has been played in this kit: it is there, and answers the others.
    there: bool,
    /// Its strokes so far (what the next one's place and speed are drawn from).
    strokes: u32,
    /// Its lane for the block, and what it pushed out over the last and the present stretch
    /// of [`AIR`] samples.
    lane: Vec<f32>,
    was: [f32; AIR],
    now: [f32; AIR],
    sounded: bool,
    /// It is to answer through the present stretch.
    due: bool,
    /// Its two microphones' gains into the piece's one signal, and its stroke's speed at the
    /// law's velocities.
    mics: [f32; 2],
    speeds: &'static [f64; 17],
    drum: Drum,
}

/// Every struck piece of a kit.
pub(crate) struct Bank {
    pieces: Vec<Piece>,
    /// How much the pieces hear each other (1: as the air carries it; 0: not at all, and
    /// then nothing here differs from pieces rendered alone, to the bit).
    pub sympathy: f32,
    /// How much of the sound on a drum's near head reaches its far one.
    pub far: f32,
    pub hears: [f32; 5],
    /// How much a player's strokes differ from each other (1: a steady hand — the place
    /// they land wanders by the piece's own measure, their speed by 3 %; 0: every stroke
    /// the same).
    pub human: f32,
    clock: u64,
}

/// A stroke's speed (m/s) at a velocity: the piece's speeds on a logarithmic scale between
/// the law's velocities.
pub(crate) fn speed(speeds: &[f64; 17], vel: f32) -> f64 {
    let v = vel.clamp(LAW_VELS[0], LAW_VELS[LAW_VELS.len() - 1]);
    let j = LAW_VELS
        .iter()
        .position(|x| *x >= v)
        .unwrap_or(LAW_VELS.len() - 1)
        .max(1);
    let x = ((v - LAW_VELS[j - 1]) / (LAW_VELS[j] - LAW_VELS[j - 1])) as f64;
    let (a, b) = (speeds[j - 1], speeds[j]);
    a * math::exp(x * math::ln(b / a))
}

/// A number in 0..1 from a count and a salt (the same on every machine).
fn draw(n: u32, salt: u32) -> f64 {
    let mut x = n.wrapping_mul(0x9E37_79B9) ^ salt.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    x as f64 / 4_294_967_296.0
}

impl Bank {
    /// Allocates every piece: with the kit, never on the audio thread.
    pub(crate) fn new(sr: f32) -> Bank {
        let sr = if sr > 0.0 { sr } else { 48_000.0 };
        let piece = |table, mics, speeds, spec: &super::DrumSpec| Piece {
            table,
            bus: 0,
            gain: 1.0,
            there: false,
            strokes: 0,
            lane: vec![0.0; LANE],
            was: [0.0; AIR],
            now: [0.0; AIR],
            sounded: false,
            due: false,
            mics,
            speeds,
            drum: Drum::new(spec, sr),
        };
        Bank {
            pieces: vec![
                piece(
                    KICK_TABLE,
                    kick_data::GAIN,
                    &kick_data::SPEED,
                    &kick_data::spec(),
                ),
                piece(
                    SNARE_TABLE,
                    snare_data::GAIN,
                    &snare_data::SPEED,
                    &snare_data::spec(),
                ),
                piece(
                    TOM_TABLES[0],
                    tom1_data::GAIN,
                    &tom1_data::SPEED,
                    &tom1_data::spec(),
                ),
                piece(
                    TOM_TABLES[1],
                    tom2_data::GAIN,
                    &tom2_data::SPEED,
                    &tom2_data::spec(),
                ),
                piece(
                    TOM_TABLES[2],
                    tom3_data::GAIN,
                    &tom3_data::SPEED,
                    &tom3_data::spec(),
                ),
            ],
            sympathy: 1.0,
            far: FAR,
            hears: HEARS,
            human: 1.0,
            clock: 0,
        }
    }

    /// A hit; `false` when no struck piece stands in the table's place. Allocation-free.
    pub(crate) fn strike(&mut self, h: &Strike) -> bool {
        let Some(p) = self.pieces.iter_mut().find(|p| p.table == h.table) else {
            return false;
        };
        p.bus = h.bus;
        p.gain = h.gain;
        p.there = true;
        p.drum.voice(h.ratio as f64, h.decay as f64);
        // No two strokes are the same stroke: where this one lands and how fast, drawn from
        // the piece's own count of strokes (the same song, the same strokes). The first is
        // the piece as it was identified.
        let (land, quick) = if self.human > 0.0 && p.strokes > 0 {
            let u = draw(p.strokes, p.table as u32);
            let v = draw(p.strokes, p.table as u32 + 97);
            let land = match u {
                x if x < 0.36 => 0,
                x if x < 0.60 => 1,
                x if x < 0.84 => 2,
                x if x < 0.92 => 3,
                _ => 4,
            };
            (land, 1.0 + 0.03 * self.human as f64 * (2.0 * v - 1.0))
        } else {
            (0, 1.0)
        };
        p.strokes = p.strokes.wrapping_add(1);
        p.drum.strike_at(speed(p.speeds, h.vel) * quick, land);
        true
    }

    /// The snare built again with its wires pressed and strung otherwise (the tools' scan
    /// of what the kick's sound does to them).
    #[cfg(test)]
    pub(crate) fn rewire(&mut self, sr: f32, press: f64, k: f64) {
        let mut spec = snare_data::spec();
        spec.wires.press = press;
        spec.wires.k = k;
        if let Some(p) = self.pieces.iter_mut().find(|p| p.table == SNARE_TABLE) {
            p.drum = Drum::new(&spec, sr);
        }
    }

    pub(crate) fn any(&self) -> bool {
        self.pieces.iter().any(|p| p.drum.active())
    }

    pub(crate) fn silence(&mut self) {
        for p in &mut self.pieces {
            p.drum.reset();
            (p.was, p.now, p.due) = ([0.0; AIR], [0.0; AIR], false);
            p.strokes = 0;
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
        let n = left.len().min(right.len());
        if self.sympathy <= 0.0 || n > LANE {
            // each piece alone
            let mut any = false;
            for p in &mut self.pieces {
                if !p.drum.active() {
                    continue;
                }
                left.iter_mut().for_each(|x| *x = 0.0);
                let g = p.gain * gain;
                p.drum.render_mix(left, p.mics[0] * g, p.mics[1] * g);
                right.copy_from_slice(left);
                out(p.bus, left, right);
                any = true;
            }
            return any;
        }
        if !self.pieces.iter().any(|p| p.drum.active()) {
            // nothing sounds: the clock still runs (it counts the samples, however they are
            // cut into calls) and the air between the pieces is still
            self.clock += n as u64;
            for p in &mut self.pieces {
                (p.was, p.now, p.due) = ([0.0; AIR], [0.0; AIR], false);
            }
            return false;
        }
        for p in &mut self.pieces {
            p.lane[..n].iter_mut().for_each(|x| *x = 0.0);
            p.sounded = false;
        }
        // ρ₀ / 4π: a volume acceleration to a pressure a metre away
        let carry = self.sympathy * (super::RHO0 / (4.0 * std::f64::consts::PI)) as f32;
        let mut press = [0.0f32; AIR];
        let mut at = 0;
        while at < n {
            let phase = (self.clock % AIR as u64) as usize;
            let seg = (n - at).min(AIR - phase);
            if phase == 0 {
                // A new stretch: who is to answer through it is settled here, from the whole of
                // what the others pushed out through the last one (never from where a call
                // happens to end).
                for a in 0..self.pieces.len() {
                    let mut loud = 0.0f32;
                    for k in 0..AIR {
                        let mut p = 0.0;
                        for (b, other) in self.pieces.iter().enumerate() {
                            if b != a {
                                p += other.was[k] / APART[a.min(4)][b.min(4)].max(0.1);
                            }
                        }
                        loud = loud.max((carry * self.hears[a.min(4)] * p).abs());
                    }
                    // (a thousandth of a pascal: 34 dB SPL, far under any answer worth making)
                    let p = &mut self.pieces[a];
                    p.due = p.there && loud > 1.0e-3;
                }
            }
            for a in 0..self.pieces.len() {
                // what the others pushed out one stretch ago, at this piece's place
                for (k, at_a) in press[..seg].iter_mut().enumerate() {
                    let mut p = 0.0;
                    for (b, other) in self.pieces.iter().enumerate() {
                        if b != a {
                            p += other.was[phase + k] / APART[a.min(4)][b.min(4)].max(0.1);
                        }
                    }
                    *at_a = carry * self.hears[a.min(4)] * p;
                }
                let p = &mut self.pieces[a];
                if p.due {
                    p.drum.wake();
                }
                let g = p.gain * gain;
                let alive = p.drum.render_among(
                    &mut p.lane[at..at + seg],
                    p.mics[0] * g,
                    p.mics[1] * g,
                    &press[..seg],
                    self.far,
                    &mut p.now[phase..phase + seg],
                );
                p.sounded |= alive || p.now[phase..phase + seg].iter().any(|x| *x != 0.0);
            }
            self.clock += seg as u64;
            at += seg;
            if self.clock.is_multiple_of(AIR as u64) {
                for p in &mut self.pieces {
                    p.was = p.now;
                    p.now = [0.0; AIR];
                }
            }
        }
        let mut any = false;
        for p in &self.pieces {
            if p.sounded {
                left[..n].copy_from_slice(&p.lane[..n]);
                right[..n].copy_from_slice(&p.lane[..n]);
                out(p.bus, &left[..n], &right[..n]);
                any = true;
            }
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
                    there: p.there,
                    strokes: p.strokes,
                    lane: p.lane.clone(),
                    was: p.was,
                    now: p.now,
                    sounded: p.sounded,
                    due: p.due,
                    mics: p.mics,
                    speeds: p.speeds,
                    drum: p.drum.clone(),
                })
                .collect(),
            sympathy: self.sympathy,
            far: self.far,
            hears: self.hears,
            human: self.human,
            clock: self.clock,
        }
    }
}

#[cfg(test)]
#[path = "pulsus_struck_kit_tests.rs"]
mod tests;
