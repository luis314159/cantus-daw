//! What Halitus adds to a checkpoint's image (round 51, ADR 0193): the bytes a fork of the
//! unit holds — four voices, each a reed, Aula's convolver state for the radiation's 8 192
//! taps and its shelves, one more such state for a slur's second radiation (round 25), and
//! the resampler at a rate other than 48 kHz — counted by the
//! allocator, against the figure `Processor::approx_bytes` takes for `InstrumentKind::Reed`
//! at 48 kHz (`listen_fork.rs`), as `arcus_image.rs` holds Arcus's. And what the process
//! holds once for every Halitus: the tables (every note's modes, and its radiation's kernel
//! per dynamic), built on the first one.

use cantus_core::{InstrumentKind, NativeSpec};
use cantus_engine::inst::{make, NoteOn};
use std::sync::atomic::{AtomicIsize, Ordering};

struct Counting;
static LIVE: AtomicIsize = AtomicIsize::new(0);

unsafe impl std::alloc::GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: std::alloc::Layout) -> *mut u8 {
        LIVE.fetch_add(l.size() as isize, Ordering::SeqCst);
        unsafe { std::alloc::System.alloc(l) }
    }
    unsafe fn alloc_zeroed(&self, l: std::alloc::Layout) -> *mut u8 {
        LIVE.fetch_add(l.size() as isize, Ordering::SeqCst);
        unsafe { std::alloc::System.alloc_zeroed(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: std::alloc::Layout) {
        LIVE.fetch_sub(l.size() as isize, Ordering::SeqCst);
        unsafe { std::alloc::System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: std::alloc::Layout, new: usize) -> *mut u8 {
        LIVE.fetch_add(new as isize - l.size() as isize, Ordering::SeqCst);
        unsafe { std::alloc::System.realloc(p, l, new) }
    }
}
#[global_allocator]
static GLOBAL: Counting = Counting;

/// `approx_bytes`'s figure for Halitus (KB at 48 kHz).
const HALITUS_KB: f64 = 1000.0;

/// The bytes a fork of Halitus's unit holds, a note sounding and three ringing out, at `sr`.
fn fork_bytes(sr: f32) -> f64 {
    let kind = InstrumentKind::Reed;
    let mut u = make(kind, sr);
    u.configure(&NativeSpec::new(kind), &[]);
    let (mut l, mut r) = (vec![0f32; 512], vec![0f32; 512]);
    for (i, key) in [56u8, 61, 66, 68].iter().enumerate() {
        u.note_on(NoteOn {
            key: *key,
            velocity: 0.7,
            id: i as u64 + 1,
            channel: 1,
        });
        for _ in 0..5 {
            u.process(&mut l, &mut r);
        }
    }
    let before = LIVE.load(Ordering::SeqCst);
    let copy = u.fork().expect("a copy");
    let bytes = LIVE.load(Ordering::SeqCst) - before;
    drop(copy);
    bytes as f64
}

#[test]
fn halitus_holds_what_the_checkpoints_budget_says() {
    let kb = |b: f64| b / 1024.0;
    // The first Halitus builds the process's tables: counted apart from the unit's own.
    let before = LIVE.load(Ordering::SeqCst);
    drop(make(InstrumentKind::Reed, 48_000.0));
    let tables = (LIVE.load(Ordering::SeqCst) - before) as f64;
    let at48 = fork_bytes(48_000.0);
    let at44 = fork_bytes(44_100.0);
    let at96 = fork_bytes(96_000.0);
    println!(
        "Halitus: {:.0} KB at 44.1 kHz, {:.0} at 48, {:.0} at 96; the shared tables {:.1} MB",
        kb(at44),
        kb(at48),
        kb(at96),
        tables / 1024.0 / 1024.0
    );
    assert!(
        (kb(at48) / HALITUS_KB - 1.0).abs() < 0.1,
        "Halitus holds {:.0} KB at 48 kHz; approx_bytes says {HALITUS_KB}",
        kb(at48)
    );
    // The voice runs at 48 kHz whatever the session's rate (a resampler beside it at the
    // others): `approx_bytes`'s scaling by the rate's ratio holds it from above at 96 kHz.
    assert!(at96 <= 2.0 * at48, "{at96} vs {at48}");
}
