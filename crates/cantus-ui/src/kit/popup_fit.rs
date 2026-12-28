//! Every menu and popover kept inside the window (r51:window, GitHub issue #6: on a 1080p or
//! 1440p screen at 125 %, a clip's right-click menu after a recording ran past the screen's
//! foot, its last rows out of reach). egui's popup already flips a sheet above its anchor or
//! shifts it to fit; a sheet taller than the window still ran off its foot. Shown through
//! [`PopupFit::show_fit`], it scrolls inside instead ([`super::menu::fit`]): the wheel, the
//! kit's bar, and the keys walking a menu bring their row into view.

/// [`egui::Popup::show`] with its contents fitted to the window.
pub trait PopupFit {
    fn show_fit<R>(self, add: impl FnOnce(&mut egui::Ui) -> R) -> Option<egui::InnerResponse<R>>;
}

impl PopupFit for egui::Popup<'_> {
    fn show_fit<R>(self, add: impl FnOnce(&mut egui::Ui) -> R) -> Option<egui::InnerResponse<R>> {
        self.show(|ui| super::menu::fit(ui, add))
    }
}
