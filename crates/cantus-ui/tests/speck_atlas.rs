//! The speck tile in the layer atlas (round 51's faces, ADR 0120 §1): the four faces that
//! lay a fine speck over their covering — Phasis's powder coat, Discrimen's paper fibre,
//! Speculum's enamel, Flexus's silver flake — drawn by the app's own frame on the boot path
//! (`CantusApp::assemble`, the unit inserted, its editor opened as a user opens it), at 1
//! and 2 physical pixels per point. At rest, frame after frame, the atlas draws no layer
//! again, never resets and never grows; how full it is, the vertices, the meshes and the
//! allocations of a frame are printed (`--nocapture`) — the numbers the tile was judged by.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::kit::cache;
use cantus_ui::CantusApp;
use egui::{Pos2, Rect, Vec2};
use std::alloc::{GlobalAlloc, Layout, System};
use std::path::Path;

struct Counting;

thread_local! {
    static COUNTING: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
    static ALLOCS: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}

unsafe impl GlobalAlloc for Counting {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        if COUNTING.try_with(|c| c.get()).unwrap_or_default() {
            let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
        }
        unsafe { System.alloc(l) }
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        if COUNTING.try_with(|c| c.get()).unwrap_or_default() {
            let _ = ALLOCS.try_with(|c| c.set(c.get() + 1));
        }
        unsafe { System.realloc(p, l, n) }
    }
}

#[global_allocator]
static A: Counting = Counting;

const SCREEN: Vec2 = Vec2::new(1600.0, 1000.0);

fn data() -> &'static Path {
    static DIR: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("CANTUS_DATA_DIR", d.path());
        std::fs::write(
            d.path().join("settings.json"),
            r#"{"audio_setup":{"setup_done":true},"start_page_at_start":false}"#,
        )
        .unwrap();
        d
    })
    .path()
}

/// What one frame at rest cost: vertices, meshes, allocations.
struct Cost {
    verts: usize,
    meshes: usize,
    allocs: usize,
}

fn frame(app: &mut CantusApp, ctx: &egui::Context, t: f64) -> Cost {
    let input = egui::RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
        time: Some(t),
        predicted_dt: 1.0 / 60.0,
        ..Default::default()
    };
    ALLOCS.with(|c| c.set(0));
    COUNTING.with(|c| c.set(true));
    let mut out = ctx.run_ui(input, |ui| app.frame(ui));
    out.textures_delta.clear();
    let prims = ctx.tessellate(out.shapes, out.pixels_per_point);
    COUNTING.with(|c| c.set(false));
    let allocs = ALLOCS.with(|c| c.get());
    let mut cost = Cost {
        verts: 0,
        meshes: 0,
        allocs,
    };
    for p in &prims {
        if let egui::epaint::Primitive::Mesh(m) = &p.primitive {
            cost.verts += m.vertices.len();
            cost.meshes += 1;
        }
    }
    cost
}

/// `kind`'s editor open on the boot path at `ppp`, warmed, then 40 frames at rest.
fn measure(kind: EffectKind, ppp: f32) -> String {
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    let files = Files::read(data(), Some(cantus_ui::i18n::Locale::En));
    let ctx = egui::Context::default();
    ctx.set_pixels_per_point(ppp);
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let (engine, _proc) = EngineHandle::manual(48_000.0);
    let project = cantus_ui::starter_project();
    let mut app = CantusApp::assemble(&ctx, files, Some(project), engine, None, None, None, false);
    let strip = app.project().tracks[0].strip.expect("a strip");
    app.add_effect(strip, kind);
    let fx = app
        .project()
        .strip(strip)
        .unwrap()
        .effects
        .last()
        .unwrap()
        .id;
    app.open_effect_editor(strip, fx);
    let mut t = 0.0;
    for _ in 0..12 {
        t += 0.05;
        frame(&mut app, &ctx, t);
    }
    let before = cache::with_raw(&ctx, |c| c.stats);
    let mut last = None;
    for _ in 0..40 {
        t += 0.05;
        last = Some(frame(&mut app, &ctx, t));
    }
    let (after, side, (layers, rows)) = cache::with_raw(&ctx, |c| (c.stats, c.side(), c.fill()));
    let cost = last.unwrap();
    let line = format!(
        "{kind:?} at {ppp} px/pt: atlas {side}², {layers} layers, {rows} of {side} rows \
         ({:.0} %); at rest {} vertices, {} meshes, {} allocations a frame",
        rows as f32 * 100.0 / side as f32,
        cost.verts,
        cost.meshes,
        cost.allocs
    );
    assert_eq!(
        (
            after.layers_rasterised - before.layers_rasterised,
            after.atlas_resets - before.atlas_resets,
            after.atlas_grown - before.atlas_grown,
        ),
        (0, 0, 0),
        "{line}: the atlas drew, reset or grew at rest"
    );
    assert!(rows <= side, "{line}");
    line
}

#[test]
fn the_speckled_faces_keep_the_atlas_still_at_rest() {
    let mut lines = Vec::new();
    for kind in [
        EffectKind::Phaser,
        EffectKind::TransientSplit,
        EffectKind::Analyzer,
        EffectKind::Flanger,
    ] {
        for ppp in [1.0, 2.0] {
            lines.push(measure(kind, ppp));
        }
    }
    eprintln!("{}", lines.join("\n"));
}
