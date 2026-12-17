//! Bounce in place (round 29, ADR 0064): a track — whole, its selected clips, or the time
//! selection — rendered to an audio file and laid back **on a new track right under it**,
//! at the same place, the original muted or removed (the user's choice, remembered).
//!
//! **Source only** renders the track before its own level and balance (its instrument and
//! clips): the new audio track takes the original's level, balance and strip, so the
//! song sounds as before — to the bit, through the same chain. **With the inserts**
//! renders this track alone through its strip's chain up to the width (the strip's other
//! inputs left out): the new track feeds a new strip that takes the old one's width, pan,
//! fader, mute, solo, output and sends. Hosted plug-ins render through `render_units` /
//! `render_instruments`, as an export does; the render is one offline pass at the
//! engine's rate (`cantus_engine::freeze::render`), played from tick 0 as the song plays,
//! its tail kept until it rings out, the latency kept: the clip starts at the range's
//! first tick and the new track reports the latency its frames arrive after
//! (`Track::lateness`, review 2), so what drives it meets them as before.
//!
//! **What goes with it** (review 1): the automation and the modulators of what the bounce
//! takes the place of — the original's level and balance (source), the old strip's fader,
//! pan, width and sends (with the inserts, a whole strip) — drive the new track or strip
//! too; the keys and followers of a strip bounced whole hear the new one; a solo moves with
//! it; the original's other automation is kept when it is removed, and an original whose
//! notes something still hears is muted, never removed. A time selection takes in the notes
//! held across its edges (its edges move out to them: nothing is cut off mid-note).
//!
//! **The project it was made from.** The render is of the project as it was when it
//! started; if what it renders changed meanwhile it is made again (review 1: the cut put an
//! edit back, or an out-of-date render replaced edited clips) — an edit elsewhere does not
//! (review 2: `freeze::region_key` of its region compared).

use crate::app::CantusApp;
use crate::freeze::Want;
use crate::i18n::{t, tf};
use cantus_core::automation::AutoTarget;
use cantus_core::freeze::{self, FreezeTarget};
use cantus_core::modulator::{EnvTrigger, Listen, ModHost, ModSource, Modulator};
use cantus_core::{
    AudioSource, AudioSourceId, ClipId, Command, ModulatorId, Project, StripId, Ticks, Track,
    TrackId,
};
use cantus_engine::freeze::render::{render_tapped, TapOptions, TapPoint};
use cantus_engine::render::RenderProgress;
use std::path::PathBuf;
use std::sync::Arc;

/// Through what a bounce is taken.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Through {
    /// The instrument and the clips, before the track's level (its strip's chain stays).
    Source,
    /// This track through its strip's chain, up to the width.
    Inserts,
    /// A whole strip (the strip menu's): everything it gathers through its chain, up to
    /// the width. The plan's track is where the new track goes (after it).
    Strip(StripId),
}

/// What a bounce takes of the track.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Range {
    /// Every clip on it.
    Track,
    /// These clips.
    Clips(Vec<ClipId>),
    /// What plays between two ticks (the clips there are cut at its edges).
    Time(Ticks, Ticks),
    /// r46:clip-make — *Clip from selection* (ADR 0180): rendered as a bounce of the
    /// selection, laid as a copy beside it (`crate::clip_make::commit`), the original kept.
    Pick(Pick),
}

/// r46:clip-make — what *Clip from selection* takes (ADR 0180), and what becomes of it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Pick {
    /// What plays between two ticks, as [`Range::Time`].
    Time(Ticks, Ticks, Then),
    /// These notes of this clip, as they play in its first pass.
    Notes(ClipId, Vec<cantus_core::NoteId>, Then),
}

/// r46:clip-make — what the rendered selection becomes.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Then {
    /// A clip of its own beside the original.
    Clip,
    /// The source of a made riser (`crate::clip_make::riser`).
    Riser,
}

/// r46:clip-make — where the notes `ids` of `c` sound on the timeline in its first pass:
/// from the first's start to the last's end, inside the clip's window.
pub fn notes_span(c: &cantus_core::Clip, ids: &[cantus_core::NoteId]) -> Option<(Ticks, Ticks)> {
    let pass = c.period().unwrap_or(c.length);
    let origin = c.start - c.offset;
    let picked = c
        .notes
        .iter()
        .filter(|n| ids.contains(&n.id) && n.start >= c.offset && n.start < c.offset + pass);
    let a = picked.clone().map(|n| origin + n.start).min()?;
    let b = picked.map(|n| origin + n.end()).max()?;
    Some((a.max(c.start), b.min(c.end())))
}

/// A bounce asked for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Plan {
    pub track: TrackId,
    pub through: Through,
    pub range: Range,
}

/// A bounce's render on its way, and what the commit needs.
#[derive(Clone, Debug)]
pub struct Prepared {
    pub plan: Plan,
    pub start: Ticks,
    /// A time selection's edges, moved out to the notes held across them.
    edges: Option<(Ticks, Ticks)>,
    /// The file being written.
    pub wav: PathBuf,
    pub rate: u32,
    /// The original's clips the bounce replaces (a track's or chosen clips').
    replaced: Vec<ClipId>,
    /// A key of what the render depends on (`freeze::region_key` of its region): an edit
    /// of it while it renders makes it again, one elsewhere does not (review 2).
    pub(crate) depends: String, // r46:clip-make (read by `clip_make::commit`)
    /// The latency trimmed from its file (frames at `rate`), set by the worker: the new
    /// track keeps it as a delay before its level (`Track::lateness`, review 2, 3).
    pub(crate) latency: Arc<std::sync::atomic::AtomicU64>, // r46:clip-make
    /// A warped clip's render was late at its compile: said as it lands (warp, round 29's
    /// third review).
    pub(crate) late_render: bool, // r46:clip-make
}

/// What a bounce's render depends on: the region it hears (`depends`).
fn region_of(p: &Project, plan: &Plan) -> Option<freeze::Region> {
    let t = p.track(plan.track)?;
    Some(match (plan.through, t.strip) {
        (Through::Strip(s), _) => freeze::region(p, FreezeTarget::Strip(s)),
        (Through::Inserts, Some(s)) => freeze::region_through(p, plan.track, s),
        _ => freeze::region(p, FreezeTarget::Track(plan.track)),
    })
}

/// The key of what `plan` renders, as `p` holds it.
pub(crate) fn depends(p: &Project, plan: &Plan) -> Option<String> {
    region_of(p, plan).map(|r| freeze::region_key(p, &r))
}

/// The strips whose sound reaches strip `s` (itself, and what plays into it by outputs and
/// sends, recursively — not its keys).
fn audio_upstream(p: &Project, s: StripId) -> std::collections::BTreeSet<StripId> {
    let mut seen = std::collections::BTreeSet::new();
    let mut stack = vec![s];
    while let Some(x) = stack.pop() {
        if seen.insert(x) {
            stack.extend(
                p.strips
                    .iter()
                    .filter(|o| o.feeds().any(|f| f == x))
                    .map(|o| o.id),
            );
        }
    }
    seen
}

/// A track that plays a live input — armed, or monitoring its input always — cannot be
/// bounced (review 2: freezing refused it, bouncing muted the input the user heard).
fn live_input(t: &Track) -> bool {
    t.armed
        || t.input
            .as_ref()
            .is_some_and(|i| i.monitor == cantus_core::MonitorMode::On)
}

/// What the original becomes (Settings: `bounce_removes`).
fn removes(app: &CantusApp) -> bool {
    app.settings.bounce_removes
}

/// The sounding clips of a track: playing lane, not muted, notes or audio.
fn sounding(t: &Track) -> impl Iterator<Item = &cantus_core::Clip> {
    t.clips
        .iter()
        .filter(|c| c.lane == 0 && !c.muted && c.automation.is_none())
}

/// Whether `track` can be bounced: there, not held by a freeze (unfreeze it first), not
/// muted (a bounce already replaced it — review 1: a second one doubled it), with
/// something to bounce. The reason, as a status line, otherwise.
pub fn refusal(app: &CantusApp, track: TrackId) -> Option<String> {
    let p = app.project();
    let Some(t) = p.track(track) else {
        return Some(t("bounce.gone"));
    };
    if let Some(owner) = app.freeze_holding_track(track) {
        return Some(tf(
            "bounce.frozen",
            &[("name", &crate::freeze::name_of(p, owner))],
        ));
    }
    if t.muted {
        return Some(tf("bounce.muted", &[("name", &t.name)]));
    }
    // Outboard gear cannot play in an offline render (ADR 0094 §6). r36:external
    if p.external_units
        .iter()
        .any(|u| u.enabled && u.track == track)
    {
        return Some(tf("external.cannot_bounce", &[("name", &t.name)])); // r36:external
    }
    if live_input(t) {
        return Some(tf("bounce.live_input", &[("name", &t.name)]));
    }
    // r50:notes — a track that plays only another's notes has those (written first, `bounce`).
    match receives(p, t) {
        Err(why) => Some(why),
        Ok(receives) if receives || sounding(t).next().is_some() => None,
        Ok(_) => Some(tf("bounce.nothing", &[("name", &t.name)])),
    }
}

/// r50:notes — whether `track` takes notes from another to write into it before it is bounced
/// (ADR 0191), or why it cannot be.
fn receives(p: &Project, track: &Track) -> Result<bool, String> {
    if track.notes_from.is_none() {
        return Ok(false);
    }
    crate::notes_from::before_bounce(p, track.id).map_err(t)
}

/// The tracks whose sound reaches strip `strip`.
fn reaching(p: &Project, strip: StripId) -> Vec<TrackId> {
    let upstream = audio_upstream(p, strip);
    (p.tracks.iter())
        .filter(|t| {
            t.strip.is_some_and(|s| upstream.contains(&s))
                || upstream.iter().any(|s| t.feeds_through_bus(*s))
        })
        .map(|t| t.id)
        .collect()
}

/// r50:notes — those of them that take another track's notes.
fn layers_of(p: &Project, strip: StripId) -> Vec<TrackId> {
    if p.tracks.iter().all(|t| t.notes_from.is_none()) {
        return Vec::new();
    }
    let mut out = reaching(p, strip);
    out.retain(|id| p.track(*id).is_some_and(|t| t.notes_from.is_some()));
    out
}

/// The strip menu's bounce of a whole strip: refused while a freeze holds it, while it is
/// muted, or when nothing it gathers has a clip. The plan otherwise (placed after its first
/// track).
pub fn strip_plan(app: &CantusApp, strip: StripId) -> Result<Plan, String> {
    let p = app.project();
    let name = crate::freeze::name_of(p, FreezeTarget::Strip(strip));
    if let Some(owner) = app.freeze_holding_strip(strip) {
        return Err(tf(
            "bounce.frozen",
            &[("name", &crate::freeze::name_of(p, owner))],
        ));
    }
    if p.strip(strip).is_some_and(|s| s.muted) {
        return Err(tf("bounce.muted", &[("name", &name)]));
    }
    // r37:drums — a pad's strip is one output of a kit (ADR 0100): bounced alone it would
    // replace the kit's clips with one pad. The kit's strip bounces the whole kit. Only a
    // strip made for pads (*Split to strips*, a chain): one of the user's that a pad was sent
    // to bounces as any strip does, the pad in it (review mid-round 40, B-3).
    if let Some(kit) = cantus_core::padout::kit_of_strip(p, strip).and_then(|t| p.track(t)) {
        if kit.strip != Some(strip) {
            return Err(tf(
                "padout.bounce_pad_strip",
                &[("name", &name), ("kit", &kit.name)],
            ));
        }
    }
    // r50:notes — what its layers receive is written into them first: the tracks they take it
    // from are not in the render.
    let layers = layers_of(p, strip);
    for t in layers.iter().filter_map(|id| p.track(*id)) {
        receives(p, t)?;
    }
    let untied = crate::notes_from::untied(p, &layers);
    let r = freeze::region(&untied, FreezeTarget::Strip(strip));
    // A solo inside what it bounces would be lost: the render holds all of it (review 2).
    if let Some(t) = p
        .tracks
        .iter()
        .find(|t| t.soloed && r.tracks.contains(&t.id))
    {
        return Err(tf("bounce.soloed", &[("what", &t.name)]));
    }
    if let Some(s) = p
        .strips
        .iter()
        .find(|s| s.soloed && s.id != strip && r.strips.contains(&s.id))
    {
        return Err(tf(
            "bounce.soloed",
            &[(
                "what",
                &crate::freeze::name_of(p, FreezeTarget::Strip(s.id)),
            )],
        ));
    }
    // A live input anywhere its render would hear — its sound, a key, a note source: the
    // render cannot hold it (review 3: only the tracks whose sound reaches it were asked).
    if let Some(t) = p
        .tracks
        .iter()
        .filter(|t| r.tracks.contains(&t.id))
        .find(|t| live_input(t))
    {
        return Err(tf("bounce.live_input", &[("name", &t.name)]));
    }
    // The tracks whose sound reaches the strip (not its keys' nor its note sources'): a
    // kit's too when one of its pads plays into it (ADR 0117).
    let reaching = reaching(p, strip);
    // Placed after the first of them that sounds.
    let sounds = |t: &&Track| sounding(t).next().is_some() || receives(p, t) == Ok(true);
    let track = p
        .tracks
        .iter()
        .filter(|t| reaching.contains(&t.id))
        .find(sounds)
        .map(|t| t.id)
        .ok_or_else(|| tf("bounce.nothing", &[("name", &name)]))?;
    Ok(Plan {
        track,
        through: Through::Strip(strip),
        range: Range::Track,
    })
}

/// A bounce with the inserts mutes this track's sound in its strip: refused when the strip
/// is something else's key or a modulator follows it, unless the track is all the strip
/// gathers and the whole track is bounced — then they follow the new strip (review 1).
fn key_refusal(p: &Project, plan: &Plan) -> Option<String> {
    let Through::Inserts = plan.through else {
        return None;
    };
    // r46:clip-make — a copy moves nothing the strip keys.
    if matches!(plan.range, Range::Pick(_)) {
        return None;
    }
    let s = p.track(plan.track)?.strip?;
    if !heard_elsewhere(p, s) {
        return None;
    }
    let alone = p.tracks_on_strip(s).all(|t| t.id == plan.track)
        && !p
            .strips
            .iter()
            .any(|o| o.id != s && o.feeds().any(|to| to == s));
    (!(alone && plan.range == Range::Track)).then(|| {
        tf(
            "bounce.key",
            &[("name", &crate::freeze::name_of(p, FreezeTarget::Strip(s)))],
        )
    })
}

/// Whether strip `s` keys an insert or is followed by a modulator.
fn heard_elsewhere(p: &Project, s: StripId) -> bool {
    p.all_effects().any(|(_, e)| e.sidechain == Some(s))
        || p.tracks.iter().any(|t| t.sidechain == Some(s)) // r41:fides-input
        || p.all_modulators()
            .any(|(host, m)| listens(p, host, m) == Some(Listen::Strip(s)))
}

/// What a modulator listens to, its host's resolved (`None`: nothing).
fn listens(p: &Project, host: ModHost, m: &Modulator) -> Option<Listen> {
    let l = match &m.source {
        ModSource::Follower(f) => f.listen,
        ModSource::Envelope(e) => match e.trigger {
            EnvTrigger::Audio { listen, .. } => listen,
            EnvTrigger::Notes { .. } => return None,
        },
        _ => return None,
    };
    Some(match l {
        Listen::Host => p
            .host_listen_strip(host)
            .map_or(Listen::Master, Listen::Strip),
        l => l,
    })
}

/// A clips or time bounce mutes clips: refused while something hears the track's notes
/// (a muted clip sends none — review 2: a gate on them shut); the whole track can be.
fn notes_refusal(p: &Project, plan: &Plan) -> Option<String> {
    // r46:clip-make — a copy leaves the original's notes heard as they were.
    if plan.range == Range::Track
        || matches!(plan.range, Range::Pick(_))
        || !notes_heard(p, plan.track)
    {
        return None;
    }
    let name = p.track(plan.track)?.name.clone();
    Some(tf("bounce.notes_heard", &[("name", &name)]))
}

/// A live input among what the render of a track's bounce hears (a key's track, a note
/// source): it cannot hold it (review 3).
fn live_region_refusal(p: &Project, plan: &Plan) -> Option<String> {
    // r50:notes — the track whose notes it takes is not in it: they are written into it first.
    let untied = crate::notes_from::untied(p, &[plan.track]);
    let r = region_of(&untied, plan)?;
    let t = p
        .tracks
        .iter()
        .filter(|t| t.id != plan.track && r.tracks.contains(&t.id))
        .find(|t| live_input(t))?;
    Some(tf("bounce.live_input", &[("name", &t.name)]))
}

/// The comp seams of `track` (ADR 0058): each seam's crossfade stretch (the seam ± its
/// crossfade) and the windows on either side.
fn seams_of(p: &Project, track: &Track) -> Vec<(Ticks, Ticks, ClipId, ClipId)> {
    let held = cantus_core::warp::held_tempo(p);
    let plays = |c: &&cantus_core::Clip| !c.muted && cantus_core::comp::seam_window(c, &held);
    let mut out = Vec::new();
    for right in track.clips.iter().filter(plays) {
        let x = right
            .audio
            .as_ref()
            .map_or(Ticks::ZERO, |a| a.xfade.min(cantus_core::audio::MAX_XFADE));
        if x <= Ticks::ZERO {
            continue;
        }
        if let Some(left) = track
            .clips
            .iter()
            .filter(plays)
            .find(|l| cantus_core::comp::is_seam(l, right, &held))
        {
            out.push((right.start - x, right.start + x, left.id, right.id));
        }
    }
    out
}

/// The overlap crossfades of `track` (ADR 0070): the stretch a time range's edge must not
/// cut into, and the two clips crossing it. The stretch starts a tick before the overlap
/// (the earlier clip cut where the later starts would no longer reach under it), or at the
/// earlier clip's start.
fn overlaps_of(track: &Track) -> Vec<(Ticks, Ticks, Vec<ClipId>, Vec<ClipId>)> {
    cantus_core::crossfade::overlaps_of_track(track)
        .into_iter()
        .filter(|o| o.curve.is_some())
        .filter_map(|o| {
            let first = track.clip(o.left[0])?;
            Some(((o.from - Ticks(1)).max(first.start), o.to, o.left, o.right))
        })
        .collect()
}

/// A bounce of chosen clips that takes one window of a comp seam and not the other: its
/// crossfade would become a cut (review 3). Likewise one of two clips crossing an overlap
/// (ADR 0070).
fn seam_refusal(p: &Project, plan: &Plan) -> Option<String> {
    let Range::Clips(ids) = &plan.range else {
        return None;
    };
    let t = p.track(plan.track)?;
    let split = |v: Vec<(Ticks, Ticks, ClipId, ClipId)>| {
        v.iter()
            .any(|(_, _, l, r)| ids.contains(l) != ids.contains(r))
    };
    if split(seams_of(p, t)) {
        return Some(tf("bounce.seam", &[("name", &t.name)]));
    }
    // An overlap's two windows (a split's pieces each part of its window): all or none.
    let half = overlaps_of(t).iter().any(|(_, _, l, r)| {
        let all = l.iter().chain(r);
        let n = all.clone().filter(|c| ids.contains(c)).count();
        n > 0 && n < l.len() + r.len()
    });
    half.then(|| tf("clipfx.bounce_overlap", &[("name", &t.name)]))
}

/// Why `plan` cannot be bounced now, if it cannot.
pub(crate) fn plan_refusal(app: &CantusApp, plan: &Plan) -> Option<String> {
    match plan.through {
        Through::Strip(s) => strip_plan(app, s).err(),
        _ => refusal(app, plan.track)
            .or_else(|| key_refusal(app.project(), plan))
            .or_else(|| notes_refusal(app.project(), plan))
            .or_else(|| live_region_refusal(app.project(), plan))
            .or_else(|| seam_refusal(app.project(), plan)),
    }
}

impl CantusApp {
    /// Bounce in place (the track menu, the clip menu, the strip menu): rendered on a
    /// worker, laid back in one undo step.
    pub fn bounce(&mut self, plan: Plan) {
        let refused = plan_refusal(self, &plan);
        if let Some(why) = refused {
            self.set_error(why);
            return;
        }
        // r50:notes — the notes it takes from another track written into it first, a step of
        // its own: the audio holds them, and they do not go on sounding under it (ADR 0191).
        // A copy of some of its own notes leaves the rest as it is.
        let p = self.project();
        let mut layers = match plan.through {
            _ if matches!(plan.range, Range::Pick(_)) => Vec::new(),
            Through::Strip(s) => layers_of(p, s),
            _ => vec![plan.track],
        };
        layers.retain(|id| p.track(*id).is_some_and(|t| receives(p, t) == Ok(true)));
        if !layers.is_empty() && !self.write_received_in(&layers) {
            return;
        }
        crate::freeze::queue(self, Want::Bounce(plan));
    }

    /// The strip menu's *Bounce in place*: the whole strip.
    pub fn bounce_strip(&mut self, strip: StripId) {
        match strip_plan(self, strip) {
            Ok(plan) => self.bounce(plan),
            Err(why) => self.set_error(why),
        }
    }
}

/// The clips of `track` a range takes (playing lane, sounding: notes and audio).
fn clips_in(t: &Track, range: &Range) -> Vec<ClipId> {
    match range {
        Range::Track => sounding(t).map(|c| c.id).collect(),
        Range::Clips(ids) => sounding(t)
            .filter(|c| ids.contains(&c.id))
            .map(|c| c.id)
            .collect(),
        Range::Time(a, b) | Range::Pick(Pick::Time(a, b, _)) => {
            sounding(t) // r46:clip-make
                .filter(|c| c.start < *b && c.end() > *a)
                .map(|c| c.id)
                .collect()
        }
        // r46:clip-make — the clip of the notes.
        Range::Pick(Pick::Notes(clip, _, _)) => sounding(t)
            .filter(|c| c.id == *clip)
            .map(|c| c.id)
            .collect(),
    }
}

/// A time selection's edges moved out to the notes of `track` held across them (to a
/// fixed point): cut there, nothing is cut off mid-note (review 1: a chord held across the
/// start went silent in the bounce).
fn held_edges(p: &Project, track: TrackId, a: Ticks, b: Ticks) -> (Ticks, Ticks) {
    let Some(i) = p.track_index(track) else {
        return (a, b);
    };
    let snap = cantus_core::Snapshot::compile(p, 0);
    let events = &snap.tracks[i].events;
    // Each note's span, a note-on to its note-off.
    let mut spans: Vec<(Ticks, Ticks)> = Vec::new();
    for (k, on) in events.iter().enumerate().filter(|(_, e)| e.is_on()) {
        let off = events[k + 1..]
            .iter()
            .find(|e| !e.is_on() && e.note == on.note && e.pitch == on.pitch)
            .map_or(on.tick, |e| e.tick);
        spans.push((on.tick, off));
    }
    let (mut a, mut b) = (a, b);
    loop {
        let (na, nb) = spans.iter().fold((a, b), |(x, y), (on, off)| {
            (
                if *on < x && *off > x { x.min(*on) } else { x },
                if *on < y && *off > y { y.max(*off) } else { y },
            )
        });
        if (na, nb) == (a, b) {
            return (a, b);
        }
        (a, b) = (na, nb);
    }
}

/// A time selection's edges moved out past the comp seams' crossfades straddling them.
fn seam_edges(p: &Project, track: TrackId, a: Ticks, b: Ticks) -> (Ticks, Ticks) {
    let Some(t) = p.track(track) else {
        return (a, b);
    };
    let mut seams = seams_of(p, t);
    seams.extend(
        overlaps_of(t)
            .into_iter()
            .map(|(lo, hi, l, r)| (lo, hi, l[0], r[0])),
    );
    let (mut a, mut b) = (a, b);
    for (lo, hi, ..) in &seams {
        if *lo < a && a < *hi {
            a = *lo;
        }
        if *lo < b && b < *hi {
            b = *hi;
        }
    }
    (a.max(Ticks::ZERO), b)
}

/// Begin a bounce's render (on a worker).
pub fn start(app: &mut CantusApp, plan: Plan) -> Result<Option<crate::freeze::Job>, String> {
    if let Some(why) = plan_refusal(app, &plan) {
        return Err(why);
    }
    let project = app.project().clone();
    let orig = project
        .track(plan.track)
        .ok_or_else(|| t("bounce.gone"))?
        .clone();
    // A strip's bounce takes every clip of every track it gathers.
    let whole = match plan.through {
        Through::Strip(s) => Some(freeze::region(&project, FreezeTarget::Strip(s))),
        _ => None,
    };
    let taken: Vec<ClipId> = match &whole {
        Some(r) => project
            .tracks
            .iter()
            .filter(|x| r.tracks.contains(&x.id))
            .flat_map(|x| clips_in(x, &plan.range))
            .collect(),
        None => clips_in(&orig, &plan.range),
    };
    if taken.is_empty() {
        return Err(tf("bounce.nothing", &[("name", &orig.name)]));
    }
    let (start, end, edges) = match &plan.range {
        // r46:clip-make — the notes' span; only they play (below).
        Range::Pick(Pick::Notes(clip, ids, _)) => {
            let (a, b) = orig
                .clip(*clip)
                .and_then(|c| notes_span(c, ids))
                .ok_or_else(|| tf("bounce.nothing", &[("name", &orig.name)]))?;
            (a, b, None)
        }
        Range::Time(a, b) | Range::Pick(Pick::Time(a, b, _)) => {
            // Out to the notes held across its edges, and past a comp seam's crossfade
            // straddling one (review 3: the crossfade became a butt splice) — to a fixed
            // point: a seam's edge may land inside a note, and a note's inside a seam.
            let (mut a, mut b) = (*a, *b);
            loop {
                let (na, nb) = held_edges(&project, plan.track, a, b);
                let (na, nb) = seam_edges(&project, plan.track, na, nb);
                if (na, nb) == (a, b) {
                    break;
                }
                (a, b) = (na, nb);
            }
            (a, b, Some((a, b)))
        }
        _ => {
            let cs = project
                .tracks
                .iter()
                .flat_map(|x| x.clips.iter())
                .filter(|c| taken.contains(&c.id));
            let a = cs.clone().map(|c| c.start).min().unwrap_or(Ticks::ZERO);
            let b = cs.map(|c| c.end()).max().unwrap_or(a);
            (a, b, None)
        }
    };
    // The render's project: the track plays what the range takes (a time range: what is
    // inside it, the song playing on), the rest of the song resting, no solo (review
    // 1: a solo elsewhere rendered silence, and the original was then muted). Frozen
    // strips the bounce hears (a key) play their renders, as in the session.
    let mut alone = project.clone();
    freeze::unsolo(&mut alone);
    // r50:notes — its own clips alone: what it takes from another was written into it.
    if whole.is_none() {
        if let Some(t) = alone.track_mut(plan.track) {
            t.notes_from = None;
        }
    }
    // r37:drums — a split kit's track bounces whole (ADR 0100): in the render every pad
    // heard on a strip of its own is back on the kit (its chain kept), which a model 3 kit
    // sums to the bit as it does split; its pads' own strips (faders, inserts, sends) are
    // not in it, and the notice says so. A pad's chain is the instrument's: it is in.
    let by_track = !matches!(plan.through, Through::Strip(_));
    let whole_kit = by_track && cantus_core::padout::merge_in_place(&mut alone, plan.track);
    let chain_ids: Vec<StripId> = if by_track {
        alone
            .track(plan.track)
            .and_then(|t| t.instrument.pulsus())
            .map(|k| {
                k.pads
                    .iter()
                    .filter_map(|x| cantus_core::padout::chain_of(&alone, x))
                    .collect()
            })
            .unwrap_or_default()
    } else {
        Vec::new()
    };
    match edges {
        // A time range: the track cut at its edges and only what is inside played; the
        // song plays on through its tail (review 2: stopped, the tail met still lanes).
        Some((a, b)) => cut_inside(&mut alone, plan.track, a, b),
        None if whole.is_none() => {
            if let Some(tr) = alone.track_mut(plan.track) {
                tr.clips
                    .retain(|c| c.automation.is_some() || taken.contains(&c.id));
            }
        }
        None => {}
    }
    // r46:clip-make — the selected notes alone, the clip ending with the last of them.
    if let Range::Pick(Pick::Notes(clip, ids, _)) = &plan.range {
        if let Some(c) = alone.track_mut(plan.track).and_then(|t| t.clip_mut(*clip)) {
            c.notes.retain(|n| ids.contains(&n.id));
            c.length = (end - c.start).max(Ticks(1));
            c.content_length = None;
        }
    }
    // Before its strip's other inputs are taken out of the render: how late they make
    // what enters its chain live (review 3).
    let planning = alone.clone();
    let (keep, point) = match (plan.through, orig.strip) {
        (Through::Strip(s), _) => (
            whole.clone().unwrap_or_default(),
            TapPoint::Strip(alone.strip_index(s).ok_or_else(|| t("bounce.gone"))?),
        ),
        (Through::Inserts, Some(s)) => {
            let mut keep = freeze::region_through(&alone, plan.track, s);
            // r37:drums — the kit's chains play into its strip: part of this track's sound.
            keep.strips.extend(chain_ids.iter().copied());
            // What runs only for a key or the notes an insert hears is not this track's
            // sound: it does not reach the tap (review 1: it leaked into the bounce).
            for x in &mut alone.tracks {
                if x.id != plan.track && x.strip == Some(s) {
                    x.strip = None;
                }
            }
            for o in &mut alone.strips {
                if o.id != s && !chain_ids.contains(&o.id) {
                    if o.output == Some(s) {
                        o.output = None;
                    }
                    o.sends.retain(|x| x.to != s);
                }
            }
            (
                keep,
                TapPoint::Strip(alone.strip_index(s).ok_or_else(|| t("bounce.gone"))?),
            )
        }
        // r37:drums — a kit whose pads play through chains: its own output and every
        // chain, summed at unity in a strip of the render's own, before the kit's strip.
        _ if !chain_ids.is_empty() => {
            let sum = cantus_core::padout::kit_sum_strip(&mut alone, plan.track)
                .ok_or_else(|| t("bounce.gone"))?;
            (
                freeze::region(&alone, FreezeTarget::Strip(sum)),
                TapPoint::Strip(alone.strip_index(sum).ok_or_else(|| t("bounce.gone"))?),
            )
        }
        // Its source, with what its modulators follow (review 1).
        _ => (
            freeze::region(&alone, FreezeTarget::Track(plan.track)),
            TapPoint::Track(
                alone
                    .track_index(plan.track)
                    .ok_or_else(|| t("bounce.gone"))?,
            ),
        ),
    };
    // A file it plays not there: no bounce of silence (review 2); one back, tried again —
    // the render's compile waits for it (review 3).
    if let Some(file) = crate::freeze::missing_file(app, &keep) {
        return Err(tf("freeze.file_missing", &[("file", &file)]));
    }
    crate::freeze::retry_back(app, &keep);
    let before = app.engine.renders_late();
    // r36:ara — never a bounce of an ARA render older than the state it bakes (ADR 0097).
    app.settle_ara()?;
    let compiled = app.engine.compile_for_render(&alone, 0);
    app.say_late(before);
    let late_render = app.late_since(before);
    let mut snap = (*compiled).clone();
    freeze::isolate(&mut snap, &keep);
    // A file there but not read (undecodable, locked): no bounce of silence either
    // (review 3: only freezes looked at the compiled render).
    if let Some(file) = cantus_engine::freeze::render::missing_file(&snap) {
        return Err(tf("freeze.file_missing", &[("file", &file)]));
    }
    let rate = app.engine.sample_rate.round() as u32;
    // Played from tick 0, as the song plays (review 2: a free LFO's phase).
    let mut opts = TapOptions::bounce(rate, start, end);
    // Through a strip's inserts: what enters its chain waits as long as its other inputs
    // — left out of the render — made it wait live, planned on the whole song as the
    // session runs it (review 3: the live meters said it, zero without a device and the
    // monitoring mode's, and the wait was added after the chain).
    if let (Through::Inserts, Some(s)) = (plan.through, orig.strip) {
        let planned = app.engine.compile_for_render(&planning, 0);
        let mut whole = (*planned).clone();
        freeze::isolate(
            &mut whole,
            &freeze::region(&planning, FreezeTarget::Strip(s)),
        );
        let (fx, inst) = app.plugins.latencies();
        if let Some(i) = planning.strip_index(s) {
            opts.arrive = cantus_engine::freeze::render::strip_arrival(&whole, i, rate, &fx, &inst);
        }
    }

    let dir = app.audio_record_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let label = match plan.through {
        Through::Strip(s) => crate::freeze::name_of(&project, FreezeTarget::Strip(s)),
        _ => orig.name.clone(),
    };
    let (units, insts, _) = crate::freeze::units_for(app, &alone, &snap, keep.whole, false)?;
    let wav = unique(&dir, &label);
    // Written under a name of its own and renamed when whole: a render cut short leaves
    // no file that looks like a bounce (review 1).
    let part = wav.with_extension("wav.part");
    let raw = wav.with_extension("raw.part");
    let progress = Arc::new(RenderProgress::default());
    let p = progress.clone();
    let out = wav.clone();
    let snap = Arc::new(snap);
    let latency = Arc::new(std::sync::atomic::AtomicU64::new(0));
    let late = latency.clone();
    let worker = std::thread::Builder::new()
        .name("cantus-bounce".into())
        .spawn(move || {
            let tapped = render_tapped(snap, point, &opts, units, insts, &p, &raw)?;
            if tapped.frames == 0 {
                return Err(cantus_engine::render::RenderError::Empty);
            }
            // Its file on the grid; the latency it was heard with kept by its new track.
            late.store(tapped.latency as u64, std::sync::atomic::Ordering::Release);
            cantus_engine::freeze::render::write_wav(&tapped, &part, &p)?;
            std::fs::rename(&part, &out).map_err(|e| {
                let _ = std::fs::remove_file(&part);
                cantus_engine::render::RenderError::Wav(hound::Error::IoError(e))
            })?;
            Ok(out)
        })
        .map_err(|e| e.to_string())?;
    if whole_kit {
        app.set_status(tf("padout.bounce_whole", &[("name", &orig.name)])); // r37:drums
    }
    let prepared = Prepared {
        plan: plan.clone(),
        start,
        edges,
        wav,
        rate,
        replaced: taken,
        depends: depends(&project, &plan).unwrap_or_default(),
        latency,
        late_render,
    };
    Ok(Some(crate::freeze::bounce_job(
        app,
        Want::Bounce(plan),
        tf("bounce.job", &[("name", &label)]),
        progress,
        worker,
        prepared,
    )))
}

/// `track` in `p` cut at `a` and `b`, only its sounding clips inside them kept (a time
/// range's render).
fn cut_inside(p: &mut Project, track: TrackId, a: Ticks, b: Ticks) {
    let mut next = p.next_id;
    for at in [a, b] {
        let crossing: Vec<cantus_core::Clip> = p
            .track(track)
            .map(|t| {
                sounding(t)
                    .filter(|c| c.start < at && c.end() > at)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default();
        for c in crossing {
            let mut ids = || {
                let id = next;
                next += 1;
                id
            };
            if let Some(cmds) = cantus_core::clipboard::split(p, track, &c, at, &mut ids) {
                for cmd in cmds {
                    let _ = cmd.apply(p);
                }
            }
        }
    }
    p.next_id = next;
    if let Some(t) = p.track_mut(track) {
        t.clips.retain(|c| {
            c.automation.is_some() || c.lane != 0 || c.muted || (c.start >= a && c.end() <= b)
        });
    }
}

/// A free file name in `dir` for a bounce of `name`.
fn unique(dir: &std::path::Path, name: &str) -> PathBuf {
    let clean: String = name
        .chars()
        .map(|c| match c {
            '<' | '>' | ':' | '"' | '/' | '\\' | '|' | '?' | '*' => '_',
            c if c.is_control() => '_',
            c => c,
        })
        .collect();
    let stem = format!("{} bounce", clean.trim());
    (1..)
        .map(|n| {
            if n == 1 {
                dir.join(format!("{stem}.wav"))
            } else {
                dir.join(format!("{stem} {n}.wav"))
            }
        })
        .find(|p| !p.exists())
        .unwrap_or_else(|| dir.join(format!("{stem}.wav")))
}

/// The commands that cut every sounding clip of `track` that `a` or `b` crosses (review
/// 1: the right half of a clip cut at `a` was not cut again at `b`), from the project as
/// it is now.
fn cuts(app: &mut CantusApp, track: TrackId, a: Ticks, b: Ticks) -> Vec<Command> {
    app.with_ids(|project, ids| {
        let mut scratch = project.clone();
        let mut out = Vec::new();
        for at in [a, b] {
            let crossing: Vec<cantus_core::Clip> = scratch
                .track(track)
                .map(|t| {
                    sounding(t)
                        .filter(|c| c.start < at && c.end() > at)
                        .cloned()
                        .collect()
                })
                .unwrap_or_default();
            for c in crossing {
                if let Some(cmds) = cantus_core::clipboard::split(&scratch, track, &c, at, ids) {
                    for cmd in &cmds {
                        let _ = cmd.clone().apply(&mut scratch);
                    }
                    out.extend(cmds);
                }
            }
        }
        out
    })
}

/// What the bounce takes the place of, as automation targets, and what drives the new
/// track or strip instead: the original's level and balance (`track`), the old strip's
/// fader, pan, width and sends (`strip`).
struct Swap {
    track: Option<(TrackId, TrackId)>,
    strip: Option<(StripId, StripId)>,
}

impl Swap {
    /// `target` moved to the new track or strip, when it is one the bounce replaces.
    fn map(&self, target: &AutoTarget) -> Option<AutoTarget> {
        match (target, self.track, self.strip) {
            (AutoTarget::TrackGain(t), Some((o, n)), _) if *t == o => {
                Some(AutoTarget::TrackGain(n))
            }
            (AutoTarget::TrackPan(t), Some((o, n)), _) if *t == o => Some(AutoTarget::TrackPan(n)),
            (AutoTarget::StripGain(s), _, Some((o, n))) if *s == o => {
                Some(AutoTarget::StripGain(n))
            }
            (AutoTarget::StripPan(s), _, Some((o, n))) if *s == o => Some(AutoTarget::StripPan(n)),
            (AutoTarget::StripWidth(s), _, Some((o, n))) if *s == o => {
                Some(AutoTarget::StripWidth(n))
            }
            (AutoTarget::Send { strip, to }, _, Some((o, n))) if *strip == o => {
                Some(AutoTarget::Send { strip: n, to: *to })
            }
            _ => None,
        }
    }
}

/// A modulator's copy for `host`, driving only `routes`, its sources pinned to what the
/// original heard (its host's notes and audio, resolved where it was).
fn carried(
    p: &Project,
    from: ModHost,
    m: &Modulator,
    id: ModulatorId,
    routes: Vec<cantus_core::ModRoute>,
    strip: Option<(StripId, StripId)>,
) -> Modulator {
    let mut c = m.clone();
    c.id = id;
    c.routes = routes;
    let notes = p.host_notes_track(from);
    let heard = |l: Listen| {
        let l = match l {
            Listen::Host => p
                .host_listen_strip(from)
                .map_or(Listen::Master, Listen::Strip),
            l => l,
        };
        match (l, strip) {
            (Listen::Strip(s), Some((o, n))) if s == o => Listen::Strip(n),
            (l, _) => l,
        }
    };
    match &mut c.source {
        ModSource::Lfo(l) => l.notes = l.notes.or(notes),
        ModSource::Envelope(e) => match &mut e.trigger {
            EnvTrigger::Notes { track } => *track = track.or(notes),
            EnvTrigger::Audio { listen, .. } => *listen = heard(*listen),
        },
        ModSource::Follower(f) => f.listen = heard(f.listen),
        _ => {}
    }
    c
}

/// The commands that carry automation and modulators to the new track or strip (review
/// 1: a fader ride stayed on the muted original, or went with a removed one).
fn carry(
    app: &mut CantusApp,
    p: &Project,
    swap: &Swap,
    onto: TrackId,
    host: ModHost,
) -> Vec<Command> {
    let mut out = Vec::new();
    for t in &p.tracks {
        for c in &t.clips {
            let Some(a) = &c.automation else {
                continue;
            };
            if let Some(target) = swap.map(&a.target) {
                let mut copy = c.clone();
                copy.id = ClipId(app.bus.alloc_id());
                copy.link = None;
                if let Some(a) = copy.automation.as_mut() {
                    a.target = target;
                }
                out.push(Command::InsertClip {
                    track: onto,
                    clip: Box::new(copy),
                });
            }
        }
    }
    let mut copies: Vec<(ModulatorId, ModulatorId)> = Vec::new();
    for (from, m) in p.all_modulators() {
        let routes: Vec<_> = m
            .routes
            .iter()
            .filter_map(|r| {
                swap.map(&r.target).map(|target| cantus_core::ModRoute {
                    target,
                    ..r.clone()
                })
            })
            .collect();
        if routes.is_empty() {
            continue;
        }
        let id = ModulatorId(app.bus.alloc_id());
        copies.push((m.id, id));
        out.push(Command::InsertModulator {
            host,
            index: 0,
            modulator: Box::new(carried(p, from, m, id, routes, swap.strip)),
        });
    }
    out.extend(amounts(app, p, &copies, onto, host, swap.strip));
    out
}

/// What drives the amount of each modulator copied (`old` → `new`) drives the copy's too:
/// its lanes copied onto `onto`, the modulators driving it copied onto `host` (review 3:
/// the copies ran at a fixed depth).
fn amounts(
    app: &mut CantusApp,
    p: &Project,
    copies: &[(ModulatorId, ModulatorId)],
    onto: TrackId,
    host: ModHost,
    strip: Option<(StripId, StripId)>,
) -> Vec<Command> {
    let mut out = Vec::new();
    for (old, new) in copies {
        for t in &p.tracks {
            for c in &t.clips {
                if c.automation
                    .as_ref()
                    .is_some_and(|a| renamed(&a.target, *old, *new).is_some())
                {
                    let mut copy = c.clone();
                    copy.id = ClipId(app.bus.alloc_id());
                    copy.link = None;
                    if let Some(a) = copy.automation.as_mut() {
                        a.target = renamed(&a.target, *old, *new).unwrap_or(a.target.clone());
                    }
                    out.push(Command::InsertClip {
                        track: onto,
                        clip: Box::new(copy),
                    });
                }
            }
        }
        for (from, d) in p.all_modulators() {
            let routes: Vec<_> = d
                .routes
                .iter()
                .filter_map(|r| {
                    renamed(&r.target, *old, *new).map(|target| cantus_core::ModRoute {
                        target,
                        ..r.clone()
                    })
                })
                .collect();
            if routes.is_empty() {
                continue;
            }
            let id = ModulatorId(app.bus.alloc_id());
            out.push(Command::InsertModulator {
                host,
                index: 0,
                modulator: Box::new(carried(p, from, d, id, routes, strip)),
            });
        }
    }
    out
}

/// Whether something still hears `track`'s notes (an insert's note source, a modulator's
/// notes): it is then muted, never removed (review 1).
fn notes_heard(p: &Project, track: TrackId) -> bool {
    p.all_effects().any(|(_, e)| e.midi_from == Some(track))
        || p.notes_followers(track).next().is_some() // r50:notes
        || p.all_modulators().any(|(host, m)| {
            let own = || p.host_notes_track(host) == Some(track);
            match &m.source {
                ModSource::Lfo(l) => {
                    l.retrigger == cantus_core::modulator::Retrigger::Note
                        && l.notes.map_or_else(own, |t| t == track)
                }
                ModSource::Envelope(e) => match e.trigger {
                    EnvTrigger::Notes { track: t } => t.map_or_else(own, |t| t == track),
                    EnvTrigger::Audio { .. } => false,
                },
                _ => false,
            }
        })
}

/// What a removed original keeps (review 1): its automation of anything but its own source
/// and its level and balance moves to the new track, and its modulators driving anything
/// else go there too.
fn rescue(app: &mut CantusApp, p: &Project, orig: TrackId, onto: TrackId) -> Vec<Command> {
    let own = |target: &AutoTarget| match target {
        AutoTarget::TrackGain(t) | AutoTarget::TrackPan(t) => *t == orig,
        AutoTarget::Instrument { track, .. }
        | AutoTarget::Firmus { track, .. }
        | AutoTarget::PluginInstrument { track, .. } => *track == orig,
        _ => false,
    };
    let mut out = Vec::new();
    let mut copies: Vec<(ModulatorId, ModulatorId)> = Vec::new();
    // What rides a rescued modulator's amount is copied to ride the copy's (`amounts`),
    // not moved: its old target goes with the original.
    let rides_amount = |a: &cantus_core::automation::Automation| {
        matches!(a.target, AutoTarget::ModAmount(m) | AutoTarget::ModInput { modulator: m, .. }
            if p.all_modulators().any(|(h, x)| h == ModHost::Track(orig) && x.id == m))
    };
    if let Some(t) = p.track(orig) {
        for c in &t.clips {
            if c.automation
                .as_ref()
                .is_some_and(|a| !own(&a.target) && !rides_amount(a))
            {
                out.push(Command::MoveClipToTrack {
                    from: orig,
                    to: onto,
                    clip: c.id,
                });
            }
        }
    }
    for (from, m) in p.all_modulators() {
        if from != ModHost::Track(orig) {
            continue;
        }
        let routes: Vec<_> = m
            .routes
            .iter()
            .filter(|r| !own(&r.target))
            .cloned()
            .collect();
        if routes.is_empty() {
            continue;
        }
        let id = ModulatorId(app.bus.alloc_id());
        copies.push((m.id, id));
        out.push(Command::InsertModulator {
            host: ModHost::Track(onto),
            index: 0,
            modulator: Box::new(carried(p, from, m, id, routes, None)),
        });
    }
    out.extend(amounts(app, p, &copies, onto, ModHost::Track(onto), None));
    out
}

/// Lay the bounce back: one undo step — when the project is still the one it was made
/// from; made again otherwise (review 1).
pub fn commit(app: &mut CantusApp, prepared: Prepared, wav: PathBuf) {
    // r46:clip-make — *Clip from selection* lays a copy beside the original (ADR 0180).
    if matches!(prepared.plan.range, Range::Pick(_)) {
        return crate::clip_make::commit(app, prepared, wav);
    }
    let plan = prepared.plan.clone();
    // What refused it at its start, asked again: a solo, a note listener, a key added while
    // it rendered (review 3: a solo set meanwhile silenced the song).
    if let Some(why) = plan_refusal(app, &plan) {
        let _ = std::fs::remove_file(&wav);
        app.set_error(why);
        return;
    }
    // Made again only when what it renders changed meanwhile (review 2: any edit anywhere
    // did, and a long bounce never landed while the user worked).
    if depends(app.project(), &plan).as_deref() != Some(prepared.depends.as_str()) {
        let _ = std::fs::remove_file(&wav);
        if app.project().track(plan.track).is_some() {
            app.set_status(t("bounce.again"));
            crate::freeze::queue(app, Want::Bounce(plan));
        } else {
            app.set_error(t("bounce.gone"));
        }
        return;
    }
    let Ok(reader) = hound::WavReader::open(&wav) else {
        app.set_error(tf("bounce.unreadable", &[("file", &wav.display())]));
        let _ = std::fs::remove_file(&wav);
        return;
    };
    let frames = reader.duration() as u64;
    drop(reader);
    let project = app.project().clone();
    let Some(orig) = project.track(plan.track).cloned() else {
        let _ = std::fs::remove_file(&wav);
        return;
    };
    // The cuts, from the project as it is now; after them, the sounding clips inside the
    // range are what the bounce replaces (a muted one was not rendered: kept as it is).
    let mut commands = match prepared.edges {
        Some((a, b)) => cuts(app, plan.track, a, b),
        None => Vec::new(),
    };
    let mut scratch = project.clone();
    for c in &commands {
        let _ = c.clone().apply(&mut scratch);
    }
    let replaced: Vec<ClipId> = match prepared.edges {
        Some((a, b)) => scratch
            .track(plan.track)
            .map(|t| {
                sounding(t)
                    .filter(|c| c.start >= a && c.end() <= b)
                    .map(|c| c.id)
                    .collect()
            })
            .unwrap_or_default(),
        None => prepared.replaced.clone(),
    };
    let source_id = AudioSourceId(app.bus.alloc_id());
    let base = app.audio_base().map(std::path::Path::to_path_buf);
    let whole = match plan.through {
        Through::Strip(s) => Some(s),
        _ => None,
    };
    let label = match whole {
        Some(s) => crate::freeze::name_of(&project, FreezeTarget::Strip(s)),
        None => orig.name.clone(),
    };
    let name = tf("bounce.track_name", &[("name", &label)]);
    commands.push(Command::InsertAudioSource {
        source: AudioSource {
            id: source_id,
            name: name.clone(),
            path: crate::audio_files::stored_path(base.as_deref(), &wav),
            sample_rate: prepared.rate,
            channels: 2,
            frames,
            sha256: None,
            recorded: false,
        },
    });
    // The new track, right under the original — soloed when the original is (review 1:
    // under the original's solo, it was silent).
    let mut track = app.bus.new_track(name.clone());
    track.color = orig.color;
    track.icon = orig.icon;
    track.height = orig.height;
    // A track's solo goes with it; a whole strip's bounce takes only the strip's own (no
    // track inside it can be soloed: refused — review 2).
    track.soloed = orig.soloed && whole.is_none();
    // It keeps, as a delay before its level, the latency what it replaces was heard with
    // (review 2, 3): its level, fader, sends and keys meet the audio as before.
    let late = prepared.latency.load(std::sync::atomic::Ordering::Acquire);
    if late > 0 {
        track.lateness = Some(cantus_core::Lateness {
            frames: late,
            rate: prepared.rate,
        })
        .filter(|l| l.is_valid());
    }
    let through_strip = match (plan.through, orig.strip) {
        (Through::Strip(s), _) => Some(s),
        (Through::Inserts, s) => s,
        _ => None,
    };
    let new_strip: Option<cantus_core::MixerStrip> = match through_strip {
        Some(s) => project.strip(s).map(|old| {
            let mut st = app.bus.new_strip(name.clone());
            st.gain_db = old.gain_db;
            st.pan = old.pan;
            st.width = old.width;
            st.muted = old.muted;
            st.soloed = old.soloed;
            st.output = old.output;
            st.sends = old.sends.clone();
            st.color = old.color;
            st.dock = old.dock;
            st.group = old.group;
            st
        }),
        _ => None,
    };
    match &new_strip {
        Some(st) => track.strip = Some(st.id),
        None => {
            track.strip = orig.strip;
            track.gain_db = orig.gain_db;
            track.pan = orig.pan;
        }
    }
    let new_strip_id = new_strip.as_ref().map(|s| s.id);
    if let Some(st) = new_strip {
        let index = through_strip
            .and_then(|s| project.strip_index(s))
            .map_or(project.strips.len(), |i| i + 1);
        commands.push(Command::InsertStrip {
            index,
            strip: Box::new(st),
        });
    }
    let index = project.track_index(plan.track).map_or(0, |i| i + 1);
    let tid = track.id;
    commands.push(Command::InsertTrack {
        index,
        track: Box::new(track),
    });
    // Rounded up: the clip must not end before the file's last frame (a tick past it
    // plays silence; a tick short would cut the tail).
    let length = crate::audio_files::length_ticks(&project, prepared.start, frames, prepared.rate)
        .max(Ticks(1))
        + Ticks(1);
    let mut clip = app.bus.new_clip(name, prepared.start, length);
    clip.audio = Some(cantus_core::AudioRegion::of(source_id));
    commands.push(Command::InsertClip {
        track: tid,
        clip: Box::new(clip),
    });
    // What drives what the bounce replaces drives the new track or strip too.
    let swap = Swap {
        track: new_strip_id.is_none().then_some((plan.track, tid)),
        strip: through_strip.zip(new_strip_id),
    };
    let host = match new_strip_id {
        Some(s) => ModHost::Strip(s),
        None => ModHost::Track(tid),
    };
    commands.extend(carry(app, &project, &swap, tid, host));
    // A strip bounced whole (or a track that was all its strip gathered): its keys and
    // followers hear the new strip (review 1: the muted old one keyed nothing).
    if let (Some((old, new)), true) = (
        swap.strip,
        whole.is_some() || plan.through == Through::Inserts,
    ) {
        for (strip, e) in project.all_effects() {
            if e.sidechain == Some(old) {
                commands.push(Command::SetEffectSidechain {
                    strip,
                    effect: e.id,
                    source: Some(new),
                });
            }
        }
        // r41:fides-input — and an instrument keyed from it (ADR 0154).
        for t in project.tracks.iter().filter(|t| t.sidechain == Some(old)) {
            commands.push(Command::SetTrackSidechain {
                track: t.id,
                source: Some(new),
            });
        }
        for (host, m) in project.all_modulators() {
            if listens(&project, host, m) == Some(Listen::Strip(old)) {
                let mut m = m.clone();
                match &mut m.source {
                    ModSource::Follower(f) => f.listen = Listen::Strip(new),
                    ModSource::Envelope(e) => {
                        if let EnvTrigger::Audio { listen, .. } = &mut e.trigger {
                            *listen = Listen::Strip(new);
                        }
                    }
                    _ => {}
                }
                commands.push(Command::SetModulator {
                    modulator: Box::new(m),
                });
            }
        }
    }
    // The original: muted or removed (the user's choice); a whole strip, muted. Its solo
    // moved to what replaces it whole.
    let mut remove = removes(app);
    let mut kept = false;
    if remove && notes_heard(&project, plan.track) {
        remove = false;
        kept = true;
    }
    match plan.range {
        _ if whole.is_some() => {
            if let Some(s) = whole {
                commands.push(Command::SetStripMute { id: s, muted: true });
                if project.strip(s).is_some_and(|s| s.soloed) {
                    commands.push(Command::SetStripSolo {
                        id: s,
                        soloed: false,
                    });
                }
            }
        }
        Range::Track if remove => {
            commands.extend(rescue(app, &project, plan.track, tid));
            // r37:drums — a kit's pad strips and chains go with it: the bus does it.
            commands.push(Command::RemoveTrack { id: plan.track });
        }
        Range::Track => {
            commands.push(Command::SetTrackMute {
                id: plan.track,
                muted: true,
            });
            if orig.soloed {
                commands.push(Command::SetTrackSolo {
                    id: plan.track,
                    soloed: false,
                });
            }
        }
        _ => {
            for c in replaced {
                commands.push(if remove {
                    Command::RemoveClip {
                        track: plan.track,
                        clip: c,
                    }
                } else {
                    Command::SetClipMute {
                        track: plan.track,
                        clip: c,
                        muted: true,
                    }
                });
            }
        }
    }
    if app.exec(Command::Batch {
        label_key: "cmd.bounce_in_place".into(),
        commands,
    }) {
        app.select_track(tid);
        // Why "remove" was not done, said with it (review 2: it was overwritten); a
        // warped clip's render late at its compile too (warp, round 29's third review).
        let text = if kept {
            tf(
                "bounce.done_kept",
                &[("name", &label), ("track", &orig.name)],
            )
        } else {
            tf("bounce.done", &[("name", &label)])
        };
        app.say_done(text, prepared.late_render);
    } else {
        let _ = std::fs::remove_file(&wav);
    }
}

/// fxd: `target` on modulator `old`'s amount or one of its inputs, moved onto `new`'s.
fn renamed(target: &AutoTarget, old: ModulatorId, new: ModulatorId) -> Option<AutoTarget> {
    match *target {
        AutoTarget::ModAmount(m) if m == old => Some(AutoTarget::ModAmount(new)),
        AutoTarget::ModInput { modulator, input } if modulator == old => {
            Some(AutoTarget::ModInput {
                modulator: new,
                input,
            })
        }
        _ => None,
    }
}
