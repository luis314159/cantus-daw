//! r45:roll-views — a stub in `r45/roll` with the signatures `roll-views` (ADR 0172) gives the
//! drum grid: the integrator takes `r45/roll-views`' file at the merge.

use crate::app::CantusApp;
use crate::views::clips_chrome::Toolbar;
use cantus_core::{Clip, Track, TrackId};

/// The drum grid's rows for a track's clip (pitch and name), when it shows one.
pub fn axis_rows(track: &Track, clip: &Clip) -> Option<Vec<(u8, String)>> {
    let _ = (track, clip);
    None
}

/// The drum grid's toolbar items.
pub fn toolbar(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    bar: &mut Toolbar,
    id: egui::Id,
    track: TrackId,
) {
    let _ = (app, ui, bar, id, track);
}
