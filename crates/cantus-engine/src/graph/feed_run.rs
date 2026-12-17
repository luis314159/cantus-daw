//! A track's notes on their way out, and the notes it takes (ADR 0191): what a track node — and
//! the control phase between passes — does with the feeds of `graph::feed`.
//!
//! [`Ears`] is who hears a track besides its instrument: the inserts that hear its notes (its
//! outbox, ADR 0022) and the tracks that take them (its feed). Everything a source is told goes
//! through it once, at the place it is told.
//!
//! [`take`] is the other side: a follower plays every entry of its source's feed due at a
//! sample, before its own events there, through its own note effects, and hands each on to who
//! hears it in turn. [`next`] says where its segment must end for the one after.

use super::exec::Nodes;
use super::track::{fx_step, TrackSlot};
use crate::graph::feed::{Fed, Feed, What, BOTH, PLAYED, WRITTEN};
use crate::graph::notes::Outbox;
use crate::inst::Controller;
use crate::notefx::{play, Msg};
use crate::transport::Transport;
use cantus_core::TrackSnapshot;
use cantus_rt::cell::ShareMut;

/// Who hears a track besides its instrument. Nobody, for most: nothing is written then.
pub(crate) struct Ears<'a> {
    nodes: &'a Nodes,
    outbox: Option<ShareMut<'a, Outbox>>,
    feed: Option<ShareMut<'a, Option<Box<Feed>>>>,
    /// Told by the control phase: the keyboard's ([`Fed::live`]).
    live: bool,
}

impl<'a> Ears<'a> {
    /// The ears of the track in `slot`: its outbox when an insert listens, its feed when a
    /// track takes its notes.
    pub fn of(nodes: &'a Nodes, slot: usize, listened: bool, followed: bool) -> Self {
        let cells = &nodes.tracks[slot];
        let outbox = listened.then(|| cells.outbox.try_borrow_mut()).flatten();
        let feed = followed.then(|| cells.feed.try_borrow_mut()).flatten();
        if outbox.is_some() != listened || feed.is_some() != followed {
            nodes.conflict();
        }
        Ears {
            nodes,
            outbox,
            feed,
            live: false,
        }
    }

    /// These are the keyboard's ([`Fed::live`]).
    pub fn live(mut self) -> Self {
        self.live = true;
        self
    }

    /// Whether a track takes its notes.
    #[inline]
    pub fn followed(&self) -> bool {
        self.feed.is_some()
    }

    #[inline]
    fn write(&mut self, e: Fed) {
        if let Some(feed) = self.feed.as_mut().and_then(|f| f.as_mut()) {
            if !feed.push(e) {
                self.nodes.drop_event();
            }
        }
    }

    /// A note at engine sample `at`, taken at `taps`: what is played goes to the inserts too.
    #[inline]
    pub fn note(&mut self, at: u64, pos: f64, tick: i64, taps: u8, n: Heard) {
        if taps & PLAYED != 0 {
            if let Some(ob) = self.outbox.as_mut() {
                if !ob.push(at, play::fx_note(n.m)) {
                    self.nodes.drop_event();
                }
            }
        }
        if self.feed.is_some() {
            self.write(Fed {
                at,
                pos,
                tick,
                taps,
                live: self.live,
                what: What::Note {
                    m: *n.m,
                    ahead: n.ahead,
                    channel: n.channel,
                },
            });
        }
    }

    /// Anything but a note: for the tracks only.
    #[inline]
    pub fn tell(&mut self, at: u64, what: What) {
        self.tell_tap(at, BOTH, what);
    }

    #[inline]
    pub fn tell_tap(&mut self, at: u64, taps: u8, what: What) {
        if self.feed.is_some() {
            self.write(Fed {
                at,
                pos: 0.0,
                tick: 0,
                taps,
                live: self.live,
                what,
            });
        }
    }

    #[inline]
    pub fn control(&mut self, at: u64, c: Controller, v: f32) {
        self.tell(at, What::Control(c, v));
    }
}

/// A note as it is told: with its look-ahead and its channel, when it has them.
#[derive(Copy, Clone)]
pub(crate) struct Heard<'m> {
    pub m: &'m Msg,
    pub ahead: Option<(u32, Option<i32>)>,
    pub channel: u8,
}

impl<'m> Heard<'m> {
    pub fn plain(m: &'m Msg) -> Self {
        Heard {
            m,
            ahead: None,
            channel: 0,
        }
    }
}

/// Play every entry of `source` due by offset `sub` of the pass that starts at engine sample
/// `base`, in the order the source heard them. `fx`: the track's note effects are on.
#[allow(clippy::too_many_arguments)]
pub(crate) fn take(
    nodes: &Nodes,
    t: &Transport,
    track: &TrackSnapshot,
    s: &mut TrackSlot,
    ears: &mut Ears,
    source: &Feed,
    base: u64,
    sub: usize,
    fx: bool,
) {
    let Some(mut follow) = s.follow else { return };
    let now = base + sub as u64;
    while let Some(e) = source.get(&mut follow.cursor) {
        // What it does not take is passed by first, whenever it is due: an expression is told
        // ahead of its sample, before what a plug-in then makes in that segment.
        let Some(what) = follow.takes(&e) else {
            follow.cursor += 1;
            continue;
        };
        if e.at > now {
            break;
        }
        follow.cursor += 1;
        match what {
            // Its own notes from here on are a recording's, laid ahead (`notes_until`).
            What::Note { m, .. }
                if m.on
                    && !e.live
                    && t.is_playing()
                    && track.notes_until.is_some_and(|u| e.pos >= u.0 as f64) => {}
            What::Note { m, ahead, channel } => {
                s.taken.note(&m);
                // Its own controllers due here go before a note-on, as before its own notes'
                // (ADR 0068).
                if m.on && t.is_playing() && !track.controls.is_empty() {
                    let off = |c: &cantus_core::CtlEvent| {
                        (t.samples_until(c.tick.0 as f64) as usize).saturating_sub(sub)
                    };
                    super::track_controls::due(s, track, &off, &mut |c, v| ears.control(now, c, v));
                }
                if fx {
                    let at = crate::notefx::Now {
                        pos: e.pos,
                        ..play::now_at(t, base, sub)
                    };
                    fx_step(nodes, t, s, ears, base, sub, Some((at, m, e.tick)));
                    continue;
                }
                if s.plays() {
                    s.sound(&m, e.tick, ahead, channel);
                }
                let heard = Heard {
                    m: &m,
                    ahead,
                    channel,
                };
                ears.note(now, e.pos, e.tick, BOTH, heard);
            }
            What::Control(c, v) => {
                s.taken.control(c, v);
                if s.plays() {
                    s.controller(c, v);
                }
                ears.tell(now, what);
            }
            What::Expr { tag, e, v } => {
                if s.plays() {
                    crate::inst::expr_play::send(s, tag, e, v, 0);
                }
                ears.tell(now, what);
            }
            What::Program(p) => {
                if s.plays() {
                    s.program(p);
                }
                ears.tell(now, what);
            }
            What::AllOff => {
                s.all_notes_off();
                ears.tell(now, what);
            }
        }
    }
    s.follow = Some(follow);
}

/// The end of the segment that starts at `sub` and would end at `end`: where the next entry of
/// `source` falls. Per-note expression is handed ahead, with its offset, to an instrument that
/// takes offsets — a moving bend does not cut a hosted plug-in's block (ADR 0080). Not when the
/// track has expression of its `own` and is taken from in turn: its feed holds both, and is
/// written in the order of their samples.
pub(crate) fn next(
    s: &mut TrackSlot,
    ears: &mut Ears,
    source: &Feed,
    own: bool,
    base: u64,
    sub: usize,
    end: usize,
) -> usize {
    let Some(mut follow) = s.follow else {
        return end;
    };
    let offsets = crate::inst::expr_play::takes_offsets(s) && !(own && ears.followed());
    let now = base + sub as u64;
    let mut stop = end;
    while let Some(e) = source.get(&mut follow.cursor) {
        let what = follow.takes(&e);
        let off = e.at.saturating_sub(now) as usize;
        if what.is_some() && (off == 0 || sub + off >= end) {
            break;
        }
        match what {
            None => {}
            Some(what @ What::Expr { tag, e: kind, v }) if offsets => {
                if s.plays() {
                    crate::inst::expr_play::send(s, tag, kind, v, off as u32);
                }
                ears.tell(e.at, what);
            }
            Some(_) => {
                stop = sub + off;
                break;
            }
        }
        follow.cursor += 1;
    }
    s.follow = Some(follow);
    stop
}

/// What a note effect's input is heard as: written, not played yet.
#[inline]
pub(crate) fn written(ears: &mut Ears, at: u64, pos: f64, tick: i64, m: &Msg) {
    ears.note(at, pos, tick, WRITTEN, Heard::plain(m));
}
