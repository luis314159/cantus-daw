//! r51:conductor (ADR 0202, public issue #4) — which tracks a score shows: a clip's part, a
//! track's, or several stacked as a conductor's score — the selected tracks, a folder's, the
//! song's.

use crate::app::CantusApp;
use crate::score::Scope;
use cantus_core::arrange::FolderId;
use cantus_core::{Track, TrackId};
use cantus_score::conductor::{section_of, Section};

/// What the Score pane follows. It names the choice, not the tracks: selecting others, or
/// moving one into the folder, changes the score.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash)]
pub enum Source {
    /// The selected track's part.
    #[default]
    Track,
    /// The tracks selected in the arrangement (one alone: its part).
    Selection,
    Folder(FolderId),
    Song,
}

/// What the Score pane shows now; `None` with nothing to show. A folder that is gone and a
/// selection of one track fall back to the selected track's part.
pub fn pane_scope(app: &CantusApp) -> Option<Scope> {
    match app.score.source {
        Source::Song => return Some(Scope::Song),
        Source::Folder(f) if app.project().folder(f).is_some() => return Some(Scope::Folder(f)),
        Source::Selection if app.track_selection().len() > 1 => return Some(Scope::Tracks),
        _ => {}
    }
    app.selected_track.map(Scope::Track)
}

/// A drum kit: its notes are pads, and a staff would write a kick as a low C.
pub fn is_kit(track: &Track) -> bool {
    section_of(track) == Some(Section::Percussion)
}

/// The tracks a scope writes, in the song's order, one part each. Of several, those with no
/// notes are left out, and so are the kits (until there is a percussion staff) unless `kits`
/// asks for them.
pub fn tracks(app: &CantusApp, scope: Scope, kits: bool) -> Vec<TrackId> {
    let p = app.project();
    let several = |of: &dyn Fn(&Track) -> bool| -> Vec<TrackId> {
        p.tracks
            .iter()
            .filter(|t| of(t))
            .filter(|t| t.clips.iter().any(|c| !c.notes.is_empty()))
            .filter(|t| kits || !is_kit(t))
            .map(|t| t.id)
            .collect()
    };
    match scope {
        Scope::Clip(t, _) | Scope::Track(t) => p.track(t).map(|t| t.id).into_iter().collect(),
        Scope::Tracks => {
            let chosen = app.track_selection();
            several(&|t| chosen.contains(&t.id))
        }
        Scope::Folder(f) => several(&|t| t.folder == Some(f)),
        Scope::Song => several(&|_| true),
    }
}

/// Why a scope of several tracks has nothing to draw, as a string's key: they have no notes,
/// or only kits have.
pub fn nothing(app: &CantusApp, scope: Scope) -> Option<&'static str> {
    if !tracks(app, scope, false).is_empty() {
        None
    } else if tracks(app, scope, true).is_empty() {
        Some("score.empty.notes")
    } else {
        Some("score.empty.kits")
    }
}

/// Each track's section by the instrument it plays, for a name that says none.
pub fn sections(app: &CantusApp, tracks: &[TrackId]) -> Vec<Option<Section>> {
    let p = app.project();
    tracks
        .iter()
        .map(|t| p.track(*t).and_then(section_of))
        .collect()
}
