//! Low-latency monitoring (round 29, ADR 0064 §4; BACKLOG §4c step 2): while it is on, a
//! musician monitoring an input hears it without waiting for the project's latency.
//!
//! **The monitored path** is every strip an input that could be heard reaches — a track
//! with an input that monitors *On*, or *Auto* and armed (the rule that does not change at
//! the moment recording starts, so the plan does not move under the take) — through its
//! outputs and sends, and the master. On it, **an insert whose latency is above the limit is
//! bypassed hard** (`ll_off`: not run, no latency, no dry line — unlike ADR 0022's soft
//! bypass), and named on screen.
//!
//! **Constrained compensation** (Cubase's *Constrain Delay Compensation*): a strip that
//! carries monitored input only — the singer's own strip, a bus of monitored strips — is
//! not held back for the latency elsewhere: its output and its sends go out at once, and
//! the backing, aligned among itself, sets the master's arrival alone. A strip that mixes
//! the monitored input with backing keeps the backing aligned (the monitored input waits
//! there, as it is mixed with it): to hear yourself at the least delay, monitor through a
//! strip of your own. What is recorded is the raw input, so the take is placed as before:
//! by the backing's latency, captured when recording starts (`crate::recorder`).

use super::*;

/// Inserts of one chain, by their place in it: a bit for each a chain can hold
/// ([`cantus_core::MAX_INSERTS`]), so none is left out and nothing is allocated.
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct InsertSet([u64; cantus_core::MAX_INSERTS.div_ceil(64)]);

impl InsertSet {
    /// Put the insert at `place` in (a place past the longest chain is no insert's).
    pub fn insert(&mut self, place: usize) {
        if let Some(w) = self.0.get_mut(place / 64) {
            *w |= 1 << (place % 64);
        }
    }

    /// Whether the insert at `place` is in.
    pub fn has(&self, place: usize) -> bool {
        self.0
            .get(place / 64)
            .is_some_and(|w| w & (1 << (place % 64)) != 0)
    }

    /// How many are in.
    pub fn count(&self) -> usize {
        self.0.iter().map(|w| w.count_ones() as usize).sum()
    }
}

/// Low-latency monitoring as the engine last planned it (`EngineStats::low_latency`).
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub struct LowLatency {
    /// The mode is on.
    pub on: bool,
    /// Something is monitored (an input that could be heard).
    pub monitoring: bool,
    /// An audio input is among it (the driver's input latency and the input ring's wait
    /// are on its way; an armed instrument track's notes never pass them — review 2).
    pub audio: bool,
    /// Notes played into an armed instrument are among it.
    pub notes: bool,
    /// Samples a monitored audio input waits inside the engine at most: its chain's and
    /// the master's — and, where a strip mixes it with backing, the backing's there.
    pub monitored_samples: u64,
    /// The same for notes played into an armed instrument, its instrument's latency
    /// included (review 3: one maximum over both put the input's way on a note's path).
    pub monitored_note_samples: u64,
    /// How many inserts are bypassed for it. Which ones: [`crate::Meters::strip_ll_off`] and
    /// [`crate::Meters::master_ll_off`], every one of them.
    pub off_count: u32,
}

/// What [`Processor::monitor_plan`] decided for the planner.
pub(super) struct MonitorPlan {
    pub on: bool,
    /// Track slots whose input could be heard.
    pub track: [bool; MAX_TRACKS],
    /// Strip slots on the monitored path.
    pub path: [bool; MAX_STRIPS],
    /// Strip slots that carry monitored input only: not held back.
    pub pure: [bool; MAX_STRIPS],
}

impl Processor {
    /// Switch low-latency monitoring on with an insert limit of `limit` samples, or off.
    pub(super) fn set_low_latency(&mut self, limit: Option<u32>) {
        let limit = limit.map(|l| l as usize);
        if self.low_latency != limit {
            self.low_latency = limit;
            self.compensate();
        }
    }

    /// The monitored path and its bypasses (see the module's docs), the strips' and the
    /// master's `ll_off` flags set (all cleared when the mode is off). Allocation-free.
    pub(super) fn monitor_plan(&mut self, rest_s: &[bool; MAX_STRIPS]) -> MonitorPlan {
        let nodes = self.nodes.clone();
        let mut plan = MonitorPlan {
            on: self.low_latency.is_some(),
            track: [false; MAX_TRACKS],
            path: [false; MAX_STRIPS],
            pure: [false; MAX_STRIPS],
        };
        // Whether a strip gathers something that is not monitored input.
        let mut mixed = [false; MAX_STRIPS];
        let mut any = false;
        let mut any_audio = false;
        let mut any_notes = false;
        if plan.on {
            for &slot in &self.track_to_slot {
                // Read out and let go: whose notes it takes is read below (r50:notes).
                let Some((rest, i, strip)) = nodes.track(slot).map(|s| (s.rest, s.input, s.strip))
                else {
                    continue;
                };
                if rest {
                    continue;
                }
                // An audio input that could be heard, or an armed track with none: its
                // notes played live into its instrument (review 1).
                let heard = if i.has {
                    match i.monitor {
                        cantus_core::MonitorMode::On => true,
                        cantus_core::MonitorMode::Auto => i.armed,
                        cantus_core::MonitorMode::Off => false,
                    }
                } else {
                    i.armed || self.hears_armed(slot) // r50:notes — a layer of one
                };
                plan.track[slot] = heard;
                any |= heard;
                any_audio |= heard && i.has;
                any_notes |= heard && !i.has;
                if let Some(d) = strip {
                    if heard {
                        plan.path[d] = true;
                    } else {
                        mixed[d] = true;
                    }
                }
            }
            for &slot in &self.strip_play_order {
                let Some(st) = nodes.strip(slot) else {
                    continue;
                };
                if rest_s[slot] {
                    continue;
                }
                plan.pure[slot] = plan.path[slot] && !mixed[slot];
                let dests = st
                    .output
                    .into_iter()
                    .chain(st.sends.iter().take(st.send_count).map(|(d, _)| *d));
                for d in dests {
                    if plan.path[slot] {
                        plan.path[d] = true;
                    }
                    if !plan.pure[slot] {
                        mixed[d] = true;
                    }
                }
            }
        }
        let limit = self.low_latency.unwrap_or(usize::MAX);
        let mut stats = LowLatency {
            on: plan.on,
            monitoring: any,
            audio: any_audio,
            notes: any_notes,
            ..LowLatency::default()
        };
        for slot in 0..MAX_STRIPS {
            if self.strip_ids[slot].is_none() {
                continue;
            }
            if let Some(mut st) = nodes.strip(slot) {
                let on_path = any && plan.path[slot];
                let StripSlot {
                    effects, ll_off, ..
                } = &mut *st;
                for (i, e) in effects.iter_mut().enumerate() {
                    let was = ll_off[i];
                    ll_off[i] = on_path && e.latency() > limit;
                    if ll_off[i] {
                        stats.off_count += 1;
                    } else if was {
                        // Back from a hard bypass, it holds nothing from before it
                        // (review 1: a burst of old audio as the mode ended).
                        e.reset();
                    }
                }
                for f in ll_off.iter_mut().skip(effects.len()) {
                    *f = false;
                }
            }
        }
        // The master is on every monitored path.
        let m = &mut self.master;
        for (i, e) in m.effects.iter_mut().enumerate() {
            let was = m.ll_off[i];
            m.ll_off[i] = any && e.latency() > limit;
            if m.ll_off[i] {
                stats.off_count += 1;
            } else if was {
                e.reset();
            }
        }
        for f in m.ll_off.iter_mut().skip(m.effects.len()) {
            *f = false;
        }
        self.stats.low_latency = stats;
        self.ll_named = false;
        plan
    }

    /// Say which inserts the plan bypasses, by their place in the playing snapshot's chains
    /// (`Meters::strip_ll_off`): at the end of the block that planned, once the snapshot it
    /// planned for is the one that plays. The engine's chain is the snapshot's less the units
    /// not delivered yet, in its order, so one walk along both finds every place.
    pub(super) fn name_ll_off(&mut self) {
        if std::mem::replace(&mut self.ll_named, true) {
            return;
        }
        self.meters.strip_ll_off = [InsertSet::default(); MAX_STRIPS];
        self.meters.master_ll_off = InsertSet::default();
        if self.stats.low_latency.off_count == 0 {
            return;
        }
        let Some(snap) = self.snapshot.as_deref() else {
            return;
        };
        let nodes = self.nodes.clone();
        for (i, (s, slot)) in snap.strips.iter().zip(&self.strip_to_slot).enumerate() {
            if let Some(st) = nodes.strip(*slot) {
                self.meters.strip_ll_off[i] = places(&s.effects, &st.effects, &st.ll_off);
            }
        }
        let m = &self.master;
        self.meters.master_ll_off = places(&snap.master_effects, &m.effects, &m.ll_off);
    }

    /// The monitored input's wait inside the engine, once the planner has the arrivals
    /// (review 1: it was guessed afterwards, wrong through a bus): where it enters each
    /// strip on its path and when it reaches the master, through the very delays planned —
    /// a track's instrument, each chain, each edge's line — plus the master's chain.
    pub(super) fn monitored_wait(&mut self, plan: &MonitorPlan, a: &Arrivals) {
        if !plan.on || !self.stats.low_latency.monitoring {
            self.stats.low_latency.monitored_samples = 0;
            self.stats.low_latency.monitored_note_samples = 0;
            return;
        }
        // An audio input's way and a note's apart (review 3).
        let audio = self.wait_of(plan, a, true);
        let notes = self.wait_of(plan, a, false);
        self.stats.low_latency.monitored_samples = audio;
        self.stats.low_latency.monitored_note_samples = notes;
    }

    /// The most a monitored audio input (`audio`) — or notes played into an armed
    /// instrument — waits inside the engine, through the very delays planned.
    fn wait_of(&self, plan: &MonitorPlan, a: &Arrivals, audio: bool) -> u64 {
        let nodes = self.nodes.clone();
        let mut at = [None::<usize>; MAX_STRIPS];
        let mut master: Option<usize> = None;
        let mut any = false;
        let reach = |to: &mut Option<usize>, t: usize| *to = Some(to.map_or(t, |x| x.max(t)));
        for &slot in &self.track_to_slot {
            if !plan.track[slot] || a.rest_t[slot] {
                continue;
            }
            let has_input = nodes.track(slot).is_some_and(|s| s.input.has);
            if has_input != audio {
                continue;
            }
            any = true;
            let feeds = a.feeds[slot];
            // Not held back (into a strip of monitored input only, or the master): it
            // leaves at its own latency; else with what it is mixed with. An input passes
            // no instrument and no kept delay (it joins after them): it leaves that much
            // sooner than the track's own latency says (review 3).
            let quick = feeds.is_none_or(|d| plan.pure[d]);
            let want = match feeds {
                Some(d) if !quick => a.arrive[d],
                None if !quick => a.master,
                _ => a.leave[slot],
            };
            let enter = if audio {
                want.saturating_sub(a.leave[slot])
            } else {
                want
            };
            match feeds {
                Some(d) if a.deaf[d] => {}
                Some(d) => reach(&mut at[d], enter),
                None => reach(&mut master, enter),
            }
        }
        if !any {
            return 0;
        }
        for &slot in &self.strip_play_order {
            if a.rest_s[slot] {
                continue;
            }
            let Some(enter) = at[slot] else {
                continue;
            };
            let Some(st) = nodes.strip(slot) else {
                continue;
            };
            let pure = plan.pure[slot];
            // r46 integration (review A7): the strip's own offset, as `compensate` plans it.
            let (soon, late) = (
                super::snap::early(a.offset[slot]),
                super::snap::later(a.offset[slot]),
            );
            let here = a.post[slot] + soon;
            // Out of its chain, then its edge's line: `(target + late) - (post + soon)`
            // (as planned).
            let out = |target: usize| enter + a.own[slot] + (target + late).saturating_sub(here);
            match st.output {
                Some(d) if a.deaf[d] => {}
                Some(d) if pure && plan.pure[d] => reach(&mut at[d], out(here)),
                Some(d) => reach(&mut at[d], out(a.arrive[d])),
                None if pure => reach(&mut master, out(here)),
                None => reach(&mut master, out(a.master)),
            }
            for (d, _) in st.sends.iter().take(st.send_count) {
                if a.deaf[*d] {
                    continue;
                }
                let target = if pure && plan.pure[*d] {
                    here
                } else {
                    a.arrive[*d]
                };
                reach(&mut at[*d], out(target));
            }
        }
        (master.unwrap_or(0) + self.master.latency()) as u64
    }
}

/// The places in `chain` of the `units` whose `off` is set.
fn places(chain: &[cantus_core::EffectSlot], units: &[Box<EffectUnit>], off: &[bool]) -> InsertSet {
    let mut set = InsertSet::default();
    let mut units = units.iter().zip(off).peekable();
    for (place, want) in chain.iter().enumerate() {
        if let Some((_, off)) = units.next_if(|(u, _)| u.id == want.id) {
            if *off {
                set.insert(place);
            }
        }
    }
    set
}

/// The planner's arrivals, for [`Processor::monitored_wait`].
pub(super) struct Arrivals<'a> {
    pub arrive: &'a [usize; MAX_STRIPS],
    pub post: &'a [usize; MAX_STRIPS],
    pub own: &'a [usize; MAX_STRIPS],
    pub master: usize,
    pub leave: &'a [usize; MAX_TRACKS],
    pub feeds: &'a [Option<usize>; MAX_TRACKS],
    pub deaf: &'a [bool; MAX_STRIPS],
    pub rest_s: &'a [bool; MAX_STRIPS],
    pub rest_t: &'a [bool; MAX_TRACKS],
    /// Each strip's own offset in frames (r46:input-well, ADR 0176 §4).
    pub offset: &'a [i64; MAX_STRIPS],
}
