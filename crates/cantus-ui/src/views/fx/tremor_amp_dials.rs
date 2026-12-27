//! The amplifier's dials (round 51): Speed (in Hz, or in note values with the song's clock),
//! Intensity as the hero, Stereo and Edge on the plate; Crossover, Swing, Start and Output on
//! the rear one — each a fluted black knob in its printed scale, its readout in a well.

use super::super::super::board::{self as bd, Map, Words};
use super::super::super::host::FxHost;
use super::super::super::{controls, modfx};
use super::{bloom, synced};
use super::{Brush, Fill, Hits, Mode, Pos2, Rect, Style, TremorInk, TremorSettings};
use crate::kit::board::{self as part, ang, at};
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::State;
use cantus_dsp::math;
use egui::{vec2, Align2};
use std::f32::consts::TAU;

/// The wells' top on the plate, and every well's height.
pub(super) const WELL: f32 = 480.0;
const WELL_H: f32 = 22.0;

/// A dial's place on the board.
#[derive(Copy, Clone)]
pub(super) struct Seat {
    /// Its centre and its knob's radius.
    pub(super) c: (f32, f32),
    r: f32,
    /// Its well: its middle, its top, its width.
    well: (f32, f32, f32),
    /// Its cell: left, top, width, height (its scale's words and its well are whole in it).
    cell: (f32, f32, f32, f32),
}

/// A dial on the plate, on its centre line, its cell from `x0` to `x1`.
const fn front(x: f32, r: f32, well: f32, x0: f32, x1: f32) -> Seat {
    Seat {
        c: (x, 408.0),
        r,
        well: (x, WELL, well),
        cell: (x0, 342.0, x1 - x0, 160.0),
    }
}

/// A dial on the rear plate, its group round `x`.
const fn behind(x: f32) -> Seat {
    Seat {
        c: (x - 48.0, 563.0),
        r: 18.0,
        well: (x + 30.0, 564.0, 76.0),
        cell: (x - 78.0, 530.0, 148.0, 60.0),
    }
}

const SPEED: Seat = front(366.0, 38.0, 84.0, 292.0, 430.0);
const DEPTH: Seat = front(506.0, 50.0, 96.0, 430.0, 582.0);
const STEREO: Seat = front(632.0, 28.0, 74.0, 582.0, 682.0);
const EDGE: Seat = front(925.0, 28.0, 74.0, 875.0, 975.0);
pub(super) const XOVER: Seat = behind(115.0);
pub(super) const SWING: Seat = behind(333.0);
pub(super) const START: Seat = behind(571.0);
pub(super) const OUTPUT: Seat = behind(837.0);

impl Seat {
    fn on(&self, m: &Map) -> Rect {
        let (x, y, w, h) = self.cell;
        m.r(x, y, w, h)
    }

    /// The well in the dial's cell: where its value is typed.
    fn value(&self, rect: Rect) -> Rect {
        let (x, y, w, _) = self.cell;
        let (cx, top, wide) = self.well;
        let k = rect.width() / w;
        let corner = rect.min + vec2(cx - 0.5 * wide - x, top - y) * k;
        Rect::from_min_size(corner, vec2(wide, WELL_H) * k)
    }
}

/// Where a dial's value is typed: one function a seat, as the kit's cell asks for it.
macro_rules! values {
    ($($name:ident: $seat:ident),* $(,)?) => {
        $(fn $name(rect: Rect, _s: &Style) -> Rect {
            $seat.value(rect)
        })*
    };
}
values!(
    speed_value: SPEED,
    depth_value: DEPTH,
    stereo_value: STEREO,
    edge_value: EDGE,
    xover_value: XOVER,
    swing_value: SWING,
    start_value: START,
    output_value: OUTPUT,
);

/// A dial's printed scale: how many marks, every how many a long one, the words, and where
/// its value's arc starts.
struct Scale<'a> {
    marks: usize,
    long: usize,
    words: &'a [(f32, &'a str)],
    from: f32,
    /// The size of the readout.
    size: f32,
}

impl Default for Scale<'_> {
    fn default() -> Self {
        Scale {
            marks: 11,
            long: 5,
            words: &[],
            from: 0.0,
            size: 13.0,
        }
    }
}

/// A dial as the board draws it: its scale, its arc, its knob, its readout, and the marks
/// every board knob carries (4 points clear of the words). Dim when it is not used now.
#[allow(clippy::too_many_arguments)]
fn paint_dial(
    b: &mut Brush,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    p: &TremorInk,
    m: &Map,
    seat: &Seat,
    scale: &Scale<'_>,
) {
    let Some(look) = bd::look(l) else {
        return;
    };
    let (k, r, dim) = (m.k, seat.r, st.disabled);
    let large = r > 24.0;
    let v = look.value.clamp(0.0, 1.0);
    let c = m.p(seat.c.0, seat.c.1);
    printed(b, s, m, p, seat, scale, dim);
    if (v - scale.from).abs() > 1e-3 {
        let (a, z) = (ang(v.min(scale.from)), ang(v.max(scale.from)));
        let rr = (r + 2.6) * k;
        let glow = if dim { 0.0 } else { bloom(p) };
        if glow > 0.0 {
            for (w, alpha) in [(9.0, 0.12), (6.0, 0.20)] {
                b.arc(c, rr, a, z, w * k, with_alpha(p.acc, alpha * glow), true);
            }
        }
        let w = if large { 3.0 } else { 2.4 };
        let ink = if dim { p.arc_dim } else { p.acc };
        b.arc(c, rr, a, z, w * k, ink, true);
    }
    knob(b, c, r * k, v, large, p, k);
    if (st.hovered || st.active) && !dim {
        b.circle_stroke(c, (r + 0.5) * k, k, with_alpha(p.acc, 0.55));
    }
    readout(b, s, m, p, seat, scale.size, l.value, dim);
    bd::marks(b, c, (r + 4.0) * k, s, st, l);
}

/// The scale round a dial: long even marks, short ones between, each word set out by its own
/// half width.
fn printed(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TremorInk,
    seat: &Seat,
    scale: &Scale<'_>,
    dim: bool,
) {
    let (k, r) = (m.k, seat.r);
    let o = m.p(seat.c.0, seat.c.1);
    let ink = if dim { p.mark_dim } else { p.mark };
    let far = if r > 24.0 { 12.5 } else { 10.5 };
    for i in 0..scale.marks {
        let a = ang(i as f32 / (scale.marks - 1) as f32);
        let (reach, w, ink) = if i % scale.long == 0 {
            (far, 1.5, ink)
        } else {
            (8.5, 1.0, with_alpha(ink, 0.6))
        };
        let (near, far) = (at(o, (r + 6.0) * k, a), at(o, (r + reach) * k, a));
        b.segment(near, far, w * k, ink, false);
    }
    let words = Words::new(11.0, p.dim).mono_strong();
    for (mark, text) in scale.words {
        let (sn, cs) = math::sin_cos(ang(*mark));
        let hw = 0.3 * words.size * text.chars().count() as f32;
        let rr = r + 15.5 + cs.abs() * hw + sn.abs() * 4.6;
        let to = (seat.c.0 + rr * cs, seat.c.1 + rr * sn + 4.0);
        let mid = Align2::CENTER_CENTER;
        words.put(b, s, m, to, 2.0 * hw + 10.0, mid, Src::Str(text));
    }
}

/// The black fluted knob at `v`: its flutes each a groove with its lit edge, a dished cap that
/// catches the light in two soft fans, one bright line to its edge.
fn knob(b: &mut Brush, c: Pos2, r: f32, v: f32, large: bool, p: &TremorInk, k: f32) {
    let up = |by: f32| mix(p.body, p.white, by);
    let down = |by: f32| mix(p.body, p.black, by);
    part::round_shadow(b, c, r, 2.0 * k, p.black, 0.6);
    let side = [(0.0, up(0.24)), (0.5, p.body), (1.0, down(0.5))];
    b.circle(c, r, Fill::Stops(&side));
    let n = ((r / k * 1.1) as usize).max(20);
    let turn = TAU / n as f32;
    let groove = with_alpha(p.black, 0.6);
    for i in 0..n {
        let a = turn * (i as f32 + 0.5);
        let w = k.max(0.045 * r);
        b.segment(at(c, 0.83 * r, a), at(c, r - 0.5 * k, a), w, groove, false);
        let e = a + 0.42 * turn;
        let lit = with_alpha(p.white, 0.05 + 0.17 * (-math::sin(a)).max(0.0));
        b.segment(
            at(c, 0.84 * r, e),
            at(c, r - 0.9 * k, e),
            0.8 * k,
            lit,
            false,
        );
    }
    b.circle_stroke(c, r - 0.5 * k, k, with_alpha(p.black, 0.8));
    let cap = 0.80 * r;
    b.circle(c, cap, Fill::V(up(0.32), down(0.45)));
    let dish = cap - 1.4 * k;
    b.circle(c, dish, Fill::V(down(0.05), up(0.13)));
    if large {
        for mid in [-2.2f32, 0.94] {
            for (half, alpha) in [(0.5f32, 0.022), (0.28, 0.03)] {
                let mut fan = [c; 10];
                for (i, q) in fan.iter_mut().skip(1).enumerate() {
                    let a = mid + half * (i as f32 / 4.0 - 1.0);
                    *q = at(c, cap - 1.6 * k, a);
                }
                b.polygon(&fan, with_alpha(p.white, alpha));
            }
        }
    }
    let a = ang(v);
    let w = (2.2 * k).max(0.075 * r);
    let (from, to) = (at(c, 0.30 * r, a), at(c, r - 2.0 * k, a));
    let under = with_alpha(p.black, 0.45);
    b.segment(from, to, w + 1.6 * k, under, true);
    b.segment(from, to, w, p.pointer, true);
}

/// A sunken well, `wide` round `cx` from `top` down.
pub(super) fn well(b: &mut Brush, m: &Map, p: &TremorInk, cx: f32, top: f32, wide: f32) {
    let (k, radius) = (m.k, m.s(3.5));
    let r = m.r(cx - 0.5 * wide, top, wide, WELL_H);
    b.rrect(r, radius, Fill::Solid(p.well));
    b.rrect_stroke(r, radius, k, p.well_edge);
    let lit = with_alpha(p.white, if p.light { 0.8 } else { 0.10 });
    let (x0, x1) = (r.left() + m.s(4.0), r.right() - m.s(4.0));
    b.hline(x0, x1, r.bottom() + 0.6 * k, k, lit);
}

/// A value in its dial's well: the number and its unit set apart, the pair in the middle; a
/// degree as part of its number, a note value in the letters of a word.
#[allow(clippy::too_many_arguments)]
fn readout(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TremorInk,
    seat: &Seat,
    size: f32,
    text: &str,
    dim: bool,
) {
    let (cx, top, wide) = seat.well;
    well(b, m, p, cx, top, wide);
    let ink = if dim { p.dim } else { p.ink };
    let mid = Align2::CENTER_CENTER;
    let y = top + 0.5 * WELL_H;
    let (number, unit) = bd::split(text);
    if unit.is_empty() {
        let words = Words::new(size, ink).weight(Weight::Medium);
        words.put(b, s, m, (cx, y + 4.2), wide, mid, Src::Str(text));
        return;
    }
    let y = y + 0.35 * size;
    let big = Words::new(size, ink).mono_strong();
    if unit == "\u{b0}" {
        big.put(b, s, m, (cx, y), wide, mid, Src::Str(text));
        return;
    }
    let small = Words::new(11.0, p.dim).weight(Weight::Medium);
    let first = big.width(b, s, m, Src::Str(number));
    let both = first + 3.0 + small.width(b, s, m, Src::Str(unit));
    let x = cx - 0.5 * both;
    big.run(b, s, m, (x, y), Src::Str(number));
    small.run(b, s, m, (x + first + 3.0, y), Src::Str(unit));
}

/// Where `v` stands between `a` and `z`, by ratio.
fn by_ratio(v: f32, a: f32, z: f32) -> f32 {
    math::ln(v / a) / math::ln(z / a)
}

/// What a dial needs besides its seat: its parameter, its readout, where that is typed, its
/// scale, and the name and the reason when it is not used now.
struct Dial<'a> {
    key: &'static str,
    pill: controls::Pill<'a>,
    value: fn(Rect, &Style) -> Rect,
    scale: Scale<'a>,
    off: Option<(&'static str, &'static str)>,
}

/// The eight dials.
#[allow(clippy::too_many_arguments)]
pub(super) fn dials(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TremorInk,
    ts: &TremorSettings,
    hits: &mut Hits,
) {
    let mut dial = |ui: &mut egui::Ui, seat: &Seat, d: Dial<'_>| {
        let r = seat.on(m);
        let paint = |b: &mut Brush, _: Rect, s: &Style, st: State, l: &CellLook<'_>| {
            paint_dial(b, s, st, l, p, m, seat, &d.scale);
        };
        let (name, why) = d.off.unwrap_or(("modfx.greyed", "modfx.greyed.mode"));
        modfx::region_why(ui, r, d.off.is_none(), name, why, |ui| {
            bd::knob(ui, s, host, d.key, d.pill, r, d.value, &paint);
        });
        r
    };
    let sync = synced(ts);
    hits.speed = if sync {
        let words = [0usize, 3, 8, 11, 16].map(|i| (i as f32 / 16.0, modfx::div_word(i)));
        let d = Dial {
            key: "div",
            pill: &modfx::div_pill,
            value: speed_value,
            scale: Scale {
                marks: 17,
                long: 4,
                words: &words,
                ..Scale::default()
            },
            off: None,
        };
        dial(ui, &SPEED, d)
    } else {
        let hz = |v: f32| by_ratio(v, 0.05, 20.0);
        let words = [
            (0.0, "0.05"),
            (hz(0.2), "0.2"),
            (hz(1.0), "1"),
            (hz(5.0), "5"),
            (1.0, "20"),
        ];
        let d = Dial {
            key: "rate",
            pill: &modfx::hz_pill,
            value: speed_value,
            scale: Scale {
                marks: 21,
                words: &words,
                ..Scale::default()
            },
            off: None,
        };
        dial(ui, &SPEED, d)
    };
    let d = Dial {
        key: "depth",
        pill: &modfx::pct_pill,
        value: depth_value,
        scale: Scale {
            marks: 21,
            words: &[(0.0, "0"), (0.25, "25"), (0.75, "75"), (1.0, "100")],
            size: 14.0,
            ..Scale::default()
        },
        off: None,
    };
    hits.depth = dial(ui, &DEPTH, d);
    let d = Dial {
        key: "spread",
        pill: &modfx::deg_pill,
        value: stereo_value,
        scale: Scale {
            marks: 13,
            long: 3,
            words: &[(0.0, "0"), (0.5, "90"), (1.0, "180")],
            ..Scale::default()
        },
        off: None,
    };
    hits.spread = dial(ui, &STEREO, d);
    let flat = !ts.lfo.shape.has_edge();
    let d = Dial {
        key: "edge",
        pill: &modfx::pct_pill,
        value: edge_value,
        scale: Scale {
            words: &[(0.0, "0"), (0.5, "50"), (1.0, "100")],
            ..Scale::default()
        },
        off: flat.then_some(("modfx.p.edge", "modfx.greyed.edge")),
    };
    hits.edge = dial(ui, &EDGE, d);
    // The rear plate.
    let one = ts.mode != Mode::Harmonic;
    let d = Dial {
        key: "xover",
        pill: &modfx::hz_pill,
        value: xover_value,
        scale: Scale::default(),
        off: one.then_some(("fx.tremor.xover", "tremor.greyed.xover")),
    };
    hits.xover = dial(ui, &XOVER, d);
    let d = Dial {
        key: "swing",
        pill: &modfx::pct_pill,
        value: swing_value,
        scale: Scale::default(),
        off: (!sync).then_some(("modfx.p.swing", "modfx.greyed.swing")),
    };
    hits.swing = dial(ui, &SWING, d);
    let d = Dial {
        key: "offset",
        pill: &modfx::deg_pill,
        value: start_value,
        scale: Scale::default(),
        off: None,
    };
    hits.start = dial(ui, &START, d);
    let d = Dial {
        key: "out",
        pill: &modfx::level_pill,
        value: output_value,
        scale: Scale {
            from: 0.5,
            ..Scale::default()
        },
        off: None,
    };
    hits.out = dial(ui, &OUTPUT, d);
}
