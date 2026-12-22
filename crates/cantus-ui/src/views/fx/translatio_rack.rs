//! Translatio as **a receiver** (round 51, second batch; ADR 0190's way; the approved board
//! `docs/round51/faces2/translatio-A.png`, «Receiver»): a 19" rack front with its ears and
//! vents. On top the phosphor screen (`translatio_screen.rs`): the partials of what the unit
//! hears, each moved by the same number of hertz. Under it the shift is tuned as an old
//! receiver is — a slide-rule dial from −2 k to +2 k Hz with a red needle (the LFO's swing a
//! band round it), its readout and a big chicken-head knob, the hero. A rack row holds the
//! rest: the sideband's three lamp keys, Feedback, the LFO (Swing, Rate, its clock and six
//! shapes), Mix and Output.
//!
//! The plate, the ears and the knobs are the unit's in every theme (`skin::boards`'s three
//! rooms); the screen and the dial stay dark. Night's phosphor bloom is the light recipe's
//! glow rings. The screen reads the analyser and the telemetry, so it stops with the sound
//! (ADR 0192).

use super::super::board::{self as bd, Map, Readout, Words};
use super::super::host::FxHost;
use super::super::{controls, frame, modfx};
use super::screen::{self, View};
use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{TranslatioInk, TranslatioPal, TRANSLATIO_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_dsp::modfx_clock::tel;
use cantus_dsp::modfx_lfo::Shape;
use cantus_dsp::translatio::{TranslatioSettings, T_REJECTION, T_SECTIONS};
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense};

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    /// The Shift knob's cell (its readout and the knob).
    pub shift: Rect,
    /// The tuning dial: click or drag along it to tune.
    pub dial: Rect,
    /// The sideband's keys: Up, Down, Both.
    pub sides: [Rect; 3],
    pub fb: Rect,
    pub swing: Rect,
    /// The LFO's rate (or its note value when synced).
    pub rate: Rect,
    /// The clock's keys: Free, Sync.
    pub clock: [Rect; 2],
    pub shapes: [Rect; 6],
    pub mix: Rect,
    pub out: Rect,
    /// The screen's glass.
    pub screen: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            shift: n,
            dial: n,
            sides: [n; 3],
            fb: n,
            swing: n,
            rate: n,
            clock: [n; 2],
            shapes: [n; 6],
            mix: n,
            out: n,
            screen: n,
        }
    }
}

/// What the receiver remembers between frames.
#[derive(Debug, Default)]
pub struct Rack {
    pub hits: Hits,
    /// What the screen measured of the input (Anulus's scope).
    pub scope: super::super::anulus::scope::Scope,
    /// The shift the screen drew its partials at, Hz (the telemetry's while the unit runs).
    pub shift_now: f32,
    /// The rejection the screen printed, dB.
    pub rejection: f32,
    /// The Hilbert design's rejection for a sample rate, worked out once.
    design: (f32, f32),
    /// Words with numbers are written here (no allocation once grown).
    buf: String,
}

/// A knob's cell on the board: its rect, its knob's centre and radius, its name's baseline
/// (none: the section's stripe names it), its well, its readout's sizes and its ticks.
#[derive(Copy, Clone, Debug)]
struct Geo {
    rect: (f32, f32, f32, f32),
    c: (f32, f32),
    r: f32,
    label: Option<(f32, f32)>,
    well: (f32, f32, f32, f32),
    num: f32,
    unit: f32,
    ticks: usize,
}

const SHIFT: usize = 0;
const FB: usize = 1;
const SWING: usize = 2;
const RATE: usize = 3;
const MIX: usize = 4;
const OUT: usize = 5;

/// The six knobs where the board draws them (`option_a` in
/// `tools/design/r51faces2/translatio.py`).
const GEO: [Geo; 6] = [
    Geo {
        rect: (802.0, 312.0, 248.0, 94.0),
        c: (988.0, 358.0),
        r: 38.0,
        label: Some((866.0, 331.0)),
        well: (806.0, 340.0, 120.0, 30.0),
        num: 17.0,
        unit: 13.6,
        ticks: 21,
    },
    Geo {
        rect: (214.0, 452.0, 120.0, 130.0),
        c: (274.0, 507.0),
        r: 32.0,
        label: None,
        well: (238.0, 556.0, 72.0, 22.0),
        num: 12.5,
        unit: 11.0,
        ticks: 11,
    },
    Geo {
        rect: (370.0, 451.0, 88.0, 128.0),
        c: (414.0, 513.0),
        r: 26.0,
        label: Some((414.0, 462.0)),
        well: (376.0, 554.0, 76.0, 22.0),
        num: 12.5,
        unit: 11.0,
        ticks: 11,
    },
    Geo {
        rect: (462.0, 451.0, 88.0, 128.0),
        c: (506.0, 513.0),
        r: 26.0,
        label: Some((506.0, 462.0)),
        well: (468.0, 554.0, 76.0, 22.0),
        num: 12.5,
        unit: 11.0,
        ticks: 11,
    },
    Geo {
        rect: (743.0, 452.0, 120.0, 130.0),
        c: (803.0, 507.0),
        r: 32.0,
        label: None,
        well: (767.0, 556.0, 72.0, 22.0),
        num: 12.5,
        unit: 11.0,
        ticks: 11,
    },
    Geo {
        rect: (910.0, 452.0, 120.0, 130.0),
        c: (970.0, 507.0),
        r: 32.0,
        label: None,
        well: (930.0, 556.0, 80.0, 22.0),
        num: 12.5,
        unit: 11.0,
        ticks: 11,
    },
];

/// The tuning dial's glass on the board, and its scale's margin.
const DIAL: (f32, f32, f32, f32) = (52.0, 318.0, 736.0, 74.0);
const DIAL_M: f32 = 22.0;
/// The dial's span either way, Hz (the parameter's range).
const SPAN: f32 = 2_000.0;

/// Where the dial puts `hz` (board x).
fn dial_x(hz: f32) -> f32 {
    let (x, _, w, _) = DIAL;
    x + DIAL_M + (w - 2.0 * DIAL_M) * (hz.clamp(-SPAN, SPAN) + SPAN) / (2.0 * SPAN)
}

/// The hertz under board x on the dial.
fn dial_hz(bx: f32) -> f32 {
    let (x, _, w, _) = DIAL;
    ((bx - x - DIAL_M) / (w - 2.0 * DIAL_M) * 2.0 * SPAN - SPAN).clamp(-SPAN, SPAN)
}

/// A point of cell `g` in its rect on screen (the cell is the board's rect, scaled).
fn rel(g: &Geo, rect: Rect, x: f32, y: f32) -> Pos2 {
    let kk = rect.width() / g.rect.2;
    rect.min + vec2(x - g.rect.0, y - g.rect.1) * kk
}

/// Cell `i`'s well on screen.
fn well_at_dyn(i: usize, rect: Rect) -> Rect {
    let g = &GEO[i];
    let kk = rect.width() / g.rect.2;
    Rect::from_min_size(
        rel(g, rect, g.well.0, g.well.1),
        vec2(g.well.2, g.well.3) * kk,
    )
}

/// Cell `I`'s well on screen: where its value is typed.
fn well_at<const I: usize>(rect: Rect, _s: &Style) -> Rect {
    well_at_dyn(I, rect)
}

/// Everything the receiver draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    ts: &TranslatioSettings,
) {
    let m = Map::window_of(body, 1100.0, 640.0);
    // The unit's accent, never the theme's modulation hue (round 32), at the board's scale.
    let s = modfx::body(s).scaled(m.k);
    let p = TranslatioPal::pick(&TRANSLATIO_ROOMS, &crate::kit::tokens::current());
    let sr = host.sample_rate();
    let rk = &mut st.rack;
    rk.scope.measure(host.pairs(), sr);
    rk.hits.screen = screen::glass(&m);
    st.display = Some(rk.hits.screen);
    // The shift now: the set one, swung by the LFO where the telemetry has it (it holds
    // when the sound stops, ADR 0192), so a turn of the knob at rest moves the picture.
    let live = tel[tel::BLOCKS] > 0.0;
    let swung = if live && ts.lfo_hz > 0.0 {
        ts.lfo_hz * tel[tel::MOD_L].clamp(-1.0, 1.0)
    } else {
        0.0
    };
    let top = 0.45 * sr.max(1.0);
    rk.shift_now = (ts.shift_hz + swung).clamp(-top, top);
    rk.rejection = if tel[T_SECTIONS] > 0.0 {
        tel[T_REJECTION]
    } else {
        if rk.design.0 != sr {
            rk.design = (
                sr,
                cantus_dsp::modfx_hilbert::design(sr).rejection_db as f32,
            );
        }
        rk.design.1
    };
    let now = (live && ts.lfo_hz > 0.0).then_some(rk.shift_now);
    with_brush(&ui.painter_at(body), |b| {
        plate(b, &m, &p, body);
        dial_face(b, &s, &m, &p, ts, now);
        printed(b, &s, &m, &p, ts, &mut rk.buf);
        let view = View {
            shift: rk.shift_now,
            swing: ts.lfo_hz,
            side: ts.side,
            feedback: ts.feedback,
            mix: ts.mix,
            rejection: rk.rejection,
            sr,
            buf: &mut rk.buf,
        };
        screen::paint(b, &s, &m, &p, &rk.scope, view);
    });
    if ui.rect_contains_pointer(rk.hits.screen) {
        hint::set_text(
            ui.ctx(),
            frame::tr("face.translatio.screen"),
            frame::tr("face.translatio.screen_tip"),
            Caps::NONE,
        );
    }
    let hits = &mut rk.hits;
    dial(host, ui, &m, hits);
    knobs(host, ui, &s, &m, &p, hits);
    sides(host, ui, &s, &m, &p, ts, hits);
    let lfo_on = ts.lfo_hz > 0.0;
    modfx::region_why(
        ui,
        m.r(458.0, 444.0, 254.0, 156.0),
        lfo_on,
        "face.translatio.lfo",
        "face.translatio.greyed_lfo",
        |ui| {
            rate(host, ui, &s, &m, &p, hits);
            clock(host, ui, &s, &m, &p, hits);
            shapes(host, ui, &s, &m, &p, hits);
        },
    );
}

/// The anodised front, brushed fine across, and the rack's two ears with their slots and
/// vents.
fn plate(b: &mut Brush, m: &Map, p: &TranslatioInk, body: Rect) {
    let k = m.k;
    b.rect(b.snap_rect(body), Fill::Solid(p.panel1));
    let front = m.r(30.0, 38.0, 1040.0, 578.0);
    sheen(b, front, p);
    // The brushing: a light hair and a dark one in every six points.
    let (x0, x1) = (front.left(), front.right());
    let mut y = 38.0;
    while y < 616.0 {
        b.hline(
            x0,
            x1,
            m.p(0.0, y + 1.3).y,
            0.6 * k,
            with_alpha(p.white, 0.025),
        );
        b.hline(
            x0,
            x1,
            m.p(0.0, y + 4.25).y,
            0.5 * k,
            with_alpha(p.black, 0.06),
        );
        y += 6.0;
    }
    for x in [0.0f32, 1070.0] {
        ear(b, m, p, x);
    }
}

/// The anodised front's light: white at 3 % at the top to the plate's foot at 50 % at the
/// bottom, the two colours mixed before their opacity (the board's gradient is not
/// premultiplied), so the middle of the plate catches a faint sheen and the foot darkens.
/// Laid as one unfeathered mesh of bands, opaque over the plate's ground.
fn sheen(b: &mut Brush, front: Rect, p: &TranslatioInk) {
    const BANDS: usize = 24;
    let at = |t: f32| mix(p.panel0, mix(p.white, p.panel1, t), 0.03 + 0.47 * t);
    let y = |t: f32| front.top() + front.height() * t;
    for i in 0..BANDS {
        let (t0, t1) = (i as f32 / BANDS as f32, (i + 1) as f32 / BANDS as f32);
        let (c0, c1) = (at(t0), at(t1));
        let (a, bb) = (pos2(front.left(), y(t0)), pos2(front.right(), y(t0)));
        let (c, d) = (pos2(front.right(), y(t1)), pos2(front.left(), y(t1)));
        b.shaded_tri([a, bb, c], [c0, c0, c1]);
        b.shaded_tri([a, c, d], [c0, c1, c1]);
    }
}

/// A rack ear at board `x`: its metal, the edge toward the front, two slotted holes and a
/// column of vents between them.
fn ear(b: &mut Brush, m: &Map, p: &TranslatioInk, x: f32) {
    let k = m.k;
    let (y, w, h) = (38.0, 30.0, 578.0);
    b.hrect(m.r(x, y, w, h), &[(0.0, p.ear0), (1.0, p.ear1)]);
    let ex = if x < 500.0 { x + w } else { x };
    b.vline(
        m.p(ex, 0.0).x,
        m.p(0.0, y).y,
        m.p(0.0, y + h).y,
        1.2 * k,
        p.edge,
    );
    let cx = x + w * 0.5;
    for cy in [y + 26.0, y + h - 26.0] {
        b.rrect(
            m.r(cx - 6.0, cy - 4.5, 12.0, 9.0),
            4.5 * k,
            Fill::Solid(with_alpha(p.black, 0.85)),
        );
        b.rrect(
            m.r(cx - 6.0, cy + 3.6, 12.0, 1.0),
            0.5 * k,
            Fill::Solid(with_alpha(p.white, 0.12)),
        );
    }
    for i in 0..16 {
        let vy = y + 64.0 + i as f32 * ((h - 128.0) / 16.0);
        b.rrect(
            m.r(cx - 7.0, vy, 14.0, 3.4),
            1.7 * k,
            Fill::Solid(with_alpha(p.vent, 0.9)),
        );
    }
}

/// The section's name on a stripe (`Plate::Stripe`): a short accent bar, wide light
/// capitals.
fn stripe(b: &mut Brush, s: &Style, m: &Map, p: &TranslatioInk, x: f32, w: f32, key: &'static str) {
    let y = 440.0;
    b.rrect(m.r(x, y - 10.0, 3.0, 12.0), m.k, Fill::Solid(p.stripe));
    Words::new(11.5, p.label).caps(11.5 * 0.2).put(
        b,
        s,
        m,
        (x + 9.0, y),
        w,
        Align2::LEFT_CENTER,
        Src::Key(key),
    );
}

/// A printed rule.
fn rule(b: &mut Brush, m: &Map, p: &TranslatioInk, (x0, y0): (f32, f32), (x1, y1): (f32, f32)) {
    let (a, z) = (m.p(x0, y0), m.p(x1, y1));
    if y0 == y1 {
        b.hline(a.x, z.x, a.y, m.k, p.print);
    } else {
        b.vline(a.x, a.y, z.y, m.k, p.print);
    }
}

/// An engraved label: light capitals, letters apart.
fn label(words_ink: egui::Color32) -> Words {
    Words::new(11.0, words_ink).caps(11.0 * 0.16)
}

/// What is printed on the front and does not move: the rack row's rule and stripes, the
/// rules between its sections, the LFO's group names and the swing's note by the readout.
fn printed(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TranslatioInk,
    ts: &TranslatioSettings,
    buf: &mut String,
) {
    rule(b, m, p, (46.0, 414.0), (1054.0, 414.0));
    for x in [194.0, 352.0, 720.0, 886.0] {
        rule(b, m, p, (x, 426.0), (x, 600.0));
    }
    stripe(b, s, m, p, 54.0, 132.0, "translatio.side_caption");
    stripe(b, s, m, p, 202.0, 146.0, "fx.translatio.fb");
    stripe(b, s, m, p, 363.0, 300.0, "face.translatio.lfo");
    stripe(b, s, m, p, 731.0, 150.0, "fx.translatio.mix");
    stripe(b, s, m, p, 897.0, 150.0, "fx.translatio.out");
    for (y, key) in [(462.0, "face.translatio.clock"), (524.0, "modfx.p.shape")] {
        label(p.label).put(
            b,
            s,
            m,
            (633.0, y),
            136.0,
            Align2::CENTER_CENTER,
            Src::Key(key),
        );
    }
    // The LFO's swing beside the shift's readout: a swatch of the dial's band, its words.
    let k = m.k;
    let sw = m.r(808.0, 380.0, 14.0, 10.0);
    let on = ts.lfo_hz > 0.0;
    b.rrect(
        sw,
        k,
        Fill::Solid(with_alpha(p.green, if on { 0.35 } else { 0.0 })),
    );
    b.rrect_stroke(sw, k, 0.8 * k, p.green);
    buf.clear();
    if on {
        let t = frame::tr("face.translatio.swing_note");
        let (a, c) = t.split_once("{}").unwrap_or((t, ""));
        buf.push_str(a);
        buf.push('\u{b1}');
        let v = ts.lfo_hz;
        let _ = if v < 10.0 && (v - v.round()).abs() >= 0.05 {
            std::fmt::Write::write_fmt(buf, format_args!("{v:.1}"))
        } else {
            std::fmt::Write::write_fmt(buf, format_args!("{v:.0}"))
        };
        buf.push_str(c);
    } else {
        buf.push_str(frame::tr("face.translatio.swing_off"));
    }
    Words::new(11.0, p.dim).put(
        b,
        s,
        m,
        (828.0, 389.5),
        122.0,
        Align2::LEFT_CENTER,
        Src::Str(buf),
    );
}

/// The dial's printed numbers: −2 k … +2 kHz every 500 Hz (a no-break space before the
/// unit: the board prints the scale in one size, not a readout's smaller unit).
const DIAL_WORDS: [(f32, &str); 9] = [
    (-2_000.0, "\u{2212}2\u{a0}k"),
    (-1_500.0, "\u{2212}1.5\u{a0}k"),
    (-1_000.0, "\u{2212}1\u{a0}k"),
    (-500.0, "\u{2212}500"),
    (0.0, "0"),
    (500.0, "+500"),
    (1_000.0, "+1\u{a0}k"),
    (1_500.0, "+1.5\u{a0}k"),
    (2_000.0, "+2\u{a0}kHz"),
];

/// The tuning dial: dark glass in its bezel, a slide-rule scale from −2 k to +2 k Hz, the
/// LFO's swing as a band round the red needle (the set shift), and — while the LFO swings
/// it and the unit runs — where the shift is now (`now`, from the telemetry).
fn dial_face(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TranslatioInk,
    ts: &TranslatioSettings,
    now: Option<f32>,
) {
    let k = m.k;
    let (x, y, w, h) = DIAL;
    b.rrect(
        m.r(x - 4.0, y - 4.0, w + 8.0, h + 8.0),
        5.0 * k,
        Fill::Solid(p.bezel),
    );
    b.rrect(m.r(x, y, w, h), 3.0 * k, Fill::V(p.dial_top, p.dial_bg));
    let base = y + h * 0.56;
    let sy = |yy: f32| m.p(0.0, yy).y;
    let sx = |hz: f32| m.p(dial_x(hz), 0.0).x;
    b.hline(
        sx(-SPAN),
        sx(SPAN),
        sy(base),
        k,
        with_alpha(p.dial_ink, 0.6),
    );
    let mut f = -SPAN;
    while f <= SPAN + 1.0 {
        let big = (f / 500.0).round() * 500.0 == f.round();
        let (len, wd, al) = if big {
            (11.0, 1.2, 1.0)
        } else {
            (6.0, 0.8, 0.6)
        };
        b.vline(
            sx(f),
            sy(base - len),
            sy(base),
            wd * k,
            with_alpha(p.dial_ink, al),
        );
        f += 100.0;
    }
    let num = Words::new(11.0, p.dial_ink).mono();
    for (hz, t) in DIAL_WORDS {
        let align = if hz <= -SPAN {
            Align2::LEFT_CENTER
        } else if hz >= SPAN {
            Align2::RIGHT_CENTER
        } else {
            Align2::CENTER_CENTER
        };
        num.put(b, s, m, (dial_x(hz), base + 20.0), 80.0, align, Src::Str(t));
    }
    let ends = |c| Words::new(11.0, c).strong().caps(11.0 * 0.12);
    ends(p.coral).put(
        b,
        s,
        m,
        (dial_x(-SPAN), y + 16.0),
        200.0,
        Align2::LEFT_CENTER,
        Src::Key("face.translatio.dial_down"),
    );
    ends(p.green).put(
        b,
        s,
        m,
        (dial_x(SPAN), y + 16.0),
        200.0,
        Align2::RIGHT_CENTER,
        Src::Key("face.translatio.dial_up"),
    );
    // The swing: a band either side of the needle.
    let v = ts.shift_hz.clamp(-SPAN, SPAN);
    if ts.lfo_hz > 0.0 {
        let (a, z) = (dial_x(v - ts.lfo_hz), dial_x(v + ts.lfo_hz));
        b.rrect(
            m.r(a, y + 4.0, (z - a).max(1.0), h - 8.0),
            2.0 * k,
            Fill::Solid(with_alpha(p.green, 0.16)),
        );
    }
    let nx = dial_x(v);
    b.rect(
        m.r(nx - 6.0, y, 12.0, h),
        Fill::Solid(with_alpha(p.needle, 0.10)),
    );
    let glow = screen::bloom(p);
    let (a, z) = (m.p(nx, y + 2.0), m.p(nx, y + h - 2.0));
    if glow > 0.0 {
        b.glow_polyline(
            &[a, z],
            2.2 * k,
            p.needle,
            with_alpha(p.needle, 0.4 * glow),
            5.0 * k,
        );
    } else {
        b.segment(a, z, 2.2 * k, p.needle, false);
    }
    // Where the LFO has the shift now: a pointer above and below the band.
    if let Some(now) = now.filter(|&f| (dial_x(f) - nx).abs() > 2.0) {
        let xn = m.p(dial_x(now), 0.0).x;
        for (yy, dir) in [(y + 4.0, 1.0f32), (y + h - 4.0, -1.0)] {
            let tip = pos2(xn, sy(yy) + 5.0 * k * dir);
            b.polygon(
                &[tip, pos2(xn - 4.0 * k, sy(yy)), pos2(xn + 4.0 * k, sy(yy))],
                p.green,
            );
        }
    }
}

/// The dial as a control: a click puts the needle where it lands, a drag tunes along it
/// (Shift held: finely), each one undo step; the hint says so.
fn dial(host: &mut dyn FxHost, ui: &mut egui::Ui, m: &Map, hits: &mut Hits) {
    let (x, y, w, h) = DIAL;
    let r = m.r(x, y, w, h);
    hits.dial = r;
    let resp = ui.interact(r, ui.id().with("translatio-dial"), Sense::click_and_drag());
    let name = frame::tr("fx.translatio.shift");
    let v = host.spec().get("shift");
    resp.widget_info(|| egui::WidgetInfo::slider(true, f64::from(v), name));
    let fine = ui.input(|i| i.modifiers.shift);
    let at = |pos: Pos2| dial_hz((pos.x - m.p(0.0, 0.0).x) / m.k).round();
    if resp.dragged() {
        let to = if fine {
            let dx = resp.drag_delta().x / m.k;
            (v + dx * 0.1 * (2.0 * SPAN) / (w - 2.0 * DIAL_M)).clamp(-SPAN, SPAN)
        } else {
            resp.interact_pointer_pos().map_or(v, at)
        };
        if to != v {
            host.set("shift", to, Some("shift"));
        }
    }
    if resp.drag_stopped() {
        host.end_gesture();
    } else if resp.clicked() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let to = at(pos);
            if to != v {
                host.set("shift", to, None);
            }
        }
    }
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        hint::set_text(
            ui.ctx(),
            name,
            frame::tr("face.translatio.dial_tip"),
            Caps::NONE,
        );
    }
}

/// The board's chicken head (`KnobShape::ChickenHead` as Translatio wears it): a printed
/// tick ring (the ends and the middle long), the value's arc from `from` on its track, an
/// aluminium washer so the black knob stands off any plate, a black bakelite skirt lit from
/// the top left, and on it the head — a rounded back lobe tapering to a long pointer past
/// the skirt's edge, a white inlay to its tip. `r` in board points, `kk` the scale.
#[allow(clippy::too_many_arguments)]
fn chicken(
    b: &mut Brush,
    c: Pos2,
    r: f32,
    kk: f32,
    v: f32,
    from: f32,
    ticks: usize,
    p: &TranslatioInk,
    dim: bool,
) {
    use std::f32::consts::{FRAC_PI_2, TAU};
    let tr = (r + 7.0) * kk;
    b.arc(
        c,
        tr,
        part::ang(0.0),
        part::ang(1.0),
        2.2 * kk,
        p.track,
        true,
    );
    if (v - from).abs() > 1e-3 {
        let col = if dim { mix(p.acc, p.track, 0.6) } else { p.acc };
        let (lo, hi) = (v.min(from), v.max(from));
        b.arc(c, tr, part::ang(lo), part::ang(hi), 2.4 * kk, col, true);
    }
    let n = ticks.max(2);
    for i in 0..n {
        let a = part::ang(i as f32 / (n - 1) as f32);
        let major = i == 0 || i == n - 1 || i == n / 2;
        let (len, wd) = if major { (9.0, 1.2) } else { (6.5, 1.0) };
        b.segment(
            part::at(c, tr + 3.5 * kk, a),
            part::at(c, tr + len * kk, a),
            wd * kk,
            p.scale,
            false,
        );
    }
    let rr = r * kk;
    b.circle(c, rr + 2.6 * kk, Fill::V(p.skirt0, p.skirt2));
    // The skirt's shadow on the washer: a disc a little lower, its edge soft, so the
    // washer's top stays bright and its foot is shaded.
    let o = c + vec2(0.0, 2.5 * kk);
    let reach = rr + 2.5 * kk;
    b.radial(
        Rect::from_center_size(o, egui::Vec2::splat(2.0 * reach + 2.0)),
        o,
        egui::Vec2::splat(reach),
        &[
            (0.0, with_alpha(p.black, 0.6)),
            ((rr - 1.5 * kk) / reach, with_alpha(p.black, 0.6)),
            (1.0, with_alpha(p.black, 0.0)),
        ],
        12,
    );
    skirt(b, c, rr, p);
    b.circle_stroke(c, rr - 0.7 * kk, 0.7 * kk, with_alpha(p.white, 0.16));
    // The head: a back lobe behind the centre joined by tangents to the tip.
    let a = part::ang(v);
    let cb = part::at(c, -0.10 * rr, a);
    let rb = 0.50 * rr;
    let tip = part::at(c, 1.04 * rr, a);
    let d = cb.distance(tip).max(1e-3);
    let th = (rb / d).clamp(-1.0, 1.0).acos();
    const N: usize = 28;
    let mut pts = [Pos2::ZERO; N + 1];
    pts[0] = tip;
    for (j, q) in pts[1..].iter_mut().enumerate() {
        let t = a + th + (TAU - 2.0 * th) * j as f32 / (N - 1) as f32;
        *q = cb + egui::Vec2::angled(t) * rb;
    }
    let mut shadow = pts;
    for q in shadow.iter_mut() {
        *q += vec2(1.2, 2.2) * kk;
    }
    b.polygon(&shadow, with_alpha(p.black, 0.55));
    b.polygon(&pts, p.head);
    // Its light, top to bottom, as a fan from the lobe's centre (the outline feathers it).
    let (ytop, ybot) = pts.iter().fold((f32::MAX, f32::MIN), |(lo, hi), q| {
        (lo.min(q.y), hi.max(q.y))
    });
    let shade = |q: Pos2| {
        let t = ((q.y - ytop) / (ybot - ytop).max(1e-3)).clamp(0.0, 1.0);
        if t < 0.5 {
            mix(p.head_hi, p.head, t * 2.0)
        } else {
            mix(p.head, p.head_lo, (t - 0.5) * 2.0)
        }
    };
    let mid = cb + (tip - cb) * 0.3;
    for i in 0..=N {
        let (u, w) = (pts[i], pts[(i + 1) % (N + 1)]);
        b.shaded_tri([mid, u, w], [shade(mid), shade(u), shade(w)]);
    }
    let mut ring = [Pos2::ZERO; N + 2];
    ring[..=N].copy_from_slice(&pts);
    ring[N + 1] = pts[0];
    b.polyline(&ring, 0.8 * kk, p.black);
    // The ridge's light, then the white inlay to the tip.
    let off = egui::Vec2::angled(a - FRAC_PI_2) * rr * 0.12;
    b.segment(
        part::at(c, 0.05 * rr, a) + off,
        part::at(c, 0.86 * rr, a) + off * 0.3,
        0.9 * kk,
        with_alpha(p.white, 0.22),
        false,
    );
    let inlay = if dim {
        mix(p.inlay, p.head, 0.45)
    } else {
        p.inlay
    };
    b.segment(
        part::at(c, 0.12 * rr, a),
        part::at(c, 0.90 * rr, a),
        (r * 0.065).max(1.6) * kk,
        inlay,
        true,
    );
}

/// The black bakelite skirt, lit from the top left: the board's radial light (its centre a
/// little up and left, its reach 1.7 radii) as a shaded mesh over a plain disc that keeps
/// the edge smooth.
fn skirt(b: &mut Brush, c: Pos2, rr: f32, p: &TranslatioInk) {
    b.circle(c, rr, Fill::Solid(p.bake1));
    let light = c + vec2(-0.24 * rr, -0.4 * rr);
    let reach = 1.7 * rr;
    let shade = |q: Pos2| {
        let t = (q.distance(light) / reach).clamp(0.0, 1.0);
        if t < 0.55 {
            mix(p.bake0, p.bake1, t / 0.55)
        } else {
            mix(p.bake1, p.bake2, (t - 0.55) / 0.45)
        }
    };
    const N: usize = 48;
    let inner = rr - 0.6;
    let ring = |i: usize, f: f32| {
        c + egui::Vec2::angled(std::f32::consts::TAU * i as f32 / N as f32) * (inner * f)
    };
    for i in 0..N {
        for (f0, f1) in [(0.0f32, 0.5f32), (0.5, 1.0)] {
            let (a0, a1) = (ring(i, f0), ring(i + 1, f0));
            let (z0, z1) = (ring(i, f1), ring(i + 1, f1));
            if f0 == 0.0 {
                b.shaded_tri([c, z0, z1], [shade(c), shade(z0), shade(z1)]);
            } else {
                b.shaded_tri([a0, z0, z1], [shade(a0), shade(z0), shade(z1)]);
                b.shaded_tri([a0, z1, a1], [shade(a0), shade(z1), shade(a1)]);
            }
        }
    }
}

/// A knob's cell as the board draws it: its engraved name (the Shift, Swing and Rate; the
/// others are named by their section's stripe), the chicken head, the readout in its well.
#[allow(clippy::too_many_arguments)]
fn knob_face(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    p: &TranslatioInk,
    m: &Map,
    i: usize,
    name: &'static str,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let g = &GEO[i];
    let kk = rect.width() / g.rect.2;
    let dim = st.disabled;
    let c = rel(g, rect, g.c.0, g.c.1);
    if let Some((lx, ly)) = g.label {
        let w = if i == SHIFT { g.well.2 + 8.0 } else { g.rect.2 };
        let mid = rel(g, rect, lx, ly - 11.0 * 0.36);
        let h = 11.0 * 1.7 * kk * s.t.text_scale;
        let r = Rect::from_center_size(mid, vec2(w * kk, h));
        label(if dim { p.dim } else { p.label }).put_in(
            b,
            s,
            m.tk,
            r,
            egui::Align::Center,
            Src::Key(name),
        );
    }
    chicken(b, c, g.r, kk, kl.value, kl.default, g.ticks, p, dim);
    if (st.hovered || st.active) && !dim {
        b.circle_stroke(c, (g.r + 2.6) * kk, 1.2 * kk, with_alpha(p.acc, 0.7));
    }
    let well = well_at_dyn(i, rect);
    part::well(
        b,
        well,
        3.0 * kk,
        p.well,
        with_alpha(p.well_edge, 0.7),
        p.white,
        kk,
    );
    let ink = Readout {
        value: if dim { p.dim } else { p.ink },
        unit: p.dim,
        size: g.num,
        unit_size: g.unit,
    };
    let split = rel(g, rect, g.well.0 + g.well.2 * 0.5 + 3.0, 0.0).x;
    bd::readout(b, s, m, well, split, l.value, &ink);
    bd::marks(b, c, (g.r + 17.0) * kk, s, st, l);
}

/// One knob: its cell over the board's rect, painted by [`knob_face`].
#[allow(clippy::too_many_arguments)]
fn one_knob(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TranslatioInk,
    i: usize,
    key: &'static str,
    name: &'static str,
    pill: controls::Pill<'_>,
    value: fn(Rect, &Style) -> Rect,
) -> Rect {
    let (x, y, w, h) = GEO[i].rect;
    let r = m.r(x, y, w, h);
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        knob_face(b, rect, s, st, l, p, m, i, name);
    };
    bd::knob(ui, s, host, key, pill, r, value, &paint);
    r
}

/// The shift as the readout prints it: signed with a true minus, `+173 Hz`, `−2.50 Hz`.
pub fn shift_pill(v: f32, b: &mut String) {
    let sign = if v < 0.0 { "\u{2212}" } else { "+" };
    let a = v.abs();
    let _ = if a < 10.0 {
        std::fmt::Write::write_fmt(b, format_args!("{sign}{a:.2} Hz"))
    } else {
        std::fmt::Write::write_fmt(b, format_args!("{sign}{a:.0} Hz"))
    };
}

/// The knobs outside the LFO's greyed group: Shift, Feedback, Swing, Mix, Output.
fn knobs(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TranslatioInk,
    hits: &mut Hits,
) {
    hits.shift = one_knob(
        host,
        ui,
        s,
        m,
        p,
        SHIFT,
        "shift",
        "fx.translatio.shift",
        &shift_pill,
        well_at::<SHIFT>,
    );
    hits.fb = one_knob(
        host,
        ui,
        s,
        m,
        p,
        FB,
        "fb",
        "fx.translatio.fb",
        &modfx::pct_pill,
        well_at::<FB>,
    );
    hits.swing = one_knob(
        host,
        ui,
        s,
        m,
        p,
        SWING,
        "lfo",
        "fx.translatio.lfo.short",
        &super::swing_pill,
        well_at::<SWING>,
    );
    hits.mix = one_knob(
        host,
        ui,
        s,
        m,
        p,
        MIX,
        "mix",
        "fx.translatio.mix",
        &modfx::pct_pill,
        well_at::<MIX>,
    );
    hits.out = one_knob(
        host,
        ui,
        s,
        m,
        p,
        OUT,
        "out",
        "fx.translatio.out",
        &modfx::db_pill,
        well_at::<OUT>,
    );
}

/// The LFO's rate: in Hz, or the note value while it follows the song.
fn rate(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TranslatioInk,
    hits: &mut Hits,
) {
    let (key, name, pill): (_, _, controls::Pill<'_>) = if modfx::synced(host) {
        ("div", "modfx.p.div", &modfx::div_pill)
    } else {
        ("rate", "modfx.p.rate", &modfx::hz_pill)
    };
    hits.rate = one_knob(host, ui, s, m, p, RATE, key, name, pill, well_at::<RATE>);
}

/// A lamp key (`SwitchShape::Lamp`): a key with a lamp window along its top, lit in the
/// accent when chosen; its word, and the dots of the channels it names.
#[allow(clippy::too_many_arguments)]
fn lamp_key(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TranslatioInk,
    (x, y, w, h): (f32, f32, f32, f32),
    st: State,
    dots: &[egui::Color32],
    word: Src<'_>,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    let on = st.lit;
    let lift = if st.hovered && !st.disabled {
        0.08
    } else {
        0.0
    };
    b.rrect(
        r,
        3.0 * k,
        Fill::V(mix(p.key0, p.white, lift), mix(p.key1, p.white, lift)),
    );
    b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.edge);
    b.hline(
        m.p(x + 3.0, 0.0).x,
        m.p(x + w - 3.0, 0.0).x,
        m.p(0.0, y + 1.0).y,
        0.8 * k,
        with_alpha(p.white, 0.10),
    );
    lamp(b, m, p, (x + 6.0, y + 4.0, w - 12.0, 4.0), on);
    let mut ink = if on { p.acc_t } else { p.key_ink };
    if st.disabled {
        ink = with_alpha(ink, 0.45);
    }
    let mut tx = x + w * 0.5;
    if dots.len() == 1 {
        b.dot(m.p(x + 14.0, y + h * 0.5 + 3.0), 3.4 * k, dots[0]);
        tx += 6.0;
    } else {
        for (j, c) in dots.iter().enumerate() {
            b.dot(
                m.p(x + 14.0 + 8.0 * j as f32, y + h * 0.5 + 3.0),
                3.2 * k,
                *c,
            );
        }
    }
    let words = Words::new(11.0, ink).caps(11.0 * 0.08);
    let words = if on {
        words.weight(Weight::SemiBold)
    } else {
        words
    };
    let room = if dots.is_empty() { w - 6.0 } else { w - 40.0 };
    words.put(
        b,
        s,
        m,
        (tx, y + h * 0.5 + 7.0),
        room,
        Align2::CENTER_CENTER,
        word,
    );
    if st.focused {
        crate::kit::focus_ring(b, r, 3.0 * k, s);
    }
}

/// A key's lamp window at `(x, y, w, h)` (board): lit in the accent (with its bloom in
/// Night) or dark.
fn lamp(b: &mut Brush, m: &Map, p: &TranslatioInk, (x, y, w, h): (f32, f32, f32, f32), on: bool) {
    let k = m.k;
    if on {
        b.rrect(
            m.r(x, y - 2.0, w, h + 4.0),
            3.0 * k,
            Fill::Solid(with_alpha(p.lamp_on, 0.25)),
        );
        let glow = screen::bloom(p);
        if glow > 0.0 {
            let (a, z) = (m.p(x + 2.0, y + h * 0.5), m.p(x + w - 2.0, y + h * 0.5));
            b.glow_polyline(
                &[a, z],
                h * k,
                p.lamp_on,
                with_alpha(p.lamp_on, 0.35 * glow),
                4.0 * k,
            );
        }
    }
    b.rrect(
        m.r(x, y, w, h),
        (h * 0.5) * k,
        Fill::Solid(if on { p.lamp_on } else { p.lamp_off }),
    );
}

/// The sideband: Up, Down and Both as lamp keys, each with its channels' dots.
#[allow(clippy::too_many_arguments)]
fn sides(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TranslatioInk,
    ts: &TranslatioSettings,
    hits: &mut Hits,
) {
    use cantus_dsp::translatio::Side;
    let now = match ts.side {
        Side::Up => 0,
        Side::Down => 1,
        Side::Both => 2,
    };
    let name = frame::tr("fx.translatio.side");
    let tips = [
        "face.translatio.up_tip",
        "face.translatio.down_tip",
        "face.translatio.both_tip",
    ];
    for (i, tip) in tips.into_iter().enumerate() {
        let bx = (54.0, 456.0 + i as f32 * 36.0, 132.0, 28.0);
        let r = m.r(bx.0, bx.1, bx.2, bx.3);
        hits.sides[i] = r;
        let on = i == now;
        let resp = ui.interact(r, ui.id().with(("translatio-side", i)), Sense::click());
        let key = super::SIDE_KEYS[i];
        let word = frame::tr(key);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let st = State::of(&resp, false).lit(on);
        let dots: &[egui::Color32] = match i {
            0 => &[p.green],
            1 => &[p.coral],
            _ => &[p.green, p.coral],
        };
        with_brush(ui.painter(), |b| {
            lamp_key(b, s, m, p, bx, st, dots, Src::Key(key));
        });
        let learnt = controls::stepped_offer(ui, s, host, "side", name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set("side", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), word, frame::tr(tip), Caps::NONE);
        }
    }
}

/// The LFO's clock: Free and Sync as two lamp keys.
fn clock(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TranslatioInk,
    hits: &mut Hits,
) {
    let synced = modfx::synced(host);
    let name = frame::tr("modfx.p.sync");
    let keys = [
        ("face.translatio.free", "face.translatio.free_tip"),
        ("face.translatio.sync", "face.translatio.sync_tip"),
    ];
    for (i, (key, tip)) in keys.into_iter().enumerate() {
        let bx = (564.0 + i as f32 * 70.0, 472.0, 68.0, 28.0);
        let r = m.r(bx.0, bx.1, bx.2, bx.3);
        hits.clock[i] = r;
        let on = (i == 1) == synced;
        let resp = ui.interact(r, ui.id().with(("translatio-clock", i)), Sense::click());
        let word = frame::tr(key);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let st = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            lamp_key(b, s, m, p, bx, st, &[], Src::Key(key));
        });
        let learnt = controls::stepped_offer(ui, s, host, "sync", name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set("sync", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), word, frame::tr(tip), Caps::NONE);
        }
    }
}

/// The LFO's six shapes as glyph keys, two rows of three; the chosen one's lamp lit.
fn shapes(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TranslatioInk,
    hits: &mut Hits,
) {
    let now = host.spec().get("shape").round().max(0.0) as usize;
    let name = host
        .spec()
        .kind
        .param("shape")
        .map_or("", |q| frame::tr(q.label_key));
    let k = m.k;
    for (i, shape) in Shape::ALL.into_iter().enumerate() {
        let (x, y, w, h) = (
            575.0 + (i % 3) as f32 * 42.0,
            532.0 + (i / 3) as f32 * 33.0,
            38.0,
            28.0,
        );
        let r = m.r(x, y, w, h);
        hits.shapes[i] = r;
        let on = i == now;
        let resp = ui.interact(r, ui.id().with(("translatio-shape", i)), Sense::click());
        let word = frame::tr(modfx::SHAPE_KEYS[i]);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let st = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            let lift = if st.hovered && !st.disabled {
                0.08
            } else {
                0.0
            };
            b.rrect(
                r,
                3.0 * k,
                Fill::V(mix(p.key0, p.white, lift), mix(p.key1, p.white, lift)),
            );
            b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.edge);
            lamp(b, m, p, (x + 5.0, y + 3.0, w - 10.0, 3.0), on);
            let mut ink = if on { p.acc_t } else { p.key_ink };
            if st.disabled {
                ink = with_alpha(ink, 0.45);
            }
            let g = Rect::from_center_size(
                m.p(x + w * 0.5, y + h * 0.5 + 2.5),
                vec2(w * 0.5, h * 0.36) * k,
            );
            glyph(b, g, shape, ink, 1.5 * k);
            if st.focused {
                crate::kit::focus_ring(b, r, 3.0 * k, s);
            }
        });
        let learnt = controls::stepped_offer(ui, s, host, "shape", name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set("shape", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), word, frame::tr("modfx.shape_tip"), Caps::NONE);
        }
    }
}

/// The LFO's shapes as the board prints them on its keys: a sine, a triangle, a square, a
/// saw up and one down (two teeth each), random steps.
fn glyph(b: &mut Brush, r: Rect, shape: Shape, ink: egui::Color32, w: f32) {
    let (x0, x1, cx) = (r.left(), r.right(), r.center().x);
    let (yt, yb, cy) = (r.top(), r.bottom(), r.center().y);
    let wd = r.width();
    let mut pts = [Pos2::ZERO; 41];
    let n = match shape {
        Shape::Sine => {
            for (j, q) in pts.iter_mut().enumerate() {
                let t = j as f32 / 40.0;
                let v = cantus_dsp::math::sin(std::f32::consts::TAU * t);
                *q = pos2(x0 + wd * t, cy - r.height() * 0.5 * v);
            }
            41
        }
        Shape::Triangle => {
            pts[..4].copy_from_slice(&[
                pos2(x0, cy),
                pos2(x0 + wd * 0.25, yt),
                pos2(x0 + wd * 0.75, yb),
                pos2(x1, cy),
            ]);
            4
        }
        Shape::Square => {
            pts[..4].copy_from_slice(&[pos2(x0, yt), pos2(cx, yt), pos2(cx, yb), pos2(x1, yb)]);
            4
        }
        Shape::SawUp => {
            pts[..4].copy_from_slice(&[pos2(x0, yb), pos2(cx, yt), pos2(cx, yb), pos2(x1, yt)]);
            4
        }
        Shape::SawDown => {
            pts[..4].copy_from_slice(&[pos2(x0, yt), pos2(cx, yb), pos2(cx, yt), pos2(x1, yb)]);
            4
        }
        Shape::Random => {
            const LV: [f32; 5] = [0.3, -0.6, 0.8, -0.2, 0.5];
            for (i, l) in LV.iter().enumerate() {
                let (xa, xb) = (x0 + wd * i as f32 / 5.0, x0 + wd * (i + 1) as f32 / 5.0);
                let y = cy - l * r.height() * 0.5;
                pts[2 * i] = pos2(xa, y);
                pts[2 * i + 1] = pos2(xb, y);
            }
            10
        }
    };
    b.polyline(&pts[..n], w, ink);
}
