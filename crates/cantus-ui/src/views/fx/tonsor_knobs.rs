//! Tonsor's knobs: a knurled black skirt with one white line and a spun silver cap set in
//! it, its scale printed round it on the carbon, its value in the well under it
//! (`tools/design/r51polish/tonsor.py`, `knob` and `well`).

use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::TonsorInk;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, State, Style};
use crate::views::fx::board::{self as bd, Map, Readout, Words};
use crate::views::fx::board_parts as parts;
use crate::views::fx::host::FxHost;
use egui::{pos2, vec2, Align2, Pos2, Rect, Vec2};
use std::fmt::Write as _;

/// The row the controls stand on: their names' baseline, their centres, and the cell round a
/// knob, from its top to its well's foot (its value's rect is measured in it).
pub(super) const NAME: f32 = 424.0;
pub(super) const AXIS: f32 = 495.0;
const CELL: (f32, f32) = (408.0, 178.0);
/// The wells: their top, and their height.
const WELL: (f32, f32) = (562.0, 22.0);

/// A knurled knob: its parameter and name, where it stands, its scale and where its arc
/// starts.
pub(super) struct Knob {
    key: &'static str,
    label: &'static str,
    /// Its centre's x, its radius, and half its cell's width.
    at: (f32, f32, f32),
    /// Its name's size and letter spacing (of the size), and its value's size.
    words: (f32, f32, f32),
    marks: &'static [(f32, &'static str)],
    minor: &'static [f32],
    from: f32,
    /// How its value reads.
    read: fn(f32, &mut String),
}

/// A width in dB: it has no sign.
fn width_readout(v: f32, b: &mut String) {
    let _ = write!(b, "{:.1} dB", v.max(0.0));
}

pub(super) const DRIVE: Knob = Knob {
    key: "drive",
    label: "fx.tonsor.drive",
    at: (96.0, 47.0, 60.0),
    words: (12.5, 0.14, 14.0),
    marks: &[
        (0.0, "\u{2212}12"),
        (1.0 / 3.0, "0"),
        (2.0 / 3.0, "+12"),
        (1.0, "+24"),
    ],
    minor: &[1.0 / 6.0, 0.5, 5.0 / 6.0],
    from: 1.0 / 3.0,
    read: parts::db_readout,
};
pub(super) const KNEE: Knob = Knob {
    key: "knee",
    label: "fx.tonsor.knee",
    at: (518.0, 31.0, 46.0),
    words: (11.5, 0.10, 13.0),
    marks: &[(0.0, "0"), (0.5, "6"), (1.0, "12")],
    minor: &[0.25, 0.75],
    from: 0.0,
    read: width_readout,
};
pub(super) const CEILING: Knob = Knob {
    key: "ceil",
    label: "fx.tonsor.ceil",
    at: (768.0, 38.0, 52.0),
    words: (12.5, 0.14, 14.0),
    marks: &[(0.0, "\u{2212}24"), (0.5, "\u{2212}12"), (1.0, "0")],
    minor: &[0.25, 0.75],
    from: 1.0,
    read: parts::db_readout,
};
pub(super) const OUTPUT: Knob = Knob {
    key: "out",
    label: "fx.tonsor.out",
    at: (931.0, 25.0, 42.0),
    words: (11.5, 0.10, 13.0),
    marks: &[(0.0, "\u{2212}24"), (0.5, "0"), (1.0, "+24")],
    minor: &[0.25, 0.75],
    from: 0.5,
    read: parts::db_readout,
};

/// A knob's well at its cell's foot, 28 points wider than half its cell.
fn value_rect(cell: Rect, _s: &Style) -> Rect {
    let kk = cell.height() / CELL.1;
    let w = cell.width() * 0.5 + 28.0 * kk;
    let y = cell.top() + (WELL.0 - CELL.0) * kk;
    let min = pos2(cell.center().x - w * 0.5, y);
    Rect::from_min_size(min, vec2(w, WELL.1 * kk))
}

/// The knob `q` as the kit's cell, painted as the board paints it; its cell on screen.
pub(super) fn knob(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TonsorInk,
    q: &Knob,
) -> Rect {
    let (cx, _, hw) = q.at;
    let rect = m.r(cx - hw, CELL.0, 2.0 * hw, CELL.1);
    let paint = |b: &mut Brush, cell: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        face(b, cell, s, st, l, (m, p, q));
    };
    bd::knob(ui, s, host, q.key, &q.read, rect, value_rect, &paint);
    rect
}

/// A knob's whole cell: its name, its scale, its arc, its metal and its well.
fn face(
    b: &mut Brush,
    cell: Rect,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    (m, p, q): (&Map, &TonsorInk, &Knob),
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let k = m.k;
    let (cx, r, hw) = q.at;
    let c = m.p(cx, AXIS);
    let live = |ink| if st.disabled { p.dim } else { ink };
    let (size, track, digits) = q.words;
    let name = parts::caps(size, live(p.label), track);
    let wide = 2.0 * hw + 12.0;
    let key = Src::Key(q.label);
    name.put(b, s, m, (cx, NAME), wide, Align2::CENTER_CENTER, key);
    for v in q.minor {
        let a = part::ang(*v);
        let (i, o) = (part::at(c, (r + 6.0) * k, a), part::at(c, (r + 9.5) * k, a));
        b.segment(i, o, k, with_alpha(p.scale, 0.7), false);
    }
    let figures = Words::new(11.0, p.scale).mono_strong();
    for (v, word) in q.marks {
        let a = part::ang(*v);
        let (i, o) = (
            part::at(c, (r + 6.0) * k, a),
            part::at(c, (r + 11.0) * k, a),
        );
        b.segment(i, o, 1.5 * k, p.scale, false);
        // The figure clear of its mark, whichever way it points.
        let half = parts::width(b, s, m, &figures, Src::Str(word)) * 0.5;
        let way = Vec2::angled(a);
        let far = r + 14.5 + way.x.abs() * half + way.y.abs() * 4.6;
        let at = (cx + way.x * far, AXIS + way.y * far + 4.0);
        let wide = half * 2.0 + 6.0;
        figures.put(b, s, m, at, wide, Align2::CENTER_CENTER, Src::Str(word));
    }
    if (kl.value - q.from).abs() > 1e-3 {
        let (a, z) = (kl.value.min(q.from), kl.value.max(q.from));
        let (a, z) = (part::ang(a), part::ang(z));
        let at = (r + 2.8) * k;
        parts::bloom_arc(b, c, at, a, z, p.orange, p.glow, k);
        b.arc(c, at, a, z, 3.0 * k, live(p.acc), true);
    }
    metal(b, c, r, kl.value, p, k);
    if st.hovered || st.active {
        b.circle_stroke(c, r * k, k, with_alpha(p.acc, 0.55));
    }
    let r_well = value_rect(cell, s);
    let lip = with_alpha(p.white, if p.light { 0.8 } else { 0.10 });
    parts::well(b, r_well, p.well, p.well_edge, lip, k);
    let ink = Readout {
        value: live(p.ink),
        unit: p.dim,
        size: digits,
        unit_size: 11.0,
    };
    parts::reading(b, s, m, r_well, l.value, &ink);
    // The modulation's ring between the marks and the figures.
    bd::marks(b, c, (r + 9.5) * k, s, st, l);
}

/// The knob's metal: a knurled black skirt with a white line, a spun silver cap set in it.
fn metal(b: &mut Brush, c: Pos2, r: f32, v: f32, p: &TonsorInk, k: f32) {
    part::round_shadow(b, c, r * k, (r * 0.06 + 1.0) * k, p.black, 0.55);
    let skirt = [(0.0, p.skirt0), (0.5, p.skirt1), (1.0, p.skirt2)];
    b.circle(c, r * k, Fill::Stops(&skirt));
    let n = (r * 2.1) as usize;
    let step = std::f32::consts::TAU / n as f32;
    let (inner, outer) = (r * 0.84 * k, (r - 0.9) * k);
    for i in 0..n {
        // Each ridge lit from above, a groove after it.
        let way = Vec2::angled((i as f32 + 0.5) * step);
        let up = (-way.y).max(0.0);
        let ridge = with_alpha(mix(p.knurl0, p.knurl1, 0.25 + 0.55 * up), 0.75);
        b.segment(c + way * inner, c + way * outer, 0.9 * k, ridge, false);
        let way = Vec2::angled((i as f32 + 1.0) * step);
        let groove = with_alpha(p.black, 0.7);
        b.segment(c + way * inner, c + way * outer, k, groove, false);
    }
    b.circle_stroke(c, (r - 0.5) * k, k, p.rim);
    b.circle(c, inner, Fill::V(p.dish0, p.dish1));
    let cap = r * 0.70;
    b.dot(c, (cap + 1.2) * k, p.seat);
    let silver = [(0.0, p.cap0), (0.5, p.cap1), (1.0, p.cap2)];
    b.circle(c, cap * k, Fill::Stops(&silver));
    let fans = [(0.5, 0.10), (0.3, 0.13), (0.12, 0.20)];
    parts::glints(b, c, (cap - 0.8) * k, &[-2.3, 0.84], &fans, p.white);
    let edge = [
        with_alpha(p.white, 0.9),
        with_alpha(p.white, 0.12),
        with_alpha(p.black, 0.3),
    ];
    parts::rim(b, c, (cap - 0.7) * k, 1.2 * k, edge);
    let a = part::ang(v);
    let w = (r * 0.075).max(2.4) * k;
    let (from, to) = (cap * 0.30 * k, (cap - 0.8) * k);
    b.segment(
        part::at(c, from, a),
        part::at(c, to, a),
        w,
        p.cap_ptr,
        false,
    );
    let (from, to) = ((cap + 1.4) * k, (r - 1.4) * k);
    let line = p.skirt_line;
    b.segment(part::at(c, from, a), part::at(c, to, a), w, line, false);
}
