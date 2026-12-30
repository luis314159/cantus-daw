//! r51:conductor — reading MusicXML's `<slur>`: every note under one after its first is
//! played joined to the note before it, which is Cantus's Legato technique (and what
//! `layout::slurs` draws a slur from).
//!
//! What a slur says that Legato cannot is lost, never misread: a slur inside a longer one
//! (a phrase mark over the bowing) and two slurs that meet on a note come back as one.

use crate::musicxml_in::InNote;
use cantus_core::play_profile::{tech, Group, NoteTech, Tech};

/// A voice as a file numbers it, and the staff it is on. The number alone does not say whose
/// line a note is in: some programs count from 1 on every staff of a part (Sibelius 7:
/// `tests/outside/testVoiceMapper2.xml`), others keep one number for a line that crosses.
type Voice = (u32, u32);

/// One end of a slur: when, and in which voice.
#[derive(Copy, Clone, Debug, PartialEq)]
struct End {
    at: i64,
    voice: Voice,
    /// The end is a grace note, which sounds before the note written at the same tick.
    grace: bool,
}

/// A part's slurs as they are read, and the voice of each note it made.
#[derive(Default)]
pub(crate) struct Slurs {
    /// Starts and stops still waiting for their other end, by the slur's number. A stop can
    /// come first in the file: the voices of a bar are written one after another, and a slur
    /// may go from the second to the first.
    starts: Vec<(u8, End)>,
    stops: Vec<(u8, End)>,
    pairs: Vec<(End, End)>,
    voices: Vec<Voice>,
}

fn voice_of(note: roxmltree::Node) -> Voice {
    let number = |name: &str| {
        note.children()
            .find(|c| c.has_tag_name(name))
            .and_then(|c| c.text())
            .and_then(|t| t.trim().parse().ok())
            .unwrap_or(1)
    };
    (number("voice"), number("staff"))
}

impl Slurs {
    /// The slur ends on `note`, which sounds at `at`. The stops first: a note can end one
    /// slur and start the next with the same number, in either order.
    pub(crate) fn marks(&mut self, note: roxmltree::Node, at: i64, grace: bool) {
        let ends: Vec<(&str, u8)> = note
            .children()
            .filter(|c| c.has_tag_name("notations"))
            .flat_map(|c| c.children())
            .filter(|c| c.has_tag_name("slur"))
            .filter_map(|c| {
                let n = c.attribute("number").and_then(|n| n.parse().ok());
                Some((c.attribute("type")?, n.unwrap_or(1)))
            })
            .collect();
        if ends.is_empty() {
            return;
        }
        let end = End {
            at,
            voice: voice_of(note),
            grace,
        };
        for (_, n) in ends.iter().filter(|e| e.0 == "stop") {
            match self.starts.iter().rposition(|(k, _)| k == n) {
                Some(i) => {
                    let start = self.starts.remove(i).1;
                    self.pairs.push((start, end));
                }
                None => self.stops.push((*n, end)),
            }
        }
        for (_, n) in ends.iter().filter(|e| e.0 == "start") {
            match self.stops.iter().position(|(k, s)| k == n && s.at > at) {
                Some(i) => {
                    let stop = self.stops.remove(i).1;
                    self.pairs.push((end, stop));
                }
                None => {
                    // A start nothing stopped is replaced by the next of its number.
                    self.starts.retain(|(k, _)| k != n);
                    self.starts.push((*n, end));
                }
            }
        }
    }

    /// A note was made from `note`.
    pub(crate) fn voice(&mut self, note: roxmltree::Node) {
        self.voices.push(voice_of(note));
    }

    /// Give the notes under each slur the Legato technique — except one that already says how
    /// it is struck (a staccato under a slur is a portato) or joined (a hammer-on). `notes`
    /// are in the order they were made.
    pub(crate) fn write_into(&self, notes: &mut [InNote]) {
        for (from, to) in &self.pairs {
            // When the slur's own line sounds: a note of its voice on another staff is in it
            // only where it does not (the line crossed over); with it, it is another line of
            // the same number.
            let line: Vec<(i64, i64)> = notes
                .iter()
                .zip(&self.voices)
                .filter(|(n, v)| **v == from.voice && n.start >= from.at && n.start < to.at)
                .map(|(n, _)| (n.start, n.start + n.len))
                .collect();
            for (n, voice) in notes.iter_mut().zip(&self.voices) {
                let last = n.start == to.at && *voice == to.voice && !to.grace;
                let crossed = || {
                    voice.0 == from.voice.0
                        && !line
                            .iter()
                            .any(|(a, b)| *a < n.start + n.len && n.start < *b)
                };
                let under = n.start < to.at && (*voice == from.voice || crossed());
                if n.start <= from.at || !(last || under) {
                    continue;
                }
                let t = n.tech.unwrap_or(NoteTech::EMPTY);
                if t.get(Group::Stroke).is_none() && t.get(Group::Connect).is_none() {
                    n.tech = Some(t.with(Tech::of(tech::LEGATO)));
                }
            }
        }
    }
}
