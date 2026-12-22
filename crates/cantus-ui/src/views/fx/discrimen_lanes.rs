//! Discrimen as **two lanes** (round 51, second batch; ADR 0190's way; the approved board
//! `docs/round51/faces2/discrimen-A.png`, «Dos carriles»): a lab instrument's printed card
//! with a dual-beam scope (`discrimen_beams.rs`) — the transient above the dividing line,
//! the body below — and beside each lane its own controls on a printed card: Gain (the
//! hero), Comp, Tilt, Solo and its peak meter in the lane's colour. At the foot, Detection
//! (the mode, what it costs, Sensitivity and Length) and Output with the In and Out meters.
//!
//! The cards are the unit's in every theme (`skin::boards`'s three rooms); the scope and
//! the meters stay dark. Night's beams bloom with the light recipe's glow rings. Every
//! number is the unit's: its parameters and its telemetry, which stop with the sound
//! (ADR 0106).

use super::super::board::{self as bd, Map, Readout, Words};
use super::super::host::FxHost;
use super::super::modfx::{db_pill, ms_pill, pct_pill};
use super::super::{controls, frame};
use super::beams::{self, sans, Beams, Glass};
use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{night, DiscrimenInk, DiscrimenPal, DISCRIMEN_ROOMS};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_dsp::discrimen::{latency_for, tel, DiscrimenSettings, Listen};
use egui::{vec2, Align2, Color32, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    /// The knobs, in [`KNOBS`]' order.
    pub knobs: [Rect; 9],
    /// The detection's keys: Zero latency, Look-ahead.
    pub modes: [Rect; 2],
    /// The lanes' Solo keys: Transient, Body.
    pub solo: [Rect; 2],
    pub glass: Rect,
    /// The lanes' peak meters and the In/Out window.
    pub peaks: [Rect; 2],
    pub meters: Rect,
    /// The glass's live chips.
    pub drawn: beams::Drawn,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            knobs: [n; 9],
            modes: [n; 2],
            solo: [n; 2],
            glass: n,
            peaks: [n; 2],
            meters: n,
            drawn: beams::Drawn::default(),
        }
    }
}

/// The readings the face drew (dBFS; tests read them): the parts' peaks, In, Out.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Readings {
    pub transient: Option<f32>,
    pub body: Option<f32>,
    pub input: Option<f32>,
    pub output: Option<f32>,
    pub t_comp: f32,
    pub b_comp: f32,
}

/// What the face remembers between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    pub beams: Beams,
    pub readings: Readings,
    buf: String,
    /// When the picture or a reading last moved: the face asks for frames while the unit
    /// sounds and rests when it holds (a stopped song's units still run their blocks).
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

/// A knob's cell on the board: its rect, its knob's centre and radius, its name's
/// baseline and size, its well (width; under the knob), its printed scale.
#[derive(Copy, Clone, Debug)]
struct Geo {
    key: &'static str,
    name: &'static str,
    rect: (f32, f32, f32, f32),
    c: (f32, f32),
    r: f32,
    label_y: f32,
    label: f32,
    well: (f32, f32, f32, f32),
    marks: &'static [(f32, &'static str)],
    /// Which part's colour its arc wears: 0 transient, 1 body, 2 the unit's accent.
    part: usize,
}

const GAIN_MARKS: &[(f32, &str)] = &[
    (0.0, "\u{2212}24"),
    (0.25, ""),
    (0.5, ""),
    (0.75, ""),
    (1.0, "+24"),
];
const PCT_MARKS: &[(f32, &str)] = &[(0.0, "0"), (0.5, ""), (1.0, "100")];
const TILT_MARKS: &[(f32, &str)] = &[(0.0, "\u{2212}6"), (0.5, ""), (1.0, "+6")];
const LEN_MARKS: &[(f32, &str)] = &[(0.0, "1"), (1.0, "50")];

/// A lane's three knobs, `dy` down the board (the body's lane is 207 points under).
const fn lane(part: usize, dy: f32, keys: [&'static str; 3]) -> [Geo; 3] {
    [
        Geo {
            key: keys[0],
            name: "discrimen.k.gain",
            rect: (628.0, 80.0 + dy, 136.0, 158.0),
            c: (696.0, 159.0 + dy),
            r: 42.0,
            label_y: 93.0 + dy,
            label: 11.5,
            well: (658.0, 215.0 + dy, 76.0, 20.0),
            marks: GAIN_MARKS,
            part,
        },
        Geo {
            key: keys[1],
            name: "discrimen.k.comp",
            rect: (772.0, 120.0 + dy, 96.0, 118.0),
            c: (820.0, 179.0 + dy),
            r: 22.0,
            label_y: 133.0 + dy,
            label: 11.0,
            well: (790.0, 215.0 + dy, 60.0, 20.0),
            marks: PCT_MARKS,
            part,
        },
        Geo {
            key: keys[2],
            name: "discrimen.k.tilt",
            rect: (874.0, 120.0 + dy, 96.0, 118.0),
            c: (922.0, 179.0 + dy),
            r: 22.0,
            label_y: 133.0 + dy,
            label: 11.0,
            well: (892.0, 215.0 + dy, 60.0, 20.0),
            marks: TILT_MARKS,
            part,
        },
    ]
}

/// A foot knob at `cx`.
const fn foot(
    key: &'static str,
    name: &'static str,
    cx: f32,
    marks: &'static [(f32, &'static str)],
) -> Geo {
    Geo {
        key,
        name,
        rect: (cx - 50.0, 480.0, 100.0, 126.0),
        c: (cx, 544.0),
        r: 26.0,
        label_y: 494.0,
        label: 11.0,
        well: (cx - 33.0, 584.0, 66.0, 20.0),
        marks,
        part: 2,
    }
}

const T: [Geo; 3] = lane(0, 0.0, ["t.gain", "t.comp", "t.tilt"]);
const B: [Geo; 3] = lane(1, 207.0, ["b.gain", "b.comp", "b.tilt"]);

/// Every knob on the face: the transient's three, the body's three, Sensitivity, Length,
/// Output.
pub const KNOBS: [&str; 9] = [
    "t.gain", "t.comp", "t.tilt", "b.gain", "b.comp", "b.tilt", "sens", "speed", "out",
];

const GEO: [Geo; 9] = [
    T[0],
    T[1],
    T[2],
    B[0],
    B[1],
    B[2],
    foot("sens", "discrimen.k.sens", 380.0, PCT_MARKS),
    foot("speed", "discrimen.k.speed", 490.0, LEN_MARKS),
    foot("out", "fx.discrimen.out", 630.0, GAIN_MARKS),
];

/// How strong Night's bloom is: none in Slate and Paper, whole in Night.
fn bloom(_s: &Style) -> f32 {
    ((night(&crate::kit::tokens::current()) - 0.6) / 0.4).clamp(0.0, 1.0)
}

/// The readings now, when the unit has run.
fn readings(t: &[f32; 64], ds: &DiscrimenSettings) -> Readings {
    let live = t[tel::BLOCKS] > 0.0;
    let db = |i: usize| (live && t[i] > -150.0).then_some(t[i]);
    Readings {
        transient: db(tel::T_PEAK),
        body: db(tel::B_PEAK),
        input: db(tel::IN_PEAK),
        output: db(tel::OUT_PEAK),
        t_comp: if live && ds.transient.comp > 0.0 {
            t[tel::T_GR].max(0.0)
        } else {
            0.0
        },
        b_comp: if live && ds.body.comp > 0.0 {
            t[tel::B_GR].max(0.0)
        } else {
            0.0
        },
    }
}

/// Everything the face draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    t: &[f32; 64],
    ds: &DiscrimenSettings,
    sr: f32,
) {
    let m = Map::window(body);
    let s = super::super::modfx::body(s).scaled(m.k);
    let p = DiscrimenPal::pick(&DISCRIMEN_ROOMS, &crate::kit::tokens::current());
    let glow = bloom(&s);
    let fc = &mut st.lanes;
    let now = ui.ctx().input(|i| i.time);
    let moved = fc.beams.update(t, sr);
    let read = readings(t, ds);
    if moved || read != fc.readings {
        fc.moved_at = Some(now);
    } else if fc.moved_at.is_some_and(|at| now - at > STALE_S || now < at) {
        fc.moved_at = None;
    }
    fc.readings = read;
    fc.hits.glass = m.r(beams::GLASS.0, beams::GLASS.1, 588.0, 398.0);
    st.display = Some(fc.hits.glass);
    let lat_ms = latency_for(ds, sr) as f32 / sr.max(1.0) * 1000.0;
    with_brush(&ui.painter_at(body), |b| {
        deck(b, &m, &p, body, glow);
        let g = Glass {
            sweep: fc.beams.sweep.as_deref(),
            speed_ms: ds.speed_ms,
            t_comp: (ds.transient.comp > 0.0).then_some(read.t_comp),
            b_comp: (ds.body.comp > 0.0).then_some(read.b_comp),
            bloom: glow,
            buf: &mut fc.buf,
        };
        fc.hits.drawn = beams::paint(b, &s, &m, &p, g);
        for (i, (y0, name, colr)) in [
            (46.0, "discrimen.card.transient", p.mag_t),
            (253.0, "discrimen.card.body", p.teal_t),
        ]
        .into_iter()
        .enumerate()
        {
            title(b, &s, &m, &p, (640.0, y0 + 26.0), name, colr, Some(884.0));
            let (lv, beam) = if i == 0 {
                (read.transient, p.mag)
            } else {
                (read.body, p.teal)
            };
            fc.hits.peaks[i] = peak(b, &s, &m, &p, y0 + 46.0, lv, beam, &mut fc.buf);
        }
        title(
            b,
            &s,
            &m,
            &p,
            (30.0, 492.0),
            "discrimen.card.detect",
            p.dim,
            None,
        );
        note(b, &s, &m, &p, ds.look_ahead, lat_ms, &mut fc.buf);
        b.vline(
            b.snap_mid(m.p(558.0, 0.0).x),
            m.p(0.0, 480.0).y,
            m.p(0.0, 598.0).y,
            m.k,
            with_alpha(p.rule, 0.8),
        );
        fc.hits.meters = in_out(b, &s, &m, &p, read.input, read.output);
        sans(11.0, p.dim, Weight::SemiBold).caps(1.1).put(
            b,
            &s,
            &m,
            (972.0, 599.0),
            300.0,
            Align2::RIGHT_CENTER,
            Src::Key("face.discrimen.model"),
        );
    });
    let hits = &mut fc.hits;
    for (r, name, tip) in [
        (
            hits.glass,
            "discrimen.card.history",
            "face.discrimen.glass_tip",
        ),
        (
            hits.peaks[0],
            "discrimen.m.transient",
            "face.discrimen.peak_tip",
        ),
        (hits.peaks[1], "discrimen.m.body", "face.discrimen.peak_tip"),
        (
            hits.meters,
            "face.discrimen.levels",
            "face.discrimen.meters_tip",
        ),
        (
            hits.drawn.hits,
            "face.discrimen.hits",
            "face.discrimen.hits_tip",
        ),
        (
            hits.drawn.length,
            "discrimen.k.speed",
            "face.discrimen.length_tip",
        ),
        (
            hits.drawn.under,
            "face.discrimen.under",
            "face.discrimen.under_tip",
        ),
    ] {
        if ui.rect_contains_pointer(r) {
            hint::set_text(ui.ctx(), frame::tr(name), frame::tr(tip), Caps::NONE);
        }
    }
    for i in 0..GEO.len() {
        hits.knobs[i] = one_knob(host, ui, &s, &m, &p, i);
    }
    modes(host, ui, &s, &m, &p, ds, hits);
    solos(host, ui, &s, &m, &p, ds, hits, glow);
}

/// The printed deck, its three cards, and in Night the scope's light round its card.
fn deck(b: &mut Brush, m: &Map, p: &DiscrimenInk, body: Rect, glow: f32) {
    b.rect(b.snap_rect(body), Fill::Solid(p.deck));
    // The board's fibre is a fine speckle (`grain`, 900 flecks a tile), not a cloud: the
    // fine relief in the fibre's ink, faint (its shade would darken the stock).
    textures::lay(
        b,
        body,
        Tile::TolexFine,
        p.fib,
        if p.light { 0.16 } else { 0.18 },
    );
    if glow > 0.0 {
        b.rrect_soft(
            m.r(12.0, 44.0, 604.0, 414.0),
            8.0 * m.k,
            Fill::Solid(with_alpha(p.halo, 0.16 * glow)),
            8.0 * m.k,
        );
    }
    for (x0, y0, x1, y1) in [
        (14.0, 46.0, 614.0, 456.0),
        (624.0, 46.0, 986.0, 249.0),
        (624.0, 253.0, 986.0, 456.0),
        (14.0, 466.0, 986.0, 610.0),
    ] {
        card(b, m, p, x0, y0, x1, y1);
    }
}

/// A printed card: its shadow, the card stock with its fibre, the printer's corner marks
/// and its lit top edge.
#[allow(clippy::too_many_arguments)]
fn card(b: &mut Brush, m: &Map, p: &DiscrimenInk, x0: f32, y0: f32, x1: f32, y1: f32) {
    let k = m.k;
    let r = m.r(x0, y0, x1 - x0, y1 - y0);
    b.rrect(
        r.translate(vec2(0.0, 2.0 * k)),
        6.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    b.rrect(r, 6.0 * k, Fill::Solid(p.card));
    textures::lay_rounded(
        b,
        r,
        6.0 * k,
        Tile::TolexFine,
        mix(p.card, p.edge, 0.45),
        0.08,
    );
    b.rrect_stroke(r, 6.0 * k, k, p.edge);
    for (cx, cy, sx, sy) in [
        (x0, y0, 1.0, 1.0),
        (x1, y0, -1.0, 1.0),
        (x0, y1, 1.0, -1.0),
        (x1, y1, -1.0, -1.0),
    ] {
        let o = m.p(cx + sx * 5.0, cy + sy * 5.0);
        b.segment(o, m.p(cx + sx * 12.0, cy + sy * 5.0), k, p.rule, false);
        b.segment(o, m.p(cx + sx * 5.0, cy + sy * 12.0), k, p.rule, false);
    }
    b.hline(
        m.p(x0 + 6.0, 0.0).x,
        m.p(x1 - 6.0, 0.0).x,
        m.p(0.0, y0 + 0.8).y,
        0.8 * k,
        with_alpha(p.white, 0.07),
    );
}

/// A card's name: the stripe in its colour, the name in spaced capitals, a printed rule
/// after it to `rule_to`.
#[allow(clippy::too_many_arguments)]
fn title(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &DiscrimenInk,
    (x, y): (f32, f32),
    key: &'static str,
    colr: Color32,
    rule_to: Option<f32>,
) {
    b.rrect(m.r(x, y - 10.0, 3.0, 12.0), m.k, Fill::Solid(colr));
    let w = sans(11.5, p.label, Weight::SemiBold).caps(11.5 * 0.14);
    w.put(
        b,
        s,
        m,
        (x + 9.0, y),
        200.0,
        Align2::LEFT_CENTER,
        Src::Key(key),
    );
    if let Some(to) = rule_to {
        let from = x + 9.0 + beams::width(b, s, m, &w, Src::Key(key)) + 8.0;
        b.hline(
            m.p(from, 0.0).x,
            m.p(to, 0.0).x,
            b.snap_mid(m.p(0.0, y - 4.0).y),
            m.k,
            with_alpha(p.rule, 0.8),
        );
    }
}

/// A level's share of a −48 … 0 dBFS meter.
fn share(db: Option<f32>) -> f32 {
    db.map_or(0.0, |d| ((d + 48.0) / 48.0).clamp(0.0, 1.0))
}

/// `v` dBFS with a true minus and one decimal, or a dash.
fn dbfs(v: Option<f32>, buf: &mut String) {
    buf.clear();
    match v {
        Some(d) if d < -0.05 => {
            let _ = write!(buf, "\u{2212}{:.1}", -d);
        }
        Some(d) => {
            let _ = write!(buf, "{:.1}", d.max(0.0));
        }
        None => buf.push('\u{2014}'),
    }
}

/// A lane's peak: «PEAK», a short segment meter in the lane's colour, the number. Its rect.
#[allow(clippy::too_many_arguments)]
fn peak(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &DiscrimenInk,
    y: f32,
    level: Option<f32>,
    colr: Color32,
    buf: &mut String,
) -> Rect {
    let k = m.k;
    let (x0, x1) = (770.0, 972.0);
    sans(11.0, p.dim, Weight::SemiBold).caps(0.88).put(
        b,
        s,
        m,
        (x0, y + 10.0),
        40.0,
        Align2::LEFT_CENTER,
        Src::Key("face.discrimen.peak"),
    );
    let (mx0, mx1) = (x0 + 40.0, x1 - 88.0);
    let well = m.r(mx0, y, mx1 - mx0, 12.0);
    b.rrect(well, 2.0 * k, Fill::Solid(p.scope));
    b.rrect_stroke(well, 2.0 * k, 0.8 * k, p.black);
    const N: usize = 20;
    let lev = share(level);
    let sw = (mx1 - mx0 - 4.0) / N as f32;
    for i in 0..N {
        let on = (i + 1) as f32 / N as f32 <= lev + 1e-4;
        b.rrect(
            m.r(mx0 + 2.0 + i as f32 * sw, y + 2.0, sw - 1.6, 8.0),
            k,
            Fill::Solid(if on { colr } else { p.seg_off }),
        );
    }
    dbfs(level, buf);
    Words::new(12.0, p.ink).mono().put(
        b,
        s,
        m,
        (x1 - 30.0, y + 10.5),
        60.0,
        Align2::RIGHT_CENTER,
        Src::Str(buf),
    );
    sans(11.0, p.dim, Weight::Medium).put(
        b,
        s,
        m,
        (x1 - 27.0, y + 10.5),
        30.0,
        Align2::LEFT_CENTER,
        Src::Str("dBFS"),
    );
    m.r(x0, y - 2.0, x1 - x0, 16.0)
}

/// `template` with its `{}` filled by `value`, into `buf`.
fn fill(buf: &mut String, template: &str, value: std::fmt::Arguments<'_>) {
    buf.clear();
    match template.split_once("{}") {
        Some((a, z)) => {
            buf.push_str(a);
            let _ = buf.write_fmt(value);
            buf.push_str(z);
        }
        None => buf.push_str(template),
    }
}

/// What the detection mode costs, in two printed lines.
#[allow(clippy::too_many_arguments)]
fn note(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &DiscrimenInk,
    look: bool,
    lat_ms: f32,
    buf: &mut String,
) {
    let w = sans(11.0, p.dim, Weight::Medium);
    let (a, z) = if look {
        ("face.discrimen.note1.a", "face.discrimen.note1.b")
    } else {
        ("face.discrimen.note0.a", "face.discrimen.note0.b")
    };
    fill(buf, frame::tr(a), format_args!("{lat_ms:.1}"));
    w.put(
        b,
        s,
        m,
        (30.0, 557.0),
        262.0,
        Align2::LEFT_CENTER,
        Src::Str(buf),
    );
    w.put(
        b,
        s,
        m,
        (30.0, 574.0),
        262.0,
        Align2::LEFT_CENTER,
        Src::Key(z),
    );
}

/// The In and Out meters on a dark strip, their scale printed under it. Its rect.
fn in_out(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &DiscrimenInk,
    input: Option<f32>,
    output: Option<f32>,
) -> Rect {
    let k = m.k;
    let (x, y, w) = (708.0, 506.0, 264.0);
    let r = m.r(x, y, w, 50.0);
    b.rrect(r, 4.0 * k, Fill::Solid(p.scope));
    b.rrect_stroke(r, 4.0 * k, k, p.black);
    const N: usize = 32;
    let names = ["face.discrimen.m_in", "face.discrimen.m_out"];
    for (row, (lev, colr)) in [(input, p.m_in), (output, p.m_out)].into_iter().enumerate() {
        let yy = y + 8.0 + row as f32 * 20.0;
        sans(11.0, p.axis, Weight::SemiBold).caps(0.66).put(
            b,
            s,
            m,
            (x + 8.0, yy + 10.5),
            32.0,
            Align2::LEFT_CENTER,
            Src::Key(names[row]),
        );
        let lv = share(lev);
        let step = (w - 50.0) / N as f32;
        for i in 0..N {
            let on = (i + 1) as f32 / N as f32 <= lv + 1e-4;
            let c = if !on {
                p.seg_off
            } else if i >= N - 4 {
                p.hot
            } else {
                colr
            };
            b.rrect(
                m.r(x + 40.0 + i as f32 * step, yy + 1.0, step - 2.0, 11.0),
                k,
                Fill::Solid(c),
            );
        }
    }
    let scale = Words::new(11.0, p.scale).mono();
    for (f, t, align) in [
        (0.0, "\u{2212}48", Align2::LEFT_CENTER),
        (0.5, "\u{2212}24", Align2::CENTER_CENTER),
        (1.0, "0 dBFS", Align2::RIGHT_CENTER),
    ] {
        let xx = x + 40.0 + (w - 50.0) * f;
        scale.put(b, s, m, (xx, y + 67.0), 70.0, align, Src::Str(t));
    }
    r
}

/// A point of cell `g` in its rect on screen (the cell is the board's rect, scaled).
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

/// Cell `I`'s well: where its value is typed.
fn well_at<const I: usize>(rect: Rect, _s: &Style) -> Rect {
    well_of(I, rect)
}

const WELLS: [fn(Rect, &Style) -> Rect; 9] = [
    well_at::<0>,
    well_at::<1>,
    well_at::<2>,
    well_at::<3>,
    well_at::<4>,
    well_at::<5>,
    well_at::<6>,
    well_at::<7>,
    well_at::<8>,
];

/// The arc's colour of a knob of `part` (0 transient, 1 body, 2 the unit's accent).
fn arc_ink(p: &DiscrimenInk, part: usize) -> Color32 {
    match part {
        0 if !p.light => p.mag,
        0 => p.mag_t,
        1 => p.teal_t,
        _ => p.acc,
    }
}

/// The numbered dial (`KnobShape::Dial` on the board): ticks and numbers printed on the
/// card, the value's arc from `from` in the part's colour, a silver skirt with a firm edge
/// (so the whole dial reads on Paper's light card too) and its index, a black fluted cap
/// with a bright line. `r` and the scale `kk` in screen points per board point.
#[allow(clippy::too_many_arguments)]
fn dial(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &DiscrimenInk,
    c: Pos2,
    r: f32,
    v: f32,
    from: f32,
    marks: &[(f32, &str)],
    arc: Color32,
    kk: f32,
) {
    for i in 0..11 {
        let a = part::ang(i as f32 / 10.0);
        b.segment(
            part::at(c, (r + 5.0) * kk, a),
            part::at(c, (r + 8.0) * kk, a),
            kk,
            p.scale,
            false,
        );
    }
    let mut num = Words::new(11.0, p.scale);
    num.face = Some((Weight::Medium, true));
    for &(mv, t) in marks {
        let a = part::ang(mv);
        b.segment(
            part::at(c, (r + 5.0) * kk, a),
            part::at(c, (r + 10.0) * kk, a),
            1.4 * kk,
            p.scale,
            false,
        );
        if !t.is_empty() {
            let reach = r + 14.0 + t.chars().count() as f32 * 2.7 * 11.0 / 9.5;
            // The ends' words sit a little higher: clear of the value's pill below them.
            let lift = if !(0.1..=0.9).contains(&mv) { 2.5 } else { 0.0 };
            let q = part::at(c, reach * kk, a) - vec2(0.0, lift * kk);
            let h = 11.0 * 1.7 * kk * s.t.text_scale;
            let rect = Rect::from_center_size(q, vec2(40.0 * kk, h));
            num.put_in(b, s, m.tk, rect, egui::Align::Center, Src::Str(t));
        }
    }
    if (v - from).abs() > 1e-3 {
        let (a0, a1) = (part::ang(v.min(from)), part::ang(v.max(from)));
        b.arc(c, (r + 2.5) * kk, a0, a1, 2.6 * kk, arc, true);
    }
    let rr = r * kk;
    part::round_shadow(b, c + vec2(0.0, 1.5 * kk), rr, 2.5 * kk, p.black, 0.5);
    b.circle(c, rr, Fill::V(p.skirt0, p.skirt1));
    b.circle_stroke(c, rr - 0.7 * kk, 1.4 * kk, p.skirt_rim);
    let a = part::ang(v);
    b.segment(
        part::at(c, rr * 0.70, a),
        part::at(c, rr - 1.5 * kk, a),
        (r * 0.09).max(1.8) * kk,
        p.index,
        false,
    );
    let cr = rr * 0.64;
    b.circle(c, cr, Fill::V(mix(p.cap, p.white, 0.22), p.cap));
    let flutes = ((r * 0.64 * 1.3) as usize).max(16);
    for i in 0..flutes {
        let f = std::f32::consts::TAU * i as f32 / flutes as f32;
        b.segment(
            part::at(c, cr * 0.78, f),
            part::at(c, cr - 0.6 * kk, f),
            0.9 * kk,
            with_alpha(mix(p.cap, p.white, 0.18), 0.8),
            false,
        );
    }
    let spot = c + vec2(-0.1, -0.15) * (cr * 1.44);
    b.circle(c, cr * 0.72, Fill::Solid(p.cap));
    b.radial(
        Rect::from_center_size(c, egui::Vec2::splat(cr * 1.44)),
        spot,
        egui::Vec2::splat(cr * 0.9),
        &[
            (0.0, mix(p.cap, p.white, 0.18)),
            (1.0, with_alpha(p.cap, 0.0)),
        ],
        16,
    );
    b.segment(
        part::at(c, cr * 0.15, a),
        part::at(c, cr * 0.7, a),
        1.6 * kk,
        p.pointer,
        false,
    );
}

/// A knob's cell as the board draws it: its name, the dial, its readout in its well.
#[allow(clippy::too_many_arguments)]
fn knob_face(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    p: &DiscrimenInk,
    m: &Map,
    i: usize,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let g = &GEO[i];
    let kk = rect.width() / g.rect.2;
    let c = rel(g, rect, g.c.0, g.c.1);
    let dim = st.disabled;
    let words =
        sans(g.label, if dim { p.dim } else { p.label }, Weight::SemiBold).caps(g.label * 0.12);
    let lc = rel(g, rect, g.c.0, g.label_y - g.label * 0.36);
    let h = g.label * 1.7 * kk * s.t.text_scale;
    words.put_in(
        b,
        s,
        m.tk,
        Rect::from_center_size(lc, vec2(g.rect.2 * kk, h)),
        egui::Align::Center,
        Src::Key(g.name),
    );
    dial(
        b,
        s,
        m,
        p,
        c,
        g.r,
        kl.value,
        kl.default,
        g.marks,
        arc_ink(p, g.part),
        kk,
    );
    if (st.hovered || st.active) && !dim {
        b.circle_stroke(
            c,
            (g.r + 0.5) * kk,
            kk,
            with_alpha(arc_ink(p, g.part), 0.55),
        );
    }
    let well = well_of(i, rect);
    part::well(b, well, 3.0 * kk, p.well, p.well_edge, p.white, kk);
    let ink = Readout {
        value: if dim { p.dim } else { p.ink },
        unit: p.dim,
        size: 12.0,
        unit_size: 11.0,
    };
    bd::readout(b, s, m, well, well.center().x + 8.0 * kk, l.value, &ink);
    bd::marks(b, c, (g.r + 12.0) * kk, s, st, l);
}

/// Knob `i`: its cell over the board's rect, painted by [`knob_face`].
fn one_knob(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &DiscrimenInk,
    i: usize,
) -> Rect {
    let g = &GEO[i];
    let (x, y, w, h) = g.rect;
    let r = m.r(x, y, w, h);
    let pill: controls::Pill<'_> = match g.key {
        "t.comp" | "b.comp" | "sens" => &pct_pill,
        "speed" => &ms_pill,
        _ => &db_pill,
    };
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        knob_face(b, rect, s, st, l, p, m, i);
    };
    bd::knob(ui, s, host, g.key, pill, r, WELLS[i], &paint);
    r
}

/// A pill's trough: the card's pill colour sunk.
fn trough(p: &DiscrimenInk) -> Color32 {
    mix(p.pill, p.black, if p.light { 0.06 } else { 0.25 })
}

/// The detection's two keys in one trough: Zero latency, Look-ahead; the chosen one lit.
#[allow(clippy::too_many_arguments)]
fn modes(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &DiscrimenInk,
    ds: &DiscrimenSettings,
    hits: &mut Hits,
) {
    let k = m.k;
    let (x, y, w, h) = (30.0, 508.0, 250.0, 24.0);
    with_brush(ui.painter(), |b| {
        let r = m.r(x, y, w, h);
        b.rrect(r, h * 0.5 * k, Fill::Solid(trough(p)));
        b.rrect_stroke(r, h * 0.5 * k, 0.8 * k, p.well_edge);
    });
    let name = frame::tr("fx.discrimen.mode");
    let now = usize::from(ds.look_ahead);
    for (i, (key, tip)) in [
        ("discrimen.mode.0", "face.discrimen.mode0_tip"),
        ("discrimen.mode.1", "face.discrimen.mode1_tip"),
    ]
    .into_iter()
    .enumerate()
    {
        let cw = w / 2.0;
        let r = m.r(x + i as f32 * cw + 2.0, y + 2.0, cw - 4.0, h - 4.0);
        hits.modes[i] = r;
        let on = i == now;
        let resp = ui.interact(r, ui.id().with(("discrimen-mode", i)), Sense::click());
        let word = frame::tr(key);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let st = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            if on {
                b.rrect(
                    r,
                    (h - 4.0) * 0.5 * k,
                    Fill::V(mix(p.acc, p.white, 0.12), p.acc),
                );
            } else if st.hovered {
                b.rrect(
                    r,
                    (h - 4.0) * 0.5 * k,
                    Fill::Solid(with_alpha(p.label, 0.06)),
                );
            }
            let ink = if on { p.on_ink } else { p.label };
            sans(11.0, ink, Weight::SemiBold).put(
                b,
                s,
                m,
                (x + cw * (i as f32 + 0.5), y + h * 0.5 + 4.0),
                cw - 8.0,
                Align2::CENTER_CENTER,
                Src::Key(key),
            );
            if st.focused {
                crate::kit::focus_ring(b, r, (h - 4.0) * 0.5 * k, s);
            }
        });
        let learnt = controls::stepped_offer(ui, s, host, "mode", name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set("mode", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), word, frame::tr(tip), Caps::NONE);
        }
    }
}

/// Each lane's Solo key: its lamp lit in the lane's colour while only that part is heard;
/// a click on a lit one brings both back.
#[allow(clippy::too_many_arguments)]
fn solos(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &DiscrimenInk,
    ds: &DiscrimenSettings,
    hits: &mut Hits,
    glow: f32,
) {
    let k = m.k;
    let name = frame::tr("fx.discrimen.listen");
    for (i, (y0, colr, listen, tip)) in [
        (
            46.0,
            p.mag_t,
            Listen::Transient,
            "face.discrimen.solo_t_tip",
        ),
        (253.0, p.teal_t, Listen::Body, "face.discrimen.solo_b_tip"),
    ]
    .into_iter()
    .enumerate()
    {
        let (x, y, w, h) = (900.0, y0 + 13.0, 72.0, 20.0);
        let r = m.r(x, y, w, h);
        hits.solo[i] = r;
        let on = ds.listen == listen;
        let resp = ui.interact(r, ui.id().with(("discrimen-solo", i)), Sense::click());
        let word = frame::tr("face.discrimen.solo");
        resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, word));
        let st = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            let t = trough(p);
            let lift = if st.hovered { 0.06 } else { 0.0 };
            b.rrect(r, h * 0.5 * k, Fill::Solid(mix(t, p.label, lift)));
            b.rrect_stroke(r, h * 0.5 * k, 0.8 * k, p.well_edge);
            let c = m.p(x + 12.0, y + h * 0.5);
            if on && glow > 0.0 {
                crate::kit::light::glow(b, c, 12.0 * k, colr, glow);
            }
            b.circle(
                c,
                3.6 * k,
                Fill::Solid(if on { colr } else { mix(colr, t, 0.6) }),
            );
            sans(11.0, p.label, Weight::SemiBold).put(
                b,
                s,
                m,
                (x + 22.0, y + h * 0.5 + 4.0),
                w - 26.0,
                Align2::LEFT_CENTER,
                Src::Key("face.discrimen.solo"),
            );
            if st.focused {
                crate::kit::focus_ring(b, r, h * 0.5 * k, s);
            }
        });
        let learnt = controls::stepped_offer(ui, s, host, "listen", name, &resp);
        if resp.clicked() && !learnt {
            let to = if on { Listen::Both } else { listen };
            host.set("listen", to as usize as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), word, frame::tr(tip), Caps::NONE);
        }
    }
}
