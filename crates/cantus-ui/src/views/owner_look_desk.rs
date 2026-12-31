//! The desk's look choices (round 48, ADR 0184): **Track colour** («Color de pista»), how
//! strongly the mixer's bodies, the arrangement's headers and the rack's keys wear their
//! track's colour. This machine's, in `settings.json` (`look.desk`), never the project's.
//! The painters read it from [`crate::kit::desk_tokens::track_colour`].

use super::owner_look::LookSettings;
use super::owner_look_more::StripHead;
use crate::kit::desk_tokens::{self, TrackColour};
use crate::kit::knob_slate::KnobChoice;
use serde::{Deserialize, Serialize};

/// The round whose defaults a settings file was last brought to.
const ROUND: u32 = 48;

/// What the mixer does with the strips nothing uses yet, after the last one in use.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum EmptyStrips {
    /// Shown, quiet: a body and its number (the owner's board 4).
    #[default]
    Show,
    /// Folded into one column that says how many; a click unfolds them.
    Fold,
}

impl EmptyStrips {
    pub const ALL: [EmptyStrips; 2] = [EmptyStrips::Show, EmptyStrips::Fold];
}

/// The desk's choices.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct DeskLook {
    /// The round whose defaults this file knows ([`settle`]); 0 in a file from before 48.
    pub since: u32,
    pub track_colour: TrackColour,
    pub empty_strips: EmptyStrips,
    /// r51:desk — the empty strips of a desk docked under the arrangement: folded into «+N»
    /// until the user chooses (board «Calma que se lee», 1b: 38 empty strips filled half
    /// the screen). `None`: never chosen; a choice in Settings sets both.
    pub empty_docked: Option<EmptyStrips>,
}

thread_local! {
    /// r51:desk — whether the desk was last drawn docked under the arrangement.
    static DOCKED: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// r51:desk — the mixer says each frame whether it is docked: Settings shows the choice the
/// desk on screen follows.
pub fn seen_docked(docked: bool) {
    DOCKED.with(|d| d.set(docked));
}

impl DeskLook {
    /// What the desk does with its empty strips, `docked` under the arrangement or not.
    pub fn empties(&self, docked: bool) -> EmptyStrips {
        if docked {
            self.empty_docked.unwrap_or(EmptyStrips::Fold)
        } else {
            self.empty_strips
        }
    }
}

impl Default for DeskLook {
    fn default() -> Self {
        DeskLook {
            since: ROUND,
            track_colour: TrackColour::default(),
            empty_strips: EmptyStrips::default(),
            empty_docked: None,
        }
    }
}

impl DeskLook {
    /// What a settings file from before round 48 holds: nothing of the desk's.
    pub fn before() -> DeskLook {
        DeskLook {
            since: 0,
            ..DeskLook::default()
        }
    }
}

/// Bring a settings file from before round 48 to its defaults: a kind of theme whose knobs
/// were the default of rounds 45–47 wears Calma, today's; a finish the user changed stays.
/// (The old file writes the default by value, so one picked again by hand reads the same.)
pub fn settle(look: &mut LookSettings) {
    crate::views::channel_rack::look::settle(look); // r51:desk
    if look.desk.since >= ROUND {
        return;
    }
    if look.knobs_dark == KnobChoice::DARK_BEFORE_48 {
        look.knobs_dark = KnobChoice::DARK_DEFAULT;
    }
    if look.knobs_light == KnobChoice::LIGHT_BEFORE_48 {
        look.knobs_light = KnobChoice::LIGHT_DEFAULT;
    }
    // The heads' default of rounds 45–47, written by value: today's.
    if look.more.strip_head == StripHead::Equal {
        look.more.strip_head = StripHead::Bright;
    }
    look.desk.since = ROUND;
}

/// Settings ▸ Appearance's rows of the desk: *Track colour* and *Empty strips*, each choice
/// a live preview.
pub fn settings_rows(look: &LookSettings, next: &mut LookSettings, ui: &mut egui::Ui) {
    use super::appearance_preview::{tiles, Choice, Painting, PIC};
    use super::appearance_shows as sh;
    use crate::kit::Style;
    let d = look.desk;
    let at = |v: &[Painting], keys: &[&'static str], now: usize, ui: &mut egui::Ui, key, what| {
        let choices: Vec<Choice<'_>> = keys
            .iter()
            .zip(v)
            .map(|(k, p)| Choice {
                key: k,
                paint: p.as_ref(),
            })
            .collect();
        tiles(ui, key, what, now, &choices, PIC)
    };
    let tints: Vec<Painting> = TrackColour::ALL
        .iter()
        .map(|c| {
            let c = *c;
            Box::new(move |p: &egui::Painter, r: egui::Rect, s: &Style| {
                sh::track_colour(p, r, s, c)
            }) as Painting
        })
        .collect();
    let now = TrackColour::ALL
        .iter()
        .position(|c| *c == d.track_colour)
        .unwrap_or(0);
    let keys = ["desk.track.band", "desk.track.soft", "desk.track.strong"];
    if let Some(i) = at(&tints, &keys, now, ui, "desk.track", "desk.track.what") {
        next.desk.track_colour = TrackColour::ALL[i];
    }
    let empties: Vec<Painting> = EmptyStrips::ALL
        .iter()
        .map(|c| {
            let c = *c;
            Box::new(move |p: &egui::Painter, r: egui::Rect, s: &Style| {
                sh::empty_strips(p, r, s, c)
            }) as Painting
        })
        .collect();
    // r51:desk — the choice the desk on screen follows: docked and never chosen, folded.
    let shown = d.empties(DOCKED.with(|x| x.get()));
    let now = EmptyStrips::ALL
        .iter()
        .position(|c| *c == shown)
        .unwrap_or(0);
    let keys = ["desk.empty.show", "desk.empty.fold"];
    if let Some(i) = at(&empties, &keys, now, ui, "desk.empty", "desk.empty.what") {
        next.desk.empty_strips = EmptyStrips::ALL[i];
        next.desk.empty_docked = Some(EmptyStrips::ALL[i]);
    }
}

/// Hand the painters the choices (from `owner_look::publish`).
pub fn publish(d: DeskLook) {
    desk_tokens::set_track_colour(d.track_colour);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::knob_slate::{KnobFinish, LightLine};
    use crate::settings::Settings;

    fn load(json: &str) -> LookSettings {
        serde_json::from_str::<Settings>(json)
            .expect("the file loads")
            .migrated()
            .look
    }

    /// A settings file of beta.22 that never touched the knobs opens on Calma and a 10 %
    /// track colour; one that chose its finish keeps it; and once settled, choosing the old
    /// default again stays chosen.
    #[test]
    fn a_file_from_before_round_48_takes_the_new_defaults_and_keeps_a_choice() {
        let old = r#"{"look": {"mute_on": "Grey",
            "strip_head": "Equal",
            "knobs_light": {"finish": "Crisp", "line": "Fine1"},
            "knobs_dark": {"finish": "Glow", "line": "None"}}}"#;
        let l = load(old);
        assert_eq!(l.knobs_dark, KnobChoice::CALM);
        assert_eq!(l.knobs_light, KnobChoice::CALM);
        assert_eq!(l.more.strip_head, StripHead::Bright);
        assert_eq!(l.desk, DeskLook::default());
        assert_eq!(l.desk.track_colour, TrackColour::Soft);
        assert_eq!(l.mute_on, super::super::owner_look::MuteOn::Grey, "kept");

        let chosen = load(
            r#"{"look": {"strip_head": "Classic",
                "knobs_light": {"finish": "Glow", "line": "Fine2"},
                "knobs_dark": {"finish": "Crisp", "line": "None"}}}"#,
        );
        assert_eq!(chosen.knobs_light.finish, KnobFinish::Glow);
        assert_eq!(chosen.knobs_light.line, LightLine::Fine2);
        assert_eq!(chosen.knobs_dark.finish, KnobFinish::Crisp);
        assert_eq!(chosen.more.strip_head, StripHead::Classic, "chosen, kept");

        let mut again = l.clone();
        again.knobs_dark = KnobChoice::DARK_BEFORE_48;
        again.desk.track_colour = TrackColour::Strong;
        let s = Settings {
            look: again.clone(),
            ..Settings::default()
        };
        let text = serde_json::to_string(&s).expect("written");
        assert_eq!(
            load(&text),
            again,
            "a choice of today's survives a round trip"
        );
        // No look at all, or no file: today's defaults.
        assert_eq!(load("{}"), LookSettings::default());
        assert_eq!(LookSettings::default().knobs_dark, KnobChoice::CALM);
    }
}
