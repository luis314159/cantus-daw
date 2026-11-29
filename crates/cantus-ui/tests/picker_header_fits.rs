//! Round 43, `polish` (the second sweep): the device picker's header never lays one part over
//! another. Under about 1 000 points — a 1080p screen at 200 %, or a laptop — the search was
//! floored at 160 points and covered the sort's first segment ("Curated"), in English and in
//! Spanish. Now the header folds its parts in order (`views::picker_layout::HeadFit`) and the
//! search takes only what is left.
//!
//! Through `CantusApp::assemble` (`paths_rig`), the picker opened as a user opens it.

mod paths_rig;

use cantus_ui::i18n::Locale;
use cantus_ui::picker::PickPurpose;
use egui::{Rect, Vec2};
use paths_rig::*;

/// (screen in pixels, the system's scale, the interface's zoom).
const SCREENS: [(Vec2, f32, f32); 5] = [
    (Vec2::new(1920.0, 1080.0), 1.0, 1.0),
    (Vec2::new(1920.0, 1080.0), 2.0, 1.0),
    (Vec2::new(1920.0, 1080.0), 1.0, 2.0),
    (Vec2::new(1366.0, 768.0), 1.25, 1.0),
    (Vec2::new(1280.0, 720.0), 1.0, 1.0),
];

fn overlap(a: Rect, b: Rect) -> bool {
    a.is_positive() && b.is_positive() && a.shrink(0.5).intersects(b.shrink(0.5))
}

#[test]
fn the_pickers_header_never_lays_a_part_over_another() {
    for locale in [Locale::En, Locale::Es] {
        cantus_ui::i18n::set_thread_locale(locale);
        for (monitor, native, zoom) in SCREENS {
            let at = format!("{locale:?} on {monitor:?} at {native} × {zoom}");
            let mut r = Rig::new(cantus_ui::welcome_project());
            r.screen = Some(Physical::maximised(monitor, native));
            if (zoom - 1.0).abs() > 1e-3 {
                r.app.apply_ui_scale(&r.ctx.clone(), zoom);
            }
            r.idle(4);
            let track = r.app.project().tracks[0].id;
            r.app.open_picker(PickPurpose::ReplaceInstrument { track });
            r.idle(6);
            let g = r.app.picker_view.geo.clone();
            let parts = [
                ("search", g.search),
                ("sort", g.sort),
                ("size", g.size),
                ("details", g.details_toggle),
                ("close", g.close),
            ];
            for (i, (a, ra)) in parts.iter().enumerate() {
                for (b, rb) in &parts[i + 1..] {
                    assert!(!overlap(*ra, *rb), "{at}: {a} {ra:?} over {b} {rb:?}");
                }
            }
            // The search is there, and reads (200 points at 100 % where the header is wide
            // enough, never less than 120).
            assert!(g.search.width() >= 120.0, "{at}: the search {:?}", g.search);
            // Everything inside the panel.
            for (name, rect) in parts {
                if rect.is_positive() {
                    assert!(
                        g.panel.expand(1.0).contains_rect(rect),
                        "{at}: {name} {rect:?} outside {:?}",
                        g.panel
                    );
                }
            }
            // On a wide screen nothing folds: the tile size is offered.
            if native * zoom == 1.0 && monitor.x >= 1920.0 {
                assert!(g.size.is_positive(), "{at}: the size switch is shown");
            }
        }
    }
    cantus_ui::i18n::set_thread_locale(Locale::En);
}
