//! *Modulate…* on any parameter (ADR 0057, review 1): every native effect's editor and every
//! native instrument's editor, in each of its views, is opened headless with the kit's
//! probe on, and every parameter control it draws — knob, cell, the house cells of each
//! editor's own helpers — must offer modulation (its menu's *Modulate…*, a modulator's
//! handle dropped on it, the Alt-drag depth). A control drawn through a path that forgot
//! the wiring is named here.

mod support;
use cantus_core::*;
use cantus_ui::kit::automate::probe;
use cantus_ui::views::inst::View;
use cantus_ui::CantusApp;
use support::*;

/// The controls drawn that offered no modulation. (A number that is no parameter of
/// anything — a drum pad's field — says so to the kit, and the probe passes it by.)
fn unwired(drawn: Vec<(String, bool)>) -> Vec<String> {
    drawn
        .into_iter()
        .filter(|(_, m)| !m)
        .map(|(name, _)| name)
        .collect()
}

#[test]
fn every_native_effect_editor_offers_modulate_on_every_control() {
    let mut bad = Vec::new();
    for kind in EffectKind::ALL {
        // Fragor's five circuits are pedals of a board alone (round 41, ADR 0152): no
        // insert of their own to open, their knobs drawn on Tabula's board.
        if kind.fragor_circuit().is_some() {
            continue;
        }
        let mut a = app(cantus_ui::starter_project());
        let s0 = a.project().tracks[0].strip.unwrap();
        a.add_effect(s0, kind);
        let fx = a
            .project()
            .strip(s0)
            .unwrap()
            .effects
            .iter()
            .find(|e| e.spec.kind == kind)
            .unwrap()
            .id;
        if !kind.has_editor() {
            // Edited only in the inspector, under its insert's tile: those rows too.
            let track = a.project().tracks[0].id;
            a.select_track(track);
            a.inspector.show_insert_values(fx);
            probe::start();
            let text = paint(&ctx(), egui::vec2(360.0, 1800.0), 3, |ui| {
                cantus_ui::views::inspector::show(&mut a, ui)
            });
            let drawn = probe::take();
            // Its switches are there too (review of fix3: Delay's ping-pong was nowhere).
            for info in kind.params().iter().filter(|p| p.key != "mix" && p.stepped) {
                let label = cantus_ui::i18n::t(info.label_key);
                assert!(
                    text.contains(label.as_str()),
                    "{kind:?}: the inspector has no {} row: {text}",
                    info.key
                );
            }
            // Every continuous parameter but the mix (review 2: Reverb's pre-delay, its
            // fourth, had no row).
            for info in kind
                .params()
                .iter()
                .filter(|p| p.key != "mix" && !p.stepped)
            {
                assert!(
                    drawn.iter().any(|(n, m)| n == info.label_key && *m),
                    "{kind:?}: the inspector's {} row offers no Modulate…",
                    info.key
                );
            }
            continue;
        }
        // Each editor as its demo sets it up (bands made, parts split, a band chosen), so
        // every card it has is drawn.
        cantus_ui::views::fx::demo_setup(&mut a, s0, fx, kind);
        a.open_effect_editor(s0, fx);
        if kind == EffectKind::Eq && a.eq_editor.primary.is_none() {
            a.eq_editor.primary = Some(0);
        }
        probe::start();
        paint_editors(&mut a, egui::vec2(1600.0, 1000.0));
        let drawn = probe::take();
        assert!(!drawn.is_empty(), "{kind:?}: its editor drew no parameter");
        bad.extend(unwired(drawn).into_iter().map(|n| format!("{kind:?}: {n}")));
    }
    bad.dedup();
    assert!(bad.is_empty(), "controls without Modulate…: {bad:#?}");
}

/// Fragor's five circuits, edited on a board alone (round 41, ADR 0152): Tabula's window
/// with the five on its board draws their knobs, and each offers modulation.
#[test]
fn fragor_s_pedals_on_a_board_offer_modulate_on_every_control() {
    use cantus_ui::views::fx::host::DawHost;
    use cantus_ui::views::fx::tabula_edit;
    let mut a = app(cantus_ui::starter_project());
    let s0 = a.project().tracks[0].strip.unwrap();
    a.add_effect(s0, EffectKind::Board);
    let fx = a.project().strip(s0).unwrap().effects[0].id;
    let EffectSpec { board, .. } = &a.project().strip(s0).unwrap().effects[0].spec;
    let rig: Vec<_> = board
        .as_ref()
        .map(|b| b.pedals.iter().map(|p| p.id).collect())
        .unwrap_or_default();
    for id in rig {
        tabula_edit::remove(&mut DawHost::new(&mut a, s0, fx, "tabula"), id);
    }
    let pedals: Vec<EffectKind> = EffectKind::ALL
        .into_iter()
        .filter(|k| k.fragor_circuit().is_some())
        .collect();
    assert_eq!(pedals.len(), 5);
    for k in &pedals {
        tabula_edit::add(&mut DawHost::new(&mut a, s0, fx, "tabula"), *k).expect("a pedal");
    }
    a.open_effect_editor(s0, fx);
    probe::start();
    paint_editors(&mut a, egui::vec2(1600.0, 1000.0));
    let drawn = probe::take();
    assert!(
        drawn.iter().filter(|(_, m)| *m).count() >= pedals.len(),
        "the board drew its pedals' knobs: {drawn:?}"
    );
    let bad = unwired(drawn);
    assert!(bad.is_empty(), "pedal controls without Modulate…: {bad:#?}");
}

#[test]
fn every_native_instrument_editor_offers_modulate_on_every_control() {
    let mut bad = Vec::new();
    for kind in InstrumentKind::ALL {
        let mut a = app(cantus_ui::starter_project());
        let track = a.project().tracks[0].id;
        a.set_instrument(track, InstrumentSpec::Native(NativeSpec::new(kind)));
        cantus_ui::views::inst::demo_setup(&mut a, track, kind);
        if kind == InstrumentKind::AcousticDrums {
            // Tympanum's views have no macro bands: its Matrix shows its modulation slots
            // alone, so one is connected (the mod wheel to the kit's level).
            a.set_inst_text(track, "mod1.src", Some("mw".into()));
            a.set_inst_text(track, "mod1.dst", Some("gain".into()));
        }
        a.open_inst_editor(track);
        for view in [View::Play, View::Edit, View::Matrix] {
            a.inst.view = view;
            probe::start();
            paint(&ctx(), egui::vec2(1400.0, 900.0), 3, |ui| {
                cantus_ui::views::inst::window_in(&mut a, ui)
            });
            let drawn = probe::take();
            // Review 2: a view that drew nothing passed.
            assert!(
                drawn.iter().any(|(_, m)| *m),
                "{kind:?} {view:?}: its editor drew no parameter"
            );
            bad.extend(
                unwired(drawn)
                    .into_iter()
                    .map(|n| format!("{kind:?} {view:?}: {n}")),
            );
        }
    }
    bad.dedup();
    assert!(bad.is_empty(), "controls without Modulate…: {bad:#?}");
}

/// Review 2: a send's level (its row under the source, its row under the return) and the
/// inspector's Level section (round 39: where the pinned strip stood) — a channel's and the master's volume, pan and width — offer
/// modulation too.
#[test]
fn sends_and_the_level_section_offer_modulate() {
    let mut a = app(cantus_ui::starter_project());
    let track = a.project().tracks[0].id;
    let s0 = a.project().tracks[0].strip.unwrap();
    a.add_strip();
    let ret = a.project().strips.last().unwrap().id;
    assert!(a.add_sends(&[s0], ret));
    let wired = |a: &mut CantusApp, what: &str| {
        probe::start();
        paint(&ctx(), egui::vec2(360.0, 2400.0), 3, |ui| {
            // r39:lo-mixer — the Level section stands where the pinned strip stood.
            cantus_ui::views::inspector::unfold(ui.ctx(), "inspector.level");
            // Round 51's card: Receives is a tile, opened as a click opens it.
            cantus_ui::views::inspector::unfold(ui.ctx(), "routing.receives.band");
            cantus_ui::views::inspector::show(a, ui)
        });
        let drawn = probe::take();
        let unwired = unwired(drawn.clone());
        assert!(unwired.is_empty(), "{what}: without Modulate…: {unwired:?}");
        drawn
    };
    let has = |drawn: &[(String, bool)], key: &str| drawn.iter().any(|(n, m)| n == key && *m);
    a.select_track(track);
    let drawn = wired(&mut a, "the channel");
    for key in [
        "inspector.send_level",
        "inspector.volume",
        "inspector.pan",
        "inspector.width",
    ] {
        assert!(has(&drawn, key), "the channel's {key} offers no Modulate…");
    }
    a.select_strip(ret);
    let drawn = wired(&mut a, "the return");
    assert!(
        has(&drawn, "inspector.send_level"),
        "the return's received level offers no Modulate…"
    );
    a.select_strip(StripId::MASTER);
    let drawn = wired(&mut a, "the master");
    for key in ["inspector.volume", "inspector.pan", "inspector.width"] {
        assert!(has(&drawn, key), "the master's {key} offers no Modulate…");
    }
}

/// Integration review (and sound review 2): Chorda's tuning — A4, stretch, stiffness — is
/// set, never automated or modulated (ADR 0059 §6). Its knobs offer neither, in every
/// view; a source chip dropped on them, a modulator's handle, *New modulator* and the
/// matrix all refuse them; an automation clip left on one (from an instrument swapped
/// out) never moves the knob.
#[test]
fn chordas_tuning_keys_take_no_automation_nor_modulation() {
    use cantus_core::inst::chorda::DESIGN_KEYS;
    use cantus_core::inst::modulation::connections;
    use cantus_core::modulator::{ModHost, ModKind};
    let mut a = app(cantus_ui::starter_project());
    let track = a.project().tracks[0].id;
    a.set_instrument(
        track,
        InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Chorda)),
    );
    cantus_ui::views::inst::demo_setup(&mut a, track, InstrumentKind::Chorda);
    a.open_inst_editor(track);
    let names: Vec<String> = DESIGN_KEYS
        .iter()
        .map(|k| {
            let info = InstrumentKind::Chorda.param(k).unwrap();
            cantus_ui::i18n::t(info.label_key)
        })
        .collect();
    for view in [View::Play, View::Edit, View::Matrix] {
        a.inst.view = view;
        probe::start();
        paint(&ctx(), egui::vec2(1400.0, 900.0), 3, |ui| {
            cantus_ui::views::inst::window_in(&mut a, ui)
        });
        let drawn = probe::take();
        for (n, m) in &drawn {
            assert!(
                !(names.contains(n) && *m),
                "{view:?}: Chorda's {n} offers modulation"
            );
        }
    }
    let spec = |a: &CantusApp| a.project().tracks[0].instrument.native().unwrap().clone();
    let used = connections(&spec(&a)).count();
    for key in DESIGN_KEYS {
        // The knob's drop of a source chip.
        a.connect_modulation(track, "lfo1", key);
        assert_eq!(connections(&spec(&a)).count(), used, "{key}: a slot taken");
        // A modulator's handle, New modulator.
        let target = AutoTarget::Instrument {
            track,
            key: key.to_string(),
        };
        let lfo = a
            .add_modulator(ModHost::Track(track), ModKind::Lfo, None)
            .unwrap();
        let steps = a.bus.history().len();
        a.modulation_choice(
            &target,
            cantus_ui::kit::automate::Choice::Connect(lfo.0),
            egui::Rect::NOTHING,
        );
        assert!(a
            .add_modulator(ModHost::Track(track), ModKind::Lfo, Some(target.clone()))
            .is_none());
        assert_eq!(a.bus.history().len(), steps, "{key}: a route made");
    }
}
