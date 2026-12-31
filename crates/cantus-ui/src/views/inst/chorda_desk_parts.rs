//! The parts Chorda's music desk is drawn with ([`super`], the approved board
//! `docs/round51/faces7/chorda-A.png`): words, the lacquered panel and its gold rule, the
//! skirted knob, a value's well, a small key — and the one number control the whole face
//! uses: the kit's cell under a picture of its own ([`number`]), so the lid's tip, the
//! listener's dot, a microphone's fader and a pedal keep what every knob has (typing, the
//! wheel, the arrow keys, double-click to the default, the menu with automation, modulation
//! and learn, one undo step per gesture).

use super::{Hits, UNIT};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::board::{ang, at, round_shadow};
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::ChordaInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State, Style};
use crate::views::fx::board::{self as bd, Map, Words};
use crate::views::fx::controls;
use cantus_core::{NativeSpec, TrackId};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense, Vec2};

/// What every part of the face is drawn with.
#[derive(Copy, Clone)]
pub(super) struct Cx<'a> {
    pub s: &'a Style,
    pub m: &'a Map,
    pub p: &'a ChordaInk,
    pub track: TrackId,
    pub spec: &'a NativeSpec,
    /// The song `spec` was read from: an edit made while the face draws is the next frame's.
    pub read: super::Stamp,
}

// ---- words ---------------------------------------------------------------------------------

/// Words at `size` in `color`: the board's 600 is SemiBold, its 500 and 400 Regular.
pub(super) fn sans(size: f32, color: Color32, strong: bool) -> Words {
    Words::new(size, color).weight(if strong {
        Weight::SemiBold
    } else {
        Weight::Regular
    })
}

/// The board's mono figures, at its 500.
pub(super) fn mono(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_strong()
}

/// `words`' width on the board, in board points.
pub(super) fn tw(ctx: &egui::Context, c: &Cx<'_>, words: &Words, text: &str) -> f32 {
    use crate::kit::text::{self as ktext, Elide, Face, Policy, Text};
    let grow = words.size / words.role.size();
    let k = c.m.tk * c.s.t.text_scale * grow;
    let extra = (words.spacing / words.size - words.role.tracking() / words.role.size()) * 1000.0;
    let face = Face {
        letters: words.face,
        tracking_milli: extra.round() as i16,
        mono: words.mono,
    };
    let t = Text {
        src: Src::Str(text),
        role: words.role,
        caps: words.caps,
        align: Align2::LEFT_CENTER,
        policy: Policy::Elide(Elide::End),
        color: words.color,
    };
    ktext::measure_face(ctx, &t, k, face).x / c.m.k
}

/// `text` on the baseline `y` from `x` by `align`, in a box a little wider than itself: it
/// is never cut. Its width in board points.
pub(super) fn put(
    b: &mut Brush,
    c: &Cx<'_>,
    words: Words,
    (x, y): (f32, f32),
    align: Align2,
    text: &str,
) -> f32 {
    let w = tw(&b.ctx().clone(), c, &words, text);
    words.put(b, c.s, c.m, (x, y), w + 2.0, align, Src::Str(text));
    w
}

/// As [`put`] from the left, no wider than `room` board points: a longer text (a user's own
/// piano's name, a pack's microphone) ends in an ellipsis; the help line says it whole.
pub(super) fn put_within(
    b: &mut Brush,
    c: &Cx<'_>,
    words: Words,
    at: (f32, f32),
    room: f32,
    text: &str,
) {
    let w = tw(&b.ctx().clone(), c, &words, text).min(room);
    words.put(
        b,
        c.s,
        c.m,
        at,
        w + 2.0,
        Align2::LEFT_CENTER,
        Src::Str(text),
    );
}

/// A number's minus as the boards write it (U+2212).
pub(super) fn minus(text: &str) -> String {
    text.replace('-', "\u{2212}")
}

/// `key`'s word, or its short form where the whole one is wider than `room` board points.
pub(super) fn fit_word(
    ctx: &egui::Context,
    c: &Cx<'_>,
    words: &Words,
    key: &str,
    room: f32,
) -> String {
    let whole = t(key);
    if tw(ctx, c, words, &whole) <= room {
        return whole;
    }
    let short = format!("{key}.short");
    if crate::i18n::has(crate::i18n::locale(), &short) {
        let short = t(&short);
        crate::kit::text::probe::short_form(&whole, &short);
        short
    } else {
        whole
    }
}

/// `text` over as many lines as it needs at `room` board points, broken at its spaces.
pub(super) fn lines(
    ctx: &egui::Context,
    c: &Cx<'_>,
    words: &Words,
    text: &str,
    room: f32,
) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for w in text.split(' ') {
        if let Some(last) = out.last_mut() {
            let longer = format!("{last} {w}");
            if tw(ctx, c, words, &longer) <= room {
                *last = longer;
                continue;
            }
        }
        out.push(w.to_string());
    }
    out
}

/// A click target at `r` (screen) with its hint: `name` and `tip` on the help line.
pub(super) fn press(ui: &egui::Ui, id: egui::Id, r: Rect, name: &str, tip: &str) -> egui::Response {
    let resp = ui.interact(r, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, tip, Caps::NONE);
    }
    resp
}

/// An id of the face's own.
pub(super) fn id(track: TrackId, what: impl std::hash::Hash + std::fmt::Debug) -> egui::Id {
    egui::Id::new((UNIT, "desk", track.0, what))
}

// ---- the parts the board draws --------------------------------------------------------------

/// The colour a hairline between the list's rows has: the lacquer's edge, light on white.
pub(super) fn hair(p: &ChordaInk) -> Color32 {
    if p.light {
        mix(p.edge, p.laq, 0.7)
    } else {
        p.edge
    }
}

/// A lacquered panel (Material::Lacquer), board rect and radius 8: its shadow, its face
/// deepening to the foot, one long soft highlight along its top third, a lit top line.
pub(super) fn lacquer(b: &mut Brush, c: &Cx<'_>, (x, y, w, h): (f32, f32, f32, f32)) {
    let (m, p, r) = (c.m, c.p, 8.0);
    let k = m.k;
    let rect = m.r(x, y, w, h);
    b.rrect(
        rect.translate(vec2(0.0, 2.0 * k)),
        r * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    let face = [
        (0.0, p.laq_hi),
        (0.35, p.laq),
        (1.0, mix(p.laq, p.black, p.foot_shade)),
    ];
    b.rrect(rect, r * k, Fill::Stops(&face));
    b.rrect_stroke(rect, r * k, k, p.edge);
    b.rrect(
        m.r(x + 2.0, y + 2.0, w - 4.0, h * 0.3),
        r * k,
        Fill::V(with_alpha(p.white, p.sheen), with_alpha(p.white, 0.0)),
    );
    let lit = if p.light { 0.8 } else { 0.12 };
    b.segment(
        m.p(x + r, y + 1.0),
        m.p(x + w - r, y + 1.0),
        0.9 * k,
        with_alpha(p.white, lit),
        false,
    );
}

/// Where the three panels' titles stand, under the panel's top: one line, its gold hairline
/// halfway from there to the picture's black edge, which a descender stays clear of where the
/// letters are larger than the board's too (a window shrunk to the screen).
pub(super) const TITLE_Y: f32 = 16.0;

/// A panel's name in the skin's lettering, a gold hairline to the panel's end, `note` small
/// at the end of it.
pub(super) fn heading(
    b: &mut Brush,
    c: &Cx<'_>,
    (x, y, w): (f32, f32, f32),
    size: f32,
    text: &str,
    note: &str,
) {
    let mut wd = sans(size, c.p.label, true);
    wd.spacing = size * 0.03;
    let x0 = x + put(b, c, wd, (x, y), Align2::LEFT_CENTER, text) + 10.0;
    let mut x1 = x + w;
    if !note.is_empty() {
        let dim = sans(11.0, c.p.dim, false);
        x1 -= put(b, c, dim, (x + w, y), Align2::RIGHT_CENTER, note) + 10.0;
    }
    if x1 - x0 > 12.0 {
        b.segment(
            c.m.p(x0, y - 4.0),
            c.m.p(x1, y - 4.0),
            0.9 * c.m.k,
            with_alpha(c.p.gold, 0.75),
            false,
        );
    }
}

/// A black skirted knob with a gold line (KnobShape::Skirted; white in a light room): its
/// track, the value a gold arc from the default, the default's notch, the fluted skirt, the
/// domed top. `v` and `def` are turns, 0 … 1; `c` and `r` are on the screen.
pub(super) fn knob_paint(b: &mut Brush, k: f32, p: &ChordaInk, c: Pos2, r: f32, v: f32, def: f32) {
    b.arc(c, r + 5.0 * k, ang(0.0), ang(1.0), 3.0 * k, p.track, true);
    if (v - def).abs() > 1e-3 {
        let (a0, a1) = (ang(v.min(def)), ang(v.max(def)));
        b.arc(c, r + 5.0 * k, a0, a1, 3.0 * k, p.gold, true);
    }
    if def > 0.01 && def < 0.99 {
        let a = ang(def);
        let (n0, n1) = (at(c, r + 7.5 * k, a), at(c, r + 10.0 * k, a));
        b.segment(n0, n1, 1.5 * k, p.dim, false);
    }
    round_shadow(b, c + vec2(0.0, 1.5 * k), r, 3.0 * k, p.black, 0.55);
    b.circle(
        c,
        r,
        Fill::V(mix(p.skirt, p.white, 0.16), mix(p.skirt, p.black, 0.25)),
    );
    b.circle_stroke(c, r - 0.7 * k, 1.4 * k, p.rim);
    let flute = with_alpha(mix(p.skirt, p.white, 0.22), 0.65);
    for i in 0..28 {
        let a = std::f32::consts::TAU * i as f32 / 28.0;
        b.segment(at(c, r * 0.76, a), at(c, r - 2.2 * k, a), k, flute, false);
    }
    let tr = r * 0.64;
    let top = if p.light {
        mix(p.laq, p.white, 0.6)
    } else {
        mix(p.skirt, p.white, 0.08)
    };
    b.circle(
        c,
        tr,
        Fill::V(mix(top, p.white, 0.10), mix(top, p.black, 0.16)),
    );
    let spot = c + vec2(-0.2 * tr, -0.36 * tr);
    let glow = mix(top, p.white, 0.12);
    b.radial(
        Rect::from_center_size(spot, Vec2::splat(tr * 1.2)),
        spot,
        Vec2::splat(tr * 0.55),
        &[(0.0, glow), (1.0, with_alpha(glow, 0.0))],
        10,
    );
    let lip = if p.light { 0.5 } else { 0.18 };
    b.circle_stroke(c, tr, 0.6 * k, with_alpha(p.white, lip));
    let a = ang(v);
    b.segment(
        at(c, tr * 0.2, a),
        at(c, r - 2.0 * k, a),
        (r * 0.1).max(2.0 * k),
        p.gold_t,
        true,
    );
}

/// The widths of a value's number and of its unit (its gap before it in), board points.
fn pair_width(ctx: &egui::Context, c: &Cx<'_>, size: f32, text: &str) -> (f32, f32) {
    let (num, unit) = bd::split(text);
    let nw = tw(ctx, c, &mono(size, c.p.ink), num);
    let uw = if unit.is_empty() {
        0.0
    } else {
        tw(ctx, c, &sans(11.0, c.p.dim, false), unit) + 4.0
    };
    (nw, uw)
}

/// A value on the baseline `y`, ending at `x`: its number in the mono, its unit in the dim
/// sans after it.
pub(super) fn value_right(b: &mut Brush, c: &Cx<'_>, (x, y): (f32, f32), size: f32, text: &str) {
    let text = minus(text);
    let (num, unit) = bd::split(&text);
    let ctx = b.ctx().clone();
    let (_, uw) = pair_width(&ctx, c, size, &text);
    if !unit.is_empty() {
        let dim = sans(11.0, c.p.dim, false);
        put(b, c, dim, (x, y), Align2::RIGHT_CENTER, unit);
    }
    let ink = mono(size, c.p.ink);
    put(b, c, ink, (x - uw, y), Align2::RIGHT_CENTER, num);
}

/// How wide [`value_right`] draws `text`, board points.
pub(super) fn value_width(ctx: &egui::Context, c: &Cx<'_>, size: f32, text: &str) -> f32 {
    let (nw, uw) = pair_width(ctx, c, size, &minus(text));
    nw + uw
}

/// A recessed value well (the board's `vwell`): the number in the mono, its unit after it in
/// the dim sans, the pair centred.
fn value_well(b: &mut Brush, c: &Cx<'_>, r: Rect, text: &str, st: State) {
    let (m, p) = (c.m, c.p);
    let k = m.k;
    b.rrect(r, 3.0 * k, Fill::Solid(p.well));
    let edge = if st.hovered {
        with_alpha(p.gold, 0.6)
    } else {
        p.well_edge
    };
    b.rrect_stroke(r.shrink(0.5 * k), 3.0 * k, k, edge);
    let text = minus(text);
    let (num, unit) = bd::split(&text);
    let ctx = b.ctx().clone();
    let (nw, uw) = pair_width(&ctx, c, 12.0, &text);
    let x0 = r.center().x - (nw + uw) * 0.5 * k;
    let nr = Rect::from_min_max(
        pos2(x0 - 2.0 * k, r.top()),
        pos2(x0 + (nw + 2.0) * k, r.bottom()),
    );
    mono(12.0, p.ink).put_in(b, c.s, m.tk, nr, egui::Align::Center, Src::Str(num));
    if !unit.is_empty() {
        let ur = Rect::from_min_max(
            pos2(x0 + (nw + 4.0) * k, r.top()),
            pos2(x0 + (nw + uw + 2.0) * k, r.bottom()),
        );
        let dim = sans(11.0, p.dim, false);
        dim.put_in(b, c.s, m.tk, ur, egui::Align::Min, Src::Str(unit));
    }
}

/// The ground of a small key (the board's `pill`): raised, its edge, lit under the pointer.
pub(super) fn key_ground(b: &mut Brush, c: &Cx<'_>, r: Rect, st: State) {
    let (p, k) = (c.p, c.m.k);
    let lift = if st.hovered { 0.08 } else { 0.0 };
    let (hi, lo) = (mix(p.tab, p.white, 0.08), mix(p.tab, p.black, 0.1));
    b.rrect(
        r,
        4.0 * k,
        Fill::V(mix(hi, p.white, lift), mix(lo, p.white, lift)),
    );
    let edge = if st.hovered {
        with_alpha(p.gold, 0.6)
    } else {
        p.edge
    };
    b.rrect_stroke(r, 4.0 * k, k, edge);
    if st.focused {
        focus_ring(b, r, 4.0 * k, c.s);
    }
}

/// A round handle on a track: gold (`cap` the light cap of a pedal), its dark edge, a gold
/// halo while it is held or under the pointer.
pub(super) fn handle(b: &mut Brush, c: &Cx<'_>, at: Pos2, r: f32, st: State, cap: bool) {
    let (p, k) = (c.p, c.m.k);
    if st.hovered || st.active {
        b.circle(at, (r + 3.0) * k, Fill::Solid(with_alpha(p.gold, 0.28)));
    }
    if cap {
        let (hi, lo) = cap_inks(p);
        b.circle(at, r * k, Fill::V(hi, lo));
    } else {
        b.circle(at, r * k, Fill::Solid(p.gold));
    }
    b.circle_stroke(at, r * k, k, p.edge);
}

/// The light caps' two inks (the faders', the pedals'): the keys' ivory, shaded.
pub(super) fn cap_inks(p: &ChordaInk) -> (Color32, Color32) {
    (mix(p.key_w, p.white, 0.2), mix(p.key_w, p.black, 0.28))
}

// ---- controls ------------------------------------------------------------------------------

/// What the hand does to a number when it drags it.
pub(super) enum Hand<'a> {
    /// The kit's relative drag, up and right to add.
    Cell,
    /// The value under the pointer (the lid's tip, the listener, a pedal); with Shift the
    /// cell's own fine relative drag.
    At(&'a dyn Fn(Pos2) -> f32),
    /// The value moved from what it is by the pointer's move and its fineness (a fader on
    /// the mixer's law).
    By(&'a dyn Fn(f32, Vec2, f32) -> f32),
}

/// How a value reads: it writes the words.
type Fmt<'a> = &'a dyn Fn(f32, &mut String);

/// One number of the instrument, drawn and moved its own way.
pub(super) struct Ctl<'a> {
    pub key: &'a str,
    /// Its place on the screen.
    pub rect: Rect,
    /// Where in `rect` it is typed.
    pub value: fn(Rect, &Style) -> Rect,
    pub paint: bd::Paint<'a>,
    pub hand: Hand<'a>,
    /// Its name (else the parameter's).
    pub name: Option<&'a str>,
    /// What the help line says after its name and value.
    pub tip: Option<&'a str>,
    /// How its value reads (else the instrument's own readout).
    pub format: Option<Fmt<'a>>,
}

/// The number `ctl` on the face: the kit's cell under its picture, its automation,
/// modulation and learn, a source dropped on it, one undo step per gesture. Its reading and
/// its place are noted for the tests.
pub(super) fn number(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    ctl: Ctl<'_>,
) -> egui::Response {
    use crate::kit::automate::{self, Choice, Offer};
    let (s, track, spec, key) = (c.s, c.track, c.spec, ctl.key);
    let Some(info) = spec.kind.param(key) else {
        return ui.allocate_rect(ctl.rect, Sense::hover());
    };
    let (min, max, def, log) = (info.min, info.max, info.default, info.logarithmic);
    let mut v = spec.get(key);
    let mut rings = crate::views::inst::frame::rings_for(spec, key, s);
    let mut mod_rings = [(0.0, Color32::TRANSPARENT); crate::views::modulator::MAX_RINGS];
    let range = (min, max, log);
    let w = crate::views::inst::frame::wire(app, track, key, &mut v, range, s, &mut mod_rings);
    rings.extend_from_slice(&mod_rings[..w.n]);
    let name = ctl.name.map_or_else(|| t(info.label_key), str::to_string);
    let (pkey, unit, own) = (info.key, info.unit, ctl.format);
    let fmt = move |x: f32, b: &mut String| {
        match own {
            Some(f) => f(x, b),
            None => crate::views::inst::organ::parts::readout(pkey, unit, x, b),
        }
        if b.contains('-') {
            *b = minus(b);
        }
    };
    let mut text = String::new();
    fmt(v, &mut text);
    let mut cell = controls::Cell::new(v.clamp(min, max), min..=max, def.clamp(min, max))
        .log(log)
        .name(&name)
        .label(Src::Key(info.label_key))
        .format(&fmt)
        // A readout of its own in another unit (the lid's degrees) is read through it.
        .unit(if own.is_some() && unit != "dB" {
            ""
        } else {
            unit
        })
        .wheel(true)
        .rings(&rings)
        .face(controls::Face {
            size: ctl.rect.size() / s.k,
            value: ctl.value,
            paint: ctl.paint,
        });
    let mut offer = None;
    cell = if w.on {
        offer = Some(Offer {
            automated: w.automated,
            typing: true,
            modulation: Some(w.offer),
        });
        cell.automation(w.automated).modulation(w.offer)
    } else {
        cell.plain()
    };
    let held = automate::depth_drag(ui, offer);
    let mut area = bd::at(ui, ctl.rect);
    let out = cell.show(&mut area, s);
    let choice = if out.automate {
        Some(Choice::Automate)
    } else {
        out.modulation
    };
    crate::views::inst::frame::wired(app, &w, choice, out.resp.rect);
    // The picture's own drag in place of the cell's.
    let mut to = out.changed;
    if out.resp.dragged_by(egui::PointerButton::Primary) && !held {
        let shift = ui.input(|i| i.modifiers.shift);
        match ctl.hand {
            Hand::At(f) if !shift => to = out.resp.interact_pointer_pos().map(f),
            Hand::By(f) => {
                let d = out.resp.drag_delta();
                to = (d != Vec2::ZERO).then(|| f(v, d, if shift { 0.2 } else { 1.0 }));
            }
            _ => {}
        }
    }
    if let Some(x) = to {
        let x = x.clamp(min, max);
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
    if let Some(tip) = ctl.tip.filter(|_| out.resp.hovered()) {
        hint::set_text(ui.ctx(), &name, &format!("{text}. {tip}"), Caps::PARAM);
        automate::hint_drive(ui.ctx(), offer);
    }
    if info.key == key {
        app.inst.chorda.placed.insert(info.key, out.resp.rect);
    }
    hits.read(key, text);
    hits.note(key, out.resp.rect);
    out.resp
}

/// What modulates a number drawn along a line: each route's reach from the value in its
/// source's colour, where it has it now a dot. `at(f, i)` is the place of the travel's `f`
/// (0 … 1) on the line the `i`th route's reach is drawn on.
pub(super) fn lane_marks(
    b: &mut Brush,
    c: &Cx<'_>,
    l: &CellLook<'_>,
    at: &dyn Fn(f32, usize) -> Pos2,
) {
    let Some(look) = bd::look(l) else {
        return;
    };
    let k = c.m.k;
    let v = look.value.clamp(0.0, 1.0);
    for (i, (depth, col)) in look.rings.iter().enumerate() {
        let to = (v + depth).clamp(0.0, 1.0);
        let pts: [Pos2; 13] = std::array::from_fn(|n| at(v + (to - v) * n as f32 / 12.0, i));
        if pts[0].distance(pts[12]) > 0.5 {
            b.polyline(&pts, 2.0 * k, with_alpha(*col, 0.9));
        }
    }
    if let Some(live) = look.live {
        let q = at(live.clamp(0.0, 1.0), 0);
        b.circle(q, 3.2 * k, Fill::Solid(c.p.laq));
        b.circle(q, 2.4 * k, Fill::Solid(c.s.t.hue_mod));
    }
}

/// How a knob of the fallboard is drawn: its radius, its well's width, its name's room.
#[derive(Copy, Clone)]
pub(super) struct KnobAt {
    pub r: f32,
    pub well: Option<f32>,
    pub room: f32,
}

/// From a knob's middle up to its name's baseline and down to its well: the same for every
/// size, so a row's names stand on one line and its wells on another. The largest, 20 and its
/// modulation ring 9.4 out, stands 6.6 under its name's line.
const NAME_UP: f32 = 36.0;
const WELL_DOWN: f32 = 31.0;

/// A knob as the board's `cell`: its name over it, the knob with its middle at (`cx`, `cy`),
/// its well under it.
pub(super) fn knob(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    key: &str,
    (cx, cy): (f32, f32),
    how: KnobAt,
) {
    let ctx = ui.ctx().clone();
    let Some(info) = c.spec.kind.param(key) else {
        return;
    };
    let (m, r) = (c.m, how.r);
    // The board's 11.5, its longest names 11.
    let mut wd = sans(11.5, c.p.label, true);
    if tw(&ctx, c, &wd, &t(info.label_key)) >= 70.0 {
        wd.size = 11.0;
    }
    let word = fit_word(&ctx, c, &wd, info.label_key, how.room);
    with_brush(ui.painter(), |b| {
        let at = (cx, cy - NAME_UP);
        put(b, c, wd, at, Align2::CENTER_CENTER, &word);
    });
    let mut text = String::new();
    crate::views::inst::organ::parts::readout(info.key, info.unit, c.spec.get(key), &mut text);
    let w = how
        .well
        .unwrap_or_else(|| (value_width(&ctx, c, 12.0, &text) + 16.0).max(60.0));
    let well = m.r(cx - w * 0.5, cy + WELL_DOWN, w, 20.0);
    let (at, rr) = (m.p(cx, cy), m.s(r));
    let half = (w * 0.5).max(r + 6.0) * m.k;
    let rect = Rect::from_min_max(
        pos2(at.x - half, at.y - (r + 6.0) * m.k),
        pos2(at.x + half, well.bottom()),
    );
    let k = m.k;
    let paint = |b: &mut Brush, _: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        let (v, d) = bd::look(l).map_or((0.0, 0.0), |q| (q.value, q.default));
        knob_paint(b, k, c.p, at, rr, v, d);
        // The modulation's rings at the board's scale: the kit's are the interface's, and in
        // a window shrunk to the screen they ran over the names.
        bd::marks(b, at, rr + 6.2 * k, &s.scaled(0.8 * k), st, l);
        value_well(b, c, well, l.value, st);
    };
    // The well is the cell's last 20 board points of r + 57.
    fn hero(r: Rect, _: &Style) -> Rect {
        Rect::from_min_max(pos2(r.left(), r.bottom() - r.height() * 20.0 / 77.0), r.max)
    }
    fn small(r: Rect, _: &Style) -> Rect {
        Rect::from_min_max(pos2(r.left(), r.bottom() - r.height() * 20.0 / 72.0), r.max)
    }
    number(
        app,
        ui,
        c,
        hits,
        Ctl {
            key,
            rect,
            value: if r > 17.0 { hero } else { small },
            paint: &paint,
            hand: Hand::Cell,
            name: None,
            tip: None,
            format: None,
        },
    );
}
