//! The frame every instrument editor shares, on the kit's device shell (ADR 0024 §8): the
//! 28-pt header that is the title bar (preset well, A|B, undo, Play · Edit · Matrix), the
//! body — the instrument's display and cards — the bands at its bottom (macros and
//! modulation sharing a row, the keyboard docked below when shown), and the 24-pt footer
//! with the help line and the chips. Plus the dispatch to each instrument's module.
//!
//! Each instrument fills only the area above the bands: `play` and `body` receive a `ui`
//! whose rect is that area and the shell's [`Style`] (its scale `k` and the device hue).

use super::*;
use crate::kit::knob::KnobSize;
use crate::kit::shell::{self, Ab, Bands, Event, Footer, Header, Preset, Shell};
use crate::kit::text::{self as ktext, Policy, Role, Src, Text};
use crate::kit::widgets::Param;
use crate::kit::{self, Function, Style};
use crate::views::workspace_ticker::{self as ticker, Reason};
use crate::widgets::Knob;
use cantus_core::inst::modulation::{
    self, connections, Scope, MACROS, MACRO_KEYS, MACRO_NAME_KEYS,
};
use egui::{Pos2, Rect};
use std::fmt::Write as _;

// ---- dispatch ----------------------------------------------------------------------------

/// A kind's factory presets: those written in code, then its data presets (round 37,
/// ADR 0101, `crate::preset_data`). // r37:library
pub fn factory_presets(kind: InstrumentKind) -> &'static [FactoryPreset] {
    crate::preset_data::instrument_presets(kind, code_presets(kind)) // r37:library
}

/// A kind's factory presets written in code. // r37:library
pub fn code_presets(kind: InstrumentKind) -> &'static [FactoryPreset] {
    match kind {
        InstrumentKind::Wavetable => wavetable::FACTORY_PRESETS,
        InstrumentKind::Analog => analog::FACTORY_PRESETS,
        InstrumentKind::Fm => fm::FACTORY_PRESETS,
        InstrumentKind::Sampler => crate::sectio_ui::styles::sampler_presets(), // r37:piano
        InstrumentKind::Bass => bass::FACTORY_PRESETS,
        InstrumentKind::ElectricPiano => epiano::FACTORY_PRESETS,
        InstrumentKind::Organ => organ::FACTORY_PRESETS,
        InstrumentKind::Chorda => chorda::FACTORY_PRESETS,
        InstrumentKind::Dancer => dancer::FACTORY_PRESETS,
        InstrumentKind::AcousticDrums => tympanum::FACTORY_PRESETS, // r40:p3
        InstrumentKind::Resonator => fides::FACTORY_PRESETS,        // r41:contract
        InstrumentKind::BowedString => arcus::FACTORY_PRESETS,      // r42:contract
        InstrumentKind::Reed => halitus::FACTORY_PRESETS,           // r51:sax
    }
}

fn body(app: &mut CantusApp, ui: &mut egui::Ui, track: TrackId, spec: &NativeSpec, s: &Style) {
    match spec.kind {
        InstrumentKind::Wavetable => wavetable::body(app, ui, track, spec, s),
        InstrumentKind::Analog => analog::body(app, ui, track, spec, s),
        InstrumentKind::Fm => fm::body(app, ui, track, spec, s),
        InstrumentKind::Sampler => sampler::body(app, ui, track, spec, s),
        InstrumentKind::Bass => bass::body(app, ui, track, spec, s),
        InstrumentKind::ElectricPiano => epiano::body(app, ui, track, spec, s),
        InstrumentKind::Organ => organ::body(app, ui, track, spec, s),
        InstrumentKind::Chorda => chorda::body(app, ui, track, spec, s),
        InstrumentKind::Dancer => dancer::body(app, ui, track, spec, s),
        InstrumentKind::AcousticDrums => tympanum::body(app, ui, track, spec, s), // r40:p3
        InstrumentKind::Resonator => fides::body(app, ui, track, spec, s),        // r41:contract
        InstrumentKind::BowedString => arcus::body(app, ui, track, spec, s),      // r42:contract
        InstrumentKind::Reed => halitus::body(app, ui, track, spec, s),           // r51:sax
    }
}

/// For the tests: the Edit view's body in `ui` whole — every card drawn, none scrolled
/// out of a window (round 29, review 3 of ADR 0062: what each card offers is counted).
#[doc(hidden)]
pub fn edit_body_for_tests(app: &mut CantusApp, ui: &mut egui::Ui, track: TrackId) {
    let Some(spec) = app
        .project()
        .track(track)
        .and_then(|t| t.instrument.native())
        .cloned()
    else {
        return;
    };
    let s = Style::current().function(hue(spec.kind));
    body(app, ui, track, &spec, &s);
}

fn play(app: &mut CantusApp, ui: &mut egui::Ui, track: TrackId, spec: &NativeSpec, s: &Style) {
    match spec.kind {
        InstrumentKind::Wavetable => wavetable::play(app, ui, track, spec, s),
        InstrumentKind::Analog => analog::play(app, ui, track, spec, s),
        InstrumentKind::Fm => fm::play(app, ui, track, spec, s),
        InstrumentKind::Sampler => sampler::play(app, ui, track, spec, s),
        InstrumentKind::Bass => bass::play(app, ui, track, spec, s),
        InstrumentKind::ElectricPiano => epiano::play(app, ui, track, spec, s),
        InstrumentKind::Organ => organ::play(app, ui, track, spec, s),
        InstrumentKind::Chorda => chorda::play(app, ui, track, spec, s),
        InstrumentKind::Dancer => dancer::play(app, ui, track, spec, s),
        InstrumentKind::AcousticDrums => tympanum::play(app, ui, track, spec, s), // r40:p3
        InstrumentKind::Resonator => fides::play(app, ui, track, spec, s),        // r41:contract
        InstrumentKind::BowedString => arcus::play(app, ui, track, spec, s),      // r42:contract
        InstrumentKind::Reed => halitus::play(app, ui, track, spec, s),           // r51:sax
    }
}

/// The inspector's picture of an instrument.
pub fn preview(ui: &mut egui::Ui, spec: &NativeSpec) -> egui::Response {
    match spec.kind {
        InstrumentKind::Wavetable => wavetable::preview(ui, spec),
        InstrumentKind::Analog => analog::preview(ui, spec),
        InstrumentKind::Fm => fm::preview(ui, spec),
        InstrumentKind::Sampler => sampler::preview(ui, spec),
        InstrumentKind::Bass => bass::preview(ui, spec),
        InstrumentKind::ElectricPiano => epiano::preview(ui, spec),
        InstrumentKind::Organ => organ::preview(ui, spec),
        InstrumentKind::Chorda => chorda::preview(ui, spec),
        InstrumentKind::Dancer => dancer::preview(ui, spec),
        InstrumentKind::AcousticDrums => tympanum::preview(ui, spec), // r40:p3
        InstrumentKind::Resonator => fides::preview(ui, spec),        // r41:contract
        InstrumentKind::BowedString => arcus::preview(ui, spec),      // r42:contract
        InstrumentKind::Reed => halitus::preview(ui, spec),           // r51:sax
    }
}

/// `--editor <instrument>`: the settings a kind's screenshot is taken with.
pub fn demo_setup(app: &mut CantusApp, track: TrackId, kind: InstrumentKind) {
    match kind {
        InstrumentKind::Wavetable => wavetable::demo_setup(app, track),
        InstrumentKind::Analog => analog::demo_setup(app, track),
        InstrumentKind::Fm => fm::demo_setup(app, track),
        InstrumentKind::Sampler => sampler::demo_setup(app, track),
        InstrumentKind::Bass => bass::demo_setup(app, track),
        InstrumentKind::ElectricPiano => epiano::demo_setup(app, track),
        InstrumentKind::Organ => organ::demo_setup(app, track),
        InstrumentKind::Chorda => chorda::demo_setup(app, track),
        InstrumentKind::Dancer => dancer::demo_setup(app, track),
        InstrumentKind::AcousticDrums => tympanum::demo_setup(app, track), // r40:p3
        InstrumentKind::Resonator => fides::demo_setup(app, track),        // r41:contract
        InstrumentKind::BowedString => arcus::demo_setup(app, track),      // r42:contract
        InstrumentKind::Reed => halitus::demo_setup(app, track),           // r51:sax
    }
}

/// For screenshots and tests with no engine: what a playing engine would report.
pub fn demo_feed(app: &mut CantusApp, kind: InstrumentKind) {
    match kind {
        InstrumentKind::Wavetable => wavetable::demo_feed(app),
        InstrumentKind::Analog => analog::demo_feed(app),
        InstrumentKind::Fm => fm::demo_feed(app),
        InstrumentKind::Sampler => sampler::demo_feed(app),
        InstrumentKind::Bass => bass::demo_feed(app),
        InstrumentKind::ElectricPiano => epiano::demo_feed(app),
        InstrumentKind::Organ => organ::demo_feed(app),
        InstrumentKind::Chorda => chorda::demo_feed(app),
        InstrumentKind::Dancer => dancer::demo_feed(app),
        InstrumentKind::AcousticDrums => tympanum::demo_feed(app), // r40:p3
        InstrumentKind::Resonator => fides::demo_feed(app),        // r41:contract
        InstrumentKind::BowedString => arcus::demo_feed(app),      // r42:contract
        InstrumentKind::Reed => halitus::demo_feed(app),           // r51:sax
    }
}

/// The device hue: the function of each instrument's main section (ADR 0024 §8).
pub fn hue(kind: InstrumentKind) -> Function {
    match kind {
        InstrumentKind::Analog | InstrumentKind::Organ | InstrumentKind::Chorda => Function::Tone,
        InstrumentKind::Dancer => Function::Mod,
        _ => Function::Source,
    }
}

/// The function family of a modulation source, for its chip's bar and the rings it draws.
pub fn source_family(tag: &str) -> Function {
    if tag.starts_with("env") {
        Function::Dynamics
    } else if tag.starts_with("lfo") || tag.starts_with("macro") {
        Function::Mod
    } else if tag.starts_with("mpe") {
        Function::Space
    } else if matches!(tag, "mw" | "at" | "pb" | "expr" | "sus") {
        Function::Output
    } else {
        Function::Source
    }
}

// ---- the window ----------------------------------------------------------------------------

/// The three views, as the header's segmented control names them.
const VIEWS: [Src<'static>; 3] = [
    Src::Key("inst.view.play"),
    Src::Key("inst.view.edit"),
    Src::Key("inst.view.matrix"),
];

/// The dancer's two: it has no connections to show in a matrix (its numbers are reached by
/// automation, modulators and MIDI learn).
const DANCER_VIEWS: [Src<'static>; 2] = [Src::Key("inst.view.play"), Src::Key("inst.view.edit")];

fn view_index(v: View) -> usize {
    match v {
        View::Play => 0,
        View::Edit => 1,
        View::Matrix => 2,
        View::Mixer => 0, // r40:chorda-src — only where the kind has a mixer (`MIXER_VIEWS`)
        View::Voicing => 1, // r42:chorda-presets — Edit's second page (Chorda's)
    }
}

// r40:chorda-src — the instrument's mixer (ADR 0123, 0125).
/// The four of an instrument with its own mixer: Play · Mixer · Edit · Matrix.
const MIXER_VIEWS: [Src<'static>; 4] = [
    Src::Key("inst.view.play"),
    Src::Key("inst.view.mixer"),
    Src::Key("inst.view.edit"),
    Src::Key("inst.view.matrix"),
];
const MIXER_ORDER: [View; 4] = [View::Play, View::Mixer, View::Edit, View::Matrix];

// r40:integration — Tympanum's three, as the approved design names them: Kit (the frame's
// Play) · Mixer · Matrix. It has no Edit view of its own.
const TYMPANUM_VIEWS: [Src<'static>; 3] = [
    Src::Key("tympanum.view.kit"),
    Src::Key("tympanum.view.mixer"),
    Src::Key("inst.view.matrix"),
];
const TYMPANUM_ORDER: [View; 3] = [View::Play, View::Mixer, View::Matrix];

/// Whether a kind's editor has a Mixer view: Chorda and Tympanum (its named outputs).
pub fn has_mixer(kind: InstrumentKind) -> bool {
    matches!(kind, InstrumentKind::Chorda | InstrumentKind::AcousticDrums)
}

/// The views the header offers for `kind` and the index of `v` among them.
fn views_of(kind: InstrumentKind, v: View) -> (&'static [Src<'static>], usize) {
    if kind == InstrumentKind::Dancer {
        (&DANCER_VIEWS[..], view_index(v).min(1))
    } else if kind == InstrumentKind::AcousticDrums {
        let i = TYMPANUM_ORDER.iter().position(|x| *x == v).unwrap_or(0);
        (&TYMPANUM_VIEWS[..], i)
    } else if has_mixer(kind) {
        // r42:chorda-presets — Chorda's voicing is a page of its Edit (the switch at the
        // view's top): the header keeps four, Edit lit for both.
        let v = if v == View::Voicing { View::Edit } else { v };
        let i = MIXER_ORDER.iter().position(|x| *x == v).unwrap_or(0);
        (&MIXER_VIEWS[..], i)
    } else {
        (&VIEWS[..], view_index(v))
    }
}

/// The view the header's `i`-th segment is, for `kind`.
fn view_at(kind: InstrumentKind, i: usize) -> View {
    if kind == InstrumentKind::AcousticDrums {
        return TYMPANUM_ORDER.get(i).copied().unwrap_or(View::Play);
    }
    if has_mixer(kind) {
        return MIXER_ORDER.get(i).copied().unwrap_or(View::Play);
    }
    match i {
        1 => View::Edit,
        2 => View::Matrix,
        _ => View::Play,
    }
}

/// Whether the keyboard card shows: the user's choice, or Play view by default.
pub fn keyboard_shown(app: &CantusApp) -> bool {
    app.inst.keyboard.unwrap_or_else(|| match app.inst.view {
        View::Play => true,
        // r51:halitus — its Edit is a board with the keyboard under it.
        View::Edit => {
            let track = app.inst.open.and_then(|t| app.project().track(t));
            let kind = track.and_then(|t| t.instrument.native()).map(|n| n.kind);
            kind == Some(InstrumentKind::Reed) && halitus::front::on()
        }
        _ => false,
    })
}

/// The open editor hosted in `ui` at its natural size from `ui`'s top-left, standing in for
/// the workspace tab it lives in: what a test or a screenshot draws. The app calls
/// [`window`], and the workspace hosts it.
pub fn window_in(app: &mut CantusApp, ui: &mut egui::Ui) {
    if let Some(track) = app.inst.open {
        let k = Shell::new(("inst", track.0)).scale(ui.ctx());
        let kind = app.native_of(track).map(|n| n.kind);
        host(
            ui,
            editor_id(track),
            kind.map_or(shell::INSTRUMENT, editor_size) * k,
        );
    }
    window(app, ui.ctx());
}

/// An instrument editor's size at 100 %: the shell's, or more where one of its views lays
/// itself out whole only in more — Chorda's Mixer, Tympanum's Kit and Mixer (fx/final:
/// opened at the shell's 1 040 × 680 they scrolled, cut at the window's edge). It opens at
/// this size; a size the user gave it is kept apart (`workspace_device::place_of`).
pub fn editor_size(kind: InstrumentKind) -> egui::Vec2 {
    let least = match kind {
        InstrumentKind::Chorda => crate::views::inst::chorda_source::mixer::MIN,
        InstrumentKind::AcousticDrums => crate::views::inst::tympanum::KIT_MIN.max(egui::vec2(
            crate::views::inst::tympanum::MIXER_MIN_W,
            crate::views::inst::tympanum::MIXER_MIN_H,
        )),
        _ => egui::Vec2::ZERO,
    };
    size_for(least)
}

/// The editor's size at 100 % whose view gets `least` points: the shell's, or `least` with
/// the header, the footer and the ground's padding around it ([`shell::grid_room`] — fx/final:
/// left out, Tympanum's Kit had 624 of its 640 and scrolled, its cards cut at the foot).
pub fn size_for(least: egui::Vec2) -> egui::Vec2 {
    if least == egui::Vec2::ZERO {
        return shell::INSTRUMENT;
    }
    let chrome = egui::vec2(0.0, shell::HEADER + shell::FOOTER);
    shell::INSTRUMENT.max(least + chrome + shell::grid_room())
}

/// The width of a matrix row's *On* button at 100 %: 56 points, or more when its word in
/// the worn face's capitals and its switch need it (r41:no-elision: "ACTIVA" in Fides's
/// face was cut to "AC…" in Spanish).
fn on_width(ui: &egui::Ui) -> f32 {
    let s = Style::current();
    let word = Text::key("mod.on", Role::Label, egui::Color32::TRANSPARENT).caps(true);
    let w = ktext::measure(ui.ctx(), &word, s.t.text_scale).x;
    // The cap's padding, its switch's slot and the gap to the word (`kit::led::button`).
    56f32.max(w + 6.0 + kit::skin::switches::slot_w(s.skin.switch) + 5.0 + 6.0 + 2.0)
}

/// [`window_in`] with the editor's body `size` points (a review's shot of a whole view, taller
/// than the window). r37:piano
pub fn window_in_sized(app: &mut CantusApp, ui: &mut egui::Ui, size: egui::Vec2) {
    if let Some(track) = app.inst.open {
        host(ui, editor_id(track), size);
    }
    window(app, ui.ctx());
}

/// The instrument editor's device id: its tab in the workspace.
pub fn editor_id(track: TrackId) -> egui::Id {
    egui::Id::new(("inst-editor", track.0))
}

/// Give the device `id` a body of `size` at `ui`'s top-left this frame, as the workspace
/// gives a tab's body: register it, then record where it draws.
pub(crate) fn host(ui: &mut egui::Ui, id: egui::Id, size: egui::Vec2) {
    use crate::views::workspace_device::{record_body, DeviceWindow};
    let ctx = ui.ctx().clone();
    let _ = DeviceWindow::new("").id(id).show(&ctx, |_| ());
    let rect = Rect::from_min_size(ui.max_rect().min, size);
    let body = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    record_body(&ctx, id.value(), &body);
}

/// The window for the open editor, drawn every frame while one is open: the kit's shell in
/// a device tab of the workspace (docked by default, floating by choice).
pub fn window(app: &mut CantusApp, ctx: &egui::Context) {
    let Some(track) = app.inst.open else {
        return;
    };
    let Some(spec) = app.native_of(track) else {
        app.close_inst_editor();
        return;
    };
    if crate::views::workspace_device::keyboard_toggle_requested(ctx) {
        app.inst.keyboard = Some(!keyboard_shown(app));
    }
    // r49:tympanum — the stage's sheet on Tympanum's own face, its classic one otherwise.
    let skin = if spec.kind == InstrumentKind::AcousticDrums {
        tympanum::face::skin()
    } else {
        crate::kit::skin::of_instrument(spec.kind)
    };
    let shell = Shell::new(("inst", track.0)).skin(skin);
    let k = crate::views::device_chrome::fit_scale(ctx, &shell, editor_size(spec.kind));
    let size = editor_size(spec.kind) * k;
    // The narrowest window it allows stays the shell's three quarters (it scrolls there).
    let least = shell::INSTRUMENT * 0.75 * k;
    let track_name = app
        .project()
        .track(track)
        .map(|t| t.name.clone())
        .unwrap_or_default();
    let name = t(spec.kind.name_key());
    let context = format!("({track_name})");
    let preset_name = app
        .inst
        .preset
        .get(&track)
        .cloned()
        .unwrap_or_else(|| t("inst.preset.init"));
    // r40:tymp-ui — Tympanum's header as the approved design sets it: the track's name
    // without brackets, and the preset well naming the kit before the mix's preset.
    let (context, preset_name) = if spec.kind == InstrumentKind::AcousticDrums {
        tympanum::header_words(&spec, &track_name, app.inst.preset.get(&track))
    } else {
        (context, preset_name)
    };
    let on_b = app.inst.on_b(track);
    let undo = (app.bus.can_undo(), app.bus.can_redo());
    let key = editor_id(track).value();
    let header = Header {
        name: &name,
        context: &context,
        hue: hue(spec.kind),
        preset: Some(Preset {
            name: &preset_name,
            modified: false,
            favourite: false,
            width: crate::kit::shell::preset_w(ctx, &preset_name, false), // r45:polish
        }),
        ab: Some(if on_b { Ab::B } else { Ab::A }),
        undo: Some(undo),
        views: Some(views_of(spec.kind, app.inst.view)), // r40:chorda-src
        views_w: 0.0,
        bypassed: None,
        help: false,
        name_w: 0.0,
        window: Some(crate::views::device_chrome::ctl(
            ctx,
            key,
            "swap.tip.instrument",
        )),
    };
    // The dancer makes no sound: no voices, no output meter — what it dances, and where.
    let dancer = spec.kind == InstrumentKind::Dancer;
    let (chip_strings, chip_tips) = if dancer {
        dancer::footer_chips(app, track)
    } else {
        footer_chips(app, &spec)
    };
    let chips: Vec<&str> = chip_strings.iter().map(String::as_str).collect();
    let footer = Footer {
        chips: &chips,
        meter: (!dancer).then(|| track_levels(app, track)),
    };

    // r37:library — before the window draws: a face's own menu key opens its list in there,
    // and the click that opens it is not one elsewhere.
    let opened_before = app.inst.popup;
    let mut open = true;
    let mut events = Vec::new();
    let mut parts = None;
    let shown = crate::views::workspace_device::DeviceWindow::new(format!("{name} {context}"))
        .id(editor_id(track))
        .open(&mut open)
        .default_size(size)
        .min_size(least)
        .whole_size(size)
        .scale(shell.chosen_scale(ctx), k)
        .hue(hue(spec.kind))
        .emblem(crate::kit::glyph::emblem(shell.skin.key))
        .show(ctx, |ui| {
            let rect = ui.max_rect();
            let out = shell.show(ui, &header, &footer, |ui, s, body_rect| {
                shell_body(app, ui, track, &spec, s, body_rect);
            });
            crate::views::workspace_device::note_shown(ctx, key, rect, out.header, out.window);
            // A chip that explains itself (Exemplar's memory): its tip on the help line.
            let hovered = ui.input(|i| i.pointer.hover_pos());
            if let Some(p) = hovered {
                for (r, tip) in out.chips.iter().zip(&chip_tips) {
                    if let (true, Some(tip)) = (r.contains(p), tip) {
                        crate::kit::hint::set_text(ctx, tip, "", crate::kit::hint::Caps::NONE);
                    }
                }
            }
            events = out.events;
            parts = Some(out.parts);
            rect
        });
    if !open {
        app.close_inst_editor();
        return;
    }
    let Some(rect) = shown else {
        return;
    };
    for ev in events {
        match ev {
            // The tab is the window: the dock moves it, not the header.
            Event::Move(_) => {}
            Event::View(i) => app.inst.view = view_at(spec.kind, i), // r40:chorda-src
            Event::Ab(ab) => {
                if (ab == Ab::B) != on_b {
                    app.toggle_inst_ab(track);
                }
            }
            Event::Undo => app.undo(),
            Event::Redo => app.redo(),
            Event::PresetPrev => step_preset(app, track, &spec, -1),
            Event::PresetNext => step_preset(app, track, &spec, 1),
            // Each list opens beside the part that opened it (GitHub issue #1).
            Event::PresetBrowse | Event::Menu => {
                app.inst.popup = Popup::Presets;
                app.inst.popup_from = parts.map(|p| match ev {
                    Event::Menu => p.menu,
                    _ => p.preset.unwrap_or(p.name),
                });
            }
            Event::More => {
                app.inst.popup = Popup::More;
                app.inst.popup_from = parts.map(|p| p.more);
            }
            Event::SizeMenu => {
                app.inst.popup = Popup::Sizes;
                // r45:looks - a Calm bar's size key is hidden when its ⋯ row asks: under ⋯.
                app.inst.popup_from =
                    parts.map(|p| if p.size.is_positive() { p.size } else { p.more });
            }
            Event::Scale(k) => shell.set_scale(ctx, k),
            Event::Favourite | Event::Help | Event::Bypass => {}
            // The window's own buttons (round 20).
            Event::Close | Event::Minimise | Event::Maximise | Event::Swap | Event::Pin => {
                use crate::views::device_chrome::{on_event, Asked};
                let swap = crate::picker::PickPurpose::ReplaceInstrument { track };
                if on_event(app, ctx, key, ev, swap) == Asked::Close {
                    app.close_inst_editor();
                    return;
                }
            }
        }
    }
    if app.inst.popup != opened_before {
        app.inst.popup_pass = ctx.cumulative_pass_nr(); // r37:library
    }
    popups(app, ctx, track, &spec, &shell, rect, parts, k);
    // An open editor shows live state (lit keys, envelopes, meters): through the ticker,
    // at its 60 Hz, never at the monitor's full rate.
    ticker::moving(ctx, Reason::Live);
}

/// The body: the bands claim the bottom, the view fills the rest.
fn shell_body(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    body_rect: Rect,
) {
    let mut grid = shell::Grid::new(body_rect, s);
    // The dancer has no macros, controllers or keyboard to show (its pads are its keys):
    // no bands, the stage takes the room.
    // r40:tymp-ui — Tympanum's views fill the body as the approved design lays them out:
    // its pieces are its keys, its Matrix view its modulation.
    // r40:chorda-src — an instrument's Mixer is its desk: no bands under it (the design);
    // Chorda's Play view lays its own keyboard out under the piano (no macro or modulation
    // rows there: the Edit view keeps them).
    let mixer_shown = (app.inst.view == View::Mixer && has_mixer(spec.kind))
        || (app.inst.view == View::Play && spec.kind == InstrumentKind::Chorda);
    // r51:faces3 — Exemplar's station face lays its macros and sources out itself, at its
    // foot beside the zone's inspector (the approved board); the keyboard docks under it.
    let station = spec.kind == InstrumentKind::Sampler
        && app.inst.view == View::Edit
        && sampler::station::on();
    // r51:faces4 — Fides's plan lays the bands out itself, in the bench's dress (the board).
    let plan =
        spec.kind == InstrumentKind::Resonator && app.inst.view == View::Play && fides::plan::on();
    // r51:faces4 — Lamina's tine face too.
    let tine = spec.kind == InstrumentKind::ElectricPiano
        && app.inst.view == View::Play
        && epiano::tine::on();
    // r51:faces5 — Calor's chain too.
    let chain =
        spec.kind == InstrumentKind::Analog && app.inst.view == View::Play && analog::chain::on();
    // r51:faces5 — Gravis's bass too.
    let amp = spec.kind == InstrumentKind::Bass && app.inst.view == View::Play && bass::amp::on();
    // r51:faces5 — Unda's frame too.
    let unda = spec.kind == InstrumentKind::Wavetable
        && app.inst.view == View::Play
        && wavetable::front::on();
    // r51:faces5 — Modulus's algorithm too.
    let algo = spec.kind == InstrumentKind::Fm && app.inst.view == View::Play && fm::algo::on();
    // r51:faces7 — Arcus's bow too: its bands in the face's maple.
    let bow = spec.kind == InstrumentKind::BowedString
        && app.inst.view == View::Play
        && arcus::front::on();
    // r51:faces7 — Chorda's music desk too (its Play view had no bands already).
    let desk =
        spec.kind == InstrumentKind::Chorda && app.inst.view == View::Play && chorda::desk::on();
    // r51:faces7 — Organum's console too.
    let console =
        spec.kind == InstrumentKind::Organ && app.inst.view == View::Play && organ::console::on();
    // r51:halitus — Halitus's stage too, in Play and in Edit.
    let reed = spec.kind == InstrumentKind::Reed
        && matches!(
            app.inst.view,
            View::Play | View::Edit | View::Mixer | View::Voicing
        )
        && halitus::front::on();
    let bands = (!matches!(
        spec.kind,
        InstrumentKind::Dancer | InstrumentKind::AcousticDrums
    ) && !mixer_shown
        && !station
        && !plan
        && !tine
        && !chain
        && !amp
        && !unda
        && !algo
        && !bow
        && !reed
        && !console)
        .then(|| Bands {
            macros_open: !app.inst.macros_closed,
            mods_open: !app.inst.mods_closed,
            keyboard: keyboard_shown(app),
        });
    let br = bands.as_ref().map(|bands| {
        let mut br = shell::layout_bands(&mut grid, s, bands);
        // r45:polish — the macro card as wide as its macros, the modulation card beside it
        // as wide as its chips on one row (ADR 0175 rule 3: a full-width card held two knobs).
        let names = macro_names(spec, &macros_shown(spec));
        let need = macros_need(ui.ctx(), &s.function(Function::Mod), &names);
        let chips = spec
            .kind
            .sources()
            .iter()
            .filter(|tag| !tag.starts_with("macro"))
            .filter(|tag| modulation::source(tag).is_some())
            .count();
        shell::fit_macros(&mut br, s, need, chips, names.len() >= 4);
        br
    });
    // r49:tympanum — the new face's stage and walls reach the body's edges (its Matrix
    // keeps the ground's padding).
    let station_keys = (station && keyboard_shown(app)).then(|| {
        Rect::from_min_max(
            Pos2::new(body_rect.left(), body_rect.bottom() - shell::KEYBOARD * s.k),
            body_rect.max,
        )
    });
    // r51:faces4 — Fides's plan too.
    let area = if (spec.kind == InstrumentKind::AcousticDrums
        && app.inst.view != View::Matrix
        && tympanum::face::on())
        || plan
        || tine
        || chain
        || amp
        || desk
        || unda
        || algo
        || bow
        || reed
        || console
    {
        body_rect
    } else if station {
        // r51:faces3 — the station's case reaches the body's edges.
        let mut a = body_rect;
        if let Some(kr) = station_keys {
            a.max.y = kr.top();
        }
        a
    } else {
        grid.rest()
    };
    let mut view = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(area)
            .id_salt(("inst-view", track.0)),
    );
    view.set_clip_rect(area);
    // The dancer has no Matrix: shown as Edit.
    let shown = match app.inst.view {
        View::Matrix if spec.kind == InstrumentKind::Dancer => View::Edit,
        // r40:chorda-src — a kind without a mixer shows Play.
        View::Mixer if !has_mixer(spec.kind) => View::Play,
        // r40:integration — Tympanum has no Edit view: shown as its Kit.
        View::Edit if spec.kind == InstrumentKind::AcousticDrums => View::Play,
        // r42:chorda-presets — the voicing view is Chorda's: another kind shows its Edit.
        View::Voicing if spec.kind != InstrumentKind::Chorda => match spec.kind {
            InstrumentKind::AcousticDrums => View::Play,
            _ => View::Edit,
        },
        v => v,
    };
    // r42 fix4-narrow — below the room a view was laid out for, it scrolls instead of
    // squeezing its cards over each other (the narrowest window cut and stacked Calor's,
    // Bassus's and others' cards; Exemplar reflows instead).
    let least = least_view(spec.kind, shown, s, bands.as_ref());
    match shown {
        // r51:faces4 — Fides's plan: the board in the window.
        View::Play if plan => fides::plan::view(app, &mut view, track, spec, s, area),
        // r51:faces4 — Lamina's tine face: the board in the window.
        View::Play if tine => epiano::tine::view(app, &mut view, track, spec, s, area),
        // r51:faces5 — Calor's chain: the board in the window.
        View::Play if chain => analog::chain::view(app, &mut view, track, spec, s, area),
        // r51:faces5 — Gravis's bass: the board in the window.
        View::Play if amp => bass::amp::view(app, &mut view, track, spec, s, area),
        // r51:faces5 — Unda's frame: the board in the window.
        View::Play if unda => wavetable::front::view(app, &mut view, track, spec, s, area),
        // r51:faces5 — Modulus's algorithm: the board in the window.
        View::Play if algo => fm::algo::view(app, &mut view, track, spec, s, area),
        // r51:faces7 — Arcus's bow: the board in the window.
        View::Play if bow => arcus::front::view(app, &mut view, track, spec, s, area),
        // r51:halitus — the saxophone on its stage, and Edit's board: in the window.
        View::Play if reed => halitus::front::view(app, &mut view, track, spec, s, area, false),
        View::Edit if reed => halitus::front::view(app, &mut view, track, spec, s, area, true),
        // r51:faces7 — Chorda's music desk: the board in the window.
        View::Play if desk => chorda::desk::view(app, &mut view, track, spec, s, area),
        // r51:faces7 — Organum's console: the board in the window.
        View::Play if console => organ::console::view(app, &mut view, track, spec, s, area),
        View::Play if least.x > area.width() + 0.5 || least.y > area.height() + 0.5 => {
            egui::ScrollArea::new([least.x > area.width() + 0.5, least.y > area.height() + 0.5])
                .id_salt(("inst-play", track.0))
                .show(&mut view, |ui| {
                    let size = area.size().max(least);
                    let (rect, _) = ui.allocate_exact_size(size, egui::Sense::hover());
                    let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(rect));
                    play(app, &mut inner, track, spec, s)
                });
        }
        View::Play => play(app, &mut view, track, spec, s),
        // r51:faces3 — Exemplar's station: the board in the window, the instrument's cards
        // under it (the face scrolls them itself).
        View::Edit if station => sampler::station::view(app, &mut view, track, spec, s, area),
        // r37:finish — the Edit view lays its sections out in at least `BODY_MIN` and
        // scrolls when the window is shorter (a short window crushed sections to their
        // headers and cut their labels).
        View::Edit => {
            egui::ScrollArea::new([least.x > area.width() + 0.5, true])
                .id_salt(("inst-edit", track.0))
                .show(&mut view, |ui| {
                    at_least(ui, s, least.x, |ui| body(app, ui, track, spec, s))
                });
        }
        // r42:chorda-presets — Chorda's voicing by hand: its groups' cards, scrolled.
        View::Voicing => {
            egui::ScrollArea::vertical()
                .id_salt(("inst-voicing", track.0))
                .show(&mut view, |ui| chorda::voicing(app, ui, track, spec, s));
        }
        View::Matrix => {
            egui::ScrollArea::vertical()
                .id_salt(("inst-matrix", track.0))
                .show(&mut view, |ui| matrix(app, ui, track, spec, s));
        }
        // r40:chorda-src — the instrument's own mixer; Tympanum's arm wired by the integrator.
        View::Mixer => match spec.kind {
            InstrumentKind::Chorda => {
                crate::views::inst::chorda_source::mixer(app, &mut view, track, spec, s)
            }
            InstrumentKind::AcousticDrums => tympanum::mixer(app, &mut view, track, spec, s),
            _ => play(app, &mut view, track, spec, s),
        },
    }
    if let Some(kr) = station_keys {
        keyboard_band(app, ui, track, s, kr);
    }
    let Some(br) = br else {
        return;
    };
    macro_band(app, ui, track, spec, s, br.macros);
    mod_band(app, ui, track, spec, s, br.mods);
    if let Some(kr) = br.keyboard {
        keyboard_band(app, ui, track, s, kr);
    }
}

/// The room an instrument's view was laid out for, at this style's scale: the room it has in
/// the shell's own size with the same bands under it. // r42 fix4-narrow
fn designed_view(s: &Style, bands: Option<&Bands>) -> egui::Vec2 {
    let size = shell::INSTRUMENT * s.k;
    let body = Rect::from_min_size(
        Pos2::ZERO,
        egui::vec2(size.x, size.y - (shell::HEADER + shell::FOOTER) * s.k),
    );
    let mut grid = shell::Grid::new(body, s);
    if let Some(b) = bands {
        shell::layout_bands(&mut grid, s, b);
    }
    grid.rest().size()
}

/// The least room `view` of `kind` lays itself out in, at this style's scale (zero where it
/// has none): below it the view scrolls, never squeezes. The views whose cards would cut
/// or cross in less — the width or the height they were laid out for — keep it; Exemplar
/// flows its cards into more rows instead, and Chorda and Tympanum size their own.
/// r42 fix4-narrow
fn least_view(kind: InstrumentKind, view: View, s: &Style, bands: Option<&Bands>) -> egui::Vec2 {
    let designed = designed_view(s, bands);
    let (w, h) = keeps_designed(kind, view);
    egui::vec2(
        if w { designed.x } else { 0.0 },
        if h { designed.y } else { 0.0 },
    )
}

/// Whether `view` of `kind` keeps the width and the height it was laid out for (and scrolls
/// in less) — [`least_view`]'s table. r42 fix4-narrow
pub fn keeps_designed(kind: InstrumentKind, view: View) -> (bool, bool) {
    use InstrumentKind as K;
    match (kind, view) {
        // Exemplar flows its cards into more rows: only its height is kept.
        (K::Sampler, View::Play) => (false, true),
        (K::Sampler | K::Chorda | K::AcousticDrums, _) => (false, false),
        (_, View::Play) => (true, true),
        (_, View::Edit) => (true, false),
        _ => (false, false),
    }
}

/// The least height an instrument's Play or Edit view lays its sections out in, at 100 %:
/// below it the view scrolls instead of crushing them. // r37:finish
pub const BODY_MIN: f32 = 600.0;

/// Run `f` in a child as wide as `ui` and as tall as `ui`'s room or [`BODY_MIN`], whichever
/// is more, the height allocated so the scroll area around it scrolls. // r37:finish
fn at_least(ui: &mut egui::Ui, s: &Style, least_w: f32, f: impl FnOnce(&mut egui::Ui)) {
    let w = ui.available_width().max(least_w);
    let h = ui.available_height().max(BODY_MIN * s.k);
    let (rect, _) = ui.allocate_exact_size(egui::vec2(w, h), egui::Sense::hover());
    let mut inner = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    f(&mut inner);
    // A body that laid out more than that (a long card list) still scrolls to its end.
    let more = inner.min_rect().bottom() - rect.bottom();
    if more > 0.5 {
        ui.allocate_space(egui::vec2(w, more));
    }
}

/// The footer's chips: voices, steals, and what an instrument adds of its own — and, for
/// each, the tip its hover shows on the help line, when it has one.
fn footer_chips(app: &CantusApp, spec: &NativeSpec) -> (Vec<String>, Vec<Option<String>>) {
    let tel = app.inst_telemetry();
    let mut out = vec![tf(
        "inst.voices",
        &[
            ("n", &format!("{}", tel[TEL_VOICES] as u32)),
            ("of", &format!("{}", tel[TEL_POLYPHONY] as u32)),
        ],
    )];
    if tel[TEL_STOLEN] > 0.0 {
        out.push(tf(
            "inst.stolen",
            &[("n", &format!("{}", tel[TEL_STOLEN] as u32))],
        ));
    }
    let mut tips = vec![None; out.len()];
    if spec.kind == InstrumentKind::Sampler {
        sampler::chips(&tel, sampler::loading(app, spec), &mut out, &mut tips);
    }
    (out, tips)
}

/// The track's own output as the footer's meter shows it.
fn track_levels(app: &CantusApp, track: TrackId) -> crate::kit::meter::Levels {
    let i = app.project().tracks.iter().position(|t| t.id == track);
    let peak = i
        .map(|i| app.engine.meters().tracks.get(i).copied().unwrap_or(0.0))
        .unwrap_or(0.0);
    let db = cantus_core::linear_to_db(peak.max(1e-6));
    crate::kit::meter::Levels {
        level: [db, db],
        hold: [db, db],
    }
}

/// The factory presets then the user's, as the ‹ › steppers walk them.
fn preset_list(kind: InstrumentKind) -> Vec<(String, NativeSpec)> {
    let mut all: Vec<(String, NativeSpec)> = factory_presets(kind)
        .iter()
        .map(|p| (t(p.label_key), preset_spec(kind, p)))
        .collect();
    all.extend(user_presets(kind));
    all
}

/// Step to the previous or next preset, as one undo step.
fn step_preset(app: &mut CantusApp, track: TrackId, spec: &NativeSpec, by: i32) {
    let list = preset_list(spec.kind);
    if list.is_empty() {
        return;
    }
    let current = app.inst.preset.get(&track);
    let at = current
        .and_then(|c| list.iter().position(|(n, _)| n == c))
        .map(|i| i as i32)
        .unwrap_or(if by > 0 { -1 } else { 0 });
    let n = list.len() as i32;
    let i = (at + by).rem_euclid(n) as usize;
    let (name, preset) = &list[i];
    app.apply_inst_spec(track, preset, "cmd.fx_preset");
    app.inst.preset.insert(track, name.clone());
}

// ---- the header's pop-ups ------------------------------------------------------------------

fn check(on: bool) -> crate::kit::menu::Check {
    if on {
        crate::kit::menu::Check::On
    } else {
        crate::kit::menu::Check::Off
    }
}

fn entry<'a>(label: Src<'a>, check: crate::kit::menu::Check) -> crate::kit::menu::Item<'a> {
    crate::kit::menu::Item::Action {
        label,
        check,
        shortcut: None,
        submenu: false,
        enabled: true,
    }
}

/// The ⋯ menu (the bands), the preset list and the sizes, each beside the control that
/// opened it (GitHub issue #1: they opened at the window's right edge, far from the preset
/// well, on a sheet a bare area never painted — transparent in Slate).
#[allow(clippy::too_many_arguments)]
fn popups(
    app: &mut CantusApp,
    ctx: &egui::Context,
    track: TrackId,
    spec: &NativeSpec,
    shell: &Shell,
    rect: Rect,
    parts: Option<shell::HeaderRects>,
    k: f32,
) {
    use crate::kit::menu::{Check, Item};
    let popup = app.inst.popup;
    if popup == Popup::None {
        return;
    }
    // Round 32, skin builder: the menus wear the unit's face, as an effect's do (they run
    // after the shell took its face off).
    let _worn = crate::kit::skin::wear(shell.skin);
    let presets = preset_list(spec.kind);
    let percents: Vec<String> = shell::SCALES
        .iter()
        .map(|s| format!("{:.0} %", s * 100.0))
        .collect();
    // r45:looks - the Calm bar's hidden keys, after the window's own rows (ADR 0177 section 4).
    let calm = crate::views::device_chrome::calm_rows(
        Some(app.inst.on_b(track)),
        true,
        Some(&crate::views::device_chrome::ctl(
            ctx,
            editor_id(track).value(),
            "swap.tip.instrument",
        )),
    );
    let items: Vec<Item<'_>> = match popup {
        Popup::More => {
            let mut v = vec![
                entry(Src::Key("inst.more.keyboard"), check(keyboard_shown(app))),
                entry(Src::Key("inst.more.macros"), check(!app.inst.macros_closed)),
                entry(Src::Key("inst.more.mods"), check(!app.inst.mods_closed)),
            ];
            if !calm.is_empty() {
                v.push(Item::Separator); // r45:looks
                v.extend(
                    calm.iter()
                        .map(|(key, _)| entry(Src::Key(key), Check::None)),
                );
            }
            // r49:tympanum — the face it wears (ADR 0190); r51:faces3 — any instrument's.
            if let Some((unit, _, name)) =
                face_of(spec.kind).filter(|_| crate::kit::skin::enabled())
            {
                let classic = crate::views::fx::unit_view::face::classic(unit);
                v.push(Item::Band(Src::Key("face.band")));
                v.push(entry(Src::Key(name), Check::Radio(!classic)));
                v.push(entry(Src::Key("face.classic"), Check::Radio(classic)));
            }
            v
        }
        Popup::Presets => {
            let current = app.inst.preset.get(&track).cloned().unwrap_or_default();
            let mut v = vec![
                entry(Src::Key("preset.browse"), Check::None), // r37:library
                Item::Band(Src::Key("preset.factory")),
            ];
            v.extend(
                presets
                    .iter()
                    .map(|(n, _)| entry(Src::Str(n), Check::Radio(*n == current))),
            );
            v
        }
        Popup::Sizes => {
            // The step chosen, not the one shown when the window is fitted to the screen.
            let now = shell.chosen_scale(ctx);
            percents
                .iter()
                .zip(shell::SCALES)
                .map(|(p, s)| entry(Src::Str(p), Check::Radio((s - now).abs() < 0.01)))
                .collect()
        }
        Popup::None => Vec::new(),
    };
    // The opener: the part that opened it, else the header's preset well (a list opened
    // by a key, or by a test, with no part to name), else the header's middle.
    let opener = app
        .inst
        .popup_from
        .or_else(|| parts.map(|p| p.preset.unwrap_or(p.name)))
        .unwrap_or_else(|| {
            Rect::from_min_size(rect.center_top(), egui::vec2(1.0, shell::HEADER * k))
        });
    let s = crate::kit::Style::current();
    let width = (250.0 * k).max(crate::kit::menu::width(ctx, &items, &s));
    let h = crate::kit::menu::height_in(&items, &s);
    let sheet = crate::kit::automate::frame();
    let edge = sheet.total_margin().sum();
    // The ⋯ and size keys sit at the header's right: their lists end at the key's right
    // edge; the preset well's list starts at its left edge.
    let anchor = match popup {
        Popup::More | Popup::Sizes => Pos2::new(opener.right() - width - edge.x, opener.bottom()),
        _ => opener.left_bottom(),
    };
    let (at, room) =
        crate::kit::menu::place(ctx.content_rect(), anchor, opener, h + edge.y, s.d(24.0));
    let room = (room - edge.y).max(s.d(48.0));
    let area = egui::Area::new(egui::Id::new(("inst-popup", track.0)))
        .order(egui::Order::Foreground)
        .fixed_pos(at)
        .constrain(true)
        .show(ctx, |ui| {
            sheet
                .show(ui, |ui| {
                    egui::ScrollArea::vertical()
                        .id_salt("inst-popup-scroll")
                        .max_height(room)
                        .min_scrolled_height(room.min(h))
                        .show(ui, |ui| crate::kit::widgets::menu_list(ui, &items, width))
                        .inner
                })
                .inner
        });
    let (_, clicks) = area.inner;
    // The whole sheet is the menu's: a press on its edge or its scroll bar is not elsewhere.
    let sheet_rect = area.response.rect;
    let chosen = clicks.clicked.or(clicks.toggled);
    if let Some(i) = chosen {
        match popup {
            Popup::More => match i {
                0 => app.inst.keyboard = Some(!keyboard_shown(app)),
                1 => app.inst.macros_closed = !app.inst.macros_closed,
                2 => app.inst.mods_closed = !app.inst.mods_closed,
                // r45:looks - a Calm row (after the separator): its key's event.
                _ => {
                    // r49:tympanum — past the Calm rows, the face's band and its two.
                    let face_at = 3 + if calm.is_empty() { 0 } else { 1 + calm.len() };
                    let face = face_of(spec.kind).filter(|_| i > face_at);
                    if let Some((unit, new, _)) = face {
                        let id = if i == face_at + 1 {
                            new
                        } else {
                            crate::views::fx::unit_view::face::CLASSIC
                        };
                        app.set_unit_view(unit, id);
                    } else if let Some((_, ev)) = i.checked_sub(4).and_then(|j| calm.get(j)) {
                        crate::kit::shell::queue_event(ctx, shell.id, *ev);
                    }
                }
            },
            Popup::Presets => {
                if i == 0 {
                    // r37:library — the browser: styles, roles, search, audition (ADR 0101)
                    app.inst.popup = Popup::None;
                    app.inst.popup_from = None;
                    app.open_preset_browser(crate::preset_audition::Target::Track(track));
                    return;
                }
                if let Some((name, preset)) = i.checked_sub(2).and_then(|j| presets.get(j)) {
                    app.apply_inst_spec(track, preset, "cmd.fx_preset");
                    app.inst.preset.insert(track, name.clone());
                }
            }
            Popup::Sizes => {
                if let Some(s) = shell::SCALES.get(i) {
                    shell.set_scale(ctx, *s);
                }
            }
            Popup::None => {}
        }
    }
    // r37:library — not on the pass it opened: the click that opened it is not elsewhere
    let opening = app.inst.popup_pass == ctx.cumulative_pass_nr();
    let elsewhere = ctx.input(|i| {
        i.pointer.any_click()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !sheet_rect.contains(p))
    });
    if clicks.clicked.is_some() || (elsewhere && !opening) {
        app.inst.popup = Popup::None;
        app.inst.popup_from = None;
    }
}

/// r51:faces3 — an instrument with a face of its own (ADR 0190): its unit's name in the
/// settings' unit views, its face's view id and the ⋯ menu's name for it. *Classic* is the
/// other choice.
pub fn face_of(kind: InstrumentKind) -> Option<(&'static str, &'static str, &'static str)> {
    match kind {
        InstrumentKind::AcousticDrums => Some((
            tympanum::face::UNIT,
            tympanum::face::NEW,
            "face.tympanum.new",
        )),
        InstrumentKind::Sampler => Some((
            sampler::station::UNIT,
            sampler::station::NEW,
            "face.exemplar.new",
        )),
        // r51:faces4
        InstrumentKind::Resonator => Some((fides::plan::UNIT, fides::plan::NEW, "face.fides.new")),
        InstrumentKind::ElectricPiano => {
            Some((epiano::tine::UNIT, epiano::tine::NEW, "face.lamina.new"))
        }
        // r51:faces5
        InstrumentKind::Analog => Some((analog::chain::UNIT, analog::chain::NEW, "face.calor.new")),
        InstrumentKind::Bass => Some((bass::amp::UNIT, bass::amp::NEW, "face.gravis.new")),
        InstrumentKind::Wavetable => Some((
            wavetable::front::UNIT,
            wavetable::front::NEW,
            "face.unda.new",
        )),
        InstrumentKind::Fm => Some((fm::algo::UNIT, fm::algo::NEW, "face.modulus.new")),
        // r51:faces7
        InstrumentKind::BowedString => {
            Some((arcus::front::UNIT, arcus::front::NEW, "face.arcus.new"))
        }
        // r51:halitus
        InstrumentKind::Reed => Some((
            halitus::front::UNIT,
            halitus::front::NEW,
            "face.halitus.new",
        )),
        // r51:faces7
        InstrumentKind::Chorda => Some((chorda::desk::UNIT, chorda::desk::NEW, "face.chorda.new")),
        // r51:faces7
        InstrumentKind::Organ => Some((
            organ::console::UNIT,
            organ::console::NEW,
            "face.organum.new",
        )),
        _ => None,
    }
}

// ---- the bands -----------------------------------------------------------------------------

/// A macro's stored name as the band shows it: a locale key (a factory preset's, as
/// `fides.macro.decay`) in the window's language, any other name as it was typed.
/// r41:fides-all
pub fn macro_name(stored: &str) -> String {
    worded(1, stored, || macro_word(stored))
}

/// What [`macro_name`] shows, worked out once per name and language.
fn macro_word(stored: &str) -> String {
    if crate::i18n::has(crate::i18n::Locale::En, stored) {
        return crate::i18n::t(stored);
    }
    // A factory preset's English name ("Brightness", "Neck pickup") in the window's
    // language too (round 43, `polish`): the presets and the projects saved with them hold
    // the word, not a key.
    let mut key = String::from("macro.word.");
    let mut gap = false;
    for c in stored.chars() {
        if c.is_ascii_alphanumeric() {
            if gap && !key.ends_with('.') {
                key.push('_');
            }
            key.push(c.to_ascii_lowercase());
            gap = false;
        } else {
            gap = true;
        }
    }
    if crate::i18n::has(crate::i18n::Locale::En, &key) {
        crate::i18n::t(&key)
    } else {
        stored.to_string()
    }
}

/// The macro card: eight L knobs, each named and printed, each a modulation source you
/// drag by its name. The card's title collapses it.
fn macro_band(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    rect: Rect,
) {
    let open = !app.inst.macros_closed;
    let cr = kit::with_brush(&ui.painter_at(rect), |b| {
        shell::macro_card(b, rect, s, &[], open)
    });
    // r39:ux-a — the band's title says it folds (ADR 0109).
    let title = ui.interact(
        cr.title,
        ui.id().with(("macro-title", track.0)),
        egui::Sense::click(),
    );
    let title = crate::views::hint::said_with(title, || crate::i18n::t("ux.hint.fold_macros"));
    if title.clicked() {
        app.inst.macros_closed = open;
    }
    if !open {
        return;
    }
    let s = &s.function(Function::Mod);
    let k = s.k;
    let body = Rect::from_min_max(
        Pos2::new(rect.left() + 6.0 * k, cr.title.bottom() + 2.0 * k),
        Pos2::new(rect.right() - 6.0 * k, rect.bottom() - 2.0 * k),
    );
    let shown = macros_shown(spec); // r45:polish — shared with the card's width
    let d = KnobSize::L.diameter() * k;
    let names = macro_names(spec, &shown);
    let widths = macro_columns(ui.ctx(), s, body.width(), &names);
    let mut left = body.left();
    for ((&m, name), w) in shown.iter().zip(names).zip(widths) {
        let cell = Rect::from_min_size(Pos2::new(left, body.top()), egui::vec2(w, body.height()));
        left += w;
        let c = Pos2::new(cell.left() + d * 0.5 + 4.0 * k, cell.center().y);
        let knob_rect = Rect::from_center_size(c, egui::Vec2::splat(d + 6.0 * k));
        let key: &'static str = MACRO_KEYS[m];
        let mut v = spec.get(key);
        let mut rings = [(0.0, egui::Color32::TRANSPARENT); crate::views::modulator::MAX_RINGS];
        let w = wire(app, track, key, &mut v, (0.0, 1.0, false), s, &mut rings);
        let mut child = ui.new_child(egui::UiBuilder::new().max_rect(knob_rect));
        let (r, choice) = Param::new(&mut v, 0.0..=1.0, 0.0)
            .size(KnobSize::L)
            .name(&name)
            .style(*s)
            .rings(&rings[..w.n])
            .offers(w.on, w.automated, w.offer)
            .format(|v, b| {
                let _ = write!(b, "{:.0} %", v * 100.0);
            })
            .show_full(&mut child);
        wired(app, &w, choice, r.rect);
        if r.changed() {
            app.set_inst_value(track, key, v, true);
        }
        if r.drag_stopped() || r.double_clicked() {
            app.end_gesture();
        }
        // The name, above the value: drag it to use the macro as a source.
        let tx = c.x + d * 0.5 + 6.0 * k;
        let lr = Rect::from_min_max(
            Pos2::new(tx, c.y - 16.0 * k),
            Pos2::new(cell.right() - 4.0 * k, c.y),
        );
        let vr = Rect::from_min_max(
            Pos2::new(tx, c.y),
            Pos2::new(cell.right() - 4.0 * k, c.y + 16.0 * k),
        );
        let value = format!("{:.0} %", v * 100.0);
        kit::with_brush(&ui.painter_at(cell), |b| {
            let _ = ktext::paint(
                b,
                lr,
                &Text::new(&name, Role::Label, s.t.label)
                    .caps(true)
                    .align(egui::Align2::LEFT_CENTER)
                    .policy(Policy::Abbreviate),
                s.tk(),
            );
            let _ = ktext::paint(
                b,
                vr,
                &Text::new(&value, Role::Value, s.t.text).align(egui::Align2::LEFT_CENTER),
                s.tk(),
            );
        });
        drag_source(ui, lr, key);
    }
}

/// The macro band's columns: a quarter of the band each (or an eighth, all eight shown), and
/// more for a name that needs it — the knob, the name beside it whole, the room they leave
/// shared among the others (r42 fix4-narrow: at the narrowest window "BRIGHTNESS" was cut
/// to "BRIGHTN…" in a quarter while half the band stood empty).
fn macro_columns(ctx: &egui::Context, s: &Style, width: f32, names: &[String]) -> Vec<f32> {
    let n = names.len().max(1) as f32;
    let base = width / names.len().max(4) as f32;
    let needs = macro_needs(ctx, s, names);
    let wide: Vec<f32> = needs.iter().map(|w| w.max(base)).collect();
    if wide.iter().sum::<f32>() <= width {
        return wide;
    }
    let sum: f32 = needs.iter().sum();
    if sum <= width {
        let spare = (width - sum) / n;
        return needs.iter().map(|w| w + spare).collect();
    }
    needs.iter().map(|w| w * width / sum).collect()
}

/// r45:polish — the macros the card shows: those that mean something — named, moved or
/// connected — or the first four of an untouched instrument.
pub(crate) fn macros_shown(spec: &NativeSpec) -> Vec<usize> {
    let shown: Vec<usize> = (0..MACROS)
        .filter(|&m| {
            spec.text(MACRO_NAME_KEYS[m]).is_some()
                || spec.is_stored(MACRO_KEYS[m])
                || connections(spec).any(|c| c.src == MACRO_KEYS[m])
        })
        .collect();
    if shown.is_empty() {
        (0..4).collect()
    } else {
        shown
    }
}

/// r45:polish — the shown macros' names. r41:fides-all — a factory preset names its macros
/// by locale key (Fides's `fides.macro.*`): shown in the window's language; a name typed by
/// hand as it is.
pub(crate) fn macro_names(spec: &NativeSpec, shown: &[usize]) -> Vec<String> {
    shown
        .iter()
        .map(|&m| {
            spec.text(MACRO_NAME_KEYS[m])
                .map(macro_name)
                .unwrap_or_else(|| tf("inst.macro_n", &[("n", &(m + 1).to_string())]))
        })
        .collect()
}

/// r45:polish — the macro card's width for `names`, screen points: each macro's column
/// ([`macro_needs`]) with a gap after it, and the card's margins.
fn macros_need(ctx: &egui::Context, s: &Style, names: &[String]) -> f32 {
    let k = s.k;
    macro_needs(ctx, s, names).iter().sum::<f32>() + 12.0 * k * names.len() as f32 + 12.0 * k
}

/// Each macro's column: the knob, the name beside it whole (or its value, the wider).
fn macro_needs(ctx: &egui::Context, s: &Style, names: &[String]) -> Vec<f32> {
    let k = s.k;
    let value = ktext::measure(
        ctx,
        &Text::new("100 %", Role::Value, egui::Color32::TRANSPARENT),
        s.tk(),
    )
    .x;
    names
        .iter()
        .map(|name| {
            let w = ktext::measure(
                ctx,
                &Text::new(name, Role::Label, egui::Color32::TRANSPARENT).caps(true),
                s.tk(),
            )
            .x;
            // The knob and its margin, the gap to the words, the words, their margin.
            4.0 * k + KnobSize::L.diameter() * k + 6.0 * k + w.max(value) + 4.0 * k + 1.0
        })
        .collect()
}

/// Make `rect` a drag source for the modulation source `tag`.
pub(crate) fn drag_source(ui: &mut egui::Ui, rect: Rect, tag: &'static str) {
    let id = ui.id().with(("mod-src", tag));
    let r = ui.interact(rect, id, egui::Sense::drag());
    if r.drag_started() {
        egui::DragAndDrop::set_payload(ui.ctx(), tag);
    }
    if r.hovered() {
        crate::kit::hint::set_text(
            ui.ctx(),
            &t("mod.drag_tip"),
            "",
            crate::kit::hint::Caps::NONE,
        );
    }
    if r.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
    }
}

/// The modulation card: a chip per source the instrument produces (not the macros, which
/// have their own card), with how many targets each drives. Drag a chip onto a knob.
fn mod_band(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    rect: Rect,
) {
    let open = !app.inst.mods_closed;
    let sources: Vec<&'static modulation::Source> = spec
        .kind
        .sources()
        .iter()
        .filter(|tag| !tag.starts_with("macro"))
        .filter_map(|tag| modulation::source(tag))
        .collect();
    let labels: Vec<String> = sources.iter().map(|src| source_label(src.tag)).collect();
    let chips: Vec<shell::Chip<'_>> = sources
        .iter()
        .zip(&labels)
        .map(|(src, label)| shell::Chip {
            tag: label,
            family: source_family(src.tag),
            count: connections(spec)
                .filter(|c| c.src == src.tag)
                .count()
                .min(255) as u8,
        })
        .collect();
    let cr = kit::with_brush(&ui.painter_at(rect), |b| {
        shell::mod_card(b, rect, s, &chips, open)
    });
    // r39:ux-a — the band's title says it folds (ADR 0109).
    let title = ui.interact(
        cr.title,
        ui.id().with(("mod-title", track.0)),
        egui::Sense::click(),
    );
    let title = crate::views::hint::said_with(title, || crate::i18n::t("ux.hint.fold_mods"));
    if title.clicked() {
        app.inst.mods_closed = open;
    }
    if !open {
        return;
    }
    // The chips' places, as `mod_card` lays them out.
    let k = s.k;
    let (cw, ch) = (58.0 * k, 20.0 * k);
    let mut at = Pos2::new(rect.left() + 8.0 * k, cr.title.bottom() + 8.0 * k);
    for src in &sources {
        if at.x + cw > rect.right() - 8.0 * k {
            at = Pos2::new(rect.left() + 8.0 * k, at.y + ch + 6.0 * k);
        }
        if at.y + ch > rect.bottom() - 4.0 * k {
            break;
        }
        drag_source(ui, Rect::from_min_size(at, egui::vec2(cw, ch)), src.tag);
        at.x += cw + 6.0 * k;
    }
    let _ = Scope::Voice;
}

/// The keyboard card: C2–C7, held notes lit in the device hue; click to play (lower on a
/// key is louder), drag across to play a run.
pub(crate) fn keyboard_band(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    s: &Style,
    rect: Rect,
) {
    let (lo, hi) = KEYBOARD_RANGE;
    let held = app.inst.held.clone();
    kit::with_brush(&ui.painter_at(rect), |b| {
        shell::keyboard_card(b, rect, s, lo, hi, &held)
    });
    let keys = rect.shrink(4.0 * s.k);
    crate::views::device_chrome::publish(
        ui.ctx(),
        crate::views::device_chrome::Spot::InstKeys(track),
        keys,
    ); // r42:editor-windows
    let resp = ui.interact(
        keys,
        ui.id().with(("inst-keys", track.0)),
        egui::Sense::click_and_drag(),
    );
    // r39:ux-a — what the keys do, on the help line (ADR 0109).
    let resp = crate::views::hint::said_with(resp, || crate::i18n::t("ux.hint.keyboard"));
    let pointer = resp.interact_pointer_pos();
    let down = resp.is_pointer_button_down_on();
    let under = pointer.and_then(|p| key_at(keys, p));
    let playing = app.inst.held.first().copied();
    if down && under != playing {
        if let Some(k) = playing {
            app.engine.note_off(track, k);
            app.inst.held.clear();
        }
        if let (Some(k), Some(p)) = (under, pointer) {
            let frac = ((p.y - keys.top()) / keys.height()).clamp(0.0, 1.0);
            app.engine
                .note_on(track, k, (40.0 + 87.0 * frac).round() as u8);
            app.inst.held.push(k);
        }
    } else if !down {
        for k in std::mem::take(&mut app.inst.held) {
            app.engine.note_off(track, k);
        }
    }
}

fn is_black(key: u8) -> bool {
    matches!(key % 12, 1 | 3 | 6 | 8 | 10)
}

/// The keys shown: C2 to C7.
pub const KEYBOARD_RANGE: (u8, u8) = (36, 96);

/// The key under a point of the keys' rect, black keys first (they sit on top): the same
/// geometry as `kit::shell::keyboard_card`.
pub fn key_at(rect: Rect, pos: Pos2) -> Option<u8> {
    let (lo, hi) = KEYBOARD_RANGE;
    if !rect.contains(pos) {
        return None;
    }
    let whites: Vec<u8> = (lo..=hi).filter(|k| !is_black(*k)).collect();
    let w = rect.width() / whites.len() as f32;
    if pos.y < rect.top() + rect.height() * 0.6 {
        // A black key is centred on the boundary between two whites, 62 % of a white wide.
        let edge = ((pos.x - rect.left()) / w).round();
        let dx = (pos.x - (rect.left() + edge * w)).abs();
        let e = edge as usize;
        if dx < w * 0.31 && e > 0 && e < whites.len() {
            let left_white = whites[e - 1];
            if left_white < hi && is_black(left_white + 1) {
                return Some(left_white + 1);
            }
        }
    }
    let wi = (((pos.x - rect.left()) / w) as usize).min(whites.len() - 1);
    Some(whites[wi])
}

// ---- controls for the editors ---------------------------------------------------------------

/// Write a value the way a musician reads it into `b`, without allocating: `1.2 kHz`,
/// `350 Hz`, `12 ms`, `-3.5 dB`, `+7 st`, `-12 ct`, `50 %`.
pub fn write_readout(v: f32, unit: &str, b: &mut String) {
    let _ = match unit {
        // One decimal from 10 kHz (round 39, ADR 0109): "20.00 kHz" did not fit a cell.
        "Hz" if v >= 10_000.0 => write!(b, "{:.1} kHz", v / 1_000.0),
        "Hz" if v >= 1_000.0 => write!(b, "{:.2} kHz", v / 1_000.0),
        "Hz" => write!(b, "{v:.0} Hz"),
        "ms" if v >= 1_000.0 => write!(b, "{:.2} s", v / 1_000.0),
        "ms" if v >= 100.0 => write!(b, "{v:.0} ms"),
        "ms" => write!(b, "{v:.1} ms"),
        "s" if v < 1.0 => write!(b, "{:.0} ms", v * 1_000.0),
        "s" => write!(b, "{v:.2} s"),
        "dB" => write!(b, "{v:+.1} dB"),
        "st" => write!(b, "{v:+.1} st"),
        "ct" => write!(b, "{v:+.0} ct"),
        "%" => write!(b, "{:.0} %", v * 100.0),
        // r42:chorda-presets — Chorda's knock tone, in octaves.
        "oct" => write!(b, "{v:+.1} oct"),
        "" if v.abs() >= 100.0 => write!(b, "{v:.0}"),
        "" => write!(b, "{v:.2}"),
        u => write!(b, "{v:.2} {u}"),
    };
}

/// r45:polish — a parameter's figure as its knob tells it (the instruments' review, round
/// 45: Chorda's Hardness read «0 %» and its Sympathy «100 %» at one pointer position). A
/// share that runs below zero is **bipolar** and carries its sign (`+12 %`, `−12 %`, `±0 %`,
/// as Tympanum's cells); a share whose default is a nominal 1 with room above it is a
/// **factor** (`1.00 ×`, as Arcus's Contact and Force). Everything else as
/// [`write_readout`].
pub fn write_param(min: f32, max: f32, default: f32, unit: &str, v: f32, b: &mut String) {
    match unit {
        "%" if min < 0.0 => {
            let x = v * 100.0;
            let mag = format!("{:.0}", x.abs());
            let _ = if mag == "0" {
                write!(b, "\u{b1}0 %")
            } else if x < 0.0 {
                write!(b, "\u{2212}{mag} %")
            } else {
                write!(b, "+{mag} %")
            };
        }
        "%" if default == 1.0 && max > 1.0 => {
            let _ = write!(b, "{v:.2} \u{d7}");
        }
        _ => write_readout(v, unit, b),
    }
}

/// The modulation reaching `key`, as the kit's rings: depth and the source's hue — a
/// modulation cue, never the face's accent. Every instrument's knobs build their rings here.
pub(crate) fn rings_for(spec: &NativeSpec, key: &str, s: &Style) -> Vec<(f32, egui::Color32)> {
    connections(spec)
        .filter(|c| c.dst == key && c.on)
        // Round 32, skin builder: a modulation cue, never the face's accent.
        .map(|c| (c.amount, crate::kit::skin::cue_hue(s, source_family(c.src))))
        .collect()
}

/// One number of the instrument as a kit **cell** (value pill, knob, label — ADR 0024 §4):
/// range, taper, unit and label from its description (the label abbreviates through
/// `<label_key>.short`), a drag is one undo step, a modulation source dropped on it
/// connects it, and what modulates it is drawn as rings.
pub fn cell(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    key: &str,
    s: &Style,
    size: KnobSize,
) -> egui::Response {
    param(app, ui, track, spec, key, s, size, true)
}

/// As [`cell`], a bare knob with no pill or label (inside a display, a dense row).
pub fn knob(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    key: &str,
    s: &Style,
    size: KnobSize,
) -> egui::Response {
    param(app, ui, track, spec, key, s, size, false)
}

/// What Cantus adds to an instrument's knob on parameter `key` (ADR 0027, 0057): read by
/// [`wire`] before the knob is drawn, answered by [`wired`] after. Every instrument
/// editor's knobs go through the pair (review 1), so none misses *Modulate…*, the dropped
/// handle, the Alt-drag depth or the automation menu.
pub struct Wire {
    pub target: cantus_core::AutoTarget,
    /// The key takes automation and modulation at all (`InstrumentKind::modulatable`):
    /// off, the knob is a plain number — no menu, no rings, no clip's value shown.
    pub on: bool,
    /// A clip drives it.
    pub automated: bool,
    pub offer: crate::kit::automate::ModOffer,
    /// How many of the rings are the modulators'.
    pub n: usize,
}

/// The knob's automation and modulation before it is drawn: `v` becomes what a clip gives
/// it where the song is, `rings` the modulators' rings (`Wire::n` of them).
pub fn wire(
    app: &CantusApp,
    track: TrackId,
    key: &str,
    v: &mut f32,
    (min, max, log): (f32, f32, bool),
    s: &Style,
    rings: &mut [(f32, egui::Color32); crate::views::modulator::MAX_RINGS],
) -> Wire {
    let on = app
        .project()
        .track(track)
        .and_then(|t| t.instrument.native())
        .is_none_or(|s| s.kind.modulatable(key));
    let target = cantus_core::AutoTarget::Instrument {
        track,
        key: key.to_string(),
    };
    if !on {
        // A clip left on it (an instrument swapped out had the key) is inert: the knob
        // shows its own value (sound review 2).
        return Wire {
            target,
            on,
            automated: false,
            offer: Default::default(),
            n: 0,
        };
    }
    let automated = app.automated_value_where(|x| {
        matches!(x, cantus_core::AutoTarget::Instrument { track: t, key: k } if *t == track && k == key)
    });
    if let Some(Some(av)) = automated {
        *v = av;
    }
    let taper = if log {
        crate::widgets::knob::Taper::Log
    } else {
        crate::widgets::knob::Taper::Linear
    };
    let base = crate::widgets::knob::pos_of(*v, min, max, taper);
    let (offer, n) = app.mod_offer(&target, base, s, rings);
    Wire {
        target,
        on,
        automated: automated.is_some(),
        offer,
        n,
    }
}

/// What the knob's menu or modulation asked, answered.
pub fn wired(
    app: &mut CantusApp,
    w: &Wire,
    choice: Option<crate::kit::automate::Choice>,
    rect: egui::Rect,
) {
    use crate::kit::automate::Choice;
    if !w.on {
        return;
    }
    match choice {
        Some(Choice::Automate) => app.automate(w.target.clone()),
        Some(
            c @ (Choice::Modulate
            | Choice::Depth(_)
            | Choice::DepthDone
            | Choice::Connect(_)
            | Choice::Learn
            | Choice::Forget),
        ) => app.modulation_choice(&w.target, c, rect),
        _ => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn param(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    key: &str,
    s: &Style,
    size: KnobSize,
    as_cell: bool,
) -> egui::Response {
    let Some(info) = spec.kind.param(key) else {
        return ui.allocate_response(egui::Vec2::ZERO, egui::Sense::hover());
    };
    let mut v = spec.get(key);
    // A stepped parameter keeps its fraction while dragged: the project stores the rounded
    // value, and re-reading it each frame would round a slow drag back to where it began.
    let pending = egui::Id::new(("inst-step", track.0, key));
    if info.stepped {
        if let Some(f) = ui.data(|d| d.get_temp::<f32>(pending)) {
            v = f;
        }
    }
    let mut rings = rings_for(spec, key, s);
    let name = t(info.label_key);
    let unit = info.unit;
    let (lo, hi, def) = (info.min, info.max, info.default);
    // Automated (ADR 0027) and modulated (ADR 0057): the clip's value where the song is,
    // the modulators' rings after the instrument's own, the menu.
    let mut mod_rings = [(0.0, egui::Color32::TRANSPARENT); crate::views::modulator::MAX_RINGS];
    let w = wire(
        app,
        track,
        key,
        &mut v,
        (info.min, info.max, info.logarithmic),
        s,
        &mut mod_rings,
    );
    rings.extend_from_slice(&mod_rings[..w.n]);
    let mut p = Param::new(&mut v, info.min..=info.max, info.default)
        .size(size)
        .log(info.logarithmic)
        .name(&name)
        .style(*s)
        .rings(&rings)
        // A key that is set, never automated or modulated (Chorda's tuning) offers neither.
        .offers(w.on, w.automated, w.offer);
    if as_cell {
        p = p.cell(Src::Key(info.label_key));
    }
    let (r, choice) = p
        .format(move |v, b| write_param(lo, hi, def, unit, v, b))
        .show_full(ui);
    wired(app, &w, choice, r.rect);
    if info.stepped {
        if r.dragged() {
            ui.data_mut(|d| d.insert_temp(pending, v));
        } else {
            ui.data_mut(|d| d.remove::<f32>(pending));
        }
    }
    if r.changed() {
        let v = if info.stepped { v.round() } else { v };
        if !info.stepped || spec.get(key) != v {
            app.set_inst_value(track, key, v, true);
        }
    }
    if r.drag_stopped() || r.double_clicked() {
        app.end_gesture();
    }
    let takes = spec.kind.modulatable(key);
    if takes
        && egui::DragAndDrop::has_payload_of_type::<&'static str>(ui.ctx())
        && r.contains_pointer()
    {
        ui.painter().rect_stroke(
            r.rect,
            4.0 * s.k,
            egui::Stroke::new(1.5, s.hue),
            egui::StrokeKind::Inside,
        );
    }
    if let Some(src) = r.dnd_release_payload::<&'static str>().filter(|_| takes) {
        app.connect_modulation(track, *src, key);
    }
    r
}

/// The colour of a modulation source: its family's hue (the chip's bar, the rings).
pub fn source_color(tag: &str) -> egui::Color32 {
    // Round 32, skin builder: a modulation cue, never the face's accent.
    crate::kit::skin::cue_hue(&Style::current(), source_family(tag))
}

/// A source's short label: the tag, as the chips and rings print it (`LFO1`, `VEL`).
pub fn source_label(tag: &str) -> String {
    // An MPE source by its gesture alone ("BEND", not "MPE.BEND", which no chip held —
    // round 39, ADR 0109); its family's colour says it is MPE.
    let tag = tag.strip_prefix("mpe.").unwrap_or(tag);
    // In the interface's language where the tag is a word (round 43, `polish`: KEY, MW and
    // RELVEL were English in Spanish); LFO1, ENV2, VEL and the macros stay their tags.
    worded(0, tag, || {
        let key = format!("mod.chip.{tag}");
        let word = crate::i18n::t(&key);
        if word == key {
            tag.to_uppercase()
        } else {
            word
        }
    })
}

thread_local! {
    /// The chips' and the macros' words by language, worked out once: they are asked for
    /// every frame, and an editor's allocations are counted (`frame_budget`).
    static WORDS: std::cell::RefCell<[std::collections::HashMap<String, String>; 4]> =
        std::cell::RefCell::new(Default::default());
}

/// The word `raw` shows as in `kind`'s table (0 a chip, 1 a macro), `make` the first time.
fn worded(kind: usize, raw: &str, make: impl FnOnce() -> String) -> String {
    let at = kind * 2 + (crate::i18n::locale() == crate::i18n::Locale::Es) as usize;
    if let Some(w) = WORDS.with(|m| m.borrow()[at].get(raw).cloned()) {
        return w;
    }
    let w = make();
    WORDS.with(|m| {
        let mut m = m.borrow_mut();
        if m[at].len() > 512 {
            m[at].clear(); // names typed and retyped: never a table that only grows
        }
        m[at].insert(raw.to_string(), w.clone());
    });
    w
}

/// The house knob of rounds 15–17, kept while the editors move onto the kit (ADR 0024
/// Phase B): a knob bound to one number, with modulation rings and a drop target.
pub fn param_knob(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    key: &str,
) -> egui::Response {
    param_knob_as(app, ui, track, spec, key, None, grid::GRID * 11.0)
}

/// [`param_knob`] with a label of its own and a diameter.
pub fn param_knob_as(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    key: &str,
    label: Option<&str>,
    diameter: f32,
) -> egui::Response {
    let Some(info) = spec.kind.param(key) else {
        return ui.label(key);
    };
    let mut v = spec.get(key);
    let label = label
        .map(str::to_string)
        .unwrap_or_else(|| t(info.label_key));
    let name = label.clone();
    let mut knob = Knob::new(&mut v, info.min..=info.max, info.default)
        .diameter(diameter)
        .log(info.logarithmic)
        .stepped(info.stepped)
        .unit(info.unit)
        .label(label);
    for c in connections(spec).filter(|c| c.dst == key && c.on) {
        knob = knob.ring(c.amount, source_color(c.src));
    }
    let r = ui.add(knob);
    // Its name and value on the help line, as the kit's knobs (round 39, ADR 0109).
    if r.hovered() || r.dragged() {
        crate::kit::hint::set(
            ui.ctx(),
            &name,
            crate::kit::hint::Caps::PARAM,
            r.dragged(),
            |b| {
                write_param(info.min, info.max, info.default, info.unit, v, b);
                Ok(())
            },
        );
    }
    if r.changed() {
        app.set_inst_value(track, key, v, true);
    }
    if r.drag_stopped() || r.double_clicked() {
        app.end_gesture();
    }
    if let Some(src) = r.dnd_release_payload::<&'static str>() {
        app.connect_modulation(track, *src, key);
    }
    r
}

/// The generic Edit view: a cell per parameter.
pub fn knobs_for_every_param(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
) {
    ui.horizontal_wrapped(|ui| {
        for info in spec.kind.params() {
            cell(app, ui, track, spec, info.key, s, KnobSize::M);
        }
    });
}

/// The generic Play view: the instrument's first parameters as cells.
pub fn default_play(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
) {
    ui.horizontal_wrapped(|ui| {
        for info in spec.kind.params().iter().take(8) {
            cell(app, ui, track, spec, info.key, s, KnobSize::L);
        }
    });
}

/// The generic inspector picture: the name and how much has moved from the defaults.
pub fn default_preview(ui: &mut egui::Ui, spec: &NativeSpec) -> egui::Response {
    ui.label(
        RichText::new(tf(
            "inst.preview",
            &[
                ("name", &t(spec.kind.name_key())),
                ("n", &spec.params.len().to_string()),
            ],
        ))
        .text_style(design::caption()),
    )
}

// ---- the matrix ----------------------------------------------------------------------------

const CURVES: [&str; 5] = [
    "mod.curve.linear",
    "mod.curve.exp",
    "mod.curve.log",
    "mod.curve.s",
    "mod.curve.steps",
];

/// Every connection as a row of kit parts — source ‹ › , target ‹ ›, depth, curve ‹ ›,
/// on, remove — and a button that adds one.
pub fn matrix(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
) {
    use crate::kit::widgets::{led_button, menu_field, readout};
    use modulation::SLOTS;
    let rows: Vec<_> = connections(spec)
        .map(|c| {
            (
                c.slot,
                c.src.to_string(),
                c.dst.to_string(),
                c.amount,
                c.curve as usize,
                c.on,
            )
        })
        .collect();
    let sources = spec.kind.sources();
    // Only what a source can move: Chorda's tuning and its model are no targets
    // (integration review).
    let targets: Vec<&cantus_core::inst::InstParamInfo> = spec
        .kind
        .params()
        .iter()
        .filter(|p| spec.kind.modulatable(p.key))
        .collect();
    let s = &s.function(Function::Mod);
    for (slot, src, dst, amount, curve, on) in rows {
        let k = SLOTS[slot - 1];
        ui.horizontal(|ui| {
            readout(ui, &slot.to_string(), true, &t("mod.slot"), 28.0);
            let (_, c) = menu_field(
                ui,
                &source_label(&src),
                true,
                false,
                &t("mod.source"),
                120.0,
            );
            if c.prev || c.next || c.open {
                let at = sources.iter().position(|x| *x == src).unwrap_or(0) as i32;
                let n = sources.len().max(1) as i32;
                let i = (at + if c.prev { -1 } else { 1 }).rem_euclid(n) as usize;
                if let Some(tag) = sources.get(i) {
                    app.set_inst_text(track, k.src, Some(tag.to_string()));
                }
            }
            let target = spec
                .kind
                .param(&dst)
                .map(|i| t(i.label_key))
                .unwrap_or(dst.clone());
            let (_, c) = menu_field(ui, &target, true, false, &t("mod.target"), 200.0);
            if c.prev || c.next || c.open {
                let at = targets.iter().position(|x| x.key == dst).unwrap_or(0) as i32;
                let n = targets.len().max(1) as i32;
                let i = (at + if c.prev { -1 } else { 1 }).rem_euclid(n) as usize;
                if let Some(info) = targets.get(i) {
                    app.set_inst_text(track, k.dst, Some(info.key.to_string()));
                }
            }
            let mut depth = amount;
            let name = t("mod.amount");
            // A slot's depth is a parameter too: automated and modulated (ADR 0057).
            let mut rings = [(0.0, egui::Color32::TRANSPARENT); crate::views::modulator::MAX_RINGS];
            let w = wire(
                app,
                track,
                k.amt,
                &mut depth,
                (-1.0, 1.0, false),
                s,
                &mut rings,
            );
            let (r, choice) = Param::new(&mut depth, -1.0..=1.0, 0.0)
                .size(KnobSize::S)
                .name(&name)
                .style(*s)
                .rings(&rings[..w.n])
                .offers(w.on, w.automated, w.offer)
                .format(|v, b| {
                    let _ = write!(b, "{:+.0} %", v * 100.0);
                })
                .show_full(ui);
            wired(app, &w, choice, r.rect);
            if r.changed() {
                app.set_inst_value(track, k.amt, depth, true);
            }
            if r.drag_stopped() || r.double_clicked() {
                app.end_gesture();
            }
            let (cresp, c) = menu_field(
                ui,
                &t(CURVES[curve.min(4)]),
                true,
                false,
                &t("mod.curve"),
                130.0,
            );
            // The slot's curve and switch are parameters: their menus, their marks, the
            // learn mode (round 29, review 2 of ADR 0062, #44).
            let learning = crate::controllers::stepped_inst(app, ui, track, spec, k.curve, &cresp);
            if (c.prev || c.next || c.open) && !learning {
                let i = (curve as i32 + if c.prev { -1 } else { 1 }).rem_euclid(5);
                app.set_inst_value(track, k.curve, i as f32, false);
            }
            let mut live = on;
            let lresp = led_button(
                ui,
                &mut live,
                Src::Key("mod.on"),
                &t("mod.on"),
                on_width(ui),
            );
            let learning = crate::controllers::stepped_inst(app, ui, track, spec, k.on, &lresp);
            if lresp.changed() && !learning {
                app.set_inst_value(track, k.on, if live { 1.0 } else { 0.0 }, false);
            }
            if readout(ui, "\u{d7}", false, &t("mod.remove"), 24.0).clicked() {
                app.remove_modulation(track, slot);
            }
        });
    }
    let first_source = sources.iter().find(|x| !x.starts_with("macro"));
    if let (Some(src), Some(dst)) = (first_source, targets.first()) {
        let mut add = false;
        if led_button(ui, &mut add, Src::Key("mod.add"), &t("mod.add"), 140.0).clicked() {
            app.connect_modulation(track, src, dst.key);
        }
    }
    if connections(spec).next().is_none() {
        ui.label(
            RichText::new(t("mod.empty"))
                .text_style(design::caption())
                .color(theme::p().text_dim),
        );
    }
}

/// The inspector strip for a native instrument: its picture, the button that opens the
/// editor, and the first four macros.
pub fn inspector_strip(app: &mut CantusApp, ui: &mut egui::Ui, track: TrackId, spec: &NativeSpec) {
    preview(ui, spec);
    // The dancer has no macros to turn there: its line and the editor's button.
    let dancer = spec.kind == InstrumentKind::Dancer;
    let open = ui
        .button(t("inst.open_editor"))
        .on_hover_text(t("inst.open_editor_tip"));
    // r39:ux-a — on the help line too (ADR 0109).
    if crate::views::hint::said_with(open, || t("inst.open_editor_tip")).clicked() {
        app.open_inst_editor(track);
    }
    if dancer {
        return;
    }
    ui.horizontal_wrapped(|ui| {
        for key in MACRO_KEYS.iter().take(4) {
            param_knob(app, ui, track, spec, key);
        }
    });
}

#[cfg(test)]
mod tests {
    use crate::CantusApp;
    use cantus_core::inst::modulation::{connections, SLOTS};
    use cantus_core::*;
    use cantus_engine::EngineHandle;

    /// r45:polish — one pointer position, one truth (the instruments' review, round 45):
    /// Chorda's Hardness read «0 %» and its Sympathy «100 %» with the same pointer at 12
    /// o'clock; Arcus's Body size read «100 %» beside Contact's «1.00 ×». In every
    /// instrument, a bipolar share at its middle reads `±0 %` and carries its sign either
    /// side, and a factor round a nominal 1 reads in `×` — never a bare «0 %» or «100 %» at
    /// a knob's centre.
    #[test]
    fn a_knob_s_figure_tells_what_its_pointer_does() {
        use super::write_param;
        let fig = |i: &cantus_core::inst::InstParamInfo, v: f32| {
            let mut b = String::new();
            write_param(i.min, i.max, i.default, i.unit, v, &mut b);
            b
        };
        let mut seen = 0;
        for kind in InstrumentKind::ALL {
            for i in kind.params().iter().filter(|i| i.unit == "%") {
                if i.min < 0.0 {
                    assert_eq!(fig(i, 0.0), "\u{b1}0 %", "{:?} {}", kind, i.key);
                    assert!(fig(i, i.max).starts_with('+'), "{:?} {}", kind, i.key);
                    assert!(
                        fig(i, i.min).starts_with('\u{2212}'),
                        "{:?} {}",
                        kind,
                        i.key
                    );
                    seen += 1;
                } else if i.default == 1.0 && i.max > 1.0 {
                    assert_eq!(fig(i, 1.0), "1.00 \u{d7}", "{:?} {}", kind, i.key);
                    seen += 1;
                } else {
                    // A plain share: its zero is the knob's start, its 100 % never the middle
                    // of a 0–1 knob.
                    assert!(i.min >= 0.0, "{:?} {}", kind, i.key);
                }
            }
        }
        // Chorda's hardness, sympathy, decay…; Arcus's body size and ring; Fides's body.
        let chorda = |k: &str| *InstrumentKind::Chorda.param(k).unwrap();
        assert_eq!(fig(&chorda("hardness"), 0.0), "\u{b1}0 %");
        assert_eq!(fig(&chorda("sympathy"), 1.0), "1.00 \u{d7}");
        let arcus = InstrumentKind::BowedString.param("body.size").unwrap();
        assert_eq!(fig(arcus, 1.0), "1.00 \u{d7}");
        let fides = InstrumentKind::Resonator.param("body.decay").unwrap();
        assert_eq!(fig(fides, 1.0), "1.00 \u{d7}");
        assert!(seen > 10, "{seen}");
        // Tympanum's cells have their own `Num`: `tympanum_cards`' test.
    }

    /// Round 32, the review of the skin's delivery 2: every modulation source — envelope,
    /// LFO, macro, MPE, wheel, aftertouch, expression, velocity — is coloured as a cue in
    /// every instrument's face (the rings, the chip bar, the drag), never in the accent the
    /// value arc paints: at least `MOD_GAP − 6`° from it, in every preset.
    #[test]
    fn every_instrument_s_modulation_sources_stay_apart_from_its_accent() {
        use crate::kit::color::Hsl;
        use crate::kit::skin::{self, MOD_GAP};
        use crate::kit::Style;
        let gap = |a: f32, b: f32| {
            let d = (a - b).rem_euclid(360.0);
            d.min(360.0 - d)
        };
        let mut bad = Vec::new();
        for kind in cantus_core::inst::InstrumentKind::ALL {
            let sheet = skin::of_instrument(kind);
            for (key, make) in crate::theme::PRESETS {
                let base = make().kit_tokens();
                let s = Style::new(base).skinned(sheet).function(super::hue(kind));
                let _on = skin::wear(sheet);
                for tag in [
                    "env1", "env2", "lfo1", "macro1", "mpe_y", "mw", "at", "expr", "vel",
                ] {
                    // The ring as every instrument's knobs build it: one connection from
                    // `tag` to a key, through `rings_for` (round 32's last review:
                    // Exemplar's cards built their own and kept the accent).
                    let mut spec = NativeSpec {
                        kind,
                        params: Default::default(),
                        text: Default::default(),
                        outputs: Vec::new(), // r40:p3
                    };
                    spec.text.insert(SLOTS[0].src.into(), tag.into());
                    spec.text.insert(SLOTS[0].dst.into(), "probe".into());
                    spec.params.insert(SLOTS[0].amt.into(), 0.5);
                    spec.params.insert(SLOTS[0].on.into(), 1.0);
                    let built = super::rings_for(&spec, "probe", &s);
                    assert_eq!(built.len(), 1, "{tag}: one ring");
                    for (what, c) in [("ring", built[0].1), ("chip", super::source_color(tag))] {
                        let (h, a) = (Hsl::of(c), Hsl::of(s.hue));
                        if h.s > 0.15 && a.s > 0.15 && gap(h.h, a.h) < MOD_GAP - 6.0 {
                            bad.push(format!(
                                "{} {key}: {tag}'s {what} {:.0}° from the accent",
                                sheet.key,
                                gap(h.h, a.h)
                            ));
                        }
                    }
                }
            }
        }
        assert!(
            bad.is_empty(),
            "{} failures: {:#?}",
            bad.len(),
            &bad[..bad.len().min(12)]
        );
    }

    /// Every instrument's knobs take their modulation rings from `rings_for`: no file of
    /// the instruments colours a modulation source with a function hue of its own (round
    /// 32's last review: Exemplar's cards did, and wore the accent).
    #[test]
    fn no_instrument_colours_a_modulation_source_by_hand() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/views/inst");
        let mut bad = Vec::new();
        for e in std::fs::read_dir(&dir).unwrap().flatten() {
            let text = std::fs::read_to_string(e.path()).unwrap_or_default();
            for (n, line) in text.lines().enumerate() {
                // Spelled in pieces so this line does not find itself.
                if line.contains(concat!("source_", "family("))
                    && line.contains(concat!(".t.", "hue("))
                {
                    bad.push(format!("{}:{}", e.file_name().to_string_lossy(), n + 1));
                }
            }
        }
        assert!(bad.is_empty(), "rings coloured by hand: {bad:?}");
    }

    /// Sound review 2: an `a4` automation clip an Organ left on its track is inert once
    /// the track plays Chorda — the A4 knob shows its own value and offers nothing; and a
    /// swap carries no source onto Chorda's tuning.
    #[test]
    fn chordas_tuning_knob_ignores_an_inert_clip_and_a_swap_brings_it_no_source() {
        let mut p = crate::starter_project();
        let track = p.tracks[0].id;
        p.tracks[0].instrument = InstrumentSpec::Native(NativeSpec::new(InstrumentKind::Chorda));
        let mut clip = p.make_clip("a4", Ticks::ZERO, Ticks::beats(64));
        clip.automation = Some(Automation::new(
            AutoTarget::Instrument {
                track,
                key: "a4".into(),
            },
            vec![AutoPoint::new(Ticks::ZERO, 1.0)],
        ));
        p.tracks[0].clips.push(clip);
        let a = CantusApp::from_parts(Some(p), EngineHandle::dummy(), false);
        let mut v = 440.0;
        let mut rings = [(0.0, egui::Color32::TRANSPARENT); crate::views::modulator::MAX_RINGS];
        let w = super::wire(
            &a,
            track,
            "a4",
            &mut v,
            (415.0, 466.0, false),
            &crate::kit::Style::current(),
            &mut rings,
        );
        assert_eq!(v, 440.0, "the clip's value is not shown");
        assert!(!w.on && !w.automated);
        // An Organ whose LFO drives its A4 (and its drive), swapped to Chorda.
        let mut organ = NativeSpec::new(InstrumentKind::Organ);
        let src = InstrumentKind::Organ.sources()[0];
        for (slot, dst) in [(0usize, "a4"), (1, "volume")] {
            let k = &SLOTS[slot];
            organ.text.insert(k.src.into(), src.into());
            organ.text.insert(k.dst.into(), dst.into());
            organ.set(k.amt, 0.25);
        }
        let (chorda, _) = crate::swap::carry_over(&organ, InstrumentKind::Chorda);
        assert!(
            connections(&chorda).all(|c| c.dst != "a4"),
            "no source on Chorda's A4"
        );
    }
}
