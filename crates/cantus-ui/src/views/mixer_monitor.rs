//! **Monitor on the strip** (round 50, the approved board `docs/round50/design/monitor-A`):
//! headphones beside M and S, only on a strip fed by a track with an audio input. Grey: you
//! never hear yourself through Cantus; green with an A: while the track is armed; filled
//! green: always. A click goes No → Auto → Yes; a right click opens the three by name.
//!
//! The mode is the track's own ([`cantus_core::TrackInput::monitor`], the inspector's
//! *Monitor* row). A strip fed by several such tracks sets them all in one undo step, and
//! shows when they differ: half of the headphones lit.

use super::look::{self, W};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::color::ensure_contrast;
use crate::kit::glyph_mixer::{Ink, MGlyph};
use crate::kit::Brush;
use crate::record_session::{monitor_key, next_monitor};
use cantus_core::{Command, MonitorMode, Project, StripId, Track};
use egui::{Align2, Color32, Pos2};

pub(super) const MODES: [MonitorMode; 3] = [MonitorMode::Off, MonitorMode::Auto, MonitorMode::On];

/// What a strip's headphones say of the tracks that feed it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Heard {
    /// All of its tracks with an input.
    All(MonitorMode),
    /// They differ.
    Mixed,
}

impl Heard {
    /// What a click sets: the next mode; from tracks that differ, *Auto* for them all — the
    /// mode a new track has, and the one that never surprises with feedback.
    pub fn next(self) -> MonitorMode {
        match self {
            Heard::All(m) => next_monitor(m),
            Heard::Mixed => MonitorMode::Auto,
        }
    }
}

/// The tracks with an audio input that feed strip `id`.
fn tracks(p: &Project, id: StripId) -> impl Iterator<Item = (&Track, MonitorMode)> {
    p.tracks_on_strip(id)
        .filter_map(|t| t.input.as_ref().map(|i| (t, i.monitor)))
}

/// What strip `id` shows; `None` without a track that has an input: no headphones.
pub fn of(p: &Project, id: StripId) -> Option<Heard> {
    let mut all = tracks(p, id).map(|(_, m)| m);
    let first = all.next()?;
    Some(if all.all(|m| m == first) {
        Heard::All(first)
    } else {
        Heard::Mixed
    })
}

/// Set every track with an input that feeds strip `id` to `mode`: one undo step.
pub fn set(app: &mut CantusApp, id: StripId, mode: MonitorMode) {
    let commands: Vec<Command> = tracks(app.project(), id)
        .filter(|(_, m)| *m != mode)
        .filter_map(|(t, _)| {
            let mut input = t.input.clone()?;
            input.monitor = mode;
            Some(Command::SetTrackInput {
                id: t.id,
                input: Some(input),
            })
        })
        .collect();
    if !commands.is_empty() {
        app.exec(Command::Batch {
            label_key: "cmd.set_strip_monitor".into(),
            commands,
        });
        app.end_gesture();
    }
}

/// The key's words: the mode, or each track's when they differ, and what the mouse does.
pub(super) fn tip(p: &Project, id: StripId) -> String {
    match of(p, id) {
        Some(Heard::All(m)) => tf("strip_monitor.tip", &[("mode", &t(monitor_key(m)))]),
        Some(Heard::Mixed) => {
            let each: Vec<String> = tracks(p, id)
                .map(|(x, m)| format!("{}: {}", x.name, t(monitor_key(m))))
                .collect();
            tf("strip_monitor.tip_mixed", &[("each", &each.join(" · "))])
        }
        None => String::new(),
    }
}

/// The menu's heading.
pub(super) fn heading(p: &Project, id: StripId) -> String {
    let name = crate::routing_actions::strip_name(p, id);
    let key = match of(p, id) {
        Some(Heard::Mixed) => "strip_monitor.of_mixed",
        _ => "strip_monitor.of",
    };
    tf(key, &[("name", &name)])
}

/// What a mode means, in a few words (the menu's second column).
pub(super) fn means(m: MonitorMode) -> &'static str {
    match m {
        MonitorMode::Off => "strip_monitor.means.off",
        MonitorMode::Auto => "strip_monitor.means.auto",
        MonitorMode::On => "strip_monitor.means.on",
    }
}

/// How large the headphones are drawn, in points, and where their A stands from their
/// centre. A Compact strip has no room for the A: there, green without a key is *Auto*.
fn sizes(mode: super::WidthMode) -> (f32, Option<egui::Vec2>) {
    match mode {
        super::WidthMode::Compact => (12.0, None),
        super::WidthMode::Wide => (12.0, Some(egui::vec2(5.5, 7.5))),
        super::WidthMode::Xl => (14.0, Some(egui::vec2(7.0, 8.5))),
    }
}

/// The headphones at `c`, in `ink` (what a key of the row wears now); `lit` is the green
/// they wear while the input is heard in *Auto*, `ground` what is behind them.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    b: &mut Brush,
    s: &crate::kit::Style,
    mode: super::WidthMode,
    c: Pos2,
    heard: Heard,
    ink: Color32,
    lit: Color32,
    ground: Color32,
) {
    let (size, a) = sizes(mode);
    let green = ensure_contrast(lit, ground, 3.0);
    let (g, inks) = match heard {
        Heard::Mixed => (MGlyph::MonitorMixed, Ink::Pair(green, ink)),
        Heard::All(MonitorMode::Auto) => (MGlyph::Monitor, Ink::Solid(green)),
        Heard::All(_) => (MGlyph::Monitor, Ink::Solid(ink)),
    };
    let auto = heard == Heard::All(MonitorMode::Auto);
    let c = match a {
        // Its A beside it: both stand centred in the key.
        Some(_) if auto => c - egui::vec2(1.5, 0.0),
        _ => c,
    };
    look::glyph(b, s, c, size, g, inks, ground);
    if let Some(d) = a.filter(|_| auto) {
        look::say(
            b,
            s,
            "A",
            c.x + d.x,
            c.y + d.y,
            Align2::LEFT_BOTTOM,
            8.0,
            8.0,
            W::SemiBold,
            ensure_contrast(lit, ground, 4.5),
        );
    }
}
