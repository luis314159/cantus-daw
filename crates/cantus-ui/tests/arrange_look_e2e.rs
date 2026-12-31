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
use cantus_ui::views::arrangement::look::{
    self, ArrangeLook, Dress, HeadMeters, TrackButtons, TypeIcons,
};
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

/// *Instrument icons*: at rest a header wears its instrument's icon under its number; *On
/// hover* shows it only under the pointer.
#[test]
fn the_instrument_icon_stays_on_the_header() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    let row = header(&r, 1).row;
    let away = pos2(row.right() + 300.0, row.top() - 60.0);
    // Ink under the number: anything but the header's ground there.
    let drawn = |r: &Rig| {
        let px = pixels(r);
        let ground = px(bare(row));
        (6..=16)
            .any(|x| (20..=36).any(|y| !near(px(row.min + egui::vec2(x as f32, y as f32)), ground)))
    };
    r.hover(away);
    assert!(drawn(&r), "at rest by default");
    set(&mut r, |l| l.arrange.icons = TypeIcons::OnHover);
    r.hover(away);
    assert!(!drawn(&r), "hidden at rest");
    set(&mut r, |l| l.arrange.icons = TypeIcons::Always);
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

// ---- r48:kits — the round's review of the arrangement ------------------------------------

/// A name long enough to reach «…» leaves «…» its click: it opens the track's menu and
/// renames nothing; the letters that show rename still.
#[test]
fn a_long_name_leaves_more_its_click() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    let t = 1;
    let id = r.app.project().tracks[t].id;
    assert!(r.app.exec(cantus_core::Command::SetTrackName {
        id,
        name: "Wurlitzer Electric 200A of the bridge".into(),
    }));
    r.idle(2);
    let h = header(&r, t);
    // «…» stands left of the first key.
    let more = pos2(h.keys[0].left() - 7.0, h.row.center().y);
    for level in [
        TrackButtons::OnHover,
        TrackButtons::WhenOn,
        TrackButtons::Always,
    ] {
        set(&mut r, |l| l.arrange.buttons = level);
        // Arriving along the name, as a hand does.
        r.hover(pos2(h.row.left() + 60.0, h.row.top() + 14.0));
        r.hover(more);
        r.idle(2);
        let letters = header(&r, t).letters.expect("a name");
        assert!(
            letters.right() <= more.x - 5.0,
            "{level:?}: the letters run to {} under «…» at {}",
            letters.right(),
            more.x
        );
        r.click(pos2(more.x, letters.center().y));
        r.idle(2);
        assert_eq!(r.app.arrangement.renaming_track(), None, "{level:?}");
        r.key(egui::Key::Escape, NONE);
        r.idle(2);
    }
    let at = header(&r, t).letters.expect("a name").center();
    r.click(at);
    r.idle(2);
    assert_eq!(r.app.arrangement.renaming_track(), Some(id));
    r.key(egui::Key::Escape, NONE);
    set(&mut r, |l| l.arrange = ArrangeLook::default());
}

/// Two comped passages of one track, apart: each one's name opens the comps' menu — in
/// rows too short for a strip too.
#[test]
fn every_comped_passage_has_its_menu() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    let vocal = 7;
    let (track, first) = {
        let t = &r.app.project().tracks[vocal];
        let c = t
            .clips
            .iter()
            .filter(|c| c.comp)
            .min_by_key(|c| c.start)
            .unwrap();
        (t.id, c.clone())
    };
    // A second passage, two bars after the last window.
    let end = r.app.project().tracks[vocal]
        .clips
        .iter()
        .filter(|c| c.comp)
        .map(|c| c.end())
        .max()
        .unwrap();
    let mut again = first.clone();
    again.id = r.app.bus.new_clip("", first.start, first.length).id;
    again.start = end + cantus_core::Ticks::beats(4);
    again.length = cantus_core::Ticks::beats(8);
    again.name = first.name.clone();
    again.link = None;
    let at = again.start;
    assert!(r.app.exec(cantus_core::Command::InsertClip {
        track,
        clip: Box::new(again),
    }));
    r.app.arrangement.px_per_beat = 12.0;
    r.idle(3);
    let new = cantus_ui::i18n::t("comping.new");
    let name = cantus_ui::i18n::tf("arrange_look.comp", &[("name", &"Voz"), ("comp", &"A")]);
    let names: Vec<Rect> = r
        .texts
        .iter()
        .filter(|t| t.text.trim() == name)
        .map(|t| t.rect)
        .collect();
    assert_eq!(names.len(), 2, "one name a passage");
    for n in &names {
        r.click(n.center());
        r.idle(3);
        assert!(r.text(&new).is_some(), "the passage at {n:?}");
        r.key(egui::Key::Escape, NONE);
        r.idle(3);
        assert!(r.text(&new).is_none());
    }
    for row in [24, 32] {
        set(&mut r, |l| l.arrange.row = row);
        r.idle(2);
        let geo = r.app.arrangement.geometry().expect("drawn");
        let left = [first.start, at].map(|t| geo.x(t.as_beats_f64() as f32));
        for x in left {
            let on = |t: &&Painted| {
                t.text.trim() == name
                    && (t.rect.left() - x).abs() < 12.0
                    && (t.rect.center().y - geo.rows[vocal].top) < geo.rows[vocal].height
            };
            let n = r.texts.iter().find(on);
            let n = n.unwrap_or_else(|| panic!("rows of {row}: no name at {x}"));
            let n = n.rect.center();
            r.click(n);
            r.idle(3);
            assert!(r.text(&new).is_some(), "rows of {row}: no menu at {n:?}");
            r.key(egui::Key::Escape, NONE);
            r.idle(3);
        }
    }
    set(&mut r, |l| l.arrange = ArrangeLook::default());
}

/// Another project opened is another project: nothing the last one's tracks wore — the
/// rack's lanes and folds, its channels shown as steps, the marks of the tracks that went
/// over, the grid's chosen row — is on the new one's, whose ids start again from 1.
#[test]
fn another_project_starts_with_nothing_of_the_last_one_s() {
    use cantus_ui::views::channel_rack::lane;
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    let id = r.app.project().tracks[0].id;
    let a = &mut r.app;
    a.arrangement.over.push(id);
    a.rack.lanes.push(((id, None), lane::Kind::Velocity));
    a.rack.as_steps.insert(id);
    a.rack.folded.insert(id);
    a.piano_roll.drum_row = Some((id, 36));
    a.piano_roll.extra_rows.push((id, 36));
    a.new_project();
    r.idle(2);
    let a = &r.app;
    assert!(a.arrangement.over.is_empty(), "over");
    assert!(a.rack.lanes.is_empty(), "lanes");
    assert!(a.rack.as_steps.is_empty(), "as steps");
    assert!(a.rack.folded.is_empty(), "folded");
    assert_eq!(a.piano_roll.drum_row, None, "the drum row");
    assert!(a.piano_roll.extra_rows.is_empty(), "the rows shown by hand");
}

/// In round 47's dress, where no mark is drawn, a click where it would be is the header's.
#[test]
fn the_over_mark_s_place_is_the_calm_dress_s_alone() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    set(&mut r, |l| l.arrange.dress = Dress::Classic);
    let id = r.app.project().tracks[7].id;
    r.app.arrangement.over.push(id);
    let first = r.app.project().tracks[0].id;
    r.app.select_track(first);
    r.idle(2);
    let row = header(&r, 7).row;
    // Along the header's right end, where the calm dress draws it.
    for x in [3.5, 5.5] {
        r.click(pos2(row.right() - x, row.top() + 7.0));
        r.idle(1);
    }
    assert_eq!(r.app.arrangement.over, vec![id]);
    set(&mut r, |l| l.arrange = ArrangeLook::default());
}

/// A muted clip is told from a sounding one where its strip and its name do not fit: in
/// rows of 24 and 32, and where it is under 30 points wide. Its track muted, its clips wear
/// the same quiet colours and its header says it: what is left between the two is the mark.
#[test]
fn a_muted_clip_s_mark_fits_where_its_strip_does_not() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    let lead = 5;
    let (t, c) = {
        let t = &r.app.project().tracks[lead];
        (t.id, t.clips[0].id)
    };
    let mute = |r: &mut Rig, clip: bool, track: bool| {
        assert!(r.app.exec(cantus_core::Command::Batch {
            label_key: "cmd.mute".into(),
            commands: vec![
                cantus_core::Command::SetClipMute {
                    track: t,
                    clip: c,
                    muted: clip,
                },
                cantus_core::Command::SetTrackMute {
                    id: t,
                    muted: track,
                },
            ],
        }));
        r.hover(pos2(2.0, 2.0));
        r.idle(2);
    };
    for (row, px) in [
        (24u16, 18.5f32),
        (32, 18.5),
        (44, 3.0),
        (24, 3.0),
        (44, 1.2),
    ] {
        set(&mut r, |l| l.arrange.row = row as _);
        r.app.arrangement.px_per_beat = px;
        r.idle(3);
        let geo = r.app.arrangement.geometry().expect("drawn");
        let clip = r.app.project().track(t).unwrap().clip(c).unwrap();
        let (x0, x1) = (
            geo.x(clip.start.as_beats_f64() as f32) + 2.0,
            geo.x(clip.end().as_beats_f64() as f32) - 2.0,
        );
        let (top, tall) = (geo.rows[lead].top + 2.0, geo.rows[lead].height - 4.0);
        mute(&mut r, true, false);
        let a = pixels(&r);
        mute(&mut r, false, true);
        let b = pixels(&r);
        let mut marked = 0;
        let mut y = top;
        while y < top + tall {
            let mut x = x0;
            while x < x1 {
                if !near(a(pos2(x, y)), b(pos2(x, y))) {
                    marked += 1;
                }
                x += 1.0;
            }
            y += 1.0;
        }
        assert!(marked >= 6, "rows of {row} at {px}: {marked} pixels");
    }
    mute(&mut r, true, false);
    set(&mut r, |l| l.arrange = ArrangeLook::default());
}

/// In Spanish a curve's value follows its parameter's name as it is written, both with their
/// points ("Frec. 1.0 kHz").
#[test]
fn a_curve_s_value_keeps_its_parameter_s_name() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::Es);
    let harp = 8;
    let (track, strip) = {
        let t = &r.app.project().tracks[harp];
        (t.id, t.strip.expect("a mixer track"))
    };
    let slot = r.app.bus.new_effect(cantus_core::EffectKind::Eq);
    let effect = slot.id;
    assert!(r.app.exec(cantus_core::Command::InsertEffect {
        strip,
        index: 0,
        slot: Box::new(slot),
    }));
    let target = cantus_core::AutoTarget::Effect {
        effect,
        key: "b0.freq".into(),
    };
    let (_, what) = cantus_ui::automation::target_parts(r.app.project(), &target);
    assert!(what.contains('.'), "a name with a point in it: {what}");
    let old = r.app.project().tracks[harp]
        .clips
        .iter()
        .find(|c| c.automation.is_some())
        .unwrap()
        .clone();
    let mut new = old.clone();
    new.id = r.app.bus.new_clip("", old.start, old.length).id;
    new.automation.as_mut().unwrap().target = target;
    assert!(r.app.exec(cantus_core::Command::Batch {
        label_key: "cmd.automation".into(),
        commands: vec![
            cantus_core::Command::RemoveClip {
                track,
                clip: old.id
            },
            cantus_core::Command::InsertClip {
                track,
                clip: Box::new(new.clone()),
            },
        ],
    }));
    r.idle(3);
    let body = r
        .app
        .arrangement
        .auto
        .drawn
        .iter()
        .find(|d| d.clip == new.id)
        .expect("the curve is on screen")
        .body;
    r.hover(body.left_center() + egui::vec2(60.0, 0.0));
    r.idle(2);
    let said: Vec<String> = r
        .texts
        .iter()
        .map(|t| t.text.trim().to_string())
        .filter(|t| t.contains("Hz") && t.starts_with(what.split('.').next().unwrap()))
        .collect();
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    assert!(!said.is_empty(), "no pill");
    assert!(said.iter().all(|t| t.starts_with(&what)), "{said:?}");
}

// ---- r48:kits — chord names on clips (ADR 0189) -------------------------------------------

/// The words painted inside `band`, left to right.
fn words_in(r: &Rig, band: Rect) -> Vec<String> {
    let mut v: Vec<_> = r
        .texts
        .iter()
        .filter(|t| band.contains(t.rect.center()))
        .map(|t| (t.rect.left(), t.text.trim().to_string()))
        .collect();
    v.sort_by(|a, b| a.0.total_cmp(&b.0));
    v.into_iter().map(|x| x.1).collect()
}

/// A clip's chords are written on it from rows of 56 points, as the user names notes; the
/// song's key where they stand too close; in a lower row's strip when asked; and never on a
/// kit's clip — the whole way from the settings, as a user takes it.
#[test]
fn a_clip_says_its_chords() {
    use cantus_ui::note_names::NoteNames;
    use cantus_ui::views::arrangement::look::ChordNames;
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    let (pad, kick) = (6, 0);
    // A minor, F, C and G: two beats each, twice round the clip's two bars.
    let (t, c) = {
        let t = &r.app.project().tracks[pad];
        (t.id, t.clips[0].id)
    };
    let mut commands = vec![cantus_core::Command::SetProjectKey {
        key: Some(cantus_core::scale::Key::new(
            9,
            cantus_core::scale::ScaleKind::Minor,
        )),
    }];
    let chord = |r: &mut Rig, i: i64, pitches: [u8; 3]| -> Vec<cantus_core::Note> {
        let beat = cantus_core::Ticks::beats(1);
        pitches
            .map(|p| r.app.bus.new_note(beat * (2 * i), beat * 2, p, 90))
            .to_vec()
    };
    for (track, clip) in [
        (pad, (t, c)),
        (kick, {
            let k = &r.app.project().tracks[kick];
            (k.id, k.clips[0].id)
        }),
    ] {
        let mut notes = Vec::new();
        for (i, p) in [[57, 60, 64], [53, 57, 60], [48, 52, 55], [55, 59, 62]]
            .into_iter()
            .enumerate()
        {
            notes.extend(chord(&mut r, i as i64, p));
        }
        let old = r.app.project().tracks[track].clips[0]
            .notes
            .iter()
            .map(|n| n.id)
            .collect();
        commands.push(cantus_core::Command::RemoveNotes {
            track: clip.0,
            clip: clip.1,
            ids: old,
        });
        commands.push(cantus_core::Command::InsertNotes {
            track: clip.0,
            clip: clip.1,
            notes,
        });
    }
    assert!(r.app.exec(cantus_core::Command::Batch {
        label_key: "cmd.step_on".into(),
        commands,
    }));
    r.idle(2);
    // The clip's strip, and what is under it, in the first time round.
    let parts = |r: &Rig, track: usize| {
        let geo = r.app.arrangement.geometry().expect("drawn");
        let x = geo.x(0.0);
        let z = geo.x(8.0);
        let row = geo.rows[track];
        let cut = row.top + 15.0;
        let at = |a: f32, b: f32| Rect::from_min_max(pos2(x, a), pos2(z, b));
        (at(row.top, cut), at(cut, row.top + row.height))
    };
    let body = |r: &Rig| words_in(r, parts(r, pad).1);
    let strip = |r: &Rig| words_in(r, parts(r, pad).0);
    r.hover(pos2(2.0, 2.0));
    assert!(body(&r).is_empty(), "rows of 44: {:?}", body(&r));
    set(&mut r, |l| l.arrange.row = 56);
    assert_eq!(body(&r), ["Am", "F", "C", "G"]);
    assert!(
        words_in(&r, parts(&r, kick).1).is_empty(),
        "a kit's hits are no chords"
    );
    // As the user names notes.
    set(&mut r, |l| l.more.note_names = NoteNames::Solfege);
    assert_eq!(body(&r), ["Lam", "Fa", "Do", "Sol"]);
    set(&mut r, |l| l.more.note_names = NoteNames::Letters);
    // Too close: the key, once.
    r.app.arrangement.px_per_beat = 12.0;
    r.idle(2);
    let far = body(&r);
    assert_eq!(far.iter().filter(|w| *w == "Am").count(), 1, "{far:?}");
    assert!(!far.contains(&"F".to_string()), "{far:?}");
    r.app.arrangement.px_per_beat = 18.5;
    set(&mut r, |l| l.arrange.chords = ChordNames::Off);
    assert!(body(&r).is_empty(), "{:?}", body(&r));
    set(&mut r, |l| {
        l.arrange.chords = ChordNames::Always;
        l.arrange.row = 44;
    });
    assert!(body(&r).is_empty());
    let said = strip(&r);
    assert_eq!(said[0], "Pad", "{said:?}");
    assert!(
        said.ends_with(&["F".into(), "C".into(), "G".into()]),
        "{said:?}"
    );
    // Round 47's dress never asks.
    set(&mut r, |l| {
        l.arrange.dress = Dress::Classic;
        l.arrange.row = 56;
    });
    assert!(!body(&r).iter().any(|w| w == "F"));
    // And the choice is kept.
    set(&mut r, |l| l.arrange.dress = Dress::Calm);
    r.close_window();
    drop(r);
    let r = rig(tmp.path());
    assert_eq!(look::now().chords, ChordNames::Always);
    drop(r);
    look::publish(ArrangeLook::default());
}

/// r51:desk — board «Regla que guía», through the window as a user meets it: the sections
/// on top of the ruler, the bars' row under them with the loop lane at its top (a drag there
/// makes the loop; a drag lower selects time), the playhead's tab saying where it is, and
/// the song's end marked «End».
#[test]
fn the_ruler_guides_sections_on_top_the_loop_in_the_bars_row_the_playhead_s_place() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    let geo = r.app.arrangement.geometry().expect("drawn");
    let (st, sb) = geo.markers.expect("the sections' lane");
    assert!((st - geo.ruler_top).abs() < 0.5, "the sections on top");
    assert!(
        geo.loop_lane_bottom > sb && geo.loop_lane_bottom <= sb + 8.5,
        "the loop lane at the top of the bars' row"
    );
    assert!(geo.body_top - sb >= 28.0 - 0.5, "a bars' row of 28");
    // The sections' names on their chips, in the top lane.
    let intro = r.must("Intro");
    assert!(intro.center().y > st && intro.center().y < sb, "{intro:?}");
    // The playhead's tab: its place, bar.beat.sixteenth.
    // (Its figures are glyphs set one by one: the ruler says what it drew.)
    let (tab, words) = r.app.arrangement.ruler.tab().expect("the tab drawn");
    assert_eq!(words, "1.1.1");
    assert!(
        tab.center().y > sb && tab.center().y < geo.body_top,
        "{tab:?}"
    );
    // The song's end.
    let end = r.must("End");
    assert!(end.center().y < sb, "«End» in the sections' lane: {end:?}");
    // A drag along the top of the bars: the loop, bars 2 to 4.
    let bar = r.app.project().time_signature.numerator as f32 * 4.0
        / r.app.project().time_signature.denominator as f32;
    let y = sb + 4.0;
    r.drag(pos2(geo.x(bar), y), pos2(geo.x(3.0 * bar), y));
    r.idle(2);
    let l = r.app.project().loop_region.clone().expect("a loop");
    let beats = |t: cantus_core::Ticks| t.0 as f32 / cantus_core::PPQ as f32;
    assert!(
        (beats(l.start) - bar).abs() < 0.6 && (beats(l.end) - 3.0 * bar).abs() < 0.6,
        "{l:?}"
    );
    // Lower in the row, a stretch of time, and the loop stays.
    let y = geo.body_top - 6.0;
    r.drag(pos2(geo.x(4.0 * bar), y), pos2(geo.x(5.0 * bar), y));
    r.idle(2);
    assert!(r.app.time_selection.is_some(), "a stretch of time");
    assert_eq!(r.app.project().loop_region, Some(l), "the loop kept");
}

/// r51:desk — board W15 («Menú que enseña»): a clip's menu says whose it is at its top,
/// «Clip · name (N bars)», and its destructive entry comes last, under everything else.
#[test]
fn a_clip_s_menu_says_whose_it_is_and_ends_with_its_delete() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig(tmp.path());
    let at = strip_of(&r, 0, 0) + egui::vec2(30.0, 14.0);
    r.right_click(at);
    r.idle(3);
    let c = &r.app.project().tracks[0].clips[0];
    let name = if c.name.is_empty() {
        r.app.project().tracks[0].name.clone()
    } else {
        c.name.clone()
    };
    let title = r
        .texts
        .iter()
        .find(|t| t.text.starts_with(&format!("Clip · {name} (")))
        .unwrap_or_else(|| panic!("the title «Clip · {name} (…)»"))
        .rect;
    let word = cantus_ui::i18n::t("clip.delete");
    let del = r
        .texts
        .iter()
        .find(|t| t.text.trim() == word)
        .expect("the delete entry")
        .clone();
    let delete = del.rect;
    let split = r.must(&cantus_ui::i18n::t("clip.split"));
    assert!(title.top() < split.top(), "the title first");
    // In the menu (its texts share its clip), nothing under the delete but its key.
    let below: Vec<String> = r
        .texts
        .iter()
        .filter(|t| t.clip == del.clip && t.rect.top() > delete.center().y)
        .map(|t| t.text.clone())
        .collect();
    assert!(delete.top() > split.top(), "after the actions");
    assert!(below.is_empty(), "«{word}» is the last entry: {below:?}");
}
