//! **What model 7's struck bank holds** (ADR 0174, third amendment): the drums, and no plate.
//!
//! Since the owner's blind test (2026-12-06) the cymbals play their recorded tables under model 7,
//! and a bank no longer builds the struck plate it no longer plays — about 1 400 modes and their
//! field, which every model-7 Tympanum used to carry. Counted by the allocator: the bytes
//! `set_measured_gen(7)` leaves held (the struck bank, as shipped), and — with `cantus-dsp`'s
//! `tune` feature, the research switch — the bytes the plate adds when it is turned on.
//!
//! By hand, both figures: `cargo test -p cantus-dsp --features tune --test pulsus_struck_memory -- --nocapture`.

use cantus_dsp::pulsus::Pulsus;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicIsize, Ordering};

struct Counting;

static LIVE: AtomicIsize = AtomicIsize::new(0);

// SAFETY: forwards to the system allocator; only counts the bytes held.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        LIVE.fetch_add(layout.size() as isize, Ordering::SeqCst);
        unsafe { System.alloc(layout) }
    }

    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        LIVE.fetch_add(layout.size() as isize, Ordering::SeqCst);
        unsafe { System.alloc_zeroed(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        LIVE.fetch_sub(layout.size() as isize, Ordering::SeqCst);
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        LIVE.fetch_add(new_size as isize - layout.size() as isize, Ordering::SeqCst);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

const SR: f32 = 48_000.0;

/// What the struck bank held at 48 kHz when every model-7 kit built the plate (`3465025ca`, the
/// commit before the plates were made lazy), measured by this test there: the drums and the ride.
/// As shipped now the bank holds 2 814 KB: 306 KB (9.8 %) less a model-7 Tympanum.
const BEFORE_KB: f64 = 3_120.0;
/// The plate's share of it: what turning the research switch on adds (the same 306 KB).
const PLATE_KB: f64 = 306.0;

fn kb(b: isize) -> f64 {
    b as f64 / 1024.0
}

/// The bytes `set_measured_gen(7)` leaves held: the struck bank as a model-7 kit builds it.
fn model_7_bytes() -> (Pulsus, isize) {
    let mut p = Pulsus::new(SR);
    p.enable_measured();
    let before = LIVE.load(Ordering::SeqCst);
    p.set_measured_gen(7);
    let held = LIVE.load(Ordering::SeqCst) - before;
    (p, held)
}

/// One test in this binary: the counter is the process's.
#[test]
fn a_shipped_model_7_bank_holds_the_drums_and_no_plate() {
    let (_p, shipped) = model_7_bytes();
    println!("model 7's struck bank, as shipped: {:.0} KB", kb(shipped));
    assert!(shipped > 0, "model 7 built nothing");
    // The plate is not in it: well under what the bank held with it.
    assert!(
        kb(shipped) < BEFORE_KB - 0.9 * PLATE_KB,
        "model 7's bank holds {:.0} KB; with the plate it held {BEFORE_KB:.0}, the plate \
         {PLATE_KB:.0}: is the plate built again?",
        kb(shipped)
    );
    #[cfg(feature = "tune")]
    {
        let mut p = _p;
        let before = LIVE.load(Ordering::SeqCst);
        p.set_struck_plates(true);
        let plate = LIVE.load(Ordering::SeqCst) - before;
        println!(
            "the research switch adds the plate: {:.0} KB (the bank with it: {:.0} KB)",
            kb(plate),
            kb(shipped + plate)
        );
        assert!(
            (kb(plate) / PLATE_KB - 1.0).abs() < 0.1,
            "the plate holds {:.0} KB; PLATE_KB says {PLATE_KB:.0}",
            kb(plate)
        );
        // Switched off, it is let go again.
        let on = LIVE.load(Ordering::SeqCst);
        p.set_struck_plates(false);
        let freed = on - LIVE.load(Ordering::SeqCst);
        assert!(
            freed as f64 > 0.9 * plate as f64,
            "switched off, only {:.0} of the plate's {:.0} KB went",
            kb(freed),
            kb(plate)
        );
    }
}
