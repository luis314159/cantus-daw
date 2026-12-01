//! **A piece baked**, the engine's side (round 43, BACKLOG §4c.3; the model is
//! `cantus_core::inst::tympanum::bake`): the struck voice records itself in a worker thread,
//! and the kit plays what it recorded — the live voice's own strokes, to the bit, at a
//! two-hundredth of the cost (the kick: 35.6 % of a core computed, 0.17 % baked).
//!
//! **Why it is shaped like this.** `configure` runs on the audio thread, so what it does must
//! be lock-free and must never free memory: it looks a bake up in an append-only registry of
//! slots ([`OnceLock`], as the hybrid's residuals are kept) and clones its `Arc`. The registry
//! holds a clone for the session, so the clone the kit drops — a piece going live again — is
//! never the last one, and nothing is freed under the audio thread. [`prepare`] does
//! everything that locks, allocates or thinks: off the audio thread, once a snapshot asks.
//!
//! A bake is **whole or nothing**: while the worker runs, the piece plays its live voice, as a
//! hybrid kit plays generated while its pack downloads. Nothing is ever silent, and nothing
//! plays a sound its settings do not ask for: the key holds the tuning and the ring it was
//! baked at, and a kit asking for others is a different bake.
//!
//! **And they are kept between sessions** (§4c.3 item 1, ADR 0169's amendment): a finished
//! bake is written into the instrument's own folder and the worker **reads it instead of
//! rendering it again** — tens of milliseconds against ten seconds, the same bits, because a
//! bake is deterministic. The same drum is the same file for every song, so re-baking after an
//! undo costs nothing and two songs share the files. What a session holds in memory is still
//! bounded by the slots and the budget below; the folder's own budget and its *Clear* are in
//! `tympanum_bake_disk`.

use cantus_core::inst::tympanum::bake::{baked as baked_pieces, When};
use cantus_core::inst::tympanum::KitRef;
use cantus_core::NativeSpec;
use cantus_dsp::pulsus::bake::{bake_with, BakeSpec, Baked};
use cantus_dsp::pulsus::Pulsus;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

/// Bakes held at once this session. Each is a piece at one tuning and ring; re-baking a piece
/// after an edit takes another. Past these the pieces play live and the face says so.
const SLOTS: usize = 24;
/// And at most this much memory in all (bytes). Measured (`bake_weight`, after the kick's
/// tail was fitted against the recordings): at the default's floor a kick is 23.7 MB, a snare
/// 5, a rack tom 15 and a floor tom 39 — a six-piece kit a little under 100 MB — so this is
/// room for a kit and the edits of a working afternoon, and past it the pieces play live and
/// the face says so.
const BUDGET: usize = 512 * 1024 * 1024;

/// What exactly was baked: the piece, and the settings it was baked at. A kit asking for any
/// of them otherwise is asking for a different bake (never a resampling of this one).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Key {
    pub kit: String,
    /// `PieceDef::index`.
    pub piece: u16,
    /// The measured table the struck piece stands in.
    pub table: u8,
    /// The tuning, ring and gain, by their bits — a bake is the same sound or it is not.
    ratio: u32,
    decay: u32,
    gain: u32,
    layers: u8,
    takes: u8,
    rate: u32,
}

impl Key {
    pub fn of(kit: &str, piece: u16, table: u8, s: &BakeSpec, rate: f32) -> Key {
        Key {
            kit: kit.to_string(),
            piece,
            table,
            ratio: s.ratio.to_bits(),
            decay: s.decay.to_bits(),
            gain: s.gain.to_bits(),
            layers: s.velocities.len().min(255) as u8,
            takes: s.takes.min(255) as u8,
            rate: (rate as u32).max(1),
        }
    }
}

static READY: [OnceLock<(Key, Arc<Baked>)>; SLOTS] = [const { OnceLock::new() }; SLOTS];
static TAKEN: AtomicUsize = AtomicUsize::new(0);
static HELD: AtomicUsize = AtomicUsize::new(0);
/// One bake under way: what it is baking, how many takes are behind it, how many in all, and
/// the flag its *Stop* sets.
type Run = (Key, Arc<AtomicUsize>, usize, Arc<AtomicBool>);

/// What is being baked now.
static RUNNING: Mutex<Vec<Run>> = Mutex::new(Vec::new());
/// Keys a bake was asked to stop on, or that could not be baked (not asked again).
static GIVEN_UP: Mutex<Vec<Key>> = Mutex::new(Vec::new());

/// Where the bakes are kept between sessions (BACKLOG §4c.3 item 1): the **instrument's**
/// folder, not a project's, so the same drum is the same file for every song. `None` — a
/// plug-in with nowhere of its own, or a test — bakes in memory only, as before.
static CACHE: Mutex<Option<PathBuf>> = Mutex::new(None);

/// Keep the bakes here between sessions, and let the oldest go if the folder has outgrown its
/// budget. From the boot path, off the audio thread.
pub fn set_cache_dir(dir: Option<PathBuf>) {
    if let Ok(mut c) = CACHE.lock() {
        *c = dir.clone();
    }
    if let Some(d) = dir {
        let _ = std::fs::create_dir_all(&d);
        super::tympanum_bake_disk::sweep(&d, super::tympanum_bake_disk::BUDGET);
    }
}

/// Where the bakes are kept, if anywhere.
pub fn cache_dir() -> Option<PathBuf> {
    CACHE.lock().ok().and_then(|c| c.clone())
}

/// The bake for this key, if it is ready. **Lock-free**: the audio thread's own call.
pub fn ready(key: &Key) -> Option<Arc<Baked>> {
    READY
        .iter()
        .filter_map(OnceLock::get)
        .find(|(k, _)| k == key)
        .map(|(_, b)| b.clone())
}

/// Any bake this piece has, whatever it was baked at — the newest one taken. Lock-free.
///
/// What [`When::Keep`] plays: the drum was edited, the file no longer holds the sound the kit
/// is asking for, and the owner said to go on playing the one it has rather than pay for the
/// computed voice. The face marks it for what it is.
pub fn ready_stale(kit: &str, piece: u16) -> Option<Arc<Baked>> {
    READY
        .iter()
        .filter_map(OnceLock::get)
        .rfind(|(k, _)| k.kit == kit && k.piece == piece)
        .map(|(_, b)| b.clone())
}

/// How many bakes are held and how much memory they hold (what the face says).
pub fn held() -> (usize, usize) {
    (TAKEN.load(Ordering::Relaxed), HELD.load(Ordering::Relaxed))
}

/// How far a piece's bake has got: `(done, all)` of its takes, or `None` when none is running
/// for it.
pub fn progress(kit: &str, piece: u16) -> Option<(usize, usize)> {
    let r = RUNNING.lock().ok()?;
    r.iter()
        .find(|(k, _, _, _)| k.kit == kit && k.piece == piece)
        .map(|(_, done, all, _)| (done.load(Ordering::Relaxed), *all))
}

/// Stop the bake running for a piece (the face's *Stop*); `false` when none is.
pub fn stop(kit: &str, piece: u16) -> bool {
    let Ok(r) = RUNNING.lock() else {
        return false;
    };
    match r
        .iter()
        .find(|(k, _, _, _)| k.kit == kit && k.piece == piece)
    {
        Some((_, _, _, flag)) => {
            flag.store(true, Ordering::Relaxed);
            true
        }
        None => false,
    }
}

/// Start baking this key, unless it is ready, already running, given up on, or there is no
/// room left. Off the audio thread. `false` when nothing was started.
pub fn start(key: &Key, spec: &BakeSpec, rate: f32) -> bool {
    if ready(key).is_some() {
        return false;
    }
    let Ok(mut r) = RUNNING.lock() else {
        return false;
    };
    if r.iter().any(|(k, _, _, _)| k == key) {
        return false;
    }
    if GIVEN_UP.lock().is_ok_and(|g| g.contains(key)) {
        return false;
    }
    if TAKEN.load(Ordering::Relaxed) >= SLOTS || HELD.load(Ordering::Relaxed) >= BUDGET {
        log::info!(
            "tympanum: no room for another bake ({} of {SLOTS} slots, {} MB held); the piece plays live",
            TAKEN.load(Ordering::Relaxed),
            HELD.load(Ordering::Relaxed) / (1024 * 1024)
        );
        return false;
    }
    let all = spec.velocities.len().max(1) * spec.takes.max(1);
    let done = Arc::new(AtomicUsize::new(0));
    let flag = Arc::new(AtomicBool::new(false));
    r.push((key.clone(), done.clone(), all, flag.clone()));
    drop(r);
    let (k, s) = (key.clone(), spec.clone());
    // A worker a piece: a bake is seconds of rendering, and the kit goes on playing live.
    std::thread::Builder::new()
        .name("cantus-tympanum-bake".into())
        .spawn(move || {
            let made = make(&k, &s, rate, &mut |n, _| {
                done.store(n, Ordering::Relaxed);
                !flag.load(Ordering::Relaxed)
            });
            match made {
                Some(b) => keep(&k, Arc::new(b)),
                // Stopped, or no struck piece stands there: not asked for again.
                None => {
                    if let Ok(mut g) = GIVEN_UP.lock() {
                        g.push(k.clone());
                    }
                }
            }
            if let Ok(mut r) = RUNNING.lock() {
                r.retain(|(x, _, _, _)| *x != k);
            }
        })
        .is_ok()
}

/// **The bake for this key**: read from its cache if it is there, rendered and written out if
/// it is not. Off the audio thread (it allocates and renders seconds of sound), and
/// synchronous — [`start`]'s worker calls it, and so does anything else that needs the sound
/// itself rather than a slot (writing a kit out as a sample pack, §4c.3 item 2).
///
/// `on(done, all)` is called before each layer and a `false` from it gives up (`None`): a bake
/// is whole or it is nothing.
pub fn make(
    key: &Key,
    spec: &BakeSpec,
    rate: f32,
    on: &mut dyn FnMut(usize, usize) -> bool,
) -> Option<Baked> {
    // The same drum was baked before, in this song or another: read it instead of rendering it
    // again (tens of milliseconds against ten seconds). A bake is deterministic, so this is
    // the same sound to the bit — a speed, not a meaning.
    let name = cached_name(key, spec, rate);
    let from_disk = name.as_ref().and_then(|(file, n)| {
        let b = super::tympanum_bake_disk::read(file, n)?;
        log::info!(
            "tympanum: {} piece {} read from its cache ({:.1} MB)",
            key.kit,
            key.piece,
            b.bytes() as f64 / (1024.0 * 1024.0)
        );
        Some(b)
    });
    match from_disk {
        Some(b) => Some(b),
        None => bake_with(key.table, spec, rate, on).inspect(|b| {
            // Written out for the next session and for every other song. A cache that cannot
            // be written is a slower start, never a wrong sound.
            if let Some((file, n)) = name.as_ref() {
                if let Err(e) = super::tympanum_bake_disk::write(file, n, b) {
                    log::info!("tympanum: a bake could not be cached: {e}");
                }
            }
        }),
    }
}

/// Where this bake's file stands and what it must prove it holds, when there is a folder to
/// keep it in.
fn cached_name(
    key: &Key,
    s: &BakeSpec,
    rate: f32,
) -> Option<(PathBuf, super::tympanum_bake_disk::Name)> {
    let dir = cache_dir()?;
    let name = super::tympanum_bake_disk::Name::of(&key.kit, key.piece, key.table, s, rate);
    Some((name.file(&dir), name))
}

/// Put a finished bake in a slot, for the session. Off the audio thread.
fn keep(key: &Key, b: Arc<Baked>) {
    let bytes = b.bytes();
    for slot in READY.iter() {
        if slot.set((key.clone(), b.clone())).is_ok() {
            TAKEN.fetch_add(1, Ordering::Relaxed);
            HELD.fetch_add(bytes, Ordering::Relaxed);
            log::info!(
                "tympanum: {} piece {} baked, {:.1} MB ({} of {SLOTS} slots)",
                key.kit,
                key.piece,
                bytes as f64 / (1024.0 * 1024.0),
                TAKEN.load(Ordering::Relaxed)
            );
            return;
        }
    }
    log::info!("tympanum: a bake finished with no slot left to keep it in");
}

/// Forget everything (a test, or a new session's start).
#[cfg(test)]
pub fn forget_runs() {
    if let Ok(mut g) = GIVEN_UP.lock() {
        g.clear();
    }
}

/// Wait for every bake under way, up to `ms`. The offline paths (a freeze, a render, a
/// listening check) call it, so what is rendered is what was heard: a piece played live where
/// the kit asks for a bake would differ from it — under −96 dB, and in what it answers the
/// other pieces — and a render must never be a different take of the same song.
pub fn settle(ms: u64) {
    let until = std::time::Instant::now() + std::time::Duration::from_millis(ms);
    loop {
        let busy = RUNNING.lock().map(|r| !r.is_empty()).unwrap_or(false);
        if !busy || std::time::Instant::now() >= until {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

/// What a piece is baked at, from its pad as the kit will play it.
pub fn spec_of(pad: &cantus_dsp::pulsus::PadSettings) -> BakeSpec {
    BakeSpec {
        ratio: cantus_dsp::math::exp2(pad.tune / 12.0),
        decay: pad.decay,
        gain: pad.gain,
        ..BakeSpec::default()
    }
}

/// Hand a modelled kit's struck pieces their bakes: the ones the song asks for and that are
/// ready, and the live voice everywhere else. **Allocation-free and lock-free** — the audio
/// thread's own call, from `configure`.
///
/// `pads` are the kit's pads as it will play them, so what is asked for is what is heard.
pub fn configure(
    pulsus: &mut Pulsus,
    spec: &NativeSpec,
    kit: &str,
    pads: &[(u8, cantus_dsp::pulsus::PadSettings)],
    rate: f32,
) {
    if pulsus.measured_gen() < 7 {
        return;
    }
    let want = baked_pieces(spec);
    for (_, p) in pads.iter() {
        if p.model != 5 {
            continue;
        }
        let table = p.measured & !cantus_dsp::pulsus::MEASURED_FOOT;
        let piece = p.bus as u16;
        let b = if want.contains(&piece) {
            let exact = ready(&Key::of(kit, piece, table, &spec_of(p), rate));
            match (exact, When::of(spec)) {
                // Edited, and the owner said to go on playing the bake it has.
                (None, When::Keep) => ready_stale(kit, piece),
                (b, _) => b,
            }
        } else {
            None
        };
        // Nothing to say unless it changes: `set_baked` stops the piece's takes and resets
        // its drum, so calling it with what it already has would cut a ringing drum off.
        if b.is_some() != pulsus.is_baked(table, p.bus) {
            pulsus.set_baked(table, p.bus, b);
        }
    }
}

/// Start the bakes a snapshot's songs ask for, off the audio thread (from
/// [`super::units_for`], beside the hybrid's packs). The kits play live until they are ready.
pub fn prepare(snapshot: &cantus_core::Snapshot, rate: f32) {
    for t in &snapshot.tracks {
        let Some(n) = t.instrument.native() else {
            continue;
        };
        if n.kind != cantus_core::InstrumentKind::AcousticDrums {
            continue;
        }
        let want = baked_pieces(n);
        if want.is_empty() {
            continue;
        }
        // *Ask* means exactly that: nothing is baked until the face's button is pressed, so
        // a machine with little to spare never pays for seconds it did not ask for. *Keep it*
        // goes on playing what it has and makes nothing new either.
        if When::of(n) != When::Live {
            continue;
        }
        let KitRef::Modelled(kit) = KitRef::of(n) else {
            continue;
        };
        // The kit's own pads, as `configure` will play them: the same settings, so the bake
        // a piece asks for is the bake it gets.
        let Some(m) = super::tympanum::cache::modelled(&kit) else {
            continue;
        };
        let (pads, count) = super::tympanum::pads_of(n, &m);
        for (_, p) in pads[..count].iter() {
            if p.model != 5 {
                continue;
            }
            let piece = p.bus as u16;
            if !want.contains(&piece) {
                continue;
            }
            let table = p.measured & !cantus_dsp::pulsus::MEASURED_FOOT;
            let s = spec_of(p);
            start(&Key::of(&kit, piece, table, &s, rate), &s, rate);
        }
    }
}
