//! The recorder on the strip (round 47, ADR 0182): its parameter model and its takes.
//! Owned by the `recorder` builder; nothing else edits this file.
//!
//! **An insert that records what reaches its slot** and passes the sound through untouched
//! — to the bit, whatever is set. Placed first it records the strip's input, last the
//! strip's sound after its effects; its face names what comes before it («graba: entrada +
//! 2 efectos»). **Always listening**: while the live engine runs it keeps the last
//! `minutes` of what reached it in memory, so a take played without pressing record is
//! still there (`cantus_engine::fx::strip_rec`). A render, a freeze, a stem or an export
//! never records (the engine gives a rendering unit no memory).
//!
//! Keys are forever once shipped. **No key changes a sample**: they are the face's.
//!
//! | Key | What | Range | Default |
//! |---|---|---|---|
//! | `listen` | always listening: keep the last minutes in memory | off / on | on |
//! | `minutes` | how much it keeps | 1 … 30 min | 5 |
//! | `thr` | *Arm*: recording starts when the sound first passes this level | −60 … 0 dB | −40 |
//! | `send` | *Send to the arrangement*: on a new track through this strip, or as a plain clip on a track of its own (*Auto*: through this strip when nothing comes before the recorder) | auto / through / plain | auto |
//!
//! **The takes** ([`Takes`], `EffectSpec::takes`): each a file in the project's audio pool
//! (an `AudioSource`, so saving brings it into the project's `Audio` folder and *Remove
//! unused audio* keeps it), where on the song it was played, its trim and its gain (what
//! *Normalise* sets). `Command::SetRecTakes` sets the list as one step whose inverse is the
//! list it replaced: keeping a take, deleting one, trimming, normalising and renaming are
//! each one undo step.

use crate::effect::{p, EffectParamInfo};
use crate::model::AudioSourceId;
use crate::time::Ticks;
use serde::{Deserialize, Serialize};

pub const NAME_KEY: &str = "strip_recorder.name";
pub const SPARSE: bool = false;
pub const TAKES_SIDECHAIN: bool = false;
pub const TAKES_NOTES: bool = false;
/// The locale prefix of each stepped parameter's choices, by key.
pub const CHOICES: &[(&str, &str)] = &[
    ("listen", "strip_recorder.onoff"),
    ("send", "strip_recorder.send"),
];

/// The most minutes one recorder keeps.
pub const MAX_MINUTES: f32 = 30.0;
/// The default: five minutes (BACKLOG §6m item 48).
pub const DEFAULT_MINUTES: f32 = 5.0;
/// The most takes one recorder holds.
pub const MAX_TAKES: usize = 256;
/// The most a take's gain moves it, dB (either way).
pub const MAX_GAIN_DB: f32 = 48.0;

pub const PARAMS: &[EffectParamInfo] = &[
    p(
        "listen",
        "strip_recorder.p.listen",
        0.0,
        1.0,
        1.0,
        "",
        false,
        true,
    ),
    p(
        "minutes",
        "strip_recorder.p.minutes",
        1.0,
        MAX_MINUTES,
        DEFAULT_MINUTES,
        "min",
        false,
        true,
    ),
    p(
        "thr",
        "strip_recorder.p.thr",
        -60.0,
        0.0,
        -40.0,
        "dB",
        false,
        false,
    ),
    p(
        "send",
        "strip_recorder.p.send",
        0.0,
        2.0,
        0.0,
        "",
        false,
        true,
    ),
];

pub fn params() -> &'static [EffectParamInfo] {
    PARAMS
}

/// Where *Send to the arrangement* puts a take (the `send` key).
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum SendAs {
    /// On a new track that plays into the recorder's own strip, so it is heard through the
    /// same effects: right for a take of the dry input (the recorder first).
    Through,
    /// On a new track of its own, as a plain clip: right for a take that already holds the
    /// strip's effects.
    Plain,
}

impl SendAs {
    /// What the `send` key chooses for a recorder with `before` inserts in front of it:
    /// *Auto* is *Through* when it records the strip's input, *Plain* otherwise.
    pub fn of(send: f32, before: usize) -> SendAs {
        match send.round() as i32 {
            1 => SendAs::Through,
            2 => SendAs::Plain,
            _ if before == 0 => SendAs::Through,
            _ => SendAs::Plain,
        }
    }

    /// What a take is sent as from a recorder `before` inserts in, `master` or not: the
    /// master has no strip a track can play into, so *Through* there is *Plain* (its new
    /// track goes to the master, which is where a plain clip goes anyway).
    pub fn on(send: f32, before: usize, master: bool) -> SendAs {
        match SendAs::of(send, before) {
            SendAs::Through if master => SendAs::Plain,
            how => how,
        }
    }
}

/// The frames the ring keeps for `minutes` at `rate` (whole minutes, clamped to the key's
/// range).
pub fn ring_frames(minutes: f32, rate: f32) -> usize {
    let m = if minutes.is_finite() {
        minutes.round().clamp(1.0, MAX_MINUTES)
    } else {
        DEFAULT_MINUTES
    };
    (f64::from(m) * 60.0 * f64::from(rate.max(1.0))).round() as usize
}

/// The bytes a ring of `frames` stereo frames takes (32-bit samples).
pub fn ring_bytes(frames: usize) -> u64 {
    frames as u64 * 2 * 4
}

/// A recorder's takes, oldest first.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Takes {
    pub list: Vec<RecTake>,
    /// The next take's id. A delete never gives an id back, so a selection or an MCP
    /// reference never names another take after one; an *undo* of a keep does (the exact
    /// inverse puts `next` back, ADR 0004), and that is safe: once the keep is undone
    /// nothing in the project names the id, and the redo history that did is dropped by the
    /// next keep. Unique among the takes the project holds, always.
    #[serde(default)]
    pub next: u32,
}

/// One kept take.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecTake {
    /// Unique within its recorder (see [`Takes::next`]).
    pub id: u32,
    /// Its file, in the project's audio pool.
    pub source: AudioSourceId,
    /// What the face and the arrangement call it («Toma 3»).
    pub name: String,
    /// Where on the song the file's first frame was played, in ticks — fractional, so a
    /// take sent to the arrangement lands to the frame (the song's clock, the strip's own
    /// lateness taken off); `None` for a take played while the song was stopped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub at: Option<f64>,
    /// The file's length, frames.
    pub frames: u64,
    /// The trim: the frames `[first, end)` of the file are the take.
    #[serde(default, skip_serializing_if = "is_zero")]
    pub first: u64,
    pub end: u64,
    /// Its gain, dB (*Normalise* sets it so the peak of the trimmed take reaches 0 dBFS
    /// less [`NORMALISE_HEADROOM_DB`]); 0: as recorded.
    #[serde(default, skip_serializing_if = "is_zero_f")]
    pub gain_db: f32,
}

/// What *Normalise* leaves below full scale, dB.
pub const NORMALISE_HEADROOM_DB: f32 = 0.3;

fn is_zero(v: &u64) -> bool {
    *v == 0
}

fn is_zero_f(v: &f32) -> bool {
    *v == 0.0
}

impl RecTake {
    /// A whole take of `frames` frames.
    pub fn new(id: u32, source: AudioSourceId, name: String, at: Option<f64>, frames: u64) -> Self {
        RecTake {
            id,
            source,
            name,
            at,
            frames,
            first: 0,
            end: frames,
            gain_db: 0.0,
        }
    }

    /// The trimmed take's length, frames.
    pub fn len(&self) -> u64 {
        self.end.saturating_sub(self.first)
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    /// Where on the song frame `frame` of the file was played (fractional ticks), at `rate`
    /// through the tempo map: `at` moved later by `frame` frames.
    pub fn at_frame(&self, map: &crate::TempoMap, rate: u32, frame: u64) -> Option<f64> {
        let at = self.at?;
        if frame == 0 {
            return Some(at);
        }
        Some(map.tick_after_seconds(at, frame as f64 / f64::from(rate.max(1))))
    }

    /// Where on the song the trimmed take's first frame was played (fractional ticks).
    pub fn trimmed_at(&self, map: &crate::TempoMap, rate: u32) -> Option<f64> {
        self.at_frame(map, rate, self.first)
    }

    /// The whole tick the trimmed take begins at, if it was played on the song.
    pub fn start_tick(&self, map: &crate::TempoMap, rate: u32) -> Option<Ticks> {
        self.trimmed_at(map, rate).map(|t| Ticks(t.round() as i64))
    }
}

/// Whether a recorder's take in `project` plays the pool's file `id` (so the file is in use:
/// never removed while a take holds it, never counted unused).
pub fn takes_use(project: &crate::Project, id: AudioSourceId) -> bool {
    project.all_effects().any(|(_, e)| {
        e.spec
            .takes
            .as_ref()
            .is_some_and(|t| t.list.iter().any(|t| t.source == id))
    })
}

impl Takes {
    pub fn is_empty(&self) -> bool {
        self.list.is_empty()
    }

    pub fn take(&self, id: u32) -> Option<&RecTake> {
        self.list.iter().find(|t| t.id == id)
    }

    /// What a command may set: ids unique and below `next`, a trim inside its file and not
    /// empty, a finite gain within [`MAX_GAIN_DB`], at most [`MAX_TAKES`].
    pub fn valid(&self) -> Result<(), &'static str> {
        if self.list.len() > MAX_TAKES {
            return Err("too many takes");
        }
        for (i, t) in self.list.iter().enumerate() {
            if self.list[..i].iter().any(|o| o.id == t.id) {
                return Err("a take id twice");
            }
            if t.id >= self.next {
                return Err("a take id past the next one");
            }
            if t.first >= t.end || t.end > t.frames {
                return Err("a take's trim outside its file");
            }
            if !t.gain_db.is_finite() || t.gain_db.abs() > MAX_GAIN_DB {
                return Err("a take's gain");
            }
            if t.at.is_some_and(|a| !a.is_finite() || a.abs() > 1e15) {
                return Err("a take's place on the song");
            }
        }
        Ok(())
    }
}

/// Whether a slot's takes may enter `project` (an insert, a swap): only a recorder holds
/// takes, valid as [`Takes::valid`], each one's file in the project's pool — so a recorder
/// copied from another project never brings takes that name that project's files.
pub fn slot_takes_fit(
    project: &crate::Project,
    spec: &crate::EffectSpec,
) -> Result<(), &'static str> {
    let Some(t) = spec.takes.as_deref() else {
        return Ok(());
    };
    if spec.kind != crate::EffectKind::Recorder {
        return Err("takes on a unit that is not a recorder");
    }
    t.valid()?;
    if t.list
        .iter()
        .any(|t| project.audio_source(t.source).is_none())
    {
        return Err("a take whose file is not in the project");
    }
    Ok(())
}

/// Load repair (a hand edit, a file of another tool; never a command's work): takes on a
/// slot that is not a recorder go; a recorder keeps only the takes a command would accept
/// — its file in the pool, its trim inside the file, its gain and place finite, an id
/// once (the first), at most [`MAX_TAKES`] — and its `next` past every id kept. How many
/// slots it changed.
pub fn repair_project(project: &mut crate::model::Project) -> usize {
    let pool: std::collections::BTreeSet<AudioSourceId> =
        project.audio_pool.iter().map(|s| s.id).collect();
    let mut changed = 0;
    for e in project.all_effects_mut() {
        if e.spec.kind != crate::EffectKind::Recorder {
            if e.spec.takes.take().is_some() {
                changed += 1;
            }
            continue;
        }
        let Some(old) = e.spec.takes.as_deref().cloned() else {
            continue;
        };
        let mut clean = Takes {
            list: Vec::new(),
            next: old.next,
        };
        for t in &old.list {
            let ok = pool.contains(&t.source)
                && t.id < u32::MAX
                && t.first < t.end
                && t.end <= t.frames
                && t.gain_db.is_finite()
                && t.gain_db.abs() <= MAX_GAIN_DB
                && t.at.is_none_or(|a| a.is_finite() && a.abs() <= 1e15)
                && !clean.list.iter().any(|o| o.id == t.id)
                && clean.list.len() < MAX_TAKES;
            if ok {
                clean.list.push(t.clone());
            }
        }
        let past = clean.list.iter().map(|t| t.id + 1).max().unwrap_or(0);
        clean.next = clean.next.max(past);
        if clean != old {
            changed += 1;
            e.spec.takes = Some(Box::new(clean));
        }
    }
    changed
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn auto_sends_a_dry_take_through_the_strip_and_a_wet_one_plain() {
        assert_eq!(SendAs::of(0.0, 0), SendAs::Through);
        assert_eq!(SendAs::of(0.0, 2), SendAs::Plain);
        assert_eq!(SendAs::of(1.0, 2), SendAs::Through);
        assert_eq!(SendAs::of(2.0, 0), SendAs::Plain);
    }

    #[test]
    fn the_ring_is_whole_minutes_in_range() {
        assert_eq!(ring_frames(5.0, 48_000.0), 5 * 60 * 48_000);
        assert_eq!(ring_frames(0.0, 48_000.0), 60 * 48_000);
        assert_eq!(ring_frames(99.0, 1.0), 30 * 60);
        assert_eq!(ring_frames(f32::NAN, 1.0), 5 * 60);
        assert_eq!(ring_bytes(10), 80);
    }

    #[test]
    fn takes_are_checked() {
        let mut t = Takes::default();
        assert!(t.valid().is_ok());
        t.list
            .push(RecTake::new(0, AudioSourceId(9), "a".into(), None, 100));
        assert!(t.valid().is_err(), "id past next");
        t.next = 1;
        assert!(t.valid().is_ok());
        t.list[0].first = 100;
        assert!(t.valid().is_err(), "empty trim");
        t.list[0].first = 0;
        t.list[0].gain_db = f32::NAN;
        assert!(t.valid().is_err());
        t.list[0].gain_db = 6.0;
        t.list
            .push(RecTake::new(0, AudioSourceId(9), "b".into(), None, 1));
        t.next = 2;
        assert!(t.valid().is_err(), "an id twice");
    }
}
