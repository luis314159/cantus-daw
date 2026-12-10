//! r46:drum-song — the drum grid's strokes grouped under their piece (BACKLOG §6n item 55,
//! ADR 0179): which keys are one piece's, which stroke is its main one, the order the pieces
//! stand in, and the rows a grouped grid shows — a piece of one stroke one row; a folded
//! piece one row holding every stroke; an unfolded piece a head and a row per stroke.
//!
//! The pieces come from, first to last: Tympanum's kit (its `KitDef`'s pieces and their
//! articulations); a track's own drum names written «Piece · Stroke»; General MIDI's keys,
//! grouped as a drummer groups them (the hi-hat's closed, pedal and open; the ride's bow
//! and bell; a conga's open and muted…); any other named key its own piece.
//!
//! This module decides; the roll draws (`piano_roll`'s axis asks it).

use cantus_core::inst::tympanum_kit::PieceKind;
use cantus_core::Track;

// The owner's choices (the mock-up's questions, `docs/round46/drum-song/`), each one constant
// away from the other answer.

/// Whether the grid groups the strokes under their piece by default (Settings' «Filas de la
/// batería»: «Por pieza» or «Una por golpe», round 45's grid).
pub const BY_PIECE_DEFAULT: bool = true;
/// Whether a piece starts folded (until the user unfolds it; kept per track).
pub const START_FOLDED: bool = true;
/// Whether the pieces stand in the drummer's order (kick, snare, hi-hat, toms, cymbals,
/// bottom up) or by their main key.
pub const DRUMMER_ORDER: bool = true;

/// How a stroke reads on a folded piece's row (the mock-up's A, B and C).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum StrokeLook {
    /// A: the main stroke plain, every other its short mark («Ar», «F», «Ab»).
    Mark,
    /// B: the main stroke solid, the others hollow, lighter, striped or half full.
    Shade,
    /// C: drum notation's sign on the note (an open hi-hat's circle, a rim shot's slash).
    Sign,
}

/// The owner's pick (question 2): A, the mark.
pub const STROKE_LOOK: StrokeLook = StrokeLook::Mark;

/// One way of striking a piece, on its key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stroke {
    pub key: u8,
    /// Stable (Tympanum's articulation id, General MIDI's table's, or the user's word):
    /// what the stroke brush names, so one brush picks the rim shot of any kit.
    pub id: String,
    /// In the interface's language, without the piece («Centro», «Aro»).
    pub name: String,
}

/// One piece of the kit and its strokes, the main one first.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Piece {
    /// Stable for the track (Tympanum's piece index, General MIDI's piece, the user's word):
    /// what the folded state is kept by.
    pub id: String,
    pub name: String,
    /// Where it stands, bottom up (the kick lowest): see [`order_of`].
    pub order: u16,
    pub strokes: Vec<Stroke>,
}

impl Piece {
    /// The key a note drawn on the folded piece takes: the stroke the brush names when the
    /// piece has it, else the main stroke.
    pub fn key_for(&self, brush: Option<&str>) -> u8 {
        brush
            .and_then(|b| self.strokes.iter().find(|s| s.id == b))
            .unwrap_or(&self.strokes[0])
            .key
    }

    pub fn has(&self, key: u8) -> bool {
        self.strokes.iter().any(|s| s.key == key)
    }

    /// The stroke a key is, and whether it is the main one.
    pub fn stroke(&self, key: u8) -> Option<(usize, &Stroke)> {
        self.strokes.iter().enumerate().find(|(_, s)| s.key == key)
    }
}

/// One row of a grouped grid, top down as the roll's list is bottom up: indices into the
/// pieces given to [`layout`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GRow {
    /// A piece of one stroke: named by the piece.
    Single { piece: usize },
    /// A piece of several strokes, folded: every stroke's notes on one row.
    Folded { piece: usize },
    /// An unfolded piece's head (no notes).
    Head { piece: usize },
    /// One stroke of an unfolded piece, named by the stroke alone.
    Child { piece: usize, stroke: usize },
}

impl GRow {
    pub fn piece(&self) -> usize {
        match *self {
            GRow::Single { piece }
            | GRow::Folded { piece }
            | GRow::Head { piece }
            | GRow::Child { piece, .. } => piece,
        }
    }

    /// The keys the row holds (none for a head).
    pub fn keys(&self, pieces: &[Piece]) -> Vec<u8> {
        match *self {
            GRow::Single { piece } | GRow::Folded { piece } => {
                pieces[piece].strokes.iter().map(|s| s.key).collect()
            }
            GRow::Head { .. } => Vec::new(),
            GRow::Child { piece, stroke } => vec![pieces[piece].strokes[stroke].key],
        }
    }
}

/// Where a kind of piece stands, bottom up: what a groove plays most next to each other —
/// kick, snare, hi-hat, then the toms from the floor up, the ride, the crashes, the effects
/// cymbals and the rest.
pub fn order_of(kind: PieceKind) -> u16 {
    match kind {
        PieceKind::Kick => 0,
        PieceKind::Snare => 100,
        PieceKind::HiHat => 200,
        PieceKind::FloorTom => 300,
        PieceKind::RackTom => 400,
        PieceKind::Ride => 500,
        PieceKind::Crash => 600,
        PieceKind::Splash => 700,
        PieceKind::China | PieceKind::Stack => 800,
        PieceKind::Cowbell | PieceKind::Tambourine => 900,
        PieceKind::Percussion => 1000,
    }
}

/// r48:drum (ADR 0185) — the family a piece of this order is of, as the function hue its
/// notes take: the kick, the snare, the hi-hat, the toms, the cymbals, the rest.
pub fn family(order: u16) -> crate::kit::tokens::Function {
    use crate::kit::tokens::Function;
    match order / 100 {
        0 => Function::Source,
        1 => Function::Space,
        2 => Function::Tone,
        3 | 4 => Function::Mod,
        5..=8 => Function::Dynamics,
        _ => Function::Output,
    }
}

/// r48:drum — a key's family by General MIDI's kit.
pub fn family_of_key(key: u8) -> crate::kit::tokens::Function {
    family(order_of(pieces_of::gm_kind(key)))
}

/// r48:drum — the families of a kit's rows, one a key: its piece's, General MIDI's for a
/// key no piece holds.
pub fn families(track: &Track, keys: &[u8]) -> Vec<crate::kit::tokens::Function> {
    let ps = pieces(track).unwrap_or_default();
    keys.iter()
        .map(|k| match ps.iter().find(|p| p.has(*k)) {
            Some(p) => family(p.order),
            None => family_of_key(*k),
        })
        .collect()
}

/// The grouped rows, top down, for the pieces `shown` (indices into `pieces`, in any order):
/// sorted bottom up by their order and, within one order, by their main key (a lower tom
/// lower), then turned top down. `unfolded` says whether a piece (by its id) is open.
pub fn layout(pieces: &[Piece], shown: &[usize], unfolded: &dyn Fn(&str) -> bool) -> Vec<GRow> {
    let mut idx: Vec<usize> = shown.to_vec();
    idx.sort_by_key(|&i| {
        let order = if DRUMMER_ORDER { pieces[i].order } else { 0 };
        (order, pieces[i].strokes[0].key, i)
    });
    idx.dedup();
    let mut out = Vec::new();
    for &i in idx.iter().rev() {
        let p = &pieces[i];
        if p.strokes.len() <= 1 {
            out.push(GRow::Single { piece: i });
        } else if unfolded(&p.id) {
            out.push(GRow::Head { piece: i });
            out.extend((0..p.strokes.len()).map(|s| GRow::Child {
                piece: i,
                stroke: s,
            }));
        } else {
            out.push(GRow::Folded { piece: i });
        }
    }
    out
}

/// The pieces shown for the keys today's rule shows (`drum_grid::rows`): every piece one of
/// whose keys is shown, and a key no piece holds as a piece of its own (its name `fallback`).
pub fn shown(pieces: &mut Vec<Piece>, keys: &[u8], fallback: &dyn Fn(u8) -> String) -> Vec<usize> {
    let mut out = Vec::new();
    for &k in keys {
        let i = match pieces.iter().position(|p| p.has(k)) {
            Some(i) => i,
            None => {
                pieces.push(Piece {
                    id: format!("key{k}"),
                    name: fallback(k),
                    order: order_of(PieceKind::Percussion) + 50,
                    strokes: vec![Stroke {
                        key: k,
                        id: String::new(),
                        name: fallback(k),
                    }],
                });
                pieces.len() - 1
            }
        };
        if !out.contains(&i) {
            out.push(i);
        }
    }
    out
}

#[path = "drum_grid_pieces.rs"]
mod pieces_of;
pub use pieces_of::{gm_pieces, pieces, split_name};

#[path = "drum_grid_axis.rs"]
mod axis_of;
pub use axis_of::{
    axis, is_open, kit_strokes, mark, set_by_piece, set_open, set_stroke, GLane, LaneKind,
    LaneStroke,
};

/// Whether `track`'s kit groups at all (some piece has more than one stroke): a kit of
/// single pads (Pulsus's) looks the same grouped or not.
pub fn groups(track: &Track) -> bool {
    pieces(track).is_some_and(|p| p.iter().any(|p| p.strokes.len() > 1))
}

#[cfg(test)]
#[path = "drum_grid_groups_tests.rs"]
mod tests;
