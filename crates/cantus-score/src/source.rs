//! Where a part's notes come from: a clip (its window and repeats, as it plays) or a
//! whole track (its playing lane's note clips, as the arrangement plays them).

use crate::build::PartSource;
use crate::read::SourceNote;
use cantus_core::model::{Clip, Track};
use cantus_core::time::Ticks;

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
