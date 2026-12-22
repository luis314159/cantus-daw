//! Anulus as **a module** (round 51, second batch; ADR 0190's way; the approved board
//! `docs/round51/faces2/anulus-A.png`, «Module»): a walnut modular case with aluminium
//! rails and four panels — Carrier (the hero ring, Frequency, with its note; the wave; the
//! stereo phase), LFO (Rate with a lamp that beats with the LFO, the clock on a rocker, the
//! six shapes, Swing), Output (Mix, the second hero; Output; the in/out level) — beside a
//! lab scope (`anulus_scope.rs`): the mirror and the product, from what the unit hears.
//!
//! The case, the panels and the ring knobs are the unit's in every theme (`skin::boards`'s
//! three rooms); the scope and the level's window stay dark. Night's phosphor bloom is
//! the light recipe's glow rings. The lamp and the level read the telemetry, so they stop
//! with the sound (ADR 0192).

use super::super::board::{self as bd, Map, Readout, Words};
use super::super::host::FxHost;
use super::super::{controls, frame, modfx};
use super::scope::{self, cond, Scope, View};
use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{AnulusInk, AnulusPal, ANULUS_ROOMS};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_dsp::anulus::{AnulusSettings, Wave, T_FREQ};
use cantus_dsp::modfx_clock::tel;
use cantus_dsp::modfx_lfo::Shape;
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense};

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    pub freq: Rect,
    /// The carrier's waves: sine, triangle, square.
    pub waves: [Rect; 3],
    pub spread: Rect,
    /// The LFO's rate (or its note value when synced).
    pub rate: Rect,
    /// The rocker's halves: Free, Sync.
    pub clock: [Rect; 2],
    pub shapes: [Rect; 6],
    pub swing: Rect,
    pub mix: Rect,
    pub out: Rect,
    pub lamp: Rect,
    pub meter: Rect,
    /// The scope's glass.
    pub scope: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            freq: n,
            waves: [n; 3],
            spread: n,
            rate: n,
            clock: [n; 2],
            shapes: [n; 6],
            swing: n,
            mix: n,
            out: n,
            lamp: n,
            meter: n,
            scope: n,
        }
    }
}

/// What the module remembers between frames.
#[derive(Debug, Default)]
pub struct Module {
    pub hits: Hits,
    /// What the scope measured of the input.
    pub scope: Scope,
    /// How lit the LFO's lamp was drawn (0 … 1; tests read it).
    pub lamp: f32,
    /// The level window's IN and OUT, dBFS, as drawn.
    pub levels: (f32, f32),
    /// Words with numbers are written here (no allocation once grown).
    buf: String,
    note: String,
}

/// A knob's cell on the board: its rect, its knob's centre and radius, its name's
/// baseline, its well, its readout's size and its ticks.
#[derive(Copy, Clone, Debug)]
struct Geo {
    rect: (f32, f32, f32, f32),
    c: (f32, f32),
    r: f32,
    label_y: f32,
    well: (f32, f32, f32, f32),
    num: f32,
    ticks: usize,
}

const FREQ: usize = 0;
const SPREAD: usize = 1;
const RATE: usize = 2;
const SWING: usize = 3;
const MIX: usize = 4;
const OUT: usize = 5;

/// The six knobs where the board draws them (`option_a` in `tools/design/r51faces2/anulus.py`).
const GEO: [Geo; 6] = [
    Geo {
        rect: (36.0, 106.0, 198.0, 222.0),
        c: (135.0, 216.0),
        r: 58.0,
        label_y: 121.0,
        well: (71.0, 294.0, 128.0, 28.0),
        num: 16.0,
        ticks: 0,
    },
    Geo {
        rect: (60.0, 466.0, 150.0, 120.0),
        c: (135.0, 524.0),
        r: 24.0,
        label_y: 479.0,
        well: (98.0, 562.0, 74.0, 22.0),
        num: 12.5,
        ticks: 11,
    },
    Geo {
        rect: (256.0, 106.0, 140.0, 132.0),
        c: (326.0, 170.0),
        r: 30.0,
        label_y: 119.0,
        well: (289.0, 214.0, 74.0, 22.0),
        num: 12.5,
        ticks: 11,
    },
    Geo {
        rect: (256.0, 436.0, 140.0, 120.0),
        c: (326.0, 494.0),
        r: 24.0,
        label_y: 449.0,
        well: (289.0, 532.0, 74.0, 22.0),
        num: 12.5,
        ticks: 11,
    },
    Geo {
        rect: (414.0, 124.0, 130.0, 194.0),
        c: (479.0, 220.0),
        r: 46.0,
        label_y: 135.0,
        well: (437.0, 290.0, 84.0, 26.0),
        num: 15.0,
        ticks: 11,
    },
    Geo {
        rect: (414.0, 342.0, 130.0, 128.0),
        c: (479.0, 404.0),
        r: 28.0,
        label_y: 355.0,
        well: (442.0, 446.0, 74.0, 22.0),
        num: 12.5,
        ticks: 11,
    },
];

/// The module panels: left, width (each from y 62, 532 tall).
const PANELS: [(f32, f32); 4] = [
    (24.0, 222.0),
    (248.0, 156.0),
    (406.0, 146.0),
    (554.0, 422.0),
];
const MY: f32 = 62.0;
const MH: f32 = 532.0;
/// The level's window.
const METER: (f32, f32, f32, f32) = (416.0, 516.0, 126.0, 44.0);

/// A point of cell `g` in its rect on screen (the cell is the board's rect, scaled).
fn rel(g: &Geo, rect: Rect, x: f32, y: f32) -> Pos2 {
    let kk = rect.width() / g.rect.2;
    rect.min + vec2(x - g.rect.0, y - g.rect.1) * kk
}

/// Cell `I`'s well on screen: where its value is typed.
fn well_at<const I: usize>(rect: Rect, _s: &Style) -> Rect {
    well_at_dyn(I, rect)
}

/// Words with their baseline at `(x, y)` (board, inside cell `g`), `w` board points wide.
#[allow(clippy::too_many_arguments)]
fn put_rel(
    words: &Words,
    b: &mut Brush,
    s: &Style,
    m: &Map,
    g: &Geo,
    rect: Rect,
    (x, y): (f32, f32),
    w: f32,
    align: Align2,
    src: Src<'_>,
) {
    let kk = rect.width() / g.rect.2;
    let mid = rel(g, rect, x, y - words.size * 0.36);
    let h = words.size * 1.7 * kk * s.t.text_scale;
    let wide = w * kk;
    let left = match align.x() {
        egui::Align::Min => mid.x,
        egui::Align::Center => mid.x - wide * 0.5,
        egui::Align::Max => mid.x - wide,
    };
    let r = Rect::from_min_size(pos2(left, mid.y - h * 0.5), vec2(wide, h));
    words.put_in(b, s, m.tk, r, align.x(), src);
}

/// Everything the module draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    a: &AnulusSettings,
) {
    let m = Map::window(body);
    // The unit's accent, never the theme's modulation hue (round 32), at the board's scale.
    let s = modfx::body(s).scaled(m.k);
    let p = AnulusPal::pick(&ANULUS_ROOMS, &crate::kit::tokens::current());
    let sr = host.sample_rate();
    let md = &mut st.module;
    md.scope.measure(host.pairs(), sr);
    let (gx, gy, gw, gh) = scope::GLASS;
    md.hits.scope = m.r(gx, gy, gw, gh);
    st.display = Some(md.hits.scope);
    let live = tel[tel::BLOCKS] > 0.0;
    // The lamp beats with the LFO while it swings the carrier; dark when it does not.
    md.lamp = if live && a.lfo_st > 0.0 {
        (0.5 + 0.5 * tel[tel::MOD_L]).clamp(0.0, 1.0)
    } else {
        0.0
    };
    md.levels = if live {
        (tel[tel::IN_PEAK], tel[tel::OUT_PEAK])
    } else {
        (-200.0, -200.0)
    };
    let now = (live && tel[T_FREQ] > 0.0).then_some(tel[T_FREQ]);
    with_brush(&ui.painter_at(body), |b| {
        case(b, &m, &p, body);
        for (i, (x, w)) in PANELS.into_iter().enumerate() {
            panel(b, &s, &m, &p, x, w, i);
        }
        printed(b, &s, &m, &p, a, &mut md.buf, &mut md.note);
        lamp(b, &m, &p, md.lamp);
        meter(b, &s, &m, &p, md.levels);
        let view = View {
            c: a.freq_hz,
            swing: a.lfo_st,
            wave: a.wave,
            now,
            sr,
            buf: &mut md.buf,
            note: &mut md.note,
        };
        scope::paint(b, &s, &m, &p, &md.scope, view);
    });
    md.hits.lamp = m.r(348.0, 76.0, 16.0, 16.0);
    md.hits.meter = m.r(METER.0, METER.1, METER.2, METER.3);
    for (r, key) in [
        (md.hits.lamp, "face.anulus.lamp_tip"),
        (md.hits.meter, "face.anulus.meter_tip"),
        (md.hits.scope, "face.anulus.scope_tip"),
    ] {
        if ui.rect_contains_pointer(r) {
            let name = if key == "face.anulus.lamp_tip" {
                "face.anulus.lfo"
            } else if key == "face.anulus.meter_tip" {
                "face.anulus.level"
            } else {
                "anulus.card.partials"
            };
            hint::set_text(ui.ctx(), frame::tr(name), frame::tr(key), Caps::NONE);
        }
    }
    let hits = &mut md.hits;
    knobs(host, ui, &s, &m, &p, a, hits);
    waves(host, ui, &s, &m, &p, a, hits);
    let lfo_on = a.lfo_st > 0.0;
    let r = m.r(256.0, 100.0, 140.0, 330.0);
    modfx::region_why(
        ui,
        r,
        lfo_on,
        "face.anulus.lfo",
        "face.anulus.greyed_lfo",
        |ui| {
            rate(host, ui, &s, &m, &p, hits);
            clock(host, ui, &s, &m, &p, hits);
            shapes(host, ui, &s, &m, &p, hits);
        },
    );
}

/// The walnut case and its two aluminium rails.
fn case(b: &mut Brush, m: &Map, p: &AnulusInk, body: Rect) {
    let k = m.k;
    b.rect(b.snap_rect(body), Fill::Solid(p.wood0));
    // The grain: the tile's lines at a third, its flecks in the lighter walnut.
    let grain = if p.light { 0.12 } else { 0.3 };
    textures::lay(b, body, Tile::Wood, p.wood1, grain);
    for y in [MY - 14.0, MY + MH] {
        let r = m.r(16.0, y, 968.0, 14.0);
        let stops = [
            (0.0, p.rail0),
            (0.5, mix(p.rail0, p.rail1, 0.4)),
            (1.0, p.rail1),
        ];
        b.rrect(r, 1.5 * k, Fill::Stops(&stops));
        b.rrect_stroke(r, 1.5 * k, 0.8 * k, p.edge);
        b.rrect(
            m.r(22.0, y + 5.0, 956.0, 4.0),
            2.0 * k,
            Fill::Solid(mix(p.rail1, p.black, 0.55)),
        );
    }
}

/// A module's screw, on the rail.
fn screw(b: &mut Brush, c: Pos2, k: f32, p: &AnulusInk) {
    b.circle(c, 3.6 * k, Fill::V(p.screw_hi, p.screw_lo));
    b.circle_stroke(c, 3.6 * k, 0.6 * k, p.screw_edge);
    b.segment(
        c - vec2(2.2 * k, 0.0),
        c + vec2(2.2 * k, 0.0),
        1.1 * k,
        p.screw_slot,
        false,
    );
}

/// The module titles, by panel.
const TITLES: [&str; 4] = [
    "anulus.card.carrier",
    "face.anulus.lfo",
    "anulus.card.output",
    "anulus.card.partials",
];

/// A module panel: its shadow, its face (aluminium faintly brushed under the print), its
/// lit top edge, its screws on the rails, its name and the printed rule under it.
fn panel(b: &mut Brush, s: &Style, m: &Map, p: &AnulusInk, x: f32, w: f32, i: usize) {
    let k = m.k;
    let r = m.r(x, MY, w, MH);
    b.rrect(
        r.translate(vec2(0.0, 2.0 * k)),
        2.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade * 0.6)),
    );
    b.rrect(r, 2.0 * k, Fill::V(mix(p.panel0, p.white, 0.04), p.panel1));
    b.rrect_stroke(r, 2.0 * k, k, p.edge);
    // The brushing: faint vertical hairs, light and shade by turns (a fixed pattern).
    let mut h = 0x9e37_79b9u32.wrapping_mul(i as u32 + 1);
    let mut xx = x + 1.5;
    while xx < x + w - 1.5 {
        h ^= h << 13;
        h ^= h >> 17;
        h ^= h << 5;
        let a = 0.008 + 0.014 * (h & 0xff) as f32 / 255.0;
        let ink = if h & 0x100 == 0 { p.white } else { p.black };
        b.vline(
            m.p(xx, 0.0).x,
            r.top() + k,
            r.bottom() - k,
            (0.4 + 0.7 * ((h >> 9) & 0xff) as f32 / 255.0) * k,
            with_alpha(ink, a * 0.5),
        );
        xx += 1.0 + 3.6 * ((h >> 17) & 0xff) as f32 / 255.0;
    }
    b.hline(
        r.left() + k,
        r.right() - k,
        r.top() + k,
        0.8 * k,
        with_alpha(p.white, 0.10),
    );
    for sx in [x + 10.0, x + w - 10.0] {
        screw(b, m.p(sx, MY - 7.0), k, p);
        screw(b, m.p(sx, MY + MH + 7.0), k, p);
    }
    cond(11.5, p.label, 0.16).put(
        b,
        s,
        m,
        (x + w * 0.5, MY + 26.0),
        w - 24.0,
        Align2::CENTER_CENTER,
        Src::Key(TITLES[i]),
    );
    rule(b, m, p, x + 12.0, x + w - 12.0, MY + 36.0);
}

/// A printed rule across a panel.
fn rule(b: &mut Brush, m: &Map, p: &AnulusInk, x0: f32, x1: f32, y: f32) {
    b.hline(
        m.p(x0, 0.0).x,
        m.p(x1, 0.0).x,
        m.p(0.0, y).y,
        m.k,
        with_alpha(p.legend, 0.9),
    );
}

/// An engraved label: condensed semi-bold capitals.
fn label(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &AnulusInk,
    (x, y): (f32, f32),
    w: f32,
    key: &'static str,
) {
    cond(11.0, p.label, 0.12).put(b, s, m, (x, y), w, Align2::CENTER_CENTER, Src::Key(key));
}

/// What is printed on the panels and does not move: the rules between the groups, the
/// groups' names, and the carrier's note under its readout.
fn printed(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &AnulusInk,
    a: &AnulusSettings,
    buf: &mut String,
    note: &mut String,
) {
    for y in [362.0, 458.0] {
        rule(b, m, p, 36.0, 234.0, y);
    }
    for y in [252.0, 324.0, 428.0] {
        rule(b, m, p, 260.0, 392.0, y);
    }
    for y in [336.0, 488.0] {
        rule(b, m, p, 418.0, 540.0, y);
    }
    label(b, s, m, p, (135.0, 384.0), 190.0, "anulus.wave_caption");
    label(b, s, m, p, (326.0, 272.0), 130.0, "face.anulus.clock");
    label(b, s, m, p, (326.0, 344.0), 130.0, "modfx.p.shape");
    label(b, s, m, p, (479.0, 508.0), 120.0, "face.anulus.level");
    // The carrier's note: the nearest one and its cents.
    note.clear();
    super::note_of(a.freq_hz, note);
    buf.clear();
    buf.push_str(note);
    buf.push_str(" ct");
    let dot = if p.light { p.carr_t } else { p.orch };
    b.dot(m.p(99.0, 343.0), 3.5 * m.k, dot);
    Words::new(12.0, p.carr_t).mono().put(
        b,
        s,
        m,
        (141.0, 347.0),
        150.0,
        Align2::CENTER_CENTER,
        Src::Str(buf),
    );
}

/// The LFO's lamp beside its name, lit by `lit` (0 dark … 1 full): its bloom is the light
/// recipe's glow, its glass a hot core in the accent.
fn lamp(b: &mut Brush, m: &Map, p: &AnulusInk, lit: f32) {
    let k = m.k;
    let c = m.p(356.0, 84.0);
    let r = 3.6 * k;
    if lit > 0.0 {
        crate::kit::light::glow(b, c, r * 3.2, p.acc, lit * (0.7 + 0.3 * scope::bloom(p)));
    }
    b.circle(c, r + k, Fill::Solid(p.lamp_deep));
    let dark = mix(p.acc, p.lamp_deep, 0.72);
    let glass = mix(dark, p.acc, lit);
    b.circle(
        c,
        r,
        Fill::V(mix(glass, p.lamp_hot, 0.45 * lit), mix(glass, p.black, 0.4)),
    );
    let spot = c + vec2(-0.25 * r, -0.3 * r);
    b.radial(
        Rect::from_center_size(spot, egui::Vec2::splat(r * 1.2)),
        spot,
        egui::Vec2::splat(r * 0.55),
        &[
            (0.0, with_alpha(p.lamp_hot, 0.35 + 0.6 * lit)),
            (1.0, with_alpha(p.lamp_hot, 0.0)),
        ],
        8,
    );
}

/// The level's window: IN and OUT as two rows of sixteen lamps from −36 to 0 dBFS (the top
/// four decibels hot), dark in every theme; the dB marks printed under it on the panel.
fn meter(b: &mut Brush, s: &Style, m: &Map, p: &AnulusInk, (inl, outl): (f32, f32)) {
    let k = m.k;
    let (x, y, w, h) = METER;
    b.rrect(m.r(x, y, w, h), 3.0 * k, Fill::Solid(p.scope));
    let (bx, bw) = (x + 35.0, w - 43.0);
    const N: usize = 16;
    let names = ["face.anulus.m_in", "face.anulus.m_out"];
    for (row, db) in [inl, outl].into_iter().enumerate() {
        let ry = y + 8.0 + row as f32 * 18.0;
        cond(11.0, p.s_ink, 0.08).put(
            b,
            s,
            m,
            (x + 7.0, ry + 9.0),
            28.0,
            Align2::LEFT_CENTER,
            Src::Key(names[row]),
        );
        for i in 0..N {
            let lo = -36.0 + 36.0 * i as f32 / N as f32;
            let on = lo < db;
            let col = if !on {
                p.meter_off
            } else if lo >= -4.0 {
                p.meter_hot
            } else {
                p.gold_d
            };
            let r = m.r(
                bx + i as f32 * bw / N as f32 + 0.6,
                ry,
                bw / N as f32 - 1.4,
                9.0,
            );
            b.rrect(r, k, Fill::Solid(col));
        }
    }
    let marks = [
        (-36.0, "\u{2212}36"),
        (-24.0, "\u{2212}24"),
        (-12.0, "\u{2212}12"),
        (0.0, "0"),
    ];
    let words = Words::new(11.0, p.scale);
    for (db, t) in marks {
        let xx = bx + bw * (db + 36.0) / 36.0;
        b.vline(
            m.p(xx, 0.0).x,
            m.p(0.0, y + 46.0).y,
            m.p(0.0, y + 50.0).y,
            k,
            p.scale,
        );
        let (at, align) = if db == 0.0 {
            (xx + 2.0, Align2::RIGHT_CENTER)
        } else {
            (xx, Align2::CENTER_CENTER)
        };
        let mut w = words;
        w.face = Some((crate::kit::skin::Weight::Medium, true));
        w.put(b, s, m, (at, y + 62.0), 30.0, align, Src::Str(t));
    }
}

/// Anulus's own knob: a torus lit from above, the face seen through its hole, the pointer a
/// notch across the ring; round it the track, the value's arc from `from` (the default),
/// the default's notch and `ticks` printed marks. `r` in board points, `kk` the scale.
#[allow(clippy::too_many_arguments)]
fn ring_knob(
    b: &mut Brush,
    c: Pos2,
    r: f32,
    v: f32,
    from: f32,
    ticks: usize,
    p: &AnulusInk,
    kk: f32,
    dim: bool,
) {
    let aw_b = (r * 0.06).max(2.4);
    let aw = aw_b * kk;
    let tr = (r + 5.0 + aw_b * 0.5) * kk;
    let out = tr + aw * 0.5;
    b.arc(c, tr, part::ang(0.0), part::ang(1.0), aw, p.track, true);
    if (v - from).abs() > 1e-3 {
        let col = if dim { mix(p.acc, p.track, 0.6) } else { p.acc };
        let (lo, hi) = (v.min(from), v.max(from));
        b.arc(c, tr, part::ang(lo), part::ang(hi), aw, col, true);
    }
    let ad = part::ang(from);
    b.segment(
        part::at(c, out + 1.5 * kk, ad),
        part::at(c, out + 5.0 * kk, ad),
        1.4 * kk,
        p.scale,
        false,
    );
    if ticks > 1 {
        for i in 0..ticks {
            let a = part::ang(i as f32 / (ticks - 1) as f32);
            let len = if i % 5 == 0 { 6.5 } else { 4.5 };
            b.segment(
                part::at(c, out + 2.5 * kk, a),
                part::at(c, out + len * kk, a),
                kk,
                p.scale,
                false,
            );
        }
    }
    let rr = r * kk;
    part::round_shadow(b, c, rr, 2.5 * kk, p.black, 0.55 * (0.6 + 0.4 * p.shade));
    let body = [
        (0.0, mix(p.ring0, p.ring1, 0.15)),
        (0.55, p.ring1),
        (1.0, p.ring2),
    ];
    b.circle(c, rr, Fill::Stops(&body));
    let spot = c + vec2(-0.16 * rr, -0.5 * rr);
    b.radial(
        Rect::from_center_size(spot, egui::Vec2::splat(rr)),
        spot,
        egui::Vec2::splat(rr * 0.46),
        &[
            (0.0, with_alpha(p.ring0, 0.85)),
            (1.0, with_alpha(p.ring0, 0.0)),
        ],
        12,
    );
    b.circle_stroke(c, rr - 0.6 * kk, 0.8 * kk, with_alpha(p.white, 0.35));
    b.circle_stroke(c, rr + 0.4 * kk, kk, with_alpha(p.knob_edge, 0.9));
    let hr = rr * 0.56;
    b.circle(c, hr + 1.2 * kk, Fill::Solid(mix(p.ring2, p.black, 0.4)));
    b.circle(
        c,
        hr,
        Fill::V(mix(p.face, p.black, 0.3), mix(p.face, p.white, 0.08)),
    );
    b.circle(
        c - vec2(0.0, hr * 0.15),
        hr * 0.7,
        Fill::Solid(with_alpha(mix(p.face, p.white, 0.05), 0.6)),
    );
    let a = part::ang(v);
    let (p0, p1) = (part::at(c, hr + kk, a), part::at(c, rr - 1.2 * kk, a));
    b.segment(p0, p1, (r * 0.075).max(2.4) * kk, p.ptr, false);
    let o = egui::Vec2::angled(a + std::f32::consts::FRAC_PI_2) * 1.6 * kk;
    b.segment(p0 + o, p1 + o, 0.9 * kk, with_alpha(p.ptr_hi, 0.7), false);
}

/// A printed scale's words round a ring of radius `r` (board) at `(v, words)`.
#[allow(clippy::too_many_arguments)]
fn scale_words(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &AnulusInk,
    c: Pos2,
    r: f32,
    kk: f32,
    marks: &[(f32, &'static str)],
) {
    let aw = (r * 0.06).max(2.4);
    let at_r = (r + 5.0 + aw + 19.0) * kk;
    let mut w = Words::new(11.0, p.scale);
    w.face = Some((crate::kit::skin::Weight::Medium, true));
    for &(v, t) in marks {
        let q = part::at(c, at_r, part::ang(v));
        let h = 11.0 * 1.7 * kk * s.t.text_scale;
        let rect = Rect::from_center_size(q, vec2(40.0 * kk, h));
        w.put_in(b, s, m.tk, rect, egui::Align::Center, Src::Str(t));
    }
}

/// The frequency's printed scale: 1, 10, 100, 1 k, 5 k on a log travel.
fn freq_norm(hz: f32) -> f32 {
    cantus_dsp::math::ln(hz.max(1.0)) / cantus_dsp::math::ln(5_000.0f32)
}

/// A knob's cell as the board draws it: its engraved name, the ring knob, the readout in
/// its well; the frequency's and the mix's printed scales.
#[allow(clippy::too_many_arguments)]
fn knob_face(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    p: &AnulusInk,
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
    let ink = if dim { p.dim } else { p.label };
    put_rel(
        &cond(11.0, ink, 0.12),
        b,
        s,
        m,
        g,
        rect,
        (g.c.0, g.label_y),
        g.rect.2,
        Align2::CENTER_CENTER,
        Src::Key(name),
    );
    if i == FREQ {
        for f in [2.0, 5.0, 20.0, 50.0, 200.0, 500.0, 2_000.0f32] {
            let a = part::ang(freq_norm(f));
            b.segment(
                part::at(c, (g.r + 9.0) * kk, a),
                part::at(c, (g.r + 13.0) * kk, a),
                kk,
                p.scale,
                false,
            );
        }
        for f in [1.0, 10.0, 100.0, 1_000.0, 5_000.0f32] {
            let a = part::ang(freq_norm(f));
            b.segment(
                part::at(c, (g.r + 9.0) * kk, a),
                part::at(c, (g.r + 16.0) * kk, a),
                1.3 * kk,
                p.scale,
                false,
            );
        }
        let marks = [
            (0.0, "1"),
            (freq_norm(10.0), "10"),
            (freq_norm(100.0), "100"),
            (freq_norm(1_000.0), "1 k"),
            (1.0, "5 k"),
        ];
        scale_words(b, s, m, p, c, g.r, kk, &marks);
    } else if i == MIX {
        scale_words(
            b,
            s,
            m,
            p,
            c,
            g.r,
            kk,
            &[(0.0, "0"), (0.5, "50"), (1.0, "100")],
        );
    }
    ring_knob(b, c, g.r, kl.value, kl.default, g.ticks, p, kk, dim);
    if (st.hovered || st.active) && !dim {
        b.circle_stroke(c, (g.r + 0.5) * kk, kk, with_alpha(p.acc, 0.55));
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
        unit_size: (g.num * 0.8).max(11.0),
    };
    bd::readout(b, s, m, well, well.center().x + 3.0 * kk, l.value, &ink);
    let aw = (g.r * 0.06).max(2.4);
    bd::marks(b, c, (g.r + 5.0 + aw + 8.0) * kk, s, st, l);
}

/// Cell `i`'s well on screen (the painter's view of [`well_at`]).
fn well_at_dyn(i: usize, rect: Rect) -> Rect {
    let g = &GEO[i];
    let kk = rect.width() / g.rect.2;
    Rect::from_min_size(
        rel(g, rect, g.well.0, g.well.1),
        vec2(g.well.2, g.well.3) * kk,
    )
}

/// One knob: its cell over the board's rect, painted by [`knob_face`].
#[allow(clippy::too_many_arguments)]
fn one_knob(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &AnulusInk,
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

/// The knobs outside the LFO's greyed group: Frequency, Stereo phase, Swing, Mix, Output.
#[allow(clippy::too_many_arguments)]
fn knobs(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &AnulusInk,
    _a: &AnulusSettings,
    hits: &mut Hits,
) {
    hits.freq = one_knob(
        host,
        ui,
        s,
        m,
        p,
        FREQ,
        "freq",
        "fx.anulus.freq",
        &modfx::hz_pill,
        well_at::<FREQ>,
    );
    hits.spread = one_knob(
        host,
        ui,
        s,
        m,
        p,
        SPREAD,
        "spread",
        "modfx.p.spread",
        &modfx::deg_pill,
        well_at::<SPREAD>,
    );
    hits.swing = one_knob(
        host,
        ui,
        s,
        m,
        p,
        SWING,
        "lfo",
        "fx.anulus.lfo.short",
        &super::st_pill,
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
        "fx.anulus.mix",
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
        "fx.anulus.out",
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
    p: &AnulusInk,
    hits: &mut Hits,
) {
    let (key, name, pill): (_, _, controls::Pill<'_>) = if modfx::synced(host) {
        ("div", "modfx.p.div", &modfx::div_pill)
    } else {
        ("rate", "modfx.p.rate", &modfx::hz_pill)
    };
    hits.rate = one_knob(host, ui, s, m, p, RATE, key, name, pill, well_at::<RATE>);
}

/// A key on a panel: the accent's gradient when chosen, the panel's key otherwise; its
/// glyph (drawn by `glyph` in the ink given) and, under it, its word.
#[allow(clippy::too_many_arguments)]
fn key_face(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &AnulusInk,
    (x, y, w, h): (f32, f32, f32, f32),
    st: State,
    glyph: &dyn Fn(&mut Brush, Rect, egui::Color32),
    gh: f32,
    word: Option<Src<'_>>,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    let on = st.lit;
    if on {
        b.rrect(r, 3.0 * k, Fill::V(mix(p.acc, p.white, 0.18), p.acc));
    } else {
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
        b.hline(
            r.left() + 3.0 * k,
            r.right() - 3.0 * k,
            r.top() + k,
            0.8 * k,
            with_alpha(p.white, 0.10),
        );
    }
    b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.edge);
    let mut ink = if on { p.on_ink } else { p.key_ink };
    if st.disabled {
        ink = with_alpha(ink, 0.45);
    }
    let gy = if word.is_some() {
        y + h * 0.38
    } else {
        y + h * 0.5
    };
    let gw = w * 0.5;
    glyph(b, m.r(x + w * 0.5 - gw * 0.5, gy - gh * 0.5, gw, gh), ink);
    if let Some(word) = word {
        let mut words = cond(11.0, ink, 0.04);
        words.caps = false;
        words.put(
            b,
            s,
            m,
            (x + w * 0.5, y + h - 8.0),
            w - 4.0,
            Align2::CENTER_CENTER,
            word,
        );
    }
    if st.focused {
        crate::kit::focus_ring(b, r, 3.0 * k, s);
    }
}

/// One period of the carrier's wave as a glyph (the DSP's own wave, so the glyph is the
/// sound's).
fn wave_glyph(b: &mut Brush, r: Rect, wave: Wave, ink: egui::Color32, k: f32) {
    const N: usize = 41;
    let mut pts = [Pos2::ZERO; N];
    for (j, q) in pts.iter_mut().enumerate() {
        let ph = j as f64 / (N - 1) as f64;
        let v = cantus_dsp::anulus::carrier(wave, ph.min(0.9999), 1e-4);
        *q = pos2(
            r.left() + r.width() * ph as f32,
            r.center().y - v * r.height() * 0.5,
        );
    }
    b.polyline(&pts, 1.6 * k, ink);
}

/// The carrier's three waves as keys with their names.
#[allow(clippy::too_many_arguments)]
fn waves(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &AnulusInk,
    a: &AnulusSettings,
    hits: &mut Hits,
) {
    let now = a.wave as usize;
    let name = frame::tr("fx.anulus.wave");
    let all = [Wave::Sine, Wave::Triangle, Wave::Square];
    for (i, wave) in all.into_iter().enumerate() {
        let bx = (35.0 + i as f32 * 69.0, 394.0, 62.0, 46.0);
        let r = m.r(bx.0, bx.1, bx.2, bx.3);
        hits.waves[i] = r;
        let on = i == now;
        let resp = ui.interact(r, ui.id().with(("anulus-wave", i)), Sense::click());
        let key = super::WAVE_KEYS[i];
        let word = frame::tr(key);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let st = State::of(&resp, false).lit(on);
        let k = m.k;
        with_brush(ui.painter(), |b| {
            let glyph = |b: &mut Brush, g: Rect, ink| wave_glyph(b, g, wave, ink, k);
            key_face(b, s, m, p, bx, st, &glyph, 12.0, Some(Src::Key(key)));
        });
        let learnt = controls::stepped_offer(ui, s, host, "wave", name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set("wave", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(
                ui.ctx(),
                word,
                frame::tr("face.anulus.wave_tip"),
                Caps::NONE,
            );
        }
    }
}

/// The clock on a rocker: Free beside Sync, the pressed half sunk, its word lit.
fn clock(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &AnulusInk,
    hits: &mut Hits,
) {
    let k = m.k;
    let synced = modfx::synced(host);
    let (x, y, w, h) = (264.0, 282.0, 124.0, 26.0);
    let half = w * 0.5;
    let name = frame::tr("modfx.p.sync");
    let keys = [
        ("face.anulus.free", "face.anulus.free_tip"),
        ("face.anulus.sync", "face.anulus.sync_tip"),
    ];
    let enabled = ui.is_enabled();
    with_brush(ui.painter(), |b| {
        let house = m.r(x - 3.0, y - 3.0, w + 6.0, h + 6.0);
        b.rrect(house, 5.0 * k, Fill::Solid(mix(p.panel1, p.black, 0.55)));
        b.rrect_stroke(house, 5.0 * k, 0.8 * k, p.edge);
    });
    for (i, (key, tip)) in keys.into_iter().enumerate() {
        let r = m.r(x + i as f32 * half + 1.0, y + 1.0, half - 2.0, h - 2.0);
        hits.clock[i] = r;
        let down = (i == 1) == synced;
        let resp = ui.interact(r, ui.id().with(("anulus-clock", i)), Sense::click());
        let word = frame::tr(key);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, down, word)
        });
        let st = State::of(&resp, false).lit(down);
        with_brush(ui.painter(), |b| {
            let lift = if st.hovered && !down && enabled {
                0.06
            } else {
                0.0
            };
            let top = mix(p.key0, p.white, if down { 0.0 } else { 0.10 + lift });
            let bot = mix(p.key1, p.black, if down { p.rock_d } else { 0.0 });
            let fill = if down {
                Fill::V(bot, top)
            } else {
                Fill::V(top, bot)
            };
            b.rrect(r, 3.0 * k, fill);
            let mut ink = if down { p.acc_t } else { p.key_ink };
            if !enabled {
                ink = with_alpha(ink, 0.45);
            }
            cond(11.0, ink, 0.08).put(
                b,
                s,
                m,
                (x + half * (i as f32 + 0.5), y + h * 0.5 + 4.0),
                half - 6.0,
                Align2::CENTER_CENTER,
                Src::Key(key),
            );
            if st.focused {
                crate::kit::focus_ring(b, r, 3.0 * k, s);
            }
        });
        let learnt = controls::stepped_offer(ui, s, host, "sync", name, &resp);
        if resp.clicked() && !down && !learnt {
            host.set("sync", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), word, frame::tr(tip), Caps::NONE);
        }
    }
    with_brush(ui.painter(), |b| {
        let xx = m.p(x + half, 0.0).x;
        b.vline(
            xx,
            m.p(0.0, y + 3.0).y,
            m.p(0.0, y + h - 3.0).y,
            k,
            with_alpha(p.black, 0.6),
        );
    });
}

/// The LFO's six shapes as keys, two rows of three; the chosen one lit.
fn shapes(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &AnulusInk,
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
        let bx = (
            260.0 + (i % 3) as f32 * 45.0,
            352.0 + (i / 3) as f32 * 35.0,
            42.0,
            30.0,
        );
        let r = m.r(bx.0, bx.1, bx.2, bx.3);
        hits.shapes[i] = r;
        let on = i == now;
        let resp = ui.interact(r, ui.id().with(("anulus-shape", i)), Sense::click());
        let word = frame::tr(modfx::SHAPE_KEYS[i]);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let st = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            let glyph = |b: &mut Brush, g: Rect, ink| shape_glyph(b, g, shape, ink, k);
            key_face(b, s, m, p, bx, st, &glyph, 11.0, None);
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
fn shape_glyph(b: &mut Brush, r: Rect, shape: Shape, ink: egui::Color32, k: f32) {
    let (x0, x1, cx) = (r.left(), r.right(), r.center().x);
    let (yt, yb, cy) = (r.top(), r.bottom(), r.center().y);
    let w = r.width();
    let mut pts = [Pos2::ZERO; 41];
    let n = match shape {
        Shape::Sine => {
            for (j, q) in pts.iter_mut().enumerate() {
                let t = j as f32 / 40.0;
                let v = cantus_dsp::math::sin(std::f32::consts::TAU * t);
                *q = pos2(x0 + w * t, cy - r.height() * 0.5 * v);
            }
            41
        }
        Shape::Triangle => {
            pts[..4].copy_from_slice(&[
                pos2(x0, cy),
                pos2(x0 + w * 0.25, yt),
                pos2(x0 + w * 0.75, yb),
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
                let (xa, xb) = (x0 + w * i as f32 / 5.0, x0 + w * (i + 1) as f32 / 5.0);
                let y = cy - l * r.height() * 0.5;
                pts[2 * i] = pos2(xa, y);
                pts[2 * i + 1] = pos2(xb, y);
            }
            10
        }
    };
    b.polyline(&pts[..n], 1.6 * k, ink);
}
