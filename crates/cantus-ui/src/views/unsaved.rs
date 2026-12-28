//! *Save changes?* before **New** and **Open** replace a project with unsaved changes
//! (round 22; found by the beta manual's author): Save / Don't save / Cancel, as the demo
//! picker already asks. Drawn with the dialogs' kit pieces (`interop::form`).

use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::Style;
use egui::{Align2, Vec2};
use std::path::PathBuf;

/// What waits for the answer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Then {
    New,
    /// The open dialog.
    Open,
    /// A file already chosen (a drop, a recent file, a test).
    OpenPath(PathBuf),
    /// The demo picker's demo `i` (its own *unsaved* question's **Save**).
    Demo(usize),
    /// A new project from a template (round 31, ADR 0072).
    Template(crate::templates::TemplateRef),
}

/// The answer.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Answer {
    Save,
    DontSave,
    Cancel,
}

impl CantusApp {
    /// *New*: at once when nothing is unsaved, else after the question.
    pub fn request_new(&mut self) {
        self.ask_or(Then::New);
    }

    /// *Open…*: at once when nothing is unsaved, else after the question.
    pub fn request_open(&mut self) {
        self.ask_or(Then::Open);
    }

    /// Open `path`, asking first when the project has unsaved changes.
    pub fn request_open_path(&mut self, path: PathBuf) {
        self.ask_or(Then::OpenPath(path));
    }

    fn ask_or(&mut self, then: Then) {
        // A save in flight lands first: then there may be nothing left to ask about.
        self.wait_for_save();
        // A recording or a write pass in progress is unsaved work too: it ends into the
        // project first, so the question sees it and *Save* writes it (fix-round review).
        self.end_passes();
        if self.bus.is_dirty() {
            self.unsaved_prompt = Some(then);
        } else {
            self.carry_out(then);
        }
    }

    pub(crate) fn carry_out(&mut self, then: Then) {
        match then {
            Then::New => self.new_project(),
            Then::Open => self.open_dialog(),
            Then::OpenPath(p) => self.open(&p),
            Then::Demo(i) => crate::views::demos::open(self, i),
            Then::Template(tpl) => self.new_from_template(&tpl),
        }
    }

    /// Answer the question. *Save* that does not save (cancelled, failed) goes no further;
    /// the save is written on a thread (`save_job`) and what was asked for is carried out
    /// once it has landed.
    pub fn answer_unsaved(&mut self, answer: Answer) {
        let Some(then) = self.unsaved_prompt.take() else {
            return;
        };
        match answer {
            Answer::Cancel => {}
            Answer::DontSave => self.carry_out(then),
            Answer::Save => self.save_then(then),
        }
    }
}

impl CantusApp {
    /// Save, then do `then` once the save has landed — at once if nothing needed saving
    /// or it was written here; never if the save was cancelled or failed.
    pub(crate) fn save_then(&mut self, then: Then) {
        if self.saving.then.is_some() && self.save_in_flight() {
            // A save for an errand is being written already: this errand takes the place
            // of that one, and the same save serves it.
            self.saving.then = Some(then);
            return;
        }
        self.save();
        if self.save_in_flight() {
            self.saving.then = Some(then);
        } else if !self.bus.is_dirty() {
            self.carry_out(then);
        }
    }
}

/// Draw the question while it is asked.
pub fn frame(app: &mut CantusApp, ctx: &egui::Context) {
    if app.unsaved_prompt.is_none() {
        return;
    }
    let name = app.project().name.clone();
    let mut answer = None;
    crate::kit::dialog::window(t("unsaved.title")) // r39:el-controls
        .id(egui::Id::new("cantus-unsaved"))
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            // r39:el-controls — the kit's title row (its close key cancels).
            if crate::kit::dialog::title(ui, &t("unsaved.title")) {
                answer = Some(Answer::Cancel);
            }
            // r51:panels — board 11's pattern: one sentence; Don't save at the left, Cancel
            // and Save at the right; Esc cancels.
            let s = Style::current();
            ui.set_width(s.s(420.0));
            crate::kit::dialog_parts::lead(ui, &tf("unsaved.text", &[("name", &name)]));
            let p = crate::kit::dialog_parts::footer(
                ui,
                Some(&t("unsaved.dont_save")),
                &t("unsaved.cancel"),
                &t("unsaved.save"),
                true,
            );
            if p.primary {
                answer = Some(Answer::Save);
            } else if p.secondary {
                answer = Some(Answer::DontSave);
            } else if p.cancel {
                answer = Some(Answer::Cancel);
            }
        });
    if let Some(a) = answer {
        app.answer_unsaved(a);
    }
}
