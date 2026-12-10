//! The calm drum grid's rows as controls (round 48, ADR 0185): the chosen row (a click on
//! its header, or on a note of it), M and S on each header — the row's notes of this clip
//! muted, or every other row's — and *Fold*, every piece at once. Each edit is one undo
//! step; which row is chosen is the view's own.

use super::super::{Axis, Geo};
use super::ms_rects;
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::hint::{self, Caps};
use crate::kit::Style;
use crate::views::drum_grid_groups as gg;
use cantus_core::notation::{DrumFold, MAX_DRUM_FOLDS};
use cantus_core::{Clip, ClipId, Command, Note, TrackId};
use egui::{Rect, Sense, Ui};

/// What a row's notes say of its keys.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct Heard {
    /// The row's notes in the clip, and those muted.
    pub notes: u32,
    pub silent: u32,
    /// Every note of the row is muted (M lit), and it is the only row that is not (S lit).
    pub muted: bool,
    pub soloed: bool,
}

/// Every row's notes, by the axis's lanes.
pub fn heard(axis: &Axis, clip: &Clip) -> Vec<Heard> {
    let mut out = vec![Heard::default(); axis.len()];
    // Each key's row looked up once, not once a note (a clip may hold twenty thousand).
    let lanes: [Option<usize>; 128] = std::array::from_fn(|k| axis.lane_of(k as u8));
    for n in &clip.notes {
        let lane = lanes[usize::from(n.pitch.min(127))];
        if let Some(h) = lane.and_then(|l| out.get_mut(l)) {
            h.notes += 1;
            h.silent += u32::from(n.muted);
        }
    }
    let (notes, silent): (u32, u32) = out
        .iter()
        .fold((0, 0), |(a, b), h| (a + h.notes, b + h.silent));
    for h in &mut out {
        h.muted = h.notes > 0 && h.silent == h.notes;
        let others = notes - h.notes;
        h.soloed = h.notes > 0 && h.silent == 0 && others > 0 && silent == others;
    }
    out
}

/// The notes a row's M (`solo` false) or S changes, with their new state: M mutes the row's
/// notes, or sounds them when every one is muted; S mutes every other row's and sounds its
/// own, or sounds every note when it already is the only row heard.
pub fn toggled(axis: &Axis, clip: &Clip, lane: usize, solo: bool) -> Vec<Note> {
    let h = heard(axis, clip).get(lane).copied().unwrap_or_default();
    if h.notes == 0 {
        return Vec::new();
    }
    clip.notes
        .iter()
        .filter_map(|n| {
            let here = axis.lane_of(n.pitch) == Some(lane);
            let muted = if solo {
                !h.soloed && !here
            } else if here {
                !h.muted
            } else {
                return None;
            };
            (n.muted != muted).then(|| Note { muted, ..n.clone() })
        })
        .collect()
}

/// M or S on `lane`: one undo step, nothing when the row has no notes.
pub fn toggle(
    app: &mut CantusApp,
    axis: &Axis,
    lane: usize,
    solo: bool,
    track: TrackId,
    clip: ClipId,
) -> bool {
    let notes = app
        .project()
        .track(track)
        .and_then(|t| t.clip(clip))
        .map(|c| toggled(axis, c, lane, solo))
        .unwrap_or_default();
    if notes.is_empty() {
        return false;
    }
    app.exec(Command::Batch {
        label_key: "cmd.mute_notes".into(),
        commands: vec![Command::SetNotes { track, clip, notes }],
    })
}

/// The headers' M and S, over the headers' own click (which plays the row and chooses it).
pub(in crate::views::piano_roll) fn keys_input(
    app: &mut CantusApp,
    ui: &mut Ui,
    geo: &Geo<'_>,
    keys: Rect,
    track: TrackId,
    clip: ClipId,
) {
    let s = Style::current();
    for (lane, r) in geo.lane_bands(keys.left(), keys.right()) {
        if geo.axis.is_head(lane) {
            continue;
        }
        let Some(ms) = ms_rects(r, &s) else {
            continue;
        };
        for (i, kr) in ms.into_iter().enumerate() {
            let id = ui.id().with(("drum-row-key", track.0, lane, i));
            let resp = ui.interact(kr, id, Sense::click());
            if resp.hovered() {
                let key = ["drum_look.mute_tip", "drum_look.solo_tip"][i];
                hint::set_text(ui.ctx(), &t(key), geo.axis.name_ref(lane), Caps::NONE);
            }
            if resp.clicked() {
                toggle(app, geo.axis, lane, i == 1, track, clip);
            }
        }
    }
}

/// Choose `lane`: its band lit, the lanes under the grid its own.
pub fn choose(app: &mut CantusApp, axis: &Axis, lane: usize, track: TrackId) {
    if !axis.is_head(lane) && lane < axis.len() {
        app.piano_roll.drum_row = Some((track, axis.pitch(lane)));
    }
}

/// The pieces of several strokes the track's kit has, and whether every one is folded.
fn foldable(app: &CantusApp, track: TrackId) -> (Vec<String>, bool) {
    let Some(tr) = app.project().track(track) else {
        return (Vec::new(), false);
    };
    let ids: Vec<String> = gg::pieces(tr)
        .unwrap_or_default()
        .into_iter()
        .filter(|p| p.strokes.len() > 1)
        .map(|p| p.id)
        .collect();
    let folded = app.settings.roll.drum_by_piece && ids.iter().all(|id| !gg::is_open(tr, id));
    (ids, folded)
}

/// Whether the toolbar's *Fold* is offered (some piece has several strokes) and lit (every
/// one is folded).
pub fn fold_state(app: &CantusApp, track: TrackId) -> Option<bool> {
    let (ids, folded) = foldable(app, track);
    (!ids.is_empty()).then_some(folded)
}

/// *Fold*: every piece folded onto one row, or — when they all are — unfolded; one undo
/// step, kept with the song. A grid of one row a stroke is grouped by piece first.
pub fn fold_all(app: &mut CantusApp, track: TrackId) {
    let (ids, folded) = foldable(app, track);
    if ids.is_empty() {
        return;
    }
    if !app.settings.roll.drum_by_piece {
        gg::set_by_piece(app, true);
    }
    let Some(mut st) = app.project().track(track).map(|t| t.score.clone()) else {
        return;
    };
    let was = st.drum_folds.clone();
    st.drum_folds.retain(|f| !ids.contains(&f.piece));
    let room = MAX_DRUM_FOLDS.saturating_sub(st.drum_folds.len());
    st.drum_folds
        .extend(ids.into_iter().take(room).map(|piece| DrumFold {
            piece,
            open: folded,
        }));
    if st.drum_folds != was {
        app.set_track_score(track, st);
    }
    app.piano_roll.forget_axis();
}
