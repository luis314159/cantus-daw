//! Phasis's editor: the phaser (ADR 0055).
//!
//! The references (the MXR Phase 90 and the Small Stone, FL's Fruity Phaser, Soundtoys
//! PhaseMistress, Kilohearts Phaser) offer stages, rate and feedback; few show where the
//! notches are. Phasis draws the **sweep** — the stages' frequency over two cycles between
//! its bounds — and **the response now**: every notch and peak the cascade, the mix and the
//! feedback make at the present frequency, computed as the unit computes it.
//!
//! Since round 51 the window is **a sweep map** (`phasis_sweep.rs`, ADR 0190's way): the
//! notches as lanes over two cycles beside the response now on one frequency axis, over a
//! stomp plate; its maths is the DSP's (`phasis_law.rs`). The cards it wore before stay as
//! *Classic* in the ⋯ menu (`unit_views`: `{"phasis": "classic"}`).

use super::board::Faces;
use super::canvas::{self, Ink};
use super::controls::{self, Size};
use super::frame;
use super::host::{DawHost, FxHost};
use super::modfx::{self, LfoCard};
use super::FactoryPreset;
use crate::app::CantusApp;
use crate::kit::shell::Grid;
use crate::kit::text::{Role, Src, Text};
use crate::kit::{with_brush, Function, Style};
use cantus_core::{EffectId, EffectKind, EffectSpec, StripId};
use cantus_dsp::modfx_lfo::Shape;
use cantus_dsp::phasis::{sweep_hz, PhasisSettings, T_FC_L};
use egui::{pos2, vec2, Align2, Pos2, Rect};
use std::fmt::Write as _;

const KIND: EffectKind = EffectKind::Phaser;

/// The DSP's notch law and its sweep over time: what the face draws from.
#[path = "phasis_law.rs"]
pub mod law;
/// The sweep map, the face of round 51.
#[path = "phasis_sweep.rs"]
pub mod sweep;

/// Its two faces: the sweep map (the default) and the cards before it.
pub const FACES: Faces = Faces {
    unit: "phasis",
    own: ("sweep", "face.phasis.new"),
};

/// Factory presets: a label key and the parameters it sets. The pedals as their circuits
/// sweep: four stages, a few hundred hertz to a couple of kilohertz.
// r37:library — the factory presets are data now: crates/cantus-ui/presets/ (ADR 0101).
pub const FACTORY_PRESETS: &[FactoryPreset] = &[];

/// What the editor remembers between frames.
#[derive(Debug, Default)]
pub struct State {
    effect: Option<EffectId>,
    pub chrome: frame::Chrome,
    chips: frame::ChipText,
    ends: (f32, f32, String, String),
    /// Where the sweep display was drawn last frame (the glass in the sweep map's face).
    pub display: Option<Rect>,
    /// What the sweep map remembers (round 51).
    pub sweep: sweep::Face,
    /// A face chosen in the ⋯ menu this frame, for the host to keep.
    view: Option<&'static str>,
}

pub fn framed(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    strip: StripId,
    effect: EffectId,
) -> frame::Out {
    let mut st = std::mem::take(&mut app.fx.phasis);
    if st.effect != Some(effect) {
        st = State {
            effect: Some(effect),
            ..State::default()
        };
    }
    st.chrome.reset_for(effect.0);
    let out = editor(&mut DawHost::new(app, strip, effect, "phasis"), &mut st, ui);
    // The face chosen is the user's for every Phasis, kept in the settings.
    if let Some(id) = st.view.take() {
        app.set_unit_view(FACES.unit, id);
    }
    app.fx.phasis = st;
    out
}

pub fn editor(host: &mut dyn FxHost, st: &mut State, ui: &mut egui::Ui) -> frame::Out {
    let tel = host.telemetry();
    let sr = host.sample_rate();
    let mut chips = std::mem::take(&mut st.chips);
    let chip = [chips.latency(0.0, sr)];
    let classic = FACES.classic();
    // The ⋯ menu's faces (ADR 0190), when units wear their own.
    let rows = FACES.rows();
    let look = frame::Look {
        kind: KIND,
        chips: &chip,
        meter: modfx::out_meter(&tel),
        more: Faces::more(&rows),
    };
    let ps = cantus_engine::fx::phasis::settings(host.spec());
    let mut chrome = std::mem::take(&mut st.chrome);
    let out = frame::show(ui, host, &mut chrome, &look, |ui, s, body, host| {
        if classic {
            body_ui(host, st, ui, s, body, &tel, &ps)
        } else {
            sweep::body_ui(host, st, ui, s, body, &tel, &ps)
        }
    });
    st.chrome = chrome;
    st.chips = chips;
    if let Some(id) = FACES.picked(out.more) {
        st.view = Some(id);
    }
    // The sweep map moves only with the unit's blocks (or a bound held): stopped, it
    // rests and asks for no frame (ADR 0106, 0115). Classic draws as it always has.
    frame::Out {
        at_rest: !classic && !st.sweep.live(),
        ..out
    }
}

const LFO: LfoCard = LfoCard {
    shapes: &Shape::ALL,
    edge: true,
    swing: false,
    spread: true,
    offset: false,
};

const RESPONSE_W: f32 = 380.0;

fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    ps: &PhasisSettings,
) {
    // In its own face, the unit's accent, never the theme's modulation hue (round 32).
    let s = &modfx::body(s);
    let k = s.k;
    let mut g = Grid::new(body, s);
    let area = g.rest();
    let gap = s.d(4.0);
    let row2 = controls::card_height(Size::XL) * k;
    let row1 = (area.height() - row2 - gap).max(200.0 * k);
    let total = area.width() - gap;
    let rw = RESPONSE_W * k;
    let r1: Vec<Rect> = g.row(row1, &[(total - rw) / total, rw / total]).collect();
    let sm = modfx::own(s, Function::Mod);
    sweep_card(host, st, ui, &sm, r1[0], tel, ps);
    response_card(ui, &modfx::own(s, Function::Tone), r1[1], tel, ps);

    let w = [
        controls::cells_width(&[Size::XL, Size::M, Size::M]) + 16.0 + 48.0, // fx3:arca: the feedback's whole word
        controls::cells_width(&[Size::M; 3]) + CIRCUIT_W + 20.0,            // fx3:arca
        modfx::lfo_card_width(&LFO) + modfx::WHOLE_EXTRA,                   // fx3:arca
    ];
    let sum: f32 = w.iter().sum();
    let r2: Vec<Rect> = g.row(row2, &w.map(|x| x / sum)).collect();
    controls::card(
        ui,
        &sm,
        r2[0],
        Src::Key("phasis.card.mix"),
        None,
        |ui, _| {
            controls::param_with(ui, &sm, host, "mix", Size::XL, Some(&modfx::pct_pill));
            whole(ui, &sm, host, "fb", Some(&fb_pill)); // fx3:arca
            controls::param_with(ui, &sm, host, "out", Size::M, Some(&modfx::db_pill));
        },
    );
    let st_ = modfx::own(s, Function::Tone);
    // fx3:arca — the circuit: the classic stages, or the lamp vibe's four photocells (its
    // intensity in their place: its stages and range are the circuit's own).
    let vibe = ps.style == cantus_dsp::phasis::PhasisStyle::Vibe;
    let title = if vibe {
        "phasis.card.lamp"
    } else {
        "phasis.card.stages"
    };
    controls::card(ui, &st_, r2[1], Src::Key(title), None, |ui, _| {
        controls::column_centred(
            ui,
            &st_,
            CIRCUIT_W,
            controls::column_height(true, 1) + 5.0 + 18.0,
            |ui| {
                controls::caption(ui, &st_, Src::Key("fx.phasis.style"), CIRCUIT_W);
                let labels = [Src::Key("fx.phasis.style.0"), Src::Key("fx.phasis.style.1")];
                controls::segmented_param(ui, &st_, host, "style", &labels, CIRCUIT_W);
                let about = if vibe {
                    "phasis.style.1.about"
                } else {
                    "phasis.style.0.about"
                };
                controls::line(ui, &st_, frame::tr(about), st_.t.text_dim, CIRCUIT_W);
            },
        );
        if vibe {
            // Its own cell, wide enough for the word in every language.
            let spec = host.spec();
            if let Some(info) = spec.kind.param("intensity") {
                let out = controls::Cell::param(info, spec.get("intensity"))
                    .size(Size::M)
                    .width(88.0)
                    .show_in(ui, &st_, host, "intensity");
                if let Some(v) = out.changed {
                    host.set("intensity", v, Some("intensity"));
                }
                if out.done {
                    host.end_gesture();
                }
            }
        } else {
            controls::param_with(ui, &st_, host, "stages", Size::M, Some(&stages_pill));
            controls::param(ui, &st_, host, "lo", Size::M);
            controls::param(ui, &st_, host, "hi", Size::M);
        }
    });
    modfx::lfo_card_as(host, ui, &sm, r2[2], &LFO, true); // fx3:arca
}

/// The circuit's column (its switch and its line), at 100 %. fx3:arca
const CIRCUIT_W: f32 = 176.0;

fn fb_pill(v: f32, b: &mut String) {
    let _ = write!(b, "{:+.0}%", v * 100.0);
}

fn stages_pill(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.0}");
}

fn sweep_card(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    rect: Rect,
    tel: &[f32; 64],
    ps: &PhasisSettings,
) {
    let (lo, hi) = (ps.lo_hz.min(ps.hi_hz), ps.hi_hz.max(ps.lo_hz));
    if st.ends.0 != lo || st.ends.1 != hi || st.ends.2.is_empty() {
        st.ends.0 = lo;
        st.ends.1 = hi;
        st.ends.2.clear();
        st.ends.3.clear();
        controls::write_readout(hi, "Hz", &mut st.ends.2);
        controls::write_readout(lo, "Hz", &mut st.ends.3);
    }
    controls::card(
        ui,
        s,
        rect,
        Src::Key("phasis.card.sweep"),
        None,
        |ui, cr| {
            let r = cr.body;
            st.display = Some(r);
            // The LFO's value is the sweep's place on the log scale between the bounds.
            let curve = |c: f64| modfx::lfo_at(&ps.lfo, ps.spread, c);
            modfx::movement(ui, s, r, host, tel, &curve, &st.ends.2, &st.ends.3);
            if ps.mix == 0.0 {
                modfx::idle_note(ui, s, r, "phasis.idle");
            }
        },
    );
}

/// The response of the phaser at the stages' frequency `fc`, dB at `f` Hz, as the unit
/// computes it at 48 kHz: `g_d + g_w·A/(1 − fb·z⁻¹·A)`, `A` the cascade of TPT allpasses
/// `(z⁻¹ − c)/(1 − c·z⁻¹)` with `c = (1 − g)/(1 + g)`, `g = tan(π·fc/fs)`.
pub fn response_db(ps: &PhasisSettings, fc: f32, f: f32) -> f32 {
    let fs = 48_000.0f64;
    let (gd, gw) = cantus_dsp::concentus::mix_gains(ps.mix);
    let w = std::f64::consts::TAU * f64::from(f) / fs;
    let g = cantus_dsp::math::tan(std::f64::consts::PI * f64::from(fc).min(0.45 * fs) / fs);
    let c = (1.0 - g) / (1.0 + g);
    let (s1, c1) = cantus_dsp::math::sin_cos(w);
    let z1 = (c1, -s1);
    let mul = |a: (f64, f64), b: (f64, f64)| (a.0 * b.0 - a.1 * b.1, a.0 * b.1 + a.1 * b.0);
    let div = |a: (f64, f64), b: (f64, f64)| {
        let d = b.0 * b.0 + b.1 * b.1;
        ((a.0 * b.0 + a.1 * b.1) / d, (a.1 * b.0 - a.0 * b.1) / d)
    };
    let stage = div((z1.0 - c, z1.1), (1.0 - c * z1.0, -c * z1.1));
    let mut a = (1.0, 0.0);
    for _ in 0..ps.stages.clamp(2, 12) {
        a = mul(a, stage);
    }
    let fb = f64::from(ps.feedback);
    let loop_ = {
        let za = mul(z1, a);
        (1.0 - fb * za.0, -fb * za.1)
    };
    let wet = div(a, loop_);
    let y = (f64::from(gd) + f64::from(gw) * wet.0, f64::from(gw) * wet.1);
    (10.0 * cantus_dsp::math::log10((y.0 * y.0 + y.1 * y.1).max(1e-12))) as f32
}

fn response_card(ui: &mut egui::Ui, s: &Style, rect: Rect, tel: &[f32; 64], ps: &PhasisSettings) {
    let seen = tel[cantus_dsp::modfx_clock::tel::BLOCKS] > 0.0;
    let fc = if seen {
        tel[T_FC_L]
    } else {
        sweep_hz(ps.lo_hz, ps.hi_hz, 0.0)
    };
    controls::card(
        ui,
        s,
        rect,
        Src::Key("phasis.card.response"),
        None,
        |ui, cr| {
            let r = cr.body;
            let ink = Ink::of(s);
            let k = s.k;
            let plot = r.shrink2(vec2(8.0 * k, 16.0 * k));
            const N: usize = 240;
            let mut pts = [Pos2::ZERO; N];
            let (top, bottom) = (12.0f32, -36.0f32);
            let x_of =
                |f: f32| plot.left() + plot.width() * cantus_dsp::math::log10(f / 20.0) / 3.0;
            for (i, p) in pts.iter_mut().enumerate() {
                let f = 20.0 * cantus_dsp::math::powf(1000.0f32, i as f32 / (N - 1) as f32);
                let db = response_db(ps, fc, f).clamp(bottom, top);
                *p = pos2(
                    x_of(f),
                    plot.top() + plot.height() * (top - db) / (top - bottom),
                );
            }
            with_brush(&ui.painter_at(r), |b| {
                canvas::ground_b(b, r, &ink, s.hue_tok);
                for db in [0.0f32, -12.0, -24.0] {
                    let y = plot.top() + plot.height() * (top - db) / (top - bottom);
                    let c = if db == 0.0 { ink.grid_strong } else { ink.grid };
                    b.hline(plot.left(), plot.right(), y, b.px(), c);
                }
                // The sweep's bounds and where the stages sit now.
                for f in [ps.lo_hz, ps.hi_hz] {
                    let x = x_of(f.clamp(20.0, 20_000.0));
                    canvas::dashed(
                        b,
                        pos2(x, plot.top()),
                        pos2(x, plot.bottom()),
                        b.px(),
                        ink.faint,
                        4.0 * k,
                        3.0 * k,
                    );
                }
                b.vline(
                    x_of(fc.clamp(20.0, 20_000.0)),
                    plot.top(),
                    plot.bottom(),
                    1.0 * k,
                    ink.text,
                );
                b.area(&pts, plot.bottom(), ink.fill(0.5));
                canvas::trace(b, &pts, 1.6 * k, ink.hue, &ink);
                // Every notch the cascade makes now, marked on the axis, in its own face
                // (round 32).
                if let Some(c) = modfx::face::second_voice(s, &ink) {
                    modfx::face::notches(b, &pts, plot.bottom(), plot.height() * 0.12, k, c);
                }
                for (word, at) in [("100", 100.0f32), ("1k", 1_000.0), ("10k", 10_000.0)] {
                    let t = Text::new(word, Role::Micro, ink.dim);
                    canvas::put(
                        b,
                        pos2(x_of(at), r.bottom() - 2.0 * k),
                        Align2::CENTER_BOTTOM,
                        &t,
                        k,
                        None,
                    );
                }
                canvas::putf(
                    b,
                    pos2(r.right() - 6.0 * k, r.top() + 3.0 * k),
                    Align2::RIGHT_TOP,
                    Role::Value,
                    ink.text,
                    k,
                    Some(ink.plate),
                    format_args!("{:.0} Hz", fc),
                );
                canvas::edge_b(b, r, &ink);
            });
        },
    );
}

pub fn preview(ui: &mut egui::Ui, spec: &EffectSpec) -> egui::Response {
    let ps = cantus_engine::fx::phasis::settings(spec);
    let words = modfx::PreviewWords {
        mode: frame::tr("phasis.preview"),
        rate: modfx::PreviewRate::Spec(spec),
        amount: &modfx::Pct(ps.mix),
    };
    modfx::preview_strip(ui, spec, &words, &|c| {
        modfx::lfo_at(&ps.lfo, ps.spread, c).0
    })
}

/// The settings `--editor phasis` and the screenshot tool open it with: a Small Stone with
/// its colour switch on.
pub fn demo_setup(app: &mut CantusApp, strip: StripId, effect: EffectId) {
    DawHost::new(app, strip, effect, "phasis").set_many(
        &[
            ("mix", 0.5),
            ("lo", 100.0),
            ("hi", 3_500.0),
            ("rate", 0.3),
            ("fb", 0.5),
            ("spread", 90.0),
        ],
        "cmd.fx_preset",
    );
}

/// What a playing engine would feed the editor, for screenshots with no engine: the
/// family's chord through the real DSP, held at the board's moment (the sweep a little past
/// its top, falling: the stages at 2.15 kHz between 100 Hz and 3.5 kHz).
pub fn demo_feed(app: &mut CantusApp) {
    let Some(spec) = modfx::open_spec(app) else {
        return;
    };
    let ps = cantus_engine::fx::phasis::settings(&spec);
    let mut d = cantus_dsp::phasis::Phasis::new(48_000.0);
    d.set(&ps);
    d.reset();
    // The lamp vibe's light warms from cold: two whole cycles more bring it to the light
    // the sweep map draws (its steady state), at the same moment of the cycle.
    let warm = match (ps.style, ps.lfo.rate) {
        (cantus_dsp::phasis::PhasisStyle::Vibe, cantus_dsp::modfx_lfo::Rate::Hz(hz)) => {
            (2.0 / hz.max(0.1)) as f32
        }
        _ => 0.0,
    };
    modfx::demo_run(
        &mut |l, r, pos| {
            d.set_transport(&pos);
            d.process(l, r);
        },
        1.232 + warm,
    );
    let mut t = [0.0f32; 64];
    d.telemetry(&mut t);
    app.fx.injected = Some(t);
}

/// fx3:arca — a medium knob whose cell is as wide as its parameter's whole name (never its
/// short form: "Realimentación", not "Realim.").
pub(super) fn whole(
    ui: &mut egui::Ui,
    s: &Style,
    host: &mut dyn FxHost,
    key: &'static str,
    pill: Option<controls::Pill<'_>>,
) {
    let spec = host.spec();
    let Some(info) = spec.param(key) else {
        return;
    };
    let mut c = controls::Cell::param(info, spec.get(key))
        .size(Size::M)
        .width(super::arca::words::cell_width(ui, info.label_key));
    if let Some(f) = pill {
        c = c.format(f);
    }
    let out = c.show_in(ui, s, host, key);
    if let Some(v) = out.changed {
        host.set(key, v, Some(key));
    }
    if out.done {
        host.end_gesture();
    }
}
