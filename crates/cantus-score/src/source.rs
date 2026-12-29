//! Where a part's notes come from: a clip (its window and repeats, as it plays) or a
//! whole track (its playing lane's note clips, as the arrangement plays them).

use crate::build::PartSource;
use crate::read::SourceNote;
use cantus_core::model::{Clip, ClipId, LinkId, NoteId, Track, TrackId};
use cantus_core::time::Ticks;
use std::collections::HashMap;

/// The notes a clip shows on the timeline: every repetition inside its window, each cut
/// at the window's end. Muted notes are left out unless `muted` says keep them.
pub fn clip_notes(clip: &Clip, muted: bool) -> Vec<SourceNote> {
    if clip.audio.is_some() || clip.automation.is_some() {
        return Vec::new();
    }
    let end = clip.end().0;
    let mut out = Vec::with_capacity(clip.notes.len());
    let mut at: Vec<Ticks> = Vec::new();
    for n in &clip.notes {
        if n.muted && !muted {
            continue;
        }
        clip.timeline_positions(n.start, &mut at);
        for t in &at {
            let len = n.length.0.min(end - t.0);
            if len > 0 {
                out.push(SourceNote {
                    id: n.id.0,
                    start: t.0,
                    len,
                    pitch: n.pitch,
                    velocity: n.velocity,
                });
            }
        }
    }
    out.sort_by_key(|n| (n.start, n.pitch, n.id));
    out
}

/// The notes a track plays: the note clips of its playing lane that are not muted.
pub fn track_notes(track: &Track) -> Vec<SourceNote> {
    let mut out: Vec<SourceNote> = track
        .clips
        .iter()
        .filter(|c| c.lane == 0 && !c.muted)
        .flat_map(|c| clip_notes(c, false))
        .collect();
    out.sort_by_key(|n| (n.start, n.pitch, n.id));
    out
}

/// A track's part.
pub fn track_part(track: &Track) -> PartSource {
    PartSource {
        name: track.name.clone(),
        notes: track_notes(track),
        settings: score_settings(track),
        techs: techs(track.clips.iter()), // r45:roll-views
    }
}

/// r45:roll-views — the notes' techniques of these clips, by id.
pub fn techs<'a>(clips: impl Iterator<Item = &'a Clip>) -> crate::build::Techs {
    clips
        .flat_map(|c| c.notes.iter())
        .filter_map(|n| n.tech.map(|t| (n.id.0, t)))
        .collect()
}

/// r45:roll-views — the track's settings, with the tuning a plucked string's tablature
/// takes when it names none (ADR 0172).
pub fn score_settings(track: &Track) -> cantus_core::notation::ScoreSettings {
    let mut s = track.score.clone();
    if s.tab.is_none() {
        let p = cantus_core::play_profile_inst::profile_of(
            &track.instrument,
            track.tech_map.as_deref(),
        );
        if p.family == cantus_core::play_profile_inst::Family::Plucked {
            s.tab = Some(p.default_tuning()); // r45 fix-engine (B-M2): the instrument's own
        }
    }
    // A fretted part reads on one staff, a guitar's treble clef an octave down and a bass's
    // bass clef an octave down (Gould, *Behind Bars*, p. 375), unless its settings say.
    use cantus_core::notation::{ClefChoice, StaffChoice};
    if let Some(t) = &s.tab {
        if s.staves == StaffChoice::Auto && s.clef == ClefChoice::Auto {
            s.staves = StaffChoice::Single;
            s.clef = if t.open.iter().min().is_some_and(|k| *k < 33) {
                ClefChoice::Bass8vb
            } else {
                ClefChoice::Treble8vb
            };
        }
    }
    s
}

/// A clip's part, written with its track's settings (a muted clip is still shown: it is
/// the one asked for).
pub fn clip_part(track: &Track, clip: &Clip) -> PartSource {
    PartSource {
        name: track.name.clone(),
        notes: clip_notes(clip, false),
        settings: score_settings(track),
        techs: techs(std::iter::once(clip)), // r45:roll-views
    }
}

/// r51:conductor — where a drawn note is in the project.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Place {
    pub track: TrackId,
    pub clip: ClipId,
    pub note: NoteId,
    /// The clip's link group: an edit of its note reaches every member.
    pub link: Option<LinkId>,
}

/// r51:conductor — the names a score's notes are drawn under, and the note each one is.
///
/// A note's id is not enough: the two halves of a split clip hold the same ids, and so do a
/// linked copy and one made unique, on its own track or another. Each is drawn in a place of
/// its own, with its own track's sound and its own window, and a click on one must not land
/// on the other. So a note is drawn under its id unless another clip's took it first; then
/// under a name of its clip's, the same after every edit. [`Names::drawn`] gives every place
/// of a linked note.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Names {
    places: HashMap<u64, Place>,
    linked: HashMap<LinkId, Vec<ClipId>>,
}

impl Names {
    fn own(clip: ClipId, note: NoteId) -> u64 {
        1 << 63 | (clip.0 & 0x7FFF_FFFF) << 32 | (note.0 & 0xFFFF_FFFF)
    }

    /// The note drawn as `id`.
    pub fn place(&self, id: u64) -> Option<Place> {
        self.places.get(&id).copied()
    }

    /// What a note of `clip` is drawn as, if it is.
    pub fn id(&self, clip: ClipId, note: NoteId) -> Option<u64> {
        [note.0, Names::own(clip, note)]
            .into_iter()
            .find(|id| self.places.get(id).is_some_and(|p| p.clip == clip))
    }

    /// All a note of `clip` (of the link group `link`) is drawn as: there, and in every
    /// linked clip of the picture.
    pub fn drawn(
        &self,
        clip: ClipId,
        link: Option<LinkId>,
        note: NoteId,
    ) -> impl Iterator<Item = u64> + '_ {
        let members = link.and_then(|l| self.linked.get(&l));
        let others = members.into_iter().flatten().copied();
        std::iter::once(clip)
            .chain(others.filter(move |c| *c != clip))
            .filter_map(move |c| self.id(c, note))
    }

    /// Name a note of `clip`, new or met before (a repeat).
    fn name(&mut self, track: TrackId, clip: &Clip, note: NoteId) -> u64 {
        if let Some(id) = self.id(clip.id, note) {
            return id;
        }
        let id = if self.places.contains_key(&note.0) {
            Names::own(clip.id, note)
        } else {
            note.0
        };
        self.places.insert(
            id,
            Place {
                track,
                clip: clip.id,
                note,
                link: clip.link,
            },
        );
        id
    }

    fn part<'a>(&mut self, track: &Track, clips: impl Iterator<Item = &'a Clip>) -> PartSource {
        let mut out = PartSource {
            name: track.name.clone(),
            notes: Vec::new(),
            settings: score_settings(track),
            techs: Default::default(),
        };
        for c in clips {
            if let Some(l) = c.link {
                self.linked.entry(l).or_default().push(c.id);
            }
            let techs = techs(std::iter::once(c));
            for mut n in clip_notes(c, false) {
                let note = NoteId(n.id);
                n.id = self.name(track.id, c, note);
                if let Some(t) = techs.get(&note.0) {
                    out.techs.insert(n.id, *t);
                }
                out.notes.push(n);
            }
        }
        out.notes.sort_by_key(|n| (n.start, n.pitch, n.id));
        out
    }

    /// [`track_part`], its notes named.
    pub fn track_part(&mut self, track: &Track) -> PartSource {
        let playing = track.clips.iter().filter(|c| c.lane == 0 && !c.muted);
        self.part(track, playing)
    }

    /// [`clip_part`], its notes named.
    pub fn clip_part(&mut self, track: &Track, clip: &Clip) -> PartSource {
        self.part(track, std::iter::once(clip))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_core::Project;

    /// Two tracks: a clip split in two on the first, and on the second a linked copy of
    /// another clip and a copy made unique.
    fn song() -> Project {
        let mut p = Project::new("Names");
        let mut a = p.make_track("A");
        let mut b = p.make_track("B");
        let mut whole = p.make_clip("Whole", Ticks(0), Ticks(4 * 960));
        for i in 0..4 {
            let n = p.make_note(Ticks(i * 960), Ticks(960), 60 + i as u8, 90);
            whole.notes.push(n);
        }
        let mut left = whole.clone();
        left.length = Ticks(2 * 960);
        let mut right = whole.clone();
        right.id = ClipId(p.alloc_id());
        right.start = Ticks(2 * 960);
        right.offset = Ticks(2 * 960);
        right.length = Ticks(2 * 960);
        let mut linked = p.make_clip("Linked", Ticks(4 * 960), Ticks(960));
        let n = p.make_note(Ticks(0), Ticks(960), 72, 90);
        linked.notes.push(n);
        linked.link = Some(LinkId(p.alloc_id()));
        let mut sibling = linked.clone();
        sibling.id = ClipId(p.alloc_id());
        let mut unique = linked.clone();
        unique.id = ClipId(p.alloc_id());
        unique.start = Ticks(5 * 960);
        unique.link = None;
        a.clips = vec![left, right, linked];
        b.clips = vec![sibling, unique];
        p.tracks = vec![a, b];
        p
    }

    #[test]
    fn each_note_is_drawn_under_a_name_of_its_own() {
        let p = song();
        let mut names = Names::default();
        let parts: Vec<PartSource> = p.tracks.iter().map(|t| names.track_part(t)).collect();
        let (a, b) = (&p.tracks[0], &p.tracks[1]);
        // The halves show two notes each, so no id is met twice there.
        let shown: Vec<(u64, u8)> = parts[0].notes.iter().map(|n| (n.id, n.pitch)).collect();
        let ids: Vec<u64> = a.clips[0].notes.iter().map(|n| n.id.0).collect();
        assert_eq!(
            shown[..4],
            [(ids[0], 60), (ids[1], 61), (ids[2], 62), (ids[3], 63)]
        );
        assert_eq!(names.place(ids[1]).unwrap().clip, a.clips[0].id);
        assert_eq!(names.place(ids[2]).unwrap().clip, a.clips[1].id);
        // The linked copy and the one made unique each have a name, and lead to themselves.
        let n = a.clips[2].notes[0].id;
        assert_eq!(parts[0].notes[4].id, n.0);
        let (copy, own) = (parts[1].notes[0].id, parts[1].notes[1].id);
        assert!(copy != n.0 && own != n.0 && copy != own);
        for (id, t, c) in [(n.0, a, 2), (copy, b, 0), (own, b, 1)] {
            let p = names.place(id).unwrap();
            assert_eq!((p.track, p.clip, p.note), (t.id, t.clips[c].id, n));
            assert_eq!(names.id(t.clips[c].id, n), Some(id));
        }
        // A linked note is drawn in all its places, from whichever it is asked; the unique
        // one in its own.
        let drawn = |c: &Clip| {
            let mut v: Vec<u64> = names.drawn(c.id, c.link, n).collect();
            v.sort_unstable();
            v
        };
        assert_eq!(drawn(&a.clips[2]), [n.0, copy]);
        assert_eq!(drawn(&b.clips[0]), [n.0, copy]);
        assert_eq!(drawn(&b.clips[1]), [own]);
        assert_eq!(names.id(a.clips[0].id, NoteId(ids[2])), None, "hidden");
        assert_eq!(names.place(u64::MAX), None);
    }

    /// Linked clips C and D whose notes keep the ids of an unlinked A (a copy linked after it
    /// was made): each is one name, and C and D light up together, never A.
    #[test]
    fn linked_clips_sharing_ids_with_another_stay_a_pair() {
        let mut p = song();
        let n = p.tracks[0].clips[2].notes[0].id;
        p.tracks[0].clips[2].link = None;
        let link = Some(LinkId(p.alloc_id()));
        for c in &mut p.tracks[1].clips {
            c.link = link;
        }
        let mut names = Names::default();
        for t in &p.tracks {
            names.track_part(t);
        }
        let [c, d] = &p.tracks[1].clips[..] else {
            panic!()
        };
        let pair: std::collections::HashSet<u64> = names.drawn(c.id, link, n).collect();
        assert_eq!(pair.len(), 2);
        assert_eq!(pair, names.drawn(d.id, link, n).collect());
        let a = names.id(p.tracks[0].clips[2].id, n).unwrap();
        assert!(!pair.contains(&a));
    }

    /// Where every id is one note's, the part is the one `track_part` gives.
    #[test]
    fn a_plain_track_keeps_its_ids() {
        let mut p = song();
        p.tracks[0].clips.truncate(1);
        let t = &p.tracks[0];
        assert_eq!(Names::default().track_part(t), track_part(t));
        let c = &t.clips[0];
        assert_eq!(Names::default().clip_part(t, c), clip_part(t, c));
    }
}
