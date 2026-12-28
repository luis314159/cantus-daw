//! The owner's answers on the look (round 40, `look`; the owner, 2026-11-12, round 39's
//! decisions 1, 2, 4 and 12): six choices of this machine, each with the owner's answer as
//! its default, in Settings ▸ Appearance under *Layout and controls* — never in the project.
//!
//! - **Maximise keeps** the inspector beside the maximised area (the default, des-arrange's
//!   `max-*` sheet) or gives the area the whole workspace (round 39's).
//! - **The top bar** may carry the automation arm with its modes and the typing keyboard's
//!   key again (round 31's); the default is round 39's bar without them.
//! - **The mixer's right dock** pinned at the window's edge (the default, des-mixer's sheet),
//!   the room before it filled with the next empty strips, or just after the last strip.
//! - **The inspector's values** as value bars (the default, des-controls' dense rows) or as
//!   round 39's slim 3-pt bars.
//! - **Mute on** in colour (the default: the M key of a muted strip lit in the theme's
//!   accent, as Logic and Studio One light theirs) or grey (round 39's).
//! - **Clip colour** in a dark theme (round 43, `polish`; the owner, 2026-11-28): the
//!   theme's own (the default — Slate Lapis Night's clips are in colour at *Medium*, every
//!   other theme's as that theme draws them), or soft, medium or vivid in every dark theme.

use super::workspace_settings::LABEL_W;
use super::workspace_widgets as w;
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::knob_slate::KnobChoice; // r45:looks — the rows are one of combinations
use crate::kit::text::Src;
use egui::Ui;
use serde::{Deserialize, Serialize};

/// What a maximised area leaves beside it.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MaximiseKeeps {
    /// The inspector stays beside the area at its width (the owner's answer).
    #[default]
    Inspector,
    /// The area takes the whole workspace (round 39).
    Nothing,
}

/// Where the mixer's right dock (the returns) sits.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum DockPlace {
    /// At the window's edge, the room before it filled with the next empty strips.
    #[default]
    Edge,
    /// Just after the last strip (round 37–39).
    AfterStrips,
}

/// How the inspector draws a value row.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ValueStyle {
    /// A value bar: a well filled to the value, the name at its left, the number at its
    /// right (des-controls' dense rows).
    #[default]
    Bars,
    /// The label, a slim 3-pt bar with its handle, the number (round 39).
    Slim,
}

/// How the M key of a muted strip is lit.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum MuteOn {
    /// In the theme's accent, its ink on it.
    #[default]
    Colour,
    /// In the second ink (round 39: muting takes sound away, so it greys out).
    Grey,
}

/// How the top bar's tempo and position are lettered in their glasses (round 44, the
/// owner: "los 3, configurable, máxima calidad y detalle para verse profesional").
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClockFace {
    /// The theme's readout (Slate Lapis's gold), thin and tall.
    #[default]
    Gold,
    /// Thin, tall digits in the light ink, as FL's LCD.
    Fine,
    /// Seven-segment digits, their unlit segments ghosts, a faint glow in a dark theme.
    Segments,
}

impl ClockFace {
    pub const ALL: [ClockFace; 3] = [ClockFace::Gold, ClockFace::Fine, ClockFace::Segments];
}

/// Where a unit's display puts its tags (round 44, the owner's answer: "configurable,
/// the proposed one by default").
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum TagPlace {
    /// Off the data: a level in its scale's gutter, a frequency on the axis row, a curve's
    /// name in the display's legend.
    #[default]
    Clear,
    /// On the curves they name, as before round 44.
    OnCurves,
    /// r45:polish — beside the graph (ADR 0175 §3; the owner's answer to the FL study, item
    /// 4): a display with a trace gives its figures a lane above it and its levels a margin
    /// at its right, nothing on the trace. A display not yet drawn this way shows `Clear`.
    Beside,
}

/// How strongly a clip's body wears its track's colour in a dark theme (round 43).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClipColour {
    /// As the theme draws its clips: Slate Lapis Night in colour at [`ClipColour::Medium`]'s
    /// strength, a veiled theme veiled.
    #[default]
    Theme,
    /// 30 % of the lane in a body.
    Soft,
    /// 17.5 % (the owner's choice of four, 2026-11-28).
    Medium,
    /// 5 %.
    Vivid,
}

impl ClipColour {
    pub const ALL: [ClipColour; 4] = [
        ClipColour::Theme,
        ClipColour::Soft,
        ClipColour::Medium,
        ClipColour::Vivid,
    ];

    /// The share of its lane a dark clip's body mixes in, where the user chose a strength.
    pub fn lane_share(self) -> Option<f32> {
        match self {
            ClipColour::Theme => None,
            ClipColour::Soft => Some(0.30),
            ClipColour::Medium => Some(0.175),
            ClipColour::Vivid => Some(0.05),
        }
    }
}

/// The six choices, kept in `settings.json` (`look`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct LookSettings {
    /// Round 45's choices (`owner_look_more`, ADR 0177), beside these in the one object.
    #[serde(flatten)] // r45:looks
    pub more: super::owner_look_more::MoreLooks, // r45:looks
    pub maximise: MaximiseKeeps,
    /// The automation arm and its modes on the top bar, after the loop key.
    pub topbar_automation: bool,
    /// The typing keyboard's key on the top bar, first in the inputs.
    pub topbar_typing: bool,
    pub mixer_dock: DockPlace,
    pub inspector_values: ValueStyle,
    pub mute_on: MuteOn,
    /// How strongly clips wear their track's colour in a dark theme.
    pub clips: ClipColour,
    /// Where the units' displays put their tags (round 44).
    pub display_tags: TagPlace,
    /// How the top bar's tempo and position are lettered (round 44).
    pub clock_face: ClockFace,
    /// r45:polish — the mixer's sphere on the light themes and on the dark ones: its finish
    /// and the line round its light (ADR 0175 §4; the owner's default since 2026-12-10:
    /// Calma on both, ADR 0184).
    pub knobs_light: KnobChoice,
    pub knobs_dark: KnobChoice,
    /// The desk's choices (round 48, ADR 0184): *Track colour*. // r48:desk
    #[serde(default = "super::owner_look_desk::DeskLook::before")]
    pub desk: super::owner_look_desk::DeskLook, // r48:desk
    /// The arrangement's choices (round 48, ADR 0186). // r48:arrange
    pub arrange: super::arrangement::look::ArrangeLook, // r48:arrange
    /// The channel rack's rows and its steps' colour (round 48, ADR 0187). // r48:rack
    pub rack: super::channel_rack::look::RackLook, // r48:rack
    /// The inspector's channel: the card and tiles (round 51, the default) or round 39's
    /// rows. // r51:w-editors
    pub inspector_layout: super::inspector::card::Layout, // r51:w-editors
}

impl Default for LookSettings {
    fn default() -> Self {
        LookSettings {
            more: Default::default(), // r45:looks
            maximise: MaximiseKeeps::default(),
            topbar_automation: false,
            topbar_typing: false,
            mixer_dock: DockPlace::default(),
            inspector_values: ValueStyle::default(),
            mute_on: MuteOn::default(),
            clips: ClipColour::default(),
            display_tags: TagPlace::default(),
            clock_face: ClockFace::default(),
            knobs_light: KnobChoice::LIGHT_DEFAULT,
            knobs_dark: KnobChoice::DARK_DEFAULT,
            desk: Default::default(),             // r48:desk
            arrange: Default::default(),          // r48:arrange
            rack: Default::default(),             // r48:rack
            inspector_layout: Default::default(), // r51:w-editors
        }
    }
}

impl LookSettings {
    /// The knobs' choice for a dark or a light theme.
    pub fn knobs(&self, dark: bool) -> KnobChoice {
        if dark {
            self.knobs_dark
        } else {
            self.knobs_light
        }
    }

    /// Set the knobs' choice for a dark or a light theme.
    pub fn set_knobs(&mut self, dark: bool, c: KnobChoice) {
        if dark {
            self.knobs_dark = c;
        } else {
            self.knobs_light = c;
        }
    }
}

/// One row: a label and its choices — each a live preview of what it draws, what the row
/// changes under them (round 45, `looks`, ADR 0177 §7; a row with nothing small to show,
/// a segmented choice); returns the new index when it changed. // r45:looks
fn choice(ui: &mut Ui, label: &'static str, now: usize, keys: &[&'static str]) -> Option<usize> {
    super::appearance_preview::routed(ui, label, now, keys)
}

/// Settings ▸ Appearance's *Layout and controls* section: its band, a note of what it holds
/// (as the neighbours' have), and the five choices.
pub fn settings_section(app: &mut CantusApp, ui: &mut Ui) {
    w::band(ui, Src::Key("owner_look.band"));
    ui.horizontal(|ui| {
        w::row_label(ui, "", LABEL_W, 18.0);
        ui.vertical(|ui| super::workspace_settings::note(ui, &t("owner_look.note"), false));
    });
    let look = app.settings.look.clone();
    let mut next = look.clone();
    if let Some(i) = choice(
        ui,
        "owner_look.maximise",
        usize::from(look.maximise == MaximiseKeeps::Nothing),
        &[
            "owner_look.maximise.inspector",
            "owner_look.maximise.nothing",
        ],
    ) {
        next.maximise = if i == 0 {
            MaximiseKeeps::Inspector
        } else {
            MaximiseKeeps::Nothing
        };
    }
    let bar = usize::from(look.topbar_automation) + 2 * usize::from(look.topbar_typing);
    if let Some(i) = choice(
        ui,
        "owner_look.topbar",
        bar,
        &[
            "owner_look.topbar.plain",
            "owner_look.topbar.automation",
            "owner_look.topbar.typing",
            "owner_look.topbar.both",
        ],
    ) {
        next.topbar_automation = i & 1 == 1;
        next.topbar_typing = i & 2 == 2;
    }
    // What the two extras are, under their choice (review 2 of round 40, R2-B5: in Spanish
    // the segments' short words alone lost it — the arm, not automation; the computer's
    // keyboard, not a MIDI one).
    ui.horizontal(|ui| {
        w::row_label(ui, "", LABEL_W, 18.0);
        ui.vertical(|ui| super::workspace_settings::note(ui, &t("owner_look.topbar.note"), false));
    });
    if let Some(i) = choice(
        ui,
        "owner_look.dock",
        usize::from(look.mixer_dock == DockPlace::AfterStrips),
        &["owner_look.dock.edge", "owner_look.dock.after"],
    ) {
        next.mixer_dock = if i == 0 {
            DockPlace::Edge
        } else {
            DockPlace::AfterStrips
        };
    }
    if let Some(i) = choice(
        ui,
        "owner_look.values",
        usize::from(look.inspector_values == ValueStyle::Slim),
        &["owner_look.values.bars", "owner_look.values.slim"],
    ) {
        next.inspector_values = if i == 0 {
            ValueStyle::Bars
        } else {
            ValueStyle::Slim
        };
    }
    if let Some(i) = choice(
        ui,
        "owner_look.mute",
        usize::from(look.mute_on == MuteOn::Grey),
        &["owner_look.mute.colour", "owner_look.mute.grey"],
    ) {
        next.mute_on = if i == 0 { MuteOn::Colour } else { MuteOn::Grey };
    }
    let now = ClipColour::ALL
        .iter()
        .position(|c| *c == look.clips)
        .unwrap_or(0);
    if let Some(i) = choice(
        ui,
        "owner_look.clips",
        now,
        &[
            "owner_look.clips.theme",
            "owner_look.clips.soft",
            "owner_look.clips.medium",
            "owner_look.clips.vivid",
        ],
    ) {
        next.clips = ClipColour::ALL[i];
    }
    let tags = [TagPlace::Clear, TagPlace::OnCurves, TagPlace::Beside]; // r45:polish
    if let Some(i) = choice(
        ui,
        "owner_look.tags",
        tags.iter()
            .position(|x| *x == look.display_tags)
            .unwrap_or(0),
        &[
            "owner_look.tags.clear",
            "owner_look.tags.on",
            "owner_look.tags.beside",
        ],
    ) {
        next.display_tags = tags[i];
    }
    // r45:polish — the mixer's knobs (BACKLOG §6l.G item 45): the finish and the line of
    // the theme in use; a light theme and a dark one keep their own.
    let dark = crate::kit::tokens::current().dark;
    // r45:looks — the two settings together: the six combinations as previews, the theme
    // kind's default marked, what they change under them (the owner: "importante mostrar
    // preview al user").
    if let Some(kc) = super::appearance_preview::knob_combos(ui, dark, look.knobs(dark)) {
        next.set_knobs(dark, kc); // r45:looks
    }
    super::owner_look_desk::settings_rows(&look, &mut next, ui); // r48:desk
    super::channel_rack::look::settings_rows(&look, &mut next, ui); // r48:rack
    if let Some(i) = choice(
        ui,
        "owner_look.clock",
        ClockFace::ALL
            .iter()
            .position(|f| *f == look.clock_face)
            .unwrap_or(0),
        &[
            "owner_look.clock.gold",
            "owner_look.clock.fine",
            "owner_look.clock.segments",
        ],
    ) {
        next.clock_face = ClockFace::ALL[i];
    }
    super::owner_look_more::settings_rows(app, &look, &mut next, ui); // r45:looks
    if next != look {
        set(app, next);
    }
}

/// Take `next` as the look's choices: stored, and applied where one changes a shape now
/// (a maximised area keeps or gives back the inspector at once).
///
/// The others are read where they are drawn, every frame.
pub fn set(app: &mut CantusApp, next: LookSettings) {
    let was = std::mem::replace(&mut app.settings.look, next);
    publish(&app.settings.look);
    if was.arrange.row != app.settings.look.arrange.row {
        super::arrangement::look::apply_row(app); // r48:arrange
    }
    let keeps = app.settings.look.maximise;
    app.workspace.set_maximise_keeps(keeps);
    if was.maximise != keeps {
        if let Some(pane) = app.workspace.maximised() {
            app.workspace.restore_maximised();
            app.workspace.toggle_maximise(pane);
        }
    }
    app.store_settings();
}

/// Hand the workspace the settings it keeps a copy of (at start, after the settings load),
/// and the painters theirs.
pub fn apply(app: &mut CantusApp) {
    let keeps = app.settings.look.maximise;
    app.workspace.set_maximise_keeps(keeps);
    super::arrangement::look::apply_row(app); // r48:arrange
    publish(&app.settings.look);
}

thread_local! {
    /// The choices painters read where no app is at hand (a strip's M key, an inspector
    /// row): the UI thread's copy, set by [`apply`] and [`set`].
    static LIVE: std::cell::Cell<(MuteOn, ValueStyle, bool)> =
        const { std::cell::Cell::new((MuteOn::Colour, ValueStyle::Bars, false)) };
    /// The clip colour the arrangement's painters read (round 43).
    static CLIPS: std::cell::Cell<ClipColour> = const { std::cell::Cell::new(ClipColour::Theme) };
    /// Where the units' displays put their tags (round 44).
    static TAGS: std::cell::Cell<TagPlace> = const { std::cell::Cell::new(TagPlace::Clear) };
    /// How the top bar's numbers are lettered (round 44).
    static CLOCK: std::cell::Cell<ClockFace> = const { std::cell::Cell::new(ClockFace::Gold) };
}

fn publish(look: &LookSettings) {
    super::owner_look_more::publish(look.more); // r45:looks
    super::owner_look_desk::publish(look.desk); // r48:desk
    super::arrangement::look::publish(look.arrange); // r48:arrange
    LIVE.with(|l| l.set((look.mute_on, look.inspector_values, look.topbar_typing)));
    CLIPS.with(|c| c.set(look.clips));
    TAGS.with(|c| c.set(look.display_tags));
    CLOCK.with(|c| c.set(look.clock_face));
    crate::kit::knob_slate::set_choices(look.knobs_light, look.knobs_dark); // r45:polish
}

/// How the top bar's tempo and position are lettered now.
pub fn clock_face() -> ClockFace {
    CLOCK.with(|c| c.get())
}

/// Run `f` with the top bar's numbers lettered as `face` on this thread (the pictures).
pub fn with_clock_face<R>(face: ClockFace, f: impl FnOnce() -> R) -> R {
    let was = CLOCK.with(|l| l.replace(face));
    let out = f();
    CLOCK.with(|l| l.set(was));
    out
}

/// Where the units' displays put their tags now.
pub fn tag_place() -> TagPlace {
    TAGS.with(|c| c.get())
}

/// Whether the displays put their tags on their curves (the old way, by choice).
pub fn tags_on_curves() -> bool {
    tag_place() == TagPlace::OnCurves
}

/// Run `f` with the tags placed as `t` on this thread, then put back what was there: for
/// the painters' tests and the pictures.
pub fn with_tag_place<R>(t: TagPlace, f: impl FnOnce() -> R) -> R {
    let was = TAGS.with(|l| l.replace(t));
    let out = f();
    TAGS.with(|l| l.set(was));
    out
}

/// How strongly clips wear their track's colour now (the user's choice, or the theme's).
pub fn clip_colour() -> ClipColour {
    CLIPS.with(|c| c.get())
}

/// Run `f` with the clip colour `c` on this thread, then put back what was there: for the
/// painters' tests and the pictures, where no app holds the settings.
pub fn with_clip_colour<R>(c: ClipColour, f: impl FnOnce() -> R) -> R {
    let was = CLIPS.with(|l| l.replace(c));
    let out = f();
    CLIPS.with(|l| l.set(was));
    out
}

/// The fill of a lit M key: the theme's accent in colour, else `grey` (each view's own
/// grey, as round 39 painted it).
pub fn mute_fill(grey: egui::Color32, accent: egui::Color32) -> egui::Color32 {
    match LIVE.with(|l| l.get().0) {
        MuteOn::Colour => accent,
        MuteOn::Grey => grey,
    }
}

/// How the inspector draws its value rows now.
pub fn value_style() -> ValueStyle {
    LIVE.with(|l| l.get().1)
}

/// Whether the top bar carries the typing keyboard's key (its panel's inputs section too).
pub fn typing_key_shown() -> bool {
    LIVE.with(|l| l.get().2)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::color::contrast;
    use crate::kit::knob_slate::{KnobFinish, LightLine}; // r45:looks

    #[test]
    fn the_defaults_are_the_owners_answers() {
        let d = LookSettings::default();
        assert_eq!(d.maximise, MaximiseKeeps::Inspector);
        assert!(!d.topbar_automation && !d.topbar_typing);
        assert_eq!(d.mixer_dock, DockPlace::Edge);
        assert_eq!(d.inspector_values, ValueStyle::Bars);
        assert_eq!(d.mute_on, MuteOn::Colour);
        assert_eq!(d.clips, ClipColour::Theme);
        assert_eq!(d.display_tags, TagPlace::Clear);
        assert_eq!(d.clock_face, ClockFace::Gold);
        // r45:polish — the owner's knobs (2026-12-05).
        assert_eq!(d.knobs(false), KnobChoice::LIGHT_DEFAULT);
        assert_eq!(d.knobs(true), KnobChoice::DARK_DEFAULT);
        assert_eq!(d.knobs_light.finish, KnobFinish::Calm); // r48:desk — the owner, 2026-12-10
        assert_eq!(d.knobs_dark.finish, KnobFinish::Calm);
        assert_eq!(d.knobs_dark.line, LightLine::None);
        assert_eq!(ClipColour::Medium.lane_share(), Some(0.175));
        // A settings file from before round 40 has none of them: the defaults.
        let s: crate::settings::Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(s.look, d);
        let back: LookSettings = serde_json::from_str(
            &serde_json::to_string(&LookSettings {
                more: Default::default(), // r45:looks
                maximise: MaximiseKeeps::Nothing,
                topbar_automation: true,
                topbar_typing: true,
                mixer_dock: DockPlace::AfterStrips,
                inspector_values: ValueStyle::Slim,
                mute_on: MuteOn::Grey,
                clips: ClipColour::Vivid,
                display_tags: TagPlace::OnCurves,
                clock_face: ClockFace::Segments,
                knobs_light: KnobChoice {
                    finish: KnobFinish::Glow,
                    line: LightLine::Fine2,
                },
                knobs_dark: KnobChoice {
                    finish: KnobFinish::Glow,
                    line: LightLine::Fine1,
                },
                desk: Default::default(),    // r48:desk
                arrange: Default::default(), // r48:arrange
                rack: Default::default(),    // r48:rack
                inspector_layout: crate::views::inspector::card::Layout::Rows, // r51:w-editors
            })
            .unwrap(),
        )
        .unwrap();
        assert_eq!(back.mute_on, MuteOn::Grey);
        assert_eq!(
            back.inspector_layout,
            crate::views::inspector::card::Layout::Rows,
            "r51:w-editors"
        );
        assert_eq!(back.clips, ClipColour::Vivid);
        assert_eq!(back.display_tags, TagPlace::OnCurves);
        assert_eq!(back.clock_face, ClockFace::Segments);
        assert_eq!(back.knobs_light.line, LightLine::Fine2);
        assert_eq!(back.knobs_dark.finish, KnobFinish::Glow);
        assert_eq!(back.knobs_dark.line, LightLine::Fine1);
        assert_eq!(back.mixer_dock, DockPlace::AfterStrips);
    }

    #[test]
    fn a_lit_m_reads_in_every_theme() {
        // The M's letter on the accent, as the desk (its lit-key ink) and the track
        // header (its base) paint it: text, 4.5:1 — and the lit key against the strip's
        // well, 3:1, in all twenty-four themes (ADR 0111).
        for (id, make) in crate::kit::appearance::PRESETS {
            let t = make().kit_tokens();
            let accent = t.highlight;
            let on_ink = if t.dark { t.ink } else { t.light };
            assert!(contrast(on_ink, accent) >= 4.5, "{id}: the desk's M");
            assert!(contrast(t.row_black, accent) >= 4.5, "{id}: the header's M");
            assert!(
                contrast(accent, t.well) >= 3.0,
                "{id}: the lit key on its well"
            );
        }
    }
}
