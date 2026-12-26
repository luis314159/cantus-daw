//! Tonsor's hands: the ceiling's handle beside the wave, and the three printed boxes on the
//! carbon — Input, Shape, Output — with their knurled knobs, their bat levers, the
//! oversampling's column and the Δ key. Places are the board's
//! (`tools/design/r51polish/tonsor.py`), in points of its 1000 × 640 window.

use super::super::{CURVE_KEYS, CURVE_TIPS, OS_KEYS};
use super::knobs::{knob, AXIS, CEILING, DRIVE, KNEE, NAME, OUTPUT};
use super::{scope, Blade, Grab, Hits};
use crate::kit::board as part;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::TonsorInk;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State, Style};
use crate::views::fx::board::{Map, Words};
use crate::views::fx::host::FxHost;
use crate::views::fx::{board_parts as parts, controls, frame};
use cantus_dsp::math::{db_to_gain, log10};
use cantus_dsp::tonsor::TonsorSettings;
use egui::{pos2, vec2, Align2, Pos2, Rect, Response, Sense, Vec2};
use std::fmt::Write as _;

// ---- the ceiling's handle ----------------------------------------------------------------

/// The handle's tip, just past the wave's right end, and its body's width with the tip.
const TIP: f32 = scope::X1 + 3.0;
const HANDLE: f32 = 51.0;
/// The lowest ceiling the unit takes, dB.
const LOWEST: f32 = -24.0;

/// The ceiling's handle and its blade: a drag moves it from where it stood — never to the
/// pointer — one undo step a drag; a double-click puts it at 0 dB, in one.
#[allow(clippy::too_many_arguments)]
pub(super) fn ceiling(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TonsorInk,
    ts: &TonsorSettings,
    blade: &mut Blade,
) {
    let k = m.k;
    let ceil = ts.ceiling_db.min(0.0);
    let y = scope::MID - scope::FULL * db_to_gain(ceil);
    let handle = m.r(TIP, y - 9.0, HANDLE, 36.0);
    blade.hits.handle = handle;
    let wave = scope::wave_rect(m);
    let line = Rect::from_x_y_ranges(
        wave.left()..=handle.left(),
        (m.p(0.0, y).y - 7.0 * k)..=(m.p(0.0, y).y + 7.0 * k),
    );
    let sense = Sense::click_and_drag();
    let on_line = ui.interact(line, ui.id().with("tonsor-blade"), sense);
    let on_handle = ui.interact(handle, ui.id().with("tonsor-ceiling"), sense);
    let name = frame::tr("fx.tonsor.ceil");
    on_handle.widget_info(|| egui::WidgetInfo::slider(true, f64::from(ceil), name));
    for resp in [&on_line, &on_handle] {
        haul(host, ui, m, resp, ceil, &mut blade.grab);
        if resp.hovered() || resp.dragged() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
            let tip = frame::tr("face.tonsor.ceil_tip");
            hint::set_text(ui.ctx(), name, tip, Caps::NONE);
        }
    }
    let mut st = State::of(&on_handle, false);
    let line = State::of(&on_line, false);
    st.hovered |= line.hovered;
    st.active |= line.active;
    let buf = &mut blade.buf;
    with_brush(ui.painter(), |b| {
        let up = if st.hovered || st.active { 0.25 } else { 0.0 };
        let stops = [p.handle0, p.handle1, p.handle2].map(|c| mix(c, p.white, up));
        // The body, and the point that touches the blade: one shape under one light.
        let body = Rect::from_min_max(m.p(TIP + 9.0, y - 9.0), m.p(TIP + HANDLE, y + 27.0));
        let ramp = [(0.0, stops[0]), (0.5, stops[1]), (1.0, stops[2])];
        let tip = m.p(TIP, y);
        let (up, down) = (body.left_top(), m.p(TIP + 9.0, y + 9.0));
        let half = stops[1];
        b.rect(body, Fill::Stops(&ramp));
        b.shaded_tri([up, down, tip], [stops[0], half, mix(stops[0], half, 0.5)]);
        let edge = [
            tip,
            up,
            body.right_top(),
            body.right_bottom(),
            body.left_bottom(),
            down,
        ];
        parts::outline(b, &edge, k, p.black);
        let mid = TIP + 9.0 + (HANDLE - 9.0) * 0.5;
        buf.clear();
        let _ = if ceil > -0.05 {
            write!(buf, "0.0")
        } else {
            write!(buf, "\u{2212}{:.1}", -ceil)
        };
        let value = Words::new(12.5, p.handle_ink).mono_semibold();
        let at = (mid, y + 6.0);
        value.put(b, s, m, at, 42.0, Align2::CENTER_CENTER, Src::Str(buf));
        let unit = Words::new(11.0, p.handle_unit).strong();
        let word = Src::Str(if ts.true_peak { "dBTP" } else { "dBFS" });
        unit.put(b, s, m, (mid, y + 21.0), 42.0, Align2::CENTER_CENTER, word);
        let word = parts::caps(11.0, p.steel, 0.04);
        let at = (TIP + HANDLE, y - 16.0);
        let key = Src::Key("fx.tonsor.ceil");
        word.put(b, s, m, at, 90.0, Align2::RIGHT_CENTER, key);
        if st.focused {
            focus_ring(b, handle, 3.0 * k, s);
        }
    });
}

/// What `resp` — the blade or its handle — does to the ceiling, now at `ceil` dB.
fn haul(
    host: &mut dyn FxHost,
    ui: &egui::Ui,
    m: &Map,
    resp: &Response,
    ceil: f32,
    grab: &mut Option<Grab>,
) {
    if resp.drag_started() {
        let from = ui.input(|i| i.pointer.press_origin());
        *grab = from.map(|at| Grab {
            y: at.y,
            gain: db_to_gain(ceil),
        });
    }
    if resp.dragged() {
        if let (Some(g), Some(at)) = (*grab, resp.interact_pointer_pos()) {
            let v = (g.gain + (g.y - at.y) / m.s(scope::FULL)).clamp(0.05, 1.0);
            let db = (20.0 * log10(v)).clamp(LOWEST, 0.0);
            let db = (db * 10.0).round() / 10.0;
            if at.y != g.y && (db - ceil).abs() > 1e-3 {
                host.set("ceil", db, Some("ceil"));
            }
        }
    }
    if resp.drag_stopped() {
        *grab = None;
        host.end_gesture();
    }
    if resp.double_clicked() && ceil != 0.0 {
        host.set("ceil", 0.0, None);
    }
}

// ---- the bats ----------------------------------------------------------------------------

/// A place of a bat lever: its word and its value, where the word stands from the nut and on
/// which side of that point, where the lever points (degrees), and what it does.
struct Place {
    word: &'static str,
    value: f32,
    at: (f32, f32),
    align: Align2,
    deg: f32,
    tip: &'static str,
}

const MATCH: [Place; 2] = on_off("tonsor.match.1", "tonsor.match.0", "tonsor.match_tip");
const TRUE_PEAK: [Place; 2] = on_off("tonsor.tp.1", "tonsor.tp.0", "tonsor.tp_tip");
const CURVE: [Place; 3] = [
    Place {
        word: CURVE_KEYS[0],
        value: 0.0,
        at: (-36.0, -14.0),
        align: Align2::RIGHT_CENTER,
        deg: -138.0,
        tip: CURVE_TIPS[0],
    },
    Place {
        word: CURVE_KEYS[1],
        value: 1.0,
        at: (0.0, -38.0),
        align: Align2::CENTER_CENTER,
        deg: -90.0,
        tip: CURVE_TIPS[1],
    },
    Place {
        word: CURVE_KEYS[2],
        value: 2.0,
        at: (36.0, -14.0),
        align: Align2::LEFT_CENTER,
        deg: -42.0,
        tip: CURVE_TIPS[2],
    },
];

/// A switch's two places: on over the nut, off under it.
const fn on_off(on: &'static str, off: &'static str, tip: &'static str) -> [Place; 2] {
    [
        Place {
            word: on,
            value: 1.0,
            at: (0.0, -38.0),
            align: Align2::CENTER_CENTER,
            deg: -90.0,
            tip,
        },
        Place {
            word: off,
            value: 0.0,
            at: (0.0, 46.0),
            align: Align2::CENTER_CENTER,
            deg: 90.0,
            tip,
        },
    ]
}

/// A bat lever of `key` at `cx`: each place's word chooses it, a click on the nut steps to
/// the next. The nut's rect; the words' go to `words`.
#[allow(clippy::too_many_arguments)]
fn bat(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TonsorInk,
    key: &'static str,
    (cx, spacing): (f32, f32),
    places: &[Place],
    words: &mut [Rect],
) -> Rect {
    let k = m.k;
    let spec = host.spec();
    let Some(info) = spec.param(key) else {
        return Rect::NOTHING;
    };
    let (v, title) = (spec.get(key), info.label_key);
    let near = |q: &Place| (q.value - v).abs() < 0.5;
    let now = places.iter().position(near).unwrap_or(0);
    let name = frame::tr(title);
    with_brush(ui.painter(), |b| {
        let word = parts::caps(11.5, p.label, spacing);
        let at = (cx, NAME);
        word.put(b, s, m, at, 130.0, Align2::CENTER_CENTER, Src::Key(title));
    });
    for (i, q) in places.iter().enumerate() {
        let (x, y) = (cx + q.at.0, AXIS + q.at.1);
        let on = i == now;
        let ink = |st: State| match (on, st.hovered) {
            (true, _) => p.acc_t,
            (false, true) => p.label,
            _ => p.dim,
        };
        let face = parts::caps(11.5, p.dim, 0.05);
        let wide = with_brush(ui.painter(), |b| {
            parts::width(b, s, m, &face, Src::Key(q.word))
        });
        let left = match q.align.x() {
            egui::Align::Min => x,
            egui::Align::Center => x - wide * 0.5,
            egui::Align::Max => x - wide,
        };
        let r = m.r(left - 5.0, y - 14.0, wide + 10.0, 20.0);
        let id = ui.id().with(("tonsor-bat", key, i));
        let resp = ui.interact(r, id, Sense::click());
        let label = frame::tr(q.word);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, label)
        });
        let st = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            let face = parts::caps(11.5, ink(st), 0.05);
            face.put(b, s, m, (x, y), wide + 6.0, q.align, Src::Key(q.word));
            if st.focused {
                focus_ring(b, r, 3.0 * k, s);
            }
        });
        if let Some(slot) = words.get_mut(i) {
            *slot = r;
        }
        let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set(key, q.value, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), label, frame::tr(q.tip), Caps::NONE);
        }
    }
    let c = m.p(cx, AXIS);
    let nut = Rect::from_center_size(c, Vec2::splat(30.0 * k));
    let resp = ui.interact(nut, ui.id().with(("tonsor-nut", key)), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        lever(b, c, places[now].deg.to_radians(), p, k);
        if st.hovered || st.active {
            b.circle_stroke(c, 15.0 * k, k, with_alpha(p.acc, 0.55));
        }
        if st.focused {
            focus_ring(b, nut, 15.0 * k, s);
        }
    });
    let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
    if resp.clicked() && !learnt {
        host.set(key, places[(now + 1) % places.len()].value, None);
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, frame::tr(places[now].tip), Caps::NONE);
    }
    nut
}

/// The hex nut, the hole in it, and the lever out of it at the angle `a`.
fn lever(b: &mut Brush, c: Pos2, a: f32, p: &TonsorInk, k: f32) {
    part::round_shadow(b, c, 14.0 * k, 1.5 * k, p.black, 0.5);
    let hexa: [Pos2; 6] =
        std::array::from_fn(|i| part::at(c, 14.0 * k, (30.0 + 60.0 * i as f32).to_radians()));
    let (top, foot) = (c - vec2(0.0, 14.0 * k), c + vec2(0.0, 14.0 * k));
    parts::ramp_shape(b, &hexa, top, foot, [p.nut0, p.nut1, p.nut2]);
    parts::outline(b, &hexa, 0.8 * k, p.nut_edge);
    let edge = [
        with_alpha(p.white, 0.7),
        with_alpha(mix(p.white, p.black, 0.3), 0.5),
        with_alpha(p.black, 0.35),
    ];
    parts::rim(b, c, 10.6 * k, k, edge);
    b.circle(c, 8.0 * k, Fill::V(p.hole0, p.hole1));
    // The lever: a taper from the nut to its round tip.
    const LONG: f32 = 25.0;
    let along = Vec2::angled(a);
    let across = vec2(-along.y, along.x);
    let at = |d: f32, w: f32| c + (along * d + across * w) * k;
    let body = [at(0.0, 2.6), at(LONG, 4.4), at(LONG, -4.4), at(0.0, -2.6)];
    let tip = at(LONG, 0.0);
    let off = vec2(1.5, 3.0) * k;
    let shade = with_alpha(p.black, 0.28);
    b.polygon(&body.map(|q| q + off), shade);
    b.dot(tip + off, 5.0 * k, shade);
    let steel = [p.lever0, p.lever1, p.lever2];
    let (lit, dark) = (at(LONG * 0.5, 5.0), at(LONG * 0.5, -5.0));
    parts::ramp_shape(b, &body, lit, dark, steel);
    parts::outline(b, &body, 0.8 * k, p.lever_edge);
    b.dot(tip, 5.0 * k, p.tip2);
    let round = Rect::from_center_size(tip, Vec2::splat(10.0 * k));
    let ball = [
        (0.0, p.white),
        (0.5, p.tip1),
        (1.0, with_alpha(p.tip2, 0.0)),
    ];
    let lamp = tip + vec2(-1.2, -2.0) * k;
    b.radial(round, lamp, Vec2::splat(2.8 * k), &ball, 8);
    b.circle_stroke(tip, 5.0 * k, 0.8 * k, p.lever_edge);
    // The lever's own steel over the tip's edge, so the two are one piece.
    let neck = [
        at(4.0, 1.9),
        at(LONG - 2.0, 3.4),
        at(LONG - 2.0, -3.4),
        at(4.0, -1.9),
    ];
    parts::ramp_shape(b, &neck, lit, dark, steel);
}

// ---- the boxes, the column and the key ---------------------------------------------------

/// The printed boxes: x, width and title; their top and height.
const BOXES: [(f32, f32, &str); 3] = [
    (16.0, 250.0, "face.tonsor.input"),
    (278.0, 416.0, "face.tonsor.shape"),
    (706.0, 278.0, "tonsor.card.output"),
];
const BOX: (f32, f32) = (396.0, 208.0);

/// A printed box: one line round its controls, open where its title stands.
fn legend(b: &mut Brush, s: &Style, m: &Map, p: &TonsorInk, (x, w, key): (f32, f32, &'static str)) {
    let (y, h) = BOX;
    let title = parts::caps(12.0, p.label, 0.14);
    let left = x + 16.0;
    let wide = parts::width(b, s, m, &title, Src::Key(key));
    let mut pts: [Pos2; 22] = [Pos2::ZERO; 22];
    pts[0] = m.p(left - 7.0, y);
    // The corners, anticlockwise from the top left: each a quarter turn of radius 4.
    let r = 4.0;
    let corners = [
        (x + r, y + r, 270.0),
        (x + r, y + h - r, 180.0),
        (x + w - r, y + h - r, 90.0),
        (x + w - r, y + r, 0.0),
    ];
    for (i, (cx, cy, from)) in corners.into_iter().enumerate() {
        for j in 0..5 {
            let a = (from - 22.5 * j as f32).to_radians();
            pts[1 + i * 5 + j] = part::at(m.p(cx, cy), r * m.k, a);
        }
    }
    pts[21] = m.p(left + wide + 8.0, y);
    let line = mix(p.base, p.legend, p.leg);
    b.polyline(&pts, 1.2 * m.k, line);
    let at = (left, y + 4.2);
    let align = Align2::LEFT_CENTER;
    title.put(b, s, m, at, wide + 6.0, align, Src::Key(key));
}

/// The oversampling's column: x and width, top and height.
const COLUMN: (f32, f32, f32, f32) = (598.0, 442.0, 64.0, 142.0);

/// The oversampling, 16× at the top to 1× at the foot, the chosen one lit: a click chooses,
/// a right-click learns, the hint says what it does.
fn oversampling(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TonsorInk,
) -> Rect {
    let k = m.k;
    let (x, y, w, h) = COLUMN;
    let spec = host.spec();
    let now = spec.get("os").round().max(0.0) as usize;
    let name = frame::tr("fx.tonsor.os");
    let ground = m.r(x, y, w, h);
    with_brush(ui.painter(), |b| {
        let title = parts::caps(11.5, p.label, 0.04);
        let at = (x + w * 0.5, NAME);
        let key = Src::Key("fx.tonsor.os");
        title.put(b, s, m, at, 130.0, Align2::CENTER_CENTER, key);
        b.rrect(ground, 4.0 * k, Fill::Solid(p.well));
        b.rrect_stroke(ground, 4.0 * k, k, p.well_edge);
    });
    let n = OS_KEYS.len();
    let each = (h - 4.0) / n as f32;
    for (i, key) in OS_KEYS.iter().enumerate().rev() {
        let row = (n - 1 - i) as f32;
        let top = y + 2.0 + row * each;
        let r = m.r(x, top, w, each);
        let resp = ui.interact(r, ui.id().with(("tonsor-os", i)), Sense::click());
        let on = i == now;
        let label = frame::tr(key);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, label)
        });
        let st = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            let pill = m.r(x + 3.0, top + 1.0, w - 6.0, 25.5);
            if on {
                let lit = if p.light {
                    Fill::Solid(p.acc)
                } else {
                    let foot = mix(p.orange, p.black, 0.08);
                    Fill::V(mix(p.orange, p.white, 0.2), foot)
                };
                b.rrect(pill, 3.0 * k, lit);
            } else if st.hovered {
                b.rrect(pill, 3.0 * k, Fill::Solid(with_alpha(p.acc, 0.16)));
            }
            if row > 0.5 && !on && i + 1 != now {
                let (a, z) = (m.p(x + 8.0, top), m.p(x + w - 8.0, top));
                b.hline(a.x, z.x, a.y, k, with_alpha(p.scale, 0.22));
            }
            let ink = match (on, p.light) {
                (true, true) => p.white,
                (true, false) => p.lit_ink,
                _ => p.label,
            };
            let mut face = Words::new(12.0, ink).mono_strong();
            if on {
                face = Words::new(12.0, ink).mono_semibold();
            }
            let at = (x + w * 0.5, top + 18.0);
            face.put(b, s, m, at, w - 8.0, Align2::CENTER_CENTER, Src::Key(key));
            if st.focused {
                focus_ring(b, pill, 3.0 * k, s);
            }
        });
        let learnt = controls::stepped_offer(ui, s, host, "os", name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set("os", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), name, frame::tr("tonsor.os_tip"), Caps::NONE);
        }
    }
    ground
}

/// The three boxes with everything in them, and the Δ key on the card (ADR 0195).
pub(super) fn all(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TonsorInk,
    hits: &mut Hits,
) {
    with_brush(ui.painter(), |b| {
        for spot in BOXES {
            legend(b, s, m, p, spot);
        }
    });
    hits.drive = knob(host, ui, s, m, p, &DRIVE);
    let at = (208.0, 0.04);
    hits.matched = bat(host, ui, s, m, p, "match", at, &MATCH, &mut []);
    let at = (362.0, 0.10);
    bat(host, ui, s, m, p, "curve", at, &CURVE, &mut hits.curves);
    hits.knee = knob(host, ui, s, m, p, &KNEE);
    hits.os = oversampling(host, ui, s, m, p);
    hits.ceil = knob(host, ui, s, m, p, &CEILING);
    let at = (855.0, 0.02);
    hits.true_peak = bat(host, ui, s, m, p, "tp", at, &TRUE_PEAK, &mut []);
    hits.out = knob(host, ui, s, m, p, &OUTPUT);
    let ink = parts::LampInk {
        off: [p.btn0, p.btn1],
        edge: if p.light { p.edge } else { p.black },
        ink: p.label,
        lit: p.orange,
        fall: 0.10,
        lit_ink: p.lit_ink,
        lip: if p.light { 0.5 } else { 0.14 },
        glow: 0.0,
        white: p.white,
        black: p.black,
    };
    let at = (689.0, 334.0, 286.0, 34.0);
    hits.delta = parts::delta_lamp(ui, s, host, m, at, &ink, 12.0, "tonsor.delta_tip");
}
