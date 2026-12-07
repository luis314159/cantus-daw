//! **Made clips' renders** (round 46, ADR 0180): the render of a clip's make (a riser over a
//! window of its source, `cantus_dsp::riser`) made off the audio thread and off the UI
//! thread by [`MakeService`]'s worker, and attached by [`crate::SampleCache`] in the
//! snapshot in place of the source — so real time, the export, the stems and a bounce hear
//! the same samples.
//!
//! **While a render is on its way** the clip plays the newest render it had at the engine's
//! rate, else its source: never silence; and [`crate::SampleCache::loading`] says so, so an
//! export waits for it. Renders are kept on disk by content (`<data>/cache/make/<key>.f32`),
//! so a project opened again plays its made clips at once.

use cantus_core::make::{Make, MakeKind, MAKE_VERSION};
use cantus_core::{ClipId, SampleData, Snapshot};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Condvar, Mutex};

/// The renders kept per clip: the one it plays and the ones before (undo, redo).
pub const HISTORY: usize = 3;
const MAGIC: &[u8; 8] = b"CMAKE001";

/// The key of a clip's render: FNV-1a over the file's name, size and time, the make (its
/// settings, window and length), the rate and [`MAKE_VERSION`].
pub fn render_key(path: &Path, make: &Make, rate: u32) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut eat = |b: &[u8]| {
        for x in b {
            h ^= u64::from(*x);
            h = h.wrapping_mul(0x0100_0000_01b3);
        }
    };
    eat(path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_default()
        .as_bytes());
    if let Ok(m) = std::fs::metadata(path) {
        eat(&m.len().to_le_bytes());
        if let Ok(t) = m.modified().and_then(|t| {
            t.duration_since(std::time::UNIX_EPOCH)
                .map_err(std::io::Error::other)
        }) {
            eat(&t.as_nanos().to_le_bytes());
        }
    }
    eat(format!("{make:?}").as_bytes());
    eat(&rate.to_le_bytes());
    eat(&MAKE_VERSION.to_le_bytes());
    h
}

/// Render `make` over the file at `path` (whose own rate is `source_rate`) at `rate`.
pub fn render_make(
    path: &Path,
    make: &Make,
    source_rate: u32,
    rate: u32,
) -> Result<SampleData, String> {
    if !make.is_valid() {
        return Err("invalid make".into());
    }
    let d = crate::samples::decode_audio(path, rate)?;
    let ch = d.channels.max(1) as usize;
    let total = d.frames.len() / ch;
    let scale = if source_rate > 0 {
        f64::from(rate) / f64::from(source_rate)
    } else {
        1.0
    };
    let a = ((make.from.0 as f64 * scale).round() as usize).min(total);
    let b = ((make.from.1 as f64 * scale).round() as usize).clamp(a, total);
    let window: Vec<Vec<f32>> = (0..ch.min(2))
        .map(|c| (a..b).map(|i| d.frames[i * ch + c]).collect())
        .collect();
    let refs: Vec<&[f32]> = window.iter().map(Vec::as_slice).collect();
    let len = make.frames(rate);
    let beat = make.beat_s * f64::from(rate);
    let sr = rate as f32;
    let [mut l, mut r] = match &make.kind {
        MakeKind::Riser(x) => cantus_dsp::riser::render(&refs, sr, &x.dsp(false), len, beat),
        MakeKind::Downlifter(x) => cantus_dsp::riser::render(&refs, sr, &x.dsp(true), len, beat),
        MakeKind::Swell(x) => cantus_dsp::makes::swell(&refs, sr, &x.dsp(), beat),
        MakeKind::Reverse => cantus_dsp::makes::reverse(&refs),
        MakeKind::TapeStop(x) => cantus_dsp::makes::tape_stop(&refs, sr, &x.dsp(), len, beat),
        MakeKind::Stutter(x) => cantus_dsp::makes::stutter(&refs, &x.dsp(), len, beat),
    };
    // Exactly the clip's length (a window-long kind's, resampled, may differ by a frame).
    l.resize(len, 0.0);
    r.resize(len, 0.0);
    let mut frames = Vec::with_capacity(len * 2);
    for i in 0..len {
        frames.push(l[i]);
        frames.push(r[i]);
    }
    Ok(SampleData {
        stream: None,
        rate,
        channels: 2,
        frames: frames.into(),
    })
}

fn disk_path(dir: &Path, key: u64) -> PathBuf {
    dir.join(format!("{key:016x}.f32"))
}

fn read_disk(dir: &Path, key: u64) -> Option<SampleData> {
    let bytes = std::fs::read(disk_path(dir, key)).ok()?;
    if bytes.len() < 16 || &bytes[..8] != MAGIC {
        return None;
    }
    let rate = u32::from_le_bytes(bytes[8..12].try_into().ok()?);
    let channels = bytes[12];
    let body = &bytes[16..];
    if body.len() % 4 != 0 {
        return None;
    }
    let frames: Vec<f32> = body
        .chunks_exact(4)
        .map(|c| f32::from_le_bytes([c[0], c[1], c[2], c[3]]))
        .collect();
    Some(SampleData {
        stream: None,
        rate,
        channels,
        frames: frames.into(),
    })
}

fn write_disk(dir: &Path, key: u64, d: &SampleData) {
    if std::fs::create_dir_all(dir).is_err() {
        return;
    }
    let mut bytes = Vec::with_capacity(16 + d.frames.len() * 4);
    bytes.extend_from_slice(MAGIC);
    bytes.extend_from_slice(&d.rate.to_le_bytes());
    bytes.extend_from_slice(&[d.channels, 0, 0, 0]);
    for v in d.frames.iter() {
        bytes.extend_from_slice(&v.to_le_bytes());
    }
    // Written under a name of its own, renamed when whole.
    let part = disk_path(dir, key).with_extension("part");
    if std::fs::write(&part, &bytes).is_ok() && std::fs::rename(&part, disk_path(dir, key)).is_err()
    {
        let _ = std::fs::remove_file(&part);
    }
}

struct Job {
    clip: ClipId,
    key: u64,
    path: PathBuf,
    make: Arc<Make>,
    source_rate: u32,
    rate: u32,
}

#[derive(Default)]
struct State {
    disk: Option<PathBuf>,
    queue: VecDeque<Job>,
    finished: Vec<(u64, Result<SampleData, String>)>,
    worker: bool,
    closed: bool,
}

#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    wake: Condvar,
}

impl Shared {
    fn lock(&self) -> std::sync::MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(|e| e.into_inner())
    }
}

/// See the module docs. Its state sits behind a mutex no audio thread ever takes.
#[derive(Default)]
pub struct MakeService {
    shared: Arc<Shared>,
}

impl std::fmt::Debug for MakeService {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("MakeService")
    }
}

impl Drop for MakeService {
    fn drop(&mut self) {
        self.shared.lock().closed = true;
        self.shared.wake.notify_all();
    }
}

impl MakeService {
    /// Keep renders on disk in `dir` (the boot path sets `<data>/cache/make`).
    pub fn set_disk_cache(&self, dir: Option<PathBuf>) {
        self.shared.lock().disk = dir;
    }

    fn disk(&self) -> Option<PathBuf> {
        self.shared.lock().disk.clone()
    }

    /// Render now, on this thread (tests, one-off renders), through the disk cache.
    pub fn render_now(
        &self,
        key: u64,
        path: &Path,
        make: &Make,
        source_rate: u32,
        rate: u32,
    ) -> Result<SampleData, String> {
        let disk = self.disk();
        if let Some(d) = disk.as_deref().and_then(|dir| read_disk(dir, key)) {
            return Ok(d);
        }
        let d = render_make(path, make, source_rate, rate)?;
        if let Some(dir) = disk {
            write_disk(&dir, key, &d);
        }
        Ok(d)
    }

    /// Queue a render; a waiting one for the same clip is replaced (its key returned).
    fn queue(&self, job: Job) -> Option<u64> {
        let mut st = self.shared.lock();
        let mut replaced = None;
        st.queue.retain(|j| {
            if j.clip == job.clip {
                replaced = Some(j.key);
                false
            } else {
                true
            }
        });
        st.queue.push_back(job);
        if !st.worker {
            st.worker = true;
            let shared = self.shared.clone();
            let _ = std::thread::Builder::new()
                .name("cantus-make".into())
                .spawn(move || worker(shared));
        }
        drop(st);
        self.shared.wake.notify_all();
        replaced
    }

    fn take_finished(&self) -> Vec<(u64, Result<SampleData, String>)> {
        std::mem::take(&mut self.shared.lock().finished)
    }
}

fn worker(shared: Arc<Shared>) {
    loop {
        let (job, disk) = {
            let mut st = shared.lock();
            loop {
                if st.closed {
                    st.worker = false;
                    return;
                }
                if let Some(j) = st.queue.pop_front() {
                    break (j, st.disk.clone());
                }
                st = shared.wake.wait(st).unwrap_or_else(|e| e.into_inner());
            }
        };
        let r = match disk.as_deref().and_then(|d| read_disk(d, job.key)) {
            Some(d) => Ok(d),
            None => {
                let r = render_make(&job.path, &job.make, job.source_rate, job.rate);
                if let (Ok(d), Some(dir)) = (&r, disk.as_deref()) {
                    write_disk(dir, job.key, d);
                }
                r
            }
        };
        shared.lock().finished.push((job.key, r));
    }
}

/// The sample cache's side: which render each made clip plays, what is on its way, and
/// letting go of renders nothing plays (never on the audio thread: a render no snapshot
/// asks for waits in the graveyard until this is its last holder).
#[derive(Debug, Default)]
pub(crate) struct Renders {
    pub service: Arc<MakeService>,
    done: HashMap<u64, Arc<SampleData>>,
    pending: HashSet<u64>,
    failed: HashMap<u64, (PathBuf, String)>,
    last: HashMap<ClipId, Vec<u64>>,
    graveyard: Vec<Arc<SampleData>>,
}

impl Renders {
    fn remember(&mut self, clip: ClipId, key: u64) {
        let h = self.last.entry(clip).or_default();
        h.retain(|k| *k != key);
        h.insert(0, key);
        h.truncate(HISTORY);
    }

    /// Attach every made clip's render, made here (`background` off) or queued.
    pub fn attach(
        &mut self,
        snapshot: &mut Snapshot,
        rate: u32,
        background: bool,
        resolve: &dyn Fn(&str) -> PathBuf,
    ) -> Vec<(PathBuf, String)> {
        let mut errors = Vec::new();
        let mut used = HashSet::new();
        let mut seen = HashSet::new();
        for track in &mut snapshot.tracks {
            for clip in &mut track.audio {
                let Some(make) = clip.make.clone() else {
                    continue;
                };
                seen.insert(clip.clip);
                let path = resolve(&clip.path);
                let key = render_key(&path, &make, rate);
                used.insert(key);
                if !self.done.contains_key(&key)
                    && !self.failed.contains_key(&key)
                    && !self.pending.contains(&key)
                {
                    if background {
                        let job = Job {
                            clip: clip.clip,
                            key,
                            path: path.clone(),
                            make: make.clone(),
                            source_rate: clip.source_rate,
                            rate,
                        };
                        if let Some(old) = self.service.queue(job) {
                            self.pending.remove(&old);
                        }
                        self.pending.insert(key);
                    } else {
                        match self
                            .service
                            .render_now(key, &path, &make, clip.source_rate, rate)
                        {
                            Ok(d) => {
                                self.done.insert(key, Arc::new(d));
                            }
                            Err(e) => {
                                self.failed.insert(key, (path.clone(), e));
                            }
                        }
                    }
                }
                // Its own render, else the newest it had at this rate, else its source.
                let data = self.done.get(&key).cloned().or_else(|| {
                    self.last.get(&clip.clip).and_then(|h| {
                        h.iter()
                            .filter_map(|k| self.done.get(k))
                            .find(|d| d.rate == rate)
                            .cloned()
                    })
                });
                if self.done.contains_key(&key) {
                    self.remember(clip.clip, key);
                }
                match data {
                    Some(d) => {
                        clip.data = Some(d);
                        clip.slip = 0.0;
                        // Laid from the content's origin, as an unwarped clip (a warp the
                        // region also holds does not place it).
                        clip.zero_at = None;
                    }
                    None => {
                        if let Some((_, e)) = self.failed.get(&key) {
                            if !errors.iter().any(|(p, _)| *p == path) {
                                errors.push((path, e.clone()));
                            }
                        }
                    }
                }
            }
        }
        self.last.retain(|c, _| seen.contains(c));
        let keep: HashSet<u64> = used
            .iter()
            .copied()
            .chain(self.last.values().flatten().copied())
            .collect();
        let gone: Vec<u64> = self
            .done
            .keys()
            .filter(|k| !keep.contains(k))
            .copied()
            .collect();
        for k in gone {
            if let Some(d) = self.done.remove(&k) {
                self.graveyard.push(d);
            }
        }
        self.sweep();
        errors
    }

    pub fn sweep(&mut self) {
        self.graveyard.retain(|d| Arc::strong_count(d) > 1);
    }

    /// Take in what the worker finished; whether anything arrived.
    pub fn poll(&mut self) -> bool {
        let mut any = false;
        for (key, r) in self.service.take_finished() {
            self.pending.remove(&key);
            any = true;
            match r {
                Ok(d) => {
                    self.done.insert(key, Arc::new(d));
                }
                Err(e) => {
                    self.failed.insert(key, (PathBuf::new(), e));
                }
            }
        }
        self.sweep();
        any
    }

    /// The file at `path` is to be tried again: its failed renders forgotten.
    pub fn forget(&mut self, path: &Path) {
        self.failed
            .retain(|_, (p, _)| p != path && !p.as_os_str().is_empty());
    }

    pub fn pending(&self) -> usize {
        self.pending.len()
    }

    /// The newest render `clip` played (the panel draws its waveform).
    pub fn latest(&self, clip: ClipId) -> Option<Arc<SampleData>> {
        self.last
            .get(&clip)?
            .iter()
            .find_map(|k| self.done.get(k))
            .cloned()
    }
}
