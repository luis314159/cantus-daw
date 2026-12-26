//! The amplifier's plate (round 51): engraved metal with the mode on a pointer knob, the pilot
//! jewel, the clock's rocker and the six shapes as keys; and the rear plate on the covering.

use super::super::super::board::{Map, Words};
use super::super::super::host::FxHost;
use super::super::super::{controls, frame, modfx};
use super::super::{MODE_KEYS, MODE_WORDS};
use super::{bloom, dials, synced, Now};
use super::{Brush, Fill, Hits, Mode, Pos2, Rect, Style, TremorInk, TremorSettings};
use crate::kit::board::{self as part, at};
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, State};
use cantus_dsp::math;
use cantus_dsp::modfx_lfo::Shape;
use egui::{pos2, vec2, Align2, Color32, Sense, Vec2};
use std::f32::consts::{FRAC_PI_2, TAU};
use std::fmt::Write as _;

/// The plate and the rear plate, on the board.
const PLATE: (f32, f32, f32, f32) = (16.0, 308.0, 968.0, 206.0);
const REAR: (f32, f32, f32, f32) = (16.0, 522.0, 968.0, 82.0);
/// The rules between their three groups.
const RULES: [f32; 2] = [214.0, 690.0];
/// The baseline of the controls' names, and of the words under the wells' row.
const NAME: f32 = 336.0;
const FOOT: f32 = 495.5;
/// The mode's knob: its centre, its radius, its three places' angles from straight up.
const MODE_C: (f32, f32) = (115.0, 416.0);
const MODE_R: f32 = 27.0;
const MODE_OFF: [f32; 3] = [-0.85, 0.0, 0.85];
/// Each mode's word: its middle, its baseline, the width it answers over.
const MODE_AT: [(f32, f32, f32); 3] = [
    (65.0, 386.0, 64.0),
    (115.0, 369.0, 74.0),
    (167.0, 386.0, 66.0),
];
/// The rocker.
const ROCKER: (f32, f32, f32, f32) = (224.0, 353.0, 56.0, 104.0);
/// The shapes' first key, a key's size, the way to the next.
const SHAPE_0: (f32, f32) = (704.0, 350.0);
const SHAPE_SIZE: (f32, f32) = (48.0, 52.0);
const SHAPE_STEP: (f32, f32) = (54.0, 58.0);

/// Both plates and what is printed on them: the names, dim where a control is not used now,
/// the jewel, the tempo.
#[allow(clippy::too_many_arguments)]
pub(super) fn plates(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TremorInk,
    ts: &TremorSettings,
    now: Option<Now>,
    bpm: f32,
    buf: &mut String,
) {
    plate(b, m, p);
    rear(b, m, p);
    names(b, s, m, p, ts);
    jewel(b, m, p, level(ts, now));
    let sync = synced(ts);
    buf.clear();
    let _ = write!(buf, "{bpm:.0}\u{a0}{}", frame::tr("modfx.bpm"));
    let tempo = Words::new(11.0, if sync { p.label } else { p.dim }).mono_strong();
    let mid = Align2::CENTER_CENTER;
    tempo.put(b, s, m, (252.0, FOOT), 72.0, mid, Src::Str(buf));
}

/// A line of light beside an engraved one, or at a plate's edge.
fn light(p: &TremorInk, dark: f32, paper: f32) -> Color32 {
    with_alpha(p.white, if p.light { paper } else { dark })
}

/// The plate: its shadow, its brushed face, its lit top edge, its screws and its rules.
fn plate(b: &mut Brush, m: &Map, p: &TremorInk) {
    let k = m.k;
    let (x, y, w, h) = PLATE;
    let r = m.r(x, y, w, h);
    b.rrect_soft(
        r.translate(vec2(0.0, 2.5 * k)),
        m.s(6.0),
        Fill::Solid(with_alpha(p.black, p.shade)),
        4.0 * k,
    );
    b.rrect(r, m.s(6.0), Fill::V(p.plate0, p.plate1));
    b.rrect_stroke(r, m.s(6.0), k, p.edge);
    let (x0, x1) = (r.left() + m.s(1.0), r.right() - m.s(1.0));
    let groove = with_alpha(p.black, if p.light { 0.03 } else { 0.10 });
    let ridge = light(p, 0.02, 0.25);
    for i in 0..51 {
        let by = y + 4.0 * i as f32;
        if i > 0 {
            b.hline(x0, x1, m.p(0.0, by + 0.5).y, 0.7 * k, groove);
        }
        b.hline(x0, x1, m.p(0.0, by + 2.5).y, 0.7 * k, ridge);
    }
    let (x0, x1) = (r.left() + m.s(6.0), r.right() - m.s(6.0));
    b.hline(x0, x1, r.top() + 1.3 * k, k, light(p, 0.22, 0.95));
    for (cx, cy, turn) in [
        (x + 11.0, y + 11.0, 25.0f32),
        (x + w - 11.0, y + 11.0, 70.0),
        (x + 11.0, y + h - 11.0, 110.0),
        (x + w - 11.0, y + h - 11.0, 40.0),
    ] {
        let c = m.p(cx, cy);
        b.dot(c + vec2(0.0, 0.8 * k), 4.2 * k, with_alpha(p.black, 0.45));
        let steel = Fill::V(mix(p.screw, p.white, 0.4), mix(p.screw, p.black, 0.45));
        b.circle(c, 3.8 * k, steel);
        let slot = 2.7 * k * Vec2::angled(turn.to_radians());
        b.segment(c - slot, c + slot, 1.1 * k, p.screw_slot, false);
    }
    let rule = with_alpha(p.rule, if p.light { 0.7 } else { 0.8 });
    rules(b, m, (y + 16.0, y + h - 12.0), rule, light(p, 0.07, 0.8));
}

/// The two engraved rules between the groups, from and to board y, a lit line beside each.
fn rules(b: &mut Brush, m: &Map, (y0, y1): (f32, f32), ink: Color32, lit: Color32) {
    let (y0, y1) = (m.p(0.0, y0).y, m.p(0.0, y1).y);
    for x in RULES {
        let x = b.snap_mid(m.p(x, 0.0).x);
        b.vline(x, y0, y1, m.k, ink);
        b.vline(x + m.k, y0, y1, m.k, lit);
    }
}

/// The rear plate under it: a veil over the covering.
fn rear(b: &mut Brush, m: &Map, p: &TremorInk) {
    let k = m.k;
    let (x, y, w, h) = REAR;
    let r = m.r(x, y, w, h);
    b.rrect(r, m.s(6.0), Fill::Solid(with_alpha(p.rear, 0.88)));
    b.rrect_stroke(r, m.s(6.0), k, p.edge);
    let (x0, x1) = (r.left() + m.s(6.0), r.right() - m.s(6.0));
    b.hline(x0, x1, r.bottom() + 0.8 * k, k, light(p, 0.10, 0.5));
    let rule = with_alpha(p.rule, if p.light { 0.5 } else { 0.8 });
    rules(b, m, (y + 14.0, y + h - 14.0), rule, light(p, 0.06, 0.7));
}

/// Every control's name: the plate's on one baseline, the rear dials' beside them.
fn names(b: &mut Brush, s: &Style, m: &Map, p: &TremorInk, ts: &TremorSettings) {
    let ink = |on: bool| if on { p.label } else { p.dim };
    let word = |on: bool| Words::new(11.5, ink(on)).strong().caps(1.38);
    let mid = Align2::CENTER_CENTER;
    let edge = ts.lfo.shape.has_edge();
    for (x, wide, key, on) in [
        (MODE_C.0, 190.0, "fx.tremor.mode", true),
        (252.0, 72.0, "face.tremor.clock", true),
        (366.0, 136.0, "face.tremor.speed", true),
        (632.0, 104.0, "modfx.p.spread.short", true),
        (782.0, 156.0, "modfx.p.shape", true),
        (925.0, 104.0, "modfx.p.edge", edge),
    ] {
        word(on).put(b, s, m, (x, NAME), wide, mid, Src::Key(key));
    }
    let hero = Words::new(13.0, p.label).strong().caps(2.08);
    let depth = Src::Key("face.tremor.depth");
    hero.put(b, s, m, (506.0, NAME), 150.0, mid, depth);
    let beat = Words::new(11.0, p.dim).strong().caps(1.32);
    let key = Src::Key("face.tremor.beat");
    beat.put(b, s, m, (MODE_C.0, FOOT), 120.0, mid, key);
    let left = Align2::LEFT_CENTER;
    for (seat, key, on) in [
        (dials::XOVER, "fx.tremor.xover", ts.mode == Mode::Harmonic),
        (dials::SWING, "modfx.p.swing", synced(ts)),
        (dials::START, "face.tremor.start", true),
        (dials::OUTPUT, "fx.tremor.out", true),
    ] {
        let from = (seat.c.0 + 40.0, 554.0);
        word(on).put(b, s, m, from, 104.0, left, Src::Key(key));
    }
}

/// How much of the left channel the movement lets through now, 0 … 1; none while the unit
/// hears nothing.
fn level(ts: &TremorSettings, now: Option<Now>) -> f32 {
    let Some(n) = now.filter(|n| n.sounds) else {
        return 0.0;
    };
    if ts.mode == Mode::Pan {
        0.5 + 0.5 * ts.depth * n.lfo
    } else {
        1.0 - ts.depth * (0.5 - 0.5 * n.lfo)
    }
}

/// The pilot jewel, as bright as the level let through (`g`, 0 … 1).
fn jewel(b: &mut Brush, m: &Map, p: &TremorInk, g: f32) {
    let g = g.clamp(0.0, 1.0);
    let k = m.k;
    let c = m.p(MODE_C.0, 465.0);
    let r = 10.0 * k;
    if g > 0.05 {
        let reach = r + 10.0 * k;
        let halo = [
            (0.0, with_alpha(p.acc, 0.50 * g)),
            (1.0, with_alpha(p.acc, 0.0)),
        ];
        let clip = Rect::from_center_size(c, Vec2::splat(2.0 * reach));
        b.radial(clip, c, Vec2::splat(reach), &halo, 12);
    }
    b.dot(c + vec2(0.0, k), r + 3.0 * k, with_alpha(p.black, 0.45));
    let ring = [
        (0.0, p.jewel_rim0),
        (0.5, p.jewel_rim1),
        (1.0, p.jewel_rim2),
    ];
    b.circle(c, r + 2.6 * k, Fill::Stops(&ring));
    b.dot(c, r + 0.6 * k, p.jewel_hole);
    // The stone, lit from its upper left.
    let hot = mix(p.unlit0, p.jewel0, g);
    let mid = mix(p.unlit1, p.jewel1, g);
    let deep = mix(p.unlit2, p.jewel2, g);
    const ROUND: usize = 32;
    let feather = 0.5 * b.px();
    let spot = vec2(-0.16, -0.28) * r;
    let steps = [0.0, 0.3 * r, 0.6 * r, 0.8 * r, r - feather, r + feather];
    b.grid(ROUND + 1, steps.len(), |i, j| {
        let q = steps[j] * Vec2::angled(TAU * (i % ROUND) as f32 / ROUND as f32);
        let t = ((q - spot).length() / (1.44 * r)).min(1.0);
        let ink = if j + 1 == steps.len() {
            Color32::TRANSPARENT
        } else if t < 0.42 {
            mix(hot, mid, t / 0.42)
        } else {
            mix(mid, deep, (t - 0.42) / 0.58)
        };
        (c + q, ink)
    });
    for i in 0..8 {
        let a = TAU * i as f32 / 8.0 + 0.2;
        let facet = with_alpha(p.white, 0.26);
        b.segment(
            at(c, 0.42 * r, a),
            at(c, 0.96 * r, a),
            0.7 * k,
            facet,
            false,
        );
    }
    b.circle_stroke(c, 0.42 * r, 0.7 * k, with_alpha(p.white, 0.30));
}

/// The mode on a pointer knob: its three places printed round it, each a key; the knob steps
/// to the next.
#[allow(clippy::too_many_arguments)]
pub(super) fn modes(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TremorInk,
    ts: &TremorSettings,
    hits: &mut Hits,
) {
    let k = m.k;
    let now = ts.mode as usize;
    let c = m.p(MODE_C.0, MODE_C.1);
    let name = frame::tr("fx.tremor.mode");
    for (i, (x, y, wide)) in MODE_AT.into_iter().enumerate() {
        let r = m.r(x - 0.5 * wide, y - 12.0, wide, 17.0);
        hits.modes[i] = r;
        let resp = ui.interact(r, ui.id().with(("tremor-mode", i)), Sense::click());
        let word = frame::tr(MODE_KEYS[i]);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, i == now, word)
        });
        let st = State::of(&resp, false).lit(i == now);
        with_brush(ui.painter(), |b| {
            let a = MODE_OFF[i] - FRAC_PI_2;
            let (w, ink) = if i == now {
                (2.2, p.acc)
            } else {
                (1.4, p.mark)
            };
            let (near, far) = ((MODE_R + 5.0) * k, (MODE_R + 12.0) * k);
            b.segment(at(c, near, a), at(c, far, a), w * k, ink, false);
            let ink = if i == now {
                p.acc_t
            } else if st.hovered {
                p.ink
            } else {
                p.label
            };
            let words = Words::new(11.0, ink).strong().caps(0.55);
            let (mid, key) = (Align2::CENTER_CENTER, Src::Key(MODE_KEYS[i]));
            words.put(b, s, m, (x, y), wide + 14.0, mid, key);
            if st.focused {
                focus_ring(b, r, m.s(3.0), s);
            }
        });
        let learnt = controls::stepped_offer(ui, s, host, "mode", name, &resp);
        if resp.clicked() && i != now && !learnt {
            host.set("mode", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), word, frame::tr(MODE_WORDS[i]), Caps::NONE);
        }
    }
    // The knob itself: a click steps to the next place.
    let r = Rect::from_center_size(c, Vec2::splat(2.0 * MODE_R * k));
    hits.selector = r;
    let resp = ui.interact(r, ui.id().with("tremor-selector"), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        pointer_knob(b, c, MODE_R * k, MODE_OFF[now] - FRAC_PI_2, p, k);
        if st.hovered || st.active {
            let ink = with_alpha(p.acc, 0.55);
            b.circle_stroke(c, (MODE_R + 0.5) * k, k, ink);
        }
        if st.focused {
            let rr = (MODE_R + 2.0) * k;
            focus_ring(b, Rect::from_center_size(c, Vec2::splat(2.0 * rr)), rr, s);
        }
    });
    let learnt = controls::stepped_offer(ui, s, host, "mode", name, &resp);
    if resp.clicked() && !learnt {
        host.set("mode", ((now + 1) % 3) as f32, None);
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, frame::tr(MODE_WORDS[now]), Caps::NONE);
    }
}

/// A black knob with a bar across it, its nose at the angle `a`.
fn pointer_knob(b: &mut Brush, c: Pos2, r: f32, a: f32, p: &TremorInk, k: f32) {
    let up = |by: f32| mix(p.body, p.white, by);
    let down = |by: f32| mix(p.body, p.black, by);
    part::round_shadow(b, c, r, 2.0 * k, p.black, 0.6);
    b.circle(c, r, Fill::V(up(0.22), down(0.5)));
    b.circle_stroke(c, r - 0.5 * k, k, with_alpha(p.black, 0.8));
    let (sn, cs) = math::sin_cos(a);
    let q = |d: f32, w: f32| pos2(c.x + cs * d - sn * w, c.y + sn * d + cs * w);
    let bar = [
        q(3.0 * k - r, 7.0 * k),
        q(r - 8.0 * k, 7.0 * k),
        q(r - 1.5 * k, 2.2 * k),
        q(r - 1.5 * k, -2.2 * k),
        q(r - 8.0 * k, -7.0 * k),
        q(3.0 * k - r, -7.0 * k),
    ];
    // Lit from above as one piece: a fan of shaded triangles, then its dark edge over the
    // seam with the knob.
    let (mut top, mut foot) = (f32::INFINITY, f32::NEG_INFINITY);
    for v in bar {
        top = top.min(v.y);
        foot = foot.max(v.y);
    }
    let shade = |v: Pos2| mix(up(0.36), down(0.2), (v.y - top) / (foot - top).max(1e-3));
    for i in 1..bar.len() - 1 {
        let tri = [bar[0], bar[i], bar[i + 1]];
        b.shaded_tri(tri, tri.map(shade));
    }
    let mut round = [Pos2::ZERO; 7];
    round[..6].copy_from_slice(&bar);
    round[6] = bar[0];
    b.polyline(&round, 0.8 * k, p.black);
    b.segment(
        q(2.0 * k, 0.0),
        q(r - 3.0 * k, 0.0),
        2.4 * k,
        p.pointer,
        false,
    );
}

/// The clock on a rocker: Free over Sync, the pressed half sunk and lit.
pub(super) fn clock(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TremorInk,
    hits: &mut Hits,
) {
    let k = m.k;
    let sync = modfx::synced(host);
    let (x, y, w, h) = ROCKER;
    let half = 0.5 * h;
    with_brush(ui.painter(), |b| {
        let bed = m.r(x - 3.0, y - 3.0, w + 6.0, h + 6.0);
        b.rrect(bed, m.s(5.0), Fill::Solid(p.rock_bg));
    });
    let name = frame::tr("modfx.p.sync");
    for (i, key) in ["face.tremor.free", "face.tremor.sync"]
        .into_iter()
        .enumerate()
    {
        let top = y + i as f32 * half;
        let r = m.r(x, top, w, half);
        hits.clock[i] = r;
        let on = (i == 1) == sync;
        let resp = ui.interact(r, ui.id().with(("tremor-clock", i)), Sense::click());
        let word = frame::tr(key);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let st = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            let (x0, x1) = (r.left() + 3.0 * k, r.right() - 3.0 * k);
            if on {
                b.rrect(r, m.s(3.0), Fill::V(p.rock_on0, p.rock_on1));
                // Sunk: the shade of the edge above it.
                let deep = with_alpha(p.black, if p.light { 0.16 } else { 0.35 });
                let edge = m.r(x, top, w, 7.0);
                b.rrect(edge, m.s(3.0), Fill::V(deep, with_alpha(p.black, 0.0)));
            } else {
                b.rrect(r, m.s(3.0), Fill::V(p.rock0, p.rock1));
                b.hline(x0, x1, r.top() + 1.2 * k, k, light(p, 0.18, 0.9));
            }
            let ink = if on {
                p.acc_t
            } else if st.hovered {
                p.ink
            } else if p.light {
                p.label
            } else {
                p.dim
            };
            let words = Words::new(11.0, ink).strong().caps(0.55);
            let at = (x + 0.5 * w, top + 0.5 * half + 4.0);
            words.put(b, s, m, at, w, Align2::CENTER_CENTER, Src::Key(key));
            if st.focused {
                focus_ring(b, r, 3.0 * k, s);
            }
        });
        let learnt = controls::stepped_offer(ui, s, host, "sync", name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set("sync", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), name, word, Caps::NONE);
        }
    }
}

/// The six shapes as keys, three a row; the chosen one sunk and lit, its name in the well
/// under them.
pub(super) fn shapes(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TremorInk,
    hits: &mut Hits,
) {
    let k = m.k;
    let now = host.spec().get("shape").round().max(0.0) as usize;
    let name = host
        .spec()
        .kind
        .param("shape")
        .map_or("", |q| frame::tr(q.label_key));
    let (w, h) = SHAPE_SIZE;
    for (i, shape) in Shape::ALL.into_iter().enumerate() {
        let x = SHAPE_0.0 + (i % 3) as f32 * SHAPE_STEP.0;
        let y = SHAPE_0.1 + (i / 3) as f32 * SHAPE_STEP.1;
        let r = m.r(x, y, w, h);
        hits.shapes[i] = r;
        let on = i == now;
        let resp = ui.interact(r, ui.id().with(("tremor-shape", i)), Sense::click());
        let word = frame::tr(modfx::SHAPE_KEYS[i]);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let st = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            let radius = m.s(4.0);
            let under = with_alpha(p.black, if p.light { 0.2 } else { 0.35 });
            b.rrect(r.translate(vec2(0.0, 1.5 * k)), radius, Fill::Solid(under));
            if on {
                b.rrect(r, radius, Fill::Solid(p.btn_on));
                b.rrect_stroke(r, radius, 1.6 * k, p.acc);
            } else {
                b.rrect(r, radius, Fill::V(p.btn0, p.btn1));
                let edge = if st.hovered { p.label } else { p.rock_bg };
                b.rrect_stroke(r, radius, 0.8 * k, edge);
                let (x0, x1) = (r.left() + 4.0 * k, r.right() - 4.0 * k);
                b.hline(x0, x1, r.top() + 1.3 * k, k, light(p, 0.14, 0.9));
            }
            let glyph = m.r(x + 10.0, y + 17.0, 28.0, 18.0);
            let ink = if on { p.acc_t } else { p.label };
            let glow = if on { bloom(p) } else { 0.0 };
            draw_shape(b, glyph, shape, ink, with_alpha(p.acc, 0.35 * glow), k);
            if st.focused {
                focus_ring(b, r, radius, s);
            }
        });
        let learnt = controls::stepped_offer(ui, s, host, "shape", name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set("shape", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), word, frame::tr("modfx.shape_tip"), Caps::NONE);
        }
    }
    with_brush(ui.painter(), |b| {
        dials::well(b, m, p, 782.0, dials::WELL, 156.0);
        let words = Words::new(12.5, p.ink).weight(crate::kit::skin::Weight::Medium);
        let key = modfx::SHAPE_KEYS[now.min(Shape::ALL.len() - 1)];
        let at = (782.0, dials::WELL + 15.2);
        words.put(b, s, m, at, 148.0, Align2::CENTER_CENTER, Src::Key(key));
    });
}

/// A shape as its key draws it, in `r`; `glow` round it (none: transparent). Random is four
/// steps: one step alone reads as a line.
fn draw_shape(b: &mut Brush, r: Rect, shape: Shape, ink: Color32, glow: Color32, k: f32) {
    let line = |b: &mut Brush, pts: &[Pos2]| {
        if glow.a() > 0 {
            b.glow_polyline(pts, 1.8 * k, ink, glow, 5.0 * k);
        } else {
            b.polyline(pts, 1.8 * k, ink);
        }
    };
    let on = |(x, v): (f32, f32)| {
        pos2(
            r.left() + r.width() * x,
            r.center().y - 0.5 * r.height() * v,
        )
    };
    match shape {
        Shape::Sine => {
            let wave: [Pos2; 41] = std::array::from_fn(|i| {
                let x = i as f32 / 40.0;
                on((x, math::sin(TAU * x)))
            });
            line(b, &wave);
        }
        Shape::Triangle => {
            line(
                b,
                &[(0.0, 0.0), (0.25, 1.0), (0.75, -1.0), (1.0, 0.0)].map(on),
            );
        }
        Shape::Square => {
            let pts = [
                (0.0, -1.0),
                (0.0, 1.0),
                (0.5, 1.0),
                (0.5, -1.0),
                (1.0, -1.0),
                (1.0, 1.0),
            ];
            line(b, &pts.map(on));
        }
        Shape::SawUp => {
            let pts = [
                (0.0, -1.0),
                (0.5, 1.0),
                (0.5, -1.0),
                (1.0, 1.0),
                (1.0, -1.0),
            ];
            line(b, &pts.map(on));
        }
        Shape::SawDown => {
            let pts = [
                (0.0, -1.0),
                (0.0, 1.0),
                (0.5, -1.0),
                (0.5, 1.0),
                (1.0, -1.0),
            ];
            line(b, &pts.map(on));
        }
        Shape::Random => {
            const STEPS: [f32; 4] = [0.35, -0.75, 0.95, -0.25];
            let pts: [Pos2; 8] = std::array::from_fn(|i| {
                let (step, end) = (i / 2, i % 2);
                on(((step + end) as f32 / 4.0, STEPS[step]))
            });
            line(b, &pts);
        }
    }
}
