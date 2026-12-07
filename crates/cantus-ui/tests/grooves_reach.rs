//! The Grooves panel reached by the mouse (round 46, ADR 0178), in the whole window as a user
//! has it: the sound browser's «Grooves» tab opens the panel beside the browser (a tab in
//! the browser's own leaf); *View ▸ Panels ▸ Grooves* opens and closes it; the View menu's
//! main page holds a way to every area it held before (on it or on *Panels ▸*).

mod paths_rig;

use cantus_ui::views::workspace::Pane;
use egui::Rect;
use paths_rig::*;

fn rig() -> Rig {
    let mut r = Rig::new(cantus_ui::welcome_project());
    r.idle(3);
    r
}

/// Every popup shown now (the menus), as one rect.
fn menu_rect(r: &Rig) -> Rect {
    let layers = r.ctx.memory(|m| m.areas().visible_layer_ids());
    layers
        .into_iter()
        .filter(|l| l.order == egui::Order::Foreground)
        .filter_map(|l| r.ctx.memory(|m| m.area_rect(l.id)))
        .filter(|rect| rect.width() > 40.0 && rect.height() > 40.0)
        .fold(Rect::NOTHING, |a, b| a.union(b))
}

#[test]
fn the_browser_s_grooves_tab_opens_the_panel_beside_it() {
    let mut r = rig();
    if !r.app.workspace.contains(Pane::Browser) {
        r.app.toggle_pane(Pane::Browser);
        r.idle(3);
    }
    assert!(!r.app.workspace.contains(Pane::Grooves));
    let browser = r.leaf_of(Pane::Browser).expect("the browser is open");
    let tab = r.must_in("Grooves", browser);
    r.click(tab.center());
    r.idle(3);
    assert!(r.app.workspace.contains(Pane::Grooves), "the panel opened");
    assert_eq!(
        r.leaf_of(Pane::Grooves),
        r.leaf_of(Pane::Browser),
        "a tab beside the browser, in its leaf"
    );
}

#[test]
fn view_panels_grooves_opens_and_closes_the_panel() {
    let mut r = rig();
    let had = r.app.workspace.contains(Pane::Grooves);
    for round in 0..2 {
        let view = r.must("View");
        r.click(view.center());
        r.idle(3);
        let menu = menu_rect(&r);
        let panels = r.must_in("Panels", menu);
        r.click(panels.center());
        r.idle(3);
        // The page in the same place: a way back, the areas past the main ones, the browsers.
        let page = menu_rect(&r);
        for word in ["‹ Back", "Routing", "Session", "Clip browser", "Grooves"] {
            r.must_in(word, page);
        }
        let row = r.must_in("Grooves", page);
        r.click(row.center());
        r.idle(3);
        assert_eq!(
            r.app.workspace.contains(Pane::Grooves),
            had == (round == 1),
            "round {round}: the panel switched"
        );
        assert_eq!(menu_rect(&r), Rect::NOTHING, "the menu closed");
    }
}

#[test]
fn back_returns_to_the_view_menu_s_first_page_and_a_new_menu_opens_on_it() {
    let mut r = rig();
    let view = r.must("View");
    r.click(view.center());
    r.idle(3);
    let panels = r.must_in("Panels", menu_rect(&r));
    r.click(panels.center());
    r.idle(3);
    let back = r.must_in("‹ Back", menu_rect(&r));
    r.click(back.center());
    r.idle(3);
    r.must_in("History", menu_rect(&r));
    // Closed on the page, opened again: the first page.
    let panels = r.must_in("Panels", menu_rect(&r));
    r.click(panels.center());
    r.idle(3);
    r.key(egui::Key::Escape, egui::Modifiers::NONE);
    r.idle(2);
    let view = r.must("View");
    r.click(view.center());
    r.idle(3);
    r.must_in("History", menu_rect(&r));
}

/// Review r46 C1: a groove let go of over a drum track's lanes (here its automation lanes,
/// opened) lands on that track — not on a new one; under every lane, a new track's ghost
/// starts below the last lane.
#[test]
fn a_groove_dropped_on_a_drum_track_s_lane_lands_on_that_track() {
    use cantus_ui::views::grooves::{landing, Landing};
    let mut p = cantus_ui::welcome_project();
    let mut drums = p.make_track("Drums");
    drums.instrument = cantus_ui::grooves::tympanum_spec();
    drums.automation_open = true;
    let id = drums.id;
    // One automation lane: the track's level.
    let mut level = p.make_clip("Level", cantus_core::Ticks::ZERO, cantus_core::Ticks(3840));
    level.automation = Some(cantus_core::Automation::new(
        cantus_core::AutoTarget::TrackGain(id),
        Vec::new(),
    ));
    drums.clips.push(level);
    p.tracks.push(drums);
    let mut r = Rig::new(p);
    if !r.app.workspace.contains(Pane::Arrangement) {
        r.app.toggle_pane(Pane::Arrangement);
    }
    r.idle(3);
    let g = r.app.groove("rock/verse-a").expect("rock/verse-a");
    let geo = r
        .app
        .arrangement
        .geometry()
        .expect("the arrangement is drawn");
    let i = r
        .app
        .project()
        .tracks
        .iter()
        .position(|t| t.id == id)
        .unwrap();
    let row = geo.rows[i];
    assert!(row.auto > 0.0, "the automation lanes are open: {row:?}");
    let x = geo.left + 40.0;
    for y in [
        row.top + row.height * 0.5,
        row.top + row.height + row.auto * 0.5,
        row.top + row.height + row.auto - 1.0,
    ] {
        match landing(&r.app, egui::pos2(x, y), &g) {
            Some(Landing::Track(t, ..)) => assert_eq!(t, id, "y {y}"),
            other => panic!("y {y}: {other:?}"),
        }
    }
    let below = geo.bottom() + 20.0;
    match landing(&r.app, egui::pos2(x, below), &g) {
        Some(Landing::NewTrack(_, ghost)) => {
            assert!(
                ghost.top() >= geo.bottom(),
                "{ghost:?} under {}",
                geo.bottom()
            )
        }
        other => panic!("{other:?}"),
    }
}

/// Review r46 A2: in the whole window, Esc stops a groove heard, and so does closing the
/// panel (it never loops on with no stop in sight).
#[test]
fn esc_and_closing_the_panel_stop_the_preview() {
    let mut r = rig();
    if !r.app.workspace.contains(Pane::Grooves) {
        r.app.toggle_pane(Pane::Grooves);
    }
    r.idle(3);
    let g = r.app.groove("rock/verse-a").expect("rock/verse-a");
    r.app.preview_groove(&g, None);
    r.idle(2);
    assert!(r.app.grooves.preview.playing.is_some());
    r.key(egui::Key::Escape, egui::Modifiers::NONE);
    r.idle(2);
    assert!(r.app.grooves.preview.playing.is_none(), "Esc");
    r.app.preview_groove(&g, None);
    r.idle(2);
    assert!(r.app.grooves.preview.playing.is_some());
    r.app.toggle_pane(Pane::Grooves);
    r.idle(3);
    assert!(!r.app.workspace.contains(Pane::Grooves));
    assert!(r.app.grooves.preview.playing.is_none(), "the panel closed");
}

/// Review r46 C3: in the minimal top bar (a narrower window), View is a submenu of the ≡
/// key: «Panels ▸» turns the page in place there too, its Grooves row toggles the panel and
/// closes the menu, and View opens again on its first page.
#[test]
fn view_panels_works_from_the_menu_key_of_the_minimal_bar() {
    let mut r = rig();
    r.size = egui::vec2(880.0, 900.0);
    r.idle(4);
    let had = r.app.workspace.contains(Pane::Grooves);
    let key = r
        .ctx
        .read_response(egui::Id::new("toolbar-menus-all"))
        .expect("the ≡ key of the minimal bar")
        .rect;
    for round in 0..2 {
        r.click(key.center());
        r.idle(3);
        let view = r.must_in("View", menu_rect(&r));
        r.click(view.center());
        r.idle(3);
        // A fresh View opens on its first page, every time.
        r.must_in("History", menu_rect(&r));
        let panels = r.must_in("Panels", menu_rect(&r));
        r.click(panels.center());
        r.idle(3);
        let page = menu_rect(&r);
        assert!(page != Rect::NOTHING, "round {round}: the menu stays open");
        r.must_in("‹ Back", page);
        let row = r.must_in("Grooves", page);
        r.click(row.center());
        r.idle(3);
        assert_eq!(
            r.app.workspace.contains(Pane::Grooves),
            had == (round == 1),
            "round {round}: the panel switched"
        );
        assert_eq!(
            menu_rect(&r),
            Rect::NOTHING,
            "round {round}: the menu closed"
        );
    }
    // Left on its Panels page by a click outside: the next View opens on page one.
    r.click(key.center());
    r.idle(3);
    let view = r.must_in("View", menu_rect(&r));
    r.click(view.center());
    r.idle(3);
    let panels = r.must_in("Panels", menu_rect(&r));
    r.click(panels.center());
    r.idle(3);
    r.click(egui::pos2(600.0, 700.0));
    r.idle(3);
    r.click(key.center());
    r.idle(3);
    let view = r.must_in("View", menu_rect(&r));
    r.click(view.center());
    r.idle(3);
    r.must_in("History", menu_rect(&r));
}
