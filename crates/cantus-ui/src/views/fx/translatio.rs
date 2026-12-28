//! Translatio's editor: the frequency shifter (ADR 0055).
//!
//! A frequency shifter is easy to misread as a pitch shifter. So the editor draws what it
//! does to a **harmonic tone** (220 Hz and its overtones): the partials before, faint, and
//! after, each moved by the same number of hertz — no longer harmonic — with the passes the
//! feedback adds at their levels, and the left and right sidebands in "both". The shift's
//! movement over two LFO cycles sits beside it, and the Hilbert pair's measured quality
//! (its sections and its sideband rejection) is printed in the corner.
//!
//! Since round 51 the window is **a receiver** (`translatio_rack.rs`,
//! `translatio_screen.rs`, ADR 0190's way): a 19" rack front, the partials of what the unit
//! hears on a phosphor screen with a linear hertz scale, each moved by the same shift, and
//! the shift tuned on a slide-rule dial with a big chicken head. The cards it wore before
//! stay as *Classic* in the ⋯ menu (`unit_views`: `{"translatio": "classic"}`).

use super::board::Faces;
use super::canvas::{self, Ink};
use super::controls::{self, Size};
use super::frame;
use super::host::{DawHost, FxHost};
use super::modfx::{self, LfoCard};
use super::FactoryPreset;
use crate::app::CantusApp;
use crate::kit::shell::Grid;
use crate::kit::text::{self as ktext, Role, Src, Text};
use crate::kit::{with_brush, Brush, Fill, Function, Style};
use cantus_core::{EffectId, EffectKind, EffectSpec, StripId};
use cantus_dsp::modfx_lfo::Shape;
use cantus_dsp::translatio::{Side, TranslatioSettings, T_REJECTION, T_SECTIONS};
use egui::{pos2, vec2, Align2, Color32, Rect};
use std::fmt::Write as _;

const KIND: EffectKind = EffectKind::FreqShift;

/// The receiver, the face of round 51.
#[path = "translatio_rack.rs"]
pub mod rack;
/// Its phosphor screen: the partials moved.
#[path = "translatio_screen.rs"]
pub mod screen;

/// Its two faces: the receiver (the default) and the cards before it.
pub const FACES: Faces = Faces {
    unit: "translatio",
    own: ("receiver", "face.translatio.new"),
};

/// Factory presets: a label key and the parameters it sets.
// r37:library — the factory presets are data now: crates/cantus-ui/presets/ (ADR 0101).
pub const FACTORY_PRESETS: &[FactoryPreset] = &[];

const SIDE_KEYS: [&str; 3] = [
    "translatio.side.0",
    "translatio.side.1",
    "translatio.side.2",
];

/// What the editor remembers between frames.
#[derive(Debug, Default)]
pub struct State {
    effect: Option<EffectId>,
    pub chrome: frame::Chrome,
    chips: frame::ChipText,
    ends: (f32, f32, String, String),
    /// Where the shift display was drawn last frame (the receiver's screen in its face).
    pub display: Option<Rect>,
    /// What the receiver remembers (round 51).
    pub rack: rack::Rack,
    /// A face chosen in the ⋯ menu this frame, for the host to keep.
    view: Option<&'static str>,
}

pub fn framed(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    strip: StripId,
    effect: EffectId,
) -> frame::Out {
    let mut st = std::mem::take(&mut app.fx.translatio);
    if st.effect != Some(effect) {
        st = State {
            effect: Some(effect),
            ..State::default()
        };
    }
    st.chrome.reset_for(effect.0);
    let out = editor(
        &mut DawHost::new(app, strip, effect, "translatio"),
        &mut st,
        ui,
    );
    // The face chosen is the user's for every Translatio, kept in the settings.
    if let Some(id) = st.view.take() {
        app.set_unit_view(FACES.unit, id);
    }
    app.fx.translatio = st;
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
    let ts = cantus_engine::fx::translatio::settings(host.spec());
    let mut chrome = std::mem::take(&mut st.chrome);
    let out = frame::show(ui, host, &mut chrome, &look, |ui, s, body, host| {
        if classic {
            body_ui(host, st, ui, s, body, &tel, &ts)
        } else {
            rack::body_ui(host, st, ui, s, body, &tel, &ts)
        }
    });
    st.chrome = chrome;
    st.chips = chips;
    if let Some(id) = FACES.picked(out.more) {
        st.view = Some(id);
    }
    out
}

const LFO: LfoCard = LfoCard {
    shapes: &Shape::ALL,
    edge: false,
    swing: false,
    spread: false,
    offset: false,
};

const SIDE_W: f32 = 168.0;

fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    ts: &TranslatioSettings,
) {
    // In its own face, the unit's accent, never the theme's modulation hue (round 32).
    let s = &modfx::body(s);
    let k = s.k;
    let mut g = Grid::new(body, s);
    let area = g.rest();
    let gap = s.d(4.0);
    let row2 = controls::card_height(Size::XL) * k;
    let row1 = (area.height() - row2 - gap).max(200.0 * k);
    let r1: Vec<Rect> = g.row(row1, &[0.42, 0.58]).collect();
    let sm = modfx::own(s, Function::Mod);
    shift_card(host, st, ui, &sm, r1[0], tel, ts);
    partials_card(ui, &modfx::own(s, Function::Tone), r1[1], tel, ts);

    let w = [
        controls::cells_width(&[Size::XL, Size::M, Size::M]) + 4.0 + SIDE_W + 16.0,
        modfx::lfo_card_width(&LFO),
        controls::cells_width(&[Size::M; 2]) + 16.0,
    ];
    let sum: f32 = w.iter().sum();
    let r2: Vec<Rect> = g.row(row2, &w.map(|x| x / sum)).collect();
    controls::card(
        ui,
        &sm,
        r2[0],
        Src::Key("translatio.card.shift"),
        None,
        |ui, _| {
            controls::param_with(ui, &sm, host, "shift", Size::XL, Some(&shift_pill));
            controls::param_with(ui, &sm, host, "fb", Size::M, Some(&modfx::pct_pill));
            controls::param_with(ui, &sm, host, "lfo", Size::M, Some(&swing_pill));
            controls::column_centred(ui, &sm, SIDE_W, controls::column_height(true, 1), |ui| {
                controls::caption(ui, &sm, Src::Key("translatio.side_caption"), SIDE_W);
                let labels = SIDE_KEYS.map(Src::Key);
                controls::segmented_param(ui, &sm, host, "side", &labels, SIDE_W);
            });
        },
    );
    modfx::region(ui, r2[1], ts.lfo_hz > 0.0, |ui| {
        modfx::lfo_card(host, ui, &sm, r2[1], &LFO);
    });
    let so = modfx::own(s, Function::Output);
    controls::card(
        ui,
        &so,
        r2[2],
        Src::Key("translatio.card.output"),
        None,
        |ui, _| {
            controls::param_with(ui, &so, host, "mix", Size::M, Some(&modfx::pct_pill));
            controls::param_with(ui, &so, host, "out", Size::M, Some(&modfx::db_pill));
        },
    );
}

fn shift_pill(v: f32, b: &mut String) {
    if v.abs() < 10.0 {
        let _ = write!(b, "{v:+.2} Hz");
    } else {
        let _ = write!(b, "{v:+.0} Hz");
    }
}

fn swing_pill(v: f32, b: &mut String) {
    let _ = write!(b, "\u{b1}{v:.0} Hz");
}

fn shift_card(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    rect: Rect,
    tel: &[f32; 64],
    ts: &TranslatioSettings,
) {
    let span = ts.lfo_hz.max(1.0);
    if st.ends.0 != ts.shift_hz || st.ends.1 != span || st.ends.2.is_empty() {
        st.ends.0 = ts.shift_hz;
        st.ends.1 = span;
        st.ends.2.clear();
        st.ends.3.clear();
        let _ = write!(st.ends.2, "{:+.0} Hz", ts.shift_hz + span);
        let _ = write!(st.ends.3, "{:+.0} Hz", ts.shift_hz - span);
    }
    controls::card(
        ui,
        s,
        rect,
        Src::Key("translatio.card.movement"),
        None,
        |ui, cr| {
            let r = cr.body;
            st.display = Some(r);
            let swing = ts.lfo_hz / span;
            let curve = |c: f64| {
                let (l, _) = modfx::lfo_at(&ts.lfo, 0.0, c);
                (l * swing, l * swing)
            };
            modfx::movement(ui, s, r, host, tel, &curve, &st.ends.2, &st.ends.3);
            if ts.mix == 0.0 {
                modfx::idle_note(ui, s, r, "translatio.idle");
            }
        },
    );
}

/// The partials a 220 Hz harmonic tone becomes, left (`0`) and right (`1`): each harmonic
/// moved by the shift (or its mirror below zero), and each feedback pass again, at the
/// feedback's level per pass. Returns how many were written.
pub fn partials(ts: &TranslatioSettings, out: &mut [(f32, f32, u8); 64]) -> usize {
    let mut count = 0;
    let passes = if ts.feedback > 0.0 { 4 } else { 1 };
    for ch in 0..2u8 {
        let sign = match (ts.side, ch) {
            (Side::Up, _) | (Side::Both, 0) => 1.0,
            _ => -1.0,
        };
        for h in 1..=6 {
            let base = 220.0 * h as f32;
            let amp = 1.0 / h as f32;
            for pass in 1..=passes {
                if count >= out.len() {
                    return count;
                }
                let level = amp * cantus_dsp::math::powi(ts.feedback.max(0.0), pass - 1);
                let f = (base + sign * ts.shift_hz * pass as f32).abs();
                out[count] = (f, level, ch);
                count += 1;
            }
        }
    }
    count
}

fn partials_card(
    ui: &mut egui::Ui,
    s: &Style,
    rect: Rect,
    tel: &[f32; 64],
    ts: &TranslatioSettings,
) {
    controls::card(
        ui,
        s,
        rect,
        Src::Key("translatio.card.partials"),
        None,
        |ui, cr| {
            let r = cr.body;
            let ink = Ink::of(s);
            let k = s.k;
            let plot = r.shrink2(vec2(8.0 * k, 18.0 * k));
            let x_of = |f: f32| {
                plot.left()
                    + plot.width() * cantus_dsp::math::log10(f.clamp(50.0, 5_000.0) / 50.0) / 2.0
            };
            let (top, bottom) = (0.0f32, -36.0f32);
            let y_of = |amp: f32| {
                let db = (20.0 * cantus_dsp::math::log10(amp.max(1e-6))).clamp(bottom, top);
                plot.top() + plot.height() * (top - db) / (top - bottom)
            };
            let mut parts = [(0.0f32, 0.0f32, 0u8); 64];
            let n = partials(ts, &mut parts);
            let both = ts.side == Side::Both;
            // The right channel in "both": a hue far from the card's, named in the legend.
            let right = right_ink(s);
            with_brush(&ui.painter_at(r), |b| {
                canvas::ground_b(b, r, &ink, s.hue_tok);
                for db in [-12.0f32, -24.0] {
                    let y = plot.top() + plot.height() * (top - db) / (top - bottom);
                    b.hline(plot.left(), plot.right(), y, b.px(), ink.grid);
                }
                // The tone's own harmonics, faint.
                for h in 1..=6 {
                    let f = 220.0 * h as f32;
                    let x = x_of(f);
                    canvas::dashed(
                        b,
                        pos2(x, plot.bottom()),
                        pos2(x, y_of(1.0 / h as f32)),
                        1.2 * k,
                        ink.faint,
                        3.0 * k,
                        3.0 * k,
                    );
                }
                // The shift carried across: an arrow from each harmonic to where it lands
                // (the first pass of the left side), along the plot's floor (round 32).
                let lane = plot.bottom() - 5.0 * k;
                let sign = if ts.side == Side::Down { -1.0 } else { 1.0 };
                let own = modfx::face::own_face(s);
                for h in (1..=6).filter(|_| own) {
                    let f0 = 220.0 * h as f32;
                    let f1 = (f0 + sign * ts.shift_hz).abs();
                    if (50.0..=5_000.0).contains(&f1) {
                        let (x0, x1) = (x_of(f0), x_of(f1));
                        modfx::face::arrow(b, pos2(x0, lane), pos2(x1, lane), 1.2 * k, k, ink.dim);
                    }
                }
                for &(f, amp, ch) in &parts[..n] {
                    if ch == 1 && !both {
                        continue;
                    }
                    if !(50.0..=5_000.0).contains(&f) {
                        continue;
                    }
                    let x = x_of(f) + if both && ch == 1 { 2.0 * k } else { 0.0 };
                    let c = if ch == 0 { ink.hue } else { right };
                    b.segment(
                        pos2(x, plot.bottom()),
                        pos2(x, y_of(amp)),
                        2.0 * k,
                        c,
                        false,
                    );
                    b.dot(pos2(x, y_of(amp)), 2.5 * k, c);
                }
                // The tone's fundamental named under its line, on the axis beside 100 and
                // 1k, where no partial's peak can be hidden; in its own case (a title in
                // capitals would print "HZ").
                for (word, at) in [("100", 100.0f32), ("220 Hz", 220.0), ("1k", 1_000.0)] {
                    let t = Text::new(word, Role::Micro, ink.dim).caps(false);
                    canvas::put(
                        b,
                        pos2(x_of(at), r.bottom() - 2.0 * k),
                        Align2::CENTER_BOTTOM,
                        &t,
                        k,
                        None,
                    );
                }
                if tel[T_SECTIONS] > 0.0 {
                    canvas::tag(
                        b,
                        pos2(r.right() - 6.0 * k, r.top() + 3.0 * k),
                        Align2::RIGHT_TOP,
                        frame::tr("translatio.rejection"),
                        ink.text,
                        k,
                        Some(ink.plate),
                        format_args!("{:.0} dB", tel[T_REJECTION]),
                    );
                }
                if both {
                    legend(b, r, &ink, right, k);
                }
                canvas::edge_b(b, r, &ink);
            });
        },
    );
}

/// The right channel's ink in "both": the face's second voice (round 32), or the Dynamics
/// hue (amber), far from the card's teal, in the plain look.
pub fn right_ink(s: &Style) -> Color32 {
    modfx::face::second_voice(s, &Ink::of(s)).unwrap_or_else(|| s.t.hue(Function::Dynamics))
}

/// "Left up · right down", each word after a swatch of its channel's colour, on one plate
/// at the display's top left.
fn legend(b: &mut Brush, r: Rect, ink: &Ink, right: Color32, k: f32) {
    let words = [
        (
            Text::key("translatio.legend.left", Role::Micro, ink.dim).caps(true),
            ink.hue,
        ),
        (
            Text::key("translatio.legend.right", Role::Micro, ink.dim).caps(true),
            right,
        ),
    ];
    let sizes = words.map(|(t, _)| ktext::measure(b.ctx(), &t, k));
    let (swatch, gap) = (9.0 * k, 10.0 * k);
    let width: f32 = sizes.iter().map(|s| swatch + s.x).sum::<f32>() + gap;
    let height = sizes.iter().map(|s| s.y).fold(0.0, f32::max);
    let top = r.top() + 3.0 * k;
    let plate = Rect::from_min_size(pos2(r.left() + 6.0 * k, top), vec2(width, height));
    b.rrect(
        b.snap_rect(plate.expand2(vec2(3.0 * k, 1.0 * k))),
        2.0 * k,
        Fill::Solid(ink.plate),
    );
    let mut x = plate.left();
    for ((t, c), size) in words.iter().zip(sizes) {
        b.dot(pos2(x + 3.0 * k, top + height * 0.5), 3.0 * k, *c);
        x += swatch;
        canvas::put(b, pos2(x, top), Align2::LEFT_TOP, t, k, None);
        x += size.x + gap;
    }
}

/// The rate the inspector's line names: the LFO's, only while it swings the shift.
pub fn preview_rate(spec: &EffectSpec) -> modfx::PreviewRate<'_> {
    if cantus_engine::fx::translatio::settings(spec).lfo_hz > 0.0 {
        modfx::PreviewRate::Spec(spec)
    } else {
        modfx::PreviewRate::Off
    }
}

pub fn preview(ui: &mut egui::Ui, spec: &EffectSpec) -> egui::Response {
    let ts = cantus_engine::fx::translatio::settings(spec);
    let shift = modfx::Unit(ts.shift_hz, "Hz");
    let words = modfx::PreviewWords {
        mode: frame::tr("translatio.preview"),
        rate: preview_rate(spec),
        amount: &shift,
    };
    modfx::preview_strip(ui, spec, &words, &|c| {
        modfx::lfo_at(&ts.lfo, 0.0, c).0 * if ts.lfo_hz > 0.0 { 0.8 } else { 0.0 }
    })
}

/// The settings `--editor translatio` and the screenshot tool open it with: a bell-like
/// shift with a little feedback, the two sidebands apart.
pub fn demo_setup(app: &mut CantusApp, strip: StripId, effect: EffectId) {
    DawHost::new(app, strip, effect, "translatio").set_many(
        &[
            ("shift", 173.0),
            ("side", 2.0),
            ("fb", 0.4),
            ("lfo", 40.0),
            ("rate", 0.3),
            ("mix", 0.8),
        ],
        "cmd.fx_preset",
    );
}

/// What a playing engine would feed the editor, for screenshots with no engine: a held A3
/// with its first seven harmonics (the board's tone) through the real DSP, its input and
/// output as the analyser's pairs and its telemetry. It runs one whole cycle of the demo's
/// LFO (0.3 Hz), so the picture is taken where the swing passes the set shift, as the board
/// draws it.
pub fn demo_feed(app: &mut CantusApp) {
    let Some(spec) = modfx::open_spec(app) else {
        return;
    };
    let ts = cantus_engine::fx::translatio::settings(&spec);
    let mut d = cantus_dsp::translatio::Translatio::new(48_000.0);
    d.set(&ts);
    d.reset();
    const AMPS: [f32; 7] = [1.0, 0.7, 0.52, 0.4, 0.3, 0.24, 0.19];
    let seconds = match ts.lfo.rate {
        cantus_dsp::modfx_lfo::Rate::Hz(hz) if hz > 0.1 && ts.lfo_hz > 0.0 => (1.0 / hz) as f32,
        _ => 0.6,
    };
    let keep = 2 * 24_000;
    let mut at = 0usize;
    let mut pairs = Vec::with_capacity(2 * 480);
    let mut feed: Vec<f32> = Vec::with_capacity(keep);
    modfx::demo_run(
        &mut |l, r, pos| {
            for (i, (x, y)) in l.iter_mut().zip(r.iter_mut()).enumerate() {
                let t = (at + i) as f64 / 48_000.0;
                let mut v = 0.0f32;
                for (h, amp) in AMPS.iter().enumerate() {
                    let ph = std::f64::consts::TAU * 220.0 * (h + 1) as f64 * t;
                    v += 0.1 * amp * cantus_dsp::math::sin(ph % std::f64::consts::TAU) as f32;
                }
                *x = v;
                *y = v;
            }
            pairs.clear();
            for i in 0..l.len() {
                pairs.push(0.5 * (l[i] + r[i]));
                pairs.push(0.0);
            }
            d.set_transport(&pos);
            d.process(l, r);
            for i in 0..l.len() {
                pairs[2 * i + 1] = 0.5 * (l[i] + r[i]);
            }
            at += l.len();
            feed.extend_from_slice(&pairs);
            if feed.len() > 2 * keep {
                feed.drain(..feed.len() - keep);
            }
        },
        seconds,
    );
    let from = feed.len().saturating_sub(keep);
    app.fx.feed(&feed[from..]);
    let mut t = [0.0f32; 64];
    d.telemetry(&mut t);
    app.fx.injected = Some(t);
}
