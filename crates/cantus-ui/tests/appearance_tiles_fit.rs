//! Round 47, `inserts`: Settings ▸ Appearance's look tiles stay inside the page. At 125 % on
//! a 1 920-px screen the third tile of a row (the top bar's numbers, the input row, the
//! insert slots…) ran past the page's right edge, cut; on a 1 366-px screen more did. The
//! owner's rule: nothing cut, and what does not fit scrolls. A row now wraps onto as many
//! lines as the page's width needs, and a tile wider than all the room puts its row in a
//! sideways scroll.
//!
//! Reached as a user reaches it: `CantusApp::assemble` on the demo song, the Settings window
//! on its Appearance page, at 1 366 and 1 920 px wide and 100/125/150 %, in English and
//! Spanish. Every tile lies inside the page, and nothing laid on the page (a choice, a note,
//! a picture) runs past its right edge: egui widens the room of every row after one that
//! does, so one row past the page put the notes under it past the page too.
//!
//! Its own test binary: it points `CANTUS_DATA_DIR` at a temporary folder.

use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::i18n::Locale;
use cantus_ui::views::appearance_preview::{self, Placed};
use cantus_ui::views::workspace_settings::{open, SettingsPage};
use cantus_ui::CantusApp;
use egui::{vec2, Pos2, Rect};

/// Every tile of the Appearance page, at a screen `px` wide (1 080 tall… or as the width
/// asks) and the interface at `zoom`, in `lang`.
fn placed(px: (f32, f32), zoom: f32, lang: Locale) -> Vec<Placed> {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(
        dir.path().join("settings.json"),
        r#"{"audio_setup":{"setup_done":true}}"#,
    )
    .unwrap();
    std::env::set_var("CANTUS_DATA_DIR", dir.path());
    cantus_ui::i18n::set_thread_locale(lang);
    let files = Files::read(dir.path(), Some(lang));
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let (engine, mut proc) = EngineHandle::manual(48_000.0);
    let mut app = CantusApp::assemble(
        &ctx,
        files,
        Some(cantus_ui::demos::startup_project()),
        engine,
        None,
        None,
        None,
        false,
    );
    app.workflow.start.close();
    let screen = Rect::from_min_size(Pos2::ZERO, vec2(px.0 / zoom, px.1 / zoom));
    let mut t = 0.0;
    let mut run = |app: &mut CantusApp| {
        ctx.set_pixels_per_point(zoom);
        t += 1.0 / 60.0;
        let mut audio = vec![0f32; 800 * 2];
        proc.process(&mut audio, 2);
        let input = egui::RawInput {
            screen_rect: Some(screen),
            time: Some(t),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            let mut frame = eframe::Frame::_new_kittest();
            eframe::App::ui(app, ui, &mut frame);
        });
        out.textures_delta.clear();
    };
    for _ in 0..3 {
        run(&mut app);
    }
    open(&mut app, SettingsPage::Appearance);
    for _ in 0..4 {
        run(&mut app);
    }
    appearance_preview::record(true);
    let _ = appearance_preview::take_spill();
    run(&mut app);
    let v = appearance_preview::take_placed();
    let spill = appearance_preview::take_spill();
    appearance_preview::record(false);
    eprintln!(
        "{px:?} at {zoom}, {lang:?}: {} tiles, spill {spill:.1} pt",
        v.len()
    );
    // Nothing on the page runs past its right edge: not a tile, a choice, a note or a
    // picture (egui widens the page's room for every row after one that does).
    assert!(
        spill <= 0.5,
        "past the page by {spill:.1} pt at {px:?} {zoom} {lang:?}"
    );
    assert!(
        (ctx.pixels_per_point() - zoom).abs() < 1e-3,
        "the interface at {zoom}, not {}",
        ctx.pixels_per_point()
    );
    v
}

/// A tile is inside the page from left to right; in a row that scrolls sideways, the row's
/// view is (its tiles are reached by the scroll).
fn cuts(v: &[Placed]) -> Vec<String> {
    let slack = 0.5;
    v.iter()
        .filter(|p| {
            let r = if p.scrolls { p.clip } else { p.rect };
            r.left() < p.page.left() - slack || r.right() > p.page.right() + slack
        })
        .map(|p| {
            format!(
                "{} #{}: {:.0}..{:.0} past the page {:.0}..{:.0}{}",
                p.key,
                p.index,
                p.rect.left(),
                p.rect.right(),
                p.page.left(),
                p.page.right(),
                if p.scrolls { " (scrolling row)" } else { "" }
            )
        })
        .collect()
}

#[test]
fn every_look_tile_lies_inside_the_appearance_page() {
    let mut bad = Vec::new();
    let mut wrapped = 0;
    for (px, zoom) in [
        ((1366.0, 768.0), 1.0),
        ((1366.0, 768.0), 1.25),
        ((1366.0, 768.0), 1.5),
        ((1920.0, 1080.0), 1.0),
        ((1920.0, 1080.0), 1.25),
        ((1920.0, 1080.0), 1.5),
    ] {
        for lang in [Locale::En, Locale::Es] {
            let v = placed(px, zoom, lang);
            assert!(
                v.len() > 40,
                "the page's tiles were laid ({} at {px:?} {zoom})",
                v.len()
            );
            // The insert slots, the input row and the top bar's numbers are among them.
            for key in [
                "inserts.look.slots",
                "inserts.look.row",
                "input_well.look",
                "owner_look.clock",
            ] {
                assert!(
                    v.iter().any(|p| p.key == key),
                    "{key} has tiles at {px:?} {zoom} ({:?})",
                    v.iter()
                        .map(|p| p.key)
                        .collect::<std::collections::BTreeSet<_>>()
                );
            }
            // A row on more than one line: a tile below the row's first.
            wrapped += v
                .iter()
                .filter(|p| {
                    v.iter().any(|q| {
                        q.key == p.key && q.index < p.index && p.rect.top() > q.rect.bottom()
                    })
                })
                .count();
            bad.extend(
                cuts(&v)
                    .into_iter()
                    .map(|c| format!("{px:?} at {zoom}, {lang:?}: {c}")),
            );
        }
    }
    assert!(bad.is_empty(), "tiles cut:\n{}", bad.join("\n"));
    assert!(wrapped > 0, "on a narrow screen some row wraps");
}

/// A tile wider than the room there is (200 % on a 1 366-px screen leaves a page narrower
/// than the widest tiles): its row scrolls sideways inside the page, nothing cut.
#[test]
fn a_row_with_no_room_scrolls_inside_the_page() {
    let v = placed((1366.0, 768.0), 2.0, Locale::Es);
    assert!(
        v.iter().any(|p| p.scrolls),
        "a row scrolls sideways at 200 % on a 1 366-px screen"
    );
    let bad = cuts(&v);
    assert!(bad.is_empty(), "tiles cut:\n{}", bad.join("\n"));
}

#[test]
fn rows_break_where_the_room_ends() {
    let r = appearance_preview::rows(&[100.0, 100.0, 100.0], 8.0, 210.0);
    assert_eq!(r, vec![0..2, 2..3]);
    let r = appearance_preview::rows(&[300.0, 100.0], 8.0, 210.0);
    assert_eq!(r, vec![0..1, 1..2]);
    let r = appearance_preview::rows(&[100.0, 100.0], 8.0, 1000.0);
    assert_eq!(r, vec![0..2]);
}
