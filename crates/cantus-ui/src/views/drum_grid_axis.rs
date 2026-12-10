//! r46:drum-song — the grouped grid as the roll's axis (ADR 0179): a lane per row, bottom up,
//! each knowing its piece, its keys, how each stroke on it reads, and whether it is a
//! folded piece, an unfolded piece's head or one of its strokes. The folded state is the
//! track's (`ScoreSettings::drum_folds`, one undo step); the setting and the stroke brush
//! are the app's (`RollPrefs`).

use super::{layout, pieces, shown, GRow, Piece, START_FOLDED};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::views::piano_roll::tech::RollPrefs;
use crate::views::piano_roll::Axis;
use cantus_core::notation::{DrumFold, MAX_DRUM_FOLDS};
use cantus_core::{Clip, Track, TrackId};

/// What a lane is.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum LaneKind {
    /// A piece of one stroke.
    Single,
    /// A piece of several strokes, folded: every stroke's notes here.
    Folded,
    /// An unfolded piece's head: no notes; a click on its key folds it.
    Head,
    /// One stroke of an unfolded piece.
    Child,
}

/// One stroke on a lane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LaneStroke {
    pub key: u8,
    /// Its stable id (`rimshot`, `open`…), empty for a key named by nothing but itself.
    pub id: String,
    /// Its short mark on a folded row («Ar», «F»); empty for the main stroke.
    pub mark: String,
    /// Its place in its piece, 0 the main stroke.
    pub index: usize,
}

/// One lane of the grouped grid.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GLane {
    pub kind: LaneKind,
    /// The piece's stable id (what the fold is kept by).
    pub piece: String,
    /// The keys whose notes stand on this lane (none for a head).
    pub keys: Vec<u8>,
    pub strokes: Vec<LaneStroke>,
    /// The marks of the strokes past the main one that the clip plays on a folded lane, in
    /// the piece's order: its key's legend.
    pub legend: Vec<String>,
    /// r48:drum — those strokes' ids, beside their marks (the calm grid draws a glyph).
    pub legend_ids: Vec<String>,
    /// r48:drum — the piece's family (cymbals, toms, hi-hat, snare, kick, the rest): the
    /// function hue its notes and its mark take.
    pub family: crate::kit::tokens::Function,
    /// The piece's top lane: a line above it parts it from the piece over it.
    pub top: bool,
}

impl GLane {
    pub fn stroke(&self, key: u8) -> Option<&LaneStroke> {
        self.strokes.iter().find(|s| s.key == key)
    }

    /// Whether a click on its key folds or unfolds it.
    pub fn folds(&self) -> bool {
        matches!(self.kind, LaneKind::Folded | LaneKind::Head)
    }
}

/// A stroke's short mark (`drum_song.mark.<id>`), else the first two letters of its name.
pub fn mark(id: &str, name: &str) -> String {
    if !id.is_empty() {
        let k = format!("drum_song.mark.{id}");
        let s = t(&k);
        if s != k {
            return s;
        }
    }
    name.chars()
        .filter(|c| c.is_alphanumeric())
        .take(2)
        .collect()
}

/// Whether `piece` is unfolded on `track`: as the user left it, else as the grid starts.
pub fn is_open(track: &Track, piece: &str) -> bool {
    track
        .score
        .drum_folds
        .iter()
        .find(|f| f.piece == piece)
        .map_or(!START_FOLDED, |f| f.open)
}

/// Fold or unfold `piece` on `track`: one undo step, kept with the song.
pub fn set_open(app: &mut CantusApp, track: TrackId, piece: &str, open: bool) {
    let Some(tr) = app.project().track(track) else {
        return;
    };
    if is_open(tr, piece) == open {
        return;
    }
    let mut s = tr.score.clone();
    s.drum_folds.retain(|f| f.piece != piece);
    s.drum_folds.push(DrumFold {
        piece: piece.to_string(),
        open,
    });
    if s.drum_folds.len() > MAX_DRUM_FOLDS {
        s.drum_folds.remove(0);
    }
    app.set_track_score(track, s);
}

/// Group the strokes under their piece or not (a setting kept across sessions).
pub fn set_by_piece(app: &mut CantusApp, on: bool) {
    app.settings.roll.drum_by_piece = on;
    app.store_settings();
    app.piano_roll.forget_axis();
}

/// The stroke brush (`""`: each piece's main stroke), kept across sessions.
pub fn set_stroke(app: &mut CantusApp, id: &str) {
    app.settings.roll.drum_stroke = id.to_string();
    app.store_settings();
    app.piano_roll.forget_axis();
}

/// The strokes the brush offers for a kit: every stroke past a piece's main one, once by
/// its id, in the kit's order (its name the first piece's word for it).
pub fn kit_strokes(pieces: &[Piece]) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for p in pieces.iter().filter(|p| p.strokes.len() > 1) {
        for s in &p.strokes[1..] {
            if !s.id.is_empty() && !out.iter().any(|(id, _)| *id == s.id) {
                out.push((s.id.clone(), s.name.clone()));
            }
        }
    }
    out
}

/// The roll's axis for a kit grouped by piece, or `None` (the setting is off, the track is
/// not a kit, or no piece has two strokes: the grid stays round 45's). `extra` are the
/// pieces added with *+ Row*.
pub fn axis(track: &Track, clip: &Clip, extra: &[u8], prefs: &RollPrefs) -> Option<Axis> {
    if !prefs.drum_by_piece {
        return None;
    }
    let mut ps = pieces(track)?;
    if !ps.iter().any(|p| p.strokes.len() > 1) {
        return None;
    }
    let keys: Vec<u8> = super::super::drum_grid::rows(track, clip, track.score.all_rows, extra)?
        .into_iter()
        .map(|r| r.key)
        .collect();
    let named = super::super::drum_grid::names(track);
    let fallback = |k: u8| super::super::drum_grid::row_name(k, &named);
    let shown_idx = shown(&mut ps, &keys, &fallback);
    let rows = layout(&ps, &shown_idx, &|id| is_open(track, id));
    let brush = (!prefs.drum_stroke.is_empty()).then_some(prefs.drum_stroke.as_str());
    let mut used: Vec<u8> = clip.notes.iter().map(|n| n.pitch).collect();
    used.sort_unstable();
    used.dedup();
    let (mut pitches, mut names, mut lanes) = (Vec::new(), Vec::new(), Vec::new());
    let mut last_piece = usize::MAX;
    // Top down here; the roll's lanes are bottom up.
    for r in &rows {
        let p = &ps[r.piece()];
        let top = r.piece() != last_piece;
        last_piece = r.piece();
        let stroke = |i: usize| LaneStroke {
            key: p.strokes[i].key,
            id: p.strokes[i].id.clone(),
            mark: if i == 0 {
                String::new()
            } else {
                mark(&p.strokes[i].id, &p.strokes[i].name)
            },
            index: i,
        };
        let (kind, pitch, name, strokes) = match *r {
            GRow::Single { .. } => (LaneKind::Single, p.strokes[0].key, &p.name, vec![stroke(0)]),
            GRow::Folded { .. } => (
                LaneKind::Folded,
                p.key_for(brush),
                &p.name,
                (0..p.strokes.len()).map(stroke).collect(),
            ),
            GRow::Head { .. } => (LaneKind::Head, p.strokes[0].key, &p.name, Vec::new()),
            GRow::Child { stroke: i, .. } => (
                LaneKind::Child,
                p.strokes[i].key,
                &p.strokes[i].name,
                vec![stroke(i)],
            ),
        };
        let (legend, legend_ids) = if kind == LaneKind::Folded {
            // r48:drum — the foot last, as a drummer reads a hi-hat's: open, then its pedal.
            let foot = |s: &&LaneStroke| s.id == "pedal";
            let held = |s: &&LaneStroke| s.index > 0 && used.binary_search(&s.key).is_ok();
            let hands = strokes.iter().filter(held).filter(|s| !foot(s));
            hands
                .chain(strokes.iter().filter(held).filter(foot))
                .map(|s| (s.mark.clone(), s.id.clone()))
                .unzip()
        } else {
            (Vec::new(), Vec::new())
        };
        pitches.push(pitch);
        names.push(name.clone());
        lanes.push(GLane {
            kind,
            piece: p.id.clone(),
            keys: strokes.iter().map(|s| s.key).collect(),
            strokes,
            legend,
            legend_ids,
            family: super::family(p.order),
            top,
        });
    }
    pitches.reverse();
    names.reverse();
    lanes.reverse();
    Some(Axis::grouped(pitches, names, lanes))
}
