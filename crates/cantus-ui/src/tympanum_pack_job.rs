//! **Export this kit as a sample pack** (round 43, BACKLOG §4c.3 item 2; ADR 0169's second
//! amendment): the modelled drums bake themselves and the bakes are written out as a
//! DrumGizmo-shaped kit another program can load — *a modelled instrument that hands you the
//! sample library it generated, with the drum that made it still on screen.*
//!
//! It lives here, in the application, and not in the engine, on purpose: the writer is
//! `cantus_content` (GPL-3.0-or-later) and `cantus-engine` is MPL-2.0 (ADR 0047), so the
//! engine must not depend on it. The application depends on both, which is exactly where a
//! job that joins them belongs.
//!
//! **One worker, two halves.** First every piece is baked — through the engine's own
//! `tympanum_bake::make`, so a drum already in the cache is read rather than rendered again —
//! and then every take is written. A take and a sample are one for one, so the bar counts
//! `2 × takes` and is honest at both halves.

use cantus_content::tympanum_pack::{self, Written};
use cantus_dsp::pulsus::bake::BakeSpec;
use cantus_engine::inst::tympanum_bake as bakes;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;
use std::thread::JoinHandle;

/// A piece to write out: what the kit calls it, the key it plays on, where its struck voice
/// stands, and what it would be baked at.
#[derive(Clone, Debug, PartialEq)]
pub struct Asked {
    pub name: String,
    pub key: u8,
    pub table: u8,
    pub piece: u16,
    pub spec: BakeSpec,
}

/// What the drums were made of, written into the folder as `cantus-physics.json`.
///
/// It names the model, the tables and the settings rather than copying the constants out of
/// them: a table *is* the drum (its constants are generated, pinned to `DSP_VERSION`), so the
/// kit, the table and the version say exactly which physics made each file — and a reader
/// with Cantus can make the sound again, at any velocity, with the pieces hearing each other.
pub fn physics_json(kit: &str, rate: f32, asked: &[Asked]) -> String {
    let esc = |s: &str| s.replace('\\', "\\\\").replace('"', "\\\"");
    let mut s = String::from("{\n");
    s.push_str("  \"made_by\": \"Cantus, Tympanum model 7 (the struck drum)\",\n");
    s.push_str(&format!(
        "  \"dsp_version\": {},\n  \"kit\": \"{}\",\n  \"rate\": {},\n",
        cantus_dsp::DSP_VERSION,
        esc(kit),
        rate as u32
    ));
    s.push_str("  \"pieces\": [\n");
    for (i, a) in asked.iter().enumerate() {
        let vels: Vec<String> = a.spec.velocities.iter().map(|v| v.to_string()).collect();
        s.push_str(&format!(
            "    {{\"name\": \"{}\", \"key\": {}, \"piece\": {}, \"table\": {}, \"tuning_ratio\": {}, \"ring\": {}, \"gain\": {}, \"velocities\": [{}], \"takes\": {}}}{}\n",
            esc(&a.name),
            a.key,
            a.piece,
            a.table,
            a.spec.ratio,
            a.spec.decay,
            a.spec.gain,
            vels.join(", "),
            a.spec.takes,
            if i + 1 == asked.len() { "" } else { "," }
        ));
    }
    s.push_str("  ]\n}\n");
    s
}

/// A kit being written out.
pub struct Job {
    pub kit: String,
    pub dir: PathBuf,
    done: Arc<AtomicUsize>,
    all: usize,
    stop: Arc<AtomicBool>,
    worker: Option<JoinHandle<Result<Written, String>>>,
    /// Set once the worker is in: what it wrote, or why it did not.
    pub result: Option<Result<Written, String>>,
}

impl std::fmt::Debug for Job {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Job")
            .field("kit", &self.kit)
            .field("dir", &self.dir)
            .field("done", &self.done.load(Ordering::Relaxed))
            .field("all", &self.all)
            .finish()
    }
}

impl Job {
    /// Start writing `asked` into `dir`. `None` when there is nothing to write.
    pub fn start(kit: &str, dir: PathBuf, asked: Vec<Asked>, rate: f32) -> Option<Job> {
        let takes: usize = asked
            .iter()
            .map(|a| a.spec.velocities.len().max(1) * a.spec.takes.max(1))
            .sum();
        if asked.is_empty() || takes == 0 {
            return None;
        }
        let done = Arc::new(AtomicUsize::new(0));
        let stop = Arc::new(AtomicBool::new(false));
        let physics = physics_json(kit, rate, &asked);
        let (name, folder) = (kit.to_string(), dir.clone());
        let (d, s) = (done.clone(), stop.clone());
        let worker = std::thread::Builder::new()
            .name("cantus-tympanum-pack".into())
            .spawn(move || {
                // First half: the pieces themselves, read from their cache where it has them.
                let mut made = Vec::with_capacity(asked.len());
                for a in &asked {
                    let key = bakes::Key::of(&name, a.piece, a.table, &a.spec, rate);
                    let before = d.load(Ordering::Relaxed);
                    let b = bakes::make(&key, &a.spec, rate, &mut |n, _| {
                        d.store(before + n, Ordering::Relaxed);
                        !s.load(Ordering::Relaxed)
                    })
                    .ok_or_else(|| format!("{}: this piece could not be baked", a.name))?;
                    d.store(before + b.count(), Ordering::Relaxed);
                    made.push(b);
                }
                // Second half: the files.
                let pieces: Vec<tympanum_pack::Piece<'_>> = asked
                    .iter()
                    .zip(&made)
                    .map(|(a, b)| tympanum_pack::Piece {
                        name: a.name.clone(),
                        key: a.key,
                        bake: b,
                    })
                    .collect();
                let base = d.load(Ordering::Relaxed);
                tympanum_pack::export(
                    &folder,
                    &name,
                    &pieces,
                    rate as u32,
                    &physics,
                    &s,
                    &mut |n, _| d.store(base + n, Ordering::Relaxed),
                )
            })
            .ok()?;
        Some(Job {
            kit: kit.to_string(),
            dir,
            done,
            all: takes * 2,
            stop,
            worker: Some(worker),
            result: None,
        })
    }

    /// How far it has got: `(done, all)` over the bakes and the files together.
    pub fn progress(&self) -> (usize, usize) {
        (self.done.load(Ordering::Relaxed).min(self.all), self.all)
    }

    /// Whether it is still working (after [`Self::poll`]).
    pub fn running(&self) -> bool {
        self.worker.is_some()
    }

    /// Take the worker's answer once it is finished. Called from the frame, so it never waits.
    pub fn poll(&mut self) {
        let Some(w) = self.worker.as_ref() else {
            return;
        };
        if !w.is_finished() {
            return;
        }
        let w = self.worker.take().expect("just seen");
        self.result = Some(match w.join() {
            Ok(r) => r,
            // A panic in the worker must not take the window with it.
            Err(_) => Err("the kit's writer stopped".into()),
        });
    }

    /// Give up (the face's *Stop*). The worker leaves what it has written where it is: a
    /// folder with some of a kit in it, which the message says.
    pub fn stop(&self) {
        self.stop.store(true, Ordering::Relaxed);
    }

    /// Wait for it, up to `ms` — the offline paths and the tests, never the window.
    pub fn settle(&mut self, ms: u64) {
        let until = std::time::Instant::now() + std::time::Duration::from_millis(ms);
        loop {
            self.poll();
            if !self.running() || std::time::Instant::now() >= until {
                return;
            }
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
    }
}

#[cfg(test)]
#[path = "tympanum_pack_job_tests.rs"]
mod tests;
