//! GitHub issue #6 (2026-12-22): on Windows 11 at 1080p and at 1440p, both at 125 %, the
//! clip's right-click menu after recording a clip ran past the foot of the screen with
//! nothing to scroll, its last rows out of reach. Reached as the user reaches it: the app
//! assembled (the paths rig) in a maximised window on such a screen — 1 536 × 816 points
//! (1 920 × 1 080 at 125 %, the taskbar off its foot) and 2 048 × 1 093 (1440p at 125 %) — an
//! audio clip just recorded on its track, right-clicked in the arrangement. The menu lies
//! inside the window, nothing of the window is drawn past its edges, and every row can be
//! reached: the menu's last row comes into view under the wheel.
//!
//! And the menu bar (the same issue): with one of its menus open, the pointer on another
//! word opens that one, as Windows' and FL's bars do.

mod paths_rig;
mod popup_audit;

use cantus_core::audio::AudioSource;
use cantus_core::{AudioSourceId, Command, Ticks};
use cantus_ui::views::workspace::Pane;
use egui::{Pos2, Rect, Vec2};
use paths_rig::*;
use popup_audit::*;

/// A short mono WAV (silence), as a recording leaves one.
fn wav(path: &std::path::Path) {
    let frames = 48_000u32 * 4;
    let data = frames * 2;
    let mut b: Vec<u8> = Vec::new();
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&1u16.to_le_bytes());
    b.extend_from_slice(&48_000u32.to_le_bytes());
    b.extend_from_slice(&96_000u32.to_le_bytes());
    b.extend_from_slice(&2u16.to_le_bytes());
    b.extend_from_slice(&16u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data.to_le_bytes());
    b.resize(b.len() + data as usize, 0);
    std::fs::write(path, b).unwrap();
}

/// The rig on a screen `window` physical pixels big at 125 %, with a take just recorded on
/// a new audio track; the take's place on screen.
fn recorded(window: Vec2, dir: &std::path::Path) -> (Rig, Pos2) {
    data();
    let mut r = Rig::new(cantus_ui::starter_project());
    r.screen = Some(Physical {
        window,
        monitor: Vec2::new(window.x, window.y + 60.0),
        native: 1.25,
    });
    r.idle(4);
    r.app.add_audio_track();
    let track = r.app.selected_track.expect("the audio track");
    let path = dir.join("Audio 1 take 1.wav");
    wav(&path);
    let id = AudioSourceId(r.app.bus.alloc_id());
    r.app.exec(Command::InsertAudioSource {
        source: AudioSource {
            id,
            name: "Audio 1 take 1".into(),
            path: path.to_string_lossy().into_owned(),
            sample_rate: 48_000,
            channels: 1,
            frames: 48_000 * 4,
            sha256: None,
            recorded: true,
        },
    });
    let mut clip = r
        .app
        .bus
        .new_clip("Audio 1 take 1", Ticks::beats(4), Ticks::beats(8));
    clip.audio = Some(cantus_core::AudioRegion::of(id));
    let cid = clip.id;
    r.app.exec(Command::InsertClip {
        track,
        clip: Box::new(clip),
    });
    r.app.select_clip(track, cid);
    r.app.workspace.reveal(Pane::Arrangement);
    r.idle(6);
    let g = r
        .app
        .arrangement
        .geometry()
        .expect("the arrangement is drawn");
    let i = r
        .app
        .project()
        .tracks
        .iter()
        .position(|t| t.id == track)
        .unwrap();
    let row = g.rows[i];
    let at = Pos2::new(g.x(8.0), row.top + row.height * 0.5);
    (r, at)
}

/// Everything painted lies inside the window (each shape where its clip lets it show).
fn drawn_outside(r: &Rig, window: Rect) -> Vec<Rect> {
    r.shapes()
        .iter()
        .filter_map(|c| {
            let seen = c.shape.visual_bounding_rect().intersect(c.clip_rect);
            (seen.is_positive() && !window.expand(1.0).contains_rect(seen)).then_some(seen)
        })
        .collect()
}

/// The clip's menu in `look` on a `window`-pixel screen at 125 % (`size` points); shot to
/// `CANTUS_PATHS_SHOTS` as `menu125-<name>-<look>.png` when that is set.
fn the_clip_menu_fits(window: Vec2, size: Vec2, name: &str, look: (&str, bool)) {
    let dir = tempfile::tempdir().unwrap();
    let (mut r, at) = recorded(window, dir.path());
    wear(&mut r, look.0, look.1);
    assert!(
        (r.size - size).length() < 1.0,
        "the window is {:?} points, not {size:?}",
        r.size
    );
    let screen = Rect::from_min_size(Pos2::ZERO, r.size);
    let was = floating(&r);
    r.press(at, egui::PointerButton::Secondary);
    r.idle(12);
    let opened = opened_since(&r, &was);
    let sheet = opened
        .iter()
        .map(|(_, r)| *r)
        .max_by(|a, b| a.area().total_cmp(&b.area()))
        .expect("the clip's menu opened");
    r.shot(&format!("menu125-{name}-{}", look.0));
    assert!(
        screen.expand(0.5).contains_rect(sheet),
        "the menu {sheet:?} runs out of the window {screen:?}"
    );
    let outside = drawn_outside(&r, screen);
    assert!(outside.is_empty(), "drawn outside the window: {outside:?}");
    // Every row reachable: the lists' foot comes into the sheet under the wheel.
    let lists = |r: &mut Rig| {
        cantus_ui::kit::widgets::record_lists(true);
        r.idle(1);
        let l = cantus_ui::kit::widgets::take_lists();
        cantus_ui::kit::widgets::record_lists(false);
        l.into_iter()
            .map(|(l, _)| l)
            .filter(|l| sheet.intersects(*l) || l.top() >= sheet.bottom())
            .collect::<Vec<Rect>>()
    };
    let first = lists(&mut r);
    assert!(!first.is_empty(), "the menu's rows are lists");
    let foot = |l: &[Rect]| l.iter().map(|r| r.bottom()).fold(f32::MIN, f32::max);
    let tall = foot(&first) - first.iter().map(|r| r.top()).fold(f32::MAX, f32::min);
    println!(
        "{size:?}: the menu {sheet:?}, its rows {tall:.0} pt tall in a window {:.0} tall",
        screen.height()
    );
    let mut reached = foot(&first) <= sheet.bottom() + 0.5;
    for _ in 0..60 {
        if reached {
            break;
        }
        r.wheel(sheet.center(), -3.0, egui::Modifiers::NONE);
        r.idle(2);
        reached = foot(&lists(&mut r)) <= sheet.bottom() + 0.5;
    }
    r.shot(&format!("menu125-{name}-{}-scrolled", look.0));
    assert!(reached, "the menu's last row never comes into view");
    let outside = drawn_outside(&r, screen);
    assert!(outside.is_empty(), "scrolled, drawn outside: {outside:?}");
}

#[test]
fn the_clip_menu_after_a_recording_fits_1080p_at_125_percent() {
    let _theme_turn = theme_turn();
    for look in [("slate_lapis_calm", false), ("slate_lapis_paper", true)] {
        the_clip_menu_fits(
            Vec2::new(1920.0, 1020.0),
            Vec2::new(1536.0, 816.0),
            "1080p",
            look,
        );
    }
}

#[test]
fn the_clip_menu_after_a_recording_fits_1440p_at_125_percent() {
    let _theme_turn = theme_turn();
    for look in [("slate_lapis_calm", false), ("slate_lapis_paper", true)] {
        the_clip_menu_fits(
            Vec2::new(2560.0, 1366.25),
            Vec2::new(2048.0, 1093.0),
            "1440p",
            look,
        );
    }
}

/// With File open, the pointer on Edit opens Edit (and closes File), then on Clip, Clip.
#[test]
fn hovering_another_word_of_the_bar_opens_its_menu() {
    let _theme_turn = theme_turn();
    data();
    let mut r = Rig::new(cantus_ui::starter_project());
    r.screen = Some(Physical::maximised(Vec2::new(1920.0, 1080.0), 1.25));
    r.idle(4);
    let bar = cantus_ui::views::transport::last_layout(&r.ctx)
        .map(|(b, _)| b)
        .expect("the top bar");
    let word = |r: &Rig, k: &str| {
        let w = cantus_ui::i18n::t(k);
        r.texts
            .iter()
            .rev()
            .find(|t| t.text == w && bar.contains_rect(t.seen))
            .map(|t| t.seen.center())
            .unwrap_or_else(|| panic!("{w} is not on the bar"))
    };
    let open = |r: &Rig, i: usize| {
        egui::Popup::is_id_open(&r.ctx, egui::Id::new(("toolbar-menu", i)).with("popup"))
    };
    let file = word(&r, "menu.file");
    r.click(file);
    r.idle(3);
    assert!(open(&r, 0), "File opens on a click");
    for (i, k) in [(1, "menu.edit"), (2, "menu.clip")] {
        let at = word(&r, k);
        r.hover(at);
        r.idle(3);
        assert!(open(&r, i), "{k} opens under the pointer");
        assert!(!open(&r, i - 1), "the one before closed");
    }
    // Closed, hovering opens nothing: a click is still what opens the bar.
    r.key(egui::Key::Escape, egui::Modifiers::NONE);
    r.idle(3);
    let edit = word(&r, "menu.edit");
    r.hover(edit);
    r.idle(3);
    assert!(
        !(0..6).any(|i| open(&r, i)),
        "no menu opens by hovering alone"
    );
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
