//! Readings of the main window that must be seen whole (round 51), through
//! `CantusApp::assemble` and real frames:
//!
//! - the clock's figures stand in the middle of their glass, under the legend, with clear
//!   glass below them, in its three faces and in every size of the top bar;
//! - the playhead's tab in the ruler stays whole at both ends while its line stays on the
//!   time, and no bar number is painted under it; the piano roll's marker likewise;
//! - the master meter's figure reads whole at the quietest and the loudest;
//! - the inspector offers a track the colours its menu offers first.
//!
//! A binary of its own: the installed tokens are the process's.

mod paths_rig;

use cantus_core::{Project, Ticks};
use cantus_ui::app::CentralView;
use cantus_ui::i18n::{set_thread_locale, Locale};
use cantus_ui::kit::appearance::Mode;
use cantus_ui::kit::tokens::{Density, Form};
use cantus_ui::views::owner_look::ClockFace;
use cantus_ui::views::transport::{self, layout::Group};
use egui::{pos2, vec2, Rect};
use paths_rig::*;

/// The tests share the process's installed theme: one at a time.
fn theme_turn() -> std::sync::MutexGuard<'static, ()> {
    static M: std::sync::Mutex<()> = std::sync::Mutex::new(());
    M.lock().unwrap_or_else(|e| e.into_inner())
}

/// A track with a clip of 32 bars.
fn song() -> Project {
    let mut p = Project::new("Song");
    p.tracks.clear();
    let mut t = p.make_track("Part".to_string());
    let mut c = p.make_clip("Verse".to_string(), Ticks::ZERO, Ticks::beats(128));
    for k in 0..64i64 {
        let n = p.make_note(Ticks::beats(2 * k), Ticks::beats(1), 60, 100);
        c.notes.push(n);
    }
    t.clips.push(c);
    p.tracks.push(t);
    p
}

fn rig() -> Rig {
    let mut r = Rig::new(song());
    r.size = vec2(2560.0, 900.0);
    r.app.workflow.start.close();
    r.pointer = pos2(1200.0, 890.0);
    r.idle(6);
    r
}

fn wear(r: &mut Rig, theme: &str, dark: bool, density: Density) {
    let mode = if dark { Mode::Dark } else { Mode::Light };
    r.app.appearance.mode = mode;
    r.app.appearance.assign(mode, format!("preset:{theme}"));
    let form = Form {
        density,
        ..Form::default()
    };
    if dark {
        r.app.appearance.dark.form = Some(form);
    } else {
        r.app.appearance.light.form = Some(form);
    }
    r.app.apply_appearance();
}

/// Where a group of the top bar lies.
fn group(r: &Rig, g: Group) -> Rect {
    let (bar, l) = transport::last_layout(&r.ctx).expect("drawn");
    let s = l.span_of(g).expect("on the bar");
    Rect::from_min_max(
        pos2(bar.left() + s.x0, bar.top()),
        pos2(bar.left() + s.x1, bar.bottom()),
    )
}

/// The clock's glass, seen: the rows of pixels its legend and its figures take, and the clear
/// ones between and under them, in points (the bar's density changes the room round the
/// glass, never the glass).
fn glass_gaps(r: &Rig) -> (f32, f32) {
    let ppp = r.ctx.pixels_per_point();
    let at = group(r, Group::Position);
    let legend = r.must_in("BAR · BEAT · TICK", at);
    let canvas = r.canvas();
    let px = |v: f32| (v * ppp).round() as usize;
    // Inside the glass's edge, its corners and the shadow along its top.
    let (left, right) = (px(at.left() + 5.0), px(legend.right()));
    let (top, foot) = (px(at.center().y - 17.0) + 3, px(at.center().y + 17.0));
    let inked = |y: usize| {
        let mut row: Vec<[u8; 4]> = (left..right).map(|x| canvas.pixel(x, y)).collect();
        let sum = |p: &[u8; 4]| p[0] as u32 + p[1] as u32 + p[2] as u32;
        row.sort_by_key(sum);
        let ground = row[row.len() / 2];
        let off = |p: &[u8; 4]| (0..3).map(|c| p[c].abs_diff(ground[c])).max().unwrap_or(0);
        row.iter().any(|p| off(p) > 48)
    };
    let mut runs: Vec<(usize, usize)> = Vec::new();
    for y in (top..foot).filter(|y| inked(*y)) {
        match runs.last_mut() {
            Some((_, to)) if *to == y => *to = y + 1,
            _ => runs.push((y, y + 1)),
        }
    }
    assert_eq!(runs.len(), 2, "the legend, then the figures: {runs:?}");
    let points = |n: usize| n as f32 / ppp;
    (points(runs[1].0 - runs[0].1), points(foot - runs[1].1))
}

#[test]
fn the_clock_s_figures_stand_in_the_middle_of_clear_glass() {
    let _one = theme_turn();
    let mut r = rig();
    // Bar 8, beat 4: figures of the full height.
    r.app
        .engine
        .set_heard_for_tests(Ticks::beats(7 * 4 + 3), false);
    let faces = ClockFace::ALL;
    let sizes = [Density::Normal, Density::Compact, Density::Comfortable];
    // The bar at every size and scale in the default theme; the other lettering and a light
    // theme at the plain one.
    let mut cases = Vec::new();
    for native in [1.0f32, 1.25, 2.0] {
        for size in sizes {
            cases.push(("slate_night", true, size, native));
        }
    }
    for (theme, dark) in [
        ("graphite_night", true),
        ("studio_ink_night", true),
        ("talavera", false),
    ] {
        cases.push((theme, dark, sizes[0], 1.25));
    }
    let mut failed = Vec::new();
    for (theme, dark, density, native) in cases {
        wear(&mut r, theme, dark, density);
        let window = vec2(1920.0, 500.0) * native;
        r.screen = Some(Physical {
            window,
            monitor: window,
            native,
        });
        for face in faces {
            r.app.settings.look.clock_face = face;
            let look = r.app.settings.look.clone();
            cantus_ui::views::owner_look::set(&mut r.app, look);
            r.idle(4);
            let (over, under) = glass_gaps(&r);
            let what = format!("{theme} {density:?} at {native} {face:?}: {over:.2} / {under:.2}");
            eprintln!("{what}");
            if theme != "slate_night" || native == 1.25 {
                r.shot(&format!("clock-{theme}-{density:?}-{face:?}"));
            }
            let px = 1.0 / native;
            if under < 3.0 - 0.02 || (over - under).abs() > 2.0 * px + 0.01 {
                failed.push(what);
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn the_playhead_s_tab_is_whole_at_both_ends_and_no_number_lies_under_it() {
    let _one = theme_turn();
    let mut r = rig();
    let plain = r.app.arrangement.geometry().expect("drawn");
    r.app.arrangement.px_per_beat = 30.0;
    r.app.arrangement.scroll_beats = 16.0;
    let at = |r: &mut Rig, beats: f32| {
        let t = Ticks((beats * cantus_core::PPQ as f32) as i64);
        r.app.engine.set_heard_for_tests(t, false);
        r.idle(3);
    };
    let ends = 16.0 + plain.width / 30.0;
    // By the left end, on a bar, on a beat, by the right end.
    for (i, beats) in [16.0, 16.5, 24.0, 25.25, ends - 0.5, ends - 0.05]
        .into_iter()
        .enumerate()
    {
        at(&mut r, beats);
        let g = r.app.arrangement.geometry().expect("drawn");
        assert_eq!((g.px_per_beat, g.scroll_beats), (30.0, 16.0));
        let (tab, words) = r.app.arrangement.ruler.tab().expect("in view");
        let words = words.to_string();
        r.shot(&format!("tab-{i}"));
        assert!(
            tab.left() >= g.left - 0.51 && tab.right() <= g.left + g.width + 0.51,
            "{words}: {tab:?} leaves the ruler {} to {}",
            g.left,
            g.left + g.width
        );
        // Its line on the exact time, under its point: the tab's own colour.
        let c = r.canvas();
        let ppp = r.ctx.pixels_per_point();
        let x = g.x(beats).clamp(g.left, g.left + g.width - 1.0);
        let y = ((g.body_top - 3.0) * ppp) as usize;
        let of = c.pixel(
            ((tab.left() + 3.0) * ppp) as usize,
            (tab.center().y * ppp) as usize,
        );
        let near = (-1i32..=1).any(|d| c.pixel(((x * ppp) as i32 + d).max(0) as usize, y) == of);
        assert!(near, "{words}: its line is not at {x}");
        // No bar number or beat's name under it: nothing there but its own figures, which
        // are painted one by one.
        let row = Rect::from_min_max(pos2(g.left, tab.top()), pos2(g.left + g.width, g.body_top));
        let number = |t: &str| t.trim().chars().all(|c| c.is_ascii_digit() || c == '.');
        let mut under: Vec<&Painted> = r
            .texts
            .iter()
            .filter(|p| number(&p.text) && row.contains(p.rect.center()) && p.rect.intersects(tab))
            .collect();
        under.sort_by(|a, b| a.rect.left().total_cmp(&b.rect.left()));
        let under: String = under.iter().map(|p| p.text.as_str()).collect();
        assert_eq!(under, words, "painted at the tab {tab:?}");
        // The bars away from it keep theirs.
        assert!(r.text("12").is_some(), "{words}: bar 12 is numbered");
    }
    // Out of view, no tab holds on to the end.
    at(&mut r, 2.0);
    assert!(r.app.arrangement.ruler.tab().is_none());
}

#[test]
fn the_piano_roll_s_marker_covers_no_number() {
    let _one = theme_turn();
    let mut r = rig();
    let (t, c) = {
        let t = &r.app.project().tracks[0];
        (t.id, t.clips[0].id)
    };
    r.app.select_clip(t, c);
    r.app.show_central(CentralView::PianoRoll);
    r.idle(4);
    r.app.piano_roll.px_per_beat = 30.0;
    r.app.piano_roll.scroll_beats = 16.0;
    // Far from bar 7, then on it.
    r.app
        .engine
        .set_heard_for_tests(Ticks::beats(8 * 4 + 2), false);
    r.idle(3);
    let pane = r
        .leaf_of(cantus_ui::views::workspace::Pane::PianoRoll)
        .expect("open");
    let seven = r.must_in("7", pane);
    assert!(r.must_in("8", pane).center().y == seven.center().y);
    r.app.engine.set_heard_for_tests(Ticks::beats(6 * 4), false);
    r.idle(3);
    r.shot("roll-marker");
    let there = |r: &Rig, word: &str| {
        r.texts.iter().any(|p| {
            p.text.trim() == word
                && pane.contains_rect(p.rect)
                && (p.rect.center().y - seven.center().y).abs() < 1.0
        })
    };
    assert!(!there(&r, "7"), "the marker stands over the 7");
    assert!(there(&r, "8") && there(&r, "6"), "the others stay");
}

#[test]
fn the_meter_s_figure_is_whole_at_its_quietest_and_its_loudest() {
    let _one = theme_turn();
    // The peak is held for two seconds, so in each language it only rises.
    let cases = [
        (true, -144.0f32, "\u{2212}144.0"),
        (true, 12.0, "12.0"),
        (false, -96.0, "\u{2212}96.0"),
        (false, 12.0, "12.0"),
        (false, 120.5, "120.5"),
    ];
    let mut failed = Vec::new();
    for locale in [Locale::En, Locale::Es] {
        let mut r = rig();
        set_thread_locale(locale);
        for (lufs, db, words) in cases {
            r.app.settings.topbar.meter_lufs = lufs;
            let mut m = r.app.engine.meters().clone();
            let level = 10f32.powf(db / 20.0);
            m.master = if lufs { [0.0; 2] } else { [level; 2] };
            m.master_loudness.integrated = db;
            r.app.engine.set_meters(m);
            r.idle(3);
            let at = group(&r, Group::Meter);
            let seen: Vec<&Painted> = r
                .texts
                .iter()
                .filter(|p| at.contains(p.rect.center()))
                .collect();
            let whole = seen.iter().any(|p| {
                p.text.trim() == words
                    && !p.elided
                    && p.rect.left() >= at.left()
                    && p.rect.right() <= at.right()
            });
            if !whole {
                let shown: Vec<&str> = seen.iter().map(|p| p.text.as_str()).collect();
                failed.push(format!("{locale:?} {words}: {shown:?}"));
            }
            r.shot(&format!("meter-{locale:?}-{lufs}-{db}"));
        }
    }
    set_thread_locale(Locale::En);
    assert!(failed.is_empty(), "{failed:#?}");
}

#[test]
fn the_inspector_offers_the_theme_s_eight_colours() {
    let _one = theme_turn();
    let mut r = rig();
    let id = r.app.project().tracks[0].id;
    for (theme, dark) in [("talavera", false), ("slate_night", true)] {
        wear(&mut r, theme, dark, Density::Normal);
        r.app.select_track(id);
        r.idle(4);
        let offered = r.app.colour_swatches()[0].clone();
        assert_eq!(offered.len(), 8);
        for i in [2usize, 5] {
            let at = r
                .ctx
                .read_response(egui::Id::new(("insp-swatch", id, i)))
                .expect("the inspector's swatch")
                .rect;
            r.click(at.center());
            r.idle(2);
            assert_eq!(
                r.app.project().track(id).expect("it").color,
                offered[i],
                "{theme}: the inspector's colour {i}, the menu's"
            );
        }
        r.shot(&format!("inspector-{theme}"));
    }
}
