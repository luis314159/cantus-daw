//! r51:auto (ADR 0199), through `CantusApp::assemble`: docked under the arrangement, the
//! mixer's strips are as wide as the song leaves them room for — six fixed widths, counted
//! with the rule of `docs/round51/window/mezclador-espacio.md` — until the user chooses one.
//! Nothing changes under his hand; an undo puts every strip back where it was; and every
//! control is hit where it is drawn, at each width, down to about 300 pt of height.

mod paths_rig;

#[path = "../examples/shots_common/desk51.rs"]
mod desk51;

use cantus_core::{Command, StripId};
use cantus_ui::i18n::t;
use cantus_ui::views::mixer::width::Step;
use cantus_ui::views::mixer::{self, control_rect, title_rect, Control};
use cantus_ui::views::workspace::Pane;
use egui::{pos2, vec2, Event, PointerButton, Pos2, Rect};
use paths_rig::*;
use std::sync::{Mutex, MutexGuard, PoisonError};

/// One at a time: a whole window each, and a timing among them.
fn serial() -> MutexGuard<'static, ()> {
    static ONE: Mutex<()> = Mutex::new(());
    ONE.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Somewhere quiet: over the arrangement's lanes, off the mixer.
const AWAY: Pos2 = pos2(900.0, 300.0);

/// The window of the document's table: 1920 × 1080, the inspector open, the mixer docked.
fn rig_in(dir: &std::path::Path, n: usize) -> Rig {
    let mut r = Rig::in_dir(dir, Some(desk51::song(n)));
    r.size = vec2(1920.0, 1080.0);
    r.pointer = AWAY;
    r.app.workspace.reveal(Pane::Mixer);
    still(&mut r);
    assert!(mixer::docked(&r.app), "docked under the arrangement");
    r
}

fn rig(n: usize) -> (Rig, tempfile::TempDir) {
    let tmp = tempfile::tempdir().unwrap();
    let r = rig_in(tmp.path(), n);
    (r, tmp)
}

/// Until the desk has settled: the edge's quiet, the move, and a little more.
fn still(r: &mut Rig) {
    r.idle(30);
    assert!(!r.app.mixer.strip_step().1, "the strips came to rest");
}

fn step(r: &Rig) -> Step {
    r.app.mixer.strip_step().0
}

/// Every strip's head on screen: the strip and where it is.
fn heads(r: &Rig) -> Vec<(StripId, Rect)> {
    let mut out: Vec<_> = r
        .app
        .project()
        .strips
        .iter()
        .filter_map(|s| Some((s.id, control_rect(&r.ctx, Some(s.id), Control::Head)?)))
        .collect();
    out.sort_by(|a, b| a.1.left().total_cmp(&b.1.left()));
    out
}

fn head(r: &Rig, id: StripId) -> Rect {
    control_rect(&r.ctx, Some(id), Control::Head).expect("the strip shows")
}

fn strip(r: &Rig, i: usize) -> StripId {
    r.app.project().strips[i].id
}

/// The width control's `i`th key (0 is Auto).
fn width_key(r: &Rig, i: usize) -> Pos2 {
    let k = title_rect(&r.ctx, "width").expect("the width control");
    pos2(k.left() + k.width() * (i as f32 + 0.5) / 4.0, k.center().y)
}

#[test]
fn each_step_holds_the_tracks_the_table_says() {
    let _one = serial();
    // Two returns and an empty dock place, the inspector open (the document's first row).
    let table = [
        (1, Step::BesideRoomy),
        (6, Step::BesideRoomy),
        (7, Step::Beside),
        (9, Step::Beside),
        (10, Step::WideRoomy),
        (14, Step::WideRoomy),
        (15, Step::Wide),
        (21, Step::Wide),
        (22, Step::CompactRoomy),
        (30, Step::CompactRoomy),
        (31, Step::Compact),
        (44, Step::Compact),
        (60, Step::Compact),
    ];
    for (n, want) in table {
        let (r, _tmp) = rig(n);
        assert_eq!(step(&r), want, "{n} tracks");
        let middle = r.app.mixer.middle_seen();
        let shown = heads(&r);
        let used = (0..n)
            .filter(|i| {
                let id = strip(&r, *i);
                shown
                    .iter()
                    .any(|(s, h)| *s == id && middle.expand(1.0).contains_rect(*h))
            })
            .count();
        if n <= 44 {
            assert_eq!(used, n, "every one of the {n} strips shows whole");
        } else {
            assert!(used < n, "{n} strips at 32 pt scroll");
        }
        // Neighbours stand a step apart, and the two returns are as wide as the rest.
        let pitch = |a: StripId, b: StripId| head(&r, b).left() - head(&r, a).left();
        if n > 1 {
            assert!((pitch(strip(&r, 0), strip(&r, 1)) - want.pitch()).abs() < 0.6);
        }
        let k = r.app.project().strips.len();
        let (sala, eco, free) = (strip(&r, k - 3), strip(&r, k - 2), strip(&r, k - 1));
        assert!(
            (pitch(sala, eco) - want.pitch()).abs() < 0.6,
            "{n}: returns"
        );
        assert!((pitch(eco, free) - want.pitch()).abs() < 0.6);
        assert!(
            head(&r, free).width() <= 32.0,
            "{n}: the empty place keeps 32 pt"
        );
        r.shot(&format!("auto-{n}"));
    }
}

#[test]
fn a_track_added_and_undone_puts_every_strip_back() {
    let _one = serial();
    let (mut r, _tmp) = rig(9);
    let was = heads(&r);
    assert_eq!(step(&r), Step::Beside);
    r.app.add_track();
    still(&mut r);
    assert_eq!(step(&r), Step::WideRoomy, "the tenth");
    r.app.undo();
    still(&mut r);
    assert_eq!(step(&r), Step::Beside);
    assert_eq!(heads(&r), was, "exactly where they were");
}

#[test]
fn the_strips_move_there_in_one_short_move() {
    let _one = serial();
    let (mut r, _tmp) = rig(9);
    let ninth = strip(&r, 8);
    let from = head(&r, ninth).left();
    r.app.add_track();
    let mut seen = Vec::new();
    for _ in 0..30 {
        r.idle(1);
        seen.push(head(&r, ninth).left());
    }
    let to = *seen.last().expect("frames");
    assert!(to < from - 200.0, "the ninth strip is nearer the master");
    assert!(
        seen.windows(2).all(|w| w[1] <= w[0] + 0.51),
        "one way, no bounce: {seen:?}"
    );
    let between = seen
        .iter()
        .filter(|x| **x < from - 1.0 && **x > to + 1.0)
        .count();
    if cantus_rt::window::still() {
        assert_eq!(between, 0, "the system asks for no movement");
    } else {
        assert!(
            (4..=12).contains(&between),
            "about 160 ms: {between} frames"
        );
    }
    // The system's own «no animations», as egui has it: none.
    let mut r2 = rig(9).0;
    r2.ctx.all_styles_mut(|s| s.animation_time = 0.0);
    r2.app.add_track();
    r2.idle(2);
    assert_eq!(r2.app.mixer.strip_step(), (Step::WideRoomy, false));
}

#[test]
fn nothing_moves_under_the_hand() {
    let _one = serial();
    let (mut r, _tmp) = rig(9);
    // The pointer on the ninth strip's fader; a track comes (Ctrl+T, a script, a take).
    let ninth = strip(&r, 8);
    let fader = control_rect(&r.ctx, Some(ninth), Control::Fader).expect("its fader");
    r.hover(fader.center());
    r.idle(2);
    let was = heads(&r);
    let keep = |r: &Rig, what: &str| {
        let now = heads(r);
        for (id, h) in &was {
            if Some(*id) == r.app.project().strips.get(9).map(|s| s.id) {
                continue;
            }
            // The strips of the middle: the dock at the right does not move either.
            let n = now.iter().find(|(s, _)| s == id).map(|(_, h)| *h);
            assert_eq!(n, Some(*h), "{what}: strip {id:?}");
        }
    };
    r.app.add_track();
    r.idle(40);
    assert_eq!(step(&r), Step::Beside, "it waits");
    keep(&r, "a track added");
    // Two more, still there.
    r.app.add_track();
    r.app.add_track();
    r.idle(40);
    assert_eq!(step(&r), Step::Beside);
    keep(&r, "three tracks added");
    // The hand leaves: it settles once.
    r.hover(AWAY);
    still(&mut r);
    assert_eq!(step(&r), Step::WideRoomy);

    // A button held anywhere (a value dragged out of the mixer) holds it too.
    let use_strips = |r: &mut Rig, n: usize| {
        // (Strips in use, by a name: a track past the song's own strips goes to the master.)
        for i in 0..n {
            r.app.add_strip();
            let id = r.app.selected_strip.expect("the new strip");
            let name = format!("Bus {i}");
            r.app.exec(Command::SetStripName { id, name });
        }
    };
    r.frame(vec![Event::PointerButton {
        pos: AWAY,
        button: PointerButton::Middle,
        pressed: true,
        modifiers: NONE,
    }]);
    use_strips(&mut r, 5);
    r.idle(30);
    assert_eq!(step(&r), Step::WideRoomy, "five more, a button down");
    r.frame(vec![Event::PointerButton {
        pos: AWAY,
        button: PointerButton::Middle,
        pressed: false,
        modifiers: NONE,
    }]);
    still(&mut r);
    assert_eq!(step(&r), Step::Wide);

    // A name being typed, the pointer elsewhere.
    let first = r.app.project().strips[0].clone();
    r.app.mixer.begin_rename(&first);
    r.idle(3);
    use_strips(&mut r, 8);
    r.idle(30);
    assert!(r.app.mixer.renaming(), "still typing");
    assert_eq!(step(&r), Step::Wide, "a name is being typed");
}

#[test]
fn the_mixers_own_add_key_adds_beside_the_hand() {
    let _one = serial();
    let (mut r, _tmp) = rig(9);
    let add = |r: &mut Rig| {
        let rows = r.app.mixer.rows_seen();
        r.control_named(rows, &t("mixer.add_strip"))
    };
    let key = add(&mut r);
    let was = heads(&r);
    let strips = r.app.project().strips.len();
    r.click(key.center());
    r.idle(20);
    assert_eq!(r.app.project().strips.len(), strips + 1, "a strip");
    assert_eq!(step(&r), Step::Beside);
    let now = heads(&r);
    for (id, h) in &was {
        assert!(now.contains(&(*id, *h)), "strip {id:?} did not move");
    }
    r.hover(AWAY);
    still(&mut r);
    assert_eq!(step(&r), Step::Beside, "an empty strip takes no width");
}

#[test]
fn it_waits_while_an_edge_is_dragged() {
    let _one = serial();
    let (mut r, _tmp) = rig(9);
    // The window narrowed by hand, frame by frame: never while it moves.
    for k in 0..25 {
        r.size.x = 1920.0 - 10.0 * k as f32;
        r.idle(1);
        assert_eq!(step(&r), Step::Beside, "at {}", r.size.x);
    }
    still(&mut r);
    assert_eq!(step(&r), Step::WideRoomy, "let go");
    // The panel's height alone changes no width.
    r.size.y = 800.0;
    still(&mut r);
    assert_eq!(step(&r), Step::WideRoomy);
    // The inspector closed gives its width back.
    r.size = vec2(1920.0, 1080.0);
    still(&mut r);
    r.app.toggle_pane(Pane::Inspector);
    r.app.add_track();
    r.app.add_track();
    still(&mut r);
    assert_eq!(r.app.project().tracks.len(), 11);
    assert_eq!(step(&r), Step::Beside, "eleven, the inspector closed");
}

#[test]
fn a_choice_stays_whatever_is_added_and_after_a_restart() {
    let _one = serial();
    let tmp = tempfile::tempdir().unwrap();
    let mut r = rig_in(tmp.path(), 9);
    assert_eq!(r.app.mixer.prefs().docked, None, "never chosen: Auto");
    for (i, mode, want) in [
        (1, mixer::layout::WidthMode::Compact, Step::Compact),
        (2, mixer::layout::WidthMode::Wide, Step::Wide),
        (3, mixer::layout::WidthMode::Xl, Step::Beside),
    ] {
        r.click(width_key(&r, i));
        assert_eq!(r.app.mixer.prefs().docked, Some(mode));
        assert_eq!(step(&r), want, "at once, the hand on its key");
    }
    r.click(width_key(&r, 2));
    r.hover(AWAY);
    for _ in 0..4 {
        r.app.add_track();
    }
    still(&mut r);
    assert_eq!(step(&r), Step::Wide, "thirteen tracks: Auto would have 90");
    // The mixer on its own keeps its own width.
    let own = r.app.mixer.prefs().width;
    assert_eq!(own, mixer::layout::WidthMode::Compact, "untouched");
    r.close_window();
    drop(r);

    // Another session over the same folder.
    let mut r = rig_in(tmp.path(), 9);
    assert_eq!(step(&r), Step::Wide, "kept");
    // Auto again: the song's.
    r.click(width_key(&r, 0));
    assert_eq!(r.app.mixer.prefs().docked, None);
    assert_eq!(step(&r), Step::Beside);
    r.close_window();
    drop(r);

    // Round 50's file: a width, and nothing said of the docked desk. It loads, and docked
    // the desk is on Auto; the width stays for the mixer on its own.
    let path = tmp.path().join("mixer.json");
    let text = std::fs::read_to_string(&path).expect("mixer.json");
    let mut v: serde_json::Value = serde_json::from_str(&text).expect("json");
    for (_, p) in v.as_object_mut().expect("by layout") {
        let p = p.as_object_mut().expect("a set-up");
        p.remove("docked");
        p.insert("width".into(), "Wide".into());
    }
    std::fs::write(&path, v.to_string()).unwrap();
    let r = rig_in(tmp.path(), 9);
    assert_eq!(r.app.mixer.prefs().docked, None);
    assert_eq!(
        r.app.mixer.prefs().width,
        mixer::layout::WidthMode::Wide,
        "the old choice kept for the mixer on its own"
    );
    assert_eq!(step(&r), Step::Beside);
}

#[test]
fn the_wheel_with_ctrl_steps_the_width_as_a_choice() {
    let _one = serial();
    let (mut r, _tmp) = rig(9);
    let title = title_rect(&r.ctx, "width").expect("the header");
    // Over the desk's blank ground, where no value is under the pointer.
    let rows = r.app.mixer.rows_seen();
    let last = heads(&r)
        .into_iter()
        .filter(|(_, h)| r.app.mixer.middle_seen().contains_rect(*h))
        .map(|(_, h)| h.right())
        .fold(0.0, f32::max);
    let at = pos2(last + 20.0, rows.bottom() - 60.0);
    assert!(at.y > title.bottom());
    r.wheel(at, -1.0, CTRL);
    assert!(r.app.mixer.prefs().docked.is_some(), "a choice");
    let now = step(&r);
    assert!(now.pitch() < Step::Beside.pitch(), "narrower: {now:?}");
}

#[test]
fn on_its_own_the_mixer_keeps_its_three_widths() {
    let _one = serial();
    let (mut r, _tmp) = rig(9);
    r.app.workspace.toggle_fold(Pane::Arrangement);
    r.idle(6);
    assert!(!mixer::docked(&r.app));
    use mixer::layout::WidthMode as W;
    assert_eq!(step(&r), Step::Compact, "its default, as before");
    for (i, mode, want) in [
        (1usize, W::Wide, Step::Wide),
        (2, W::Xl, Step::Large),
        (0, W::Compact, Step::Compact),
    ] {
        // Three keys there: no Auto.
        let k = title_rect(&r.ctx, "width").expect("the width control");
        let at = pos2(k.left() + k.width() * (i as f32 + 0.5) / 3.0, k.center().y);
        r.click(at);
        assert_eq!(step(&r), want);
        assert_eq!(r.app.mixer.prefs().width, mode);
        assert_eq!(r.app.mixer.prefs().docked, None, "the docked one untouched");
        let p = head(&r, strip(&r, 1)).left() - head(&r, strip(&r, 0)).left();
        assert!((p - mode.pitch()).abs() < 0.6, "{mode:?}: {p}");
    }
    r.app.workspace.toggle_fold(Pane::Arrangement);
    still(&mut r);
    assert_eq!(step(&r), Step::Beside, "docked again: the song's");
}

/// A click of the pointer on a fader's track and a drag of its cap: what the gain did.
fn drag_fader(r: &mut Rig, id: StripId, f: Rect) -> (f32, f32) {
    let gain = |r: &Rig| r.app.project().strip(id).expect("it").gain_db;
    let was = gain(r);
    let cap = cap_at(r, id, f);
    r.drag(cap, cap + vec2(0.0, 18.0));
    (was, gain(r))
}

/// Where the cap is drawn: the row of the fader's rect whose pixels change most when its
/// level does (nothing else of the strip may, beside the meter and the reading).
fn cap_at(r: &mut Rig, id: StripId, f: Rect) -> Pos2 {
    let gain = r.app.project().strip(id).expect("it").gain_db;
    r.pointer = AWAY;
    r.idle(3);
    let was = r.canvas();
    r.app.exec(Command::SetStripGain {
        id,
        gain_db: gain - 12.0,
    });
    r.idle(2);
    let now = r.canvas();
    r.app.undo();
    r.idle(2);
    let h = head(r, id);
    let mut rows = Vec::new();
    for y in f.top() as usize..f.bottom() as usize {
        let mut inside = 0;
        for x in h.left() as usize..h.right() as usize {
            let moved = was.pixel(x, y) != now.pixel(x, y);
            if !moved {
                continue;
            }
            assert!(
                (f.left() - 1.0..=f.right() + 1.0).contains(&(x as f32)),
                "{:?}: the cap is drawn at x {x}, its target is {f:?}",
                step(r)
            );
            inside += 1;
        }
        rows.push((inside, y));
    }
    // The upper of the two places it was in: where it is now.
    let most = rows.iter().map(|(n, _)| *n).max().unwrap_or(0);
    assert!(most >= 6, "the cap moved ({most} pixels a row)");
    let top = rows.iter().find(|(n, _)| *n * 2 > most).expect("a row").1;
    pos2(f.center().x, top as f32 + 6.0)
}

#[test]
fn every_control_is_hit_where_it_is_drawn() {
    let _one = serial();
    // One song for each width.
    for (n, want) in [
        (6, Step::BesideRoomy),
        (9, Step::Beside),
        (12, Step::WideRoomy),
        (20, Step::Wide),
        (28, Step::CompactRoomy),
        (40, Step::Compact),
    ] {
        let (mut r, _tmp) = rig(n);
        assert_eq!(step(&r), want);
        let mut p = r.app.mixer.prefs();
        p.cables = mixer::layout::CableView::All;
        r.app.mixer.set_prefs(p);
        // Tall as the window opens, and squeezed down to about 300 pt.
        for tall in [600.0f32, 420.0, 310.0] {
            let mut h = 1080.0;
            loop {
                r.size.y = h;
                r.idle(3);
                if r.app.mixer.rows_seen().height() <= tall || h <= 420.0 {
                    break;
                }
                h -= 20.0;
            }
            still(&mut r);
            let rows = r.app.mixer.rows_seen();
            let at = format!("{want:?}, {:.0} pt", rows.height());
            assert_eq!(step(&r), want, "{at}: the height changes no width");
            check_strip(&mut r, 4, &at);
        }
    }
}

/// The arrangement's M is the track's own mute and the strip's another; the strip says both,
/// each in its words, and its key acts on the strip.
#[test]
fn a_strip_says_that_its_track_is_muted_in_the_arrangement() {
    let _one = serial();
    let (mut r, _tmp) = rig(9);
    let (id, track) = (strip(&r, 2), r.app.project().tracks[2].id);
    let said = |r: &mut Rig| {
        let m = control_rect(&r.ctx, Some(id), Control::Mute).expect("its M");
        r.hint_at(m.center())
    };
    assert_eq!(said(&mut r), Some(t("mixer.mute_strip")));
    r.app.exec(Command::SetTrackMute {
        id: track,
        muted: true,
    });
    still(&mut r);
    assert_eq!(said(&mut r), Some(t("mixer.track_muted")));
    let m = control_rect(&r.ctx, Some(id), Control::Mute).expect("its M");
    r.click(m.center());
    assert!(r.app.project().strip(id).expect("it").muted);
    assert!(r.app.project().tracks[2].muted, "the track's own stays");
    assert_eq!(said(&mut r), Some(t("mixer.mute_strip")), "now its own");
}

/// An icon the user chose for a track stands on its strip's head at every width that has a
/// line for it (Compact's narrow head has it over the name, where the desk is tall enough).
#[test]
fn a_chosen_icon_stays_on_the_head_at_every_width() {
    let _one = serial();
    for n in [6, 9, 12, 20, 28] {
        let (mut r, _tmp) = rig(n);
        let id = strip(&r, 4);
        let track = r.app.project().tracks[4].id;
        let glyph = Some("bass".to_string());
        assert!(cantus_ui::views::track_glyphs::by_id("bass").is_some());
        r.app.exec(Command::Arrange(
            cantus_core::ArrangeCommand::SetTrackGlyph { track, glyph },
        ));
        still(&mut r);
        let (at, _) = r
            .app
            .mixer
            .head_icon(id)
            .unwrap_or_else(|| panic!("{n} tracks"));
        assert!(head(&r, id).expand(20.0).contains_rect(at), "{n}: {at:?}");
    }
}

/// The chosen strip's two sends said on their returns: in one form, whatever their levels.
#[test]
fn the_returns_say_the_chosen_strips_sends_in_one_form() {
    let _one = serial();
    for n in [6, 9, 12, 20] {
        let (mut r, _tmp) = rig(n);
        let id = strip(&r, 4);
        r.app.select_strip(id);
        let sends: Vec<StripId> = r
            .app
            .project()
            .strip(id)
            .expect("it")
            .sends
            .iter()
            .map(|s| s.to)
            .collect();
        assert_eq!(sends.len(), 2);
        for db in [-9.0f32, -60.0] {
            let mut send = r.app.project().strip(id).expect("it").sends[1];
            send.level = cantus_core::db_to_linear(db);
            r.app.exec(Command::SetStripSend { id, send });
            r.pointer = AWAY;
            r.idle(3);
            let said: Vec<String> = sends
                .iter()
                .map(|to| {
                    let h = head(&r, *to);
                    let line = r
                        .texts
                        .iter()
                        .filter(|x| h.x_range().contains(x.rect.center().x))
                        .find(|x| x.text.starts_with('\u{2192}'))
                        .unwrap_or_else(|| panic!("{n}: its line"));
                    assert!(line.text.ends_with(" dB"), "{n}: {}", line.text);
                    line.text.clone()
                })
                .collect();
            let words = |s: &String| s.split_whitespace().count();
            assert_eq!(words(&said[0]), words(&said[1]), "{n}: {said:?}");
        }
    }
}

/// The chords' strip: its fader, its inserts, its sends and its socket.
fn check_strip(r: &mut Rig, i: usize, at: &str) {
    let id = strip(r, i);
    let rows = r.app.mixer.rows_seen();
    let h = head(r, id);
    let column = Rect::from_x_y_ranges(h.x_range(), rows.y_range());
    r.app.select_strip(id);
    r.pointer = AWAY;
    r.idle(3);

    // The fader: dragged by its cap, it follows.
    let f = control_rect(&r.ctx, Some(id), Control::Fader)
        .unwrap_or_else(|| panic!("{at}: a fader at every height"));
    assert!(
        column.expand(1.0).contains_rect(f),
        "{at}: fader {f:?} in {column:?}"
    );
    let (was, now) = drag_fader(r, id, f);
    assert!(now < was - 0.3, "{at}: the fader from {was} to {now}");
    r.app.undo();
    r.pointer = AWAY;
    r.idle(2);

    // No two targets of the strip share a point.
    let all: Vec<(Control, Rect)> = [
        Control::Mute,
        Control::Solo,
        Control::Pan,
        Control::Phase,
        Control::Swap,
        Control::Chain,
        Control::Eq(0),
        Control::Fader,
        Control::Output,
        Control::SendRow(0),
        Control::SendRow(1),
        Control::Port,
    ]
    .into_iter()
    .filter_map(|c| Some((c, control_rect(&r.ctx, Some(id), c)?)))
    .collect();
    for (k, (a, ra)) in all.iter().enumerate() {
        assert!(
            column.expand(1.0).contains_rect(ra.intersect(rows)),
            "{at}: {a:?} {ra:?} within {column:?}"
        );
        for (b, rb) in &all[k + 1..] {
            let o = ra.intersect(*rb);
            assert!(
                o.width() <= 0.5 || o.height() <= 0.5,
                "{at}: {a:?} {ra:?} over {b:?} {rb:?}"
            );
        }
    }

    // The inserts: their words inside their target, and a click there opens the chain.
    let words: Vec<Rect> = r
        .texts
        .iter()
        .filter(|x| column.contains(x.rect.center()))
        .filter(|x| {
            let w = x.text.trim();
            // (With room by their units' names, else by their kinds.)
            ["Aequalis", "Comprimo", "EQ", "Comp"]
                .iter()
                // (A short desk folds them into one line: "EQ · Comp".)
                .any(|n| w.split(" \u{b7} ").any(|x| x == *n))
        })
        .map(|x| x.rect)
        .collect();
    let list = control_rect(&r.ctx, Some(id), Control::Chain);
    if !step(r).parts().rotated_names() && list.is_some() {
        assert!(!words.is_empty(), "{at}: the inserts by name");
    }
    if let Some(list) = list {
        for w in &words {
            assert!(
                list.expand(1.0).contains(w.center()),
                "{at}: {w:?} in {list:?}"
            );
        }
        let on = words.first().map_or(list.center(), |w| w.center());
        let hint = r.hint_at(on);
        assert_eq!(hint, Some(t("mixer.hint.chain")), "{at}: the inserts' hint");
    }

    // A send: its words inside its row, and a drag changes its level.
    let sala = r.app.project().strip(id).expect("it").sends[0].to;
    let level = |r: &Rig| {
        let s = r.app.project().strip(id).expect("it");
        s.sends.iter().find(|x| x.to == sala).expect("it").level
    };
    if step(r).parts() == mixer::layout::WidthMode::Compact {
        // Compact's dots: a click opens the knob over them.
        if let Some(dot) = mixer::send_dot_rect(&r.ctx, id, 0) {
            assert!(column.contains_rect(dot), "{at}: the dot");
            r.click(dot.center());
        }
    }
    if let Some(row) = mixer::send_row_rect(&r.ctx, id, 0) {
        assert!(column.expand(1.0).contains_rect(row), "{at}: {row:?}");
        if step(r).parts() != mixer::layout::WidthMode::Compact {
            let name = r
                .texts
                .iter()
                .find(|x| x.text.trim() == "Sala" && row.contains(x.rect.center()));
            assert!(name.is_some(), "{at}: the send's name in its row");
        }
        let was = level(r);
        r.drag(row.center(), row.center() + vec2(0.0, 24.0));
        let now = level(r);
        assert!(now < was - 0.02, "{at}: the send from {was} to {now}");
        r.app.undo();
        // Where a click closes Compact's knob.
        r.key(egui::Key::Escape, NONE);
        r.click(AWAY);
        r.app.select_strip(id);
        r.pointer = AWAY;
        r.idle(2);
    }

    // The cables leave from their strips' sockets and end on the strips they go to.
    let mut ends = 0;
    for d in r.app.mixer.cables() {
        if let (false, Some(port)) = (
            d.chips[0],
            control_rect(&r.ctx, Some(d.route.from), Control::Port),
        ) {
            // (A plug's cord starts under its socket.)
            assert!(
                port.x_range().expand(1.0).contains(d.from.x)
                    && (d.from.y - port.center().y).abs() < 26.0,
                "{at}: {:?} from {port:?}",
                d.from
            );
            ends += 1;
        }
        let on = (!d.route.to.is_master()).then_some(d.route.to);
        if let (false, Some(h)) = (d.chips[1], control_rect(&r.ctx, on, Control::Head)) {
            assert!(
                h.x_range().expand(1.0).contains(d.to.x),
                "{at}: a cable ends at {:?}, its strip is at {h:?}",
                d.to
            );
            ends += 1;
        }
    }
    if let Some(port) = control_rect(&r.ctx, Some(id), Control::Port) {
        assert!(ends > 4, "{at}: cables drawn ({ends} ends)");
        assert_eq!(
            r.hint_at(port.center()),
            Some(t("cables.hint.port")),
            "{at}: the socket's hint"
        );
    }
}

/// One frame's cost in ms: built, then tessellated.
fn cost(r: &mut Rig) -> f64 {
    let ppp = r.ctx.pixels_per_point();
    let t = std::time::Instant::now();
    r.idle(1);
    std::hint::black_box(r.ctx.tessellate(r.shapes().to_vec(), ppp));
    t.elapsed().as_secs_f64() * 1e3
}

/// What a frame draws: its shapes, and the corners of the triangles they become. The same on
/// every machine, whatever else it is doing.
fn drawn(r: &mut Rig) -> [usize; 2] {
    r.idle(1);
    let shapes = r.shapes().to_vec();
    let n = shapes.len();
    let corners = r
        .ctx
        .tessellate(shapes, r.ctx.pixels_per_point())
        .iter()
        .map(|p| match &p.primitive {
            egui::epaint::Primitive::Mesh(m) => m.vertices.len(),
            egui::epaint::Primitive::Callback(_) => 0,
        })
        .sum();
    [n, corners]
}

fn middle(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

/// Two desks a frame each in turn, `n` times: the middle frame of each, and the middle of
/// the ratios and of the differences pair by pair — what the machine does beside them falls
/// on both frames of a pair.
fn beside(a: &mut Rig, b: &mut Rig, n: usize) -> [f64; 4] {
    let pairs: Vec<(f64, f64)> = (0..n).map(|_| (cost(a), cost(b))).collect();
    let of = |f: fn(&(f64, f64)) -> f64| middle(pairs.iter().map(f).collect());
    [
        of(|p| p.0),
        of(|p| p.1),
        of(|p| p.0 / p.1),
        of(|p| p.0 - p.1),
    ]
}

fn compact(r: &mut Rig) {
    mixer::set_width_mode(&mut r.app, mixer::layout::WidthMode::Compact);
    still(r);
    assert_eq!(step(r), Step::Compact);
}

/// What the new widths cost, timed beside the desk of today (Compact at 32 pt, its empty
/// strips folded) in the same window and the same minutes: the whole frame, no fixed ms.
#[test]
fn the_wide_strips_cost_a_frame_little_more_than_todays() {
    let _one = serial();
    // What a frame draws is the gate that matters, for it is the same on every machine: with 9
    // tracks 1.17 times the shapes and 1.22 times the corners of today's, for strips twice as
    // wide with their EQ, sends and inserts written out; with 60 (Compact on both sides) the
    // same. The time follows it, less whatever both frames share: here 1.14 to 1.19 with 9
    // tracks, 1.26 on GitHub's Linux, whose processor spends more of a frame on drawing. Its
    // limit only catches work that draws nothing.
    //
    // Round 51's second rehearsal had read 1.41 on Linux and on the Mac: two dozen threads were
    // drawing the picker's pictures ahead for the windows of the tests before this one
    // (`picker_thumbs::Runner` stops them now). These two windows make none while they are
    // timed, and a runner has three goes: what the desk costs is in each of them, what
    // another program does to the machine is not.
    for (n, work, most) in [(9usize, 1.25f64, 1.40f64), (60, 1.02, 1.15)] {
        let (mut auto, _a) = rig(n);
        let (mut today, _b) = rig(n);
        compact(&mut today);
        for r in [&mut auto, &mut today] {
            r.app.picker_view.thumbs = Default::default();
        }
        let (wide, narrow) = (drawn(&mut auto), drawn(&mut today));
        let more = [0, 1].map(|i| wide[i] as f64 / narrow[i] as f64);
        println!("{n} tracks: shapes and corners {wide:?} beside {narrow:?}, {more:.3?}");
        assert!(
            more.iter().all(|&m| m <= work),
            "{n} tracks: {more:.3?} times what today's frame draws"
        );
        let mut least = f64::INFINITY;
        for _ in 0..3 {
            let [a, b, ratio, _] = beside(&mut auto, &mut today, 300);
            println!(
                "{n} tracks: {:?} {a:.2} ms, Compact {b:.2} ms a frame, ratio {ratio:.3}",
                step(&auto),
            );
            least = least.min(ratio);
            if least <= most {
                break;
            }
        }
        assert!(least <= most, "{n} tracks: {least:.2} times today's frame");
    }
}

/// Where the wide strips' time goes: the same desk without its EQ, its sends, its inserts,
/// each beside the whole one. A report, not a gate. (r51: of 1.6 ms more than Compact's, the
/// EQ's curves 0.4, the sends 0.1 to 0.3 and the inserts 0 to 0.2; the rest is the wider
/// strip itself.)
#[test]
#[ignore = "a report: run alone with --nocapture"]
fn where_the_wide_strips_time_goes() {
    let _one = serial();
    let without = |part: &str| {
        let tmp = tempfile::tempdir().unwrap();
        let mut p = desk51::song(9);
        for s in &mut p.strips {
            match part {
                "eq" => s.eq = Default::default(),
                "sends" => s.sends.clear(),
                "inserts" => s.effects.clear(),
                "all three" => {
                    s.eq = Default::default();
                    s.sends.clear();
                    s.effects.clear();
                }
                _ => {}
            }
        }
        let mut r = Rig::in_dir(tmp.path(), Some(p));
        r.size = vec2(1920.0, 1080.0);
        r.pointer = AWAY;
        r.app.workspace.reveal(Pane::Mixer);
        still(&mut r);
        (r, tmp)
    };
    for part in ["nothing", "eq", "sends", "inserts", "all three"] {
        for narrow in [false, true] {
            let (mut whole, _a) = without("nothing");
            let (mut less, _b) = without(part);
            if narrow {
                compact(&mut whole);
                compact(&mut less);
            }
            let at = (step(&whole), step(&less));
            let [a, _, _, more] = beside(&mut whole, &mut less, 300);
            println!(
                "{at:?} without {part}: {more:+.3} ms of {a:.2}, shapes {} of {}",
                whole.shapes().len() as i64 - less.shapes().len() as i64,
                whole.shapes().len(),
            );
        }
    }
}
