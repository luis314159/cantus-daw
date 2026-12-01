//! Round 43, `polish` (the second sweep): no way to copy an insert, a chain or a strip's
//! effects to another strip. Now a strip's menu copies its chain and pastes what was copied
//! on every selected strip (one undo step), and an insert's menu duplicates it, copies it
//! or pastes after the chain.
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

fn kinds(r: &Rig, s: StripId) -> Vec<EffectKind> {
    chain(r, s).iter().map(|x| x.spec.kind).collect()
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

/// Hover the open menu's row that reads `key`'s words: its submenu opens, as a user's.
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

#[test]
fn a_chain_copied_from_one_strip_pastes_on_every_selected_strip_in_one_step() {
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
    let (a, b, c) = (strips[0], strips[1], strips[2]);
    // Strip a's chain: two inserts, one of them bypassed at a set dry/wet.
    for (i, kind) in [EffectKind::Tremolo, EffectKind::Vibrato]
        .into_iter()
        .enumerate()
    {
        let mut slot = r.app.new_insert(kind);
        if i == 1 {
            slot.bypass = true;
            slot.mix = 0.4;
        }
        r.app.exec(Command::InsertEffect {
            strip: a,
            index: i,
            slot: Box::new(slot),
        });
    }
    r.app.end_gesture();
    r.idle(4);
    let source = chain(&r, a);
    let (b0, c0) = (kinds(&r, b), kinds(&r, c));

    // Strip a's menu: Copy chain.
    r.right_click(head(&r, a));
    r.idle(2);
    open_sub(&mut r, "effect.add");
    choose(&mut r, "inserts.menu.copy_chain");
    assert_eq!(r.app.inserts_copied(), 2, "the chain is copied");

    // b and c selected (a click, a Ctrl+click), then b's menu: Paste inserts.
    r.click(head(&r, b));
    r.mods = Modifiers::COMMAND;
    r.click(head(&r, c));
    r.mods = Modifiers::NONE;
    r.idle(2);
    assert_eq!(r.app.strip_selection(), vec![b, c], "both selected");
    r.right_click(head(&r, b));
    r.idle(2);
    open_sub(&mut r, "effect.add");
    choose(&mut r, "inserts.menu.paste");
    for (s, was) in [(b, &b0), (c, &c0)] {
        let now = chain(&r, s);
        assert_eq!(
            now.len(),
            was.len() + 2,
            "{s:?}: the chain pasted at its end"
        );
        let pasted = &now[was.len()..];
        for (p, src) in pasted.iter().zip(&source) {
            assert_eq!(p.spec, src.spec, "the settings travel");
            assert_eq!(
                (p.bypass, p.mix),
                (src.bypass, src.mix),
                "bypass and dry/wet too"
            );
            assert!(
                source.iter().all(|x| x.id != p.id),
                "a pasted insert has an id of its own"
            );
        }
    }
    // One undo step takes both pastes back.
    r.key(Key::Z, Modifiers::COMMAND);
    r.idle(3);
    assert_eq!((kinds(&r, b), kinds(&r, c)), (b0, c0), "undone in one step");

    // An insert's menu: Duplicate — a copy right after it.
    let row = mixer::control_rect(&r.ctx, Some(a), Control::Chain).expect("a's chain");
    r.right_click(Pos2::new(row.center().x, row.top() + 2.0 + 8.0));
    r.idle(2);
    choose(&mut r, "inserts.menu.duplicate");
    let now = chain(&r, a);
    assert_eq!(
        now.iter().map(|x| x.spec.kind).collect::<Vec<_>>(),
        vec![
            EffectKind::Tremolo,
            EffectKind::Tremolo,
            EffectKind::Vibrato
        ],
        "the first insert duplicated after itself"
    );
    assert_ne!(now[0].id, now[1].id);
}
