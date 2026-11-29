//! Round 43, `polish` (the second sweep's first finding): an effect's editor is never larger
//! than the workspace. A 1080p screen with the interface at 200 % has 960 × 540 points, and
//! the editors are designed up to 1360 × 900 at 100 %: at their chosen scale they ran off the
//! screen with their controls out of reach (`docs/round43/polish-sweep.md`). Now each shows at
//! the largest scale that fits (`kit::shell::Shell::fit_within`) and sits wholly inside the
//! workspace; the chosen scale is kept, and comes back when the room does.
//!
//! Through `CantusApp::assemble` (`paths_rig`), fed as egui-winit feeds a real window.

mod paths_rig;

use cantus_ui::views::fx::{device_id, frame};
use egui::{Rect, Vec2};
use paths_rig::*;

/// The largest editors, the two dynamics with their own windows, and a plain one.
const KINDS: [&str; 7] = ["comp", "eq", "tabula", "caelum", "arca", "delay", "limiter"];

/// (screen in pixels, the system's scale, the interface's zoom).
const SCREENS: [(Vec2, f32, f32); 3] = [
    // A 1080p screen at the system's 200 %.
    (Vec2::new(1920.0, 1080.0), 2.0, 1.0),
    // At 100 %, the user's own zoom to 200 % (Ctrl +).
    (Vec2::new(1920.0, 1080.0), 1.0, 2.0),
    // A laptop's 1366 × 768 at 125 %.
    (Vec2::new(1366.0, 768.0), 1.25, 1.0),
];

fn rig(monitor: Vec2, native: f32, zoom: f32) -> Rig {
    let mut r = Rig::new(cantus_ui::welcome_project());
    r.screen = Some(Physical::maximised(monitor, native));
    if (zoom - 1.0).abs() > 1e-3 {
        r.app.apply_ui_scale(&r.ctx.clone(), zoom);
    }
    r.idle(4);
    r
}

/// The open editor's window, by its device's area.
fn editor(r: &Rig) -> Option<(egui::Id, Rect, cantus_core::EffectKind)> {
    let (effect, kind) = if let Some((_, e)) = r.app.comp_editor.open {
        (e, cantus_core::EffectKind::Compressor)
    } else if let Some((_, e)) = r.app.eq_editor.open {
        (e, cantus_core::EffectKind::Eq)
    } else {
        let (_, e, k) = r.app.fx.open?;
        (e, k)
    };
    let id = device_id(effect);
    let rect = r.ctx.memory(|m| m.area_rect(id))?;
    Some((id, rect, kind))
}

#[test]
fn every_editor_fits_the_screen_at_every_scale_and_keeps_its_chosen_size() {
    for (monitor, native, zoom) in SCREENS {
        for kind in KINDS {
            let at = format!("{kind} on {monitor:?} at {native} × {zoom}");
            let mut r = rig(monitor, native, zoom);
            let track = r.app.project().tracks[0].id;
            r.app.selected_track = Some(track);
            r.app.demo_editor(kind);
            r.idle(6);
            let (_, rect, k) = editor(&r).unwrap_or_else(|| panic!("{at}: an editor is open"));
            let screen = r.ctx.content_rect();
            assert!(
                screen.expand(1.0).contains_rect(rect),
                "{at}: the editor {rect:?} runs off the screen {screen:?}"
            );
            let shell = frame::shell_of(k);
            let shown = shell.scale(&r.ctx);
            let designed = frame::designed_size(k);
            // Inside the workspace (under the top bar, over the status line), and as large as
            // that room allows — not shrunk further than it must be.
            let area = cantus_ui::views::workspace_device::workspace_area(&r.ctx).unwrap_or(screen);
            assert!(
                area.expand(1.0).contains_rect(rect),
                "{at}: the editor {rect:?} leaves the workspace {area:?}"
            );
            let room = area.size();
            let fits = (room.x / designed.x).min(room.y / designed.y);
            assert!(
                shown >= fits.min(1.0) - 0.08,
                "{at}: shown at {shown}, the room holds {fits}"
            );
            // Its chosen scale is the user's, untouched by the fitting.
            assert_eq!(shell.chosen_scale(&r.ctx), 1.0, "{at}");
        }
    }
}

#[test]
fn an_editor_that_fits_is_shown_at_the_scale_chosen() {
    // A 1080p screen at 100 %: room for the delay's editor at 100 %, not at 200 %.
    let mut r = rig(Vec2::new(1920.0, 1080.0), 1.0, 1.0);
    let track = r.app.project().tracks[0].id;
    r.app.selected_track = Some(track);
    r.app.demo_editor("delay");
    r.idle(6);
    let (_, rect, k) = editor(&r).expect("the delay's editor is open");
    let shell = frame::shell_of(k);
    assert_eq!(shell.scale(&r.ctx), 1.0);
    assert!(!shell.fitted(&r.ctx));
    let designed = frame::designed_size(k);
    assert!(
        (rect.width() - designed.x).abs() < 2.0,
        "{rect:?} for {designed:?}"
    );
    // 200 % chosen: larger than the screen, so shown at what fits, the choice kept.
    shell.set_scale(&r.ctx, 2.0);
    r.idle(6);
    let (_, big, _) = editor(&r).expect("still open");
    assert_eq!(shell.chosen_scale(&r.ctx), 2.0);
    assert!(shell.fitted(&r.ctx), "200 % does not fit 1920 × 1080");
    assert!(
        r.ctx.content_rect().expand(1.0).contains_rect(big),
        "{big:?}"
    );
    assert!(big.width() > rect.width(), "larger than at 100 %: {big:?}");
}
