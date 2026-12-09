//! r47:recorder — a recorder's take into the song (ADR 0182): *Send to the arrangement*,
//! a drag onto a track, and *Create…* (item 47's made clips over the take).
//!
//! Every placement is one command batch built here from the project alone (the face and
//! the MCP tools run the same function), so it is one undo step whoever asks.
//!
//! **To the frame.** A take keeps where its file's first frame was played, in fractional
//! ticks (`RecTake::at`); its clip is laid as a recording pass lays a take's
//! (`record_pass::Window`): whole ticks for the window, the remainder in the region's
//! `slip_frames`, so the clip plays each frame exactly where it was played.
//!
//! **Where.** *Send* makes a new track right under the recorder's own track:
//! - *Through this strip* ([`SendAs::Through`]): its strip's output goes into the recorder's
//!   strip, so the take is heard through the same effects — right for a take of the dry
//!   input (the recorder first in its chain, what *Auto* picks there).
//! - *Plain clip* ([`SendAs::Plain`]): a track of its own, to the master as every new track
//!   — right for a take that already holds the strip's effects.
//!
//! A recorder on the master sends *Plain* whatever it is set to: the master has no strip
//! a track can play into ([`SendAs::on`]).
//!
//! A take played while the song was stopped has no place on the song: it lands at the
//! playhead. A drag lands where it is dropped, on the track under the pointer.

use cantus_core::fx::strip_rec::{RecTake, SendAs};
use cantus_core::{
    AudioRegion, AudioSourceId, Clip, ClipId, Command, CommandBus, EffectId, StripId, Ticks,
    TrackId,
};

/// What a placement made.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Placed {
    pub track: TrackId,
    pub clip: ClipId,
    /// A new track was made for it.
    pub created: bool,
    /// Its track plays into the recorder's strip.
    pub through: bool,
}

/// Why a placement could not be made: what the status line says (`key`) and an agent is
/// told (`text`).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Refused {
    NoStrip,
    NoRecorder,
    NoTake,
    FileGone,
    Empty,
    NoTrack,
}

impl Refused {
    pub fn key(self) -> &'static str {
        match self {
            Refused::NoStrip => "strip_recorder.err.no_strip",
            Refused::NoRecorder => "strip_recorder.err.no_recorder",
            Refused::NoTake => "strip_recorder.err.no_take",
            Refused::FileGone => "strip_recorder.err.file_gone",
            Refused::Empty => "strip_recorder.err.empty",
            Refused::NoTrack => "strip_recorder.err.no_track",
        }
    }

    pub fn text(self) -> &'static str {
        match self {
            Refused::NoStrip => "the recorder's strip is gone",
            Refused::NoRecorder => "no such recorder on that strip",
            Refused::NoTake => "the recorder holds no such take",
            Refused::FileGone => "the take's file is not in the project's audio pool",
            Refused::Empty => {
                "nothing of the take is left to place (its trim or the selection is empty)"
            }
            Refused::NoTrack => "no such track",
        }
    }
}

/// The frames `[a, b)` of the take's file a placement carries: `sel` (frames of the file)
/// within the trim, or the whole trim.
pub fn span_of(t: &RecTake, sel: Option<(u64, u64)>) -> Option<(u64, u64)> {
    let (a, b) = match sel {
        Some((x, y)) => (x.min(y).max(t.first), x.max(y).min(t.end)),
        None => (t.first, t.end),
    };
    (b > a).then_some((a, b))
}

/// What the placement needs of a take, read once.
struct Ask {
    take: RecTake,
    rate: u32,
    source: AudioSourceId,
    /// Inserts before the recorder (what it hears beyond the strip's input).
    before: usize,
    send: f32,
}

fn ask(bus: &CommandBus, strip: StripId, effect: EffectId, take: u32) -> Result<Ask, Refused> {
    let p = bus.project();
    let chain = p.effects_of(strip).ok_or(Refused::NoStrip)?;
    let before = chain
        .iter()
        .position(|e| e.id == effect)
        .ok_or(Refused::NoRecorder)?;
    let slot = &chain[before];
    let t = slot
        .spec
        .takes
        .as_deref()
        .and_then(|l| l.take(take))
        .cloned()
        .ok_or(Refused::NoTake)?;
    let src = p.audio_source(t.source).ok_or(Refused::FileGone)?;
    Ok(Ask {
        rate: src.sample_rate.max(1),
        source: t.source,
        before,
        send: slot.spec.get("send"),
        take: t,
    })
}

/// The clip that plays frames `[a, b)` of the take's file with its frame 0 at `origin`
/// (fractional ticks), to the frame.
///
/// Its window takes in every frame of the span: the start tick at or before frame `a`, the
/// end at or after frame `b` (a recording pass rounds both, and may lose a few frames at
/// either edge; a take sent back plays whole). The content's whole-tick origin is the tick
/// at or before the file's frame 0, and the fine offset moves the file to the frame.
fn clip_for(bus: &mut CommandBus, q: &Ask, (a, b): (u64, u64), origin: f64) -> Option<Clip> {
    let map = bus.project().tempo_map();
    let rate = f64::from(q.rate);
    let start = map.tick_after_seconds(origin, a as f64 / rate);
    let end = map.tick_after_seconds(origin, b as f64 / rate);
    let w = crate::record_pass::Window { start, end, origin };
    // A hair of slack: a tick a sum lands a rounding error short of is that tick.
    const HAIR: f64 = 1e-6;
    let whole = (origin + HAIR).floor();
    let first = (start + HAIR).floor().max(whole);
    let last = (end - HAIR).ceil();
    if !(first.is_finite() && last.is_finite()) || last <= first {
        return None;
    }
    let (s, len, off) = (
        Ticks(first as i64),
        Ticks((last - first) as i64),
        Ticks((first - whole) as i64),
    );
    let mut region = AudioRegion::of(q.source);
    region.gain_db = q.take.gain_db;
    region.slip_frames = w.slip_frames_in(s, off, &map, q.rate);
    let mut clip = bus.new_clip(q.take.name.clone(), s, len);
    clip.offset = off;
    clip.audio = Some(region);
    Some(clip)
}

/// Where the take's frame 0 lies so frame `a` lands at `at` (a drop, or the playhead).
fn origin_for(bus: &CommandBus, q: &Ask, a: u64, at: Ticks) -> f64 {
    let map = bus.project().tempo_map();
    map.tick_after_seconds(at.0 as f64, -(a as f64) / f64::from(q.rate))
}

/// *Send to the arrangement*: the take (or `sel` of it) on a new track under the
/// recorder's own, where it was played (`playhead` for a take played stopped), as `how`
/// says (`None`: the recorder's own choice, *Auto* by its place in the chain).
#[allow(clippy::too_many_arguments)]
pub fn send_commands(
    bus: &mut CommandBus,
    strip: StripId,
    effect: EffectId,
    take: u32,
    sel: Option<(u64, u64)>,
    how: Option<SendAs>,
    playhead: Ticks,
) -> Result<(Vec<Command>, Placed), Refused> {
    let q = ask(bus, strip, effect, take)?;
    let span = span_of(&q.take, sel).ok_or(Refused::Empty)?;
    let origin = match q.take.at {
        Some(at) => at,
        None => origin_for(bus, &q, span.0, playhead),
    };
    // On the master *Through* is *Plain*, asked or chosen (it has no strip to play into).
    let how = match how.unwrap_or_else(|| SendAs::of(q.send, q.before)) {
        SendAs::Through if strip.is_master() => SendAs::Plain,
        how => how,
    };
    let mut commands = Vec::new();
    let mut track = bus.new_track(q.take.name.clone());
    let through = how == SendAs::Through;
    if through {
        // Its own strip, into the recorder's: a new one when every strip is taken.
        let own = match track.strip {
            Some(s) => s,
            None => {
                let s = bus.new_strip(q.take.name.clone());
                let id = s.id;
                commands.push(Command::InsertStrip {
                    index: bus.project().strips.len(),
                    strip: Box::new(s),
                });
                track.strip = Some(id);
                id
            }
        };
        commands.push(Command::SetStripOutput {
            id: own,
            output: Some(strip),
        });
    }
    let p = bus.project();
    if let Some(c) = p
        .tracks
        .iter()
        .find(|t| t.strip == Some(strip))
        .map(|t| t.color)
    {
        track.color = c;
    }
    let index = p
        .tracks
        .iter()
        .position(|t| t.strip == Some(strip))
        .map_or(p.tracks.len(), |i| i + 1);
    let tid = track.id;
    let clip = clip_for(bus, &q, span, origin).ok_or(Refused::Empty)?;
    let cid = clip.id;
    // The track first: its strip's route needs no track, but its clip does.
    commands.insert(
        0,
        Command::InsertTrack {
            index,
            track: Box::new(track),
        },
    );
    commands.push(Command::InsertClip {
        track: tid,
        clip: Box::new(clip),
    });
    Ok((
        commands,
        Placed {
            track: tid,
            clip: cid,
            created: true,
            through,
        },
    ))
}

/// A drag of the take (or `sel` of it) dropped on `track` at `at`: its first frame there.
pub fn drop_commands(
    bus: &mut CommandBus,
    strip: StripId,
    effect: EffectId,
    take: u32,
    sel: Option<(u64, u64)>,
    track: TrackId,
    at: Ticks,
) -> Result<(Vec<Command>, Placed), Refused> {
    let q = ask(bus, strip, effect, take)?;
    if bus.project().track(track).is_none() {
        return Err(Refused::NoTrack);
    }
    let span = span_of(&q.take, sel).ok_or(Refused::Empty)?;
    let origin = origin_for(bus, &q, span.0, at.max(Ticks::ZERO));
    let clip = clip_for(bus, &q, span, origin).ok_or(Refused::Empty)?;
    let cid = clip.id;
    Ok((
        vec![Command::InsertClip {
            track,
            clip: Box::new(clip),
        }],
        Placed {
            track,
            clip: cid,
            created: false,
            through: false,
        },
    ))
}

/// *Create…*: a made clip (item 47's riser, ADR 0180) over the take (or `sel` of it) on a
/// new track under the recorder's, anchored where the take plays (or at the playhead); the
/// make panel then offers every kind. The commands and the clip.
pub fn make_commands(
    app: &mut crate::app::CantusApp,
    strip: StripId,
    effect: EffectId,
    take: u32,
    sel: Option<(u64, u64)>,
) -> Result<(Vec<Command>, Placed), Refused> {
    let q = ask(&app.bus, strip, effect, take)?;
    let span = span_of(&q.take, sel).ok_or(Refused::Empty)?;
    let playhead = app.engine.position();
    let origin = match q.take.at {
        Some(at) => at,
        None => origin_for(&app.bus, &q, span.0, playhead),
    };
    let map = app.project().tempo_map();
    let rate = f64::from(q.rate);
    let anchor = (
        Ticks(map.tick_after_seconds(origin, span.0 as f64 / rate).round() as i64),
        Ticks(map.tick_after_seconds(origin, span.1 as f64 / rate).round() as i64),
    );
    let project = app.project().clone();
    let name = crate::i18n::tf("clip_make.riser_name", &[("name", &q.take.name)]);
    let bars = cantus_core::make::PRESETS[0].bars;
    let clip = crate::clip_make::made_clip(
        app,
        &project,
        q.source,
        (span.0 as i64, span.1 as i64),
        q.rate,
        anchor,
        crate::clip_make::default_riser(),
        bars,
        name.clone(),
    );
    let mut track = app.bus.new_track(name);
    if let Some(t) = project.tracks.iter().find(|t| t.strip == Some(strip)) {
        track.color = t.color;
    }
    let index = project
        .tracks
        .iter()
        .position(|t| t.strip == Some(strip))
        .map_or(project.tracks.len(), |i| i + 1);
    let (tid, cid) = (track.id, clip.id);
    Ok((
        vec![
            Command::InsertTrack {
                index,
                track: Box::new(track),
            },
            Command::InsertClip {
                track: tid,
                clip: Box::new(clip),
            },
        ],
        Placed {
            track: tid,
            clip: cid,
            created: true,
            through: false,
        },
    ))
}
