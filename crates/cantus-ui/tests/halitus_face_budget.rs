//! Halitus's face keeps the frame budget (round 51; `docs/round51/halitus-face.md`, part 14),
//! on the boot path: an app made by `CantusApp::assemble`, the editor open.
//!
//! - At rest the scene makes nothing: no picture, no patch, no mesh, however many frames pass;
//!   and the window asks for no frame the *Classic* cards beside it do not ask for.
//! - A held note makes the picture of its keys once, then nothing more for it.
//! - A frame settles to the same allocations, near the *Classic* cards' own, timed in the same
//!   test (never a fixed number: RELEASING L3), and to a number of shapes that does not grow.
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
        let mut p = Project::new("Halitus");
        let mut t = p.make_track("Sax");
        t.strip = Some(p.strips[0].id);
        t.instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Reed));
        let sax = t.id;
        p.tracks.push(t);
        let files = Files::read(dir.path(), Some(cantus_ui::i18n::Locale::En));
        let ctx = egui::Context::default();
        cantus_ui::design::install_fonts(&ctx);
        cantus_ui::design::install_style(&ctx);
        let (engine, proc_) = EngineHandle::manual(48_000.0);
        let mut app = CantusApp::assemble(&ctx, files, Some(p), engine, None, None, None, false);
        app.open_inst_editor(sax);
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
fn the_stage_makes_nothing_at_rest_and_once_for_a_note() {
    let mut r = Rig::new();
    let sax = r.app.inst.open.expect("the editor is open");
    let made = |r: &Rig| {
        let stand = r.app.inst.halitus_stands.get(&sax.0).expect("its stand");
        (stand.art.made, stand.art.patched, stand.kept.made)
    };
    r.run(30, 1);
    let rest = made(&r);
    assert_eq!(rest.0, 1, "one picture made, for one size: {rest:?}");
    r.run(0, 120);
    assert_eq!(made(&r), rest, "nothing made at rest");
    // A note as the engine reports it, held still.
    let told = |key: f32| {
        let mut t = r_told();
        t[cantus_dsp::halitus::tel::KEY] = key;
        t
    };
    r.app.inst.injected = Some(told(61.0));
    r.run(10, 1);
    let held = made(&r);
    assert_eq!(held.0, 1, "the same picture, its keys patched");
    let places = held.1 - rest.1;
    assert!(
        (1..=24).contains(&places),
        "its keys' places, once: {held:?}"
    );
    r.run(0, 60);
    let (_, patched, meshes) = made(&r);
    assert_eq!(
        (patched, meshes),
        (held.1, held.2),
        "nothing more while it holds"
    );
    // Another, and back to rest.
    r.app.inst.injected = Some(told(65.0));
    r.run(10, 1);
    assert!(made(&r).1 - held.1 <= 24, "{:?}", made(&r));
    r.app.inst.injected = None;
    r.run(10, 1);
    assert_eq!(made(&r).0, 1);
}

/// A sounding alto as the engine reports one.
fn r_told() -> [f32; cantus_engine::TELEMETRY_LEN] {
    use cantus_dsp::halitus::tel;
    let mut t = [0.0; cantus_engine::TELEMETRY_LEN];
    (t[0], t[1]) = (1.0, 1.0);
    t[tel::ALIVE] = 1.0;
    t[tel::DYNAMIC] = 2.0;
    t
}

#[test]
fn the_face_idles_no_louder_than_the_classic_cards() {
    let mut r = Rig::new();
    for view in [View::Play, View::Edit] {
        r.app.inst.view = view;
        let mut by_face = Vec::new();
        for face in ["classic", "stage"] {
            unit_view::set_view("halitus", face);
            let (allocs, repaint) = r.run(40, 30);
            let med = median(&allocs);
            let worst = *allocs.iter().max().unwrap();
            println!("{view:?} {face}: median {med}, worst {worst}, repaint {repaint:?}");
            by_face.push((med, worst, repaint));
        }
        let ((classic, _, classic_repaint), (new, worst, repaint)) = (by_face[0], by_face[1]);
        assert!(
            worst <= new * 2 + 100,
            "{view:?}: a frame allocated {worst} times, the typical one {new}"
        );
        assert!(
            new * 100 <= classic * 150 + 400,
            "{view:?}: {new} allocations a frame against the Classic cards' {classic}"
        );
        assert!(
            repaint >= classic_repaint,
            "{view:?}: the face asks to repaint in {repaint:?}, the Classic cards in \
             {classic_repaint:?}"
        );
    }
    unit_view::set_view("halitus", "stage");
}
