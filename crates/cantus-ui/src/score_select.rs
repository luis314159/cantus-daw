//! r51:conductor (ADR 0202, public issue #4) — the score's own selection, which may reach
//! over several tracks and clips, and the edits made on it: each one `Batch` with one command
//! per clip (one undo step), refused whole if any note cannot follow, and heard together.
//!
//! Everywhere else a note selection is `selected_notes`, notes of the selected clip (the
//! piano roll, the clipboard). It stays that: the part of this selection inside that clip.
//! So Delete in the piano roll never takes a note the piano roll does not show — and the
//! score never changes one it does not show: whatever is selected, only the notes of its
//! tracks, in their clips' windows, are its selection.

use crate::app::CantusApp;
use crate::views::score_view::Place as Where;
use cantus_core::{Clip, ClipId, Command, LinkId, MergeKey, Note, NoteId, Ticks, Track, TrackId};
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

/// The selected notes being dragged up or down.
pub struct Moving {
    key: MergeKey,
    /// As they were.
    groups: Groups,
    /// The pitch of the one held.
    lead: u8,
    /// How far they stand from where they were.
    pub semitones: i32,
    /// A step was refused, and said so.
    refused: bool,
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

/// What the score being worked on shows: the clips of these tracks that play, or one clip.
struct Shown {
    tracks: Vec<TrackId>,
    only: Option<ClipId>,
}

impl Shown {
    fn holds(&self, track: &Track, clip: &Clip) -> bool {
        self.tracks.contains(&track.id)
            && match self.only {
                Some(c) => c == clip.id,
                None => clip.lane == 0 && !clip.muted,
            }
    }
}

/// Notes by the clip they are in, in the song's order of tracks.
type Groups = Vec<(TrackId, ClipId, Vec<Note>)>;

impl CantusApp {
    fn score_shown(&self) -> Shown {
        let (tracks, only) = match self.score.place {
            Where::Split => (
                self.selected_track.into_iter().collect(),
                self.selected_clip,
            ),
            Where::Pane => {
                let scope = crate::score_scope::pane_scope(self);
                let of = |s| crate::score_scope::tracks(self, s, false);
                (scope.map(of).unwrap_or_default(), None)
            }
        };
        Shown { tracks, only }
    }

    /// The notes selected on the score that it shows. When the selection was last changed
    /// elsewhere, of that one: the selected notes of the selected clip.
    pub fn score_notes(&self) -> Vec<NoteAt> {
        let mut notes = self.score_chosen();
        if notes.is_empty() {
            return notes;
        }
        let shown = self.score_shown();
        let mut by: HashMap<(TrackId, ClipId), HashSet<NoteId>> = HashMap::new();
        for n in &notes {
            by.entry((n.track, n.clip)).or_default().insert(n.note);
        }
        for (&(t, c), ids) in &mut by {
            let track = self.project().track(t);
            let clip = track.and_then(|t| Some((t, t.clip(c)?)));
            let Some((_, clip)) = clip.filter(|(t, c)| shown.holds(t, c)) else {
                ids.clear();
                continue;
            };
            let drawn = clip.notes.iter().filter(|n| ids.contains(&n.id));
            *ids = drawn
                .filter(|n| !n.muted && shows(clip, n.start))
                .map(|n| n.id)
                .collect();
        }
        notes.retain(|n| by[&(n.track, n.clip)].contains(&n.note));
        notes
    }

    fn score_chosen(&self) -> Vec<NoteAt> {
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

    /// What the picture shows as chosen: the selection or, while a box is drawn, what it
    /// would leave chosen.
    fn score_seen(&self) -> Vec<NoteAt> {
        let Some((took, add)) = self.score.drag.as_ref().and_then(|d| d.taking()) else {
            return self.score_notes();
        };
        let mut notes = if add { self.score_notes() } else { Vec::new() };
        let have: HashSet<NoteAt> = notes.iter().copied().collect();
        notes.extend(took.iter().filter(|n| !have.contains(n)));
        notes
    }

    /// How many notes are seen chosen, and on how many tracks.
    pub fn score_counted(&self) -> (usize, usize) {
        let notes = self.score_seen();
        let tracks: HashSet<TrackId> = notes.iter().map(|n| n.track).collect();
        (notes.len(), tracks.len())
    }

    /// The names the notes seen chosen are drawn under in a picture.
    pub fn score_drawn(&self, names: &Names) -> HashSet<u64> {
        self.score_seen()
            .iter()
            .flat_map(|n| names.drawn(n.clip, self.link_of(n), n.note))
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
        let had = notes.len();
        notes.retain(|n| !self.one_note(n, &at));
        if notes.len() == had {
            notes.push(at);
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

    /// The selection's notes, clip by clip.
    fn score_groups(&self) -> Groups {
        let mut by: HashMap<(TrackId, ClipId), HashSet<NoteId>> = HashMap::new();
        for n in self.score_notes() {
            by.entry((n.track, n.clip)).or_default().insert(n.note);
        }
        let p = self.project();
        let mut out: Groups = by
            .into_iter()
            .filter_map(|((t, c), ids)| {
                let clip = p.track(t)?.clip(c)?;
                let notes = clip.notes.iter().filter(|n| ids.contains(&n.id));
                Some((t, c, notes.cloned().collect::<Vec<_>>()))
            })
            .collect();
        out.sort_by_key(|g| (p.track_index(g.0), g.1));
        out.retain(|g| !g.2.is_empty());
        out
    }

    /// The same with a linked clip's note given once, whichever of its places it was selected
    /// in: an edit reaches them all, and a second one would find it gone.
    fn score_edited(&self) -> Groups {
        let p = self.project();
        let mut out = self.score_groups();
        let mut linked: HashSet<(LinkId, NoteId)> = HashSet::new();
        for (t, c, notes) in &mut out {
            if let Some(l) = p.track(*t).and_then(|t| t.clip(*c)).and_then(|c| c.link) {
                notes.retain(|n| linked.insert((l, n.id)));
            }
        }
        out.retain(|g| !g.2.is_empty());
        out
    }

    /// The score is being edited and has notes selected: ← and → move those, and Duplicate,
    /// Quantize and Delete are theirs.
    pub(crate) fn score_moves(&self) -> bool {
        self.score.edits && !self.score_notes().is_empty()
    }

    /// As [`Self::score_moves`], and some of the notes are not in the selected clip: the
    /// commands that know that clip only are the score's.
    pub(crate) fn score_spans(&self) -> bool {
        let home = self.selected_track.zip(self.selected_clip);
        self.score.edits
            && self
                .score_notes()
                .iter()
                .any(|n| Some((n.track, n.clip)) != home)
    }

    /// Whether the score's notes are all in one clip; it is then the selected one, and they
    /// its selected notes.
    pub(crate) fn score_one_clip(&mut self) -> bool {
        let notes = self.score_notes();
        let Some(first) = notes.first().copied() else {
            return false;
        };
        let one = notes
            .iter()
            .all(|n| (n.track, n.clip) == (first.track, first.clip));
        if one {
            self.set_score_notes(notes, None);
        }
        one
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

    /// Every selected note as `to` makes it, one command a clip, without those it leaves as
    /// they were. `None` if it has no place for one of them: a chord moves whole or not at all.
    fn score_commands(&self, to: impl Fn(&Clip, &Note) -> Option<Note>) -> Option<Vec<Command>> {
        let mut commands = Vec::new();
        for (track, clip, sel) in self.score_edited() {
            let c = self.project().track(track)?.clip(clip)?;
            let mut notes = Vec::with_capacity(sel.len());
            for n in &sel {
                let made = to(c, n)?;
                if made != *n {
                    notes.push(made);
                }
            }
            if !notes.is_empty() {
                commands.push(Command::SetNotes { track, clip, notes });
            }
        }
        Some(commands)
    }

    /// Make a move of [`Self::score_commands`] in one undo step, and sound what moved, on
    /// every track it was selected on.
    fn score_move(&mut self, commands: Option<Vec<Command>>) {
        let commands = commands.unwrap_or_default();
        if commands.is_empty()
            || !self.exec(Command::Batch {
                label_key: "cmd.score.move".into(),
                commands,
            })
        {
            return;
        }
        self.score_hear();
    }

    /// Sound the selected notes, as [`heard`] picks them.
    fn score_hear(&mut self) {
        let mut moved = Vec::new();
        for (track, clip, notes) in self.score_groups() {
            let clip = self.project().track(track).and_then(|t| t.clip(clip));
            let at = clip.map_or(Ticks::ZERO, |c| c.start - c.offset);
            moved.extend(notes.iter().map(|n| (track, at + n.start, n.pitch)));
        }
        self.audition_together(&heard(&moved));
    }

    /// Begin to drag the selected notes by `at`, one of them.
    pub(crate) fn score_lift(&self, at: NoteAt) -> Option<Moving> {
        static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
        let n = NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let clip = self.project().track(at.track)?.clip(at.clip)?;
        Some(Moving {
            key: MergeKey::of(&("score-drag", n)),
            groups: self.score_edited(),
            lead: clip.note(at.note)?.pitch,
            semitones: 0,
            refused: false,
        })
    }

    /// Take the dragged notes where the one held stands `steps` of the staff from where it
    /// was: all by the same semitones, heard, in the drag's one undo step. Where one of them
    /// has no such note they stay at the last place that had.
    pub(crate) fn score_carry(&mut self, m: &mut Moving, steps: i32) {
        let key = self
            .project()
            .key
            .unwrap_or(cantus_core::Key::new(0, cantus_core::ScaleKind::Major));
        let to = match steps {
            0 => Some(m.lead),
            n => key.step(m.lead, n),
        };
        let Some(by) = to.map(|p| p as i32 - m.lead as i32) else {
            return;
        };
        let all = m.groups.iter().flat_map(|g| g.2.iter());
        let fits = |n: &Note| (0..128).contains(&(n.pitch as i32 + by));
        if by == m.semitones || m.refused || !all.clone().all(fits) {
            return;
        }
        let moved = |notes: &[Note]| -> Vec<Note> {
            let to = |n: &Note| Note {
                pitch: (n.pitch as i32 + by) as u8,
                ..n.clone()
            };
            notes.iter().map(to).collect()
        };
        let commands = m
            .groups
            .iter()
            .map(|(track, clip, notes)| Command::SetNotes {
                track: *track,
                clip: *clip,
                notes: moved(notes),
            });
        let command = Command::Batch {
            label_key: "cmd.score.move".into(),
            commands: commands.collect(),
        };
        if !self.exec_merging(command, m.key) {
            // Said once (a frozen track): not again at every step.
            m.refused = true;
            return;
        }
        m.semitones = by;
        self.score_hear();
    }

    /// The button is up: the move is one undo step, or none if the notes are back.
    pub(crate) fn score_drop(&mut self, m: Moving) {
        if m.semitones == 0 {
            self.score_put_back(m);
        } else {
            self.bus.end_gesture_if(m.key);
        }
    }

    /// The dragged notes back where they were, and no step left of it.
    pub(crate) fn score_put_back(&mut self, m: Moving) {
        if self.bus.merging(m.key) {
            self.bus.undo();
        }
    }

    /// Whether a note of `clip` moved from `from` to `to` stays on the score: in the window of
    /// that clip, or of another of its link group that the score shows too.
    fn score_keeps(&self, shown: &Shown, clip: &Clip, from: Ticks, to: Ticks) -> bool {
        if to < Ticks::ZERO {
            return false;
        }
        let on = |c: &Clip| shows(c, to) || !shows(c, from);
        let linked = || {
            let clips = self.project().tracks.iter();
            let mut clips = clips.flat_map(|t| t.clips.iter().map(move |c| (t, c)));
            clips.any(|(t, c)| c.link == clip.link && shown.holds(t, c) && shows(c, to))
        };
        on(clip) || (clip.link.is_some() && linked())
    }

    /// Move the selected notes a step on the staff (a degree of the song's key, or a
    /// semitone without one), or an octave.
    pub fn score_step(&mut self, steps: i32, octave: bool) {
        let key = self.project().key;
        let commands = self.score_commands(|_, n| {
            let by = |d: i32| u8::try_from(n.pitch as i32 + d).ok().filter(|p| *p < 128);
            let pitch = match (octave, key) {
                (true, _) => by(12 * steps),
                (false, Some(k)) => k.step(k.snap(n.pitch), steps).filter(|p| *p != n.pitch),
                (false, None) => by(steps),
            }?;
            Some(Note { pitch, ..n.clone() })
        });
        self.score_move(commands);
    }

    /// Move the selected notes by semitones.
    pub fn score_transpose(&mut self, semitones: i32) {
        let commands = self.score_commands(|_, n| {
            let p = u8::try_from(n.pitch as i32 + semitones).ok();
            let pitch = p.filter(|p| *p < 128)?;
            Some(Note { pitch, ..n.clone() })
        });
        self.score_move(commands);
    }

    /// Move the selected notes in time (negative: earlier). A note its clip shows stays where
    /// its clip shows it: one moved past an edge would vanish from the score.
    pub fn score_nudge(&mut self, delta: Ticks) {
        if delta == Ticks::ZERO {
            return;
        }
        let shown = self.score_shown();
        let commands = self.score_commands(|c, n| {
            let start = n.start + delta;
            self.score_keeps(&shown, c, n.start, start)
                .then(|| Note { start, ..n.clone() })
        });
        self.score_move(commands);
    }

    /// Bring the selected notes to the grid, each by its own clip's place on the timeline. One
    /// the grid would take out of what its clip shows stays where it is.
    pub fn score_quantize(&mut self) {
        let grid = self.piano_roll.grid;
        let shown = self.score_shown();
        let commands = self.score_commands(|c, n| {
            let from = c.start - c.offset;
            let start = crate::views::bars::snap_content(self.project(), n.start, grid, from);
            let kept = self.score_keeps(&shown, c, n.start, start);
            let start = if kept { start } else { n.start };
            Some(Note { start, ..n.clone() })
        });
        let commands = commands.unwrap_or_default();
        if !commands.is_empty() {
            self.exec(Command::Batch {
                label_key: "cmd.quantize".into(),
                commands,
            });
        }
    }

    /// Copy the selected notes right after themselves, all by the same time, and select the
    /// copies ([`CantusApp::duplicate_selection`] over every staff).
    pub fn score_duplicate(&mut self) {
        let sel = self.score_edited();
        let at = |t: &TrackId, c: &ClipId| {
            let clip = self.project().track(*t).and_then(|t| t.clip(*c));
            clip.map_or(Ticks::ZERO, |c| c.start - c.offset)
        };
        let ends = sel.iter().flat_map(|(t, c, notes)| {
            let from = at(t, c);
            notes.iter().map(move |n| (from + n.start, from + n.end()))
        });
        let Some((start, end)) = ends.reduce(|a, b| (a.0.min(b.0), a.1.max(b.1))) else {
            return;
        };
        let offset = self.copies_offset(start, end - start);
        let mut commands = Vec::new();
        let mut made = Vec::new();
        for (track, clip, notes) in sel {
            let (c, ids) = self.copies_after(track, clip, &notes, offset);
            commands.extend(c);
            made.extend(ids.into_iter().map(|note| NoteAt { track, clip, note }));
        }
        if self.exec(Command::Batch {
            label_key: "cmd.duplicate".into(),
            commands,
        }) {
            self.set_score_notes(made, None);
        }
    }

    /// Delete the selected notes, in one undo step.
    pub fn score_delete(&mut self) {
        let commands: Vec<Command> = self
            .score_edited()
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
