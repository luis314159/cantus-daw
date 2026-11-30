//! A **baked** struck piece (BACKLOG §4c.3) on the audio path allocates nothing (ADR 0005):
//! a bake is handed over with the kit, off the audio thread, and from then on striking the
//! piece and rendering it — a roll, more strokes at once than it has takes, every block size
//! — touches the allocator not once. Through Pulsus's own path, the way the instrument does
//! it, not the bank's.

use cantus_dsp::pulsus::bake::{bake, BakeSpec};
use cantus_dsp::pulsus::{DrumVoice, PadSettings, Pulsus, LANE_FRAMES};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::Arc;

struct Counting;

static COUNTING: AtomicBool = AtomicBool::new(false);
static ALLOCS: AtomicUsize = AtomicUsize::new(0);

// SAFETY: forwards to the system allocator; only counts.
unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        if COUNTING.load(Ordering::Relaxed) {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
        }
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if COUNTING.load(Ordering::Relaxed) {
            ALLOCS.fetch_add(1, Ordering::Relaxed);
        }
        unsafe { System.realloc(ptr, layout, new_size) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

const SR: f32 = 48_000.0;
/// The kick's measured table, whose place a struck piece takes.
const KICK: u8 = 4;

fn pad(table: u8, id: u16, bus: u8) -> PadSettings {
    let mut s = PadSettings::of(DrumVoice::HiHat, 0);
    s.model = 5;
    s.measured = table;
    s.id = id;
    s.bus = bus;
    s.tune = 0.0;
    s.decay = 1.0;
    s.gain = 1.0;
    s.click = 1.0;
    s.polyphony = 0;
    s
}

#[test]
fn a_baked_piece_allocates_nothing_on_the_audio_path() {
    let mut p = Pulsus::new(SR);
    p.enable_measured();
    p.set_measured_gen(7);
    p.set_kit(3, 5, 4, false);
    p.set_pad_count(1);
    p.set_pad(0, 36, &pad(KICK, 1, 0));

    // Off the audio thread, with the kit: the bake itself, and handing it over.
    let spec = BakeSpec {
        velocities: vec![40, 80, 120],
        takes: 2,
        longest_s: 0.9,
        ..BakeSpec::default()
    };
    let baked = Arc::new(bake(KICK, &spec, SR).expect("the kick is a struck piece"));
    // A clone kept here for as long as the kit plays, as the engine must: then the `Arc` the
    // player drops is never the last one, and nothing is freed on the audio thread either.
    let kept = baked.clone();
    assert!(p.set_baked(KICK, 0, Some(baked)));
    assert!(p.is_baked(KICK, 0));

    let mut l = vec![0.0f32; LANE_FRAMES];
    let mut r = vec![0.0f32; LANE_FRAMES];
    // Warm every path once before counting (a first block settles what is settled lazily).
    p.note_on(36, 100, 1);
    for _ in 0..8 {
        p.process_buses(LANE_FRAMES, &mut |_, _, _, _| {});
    }

    ALLOCS.store(0, Ordering::Relaxed);
    COUNTING.store(true, Ordering::Relaxed);
    let mut tag = 100u64;
    for block in 0..400usize {
        // A roll: more strokes at once than the bake has takes, so the round robin wraps and
        // the oldest take gives way — the path that would be tempted to allocate.
        if block % 3 == 0 {
            for v in [30u8, 70, 127] {
                tag += 1;
                p.note_on(36, v, tag);
            }
        }
        let n = [1usize, 7, 64, 128, LANE_FRAMES][block % 5];
        p.process_buses(n, &mut |_, at, a, b| {
            // (read the lane, as the kit's microphones do)
            let m = a.len().min(b.len());
            for i in 0..m {
                l[(at + i) % LANE_FRAMES] = a[i];
                r[(at + i) % LANE_FRAMES] = b[i];
            }
        });
    }
    // And taking the bake back is the engine's business, off the thread — not counted here.
    COUNTING.store(false, Ordering::Relaxed);
    let n = ALLOCS.load(Ordering::Relaxed);
    assert_eq!(n, 0, "{n} allocations while a baked piece played");
    assert!(l.iter().chain(&r).any(|x| *x != 0.0), "nothing sounded");
    drop(kept);
}
