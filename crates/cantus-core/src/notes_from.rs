//! **The notes of one track playing another** (round 50, ADR 0191).
//!
//! The *destination* chooses: a track says whose notes it takes ([`Track::notes_from`]), where
//! along the source they are taken ([`NoteTap`]) and how far they are transposed. One source a
//! track; any number of tracks may take from the same one. What it takes joins its own notes —
//! its clips', the keyboard's — before its own note effects.
//!
//! Notes flow one way: a track that would hear itself, through any number of tracks or through
//! the strip an instrument is keyed from (ADR 0154), is refused.

use crate::command::CommandError;
use crate::model::{Project, StripId, Track, TrackId};
use crate::NoteEvent;
use serde::{Deserialize, Serialize};

/// The furthest the taken notes are transposed, in semitones.
pub const MAX_NOTES_TRANSPOSE: i8 = 48;

/// Where along its source a track takes the notes.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum NoteTap {
    /// Before the source's note effects: what is written in its clips or played into it.
    Written,
    /// After its note effects: what its instrument plays (an arpeggio's steps, a chord's
    /// notes).
    #[default]
    Played,
    /// What its hosted plug-in generates: an arpeggiator's, a sequencer's, a chord generator's
    /// notes. A source whose instrument is no hosted plug-in gives [`NoteTap::Played`].
    Generated,
}

/// Whose notes a track takes.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct NotesFrom {
    pub track: TrackId,
    #[serde(default)]
    pub tap: NoteTap,
    /// Semitones added to every note taken, ±[`MAX_NOTES_TRANSPOSE`]; a note that leaves the
    /// keyboard is not played.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub transpose: i8,
}

fn is_zero(x: &i8) -> bool {
    *x == 0
}

impl NotesFrom {
    /// All the notes `track` plays, at their own pitch.
    pub fn of(track: TrackId) -> Self {
        NotesFrom {
            track,
            tap: NoteTap::default(),
            transpose: 0,
        }
    }

    /// `pitch` as the destination plays it; `None` past either end of the keyboard.
    #[inline]
    pub fn pitch(&self, pitch: u8) -> Option<u8> {
        transposed(pitch, self.transpose)
    }
}

/// `pitch` moved by `semitones`; `None` past either end of the keyboard.
#[inline]
pub fn transposed(pitch: u8, semitones: i8) -> Option<u8> {
    let p = i16::from(pitch) + i16::from(semitones);
    (0..=127).contains(&p).then_some(p as u8)
}

impl Project {
    /// Whose notes `track` takes, as the engine is told: the source is in the song, the tap is
    /// one it has, and no loop leads back (a file edited by hand could hold one). `None` plays
    /// its own notes only.
    pub fn notes_source(&self, track: TrackId) -> Option<NotesFrom> {
        let from = self.track(track)?.notes_from?;
        let source = self.track(from.track)?;
        // Up the chain from the source: back at `track`, or longer than the song has tracks
        // (a loop above it), and nothing is taken.
        let mut at = Some(source);
        for _ in 0..self.tracks.len() {
            let Some(t) = at else {
                let tap = match from.tap {
                    NoteTap::Generated if source.instrument.external().is_none() => NoteTap::Played,
                    tap => tap,
                };
                return Some(NotesFrom {
                    tap,
                    transpose: from
                        .transpose
                        .clamp(-MAX_NOTES_TRANSPOSE, MAX_NOTES_TRANSPOSE),
                    ..from
                });
            };
            if t.id == track {
                return None;
            }
            at = t.notes_from.and_then(|f| self.track(f.track));
        }
        None
    }

    /// Every track whose notes reach `track`, nearest first, each with how the one after it
    /// takes them. Empty for a track that plays its own.
    pub fn notes_chain(&self, track: TrackId) -> Vec<NotesFrom> {
        let mut out = Vec::new();
        let mut at = track;
        while let Some(from) = self.notes_source(at) {
            out.push(from);
            at = from.track;
        }
        out
    }

    /// The tracks that take `track`'s notes directly.
    pub fn notes_followers(&self, track: TrackId) -> impl Iterator<Item = TrackId> + '_ {
        self.tracks
            .iter()
            .filter(move |t| t.notes_from.is_some_and(|f| f.track == track))
            .filter(move |t| self.notes_source(t.id).is_some())
            .map(|t| t.id)
    }

    /// The strips processed before `track` runs: the one its instrument hears (ADR 0154), and
    /// those the instruments of the tracks above it hear — they run before it.
    pub fn track_waits_for<'a>(&'a self, track: &'a Track) -> impl Iterator<Item = StripId> + 'a {
        let chain = match track.notes_from {
            None => Vec::new(),
            Some(_) => self.notes_chain(track.id),
        };
        track.key().into_iter().chain(
            chain
                .into_iter()
                .filter_map(|f| self.track(f.track).and_then(Track::key)),
        )
    }

    /// Whether [`crate::Command::SetTrackNotesFrom`] takes `source` for `track`: what the
    /// menu offers.
    pub fn can_take_notes(&self, track: TrackId, source: TrackId) -> bool {
        self.track(track)
            .is_some_and(|t| check(self, t, NotesFrom::of(source)).is_ok())
    }
}

/// Whether `track` (in the song, or about to be) may take its notes as `from` says.
pub(crate) fn check(project: &Project, track: &Track, from: NotesFrom) -> Result<(), CommandError> {
    if !(-MAX_NOTES_TRANSPOSE..=MAX_NOTES_TRANSPOSE).contains(&from.transpose) {
        return Err(CommandError::InvalidValue("transpose".into()));
    }
    let mut at = Some(from.track);
    // The tracks above it, and the strips their instruments hear.
    let mut keys: Vec<StripId> = track.key().into_iter().collect();
    for step in 0..=project.tracks.len() {
        let Some(id) = at else { break };
        if id == track.id || step == project.tracks.len() {
            return Err(CommandError::NotesCycle(track.id));
        }
        match project.track(id) {
            Some(t) => {
                keys.extend(t.key());
                at = t.notes_from.map(|f| f.track);
            }
            None if step == 0 => return Err(CommandError::TrackNotFound(id)),
            None => break,
        }
    }
    check_order(project, track, &keys)
}

/// What a plug-in generates is there only while it runs: not from a track frozen on its own
/// (ADR 0064 plays its render, not its instrument).
pub(crate) fn check_running(project: &Project, from: NotesFrom) -> Result<(), CommandError> {
    let frozen = from.tap == NoteTap::Generated
        && project
            .track(from.track)
            .is_some_and(|t| t.frozen.is_some() && t.instrument.external().is_some());
    if frozen {
        let target = crate::freeze::FreezeTarget::Track(from.track);
        return Err(CommandError::Frozen(target));
    }
    Ok(())
}

/// Whether `track` and every track below it can play after the strips of `keys`: into one of
/// them, or into a strip that reaches one, is a loop.
pub(crate) fn check_order(
    project: &Project,
    track: &Track,
    keys: &[StripId],
) -> Result<(), CommandError> {
    if keys.is_empty() {
        return Ok(());
    }
    let mut below = vec![track.id];
    let mut i = 0;
    while i < below.len() {
        let id = below[i];
        i += 1;
        for t in &project.tracks {
            if t.notes_from.is_some_and(|f| f.track == id) && !below.contains(&t.id) {
                below.push(t.id);
            }
        }
    }
    let others = project.tracks.iter().filter(|t| t.id != track.id);
    for t in others
        .filter(|t| below.contains(&t.id))
        .chain(std::iter::once(track))
    {
        for d in t.destinations().into_iter().flatten() {
            for k in keys {
                if d == *k || project.routing_would_cycle(*k, Some(d)) {
                    return Err(CommandError::RoutingCycle(d));
                }
            }
        }
    }
    Ok(())
}

/// Let go of `gone`'s followers, as removing it does: each with what it took, for the undo.
pub(crate) fn release_followers(project: &mut Project, gone: TrackId) -> Vec<(TrackId, NotesFrom)> {
    let mut out = Vec::new();
    for t in &mut project.tracks {
        if t.notes_from.is_some_and(|f| f.track == gone) {
            if let Some(f) = t.notes_from.take() {
                out.push((t.id, f));
            }
        }
    }
    out
}

/// What no command makes and a file edited by hand could hold — a source that is not in the
/// song, a loop, a transposition out of range — put right when a song is opened. Returns how
/// many tracks were.
pub fn repair_project(project: &mut Project) -> usize {
    let mut n = 0;
    for i in 0..project.tracks.len() {
        let Some(from) = project.tracks[i].notes_from else {
            continue;
        };
        let transpose = from
            .transpose
            .clamp(-MAX_NOTES_TRANSPOSE, MAX_NOTES_TRANSPOSE);
        let fixed = NotesFrom { transpose, ..from };
        let keep = check(project, &project.tracks[i], fixed).is_ok();
        let want = keep.then_some(fixed);
        if want != Some(from) {
            project.tracks[i].notes_from = want;
            n += 1;
        }
    }
    n
}

/// The written notes a track hears — its own, and those that reach it from other tracks,
/// transposed — in the order they sound: what a modulator that follows its notes opens on.
/// `events` gives a track's own.
pub fn heard_events<'a>(
    project: &Project,
    track: TrackId,
    events: &dyn Fn(TrackId) -> Option<&'a [NoteEvent]>,
) -> Vec<NoteEvent> {
    let mut out: Vec<NoteEvent> = events(track).unwrap_or_default().to_vec();
    let mut by = 0i16;
    for from in project.notes_chain(track) {
        by += i16::from(from.transpose);
        for ev in events(from.track).unwrap_or_default() {
            let p = i16::from(ev.pitch) + by;
            if (0..=127).contains(&p) {
                out.push(NoteEvent {
                    pitch: p as u8,
                    ..*ev
                });
            }
        }
    }
    // Stable: at one tick the offs go first, as in every track's own stream.
    out.sort_by_key(|e| (e.tick, e.is_on()));
    out
}
