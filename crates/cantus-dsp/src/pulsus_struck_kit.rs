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

use super::bake::Baked;
use super::plate::voice::{Plate, PlateDef, BELL, BOW, EDGE};
use super::Drum;
use crate::math;
use crate::pulsus::measured::law::LAW_VELS;
use std::sync::Arc;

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
// r45:tympanum — the struck plates (ADR 0174).
/// The measured tables whose places the struck **plates** take (round 45): the ride.
pub(crate) const RIDE_TABLE: u8 = 3;
pub(crate) const PLATE_TABLES: [u8; 1] = [RIDE_TABLE];

/// Whether the struck piece standing in `table`'s place is a plate (a cymbal) and not a drum.
pub(crate) fn is_plate(table: u8) -> bool {
    PLATE_TABLES.contains(&table)
}

/// The plate a plate table plays.
fn plate_def(table: u8) -> Option<&'static PlateDef> {
    match table {
        RIDE_TABLE => Some(&super::plate::RIDE_PLATE),
        _ => None,
    }
}

/// Every plate a bank can hold, built: about 1 400 modes and their field a ride. Allocates —
/// with the kit or in the research switch, never on the audio thread.
fn build_plates(sr: f32) -> Vec<PlatePiece> {
    PLATE_TABLES
        .iter()
        .filter_map(|&t| {
            plate_def(t).map(|def| PlatePiece {
                table: t,
                piece: NO_PIECE,
                bus: 0,
                gain: 1.0,
                plate: Plate::new(def, sr as f64),
                main: vec![0.0; LANE],
                side: vec![0.0; LANE],
            })
        })
        .collect()
}

/// How many of a kit's pieces this table can hold at once, each its own drum: the tom tables
/// have [`TOM_PLACES`], the kick, the snare and the ride one. A kit asking for more than a table
/// holds would put two of its pieces on one drum again, so the kits are held to it by a test.
pub(crate) fn places(table: u8) -> usize {
    if TOM_TABLES.contains(&table) {
        TOM_PLACES
    } else if table == KICK_TABLE || table == SNARE_TABLE || is_plate(table) {
        1
    } else {
        0
    }
}

/// Whether the struck **plates** stand in their tables' places when a kit is built: **no**
/// (ADR 0174, third amendment, 2026-12-06). The owner, blind, told the struck ride from the
/// recording on every page of its test — the bow, the bell and the edge at three strengths —
/// so under model 7 the cymbals play their recorded tables again while the drums stay struck,
/// until a plate passes his ear (`research/cymbals-model7/next-plan.md`). The plate and its
/// bell family stay in the code; research reaches them through [`Bank::set_plates`] (tests and
/// the `tune` feature only — never a user setting). Off, a bank **does not build** its plates
/// (about 1 400 modes and their field): a shipped model-7 kit holds none.
pub(crate) const PLATES_STAND_IN: bool = false;

/// Whether a struck **drum** stands in this measured table's place (the kick, the snare, the
/// toms): what can be baked, and what stands there whatever the plates do.
pub(crate) fn is_drum(table: u8) -> bool {
    table == KICK_TABLE || table == SNARE_TABLE || TOM_TABLES.contains(&table)
}

/// Where on a plate a stroke lands, from the pad's `openness` (a ride's zone: 0 the bow, 1 the
/// bell, −1 the edge — `tympanum_voicing`'s `Measured::zone`).
pub(crate) fn zone_of(openness: f32) -> usize {
    if openness >= 0.5 {
        BELL
    } else if openness <= -0.5 {
        EDGE
    } else {
        BOW
    }
}

/// Where a piece's lane goes: `(bus, left, right)`.
pub(crate) type LaneOut<'a> = dyn FnMut(u8, &[f32], &[f32]) + 'a;

/// A hit on a struck piece.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Strike {
    pub table: u8,
    /// Which piece of the kit this is (its `PieceDef::index`): what tells two toms that ask
    /// for the same table apart, so each is its own drum.
    pub piece: u8,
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
/// Places a tom table has: a kit with more toms than struck drums gives each its own (the
/// studio kit's four toms over three tables).
const TOM_PLACES: usize = 2;
/// A place no kit piece has taken yet.
const NO_PIECE: u8 = u8::MAX;

/// Which of the five kinds a table is: kick 0, snare 1, its tom drum 2–4.
fn kind_of(table: u8) -> usize {
    match table {
        KICK_TABLE => 0,
        SNARE_TABLE => 1,
        t => 2 + TOM_TABLES.iter().position(|x| *x == t).unwrap_or(0),
    }
}
/// Where the five kinds stand, m between each pair (kick, snare, tom 1, tom 2, tom 3): an
/// ordinary five-piece kit. A second place of a tom table stands where its first does.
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
/// Strokes of a **baked** piece that can ring at once (a drum's roll, each take over its
/// own): past them the oldest gives way, as a sampler's voices do.
const MAX_HEADS: usize = 16;

/// A take of a baked piece, playing.
#[derive(Copy, Clone, Debug, Default)]
struct Head {
    /// Which take of the bake ([`Baked::index`]) and how far into it.
    take: u32,
    at: u32,
    /// What this stroke's velocity asks for over its layer's own
    /// ([`Baked::gain_for`]): 1 at a layer's velocity, under 1 between layers. The whole
    /// stroke scales by it, the air it pushes out included.
    gain: f32,
    on: bool,
}

struct Piece {
    table: u8,
    /// Which of the five kinds it is (kick 0, snare 1, the three tom drums 2–4): what
    /// [`APART`] and [`HEARS`] are indexed by, since a table may have more than one place.
    kind: usize,
    /// Which of the kit's pieces has taken this place (`u8::MAX`: none yet). A kit may hold
    /// more toms than there are struck tom drums — the studio kit's four toms pick their
    /// table by diameter, so two 12-inch-ish toms both ask for table 6 — and two kit pieces
    /// sharing one drum would be ONE drum: the second's stroke would re-tune the first while
    /// it still rang, and neither could be baked without the other. So each tom table has
    /// places of its own, taken by the piece that first strikes it.
    piece: u8,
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
    /// Baked (round 43, BACKLOG §4c.3): the piece plays what it recorded of itself instead of
    /// computing it — its sound *and* the air it pushed out, so the pieces beside it hear it
    /// exactly as they did. Set with the kit, off the audio thread; `None` is the live voice.
    baked: Option<Arc<Baked>>,
    heads: [Head; MAX_HEADS],
}

impl Piece {
    /// Whether it is sounding: its drum ringing, or a baked take still running.
    fn alive(&self) -> bool {
        self.drum.active() || self.heads.iter().any(|h| h.on)
    }
}

/// A baked piece's running takes, into its lane and into the air it pushes out. Nothing here
/// is computed: the samples are the ones the physics made when the piece recorded itself.
fn play_baked(
    baked: &Option<Arc<Baked>>,
    heads: &mut [Head; MAX_HEADS],
    pgain: f32,
    lane: &mut [f32],
    air: Option<&mut [f32]>,
    gain: f32,
) -> bool {
    let Some(b) = baked.as_deref() else {
        return false;
    };
    // The take already holds the microphones' mix and the gain it was baked at; what the kit
    // asks for now takes its place. The air is the physics' own and carries no gain at all.
    let g = if b.gain.abs() > 1.0e-9 {
        pgain * gain / b.gain
    } else {
        pgain * gain
    };
    let mut air = air;
    let mut any = false;
    for h in heads.iter_mut().filter(|h| h.on) {
        let (sound, press) = b.nth(h.take as usize);
        let from = h.at as usize;
        let n = lane.len().min(sound.len().saturating_sub(from));
        // This stroke's own velocity over its layer's: the sound and the air alike, because
        // it is how hard the piece was struck and not a mix decision.
        let (gh, ah) = (g * h.gain, h.gain);
        for (x, s) in lane[..n].iter_mut().zip(&sound[from..from + n]) {
            *x += *s * gh;
        }
        if let Some(a) = air.as_deref_mut() {
            let m = n.min(press.len().saturating_sub(from)).min(a.len());
            for (x, s) in a[..m].iter_mut().zip(&press[from..from + m]) {
                *x += *s * ah;
            }
        }
        h.at += lane.len() as u32;
        h.on = (h.at as usize) < sound.len();
        any |= n > 0;
    }
    any
}

/// A struck plate in the kit (round 45, ADR 0174): one cymbal, its two lanes.
///
/// A plate neither hears the drums nor is heard by them yet: the exchange is the drums' (a
/// pressure on a head), and what a ride's air does to a snare's wires is unmeasured and left out
/// rather than guessed. The drums' bits are therefore exactly what they were with a plate
/// sounding beside them (`a_plate_beside_the_drums_leaves_their_bits_alone`).
#[derive(Clone)]
struct PlatePiece {
    table: u8,
    piece: u8,
    bus: u8,
    gain: f32,
    plate: Plate,
    main: Vec<f32>,
    side: Vec<f32>,
}

impl PlatePiece {
    /// Render up to [`LANE`] frames into `left`/`right` (`left` the main plus the side, `right`
    /// the main less it, the measured bank's convention) and hand them on.
    fn render(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        out: &mut LaneOut<'_>,
        gain: f32,
    ) -> bool {
        if !self.plate.active() {
            return false;
        }
        let n = left.len().min(right.len());
        let g = self.gain * gain;
        let mut at = 0;
        // In stretches of the plate's own lane (Pulsus never asks for more than one at once).
        while at < n {
            let c = (n - at).min(LANE);
            self.plate.render(&mut self.main[..c], &mut self.side[..c]);
            for i in 0..c {
                let (m, s) = (self.main[i] * g, self.side[i] * g);
                left[at + i] = m + s;
                right[at + i] = m - s;
            }
            at += c;
        }
        out(self.bus, &left[..n], &right[..n]);
        true
    }
}

/// Every struck piece of a kit.
pub(crate) struct Bank {
    pieces: Vec<Piece>,
    plates: Vec<PlatePiece>,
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
    /// Whether the plates take their tables' hits ([`PLATES_STAND_IN`] until research says
    /// otherwise, [`Bank::set_plates`]). Off, a plate table's hit is not taken here and the
    /// recorded table plays it, as under model 6 — and [`Self::plates`] is empty: they are
    /// built only when switched on.
    plates_on: bool,
    /// Whether a bell stroke plays the bell's own family: kept here so a plate built later
    /// is given it.
    bell_family: bool,
    /// The rate the plates are built at.
    sr: f32,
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
            kind: kind_of(table),
            piece: NO_PIECE,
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
            baked: None,
            heads: [Head::default(); MAX_HEADS],
        };
        let mut pieces = vec![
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
        ];
        // Each tom table, [`TOM_PLACES`] times: a kit with four toms over three struck drums
        // gives each tom a drum of its own instead of two sharing one.
        for _ in 0..TOM_PLACES {
            pieces.push(piece(
                TOM_TABLES[0],
                tom1_data::GAIN,
                &tom1_data::SPEED,
                &tom1_data::spec(),
            ));
            pieces.push(piece(
                TOM_TABLES[1],
                tom2_data::GAIN,
                &tom2_data::SPEED,
                &tom2_data::spec(),
            ));
            pieces.push(piece(
                TOM_TABLES[2],
                tom3_data::GAIN,
                &tom3_data::SPEED,
                &tom3_data::spec(),
            ));
        }
        let plates = if PLATES_STAND_IN {
            build_plates(sr)
        } else {
            Vec::new()
        };
        Bank {
            pieces,
            plates,
            sympathy: 1.0,
            far: FAR,
            hears: HEARS,
            human: 1.0,
            clock: 0,
            plates_on: PLATES_STAND_IN,
            bell_family: false,
            sr,
        }
    }

    /// Whether a struck piece stands in this measured table's place in this bank — asked by
    /// the kit's microphone paths, which treat a recorded table as two sides of a plate and
    /// give a mono microphone that side alone. A struck piece is ONE object: a mono microphone
    /// hears its main, never a side alone (`tympanum_model::one_source`); a struck plate's side
    /// lane is what a *pair* hears it broad by. Held to the bank's own hits by a test, so the
    /// two cannot drift apart.
    pub(crate) fn stands_in(&self, table: u8) -> bool {
        is_drum(table) || (self.plates_on && is_plate(table))
    }

    /// Let the struck plates take their tables' hits, or give them back to the recordings
    /// (see [`PLATES_STAND_IN`]). Research only: the plan's renders and the plate's own tests.
    /// Off the audio thread, with the kit, before its pads are set.
    #[cfg(any(test, feature = "tune"))]
    pub(crate) fn set_plates(&mut self, on: bool) {
        self.plates_on = on;
        if on && self.plates.is_empty() {
            self.plates = build_plates(self.sr);
            let family = self.bell_family;
            self.set_bell_family(family);
        } else if !on {
            // Off again: what they held goes (here, off the audio thread).
            self.plates = Vec::new();
        }
    }

    /// Whether this bank holds any plate (built only when the plates are on).
    #[cfg(test)]
    pub(crate) fn holds_plates(&self) -> bool {
        !self.plates.is_empty()
    }

    /// A hit on a struck plate, landing where `openness` says (a ride's zone). Allocation-free.
    fn strike_plate(&mut self, h: &Strike, openness: f32) -> bool {
        let Some(p) = self.plates.iter_mut().find(|p| p.table == h.table) else {
            return false;
        };
        p.piece = h.piece;
        p.bus = h.bus;
        p.gain = h.gain;
        p.plate.voice(h.ratio as f64, h.decay as f64);
        p.plate.strike(h.vel, zone_of(openness));
        true
    }

    /// Whether a bell stroke on a plate plays the bell's own family of modes (round 45).
    pub(crate) fn set_bell_family(&mut self, on: bool) {
        self.bell_family = on;
        for p in &mut self.plates {
            p.plate.set_bell_family(on);
        }
    }

    /// A hand on a plate (a cymbal's note-off that grabs, a stop): it dies as a hand makes it.
    pub(crate) fn grab(&mut self, table: u8, bus: u8) {
        for p in &mut self.plates {
            if p.table == table && p.bus == bus {
                p.plate.choke();
            }
        }
    }

    /// Give a piece its bake, or take it back (`None`: the live voice again). **Off the audio
    /// thread, with the kit**: an `Arc` whose last clone this drops would be freed here. Any
    /// take still ringing stops, because a bake's takes are reached by number and the new
    /// bake's number means another stroke.
    pub(crate) fn set_baked(&mut self, table: u8, piece: u8, b: Option<Arc<Baked>>) -> bool {
        if is_plate(table) {
            // A plate's bake is two lanes; until it holds them a plate plays live.
            return false;
        }
        let Some(i) = self.place(table, piece) else {
            return false;
        };
        let p = &mut self.pieces[i];
        p.baked = b;
        p.heads = [Head::default(); MAX_HEADS];
        p.drum.reset();
        // The piece is itself again from rest, its strokes counted from the first — so the
        // voice it comes back to is the one it would have had, not one that remembers having
        // been baked.
        p.strokes = 0;
        true
    }

    /// Whether this kit piece plays a bake.
    pub(crate) fn baked(&self, table: u8, piece: u8) -> bool {
        self.pieces
            .iter()
            .any(|p| p.table == table && p.piece == piece && p.baked.is_some())
    }

    /// Which place a kit piece has in this bank: the one it already took, else a free place
    /// of its table, else that table's first place (a kit with more toms than there are
    /// places). Allocation-free, and the same answer every time it is asked.
    fn place(&mut self, table: u8, piece: u8) -> Option<usize> {
        let of_table = |p: &Piece| p.table == table;
        if let Some(i) = self
            .pieces
            .iter()
            .position(|p| of_table(p) && p.piece == piece)
        {
            return Some(i);
        }
        let free = self
            .pieces
            .iter()
            .position(|p| of_table(p) && p.piece == NO_PIECE);
        match free.or_else(|| self.pieces.iter().position(of_table)) {
            Some(i) => {
                self.pieces[i].piece = piece;
                Some(i)
            }
            None => None,
        }
    }

    /// A hit; `false` when no struck piece stands in the table's place. Allocation-free.
    pub(crate) fn strike(&mut self, h: &Strike) -> bool {
        self.strike_at(h, 0.0)
    }

    /// A hit, with where it lands on a plate (`openness`: a ride's zone; nothing to a drum).
    pub(crate) fn strike_at(&mut self, h: &Strike, openness: f32) -> bool {
        if is_plate(h.table) {
            // Plates off (the default since 2026-12-06): the recorded table takes the hit.
            return self.plates_on && self.strike_plate(h, openness);
        }
        let Some(i) = self.place(h.table, h.piece) else {
            return false;
        };
        let p = &mut self.pieces[i];
        p.bus = h.bus;
        p.gain = h.gain;
        p.there = true;
        // A baked piece plays the stroke it recorded: the layer at or under the velocity, and
        // the take its own count of strokes has reached — the same order the live voice's
        // strokes come in, which is what the bake was made from.
        if let Some(b) = p.baked.as_deref() {
            let vel = h.vel.clamp(1.0, 127.0) as u8;
            let take = b.index(b.layer_of(vel), p.strokes as usize);
            p.strokes = p.strokes.wrapping_add(1);
            let free = match p.heads.iter().position(|x| !x.on) {
                Some(i) => i,
                // Every take ringing: the oldest gives way (a sampler's voices).
                None => (0..MAX_HEADS).max_by_key(|&i| p.heads[i].at).unwrap_or(0),
            };
            p.heads[free] = Head {
                take: take as u32,
                at: 0,
                gain: b.gain_for(vel),
                on: true,
            };
            return true;
        }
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
        self.pieces.iter().any(|p| p.alive()) || self.plates.iter().any(|p| p.plate.active())
    }

    pub(crate) fn silence(&mut self) {
        for p in &mut self.pieces {
            p.drum.reset();
            (p.was, p.now, p.due) = ([0.0; AIR], [0.0; AIR], false);
            p.strokes = 0;
            p.heads = [Head::default(); MAX_HEADS];
        }
        for p in &mut self.plates {
            p.plate.reset();
        }
    }

    /// The plates after the drums, each on its own lane, `n ≤ LANE` frames at a time.
    fn run_plates(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        out: &mut LaneOut<'_>,
        gain: f32,
    ) -> bool {
        let n = left.len().min(right.len());
        let mut any = false;
        for p in &mut self.plates {
            any |= p.render(&mut left[..n], &mut right[..n], out, gain);
        }
        any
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
        self.run(left, right, out, gain, None)
    }

    /// Offline, for a bake ([`super::bake`]): render exactly as [`Self::render`] does — the
    /// same path, so what is stored is what the kit plays — and append the air `table`'s
    /// piece pushed out, sample by sample. Keeping it is what lets a baked piece stand in
    /// the kit without changing one sample of the pieces beside it.
    pub(crate) fn render_tapped(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        out: &mut LaneOut<'_>,
        gain: f32,
        table: u8,
        press: &mut Vec<f32>,
    ) -> bool {
        self.run(left, right, out, gain, Some((table, press)))
    }

    fn run(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        out: &mut LaneOut<'_>,
        gain: f32,
        mut tap: Option<(u8, &mut Vec<f32>)>,
    ) -> bool {
        let n = left.len().min(right.len());
        if self.sympathy <= 0.0 || n > LANE {
            // each piece alone
            let mut any = false;
            for p in &mut self.pieces {
                if !p.alive() {
                    continue;
                }
                left.iter_mut().for_each(|x| *x = 0.0);
                let g = p.gain * gain;
                if p.baked.is_some() {
                    // (no exchange on this path at all, so no air is taken either)
                    play_baked(&p.baked, &mut p.heads, p.gain, &mut left[..n], None, gain);
                } else {
                    p.drum.render_mix(left, p.mics[0] * g, p.mics[1] * g);
                }
                right.copy_from_slice(left);
                out(p.bus, left, right);
                any = true;
            }
            return self.run_plates(left, right, out, gain) || any;
        }
        if !self.pieces.iter().any(|p| p.alive()) {
            // no drum sounds: the clock still runs (it counts the samples, however they are
            // cut into calls) and the air between the pieces is still
            self.clock += n as u64;
            for p in &mut self.pieces {
                (p.was, p.now, p.due) = ([0.0; AIR], [0.0; AIR], false);
            }
            return self.run_plates(left, right, out, gain);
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
                            // A place no piece of this kit has taken pushes nothing: skipping
                            // it keeps a five-piece kit at exactly the cost it had before the
                            // tom tables were given places of their own.
                            if b != a && other.there {
                                p += other.was[k]
                                    / APART[self.pieces[a].kind][self.pieces[b].kind].max(0.1);
                            }
                        }
                        loud = loud.max((carry * self.hears[self.pieces[a].kind] * p).abs());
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
                        if b != a && other.there {
                            p += other.was[phase + k]
                                / APART[self.pieces[a].kind][self.pieces[b].kind].max(0.1);
                        }
                    }
                    *at_a = carry * self.hears[self.pieces[a].kind] * p;
                }
                let p = &mut self.pieces[a];
                // A baked piece plays what it recorded of itself, and pushes out the air it
                // pushed out then — so the pieces beside it hear it exactly as they did. It
                // cannot **answer** them: what the others' pressure does to a drum depends on
                // where its heads were, which no file holds (`bake`'s own note).
                let alive = if p.baked.is_some() {
                    let Piece {
                        baked,
                        heads,
                        gain: pg,
                        lane,
                        now,
                        ..
                    } = p;
                    play_baked(
                        baked,
                        heads,
                        *pg,
                        &mut lane[at..at + seg],
                        Some(&mut now[phase..phase + seg]),
                        gain,
                    )
                } else {
                    if p.due {
                        p.drum.wake();
                    }
                    let g = p.gain * gain;
                    p.drum.render_among(
                        &mut p.lane[at..at + seg],
                        p.mics[0] * g,
                        p.mics[1] * g,
                        &press[..seg],
                        self.far,
                        &mut p.now[phase..phase + seg],
                    )
                };
                p.sounded |= alive || p.now[phase..phase + seg].iter().any(|x| *x != 0.0);
                if let Some((t, keep)) = tap.as_mut() {
                    if p.table == *t {
                        keep.extend_from_slice(&p.now[phase..phase + seg]);
                    }
                }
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
        self.run_plates(left, right, out, gain) || any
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
                    kind: p.kind,
                    piece: p.piece,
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
                    baked: p.baked.clone(),
                    heads: p.heads,
                })
                .collect(),
            plates: self.plates.clone(),
            sympathy: self.sympathy,
            far: self.far,
            hears: self.hears,
            human: self.human,
            clock: self.clock,
            plates_on: self.plates_on,
            bell_family: self.bell_family,
            sr: self.sr,
        }
    }
}

#[cfg(test)]
#[path = "pulsus_struck_kit_tests.rs"]
mod tests;
