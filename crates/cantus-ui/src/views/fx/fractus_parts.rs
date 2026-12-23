//! Fractus's parts as its round-51 board draws them (`docs/round51/faces4/fractus-A.png`,
//! `tools/design/r51faces4/fractus.py`): the scope's metal bezel with a slotted screw in each
//! corner, its dark teal glass with a faint graticule and the diagonal sheen; the deck's
//! cards and their pink-ticked headings; the cap knob (a knurled skirt with a lit rim, a
//! silver cap, the printed scale and the default's notch); the lamp keys; the words in the
//! board's sans, condensed capitals and mono. Every ink is the board's (`skin::boards`,
//! `FractusInk`); every knob is the kit's cell, every key a stepped parameter's control with
//! its menu and learn.

use super::super::board::{self as bd, Map, Words};
use super::super::controls;
use super::super::frame;
use super::super::host::FxHost;
use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::FractusInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};
use std::fmt::Write as _;

// ---- words ---------------------------------------------------------------------------

/// The board's sans at `size`, `weight`.
pub(super) fn sans(size: f32, color: Color32, weight: Weight) -> Words {
    Words::new(size, color).weight(weight)
}

/// The board's condensed semi-bold capitals, `track` of the size apart.
pub(super) fn caps(size: f32, color: Color32, track: f32) -> Words {
    let mut w = Words::new(size, color).caps(size * track);
    w.face = Some((Weight::SemiBold, true));
    w
}

/// The board's mono at 500.
pub(super) fn mono(size: f32, color: Color32) -> Words {
    let mut w = Words::new(size, color).mono_strong();
    w.size = size;
    w
}

/// The board's mono at 600.
pub(super) fn mono_bold(size: f32, color: Color32) -> Words {
    let mut w = Words::new(size, color).mono_strong();
    w.size = size;
    w.face = Some((Weight::SemiBold, false));
    w
}

/// How wide `src` reads in `words`, board points.
pub(super) fn text_w(b: &Brush, s: &Style, m: &Map, words: &Words, src: Src<'_>) -> f32 {
    use crate::kit::text::{self as ktext, Elide, Face as TFace, Policy, Text};
    let grow = words.size / words.role.size();
    let k = m.tk * s.t.text_scale * grow;
    let extra = (words.spacing / words.size - words.role.tracking() / words.role.size()) * 1000.0;
    let face = TFace {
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

/// A value as the board writes it under a knob or in a well: its number in the mono, its
/// unit 4 points after it in the sans, both centred on `cx`, on the baseline `y`.
#[allow(clippy::too_many_arguments)]
pub(super) fn value(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    (cx, y): (f32, f32),
    text: &str,
    size: f32,
    ink: Color32,
    unit_ink: Color32,
) {
    let (num, unit) = bd::split(text);
    let nw = mono(size, ink);
    let vw = text_w(b, s, m, &nw, Src::Str(num));
    let uw_words = sans(11.0, unit_ink, Weight::Regular);
    let uw = if unit.is_empty() {
        0.0
    } else {
        text_w(b, s, m, &uw_words, Src::Str(unit))
    };
    let x0 = cx - (vw + if unit.is_empty() { 0.0 } else { 4.0 + uw }) * 0.5;
    nw.put(
        b,
        s,
        m,
        (x0, y),
        vw + 4.0,
        Align2::LEFT_CENTER,
        Src::Str(num),
    );
    if !unit.is_empty() {
        uw_words.put(
            b,
            s,
            m,
            (x0 + vw + 4.0, y),
            uw + 4.0,
            Align2::LEFT_CENTER,
            Src::Str(unit),
        );
    }
}

// ---- the scope's metal ---------------------------------------------------------------

/// The bezel's width round its glass.
pub(super) const BZ: f32 = 10.0;

/// A slotted screw at board `(cx, cy)`, its slot at angle `a`.
pub(super) fn screw(b: &mut Brush, m: &Map, p: &FractusInk, (cx, cy): (f32, f32), a: f32) {
    let k = m.k;
    b.circle(
        m.p(cx, cy + 0.6),
        3.6 * k,
        Fill::Solid(with_alpha(p.black, 0.55)),
    );
    let c = m.p(cx, cy);
    b.circle(c, 3.2 * k, Fill::V(p.screw0, p.screw2));
    b.circle(
        m.p(cx - 0.4, cy - 0.5),
        2.2 * k,
        Fill::V(mix(p.screw0, p.screw1, 0.2), with_alpha(p.screw1, 0.0)),
    );
    let (sn, cs) = cantus_dsp::math::sin_cos(a);
    b.segment(
        m.p(cx - 2.4 * cs, cy - 2.4 * sn),
        m.p(cx + 2.4 * cs, cy + 2.4 * sn),
        1.1 * k,
        p.slot,
        false,
    );
}

/// The scope as today's face has it (`Display::Scope`): a metal bezel at board
/// `(x, y, w, h)` with a screw in each corner and its title strip `top` tall, the dark teal
/// glass inside it with a faint graticule every 24 points and the minor ticks along its
/// top and bottom. Returns the glass (board).
pub(super) fn bezel(
    b: &mut Brush,
    m: &Map,
    p: &FractusInk,
    (x, y, w, h): (f32, f32, f32, f32),
    top: f32,
) -> (f32, f32, f32, f32) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 2.0, w, h),
        8.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    let r = m.r(x, y, w, h);
    b.rrect(r, 8.0 * k, Fill::V(p.bezel0, p.bezel1));
    b.rrect_stroke(r, 8.0 * k, k, p.black);
    b.hline(
        m.p(x + 8.0, 0.0).x,
        m.p(x + w - 8.0, 0.0).x,
        m.p(0.0, y + 1.0).y,
        k,
        with_alpha(p.white, 0.22),
    );
    for (i, (sx, sy)) in [
        (x + 5.5, y + 5.5),
        (x + w - 5.5, y + 5.5),
        (x + 5.5, y + h - 5.5),
        (x + w - 5.5, y + h - 5.5),
    ]
    .into_iter()
    .enumerate()
    {
        screw(b, m, p, (sx, sy), 0.5 + i as f32 * 0.9);
    }
    let (gx, gy, gw, gh) = (x + BZ, y + top, w - 2.0 * BZ, h - top - BZ);
    let g = m.r(gx, gy, gw, gh);
    b.rrect(g, 4.0 * k, Fill::V(p.scope_hi, p.scope));
    b.rrect_stroke(g, 4.0 * k, k, p.black);
    let line = with_alpha(p.grat, 0.035);
    let mut xx = gx + 24.0;
    while xx < gx + gw {
        b.vline(m.p(xx, 0.0).x, g.top() + k, g.bottom() - k, k, line);
        xx += 24.0;
    }
    let mut yy = gy + 24.0;
    while yy < gy + gh {
        b.hline(g.left() + k, g.right() - k, m.p(0.0, yy).y, k, line);
        yy += 24.0;
    }
    let tick = with_alpha(p.grat, 0.16);
    let mut i = 1;
    while (i as f32) * 6.0 < gw {
        let xx = gx + i as f32 * 6.0;
        let len = if i % 4 == 0 { 4.0 } else { 2.0 };
        let sx = m.p(xx, 0.0).x;
        b.vline(sx, g.top() + k, g.top() + (1.0 + len) * k, k, tick);
        b.vline(sx, g.bottom() - (1.0 + len) * k, g.bottom() - k, k, tick);
        i += 1;
    }
    b.hline(
        g.left() + 4.0 * k,
        g.right() - 4.0 * k,
        g.top() + 1.5 * k,
        1.5 * k,
        with_alpha(p.black, 0.5),
    );
    (gx, gy, gw, gh)
}

/// The glass's sheen as today's: two diagonal streaks of light across the glass at board
/// `(gx, gy, gw, gh)`, over what it shows.
pub(super) fn sheen(
    b: &mut Brush,
    m: &Map,
    p: &FractusInk,
    (gx, gy, gw, gh): (f32, f32, f32, f32),
) {
    const SHEEN: f32 = 0.045;
    let sk = gh * 0.35;
    for (a0, a1, op) in [(0.30, 0.44, SHEEN), (0.48, 0.52, SHEEN * 0.7)] {
        b.polygon(
            &[
                m.p(gx + gw * a0 + sk, gy),
                m.p(gx + gw * a1 + sk, gy),
                m.p(gx + gw * a1 - sk, gy + gh),
                m.p(gx + gw * a0 - sk, gy + gh),
            ],
            with_alpha(p.white, op),
        );
    }
}

// ---- the deck ------------------------------------------------------------------------

/// A card at board `(x, y, w, h)`: its shadow, its face lit from above, its edge, the lit
/// line along its top.
pub(super) fn card(b: &mut Brush, m: &Map, p: &FractusInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 2.0, w, h),
        6.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    let r = m.r(x, y, w, h);
    b.rrect(
        r,
        6.0 * k,
        Fill::V(mix(p.card, p.white, 0.04), mix(p.card, p.black, 0.05)),
    );
    b.rrect_stroke(r, 6.0 * k, k, p.card_edge);
    b.hline(
        m.p(x + 6.0, 0.0).x,
        m.p(x + w - 6.0, 0.0).x,
        m.p(0.0, y + 1.0).y,
        0.8 * k,
        with_alpha(p.white, if p.light { 0.8 } else { 0.10 }),
    );
}

/// A card's heading (`Plate::Stripe`): a tick in `col`, the name in condensed capitals on
/// the baseline `y`, a rule from it to the heading's end at `x + w`.
#[allow(clippy::too_many_arguments)]
pub(super) fn group(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &FractusInk,
    (x, y, w): (f32, f32, f32),
    name: Src<'_>,
    col: Color32,
) {
    let k = m.k;
    b.rrect(m.r(x, y - 10.0, 3.0, 11.0), 1.2 * k, Fill::Solid(col));
    let words = caps(11.5, p.label, 0.08);
    let tw = text_w(b, s, m, &words, name);
    words.put(b, s, m, (x + 8.0, y), tw + 4.0, Align2::LEFT_CENTER, name);
    let tx = x + 8.0 + tw + 8.0;
    if tx < x + w {
        b.hline(
            m.p(tx, 0.0).x,
            m.p(x + w, 0.0).x,
            m.p(0.0, y - 4.0).y,
            k,
            p.rule,
        );
    }
}

/// A lamp at board `(cx, cy)`: lit in `col` with its glow (none in Paper), else `off`.
#[allow(clippy::too_many_arguments)]
pub(super) fn lamp(
    b: &mut Brush,
    m: &Map,
    p: &FractusInk,
    (cx, cy): (f32, f32),
    on: bool,
    col: Color32,
    off: Color32,
    r: f32,
) {
    let c = m.p(cx, cy);
    if on && !p.light {
        b.radial(
            Rect::from_center_size(c, egui::Vec2::splat(r * 5.4 * m.k)),
            c,
            egui::Vec2::splat(r * 2.6 * m.k),
            &[(0.0, with_alpha(col, 0.5)), (1.0, with_alpha(col, 0.0))],
            8,
        );
    }
    b.circle(c, r * m.k, Fill::Solid(if on { col } else { off }));
}

// ---- the cap knob ----------------------------------------------------------------------

/// A cap knob at screen `c`, `r` board points: the printed scale (eleven marks, the ends and
/// the middle longer), the default's notch past it, the value's arc from the default in
/// `col`, a knurled dark skirt with a lit rim, a silver cap and the pointer through both.
#[allow(clippy::too_many_arguments)]
pub(super) fn cap(
    b: &mut Brush,
    m: &Map,
    p: &FractusInk,
    c: Pos2,
    r: f32,
    v: f32,
    from: f32,
    col: Color32,
) {
    let k = m.k;
    for i in 0..11 {
        let a = part::ang(i as f32 / 10.0);
        let long = matches!(i, 0 | 5 | 10);
        b.segment(
            part::at(c, (r + 4.0) * k, a),
            part::at(c, (r + if long { 8.0 } else { 6.5 }) * k, a),
            1.1 * k,
            p.scale,
            false,
        );
    }
    let d = part::ang(from);
    b.segment(
        part::at(c, (r + 3.5) * k, d),
        part::at(c, (r + 10.0) * k, d),
        2.0 * k,
        p.notch_k,
        false,
    );
    if (v - from).abs() > 1e-3 {
        b.arc(
            c,
            (r + 2.2) * k,
            part::ang(v.min(from)),
            part::ang(v.max(from)),
            3.0 * k,
            col,
            true,
        );
    }
    part::round_shadow(b, c, r * k, 2.0 * k, p.black, 0.55);
    b.circle(
        c,
        r * k,
        Fill::V(mix(p.skirt, p.white, 0.16), mix(p.skirt, p.black, 0.35)),
    );
    b.circle_stroke(c, (r - 0.8) * k, 1.5 * k, p.rim);
    let n = (r * 1.5) as usize;
    let knurl = with_alpha(mix(p.skirt, p.white, 0.14), 0.8);
    for i in 0..n {
        let a = std::f32::consts::TAU * i as f32 / n as f32;
        b.segment(
            part::at(c, r * 0.74 * k, a),
            part::at(c, (r - 2.2) * k, a),
            0.7 * k,
            knurl,
            false,
        );
    }
    let cr = r * 0.6;
    b.circle(c, (cr + 0.8) * k, Fill::Solid(with_alpha(p.black, 0.5)));
    b.circle(
        c,
        cr * k,
        Fill::V(mix(p.cap1, p.cap0, 0.6), mix(p.cap1, p.cap2, 0.55)),
    );
    let spot = c + vec2(-0.24 * cr, -0.4 * cr) * k;
    b.radial(
        Rect::from_center_size(c, egui::Vec2::splat(2.0 * cr * k)),
        spot,
        egui::Vec2::splat(0.53 * cr * k),
        &[
            (0.0, p.cap0),
            (0.5, with_alpha(p.cap0, 0.7)),
            (1.0, with_alpha(p.cap0, 0.0)),
        ],
        10,
    );
    let a = part::ang(v);
    b.segment(
        part::at(c, cr * 0.1 * k, a),
        part::at(c, (r - 1.8) * k, a),
        (r * 0.09).max(1.8) * k,
        p.pointer,
        true,
    );
}

/// A knob's place on the board: its parameter, its name, its centre column, its name's
/// baseline, its radius, its value's colour, its help.
#[derive(Copy, Clone)]
pub(super) struct Knob {
    pub key: &'static str,
    pub label: &'static str,
    pub cx: f32,
    pub top: f32,
    pub r: f32,
    pub col: Color32,
    pub tip: &'static str,
}

/// The cell's width on the board (its interaction's).
pub(super) const CW: f32 = 74.0;

impl Knob {
    /// The knob's centre (board).
    pub fn centre(&self) -> (f32, f32) {
        (self.cx, self.top + 18.0 + self.r)
    }

    /// The cell (board x, y, w, h): from over its name to under its value.
    pub fn cell(&self) -> (f32, f32, f32, f32) {
        let y = self.top - 13.0;
        let bottom = self.top + 18.0 + 2.0 * self.r + 22.0;
        (self.cx - CW * 0.5, y, CW, bottom - y)
    }
}

/// Where a cell's value reads and is typed: its last 22 board points.
fn foot(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.width() / CW;
    Rect::from_min_max(pos2(rect.left(), rect.bottom() - 22.0 * kk), rect.max)
}

/// A cap knob's cell as the board draws it: its name, the knob, its value.
#[allow(clippy::too_many_arguments)]
fn knob_cell(
    b: &mut Brush,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    m: &Map,
    p: &FractusInk,
    kn: &Knob,
    label: Src<'_>,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let k = m.k;
    sans(11.5, p.label, Weight::Regular).put(
        b,
        s,
        m,
        (kn.cx, kn.top),
        CW + 26.0,
        Align2::CENTER_CENTER,
        label,
    );
    let (x, y) = kn.centre();
    let c = m.p(x, y);
    cap(b, m, p, c, kn.r, kl.value, kl.default, kn.col);
    if st.hovered || st.active {
        b.circle_stroke(c, (kn.r + 0.6) * k, k, with_alpha(kn.col, 0.6));
    }
    value(
        b,
        s,
        m,
        (kn.cx, y + kn.r + 17.0),
        l.value,
        12.0,
        p.ink,
        p.dim,
    );
    bd::marks(b, c, (kn.r + 11.0) * k, s, st, l);
}

/// A cap knob on the face with every gesture of the kit's cell; `pill` writes its value,
/// the help line says what it does. Returns its cell (screen).
#[allow(clippy::too_many_arguments)]
pub(super) fn knob_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FractusInk,
    host: &mut dyn FxHost,
    kn: &Knob,
    pill: controls::Pill<'_>,
) -> Rect {
    let (x, y, w, h) = kn.cell();
    let r = m.r(x, y, w, h);
    let label = Src::Key(kn.label);
    let paint = |b: &mut Brush, _rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        knob_cell(b, s, st, l, m, p, kn, label);
    };
    bd::knob(ui, s, host, kn.key, pill, r, foot, &paint);
    if ui.rect_contains_pointer(r) && !ui.input(|i| i.pointer.any_down()) {
        let name = host
            .spec()
            .param(kn.key)
            .map_or("", |i| frame::tr(i.label_key));
        hint::set_text(ui.ctx(), name, frame::tr(kn.tip), Caps::PARAM);
    }
    r
}

/// A cap knob on a number that is no parameter (the picked block's amount and chance):
/// the kit's cell with its drag, wheel, keys, typing and reset; `Some(v)` when it moved
/// and whether the gesture ended.
#[allow(clippy::too_many_arguments)]
pub(super) fn plain_knob_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FractusInk,
    kn: &Knob,
    v: f32,
    pill: controls::Pill<'_>,
) -> (Rect, Option<f32>, bool) {
    let (x, y, w, h) = kn.cell();
    let r = m.r(x, y, w, h);
    let label = Src::Key(kn.label);
    let paint = |b: &mut Brush, _rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        knob_cell(b, s, st, l, m, p, kn, label);
    };
    let mut c = bd::at(ui, r);
    let out = controls::Cell::new(v, 0.0..=1.0, 1.0)
        .plain()
        .size(controls::Size::M)
        .label(label)
        .name(frame::tr(kn.label))
        .format(pill)
        .face(controls::Face {
            size: r.size() / s.k,
            value: foot,
            paint: &paint,
        })
        .show(&mut c, s);
    if ui.rect_contains_pointer(r) && !ui.input(|i| i.pointer.any_down()) {
        hint::set_text(
            ui.ctx(),
            frame::tr(kn.label),
            frame::tr(kn.tip),
            Caps::PARAM,
        );
    }
    (r, out.changed, out.done)
}

// ---- lamp keys -------------------------------------------------------------------------

/// One lamp key at board `(x, y, w, h)`: lit in the key's pink when chosen, lifted when
/// hovered, its word centred.
#[allow(clippy::too_many_arguments)]
pub(super) fn key(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &FractusInk,
    (x, y, w, h): (f32, f32, f32, f32),
    word: Src<'_>,
    on: bool,
    st: State,
) {
    let k = m.k;
    let r = m.r(x + 1.0, y, w - 2.0, h);
    let face = if on {
        p.key_on
    } else if st.hovered {
        mix(p.key, p.key_ink, 0.08)
    } else {
        p.key
    };
    b.rrect(r, 3.0 * k, Fill::Solid(face));
    b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.card_edge);
    if !on {
        b.hline(
            m.p(x + 4.0, 0.0).x,
            m.p(x + w - 4.0, 0.0).x,
            m.p(0.0, y + 1.0).y,
            0.8 * k,
            with_alpha(p.white, if p.light { 0.6 } else { 0.08 }),
        );
    }
    let words = if on {
        sans(11.5, p.key_on_ink, Weight::SemiBold)
    } else {
        sans(11.5, p.key_ink, Weight::Regular)
    };
    words.put(
        b,
        s,
        m,
        (x + w * 0.5, y + h * 0.5 + 11.5 * 0.36),
        w - 4.0,
        Align2::CENTER_CENTER,
        word,
    );
    if st.focused {
        crate::kit::focus_ring(b, r, 3.0 * k, s);
    }
}

/// A stepped parameter's lamp keys: `words[i]` sets `key` to `i`; laid side by side across
/// board `(x, y, w, h)`, or (`column`) one under another `h` tall and `pitch` apart. A click
/// sets it (one undo step), a right-click offers its menu and learn. Returns each key's rect.
#[allow(clippy::too_many_arguments)]
pub(super) fn keys_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FractusInk,
    host: &mut dyn FxHost,
    key: &'static str,
    words: &[&'static str],
    (x, y, w, h): (f32, f32, f32, f32),
    column: Option<f32>,
    tip: &'static str,
    out: &mut Vec<(&'static str, usize, Rect)>,
) {
    let v = host.spec().get(key).round().max(0.0) as usize;
    let name = host
        .spec()
        .param(key)
        .map_or("", |i| frame::tr(i.label_key));
    let n = words.len().max(1);
    for (i, word) in words.iter().enumerate() {
        let place = match column {
            Some(pitch) => (x, y + i as f32 * pitch, w, h),
            None => {
                let kw = w / n as f32;
                (x + i as f32 * kw, y, kw, h)
            }
        };
        let r = m.r(place.0 + 1.0, place.1, place.2 - 2.0, place.3);
        out.push((key, i, r));
        let resp = ui.interact(r, ui.id().with(("fractus-key", key, i)), Sense::click());
        let chosen = i == v;
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, chosen, frame::tr(word))
        });
        let st = State::of(&resp, false).lit(chosen);
        with_brush(ui.painter(), |b| {
            self::key(b, s, m, p, place, Src::Key(word), chosen, st);
        });
        let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
        if resp.clicked() && !chosen && !learnt {
            host.set(key, i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), name, frame::tr(tip), Caps::NONE);
        }
    }
}

// ---- what the knobs read -----------------------------------------------------------------

/// A share: «45 %».
pub(super) fn pill_pct(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0} %", v * 100.0);
}

/// A whole number: «4».
pub(super) fn pill_whole(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0}", v);
}

/// Milliseconds, whole: «700 ms».
pub(super) fn pill_ms(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0} ms", v);
}

/// Milliseconds to a tenth: «2.0 ms».
pub(super) fn pill_ms1(v: f32, b: &mut String) {
    let _ = write!(b, "{:.1} ms", v);
}

/// A frequency: «6.0 kHz», «300 Hz».
pub(super) fn pill_hz(v: f32, b: &mut String) {
    let _ = if v >= 1_000.0 {
        write!(b, "{:.1} kHz", v / 1_000.0)
    } else {
        write!(b, "{:.0} Hz", v)
    };
}

/// A rate: «110 /s».
pub(super) fn pill_per_s(v: f32, b: &mut String) {
    let _ = if v < 10.0 {
        write!(b, "{:.1} /s", v)
    } else {
        write!(b, "{:.0} /s", v)
    };
}

/// Semitones, whole and signed: «+7 st», «0 st», «−5 st».
pub(super) fn pill_st(v: f32, b: &mut String) {
    let n = v.round();
    let _ = if n > 0.0 {
        write!(b, "+{n:.0} st")
    } else if n < 0.0 {
        write!(b, "\u{2212}{:.0} st", -n)
    } else {
        write!(b, "0 st")
    };
}

/// Semitones either way: «±12 st».
pub(super) fn pill_pm_st(v: f32, b: &mut String) {
    let _ = write!(b, "\u{b1}{:.0} st", v.round());
}

/// Decibels with a true minus: «0.0 dB», «−6.0 dB».
pub(super) fn pill_db(v: f32, b: &mut String) {
    let _ = if v < -0.05 {
        write!(b, "\u{2212}{:.1} dB", -v)
    } else {
        write!(b, "{:.1} dB", v.max(0.0))
    };
}

/// A gain signed either way: «+0.0 dB», «−3.5 dB».
pub(super) fn pill_gain(v: f32, b: &mut String) {
    let _ = if v < -0.05 {
        write!(b, "\u{2212}{:.1} dB", -v)
    } else {
        write!(b, "+{:.1} dB", v.max(0.0))
    };
}

/// A curve's bend, −1 … 1: «0», «+0.40», «−0.25».
pub(super) fn pill_bend(v: f32, b: &mut String) {
    let _ = if v.abs() < 0.005 {
        write!(b, "0")
    } else if v < 0.0 {
        write!(b, "\u{2212}{:.2}", -v)
    } else {
        write!(b, "+{v:.2}")
    };
}

/// A MIDI note: «C3».
pub(super) fn pill_note(v: f32, b: &mut String) {
    super::super::fxa_cells::note_pill(v, b);
}
