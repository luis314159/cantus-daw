//! Fides as **the plan** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces4/fides-A.png`, «Plano», and its Paper and Night boards): a
//! luthier's bench. The chosen resonator drawn large on the plan's paper as an elevation,
//! the exciter at its strike point and the microphone at its own as handles with their
//! dimension lines, and under them the partials mirrored on one log axis — how loud each
//! is struck and heard, how long each rings ([`paper`]). Beside it the exciter's card (its
//! six kinds as drawn templates, Contact the hero), under it the resonator's (its twelve
//! kinds, Decay the hero), the body's (off is its lamp, the six bodies a 3 × 2 grid) and
//! the output's; the frame's macros, modulation sources and keyboard in the bench's dress.
//!
//! Its skin is the unit's (ADR 0074's sheet, `kit/skin/fides.rs`): rosewood, copper for
//! the strings and the struck bars, teal for what rings, the plan's paper light in every
//! theme (a lamp's pool on it at night), capped knobs, pills, engraved section names.
//!
//! Every control is the Play view's of today (the same keys, the same commands): every
//! knob is the kit's cell (drag, wheel, keys, double-click to type, its menu, learn,
//! modulation dropped on it); a template is a click that sets its kind, learnt as its
//! switch is. *Classic* in the ⋯ menu keeps the Play view of cards (`unit_views`:
//! `{"fides": "classic"}`).

#[path = "fides_plan_marks.rs"]
mod marks;
#[path = "fides_plan_paper.rs"]
pub mod paper;

use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{FidesInk, FidesPal, FIDES_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State, Style};
use crate::views::fx::board::{self as bd, Map, Words};
use crate::views::fx::{controls, unit_view};
use cantus_core::{NativeSpec, TrackId};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};

/// Fides in the settings' unit views.
pub const UNIT: &str = "fides";
/// The view id of the plan face.
pub const NEW: &str = "plan";
/// The window the board was drawn on (its header the instrument shell's 28 points).
pub const WINDOW: (f32, f32) = (1040.0, 680.0);

/// Whether the Play view shows the plan (not *Classic*, and units wear their faces).
pub fn on() -> bool {
    !unit_view::face::classic(UNIT)
}

/// The exciters', resonators' and bodies' words, in their parameters' order.
const EXC_KEYS: [&str; 6] = [
    "fides.exciter.pluck",
    "fides.exciter.pick",
    "fides.exciter.bow",
    "fides.exciter.mallet",
    "fides.exciter.noise",
    "fides.exciter.input",
];
const RES_KEYS: [&str; 12] = [
    "fides.resonator.string",
    "fides.resonator.bar",
    "fides.resonator.marimba",
    "fides.resonator.tine",
    "fides.resonator.plate",
    "fides.resonator.membrane",
    "fides.resonator.drumhead",
    "fides.resonator.tube",
    "fides.resonator.pipe",
    "fides.resonator.bell",
    "fides.resonator.glass",
    "fides.resonator.pan",
];
const BODY_KEYS: [&str; 7] = [
    "fides.body_kind.none",
    "fides.body_kind.guitar",
    "fides.body_kind.violin",
    "fides.body_kind.cello",
    "fides.body_kind.harp",
    "fides.body_kind.box",
    "fides.body_kind.shell",
];

/// Where the face drew its parts last frame (tests point at them).
#[derive(Clone, Debug)]
pub struct Hits {
    /// The plan's paper and the keyboard.
    pub plan: Rect,
    pub keyboard: Rect,
    /// Each control drawn: its name (a parameter's key, a template's `key=index`, a
    /// handle's or a band's word) and rect.
    pub controls: Vec<(String, Rect)>,
    /// The words the face's wells and captions read (a key and its text).
    pub values: Vec<(String, String)>,
    /// The partials the ladder drew, and the keys lit on the keyboard.
    pub rungs: usize,
    pub lit: Vec<u8>,
}

impl Default for Hits {
    fn default() -> Self {
        Hits {
            plan: Rect::NOTHING,
            keyboard: Rect::NOTHING,
            controls: Vec::new(),
            values: Vec::new(),
            rungs: 0,
            lit: Vec::new(),
        }
    }
}

impl Hits {
    /// The rect of the control named `name`.
    pub fn control(&self, name: &str) -> Option<Rect> {
        self.controls
            .iter()
            .find(|(n, _)| n == name)
            .map(|(_, r)| *r)
    }

    /// The text the well of `key` read.
    pub fn value(&self, key: &str) -> Option<&str> {
        self.values
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    fn note(&mut self, name: impl Into<String>, r: Rect) {
        self.controls.push((name.into(), r));
    }
}

/// What the face keeps between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    /// The newest note heard (its key and its fundamental), kept when it ends: the plan is
    /// drawn for it.
    pub last: Option<(u8, f32)>,
    /// The body last chosen: the lamp turns it back on.
    pub body_last: Option<u8>,
    /// The macros' page (four to a page).
    pub macro_page: usize,
}

/// The note the plan is drawn for.
#[derive(Copy, Clone, Debug)]
pub struct Now {
    pub key: u8,
    pub f0: f32,
}

/// The palette for the theme as installed.
fn pal() -> FidesInk {
    FidesPal::pick(&FIDES_ROOMS, &crate::kit::tokens::current())
}

// ---- words ---------------------------------------------------------------------------------

/// Words at `size` in `color`: the board's 600 is SemiBold, its 500 Regular.
fn sans(size: f32, color: Color32, strong: bool) -> Words {
    Words::new(size, color).weight(if strong {
        Weight::SemiBold
    } else {
        Weight::Regular
    })
}

/// The board's mono figures, at its 500. A unit after its number keeps their size and ink
/// when the space between them is a no-break one ([`nb`]), as the board writes "−24 dB".
fn mono(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_strong()
}

/// `text` with its spaces made no-break ones: the value role sets a number and its unit
/// whole, as one figure.
fn nb(text: &str) -> String {
    text.replace(' ', "\u{a0}")
}

/// The chips' condensed capitals.
fn cond(size: f32, color: Color32) -> Words {
    let mut w = Words::new(size, color);
    w.face = Some((Weight::SemiBold, true));
    w.spacing = size * 0.02;
    w
}

/// `words`' width on the board, in board points.
fn tw(ctx: &egui::Context, s: &Style, m: &Map, words: &Words, src: Src<'_>) -> f32 {
    use crate::kit::text::{self as ktext, Elide, Face, Policy, Text};
    let grow = words.size / words.role.size();
    let k = m.tk * s.t.text_scale * grow;
    let extra = (words.spacing / words.size - words.role.tracking() / words.role.size()) * 1000.0;
    let face = Face {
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
    ktext::measure_face(ctx, &t, k, face).x / m.k
}

/// A number's minus as the boards write it (U+2212).
fn minus(text: &str) -> std::borrow::Cow<'_, str> {
    if text.contains('-') {
        std::borrow::Cow::Owned(text.replace('-', "\u{2212}"))
    } else {
        std::borrow::Cow::Borrowed(text)
    }
}

/// A parameter's value as its well reads it (the classic cards' words).
fn value_text(spec: &NativeSpec, key: &str) -> String {
    let mut b = String::new();
    if let Some(info) = spec.kind.param(key) {
        crate::views::inst::organ::parts::readout(info.key, info.unit, spec.get(key), &mut b);
    }
    minus(&b).into_owned()
}

/// `key`'s word, or its short form where the whole one is wider than `w` board points.
fn fit_word(ctx: &egui::Context, s: &Style, m: &Map, words: &Words, key: &str, w: f32) -> String {
    let whole = t(key);
    if tw(ctx, s, m, words, Src::Str(&whole)) <= w {
        return whole;
    }
    let short = format!("{key}.short");
    if crate::i18n::has(crate::i18n::locale(), &short) {
        t(&short)
    } else {
        whole
    }
}

// ---- the parts the board draws --------------------------------------------------------------

/// Rosewood (Material::Wood): a dark ground with long, faint grain streaks, the same every
/// frame (a seeded hash, as the board's).
fn case(b: &mut Brush, area: Rect, m: &Map, p: &FidesInk) {
    b.rect(area, Fill::V(p.case_hi, p.case));
    let mut seed = 41u32;
    let mut next = || {
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (seed >> 8) as f32 / 16_777_216.0
    };
    let k = m.k;
    let top = m.p(0.0, 28.0).y.min(area.top());
    let (h, w) = (area.bottom() - top, area.width());
    let ceiling = if p.light { 0.55 } else { 0.35 };
    let mut pts = Vec::with_capacity(64);
    for _ in 0..46 {
        let y = top + next() * h;
        let (amp, ph, len) = (1.0 + 4.0 * next(), 6.0 * next(), 160.0 + 260.0 * next());
        let sw = 0.5 + 1.1 * next();
        let op = 0.25 + (ceiling - 0.25) * next();
        pts.clear();
        let mut x = 0.0;
        while x <= w + 20.0 * k {
            let bx = x / k;
            pts.push(pos2(
                area.left() + x,
                y + amp * k * (bx / len * std::f32::consts::TAU + ph).sin(),
            ));
            x += 20.0 * k;
        }
        b.polyline(&pts, sw * k, with_alpha(p.grain, op));
    }
}

/// A plate on the bench (board rect): its shadow, its face, its edge, a lit top line.
fn panel(b: &mut Brush, m: &Map, p: &FidesInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    b.rrect(
        r.translate(vec2(0.0, 2.0 * k)),
        7.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    b.rrect(
        r,
        7.0 * k,
        Fill::V(mix(p.plate, p.white, 0.05), mix(p.plate, p.black, 0.06)),
    );
    b.rrect_stroke(r, 7.0 * k, k, p.plate_edge);
    let lit = if p.light { 0.6 } else { 0.10 };
    b.segment(
        m.p(x + 7.0, y + 1.0),
        m.p(x + w - 7.0, y + 1.0),
        0.8 * k,
        with_alpha(p.white, lit),
        false,
    );
}

/// An engraved section name and the bench's rule to `x + w` (Plate::Engraved).
#[allow(clippy::too_many_arguments)]
fn title(
    b: &mut Brush,
    ctx: &egui::Context,
    s: &Style,
    m: &Map,
    p: &FidesInk,
    (x, y): (f32, f32),
    w: f32,
    src: Src<'_>,
) {
    let words = |c: Color32| {
        let mut wd = sans(12.5, c, true);
        wd.spacing = 12.5 * 0.06;
        wd
    };
    let (shadow, alpha) = if p.light {
        (p.white, 0.8)
    } else {
        (p.black, 0.45)
    };
    let width = tw(ctx, s, m, &words(p.label), src);
    words(with_alpha(shadow, alpha)).put(
        b,
        s,
        m,
        (x, y + 1.0),
        width + 6.0,
        Align2::LEFT_CENTER,
        src,
    );
    words(p.label).put(b, s, m, (x, y), width + 6.0, Align2::LEFT_CENTER, src);
    let tx = x + width + 10.0;
    if tx < x + w {
        b.segment(
            m.p(tx, y - 4.0),
            m.p(x + w, y - 4.0),
            m.k,
            with_alpha(p.acc, 0.55),
            false,
        );
    }
}

/// A capped knob (KnobShape::Cap): its track and its value's arc from the default, the
/// default's notch, a dark knurled skirt with a lit rim, a silver cap, its pointer with a
/// copper tip. `v` and `def` are turns, 0 … 1.
fn knob_paint(b: &mut Brush, k: f32, p: &FidesInk, c: Pos2, r: f32, v: f32, def: f32) {
    use crate::kit::board::{ang, at, round_shadow};
    b.arc(c, r + 4.5 * k, ang(0.0), ang(1.0), 3.0 * k, p.track, true);
    if (v - def).abs() > 1e-3 {
        b.arc(
            c,
            r + 4.5 * k,
            ang(v.min(def)),
            ang(v.max(def)),
            3.0 * k,
            p.acc,
            true,
        );
    }
    if def > 0.01 && def < 0.99 {
        let a = ang(def);
        b.segment(
            at(c, r + 7.0 * k, a),
            at(c, r + 9.0 * k, a),
            1.5 * k,
            p.dim,
            false,
        );
    }
    round_shadow(b, c + vec2(0.0, k), r, 2.0 * k, p.black, 0.55);
    b.circle(
        c,
        r,
        Fill::V(mix(p.skirt, p.white, 0.16), mix(p.skirt, p.black, 0.35)),
    );
    b.circle_stroke(c, r - 0.7 * k, 1.4 * k, p.rim);
    let n = ((r / k) * 1.5) as usize;
    let knurl = with_alpha(mix(p.skirt, p.white, 0.16), 0.8);
    for i in 0..n.max(12) {
        let a = std::f32::consts::TAU * i as f32 / n.max(12) as f32;
        b.segment(
            at(c, r * 0.8, a),
            at(c, r - 2.0 * k, a),
            0.7 * k,
            knurl,
            false,
        );
    }
    let cr = r * 0.6;
    b.circle(c, cr + 0.8 * k, Fill::Solid(with_alpha(p.black, 0.5)));
    b.circle(c, cr, Fill::V(p.cap1, p.cap2));
    let spot = c + vec2(-0.24 * cr, -0.4 * cr);
    b.radial(
        Rect::from_center_size(spot, vec2(cr, cr) * 1.5),
        spot,
        vec2(cr, cr) * 0.75,
        &[(0.0, p.cap0), (1.0, with_alpha(p.cap1, 0.0))],
        12,
    );
    b.circle_stroke(c, cr, 0.6 * k, with_alpha(p.white, 0.35));
    let a = ang(v);
    b.segment(
        at(c, cr * 0.2, a),
        at(c, r - 2.5 * k, a),
        (r * 0.09).max(1.8 * k),
        p.pointer,
        true,
    );
    b.circle(at(c, r - 2.5 * k, a), 1.6 * k, Fill::Solid(p.acc));
}

/// A recessed value well (the board's `vwell`): the number in the mono, its unit after it
/// in the dim sans, the pair centred.
fn value_well(b: &mut Brush, s: &Style, m: &Map, p: &FidesInk, r: Rect, text: &str, st: State) {
    let k = m.k;
    b.rrect(r, 3.0 * k, Fill::Solid(p.well));
    let edge = if st.hovered {
        with_alpha(p.acc, 0.6)
    } else {
        with_alpha(p.well_edge, 0.6)
    };
    b.rrect_stroke(r.shrink(0.5 * k), 3.0 * k, k, edge);
    b.segment(
        pos2(r.left() + 3.0 * k, r.bottom() - 0.4 * k),
        pos2(r.right() - 3.0 * k, r.bottom() - 0.4 * k),
        0.8 * k,
        with_alpha(p.white, 0.10),
        false,
    );
    let text = minus(text);
    let (num, unit) = bd::split(&text);
    let ctx = b.ctx().clone();
    let nw = tw(&ctx, s, m, &mono(12.0, p.ink), Src::Str(num));
    let uw = if unit.is_empty() {
        0.0
    } else {
        tw(&ctx, s, m, &sans(11.0, p.dim, false), Src::Str(unit)) + 4.0
    };
    let x0 = r.center().x - (nw + uw) * 0.5 * k;
    let nr = Rect::from_min_max(
        pos2(x0 - 2.0 * k, r.top()),
        pos2(x0 + (nw + 2.0) * k, r.bottom()),
    );
    mono(12.0, p.ink).put_in(b, s, m.tk, nr, egui::Align::Center, Src::Str(num));
    if !unit.is_empty() {
        let ur = Rect::from_min_max(
            pos2(x0 + (nw + 4.0) * k, r.top()),
            pos2(x0 + (nw + uw + 4.0) * k, r.bottom()),
        );
        sans(11.0, p.dim, false).put_in(b, s, m.tk, ur, egui::Align::Min, Src::Str(unit));
    }
    if st.focused {
        focus_ring(b, r, 3.0 * k, s);
    }
}

// ---- controls ------------------------------------------------------------------------------

/// How a number of the face is drawn.
#[derive(Copy, Clone, Debug)]
enum Look {
    /// A knob (centre and radius on screen) with its well under it, the scale's two words
    /// (locale keys) beside the arc's ends.
    Knob {
        c: Pos2,
        r: f32,
        well: Rect,
        ends: Option<(&'static str, &'static str)>,
    },
    /// A knob with its well beside it (the output's rows).
    Row { c: Pos2, r: f32, well: Rect },
    /// A macro's knob, its value written beside it (no well).
    Macro { c: Pos2, r: f32, text: Rect },
    /// A paper well on the plan.
    Paper,
}

/// The rect a knob's cell takes: the knob and its well, 76 board points wide (the typing
/// field is the well's row: its bottom 20 points).
fn knob_cell(m: &Map, c: Pos2, r: f32, well: Rect) -> Rect {
    let w = 76.0 * m.k;
    Rect::from_min_max(
        pos2(c.x - w * 0.5, c.y - r - 6.0 * m.k),
        pos2(c.x + w * 0.5, well.bottom()),
    )
}

/// A number of the instrument at `r` (screen): the kit's cell under it (drag, wheel, keys,
/// double-click to its default, Ctrl+click or its menu to type, its menu's automation,
/// modulation and learn, a source dropped on it), drawn as the board draws it; one undo
/// step per gesture. Its readout's text is noted for the tests.
#[allow(clippy::too_many_arguments)]
fn number(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FidesInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    key: &str,
    r: Rect,
    look: Look,
) -> egui::Response {
    let Some(info) = spec.kind.param(key) else {
        return ui.allocate_rect(r, Sense::hover());
    };
    let (min, max, def, log) = (info.min, info.max, info.default, info.logarithmic);
    let mut v = spec.get(key);
    let mut rings = crate::views::inst::frame::rings_for(spec, key, s);
    let mut mod_rings = [(0.0, Color32::TRANSPARENT); crate::views::modulator::MAX_RINGS];
    let w = crate::views::inst::frame::wire(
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
    let fmt = move |x: f32, b: &mut String| {
        if pkey.starts_with("macro") {
            use std::fmt::Write as _;
            let _ = write!(b, "{:.0} %", x * 100.0);
            return;
        }
        crate::views::inst::organ::parts::readout(pkey, unit, x, b);
        if b.contains('-') {
            *b = b.replace('-', "\u{2212}");
        }
    };
    let mut text = String::new();
    fmt(v, &mut text);
    hits.values.push((key.to_string(), text));
    let k = m.k;
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        let kv = bd::look(l).map_or(0.0, |kl| kl.value);
        let kd = bd::look(l).map_or(0.0, |kl| kl.default);
        let calm = State {
            focused: false,
            ..st
        };
        match look {
            Look::Knob { c, r, well, ends } => {
                knob_paint(b, k, p, c, r, kv, kd);
                bd::marks(b, c, r + 6.0 * k, s, st, l);
                let _ = ends;
                value_well(b, s, m, p, well, l.value, calm);
            }
            Look::Row { c, r, well } => {
                knob_paint(b, k, p, c, r, kv, kd);
                bd::marks(b, c, r + 6.0 * k, s, st, l);
                value_well(b, s, m, p, well, l.value, calm);
            }
            Look::Macro { c, r, text } => {
                knob_paint(b, k, p, c, r, kv, kd);
                bd::marks(b, c, r + 6.0 * k, s, st, l);
                let shown = nb(&minus(l.value));
                mono(12.0, p.ink).put_in(b, s, m.tk, text, egui::Align::Min, Src::Str(&shown));
            }
            Look::Paper => {
                paper::paper_well(b, s, m, p, rect, l.value);
                if st.focused {
                    focus_ring(b, rect, 2.5 * k, s);
                }
            }
        }
    };
    fn whole(r: Rect, _: &Style) -> Rect {
        r
    }
    fn under(r: Rect, _: &Style) -> Rect {
        let k = r.width() / 76.0;
        Rect::from_min_max(pos2(r.left(), r.bottom() - 20.0 * k), r.max)
    }
    fn beside(r: Rect, _: &Style) -> Rect {
        let k = r.height() / 46.0;
        Rect::from_min_max(
            pos2(r.left() + 57.0 * k, r.top() + 25.0 * k),
            pos2(r.right(), r.top() + 45.0 * k),
        )
    }
    fn macro_value(r: Rect, _: &Style) -> Rect {
        let k = r.height() / 34.0;
        Rect::from_min_size(
            pos2(r.left() + 46.0 * k, r.top() + 15.0 * k),
            vec2(60.0, 18.0) * k,
        )
    }
    let value: fn(Rect, &Style) -> Rect = match look {
        Look::Knob { .. } => under,
        Look::Row { .. } => beside,
        Look::Macro { .. } => macro_value,
        Look::Paper => whole,
    };
    let mut cell = controls::Cell::new(v.clamp(min, max), min..=max, def.clamp(min, max))
        .log(log)
        .name(&name)
        .label(Src::Key(info.label_key))
        .format(&fmt)
        .wheel(true)
        .rings(&rings)
        .face(controls::Face {
            size: r.size() / s.k,
            value,
            paint: &paint,
        });
    cell = if w.on {
        cell.automation(w.automated).modulation(w.offer)
    } else {
        cell.plain()
    };
    let mut c = bd::at(ui, r);
    let out = cell.show(&mut c, s);
    let choice = if out.automate {
        Some(crate::kit::automate::Choice::Automate)
    } else {
        out.modulation
    };
    crate::views::inst::frame::wired(app, &w, choice, out.resp.rect);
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
    out.resp
}

/// A knob cell as the board's `cell`: its label over it, the knob of radius `r`, its well
/// under it (`ww` wide, or as its text needs), `gap` between them; `ends` the scale's words.
#[allow(clippy::too_many_arguments)]
fn cell(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FidesInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    key: &str,
    (cx, top): (f32, f32),
    (r, ww, gap): (f32, Option<f32>, f32),
    ends: Option<(&'static str, &'static str)>,
) {
    let ctx = ui.ctx().clone();
    let Some(info) = spec.kind.param(key) else {
        return;
    };
    let label = fit_word(&ctx, s, m, &sans(11.5, p.label, true), info.label_key, 92.0);
    with_brush(ui.painter(), |b| {
        let mut wd = sans(11.5, p.label, true);
        wd.spacing = 11.5 * 0.02;
        // The board's baseline is top + 11; one point higher keeps a descender («Velocity»)
        // 0.2 em clear of the knob's default tick at every zoom.
        wd.put(
            b,
            s,
            m,
            (cx, top + 10.0),
            96.0,
            Align2::CENTER_CENTER,
            Src::Str(&label),
        );
    });
    let cy = top + 20.0 + r + 5.0;
    if let Some((lo, hi)) = ends {
        // The scale's two words beside the arc's ends, clear of the well under it.
        with_brush(ui.painter(), |b| {
            let wd = sans(11.0, p.scale, false);
            wd.put(
                b,
                s,
                m,
                (cx - r - 7.0, cy + r + 4.0),
                60.0,
                Align2::RIGHT_CENTER,
                Src::Key(lo),
            );
            wd.put(
                b,
                s,
                m,
                (cx + r + 7.0, cy + r + 4.0),
                60.0,
                Align2::LEFT_CENTER,
                Src::Key(hi),
            );
        });
    }
    let text = value_text(spec, key);
    let w = ww
        .unwrap_or_else(|| (tw(&ctx, s, m, &mono(12.0, p.ink), Src::Str(&text)) + 16.0).max(60.0));
    let well = m.r(cx - w * 0.5, cy + r + gap, w, 20.0);
    let c = m.p(cx, cy);
    let rect = knob_cell(m, c, m.s(r), well);
    number(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        key,
        rect,
        Look::Knob {
            c,
            r: m.s(r),
            well,
            ends,
        },
    );
}

/// A click target at `r` (screen) with its hint: `name` and `tip` on the help line.
fn press(ui: &mut egui::Ui, id: egui::Id, r: Rect, name: &str, tip: &str) -> egui::Response {
    let resp = ui.interact(r, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, tip, Caps::NONE);
    }
    resp
}

/// What a set of templates draws: the exciters', the resonators' or the bodies'.
type Template = fn(&mut Brush, usize, Pos2, f32, Color32);

/// A template's tile: its board rect (x, y, w, h) and the value it sets.
type Tile = ((f32, f32, f32, f32), usize);

/// A scale's two words (locale keys), under its arc's ends.
type Ends = Option<(&'static str, &'static str)>;

/// The exciter's knobs: the hero and its scale's words, the first row, the second row.
type ExciterKnobs = (
    &'static str,
    Ends,
    [&'static str; 3],
    &'static [&'static str],
);

/// Templates for the stepped `key`: `tiles` are (board rect, the value it sets); a click
/// sets it (learnt as the classic switch is); `words` its words by value.
#[allow(clippy::too_many_arguments)]
fn templates(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FidesInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    key: &str,
    tiles: &[Tile],
    words: &[&'static str],
    draw: Template,
    lit: Option<usize>,
) {
    let ctx = ui.ctx().clone();
    let label = spec
        .kind
        .param(key)
        .map_or(String::new(), |i| t(i.label_key));
    app.controllers.inst_words.note(spec.kind, key, || {
        let srcs: Vec<Src<'static>> = words.iter().map(|w| Src::Key(w)).collect();
        crate::controllers_words::srcs(&srcs)
    });
    let k = m.k;
    for &((x, y, w, h), value) in tiles {
        let r = m.r(x, y, w, h);
        let word_key = words[value.min(words.len() - 1)];
        let word = fit_word(&ctx, s, m, &sans(11.0, p.ink, true), word_key, w - 6.0);
        let id = egui::Id::new(("fides-plan-tile", track.0, key, value));
        let resp = press(ui, id, r, &label, &word);
        let on = lit == Some(value);
        let st = State::of(&resp, on);
        with_brush(ui.painter(), |b| {
            let fill = if on { p.tile_on } else { p.tile };
            let lift = if st.hovered { 0.12 } else { 0.06 };
            b.rrect(
                r,
                7.0 * k,
                Fill::V(mix(fill, p.white, lift), mix(fill, p.black, 0.08)),
            );
            if on {
                b.rrect_stroke(r, 7.0 * k, 1.4 * k, p.acc);
            } else {
                b.rrect_stroke(r, 7.0 * k, k, p.plate_edge);
            }
            let ink = if on { p.acc_t } else { p.tile_ink };
            draw(
                b,
                value,
                m.p(x + w * 0.5, y + (h - 16.0) * 0.5 + 1.5),
                k,
                ink,
            );
            let wd = sans(11.0, if on { p.ink } else { p.tile_ink }, on);
            wd.put(
                b,
                s,
                m,
                (x + w * 0.5, y + h - 5.0),
                w - 2.0,
                Align2::CENTER_CENTER,
                Src::Str(&word),
            );
            if st.focused {
                focus_ring(b, r, 7.0 * k, s);
            }
        });
        let learning = crate::controllers::stepped_inst(app, ui, track, spec, key, &resp);
        if resp.clicked() && !learning && !on {
            app.set_inst_value(track, key, value as f32, false);
        }
        hits.note(format!("{key}={value}"), r);
    }
}

/// The band's own ••• menu: three round dots on a small key under its name; it opens the
/// editor's ⋯ menu (what the editor shows, the face it wears).
fn menu_key(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    m: &Map,
    p: &FidesInk,
    hits: &mut Hits,
    (x, y): (f32, f32),
    name: &str,
) {
    let k = m.k;
    let r = m.r(x, y, 26.0, 14.0);
    let id = egui::Id::new(("fides-plan-menu", name));
    let resp = press(ui, id, r, &t("face.fides.menu"), &t("face.fides.menu_tip"));
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        let lift = if st.hovered { 0.14 } else { 0.06 };
        b.rrect(
            r,
            4.0 * k,
            Fill::V(mix(p.tile, p.white, lift), mix(p.tile, p.black, 0.08)),
        );
        b.rrect_stroke(r, 4.0 * k, k, p.plate_edge);
        for i in 0..3 {
            b.circle(
                m.p(x + 7.0 + i as f32 * 6.0, y + 7.0),
                1.7 * k,
                Fill::Solid(p.tile_ink),
            );
        }
    });
    if resp.clicked() {
        app.inst.popup = crate::views::inst::Popup::More;
        app.inst.popup_from = Some(r);
    }
    hits.note(format!("menu.{name}"), r);
}

// ---- the cards -----------------------------------------------------------------------------

/// The exciter's knobs by kind: the hero (and its scale's words), the first row's three,
/// the second row's (the strike point is the plan's handle).
fn exciter_knobs(kind: cantus_dsp::fides::exciter::ExciterKind) -> ExciterKnobs {
    use cantus_dsp::fides::exciter::ExciterKind as E;
    match kind {
        E::Pluck | E::Pick | E::Mallet => (
            "exc.contact",
            Some(("face.fides.hard", "face.fides.soft")),
            ["exc.vel_tone", "exc.noise", "exc.tone"],
            &["exc.level", "velocity", "noise.level", "mpe.slide"],
        ),
        E::Bow => (
            "bow.pressure",
            None,
            ["bow.speed", "bow.attack", "bow.release"],
            &["exc.level", "mpe.press", "mpe.slide", "noise.level"],
        ),
        E::Noise => (
            "noise.color",
            None,
            ["noise.width", "noise.density", "noise.attack"],
            &["noise.release", "velocity", "noise.level", "mpe.slide"],
        ),
        E::Input => (
            "exc.level",
            None,
            ["bow.attack", "bow.release", "exc.tone"],
            &["velocity"],
        ),
    }
}

/// The exciter: its six kinds as templates; the hero and its knobs.
#[allow(clippy::too_many_arguments)]
fn exciter_card(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FidesInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    kind: cantus_dsp::fides::exciter::ExciterKind,
) {
    let ctx = ui.ctx().clone();
    let (x0, y0, x1, y1) = (568.0, 34.0, 1028.0, 346.0);
    with_brush(ui.painter(), |b| {
        panel(b, m, p, (x0, y0, x1 - x0, y1 - y0));
        title(
            b,
            &ctx,
            s,
            m,
            p,
            (x0 + 14.0, y0 + 22.0),
            x1 - x0 - 28.0,
            Src::Key("fides.exc.type"),
        );
    });
    let w = (x1 - x0 - 28.0 - 5.0 * 4.0) / 6.0;
    let tiles: Vec<_> = (0..6)
        .map(|i| ((x0 + 14.0 + i as f32 * (w + 4.0), y0 + 32.0, w, 46.0), i))
        .collect();
    let now = spec.get("exc.type").round().max(0.0) as usize;
    templates(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "exc.type",
        &tiles,
        &EXC_KEYS,
        marks::exciter,
        Some(now),
    );
    let (hero, ends, first, second) = exciter_knobs(kind);
    let hx = x0 + 78.0;
    cell(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        hero,
        (hx, y0 + 90.0),
        (30.0, Some(74.0), 9.0),
        ends,
    );
    let cols = [x0 + 196.0, x0 + 296.0, x0 + 396.0];
    for (cx, key) in cols.iter().zip(first) {
        cell(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            spec,
            key,
            (*cx, y0 + 96.0),
            (19.0, None, 9.0),
            None,
        );
    }
    if kind == cantus_dsp::fides::exciter::ExciterKind::Input {
        // What it hears: the strip whose audio excites it (ADR 0154), across two columns.
        let r = m.r(hx - 50.0, y0 + 214.0, 210.0, 80.0);
        let sd = s.function(crate::kit::Function::Dynamics);
        super::input_source(app, ui, r, track, &sd);
        hits.note("input.from", r);
        cell(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            spec,
            second[0],
            (cols[2], y0 + 206.0),
            (19.0, None, 9.0),
            None,
        );
        return;
    }
    let row = [hx, cols[0], cols[1], cols[2]];
    for (cx, key) in row.iter().zip(second) {
        cell(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            spec,
            key,
            (*cx, y0 + 206.0),
            (19.0, None, 9.0),
            None,
        );
    }
}

/// Resonator A: its twelve kinds as templates (three a row), Decay the hero, Material and
/// Inharmonicity (Listen is the mic on the plan).
#[allow(clippy::too_many_arguments)]
fn resonator_card(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FidesInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
) {
    let ctx = ui.ctx().clone();
    let (x0, y0, x1, y1) = (12.0, 354.0, 560.0, 556.0);
    with_brush(ui.painter(), |b| {
        panel(b, m, p, (x0, y0, x1 - x0, y1 - y0));
        title(
            b,
            &ctx,
            s,
            m,
            p,
            (x0 + 14.0, y0 + 22.0),
            x1 - x0 - 28.0,
            Src::Key("fides.res.type"),
        );
    });
    let (w, h) = (76.0, 35.0);
    let tiles: Vec<_> = (0..12)
        .map(|i| {
            let (r, c) = (i / 3, i % 3);
            (
                (
                    x0 + 14.0 + c as f32 * (w + 4.0),
                    y0 + 32.0 + r as f32 * (h + 4.0),
                    w,
                    h,
                ),
                i,
            )
        })
        .collect();
    let now = spec.get("a.type").round().max(0.0) as usize;
    templates(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "a.type",
        &tiles,
        &RES_KEYS,
        marks::resonator,
        Some(now),
    );
    let kx = x0 + 14.0 + 3.0 * (w + 4.0) + 8.0;
    cell(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "a.decay",
        (kx + 50.0, y0 + 40.0),
        (32.0, Some(76.0), 9.0),
        None,
    );
    cell(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "a.material",
        (kx + 150.0, y0 + 52.0),
        (19.0, None, 9.0),
        Some(("face.fides.wood", "face.fides.metal")),
    );
    cell(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "a.inharm",
        (kx + 238.0, y0 + 52.0),
        (19.0, None, 9.0),
        None,
    );
}

/// The body: off is the lamp in its heading, the six bodies a 3 × 2 grid; Body mix, Size
/// and Ring under them.
#[allow(clippy::too_many_arguments)]
fn body_card(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FidesInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    body_last: Option<u8>,
) {
    let ctx = ui.ctx().clone();
    let k = m.k;
    let (x0, y0, x1, y1) = (568.0, 354.0, 848.0, 556.0);
    let now = spec.get("body.type").round().max(0.0) as usize;
    let on = now > 0;
    let word = Src::Key(if on {
        "face.fides.on"
    } else {
        "face.fides.off"
    });
    let lw = 26.0 + tw(&ctx, s, m, &sans(11.0, p.ink, true), word);
    let lx = x1 - 14.0 - lw;
    let lr = m.r(lx, y0 + 8.0, lw, 18.0);
    with_brush(ui.painter(), |b| {
        panel(b, m, p, (x0, y0, x1 - x0, y1 - y0));
        title(
            b,
            &ctx,
            s,
            m,
            p,
            (x0 + 14.0, y0 + 22.0),
            lx - 10.0 - (x0 + 14.0),
            Src::Key("fides.body.type"),
        );
    });
    let name = t("fides.body.type");
    let resp = press(
        ui,
        egui::Id::new(("fides-plan-body-lamp", track.0)),
        lr,
        &name,
        &t("face.fides.body_lamp_tip"),
    );
    let st = State::of(&resp, on);
    with_brush(ui.painter(), |b| {
        let fill = if on { p.tile_on } else { p.tile };
        let lift = if st.hovered { 0.12 } else { 0.06 };
        b.rrect(
            lr,
            9.0 * k,
            Fill::V(mix(fill, p.white, lift), mix(fill, p.black, 0.08)),
        );
        if on {
            b.rrect_stroke(lr, 9.0 * k, 1.2 * k, p.acc);
        } else {
            b.rrect_stroke(lr, 9.0 * k, k, p.plate_edge);
        }
        let c = m.p(lx + 10.0, y0 + 17.0);
        if on {
            b.circle(c, 5.0 * k, Fill::Solid(with_alpha(p.acc, 0.25)));
            b.circle(c, 3.2 * k, Fill::Solid(p.acc));
        } else {
            b.circle(c, 3.2 * k, Fill::Solid(mix(p.tile, p.black, 0.35)));
            b.circle_stroke(c, 3.2 * k, 0.9 * k, p.tile_ink);
        }
        let wd = sans(11.0, if on { p.ink } else { p.tile_ink }, true);
        wd.put(
            b,
            s,
            m,
            (lx + 19.0, y0 + 21.0),
            lw - 20.0,
            Align2::LEFT_CENTER,
            word,
        );
        if st.focused {
            focus_ring(b, lr, 9.0 * k, s);
        }
    });
    let learning = crate::controllers::stepped_inst(app, ui, track, spec, "body.type", &resp);
    if resp.clicked() && !learning {
        let v = if on {
            0
        } else {
            body_last.filter(|b| *b > 0).unwrap_or(1)
        };
        app.set_inst_value(track, "body.type", v as f32, false);
    }
    hits.note("body.lamp", lr);
    let (w, h) = ((x1 - x0 - 28.0 - 8.0) / 3.0, 35.0);
    let tiles: Vec<_> = (1..7)
        .map(|v| {
            let i = v - 1;
            let (r, c) = (i / 3, i % 3);
            (
                (
                    x0 + 14.0 + c as f32 * (w + 4.0),
                    y0 + 30.0 + r as f32 * (h + 4.0),
                    w,
                    h,
                ),
                v,
            )
        })
        .collect();
    templates(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "body.type",
        &tiles,
        &BODY_KEYS,
        marks::body,
        on.then_some(now),
    );
    for (i, key) in ["body.mix", "body.size", "body.decay"].iter().enumerate() {
        let cx = x0 + 56.0 + i as f32 * 84.0;
        cell(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            spec,
            key,
            (cx, y0 + 106.0),
            (19.0, Some(60.0), 6.0),
            None,
        );
    }
}

/// The output as three rows, each knob with its word and its value beside it.
#[allow(clippy::too_many_arguments)]
fn output_card(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FidesInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
) {
    let ctx = ui.ctx().clone();
    let (x0, y0, x1, y1) = (856.0, 354.0, 1028.0, 556.0);
    with_brush(ui.painter(), |b| {
        panel(b, m, p, (x0, y0, x1 - x0, y1 - y0));
        title(
            b,
            &ctx,
            s,
            m,
            p,
            (x0 + 14.0, y0 + 22.0),
            x1 - x0 - 28.0,
            Src::Key("fides.output"),
        );
    });
    for (i, key) in ["release", "width", "gain"].iter().enumerate() {
        let cy = y0 + 62.0 + i as f32 * 52.0;
        let Some(info) = spec.kind.param(key) else {
            continue;
        };
        let label = fit_word(
            &ctx,
            s,
            m,
            &sans(11.5, p.label, true),
            info.label_key,
            x1 - x0 - 80.0,
        );
        with_brush(ui.painter(), |b| {
            sans(11.5, p.label, true).put(
                b,
                s,
                m,
                (x0 + 72.0, cy - 5.0),
                x1 - x0 - 80.0,
                Align2::LEFT_CENTER,
                Src::Str(&label),
            );
        });
        let text = value_text(spec, key);
        let w = tw(&ctx, s, m, &mono(12.0, p.ink), Src::Str(&text)) + 14.0;
        let well = m.r(x0 + 72.0, cy + 1.0, w, 20.0);
        let c = m.p(x0 + 38.0, cy);
        let rect = Rect::from_min_max(m.p(x0 + 15.0, cy - 24.0), m.p(x1 - 6.0, cy + 22.0));
        number(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            spec,
            key,
            rect,
            Look::Row {
                c,
                r: m.s(19.0),
                well,
            },
        );
    }
}

// ---- the frame's bands, in the bench's dress -------------------------------------------------

/// The macros (four to a page, ‹ › in the heading when there are more) and the modulation
/// sources as chips with their family's lamp, each a source dragged onto a number.
#[allow(clippy::too_many_arguments)]
fn bands(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FidesInk,
    face: &mut Face,
    track: TrackId,
    spec: &NativeSpec,
    y: f32,
) {
    use cantus_core::inst::modulation::{self as md, MACRO_KEYS};
    let ctx = ui.ctx().clone();
    let k = m.k;
    let (h, split) = (44.0, 548.0);
    let shown = crate::views::inst::frame::macros_shown(spec);
    let names = crate::views::inst::frame::macro_names(spec, &shown);
    let pages = shown.len().div_ceil(4).max(1);
    face.macro_page = face.macro_page.min(pages - 1);
    let hits = &mut face.hits;
    let heading = |b: &mut Brush, x: f32, src: Src<'_>| {
        let mut wd = sans(12.5, p.label, true);
        wd.spacing = 12.5 * 0.06;
        let w = tw(&ctx, s, m, &wd, src) + 6.0;
        wd.put(b, s, m, (x, y + 19.0), w, Align2::LEFT_CENTER, src);
    };
    if !app.inst.macros_closed {
        with_brush(ui.painter(), |b| {
            panel(b, m, p, (12.0, y, split - 18.0, h));
            heading(b, 24.0, Src::Key("shell.macros"));
        });
        menu_key(app, ui, m, p, hits, (24.0, y + 25.0), "macros");
        if pages > 1 {
            for (j, word) in ["\u{2039}", "\u{203a}"].into_iter().enumerate() {
                let r = m.r(56.0 + j as f32 * 18.0, y + 24.0, 16.0, 16.0);
                let tip = crate::i18n::tf(
                    "face.fides.macro_page",
                    &[
                        ("n", &(face.macro_page + 1).to_string()),
                        ("of", &pages.to_string()),
                    ],
                );
                let resp = press(
                    ui,
                    egui::Id::new(("fides-plan-page", track.0, j)),
                    r,
                    &t("shell.macros"),
                    &tip,
                );
                let st = State::of(&resp, false);
                with_brush(ui.painter(), |b| {
                    let c = if st.hovered { p.acc_t } else { p.dim };
                    sans(14.0, c, true).put_in(b, s, m.tk, r, egui::Align::Center, Src::Str(word));
                });
                if resp.clicked() {
                    face.macro_page = if j == 0 {
                        (face.macro_page + pages - 1) % pages
                    } else {
                        (face.macro_page + 1) % pages
                    };
                }
                hits.note(format!("macro_page.{j}"), r);
            }
        }
        let step = (split - 100.0) / 4.0;
        for (i, (&mi, label)) in shown
            .iter()
            .zip(&names)
            .skip(face.macro_page * 4)
            .take(4)
            .enumerate()
        {
            let x = 104.0 + i as f32 * step;
            let key: &'static str = MACRO_KEYS[mi];
            let room = step - 52.0;
            let lr = m.r(x + 46.0, y + 8.0, room, 16.0);
            with_brush(ui.painter(), |b| {
                sans(11.5, p.label, true).put(
                    b,
                    s,
                    m,
                    (x + 48.0, y + h * 0.5 - 3.0),
                    room,
                    Align2::LEFT_CENTER,
                    Src::Str(label),
                );
            });
            // Its name is the source: drag it onto a number to modulate it with the macro.
            crate::views::inst::frame::drag_source(ui, lr, key);
            let c = m.p(x + 20.0, y + h * 0.5);
            let rect = Rect::from_min_size(m.p(x, y + 5.0), vec2(108.0, 34.0) * k);
            let text = m.r(x + 48.0, y + h * 0.5 + 5.0, room, 14.0);
            number(
                app,
                ui,
                s,
                m,
                p,
                hits,
                track,
                spec,
                key,
                rect,
                Look::Macro {
                    c,
                    r: m.s(18.0),
                    text,
                },
            );
        }
    }
    if !app.inst.mods_closed {
        let x0 = split;
        with_brush(ui.painter(), |b| {
            panel(b, m, p, (x0, y, 1040.0 - 12.0 - x0, h));
            heading(b, x0 + 12.0, Src::Key("shell.modulation"));
        });
        menu_key(app, ui, m, p, hits, (x0 + 12.0, y + 25.0), "mods");
        let tags: Vec<&'static str> = spec
            .kind
            .sources()
            .iter()
            .copied()
            .filter(|t| !t.starts_with("macro") && md::source(t).is_some())
            .collect();
        let (cx, cy) = (x0 + 106.0, y + 6.0);
        let per = tags.len().div_ceil(2).max(1);
        let cw = (1040.0 - 24.0 - cx) / per as f32;
        for (i, tag) in tags.iter().enumerate() {
            let (row, col) = (i / per, i % per);
            let (x, yy) = (cx + col as f32 * cw, cy + row as f32 * 19.0);
            let r = m.r(x, yy, cw - 5.0, 17.0);
            let label = crate::views::inst::frame::source_label(tag);
            let count = md::connections(spec).filter(|c| c.src == *tag).count();
            let hue = crate::kit::skin::cue_hue(s, crate::views::inst::source_family(tag));
            let hovered = ui.rect_contains_pointer(r);
            with_brush(ui.painter(), |b| {
                let ground = if p.light {
                    mix(p.plate, p.white, 0.6)
                } else {
                    mix(p.plate, p.black, 0.25)
                };
                let ground = if hovered {
                    mix(ground, p.acc, 0.12)
                } else {
                    ground
                };
                b.rrect(r, 3.0 * k, Fill::Solid(ground));
                b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.plate_edge);
                b.rrect(m.r(x + 3.0, yy + 3.0, 2.4, 11.0), k, Fill::Solid(hue));
                let room = cw - 15.0 - if count > 0 { 10.0 } else { 0.0 };
                // At 11 points, or a half point smaller where a long word needs it (the
                // window drawn at a scale between the text's eighths).
                let size = [11.0, 10.5, 10.0]
                    .into_iter()
                    .find(|z| tw(&ctx, s, m, &cond(*z, p.ink), Src::Str(&label)) <= room)
                    .unwrap_or(10.0);
                cond(size, p.ink).put(
                    b,
                    s,
                    m,
                    (x + 10.0, yy + 12.6),
                    room + 2.0,
                    Align2::LEFT_CENTER,
                    Src::Str(&label),
                );
                if count > 0 {
                    let n = count.min(9).to_string();
                    mono(10.5, p.dim).put(
                        b,
                        s,
                        m,
                        (x + cw - 9.0, yy + 12.6),
                        10.0,
                        Align2::RIGHT_CENTER,
                        Src::Str(&n),
                    );
                }
            });
            crate::views::inst::frame::drag_source(ui, r, tag);
            hits.note(format!("src.{tag}"), r);
        }
    }
}

/// The docked keyboard: a key slip in the bench's wood, ivory whites, the keys sounding lit
/// (held, or the newest note the engine plays), its octaves named; click to play (lower on
/// a key is louder), drag across to play a run — as the frame's keyboard.
#[allow(clippy::too_many_arguments)]
fn keyboard(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FidesInk,
    hits: &mut Hits,
    track: TrackId,
    y: f32,
    sounding: Option<u8>,
) {
    use crate::views::inst::{key_at, KEYBOARD_RANGE};
    let k = m.k;
    let (lo, hi) = KEYBOARD_RANGE;
    let (x0, x1, h) = (12.0, 1028.0, 40.0);
    let slip = m.r(x0, y, x1 - x0, h);
    let keys = m.r(x0 + 4.0, y + 6.0, x1 - x0 - 8.0, h - 8.0);
    let mut lit = app.inst.held.clone();
    if let Some(n) = sounding {
        if !lit.contains(&n) {
            lit.push(n);
        }
    }
    let black = |n: u8| matches!(n % 12, 1 | 3 | 6 | 8 | 10);
    let whites: Vec<u8> = (lo..=hi).filter(|n| !black(*n)).collect();
    let wk = keys.width() / whites.len() as f32;
    with_brush(ui.painter(), |b| {
        b.rrect(slip, 5.0 * k, Fill::Solid(p.slip));
        for (i, n) in whites.iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(keys.left() + i as f32 * wk + 0.5 * k, keys.top()),
                vec2(wk - k, keys.height()),
            );
            let fill = if lit.contains(n) {
                Fill::V(mix(p.acc, p.white, 0.45), p.acc)
            } else {
                Fill::V(p.key_w, mix(p.key_w, p.black, 0.08))
            };
            b.rrect(r, 2.0 * k, fill);
        }
        for (i, n) in whites.iter().enumerate().skip(1) {
            let left = whites[i - 1];
            if left + 1 != *n {
                let bn = left + 1;
                let bw = wk * 0.62;
                let r = Rect::from_min_size(
                    pos2(keys.left() + i as f32 * wk - bw * 0.5, keys.top()),
                    vec2(bw, keys.height() * 0.6),
                );
                let fill = if lit.contains(&bn) {
                    Fill::Solid(p.acc)
                } else {
                    Fill::V(mix(p.key_b, p.white, 0.18), p.key_b)
                };
                b.rrect(r, 1.5 * k, fill);
            }
        }
        for (i, n) in whites.iter().enumerate() {
            if n % 12 != 0 {
                continue;
            }
            let ink = if lit.contains(n) {
                let ground = mix(p.acc, p.white, 0.12);
                use crate::kit::color::contrast;
                if contrast(p.white, ground) >= contrast(p.p_ink, ground) {
                    p.white
                } else {
                    p.p_ink
                }
            } else {
                p.key_label
            };
            let word = crate::controllers::note_name(*n);
            let x = (keys.left() + i as f32 * wk - m.p(0.0, 0.0).x) / k + 4.0;
            sans(11.0, ink, false).put(
                b,
                s,
                m,
                (x, y + 6.0 + h - 8.0 - 4.0),
                wk / k,
                Align2::LEFT_CENTER,
                Src::Str(&word),
            );
        }
    });
    hits.keyboard = keys;
    hits.lit = lit;
    crate::views::device_chrome::publish(
        ui.ctx(),
        crate::views::device_chrome::Spot::InstKeys(track),
        keys,
    );
    let resp = ui.interact(
        keys,
        egui::Id::new(("fides-plan-keys", track.0)),
        Sense::click_and_drag(),
    );
    let resp = crate::views::hint::said_with(resp, || t("ux.hint.keyboard"));
    let pointer = resp.interact_pointer_pos();
    let down = resp.is_pointer_button_down_on();
    let under = pointer.and_then(|q| key_at(keys, q));
    let playing = app.inst.held.first().copied();
    if down && under != playing {
        if let Some(n) = playing {
            app.engine.note_off(track, n);
            app.inst.held.clear();
        }
        if let (Some(n), Some(q)) = (under, pointer) {
            let frac = ((q.y - keys.top()) / keys.height()).clamp(0.0, 1.0);
            app.engine
                .note_on(track, n, (40.0 + 87.0 * frac).round() as u8);
            app.inst.held.push(n);
        }
    } else if !down {
        for n in std::mem::take(&mut app.inst.held) {
            app.engine.note_off(track, n);
        }
    }
}

// ---- the face ------------------------------------------------------------------------------

/// The plan face in the editor's body `area`: the board whole, keyboard and bands
/// included (the frame draws none of its own under it). The ⋯ menu's Keyboard, Macros and
/// Modulation fold them: the board closes up over what is folded.
pub fn view(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    area: Rect,
) {
    use cantus_dsp::fides::tel;
    let p = pal();
    let mut face = std::mem::take(&mut app.inst.fides);
    face.hits = Hits::default();
    let fs = cantus_engine::inst::fides::settings(spec);
    let tele = app.inst_telemetry();
    let alive = tele[tel::ALIVE] > 0.5 && tele[tel::KEY] >= 0.0 && tele[tel::KEY] < 128.0;
    if alive {
        face.last = Some((tele[tel::KEY].round() as u8, tele[tel::F0]));
    }
    let body = spec.get("body.type").round();
    if body > 0.5 {
        face.body_last = Some(body as u8);
    }
    let now = face.last.map_or_else(
        || {
            // C4, the key the decay law is measured at, as the settings tune it.
            let st = 60.0 - 69.0 + fs.transpose_st + fs.fine_ct / 100.0;
            Now {
                key: 60,
                f0: fs.a4 * (st / 12.0).exp2(),
            }
        },
        |(key, f0)| Now { key, f0 },
    );
    let keys = crate::views::inst::keyboard_shown(app);
    let band_row = !(app.inst.macros_closed && app.inst.mods_closed);
    let h = WINDOW.1 - if keys { 0.0 } else { 50.0 } - if band_row { 0.0 } else { 50.0 };
    let m = Map::instrument(area, WINDOW.0, h);
    let tokens = crate::kit::tokens::current();
    let night = if tokens.dark {
        crate::kit::skin::boards::night(&tokens)
    } else {
        0.0
    };
    with_brush(ui.painter(), |b| case(b, area, &m, &p));
    {
        let hits = &mut face.hits;
        paper::plan(app, ui, s, &m, &p, hits, track, spec, &fs, &now, night);
        exciter_card(app, ui, s, &m, &p, hits, track, spec, fs.exc.kind);
        resonator_card(app, ui, s, &m, &p, hits, track, spec);
        body_card(app, ui, s, &m, &p, hits, track, spec, face.body_last);
        output_card(app, ui, s, &m, &p, hits, track, spec);
    }
    let mut y = 562.0;
    if band_row {
        bands(app, ui, s, &m, &p, &mut face, track, spec, y);
        y += 50.0;
    }
    if keys {
        let sounding = alive.then(|| tele[tel::KEY].round() as u8);
        keyboard(app, ui, s, &m, &p, &mut face.hits, track, y, sounding);
    }
    app.inst.fides = face;
}
