//! Nitor as **«Sun and spectrum»** (round 51, second batch; ADR 0190's way; the approved
//! board `docs/round51/faces2/nitor-A.png`): its skin kept — a pearl lacquer with a rose
//! blush round a dark glass where the one knob sits like a sun — and the empty dark of
//! before filled with what the unit does.
//!
//! - **The glass** (`nitor_glass.rs`): the sun (the *Amount* knob, 148 points, the face's
//!   hero) in its corona of rays and bands, and under it on the same glass **What it does**,
//!   a spectrum strip of the tone, the sub and the harmonics added;
//! - **the exciter** under the strip, each knob under its own frequency (a gold notch on the
//!   plate's edge points up at it), Colour beside them with Even and Odd at its ends;
//! - **the characters** as five large facets with their one line each, a click choosing;
//! - **the output** under them: the level match with what it does now, Mix and Output;
//! - **the low end** (`nitor_lowend.rs`), a panel of its own on the right.
//!
//! The plates are the unit's in every theme (`skin::boards`' three rooms, generated from the
//! board); the glass stays dark. Every knob is the kit's cell (drag, wheel, keys, typing,
//! reset, its menu, learn, modulation) drawn as the board draws it, with a lit rim on its
//! skirt. Night's traces and the corona bloom with the light recipe's glow rings. Every
//! number is the unit's: its parameters and its telemetry, which stop with the sound
//! (ADR 0192): when nothing new comes the face rests.

use super::super::board::{self as bd, Map, Readout, Words};
use super::super::host::FxHost;
use super::super::{controls, frame};
use super::glass::{self, Picture};
use super::lowend::{self, Bass, Drawn};
use crate::kit::board as part;
use crate::kit::board::CapInk;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{NitorInk, NitorPal, NITOR_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_engine::fx::nitor as t;
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// Every knob on the face, in [`Hits::knobs`]' order.
pub const KNOBS: [&str; 11] = [
    "amount", "sub", "lift", "harm", "tight", "body", "pres", "air", "color", "mix", "out",
];

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    pub knobs: [Rect; 11],
    pub facets: [Rect; 5],
    /// Level match's Off and On; «Sub follows»' Octave down and Tonic.
    pub match_pills: [Rect; 2],
    pub sub_pills: [Rect; 2],
    pub key_field: Rect,
    /// The keyboard's keys, C … B.
    pub keys: [Rect; 12],
    /// The crossover's handle, the low band, the glass, «What it does».
    pub handle: Rect,
    pub band: Rect,
    pub glass: Rect,
    pub strip: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            knobs: [n; 11],
            facets: [n; 5],
            match_pills: [n; 2],
            sub_pills: [n; 2],
            key_field: n,
            keys: [n; 12],
            handle: n,
            band: n,
            glass: n,
            strip: n,
        }
    }
}

/// What the face remembers between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    /// What the glass drew, and the low end's readings.
    pub pic: Picture,
    pub drawn: Drawn,
    pub bass: Bass,
    /// The level match's gain the output line read, when the unit has run.
    pub match_db: Option<f32>,
    buf: String,
    /// The handle under the pointer or held, last frame.
    hot_handle: bool,
    /// The telemetry as last read (what moves with the sound), and when something last
    /// moved: the face asks for frames while the unit sounds and rests when it holds.
    last: [f32; 16],
    moved_at: Option<f64>,
}

/// How long the face may wait for the next block before it rests.
const STALE_S: f64 = 0.25;

impl Face {
    /// The picture or a reading moves: frames wanted.
    pub fn live(&self) -> bool {
        self.moved_at.is_some()
    }
}

/// The words of a face's label: `size` points in `weight`.
pub(super) fn sans(size: f32, color: egui::Color32, weight: Weight) -> Words {
    Words::new(size, color).weight(weight)
}

/// How wide `src` reads in `words`, board points.
pub(super) fn text_w(b: &Brush, s: &Style, m: &Map, words: &Words, src: Src<'_>) -> f32 {
    use crate::kit::text::{self as ktext, Elide, Face, Policy, Text};
    let grow = words.size / words.role.size();
    let k = m.tk * s.t.text_scale * grow;
    let extra = (words.spacing / words.size - words.role.tracking() / words.role.size()) * 1000.0;
    let face = Face {
        letters: words.face,
        tracking_milli: extra.round() as i16,
        mono: words.mono,
    };
    let t = Text {
        src,
        role: words.role,
        caps: words.caps,
        align: Align2::LEFT_CENTER,
        policy: Policy::Elide(Elide::End),
        color: words.color,
    };
    ktext::measure_face(b.ctx(), &t, k, face).x / m.k
}

/// A plate: its shadow, the plate lit from above, its edge and its top light.
pub(super) fn plate(b: &mut Brush, m: &Map, p: &NitorInk, x: f32, y: f32, w: f32, h: f32) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    b.rrect(
        r.translate(vec2(0.0, 2.0 * k)),
        8.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    b.rrect(
        r,
        8.0 * k,
        Fill::V(mix(p.plate, p.white, 0.05), mix(p.plate, p.black, 0.06)),
    );
    b.rrect_stroke(r, 8.0 * k, k, p.plate_edge);
    b.hline(
        m.p(x + 8.0, 0.0).x,
        m.p(x + w - 8.0, 0.0).x,
        m.p(0.0, y + 1.0).y,
        0.8 * k,
        with_alpha(p.white, 0.10),
    );
}

/// A section's name: wide-spaced light capitals between printed rules, at baseline `y + 4`.
#[allow(clippy::too_many_arguments)]
pub(super) fn heading(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &NitorInk,
    x: f32,
    y: f32,
    w: f32,
    key: &'static str,
) {
    let words = sans(12.0, p.label, Weight::Medium).caps(12.0 * 0.22);
    let cx = x + 0.5 * w;
    words.put(
        b,
        s,
        m,
        (cx, y + 4.0),
        w,
        Align2::CENTER_CENTER,
        Src::Key(key),
    );
    let tw = text_w(b, s, m, &words, Src::Key(key));
    let yy = b.snap_mid(m.p(0.0, y).y);
    b.hline(
        m.p(x, 0.0).x,
        m.p(cx - 0.5 * tw - 10.0, 0.0).x,
        yy,
        m.k,
        p.rule,
    );
    b.hline(
        m.p(cx + 0.5 * tw + 10.0, 0.0).x,
        m.p(x + w, 0.0).x,
        yy,
        m.k,
        p.rule,
    );
}

/// Two pills in one trough bound to the stepped parameter `key` (0, 1): the chosen one
/// lit in the accent; a click chooses, right-click learns.
#[allow(clippy::too_many_arguments)]
pub(super) fn pills(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &NitorInk,
    (x, y, w, h): (f32, f32, f32, f32),
    key: &'static str,
    labels: [&'static str; 2],
    tips: [&'static str; 2],
    out: &mut [Rect; 2],
) {
    let k = m.k;
    let trough = mix(p.plate, p.black, if p.light { 0.08 } else { 0.35 });
    with_brush(ui.painter(), |b| {
        let r = m.r(x, y, w, h);
        b.rrect(r, 4.0 * k, Fill::Solid(trough));
        b.rrect_stroke(r, 4.0 * k, 0.8 * k, p.plate_edge);
    });
    let spec = host.spec();
    let now = spec.get(key).round().clamp(0.0, 1.0) as usize;
    let name = spec.param(key).map_or("", |i| frame::tr(i.label_key));
    let cw = w / 2.0;
    for i in 0..2 {
        let r = m.r(x + i as f32 * cw + 2.0, y + 2.0, cw - 4.0, h - 4.0);
        out[i] = r;
        let on = i == now;
        let resp = ui.interact(r, ui.id().with(("nitor-pill", key, i)), Sense::click());
        let word = frame::tr(labels[i]);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let st = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            if on {
                b.rrect(r, 3.0 * k, Fill::V(mix(p.acc, p.white, 0.12), p.acc));
            } else if st.hovered {
                b.rrect(r, 3.0 * k, Fill::Solid(with_alpha(p.label, 0.08)));
            }
            let (ink, wt) = if on {
                (p.on_ink, Weight::SemiBold)
            } else {
                (p.label, Weight::Medium)
            };
            sans(11.5, ink, wt).put(
                b,
                s,
                m,
                (x + cw * (i as f32 + 0.5), y + h * 0.5 + 4.1),
                cw - 8.0,
                Align2::CENTER_CENTER,
                Src::Key(labels[i]),
            );
            if st.focused {
                crate::kit::focus_ring(b, r, 3.0 * k, s);
            }
        });
        let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set(key, i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), word, frame::tr(tips[i]), Caps::NONE);
        }
    }
}

/// How a knob's arc is lit: the sun gold (the rose accent on Paper), or the accent.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Arc {
    Gold,
    Acc,
}

/// A knob's cell on the board: its rect, its knob's centre and radius, its name (x and
/// baseline), its well and where the well's number ends, how its arc and value are lit.
#[derive(Copy, Clone, Debug)]
struct Geo {
    key: &'static str,
    name: &'static str,
    rect: (f32, f32, f32, f32),
    c: (f32, f32),
    r: f32,
    label: (f32, f32),
    well: (f32, f32, f32, f32),
    split: f32,
    arc: Arc,
    /// The value in gold (the low end's tonic pair).
    gold: bool,
    size: f32,
}

/// A labelled knob over its value (the board's `kcell`): the name at `top`, the knob a
/// `slot` down (the row's largest radius, so wells line up), the well under it.
#[allow(clippy::too_many_arguments)]
const fn kcell(
    key: &'static str,
    name: &'static str,
    cx: f32,
    top: f32,
    r: f32,
    slot: f32,
    ww: f32,
    w: f32,
    arc: Arc,
    gold: bool,
) -> Geo {
    Geo {
        key,
        name,
        rect: (
            cx - w * 0.5,
            top - 4.0,
            w,
            26.0 + 2.0 * slot + 13.0 + 22.0 + 8.0,
        ),
        c: (cx, top + 26.0 + slot),
        r,
        label: (cx, top + 10.0),
        well: (cx - ww * 0.5, top + 26.0 + 2.0 * slot + 13.0, ww, 22.0),
        split: cx + 6.0,
        arc,
        gold,
        size: 12.5,
    }
}

/// An exciter knob: its name at `cx` over the knob (left) and its well (right).
const fn ecell(key: &'static str, name: &'static str, cx: f32, arc: Arc) -> Geo {
    Geo {
        key,
        name,
        rect: (cx - 62.0, 564.0, 118.0, 92.0),
        c: (cx - 26.0, 616.0),
        r: 24.0,
        label: (cx, 576.0),
        well: (cx + 1.0, 605.0, 50.0, 22.0),
        split: cx + 32.0,
        arc,
        gold: false,
        size: 12.0,
    }
}

/// The exciter knobs' x: under their own frequencies on the strip (Colour beside them).
const BODY_X: f32 = 627.9;
const PRES_X: f32 = 788.2;
const AIR_X: f32 = 917.7;
const COLOUR_X: f32 = 500.0;
/// The low end's two columns.
const LOW_1: f32 = 1085.5;
const LOW_2: f32 = 1224.5;

/// The sun: the Amount knob's cell, and where its value is typed.
const SUN_RECT: (f32, f32, f32, f32) = (558.0, 126.0, 192.0, 240.0);
const SUN_VALUE: (f32, f32, f32, f32) = (604.0, 318.0, 100.0, 26.0);

const GEO: [Geo; 11] = [
    // The sun's (drawn by `glass::sun`; its rect, centre and value only are read).
    Geo {
        key: "amount",
        name: "fx.nitor.amount",
        rect: SUN_RECT,
        c: glass::SUN,
        r: glass::SUN_R,
        label: (glass::SUN.0, glass::SUN.1 + 130.0),
        well: SUN_VALUE,
        split: 0.0,
        arc: Arc::Acc,
        gold: false,
        size: 22.0,
    },
    kcell(
        "sub",
        "fx.nitor.sub",
        LOW_1,
        346.0,
        28.0,
        28.0,
        78.0,
        138.0,
        Arc::Gold,
        true,
    ),
    kcell(
        "lift",
        "fx.nitor.lift",
        LOW_2,
        346.0,
        24.0,
        28.0,
        78.0,
        138.0,
        Arc::Gold,
        true,
    ),
    kcell(
        "harm",
        "fx.nitor.harm",
        LOW_1,
        474.0,
        24.0,
        24.0,
        78.0,
        138.0,
        Arc::Acc,
        false,
    ),
    kcell(
        "tight",
        "fx.nitor.tight",
        LOW_2,
        474.0,
        24.0,
        24.0,
        78.0,
        138.0,
        Arc::Acc,
        false,
    ),
    ecell("body", "fx.nitor.body", BODY_X, Arc::Gold),
    ecell("pres", "fx.nitor.pres", PRES_X, Arc::Gold),
    ecell("air", "fx.nitor.air", AIR_X, Arc::Gold),
    ecell("color", "fx.nitor.color", COLOUR_X, Arc::Acc),
    kcell(
        "mix",
        "fx.nitor.mix",
        98.0,
        538.0,
        26.0,
        26.0,
        70.0,
        120.0,
        Arc::Acc,
        false,
    ),
    kcell(
        "out",
        "fx.nitor.out",
        224.0,
        538.0,
        26.0,
        26.0,
        74.0,
        120.0,
        Arc::Acc,
        false,
    ),
];

/// A point of cell `g` on screen, the cell being the board's rect scaled into `rect`.
fn rel(g: &Geo, rect: Rect, x: f32, y: f32) -> Pos2 {
    let kk = rect.width() / g.rect.2;
    rect.min + vec2(x - g.rect.0, y - g.rect.1) * kk
}

/// Cell `i`'s well on screen.
fn well_of(i: usize, rect: Rect) -> Rect {
    let g = &GEO[i];
    let kk = rect.width() / g.rect.2;
    Rect::from_min_size(
        rel(g, rect, g.well.0, g.well.1),
        vec2(g.well.2, g.well.3) * kk,
    )
}

fn well_at<const I: usize>(rect: Rect, _s: &Style) -> Rect {
    well_of(I, rect)
}

const WELLS: [fn(Rect, &Style) -> Rect; 11] = [
    well_at::<0>,
    well_at::<1>,
    well_at::<2>,
    well_at::<3>,
    well_at::<4>,
    well_at::<5>,
    well_at::<6>,
    well_at::<7>,
    well_at::<8>,
    well_at::<9>,
    well_at::<10>,
];

/// The amount as the sun writes it: «35 %».
fn amount_pill(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0} %", v * 100.0);
}

/// A capped knob's cell as the board draws it: its name, the cap with its lit rim, its
/// value in its well. The sun is drawn by the glass.
#[allow(clippy::too_many_arguments)]
fn knob_face(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    p: &NitorInk,
    m: &Map,
    i: usize,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let g = &GEO[i];
    let kk = rect.width() / g.rect.2;
    let c = rel(g, rect, g.c.0, g.c.1);
    if i == 0 {
        glass::sun(b, s, m, p, c, kl.value, l.value, st.hovered || st.active);
        bd::marks(b, c, (g.r + 24.0) * kk, s, st, l);
        return;
    }
    let dim = st.disabled;
    let lc = rel(g, rect, g.label.0, g.label.1 - 11.0 * 0.36);
    let h = 11.0 * 1.7 * kk * s.t.text_scale;
    sans(11.0, if dim { p.dim } else { p.label }, Weight::Medium)
        .caps(11.0 * 0.14)
        .put_in(
            b,
            s,
            m.tk,
            Rect::from_center_size(lc, vec2(g.rect.2 * kk + 16.0 * kk, h)),
            egui::Align::Center,
            Src::Key(g.name),
        );
    let arc = match g.arc {
        Arc::Gold => glass::gold_arc(p),
        Arc::Acc => p.acc,
    };
    let ink = CapInk {
        scale: p.scale,
        arc: if dim { p.dim } else { arc },
        skirt: p.skirt,
        cap: [p.cap_hi, p.cap_mid, p.cap_lo],
        pointer: p.cap_ptr,
        shade: p.black,
        light: p.white,
    };
    // Mix fills from dry (its default is all wet, which would leave it bare at 100 %).
    let from = if KNOBS[i] == "mix" { 0.0 } else { kl.default };
    part::cap(b, c, g.r * kk, kl.value, from, 11, &ink, kk);
    // The lit rim round the knurled skirt: the whole knob reads, not only its cap.
    b.circle_stroke(c, (g.r - 0.7) * kk, 1.4 * kk, p.rim);
    if (st.hovered || st.active) && !dim {
        b.circle_stroke(c, (g.r + 0.5) * kk, kk, with_alpha(arc, 0.55));
    }
    let well = well_of(i, rect);
    part::well(b, well, 3.0 * kk, p.well, p.well_edge, p.white, kk);
    let ink = Readout {
        value: if dim {
            p.dim
        } else if g.gold {
            p.gold_t
        } else {
            p.ink
        },
        unit: p.dim,
        size: g.size,
        unit_size: 11.0,
    };
    let split = rel(g, rect, g.split, 0.0).x;
    bd::readout(b, s, m, well, split, l.value, &ink);
    bd::marks(b, c, (g.r + 12.0) * kk, s, st, l);
}

/// Knob `i`: its cell over the board's rect, painted by [`knob_face`].
fn one_knob(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &NitorInk,
    i: usize,
) -> Rect {
    use super::super::modfx::{db_pill, pct_pill};
    let g = &GEO[i];
    let (x, y, w, h) = g.rect;
    let r = m.r(x, y, w, h);
    let pill: controls::Pill<'_> = match g.key {
        "amount" => &amount_pill,
        "out" => &db_pill,
        _ => &pct_pill,
    };
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        knob_face(b, rect, s, st, l, p, m, i);
    };
    bd::knob(ui, s, host, g.key, pill, r, WELLS[i], &paint);
    r
}

/// The face's room: the theme as installed (the style a unit's frame hands its body may be
/// a display's, which would mix Night only part of the way).
pub fn ink() -> NitorInk {
    NitorPal::pick(&NITOR_ROOMS, &crate::kit::tokens::current())
}

/// The readings that move with the sound (what the face compares to know it rests), at the
/// resolution the face shows them: a tenth of a dB, nothing under −90 dBFS (a release
/// falling through −120 after the sound stops is not movement), the exciter's levels to a
/// thousandth.
fn moving(tel: &[f32; 64]) -> [f32; 16] {
    let mut out = [0.0; 16];
    for (o, i) in out.iter_mut().zip([
        t::T_IN_PEAK,
        t::T_OUT_PEAK,
        t::T_MATCH,
        t::T_BANDS,
        t::T_BANDS + 1,
        t::T_BANDS + 2,
        t::T_BANDS + 3,
        t::T_EXCITE,
        t::T_EXCITE + 1,
        t::T_EXCITE + 2,
        t::T_SUB,
        t::T_HARM,
        t::T_TIGHT,
        t::T_SUB_HZ,
        t::T_TONIC_HZ,
        t::T_SONG,
    ]) {
        let excite = (t::T_EXCITE..t::T_EXCITE + 3).contains(&i);
        *o = if excite {
            (tel[i] * 1000.0).round()
        } else {
            (tel[i].max(-90.0) * 10.0).round()
        };
    }
    out
}

/// The song's tonic: the telemetry's once the unit has run, else the project's key.
fn song_key(host: &mut dyn FxHost, tel: &[f32; 64], live: bool) -> Option<u8> {
    if live {
        return (tel[t::T_SONG] >= 0.0).then(|| tel[t::T_SONG].round() as u8 % 12);
    }
    host.daw()
        .and_then(|(app, _, _)| app.project().key.map(|k| k.root % 12))
}

/// Everything the face draws and reaches, in `body`.
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
) {
    let m = Map::window_of(body, 1320.0, 690.0);
    let s = super::super::modfx::body(s).scaled(m.k);
    let p = ink();
    let live = tel[t::T_BLOCKS] > 0.0;
    let song = song_key(host, tel, live);
    let ns = cantus_engine::fx::nitor::settings(host.spec(), song);
    let tonic_hz = if live && tel[t::T_TONIC_HZ] > 0.0 {
        tel[t::T_TONIC_HZ]
    } else {
        cantus_dsp::nitor::tonic_hz(ns.tonic)
    };
    let fc = &mut st.sun;
    // The bass heard, remade only when new pairs come; the face rests when nothing moves.
    let sr = if tel[t::T_RATE] > 0.0 {
        tel[t::T_RATE]
    } else {
        host.sample_rate()
    };
    let measured = fc.bass.measure(host.pairs(), sr);
    let now = ui.ctx().input(|i| i.time);
    let read = moving(tel);
    if (measured && fc.bass.heard) || (live && read != fc.last) {
        fc.moved_at = Some(now);
    } else if fc.moved_at.is_some_and(|at| now - at > STALE_S || now < at) {
        fc.moved_at = None;
    }
    fc.last = read;
    fc.pic = Picture::of(&ns, tel, live, tonic_hz);
    // The low end's words and readings.
    let spec = host.spec();
    let mut d = Drawn {
        tuned_hz: tonic_hz,
        xover: spec.get("xover"),
        ..Drawn::default()
    };
    let _ = write!(
        d.tuned,
        "{}1",
        crate::note_names::class(i32::from(ns.tonic))
    );
    lowend::key_words(spec.get("key"), song, &mut d.key);
    if live {
        d.tight_now = Some(tel[t::T_TIGHT].min(0.0));
        let sub = tel[t::T_SUB];
        d.sub_now = (sub > -120.0).then_some(sub);
        if sub > lowend::FLOOR_DB && tel[t::T_SUB_HZ] > 0.0 {
            d.sub = Some((tel[t::T_SUB_HZ], sub));
        }
    }
    fc.drawn = d;
    fc.match_db = (live && ns.level_match).then_some(tel[t::T_MATCH]);
    let chosen = spec.get("char").round().clamp(0.0, 4.0) as usize;
    let mut sub_words = String::new();
    sub_legend(&fc.pic, &mut sub_words);
    with_brush(&ui.painter_at(body), |b| {
        deck(b, &m, &p, body);
        plate(b, &m, &p, 14.0, 48.0, 290.0, 380.0);
        heading(b, &s, &m, &p, 30.0, 70.0, 258.0, "fx.nitor.char");
        plate(b, &m, &p, 14.0, 438.0, 290.0, 220.0);
        heading(b, &s, &m, &p, 30.0, 460.0, 258.0, "nitor.card.output");
        output_words(b, &s, &m, &p, ns.level_match, fc.match_db, &mut fc.buf);
        glass::ground(b, &m, &p);
        glass::corona(b, &s, &m, &p, &fc.pic, &mut fc.buf);
        fc.hits.strip = glass::strip(b, &s, &m, &p, &fc.pic, &sub_words);
        exciter(b, &s, &m, &p);
        lowend::paint(
            b,
            &s,
            &m,
            &p,
            &fc.drawn,
            &fc.pic,
            &fc.bass,
            fc.hot_handle,
            &mut fc.buf,
        );
    });
    let (gx, gy, gw, gh) = glass::GLASS;
    fc.hits.glass = m.r(gx, gy, gw, gh);
    fc.hits.band = m.r(
        lowend::BAND.0,
        lowend::BAND.1,
        lowend::BAND.2,
        lowend::BAND.3,
    );
    st.corona = Some(fc.hits.glass);
    facets(host, ui, &s, &m, &p, chosen, &mut fc.hits);
    st.facets = fc.hits.facets.map(Some);
    pills(
        host,
        ui,
        &s,
        &m,
        &p,
        (30.0, 490.0, 258.0, 26.0),
        "match",
        ["fx.nitor.match.0", "fx.nitor.match.1"],
        ["face.nitor.match_off_tip", "face.nitor.match_on_tip"],
        &mut fc.hits.match_pills,
    );
    fc.hot_handle = lowend::ui(host, ui, &s, &m, &p, &mut fc.hits);
    for i in 0..GEO.len() {
        fc.hits.knobs[i] = one_knob(host, ui, &s, &m, &p, i);
    }
    let hits = fc.hits;
    for (r, name, tip) in [
        (hits.strip, "face.nitor.what", "face.nitor.strip_tip"),
        (hits.band, "face.nitor.band", "face.nitor.band_tip"),
        (
            m.r(1018.0, 596.0, 274.0, 44.0),
            "face.nitor.now",
            "face.nitor.now_tip",
        ),
        (
            m.r(18.0, 521.0, 280.0, 16.0),
            "fx.nitor.match",
            "face.nitor.heard_tip",
        ),
    ] {
        if ui.rect_contains_pointer(r) {
            hint::set_text(ui.ctx(), frame::tr(name), frame::tr(tip), Caps::NONE);
        }
    }
    // The ring's bands: their names say what they are.
    let ring = m.r(glass::SUN.0 - 230.0, glass::SUN.1 - 190.0, 460.0, 300.0);
    let sun = m.r(SUN_RECT.0, SUN_RECT.1, SUN_RECT.2, SUN_RECT.3);
    if ui.rect_contains_pointer(ring) && !ui.rect_contains_pointer(sun) {
        hint::set_text(
            ui.ctx(),
            frame::tr("face.nitor.ring"),
            frame::tr("face.nitor.ring_tip"),
            Caps::NONE,
        );
    }
}

/// The legend's sub: «Sub on G1 · 49 Hz», or the octave sub's.
fn sub_legend(pic: &Picture, out: &mut String) {
    out.clear();
    if pic.tonic_mode {
        let mut on = String::new();
        let _ = write!(
            on,
            "{}1 \u{b7} {:.0} Hz",
            crate::note_names::class(i32::from(pic.tonic)),
            pic.tonic_hz
        );
        out.push_str(&crate::i18n::tf("face.nitor.sub_on", &[("at", &on)]));
    } else {
        out.push_str(frame::tr("face.nitor.sub_octave"));
    }
}

/// The pearl lacquer with its rose blush, over the whole body.
fn deck(b: &mut Brush, m: &Map, p: &NitorInk, body: Rect) {
    b.rect(
        b.snap_rect(body),
        Fill::V(p.lacq0, mix(p.lacq0, p.black, 0.08)),
    );
    let board = m.board();
    b.radial(
        body,
        pos2(board.center().x, board.top() + 0.42 * board.height()),
        vec2(0.62 * board.width(), 0.62 * board.height()),
        &[
            (0.0, with_alpha(p.lacq1, 0.95)),
            (1.0, with_alpha(p.lacq1, 0.0)),
        ],
        24,
    );
}

/// The output's words: «LEVEL MATCH», and what the match does now.
#[allow(clippy::too_many_arguments)]
fn output_words(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &NitorInk,
    on: bool,
    match_db: Option<f32>,
    buf: &mut String,
) {
    sans(11.0, p.label, Weight::Medium).caps(11.0 * 0.14).put(
        b,
        s,
        m,
        (30.0, 483.0),
        258.0,
        Align2::LEFT_CENTER,
        Src::Key("fx.nitor.match"),
    );
    buf.clear();
    match (on, match_db) {
        (true, Some(db)) => {
            let mut v = String::new();
            super::super::modfx::db_pill(db, &mut v);
            buf.push_str(&crate::i18n::tf("face.nitor.heard", &[("db", &v)]));
        }
        (true, None) => buf.push_str(frame::tr("face.nitor.heard_rest")),
        (false, _) => buf.push_str(frame::tr("face.nitor.heard_off")),
    }
    sans(11.0, p.dim, Weight::Regular).put(
        b,
        s,
        m,
        (30.0, 531.0),
        264.0,
        Align2::LEFT_CENTER,
        Src::Str(buf),
    );
}

/// The exciter's plate: its name, the notches pointing up at the bands' frequencies on the
/// strip, Even and Odd at Colour's ends.
fn exciter(b: &mut Brush, s: &Style, m: &Map, p: &NitorInk) {
    plate(b, m, p, 314.0, 558.0, 680.0, 100.0);
    sans(12.0, p.label, Weight::Medium).caps(12.0 * 0.22).put(
        b,
        s,
        m,
        (334.0, 612.0),
        110.0,
        Align2::LEFT_CENTER,
        Src::Key("nitor.card.exciter"),
    );
    let notch = if p.light { p.gold_t } else { p.gold };
    for f in glass::EXCITE_AT {
        let cx = glass::fx(f);
        b.polygon(
            &[m.p(cx - 6.0, 558.0), m.p(cx + 6.0, 558.0), m.p(cx, 551.0)],
            notch,
        );
    }
    let ends = sans(11.0, p.scale, Weight::SemiBold).caps(11.0 * 0.06);
    ends.put(
        b,
        s,
        m,
        (COLOUR_X - 56.0, 652.0),
        80.0,
        Align2::RIGHT_CENTER,
        Src::Key("face.nitor.even"),
    );
    ends.put(
        b,
        s,
        m,
        (COLOUR_X + 4.0, 652.0),
        80.0,
        Align2::LEFT_CENTER,
        Src::Key("face.nitor.odd"),
    );
}

/// The five characters as facets (the board's: a plate with chamfered ends, a lamp, the
/// name and its line); a click chooses one, its menu automates or learns `char`.
fn facets(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &NitorInk,
    chosen: usize,
    hits: &mut Hits,
) {
    let name = frame::tr("fx.nitor.char");
    let mut now = chosen;
    let mut hot = None;
    for i in 0..5 {
        let (x, y, w, h) = (26.0, 86.0 + i as f32 * 66.0, 266.0, 60.0);
        let r = m.r(x, y, w, h);
        hits.facets[i] = r;
        let resp = ui.interact(r, ui.id().with(("nitor-facet", i)), Sense::click());
        let key = super::CHAR_KEYS[i];
        let word = frame::tr(key);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, i == now, word)
        });
        let learnt = controls::stepped_offer(ui, s, host, "char", name, &resp);
        if resp.clicked() && !learnt && i != now {
            host.set("char", i as f32, None);
            now = i;
        }
        if resp.hovered() {
            hot = Some(i);
            hint::set_text(
                ui.ctx(),
                word,
                frame::tr("face.nitor.facet_tip"),
                Caps::NONE,
            );
        }
        if resp.has_focus() {
            with_brush(ui.painter(), |b| crate::kit::focus_ring(b, r, 6.0 * m.k, s));
        }
    }
    with_brush(ui.painter(), |b| {
        for i in 0..5 {
            facet(b, s, m, p, i, i == now, hot == Some(i));
        }
    });
}

/// Facet `i`, `on` when chosen, `hot` under the pointer.
fn facet(b: &mut Brush, s: &Style, m: &Map, p: &NitorInk, i: usize, on: bool, hot: bool) {
    let k = m.k;
    let (x, y, w, h) = (26.0, 86.0 + i as f32 * 66.0, 266.0, 60.0);
    let c = 12.0;
    let pts = [
        m.p(x + c, y),
        m.p(x + w - c, y),
        m.p(x + w, y + h * 0.5),
        m.p(x + w - c, y + h),
        m.p(x + c, y + h),
        m.p(x, y + h * 0.5),
    ];
    let ground = if on { p.facet_on } else { p.facet };
    let ground = if hot && !on {
        mix(ground, p.label, 0.06)
    } else {
        ground
    };
    b.polygon(&pts, ground);
    let mut ring = [Pos2::ZERO; 7];
    ring[..6].copy_from_slice(&pts);
    ring[6] = pts[0];
    let (edge, ew) = if on {
        (p.acc, 1.6)
    } else {
        (p.plate_edge, 1.0)
    };
    b.polyline(&ring, ew * k, edge);
    let lamp = m.p(x + 26.0, y + 21.0);
    if on {
        if super::glass::bloom(p) > 0.0 {
            crate::kit::light::glow(b, lamp, 11.0 * k, p.acc, 0.5 * super::glass::bloom(p));
        }
        b.circle(lamp, 7.0 * k, Fill::Solid(with_alpha(p.acc, 0.25)));
        b.circle(lamp, 4.2 * k, Fill::Solid(p.acc));
    } else {
        b.circle_stroke(lamp, 4.2 * k, 1.2 * k, p.dim);
    }
    sans(13.5, if on { p.acc_t } else { p.ink }, Weight::SemiBold).put(
        b,
        s,
        m,
        (x + 42.0, y + 25.5),
        w - 60.0,
        Align2::LEFT_CENTER,
        Src::Key(super::CHAR_KEYS[i]),
    );
    let line = sans(11.0, if on { p.label } else { p.dim }, Weight::Regular);
    let what = frame::tr(super::CHAR_WHAT[i]);
    let (a, z) = split_line(b, s, m, &line, what, 206.0);
    for (j, part) in [a, z].into_iter().enumerate() {
        if part.is_empty() {
            continue;
        }
        line.put(
            b,
            s,
            m,
            (x + 42.0, y + 42.0 + j as f32 * 13.5),
            232.0,
            Align2::LEFT_CENTER,
            Src::Str(part),
        );
    }
}

/// `text` in two lines: as many words as fit `width` board points on the first, the rest
/// on the second.
fn split_line<'a>(
    b: &Brush,
    s: &Style,
    m: &Map,
    words: &Words,
    text: &'a str,
    width: f32,
) -> (&'a str, &'a str) {
    if text_w(b, s, m, words, Src::Str(text)) <= width {
        return (text, "");
    }
    let mut cut = 0;
    for (i, ch) in text.char_indices() {
        if ch == ' ' {
            if text_w(b, s, m, words, Src::Str(&text[..i])) > width {
                break;
            }
            cut = i;
        }
    }
    if cut == 0 {
        return (text, "");
    }
    (&text[..cut], text[cut + 1..].trim_start())
}
