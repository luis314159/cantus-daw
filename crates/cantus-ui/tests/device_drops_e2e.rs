//! Round 43, `polish` (the second sweep): a device dragged out of the Devices panel landed
//! only on a track's header, though the panel said it could go on a mixer slot too. Now it
//! lands where it is let go: on a mixer strip's chain (at its end, or in an insert's place
//! on that insert's row), on an insert's tile in the inspector (in its place) or its *Add an
//! effect* row, an effect on a track's header (on the track's strip), and an instrument on
//! the empty lanes below the last track (a new track).
//!
//! Through `CantusApp::assemble` (`paths_rig`), dragged with the pointer as a user drags.

mod paths_rig;

use cantus_core::{EffectKind, StripId};
use cantus_ui::views::mixer::{self, layout::WidthMode, Control};
use cantus_ui::views::workspace::Pane;
use egui::{Pos2, Vec2};
use paths_rig::*;

/// The Devices panel's row for `key` (`cantus:<slug>`), scrolled into view if need be;
/// an effect's after a click on the panel's *Effects* key.
fn row(r: &mut Rig, pick: &dyn Fn(&str) -> bool) -> (String, Pos2) {
    let fx = cantus_ui::i18n::t("picker.panel.effects");
    let tab = r
        .texts
        .iter()
        .find(|t| t.text == fx)
        .map(|t| t.rect.center());
    let ins = cantus_ui::i18n::t("picker.panel.instruments");
    let other = r
        .texts
        .iter()
        .find(|t| t.text == ins)
        .map(|t| t.rect.center());
    let want_fx = !(pick("cantus:organum") || pick("cantus:unda"));
    if want_fx != r.app.picker_view.panel.effects {
        r.click(if want_fx {
            tab.expect("the panel's Effects key")
        } else {
            other.expect("the panel's Instruments key")
        });
        r.idle(2);
    }
    for _ in 0..40 {
        let rows = r.app.picker_view.panel.rows.clone();
        if let Some((k, rect)) = rows.iter().find(|(k, _)| pick(k)) {
            return (k.clone(), rect.center());
        }
        // Not laid out yet: scroll the list down a little.
        r.app.picker_view.panel.scroll += 120.0;
        r.idle(2);
    }
    let rows: Vec<_> = r
        .app
        .picker_view
        .panel
        .rows
        .iter()
        .map(|x| x.0.clone())
        .collect();
    panic!("no such row; rows: {rows:?}")
}

fn effects(r: &Rig, s: StripId) -> Vec<EffectKind> {
    r.app
        .project()
        .effects_of(s)
        .map(|e| e.iter().map(|x| x.spec.kind).collect())
        .unwrap_or_default()
}

fn rig() -> Rig {
    let mut r = Rig::new(cantus_ui::welcome_project());
    r.screen = Some(Physical::maximised(Vec2::new(1920.0, 1080.0), 1.0));
    r.app.show_pane(Pane::Devices);
    r.app.workspace.reveal(Pane::Mixer);
    mixer::set_width_mode(&mut r.app, WidthMode::Wide);
    r.idle(6);
    r
}

#[test]
fn an_effect_lands_on_a_strips_chain_and_takes_an_inserts_place_on_its_row() {
    let mut r = rig();
    let s = r.app.project().tracks[0].strip.expect("a strip");
    let before = effects(&r, s).len();
    let (_, eq) = row(&mut r, &|k| k == "cantus:tremor");
    let chain = mixer::control_rect(&r.ctx, Some(s), Control::Chain).expect("the chain is drawn");
    r.drag(eq, chain.center());
    r.idle(3);
    let after = effects(&r, s);
    assert_eq!(
        after.len(),
        before + 1,
        "dropped on the chain: one more insert"
    );
    let first = *after.last().unwrap();
    // A second effect let go on the first insert's row takes its place.
    let (_, comp) = row(&mut r, &|k| k == "cantus:vibrans");
    let chain = mixer::control_rect(&r.ctx, Some(s), Control::Chain).unwrap();
    let first_row = Pos2::new(chain.center().x, chain.top() + 2.0 + 8.0);
    r.drag(comp, first_row);
    r.idle(3);
    let now = effects(&r, s);
    assert_eq!(
        now.len(),
        before + 1,
        "on an insert's row: in its place, no more inserts"
    );
    assert_ne!(now[0], first, "the first insert was swapped: {now:?}");
}

#[test]
fn an_effect_lands_on_a_track_header_and_on_the_inspectors_rows() {
    let mut r = rig();
    let track = r.app.project().tracks[1].id;
    let s = r.app.project().tracks[1].strip.expect("a strip");
    let before = effects(&r, s).len();
    // On the track's header (its name, the leftmost of the words that say it: the clip and
    // the mixer's strip say it too): on the track's strip.
    let name = r.app.project().tracks[1].name.clone();
    let head = r
        .texts
        .iter()
        .filter(|t| t.text == name)
        .min_by(|a, b| a.rect.left().total_cmp(&b.rect.left()))
        .map(|t| t.rect.center())
        .expect("the header's name");
    let (_, eq) = row(&mut r, &|k| k == "cantus:tremor");
    r.drag(eq, head);
    r.idle(3);
    assert_eq!(
        effects(&r, s).len(),
        before + 1,
        "an effect on a header goes on its strip"
    );
    // On the inspector's *Add an effect*.
    r.app.select_track(track);
    r.idle(4);
    let add = cantus_ui::i18n::t("inspector.add_effect");
    let at = r
        .texts
        .iter()
        .find(|t| t.text == add)
        .map(|t| t.rect.center())
        .expect("the inspector's Add an effect");
    let (_, comp) = row(&mut r, &|k| k == "cantus:vibrans");
    r.drag(comp, at);
    r.idle(3);
    assert_eq!(
        effects(&r, s).len(),
        before + 2,
        "on Add an effect: one more"
    );
    // On an insert's tile: in its place.
    let kinds = effects(&r, s);
    let tile = r
        .texts
        .iter()
        .filter(|t| t.text.to_lowercase() == "tremor" && t.rect.left() > 1500.0)
        .map(|t| t.rect.center())
        .next()
        .expect("the inspector's Tremor tile");
    let (_, other) = row(&mut r, &|k| k == "cantus:anulus");
    r.drag(other, tile);
    r.idle(3);
    let now = effects(&r, s);
    assert_eq!(now.len(), kinds.len(), "on a tile: in its place");
    assert_ne!(now, kinds, "the tile's insert was swapped");

    // An instrument let go on a header's name (a widget of its own over the header): the
    // track's instrument (it was lost there).
    let was = r.app.project().tracks[1].instrument.clone();
    let name = r.app.project().tracks[1].name.clone();
    let head = r
        .texts
        .iter()
        .filter(|t| t.text == name)
        .min_by(|a, b| a.rect.left().total_cmp(&b.rect.left()))
        .map(|t| t.rect.center())
        .unwrap();
    let (_, unda) = row(&mut r, &|k| k == "cantus:unda");
    r.drag(unda, head);
    r.idle(3);
    assert_ne!(
        r.app.project().tracks[1].instrument,
        was,
        "the instrument on the header's name took the track"
    );
}

#[test]
fn an_instrument_let_go_below_the_last_track_makes_a_track() {
    let mut r = rig();
    let n = r.app.project().tracks.len();
    let hint = cantus_ui::i18n::t("arrange.drop_hint");
    let at = r
        .texts
        .iter()
        .find(|t| t.text == hint)
        .map(|t| t.rect.center())
        .expect("the empty lanes' hint");
    let (_, organ) = row(&mut r, &|k| k == "cantus:organum");
    r.drag(organ, at);
    r.idle(3);
    assert_eq!(r.app.project().tracks.len(), n + 1, "a new track");
}
