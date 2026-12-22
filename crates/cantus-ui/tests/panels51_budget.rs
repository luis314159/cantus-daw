//! Round 51, the panels builder's screens: what each costs a frame over the window alone —
//! allocations (a counting `#[global_allocator]`, this thread only, the median of 30 idle
//! frames), triangles and meshes (draw calls) once tessellated. Printed for the round's
//! report and held under ceilings a little above what was measured, so a regression shows.
//!
//! The same file, its *Logo and icon* case taken out, measured the screens before round 51
//! (`docs/round51/window/panels.md`).

mod paths_rig;

use cantus_ui::views::workspace::Pane;
use paths_rig::*;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;

struct Counting;

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static COUNT: Cell<u64> = const { Cell::new(0) };
}

fn note() {
    let _ = ON.try_with(|on| {
        if on.get() {
            let _ = COUNT.try_with(|c| c.set(c.get() + 1));
        }
    });
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note();
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note();
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        note();
        unsafe { System.realloc(ptr, layout, new_size) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

/// The median allocations of one idle frame of the whole window, over 30.
fn allocations(r: &mut Rig) -> u64 {
    let mut all: Vec<u64> = (0..30)
        .map(|_| {
            COUNT.with(|c| c.set(0));
            ON.with(|on| on.set(true));
            r.idle(1);
            ON.with(|on| on.set(false));
            COUNT.with(Cell::get)
        })
        .collect();
    all.sort_unstable();
    all[all.len() / 2]
}

fn cost(r: &Rig) -> (usize, usize) {
    let prims = r
        .ctx
        .tessellate(r.shapes().to_vec(), r.ctx.pixels_per_point());
    let mut tris = 0;
    let mut meshes = 0;
    for p in prims {
        if let egui::epaint::Primitive::Mesh(m) = p.primitive {
            tris += m.indices.len() / 3;
            meshes += 1;
        }
    }
    (tris, meshes)
}

type Open = fn(&mut Rig);

fn screens() -> Vec<(&'static str, Open, (u64, usize, usize))> {
    // (name, how it opens, ceilings over the window: allocations, triangles, meshes)
    vec![
        (
            "appearance, Look",
            |r| r.app.show_theme_editor = true,
            (640, 6_000, 21),
        ),
        (
            "appearance, Logo and icon",
            |r| {
                r.app.show_theme_editor = true;
                r.app.appearance_page.tab = cantus_ui::views::appearance::Tab::Logo;
            },
            (160, 4_800, 15),
        ),
        // The matrix takes the docked desk's place, and since round 51 the docked desk folds its
        // empty strips (ADR 0198): the window alone draws 690 triangles fewer (20 188 → 19 498),
        // which the matrix gives back. The ceiling over the window rises by those 690 and the
        // window with the matrix keeps its ceiling of 29 188 (19 498 + 9 690).
        (
            "routing matrix",
            |r| r.app.show_pane(Pane::Routing),
            (40, 9_690, 12),
        ),
        (
            "session view",
            |r| r.app.show_pane(Pane::Session),
            (40, 400, 3),
        ),
        (
            "prepare to record",
            |r| r.app.record_mode_ask(),
            (140, 3_500, 25),
        ),
        (
            "mastering assistant",
            |r| cantus_ui::ai_tools::listen::panel::open(&mut r.app),
            (130, 2_300, 23),
        ),
    ]
}

#[test]
fn each_panel_costs_what_it_draws() {
    let mut r = Rig::new(cantus_ui::demos::startup_project());
    r.idle(10);
    let base_a = allocations(&mut r);
    let base = cost(&r);
    println!(
        "the window alone: {base_a} allocations, {} triangles, {} meshes a frame",
        base.0, base.1
    );
    let mut over = Vec::new();
    for (name, open, (ca, ct, cm)) in screens() {
        let mut r = Rig::new(cantus_ui::demos::startup_project());
        open(&mut r);
        r.idle(10);
        let a = allocations(&mut r);
        let (t, m) = cost(&r);
        let (da, dt, dm) = (
            a as i64 - base_a as i64,
            t as i64 - base.0 as i64,
            m as i64 - base.1 as i64,
        );
        println!("{name}: {a} allocations ({da:+}), {t} triangles ({dt:+}), {m} meshes ({dm:+})");
        if da > ca as i64 || dt > ct as i64 || dm > cm as i64 {
            over.push(format!(
                "{name}: {da:+} allocations, {dt:+} triangles, {dm:+} meshes"
            ));
        }
    }
    assert!(over.is_empty(), "over the ceilings:\n{}", over.join("\n"));
}
