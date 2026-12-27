//! Round 51's five themes the way a user meets them (ADR 0201), through
//! `CantusApp::assemble`, Settings ▸ Appearance, the menus and the keys:
//!
//! - a click on a theme's tile puts it on: its tokens, its picture past the song's end, its
//!   colours for the next track; the tracks there keep theirs;
//! - the picture changes no pixel left of the song's edge, and with its switch off not one
//!   pixel of the lanes changes; the switch is only where a theme has a picture, frees it at
//!   once and is kept across a restart;
//! - it keeps clear of a clip dragged past the end and of the playhead, comes back when they
//!   go, and at rest asks for no frame;
//! - an empty song and a small room show none;
//! - *Recolour the tracks with the theme*, from the View menu, is one step for Ctrl+Z.
//!
//! A binary of its own: the installed tokens are the process's.

mod paths_rig;

use cantus_core::{Color, Project, Ticks};
use cantus_ui::kit::appearance::PRESETS;
use cantus_ui::kit::tokens;
use cantus_ui::raster::Canvas;
use cantus_ui::views::arrangement::light::Painted;
use cantus_ui::views::workspace_settings::{open, tile_of, SettingsPage, SIDEBAR_W};
use cantus_ui::views::workspace_ticker as ticker;
use egui::{pos2, vec2, Event, Key, Modifiers, Rect};
use paths_rig::*;
use std::time::{Duration, Instant};

const FIVE: [&str; 5] = ["vitral", "obsidiana", "talavera", "aurora", "neon"];
/// Where the song ends, in beats.
const END: i64 = 16;

/// The tests share the process's installed theme: one at a time.
fn theme_turn() -> std::sync::MutexGuard<'static, ()> {
    static M: std::sync::Mutex<()> = std::sync::Mutex::new(());
    M.lock().unwrap_or_else(|e| e.into_inner())
}

/// Three tracks in the program's first three colours, each a clip of notes to [`END`].
fn song() -> Project {
    let mut p = Project::new("Song");
    p.tracks.clear();
    for i in 0..3i64 {
        let mut t = p.make_track(format!("Part {i}"));
        t.color = Color::PALETTE[i as usize];
        let (start, length) = (Ticks::beats(4 * i), Ticks::beats(END - 4 * i));
        let mut c = p.make_clip(format!("Verse {i}"), start, length);
        for k in 0..16i64 {
            let at = Ticks(Ticks::beats(1).0 * k / 2);
            let n = p.make_note(at, Ticks(Ticks::beats(1).0 / 3), 48 + (k % 12) as u8, 100);
            c.notes.push(n);
        }
        t.clips.push(c);
        p.tracks.push(t);
    }
    p
}

/// The app on `project` in a window tall enough for the lanes to have room.
fn rig(project: Project) -> Rig {
    let mut r = Rig::new(project);
    roomy(&mut r);
    r
}

fn roomy(r: &mut Rig) {
    r.size = vec2(1600.0, 1300.0);
    r.app.workflow.start.close();
    r.pointer = pos2(20.0, 1290.0);
    r.idle(6);
}

/// The settings page's body, where the tiles scroll.
fn page(r: &Rig) -> Rect {
    let w = r
        .ctx
        .memory(|m| m.area_rect(egui::Id::new("cantus-settings")))
        .expect("Settings is open");
    Rect::from_min_max(
        pos2(w.left() + SIDEBAR_W + 24.0, w.top() + 52.0),
        pos2(w.right() - 12.0, w.bottom() - 56.0),
    )
}

/// Wheel the page until `find` gives a rectangle inside it.
fn scroll_to(r: &mut Rig, what: &str, find: impl Fn(&Rig) -> Option<Rect>) -> Rect {
    for _ in 0..80 {
        let page = page(r);
        let dy = match find(r) {
            Some(at) if page.contains_rect(at) => return at,
            Some(at) if at.top() < page.top() => 60.0,
            _ => -60.0,
        };
        r.pointer = page.center();
        r.frame(vec![Event::MouseWheel {
            unit: egui::MouseWheelUnit::Point,
            delta: vec2(0.0, dy),
            phase: egui::TouchPhase::Move,
            modifiers: Modifiers::NONE,
        }]);
        r.idle(3);
    }
    panic!("{what} never came into view");
}

fn settings(r: &mut Rig) {
    open(&mut r.app, SettingsPage::Appearance);
    r.idle(30);
}

fn leave_settings(r: &mut Rig) {
    r.app.show_settings = false;
    r.pointer = pos2(20.0, 1290.0);
    r.idle(12);
}

/// Click the tile of theme `id` on Settings ▸ Appearance, and leave.
fn choose(r: &mut Rig, id: &str) {
    settings(r);
    let n = tile_of(id).unwrap_or_else(|| panic!("{id} has a tile"));
    let at = scroll_to(r, id, |r| {
        r.ctx
            .read_response(egui::Id::new(("look-family", n)))
            .map(|x| x.rect)
    });
    r.click(at.center());
    leave_settings(r);
}

/// Click `word` of the quiet light's switch, and leave.
fn switch(r: &mut Rig, word: &str) {
    settings(r);
    let label = scroll_to(r, "the switch", |r| r.text("Quiet light"));
    let row = Rect::from_min_max(
        pos2(label.right(), label.top() - 6.0),
        pos2(page(r).right(), label.bottom() + 6.0),
    );
    let at = r.must_in(word, row);
    r.click(at.center());
    leave_settings(r);
}

/// Frames until the light has landed and appeared; what it painted.
fn lit(r: &mut Rig) -> Painted {
    let until = Instant::now() + Duration::from_secs(60);
    while !r.app.arrangement.light.has_picture() && Instant::now() < until {
        r.idle(1);
        std::thread::sleep(Duration::from_millis(2));
    }
    r.idle(25);
    r.app.arrangement.light.painted().expect("the light shows")
}

/// The pixels of `area` two frames differ in: how many, and the leftmost's x.
fn differing(a: &Canvas, b: &Canvas, area: Rect) -> (usize, usize) {
    let (mut n, mut left) = (0, usize::MAX);
    for y in area.top().ceil() as usize..area.bottom() as usize {
        for x in area.left().ceil() as usize..area.right() as usize {
            if a.pixel(x, y) != b.pixel(x, y) {
                n += 1;
                left = left.min(x);
            }
        }
    }
    (n, left)
}

/// How many beats into the song the light begins.
fn begins(r: &Rig) -> Option<f32> {
    let at = r.app.arrangement.light.painted()?.from;
    Some(r.app.arrangement.geometry().expect("drawn").beats(at))
}

fn asks_for_nothing(r: &Rig) -> bool {
    ticker::last(&r.ctx)
        .requested
        .is_none_or(|d| d > Duration::from_secs(1))
}

#[test]
fn each_theme_s_picture_shows_past_the_song_and_nowhere_else() {
    let _one = theme_turn();
    let mut r = rig(song());
    assert_eq!(r.app.arrangement.light.worn(), None, "the default has none");
    let colours: Vec<Color> = r.app.project().tracks.iter().map(|t| t.color).collect();
    for id in FIVE {
        choose(&mut r, id);
        let (_, make) = PRESETS.iter().find(|(k, _)| *k == id).expect(id);
        assert_eq!(tokens::current().panel, make().kit_tokens().panel, "{id}");
        assert_eq!(r.app.arrangement.light.worn(), Some(id));
        let now = r.app.project().tracks.iter().map(|t| t.color);
        assert!(now.eq(colours.iter().copied()), "{id} recolours nothing");
        let shown = lit(&mut r);
        assert_eq!(shown.share, 1.0, "{id}: room enough: {shown:?}");
        assert!((begins(&r).expect("shown") - END as f32).abs() < 0.01);
        assert!(asks_for_nothing(&r), "{id}: {:?}", ticker::last(&r.ctx));
        r.shot(&format!("themes51-{id}"));
        let with = r.canvas();
        // Off, as the switch leaves it.
        r.app.appearance.quiet_light = false;
        r.app.apply_appearance();
        r.idle(3);
        assert!(!r.app.arrangement.light.has_picture(), "{id}: freed");
        let off = r.canvas();
        let (n, left) = differing(&with, &off, shown.lanes);
        assert!(n > 2_000, "{id}: {n} pixels lit");
        assert!(
            left as f32 + 1.0 >= shown.from,
            "{id}: the pixel at {left} changed; the song ends at {}",
            shown.from
        );
        r.app.appearance.quiet_light = true;
        r.app.apply_appearance();
    }
    // Back to a theme without one: gone, and the lanes are what they always were.
    choose(&mut r, "slate_night");
    assert_eq!(r.app.arrangement.light.worn(), None);
    assert!(!r.app.arrangement.light.has_picture());
    let plain = r.canvas();
    let lanes = r.app.arrangement.geometry().expect("drawn");
    r.app.appearance.quiet_light = false;
    r.app.apply_appearance();
    r.idle(3);
    let area = Rect::from_min_max(
        pos2(lanes.left, lanes.body_top),
        pos2(lanes.left + lanes.width, lanes.lanes_bottom),
    );
    assert_eq!(differing(&plain, &r.canvas(), area).0, 0);
}

/// The switch: only where the theme has a picture; off frees it and paints nothing; kept
/// across a restart; on brings it back.
#[test]
fn the_switch_turns_it_off_and_is_kept() {
    let _one = theme_turn();
    let dir = tempfile::tempdir().expect("a folder");
    let mut r = Rig::in_dir(dir.path(), Some(song()));
    roomy(&mut r);
    settings(&mut r);
    // Past the theme's rows to the next band: no switch in the default theme.
    scroll_to(&mut r, "the language", |r| r.text_starting("Language"));
    assert!(
        r.text("Quiet light").is_none() && r.text("Recolour the tracks with the theme").is_none()
    );
    leave_settings(&mut r);

    choose(&mut r, "aurora");
    let shown = lit(&mut r);
    let with = r.canvas();
    switch(&mut r, "Off");
    assert!(!r.app.appearance.quiet_light);
    assert_eq!(r.app.arrangement.light.worn(), None);
    assert!(!r.app.arrangement.light.has_picture());
    assert!(r.app.arrangement.light.painted().is_none());
    let off = r.canvas();
    assert!(differing(&with, &off, shown.lanes).0 > 2_000);
    drop(r);

    let mut r = Rig::in_dir(dir.path(), Some(song()));
    roomy(&mut r);
    assert_eq!(r.app.appearance.dark.base, "preset:aurora");
    assert!(!r.app.appearance.quiet_light, "kept across a restart");
    r.idle(30);
    assert_eq!(r.app.arrangement.light.worn(), None);
    assert_eq!(differing(&off, &r.canvas(), shown.lanes).0, 0);
    switch(&mut r, "On");
    assert!(r.app.appearance.quiet_light);
    let again = lit(&mut r);
    assert_eq!((again.lanes, again.from), (shown.lanes, shown.from));
    assert_eq!(differing(&with, &r.canvas(), shown.lanes).0, 0);
}

/// It keeps clear of a clip carried past the end while it is carried, and of the playhead
/// past the end; it comes back when they go, and then asks for nothing.
#[test]
fn it_keeps_clear_of_what_passes_the_end_and_comes_back() {
    let _one = theme_turn();
    let mut r = rig(song());
    choose(&mut r, "neon");
    let shown = lit(&mut r);
    let geo = r.app.arrangement.geometry().expect("drawn");
    let with = r.canvas();
    let past = END + 6;
    let off = {
        r.app.appearance.quiet_light = false;
        r.app.apply_appearance();
        // As it is with the playhead where it will stand past the end.
        r.app.engine.set_heard_for_tests(Ticks::beats(past), false);
        r.idle(3);
        r.canvas()
    };
    r.app.engine.set_heard_for_tests(Ticks::ZERO, false);
    r.app.appearance.quiet_light = true;
    r.app.apply_appearance();
    lit(&mut r);

    // The first clip carried two bars on.
    let row = geo.rows[0];
    let grab = pos2(geo.x(8.0) + 6.0, row.top + row.height * 0.62);
    let there = pos2(grab.x + 8.0 * geo.px_per_beat, grab.y);
    let press = |r: &mut Rig, down: bool| {
        let pos = r.pointer;
        r.frame(vec![Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed: down,
            modifiers: Modifiers::NONE,
        }]);
    };
    r.hover(grab);
    press(&mut r, true);
    r.hover(pos2(grab.x + 20.0, grab.y));
    r.hover(there);
    r.idle(2);
    assert!(r.app.arrangement.moving_clips(), "the clip is carried");
    let at = begins(&r).expect("still some room");
    assert!((at - (END + 8) as f32).abs() < 0.01, "from beat {at}");
    r.hover(grab);
    press(&mut r, false);
    r.pointer = pos2(20.0, 1290.0);
    r.idle(30);
    assert!((begins(&r).expect("back") - END as f32).abs() < 0.01);

    // The playhead past the end: on clean ground, to the pixel, and nothing left of it.
    r.app.engine.set_heard_for_tests(Ticks::beats(past), false);
    r.idle(2);
    assert!((begins(&r).expect("shown") - past as f32).abs() < 0.01);
    let x = geo.x(past as f32);
    let lit_part = Rect::from_min_max(shown.lanes.min, pos2(x - 2.0, shown.lanes.bottom()));
    assert_eq!(differing(&off, &r.canvas(), lit_part).0, 0);
    // It goes back: the light follows in a third of a second, then nothing moves.
    r.app.engine.set_heard_for_tests(Ticks::ZERO, false);
    r.idle(4);
    let going = begins(&r).expect("shown");
    assert!(
        going > END as f32 && going < past as f32,
        "on its way: {going}"
    );
    assert!(!asks_for_nothing(&r), "it moves");
    r.idle(25);
    assert!((begins(&r).expect("back") - END as f32).abs() < 0.01);
    assert!(asks_for_nothing(&r), "{:?}", ticker::last(&r.ctx));
    assert_eq!(differing(&with, &r.canvas(), shown.lanes).0, 0);
}

/// An empty song says how to begin on the plain ground; a song that fills the lanes leaves
/// no room for a picture, and none is even made.
#[test]
fn an_empty_song_and_a_small_room_show_none() {
    let _one = theme_turn();
    let mut empty = Project::new("");
    empty.tracks.clear();
    let mut r = rig(empty);
    choose(&mut r, "vitral");
    r.idle(30);
    assert_eq!(r.app.arrangement.light.worn(), Some("vitral"));
    assert!(r.app.arrangement.light.painted().is_none());
    assert!(!r.app.arrangement.light.has_picture());
    drop(r);

    let mut r = rig(song());
    r.app.arrangement.follow = false;
    let width = r.app.arrangement.geometry().expect("drawn").width;
    r.app.arrangement.px_per_beat = (width - 150.0) / END as f32;
    choose(&mut r, "vitral");
    r.idle(30);
    assert!(r.app.arrangement.light.painted().is_none());
    assert!(!r.app.arrangement.light.has_picture());
    // Half the room it needs: part of its strength.
    r.app.arrangement.px_per_beat = (width - 260.0) / END as f32;
    let shown = lit(&mut r);
    assert!((0.3..0.7).contains(&shown.share), "{shown:?}");
}

/// Where colour `c` is painted on screen: the bounds of every vertex exactly of it.
fn painted(r: &Rig, c: Color) -> Option<Rect> {
    let want = cantus_ui::theme::track_color(c);
    let mut at = Rect::NOTHING;
    for s in r.shapes() {
        if let egui::Shape::Mesh(m) = &s.shape {
            let of = m.vertices.iter().filter(|v| v.color == want);
            of.for_each(|v| at.extend_with(v.pos));
        }
    }
    at.is_positive().then_some(at)
}

/// Talavera's chosen strip is its yellow under every *Track colour*; the strips beside it
/// keep the user's setting, and so does every strip of a theme without the token.
#[test]
fn talavera_s_chosen_strip_is_yellow_whatever_the_track_colour() {
    use cantus_ui::kit::desk_tokens::{of, Touch, TrackColour};
    let _one = theme_turn();
    let mut r = rig(song());
    for (id, own) in [("talavera", true), ("slate_night", false)] {
        choose(&mut r, id);
        let strips: Vec<_> = r.app.project().tracks.iter().map(|t| t.strip).collect();
        for level in TrackColour::ALL {
            let mut look = r.app.settings.look.clone();
            look.desk.track_colour = level;
            cantus_ui::views::owner_look::set(&mut r.app, look);
            r.app.select_strip(strips[1].expect("a strip"));
            r.idle(3);
            let t = tokens::current();
            assert_eq!(t.strip_chosen.a() > 0, own, "{id}");
            let desk = of(&t);
            let hue = |i: usize| {
                let c = r.app.project().tracks[i].color;
                Some(desk.hue(cantus_ui::theme::track_color(c)))
            };
            let rest = desk.face(hue(0), level, Touch::Rest).fill;
            assert!(filled(&r, rest), "{id} {level:?}: a strip at rest");
            let chosen = if own {
                t.strip_chosen
            } else {
                desk.face(hue(1), level, Touch::Selected).fill
            };
            assert!(filled(&r, chosen), "{id} {level:?}: the chosen strip");
        }
    }
}

/// Whether a large area is painted exactly in `c`: a strip's body.
fn filled(r: &Rig, c: egui::Color32) -> bool {
    r.shapes().iter().any(|s| {
        let egui::Shape::Mesh(m) = &s.shape else {
            return false;
        };
        m.indices.chunks(3).any(|t| {
            let v = [t[0], t[1], t[2]].map(|i| m.vertices[i as usize]);
            let mut at = Rect::NOTHING;
            v.iter().for_each(|v| at.extend_with(v.pos));
            v.iter().all(|v| v.color == c) && at.width() > 30.0 && at.height() > 60.0
        })
    })
}

/// The Clip menu offers the theme's eight over the palette's; a click on one gives it to
/// the chosen clip. A theme without its own offers the palette alone.
#[test]
fn the_clip_menu_offers_the_theme_s_colours_first() {
    let _one = theme_turn();
    let mut r = rig(song());
    let clip = |r: &Rig| {
        let t = &r.app.project().tracks[1];
        (t.id, t.clips[0].id, t.clips[0].color)
    };
    let (track, id, _) = clip(&r);
    r.app.select_clip(track, id);
    let (_, make) = PRESETS.iter().find(|(k, _)| *k == "aurora").expect("it");
    let own = make().track_colours().expect("eight of its own");
    let menu = |r: &mut Rig| {
        // The menu bar's word: the inspector may say «Clip» too.
        let bar = Rect::from_min_max(pos2(0.0, 0.0), pos2(700.0, 60.0));
        let word = r.must_in("Clip", bar);
        r.click(word.center());
        r.idle(3);
        r.must("Make unique");
        r.shot("clip-menu");
    };
    menu(&mut r);
    assert!(painted(&r, own[4]).is_none());
    r.key(Key::Escape, Modifiers::NONE);

    choose(&mut r, "aurora");
    assert!(painted(&r, own[4]).is_none(), "nothing wears it yet");
    menu(&mut r);
    let ours = painted(&r, own[4]).expect("the theme's");
    let palette = painted(&r, Color::PALETTE[7]).expect("the palette's");
    assert!(ours.bottom() < palette.top(), "{ours:?} over {palette:?}");
    r.click(ours.center());
    assert_eq!(clip(&r).2, Some(own[4]));
}

/// A new track takes the theme's next colour; the command gives the others theirs, slot by
/// slot, from the View menu; Ctrl+Z takes it back whole.
#[test]
fn the_tracks_take_the_theme_s_colours_when_asked() {
    let _one = theme_turn();
    let mut r = rig(song());
    choose(&mut r, "talavera");
    let (_, make) = PRESETS.iter().find(|(k, _)| *k == "talavera").expect("it");
    let own = make().track_colours().expect("eight of its own");
    r.app.add_track();
    r.idle(2);
    let colours =
        |r: &Rig| -> Vec<Color> { r.app.project().tracks.iter().map(|t| t.color).collect() };
    let before = colours(&r);
    let p = Color::PALETTE;
    assert_eq!(before, [p[0], p[1], p[2], own[3]]);

    let view = r.must("View");
    r.click(view.center());
    r.idle(3);
    let row = r.must("Recolour the tracks with the theme");
    r.click(row.center());
    r.idle(3);
    assert_eq!(colours(&r), own[..4]);
    r.pointer = pos2(20.0, 1290.0);
    r.key(Key::Z, CTRL);
    r.idle(2);
    assert_eq!(colours(&r), before, "one step");
}
