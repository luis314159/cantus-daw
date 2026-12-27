//! The pitch ribbon's lower glass (round 51): the clock and the shape as keys, and the six
//! knobs — glass domes with one dot of light, each in a ring that fills and a printed scale,
//! its readout in a well: Rise under the rise, Rate under one cycle, Depth under its arrow.

use super::super::super::board::{self as bd, Map, Words};
use super::super::super::host::FxHost;
use super::super::super::{controls, frame, modfx};
use super::geo::{DEPTH_X, RATE_X, RISE_X};
use super::{halo, light, Hits, UNIT_GAP};
use super::{Brush, Fill, Pos2, Rect, State, Style, VibransInk};
use crate::kit::board::{self as part, ang, at};
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::focus_ring;
use crate::kit::hint::{self, Caps};
use crate::kit::text::Src;
use crate::kit::with_brush;
use cantus_dsp::math;
use egui::{vec2, Align2, Color32, Sense};
use std::f32::consts::TAU;
use std::fmt::Write as _;

/// The lower glass on the board.
const GLASS: (f32, f32, f32, f32) = (28.0, 368.0, 944.0, 228.0);
/// The names' baseline, the knobs' centre line and the wells'.
const NAMES: f32 = 414.0;
const CENTRE: f32 = 494.0;
const WELLS: f32 = 576.0;
/// A knob's cell: its top and its height (its scale's words and its well are whole in it).
const CELL: (f32, f32) = (417.0, 177.0);
/// The clock's keys and the shape's: left, top, width, height, and from one to the next.
const CLOCK: (f32, f32, f32, f32) = (40.0, 424.0, 60.0, 28.0);
const SHAPE: (f32, f32, f32, f32) = (40.0, 520.0, 60.0, 68.0);
const STEP: f32 = 64.0;

/// A knob's place on the board.
#[derive(Copy, Clone)]
struct Seat {
    /// Its centre across, and its ring's radius.
    x: f32,
    r: f32,
    /// Its cell: left and width.
    cell: (f32, f32),
    /// Its well's size, and its readout's.
    well: (f32, f32),
    size: f32,
}

const STEREO: Seat = small(218.0, 72.0);
const RISE: Seat = small(RISE_X, 78.0);
const MIX: Seat = Seat {
    cell: (772.0, 92.0),
    ..small(813.0, 72.0)
};
const OUTPUT: Seat = small(914.0, 78.0);
const RATE: Seat = Seat {
    x: RATE_X,
    r: 40.0,
    cell: (408.0, 170.0),
    well: (96.0, 26.0),
    size: 16.0,
};
const DEPTH: Seat = Seat {
    x: DEPTH_X,
    r: 50.0,
    cell: (600.0, 160.0),
    well: (112.0, 30.0),
    size: 20.0,
};

/// A small knob at `x`, its well `wide`.
const fn small(x: f32, wide: f32) -> Seat {
    Seat {
        x,
        r: 26.0,
        cell: (x - 48.0, 98.0),
        well: (wide, 24.0),
        size: 13.0,
    }
}

impl Seat {
    fn on(&self, m: &Map) -> Rect {
        m.r(self.cell.0, CELL.0, self.cell.1, CELL.1)
    }

    /// The well in the knob's cell: where its value is typed.
    fn value(&self, rect: Rect) -> Rect {
        let k = rect.width() / self.cell.1;
        let c = rect.min + vec2(self.x - self.cell.0, WELLS - CELL.0) * k;
        Rect::from_center_size(c, vec2(self.well.0, self.well.1) * k)
    }
}

/// Where a knob's value is typed: one function a seat, as the kit's cell asks for it.
macro_rules! values {
    ($($name:ident: $seat:ident),* $(,)?) => {
        $(fn $name(rect: Rect, _s: &Style) -> Rect {
            $seat.value(rect)
        })*
    };
}
values!(
    stereo_value: STEREO,
    rise_value: RISE,
    rate_value: RATE,
    depth_value: DEPTH,
    mix_value: MIX,
    output_value: OUTPUT,
);

/// The glass, the marks that tie it to the ribbon over it, its three heads and every name on it.
pub(super) fn plate(b: &mut Brush, s: &Style, m: &Map, p: &VibransInk) {
    let k = m.k;
    let (x, y, w, h) = GLASS;
    let r = m.r(x, y, w, h);
    b.rrect(r, m.s(4.0), Fill::V(p.gl0, p.gl1));
    b.rrect_stroke(r, m.s(4.0), 1.4 * k, p.lcd_edge);
    let (left, right) = (m.p(x + 4.0, 0.0).x, m.p(x + w - 4.0, 0.0).x);
    let lit = light(p, 0.09, 0.75);
    b.hline(left, right, m.p(0.0, y + 1.4).y, k, lit);
    for x in [RISE_X, RATE_X, DEPTH_X] {
        for (half, top, tip, ink) in [(8.0, -1.0, 8.5, p.lcd_edge), (5.0, 0.0, 6.0, p.acc)] {
            let notch = [
                m.p(x - half, y + top),
                m.p(x + half, y + top),
                m.p(x, y + tip),
            ];
            b.polygon(&notch, ink);
        }
    }
    for (x0, x1, key) in [
        (40.0, 264.0, "face.vibrans.motion"),
        (288.0, 746.0, "face.vibrans.vibrato"),
        (770.0, 960.0, "face.vibrans.output"),
    ] {
        let words = Words::new(11.5, p.label).strong().caps(1.955);
        let half = 0.5 * words.width(b, s, m, Src::Key(key)) + 12.0;
        let mid = 0.5 * (x0 + x1);
        words.run(b, s, m, (mid - half + 12.0, 391.0), Src::Key(key));
        let y = m.p(0.0, 387.0).y;
        for (from, to) in [(x0, mid - half), (mid + half, x1)] {
            let (from, to) = (m.p(from, 0.0).x, m.p(to, 0.0).x);
            b.hline(from, to, y, k, with_alpha(p.rule, 0.6));
        }
    }
    let name = Words::new(11.5, p.label).strong().caps(1.265);
    name.run(b, s, m, (40.0, NAMES), Src::Key("face.vibrans.clock"));
    name.run(b, s, m, (40.0, 508.0), Src::Key("face.vibrans.shape"));
    let rate = Words::new(12.0, p.label).strong().caps(1.32);
    let depth = Words::new(12.5, p.ink).strong().caps(1.625);
    for (words, seat, key) in [
        (name, STEREO, "face.vibrans.stereo"),
        (name, RISE, "face.vibrans.rise"),
        (rate, RATE, "face.vibrans.rate"),
        (depth, DEPTH, "face.vibrans.depth"),
        (name, MIX, "face.vibrans.mix"),
        (name, OUTPUT, "face.vibrans.out"),
    ] {
        let (at, mid) = ((seat.x, NAMES), Align2::CENTER_CENTER);
        words.put(b, s, m, at, 160.0, mid, Src::Key(key));
    }
}

/// What a key draws over its word: its shape, at the key's index, in the key's ink.
type KeyGlyph<'a> = &'a dyn Fn(&mut Brush, usize, Color32);

/// A row of keys for a stepped parameter: the chosen one lit in the accent, its word (and its
/// shape) on it.
struct Row<'a> {
    key: &'static str,
    at: (f32, f32, f32, f32),
    words: [&'static str; 2],
    tip: &'static str,
    /// What is drawn over the word, if anything.
    glyph: Option<KeyGlyph<'a>>,
}

/// Motion: the clock (free or with the song) and the shape.
pub(super) fn motion(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &VibransInk,
    hits: &mut Hits,
) {
    let clock = Row {
        key: "sync",
        at: CLOCK,
        words: ["face.vibrans.free", "face.vibrans.sync"],
        tip: "face.vibrans.clock_tip",
        glyph: None,
    };
    hits.clock = keys(host, ui, s, m, p, &clock);
    let wave = |b: &mut Brush, i: usize, ink: Color32| shape(b, m, i, ink);
    let shapes = Row {
        key: "shape",
        at: SHAPE,
        words: ["modfx.shape.0", "modfx.shape.1"],
        tip: "modfx.shape_tip",
        glyph: Some(&wave),
    };
    hits.shapes = keys(host, ui, s, m, p, &shapes);
}

/// The shape of key `i`: a sine, or a triangle.
fn shape(b: &mut Brush, m: &Map, i: usize, ink: Color32) {
    let (x, y, w, h) = SHAPE;
    let (x, y, w) = (x + i as f32 * STEP + 13.0, y + 0.36 * h, w - 26.0);
    let on = |(t, v): (f32, f32)| m.p(x + w * t, y - 9.0 * v);
    if i == 0 {
        let wave: [Pos2; 41] = std::array::from_fn(|j| {
            let t = j as f32 / 40.0;
            on((t, math::sin(TAU * t)))
        });
        b.polyline(&wave, 1.8 * m.k, ink);
    } else {
        let wave = [(0.0, 0.0), (0.25, 1.0), (0.75, -1.0), (1.0, 0.0)].map(on);
        b.polyline(&wave, 1.8 * m.k, ink);
    }
}

/// The keys of `row`; where each was drawn.
fn keys(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &VibransInk,
    row: &Row<'_>,
) -> [Rect; 2] {
    let k = m.k;
    let now = host.spec().get(row.key).round().max(0.0) as usize;
    let name = host
        .spec()
        .kind
        .param(row.key)
        .map_or("", |q| frame::tr(q.label_key));
    let (x0, y, w, h) = row.at;
    let mut out = [Rect::NOTHING; 2];
    for (i, key) in row.words.into_iter().enumerate() {
        let x = x0 + i as f32 * STEP;
        let r = m.r(x, y, w, h);
        out[i] = r;
        let on = i == now;
        let id = ui.id().with(("vibrans-keys", row.key, i));
        let resp = ui.interact(r, id, Sense::click());
        let word = frame::tr(key);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let st = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            let radius = m.s(4.0);
            if on {
                if p.glow > 0.0 {
                    let glow = Fill::Solid(with_alpha(p.acc, 0.35 * p.glow));
                    b.rrect_soft(r.expand(2.0 * k), m.s(6.0), glow, 8.0 * k);
                }
                b.rrect(r, radius, Fill::V(p.on0, p.on1));
            } else {
                b.rrect(r, radius, Fill::V(p.btn0, p.btn1));
                let edge = if st.hovered { p.label } else { p.well_edge };
                b.rrect_stroke(r, radius, k, edge);
                let (x0, x1) = (r.left() + 4.0 * k, r.right() - 4.0 * k);
                let lit = light(p, 0.12, 0.9);
                b.hline(x0, x1, r.top() + 1.4 * k, 0.8 * k, lit);
            }
            let ink = if on { p.on_ink } else { p.label };
            let (size, base) = match row.glyph {
                Some(glyph) => {
                    glyph(b, i, ink);
                    (11.0, y + h - 9.0)
                }
                None => (11.5, y + 0.5 * h + 4.1),
            };
            let words = Words::new(size, ink).strong();
            let at = (x + 0.5 * w, base);
            words.put(b, s, m, at, w, Align2::CENTER_CENTER, Src::Key(key));
            if st.focused {
                focus_ring(b, r, radius, s);
            }
        });
        let learnt = controls::stepped_offer(ui, s, host, row.key, name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set(row.key, i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), word, frame::tr(row.tip), Caps::NONE);
        }
    }
    out
}

/// A knob's printed scale: its words, how many short marks round it (0: only the words'), and
/// where its value's arc starts.
#[derive(Copy, Clone)]
struct Scale<'a> {
    words: &'a [(f32, &'a str)],
    marks: usize,
    from: f32,
}

/// A knob as the board draws it: its scale, its track and its value's arc, its dome, its
/// readout, and the marks every board knob carries.
#[allow(clippy::too_many_arguments)]
fn paint_dial(
    b: &mut Brush,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    p: &VibransInk,
    m: &Map,
    seat: &Seat,
    scale: &Scale<'_>,
) {
    let Some(look) = bd::look(l) else {
        return;
    };
    let (k, r) = (m.k, seat.r);
    let v = look.value.clamp(0.0, 1.0);
    let c = m.p(seat.x, CENTRE);
    printed(b, s, m, p, seat, scale);
    let wide = if r > 45.0 {
        5.0
    } else if r > 30.0 {
        4.0
    } else {
        3.4
    };
    b.arc(c, r * k, ang(0.0), ang(1.0), wide * k, p.track, true);
    if (v - scale.from).abs() > 1e-4 {
        let (a, z) = (ang(v.min(scale.from)), ang(v.max(scale.from)));
        if p.glow > 0.0 {
            for (more, alpha) in [(8.0, 0.18), (4.0, 0.30)] {
                let glow = with_alpha(p.acc, alpha * p.glow);
                b.arc(c, r * k, a, z, (wide + more) * k, glow, true);
            }
        }
        b.arc(c, r * k, a, z, wide * k, p.acc, true);
    }
    dome(b, p, c, r - 0.5 * wide - 4.0, v, r, k);
    if st.hovered || st.active {
        let ring = (r + 0.5 * wide + 1.0) * k;
        b.circle_stroke(c, ring, k, with_alpha(p.acc, 0.55));
    }
    readout(b, s, m, p, seat, l.value);
    bd::marks(b, c, (r + 4.0) * k, s, st, l);
}

/// The scale round a knob: a short mark each step, a longer one at each word, the word set out
/// by its own half width.
fn printed(b: &mut Brush, s: &Style, m: &Map, p: &VibransInk, seat: &Seat, scale: &Scale<'_>) {
    let (k, r) = (m.k, seat.r);
    let c = m.p(seat.x, CENTRE);
    if scale.marks > 0 {
        let ink = with_alpha(p.scale, 0.62);
        for i in 0..=scale.marks {
            let a = ang(i as f32 / scale.marks as f32);
            let (from, to) = (at(c, (r + 6.0) * k, a), at(c, (r + 9.0) * k, a));
            b.segment(from, to, k, ink, false);
        }
    }
    let words = Words::new(11.0, p.scale).mono_strong();
    for (mark, text) in scale.words {
        let a = ang(*mark);
        let (from, to) = (at(c, (r + 6.0) * k, a), at(c, (r + 11.0) * k, a));
        b.segment(from, to, 1.4 * k, p.scale, false);
        let (sn, cs) = math::sin_cos(a);
        let hw = 0.3 * words.size * text.chars().count() as f32;
        let rr = r + 15.0 + cs.abs() * hw + sn.abs() * 5.0;
        let to = (seat.x + rr * cs, CENTRE + rr * sn + 4.0);
        let mid = Align2::CENTER_CENTER;
        words.put(b, s, m, to, 2.0 * hw + 10.0, mid, Src::Str(text));
    }
}

/// The glass dome, `r` round (`ring` its ring's), at `v`: its shadow, its body lit from above
/// inside a rim, the light on its top, one dot toward the value.
fn dome(b: &mut Brush, p: &VibransInk, c: Pos2, r: f32, v: f32, ring: f32, k: f32) {
    let body = r * k;
    part::round_shadow(b, c, body, 2.0 * k, p.black, 0.8 * p.shade);
    let half = mix(p.body0, p.body1, 0.45);
    let rim = [
        (0.0, p.rim),
        (0.45, mix(half, p.rim, 0.25)),
        (1.0, mix(p.body1, p.black, 0.3)),
    ];
    b.circle(c, body, Fill::Stops(&rim));
    b.circle(c, body - 1.2 * k, Fill::V(p.body0, p.body1));
    let lit = Fill::V(with_alpha(p.white, 0.085), with_alpha(p.white, 0.0));
    b.circle(c, 0.80 * body, lit);
    let dot = at(c, 0.68 * body, ang(v));
    let size = if ring > 45.0 {
        4.6
    } else if ring > 30.0 {
        4.0
    } else {
        2.9
    };
    if p.glow > 0.0 {
        halo(b, dot, size * k, 6.0 * k, with_alpha(p.white, 0.7 * p.glow));
    }
    b.dot(dot, size * k, p.white);
}

/// A value in its knob's well: the number and its unit set apart, the pair in the middle; a
/// degree as part of its number.
fn readout(b: &mut Brush, s: &Style, m: &Map, p: &VibransInk, seat: &Seat, text: &str) {
    let k = m.k;
    let (w, h) = seat.well;
    let r = m.r(seat.x - 0.5 * w, WELLS - 0.5 * h, w, h);
    b.rrect(r, m.s(4.0), Fill::Solid(p.well));
    b.rrect_stroke(r, m.s(4.0), k, p.well_edge);
    let (x0, x1) = (r.left() + 4.0 * k, r.right() - 4.0 * k);
    b.hline(x0, x1, r.bottom() + k, k, light(p, 0.10, 0.7));
    let y = WELLS + 0.35 * seat.size;
    let big = Words::new(seat.size, p.ink).mono_strong();
    let (number, unit) = bd::split(text);
    if unit.is_empty() || unit == "\u{b0}" {
        let mid = Align2::CENTER_CENTER;
        big.put(b, s, m, (seat.x, y), w, mid, Src::Str(text));
        return;
    }
    let small = Words::new((seat.size - 2.0).max(11.0), p.dim);
    let first = big.width(b, s, m, Src::Str(number)) + UNIT_GAP;
    let from = seat.x - 0.5 * (first + small.width(b, s, m, Src::Str(unit)));
    big.run(b, s, m, (from, y), Src::Str(number));
    small.run(b, s, m, (from + first, y), Src::Str(unit));
}

fn cents_pill(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.0} ct");
}

/// The six knobs.
pub(super) fn dials(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &VibransInk,
    hits: &mut Hits,
) {
    type Value = fn(Rect, &Style) -> Rect;
    let synced = modfx::synced(host);
    let mut dial = |key: &'static str,
                    pill: controls::Pill<'_>,
                    seat: &Seat,
                    value: Value,
                    words: &[(f32, &str)],
                    marks: usize| {
        // The output's arc grows from 0 dB, the middle of its travel.
        let from = if key == "out" { 0.5 } else { 0.0 };
        let scale = Scale { words, marks, from };
        let r = seat.on(m);
        let paint = |b: &mut Brush, _: Rect, s: &Style, st: State, l: &CellLook<'_>| {
            paint_dial(b, s, st, l, p, m, seat, &scale);
        };
        bd::knob(ui, s, host, key, pill, r, value, &paint);
        r
    };
    let words = [(0.0, "0"), (0.5, "90"), (1.0, "180")];
    hits.spread = dial("spread", &modfx::deg_pill, &STEREO, stereo_value, &words, 4);
    let words = [(0.0, "0"), (0.5, "1\u{a0}s"), (1.0, "2\u{a0}s")];
    hits.rise = dial("rise", &modfx::ms_pill, &RISE, rise_value, &words, 4);
    hits.rate = if synced {
        let words = [0usize, 3, 8, 14, 16].map(|i| (i as f32 / 16.0, modfx::div_word(i)));
        dial("div", &modfx::div_pill, &RATE, rate_value, &words, 16)
    } else {
        // The rate's knob is logarithmic, 0.2 … 15 Hz.
        let hz = |v: f32| math::ln(v / 0.2) / math::ln(75.0);
        let words = [
            (0.0, "0.2"),
            (hz(0.5), "0.5"),
            (hz(2.0), "2"),
            (hz(5.0), "5"),
            (1.0, "15"),
        ];
        dial("rate", &modfx::hz_pill, &RATE, rate_value, &words, 0)
    };
    let words = [
        (0.0, "0"),
        (0.25, "25"),
        (0.5, "50"),
        (0.75, "75"),
        (1.0, "100"),
    ];
    hits.depth = dial("depth", &cents_pill, &DEPTH, depth_value, &words, 20);
    let words = [(0.0, "0"), (0.5, "50"), (1.0, "100")];
    hits.mix = dial("mix", &modfx::pct_pill, &MIX, mix_value, &words, 4);
    let words = [(0.0, "\u{2212}24"), (0.5, "0"), (1.0, "+24")];
    hits.out = dial("out", &modfx::level_pill, &OUTPUT, output_value, &words, 4);
}
