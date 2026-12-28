//! Memory on and off the audio thread (ADR 0022): an EQ holds only what its mode needs; the
//! linear-phase buffers arrive from the UI thread and the switch, when they land, gives
//! exactly what an EQ made in linear phase gives; and the processor itself never allocates
//! while it plays — through a mode switch, the answer to its request, a soft bypass, a
//! gate played by a track's notes, the click and the recorder.
//!
//! The file installs a counting allocator. It counts per thread, so the tests of this file
//! running in parallel do not see each other's allocations — and on every thread of the
//! engine's pool (round 22): a worker marks itself when it starts
//! (`cantus_engine::processor::on_worker_start`), and while any test is counting, a heap
//! event on a worker is counted too.

use cantus_dsp::math;

mod support;
use cantus_core::*;
use cantus_dsp::aequalis::{latency_of, Mode, Resolution};
use cantus_engine::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::Arc;
use support::*;

struct Counting;

thread_local! {
    /// While set, every allocation, reallocation and free on this thread is counted.
    static ARMED: Cell<bool> = const { Cell::new(false) };
    static EVENTS: Cell<usize> = const { Cell::new(0) };
    /// Net bytes this thread holds from the heap (allocated minus freed).
    static LIVE: Cell<isize> = const { Cell::new(0) };
    /// The size of the first counted event (negative for a free): a clue to what it was.
    static FIRST: Cell<isize> = const { Cell::new(0) };
}

// Pool workers mark themselves; their heap events count while any test counts.
thread_local! {
    static WORKER: Cell<bool> = const { Cell::new(false) };
}
static COUNTING: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
static WORKER_EVENTS: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn mark_worker(_slot: usize, serving: bool) {
    WORKER.with(|w| w.set(serving));
}

fn count(bytes: isize) {
    use std::sync::atomic::Ordering::Relaxed;
    if WORKER.try_with(|w| w.get()).unwrap_or(false) && COUNTING.load(Relaxed) > 0 {
        WORKER_EVENTS.fetch_add(1, Relaxed);
    }
    let _ = LIVE.try_with(|c| c.set(c.get() + bytes));
    let _ = ARMED.try_with(|a| {
        if a.get() {
            let _ = EVENTS.try_with(|n| {
                if n.get() == 0 {
                    let _ = FIRST.try_with(|f| f.set(bytes));
                }
                n.set(n.get() + 1)
            });
        }
    });
}

// SAFETY: every call is forwarded unchanged to the system allocator; the bookkeeping
// touches only const-initialised thread locals, which neither allocate nor panic.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        count(layout.size() as isize);
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        count(layout.size() as isize);
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        count(-(layout.size() as isize));
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        count(new_size as isize - layout.size() as isize);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static ALLOCATOR: Counting = Counting;

fn live() -> isize {
    LIVE.with(|c| c.get())
}

/// Run `f` counting every heap event on this thread; returns what it returned and the
/// count.
fn armed<T>(f: impl FnOnce() -> T) -> (T, usize) {
    use std::sync::atomic::Ordering::SeqCst;
    EVENTS.with(|n| n.set(0));
    COUNTING.fetch_add(1, SeqCst);
    let workers = WORKER_EVENTS.load(SeqCst);
    ARMED.with(|a| a.set(true));
    let out = f();
    ARMED.with(|a| a.set(false));
    let workers = WORKER_EVENTS.load(SeqCst) - workers;
    COUNTING.fetch_sub(1, SeqCst);
    (out, EVENTS.with(|n| n.get()) + workers)
}

/// Run `f` counting the heap events of this thread alone — for code that runs on one
/// thread (a MIDI port's callback): the pool workers other tests run meanwhile are theirs,
/// not its (macOS's workers join a workgroup as they start, and `armed` counted that once).
fn armed_here<T>(f: impl FnOnce() -> T) -> (T, usize) {
    EVENTS.with(|n| n.set(0));
    ARMED.with(|a| a.set(true));
    let out = f();
    ARMED.with(|a| a.set(false));
    (out, EVENTS.with(|n| n.get()))
}

/// Net heap bytes `f`'s result holds.
fn footprint<T>(f: impl FnOnce() -> T) -> (T, usize) {
    let before = live();
    let out = f();
    (out, (live() - before).max(0) as usize)
}

fn eq_slot(p: &mut Project, pairs: &[(&str, f32)]) -> EffectSlot {
    let mut slot = p.make_effect(EffectKind::Eq);
    for (k, v) in [
        ("b0.used", 1.0),
        ("b0.freq", 800.0),
        ("b0.gain", 6.0),
        ("b0.q", 1.5),
        ("b1.used", 1.0),
        ("b1.shape", 3.0),
        ("b1.freq", 120.0),
        ("b1.slope", 24.0),
    ]
    .iter()
    .chain(pairs)
    {
        slot.spec.set(k, *v).expect("an EQ parameter");
    }
    slot
}

/// The heap an EQ holds, by mode. Zero latency and natural phase hold no linear-phase
/// buffers at all; linear phase holds what its resolution needs, not what the largest
/// would.
#[test]
fn an_eq_holds_only_what_its_mode_needs() {
    let mut p = Project::new("memory");
    let zl = eq_slot(&mut p, &[]);
    let np = eq_slot(&mut p, &[("mode", 1.0)]);
    let medium = eq_slot(&mut p, &[("mode", 2.0), ("lp_res", 1.0)]);
    let very_high = eq_slot(&mut p, &[("mode", 2.0), ("lp_res", 3.0)]);
    let (a, zl_bytes) = footprint(|| EffectUnit::new(&zl, 48_000.0));
    let (b, np_bytes) = footprint(|| EffectUnit::new(&np, 48_000.0));
    let (c, medium_bytes) = footprint(|| EffectUnit::new(&medium, 48_000.0));
    let (d, vh_bytes) = footprint(|| EffectUnit::new(&very_high, 48_000.0));
    eprintln!(
        "EQ heap at 48 kHz: zero latency {zl_bytes} B, natural phase {np_bytes} B, \
         linear Medium {medium_bytes} B, linear Very High {vh_bytes} B"
    );
    // Zero latency: the bands, the natural-phase correction (kept, so switching to it
    // never waits) and the key's analyser (96 KiB of it) — no convolver. Measured
    // 153 232 B at the time of writing; round 16's EQ held about 4.2 MB whatever its mode.
    assert!(
        zl_bytes < 192 * 1024,
        "a zero-latency EQ holds {zl_bytes} B, over the 192 KiB bound"
    );
    assert!(
        np_bytes < 192 * 1024,
        "a natural-phase EQ holds {np_bytes} B"
    );
    assert!(a.memory_need().is_none() && b.memory_need().is_none());
    assert!(
        c.memory_need().is_none(),
        "made on the UI thread, it has its buffers"
    );
    assert!(
        medium_bytes > zl_bytes + 512 * 1024,
        "linear phase does hold its convolver ({medium_bytes} B)"
    );
    assert!(
        vh_bytes > medium_bytes * 3,
        "Very High holds about four times Medium ({vh_bytes} B vs {medium_bytes} B)"
    );
    drop((a, b, c, d));
}

/// Switching an EQ to linear phase: it keeps running its previous path until the buffers
/// arrive, then switches — and from the switch on its output is, to the bit, what an EQ
/// made in linear phase gives for the same input.
#[test]
fn switching_to_linear_phase_matches_an_eq_made_in_it() {
    let sr = 48_000.0;
    let mut p = Project::new("switch");
    let zl = eq_slot(&mut p, &[]);
    let mut lp = zl.clone();
    lp.spec.set("mode", 2.0).unwrap();
    lp.spec.set("lp_res", 1.0).unwrap();
    let n = 48_000;
    let mut seed = 12_345u32;
    let x: Vec<f32> = (0..n)
        .map(|i| {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let noise = (seed >> 8) as f32 / (1u32 << 24) as f32 - 0.5;
            0.3 * noise + 0.2 * math::sin(i as f32 * 0.031)
        })
        .collect();
    let run = |u: &mut EffectUnit, from: usize, to: usize, out: &mut Vec<f32>| {
        for start in (from..to).step_by(256) {
            let end = (start + 256).min(to);
            let mut l = x[start..end].to_vec();
            let mut r: Vec<f32> = x[start..end].iter().map(|v| v * 0.5).collect();
            u.process(&mut l, &mut r);
            for (a, b) in l.iter().zip(&r) {
                out.push(*a);
                out.push(*b);
            }
        }
    };
    let (switch_at, arrive_at) = (8_192, 12_288);
    let mut a = EffectUnit::new(&zl, sr);
    let mut reference = EffectUnit::new(&zl, sr);
    let mut out_a = Vec::new();
    let mut out_ref = Vec::new();
    run(&mut a, 0, switch_at, &mut out_a);
    a.configure(&lp.spec);
    assert_eq!(
        a.memory_need(),
        Some(MemoryNeed::EqLinear(Resolution::Medium)),
        "linear phase is asked for and its buffers are not there"
    );
    assert_eq!(a.latency(), 0, "until they arrive, the previous path runs");
    run(&mut a, switch_at, arrive_at, &mut out_a);
    run(&mut reference, 0, arrive_at, &mut out_ref);
    assert_eq!(
        out_a, out_ref,
        "while waiting, the EQ is exactly its zero-latency self"
    );
    let need = a.memory_need().unwrap();
    assert!(a.supply(EffectMemory::build(need, sr)).is_none());
    assert_eq!(
        a.latency(),
        latency_of(Mode::LinearPhase, Resolution::Medium, sr)
    );
    assert!(a.memory_need().is_none());
    let mut after = Vec::new();
    run(&mut a, arrive_at, n, &mut after);
    let mut made = EffectUnit::new(&lp, sr);
    let mut fresh = Vec::new();
    run(&mut made, arrive_at, n, &mut fresh);
    assert!(
        fresh.iter().any(|v| v.abs() > 0.05),
        "the reference is not silent"
    );
    assert_eq!(
        after, fresh,
        "after the switch, the EQ is exactly one made in linear phase"
    );
}

/// Drive a processor the way the audio callback does, with every heap event counted while
/// it runs; between blocks, answer its requests the way the backend does (off the audio
/// thread, uncounted).
struct Rig {
    tx: rtrb::Producer<EngineMessage>,
    rx: rtrb::Consumer<EngineEvent>,
    p: Processor,
    cap: rtrb::Consumer<f32>,
    buf: Vec<f32>,
    /// Heap events while processing, per phase of the test: (phase, count).
    allocations: Vec<(&'static str, usize)>,
    known: std::collections::HashSet<EffectId>,
    /// fx3:tabula — the boards' pedals sent, as the backend keeps them.
    pedals: cantus_engine::fx::tabula::KnownPedals,
    /// r47:inserts — the chains' room sent ahead of a longer snapshot (as the backend
    /// does), or only when asked; and how many times it was asked.
    room_ahead: bool,
    asked_room: usize,
    /// r47:recorder — the recorders' memories, as the live backend keeps them.
    recs: cantus_engine::fx::strip_rec_ring::RecStore,
}

impl Rig {
    fn new() -> Self {
        Self::with(None)
    }

    /// With the pool's workers given (`CANTUS_WORKERS` otherwise).
    fn with(workers: Option<Workers>) -> Self {
        cantus_engine::processor::on_worker_start(mark_worker);
        let (tx, rx_engine) = rtrb::RingBuffer::<EngineMessage>::new(256);
        let (tx_engine, rx) = rtrb::RingBuffer::<EngineEvent>::new(4096);
        let (cap_tx, cap) = rtrb::RingBuffer::<f32>::new(CAPTURE_SAMPLES);
        let mut p = Processor::without_midi(48_000.0, rx_engine, tx_engine);
        if let Some(w) = workers {
            p.set_workers(w);
        }
        p.attach_capture(cap_tx);
        Rig {
            tx,
            rx,
            p,
            cap,
            buf: vec![0.0; 512 * 2],
            allocations: Vec::new(),
            known: Default::default(),
            pedals: Default::default(), // fx3:tabula
            room_ahead: true,           // r47:inserts
            asked_room: 0,              // r47:inserts
            recs: Default::default(),   // r47:recorder
        }
    }

    fn snapshot(&mut self, project: &Project) {
        let snap = Snapshot::compile(project, 1);
        let mut whole = Vec::new(); // fx3:tabula
        for slot in snap.effect_slots() {
            if self.known.insert(slot.id) {
                whole.push(slot.id);
                let unit = Box::new(EffectUnit::new(slot, 48_000.0));
                self.tx.push(EngineMessage::AddEffect(unit)).unwrap();
            }
        }
        // fx3:tabula — a running board's new pedals, as the backend sends them.
        let slots: Vec<&EffectSlot> = snap.effect_slots().collect();
        for (effect, pedal, unit) in self
            .pedals
            .update(&slots, |id| whole.contains(&id), 48_000.0)
        {
            self.tx
                .push(EngineMessage::AddPedal {
                    effect,
                    pedal,
                    unit,
                })
                .unwrap();
        }
        let snap = Arc::new(snap);
        // r47:inserts — room for a longer chain ahead of it, as the backend sends it (ADR
        // 0181); `room_ahead` off, the engine asks (`ChainNeed`, answered below).
        let longest = cantus_engine::chain_room::longest(&snap); // r47:inserts
        if self.room_ahead && longest > self.p.chain_room() {
            // r47:inserts
            let room = cantus_engine::chain_room::ChainRoom::new(
                cantus_engine::chain_room::room_for(longest),
                cantus_engine::MAX_STRIPS,
            ); // r47:inserts
            self.tx
                .push(EngineMessage::ChainRoom(Box::new(room)))
                .unwrap(); // r47:inserts
        } // r47:inserts
          // Its automation's runtime first (ADR 0027): built here, off the audio thread.
        self.tx
            .push(EngineMessage::Automation(AutomationRuntime::build(&snap)))
            .unwrap();
        self.tx.push(EngineMessage::SetSnapshot(snap)).unwrap();
    }

    /// `blocks` blocks of 512, counted under `phase`; the UI's side between each.
    fn play(&mut self, phase: &'static str, blocks: usize) {
        let mut total = 0;
        for _ in 0..blocks {
            let buf = &mut self.buf;
            let p = &mut self.p;
            let ((), n) = armed(|| p.process(buf, 2));
            total += n;
            self.answer();
        }
        self.allocations.push((phase, total));
    }

    /// r47:inserts — as [`Self::play`], at `channels` outputs (its buffer made here, before
    /// the count starts), the device's callback's order: the block, then what was kept aside
    /// for outputs 1-2.
    fn play_wide(&mut self, phase: &'static str, blocks: usize, channels: usize) {
        let frames = self.buf.len() / 2;
        let mut buf = vec![0f32; frames * channels];
        let mut total = 0;
        for _ in 0..blocks {
            let p = &mut self.p;
            let ((), n) = armed(|| {
                p.process(&mut buf, channels);
                p.add_held_outs(&mut buf, channels);
            });
            total += n;
            self.answer();
        }
        self.allocations.push((phase, total));
    }

    fn answer(&mut self) {
        while let Ok(ev) = self.rx.pop() {
            match ev {
                EngineEvent::PdcNeed { count, delay } => {
                    let lines = cantus_engine::pdc::lines_for(count, delay);
                    self.tx.push(EngineMessage::PdcLines(lines)).unwrap();
                }
                // ADR 0107: the slots a snapshot waits for, built here as the backend does.
                EngineEvent::CellsNeed { tracks, strips } => {
                    let (t, s) = self.p.slots_ready();
                    let cells = cantus_engine::parts::SlotCells::new(
                        48_000.0,
                        tracks.saturating_sub(t),
                        strips.saturating_sub(s),
                    );
                    self.tx.push(EngineMessage::Cells(Box::new(cells))).unwrap();
                }
                // ADR 0107: the parts a track waits for, built here as the backend does.
                EngineEvent::PartsNeed {
                    kits,
                    note_fx,
                    feeds,
                } => {
                    for _ in 0..kits {
                        let kit = cantus_engine::parts::kit(48_000.0);
                        self.tx.push(EngineMessage::AddPart(kit)).unwrap();
                    }
                    for _ in 0..note_fx {
                        let chain = cantus_engine::parts::note_fx();
                        self.tx.push(EngineMessage::AddPart(chain)).unwrap();
                    }
                    for _ in 0..feeds {
                        let feed = cantus_engine::parts::feed(); // r50:notes
                        self.tx.push(EngineMessage::AddPart(feed)).unwrap();
                    }
                }
                EngineEvent::EffectNeed {
                    effect,
                    pedal,
                    need,
                } => {
                    // fxc:comparatio — as the live backend answers (a reference too).
                    let memory = match need.need() {
                        // r47:recorder — a recorder's ring, from the store, as the backend.
                        cantus_engine::effects::MemoryNeed::StripRec(n) => {
                            EffectMemory::StripRec(Some(self.recs.ring(n.effect, n.frames, 48_000)))
                        }
                        other => EffectMemory::build_live(other, 48_000.0),
                    };
                    self.tx
                        .push(EngineMessage::EffectMemory {
                            effect,
                            pedal,
                            memory,
                        })
                        .unwrap();
                }
                // r47:inserts — ADR 0181: the chains' room a snapshot waits for.
                EngineEvent::ChainNeed { inserts } => {
                    let room = cantus_engine::chain_room::ChainRoom::new(
                        cantus_engine::chain_room::room_for(inserts),
                        cantus_engine::MAX_STRIPS,
                    ); // r47:inserts
                    self.tx
                        .push(EngineMessage::ChainRoom(Box::new(room)))
                        .unwrap(); // r47:inserts
                    self.asked_room += 1; // r47:inserts
                } // r47:inserts
                _ => {}
            }
        }
        while self.cap.pop().is_ok() {}
    }
}

/// Everything this round added to the audio thread, played through: an EQ switched to
/// linear phase and to a larger resolution (buffers requested, delivered, swapped, the old
/// ones handed back), soft bypass on and off, the chain switch, a gate played by a track's
/// notes, the delayed click and a strip recorder. Not one allocation while processing.
#[test]
fn the_audio_thread_never_allocates() {
    audio_thread_scenario(None);
}

/// The same with three workers in the pool, always parallel: neither the callback nor any
/// worker allocates or frees.
#[test]
fn the_pool_threads_never_allocate() {
    audio_thread_scenario(Some(Workers::parallel(3)));
}

/// Voices on several threads (ADR 0038): chords on Calor, Unda, Exemplar and Chorda with three
/// workers, their voices forked to the pool block after block — not one allocation on the
/// callback or a worker, and the workers really did render voices.
#[test]
fn forked_voices_never_allocate() {
    let mut p = Project::new("voices");
    p.tempo_bpm = 120.0;
    for (t, kind) in [
        InstrumentKind::Analog,
        InstrumentKind::Wavetable,
        InstrumentKind::Sampler,
        InstrumentKind::Chorda,
    ]
    .into_iter()
    .enumerate()
    {
        let mut tr = p.make_track(format!("{kind:?}"));
        tr.instrument = InstrumentSpec::Native(NativeSpec::new(kind));
        let mut clip = p.make_clip("chords", Ticks::ZERO, Ticks::beats(8));
        for bar in 0..4i64 {
            for k in 0..8u8 {
                let len = Ticks::beats(1 + (k as i64 % 2));
                let note = p.make_note(Ticks::beats(bar * 2), len, 40 + t as u8 * 5 + k * 4, 90);
                clip.notes.push(note);
            }
        }
        tr.clips.push(clip);
        p.tracks.push(tr);
    }
    let mut rig = Rig::with(Some(Workers::parallel(3)));
    let snap = Snapshot::compile(&p, 1);
    // Chorda's keyboard designed before its unit is made (a unit never waits for it): a new
    // Chorda's (model 2's own since `DSP_VERSION` 7).
    cantus_engine::inst::chorda::ensure(cantus_engine::inst::chorda::reference(), 48_000.0);
    for unit in cantus_engine::inst::units_for(&snap, 48_000.0, |_, _| false) {
        rig.tx.push(EngineMessage::AddInstrument(unit)).unwrap();
    }
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("warm", 20);
    rig.allocations.clear();
    rig.play("chords", 300);
    let s = *rig.p.stats();
    assert!(
        s.voice_jobs_helped > 0,
        "no worker rendered a voice ({} forks)",
        s.voice_forks
    );
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "forked voices allocated or freed: {:?} (the first: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

fn audio_thread_scenario(workers: Option<Workers>) {
    let mut p = demo_project();
    p.tempo_bpm = 120.0;
    p.metronome = true;
    let s0 = p.tracks[0].strip.unwrap();
    let s1 = p.tracks[1].strip.unwrap();
    let eq = p.make_effect(EffectKind::Eq);
    let eq_id = eq.id;
    p.strip_mut(s0).unwrap().effects.push(eq);
    let mut gate = p.make_effect(EffectKind::Gate);
    gate.spec.set("trig", 1.0).unwrap();
    gate.spec.set("look", 5.0).unwrap();
    gate.midi_from = Some(p.tracks[0].id);
    p.strip_mut(s1).unwrap().effects.push(gate);
    // Aula (ADR 0112): a new response asked for through its mailbox (the event carries a
    // handle, ADR 0107's 64 B), built off the audio thread, swapped in, the old handed back.
    let mut aula = p.make_effect(EffectKind::Aula);
    aula.spec.set("mix", 0.3).unwrap();
    let aula_id = aula.id;
    p.strip_mut(s1).unwrap().effects.push(aula);
    let mut rig = Rig::with(workers);
    rig.snapshot(&p);
    rig.tx
        .push(EngineMessage::SetCapture(CaptureTarget::Strip(s1)))
        .unwrap();
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("start", 20);

    let set = |p: &mut Project, k: &str, v: f32| {
        let e = p.strip_mut(s0).unwrap().effect_mut(eq_id).unwrap();
        e.spec.set(k, v).unwrap();
    };
    // Linear phase at Medium: asked for, delivered, switched.
    set(&mut p, "b0.used", 1.0);
    set(&mut p, "b0.gain", 4.0);
    set(&mut p, "mode", 2.0);
    set(&mut p, "lp_res", 1.0);
    rig.snapshot(&p);
    rig.play("linear Medium", 40);
    assert_eq!(
        rig.p.stats().latency_samples as usize,
        latency_of(Mode::LinearPhase, Resolution::Medium, 48_000.0),
        "the EQ switched: its strip is now the slowest path"
    );
    // Very High: larger buffers; the Medium ones go back as garbage.
    set(&mut p, "lp_res", 3.0);
    rig.snapshot(&p);
    rig.play("linear Very High", 80);
    assert_eq!(
        rig.p.stats().latency_samples as usize,
        latency_of(Mode::LinearPhase, Resolution::VeryHigh, 48_000.0)
    );
    // Aula's response and shape changed: asked for (twice, the second before the first
    // arrives), delivered, swapped.
    for (k, v) in [("ir", 3.0), ("decay", 0.6)] {
        let e = p.strip_mut(s1).unwrap().effect_mut(aula_id).unwrap();
        e.spec.set(k, v).unwrap();
        rig.snapshot(&p);
        rig.play("aula: a new response", 10);
    }
    // Soft bypass, the chain switch, back to Medium (it fits), back to zero latency.
    p.strip_mut(s0).unwrap().effect_mut(eq_id).unwrap().bypass = true;
    rig.snapshot(&p);
    rig.play("soft bypass", 10);
    p.strip_mut(s0).unwrap().fx_enabled = false;
    rig.snapshot(&p);
    rig.play("chain off", 10);
    p.strip_mut(s0).unwrap().fx_enabled = true;
    p.strip_mut(s0).unwrap().effect_mut(eq_id).unwrap().bypass = false;
    set(&mut p, "lp_res", 1.0);
    rig.snapshot(&p);
    rig.play("Medium again", 10);
    set(&mut p, "mode", 0.0);
    rig.snapshot(&p);
    rig.play("zero latency", 10);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(1))).unwrap();
    rig.play("seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

/// The master's chain (ADR 0026) on the audio thread: a limiter and an EQ that switches to
/// linear phase (memory asked for and delivered), a compressor keyed from a strip, soft
/// bypass, the chain switch, an insert taken out (its unit handed back), the master take.
/// Not one allocation while processing.
#[test]
fn the_master_chain_never_allocates() {
    let mut p = demo_project();
    p.tempo_bpm = 120.0;
    p.metronome = true;
    let key = p.tracks[1].strip.unwrap();
    let lim = p.make_effect(EffectKind::Limiter);
    let lim_id = lim.id;
    let eq = p.make_effect(EffectKind::Eq);
    let eq_id = eq.id;
    let mut comp = p.make_effect(EffectKind::Compressor);
    comp.sidechain = Some(key);
    comp.mix = 0.5;
    p.master.effects = vec![eq, comp, lim];
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx
        .push(EngineMessage::SetCapture(CaptureTarget::Master))
        .unwrap();
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("master start", 20);
    let set = |p: &mut Project, k: &str, v: f32| {
        let e = p.effect_mut(StripId::MASTER, eq_id).unwrap();
        e.spec.set(k, v).unwrap();
    };
    set(&mut p, "b0.used", 1.0);
    set(&mut p, "b0.gain", 3.0);
    set(&mut p, "mode", 2.0);
    set(&mut p, "lp_res", 1.0);
    rig.snapshot(&p);
    rig.play("master linear phase", 40);
    let latency = rig.p.stats().latency_samples as usize;
    assert!(
        latency >= latency_of(Mode::LinearPhase, Resolution::Medium, 48_000.0),
        "the master's EQ in linear phase is in the output's latency: {latency}"
    );
    p.effect_mut(StripId::MASTER, eq_id).unwrap().bypass = true;
    rig.snapshot(&p);
    rig.play("master soft bypass", 10);
    assert_eq!(rig.p.stats().latency_samples as usize, latency);
    p.master.fx_enabled = false;
    rig.snapshot(&p);
    rig.play("master chain off", 10);
    p.master.fx_enabled = true;
    p.master.effects.retain(|e| e.id != lim_id);
    rig.snapshot(&p);
    rig.play("master insert removed", 10);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(1))).unwrap();
    rig.play("master seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("master stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

// r34:listen — a range render's checkpoint (ADR 0083).
/// A processor copied between two blocks (`Processor::fork`, a range render's checkpoint)
/// plays on without allocating: every vector it pushes into kept its room.
#[test]
fn a_forked_processor_never_allocates() {
    let mut p = demo_project();
    let lim = p.make_effect(EffectKind::Limiter);
    p.master.effects = vec![lim];
    add_effect(&mut p, EffectKind::Delay);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("before the fork", 40);
    let (fork, tx, rx) = rig.p.fork(64, 4_096).expect("a native project copies");
    rig.p = fork;
    rig.tx = tx;
    rig.rx = rx;
    rig.play("the fork", 60);
    // A pre-roll's whole-sample start (review 2), on the audio thread as a seek is.
    rig.tx.push(EngineMessage::SeekFrac(1_234.5)).unwrap();
    rig.play("the fork, a fractional seek", 20);
    rig.snapshot(&p);
    rig.play("the fork, a snapshot installed", 20);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the copy allocated or freed: {:?}",
        rig.allocations
    );
}

/// Automation (ADR 0027) on the audio thread: a fader ride and a pan sweep ramping, an
/// EQ's band gain and Firmus's cutoff configured at control points, the master's width;
/// a new snapshot (and runtime) mid-play, a seek, a stop. Not one allocation.
#[test]
fn automation_never_allocates() {
    let mut p = demo_project();
    p.tempo_bpm = 120.0;
    let s0 = p.tracks[0].strip.unwrap();
    let mut eq = p.make_effect(EffectKind::Eq);
    eq.spec.set("b0.used", 1.0).unwrap();
    let eq_id = eq.id;
    p.strip_mut(s0).unwrap().effects.push(eq);
    let lead = p.tracks[0].id;
    let ramp = |a: f32, b: f32| {
        vec![
            AutoPoint::new(Ticks::ZERO, a),
            AutoPoint::new(Ticks::beats(4), b),
        ]
    };
    let targets = [
        AutoTarget::StripGain(s0),
        AutoTarget::StripPan(s0),
        AutoTarget::Effect {
            effect: eq_id,
            key: "b0.gain".into(),
        },
        AutoTarget::Firmus {
            track: lead,
            param: FirmusParam::Cutoff,
        },
        AutoTarget::MasterWidth,
        AutoTarget::TrackGain(lead),
    ];
    for t in targets {
        let c = p.make_automation_clip("a", t, Ticks::ZERO, Ticks::beats(8), ramp(0.2, 0.9));
        p.tracks[0].clips.push(c);
    }
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("automation start", 30);
    p.tracks[0]
        .clips
        .last_mut()
        .unwrap()
        .automation
        .as_mut()
        .unwrap()
        .points[1]
        .value = 0.1;
    rig.snapshot(&p);
    rig.play("automation new snapshot", 30);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(2))).unwrap();
    rig.play("automation seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("automation stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

/// fx/final — the snap at a jump (`EffectUnit::snap`): every native effect kind on the
/// lead's strip, eight at a time, a lane on its first continuous parameter; played from the
/// start, sought while playing, around a loop's wrap and played from stop again — every
/// jump snaps what the lanes drive. Not one allocation.
#[test]
fn the_snap_at_a_jump_never_allocates() {
    let kinds: Vec<EffectKind> = EffectKind::ALL
        .into_iter()
        .filter(|k| !matches!(k, EffectKind::Board | EffectKind::External))
        .collect();
    for group in kinds.chunks(8) {
        let mut p = demo_project();
        p.tempo_bpm = 120.0;
        p.loop_region = Some(LoopRegion {
            start: Ticks::beats(1),
            end: Ticks::beats(3),
        });
        p.loop_enabled = true;
        let s0 = p.tracks[0].strip.unwrap();
        for &kind in group {
            let slot = p.make_effect(kind);
            let id = slot.id;
            p.strip_mut(s0).unwrap().effects.push(slot);
            let Some(info) = kind.params().iter().find(|i| !i.stepped) else {
                continue;
            };
            let target = AutoTarget::Effect {
                effect: id,
                key: info.key.into(),
            };
            let points = vec![
                AutoPoint::new(Ticks::ZERO, 0.2),
                AutoPoint::new(Ticks::beats(4), 0.9),
            ];
            let c = p.make_automation_clip("a", target, Ticks::ZERO, Ticks::beats(8), points);
            p.tracks[0].clips.push(c);
        }
        let mut rig = Rig::new();
        rig.snapshot(&p);
        rig.play("snap: settle", 4);
        rig.tx.push(EngineMessage::Play).unwrap();
        rig.play("snap: play from the start", 30);
        rig.tx.push(EngineMessage::Seek(Ticks::beats(2))).unwrap();
        rig.play("snap: a seek, then the loop's wraps", 120);
        rig.tx.push(EngineMessage::Stop).unwrap();
        rig.play("snap: stop", 4);
        rig.tx.push(EngineMessage::Play).unwrap();
        rig.play("snap: play from stop", 10);
        assert!(
            rig.allocations.iter().all(|(_, n)| *n == 0),
            "{group:?}: the audio thread allocated or freed: {:?} (the first of the last              phase: {} B)",
            rig.allocations,
            FIRST.with(|f| f.get())
        );
    }
}

/// r36:mix - VCAs (ADR 0093): a ridden VCA over two members, one with a fader ride of its
/// own, and a cue's holds, through a new snapshot, a seek and a stop. Not one allocation.
#[test]
fn vcas_and_cues_never_allocate() {
    use cantus_core::mix_snap::{capture, MixCue, MixCueId, MixSnapId, MixSnapshot};
    let mut p = demo_project();
    let mut v = p.make_strip("VCA");
    v.kind = cantus_core::vca::StripKind::Vca;
    let vca = v.id;
    p.strips.push(v);
    let (s0, s1) = (p.tracks[0].strip.unwrap(), p.tracks[1].strip.unwrap());
    p.strip_mut(s0).unwrap().vcas.push(vca);
    p.strip_mut(s1).unwrap().vcas.push(vca);
    let ramp = |a: f32, b: f32| {
        vec![
            AutoPoint::new(Ticks::ZERO, a),
            AutoPoint::new(Ticks::beats(4), b),
        ]
    };
    for t in [AutoTarget::StripGain(vca), AutoTarget::StripGain(s0)] {
        let c = p.make_automation_clip("a", t, Ticks::ZERO, Ticks::beats(8), ramp(0.2, 0.9));
        p.tracks[0].clips.push(c);
    }
    let mut state = capture(&p, &[], true);
    // Switches too (review 1, item 5): a mute, a polarity, the master's polarity.
    if let Some(s) = state.strips.iter_mut().find(|x| x.id == s1) {
        s.muted = true;
        s.phase_invert = true;
    }
    if let Some(m) = state.master.as_mut() {
        m.phase_invert = true;
    }
    let sid = MixSnapId(p.alloc_id());
    p.mix.snapshots.push(MixSnapshot {
        id: sid,
        name: "x".into(),
        state,
    });
    let cue = MixCueId(p.alloc_id());
    p.mix.cues.push(MixCue {
        id: cue,
        at: Ticks::beats(2),
        snapshot: sid,
        scope: vec![],
    });
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("vca start", 30);
    p.strip_mut(vca).unwrap().gain_db = -4.0;
    rig.snapshot(&p);
    rig.play("vca new snapshot", 30);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(3))).unwrap();
    rig.play("vca seek", 10);
    // Back before the cue (its switches undone at once), and across it again.
    rig.tx.push(EngineMessage::Seek(Ticks::beats(1))).unwrap();
    rig.play("vca seek back", 60);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("vca stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?}",
        rig.allocations
    );
}

/// Modulators (ADR 0057) on the audio thread: every kind at once — an LFO on an EQ band,
/// steps on a fader, a random source on a pan, an envelope from notes (sequenced and live)
/// on Firmus's cutoff, a follower on the master's width, one nested into another's
/// amount — through a new snapshot (state carried over), live notes, a seek, a stop (the
/// modulators run on, stopped) and a new start. Not one allocation.
#[test]
fn modulators_never_allocate() {
    use cantus_core::modulator::*;
    let mut p = demo_project();
    p.tempo_bpm = 120.0;
    let s0 = p.tracks[0].strip.unwrap();
    let mut eq = p.make_effect(EffectKind::Eq);
    eq.spec.set("b0.used", 1.0).unwrap();
    let eq_id = eq.id;
    p.strip_mut(s0).unwrap().effects.push(eq);
    let lead = p.tracks[0].id;
    let routes = [
        (
            ModKind::Lfo,
            AutoTarget::Effect {
                effect: eq_id,
                key: "b0.gain".into(),
            },
        ),
        (ModKind::Step, AutoTarget::StripGain(s0)),
        (ModKind::Random, AutoTarget::StripPan(s0)),
        (
            ModKind::Envelope,
            AutoTarget::Firmus {
                track: lead,
                param: FirmusParam::Cutoff,
            },
        ),
        (ModKind::Follower, AutoTarget::MasterWidth),
    ];
    let mut first = None;
    for (kind, target) in routes {
        let mut m = Modulator::new(ModulatorId(p.alloc_id()), kind);
        m.routes.push(ModRoute { target, depth: 0.3 });
        first.get_or_insert(m.id);
        p.tracks[0].modulators.push(m);
    }
    let mut nest = Modulator::new(ModulatorId(p.alloc_id()), ModKind::Lfo);
    nest.routes.push(ModRoute {
        target: AutoTarget::ModAmount(first.unwrap()),
        depth: -0.5,
    });
    p.master.modulators.push(nest);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("modulators start", 30);
    p.tracks[0].modulators[0].routes[0].depth = -0.7;
    rig.snapshot(&p);
    rig.play("modulators new snapshot", 30);
    rig.tx
        .push(EngineMessage::NoteOn {
            track: lead,
            pitch: 64,
            velocity: 100,
        })
        .unwrap();
    rig.play("modulators live note", 10);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(2))).unwrap();
    rig.play("modulators seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("modulators stopped", 20);
    rig.tx
        .push(EngineMessage::NoteOff {
            track: lead,
            pitch: 64,
        })
        .unwrap();
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("modulators play again", 10);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

/// Pre-fader sends (round 25) on the audio thread: undelayed and through compensation
/// lines, from a fader under automation (the pre pair kept apart from the ramped one), a
/// tap switched mid-play, the source muted and unmuted. Not one allocation.
#[test]
fn pre_fader_sends_never_allocate() {
    let mut p = demo_project();
    p.tempo_bpm = 120.0;
    let (lead, bass) = (p.tracks[0].strip.unwrap(), p.tracks[1].strip.unwrap());
    let (aux, bus) = (p.strips[3].id, p.strips[4].id);
    let lim = p.make_effect(EffectKind::Limiter);
    p.strip_mut(bus).unwrap().effects.push(lim);
    p.strip_mut(bass).unwrap().output = Some(bus);
    let pre = |to: StripId, level: f32| Send {
        to,
        level,
        enabled: true,
        tap: SendTap::Pre,
    };
    p.strip_mut(lead).unwrap().sends = vec![pre(aux, 0.5)];
    p.strip_mut(bass).unwrap().sends = vec![pre(aux, 0.7)];
    for target in [AutoTarget::StripGain(lead), AutoTarget::StripPan(lead)] {
        let points = vec![
            AutoPoint::new(Ticks::ZERO, 0.2),
            AutoPoint::new(Ticks::beats(4), 0.9),
        ];
        let c = p.make_automation_clip("a", target, Ticks::ZERO, Ticks::beats(8), points);
        p.tracks[0].clips.push(c);
    }
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("pre sends start", 30);
    p.strip_mut(lead).unwrap().sends[0].tap = SendTap::Post;
    rig.snapshot(&p);
    rig.play("pre sends: one switched to post", 10);
    p.strip_mut(lead).unwrap().sends[0].tap = SendTap::Pre;
    p.strip_mut(lead).unwrap().muted = true;
    p.strip_mut(bass).unwrap().muted = true;
    rig.snapshot(&p);
    rig.play("pre sends muted", 10);
    p.strip_mut(lead).unwrap().muted = false;
    p.strip_mut(bass).unwrap().muted = false;
    rig.snapshot(&p);
    rig.play("pre sends unmuted", 10);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(1))).unwrap();
    rig.play("pre sends seek", 10);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

/// Streaming from disk (ADR 0050): a piano-like Exemplar whose long samples stream — chords
/// held past the heads, so voices copy blocks from the pool, publish their cursors and, as
/// this rig runs far faster than real time, also meet late blocks and fade — with and
/// without the pool's workers. Not one allocation on the callback or a worker.
#[test]
fn streaming_voices_never_allocate() {
    use cantus_core::inst::sampler::Zone;
    let dir = tempfile::tempdir().unwrap();
    cantus_engine::inst::stream::hub().set_cache_dir(dir.path().join("cache"));
    let mut spec = NativeSpec::new(InstrumentKind::Sampler);
    // The same instrument with its second zone removed: its stream let go while voices
    // play (second review #2).
    let mut first_only = NativeSpec::new(InstrumentKind::Sampler);
    for (n, (lo, hi, root)) in [(0u8, 59u8, 48u8), (60, 127, 72)].iter().enumerate() {
        let path = dir.path().join(format!("s{n}.wav"));
        let w = hound::WavSpec {
            channels: 2,
            sample_rate: 48_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut wr = hound::WavWriter::create(&path, w).unwrap();
        for i in 0..200_000 {
            let v = (math::sin(i as f32 * 0.031 * (n + 1) as f32) * 9_000.0) as i16;
            wr.write_sample(v).unwrap();
            wr.write_sample(-v).unwrap();
        }
        wr.finalize().unwrap();
        let z = Zone::new(Some(path.to_string_lossy().into()), *lo, *hi, *root);
        for (k, v) in z.values_for(n) {
            spec.set(&k, v).unwrap();
            if n == 0 {
                first_only.set(&k, v).unwrap();
            }
        }
        for (k, t) in z.texts_for(n) {
            spec.set_text(&k, Some(t.clone())).unwrap();
            if n == 0 {
                first_only.set_text(&k, Some(t)).unwrap();
            }
        }
    }
    let mut p = Project::new("stream");
    p.tempo_bpm = 120.0;
    let mut tr = p.make_track("Piano");
    tr.instrument = InstrumentSpec::Native(spec);
    let mut clip = p.make_clip("chords", Ticks::ZERO, Ticks::beats(16));
    for bar in 0..4i64 {
        for k in [36u8, 43, 48, 55, 60, 64, 67, 72] {
            let note = p.make_note(Ticks::beats(bar * 4), Ticks::beats(4), k + bar as u8, 90);
            clip.notes.push(note);
        }
    }
    tr.clips.push(clip);
    p.tracks.push(tr);
    for (name, workers) in [("serial", None), ("pool", Some(Workers::parallel(3)))] {
        let mut rig = Rig::with(workers);
        let mut cache = SampleCache::new();
        cache.set_streaming(true);
        let mut snap = Snapshot::compile(&p, 1);
        assert!(cache.attach(&mut snap).is_empty());
        assert!(
            cantus_engine::inst::stream::lookup(snap.tracks[0].assets[0].1.as_ref().unwrap())
                .is_some(),
            "streamed"
        );
        for unit in cantus_engine::inst::units_for(&snap, 48_000.0, |_, _| false) {
            rig.tx.push(EngineMessage::AddInstrument(unit)).unwrap();
        }
        let snap = Arc::new(snap);
        rig.tx
            .push(EngineMessage::Automation(AutomationRuntime::build(&snap)))
            .unwrap();
        rig.tx.push(EngineMessage::SetSnapshot(snap)).unwrap();
        rig.tx.push(EngineMessage::Play).unwrap();
        rig.play("warm", 4);
        rig.allocations.clear();
        rig.play("streaming", 700);
        // A voice wakes the reader only when it needs it sooner than the reader's next look
        // (a non-blocking system call on the audio thread, counted: ADR 0050 §4); ordinary
        // playback like this makes none (inst_stream's `ordinary_playback_wakes_the_reader_
        // not_once` holds that), so here only the bound: at most one per voice per callback.
        let wakes = rig.p.stats().stream_wakes;
        assert!(wakes <= 32 * 704, "wakes bounded ({name}): {wakes}");
        // The second zone removed while its voices play: the zone's source and the ended
        // voices' playheads let go of its stream on the audio thread — never the last
        // holder (the hub's entry and the sample cache's head are), so never a free.
        let mut q = p.clone();
        q.tracks[0].instrument = InstrumentSpec::Native(first_only.clone());
        let mut fewer = Snapshot::compile(&q, 2);
        assert!(cache.attach(&mut fewer).is_empty());
        let fewer = Arc::new(fewer);
        rig.tx
            .push(EngineMessage::Automation(AutomationRuntime::build(&fewer)))
            .unwrap();
        rig.tx.push(EngineMessage::SetSnapshot(fewer)).unwrap();
        rig.play("letting go", 300);
        assert!(
            rig.allocations.iter().all(|(_, n)| *n == 0),
            "streaming allocated or freed ({name}): {:?} (the first: {} B)",
            rig.allocations,
            FIRST.with(|f| f.get())
        );
    }
}

/// The tempo map (ADR 0060) on the audio thread: a ramp, a step and metre changes played
/// through — passes cut at the steps, the click counted through the metres, a synced
/// tremolo and automation following, a loop over the tempo change wrapping — then the map
/// edited while it plays (the transport re-anchors and lets go of the old map, which the
/// old snapshot still holds), a seek before the song (the count-in), a stop. Serially and
/// with the pool. Not one allocation, not one free.
#[test]
fn a_tempo_map_never_allocates() {
    use cantus_core::tempo::{MetreChange, TempoPoint};
    for workers in [None, Some(Workers::parallel(3))] {
        let mut p = demo_project();
        p.tempo_bpm = 90.0;
        let pt = |beats: i64, bpm: f64, ramp: bool| TempoPoint {
            tick: Ticks::beats(beats),
            bpm,
            ramp,
        };
        p.tempo_points = vec![pt(0, 90.0, true), pt(4, 140.0, false), pt(6, 100.0, false)];
        p.metre_changes = vec![
            MetreChange {
                tick: Ticks::ZERO,
                signature: TimeSignature::new(4, 4),
            },
            MetreChange {
                tick: Ticks::beats(4),
                signature: TimeSignature::new(7, 8),
            },
        ];
        p.metronome = true;
        p.loop_region = Some(LoopRegion {
            start: Ticks::beats(2),
            end: Ticks::beats(7),
        });
        p.loop_enabled = true;
        let s0 = p.tracks[0].strip.unwrap();
        let trem = p.make_effect(EffectKind::Tremolo);
        p.strip_mut(s0).unwrap().effects.push(trem);
        let points = vec![
            AutoPoint::new(Ticks::ZERO, 0.2),
            AutoPoint::new(Ticks::beats(6), 0.9),
        ];
        let c = p.make_automation_clip(
            "a",
            AutoTarget::StripGain(s0),
            Ticks::ZERO,
            Ticks::beats(8),
            points,
        );
        p.tracks[0].clips.push(c);
        let mut rig = Rig::with(workers);
        rig.snapshot(&p);
        rig.tx.push(EngineMessage::Play).unwrap();
        rig.play("tempo map: the ramp, the loop", 400);
        p.tempo_points[1].bpm = 150.0;
        rig.snapshot(&p);
        rig.play("tempo map: edited while playing", 40);
        rig.tx.push(EngineMessage::Seek(Ticks(-3840))).unwrap();
        rig.play("tempo map: the count-in", 40);
        rig.tx.push(EngineMessage::Stop).unwrap();
        rig.play("tempo map: stopped", 8);
        assert!(
            rig.allocations.iter().all(|(_, n)| *n == 0),
            "the tempo map allocated or freed: {:?} (the first of the last phase: {} B)",
            rig.allocations,
            FIRST.with(|f| f.get())
        );
    }
}

/// Round 51: Tremor's readings while its editor watches it — the phase and the number of
/// its cycle — synced with swing and a start phase: around a loop's wrap, through a seek
/// before the start, stopped. Not one allocation.
#[test]
fn tremors_readings_never_allocate() {
    let mut p = demo_project();
    p.tempo_bpm = 120.0;
    p.loop_region = Some(LoopRegion {
        start: Ticks::beats(1),
        end: Ticks::beats(3),
    });
    p.loop_enabled = true;
    let s0 = p.tracks[0].strip.unwrap();
    let mut trem = p.make_effect(EffectKind::Tremolo);
    for (key, v) in [
        ("depth", 0.8),
        ("sync", 1.0),
        ("div", 11.0),
        ("swing", 0.4),
        ("offset", 200.0),
    ] {
        trem.spec.set(key, v).unwrap();
    }
    let id = trem.id;
    p.strip_mut(s0).unwrap().effects.push(trem);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::SetAnalyser(Some(id))).unwrap();
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("tremor: watched, around the loop", 200);
    rig.tx.push(EngineMessage::Seek(Ticks(-3840))).unwrap();
    rig.play("tremor: the count-in", 40);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("tremor: stopped", 8);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "Tremor's readings allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

impl Rig {
    /// Send a snapshot made elsewhere (frozen renders attached by an `EngineHandle`).
    fn send(&mut self, snap: Arc<Snapshot>) {
        for slot in snap.effect_slots() {
            if self.known.insert(slot.id) {
                let unit = Box::new(EffectUnit::new(slot, 48_000.0));
                self.tx.push(EngineMessage::AddEffect(unit)).unwrap();
            }
        }
        self.tx
            .push(EngineMessage::Automation(AutomationRuntime::build(&snap)))
            .unwrap();
        self.tx.push(EngineMessage::SetSnapshot(snap)).unwrap();
    }
}

/// Frozen playback (round 29, ADR 0064) on the audio thread and the pool: a frozen strip
/// and a frozen track streaming their renders from disk, their regions resting; a seek, a
/// loop (its start kept ready), an unfreeze (the chain back, the render let go — never the
/// last holder: the old snapshot still is), a freeze again, a stop. Not one allocation, not
/// one free.
#[test]
fn frozen_playback_never_allocates() {
    use cantus_core::freeze::{self, FreezeTarget};
    let dir = tempfile::tempdir().unwrap();
    let mut p = demo_project();
    let mut delay = p.make_effect(EffectKind::Delay);
    delay.spec.set("feedback", 0.6).unwrap();
    let s0 = p.tracks[0].strip.unwrap();
    p.strip_mut(s0).unwrap().effects.push(delay);
    // Keyed from the bass's strip: a desk solo of it thaws it (review 3).
    let s1 = p.tracks[1].strip.unwrap();
    let mut comp = p.make_effect(EffectKind::Compressor);
    comp.sidechain = Some(s1);
    p.strip_mut(s0).unwrap().effects.push(comp);
    let (mut h, _) = EngineHandle::manual(48_000.0);
    h.frozen.set_app_dir(dir.path().to_path_buf());
    let bass = p.tracks[1].id;
    for target in [FreezeTarget::Strip(s0), FreezeTarget::Track(bass)] {
        let job = cantus_engine::freeze::render::prepare(&mut h, &p, target).unwrap();
        job.run(Vec::new(), Vec::new(), &RenderProgress::default())
            .unwrap();
        h.frozen.forget_missing();
        freeze::freeze_commands(&p, target)
            .unwrap()
            .apply(&mut p)
            .unwrap();
    }
    let frozen = h.compile(&p, 1);
    assert!(frozen
        .strips
        .iter()
        .any(|s| s.frozen.as_ref().is_some_and(|f| f.plays())));
    assert!(frozen
        .tracks
        .iter()
        .any(|t| t.frozen.as_ref().is_some_and(|f| f.plays())));
    let mut live = p.clone();
    freeze::thaw(&mut live);
    // The review-3 states, compiled here, off the audio thread: the strip silenced by a
    // solo elsewhere, played live under its own (its render kept at the playhead), the
    // bass running for its notes only and resting with its render, a track's kept delay.
    let mut silenced = p.clone();
    silenced.strips[3].soloed = true;
    let silenced = h.compile(&silenced, 3);
    let mut solo = p.clone();
    solo.strip_mut(s0).unwrap().soloed = true;
    let parked = h.compile(&solo, 4);
    assert!(parked
        .strips
        .iter()
        .any(|s| s.frozen.as_ref().is_some_and(|f| f.live)));
    let mut notes = (*frozen).clone();
    notes.tracks[1].notes_only = true;
    let notes = Arc::new(notes);
    let mut rests = (*frozen).clone();
    rests.tracks[1].rest = true;
    let rests = Arc::new(rests);
    let mut late = p.clone();
    freeze::thaw(&mut late);
    late.tracks[0].lateness = Some(Lateness {
        frames: 3_000,
        rate: 48_000,
    });
    let late = h.compile(&late, 5);
    let live = h.compile(&live, 2);
    for (name, workers) in [("serial", None), ("pool", Some(Workers::parallel(3)))] {
        let mut rig = Rig::with(workers);
        rig.send(frozen.clone());
        rig.tx.push(EngineMessage::Play).unwrap();
        rig.play("warm", 4);
        rig.allocations.clear();
        rig.play("frozen", 200);
        rig.tx.push(EngineMessage::Seek(Ticks::beats(2))).unwrap();
        rig.play("seek", 40);
        let mut looped = (*frozen).clone();
        looped.loop_region = Some(LoopRegion {
            start: Ticks::beats(1),
            end: Ticks::beats(3),
        });
        rig.send(Arc::new(looped));
        rig.play("loop", 200);
        rig.send(live.clone());
        rig.play("unfrozen", 40);
        rig.send(frozen.clone());
        rig.play("frozen again", 40);
        // Review 3: Render, Silenced, Live (parked) and back, while playing.
        for _ in 0..2 {
            rig.send(silenced.clone());
            rig.play("silenced", 20);
            rig.send(parked.clone());
            rig.play("live, render kept", 20);
            rig.send(frozen.clone());
            rig.play("render again", 20);
        }
        rig.send(notes.clone());
        rig.play("notes only", 20);
        rig.send(rests.clone());
        rig.play("rests with its render", 20);
        rig.send(frozen.clone());
        rig.play("frozen once more", 20);
        rig.send(late.clone());
        rig.play("a kept delay", 40);
        rig.tx.push(EngineMessage::Stop).unwrap();
        rig.play("stop", 10);
        assert!(
            rig.allocations.iter().all(|(_, n)| *n == 0),
            "frozen playback allocated or freed ({name}): {:?} (the first: {} B)",
            rig.allocations,
            FIRST.with(|f| f.get())
        );
    }
}

/// Low-latency monitoring (round 29, ADR 0064 §4) on the audio thread and the pool: an
/// armed track monitored through a strip with a latent insert while another strip and
/// the master have theirs — the mode switched on (the path re-planned, the inserts over
/// the limit bypassed hard, their lines given back), played, recording started and
/// stopped, switched off and on again. Not one allocation, not one free.
#[test]
fn low_latency_monitoring_never_allocates() {
    let mut p = demo_project();
    let s0 = p.tracks[0].strip.unwrap();
    let s1 = p.tracks[1].strip.unwrap();
    let mut input = TrackInput::mono(0);
    input.monitor = MonitorMode::Auto;
    p.tracks[0].input = Some(input);
    p.tracks[0].armed = true;
    for s in [s0, s1] {
        let eq = eq_slot(&mut p, &[("mode", 2.0), ("b0.used", 1.0), ("b0.gain", 3.0)]);
        p.strip_mut(s).unwrap().effects.push(eq);
        // Ten to a chain: every one it turns off is named, past the eight it kept once.
        while p.strip(s).unwrap().effects.len() < 10 {
            let mut lim = p.make_effect(EffectKind::Limiter);
            lim.spec.set("look", 5.0).unwrap();
            p.strip_mut(s).unwrap().effects.push(lim);
        }
    }
    let mut lim = p.make_effect(EffectKind::Limiter);
    lim.spec.set("look", 5.0).unwrap();
    p.master.effects.push(lim);
    let mut without_eq = p.clone();
    without_eq.strip_mut(s1).unwrap().effects.clear();
    let rec_track = p.tracks[0].id;
    for (name, workers) in [("serial", None), ("pool", Some(Workers::parallel(3)))] {
        // The take's ring, made here (it would be the writer's).
        let (rec_ring, _rec_reader) = rtrb::RingBuffer::<f32>::new(48_000 * 4);
        let mut rig = Rig::with(workers);
        rig.snapshot(&p);
        rig.tx.push(EngineMessage::Play).unwrap();
        rig.play("warm", 20);
        rig.allocations.clear();
        rig.tx
            .push(EngineMessage::SetLowLatency(Some(144)))
            .unwrap();
        rig.play("low latency on", 40);
        rig.tx.push(EngineMessage::SetRecording(true)).unwrap();
        rig.play("recording", 40);
        // Review 3: the heard latency moved while a pass records (the mode switched, a
        // latent insert gone and back), the take moved a round trip later — into rings.
        rig.tx
            .push(EngineMessage::AttachRecorder(Box::new(RecordRings {
                tracks: vec![cantus_engine::recorder::TrackRing::new(
                    rec_track, 1, rec_ring,
                )],
            })))
            .unwrap();
        rig.tx.push(EngineMessage::SetDeviceRoundTrip(600)).unwrap();
        rig.play("recording into rings", 20);
        rig.tx.push(EngineMessage::SetLowLatency(None)).unwrap();
        rig.play("mode off while recording", 20);
        rig.tx
            .push(EngineMessage::SetLowLatency(Some(144)))
            .unwrap();
        rig.play("mode on while recording", 20);
        rig.snapshot(&without_eq);
        rig.play("a latent insert gone while recording", 20);
        rig.snapshot(&p);
        rig.play("and back", 20);
        rig.tx.push(EngineMessage::SetRecording(false)).unwrap();
        rig.tx.push(EngineMessage::SetLowLatency(None)).unwrap();
        rig.play("off", 40);
        rig.tx
            .push(EngineMessage::SetLowLatency(Some(144)))
            .unwrap();
        rig.play("on again", 40);
        rig.tx.push(EngineMessage::Stop).unwrap();
        rig.play("stop", 10);
        assert!(
            rig.allocations.iter().all(|(_, n)| *n == 0),
            "low-latency monitoring allocated or freed ({name}): {:?} (the first: {} B)",
            rig.allocations,
            FIRST.with(|f| f.get())
        );
    }
}

/// Round 29 (ADR 0062): what live MIDI now routes that it used to drop — channel
/// pressure, key pressure on a held key, program changes — on a native instrument whose
/// unit reads pressure, while it plays: not one allocation.
#[test]
fn live_pressure_and_program_changes_never_allocate() {
    let mut p = Project::new("live");
    let mut tr = p.make_track("Wave");
    tr.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Wavetable));
    let track = tr.id;
    p.tracks.push(tr);
    let mut rig = Rig::new();
    let snap = Snapshot::compile(&p, 1);
    for unit in cantus_engine::inst::units_for(&snap, 48_000.0, |_, _| false) {
        rig.tx.push(EngineMessage::AddInstrument(unit)).unwrap();
    }
    rig.snapshot(&p);
    rig.tx
        .push(EngineMessage::SetLiveTrack(Some(track)))
        .unwrap();
    rig.play("warm", 4);
    rig.allocations.clear();
    let ev = |status: u8, data1: u8, data2: u8| {
        EngineMessage::Midi(cantus_engine::MidiEvent {
            status,
            data1,
            data2,
        })
    };
    for i in 0..40u8 {
        rig.tx.push(ev(0x90, 48 + i % 12, 100)).unwrap();
        rig.tx.push(ev(0xD0, i * 3, 0)).unwrap();
        rig.tx.push(ev(0xA0, 48 + i % 12, i * 2)).unwrap();
        rig.tx.push(ev(0xC0, i % 8, 0)).unwrap();
        rig.play("live pressure and programs", 1);
        rig.tx.push(ev(0x80, 48 + i % 12, 0)).unwrap();
    }
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "live MIDI allocated: {:?}",
        rig.allocations
    );
}

/// r45:roll-views (ADR 0172) — the live key-switch zone and pedal on the audio thread: the
/// zone's keys latch (and never sound), the pedal holds its technique, the played notes reach
/// Exemplar's pluck with them, while it plays and records: not one allocation.
#[test]
fn the_live_zone_never_allocates() {
    use cantus_core::notation::{LiveKey, LivePedal, LiveTech};
    let mut p = Project::new("zone");
    let mut tr = p.make_track("Guitar");
    let mut spec = NativeSpec::new(InstrumentKind::Sampler);
    spec.params.insert("z0.gen".into(), 7.0);
    tr.instrument = InstrumentSpec::Native(spec);
    tr.score.live = Some(LiveTech {
        keys: vec![
            LiveKey {
                key: 24,
                tech: None,
            },
            LiveKey {
                key: 25,
                tech: Some("palm_mute".into()),
            },
            LiveKey {
                key: 26,
                tech: Some("dead_note".into()),
            },
        ],
        pedal: Some(LivePedal {
            cc: 64,
            tech: "harmonic".into(),
        }),
    });
    let track = tr.id;
    p.tracks.push(tr);
    let mut rig = Rig::new();
    let snap = Snapshot::compile(&p, 1);
    for unit in cantus_engine::inst::units_for(&snap, 48_000.0, |_, _| false) {
        rig.tx.push(EngineMessage::AddInstrument(unit)).unwrap();
    }
    rig.snapshot(&p);
    rig.tx
        .push(EngineMessage::SetLiveTrack(Some(track)))
        .unwrap();
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("warm", 4);
    rig.allocations.clear();
    let ev = |status: u8, data1: u8, data2: u8| {
        EngineMessage::Midi(cantus_engine::MidiEvent {
            status,
            data1,
            data2,
        })
    };
    for i in 0..40u8 {
        rig.tx.push(ev(0x90, 24 + i % 3, 100)).unwrap();
        rig.tx.push(ev(0x80, 24 + i % 3, 0)).unwrap();
        rig.tx
            .push(ev(0xB0, 64, if i % 2 == 0 { 127 } else { 0 }))
            .unwrap();
        rig.tx.push(ev(0x90, 40 + i % 12, 100)).unwrap();
        rig.play("the live zone", 1);
        rig.tx.push(ev(0x80, 40 + i % 12, 0)).unwrap();
    }
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the live zone allocated: {:?}",
        rig.allocations
    );
} // r45:roll-views

/// r45:fix-engine — review A-H3: a hosted track's technique map, its track removed and its
/// slot taken by another, is never freed on the audio thread (the old snapshot frees it, off
/// this thread); nor is a map changed or removed in place.
#[test]
fn a_technique_map_is_never_freed_on_the_audio_thread() {
    use cantus_core::play_profile::tech;
    use cantus_core::play_profile_map::{TechMap, TechMapEntry, TechOut};
    let map = |value: u8| TechMap {
        entries: vec![TechMapEntry {
            tech: tech::PIZZICATO,
            out: vec![TechOut::Cc { cc: 32, value }],
        }],
        default: vec![TechOut::Cc { cc: 32, value: 0 }],
        ..TechMap::default()
    };
    let mut p = Project::new("maps");
    let plain = p.make_track("Plain");
    p.tracks.push(plain);
    let mut lib = p.make_track("Library");
    lib.instrument =
        InstrumentSpec::External(ExternalPlugin::new(PluginFormat::Clap, "test.lib", "Lib"));
    lib.tech_map = Some(Box::new(map(5)));
    let lib_id = lib.id;
    p.tracks.push(lib);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.play("with the map", 4);
    // Changed in place, then removed in place.
    p.track_mut(lib_id).unwrap().tech_map = Some(Box::new(map(7)));
    rig.snapshot(&p);
    rig.play("the map changed", 4);
    p.track_mut(lib_id).unwrap().tech_map = None;
    rig.snapshot(&p);
    rig.play("the map removed", 4);
    p.track_mut(lib_id).unwrap().tech_map = Some(Box::new(map(9)));
    rig.snapshot(&p);
    rig.play("the map again", 4);
    // Its track removed (the slot keeps nothing), then the slot taken by another.
    p.tracks.retain(|t| t.id != lib_id);
    rig.snapshot(&p);
    rig.play("the track removed", 4);
    let next = p.make_track("Next");
    p.tracks.push(next);
    rig.snapshot(&p);
    rig.play("the slot taken", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "a technique map was freed on the audio thread: {:?}",
        rig.allocations
    );
} // r45:fix-engine

/// Review 1 of ADR 0062, #13: what a MIDI port's callback runs for a mapped message — the
/// filter, the interface's ring, the wake (a flag and an unpark: never egui's lock) — and
/// for a release it must still hand the engine: not one allocation.
#[test]
fn the_midi_callback_never_allocates() {
    use cantus_engine::midi::{route, FilterSet, Heard, MidiTap, PortState};
    let woken = std::sync::Arc::new(std::sync::atomic::AtomicU64::new(0));
    let w = woken.clone();
    let tap = MidiTap::new(Some(std::sync::Arc::new(move || {
        w.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    })));
    let mut set = FilterSet::default();
    set.take(0, None, cantus_core::controller::Control::Cc(74));
    tap.filter().publish(&set);
    let (p, mut engine) = rtrb::RingBuffer::<cantus_engine::MidiEvent>::new(256);
    let sender = cantus_engine::MidiSender::new(p);
    let (mut ui, mut heard) = rtrb::RingBuffer::<Heard>::new(256);
    let mut held = PortState::default();
    let ev = |status: u8, data1: u8, data2: u8| cantus_engine::MidiEvent {
        status,
        data1,
        data2,
    };
    // macOS meets a thread's first message once: GitHub's Mac runner counted one 64-byte
    // block in round 0 alone (the system's first use of the waker's unpark or of a
    // thread-local on this thread; the port's thread, never the audio thread). So there
    // the steady state is what is held to zero: one round first, uncounted.
    if cfg!(target_os = "macos") {
        route(ev(0xB0, 74, 0), 0, &tap, &sender, &mut ui, &mut held);
        route(ev(0x80, 60, 0), 0, &tap, &sender, &mut ui, &mut held);
        while engine.pop().is_ok() {}
        while heard.pop().is_ok() {}
    }
    for i in 0..50u8 {
        let ((), n) = armed_here(|| {
            route(ev(0xB0, 74, i), 0, &tap, &sender, &mut ui, &mut held);
            route(ev(0x90, 60, 100), 0, &tap, &sender, &mut ui, &mut held);
            tap.filter().set_learning(true);
            route(ev(0x80, 60, 0), 0, &tap, &sender, &mut ui, &mut held);
            tap.filter().set_learning(false);
        });
        assert_eq!(
            n,
            0,
            "the callback allocated (round {i}; the first block: {} bytes)",
            FIRST.with(|f| f.get())
        );
        while engine.pop().is_ok() {}
        while heard.pop().is_ok() {}
        tap.rearm();
    }
}

/// Warped playback (round 29's third review, ADR 0061 §12) on the audio thread and the
/// pool: audio clips playing renders the sample cache laid (`zero_at`), forwards and
/// reversed, their data swapped while they play (the crossfade armed, carried by the next
/// install, done), a seek, a loop's wraps and a swap inside the loop, a stop. Not one
/// allocation, not one free.
#[test]
fn warped_playback_never_allocates() {
    use cantus_core::snapshot::FadeFrom;
    let mut p = demo_project();
    let source = AudioSourceId(p.alloc_id());
    p.audio_pool.push(AudioSource {
        id: source,
        name: "take".into(),
        path: "C:/nowhere/take.wav".into(),
        sample_rate: 48_000,
        channels: 1,
        frames: 48_000 * 8,
        sha256: None,
        recorded: false,
    });
    let mut t = p.make_track("Take");
    for (k, reverse) in [(0i64, false), (1, true)] {
        let mut c = p.make_audio_clip("take", source, Ticks::beats(8 * k), Ticks::beats(8));
        c.audio.as_mut().unwrap().reverse = reverse;
        t.clips.push(c);
    }
    p.tracks.push(t);
    let tone = |sign: f32| {
        let frames: Vec<f32> = (0..48_000 * 8)
            .map(|i| sign * 0.3 * math::sin(i as f32 * 0.03))
            .collect();
        Arc::new(SampleData {
            stream: None,
            rate: 48_000,
            channels: 1,
            frames: frames.into(),
        })
    };
    let (a, b) = (tone(1.0), tone(-1.0));
    let snap = |data: &Arc<SampleData>, from: Option<(&Arc<SampleData>, u64)>, looped: bool| {
        let mut s = Snapshot::compile(&p, 1);
        let ti = s.tracks.len() - 1;
        let mut swaps = Vec::new();
        for (ci, c) in s.tracks[ti].audio.iter_mut().enumerate() {
            c.data = Some(data.clone());
            c.zero_at = Some((c.start, 0.0));
            if let Some((d, id)) = from {
                c.fade_from = Some(FadeFrom {
                    data: d.clone(),
                    id: id + ci as u64,
                });
                swaps.push((ti, ci));
            }
        }
        s.swaps = swaps;
        if looped {
            s.loop_region = Some(LoopRegion {
                start: Ticks::beats(8),
                end: Ticks::beats(10),
            });
        }
        Arc::new(s)
    };
    for (name, workers) in [("serial", None), ("pool", Some(Workers::parallel(3)))] {
        let mut rig = Rig::with(workers);
        rig.send(snap(&a, None, false));
        rig.tx.push(EngineMessage::Play).unwrap();
        rig.play("warm", 4);
        rig.allocations.clear();
        rig.play("render", 200);
        rig.send(snap(&b, Some((&a, 1)), false));
        rig.play("swap", 10);
        rig.send(snap(&b, Some((&a, 1)), false));
        rig.play("carried", 10);
        rig.tx.push(EngineMessage::Seek(Ticks::beats(8))).unwrap();
        rig.play("seek to the reversed", 100);
        rig.send(snap(&b, None, true));
        rig.play("loop", 200);
        rig.send(snap(&a, Some((&b, 10)), true));
        rig.play("swap in the loop", 200);
        rig.tx.push(EngineMessage::Stop).unwrap();
        rig.play("stop", 10);
        assert!(
            rig.allocations.iter().all(|(_, n)| *n == 0),
            "warped playback allocated or freed ({name}): {:?} (the first: {} B)",
            rig.allocations,
            FIRST.with(|f| f.get())
        );
    }
}

/// A note clip's controller lanes and its notes' release velocities (ADR 0068) on the audio
/// thread: bend, the mod wheel and pressure fired at their samples through a loop's wraps
/// (each wrap chases), a new snapshot mid-play, a seek (rest, then chase) and a stop (rest).
/// Not one allocation.
#[test]
fn controller_lanes_never_allocate() {
    use cantus_core::clip_lanes::{ClipLane, LaneKind};
    let mut p = demo_project();
    p.tempo_bpm = 140.0;
    let ramp = |a: f32, b: f32| {
        vec![
            AutoPoint::new(Ticks::ZERO, a),
            AutoPoint::new(Ticks::beats(2), b),
        ]
    };
    for t in &mut p.tracks {
        for c in t
            .clips
            .iter_mut()
            .filter(|c| c.audio.is_none() && c.automation.is_none())
        {
            c.lanes = vec![
                ClipLane::new(LaneKind::PitchBend, ramp(0.5, 0.9)),
                ClipLane::new(LaneKind::Cc(1), ramp(0.0, 1.0)),
                ClipLane::new(LaneKind::Pressure, ramp(0.3, 0.6)),
            ];
            for (i, n) in c.notes.iter_mut().enumerate() {
                n.release = 1 + ((i * 37) % 127) as u8;
            }
        }
    }
    p.loop_region = Some(LoopRegion {
        start: Ticks::beats(1),
        end: Ticks::beats(3),
    });
    p.loop_enabled = true;
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("lanes start and wraps", 60);
    p.tracks[0].clips[0].lanes[0].points[1].value = 0.1;
    rig.snapshot(&p);
    rig.play("lanes new snapshot", 20);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(2))).unwrap();
    rig.play("lanes seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("lanes stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

/// Round 31 (ADR 0069): note effects on the audio thread — a chain installed and changed
/// (parameters in place, a stage added: the shape changes and it starts afresh), clip chords
/// into an arpeggio with a scale after it while playing, a loop's wraps, a seek, live keys
/// through it while stopped (the arpeggio on the sample clock), its parameter automated
/// and modulated. Not one allocation while processing.
#[test]
fn note_effects_never_allocate() {
    use cantus_core::automation::AutoPoint;
    use cantus_core::notefx::{ArpMode, NoteEffect, NoteFxId, NoteFxKind, NoteFxType};
    let mut p = Project::new("notefx");
    p.key = Some(Key::new(2, ScaleKind::Minor));
    let mut tr = p.make_track("Lead");
    let track = tr.id;
    let mut c = p.make_clip("chords", Ticks::ZERO, Ticks::beats(8));
    for (i, pitch) in [62u8, 65, 69, 67, 70, 74].into_iter().enumerate() {
        let start = Ticks::beats(4 * (i as i64 / 3));
        c.notes.push(p.make_note(start, Ticks::beats(4), pitch, 90));
    }
    tr.clips.push(c);
    let chord = NoteEffect::new(NoteFxId(p.alloc_id()), NoteFxType::Chord);
    let arp = NoteEffect::new(NoteFxId(p.alloc_id()), NoteFxType::Arp);
    let arp_id = arp.id;
    tr.note_fx = vec![chord, arp];
    p.tracks.push(tr);
    let gate = AutoTarget::NoteFx {
        track,
        effect: arp_id,
        key: "gate".into(),
    };
    let ride = p.make_automation_clip(
        "gate",
        gate.clone(),
        Ticks::ZERO,
        Ticks::beats(8),
        vec![
            AutoPoint::new(Ticks::ZERO, 0.1),
            AutoPoint::new(Ticks::beats(8), 0.9),
        ],
    );
    p.tracks[0].clips.push(ride);
    let mut lfo = Modulator::new(ModulatorId(p.alloc_id()), ModKind::Lfo);
    lfo.routes = vec![ModRoute {
        target: AutoTarget::NoteFx {
            track,
            effect: arp_id,
            key: "octaves".into(),
        },
        depth: 0.5,
    }];
    p.tracks[0].modulators.push(lfo);
    p.loop_region = Some(LoopRegion {
        start: Ticks::ZERO,
        end: Ticks::beats(2),
    });
    p.loop_enabled = true;
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("warm", 4);
    rig.allocations.clear();
    rig.play("an arpeggio of chords, looping", 60);
    // A parameter changed (in place), then a stage added (afresh).
    if let NoteFxKind::Arp(a) = &mut p.tracks[0].note_fx[1].kind {
        a.mode = ArpMode::Random;
    }
    rig.snapshot(&p);
    rig.play("a parameter changed", 8);
    let scale = NoteEffect::new(NoteFxId(p.alloc_id()), NoteFxType::Scale);
    p.tracks[0].note_fx.push(scale);
    rig.snapshot(&p);
    rig.play("a stage added", 8);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(1))).unwrap();
    rig.play("a seek", 8);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("stopped", 2);
    for i in 0..12u8 {
        rig.tx
            .push(EngineMessage::NoteOn {
                track,
                pitch: 50 + i,
                velocity: 100,
            })
            .unwrap();
        rig.play("live keys while stopped", 3);
        rig.tx
            .push(EngineMessage::NoteOff {
                track,
                pitch: 50 + i,
            })
            .unwrap();
    }
    rig.play("stopped, after", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "note effects allocated: {:?}",
        rig.allocations
    );
}

/// Round 31 (ADR 0070): overlap crossfades and clip gain envelopes on the audio thread —
/// two clips crossing over an overlap (one reversed), both with a gain line of several
/// shapes, played through, sought into the overlap and looped across it. Not one
/// allocation, not one free.
#[test]
fn crossfades_and_clip_envelopes_never_allocate() {
    use cantus_core::clip_gain::{GainEnvelope, GainPoint};
    let mut p = demo_project();
    let source = AudioSourceId(p.alloc_id());
    p.audio_pool.push(AudioSource {
        id: source,
        name: "take".into(),
        path: "C:/nowhere/take.wav".into(),
        sample_rate: 48_000,
        channels: 1,
        frames: 48_000 * 16,
        sha256: None,
        recorded: false,
    });
    let mut t = p.make_track("Take");
    for (k, reverse) in [(0i64, false), (1, true)] {
        let mut c = p.make_audio_clip("take", source, Ticks::beats(6 * k), Ticks::beats(8));
        let a = c.audio.as_mut().unwrap();
        a.reverse = reverse;
        a.cross = Some(cantus_core::crossfade::XfadeCurve::SCurve);
        let mut pts: Vec<GainPoint> = (0..32)
            .map(|i| GainPoint::new(Ticks::beats(i) / 4, if i % 2 == 0 { -6.0 } else { 3.0 }))
            .collect();
        pts[3].shape = Shape::SCurve;
        pts[5].shape = Shape::Hold;
        pts[7].tension = 0.6;
        a.gain_env = Some(Box::new(GainEnvelope::new(pts)));
        t.clips.push(c);
    }
    p.tracks.push(t);
    let frames: Vec<f32> = (0..48_000 * 16)
        .map(|i| 0.3 * math::sin(i as f32 * 0.03))
        .collect();
    let data = Arc::new(SampleData {
        stream: None,
        rate: 48_000,
        channels: 1,
        frames: frames.into(),
    });
    let snap = |looped: bool| {
        let mut s = Snapshot::compile(&p, 1);
        for c in s.tracks.last_mut().unwrap().audio.iter_mut() {
            c.data = Some(data.clone());
        }
        if looped {
            s.loop_region = Some(LoopRegion {
                start: Ticks::beats(5),
                end: Ticks::beats(9),
            });
        }
        Arc::new(s)
    };
    for (name, workers) in [("serial", None), ("pool", Some(Workers::parallel(3)))] {
        let mut rig = Rig::with(workers);
        rig.send(snap(false));
        rig.tx.push(EngineMessage::Play).unwrap();
        rig.play("warm", 4);
        rig.allocations.clear();
        rig.play("through", 300);
        rig.tx.push(EngineMessage::Seek(Ticks::beats(7))).unwrap();
        rig.play("seek into the overlap", 100);
        rig.send(snap(true));
        rig.play("loop across it", 300);
        rig.tx.push(EngineMessage::Stop).unwrap();
        rig.play("stop", 10);
        assert!(
            rig.allocations.iter().all(|(_, n)| *n == 0),
            "crossfades or envelopes allocated or freed ({name}): {:?} (the first: {} B)",
            rig.allocations,
            FIRST.with(|f| f.get())
        );
    }
}

/// The session (ADR 0076 §7): a performance played as projections installed while the
/// transport plays — blocks of 441 frames, so every install waits for the automation's
/// grid inside a block — a launch, a follow action, an envelope, a stop. The audio thread
/// runs nothing of the session itself: not one allocation.
#[test]
fn the_session_never_allocates() {
    use cantus_core::session::play::{plan, project_play, Input, Timed};
    use cantus_core::session::*;
    let mut p = demo_project();
    let lead = p.tracks[0].id;
    let scene = SceneId(p.alloc_id());
    p.session.scenes.push(Scene::new(scene, "A"));
    let mut c = p.make_clip("c", Ticks::ZERO, Ticks::beats(4));
    c.content_length = Some(Ticks::beats(4));
    for i in 0..8 {
        let n = p.make_note(Ticks(i * 480), Ticks(300), 60 + i as u8, 100);
        c.notes.push(n);
    }
    let mut sc = SessionClip::new(c);
    sc.follow = FollowActions {
        on: true,
        a: FollowAction::Again,
        b: FollowAction::Stop,
        chance_a: 80,
        after: FollowAfter::Linked,
        count: 1,
    };
    sc.envelopes.push(Automation::new(
        AutoTarget::TrackGain(lead),
        vec![
            AutoPoint::new(Ticks::ZERO, 0.3),
            AutoPoint::new(Ticks::beats(4), 0.9),
        ],
    ));
    p.tracks[0].slots.push(Slot {
        scene,
        clip: Some(sc),
        stop: true,
    });
    let slot = SlotRef::new(lead, scene);
    let press = |at: Ticks, input| Timed::at(at, input);
    let inputs = [
        press(
            Ticks(10),
            Input::Launch {
                slot,
                velocity: 1.0,
            },
        ),
        press(Ticks::beats(10), Input::StopTrack { track: lead }),
    ];
    let mut rig = Rig::new();
    rig.buf = vec![0.0; 441 * 2];
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("session start", 4);
    for (i, h) in [8, 12, 16, 20].iter().enumerate() {
        let known = &inputs[..(i + 1).min(inputs.len())];
        let perf = plan(&p, known, Ticks::beats(*h)).perf;
        rig.snapshot(&project_play(&p, &perf));
        rig.play("session projection", 20);
    }
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("session stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

/// Round 33 (ADR 0080): per-note expression on the audio thread — clip curves on every
/// note of four listening instruments through a loop's wraps, a new snapshot and a seek;
/// then a live MPE controller (the MCM, member notes with their bends, pressure and CC 74,
/// a bend range RPN) while recording. Not one allocation.
#[test]
fn per_note_expression_never_allocates() {
    use cantus_core::model::note_expr::zones::MpeZones;
    use cantus_core::model::note_expr::{ExprKind, ExprPoint, NoteExpr};
    let mut p = Project::new("mpe");
    p.tempo_bpm = 140.0;
    let st = |x: f64| ExprKind::Bend.store(x);
    let mut live = None;
    for kind in [
        InstrumentKind::Wavetable,
        InstrumentKind::Analog,
        InstrumentKind::Fm,
        InstrumentKind::Bass,
    ] {
        let mut t = p.make_track("t");
        t.instrument = InstrumentSpec::Native(NativeSpec::new(kind));
        live.get_or_insert(t.id);
        let mut c = p.make_clip("c", Ticks::ZERO, Ticks::beats(4));
        for i in 0..4 {
            let mut n = p.make_note(Ticks::beats(i), Ticks::beats(1), 48 + i as u8 * 3, 100);
            n.expr = NoteExpr {
                bend: (0..20)
                    .map(|k| ExprPoint(k * 48, st((k % 5) as f64 * 0.4)))
                    .collect(),
                pressure: vec![
                    ExprPoint(0, 0),
                    ExprPoint(900, ExprKind::Pressure.store(1.0)),
                ],
                timbre: vec![ExprPoint(0, ExprKind::Timbre.store(0.2))],
            }
            .boxed();
            c.notes.push(n);
        }
        t.clips.push(c);
        p.tracks.push(t);
    }
    p.loop_region = Some(LoopRegion {
        start: Ticks::beats(1),
        end: Ticks::beats(3),
    });
    p.loop_enabled = true;
    let mut rig = Rig::new();
    let snap = Snapshot::compile(&p, 1);
    for unit in cantus_engine::inst::units_for(&snap, 48_000.0, |_, _| false) {
        rig.tx.push(EngineMessage::AddInstrument(unit)).unwrap();
    }
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("expression start and wraps", 60);
    p.tracks[0].clips[0].notes[0].expr = None;
    rig.snapshot(&p);
    rig.play("expression new snapshot", 20);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(2))).unwrap();
    rig.play("expression seek", 10);
    // Live MPE, recording.
    rig.tx.push(EngineMessage::SetLiveTrack(live)).unwrap();
    rig.tx
        .push(EngineMessage::SetMpe(Some(MpeZones::standard())))
        .unwrap();
    rig.tx.push(EngineMessage::SetRecording(true)).unwrap();
    rig.play("mpe on", 2);
    let ev = |status: u8, data1: u8, data2: u8| {
        EngineMessage::Midi(cantus_engine::MidiEvent {
            status,
            data1,
            data2,
        })
    };
    for (s, d1, d2) in [(0xB0, 101, 0), (0xB0, 100, 6), (0xB0, 6, 15)] {
        rig.tx.push(ev(s, d1, d2)).unwrap();
    }
    for i in 0..30u8 {
        let ch = 1 + i % 15;
        rig.tx.push(ev(0xE0 | ch, 0, 64 + i)).unwrap();
        rig.tx.push(ev(0xB0 | ch, 74, i * 4)).unwrap();
        rig.tx.push(ev(0x90 | ch, 48 + i % 24, 100)).unwrap();
        rig.tx.push(ev(0xD0 | ch, i * 4, 0)).unwrap();
        rig.tx.push(ev(0xB0 | ch, 101, 0)).unwrap();
        rig.tx.push(ev(0xB0 | ch, 100, 0)).unwrap();
        rig.tx.push(ev(0xB0 | ch, 6, 24 + i % 24)).unwrap();
        rig.play("mpe notes", 1);
        rig.tx.push(ev(0x80 | ch, 48 + i % 24, 30)).unwrap();
    }
    rig.play("mpe release", 2);
    rig.tx.push(EngineMessage::SetMpe(None)).unwrap();
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("mpe off and stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

// ---- round 33, sync (ADR 0078–0079) ----------------------------------------------------

/// A clock that moves one 512-frame block each time the audio thread reads it.
static SYNC_NOW: std::sync::atomic::AtomicI64 = std::sync::atomic::AtomicI64::new(1_000_000);
fn sync_now() -> i64 {
    SYNC_NOW.fetch_add(10_667, std::sync::atomic::Ordering::Relaxed)
}

/// Following and making clock (round 33): a Link session joined in phase and followed
/// through a tempo change (retunes, new stretches), MIDI clock and time code out with a
/// loop's wraps, then a MIDI clock source, then none (unfollow) — on the audio thread and
/// the pool. Not one allocation, not one free.
#[test]
fn following_and_clock_out_never_allocate() {
    use cantus_engine::transport::sync::{self, SourceKind, Timeline};
    for workers in [None, Some(Workers::parallel(3))] {
        let mut p = demo_project();
        p.loop_region = Some(LoopRegion {
            start: Ticks::beats(1),
            end: Ticks::beats(5),
        });
        p.loop_enabled = true;
        let mut rig = Rig::with(workers);
        let (port, handle) = sync::pair();
        rig.p.attach_sync_clocked(port, None, sync_now);
        handle
            .shared
            .out
            .clock
            .store(true, std::sync::atomic::Ordering::Relaxed);
        handle
            .shared
            .out
            .mtc
            .store(true, std::sync::atomic::Ordering::Relaxed);
        rig.snapshot(&p);
        let mut tl = Timeline {
            kind: SourceKind::Link,
            tempo: 120.0,
            host: 0,
            position: 0.0,
            rate: 1.0,
            playing: true,
            quantum: 4.0,
            start_stop: true,
            epoch: 1,
        };
        handle.shared.timeline.publish(&tl);
        rig.play("sync: Link joined and followed", 400);
        tl.tempo = 133.0;
        tl.host = SYNC_NOW.load(std::sync::atomic::Ordering::Relaxed);
        tl.position = 77.0;
        handle.shared.timeline.publish(&tl);
        rig.play("sync: a tempo change and a jump", 200);
        rig.tx.push(EngineMessage::Stop).unwrap();
        rig.play("sync: our stop (a proposal)", 20);
        tl.kind = SourceKind::Clock;
        tl.quantum = 0.0;
        tl.host = SYNC_NOW.load(std::sync::atomic::Ordering::Relaxed);
        handle.shared.timeline.publish(&tl);
        rig.play("sync: a MIDI clock followed", 200);
        handle.shared.timeline.publish(&Timeline::default());
        rig.play("sync: none (unfollowed)", 40);
        assert!(
            rig.allocations.iter().all(|(_, n)| *n == 0),
            "sync allocated or freed: {:?} (the first of the last phase: {} B)",
            rig.allocations,
            FIRST.with(|f| f.get())
        );
        drop(handle);
    }
}

/// Review finding 10: snapshots installed inside a block (they waited for the automation's
/// grid) while another thread drains and drops the garbage as fast as it comes — as the
/// interface does — never leave the old snapshot's last reference to the audio thread.
#[test]
fn a_deferred_install_never_frees_on_the_audio_thread() {
    let mut p = demo_project();
    let lead = p.tracks[0].id;
    let c = p.make_automation_clip(
        "a",
        AutoTarget::TrackGain(lead),
        Ticks::ZERO,
        Ticks::beats(64),
        vec![
            AutoPoint::new(Ticks::ZERO, 0.2),
            AutoPoint::new(Ticks::beats(64), 0.9),
        ],
    );
    p.tracks[0].clips.push(c);
    let (mut tx, rx_engine) = rtrb::RingBuffer::<EngineMessage>::new(256);
    let (tx_engine, mut rx) = rtrb::RingBuffer::<EngineEvent>::new(4096);
    let mut proc = Processor::without_midi(48_000.0, rx_engine, tx_engine);
    let stop = Arc::new(std::sync::atomic::AtomicBool::new(false));
    let s2 = stop.clone();
    let drain = std::thread::spawn(move || {
        while !s2.load(std::sync::atomic::Ordering::Relaxed) {
            while let Ok(ev) = rx.pop() {
                drop(ev);
            }
            std::hint::spin_loop();
        }
    });
    let send = |tx: &mut rtrb::Producer<EngineMessage>, p: &Project, rev: u64| {
        let snap = Arc::new(Snapshot::compile(p, rev));
        tx.push(EngineMessage::Automation(AutomationRuntime::build(&snap)))
            .unwrap();
        tx.push(EngineMessage::SetSnapshot(snap)).unwrap();
    };
    send(&mut tx, &p, 1);
    tx.push(EngineMessage::Play).unwrap();
    let mut buf = vec![0f32; 441 * 2];
    proc.process(&mut buf, 2);
    let mut events = 0;
    for rev in 2..60 {
        send(&mut tx, &p, rev);
        for _ in 0..3 {
            let ((), n) = armed(|| proc.process(&mut buf, 2));
            events += n;
        }
    }
    stop.store(true, std::sync::atomic::Ordering::Relaxed);
    drain.join().unwrap();
    assert_eq!(events, 0, "the audio thread allocated or freed");
}

/// N3: an install while playing that ends notes cut behind the playhead walks the list the
/// snapshot carries (`Snapshot::cut_from`, worked out off the audio thread): not one
/// allocation.
#[test]
fn an_install_that_ends_cut_notes_never_allocates() {
    let mut p = demo_project();
    let mut c = p.make_clip("long", Ticks::ZERO, Ticks::beats(16));
    for k in 0..8u8 {
        let n = p.make_note(Ticks::ZERO, Ticks::beats(16), 48 + k, 100);
        c.notes.push(n);
    }
    p.tracks[0].clips.push(c);
    let (mut tx, rx_engine) = rtrb::RingBuffer::<EngineMessage>::new(256);
    let (tx_engine, _rx) = rtrb::RingBuffer::<EngineEvent>::new(4096);
    let mut proc = Processor::without_midi(48_000.0, rx_engine, tx_engine);
    let old = Arc::new(Snapshot::compile(&p, 1));
    tx.push(EngineMessage::Automation(AutomationRuntime::build(&old)))
        .unwrap();
    tx.push(EngineMessage::SetSnapshot(old.clone())).unwrap();
    tx.push(EngineMessage::Play).unwrap();
    let mut buf = vec![0f32; 480 * 2];
    // A second in: beat 2.
    for _ in 0..100 {
        proc.process(&mut buf, 2);
    }
    let last = p.tracks[0].clips.len() - 1;
    p.tracks[0].clips[last].length = Ticks::beats(1);
    let mut new = Snapshot::compile(&p, 2);
    new.cut_from(&old, Ticks::beats(2));
    assert_eq!(new.cuts.len(), 8);
    let new = Arc::new(new);
    tx.push(EngineMessage::Automation(AutomationRuntime::build(&new)))
        .unwrap();
    tx.push(EngineMessage::SetSnapshot(new)).unwrap();
    let mut events = 0;
    for _ in 0..4 {
        let ((), n) = armed(|| proc.process(&mut buf, 2));
        events += n;
    }
    drop(old);
    assert_eq!(events, 0, "the audio thread allocated or freed");
}

#[path = "rt_memory_stage/tap.rs"] // r35:stage
mod stage_tap; // r35:stage — the master tap for the stage's visualiser (ADR 0091)
               // r35:dancer — the dancer's unit (ADR 0087) on the audio thread and the pool.
/// A dancer: its notes in the move map, `move` automated, an LFO on its hue, a follower on
/// its level, a live note and a mod wheel, a seek, a loop wrap, a stop — publishing a frame
/// at every segment. Not one allocation, not one free.
#[test]
fn a_dancer_never_allocates() {
    use cantus_core::inst::dancer::{self, Move};
    use cantus_core::modulator::*;
    for workers in [None, Some(Workers::parallel(3))] {
        let mut p = demo_project();
        p.tempo_bpm = 120.0;
        p.loop_enabled = true;
        p.loop_region = Some(LoopRegion {
            start: Ticks::ZERO,
            end: Ticks::beats(4),
        });
        let mut t = p.make_track("Dancer");
        let id = t.id;
        t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Dancer));
        let mut c = p.make_clip("moves", Ticks::ZERO, Ticks::beats(8));
        for b in 0..8 {
            let key = dancer::BASE_KEY + Move::ALL[b as usize % 16].index() as u8;
            c.notes
                .push(p.make_note(Ticks::beats(b), Ticks::EIGHTH, key, 100));
        }
        t.clips.push(c);
        let a = p.make_automation_clip(
            "move",
            AutoTarget::Instrument {
                track: id,
                key: "move".into(),
            },
            Ticks::ZERO,
            Ticks::beats(8),
            vec![
                AutoPoint::new(Ticks::ZERO, 0.1),
                AutoPoint::new(Ticks::beats(4), 0.9),
            ],
        );
        t.clips.push(a);
        p.tracks.push(t);
        let target = |key: &str| AutoTarget::Instrument {
            track: id,
            key: key.into(),
        };
        let mut lfo = Modulator::new(ModulatorId(p.alloc_id()), ModKind::Lfo);
        lfo.routes = vec![ModRoute {
            target: target("hue"),
            depth: 0.5,
        }];
        let mut follow = Modulator::new(ModulatorId(p.alloc_id()), ModKind::Follower);
        follow.routes = vec![ModRoute {
            target: target("level"),
            depth: 1.0,
        }];
        p.modulators_mut(ModHost::Track(id))
            .unwrap()
            .extend([lfo, follow]);
        let pool = workers.is_some();
        let mut rig = Rig::with(workers);
        let snap = Snapshot::compile(&p, 1);
        let units = cantus_engine::inst::units_for(&snap, 48_000.0, |_, _| false);
        let feed = cantus_engine::dance::feeds_of(&units)[0].1.clone();
        for u in units {
            rig.tx.push(EngineMessage::AddInstrument(u)).unwrap();
        }
        rig.snapshot(&p);
        rig.tx.push(EngineMessage::Play).unwrap();
        rig.play("dancer start", 30);
        rig.tx
            .push(EngineMessage::NoteOn {
                track: id,
                pitch: dancer::BASE_KEY + 7,
                velocity: 100,
            })
            .unwrap();
        rig.play("dancer live note", 10);
        rig.tx
            .push(EngineMessage::NoteOff {
                track: id,
                pitch: dancer::BASE_KEY + 7,
            })
            .unwrap();
        rig.tx.push(EngineMessage::Seek(Ticks::beats(2))).unwrap();
        rig.play("dancer seek", 10);
        rig.tx.push(EngineMessage::Stop).unwrap();
        rig.play("dancer stopped", 10);
        assert!(feed.published() > 70, "a frame a segment");
        assert!(
            rig.allocations.iter().all(|(_, n)| *n == 0),
            "pool {pool}: the audio thread allocated or freed: {:?} (first: {} B)",
            rig.allocations,
            FIRST.with(|f| f.get())
        );
    }
}

/// Round 36 (ADR 0092): the recording mode's audio path — every strip but the armed one
/// baked and read from its render, low-latency monitoring on, recording started and
/// stopped, the mode left (the live snapshot) and entered again, a loop — on the audio
/// thread and the pool: not one allocation, not one free. // r36:record
#[test]
fn the_recording_mode_never_allocates() {
    use cantus_core::freeze;
    let dir = tempfile::tempdir().unwrap();
    let mut p = demo_project();
    let mut delay = p.make_effect(EffectKind::Delay);
    delay.spec.set("feedback", 0.6).unwrap();
    let s0 = p.tracks[0].strip.unwrap();
    p.strip_mut(s0).unwrap().effects.push(delay);
    // The bass is the musician's: armed, live.
    let bass = p.tracks[1].id;
    p.track_mut(bass).unwrap().armed = true;
    let (mut h, _) = EngineHandle::manual(48_000.0);
    h.frozen.set_app_dir(dir.path().to_path_buf());
    let plan = cantus_core::record_mode::plan(&p);
    assert!(!plan.bake.is_empty() && !plan.live.is_empty());
    for target in plan.bake.clone() {
        let job = cantus_engine::freeze::render::prepare(&mut h, &p, target).unwrap();
        job.run(Vec::new(), Vec::new(), &RenderProgress::default())
            .unwrap();
        h.frozen.forget_missing();
        freeze::freeze_commands(&p, target)
            .unwrap()
            .apply(&mut p)
            .unwrap();
    }
    let baked = h.compile(&p, 1);
    assert!(baked
        .strips
        .iter()
        .any(|s| s.frozen.as_ref().is_some_and(|f| f.plays())));
    let mut live = p.clone();
    freeze::thaw(&mut live);
    let live = h.compile(&live, 2);
    let mut looped = (*baked).clone();
    looped.loop_region = Some(LoopRegion {
        start: Ticks::beats(1),
        end: Ticks::beats(3),
    });
    let looped = Arc::new(looped);
    // The master baked (ADR 0092 §3): one render, the armed bass live over it.
    let live_roots: Vec<_> = plan.live.iter().map(|(t, _)| *t).collect();
    let job = cantus_engine::record_mode::prepare_master(&mut h, &p, &live_roots);
    let key = job.key.clone();
    job.run(&RenderProgress::default()).unwrap();
    h.frozen.forget_missing();
    h.frozen.set_master(Some(key));
    let mastered = h.compile(&p, 6);
    assert!(mastered.master_frozen.as_ref().is_some_and(|f| f.plays()));
    h.frozen.set_master(None);
    for (name, workers) in [("serial", None), ("pool", Some(Workers::parallel(3)))] {
        let mut rig = Rig::with(workers);
        rig.send(baked.clone());
        rig.tx.push(EngineMessage::Play).unwrap();
        rig.play("warm", 4);
        rig.allocations.clear();
        rig.tx
            .push(EngineMessage::SetLowLatency(Some(144)))
            .unwrap();
        rig.play("low latency on", 40);
        rig.tx.push(EngineMessage::SetRecording(true)).unwrap();
        rig.play("recording over the baked mix", 200);
        rig.send(looped.clone());
        rig.play("a loop", 200);
        rig.tx.push(EngineMessage::SetRecording(false)).unwrap();
        rig.send(live.clone());
        rig.play("the mode left", 40);
        rig.send(baked.clone());
        rig.play("the mode entered again", 40);
        rig.send(mastered.clone());
        rig.play("the master baked", 100);
        rig.send(baked.clone());
        rig.play("the master live again", 20);
        rig.tx.push(EngineMessage::Stop).unwrap();
        rig.play("stop", 10);
        assert!(
            rig.allocations.iter().all(|(_, n)| *n == 0),
            "the recording mode allocated or freed ({name}): {:?} (the first: {} B)",
            rig.allocations,
            FIRST.with(|f| f.get())
        );
    }
}

/// Round 36, ADR 0094: an external instrument's notes drained into the MIDI-out ring and
/// the latency ping (an audio burst and a note onset), block by block — not one allocation
/// on the audio thread.
#[test]
fn external_notes_and_the_ping_never_allocate() {
    use cantus_core::external_unit::{MidiRoute, Pair};
    use cantus_engine::external_ping::PingJob;
    let mut p = Project::new("ext");
    let mut t = p.make_track("Synth");
    t.strip = None;
    let mut c = p.make_clip("Line", Ticks::ZERO, Ticks::beats(64));
    for beat in 0..60 {
        c.notes.push(p.make_note(
            Ticks::beats(beat),
            Ticks::beats(1),
            48 + (beat % 12) as u8,
            90,
        ));
    }
    t.clips.push(c);
    let track = t.id;
    p.tracks.push(t);
    let id = p.new_external_unit_id();
    p.external_units.push(ExternalUnit::instrument(
        id,
        track,
        MidiRoute {
            port: "Synth".into(),
            ordinal: 0,
            channel: 0,
        },
        Pair::stereo(0),
    ));
    let mut rig = Rig::new();
    let (port, mut handle) = cantus_engine::transport::sync::pair();
    rig.p.attach_sync(port, None);
    let (mut ring, consumer) = rtrb::RingBuffer::<f32>::new(48_000 * 4);
    rig.p.attach_input(consumer, 2);
    rig.snapshot(&p);
    let feed = |ring: &mut rtrb::Producer<f32>| {
        for _ in 0..512 * 2 {
            let _ = ring.push(0.0);
        }
    };
    let drain = |h: &mut cantus_engine::transport::sync::SyncHandle| {
        while h.out.as_mut().unwrap().pop().is_ok() {}
    };
    rig.tx.push(EngineMessage::Play).unwrap();
    feed(&mut ring);
    rig.play("warm", 4);
    rig.allocations.clear();
    for _ in 0..120 {
        feed(&mut ring);
        rig.play("notes out", 1);
        drain(&mut handle);
    }
    rig.tx.push(EngineMessage::Stop).unwrap();
    feed(&mut ring);
    rig.play("stop", 2);
    for job in [
        PingJob::audio(id, 48_000.0, Pair::stereo(0), Pair::stereo(0)),
        PingJob::onset(id, 48_000.0, 1, 0, 60, Pair::stereo(0)),
    ] {
        rig.tx
            .push(EngineMessage::StartPing(Box::new(job)))
            .unwrap();
        for _ in 0..400 {
            feed(&mut ring);
            rig.play("ping", 1);
            drain(&mut handle);
        }
    }
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the external path allocated: {:?}",
        rig.allocations
    );
}

/// Round 36 review: an external effect's send — the source into the track's send buffer, mixed
/// into the device's outputs 3-4 after each pass, the return through the track's input — with
/// four device channels: not one allocation.
#[test]
fn an_external_effects_send_never_allocates() {
    use cantus_core::audio::{MonitorMode, TrackInput};
    use cantus_core::external_unit::Pair;
    let mut p = Project::new("send");
    let mut t = p.make_track("Line");
    t.strip = None;
    t.input = Some(TrackInput {
        first: 2,
        stereo: true,
        monitor: MonitorMode::On,
        trim_db: 0.0,
    });
    let mut c = p.make_clip("Line", Ticks::ZERO, Ticks::beats(64));
    for beat in 0..60 {
        c.notes
            .push(p.make_note(Ticks::beats(beat), Ticks::beats(1), 60, 90));
    }
    t.clips.push(c);
    let track = t.id;
    p.tracks.push(t);
    let id = p.new_external_unit_id();
    p.external_units.push(ExternalUnit::effect(
        id,
        track,
        Pair::stereo(2),
        Pair::stereo(2),
    ));
    let mut rig = Rig::new();
    let (mut ring, consumer) = rtrb::RingBuffer::<f32>::new(48_000 * 8);
    rig.p.attach_input(consumer, 4);
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    let mut buf = vec![0f32; 512 * 4];
    let feed = |ring: &mut rtrb::Producer<f32>| {
        for _ in 0..512 * 4 {
            let _ = ring.push(0.1);
        }
    };
    for _ in 0..4 {
        feed(&mut ring);
        rig.p.process(&mut buf, 4);
        rig.answer();
    }
    let mut total = 0;
    let mut sent = false;
    for _ in 0..200 {
        feed(&mut ring);
        let ((), n) = armed(|| rig.p.process(&mut buf, 4));
        total += n;
        sent |= buf.chunks(4).any(|f| f[2] != 0.0);
        rig.answer();
    }
    assert!(sent, "the send went out of outputs 3-4");
    assert_eq!(total, 0, "the send path allocated");
}

/// r37:drums - a kit split to strips (ADR 0100): every pad renders into its tap, the taps
/// follow a ride of the kit's level, the pads move between strips while they ring (merge
/// back, split again), a seek and a stop — serial and on the pool. Not one allocation.
#[test]
fn a_split_kit_never_allocates() {
    for workers in [None, Some(Workers::parallel(3))] {
        let mut p = Project::new("Kit");
        let mut t = p.make_track("Drums");
        t.instrument = InstrumentSpec::Pulsus(PulsusParams::studio());
        let pitches: Vec<u8> = t
            .instrument
            .pulsus()
            .unwrap()
            .pads
            .iter()
            .map(|x| x.pitch)
            .collect();
        let mut c = p.make_clip("Groove", Ticks::ZERO, Ticks::beats(8));
        for step in 0..32i64 {
            let pitch = pitches[(step as usize * 5) % pitches.len()];
            let n = p.make_note(Ticks(step * PPQ / 4), Ticks(PPQ / 4), pitch, 100);
            c.notes.push(n);
        }
        t.clips.push(c);
        let id = t.id;
        p.tracks.push(t);
        let ride = p.make_automation_clip(
            "ride",
            AutoTarget::TrackGain(id),
            Ticks::ZERO,
            Ticks::beats(8),
            vec![
                AutoPoint::new(Ticks::ZERO, 0.9),
                AutoPoint::new(Ticks::beats(4), 0.3),
            ],
        );
        p.tracks[0].clips.push(ride);
        let view = p.clone();
        let cmd = cantus_core::padout::split_with(&view, id, |n| p.make_strip(n)).unwrap();
        cmd.apply(&mut p).unwrap();
        let pooled = workers.is_some();
        let mut rig = Rig::with(workers);
        rig.snapshot(&p);
        rig.tx.push(EngineMessage::Play).unwrap();
        rig.play("split start", 40);
        // Merged back while the pads ring, then split again.
        let mut merged = p.clone();
        cantus_core::padout::merge(&p, id)
            .unwrap()
            .apply(&mut merged)
            .unwrap();
        rig.snapshot(&merged);
        rig.play("merged", 20);
        rig.snapshot(&p);
        rig.play("split again", 20);
        rig.tx.push(EngineMessage::Seek(Ticks::beats(2))).unwrap();
        rig.play("split seek", 20);
        rig.tx.push(EngineMessage::Stop).unwrap();
        rig.play("split stop", 4);
        assert!(
            rig.allocations.iter().all(|(_, n)| *n == 0),
            "the audio thread allocated or freed (pool: {pooled}): {:?}",
            rig.allocations
        );
    }
}

/// Round 50 (ADR 0191): a track playing another's notes — layers made, transposed, moved to
/// another tap and let go while the song loops and the keyboard plays — never allocates on the
/// audio thread, nor does the feed that comes late.
#[test]
fn a_track_playing_anothers_notes_never_allocates() {
    use cantus_core::notes_from::{NoteTap, NotesFrom};
    for workers in [None, Some(Workers::parallel(2))] {
        let mut p = Project::new("layers");
        p.tempo_bpm = 140.0;
        let mut source = p.make_track("Source");
        source.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Bass));
        let mut clip = p.make_clip("Notes", Ticks::ZERO, Ticks::beats(4));
        for k in 0..8i64 {
            let start = Ticks::EIGHTH * k;
            clip.notes
                .push(p.make_note(start, Ticks::QUARTER, 40 + k as u8 * 3, 100));
        }
        source.clips.push(clip);
        let id = source.id;
        p.tracks.push(source);
        p.loop_enabled = true;
        p.loop_region = Some(LoopRegion {
            start: Ticks::ZERO,
            end: Ticks::beats(3),
        });
        for k in 0..3 {
            let mut t = p.make_track(format!("Layer {k}"));
            t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Analog));
            t.armed = k == 0;
            p.tracks.push(t);
        }
        let pooled = workers.is_some();
        let mut rig = Rig::with(workers);
        rig.snapshot(&p);
        rig.tx.push(EngineMessage::SetLiveTrack(Some(id))).unwrap();
        rig.tx.push(EngineMessage::Play).unwrap();
        rig.play("no layer", 10);
        rig.tx.push(EngineMessage::SetRecording(true)).unwrap();
        for (k, tap) in [NoteTap::Played, NoteTap::Written, NoteTap::Played]
            .into_iter()
            .enumerate()
        {
            p.tracks[k + 1].notes_from = Some(NotesFrom {
                track: if k == 2 { p.tracks[1].id } else { id },
                tap,
                transpose: 12 * k as i8,
            });
            rig.snapshot(&p);
            rig.tx
                .push(EngineMessage::NoteOn {
                    track: id,
                    pitch: 60,
                    velocity: 100,
                })
                .unwrap();
            rig.play("layered", 40);
            rig.tx
                .push(EngineMessage::NoteOff {
                    track: id,
                    pitch: 60,
                })
                .unwrap();
            rig.play("a key let go", 10);
        }
        assert_eq!(rig.p.parts_held().feeds, 2);
        p.tracks.iter_mut().for_each(|t| t.notes_from = None);
        rig.snapshot(&p);
        rig.play("let go", 10);
        rig.tx.push(EngineMessage::Stop).unwrap();
        rig.play("stopped", 4);
        assert!(
            rig.allocations.iter().all(|(_, n)| *n == 0),
            "the audio thread allocated or freed (pool: {pooled}): {:?}",
            rig.allocations
        );
    }
}

/// A drum project: `n` Pulsus tracks of kicks and snares, eight beats at 120 BPM.
fn drum_project(n: usize) -> Project {
    let mut p = Project::new("kits");
    p.tempo_bpm = 120.0;
    for k in 0..n {
        add_drum_track(&mut p, &format!("Drums {k}"));
    }
    p
}

fn add_drum_track(p: &mut Project, name: &str) {
    let mut t = p.make_track(name);
    t.instrument = InstrumentSpec::Pulsus(PulsusParams::default());
    let mut clip = p.make_clip("Beat", Ticks::ZERO, Ticks::beats(8));
    for s in 0..16i64 {
        let pitch = [36u8, 38, 42, 38][(s % 4) as usize];
        clip.notes
            .push(p.make_note(Ticks::EIGHTH * s, Ticks::SIXTEENTH, pitch, 100));
    }
    t.clips.push(clip);
    p.tracks.push(t);
}

/// ADR 0107: Pulsus kits built off the audio thread. A kit arriving while the song plays
/// (asked for by the engine and answered by the rig, as the backend does), a kit given back
/// by a track that stops being a drum track and taken by a new one, a drum track gone: the
/// audio thread places, configures and moves kits without one allocation or free.
#[test]
fn kits_arriving_and_moving_never_allocate() {
    let mut p = drum_project(2);
    let mut rig = Rig::with(Some(Workers::parallel(2)));
    // No kit sent with the snapshot: the engine asks, the rig answers between blocks.
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("kits asked for and placed", 20);
    assert_eq!(rig.p.parts_held().kits, 2);
    assert_eq!(rig.p.stats().kits_waiting, 0);
    // One drum track becomes a synth and a new drum track comes: the kit moves.
    p.tracks[0].instrument = InstrumentSpec::Firmus(Default::default());
    add_drum_track(&mut p, "Drums 2");
    rig.snapshot(&p);
    rig.play("a kit moved", 40);
    // A drum track gone, then every track gone.
    p.tracks.pop();
    rig.snapshot(&p);
    rig.play("a drum track gone", 10);
    p.tracks.clear();
    rig.snapshot(&p);
    rig.play("every track gone", 10);
    assert_eq!(rig.p.parts_held().kits, 2, "kits are kept, never freed");
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "kits allocated or freed on the audio thread: {:?} (the first: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

/// ADR 0107: the block's report in its mailbox — posted while the reader drains it, and
/// folded while the reader is late — never allocates or frees on the audio thread.
#[test]
fn the_reports_mailbox_never_allocates() {
    let p = demo_project();
    let mut rig = Rig::new();
    let mut reports = rig.p.take_reports().expect("the reading end");
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("start", 10);
    let mut read = 0;
    for _ in 0..20 {
        rig.play("drained every block", 1);
        read += reports.drain(|r| assert!(r.blocks >= 1));
    }
    rig.play("a late reader: folded", 40);
    // The boxes in flight came as they were; the rest was folded and goes with the next.
    let in_flight = reports.drain(|r| assert_eq!(r.blocks, 1));
    rig.play("after the late reader", 1);
    let mut blocks = 0;
    reports.drain(|r| blocks += r.blocks as usize);
    assert!(read >= 20, "{read} reports read");
    assert_eq!(in_flight, cantus_engine::report::BOXES - 1);
    assert_eq!(
        blocks,
        40 - in_flight + 1,
        "the folded report stands for the rest"
    );
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the reports allocated or freed on the audio thread: {:?} (the first: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

/// ADR 0107: compensation lines that grow from a small pool. A latent insert put on a
/// strip while the song plays — every parallel path then needs a line, more than the pool
/// holds — is
/// asked for, answered between blocks and swapped in, and taken out again: no allocation
/// or free on the audio thread.
#[test]
fn compensation_lines_growing_from_few_never_allocate() {
    let mut p = demo_project();
    // Twenty tracks more on the master, beside the latent strip: more lines than a
    // processor starts with.
    for k in 0..20 {
        let mut t = p.make_track(format!("Extra {k}"));
        t.strip = None;
        let mut clip = p.make_clip("c", Ticks::ZERO, Ticks::beats(8));
        clip.notes
            .push(p.make_note(Ticks::ZERO, Ticks::beats(4), 48 + k as u8, 90));
        t.clips.push(clip);
        p.tracks.push(t);
    }
    let s0 = p.tracks[0].strip.unwrap();
    let mut rig = Rig::with(Some(Workers::parallel(2)));
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("no latency, no line", 10);
    let mut lim = p.make_effect(EffectKind::Limiter);
    let _ = lim.spec.set("look", 5.0);
    let lim_id = lim.id;
    p.strip_mut(s0).unwrap().effects.push(lim);
    rig.snapshot(&p);
    rig.play("a latent insert: lines asked for and swapped in", 40);
    assert!(rig.p.stats().latency_samples > 0, "the limiter is latent");
    assert_eq!(rig.p.stats().pdc_unserved, 0, "every edge has its line");
    assert!(
        rig.p.lines_held() > cantus_engine::pdc::START_LINES,
        "the pool grew: {} lines",
        rig.p.lines_held()
    );
    p.strip_mut(s0).unwrap().effects.retain(|e| e.id != lim_id);
    rig.snapshot(&p);
    rig.play("the insert gone", 10);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "compensation allocated or freed on the audio thread: {:?} (the first: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

/// ADR 0107: slots that grow with the song. While the demo plays, a snapshot with more
/// tracks and strips than the processor has slots for waits; its cells — asked for and
/// answered between blocks — are swapped in, it installs, and the bare slots' memory goes
/// back; then most of it is taken away again. Not one allocation or free on the callback or
/// the pool's workers.
#[test]
fn slots_provisioned_while_playing_never_allocate() {
    let mut p = demo_project();
    let mut rig = Rig::with(Some(Workers::parallel(2)));
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("the demo", 10);
    for k in 0..40 {
        let s = p.make_strip(format!("Bus {k}"));
        p.strips.push(s);
    }
    for k in 0..30 {
        let mut t = p.make_track(format!("More {k}"));
        let mut clip = p.make_clip("c", Ticks::ZERO, Ticks::beats(8));
        clip.notes
            .push(p.make_note(Ticks::beats(k % 4), Ticks::beats(2), 48 + k as u8, 90));
        t.clips.push(clip);
        p.tracks.push(t);
    }
    rig.snapshot(&p);
    rig.play(
        "a wide song: its slots asked for, provisioned, installed",
        40,
    );
    assert_eq!(rig.p.stats().cells_waiting, 0, "the wide song installed");
    assert!(rig.p.slots_ready().0 >= p.tracks.len());
    assert!(rig.p.slots_ready().1 >= p.strips.len());
    p.tracks.truncate(2);
    rig.snapshot(&p);
    rig.play("back to two tracks", 10);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "provisioning allocated or freed on the audio thread: {:?} (the first: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

/// ADR 0107: a scope ring made the first time a Speculum is watched — sent to the engine
/// and taken into its place between blocks — never allocates or frees on the audio thread.
#[test]
fn a_scope_ring_arriving_never_allocates() {
    use cantus_engine::fx::speculum::{ScopeChunk, MAX_SCOPES, SCOPE_CHUNKS};
    let mut p = demo_project();
    let s0 = p.tracks[0].strip.unwrap();
    let scope = p.make_effect(EffectKind::Analyzer);
    let id = scope.id;
    p.strip_mut(s0).unwrap().effects.push(scope);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("no scope watched", 10);
    let (ring, mut reader) = rtrb::RingBuffer::<ScopeChunk>::new(SCOPE_CHUNKS);
    rig.tx
        .push(EngineMessage::ScopeRing { index: 0, ring })
        .unwrap();
    let mut ids = [None; MAX_SCOPES];
    ids[0] = Some(id);
    rig.tx.push(EngineMessage::WatchScopes(ids)).unwrap();
    rig.play("its ring arrives and is filled", 40);
    assert!(reader.slots() > 0, "the watched scope's frames came");
    while reader.pop().is_ok() {}
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "a scope ring allocated or freed on the audio thread: {:?} (the first: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

// r39:conv — Aula (ADR 0112) on the audio thread: its response swapped level by level (a
// shape changed: a kernel asked for, built off the thread, delivered), a longer one that
// needs a new state (the old state handed back), the mix glided, a seek and a stop. Not
// one allocation while processing.
#[test]
fn aula_never_allocates() {
    let mut p = demo_project();
    let s0 = p.tracks[0].strip.unwrap();
    let mut aula = p.make_effect(EffectKind::Aula);
    for (k, v) in [("ir", 0.0), ("mix", 0.4), ("predelay", 15.0)] {
        aula.spec.set(k, v).unwrap();
    }
    let id = aula.id;
    p.strip_mut(s0).unwrap().effects.push(aula);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("start", 40);
    let set = |p: &mut Project, k: &str, v: f32| {
        let e = p.strip_mut(s0).unwrap().effect_mut(id).unwrap();
        e.spec.set(k, v).unwrap();
    };
    set(&mut p, "decay", 0.6);
    set(&mut p, "damp", 0.5);
    rig.snapshot(&p);
    rig.play("a new shape", 200);
    // The cathedral: longer than the studio's room, so a new state comes with it.
    set(&mut p, "ir", 9.0);
    rig.snapshot(&p);
    rig.play("a longer response", 200);
    set(&mut p, "mix", 0.9);
    set(&mut p, "predelay", 120.0);
    set(&mut p, "width", 0.5);
    rig.snapshot(&p);
    rig.play("the audio thread's own controls", 40);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(1))).unwrap();
    rig.play("seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

/// r39:fixes — the browser's audition with its level moved as it plays (a drag sends one
/// level a frame): the ramp and the message neither allocate nor free; the sample it lets
/// go of at its end is handed back, never freed here.
#[test]
fn an_audition_s_level_moved_as_it_plays_never_allocates() {
    let p = Project::new("audition");
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.play("warm", 4);
    let sample = Arc::new(SampleData {
        stream: None,
        rate: 44_100,
        channels: 2,
        frames: (0..2 * 44_100)
            .map(|i| math::sin(i as f32 * 0.003))
            .collect::<Vec<_>>()
            .into(),
    });
    rig.tx
        .push(EngineMessage::Preview(Some((sample, 0.5))))
        .unwrap();
    rig.allocations.clear();
    for i in 0..60 {
        rig.tx
            .push(EngineMessage::PreviewGain(0.1 + 0.01 * i as f32))
            .unwrap();
        rig.play("audition level", 1);
    }
    rig.tx.push(EngineMessage::PreviewGain(0.2)).unwrap();
    rig.play("audition to its end", 400);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audition's level allocated: {:?}",
        rig.allocations
    );
}

/// fix-a (A-M2, A-M3): a Delay played loud, synced to a whole note by a snapshot (its 12 s
/// line asked for, its history moved in a stretch per pass, the old line given back), its
/// note automated to 4/1 (the 48 s line built for the lane before it plays), a panic (the
/// loud long line cleared a stretch per pass), a seek and a stop. Not one allocation.
#[test]
fn a_synced_delay_never_allocates() {
    let mut p = demo_project();
    p.tempo_bpm = 120.0;
    let fx = add_effect(&mut p, EffectKind::Delay);
    let set = |p: &mut Project, k: &str, v: f32| {
        let e = p
            .strips
            .iter_mut()
            .flat_map(|s| s.effects.iter_mut())
            .find(|e| e.id == fx)
            .unwrap();
        e.spec.set(k, v).unwrap();
    };
    set(&mut p, "feedback", 0.8);
    set(&mut p, "mix", 0.6);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("delay free", 40);
    set(&mut p, "sync", 1.0);
    set(&mut p, "note", 18.0);
    rig.snapshot(&p);
    rig.play("delay synced, its line moved in", 60);
    let c = p.make_automation_clip(
        "a",
        AutoTarget::Effect {
            effect: fx,
            key: "note".into(),
        },
        Ticks::beats(2),
        Ticks::beats(4),
        vec![AutoPoint::new(Ticks::ZERO, 24.0 / 26.0)],
    );
    p.tracks[0].clips.push(c);
    rig.snapshot(&p);
    rig.play("delay automated to 4/1", 120);
    rig.tx.push(EngineMessage::Panic).unwrap();
    rig.play("delay cleared after a panic", 120);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(1))).unwrap();
    rig.play("delay seek", 20);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("delay stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

// ---- fx/final — a Delay on a Tabula board (ADR 0131), its note automated by the board's
// routed key: the line its lane reaches asked for at the snapshot (round 40's floor, as an
// inserted Delay's), its history moved in a stretch per pass, the old line given back; a
// macro moving the note as well, a panic, a seek and a stop. Not one allocation.
#[test]
fn a_synced_delay_on_a_board_never_allocates() {
    use cantus_core::fx::tabula::{Board, Macro, MacroMap, Pedal, PedalId};
    let mut p = demo_project();
    p.tempo_bpm = 120.0;
    let fx = add_effect(&mut p, EffectKind::Board);
    let set = |p: &mut Project, k: &str, v: f32, mapped: bool| {
        let e = p
            .strips
            .iter_mut()
            .flat_map(|s| s.effects.iter_mut())
            .find(|e| e.id == fx)
            .unwrap();
        let b = e.spec.board.get_or_insert_with(|| {
            Box::new(Board {
                pedals: vec![Pedal::new(PedalId(0), EffectSpec::new(EffectKind::Delay))],
                macros: Vec::new(),
            })
        });
        if mapped {
            b.macros = vec![Macro {
                name: None,
                maps: vec![MacroMap {
                    pedal: PedalId(0),
                    key: "note".into(),
                    from: 12.0,
                    to: 24.0,
                }],
            }];
        }
        b.pedals[0].spec.set(k, v).unwrap();
    };
    set(&mut p, "feedback", 0.8, false);
    set(&mut p, "mix", 0.6, false);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("board delay free", 40);
    set(&mut p, "sync", 1.0, false);
    set(&mut p, "note", 18.0, false);
    rig.snapshot(&p);
    rig.play("board delay synced, its line moved in", 60);
    let lane = |p: &mut Project, key: &str, pos: f32| {
        let c = p.make_automation_clip(
            "a",
            AutoTarget::Effect {
                effect: fx,
                key: key.into(),
            },
            Ticks::beats(2),
            Ticks::beats(4),
            vec![AutoPoint::new(Ticks::ZERO, pos)],
        );
        p.tracks[0].clips.push(c);
    };
    lane(&mut p, "p0.note", 24.0 / 26.0);
    rig.snapshot(&p);
    rig.play("board delay automated to 4/1", 120);
    p.tracks[0].clips.retain(|c| c.automation.is_none());
    set(&mut p, "note", 12.0, true);
    lane(&mut p, "m1", 1.0);
    rig.snapshot(&p);
    rig.play("board delay moved by a macro's lane", 120);
    rig.tx.push(EngineMessage::Panic).unwrap();
    rig.play("board delay cleared after a panic", 120);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(1))).unwrap();
    rig.play("board delay seek", 20);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("board delay stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

// ---- r40:tymp-engine — Tympanum (ADR 0124): the modelled studio kit with every mic split
// to its own strip, then the kit changed to a recorded one while it plays (its files
// streamed in, the old kit playing until they are), the pedal moving, the Feel card's
// timing holding hits. Serially and with the pool. Not one allocation, not one free.

fn tympanum_recorded_kit(dir: &std::path::Path) -> String {
    use cantus_core::inst::tympanum::KitRef;
    use cantus_core::inst::tympanum_kit::{
        self as kitdef, ArtHits, KitHits, MicTake, RecordedKit, Take, VelLayer,
    };
    let mut files = Vec::new();
    for n in 0..3 {
        let path = dir.join(format!("hit{n}.wav"));
        let w = hound::WavSpec {
            channels: 1,
            sample_rate: 48_000,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };
        let mut wr = hound::WavWriter::create(&path, w).unwrap();
        for i in 0..96_000 {
            let e = math::exp(-(i as f32) / 6_000.0);
            wr.write_sample((math::sin(i as f32 * 0.02 * (n + 1) as f32) * 20_000.0 * e) as i16)
                .unwrap();
        }
        wr.finalize().unwrap();
        files.push(path.to_string_lossy().into_owned());
    }
    let mut def = kitdef::modelled_kit("studio").unwrap();
    def.kit = KitRef::Pack {
        pack: "rt-memory".into(),
        kit: "kit".into(),
    };
    def.modelled = false;
    def.mics.truncate(4);
    let arts = [(0u16, 36u8), (1, 38), (6, 42)]
        .iter()
        .map(|&(piece, key)| ArtHits {
            piece,
            articulation: 0,
            key,
            openness: None,
            layers: vec![VelLayer {
                lo: 1,
                hi: 127,
                curve: Vec::new(),
                power: None,
                takes: (0..3u32)
                    .map(|f| Take {
                        mics: (0..4)
                            .map(|m| MicTake {
                                mic: m,
                                file: f,
                                channel: None,
                                gain: 0.5,
                                pan: 0.0,
                                offset: 0,
                                cents: 0.0,
                                highpass: 0.0,
                            })
                            .collect(),
                    })
                    .collect(),
            }],
            chokes: Vec::new(),
            choke_ms: 70.0,
            polyphony: 0,
        })
        .collect();
    let text = def.kit.text();
    let _ = kitdef::register(RecordedKit {
        def,
        hits: KitHits { files, arts },
        log: Vec::new(),
    });
    text
}

#[test]
fn tympanum_split_and_changing_kits_never_allocates() {
    use cantus_core::clip_lanes::{ClipLane, LaneKind};
    use cantus_core::inst::tympanum::{KitRef, KIT_KEY};
    use cantus_core::inst_out::{plan, OutputPlan};
    let dir = tempfile::tempdir().unwrap();
    cantus_engine::inst::stream::hub().set_cache_dir(dir.path().join("cache"));
    let recorded = tympanum_recorded_kit(dir.path());
    let mut p = Project::new("tympanum");
    p.tempo_bpm = 120.0;
    let mut tr = p.make_track("Drums");
    let mut spec = NativeSpec::new(InstrumentKind::AcousticDrums);
    spec.set_text(KIT_KEY, Some("model:studio".into())).unwrap();
    spec.set("timing", 6.0);
    spec.set("humanize", 0.1);
    tr.instrument = InstrumentSpec::Native(spec);
    let mut clip = p.make_clip("groove", Ticks::ZERO, Ticks::beats(32));
    let mut cc = Vec::new();
    for b in 0..32i64 {
        for (k, v) in [(36u8, 110u8), (42, 80), (38, 100), (49, 90), (45, 96)] {
            if (b + k as i64) % 3 != 0 || k == 42 {
                let note = p.make_note(Ticks::beats(b), Ticks(PPQ / 4), k, v);
                clip.notes.push(note);
            }
        }
        cc.push(cantus_core::automation::AutoPoint::new(
            Ticks::beats(b),
            if b % 2 == 0 { 0.9 } else { 0.05 },
        ));
    }
    clip.lanes.push(ClipLane::new(LaneKind::Cc(4), cc));
    tr.clips.push(clip);
    p.tracks.push(tr);
    let t = p.tracks[0].id;
    // Every mic to its own strip (one undo step).
    let mut bus = CommandBus::new(p);
    let snapshot = bus.project().clone();
    let mut fresh = snapshot.clone();
    let cmd = plan(&snapshot, t, OutputPlan::EachOwn, &mut |n| {
        fresh.make_strip(n)
    })
    .unwrap();
    bus.reserve_ids(fresh.next_id);
    bus.execute(cmd, Origin::User).unwrap();
    let split = bus.project().clone();
    assert!(split.tracks[0].instrument.output_strips().len() >= 10);
    let mut changed = split.clone();
    if let InstrumentSpec::Native(n) = &mut changed.tracks[0].instrument {
        n.set_text(KIT_KEY, Some(recorded.clone())).unwrap();
    }
    assert!(KitRef::parse(&recorded).is_some());
    for (name, workers) in [("serial", None), ("pool", Some(Workers::parallel(3)))] {
        let mut rig = Rig::with(workers);
        let mut cache = SampleCache::new();
        cache.set_streaming(true);
        let mut snap = Snapshot::compile(&split, 1);
        assert!(cache.attach(&mut snap).is_empty());
        for unit in cantus_engine::inst::units_for(&snap, 48_000.0, |_, _| false) {
            rig.tx.push(EngineMessage::AddInstrument(unit)).unwrap();
        }
        let snap = Arc::new(snap);
        rig.tx
            .push(EngineMessage::Automation(AutomationRuntime::build(&snap)))
            .unwrap();
        rig.tx.push(EngineMessage::SetSnapshot(snap)).unwrap();
        rig.tx.push(EngineMessage::Play).unwrap();
        rig.play("warm", 8);
        rig.allocations.clear();
        rig.play("modelled, split", 300);
        // The kit changed while it plays: the recorded kit's files stream in.
        let mut next = Snapshot::compile(&changed, 2);
        let _ = cache.attach(&mut next);
        let next = Arc::new(next);
        rig.tx
            .push(EngineMessage::Automation(AutomationRuntime::build(&next)))
            .unwrap();
        rig.tx.push(EngineMessage::SetSnapshot(next)).unwrap();
        rig.play("kit change", 300);
        assert!(
            rig.allocations.iter().all(|(_, n)| *n == 0),
            "Tympanum allocated or freed ({name}): {:?} (the first: {} B)",
            rig.allocations,
            FIRST.with(|f| f.get())
        );
    }
}

/// r40:drums-hyb — the hybrid voice (ADR 0124's third amendment): the jazz kit playing its
/// residual, then turned generated and hybrid again while it plays, never allocates.
#[test]
fn tympanum_hybrid_never_allocates() {
    use cantus_core::inst::tympanum::voice::{HYBRID, RESIDUAL_FILE};
    use cantus_core::inst::tympanum::{KIT_KEY, VOICE_KEY};
    use cantus_dsp::tympanum_residual::{model_hash, Art, Layer, Residual, Take};
    // A residual for every key the groove plays: two layers of three takes, 100 ms each.
    let mut data = Vec::new();
    let mut arts = Vec::new();
    for (i, (key, open)) in [(36u8, 255u8), (38, 255), (42, 0), (46, 50), (49, 255)]
        .into_iter()
        .enumerate()
    {
        let mut layers = Vec::new();
        for vel in [40u8, 110] {
            let mut takes = Vec::new();
            for t in 0..3u32 {
                let start = data.len() as u32;
                data.extend(
                    (0..4_800u32).map(|n| ((n * 7 + t * 13 + i as u32) % 200) as i16 - 100),
                );
                takes.push(Take {
                    start,
                    len: 4_800,
                    scale: 1.0 / 32_768.0,
                });
            }
            layers.push(Layer {
                vel,
                rho: 0.0,
                takes,
            });
        }
        arts.push(Art { key, open, layers });
    }
    let mut r = Residual {
        rate: 48_000,
        model: model_hash(),
        arts,
        data,
        soft: Vec::new(),
    };
    r.finish();
    let bytes = r.encode();
    cantus_engine::inst::tympanum_hybrid::set_source(Arc::new(move |pack: &str, file: &str| {
        if pack == "tympanum-hybrid-jazz" && file == RESIDUAL_FILE {
            Ok(bytes.clone())
        } else {
            Err("not installed".into())
        }
    }));
    let mut p = Project::new("tympanum hybrid");
    p.tempo_bpm = 120.0;
    let mut tr = p.make_track("Drums");
    let mut spec = NativeSpec::new(InstrumentKind::AcousticDrums);
    spec.set_text(KIT_KEY, Some("model:jazz".into())).unwrap();
    spec.set_text(VOICE_KEY, Some(HYBRID.into())).unwrap();
    tr.instrument = InstrumentSpec::Native(spec);
    let mut clip = p.make_clip("groove", Ticks::ZERO, Ticks::beats(32));
    for b in 0..64i64 {
        for (k, v) in [(36u8, 110u8), (42, 80), (38, 100), (46, 70), (49, 90)] {
            if (b + k as i64) % 3 != 0 || k == 42 {
                let note = p.make_note(Ticks(b * PPQ / 2), Ticks(PPQ / 4), k, v);
                clip.notes.push(note);
            }
        }
    }
    tr.clips.push(clip);
    p.tracks.push(tr);
    let mut generated = p.clone();
    if let InstrumentSpec::Native(n) = &mut generated.tracks[0].instrument {
        n.set_text(VOICE_KEY, None).unwrap();
    }
    let mut rig = Rig::with(None);
    let snap = Snapshot::compile(&p, 1);
    for unit in cantus_engine::inst::units_for(&snap, 48_000.0, |_, _| false) {
        rig.tx.push(EngineMessage::AddInstrument(unit)).unwrap();
    }
    assert!(
        cantus_engine::inst::tympanum_hybrid::residual("jazz").is_some(),
        "the snapshot's preparation read the residual"
    );
    let snap = Arc::new(snap);
    rig.tx
        .push(EngineMessage::Automation(AutomationRuntime::build(&snap)))
        .unwrap();
    rig.tx.push(EngineMessage::SetSnapshot(snap)).unwrap();
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("warm", 8);
    rig.allocations.clear();
    rig.play("hybrid", 300);
    for (i, proj) in [&generated, &p].into_iter().enumerate() {
        let next = Arc::new(Snapshot::compile(proj, 2 + i as u64));
        rig.tx
            .push(EngineMessage::Automation(AutomationRuntime::build(&next)))
            .unwrap();
        rig.tx.push(EngineMessage::SetSnapshot(next)).unwrap();
        rig.play("voice changed", 200);
    }
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the hybrid allocated or freed: {:?} (the first: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

// fx:cribrum — Cribrum (ADR 0127) on the audio thread: both filters, every
// source moving, oversampling switched while it plays (its state cleared, its latency
// changed), the mix glided in from 0 and out to it, a seek and a stop. Not one allocation.
#[test]
fn cribrum_never_allocates() {
    let mut p = demo_project();
    let s0 = p.tracks[0].strip.unwrap();
    let mut fx = p.make_effect(EffectKind::AutoFilter);
    for (k, v) in [
        ("mix", 1.0),
        ("a.model", 1.0),
        ("a.slope", 1.0),
        ("b.on", 1.0),
        ("b.mode", 5.0),
        ("lfo.cut", 2.0),
        ("lfo.shape", 6.0),
        ("env.cut", 1.0),
        ("cur.cut", -1.0),
        ("cur.smooth", 8.0),
    ] {
        fx.spec.set(k, v).unwrap();
    }
    let id = fx.id;
    p.strip_mut(s0).unwrap().effects.push(fx);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("start", 40);
    let set = |p: &mut Project, k: &str, v: f32| {
        let e = p.strip_mut(s0).unwrap().effect_mut(id).unwrap();
        e.spec.set(k, v).unwrap();
    };
    set(&mut p, "os", 2.0);
    set(&mut p, "route", 1.0);
    rig.snapshot(&p);
    rig.play("oversampled, in parallel", 60);
    set(&mut p, "mix", 0.0);
    rig.snapshot(&p);
    rig.play("the mix out to 0", 60);
    set(&mut p, "mix", 0.6);
    set(&mut p, "lfo.sync", 0.0);
    rig.snapshot(&p);
    rig.play("back in, free", 40);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(3))).unwrap();
    rig.play("seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

// fx:lapsus — Lapsus (ADR 0129) on the audio thread: patterns switched by the
// slot and by a track's notes (each a join), a pattern with jumps, the lookahead turned on
// (its history asked for, built off the thread and swapped in, the old one handed back),
// a seek and a stop. Not one allocation.
#[test]
fn lapsus_never_allocates() {
    let mut p = demo_project();
    let s0 = p.tracks[0].strip.unwrap();
    let bass = p.tracks[1].id;
    let mut fx = p.make_effect(EffectKind::TimeShaper);
    for (k, v) in [
        ("tslot", 1.0),
        ("vslot", 12.0),
        ("tkey", 35.0),
        ("vkey", 42.0),
        ("xfade", 4.0),
    ] {
        fx.spec.set(k, v).unwrap();
    }
    fx.midi_from = Some(bass);
    let id = fx.id;
    p.strip_mut(s0).unwrap().effects.push(fx);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("start", 40);
    let set = |p: &mut Project, k: &str, v: f32| {
        let e = p.strip_mut(s0).unwrap().effect_mut(id).unwrap();
        e.spec.set(k, v).unwrap();
    };
    set(&mut p, "tslot", 16.0);
    set(&mut p, "vslot", 5.0);
    rig.snapshot(&p);
    rig.play("the roll build", 60);
    set(&mut p, "ahead", 40.0);
    set(&mut p, "mix", 0.5);
    rig.snapshot(&p);
    rig.play("lookahead: new history", 60);
    set(&mut p, "notes", 1.0);
    set(&mut p, "retrig", 1.0);
    rig.snapshot(&p);
    rig.play("notes switch and retrigger", 60);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(3))).unwrap();
    rig.play("seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

// fx:vetus — Vetus (ADR 0130) on the audio thread: every module on, each switched
// off and on again while it plays (a module that lands off is made new), the rate and the
// medium moved, the wow synced and then free, a seek and a stop. Not one allocation.
#[test]
fn vetus_never_allocates() {
    let mut p = demo_project();
    let s0 = p.tracks[0].strip.unwrap();
    let mut fx = p.make_effect(EffectKind::LoFi);
    for k in [
        "bits.on",
        "bits.dither",
        "rate.on",
        "wob.on",
        "wow.sync",
        "age.on",
        "noise.on",
        "tone.on",
    ] {
        fx.spec.set(k, 1.0).unwrap();
    }
    for (k, v) in [
        ("char", 0.4),
        ("rate.filter", 2.0),
        ("hum", 0.3),
        ("tone.medium", 3.0),
    ] {
        fx.spec.set(k, v).unwrap();
    }
    let id = fx.id;
    p.strip_mut(s0).unwrap().effects.push(fx);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("start", 40);
    let set = |p: &mut Project, k: &str, v: f32| {
        let e = p.strip_mut(s0).unwrap().effect_mut(id).unwrap();
        e.spec.set(k, v).unwrap();
    };
    for k in [
        "bits.on", "rate.on", "wob.on", "age.on", "noise.on", "tone.on",
    ] {
        set(&mut p, k, 0.0);
    }
    rig.snapshot(&p);
    rig.play("every module off", 60);
    for k in [
        "bits.on", "rate.on", "wob.on", "age.on", "noise.on", "tone.on",
    ] {
        set(&mut p, k, 1.0);
    }
    set(&mut p, "rate.hz", 3_000.0);
    set(&mut p, "tone.medium", 2.0);
    set(&mut p, "wow.sync", 0.0);
    rig.snapshot(&p);
    rig.play("back on, moved", 60);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(3))).unwrap();
    rig.play("seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

// fx:libra — Libra (ADR 0130) on the audio thread: every stage at work, the
// delays, the channel operation and the mute changed while it plays, a seek and a stop.
#[test]
fn libra_never_allocates() {
    let mut p = demo_project();
    let s0 = p.tracks[0].strip.unwrap();
    let mut fx = p.make_effect(EffectKind::Utility);
    for (k, v) in [("dc", 1.0), ("chan", 2.0), ("delay.l", 5.0), ("width", 1.5)] {
        fx.spec.set(k, v).unwrap();
    }
    let id = fx.id;
    p.strip_mut(s0).unwrap().effects.push(fx);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("start", 40);
    let set = |p: &mut Project, k: &str, v: f32| {
        let e = p.strip_mut(s0).unwrap().effect_mut(id).unwrap();
        e.spec.set(k, v).unwrap();
    };
    set(&mut p, "delay.r", 80.0);
    set(&mut p, "chan", 6.0);
    set(&mut p, "mute", 1.0);
    rig.snapshot(&p);
    rig.play("moved", 60);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(3))).unwrap();
    rig.play("seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

// fx3:tabula — Tabula (ADR 0131) on the audio thread: the guitar rig with a
// linear-phase EQ among its pedals (its lines asked for and swapped in), a footswitch on a
// latent pedal and on a latency-free one, a reorder (the dip), a pedal onto lane B (the
// split's alignment), a pedal added (built off the thread, adopted) and one taken out (faded,
// handed back), a lane on a pedal's knob, a macro over it and a lane on the macro, the board's
// levels moved, a seek and a stop. Not one allocation.
#[test]
fn tabula_never_allocates() {
    use cantus_core::fx::tabula::{guitar_rig, Macro, MacroMap, Path, Pedal, PedalId};
    let mut p = demo_project();
    p.tempo_bpm = 120.0;
    let s0 = p.tracks[0].strip.unwrap();
    let mut fx = p.make_effect(EffectKind::Board);
    fx.spec = guitar_rig();
    let mut eq = Pedal::new(PedalId(4), EffectSpec::new(EffectKind::Eq));
    for (k, v) in [("mode", 2.0), ("b0.used", 1.0), ("b0.gain", 3.0)] {
        eq.spec.set(k, v).unwrap();
    }
    fx.spec.board.as_mut().unwrap().pedals.push(eq);
    let id = fx.id;
    p.strip_mut(s0).unwrap().effects.push(fx);
    let lane = p.make_automation_clip(
        "a",
        AutoTarget::Effect {
            effect: id,
            key: "p2.feedback".into(),
        },
        Ticks::ZERO,
        Ticks::beats(8),
        vec![
            AutoPoint::new(Ticks::ZERO, 0.1),
            AutoPoint::new(Ticks::beats(4), 0.6),
        ],
    );
    p.tracks[0].clips.push(lane);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("start", 40);
    let board = |p: &mut Project| {
        p.strip_mut(s0)
            .unwrap()
            .effect_mut(id)
            .unwrap()
            .spec
            .board
            .as_mut()
            .unwrap()
            .clone()
    };
    let put = |p: &mut Project, b: Box<cantus_core::fx::tabula::Board>| {
        p.strip_mut(s0).unwrap().effect_mut(id).unwrap().spec.board = Some(b);
    };
    let mut b = board(&mut p);
    b.pedals[4].on = false;
    b.pedals[1].on = false;
    put(&mut p, b);
    rig.snapshot(&p);
    rig.play("footswitches off", 40);
    let mut b = board(&mut p);
    let d = b.pedals.remove(2);
    b.pedals.insert(0, d);
    put(&mut p, b);
    rig.snapshot(&p);
    rig.play("reorder", 40);
    let mut b = board(&mut p);
    b.pedals[3].path = Path::B;
    b.pedals[4].on = true;
    put(&mut p, b);
    rig.snapshot(&p);
    rig.play("onto lane B", 40);
    let mut b = board(&mut p);
    b.pedals
        .push(Pedal::new(PedalId(5), EffectSpec::new(EffectKind::Phaser)));
    b.pedals.remove(1);
    b.macros = vec![Macro {
        name: Some("Wah".into()),
        maps: vec![MacroMap {
            pedal: PedalId(2),
            key: "feedback".into(),
            from: 0.2,
            to: 0.7,
        }],
    }];
    put(&mut p, b);
    let m1 = p.make_automation_clip(
        "m",
        AutoTarget::Effect {
            effect: id,
            key: "m1".into(),
        },
        Ticks::ZERO,
        Ticks::beats(8),
        vec![
            AutoPoint::new(Ticks::ZERO, 0.0),
            AutoPoint::new(Ticks::beats(8), 1.0),
        ],
    );
    p.tracks[0].clips.push(m1);
    {
        let e = p.strip_mut(s0).unwrap().effect_mut(id).unwrap();
        e.spec.set("mix", 0.6).unwrap();
        e.spec.set("ab", 0.3).unwrap();
        e.spec.set("in", -3.0).unwrap();
    }
    rig.snapshot(&p);
    rig.play("added, taken out, a macro", 60);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(3))).unwrap();
    rig.play("seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

// fx3:saltus — Saltus (ADR 0132) on the audio thread: the harmony hearing the
// chords of another track (notes on and off at their samples), then every engine in turn —
// the poly vocoder, the analog divider, the clean octave, the whammy played by those notes —
// each change moving the latency, a seek and a stop. Not one allocation.
#[test]
fn saltus_never_allocates() {
    let mut p = demo_project();
    let s0 = p.tracks[0].strip.unwrap();
    let notes_from = p.tracks[1].id;
    let mut fx = p.make_effect(EffectKind::PitchShift);
    fx.midi_from = Some(notes_from);
    for (k, v) in [("mode", 1.0), ("hsrc", 1.0), ("lvl2", 0.6), ("dry", 1.0)] {
        fx.spec.set(k, v).unwrap();
    }
    let id = fx.id;
    p.strip_mut(s0).unwrap().effects.push(fx);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("harmony on the chords", 40);
    let set = |p: &mut Project, kv: &[(&str, f32)]| {
        let e = p.strip_mut(s0).unwrap().effect_mut(id).unwrap();
        for (k, v) in kv {
            e.spec.set(k, *v).unwrap();
        }
    };
    for (phase, kv) in [
        ("poly", &[("mode", 0.0), ("engine", 1.0), ("st1", 12.0)][..]),
        (
            "analog octave",
            &[("mode", 2.0), ("sub2", 0.5), ("up1", 0.4)][..],
        ),
        ("clean octave", &[("ostyle", 1.0)][..]),
        (
            "whammy by notes",
            &[
                ("mode", 3.0),
                ("engine", 0.0),
                ("wsrc", 1.0),
                ("toe", -12.0),
            ][..],
        ),
    ] {
        set(&mut p, kv);
        rig.snapshot(&p);
        rig.play(phase, 30);
    }
    rig.tx.push(EngineMessage::Seek(Ticks::beats(3))).unwrap();
    rig.play("seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

// fx3:arca — Arca (ADR 0134) on the audio thread: an amp into its cabinet, then
// every amp in turn (each built in place), the oversampling moved (the latency with it), the
// microphone moved (a new response asked for and swapped in), the cabinet off, a seek and a
// stop. Not one allocation.
#[test]
fn arca_never_allocates() {
    let mut p = demo_project();
    let s0 = p.tracks[0].strip.unwrap();
    let mut fx = p.make_effect(EffectKind::Amp);
    for (k, v) in [("model", 1.0), ("cab", 1.0), ("gain", 0.4)] {
        fx.spec.set(k, v).unwrap();
    }
    let id = fx.id;
    p.strip_mut(s0).unwrap().effects.push(fx);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("clean into its combo", 30);
    let set = |p: &mut Project, kv: &[(&str, f32)]| {
        let e = p.strip_mut(s0).unwrap().effect_mut(id).unwrap();
        for (k, v) in kv {
            e.spec.set(k, *v).unwrap();
        }
    };
    for (phase, kv) in [
        ("crunch", &[("model", 2.0), ("gain", 0.7)][..]),
        ("chime", &[("model", 3.0)][..]),
        ("high gain at 8x", &[("model", 4.0), ("os", 2.0)][..]),
        ("bass at 2x", &[("model", 5.0), ("os", 0.0)][..]),
        ("the microphone moved", &[("mic", 1.0), ("micpos", 0.8)][..]),
        ("the cabinet off", &[("cab", 0.0)][..]),
        ("no amp", &[("model", 0.0)][..]),
    ] {
        set(&mut p, kv);
        rig.snapshot(&p);
        rig.play(phase, 20);
    }
    rig.tx.push(EngineMessage::Seek(Ticks::beats(3))).unwrap();
    rig.play("seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?}",
        rig.allocations,
    );
}

// fx3:rota — Rota (ADR 0133) on the audio thread: notes of another track
// throwing the switch at their samples, the brake, the drive, a seek and a stop.
#[test]
fn rota_never_allocates() {
    let mut p = demo_project();
    let s0 = p.tracks[0].strip.unwrap();
    let notes_from = p.tracks[1].id;
    let mut fx = p.make_effect(EffectKind::Rotary);
    fx.midi_from = Some(notes_from);
    fx.spec.set("mix", 1.0).unwrap();
    let id = fx.id;
    p.strip_mut(s0).unwrap().effects.push(fx);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("switched by notes", 40);
    for (phase, kv) in [
        ("braked", &[("speed", 0.0)][..]),
        ("fast, driven", &[("speed", 2.0), ("drive", 0.7)][..]),
    ] {
        let e = p.strip_mut(s0).unwrap().effect_mut(id).unwrap();
        for (k, v) in kv {
            e.spec.set(k, *v).unwrap();
        }
        rig.snapshot(&p);
        rig.play(phase, 20);
    }
    rig.tx.push(EngineMessage::Seek(Ticks::beats(3))).unwrap();
    rig.play("seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?}",
        rig.allocations,
    );
}

// fxa:loquax — Loquax (ADR 0136) on the audio thread: the synthesiser played
// by another track's notes, then the carrier on the sidechain and swapped, 64 bands of
// order 8, the formant and the hold moving, a seek and a stop.
#[test]
fn loquax_never_allocates() {
    let mut p = demo_project();
    let s0 = p.tracks[0].strip.unwrap();
    let notes_from = p.tracks[1].id;
    let key = p.tracks[1].strip.unwrap();
    let mut fx = p.make_effect(EffectKind::Vocoder);
    fx.midi_from = Some(notes_from);
    fx.spec.set("mix", 1.0).unwrap();
    let id = fx.id;
    p.strip_mut(s0).unwrap().effects.push(fx);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("played by notes", 40);
    p.strip_mut(s0).unwrap().effect_mut(id).unwrap().sidechain = Some(key);
    for (phase, kv) in [
        (
            "keyed, both",
            &[("src", 2.0), ("bands", 64.0), ("order", 2.0)][..],
        ),
        (
            "swapped, held",
            &[("swap", 1.0), ("hold", 1.0), ("formant", 5.0)][..],
        ),
        (
            "robot",
            &[("swap", 0.0), ("hold", 0.0), ("robot", 1.0), ("uni", 7.0)][..],
        ),
    ] {
        let e = p.strip_mut(s0).unwrap().effect_mut(id).unwrap();
        for (k, v) in kv {
            e.spec.set(k, *v).unwrap();
        }
        rig.snapshot(&p);
        rig.play(phase, 20);
    }
    rig.tx.push(EngineMessage::Seek(Ticks::beats(3))).unwrap();
    rig.play("seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?}",
        rig.allocations,
    );
}

// fxa:fractus — Fractus (ADR 0137) on the audio thread: inserted empty (no
// memory), then painted while playing — its DSP asked for and taken (a pointer moved) —
// every lane and the cloud, notes playing the lanes, the pattern cleared and painted
// again, a seek and a stop.
#[test]
fn fractus_never_allocates() {
    use cantus_core::fx::fractus::{Block, Pattern};
    let mut p = demo_project();
    let s0 = p.tracks[0].strip.unwrap();
    let notes_from = p.tracks[1].id;
    let mut fx = p.make_effect(EffectKind::Glitch);
    fx.midi_from = Some(notes_from);
    let id = fx.id;
    p.strip_mut(s0).unwrap().effects.push(fx);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("empty", 20);
    let mut all = Pattern::default();
    for lane in 0..10u8 {
        all.replace(lane, &[Block::new(u16::from(lane) % 14, 2)]);
    }
    let empty: Option<Box<Pattern>> = None;
    for (phase, pattern, kv) in [
        ("painted", Some(all.clone()), &[("clevel", 0.0)][..]),
        (
            "the cloud",
            Some(all.clone()),
            &[("clevel", 0.6), ("cdens", 150.0)][..],
        ),
        (
            "notes too",
            Some(all.clone()),
            &[("trig", 2.0), ("key", 24.0)][..],
        ),
        ("cleared", empty.as_deref().cloned(), &[("trig", 0.0)][..]),
        (
            "again",
            Some(all.clone()),
            &[("rramp", 3.0), ("swing", 0.5)][..],
        ),
    ] {
        let e = p.strip_mut(s0).unwrap().effect_mut(id).unwrap();
        e.spec.fractus = pattern.map(Box::new);
        for (k, v) in kv {
            e.spec.set(k, *v).unwrap();
        }
        rig.snapshot(&p);
        rig.play(phase, 30);
    }
    rig.tx.push(EngineMessage::Seek(Ticks::beats(3))).unwrap();
    rig.play("seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?}",
        rig.allocations,
    );
}

// fxa:caelum — Caelum (ADR 0138) on the audio thread: the starting space,
// the shimmer, infinite and sustained, frozen, a new size and line count (a redesign),
// the ducking keyed by another strip, the pre-delay synced, a seek and a stop.
#[test]
fn caelum_never_allocates() {
    let mut p = demo_project();
    let s0 = p.tracks[0].strip.unwrap();
    let key = p.tracks[1].strip.unwrap();
    let mut fx = p.make_effect(EffectKind::Shimmer);
    fx.spec = cantus_core::starting::starting_spec(EffectKind::Shimmer);
    let id = fx.id;
    p.strip_mut(s0).unwrap().effects.push(fx);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("the starting space", 30);
    p.strip_mut(s0).unwrap().effect_mut(id).unwrap().sidechain = Some(key);
    for (phase, kv) in [
        ("shimmer", &[("shim", 1.0), ("pblvl", 1.0)][..]),
        (
            "infinite, its sustain moved",
            &[("inf", 1.0), ("isus", 0.4)][..],
        ),
        ("frozen", &[("freeze", 1.0)][..]),
        (
            "redesigned",
            &[("freeze", 0.0), ("inf", 0.0), ("size", 0.2), ("lines", 0.0)][..],
        ),
        (
            "keyed, synced",
            &[("duck", 18.0), ("psync", 4.0), ("bloom", 900.0)][..],
        ),
    ] {
        let e = p.strip_mut(s0).unwrap().effect_mut(id).unwrap();
        for (k, v) in kv {
            e.spec.set(k, *v).unwrap();
        }
        rig.snapshot(&p);
        rig.play(phase, 20);
    }
    rig.tx.push(EngineMessage::Seek(Ticks::beats(3))).unwrap();
    rig.play("seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?}",
        rig.allocations,
    );
}

/// fxd:contract — the X-Y pad and the formula controller (ADRs 0144, 0145) on the audio
/// thread: a pad gliding on a path with inertia, its Y through a bent range, a formula
/// with an automated knob and an LFO on another — through a new snapshot (the puck carried
/// over), a seek, a stop (they run on, stopped) and a new start. Not one allocation.
#[test]
fn controllers_never_allocate() {
    use cantus_core::modulator::*;
    let mut p = demo_project();
    p.tempo_bpm = 120.0;
    let s0 = p.tracks[0].strip.unwrap();
    let mut pad = Modulator::new(ModulatorId(p.alloc_id()), ModKind::XyPad);
    pad.routes = vec![
        ModRoute {
            target: AutoTarget::StripGain(s0),
            depth: 0.4,
        },
        ModRoute {
            target: AutoTarget::StripPan(s0),
            depth: 1.0,
        },
    ];
    if let ModSource::XyPad(x) = &mut pad.source {
        x.inertia_ms = 150.0;
        x.path = Some(XyPath {
            points: vec![[0.1, 0.9], [0.8, 0.2], [0.5, 0.6]],
            beats: 2.0,
            smooth: true,
        });
        x.play_path = true;
        x.links = vec![RouteLink {
            target: AutoTarget::StripPan(s0),
            output: 1,
            range: Some(RouteRange {
                from: -0.5,
                to: 0.5,
                curve: 0.3,
            }),
        }];
    }
    let mut formula = Modulator::new(ModulatorId(p.alloc_id()), ModKind::Formula);
    formula.routes.push(ModRoute {
        target: AutoTarget::MasterWidth,
        depth: -0.3,
    });
    let fid = formula.id;
    let mut lfo = Modulator::new(ModulatorId(p.alloc_id()), ModKind::Lfo);
    lfo.routes.push(ModRoute {
        target: AutoTarget::ModInput {
            modulator: fid,
            input: 0,
        },
        depth: 0.5,
    });
    let knob = p.make_automation_clip(
        "b",
        AutoTarget::ModInput {
            modulator: fid,
            input: 1,
        },
        Ticks::ZERO,
        Ticks::beats(8),
        vec![
            cantus_core::automation::AutoPoint::new(Ticks::ZERO, 0.1),
            cantus_core::automation::AutoPoint::new(Ticks::beats(8), 0.9),
        ],
    );
    p.tracks[0].clips.push(knob);
    p.master.modulators.extend([pad, formula, lfo]);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("controllers start", 30);
    if let ModSource::XyPad(x) = &mut p.master.modulators[0].source {
        x.inertia_ms = 400.0;
    }
    rig.snapshot(&p);
    rig.play("controllers new snapshot", 30);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(3))).unwrap();
    rig.play("controllers seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("controllers stopped", 20);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("controllers play again", 10);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

/// fxb — play `p`, then each phase's settings on effect `id` of strip `s0`, a seek and a
/// stop, and require that the audio thread allocated nothing.
fn fxb_phases(
    mut p: Project,
    s0: StripId,
    id: EffectId,
    phases: &[(&'static str, &[(&str, f32)])],
    edit: impl Fn(&mut cantus_core::EffectSlot, usize),
) {
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("the starting preset", 30);
    for (n, (phase, kv)) in phases.iter().enumerate() {
        let e = p.strip_mut(s0).unwrap().effect_mut(id).unwrap();
        for (k, v) in *kv {
            e.spec.set(k, *v).unwrap();
        }
        edit(e, n);
        rig.snapshot(&p);
        rig.play(phase, 20);
    }
    rig.tx.push(EngineMessage::Seek(Ticks::beats(3))).unwrap();
    rig.play("seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?}",
        rig.allocations,
    );
}

// fxb:vinculum — Vinculum (ADR 0139) on the audio thread: the glue, each
// model, the colour at 2×, the external key routed and the side chain's high-pass.
#[test]
fn vinculum_never_allocates() {
    let mut p = demo_project();
    let s0 = p.tracks[0].strip.unwrap();
    let key = p.tracks[1].strip.unwrap();
    let mut fx = p.make_effect(EffectKind::BusCompressor);
    fx.spec = cantus_core::starting::starting_spec(EffectKind::BusCompressor);
    let id = fx.id;
    p.strip_mut(s0).unwrap().effects.push(fx);
    fxb_phases(
        p,
        s0,
        id,
        &[
            ("opto limit", &[("model", 1.0), ("char", 1.0)]),
            (
                "vari-mu, colour",
                &[("model", 2.0), ("colour", 1.0), ("time", 5.0)],
            ),
            (
                "keyed, high-passed",
                &[("model", 0.0), ("hpf", 200.0), ("mix", 0.5)],
            ),
        ],
        |e, n| {
            if n == 2 {
                e.sidechain = Some(key);
            }
        },
    );
}

// fxb:lenis — Lenis (ADR 0140) on the audio thread: gentle, then every
// quality (a change resets the DSP and its latency moves), each channel mode, the focus's
// bands, the delta.
#[test]
fn lenis_never_allocates() {
    let mut p = demo_project();
    let s0 = p.tracks[0].strip.unwrap();
    let mut fx = p.make_effect(EffectKind::ResonanceSuppressor);
    fx.spec = cantus_core::starting::starting_spec(EffectKind::ResonanceSuppressor);
    let id = fx.id;
    p.strip_mut(s0).unwrap().effects.push(fx);
    fxb_phases(
        p,
        s0,
        id,
        &[
            (
                "precise, mid/side",
                &[("qual", 2.0), ("chan", 2.0), ("curve", 1.0)],
            ),
            (
                "fast, independent",
                &[("qual", 0.0), ("chan", 1.0), ("depth", 1.0)],
            ),
            (
                "bands, delta",
                &[("b0on", 1.0), ("b3on", 1.0), ("b3amt", 1.0), ("delta", 1.0)],
            ),
        ],
        |_, _| {},
    );
}

// fxb:cedo — Cedo (ADR 0141) on the audio thread: the pump on the tempo, a
// drawn shape, the notes of another track, the sidechain with a filtered RMS key and the
// lookahead, the lows split at linear phase.
#[test]
fn cedo_never_allocates() {
    use cantus_core::fx::cedo::Shape;
    use cantus_core::fx::lapsus::Point;
    let mut p = demo_project();
    let s0 = p.tracks[0].strip.unwrap();
    let key = p.tracks[1].strip.unwrap();
    let notes_from = p.tracks[1].id;
    let mut fx = p.make_effect(EffectKind::Ducker);
    fx.spec = cantus_core::starting::starting_spec(EffectKind::Ducker);
    let id = fx.id;
    p.strip_mut(s0).unwrap().effects.push(fx);
    fxb_phases(
        p,
        s0,
        id,
        &[
            (
                "a drawn shape, swung eighths",
                &[("div", 11.0), ("swing", 0.5)],
            ),
            ("notes of another track", &[("trig", 2.0), ("vel", 1.0)]),
            (
                "keyed, filtered, ahead",
                &[("trig", 0.0), ("kfilt", 2.0), ("det", 1.0), ("look", 10.0)],
            ),
            ("lows at linear phase", &[("band", 1.0), ("xover", 1.0)]),
        ],
        |e, n| match n {
            0 => {
                e.spec.cedo = Some(Box::new(Shape {
                    points: vec![
                        Point::new(0.0, 1.0),
                        Point::new(0.3, 0.2).bend(0.5),
                        Point::new(0.5, 0.0).shape(2),
                    ],
                }))
            }
            1 => e.midi_from = Some(notes_from),
            2 => e.sidechain = Some(key),
            _ => {}
        },
    );
}

// fxc:purus — Purus (ADR 0142) on the audio thread: the starting de-hum, the
// gentle mode switched on (its latency changes), the de-click and de-crackle, the
// de-reverb estimating, every delta, a seek and a stop.
#[test]
fn purus_never_allocates() {
    let mut p = demo_project();
    let s0 = p.tracks[0].strip.unwrap();
    let mut fx = p.make_effect(EffectKind::Repair);
    fx.spec = cantus_core::starting::starting_spec(EffectKind::Repair);
    let id = fx.id;
    p.strip_mut(s0).unwrap().effects.push(fx);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("the starting de-hum", 30);
    for (phase, kv) in [
        (
            "gentle",
            &[("hgentle", 1.0), ("hharm", 16.0), ("hmode", 2.0)][..],
        ),
        (
            "de-click",
            &[("con", 1.0), ("csens", 0.7), ("crackle", 0.6)][..],
        ),
        (
            "de-reverb",
            &[("von", 1.0), ("vdecay", 1.0), ("vamount", 20.0)][..],
        ),
        (
            "deltas",
            &[("hdelta", 1.0), ("cdelta", 1.0), ("vdelta", 1.0)][..],
        ),
        ("off", &[("hon", 0.0), ("con", 0.0), ("von", 0.0)][..]),
    ] {
        let e = p.strip_mut(s0).unwrap().effect_mut(id).unwrap();
        for (k, v) in kv {
            e.spec.set(k, *v).unwrap();
        }
        rig.snapshot(&p);
        rig.play(phase, 20);
    }
    rig.tx.push(EngineMessage::Seek(Ticks::beats(3))).unwrap();
    rig.play("seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?}",
        rig.allocations,
    );
}

// fxc:comparatio — Comparatio (ADR 0143) on the master, on the audio thread:
// a reference asked for and supplied (the live answer), heard with each match, a blind
// trial, locked and looped, swapped for another while it is heard (it waits for the mix),
// taken away, a seek and a stop. Letting a reference go only counts down (the store keeps
// its sibling).
#[test]
fn comparatio_never_allocates() {
    use cantus_engine::fx::comparatio_store::insert_for_test;
    let n = 48_000 * 20;
    let tone = |f: f32| -> Vec<f32> {
        (0..n)
            .map(|i| 0.2 * cantus_dsp::math::sin(i as f32 / 48_000.0 * f * std::f32::consts::TAU))
            .collect()
    };
    let _a = insert_for_test("references/rt a.wav", 48_000, tone(110.0), tone(110.0));
    let _b = insert_for_test("references/rt b.wav", 48_000, tone(165.0), tone(165.0));
    let mut p = demo_project();
    let mut fx = p.make_effect(EffectKind::Reference);
    fx.spec.ir = Some(Box::new(cantus_core::IrFile::new("references/rt a.wav")));
    let id = fx.id;
    p.master.effects.push(fx);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("the mix, the reference beside it", 30);
    for (phase, kv) in [
        ("the reference", &[("listen", 1.0)][..]),
        ("short-term", &[("match", 1.0), ("offset", -2.0)][..]),
        ("by hand", &[("match", 2.0)][..]),
        (
            "blind",
            &[("listen", 2.0), ("seed", 7.0), ("trial", 3.0)][..],
        ),
        (
            "locked",
            &[("listen", 1.0), ("sync", 1.0), ("soff", 2.0)][..],
        ),
        (
            "looped",
            &[("sync", 2.0), ("lstart", 1.0), ("lend", 3.0)][..],
        ),
    ] {
        let e = p.master.effects.iter_mut().find(|e| e.id == id).unwrap();
        for (k, v) in kv {
            e.spec.set(k, *v).unwrap();
        }
        rig.snapshot(&p);
        rig.play(phase, 20);
    }
    let e = p.master.effects.iter_mut().find(|e| e.id == id).unwrap();
    e.spec.ir = Some(Box::new(cantus_core::IrFile::new("references/rt b.wav")));
    rig.snapshot(&p);
    rig.play("swapped while heard", 30);
    // fxc:comparatio — the owner, 2026-11-17: another reference compared that must be read
    // from disk first: while it is read the snapshot names none (the store's prepare), so the
    // unit fades to the mix and lets the old one go; when it is in, the next snapshot names
    // it and it fades in. Nothing allocated, freed or waited for here.
    let e = p.master.effects.iter_mut().find(|e| e.id == id).unwrap();
    e.spec.ir = None;
    rig.snapshot(&p);
    rig.play("another being read: the mix", 20);
    let _c = insert_for_test("references/rt c.wav", 48_000, tone(220.0), tone(220.0));
    let e = p.master.effects.iter_mut().find(|e| e.id == id).unwrap();
    e.spec.ir = Some(Box::new(cantus_core::IrFile::new("references/rt c.wav")));
    rig.snapshot(&p);
    rig.play("it arrived: faded in", 30);
    let e = p.master.effects.iter_mut().find(|e| e.id == id).unwrap();
    e.spec.ir = None;
    rig.snapshot(&p);
    rig.play("taken away", 20);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(3))).unwrap();
    rig.play("seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?}",
        rig.allocations,
    );
}

/// fx/final — the idle snap at `Play` (`Processor::snap_idle_synths`, every Firmus and
/// every native instrument that sounds no voice, reset as new after a second of silence): a
/// track of each native kind and a Firmus one, silent over a second, configured again while
/// stopped (their glides under way), played from stop, stopped and played from stop again.
/// Not one allocation.
#[test]
fn the_idle_snap_at_play_never_allocates() {
    let song = |gain: f32| {
        let mut p = Project::new("idle snap");
        p.tempo_bpm = 120.0;
        for kind in InstrumentKind::ALL {
            let mut t = p.make_track(format!("{kind:?}"));
            let mut spec = NativeSpec::new(kind);
            for info in kind.params().iter().filter(|i| !i.stepped).take(6) {
                spec.params
                    .insert(info.key.into(), info.min + (info.max - info.min) * gain);
            }
            t.instrument = InstrumentSpec::Native(spec);
            let mut clip = p.make_clip("n", Ticks::ZERO, Ticks::beats(4));
            clip.notes
                .push(p.make_note(Ticks::beats(1), Ticks::beats(1), 60, 100));
            t.clips.push(clip);
            p.tracks.push(t);
        }
        let mut f = p.make_track("Firmus");
        f.instrument.firmus_mut().expect("Firmus").cutoff_hz = 300.0 + 10_000.0 * gain;
        p.tracks.push(f);
        p
    };
    let (a, b) = (song(0.3), song(0.7));
    cantus_engine::inst::chorda::ensure(cantus_engine::inst::chorda::reference(), 48_000.0);
    let mut rig = Rig::new();
    let snap = Snapshot::compile(&a, 1);
    for unit in cantus_engine::inst::units_for(&snap, 48_000.0, |_, _| false) {
        rig.tx.push(EngineMessage::AddInstrument(unit)).unwrap();
    }
    rig.snapshot(&a);
    // Over a second stopped and silent: at `Play` each unit is also reset as new.
    rig.play("idle snap: settle", 100);
    rig.allocations.clear();
    rig.snapshot(&b);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("idle snap: configured again, played from stop", 30);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("idle snap: stop", 4);
    rig.snapshot(&a);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("idle snap: played from stop again", 10);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the idle snap allocated or freed: {:?} (the first: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

/// r41:pedals — Fragor's five circuits as pedals of their own (ADR 0152), each at its heavy
/// settings on the lead's strip, a lane taking its circuit out and in, one moving its
/// oversampling across 2x, 4x and 8x (the circuits rebuilt in place) and one its first knob;
/// played, sought, looped and stopped. Not one allocation.
#[test]
fn fragors_circuits_as_pedals_never_allocate() {
    let mut p = demo_project();
    p.tempo_bpm = 120.0;
    p.loop_region = Some(LoopRegion {
        start: Ticks::beats(1),
        end: Ticks::beats(3),
    });
    p.loop_enabled = true;
    let s0 = p.tracks[0].strip.unwrap();
    for kind in cantus_core::fx::fragor_pedal::KINDS {
        let mut slot = p.make_effect(kind);
        slot.spec = support::heavy::heavy(kind);
        let id = slot.id;
        p.strip_mut(s0).unwrap().effects.push(slot);
        let c = kind.fragor_circuit().unwrap();
        for (key, a, b) in [
            (cantus_core::fx::fragor_pedal::switch(c), 1.0, 0.0),
            ("os", 0.0, 1.0),
            (cantus_core::fx::fragor_pedal::knobs(c)[0], 0.2, 0.9),
        ] {
            let target = AutoTarget::Effect {
                effect: id,
                key: key.into(),
            };
            let points = vec![
                AutoPoint::new(Ticks::ZERO, a),
                AutoPoint::new(Ticks::beats(2), b),
                AutoPoint::new(Ticks::beats(4), a),
            ];
            let clip = p.make_automation_clip("a", target, Ticks::ZERO, Ticks::beats(8), points);
            p.tracks[0].clips.push(clip);
        }
    }
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.play("pedals: settle", 4);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("pedals: play", 60);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(2))).unwrap();
    rig.play("pedals: a seek, then the loop's wraps", 120);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("pedals: stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
} // r41:pedals

/// r42:tuning — an MTS-ESP master whose table moves every read (ADR 0156): the stand-in a
/// test can hand the engine.
#[derive(Debug, Default)]
struct MovingMaster(std::sync::atomic::AtomicU32);

impl cantus_engine::tuning::ExternalTuning for MovingMaster {
    fn read(&self, out: &mut cantus_core::tuning::TuningTable) -> bool {
        let n = self.0.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        for (k, o) in out.0.iter_mut().enumerate() {
            *o = ((k as u32 + n) % 7) as f32 * 0.01 - 0.03;
        }
        true
    }
}

/// r42:tuning (ADR 0155, 0156) — a project in the MTS-ESP master's tuning: each live block
/// reads the master's table and hands it to every pitched instrument (Firmus, Calor,
/// Exemplar, Organum, Gravis) while they play; a tuned snapshot installed while playing. Not
/// one allocation.
#[test]
fn the_mts_esp_refresh_and_a_tuning_never_allocate() {
    let mut p = Project::new("tuned");
    p.tuning = cantus_core::tuning::Tuning {
        system: cantus_core::tuning::TuningSystem::External,
        ..Default::default()
    };
    let kinds = [
        None,
        Some(InstrumentKind::Analog),
        Some(InstrumentKind::Sampler),
        Some(InstrumentKind::Organ),
        Some(InstrumentKind::Bass),
    ];
    for kind in kinds {
        let mut tr = p.make_track("tuned");
        if let Some(k) = kind {
            tr.instrument = InstrumentSpec::Native(NativeSpec::new(k));
        }
        let mut clip = p.make_clip("c", Ticks::ZERO, Ticks::beats(16));
        for i in 0..16 {
            let n = p.make_note(
                Ticks::beats(i),
                Ticks::QUARTER,
                48 + (i as u8 * 5) % 24,
                100,
            );
            clip.notes.push(n);
        }
        tr.clips.push(clip);
        p.tracks.push(tr);
    }
    let mut rig = Rig::new();
    let snap = Snapshot::compile(&p, 1);
    for unit in cantus_engine::inst::units_for(&snap, 48_000.0, |_, _| false) {
        rig.tx.push(EngineMessage::AddInstrument(unit)).unwrap();
    }
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("warm", 8);
    rig.allocations.clear();
    // r42 fix-engine (review correctness 9): the link arrives while counting — the "no
    // MTS-ESP" it replaces is freed by nobody on the audio thread. The handle keeps the link
    // alive (as `EngineHandle::set_external_tuning` does).
    let link: Arc<dyn cantus_engine::tuning::ExternalTuning> = Arc::new(MovingMaster::default());
    rig.tx
        .push(EngineMessage::SetExternalTuning(link.clone()))
        .unwrap();
    rig.play("following the master", 120);
    // A project tuning of its own installed while playing (the table built off the thread).
    p.tuning = cantus_core::tuning::Tuning {
        a4_hz: 415.0,
        system: cantus_core::tuning::TuningSystem::Temperament {
            id: cantus_core::tuning::Temperament::WerckmeisterIii,
            key: 3,
            follow_song_key: false,
        },
        map: None,
    };
    rig.snapshot(&p);
    rig.play("a temperament installed", 60);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the tuning allocated: {:?}",
        rig.allocations
    );
    drop(link);
}

/// r42:strings-rec — the note's articulation on the audio thread (ADR 0158): an Exemplar of
/// articulation zones (a sustain crossfaded on the mod wheel, a pizzicato) with the scripted
/// legato on plays a line whose notes carry their articulations — a slur by overlap, a
/// pizzicato, a mod-wheel swell from the clip's lane — with three workers: not one
/// allocation on the callback or a worker.
#[test]
fn articulated_notes_never_allocate() {
    use cantus_core::clip_lanes::{ClipLane, LaneKind};
    use cantus_core::note_art::{Articulation, NoteArt};
    let mut p = Project::new("arts");
    p.tempo_bpm = 120.0;
    let mut spec = NativeSpec::new(InstrumentKind::Sampler);
    for (n, (art, lo, hi)) in [
        (1.0f32, 0.0f32, 127.0f32),
        (1.0, 127.0, 127.0),
        (5.0, 0.0, 0.0),
    ]
    .into_iter()
    .enumerate()
    {
        spec.set(&format!("z{n}.gen"), 1.0 + n as f32);
        spec.set(&format!("z{n}.mode"), 2.0);
        spec.set(&format!("z{n}.art"), art);
        if n < 2 {
            spec.set(&format!("z{n}.xfcc"), 1.0);
            spec.set(&format!("z{n}.xfinlo"), 0.0);
            spec.set(&format!("z{n}.xfinhi"), lo);
            spec.set(&format!("z{n}.xfoutlo"), hi.min(lo));
            spec.set(&format!("z{n}.xfouthi"), 127.0);
        }
    }
    spec.set("legato", 1.0);
    spec.set("legato.skip", 40.0);
    let mut tr = p.make_track("Strings");
    tr.instrument = InstrumentSpec::Native(spec);
    let mut clip = p.make_clip("line", Ticks::ZERO, Ticks::beats(8));
    for i in 0..8i64 {
        let mut n = p.make_note(
            Ticks::beats(i),
            Ticks::beats(1) + Ticks(60),
            50 + i as u8,
            90,
        );
        n.set_art(Some(NoteArt {
            articulation: if i % 4 == 3 {
                Articulation::Pizzicato
            } else {
                Articulation::Legato
            },
            bow: None,
            start: None,
            part: None,
            string: None,
        }));
        clip.notes.push(n);
    }
    clip.lanes.push(ClipLane::new(
        LaneKind::Cc(1),
        vec![
            AutoPoint::new(Ticks::ZERO, 0.1),
            AutoPoint::new(Ticks::beats(8), 1.0),
        ],
    ));
    tr.clips.push(clip);
    p.tracks.push(tr);
    let mut rig = Rig::with(Some(Workers::parallel(3)));
    let snap = Snapshot::compile(&p, 1);
    for unit in cantus_engine::inst::units_for(&snap, 48_000.0, |_, _| false) {
        rig.tx.push(EngineMessage::AddInstrument(unit)).unwrap();
    }
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("warm", 20);
    rig.allocations.clear();
    rig.play("the line", 400);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "articulated notes allocated or freed: {:?} (the first: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

/// r48:motor — notes with a chance, repeats, a pan and a fine pitch (ADR 0188) on the audio
/// thread: Pulsus, an Exemplar, a Tympanum and a synth, looped so the draw changes, with
/// three workers: not one allocation on the callback or a worker.
#[test]
fn notes_with_a_step_never_allocate() {
    use cantus_core::note_step::NoteStep;
    let mut p = Project::new("steps");
    p.tempo_bpm = 120.0;
    let mut sampler = NativeSpec::new(InstrumentKind::Sampler);
    sampler.set("z0.gen", 1.0);
    sampler.set("z0.mode", 2.0);
    let mut kit = NativeSpec::new(InstrumentKind::AcousticDrums);
    kit.set_text(
        cantus_core::inst::tympanum::KIT_KEY,
        Some("model:studio".into()),
    )
    .unwrap();
    for inst in [
        InstrumentSpec::Pulsus(PulsusParams::default()),
        InstrumentSpec::Native(sampler),
        InstrumentSpec::Native(kit),
        InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Wavetable)),
    ] {
        let mut t = p.make_track("T");
        t.instrument = inst;
        let mut c = p.make_clip("line", Ticks::ZERO, Ticks::beats(4));
        for i in 0..16i64 {
            let mut n = p.make_note(Ticks(i * PPQ / 4), Ticks(PPQ / 5), 38, 90);
            n.step = Some(NoteStep {
                chance: 70,
                repeat: 1 + (i % 4) as u8,
                pan: (i * 12 - 96) as i8,
                fine: (i * 10 - 80) as i8,
            });
            c.notes.push(n);
        }
        t.clips.push(c);
        p.tracks.push(t);
    }
    p.loop_enabled = true;
    p.loop_region = Some(LoopRegion {
        start: Ticks::ZERO,
        end: Ticks::beats(2),
    });
    let mut rig = Rig::with(Some(Workers::parallel(3)));
    let snap = Snapshot::compile(&p, 1);
    for unit in cantus_engine::inst::units_for(&snap, 48_000.0, |_, _| false) {
        rig.tx.push(EngineMessage::AddInstrument(unit)).unwrap();
    }
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("warm", 20);
    rig.allocations.clear();
    rig.play("the steps", 800);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "notes with a step allocated or freed: {:?} (the first: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

/// r42 fix2-arcus — one Arcus run on the audio thread and the pool, for both tests below:
/// two tracks of `tracks`' settings, each with a route from the mod wheel to the body's size
/// and to its ring, playing a line whose notes carry their own articulations (a sustain up-bow,
/// a tremolo slurred out of it, a staccato, a pizzicato, a legato after it), in Werckmeister
/// III at A415; a live note on the first; the mod wheel swept live; the first track's
/// instrument switched to `switch` inside the same instance (its voices to another rate:
/// `enter_rate`, `set_rate`) while it plays; the project moved to the MTS-ESP master's tuning
/// (refreshed every block); a seek and a stop. Not one allocation, not one free.
fn arcus_rig(tracks: [(&str, Vec<(&str, f32)>); 2], keys: [u8; 5], live: u8, switch: f32) {
    use cantus_core::inst::modulation::SLOTS;
    use cantus_core::note_art::{Articulation, Bow, NoteArt};
    for workers in [None, Some(Workers::parallel(3))] {
        let mut p = demo_project();
        p.tempo_bpm = 120.0;
        p.tuning = cantus_core::tuning::Tuning {
            a4_hz: 415.0,
            system: cantus_core::tuning::TuningSystem::Temperament {
                id: cantus_core::tuning::Temperament::WerckmeisterIii,
                key: 3,
                follow_song_key: false,
            },
            map: None,
        };
        let mut ids = Vec::new();
        for (name, set) in &tracks {
            let mut t = p.make_track(*name);
            ids.push(t.id);
            let mut spec = NativeSpec::new(InstrumentKind::BowedString);
            for (k, v) in set {
                spec.set(k, *v).unwrap();
            }
            for (slot, dst, amt) in [(8usize, "body.size", 0.6f32), (9, "body.ring", -0.5)] {
                let k = SLOTS[slot];
                spec.set_text(k.src, Some("mw".into())).unwrap();
                spec.set_text(k.dst, Some(dst.into())).unwrap();
                spec.set(k.amt, amt).unwrap();
                spec.set(k.on, 1.0).unwrap();
            }
            t.instrument = InstrumentSpec::Native(spec);
            let mut c = p.make_clip("line", Ticks::ZERO, Ticks::beats(8));
            let arts = [
                (Articulation::Sustain, Some(Bow::Up)),
                (Articulation::Tremolo, None),
                (Articulation::Staccato, None),
                (Articulation::Pizzicato, None),
                (Articulation::Legato, None),
            ];
            let times = [(0i64, 3i64), (2, 2), (4, 1), (5, 2), (6, 2)];
            for ((key, (b, len)), (a, bow)) in keys.iter().zip(times).zip(arts) {
                let mut n = p.make_note(Ticks::beats(b), Ticks::beats(len), *key, 90);
                n.set_art(Some(NoteArt {
                    articulation: a,
                    bow,
                    start: None,
                    part: None,
                    string: None,
                }));
                c.notes.push(n);
            }
            t.clips.push(c);
            p.tracks.push(t);
        }
        let pool = workers.is_some();
        let mut rig = Rig::with(workers);
        let snap = Snapshot::compile(&p, 1);
        for u in cantus_engine::inst::units_for(&snap, 48_000.0, |_, _| false) {
            rig.tx.push(EngineMessage::AddInstrument(u)).unwrap();
        }
        rig.snapshot(&p);
        rig.tx.push(EngineMessage::Play).unwrap();
        rig.play("arcus start", 40);
        rig.tx
            .push(EngineMessage::SetLiveTrack(Some(ids[0])))
            .unwrap();
        rig.tx
            .push(EngineMessage::NoteOn {
                track: ids[0],
                pitch: live,
                velocity: 110,
            })
            .unwrap();
        // The mod wheel swept: the body's size and ring move under the notes.
        for step in 0..12u8 {
            rig.tx
                .push(EngineMessage::Midi(MidiEvent {
                    status: 0xB0,
                    data1: 1,
                    data2: step * 10,
                }))
                .unwrap();
            rig.play("arcus body modulated", 2);
        }
        rig.tx
            .push(EngineMessage::NoteOff {
                track: ids[0],
                pitch: live,
            })
            .unwrap();
        // Another instrument in the same instance, while it plays.
        let first = p.tracks.iter().position(|t| t.id == ids[0]).unwrap();
        if let InstrumentSpec::Native(spec) = &mut p.tracks[first].instrument {
            spec.set("inst", switch).unwrap();
        }
        rig.snapshot(&p);
        rig.play("arcus instrument switched", 40);
        // The MTS-ESP master's tuning, read every block.
        let link: Arc<dyn cantus_engine::tuning::ExternalTuning> =
            Arc::new(MovingMaster::default());
        rig.tx
            .push(EngineMessage::SetExternalTuning(link.clone()))
            .unwrap();
        p.tuning = cantus_core::tuning::Tuning {
            system: cantus_core::tuning::TuningSystem::External,
            ..Default::default()
        };
        rig.snapshot(&p);
        rig.tx.push(EngineMessage::Seek(Ticks::ZERO)).unwrap();
        rig.play("arcus following the master", 60);
        rig.tx.push(EngineMessage::Seek(Ticks::beats(3))).unwrap();
        rig.play("arcus seek", 30);
        rig.tx.push(EngineMessage::Stop).unwrap();
        rig.play("arcus stopped", 20);
        assert!(
            rig.allocations.iter().all(|(_, n)| *n == 0),
            "pool {pool}: the audio thread allocated or freed: {:?} (first: {} B)",
            rig.allocations,
            FIRST.with(|f| f.get())
        );
        drop(link);
    }
}

/// r42:arcus — Arcus (ADR 0157) on the audio thread and the pool: a cello slurring and
/// re-bowing, a pizzicato double bass in poly, live notes, a seek and a stop — and (r42
/// fix2-arcus) the notes' own articulations, a modulated body, a temperament, the MTS-ESP
/// refresh and the cello switched to the violin in the same instance — not one allocation,
/// not one free.
#[test]
fn an_arcus_never_allocates() {
    arcus_rig(
        [
            ("Cello", vec![("mode", 2.0f32)]),
            (
                "Bass pizz",
                vec![("inst", 1.0), ("tech", 1.0), ("mode", 0.0)],
            ),
        ],
        [50, 53, 57, 55, 59],
        62,
        2.0,
    );
}

/// r42:arcus-upper — the violin and the viola (ADR 0157's amendment): their voices at 4×
/// and 2× with the way back, their measured body, on the audio thread and the pool — and
/// (r42 fix2-arcus) the same articulations, modulation and tunings, the violin switched to
/// the cello (its voices back to 1×) — not one allocation, not one free.
#[test]
fn an_arcus_violin_and_viola_never_allocate() {
    arcus_rig(
        [
            ("Violin", vec![("inst", 2.0f32), ("mode", 2.0)]),
            (
                "Viola pizz",
                vec![("inst", 3.0), ("tech", 1.0), ("mode", 0.0)],
            ),
        ],
        [74, 77, 81, 79, 83],
        88,
        0.0,
    );
} // r42:arcus-upper

/// r42 fiddle (ADR 0164) — the country fiddle: one bow on two strings (the clip's overlapping
/// notes on two strings bowed together, the strings the bow leaves ringing), the open strings
/// in sympathy, the grit, the steel set, the just double stops — on the audio thread and the
/// pool, with the same articulations, modulation and tunings, the fiddle switched to the
/// cello in the same instance — not one allocation, not one free.
#[test]
fn an_arcus_fiddle_never_allocates() {
    let fiddle = |extra: f32| {
        vec![
            ("inst", 2.0f32),
            ("mode", 2.0),
            ("bow.pair", 1.0),
            ("sym", 1.0 + extra),
            ("bow.grit", 1.0),
            ("bow.bite", 0.8),
            ("steel", 1.0),
            ("dstop.just", 0.6),
        ]
    };
    arcus_rig(
        [("Fiddle", fiddle(0.0)), ("Fiddle 2", fiddle(0.5))],
        [69, 76, 81, 74, 79],
        62,
        0.0,
    );
}

// ---- r47:inserts — chains past ten (ADR 0181) ----------------------------------------------

/// r47:inserts — `n` inserts on `host`: saturators, every fifth a limiter (latent), every
/// seventh an EQ with a band in use, so compensation, the slot mix and a keyed compressor
/// all run past the tenth place.
fn long_chain(p: &mut Project, host: StripId, n: usize, key: Option<StripId>) -> Vec<EffectId> {
    (0..n)
        .map(|i| {
            let mut slot = match i % 7 {
                3 => p.make_effect(EffectKind::Limiter),
                5 => {
                    let mut c = p.make_effect(EffectKind::Compressor);
                    c.sidechain = key;
                    c
                }
                6 => eq_slot(p, &[("b0.used", 1.0), ("b0.gain", 2.0)]),
                _ => {
                    let mut s = p.make_effect(EffectKind::Saturator);
                    s.spec.set("drive", 1.0);
                    s
                }
            };
            slot.mix = if i % 4 == 1 { 0.6 } else { 1.0 };
            let id = slot.id;
            p.effects_of_mut(host).unwrap().push(slot);
            id
        })
        .collect()
}

/// r47:inserts — 32 inserts on a strip and 16 on the master, played on the pool: edited
/// past the tenth place (a bypass, the slot mix, a move from the 30th to the 2nd, one taken
/// out), the chain switched off and on, sought and stopped. Not one allocation.
#[test]
fn thirty_two_inserts_never_allocate() {
    let mut p = demo_project();
    let lead = p.tracks[0].strip.unwrap();
    let key = p.tracks[1].strip;
    let ids = long_chain(&mut p, lead, 32, key);
    long_chain(&mut p, StripId::MASTER, 16, None);
    let mut rig = Rig::with(Some(Workers::parallel(2)));
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("32 inserts start", 20);
    assert_eq!(rig.p.chain_room(), 32);
    // The profiler's room came with it: every insert timed in its own place (ADR 0181 §2).
    assert_eq!(rig.p.profiler().cap(), 32);
    assert!(rig.p.profiler().totals().any(
        |(n, ns)| matches!(n, cantus_engine::profile::Node::Insert(_, i) if i >= 20) && ns > 0
    ));
    assert_eq!(rig.p.stats().cells_waiting, 0, "installed");
    p.effect_mut(lead, ids[20]).unwrap().bypass = true;
    p.effect_mut(lead, ids[25]).unwrap().mix = 0.3;
    rig.snapshot(&p);
    rig.play("bypass and mix past ten", 10);
    let chain = p.effects_of_mut(lead).unwrap();
    let moved = chain.remove(29);
    chain.insert(1, moved);
    chain.remove(15);
    rig.snapshot(&p);
    rig.play("moved and taken out past ten", 10);
    p.strip_mut(lead).unwrap().fx_enabled = false;
    rig.snapshot(&p);
    rig.play("chain off", 6);
    p.strip_mut(lead).unwrap().fx_enabled = true;
    rig.snapshot(&p);
    rig.play("chain on", 6);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(1))).unwrap();
    rig.play("seek", 6);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("stop", 4);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

/// r47:inserts — a chain of ten grown to eleven while it plays (its room sent ahead, as the
/// backend does), then to seventeen with the room only sent when the engine asks: the room
/// swapped in between passes, the old one handed back. Not one allocation.
#[test]
fn a_chain_growing_from_ten_to_eleven_while_playing_never_allocates() {
    let mut p = demo_project();
    let lead = p.tracks[0].strip.unwrap();
    long_chain(&mut p, lead, 10, None);
    let mut rig = Rig::with(Some(Workers::parallel(2)));
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("ten inserts", 20);
    assert_eq!(rig.p.chain_room(), 10);
    long_chain(&mut p, lead, 1, None);
    rig.snapshot(&p);
    rig.play("grown to eleven, its room sent ahead", 20);
    assert_eq!(rig.p.chain_room(), 16);
    assert_eq!(rig.p.profiler().cap(), 16, "the profiler's room with it");
    assert_eq!(rig.p.stats().cells_waiting, 0, "eleven installed");
    rig.room_ahead = false;
    long_chain(&mut p, StripId::MASTER, 17, None);
    rig.snapshot(&p);
    rig.play("seventeen on the master, its room asked for", 20);
    assert_eq!(rig.asked_room, 1, "asked once");
    assert_eq!(rig.p.chain_room(), 32);
    assert_eq!(rig.p.profiler().cap(), 32);
    assert_eq!(rig.p.stats().cells_waiting, 0, "seventeen installed");
    p.effects_of_mut(lead).unwrap().truncate(3);
    rig.snapshot(&p);
    rig.play("back to three", 10);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

/// r47:inserts — strips straight to the interface's outputs (ADR 0181 §7), on the pool: two
/// into outputs 3-4, then the device's channel count changing under them (planned again,
/// fallen back on the master), one into outputs 1-2 (kept aside past the routing), and back
/// to the master. Not one allocation.
#[test]
fn strips_into_device_outputs_never_allocate() {
    let mut p = demo_project();
    let lead = p.tracks[0].strip.unwrap();
    let bass = p.tracks[1].strip.unwrap();
    let mut rig = Rig::with(Some(Workers::parallel(2)));
    rig.p.prepare_device_outs();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play_wide("before", 10, 8);
    p.strip_mut(lead).unwrap().device_out = Some(DeviceOut::stereo(2));
    p.strip_mut(bass).unwrap().device_out = Some(DeviceOut::stereo(2));
    rig.snapshot(&p);
    rig.play_wide("two strips on 3-4", 20, 8);
    assert_eq!(rig.p.stats().outputs_fallen, 0);
    rig.play_wide("a two-output device", 10, 2);
    assert_eq!(rig.p.stats().outputs_fallen, 2);
    rig.play_wide("eight outputs again", 10, 8);
    p.strip_mut(lead).unwrap().device_out = Some(DeviceOut::stereo(0));
    rig.snapshot(&p);
    rig.play_wide("one on 1-2, the master on 3-4", 20, 8);
    p.strip_mut(lead).unwrap().device_out = None;
    p.strip_mut(bass).unwrap().device_out = None;
    rig.snapshot(&p);
    rig.play_wide("back on the master", 10, 8);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

/// r47:recorder — the recorder on the strip (ADR 0182): first on one strip, after an EQ on
/// another, on the master; its ring asked for and supplied, written block after block, a
/// take recorded, stopped and armed, the length changed (a new ring supplied, the old one
/// handed back), a strip at rest (its silence written by `skip`), a seek and a stop. Not one
/// allocation or free on the audio thread.
#[test]
fn a_recorder_on_the_strip_never_allocates() {
    let mut p = demo_project();
    p.tempo_bpm = 120.0;
    let s0 = p.tracks[0].strip.unwrap();
    let s1 = p.tracks[1].strip.unwrap();
    let a = p.make_effect(EffectKind::Recorder);
    let a_id = a.id;
    p.strip_mut(s0).unwrap().effects.push(a);
    let eq = p.make_effect(EffectKind::Eq);
    p.strip_mut(s1).unwrap().effects.push(eq);
    let mut b = p.make_effect(EffectKind::Recorder);
    b.spec.set("minutes", 1.0).unwrap();
    p.strip_mut(s1).unwrap().effects.push(b);
    let m = p.make_effect(EffectKind::Recorder);
    p.master.effects.push(m);
    let mut rig = Rig::new();
    rig.snapshot(&p);
    rig.tx.push(EngineMessage::Play).unwrap();
    rig.play("start", 20);
    let ring = rig.recs.get(a_id).expect("supplied");
    assert!(ring.written() > 0, "it records");
    ring.record();
    rig.play("recording", 20);
    ring.stop();
    rig.play("stopped", 5);
    ring.arm();
    rig.play("armed", 20);
    // Another length: a new ring built off the audio thread, the old handed back.
    let e = p.strip_mut(s0).unwrap().effect_mut(a_id).unwrap();
    e.spec.set("minutes", 2.0).unwrap();
    rig.snapshot(&p);
    rig.play("resized", 20);
    assert_eq!(rig.recs.get(a_id).unwrap().asked(), 2 * 60 * 48_000);
    rig.tx.push(EngineMessage::Seek(Ticks::beats(1))).unwrap();
    rig.play("seek", 10);
    rig.tx.push(EngineMessage::Stop).unwrap();
    rig.play("stop (strips at rest)", 40);
    assert!(
        rig.allocations.iter().all(|(_, n)| *n == 0),
        "the audio thread allocated or freed: {:?} (the first of the last phase: {} B)",
        rig.allocations,
        FIRST.with(|f| f.get())
    );
}

/// r51:sax — Halitus (ADR 0193) on the audio thread and the pool: an alto's line whose notes
/// overlap (round 25: each new one slurred from the held one, the bore's modes sliding), the
/// same line on the tenor with legato off (each new note tongues the last shut, the tails
/// ringing on), a tenor with vibrato and
/// «Aire» whose dynamic a breath controller sweeps, a live note, the pitch bend, the alto
/// switched to the tenor in the same instance, a seek and a stop — not one allocation, not one
/// free. (The first Halitus builds the process's tables off the audio thread, in `units_for`.)
#[test]
fn halitus_never_allocates_on_the_audio_thread() {
    for workers in [None, Some(Workers::parallel(3))] {
        let mut p = demo_project();
        p.tempo_bpm = 120.0;
        let mut ids = Vec::new();
        let tracks: [(&str, &[(&str, f32)]); 2] = [
            ("alto", &[]),
            (
                "tenor",
                &[
                    ("inst", 1.0),
                    ("vib.depth", 12.0),
                    ("aire", 6.0),
                    ("dyn.src", 1.0),
                    ("legato", 0.0),
                ],
            ),
        ];
        for (name, set) in tracks {
            let mut t = p.make_track(name);
            ids.push(t.id);
            let mut spec = NativeSpec::new(InstrumentKind::Reed);
            for (k, v) in set {
                spec.set(k, *v).unwrap();
            }
            t.instrument = InstrumentSpec::Native(spec);
            let mut c = p.make_clip("line", Ticks::ZERO, Ticks::beats(8));
            for (key, b, len) in [
                (61u8, 0i64, 3i64),
                (64, 2, 2),
                (66, 4, 1),
                (40, 5, 2),
                (68, 6, 2),
            ] {
                c.notes
                    .push(p.make_note(Ticks::beats(b), Ticks::beats(len), key, 90));
            }
            t.clips.push(c);
            p.tracks.push(t);
        }
        let pool = workers.is_some();
        let mut rig = Rig::with(workers);
        let snap = Snapshot::compile(&p, 1);
        for u in cantus_engine::inst::units_for(&snap, 48_000.0, |_, _| false) {
            rig.tx.push(EngineMessage::AddInstrument(u)).unwrap();
        }
        rig.snapshot(&p);
        rig.tx.push(EngineMessage::Play).unwrap();
        rig.play("halitus start", 40);
        rig.tx
            .push(EngineMessage::SetLiveTrack(Some(ids[1])))
            .unwrap();
        rig.tx
            .push(EngineMessage::NoteOn {
                track: ids[1],
                pitch: 55,
                velocity: 100,
            })
            .unwrap();
        for step in 0..12u8 {
            // the breath (CC2) and the pitch bend swept
            for (status, d1, d2) in [(0xB0u8, 2u8, step * 10), (0xE0, 0, 64 + step * 5)] {
                rig.tx
                    .push(EngineMessage::Midi(MidiEvent {
                        status,
                        data1: d1,
                        data2: d2,
                    }))
                    .unwrap();
            }
            rig.play("halitus breath and bend", 2);
        }
        rig.tx
            .push(EngineMessage::NoteOff {
                track: ids[1],
                pitch: 55,
            })
            .unwrap();
        let first = p.tracks.iter().position(|t| t.id == ids[0]).unwrap();
        if let InstrumentSpec::Native(spec) = &mut p.tracks[first].instrument {
            spec.set("inst", 1.0).unwrap();
        }
        rig.snapshot(&p);
        rig.play("halitus switched to the tenor", 40);
        rig.tx.push(EngineMessage::Seek(Ticks::beats(3))).unwrap();
        rig.play("halitus seek", 30);
        rig.tx.push(EngineMessage::Stop).unwrap();
        rig.play("halitus stopped", 40);
        assert!(
            rig.allocations.iter().all(|(_, n)| *n == 0),
            "pool {pool}: the audio thread allocated or freed: {:?} (first: {} B)",
            rig.allocations,
            FIRST.with(|f| f.get())
        );
    }
}
