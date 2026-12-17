//! The notes of one track playing another, between passes (ADR 0191): who takes whose, from the
//! snapshot and its plan; what the control phase tells the followers; what an armed follower
//! records; and each feed emptied after the pass that read it. The notes themselves are the
//! track nodes' (`graph/feed_run.rs`). Nothing here allocates.

use super::feed_run::{Ears, Heard};
use super::*;
use crate::graph::feed::{mask_of, Feed, Follow, Taken, What, BOTH, GENERATED};
use crate::messages::{ControlInput, Received};
use cantus_core::notes_from::NoteTap;

impl Processor {
    /// Every track's source and every source's takers, from the snapshot installed and its
    /// plan. A track that takes its notes otherwise than before lets go of what it took — the
    /// ends of those notes will not come, nor what its controllers would go back to — and one
    /// that begins to take them, of everything: a key held on it directly is heard through its
    /// source from now on, its end with it.
    pub(super) fn link_feeds(&mut self, snapshot: &Snapshot) {
        let mut wants = [0u8; MAX_TRACKS];
        let mut takes = [None; MAX_TRACKS];
        self.any_follow = false;
        for (ti, t) in snapshot.tracks.iter().take(MAX_TRACKS).enumerate() {
            let (Some(source), Some(from)) = (self.plan.track_source(ti), t.notes_from) else {
                continue;
            };
            let (slot, source) = (self.track_to_slot[ti], self.track_to_slot[source]);
            wants[source] |= mask_of(from.tap);
            takes[slot] = Some((source, from));
            self.any_follow = true;
        }
        let nodes = self.nodes.clone();
        for slot in 0..nodes.tracks.len().min(MAX_TRACKS) {
            let mut given = false;
            if let Some(mut feed) = nodes.tracks[slot].feed.try_borrow_mut() {
                if let Some(feed) = feed.as_mut() {
                    feed.set_wants(wants[slot]);
                    given = wants[slot] != 0;
                }
            }
            // Where a new follower starts: nothing from before it.
            let written = takes[slot]
                .and_then(|(source, _)| nodes.read(&nodes.tracks[source].feed))
                .and_then(|f| f.as_ref().map(|f| f.written()));
            let mut left = None;
            let mut begins = false;
            if let Some(mut s) = nodes.track(slot) {
                s.followed = given;
                if let Some(n) = s.native.as_mut() {
                    n.unit.want_note_outs(given && wants[slot] & GENERATED != 0);
                }
                let was = s.follow;
                let same = was.map(|f| (f.source, f.from)) == takes[slot];
                let written = written.unwrap_or(0);
                s.follow = takes[slot].map(|(source, from)| Follow {
                    source,
                    from,
                    cursor: was
                        .filter(|_| same)
                        .map_or(written, |f| f.cursor.min(written)),
                });
                if was.is_some() && !same {
                    left = Some(std::mem::take(&mut s.taken));
                } else if was.is_none() && s.follow.is_some() {
                    begins = true;
                    s.taken = Taken::default();
                }
            }
            if let Some(taken) = left {
                self.give_back(snapshot, slot, &taken);
            } else if begins {
                self.let_go(slot);
            }
        }
    }

    /// Slot `slot` lets go of what it took: its notes end and its controllers go to rest — but
    /// for those its own lanes drive — and the tracks that take its notes are told.
    fn give_back(&mut self, snapshot: &Snapshot, slot: usize, taken: &Taken) {
        let at = self.note_at;
        let pos = self.transport.position_f64();
        let track = (self.track_to_slot.iter().position(|s| *s == slot))
            .and_then(|ti| snapshot.tracks.get(ti));
        let nodes = self.nodes.clone();
        let notes = match nodes.track(slot) {
            Some(s) if !s.fx_active() => taken.notes(),
            // Through its note effects, or too many to tell: everything.
            _ => None,
        };
        match notes {
            None => self.let_go(slot),
            Some(notes) => {
                let mut ears = self.ears(slot);
                for &(tag, pitch) in notes {
                    let mut m = crate::notefx::Msg::on(pitch, 0, tag);
                    m.on = false;
                    if let Some(mut s) = nodes.track(slot) {
                        if s.plays() {
                            s.note_off(pitch, tag, 0);
                        }
                    }
                    ears.note(at, pos, pos.floor() as i64, BOTH, Heard::plain(&m));
                }
            }
        }
        let mut ears = self.ears_played(slot);
        for &(c, _) in taken.controls() {
            let Some((kind, _)) = super::track_controls::lane_played(c, 0.0) else {
                continue;
            };
            if track.is_some_and(|t| t.control_kinds.contains(&kind)) {
                continue;
            }
            let rest = track.map_or_else(|| kind.rest(), |t| t.rest_of(kind));
            let (c, v) = super::track_controls::controller_of(kind, rest);
            if let Some(mut s) = nodes.track(slot) {
                if s.plays() {
                    s.controller(c, v);
                }
            }
            ears.control(at, c, v);
        }
    }

    /// Recording begins or ends: the laps of the loop are counted from here, and an armed
    /// follower's take begins with where its controllers are.
    pub(super) fn set_recording(&mut self, on: bool) {
        self.recording = on;
        if !on {
            return;
        }
        let playing = self.transport.is_playing();
        self.lap_from = if playing { self.heard_pass() } else { 0 };
        let (true, true, Some(snapshot)) = (playing, self.any_follow, self.snapshot.clone()) else {
            return;
        };
        let tick = self.heard_position();
        let nodes = self.nodes.clone();
        for (ti, t) in snapshot.tracks.iter().enumerate() {
            let Some(&slot) = self.track_to_slot.get(ti) else {
                break;
            };
            let Some(taken) = nodes
                .track(slot)
                .filter(|s| t.armed && s.follow.is_some())
                .map(|s| s.taken)
            else {
                continue;
            };
            for &(c, v) in taken.controls() {
                let Some((kind, value)) = super::track_controls::lane_played(c, v) else {
                    continue;
                };
                if value != t.rest_of(kind) {
                    let track = t.id;
                    let what = ControlInput {
                        track,
                        tick,
                        kind,
                        value,
                    };
                    let now = Received {
                        what,
                        lap: 0,
                        live: false,
                    };
                    self.report_received(EngineEvent::ReceivedControl(now));
                }
            }
        }
    }

    /// The pass of the loop being heard.
    fn heard_pass(&self) -> u32 {
        let back = (self.pdc.total as u64).min(self.played);
        self.transport.pass_back(back)
    }

    /// `event` to the interface; what moves leaves room in the ring for what must arrive.
    fn report_received(&mut self, event: EngineEvent) {
        let moves = matches!(event, EngineEvent::ReceivedControl(_));
        let room = !moves || self.tx.slots() > super::msg::mpe_live::VALUE_ROOM;
        if !room || self.tx.push(event).is_err() {
            self.stats.dropped_events += 1;
        }
    }

    /// Another unit plays slot `slot` (a plug-in that restarted): whether its notes are
    /// taken, and the notes the one before it sent out are let go — their ends will not come.
    pub(super) fn note_outs_again(&self, slot: usize) {
        if !self.any_follow {
            return;
        }
        let wanted = {
            let feed = self.nodes.tracks[slot].feed.try_borrow();
            feed.and_then(|f| f.as_ref().map(|f| f.wants(GENERATED)))
        };
        if wanted != Some(true) {
            return;
        }
        if let Some(mut s) = self.nodes.track(slot) {
            if let Some(n) = s.native.as_mut() {
                n.unit.want_note_outs(true);
            }
        }
        self.ears(slot)
            .tell_tap(self.note_at, GENERATED, What::AllOff);
    }

    /// `what`, now, to the tracks that take slot `slot`'s notes. Outside a pass.
    pub(super) fn tell_feed(&self, slot: usize, what: What) {
        self.ears(slot).tell(self.note_at, what);
    }

    /// Who takes slot `slot`'s notes, outside a pass, as the keyboard plays them; its inserts
    /// are told by [`Self::notes_to_fx`].
    pub(super) fn ears(&self, slot: usize) -> Ears<'_> {
        self.ears_played(slot).live()
    }

    /// [`Self::ears`], for what the song plays: its clips' notes and lanes.
    pub(super) fn ears_played(&self, slot: usize) -> Ears<'_> {
        let followed = self.any_follow && {
            let feed = self.nodes.tracks[slot].feed.try_borrow();
            feed.is_some_and(|f| f.is_some())
        };
        Ears::of(&self.nodes, slot, false, followed)
    }

    /// Slot `slot` lets go of everything, and the tracks that take its notes of what it gave
    /// them (a panic on the keyboard, an echo that stops).
    pub(super) fn let_go(&mut self, slot: usize) {
        if let Some(mut s) = self.nodes.track(slot) {
            s.all_notes_off();
        }
        self.tell_feed(slot, What::AllOff);
    }

    /// Nothing on its way to any follower any more: everything was let go at once.
    pub(super) fn clear_feeds(&mut self) {
        if self.any_follow {
            self.each_feed(|f| f.clear());
        }
    }

    fn each_feed(&self, mut f: impl FnMut(&mut Feed)) {
        for &slot in &self.track_to_slot {
            match self.nodes.tracks[slot].feed.try_borrow_mut() {
                Some(mut feed) => {
                    if let Some(feed) = feed.as_mut() {
                        f(feed);
                    }
                }
                None => self.nodes.conflict(),
            }
        }
    }

    /// After a pass over engine samples `from..now`, the transport still where it began: what
    /// armed followers received goes to the recording, and what the pass read is done with.
    pub(super) fn feeds_pass(&mut self, from: u64, now: u64) {
        if !self.any_follow {
            return;
        }
        if self.recording && self.transport.is_playing() {
            self.record_feeds(from, now);
        }
        self.each_feed(|f| f.trim(now));
    }

    /// The notes each armed follower received in the pass, as it played them, reported for
    /// the take — a clip's at their own ticks, the keyboard's where the player heard them —
    /// and the controllers its source's clips and plug-in gave it (the keyboard's are reported
    /// for every armed track as they are played).
    fn record_feeds(&mut self, from: u64, now: u64) {
        let Some(snapshot) = self.snapshot.clone() else {
            return;
        };
        // A clip's are played ahead of what is heard by the output's latency: in a lap of the
        // loop that is heard later (ADR 0191).
        let played = self.transport.pass().saturating_sub(self.lap_from);
        let heard = self.heard_pass().saturating_sub(self.lap_from);
        let nodes = self.nodes.clone();
        for (ti, t) in snapshot
            .tracks
            .iter()
            .enumerate()
            .take(self.track_to_slot.len())
        {
            if !t.armed {
                continue;
            }
            let Some(follow) = nodes.track(self.track_to_slot[ti]).and_then(|s| s.follow) else {
                continue;
            };
            let Some(feed) = nodes.read(&nodes.tracks[follow.source].feed) else {
                continue;
            };
            let Some(feed) = feed.as_ref() else { continue };
            let mut cursor = 0;
            while let Some(e) = feed.get(&mut cursor).filter(|e| e.at < now) {
                cursor += 1;
                let lap = if e.live { heard } else { played };
                let event = match follow.takes(&e) {
                    Some(What::Note { m, .. }) => {
                        let what = NoteInput {
                            track: t.id,
                            tick: cantus_core::Ticks(e.tick),
                            pitch: m.pitch,
                            velocity: if m.on { m.velocity.max(1) } else { 0 },
                            release: m.release,
                        };
                        let live = e.live;
                        EngineEvent::ReceivedNote(Received { what, lap, live })
                    }
                    Some(What::Control(c, v)) if !e.live => {
                        let Some((kind, value)) = super::track_controls::lane_played(c, v) else {
                            continue;
                        };
                        let at = self.transport.samples() + e.at.saturating_sub(from);
                        let tick = self.transport.position_at(at).round() as i64;
                        let what = ControlInput {
                            track: t.id,
                            tick: cantus_core::Ticks(tick),
                            kind,
                            value,
                        };
                        let live = false;
                        EngineEvent::ReceivedControl(Received { what, lap, live })
                    }
                    _ => continue,
                };
                self.report_received(event);
            }
        }
    }

    /// The slot whose notes slot `slot` takes as they are played (not what its plug-in makes).
    fn played_source(&self, slot: usize) -> Option<usize> {
        let f = self.nodes.track(slot)?.follow?;
        (f.from.tap != NoteTap::Generated).then_some(f.source)
    }

    /// Whether what is played into one of `targets` reaches slot `slot` through the tracks
    /// between them.
    pub(super) fn hears_one_of(&self, slot: usize, targets: &[Option<usize>]) -> bool {
        if !self.any_follow {
            return false;
        }
        let mut at = slot;
        for _ in 0..self.track_to_slot.len() {
            let Some(source) = self.played_source(at) else {
                return false;
            };
            if targets.contains(&Some(source)) {
                return true;
            }
            at = source;
        }
        false
    }

    /// Whether an armed instrument's notes reach slot `slot`: a layer is monitored with what it
    /// layers, or the two would not sound together (low-latency monitoring, ADR 0064 §4).
    pub(super) fn hears_armed(&self, slot: usize) -> bool {
        if !self.any_follow {
            return false;
        }
        let mut at = slot;
        for _ in 0..self.track_to_slot.len() {
            let Some(source) = self.played_source(at) else {
                return false;
            };
            let input = self.nodes.track(source).map(|s| s.input);
            if input.is_some_and(|i| i.armed && !i.has) {
                return true;
            }
            at = source;
        }
        false
    }

    /// The modulators hearing slot `slot`, and the tracks its notes reach, hear a key
    /// (ADR 0057).
    pub(super) fn live_gate(&mut self, slot: usize, on: bool) {
        self.auto_live_note(slot, on);
        if !self.any_follow {
            return;
        }
        for i in 0..self.track_to_slot.len() {
            let other = self.track_to_slot[i];
            if other != slot && self.hears_one_of(other, &[Some(slot)]) {
                self.auto_live_note(other, on);
            }
        }
    }

    /// A live MPE note for who takes slot `slot`'s notes, on its channel: `(key, velocity,
    /// release)`, velocity 0 its end.
    pub(crate) fn feed_mpe(
        &self,
        slot: usize,
        (pitch, velocity, release): (u8, u8, u8),
        id: u64,
        channel: u8,
        tech: Option<cantus_core::play_profile::NoteTech>,
    ) {
        let mut ears = self.ears(slot);
        let m = crate::notefx::Msg {
            on: velocity > 0,
            pitch,
            velocity,
            release,
            tag: id,
            ordinal: 0,
            live: true,
            tech,
            step: None,
        };
        let pos = crate::notefx::play::now_live(&self.transport, self.clock).pos;
        self.feed_live(&mut ears, pos, BOTH, &m, channel);
    }

    /// Every plain live key of slot `slot` let go, for who takes its notes.
    pub(crate) fn feed_keys_up(&self, slot: usize) {
        for key in 0..128u8 {
            self.feed_mpe(slot, (key, 0, 0), LIVE_TAG, 0, None);
        }
    }

    /// A key's note for who takes slot `slot`'s notes: played live, now, at `taps`, recorded
    /// where the player heard it. The live tag is made one per key, as an instrument sees it.
    pub(super) fn feed_live(
        &self,
        ears: &mut Ears,
        pos: f64,
        taps: u8,
        m: &crate::notefx::Msg,
        channel: u8,
    ) {
        if !ears.followed() {
            return;
        }
        let m = crate::notefx::Msg {
            tag: native_id(m.pitch, m.tag),
            ..*m
        };
        let heard = Heard {
            m: &m,
            ahead: None,
            channel,
        };
        ears.note(self.note_at, pos, self.heard_position().0, taps, heard);
    }
}
