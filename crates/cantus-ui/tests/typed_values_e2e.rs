//! Round 43, `polish` (the second sweep's first usability finding): an exact value can be
//! typed into any knob of the kit, not only into Cantus's own effects. A Ctrl+click on an
//! instrument's macro knob opens a field over its readout; "35" and Enter set it to 35 %
//! (`kit::typed_value` maps the number back through the knob's own readout); Esc leaves it
//! as it was.
//!
//! Through `CantusApp::assemble` (`paths_rig`), as a user does it.

mod paths_rig;

use cantus_core::{InstrumentKind, InstrumentSpec};
use egui::{Key, Modifiers, Pos2, Vec2};
use paths_rig::*;

/// The first macro's value on `track`'s instrument.
fn macro_one(r: &Rig, track: cantus_core::TrackId) -> f32 {
    match &r.app.project().track(track).expect("the track").instrument {
        InstrumentSpec::Native(spec) => spec.get(cantus_core::inst::modulation::MACRO_KEYS[0]),
        other => panic!("not a native instrument: {other:?}"),
    }
}

/// The first macro's knob, by its name painted beside it (the name stands 6 points right of
/// the knob's edge, its foot at the knob's centre line).
fn knob_of(r: &Rig, name: &str) -> Pos2 {
    let label = r
        .texts
        .iter()
        .find(|t| t.text == name)
        .unwrap_or_else(|| panic!("{name:?} is painted"));
    let d = cantus_ui::kit::knob::KnobSize::L.diameter();
    Pos2::new(label.rect.left() - 6.0 - d * 0.5, label.rect.bottom() + 1.0)
}

#[test]
fn a_ctrl_click_types_an_exact_value_into_an_instruments_knob() {
    let mut r = Rig::new(cantus_ui::welcome_project());
    r.screen = Some(Physical::maximised(Vec2::new(1920.0, 1080.0), 1.0));
    r.idle(4);
    let track = r.app.project().tracks[0].id;
    r.app.selected_track = Some(track);
    r.app.demo_instrument(InstrumentKind::Analog);
    r.idle(8);
    let before = macro_one(&r, track);
    let name = r
        .texts
        .iter()
        .find(|t| t.text == "BRIGHTNESS" || t.text == "MACRO 1")
        .map(|t| t.text.clone())
        .expect("the first macro's name is painted");
    let at = knob_of(&r, &name);

    // Ctrl+click: the field opens over the readout; "35" and Enter.
    r.mods = Modifiers::COMMAND;
    r.click(at);
    r.mods = Modifiers::NONE;
    r.idle(2);
    r.type_text("35");
    r.key(Key::Enter, Modifiers::NONE);
    r.idle(3);
    let typed = macro_one(&r, track);
    assert!(
        (typed - 0.35).abs() < 0.006,
        "35 typed into the macro set {typed} (it was {before})"
    );
    assert!(
        r.texts.iter().any(|t| t.text == "35 %" || t.text == "35%"),
        "its readout says 35 %"
    );

    // Esc leaves the value as it was.
    r.mods = Modifiers::COMMAND;
    r.click(at);
    r.mods = Modifiers::NONE;
    r.idle(2);
    r.type_text("80");
    r.key(Key::Escape, Modifiers::NONE);
    r.idle(3);
    assert!(
        (macro_one(&r, track) - typed).abs() < 1e-6,
        "Esc changed nothing"
    );

    // It is one undo step: Ctrl+Z gives the value back.
    r.key(Key::Z, Modifiers::COMMAND);
    r.idle(3);
    assert!(
        (macro_one(&r, track) - before).abs() < 1e-6,
        "undone: {} for {before}",
        macro_one(&r, track)
    );
}
