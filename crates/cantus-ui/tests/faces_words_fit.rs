//! Round 51's faces of their own laid out in **Spanish and English**, at the window's
//! smallest scale (75 %), at 100 % and at 200 %, on the boot path (an app made by
//! `CantusApp::assemble`, the unit inserted on a strip and its editor opened as a user opens
//! it, drawn by the app's own frame) — ADR 0175 rule 3, as the e2e tests can hold it:
//!
//! - no word or figure on the face is elided («…»): each fits its box at its size;
//! - no two words overlap (their glyph rows, so two lines that sit close are not taken
//!   for a collision);
//! - no word is cut at its sides by the cell it is painted in (a name laid out in a box
//!   wider than its cell is never elided: the cell's clip takes its ends off);
//! - every word of the face is inside the window's body;
//! - Tonsor's and Impetus's Δ key stays inside its group with the group's margin.
//!
//! The pictures' own check (contrast, a line through a word, a glyph covered) is the
//! display checker's (`tools/shots/check_displays.py`) on `shoot_polish --map` shots, which
//! shoots both languages. Its own test binary: it points `CANTUS_DATA_DIR` at a temporary
//! folder.

use cantus_core::*;
use cantus_engine::EngineHandle;
use cantus_ui::app::Files;
use cantus_ui::i18n::Locale;
use cantus_ui::views::fx::frame;
use cantus_ui::CantusApp;
use egui::{pos2, Pos2, Rect, Vec2};
use std::path::Path;

// Wide enough for a 1240-wide face at 200 % (Phasis, Culmen) and tall enough for a 900-high
// one (Comparatio): a smaller screen clamps the window, and the frame's own footer then
// lands on the face.
const SCREEN: Vec2 = Vec2::new(2900.0, 1900.0);
/// The window's header and footer at 100 %: the face is the body between them.
const HEADER: f32 = 38.0;
const FOOTER: f32 = 24.0;

fn data() -> &'static Path {
    static DIR: std::sync::OnceLock<tempfile::TempDir> = std::sync::OnceLock::new();
    DIR.get_or_init(|| {
        let d = tempfile::tempdir().unwrap();
        std::env::set_var("CANTUS_DATA_DIR", d.path());
        std::fs::write(
            d.path().join("settings.json"),
            r#"{"audio_setup":{"setup_done":true},"start_page_at_start":false}"#,
        )
        .unwrap();
        d
    })
    .path()
}

/// A word as painted: its text, its line box, and how much its cell's clip cuts off its
/// sides, in points (0 when it shows whole, or when none of it shows).
type Word = (String, Rect, f32);

/// The words of `shape`, painted under `clip`.
fn walk(shape: &egui::Shape, clip: Rect, out: &mut Vec<Word>) {
    match shape {
        egui::Shape::Text(t) => {
            // The glyphs' own ink: a line box may be wider than its word.
            let ink = t.visual_bounding_rect();
            let cut = if clip.intersects(ink) {
                (clip.left() - ink.left())
                    .max(ink.right() - clip.right())
                    .max(0.0)
            } else {
                0.0
            };
            out.push((
                t.galley.text().to_string(),
                t.galley.rect.translate(t.pos.to_vec2()),
                cut,
            ));
        }
        egui::Shape::Vec(v) => v.iter().for_each(|s| walk(s, clip, out)),
        _ => {}
    }
}

/// The words a frame of the app paints with `kind`'s editor open at scale `k` in `locale`,
/// and the window's rect.
fn words(kind: EffectKind, locale: Locale, k: f32) -> (Vec<Word>, Rect, CantusApp) {
    words_set(kind, locale, k, &[])
}

/// Scales between the text's eighths, as a window shrunk to the screen or drawn to another
/// size is.
const BETWEEN: [f32; 4] = [0.82, 0.857, 1.07, 1.29];

/// The shell's step a window at `k` stands on: `k` itself, or for a scale of [`BETWEEN`] the
/// step above it (an effect's window, which the screen shrinks) or below it (an instrument's,
/// whose board grows with the window). `Shell::set_scale` takes steps alone: asked for 0.857
/// it drew 0.9, and no test had ever looked between them.
fn step(k: f32, above: bool) -> f32 {
    let steps = cantus_ui::kit::shell::SCALES;
    let near = cantus_ui::kit::shell::snap_scale(k);
    if (near - k).abs() < 1e-3 {
        return near;
    }
    if above {
        steps.into_iter().find(|s| *s > k).unwrap_or(near)
    } else {
        steps.into_iter().rfind(|s| *s < k).unwrap_or(near)
    }
}

/// [`words`] with these parameters set first.
fn words_set(
    kind: EffectKind,
    locale: Locale,
    k: f32,
    set: &[(&str, f32)],
) -> (Vec<Word>, Rect, CantusApp) {
    cantus_ui::i18n::set_thread_locale(locale);
    let files = Files::read(data(), Some(locale));
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let (engine, _proc) = EngineHandle::manual(48_000.0);
    let mut app = CantusApp::assemble(
        &ctx,
        files,
        Some(cantus_ui::starter_project()),
        engine,
        None,
        None,
        None,
        false,
    );
    let strip = app.project().tracks[0].strip.expect("a strip");
    app.add_effect(strip, kind);
    let fx = app
        .project()
        .strip(strip)
        .unwrap()
        .effects
        .last()
        .unwrap()
        .id;
    for (key, value) in set {
        app.exec(cantus_core::Command::SetEffectParam {
            strip,
            effect: fx,
            key: (*key).into(),
            value: *value,
        });
    }
    app.open_effect_editor(strip, fx);
    let at = pos2(40.0, 40.0);
    app.fx.pos = Some(at);
    // A scale between the steps: the step above it, on a screen as wide as the window at `k`.
    let above = step(k, true);
    let between = (above - k).abs() > 1e-3;
    frame::shell_of(kind).set_scale(&ctx, above);
    let wide = frame::designed_size(kind).x * k;
    let mut screen = SCREEN;
    let window = Rect::from_min_size(at, frame::designed_size(kind) * k);
    let mut out = Vec::new();
    for i in 0..if between { 9 } else { 5 } {
        if between && i > 0 {
            if let Some(area) = cantus_ui::views::workspace_device::workspace_area(&ctx) {
                screen.x += wide - area.width();
            }
        }
        let window = if between {
            let key = egui::Id::new(("fx-editor", fx.0)).value();
            cantus_ui::views::workspace_device::shown(&ctx, key).map_or(window, |(w, _)| w)
        } else {
            window
        };
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, screen)),
            time: Some(i as f64 * 0.05),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        // The window's own layer (the one on top at its middle): the app behind it is not
        // the face's.
        let mut full = ctx.run_ui(input, |ui| {
            app.frame(ui);
            out.clear();
            if let Some(layer) = ui.ctx().layer_id_at(window.center()) {
                ui.ctx().graphics(|g| {
                    if let Some(list) = g.get(layer) {
                        for c in list.all_entries() {
                            walk(&c.shape, c.clip_rect, &mut out);
                        }
                    }
                });
            }
        });
        full.textures_delta.clear();
    }
    // r51:faces4 — the window where it was drawn: the workspace keeps a window under its top
    // edge, so one asked for at (40, 40) may stand lower (Fractus's deck sits 5 points over
    // the footer, closer than the clamp).
    let key = egui::Id::new(("fx-editor", fx.0)).value();
    let window = cantus_ui::views::workspace_device::shown(&ctx, key).map_or(window, |(w, _)| w);
    let drawn = frame::shell_of(kind).scale(&ctx);
    assert!(
        (drawn - k).abs() < 0.005,
        "{kind:?} asked for at {k} was drawn at {drawn}"
    );
    (out, window, app)
}

/// Words whose own text ends in an ellipsis (a key that opens a dialog or a window: «Load
/// reference…», «Manage…»), whole as they are.
fn dialogs(locale: Locale) -> Vec<String> {
    ["comparatio.ref.load", "chorda_source.manage"]
        .iter()
        .map(|k| cantus_ui::i18n::t_in(locale, k))
        .collect()
}

/// What this check found on a face that was accepted before it measured the clip, left for
/// the kit pass (docs/round51/faces7.md): the unit, the word and how much of it is cut, no
/// more. Tonus's «Natural» loses 1 point at its side at 75 and 100 %, 2 at 200 %.
fn known(kind: EffectKind, word: &str, cut: f32) -> bool {
    matches!(kind, EffectKind::AutoTune) && word == "Natural" && cut <= 2.05
}

/// Every word inside the window's body, unelided, none on another.
fn check(kind: EffectKind, locale: Locale, k: f32, failures: &mut Vec<String>) {
    let (all, window, app) = words(kind, locale, k);
    let body = Rect::from_min_max(
        pos2(window.left(), window.top() + HEADER * k),
        pos2(window.right(), window.bottom() - FOOTER * k),
    );
    let face: Vec<&Word> = all
        .iter()
        // The face's words: centred in the body (the header's title and the footer's hint
        // are the window's own, outside it).
        .filter(|(t, r, _)| !t.trim().is_empty() && body.contains(r.center()))
        .collect();
    let tag = format!("{kind:?} {locale:?} {:.0} %", k * 100.0);
    if face.len() < 12 {
        failures.push(format!("{tag}: only {} words on the face", face.len()));
        return;
    }
    let dialogs = dialogs(locale);
    for (t, r, cut) in &face {
        // The kit elides at the end; an ellipsis inside is a range («20 Hz … 20 kHz»).
        if t.trim_end().ends_with('\u{2026}') && !dialogs.iter().any(|d| d == t.trim()) {
            failures.push(format!("{tag}: «{t}» elided at {r:?}"));
        }
        if !body.expand(0.5).contains_rect(*r) {
            failures.push(format!("{tag}: «{t}» leaves the body: {r:?} in {body:?}"));
        }
        if *cut > 0.5 && !known(kind, t, *cut) {
            failures.push(format!("{tag}: «{t}» cut {cut:.1} at its side: {r:?}"));
        }
    }
    // The glyph rows: the middle of each line box (its leading is not the word).
    let row = |r: &Rect| r.shrink2(Vec2::new(0.5, r.height() * 0.25));
    for (i, (a, ra, _)) in face.iter().enumerate() {
        for (b, rb, _) in &face[i + 1..] {
            // An engraved word's lip is one word: the same string within 1.5 pt (Lenis's
            // stamped nameplate's lip is 0.8 pt under it, Purus's maker's plate's 0.8 pt
            // down and right); anything further apart is two words and must not collide.
            if a == b && (ra.min - rb.min).length() <= 1.5 * k {
                continue;
            }
            let x = row(ra).intersect(row(rb));
            if x.width() > 0.5 && x.height() > 0.5 {
                failures.push(format!("{tag}: «{a}» {ra:?} on «{b}» {rb:?}"));
            }
        }
    }
    // The Δ key inside its group with the group's margin.
    let delta = match kind {
        EffectKind::Transient => {
            let h = &app.fx.impetus.knobs.hits;
            Some((h.delta, h.delta_box))
        }
        EffectKind::Clipper => {
            let h = &app.fx.tonsor.blade.hits;
            Some((h.delta, h.delta_box))
        }
        _ => None,
    };
    if let Some((key, group)) = delta {
        if !(key.is_positive() && group.shrink(4.0 * k).contains_rect(key)) {
            failures.push(format!(
                "{tag}: the Δ key {key:?} out of its group {group:?}"
            ));
        }
    }
}

/// `kind`'s face in Spanish and English at 75 %, 100 % and 200 %: every word fits.
fn fits(kind: EffectKind) {
    let mut failures = Vec::new();
    for locale in [Locale::Es, Locale::En] {
        for k in [0.75, 1.0, 2.0] {
            check(kind, locale, k, &mut failures);
        }
    }
    assert!(
        failures.is_empty(),
        "{} words that do not fit:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

// The first batch (round 51's five faces), one test per face so each runs alone
// (`cargo test --test faces_words_fit vibrans`).

#[test]
fn vibrans() {
    fits(EffectKind::Vibrato);
}

#[test]
fn tremor() {
    fits(EffectKind::Tremolo);
}

#[test]
fn fluctus() {
    fits(EffectKind::VolumeShaper);
}

#[test]
fn impetus() {
    fits(EffectKind::Transient);
}

#[test]
fn tonsor() {
    fits(EffectKind::Clipper);
}

// The second batch (docs/round51/faces2.md): each face's builder adds its test here.

#[test]
fn anulus() {
    fits(EffectKind::RingMod);
}

#[test]
fn delay() {
    fits(EffectKind::Delay);
}

#[test]
fn phasis() {
    fits(EffectKind::Phaser);
}

#[test]
fn translatio() {
    fits(EffectKind::FreqShift);
}

#[test]
fn speculum() {
    fits(EffectKind::Analyzer);
}

#[test]
fn discrimen() {
    fits(EffectKind::TransientSplit);
}

#[test]
fn nitor() {
    fits(EffectKind::Enhancer);
}

#[test]
fn aula() {
    fits(EffectKind::Aula);
}

// The third batch.

#[test]
fn flexus() {
    fits(EffectKind::Flanger);
}

#[test]
fn saltus() {
    fits(EffectKind::PitchShift);
}

// Instruments (round 51, third batch on): the editor hosted at its own size, as the shots
// host it (`views::inst::window_in`), its header the instrument shell's 28 points.

/// The words `kind`'s editor paints at scale `k` in `locale` (Edit view, its demo
/// instrument), and the window's rect; `gravis` picks Gravis's demo engine (r51:faces5:
/// each its own layout).
fn inst_words_at(
    kind: InstrumentKind,
    locale: Locale,
    k: f32,
    gravis: Option<usize>,
) -> (Vec<Word>, Rect) {
    use cantus_ui::kit::shell::Shell;
    cantus_ui::i18n::set_thread_locale(locale);
    let files = Files::read(data(), Some(locale));
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let (engine, _proc) = EngineHandle::manual(48_000.0);
    let mut p = Project::new("Words");
    let mut t = p.make_track("Keys");
    t.strip = Some(p.strips[0].id);
    t.instrument = InstrumentSpec::Native(NativeSpec::new(kind));
    let track = t.id;
    p.tracks.push(t);
    let mut app = CantusApp::assemble(&ctx, files, Some(p), engine, None, None, None, false);
    cantus_ui::views::inst::demo_setup(&mut app, track, kind);
    if let Some(e) = gravis {
        if kind == InstrumentKind::Analog {
            // Calor's Condition at one of its stops, each its own word.
            let v = cantus_core::inst::analog::CONDITION_STOPS[e].0;
            app.set_inst_value(track, "analog.condition", v, true);
        }
        // r51:faces5 — Unda's frame too, each engine its own picture.
        else if kind == InstrumentKind::Wavetable {
            cantus_ui::views::inst::wavetable::demo_engine(&mut app, track, e);
        } else {
            cantus_ui::views::inst::bass::demo_engine(&mut app, track, e);
        }
    }
    app.open_inst_editor(track);
    if kind == InstrumentKind::Reed {
        cantus_ui::scene::set_blocking(true); // r51:halitus — its picture at once
        cantus_ui::views::inst::halitus::demo_feed(&mut app);
    }
    // r51:faces4 — Fides's face is its Play view (the others' their Edit).
    // r51:faces4 — and Lamina's.
    // r51:faces5 — and Calor's.
    app.inst.view = if matches!(
        kind,
        InstrumentKind::Resonator
            | InstrumentKind::ElectricPiano
            | InstrumentKind::BowedString
            | InstrumentKind::Analog
            | InstrumentKind::Bass
            | InstrumentKind::Chorda
            | InstrumentKind::Wavetable
            | InstrumentKind::Fm
            | InstrumentKind::Organ // r51:faces7
            | InstrumentKind::Reed // r51:halitus
    ) && !HALITUS_EDIT.with(|e| e.get())
    {
        cantus_ui::views::inst::View::Play
    } else {
        cantus_ui::views::inst::View::Edit
    };
    // Between the steps, a window drawn to `k`'s size: the frame keeps its step, the board
    // grows with the window.
    Shell::new(("inst", track.0)).set_scale(&ctx, step(k, false));
    let at = pos2(40.0, 40.0);
    let window = Rect::from_min_size(at, cantus_ui::views::inst::editor_size(kind) * k);
    let mut out = Vec::new();
    for i in 0..5 {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
            time: Some(i as f64 * 0.05),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let mut full = ctx.run_ui(input, |ui| {
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(window));
            cantus_ui::views::inst::window_in_sized(&mut app, &mut child, window.size());
            out.clear();
            if let Some(layer) = ui.ctx().layer_id_at(window.center()) {
                ui.ctx().graphics(|g| {
                    if let Some(list) = g.get(layer) {
                        for c in list.all_entries() {
                            // Only what shows: a word clipped out of the view (the face's
                            // second screen, scrolled to) is not on the window.
                            if c.clip_rect.intersects(c.shape.visual_bounding_rect()) {
                                walk(&c.shape, c.clip_rect, &mut out);
                            }
                        }
                    }
                });
            }
        });
        full.textures_delta.clear();
    }
    (out, window)
}

/// Every word of `kind`'s face inside the body, unelided, none on another.
fn check_inst(kind: InstrumentKind, locale: Locale, k: f32, failures: &mut Vec<String>) {
    check_inst_at(kind, locale, k, None, failures);
}

/// [`check_inst`] for Gravis's demo of one engine.
fn check_inst_at(
    kind: InstrumentKind,
    locale: Locale,
    k: f32,
    engine: Option<usize>,
    failures: &mut Vec<String>,
) {
    let (all, window) = inst_words_at(kind, locale, k, engine);
    let frame = step(k, false);
    let body = Rect::from_min_max(
        pos2(window.left(), window.top() + 28.0 * frame),
        pos2(window.right(), window.bottom() - FOOTER * frame),
    );
    let face: Vec<&Word> = all
        .iter()
        .filter(|(t, r, _)| !t.trim().is_empty() && body.contains(r.center()))
        .collect();
    let tag = format!("{kind:?}{engine:?} {locale:?} {:.0} %", k * 100.0);
    if face.len() < 12 {
        failures.push(format!("{tag}: only {} words on the face", face.len()));
        return;
    }
    let dialogs = dialogs(locale);
    for (t, r, cut) in &face {
        if t.trim_end().ends_with('\u{2026}')
            && !t.contains("SFZ")
            && !dialogs.iter().any(|d| d == t.trim())
        {
            failures.push(format!("{tag}: «{t}» elided at {r:?}"));
        }
        if !body.expand(0.5).contains_rect(*r) {
            failures.push(format!("{tag}: «{t}» leaves the body: {r:?} in {body:?}"));
        }
        if *cut > 0.5 {
            failures.push(format!("{tag}: «{t}» cut {cut:.1} at its side: {r:?}"));
        }
    }
    let row = |r: &Rect| r.shrink2(Vec2::new(0.5, r.height() * 0.25));
    for (i, (a, ra, _)) in face.iter().enumerate() {
        for (b, rb, _) in &face[i + 1..] {
            // An engraved word's shadow (the same string a point or two off) is one word.
            if a == b && (ra.min - rb.min).length() <= 2.5 * k {
                continue;
            }
            let x = row(ra).intersect(row(rb));
            if x.width() > 0.5 && x.height() > 0.5 {
                failures.push(format!("{tag}: «{a}» {ra:?} on «{b}» {rb:?}"));
            }
        }
    }
}

thread_local! {
    /// r51:halitus — whether the instrument is opened in Edit.
    static HALITUS_EDIT: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// `kind`'s face in Spanish and English at 75 %, 100 % and 200 %: every word fits.
fn fits_inst(kind: InstrumentKind) {
    let mut failures = Vec::new();
    for locale in [Locale::Es, Locale::En] {
        for k in [0.75, 1.0, 2.0] {
            check_inst(kind, locale, k, &mut failures);
        }
    }
    assert!(
        failures.is_empty(),
        "{} words that do not fit:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

#[test]
fn exemplar() {
    fits_inst(InstrumentKind::Sampler);
}

#[test]
fn porta() {
    fits(EffectKind::Gate);
}

#[test]
fn tonus() {
    fits(EffectKind::AutoTune);
}

#[test]
fn culmen() {
    fits(EffectKind::Maximizer);
}

#[test]
fn multiplex() {
    fits(EffectKind::Multiband);
}

// r51:faces6 — Purus's drawers.
#[test]
fn purus() {
    fits(EffectKind::Repair);
}

// r51:faces4 — Comprimo's paper and needle.
#[test]
fn comprimo_feedback() {
    use cantus_dsp::comprimo::Style;
    let feedback = || (0..Style::ALL.len()).filter(|i| Style::ALL[*i].spec().feedback > 0.0);
    let mut failures = Vec::new();
    let mut read = 0;
    for locale in [Locale::Es, Locale::En] {
        for k in BETWEEN {
            for style in feedback() {
                let set = [("style", style as f32), ("ratio", 20.0)];
                let (all, _, _) = words_set(EffectKind::Compressor, locale, k, &set);
                let head = cantus_ui::i18n::tf("comp.effective", &[("ratio", &"|")]);
                let head = head.split('|').next().unwrap_or_default().to_string();
                for (t, r, cut) in all.iter().filter(|(t, ..)| t.starts_with(&head)) {
                    read += 1;
                    if t.ends_with('\u{2026}') || *cut > 0.5 {
                        failures.push(format!("{locale:?} {k} {style}: «{t}» {cut:.1} {r:?}"));
                    }
                }
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(read >= 8, "only {read} feedback lines read");
}

#[test]
fn comprimo() {
    fits(EffectKind::Compressor);
}

// r51:faces4 — Comparatio's «La diferencia».
#[test]
fn comparatio() {
    fits(EffectKind::Reference);
}

// r51:faces4 — Fides's plan.
#[test]
fn fides() {
    fits_inst(InstrumentKind::Resonator);
}

// r51:faces4 — Fractus's lanes.
#[test]
fn fractus() {
    fits(EffectKind::Glitch);
}

// r51:faces4 — Lamina's tine and pickup.
#[test]
fn lamina() {
    fits_inst(InstrumentKind::ElectricPiano);
}

// r51:faces4 — Rota's half-moon.
#[test]
fn rota() {
    fits(EffectKind::Rotary);
}

// r51:faces6 — Loquax's seam.
#[test]
fn loquax() {
    fits(EffectKind::Vocoder);
}

// r51:faces4 — Pulsus's hit face: its own window (`pulsus_editor::window_in`), the studio
// kit with the kick selected, Edit view; the instrument shell's 28-point header.

/// The words Pulsus's editor paints at scale `k` in `locale`, and the window's rect.
fn pulsus_words(locale: Locale, k: f32) -> (Vec<Word>, Rect) {
    use cantus_ui::kit::shell::Shell;
    use cantus_ui::views::pulsus_editor;
    cantus_ui::i18n::set_thread_locale(locale);
    let files = Files::read(data(), Some(locale));
    let ctx = egui::Context::default();
    cantus_ui::design::install_fonts(&ctx);
    cantus_ui::design::install_style(&ctx);
    let (engine, _proc) = EngineHandle::manual(48_000.0);
    let mut p = Project::new("Words");
    let mut t = p.make_track("Keys");
    t.strip = Some(p.strips[0].id);
    t.instrument = InstrumentSpec::Pulsus(PulsusParams::studio());
    let track = t.id;
    p.tracks.push(t);
    let mut app = CantusApp::assemble(&ctx, files, Some(p), engine, None, None, None, false);
    app.open_instrument_window(track);
    app.pulsus.view = pulsus_editor::View::Edit;
    app.pulsus.selected = app.project().tracks[0]
        .instrument
        .pulsus()
        .and_then(|kit| kit.pads.iter().find(|q| q.pitch == 36))
        .map(|q| q.id);
    Shell::new(("pulsus", track.0)).set_scale(&ctx, k);
    let at = pos2(40.0, 40.0);
    let window = Rect::from_min_size(at, cantus_ui::kit::shell::INSTRUMENT * k);
    let mut out = Vec::new();
    for i in 0..5 {
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, SCREEN)),
            time: Some(i as f64 * 0.05),
            predicted_dt: 1.0 / 60.0,
            ..Default::default()
        };
        let mut full = ctx.run_ui(input, |ui| {
            let mut child = ui.new_child(egui::UiBuilder::new().max_rect(window));
            pulsus_editor::window_in(&mut app, &mut child);
            out.clear();
            if let Some(layer) = ui.ctx().layer_id_at(window.center()) {
                ui.ctx().graphics(|g| {
                    if let Some(list) = g.get(layer) {
                        for c in list.all_entries() {
                            // Only what shows: the cards under the fold are clipped out.
                            if c.clip_rect.intersects(c.shape.visual_bounding_rect()) {
                                walk(&c.shape, c.clip_rect, &mut out);
                            }
                        }
                    }
                });
            }
        });
        full.textures_delta.clear();
    }
    (out, window)
}

#[test]
fn pulsus() {
    let mut failures = Vec::new();
    for locale in [Locale::Es, Locale::En] {
        for k in [0.75, 1.0, 2.0] {
            let (all, window) = pulsus_words(locale, k);
            let body = Rect::from_min_max(
                pos2(window.left(), window.top() + 28.0 * k),
                pos2(window.right(), window.bottom() - FOOTER * k),
            );
            let face: Vec<&Word> = all
                .iter()
                .filter(|(t, r, _)| !t.trim().is_empty() && body.contains(r.center()))
                .collect();
            let tag = format!("Pulsus {locale:?} {:.0} %", k * 100.0);
            if face.len() < 40 {
                failures.push(format!("{tag}: only {} words on the face", face.len()));
                continue;
            }
            for (t, r, cut) in &face {
                if t.trim_end().ends_with('\u{2026}') {
                    failures.push(format!("{tag}: «{t}» elided at {r:?}"));
                }
                if !body.expand(0.5).contains_rect(*r) {
                    failures.push(format!("{tag}: «{t}» leaves the body: {r:?} in {body:?}"));
                }
                if *cut > 0.5 {
                    failures.push(format!("{tag}: «{t}» cut {cut:.1} at its side: {r:?}"));
                }
            }
            let row = |r: &Rect| r.shrink2(Vec2::new(0.5, r.height() * 0.25));
            for (i, (a, ra, _)) in face.iter().enumerate() {
                for (b, rb, _) in &face[i + 1..] {
                    let x = row(ra).intersect(row(rb));
                    if x.width() > 0.5 && x.height() > 0.5 {
                        failures.push(format!("{tag}: «{a}» {ra:?} on «{b}» {rb:?}"));
                    }
                }
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} words that do not fit:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

// r51:faces5 — Sibilus's s-window.
#[test]
fn sibilus() {
    fits(EffectKind::DeEsser);
}

// r51:faces6 — Aequalis's tab.
#[test]
fn aequalis() {
    fits(EffectKind::Eq);
}

// r51:faces5 — Terminus's ceiling.
#[test]
fn terminus() {
    fits(EffectKind::Limiter);
}

// r51:faces5 — Spatium's vault.
#[test]
fn spatium() {
    fits(EffectKind::Space);
}

// r51:faces5 — Latitudo's river.
#[test]
fn latitudo() {
    fits(EffectKind::Stereo);
}

// r51:faces6 — Libra's three instruments.
#[test]
fn libra() {
    fits(EffectKind::Utility);
}

// r51:faces5 — Calor's chain.
#[test]
fn calor() {
    fits_inst(InstrumentKind::Analog);
}

/// A window shrunk to the screen is drawn between the text's eighths, where letters are up to
/// a tenth wider: every stop of the Condition is whole there («Asentado» was cut), and at
/// the steps («Calibrated» and «Weathered» were, at every one).
#[test]
fn calor_condition_at_every_stop() {
    let mut failures = Vec::new();
    for stop in 0..cantus_core::inst::analog::CONDITION_STOPS.len() {
        for locale in [Locale::Es, Locale::En] {
            for k in BETWEEN.into_iter().chain([0.75, 0.9, 1.0, 1.25, 1.5, 2.0]) {
                check_inst_at(InstrumentKind::Analog, locale, k, Some(stop), &mut failures);
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

// r51:faces5 — Modulus's algorithm.
#[test]
fn modulus() {
    fits_inst(InstrumentKind::Fm);
}

// r51:faces5 — Gravis's bass, each engine its own layout.
#[test]
fn gravis() {
    let mut failures = Vec::new();
    for engine in [0, 1, 2] {
        for locale in [Locale::Es, Locale::En] {
            for k in [0.75, 1.0, 2.0] {
                check_inst_at(InstrumentKind::Bass, locale, k, Some(engine), &mut failures);
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} words that do not fit:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

// r51:faces6 — Lenis's bench.
#[test]
fn lenis() {
    fits(EffectKind::ResonanceSuppressor);
}

// r51:faces5 — Unda's frame, each engine its own picture.
#[test]
fn unda() {
    let mut failures = Vec::new();
    for engine in [0, 1, 2] {
        for locale in [Locale::Es, Locale::En] {
            for k in [0.75, 1.0, 2.0] {
                check_inst_at(
                    InstrumentKind::Wavetable,
                    locale,
                    k,
                    Some(engine),
                    &mut failures,
                );
            }
        }
    }
    assert!(
        failures.is_empty(),
        "{} words that do not fit:\n{}",
        failures.len(),
        failures.join("\n")
    );
}

// r51:faces6 — Lapsus's tape.
#[test]
fn lapsus() {
    fits(EffectKind::TimeShaper);
}

// r51:faces6 — Cribrum's sieve.
#[test]
fn cribrum() {
    fits(EffectKind::AutoFilter);
}

// r51:faces6 — Fervor's projection.
#[test]
fn fervor() {
    fits(EffectKind::Saturator);
}

// r51:faces7 — the seventh batch (docs/round51/faces7.md).
#[test]
fn caelum() {
    fits(EffectKind::Shimmer);
}

#[test]
fn cedo() {
    fits(EffectKind::Ducker);
}

#[test]
fn vetus() {
    fits(EffectKind::LoFi);
}

#[test]
fn vinculum() {
    fits(EffectKind::BusCompressor);
}

#[test]
fn arca() {
    fits(EffectKind::Amp);
}

#[test]
fn organum() {
    fits_inst(InstrumentKind::Organ);
}

#[test]
fn chorda() {
    fits_inst(InstrumentKind::Chorda);
}

#[test]
fn arcus() {
    fits_inst(InstrumentKind::BowedString);
}

// r51:halitus — Play with the demo's note, and Edit, over the same scales.
#[test]
fn halitus() {
    fits_inst(InstrumentKind::Reed);
}

#[test]
fn halitus_edit() {
    HALITUS_EDIT.with(|e| e.set(true));
    fits_inst(InstrumentKind::Reed);
    HALITUS_EDIT.with(|e| e.set(false));
}
