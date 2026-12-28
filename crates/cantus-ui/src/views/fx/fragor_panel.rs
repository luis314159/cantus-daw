//! The head's brass (or nickel) panel (round 49, ADR 0190): the jewel and the nameplate,
//! the two LED meters, the bakelite pointer knobs, the oversampling slide and the channels'
//! toggle — every global control of the window. The case around it is `fragor_amp`.
//!
//! Round 51 (batch 8, the polished *Cabezal*, `tools/design/r51faces8/fragor.py`): the
//! panel is 104 pt tall (236 … 340), so its pointer knobs stand 1.35× on a round bakelite
//! collar (39 pt across) with the name above and the value below; names and values at
//! 12.5 pt, scales at 11.5; the values and the units in their own steps of ink
//! (`fragor_head::Panel`); the wordmark ends 12 pt before its separator. With the ends on,
//! the narrower panel and its wings take the same strip.

use super::super::controls::{self, Cell};
use super::super::frame;
use super::super::host::FxHost;
use super::amp::{c, metal, quad, screw, width_of, word, Map, Type, PANEL_H, PANEL_TOP};
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::fragor_head::{self as pal, Head, Panel};
use crate::kit::text::{with_unit_ink, Src};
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
    // The lens: a disc deep at its foot, lit up and to the left by a glow that ends inside
    // it (an off-centre radial clipped to the lens's square once showed its corners on the
    // bezel: round 51).
    let lens = [
        (0.0, c(pal::PILOT_MID)),
        (0.55, mix(c(pal::PILOT_MID), c(pal::PILOT_DEEP), 0.5)),
        (1.0, c(pal::PILOT_DEEP)),
    ];
    b.circle(p, m.l(7.0), Fill::Stops(&lens));
    let off = vec2(-1.4, -2.1) * m.k;
    let lit = m.l(7.0) - off.length() - m.l(0.3);
    b.radial(
        Rect::from_center_size(p + off, Vec2::splat(lit * 2.0)),
        p + off,
        Vec2::splat(lit),
        &[
            (0.0, c(pal::PILOT_LIT)),
            (0.6, with_alpha(c(pal::PILOT_LIT), 0.55)),
            (1.0, with_alpha(c(pal::PILOT_LIT), 0.0)),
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

/// Where the panel's middle row lies: the jewel and the wordmark (the knobs' centres are
/// 2 pt lower, `PANEL_KNOB`).
const ROW: f32 = PANEL_TOP + 54.0;
/// The panel's lower row's one baseline, 98 pt under its top (334): the knobs' values, the
/// slide's rates and the meters' scales all stand on it (the owner's rule for polish over
/// the board's three).
const BASE: f32 = 98.0;
/// A word's middle (where `word` centres it) for its baseline to fall on `BASE`: the kit's
/// Plex faces set the baseline 0.375 em under the middle of their line.
const fn on_base(px: f32) -> f32 {
    BASE - 0.375 * px
}
/// The wordmark's place after the jewel: from 18 pt past its centre to 96 pt past it — on
/// the open panel, 12 pt before the separator at 476.
const MARK: (f32, f32) = (18.0, 96.0);
/// The wordmark's size at 100 %, and as far as it may grow to fill its place.
const MARK_PX: (f32, f32) = (27.0, 30.0);

/// The maker's plate: the pilot at `pilot`, the name after it, sized to end at its place's
/// end (never smaller than 27 pt; a face that sets it wider runs toward the jewel, never
/// toward the separator).
// Display checker (ADR 0175): the wordmark's own swash runs under its descender, by the
// board's design (`tools/shots/display_exempt.tsv`).
fn nameplate(b: &mut Brush, m: &Map, panel: &Panel, pilot: f32, glow: f32) {
    jewel(b, m, m.p(pilot, ROW), glow);
    let ink = c(panel.ink);
    let src = Src::Key("picker.dev.fragor.name");
    let room = MARK.1 - MARK.0;
    let w = width_of(b, m, src, MARK_PX.0, Type::Legend) / m.k;
    let px = if w > 0.0 {
        (MARK_PX.0 * room / w).clamp(MARK_PX.0, MARK_PX.1)
    } else {
        MARK_PX.0
    };
    let r = word(
        b,
        m,
        m.p(pilot + MARK.1, ROW),
        Align2::RIGHT_CENTER,
        src,
        px,
        Type::Legend,
        ink,
        false,
    );
    // The swash under it, from a third in to past its middle, grown with the word.
    let g = px / MARK_PX.0;
    let (cx, y) = (r.center().x, m.p(0., ROW).y);
    let under: [Pos2; 24] = quad([
        pos2(cx - m.l(28.0 * g), y + m.l(15.0 * g)),
        pos2(cx, y + m.l(21.0 * g)),
        pos2(cx + m.l(32.0 * g), y + m.l(12.0 * g)),
    ]);
    b.polyline(&under, m.l(1.6), ink);
}

/// A hairline between two groups on the panel, 14 pt short of its edges.
fn rule(b: &mut Brush, m: &Map, x: f32, ink: Color32) {
    let px = b.px();
    b.vline(
        m.p(x, 0.).x,
        m.p(x, PANEL_TOP + 14.).y,
        m.p(x, PANEL_TOP + PANEL_H - 14.).y,
        px,
        with_alpha(ink, 0.45),
    );
}

/// A segmented LED meter from `x0` to `x1` with its word, reading and scale (round 51:
/// the word and the reading 12.5 pt, the reading's unit in the units' ink, the scale
/// 11.5 pt with true minus signs, the well 22 pt, 18 pt in from the panel's ends).
fn meter(b: &mut Brush, m: &Map, panel: &Panel, (x0, x1): (f32, f32), key: &str, db: f32) {
    let ink = c(panel.ink);
    let (value, dim) = (c(panel.value), c(panel.dim));
    let w = x1 - x0;
    let line = PANEL_TOP + 25.5;
    word(
        b,
        m,
        m.p(x0, line),
        Align2::LEFT_CENTER,
        Src::Key(key),
        12.5,
        Type::Legend,
        ink,
        true,
    );
    FMT.with(|f| {
        let mut f = f.borrow_mut();
        f.clear();
        if db > -60.0 {
            let r = (db * 10.0).round() / 10.0;
            if r < 0.0 {
                f.push('\u{2212}');
            }
            let _ = write!(f, "{:.1} dBFS", r.abs());
        } else {
            f.push('—');
        }
        with_unit_ink(Some(dim), || {
            word(
                b,
                m,
                m.p(x1, line),
                Align2::RIGHT_CENTER,
                Src::Str(&f),
                12.5,
                Type::Value,
                value,
                false,
            )
        });
    });
    let well = PANEL_TOP + 42.0;
    b.rrect(
        m.r(x0, well, w, 22.),
        m.l(4.0),
        Fill::Solid(c(pal::SLOT_DARK)),
    );
    let share = ((db + 60.0) / 60.0).clamp(0.0, 1.0);
    let seg = (w - 10.0) / 20.0;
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
            m.r(x0 + 6.0 + i as f32 * seg, well + 5.0, seg - 2.4, 12.),
            m.l(1.5),
            Fill::Solid(col),
        );
    }
    for (label, at, align) in [
        ("\u{2212}60", 2.0, Align2::LEFT_CENTER),
        ("\u{2212}30", w * 0.5, Align2::CENTER_CENTER),
        ("0", w - 2.0, Align2::RIGHT_CENTER),
    ] {
        word(
            b,
            m,
            m.p(x0 + at, PANEL_TOP + on_base(11.5)),
            align,
            Src::Str(label),
            11.5,
            Type::Scale,
            dim,
            false,
        );
    }
}

thread_local! {
    static FMT: std::cell::RefCell<String> = const { std::cell::RefCell::new(String::new()) };
}

/// The style the panel's controls are drawn and typed in: the face's, its words in the
/// metal's inks — the names in its ink (`label`), the values in its value ink (`text`), the
/// units in its units' ink (`text_dim`).
pub(super) fn panel_style(s: &Style, panel: &Panel) -> Style {
    let mut p = *s;
    let ink = c(panel.ink);
    p.t.text = c(panel.value);
    p.t.text_dim = c(panel.dim);
    p.t.label = ink;
    p.t.focus = ink;
    p
}

// ---- the chicken-head knobs -------------------------------------------------------------

/// A bakelite pointer knob's cell: its size, how far below its top the name, the knob and
/// the value sit, the size its words are set at, how large the knob is drawn (1: the round-49
/// knob) and whether it stands on a round collar.
#[derive(Copy, Clone)]
pub(super) struct Chicken {
    pub h: f32,
    pub name: f32,
    pub knob: f32,
    pub value: f32,
    pub px: f32,
    pub scale: f32,
    pub collar: bool,
}

/// The panel's knobs (round 51: the whole panel's height, name at +14 and value at +98 on
/// their baselines, the knob at +56, 1.35× on its collar — 39 pt across, the notch 7 pt
/// clear of the name), and the ends' (as built in round 49).
pub(super) const PANEL_KNOB: Chicken = Chicken {
    h: PANEL_H,
    name: 9.5,
    knob: 56.0,
    value: on_base(12.5),
    px: 12.5,
    scale: 1.35,
    collar: true,
};
pub(super) const END_KNOB: Chicken = Chicken {
    h: 76.0,
    name: 5.0,
    knob: 38.0,
    value: 68.0,
    px: 11.0,
    scale: 1.0,
    collar: false,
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
    let grow = at.px / 11.0;
    Rect::from_center_size(
        pos2(rect.center().x, rect.top() + at.value * s.k),
        vec2(60.0 * grow.min(1.07), 15.0 * grow) * s.k,
    )
}

/// The pointer knob itself at `p`, at value `v` (its default at `d`): eleven printed dots,
/// the default's notch, (on the panel) a round bakelite collar, the bakelite head with its
/// pointed nose and tail, the white line — all `at.scale` times the round-49 knob, its
/// strokes and dots grown less (the board's 0.85 and 0.9).
#[allow(clippy::too_many_arguments)]
fn head_knob(
    b: &mut Brush,
    s: &Style,
    p: Pos2,
    v: f32,
    d: f32,
    ink: Color32,
    st: State,
    at: Chicken,
) {
    // `g`: the knob's geometry; `k`: the window's scale, for what does not grow with it.
    let k = s.k;
    let g = k * at.scale;
    let (dots, strokes) = if at.collar {
        (g * 0.85, g * 0.9)
    } else {
        (k, k)
    };
    for i in 0..=10 {
        let a = Vec2::angled(crate::kit::knob::angle(i as f32 / 10.0));
        let r = if i % 5 == 0 { 1.5 } else { 1.0 };
        b.circle(
            p + a * (22.5 * g),
            r * dots,
            Fill::Solid(with_alpha(ink, 0.9)),
        );
    }
    // The default's notch: a tick past its dot.
    let nd = Vec2::angled(crate::kit::knob::angle(d));
    let (n0, n1, nw) = if at.collar {
        (24.0, 25.5, 1.8 * k)
    } else {
        (23.5, 25.0, 1.4 * k)
    };
    b.segment(p + nd * (n0 * g), p + nd * (n1 * g), nw, ink, true);
    if at.collar {
        // The collar: a round bakelite disc under the head, its shadow, its inner ring.
        let r = 14.5 * g;
        b.circle(
            p + vec2(0.0, 3.0 * g),
            r,
            Fill::Solid(with_alpha(c(pal::BLACK), 0.35)),
        );
        b.circle(p, r, Fill::V(c(pal::COLLAR_TOP), c(pal::KNOB_BOTTOM)));
        b.circle_stroke(p, r, 0.8 * k, c(pal::BLACK));
        b.circle_stroke(p, 12.5 * g, 0.7 * k, with_alpha(c(pal::COLLAR_RING), 0.6));
    }
    let a = crate::kit::knob::angle(v);
    let pt = |off: f32, r: f32, dy: f32| p + Vec2::angled(a + off) * (r * g) + vec2(0.0, dy * g);
    // The outline, nose first: two cheeks, the waist's bulges and the tail.
    let outline = |dy: f32| -> [Pos2; 22] {
        let nose = pt(0.0, 20.5, dy);
        let (l1, l2) = (pt(-0.55, 12.0, dy), pt(-2.3, 13.0, dy));
        let tail = pt(std::f32::consts::PI, 15.0, dy);
        let (r2, r1) = (pt(2.3, 13.0, dy), pt(0.55, 12.0, dy));
        let left: [Pos2; 7] = quad([l1, pt(-1.45, 15.0, dy), l2]);
        let back: [Pos2; 6] = quad([l2, tail, r2]);
        let right: [Pos2; 7] = quad([r2, pt(1.45, 15.0, dy), r1]);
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
                ((q.y - (centre.y - 20.0 * g)) / (40.0 * g)).clamp(0.0, 1.0),
            )
        };
        for w in pts.windows(2) {
            b.shaded_tri([centre, w[0], w[1]], [col(centre), col(w[0]), col(w[1])]);
        }
    };
    let shadow = with_alpha(c(pal::BLACK), 0.35);
    fan(b, &outline(3.5), p + vec2(0.0, 3.5 * g), shadow, shadow);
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
    let shine = if at.collar { 0.6 * g } else { k };
    b.segment(
        pt(std::f32::consts::PI, 7.0, 0.0),
        pt(0.0, 6.0, 0.0),
        6.0 * shine,
        c(pal::KNOB_SHINE),
        true,
    );
    b.segment(
        pt(0.0, 4.0, 0.0),
        pt(0.0, 18.5, 0.0),
        2.0 * strokes,
        c(pal::KNOB_LINE),
        true,
    );
    if at.collar {
        // The pivot's hub.
        b.circle(p, 2.2 * k, Fill::Solid(c(pal::HUB)));
        b.circle_stroke(p, 2.2 * k, 0.6 * k, c(pal::HUB_EDGE));
    }
}

/// A whole cell: the name, the knob with what modulates it, the value.
fn knob_cell(b: &mut Brush, rect: Rect, s: &Style, st: State, look: &CellLook<'_>, at: Chicken) {
    let crate::kit::cell::Control::Knob(knob) = look.control else {
        return;
    };
    let k = s.k;
    let g = k * at.scale;
    // The words are printed in the metal's inks (`panel_style`): the name in its ink, the
    // value in its value ink, the value's unit in its units' ink.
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
        at.px,
        Type::Legend,
        ink,
        true,
    );
    let p = pos2(cx, rect.top() + at.knob * k);
    head_knob(b, s, p, knob.value, knob.default, ink, st, at);
    // What modulates it, stacked outward from 3.5 pt past the dots (as the round-49 knob's
    // 26 from its 22.5), and where it has the knob now. On the panel the first ring is at
    // 33.9 pt: its foot 4.4 pt over the value's box, its top 7.6 pt under the name.
    for (i, (depth, col)) in knob.rings.iter().enumerate() {
        let v = knob.value;
        let (a0, a1) = (
            crate::kit::knob::angle(v.min(v + depth)),
            crate::kit::knob::angle(v.max(v + depth)),
        );
        let r = 22.5 * g + (3.5 + 3.0 * i as f32) * k;
        b.arc(p, r, a0, a1, 2.0 * k, *col, true);
    }
    if let Some(live) = knob.live {
        let a = Vec2::angled(crate::kit::knob::angle(live));
        b.circle(p + a * (22.5 * g), 3.0 * k, Fill::Solid(s.t.hue_mod));
    }
    // The value at least 12 pt, so its unit, set a size down, is never under 11.
    let kind = if at.collar { Type::Value } else { Type::Digits };
    with_unit_ink(Some(s.t.text_dim), || {
        word(
            b,
            &m,
            pos2(cx, rect.top() + at.value * k),
            Align2::CENTER_CENTER,
            Src::Str(look.value),
            at.px.max(12.0),
            kind,
            s.t.text,
            false,
        )
    });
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
    // The ends' knobs type in their own value box; the panel's in theirs.
    let end = !at.collar;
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
/// `pick` names (given the one now), a double-click its default, the arrows step it, the
/// parameter's menu and learn are the kit's. Returns the position shown.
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
    let rest = spec.param(key).map_or(0.0, |i| i.default);
    let rest = (rest.round().max(0.0) as usize).min(n - 1);
    let resp = ui.interact(area, ui.id().with(("fragor-amp", key)), Sense::click());
    let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
    // A click is a step of its own, left open (the gesture `key`) so the double-click it may
    // begin folds into it: the double-click's reset joins the step and closes it, and one
    // undo returns the value from before its first click. A new click closes the step an
    // earlier one left open (as batch 7's Arcus pads do).
    let double = resp.double_clicked();
    let click = resp.clicked() && !double && !resp.triple_clicked();
    if click {
        host.end_gesture();
    }
    let mut next = now;
    let mut keyed = false;
    if double && !learnt {
        // A double-click takes it to its default, as a knob's does.
        next = rest;
    } else if click && !learnt {
        if let Some(p) = resp.interact_pointer_pos() {
            next = pick(p, now);
        }
    }
    if resp.has_focus() {
        ui.input(|i| {
            if i.key_pressed(egui::Key::ArrowLeft) {
                next = now.saturating_sub(1);
                keyed = true;
            }
            if i.key_pressed(egui::Key::ArrowRight) {
                next = (now + 1).min(n - 1);
                keyed = true;
            }
        });
    }
    if next != now {
        // An arrow's step is a change of its own; a click's joins its gesture.
        host.set(key, next as f32, if keyed { None } else { Some(key) });
    }
    if double {
        host.end_gesture();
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

/// The middle of a group's name over the panel, on the knobs' names' line.
const NAMES: f32 = PANEL_TOP + PANEL_KNOB.name;

/// The oversampling's three-position slide, centred on board x `cx`: its name, the slide
/// over a 22-pt track, the three rates under it (12.5 pt; the chosen one in the names' ink
/// and underlined, the others in the units').
fn slide(ui: &mut egui::Ui, s: &Style, host: &mut dyn FxHost, m: &Map, panel: &Panel, cx: f32) {
    const WORDS: [&str; 3] = ["fragor.os.0", "fragor.os.1", "fragor.os.2"];
    let area = m.r(cx - 54.0, PANEL_TOP + 32.0, 108.0, 68.0);
    let third = area.width() / 3.0;
    let left = area.left();
    let at = stepped(ui, s, host, "os", &WORDS, area, |p, _| {
        (((p.x - left) / third).max(0.0) as usize).min(2)
    });
    let name = host.spec().param("os").map_or("", |i| i.label_key);
    let (ink, dim) = (c(panel.ink), c(panel.dim));
    let track = PANEL_TOP + 42.0;
    with_brush(ui.painter(), |b| {
        word(
            b,
            m,
            m.p(cx, NAMES),
            Align2::CENTER_CENTER,
            Src::Key(name),
            12.5,
            Type::Legend,
            ink,
            true,
        );
        b.rrect(
            m.r(cx - 54.0, track, 108., 22.),
            m.l(11.0),
            Fill::Solid(c(pal::SLOT_DARK)),
        );
        let x = cx + (at as f32 - 1.0) * 36.0;
        let handle = m.r(x - 18.0, track - 6., 36., 34.);
        b.rrect(
            handle,
            m.l(6.0),
            Fill::V(c(pal::SLIDE_TOP), c(pal::SLIDE_BOTTOM)),
        );
        b.rrect_stroke(handle, m.l(6.0), m.l(1.0), c(pal::BLACK));
        for i in [-1.0f32, 0.0, 1.0] {
            let rx = m.p(x + 7.0 * i, 0.).x;
            b.vline(
                rx,
                m.p(x, track + 2.).y,
                m.p(x, track + 20.).y,
                m.l(1.4),
                with_alpha(c(pal::SLIDE_RIDGE), 0.8),
            );
        }
        for (i, key) in WORDS.iter().enumerate() {
            let on = i == at;
            let r = word(
                b,
                m,
                m.p(cx + (i as f32 - 1.0) * 36.0, PANEL_TOP + on_base(12.5)),
                Align2::CENTER_CENTER,
                Src::Key(key),
                12.5,
                if on { Type::Value } else { Type::Scale },
                if on { ink } else { dim },
                false,
            );
            // The chosen rate underlined, 2.5 pt under the baseline: told by more than
            // its ink.
            if on {
                let y = m.p(0., PANEL_TOP + BASE + 2.5).y;
                b.hline(r.left(), r.right(), y, m.l(1.4), ink);
            }
        }
    });
}

/// The channels' bat-handle toggle, centred on board x `cx`: stereo to the left; the
/// chosen side's word in the names' ink, the other in the units'.
fn toggle(ui: &mut egui::Ui, s: &Style, host: &mut dyn FxHost, m: &Map, panel: &Panel, cx: f32) {
    const WORDS: [&str; 2] = ["fragor.chan.0", "fragor.chan.1"];
    let area = m.r(cx - 74.0, PANEL_TOP + 36.0, 140.0, 36.0);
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
    let (ink, dim) = (c(panel.ink), c(panel.dim));
    let cy = PANEL_TOP + 55.0;
    with_brush(ui.painter(), |b| {
        word(
            b,
            m,
            m.p(cx, NAMES),
            Align2::CENTER_CENTER,
            Src::Key(name),
            12.5,
            Type::Legend,
            ink,
            true,
        );
        for (i, key) in WORDS.iter().enumerate() {
            let (x, align) = if i == 0 {
                (cx - 26.0, Align2::RIGHT_CENTER)
            } else {
                (cx + 26.0, Align2::LEFT_CENTER)
            };
            let chosen = i == at;
            word(
                b,
                m,
                m.p(x, cy - 0.5),
                align,
                Src::Key(key),
                12.5,
                if chosen { Type::Legend } else { Type::Words },
                if chosen { ink } else { dim },
                false,
            );
        }
        let p = m.p(cx, cy);
        b.circle(
            p,
            m.l(13.0),
            Fill::V(c(pal::CHROME_TOP), c(pal::CHROME_BOTTOM)),
        );
        b.circle_stroke(p, m.l(13.0), m.l(1.0), c(pal::CHROME_EDGE));
        b.circle(p, m.l(7.0), Fill::Solid(c(pal::CHROME_EDGE)));
        let side = if at == 0 { -1.0 } else { 1.0 };
        let tip = m.p(cx + 13.0 * side, cy - 15.0);
        b.segment(p, tip, m.l(5.0), c(pal::LEVER), true);
        b.segment(
            p + vec2(side, -1.5) * m.k,
            tip + vec2(-side, 0.0) * m.k,
            m.l(1.6),
            c(pal::WHITE),
            true,
        );
        let ball = m.p(cx + 14.0 * side, cy - 16.0);
        b.circle(ball, m.l(4.6), Fill::V(c(pal::WHITE), c(pal::LEVER_TIP)));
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
    let (top, h) = (PANEL_TOP, PANEL_H);
    if ends {
        with_brush(ui.painter(), |b| {
            super::ends::wings(b, m, head);
            metal(b, m, m.r(240., top, 660., h), 8.0, panel);
            let (y0, y1) = (top + 10., top + h - 10.);
            for (x, y) in [(250., y0), (890., y0), (250., y1), (890., y1)] {
                screw(b, m, m.p(x, y), 3.2);
            }
            rule(b, m, 458., ink);
            rule(b, m, 682., ink);
            nameplate(b, m, panel, 526., glow);
        });
        slide(ui, &ps, host, m, panel, 356.);
        toggle(ui, &ps, host, m, panel, 786.);
        return;
    }
    with_brush(ui.painter(), |b| {
        metal(b, m, m.r(36., top, 1068., h), 8.0, panel);
        for x in [192., 344., 476., 764., 936.] {
            rule(b, m, x, ink);
        }
        // The meters 18 pt in from the panel's ends, as the knobs' cells from the rules.
        meter(b, m, panel, (54., 176.), "fragor.meter.in", meters[0]);
        nameplate(b, m, panel, 368., glow);
        meter(b, m, panel, (962., 1086.), "fragor.meter.out", meters[1]);
    });
    knob(
        ui,
        &ps,
        host,
        m,
        "gate",
        (232., top),
        PANEL_KNOB,
        Some(&super::gate_pill),
    );
    knob(
        ui,
        &ps,
        host,
        m,
        "in",
        (304., top),
        PANEL_KNOB,
        Some(&super::db_unit),
    );
    slide(ui, &ps, host, m, panel, 548.);
    toggle(ui, &ps, host, m, panel, 690.);
    knob(
        ui,
        &ps,
        host,
        m,
        "mix",
        (812., top),
        PANEL_KNOB,
        Some(&super::pct_unit),
    );
    knob(
        ui,
        &ps,
        host,
        m,
        "out",
        (888., top),
        PANEL_KNOB,
        Some(&super::db_unit),
    );
}
