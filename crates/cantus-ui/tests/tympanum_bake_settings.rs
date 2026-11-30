//! **What the bakes hold on disk, in Settings** (round 43, ADR 0169's amendment, BACKLOG
//! §4c.3 item 1): beside the sample cache, because it is the same question — what Cantus is
//! keeping on this disk — the figure, and a *Clear* that really empties the folder.
//!
//! Its own test binary: the cache folder is one setting for the whole process, and this one
//! sets it (RELEASING L5 — a folder of its own, named after the process).
//!
//! It clicks what a person clicks, in both languages, and then looks at the folder.

mod support;

use cantus_engine::inst::tympanum_bake as bakes;
use cantus_engine::inst::tympanum_bake_disk as disk;
use cantus_ui::i18n::{self, t};
use cantus_ui::views::workspace_settings::{open, SettingsPage};
use cantus_ui::CantusApp;
use egui::{Pos2, Rect, Vec2};

const SIZE: Vec2 = Vec2 {
    x: 1400.0,
    y: 3000.0,
};

/// They take turns: the cache folder is one setting for the whole process, so two tests that
/// each point it at their own folder would read each other's (which is how this was caught).
fn turn() -> std::sync::MutexGuard<'static, ()> {
    static LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

/// A folder of this test's own, with `n` cached bakes of a megabyte each in it.
fn folder(name: &str, n: usize) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("cantus-bake-set-{name}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    for i in 0..n {
        std::fs::write(d.join(format!("{i:016x}.cbake")), vec![7u8; 1024 * 1024]).unwrap();
    }
    bakes::set_cache_dir(Some(d.clone()));
    d
}

/// Every word a frame painted, with where it stands.
fn words(shapes: &[egui::epaint::ClippedShape]) -> Vec<(String, Rect)> {
    fn walk(shape: &egui::Shape, out: &mut Vec<(String, Rect)>) {
        match shape {
            egui::Shape::Text(t) => {
                out.push((t.galley.text().to_string(), t.visual_bounding_rect()))
            }
            egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, out)),
            _ => {}
        }
    }
    let mut out = Vec::new();
    for s in shapes {
        walk(&s.shape, &mut out);
    }
    out
}

/// The settings dialog painted for a few frames: the words of the last one.
fn painted(a: &mut CantusApp, ctx: &egui::Context) -> Vec<(String, Rect)> {
    let mut out = Vec::new();
    for i in 0..3 {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)),
            time: Some(i as f64 * 0.25),
            ..Default::default()
        };
        let mut frame = ctx.run_ui(input, |ui| a.dialogs(ui.ctx()));
        frame.textures_delta.clear();
        out = words(&frame.shapes);
    }
    out
}

/// A click where a word stands.
fn click(a: &mut CantusApp, ctx: &egui::Context, at: Pos2) {
    for events in [
        vec![egui::Event::PointerMoved(at)],
        vec![egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed: true,
            modifiers: egui::Modifiers::NONE,
        }],
        vec![egui::Event::PointerButton {
            pos: at,
            button: egui::PointerButton::Primary,
            pressed: false,
            modifiers: egui::Modifiers::NONE,
        }],
        Vec::new(),
    ] {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SIZE)),
            events,
            time: Some(100.0 + at.x as f64),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let mut frame = ctx.run_ui(input, |ui| a.dialogs(ui.ctx()));
        frame.textures_delta.clear();
    }
}

#[test]
fn settings_say_what_the_bakes_hold_on_disk_in_both_languages() {
    let _turn = turn();
    let d = folder("says", 3);
    assert_eq!(disk::held(&d), 3 * 1024 * 1024);
    for lang in [i18n::Locale::En, i18n::Locale::Es] {
        i18n::default_thread_locale(lang);
        i18n::set_thread_locale(lang);
        let mut a = support::app(cantus_core::Project::new("bakes"));
        open(&mut a, SettingsPage::Cache);
        let ctx = support::ctx();
        let painted = painted(&mut a, &ctx);
        let said: Vec<&str> = painted.iter().map(|(s, _)| s.as_str()).collect();
        // The label, the figure and the button, each whole.
        for want in [t("tympanum.bake.disk"), t("tympanum.bake.disk.clear")] {
            assert!(
                said.iter().any(|s| s.trim() == want.trim()),
                "{lang:?}: {want:?} is not painted; got {said:?}"
            );
        }
        assert!(
            said.iter().any(|s| s.contains("3 MB")),
            "{lang:?}: what the folder holds is not said; got {said:?}"
        );
        // Nothing of ours cut: the note wraps, it never elides (round 30's lesson).
        for (s, _) in painted.iter() {
            assert!(
                !s.contains('\u{2026}') || !s.contains("MB"),
                "{lang:?}: cut: {s:?}"
            );
        }
    }
    i18n::default_thread_locale(i18n::Locale::En);
    i18n::set_thread_locale(i18n::Locale::En);
    let _ = std::fs::remove_dir_all(&d);
}

#[test]
fn clearing_them_in_settings_empties_the_folder() {
    let _turn = turn();
    let d = folder("clear", 2);
    i18n::default_thread_locale(i18n::Locale::En);
    i18n::set_thread_locale(i18n::Locale::En);
    let mut a = support::app(cantus_core::Project::new("bakes"));
    open(&mut a, SettingsPage::Cache);
    let ctx = support::ctx();
    let painted = painted(&mut a, &ctx);
    let want = t("tympanum.bake.disk.clear");
    // *Clear* of the bakes, which is not the sample cache's own *Clear cache* beside it.
    let at = painted
        .iter()
        .find(|(s, _)| s.trim() == want.trim())
        .map(|(_, r)| r.center())
        .unwrap_or_else(|| {
            panic!(
                "the bakes' Clear is not painted; got {:?}",
                painted.iter().map(|(s, _)| s).collect::<Vec<_>>()
            )
        });
    assert_eq!(disk::held(&d), 2 * 1024 * 1024, "nothing to clear");
    click(&mut a, &ctx, at);
    assert_eq!(disk::held(&d), 0, "the folder was not emptied");
    assert_eq!(
        std::fs::read_dir(&d).unwrap().count(),
        0,
        "something was left behind"
    );
    // And the folder itself stays: the next bake has somewhere to go.
    assert!(d.is_dir());
    let _ = std::fs::remove_dir_all(&d);
}
