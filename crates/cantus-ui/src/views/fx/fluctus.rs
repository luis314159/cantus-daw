//! Fluctus's editor: the volume shaper (ADR 0055).
//!
//! The references are Xfer's LFO Tool and Nicky Romero's Kickstart: the first a curve you
//! draw, the second one knob and a few shapes. Fluctus is the curve, drawn with the kit and
//! edited as the automation editor's clips are (the same six segment shapes and tension):
//! drag a point (Shift: off the sixteenth grid), double-click to add one or take it away,
//! drag a segment up or down to bend it, choose the selected point's segment shape below.
//! The playhead is the song's; the curve's length is a note value. Pumping presets cover
//! the classic sidechain shapes without a key.
//!
//! Since round 51 the window is **an editor with its sound** (`fluctus_editor.rs`, ADR 0190's
//! way) with a shape library (ADR 0194, `fluctus_library.rs`). The cards it wore before stay
//! as *Classic* in the ⋯ menu (`unit_views`: `{"fluctus": "classic"}`).

use super::board::Faces;
use super::controls::{self, Size};
use super::frame;
use super::host::{DawHost, FxHost};
use super::modfx;
use super::FactoryPreset;
use crate::app::CantusApp;
use crate::kit::shell::Grid;
use crate::kit::text::Src;
use crate::kit::{Function, Style};
use cantus_core::{EffectId, EffectKind, EffectSpec, StripId};
use cantus_dsp::fluctus::{Curve, FluctusSettings};
use egui::Rect;
use std::fmt::Write as _;

#[path = "fluctus_curve.rs"]
mod curve;

/// The editor with its sound, the face of round 51.
#[path = "fluctus_editor.rs"]
pub mod editor;

/// The user's own shapes on disk (ADR 0194).
#[path = "fluctus_library.rs"]
pub mod library;

/// Its two faces: the editor with its sound (the default) and the one before it.
pub const FACES: Faces = Faces {
    unit: "fluctus",
    own: ("editor", "face.fluctus.new"),
};

pub use curve::curve_points;

const KIND: EffectKind = EffectKind::VolumeShaper;

/// Factory presets: the classic pumps without a key, gates and swells.
// r37:library — the factory presets are data now: crates/cantus-ui/presets/ (ADR 0101).
pub const FACTORY_PRESETS: &[FactoryPreset] = &[];

/// What the editor remembers between frames.
#[derive(Debug, Default)]
pub struct State {
    effect: Option<EffectId>,
    pub chrome: frame::Chrome,
    chips: frame::ChipText,
    /// The point whose segment the shape row edits.
    pub selected: Option<usize>,
    /// A drag on the curve.
    drag: Option<curve::Grab>,
    /// Numbers that fold the steps of one drag into one undo step.
    gesture: u64,
    /// Where the curve's plot was drawn last frame (tests point at it).
    pub plot: Option<Rect>,
    /// The title's words ("1/4 · 128 BPM"), formatted when they change.
    title: (f32, f32, String),
    /// What the editor face remembers (round 51).
    pub face: editor::Editor,
    /// A face chosen in the ⋯ menu this frame, for the host to keep.
    view: Option<&'static str>,
}

pub fn framed(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    strip: StripId,
    effect: EffectId,
) -> frame::Out {
    let mut st = std::mem::take(&mut app.fx.fluctus);
    if st.effect != Some(effect) {
        st = State {
            effect: Some(effect),
            ..State::default()
        };
    }
    st.chrome.reset_for(effect.0);
    let out = editor(
        &mut DawHost::new(app, strip, effect, "fluctus"),
        &mut st,
        ui,
    );
    // The face chosen is the user's for every Fluctus, kept in the settings.
    if let Some(id) = st.view.take() {
        app.set_unit_view(FACES.unit, id);
    }
    app.fx.fluctus = st;
    out
}

pub fn editor(host: &mut dyn FxHost, st: &mut State, ui: &mut egui::Ui) -> frame::Out {
    let tel = host.telemetry();
    let sr = host.sample_rate();
    let fs = cantus_engine::fx::fluctus::settings(host.spec());
    let mut chips = std::mem::take(&mut st.chips);
    let chip = [chips.latency(0.0, sr)];
    let classic = FACES.classic();
    if !classic {
        let now = ui.input(|i| i.time);
        st.face.hear(host, &tel, &fs, now);
    }
    // The editor at rest leaves its frame's meter empty too: no old level, nothing moving.
    let rests = !classic && !st.face.now.fresh;
    let meter = modfx::out_meter(&tel).map(|now| if rests { frame::Levels::SILENT } else { now });
    // The ⋯ menu's faces (ADR 0190), when units wear their own.
    let rows = FACES.rows();
    let look = frame::Look {
        kind: KIND,
        chips: &chip,
        meter,
        more: Faces::more(&rows),
    };
    let mut chrome = std::mem::take(&mut st.chrome);
    let out = frame::show(ui, host, &mut chrome, &look, |ui, s, body, host| {
        if classic {
            body_ui(host, st, ui, s, body, &tel, &fs)
        } else {
            editor::body_ui(host, st, ui, s, body, &fs)
        }
    });
    st.chrome = chrome;
    st.chips = chips;
    if let Some(id) = FACES.picked(out.more) {
        st.view = Some(id);
    }
    frame::Out {
        at_rest: !classic && !st.face.live(),
        ..out
    }
}

const SHAPE_W: f32 = 300.0;

fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    fs: &FluctusSettings,
) {
    // In its own face, the unit's accent, never the theme's modulation hue (round 32).
    let s = &modfx::body(s);
    let k = s.k;
    let mut g = Grid::new(body, s);
    let area = g.rest();
    let gap = s.d(4.0);
    let row2 = controls::card_height(Size::XL) * k;
    let row1 = (area.height() - row2 - gap).max(220.0 * k);
    let r1: Vec<Rect> = g.row(row1, &[1.0]).collect();
    let sm = modfx::own(s, Function::Dynamics);
    curve::card(host, st, ui, &sm, r1[0], tel, fs);

    let w = [
        controls::cells_width(&[Size::XL, Size::M]) + 16.0,
        controls::cells_width(&[Size::M, Size::M, Size::M, Size::M]) + 16.0,
        SHAPE_W + 4.0 + controls::cells_width(&[Size::M]) + 16.0,
        controls::cells_width(&[Size::M]) + 16.0,
    ];
    let sum: f32 = w.iter().sum();
    let r2: Vec<Rect> = g.row(row2, &w.map(|x| x / sum)).collect();
    controls::card(
        ui,
        &sm,
        r2[0],
        Src::Key("fluctus.card.depth"),
        None,
        |ui, _| {
            controls::param_with(ui, &sm, host, "depth", Size::XL, Some(&modfx::pct_pill));
            controls::param_with(ui, &sm, host, "smooth", Size::M, Some(&modfx::ms_pill));
        },
    );
    let smod = modfx::own(s, Function::Mod);
    controls::card(
        ui,
        &smod,
        r2[1],
        Src::Key("fluctus.card.cycle"),
        None,
        |ui, _| {
            controls::param_with(ui, &smod, host, "div", Size::M, Some(&modfx::div_pill));
            controls::param_with(ui, &smod, host, "offset", Size::M, Some(&modfx::pct_pill));
            // r51 (ADR 0196): what starts the cycle, and the level a hit needs.
            controls::param_with(ui, &smod, host, "trigger", Size::M, None);
            controls::param_with(ui, &smod, host, "thresh", Size::M, Some(&modfx::db_pill));
        },
    );
    curve::point_card(host, st, ui, &sm, r2[2], fs, SHAPE_W);
    let so = modfx::own(s, Function::Output);
    controls::card(
        ui,
        &so,
        r2[3],
        Src::Key("fluctus.card.output"),
        None,
        |ui, _| {
            controls::param_with(ui, &so, host, "out", Size::M, Some(&modfx::db_pill));
        },
    );
}

/// The level the curve gives at `phase`, with the depth in it: what the editor draws.
pub fn level_at(fs: &FluctusSettings, curve: &Curve, phase: f32) -> f32 {
    1.0 - fs.depth * (1.0 - curve.at(phase))
}

pub fn preview(ui: &mut egui::Ui, spec: &EffectSpec) -> egui::Response {
    let fs = cantus_engine::fx::fluctus::settings(spec);
    let c = Curve::new(&fs.points, cantus_engine::fx::fluctus::shape_at);
    // The cycle's note value is its rate: named once, as the amount.
    let words = modfx::PreviewWords {
        mode: frame::tr("fluctus.preview"),
        rate: modfx::PreviewRate::Off,
        amount: &DivWords(modfx::div_word_of(spec.get("div"))),
    };
    modfx::preview_strip(ui, spec, &words, &|cyc| {
        2.0 * c.at((cyc - cyc.floor()) as f32) - 1.0
    })
}

/// A cycle's note value, for the preview's line.
struct DivWords(&'static str);

impl std::fmt::Display for DivWords {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(self.0)
    }
}

/// The settings `--editor fluctus` and the screenshot tool open it with: the classic pump
/// on the quarters, a third point bending the recovery.
pub fn demo_setup(app: &mut CantusApp, strip: StripId, effect: EffectId) {
    DawHost::new(app, strip, effect, "fluctus").set_many(
        &[
            ("depth", 0.9),
            ("p2.on", 1.0),
            ("p2.x", 0.25),
            ("p2.y", 0.8),
            ("p2.t", 0.4),
        ],
        "cmd.fx_preset",
    );
}

/// What a playing engine would feed the editor, for screenshots with no engine.
pub fn demo_feed(app: &mut CantusApp) {
    let Some(spec) = modfx::open_spec(app) else {
        return;
    };
    let mut d = cantus_dsp::fluctus::Fluctus::new(48_000.0, cantus_engine::fx::fluctus::shape_at);
    let fs = cantus_engine::fx::fluctus::settings(&spec);
    d.set(&fs);
    d.reset();
    // The sound before and after over one cycle (r51: the editor face draws it).
    let span = ((fs.beats * 60.0 / modfx::demo_tempo() * 48_000.0) as usize).max(1);
    let mut sound = editor::Sound::default();
    let mut at = 0usize;
    modfx::demo_run(
        &mut |l, r, pos| {
            // A steady tone (960 Hz and its octave: whole periods in each column of the
            // display), so the sound after shows the curve's shape and nothing else.
            for (i, (x, y)) in l.iter_mut().zip(r.iter_mut()).enumerate() {
                let t = (at + i) as f32 / 48_000.0;
                let tau = std::f32::consts::TAU;
                let v = 0.4 * cantus_dsp::math::sin(tau * 960.0 * t)
                    + 0.15 * cantus_dsp::math::sin(tau * 1_920.0 * t);
                *x = v;
                *y = v;
            }
            let mut dry = [0.0f32; 480];
            let n = l.len().min(480);
            dry[..n].copy_from_slice(&l[..n]);
            d.set_transport(&pos);
            d.process(l, r);
            let gain = cantus_dsp::math::db_to_gain(fs.out_db);
            for i in 0..n {
                sound.mark((at + i) % span, span, dry[i], l[i], gain);
            }
            at += n;
        },
        1.2,
    );
    let mut t = [0.0f32; 64];
    d.telemetry(&mut t);
    app.fx.injected = Some(t);
    if let Some((_, effect, _)) = app.fx.open {
        if app.fx.fluctus.effect != Some(effect) {
            app.fx.fluctus = State {
                effect: Some(effect),
                ..State::default()
            };
        }
    }
    sound.hold();
    app.fx.fluctus.face.sound = sound;
}

/// "1/4 · 128 BPM" into `out`.
fn title_words(fs_div: f32, tempo: f32, out: &mut String) {
    let note = modfx::div_word_of(fs_div);
    let _ = write!(out, "{note} \u{b7} {tempo:.0} BPM");
}
