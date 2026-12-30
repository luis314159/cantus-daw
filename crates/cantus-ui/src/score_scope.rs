//! r51:conductor (ADR 0202, public issue #4) — which tracks a score shows: a clip's part, a
//! track's, or several stacked as a conductor's score — the selected tracks, a folder's, the
//! song's.

use crate::app::CantusApp;
use crate::score::Scope;
use cantus_core::arrange::FolderId;
use cantus_core::{Track, TrackId};
use cantus_score::conductor::{section_of, Order, Section};

/// What the Score pane follows, kept with the song.
pub use cantus_core::notation::ScoreSource as Source;

/// What the project being saved says of the Score pane: how it was left. A view, not an edit:
/// it is written with the song, and choosing another leaves nothing to undo or to save.
pub fn as_saved(app: &CantusApp, project: &mut cantus_core::Project) {
    project.score_view = cantus_core::notation::ScoreView {
        source: app.score.source,
        orchestral: app.score.order == Order::Orchestra,
    };
}

/// Another song is in place: its Score pane shows what it was left showing.
pub(crate) fn read_back(app: &mut CantusApp) {
    let v = app.project().score_view;
    app.score.source = v.source;
    app.score.order = if v.orchestral {
        Order::Orchestra
    } else {
        Order::Song
    };
    app.score.folder = None;
    app.score.pane_scroll = 0.0;
    app.score.drag = None;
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

/// The tracks a score writes, those it can (its kits left out).
pub fn shown(app: &CantusApp, scope: Scope) -> Vec<TrackId> {
    tracks(app, scope, false)
}

impl CantusApp {
    /// Show a track's part, the selected tracks, a folder or the song (0 to 3, as the bar has
    /// them). *Folder* is the one last shown, else the selected track's, else the first.
    pub fn score_source(&mut self, i: usize) {
        match i {
            0 => self.score_show(Source::Track),
            1 => self.score_show(Source::Selection),
            2 => {
                let p = self.project();
                let real = |f: &FolderId| p.folder(*f).is_some();
                let of_track = || p.track(self.selected_track?)?.folder;
                let f = self.score.folder.filter(real);
                let f = f.or_else(|| of_track().filter(real));
                if let Some(f) = f.or_else(|| p.folders.first().map(|f| f.id)) {
                    self.score_folder(f);
                }
            }
            _ => self.score_show(Source::Song),
        }
    }

    pub fn score_folder(&mut self, folder: FolderId) {
        self.score.folder = Some(folder);
        self.score_show(Source::Folder(folder));
    }

    fn score_show(&mut self, source: Source) {
        if self.score.source != source {
            self.score.source = source;
            self.score.pane_scroll = 0.0;
        }
    }

    /// Set another part: its track is the one selected (what the score shows stays, a
    /// selection of tracks too).
    pub fn score_part(&mut self, track: TrackId) {
        let several = self.track_selection();
        self.select_track(track);
        if several.len() > 1 && several.contains(&track) {
            self.selected_tracks = several;
        }
    }
}
