//! r46:drum-song — where a kit's pieces come from (ADR 0179): Tympanum's kit definition, a
//! track's own names «Piece · Stroke», General MIDI's keys grouped as a drummer groups them.

use super::{order_of, Piece, Stroke};
use crate::i18n::t;
use cantus_core::inst::tympanum_kit::PieceKind;
use cantus_core::Track;

/// General MIDI's pieces of more than one key, the main stroke first (key, stroke id). A key
/// not here is a piece of its own. The ride's 59 is a second ride, not a stroke of the first.
/// A piece's id, its kind and its strokes (key, stroke id).
type GmGroup = (&'static str, PieceKind, &'static [(u8, &'static str)]);

const GM_GROUPS: &[GmGroup] = &[
    ("kick", PieceKind::Kick, &[(36, "std"), (35, "acoustic")]),
    (
        "snare",
        PieceKind::Snare,
        &[(38, "center"), (40, "electric"), (37, "sidestick")],
    ),
    (
        "hihat",
        PieceKind::HiHat,
        &[(42, "closed"), (44, "pedal"), (46, "open")],
    ),
    ("ride", PieceKind::Ride, &[(51, "bow"), (53, "bell")]),
    (
        "conga_hi",
        PieceKind::Percussion,
        &[(63, "open"), (62, "mute")],
    ),
    (
        "whistle",
        PieceKind::Percussion,
        &[(72, "long"), (71, "short")],
    ),
    (
        "guiro",
        PieceKind::Percussion,
        &[(74, "long"), (73, "short")],
    ),
    (
        "cuica",
        PieceKind::Percussion,
        &[(79, "open"), (78, "mute")],
    ),
    (
        "triangle",
        PieceKind::Percussion,
        &[(81, "open"), (80, "mute")],
    ),
];

/// The kind of piece a General MIDI key is (its order in the grid).
pub(super) fn gm_kind(key: u8) -> PieceKind {
    match key {
        35 | 36 => PieceKind::Kick,
        37..=40 => PieceKind::Snare,
        42 | 44 | 46 => PieceKind::HiHat,
        41 | 43 => PieceKind::FloorTom,
        45 | 47 | 48 | 50 => PieceKind::RackTom,
        51 | 53 | 59 => PieceKind::Ride,
        49 | 57 => PieceKind::Crash,
        55 => PieceKind::Splash,
        52 => PieceKind::China,
        54 => PieceKind::Tambourine,
        56 => PieceKind::Cowbell,
        _ => PieceKind::Percussion,
    }
}

/// A stroke's name: Tympanum's articulation words where they say it (`tympanum.art.*`),
/// else this area's (`drum_song.stroke.*`).
fn stroke_name(id: &str) -> String {
    let own = format!("tympanum.art.{id}");
    let s = t(&own);
    if s != own {
        return s;
    }
    t(&format!("drum_song.stroke.{id}"))
}

/// General MIDI's pieces for `keys` (each key with its row name, as the grid names a
/// single key): a group's keys become one piece when the kit names at least two of them.
pub fn gm_pieces(keys: &[(u8, String)]) -> Vec<Piece> {
    let mut out: Vec<Piece> = Vec::new();
    let mut taken: Vec<u8> = Vec::new();
    for (id, kind, strokes) in GM_GROUPS {
        let have: Vec<&(u8, &str)> = strokes
            .iter()
            .filter(|(k, _)| keys.iter().any(|(n, _)| n == k))
            .collect();
        if have.len() < 2 {
            continue;
        }
        taken.extend(have.iter().map(|(k, _)| *k));
        out.push(Piece {
            id: format!("gm:{id}"),
            name: t(&format!("drum_song.piece.{id}")),
            order: order_of(*kind),
            strokes: have
                .iter()
                .map(|(k, s)| Stroke {
                    key: *k,
                    id: (*s).to_string(),
                    name: stroke_name(s),
                })
                .collect(),
        });
    }
    for (k, name) in keys {
        if taken.contains(k) {
            continue;
        }
        out.push(single(*k, name, order_of(gm_kind(*k))));
    }
    out
}

fn single(key: u8, name: &str, order: u16) -> Piece {
    Piece {
        id: format!("k{key}"),
        name: name.to_string(),
        order,
        strokes: vec![Stroke {
            key,
            id: String::new(),
            name: name.to_string(),
        }],
    }
}

/// A user's drum name «Piece · Stroke» (or «Piece - Stroke») split in two; `None` for a
/// name of one part.
pub fn split_name(name: &str) -> Option<(&str, &str)> {
    for sep in [" · ", " - ", " – "] {
        if let Some((a, b)) = name.split_once(sep) {
            let (a, b) = (a.trim(), b.trim());
            if !a.is_empty() && !b.is_empty() {
                return Some((a, b));
            }
        }
    }
    None
}

/// The track's pieces (every named key in one), or `None` when it is not a kit.
pub fn pieces(track: &Track) -> Option<Vec<Piece>> {
    if !super::super::drum_grid::is_kit(track) {
        return None;
    }
    let mut out = tympanum(track).unwrap_or_default();
    let named = super::super::drum_grid::names(track);
    let gm_named = |key: u8, raw: &str| {
        raw == cantus_core::pads::import::gm_name(key)
            || cantus_core::inst::sampler::gm_drum_name(key) == Some(raw)
    };
    // The user's «Piece · Stroke» names first, in the order written: a piece's first
    // stroke is its main one.
    let mut own: Vec<(String, Piece)> = Vec::new();
    for d in &track.score.drum_names {
        if out.iter().any(|p| p.has(d.key)) || gm_named(d.key, &d.name) {
            continue;
        }
        if own.iter().any(|(_, p)| p.has(d.key)) {
            continue;
        }
        let Some((piece, stroke)) = split_name(&d.name) else {
            continue;
        };
        let s = Stroke {
            key: d.key,
            id: stroke.to_lowercase(),
            name: stroke.to_string(),
        };
        match own.iter_mut().find(|(p, _)| p == piece) {
            Some((_, p)) => p.strokes.push(s),
            None => own.push((
                piece.to_string(),
                Piece {
                    id: format!("u:{piece}"),
                    name: piece.to_string(),
                    order: order_of(gm_kind(d.key)),
                    strokes: vec![s],
                },
            )),
        }
    }
    let mut gm: Vec<(u8, String)> = Vec::new();
    for (key, raw) in &named {
        if out.iter().any(|p| p.has(*key)) || own.iter().any(|(_, p)| p.has(*key)) {
            continue;
        }
        let name = super::super::drum_grid::row_name(*key, &named);
        if gm_named(*key, raw) && (35..=81).contains(key) {
            gm.push((*key, name));
        } else {
            out.push(single(*key, &name, order_of(gm_kind(*key))));
        }
    }
    out.extend(own.into_iter().map(|(_, p)| p));
    out.extend(gm_pieces(&gm));
    Some(out)
}

/// Tympanum's pieces from its kit's definition, with the names its editor shows.
fn tympanum(track: &Track) -> Option<Vec<Piece>> {
    use cantus_core::inst::tympanum::{cmd, KitRef};
    let cantus_core::InstrumentSpec::Native(n) = &track.instrument else {
        return None;
    };
    if n.kind != cantus_core::InstrumentKind::AcousticDrums {
        return None;
    }
    let def = cmd::definition(&KitRef::of(n))?;
    let said = |label: &str, raw: &str| {
        if label.contains('.') {
            t(label)
        } else if label.is_empty() {
            raw.to_string()
        } else {
            label.to_string()
        }
    };
    let mut out: Vec<Piece> = Vec::new();
    for p in &def.pieces {
        let strokes: Vec<Stroke> = p
            .articulations
            .iter()
            // a key the user named is the user's, and a key two pieces claim the first's
            .filter(|a| !track.score.drum_names.iter().any(|d| d.key == a.key))
            .filter(|a| !out.iter().any(|q| q.has(a.key)))
            .map(|a| Stroke {
                key: a.key,
                id: a.id.clone(),
                name: said(&a.label, &a.id),
            })
            .collect();
        if strokes.is_empty() {
            continue;
        }
        out.push(Piece {
            id: format!("p{}", p.index),
            name: said(&p.label, &p.name),
            order: order_of(p.kind),
            strokes,
        });
    }
    (!out.is_empty()).then_some(out)
}
