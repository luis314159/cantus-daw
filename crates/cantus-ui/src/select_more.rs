//! r51:window — the Edit menu's «Same colour» and «Invert selection» (board W15).
//!
//! Selection is the view's, not the project's: like Select all, neither is a command nor
//! an undo step. Each acts where Select all acts — the arrangement's clips while the
//! arrangement has the focus, the edited clip's notes in the piano roll, the pitch editor's
//! notes over an audio clip — so the three rows of the menu's «Select» section always mean
//! the same scope.
//!
//! «Same colour» matches what the screen paints: a clip's colour is its own or, unset, its
//! track's; a note's colour exists only in the drum grid, where every row wears its
//! family's (ADR 0185). The melodic roll paints every note in the clip's one hue, so there
//! the row is off and the action says why.

use crate::app::{CantusApp, EditFocus};
use crate::clips::ClipRef;
use crate::i18n::t;
use cantus_core::Color;

impl CantusApp {
    /// Whether the selection's scope is the arrangement's clips (else the edited clip's
    /// notes). The arrangement focused is enough: inverting nothing there is every clip.
    fn selecting_clips(&self) -> bool {
        self.focus == EditFocus::Arrangement
    }

    /// The colour the arrangement paints clip `r` in: its own, or its track's.
    pub fn clip_color(&self, r: ClipRef) -> Option<Color> {
        let track = self.project().track(r.0)?;
        Some(track.clip(r.1)?.color.unwrap_or(track.color))
    }

    /// Whether «Same colour» has something to match: a clip selected in the arrangement,
    /// or, in the drum grid, a selected note.
    pub fn can_select_same_color(&self) -> bool {
        if self.selecting_clips() {
            return !self.clip_selection().is_empty();
        }
        self.pitch_editing().is_none() && self.note_axis().pads() && !self.selected_notes.is_empty()
    }

    /// «Same colour»: every clip whose colour is one of the selected clips' — or, in the
    /// drum grid, every note of the edited clip in a row of a selected note's family. With
    /// nothing to match, the status line says what to select.
    pub fn select_same_color(&mut self) {
        if self.selecting_clips() {
            let sel = self.clip_selection();
            let colors: Vec<Color> = sel.iter().filter_map(|r| self.clip_color(*r)).collect();
            if colors.is_empty() {
                self.set_status(t("select51.same_color_none"));
                return;
            }
            let all: Vec<ClipRef> = self
                .project()
                .tracks
                .iter()
                .flat_map(|t| {
                    t.clips
                        .iter()
                        .filter(|c| colors.contains(&c.color.unwrap_or(t.color)))
                        .map(move |c| (t.id, c.id))
                })
                .collect();
            self.set_clip_selection(all);
            return;
        }
        if self.pitch_editing().is_some() {
            self.set_status(t("select51.same_color_one"));
            return;
        }
        let axis = self.note_axis();
        if !axis.pads() {
            self.set_status(t("select51.same_color_one"));
            return;
        }
        let Some((tr, c)) = self.selected_track.zip(self.selected_clip) else {
            return;
        };
        let Some(clip) = self.project().track(tr).and_then(|t| t.clip(c)) else {
            return;
        };
        let family = |pitch| axis.lane_of(pitch).map(|l| axis.family(l));
        let families: Vec<_> = clip
            .notes
            .iter()
            .filter(|n| self.selected_notes.contains(&n.id))
            .filter_map(|n| family(n.pitch))
            .collect();
        if families.is_empty() {
            self.set_status(t("select51.same_color_none"));
            return;
        }
        let ids = clip
            .notes
            .iter()
            .filter(|n| family(n.pitch).is_some_and(|f| families.contains(&f)))
            .map(|n| n.id)
            .collect();
        self.selected_notes = ids;
    }

    /// «Invert selection»: what was selected is not, and what was not is — every clip in
    /// the arrangement, every note of the edited clip, every note of the pitch editor.
    pub fn invert_selection(&mut self) {
        if self.pitch_action_scope_invert() {
            return;
        }
        if self.selecting_clips() {
            let sel = self.clip_selection();
            let rest: Vec<ClipRef> = self
                .project()
                .tracks
                .iter()
                .flat_map(|t| t.clips.iter().map(move |c| (t.id, c.id)))
                .filter(|r| !sel.contains(r))
                .collect();
            if rest.is_empty() {
                self.clear_clip_selection();
            } else {
                self.set_clip_selection(rest);
            }
            return;
        }
        let Some((tr, c)) = self.selected_track.zip(self.selected_clip) else {
            return;
        };
        if let Some(clip) = self.project().track(tr).and_then(|t| t.clip(c)) {
            let ids = clip
                .notes
                .iter()
                .map(|n| n.id)
                .filter(|id| !self.selected_notes.contains(id))
                .collect();
            self.selected_notes = ids;
        }
    }

    /// The pitch editor's notes inverted, when it is the editor in focus; whether it was.
    fn pitch_action_scope_invert(&mut self) -> bool {
        let Some((track, clip)) = self.pitch_editing() else {
            return false;
        };
        let take = self.pitch_take(track, clip);
        if let Some(edit) = self.pitch_edit(track, clip, &take) {
            let sel = &self.pitch.view.selected;
            let ids = edit
                .notes
                .iter()
                .map(|n| n.id)
                .filter(|id| !sel.contains(id))
                .collect();
            self.pitch.view.selected = ids;
        }
        true
    }
}
