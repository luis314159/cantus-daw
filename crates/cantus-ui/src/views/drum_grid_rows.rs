//! The calm drum grid's rows as controls (round 48, ADR 0185): the chosen row (a click on
//! its header, or on a note of it), M and S on each header — the row's own, on the whole
//! track (ADR 0189) — and *Fold*, every piece at once. Each edit is one undo step; which
//! row is chosen is the view's own.

use super::super::{Axis, Geo};
use super::ms_rects;
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::hint::{self, Caps};
use crate::kit::Style;
use crate::views::drum_grid_groups as gg;
use cantus_core::drumfeel::{self, RowState};
use cantus_core::notation::{DrumFold, MAX_DRUM_FOLDS};
use cantus_core::{Project, TrackId};
use egui::{Rect, Sense, Ui};

/// Every row's M and S, by the axis's lanes.
pub fn heard(axis: &Axis, project: &Project, track: TrackId) -> Vec<RowState> {
    let Some(t) = project.track(track) else {
        return vec![RowState::default(); axis.len()];
    };
    let feel = drumfeel::feel_of(project, track);
    let silent = drumfeel::silent_keys(t, feel);
    let state = |keys: &[u8]| drumfeel::row_state_of(t, feel, silent, keys);
    (0..axis.len())
        .map(|lane| match axis.group(lane) {
            Some(g) => state(&g.keys),
            None => state(&[axis.pitch(lane)]),
        })
        .collect()
}

/// M or S on `lane` — every stroke a folded piece's row holds: one undo step.
pub fn toggle(app: &mut CantusApp, axis: &Axis, lane: usize, solo: bool, track: TrackId) -> bool {
    let keys = crate::views::drum_grid_feel::lane_keys(axis, lane);
    let p = app.project();
    let now = drumfeel::row_state(p, track, &keys);
    let cmd = if solo {
        drumfeel::solo_row(p, track, &keys, !now.soloed)
    } else {
        drumfeel::mute_row(p, track, &keys, !now.muted)
    };
    cmd.is_some_and(|c| app.exec(c))
}

/// The headers' M and S, over the headers' own click (which plays the row and chooses it).
pub(in crate::views::piano_roll) fn keys_input(
    app: &mut CantusApp,
    ui: &mut Ui,
    geo: &Geo<'_>,
    keys: Rect,
    track: TrackId,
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
                toggle(app, geo.axis, lane, i == 1, track);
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
    // r48:kits — once an edit: naming a kit's pieces builds its whole definition.
    let by_piece = app.settings.roll.drum_by_piece;
    let key = (app.epoch, app.bus.revision(), track.0, by_piece);
    let (n, seen) = app.piano_roll.folds.get();
    if let Some((_, state)) = seen.filter(|(k, _)| *k == key) {
        return state;
    }
    let (ids, folded) = foldable(app, track);
    let state = (!ids.is_empty()).then_some(folded);
    app.piano_roll.folds.set((n + 1, Some((key, state))));
    state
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
