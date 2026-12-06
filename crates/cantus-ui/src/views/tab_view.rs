//! r45:roll-views — a stub in `r45/roll` with the signature `roll-views` (ADR 0172) gives the
//! tablature view's toolbar: the integrator takes `r45/roll-views`' file at the merge.

use crate::app::CantusApp;
use crate::views::clips_chrome::Toolbar;
use cantus_core::TrackId;

/// The tablature view's toolbar items.
pub fn toolbar(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    bar: &mut Toolbar,
    id: egui::Id,
    track: TrackId,
) {
    let _ = (app, ui, bar, id, track);
}
