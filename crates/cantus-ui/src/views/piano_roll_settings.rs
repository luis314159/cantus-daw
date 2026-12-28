//! Settings ▸ Piano roll (round 51, `w-editors`): the keyboard's names — only each C (the
//! default) or every key, black ones too, in the user's note names (the owner's request of
//! 2026-12-21) — and the roll's look: the board «Rejilla que se lee» (the default) or round
//! 45's, kept a choice (the owner's standing rule: a new look is a setting). Saved with the
//! app's settings, never in a song. In the settings window's row grammar: label | segmented
//! control, a note under each.

use super::workspace_settings::{note, LABEL_W};
use super::workspace_widgets as w;
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::text::Src;
use crate::kit::widgets::segmented;
use crate::views::piano_roll::tech;
use egui::Ui;

/// The page's body.
pub fn page(app: &mut CantusApp, ui: &mut Ui) {
    w::band(ui, Src::Key("roll51.settings.band"));
    ui.horizontal(|ui| {
        w::row_label(ui, "key_names.band", LABEL_W, 24.0);
        let mut sel = usize::from(app.settings.roll.key_names_all);
        let labels = [Src::Key("key_names.only_c"), Src::Key("key_names.all")];
        if segmented(ui, &mut sel, &labels, &t("key_names.band"), 200.0).changed() {
            tech::set_key_names(app, sel == 1);
        }
    });
    note(ui, &t("key_names.what"), false);
    ui.horizontal(|ui| {
        w::row_label(ui, "roll51.settings.look", LABEL_W, 24.0);
        let mut sel = usize::from(!tech::lined(&app.settings.roll));
        let labels = [
            Src::Key("roll51.settings.lined"),
            Src::Key("roll51.settings.classic"),
        ];
        if segmented(ui, &mut sel, &labels, &t("roll51.settings.look"), 300.0).changed() {
            let look = if sel == 1 {
                tech::LOOK_CLASSIC
            } else {
                tech::LOOK_LINED
            };
            tech::set_roll_look(app, look);
        }
    });
    note(ui, &t("roll51.settings.look_note"), false);
}
