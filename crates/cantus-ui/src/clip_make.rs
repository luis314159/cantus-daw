//! **A clip from a selection, and made clips** (round 46, ADR 0180).
//!
//! *Clip from selection* turns a time range of audio, or the selected notes of an
//! instrument's clip, into a new audio clip in one undo step. The render is bounce's
//! (`crate::bounce`, `Range::Pick`): one offline pass played from tick 0, the latency kept,
//! notes through their instrument and its strip's inserts, audio before its track's level.
//! The copy lands on a new track right under the source's, where the selection plays, the
//! original untouched — and muted ([`NEW_CLIP_MUTED`]) so nothing plays twice.
//!
//! *Make… riser* (`riser` below) lays a **made** clip (`cantus_core::make`): a riser over a
//! window of a source, aimed to end on the next section; the panel
//! (`views::clip_make_panel`) edits it. Every choice of the ADR's questions (the owner's
//! answers, 2026-12-07) is one constant here or in `cantus_core::make`.

use crate::app::CantusApp;
use crate::bounce::{Pick, Plan, Range, Then, Through};
use crate::i18n::{t, tf};
use cantus_core::make::{Make, MakeKind};
use cantus_core::{AudioSource, AudioSourceId, ClipId, Command, Ticks, TrackId};
use std::path::PathBuf;

/// Q1 (the owner's C1, 2026-12-07: A): the copy starts muted, so nothing plays twice.
pub const NEW_CLIP_MUTED: bool = true;
/// The owner's C10 (2026-12-07: A): a made clip laid where its selection plays (a reverse, a
/// tape stop, a reverse swell) starts muted ([`lay_kind`]).
pub const WHERE_IT_PLAYS_MUTED: bool = true;
/// Q4 (the owner's C4, 2026-12-07): audio is taken before its track's effects (bounce's
/// `Source`).
pub const AUDIO_THROUGH_EFFECTS: bool = false;

/// What the selection is, as the app holds it now: the piano roll's selected notes (when
/// the notes were chosen last), else the time selection over the selected track, else the
/// selected clip's window.
pub fn current_pick(app: &CantusApp, then: Then) -> Option<(TrackId, Pick)> {
    let track = app.selected_track?;
    let t = app.project().track(track)?;
    if app.focus == crate::app::EditFocus::PianoRoll && !app.selected_notes.is_empty() {
        if let Some(c) = app.selected_clip.and_then(|c| t.clip(c)) {
            if c.audio.is_none() {
                return Some((track, Pick::Notes(c.id, app.selected_notes.clone(), then)));
            }
        }
    }
    if let Some((a, b)) = app.time_selection.filter(|(a, b)| b > a) {
        return Some((track, Pick::Time(a, b, then)));
    }
    let c = app.selected_clip.and_then(|c| t.clip(c))?;
    Some((track, Pick::Time(c.start, c.end(), then)))
}

/// The plan of a pick: notes through their strip's inserts, audio before its level.
pub fn plan_of(app: &CantusApp, track: TrackId, pick: Pick) -> Plan {
    let through = match (&pick, app.project().track(track).and_then(|t| t.strip)) {
        (Pick::Notes(..), Some(_)) => Through::Inserts,
        (Pick::Time(..), Some(_)) if AUDIO_THROUGH_EFFECTS => Through::Inserts,
        _ => Through::Source,
    };
    Plan {
        track,
        through,
        range: Range::Pick(pick),
    }
}

impl CantusApp {
    /// *Clip from selection* (the menus and Alt+Shift+C): rendered on bounce's worker, laid
    /// as a copy beside the original in one undo step.
    pub fn clip_from_selection(&mut self) {
        match current_pick(self, Then::Clip) {
            Some((track, pick)) => {
                let plan = plan_of(self, track, pick);
                self.bounce(plan);
            }
            None => self.set_status(t("clip_make.need_selection")),
        }
    }

    /// *Clip from selection* of `pick` on `track` (the menus that know what they act on).
    pub fn clip_from(&mut self, track: TrackId, pick: Pick) {
        let plan = plan_of(self, track, pick);
        self.bounce(plan);
    }
}

/// Lay a rendered selection (bounce's worker landed): a copy on a new track under the
/// original, or the source of a made riser. One undo step.
pub fn commit(app: &mut CantusApp, prepared: crate::bounce::Prepared, wav: PathBuf) {
    let plan = prepared.plan.clone();
    if let Some(why) = crate::bounce::plan_refusal(app, &plan) {
        let _ = std::fs::remove_file(&wav);
        app.set_error(why);
        return;
    }
    if crate::bounce::depends(app.project(), &plan).as_deref() != Some(prepared.depends.as_str()) {
        let _ = std::fs::remove_file(&wav);
        app.set_status(t("bounce.again"));
        crate::freeze::queue(app, crate::freeze::Want::Bounce(plan));
        return;
    }
    let Ok(reader) = hound::WavReader::open(&wav) else {
        app.set_error(tf("bounce.unreadable", &[("file", &wav.display())]));
        let _ = std::fs::remove_file(&wav);
        return;
    };
    let frames = u64::from(reader.duration());
    drop(reader);
    let project = app.project().clone();
    let Some(orig) = project.track(plan.track).cloned() else {
        let _ = std::fs::remove_file(&wav);
        return;
    };
    let then = match &plan.range {
        Range::Pick(Pick::Time(_, _, then) | Pick::Notes(_, _, then)) => *then,
        _ => Then::Clip,
    };
    let label = match &plan.range {
        Range::Pick(Pick::Notes(c, ..)) => {
            orig.clip(*c).map_or(orig.name.clone(), |c| c.name.clone())
        }
        _ => orig.name.clone(),
    };
    let name = tf("clip_make.track_name", &[("name", &label)]);
    let mut commands = Vec::new();
    let source_id = AudioSourceId(app.bus.alloc_id());
    let base = app.audio_base().map(std::path::Path::to_path_buf);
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
    let mut track = app.bus.new_track(name.clone());
    track.color = orig.color;
    track.icon = orig.icon;
    let late = prepared.latency.load(std::sync::atomic::Ordering::Acquire);
    if late > 0 && then == Then::Clip {
        track.lateness = Some(cantus_core::Lateness {
            frames: late,
            rate: prepared.rate,
        })
        .filter(|l| l.is_valid());
    }
    // Before the level: the copy plays through the original's strip at its level and
    // balance. Through the inserts: a strip of its own that sounds as the original's after
    // its chain (its fader, pan, width, output and sends), as a bounce's.
    match (plan.through, orig.strip.and_then(|s| project.strip(s))) {
        (Through::Inserts, Some(old)) => {
            let mut st = app.bus.new_strip(name.clone());
            st.gain_db = old.gain_db;
            st.pan = old.pan;
            st.width = old.width;
            st.output = old.output;
            st.sends = old.sends.clone();
            st.color = old.color;
            st.dock = old.dock;
            track.strip = Some(st.id);
            let index = project
                .strip_index(old.id)
                .map_or(project.strips.len(), |i| i + 1);
            commands.push(Command::InsertStrip {
                index,
                strip: Box::new(st),
            });
        }
        _ => {
            track.strip = orig.strip;
            track.gain_db = orig.gain_db;
            track.pan = orig.pan;
        }
    }
    let tid = track.id;
    let index = project.track_index(plan.track).map_or(0, |i| i + 1);
    commands.push(Command::InsertTrack {
        index,
        track: Box::new(track),
    });
    let length = crate::audio_files::length_ticks(&project, prepared.start, frames, prepared.rate)
        .max(Ticks(1))
        + Ticks(1);
    let clip = match then {
        Then::Clip => {
            let mut clip = app.bus.new_clip(name, prepared.start, length);
            clip.audio = Some(cantus_core::AudioRegion::of(source_id));
            clip.muted = NEW_CLIP_MUTED;
            clip
        }
        Then::Riser => {
            let anchor = (prepared.start, prepared.start + length);
            let bars = cantus_core::make::PRESETS[0].bars;
            made_clip(
                app,
                &project,
                source_id,
                (0, frames as i64),
                prepared.rate,
                anchor,
                default_riser(),
                bars,
                name,
            )
        }
    };
    let cid = clip.id;
    commands.push(Command::InsertClip {
        track: tid,
        clip: Box::new(clip),
    });
    app.exec(Command::Batch {
        label_key: match then {
            Then::Clip => "cmd.clip_make.clip".into(),
            Then::Riser => "cmd.clip_make.riser".into(),
        },
        commands,
    });
    app.select_clip(tid, cid);
    let text = match then {
        Then::Clip => tf("clip_make.done", &[("name", &label)]),
        Then::Riser => {
            crate::views::clip_make_panel::open(app, tid, cid, true);
            tf("clip_make.riser_done", &[("name", &label)])
        }
    };
    app.say_done(text, prepared.late_render);
}

/// Where a made clip of `kind` goes for a selection `anchor` (its first and last tick):
/// `(start, length, seconds, beat_s)`. A kind measured in bars ends on `aim`'s target after
/// the selection (else right after it); a window-long kind lies where the selection plays
/// (a swell's tail before it). `window_s` is the window's length in seconds.
pub fn place(
    project: &cantus_core::Project,
    playhead: Ticks,
    anchor: (Ticks, Ticks),
    kind: &MakeKind,
    bars: u32,
    window_s: f64,
    aim: cantus_core::make::Aim,
) -> (Ticks, Ticks, f64, f64) {
    let tm = project.tempo_map();
    match kind.kind().length() {
        cantus_core::make::Length::Bars => {
            let bar = project.time_signature.ticks_per_bar();
            let len = Ticks(bar.0 * i64::from(bars.max(1)));
            let end = cantus_core::make::aim_end(project, anchor.1, playhead, aim)
                .unwrap_or(anchor.1 + len);
            let start = (end - len).max(Ticks::ZERO);
            let end = start + len;
            let seconds = tm.seconds_at(end.0 as f64) - tm.seconds_at(start.0 as f64);
            let beat_s = 60.0 / tm.bpm_at(start.0 as f64).max(1.0);
            (start, len, seconds, beat_s)
        }
        cantus_core::make::Length::Window => {
            let beat_s = 60.0 / tm.bpm_at(anchor.0 .0 as f64).max(1.0);
            let (pre, body) = match kind {
                MakeKind::Swell(s) => (s.beats * beat_s, if s.with_note { window_s } else { 0.0 }),
                _ => (0.0, window_s),
            };
            let at = tm.seconds_at(anchor.0 .0 as f64);
            let start = Ticks(tm.tick_at_seconds((at - pre).max(0.0)).round() as i64);
            let seconds = pre + body;
            let end = tm.tick_after_seconds(start.0 as f64, seconds).ceil() as i64;
            (start, Ticks((end - start.0).max(1)), seconds, beat_s)
        }
    }
}

/// The selection a made clip was made for, read back from where it lies (the panel's tabs
/// lay another kind for the same selection).
pub fn anchor_of(
    project: &cantus_core::Project,
    clip: &cantus_core::Clip,
    make: &Make,
) -> (Ticks, Ticks) {
    // Where its window plays, when a clip of the song plays it: the selection itself.
    if let Some(w) = window_at(project, make) {
        return w;
    }
    let tm = project.tempo_map();
    match &make.kind {
        MakeKind::Swell(s) => {
            let at = tm
                .tick_after_seconds(clip.start.0 as f64, s.beats * make.beat_s)
                .round() as i64;
            (Ticks(at), clip.end())
        }
        MakeKind::Reverse | MakeKind::TapeStop(_) => (clip.start, clip.end()),
        _ => (clip.start, clip.end()),
    }
}

/// A made clip of `kind` over `from` (frames of `source`, whose own rate is `source_rate`),
/// for the selection `anchor`, `bars` long when its kind is measured in bars.
#[allow(clippy::too_many_arguments)]
pub fn made_clip(
    app: &mut CantusApp,
    project: &cantus_core::Project,
    source: AudioSourceId,
    from: (i64, i64),
    source_rate: u32,
    anchor: (Ticks, Ticks),
    kind: MakeKind,
    bars: u32,
    name: String,
) -> cantus_core::Clip {
    let window_s = (from.1 - from.0) as f64 / f64::from(source_rate.max(1));
    let playhead = app.engine.position();
    let (start, len, seconds, beat_s) = place(
        project,
        playhead,
        anchor,
        &kind,
        bars,
        window_s,
        cantus_core::make::DEFAULT_AIM,
    );
    let mut clip = app.bus.new_clip(name, start, len);
    let mut region = cantus_core::AudioRegion::of(source);
    region.make = Some(Box::new(Make {
        kind,
        from,
        seconds,
        beat_s,
    }));
    clip.audio = Some(region);
    clip
}

/// The default riser (the first preset's).
pub fn default_riser() -> MakeKind {
    cantus_core::make::Kind::Riser.default_make()
}

/// The clip a made clip's panel edits, if it is still there and still made.
pub fn made(app: &CantusApp, track: TrackId, clip: ClipId) -> Option<Make> {
    let c = app.project().track(track)?.clip(clip)?;
    c.audio.as_ref()?.make.as_deref().cloned()
}

/// The source window `[a, b)` of `track` reads, when it is a plain stretch of one file: one
/// audio clip covering it that plays its file untouched (no gain, fades, envelope, pitch,
/// warp, reverse, loop or make) — the riser then reads the file itself, no copy written.
pub fn plain_window(
    app: &CantusApp,
    track: TrackId,
    a: Ticks,
    b: Ticks,
) -> Option<(AudioSourceId, (i64, i64))> {
    let p = app.project();
    let t = p.track(track)?;
    let c = t
        .clips
        .iter()
        .find(|c| c.lane == 0 && !c.muted && c.start <= a && c.end() >= b && c.audio.is_some())?;
    let r = c.audio.as_ref()?;
    let plain = r.gain_db == 0.0
        && r.fade_in == Ticks::ZERO
        && r.fade_out == Ticks::ZERO
        && !r.reverse
        && r.pitch.is_none()
        && r.warp.is_none()
        && r.gain_env.is_none()
        && r.ara.is_none()
        && r.make.is_none()
        && c.period().is_none();
    if !plain {
        return None;
    }
    let src = p.audio_source(r.source)?;
    let tm = p.tempo_map();
    let origin = tm.seconds_at((c.start - c.offset).0 as f64);
    let frame = |tick: Ticks| {
        ((tm.seconds_at(tick.0 as f64) - origin) * f64::from(src.sample_rate)).round() as i64
            + i64::from(r.slip_frames)
    };
    let (fa, fb) = (frame(a).max(0), frame(b).min(src.frames as i64));
    (fb > fa).then_some((r.source, (fa, fb)))
}

impl CantusApp {
    /// *Make… riser* (the menus): a made riser over the selection, on a new track under its
    /// own, aimed to end on the next section; its panel opens. A plain stretch of one file
    /// is read where it is; anything else is rendered first (*Clip from selection*'s path).
    pub fn make_riser(&mut self) {
        let Some((track, pick)) = current_pick(self, Then::Riser) else {
            self.set_status(t("clip_make.need_selection"));
            return;
        };
        if let Pick::Time(a, b, _) = pick {
            if let Some((source, from)) = plain_window(self, track, a, b) {
                return lay_riser(self, track, source, from, (a, b));
            }
        }
        self.clip_from(track, pick);
    }
}

/// A made riser over `from` of `source`, on a new track right under `track`, after `after`.
pub(crate) fn lay_riser(
    app: &mut CantusApp,
    track: TrackId,
    source: AudioSourceId,
    from: (i64, i64),
    anchor: (Ticks, Ticks),
) {
    let project = app.project().clone();
    let Some(orig) = project.track(track).cloned() else {
        return;
    };
    let name = tf("clip_make.riser_name", &[("name", &orig.name)]);
    let rate = project
        .audio_source(source)
        .map_or(48_000, |s| s.sample_rate);
    let bars = cantus_core::make::PRESETS[0].bars;
    let clip = made_clip(
        app,
        &project,
        source,
        from,
        rate,
        anchor,
        default_riser(),
        bars,
        name.clone(),
    );
    let mut nt = app.bus.new_track(name);
    nt.color = orig.color;
    nt.strip = orig.strip;
    nt.gain_db = orig.gain_db;
    nt.pan = orig.pan;
    let (tid, cid) = (nt.id, clip.id);
    let index = project.track_index(track).map_or(0, |i| i + 1);
    app.exec(Command::Batch {
        label_key: "cmd.clip_make.riser".into(),
        commands: vec![
            Command::InsertTrack {
                index,
                track: Box::new(nt),
            },
            Command::InsertClip {
                track: tid,
                clip: Box::new(clip),
            },
        ],
    });
    app.select_clip(tid, cid);
    crate::views::clip_make_panel::open(app, tid, cid, true);
    app.set_status(tf("clip_make.riser_done", &[("name", &orig.name)]));
}

/// Lay `kind` on the made clip `clip` for the selection it was made for (its anchor),
/// `bars` long when its kind is measured in bars, ending on `end` when given (else on
/// `aim`'s target): its place, its length and its make, one undo step — the panel's tabs,
/// presets, length and *Aim again*.
pub fn lay_kind(
    app: &mut CantusApp,
    track: TrackId,
    clip: ClipId,
    aim: cantus_core::make::Aim,
    kind: MakeKind,
    bars: u32,
    end: Option<Ticks>,
) -> bool {
    let p = app.project().clone();
    let Some(c) = p.track(track).and_then(|t| t.clip(clip)) else {
        return false;
    };
    let Some(make) = c.audio.as_ref().and_then(|a| a.make.as_deref()).cloned() else {
        return false;
    };
    let rate = c
        .audio
        .as_ref()
        .and_then(|a| p.audio_source(a.source))
        .map_or(48_000, |s| s.sample_rate);
    let mut anchor = anchor_of(&p, c, &make);
    if let Some(e) = end {
        anchor = (anchor.0, e);
    }
    let head = app.engine.position();
    let (start, length, seconds, beat_s) =
        place(&p, head, anchor, &kind, bars, make.window_s(rate), aim);
    let mut m = make.clone();
    m.kind = kind;
    m.seconds = seconds;
    m.beat_s = beat_s;
    if !m.is_valid() {
        return false;
    }
    // The owner's C10 (2026-12-07): a kind laid where the selection plays (a reverse, a tape
    // stop, a reverse swell) starts muted, as *Clip from selection*'s copy does — nothing
    // plays twice; one laid before the next section (a riser, a downlifter, a stutter)
    // sounds. Only a change between the two places mutes or unmutes: within one, the
    // user's own choice stays.
    let lies_on = |k: &MakeKind| k.kind().length() == cantus_core::make::Length::Window;
    let muted = match (lies_on(&make.kind), lies_on(&m.kind)) {
        (false, true) => Some(WHERE_IT_PLAYS_MUTED),
        (true, false) => Some(false),
        _ => None,
    }
    .filter(|&want| want != c.muted);
    let mut commands = vec![
        Command::SetClipBounds {
            track,
            clip,
            start,
            length,
        },
        Command::SetClipMake {
            track,
            clip,
            make: Some(Box::new(m)),
            merge: 0,
        },
    ];
    if let Some(muted) = muted {
        commands.push(Command::SetClipMute { track, clip, muted });
    }
    app.exec(Command::Batch {
        label_key: "cmd.make.length".into(),
        commands,
    })
}

/// Where the window a make reads plays in the song: through the clip (not made) that plays
/// its source, if one does.
pub fn window_at(p: &cantus_core::Project, make: &Make) -> Option<(Ticks, Ticks)> {
    let made_src = p.tracks.iter().flat_map(|t| t.clips.iter()).find_map(|m| {
        let r = m.audio.as_ref()?;
        (r.make.as_deref() == Some(make)).then_some(r.source)
    })?;
    let (c, a) = p.tracks.iter().flat_map(|t| t.clips.iter()).find_map(|c| {
        let a = c.audio.as_ref()?;
        (a.make.is_none() && a.source == made_src).then_some((c, a))
    })?;
    let src = p.audio_source(a.source)?;
    let tm = p.tempo_map();
    let origin = tm.seconds_at((c.start - c.offset).0 as f64);
    let rate = f64::from(src.sample_rate.max(1));
    let tick = |f: i64| {
        let secs = origin + (f - i64::from(a.slip_frames)) as f64 / rate;
        Ticks(tm.tick_at_seconds(secs).round() as i64)
    };
    Some((tick(make.from.0), tick(make.from.1)))
}
