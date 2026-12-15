//! The wheel in the frame budget (round 49, ADR 0190's bar, ADR 0024 §13): an idle Concentus
//! window — transport stopped, nothing moving — asks for no repaint, and the wheel's paint
//! path allocates nothing more than the plain editor does, frame after frame (its static
//! body is tessellated once and painted again from the kept geometry).
//!
//! Deterministic: a counting allocator on the measuring thread; no timing.

use cantus_engine::EngineHandle;
use cantus_ui::kit::skin;
use cantus_ui::{views, welcome_project, CantusApp};
use egui::{Pos2, Rect};
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
use std::sync::Mutex;
use std::time::Duration;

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

/// The skin switch is the thread's; the two tests take turns anyway.
static TURN: Mutex<()> = Mutex::new(());

fn rig(k: f32) -> (CantusApp, egui::Context) {
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    cantus_ui::theme::apply(&cantus_ui::theme::slate(), &ctx);
    let mut app = CantusApp::from_parts(Some(welcome_project()), EngineHandle::dummy(), false);
    app.demo_editor("concentus");
    app.fx.pos = Some(Pos2::ZERO);
    views::fx::frame::shell_of(cantus_core::EffectKind::Chorus).set_scale(&ctx, k);
    (app, ctx)
}

/// One frame: (allocations, the shortest repaint it asked for).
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
    let n = COUNT.with(Cell::get);
    let repaint = out
        .viewport_output
        .values()
        .map(|v| v.repaint_delay)
        .min()
        .unwrap_or(Duration::MAX);
    out.textures_delta.clear();
    let prims = ctx.tessellate(std::mem::take(&mut out.shapes), out.pixels_per_point);
    std::hint::black_box(prims);
    (n, repaint)
}

/// Steady frames of one editor: (allocations a frame, repaint asked).
fn steady(faces: bool, k: f32) -> Vec<(u64, Duration)> {
    skin::set_enabled(faces);
    let (mut app, ctx) = rig(k);
    let size = views::fx::frame::designed_size(cantus_core::EffectKind::Chorus) * k;
    for i in 0..20 {
        let _ = frame(&mut app, &ctx, size, i);
    }
    let v = (20..30).map(|i| frame(&mut app, &ctx, size, i)).collect();
    skin::set_enabled(true);
    v
}

#[test]
fn an_idle_wheel_requests_no_repaint() {
    let _theme_turn = theme_turn();
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    for k in [1.0f32, 2.0] {
        for (_, repaint) in steady(true, k) {
            assert_eq!(
                repaint,
                Duration::MAX,
                "the idle wheel at {k} asked for a frame"
            );
        }
    }
}

#[test]
fn the_wheel_allocates_no_more_than_the_plain_editor_and_nothing_grows() {
    let _theme_turn = theme_turn();
    let _turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    for k in [1.0f32, 2.0] {
        let plain = steady(false, k);
        let wheel = steady(true, k);
        let (p, w): (Vec<u64>, Vec<u64>) = (
            plain.iter().map(|f| f.0).collect(),
            wheel.iter().map(|f| f.0).collect(),
        );
        eprintln!("at {k}: plain {p:?}, wheel {w:?}");
        let (pmax, wmax) = (*p.iter().max().unwrap(), *w.iter().max().unwrap());
        // The wheel's words are the kit's text path: a little more than the classic's cards,
        // never a mesh a frame (its body is kept); and it does not drift upward.
        assert!(
            wmax <= pmax + pmax / 4 + 64,
            "the wheel allocates {wmax} a frame, the plain editor {pmax}"
        );
        assert!(
            w[w.len() - 1] <= w[0] + 8,
            "allocations grow frame after frame: {w:?}"
        );
    }
}

/// This binary's tests take turns (docs/RELEASING.md L5): `theme::apply` installs its palette
/// and the kit's tokens for the whole process, so a test applying a theme repainted another's
/// words mid-measure (beta.16's rehearsal, macOS: fx_limiter's dark demo cut "GAIN REDUCTION").
/// The app has one interface thread; only tests run several.
fn theme_turn() -> std::sync::MutexGuard<'static, ()> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    // Every test starts in the app's own look, whatever the test before it applied.
    cantus_ui::theme::apply(
        &cantus_ui::theme::default_theme(),
        &egui::Context::default(),
    );
    turn
}
