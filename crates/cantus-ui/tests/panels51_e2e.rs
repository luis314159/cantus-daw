//! Round 51, the panels builder's screens reached the way a user reaches them, through
//! `CantusApp::assemble` (`paths_rig`): Settings › Appearance in four tabs with its knobs
//! named in full; the user's own logo uploaded (a real PNG and SVG, and bad files refused),
//! worn by the window's icon and the splash, kept across a restart, removed; the routing
//! matrix's footer spelling out the cell under the hand; the session view's blank slots and
//! the desk's heads; the dialogs' pattern on *Prepare to record* and the Mastering
//! assistant; the menus' destructive red.
//!
//! Its own binary, its tests in turn: the look, the own logo's loader and the splash cache
//! are the process's (docs/RELEASING.md L5).

mod paths_rig;

use cantus_ui::views::workspace::Pane;
use egui::{Key, Modifiers, Pos2, Rect};
use paths_rig::*;
use std::path::{Path, PathBuf};

fn turn() -> std::sync::MutexGuard<'static, ()> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    TURN.lock().unwrap_or_else(|e| e.into_inner())
}

fn rig() -> Rig {
    let mut r = Rig::new(cantus_ui::demos::startup_project());
    r.idle(4);
    r
}

/// Open Settings › Appearance and click the tab whose words are `tab`.
fn appearance_tab(r: &mut Rig, tab: &str) {
    r.app.show_theme_editor = true;
    r.idle(4);
    let at = r.must(tab);
    r.click(at.center());
    r.idle(3);
}

/// A PNG of `w` × `h`: a disc on a transparent ground (`broken`: cut in half).
fn png(dir: &Path, name: &str, w: u32, h: u32) -> PathBuf {
    use resvg::tiny_skia::{FillRule, Paint, PathBuilder, Pixmap, Transform};
    let mut pix = Pixmap::new(w, h).unwrap();
    let mut paint = Paint::default();
    paint.set_color_rgba8(40, 160, 200, 255);
    let c =
        PathBuilder::from_circle(w as f32 / 2.0, h as f32 / 2.0, w.min(h) as f32 * 0.4).unwrap();
    pix.fill_path(&c, &paint, FillRule::Winding, Transform::identity(), None);
    let p = dir.join(name);
    std::fs::write(&p, pix.encode_png().unwrap()).unwrap();
    p
}

/// Upload `file` the way the page does: *Upload image…* clicked, the system's dialog
/// answered with `file` (the page's seam for it), the worker waited for.
fn upload(r: &mut Rig, file: &Path) {
    r.app.appearance_page.next_pick = Some(file.to_path_buf());
    let at = r
        .text("Upload image…")
        .or_else(|| r.text("Checking…"))
        .expect("the upload key");
    r.click(at.center());
    for _ in 0..400 {
        if r.app.appearance_page.logo_job.is_none() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
        r.idle(1);
    }
    assert!(r.app.appearance_page.logo_job.is_none(), "the check ended");
    r.idle(3);
}

#[test]
fn appearance_has_four_tabs_and_names_its_knobs_in_full() {
    let _t = turn();
    let mut r = rig();
    appearance_tab(&mut r, "Look");
    for word in ["Look", "Colours", "Themes", "Logo and icon"] {
        assert!(r.text(word).is_some(), "the tab «{word}»");
    }
    for word in [
        "Hue",
        "Saturation",
        "Brightness",
        "Contrast",
        "Text",
        "Depth",
        "Roundness",
        "Text size",
        "How it looks",
        "Meter, −6 dB",
    ] {
        assert!(r.text(word).is_some(), "«{word}» on Look");
    }
    for short in ["SAT", "BRIGHT", "ROUND", "CONTR", "DEPTH"] {
        assert!(r.text(short).is_none(), "no short form «{short}»");
    }
    // A knob turned by the hand changes the look, and its value is in its well.
    let knob = r.must("Saturation");
    let at = Pos2::new(knob.center().x, knob.bottom() + 22.0);
    r.drag(at, at - egui::vec2(0.0, 40.0));
    let mode = cantus_ui::views::appearance::editing_mode(&r.app);
    let sat = r.app.appearance.slot(mode).knobs.map(|k| k.saturation);
    assert!(sat.is_some_and(|v| v > 0.05), "the drag turned it: {sat:?}");
    assert!(r.text_starting("+").is_some(), "its value shows");
    // The logo is no longer at the foot of Themes.
    let themes = r.must("Themes");
    r.click(themes.center());
    r.idle(3);
    assert!(r.text("Logo colours").is_none(), "Themes holds no logo");
    let logo = r.must("Logo and icon");
    r.click(logo.center());
    r.idle(3);
    for word in [
        "Your logo",
        "Upload image…",
        "Logo colours",
        "Icon colour",
        "Taskbar",
        "Splash screen",
        "16 px",
        "48 px",
    ] {
        assert!(r.text(word).is_some(), "«{word}» on Logo and icon");
    }
}

#[test]
fn a_png_logo_is_uploaded_worn_kept_and_removed() {
    let _t = turn();
    let mut r = rig();
    let src = tempfile::tempdir().unwrap();
    let file = png(src.path(), "studio.png", 512, 512);
    appearance_tab(&mut r, "Logo and icon");
    upload(&mut r, &file);
    let own = r.app.appearance.own_logo.clone().expect("the logo is set");
    assert!(own.on, "and worn");
    let kept = r.app.settings_dir().join(&own.file);
    assert!(
        kept.exists(),
        "a copy in the settings folder: {}",
        kept.display()
    );
    assert!(!kept.starts_with(src.path()), "not the user's file itself");
    assert!(
        r.text_starting("Your logo is in use").is_some(),
        "it says so"
    );
    // The window's icon wears it.
    let id = r
        .app
        .window_icon
        .wanted_own()
        .expect("the icon asks for it");
    give_icon(&mut r);
    assert_eq!(
        r.app.window_icon.applied_own(),
        Some(id),
        "and was given it"
    );
    // Its colours stay as drawn: the tint is Original and its chips do not move.
    assert_eq!(
        r.app.appearance.logo.tint,
        cantus_ui::kit::logo::Tint::Original
    );
    let theme = r.must("From the theme");
    r.click(theme.center());
    assert_eq!(
        r.app.appearance.logo.tint,
        cantus_ui::kit::logo::Tint::Original
    );
    // The splash's cache holds it for the next start.
    let cache = cantus_ui::app::config_dir()
        .join("cache")
        .join("splash-1x.png");
    for _ in 0..200 {
        if cache.exists() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    assert!(
        cache.exists(),
        "the splash's logo is left for the next start"
    );
    // A restart over the same folder wears it again.
    r.app.store_appearance();
    let dir = r.dir.clone();
    let mut again = Rig::in_dir(&dir, Some(cantus_ui::demos::startup_project()));
    for _ in 0..200 {
        give_icon(&mut again);
        if again.app.window_icon.applied_own().is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
        again.idle(1);
    }
    assert_eq!(
        again.app.window_icon.applied_own(),
        Some(id),
        "kept across a restart"
    );
    // Remove goes back to Cantus's.
    appearance_tab(&mut again, "Logo and icon");
    let remove = again.must("Remove and go back to Cantus's");
    again.click(remove.center());
    again.idle(2);
    give_icon(&mut again);
    assert!(again.app.appearance.own_logo.is_none());
    assert_eq!(again.app.window_icon.wanted_own(), None, "the mark again");
    assert_eq!(again.app.window_icon.applied_own(), None);
}

#[test]
fn an_svg_logo_is_drawn_at_every_size() {
    let _t = turn();
    let mut r = rig();
    let src = tempfile::tempdir().unwrap();
    let file = src.path().join("studio.svg");
    std::fs::write(
        &file,
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><circle cx="32" cy="32" r="28" fill="#e0a040"/><rect x="28" y="10" width="8" height="44" fill="#203040"/></svg>"##,
    )
    .unwrap();
    appearance_tab(&mut r, "Logo and icon");
    upload(&mut r, &file);
    let own = r.app.appearance.own_logo.clone().expect("set");
    assert!(own.file.ends_with(".svg"));
    let img = r.app.own_logo_image().expect("read");
    for px in cantus_ui::views::appearance_logo::SIZES {
        let p = img.render(px).unwrap();
        assert!(
            p.pixel(px / 2, px / 2).unwrap().alpha() > 200,
            "{px} px drawn"
        );
    }
    give_icon(&mut r);
    assert_eq!(r.app.window_icon.applied_own(), Some(img.id));
}

#[test]
fn a_picture_dropped_on_the_tab_is_uploaded() {
    let _t = turn();
    let mut r = rig();
    let src = tempfile::tempdir().unwrap();
    let file = png(src.path(), "dropped.png", 300, 300);
    appearance_tab(&mut r, "Logo and icon");
    let on = r.must("Your logo");
    r.drop_files(on.center(), &[file]);
    for _ in 0..400 {
        if r.app.appearance_page.logo_job.is_none() && r.app.appearance.own_logo.is_some() {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
        r.idle(1);
    }
    assert!(r.app.appearance.own_logo.as_ref().is_some_and(|o| o.on));
}

#[test]
fn bad_pictures_are_refused_with_their_reason() {
    let _t = turn();
    let mut r = rig();
    let src = tempfile::tempdir().unwrap();
    let wide = png(src.path(), "wide.png", 600, 300);
    let small = png(src.path(), "small.png", 128, 128);
    let broken = {
        let p = png(src.path(), "broken.png", 400, 400);
        let b = std::fs::read(&p).unwrap();
        std::fs::write(&p, &b[..b.len() / 2]).unwrap();
        p
    };
    let text = src.path().join("notes.png");
    std::fs::write(&text, "not a picture").unwrap();
    let words = src.path().join("words.svg");
    std::fs::write(
        &words,
        r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 64"><text x="4" y="40">Studio</text></svg>"#,
    )
    .unwrap();
    appearance_tab(&mut r, "Logo and icon");
    for (file, says) in [
        (&wide, "The picture is 600 × 300 px: it must be square."),
        (
            &small,
            "The picture is 128 px: it must be at least 256 px on a side.",
        ),
        (&broken, "The picture is damaged and cannot be opened."),
        (&text, "Not a PNG or SVG picture."),
        (&words, "The SVG draws nothing Cantus can show"),
    ] {
        upload(&mut r, file);
        assert!(
            r.app.appearance.own_logo.is_none(),
            "{}: refused",
            file.display()
        );
        assert!(
            r.text_starting(says).is_some(),
            "{}: says «{says}»",
            file.display()
        );
    }
    assert_eq!(r.app.window_icon.wanted_own(), None);
}

#[test]
fn the_matrix_footer_spells_out_the_cell_under_the_hand() {
    let _t = turn();
    let mut r = rig();
    r.app.show_pane(Pane::Routing);
    r.idle(4);
    for word in ["Output", "Sidechain", "Mixer strips"] {
        assert!(r.text(word).is_some(), "«{word}» in the matrix");
    }
    assert!(
        r.text_starting("Point at a cell").is_some(),
        "the footer at rest"
    );
    let g = r.app.routing_view.geometry().cloned().expect("drawn");
    // Row 0's own column (the master is column 0): not possible, said in the footer.
    let own = g.cell_rect(0, 1);
    r.hover(own.center());
    r.idle(2);
    assert!(
        r.texts
            .iter()
            .any(|p| p.text.contains("cannot route into itself") && p.text.contains('→')),
        "the footer names the route and says why"
    );
    // An empty cell clicked: a send, and the footer names its level.
    let cell = g.cell_rect(0, g.cols - 1);
    r.click(cell.center());
    r.hover(cell.center());
    r.idle(2);
    assert!(
        r.texts.iter().any(|p| p.text.contains("send 0.0 dB")),
        "the footer gives the new send's level: {:?}",
        r.texts
            .iter()
            .filter(|p| p.text.contains('→'))
            .map(|p| &p.text)
            .collect::<Vec<_>>()
    );
}

/// r51:window — the matrix in a short pane (a 1 600 × 560 window, where the routing tab under
/// the arrangement shows three rows and a half; eighty buses, a dozen tracks): its heads are
/// frozen. Scrolled down, the column names stay where they were and
/// the corner's block title names the block now under them («Tracks», not the strips no
/// longer seen); scrolled sideways (Shift and the wheel), the row names stay where they were.
#[test]
fn the_matrix_heads_stay_put_in_a_short_pane() {
    let _t = turn();
    let mut p = cantus_core::Project::new("Many");
    for i in 0..80 {
        let s = p.make_strip(format!("Bus {}", i + 1));
        p.strips.push(s);
    }
    for i in 0..12 {
        let t = p.make_track(format!("Track {}", i + 1));
        p.tracks.push(t);
    }
    let mut r = Rig::new(p);
    r.size = egui::vec2(1600.0, 560.0);
    // *All*, as the toolbar's filter chooses it: eighty buses are past *In use*'s default.
    r.app.routing_view.set_in_use(false);
    r.app.show_pane(Pane::Routing);
    r.idle(6);
    r.shot("matrix-short-top");
    let g = r.app.routing_view.geometry().cloned().expect("drawn");
    let content = g.content();
    assert!(
        content.y > g.body.height() * 2.0 && content.x > g.body.width(),
        "the pane is short and narrow for its matrix: {content:?} in {:?}",
        g.body
    );
    let corner = Rect::from_min_max(
        egui::pos2(g.row_head.left(), g.col_head.top()),
        egui::pos2(g.row_head.right(), g.body.top()),
    );
    r.must_in("Mixer strips", corner);
    let col_name = r.must_in("Bus 1", g.col_head);
    let row_name = r.must_in("Track 1", g.row_head);
    // Down to the foot: the tracks under the frozen column names.
    for _ in 0..80 {
        r.wheel(g.body.center(), -5.0, Modifiers::NONE);
        let now = r.app.routing_view.geometry().unwrap();
        if now.scroll.y + now.body.height() >= now.content().y - 0.5 {
            break;
        }
    }
    let down = r.app.routing_view.geometry().cloned().unwrap();
    assert!(down.scroll.y > 0.0, "the wheel scrolled the block");
    assert_eq!(down.col_head, g.col_head, "the column heads did not move");
    assert_eq!(
        r.must_in("Bus 1", g.col_head),
        col_name,
        "the first column's name is where it was"
    );
    assert!(down.tracks_on_top(), "the tracks are the block on top");
    r.must_in("Tracks", corner);
    assert!(
        r.texts
            .iter()
            .all(|t| !(t.text.trim() == "Mixer strips" && t.seen.is_positive())),
        "the corner no longer names the strips"
    );
    let last = r.must_in("Track 12", g.row_head);
    r.shot("matrix-short-foot");
    // Sideways: the row names stay; the columns pass under the corner.
    for _ in 0..80 {
        r.wheel(g.body.center(), -5.0, Modifiers::SHIFT);
        let now = r.app.routing_view.geometry().unwrap();
        if now.scroll.x > 0.0 {
            break;
        }
    }
    let side = r.app.routing_view.geometry().cloned().unwrap();
    assert!(side.scroll.x > 0.0, "Shift and the wheel scrolled sideways");
    assert_eq!(side.row_head, g.row_head, "the row heads did not move");
    assert_eq!(
        r.must_in("Track 12", g.row_head),
        last,
        "the row names are where they were"
    );
    r.shot("matrix-short-side");
    // Back to the top: the strips' title again.
    for _ in 0..80 {
        r.wheel(g.body.center(), 5.0, Modifiers::NONE);
        if r.app.routing_view.geometry().unwrap().scroll.y == 0.0 {
            break;
        }
    }
    r.must_in("Mixer strips", corner);
    assert_eq!(r.must_in("Track 1", g.row_head).left(), row_name.left());
}

#[test]
fn the_session_slots_are_blank_and_its_heads_are_the_desk_s() {
    let _t = turn();
    let mut r = Rig::new(cantus_ui::views::session::demo::project(6, 6));
    r.app.show_pane(Pane::Session);
    r.idle(4);
    let g = r.app.session_view.geo.clone().expect("laid out");
    let p = r.app.project();
    let empty = (0..g.tracks.len())
        .flat_map(|i| (0..g.scenes.len()).map(move |j| (i, j)))
        .find(|(i, j)| {
            let slot = cantus_core::session::SlotRef::new(g.tracks[*i], g.scenes[*j]);
            p.slot_clip(slot).is_none() && !p.track(g.tracks[*i]).unwrap().armed
        })
        .expect("an empty slot");
    assert!(r.text("+ clip").is_none(), "blank at rest");
    r.hover(g.cell(empty.0, empty.1).center());
    r.idle(2);
    assert!(r.text("+ clip").is_some(), "«+ clip» under the hand");
    // The head's record dot arms its track; its unboxed M mutes it.
    let head = g.head(0);
    let keys = cantus_ui::views::session::paint::head_keys(head, g.k);
    let t0 = g.tracks[0];
    let armed = r.app.project().track(t0).unwrap().armed;
    r.click(keys[0].center());
    assert_eq!(
        r.app.project().track(t0).unwrap().armed,
        !armed,
        "the dot arms"
    );
    r.click(keys[1].center());
    assert!(r.app.project().track(t0).unwrap().muted, "M mutes");
}

#[test]
fn prepare_to_record_reads_first_what_matters() {
    let _t = turn();
    let mut r = rig();
    r.app.record_mode_ask();
    r.idle(4);
    assert!(r.app.freeze.record.ask.is_some(), "asked");
    for word in [
        "Recommended",
        "Baked",
        "Locked",
        "Prepare",
        "Cancel",
        "cancels",
    ] {
        assert!(r.text(word).is_some(), "«{word}»");
    }
    assert!(
        r.text_starting("Cantus fixes the sound").is_some(),
        "the one sentence"
    );
    assert!(
        r.text_starting("This does not shorten").is_none(),
        "the rest is folded"
    );
    let baked = r.must("Baked");
    r.click(baked.center());
    assert!(
        !r.app.freeze.record.options.master_live,
        "a card chosen by a click"
    );
    // With the master baked the mix's cards are off: a click leaves them.
    let before = r.app.freeze.record.options.mix_live;
    let locked = r.must("Locked");
    r.click(locked.center());
    assert_eq!(r.app.freeze.record.options.mix_live, before);
    let details = r.text_starting("Details:").expect("Details");
    r.click(details.center());
    r.idle(2);
    assert!(
        r.text_starting("This does not shorten").is_some(),
        "unfolded"
    );
    r.key(Key::Escape, Modifiers::NONE);
    r.idle(2);
    assert!(r.app.freeze.record.ask.is_none(), "Esc cancels");
}

#[test]
fn the_mastering_assistant_has_its_footer() {
    let _t = turn();
    let mut r = rig();
    cantus_ui::ai_tools::listen::panel::open(&mut r.app);
    r.idle(4);
    for word in [
        "Platform",
        "Style",
        "Listen to",
        "Listen and propose",
        "Cancel",
        "cancels",
    ] {
        assert!(r.text(word).is_some(), "«{word}»");
    }
    assert!(r.text_starting("Listens to the song").is_some());
    let cancel = r.must("Cancel");
    r.click(cancel.center());
    r.idle(2);
    assert!(!r.app.listen.panel.open, "Cancel closes it");
}

#[test]
fn a_menu_says_delete_in_the_destructive_red() {
    let _t = turn();
    let mut r = rig();
    let bar = cantus_ui::views::transport::last_layout(&r.ctx)
        .map(|(b, _)| b)
        .expect("the top bar");
    let edit = r
        .texts
        .iter()
        .rev()
        .find(|t| t.text.trim() == "Edit" && bar.contains_rect(t.rect))
        .map(|t| t.rect)
        .unwrap_or_else(|| {
            panic!(
                "Edit in the bar: {:?}",
                r.texts.iter().map(|t| &t.text).collect::<Vec<_>>()
            )
        });
    r.click(edit.center());
    r.idle(3);
    let at: Rect = r.must("Delete");
    let s = cantus_ui::kit::Style::current();
    let want = cantus_ui::kit::menu_slate::danger_ink(&s, false);
    let mut found = None;
    for c in r.shapes() {
        find_text(&c.shape, "Delete", &mut found);
    }
    let (color, rect) = found.expect("Delete painted");
    assert!(rect.intersects(at));
    assert_eq!(color, want, "Delete in the destructive red");
    // Copy is in the menu's own ink.
    let mut copy = None;
    for c in r.shapes() {
        find_text(&c.shape, "Copy", &mut copy);
    }
    assert_ne!(copy.expect("Copy").0, want);
}

/// What `eframe::App::ui` does after the frame: the window is given the icon it asks for
/// (here a window with no native handle, so through eframe's viewport command).
fn give_icon(r: &mut Rig) {
    struct NoWindow;
    impl raw_window_handle::HasWindowHandle for NoWindow {
        fn window_handle(
            &self,
        ) -> Result<raw_window_handle::WindowHandle<'_>, raw_window_handle::HandleError> {
            Err(raw_window_handle::HandleError::Unavailable)
        }
    }
    let ctx = r.ctx.clone();
    r.app.window_icon.sync(&ctx, &NoWindow);
}

fn find_text(shape: &egui::Shape, word: &str, out: &mut Option<(egui::Color32, Rect)>) {
    match shape {
        egui::Shape::Text(t) if t.galley.text() == word => {
            let c = t.override_text_color.unwrap_or(t.fallback_color);
            *out = Some((c, t.visual_bounding_rect()));
        }
        egui::Shape::Vec(v) => v.iter().for_each(|s| find_text(s, word, out)),
        _ => {}
    }
}

/// Export's numbers are live (board 11): clicking another format changes the size tile — a
/// WAV of the song is larger than its MP3 — and the format tile names it.
#[test]
fn the_export_size_tile_follows_the_format() {
    let _t = turn();
    let mut r = rig();
    cantus_ui::views::export::open(&mut r.app, None);
    r.idle(4);
    let geo = |r: &Rig, name: &str| {
        cantus_ui::views::export_dialog::geo(&r.ctx, name)
            .unwrap_or_else(|| panic!("{name} not drawn"))
    };
    let words_in = |r: &Rig, at: Rect| -> Vec<String> {
        r.texts
            .iter()
            .filter(|p| at.contains(p.rect.center()))
            .map(|p| p.text.clone())
            .collect()
    };
    // The size as a number of megabytes (the tile's value and its unit).
    let megabytes = |r: &Rig| -> f64 {
        let words = words_in(r, geo(r, "tile.size"));
        let value: f64 = words
            .iter()
            .find_map(|w| w.replace(',', ".").parse::<f64>().ok())
            .unwrap_or_else(|| panic!("a number in the size tile: {words:?}"));
        if words.iter().any(|w| w == "GB") {
            value * 1024.0
        } else {
            value
        }
    };
    let wav = geo(&r, "export_audio.row.format#0");
    r.click(wav.center());
    r.idle(2);
    assert!(words_in(&r, geo(&r, "tile.format"))
        .iter()
        .any(|w| w == "WAV"));
    let as_wav = megabytes(&r);
    let mp3 = geo(&r, "export_audio.row.format#2");
    r.click(mp3.center());
    r.idle(2);
    assert!(words_in(&r, geo(&r, "tile.format"))
        .iter()
        .any(|w| w == "MP3"));
    let as_mp3 = megabytes(&r);
    assert!(
        as_wav > as_mp3 * 2.0,
        "the size follows the format: WAV {as_wav} MB, MP3 {as_mp3} MB"
    );
    // The length tile reads as a clock.
    assert!(
        words_in(&r, geo(&r, "tile.length"))
            .iter()
            .any(|w| w.contains(':')),
        "the length as m:ss"
    );
    // The seldom-touched rows are folded until «Details» is opened.
    assert!(cantus_ui::views::export_dialog::geo(&r.ctx, "export_audio.row.tail").is_none());
    let details = geo(&r, "details");
    r.click(details.center());
    r.idle(2);
    assert!(cantus_ui::views::export_dialog::geo(&r.ctx, "export_audio.row.tail").is_some());
}
