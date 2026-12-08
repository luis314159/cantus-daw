//! The one audition voice (the engine's `preview`) and who holds it (round 46 review A3).
//!
//! The sample browser, the preset auditions, the groove preview, the mastering A/B and the
//! audio editor all play through the engine's single audition voice. One owns it at a time:
//! whoever starts **takes** it — at the moment the person asks (a click on a sample, a
//! preset, a groove), not when a render or a decode is ready, so the newest wish wins — and
//! the one that held it is told: its state says it stopped, a render or a decode it waited
//! for is dropped, a loop is not played again. A stop silences the voice only for its
//! holder (stopping a sample never cuts a groove that took the voice since), and the
//! browser's level changes only the sample it set it for.

use crate::app::CantusApp;

/// Who holds the audition voice.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Voice {
    /// Nobody: the voice is silent.
    #[default]
    Free,
    /// The sample browser's audition.
    Sample,
    /// A preset's (or a sound's) rendered audition.
    Preset,
    /// The Grooves panel's preview.
    Groove,
    /// The mastering window's A/B.
    Mastering,
    /// The audio editor's selection.
    Editor,
    /// A strip recorder's take (r47:recorder).
    Recorder,
}

impl CantusApp {
    /// `who` takes the audition voice; whoever held it is told (its state stops, what it
    /// waited for is dropped). The caller then plays (or starts a render that plays when it
    /// is ready, if `who` still holds the voice).
    pub fn take_audition_voice(&mut self, who: Voice) {
        let was = std::mem::replace(&mut self.audition_voice, who);
        if was != who {
            self.release_state(was);
        }
    }

    /// Whether `who` holds the audition voice.
    pub fn holds_audition_voice(&self, who: Voice) -> bool {
        self.audition_voice == who
    }

    /// `who` lets the voice go: silenced (a fade in the engine) only when `who` held it.
    /// Returns whether it did.
    pub fn release_audition_voice(&mut self, who: Voice) -> bool {
        if self.audition_voice != who || who == Voice::Free {
            return false;
        }
        self.audition_voice = Voice::Free;
        self.engine.preview(None);
        true
    }

    /// `who` lets the voice go with nothing sounding (a render that never played): no fade.
    pub fn drop_audition_voice(&mut self, who: Voice) {
        if self.audition_voice == who {
            self.audition_voice = Voice::Free;
        }
    }

    /// The state of `who` told that it no longer plays.
    fn release_state(&mut self, who: Voice) {
        match who {
            Voice::Free => {}
            Voice::Sample => {
                self.samples.preview.playing = None;
                self.samples.preview.pending = None;
            }
            Voice::Preset => {
                let a = &mut self.presets.audition;
                a.cancel();
                a.heard = None;
                a.until = None;
            }
            Voice::Groove => self.grooves.preview.release(),
            Voice::Mastering => self.listen.panel.ab = None,
            Voice::Editor => {
                if let Some(s) = self.editor.session.as_mut() {
                    s.play = None;
                }
            }
            Voice::Recorder => self.strip_rec.play = None, // r47:recorder
        }
    }
}
