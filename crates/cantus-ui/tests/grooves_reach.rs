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
