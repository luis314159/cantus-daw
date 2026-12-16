//! The recovery offer (`recovery`), built from the journals of sessions that are gone,
//! and what *Restore* does with it.

use crate::recovery::{repair_wav, JournalPass, Orphan};
use cantus_core::Project;
use cantus_engine::FinishedTake;
use std::collections::HashSet;
use std::path::{Path, PathBuf};

/// What the start of a session offers back.
#[derive(Debug, Default)]
pub struct Offer {
    pub items: Vec<Item>,
}

/// One gone session's work.
#[derive(Debug)]
pub struct Item {
    pub orphan: Orphan,
    pub name: String,
    pub project_path: Option<PathBuf>,
    /// The autosave to put in the project's place (it loads), and when it was written.
    pub autosave: Option<(PathBuf, Project)>,
    pub autosaved_at: Option<u64>,
    /// The session crashed (it did not close).
    pub crashed: bool,
    pub passes: Vec<RecoveredPass>,
}

/// A pass whose takes are on disk but in no file of the project.
#[derive(Debug, Clone)]
pub struct RecoveredPass {
    pub journal: JournalPass,
    pub takes: Vec<FinishedTake>,
}

impl Item {
    pub fn take_count(&self) -> usize {
        self.passes.iter().map(|p| p.takes.len()).sum()
    }
}

/// A path as compared: separators and case folded (Windows file names).
fn key(p: &Path) -> String {
    p.to_string_lossy().replace('\\', "/").to_lowercase()
}

/// Every audio file `project` refers to, absolute (relative ones against `base`).
fn referenced(project: &Project, base: Option<&Path>) -> HashSet<String> {
    project
        .audio_pool
        .iter()
        .map(|s| {
            let p = Path::new(&s.path);
            match base {
                Some(b) if p.is_relative() => key(&b.join(p)),
                _ => key(p),
            }
        })
        .collect()
}

/// The frame of `pass`'s files where the loop wrapped, from where the transport started:
/// what the engine would have marked (the takes then fall onto their lanes as a finished
/// pass's do).
pub fn wraps(pass: &JournalPass, frames: u64) -> Vec<u64> {
    // The engine's own marks first (file frames, moves included — review 3); past the
    // last, the loop's arithmetic, moved by the last move.
    let computed = computed_wraps(pass, frames);
    if pass.marked_wraps.is_empty() {
        return computed;
    }
    let (last_f, last_s) = pass.marked_wraps.last().copied().unwrap_or((0, 0));
    let mut out: Vec<u64> = pass
        .marked_wraps
        .iter()
        .map(|(f, _)| *f)
        .filter(|f| *f > 0 && *f < frames)
        .collect();
    let marked = pass.marked_wraps.len();
    for w in computed.into_iter().skip(marked) {
        let f = (w as i64 - last_s).max(last_f as i64 + 1) as u64;
        if f < frames {
            out.push(f);
        }
    }
    out
}

/// The frames where the loop wrapped, from the loop's arithmetic alone.
fn computed_wraps(pass: &JournalPass, frames: u64) -> Vec<u64> {
    let Some((a, b)) = pass.loop_region else {
        return Vec::new();
    };
    if b <= a || pass.tempo_bpm <= 0.0 {
        return Vec::new();
    }
    let first = (b - pass.transport_start).0;
    if first <= 0 {
        return Vec::new();
    }
    let map = pass.tempo_map();
    let mut out = Vec::new();
    if !map.is_constant() {
        // Through the tempo map (ADR 0060): the first wrap at the loop's end, then a loop's
        // length of seconds each.
        let sr = f64::from(pass.sample_rate);
        let lead = map.seconds_between(pass.transport_start, b) * sr;
        let len = map.seconds_between(a, b) * sr;
        let mut k = 0.0;
        loop {
            let f = (lead + k * len).round() as u64;
            if f >= frames {
                break;
            }
            out.push(f);
            k += 1.0;
        }
        return out;
    }
    let fpt = f64::from(pass.sample_rate) * 60.0 / (pass.tempo_bpm * cantus_core::PPQ as f64);
    let mut at = first as f64;
    loop {
        let f = (at * fpt).round() as u64;
        if f >= frames {
            break;
        }
        out.push(f);
        at += (b - a).0 as f64;
    }
    out
}

/// A take of `pass` as the engine would have finished it, read back from its file (the
/// header repaired first). `None` when the file is gone, empty or unreadable.
pub fn finished_take(
    pass: &JournalPass,
    track: cantus_core::TrackId,
    path: &Path,
) -> Option<FinishedTake> {
    let frames = repair_wav(path).ok()?;
    if frames == 0 {
        return None;
    }
    let spec = hound::WavReader::open(path).ok()?.spec();
    Some(FinishedTake {
        track,
        path: path.to_path_buf(),
        sample_rate: spec.sample_rate,
        channels: spec.channels as u8,
        frames,
        start_tick: pass.tick_after(
            pass.transport_start.0 as f64,
            -(pass.latency_frames as f64),
            spec.sample_rate,
        ),
        wraps: wraps(pass, frames),
        wrap_shifts: wrap_shifts(pass, frames),
        dropped: 0,
    })
}

/// The heard latency's moves at each wrap of `wraps(pass, frames)`: the engine's marks,
/// and past the last one the last move (review 3). Empty when it never moved.
fn wrap_shifts(pass: &JournalPass, frames: u64) -> Vec<i64> {
    if pass.marked_wraps.iter().all(|(_, s)| *s == 0) {
        return Vec::new();
    }
    let last = pass.marked_wraps.last().map_or(0, |(_, s)| *s);
    (0..wraps(pass, frames).len())
        .map(|k| pass.marked_wraps.get(k).map_or(last, |(_, s)| *s))
        .collect()
}

/// The autosave of a gone session, and when it was written. The journal names it only once
/// its own write after the first autosave is on disk, and a slow disk can hold that for
/// seconds (round 49: a kill in between left the work there and never offered). So a
/// journal that names none is looked up where its autosave goes, and taken only when it was
/// written since that session began.
fn autosave_of(orphan: &Orphan) -> Option<(PathBuf, Option<u64>)> {
    let j = &orphan.journal;
    if let Some(p) = &j.autosave {
        return Some((p.clone(), j.autosaved_at));
    }
    let beside = j.project_path.as_deref().map(cantus_project::autosave_path);
    // An untitled project's, or one whose folder could not be written: the data folder's.
    let name = match &j.project_path {
        Some(p) => p.file_stem()?.to_string_lossy().into_owned(),
        None => j.project_name.clone(),
    };
    let data = orphan.json.parent().and_then(Path::parent);
    let kept = data.map(|d| cantus_project::fallback_autosave_path(&d.join("autosave"), &name));
    beside.into_iter().chain(kept).find_map(|p| {
        let at = std::fs::metadata(&p).ok()?.modified().ok()?;
        let at = at.duration_since(std::time::UNIX_EPOCH).ok()?.as_secs();
        (at >= j.started_at).then_some((p, Some(at)))
    })
}

/// What a gone session left to offer: its autosave when it had unsaved changes, and the
/// takes on disk that no file of the project holds. `None` when there is nothing.
pub fn item(orphan: Orphan) -> Option<Item> {
    let j = &orphan.journal;
    let found = j.dirty.then(|| autosave_of(&orphan)).flatten();
    let autosaved_at = found.as_ref().and_then(|f| f.1);
    let autosave = found.and_then(|(p, _)| {
        let l = cantus_project::load(&p, true)
            .or_else(|_| cantus_project::load(&p, false))
            .ok()?;
        Some((p, l.project))
    });
    let held = match (&autosave, &j.project_path) {
        (Some((_, p)), _) => referenced(p, None),
        (None, Some(path)) => cantus_project::load(path, false)
            .map(|l| referenced(&l.project, path.parent()))
            .unwrap_or_default(),
        (None, None) => HashSet::new(),
    };
    let passes: Vec<RecoveredPass> = j
        .passes
        .iter()
        .filter_map(|pass| {
            let takes: Vec<FinishedTake> = pass
                .takes
                .iter()
                .filter(|t| !held.contains(&key(&t.path)))
                .filter_map(|t| finished_take(pass, t.track, &t.path))
                .collect();
            (!takes.is_empty()).then(|| RecoveredPass {
                journal: pass.clone(),
                takes,
            })
        })
        .collect();
    // r47:recorder — a strip recorder's take on disk that no file holds is offered too.
    let strip_takes = crate::strip_rec::journal::recoverable(&j.strip_takes, &|k| held.contains(k));
    if autosave.is_none() && passes.is_empty() && !strip_takes {
        return None;
    }
    Some(Item {
        name: autosave
            .as_ref()
            .map(|(_, p)| p.name.clone())
            .unwrap_or_else(|| j.project_name.clone()),
        project_path: j.project_path.clone(),
        autosaved_at: autosave.as_ref().and(autosaved_at),
        crashed: !j.closed,
        autosave,
        passes,
        orphan,
    })
}

/// The offer at start: the most recent gone session with something to give back. Journals
/// with nothing are forgotten; older ones with something wait for the next start.
pub fn offer(orphans: Vec<Orphan>) -> Offer {
    let mut items = Vec::new();
    for o in orphans.into_iter().rev() {
        if !items.is_empty() {
            break;
        }
        let json = o.clone();
        match item(o) {
            Some(i) => items.push(i),
            None => json.forget(),
        }
    }
    Offer { items }
}
