//! The head's brass (or nickel) panel (round 49, ADR 0190): the jewel and the nameplate,
//! the two LED meters, the bakelite pointer knobs, the oversampling slide and the channels'
//! toggle — every global control of the window. The case around it is `fragor_amp`.

use super::super::controls::{self, Cell};
use super::super::frame;
use super::super::host::FxHost;
use super::amp::{c, metal, quad, screw, word, Map, Type};
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::fragor_head::{self as pal, Head, Panel};
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State, Style};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense, Vec2};
use std::fmt::Write as _;

/// The pilot light beside the maker's name, its halo following `glow` (0.5 at rest).
fn jewel(b: &mut Brush, m: &Map, p: Pos2, glow: f32) {
    let halo = Vec2::splat(m.l(20.0));
    b.radial(
        Rect::from_center_size(p, halo * 2.0),
        p,
        halo,
        &[
            (0.0, with_alpha(c(pal::PILOT), 0.35 + 0.6 * glow)),
            (1.0, with_alpha(c(pal::PILOT), 0.0)),
        ],
        8,
    );
    b.circle(
        p,
        m.l(9.0),
        Fill::V(c(pal::CHROME_TOP), c(pal::CHROME_BOTTOM)),
    );
    b.radial(
        Rect::from_center_size(p, Vec2::splat(m.l(14.0))),
        p + vec2(-1.4, -2.1) * m.k,
        Vec2::splat(m.l(9.8)),
        &[
            (0.0, c(pal::PILOT_LIT)),
            (0.6, c(pal::PILOT_MID)),
            (1.0, c(pal::PILOT_DEEP)),
        ],
        8,
    );
    b.circle_stroke(p, m.l(7.0), b.px(), with_alpha(c(pal::PILOT_DEEP), 0.8));
    b.circle(
        p + vec2(-2.2, -2.4) * m.k,
        m.l(1.7),
        Fill::Solid(with_alpha(c(pal::WHITE), 0.9)),
    );
}

/// The maker's plate: the pilot at `pilot`, the name centred on `name`.
// Display checker (ADR 0175): the wordmark's own swash runs under its descender, by the
// board's design (`tools/shots/display_exempt.tsv`).
fn nameplate(b: &mut Brush, m: &Map, panel: &Panel, pilot: f32, name: f32, glow: f32) {
    jewel(b, m, m.p(pilot, 295.), glow);
    let ink = c(panel.ink);
    word(
        b,
        m,
        m.p(name, 295.),
        Align2::CENTER_CENTER,
        Src::Key("picker.dev.fragor.name"),
        27.0,
        Type::Legend,
        ink,
        false,
    );
    let under: [Pos2; 24] = quad([
        m.p(name - 28., 310.),
        m.p(name, 316.),
        m.p(name + 32., 307.),
    ]);
    b.polyline(&under, m.l(1.6), ink);
}

/// A hairline between two groups on the panel.
fn rule(b: &mut Brush, m: &Map, x: f32, ink: Color32) {
    let px = b.px();
    b.vline(
        m.p(x, 0.).x,
        m.p(x, 266.).y,
        m.p(x, 324.).y,
        px,
        with_alpha(ink, 0.45),
    );
}

/// A segmented LED meter with its word, reading and scale, `x` … `x + 118`.
fn meter(b: &mut Brush, m: &Map, panel: &Panel, x: f32, key: &str, db: f32) {
    let ink = c(panel.ink);
    word(
        b,
        m,
        m.p(x, 277.),
        Align2::LEFT_CENTER,
        Src::Key(key),
        11.0,
        Type::Legend,
        ink,
        true,
    );
    FMT.with(|f| {
        let mut f = f.borrow_mut();
        f.clear();
        if db > -60.0 {
            let _ = write!(f, "{db:.1} dBFS");
        } else {
            f.push('–');
        }
        word(
            b,
            m,
            m.p(x + 118., 277.),
            Align2::RIGHT_CENTER,
            Src::Str(&f),
            11.0,
            Type::Digits,
            ink,
            false,
        );
    });
    b.rrect(
        m.r(x, 290., 118., 14.),
        m.l(3.0),
        Fill::Solid(c(pal::SLOT_DARK)),
    );
    let share = ((db + 60.0) / 60.0).clamp(0.0, 1.0);
    for i in 0..20 {
        let lit = db > -60.0 && (i as f32) < share * 20.0;
        let col = if !lit {
            c(pal::LED_DARK)
        } else if i == 19 && db > -0.5 {
            c(pal::METER_HOT)
        } else {
            c(pal::LED_LIT)
        };
        b.rrect(
            m.r(x + 3.0 + i as f32 * 5.65, 293., 4., 8.),
            m.l(1.0),
            Fill::Solid(col),
        );
    }
    for (label, at, align) in [
        ("-60", 0.0, Align2::LEFT_CENTER),
        ("-30", 59.0, Align2::CENTER_CENTER),
        ("0", 118.0, Align2::RIGHT_CENTER),
    ] {
        word(
            b,
            m,
            m.p(x + at, 314.),
            align,
            Src::Str(label),
            10.0,
            Type::Digits,
            ink,
            false,
        );
    }
}

thread_local! {
    static FMT: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// The style the panel's controls are drawn and typed in: the face's, its words in the
/// metal's ink.
pub(super) fn panel_style(s: &Style, panel: &Panel) -> Style {
    let mut p = *s;
    let ink = c(panel.ink);
    p.t.text = ink;
    p.t.text_dim = ink;
    p.t.label = ink;
    p.t.focus = ink;
    p
}

// ---- the chicken-head knobs -------------------------------------------------------------

/// A bakelite pointer knob's cell: its size, and how far below its top the name, the knob
/// and the value sit.
#[derive(Copy, Clone)]
pub(super) struct Chicken {
    pub h: f32,
    pub name: f32,
    pub knob: f32,
    pub value: f32,
}

/// The panel's knobs, and the ends'.
pub(super) const PANEL_KNOB: Chicken = Chicken {
    h: 72.0,
    name: 5.0,
    knob: 37.0,
    value: 63.0,
};
pub(super) const END_KNOB: Chicken = Chicken {
    h: 76.0,
    name: 5.0,
    knob: 38.0,
    value: 68.0,
};

/// A cell's width, at 100 %.
const KNOB_W: f32 = 66.0;

fn value_rect_panel(rect: Rect, s: &Style) -> Rect {
    value_rect(rect, s, PANEL_KNOB)
}

fn value_rect_end(rect: Rect, s: &Style) -> Rect {
    value_rect(rect, s, END_KNOB)
}

fn value_rect(rect: Rect, s: &Style, at: Chicken) -> Rect {
    Rect::from_center_size(
        pos2(rect.center().x, rect.top() + at.value * s.k),
        vec2(60.0, 15.0) * s.k,
    )
}

/// The pointer knob itself at `p`, at value `v` (its default at `d`): eleven printed dots,
/// the bakelite head with its pointed nose and tail, the white line.
fn head_knob(b: &mut Brush, s: &Style, p: Pos2, v: f32, d: f32, ink: Color32, st: State) {
    let k = s.k;
    for i in 0..=10 {
        let a = Vec2::angled(crate::kit::knob::angle(i as f32 / 10.0));
        let r = if i % 5 == 0 { 1.5 } else { 1.0 };
        b.circle(p + a * (22.5 * k), r * k, Fill::Solid(with_alpha(ink, 0.9)));
    }
    // The default's notch: a tick past its dot.
    let nd = Vec2::angled(crate::kit::knob::angle(d));
    b.segment(p + nd * (23.5 * k), p + nd * (25.0 * k), 1.4 * k, ink, true);
    let a = crate::kit::knob::angle(v);
    let at = |off: f32, r: f32, dy: f32| p + Vec2::angled(a + off) * (r * k) + vec2(0.0, dy * k);
    // The outline, nose first: two cheeks, the waist's bulges and the tail.
    let outline = |dy: f32| -> [Pos2; 22] {
        let nose = at(0.0, 20.5, dy);
        let (l1, l2) = (at(-0.55, 12.0, dy), at(-2.3, 13.0, dy));
        let tail = at(std::f32::consts::PI, 15.0, dy);
        let (r2, r1) = (at(2.3, 13.0, dy), at(0.55, 12.0, dy));
        let left: [Pos2; 7] = quad([l1, at(-1.45, 15.0, dy), l2]);
        let back: [Pos2; 6] = quad([l2, tail, r2]);
        let right: [Pos2; 7] = quad([r2, at(1.45, 15.0, dy), r1]);
        std::array::from_fn(|i| match i {
            1..=7 => left[i - 1],
            8..=13 => back[i - 8],
            14..=20 => right[i - 14],
            _ => nose,
        })
    };
    let fan = |b: &mut Brush, pts: &[Pos2], centre: Pos2, top: Color32, bottom: Color32| {
        let col = |q: Pos2| {
            top.lerp_to_gamma(
                bottom,
                ((q.y - (centre.y - 20.0 * k)) / (40.0 * k)).clamp(0.0, 1.0),
            )
        };
        for w in pts.windows(2) {
            b.shaded_tri([centre, w[0], w[1]], [col(centre), col(w[0]), col(w[1])]);
        }
    };
    let shadow = with_alpha(c(pal::BLACK), 0.35);
    fan(b, &outline(3.5), p + vec2(0.0, 3.5 * k), shadow, shadow);
    let body = outline(0.0);
    let lift = if st.hovered || st.active { 0.10 } else { 0.0 };
    fan(
        b,
        &body,
        p,
        mix(c(pal::KNOB_TOP), c(pal::WHITE), lift),
        mix(c(pal::KNOB_BOTTOM), c(pal::WHITE), lift),
    );
    b.polyline(&body, 1.0 * k, c(pal::BLACK));
    b.segment(
        at(std::f32::consts::PI, 7.0, 0.0),
        at(0.0, 6.0, 0.0),
        6.0 * k,
        c(pal::KNOB_SHINE),
        true,
    );
    b.segment(
        at(0.0, 4.0, 0.0),
        at(0.0, 18.5, 0.0),
        2.0 * k,
        c(pal::KNOB_LINE),
        true,
    );
}

/// A whole cell: the name, the knob with what modulates it, the value.
fn knob_cell(b: &mut Brush, rect: Rect, s: &Style, st: State, look: &CellLook<'_>, at: Chicken) {
    let crate::kit::cell::Control::Knob(knob) = look.control else {
        return;
    };
    let k = s.k;
    // The words are printed in the metal's ink (`panel_style`).
    let ink = s.t.label;
    // (`word` reads only the map's scale.)
    let m = Map { o: rect.min, k };
    let cx = rect.center().x;
    word(
        b,
        &m,
        pos2(cx, rect.top() + at.name * k),
        Align2::CENTER_CENTER,
        look.label,
        11.0,
        Type::Legend,
        ink,
        true,
    );
    let p = pos2(cx, rect.top() + at.knob * k);
    head_knob(b, s, p, knob.value, knob.default, ink, st);
    // What modulates it, stacked outward, and where it has the knob now.
    for (i, (depth, col)) in knob.rings.iter().enumerate() {
        let v = knob.value;
        let (a0, a1) = (
            crate::kit::knob::angle(v.min(v + depth)),
            crate::kit::knob::angle(v.max(v + depth)),
        );
        b.arc(p, (26.0 + 3.0 * i as f32) * k, a0, a1, 2.0 * k, *col, true);
    }
    if let Some(live) = knob.live {
        let a = Vec2::angled(crate::kit::knob::angle(live));
        b.circle(p + a * (22.5 * k), 3.0 * k, Fill::Solid(s.t.hue_mod));
    }
    word(
        b,
        &m,
        pos2(cx, rect.top() + at.value * k),
        Align2::CENTER_CENTER,
        Src::Str(look.value),
        11.0,
        Type::Digits,
        ink,
        false,
    );
    if st.focused {
        focus_ring(b, rect, 6.0 * k, s);
    }
}

/// The knob of parameter `key`, centred on board x `cx` with its cell's top at `top`: the
/// kit's cell (its drag, keys, menus, learn, automation, modulation, typing and help),
/// drawn as the head draws its knobs.
#[allow(clippy::too_many_arguments)]
pub(super) fn knob(
    ui: &mut egui::Ui,
    s: &Style,
    host: &mut dyn FxHost,
    m: &Map,
    key: &'static str,
    (cx, top): (f32, f32),
    at: Chicken,
    format: Option<controls::Pill<'_>>,
) {
    let spec = host.spec();
    let Some(info) = spec.param(key) else {
        return;
    };
    let value = spec.get(key);
    let end = at.value > PANEL_KNOB.value;
    let paint = move |b: &mut Brush, rect: Rect, s: &Style, st: State, look: &CellLook<'_>| {
        knob_cell(b, rect, s, st, look, at)
    };
    let mut cell = Cell::param(info, value).face(controls::Face {
        size: vec2(KNOB_W, at.h),
        value: if end {
            value_rect_end
        } else {
            value_rect_panel
        },
        paint: &paint,
    });
    if let Some(f) = format {
        cell = cell.format(f);
    }
    let rect = m.r(cx - KNOB_W * 0.5, top, KNOB_W, at.h);
    let out = ui
        .scope_builder(egui::UiBuilder::new().max_rect(rect).id_salt(key), |ui| {
            cell.show_in(ui, s, host, key)
        })
        .inner;
    if let Some(v) = out.changed {
        host.set(key, v, Some(key));
    }
    if out.done {
        host.end_gesture();
    }
}

// ---- the slide and the toggle -----------------------------------------------------------

/// A switch of `n` positions on parameter `key` over `area`: a click takes the position
/// `pick` names (given the one now), the arrows step it, the parameter's menu and learn
/// are the kit's. Returns the position shown.
#[allow(clippy::too_many_arguments)]
fn stepped(
    ui: &mut egui::Ui,
    s: &Style,
    host: &mut dyn FxHost,
    key: &'static str,
    choices: &[&'static str],
    area: Rect,
    pick: impl Fn(Pos2, usize) -> usize,
) -> usize {
    let n = choices.len();
    let spec = host.spec();
    let now = (spec.get(key).round().max(0.0) as usize).min(n - 1);
    let name = spec.param(key).map_or("", |i| frame::tr(i.label_key));
    let resp = ui.interact(area, ui.id().with(("fragor-amp", key)), Sense::click());
    let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
    let mut next = now;
    if resp.clicked() && !learnt {
        if let Some(p) = resp.interact_pointer_pos() {
            next = pick(p, now);
        }
    }
    if resp.has_focus() {
        ui.input(|i| {
            if i.key_pressed(egui::Key::ArrowLeft) {
                next = now.saturating_sub(1);
            }
            if i.key_pressed(egui::Key::ArrowRight) {
                next = (now + 1).min(n - 1);
            }
        });
    }
    if next != now {
        host.set(key, next as f32, None);
    }
    let word = frame::tr(choices[next]);
    resp.widget_info(|| {
        egui::WidgetInfo::labeled(
            egui::WidgetType::RadioGroup,
            true,
            format!("{name}: {word}"),
        )
    });
    if resp.hovered() {
        crate::kit::hint::set_text(ui.ctx(), name, word, crate::kit::hint::Caps::NONE);
    }
    if resp.has_focus() {
        with_brush(ui.painter(), |b| focus_ring(b, area, s.s(6.0), s));
    }
    next
}

/// The oversampling's three-position slide, centred on board x `cx`.
fn slide(ui: &mut egui::Ui, s: &Style, host: &mut dyn FxHost, m: &Map, panel: &Panel, cx: f32) {
    const WORDS: [&str; 3] = ["fragor.os.0", "fragor.os.1", "fragor.os.2"];
    let area = m.r(cx - 54.0, 284.0, 108.0, 48.0);
    let third = area.width() / 3.0;
    let left = area.left();
    let at = stepped(ui, s, host, "os", &WORDS, area, |p, _| {
        (((p.x - left) / third).max(0.0) as usize).min(2)
    });
    let name = host.spec().param("os").map_or("", |i| i.label_key);
    let ink = c(panel.ink);
    with_brush(ui.painter(), |b| {
        word(
            b,
            m,
            m.p(cx, 267.),
            Align2::CENTER_CENTER,
            Src::Key(name),
            11.0,
            Type::Legend,
            ink,
            true,
        );
        b.rrect(
            m.r(cx - 54.0, 290., 108., 18.),
            m.l(9.0),
            Fill::Solid(c(pal::SLOT_DARK)),
        );
        let x = cx + (at as f32 - 1.0) * 36.0;
        let handle = m.r(x - 18.0, 286., 36., 26.);
        b.rrect(
            handle,
            m.l(5.0),
            Fill::V(c(pal::SLIDE_TOP), c(pal::SLIDE_BOTTOM)),
        );
        b.rrect_stroke(handle, m.l(5.0), m.l(1.0), c(pal::BLACK));
        for i in [-1.0f32, 0.0, 1.0] {
            let rx = m.p(x + 7.0 * i, 0.).x;
            b.vline(
                rx,
                m.p(x, 292.).y,
                m.p(x, 306.).y,
                m.l(1.4),
                with_alpha(c(pal::SLIDE_RIDGE), 0.8),
            );
        }
        for (i, key) in WORDS.iter().enumerate() {
            let on = i == at;
            let r = word(
                b,
                m,
                m.p(cx + (i as f32 - 1.0) * 36.0, 323.),
                Align2::CENTER_CENTER,
                Src::Key(key),
                if on { 12.0 } else { 11.0 },
                Type::Digits,
                ink,
                false,
            );
            // The chosen rate underlined: told by more than its size.
            if on {
                b.hline(r.left(), r.right(), r.bottom(), m.l(1.4), ink);
            }
        }
    });
}

/// The channels' bat-handle toggle, centred on board x `cx`: stereo to the left.
fn toggle(ui: &mut egui::Ui, s: &Style, host: &mut dyn FxHost, m: &Map, panel: &Panel, cx: f32) {
    const WORDS: [&str; 2] = ["fragor.chan.0", "fragor.chan.1"];
    let area = m.r(cx - 68.0, 284.0, 126.0, 30.0);
    let (left, right) = (m.p(cx - 14.0, 0.).x, m.p(cx + 14.0, 0.).x);
    let at = stepped(ui, s, host, "mono", &WORDS, area, |p, now| {
        if p.x < left {
            0
        } else if p.x > right {
            1
        } else {
            1 - now
        }
    });
    let name = host.spec().param("mono").map_or("", |i| i.label_key);
    let ink = c(panel.ink);
    with_brush(ui.painter(), |b| {
        word(
            b,
            m,
            m.p(cx, 267.),
            Align2::CENTER_CENTER,
            Src::Key(name),
            11.0,
            Type::Legend,
            ink,
            true,
        );
        for (i, key) in WORDS.iter().enumerate() {
            let (x, align) = if i == 0 {
                (cx - 22.0, Align2::RIGHT_CENTER)
            } else {
                (cx + 22.0, Align2::LEFT_CENTER)
            };
            word(
                b,
                m,
                m.p(x, 299.),
                align,
                Src::Key(key),
                12.0,
                if i == at { Type::Legend } else { Type::Words },
                ink,
                false,
            );
        }
        let p = m.p(cx, 299.);
        b.circle(
            p,
            m.l(11.0),
            Fill::V(c(pal::CHROME_TOP), c(pal::CHROME_BOTTOM)),
        );
        b.circle_stroke(p, m.l(11.0), m.l(1.0), c(pal::CHROME_EDGE));
        b.circle(p, m.l(6.0), Fill::Solid(c(pal::CHROME_EDGE)));
        let side = if at == 0 { -1.0 } else { 1.0 };
        let tip = m.p(cx + 13.0 * side, 290.);
        b.segment(p, tip, m.l(7.0), c(pal::LEVER), true);
        b.segment(
            p + vec2(side, -1.5) * m.k,
            tip + vec2(-side, 0.0) * m.k,
            m.l(2.0),
            c(pal::WHITE),
            true,
        );
        let ball = m.p(cx + 14.0 * side, 289.);
        b.circle(ball, m.l(4.8), Fill::V(c(pal::WHITE), c(pal::LEVER_TIP)));
    });
}

/// The panel's controls, with every global control on it (`ends`: off) — or only those
/// that belong to neither end, between two cloth wings (`ends`: on).
#[allow(clippy::too_many_arguments)]
pub(super) fn panel(
    ui: &mut egui::Ui,
    s: &Style,
    host: &mut dyn FxHost,
    m: &Map,
    head: &Head,
    panel: &Panel,
    meters: [f32; 2],
    glow: f32,
    ends: bool,
) {
    let ps = panel_style(s, panel);
    let ink = c(panel.ink);
    if ends {
        with_brush(ui.painter(), |b| {
            super::ends::wings(b, m, head);
            metal(b, m, m.r(240., 258., 660., 74.), 8.0, panel);
            for (x, y) in [(250., 268.), (890., 268.), (250., 322.), (890., 322.)] {
                screw(b, m, m.p(x, y), 3.2);
            }
            rule(b, m, 458., ink);
            rule(b, m, 682., ink);
            nameplate(b, m, panel, 526., 582., glow);
        });
        slide(ui, &ps, host, m, panel, 356.);
        toggle(ui, &ps, host, m, panel, 786.);
        return;
    }
    with_brush(ui.painter(), |b| {
        metal(b, m, m.r(36., 258., 1068., 74.), 8.0, panel);
        for x in [192., 342., 476., 764., 936.] {
            rule(b, m, x, ink);
        }
        meter(b, m, panel, 54., "fragor.meter.in", meters[0]);
        nameplate(b, m, panel, 364., 420., glow);
        meter(b, m, panel, 960., "fragor.meter.out", meters[1]);
    });
    knob(
        ui,
        &ps,
        host,
        m,
        "gate",
        (232., 261.),
        PANEL_KNOB,
        Some(&super::gate_pill),
    );
    knob(ui, &ps, host, m, "in", (302., 261.), PANEL_KNOB, None);
    slide(ui, &ps, host, m, panel, 549.);
    toggle(ui, &ps, host, m, panel, 690.);
    knob(
        ui,
        &ps,
        host,
        m,
        "mix",
        (812., 261.),
        PANEL_KNOB,
        Some(&super::pct),
    );
    knob(ui, &ps, host, m, "out", (888., 261.), PANEL_KNOB, None);
}
