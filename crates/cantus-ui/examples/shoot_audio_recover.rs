//! An interface that stops (round 50, ADR 0192), rendered headless in the whole window: what
//! is being tried, that it is back, that nothing worked — in both languages, dark and light,
//! small and large — beside the approved board (`docs/round50/design/audio-stops.png`).
//!
//! `cargo run -p cantus-ui --example shoot_audio_recover [-- out_dir [case…]]`
//! writes `recover-<theme>-<case>.png` (the corner's card) and `…-window.png` for the cases
//! that show the whole window, into `out_dir` (default `target/shoot-recover`).

use cantus_engine::{DeviceState, EngineHandle};
use cantus_ui::app::CantusApp;
use cantus_ui::audio_setup::recover::{Check, Phase};
use cantus_ui::audio_setup::recover_open::{Act, Script};
use cantus_ui::audio_setup::{demo, recover_run};
use cantus_ui::i18n::{self, Locale};
use cantus_ui::kit::appearance::Mode;
use cantus_ui::{raster, welcome_project};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

/// Runs the recovery of the demo's UMC204HD until `there` says the picture is the one.
fn until(app: &mut CantusApp, acts: &[Act], check: Check, there: fn(&Phase) -> bool) {
    app.audio_setup.recover.opener = Some(Box::new(Script::new(acts, &[check])));
    app.audio_setup.demo.as_mut().unwrap().state = DeviceState::Stalled;
    let clock = std::rc::Rc::new(std::cell::Cell::new(Instant::now()));
    for _ in 0..2000 {
        app.audio_setup.recover.clock = Some(clock.clone());
        recover_run::tick(app);
        if app
            .audio_setup
            .recover
            .recovery
            .as_ref()
            .is_some_and(|r| there(&r.phase))
        {
            return;
        }
        clock.set(clock.get() + Duration::from_millis(100));
    }
    panic!("the state of the picture never came");
}

fn second(p: &Phase) -> bool {
    matches!(p, Phase::Trying { i: 1, .. })
}
fn back(p: &Phase) -> bool {
    matches!(p, Phase::Back { .. })
}
fn failed(p: &Phase) -> bool {
    matches!(p, Phase::Failed { .. })
}

/// On its ASIO driver, with no list of the devices yet: it is looked for first.
fn on_asio(a: &mut CantusApp, there: fn(&Phase) -> bool) {
    a.settings.audio.driver = Some("ASIO".into());
    a.settings.audio.device = Some("UMC ASIO Driver".into());
    let live = a.audio_setup.demo.as_mut().unwrap();
    live.driver = "ASIO".into();
    live.device = "UMC ASIO Driver".into();
    a.audio_setup.scan = None;
    until(a, &[Act::Plays], Check::Silent, there);
}
fn finding(a: &mut CantusApp) {
    on_asio(a, |p| matches!(p, Phase::Finding { .. }));
}
fn unfound(a: &mut CantusApp) {
    on_asio(a, failed);
}
fn trying(a: &mut CantusApp) {
    until(
        a,
        &[Act::Refuses("busy".into()), Act::Hangs],
        Check::Silent,
        second,
    );
    a.audio_setup.recover.recovery.as_mut().unwrap().take_saved = true;
}
fn came_back(a: &mut CantusApp) {
    until(
        a,
        &[Act::Refuses("busy".into()), Act::Plays],
        Check::Silent,
        back,
    );
}
fn silent(a: &mut CantusApp) {
    until(a, &[Act::Refuses("no".into())], Check::Silent, failed);
}
fn plays(a: &mut CantusApp) {
    until(a, &[Act::Refuses("no".into())], Check::Plays, failed);
}
/// The popover of the chip says the same, and offers the same.
fn popover(a: &mut CantusApp) {
    silent(a);
    recover_run::dismiss(a);
    a.audio_setup.popover = true;
}
fn popover_trying(a: &mut CantusApp) {
    trying(a);
    a.audio_setup.popover = true;
}

type Setup = fn(&mut CantusApp);

/// Name, state, language, zoom, whole window.
const CASES: [(&str, Setup, Locale, f32, bool); 15] = [
    ("0-finding-es", finding, Locale::Es, 1.0, false),
    ("3-unfound-es", unfound, Locale::Es, 1.0, false),
    ("1-trying-es", trying, Locale::Es, 1.0, false),
    ("1-trying-en", trying, Locale::En, 1.0, false),
    ("2-back-es", came_back, Locale::Es, 1.0, false),
    ("2-back-en", came_back, Locale::En, 1.0, false),
    ("3-silent-es", silent, Locale::Es, 1.0, false),
    ("3-silent-en", silent, Locale::En, 1.0, false),
    ("3-plays-es", plays, Locale::Es, 1.0, false),
    ("3-silent-es-75", silent, Locale::Es, 0.75, false),
    ("3-silent-es-200", silent, Locale::Es, 2.0, false),
    ("1-trying-es-200", trying, Locale::Es, 2.0, false),
    ("window-es", silent, Locale::Es, 1.0, true),
    ("popover-trying-es", popover_trying, Locale::Es, 1.0, true),
    ("popover-es", popover, Locale::Es, 1.0, true),
];

fn shoot(dir: &Path, dark: bool, case: &(&str, Setup, Locale, f32, bool)) {
    let (name, f, locale, zoom, whole) = *case;
    i18n::set_locale(locale);
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let tmp = std::env::temp_dir().join("cantus-shoot-recover");
    let mut app = CantusApp::from_parts(Some(welcome_project()), EngineHandle::dummy(), false);
    app.settings_path = tmp.join("settings.json");
    app.layouts_path = tmp.join("layouts.json");
    app.keymap_path = tmp.join("keymap.toml");
    app.appearance_path = tmp.join("appearance.json");
    app.appearance.mode = if dark { Mode::Dark } else { Mode::Light };
    app.attach(&ctx);
    demo::setup(&mut app);
    app.set_status(String::new());
    f(&mut app);
    let theme = if dark { "dark" } else { "light" };
    let path = dir.join(format!("recover-{theme}-{name}.png"));
    // The window is 1280 × 760 points at 100 %; at 200 % the same screen holds half of them,
    // as Windows gives them.
    let size = egui::vec2(1280.0 / zoom.min(1.5), 760.0 / zoom.min(1.5));
    raster::shoot(&ctx, size, zoom, 8, Some(&path), |root| app.frame(root));
    if !whole {
        let r = cantus_ui::views::audio_recover::card_rect(&app, &ctx).expect("the card is up");
        let r = r
            .expand(14.0)
            .intersect(egui::Rect::from_min_size(egui::Pos2::ZERO, size));
        let img = tiny_skia::Pixmap::load_png(&path).expect("the picture just written");
        let cut = egui::Rect::from_min_max(
            (r.min.to_vec2() * zoom).round().to_pos2(),
            (r.max.to_vec2() * zoom).round().to_pos2(),
        );
        tiny_skia::IntRect::from_ltrb(
            cut.left() as i32,
            cut.top() as i32,
            cut.right() as i32,
            cut.bottom() as i32,
        )
        .and_then(|c| img.clone_rect(c))
        .expect("the card is in the window")
        .save_png(&path)
        .expect("write the card");
    }
    println!("{}", path.display());
}

fn main() {
    let mut args = std::env::args().skip(1);
    let dir = args.next().map(PathBuf::from).unwrap_or_else(|| {
        PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../target/shoot-recover")
    });
    let only: Vec<String> = args.collect();
    std::fs::create_dir_all(&dir).expect("create the output directory");
    for dark in [true, false] {
        for case in &CASES {
            if only.is_empty() || only.iter().any(|o| case.0.starts_with(o.as_str())) {
                shoot(&dir, dark, case);
            }
        }
    }
}
