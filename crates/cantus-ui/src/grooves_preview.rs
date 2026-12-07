//! A groove heard before it is placed (ADR 0178 §8, ADR 0101's audition): rendered on a
//! worker through the chosen drum track's own chain — its kit, its inserts, its strip and
//! the strips it goes through, whatever the mixer's mute and solo — at one constant tempo,
//! the song's at the playhead (a tempo track is not followed: the loop is the render's own
//! length, exactly), a fresh Tympanum when no drum track is chosen; long enough to loop, and
//! played through the audition voice again and again until it is stopped — by its button,
//! the transport's Stop, Esc, the panel closing, another project, or another audition
//! taking the voice (review r46 A2–A5).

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

/// [`preview_project_at`] at the song's first tempo.
pub fn preview_project(
    project: &Project,
    track: Option<TrackId>,
    g: &DrumGroove,
) -> (Project, Ticks, TrackId) {
    preview_project_at(project, track, g, project.tempo_bpm)
}

/// The project a preview renders, where it ends, and the track it plays on: the user's
/// project with every clip taken out and the groove repeated from the start on `track` —
/// at one constant tempo `bpm` (the tempo track and the metre changes taken out), a freeze
/// thawed, every other track muted and the mixer's mute and solo cleared (a soloed strip
/// elsewhere, or the drum track's strip muted, never silence it) — or, with no drum track,
/// a project of one Tympanum at `bpm` and the song's metre.
pub fn preview_project_at(
    project: &Project,
    track: Option<TrackId>,
    g: &DrumGroove,
    bpm: f64,
) -> (Project, Ticks, TrackId) {
    let mut p;
    let target;
    match track.filter(|t| project.track(*t).is_some()) {
        Some(t) => {
            p = project.clone();
            for tr in &mut p.tracks {
                tr.clips.clear();
                tr.soloed = false;
                // Only the chosen track is heard (an instrument with a drone, an input).
                tr.muted = tr.id != t;
            }
            // The chain the track goes through is heard whatever the mixer's mute and solo.
            for strip in &mut p.strips {
                strip.muted = false;
                strip.soloed = false;
            }
            cantus_core::freeze::thaw(&mut p);
            target = t;
        }
        None => {
            p = Project::new("Groove preview");
            p.time_signature = project.time_signature;
            let mut tr = p.make_track("Drums");
            tr.instrument = tympanum_spec();
            target = tr.id;
            p.tracks.push(tr);
        }
    }
    p.tempo_bpm = cantus_core::time::clamp_bpm(bpm);
    p.tempo_points.clear();
    p.metre_changes.clear();
    p.loop_enabled = false;
    let bpm = p.tempo_bpm;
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
    /// One pass's length, seconds: the render's own (review r46 A4).
    pass: f64,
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

    /// Its state told that it no longer plays (another audition took the voice, a stop):
    /// a render under way cancelled, nothing looped again.
    pub(crate) fn release(&mut self) {
        if let Some((_, _, progress)) = self.job.take() {
            progress.cancel();
        }
        self.playing = None;
        self.until = None;
        self.started = None;
        self.sample = None;
    }

    /// One pass's length in seconds (the render's own), while heard.
    pub fn pass_seconds(&self) -> Option<f64> {
        self.until.map(|_| self.pass)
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
        // The voice is the groove's from the click (review r46 A3): a sample, a preset or
        // the mastering A/B playing is told it stopped.
        self.take_audition_voice(crate::audition_voice::Voice::Groove);
        let track = track.or_else(|| self.groove_preview_track());
        let bpm = self.groove_preview_bpm();
        let (project, end, _) = preview_project_at(self.project(), track, g, bpm);
        let period = g.length.0 as f64 / PPQ as f64 * 60.0 / project.tempo_bpm;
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

    /// The tempo a preview plays at: the song's at the playhead (one tempo, review r46 A4).
    pub fn groove_preview_bpm(&self) -> f64 {
        let at = self.engine.position().0.max(0) as f64;
        cantus_core::time::clamp_bpm(self.project().tempo_map().bpm_at(at))
    }

    /// The preview's stops beyond its own button (review r46 A2): another project (its
    /// tracks' ids start again, so the chosen one is forgotten too), the panel closed.
    pub fn groove_preview_project_replaced(&mut self) {
        self.stop_groove_preview();
        self.grooves.through = Default::default();
        self.grooves.through_open = false;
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
                    // The pass is the render's own length (review r46 A4), whatever the
                    // tempo: the loop never cuts it short nor leaves a gap.
                    let secs = (sample.len_frames() as f64 / f64::from(sample.rate.max(1)))
                        .max(0.05);
                    p.pass = secs;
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
                // The loop: the same render again, from the top — from where the last pass
                // ended, so a late frame never makes the playhead drift.
                let s = s.clone();
                let secs = p.pass.max(0.05);
                let from = if Instant::now() - u < Duration::from_secs_f64(secs) {
                    u
                } else {
                    Instant::now()
                };
                p.started = Some(from);
                p.until = Some(from + Duration::from_secs_f64(secs));
                self.engine.preview(Some((s, 1.0)));
                true
            }
            _ => p.playing.is_some(),
        }
    }

    /// Stop the preview: a fade in the engine (when it holds the audition voice), a render
    /// under way cancelled.
    pub fn stop_groove_preview(&mut self) {
        use crate::audition_voice::Voice;
        let was = self.grooves.preview.until.is_some();
        self.grooves.preview.release();
        if was {
            self.release_audition_voice(Voice::Groove);
        } else {
            self.drop_audition_voice(Voice::Groove);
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
