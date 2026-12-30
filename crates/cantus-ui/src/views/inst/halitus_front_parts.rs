//! The parts Halitus's face is drawn with ([`super`]; the boards of
//! `docs/round51/halitus-face.md`, «Club»): words, the petrol card and its brass tick, the
//! dark cap with its brass ring, a value's well — and its number controls: the knob with its
//! name and its value beside it ([`cell`]), over and under it ([`below`]), and with the name
//! over both ([`over`]). Each is the kit's cell under a drawing of the face's own, so it keeps
//! what every knob has: typing, the wheel, the arrow keys, double-click to the default, the
//! menu with automation, modulation and learn, one undo step a gesture.

use super::{Hits, UNIT};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::board::{ang, at, round_shadow};
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::HalitusInk;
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
    pub p: &'a HalitusInk,
    pub track: TrackId,
    pub spec: &'a NativeSpec,
}

/// A box on the board: x, y, width, height.
pub(super) type Board = (f32, f32, f32, f32);

// ---- words ---------------------------------------------------------------------------------

/// Words at `size` in `color`; `strong` is the board's 600.
pub(super) fn sans(size: f32, color: Color32, strong: bool) -> Words {
    Words::new(size, color).weight(if strong {
        Weight::SemiBold
    } else {
        Weight::Regular
    })
}

/// A dynamic's mark: the music's own italic.
pub(super) fn italic(size: f32, color: Color32) -> Words {
    Words::new(size, color).weight(Weight::SemiBoldItalic)
}

/// The board's mono figures.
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

/// An id of the face's own.
pub(super) fn id(track: TrackId, what: impl std::hash::Hash + std::fmt::Debug) -> egui::Id {
    egui::Id::new((UNIT, "front", track.0, what))
}

// ---- the parts the board draws --------------------------------------------------------------

/// A petrol card: a ground that settles in its first forty points, an edge, a brass tick
/// before its name. The name's end, board points.
pub(super) fn card(b: &mut Brush, c: &Cx<'_>, (x, y, w, h): Board, title: &str) -> f32 {
    let (m, p) = (c.m, c.p);
    let k = m.k;
    let rect = m.r(x, y, w, h);
    let ground = [(0.0, p.top), ((40.0 / h).min(0.5), p.panel), (1.0, p.panel)];
    b.rrect(rect, 5.0 * k, Fill::Stops(&ground));
    b.rrect_stroke(rect, 5.0 * k, k, p.edge);
    b.rrect(m.r(x + 11.0, y + 8.5, 3.0, 11.0), k, Fill::Solid(p.tick));
    let at = (x + 20.0, y + 18.5);
    x + 20.0
        + put(
            b,
            c,
            sans(13.0, p.title, true),
            at,
            Align2::LEFT_CENTER,
            title,
        )
}

/// A dark glass: a display's ground.
pub(super) fn glass(b: &mut Brush, c: &Cx<'_>, (x, y, w, h): Board) {
    let r = c.m.r(x, y, w, h);
    b.rrect(r, 4.0 * c.m.k, Fill::Solid(c.p.glass));
    b.rrect_stroke(r, 4.0 * c.m.k, c.m.k, c.p.well_edge);
}

/// What a hand takes hold of on a display: a brass bead in its glow.
pub(super) fn bead(b: &mut Brush, c: &Cx<'_>, at: Pos2, hot: bool) {
    let (p, k) = (c.p, c.m.k);
    let glow = if hot { 0.42 } else { 0.22 };
    b.circle(at, 9.0 * k, Fill::Solid(with_alpha(p.accent, glow)));
    b.circle(at, 5.6 * k, Fill::Solid(p.glass));
    b.circle(at, 4.3 * k, Fill::Solid(p.accent));
}

/// The Club's knob: its scale, the value a brass arc from the default, the dark cap with its
/// brass ring and its light index. `v` and `def` are turns, 0 … 1; `c` and `r` on the screen.
pub(super) fn knob_paint(b: &mut Brush, k: f32, p: &HalitusInk, c: Pos2, r: f32, v: f32, def: f32) {
    b.arc(c, r + 4.0 * k, ang(0.0), ang(1.0), 2.0 * k, p.track, true);
    if (v - def).abs() > 1e-3 {
        let (a0, a1) = (ang(v.min(def)), ang(v.max(def)));
        b.arc(c, r + 4.0 * k, a0, a1, 3.0 * k, p.accent, true);
    }
    round_shadow(b, c, r, 1.6 * k, p.black, 0.38);
    let cap = [
        (0.0, p.cap_hi),
        (0.5, mix(p.cap, p.cap_hi, 0.35)),
        (1.0, p.cap),
    ];
    b.circle(c, r, Fill::Stops(&cap));
    b.circle_stroke(c, r - 0.6 * k, 1.2 * k, p.trim);
    let (hi, lo) = (mix(p.cap, p.cap_hi, 0.25), mix(p.cap, p.cap_hi, 0.55));
    b.circle(c, r * 0.70, Fill::V(hi, lo));
    let a = ang(v);
    let line = (at(c, r * 0.28, a), at(c, r * 0.88, a));
    b.segment(line.0, line.1, 2.4 * k, p.pointer, true);
}

/// The widths of a value's number and of its unit (its gap before it in), board points.
fn pair_width(ctx: &egui::Context, c: &Cx<'_>, text: &str) -> (f32, f32) {
    let (num, unit) = bd::split(text);
    let nw = tw(ctx, c, &mono(11.0, c.p.text), num);
    let uw = if unit.is_empty() {
        0.0
    } else {
        tw(ctx, c, &sans(11.0, c.p.unit, false), unit) + 3.0
    };
    (nw, uw)
}

/// A value's well: the number in the mono, its unit after it in brass, the pair centred.
fn value_well(b: &mut Brush, c: &Cx<'_>, r: Rect, text: &str, st: State) {
    let (m, p) = (c.m, c.p);
    let k = m.k;
    b.rrect(r, 3.0 * k, Fill::Solid(p.well));
    let edge = if st.hovered {
        with_alpha(p.accent, 0.7)
    } else {
        p.well_edge
    };
    b.rrect_stroke(r, 3.0 * k, k, edge);
    let text = minus(text);
    let (num, unit) = bd::split(&text);
    let ctx = b.ctx().clone();
    let (nw, uw) = pair_width(&ctx, c, &text);
    let x0 = r.center().x - (nw + uw) * 0.5 * k;
    let nr = Rect::from_min_max(
        pos2(x0 - 2.0 * k, r.top()),
        pos2(x0 + (nw + 2.0) * k, r.bottom()),
    );
    mono(11.0, p.text).put_in(b, c.s, m.tk, nr, egui::Align::Center, Src::Str(num));
    if !unit.is_empty() {
        let ur = Rect::from_min_max(
            pos2(x0 + (nw + 3.0) * k, r.top()),
            pos2(x0 + (nw + uw + 3.0) * k, r.bottom()),
        );
        let words = sans(11.0, p.unit, false);
        words.put_in(b, c.s, m.tk, ur, egui::Align::Min, Src::Str(unit));
    }
}

// ---- controls ------------------------------------------------------------------------------

/// `v` of the parameter `key` as its well says it: a depth, a level of breath and a range carry
/// no sign, what goes to both sides of nothing carries one, and what the engine takes whole is
/// said whole.
pub(super) fn reading(key: &str, unit: &str, v: f32, b: &mut String) {
    use std::fmt::Write;
    let whole = v.round() + 0.0;
    let _ = match key {
        "aire" => write!(b, "{v:.1} {unit}"),
        "vib.depth" => write!(b, "{whole:.0} {unit}"),
        "vib.rate" => write!(b, "{v:.2} {unit}"),
        "bend" if (v - whole).abs() < 0.05 => write!(b, "{whole:.0} {unit}"),
        "bend" => write!(b, "{v:.1} {unit}"),
        "transpose" | "fine" if whole == 0.0 => write!(b, "0 {unit}"),
        "transpose" | "fine" => write!(b, "{whole:+.0} {unit}"),
        "gain" if v.abs() < 0.05 => write!(b, "0.0 {unit}"),
        "gain" => write!(b, "{v:+.1} {unit}"),
        "seed" => write!(b, "{whole:.0}"),
        _ => {
            crate::views::inst::organ::parts::readout(key, unit, v, b);
            Ok(())
        }
    };
}

/// One number of the instrument, drawn and moved its own way.
pub(super) struct Ctl<'a> {
    pub key: &'a str,
    /// Its place on the screen.
    pub rect: Rect,
    /// Where in `rect` it is typed.
    pub value: fn(Rect, &Style) -> Rect,
    pub paint: bd::Paint<'a>,
    /// Its name where it is not its parameter's word (a macro's own).
    pub name: Option<&'a str>,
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
    use crate::views::inst::frame;
    let (s, track, spec, key) = (c.s, c.track, c.spec, ctl.key);
    let Some(info) = spec.kind.param(key) else {
        return ui.allocate_rect(ctl.rect, Sense::hover());
    };
    let (min, max, def, log) = (info.min, info.max, info.default, info.logarithmic);
    let mut v = spec.get(key);
    let mut rings = frame::rings_for(spec, key, s);
    let mut mod_rings = [(0.0, Color32::TRANSPARENT); crate::views::modulator::MAX_RINGS];
    let range = (min, max, log);
    let w = frame::wire(app, track, key, &mut v, range, s, &mut mod_rings);
    rings.extend_from_slice(&mod_rings[..w.n]);
    let name = ctl.name.map_or_else(|| t(info.label_key), str::to_string);
    // A macro keeps 0 … 1 with no unit: it is read, and typed, as a percentage.
    let share = info.key.starts_with("macro");
    let (pkey, unit) = (info.key, if share { "%" } else { info.unit });
    let fmt = move |x: f32, b: &mut String| {
        reading(pkey, unit, x, b);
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
        .unit(unit)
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
    let _ = automate::depth_drag(ui, offer);
    let mut area = bd::at(ui, ctl.rect);
    let out = cell.show(&mut area, s);
    let choice = if out.automate {
        Some(Choice::Automate)
    } else {
        out.modulation
    };
    frame::wired(app, &w, choice, out.resp.rect);
    if let Some(x) = out.changed {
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
    hits.read(key, text);
    hits.note(key, out.resp.rect);
    out.resp
}

/// The modulation's rings round a knob of `r` points at `c`, the dot of the value in force and
/// the focus, at the board's scale: the kit's are the interface's, and in a window shrunk to
/// the screen they ran over the names.
fn marks(b: &mut Brush, c: &Cx<'_>, (at, r): (Pos2, f32), s: &Style, st: State, l: &CellLook<'_>) {
    let k = c.m.k;
    let (r, fine) = (r + 5.7 * k, s.scaled(0.7 * k));
    if let Some(look) = bd::look(l) {
        crate::kit::knob::paint_rings(b, at, &fine, st, look, r);
        crate::kit::knob::paint_live(b, at, &fine, st, look, r + 1.9 * k, 2.1 * k);
    }
    if st.focused {
        let rr = r + 4.3 * k;
        focus_ring(
            b,
            Rect::from_center_size(at, Vec2::splat(2.0 * rr)),
            rr,
            &fine,
        );
    }
}

/// How far out of a knob its cell reaches: two modulations' rings.
const OUT: f32 = 11.0;
/// A value's well, high.
const WELL: f32 = 19.0;

/// The cell `rect` (board) with the face's knob at (`x`, `y`), radius `r`, and its value in
/// `well` (board).
#[allow(clippy::too_many_arguments)]
fn shown(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    key: &str,
    rect: Board,
    ((x, y), r, well): ((f32, f32), f32, Board),
    value: fn(Rect, &Style) -> Rect,
) {
    let m = c.m;
    let well = m.r(well.0, well.1, well.2, well.3);
    let paint = |b: &mut Brush, _: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        let (v, d) = bd::look(l).map_or((0.0, 0.0), |q| (q.value, q.default));
        let (at, r) = (m.p(x, y), m.s(r));
        knob_paint(b, m.k, c.p, at, r, v, d);
        marks(b, c, (at, r), s, st, l);
        value_well(b, c, well, l.value, st);
    };
    let ctl = Ctl {
        key,
        rect: m.r(rect.0, rect.1, rect.2, rect.3),
        value,
        paint: &paint,
        name: None,
    };
    number(app, ui, c, hits, ctl);
}

fn label_of(c: &Cx<'_>, key: &str) -> &'static str {
    c.spec.kind.param(key).map_or("", |i| i.label_key)
}

/// A knob of 19 with its name and its value beside it: its middle at (`x`, `y`), its well `w`
/// wide, its name in `room`.
pub(super) fn cell(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    key: &str,
    (x, y): (f32, f32),
    (w, room): (f32, f32),
) {
    const R: f32 = 19.0;
    let ctx = ui.ctx().clone();
    let words = sans(12.0, c.p.text, false);
    let word = fit_word(&ctx, c, &words, label_of(c, key), room);
    let lx = x + R + 11.0;
    with_brush(ui.painter(), |b| {
        put(b, c, words, (lx, y - 7.0), Align2::LEFT_CENTER, &word);
    });
    let rect = (
        x - R - OUT,
        y - R - OUT,
        2.0 * R + 2.0 * OUT + w,
        2.0 * (R + OUT),
    );
    fn typed(q: Rect, _: &Style) -> Rect {
        let k = q.height() / (2.0 * (R + OUT));
        let min = pos2(q.left() + (2.0 * (R + OUT)) * k, q.center().y + k);
        Rect::from_min_size(min, vec2(q.right() - min.x, WELL * k))
    }
    let well = (lx, y + 1.0, w, WELL);
    shown(app, ui, c, hits, key, rect, ((x, y), R, well), typed);
}

/// The same, stacked: the name over the knob, the value under it. `r` is 19, or 22 in Edit.
pub(super) fn below(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    key: &str,
    (x, y): (f32, f32),
    (r, w, room): (f32, f32, f32),
) {
    let ctx = ui.ctx().clone();
    let words = sans(12.0, c.p.text, false);
    let word = fit_word(&ctx, c, &words, label_of(c, key), room);
    with_brush(ui.painter(), |b| {
        put(b, c, words, (x, y - r - 11.0), Align2::CENTER_CENTER, &word);
    });
    let half = (w * 0.5).max(r + OUT);
    let high = r + 8.0 + r + 7.0 + WELL;
    let rect = (x - half, y - r - 8.0, 2.0 * half, high);
    fn foot(q: Rect, high: f32) -> Rect {
        Rect::from_min_max(pos2(q.left(), q.bottom() - q.height() * WELL / high), q.max)
    }
    fn small(q: Rect, _: &Style) -> Rect {
        foot(q, 2.0 * 19.0 + 34.0)
    }
    fn large(q: Rect, _: &Style) -> Rect {
        foot(q, 2.0 * 22.0 + 34.0)
    }
    let value = if r > 20.0 { large } else { small };
    let well = (x - w * 0.5, y + r + 7.0, w, WELL);
    shown(app, ui, c, hits, key, rect, ((x, y), r, well), value);
}

/// The same with its name over both, for a name longer than its place beside a knob: a knob
/// of 17, a well of 52.
pub(super) fn over(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    key: &str,
    (x, y): (f32, f32),
    room: f32,
) {
    const R: f32 = 17.0;
    const W: f32 = 52.0;
    let ctx = ui.ctx().clone();
    let words = sans(12.0, c.p.text, false);
    let word = fit_word(&ctx, c, &words, label_of(c, key), room);
    with_brush(ui.painter(), |b| {
        let at = (x - R - 3.0, y - R - 12.0);
        put(b, c, words, at, Align2::LEFT_CENTER, &word);
    });
    let rect = (
        x - R - OUT,
        y - R - 10.0,
        R + OUT + R + 9.0 + W,
        2.0 * (R + 10.0),
    );
    fn typed(q: Rect, _: &Style) -> Rect {
        let k = q.height() / (2.0 * (R + 10.0));
        let min = pos2(q.right() - W * k, q.center().y - 0.5 * WELL * k);
        Rect::from_min_size(min, vec2(W, WELL) * k)
    }
    let well = (x + R + 9.0, y - 0.5 * WELL, W, WELL);
    shown(app, ui, c, hits, key, rect, ((x, y), R, well), typed);
}

/// The seed: a well to turn or type its number in, no knob.
pub(super) fn seed(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    (x, y, w): (f32, f32, f32),
) {
    let r = c.m.r(x, y, w, WELL);
    let paint = |b: &mut Brush, _: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        value_well(b, c, r, l.value, st);
        if st.focused {
            focus_ring(b, r, 3.0 * c.m.k, s);
        }
    };
    let ctl = Ctl {
        key: "seed",
        rect: r,
        value: |q, _| q,
        paint: &paint,
        name: None,
    };
    number(app, ui, c, hits, ctl);
}

/// A macro of the bands: the face's knob at (`x`, `y`), its value beside it under the name
/// the band writes there; `said` is that name.
pub(super) fn macro_knob(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    (key, said): (&'static str, &str),
    (x, y): (f32, f32),
) {
    const R: f32 = 16.5;
    /// From the cell's left to the knob's middle, and the cell.
    const MID: f32 = 25.0;
    const CELL: (f32, f32) = (90.0, 52.0);
    let k = c.m.k;
    let paint = |b: &mut Brush, _: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        let (v, d) = bd::look(l).map_or((0.0, 0.0), |q| (q.value, q.default));
        let at = c.m.p(x, y);
        knob_paint(b, k, c.p, at, R * k, v, d);
        marks(b, c, (at, R * k), s, st, l);
        let value = mono(11.0, c.p.dim);
        let at = (x + MACRO_NAME, y + 11.0);
        put(b, c, value, at, Align2::LEFT_CENTER, &minus(l.value));
    };
    // It is typed where it is read, beside the knob.
    fn typed(r: Rect, _: &Style) -> Rect {
        let k = r.height() / CELL.1;
        let min = pos2(r.left() + (MID + MACRO_NAME - 2.0) * k, r.center().y);
        Rect::from_min_size(min, vec2(40.0, 17.0) * k)
    }
    let ctl = Ctl {
        key,
        rect: c.m.r(x - MID, y - CELL.1 * 0.5, CELL.0, CELL.1),
        value: typed,
        paint: &paint,
        name: Some(said),
    };
    number(app, ui, c, hits, ctl);
}

/// From a macro's knob's middle to its name and its value.
pub(super) const MACRO_NAME: f32 = 25.5;

// ---- choices ---------------------------------------------------------------------------------

/// A choice's word.
pub(super) fn word(src: &Src<'_>) -> String {
    match src {
        Src::Key(k) => t(k),
        Src::Str(s) => (*s).to_string(),
    }
}

/// A stepped parameter's choices as the hand finds them this frame.
pub(super) struct Picked {
    pub now: usize,
    pub over: Option<usize>,
    pub focused: bool,
}

/// The stepped parameter `key` over `cells`, one rect a choice: a click sets it, one undo
/// step; its menu, its mapped mark and the learn mode are the kit's switch's
/// (`organ::parts::switch`).
pub(super) fn choose(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    key: &str,
    cells: &[Rect],
    words: &[Src<'static>],
) -> Picked {
    let (track, spec) = (c.track, c.spec);
    let mut now = (spec.get(key).round().max(0.0) as usize).min(cells.len() - 1);
    let whole = cells[0].union(cells[cells.len() - 1]);
    let resp = ui.interact(whole, id(track, key), Sense::click());
    let over = resp
        .hover_pos()
        .and_then(|q| cells.iter().position(|r| r.contains(q)));
    let name = t(label_of(c, key));
    if resp.hovered() {
        let said = over.map(|i| word(&words[i])).unwrap_or_default();
        hint::set_text(ui.ctx(), &name, &said, Caps::PARAM);
    }
    for (i, r) in cells.iter().enumerate() {
        hits.note(format!("{key}.{i}"), *r);
    }
    app.controllers
        .inst_words
        .note(spec.kind, key, || crate::controllers_words::srcs(words));
    let learning = crate::controllers::stepped_inst(app, ui, track, spec, key, &resp);
    if let Some(i) = over.filter(|i| resp.clicked() && !learning && *i != now) {
        app.set_inst_value(track, key, i as f32, false);
        now = i;
    }
    Picked {
        now,
        over,
        focused: resp.has_focus(),
    }
}

/// The stepped parameter `key` as a rail of its words, the chosen one on a lit ground over a
/// brass line.
pub(super) fn rail(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    key: &str,
    (x, y, w, h): Board,
    words: &[Src<'static>],
) {
    let (m, p, k) = (c.m, c.p, c.m.k);
    let cw = w / words.len() as f32;
    let cells: Vec<Rect> = (0..words.len())
        .map(|i| m.r(x + i as f32 * cw, y, cw, h))
        .collect();
    let picked = choose(app, ui, c, hits, key, &cells, words);
    let ctx = ui.ctx().clone();
    with_brush(ui.painter(), |b| {
        let bar = m.r(x, y, w, h);
        b.rrect(bar, 0.5 * h * k, Fill::Solid(p.well));
        b.rrect_stroke(bar, 0.5 * h * k, k, p.well_edge);
        for (i, src) in words.iter().enumerate() {
            let on = i == picked.now;
            let left = x + i as f32 * cw;
            if on {
                let r = m.r(left + 2.0, y + 2.0, cw - 4.0, h - 4.0);
                b.rrect(r, (0.5 * h - 2.0) * k, Fill::Solid(p.on));
                b.rrect_stroke(r, (0.5 * h - 2.0) * k, 0.8 * k, p.edge);
                let line = m.r(left + 0.5 * cw - 15.0, y + h - 5.0, 30.0, 2.0);
                b.rrect(line, k, Fill::Solid(p.accent));
            }
            let lit = on || picked.over == Some(i);
            let wd = sans(12.0, if lit { p.title } else { p.text }, on);
            let said = match src {
                Src::Key(key) => fit_word(&ctx, c, &wd, key, cw - 12.0),
                Src::Str(s) => (*s).to_string(),
            };
            let up = if on { 1.0 } else { 0.0 };
            let at = (left + 0.5 * cw, y + 0.5 * h + 4.0 - up);
            put(b, c, wd, at, Align2::CENTER_CENTER, &said);
        }
        if picked.focused {
            focus_ring(b, bar, 0.5 * h * k, c.s);
        }
    });
}
