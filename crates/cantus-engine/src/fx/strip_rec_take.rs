//! The recorder's take writer (round 47, ADR 0182): a thread that copies a take out of a
//! recorder's ring into a 32-bit float stereo WAV — the bits that reached the slot, no
//! conversion. **Off the audio thread and off the interface's**: the audio thread only ever
//! writes the ring, the interface only starts and polls the job.
//!
//! Two kinds of take: a **span** of the ring already played (*Keep* on the always-listening
//! picture: retroactive), and a **live** take (*Record*, *Arm*), followed as the ring grows
//! until the recorder marks its end. The header is written again every
//! [`FLUSH_EVERY`], so a crash loses at most that much of a take being written (the
//! file is repaired as a recording's is, `recovery::repair_wav`).
//!
//! **A take's file is its own from the moment it is asked for**: created here with
//! `create_new` before the writer starts (on the caller's thread, never the audio
//! thread), so two takes begun in the same frame — two recorders on one strip, two Cantus
//! windows with unsaved projects sharing a recordings folder — can never get one name:
//! the second finds the first's file and takes the next name ([`TakeJob::spawn_unique`]).

use super::strip_rec_ring::RecRing;
use std::fs::File;
use std::io::{self, BufWriter};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

const FLUSH_EVERY: Duration = Duration::from_millis(500);
const IDLE: Duration = Duration::from_millis(5);
/// Frames copied per step.
const CHUNK: u64 = 8_192;

/// Which frames a job writes.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Span {
    /// `[from, to)`, already in the ring.
    Fixed { from: u64, to: u64 },
    /// From `from` until take `serial` ends.
    Live { from: u64, serial: u64 },
}

/// A take on disk.
#[derive(Clone, Debug, PartialEq)]
pub struct TakeFile {
    pub path: PathBuf,
    /// The ring's frame its first frame was.
    pub from: u64,
    pub frames: u64,
    pub rate: u32,
    /// Its highest absolute sample.
    pub peak: f32,
    /// Frames the ring had overwritten before they were copied (written as silence).
    pub lost: u64,
}

/// A take being written.
#[derive(Debug)]
pub struct TakeJob {
    pub path: PathBuf,
    pub span: Span,
    cancel: Arc<AtomicBool>,
    done_frames: Arc<AtomicU64>,
    thread: Option<JoinHandle<Result<TakeFile, String>>>,
}

impl TakeJob {
    /// Start writing `span` of `ring` into `path`, a new file: refused (`AlreadyExists`)
    /// when something is there already.
    pub fn spawn(ring: Arc<RecRing>, span: Span, path: PathBuf) -> io::Result<TakeJob> {
        if let Some(dir) = path.parent() {
            std::fs::create_dir_all(dir)?;
        }
        let file = reserve(&path)?;
        TakeJob::start(ring, span, path, file)
    }

    /// Start writing `span` of `ring` into the first free name in `dir`: `base`, else
    /// `base (2)`, `base (3)`… — each tried by creating it, so the name is taken the
    /// moment it is found free.
    pub fn spawn_unique(
        ring: Arc<RecRing>,
        span: Span,
        dir: &Path,
        base: &str,
    ) -> io::Result<TakeJob> {
        std::fs::create_dir_all(dir)?;
        let (stem, ext) = match base.rsplit_once('.') {
            Some((s, e)) => (s, format!(".{e}")),
            None => (base, String::new()),
        };
        for n in 1..=10_000u32 {
            let name = if n == 1 {
                base.to_string()
            } else {
                format!("{stem} ({n}){ext}")
            };
            let path = dir.join(name);
            match reserve(&path) {
                Ok(file) => return TakeJob::start(ring, span, path, file),
                Err(e) if e.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(e) => return Err(e),
            }
        }
        Err(io::Error::new(
            io::ErrorKind::AlreadyExists,
            "no free name for the take",
        ))
    }

    fn start(ring: Arc<RecRing>, span: Span, path: PathBuf, file: File) -> io::Result<TakeJob> {
        let cancel = Arc::new(AtomicBool::new(false));
        let done_frames = Arc::new(AtomicU64::new(0));
        let (c, d, p) = (cancel.clone(), done_frames.clone(), path.clone());
        let thread = std::thread::Builder::new()
            .name("cantus-strip-rec".into())
            .spawn(move || write(&ring, span, file, &p, &c, &d));
        let thread = match thread {
            Ok(t) => t,
            Err(e) => {
                // The name was reserved for a writer that never started: give it back.
                let _ = std::fs::remove_file(&path);
                return Err(e);
            }
        };
        Ok(TakeJob {
            path,
            span,
            cancel,
            done_frames,
            thread: Some(thread),
        })
    }

    /// Frames on disk so far.
    pub fn frames(&self) -> u64 {
        self.done_frames.load(Ordering::Acquire)
    }

    pub fn finished(&self) -> bool {
        self.thread.as_ref().is_none_or(|t| t.is_finished())
    }

    /// The file, once the job is finished (`None` while it runs).
    pub fn poll(&mut self) -> Option<Result<TakeFile, String>> {
        if !self.finished() {
            return None;
        }
        let t = self.thread.take()?;
        Some(
            t.join()
                .unwrap_or_else(|_| Err("the take writer stopped".into())),
        )
    }

    /// Wait for it.
    pub fn wait(mut self) -> Result<TakeFile, String> {
        match self.thread.take() {
            Some(t) => t
                .join()
                .unwrap_or_else(|_| Err("the take writer stopped".into())),
            None => Err("already taken".into()),
        }
    }

    /// Give up: the file is deleted.
    pub fn cancel(self) {
        self.cancel.store(true, Ordering::Release);
    }
}

fn spec(rate: u32) -> hound::WavSpec {
    hound::WavSpec {
        channels: 2,
        sample_rate: rate,
        bits_per_sample: 32,
        sample_format: hound::SampleFormat::Float,
    }
}

/// A new file at `path`, created now (`create_new`: refused when anything is there, an
/// atomic test across threads and processes).
fn reserve(path: &Path) -> io::Result<File> {
    std::fs::OpenOptions::new()
        .read(true)
        .write(true)
        .create_new(true)
        .open(path)
}

fn write(
    ring: &RecRing,
    span: Span,
    file: File,
    path: &Path,
    cancel: &AtomicBool,
    done: &AtomicU64,
) -> Result<TakeFile, String> {
    let w = hound::WavWriter::new(BufWriter::new(file), spec(ring.rate()));
    let mut w = match w {
        Ok(w) => w,
        Err(e) => {
            let _ = std::fs::remove_file(path);
            return Err(e.to_string());
        }
    };
    let (from, fixed_to) = match span {
        Span::Fixed { from, to } => (from, Some(to.max(from))),
        Span::Live { from, .. } => (from, None),
    };
    let mut at = from;
    let (mut peak, mut lost) = (0.0f32, 0u64);
    let mut buf = vec![0.0f32; (CHUNK * 2) as usize];
    let mut flushed = Instant::now();
    loop {
        if cancel.load(Ordering::Acquire) {
            drop(w);
            let _ = std::fs::remove_file(path);
            return Err("cancelled".into());
        }
        let end = match (fixed_to, span) {
            (Some(t), _) => Some(t),
            (None, Span::Live { serial, .. }) => ring.end_of(serial),
            _ => None,
        };
        let head = ring.written();
        let stop = end.map_or(head, |e| e.min(head));
        if at >= stop {
            if end.is_some_and(|e| at >= e) {
                break;
            }
            std::thread::sleep(IDLE);
            continue;
        }
        let n = (stop - at).min(CHUNK);
        let out = &mut buf[..(n * 2) as usize];
        let good = ring.read(at, out);
        lost += good.saturating_sub(at).min(n);
        for x in out.iter() {
            peak = peak.max(x.abs());
            w.write_sample(*x).map_err(|e| e.to_string())?;
        }
        at += n;
        done.store(at - from, Ordering::Release);
        if flushed.elapsed() >= FLUSH_EVERY {
            w.flush().map_err(|e| e.to_string())?;
            flushed = Instant::now();
        }
    }
    w.finalize().map_err(|e| e.to_string())?;
    Ok(TakeFile {
        path: path.to_path_buf(),
        from,
        frames: at - from,
        rate: ring.rate(),
        peak,
        lost,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_span_reaches_the_file_to_the_bit() {
        let ring = Arc::new(RecRing::new(4_000, 48_000, 4_000));
        for f in 0..3_000u64 {
            ring.put(f, f as f32 * 1e-4, -(f as f32) * 1e-4);
        }
        ring.publish(3_000);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("t.wav");
        let job = TakeJob::spawn(
            ring,
            Span::Fixed {
                from: 500,
                to: 2_500,
            },
            path.clone(),
        )
        .unwrap();
        let done = job.wait().unwrap();
        assert_eq!((done.frames, done.lost), (2_000, 0));
        let mut r = hound::WavReader::open(&path).unwrap();
        let s: Vec<f32> = r.samples::<f32>().map(|x| x.unwrap()).collect();
        assert_eq!(s.len(), 4_000);
        for k in 0..2_000 {
            let f = (500 + k) as f32;
            assert_eq!(s[2 * k].to_bits(), (f * 1e-4).to_bits());
            assert_eq!(s[2 * k + 1].to_bits(), (-f * 1e-4).to_bits());
        }
    }
    fn filled(frames: u64, k: f32) -> Arc<RecRing> {
        let ring = Arc::new(RecRing::new(
            frames as usize + 1_000,
            48_000,
            frames as usize + 1_000,
        ));
        for f in 0..frames {
            ring.put(f, k + f as f32 * 1e-6, -k);
        }
        ring.publish(frames);
        ring
    }

    /// Two takes begun together — two recorders on one strip in one frame, two Cantus
    /// windows sharing a recordings folder (threads here: `create_new` is the one test
    /// either way) — never share a file, and one given up leaves the others whole.
    #[test]
    fn takes_begun_together_never_share_a_file() {
        let dir = tempfile::tempdir().unwrap();
        let base = "2026-12-08 10-00-00 Strip 1.wav";
        let jobs: Vec<TakeJob> = std::thread::scope(|s| {
            let hs: Vec<_> = (0..8)
                .map(|i| {
                    let d = dir.path();
                    s.spawn(move || {
                        let span = Span::Fixed { from: 0, to: 2_000 };
                        TakeJob::spawn_unique(filled(2_000, i as f32), span, d, base).unwrap()
                    })
                })
                .collect();
            hs.into_iter().map(|h| h.join().unwrap()).collect()
        });
        let mut paths: Vec<_> = jobs.iter().map(|j| j.path.clone()).collect();
        paths.sort();
        paths.dedup();
        assert_eq!(paths.len(), 8, "eight names: {paths:?}");
        let mut jobs = jobs.into_iter();
        let gone = jobs.next().unwrap();
        let gone_path = gone.path.clone();
        gone.cancel();
        for j in jobs {
            let done = j.wait().unwrap();
            let mut r = hound::WavReader::open(&done.path).unwrap();
            let s: Vec<f32> = r.samples::<f32>().map(|x| x.unwrap()).collect();
            assert_eq!(s.len(), 4_000, "{:?} whole", done.path);
            let k = s[1].abs();
            for f in 0..2_000usize {
                assert_eq!(s[2 * f].to_bits(), (k + f as f32 * 1e-6).to_bits());
            }
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
        assert!(paths
            .iter()
            .filter(|p| **p != gone_path)
            .all(|p| p.is_file()));
        // A name already taken is refused, never written over.
        let taken = dir.path().join("taken.wav");
        std::fs::write(&taken, b"theirs").unwrap();
        let span = Span::Fixed { from: 0, to: 10 };
        assert!(TakeJob::spawn(filled(10, 0.5), span, taken.clone()).is_err());
        assert_eq!(std::fs::read(&taken).unwrap(), b"theirs");
    }
}
