//! r51:conductor (ADR 0202, public issue #4) — the score's own selection, which may reach
//! over several tracks and clips, and the edits made on it: each one `Batch` with one command
//! per clip (one undo step), refused whole if any note cannot follow, and heard together.
//!
//! Everywhere else a note selection is `selected_notes`, notes of the selected clip (the
//! piano roll, the clipboard). It stays that: the part of this selection inside that clip.
//! So Delete in the piano roll never takes a note the piano roll does not show.

use crate::app::CantusApp;
use cantus_core::{Clip, ClipId, Command, LinkId, Note, NoteId, Ticks, TrackId};
use cantus_score::source::{Names, Place};
use std::collections::{HashMap, HashSet};

/// A note, and where it is.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct NoteAt {
    pub track: TrackId,
    pub clip: ClipId,
    pub note: NoteId,
}

impl From<Place> for NoteAt {
    fn from(p: Place) -> NoteAt {
        NoteAt {
            track: p.track,
            clip: p.clip,
            note: p.note,
        }
    }
}

/// The notes selected on the score, in the order they were chosen.
#[derive(Clone, Debug, Default)]
pub struct Selection {
    notes: Vec<NoteAt>,
    /// The application's own selection as this one left it. Once that differs, something else
    /// was selected elsewhere, and this list no longer stands.
    left: (Option<TrackId>, Option<ClipId>, Vec<NoteId>),
}

/// The most notes a move sounds at once.
pub const HEARD: usize = 16;

/// What a move sounds, of the notes it moved (each with its place on the timeline): every
/// track's first chord, and no more than [`HEARD`] notes in all — taken a note of each track
/// in turn, so no track falls silent because another's chord is thick.
pub fn heard(moved: &[(TrackId, Ticks, u8)]) -> Vec<(TrackId, u8)> {
    let mut chords: Vec<(TrackId, Ticks, Vec<u8>)> = Vec::new();
    for (track, at, pitch) in moved {
        match chords.iter_mut().find(|c| c.0 == *track) {
            Some(c) if *at < c.1 => {
                c.1 = *at;
                c.2 = vec![*pitch];
            }
            Some(c) if *at == c.1 && !c.2.contains(pitch) => c.2.push(*pitch),
            Some(_) => {}
            None => chords.push((*track, *at, vec![*pitch])),
        }
    }
    let most = chords.iter().map(|c| c.2.len()).max().unwrap_or(0);
    (0..most)
        .flat_map(|i| chords.iter().filter_map(move |c| Some((c.0, *c.2.get(i)?))))
        .take(HEARD)
        .collect()
}

/// Whether the clip shows its content at `at` (in its window and its repeat).
fn shows(clip: &Clip, at: Ticks) -> bool {
    let mut on = Vec::new();
    clip.timeline_positions(at, &mut on);
    !on.is_empty()
}

impl CantusApp {
    /// The notes selected on the score. When the selection was last changed elsewhere, that
    /// one: the selected notes of the selected clip.
    pub fn score_notes(&self) -> Vec<NoteAt> {
        let s = &self.score.selection;
        let stands = !s.notes.is_empty()
            && s.left.0 == self.selected_track
            && s.left.1 == self.selected_clip
            && s.left.2 == self.selected_notes;
        if stands {
            return s.notes.clone();
        }
        let Some((track, clip)) = self.selected_track.zip(self.selected_clip) else {
            return Vec::new();
        };
        self.selected_notes
            .iter()
            .map(|n| NoteAt {
                track,
                clip,
                note: *n,
            })
            .collect()
    }

    /// Select `notes` on the score. The selected clip becomes `lead`'s, or stays if it holds
    /// one of them, or is the last note's; its notes are the application's selected notes.
    pub fn set_score_notes(&mut self, notes: Vec<NoteAt>, lead: Option<(TrackId, ClipId)>) {
        let holds = |h: &(TrackId, ClipId)| notes.iter().any(|n| (n.track, n.clip) == *h);
        let home = lead
            .filter(holds)
            .or_else(|| self.selected_track.zip(self.selected_clip).filter(holds))
            .or_else(|| notes.last().map(|n| (n.track, n.clip)));
        if let Some((t, c)) = home {
            if self.selected_track != Some(t) {
                // The clip, as a click on it selects it — but what a copy or a bounce takes
                // stays what the user last chose for it.
                let last = self.last_selection;
                self.select_clip(t, c);
                self.last_selection = last;
            } else {
                self.selected_clip = Some(c);
            }
        }
        self.selected_notes = notes
            .iter()
            .filter(|n| Some((n.track, n.clip)) == home)
            .map(|n| n.note)
            .collect();
        self.score.selection = Selection {
            left: (
                self.selected_track,
                self.selected_clip,
                self.selected_notes.clone(),
            ),
            notes,
        };
    }

    /// The names the selected notes are drawn under in a picture.
    pub fn score_drawn(&self, names: &Names) -> HashSet<u64> {
        self.score_notes()
            .iter()
            .filter_map(|n| names.id(n.clip, self.link_of(n), n.note))
            .collect()
    }

    fn link_of(&self, n: &NoteAt) -> Option<LinkId> {
        self.project().track(n.track)?.clip(n.clip)?.link
    }

    /// Whether two are one note: the same, or a linked clip's in two of its places.
    fn one_note(&self, a: &NoteAt, b: &NoteAt) -> bool {
        a == b || (a.note == b.note && self.link_of(a).is_some_and(|l| self.link_of(b) == Some(l)))
    }

    /// A click on a note of the score: it alone, or with `add` (Shift) it joins the selection
    /// or leaves it. A note deleted since the picture was engraved is no note.
    pub fn score_click(&mut self, at: NoteAt, add: bool) {
        if !self.is_note(&at) {
            return;
        }
        let mut notes = if add { self.score_notes() } else { Vec::new() };
        match notes.iter().position(|n| self.one_note(n, &at)) {
            Some(i) => {
                notes.remove(i);
            }
            None => notes.push(at),
        }
        self.set_score_notes(notes, Some((at.track, at.clip)));
    }

    /// A box over the score: the notes it took, alone or added to the selection.
    pub fn score_take(&mut self, took: &[NoteAt], add: bool) {
        let mut notes = if add { self.score_notes() } else { Vec::new() };
        let mut have: HashSet<NoteAt> = notes.iter().copied().collect();
        for at in took {
            if self.is_note(at) && have.insert(*at) {
                notes.push(*at);
            }
        }
        self.set_score_notes(notes, None);
    }

    fn is_note(&self, at: &NoteAt) -> bool {
        let clip = self.project().track(at.track).and_then(|t| t.clip(at.clip));
        clip.is_some_and(|c| c.note(at.note).is_some())
    }

    /// The selection's notes, clip by clip, in the song's order of tracks. A linked clip's
    /// note is given once, whichever of its places it was selected in: an edit reaches them
    /// all, and a second one would find it gone.
    fn score_groups(&self) -> Vec<(TrackId, ClipId, Vec<Note>)> {
        let mut by: HashMap<(TrackId, ClipId), HashSet<NoteId>> = HashMap::new();
        for n in self.score_notes() {
            by.entry((n.track, n.clip)).or_default().insert(n.note);
        }
        let p = self.project();
        let mut out: Vec<(TrackId, ClipId, Vec<Note>)> = by
            .into_iter()
            .filter_map(|((t, c), ids)| {
                let clip = p.track(t)?.clip(c)?;
                let notes = clip.notes.iter().filter(|n| ids.contains(&n.id));
                Some((t, c, notes.cloned().collect::<Vec<_>>()))
            })
            .collect();
        out.sort_by_key(|g| (p.track_index(g.0), g.1));
        let mut linked: HashSet<(LinkId, NoteId)> = HashSet::new();
        for (t, c, notes) in &mut out {
            if let Some(l) = p.track(*t).and_then(|t| t.clip(*c)).and_then(|c| c.link) {
                notes.retain(|n| linked.insert((l, n.id)));
            }
        }
        out.retain(|g| !g.2.is_empty());
        out
    }

    /// The keys are the score's and it has notes selected: ← and → move those.
    pub(crate) fn score_moves(&self) -> bool {
        self.score.has_keys && !self.score_notes().is_empty()
    }

    /// As [`Self::score_moves`], and the notes are in more than one clip: the editing keys
    /// that know one clip only are the score's.
    pub(crate) fn score_spans(&self) -> bool {
        if !self.score.has_keys {
            return false;
        }
        let notes = self.score_notes();
        notes
            .iter()
            .any(|n| (n.track, n.clip) != (notes[0].track, notes[0].clip))
    }

    /// The timeline place of the selection's earliest note.
    pub(crate) fn score_first(&self) -> Option<Ticks> {
        let p = self.project();
        self.score_groups()
            .iter()
            .filter_map(|(t, c, notes)| {
                let clip = p.track(*t)?.clip(*c)?;
                let n = notes.iter().map(|n| n.start).min()?;
                Some(clip.start - clip.offset + n)
            })
            .min()
    }

    /// Change every selected note by `to`, in one undo step, and sound what moved. If `to`
    /// has no place for one of them, or a clip refuses, none moves: the chord stays a chord.
    fn score_change(&mut self, to: impl Fn(&Clip, &Note) -> Option<Note>) -> bool {
        let mut commands = Vec::new();
        let mut moved = Vec::new();
        for (track, clip, sel) in self.score_groups() {
            let Some(c) = self.project().track(track).and_then(|t| t.clip(clip)) else {
                continue;
            };
            let Some(notes) = sel.iter().map(|n| to(c, n)).collect::<Option<Vec<_>>>() else {
                return false;
            };
            let at = c.start - c.offset;
            moved.extend(notes.iter().map(|n| (track, at + n.start, n.pitch)));
            commands.push(Command::SetNotes { track, clip, notes });
        }
        if commands.is_empty()
            || !self.exec(Command::Batch {
                label_key: "cmd.score.move".into(),
                commands,
            })
        {
            return false;
        }
        self.audition_together(&heard(&moved));
        true
    }

    /// Move the selected notes a step on the staff (a degree of the song's key, or a
    /// semitone without one), or an octave.
    pub fn score_step(&mut self, steps: i32, octave: bool) {
        let key = self.project().key;
        self.score_change(|_, n| {
            let by = |d: i32| u8::try_from(n.pitch as i32 + d).ok().filter(|p| *p < 128);
            let pitch = match (octave, key) {
                (true, _) => by(12 * steps),
                (false, Some(k)) => k.step(k.snap(n.pitch), steps).filter(|p| *p != n.pitch),
                (false, None) => by(steps),
            }?;
            Some(Note { pitch, ..n.clone() })
        });
    }

    /// Move the selected notes by semitones.
    pub fn score_transpose(&mut self, semitones: i32) {
        self.score_change(|_, n| {
            let p = u8::try_from(n.pitch as i32 + semitones).ok();
            let pitch = p.filter(|p| *p < 128)?;
            Some(Note { pitch, ..n.clone() })
        });
    }

    /// Move the selected notes in time (negative: earlier). A note its clip shows stays where
    /// its clip shows it: one moved past an edge would vanish from the score.
    pub fn score_nudge(&mut self, delta: Ticks) {
        if delta == Ticks::ZERO {
            return;
        }
        self.score_change(|c, n| {
            let start = n.start + delta;
            let kept = start >= Ticks::ZERO && (shows(c, start) || !shows(c, n.start));
            kept.then(|| Note { start, ..n.clone() })
        });
    }

    /// Delete the selected notes, in one undo step.
    pub fn score_delete(&mut self) {
        let commands: Vec<Command> = self
            .score_groups()
            .into_iter()
            .map(|(track, clip, notes)| Command::RemoveNotes {
                track,
                clip,
                ids: notes.iter().map(|n| n.id).collect(),
            })
            .collect();
        if !commands.is_empty()
            && self.exec(Command::Batch {
                label_key: "cmd.score.delete".into(),
                commands,
            })
        {
            self.set_score_notes(Vec::new(), None);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_move_sounds_each_tracks_first_chord() {
        let (a, b) = (TrackId(1), TrackId(2));
        let t = Ticks;
        let got = heard(&[
            (a, t(960), 60),
            (a, t(0), 64),
            (a, t(0), 67),
            (a, t(0), 64),
            (b, t(480), 48),
            (b, t(960), 50),
        ]);
        assert_eq!(got, [(a, 64), (b, 48), (a, 67)]);
        assert!(heard(&[]).is_empty());
    }

    #[test]
    fn a_big_selection_is_no_burst_and_no_track_is_silent() {
        let mut moved = Vec::new();
        for p in 0..20 {
            moved.push((TrackId(1), Ticks(0), 40 + p));
        }
        for k in 2..=10u64 {
            moved.push((TrackId(k), Ticks(0), 60));
        }
        let got = heard(&moved);
        assert_eq!(got.len(), HEARD);
        for k in 1..=10u64 {
            assert!(got.iter().any(|(t, _)| *t == TrackId(k)), "track {k}");
        }
    }
}
