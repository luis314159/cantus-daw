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
        // r51:faces5 — the chain face sets its macro's name as the board does, not in capitals.
        .find(|t| t.text == "BRIGHTNESS" || t.text == "MACRO 1" || t.text == "Brightness")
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
        // r51:faces5 — the chain face keeps the number and its unit together (a no-break space).
        r.texts
            .iter()
            .any(|t| t.text == "35 %" || t.text == "35%" || t.text == "35\u{a0}%"),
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

/// The strip of the welcome project's first track, its pan and its level.
fn first_strip(r: &Rig) -> cantus_core::StripId {
    r.app.project().tracks[0]
        .strip
        .expect("the first track has a strip")
}

fn strip_of(r: &Rig, s: cantus_core::StripId) -> (f32, f32, f32) {
    let st = r.app.project().strip(s).expect("the strip");
    (st.pan, st.gain_db, st.width)
}

/// A Ctrl+click on a desk control, then words typed and a key.
fn type_into(r: &mut Rig, at: Pos2, words: &str, key: Key) {
    r.mods = Modifiers::COMMAND;
    r.click(at);
    r.mods = Modifiers::NONE;
    r.idle(2);
    r.type_text(words);
    r.key(key, Modifiers::NONE);
    r.idle(3);
}

#[test]
fn a_ctrl_click_types_a_strips_pan_and_level_in_the_mixer() {
    use cantus_ui::views::mixer::{self, Control};
    use cantus_ui::views::workspace::Pane;
    let mut r = Rig::new(cantus_ui::welcome_project());
    r.screen = Some(Physical::maximised(Vec2::new(1920.0, 1080.0), 1.0));
    r.app.workspace.reveal(Pane::Mixer);
    r.idle(6);
    let s = first_strip(&r);
    let before = strip_of(&r, s);
    let pan = mixer::control_rect(&r.ctx, Some(s), Control::Pan)
        .expect("the strip's pan knob is drawn")
        .center();

    // "L30": thirty per cent to the left, as the knob's own readout writes it.
    type_into(&mut r, pan, "L30", Key::Enter);
    let (p, _, _) = strip_of(&r, s);
    assert!((p + 0.30).abs() < 1e-4, "L30 set the pan to {p}");
    // A bare number is to the right; a minus to the left.
    type_into(&mut r, pan, "15", Key::Enter);
    let (p, _, _) = strip_of(&r, s);
    assert!((p - 0.15).abs() < 1e-4, "15 set the pan to {p}");
    // Esc changes nothing (the field, open, is pictured for a look).
    r.mods = Modifiers::COMMAND;
    r.click(pan);
    r.mods = Modifiers::NONE;
    r.idle(2);
    r.type_text("R90");
    r.idle(1);
    r.shot("typed-pan");
    r.key(Key::Escape, Modifiers::NONE);
    r.idle(3);
    assert!(
        (strip_of(&r, s).0 - 0.15).abs() < 1e-4,
        "Esc changed nothing"
    );

    // The fader: "-6" is six decibels down, the typographer's minus and the unit allowed.
    let fader =
        mixer::control_rect(&r.ctx, Some(s), Control::Fader).expect("the strip's fader is drawn");
    let cap = fader.center();
    type_into(&mut r, cap, "-6", Key::Enter);
    let (_, g, _) = strip_of(&r, s);
    assert!((g + 6.0).abs() < 1e-4, "-6 set the level to {g} dB");
    r.mods = Modifiers::COMMAND;
    r.click(cap);
    r.mods = Modifiers::NONE;
    r.idle(2);
    r.shot("typed-fader");
    r.type_text("\u{2212}12.5 dB");
    r.key(Key::Enter, Modifiers::NONE);
    r.idle(3);
    let (_, g, _) = strip_of(&r, s);
    assert!((g + 12.5).abs() < 1e-4, "−12.5 dB set the level to {g} dB");
    // A Ctrl+click types; it does not jump the cap to where it was clicked.
    r.mods = Modifiers::COMMAND;
    r.click(Pos2::new(fader.center().x, fader.top() + 4.0));
    r.mods = Modifiers::NONE;
    r.idle(2);
    r.key(Key::Escape, Modifiers::NONE);
    r.idle(2);
    assert!(
        (strip_of(&r, s).1 + 12.5).abs() < 1e-4,
        "a Ctrl+click on the groove moved nothing"
    );

    // The width, where the desk shows it.
    if let Some(w) = mixer::control_rect(&r.ctx, Some(s), Control::Width) {
        type_into(&mut r, w.center(), "150", Key::Enter);
        let (_, _, wd) = strip_of(&r, s);
        assert!((wd - 1.5).abs() < 1e-4, "150 set the width to {wd}");
        r.key(Key::Z, Modifiers::COMMAND);
        r.idle(3);
    }

    // Each typed value is one undo step.
    for _ in 0..4 {
        r.key(Key::Z, Modifiers::COMMAND);
        r.idle(3);
    }
    let after = strip_of(&r, s);
    assert!(
        (after.0 - before.0).abs() < 1e-6 && (after.1 - before.1).abs() < 1e-6,
        "undone: {after:?} for {before:?}"
    );
}

#[test]
fn a_ctrl_click_on_a_send_knob_types_its_level_and_on_its_name_still_goes_to_the_return() {
    use cantus_ui::views::mixer::{self, layout::WidthMode};
    use cantus_ui::views::workspace::Pane;
    let mut r = Rig::new(cantus_ui::welcome_project());
    r.screen = Some(Physical::maximised(Vec2::new(1920.0, 1080.0), 1.0));
    r.app.workspace.reveal(Pane::Mixer);
    mixer::set_width_mode(&mut r.app, WidthMode::Wide);
    r.idle(4);
    let s = first_strip(&r);
    let aux = r.app.project().strips[8].id;
    r.app.set_strip_send(s, cantus_core::Send::new(aux));
    r.app.end_gesture();
    r.idle(6);
    let level = |r: &Rig| r.app.project().strip(s).unwrap().sends[0].level;
    let row = mixer::send_row_rect(&r.ctx, s, 0).expect("the send's row is drawn");
    // The knob sits at the row's right (Wide: its radius 5.5, a point and 2 of margin in).
    let knob = Pos2::new(row.right() - 9.5, row.center().y);
    let chosen = r.app.strip_selection();
    type_into(&mut r, knob, "-6", Key::Enter);
    let want = cantus_core::db_to_linear(-6.0);
    assert!(
        (level(&r) - want).abs() < 1e-4,
        "-6 set the send to {} for {want}",
        level(&r)
    );
    assert_eq!(
        r.app.strip_selection(),
        chosen,
        "typing did not go to the return"
    );
    // Silence by word; over unity is unity.
    type_into(&mut r, knob, "-inf", Key::Enter);
    assert_eq!(level(&r), 0.0, "-inf silences the send");
    type_into(&mut r, knob, "+3", Key::Enter);
    assert_eq!(level(&r), 1.0, "a send stops at 0 dB");
    // Ctrl+click on the name: the return, as before.
    r.mods = Modifiers::COMMAND;
    r.click(Pos2::new(row.left() + 8.0, row.center().y));
    r.mods = Modifiers::NONE;
    r.idle(2);
    assert_eq!(
        r.app.strip_selection(),
        vec![aux],
        "the name still goes to the return"
    );
    // Three typed values, three undo steps.
    for _ in 0..3 {
        r.key(Key::Z, Modifiers::COMMAND);
        r.idle(3);
    }
    assert_eq!(level(&r), 1.0, "undone to the send's first level");
}

/// The value painted on the row of the inspector whose label is `label` (either the long or
/// the short words): the text right of it on the same line.
fn value_of_row(r: &Rig, labels: &[&str]) -> Pos2 {
    let label = r
        .texts
        .iter()
        .find(|t| labels.iter().any(|l| t.text == *l))
        .unwrap_or_else(|| {
            let all: Vec<_> = r.texts.iter().map(|t| t.text.as_str()).collect();
            panic!("{labels:?} is painted; texts: {all:?}")
        });
    let y = label.rect.center().y;
    let value = r
        .texts
        .iter()
        .filter(|t| t.rect.left() > label.rect.right() && (t.rect.center().y - y).abs() < 4.0)
        .max_by(|a, b| a.rect.right().total_cmp(&b.rect.right()))
        .expect("a value beside the label");
    value.rect.center()
}

#[test]
fn the_inspectors_value_rows_take_a_typed_value_by_ctrl_click_and_by_their_menu() {
    let mut r = Rig::new(cantus_ui::welcome_project());
    r.screen = Some(Physical::maximised(Vec2::new(1920.0, 1080.0), 1.0));
    r.idle(4);
    let track = r.app.project().tracks[0].id;
    r.app.selected_track = Some(track);
    r.idle(6);
    let gain = |r: &Rig| r.app.project().track(track).unwrap().gain_db;
    let pan = |r: &Rig| r.app.project().track(track).unwrap().pan;
    let (g0, p0) = (gain(&r), pan(&r));
    let level_words = [
        cantus_ui::i18n::t("inspector.track_level"),
        cantus_ui::i18n::t("inspector.track_level.short"),
    ];
    let pan_words = [
        cantus_ui::i18n::t("inspector.track_pan"),
        cantus_ui::i18n::t("inspector.track_pan.short"),
    ];
    let lw: Vec<&str> = level_words.iter().map(|s| s.as_ref()).collect();
    let pw: Vec<&str> = pan_words.iter().map(|s| s.as_ref()).collect();

    // Ctrl+click on the level: "-9.5", Enter.
    let at = value_of_row(&r, &lw);
    r.mods = Modifiers::COMMAND;
    r.click(at);
    r.mods = Modifiers::NONE;
    r.idle(2);
    r.shot("typed-inspector-level");
    r.type_text("-9.5");
    r.key(Key::Enter, Modifiers::NONE);
    r.idle(3);
    assert!(
        (gain(&r) + 9.5).abs() < 0.05,
        "-9.5 set the level to {} (it was {g0})",
        gain(&r)
    );

    // The pan by its menu: right-click, *Type a value…*, "L25".
    let at = value_of_row(&r, &pw);
    r.right_click(at);
    r.idle(2);
    let item = r
        .texts
        .iter()
        .find(|t| t.text == cantus_ui::i18n::t("auto.param.type"))
        .map(|t| t.rect.center())
        .expect("the menu offers Type a value…");
    r.click(item);
    r.idle(3);
    r.type_text("L25");
    r.key(Key::Enter, Modifiers::NONE);
    r.idle(3);
    assert!(
        (pan(&r) + 0.25).abs() < 1e-4,
        "L25 set the pan to {}",
        pan(&r)
    );

    // Esc leaves it.
    let at = value_of_row(&r, &pw);
    r.mods = Modifiers::COMMAND;
    r.click(at);
    r.mods = Modifiers::NONE;
    r.idle(2);
    r.type_text("R90");
    r.key(Key::Escape, Modifiers::NONE);
    r.idle(3);
    assert!((pan(&r) + 0.25).abs() < 1e-4, "Esc changed nothing");

    // Two typed values, two undo steps.
    for _ in 0..2 {
        r.key(Key::Z, Modifiers::COMMAND);
        r.idle(3);
    }
    assert!(
        (gain(&r) - g0).abs() < 1e-6 && (pan(&r) - p0).abs() < 1e-6,
        "undone: {} dB, pan {}",
        gain(&r),
        pan(&r)
    );
}
