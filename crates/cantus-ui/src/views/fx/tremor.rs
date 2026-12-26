//! Tremor's editor: tremolo, auto-pan and the harmonic tremolo (ADR 0055).
//!
//! The references (FL's Fruity Panomatic and its tremolo presets, Soundtoys Tremolator,
//! Waves' and Logic's tremolos, Kilohearts Trance Gate) agree on the controls and differ
//! on what they show: most show a knob's value and nothing of the movement. Here the
//! **movement display** draws what the level (or the pan, or the two halves of the
//! harmonic mode) will do over the next two cycles — the shape, the soft edge, the swing,
//! the stereo spread — with the playhead where the unit is now, and the rate in words
//! ("1/8 · 128 BPM").
//!
//! Since round 51 the window is **an amplifier** (`tremor_amp.rs`, ADR 0190's way): the
//! chart in a chrome window over an engraved plate of big dials. The cards it wore before
//! stay as *Classic* in the ⋯ menu (`unit_views`: `{"tremor": "classic"}`).

use super::board::Faces;
use super::controls::{self, Size};
use super::frame;
use super::host::{DawHost, FxHost};
use super::modfx::{self, LfoCard};
use super::FactoryPreset;
use crate::app::CantusApp;
use crate::kit::shell::Grid;
use crate::kit::text::Src;
use crate::kit::{Function, Style};
use cantus_core::{EffectId, EffectKind, EffectSpec, StripId};
use cantus_dsp::modfx_clock::tel;
use cantus_dsp::modfx_lfo::Rate;
use cantus_dsp::tremor::{Mode, TremorSettings, T_CYCLE};
use egui::{pos2, Rect};

const KIND: EffectKind = EffectKind::Tremolo;

/// The amplifier, the face of round 51.
#[path = "tremor_amp.rs"]
pub mod amp;

/// Its two faces: the amplifier (the default) and the one before it.
pub const FACES: Faces = Faces {
    unit: "tremor",
    own: ("amp", "face.tremor.new"),
};

/// Factory presets: a label key and the parameters it sets (what a preset does not name
/// goes back to its default).
// r37:library — the factory presets are data now: crates/cantus-ui/presets/ (ADR 0101).
pub const FACTORY_PRESETS: &[FactoryPreset] = &[];

/// The modes' names and what each does, by index.
const MODE_KEYS: [&str; 3] = ["tremor.mode.0", "tremor.mode.1", "tremor.mode.2"];
const MODE_WORDS: [&str; 3] = ["tremor.words.0", "tremor.words.1", "tremor.words.2"];

/// What the editor remembers between frames.
#[derive(Debug, Default)]
pub struct State {
    /// The effect this state belongs to.
    effect: Option<EffectId>,
    /// The device frame: the preset, its lists.
    pub chrome: frame::Chrome,
    chips: frame::ChipText,
    /// Where the movement display was drawn last frame (tests point at it).
    pub display: Option<Rect>,
    /// Where the mode keys were drawn last frame, in their strip (round 44).
    pub modes: Option<[Rect; 8]>,
    /// What the amplifier remembers (round 51).
    pub amp: amp::Amp,
    /// A face chosen in the ⋯ menu this frame, for the host to keep.
    view: Option<&'static str>,
}

impl State {
    /// This state for `effect`: a new one when it was another's.
    fn held_by(self, effect: EffectId) -> State {
        if self.effect == Some(effect) {
            return self;
        }
        State {
            effect: Some(effect),
            ..State::default()
        }
    }
}

/// Tremor's editor in Cantus's own window: the host is the project.
pub fn framed(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    strip: StripId,
    effect: EffectId,
) -> frame::Out {
    let mut st = std::mem::take(&mut app.fx.tremor).held_by(effect);
    st.chrome.reset_for(effect.0);
    let out = editor(&mut DawHost::new(app, strip, effect, "tremor"), &mut st, ui);
    // The face chosen is the user's for every Tremor, kept in the settings.
    if let Some(id) = st.view.take() {
        app.set_unit_view(FACES.unit, id);
    }
    app.fx.tremor = st;
    out
}

/// Tremor's editor on any host (ADR 0020): Cantus's window, or a plug-in window inside
/// another DAW.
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
    let ts = cantus_engine::fx::tremor::settings(host.spec());
    let mut chrome = std::mem::take(&mut st.chrome);
    let out = frame::show(ui, host, &mut chrome, &look, |ui, s, body, host| {
        if classic {
            body_ui(host, st, ui, s, body, &tel, &ts)
        } else {
            amp::body_ui(host, st, ui, s, body, &tel, &ts)
        }
    });
    st.chrome = chrome;
    st.chips = chips;
    if let Some(id) = FACES.picked(out.more) {
        st.view = Some(id);
    }
    frame::Out {
        // The amplifier rests with its unit; the cards ask for frames as they always did.
        at_rest: !classic && !st.amp.moving(),
        ..out
    }
}

const LFO: LfoCard = LfoCard {
    shapes: &cantus_dsp::modfx_lfo::Shape::ALL,
    edge: true,
    swing: true,
    spread: true,
    offset: true,
};

fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    ts: &TremorSettings,
) {
    // In its own face, the unit's accent, never the theme's modulation hue (round 32).
    let s = &modfx::body(s);
    let k = s.k;
    let mut g = Grid::new(body, s);
    let area = g.rest();
    let gap = s.d(4.0);
    let row2 = controls::card_height(Size::XL) * k;
    // Round 44 (the owner's choice from a mock-up): the modes in a strip across the top,
    // the display the whole width under it — no column of keys over empty ground.
    let row0 = modfx::MODE_STRIP_H * k;
    let row1 = (area.height() - row0 - row2 - 2.0 * gap).max(160.0 * k);
    let strip = g.full(row0);
    st.modes = Some(modfx::mode_strip(
        host,
        ui,
        &modfx::own(s, Function::Mod),
        strip,
        "mode",
        "fx.tremor.mode",
        &MODE_KEYS,
        &MODE_WORDS,
        &|b, r, i, ink| mode_glyph(b, r, i, ink, k),
    ));
    let shown = g.full(row1);
    display_card(host, st, ui, s, shown, tel, ts);

    let w = [
        controls::cells_width(&[Size::XL]) + 16.0,
        modfx::lfo_card_width(&LFO),
        controls::cells_width(&[Size::M, Size::M]) + 16.0,
    ];
    let sum: f32 = w.iter().sum();
    let r2: Vec<Rect> = g.row(row2, &w.map(|x| x / sum)).collect();
    controls::card(
        ui,
        s,
        r2[0],
        Src::Key("tremor.card.depth"),
        None,
        |ui, _| {
            controls::param_with(ui, s, host, "depth", Size::XL, Some(&modfx::pct_pill));
        },
    );
    modfx::lfo_card(host, ui, &modfx::own(s, Function::Mod), r2[1], &LFO);
    let so = modfx::own(s, Function::Output);
    controls::card(
        ui,
        &so,
        r2[2],
        Src::Key("tremor.card.output"),
        None,
        |ui, _| {
            let on = ts.mode == Mode::Harmonic;
            let r = ui.add_enabled_ui(on, |ui| {
                controls::param(ui, &so, host, "xover", Size::M);
            });
            let (name, why) = ("fx.tremor.xover", "tremor.greyed.xover");
            modfx::greyed_tip(ui, &r.response, on, name, why);
            controls::param_with(ui, &so, host, "out", Size::M, Some(&modfx::db_pill));
        },
    );
}

/// The movement display in a card: the level (or the pan, or the two halves) over two
/// cycles.
fn display_card(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    rect: Rect,
    tel: &[f32; 64],
    ts: &TremorSettings,
) {
    let (top, bottom, title) = match ts.mode {
        Mode::Tremolo => (
            "tremor.top.level",
            "tremor.bottom.level",
            "tremor.card.level",
        ),
        Mode::Pan => ("tremor.top.pan", "tremor.bottom.pan", "tremor.card.pan"),
        Mode::Harmonic => (
            "tremor.top.level",
            "tremor.bottom.level",
            "tremor.card.halves",
        ),
    };
    let s = modfx::own(s, Function::Mod);
    controls::card(ui, &s, rect, Src::Key(title), None, |ui, cr| {
        let r = cr.body;
        st.display = Some(r);
        let depth = ts.depth;
        // Where the unit is on it (round 51: the phase alone counted Start and Swing twice).
        let (place, base) = place_at(ts, tel);
        let curve = |c: f64| movement_at(ts, base + c);
        // A chart recorder's pen and ticks over the shape (round 32).
        let extras = modfx::Extras {
            marks: modfx::face::Marks::Chart,
            place: Some(place),
            ..Default::default()
        };
        modfx::movement_with(
            ui,
            &s,
            r,
            host,
            tel,
            &curve,
            frame::tr(top),
            frame::tr(bottom),
            &extras,
        );
        if depth == 0.0 {
            modfx::idle_note(ui, &s, r, "tremor.idle");
        }
    });
}

/// What the display draws `c` cycles in, as the two curves (−1…1): each channel's gain
/// (tremolo), each channel's place in the balance (auto-pan: the DSP's
/// `balance_gains(depth · m)`), the low and the high half's gains (harmonic). The tests
/// hold it against what the DSP plays.
pub fn movement_at(ts: &TremorSettings, c: f64) -> (f32, f32) {
    let depth = ts.depth;
    let (l, r) = modfx::lfo_at(&ts.lfo, ts.spread, c);
    let gain = |g: f32| 2.0 * g - 1.0;
    match ts.mode {
        Mode::Tremolo => {
            let g = |m: f32| 1.0 - depth * (0.5 - 0.5 * m);
            (gain(g(l)), gain(g(r)))
        }
        Mode::Pan => (depth * l, depth * r),
        Mode::Harmonic => {
            let lo = 1.0 - depth * (0.5 - 0.5 * l);
            let hi = 1.0 - depth * (0.5 + 0.5 * l);
            (gain(lo), gain(hi))
        }
    }
}

/// Where the unit is on the chart (0 … 2 cycles), and the even cycle the chart starts at.
///
/// `tel::PHASE_L` is the phase *within* a cycle as swing leaves it, the start phase in it;
/// the chart's curve is drawn from the start of the song's cycle and carries both. So the
/// phase is put back into its cycle ([`T_CYCLE`]) of its pair, and the start phase taken off.
pub fn place_at(ts: &TremorSettings, t: &[f32; 64]) -> (f64, f64) {
    let (p, n) = (f64::from(t[tel::PHASE_L]), f64::from(t[T_CYCLE]));
    let s = swing_of(ts);
    let pair = (n * 0.5).floor() * 2.0;
    let q = if n - pair < 0.5 {
        pair + p * (1.0 + s)
    } else {
        pair + 1.0 + s + p * (1.0 - s)
    };
    let c = q - ts.lfo.offset;
    let base = (c * 0.5).floor() * 2.0;
    (c - base, base)
}

/// The swing as the LFO plays it: how much longer than its half the first cycle of a pair
/// is (0 … ½), and none on a free clock.
pub fn swing_of(ts: &TremorSettings) -> f64 {
    if matches!(ts.lfo.rate, Rate::Beats(_)) {
        f64::from(ts.lfo.swing.clamp(0.0, 1.0)) * 0.5
    } else {
        0.0
    }
}

/// A mode's picture: a wave under an envelope (tremolo), a ball between two sides (pan),
/// two waves crossing (harmonic).
fn mode_glyph(b: &mut crate::kit::Brush, r: Rect, i: usize, ink: egui::Color32, k: f32) {
    const N: usize = 25;
    let mut a = [egui::Pos2::ZERO; N];
    let mut c = [egui::Pos2::ZERO; N];
    for j in 0..N {
        let x = j as f32 / (N - 1) as f32;
        let w = cantus_dsp::math::sin(std::f32::consts::TAU * x);
        let x_at = r.left() + r.width() * x;
        let (ya, yc) = match i {
            0 => (0.5 + 0.5 * w, 0.0),
            1 => (w, -w),
            _ => (0.5 + 0.5 * w, 0.5 - 0.5 * w),
        };
        a[j] = pos2(x_at, r.center().y - ya * r.height() * 0.45);
        c[j] = pos2(x_at, r.center().y - yc * r.height() * 0.45);
    }
    b.polyline(&a, 1.5 * k, ink);
    if i != 0 {
        b.polyline(&c, 1.0 * k, crate::kit::color::with_alpha(ink, 0.5));
    } else {
        b.hline(r.left(), r.right(), r.center().y + r.height() * 0.0, k, ink);
    }
}

/// The inspector's picture: the movement in a strip, and the settings in one line.
pub fn preview(ui: &mut egui::Ui, spec: &EffectSpec) -> egui::Response {
    let ts = cantus_engine::fx::tremor::settings(spec);
    let mode = frame::tr(MODE_KEYS[ts.mode as usize]);
    let words = modfx::PreviewWords {
        mode,
        rate: modfx::PreviewRate::Spec(spec),
        amount: &modfx::Pct(ts.depth),
    };
    modfx::preview_strip(ui, spec, &words, &|c| movement_at(&ts, c).0)
}

/// The settings `--editor tremor` and the screenshot tool open it with: a gated pulse on
/// the eighths, the right channel a quarter cycle ahead.
pub fn demo_setup(app: &mut CantusApp, strip: StripId, effect: EffectId) {
    DawHost::new(app, strip, effect, "tremor").set_many(
        &[
            ("depth", 0.75),
            ("div", 11.0),
            ("shape", 2.0),
            ("edge", 0.35),
            ("swing", 0.25),
            ("spread", 90.0),
        ],
        "cmd.fx_preset",
    );
}

/// What a playing engine would feed the editor, for screenshots with no engine: the DSP
/// run for a moment at 128 BPM.
pub fn demo_feed(app: &mut CantusApp) {
    let (Some(spec), Some((_, effect, _))) = (modfx::open_spec(app), app.fx.open) else {
        return;
    };
    let mut d = cantus_dsp::tremor::Tremor::new(48_000.0);
    d.set(&cantus_engine::fx::tremor::settings(&spec));
    d.reset();
    let mut t = [0.0f32; 64];
    modfx::demo_run(
        &mut |l, r, pos| {
            d.set_transport(&pos);
            d.process(l, r);
        },
        0.6,
    );
    d.telemetry(&mut t);
    // The picture is the open effect's, also before its first frame.
    let mut st = std::mem::take(&mut app.fx.tremor).held_by(effect);
    st.amp.pin(&t);
    app.fx.tremor = st;
    app.fx.injected = Some(t);
}
