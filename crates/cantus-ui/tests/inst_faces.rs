//! The instruments' faces (round 32, ADR 0074), as the review of the instruments builder's
//! delivery asked:
//!
//! - every card title of a unit is set in its sheet's lettering — all capitals or none, never
//!   "PREAMP | TREMOLO | Output" side by side — and on the plain look all capitals;
//! - four instruments in four faces of their own, drawn in one frame, Chorda in Play and
//!   Modulus in Edit among them, make no skin tokens, worn styles or display colours again
//!   once they have settled (a face's caches are not cycled by its neighbours').

mod inst_keys;
mod support;
use cantus_core::inst::InstrumentKind;
use cantus_engine::EngineHandle;
use cantus_ui::i18n::t;
use cantus_ui::kit::skin::{self, Unit};
use cantus_ui::views::inst::View;
use cantus_ui::{views, welcome_project, CantusApp};
use egui::{Pos2, Rect};
use inst_keys::frame;

fn opened(kind: InstrumentKind, view: View) -> CantusApp {
    // Exemplar's classic Edit view of cards (round 51: the station is its default face,
    // `exemplar_face_e2e.rs` holds it).
    cantus_ui::views::fx::unit_view::set_view(
        "exemplar",
        cantus_ui::views::fx::unit_view::face::CLASSIC,
    );
    // Lamina's classic Play view of cards (round 51: the tine face is its default,
    // `lamina_face_e2e.rs` holds it).
    cantus_ui::views::fx::unit_view::set_view(
        "lamina",
        cantus_ui::views::fx::unit_view::face::CLASSIC,
    );
    // Calor's classic Play view of cards (round 51: the chain is its default,
    // `calor_face_e2e.rs` holds it).
    cantus_ui::views::fx::unit_view::set_view(
        "calor",
        cantus_ui::views::fx::unit_view::face::CLASSIC,
    );
    // Gravis's classic Play view of cards (round 51: the bass is its default,
    // `gravis_face_e2e.rs` holds it).
    cantus_ui::views::fx::unit_view::set_view(
        "gravis",
        cantus_ui::views::fx::unit_view::face::CLASSIC,
    );
    // Modulus's classic Play view of cards (round 51: the algorithm is its default,
    // `modulus_face_e2e.rs` holds it).
    cantus_ui::views::fx::unit_view::set_view(
        "modulus",
        cantus_ui::views::fx::unit_view::face::CLASSIC,
    );
    // Unda's classic Play view of cards (round 51: the frame is its default,
    // `unda_face_e2e.rs` holds it).
    cantus_ui::views::fx::unit_view::set_view(
        "unda",
        cantus_ui::views::fx::unit_view::face::CLASSIC,
    );
    // Organum's classic Play view of cards (round 51: the console is its default,
    // `organum_face_e2e.rs` holds it).
    cantus_ui::views::fx::unit_view::set_view(
        "organum",
        cantus_ui::views::fx::unit_view::face::CLASSIC,
    );
    // Chorda's classic Play view of cards (round 51: the music desk is its default,
    // `chorda_face_e2e.rs` holds it).
    cantus_ui::views::fx::unit_view::set_view(
        "chorda",
        cantus_ui::views::fx::unit_view::face::CLASSIC,
    );
    let mut a = CantusApp::from_parts(Some(welcome_project()), EngineHandle::dummy(), false);
    let name = match kind {
        InstrumentKind::Wavetable => "unda",
        InstrumentKind::Analog => "calor",
        InstrumentKind::Fm => "modulus",
        InstrumentKind::Sampler => "exemplar",
        InstrumentKind::Bass => "gravis",
        InstrumentKind::ElectricPiano => "lamina",
        InstrumentKind::Organ => "organum",
        InstrumentKind::Chorda => "chorda",
        InstrumentKind::Dancer => "dancer",          // r35:dancer
        InstrumentKind::AcousticDrums => "tympanum", // r40:p3
        InstrumentKind::Resonator => "fides",        // r41:contract
        InstrumentKind::BowedString => "arcus",      // r42:contract
        InstrumentKind::Reed => "halitus",           // r51:sax
    };
    a.demo_editor(name);
    a.inst.view = view;
    a
}

/// The card titles each sentence-case face shows in Play, by key.
fn titles(kind: InstrumentKind) -> &'static [&'static str] {
    match kind {
        InstrumentKind::Chorda => &[
            // Play's hero is the scene (ADR 0104, 0126); the strings from above are in Edit.
            // r37:scene. r40:chorda-src — Play as design-p3 draws it: the pedals card and
            // the microphones and lid card became the side panel *The piano* (lid,
            // perspective, pedals), whose heads are the panel's, not cards' titles.
            "chorda.scene",
            "chorda.hammer",
            "chorda.resonance",
            "chorda.output",
        ],
        InstrumentKind::ElectricPiano => &[
            "epiano.pickup",
            "epiano.resonator_tine",
            "epiano.damper",
            "epiano.preamp",
            "epiano.tremolo",
        ],
        InstrumentKind::Sampler => &["smp.card.map", "smp.card.seam"],
        _ => &[],
    }
}

#[test]
fn every_card_title_of_a_unit_is_set_one_way() {
    let _theme_turn = theme_turn();
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    for on in [true, false] {
        skin::set_enabled(on);
        for kind in [
            InstrumentKind::Chorda,
            InstrumentKind::ElectricPiano,
            InstrumentKind::Sampler,
        ] {
            let caps = skin::of(Unit::Instrument(kind)).lettering.title().1;
            let view = if kind == InstrumentKind::Sampler {
                View::Edit
            } else {
                View::Play
            };
            let mut a = opened(kind, view);
            let ctx = support::ctx();
            let mut painted = Vec::new();
            for _ in 0..3 {
                painted = frame(&mut a, &ctx, vec![]);
            }
            let has = |s: &str| painted.iter().any(|p| p.text == s);
            for key in titles(kind) {
                let word = t(key);
                let upper = word.to_uppercase();
                let want = if caps { upper } else { word };
                // Only titles are asked for: a control's label (a macro named like a card)
                // is in capitals by the kit's own rule, whatever the face.
                assert!(
                    has(&want),
                    "{kind:?} (faces {on}): {key} not painted as {want:?}"
                );
            }
            // The shell's own bands follow the same lettering. r40:chorda-src — Chorda's
            // Play view has no macro or modulation rows (design-p3; Edit keeps them).
            if kind == InstrumentKind::Chorda {
                continue;
            }
            let macros = t("shell.macros");
            let band = if caps { macros.to_uppercase() } else { macros };
            assert!(
                has(&band),
                "{kind:?} (faces {on}): the macros band as {band:?}"
            );
        }
    }
    skin::set_enabled(true);
}

#[test]
fn four_instrument_faces_in_one_frame_settle_their_caches() {
    let _theme_turn = theme_turn();
    cantus_ui::i18n::set_thread_locale(cantus_ui::i18n::Locale::En);
    skin::set_enabled(true);
    let ctx = support::ctx();
    cantus_ui::theme::apply(&cantus_ui::theme::slate(), &ctx);
    let mut apps = [
        opened(InstrumentKind::Chorda, View::Play),
        opened(InstrumentKind::Fm, View::Edit),
        opened(InstrumentKind::Organ, View::Play),
        opened(InstrumentKind::Wavetable, View::Play),
    ];
    views::inst::demo_feed(&mut apps[3], InstrumentKind::Wavetable);
    let size = cantus_ui::kit::shell::INSTRUMENT;
    let mut run = |i: usize| {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, size * 2.0)),
            time: Some(i as f64 / 60.0),
            ..Default::default()
        };
        let mut out = ctx.run_ui(input, |ui| {
            for (n, a) in apps.iter_mut().enumerate() {
                let at = Pos2::new((n % 2) as f32 * size.x, (n / 2) as f32 * size.y);
                let mut c = ui.new_child(
                    egui::UiBuilder::new()
                        .max_rect(Rect::from_min_size(at, size))
                        .id_salt(("face", n)),
                );
                views::inst::window_in(a, &mut c);
            }
        });
        out.textures_delta.clear();
        out.shapes.len()
    };
    for i in 0..8 {
        run(i);
    }
    let settled = skin::counts();
    let mut shapes = 0;
    for i in 8..40 {
        shapes = run(i);
    }
    assert!(shapes > 0);
    assert_eq!(
        skin::counts(),
        settled,
        "(skin tokens, worn misses, display colours) made again in steady state"
    );
}

/// This binary's tests take turns (docs/RELEASING.md L5): `theme::apply` installs its palette
/// and the kit's tokens for the whole process, so a test applying a theme repainted another's
/// words mid-measure (beta.16's rehearsal, macOS: fx_limiter's dark demo cut "GAIN REDUCTION").
/// The app has one interface thread; only tests run several.
fn theme_turn() -> std::sync::MutexGuard<'static, ()> {
    static TURN: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let turn = TURN.lock().unwrap_or_else(|e| e.into_inner());
    // Every test starts in the app's own look, whatever the test before it applied.
    cantus_ui::theme::apply(
        &cantus_ui::theme::default_theme(),
        &egui::Context::default(),
    );
    turn
}
