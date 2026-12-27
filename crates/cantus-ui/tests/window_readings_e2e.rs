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
/// ones between and under them, in points of a bar at 100 %.
fn glass_gaps(r: &Rig, k: f32) -> (f32, f32) {
    let ppp = r.ctx.pixels_per_point();
    let at = group(r, Group::Position);
    let legend = r.must_in("BAR · BEAT · TICK", at);
    let canvas = r.canvas();
    let px = |v: f32| (v * ppp).round() as usize;
    // Inside the glass's edge, its corners and the shadow along its top.
    let (left, right) = (px(at.left() + 5.0 * k), px(legend.right()));
    let (top, foot) = (
        px(at.center().y - 17.0 * k) + 3,
        px(at.center().y + 17.0 * k),
    );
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
    let points = |n: usize| n as f32 / ppp / k;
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
    let sizes = [
        (Density::Normal, 1.0),
        (Density::Compact, 0.85),
        (Density::Comfortable, 1.15),
    ];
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
    for (theme, dark, (density, k), native) in cases {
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
            let (over, under) = glass_gaps(&r, k);
            let what = format!("{theme} {density:?} at {native} {face:?}: {over:.2} / {under:.2}");
            eprintln!("{what}");
            if theme != "slate_night" || native == 1.25 {
                r.shot(&format!("clock-{theme}-{density:?}-{face:?}"));
            }
            let px = 1.0 / native / k;
            if under < 3.0 - 0.02 || (over - under).abs() > 2.0 * px + 0.01 {
                failed.push(what);
            }
        }
    }
    assert!(failed.is_empty(), "{failed:#?}");
}
