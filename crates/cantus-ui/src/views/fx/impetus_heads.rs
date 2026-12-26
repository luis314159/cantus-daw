//! Impetus's knobs: a chicken head of black bakelite on a spun aluminium skirt, over its
//! printed scale, its value in the well under it (`tools/design/r51polish/impetus.py`,
//! `chicken`, `hero` and `small`). Two sizes, one recipe.

use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::ImpetusInk;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, State, Style};
use crate::views::fx::board::{self as bd, Map, Readout, Words};
use crate::views::fx::host::FxHost;
use crate::views::fx::modfx::{hz_pill, ms_pill};
use crate::views::fx::{board_parts as parts, dynfx};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Vec2};

/// The heads' centres' height, and a small one's radius and half its cell.
const AXIS: f32 = 455.0;
const SMALL: f32 = 26.0;
const HALF: f32 = 46.0;
const HERO: f32 = 74.0;
const WIDE: f32 = 104.0;
/// The cells round a head — their top and height, from a little over its name to its well's
/// foot (its value's rect is measured in it).
const HERO_CELL: (f32, f32) = (325.0, 267.0);
const SMALL_CELL: (f32, f32) = (390.0, 135.0);
const OUT_CELL: (f32, f32) = (57.0, 148.0);

/// A head: its parameter and name, where it stands, its scale and where its arc starts.
#[derive(Copy, Clone)]
pub(super) struct Head {
    key: &'static str,
    label: &'static str,
    /// Its centre and radius.
    at: (f32, f32, f32),
    /// Its name's baseline.
    name: f32,
    /// Half its cell's width, its top and its height, and where its well is in it.
    cell: (f32, (f32, f32)),
    well: fn(Rect, &Style) -> Rect,
    marks: &'static [(f32, &'static str)],
    ticks: usize,
    /// Where its arc starts; none for a head whose value is out of use.
    from: Option<f32>,
    /// How its value reads.
    read: fn(f32, &mut String),
}

impl Head {
    /// The same head with its arc from `from`.
    pub fn with_arc(mut self, from: Option<f32>) -> Head {
        self.from = from;
        self
    }
}

const SHARE: &[(f32, &str)] = &[
    (0.0, "\u{2212}100"),
    (0.25, "\u{2212}50"),
    (0.5, "0"),
    (0.75, "+50"),
    (1.0, "+100"),
];

pub(super) const ATTACK: Head = Head {
    key: "attack",
    label: "fx.impetus.attack",
    at: (142.0, AXIS, HERO),
    name: 343.0,
    cell: (WIDE, HERO_CELL),
    well: hero_well,
    marks: SHARE,
    ticks: 21,
    from: Some(0.5),
    read: dynfx::signed_pct,
};
pub(super) const SUSTAIN: Head = Head {
    key: "sustain",
    label: "fx.impetus.sustain",
    at: (858.0, AXIS, HERO),
    ..ATTACK
};
pub(super) const SPEED: Head = Head {
    key: "speed",
    label: "fx.impetus.speed",
    at: (294.0, AXIS, SMALL),
    name: 402.0,
    cell: (HALF, SMALL_CELL),
    well: small_well,
    marks: &[(0.0, "1"), (1.0, "50")],
    ticks: 11,
    from: Some(0.0),
    read: ms_pill,
};
pub(super) const LENGTH: Head = Head {
    key: "length",
    label: "fx.impetus.length",
    at: (706.0, AXIS, SMALL),
    marks: &[(0.0, "20"), (1.0, "1k")],
    ..SPEED
};
pub(super) const XOVER: Head = Head {
    key: "xover",
    label: "fx.impetus.xover",
    at: (500.0, AXIS, SMALL),
    marks: &[(0.0, "40"), (1.0, "8k")],
    from: None,
    read: hz_pill,
    ..SPEED
};
pub(super) const OUTPUT: Head = Head {
    key: "out",
    label: "fx.impetus.out",
    at: (929.0, 127.0, SMALL),
    name: 69.0,
    cell: (HALF, OUT_CELL),
    well: out_well,
    marks: &[(0.0, "\u{2212}24"), (0.5, "0"), (1.0, "+24")],
    ticks: 11,
    from: Some(0.5),
    read: parts::db_readout,
};

/// A well `w` × `h` whose top is at `y` of the board, in the cell `c` whose top is at `top`
/// and whose half is `half`.
fn well_in(c: Rect, (half, top): (f32, f32), y: f32, (w, h): (f32, f32)) -> Rect {
    let k = c.width() / (2.0 * half);
    let min = pos2(c.center().x - w * 0.5 * k, c.top() + (y - top) * k);
    Rect::from_min_size(min, vec2(w, h) * k)
}

fn hero_well(c: Rect, _s: &Style) -> Rect {
    well_in(c, (WIDE, HERO_CELL.0), 560.0, (104.0, 30.0))
}

fn small_well(c: Rect, _s: &Style) -> Rect {
    well_in(c, (HALF, SMALL_CELL.0), 501.0, (74.0, 22.0))
}

fn out_well(c: Rect, _s: &Style) -> Rect {
    well_in(c, (HALF, OUT_CELL.0), 181.0, (70.0, 22.0))
}

/// The head `q` as the kit's cell, painted as the board paints it; its cell on screen. Its
/// arc is `hue`, or — with none — the colour of what its own value does: lime adds, violet
/// takes away. `dim`: out of use, though it still turns.
#[allow(clippy::too_many_arguments)]
pub(super) fn head(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ImpetusInk,
    q: &Head,
    hue: Option<Color32>,
    dim: bool,
) -> Rect {
    let (half, (top, tall)) = q.cell;
    let rect = m.r(q.at.0 - half, top, 2.0 * half, tall);
    let paint = |b: &mut Brush, cell: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        face(b, cell, s, st, l, (m, p, q), (hue, dim));
    };
    bd::knob(ui, s, host, q.key, &q.read, rect, q.well, &paint);
    rect
}

/// A head's whole cell: its name, its scale, its arc, itself and its well.
fn face(
    b: &mut Brush,
    cell: Rect,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    (m, p, q): (&Map, &ImpetusInk, &Head),
    (hue, dim): (Option<Color32>, bool),
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let k = m.k;
    let (cx, cy, r) = q.at;
    let c = m.p(cx, cy);
    let hero = r > 50.0;
    let dim = dim || st.disabled;
    let label = if dim { p.dim } else { p.label };
    let name = if hero {
        parts::caps(15.0, label, 0.20)
    } else {
        parts::caps(11.5, label, 0.12)
    };
    let wide = if hero { 220.0 } else { 116.0 };
    let word = Src::Key(q.label);
    name.put(b, s, m, (cx, q.name), wide, Align2::CENTER_CENTER, word);
    scale(b, s, m, p, q, dim);
    // Lime adds, violet takes away.
    let more = kl.value >= q.from.unwrap_or(0.0) - 1e-4;
    let hue = hue.unwrap_or(if more { p.acc } else { p.sus });
    if let Some(from) = q.from {
        if (kl.value - from).abs() > 1e-3 && !dim {
            let a = part::ang(kl.value.min(from));
            let z = part::ang(kl.value.max(from));
            let at = (r + 1.8) * k;
            parts::bloom_arc(b, c, at, a, z, hue, p.glow, k);
            let w = if hero { 3.4 } else { 2.6 };
            b.arc(c, at, a, z, w * k, hue, true);
        }
    }
    skirt(b, c, r, p, k);
    if st.hovered || st.active {
        b.circle_stroke(c, (r * 0.66 + 1.0) * k, k, with_alpha(hue, 0.7));
    }
    bakelite(b, c, r, kl.value, p, k);
    let well = (q.well)(cell, s);
    let lip = with_alpha(p.white, if p.light { 0.8 } else { 0.10 });
    parts::well(b, well, p.well, p.well_edge, lip, k);
    let ink = if hero {
        let own = if more { p.acc_t } else { p.sus_t };
        Readout {
            value: if dim { p.dim } else { own },
            unit: mix(own, p.dim, 0.3),
            size: 20.0,
            unit_size: 14.0,
        }
    } else {
        Readout {
            value: if dim { p.dim } else { p.ink },
            unit: p.dim,
            size: 13.0,
            unit_size: 11.0,
        }
    };
    parts::reading(b, s, m, well, l.value, &ink);
    // The modulation's rings between the marks and the figures.
    let ring = if hero { 13.0 } else { 9.5 };
    bd::marks(b, c, (r + ring) * k, s, st, l);
}

/// The printed scale round a head: a longer mark every fifth, its figures clear of them.
fn scale(b: &mut Brush, s: &Style, m: &Map, p: &ImpetusInk, q: &Head, dim: bool) {
    let k = m.k;
    let (cx, cy, r) = q.at;
    let c = m.p(cx, cy);
    let hero = r > 50.0;
    let ink = if dim { p.scale_dim } else { p.scale };
    for i in 0..q.ticks {
        let a = part::ang(i as f32 / (q.ticks - 1) as f32);
        let (long, w, alpha) = match (i % 5 == 0, hero) {
            (true, true) => (14.0, 1.6, 1.0),
            (true, false) => (11.0, 1.6, 1.0),
            _ => (9.0, 1.0, 0.65),
        };
        let from = part::at(c, (r + 6.0) * k, a);
        let to = part::at(c, (r + long) * k, a);
        b.segment(from, to, w * k, with_alpha(ink, alpha), true);
    }
    let (size, off) = if hero { (12.0, 19.0) } else { (11.0, 14.5) };
    let figures = Words::new(size, ink).mono_strong();
    for (v, word) in q.marks {
        let way = Vec2::angled(part::ang(*v));
        let half = parts::width(b, s, m, &figures, Src::Str(word)) * 0.5;
        let far = r + off + way.x.abs() * half + way.y.abs() * size * 0.42;
        let at = (cx + way.x * far, cy + way.y * far + size * 0.36);
        let wide = half * 2.0 + 6.0;
        figures.put(b, s, m, at, wide, Align2::CENTER_CENTER, Src::Str(word));
    }
}

/// The skirt: spun aluminium, two soft glints across it.
fn skirt(b: &mut Brush, c: Pos2, r: f32, p: &ImpetusInk, k: f32) {
    let q = r * 0.66;
    part::round_shadow(b, c, q * k, (r * 0.06 + 1.5) * k, p.black, 0.55);
    let metal = [(0.0, p.skirt0), (0.5, p.skirt1), (1.0, p.skirt2)];
    b.circle(c, q * k, Fill::Stops(&metal));
    let fans = [(0.42, 0.10), (0.24, 0.12), (0.10, 0.16)];
    parts::glints(b, c, (q - 0.6) * k, &[-2.45, 0.70], &fans, p.white);
    let edge = [
        with_alpha(p.white, 0.75),
        with_alpha(p.white, 0.10),
        with_alpha(p.black, 0.35),
    ];
    parts::rim(b, c, (q - 0.5) * k, 1.2 * k, edge);
    b.circle_stroke(c, q * k, k, with_alpha(p.skirt_edge, 0.75));
    b.circle_stroke(c, q * 0.86 * k, 0.8 * k, with_alpha(p.ring, 0.35));
}

/// The points of a head's outline: its round back, and its blunt nose.
const BACK: usize = 29;
const OUTLINE: usize = BACK + 3;

/// A head's outline round `c`, `r` long to its nose at the angle `a` (screen), and its
/// back's centre and radius: a round back joined by tangents to the nose.
pub(super) fn outline(c: Pos2, r: f32, nose: f32, a: f32) -> ([Pos2; OUTLINE], Pos2, f32) {
    let (round, off) = (r * 0.41, r * 0.17);
    let back = part::at(c, off, a + std::f32::consts::PI);
    let phi = cantus_dsp::math::acos(round / (r + off));
    let tip = part::at(c, r, a);
    let across = Vec2::angled(a + std::f32::consts::FRAC_PI_2) * nose;
    let turn = std::f32::consts::TAU - 2.0 * phi;
    let pts = std::array::from_fn(|i| match i {
        0 => tip - across,
        // The nose is a curve whose handle is 0.9 of its half past the tip: its middle.
        1 => part::at(tip, nose * 0.45, a),
        2 => tip + across,
        _ => {
            let t = (i - 3) as f32 / (BACK - 1) as f32;
            part::at(back, round, a + phi + turn * t)
        }
    });
    (pts, back, round)
}

/// The head itself: black bakelite with a ridge, a hollow in its back and its white line.
fn bakelite(b: &mut Brush, c: Pos2, r: f32, v: f32, p: &ImpetusInk, k: f32) {
    let a = part::ang(v);
    let hero = r > 50.0;
    let nose = if hero { 3.4 } else { 2.2 };
    let (pts, back, round) = outline(c, r * k, nose * k, a);
    let drop = vec2(0.0, (r * 0.05 + 1.0) * k);
    for (far, alpha) in [(1.4, 0.16), (0.8, 0.26)] {
        let shade = pts.map(|q| q + drop * far);
        b.polygon(&shade, with_alpha(p.black, alpha));
    }
    let high = pts.iter().fold(f32::MAX, |y, q| y.min(q.y));
    let low = pts.iter().fold(f32::MIN, |y, q| y.max(q.y));
    // The board's middle stop is at four tenths of the way down; at half way it is this.
    let mid = mix(p.head1, p.head2, 1.0 / 6.0);
    let (from, to) = (pos2(c.x, high), pos2(c.x, low));
    parts::ramp_shape(b, &pts, from, to, [p.head0, mid, p.head2]);
    parts::outline(b, &pts, k, p.head_edge);
    let light = [0.30, 0.02, 0.0].map(|alpha| with_alpha(p.white, alpha));
    parts::rim(b, back, round * 0.93, 1.1 * k, light);
    b.circle(back, round * 0.60, Fill::V(p.hollow0, p.hollow1));
    b.circle(back, round * 0.55, Fill::V(p.dish0, p.dish1));
    let w = (r * 0.052).max(2.2) * k;
    let end = r - if hero { 5.0 } else { 3.5 };
    let (from, to) = (part::at(c, r * 0.20 * k, a), part::at(c, end * k, a));
    b.segment(from, to, w, p.line, true);
}
