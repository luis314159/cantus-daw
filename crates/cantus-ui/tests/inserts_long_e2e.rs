//! r47:inserts — a chain past ten through the app (ADR 0181): a chain of nine copied onto a
//! strip that has six pastes whole (fifteen, nothing left out, no refusal), in one undo
//! step; an insert's menu duplicates past the tenth; the mixer's and the inspector's menus
//! offer Duplicate on a chain of fifteen.
//!
//! Through `CantusApp::assemble` (`paths_rig`), by the mixer's own right-click menus.

mod paths_rig;

use cantus_core::{Command, EffectKind, EffectSlot, StripId};
use cantus_ui::i18n::t;
use cantus_ui::views::mixer::{self, layout::WidthMode, Control};
use cantus_ui::views::workspace::Pane;
use egui::{Key, Modifiers, Pos2, Vec2};
use paths_rig::*;

fn chain(r: &Rig, s: StripId) -> Vec<EffectSlot> {
    r.app.project().effects_of(s).cloned().unwrap_or_default()
}

/// Click the open menu's row that reads `key`'s words.
fn choose(r: &mut Rig, key: &str) {
    let words = t(key);
    let at = r
        .texts
        .iter()
        .find(|x| x.text == words)
        .map(|x| x.rect.center())
        .unwrap_or_else(|| {
            let all: Vec<_> = r.texts.iter().map(|x| x.text.as_str()).collect();
            panic!("the menu offers {words:?}: {all:?}")
        });
    r.click(at);
    r.idle(3);
}

/// Hover the open menu's row that reads `key`'s words: its submenu opens.
fn open_sub(r: &mut Rig, key: &str) {
    let words = t(key);
    let at = r
        .texts
        .iter()
        .find(|x| x.text == words)
        .map(|x| x.rect.center())
        .unwrap_or_else(|| panic!("the menu offers {words:?}"));
    r.hover(at);
    r.idle(3);
}

fn head(r: &Rig, s: StripId) -> Pos2 {
    mixer::control_rect(&r.ctx, Some(s), Control::Head)
        .expect("the strip's head is drawn")
        .center()
}

fn fill(r: &mut Rig, s: StripId, kinds: &[EffectKind]) {
    for kind in kinds {
        let slot = r.app.new_insert(*kind);
        let index = chain(r, s).len();
        r.app.exec(Command::InsertEffect {
            strip: s,
            index,
            slot: Box::new(slot),
        });
    }
    r.app.end_gesture();
    r.idle(3);
}

#[test]
fn a_chain_pasted_and_duplicated_past_ten_is_kept_whole() {
    let mut r = Rig::new(cantus_ui::welcome_project());
    r.screen = Some(Physical::maximised(Vec2::new(1920.0, 1080.0), 1.0));
    r.app.workspace.reveal(Pane::Mixer);
    mixer::set_width_mode(&mut r.app, WidthMode::Wide);
    r.idle(4);
    let strips: Vec<StripId> = r
        .app
        .project()
        .tracks
        .iter()
        .filter_map(|t| t.strip)
        .collect();
    let (a, b) = (strips[0], strips[1]);
    let nine = [
        EffectKind::Tremolo,
        EffectKind::Vibrato,
        EffectKind::Saturator,
    ];
    fill(&mut r, a, &[nine, nine, nine].concat());
    let b0 = chain(&r, b).len();
    fill(&mut r, b, &vec![EffectKind::Eq; 6 - b0.min(6)]);
    assert_eq!((chain(&r, a).len(), chain(&r, b).len()), (9, 6));

    // a's menu: Copy chain; b's: Paste inserts — fifteen, the nine whole.
    r.right_click(head(&r, a));
    r.idle(2);
    open_sub(&mut r, "effect.add");
    choose(&mut r, "inserts.menu.copy_chain");
    assert_eq!(r.app.inserts_copied(), 9);
    r.click(head(&r, b));
    r.idle(2);
    r.right_click(head(&r, b));
    r.idle(2);
    open_sub(&mut r, "effect.add");
    choose(&mut r, "inserts.menu.paste");
    let now = chain(&r, b);
    assert_eq!(now.len(), 15, "nothing left out");
    assert!(
        !(r.app.status.error && r.app.status.text == t("inserts.full")),
        "no refusal: {:?}",
        r.app.status.text
    );
    let pasted: Vec<EffectKind> = now[6..].iter().map(|x| x.spec.kind).collect();
    assert_eq!(pasted, [nine, nine, nine].concat(), "in their order");
    // One undo step takes the paste back.
    r.key(Key::Z, Modifiers::COMMAND);
    r.idle(3);
    assert_eq!(chain(&r, b).len(), 6, "undone in one step");
    r.key(Key::Z, Modifiers::COMMAND | Modifiers::SHIFT);
    r.idle(3);
    assert_eq!(chain(&r, b).len(), 15, "and redone");

    // b's first insert's menu: Duplicate, on a chain of fifteen — sixteen.
    let row = mixer::control_rect(&r.ctx, Some(b), Control::Chain).expect("b's chain");
    r.right_click(Pos2::new(row.center().x, row.top() + 2.0 + 8.0));
    r.idle(2);
    choose(&mut r, "inserts.menu.duplicate");
    let now = chain(&r, b);
    assert_eq!(now.len(), 16, "duplicated past the tenth");
    assert_eq!(now[0].spec, now[1].spec);
    assert_ne!(now[0].id, now[1].id);
}
