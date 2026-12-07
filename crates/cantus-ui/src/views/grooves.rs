//! **The Grooves panel** (round 46, ADR 0178): Cantus's own drum groove library and the
//! user's saved grooves, browsed by style (on their shelves), filtered by metre, feel,
//! section, intensity and the song's tempo, searched by words and tags. A click on a row's
//! button **previews** it through the selected drum track's kit at the song's tempo, looping
//! (a click again stops it). A row **dragged** onto the arrangement places it as a clip on
//! the drum track under the drop (on any other row, or under the last, on a new Tympanum
//! track); onto the piano roll or the drum grid, into the clip being edited at the drop; a
//! **double-click** places it at the playhead on the selected track. Each placement is one
//! undo step. A `.mid` dropped on the panel becomes one of the user's grooves.

use crate::app::CantusApp;
use cantus_core::drumgroove::{DrumGroove, Role, SectionKind};
use cantus_core::drumgroove_lib::{Filter, GrooveLib, StyleFamily, STYLES};
use cantus_core::{Ticks, TimeSignature, TrackId};
use egui::{pos2, Pos2, Rect, Ui};

/// The pane's width when it opens, in points.
pub const WIDTH: f32 = 340.0;

/// The metres the metre filter offers.
pub const METERS: [(u8, u8); 6] = [(4, 4), (3, 4), (6, 8), (12, 8), (2, 4), (5, 4)];

/// What a drag would do where the pointer is.
#[derive(Clone, Debug, PartialEq)]
pub enum Landing {
    /// A clip on this drum track at this time.
    Track(TrackId, Ticks, Rect),
    /// A new Tympanum track, the clip at this time.
    NewTrack(Ticks, Rect),
    /// Into the clip being edited, at this content time.
    Clip(TrackId, cantus_core::ClipId, Ticks),
}

/// What the preview plays through (the foot's *Heard on* list).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum Through {
    /// The selected track when it plays drums, else a new Tympanum.
    #[default]
    Selected,
    /// This drum track, whichever is selected.
    Track(TrackId),
    /// A new Tympanum on its studio kit.
    Fresh,
}

/// One row of the list.
#[derive(Clone, Debug, PartialEq)]
pub enum Row {
    Family(StyleFamily),
    /// The user's own grooves' shelf.
    Mine(usize),
    /// A style: its id, how many of its grooves pass the filter, its metre.
    Style(String, usize, TimeSignature),
    /// A section kind under an open style, and how many.
    Kind(SectionKind, usize),
    /// A groove, by id.
    Groove(String),
    /// A file of the user's that does not read (its index in `unreadable`): under *Mine*,
    /// with its reason (review r46 #7).
    Unreadable(usize),
}

/// The panel's state.
#[derive(Default)]
pub struct GrooveBrowser {
    pub text: String,
    pub meter: Option<TimeSignature>,
    pub feel: Option<&'static str>,
    pub kind: Option<SectionKind>,
    /// Inclusive; `None` is every intensity.
    pub intensity: Option<(u8, u8)>,
    /// Only grooves written for the song's tempo.
    pub near_tempo: bool,
    /// Only the user's own.
    pub mine: bool,
    /// The styles opened (by id; `"mine"` the user's shelf).
    pub open: std::collections::BTreeSet<String>,
    pub selected: Option<String>,
    /// The groove being dragged.
    pub drag: Option<String>,
    /// The user's grooves as last read, and whether they were.
    pub user: Vec<DrumGroove>,
    /// The user's files that do not read, each with its reason.
    pub unreadable: Vec<crate::grooves::Unreadable>,
    pub loaded: bool,
    /// The built-in library with the user's, kept until the user's change.
    pub(crate) merged: Option<std::sync::Arc<GrooveLib>>,
    /// The roles the last placement's kit had no key for (the panel says so).
    pub missing: Vec<Role>,
    /// What the panel is hearing.
    pub preview: crate::grooves::Preview,
    /// What it hears it through, and whether that list is open.
    pub through: Through,
    pub through_open: bool,
    /// *Save as groove* asking for its name, style, kind and tags.
    pub save: Option<super::grooves_save::Saving>,
    /// A saved groove being renamed (its id, the name typed).
    pub renaming: Option<(String, String)>,
    /// The menu of a saved groove (its id, where it opened).
    pub menu: Option<(String, Pos2)>,
    /// A line the panel shows under its list (saved, imported, what was left out).
    pub note: Option<String>,
    /// Where each row was drawn last frame (tests and the drop's ghost).
    pub rects: Vec<(Row, Rect)>,
    pub(crate) ghost: Option<Rect>,
    pub(crate) lane: Option<Rect>,
    pub(crate) scroll_to: Option<f32>,
    pub(crate) list_pass: u64,
    /// Whether the panel was shown last frame (its closing stops the preview, review r46 A2).
    pub(crate) shown: bool,
}

impl std::fmt::Debug for GrooveBrowser {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GrooveBrowser")
            .field("selected", &self.selected)
            .field("drag", &self.drag)
            .finish()
    }
}

impl GrooveBrowser {
    /// The filter the panel's controls make, at the song's tempo `bpm`.
    pub fn filter(&self, bpm: f64) -> Filter {
        Filter {
            text: self.text.clone(),
            style: None,
            meter: self.meter,
            feel: self.feel,
            kind: self.kind,
            intensity: self.intensity,
            tempo: self.near_tempo.then_some(bpm),
            tags: Vec::new(),
            mine: self.mine,
        }
    }
}

impl CantusApp {
    /// The library the panel browses (the built-in grooves and the user's), kept.
    pub fn groove_lib(&mut self) -> std::sync::Arc<GrooveLib> {
        if !self.grooves.loaded {
            self.reload_user_grooves();
        }
        if self.grooves.merged.is_none() {
            let user = self.grooves.user.clone();
            self.grooves.merged = Some(std::sync::Arc::new(GrooveLib::builtin().with(user)));
        }
        self.grooves.merged.clone().expect("just built")
    }

    /// A groove of the library by id.
    pub fn groove(&mut self, id: &str) -> Option<DrumGroove> {
        self.groove_lib().get(id).cloned()
    }
}

/// The rows the list shows: the user's shelf (when it holds any that pass), then each
/// shelf of styles with their counts; an open style (or any style while words are
/// searched) lists its grooves by section kind, fills last.
pub fn rows(lib: &GrooveLib, st: &GrooveBrowser, bpm: f64) -> Vec<Row> {
    // The words are matched here, in both languages (a Spanish user's «estribillo», an
    // English user's "chorus"); the rest of the filter is the library's.
    let mut f = st.filter(bpm);
    let words = std::mem::take(&mut f.text);
    let hits: Vec<&DrumGroove> = lib
        .search(&f)
        .into_iter()
        .filter(|g| crate::grooves::matches_words(g, &words))
        .collect();
    let searching = !st.text.trim().is_empty();
    let mut out = Vec::new();
    let mine: Vec<&&DrumGroove> = hits.iter().filter(|g| g.is_mine()).collect();
    // A file that does not read is shown on the open shelf (not while words are searched).
    let broken = if searching { 0 } else { st.unreadable.len() };
    if !mine.is_empty() || broken > 0 {
        out.push(Row::Mine(mine.len()));
        if st.open.contains("mine") || searching || st.mine {
            out.extend(mine.iter().map(|g| Row::Groove(g.id.clone())));
            out.extend((0..broken).map(Row::Unreadable));
        }
    }
    if st.mine {
        return out;
    }
    for fam in StyleFamily::ALL {
        let styles: Vec<_> = STYLES.iter().filter(|s| s.family == fam).collect();
        let mut shelf = Vec::new();
        for s in styles {
            let of: Vec<&&DrumGroove> = hits
                .iter()
                .filter(|g| !g.is_mine() && g.meta.style == s.id)
                .collect();
            if of.is_empty() {
                continue;
            }
            shelf.push(Row::Style(s.id.to_string(), of.len(), of[0].meta.meter));
            if st.open.contains(s.id) || searching {
                for kind in SectionKind::ALL {
                    let in_kind: Vec<&&&DrumGroove> =
                        of.iter().filter(|g| g.meta.kind == kind).collect();
                    if in_kind.is_empty() {
                        continue;
                    }
                    shelf.push(Row::Kind(kind, in_kind.len()));
                    shelf.extend(in_kind.iter().map(|g| Row::Groove(g.id.clone())));
                }
            }
        }
        if !shelf.is_empty() {
            out.push(Row::Family(fam));
            out.extend(shelf);
        }
    }
    out
}

/// Where a groove let go of at `p` lands, and the rect its clip would cover there.
pub fn landing(app: &CantusApp, p: Pos2, g: &DrumGroove) -> Option<Landing> {
    // The piano roll (and its drum grid) while it is on screen: into the edited clip.
    let roll = &app.piano_roll;
    let fresh_roll = roll.shown_pass + 1 >= app.grooves.list_pass;
    if fresh_roll && roll.grid_rect.contains(p) && roll.px_per_beat > 0.0 {
        let (track, clip) = app.selected_track.zip(app.selected_clip)?;
        let c = app.project().track(track)?.clip(clip)?;
        if c.audio.is_some() || c.automation.is_some() {
            return None;
        }
        let beats = (p.x - roll.grid_rect.left()) / roll.px_per_beat + roll.scroll_beats;
        let at = crate::views::beats_to_ticks(beats.max(0.0));
        let bar = app.project().time_signature.ticks_per_bar();
        return Some(Landing::Clip(track, clip, at.snap_floor(bar)));
    }
    let geo = app.arrangement.geometry()?;
    let inside = p.x >= geo.left && p.x <= geo.left + geo.width && p.y >= geo.body_top;
    if !inside {
        return None;
    }
    let mut at = crate::views::beats_to_ticks(geo.beats(p.x)).max(Ticks::ZERO);
    if app.arrangement.snap {
        at = crate::views::bars::snap_floor(app.project(), at, app.arrangement.grid);
    }
    let x0 = geo.x(crate::views::ticks_to_beats(at));
    let x1 = geo.x(crate::views::ticks_to_beats(at + g.length));
    let (lo, hi) = (geo.left, geo.left + geo.width);
    // The track whose row or any of its lanes (takes, automation, pitch, song blocks) holds
    // the point (review r46 C1): a drop on a lane is a drop on its track.
    let row = track_row_at(&geo.rows, p.y);
    let track = row.and_then(|r| app.project().tracks.get(r));
    match (row, track) {
        (Some(r), Some(t)) if crate::grooves::is_drum_track(t) => {
            let rr = *geo.rows.get(r)?;
            let ghost = Rect::from_min_max(
                pos2(x0.clamp(lo, hi), rr.top + 1.0),
                pos2(x1.clamp(lo, hi), rr.top + rr.height - 1.0),
            );
            Some(Landing::Track(t.id, at, ghost))
        }
        _ => {
            // Any other row, or under the last: a new drum track at the bottom — under
            // every lane and folder (review r46 C1).
            let top = geo.bottom();
            let ghost = Rect::from_min_max(
                pos2(x0.clamp(lo, hi), top + 1.0),
                pos2(x1.clamp(lo, hi), top + 40.0),
            );
            Some(Landing::NewTrack(at, ghost))
        }
    }
}

/// The track (its index) whose row, with every lane under it — takes, automation, pitch,
/// song blocks — holds `y`.
pub fn track_row_at(rows: &[crate::views::arrangement::TrackRow], y: f32) -> Option<usize> {
    rows.iter().position(|r| {
        let all = r.height + r.takes + r.auto + r.pitch + r.blocks;
        r.height > 0.0 && y >= r.top && y < r.top + all
    })
}

/// Place a groove where it landed: one undo step.
pub fn land(app: &mut CantusApp, g: &DrumGroove, l: &Landing) -> bool {
    match l {
        Landing::Track(t, at, _) => app.place_groove(g, *t, *at).is_some(),
        Landing::NewTrack(at, _) => app.place_groove_new_track(g, *at).is_some(),
        Landing::Clip(t, c, at) => app.place_groove_in_clip(g, *t, *c, *at),
    }
}

/// The pane.
pub fn show(app: &mut CantusApp, ui: &mut Ui) {
    app.grooves.list_pass = crate::windows::pass_nr(ui.ctx());
    if app.poll_groove_preview() {
        super::workspace_ticker::moving(ui.ctx(), super::workspace_ticker::Reason::Audition);
    }
    // A `.mid` dropped on the panel: one of the user's grooves.
    let rect = ui.available_rect_before_wrap();
    let dropped: Vec<std::path::PathBuf> = ui.ctx().input(|i| {
        let over = i.pointer.hover_pos().is_some_and(|p| rect.contains(p));
        if over {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .filter(|p| cantus_project::midi::is_midi_path(p))
                .collect()
        } else {
            Vec::new()
        }
    });
    for path in dropped.into_iter().take(16) {
        super::grooves_save::import_mid(app, &path);
    }
    let picked = super::grooves_paint::pane(app, ui);
    if let Some(id) = picked.preview {
        if let Some(g) = app.groove(&id) {
            app.preview_groove(&g, None);
        }
    }
    if let Some(id) = picked.place {
        if let Some(g) = app.groove(&id) {
            app.place_groove_at_playhead(&g);
        }
    }
    if let Some(id) = picked.started {
        app.grooves.drag = Some(id);
    }
    // A drag in progress: its chip, the ghost where it would land, the placement on release.
    app.grooves.ghost = None;
    if let Some(id) = app.grooves.drag.clone() {
        let ctx = ui.ctx().clone();
        let (down, pos) = ctx.input(|i| (i.pointer.primary_down(), i.pointer.latest_pos()));
        let g = app.groove(&id);
        let land_at = g.as_ref().zip(pos).and_then(|(g, p)| landing(app, p, g));
        app.grooves.ghost = match &land_at {
            Some(Landing::Track(_, _, r)) | Some(Landing::NewTrack(_, r)) => Some(*r),
            _ => None,
        };
        if let (Some(g), Some(p)) = (&g, pos) {
            super::grooves_paint::drag_feedback(&ctx, app, g, p, land_at.as_ref());
        }
        if !down {
            app.grooves.drag = None;
            if let (Some(g), Some(l)) = (g, land_at) {
                land(app, &g, &l);
            }
        }
        ctx.request_repaint();
    }
}
