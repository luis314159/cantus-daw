//! The sample browser's state (ADR 0030): the content manager, the roots it lists
//! (installed packs, then the user's folders), which folders are open, the search index,
//! the audition voice's decoder, and a sample being dragged out of it. The view is
//! `views::samples_browser`; the window that installs packs is `views::samples_content`;
//! where a dragged sample lands is `samples_drop`.

use cantus_content::library::{self, Entry, Index, Indexer};
use cantus_content::{Manager, Manifest};
use cantus_core::SampleData;
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;
use std::time::{Duration, Instant};

#[path = "samples_drop.rs"]
pub mod drop;

/// What a root of the tree is.
#[derive(Clone, Debug, PartialEq)]
pub enum RootKind {
    /// An installed pack, by id.
    Pack(String),
    /// A folder the user added.
    User,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Root {
    pub label: String,
    pub path: PathBuf,
    pub kind: RootKind,
}

/// How loud an audition plays (about -3 dB): a reference, not a mix.
pub const AUDITION_GAIN: f32 = 0.7;

/// How many decoded auditions are kept, so clicking back and forth is instant.
const RECENT: usize = 24;

/// A decode asked for: the file, and the speed it plays at (r51:w-editors: 1 as it is; else
/// stretched to the song's tempo — «Follows the tempo»).
type Job = (PathBuf, f64);
type Decoded = (PathBuf, f64, Result<Arc<SampleData>, String>);

/// The cache's key for a speed: its bits (1.0 is the sound as it is).
fn speed_key(speed: f64) -> u64 {
    speed.to_bits()
}

/// r51:w-editors — `s` played `speed` times as fast without changing its pitch (the warp's
/// stretcher, ADR 0061, its Complex mode): a loop at 124 BPM in a song at 128 is
/// 124/128 as long. Offline, on the audition's worker — never on the audio thread. A
/// speed of 1, a streamed sample (only its head is in memory) or an empty one comes back
/// as it is, the same frames to the bit.
pub fn stretched(s: &Arc<SampleData>, speed: f64) -> Arc<SampleData> {
    let ch = usize::from(s.channels.max(1));
    let frames = s.frames.len() / ch;
    if !(speed.is_finite() && speed > 0.0) || speed == 1.0 || s.stream.is_some() || frames == 0 {
        return s.clone();
    }
    let split: Vec<Vec<f32>> = (0..ch)
        .map(|c| s.frames.iter().skip(c).step_by(ch).copied().collect())
        .collect();
    let refs: Vec<&[f32]> = split.iter().map(|v| v.as_slice()).collect();
    let map = cantus_dsp::stretch::Map::linear(0.0, speed);
    let len = ((frames as f64) / speed).round().max(1.0) as usize;
    let req = cantus_dsp::stretch::Request {
        mode: cantus_dsp::stretch::Mode::Complex,
        map: &map,
        len,
        semitones: 0.0,
        formants: false,
        onsets: &[],
        pitch: None,
        tail: cantus_dsp::stretch::Tail::Fade,
        origin: 0,
    };
    let out = cantus_dsp::stretch::render(&refs, s.rate as f32, &req);
    let mut inter = Vec::with_capacity(len * ch);
    for i in 0..len {
        for c in out.iter().take(ch) {
            inter.push(c.get(i).copied().unwrap_or(0.0));
        }
    }
    Arc::new(SampleData {
        rate: s.rate,
        channels: s.channels,
        frames: inter.into(),
        stream: None,
    })
}

/// Decodes auditions on its own thread and remembers the last few.
pub struct Previewer {
    jobs: Sender<Job>,
    done: Receiver<Decoded>,
    recent: VecDeque<(PathBuf, u64, Arc<SampleData>)>,
    /// What was asked for and is still decoding, and at what speed.
    pub pending: Option<PathBuf>,
    pending_speed: f64,
    /// What is playing: the file, when it started and how long it lasts.
    pub playing: Option<(PathBuf, Instant, Duration)>,
    /// The last decode error, for the status line.
    pub error: Option<String>,
    /// The preview card's loop key (r39:lo-rest): a sound that ends starts again.
    pub looping: bool,
    /// r51:w-editors — «Follows the tempo»: a sound whose name says its tempo plays at the
    /// song's (off by default: the sound as it is, to the bit).
    pub follow_tempo: bool,
}

impl Default for Previewer {
    fn default() -> Self {
        let (jobs, rx) = channel::<Job>();
        let (tx, done) = channel::<Decoded>();
        let _ = std::thread::Builder::new()
            .name("cantus-audition".into())
            .spawn(move || {
                while let Ok(mut job) = rx.recv() {
                    // Only the newest request matters when clicks come quickly.
                    while let Ok(newer) = rx.try_recv() {
                        job = newer;
                    }
                    let (path, speed) = job;
                    let r = cantus_engine::SampleCache::new()
                        .load(&path)
                        .map(|s| stretched(&s, speed));
                    if tx.send((path, speed, r)).is_err() {
                        break;
                    }
                }
            });
        Previewer {
            jobs,
            done,
            recent: VecDeque::new(),
            pending: None,
            pending_speed: 1.0,
            looping: false,
            follow_tempo: false,
            playing: None,
            error: None,
        }
    }
}

impl Previewer {
    /// The decoded sample at `speed` (1: as it is), if it is among the recent ones.
    pub fn cached(&self, path: &Path, speed: f64) -> Option<Arc<SampleData>> {
        let key = speed_key(speed);
        self.recent
            .iter()
            .find(|(p, k, _)| p == path && *k == key)
            .map(|(_, _, s)| s.clone())
    }

    /// Ask for `path` to be decoded at `speed`; [`Previewer::poll`] returns it when it is.
    pub fn request(&mut self, path: &Path, speed: f64) {
        self.pending = Some(path.to_path_buf());
        self.pending_speed = speed;
        self.error = None;
        let _ = self.jobs.send((path.to_path_buf(), speed));
    }

    /// A decoded sample that was asked for and is still wanted.
    pub fn poll(&mut self) -> Option<(PathBuf, Arc<SampleData>)> {
        let mut ready = None;
        while let Ok((path, speed, r)) = self.done.try_recv() {
            let wanted = self.pending.as_deref() == Some(path.as_path())
                && speed_key(self.pending_speed) == speed_key(speed);
            match r {
                Ok(s) => {
                    self.remember(&path, speed, s.clone());
                    if wanted {
                        self.pending = None;
                        ready = Some((path, s));
                    }
                }
                Err(e) => {
                    if wanted {
                        self.pending = None;
                        self.error = Some(e);
                    }
                }
            }
        }
        ready
    }

    fn remember(&mut self, path: &Path, speed: f64, s: Arc<SampleData>) {
        let key = speed_key(speed);
        self.recent.retain(|(p, k, _)| !(p == path && *k == key));
        self.recent.push_front((path.to_path_buf(), key, s));
        self.recent.truncate(RECENT);
    }

    pub fn is_playing(&self, path: &Path) -> bool {
        self.playing
            .as_ref()
            .is_some_and(|(p, at, len)| p == path && at.elapsed() < *len)
    }
}

/// A sample on its way out of the browser.
#[derive(Clone, Debug, PartialEq)]
pub struct Drag {
    pub path: PathBuf,
    /// Where the press began (a drag hit-tests its origin, never the pointer).
    pub from: egui::Pos2,
}

/// The content window's own state.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ContentWindow {
    pub open: bool,
    /// The pack whose details and licence are shown.
    pub selected: Option<String>,
    /// A removal waiting for its confirmation.
    pub confirm_remove: Option<String>,
    /// The covers drawn on the last frame: each pack's id, its cover and its state line
    /// (r39:lo-rest; the tests aim through them).
    pub covers: Vec<(String, egui::Rect, egui::Rect)>,
    /// The Packs page's filter and order (r39:lo-rest).
    pub filter: crate::views::samples_content::PackFilter,
    pub sort: crate::views::samples_content::PackSort,
    /// A test hook: draw this pack as being fetched, at this phase (the shots show the
    /// download's bar without a download). Never set by the program.
    #[doc(hidden)]
    pub shown_busy: Option<(String, cantus_content::Phase)>,
}

/// One drawn row of the browser, for tests and the drag code.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    pub rect: egui::Rect,
    pub path: PathBuf,
    pub dir: bool,
    pub depth: usize,
}

/// What the browser drew last frame.
#[derive(Clone, Debug, PartialEq)]
pub struct BrowserGeometry {
    pub rect: egui::Rect,
    pub search: egui::Rect,
    pub rows: Vec<Row>,
    /// The one-click starter offer, when shown.
    pub starter: Option<egui::Rect>,
    /// Its row of buttons (*Download* first).
    pub starter_actions: Option<egui::Rect>,
    /// The *Content…* key and *Add folder* key in the header.
    pub content_key: egui::Rect,
    pub add_folder_key: egui::Rect,
    /// The category tabs (All, Drums, Loops, Melodic, FX), and the preview strip's play
    /// key and level when a sound is chosen. // r37:finish
    pub tabs: egui::Rect,
    /// Each category tab, in the order of `samples_thumbs::FAMILIES`.
    pub tab_keys: Vec<egui::Rect>,
    /// The chosen sound's card and its waveform (a click plays), when shown.
    pub detail: Option<(egui::Rect, egui::Rect)>,
    pub preview_key: Option<egui::Rect>,
    pub preview_level: Option<egui::Rect>,
}

impl BrowserGeometry {
    pub fn row_of(&self, path: &Path) -> Option<&Row> {
        self.rows.iter().find(|r| r.path == path)
    }
}

#[derive(Default)]
pub struct Samples {
    content: Option<Manager>,
    /// Where packs install: `<data dir>/Content` unless a test points elsewhere.
    pub content_root: Option<PathBuf>,
    /// A manifest to use instead of the bundled one (tests).
    pub manifest: Option<Manifest>,
    pub open: HashSet<PathBuf>,
    listings: HashMap<PathBuf, Vec<Entry>>,
    pub query: String,
    /// r39:lo-rest — the pack or folder a search is kept to (its chip says so).
    pub scope: Option<PathBuf>,
    /// The search's groups shown whole ("Show the other …").
    pub groups_open: HashSet<PathBuf>,
    index: Option<Index>,
    indexer: Option<Indexer>,
    indexed_roots: Vec<PathBuf>,
    pub selected: Option<PathBuf>,
    pub preview: Previewer,
    pub drag: Option<Drag>,
    /// A sample released over the window, resolved against last frame's targets.
    pub released: Option<(PathBuf, egui::Pos2)>,
    pub geometry: Option<BrowserGeometry>,
    pub window: ContentWindow,
    /// A message for the browser's foot (installed, failed, dropped onto…).
    pub notice: Option<String>,
    /// Scroll offset of the tree, in points.
    pub scroll: f32,
    /// Sound packs the open project needs and does not find (round 26).
    pub missing: crate::views::samples_content::missing::State,
    /// r40:fix-f — *Install from a file…* jobs running on the content manager's worker:
    /// what each will play once it is in (the track keeps playing what it plays now).
    pub user_installs: Vec<UserInstall>,
}

/// A user's install from a file under way, and what it is for.
#[derive(Clone, Debug, PartialEq)]
pub struct UserInstall {
    /// The user pack's id (the manager's job).
    pub id: String,
    /// The track whose Chorda or Tympanum takes it once installed.
    pub track: cantus_core::TrackId,
    pub plays: cantus_content::manifest::Plays,
    /// The file's name, as the list shows it while it installs.
    pub name: String,
    /// The file's size, bytes (what the progress line says it is of).
    pub size: u64,
}

impl Samples {
    /// The content manager, made on first use.
    pub fn content(&mut self) -> &mut Manager {
        if self.content.is_none() {
            let root = self
                .content_root
                .clone()
                .unwrap_or_else(|| crate::app::data_dir().join("Content"));
            let manifest = self
                .manifest
                .clone()
                .unwrap_or_else(|| local_manifest(&root));
            self.content = Some(Manager::new(root, manifest));
        }
        self.content.as_mut().expect("just made")
    }

    /// Use this manager (tests: a local transport).
    pub fn set_content(&mut self, m: Manager) {
        self.content = Some(m);
        self.refresh();
    }

    /// The tree's roots: installed packs by name, then the user's folders.
    pub fn roots(&mut self, user: &[PathBuf]) -> Vec<Root> {
        let lang = crate::i18n::locale().code();
        let c = self.content();
        let mut out: Vec<Root> = c
            .installed()
            .iter()
            .map(|r| Root {
                label: r.name.get(lang).to_string(),
                path: c.pack_dir(&r.id),
                kind: RootKind::Pack(r.id.clone()),
            })
            .collect();
        out.sort_by(|a, b| library::natural(&a.label, &b.label));
        out.extend(user.iter().map(|p| {
            Root {
                label: p
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_else(|| p.to_string_lossy().into_owned()),
                path: p.clone(),
                kind: RootKind::User,
            }
        }));
        out
    }

    /// A folder's entries, read once and kept until [`Samples::refresh`].
    pub fn listing(&mut self, dir: &Path) -> &[Entry] {
        self.listings
            .entry(dir.to_path_buf())
            .or_insert_with(|| library::list(dir))
    }

    /// Forget listings and the index (a pack installed or removed, a folder added).
    pub fn refresh(&mut self) {
        self.listings.clear();
        self.index = None;
        self.indexer = None;
        self.indexed_roots.clear();
    }

    /// Search results for the current query, building the index on a worker thread the
    /// first time. `None` while it is being built.
    pub fn search(&mut self, roots: &[Root], max: usize) -> Option<Vec<PathBuf>> {
        let paths: Vec<PathBuf> = roots.iter().map(|r| r.path.clone()).collect();
        if paths != self.indexed_roots {
            self.indexed_roots = paths.clone();
            self.index = None;
            self.indexer = Some(Indexer::spawn(paths));
        }
        if let Some(i) = self.indexer.as_ref().and_then(|i| i.poll()) {
            self.index = Some(i);
            self.indexer = None;
        }
        let idx = self.index.as_ref()?;
        Some(
            idx.search(&self.query, max)
                .into_iter()
                .map(|h| h.path.clone())
                .collect(),
        )
    }

    /// Whether the index is still being built (the view asks for another frame).
    pub fn indexing(&self) -> bool {
        self.indexer.is_some()
    }
}

/// The manifest: a newer one saved beside the content (`manifest.json`, when an update
/// of the list was fetched or copied there) wins over the one built in.
pub fn local_manifest(root: &Path) -> Manifest {
    let bundled = Manifest::bundled();
    std::fs::read_to_string(root.join("manifest.json"))
        .ok()
        .and_then(|t| Manifest::parse(&t).ok())
        .filter(|m| m.updated > bundled.updated)
        .unwrap_or(bundled)
}

impl crate::app::CantusApp {
    /// Play `path` through the audition voice (decoding it first if it is not recent).
    pub fn audition_sample(&mut self, path: &Path) {
        // r46:grooves — the voice is the browser's from the click (review A3).
        self.take_audition_voice(crate::audition_voice::Voice::Sample);
        let speed = self.preview_speed(path);
        if let Some(s) = self.samples.preview.cached(path, speed) {
            self.start_audition(path, s);
        } else {
            self.samples.preview.request(path, speed);
        }
    }

    /// r51:w-editors — the speed the browser's preview plays `path` at: the song's tempo over
    /// the tempo its name says, with «Follows the tempo» on (held to half and double); 1
    /// otherwise (the sound as it is).
    pub fn preview_speed(&self, path: &Path) -> f64 {
        if !self.samples.preview.follow_tempo {
            return 1.0;
        }
        let name = path
            .file_stem()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_default();
        match crate::views::samples_thumbs::bpm_in(&name) {
            Some(own) if own > 0 => (self.tempo_now() / f64::from(own)).clamp(0.5, 2.0),
            _ => 1.0,
        }
    }

    fn start_audition(&mut self, path: &Path, s: Arc<SampleData>) {
        // r46:grooves — another audition took the voice since the click: not played.
        if !self.holds_audition_voice(crate::audition_voice::Voice::Sample) {
            return;
        }
        let len = Duration::from_secs_f64(s.len_frames() as f64 / s.rate.max(1) as f64);
        self.samples.preview.playing = Some((path.to_path_buf(), Instant::now(), len));
        // r37:finish — the browser's preview level.
        let gain = AUDITION_GAIN * crate::views::samples_thumbs::preview_volume();
        self.engine.preview(Some((s, gain)));
    }

    /// The browser's preview level to the audition playing: ramped in by the engine, the
    /// sound going on (round 39, fixes).
    pub fn set_audition_level(&mut self) {
        // r46:grooves — only the browser's own sound (review A3: never a groove's level).
        if !self.holds_audition_voice(crate::audition_voice::Voice::Sample) {
            return;
        }
        let gain = AUDITION_GAIN * crate::views::samples_thumbs::preview_volume();
        self.engine.set_preview_gain(gain);
    }

    /// Stop the audition (a fade, in the engine).
    pub fn stop_audition(&mut self) {
        self.samples.preview.playing = None;
        self.samples.preview.pending = None;
        // r46:grooves — silenced only when the browser holds the voice (review A3).
        self.release_audition_voice(crate::audition_voice::Voice::Sample);
    }

    /// Once a frame: start auditions that finished decoding, take what installs
    /// reported, and resolve a sample dropped last frame.
    pub fn poll_samples(&mut self, ctx: &egui::Context) {
        if let Some((path, s)) = self.samples.preview.poll() {
            self.start_audition(&path, s);
        }
        if self.samples.preview.pending.is_some() || self.samples.indexing() {
            ctx.request_repaint_after(Duration::from_millis(30));
        }
        if self.samples.content.is_some() {
            let finished = self.samples.content().poll();
            if self.samples.content().busy() {
                ctx.request_repaint_after(Duration::from_millis(100));
            }
            let finished = self.user_installs_done(finished); // r40:fix-f
                                                              // fix-e — the installed packs changed: a Tympanum kit refused before (its pack
                                                              // missing) is read again, and the song sent again so it sounds.
            let generation = self.samples.content().generation();
            if cantus_engine::inst::tympanum::cache::content_generation(generation) {
                self.resync_engine();
            }
            for f in finished {
                let name = self
                    .samples
                    .content()
                    .manifest()
                    .pack(&f.id)
                    .map(|p| p.name.get(crate::i18n::locale().code()).to_string())
                    .unwrap_or(f.id.clone());
                self.samples.notice = Some(match &f.result {
                    Ok(_) => crate::i18n::tf("samples.notice.installed", &[("pack", &name)]),
                    // Not enough room: how much it needs and how much there is, in words.
                    Err(cantus_content::install::InstallError::NoSpace { need, free }) => {
                        crate::i18n::tf(
                            "samples.notice.no_space",
                            &[
                                ("pack", &name),
                                ("need", &crate::views::samples_content::size(*need)),
                                ("free", &crate::views::samples_content::size(*free)),
                            ],
                        )
                    }
                    Err(e) => {
                        crate::i18n::tf("samples.notice.failed", &[("pack", &name), ("why", &e)])
                    }
                });
                self.samples.refresh();
            }
        }
        drop::resolve(self, ctx);
    }

    /// Add a folder of the user's to the browser (and the settings).
    pub fn add_sample_folder(&mut self, dir: PathBuf) {
        if !self.settings.sample_folders.contains(&dir) {
            self.settings.sample_folders.push(dir.clone());
            self.store_settings();
        }
        self.samples.open.insert(dir);
        self.samples.refresh();
    }

    /// Star a sound, or take its star away (the preview's star, r39:lo-rest): kept in the
    /// settings, listed first in the browser.
    pub fn toggle_sample_favourite(&mut self, path: &Path) {
        let favs = &mut self.settings.sample_favourites;
        match favs.iter().position(|p| p == path) {
            Some(i) => {
                favs.remove(i);
            }
            None => favs.push(path.to_path_buf()),
        }
        self.store_settings();
    }

    /// Whether a sound is starred.
    pub fn is_sample_favourite(&self, path: &Path) -> bool {
        self.settings.sample_favourites.iter().any(|p| p == path)
    }

    pub fn remove_sample_folder(&mut self, dir: &Path) {
        self.settings.sample_folders.retain(|d| d != dir);
        self.store_settings();
        self.samples.refresh();
    }
}
