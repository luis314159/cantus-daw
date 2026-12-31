//! Chorda — the modelled grand piano: the engine's unit, and the keyboards its strings are
//! designed for (ADR 0059).
//!
//! **Designs off every thread that must not wait.** A keyboard — every key's string loop
//! fitted to its partials — depends on the tuning (`a4`, `stretch`, `stiffness`) and the
//! sample rate, and takes a second or two on the machine's cores. One designer thread makes
//! them, one at a time: the reference keyboard at start-up and after a device change
//! ([`warm`]), and each track's tuning once it has *settled* ([`prepare`], on every snapshot:
//! a knob being dragged asks for a tuning a frame, and only the one let go is designed).
//! They live in a registry that never evicts (Unda's rule: what the audio thread holds is
//! never freed there); the unit looks its tuning up with a lock-free scan and takes it the
//! moment it is there. Nothing waits on the interface thread: a unit made before its
//! keyboard exists is **silent**, and the editor says *designing the strings* with the
//! design's progress, until it arrives; while another tuning is designed the instrument
//! plays the one it had. An **offline** render waits for its own (designing it on the spot
//! if it must), so an export always plays the tuning asked for. The three tuning keys are
//! set, never automated or modulated (`InstrumentKind::automatable`).
//!
//! **Controllers, natively**: sustain is the damper pedal, continuously (half-pedalling);
//! CC 67 is the soft pedal (una corda). A piano has no pitch bend.
//!
//! ## Telemetry
//!
//! | Index | What |
//! |---|---|
//! | 0, 1, 2 | voices sounding, polyphony (88), voices stolen (0: one voice per key) |
//! | [`tel::KEY`], [`tel::VELOCITY`] | the last struck key and its velocity |
//! | [`tel::PEDAL`], [`tel::SOFT`] | the sustain and soft pedals, 0…1 |
//! | [`tel::PEAK_L`], [`tel::PEAK_R`] | output peaks |
//! | [`tel::DESIGNED`] | 1 when the tuning asked for is the one playing |
//! | [`tel::ALIVE`] | always 1 |

use super::{Controller, InstrumentUnit, NoteOn, Telemetry, TELEMETRY_LEN};
use cantus_core::inst::chorda::{DESIGN_KEYS, PARAMS, SET_KEYS};
use cantus_core::inst::modulation::{MACRO_KEYS, SLOTS};
use cantus_core::NativeSpec;
use cantus_dsp::chorda::design::{Keyboard, Tuning};
use cantus_dsp::chorda::voicing::Voicing;
use cantus_dsp::chorda::{Chorda, ChordaSettings};
use cantus_dsp::modmatrix::{ModCurve, ModMatrix, ModRoute};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

pub mod tel {
    pub const KEY: usize = 8;
    pub const VELOCITY: usize = 9;
    pub const PEDAL: usize = 10;
    pub const SOFT: usize = 11;
    pub const PEAK_L: usize = 12;
    pub const PEAK_R: usize = 13;
    pub const DESIGNED: usize = 14;
    pub const ALIVE: usize = 15;
}

pub const N: usize = PARAMS.len();

/// The index of `key` in [`PARAMS`], worked out when compiling.
const fn index_of(key: &str) -> usize {
    let mut i = 0;
    while i < PARAMS.len() {
        let (a, b) = (PARAMS[i].key.as_bytes(), key.as_bytes());
        if a.len() == b.len() {
            let mut j = 0;
            while j < a.len() && a[j] == b[j] {
                j += 1;
            }
            if j == a.len() {
                return i;
            }
        }
        i += 1;
    }
    panic!("a key Chorda does not have");
}

/// The sustain pedal as a parameter (`pedal`).
const PEDAL: usize = index_of("pedal");

/// The sources Chorda produces, in its own index order.
pub const SOURCE_TAGS: [&str; 14] = [
    "macro1", "macro2", "macro3", "macro4", "macro5", "macro6", "macro7", "macro8", "vel", "key",
    "mw", "at", "expr", "sus",
];
const SRC_VEL: usize = 8;
const SRC_KEY: usize = 9;
const SRC_MW: usize = 10;
const SRC_AT: usize = 11;
const SRC_EXPR: usize = 12;
const SRC_SUS: usize = 13;

/// The soft pedal's controller.
pub const SOFT_CC: u8 = 67;

// ---- the keyboards' registry and their designer ------------------------------------------

/// A keyboard's identity: the sample rate, the three tuning numbers and model 2's own
/// keyboard numbers (rounded as [`settled`] rounds them), as bits.
pub type DesignKey = [u32; 10];

/// Keyboards a session keeps. Never evicted (as Unda's tables): a keyboard the audio thread
/// holds is never freed there. Designs are made only of tunings that have settled, so a
/// session rarely holds more than a handful.
const REGISTRY: usize = 128;
/// How long a track's tuning must stay before it is designed (a knob being dragged asks for
/// one tuning a frame; only the one it is let go at is designed).
pub const SETTLE: std::time::Duration = std::time::Duration::from_millis(250);

struct Entry {
    key: DesignKey,
    keyboard: Arc<Keyboard>,
}

static ENTRIES: [OnceLock<Entry>; REGISTRY] = [const { OnceLock::new() }; REGISTRY];
static NEXT: Mutex<usize> = Mutex::new(0);

/// A tuning asked for: by a track at a sample rate (the newest replaces the track's last),
/// or at once.
struct Want {
    owner: Option<(u64, u32)>,
    key: DesignKey,
    tuning: Tuning,
    fs: f32,
    since: std::time::Instant,
    now: bool,
}

#[derive(Default)]
struct Designer {
    wants: Vec<Want>,
    /// The design under way and its keys done (0…88).
    busy: Option<(DesignKey, Arc<std::sync::atomic::AtomicUsize>)>,
    /// Designs the registry had no room for: never designed again this session.
    refused: Vec<DesignKey>,
    running: bool,
    /// Designs ended, kept or not ([`designer_work`]).
    ended: usize,
}

impl Designer {
    /// `owner` asks for `tuning` at `now`: a track's newest want takes the place of its last
    /// and waits [`SETTLE`] anew (the same one asked again waits no longer); with no owner it
    /// is wanted at once.
    fn want(
        &mut self,
        owner: Option<(u64, u32)>,
        key: DesignKey,
        tuning: Tuning,
        fs: f32,
        now: std::time::Instant,
    ) {
        let want = Want {
            owner,
            key,
            tuning,
            fs,
            since: now,
            now: owner.is_none(),
        };
        let held = match owner {
            Some(_) => self.wants.iter_mut().find(|w| w.owner == owner),
            None => self
                .wants
                .iter_mut()
                .find(|w| w.owner.is_none() && w.key == key),
        };
        match held {
            Some(w) if w.key != key => *w = want,
            Some(_) => {}
            None => self.wants.push(want),
        }
    }

    /// The want to design next at `now`: one wanted at once, else a track's that has settled.
    fn next(&self, now: std::time::Instant) -> Option<usize> {
        self.wants.iter().position(|w| w.now).or_else(|| {
            self.wants
                .iter()
                .position(|w| now.saturating_duration_since(w.since) >= SETTLE)
        })
    }
}

static DESIGNER: Mutex<Designer> = Mutex::new(Designer {
    wants: Vec::new(),
    busy: None,
    refused: Vec::new(),
    running: false,
    ended: 0,
});
static WAKE: std::sync::Condvar = std::sync::Condvar::new();

// What the audio thread may know of the refusals without the designer's lock (review of
// fix3): a fresh unit waits silent only for a tuning that can still arrive.
/// The registry has no room (or too many designs failed to keep count): no tuning not
/// designed yet will arrive this session.
static NONE_ARRIVES: AtomicBool = AtomicBool::new(false);
/// The designer's thread could not start: nothing arrives until it does.
static NO_DESIGNER: AtomicBool = AtomicBool::new(false);
/// Designs that failed, written under the designer's lock, read lock-free.
const FAILED_KEPT: usize = 64;
static FAILED: [OnceLock<DesignKey>; FAILED_KEPT] = [const { OnceLock::new() }; FAILED_KEPT];
static FAILED_N: AtomicUsize = AtomicUsize::new(0);

/// Refuse `key` for the session (`d` is the designer, locked): never designed again, and
/// said where the audio thread can read it.
fn refuse(d: &mut Designer, key: DesignKey, full: bool) {
    if !d.refused.contains(&key) {
        d.refused.push(key);
    }
    if full {
        NONE_ARRIVES.store(true, Ordering::Release);
        return;
    }
    let n = FAILED_N.load(Ordering::Acquire);
    if FAILED.iter().take(n).any(|k| k.get() == Some(&key)) {
        return;
    }
    if n < FAILED_KEPT {
        let _ = FAILED[n].set(key);
        FAILED_N.store(n + 1, Ordering::Release);
    } else {
        NONE_ARRIVES.store(true, Ordering::Release);
    }
}

/// Whether the keyboard for `key` is designed or can still be: neither refused nor waiting
/// on a designer that could not start. Lock-free and allocation-free: the audio thread
/// asks it (a fresh unit drops the reference keyboard only for a tuning on its way).
pub fn can_arrive(key: DesignKey) -> bool {
    if lookup(key).is_some() {
        return true;
    }
    !NO_DESIGNER.load(Ordering::Acquire) && can_arrive_but_for_the_designer(key)
}

/// The tuning parameter values ask for: model 2's own keyboard ([`Voicing::tuning`],
/// round 40's finding 9) at the knobs' tuning when the model is 2.
pub fn tuning_of(values: &[f32; N]) -> Tuning {
    let get = |k: &str| {
        PARAMS
            .iter()
            .position(|i| i.key == k)
            .map_or(0.0, |i| values[i])
    };
    let knobs = Tuning {
        a4: get("a4") as f64,
        stretch: get("stretch") as f64,
        stiffness: get("stiffness") as f64,
        ..Default::default()
    };
    settled(if get("model") >= 1.5 {
        Voicing::default().tuning(knobs)
    } else {
        knobs
    })
}

/// r42:tuning — `t` with the project's tuning (ADR 0155) in its technician's table: each
/// key's offset, in cents, on top of what the knobs and the voicing gave it. The design key
/// hashes that table, so a tuning is a design of its own and the same tuning reuses one; at
/// the default (every offset zero) `t` comes back unchanged, to the bit.
pub fn with_offsets(mut t: Tuning, offsets: &[f32; 128]) -> Tuning {
    if cantus_dsp::tuning::is_equal(offsets) {
        return t;
    }
    for (i, c) in t.tune.iter_mut().enumerate() {
        let key = (21 + i).min(127) as u8;
        *c += 100.0 * cantus_dsp::tuning::at(offsets, key);
    }
    t
}

/// r42:tuning — the design parameter values ask for in a track tuned by `offsets` (ADR 0155,
/// `cantus_core::inst::chorda::follows_tuning`): at 12-TET A440 exactly [`tuning_of`] (the
/// bits of every older song: Chorda's own `a4`); otherwise the tuning's diapason, which the
/// offsets carry, in place of Chorda's `a4` (designed at 440), with its stretch, stiffness
/// and voicing kept.
pub fn tuning_for(values: &[f32; N], offsets: &[f32; 128]) -> Tuning {
    let table = cantus_core::tuning::TuningTable(*offsets);
    if !cantus_core::inst::chorda::follows_tuning(&table) {
        return tuning_of(values);
    }
    let mut v = *values;
    if let Some(i) = PARAMS.iter().position(|p| p.key == "a4") {
        v[i] = 440.0;
    }
    with_offsets(tuning_of(&v), offsets)
}

/// The keyboard a new Chorda plays: the parameters' defaults' tuning (model 2's own). It is
/// the one [`warm`] asks for first.
pub fn reference() -> Tuning {
    let mut v = [0.0; N];
    for (i, info) in PARAMS.iter().enumerate() {
        v[i] = info.default;
    }
    tuning_of(&v)
}

/// A tuning as it is designed: A4 to a hundredth of a hertz, the stretch, the stiffness and
/// model 2's keyboard numbers to a thousandth (below anything heard; two knob positions
/// that close share a design).
pub fn settled(t: Tuning) -> Tuning {
    let round = |v: f64, step: f64| (v / step).round() * step;
    Tuning {
        a4: round(t.a4, 0.01),
        stretch: round(t.stretch, 0.001),
        stiffness: round(t.stiffness, 0.001),
        bass_b: round(t.bass_b, 0.001),
        treble_b: round(t.treble_b, 0.001),
        treble_octave: round(t.treble_octave, 0.001),
        treble_octave_hi: round(t.treble_octave_hi, 0.001),
        frac_room: round(t.frac_room, 0.001),
        tune: t.tune.map(|c| round(c as f64, 0.001) as f32),
    }
}

pub fn key_of(tuning: Tuning, fs: f32) -> DesignKey {
    let t = settled(tuning);
    [
        fs.to_bits(),
        (t.a4 as f32).to_bits(),
        (t.stretch as f32).to_bits(),
        (t.stiffness as f32).to_bits(),
        (t.bass_b as f32).to_bits(),
        (t.treble_b as f32).to_bits(),
        (t.treble_octave as f32).to_bits(),
        (t.treble_octave_hi as f32).to_bits(),
        (t.frac_room as f32).to_bits(),
        // The technician's table, hashed (FNV-1a over its bits).
        t.tune.iter().fold(0x811c_9dc5u32, |h, c| {
            c.to_bits()
                .to_le_bytes()
                .iter()
                .fold(h, |h, b| (h ^ *b as u32).wrapping_mul(0x0100_0193))
        }),
    ]
}

/// The keyboard for `key`, if designed: a lock-free scan (the audio thread may call it).
pub fn lookup(key: DesignKey) -> Option<Arc<Keyboard>> {
    ENTRIES
        .iter()
        .filter_map(OnceLock::get)
        .find(|e| e.key == key)
        .map(|e| e.keyboard.clone())
}

/// Keep a design: whether the registry had room.
fn insert(key: DesignKey, keyboard: Arc<Keyboard>) -> bool {
    let Ok(mut next) = NEXT.lock() else {
        return false;
    };
    if lookup(key).is_some() {
        return true;
    }
    if *next >= REGISTRY {
        return false;
    }
    let _ = ENTRIES[*next].set(Entry { key, keyboard });
    *next += 1;
    true
}

fn threads() -> usize {
    std::thread::available_parallelism()
        .map_or(2, |n| n.get().saturating_sub(1))
        .clamp(1, 8)
}

/// Ask for `tuning` at `fs`: for `owner` (a track: designed once it has settled, replacing
/// what the track asked for before) or, with no owner, at once. Never waits.
fn ask(owner: Option<(u64, u32)>, tuning: Tuning, fs: f32) {
    let tuning = settled(tuning);
    let key = key_of(tuning, fs);
    if lookup(key).is_some() {
        if let (Some(o), Ok(mut d)) = (owner, DESIGNER.lock()) {
            d.wants.retain(|w| w.owner != Some(o));
        }
        return;
    }
    let Ok(mut d) = DESIGNER.lock() else {
        return;
    };
    if d.refused.contains(&key) {
        return;
    }
    d.want(owner, key, tuning, fs, std::time::Instant::now());
    if !d.running {
        let spawned = if faults::spawn_fails() {
            Err(std::io::Error::other("no thread (a test)"))
        } else {
            std::thread::Builder::new()
                .name("cantus-chorda-design".into())
                .spawn(design_loop)
        };
        d.running = spawned.is_ok();
        NO_DESIGNER.store(!d.running, Ordering::Release);
        if !d.running {
            faults::spawn_failed();
        }
    }
    WAKE.notify_all();
}

/// Faults the tests put in the designer's way (never set outside them).
mod faults {
    use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};

    static SPAWN_FAILS: AtomicBool = AtomicBool::new(false);
    /// A design of this A4 (its bits as f32) panics on the designer's thread.
    static PANICS_AT: AtomicU32 = AtomicU32::new(0);

    /// Spawns that failed (the tests prove they took that path).
    static SPAWN_FAILED: AtomicU32 = AtomicU32::new(0);

    pub fn spawn_fails() -> bool {
        SPAWN_FAILS.load(Ordering::Relaxed)
    }

    pub fn spawn_failed() {
        SPAWN_FAILED.fetch_add(1, Ordering::Relaxed);
    }

    #[cfg(test)]
    pub fn spawns_failed() -> u32 {
        SPAWN_FAILED.load(Ordering::Relaxed)
    }

    pub fn panics(a4: f64) -> bool {
        let p = PANICS_AT.load(Ordering::Relaxed);
        p != 0 && p == (a4 as f32).to_bits()
    }

    #[cfg(test)]
    pub fn set_spawn_fails(on: bool) {
        SPAWN_FAILS.store(on, Ordering::Relaxed);
    }

    #[cfg(test)]
    pub fn set_panics_at(a4: Option<f64>) {
        PANICS_AT.store(a4.map_or(0, |a| (a as f32).to_bits()), Ordering::Relaxed);
    }

    /// Every fault off again, when a test ends — passed or not.
    #[cfg(test)]
    pub struct Reset;

    #[cfg(test)]
    impl Drop for Reset {
        fn drop(&mut self) {
            set_spawn_fails(false);
            set_panics_at(None);
            super::NO_DESIGNER.store(false, Ordering::Release);
        }
    }
}

/// The designer's thread: one design at a time, the wanted ones first, a track's only once
/// it has settled; it ends when nothing is left to design.
fn design_loop() {
    loop {
        let job = {
            let Ok(mut d) = DESIGNER.lock() else {
                return;
            };
            loop {
                d.wants.retain(|w| lookup(w.key).is_none());
                if d.wants.is_empty() {
                    d.running = false;
                    return;
                }
                if let Some(i) = d.next(std::time::Instant::now()) {
                    let w = &d.wants[i];
                    let done = Arc::new(std::sync::atomic::AtomicUsize::new(0));
                    let job = (w.key, w.tuning, w.fs, done.clone());
                    d.busy = Some((w.key, done));
                    break job;
                }
                let Ok((g, _)) = WAKE.wait_timeout(d, std::time::Duration::from_millis(50)) else {
                    return;
                };
                d = g;
            }
        };
        let (key, tuning, fs, done) = job;
        // A design that fails (panics) must not leave the designer marked busy and
        // running for good — an export waiting on it would never end (sound review 2): it
        // is refused, and whoever waits designs it on their own thread.
        let made = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            if faults::panics(tuning.a4) {
                panic!("a design that fails (a test)");
            }
            // Model 2's body responses at this rate first (ADR 0098), so a unit made while
            // the strings are designed does not synthesise them itself.
            cantus_dsp::chorda::body::warm(fs as f64);
            Keyboard::compute_counted(tuning, fs as f64, threads(), &done)
        }));
        let kept = made.map(|k| insert(key, Arc::new(k)));
        let mut d = DESIGNER.lock().unwrap_or_else(|p| p.into_inner());
        d.busy = None;
        d.ended += 1;
        match kept {
            Ok(true) => {}
            Ok(false) => {
                log::warn!("Chorda: no room for another tuning this session; keeping the last");
                refuse(&mut d, key, true);
                d.wants.retain(|w| w.key != key);
            }
            Err(_) => {
                log::error!("Chorda: a string design failed; it is made where it is needed");
                refuse(&mut d, key, false);
                d.wants.retain(|w| w.key != key);
            }
        }
        drop(d);
        WAKE.notify_all();
    }
}

/// How long [`ensure`] waits for the designer before it designs on its own thread.
const ENSURE_PATIENCE: std::time::Duration = std::time::Duration::from_secs(120);

/// The keyboard for `tuning` at `fs`, waiting for the designer — or designing it here when
/// the registry has no room, the design failed there, the designer's thread could not
/// start, or it has not delivered in two minutes (sound review 2: an export must always
/// end). Never on the audio thread: an offline render, a test.
pub fn ensure(tuning: Tuning, fs: f32) -> Arc<Keyboard> {
    let tuning = settled(tuning);
    let key = key_of(tuning, fs);
    let here = || {
        // The body's responses with it, as the designer makes them (r39:fixes).
        cantus_dsp::chorda::body::warm(fs as f64);
        let k = Arc::new(Keyboard::compute(tuning, fs as f64, threads()));
        insert(key, k.clone());
        k
    };
    let since = std::time::Instant::now();
    loop {
        if let Some(k) = lookup(key) {
            return k;
        }
        let refused = DESIGNER.lock().map_or(true, |d| d.refused.contains(&key));
        if refused {
            return here();
        }
        ask(None, tuning, fs);
        let running = DESIGNER.lock().is_ok_and(|d| d.running);
        if !running || since.elapsed() > ENSURE_PATIENCE {
            if let Some(k) = lookup(key) {
                return k;
            }
            return here();
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

/// Whether the design of `tuning` at `fs` was refused this session (the registry full, or
/// its design failed): a live unit keeps the keyboard it had (an export designs its own).
pub fn refused(tuning: Tuning, fs: f32) -> bool {
    design(tuning, fs) == Design::Refused
}

/// Where the design of a tuning stands — what the editor's caption says.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Design {
    /// Designed: a unit set to it plays it.
    Ready,
    /// On its way: how far, 0…1 (0 while it waits its turn or for the knob to settle).
    Coming(f32),
    /// Refused this session (the registry full, or its design failed): a unit keeps the
    /// keyboard it has.
    Refused,
    /// No designer can make it — its thread could not start (review of fix4: the editor
    /// read "designing: 0 %" for the session): a unit keeps the keyboard it has.
    NoDesigner,
}

/// Where the design of `tuning` at `fs` stands.
pub fn design(tuning: Tuning, fs: f32) -> Design {
    let key = key_of(tuning, fs);
    if lookup(key).is_some() {
        return Design::Ready;
    }
    let Ok(d) = DESIGNER.lock() else {
        return Design::NoDesigner;
    };
    if d.refused.contains(&key) || !can_arrive_but_for_the_designer(key) {
        return Design::Refused;
    }
    if !d.running && NO_DESIGNER.load(Ordering::Acquire) {
        return Design::NoDesigner;
    }
    match &d.busy {
        Some((k, done)) if *k == key => Design::Coming(done.load(Ordering::Relaxed) as f32 / 88.0),
        _ => Design::Coming(0.0),
    }
}

/// [`can_arrive`] as if a designer were running: neither the registry full nor its design
/// failed.
fn can_arrive_but_for_the_designer(key: DesignKey) -> bool {
    if NONE_ARRIVES.load(Ordering::Acquire) {
        return false;
    }
    let n = FAILED_N.load(Ordering::Acquire);
    !FAILED.iter().take(n).any(|k| k.get() == Some(&key))
}

/// For tests (the application's): as if the registry had had no room for `tuning` at
/// `fs`.
#[doc(hidden)]
pub fn refuse_for_tests(tuning: Tuning, fs: f32) {
    if let Ok(mut d) = DESIGNER.lock() {
        refuse(&mut d, key_of(tuning, fs), false);
    }
}

/// How far the design `tuning` at `fs` has come: `None` when it is designed (or never will
/// be), otherwise 0…1 (0 while it waits its turn or for the knob to settle).
pub fn progress(tuning: Tuning, fs: f32) -> Option<f32> {
    match design(tuning, fs) {
        Design::Coming(done) => Some(done),
        _ => None,
    }
}

/// Ask for the keyboards a snapshot's Chorda tracks need (from [`super::units_for`], on
/// every snapshot): each track's tuning, designed once it has settled.
pub fn prepare(snapshot: &cantus_core::Snapshot, fs: f32) {
    for t in &snapshot.tracks {
        if let Some(n) = t.instrument.native() {
            if n.kind == cantus_core::InstrumentKind::Chorda {
                // r42:tuning — the track's tuning is part of the design.
                let tuning = tuning_for(&values_of(n), &t.tuning.table.0);
                ask(Some((t.id.0, fs.to_bits())), tuning, fs);
            }
        }
    }
}

/// Start designing the reference keyboard for `fs` (at start-up, after a device change):
/// a new Chorda's ([`reference`]) and model 1's when they differ.
pub fn warm(fs: f32) {
    ask(None, reference(), fs);
    if key_of(reference(), fs) != key_of(Tuning::default(), fs) {
        ask(None, Tuning::default(), fs);
    }
}

/// Whether the reference keyboard for `fs` is designed or asked for.
pub fn is_warm(fs: f32) -> bool {
    is_asked(reference(), fs)
}

/// Whether `tuning` at `fs` is designed, being designed or waiting its turn: once asked for
/// it stays so until it is designed, refused, or its track asks for another. (The registry
/// is looked at last, under the designer's lock: a design is kept there before it leaves the
/// wants, so one that ends meanwhile is never taken for one nobody asked for.)
pub fn is_asked(tuning: Tuning, fs: f32) -> bool {
    let key = key_of(tuning, fs);
    DESIGNER.lock().is_ok_and(|d| {
        d.wants.iter().any(|w| w.key == key)
            || d.busy.as_ref().is_some_and(|b| b.0 == key)
            || lookup(key).is_some()
    })
}

/// Keys the designer has designed since the start, 88 a design ended, those of the one under
/// way among them (tests: whether it still works, however slowly).
#[doc(hidden)]
pub fn designer_work() -> usize {
    DESIGNER.lock().map_or(0, |d| {
        d.ended * 88
            + d.busy
                .as_ref()
                .map_or(0, |(_, done)| done.load(Ordering::Relaxed))
    })
}

// ---- parameters → settings --------------------------------------------------------------

pub fn values_of(spec: &NativeSpec) -> [f32; N] {
    let mut v = [0.0; N];
    for (i, info) in PARAMS.iter().enumerate() {
        v[i] = spec.get(info.key);
    }
    v
}

/// The DSP's settings and the felt's hardness (−1…1) for parameter values.
pub fn settings_from(values: &[f32; N]) -> (ChordaSettings, f64) {
    let mut s = ChordaSettings::default();
    let mut hardness = 0.0;
    // The hammer's slowest strike against its fastest: 15.7 (24 dB) at 1.
    let span = cantus_dsp::math::ln(5.5f64 / 0.35);
    for (info, raw) in PARAMS.iter().zip(values) {
        let v = *raw as f64;
        match info.key {
            "hardness" => hardness = v,
            "hysteresis" => s.voice.felt.eps = v,
            "dynamics" => {
                s.voice.v_max = 5.5;
                s.voice.v_min = 5.5 * cantus_dsp::math::exp(-span * v);
            }
            "vel.curve" => s.voice.vel_curve = v,
            "decay" => s.voice.decay = v,
            "unison" => s.voice.detune_ct = v,
            "coupling" => s.voice.coupling = v,
            "sympathy" => s.sympathetic = v,
            "phantom" => s.voice.phantom = v,
            "damper" => s.voice.damper = v,
            "una" => s.voice.una_depth = v,
            "body" => s.body = v,
            "tilt" => s.tilt_db = v,
            "width" => s.width = v,
            "gain" => s.gain_db = v,
            "model" => s.model = if v >= 1.5 { 2 } else { 1 },
            "room" => s.room = v,
            "noise" => s.noise = v,
            "persp" => s.persp = v,
            "lid" => s.lid = v,
            "roomsize" => s.size = v,
            // r42 (`chorda-c17`): Chorda's own colour (0) toward a recorded grand's (1).
            "colour" => s.colour = v,
            // r42 (`chorda-presets`, ADR 0098's eighth amendment): the voicing by hand. A
            // value-control at its default plays the voicing's own number (`None`).
            k if k.starts_with("voicing.") => voicing_from(&mut s.user, k, v, *raw == info.default),
            _ => {}
        }
    }
    (s, hardness)
}

/// r42 (`chorda-presets`): one voicing control `key` at `v` into `u` (`default`: the control
/// sits at its default, where a value-control plays the shipped voicing's own number).
fn voicing_from(u: &mut cantus_dsp::chorda::user::UserVoicing, key: &str, v: f64, default: bool) {
    let value = |v: f64| (!default).then_some(v);
    match key {
        "voicing.felt_bass" => u.felt_bass = v,
        "voicing.felt_treble" => u.felt_treble = v,
        "voicing.mass" => u.mass = v,
        "voicing.decay_bass" => u.decay_bass = v,
        "voicing.decay_mid" => u.decay_mid = v,
        "voicing.decay_treble" => u.decay_treble = v,
        "voicing.hf" => u.hf = v,
        "voicing.hf_spread" => u.hf_spread = v,
        "voicing.uneven" => u.uneven = v,
        "voicing.polar" => u.polar = v,
        "voicing.formant_hz" => u.formant_hz = value(v),
        "voicing.formant_db" => u.formant_db = value(v),
        "voicing.formant_q" => u.formant_q = value(v),
        "voicing.knock" => u.knock = v,
        "voicing.knock_tone" => u.knock_tone = v,
        "voicing.key_return" => u.key_return = v,
        "voicing.damper" => u.damper = v,
        "voicing.damper_bass" => u.damper_bass = v,
        // Shown as the floor's level (−70 dB), held as how far under the strike it lies.
        "voicing.damped" => u.damped_db = value(-v),
        "voicing.itd" => u.itd = v,
        "voicing.top_hz" => u.top_hz = value(v),
        "voicing.amount" => u.amount = v,
        _ => {}
    }
}

fn source_index(tag: &str) -> Option<u16> {
    SOURCE_TAGS.iter().position(|t| *t == tag).map(|i| i as u16)
}

pub fn routes(spec: &NativeSpec, matrix: &mut ModMatrix) {
    matrix.clear();
    for k in SLOTS.iter() {
        let (Some(src), Some(dst)) = (spec.text(k.src), spec.text(k.dst)) else {
            continue;
        };
        if spec.get(k.on) < 0.5 || DESIGN_KEYS.contains(&dst) || SET_KEYS.contains(&dst) {
            continue;
        }
        let (Some(src), Some(dst)) = (source_index(src), PARAMS.iter().position(|i| i.key == dst))
        else {
            continue;
        };
        let via = match spec.text(k.via) {
            Some(v) => match source_index(v) {
                Some(i) => Some(i),
                None => continue,
            },
            None => None,
        };
        matrix.push(ModRoute {
            src,
            dst: dst as u16,
            depth: spec.get(k.amt),
            via,
            curve: ModCurve::from_index(spec.get(k.curve)),
        });
    }
}

pub fn modulated(base: &[f32; N], matrix: &ModMatrix, sources: &[f32]) -> [f32; N] {
    let mut eff = *base;
    if matrix.is_empty() {
        return eff;
    }
    let mut off = [0.0f32; N];
    matrix.apply(sources, &mut off);
    for (i, info) in PARAMS.iter().enumerate() {
        if off[i] != 0.0 {
            eff[i] = (base[i] + off[i] * (info.max - info.min)).clamp(info.min, info.max);
        }
    }
    eff
}

#[derive(Clone, Debug)] // r34:listen: Clone for fork
pub struct Unit {
    dsp: Chorda,
    base: [f32; N],
    matrix: ModMatrix,
    sources: [f32; SOURCE_TAGS.len()],
    /// Whether any route reads velocity or key.
    per_note: bool,
    /// The keyboard asked for (and its tuning) and the one playing (none yet: silent).
    want: DesignKey,
    want_tuning: Tuning,
    have: Option<DesignKey>,
    fs: f32,
    offline: bool,
    /// A note was struck: from then on a tuning on its way waits behind the one playing.
    /// Before, a unit holding only the reference keyboard is silent until its own tuning
    /// arrives (sound review 2: it played A4 440 meanwhile).
    struck: bool,
    /// The sustain pedal from controller 64, and the one the strings hear now: the higher
    /// of it and the `pedal` parameter (an automation lane, a modulator).
    cc_pedal: f32,
    param_pedal: f32,
    pedal: f32,
    /// r42:tuning — the track's tuning (ADR 0155), designed into the keyboard.
    offsets: [f32; 128],
}

impl Unit {
    /// Allocates the instrument and takes the reference keyboard if it is designed — never
    /// waiting for it (it is asked for, and taken when it arrives).
    pub fn new(sample_rate: f32) -> Self {
        let fs = if sample_rate > 0.0 {
            sample_rate
        } else {
            48_000.0
        };
        let mut base = [0.0; N];
        for (i, info) in PARAMS.iter().enumerate() {
            base[i] = info.default;
        }
        // r39:fixes — its body's responses are never synthesised here (16 ms at a rate not
        // yet made, on the interface's thread when Chorda is chosen): taken if the designer
        // has made them, else waited for as the keyboard is (`follow_design`).
        let mut dsp = Chorda::new_waiting(fs);
        let key = key_of(reference(), fs);
        let have = match lookup(key) {
            Some(k) => {
                dsp.set_keyboard(k);
                Some(key)
            }
            None => {
                warm(fs);
                None
            }
        };
        let mut u = Unit {
            dsp,
            base,
            matrix: ModMatrix::default(),
            sources: [0.0; SOURCE_TAGS.len()],
            per_note: false,
            want: key,
            want_tuning: reference(),
            have,
            fs,
            offline: false,
            struck: false,
            cc_pedal: 0.0,
            param_pedal: 0.0,
            pedal: 0.0,
            offsets: [0.0; 128], // r42:tuning
        };
        u.update();
        u
    }

    fn update(&mut self) {
        let mut src = self.sources;
        src[SRC_VEL] = 0.0;
        src[SRC_KEY] = 0.0;
        let eff = modulated(&self.base, &self.matrix, &src);
        let (s, h) = settings_from(&eff);
        self.dsp.set(&s, h);
        self.param_pedal = eff[PEDAL];
        self.apply_pedal();
    }

    /// The pedal the strings hear: the higher of controller 64 and the parameter, told to
    /// the strings only when it moves.
    fn apply_pedal(&mut self) {
        let p = self.cc_pedal.max(self.param_pedal).clamp(0.0, 1.0);
        if p != self.pedal {
            self.pedal = p;
            self.dsp.set_pedal(p);
        }
    }

    fn reads(&self, src: usize) -> bool {
        self.matrix
            .routes()
            .iter()
            .any(|r| r.src as usize == src || r.via.is_some_and(|v| v as usize == src))
    }

    /// Take the keyboard asked for if it is there. Offline (never the audio thread) it is
    /// waited for — designed on the spot if the designer cannot keep it — once.
    fn follow_design(&mut self) {
        // r39:fixes — the body's responses: taken when the designer has made them
        // (lock-free, no allocation); offline, made on the spot.
        if self.dsp.body_waiting() {
            if self.offline {
                self.dsp.make_body();
            } else {
                self.dsp.take_body();
            }
        }
        if self.have == Some(self.want) {
            return;
        }
        if let Some(k) = lookup(self.want) {
            self.dsp.set_keyboard(k);
            self.have = Some(self.want);
            return;
        }
        if self.offline {
            self.dsp.set_keyboard(ensure(self.want_tuning, self.fs));
            self.have = Some(self.want);
            return;
        }
        // Its own tuning will not come (refused this session, or no designer): a unit with
        // nothing keeps playing — the reference keyboard, as the editor says (review of
        // fix3: it stayed silent for the session).
        if self.have.is_none() && !can_arrive(self.want) {
            for t in [reference(), Tuning::default()] {
                let key = key_of(t, self.fs);
                if let Some(k) = lookup(key) {
                    self.dsp.set_keyboard(k);
                    self.have = Some(key);
                    break;
                }
            }
        }
    }

    /// The keyboard its knobs and the track's tuning ask for (r42:tuning): taken if it is
    /// designed, else waited for as configure always did.
    fn retarget(&mut self) {
        self.want_tuning = tuning_for(&self.base, &self.offsets);
        self.want = key_of(self.want_tuning, self.fs);
        if let Some(k) = lookup(self.want) {
            self.dsp.set_keyboard(k);
            self.have = Some(self.want);
        } else if !self.struck && self.have.is_some() && can_arrive(self.want) {
            // Nothing played yet: silent until its own tuning is designed, never another —
            // unless it will not come, then the keyboard it has plays (lock-free: the audio
            // thread configures).
            self.dsp.clear_keyboard();
            self.have = None;
        }
    }

    pub fn dsp(&self) -> &Chorda {
        &self.dsp
    }
}

impl InstrumentUnit for Unit {
    fn fork(&self) -> Option<Box<dyn InstrumentUnit>> {
        Some(Box::new(self.clone()))
    } // r34:listen
    fn configure(&mut self, spec: &NativeSpec, _assets: &super::Assets) {
        self.base = values_of(spec);
        routes(spec, &mut self.matrix);
        for (m, key) in MACRO_KEYS.iter().enumerate() {
            self.sources[m] = spec.get(key);
        }
        self.per_note = self.reads(SRC_VEL) || self.reads(SRC_KEY);
        self.update();
        self.retarget();
    }

    /// r42:tuning — the project's tuning (ADR 0155): part of the keyboard's design, so a new
    /// one is a redesign (off the audio thread, asked for by [`prepare`]); until it arrives
    /// the keyboard playing goes on. The same table again changes nothing.
    fn set_tuning(&mut self, table: &cantus_core::tuning::TuningTable) {
        if cantus_dsp::tuning::same(&self.offsets, &table.0) {
            return;
        }
        self.offsets = table.0;
        self.retarget();
    }

    fn note_on(&mut self, note: NoteOn) {
        self.follow_design();
        self.struck |= self.have.is_some();
        if self.per_note {
            let mut src = self.sources;
            src[SRC_VEL] = note.velocity;
            src[SRC_KEY] = ((note.key as f32 - 60.0) / 48.0).clamp(-1.0, 1.0);
            let (s, h) = settings_from(&modulated(&self.base, &self.matrix, &src));
            self.dsp.set(&s, h);
            self.dsp.note_on(note.key, note.velocity, note.id);
            self.update();
        } else {
            self.dsp.note_on(note.key, note.velocity, note.id);
        }
    }

    fn note_off(&mut self, key: u8, id: u64, _velocity: f32) {
        self.dsp.note_off(key, id);
    }

    fn controller(&mut self, controller: Controller, value: f32) {
        let src = match controller {
            Controller::ModWheel => SRC_MW,
            Controller::Pressure => SRC_AT,
            Controller::Expression => SRC_EXPR,
            Controller::Sustain => {
                self.cc_pedal = value;
                self.apply_pedal();
                SRC_SUS
            }
            Controller::Cc(n) if n == SOFT_CC => {
                self.dsp.set_soft(value);
                return;
            }
            Controller::PitchBend | Controller::Cc(_) => return,
        };
        let v = value.clamp(0.0, 1.0);
        let old = self.sources[src];
        self.sources[src] = v;
        if old != v && self.reads(src) {
            self.update();
        }
    }

    fn all_notes_off(&mut self) {
        self.dsp.all_notes_off();
    }

    /// fx/final — the playhead jumped: every glide at its target (`Chorda::snap`).
    fn snap(&mut self) {
        self.dsp.snap();
    }

    fn reset(&mut self) {
        self.dsp.reset();
        self.cc_pedal = 0.0;
        self.pedal = 0.0;
        for s in self.sources[SRC_MW..=SRC_SUS].iter_mut() {
            *s = 0.0;
        }
        self.update();
    }

    fn at_rest(&self) -> bool {
        self.sources[SRC_MW..=SRC_SUS].iter().all(|v| *v == 0.0) && self.dsp.at_rest()
    }

    fn skip(&mut self, frames: usize) {
        self.dsp.skip(frames);
    }

    fn process(&mut self, left: &mut [f32], right: &mut [f32]) -> bool {
        self.follow_design();
        self.dsp.process(left, right)
    }

    fn process_par(
        &mut self,
        left: &mut [f32],
        right: &mut [f32],
        par: &dyn cantus_dsp::par::Parallel,
    ) -> bool {
        self.follow_design();
        self.dsp.process_par(left, right, par)
    }

    fn splits_voices(&self) -> bool {
        true
    }

    fn set_offline(&mut self, offline: bool) {
        self.offline = offline;
    }

    fn active_voices(&self) -> usize {
        self.dsp.active_voices()
    }

    fn telemetry(&self) -> Telemetry {
        let m = self.dsp.meter();
        let mut t = [0.0; TELEMETRY_LEN];
        t[0] = m.voices as f32;
        t[1] = 88.0;
        t[tel::KEY] = m.key as f32;
        t[tel::VELOCITY] = m.velocity;
        t[tel::PEDAL] = m.pedal;
        t[tel::SOFT] = m.soft;
        t[tel::PEAK_L] = m.peak_l;
        t[tel::PEAK_R] = m.peak_r;
        t[tel::DESIGNED] = (self.have == Some(self.want)) as u8 as f32;
        t[tel::ALIVE] = 1.0;
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `ensure` on a worker, failed if it has not returned in a minute (it used to spin
    /// for ever).
    fn ensure_within_a_minute(tuning: Tuning) -> Arc<Keyboard> {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let _ = tx.send(ensure(tuning, 48_000.0));
        });
        rx.recv_timeout(std::time::Duration::from_secs(60))
            .expect("ensure returned")
    }

    /// A new Chorda's tuning at another A4 (model 2's own keyboard numbers).
    fn tuning(a4: f64) -> Tuning {
        Tuning { a4, ..reference() }
    }

    /// The designer and its faults are the process's: the tests that use them run one at a
    /// time (review of fix3: in parallel, one test's fault hid another's path), and every
    /// fault is off again when each ends, passed or not.
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());

    /// The faults are cleared before the lock is let go (a tuple drops its fields in
    /// order): cleared after it, the next test could start with this one's fault still on —
    /// GitHub's runner ran the design-fails test while the cannot-start test's spawn fault
    /// was still set, and the export designed on its own thread (2026-10-22).
    fn alone() -> (faults::Reset, std::sync::MutexGuard<'static, ()>) {
        let g = ONE_AT_A_TIME.lock().unwrap_or_else(|p| p.into_inner());
        (faults::Reset, g)
    }

    /// r51:timing — the designer's queue on a clock of the test's own: over a drag a frame
    /// every 4 ms no tuning is ever ready, the one let go is ready once it has settled and not
    /// a millisecond before, however late the designer looks; asking for it again (every
    /// snapshot does) neither loses it nor starts its wait over; what is wanted at once goes
    /// first and takes nobody's place; and another track's want is its own.
    #[test]
    fn the_tuning_let_go_is_the_one_designed_and_is_never_lost() {
        use std::time::{Duration, Instant};
        let fs = 48_000.0f32;
        let start = Instant::now();
        let at = |ms: u64| start + Duration::from_millis(ms);
        let mut d = Designer::default();
        let ask = |d: &mut Designer, owner: Option<u64>, a4: f64, now: Instant| {
            let t = settled(tuning(a4));
            d.want(owner.map(|o| (o, fs.to_bits())), key_of(t, fs), t, fs, now);
        };
        let next = |d: &Designer, now: Instant| d.next(now).map(|i| d.wants[i].key);
        let key = |a4: f64| Some(key_of(tuning(a4), fs));
        for i in 0..60u64 {
            ask(&mut d, Some(1), 430.0 + i as f64 * 0.25, at(i * 4));
            assert_eq!(next(&d, at(i * 4)), None, "frame {i}: passed over");
        }
        assert_eq!(d.wants.len(), 1, "one want a track");
        let (last, let_go) = (444.75, at(59 * 4));
        assert_eq!(next(&d, let_go + SETTLE - Duration::from_millis(1)), None);
        assert_eq!(next(&d, let_go + SETTLE), key(last), "settled");
        assert_eq!(next(&d, let_go + SETTLE * 1_000), key(last), "still there");
        // The same tuning asked for by a later snapshot.
        ask(&mut d, Some(1), last, let_go + SETTLE / 2);
        assert_eq!(next(&d, let_go + SETTLE), key(last), "no wait anew");
        // Wanted at once, by an export or a warm start: first, and the track's after it.
        ask(&mut d, None, 450.5, let_go + SETTLE);
        ask(&mut d, None, 450.5, let_go + SETTLE);
        assert_eq!(d.wants.len(), 2, "asked twice, wanted once");
        assert_eq!(next(&d, let_go + SETTLE), key(450.5));
        d.wants.retain(|w| w.owner.is_some());
        assert_eq!(next(&d, let_go + SETTLE), key(last));
        // Another track's knob moving does not take its place.
        ask(&mut d, Some(2), 415.0, let_go + SETTLE);
        assert_eq!(next(&d, let_go + SETTLE), key(last));
        assert_eq!(d.wants.len(), 2);
    }

    /// Wait until the designer's thread has ended (nothing left to design).
    fn designer_idle() {
        let since = std::time::Instant::now();
        while DESIGNER.lock().is_ok_and(|d| d.running) {
            assert!(since.elapsed().as_secs() < 60, "the designer ends");
            std::thread::sleep(std::time::Duration::from_millis(5));
        }
    }

    #[test]
    fn an_export_ends_when_the_designers_thread_cannot_start() {
        let _alone = alone();
        designer_idle();
        let failed = faults::spawns_failed();
        faults::set_spawn_fails(true);
        let k = ensure_within_a_minute(tuning(431.17));
        assert!(
            faults::spawns_failed() > failed,
            "the export took the path where the designer could not start"
        );
        assert_eq!(k.fs, 48_000.0);
    }

    #[test]
    fn an_export_ends_when_a_design_fails_on_the_designers_thread() {
        let _alone = alone();
        faults::set_panics_at(Some(433.33));
        let k = ensure_within_a_minute(tuning(433.33));
        faults::set_panics_at(None);
        assert_eq!(k.fs, 48_000.0);
        assert!(
            DESIGNER
                .lock()
                .is_ok_and(|d| d.refused.contains(&key_of(tuning(433.33), 48_000.0))),
            "the design failed on the designer's thread, and was refused there"
        );
        // The designer is not left busy: another design still comes from it.
        let other = ensure_within_a_minute(tuning(434.44));
        assert_eq!(other.fs, 48_000.0);
    }

    /// Sound review 2: a unit made with the reference keyboard but set to a tuning not
    /// designed yet (a song opened with the Baroque preset) is silent until its own
    /// keyboard arrives — never playing A4 440 meanwhile (ADR 0059 §6).
    #[test]
    fn a_fresh_unit_waits_silent_for_its_own_tuning() {
        let _alone = alone();
        let fs = 48_000.0;
        ensure(reference(), fs);
        let mut u = Unit::new(fs);
        let mut spec = NativeSpec::new(cantus_core::InstrumentKind::Chorda);
        spec.set("a4", 437.77);
        u.configure(&spec, &[]);
        let on = |u: &mut Unit, id| {
            u.note_on(NoteOn {
                key: 60,
                velocity: 0.8,
                id,
                channel: 0,
            })
        };
        on(&mut u, 1);
        let (mut l, mut r) = (vec![0.0f32; 4_800], vec![0.0f32; 4_800]);
        u.process(&mut l, &mut r);
        assert!(l.iter().all(|x| *x == 0.0), "silent before its keyboard");
        assert_eq!(u.telemetry()[tel::DESIGNED], 0.0);
        ensure(tuning(437.77), fs);
        on(&mut u, 2);
        u.process(&mut l, &mut r);
        assert!(l.iter().any(|x| *x != 0.0), "its own keyboard plays");
        assert_eq!(u.telemetry()[tel::DESIGNED], 1.0);
    }

    /// Review of fix3: a fresh unit set to a tuning the session refuses (the registry full,
    /// a design that failed) keeps the reference keyboard and plays — the editor's caption
    /// says "keeping this one" — and one that dropped it while the tuning was on its way
    /// takes it back when the tuning is refused, as when the designer cannot start.
    #[test]
    fn a_fresh_unit_whose_tuning_is_refused_keeps_playing() {
        let _alone = alone();
        let fs = 48_000.0;
        ensure(reference(), fs);
        let play = |u: &mut Unit, id| {
            u.note_on(NoteOn {
                key: 60,
                velocity: 0.8,
                id,
                channel: 0,
            });
            let (mut l, mut r) = (vec![0.0f32; 4_800], vec![0.0f32; 4_800]);
            u.process(&mut l, &mut r);
            l.iter().any(|x| *x != 0.0)
        };
        let set = |u: &mut Unit, a4: f64| {
            let mut spec = NativeSpec::new(cantus_core::InstrumentKind::Chorda);
            spec.set("a4", a4 as f32);
            u.configure(&spec, &[]);
        };
        // Refused before it is set.
        refuse_for_tests(tuning(441.23), fs);
        let mut u = Unit::new(fs);
        set(&mut u, 441.23);
        assert!(
            play(&mut u, 1),
            "a refused tuning keeps the reference keyboard"
        );
        // Refused after the unit went silent for it.
        let mut u = Unit::new(fs);
        set(&mut u, 442.34);
        refuse_for_tests(tuning(442.34), fs);
        assert!(play(&mut u, 2), "the reference keyboard comes back");
        // No designer: the same.
        designer_idle();
        faults::set_spawn_fails(true);
        let mut u = Unit::new(fs);
        // The snapshot asks for the track's tuning (`prepare`); the thread cannot start.
        ask(Some((99, fs.to_bits())), tuning(443.45), fs);
        set(&mut u, 443.45);
        assert!(
            play(&mut u, 3),
            "nothing will design it: the reference keyboard plays"
        );
    }

    /// Review of fix4: with no designer (its thread could not start) the unit plays the
    /// keyboard it has, and the editor must not read "designing: 0 %" for the session —
    /// the tuning is said to be stuck, not on its way.
    #[test]
    fn a_tuning_no_designer_can_make_is_not_on_its_way() {
        let _alone = alone();
        let fs: f32 = 48_000.0;
        designer_idle();
        faults::set_spawn_fails(true);
        ask(Some((97, fs.to_bits())), tuning(445.67), fs);
        assert!(!can_arrive(key_of(tuning(445.67), fs)));
        assert_eq!(progress(tuning(445.67), fs), None, "no percentage");
        assert_eq!(design(tuning(445.67), fs), Design::NoDesigner);
        // The designer back: on its way again.
        faults::set_spawn_fails(false);
        ask(Some((97, fs.to_bits())), tuning(445.67), fs);
        assert!(matches!(
            design(tuning(445.67), fs),
            Design::Coming(_) | Design::Ready
        ));
        refuse_for_tests(tuning(446.78), fs);
        assert_eq!(design(tuning(446.78), fs), Design::Refused);
        ensure(reference(), fs);
        assert_eq!(design(reference(), fs), Design::Ready);
    }

    /// Round 40, finding 9: model 2 asks for its own keyboard (its voicing's asymptotes and
    /// treble octaves); model 1's is the model's whatever model 2's voicing says; and
    /// beta.14's voicing shares model 1's design, so its pin holds.
    #[test]
    fn model_2_asks_for_its_own_keyboard_and_model_1_never_moves() {
        let mut spec = NativeSpec::new(cantus_core::InstrumentKind::Chorda);
        spec.set("model", 1.0);
        assert_eq!(tuning_of(&values_of(&spec)), Tuning::default());
        spec.set("model", 2.0);
        let two = tuning_of(&values_of(&spec));
        assert_eq!(two, settled(Voicing::default().tuning(Tuning::default())));
        assert_eq!(two, reference(), "a new Chorda is model 2");
        assert_eq!(
            Voicing::beta14().tuning(Tuning::default()),
            Tuning::default()
        );
        spec.set("a4", 442.0);
        let t = tuning_of(&values_of(&spec));
        assert_eq!(
            (t.a4, t.bass_b),
            (442.0, two.bass_b),
            "the knobs move, not its strings"
        );
        // Its numbers are part of the design's identity, rounded as the knobs are.
        let fitted = Tuning {
            bass_b: 0.754,
            ..Tuning::default()
        };
        assert_ne!(
            key_of(fitted, 48_000.0),
            key_of(Tuning::default(), 48_000.0)
        );
        let near = Tuning {
            bass_b: 0.754_2,
            ..Tuning::default()
        };
        assert_eq!(key_of(near, 48_000.0), key_of(fitted, 48_000.0));
        let moves: [fn(&mut Tuning); 5] = [
            |t| t.treble_b = 0.874,
            |t| t.treble_octave = 2.0,
            |t| t.treble_octave_hi = 2.5,
            |t| t.frac_room = 8.0,
            |t| t.tune[25] = 1.5,
        ];
        for f in moves {
            let mut t = Tuning::default();
            f(&mut t);
            assert_ne!(key_of(t, 48_000.0), key_of(Tuning::default(), 48_000.0));
        }
    }

    /// An export of a new Chorda plays model 2's own keyboard: the one the unit holds is
    /// the tuning its parameters ask for.
    #[test]
    fn a_model_2_export_plays_its_own_keyboard() {
        let _alone = alone();
        let fs = 48_000.0;
        let mut u = Unit::new(fs);
        u.set_offline(true);
        let spec = NativeSpec::new(cantus_core::InstrumentKind::Chorda);
        u.configure(&spec, &[]);
        u.note_on(NoteOn {
            key: 21,
            velocity: 0.8,
            id: 1,
            channel: 0,
        });
        let k = u.dsp().keyboard().expect("a keyboard").clone();
        assert_eq!(k.tuning, reference());
        assert_eq!(
            k.keys,
            cantus_dsp::chorda::tables::keyboard_for(&reference())
        );
    }

    /// r42 (`chorda-presets`): a new Chorda's voicing controls are neutral — the shipped
    /// voicing to the bit — and each value-control's default is the shipped voicing's number.
    #[test]
    fn the_voicing_controls_defaults_are_the_shipped_voicing() {
        use cantus_dsp::chorda::user::UserVoicing;
        let spec = NativeSpec::new(cantus_core::InstrumentKind::Chorda);
        let (s, _) = settings_from(&values_of(&spec));
        assert_eq!(s.user, UserVoicing::NEUTRAL);
        let v = Voicing::shipped();
        let d = |k: &str| f64::from(cantus_core::inst::chorda::param(k).unwrap().default);
        assert_eq!(
            v.formant,
            [
                d("voicing.formant_hz"),
                d("voicing.formant_db"),
                d("voicing.formant_q")
            ]
        );
        assert_eq!(v.damped_db, -d("voicing.damped"));
        assert_eq!(v.top_hz as f32, cantus_core::inst::chorda::TOP_HZ);
        // A value-control moved off its default and back is neutral again; a scale moved is
        // not.
        let mut spec = spec;
        spec.set("voicing.top_hz", 9_000.0);
        spec.set("voicing.knock", 2.0);
        let (s, _) = settings_from(&values_of(&spec));
        assert_eq!((s.user.top_hz, s.user.knock), (Some(9_000.0), 2.0));
        spec.set("voicing.top_hz", cantus_core::inst::chorda::TOP_HZ);
        spec.set("voicing.knock", 1.0);
        assert_eq!(
            settings_from(&values_of(&spec)).0.user,
            UserVoicing::NEUTRAL
        );
        spec.set("voicing.damped", -50.0);
        assert_eq!(
            settings_from(&values_of(&spec)).0.user.damped_db,
            Some(50.0)
        );
    }
}
