//! Freezing (ADR 0064): a mixer strip — everything it gathers and its chain up to the width
//! — or a track's own source — its instrument and clips — played from a render instead of
//! computed, the CPU freed, and given back live, bit for bit, by unfreezing.
//!
//! **The boundary.** A frozen strip's render is taken **before width, pan and fader**: those,
//! mute, solo, the sends' levels and every automation of them stay live, so a frozen strip
//! is still mixed. A frozen track's render is taken before the track's own level and
//! balance, which stay live with its mute and solo.
//!
//! **What makes the sound** of a frozen target is its *subject* ([`subject`]): the frozen
//! strip's chain, every strip and track it gathers (by output or send, recursively), every
//! strip a key comes from and every track whose notes an insert hears (with what they
//! gather), the automation and the modulators that reach any of those, the audio sources
//! their clips play, the tempo map and the pan law. Its canonical form (compact JSON, the
//! fields that cannot change the sound left out) hashed with SHA-256 is the target's
//! **content key** ([`content_key`]); the render on disk is found by it.
//!
//! **An edit that would change a frozen sound is refused** ([`guard`], in `freeze_guard.rs`):
//! every [`Command`] is classified by what it touches — a `match` with no wildcard, so a new
//! command does not build until it is classified (the edit lock cannot drift out of date,
//! BACKLOG §4c) — and a touch inside a frozen region is refused with
//! [`CommandError::Frozen`], naming the target to unfreeze. Commands whose reach is
//! project-wide (the tempo, the pan law, a whole project replaced) are applied and checked:
//! when a frozen target's content key moved, they are undone and refused.
//!
//! Which nodes then rest is [`plays`]' business: given which frozen targets have their
//! render at hand, the snapshot marks every node whose sound only reaches a playing frozen
//! target as resting (its CPU freed, its hosted plug-ins unloaded), except what something
//! live still needs — a key, the notes an insert hears, the audio a modulator follows.

use crate::automation::AutoTarget;
use crate::command::{Command, CommandError};
use crate::model::{MixerStrip, ModulatorId, Project, StripId, Track, TrackId};
use crate::modulator::{EnvTrigger, Listen, ModHost, ModSource, Modulator, Retrigger};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[path = "freeze_guard.rs"]
mod guard_impl;
pub use guard_impl::{guard, refuses, touches, Touch};

/// Bumped when the subject's canonical form changes (a content key from an older build is
/// then another key: the render is made again — never a wrong one played).
pub const SUBJECT_VERSION: u32 = 3;

/// What is frozen.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
pub enum FreezeTarget {
    /// A mixer strip: everything it gathers and its chain up to the width.
    Strip(StripId),
    /// A track's own source: its instrument and clips, before its level and balance.
    Track(TrackId),
}

/// A frozen target's state in the model (schema 37): the content key its render was made
/// for. Its render is found on disk by that key (with the rate and the DSP version), so the
/// project needs nothing else; a render that is not there is made again.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Frozen {
    /// The target's content key ([`content_key`]) when it was frozen: lower-case hex
    /// SHA-256, 64 characters.
    pub content: String,
}

impl Frozen {
    /// Valid: 64 lower-case hex digits.
    pub fn is_valid(&self) -> bool {
        self.content.len() == 64
            && self
                .content
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    }
}

impl Project {
    /// A target's frozen state, `None` when it is live (or gone).
    pub fn frozen(&self, target: FreezeTarget) -> Option<&Frozen> {
        match target {
            FreezeTarget::Strip(s) => self.strip(s)?.frozen.as_ref(),
            FreezeTarget::Track(t) => self.track(t)?.frozen.as_ref(),
        }
    }

    /// Every frozen target, strips first (in the desk's order), then tracks.
    pub fn frozen_targets(&self) -> Vec<FreezeTarget> {
        self.strips
            .iter()
            .filter(|s| s.frozen.is_some())
            .map(|s| FreezeTarget::Strip(s.id))
            .chain(
                self.tracks
                    .iter()
                    .filter(|t| t.frozen.is_some())
                    .map(|t| FreezeTarget::Track(t.id)),
            )
            .collect()
    }

    /// Whether anything is frozen.
    pub fn any_frozen(&self) -> bool {
        self.strips.iter().any(|s| s.frozen.is_some())
            || self.tracks.iter().any(|t| t.frozen.is_some())
    }

    /// What *Freeze* on a track freezes: the strip it feeds when that strip is its own (no
    /// other track feeds it) — the track and its inserts in one render — else the track's
    /// own source.
    pub fn freeze_target_of_track(&self, track: TrackId) -> Option<FreezeTarget> {
        let t = self.track(track)?;
        match t.strip {
            Some(s)
                if self.strip(s).is_some() && self.tracks_on_strip(s).all(|o| o.id == track) =>
            {
                Some(FreezeTarget::Strip(s))
            }
            _ => Some(FreezeTarget::Track(track)),
        }
    }
}

/// The nodes whose sound makes a target's: a strip's upstream (what it gathers, its keys,
/// its inserts' note sources, what its modulators listen to — recursively), or a track
/// alone.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Region {
    /// The strips, the target's first when it is a strip.
    pub strips: BTreeSet<StripId>,
    pub tracks: BTreeSet<TrackId>,
    /// Some modulator in it listens to the master: the whole mix is in it.
    pub whole: bool,
    /// A modulator driving something in it listens to the target's own output — the
    /// frozen strip after its fader, or the strip a frozen track plays into: the target's
    /// own live controls (fader, pan, width, mute; a track's level and balance) shape what
    /// it hears, so they are part of the sound (locked, in the key).
    pub hears_root: bool,
    /// A frozen strip's only input — one track and no other strip's output or send: that
    /// track's mute and solo stay live (the frozen strip is silenced with it).
    pub own: Option<TrackId>,
    /// r50:notes — of its tracks, those in it only for their notes: another track of it takes
    /// them (ADR 0191). Their level, balance, mute, solo and strip are nothing it hears.
    pub notes: BTreeSet<TrackId>,
    /// The strips the modulators driving something in it listen to.
    listened: BTreeSet<StripId>,
}

impl Region {
    /// A track whose sound (or, for an insert or a modulator, whose notes as it plays) is in it.
    fn add(&mut self, t: TrackId) {
        self.tracks.insert(t);
        self.notes.remove(&t);
    }

    /// r50:notes — the tracks whose notes reach `t`, however many on the way (ADR 0191).
    fn add_sources(&mut self, project: &Project, t: TrackId) {
        for f in project.notes_chain(t) {
            if self.tracks.insert(f.track) {
                self.notes.insert(f.track);
            }
        }
    }

    /// The sources of every track in it.
    fn add_all_sources(&mut self, project: &Project) {
        for t in self.tracks.clone() {
            self.add_sources(project, t);
        }
    }

    /// Another region's nodes into it.
    fn absorb(&mut self, o: Region) {
        let both = |t: &TrackId, a: &Region, b: &Region| {
            (!a.tracks.contains(t) || a.notes.contains(t))
                && (!b.tracks.contains(t) || b.notes.contains(t))
        };
        let notes: BTreeSet<TrackId> = self
            .notes
            .union(&o.notes)
            .filter(|t| both(t, self, &o))
            .copied()
            .collect();
        self.notes = notes;
        self.strips.extend(o.strips);
        self.tracks.extend(o.tracks);
        self.whole |= o.whole;
    }
}

/// A target's region. A track's is the track; a strip's grows to a fixed point over the
/// routes into it, its inserts' keys and note sources, and the sources of the modulators
/// that drive anything in it.
pub fn region(project: &Project, target: FreezeTarget) -> Region {
    let mut r = Region::default();
    match target {
        FreezeTarget::Track(t) => {
            if project.track(t).is_none() {
                return r;
            }
            r.tracks.insert(t);
            r.add_sources(project, t); // r50:notes
            let sources = r.notes.clone(); // r50:notes
                                           // A track's source: its instrument's automation and modulators reach it, but
                                           // nothing else's sound does — except a modulator following some audio, and
                                           // then everything that audio is made of (review 1: a follower of a bus heard
                                           // silence in the render, and the bus's tracks were not locked).
                                           // r50:notes — and so do those of the tracks whose notes it takes (ADR 0191).
            grow_by_modulators(project, &mut r, &|tgt| {
                source_target_of(tgt).is_some_and(|x| x == t || sources.contains(&x))
            });
            r.add_all_sources(project); // r50:notes
                                        // r41:fides-input — and the strip its instrument hears (ADR 0154), with all it is
                                        // made of.
            if let Some(k) = project.track(t).and_then(|x| x.key()) {
                r.strips.insert(k);
            }
            for s in r.strips.clone() {
                let sr = region(project, FreezeTarget::Strip(s));
                r.hears_root |= sr.tracks.contains(&t) && !sr.notes.contains(&t);
                r.absorb(sr);
            }
            if r.whole {
                r.strips.extend(project.strips.iter().map(|s| s.id));
                r.tracks.extend(project.tracks.iter().map(|t| t.id));
                r.notes.clear(); // r50:notes
                r.hears_root = true;
            }
        }
        FreezeTarget::Strip(s) => {
            if project.strip(s).is_none() {
                return r;
            }
            let mut stack = vec![s];
            loop {
                while let Some(id) = stack.pop() {
                    if !r.strips.insert(id) {
                        continue;
                    }
                    let Some(st) = project.strip(id) else {
                        continue;
                    };
                    for t in project.tracks_on_strip(id) {
                        r.add(t.id);
                        r.add_sources(project, t.id); // r50:notes
                                                      // r41:fides-input — an instrument's key is in its sound (ADR 0154).
                        stack.extend(t.key());
                    }
                    for o in &project.strips {
                        if o.id != id && o.feeds().any(|to| to == id) {
                            stack.push(o.id);
                        }
                    }
                    for e in &st.effects {
                        if let Some(k) = e.sidechain {
                            stack.push(k);
                        }
                        if let Some(t) = e.midi_from {
                            if project.track(t).is_some() {
                                r.add(t);
                                r.add_sources(project, t); // r50:notes
                            }
                        }
                    }
                }
                // Modulators driving anything inside listen to (or hear the notes of)
                // something that is then inside too.
                let before = (r.strips.len(), r.tracks.len(), r.whole);
                let inside = r.clone();
                grow_by_modulators(project, &mut r, &|tgt| {
                    target_in_strip_region(project, &inside, Some(s), None, tgt)
                });
                r.add_all_sources(project); // r50:notes
                if r.whole {
                    for st in &project.strips {
                        r.strips.insert(st.id);
                    }
                    for t in &project.tracks {
                        r.add(t.id);
                    }
                }
                // The strips the modulators added still need their own upstream.
                stack.extend(
                    r.strips
                        .iter()
                        .copied()
                        .filter(|x| !inside.strips.contains(x)),
                );
                for x in &stack {
                    r.strips.remove(x);
                }
                if stack.is_empty() && before == (r.strips.len(), r.tracks.len(), r.whole) {
                    break;
                }
            }
            // Heard by a follower of itself — or of a strip its sound reaches (review 2: a
            // follower of the bus it plays into heard its fader too).
            r.hears_root = r.whole
                || r.listened
                    .iter()
                    .any(|l| *l == s || reaches_strip(project, s, *l));
            let mut on = project.tracks_on_strip(s);
            r.own = match (on.next(), on.next()) {
                (Some(t), None)
                    if !r.whole
                        && !project
                            .strips
                            .iter()
                            .any(|o| o.id != s && o.feeds().any(|to| to == s)) =>
                {
                    Some(t.id)
                }
                _ => None,
            };
        }
    }
    r
}

/// The strip a mix cue (ADR 0093) solos inside `target`'s region — any strip of it but the
/// frozen root, or a VCA governing one — when one does (its scope; a safe strip sits out a
/// cue of everything). A render holds no solo, so such a region is never frozen (ADR 0064
/// §3's rule for a strip soloed inside, applied to cues). (Round 36.)
pub fn cue_solo_inside(project: &Project, target: FreezeTarget) -> Option<StripId> {
    if project.mix.cues.is_empty() {
        return None;
    }
    let root = match target {
        FreezeTarget::Strip(s) => Some(s),
        FreezeTarget::Track(_) => None,
    };
    let r = region(project, target);
    let inside: BTreeSet<StripId> = r
        .strips
        .iter()
        .copied()
        .filter(|s| Some(*s) != root)
        .collect();
    let vcas: BTreeSet<StripId> = inside
        .iter()
        .flat_map(|s| project.vca_governing(*s))
        .collect();
    for cue in &project.mix.cues {
        let Some(snap) = project.mix.snapshot(cue.snapshot) else {
            continue;
        };
        for st in snap.state.strips.iter().filter(|st| st.soloed) {
            if !inside.contains(&st.id) && !vcas.contains(&st.id) {
                continue;
            }
            if !cue.scope.is_empty() && !cue.scope.contains(&st.id) {
                continue;
            }
            let safe = project.strip(st.id).is_some_and(|s| s.recall_safe);
            if safe && !cue.scope.contains(&st.id) {
                continue;
            }
            return Some(st.id);
        }
    }
    None
}

/// What of the mix cues (ADR 0093) reaches region `r`: each cue, in play order, with the
/// entries of its snapshot for the region's strips it applies to (its scope; a safe strip
/// sits out a cue of everything), each as the region hears it — the frozen root's chain
/// switches alone (its fader, pan, width, mute, solo and sends are live), a pre-fader
/// sender's without its fader and pan — and of the VCAs governing them; the master's when
/// the region holds the whole mix. Empty when no cue reaches it. (Round 36.)
fn cue_part(
    project: &Project,
    r: &Region,
    root: Option<StripId>,
    pre: &BTreeSet<StripId>,
) -> Vec<serde_json::Value> {
    use serde_json::{json, Value};
    let mut cues: Vec<&crate::mix_snap::MixCue> = project.mix.cues.iter().collect();
    if cues.is_empty() {
        return Vec::new();
    }
    cues.sort_by_key(|c| (c.at, c.id));
    let vcas: BTreeSet<StripId> = r
        .strips
        .iter()
        .filter(|s| Some(**s) != root)
        .flat_map(|s| project.vca_governing(*s))
        .collect();
    let mut out = Vec::new();
    for cue in cues {
        let Some(snap) = project.mix.snapshot(cue.snapshot) else {
            continue;
        };
        let mut entries: Vec<Value> = Vec::new();
        for st in &snap.state.strips {
            let inside = r.strips.contains(&st.id) || vcas.contains(&st.id);
            if !inside || (!cue.scope.is_empty() && !cue.scope.contains(&st.id)) {
                continue;
            }
            let safe = project.strip(st.id).is_some_and(|s| s.recall_safe);
            if safe && !cue.scope.contains(&st.id) {
                continue;
            }
            // A solo of a strip inside stays: a cue that would add one to a frozen region
            // moves its key, and is refused (`CueSolo`); the root's is live, with its mix.
            let v = value(st);
            let v = if Some(st.id) == root && !r.whole && !r.hears_root {
                scrub(v, &["gain_db", "pan", "width", "muted", "soloed", "sends"])
            } else if pre.contains(&st.id) {
                scrub(v, &["gain_db", "pan"])
            } else {
                v
            };
            entries.push(v);
        }
        let master = (r.whole && cue.scope.is_empty())
            .then(|| snap.state.master.as_ref().map(value))
            .flatten();
        if entries.is_empty() && master.is_none() {
            continue;
        }
        let mut c = serde_json::Map::new();
        c.insert("at".into(), value(&cue.at));
        c.insert("s".into(), Value::Array(entries));
        if let Some(m) = master {
            c.insert("m".into(), m);
        }
        out.push(canonical(json!(c)));
    }
    out
}

/// The strips of region `r` (but `root`) whose only way into it is a pre-fader send: their
/// output goes elsewhere, every send of theirs into the region taps before the fader, no
/// insert of the region is keyed from them and no modulator of it listens to them — so
/// their fader and pan are nothing the region hears (a pre-fader send taps before both;
/// their width and mute still silence or shape it). Empty for a region that holds the
/// whole mix. (Round 36, ADR 0092.)
pub fn pre_only_senders(project: &Project, r: &Region, root: Option<StripId>) -> BTreeSet<StripId> {
    let mut out = BTreeSet::new();
    if r.whole {
        return out;
    }
    let keyed: BTreeSet<StripId> = project
        .strips
        .iter()
        .filter(|s| r.strips.contains(&s.id))
        .flat_map(|s| s.effects.iter().filter_map(|e| e.sidechain))
        // r41:fides-input — an instrument's key too (ADR 0154).
        .chain(
            project
                .tracks
                .iter()
                .filter(|t| r.tracks.contains(&t.id))
                .filter_map(|t| t.key()),
        )
        .collect();
    for s in project.strips.iter().filter(|s| r.strips.contains(&s.id)) {
        if Some(s.id) == root || keyed.contains(&s.id) || r.listened.contains(&s.id) {
            continue;
        }
        if s.output.is_some_and(|o| r.strips.contains(&o)) {
            continue;
        }
        let mut into = s
            .sends
            .iter()
            .filter(|x| r.strips.contains(&x.to))
            .peekable();
        if into.peek().is_none() {
            continue;
        }
        if into.all(|x| x.tap == crate::model::SendTap::Pre) {
            out.insert(s.id);
        }
    }
    out
}

/// Whether strip `from`'s sound reaches strip `to`: by outputs and sends, or as a key of
/// an insert on the way (no modulator is followed: this is a walk, never a region).
fn reaches_strip(project: &Project, from: StripId, to: StripId) -> bool {
    let mut seen: BTreeSet<StripId> = BTreeSet::new();
    let mut stack = vec![to];
    while let Some(x) = stack.pop() {
        if x == from {
            return true;
        }
        if !seen.insert(x) {
            continue;
        }
        if let Some(st) = project.strip(x) {
            stack.extend(st.effects.iter().filter_map(|e| e.sidechain));
        }
        // r41:fides-input — the key of an instrument playing into it (ADR 0154).
        stack.extend(project.tracks_on_strip(x).filter_map(|t| t.key()));
        stack.extend(
            project
                .strips
                .iter()
                .filter(|o| o.feeds().any(|f| f == x))
                .map(|o| o.id),
        );
    }
    false
}

/// The track an automation target is a source parameter of (its instrument's), if any.
fn source_target_of(target: &AutoTarget) -> Option<TrackId> {
    match target {
        AutoTarget::Instrument { track, .. }
        | AutoTarget::Firmus { track, .. }
        | AutoTarget::PluginInstrument { track, .. }
        | AutoTarget::NoteFx { track, .. } => Some(*track),
        _ => None,
    }
}

/// Whether `target` moves the sound of a region: any parameter of a strip or track inside
/// it, except a frozen strip `root`'s own width, pan, fader and sends and a frozen track
/// `root_track`'s own level and balance (live).
fn target_in_strip_region(
    project: &Project,
    r: &Region,
    root: Option<StripId>,
    root_track: Option<TrackId>,
    target: &AutoTarget,
) -> bool {
    match target {
        AutoTarget::TrackGain(t) | AutoTarget::TrackPan(t) => {
            Some(*t) != root_track && r.tracks.contains(t) && !r.notes.contains(t)
        }
        AutoTarget::Instrument { track, .. }
        | AutoTarget::Firmus { track, .. }
        | AutoTarget::PluginInstrument { track, .. }
        | AutoTarget::NoteFx { track, .. } => r.tracks.contains(track),
        // A VCA's fader moves the fader stage of the region strips it reaches (ADR 0093). // r36:mix
        AutoTarget::StripGain(s) if project.is_vca(*s) => r
            .strips
            .iter()
            .any(|x| Some(*x) != root && project.vca_governing(*x).contains(s)),
        AutoTarget::StripGain(s) | AutoTarget::StripPan(s) | AutoTarget::StripWidth(s) => {
            Some(*s) != root && r.strips.contains(s)
        }
        AutoTarget::Send { strip, .. } => Some(*strip) != root && r.strips.contains(strip),
        AutoTarget::Effect { effect, .. } | AutoTarget::Plugin { effect, .. } => project
            .effect_host(*effect)
            .is_some_and(|h| r.strips.contains(&h)),
        AutoTarget::MasterGain | AutoTarget::MasterPan | AutoTarget::MasterWidth => false,
        AutoTarget::ModAmount(m) | AutoTarget::ModInput { modulator: m, .. } => {
            modulator_reaches(project, *m, &|t| {
                !matches!(t, AutoTarget::ModAmount(_) | AutoTarget::ModInput { .. })
                    && target_in_strip_region(project, r, root, root_track, t)
            })
        }
    }
}

/// Whether modulator `m` drives a target `inside` says is inside (one level of nesting).
fn modulator_reaches(
    project: &Project,
    m: ModulatorId,
    inside: &dyn Fn(&AutoTarget) -> bool,
) -> bool {
    project
        .modulator(m)
        .is_some_and(|(_, _, m)| m.routes.iter().any(|r| inside(&r.target)))
}

/// Add to `r` what the modulators driving anything `inside` listen to and hear the notes
/// of.
fn grow_by_modulators(project: &Project, r: &mut Region, inside: &dyn Fn(&AutoTarget) -> bool) {
    let drives = |m: &Modulator| {
        !m.muted
            && m.routes.iter().any(|route| {
                inside(&route.target)
                    || matches!(&route.target, AutoTarget::ModAmount(n)
                        | AutoTarget::ModInput { modulator: n, .. }
                        if modulator_reaches(project, *n, inside))
            })
    };
    // A modulator whose amount another drives: the driver matters too (one level).
    let mut reaching: Vec<(ModHost, &Modulator)> = project
        .all_modulators()
        .filter(|(_, m)| drives(m))
        .collect();
    let ids: Vec<ModulatorId> = reaching.iter().map(|(_, m)| m.id).collect();
    reaching.extend(project.all_modulators().filter(|(_, m)| {
        !m.muted
            && !ids.contains(&m.id)
            && m.routes.iter().any(|r| {
                matches!(r.target, AutoTarget::ModAmount(n)
                    | AutoTarget::ModInput { modulator: n, .. } if ids.contains(&n))
            })
    }));
    for (host, m) in reaching {
        for (listen, notes) in modulator_sources(project, host, m) {
            match listen {
                Some(Listen::Strip(s)) => {
                    r.strips.insert(s);
                    r.listened.insert(s);
                }
                Some(Listen::Master) => r.whole = true,
                Some(Listen::Host) => match project.host_listen_strip(host) {
                    Some(s) => {
                        r.strips.insert(s);
                        r.listened.insert(s);
                    }
                    None => r.whole = true,
                },
                None => {}
            }
            if let Some(t) = notes {
                r.add(t);
            }
        }
    }
}

/// What a modulator listens to and whose notes it hears.
fn modulator_sources(
    project: &Project,
    host: ModHost,
    m: &Modulator,
) -> Vec<(Option<Listen>, Option<TrackId>)> {
    let host_notes = || project.host_notes_track(host);
    match &m.source {
        ModSource::Lfo(l) if l.retrigger == Retrigger::Note => {
            vec![(None, l.notes.or_else(host_notes))]
        }
        ModSource::Envelope(e) => match e.trigger {
            EnvTrigger::Notes { track } => vec![(None, track.or_else(host_notes))],
            EnvTrigger::Audio { listen, .. } => vec![(Some(listen), None)],
        },
        ModSource::Follower(f) => vec![(Some(f.listen), None)],
        _ => Vec::new(),
    }
}

/// Every frozen region, and what is locked by them.
#[derive(Clone, Debug, Default)]
pub struct Locks {
    /// Strips whose chain or what they gather a frozen sound depends on: every strip of a
    /// frozen strip's region, the frozen strip included.
    pub chain: BTreeSet<StripId>,
    /// Strips whose mix (fader, pan, width, mute, sends, where they go) a frozen sound
    /// depends on: the regions' strips but their frozen roots.
    pub mix: BTreeSet<StripId>,
    /// Of those, the strips whose fader and pan a frozen sound depends on: all but those
    /// whose only way into the region is a pre-fader send ([`pre_only_senders`]: a
    /// pre-fader send taps before the fader and the pan law). // r36:record
    pub level: BTreeSet<StripId>,
    /// Tracks whose source (instrument, clips, notes, input) a frozen sound depends on.
    pub source: BTreeSet<TrackId>,
    /// Tracks whose level, balance, mute, solo and routing a frozen sound depends on.
    pub track_mix: BTreeSet<TrackId>,
    /// Of those, the tracks whose mute and solo stay live: a frozen strip's only input
    /// ([`Region::own`]) — the strip is silenced with them.
    pub own: BTreeSet<TrackId>,
    /// The frozen target each locked node belongs to (the first that holds it), for the
    /// refusal's notice.
    owner_strip: Vec<(StripId, FreezeTarget)>,
    owner_track: Vec<(TrackId, FreezeTarget)>,
}

impl Locks {
    pub fn of(project: &Project) -> Locks {
        let mut l = Locks::default();
        // Per frozen strip, the strips of its region its fader and pan never reach.
        let mut pre: Vec<(FreezeTarget, BTreeSet<StripId>)> = Vec::new();
        for target in project.frozen_targets() {
            let r = region(project, target);
            match target {
                FreezeTarget::Strip(root) => {
                    let free = pre_only_senders(project, &r, Some(root));
                    for s in &r.strips {
                        l.chain.insert(*s);
                        // The root's own mix is live, unless something in its region
                        // hears it.
                        if *s != root || r.hears_root {
                            l.mix.insert(*s);
                            if !free.contains(s) {
                                l.level.insert(*s);
                            }
                        }
                        l.owner_strip.push((*s, target));
                    }
                    pre.push((target, free));
                    for t in &r.tracks {
                        l.source.insert(*t);
                        if !r.notes.contains(t) {
                            l.track_mix.insert(*t); // r50:notes — not a note source's
                        }
                        l.owner_track.push((*t, target));
                    }
                    l.own.extend(r.own);
                }
                FreezeTarget::Track(root) => {
                    for t in &r.tracks {
                        l.source.insert(*t);
                        if (*t != root || r.hears_root) && !r.notes.contains(t) {
                            l.track_mix.insert(*t);
                        }
                        l.owner_track.push((*t, target));
                    }
                    for s in &r.strips {
                        l.chain.insert(*s);
                        l.mix.insert(*s);
                        l.level.insert(*s);
                        l.owner_strip.push((*s, target));
                    }
                }
            }
        }
        // A track's mute and solo stay live only when no frozen region needs them.
        let needed: Vec<TrackId> = l
            .own
            .iter()
            .copied()
            .filter(|t| {
                l.owner_track
                    .iter()
                    .any(|(x, o)| x == t && !Locks::owns_live(project, *o, *t))
            })
            .collect();
        for t in needed {
            l.own.remove(&t);
        }
        // A root frozen inside another's region: its mix is locked by that one.
        for (s, owner) in &l.owner_strip {
            if *owner != FreezeTarget::Strip(*s) {
                l.mix.insert(*s);
                let free = pre.iter().any(|(o, f)| o == owner && f.contains(s));
                if !free {
                    l.level.insert(*s);
                }
            }
        }
        l
    }

    /// Whether track `t`'s mute and solo are live for frozen target `owner`.
    fn owns_live(project: &Project, owner: FreezeTarget, t: TrackId) -> bool {
        match owner {
            FreezeTarget::Strip(_) => region(project, owner).own == Some(t),
            FreezeTarget::Track(root) => root == t && !region(project, owner).hears_root,
        }
    }

    /// Whether nothing is locked.
    pub fn is_empty(&self) -> bool {
        self.chain.is_empty() && self.source.is_empty()
    }

    /// The frozen target holding strip `s`.
    pub fn owner_of_strip(&self, s: StripId) -> Option<FreezeTarget> {
        self.owner_strip
            .iter()
            .find(|(x, _)| *x == s)
            .map(|(_, o)| *o)
    }

    /// The frozen target holding track `t`.
    pub fn owner_of_track(&self, t: TrackId) -> Option<FreezeTarget> {
        self.owner_track
            .iter()
            .find(|(x, _)| *x == t)
            .map(|(_, o)| *o)
    }
}

// ---- the subject and its key ------------------------------------------------------------

/// A JSON object without the keys in `drop` (top level), and without any `isolation` at
/// any depth (where a hosted plug-in runs never changes its sound, ADR 0063).
fn scrub(mut v: serde_json::Value, drop: &[&str]) -> serde_json::Value {
    if let serde_json::Value::Object(m) = &mut v {
        for k in drop {
            m.remove(*k);
        }
    }
    strip_key(&mut v, "isolation");
    v
}

fn strip_key(v: &mut serde_json::Value, key: &str) {
    match v {
        serde_json::Value::Object(m) => {
            m.remove(key);
            for x in m.values_mut() {
                strip_key(x, key);
            }
        }
        serde_json::Value::Array(a) => {
            for x in a {
                strip_key(x, key);
            }
        }
        _ => {}
    }
}

fn value<T: Serialize>(x: &T) -> serde_json::Value {
    // Through text, so a number is what the file writes (f32s at their shortest), as the
    // project's own hash does.
    serde_json::to_string(x)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or(serde_json::Value::Null)
}

/// What never changes how anything sounds: names, colours, where things are drawn.
const STRIP_COSMETIC: &[&str] = &[
    "name",
    "color",
    "dock",
    "group",
    "modulators",
    "frozen",
    "soloed",
    "vcas",
    "recall_safe",
    "solo_safe",
];
/// A frozen strip's own live controls (and where it goes). Its own pan law is applied with
/// its pan, after the tap (ADR 0100 §3), so it is live with it: the guard keeps it live
/// (`StripLevel`), and the key leaves it out — a law of `None` is never written, so only a
/// root with a law of its own keys otherwise (and is re-keyed on load, `repair`). Seed 378
/// of the main undo fuzz: the law set on a frozen root moved its key without a refusal.
/// // r41:fuzz-two
///
/// r47:drummer — its output's delay (`delay_ms`, round 46: the strip's output line, after
/// any render) and the device output it also feeds (`device_out`, round 47), which the guard
/// keeps live as `StripMix`: round 47's integrated review — set on a frozen root they moved
/// its key, and every later check refused.
const STRIP_LIVE: &[&str] = &[
    "gain_db",
    "pan",
    "width",
    "muted",
    "sends",
    "output",
    "pan_law",
    "delay_ms",   // r47:drummer
    "device_out", // r47:drummer
];
const TRACK_COSMETIC: &[&str] = &[
    "name",
    "color",
    "height",
    "icon",
    "takes_open",
    "automation_open",
    "pitch_open",
    "modulators",
    "frozen",
    "soloed",
    // What a pass writes, never what plays (ADR 0068).
    "auto_mode",
    // r39:arrange — the row it is drawn in and its lanes' own modes (ADR 0113).
    "folder",
    "lane_modes",
    "glyph",
    // How the part is written as a score (ADR 0075).
    "score",
    // r40:pads — where a take is tapped, never what plays (ADR 0118).
    "record_tap",
];
/// A frozen track's own live controls (and where it goes).
const TRACK_LIVE: &[&str] = &["gain_db", "pan", "muted", "strip"];

/// r47:drummer — a strip's (or the master's) part without its recorders' kept takes
/// (`EffectSpec::takes`, ADR 0182): a take named, trimmed or dropped changes no sample of
/// what the strip plays (`SetRecTakes` touches nothing). Nothing else is removed.
fn scrub_takes(mut v: serde_json::Value) -> serde_json::Value {
    if let Some(serde_json::Value::Array(fx)) = v.get_mut("effects") {
        for e in fx {
            if let Some(serde_json::Value::Object(spec)) = e.get_mut("spec") {
                spec.remove("takes");
            }
        }
    }
    v
}

/// A frozen strip's part: its own live controls left out — but those something in its
/// region hears (a modulator following it, or the whole mix).
fn strip_part(s: &MixerStrip, r: &Region) -> serde_json::Value {
    let v = scrub_takes(scrub(value(s), STRIP_COSMETIC)); // r47:drummer
    if r.whole {
        v
    } else if r.hears_root {
        scrub(v, &["sends", "output"])
    } else {
        scrub(v, STRIP_LIVE)
    }
}

/// A track's part, without `live` (a frozen track's own controls, or an own track's mute).
fn track_part(t: &Track, live: &[&str]) -> serde_json::Value {
    let mut v = scrub(value(t), TRACK_COSMETIC);
    if !live.is_empty() {
        v = scrub(v, live);
    }
    // Automation clips are the targets' (below), wherever they sit; a note or audio clip's
    // name and colour are nothing to hear.
    if let Some(serde_json::Value::Array(clips)) = v.get_mut("clips") {
        clips.retain(|c| c.get("automation").is_none_or(|a| a.is_null()));
        for c in clips.iter_mut() {
            if let serde_json::Value::Object(m) = c {
                m.remove("name");
                m.remove("color");
            }
        }
    }
    crate::session::scrub_cosmetic(&mut v); // r33:session (a session clip's name and colour)
    scrub_look(&mut v); // r37:scene
    v
}

/// A Chorda's look (ADR 0104: the piano its scene draws) is nothing to hear: its text keys
/// are left out of the key, and an instrument text left empty by that is left out whole,
/// so a song keyed before the look existed keys the same after schema 58 writes it.
/// // r37:scene
fn scrub_look(v: &mut serde_json::Value) {
    let Some(inst) = v.get_mut("instrument").and_then(|i| i.as_object_mut()) else {
        return;
    };
    let empty = match inst.get_mut("text").and_then(|t| t.as_object_mut()) {
        Some(text) => {
            for k in crate::inst::chorda_look::KEYS {
                text.remove(k);
            }
            text.is_empty()
        }
        None => false,
    };
    if empty {
        inst.remove("text");
    }
}

/// Whether automation (or modulation) of `target` moves the sound of frozen target
/// `frozen`, whose region is `r`.
pub(crate) fn reaches(
    project: &Project,
    frozen: FreezeTarget,
    r: &Region,
    target: &AutoTarget,
) -> bool {
    match frozen {
        FreezeTarget::Strip(root) => {
            // A pre-fader sender's fader and pan never reach the region (ADR 0092). // r36:record
            if let AutoTarget::StripGain(s) | AutoTarget::StripPan(s) = target {
                if !project.is_vca(*s) && pre_only_senders(project, r, Some(root)).contains(s) {
                    return false;
                }
            }
            if is_root_live(target, root) {
                // The root's own controls: heard only by a modulator that follows it (its
                // sends, only by one that follows the whole mix).
                return r.whole || (r.hears_root && !matches!(target, AutoTarget::Send { .. }));
            }
            r.whole || target_in_strip_region(project, r, Some(root), None, target)
        }
        FreezeTarget::Track(t) => {
            let own = (!r.hears_root).then_some(t);
            r.whole
                || source_target_of(target) == Some(t)
                || matches!(target, AutoTarget::ModAmount(m) | AutoTarget::ModInput { modulator: m, .. }
                    if modulator_reaches(project, *m, &|x| source_target_of(x) == Some(t)))
                || (r.hears_root
                    && matches!(target, AutoTarget::TrackGain(x) | AutoTarget::TrackPan(x)
                        if *x == t))
                || (r.tracks.len() + r.strips.len() > 1
                    && target_in_strip_region(project, r, None, own, target))
        }
    }
}

/// A frozen strip's own live controls as automation targets.
fn is_root_live(target: &AutoTarget, root: StripId) -> bool {
    match target {
        AutoTarget::StripGain(s) | AutoTarget::StripPan(s) | AutoTarget::StripWidth(s) => {
            *s == root
        }
        AutoTarget::Send { strip, .. } => *strip == root,
        _ => false,
    }
}

/// A target's subject: the canonical form of everything that makes its sound. `None` when
/// the target is gone.
pub fn subject(project: &Project, target: FreezeTarget) -> Option<serde_json::Value> {
    let (kind, root_strip, source_track) = match target {
        FreezeTarget::Strip(s) => {
            project.strip(s)?;
            ("strip", Some(s), None)
        }
        FreezeTarget::Track(t) => {
            project.track(t)?;
            ("track", None, Some(t))
        }
    };
    let r = region(project, target);
    Some(subject_with(
        project,
        &r,
        kind,
        root_strip,
        source_track,
        &|t| reaches(project, target, &r, t),
    ))
}

/// A key of everything a region's sound is made of — all its controls included (no frozen
/// root's left live): what a bounce in place depends on (review 2: any edit anywhere made
/// it start again).
pub fn region_key(project: &Project, r: &Region) -> String {
    let v = subject_with(project, r, "region", None, None, &|t| {
        r.whole || target_in_strip_region(project, r, None, None, t)
    });
    sha256_hex(&serde_json::to_vec(&canonical(v)).unwrap_or_default())
}

/// The subject of region `r`: see [`subject`]; `reach` says which automation and
/// modulation reach it.
/// r42 fix-engine — an effect whose sound follows the tuning (ADR 0155): Tonus's targets,
/// Saltus's harmony, Nitor's tonic, Loquax's carrier, and a board with one of them.
fn follows_tuning(spec: &crate::EffectSpec) -> bool {
    use crate::EffectKind::*;
    match spec.kind {
        AutoTune | PitchShift | Vocoder | Enhancer => true,
        Board => spec
            .pedals()
            .iter()
            .any(|p| matches!(p.spec.kind, AutoTune | PitchShift | Vocoder | Enhancer)),
        _ => false,
    }
}

/// r42 fix2-model (review 10, ADR 0156): whether `target`'s region plays the MTS-ESP
/// master's table — a track in it whose resolved tuning is `External`, or a pitched effect
/// in it following a project in `External`. Its content key cannot hold that table (another
/// program owns it), so its render is made again whenever the master's table moves (and
/// once a session, at the first read): the interface sets it aside then
/// (`cantus_ui::freeze::master_moved`), as every offline copy follows the master.
pub fn follows_external(project: &Project, target: FreezeTarget) -> bool {
    use crate::tuning::TuningSystem;
    let r = region(project, target);
    let ext = |t: &crate::tuning::Tuning| matches!(t.system, TuningSystem::External);
    let tracks = project
        .tracks
        .iter()
        .filter(|t| r.tracks.contains(&t.id))
        .any(|t| ext(&t.tuning.resolve(&project.tuning)));
    tracks
        || (ext(&project.tuning)
            && project
                .strips
                .iter()
                .filter(|s| r.strips.contains(&s.id))
                .flat_map(|s| s.effects.iter())
                .chain(project.master.effects.iter().filter(|_| r.whole))
                .any(|e| follows_tuning(&e.spec)))
}

fn subject_with(
    project: &Project,
    r: &Region,
    kind: &str,
    root_strip: Option<StripId>,
    source_track: Option<TrackId>,
    reach: &dyn Fn(&AutoTarget) -> bool,
) -> serde_json::Value {
    use serde_json::{json, Value};
    let pre = pre_only_senders(project, r, root_strip); // r36:record
                                                        // The frozen strip on its own (where it sits on the desk is nothing to hear); the
                                                        // others in the desk's order (their sums are made in it).
    let root: Option<Value> = root_strip
        .and_then(|s| project.strip(s))
        .map(|s| strip_part(s, r));
    let strips: Vec<Value> = project
        .strips
        .iter()
        .filter(|s| r.strips.contains(&s.id) && Some(s.id) != root_strip)
        .map(|s| {
            let part = crate::vca::with_vcas(project, s.id, scrub(value(s), STRIP_COSMETIC)); // r36:mix
            let part = scrub_takes(part); // r47:drummer
                                          // Into the region by a pre-fader send only: its fader and pan are nothing it
                                          // hears (round 36, ADR 0092). Every other subject is as it was. // r36:record
            if pre.contains(&s.id) {
                scrub(part, &["gain_db", "pan"])
            } else {
                part
            }
        })
        .collect();
    // The tracks strip by strip (by id), each strip's in their order (they are summed in
    // it): where a track sits among tracks of other strips is nothing to hear (review 2).
    let mut ordered: Vec<&Track> = project
        .tracks
        .iter()
        .filter(|t| r.tracks.contains(&t.id))
        .collect();
    ordered.sort_by_key(|t| t.strip.map(|s| s.0));
    let tracks: Vec<Value> = ordered
        .into_iter()
        .map(|t| {
            let live: &[&str] =
                if r.notes.contains(&t.id) || Some(t.id) == source_track && !r.hears_root {
                    TRACK_LIVE
                } else if Some(t.id) == r.own && !r.whole {
                    &["muted"]
                } else {
                    &[]
                };
            let mut part = track_part(t, live);
            // r42 fix-engine (review correctness 4, ADR 0155): the tuning the track plays in,
            // resolved against the project's and the song's key — written only where it is
            // not the default, so every other subject is as it was.
            let plays = t
                .tuning
                .resolve(&project.tuning)
                .resolved_for_key(project.key.map(|k| k.root));
            if !plays.is_default() {
                if let Value::Object(m) = &mut part {
                    m.insert("plays_in".into(), value(&plays));
                }
            }
            // r47:drummer — its drum rows' swing, humanise and hi-hat map (ADR 0183): they
            // move what it plays. Written only where it has a feel.
            if let Some(f) = crate::drumfeel::feel_of(project, t.id) {
                if let Value::Object(m) = &mut part {
                    m.insert("drum_feel".into(), scrub(value(f), &["track"]));
                    // r48:motor — its silent rows are silent only on a kit, and naming a
                    // track's keys (its score's, left out above) makes it one (ADR 0189).
                    if f.silent_keys() != 0 {
                        m.insert("kit".into(), value(&crate::drumfeel::is_kit(t)));
                    }
                }
            }
            part
        })
        .collect();
    // Automation clips wherever they sit — in no order of tracks (moving a track is
    // nothing to hear), but which of two starting together wins is kept.
    let mut reaching: Vec<(String, crate::Ticks, Value)> = project
        .tracks
        .iter()
        .flat_map(|t| t.clips.iter())
        .filter_map(|c| {
            let a = c.automation.as_ref()?;
            reach(&a.target).then(|| {
                (
                    value(&a.target).to_string(),
                    c.start,
                    scrub(value(c), &["id", "name", "color", "link", "comp"]),
                )
            })
        })
        .collect();
    let mut automation: Vec<Value> = Vec::with_capacity(reaching.len());
    for i in 0..reaching.len() {
        let tie = reaching[..i]
            .iter()
            .filter(|(t, at, _)| *t == reaching[i].0 && *at == reaching[i].1)
            .count();
        let mut v = std::mem::take(&mut reaching[i].2);
        if tie > 0 {
            if let Value::Object(m) = &mut v {
                m.insert("tie".into(), json!(tie));
            }
        }
        automation.push(canonical(v));
    }
    automation.sort_by_cached_key(|v| v.to_string());
    let modulators: Vec<Value> = project
        .all_modulators()
        .filter(|(_, m)| m.routes.iter().any(|x| reach(&x.target)))
        .map(|(host, m)| json!({ "host": value(&host), "m": scrub(value(m), &["name"]) }))
        .collect();
    // The sources the region's clips play (and its comps keep), in the pool's order.
    let mut used = BTreeSet::new();
    for t in project.tracks.iter().filter(|t| r.tracks.contains(&t.id)) {
        for c in t.clips.iter() {
            if let Some(a) = &c.audio {
                used.insert(a.source);
            }
        }
        for w in t.comps.iter().flat_map(|c| c.windows.iter()) {
            if let Some(a) = &w.audio {
                used.insert(a.source);
            }
        }
    }
    let mut sources: Vec<&crate::audio::AudioSource> = project
        .audio_pool
        .iter()
        .filter(|s| used.contains(&s.id))
        .collect();
    sources.sort_by_key(|s| s.id);
    let sources: Vec<Value> = sources
        .into_iter()
        .map(|s| scrub(value(s), &["name", "recorded"]))
        .collect();
    let mut o = serde_json::Map::new();
    o.insert("v".into(), json!(SUBJECT_VERSION));
    o.insert("kind".into(), json!(kind));
    if let Some(root) = root {
        o.insert("root".into(), root);
    }
    o.insert("strips".into(), Value::Array(strips));
    o.insert("tracks".into(), Value::Array(tracks));
    o.insert("automation".into(), Value::Array(automation));
    o.insert("modulators".into(), Value::Array(modulators));
    o.insert("sources".into(), Value::Array(sources));
    // Round 31 (ADR 0069): the key the region's note effects read and the pooled grooves its
    // clips play — written only where they are, so every other subject is as it was.
    // Round 41 (ADR 0153, its review): the key the region's effects follow too — on its
    // strips, and on the master when the whole mix is in it.
    let region_tracks = || project.tracks.iter().filter(|t| r.tracks.contains(&t.id));
    if let Some(k) = project.key {
        let effects_follow = project
            .strips
            .iter()
            .filter(|s| r.strips.contains(&s.id))
            .flat_map(|s| s.effects.iter())
            .chain(project.master.effects.iter().filter(|_| r.whole))
            .any(|e| e.spec.reads_song_key());
        if effects_follow || region_tracks().any(|t| crate::notefx::reads_project_key(&t.note_fx)) {
            o.insert("key".into(), value(&k));
        }
    }
    // r42 fix-engine (review correctness 4): the project's tuning the region's pitched
    // effects follow (a bus, the master, a strip its tracks disagree on) — only where it is
    // not the default and an effect there follows the song.
    let song_tuning = project.tuning.resolved_for_key(project.key.map(|k| k.root));
    if !song_tuning.is_default()
        && project
            .strips
            .iter()
            .filter(|s| r.strips.contains(&s.id))
            .flat_map(|s| s.effects.iter())
            .chain(project.master.effects.iter().filter(|_| r.whole))
            .any(|e| follows_tuning(&e.spec))
    {
        o.insert("tuning".into(), value(&song_tuning));
    }
    let grooves: Vec<Value> = project
        .grooves
        .iter()
        .filter(|g| {
            region_tracks().flat_map(|t| t.clips.iter()).any(|c| {
                c.groove
                    .is_some_and(|x| x.source == crate::groove::GrooveSource::Pool { id: g.id })
            })
        })
        .map(|g| scrub(value(g), &["name"]))
        .collect();
    if !grooves.is_empty() {
        o.insert("grooves".into(), Value::Array(grooves));
    }
    // Round 36 (ADR 0092): the mix cues that reach the region — written only where one
    // does, so every other subject is as it was. // r36:record
    let cues = cue_part(project, r, root_strip, &pre);
    if !cues.is_empty() {
        o.insert("cues".into(), Value::Array(cues)); // r36:record
    }
    o.insert(
        "tempo".into(),
        json!({
            "bpm": value(&project.tempo_bpm),
            "metre": value(&project.time_signature),
            "points": value(&project.tempo_points),
            "metres": value(&project.metre_changes),
        }),
    );
    // A modulator there follows the whole mix: the master shapes what it hears, and every
    // strip's place in the desk the order of its sums.
    if r.whole {
        o.insert(
            "master".into(),
            scrub_takes(scrub(value(&project.master), &["modulators", "auto_mode"])), // r47:drummer
        );
        o.insert(
            "desk".into(),
            json!(project.strips.iter().map(|s| s.id.0).collect::<Vec<_>>()),
        );
    }
    // A strip's pan goes through the law: any strip of the region but a frozen root — and
    // the root's own when something hears it (review 2).
    if r.whole || r.hears_root || r.strips.iter().any(|s| Some(*s) != root_strip) {
        o.insert("pan_law".into(), value(&project.pan_law));
    }
    Value::Object(o)
}

/// A target's content key: SHA-256 of its subject's compact JSON, lower-case hex. `None`
/// when the target is gone.
pub fn content_key(project: &Project, target: FreezeTarget) -> Option<String> {
    use sha2::{Digest, Sha256};
    let bytes = serde_json::to_vec(&canonical(subject(project, target)?)).ok()?;
    Some(hex(&Sha256::digest(bytes)))
}

/// Every object's keys in sorted order, at every depth: the subject's canonical form,
/// whatever order its fields were written or taken out in (a removed key must not reorder
/// the rest — the fuzz found it).
fn canonical(v: serde_json::Value) -> serde_json::Value {
    match v {
        serde_json::Value::Object(m) => {
            let sorted: std::collections::BTreeMap<String, serde_json::Value> =
                m.into_iter().map(|(k, v)| (k, canonical(v))).collect();
            serde_json::Value::Object(sorted.into_iter().collect())
        }
        serde_json::Value::Array(a) => {
            serde_json::Value::Array(a.into_iter().map(canonical).collect())
        }
        v => v,
    }
}

/// SHA-256 of `bytes`, lower-case hex (the engine's render keys use it too).
pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    hex(&Sha256::digest(bytes))
}

/// Lower-case hex.
pub fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut s = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(s, "{b:02x}");
    }
    s
}

/// Whether every frozen target's stored key is its content key now: what every command
/// keeps (the guard's invariant). The first target that is not, otherwise.
pub fn consistent(project: &Project) -> Result<(), FreezeTarget> {
    for target in project.frozen_targets() {
        let stored = project.frozen(target).map(|f| f.content.as_str());
        if content_key(project, target).as_deref() != stored {
            return Err(target);
        }
    }
    Ok(())
}

/// Re-key every frozen target whose stored key is not its content key — a file edited by
/// hand, or written by a build whose subject was another: the target stays frozen (the
/// user's choice), its render is made again for what it holds now. Returns how many.
pub fn repair(project: &mut Project) -> usize {
    let mut n = 0;
    for target in project.frozen_targets() {
        let Some(content) = content_key(project, target) else {
            continue;
        };
        let slot = match target {
            FreezeTarget::Strip(s) => project.strip_mut(s).and_then(|s| s.frozen.as_mut()),
            FreezeTarget::Track(t) => project.track_mut(t).and_then(|t| t.frozen.as_mut()),
        };
        if let Some(f) = slot {
            if f.content != content {
                f.content = content;
                n += 1;
            }
        }
    }
    n
}

/// The command that freezes `target` as the project is now (its key computed), or `None`
/// when it is gone. [`freeze_commands`] is what the interface runs.
pub fn freeze_command(project: &Project, target: FreezeTarget) -> Option<Command> {
    let content = content_key(project, target)?;
    let frozen = Some(Frozen { content });
    Some(match target {
        FreezeTarget::Strip(strip) => Command::SetStripFrozen { strip, frozen },
        FreezeTarget::Track(track) => Command::SetTrackFrozen { track, frozen },
    })
}

/// Every content key a command freezes with (a batch's included): what an undo or a redo
/// would want a render of — a frozen track or strip it puts back (the undo of a removal),
/// and every frozen target of a whole project it replaces (review 3: those renders were
/// pruned on save, and the undo found none).
pub fn keys_in(cmd: &Command, out: &mut BTreeSet<String>) {
    match cmd {
        Command::SetStripFrozen {
            frozen: Some(f), ..
        }
        | Command::SetTrackFrozen {
            frozen: Some(f), ..
        } => {
            out.insert(f.content.clone());
        }
        Command::InsertTrack { track, .. } => {
            out.extend(track.frozen.as_ref().map(|f| f.content.clone()));
        }
        Command::InsertStrip { strip, .. } => {
            out.extend(strip.frozen.as_ref().map(|f| f.content.clone()));
        }
        Command::ReplaceProject { project } => {
            for t in project.frozen_targets() {
                out.extend(project.frozen(t).map(|f| f.content.clone()));
            }
        }
        Command::Batch { commands, .. } => {
            for c in commands {
                keys_in(c, out);
            }
        }
        _ => {}
    }
}

/// The command that unfreezes `target`.
pub fn unfreeze_command(target: FreezeTarget) -> Command {
    match target {
        FreezeTarget::Strip(strip) => Command::SetStripFrozen {
            strip,
            frozen: None,
        },
        FreezeTarget::Track(track) => Command::SetTrackFrozen {
            track,
            frozen: None,
        },
    }
}

/// r50:notes — a track that takes what `t`'s plug-in generates (ADR 0191), if any.
fn generated_for(project: &Project, t: TrackId) -> Option<TrackId> {
    project.notes_followers(t).find(|f| {
        project
            .notes_source(*f)
            .is_some_and(|x| x.tap == crate::notes_from::NoteTap::Generated)
    })
}

/// Why a target cannot be frozen as the project is now.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum CannotFreeze {
    Gone,
    /// It is frozen already.
    Frozen,
    /// A track of its region monitors its input always (*On*): a render cannot hold a live
    /// input. The track to switch.
    Monitoring(TrackId),
    /// A track of its region is soloed (its own excepted): a render holds the whole region
    /// (solo is no part of a frozen sound), so the solo would be lost. The track to unsolo.
    SoloedTrack(TrackId),
    /// The same for a strip of its region (the frozen strip excepted).
    SoloedStrip(StripId),
    /// A dancer's own track (round 35, ADR 0087): it makes no sound to freeze, and frozen
    /// its unit would stop and the screen with it. // r35:dancer
    Dancer(TrackId), // r35:dancer
    /// A track of its region plays outboard gear (round 36, ADR 0094): a render made off
    /// line cannot play a synth or a rack processor. The track. // r36:external
    External(TrackId), // r36:external
    /// A mix cue (ADR 0093) solos a strip inside its region: the render, which holds no
    /// solo, could not follow it (as a strip soloed inside, `SoloedStrip`). The strip the
    /// cue solos. // r36:record
    CueSolo(StripId), // r36:record
    /// A kit whose pads play on strips of their own (round 37, ADR 0100): its source is
    /// several outputs, which one render of the track cannot hold — its strips freeze (the
    /// kit's strip holds them all). The track. // r37:drums
    SplitKit(TrackId), // r37:drums
    /// r50:notes — another track takes the notes this one's plug-in generates (ADR 0191):
    /// frozen, the plug-in would not run and that track would go silent. The other track.
    NotesGenerated(TrackId),
}

/// One undo step that freezes `target`: the armed tracks of its region disarmed first (a
/// take could not land on a frozen track), then the freeze with the key of the project as
/// it will be.
pub fn freeze_commands(project: &Project, target: FreezeTarget) -> Result<Command, CannotFreeze> {
    match target {
        FreezeTarget::Strip(s) if project.strip(s).is_none() => return Err(CannotFreeze::Gone),
        FreezeTarget::Track(t) if project.track(t).is_none() => return Err(CannotFreeze::Gone),
        _ => {}
    }
    if project.frozen(target).is_some() {
        return Err(CannotFreeze::Frozen);
    }
    // r35:dancer — a dancer's own track: nothing to freeze, and it must keep running.
    if let FreezeTarget::Track(t) = target {
        if project
            .track(t)
            .is_some_and(|x| crate::inst::dancer::is_dancer(&x.instrument))
        {
            return Err(CannotFreeze::Dancer(t)); // r35:dancer
        }
    }
    // r37:drums — a split kit's own source is several outputs: its strips freeze instead.
    if let FreezeTarget::Track(t) = target {
        if project
            .track(t)
            .is_some_and(|x| !x.instrument.output_strips().is_empty())
        {
            return Err(CannotFreeze::SplitKit(t));
        }
        // r50:notes — its plug-in must run for the track that takes what it generates.
        if let Some(f) = generated_for(project, t) {
            return Err(CannotFreeze::NotesGenerated(f));
        }
    }
    let r = region(project, target);
    // r36:external — outboard gear in the region: an offline render cannot play it.
    if let Some(u) = project
        .external_units
        .iter()
        .find(|u| u.enabled && r.tracks.contains(&u.track))
    {
        return Err(CannotFreeze::External(u.track)); // r36:external
    }
    if let Some(s) = project
        .strips
        .iter()
        .find(|s| s.soloed && r.strips.contains(&s.id) && target != FreezeTarget::Strip(s.id))
    {
        return Err(CannotFreeze::SoloedStrip(s.id));
    }
    // r36:record — a cue that solos a strip inside: refused, as a solo inside is.
    if let Some(s) = cue_solo_inside(project, target) {
        return Err(CannotFreeze::CueSolo(s)); // r36:record
    }
    let mut after = project.clone();
    let mut commands = Vec::new();
    for t in project.tracks.iter().filter(|t| r.tracks.contains(&t.id)) {
        let sounds = !r.notes.contains(&t.id); // r50:notes — there for its notes: not its audio
        if sounds
            && t.input
                .as_ref()
                .is_some_and(|i| i.monitor == crate::audio::MonitorMode::On)
        {
            return Err(CannotFreeze::Monitoring(t.id));
        }
        // Its own solo stays live — unless something in its region hears it (review 2).
        let its_own = Some(t.id) == r.own || (target == FreezeTarget::Track(t.id) && !r.hears_root);
        if t.soloed && !its_own && sounds {
            return Err(CannotFreeze::SoloedTrack(t.id));
        }
        if t.armed {
            let c = Command::SetTrackArmed {
                id: t.id,
                armed: false,
            };
            let _ = c.clone().apply(&mut after);
            commands.push(c);
        }
    }
    commands.push(freeze_command(&after, target).ok_or(CannotFreeze::Gone)?);
    Ok(if commands.len() == 1 {
        commands.pop().expect("one")
    } else {
        Command::Batch {
            label_key: "cmd.freeze".into(),
            commands,
        }
    })
}

/// A frozen target whose key `commands` move: its old key and its new one.
pub type Rekeyed = (FreezeTarget, String, String);

/// `commands` (one undo step, `label_key`) run through the frozen targets whose key they
/// move — where a file lives, which saving changes (review 1: *Collect* moved a frozen
/// take's file, then its path change was refused): each such target unfrozen before them
/// and frozen again after with its new key. With those targets and their keys, so the
/// renders can follow (the sound is the same file's).
pub fn rekeyed(
    project: &Project,
    label_key: &str,
    commands: Vec<Command>,
) -> (Command, Vec<Rekeyed>) {
    let mut after = project.clone();
    thaw(&mut after);
    for c in &commands {
        let _ = c.clone().apply(&mut after);
    }
    let moved: Vec<Rekeyed> = project
        .frozen_targets()
        .into_iter()
        .filter_map(|t| {
            let old = project.frozen(t)?.content.clone();
            let new = content_key(&after, t)?;
            (new != old).then_some((t, old, new))
        })
        .collect();
    let mut all: Vec<Command> = moved.iter().map(|(t, ..)| unfreeze_command(*t)).collect();
    all.extend(commands);
    for (t, _, new) in &moved {
        let frozen = Some(Frozen {
            content: new.clone(),
        });
        all.push(match *t {
            FreezeTarget::Strip(strip) => Command::SetStripFrozen { strip, frozen },
            FreezeTarget::Track(track) => Command::SetTrackFrozen { track, frozen },
        });
    }
    (
        Command::Batch {
            label_key: label_key.into(),
            commands: all,
        },
        moved,
    )
}

/// Whether `cmd` would be refused by a frozen target, and which (the notice's subject):
/// for menus that grey what they cannot do.
pub fn refused(project: &Project, cmd: &Command) -> Option<FreezeTarget> {
    if !project.any_frozen() {
        return None;
    }
    let mut p = project.clone();
    match cmd.clone().apply(&mut p) {
        Err(CommandError::Frozen(t)) => Some(t),
        _ => None,
    }
}

// ---- playing frozen ---------------------------------------------------------------------

/// A frozen target's render as the engine plays it: opened for streaming from disk (ADR
/// 0050). Opaque here — `cantus-core` does no I/O — like [`crate::SampleData`]'s stream.
#[derive(Clone)]
pub struct FrozenAudio {
    /// The render key it was found by (content, rate, DSP version).
    pub key: String,
    /// Its rate and length.
    pub rate: u32,
    pub frames: u64,
    /// The engine's reader.
    pub reader: crate::StreamRef,
}

impl std::fmt::Debug for FrozenAudio {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("FrozenAudio")
            .field("key", &self.key)
            .field("rate", &self.rate)
            .field("frames", &self.frames)
            .finish()
    }
}

impl PartialEq for FrozenAudio {
    fn eq(&self, other: &Self) -> bool {
        self.key == other.key && self.reader == other.reader
    }
}

/// A frozen target in a snapshot.
#[derive(Clone, Debug, PartialEq)]
pub struct FrozenPlay {
    /// Its content key.
    pub content: String,
    /// Its render, once the engine has attached it; `None` plays live.
    pub audio: Option<std::sync::Arc<FrozenAudio>>,
    /// A frozen strip while a track is soloed: everything its render holds is silenced by
    /// that solo (the tracks inside it cannot be soloed: they are locked), so the strip is
    /// muted while it plays its render.
    pub silenced: bool,
    /// Played live for the moment (`SoloPlay::Live`: a solo silences part of what made
    /// it), its render still attached: the engine keeps its blocks at the playhead, so
    /// going back to it finds them (review 3: the render was dropped and reopened cold).
    pub live: bool,
}

impl FrozenPlay {
    pub fn new(f: &Frozen, silenced: bool) -> Self {
        FrozenPlay {
            content: f.content.clone(),
            audio: None,
            silenced,
            live: false,
        }
    }

    /// The play of a target `SoloPlay` says how to play.
    pub fn of(f: &Frozen, how: SoloPlay) -> Self {
        FrozenPlay {
            content: f.content.clone(),
            audio: None,
            silenced: how == SoloPlay::Silenced,
            live: how == SoloPlay::Live,
        }
    }

    /// Whether it plays its render.
    pub fn plays(&self) -> bool {
        self.audio.is_some() && !self.live
    }
}

/// Every frozen state taken out: a project that plays live (pattern mode's audition, a
/// render that must not read the render it is making).
pub fn thaw(project: &mut Project) {
    for s in &mut project.strips {
        s.frozen = None;
    }
    for t in &mut project.tracks {
        t.frozen = None;
    }
}

/// The project a render of `target` is made from (review 1): no solo anywhere — solo is
/// no part of a frozen sound (not in its key; live, a solo elsewhere silences a playing
/// frozen strip) — and a frozen strip's only input unmuted (its mute stays live).
pub fn neutral(project: &mut Project, target: FreezeTarget) {
    unsolo(project);
    if let FreezeTarget::Strip(_) = target {
        if let Some(t) = region(project, target).own {
            if let Some(t) = project.track_mut(t) {
                t.muted = false;
            }
        }
    }
}

/// Every solo taken out (a render is of what plays unsoloed).
pub fn unsolo(project: &mut Project) {
    for t in &mut project.tracks {
        t.soloed = false;
    }
    for s in &mut project.strips {
        s.soloed = false;
    }
    // Nor a cue's solo (ADR 0093): it would silence what the render holds. // r36:record
    for snap in &mut project.mix.snapshots {
        for st in &mut snap.state.strips {
            st.soloed = false; // r36:record
        }
    }
}

/// How a frozen target plays under the mutes and solos of the moment (review 2).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SoloPlay {
    /// Its render: everything in its region sounds as it was rendered — or the target is
    /// not heard at all and its own live controls already silence it (a frozen track's
    /// level under a solo elsewhere).
    Render,
    /// Its render, muted: the frozen strip is not heard live (a strip solo elsewhere, its
    /// own mute) or nothing reaches its input (a solo elsewhere, its only input's mute) —
    /// what playing live would give, minus its own tail.
    Silenced,
    /// Live: the target is heard, and a solo or a mute silences part of what made its
    /// sound (a key, what a modulator follows, one input of several), which its render
    /// cannot follow.
    Live,
}

/// How frozen `target` plays now. Solo is no part of a render (it is made unsoloed), so
/// a solo that silences some of what made the sound, and not all of it, plays the region
/// live until it is lifted; one that silences all of it, or the target itself, mutes the
/// render (review 3: those thawed it, loading every plug-in of the region for a sound
/// nobody heard). A track's or strip's own mute is part of its sound, but for a frozen
/// strip's only input and the frozen target's own controls, which are live. Notes are
/// never silenced by a mute or a solo (it scales a track's level, not its events): a
/// track in a region only for its notes changes nothing.
pub fn solo_play(project: &Project, target: FreezeTarget) -> SoloPlay {
    let r = region(project, target);
    let own_muted = r
        .own
        .and_then(|t| project.track(t))
        .is_some_and(|t| t.muted);
    if !project.any_solo() && !project.any_strip_solo() && !own_muted {
        return SoloPlay::Render;
    }
    let strip_heard = project.strip_audibility();
    let index = |s: StripId| project.strip_index(s);
    let strip_on =
        |s: StripId| index(s).is_none_or(|i| strip_heard.get(i).copied().unwrap_or(true));
    // What each strip's output carries live: it is heard, and a track on it is, or a strip
    // feeding it carries something (outputs and sends, in processing order).
    let mut carries = vec![false; project.strips.len()];
    for &i in &project.strip_order() {
        let Some(st) = project.strips.get(i) else {
            continue;
        };
        let fed = project
            .tracks_on_strip(st.id)
            .any(|t| project.track_audible(t))
            || project.strips.iter().enumerate().any(|(j, o)| {
                o.id != st.id
                    && carries.get(j).copied().unwrap_or(false)
                    && o.feeds().any(|f| f == st.id)
            });
        carries[i] = strip_heard.get(i).copied().unwrap_or(true) && fed;
    }
    match target {
        FreezeTarget::Strip(root) => {
            // Not heard, or nothing comes in: its render muted gives what live would.
            let input = project
                .tracks_on_strip(root)
                .any(|t| project.track_audible(t))
                || project.strips.iter().enumerate().any(|(j, o)| {
                    o.id != root
                        && carries.get(j).copied().unwrap_or(false)
                        && o.feeds().any(|f| f == root)
                });
            if !strip_on(root) || !input {
                return SoloPlay::Silenced;
            }
        }
        FreezeTarget::Track(t) => {
            // Its own level (or its strip) silences it: the render under it is as quiet.
            let heard = project.track(t).is_some_and(|x| project.track_audible(x))
                && project.track(t).and_then(|x| x.strip).is_none_or(strip_on);
            if !heard {
                return SoloPlay::Render;
            }
        }
    }
    let (root_strip, root_track) = match target {
        FreezeTarget::Strip(s) => (Some(s), None),
        FreezeTarget::Track(t) => (None, Some(t)),
    };
    // A track whose sound is in the region (it plays into one of its strips, or into the
    // master the region hears), not one there only for its notes.
    // r37:drums — through any of its outputs (a split kit's pads, ADR 0100).
    let sounds_in = |t: &Track| {
        t.destinations().into_iter().any(|d| match d {
            Some(x) => r.strips.contains(&x),
            None => r.whole,
        })
    };
    let mut changed = false;
    for t in project.tracks.iter().filter(|t| r.tracks.contains(&t.id)) {
        if Some(t.id) == root_track || !sounds_in(t) {
            continue;
        }
        let rendered = !t.muted || Some(t.id) == r.own;
        changed |= rendered && !project.track_audible(t);
    }
    for (i, s) in project.strips.iter().enumerate() {
        if !r.strips.contains(&s.id) || Some(s.id) == root_strip {
            continue;
        }
        changed |= !s.muted && !strip_heard.get(i).copied().unwrap_or(true);
    }
    if changed {
        SoloPlay::Live
    } else {
        SoloPlay::Render
    }
}

/// What rests while frozen targets play their renders: the nodes whose sound only reaches a
/// playing frozen strip — not run, their hosted plug-ins unloaded — and the sources of the
/// playing frozen targets themselves (their inserts or instrument: not run either).
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Dormant {
    /// Strips that do not run at all.
    pub strips: BTreeSet<StripId>,
    /// Tracks that do not run at all.
    pub tracks: BTreeSet<TrackId>,
    /// Frozen strips playing their renders: their inserts are not run.
    pub roots: BTreeSet<StripId>,
    /// Frozen tracks playing their renders: their instruments are not run.
    pub sources: BTreeSet<TrackId>,
    /// Tracks resting but for their notes (review 2): an insert or a modulator that runs
    /// hears them; their instrument is not played, their sound goes nowhere.
    pub notes: BTreeSet<TrackId>,
}

impl Dormant {
    /// Whether an insert on `strip` is not run (its hosted plug-in can be unloaded).
    pub fn effect_rests(&self, strip: StripId) -> bool {
        self.strips.contains(&strip) || self.roots.contains(&strip)
    }

    /// Whether `track`'s instrument is not run.
    pub fn instrument_rests(&self, track: TrackId) -> bool {
        self.tracks.contains(&track) || self.sources.contains(&track) || self.notes.contains(&track)
    }

    pub fn is_empty(&self) -> bool {
        self.strips.is_empty()
            && self.tracks.is_empty()
            && self.roots.is_empty()
            && self.sources.is_empty()
            && self.notes.is_empty()
    }
}

/// What rests, given which frozen targets have their render at hand (`plays`). A node of a
/// playing frozen strip's region rests when its sound reaches nothing but playing frozen
/// strips (ADR 0064 §4 — review 1: a key strip that also plays to the master, a strip that
/// also sends into a frozen return, a note source that also plays through its own strip
/// went silent). It runs when it reaches something live — the master, or a strip that runs
/// and is no playing frozen strip — or when something live needs it: an insert's key or
/// note source on a strip (or the master) that runs, or what a modulator driving anything
/// that runs listens to or hears the notes of. What a running node gathers then runs too
/// (it reaches it), to a fixed point.
pub fn dormant(project: &Project, plays: &dyn Fn(FreezeTarget) -> bool) -> Dormant {
    let mut d = Dormant::default();
    if project.pattern_mode {
        return d;
    }
    for target in project.frozen_targets() {
        if !plays(target) {
            continue;
        }
        match target {
            FreezeTarget::Strip(root) => {
                d.roots.insert(root);
                let r = region(project, target);
                d.strips.extend(r.strips.iter().filter(|s| **s != root));
                d.tracks.extend(r.tracks.iter().copied());
            }
            FreezeTarget::Track(t) => {
                d.sources.insert(t);
            }
        }
    }
    // A playing root inside another's region rests with it (its render is not heard).
    if d.strips.is_empty() && d.tracks.is_empty() {
        return d;
    }
    // Whether audio routed to `to` is heard: the master (a strip that is not there plays
    // into it too), or a strip that runs and does not play a render (a playing frozen
    // strip gathers nothing).
    let heard = |d: &Dormant, to: Option<StripId>| match to {
        None => true,
        Some(s) => project.strip(s).is_none() || (!d.strips.contains(&s) && !d.roots.contains(&s)),
    };
    loop {
        let mut wake_strips: Vec<StripId> = Vec::new();
        let mut wake_tracks: Vec<TrackId> = Vec::new();
        // What reaches something live.
        for s in project.strips.iter().filter(|s| d.strips.contains(&s.id)) {
            // A send to a strip that is not there goes nowhere.
            // A send that carries nothing (off, or at zero and not automated) is no way out
            // (review 2: one woke its strip for nothing).
            let sends = s.sends.iter().any(|x| {
                let carries =
                    x.effective_level() > 0.0 || (x.enabled && send_automated(project, s.id, x.to));
                carries && project.strip(x.to).is_some() && heard(&d, Some(x.to))
            });
            if heard(&d, s.output) || sends {
                wake_strips.push(s.id);
            }
        }
        let mut wake_notes: Vec<TrackId> = Vec::new();
        for t in project
            .tracks
            .iter()
            .filter(|t| d.tracks.contains(&t.id) || d.notes.contains(&t.id))
        {
            // r35:dancer — a dancer is watched, not heard: its unit runs whatever its sound
            // reaches (ADR 0087), or the screen would stop.
            let dancer = crate::inst::dancer::is_dancer(&t.instrument); // r35:dancer
                                                                        // r37:drums — any of its outputs (a split kit's pads, ADR 0100).
            let out = t.destinations().into_iter().any(|to| heard(&d, to));
            if out || dancer {
                wake_tracks.push(t.id);
            }
        }
        // Inserts that run: on a running strip that is no playing root, and the master's.
        let running = project
            .strips
            .iter()
            .filter(|s| !d.strips.contains(&s.id) && !d.roots.contains(&s.id))
            .flat_map(|s| s.effects.iter())
            .chain(project.master.effects.iter());
        for e in running {
            if let Some(k) = e.sidechain.filter(|k| d.strips.contains(k)) {
                wake_strips.push(k);
            }
            // Its notes only: its instrument stays dormant (review 2).
            if let Some(t) = e.midi_from.filter(|t| d.tracks.contains(t)) {
                wake_notes.push(t);
            }
        }
        // r41:fides-input — an instrument that runs hears its key (ADR 0154).
        for t in project.tracks.iter().filter(|t| {
            !d.tracks.contains(&t.id) && !d.notes.contains(&t.id) && !d.sources.contains(&t.id)
        }) {
            if let Some(k) = t.key().filter(|k| d.strips.contains(k)) {
                wake_strips.push(k);
            }
        }
        // r50:notes — a track that plays, or hands its notes on, has its source's (ADR 0191);
        // what that one's plug-in generates needs it whole.
        for t in project.tracks.iter().filter(|t| !d.tracks.contains(&t.id)) {
            let Some(f) = project.notes_source(t.id) else {
                continue;
            };
            let whole = f.tap == crate::notes_from::NoteTap::Generated;
            if whole && (d.tracks.contains(&f.track) || d.notes.contains(&f.track)) {
                wake_tracks.push(f.track);
            } else if d.tracks.contains(&f.track) {
                wake_notes.push(f.track);
            }
        }
        // Modulators driving anything that runs.
        let runs = |target: &AutoTarget| -> bool {
            match target {
                AutoTarget::TrackGain(t) | AutoTarget::TrackPan(t) => {
                    !d.tracks.contains(t) && !d.notes.contains(t)
                }
                AutoTarget::Instrument { track, .. }
                | AutoTarget::Firmus { track, .. }
                | AutoTarget::PluginInstrument { track, .. } => !d.instrument_rests(*track),
                AutoTarget::StripGain(s)
                | AutoTarget::StripPan(s)
                | AutoTarget::StripWidth(s)
                | AutoTarget::Send { strip: s, .. } => !d.strips.contains(s),
                AutoTarget::Effect { effect, .. } | AutoTarget::Plugin { effect, .. } => project
                    .effect_host(*effect)
                    .is_some_and(|h| !d.effect_rests(h)),
                _ => true,
            }
        };
        for (host, m) in project.all_modulators() {
            if m.muted || !m.routes.iter().any(|r| runs(&r.target)) {
                continue;
            }
            for (listen, notes) in modulator_sources(project, host, m) {
                let s = match listen {
                    Some(Listen::Strip(s)) => Some(s),
                    Some(Listen::Host) => project.host_listen_strip(host),
                    _ => None,
                };
                if let Some(s) = s.filter(|s| d.strips.contains(s)) {
                    wake_strips.push(s);
                }
                if let Some(t) = notes.filter(|t| d.tracks.contains(t)) {
                    wake_notes.push(t);
                }
            }
        }
        if wake_strips.is_empty() && wake_tracks.is_empty() && wake_notes.is_empty() {
            break;
        }
        for t in wake_notes {
            if d.tracks.remove(&t) {
                d.notes.insert(t);
            }
        }
        // A woken node runs; what it gathers wakes on the next round (it now reaches
        // something live) — a woken playing root plays its render and gathers nothing.
        for s in wake_strips {
            d.strips.remove(&s);
        }
        for t in wake_tracks {
            d.tracks.remove(&t);
            d.notes.remove(&t);
        }
    }
    d
}

/// Whether an automation clip or a modulator moves strip `s`'s send to `to`.
fn send_automated(project: &Project, s: StripId, to: StripId) -> bool {
    let target = AutoTarget::Send { strip: s, to };
    project
        .tracks
        .iter()
        .flat_map(|t| t.clips.iter())
        .any(|c| !c.muted && c.automation.as_ref().is_some_and(|a| a.target == target))
        || project
            .all_modulators()
            .any(|(_, m)| !m.muted && m.routes.iter().any(|r| r.target == target))
}

/// Settle a snapshot whose frozen renders the engine has attached (`FrozenPlay::audio`):
/// a playing frozen strip loses its chain before the width (its render holds it) and is
/// muted while its render is silenced by a solo; the nodes that rest are marked so.
pub fn settle(project: &Project, snapshot: &mut crate::Snapshot) {
    let playing_strip = |s: StripId| {
        snapshot
            .strips
            .iter()
            .find(|x| x.id == s)
            .and_then(|x| x.frozen.as_ref())
            .is_some_and(|f| f.plays())
    };
    let playing_track = |t: TrackId| {
        snapshot
            .tracks
            .iter()
            .find(|x| x.id == t)
            .and_then(|x| x.frozen.as_ref())
            .is_some_and(|f| f.plays())
    };
    let d = dormant(project, &|target| match target {
        FreezeTarget::Strip(s) => playing_strip(s),
        FreezeTarget::Track(t) => playing_track(t),
    });
    for s in &mut snapshot.strips {
        s.rest = d.strips.contains(&s.id);
        // A resting strip's hosted plug-ins are unloaded (`Dormant::effect_rests`): the
        // engine lets their units go too.
        if s.rest {
            s.effects.retain(|e| e.spec.external.is_none());
        }
        if let Some(f) = s.frozen.as_ref().filter(|f| f.plays()) {
            let silenced = f.silenced;
            s.effects.clear();
            s.eq = crate::model::StripEq::default();
            s.phase_invert = false;
            s.swap_channels = false;
            s.fx_enabled = true;
            s.muted |= silenced;
        }
    }
    // The cues' switches (ADR 0093) on a strip playing its render: what they switch
    // before the fader is in the render; mute and solo (silent) act after it, as the
    // strip's own do, with a solo's silencing kept (round 36, the integrated review).
    // r36:record
    let playing: Vec<(usize, bool)> = snapshot
        .strips
        .iter()
        .enumerate()
        .filter_map(|(i, s)| {
            s.frozen
                .as_ref()
                .filter(|f| f.plays())
                .map(|f| (i, f.silenced))
        })
        .collect();
    // The fade a cue makes around its switch (after the render, as live) still comes where
    // the strip's switches changed: a token in the (unused: no insert runs) bypass list
    // flips at each change, so the region differs from the one before exactly then.
    for (i, silenced) in &playing {
        let mut before: Option<crate::mix_scene::SceneStrip> = None;
        let mut token = false;
        for scene in &mut snapshot.mix_scenes {
            let Some(st) = scene.strips.get_mut(*i) else {
                continue;
            };
            if before.as_ref().is_some_and(|b| b != &*st) {
                token = !token;
            }
            before = Some(st.clone());
            st.silent |= *silenced;
            st.phase_invert = false;
            st.swap = false;
            st.fx_enabled = true;
            st.bypass = if token { vec![false] } else { Vec::new() };
            st.eq = crate::model::StripEq::default();
        }
    } // r36:record
    for t in &mut snapshot.tracks {
        t.rest = d.tracks.contains(&t.id);
        t.notes_only = d.notes.contains(&t.id);
        // A hosted instrument that is not run is unloaded (`Dormant::instrument_rests`):
        // the engine lets its unit go (the slot keeps a silent built-in one, never played).
        if d.instrument_rests(t.id) && t.instrument.external().is_some() {
            t.instrument = crate::instrument::InstrumentSpec::default();
        }
    }
    crate::padout::settle_taps(snapshot); // r37:drums — a pad's output rests with its source
}

/// Mark every node of `snapshot` outside `keep` as resting: a freeze's render (or a
/// bounce's) computes only what makes its sound.
pub fn isolate(snapshot: &mut crate::Snapshot, keep: &Region) {
    if keep.whole {
        return;
    }
    for s in &mut snapshot.strips {
        if !keep.strips.contains(&s.id) {
            s.rest = true;
        }
    }
    for t in &mut snapshot.tracks {
        if !keep.tracks.contains(&t.id) && t.tap.is_none() {
            t.rest = true;
        }
    }
    crate::padout::settle_taps(snapshot); // r37:drums — taps follow their source and strip
}

/// What makes the sound of one track through strip `strip`'s chain (a bounce in place
/// with the inserts, ADR 0064): the track, the strip, and what the strip's inserts and the
/// modulators driving them listen to — not the strip's other inputs.
pub fn region_through(project: &Project, track: TrackId, strip: StripId) -> Region {
    let mut r = Region::default();
    if project.track(track).is_some() {
        r.tracks.insert(track);
        r.add_sources(project, track); // r50:notes
    }
    let Some(st) = project.strip(strip) else {
        return r;
    };
    r.strips.insert(strip);
    // r41:fides-input — the strip the track's instrument hears (ADR 0154).
    if let Some(k) = project.track(track).and_then(|t| t.key()) {
        let kr = region(project, FreezeTarget::Strip(k));
        r.absorb(kr);
    }
    for e in &st.effects {
        if let Some(k) = e.sidechain {
            let kr = region(project, FreezeTarget::Strip(k));
            r.absorb(kr);
        }
        if let Some(t) = e.midi_from {
            r.add(t);
            r.add_sources(project, t); // r50:notes
        }
    }
    let inside = r.clone();
    grow_by_modulators(project, &mut r, &|tgt| {
        target_in_strip_region(project, &inside, Some(strip), None, tgt)
    });
    r.add_all_sources(project); // r50:notes
    for s in r.strips.clone() {
        if !inside.strips.contains(&s) {
            let sr = region(project, FreezeTarget::Strip(s));
            r.absorb(sr);
        }
    }
    r
}
