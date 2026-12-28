//! r51:theme — what Settings ▸ Appearance offers under the theme for the themes that bring
//! it (ADR 0201): the quiet light's switch where the theme in use has a light, and *Recolour
//! the tracks with the theme* where it has colours of its own for them. A theme with neither
//! shows nothing here.

use super::appearance_preview::segmented_fit as segmented;
use super::workspace_settings::{note, LABEL_W};
use super::workspace_widgets as w;
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::text::Src;
use egui::Ui;

/// A line under a row, in the values' column.
fn says(ui: &mut Ui, key: &str) {
    ui.horizontal(|ui| {
        w::row_label(ui, "", LABEL_W, 18.0);
        ui.vertical(|ui| note(ui, &t(key), false));
    });
}

/// The rows of the theme in use.
pub(super) fn rows(app: &mut CantusApp, ui: &mut Ui) {
    let system_dark = app.appearance_page.system_dark;
    let theme = app.appearance.resolve(system_dark);
    if crate::theme_light::of(&theme.light).is_some() {
        ui.horizontal(|ui| {
            w::row_label(ui, "look.quiet_light", LABEL_W, 24.0);
            let mut sel = usize::from(!app.appearance.quiet_light);
            let labels = [
                Src::Key("look.quiet_light.on"),
                Src::Key("look.quiet_light.off"),
            ];
            if segmented(ui, &mut sel, &labels, &t("look.quiet_light"), 160.0).changed() {
                app.appearance.quiet_light = sel == 0;
                app.apply_appearance();
                app.store_appearance();
            }
        });
        says(ui, "look.quiet_light.help");
    }
    if theme.track_colours().is_some() {
        ui.horizontal(|ui| {
            w::row_label(ui, "", LABEL_W, 24.0);
            let can = app.can_recolour_tracks();
            if w::button(ui, Src::Key("look.recolour_tracks"), 0.0, can).clicked() {
                app.recolour_tracks();
            }
        });
        says(ui, "look.recolour_tracks.help");
    }
}
