//! **A theme's colours for tracks** (round 51, ADR 0201). A theme may bring eight colours
//! of its own ([`crate::theme::Theme::track_colours`]); while it shows, new tracks take
//! them in turn instead of `cantus_core::Color::PALETTE` (the command bus knows them:
//! [`CantusApp::apply_track_colours`]). Nothing a project holds changes with the theme.
//!
//! *Recolour the tracks with the theme* is the user's own decision: it maps **by colour,
//! never by a track's place**, because people colour in groups (the drums together, the
//! choir together) and by place eight drum tracks would become eight colours. A colour has
//! a slot of the eight ([`slot_of`]): the one it holds in the program's palette or in a
//! shipped theme's, else its hue's; a grey has none and stays. So two equal colours stay
//! equal, and going from theme to theme and back gives the first colours again.
//!
//! It is one [`Command::Batch`] of the colour commands there were (a track's, a strip's, a
//! clip's), so one undo step with an exact inverse (ADR 0004), and no command is new.

use crate::app::CantusApp;
use crate::kit::oklab::oklch;
use cantus_core::{Color, Command, Project, TrackColours};
use std::collections::HashMap;
use std::sync::OnceLock;

/// The name of the step in the history.
pub const STEP: &str = "cmd.recolour_tracks";

/// Under this OKLCH chroma a colour is a grey: it has no hue to keep.
const GREY: f32 = 0.04;

/// Where each slot's hues begin, in OKLCH degrees, in the order of the hue: from here to
/// the next one's start, and from the last round to the first.
const HUES: [(f32, usize); 8] = [
    (6.0, 4),   // ruby
    (43.0, 0),  // amber
    (83.0, 5),  // topaz
    (115.0, 3), // green
    (170.0, 1), // teal
    (241.0, 6), // blue
    (280.0, 2), // violet
    (332.0, 7), // pink
];

/// The program's palette and every shipped theme's own.
fn shipped() -> &'static [TrackColours] {
    static ALL: OnceLock<Vec<TrackColours>> = OnceLock::new();
    ALL.get_or_init(|| {
        let own = crate::kit::appearance::PRESETS
            .iter()
            .filter_map(|(_, make)| make().track_colours());
        std::iter::once(Color::PALETTE).chain(own).collect()
    })
}

/// The slot of the eight a colour stands for: `None` for a grey.
pub fn slot_of(c: Color) -> Option<usize> {
    let mut known = shipped().iter().flat_map(|p| p.iter().enumerate());
    if let Some((slot, _)) = known.find(|(_, k)| **k == c) {
        return Some(slot);
    }
    let [_, chroma, hue] = oklch(egui::Color32::from_rgb(c.r, c.g, c.b));
    if chroma < GREY {
        return None;
    }
    Some(slot_of_hue(hue.to_degrees().rem_euclid(360.0)))
}

/// The slot of a hue in degrees (0 … 360): each range holds its lower bound.
fn slot_of_hue(degrees: f32) -> usize {
    let last = HUES[HUES.len() - 1].1;
    HUES.iter()
        .rev()
        .find(|(from, _)| degrees >= *from)
        .map_or(last, |(_, slot)| *slot)
}

/// Everything of `project` with a colour of its own — the tracks, their strips, the clips
/// of the timeline and of the session — in the nearest of `colours`, as one step; `None`
/// when nothing would change.
pub fn recolour(project: &Project, colours: &TrackColours) -> Option<Command> {
    let mut to: HashMap<(u8, u8, u8), Color> = HashMap::new();
    let mut moved = |c: Color| {
        let new = *to
            .entry((c.r, c.g, c.b))
            .or_insert_with(|| match slot_of(c) {
                // One of these eight already (a user's own theme's, no shipped one's).
                Some(slot) if !colours.contains(&c) => colours[slot],
                _ => c,
            });
        (new != c).then_some(new)
    };
    let mut commands = Vec::new();
    for t in &project.tracks {
        if let Some(color) = moved(t.color) {
            commands.push(Command::SetTrackColor { id: t.id, color });
        }
        let session = t.slots.iter().filter_map(|s| s.clip.as_ref());
        for c in t.clips.iter().chain(session.map(|s| &s.clip)) {
            if let Some(color) = c.color.and_then(&mut moved) {
                commands.push(Command::SetClipColor {
                    track: t.id,
                    clip: c.id,
                    color: Some(color),
                });
            }
        }
    }
    for s in &project.strips {
        if let Some(color) = s.color.and_then(&mut moved) {
            commands.push(Command::SetStripColor {
                id: s.id,
                color: Some(color),
            });
        }
    }
    (!commands.is_empty()).then(|| Command::Batch {
        label_key: STEP.into(),
        commands,
    })
}

/// The rows of swatches a colour menu offers while tracks take `colours`: the theme's own
/// eight, then the program's palette without what they hold already; a theme without its own
/// is the palette alone.
pub fn swatch_rows(colours: &TrackColours) -> Vec<Vec<Color>> {
    let of_ours = |c: &Color| !colours.contains(c);
    let palette: Vec<Color> = Color::PALETTE.into_iter().filter(of_ours).collect();
    let mut rows = vec![colours.to_vec()];
    if !palette.is_empty() {
        rows.push(palette);
    }
    rows
}

impl CantusApp {
    /// [`swatch_rows`] for the theme showing.
    pub fn colour_swatches(&self) -> Vec<Vec<Color>> {
        swatch_rows(&self.bus.track_colours())
    }

    /// Tell the command bus the colours new tracks take: `theme`'s own, or the program's
    /// palette for a theme without them. Called wherever a theme is put on.
    pub(crate) fn apply_track_colours(&mut self, theme: &crate::theme::Theme) {
        self.bus.set_track_colours(theme.track_colours());
    }

    /// Whether *Recolour the tracks with the theme* would change anything.
    pub fn can_recolour_tracks(&self) -> bool {
        recolour(self.project(), &self.bus.track_colours()).is_some()
    }

    /// *Recolour the tracks with the theme*: the tracks, their strips and the clips with a
    /// colour of their own take the nearest of the shown theme's eight, in one undo step
    /// (a theme without its own gives the program's palette back).
    pub fn recolour_tracks(&mut self) -> bool {
        let Some(step) = recolour(self.project(), &self.bus.track_colours()) else {
            return false;
        };
        self.exec(step)
    }

    /// A project made new here (*New*, a template of the program's): its tracks are new
    /// tracks, so they take the look's colours as the ones added next will. A no-op with a
    /// theme without its own.
    pub(crate) fn new_in_the_look(&self, project: Project) -> Project {
        let colours = self.bus.track_colours();
        if colours == Color::PALETTE {
            return project;
        }
        let mut dressed = project.clone();
        match recolour(&project, &colours).map(|step| step.apply(&mut dressed)) {
            Some(Ok(_)) => dressed,
            _ => project,
        }
    }
}

#[cfg(test)]
#[path = "track_colours_tests.rs"]
mod tests;
