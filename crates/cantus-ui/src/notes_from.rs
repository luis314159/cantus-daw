//! A track that takes another's notes, in the application (round 50, ADR 0191): what its menu
//! offers and why a track is not offered, *Add a layer…*, *Write the notes it receives*, and
//! what a recording keeps of them. The faces are `views/notes_from.rs`.

use crate::app::CantusApp;
use crate::clips::Ids;
use crate::i18n::{t, tf};
use cantus_core::notes_from::{NoteTap, NotesFrom};
use cantus_core::{Clip, ClipId, Color, Command, Note, NoteId, Project, Ticks, Track, TrackId};

/// What the lists of this feature remember between frames.
#[derive(Clone, Debug, Default)]
pub struct NotesFromUi {
    /// The list of the tracks to take notes from, for a track, beside what opened it.
    pub menu: Option<(TrackId, egui::Rect)>,
    /// The first was opened from the track's header: it stays by the mark as the arrangement
    /// scrolls.
    pub on_mark: bool,
    /// The list of where along the source they are taken.
    pub tap_menu: Option<(TrackId, egui::Rect)>,
}

/// A row of the list: a track of the song.
#[derive(Clone, Debug, PartialEq)]
pub struct Candidate {
    pub id: TrackId,
    pub name: String,
    pub color: Color,
    /// At the row's right: what it plays, or why its notes cannot be taken.
    pub note: String,
    pub enabled: bool,
}

/// The tracks `track` may take notes from, in the song's order; one that would make a loop is
/// there too, greyed, with why. Audio tracks have no notes and are left out.
pub fn candidates(project: &Project, track: TrackId) -> Vec<Candidate> {
    project
        .tracks
        .iter()
        .filter(|t| t.id != track && !crate::record_session::is_audio_track(t))
        .map(|t| {
            let enabled = project.can_take_notes(track, t.id);
            let note = if enabled {
                instrument(t)
            } else {
                why_not(project, track, t)
            };
            Candidate {
                id: t.id,
                name: t.name.clone(),
                color: t.color,
                note,
                enabled,
            }
        })
        .collect()
}

/// The instrument of `t` by its own name.
pub fn instrument(t: &Track) -> String {
    match t.instrument.external() {
        Some(p) => p.name.clone(),
        None => crate::swap::instrument_name(&t.instrument),
    }
}

/// Why `source` cannot give `track` its notes.
fn why_not(project: &Project, track: TrackId, source: &Track) -> String {
    let chain = project.notes_chain(source.id);
    match chain.first() {
        // It hears this one, by the track next to it.
        Some(near) if chain.iter().any(|f| f.track == track) => {
            let name = project.track(near.track).map_or("", |t| t.name.as_str());
            tf("notes_from.why.takes", &[("name", &name)])
        }
        _ => t("notes_from.why.loop"),
    }
}

/// The tracks of `keys` (the live track and those that echo it) that hear the keyboard from
/// another of them, as the engine decides it: no second copy of the keys is recorded there.
pub fn hear_the_keys(project: &Project, track: TrackId, keys: &[TrackId]) -> bool {
    let chain = project.notes_chain(track);
    chain
        .iter()
        .take_while(|f| f.tap != NoteTap::Generated)
        .any(|f| f.track != track && keys.contains(&f.track))
}

/// What the tap's words are.
pub fn tap_key(tap: NoteTap) -> &'static str {
    match tap {
        NoteTap::Written => "notes_from.tap.written",
        NoteTap::Played => "notes_from.tap.played",
        NoteTap::Generated => "notes_from.tap.generated",
    }
}

/// Why *Write the notes it receives* is not offered, or `Ok`.
pub fn can_write(project: &Project, track: TrackId) -> Result<(), &'static str> {
    let chain = project.notes_chain(track);
    if chain.is_empty() {
        return Err("notes_from.write.none");
    }
    // What a plug-in generates exists only while it plays.
    if chain.iter().any(|f| f.tap == NoteTap::Generated) {
        return Err(GENERATED);
    }
    // What plays in the arrangement is written; a slot's clip plays when it is launched.
    let above = || chain.iter().filter_map(|f| project.track(f.track));
    if above().any(|t| notes_written(t).next().is_some()) {
        return Ok(());
    }
    let slots = above().any(|t| t.session_clips().any(|c| c.clip.audio.is_none()));
    Err(if slots {
        "notes_from.write.session"
    } else {
        "notes_from.write.empty"
    })
}

/// Why what a plug-in makes as it plays cannot be written.
const GENERATED: &str = "notes_from.write.generated";

/// The clips of notes that play on `t` in the arrangement.
fn notes_written(t: &Track) -> impl Iterator<Item = &Clip> {
    (t.clips.iter())
        .filter(|c| c.lane == 0 && !c.muted && c.audio.is_none() && c.automation.is_none())
}

/// What a bounce does with the notes `track` takes: whether there are any to write into it
/// first, or why it cannot be bounced (a plug-in makes them as it plays).
pub fn before_bounce(project: &Project, track: TrackId) -> Result<bool, &'static str> {
    match can_write(project, track) {
        Ok(()) => Ok(true),
        Err(GENERATED) => Err(GENERATED),
        Err(_) => Ok(false),
    }
}

/// `project` with the notes `tracks` take no longer taken: the song whose render a bounce
/// makes, what they receive written first.
pub fn untied<'p>(project: &'p Project, tracks: &[TrackId]) -> std::borrow::Cow<'p, Project> {
    let tied = |t: &Track| t.notes_from.is_some() && tracks.contains(&t.id);
    if !project.tracks.iter().any(tied) {
        return std::borrow::Cow::Borrowed(project);
    }
    let mut p = project.clone();
    for t in p.tracks.iter_mut().filter(|t| tied(t)) {
        t.notes_from = None;
    }
    std::borrow::Cow::Owned(p)
}

/// The notes `track` receives, as clips of its own: one for each clip that plays on the tracks
/// above it, where it plays, at the pitch it is heard — with its controllers, its curves and
/// its feel — baked through a source's note effects when they are taken after them. Empty for
/// a track that takes none, or takes what only a running plug-in makes.
pub fn received_clips(project: &Project, track: TrackId, ids: Ids) -> Vec<Clip> {
    let Some(from) = project.notes_source(track) else {
        return Vec::new();
    };
    if can_write(project, track).is_err() {
        return Vec::new();
    }
    let Some(source) = project.track(from.track) else {
        return Vec::new();
    };
    // What it plays: its own clips, and those it receives in turn.
    let own = notes_written(source).cloned();
    let plays: Vec<Clip> = own.chain(received_clips(project, source.id, ids)).collect();
    let chain = source.note_fx.iter().any(|e| e.enabled);
    // The song in which the source holds all it plays, to bake from (the other tracks' notes
    // are not read: only where the song ends).
    let song = (chain && from.tap == NoteTap::Played).then(|| {
        let mut p = project.clone();
        for t in &mut p.tracks {
            if t.id == source.id {
                t.clips = plays.clone();
            } else {
                t.clips.iter_mut().for_each(|c| c.notes.clear());
            }
        }
        p
    });
    let mut out = Vec::new();
    for c in plays {
        let mut c = match &song {
            Some(song) if !c.skip_note_fx => match baked(song, source.id, &c, ids) {
                Some(b) => b,
                None => continue,
            },
            _ => c,
        };
        c.id = ClipId(ids());
        c.link = None;
        c.comp = false;
        c.color = None;
        c.skip_note_fx = false;
        c.notes.retain_mut(|n| match from.pitch(n.pitch) {
            Some(p) => {
                n.pitch = p;
                n.id = NoteId(ids());
                true
            }
            None => false,
        });
        if !c.notes.is_empty() || !c.lanes.is_empty() {
            out.push(c);
        }
    }
    out
}

/// The song with what its tracks take from others written into them, for a file that has no
/// place for the link (MIDI, DAWproject): each note where and at the pitch it is heard. What
/// a plug-in generates as it plays cannot be.
pub fn written(project: &Project) -> std::borrow::Cow<'_, Project> {
    let takers: Vec<TrackId> = (project.tracks.iter())
        .filter(|t| t.notes_from.is_some() && can_write(project, t.id).is_ok())
        .map(|t| t.id)
        .collect();
    if takers.is_empty() {
        return std::borrow::Cow::Borrowed(project);
    }
    let mut out = project.clone();
    let mut next = out.next_id;
    let mut ids = || {
        let id = next;
        next += 1;
        id
    };
    for id in takers {
        let clips = received_clips(project, id, &mut ids);
        if let Some(t) = out.track_mut(id) {
            t.notes_from = None;
            t.clips.extend(clips);
            t.clips.sort_by_key(|c| c.start);
        }
    }
    out.next_id = next;
    std::borrow::Cow::Owned(out)
}

/// `clip` as `source`'s note effects play it in `song`: a plain clip of notes where it was.
fn baked(song: &Project, source: TrackId, clip: &Clip, ids: Ids) -> Option<Clip> {
    let notes = crate::notefx_ui::played_notes(song, source, clip.id)?;
    let last = notes.iter().map(|n| n.start + n.length).max();
    Some(Clip {
        length: clip.length.max(last.unwrap_or(clip.end()) - clip.start),
        offset: Ticks::ZERO,
        content_length: None,
        lanes: cantus_core::clip_lanes::edit::heard(clip, clip.start, clip.end()),
        groove: None,
        notes: notes
            .iter()
            .map(|n| Note {
                id: NoteId(ids()),
                start: n.start - clip.start,
                length: n.length,
                pitch: n.pitch,
                velocity: n.velocity,
                muted: false,
                release: n.release,
                expr: None,
                tech: n.tech,
                step: n.step.and_then(|s| s.as_note()),
            })
            .collect(),
        ..clip.clone()
    })
}

/// The command palette's rows for the selected track: *Add a layer*, and for one that takes
/// another's notes, *Write* them — found by their words in both languages.
pub fn palette_entries(app: &CantusApp) -> Vec<crate::palette_index::Entry> {
    use crate::i18n::{tf_in, Locale};
    use crate::palette_index::{Entry, Kind, Target};
    let Some(track) = app.selected_track.and_then(|t| app.project().track(t)) else {
        return Vec::new();
    };
    let row = |target: Target, key: &str| {
        let name = [("name", &track.name as &dyn std::fmt::Display)];
        Entry::new(
            target,
            Kind::Action,
            tf(key, &name),
            tf_in(Locale::En, key, &name),
            t("notes_from.palette.detail"),
            key.to_string(),
        )
    };
    let mut out = Vec::new();
    if !crate::record_session::is_audio_track(track) {
        out.push(row(Target::AddLayer(track.id), "notes_from.palette.layer"));
    }
    if can_write(app.project(), track.id).is_ok() {
        let write = Target::WriteReceived(track.id);
        out.push(row(write, "notes_from.palette.write"));
    }
    out
}

impl CantusApp {
    /// `track` takes `source`'s notes (all it plays, at their pitch — or where and how it took
    /// the ones before), or its own again.
    pub fn take_notes_from(&mut self, track: TrackId, source: Option<TrackId>) -> bool {
        let Some(tr) = self.project().track(track) else {
            return false;
        };
        let from = source.map(|s| match tr.notes_from {
            Some(was) => NotesFrom { track: s, ..was },
            None => NotesFrom::of(s),
        });
        if from == tr.notes_from {
            return false;
        }
        self.exec(Command::SetTrackNotesFrom { track, from })
    }

    /// *Add a layer…*: the picker, for an instrument that plays `source`'s notes.
    pub fn add_layer(&mut self, source: TrackId) {
        self.open_picker(crate::picker::PickPurpose::AddLayer { source });
    }

    /// The track *Add a layer…* makes under `source`, with `spec` on it: named after it, beside
    /// it in its folder, taking its notes. `key` joins what its plug-in says once it loads.
    /// One undo step.
    pub(crate) fn insert_layer(
        &mut self,
        source: TrackId,
        mut track: Track,
        key: Option<cantus_core::MergeKey>,
    ) -> Option<TrackId> {
        let src = self.project().track(source)?;
        track.name = tf("notes_from.layer.name", &[("name", &src.name)]);
        track.folder = src.folder;
        track.notes_from = Some(NotesFrom::of(source));
        // Under the source and the layers it already has.
        let at = self.project().track_index(source)?;
        let after = self.project().tracks[at + 1..]
            .iter()
            .take_while(|t| t.notes_from.is_some_and(|f| f.track == source))
            .count();
        let id = track.id;
        let insert = Command::InsertTrack {
            index: at + 1 + after,
            track: Box::new(track),
        };
        let ok = match key {
            Some(k) => self.exec_merging(insert, k),
            None => self.exec(insert),
        };
        if ok {
            self.select_track(id);
        }
        ok.then_some(id)
    }

    /// *Write the notes it receives*: the clips it hears from its source written into it, and
    /// it lets go of the source — each note sounds once. One undo step.
    pub fn write_received_notes(&mut self, track: TrackId) -> bool {
        if let Err(why) = can_write(self.project(), track) {
            self.set_status(t(why));
            return false;
        }
        self.write_received_in(&[track])
    }

    /// [`Self::write_received_notes`] for each of `tracks` that receives something to write,
    /// together in one undo step; `false` when none did.
    pub(crate) fn write_received_in(&mut self, tracks: &[TrackId]) -> bool {
        let mut next = self.project().next_id;
        let mut commands = Vec::new();
        let mut n = 0;
        for &track in tracks {
            let clips = {
                let mut ids = || {
                    let id = next;
                    next += 1;
                    id
                };
                received_clips(self.project(), track, &mut ids)
            };
            if clips.is_empty() {
                continue;
            }
            n += clips.len();
            commands.push(Command::SetTrackNotesFrom { track, from: None });
            commands.extend(clips.into_iter().map(|c| Command::InsertClip {
                track,
                clip: Box::new(c),
            }));
        }
        self.bus.reserve_ids(next);
        if commands.is_empty() {
            self.set_status(t("notes_from.write.empty"));
            return false;
        }
        let ok = self.exec(Command::Batch {
            label_key: "cmd.notes_from.write".into(),
            commands,
        });
        if ok {
            self.set_status(match n {
                1 => t("notes_from.write.done_one"),
                n => tf("notes_from.write.done", &[("n", &n)]),
            });
        }
        ok
    }
}

#[cfg(test)]
#[path = "notes_from_tests.rs"]
mod tests;
