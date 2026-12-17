//! The notes of one track playing another (ADR 0191): the source's **feed**.
//!
//! A track whose notes another takes writes into its own feed what its instrument is told —
//! notes before and after its note effects, controllers, per-note expression, programs — each
//! with the absolute engine sample it happened at, where the song was, and where along the track
//! it was taken ([`NoteTap`]). A **follower** keeps a cursor into it. The plan runs it after its
//! source (`GraphPlan::track_source`), so in a parallel schedule the pass's feed is complete
//! before anyone reads it, and every entry is played on the sample the source played it.
//!
//! It is an outbox (`graph::notes`) with more in it, and the same rules: a ring in fixed
//! memory, written by one track while it runs — or by the control phase between passes — and
//! read by any number after. It is a part (ADR 0107): a track nothing follows has none.
//!
//! **Full.** What moves (controllers, expression) is refused first, then note-ons; the last
//! places are kept for note-offs, so a note started can always be let go. What is refused is
//! counted (`EngineStats::dropped_events`).

use crate::inst::{Controller, NoteExpression};
use crate::notefx::Msg;
use cantus_core::notes_from::{transposed, NoteTap, NotesFrom};

/// Entries a feed holds: one pass's, at the thickest — it is emptied after every pass.
pub const FEED: usize = 1024;
/// Places kept for note-offs alone, and for notes over everything that moves.
const FOR_OFFS: u64 = 256;
const FOR_NOTES: u64 = 512;

/// Where along the source an entry was taken, as a mask.
pub(crate) const WRITTEN: u8 = 1;
pub(crate) const PLAYED: u8 = 2;
pub(crate) const GENERATED: u8 = 4;
/// A track with no note effect on: what is written is what is played.
pub(crate) const BOTH: u8 = WRITTEN | PLAYED;

pub(crate) fn mask_of(tap: NoteTap) -> u8 {
    match tap {
        NoteTap::Written => WRITTEN,
        NoteTap::Played => PLAYED,
        NoteTap::Generated => GENERATED,
    }
}

/// What a source was told.
#[derive(Copy, Clone, Debug)]
pub(crate) enum What {
    /// A note's start or end, with its look-ahead (`InstrumentUnit::note_len`, ADR 0166) and
    /// its channel (a live MPE note's; 0 otherwise).
    Note {
        m: Msg,
        ahead: Option<(u32, Option<i32>)>,
        channel: u8,
    },
    Control(Controller, f32),
    /// A value for the sounding note `tag`.
    Expr {
        tag: u64,
        e: NoteExpression,
        v: f32,
    },
    Program(u8),
    /// Everything it holds is let go (a panic, note effects that start afresh).
    AllOff,
}

#[derive(Copy, Clone, Debug)]
pub(crate) struct Fed {
    /// The engine sample it happened at.
    pub at: u64,
    /// Where the song was, in ticks — a clip's note, its own tick; stopped, the engine's
    /// sample — as the note effects count (`notefx::Now`).
    pub pos: f64,
    /// The tick it is recorded at, and a kit's seeded hit draws from.
    pub tick: i64,
    /// Where along the source it was taken.
    pub taps: u8,
    /// The keyboard's, told between passes: heard where the player heard it, and its
    /// controllers are reported by themselves.
    pub live: bool,
    pub what: What,
}

/// One track's feed. See the module's docs.
#[derive(Clone, Debug)]
pub struct Feed {
    ring: Box<[Fed]>,
    /// The number of the next entry written.
    written: u64,
    /// The oldest entry kept.
    floor: u64,
    /// The taps somebody takes: the rest are not written.
    wants: u8,
}

impl Default for Feed {
    /// Allocates: never on the audio thread.
    fn default() -> Self {
        let none = Fed {
            at: 0,
            pos: 0.0,
            tick: 0,
            taps: 0,
            live: false,
            what: What::AllOff,
        };
        Feed {
            ring: vec![none; FEED].into_boxed_slice(),
            written: 0,
            floor: 0,
            wants: 0,
        }
    }
}

impl Feed {
    /// The taps its followers take.
    pub(crate) fn set_wants(&mut self, taps: u8) {
        self.wants = taps;
    }

    #[inline]
    pub(crate) fn wants(&self, taps: u8) -> bool {
        self.wants & taps != 0
    }

    /// Write one entry; `false` when there was no room for it.
    #[inline]
    pub(crate) fn push(&mut self, e: Fed) -> bool {
        if !self.wants(e.taps) {
            return true;
        }
        let kept = match e.what {
            What::Note { m, .. } if m.on => FOR_OFFS,
            What::Note { .. } | What::AllOff => 0,
            What::Control(..) | What::Expr { .. } | What::Program(_) => FOR_NOTES,
        };
        if self.written - self.floor >= FEED as u64 - kept {
            return false;
        }
        self.ring[(self.written % FEED as u64) as usize] = e;
        self.written += 1;
        true
    }

    /// The entry at `cursor` (moved up to the oldest kept), if one is written there.
    #[inline]
    pub(crate) fn get(&self, cursor: &mut u64) -> Option<Fed> {
        *cursor = (*cursor).max(self.floor);
        (*cursor < self.written).then(|| self.ring[(*cursor % FEED as u64) as usize])
    }

    /// The number of the next entry: where a new follower starts.
    pub(crate) fn written(&self) -> u64 {
        self.written
    }

    /// What happened before sample `now` is done with: every follower that runs has had it.
    pub(crate) fn trim(&mut self, now: u64) {
        while self.floor < self.written && self.ring[(self.floor % FEED as u64) as usize].at < now {
            self.floor += 1;
        }
    }

    /// Nothing on its way any more.
    pub(crate) fn clear(&mut self) {
        self.floor = self.written;
    }
}

/// A follower's side: the slot it takes from, how, and how far it has read.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(crate) struct Follow {
    pub source: usize,
    pub from: NotesFrom,
    pub cursor: u64,
}

impl Follow {
    /// `what` as the follower plays it: at its pitch — `None` when that leaves the keyboard —
    /// and as a voice of the follower's own.
    #[inline]
    pub(crate) fn takes(&self, e: &Fed) -> Option<What> {
        if e.taps & mask_of(self.from.tap) == 0 {
            return None;
        }
        Some(match e.what {
            What::Note {
                mut m,
                ahead,
                channel,
            } => {
                m.pitch = transposed(m.pitch, self.from.transpose)?;
                m.tag = fed_tag(m.tag);
                What::Note { m, ahead, channel }
            }
            What::Expr { tag, e, v } => What::Expr {
                tag: fed_tag(tag),
                e,
                v,
            },
            other => other,
        })
    }
}

/// A taken note's voice tag: never one of the follower's own notes', though both tracks may
/// hold the same linked clip. Bits 62 and 27 count the tracks it came through: above any
/// note's id (they count up from 1) both as a 64-bit tag and cut to the 31 bits a hosted
/// plug-in keeps, and clear of a clip copy's tags (`snapshot::voice_tag` sets bits 63 and 30).
#[inline]
pub(crate) fn fed_tag(tag: u64) -> u64 {
    tag.wrapping_add(1 << 62 | 1 << 27)
}

/// Notes and controllers a follower's slot remembers of what it took.
const HELD: usize = 32;

/// What a follower holds of what it took: the notes sounding and where each controller is —
/// what it lets go of when it takes them no more (their ends will not come), and what a take
/// that begins now begins with. Every track slot has one, so its parts stand side by side:
/// in pairs the padding was two fifths of it (ADR 0107).
#[derive(Copy, Clone, Debug)]
pub(crate) struct Taken {
    tags: [u64; HELD],
    pitches: [u8; HELD],
    held: u8,
    /// More notes than it remembers: everything is let go of then.
    over: bool,
    controls: [Controller; HELD],
    values: [f32; HELD],
    moved: u8,
}

impl Default for Taken {
    fn default() -> Self {
        Taken {
            tags: [0; HELD],
            pitches: [0; HELD],
            held: 0,
            over: false,
            controls: [Controller::PitchBend; HELD],
            values: [0.0; HELD],
            moved: 0,
        }
    }
}

impl Taken {
    #[inline]
    pub(crate) fn note(&mut self, m: &Msg) {
        let n = self.held as usize;
        if m.on {
            if n < HELD {
                (self.tags[n], self.pitches[n]) = (m.tag, m.pitch);
                self.held += 1;
            } else {
                self.over = true;
            }
        } else if let Some(i) =
            (0..n).find(|i| (self.tags[*i], self.pitches[*i]) == (m.tag, m.pitch))
        {
            (self.tags[i], self.pitches[i]) = (self.tags[n - 1], self.pitches[n - 1]);
            self.held -= 1;
        }
    }

    #[inline]
    pub(crate) fn control(&mut self, c: Controller, v: f32) {
        let n = self.moved as usize;
        if let Some(i) = self.controls[..n].iter().position(|x| *x == c) {
            self.values[i] = v;
        } else if n < HELD {
            (self.controls[n], self.values[n]) = (c, v);
            self.moved += 1;
        }
    }

    /// The notes sounding, `(tag, pitch)`; `None` when there were more than it remembers.
    pub(crate) fn notes(&self) -> Option<impl ExactSizeIterator<Item = (u64, u8)> + '_> {
        (!self.over).then(|| (0..self.held as usize).map(|i| (self.tags[i], self.pitches[i])))
    }

    /// Where each controller it was given is.
    pub(crate) fn controls(&self) -> impl ExactSizeIterator<Item = (Controller, f32)> + '_ {
        (0..self.moved as usize).map(|i| (self.controls[i], self.values[i]))
    }

    /// Every note was let go of.
    pub(crate) fn quiet(&mut self) {
        (self.held, self.over) = (0, false);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn note(on: bool, at: u64) -> Fed {
        let mut m = Msg::on(60, 100, 7);
        m.on = on;
        Fed {
            at,
            pos: 0.0,
            tick: 0,
            taps: BOTH,
            live: false,
            what: What::Note {
                m,
                ahead: None,
                channel: 0,
            },
        }
    }

    #[test]
    fn a_full_feed_refuses_what_moves_then_the_starts_and_never_an_end() {
        let mut f = Feed::default();
        f.set_wants(PLAYED);
        let bend = Fed {
            what: What::Control(Controller::PitchBend, 0.5),
            ..note(true, 0)
        };
        let moves = (0..FEED).filter(|_| f.push(bend)).count();
        assert_eq!(moves as u64, FEED as u64 - FOR_NOTES);
        let ons = (0..FEED).filter(|_| f.push(note(true, 1))).count();
        assert_eq!(ons as u64, FOR_NOTES - FOR_OFFS);
        let offs = (0..FEED).filter(|_| f.push(note(false, 2))).count();
        assert_eq!(offs as u64, FOR_OFFS);
        // Trimmed, it has room again and a late reader starts at what is kept.
        f.trim(2);
        let mut c = 0;
        assert_eq!(f.get(&mut c).map(|e| e.at), Some(2));
        assert!(f.push(note(true, 3)));
        f.clear();
        assert!(f.get(&mut c).is_none());
        assert_eq!(c, f.written());
    }

    #[test]
    fn what_is_held_is_remembered_until_there_is_too_much() {
        let mut t = Taken::default();
        let m = |on: bool, tag: u64| {
            let mut m = Msg::on(60, 100, tag);
            m.on = on;
            m
        };
        for k in 0..HELD as u64 {
            t.note(&m(true, k));
        }
        t.note(&m(false, 3));
        assert_eq!(t.notes().map(|n| n.len()), Some(HELD - 1));
        assert!(t.notes().unwrap().all(|n| n.0 != 3));
        t.note(&m(true, 100));
        t.note(&m(true, 101));
        assert!(t.notes().is_none(), "one too many");
        t.quiet();
        assert_eq!(t.notes().map(|n| n.len()), Some(0));
        t.control(Controller::PitchBend, 1.0);
        t.control(Controller::PitchBend, 0.5);
        let controls: Vec<_> = t.controls().collect();
        assert_eq!(controls, [(Controller::PitchBend, 0.5)]);
        // Each of the 256 slots has one, whether it follows or not (ADR 0107).
        let size = std::mem::size_of::<Taken>();
        assert!(size <= 496, "what a follower holds is {size} B");
    }

    #[test]
    fn only_the_taps_taken_are_written() {
        let mut f = Feed::default();
        assert!(f.push(note(true, 0)));
        assert_eq!(f.written(), 0);
        f.set_wants(GENERATED);
        assert!(f.push(note(true, 0)));
        assert_eq!(f.written(), 0);
        f.set_wants(WRITTEN);
        assert!(f.push(note(true, 0)));
        assert_eq!(f.written(), 1);
    }

    #[test]
    fn a_taken_voice_is_never_one_of_the_followers_own() {
        for id in [1u64, 2, 1 << 26] {
            let (one, two) = (fed_tag(id), fed_tag(fed_tag(id)));
            assert_ne!(one, id);
            assert_ne!(two, id);
            assert_ne!(one, two);
            assert_ne!(one & 0x7FFF_FFFF, id);
            assert_eq!(one >> 63, 0);
        }
    }
}
