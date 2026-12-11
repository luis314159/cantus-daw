//! Round 48, `arrange` (ADR 0186), through `CantusApp::assemble`: the arrangement's calm
//! dress reached as a user reaches it — *Track colour* on the headers, the four buttons
//! where they are, the row height, the linked copies, the comp's name and its menu, the
//! mark of a track that went over — and round 47's dress a setting away.

mod paths_rig;

#[path = "../examples/shots_common/board5.rs"]
mod board5;

use cantus_core::Color;
use cantus_ui::kit::desk_tokens::{self, Touch, TrackColour};
use cantus_ui::kit::Style;
use cantus_ui::views::arrangement::look::{self, ArrangeLook, Dress, HeadMeters, TrackButtons};
use cantus_ui::views::owner_look;
use cantus_ui::views::workspace::Pane;
use egui::{pos2, Color32, Rect};
use paths_rig::*;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// The looks are the process's: one test at a time.
fn serial() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    ONE.lock().unwrap_or_else(PoisonError::into_inner)
}

fn song() -> cantus_core::Project {
    let dir = data().join("board5");
    std::fs::create_dir_all(&dir).unwrap();
    board5::board(&dir)
}

/// The board's song, the arrangement with room for its ten rows.
fn rig(dir: &std::path::Path) -> Rig {
    let mut r = Rig::in_dir(dir, Some(song()));
    r.app.workspace.toggle_maximise(Pane::Arrangement);
    r.app.arrangement.px_per_beat = 18.5;
    r.idle(4);
    r
}

fn set(r: &mut Rig, change: impl FnOnce(&mut owner_look::LookSettings)) {
    let mut next = r.app.settings.look.clone();
    change(&mut next);
    owner_look::set(&mut r.app, next);
    r.idle(2);
}

fn header(r: &Rig, track: usize) -> cantus_ui::views::arrangement::HeaderHit {
    let id = r.app.project().tracks[track].id;
    *r.app
        .arrangement
        .header_hits()
        .iter()
        .find(|h| h.track == id)
        .expect("the header is on screen")
}

fn pixel(r: &Rig, p: egui::Pos2) -> Color32 {
    pixels(r)(p)
}

/// The window's pixels, drawn once.
fn pixels(r: &Rig) -> impl Fn(egui::Pos2) -> Color32 {
    let (k, canvas) = (r.ctx.pixels_per_point(), r.canvas());
    move |p| {
        let [x, y, z, _] = canvas.pixel((p.x * k).round() as usize, (p.y * k).round() as usize);
        Color32::from_rgb(x, y, z)
    }
}

fn near(a: Color32, b: Color32) -> bool {
    a.r().abs_diff(b.r()) <= 2 && a.g().abs_diff(b.g()) <= 2 && a.b().abs_diff(b.b()) <= 2
}

/// A place on a header where nothing but its ground is drawn.
fn bare(row: Rect) -> egui::Pos2 {
    pos2(row.left() + 14.0, row.bottom() - 4.0)
}

fn mark(c: Color) -> Color32 {
    desk_tokens::of(&Style::current().t).hue(cantus_ui::theme::track_color(c))
}

/// The mixer's *Track colour* is the headers': none, 10 % and 18 % of it, at rest, under the
/// pointer and chosen, as `kit::desk_tokens` says — and round 47's headers never ask.
#[test]
fn track_colour_reaches_the_headers() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    let t = 3; // the bass
    let hue = mark(r.app.project().tracks[t].color);
    for level in TrackColour::ALL {
        set(&mut r, |l| l.desk.track_colour = level);
        let row = header(&r, t).row;
        let want = |touch| {
            desk_tokens::of(&Style::current().t)
                .face(Some(hue), level, touch)
                .fill
        };
        r.hover(pos2(row.right() + 300.0, row.top() - 60.0));
        let rest = pixel(&r, bare(row));
        assert!(near(rest, want(Touch::Rest)), "{level:?}: {rest:?}");
        r.hover(row.center());
        let over = pixel(&r, bare(row));
        assert!(near(over, want(Touch::Hover)), "{level:?}: {over:?}");
        let id = r.app.project().tracks[t].id;
        r.app.select_track(id);
        r.idle(2);
        let sel = pixel(&r, bare(row));
        assert!(near(sel, want(Touch::Selected)), "{level:?}: {sel:?}");
        let other = r.app.project().tracks[0].id;
        r.app.select_track(other);
    }
    set(&mut r, |l| l.arrange.dress = Dress::Classic);
    let row = header(&r, t).row;
    r.hover(pos2(row.right() + 300.0, row.top() - 60.0));
    let classic = pixel(&r, bare(row));
    set(&mut r, |l| l.desk.track_colour = TrackColour::Band);
    assert_eq!(
        classic,
        pixel(&r, bare(row)),
        "round 47's headers do not move"
    );
    set(&mut r, |l| {
        l.arrange = ArrangeLook::default();
        l.desk.track_colour = TrackColour::Soft;
    });
}

/// A button lights where it was clicked: each of the four toggles its own, in a place no
/// smaller than it was, and the badge is drawn there.
#[test]
fn the_four_buttons_light_where_they_are_clicked() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    let t = 1; // the snare: nothing lit
    let h = header(&r, t);
    for (i, k) in h.keys.iter().enumerate() {
        assert!(k.width() >= 18.0 && k.height() >= 16.0, "key {i}: {k:?}");
        for other in &h.keys[i + 1..] {
            assert!(!k.shrink(0.1).intersects(*other), "{k:?} over {other:?}");
        }
    }
    let away = pos2(h.row.right() + 300.0, h.row.top() - 60.0);
    // Where a badge's corner is, beside its letter.
    let spot = |k: Rect| k.center() + egui::vec2(-6.5, 4.0);
    r.hover(away);
    let ground = pixel(&r, spot(h.keys[0]));
    let state = |r: &Rig| {
        let x = &r.app.project().tracks[t];
        [x.muted, x.soloed, x.armed]
    };
    for i in 0..3 {
        r.click(h.keys[i].center());
        let mut want = [false; 3];
        want[i] = true;
        assert_eq!(state(&r), want, "key {i}");
        r.hover(away);
        for (j, k) in h.keys.iter().enumerate() {
            let lit = !near(pixel(&r, k.center() + egui::vec2(-4.0, 3.0)), ground)
                || !near(pixel(&r, spot(*k)), ground);
            assert_eq!(lit, i == j, "key {j} while {i} is on");
        }
        r.click(h.keys[i].center());
        assert_eq!(state(&r), [false; 3], "key {i} off again");
    }
    // The automation's, on a track that has some: its lanes open and close.
    let pad = 6;
    let h = header(&r, pad);
    let open = r.app.project().tracks[pad].automation_open;
    r.click(h.keys[3].center());
    assert_eq!(r.app.project().tracks[pad].automation_open, !open);
}

/// *Track buttons*: at rest nothing, or all four.
#[test]
fn the_buttons_show_when_the_setting_says() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    let letters = |r: &Rig, row: Rect| {
        r.texts
            .iter()
            .filter(|t| row.contains(t.rect.center()) && ["M", "S"].contains(&t.text.trim()))
            .count()
    };
    let row = header(&r, 1).row;
    r.hover(pos2(row.right() + 300.0, row.top() - 60.0));
    assert_eq!(letters(&r, row), 0, "nothing lit, nothing drawn");
    r.hover(row.center());
    assert_eq!(letters(&r, row), 2, "under the pointer");
    set(&mut r, |l| l.arrange.buttons = TrackButtons::Always);
    r.hover(pos2(row.right() + 300.0, row.top() - 60.0));
    assert_eq!(letters(&r, row), 2, "always");
    // The hi-hat is muted: its M is said at rest whatever the choice.
    for b in TrackButtons::ALL {
        set(&mut r, |l| l.arrange.buttons = b);
        assert!(
            letters(&r, header(&r, 2).row) >= 1,
            "{b:?}: the muted one's"
        );
    }
    set(&mut r, |l| l.arrange = ArrangeLook::default());
}

/// *Row height*: the rows take it at once, and at the next start; the project is untouched.
#[test]
fn the_row_height_is_taken_at_once_and_at_the_next_start() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    let tall = |r: &Rig| r.app.arrangement.geometry().expect("drawn").rows[0].height;
    assert_eq!(tall(&r), 44.0);
    set(&mut r, |l| l.arrange.row = 56);
    assert_eq!(tall(&r), 56.0);
    assert_eq!(r.app.project().tracks[0].height(), 1.0);
    r.close_window();
    drop(r);
    let r = rig(tmp.path());
    assert_eq!(tall(&r), 56.0);
    assert_eq!(look::now().row, 56);
    look::publish(ArrangeLook::default());
}

/// A track past full scale while the song plays wears a mark until it is clicked; with the
/// meters off there is none.
#[test]
fn a_track_that_went_over_says_so_until_it_is_clicked() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    let loud = |r: &mut Rig, level: f32| {
        let mut m = cantus_engine::Meters {
            track_count: 10,
            ..Default::default()
        };
        m.tracks[7] = level;
        r.app.engine.set_meters(m);
    };
    r.app
        .engine
        .set_heard_for_tests(cantus_core::Ticks::beats(8), true);
    loud(&mut r, 0.9);
    r.idle(2);
    assert!(r.app.arrangement.over.is_empty());
    loud(&mut r, 1.2);
    r.idle(1);
    loud(&mut r, 0.2);
    r.idle(1);
    let id = r.app.project().tracks[7].id;
    assert_eq!(r.app.arrangement.over, vec![id], "it stays");
    let row = header(&r, 7).row;
    r.click(pos2(row.right() - 3.5, row.top() + 7.0));
    assert!(r.app.arrangement.over.is_empty(), "clicked away");
    set(&mut r, |l| l.arrange.meters = HeadMeters::Off);
    loud(&mut r, 1.2);
    r.idle(2);
    assert!(r.app.arrangement.over.is_empty(), "no meters, no mark");
    set(&mut r, |l| l.arrange = ArrangeLook::default());
    r.app
        .engine
        .set_heard_for_tests(cantus_core::Ticks::ZERO, false);
}

/// Where clip `n` of track `t` starts on screen, at the middle of its strip.
fn strip_of(r: &Rig, t: usize, n: usize) -> egui::Pos2 {
    let geo = r.app.arrangement.geometry().expect("drawn");
    let c = &r.app.project().tracks[t].clips[n];
    let x = geo.x(c.start.as_beats_f64() as f32);
    pos2(x, geo.rows[t].top + 8.0)
}

/// Ctrl+click on a linked clip's chain chooses every copy; with the pointer on its strip
/// the clip says how many there are.
#[test]
fn a_linked_clip_s_chain_chooses_its_copies() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    let harp = 8;
    let at = strip_of(&r, harp, 0);
    r.hover(at + egui::vec2(40.0, 0.0));
    r.idle(2);
    let words = cantus_ui::i18n::tf("arrange_look.copies", &[("n", &3)]);
    assert!(r.text(&words).is_some(), "“{words}” under the strip");
    // The chain is drawn after the name.
    let name = r
        .texts
        .iter()
        .find(|t| {
            t.text.trim() == "Arpa"
                && (t.rect.center().y - at.y).abs() < 8.0
                && t.rect.left() > at.x
        })
        .expect("the clip's name")
        .rect;
    r.mods = egui::Modifiers::CTRL | egui::Modifiers::COMMAND;
    r.click(pos2(name.right() + 13.0, at.y));
    r.mods = NONE;
    assert_eq!(r.app.clip_selection().len(), 3, "every copy");
}

/// A muted clip keeps its place, its name and a little of its colour, and carries the
/// speaker; a muted track's clips lose theirs the same way and leave the speaker to its
/// header's M. Round 47's dress says it with a hatch (`el_views_e2e`).
#[test]
fn a_muted_clip_steps_back_and_says_whose_mute_it_is() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    let lead = 5;
    let (t, c) = {
        let t = &r.app.project().tracks[lead];
        (t.id, t.clips[0].id)
    };
    let inks = {
        let d = desk_tokens::of(&Style::current().t);
        d.clip(mark(r.app.project().tracks[lead].color), 0, None)
    };
    // The strip's ground after the name, and the pixels of a speaker at its end.
    let strip = |r: &Rig| {
        let geo = r.app.arrangement.geometry().expect("drawn");
        let clip = r.app.project().track(t).unwrap().clip(c).unwrap();
        let right = geo.x(clip.end().as_beats_f64() as f32);
        let y = geo.rows[lead].top + 8.0;
        let shot = pixels(r);
        let ground = shot(pos2(right - 40.0, y));
        let drawn = (0..14)
            .flat_map(|x| (-4..=4).map(move |dy| (x as f32, dy as f32)))
            .filter(|(x, dy)| !near(shot(pos2(right - 4.0 - x, y + dy)), ground))
            .count();
        (ground, drawn)
    };
    r.hover(pos2(2.0, 2.0));
    let (ground, drawn) = strip(&r);
    assert!(near(ground, inks.muted_name), "muted: {ground:?}");
    assert!(drawn > 10, "the speaker: {drawn}");
    assert!(r.app.exec(cantus_core::Command::SetClipMute {
        track: t,
        clip: c,
        muted: false,
    }));
    r.idle(2);
    let (ground, drawn) = strip(&r);
    assert!(near(ground, inks.name), "sounding: {ground:?}");
    assert_eq!(drawn, 0, "no speaker");
    assert!(r
        .app
        .exec(cantus_core::Command::SetTrackMute { id: t, muted: true }));
    r.idle(2);
    let (ground, drawn) = strip(&r);
    assert!(near(ground, inks.muted_name), "its track muted: {ground:?}");
    assert_eq!(drawn, 0, "the header says it");
    let at = strip_of(&r, lead, 0);
    assert!(
        r.texts.iter().any(|t| t.text.trim() == "Lead"
            && t.rect.left() >= at.x
            && (t.rect.center().y - at.y).abs() < 8.0),
        "its name stays"
    );
}

/// A comped vocal says which comp plays and of how many takes it is made; a click there
/// opens the comps' menu, and *New comp* makes one.
#[test]
fn a_comp_says_its_name_and_opens_its_menu() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    let name = cantus_ui::i18n::tf("arrange_look.comp", &[("name", &"Voz"), ("comp", &"A")]);
    let takes = cantus_ui::i18n::tf("arrange_look.comp.takes", &[("used", &3), ("all", &5)]);
    let at = r.must(&name);
    assert!(r.text(&takes).is_some(), "“{takes}”");
    r.click(at.center());
    r.idle(2);
    let new = cantus_ui::i18n::t("comping.new");
    let row = r.must(&new);
    r.click(row.center());
    r.idle(2);
    assert_eq!(r.app.project().tracks[7].comps.len(), 2, "a second comp");
    assert!(r
        .text(&cantus_ui::i18n::tf(
            "arrange_look.comp",
            &[("name", &"Voz"), ("comp", &"B")]
        ))
        .is_some());
}
