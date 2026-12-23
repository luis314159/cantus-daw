//! r51:window — board W15's rows the app lacked: «Same colour» and «Invert selection» in
//! the «Select» section, and «Snap ›» with the grid on its page, reached as a user reaches
//! them (the paths rig: `CantusApp::assemble`, the whole window, the pointer). A clip
//! right-clicked → *Select the same colour* → every clip painted in its colour (its own, or
//! its track's); the empty timeline right-clicked → *Invert the selection* → the rest; the top
//! bar's Edit menu inverts it back. Selection is the view's, as Select all's is: no undo step.

mod paths_rig;

use cantus_core::{Color, Project, Ticks};
use cantus_ui::views::workspace::Pane;
use egui::Pos2;
use paths_rig::*;

/// Two tracks in two colours, two clips on each; the second track's first clip wears the
/// first track's colour as its own.
fn project() -> Project {
    let red = Color::PALETTE[0];
    let blue = Color::PALETTE[1];
    let mut p = Project::new("Colours");
    for (name, color) in [("Red", red), ("Blue", blue)] {
        let mut t = p.make_track(name);
        t.color = color;
        for (i, at) in [0i64, 8].into_iter().enumerate() {
            let mut c = p.make_clip(
                format!("{name} {}", i + 1),
                Ticks::beats(at),
                Ticks::beats(4),
            );
            if name == "Blue" && i == 0 {
                c.color = Some(red);
            }
            t.clips.push(c);
        }
        p.tracks.push(t);
    }
    p
}

fn rig() -> Rig {
    let mut r = Rig::new(project());
    r.app.workspace.reveal(Pane::Arrangement);
    r.idle(6);
    r
}

/// The screen point at `beats` on track `i`'s row.
fn at(r: &Rig, i: usize, beats: f32) -> Pos2 {
    let g = r
        .app
        .arrangement
        .geometry()
        .expect("the arrangement is drawn");
    let row = g.rows[i];
    Pos2::new(g.x(beats), row.top + row.height * 0.5)
}

/// The selected clips by name, sorted.
fn selected(r: &Rig) -> Vec<String> {
    let p = r.app.project();
    let mut names: Vec<String> = r
        .app
        .clip_selection()
        .iter()
        .filter_map(|(t, c)| p.track(*t)?.clip(*c).map(|c| c.name.clone()))
        .collect();
    names.sort();
    names
}

#[test]
fn a_clips_menu_selects_its_colour_and_the_timeline_inverts_it() {
    data();
    let mut r = rig();
    let undo_before = r.app.bus.undo_label_key().map(str::to_owned);
    r.right_click(at(&r, 0, 2.0));
    r.idle(4);
    let row = r.must("Select the same colour");
    r.click(row.center());
    r.idle(3);
    assert_eq!(
        selected(&r),
        ["Blue 1", "Red 1", "Red 2"],
        "every clip painted red: the track's two and the clip that wears red as its own"
    );
    // The empty timeline's menu: the selection turned inside out.
    r.right_click(at(&r, 1, 24.0));
    r.idle(4);
    let row = r.must("Invert the selection");
    r.click(row.center());
    r.idle(3);
    assert_eq!(selected(&r), ["Blue 2"], "the one clip not selected");
    // The top bar's Edit menu, its «Select» section: inverted back.
    let edit = r.must("Edit");
    r.click(edit.center());
    r.idle(3);
    let row = r.must("Invert selection");
    r.click(row.center());
    r.idle(3);
    assert_eq!(selected(&r), ["Blue 1", "Red 1", "Red 2"]);
    assert_eq!(
        r.app.bus.undo_label_key().map(str::to_owned),
        undo_before,
        "a selection is the view's: no undo step"
    );
}

#[test]
fn the_edit_menu_lists_the_boards_select_rows_in_order() {
    data();
    let r = rig();
    let keys = cantus_ui::views::transport::edit_menu_keys(&r.app);
    let at = keys
        .iter()
        .position(|k| k == "menu51.select")
        .expect("«Select»");
    assert_eq!(
        &keys[at + 1..at + 4],
        [
            "menu51.select_all",
            "menu51.select_same_color",
            "menu51.select_invert"
        ],
        "{keys:?}"
    );
    // Both are actions with ids and names, so the palette and a key reach them too.
    use cantus_ui::keymap::Action;
    for (a, id) in [
        (Action::SelectSameColor, "select-same-color"),
        (Action::InvertSelection, "invert-selection"),
    ] {
        assert_eq!(a.id(), id);
        assert!(Action::ALL.contains(&a));
        for loc in [cantus_ui::i18n::Locale::En, cantus_ui::i18n::Locale::Es] {
            cantus_ui::i18n::set_thread_locale(loc);
            let name = cantus_ui::i18n::t(&format!("action.{id}"));
            assert!(!name.starts_with("action."), "{id} named in {loc:?}");
        }
    }
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
}

/// With nothing selected «Same colour» is off in the Edit menu and, run, says what to do.
#[test]
fn same_colour_with_nothing_selected_says_what_to_select() {
    data();
    let mut r = rig();
    r.app.focus_arrangement();
    r.app.clear_clip_selection();
    r.app.selected_track = None;
    r.app.selected_clip = None;
    r.idle(2);
    assert!(!r.app.can_select_same_color());
    r.app.run_action(cantus_ui::keymap::Action::SelectSameColor);
    assert!(selected(&r).is_empty());
    // Inverting nothing in the arrangement is every clip.
    r.app.run_action(cantus_ui::keymap::Action::InvertSelection);
    assert_eq!(selected(&r), ["Blue 1", "Blue 2", "Red 1", "Red 2"]);
}

/// r51:window — board W15's «Snap ›»: Edit → Snap → 1/8, and the arrangement's toolbar reads
/// 1/8 (one list for both, `arrangement::tools::grid_rows`); the magnet's switch is unchanged.
/// The page's switch and «No snap» turn the magnet off, and the toolbar says so.
#[test]
fn the_edit_menus_snap_page_picks_the_toolbars_grid() {
    data();
    let mut r = rig();
    r.app.arrangement.snap = true;
    r.app.arrangement.grid = Ticks::beats(4);
    r.app.arrangement.grid_auto = false;
    r.idle(2);
    let leaf = r
        .leaf_of(Pane::Arrangement)
        .expect("the arrangement's area");
    r.must_in("1 bar", leaf);
    let open_page = |r: &mut Rig| {
        let edit = r.must("Edit");
        r.click(edit.center());
        r.idle(3);
        let snap = r.must("Snap");
        r.click(snap.center());
        r.idle(3);
        r.must("‹ Back");
    };
    open_page(&mut r);
    let eighth = r.must("1/8");
    r.click(eighth.center());
    r.idle(3);
    assert_eq!(r.app.arrangement.grid, Ticks(cantus_core::PPQ / 2));
    assert!(r.app.arrangement.snap, "the switch is unchanged");
    assert!(r.text("‹ Back").is_none(), "the menu closed");
    r.must_in("1/8", leaf);
    // «No snap» at the page's foot: the magnet off, the toolbar's field says so.
    open_page(&mut r);
    let off = r.must("No snap");
    r.click(off.center());
    r.idle(3);
    assert!(!r.app.arrangement.snap);
    r.must_in("No snap", leaf);
    // The switch at the page's top: on again, the grid kept.
    open_page(&mut r);
    let switch = r
        .texts
        .iter()
        .rev()
        .find(|t| t.text.trim() == "Snap" && t.seen.is_positive())
        .map(|t| t.seen)
        .expect("the page's switch");
    r.click(switch.center());
    r.idle(3);
    assert!(r.app.arrangement.snap);
    assert_eq!(r.app.arrangement.grid, Ticks(cantus_core::PPQ / 2));
    r.must_in("1/8", leaf);
}
