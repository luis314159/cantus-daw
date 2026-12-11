//! r48:motor — the notes a track's **chances** leave out (ADR 0188): whether an event
//! plays in the pass of the loop being played, and the notes whose note-on did not, so that
//! nothing else of theirs — a note-off, an expression, a cut — goes to the instrument.
//!
//! The draw is a pure function (`StepPlay::plays`); the list is what keeps a note whole when
//! it is edited while it would have sounded (its chance raised, its note-off moved). Fixed
//! size, on the audio thread; a track with no chance reads one `Option` per event.

use cantus_core::NoteEvent;

/// Notes left out at one time a track remembers; past them a note-off asks the draw again.
const ROOM: usize = 64;

#[derive(Copy, Clone, Debug)]
pub struct LeftOut {
    tags: [u64; ROOM],
    n: usize,
    /// One found no room.
    over: bool,
}

impl Default for LeftOut {
    fn default() -> Self {
        LeftOut {
            tags: [0; ROOM],
            n: 0,
            over: false,
        }
    }
}

impl LeftOut {
    /// Every note let go (a stop, a seek, a wrap).
    pub fn clear(&mut self) {
        self.n = 0;
        self.over = false;
    }

    /// Whether the note tagged `tag` was left out and has not ended.
    #[inline]
    pub fn holds(&self, tag: u64) -> bool {
        self.n > 0 && self.tags[..self.n].contains(&tag)
    }

    /// [`Self::holds`], and it has ended now.
    pub fn take(&mut self, tag: u64) -> bool {
        let Some(i) = self.tags[..self.n].iter().position(|t| *t == tag) else {
            return false;
        };
        self.n -= 1;
        self.tags[i] = self.tags[self.n];
        true
    }

    /// Whether `ev` plays in pass `pass`; call once per event, in order.
    #[inline]
    pub fn plays(&mut self, ev: &NoteEvent, pass: u32) -> bool {
        if self.n == 0 && ev.step.is_none() {
            return true;
        }
        self.judge(ev, pass)
    }

    fn judge(&mut self, ev: &NoteEvent, pass: u32) -> bool {
        let left = self.take(ev.note.0);
        let plays = ev.step.is_none_or(|s| s.plays(pass));
        if !ev.is_on() {
            return !left && (plays || !self.over);
        }
        if !plays {
            if self.n < ROOM {
                self.tags[self.n] = ev.note.0;
                self.n += 1;
            } else {
                self.over = true;
            }
        }
        plays
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_core::note_step::StepPlay;
    use cantus_core::{NoteId, Ticks};

    fn ev(id: u64, on: bool, chance: u8) -> NoteEvent {
        NoteEvent {
            tick: Ticks(0),
            pitch: 60,
            velocity: if on { 100 } else { 0 },
            note: NoteId(id),
            ordinal: 0,
            release: 0,
            tech: None,
            step: (chance < 100).then_some(StepPlay {
                chance,
                pan: 0,
                fine: 0,
                dice: id,
            }),
        }
    }

    #[test]
    fn a_note_left_out_is_left_out_whole_whatever_it_becomes() {
        let mut l = LeftOut::default();
        assert!(l.plays(&ev(1, true, 100), 0) && l.plays(&ev(1, false, 100), 0));
        assert!(!l.plays(&ev(2, true, 0), 0));
        assert!(l.holds(2));
        // Its chance raised to 100 before its note-off.
        assert!(!l.plays(&ev(2, false, 100), 0));
        assert!(!l.holds(2));
        // A note that sounds keeps its note-off, its chance lowered meanwhile.
        assert!(l.plays(&ev(3, true, 100), 0));
        assert!(l.plays(&ev(3, false, 0), 0));
        // Cut by an edit: once.
        assert!(!l.plays(&ev(4, true, 0), 0));
        assert!(l.take(4) && !l.take(4));
        // A stop lets go of every one.
        assert!(!l.plays(&ev(5, true, 0), 0));
        l.clear();
        assert!(!l.holds(5));
    }

    #[test]
    fn more_than_it_can_remember_are_drawn_again() {
        let mut l = LeftOut::default();
        for id in 0..200 {
            assert!(!l.plays(&ev(id, true, 0), 3));
        }
        for id in 0..200 {
            assert!(!l.plays(&ev(id, false, 0), 3));
        }
    }
}
