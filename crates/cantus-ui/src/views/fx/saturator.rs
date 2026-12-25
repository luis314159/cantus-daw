//! Fervor's editor: saturation you can see before you hear it.
//!
//! The benchmarks (FabFilter Saturn, Soundtoys Decapitator, FL's Blood Overdrive and
//! Fruity WaveShaper) leave the most useful facts hidden: Saturn draws no transfer curve
//! and no spectrum, Decapitator shows nothing at all, Blood Overdrive is six knobs, and
//! WaveShaper draws its curve but not what it does to a sound. So here:
//!
//! - **The curve is drawn as it is heard**: the transfer curve with the drive and bias in
//!   it, the line of no change under it, a ball where the input's peak sits on the curve
//!   right now, and the signal itself as a cloud of (in, out) points. With the *Curve*
//!   model it is the editor: drag points, double-click to add or remove one, drag a
//!   segment's middle to bend it, drag an end up or down.
//! - **The harmonics are measured, not promised**: a test tone at a level you choose goes
//!   through the real DSP — every filter and the oversampling — and its spectrum shows the
//!   harmonics the model adds (even and odd told apart) and, in red, what folds back as
//!   aliasing. Choosing the oversampling is done by watching the red go away.
//! - **Every model says what it is**, in words, and the character knob is named for what
//!   it does in that model.
//! - **Level-matched by default**, so a louder sound never wins the comparison.
//!
//! Every drag and turn is one step of the project's undo (or one gesture of a plug-in
//! host's).

use super::canvas::{self, Ink};
use super::controls::{self, Size};
use super::frame;
use super::host::{DawHost, FxHost};
use super::FactoryPreset;
use crate::app::CantusApp;
use crate::design::space;
use crate::kit::hint::{self, Caps};
use crate::kit::shell::Grid;
use crate::kit::text::{self as ktext, Elide, Policy, Role, Src, Text};
use crate::kit::{band, with_brush, Fill, Function, Style};
use cantus_core::{EffectId, EffectKind, EffectSpec, StripId};
use cantus_dsp::fervor::{self, telemetry, Model, SatSettings};
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense};

#[path = "saturator_curve.rs"]
mod curve;
#[path = "saturator_harm.rs"]
mod harm;
/// The projection, the face of round 51.
#[path = "saturator_proj.rs"]
pub mod proj;
#[path = "saturator_proj_box.rs"]
mod proj_box;

use super::board::Faces;

/// Its two faces: the projection (the default) and the cards before it.
pub const FACES: Faces = Faces {
    unit: "fervor",
    own: ("proj", "face.fervor.new"),
};

pub use curve::{apply_shape, SHAPES};
pub use harm::Harmonics;

/// A test tone at `TEST_LEVELS[level]` through Fervor at these settings, measured: what the
/// harmonics card draws.
pub fn harmonics_of(s: &SatSettings, level: usize) -> Harmonics {
    harm::measure(s, level)
}

/// Factory presets: a label key and the parameters it sets (the device frame's list).
/// What a preset does not name goes back to its default.
// r37:library — the factory presets are data now: crates/cantus-ui/presets/ (ADR 0101).
pub const FACTORY_PRESETS: &[FactoryPreset] = &[];

/// The test levels the harmonics are measured at, dBFS peak.
pub const TEST_LEVELS: [f32; 4] = [-18.0, -12.0, -6.0, 0.0];

/// What the editor keeps between frames.
#[derive(Debug, Default)]
pub struct State {
    pub effect: Option<EffectId>,
    pub chrome: frame::Chrome,
    pub chips: frame::ChipText,
    /// The oversampling chip (a second formatter, so both chips borrow at once).
    pub chips_os: frame::ChipText,
    /// The test tone's level, an index of [`TEST_LEVELS`].
    pub test_level: usize,
    /// The measured harmonics, kept until the settings or the test level change.
    pub harmonics: Option<Harmonics>,
    /// The curve as drawn: kept until the settings change.
    curve: Option<curve::Drawn>,
    /// A drag on the curve.
    drag: Option<curve::Grab>,
    /// Numbers that fold the steps of one drag into one undo step.
    gesture: u64,
    /// The ball: the input's peak, falling slowly.
    ball: f32,
    /// Where the curve's square was drawn last frame (−1 … 1 across, ±1.25 up and down),
    /// for tests and tools that point at it.
    pub curve_rect: Option<Rect>,
    /// What the projection remembers (round 51).
    pub proj: proj::Proj,
    /// A face chosen in the ⋯ menu this frame, for the host to keep.
    pub view: Option<&'static str>,
}

/// The models' names, by index.
pub const MODEL_KEYS: [&str; 7] = [
    "sat.model.0",
    "sat.model.1",
    "sat.model.2",
    "sat.model.3",
    "sat.model.4",
    "sat.model.5",
    "sat.model.6",
];

/// What each model is, in words.
const MODEL_WORDS: [&str; 7] = [
    "sat.words.0",
    "sat.words.1",
    "sat.words.2",
    "sat.words.3",
    "sat.words.4",
    "sat.words.5",
    "sat.words.6",
];

/// How each model behaves, the second line.
const MODEL_HOW: [&str; 7] = [
    "sat.how.0",
    "sat.how.1",
    "sat.how.2",
    "sat.how.3",
    "sat.how.4",
    "sat.how.5",
    "sat.how.6",
];

/// What the character does in each model, in words.
const CHAR_WORDS: [&str; 7] = [
    "sat.cw.0", "sat.cw.1", "sat.cw.2", "sat.cw.3", "sat.cw.4", "sat.cw.5", "sat.cw.6",
];

/// What the character knob does in each model.
const CHAR_KEYS: [&str; 7] = [
    "sat.char.0",
    "sat.char.1",
    "sat.char.2",
    "sat.char.3",
    "sat.char.4",
    "sat.char.5",
    "sat.char.6",
];

/// Fervor's editor in Cantus's own window: the host is the project (every drag one undo
/// step).
pub fn framed(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    strip: StripId,
    effect: EffectId,
) -> frame::Out {
    let mut st = std::mem::take(&mut app.fx.saturator);
    if st.effect != Some(effect) {
        st = State {
            effect: Some(effect),
            test_level: st.test_level,
            ..State::default()
        };
    }
    st.chrome.reset_for(effect.0);
    let out = editor(
        &mut DawHost::new(app, strip, effect, "saturator"),
        &mut st,
        ui,
    );
    // The face chosen is the user's for every Fervor, kept in the settings.
    if let Some(id) = st.view.take() {
        app.set_unit_view(FACES.unit, id);
    }
    app.fx.saturator = st;
    out
}

/// Fervor's editor on any host (ADR 0020): Cantus's window, or a plug-in window inside
/// another DAW.
pub fn editor(host: &mut dyn FxHost, st: &mut State, ui: &mut egui::Ui) -> frame::Out {
    let tel = host.telemetry();
    let sr = if tel[telemetry::SAMPLE_RATE] > 0.0 {
        tel[telemetry::SAMPLE_RATE]
    } else {
        host.sample_rate()
    };
    let ss = cantus_engine::fx::saturator::settings(host.spec());
    // The ball falls at about 20 dB a second at 60 frames a second.
    let peak = tel[telemetry::IN_LINEAR].max(0.0);
    st.ball = if peak >= st.ball {
        peak
    } else {
        st.ball * 0.96
    };
    let mut chips = std::mem::take(&mut st.chips);
    let mut chips_os = std::mem::take(&mut st.chips_os);
    let chip = [
        chips.latency(ss.latency() as f32, sr),
        chips_os.oversampling(ss.oversampling as u32),
    ];
    let out_db = tel[telemetry::OUT_PEAK];
    let meter = (tel[telemetry::BLOCKS] > 0.0).then_some(frame::Levels {
        level: [out_db; 2],
        hold: [out_db; 2],
    });
    let classic = FACES.classic();
    // The ⋯ menu's faces (ADR 0190).
    let rows = FACES.rows();
    let look = frame::Look {
        kind: EffectKind::Saturator,
        chips: &chip,
        meter,
        more: Faces::more(&rows),
    };
    let mut chrome = std::mem::take(&mut st.chrome);
    let out = frame::show(ui, host, &mut chrome, &look, |ui, s, body, host| {
        if classic {
            body_ui(host, st, ui, s, body, &tel, &ss)
        } else {
            proj::body_ui(host, st, ui, s, body, &tel, &ss)
        }
    });
    st.chrome = chrome;
    st.chips = chips;
    st.chips_os = chips_os;
    if let Some(id) = FACES.picked(out.more) {
        st.view = Some(id);
    }
    // The projection moves only while sound comes through, a drag is held or the harmonics
    // wait to be measured: else it holds and asks for no frame (ADR 0192). Classic draws as
    // it always has.
    let measured = st
        .harmonics
        .as_ref()
        .is_some_and(|h| h.fresh(&ss, st.test_level));
    frame::Out {
        at_rest: !classic && !st.proj.live() && st.drag.is_none() && measured,
        ..out
    }
}

/// The widths of the cells' cards at 100 %, left to right: drive, tone, crush, output —
/// each cell as wide as its whole word in the language shown (round 47: «CORTE GRAVE»,
/// «FRECUENCIA», «Medio» and «Lados» were cut in Spanish).
fn cell_widths(ui: &egui::Ui, s: &Style, host: &dyn FxHost) -> [f32; 4] {
    let cells = |keys: &[&str]| -> f32 {
        let w: f32 = keys.iter().map(|k| fit(ui, s, host, k)).sum();
        w + 4.0 * keys.len().saturating_sub(1) as f32
    };
    [
        controls::cells_width(&[Size::XL, Size::M, Size::M]) + 4.0 + LED_W + 16.0,
        cells(&TONE_KEYS) + 16.0,
        cells(&CRUSH_KEYS) + 16.0,
        cells(&OUT_KEYS) + 4.0 + out_column(ui, s) + 16.0,
    ]
}

/// The tone, crush and output cards' cells, left to right.
const TONE_KEYS: [&str; 3] = ["lo_cut", "tone", "hi_cut"];
const CRUSH_KEYS: [&str; 2] = ["bits", "rate"];
const OUT_KEYS: [&str; 2] = ["mix", "out"];

/// A medium cell's width at 100 %: its knob's, or its whole word's when that is wider.
fn fit(ui: &egui::Ui, s: &Style, host: &dyn FxHost, key: &str) -> f32 {
    match host.spec().kind.param(key) {
        Some(i) => controls::fit_width(ui, s, i.label_key, Size::M),
        None => controls::cells_width(&[Size::M]),
    }
}

/// The output card's column at 100 %: 112 pt, or what the channel switch's three whole
/// words need.
fn out_column(ui: &egui::Ui, s: &Style) -> f32 {
    let need = crate::kit::segmented::label_need(ui.ctx(), &CHAN_LABELS, s) / s.k.max(0.01);
    OUT_COLUMN.max((3.0 * need).ceil())
}

/// What the output card's switch says: both channels, the middle, the sides.
const CHAN_LABELS: [Src<'static>; 3] = [
    Src::Key("sat.chan_short.0"),
    Src::Key("sat.chan_short.1"),
    Src::Key("sat.chan_short.2"),
];

/// The width of the drive card's switch column, and of the output card's (at least).
const LED_W: f32 = 64.0;
const OUT_COLUMN: f32 = 112.0;
/// The model list's width.
const MODEL_W: f32 = 168.0;

/// Fervor inside the frame: the models, the curve and the harmonics; the cells under them.
fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    ss: &SatSettings,
) {
    // r45:polish — greyed words in the theme's disabled ink, units of measure at 4.5:1 on
    // the Tolex ("Hz" 4.4:1 on its grain).
    let s = &crate::views::fx::modfx::faced(s);
    let k = s.k;
    let mut g = Grid::new(body, s);
    let area = g.rest();
    let gap = s.d(4.0);
    let row2 = controls::card_height(Size::XL) * k;
    let row1 = (area.height() - row2 - gap).max(200.0 * k);

    // Row 1: the model, the curve, the harmonics.
    let curve_w = (row1 - band::TITLE * k).min(area.width() * 0.42);
    let model_w = MODEL_W * k;
    let rest = area.width() - model_w - curve_w - 2.0 * gap;
    let total = area.width() - 2.0 * gap;
    let fr1 = [model_w / total, curve_w / total, rest / total];
    let r1: Vec<Rect> = g.row(row1, &fr1).collect();
    model_card(host, ui, s, r1[0], ss);
    curve::card(host, st, ui, s, r1[1], tel, ss);
    harm::card(host, st, ui, s, r1[2], ss);

    // Row 2: the cells.
    let w = cell_widths(ui, s, host);
    let sum: f32 = w.iter().sum();
    let fr2 = w.map(|x| x / sum);
    let r2: Vec<Rect> = g.row(row2, &fr2).collect();
    drive_card(host, ui, s, r2[0], ss);
    tone_card(host, ui, &s.function(Function::Tone), r2[1]);
    crush_card(host, ui, &s.function(Function::Mod), r2[2], ss, tel);
    output_card(host, ui, &s.function(Function::Output), r2[3], tel);
}

/// The models as a column of keys, each with a small picture of its curve, and what the
/// chosen one is, in words, under them.
fn model_card(host: &mut dyn FxHost, ui: &mut egui::Ui, s: &Style, rect: Rect, ss: &SatSettings) {
    let now = ss.model.index();
    controls::card(ui, s, rect, Src::Key("fx.sat.model"), None, |ui, cr| {
        let inner = cr.body;
        let k = s.k;
        let row = s.d(26.0);
        let gap = s.d(3.0);
        let mut y = inner.top();
        for (i, key) in MODEL_KEYS.iter().enumerate() {
            let r = Rect::from_min_size(pos2(inner.left(), y), vec2(inner.width(), row));
            y += row + gap;
            let resp = ui.interact(r, ui.id().with(("sat-model", i)), Sense::click());
            let st = crate::kit::State::of(&resp, false).lit(i == now);
            with_brush(ui.painter(), |b| {
                controls::paint_key(b, r, s, st, Src::Str(""));
                let g = Rect::from_min_size(
                    pos2(r.left() + 6.0 * k, r.top() + 4.0 * k),
                    vec2(r.height() - 8.0 * k, r.height() - 8.0 * k),
                );
                let ink = if i == now { s.t.text } else { s.hue };
                glyph(b, g, Model::from_index(i), ink, k);
                let words = Rect::from_min_max(pos2(g.right() + 7.0 * k, r.top()), r.max);
                // r45:polish — 4.5:1 on the key's ramp («Tape» 3.4:1 on its lit key).
                let ink = if i == now { s.t.text } else { s.t.label };
                let t = Text::key(
                    key,
                    Role::Control,
                    crate::views::fx::modfx::key_word(s, i == now, ink),
                )
                .caps(false)
                .align(Align2::LEFT_CENTER)
                .policy(Policy::Elide(Elide::End));
                let _ = ktext::paint(b, words, &t, s.tk());
            });
            // Each model's button is the parameter's control (review 2 of ADR 0062, #44).
            let name = host
                .spec()
                .kind
                .param("model")
                .map_or("", |p| frame::tr(p.label_key));
            let learnt = controls::stepped_offer(ui, s, host, "model", name, &resp);
            if resp.clicked() && i != now && !learnt {
                host.set("model", i as f32, None);
            }
            if resp.hovered() {
                hint::set_text(
                    ui.ctx(),
                    frame::tr(key),
                    frame::tr(MODEL_WORDS[i]),
                    Caps::NONE,
                );
            }
        }
        // What the chosen model is, in two short lines; then what its character does.
        y += gap;
        for key in [MODEL_WORDS[now], MODEL_HOW[now]] {
            let line = Rect::from_min_size(
                pos2(inner.left() + 2.0 * k, y),
                vec2(inner.width(), 16.0 * k),
            );
            y += 16.0 * k;
            if line.bottom() > inner.bottom() + 1.0 {
                break;
            }
            with_brush(ui.painter(), |b| {
                let t = Text::key(key, Role::Body, s.t.text_dim)
                    .caps(false)
                    .align(Align2::LEFT_CENTER)
                    .policy(Policy::Elide(Elide::End));
                let _ = ktext::paint(b, line, &t, s.tk());
            });
        }
        y += 8.0 * k;
        let cap = Rect::from_min_size(
            pos2(inner.left() + 2.0 * k, y),
            vec2(inner.width(), 14.0 * k),
        );
        let line = cap
            .translate(vec2(0.0, 14.0 * k))
            .with_max_y(cap.bottom() + 16.0 * k);
        if line.bottom() <= inner.bottom() + 1.0 {
            with_brush(ui.painter(), |b| {
                let c = Text::key(CHAR_KEYS[now], Role::Micro, s.hue)
                    .caps(true)
                    .align(Align2::LEFT_CENTER)
                    .policy(Policy::Elide(Elide::End));
                let _ = ktext::paint(b, cap, &c, s.tk());
                let t = Text::key(CHAR_WORDS[now], Role::Body, s.t.text_dim)
                    .caps(false)
                    .align(Align2::LEFT_CENTER)
                    .policy(Policy::Elide(Elide::End));
                let _ = ktext::paint(b, line, &t, s.tk());
            });
        }
    });
}

/// A model's curve in a small square: the line of no change faint, the curve over it.
pub fn glyph(b: &mut crate::kit::Brush, r: Rect, model: Model, ink: egui::Color32, k: f32) {
    let lut = glyph_lut();
    // Each model where its character shows: the fold folding, the clip's corner.
    let (drive, ch) = match model {
        Model::Tape => (12.0, 0.5),
        Model::Tube => (12.0, 1.0),
        Model::Drive => (14.0, 0.5),
        Model::Fuzz => (20.0, 0.9),
        Model::Clip => (9.0, 0.05),
        Model::Fold => (24.0, 0.0),
        Model::Curve => (0.0, 0.5),
    };
    let scale = if model == Model::Curve { 1.0 } else { 0.5 };
    let sh = fervor::Shaper::new(model, drive, ch, 0.0, &lut[..]);
    let n = 49;
    let mut pts = [Pos2::ZERO; 49];
    let span = 1.0f32;
    for (i, p) in pts.iter_mut().enumerate() {
        let x = -span + 2.0 * span * i as f32 / (n - 1) as f32;
        let y = (sh.apply(x * scale, &lut[..]) / 1.25).clamp(-1.0, 1.0);
        *p = pos2(
            r.center().x + x * r.width() * 0.5,
            r.center().y - y * r.height() * 0.5,
        );
    }
    b.segment(r.left_bottom(), r.right_top(), k, Ink::a(ink, 0.25), false);
    b.polyline(&pts, 1.6 * k, ink);
}

/// The drawn model's picture: an S with a kink, so it reads as "drawn".
fn glyph_lut() -> &'static [f32; fervor::LUT_N + 1] {
    use std::sync::OnceLock;
    static LUT: OnceLock<Box<[f32; fervor::LUT_N + 1]>> = OnceLock::new();
    LUT.get_or_init(|| {
        let mut c = fervor::CurveSpec::default();
        c.points[0] = Some(fervor::Point {
            x: 0.25,
            y: 0.55,
            t: 0.0,
        });
        c.points[1] = Some(fervor::Point {
            x: 0.6,
            y: 0.6,
            t: 0.0,
        });
        c.hi = 0.95;
        let mut lut = Box::new([0.0f32; fervor::LUT_N + 1]);
        c.table(&mut lut);
        lut
    })
}

// ---- the cells ----------------------------------------------------------------------------

use std::fmt::Write as _;

fn db_pill(v: f32, b: &mut String) {
    crate::views::fx::modfx::db_pill(v, b);
}

fn lo_pill(v: f32, b: &mut String) {
    if v <= 20.5 {
        b.push_str(frame::tr("sat.off"));
    } else {
        controls::write_readout(v, "Hz", b);
    }
}

fn hi_pill(v: f32, b: &mut String) {
    if v >= 19_999.0 {
        b.push_str(frame::tr("sat.off"));
    } else {
        controls::write_readout(v, "Hz", b);
    }
}

fn bits_pill(v: f32, b: &mut String) {
    if v >= 23.99 {
        b.push_str(frame::tr("sat.off"));
    } else {
        let _ = write!(b, "{v:.1} bit");
    }
}

fn rate_pill(v: f32, b: &mut String) {
    if v >= 49_999.0 {
        b.push_str(frame::tr("sat.off"));
    } else {
        controls::write_readout(v, "Hz", b);
    }
}

fn pct_pill(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0}%", v * 100.0);
}

fn bias_pill(v: f32, b: &mut String) {
    let _ = write!(b, "{:+.0}%", v * 100.0);
}

/// The drive (the device's one large knob), the model's character under its own name,
/// the bias, and ×100.
fn drive_card(host: &mut dyn FxHost, ui: &mut egui::Ui, s: &Style, rect: Rect, ss: &SatSettings) {
    let s = &s.function(Function::Dynamics);
    controls::card(ui, s, rect, Src::Key("sat.card.drive"), None, |ui, _| {
        controls::param_with(ui, s, host, "drive", Size::XL, Some(&db_pill));
        let model = ss.model.index();
        let ch = host.spec().get("char");
        ui.add_enabled_ui(ss.model != Model::Curve, |ui| {
            if let Some(info) = EffectKind::Saturator.param("char") {
                let out = controls::Cell::param(info, ch)
                    .size(Size::M)
                    .label(Src::Key(CHAR_KEYS[model]))
                    .name(frame::tr(CHAR_KEYS[model]))
                    .format(&pct_pill)
                    .show_in(ui, s, host, "char");
                if let Some(v) = out.changed {
                    host.set("char", v, Some("char"));
                }
                if out.done {
                    host.end_gesture();
                }
            }
        });
        controls::param_with(ui, s, host, "bias", Size::M, Some(&bias_pill));
        controls::column(ui, s, LED_W, |ui| {
            controls::led_param(ui, s, host, "boost", Src::Key("fx.sat.boost"), LED_W);
            controls::caption(ui, s, Src::Key("sat.boost_note"), LED_W);
        });
    });
}

/// Before and after the curve: the low cut that tightens it, the tilt, the high cut.
fn tone_card(host: &mut dyn FxHost, ui: &mut egui::Ui, s: &Style, rect: Rect) {
    controls::card(ui, s, rect, Src::Key("sat.card.tone"), None, |ui, _| {
        let pills: [controls::Pill<'_>; 3] = [&lo_pill, &db_pill, &hi_pill];
        for (key, pill) in TONE_KEYS.into_iter().zip(pills) {
            let w = fit(ui, s, host, key);
            controls::param_cell(ui, s, host, key, Size::M, Some(pill), Some(w), None);
        }
    });
}

/// Bits and rate.
fn crush_card(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    rect: Rect,
    _ss: &SatSettings,
    _tel: &[f32; 64],
) {
    controls::card(ui, s, rect, Src::Key("sat.card.crush"), None, |ui, _| {
        let pills: [controls::Pill<'_>; 2] = [&bits_pill, &rate_pill];
        for (key, pill) in CRUSH_KEYS.into_iter().zip(pills) {
            let w = fit(ui, s, host, key);
            controls::param_cell(ui, s, host, key, Size::M, Some(pill), Some(w), None);
        }
    });
}

/// The blend, the output, the level match and what is coloured.
fn output_card(host: &mut dyn FxHost, ui: &mut egui::Ui, s: &Style, rect: Rect, tel: &[f32; 64]) {
    controls::card(ui, s, rect, Src::Key("sat.card.output"), None, |ui, _| {
        let pills: [controls::Pill<'_>; 2] = [&pct_pill, &db_pill];
        for (key, pill) in OUT_KEYS.into_iter().zip(pills) {
            let w = fit(ui, s, host, key);
            controls::param_cell(ui, s, host, key, Size::M, Some(pill), Some(w), None);
        }
        let col = out_column(ui, s);
        controls::column(ui, s, col, |ui| {
            controls::led_param(ui, s, host, "auto", Src::Key("sat.match"), col);
            let on = host.spec().get("auto") >= 0.5;
            let m = if on { tel[telemetry::MATCH] } else { 0.0 };
            let mut text = String::new();
            let _ = write!(text, "{m:+.1} dB");
            controls::readout(ui, s, &text, true, frame::tr("sat.match_tip"), col);
            controls::segmented_param(ui, s, host, "chan", &CHAN_LABELS, col);
        });
    });
}

/// The inspector's picture: the curve, and the settings in one line.
pub fn preview(ui: &mut egui::Ui, spec: &EffectSpec) -> egui::Response {
    let st = Style::current().function(frame::hue_of(EffectKind::Saturator));
    let ink = Ink::of(&st);
    let ss = cantus_engine::fx::saturator::settings(spec);
    let h = space::GRID * 14.0;
    let (rect, resp) = ui.allocate_exact_size(vec2(ui.available_width(), h), Sense::click());
    let sq = Rect::from_min_size(rect.min, vec2(h, h)).shrink(space::S1);
    let (shaper, lut) = fervor::static_curve(&ss);
    with_brush(&ui.painter_at(rect), |b| {
        canvas::ground_b(b, rect, &ink, st.hue_tok);
        b.segment(
            sq.left_bottom(),
            sq.right_top(),
            b.px(),
            ink.grid_strong,
            false,
        );
        let mut pts = [Pos2::ZERO; 65];
        for (i, p) in pts.iter_mut().enumerate() {
            let x = -1.0 + 2.0 * i as f32 / 64.0;
            let y = (shaper.apply(x, &lut[..]) / curve::Y_SPAN).clamp(-1.0, 1.0);
            *p = pos2(
                sq.center().x + x * sq.width() * 0.5,
                sq.center().y - y * sq.height() * 0.5,
            );
        }
        b.polyline(&pts, 1.5, ink.hue);
        let words = Rect::from_min_max(pos2(sq.right() + space::S2, rect.top()), rect.max);
        canvas::line_in(
            b,
            words,
            Role::Body,
            ink.text,
            st.tk(),
            format_args!(
                "{} \u{b7} {:+.1} dB \u{b7} {}\u{d7} \u{b7} {} {:.0}%",
                frame::tr(MODEL_KEYS[ss.model.index()]),
                ss.total_drive_db(),
                ss.oversampling,
                frame::tr("fx.sat.mix"),
                ss.mix * 100.0,
            ),
        );
        let edge = if resp.hovered() { ink.hue } else { ink.edge };
        canvas::edge_b(b, rect, &Ink { edge, ..ink });
    });
    if resp.hovered() {
        hint::set_text(ui.ctx(), frame::tr("sat.preview_tip"), "", Caps::NONE);
    }
    resp
}

/// The settings `--editor saturator` and the screenshot tool open it with: tape on a drum
/// bus, driven, 4× oversampled.
pub fn demo_setup(app: &mut CantusApp, strip: StripId, effect: EffectId) {
    DawHost::new(app, strip, effect, "saturator").set_many(
        &[
            ("model", 0.0),
            ("drive", 16.0),
            ("char", 0.6),
            ("bias", 0.15),
            ("lo_cut", 30.0),
            ("tone", 1.5),
            ("os", 2.0),
            ("mix", 0.85),
        ],
        "cmd.fx_preset",
    );
}

/// A bass line and a kick under a hat: two seconds of something to colour.
pub fn demo_signal(seconds: f32, sr: f32) -> Vec<f32> {
    let n = (seconds * sr) as usize;
    let mut seed = 5u32;
    let mut noise = move || {
        seed ^= seed << 13;
        seed ^= seed >> 17;
        seed ^= seed << 5;
        seed as f32 / u32::MAX as f32 * 2.0 - 1.0
    };
    let beat = (sr * 60.0 / 120.0) as usize;
    (0..n)
        .map(|i| {
            let tb = (i % beat) as f32 / sr;
            let t = i as f32 / sr;
            let kick = 0.7
                * (-tb * 14.0).exp()
                * (std::f32::consts::TAU * (50.0 + 90.0 * (-tb * 30.0).exp()) * tb).sin();
            let note = [55.0f32, 55.0, 65.4, 49.0][(i / beat) % 4];
            let bass = 0.35 * (std::f32::consts::TAU * note * t).sin()
                + 0.12 * (std::f32::consts::TAU * note * 2.0 * t).sin();
            let hat = 0.05 * noise() * (-(((i + beat / 2) % (beat / 2)) as f32 / sr) * 60.0).exp();
            kick + bass + hat
        })
        .collect()
}

/// What a playing engine would feed the editor, for screenshots with no engine.
pub fn demo_feed(app: &mut CantusApp) {
    let Some((strip, effect, _)) = app.fx.open else {
        return;
    };
    let Some(spec) = app
        .project()
        .strip(strip)
        .and_then(|s| s.effect(effect))
        .map(|e| e.spec.clone())
    else {
        return;
    };
    let sr = 48_000.0;
    let mut f = fervor::Fervor::new(sr);
    f.set(&cantus_engine::fx::saturator::settings(&spec));
    f.reset();
    let x = demo_signal(1.0, sr);
    let mut t = [0.0f32; 64];
    let mut pairs = Vec::with_capacity(x.len() * 2);
    for chunk in x.chunks(480) {
        let (mut l, mut r) = (chunk.to_vec(), chunk.to_vec());
        f.process(&mut l, &mut r);
        f.write_telemetry(&mut t);
        for (a, o) in chunk.iter().zip(&l) {
            pairs.push(*a);
            pairs.push(*o);
        }
    }
    app.fx.feed(&pairs);
    app.fx.injected = Some(t);
}
