//! A groove heard before it is placed (ADR 0178 §8, ADR 0101's audition): rendered on a
//! worker through the selected drum track's own chain — its kit, its inserts — at the song's
//! tempo (a fresh Tympanum when no drum track is selected), long enough to loop, and played
//! through the audition voice again and again until it is stopped.

use super::{kit_map, tympanum_spec};
use crate::app::CantusApp;
use crate::preset_audition::{render_prepared, HeardOn, Prepared};
use cantus_core::drumgroove::DrumGroove;
use cantus_core::drumgroove_kit::place;
use cantus_core::{Project, SampleData, Ticks, TrackId, PPQ};
use std::sync::mpsc::{Receiver, TryRecvError};
use std::sync::Arc;
use std::time::{Duration, Instant};

/// About how long one render of a preview lasts, seconds: the groove repeated to fill it.
pub const PREVIEW_SECONDS: f64 = 16.0;

/// The project a preview renders, where it ends, and the track it plays on: the user's
/// project with every clip taken out and the groove repeated from the start on `track`
/// (soloing and muting cleared, a freeze thawed), or — with no drum track — a project of
/// one Tympanum at the song's tempo and metre.
pub fn preview_project(
    project: &Project,
    track: Option<TrackId>,
    g: &DrumGroove,
) -> (Project, Ticks, TrackId) {
    let mut p;
    let target;
    match track.filter(|t| project.track(*t).is_some()) {
        Some(t) => {
            p = project.clone();
            for tr in &mut p.tracks {
                tr.clips.clear();
                tr.soloed = false;
            }
            if let Some(tr) = p.tracks.iter_mut().find(|x| x.id == t) {
                tr.muted = false;
            }
            cantus_core::freeze::thaw(&mut p);
            target = t;
        }
        None => {
            p = Project::new("Groove preview");
            p.tempo_bpm = project.tempo_bpm;
            p.time_signature = project.time_signature;
            let mut tr = p.make_track("Drums");
            tr.instrument = tympanum_spec();
            target = tr.id;
            p.tracks.push(tr);
        }
    }
    p.loop_enabled = false;
    let bpm = p.tempo_bpm.max(20.0);
    let secs = g.length.0 as f64 / PPQ as f64 * 60.0 / bpm;
    let reps = ((PREVIEW_SECONDS / secs.max(0.05)).ceil() as i64).clamp(2, 64);
    let map = kit_map(p.track(target).expect("the target is in the project"));
    let end = Ticks(g.length.0 * reps);
    let mut clip = p.make_clip("Groove", Ticks::ZERO, end);
    for r in 0..reps {
        for n in place(g, &map, Ticks(g.length.0 * r)).notes {
            let note = p.make_note(n.start, n.length, n.pitch, n.velocity);
            clip.notes.push(note);
        }
    }
    if let Some(tr) = p.tracks.iter_mut().find(|x| x.id == target) {
        tr.clips.push(clip);
    }
    (p, end, target)
}

/// A render under way: the groove's id, where its result comes, and its progress (a stop
/// cancels it).
type Job = (
    String,
    Receiver<Result<SampleData, String>>,
    Arc<cantus_engine::RenderProgress>,
);

/// What the panel is hearing.
#[derive(Default)]
pub struct Preview {
    /// The groove being rendered or heard (its id).
    pub playing: Option<String>,
    /// The render heard, kept to play again when it ends (the loop).
    pub sample: Option<Arc<SampleData>>,
    /// When the current pass ends.
    until: Option<Instant>,
    /// When the current pass started, and one groove's length in seconds (the thumbnail's
    /// playhead).
    pub started: Option<Instant>,
    pub period: f64,
    /// Renders made since the start (for tests).
    pub renders: u32,
    /// Why the last preview could not be heard.
    pub failed: Option<String>,
    job: Option<Job>,
}

impl std::fmt::Debug for Preview {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Preview")
            .field("playing", &self.playing)
            .field("rendering", &self.job.is_some())
            .finish()
    }
}

impl Preview {
    pub fn rendering(&self) -> bool {
        self.job.is_some()
    }

    /// Whether `id` is being rendered or heard.
    pub fn is_on(&self, id: &str) -> bool {
        self.playing.as_deref() == Some(id)
    }

    /// Where in its groove the preview is, 0 … 1 (`None` while not heard).
    pub fn phase(&self) -> Option<f32> {
        let s = self.started?;
        if self.period <= 0.0 || self.job.is_some() {
            return None;
        }
        Some((s.elapsed().as_secs_f64() / self.period).fract() as f32)
    }
}

impl CantusApp {
    /// Hear `g` through `track`'s kit (the selected drum track when `None` is given and
    /// one is selected; a fresh Tympanum otherwise), looping. On the one playing: stop.
    pub fn preview_groove(&mut self, g: &DrumGroove, track: Option<TrackId>) {
        if self.grooves.preview.is_on(&g.id) {
            self.stop_groove_preview();
            return;
        }
        self.stop_groove_preview();
        self.stop_preset_audition();
        let track = track.or_else(|| self.groove_preview_track());
        let (project, end, _) = preview_project(self.project(), track, g);
        let bpm = project.tempo_bpm.max(20.0);
        let period = g.length.0 as f64 / PPQ as f64 * 60.0 / bpm;
        let snap = self.engine.compile_for_audition(&project, 0);
        let prepared = Prepared {
            project,
            start: Ticks::ZERO,
            end,
            on: HeardOn::FirstClip,
            needs_engine: true,
            fallback: None,
            restyle: None,
        };
        let rate = self.engine.sample_rate.round().max(1.0) as u32;
        let progress = Arc::new(cantus_engine::RenderProgress::default());
        let shared = progress.clone();
        let (tx, rx) = std::sync::mpsc::channel();
        let spawned = std::thread::Builder::new()
            .name("groove-preview".into())
            .spawn(move || {
                let _ = tx.send(render_prepared(snap, &prepared, rate, &shared));
            });
        let p = &mut self.grooves.preview;
        p.failed = None;
        match spawned {
            Ok(_) => {
                p.playing = Some(g.id.clone());
                p.period = period;
                p.job = Some((g.id.clone(), rx, progress));
            }
            Err(e) => p.failed = Some(e.to_string()),
        }
    }

    /// The drum track a preview plays through: the one chosen in the foot's list, else the
    /// selected track when it plays drums; `None`, a new Tympanum.
    pub fn groove_preview_track(&self) -> Option<TrackId> {
        use crate::views::grooves::Through;
        let drums = |t: &TrackId| self.project().track(*t).is_some_and(super::is_drum_track);
        match self.grooves.through {
            Through::Track(t) if drums(&t) => Some(t),
            Through::Fresh => None,
            _ => self.selected_track.filter(drums),
        }
    }

    /// Choose what the preview plays through; a groove being heard starts again through it.
    pub fn set_groove_preview_through(&mut self, through: crate::views::grooves::Through) {
        self.grooves.through = through;
        let playing = self.grooves.preview.playing.clone();
        if let Some(g) = playing.and_then(|id| self.groove(&id)) {
            self.stop_groove_preview();
            self.preview_groove(&g, None);
        }
    }

    /// Once a frame: start a finished render, and play it again when a pass ends. Returns
    /// whether anything is under way.
    pub fn poll_groove_preview(&mut self) -> bool {
        let p = &mut self.grooves.preview;
        if let Some((id, rx, _)) = &p.job {
            match rx.try_recv() {
                Ok(Ok(sample)) => {
                    let id = id.clone();
                    p.job = None;
                    let sample = Arc::new(sample);
                    p.renders += 1;
                    p.playing = Some(id);
                    p.sample = Some(sample.clone());
                    let secs = (p.period
                        * (PREVIEW_SECONDS / p.period.max(0.05))
                            .ceil()
                            .clamp(2.0, 64.0))
                    .max(0.05);
                    p.started = Some(Instant::now());
                    p.until = Some(Instant::now() + Duration::from_secs_f64(secs));
                    self.engine.preview(Some((sample, 1.0)));
                    return true;
                }
                Ok(Err(e)) => {
                    p.job = None;
                    p.playing = None;
                    p.failed = Some(e);
                    return false;
                }
                Err(TryRecvError::Empty) => return true,
                Err(TryRecvError::Disconnected) => {
                    p.job = None;
                    p.playing = None;
                    return false;
                }
            }
        }
        match (p.until, &p.sample) {
            (Some(u), Some(s)) if Instant::now() >= u && p.playing.is_some() => {
                // The loop: the same render again, from the top.
                let s = s.clone();
                let secs = u
                    .duration_since(p.started.unwrap_or(u))
                    .as_secs_f64()
                    .max(0.05);
                p.started = Some(Instant::now());
                p.until = Some(Instant::now() + Duration::from_secs_f64(secs));
                self.engine.preview(Some((s, 1.0)));
                true
            }
            _ => p.playing.is_some(),
        }
    }

    /// Stop the preview: a fade in the engine, a render under way cancelled.
    pub fn stop_groove_preview(&mut self) {
        let p = &mut self.grooves.preview;
        if let Some((_, _, progress)) = p.job.take() {
            progress.cancel();
        }
        let was = p.until.is_some();
        p.playing = None;
        p.until = None;
        p.started = None;
        p.sample = None;
        if was {
            self.engine.preview(None);
        }
    }

    /// Wait for the render under way (tests and tools; the interface polls).
    pub fn finish_groove_preview(&mut self, patience: Duration) -> bool {
        let start = Instant::now();
        while self.grooves.preview.rendering() && start.elapsed() < patience {
            self.poll_groove_preview();
            if self.grooves.preview.rendering() {
                std::thread::sleep(Duration::from_millis(5));
            }
        }
        !self.grooves.preview.rendering()
    }
}
