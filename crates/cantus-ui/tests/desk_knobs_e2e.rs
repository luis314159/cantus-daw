//! Round 43, `polish`: the mixer's knobs are a setting (the owner: "hazlo configurable, pon
//! grafito con luz por default"). Through `CantusApp::assemble`: Settings ▸ Appearance ▸
//! *Mixer knobs* is clicked the way a user does, to each design; the mixer's pan knob is
//! drawn differently for each (pixel evidence); the sphere (`Flat`) is the default since
//! 2026-11-30 (the owner: "plata + calma + esfera"); after a restart
//! over the same folder (`Rig::in_dir`) the choice is still there.

mod paths_rig;

use cantus_ui::kit::knob_slate::{self, DeskKnob};
use cantus_ui::views::mixer::{self, Control};
use cantus_ui::views::workspace::Pane;
use cantus_ui::views::workspace_settings::{self, SettingsPage};
use egui::Rect;
use paths_rig::*;

/// Settings ▸ Appearance ▸ Mixer knobs, the tile of `d` clicked; Settings closed again. Since
/// round 45 (`looks`, ADR 0177 §7) each design is a picture named under it, its hint the row
/// and its name, where a segmented row of names was.
fn choose(r: &mut Rig, d: DeskKnob) {
    workspace_settings::open(&mut r.app, SettingsPage::Appearance);
    r.idle(3);
    let label = cantus_ui::i18n::t("look.knob");
    let want = format!("{label} — {}", cantus_ui::i18n::t(d.name_key()));
    let mut tile = None;
    for _ in 0..160 {
        let window = r
            .ctx
            .memory(|m| m.area_rect(egui::Id::new("cantus-settings")))
            .expect("Settings is open");
        if let Some(at) = r
            .texts
            .iter()
            .rev()
            .find(|t| t.text.trim() == label && t.seen == t.rect && window.contains_rect(t.rect))
            .map(|t| t.rect)
        {
            // The row's tiles, wrapped under one another as the page's width asks.
            let row = Rect::from_min_max(
                egui::pos2(at.right(), at.top() - 6.0),
                egui::pos2(window.right(), window.bottom()),
            );
            for w in r.widgets_in(row) {
                if w.left() > at.right()
                    && window.contains(w.center())
                    && r.hint_at(w.center()).as_deref() == Some(want.as_str())
                {
                    tile = Some(w);
                    break;
                }
            }
            if tile.is_some() {
                break;
            }
        }
        r.wheel(window.center() + egui::vec2(120.0, 0.0), -3.0, NONE);
    }
    let tile = tile.expect("the Mixer knobs tiles are on Settings ▸ Appearance");
    r.click(tile.center());
    assert_eq!(r.app.appearance.knob, d, "the click chose {d:?}");
    assert_eq!(knob_slate::desk(), d, "applied at once");
    r.key(egui::Key::Escape, NONE);
    r.idle(3);
    assert!(!r.app.show_settings, "Settings closed");
}

/// The pixels of the first strip's pan knob, the mixer shown.
fn pan_pixels(r: &mut Rig) -> Vec<[u8; 4]> {
    r.app.workspace.reveal(Pane::Mixer);
    r.idle(3);
    let s = r.app.project().tracks[0].strip.expect("a strip");
    let k: Rect = mixer::control_rect(&r.ctx, Some(s), Control::Pan).expect("the pan knob");
    let c = r.canvas();
    let ppp = r.ctx.pixels_per_point();
    let mut px = Vec::new();
    let mut y = k.top();
    while y < k.bottom() {
        let mut x = k.left();
        while x < k.right() {
            px.push(c.pixel((x * ppp) as usize, (y * ppp) as usize));
            x += 1.0;
        }
        y += 1.0;
    }
    px
}

#[test]
fn the_mixer_knobs_choice_draws_each_design_and_is_kept() {
    let tmp = tempfile::tempdir().unwrap();
    let mut r = Rig::in_dir(tmp.path(), Some(cantus_ui::welcome_project()));
    r.idle(4);
    assert_eq!(
        r.app.appearance.knob,
        DeskKnob::Flat,
        "the sphere by default"
    );
    let mut seen: Vec<(DeskKnob, Vec<[u8; 4]>)> = Vec::new();
    for d in DeskKnob::ALL {
        choose(&mut r, d);
        let px = pan_pixels(&mut r);
        r.shot(&format!("desk-knob-{d:?}"));
        seen.push((d, px));
    }
    for i in 0..seen.len() {
        for j in i + 1..seen.len() {
            let differ = seen[i]
                .1
                .iter()
                .zip(&seen[j].1)
                .filter(|(a, b)| a != b)
                .count();
            assert!(
                differ > 20,
                "the pan knob looks the same as {:?} and as {:?} ({differ} pixels differ)",
                seen[i].0,
                seen[j].0
            );
        }
    }
    // Console chosen, then a restart over the same folder: still Console.
    choose(&mut r, DeskKnob::Console);
    r.close_window();
    drop(r);
    let again = Rig::in_dir(tmp.path(), Some(cantus_ui::welcome_project()));
    assert_eq!(again.app.appearance.knob, DeskKnob::Console, "kept");
    assert_eq!(knob_slate::desk(), DeskKnob::Console, "applied at start");
}
