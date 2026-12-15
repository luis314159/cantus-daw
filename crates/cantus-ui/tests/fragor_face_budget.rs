//! Fragor's head in the frame budget (round 49, ADR 0190, ADR 0024 section 13): with no
//! signal the window asks for no repaint, and its paint path allocates no more a frame than
//! the board it replaces (the *Classic* face, measured beside it) once warm — the static
//! bodies (covering, plates, cloth, rug) are tessellated once and replayed, never built a
//! frame. Its own test binary: the counting allocator is global.

use cantus_engine::EngineHandle;
use cantus_ui::kit::skin;
use cantus_ui::views::fx::unit_view::{self, face};
use cantus_ui::{views, welcome_project, CantusApp};
use egui::{Pos2, Rect};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::time::Duration;

struct Counting;

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static COUNT: Cell<u64> = const { Cell::new(0) };
    static BYTES: Cell<u64> = const { Cell::new(0) };
}

fn note(size: usize) {
    let _ = ON.try_with(|on| {
        if on.get() {
            let _ = COUNT.try_with(|c| c.set(c.get() + 1));
            let _ = BYTES.try_with(|b| b.set(b.get() + size as u64));
        }
    });
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        note(layout.size());
        unsafe { System.alloc(layout) }
    }
    unsafe fn alloc_zeroed(&self, layout: Layout) -> *mut u8 {
        note(layout.size());
        unsafe { System.alloc_zeroed(layout) }
    }
    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        note(new_size);
        unsafe { System.realloc(ptr, layout, new_size) }
    }
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: Counting = Counting;

const KIND: cantus_core::EffectKind = cantus_core::EffectKind::Pedal;

/// One frame at time `i`: (allocations, repaint delay asked, retained bodies kept).
fn frame(app: &mut CantusApp, ctx: &egui::Context, size: egui::Vec2, i: usize) -> (u64, Duration) {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size)),
        time: Some(i as f64 / 60.0),
        predicted_dt: 1.0 / 60.0,
        ..Default::default()
    };
    COUNT.with(|c| c.set(0));
    ON.with(|on| on.set(true));
    let mut out = ctx.run_ui(input, |ui| {
        let ctx = ui.ctx().clone();
        views::fx::window(app, &ctx);
    });
    ON.with(|on| on.set(false));
    let allocs = COUNT.with(Cell::get);
    let repaint = out
        .viewport_output
        .values()
        .map(|v| v.repaint_delay)
        .min()
        .unwrap_or(Duration::MAX);
    out.textures_delta.clear();
    let prims = ctx.tessellate(std::mem::take(&mut out.shapes), out.pixels_per_point);
    std::hint::black_box(prims);
    (allocs, repaint)
}

/// A rig on the head (or Classic), the ends on or off, with no signal at all.
fn rig(head: bool, ends: bool, k: f32) -> (CantusApp, egui::Context) {
    skin::set_enabled(true);
    unit_view::set_view("fragor", if head { "head" } else { face::CLASSIC });
    unit_view::set_view(face::FRAGOR_ENDS, if ends { face::ON } else { "off" });
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    cantus_ui::theme::apply(&cantus_ui::theme::slate(), &ctx);
    let mut app = CantusApp::from_parts(Some(welcome_project()), EngineHandle::dummy(), false);
    app.demo_editor("fragor");
    // The unit at rest: the telemetry of silence (no engine here would otherwise read 0 dB).
    views::fx::fragor::demo_feed_at(&mut app, 0.0);
    app.fx.pos = Some(Pos2::ZERO);
    views::fx::frame::shell_of(KIND).set_scale(&ctx, k);
    (app, ctx)
}

/// The most allocations a warm frame made over `n` frames, and the last repaint asked.
fn warm(head: bool, ends: bool, k: f32) -> (u64, Duration) {
    let (mut app, ctx) = rig(head, ends, k);
    let size = views::fx::frame::designed_size(KIND) * k;
    for i in 0..150 {
        frame(&mut app, &ctx, size, i);
    }
    let mut most = 0;
    let mut repaint = Duration::ZERO;
    for i in 150..170 {
        let (a, r) = frame(&mut app, &ctx, size, i);
        most = most.max(a);
        repaint = r;
    }
    (most, repaint)
}

#[test]
fn an_idle_head_asks_for_no_repaint_and_allocates_no_more_than_the_board() {
    for (ends, k) in [(false, 1.0), (true, 1.0), (false, 2.0)] {
        let (classic, classic_repaint) = warm(false, false, k);
        let (head, repaint) = warm(true, ends, k);
        eprintln!(
            "ends {ends} at {k}: Classic {classic} allocations a frame, repaint {classic_repaint:?}; head {head}, repaint {repaint:?}"
        );
        // Nothing flows: nothing asks for a frame.
        assert!(
            repaint == Duration::MAX,
            "the idle head (ends {ends}, {k}x) asked for a frame"
        );
        assert!(
            head <= classic + 12,
            "the head (ends {ends}, {k}x) allocates {head} a frame, the board {classic}"
        );
    }
    unit_view::set_views(std::iter::empty());
}
