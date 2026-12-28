//! The bench's parts (round 51, sixth batch; `tools/design/r51faces6/lenis.py`): the words as
//! the board prints them on the enamel, the cap knobs and the turned Depth dial, the lamp
//! keys, the seven-segment readouts behind smoked glass, the wells the values read in, and
//! a knob's cell on its parameter with every gesture of the kit's. Colours from the board's
//! palette ([`LenisInk`]); sizes in board points, placed through the face's [`Map`].

use super::super::board::{self as bd, Map, Words};
use super::super::controls;
use super::super::host::FxHost;
use crate::kit::board::{self as part, CapInk};
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha, EXTREMES};
use crate::kit::skin::boards::LenisInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, State as KitState, Style};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};
use std::fmt::Write as _;

pub(super) const BLACK: Color32 = EXTREMES[0];
pub(super) const WHITE: Color32 = EXTREMES[1];

// ---- the words ---------------------------------------------------------------------------

/// The width of `src` set in `w`, in board points (as [`Words::put`] sets it).
pub(super) fn text_w(ctx: &egui::Context, s: &Style, m: &Map, w: &Words, src: Src<'_>) -> f32 {
    use crate::kit::text::{measure_face, Elide, Face, Policy, Text};
    let grow = w.size / w.role.size();
    let k = m.tk * s.t.text_scale * grow;
    let extra = (w.spacing / w.size - w.role.tracking() / w.role.size()) * 1000.0;
    let face = Face {
        letters: w.face,
        tracking_milli: extra.round() as i16,
        mono: w.mono,
    };
    let text = Text {
        src,
        role: w.role,
        caps: w.caps,
        align: Align2::CENTER_CENTER,
        policy: Policy::Elide(Elide::End),
        color: w.color,
    };
    measure_face(ctx, &text, k, face).x / m.k
}

/// Printed on the enamel (the board's `print_`): the sans at `weight`, letters `track` of
/// their size apart.
pub(super) fn print(size: f32, color: Color32, weight: Weight, track: f32) -> Words {
    let mut w = Words::new(size, color).weight(weight);
    w.spacing = size * track;
    w
}

/// The board's sans at 500.
pub(super) fn sans(size: f32, color: Color32) -> Words {
    Words::new(size, color).weight(Weight::Medium)
}

/// The board's mono at 500 (the readouts, the scales).
pub(super) fn mono(size: f32, color: Color32) -> Words {
    let mut w = Words::new(size, color).mono_strong();
    w.size = size;
    w
}

/// The board's mono at 600 (the band keys' numbers, the nodes').
pub(super) fn mono_bold(size: f32, color: Color32) -> Words {
    let mut w = mono(size, color);
    w.face = Some((Weight::SemiBold, false));
    w
}

/// A section's printed name and its fine rule to the section's end at `x + w` (the board's
/// `rule_head`). Where the name ends (board x).
#[allow(clippy::too_many_arguments)]
pub(super) fn heading(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LenisInk,
    (x, y): (f32, f32),
    w: f32,
    src: Src<'_>,
) -> f32 {
    let words = print(12.0, p.ink, Weight::SemiBold, 0.04);
    let tw = text_w(b.ctx(), s, m, &words, src).min(w);
    words.put(b, s, m, (x, y), w, Align2::LEFT_CENTER, src);
    let from = x + tw + 10.0;
    if x + w - from > 8.0 {
        rule(b, m, p, (from, x + w, y - 4.0));
    }
    x + tw
}

/// A printed rule along `(x0, x1, y)`.
pub(super) fn rule(b: &mut Brush, m: &Map, p: &LenisInk, (x0, x1, y): (f32, f32, f32)) {
    b.hline(m.p(x0, 0.0).x, m.p(x1, 0.0).x, m.p(0.0, y).y, m.k, p.rule);
}

/// A value as the board prints it in a well: the number in the mono, its unit 4 points
/// after it in the sans, the pair centred on `x`, on the baseline `y`.
#[allow(clippy::too_many_arguments)]
pub(super) fn value(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    (x, y): (f32, f32),
    text: &str,
    size: f32,
    (ink, unit_ink): (Color32, Color32),
) {
    let (num, unit) = bd::split(text);
    let ctx = b.ctx().clone();
    let nw = mono(size, ink);
    let uw = sans(11.0, unit_ink);
    let a = text_w(&ctx, s, m, &nw, Src::Str(num));
    let z = if unit.is_empty() {
        0.0
    } else {
        4.0 + text_w(&ctx, s, m, &uw, Src::Str(unit))
    };
    let x0 = x - (a + z) * 0.5;
    nw.put(
        b,
        s,
        m,
        (x0, y),
        a + 4.0,
        Align2::LEFT_CENTER,
        Src::Str(num),
    );
    if !unit.is_empty() {
        uw.put(
            b,
            s,
            m,
            (x0 + a + 4.0, y),
            z + 4.0,
            Align2::LEFT_CENTER,
            Src::Str(unit),
        );
    }
}

/// A well at board `(cx − w/2, y, w, h)` and the value in it (the board's `vwell`).
#[allow(clippy::too_many_arguments)]
pub(super) fn well(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LenisInk,
    (cx, y, w, h): (f32, f32, f32, f32),
    text: &str,
    size: f32,
) {
    part::well(
        b,
        m.r(cx - w * 0.5, y, w, h),
        3.0 * m.k,
        p.well,
        p.well_edge,
        WHITE,
        m.k,
    );
    value(
        b,
        s,
        m,
        (cx, y + h * 0.5 + 4.5),
        text,
        size,
        (p.v_ink, p.v_dim),
    );
}

// ---- the readouts' words -----------------------------------------------------------------

/// `v` with `dec` decimals and its sign when it is not zero, a true minus.
pub(super) fn plus(v: f32, dec: usize, b: &mut String) {
    let q = 10f32.powi(dec as i32);
    let r = (v * q).round() / q;
    if r > 0.0 {
        let _ = write!(b, "+{r:.dec$}");
    } else if r < 0.0 {
        let _ = write!(b, "\u{2212}{:.dec$}", -r);
    } else {
        let _ = write!(b, "{:.dec$}", 0.0);
    }
}

/// A share: "50 %".
pub(super) fn pct(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0} %", v * 100.0);
}

/// A time: "5.0 ms", "80.0 ms", "1200 ms".
pub(super) fn ms(v: f32, b: &mut String) {
    if v < 99.95 {
        let _ = write!(b, "{v:.1} ms");
    } else {
        let _ = write!(b, "{v:.0} ms");
    }
}

/// A frequency: "150 Hz", "2.5 kHz", "20 kHz".
pub(super) fn hz(v: f32, b: &mut String) {
    // As today's cells write it (the pill's buffer comes empty).
    super::screen::hz_words(v, b);
}

/// A focus band's amount: "0 %", "+40 %", "−80 %".
pub(super) fn amount(v: f32, b: &mut String) {
    plus(v * 100.0, 0, b);
    b.push_str(" %");
}

/// A focus band's width in its parameter's unit: "1.00 oct".
pub(super) fn octaves(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.2} oct");
}

/// The output: "+0.7 dB".
pub(super) fn db(v: f32, b: &mut String) {
    let r = (v * 10.0).round() / 10.0;
    if r < 0.0 {
        let _ = write!(b, "\u{2212}{:.1} dB", -r);
    } else {
        let _ = write!(b, "+{:.1} dB", r.abs());
    }
}

/// Each knob's readout, by key (a band's keys by what they set).
pub(super) fn pill_of(key: &str) -> fn(f32, &mut String) {
    match key {
        "att" | "rel" => ms,
        "lo" | "hi" => hz,
        "out" => db,
        k if k.ends_with("hz") => hz,
        k if k.ends_with("amt") => amount,
        k if k.starts_with('b') && k.ends_with('w') => octaves,
        _ => pct,
    }
}

// ---- the knobs ---------------------------------------------------------------------------

/// The silver of the caps: its light, middle and deep stops (the same in every room).
fn silver(p: &LenisInk) -> [Color32; 3] {
    [
        mix(WHITE, p.ink, 0.03),
        mix(WHITE, p.ink, 0.30),
        mix(WHITE, p.ink, 0.58),
    ]
}

/// The default's notch outside a knob of radius `r` (board points) at `c` (screen): only
/// where the default is not an end (the kit's rule).
fn notch(b: &mut Brush, m: &Map, p: &LenisInk, c: Pos2, r: f32, d: f32) {
    if d > 0.001 && d < 0.999 {
        let a = part::ang(d);
        let k = m.k;
        b.segment(
            part::at(c, (r + 4.0) * k, a),
            part::at(c, (r + 11.0) * k, a),
            2.4 * k,
            p.ink,
            false,
        );
    }
}

/// A cap knob (`KnobShape::Cap`, the board's `cap`): its printed scale, the value a teal arc
/// from the default, the default's notch, a knurled dark skirt and the silver cap with its
/// pointer.
pub(super) fn cap(b: &mut Brush, m: &Map, p: &LenisInk, c: Pos2, r: f32, v: f32, d: f32) {
    notch(b, m, p, c, r, d);
    let ink = CapInk {
        scale: p.scale,
        arc: p.arc,
        skirt: p.skirt,
        cap: silver(p),
        pointer: p.key_edge,
        shade: BLACK,
        light: WHITE,
    };
    part::cap(b, c, r * m.k, v, d, 11, &ink, m.k);
}

/// The turned Depth dial (the board's `depth_dial`) at board `(cx, cy)`, `r` board points:
/// the printed scale round it with 0 · 50 · 100, the value a teal arc from 0, the knurled
/// black skirt with its rim, the turned silver cap with its grooves, one pointer.
#[allow(clippy::too_many_arguments)]
pub(super) fn dial(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LenisInk,
    (cx, cy): (f32, f32),
    r: f32,
    v: f32,
) {
    let k = m.k;
    let c = m.p(cx, cy);
    for i in 0..=40 {
        let a = part::ang(i as f32 / 40.0);
        let big = i % 10 == 0;
        b.segment(
            part::at(c, (r + 8.0) * k, a),
            part::at(c, (r + if big { 20.0 } else { 14.0 }) * k, a),
            if big { 1.6 } else { 1.0 } * k,
            p.scale,
            false,
        );
    }
    for (t, word) in [(0.0f32, "0"), (0.5, "50"), (1.0, "100")] {
        let a = part::ang(t);
        let (lx, ly) = (
            cx + (r + 32.0) * cantus_dsp::math::cos(a),
            cy + (r + 32.0) * cantus_dsp::math::sin(a),
        );
        mono(12.0, p.dim).put(
            b,
            s,
            m,
            (lx, ly + 4.0),
            40.0,
            Align2::CENTER_CENTER,
            Src::Str(word),
        );
    }
    if v > 0.001 {
        b.arc(
            c,
            (r + 4.0) * k,
            part::ang(0.0),
            part::ang(v),
            4.0 * k,
            p.arc,
            true,
        );
    }
    part::round_shadow(b, c, r * k, 3.0 * k, BLACK, 0.5);
    b.circle(
        c,
        r * k,
        Fill::V(mix(p.key, WHITE, 0.07), mix(p.key_edge, BLACK, 0.1)),
    );
    let knurl = with_alpha(mix(p.key, WHITE, 0.22), 0.9);
    for i in 0..90 {
        let a = std::f32::consts::TAU * i as f32 / 90.0;
        b.segment(
            part::at(c, r * 0.80 * k, a),
            part::at(c, (r - 2.0) * k, a),
            0.9 * k,
            knurl,
            false,
        );
    }
    b.circle_stroke(c, (r - 1.0) * k, 1.6 * k, p.rule);
    let metal = silver(p);
    let cr = r * 0.64 * k;
    b.circle(c, cr + 1.5 * k, Fill::Solid(with_alpha(BLACK, 0.5)));
    b.circle(c, cr, Fill::V(metal[1], metal[2]));
    let spot = c + vec2(-0.24 * cr, -0.4 * cr);
    b.radial(
        Rect::from_center_size(spot, egui::Vec2::splat(cr * 1.6)),
        spot,
        egui::Vec2::splat(cr * 0.8),
        &[(0.0, metal[0]), (1.0, with_alpha(metal[1], 0.0))],
        12,
    );
    for i in 1..6 {
        let groove = if i % 2 == 1 { WHITE } else { metal[2] };
        b.circle_stroke(c, cr * i as f32 / 6.0, 0.7 * k, with_alpha(groove, 0.35));
    }
    let a = part::ang(v);
    b.segment(
        part::at(c, cr * 0.2, a),
        part::at(c, (r - 3.0) * k, a),
        3.2 * k,
        p.key_edge,
        true,
    );
}

/// A knob of the face where the board draws it: its name on the baseline `top`, its centre
/// `cy`, its value's well at `well_y` (`ww` × `wh`), `half` its cell's half width.
#[derive(Copy, Clone, Debug)]
pub(super) struct Kn {
    pub key: &'static str,
    pub label: &'static str,
    pub cx: f32,
    pub top: f32,
    pub cy: f32,
    pub r: f32,
    pub well_y: f32,
    pub ww: f32,
    pub wh: f32,
    pub half: f32,
    /// The name's size and weight (the heroes' printed larger and stronger).
    pub lsize: f32,
    pub lstrong: bool,
    /// The value's size.
    pub vsize: f32,
    /// The turned dial (Depth) rather than a cap.
    pub dial: bool,
}

/// A knob of the deck (the board's `cell`: r 25, the name 16 over the cap, the well 12
/// under it).
pub(super) const fn deck(key: &'static str, label: &'static str, cx: f32, ww: f32) -> Kn {
    const TOP: f32 = 648.0;
    Kn {
        key,
        label,
        cx,
        top: TOP,
        cy: TOP + 16.0 + 25.0,
        r: 25.0,
        well_y: TOP + 16.0 + 50.0 + 12.0,
        ww,
        wh: 21.0,
        half: if ww > 70.0 { 41.0 } else { 40.0 },
        lsize: 12.0,
        lstrong: false,
        vsize: 12.5,
        dial: false,
    }
}

impl Kn {
    /// Its centre (board).
    pub fn c(&self) -> (f32, f32) {
        (self.cx, self.cy)
    }

    /// Its cell (board): from over its name to under its well.
    pub fn rect(&self) -> (f32, f32, f32, f32) {
        let top = self.top - self.lsize - 2.0;
        (
            self.cx - self.half,
            top,
            2.0 * self.half,
            self.well_y + self.wh + 1.0 - top,
        )
    }
}

/// Where a cell's value is typed: its foot, the well.
fn foot(r: Rect, s: &Style) -> Rect {
    Rect::from_min_max(pos2(r.left(), r.bottom() - 25.0 * s.k), r.max)
}

/// A knob's cell as the board draws it: its name, the cap or the dial, its well and value;
/// the modulation's marks and the focus ring.
#[allow(clippy::too_many_arguments)]
fn knob_face(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LenisInk,
    kn: &Kn,
    st: KitState,
    l: &CellLook<'_>,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let words = print(
        kn.lsize,
        if kn.lstrong { p.ink } else { p.label },
        if kn.lstrong {
            Weight::SemiBold
        } else {
            Weight::Medium
        },
        0.04,
    );
    words.put(
        b,
        s,
        m,
        (kn.cx, kn.top),
        2.0 * kn.half,
        Align2::CENTER_CENTER,
        Src::Key(kn.label),
    );
    let c = m.p(kn.cx, kn.cy);
    if kn.dial {
        dial(b, s, m, p, kn.c(), kn.r, kl.value);
    } else {
        cap(b, m, p, c, kn.r, kl.value, kl.default);
    }
    if st.hovered || st.active {
        let reach = if kn.dial { kn.r + 24.0 } else { kn.r + 13.0 };
        b.circle_stroke(c, reach * m.k, m.k, with_alpha(p.teal, 0.35));
    }
    well(
        b,
        s,
        m,
        p,
        (kn.cx, kn.well_y, kn.ww, kn.wh),
        l.value,
        kn.vsize,
    );
    bd::marks(b, c, (kn.r + 6.0) * m.k, s, st, l);
}

/// A knob on its parameter: the kit's cell with every gesture (drag, wheel, keys, typing,
/// reset, its menu, learn, modulation), one undo step per gesture, named as Classic names it
/// (the parameter's name). Returns its rect on screen.
pub(super) fn cell(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LenisInk,
    kn: &Kn,
) -> Rect {
    let (x, y, w, h) = kn.rect();
    let r = m.r(x, y, w, h);
    let spec = host.spec();
    let Some(info) = spec.param(kn.key) else {
        return r;
    };
    let v = spec.get(kn.key);
    let paint = |b: &mut Brush, _rect: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        knob_face(b, s, m, p, kn, st, l);
    };
    let pill = pill_of(kn.key);
    let mut c = bd::at(ui, r);
    let out = controls::Cell::param(info, v)
        .size(controls::Size::M)
        .label(Src::Key(kn.label))
        .format(&pill)
        .face(controls::Face {
            size: r.size() / s.k,
            value: foot,
            paint: &paint,
        })
        .show_in(&mut c, s, host, kn.key);
    if let Some(v) = out.changed {
        host.set(kn.key, v, Some(kn.key));
    }
    if out.done {
        host.end_gesture();
    }
    r
}

// ---- the keys ----------------------------------------------------------------------------

/// A lamp key (`SwitchShape::Lamp`, the board's `key`) at board `(x, y, w, h)`: a dark cap
/// with a frosted lamp window across its top, lit teal when the key is in; `hover` lightens
/// it a little.
pub(super) fn lamp_key(
    b: &mut Brush,
    m: &Map,
    p: &LenisInk,
    (x, y, w, h): (f32, f32, f32, f32),
    lit: bool,
    hover: bool,
) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 2.0, w, h),
        4.0 * k,
        Fill::Solid(with_alpha(BLACK, 0.45)),
    );
    let face = if hover {
        mix(p.key, WHITE, 0.08)
    } else {
        p.key
    };
    let cap = m.r(x, y, w, h);
    b.rrect(
        cap,
        4.0 * k,
        Fill::V(mix(face, WHITE, 0.12), mix(face, BLACK, 0.25)),
    );
    b.rrect_stroke(cap, 4.0 * k, k, p.key_edge);
    let lamp = m.r(x + 5.0, y + 5.0, w - 10.0, 8.0);
    if lit {
        if p.glow > 0.0 {
            b.rrect(
                m.r(x + 3.0, y + 3.0, w - 6.0, 12.0),
                3.0 * k,
                Fill::Solid(with_alpha(p.teal, 0.25)),
            );
        }
        b.rrect(lamp, 2.0 * k, Fill::V(p.teal_hi, p.teal));
    } else {
        b.rrect(
            lamp,
            2.0 * k,
            Fill::V(mix(p.lamp_off, WHITE, 0.08), p.lamp_off),
        );
    }
    b.hline(
        m.p(x + 5.0, 0.0).x,
        m.p(x + w - 5.0, 0.0).x,
        m.p(0.0, y + h - 4.0).y,
        0.8 * k,
        with_alpha(WHITE, 0.12),
    );
}

/// A key's printed word under it: on the baseline `y`, centred on `cx`, `w` wide.
#[allow(clippy::too_many_arguments)]
pub(super) fn key_word(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LenisInk,
    (cx, y): (f32, f32),
    w: f32,
    src: Src<'_>,
    lit: bool,
) {
    let weight = if lit {
        Weight::SemiBold
    } else {
        Weight::Medium
    };
    print(11.5, p.label, weight, 0.04).put(b, s, m, (cx, y), w, Align2::CENTER_CENTER, src);
}

/// The focus band's switch (the board's toggle in its heading) at board `(x, y)`: a pill
/// lit teal when the band is on, its knob to the right then.
pub(super) fn toggle(
    b: &mut Brush,
    m: &Map,
    p: &LenisInk,
    (x, y): (f32, f32),
    on: bool,
    hover: bool,
) {
    let k = m.k;
    let r = m.r(x, y, 38.0, 16.0);
    let ground = if on { p.teal } else { p.dim };
    let ground = if hover {
        mix(ground, WHITE, 0.1)
    } else {
        ground
    };
    b.rrect(r, 8.0 * k, Fill::Solid(ground));
    b.rrect_stroke(r, 8.0 * k, 0.8 * k, p.key_edge);
    let c = m.p(if on { x + 30.0 } else { x + 8.0 }, y + 8.0);
    b.circle(c, 6.0 * k, Fill::Solid(p.outline));
    b.circle_stroke(c, 6.0 * k, 0.8 * k, p.edge);
}

/// A focus band's key (1 … 6) at board `(x, y)`, 26 × 24: lit teal when its band is the
/// one the deck shows.
#[allow(clippy::too_many_arguments)]
pub(super) fn band_key(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LenisInk,
    (x, y): (f32, f32),
    n: usize,
    lit: bool,
    hover: bool,
) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 1.5, 26.0, 24.0),
        3.0 * k,
        Fill::Solid(with_alpha(BLACK, 0.4)),
    );
    let face = if lit { p.teal } else { p.key };
    let face = if hover && !lit {
        mix(face, WHITE, 0.08)
    } else {
        face
    };
    b.rrect(m.r(x, y, 26.0, 24.0), 3.0 * k, Fill::Solid(face));
    b.rrect_stroke(m.r(x, y, 26.0, 24.0), 3.0 * k, 0.8 * k, p.key_edge);
    const NUMBERS: [&str; 6] = ["1", "2", "3", "4", "5", "6"];
    let ink = if lit {
        mix(p.teal, BLACK, 0.85)
    } else {
        p.v_ink
    };
    mono_bold(12.0, ink).put(
        b,
        s,
        m,
        (x + 13.0, y + 17.0),
        24.0,
        Align2::CENTER_CENTER,
        Src::Str(NUMBERS[n.min(5)]),
    );
}

// ---- the readouts ------------------------------------------------------------------------

/// The segments a character lights: a … g as bits 0 … 6.
fn segments(ch: char) -> u8 {
    const A: u8 = 1;
    const B: u8 = 2;
    const C: u8 = 4;
    const D: u8 = 8;
    const E: u8 = 16;
    const F: u8 = 32;
    const G: u8 = 64;
    match ch {
        '0' => A | B | C | D | E | F,
        '1' => B | C,
        '2' => A | B | G | E | D,
        '3' => A | B | G | C | D,
        '4' => F | G | B | C,
        '5' => A | F | G | C | D,
        '6' => A | F | G | E | D | C,
        '7' => A | B | C,
        '8' => A | B | C | D | E | F | G,
        '9' => A | B | C | D | F | G,
        '-' => G,
        _ => 0,
    }
}

/// Seven-segment red digits behind smoked glass at board `(x, y, w, h)` (the board's
/// `digits`): `text` right-aligned in `cells` cells, every segment drawn, the unlit ones
/// faint; a '.' lights the point of the digit before it.
pub(super) fn digits(
    b: &mut Brush,
    m: &Map,
    p: &LenisInk,
    (x, y, w, h): (f32, f32, f32, f32),
    text: &str,
    cells: usize,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    b.rrect(r, 4.0 * k, Fill::Solid(p.smoke));
    b.rrect_stroke(r, 4.0 * k, 1.2 * k, BLACK);
    b.rrect(
        m.r(x + 2.0, y + 2.0, w - 4.0, h * 0.5 - 2.0),
        3.0 * k,
        Fill::Solid(with_alpha(WHITE, 0.05)),
    );
    let cells = cells.clamp(1, 6);
    let mut chars = [(' ', false); 6];
    let mut n = 0usize;
    for ch in text.chars() {
        if ch == '.' && n > 0 {
            chars[n - 1].1 = true;
        } else if n < 6 {
            chars[n] = (ch, false);
            n += 1;
        }
    }
    // Right-aligned: the last `cells` characters, blanks before them.
    let shown = n.min(cells);
    let first = n - shown;
    let dh = h - 14.0;
    let dw = dh * 0.52;
    let gap = if cells > 1 {
        (w - 12.0 - cells as f32 * dw) / (cells - 1) as f32
    } else {
        0.0
    };
    let t = (dh * 0.12).max(2.4);
    for slot in 0..cells {
        let (ch, dot) = if slot + shown >= cells {
            chars[first + slot + shown - cells]
        } else {
            (' ', false)
        };
        let lit = segments(ch);
        let x0 = x + 6.0 + slot as f32 * (dw + gap) + 2.0;
        let y0 = y + 7.0;
        let ends: [((f32, f32), (f32, f32)); 7] = [
            ((x0 + 1.0, y0), (x0 + dw - 1.0, y0)),
            ((x0 + dw, y0 + 1.0), (x0 + dw - 1.0, y0 + dh * 0.5 - 1.0)),
            (
                (x0 + dw - 1.0, y0 + dh * 0.5 + 1.0),
                (x0 + dw - 2.0, y0 + dh - 1.0),
            ),
            ((x0 - 1.0, y0 + dh), (x0 + dw - 3.0, y0 + dh)),
            ((x0, y0 + dh * 0.5 + 1.0), (x0 - 1.0, y0 + dh - 1.0)),
            ((x0 + 1.0, y0 + 1.0), (x0, y0 + dh * 0.5 - 1.0)),
            ((x0, y0 + dh * 0.5), (x0 + dw - 1.0, y0 + dh * 0.5)),
        ];
        for (i, (a, z)) in ends.iter().enumerate() {
            let on = lit & (1 << i) != 0;
            let (a, z) = (m.p(a.0, a.1), m.p(z.0, z.1));
            if on && p.glow > 0.0 {
                b.segment(a, z, (t + 4.0) * k, with_alpha(p.seg, 0.3), true);
            }
            b.segment(a, z, t * k, if on { p.seg } else { p.seg_off }, true);
        }
        if dot {
            b.circle(
                m.p(x0 + dw + gap * 0.5, y0 + dh),
                t * 0.6 * k,
                Fill::Solid(p.seg),
            );
        }
    }
}
