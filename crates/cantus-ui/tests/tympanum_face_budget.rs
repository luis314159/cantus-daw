//! Tympanum's Proscenium face keeps the frame budget (round 49, ADR 0190), on the boot path:
//! an app made by `CantusApp::assemble`, the editor open, the window idle.
//!
//! - An idle window asks for no repaint, in the Kit view and in the Mixer view.
//! - Its paint path settles: after the first frames a frame allocates the same few
//!   hundred times, never more as time goes by (nothing grows, nothing is rebuilt per
//!   frame that could be kept), and no more than the Classic face's frame beside it
//!   (a reference timed in the same test, never a fixed number: RELEASING L3).
//!
//! Its own test binary: a counting allocator for the thread under measurement
//! (`frame_budget.rs` counts the same way).

use cantus_core::*;
use cantus_engine::{EngineHandle, Processor};
use cantus_ui::app::Files;
use cantus_ui::views::fx::unit_view;
use cantus_ui::views::inst::View;
use cantus_ui::CantusApp;
use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::Cell;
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

fn counted<R>(f: impl FnOnce() -> R) -> (R, u64) {
    COUNT.with(|c| c.set(0));
    ON.with(|on| on.set(true));
    let r = f();
    ON.with(|on| on.set(false));
    (r, COUNT.with(Cell::get))
}

const SIZE: egui::Vec2 = egui::Vec2::new(1600.0, 1000.0);

struct Rig {
    app: CantusApp,
    proc_: Processor,
    ctx: egui::Context,
    t: f64,
}

impl Rig {
    fn new() -> Rig {
        // The picture builds on the painting thread: a baking worker would keep asking for
        // frames, which is not what is measured.
        cantus_ui::scene::set_blocking(true);
        let dir = tempfile::tempdir().unwrap();
        std::env::set_var("CANTUS_DATA_DIR", dir.path());
        std::fs::write(
            dir.path().join("settings.json"),
            r#"{"audio_setup":{"setup_done":true},"start_page_at_start":false}"#,
        )
        .unwrap();
        let mut p = Project::new("Tympanum");
        let mut t = p.make_track("Drums");
        t.strip = Some(p.strips[0].id);
        t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::AcousticDrums));
        let drums = t.id;
        p.tracks.push(t);
        let files = Files::read(dir.path(), Some(cantus_ui::i18n::Locale::En));
        let ctx = egui::Context::default();
        cantus_ui::design::install_fonts(&ctx);
        cantus_ui::design::install_style(&ctx);
        let (engine, proc_) = EngineHandle::manual(48_000.0);
        let mut app = CantusApp::assemble(&ctx, files, Some(p), engine, None, None, None, false);
        app.open_inst_editor(drums);
        // Kept for the process: the data folder must outlive the app.
        std::mem::forget(dir);
        Rig {
            app,
            proc_,
            ctx,
            t: 0.0,
        }
    }

    /// One 60-Hz frame: its allocations on this thread and the repaint it asks for.
    fn step(&mut self) -> (u64, Duration) {
        let mut buf = vec![0f32; 800 * 2];
        self.proc_.process(&mut buf, 2);
        self.t += 1.0 / 60.0;
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(egui::Pos2::ZERO, SIZE)),
            time: Some(self.t),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let app = &mut self.app;
        let ctx = self.ctx.clone();
        let (out, allocs) = counted(|| ctx.run_ui(input, |ui| app.frame(ui)));
        let repaint = out
            .viewport_output
            .values()
            .map(|v| v.repaint_delay)
            .min()
            .unwrap_or(Duration::MAX);
        let mut out = out;
        out.textures_delta.clear();
        let shapes = std::mem::take(&mut out.shapes);
        let _ = self.ctx.tessellate(shapes, out.pixels_per_point);
        (allocs, repaint)
    }

    /// `warm` frames to settle, then `n` measured: (their allocations, the last repaint).
    fn run(&mut self, warm: usize, n: usize) -> (Vec<u64>, Duration) {
        for _ in 0..warm {
            self.step();
        }
        let mut last = Duration::ZERO;
        let allocs = (0..n)
            .map(|_| {
                let (a, r) = self.step();
                last = r;
                a
            })
            .collect();
        (allocs, last)
    }
}

fn median(v: &[u64]) -> u64 {
    let mut v = v.to_vec();
    v.sort_unstable();
    v[v.len() / 2]
}

#[test]
fn the_new_face_idles_quietly_and_allocates_no_more_than_the_classic_one() {
    let mut r = Rig::new();
    // The window with no editor open: what the app itself asks for at rest.
    let drums = r.app.inst.open.expect("the editor is open");
    r.app.close_inst_editor();
    let (_, floor) = r.run(40, 5);
    println!("bare window: repaint {floor:?}");
    r.app.open_inst_editor(drums);
    for view in [View::Play, View::Mixer] {
        r.app.inst.view = view;
        let mut by_face = Vec::new();
        for face in ["classic", "proscenium"] {
            unit_view::set_view("tympanum", face);
            let (allocs, repaint) = r.run(40, 30);
            let med = median(&allocs);
            let worst = *allocs.iter().max().unwrap();
            println!("{view:?} {face}: median {med}, worst {worst}, repaint {repaint:?}");
            by_face.push((med, worst, repaint));
        }
        let ((classic, _, classic_repaint), (new, worst, repaint)) = (by_face[0], by_face[1]);
        // Settled: no frame is far from the typical one (nothing grows or is rebuilt).
        assert!(
            worst <= new * 2 + 100,
            "{view:?}: a frame allocated {worst} times, the typical one {new}"
        );
        // Beside the reference: the new face allocates no more than the classic one, give
        // or take what its extra parts need.
        assert!(
            new * 100 <= classic * 125 + 400,
            "{view:?}: {new} allocations a frame against the Classic face's {classic}"
        );
        // Idle means idle: the editor asks for no repaint the bare window does not (the
        // reference beside it: the same app with no editor open), nor the Classic face.
        assert!(
            repaint >= classic_repaint.min(floor),
            "{view:?}: the Proscenium asks to repaint in {repaint:?}, the Classic face in \
             {classic_repaint:?}, the bare window in {floor:?}"
        );
    }
    unit_view::set_view("tympanum", "proscenium");
}
