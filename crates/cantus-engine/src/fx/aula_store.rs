//! Aula's responses off the audio thread (ADR 0112): the files the project names, read once
//! and kept; Cantus's own responses, made at the engine's rate; and every kernel handed to
//! an engine, kept here too.
//!
//! **Why a pool**: a unit swaps kernels on the audio thread, where nothing may be freed.
//! Every kernel a unit holds has a sibling here, so the unit letting one go is an atomic
//! decrement and never a free (the sample cache's rule, `crate::samples`). A kernel no unit
//! holds any more (its count is the pool's alone) is freed here, on the next build, off the
//! audio thread.
//!
//! **How a file gets here**: [`prepare`] runs where every snapshot is compiled
//! (`EngineHandle::compile`, live and offline), so every response a snapshot names is read
//! before an engine asks for its kernel ([`build`]).

use super::aula::{AulaNeed, Memory};
use cantus_core::Snapshot;
use cantus_dsp::aula::prepare_at as prepare_kernel;
use cantus_dsp::aula_conv::State;
use cantus_dsp::aula_kernel::{Kernel, Layout};
use cantus_dsp::aula_shape::{bands, overview, Ir, Shape};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex, OnceLock};

/// What became of a file a project names.
#[derive(Clone, Debug, PartialEq)]
pub enum IrStatus {
    /// Read: its rate, channels and length (seconds).
    Loaded {
        rate: u32,
        channels: usize,
        seconds: f32,
    },
    Failed(String),
    /// Never asked for.
    Unknown,
}

/// A kernel and what the editor draws from it.
#[derive(Clone, Debug)]
pub struct Built {
    pub kernel: Arc<Kernel>,
    /// The shaped response's outline (`OUTLINE` peaks, linear).
    pub outline: Arc<[f32]>,
    pub seconds: f32,
    /// Whether its source was there (a file that failed builds silence).
    pub found: bool,
    /// Round 51 (Aula's face): the same spans' peaks of the shaped response's lows and
    /// highs at the rate it plays at (`cantus_dsp::aula_shape::bands`), linear — the
    /// highs as high as they go, measured once when the kernel is made.
    pub lows: Arc<[f32]>,
    pub highs: Arc<[f32]>,
}

/// Points in a response's outline.
pub const OUTLINE: usize = 512;
/// Kernels kept once no unit holds them (undo, a second instance of the same room).
const SPARE: usize = 6;
/// Cantus's own responses kept, made, at a rate.
const MADE: usize = 4;

#[derive(Default)]
struct Store {
    /// Files by key: where it was read from and what it held.
    files: HashMap<u64, (PathBuf, Result<Arc<Ir>, String>)>,
    /// Cantus's own, by (index, rate), newest last.
    made: Vec<((u64, u32), Arc<Ir>)>,
    /// Kernels by what made them, oldest first.
    pool: Vec<(PoolKey, Built)>,
    silent: Vec<Arc<Kernel>>,
    /// Sources at the editor's rate, and the outlines drawn from them, newest last.
    previews: Vec<(u64, Arc<Ir>)>,
    outlines: Vec<((u64, [u32; 9]), Outline)>,
}

/// A response's picture for the editor: drawn from a copy at a low rate, so a knob moving
/// redraws it at once without building a kernel.
#[derive(Clone, Debug)]
pub struct Outline {
    /// [`OUTLINE`] peaks over the response's length, linear.
    pub peaks: Arc<[f32]>,
    pub seconds: f32,
    /// 1 mono, 2 stereo, 4 true stereo.
    pub paths: usize,
    /// Whether its source was there.
    pub found: bool,
    /// Round 51 (Aula's face): the same spans' peaks of the response's lows and of its
    /// highs (`cantus_dsp::aula_shape::bands`), linear. The highs reach what the outline's
    /// rate holds (its Nyquist, 6 kHz).
    pub lows: Arc<[f32]>,
    pub highs: Arc<[f32]>,
}

impl Outline {
    /// No response (a file not read): nothing to draw.
    pub fn empty() -> Outline {
        Outline {
            peaks: vec![0.0; OUTLINE].into(),
            seconds: 0.0,
            paths: 0,
            found: false,
            lows: vec![0.0; OUTLINE].into(),
            highs: vec![0.0; OUTLINE].into(),
        }
    }
}

/// The rate the editor's outlines are drawn at.
const PREVIEW_RATE: f32 = 12_000.0;
const PREVIEWS: usize = 8;
const OUTLINES: usize = 24;

/// The outline of the response `source` shaped by `shape` (the bits of
/// [`shape_bits`]): from the store when drawn before, else drawn here and kept. The store
/// is locked only to look and to keep, never while drawing. Off the interface's thread
/// since round 51 ([`outline_now`] asks for it); a render's or a test's to call.
pub fn outline(source: u64, shape: [u32; 9]) -> Outline {
    if let Some(o) = cached_outline(source, shape) {
        return o;
    }
    let Some(src) = preview_source(source) else {
        return Outline::empty();
    };
    let shape_of = AulaNeed {
        source,
        shape,
        cap: Layout::default(),
    }
    .shape();
    let mut ir = cantus_dsp::aula_shape::shape(&src, PREVIEW_RATE, &shape_of, true);
    let gain = trim_of(source);
    if gain != 1.0 {
        ir.channels.iter_mut().flatten().for_each(|v| *v *= gain);
    }
    let (lows, highs) = bands(&ir, OUTLINE);
    let o = Outline {
        peaks: overview(&ir, OUTLINE).into(),
        seconds: ir.seconds(),
        paths: ir.format.paths(),
        found: true,
        lows: lows.into(),
        highs: highs.into(),
    };
    let mut s = store().lock().unwrap_or_else(|e| e.into_inner());
    if !s.outlines.iter().any(|(k, _)| *k == (source, shape)) {
        s.outlines.push(((source, shape), o.clone()));
        if s.outlines.len() > OUTLINES {
            s.outlines.remove(0);
        }
    }
    o
}

/// The outline drawn before for `source` and `shape`, if it is in the store.
fn cached_outline(source: u64, shape: [u32; 9]) -> Option<Outline> {
    let s = store().lock().unwrap_or_else(|e| e.into_inner());
    s.outlines
        .iter()
        .find(|(k, _)| *k == (source, shape))
        .map(|(_, o)| o.clone())
}

/// `source` at the outlines' rate: from the store, else made (outside the lock) and kept;
/// `None` for a file not read (yet).
fn preview_source(source: u64) -> Option<Arc<Ir>> {
    let file = {
        let s = store().lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, ir)) = s.previews.iter().find(|(k, _)| *k == source) {
            return Some(ir.clone());
        }
        if is_file(source) {
            match s.files.get(&source) {
                Some((_, Ok(ir))) => Some(ir.clone()),
                _ => return None,
            }
        } else {
            None
        }
    };
    let made = Arc::new(match file {
        Some(ir) => cantus_dsp::aula_shape::shape(&ir, PREVIEW_RATE, &Shape::default(), false),
        None => cantus_dsp::aula_gen::factory(source as usize, PREVIEW_RATE),
    });
    let mut s = store().lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, ir)) = s.previews.iter().find(|(k, _)| *k == source) {
        return Some(ir.clone());
    }
    s.previews.push((source, made.clone()));
    if s.previews.len() > PREVIEWS {
        s.previews.remove(0);
    }
    Some(made)
}

/// The outline of `source` shaped by `shape` if it is drawn; else `None`, and it is asked
/// of the store's worker (once), which draws it off this thread — the interface's frame
/// never waits for a response to be made (round 51: the cathedral took about 33 ms at the
/// outlines' rate). Ask again on a later frame; [`pending`] says whether any is coming.
pub fn outline_now(source: u64, shape: [u32; 9]) -> Option<Outline> {
    if let Some(o) = cached_outline(source, shape) {
        return Some(o);
    }
    // A file not read yet draws nothing to wait for: its empty outline at once.
    if is_file(source) && file_ir(source).is_none() {
        return Some(outline(source, shape));
    }
    ask(Job::Outline(source, shape));
    None
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
struct PoolKey {
    source: u64,
    shape: [u32; 9],
    rate: u32,
    cap: Layout,
}

fn store() -> &'static Mutex<Store> {
    static S: OnceLock<Mutex<Store>> = OnceLock::new();
    S.get_or_init(|| Mutex::new(Store::default()))
}

/// The key of a file's response: FNV-1a of its path as the project stores it, with the top
/// bit set (Cantus's own are their small indices). Allocation-free: the audio thread uses it.
pub fn file_key(path: &str) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in path.as_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    h | (1 << 63)
}

/// Whether a key names a file (the others are Cantus's own).
pub fn is_file(key: u64) -> bool {
    key >> 63 == 1
}

/// Read every response `snapshot` names that is not read yet, resolving a stored path with
/// `resolve` (the project's folder). Returns the files that could not be read. Blocks on
/// the disk: for the thread that compiles snapshots, never the audio thread.
pub fn prepare(snapshot: &Snapshot, resolve: &dyn Fn(&str) -> PathBuf) -> Vec<(PathBuf, String)> {
    let mut errors = Vec::new();
    let slots = snapshot
        .strips
        .iter()
        .flat_map(|s| s.effects.iter())
        .chain(snapshot.master_effects.iter());
    for slot in slots {
        // fx3:arca — Arca's cabinet plays a file too.
        if !slot.spec.kind.takes_ir() {
            continue;
        }
        let Some(file) = &slot.spec.ir else { continue };
        if let Err(e) = load(&file.path, &resolve(&file.path)) {
            errors.push((resolve(&file.path), e));
        }
    }
    errors
}

/// Read the file at `at` as the response the project calls `path` (once: a second call is
/// answered from the store, unless it now resolves elsewhere or failed before).
pub fn load(path: &str, at: &Path) -> Result<Arc<Ir>, String> {
    let key = file_key(path);
    if let Ok(s) = store().lock() {
        if let Some((p, Ok(ir))) = s.files.get(&key) {
            if p == at {
                return Ok(ir.clone());
            }
        }
    }
    let read = super::aula_load::read(at).map(Arc::new);
    if let Ok(mut s) = store().lock() {
        s.files.insert(key, (at.to_path_buf(), read.clone()));
    }
    read
}

/// What became of the file the project calls `path`.
pub fn status(path: &str) -> IrStatus {
    let Ok(s) = store().lock() else {
        return IrStatus::Unknown;
    };
    match s.files.get(&file_key(path)) {
        Some((_, Ok(ir))) => IrStatus::Loaded {
            rate: ir.rate as u32,
            channels: ir.channels.len(),
            seconds: ir.seconds(),
        },
        Some((_, Err(e))) => IrStatus::Failed(e.clone()),
        None => IrStatus::Unknown,
    }
}

/// A file's response as read (fx3:arca — Arca's cabinet), if it is in.
pub fn file_ir(key: u64) -> Option<Arc<Ir>> {
    let s = store().lock().ok()?;
    match s.files.get(&key) {
        Some((_, Ok(ir))) => Some(ir.clone()),
        _ => None,
    }
}

/// Forget a file that failed, so the next snapshot reads it again (it was put back).
pub fn retry(path: &str) {
    if let Ok(mut s) = store().lock() {
        if matches!(s.files.get(&file_key(path)), Some((_, Err(_)))) {
            s.files.remove(&file_key(path));
        }
    }
}

/// The gain a source plays at after the normalisation: Cantus's own rooms with the air keep
/// their loudness on music (round 51, [`cantus_dsp::aula_gen::trim`]); a file 1.
fn trim_of(source: u64) -> f32 {
    if is_file(source) {
        1.0
    } else {
        cantus_dsp::aula_gen::trim(source as usize)
    }
}

/// The source a key names, at `rate` for Cantus's own: from the store, else made outside
/// the lock and kept.
fn source(key: u64, rate: f32) -> Option<Arc<Ir>> {
    let id = (key, rate.to_bits());
    {
        let mut s = store().lock().unwrap_or_else(|e| e.into_inner());
        if is_file(key) {
            return match s.files.get(&key) {
                Some((_, Ok(ir))) => Some(ir.clone()),
                _ => None,
            };
        }
        if let Some(i) = s.made.iter().position(|(k, _)| *k == id) {
            let e = s.made.remove(i);
            let ir = e.1.clone();
            s.made.push(e);
            return Some(ir);
        }
    }
    let ir = Arc::new(cantus_dsp::aula_gen::factory(key as usize, rate));
    let mut s = store().lock().unwrap_or_else(|e| e.into_inner());
    if let Some((_, made)) = s.made.iter().find(|(k, _)| *k == id) {
        return Some(made.clone());
    }
    s.made.push((id, ir.clone()));
    if s.made.len() > MADE {
        s.made.remove(0);
    }
    Some(ir)
}

/// What the store's worker does (round 51): the interface's thread asks and never waits.
enum Job {
    /// An outline for the editor ([`outline_now`]).
    Outline(u64, [u32; 9]),
    /// A unit's response for the live engine ([`build_later`]), into its handle's inbox.
    Kernel {
        inbox: Inbox,
        effect: cantus_core::EffectId,
        pedal: Option<cantus_core::fx::tabula::PedalId>,
        need: AulaNeed,
        rate: f32,
    },
}

/// A response the worker made for the live engine: the effect, its pedal and the memory.
pub type Ready = (
    cantus_core::EffectId,
    Option<cantus_core::fx::tabula::PedalId>,
    Memory,
);

/// Where the worker leaves a live engine's responses: one per engine handle, so two
/// engines in one process (tests, an audition) never take each other's.
pub type Inbox = Arc<Mutex<Vec<Ready>>>;

/// The worker's mailbox and what it has to hand back.
struct Worker {
    tx: Option<std::sync::mpsc::Sender<Job>>,
    /// Outlines asked and not drawn yet (asked once each).
    asked: Vec<(u64, [u32; 9])>,
    /// Jobs asked and not finished.
    busy: usize,
}

fn worker() -> &'static Mutex<Worker> {
    static W: OnceLock<Mutex<Worker>> = OnceLock::new();
    W.get_or_init(|| {
        let (tx, rx) = std::sync::mpsc::channel::<Job>();
        let started = std::thread::Builder::new()
            .name("aula-store".into())
            .spawn(move || {
                while let Ok(job) = rx.recv() {
                    run(job);
                    let mut w = worker().lock().unwrap_or_else(|e| e.into_inner());
                    w.busy = w.busy.saturating_sub(1);
                }
            })
            .is_ok();
        Mutex::new(Worker {
            tx: started.then_some(tx),
            asked: Vec::new(),
            busy: 0,
        })
    })
}

/// One job, on whichever thread runs it.
fn run(job: Job) {
    match job {
        Job::Outline(source, shape) => {
            let _ = outline(source, shape);
            let mut w = worker().lock().unwrap_or_else(|e| e.into_inner());
            w.asked.retain(|k| *k != (source, shape));
        }
        Job::Kernel {
            inbox,
            effect,
            pedal,
            need,
            rate,
        } => {
            let m = build(need, rate);
            inbox
                .lock()
                .unwrap_or_else(|e| e.into_inner())
                .push((effect, pedal, m));
        }
    }
}

/// Hand `job` to the worker (an outline asked before and not drawn yet is not asked
/// again). Where no worker could start, it runs here.
fn ask(job: Job) {
    let mut w = worker().lock().unwrap_or_else(|e| e.into_inner());
    if let Job::Outline(source, shape) = job {
        if w.asked.contains(&(source, shape)) {
            return;
        }
        w.asked.push((source, shape));
    }
    let sent = match w.tx.clone() {
        Some(tx) => {
            w.busy += 1;
            match tx.send(job) {
                Ok(()) => None,
                Err(e) => {
                    w.busy -= 1;
                    Some(e.0)
                }
            }
        }
        None => Some(job),
    };
    drop(w);
    if let Some(job) = sent {
        run(job);
    }
}

/// Make the response a live unit asked for off the interface's thread (round 51: a hall
/// with the air takes up to a tenth of a second to make): [`take_ready`] hands it back.
pub fn build_later(
    inbox: &Inbox,
    effect: cantus_core::EffectId,
    pedal: Option<cantus_core::fx::tabula::PedalId>,
    need: AulaNeed,
    rate: f32,
) {
    ask(Job::Kernel {
        inbox: inbox.clone(),
        effect,
        pedal,
        need,
        rate,
    });
}

/// The responses the worker made into `inbox` since the last call, for its engine to send.
pub fn take_ready(inbox: &Inbox) -> Vec<Ready> {
    std::mem::take(&mut *inbox.lock().unwrap_or_else(|e| e.into_inner()))
}

/// Whether the worker has anything still to do (an outline or a response coming): the
/// editor draws again until it is done.
pub fn pending() -> bool {
    worker().lock().unwrap_or_else(|e| e.into_inner()).busy > 0
}

/// The silence a convolver of capacity `cap` runs before its first response, kept here.
pub fn silent(cap: Layout) -> Arc<Kernel> {
    let mut s = store().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(k) = s.silent.iter().find(|k| k.cap() == cap) {
        return k.clone();
    }
    let k = Arc::new(Kernel::silent(cap));
    s.silent.push(k.clone());
    k
}

/// The kernel `need` asks for, at `rate`: from the pool, or made (and kept). Allocates.
pub fn kernel(need: &AulaNeed, rate: f32) -> Built {
    let key = PoolKey {
        source: need.source,
        shape: need.shape,
        rate: rate.to_bits(),
        cap: need.cap,
    };
    {
        let mut s = store().lock().unwrap_or_else(|e| e.into_inner());
        prune(&mut s);
        if let Some((_, b)) = s.pool.iter().find(|(k, _)| *k == key) {
            return b.clone();
        }
    }
    // Made outside the lock (round 51: the interface's thread looks into the store every
    // frame while the worker makes a response, which can take a tenth of a second).
    let built = match source(need.source, rate) {
        Some(src) => {
            let (ir, k) = prepare_kernel(
                &src,
                rate,
                &need.shape(),
                Some(need.cap),
                trim_of(need.source),
            );
            let (lows, highs) = bands(&ir, OUTLINE);
            Built {
                outline: overview(&ir, OUTLINE).into(),
                seconds: ir.seconds(),
                kernel: Arc::new(k),
                found: true,
                lows: lows.into(),
                highs: highs.into(),
            }
        }
        None => Built {
            kernel: Arc::new(Kernel::silent(need.cap)),
            outline: vec![0.0; OUTLINE].into(),
            seconds: 0.0,
            found: false,
            lows: vec![0.0; OUTLINE].into(),
            highs: vec![0.0; OUTLINE].into(),
        },
    };
    // A file not read yet builds silence, but that silence is not kept: once the file is
    // in, the next ask makes the real kernel. Two builds of one response at once (two
    // renders) keep the first.
    if built.found {
        let mut s = store().lock().unwrap_or_else(|e| e.into_inner());
        if let Some((_, b)) = s.pool.iter().find(|(k, _)| *k == key) {
            return b.clone();
        }
        s.pool.push((key, built.clone()));
    }
    built
}

/// The response `source` shaped by `shape` as built to play at `rate`, when a unit has had
/// it built (any capacity): its outline and its lows and highs at the full rate, for the
/// editor once the controls settle. Never builds. For the interface's thread.
pub fn built(source: u64, shape: [u32; 9], rate: f32) -> Option<Built> {
    let s = store().lock().unwrap_or_else(|e| e.into_inner());
    s.pool
        .iter()
        .rev()
        .find(|(k, b)| {
            b.found && k.source == source && k.shape == shape && k.rate == rate.to_bits()
        })
        .map(|(_, b)| b.clone())
}

/// The memory a unit asked for: the kernel, and a state when the kernel needs more room.
pub fn build(need: AulaNeed, rate: f32) -> Memory {
    let b = kernel(&need, rate);
    let state = (b.kernel.cap() != need.cap).then(|| Box::new(State::new(b.kernel.cap())));
    Memory {
        need,
        kernel: Some(b.kernel),
        state,
    }
}

/// Free the kernels no unit holds, keeping the newest [`SPARE`].
fn prune(s: &mut Store) {
    let idle: Vec<usize> = (0..s.pool.len())
        .filter(|&i| Arc::strong_count(&s.pool[i].1.kernel) == 1)
        .collect();
    if idle.len() > SPARE {
        let drop: Vec<usize> = idle[..idle.len() - SPARE].to_vec();
        for i in drop.into_iter().rev() {
            s.pool.remove(i);
        }
    }
}

/// Bytes the pool's kernels hold (the memory report).
pub fn pool_bytes() -> usize {
    store()
        .lock()
        .map(|s| s.pool.iter().map(|(_, b)| b.kernel.bytes()).sum())
        .unwrap_or(0)
}

/// Shape bits for a key (tests).
pub fn shape_bits(s: &Shape) -> [u32; 9] {
    [
        s.stretch.to_bits(),
        s.length.to_bits(),
        u32::from(s.reverse),
        s.attack_ms.to_bits(),
        s.decay.to_bits(),
        s.gate_db.to_bits(),
        s.low_hz.to_bits(),
        s.high_hz.to_bits(),
        s.damp.to_bits(),
    ]
}
