//! r47:recorder — the recorder on the strip, on the interface's side (ADR 0182): the takes
//! being written off the audio thread, the takes kept (one undo step each), deleted, trimmed
//! and normalised, and the slot's words («graba: entrada + 2 efectos»).
//!
//! The engine's unit only copies what reaches its slot into its ring (`cantus_engine::fx::
//! strip_rec`); everything here runs on the interface's thread, polled from
//! [`CantusApp::tick`](crate::app::CantusApp): a take being recorded is written to its file
//! as it is recorded (a writer thread follows the ring, `strip_rec_take`), so a crash loses
//! at most the last half second, as a recording pass does; a take kept *after the fact*
//! (the last seconds, a selection of the buffer) is written the same way from a fixed span.
//! When the file is whole the take enters the project: its file in the pool and the
//! recorder's list, in one command.

use crate::app::CantusApp;
use cantus_core::fx::strip_rec::{RecTake, Takes, MAX_GAIN_DB, NORMALISE_HEADROOM_DB};
use cantus_core::{AudioSource, AudioSourceId, Command, EffectId, EffectKind, StripId, Ticks};
use cantus_engine::fx::strip_rec_ring::{RecRing, RecState};
use cantus_engine::fx::strip_rec_take::{Span, TakeFile, TakeJob};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::Arc;

#[path = "strip_rec_journal.rs"]
pub mod journal;
#[path = "strip_rec_play.rs"]
pub mod play;
#[path = "strip_rec_send.rs"]
pub mod send;

/// A take being written: the recorder's, from which frame of its ring, and whether it
/// follows a take being recorded (its serial) or a fixed span.
struct Job {
    strip: StripId,
    effect: EffectId,
    serial: Option<u64>,
    from: u64,
    path: PathBuf,
    job: TakeJob,
}

/// What the interface keeps of the recorders between frames.
#[derive(Default)]
pub struct Service {
    jobs: Vec<Job>,
    /// Where each take kept in this session began in its recorder's ring, so the buffer's
    /// view marks it while the ring still holds it: (effect, take id) → frame.
    starts: HashMap<(EffectId, u32), u64>,
    /// The last error a take met (a file that could not be written), shown on the face.
    pub error: Option<String>,
    /// What the face is playing.
    pub play: Option<play::Playing>,
}

impl std::fmt::Debug for Service {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Service")
            .field("jobs", &self.jobs.len())
            .finish()
    }
}

impl Service {
    /// Where a take kept in this session began in its recorder's ring.
    pub fn start_of(&self, effect: EffectId, take: u32) -> Option<u64> {
        self.starts.get(&(effect, take)).copied()
    }

    /// Whether a take of this recorder is being written (recorded, or kept after the fact).
    pub fn writing(&self, effect: EffectId) -> bool {
        self.jobs.iter().any(|j| j.effect == effect)
    }

    /// The frames written so far of the take being recorded, for the face's counter.
    pub fn written(&self, effect: EffectId) -> Option<u64> {
        self.jobs
            .iter()
            .find(|j| j.effect == effect && j.serial.is_some())
            .map(|j| j.job.frames())
    }

    /// Note where a take began (tests and the demo).
    pub fn note_start(&mut self, effect: EffectId, take: u32, frame: u64) {
        self.starts.insert((effect, take), frame);
    }
}

/// Every recorder of the project: its strip, its id.
pub fn recorders(app: &CantusApp) -> Vec<(StripId, EffectId)> {
    app.project()
        .all_effects()
        .filter(|(_, e)| e.spec.kind == EffectKind::Recorder)
        .map(|(s, e)| (s, e.id))
        .collect()
}

/// How many inserts come before a recorder in its strip's chain (what it hears beyond the
/// strip's input), or `None` when it is gone.
pub fn before(app: &CantusApp, strip: StripId, effect: EffectId) -> Option<usize> {
    let chain = app.project().effects_of(strip)?;
    chain.iter().position(|e| e.id == effect)
}

/// The slot's words: what the recorder hears, by its place in the chain («graba: entrada +
/// 2 efectos»). Read from the chain's index, never a fixed number of slots.
pub fn slot_words(app: &CantusApp, strip: StripId, effect: EffectId) -> String {
    if frozen(app, strip) {
        return crate::i18n::t("strip_recorder.slot.frozen");
    }
    match before(app, strip, effect) {
        Some(0) | None => crate::i18n::t("strip_recorder.slot.input"),
        Some(1) => crate::i18n::t("strip_recorder.slot.one"),
        Some(n) => crate::i18n::t("strip_recorder.slot.many").replace("{n}", &n.to_string()),
    }
}

/// Whether the recorder's strip is frozen (ADR 0064): its render plays in place of its
/// chain, so the recorder hears nothing and records nothing until the strip is live again
/// (ADR 0182 §2). The face says so and offers no *Record* or *Arm*.
pub fn frozen(app: &CantusApp, strip: StripId) -> bool {
    app.project()
        .frozen(cantus_core::freeze::FreezeTarget::Strip(strip))
        .is_some()
}

/// The ring of a recorder, if the engine has given it one.
pub fn ring(app: &CantusApp, effect: EffectId) -> Option<Arc<RecRing>> {
    app.engine.strip_rec(effect)
}

/// The recorder's takes as the project holds them (none: empty).
pub fn takes(app: &CantusApp, strip: StripId, effect: EffectId) -> Takes {
    app.project()
        .effect(strip, effect)
        .and_then(|e| e.spec.takes.as_deref().cloned())
        .unwrap_or_default()
}

/// Once a frame: a take being recorded gets its writer, a finished file enters the
/// project, and the engine forgets the rings of recorders that are gone.
pub fn tick(app: &mut CantusApp) {
    play::tick(app);
    journal::tick(app);
    let all = recorders(app);
    if all.is_empty() && app.strip_rec.jobs.is_empty() {
        return;
    }
    for &(strip, effect) in &all {
        let Some(ring) = ring(app, effect) else {
            continue;
        };
        if ring.state() != RecState::Recording {
            continue;
        }
        let serial = ring.serial();
        let have = app
            .strip_rec
            .jobs
            .iter()
            .any(|j| j.effect == effect && j.serial == Some(serial));
        if !have {
            let (from, _) = ring.take_span();
            start(
                app,
                strip,
                effect,
                &ring,
                Span::Live { from, serial },
                Some(serial),
            );
        }
    }
    let mut done = Vec::new();
    let mut i = 0;
    while i < app.strip_rec.jobs.len() {
        match app.strip_rec.jobs[i].job.poll() {
            Some(r) => {
                let j = app.strip_rec.jobs.swap_remove(i);
                done.push((j.strip, j.effect, j.from, j.path, r));
            }
            None => i += 1,
        }
    }
    for (strip, effect, from, path, r) in done {
        match r {
            Ok(file) => match ring(app, effect) {
                Some(ring) => keep_file(app, strip, effect, &ring, from, file),
                // The recorder went while its take was written: the file stays on disk,
                // the journal offers it after a crash only.
                None => journal::dropped(app, &path),
            },
            Err(e) => {
                journal::dropped(app, &path);
                app.strip_rec.error = Some(e);
            }
        }
    }
    // r47:recorder — a recorder taken out leaves no ring behind (memory shown honestly).
    let live: Vec<EffectId> = all.iter().map(|(_, e)| *e).collect();
    app.engine.strip_recs_mut().retain(|e| live.contains(&e));
}

/// Start writing a take of `span` from the recorder's ring to a new file.
fn start(
    app: &mut CantusApp,
    strip: StripId,
    effect: EffectId,
    ring: &Arc<RecRing>,
    span: Span,
    serial: Option<u64>,
) {
    let from = match span {
        Span::Fixed { from, .. } | Span::Live { from, .. } => from,
    };
    let (dir, base) = take_name_in(app, strip);
    match TakeJob::spawn_unique(ring.clone(), span, &dir, &base) {
        Ok(job) => {
            let path = job.path.clone();
            let at = ring
                .song_secs_at(from)
                .map(|secs| app.project().tempo_map().tick_at_seconds(secs));
            journal::started(app, &path, strip, effect, at, ring.rate());
            app.strip_rec.jobs.push(Job {
                strip,
                effect,
                serial,
                from,
                path,
                job,
            })
        }
        Err(e) => app.strip_rec.error = Some(e.to_string()),
    }
}

/// Where a new take's file goes and the name it would like: the project's recordings
/// folder, the strip and the moment. The writer takes the first free name from it, made
/// on the spot (`TakeJob::spawn_unique`), so two takes begun together never share one.
fn take_name_in(app: &CantusApp, strip: StripId) -> (PathBuf, String) {
    let dir = app.recordings_dir();
    let label = app.capture_label(cantus_engine::CaptureTarget::Strip(strip));
    let stamp = crate::takes::stamp_now();
    (dir, crate::takes::take_file_name(&label, &stamp))
}

/// Keep the last `seconds` the recorder heard, after the fact (Edison's *keep the buffer*):
/// written from its ring, then kept as a take. `false` when there is nothing to keep.
pub fn keep_last(app: &mut CantusApp, strip: StripId, effect: EffectId, seconds: f64) -> bool {
    let Some(ring) = ring(app, effect) else {
        return false;
    };
    let to = ring.written();
    let n = (seconds.max(0.0) * f64::from(ring.rate())).round() as u64;
    let from = to.saturating_sub(n).max(ring.valid_from());
    keep_span(app, strip, effect, from, to)
}

/// Keep the frames `[from, to)` of the recorder's ring as a take (a selection of the
/// buffer). Clipped to what the ring still holds; `false` when nothing is left.
pub fn keep_span(
    app: &mut CantusApp,
    strip: StripId,
    effect: EffectId,
    from: u64,
    to: u64,
) -> bool {
    let Some(ring) = ring(app, effect) else {
        return false;
    };
    let from = from.max(ring.valid_from());
    let to = to.min(ring.written());
    if to <= from {
        return false;
    }
    start(app, strip, effect, &ring, Span::Fixed { from, to }, None);
    true
}

/// A whole file enters the project: its source in the pool and a take on the recorder's
/// list, one undo step («Keep take»). The take is placed on the song where its first frame
/// was played (none when the song was stopped).
fn keep_file(
    app: &mut CantusApp,
    strip: StripId,
    effect: EffectId,
    ring: &RecRing,
    from: u64,
    file: TakeFile,
) {
    if file.frames == 0 {
        journal::dropped(app, &file.path);
        let _ = std::fs::remove_file(&file.path);
        return;
    }
    let mut list = takes(app, strip, effect);
    let id = list.next;
    let source_id = AudioSourceId(app.bus.alloc_id());
    let name = take_name(app, strip, id);
    let at = ring
        .song_secs_at(from)
        .map(|secs| app.project().tempo_map().tick_at_seconds(secs));
    let source = AudioSource {
        id: source_id,
        name: name.clone(),
        path: file.path.to_string_lossy().into_owned(),
        sample_rate: file.rate,
        channels: 2,
        frames: file.frames,
        sha256: None,
        recorded: true,
    };
    list.list
        .push(RecTake::new(id, source_id, name, at, file.frames));
    list.next = id + 1;
    let cmd = Command::Batch {
        label_key: "cmd.strip_rec_keep".into(),
        commands: vec![
            Command::InsertAudioSource { source },
            set_takes(strip, effect, list),
        ],
    };
    if app.exec(cmd) {
        app.strip_rec.starts.insert((effect, id), from);
        app.strip_rec.error = None;
        journal::kept(app, &file.path);
    } else {
        app.strip_rec.error = Some(crate::i18n::t("strip_recorder.err.full"));
    }
}

/// «Strip 2 · Take 3»: the take's name from its strip and its number (its id + 1).
fn take_name(app: &CantusApp, strip: StripId, id: u32) -> String {
    let label = app.capture_label(cantus_engine::CaptureTarget::Strip(strip));
    format!(
        "{label} \u{b7} {} {}",
        crate::i18n::t("strip_recorder.take"),
        id + 1
    )
}

/// The command that sets a recorder's list (an empty one: none).
fn set_takes(strip: StripId, effect: EffectId, takes: Takes) -> Command {
    Command::SetRecTakes {
        strip,
        effect,
        takes: Some(Box::new(takes)),
    }
}

/// Change one take of a recorder with `f`, as one command; `false` when refused.
fn change(
    app: &mut CantusApp,
    strip: StripId,
    effect: EffectId,
    take: u32,
    f: impl FnOnce(&mut RecTake),
) -> bool {
    let mut list = takes(app, strip, effect);
    let Some(t) = list.list.iter_mut().find(|t| t.id == take) else {
        return false;
    };
    f(t);
    app.exec(set_takes(strip, effect, list))
}

/// Delete a take: one undo step. Its file stays in the pool until *Remove unused audio*
/// (as a deleted clip's does), so undo brings it back whole.
pub fn delete(app: &mut CantusApp, strip: StripId, effect: EffectId, take: u32) -> bool {
    let mut list = takes(app, strip, effect);
    let before = list.list.len();
    list.list.retain(|t| t.id != take);
    if list.list.len() == before {
        return false;
    }
    app.exec(set_takes(strip, effect, list))
}

/// Trim a take to the frames `[first, end)` of its file: one undo step.
pub fn trim(
    app: &mut CantusApp,
    strip: StripId,
    effect: EffectId,
    take: u32,
    first: u64,
    end: u64,
) -> bool {
    change(app, strip, effect, take, |t| {
        t.first = first.min(t.frames);
        t.end = end.clamp(t.first, t.frames);
    })
}

/// Rename a take: one undo step.
pub fn rename(
    app: &mut CantusApp,
    strip: StripId,
    effect: EffectId,
    take: u32,
    name: &str,
) -> bool {
    let name = name.trim().to_string();
    change(app, strip, effect, take, |t| t.name = name)
}

/// The gain that brings a take's loudest sample to just under full scale (0.3 dB of
/// headroom), within the trim — `None` while its peaks are not read yet or it is silent.
pub fn normalise_gain(app: &CantusApp, strip: StripId, effect: EffectId, take: u32) -> Option<f32> {
    let t = takes(app, strip, effect).take(take)?.clone();
    let source = app.project().audio_source(t.source)?.clone();
    let base = app.path.as_deref().and_then(std::path::Path::parent);
    let crate::waveform::Lookup::Ready(peaks) = app.peaks.lookup(&source, base, None) else {
        return None;
    };
    let peak = peaks.peak_in(t.first as f64, t.end as f64);
    (peak > 1.0e-6).then(|| {
        let db = -NORMALISE_HEADROOM_DB - 20.0 * cantus_dsp::math::log10(peak);
        db.clamp(-MAX_GAIN_DB, MAX_GAIN_DB)
    })
}

/// Normalise a take (its gain, never its file): one undo step; `false` when it could not
/// be measured yet.
pub fn normalise(app: &mut CantusApp, strip: StripId, effect: EffectId, take: u32) -> bool {
    match normalise_gain(app, strip, effect, take) {
        Some(db) => change(app, strip, effect, take, |t| t.gain_db = db),
        None => false,
    }
}

/// The recorder's three keys: record, arm on signal, stop (answered by the engine at its
/// next block). On a frozen strip neither records ([`frozen`]): the chain does not run.
pub fn record(app: &CantusApp, effect: EffectId) {
    if let Some(r) = live_ring(app, effect) {
        r.record();
    }
}

/// Arm: the take starts at the first sample over the recorder's threshold.
pub fn arm(app: &CantusApp, effect: EffectId) {
    if let Some(r) = live_ring(app, effect) {
        r.arm();
    }
}

/// The ring of a recorder whose strip plays its chain (not frozen).
fn live_ring(app: &CantusApp, effect: EffectId) -> Option<Arc<RecRing>> {
    let (strip, _) = recorders(app).into_iter().find(|(_, e)| *e == effect)?;
    if frozen(app, strip) {
        return None;
    }
    ring(app, effect)
}

/// Stop recording (or disarm).
pub fn stop(app: &CantusApp, effect: EffectId) {
    if let Some(r) = ring(app, effect) {
        r.stop();
    }
}

impl Service {
    /// Whether a take is being written (the frame loop keeps collecting it).
    pub fn busy(&self) -> bool {
        !self.jobs.is_empty()
    }
}

/// A take already written from `from` in the recorder's ring enters the project as a
/// recorded one does (tests and the face's demo write theirs with [`TakeJob::wait`]).
pub fn keep_written(
    app: &mut CantusApp,
    strip: StripId,
    effect: EffectId,
    from: u64,
    file: TakeFile,
) -> bool {
    let Some(ring) = ring(app, effect) else {
        return false;
    };
    let before = takes(app, strip, effect).list.len();
    keep_file(app, strip, effect, &ring, from, file);
    takes(app, strip, effect).list.len() > before
}

/// *Send to the arrangement* from the face: the take (or `sel` of it) where it was played,
/// as the recorder's *Send as* says (`how` overrides it). One undo step; the clip selected.
pub fn send_take(
    app: &mut CantusApp,
    strip: StripId,
    effect: EffectId,
    take: u32,
    sel: Option<(u64, u64)>,
    how: Option<cantus_core::fx::strip_rec::SendAs>,
) -> Option<send::Placed> {
    let head = app.engine.position();
    let r = send::send_commands(&mut app.bus, strip, effect, take, sel, how, head);
    place(app, r, "cmd.strip_rec_send")
}

/// A take (or `sel` of it) dropped on `track` at `at`: one undo step.
#[allow(clippy::too_many_arguments)]
pub fn drop_take(
    app: &mut CantusApp,
    strip: StripId,
    effect: EffectId,
    take: u32,
    sel: Option<(u64, u64)>,
    track: cantus_core::TrackId,
    at: Ticks,
) -> Option<send::Placed> {
    let r = send::drop_commands(&mut app.bus, strip, effect, take, sel, track, at);
    place(app, r, "cmd.strip_rec_send")
}

/// *Create…*: a made clip over the take (or `sel` of it) on a new track; its panel opens.
pub fn make_from_take(
    app: &mut CantusApp,
    strip: StripId,
    effect: EffectId,
    take: u32,
    sel: Option<(u64, u64)>,
) -> Option<send::Placed> {
    let r = send::make_commands(app, strip, effect, take, sel);
    let placed = place(app, r, "cmd.strip_rec_make")?;
    crate::views::clip_make_panel::open(app, placed.track, placed.clip, true);
    Some(placed)
}

fn place(
    app: &mut CantusApp,
    r: Result<(Vec<Command>, send::Placed), send::Refused>,
    label: &str,
) -> Option<send::Placed> {
    let (commands, placed) = match r {
        Ok(x) => x,
        Err(why) => {
            log::info!("recorder: {}", why.text());
            app.set_error(crate::i18n::t(why.key()));
            return None;
        }
    };
    // Refused by the project: `exec` has said why (its error, never a guess here).
    if !app.exec(Command::Batch {
        label_key: label.into(),
        commands,
    }) {
        return None;
    }
    app.select_clip(placed.track, placed.clip);
    app.set_status(crate::i18n::t("strip_recorder.sent"));
    Some(placed)
}

/// A take being dragged from the face (its tab): on release over the arrangement it lands
/// on the track under the pointer, at the tick under it (snapped as the arrangement snaps).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TakeDrag {
    pub strip: StripId,
    pub effect: EffectId,
    pub take: u32,
    pub sel: Option<(u64, u64)>,
}

/// Once a frame (the update loop, `// r47:recorder` in the app's frame): a take dragged from
/// the face and released over a track's lane lands there.
pub fn drop_released(app: &mut CantusApp, ctx: &egui::Context) {
    if !egui::DragAndDrop::has_payload_of_type::<TakeDrag>(ctx) {
        return;
    }
    let (released, pos) = ctx.input(|i| (i.pointer.any_released(), i.pointer.latest_pos()));
    ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
    if !released {
        return;
    }
    let Some(d) = egui::DragAndDrop::take_payload::<TakeDrag>(ctx) else {
        return;
    };
    let (Some(p), Some(g)) = (pos, app.arrangement.geometry()) else {
        return;
    };
    // Only on the arrangement (docked or floating), never through the face or a menu.
    use crate::views::workspace::Pane;
    use crate::views::workspace_fold::PaneAt;
    if app.workspace.pane_at(ctx, p) != PaneAt::Area(Pane::Arrangement) {
        return;
    }
    if p.x < g.left || p.x > g.left + g.width || p.y < g.ruler_top {
        return;
    }
    let Some(row) = g.row_at(p.y) else {
        return;
    };
    let Some(track) = app.project().tracks.get(row).map(|t| t.id) else {
        return;
    };
    let mut at = crate::views::beats_to_ticks(g.beats(p.x)).max(Ticks::ZERO);
    if app.arrangement.snap {
        at = crate::views::bars::snap_floor(app.project(), at, app.arrangement.grid);
    }
    drop_take(app, d.strip, d.effect, d.take, d.sel, track, at);
}

/// Settings ▸ Cache's cap on every recorder's memory, to the engine (at start and when it
/// changes): `None` in the settings is the default cap.
pub fn apply_cap(app: &mut CantusApp) {
    let cap = match app.settings.strip_rec_cap_mb {
        Some(0) => None,
        Some(mb) => Some(u64::from(mb) << 20),
        None => Some(cantus_engine::fx::strip_rec_ring::DEFAULT_CAP_BYTES),
    };
    app.engine.strip_recs_mut().set_cap_bytes(cap);
}
