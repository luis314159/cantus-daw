//! Chord names on clips (round 48, ADR 0189; the desk's idea B6): what a note clip's
//! chords are, written where each begins — on a line of their own over its notes from rows
//! of 56 points, in its strip after its name where a row is lower. Only while every chord
//! has 28 points to stand in; nearer together they would be a texture, and the song's key
//! stands for them. *Chord names on clips* (Settings ▸ Appearance) says when.
//!
//! `cantus_core::chord_name` reads the chords; here they are read once a clip, again when
//! the clip's notes, the song's key or the notes' names change — not a frame, nor for an
//! edit of another clip — and drawn.

use super::calm::clip::Inks;
use super::look::{ArrangeLook, ChordNames};
use super::slate::{say, width, W};
use super::TimelineGeometry;
use crate::kit::color::{ensure_contrast, mix};
use crate::kit::{Brush, Style};
use crate::note_names::{self, NoteNames};
use crate::views::ticks_to_beats;
use cantus_core::scale::{Key, ScaleKind};
use cantus_core::{Clip, ClipId, ClipWindow, Ticks};
use egui::{pos2, Align2, Color32, Rect};
use std::collections::hash_map::DefaultHasher;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};

/// The room a chord's name needs, in points.
pub const ROOM: f32 = 28.0;
/// The rows that have a line of their own for them.
const TALL_ROW: f32 = 56.0;
/// That line's height.
pub const LINE: f32 = 13.0;
/// The letters' size.
const SIZE: f32 = 10.0;

/// Where a clip's chords are written.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// Over its notes, under its strip.
    Line,
    /// In its strip, after its name.
    Strip,
}

/// Where the rows of `height` points write them under the choice `look`.
pub fn place(look: ArrangeLook, height: f32) -> Option<Place> {
    match (look.chords, height >= TALL_ROW - 0.5) {
        (ChordNames::Off, _) | (ChordNames::Tall, false) => None,
        (_, true) => Some(Place::Line),
        // (A row under 36 points has no strip.)
        (ChordNames::Always, false) => (height >= 38.0).then_some(Place::Strip),
    }
}

/// One clip's chords, as the user names notes.
#[derive(Debug, Default)]
struct Read {
    rev: u64,
    hash: u64,
    with: NoteNames,
    names: Vec<(Ticks, String)>,
}

/// The chords of the clips that were drawn.
#[derive(Debug, Default)]
pub struct Chords {
    clips: HashMap<ClipId, Read>,
    key: Option<(Key, NoteNames)>,
    key_words: String,
    at: Vec<(f32, f32, usize)>,
    /// How many clips were read (the tests: nothing at rest).
    pub read: usize,
}

/// What of a clip's chords is drawn at a zoom.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Plan {
    Names,
    Key,
}

impl Chords {
    /// `clip`'s chords read, if they were not since the project's revision `rev`, and what
    /// of them a beat `px` points wide leaves room for. `None`: it has none, or no room.
    pub fn plan(
        &mut self,
        clip: &Clip,
        shown: &ClipWindow,
        px: f32,
        (rev, key): (u64, Option<Key>),
    ) -> Option<Plan> {
        let names = note_names::current();
        if self.clips.len() > 4096 {
            self.clips.clear();
        }
        let r = self.clips.entry(clip.id).or_default();
        if r.rev != rev || r.with != names || r.hash == 0 {
            (r.rev, r.with) = (rev, names);
            let hash = hash(clip, key, names);
            if r.hash != hash {
                r.hash = hash;
                self.read += 1;
                r.names = cantus_core::chord_name::of_notes(&clip.notes, key)
                    .into_iter()
                    .map(|c| (c.at, named(&c.symbol)))
                    .collect();
            }
        }
        if r.names.is_empty() {
            return None;
        }
        // The chords it plays; the gaps between them decide.
        let end = shown.offset + shown.period().unwrap_or(shown.length);
        let heard = |t: Ticks| t >= shown.offset && t < end;
        let mut near = i64::MAX;
        for w in r.names.windows(2) {
            if heard(w[0].0) && heard(w[1].0) {
                near = near.min((w[1].0 - w[0].0).0);
            }
        }
        if near as f32 / cantus_core::PPQ as f32 * px >= ROOM {
            return Some(Plan::Names);
        }
        let key = key?;
        if self.key != Some((key, names)) {
            self.key = Some((key, names));
            self.key_words = key_words(key);
        }
        Some(Plan::Key)
    }

    /// Paint what [`Self::plan`] said in `line`, the part of it on screen between `left`
    /// and `right`.
    #[allow(clippy::too_many_arguments)]
    pub fn paint(
        &mut self,
        b: &mut Brush,
        geo: &TimelineGeometry,
        clip: &Clip,
        shown: &ClipWindow,
        plan: Plan,
        line: Rect,
        (left, right): (f32, f32),
        ink: Color32,
        s: &Style,
    ) {
        let k = s.k;
        let put = |b: &mut Brush, words: &str, x: f32, z: f32| -> bool {
            let w = width(b.ctx(), words, W::SemiBold, SIZE, s);
            if x + w > z {
                return false;
            }
            let r = Rect::from_min_max(pos2(x, line.top()), pos2(x + w + k, line.bottom()));
            let l = Align2::LEFT_CENTER;
            say(b, r, words, W::SemiBold, SIZE, ink, l, s).is_some()
        };
        if plan == Plan::Key {
            put(b, &self.key_words, left + 5.0 * k, right);
            return;
        }
        let Some(r) = self.clips.get(&clip.id) else {
            return;
        };
        let at = &mut self.at;
        at.clear();
        let period = shown.period().unwrap_or(shown.length);
        if period <= Ticks::ZERO {
            return;
        }
        // Each time round, the chords it plays (a note before its window is not heard).
        let first = r.names.partition_point(|n| n.0 < shown.offset);
        let last = r.names.partition_point(|n| n.0 < shown.offset + period);
        let x_of = |t: Ticks| geo.x(ticks_to_beats(shown.start + t));
        let mut round = Ticks::ZERO;
        while round < shown.length && x_of(round) < right {
            let end = (round + period).min(shown.length);
            if x_of(end) > left {
                for i in first..last {
                    let from = round + (r.names[i].0 - shown.offset);
                    let to = match r.names.get(i + 1).filter(|_| i + 1 < last) {
                        Some(n) => (round + (n.0 - shown.offset)).min(end),
                        None => end,
                    };
                    if from >= to {
                        continue;
                    }
                    let x = x_of(from).max(left) + 5.0 * k;
                    let z = x_of(to).min(right) - 2.0 * k;
                    if z - x >= (ROOM - 7.0) * k {
                        at.push((x, z, i));
                    }
                }
            }
            round += period;
        }
        for (x, z, i) in at.iter().copied() {
            let words = r.names[i].1.as_str();
            if !put(b, words, x, z) {
                // Short of room: the chord without its bass.
                if let Some((chord, _)) = bass(words) {
                    put(b, chord, x, z);
                }
            }
        }
    }
}

/// The ink of a chord's name over a clip's body, or in its strip: quieter than the clip's
/// name, and legible.
pub fn ink(place: Place, c: &Inks, s: &Style) -> Color32 {
    match place {
        Place::Line => ensure_contrast(mix(c.body, s.t.text, 0.62), c.body, 4.5),
        Place::Strip => ensure_contrast(mix(c.name, c.ink, 0.78), c.name, 4.5),
    }
}

/// Three chords for a Settings tile, in `line`, over the sample's notes that start at `x`.
pub fn sample(b: &mut Brush, line: Rect, x: f32, ink: Color32, s: &Style) {
    let k = s.k;
    for (i, chord) in ["Am", "F", "C"].into_iter().enumerate() {
        let words = note_names::spelled(chord);
        let at = line.left().max(x + 36.0 * k * i as f32) + 5.0 * k;
        let next = x + 36.0 * k * (i + 1) as f32;
        let w = width(b.ctx(), &words, W::SemiBold, SIZE, s);
        if at + w > next.min(line.right()) {
            continue;
        }
        let r = Rect::from_min_max(pos2(at, line.top()), pos2(at + w + k, line.bottom()));
        let l = Align2::LEFT_CENTER;
        let _ = say(b, r, &words, W::SemiBold, SIZE, ink, l, s);
    }
}

fn hash(clip: &Clip, key: Option<Key>, names: NoteNames) -> u64 {
    let mut h = DefaultHasher::new();
    for n in &clip.notes {
        (n.start.0, n.length.0, n.pitch, n.muted).hash(&mut h);
    }
    (key, names as u8).hash(&mut h);
    h.finish().max(1)
}

/// A chord's symbol split at its bass: `Am7/G` is `Am7` and `G`; `C6/9` has none.
fn bass(symbol: &str) -> Option<(&str, &str)> {
    let (chord, bass) = symbol.rsplit_once('/')?;
    let note = bass.chars().next()?;
    (note.is_alphabetic() && !chord.is_empty()).then_some((chord, bass))
}

/// A chord's symbol as the user names notes: its root and its bass.
fn named(symbol: &str) -> String {
    match bass(symbol) {
        Some((chord, b)) => format!("{}/{}", note_names::spelled(chord), note_names::spelled(b)),
        None => note_names::spelled(symbol),
    }
}

/// The song's key in as few letters as say it: `C`, `Am`; with Do Re Mi, `Do`, `La m`; in
/// any other scale its name.
fn key_words(key: Key) -> String {
    let root = note_names::key_class(i32::from(key.root));
    match key.scale {
        ScaleKind::Major => root.to_string(),
        ScaleKind::Minor | ScaleKind::HarmonicMinor | ScaleKind::MelodicMinor => {
            let gap = if note_names::solfege() { " " } else { "" };
            format!("{root}{gap}m")
        }
        _ => crate::notefx_ui::key_name(Some(key)),
    }
}

#[cfg(test)]
#[path = "arrangement_chords_tests.rs"]
mod tests;
