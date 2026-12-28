//! The console's parts (`organ_console`): the walnut card, its engraved title and pilot
//! lamp, the printed chart, the numbered dial, the ivory stop tab, the value well — each as
//! the board draws it — and the controls that wear them: a number as the kit's cell, a tab
//! and a pilot as a click learnt the classic switch's way.

use super::{deep, minus, mono, nb, sans, Hits, Kit};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::board::{ang, at, round_shadow};
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::knob;
use crate::kit::skin::boards::OrganumInk;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State};
use crate::views::fx::board::{self as bd, Words};
use crate::views::fx::controls;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};
use std::f32::consts::{PI, TAU};

// ---- the wood ------------------------------------------------------------------------------

/// Material::Wood: walnut (maple in Paper) with a few long grain strokes, a lit top edge.
/// The grain of `seed` is the same every time.
pub(super) fn wood(b: &mut Brush, c: &Kit<'_>, r: (f32, f32, f32, f32), seed: u32) {
    let p = &c.p;
    let (x, y, w, h) = r;
    let rad = 6.0;
    c.rect(
        b,
        (x, y + 2.0, w, h),
        rad,
        Fill::Solid(with_alpha(p.black0, p.shade)),
    );
    let stops = [(0.0, p.wood0), (0.55, p.wood1), (1.0, p.wood2)];
    c.rect(b, r, rad, Fill::Stops(&stops));
    // A small generator of its own: the strokes' places, waves and weights.
    let mut state = seed.wrapping_mul(0x9e37_79b9) | 1;
    let mut rnd = |lo: f32, hi: f32| {
        state ^= state << 13;
        state ^= state >> 17;
        state ^= state << 5;
        lo + (hi - lo) * (state >> 8) as f32 / (1u32 << 24) as f32
    };
    let grain = with_alpha(p.grain, if p.light { 0.45 } else { 0.35 });
    let mut pts = [Pos2::ZERO; 25];
    for k in 0..(h / 9.0) as usize {
        let yy = y + 5.0 + k as f32 * 9.0 + rnd(-2.0, 2.0);
        let (amp, ph) = (rnd(1.0, 3.2), rnd(0.0, TAU));
        let sw = rnd(0.6, 1.3);
        for (i, q) in pts.iter_mut().enumerate() {
            let f = i as f32;
            let gy = yy + amp * (ph + f * 0.55).sin();
            *q = c.m.p(
                x + 1.0 + f * (w - 2.0) / 24.0,
                gy.clamp(y + 3.0, y + h - 3.0),
            );
        }
        b.polyline(&pts, sw * c.m.k, grain);
    }
    c.outline(b, r, rad, 1.0, p.edge);
    let lit = if p.light { 0.6 } else { 0.10 };
    c.line(
        b,
        (x + rad, y + 1.0),
        (x + w - rad, y + 1.0),
        0.8,
        with_alpha(p.white, lit),
    );
}

/// A card's head: the green tab (or the card's pilot, `pilot`), its name in the skin's
/// engraved capitals, a rule to the card's end `w` points on.
pub(super) fn title(
    b: &mut Brush,
    c: &Kit<'_>,
    (x, y): (f32, f32),
    src: Src<'_>,
    w: f32,
    lamp: Option<bool>,
) {
    let p = &c.p;
    let tx = match lamp {
        Some(on) => {
            pilot(b, c, (x + 6.0, y - 4.0), on);
            x + 17.0
        }
        None => {
            c.rect(b, (x, y - 10.0, 3.0, 12.0), 1.0, Fill::Solid(p.acc));
            x + 9.0
        }
    };
    let words = super::caps(12.0, p.label, 0.12);
    let words = c.fitted(b.ctx(), words, src, x + w + 4.0 - tx);
    let tw = c.put(b, words, (tx, y), Align2::LEFT_CENTER, src);
    let x0 = tx + tw + 8.0;
    if x0 < x + w - 6.0 {
        c.line(b, (x0, y - 4.0), (x + w, y - 4.0), 1.0, p.rule);
    }
}

/// The pilot lamp's jewel at `(cx, cy)`: amber and lit when on, a dark glass when off.
fn pilot(b: &mut Brush, c: &Kit<'_>, (cx, cy): (f32, f32), on: bool) {
    let p = &c.p;
    let k = c.m.k;
    let r = 4.6 * k;
    let o = c.m.p(cx, cy);
    let (core, rim) = if on {
        let halo = r * 2.4;
        b.radial(
            Rect::from_center_size(o, egui::Vec2::splat(halo * 2.0)),
            o,
            egui::Vec2::splat(halo),
            &[
                (
                    0.0,
                    with_alpha(p.amber, 0.45 + 0.2 * (p.glow / 2.4).min(1.0)),
                ),
                (1.0, with_alpha(p.amber, 0.0)),
            ],
            12,
        );
        (p.jewel, deep(p, p.amber, 0.45))
    } else {
        (p.lamp0, p.lamp1)
    };
    b.circle(o, r, Fill::Solid(rim));
    let mid = if on {
        p.amber
    } else {
        mix(p.lamp0, p.lamp1, 0.5)
    };
    let spot = o + vec2(-0.12, -0.2) * r;
    b.circle(o, r * 0.86, Fill::V(mid, rim));
    b.radial(
        Rect::from_center_size(o, egui::Vec2::splat(r * 2.0)),
        spot,
        egui::Vec2::splat(r * 0.72),
        &[(0.0, core), (0.45, mid), (1.0, with_alpha(mid, 0.0))],
        10,
    );
    b.circle_stroke(o, r, 0.6 * k, p.black0);
}

/// Display::Paper: the printed chart, cream with a fine blue-grey grid `fine` points apart
/// (light in every theme).
pub(super) fn paper(b: &mut Brush, c: &Kit<'_>, r: (f32, f32, f32, f32), fine: f32) {
    let p = &c.p;
    let (x, y, w, h) = r;
    c.rect(
        b,
        (x - 1.0, y - 1.0, w + 2.0, h + 2.0),
        4.0,
        Fill::Solid(with_alpha(p.black0, 0.45)),
    );
    c.rect(b, r, 3.0, Fill::V(p.paper, p.paper2));
    let ink = |i: usize| {
        if i.is_multiple_of(4) {
            p.pgrid
        } else {
            p.pgrid2
        }
    };
    let mut i = 1;
    while (i as f32) * fine < w {
        let gx = x + i as f32 * fine;
        c.line(b, (gx, y + 1.0), (gx, y + h - 1.0), 0.7, ink(i));
        i += 1;
    }
    let mut i = 1;
    while (i as f32) * fine < h {
        let gy = y + i as f32 * fine;
        c.line(b, (x + 1.0, gy), (x + w - 1.0, gy), 0.7, ink(i));
        i += 1;
    }
}

// ---- the dial ------------------------------------------------------------------------------

/// KnobShape::Dial: a scale of eleven marks round a walnut-brown knob with a knurled edge
/// and a lit ivory index; what modulates it as the kit's rings, the value's arc from the
/// default in the magic eye's green, the default's notch. No look, a dial at 0.
fn dial(b: &mut Brush, c: &Kit<'_>, o: Pos2, r: f32, look: Option<&knob::KnobLook<'_>>, st: State) {
    let p = &c.p;
    let k = c.m.k;
    let (v, def) = look.map_or((0.0, 0.0), |l| {
        (l.value.clamp(0.0, 1.0), l.default.clamp(0.0, 1.0))
    });
    for i in 0..11 {
        let a = ang(i as f32 / 10.0);
        let big = i % 5 == 0;
        b.segment(
            at(o, (r + 4.0) * k, a),
            at(o, (r + if big { 8.5 } else { 6.5 }) * k, a),
            if big { 1.3 } else { 0.9 } * k,
            p.scale,
            false,
        );
    }
    if let Some(l) = look {
        // The first ring lies where the board draws a macro's reach, on the value's own arc.
        knob::paint_rings(b, o, c.s, st, l, (r + 2.6) * k - c.s.s(3.0));
    }
    if (v - def).abs() > 1e-3 {
        b.arc(
            o,
            (r + 2.6) * k,
            ang(v.min(def)),
            ang(v.max(def)),
            3.0 * k,
            p.acc,
            true,
        );
    }
    if def > 1e-3 && def < 1.0 - 1e-3 {
        let a = ang(def);
        b.segment(
            at(o, (r + 3.5) * k, a),
            at(o, (r + 10.0) * k, a),
            2.0 * k,
            p.ink,
            false,
        );
    }
    round_shadow(b, o, r * k, 2.5 * k, p.black0, 0.55);
    let lift = if st.hovered || st.active { 0.08 } else { 0.0 };
    let face = |c: Color32| mix(c, p.white, lift);
    b.circle(
        o,
        r * k,
        Fill::Stops(&[
            (0.0, face(p.dial0)),
            (0.6, face(p.dial1)),
            (1.0, face(p.dial2)),
        ]),
    );
    let n = (r * 1.5) as usize;
    let edge = with_alpha(mix(p.dial0, p.white, 0.18), 0.7);
    for i in 0..n {
        let a = TAU * i as f32 / n as f32;
        b.segment(
            at(o, r * 0.82 * k, a),
            at(o, (r - 0.8) * k, a),
            0.7 * k,
            edge,
            false,
        );
    }
    b.circle_stroke(o, (r - 0.6) * k, 1.3 * k, mix(p.dial0, p.white, 0.40));
    let cap = r * 0.66 * k;
    b.circle(
        o,
        cap,
        Fill::V(face(mix(p.dial0, p.white, 0.06)), face(p.dial1)),
    );
    let a = ang(v);
    b.segment(
        at(o, r * 0.18 * k, a),
        at(o, (r - 2.0) * k, a),
        (r * 0.10).max(2.0) * k,
        p.index,
        true,
    );
    if let Some(l) = look {
        knob::paint_live(b, o, c.s, st, l, (r + 2.6) * k, 3.0 * k);
    }
    if st.focused {
        let rr = (r + 6.0) * k;
        focus_ring(
            b,
            Rect::from_center_size(o, egui::Vec2::splat(2.0 * rr)),
            rr,
            c.s,
        );
    }
}

/// The vibrato's six-position selector: a chicken head on a dial plate, its positions
/// printed round it, `pos` chosen; the travel is [`stop_angle`]'s.
pub(super) fn selector(
    b: &mut Brush,
    c: &Kit<'_>,
    (cx, cy): (f32, f32),
    r: f32,
    pos: usize,
    labels: &[&str],
    st: State,
) {
    let p = &c.p;
    let k = c.m.k;
    let o = c.m.p(cx, cy);
    for (i, word) in labels.iter().enumerate() {
        let a = stop_angle(i);
        b.segment(
            at(o, (r + 3.0) * k, a),
            at(o, (r + 8.0) * k, a),
            1.3 * k,
            p.scale,
            false,
        );
        let (lx, ly) = (cx + (r + 19.0) * a.cos(), cy + (r + 19.0) * a.sin());
        let on = i == pos;
        let words = sans(11.5, if on { p.ink } else { p.dim }, on);
        c.put(
            b,
            words,
            (lx, ly + 4.0),
            Align2::CENTER_CENTER,
            Src::Str(word),
        );
    }
    let a = stop_angle(pos);
    round_shadow(b, o, r * k, 2.5 * k, p.black0, 0.55);
    b.circle(o, r * k, Fill::V(p.dial0, p.dial2));
    let rim = mix(p.dial0, p.white, if st.hovered { 0.6 } else { 0.40 });
    b.circle_stroke(o, (r - 0.6) * k, 1.3 * k, rim);
    let head = [
        at(o, (r + 2.0) * k, a),
        at(o, r * 0.42 * k, a + PI / 2.0),
        at(o, r * 0.6 * k, a + PI),
        at(o, r * 0.42 * k, a - PI / 2.0),
    ];
    b.polygon(&head, mix(p.bird0, p.bird1, 0.5));
    b.polyline(
        &[head[0], head[1], head[2], head[3], head[0]],
        0.6 * k,
        p.black0,
    );
    b.segment(
        at(o, r * 0.1 * k, a),
        at(o, (r - 1.0) * k, a),
        2.0 * k,
        p.index,
        true,
    );
    if st.focused {
        let rr = (r + 5.0) * k;
        focus_ring(
            b,
            Rect::from_center_size(o, egui::Vec2::splat(2.0 * rr)),
            rr,
            c.s,
        );
    }
}

/// The angle of the selector's stop `i` of six: 8 o'clock round to 4, screen radians.
pub(super) fn stop_angle(i: usize) -> f32 {
    (150.0 + 48.0 * i as f32).to_radians()
}

/// The stop nearest the pointer's direction `d` from the selector's centre.
pub(super) fn stop_at(d: egui::Vec2) -> usize {
    let deg = d.y.atan2(d.x).to_degrees();
    // Past straight down both ends of the travel are as far: the nearer side's.
    let deg = if deg < 90.0 { deg + 360.0 } else { deg };
    ((deg - 150.0) / 48.0).round().clamp(0.0, 5.0) as usize
}

// ---- the tab and the well --------------------------------------------------------------------

/// The skin's ivory stop tab: pressed down and lit when on (a full ivory face, its word dark,
/// a warm shadow under the lip); rocked back when off (a darker face under the rail's shadow).
fn stop_tab(b: &mut Brush, c: &Kit<'_>, r: (f32, f32, f32, f32), word: &str, st: State, size: f32) {
    let p = &c.p;
    let (x, y, w, h) = r;
    let ctx = b.ctx().clone();
    let set = |c: &Kit<'_>, ink: Color32, on: bool| {
        c.fitted(&ctx, sans(size, ink, on), Src::Str(word), w - 6.0)
    };
    // On or off, one baseline to a row of tabs (the board set an off word a point lower).
    let mid = (x + w * 0.5, y + h * 0.5 + size * 0.36);
    if st.lit {
        if p.glow > 0.0 {
            c.rect(
                b,
                (x - 2.0, y - 2.0, w + 4.0, h + 4.0),
                6.0,
                Fill::Solid(with_alpha(p.tab0, 0.10 * (p.glow / 2.4).min(1.0))),
            );
        }
        c.rect(
            b,
            (x, y + 2.0, w, h),
            4.0,
            Fill::Solid(super::dark(p, 0.45)),
        );
        c.rect(
            b,
            r,
            4.0,
            Fill::Stops(&[(0.0, p.tab0), (0.7, p.tab1), (1.0, p.tab2)]),
        );
        c.outline(b, r, 4.0, 0.8, p.tab_edge);
        let lip = y + h - 1.2;
        c.line(
            b,
            (x + 4.0, lip),
            (x + w - 4.0, lip),
            1.2,
            with_alpha(p.tab_lip, 0.6),
        );
        c.put(
            b,
            set(c, p.tab_ink, true),
            mid,
            Align2::CENTER_CENTER,
            Src::Str(word),
        );
    } else {
        let lift = if st.hovered { 0.12 } else { 0.0 };
        let f = |c: Color32| mix(c, p.white, lift);
        c.rect(
            b,
            (x, y + 1.0, w, h),
            4.0,
            Fill::Solid(super::dark(p, 0.35)),
        );
        let stops = [
            (0.0, f(p.tab_off2)),
            (0.35, f(p.tab_off1)),
            (1.0, f(p.tab_off0)),
        ];
        c.rect(b, r, 4.0, Fill::Stops(&stops));
        c.outline(b, r, 4.0, 0.8, p.ivory_ink);
        c.rect(
            b,
            (x + 1.0, y + 1.0, w - 2.0, 5.0),
            3.0,
            Fill::Solid(super::dark(p, 0.22)),
        );
        c.put(
            b,
            set(c, p.tab_off_ink, false),
            mid,
            Align2::CENTER_CENTER,
            Src::Str(word),
        );
    }
    if st.focused {
        focus_ring(b, c.m.r(x, y, w, h), 4.0 * c.m.k, c.s);
    }
}

/// A recessed value well (board rect): the number in the mono, its unit the kit's 3.5 points
/// after it in the dim sans, the pair centred.
fn value_well(b: &mut Brush, c: &Kit<'_>, r: (f32, f32, f32, f32), text: &str, st: State) {
    let p = &c.p;
    let k = c.m.k;
    let (x, y, w, h) = r;
    let rect = c.m.r(x, y, w, h);
    // The light on its lower lip, its own shape a hair lower: a line across the foot ended
    // short of the corners and squared them.
    let lip = (x, y + 0.8, w, h);
    c.rect(b, lip, 2.0, Fill::Solid(with_alpha(p.white, 0.10)));
    b.rrect(rect, 2.0 * k, Fill::Solid(p.well));
    let edge = if st.hovered {
        with_alpha(p.acc, 0.8)
    } else {
        with_alpha(p.well_edge, 0.6)
    };
    b.rrect_stroke(rect.shrink(0.5 * k), 2.0 * k, k, edge);
    let text = minus(text);
    let (num, unit) = bd::split(&text);
    let ctx = b.ctx().clone();
    let base = y + h * 0.5 + 12.5 * 0.36;
    let mut number = mono(12.5, p.ink, false);
    let mut small = sans(11.0, p.dim, false);
    let wide = |number: &Words, small: &Words| {
        let nw = c.tw(&ctx, number, Src::Str(num));
        if unit.is_empty() {
            (nw, 0.0)
        } else {
            (nw, 3.5 + c.tw(&ctx, small, Src::Str(unit)))
        }
    };
    let (mut nw, mut uw) = wide(&number, &small);
    if nw + uw > w - 9.5 {
        (number, small) = (c.exact(number), c.exact(small));
        (nw, uw) = wide(&number, &small);
    }
    let x0 = x + (w - nw - uw) * 0.5;
    c.put(b, number, (x0, base), Align2::LEFT_CENTER, Src::Str(num));
    if !unit.is_empty() {
        let at = (x0 + nw + 3.5, base);
        c.put(b, small, at, Align2::LEFT_CENTER, Src::Str(unit));
    }
}

// ---- controls ------------------------------------------------------------------------------

/// A number's reading, as the classic cells write it; a macro's is a percentage.
fn write_value(key: &str, unit: &str, x: f32, b: &mut String) {
    use std::fmt::Write as _;
    if key.starts_with("macro") {
        let _ = write!(b, "{:.0} %", x * 100.0);
    } else {
        super::super::parts::readout(key, unit, x, b);
    }
    if b.contains('-') {
        *b = minus(b);
    }
}

/// How a number of the console is drawn, in board points.
#[derive(Copy, Clone, Debug)]
pub(super) enum Look {
    /// A dial of the three cards: its slot's middle and width, its box's width, its card's
    /// top, its label's key. The label over it, its box under it.
    Dial {
        cx: f32,
        w: f32,
        well: f32,
        top: f32,
        label: &'static str,
    },
    /// A macro's: its centre; its value `at` (baseline) beside it.
    Macro { cx: f32, cy: f32 },
}

/// The dials' radii, and a macro's cell: its scale's square and its value beside it (what a
/// cell paints is clipped 12 points outside it: a cell round the dial alone cut «0 %» to «0»).
const DIAL_R: f32 = 20.0;
const MACRO_R: f32 = 19.0;
const MACRO_CELL: (f32, f32) = (104.0, 58.0);
/// A dial's cell: from its label's line to its well's foot, under its card's top.
const CELL_TOP: f32 = 32.5;
const CELL_H: f32 = 101.5;
/// Its well's height, at the cell's foot (the kit types the value there).
const WELL_H: f32 = 21.0;

/// A number of the instrument: the kit's cell under it (drag, wheel, keys, double-click to
/// its default, Ctrl+click or its menu to type, its menu's automation, modulation and learn,
/// a source dropped on it), drawn as the board draws it; one undo step per gesture. Its
/// reading is noted for the tests.
pub(super) fn number(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Kit<'_>,
    hits: &mut Hits,
    key: &str,
    look: Look,
) {
    let (track, spec, s, m) = (c.track, c.spec, c.s, &c.m);
    let Some(info) = spec.kind.param(key) else {
        return;
    };
    let (min, max, def, log) = (info.min, info.max, info.default, info.logarithmic);
    let mut v = spec.get(key);
    let mut rings = crate::views::inst::frame::rings_for(spec, key, s);
    let mut mod_rings = [(0.0, Color32::TRANSPARENT); crate::views::modulator::MAX_RINGS];
    let mut w = crate::views::inst::frame::wire(
        app,
        track,
        key,
        &mut v,
        (min, max, log),
        s,
        &mut mod_rings,
    );
    rings.extend_from_slice(&mod_rings[..w.n]);
    let name = t(info.label_key);
    let (pkey, unit) = (info.key, info.unit);
    let fmt = move |x: f32, b: &mut String| write_value(pkey, unit, x, b);
    let mut text = String::new();
    fmt(v, &mut text);
    // Where the playing takes the knob's place, the dot every modulated knob has stands at the
    // value in force.
    let force = c.play.swell.filter(|_| key == "swell" && w.on);
    let force = force.filter(|x| (x - v).abs() > 0.01);
    if let Some(x) = force {
        w.offer.live = Some((x - min) / (max - min));
        hits.live.push((key.to_string(), x));
    }
    let rect = match look {
        Look::Dial { cx, w, top, .. } => m.r(cx - w * 0.5, top + CELL_TOP, w, CELL_H),
        Look::Macro { cx, cy } => m.r(
            cx - MACRO_CELL.1 * 0.5,
            cy - MACRO_CELL.1 * 0.5,
            MACRO_CELL.0,
            MACRO_CELL.1,
        ),
    };
    let paint = |b: &mut Brush, _: Rect, _: &crate::kit::Style, st: State, l: &CellLook<'_>| {
        let kl = bd::look(l);
        let calm = State {
            focused: false,
            ..st
        };
        match look {
            Look::Dial {
                cx,
                w,
                well,
                top,
                label,
            } => {
                // Over the board's line, so that the dial's top tick, and a default's longer
                // one, stand clear of a «p» or a «g» at any scale.
                let words = sans(11.0, c.p.label, false);
                let words = c.fitted(b.ctx(), words, Src::Key(label), w - 5.0);
                c.put(
                    b,
                    words,
                    (cx, top + 43.0),
                    Align2::CENTER_CENTER,
                    Src::Key(label),
                );
                let cy = top + 80.0;
                dial(b, c, m.p(cx, cy), DIAL_R, kl, st);
                let well = (cx - well * 0.5, cy + DIAL_R + 13.0, well, WELL_H);
                value_well(b, c, well, l.value, calm);
            }
            Look::Macro { cx, cy } => {
                dial(b, c, m.p(cx, cy), MACRO_R, kl, st);
                let shown = nb(&minus(l.value));
                let at = (cx + 30.0, cy + 12.0);
                let words = mono(12.0, c.p.ink, false);
                c.put(b, words, at, Align2::LEFT_CENTER, Src::Str(&shown));
            }
        }
    };
    fn under(r: Rect, _: &crate::kit::Style) -> Rect {
        let k = r.height() / CELL_H;
        Rect::from_min_max(pos2(r.left(), r.bottom() - WELL_H * k), r.max)
    }
    fn beside(r: Rect, _: &crate::kit::Style) -> Rect {
        // From 28 right of the dial's centre, on the value's line.
        let k = r.height() / MACRO_CELL.1;
        let at = pos2(r.left() + 57.0 * k, r.center().y - 1.3 * k);
        Rect::from_min_size(at, vec2(47.0, 18.0) * k)
    }
    let mut cell = controls::Cell::new(v.clamp(min, max), min..=max, def.clamp(min, max))
        .log(log)
        .name(&name)
        .label(Src::Key(info.label_key))
        .format(&fmt)
        // What is typed is read in its unit: «35» into a percentage is 35 % (a macro stores
        // 0 … 1 with no unit of its own and prints a percentage).
        .unit(if pkey.starts_with("macro") { "%" } else { unit })
        .wheel(true)
        .rings(&rings)
        .face(controls::Face {
            size: rect.size() / s.k,
            value: match look {
                Look::Dial { .. } => under,
                Look::Macro { .. } => beside,
            },
            paint: &paint,
        });
    cell = if w.on {
        cell.automation(w.automated).modulation(w.offer)
    } else {
        cell.plain()
    };
    let mut child = bd::at(ui, rect);
    let out = cell.show(&mut child, s);
    let choice = if out.automate {
        Some(crate::kit::automate::Choice::Automate)
    } else {
        out.modulation
    };
    crate::views::inst::frame::wired(app, &w, choice, out.resp.rect);
    if let Some(x) = force.filter(|_| out.resp.hovered()) {
        let mut now = String::new();
        fmt(x, &mut now);
        let mut tip = crate::i18n::tf("face.organum.now_tip", &[("value", &now)]);
        if c.play.pedal {
            tip = format!("{tip} {}", t("face.organum.pedal_tip"));
        }
        hint::set_text(ui.ctx(), &name, &format!("{text}. {tip}"), Caps::PARAM);
        let offer = crate::kit::automate::Offer {
            automated: w.automated,
            typing: true,
            modulation: Some(w.offer),
        };
        crate::kit::automate::hint_drive(ui.ctx(), Some(offer));
    }
    hits.read(key, text);
    if let Some(x) = out.changed {
        let x = if info.stepped { x.round() } else { x };
        if x != spec.get(key) {
            app.set_inst_value(track, key, x, true);
        }
    }
    if out.done {
        app.end_gesture();
    }
    if spec.kind.modulatable(key) {
        if let Some(src) = out.resp.dnd_release_payload::<&'static str>() {
            app.connect_modulation(track, *src, key);
        }
    }
    hits.note(key, out.resp.rect);
}

/// A click target at `r` (screen) with its name and `tip` on the help line.
pub(super) fn press(
    ui: &mut egui::Ui,
    id: egui::Id,
    r: Rect,
    name: &str,
    tip: &str,
) -> egui::Response {
    let resp = ui.interact(r, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, tip, Caps::NONE);
    }
    resp
}

/// The parameter's name, as every editor says it.
pub(super) fn name_of(c: &Kit<'_>, key: &str) -> String {
    c.spec
        .kind
        .param(key)
        .map_or(String::new(), |i| t(i.label_key))
}

/// The kit's dot of a value in force (`knob::paint_live`), on a tab's corner at the board
/// point `at`.
fn live_dot(b: &mut Brush, c: &Kit<'_>, (x, y): (f32, f32)) {
    let (o, r) = (c.m.p(x, y), 2.4 * c.m.k);
    b.circle(o, r + b.px(), Fill::Solid(c.s.t.panel));
    b.circle(o, r, Fill::Solid(c.s.t.hue_mod));
}

/// A choice as ivory tabs side by side: `words` (their keys, the choice table's), `rects`
/// theirs on the board; the chosen one pressed down, each a click that sets `key` to its
/// index in one undo step.
#[allow(clippy::too_many_arguments)]
pub(super) fn tabs(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Kit<'_>,
    hits: &mut Hits,
    key: &str,
    words: &[&'static str],
    rects: &[(f32, f32, f32, f32)],
    size: f32,
    tip: &str,
) {
    app.controllers.inst_words.note(c.spec.kind, key, || {
        let srcs: Vec<Src<'static>> = words.iter().map(|w| Src::Key(w)).collect();
        crate::controllers_words::srcs(&srcs)
    });
    let chosen = c.spec.get(key).round().max(0.0) as usize;
    let name = name_of(c, key);
    let mut tip = t(tip);
    // The choice in force, where the playing has taken the place of the one chosen.
    let force = c.play.speed.filter(|i| key == "rot.speed" && *i != chosen);
    if let Some(word) = force.and_then(|i| words.get(i)) {
        let now = crate::i18n::tf("face.organum.speed_now", &[("speed", &t(word))]);
        tip = format!("{now} {}", t("face.organum.wheel_tip"));
        hits.live.push((key.to_string(), force.unwrap_or(0) as f32));
    }
    for (i, (word, r)) in words.iter().zip(rects).enumerate() {
        let rect = c.m.r(r.0, r.1, r.2, r.3);
        let id = egui::Id::new(("organ-console-tab", c.track.0, key, i));
        let word = t(word);
        let resp = press(ui, id, rect, &name, &format!("{word} \u{b7} {tip}"));
        let st = State::of(&resp, false).lit(i == chosen);
        with_brush(ui.painter(), |b| {
            stop_tab(b, c, *r, &word, st, size);
            if force == Some(i) {
                live_dot(b, c, (r.0 + r.2 - 8.0, r.1 + 9.0));
            }
        });
        let learning = crate::controllers::stepped_inst(app, ui, c.track, c.spec, key, &resp);
        if resp.clicked() && !learning && i != chosen {
            app.set_inst_value(c.track, key, i as f32, false);
        }
        hits.note(format!("{key}={i}"), rect);
    }
}

/// An on/off parameter as one ivory tab, pressed down while on; a click flips it.
#[allow(clippy::too_many_arguments)]
pub(super) fn toggle(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Kit<'_>,
    hits: &mut Hits,
    key: &str,
    word: &str,
    r: (f32, f32, f32, f32),
    tip: &str,
) {
    let on = c.spec.get(key) >= 0.5;
    let rect = c.m.r(r.0, r.1, r.2, r.3);
    let id = egui::Id::new(("organ-console-toggle", c.track.0, key));
    let resp = press(ui, id, rect, &name_of(c, key), &t(tip));
    let st = State::of(&resp, false).lit(on);
    with_brush(ui.painter(), |b| stop_tab(b, c, r, &t(word), st, 11.5));
    let learning = crate::controllers::stepped_inst(app, ui, c.track, c.spec, key, &resp);
    if resp.clicked() && !learning {
        app.set_inst_value(c.track, key, if on { 0.0 } else { 1.0 }, false);
    }
    hits.note(key, rect);
}

/// The steps the wheel or the arrow keys ask of a stepped control this frame: a notch of the
/// wheel over it, or an arrow while it has the keyboard, is one.
pub(super) fn steps(ui: &egui::Ui, resp: &egui::Response) -> i32 {
    let mut n = 0;
    if resp.has_focus() {
        ui.memory_mut(|m| {
            m.set_focus_lock_filter(
                resp.id,
                egui::EventFilter {
                    horizontal_arrows: true,
                    vertical_arrows: true,
                    ..Default::default()
                },
            )
        });
        crate::widgets::claim_arrow_keys(ui.ctx(), resp.id);
        use egui::Key;
        n += ui.input(|i| {
            (i.num_presses(Key::ArrowUp) + i.num_presses(Key::ArrowRight)) as i32
                - (i.num_presses(Key::ArrowDown) + i.num_presses(Key::ArrowLeft)) as i32
        });
    }
    let id = resp.id.with("wheel");
    if !resp.hovered() {
        ui.data_mut(|d| d.remove::<f32>(id));
        return n;
    }
    let dy = ui.input(|i| i.smooth_scroll_delta.y);
    if dy != 0.0 {
        // A notch arrives spread over a few frames: gathered, a step every 30 points.
        let sum = ui.data(|d| d.get_temp::<f32>(id)).unwrap_or(0.0) + dy;
        let whole = (sum / 30.0).trunc();
        ui.data_mut(|d| d.insert_temp(id, sum - whole * 30.0));
        n += whole as i32;
    }
    n
}

/// The inks a chart is printed in: a part that is off is printed dim.
pub(super) fn printed(p: &OrganumInk, on: bool) -> Color32 {
    if on {
        p.amber_p
    } else {
        p.pdim
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The selector's stops are where they are printed, and a pointer past either end keeps
    /// the end it is nearer to.
    #[test]
    fn the_selector_takes_the_nearest_stop() {
        for i in 0..6 {
            let a = stop_angle(i);
            assert_eq!(stop_at(vec2(a.cos(), a.sin()) * 30.0), i);
        }
        assert_eq!(stop_at(vec2(-0.2, 1.0)), 0, "under it, left");
        assert_eq!(stop_at(vec2(0.2, 1.0)), 5, "under it, right");
    }

    #[test]
    fn a_value_reads_with_a_true_minus() {
        let mut b = String::new();
        write_value("click", "dB", -6.0, &mut b);
        assert_eq!(b, "\u{2212}6.0 dB");
        b.clear();
        write_value("macro1", "", 0.35, &mut b);
        assert_eq!(b, "35 %");
    }
}
