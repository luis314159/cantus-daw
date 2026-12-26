//! Lamina as **the tine and its pickup** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces4/lamina-A.png`, «Púa y pastilla», and its Paper and Night boards): a
//! 70s keyboard's burgundy lacquer, rose and brass. One glass reads left to right as the
//! sound travels ([`glass`]): the tine for the key last played drawn to scale (the clamp, the
//! brass tone bar, the tuning spring, the hammer at its strike point, its swing), then the
//! pickup seen from the tip at true scale (the tip's travel, the pole piece `gap` mm away and
//! `offset` mm across — the handle — under the flux law with the swing lit on it), then what
//! the pickup makes of one cycle and its harmonics: the bark, computed from the DSP's own
//! law. Beside it the dampers' engagement across the pedal's travel (the half-pedal zone
//! round the lift point, its handle) over a sustain pedal drawn at its angle. Under them one
//! lacquered rail as on the instrument: Tine, Preamp, Tremolo (its mode a three-way rocker),
//! Output, Drive and Depth the heroes; the frame's macros, sources and keyboard in the
//! keyboard's dress (red felt over the keys).
//!
//! Every control is the Play view's of today (the same keys, the same commands): every knob
//! is the kit's cell (drag, wheel, keys, double-click to its default, typing, its menu,
//! learn, modulation dropped on it); the rockers are clicks that set their switch, learnt as
//! the classic switch is; the pole piece and the lift point drag as the classic displays'
//! did. *Classic* in the ⋯ menu keeps the Play view of cards (`unit_views`:
//! `{"lamina": "classic"}`).

#[path = "epiano_tine_glass.rs"]
mod glass;

use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{LaminaInk, LaminaPal, LAMINA_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State, Style};
use crate::views::fx::board::{self as bd, Map, Words};
use crate::views::fx::{controls, unit_view};
use cantus_core::{NativeSpec, TrackId};
use cantus_dsp::lamina::geometry::Engine;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};

/// Lamina in the settings' unit views.
pub const UNIT: &str = "lamina";
/// The view id of the tine face.
pub const NEW: &str = "tine";
/// The window the board was drawn on (its header the instrument shell's 28 points).
pub const WINDOW: (f32, f32) = (1040.0, 680.0);

/// Whether the Play view shows the tine face (not *Classic*, and units wear their faces).
pub fn on() -> bool {
    !unit_view::face::classic(UNIT)
}

/// Where the face drew its parts last frame (tests point at them).
#[derive(Clone, Debug)]
pub struct Hits {
    /// The glass and the keyboard.
    pub glass: Rect,
    pub keyboard: Rect,
    /// Each control drawn: its name (a parameter's key, a rocker's `key=index`, a handle's
    /// or a band's word) and rect.
    pub controls: Vec<(String, Rect)>,
    /// The words the face's wells and captions read (a key and its text).
    pub values: Vec<(String, String)>,
    /// The harmonics drawn, in dB under the first; the keys lit on the keyboard.
    pub harmonics: Vec<f32>,
    pub lit: Vec<u8>,
}

impl Default for Hits {
    fn default() -> Self {
        Hits {
            glass: Rect::NOTHING,
            keyboard: Rect::NOTHING,
            controls: Vec::new(),
            values: Vec::new(),
            harmonics: Vec::new(),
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

    /// The text the well or caption `key` read.
    pub fn value(&self, key: &str) -> Option<&str> {
        self.values
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    fn note(&mut self, name: impl Into<String>, r: Rect) {
        self.controls.push((name.into(), r));
    }

    fn read(&mut self, key: &str, text: impl Into<String>) {
        self.values.push((key.to_string(), text.into()));
    }
}

/// A strike's swing as the engine reported it: the key, its velocity, the tip's travel.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Swing {
    pub key: u8,
    pub velocity: f32,
    pub lo: f32,
    pub hi: f32,
}

impl Swing {
    /// Half the travel, mm.
    pub fn amp(&self) -> f32 {
        ((self.hi - self.lo) * 0.5).max(0.0)
    }

    /// The travel's middle, mm.
    pub fn centre(&self) -> f32 {
        (self.hi + self.lo) * 0.5
    }
}

/// What the face keeps between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    /// The last strike heard, its widest swing: the glass is drawn for it, and keeps it
    /// when the note has rung out.
    pub last: Option<Swing>,
    /// The macros' page (four to a page).
    pub macro_page: usize,
}

/// The palette for the theme as installed.
fn pal() -> LaminaInk {
    LaminaPal::pick(&LAMINA_ROOMS, &crate::kit::tokens::current())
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

/// The board's mono figures, at its 500.
fn mono(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_strong()
}

/// `text` with its spaces made no-break ones: a number and its unit set whole.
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

/// `words` at their size, or a half point smaller (down to nine tenths) where `src` is wider
/// than `room` board points: the window drawn at a scale between the text's eighths sets
/// the words a little larger than the board.
fn fitted(ctx: &egui::Context, s: &Style, m: &Map, words: Words, src: Src<'_>, room: f32) -> Words {
    let mut w = words;
    let least = words.size * 0.9;
    while w.size > least && tw(ctx, s, m, &w, src) > room {
        w.size = (w.size - 0.25).max(least);
    }
    w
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

/// A click target at `r` (screen) with its hint: `name` and `tip` on the help line.
fn press(ui: &mut egui::Ui, id: egui::Id, r: Rect, name: &str, tip: &str) -> egui::Response {
    let resp = ui.interact(r, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, tip, Caps::NONE);
    }
    resp
}

// ---- the parts the board draws --------------------------------------------------------------

/// Burgundy lacquer (Material::Lacquer): a deep ground with one long soft sheen over its top
/// two fifths.
fn case(b: &mut Brush, area: Rect, m: &Map, p: &LaminaInk) {
    b.rect(area, Fill::V(p.case_hi, p.case));
    let top = m.p(0.0, 28.0).y.max(area.top());
    let sheen = Rect::from_min_max(
        pos2(area.left(), top),
        pos2(area.right(), top + (area.bottom() - top) * 0.4),
    );
    let lit = if p.light { 0.35 } else { 0.05 };
    b.rect(
        sheen,
        Fill::V(with_alpha(p.white, lit), with_alpha(p.white, 0.0)),
    );
}

/// A lacquered plate (board rect, radius `r`): its shadow, its face, its edge, a lit top line.
fn panel(b: &mut Brush, m: &Map, p: &LaminaInk, (x, y, w, h): (f32, f32, f32, f32), r: f32) {
    let k = m.k;
    let rect = m.r(x, y, w, h);
    b.rrect(
        rect.translate(vec2(0.0, 2.0 * k)),
        r * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    let stops = [
        (0.0, mix(p.plate, p.white, 0.07)),
        (0.5, p.plate),
        (1.0, mix(p.plate, p.black, 0.08)),
    ];
    b.rrect(rect, r * k, Fill::Stops(&stops));
    b.rrect_stroke(rect, r * k, k, p.plate_edge);
    let lit = if p.light { 0.7 } else { 0.14 };
    b.segment(
        m.p(x + r, y + 1.0),
        m.p(x + w - r, y + 1.0),
        0.9 * k,
        with_alpha(p.white, lit),
        false,
    );
}

/// A section's name on a plate (12.5 points, semi-bold, letters a little apart).
#[allow(clippy::too_many_arguments)]
fn title(
    b: &mut Brush,
    ctx: &egui::Context,
    s: &Style,
    m: &Map,
    (x, y): (f32, f32),
    ink: Color32,
    src: Src<'_>,
) {
    let mut wd = sans(12.5, ink, true);
    wd.spacing = 12.5 * 0.04;
    let w = tw(ctx, s, m, &wd, src) + 6.0;
    wd.put(b, s, m, (x, y), w, Align2::LEFT_CENTER, src);
}

/// A convex polygon (screen) filled by a gradient running from `a0` to `a1` through
/// `stops` — left to right, or top to bottom when `down`: cut into `n` slabs across it,
/// each its colour at its middle (the board's gradients on shapes the brush fills plain:
/// the glass's sheen, the tone bar, the rod, the pole piece).
fn grad(
    b: &mut Brush,
    pts: &[Pos2],
    down: bool,
    (a0, a1): (f32, f32),
    stops: &[(f32, Color32)],
    n: usize,
) {
    let at = |t: f32| -> Color32 {
        let t = t.clamp(0.0, 1.0);
        let mut prev = stops[0];
        for &st in stops {
            if t <= st.0 {
                let span = (st.0 - prev.0).max(1e-6);
                return prev
                    .1
                    .lerp_to_gamma(st.1, ((t - prev.0) / span).clamp(0.0, 1.0));
            }
            prev = st;
        }
        prev.1
    };
    let axis = |q: Pos2| if down { q.y } else { q.x };
    let lo = pts.iter().map(|q| axis(*q)).fold(f32::INFINITY, f32::min);
    let hi = pts
        .iter()
        .map(|q| axis(*q))
        .fold(f32::NEG_INFINITY, f32::max);
    if hi <= lo || stops.is_empty() {
        return;
    }
    let mut a = Poly::default();
    let mut c = Poly::default();
    // Opaque, each slab reaches a pixel into the next: their feathered edges meet without a
    // seam; translucent, they meet edge to edge (an overlap would draw a line).
    let opaque = stops.iter().all(|(_, c)| c.a() == 255);
    let px = if opaque { b.px() } else { 0.0 };
    for i in 0..n {
        let sa = lo + (hi - lo) * i as f32 / n as f32;
        let sb = lo + (hi - lo) * (i + 1) as f32 / n as f32;
        // Sutherland–Hodgman against the slab's two sides.
        clip(pts, &mut a, |q| axis(q) - sa);
        let over = if i + 1 < n { px } else { 0.0 };
        clip(a.pts(), &mut c, |q| sb + over - axis(q));
        if c.n >= 3 {
            let mid = (sa + sb) * 0.5;
            b.polygon(c.pts(), at((mid - a0) / (a1 - a0).max(1e-6)));
        }
    }
}

/// A small polygon kept on the stack (no allocation a frame).
struct Poly {
    p: [Pos2; 48],
    n: usize,
}

impl Default for Poly {
    fn default() -> Self {
        Poly {
            p: [Pos2::ZERO; 48],
            n: 0,
        }
    }
}

impl Poly {
    fn pts(&self) -> &[Pos2] {
        &self.p[..self.n]
    }

    fn push(&mut self, q: Pos2) {
        if self.n < self.p.len() {
            self.p[self.n] = q;
            self.n += 1;
        }
    }
}

/// The part of the convex polygon `pts` where `side` ≥ 0, into `out`.
fn clip(pts: &[Pos2], out: &mut Poly, side: impl Fn(Pos2) -> f32) {
    out.n = 0;
    let n = pts.len();
    for i in 0..n {
        let (p0, p1) = (pts[i], pts[(i + 1) % n]);
        let (d0, d1) = (side(p0), side(p1));
        if d0 >= 0.0 {
            out.push(p0);
        }
        if (d0 >= 0.0) != (d1 >= 0.0) {
            let t = d0 / (d0 - d1);
            out.push(p0 + (p1 - p0) * t);
        }
    }
}

/// A skirted knob (KnobShape::Skirted): its track and value arc from the default, the
/// default's notch, a fluted black skirt with a lit lip, a brushed aluminium top with its
/// rings and the white line. `v` and `def` are turns, 0 … 1.
fn knob_paint(b: &mut Brush, k: f32, p: &LaminaInk, c: Pos2, r: f32, v: f32, def: f32) {
    use crate::kit::board::{ang, at, round_shadow};
    b.arc(c, r + 5.0 * k, ang(0.0), ang(1.0), 3.0 * k, p.track, true);
    if (v - def).abs() > 1e-3 {
        b.arc(
            c,
            r + 5.0 * k,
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
    round_shadow(b, c + vec2(0.0, 1.5 * k), r, 3.0 * k, p.black, 0.6);
    b.circle(
        c,
        r,
        Fill::V(mix(p.skirt, p.white, 0.14), mix(p.skirt, p.black, 0.3)),
    );
    b.circle_stroke(c, r - 0.7 * k, 1.4 * k, p.rim);
    let flute = with_alpha(mix(p.skirt, p.white, 0.2), 0.7);
    for i in 0..24 {
        let a = std::f32::consts::TAU * i as f32 / 24.0;
        b.segment(
            at(c, r * 0.74, a),
            at(c, r - 2.2 * k, a),
            1.1 * k,
            flute,
            false,
        );
    }
    let tr = r * 0.66;
    b.circle(c, tr + 0.8 * k, Fill::Solid(with_alpha(p.black, 0.55)));
    let top = [(0.0, p.alu0), (0.55, p.alu1), (1.0, p.alu2)];
    b.circle(c, tr, Fill::Stops(&top));
    let spot = c + vec2(-0.2 * tr, -0.36 * tr);
    b.radial(
        Rect::from_center_size(spot, vec2(tr, tr) * 1.2),
        spot,
        vec2(tr, tr) * 0.55,
        &[(0.0, p.alu0), (1.0, with_alpha(p.alu0, 0.0))],
        10,
    );
    for i in 0..3 {
        b.circle_stroke(
            c,
            tr * (0.35 + 0.2 * i as f32),
            0.5 * k,
            with_alpha(p.white, 0.25),
        );
    }
    let a = ang(v);
    b.segment(
        at(c, tr * 0.15, a),
        at(c, r - 2.0 * k, a),
        (r * 0.09).max(1.8 * k),
        p.white,
        true,
    );
    b.segment(
        at(c, tr * 0.15, a),
        at(c, tr, a),
        (r * 0.08).max(1.6 * k),
        p.ptr_dark,
        true,
    );
}

/// A recessed value well (the board's `vwell`): the number in the mono, its unit after it
/// in the dim sans, the pair centred.
fn value_well(b: &mut Brush, s: &Style, m: &Map, p: &LaminaInk, r: Rect, text: &str, st: State) {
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
    /// A knob (centre and radius on screen) with its well under it.
    Knob { c: Pos2, r: f32, well: Rect },
    /// A macro's knob, its value written beside it (no well).
    Macro { c: Pos2, r: f32, text: Rect },
    /// A value well alone (the lift point's).
    Well,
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
    p: &LaminaInk,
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
    hits.read(key, text);
    let k = m.k;
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        let kv = bd::look(l).map_or(0.0, |kl| kl.value);
        let kd = bd::look(l).map_or(0.0, |kl| kl.default);
        let calm = State {
            focused: false,
            ..st
        };
        match look {
            Look::Knob { c, r, well } => {
                knob_paint(b, k, p, c, r, kv, kd);
                bd::marks(b, c, r + 6.5 * k, s, st, l);
                value_well(b, s, m, p, well, l.value, calm);
            }
            Look::Macro { c, r, text } => {
                knob_paint(b, k, p, c, r, kv, kd);
                bd::marks(b, c, r + 6.5 * k, s, st, l);
                let shown = nb(&minus(l.value));
                mono(12.0, p.ink).put_in(b, s, m.tk, text, egui::Align::Min, Src::Str(&shown));
            }
            Look::Well => value_well(b, s, m, p, rect, l.value, st),
        }
    };
    fn whole(r: Rect, _: &Style) -> Rect {
        r
    }
    fn under(r: Rect, _: &Style) -> Rect {
        let k = r.width() / 76.0;
        Rect::from_min_max(pos2(r.left(), r.bottom() - 20.0 * k), r.max)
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
        Look::Macro { .. } => macro_value,
        Look::Well => whole,
    };
    let mut cell = controls::Cell::new(v.clamp(min, max), min..=max, def.clamp(min, max))
        .log(log)
        .name(&name)
        .label(Src::Key(info.label_key))
        .format(&fmt)
        // The unit reads what is typed: «35» into a percentage is 35 % (a macro stores 0 … 1
        // with no unit of its own and prints a percentage).
        .unit(if pkey.starts_with("macro") { "%" } else { unit })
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
/// under it (`ww` wide, or as its text needs).
#[allow(clippy::too_many_arguments)]
fn cell(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LaminaInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    key: &str,
    (cx, top): (f32, f32),
    (r, ww): (f32, Option<f32>),
) {
    let ctx = ui.ctx().clone();
    let Some(info) = spec.kind.param(key) else {
        return;
    };
    let mut wd = sans(11.5, p.label, true);
    wd.spacing = 11.5 * 0.02;
    let label = fit_word(&ctx, s, m, &wd, info.label_key, 84.0);
    with_brush(ui.painter(), |b| {
        wd.put(
            b,
            s,
            m,
            (cx, top + 11.0),
            90.0,
            Align2::CENTER_CENTER,
            Src::Str(&label),
        );
    });
    let cy = top + 20.0 + r + 6.0;
    let text = value_text(spec, key);
    let full = format!("{text} ");
    let w = ww
        .unwrap_or_else(|| (tw(&ctx, s, m, &mono(12.0, p.ink), Src::Str(&full)) + 18.0).max(62.0));
    let well = m.r(cx - w * 0.5, cy + r + 10.0, w, 20.0);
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
        Look::Knob { c, r: m.s(r), well },
    );
}

/// A switch's segments (the engine's two, across; the tremolo's three, down): each a click
/// that sets `key` to its index, learnt as the classic switch is; the chosen one pressed and
/// lit. `rects` are board rects.
#[allow(clippy::too_many_arguments)]
fn rocker(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LaminaInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    key: &str,
    words: &[&'static str],
    (x, y, w, h): (f32, f32, f32, f32),
    across: bool,
    tip: &str,
) {
    let ctx = ui.ctx().clone();
    let k = m.k;
    let n = words.len();
    let chosen = spec.get(key).round().max(0.0) as usize;
    let label = spec
        .kind
        .param(key)
        .map_or(String::new(), |i| t(i.label_key));
    app.controllers.inst_words.note(spec.kind, key, || {
        let srcs: Vec<Src<'static>> = words.iter().map(|w| Src::Key(w)).collect();
        crate::controllers_words::srcs(&srcs)
    });
    with_brush(ui.painter(), |b| {
        let r = m.r(x, y, w, h);
        b.rrect(r, 5.0 * k, Fill::Solid(mix(p.rock, p.black, 0.25)));
        b.rrect_stroke(r, 5.0 * k, k, p.plate_edge);
    });
    for (i, word_key) in words.iter().enumerate() {
        let (sx, sy, sw, sh) = if across {
            let cw = w / n as f32;
            (x + i as f32 * cw, y, cw, h)
        } else {
            let ch = h / n as f32;
            (x, y + i as f32 * ch, w, ch)
        };
        let seg = m.r(sx + 2.0, sy + 2.0, sw - 4.0, sh - 4.0);
        let on = i == chosen;
        // Across, the chosen word sits right of its lamp, the others centred; down, every
        // word right of the lamp's place.
        let room = match (across, on) {
            (true, true) => sw - 26.0,
            (true, false) => sw - 12.0,
            (false, _) => sw - 28.0,
        };
        let wd = sans(11.5, if on { p.ink } else { p.dim }, on);
        let word = fit_word(&ctx, s, m, &wd, word_key, room);
        let id = egui::Id::new(("lamina-tine-rocker", track.0, key, i));
        let resp = press(ui, id, seg, &label, &format!("{word} \u{b7} {tip}"));
        let st = State::of(&resp, on);
        with_brush(ui.painter(), |b| {
            let g = if on { p.rock_on } else { p.rock };
            // The engine's chosen key pressed in (lit from below); the rest raised.
            let (top, low) = if across && on {
                (mix(g, p.black, 0.15), mix(g, p.white, 0.08))
            } else {
                (mix(g, p.white, 0.10), mix(g, p.black, 0.12))
            };
            let lift = if st.hovered && !on { 0.06 } else { 0.0 };
            b.rrect(
                seg,
                4.0 * k,
                Fill::V(mix(top, p.white, lift), mix(low, p.white, lift)),
            );
            let (dot, tx, align) = if across {
                (
                    m.p(sx + 11.0, sy + sh * 0.5),
                    sx + sw * 0.5 + if on { 5.0 } else { 0.0 },
                    Align2::CENTER_CENTER,
                )
            } else {
                (
                    m.p(sx + 12.0, sy + sh * 0.5),
                    sx + 22.0,
                    Align2::LEFT_CENTER,
                )
            };
            if on {
                b.circle(dot, if across { 2.6 } else { 2.8 } * k, Fill::Solid(p.acc));
            }
            wd.put(
                b,
                s,
                m,
                (tx, sy + sh * 0.5 + 4.3),
                room + 4.0,
                align,
                Src::Str(&word),
            );
            if st.focused {
                focus_ring(b, seg, 4.0 * k, s);
            }
        });
        let learning = crate::controllers::stepped_inst(app, ui, track, spec, key, &resp);
        if resp.clicked() && !learning && !on {
            app.set_inst_value(track, key, i as f32, false);
        }
        hits.note(format!("{key}={i}"), seg);
    }
}

// ---- the rail ------------------------------------------------------------------------------

/// The tremolo's three modes, in its switch's order (the classic switch's words: each drawn
/// whole where it fits, else its short form — «The engine's» is «Auto» on the rocker).
const TREMS: [&str; 3] = ["epiano.trem_auto", "epiano.trem_pan", "epiano.trem_amp"];

/// One lacquered rail as on the instrument (board y 384 … 556): Tine, Preamp, Tremolo,
/// Output, brass rules between them; Drive and Depth the heroes.
#[allow(clippy::too_many_arguments)]
fn rail(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LaminaInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    engine: Engine,
) {
    let ctx = ui.ctx().clone();
    let (x0, y0, x1, y1) = (12.0, 384.0, 1028.0, 556.0);
    let k = m.k;
    with_brush(ui.painter(), |b| {
        panel(b, m, p, (x0, y0, x1 - x0, y1 - y0), 9.0);
        b.rrect(
            m.r(x0 + 1.0, y0 + 1.0, x1 - x0 - 2.0, 6.0),
            4.0 * k,
            Fill::Solid(with_alpha(p.brass, 0.55)),
        );
        for c in [290.0, 580.0, 870.0] {
            b.segment(
                m.p(c, y0 + 18.0),
                m.p(c, y1 - 14.0),
                k,
                with_alpha(p.brass, 0.6),
                false,
            );
        }
        let section = if engine == Engine::Tine {
            "epiano.engine_tine"
        } else {
            "epiano.engine_reed"
        };
        for (x, key) in [
            (x0 + 18.0, section),
            // The face's own short head: Spanish «Preamplificador» pushed its row down.
            (306.0, "face.lamina.preamp"),
            (596.0, "epiano.tremolo"),
            (886.0, "epiano.output"),
        ] {
            title(b, &ctx, s, m, (x, y0 + 30.0), p.label, Src::Key(key));
        }
    });
    let top = y0 + 36.0;
    let resonator: [&str; 3] = if engine == Engine::Tine {
        ["hard", "tine.decay", "tine.bell"]
    } else {
        ["hard", "reed.decay", "reed.overtones"]
    };
    let small = (20.0, None);
    for (cx, key) in [70.0, 160.0, 248.0].into_iter().zip(resonator) {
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
            (cx, top + 8.0),
            small,
        );
    }
    cell(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "drive",
        // 7 under the deck's top: DRIVE keeps the gap under Preamp that its row's other
        // heads keep over their first words (check_titles).
        (372.0, top + 7.0),
        (28.0, Some(70.0)),
    );
    for (cx, key) in [(458.0, "bass"), (530.0, "treble")] {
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
            (cx, top + 8.0),
            small,
        );
    }
    rocker(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "trem.mode",
        &TREMS,
        (596.0, top + 4.0, 92.0, 90.0),
        false,
        &t("face.lamina.trem_tip"),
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
        "trem.rate",
        (740.0, top + 8.0),
        small,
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
        "trem.depth",
        (822.0, top),
        (28.0, Some(70.0)),
    );
    for (cx, key) in [(922.0, "dynamics"), (990.0, "gain")] {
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
            (cx, top + 8.0),
            small,
        );
    }
}

// ---- the frame's bands, in the keyboard's dress ----------------------------------------------

/// The band's own ••• menu: three round dots on a small key under its name; it opens the
/// editor's ⋯ menu (what the editor shows, the face it wears).
fn menu_key(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    m: &Map,
    p: &LaminaInk,
    hits: &mut Hits,
    (x, y): (f32, f32),
    name: &str,
) {
    let k = m.k;
    let r = m.r(x, y, 26.0, 14.0);
    let id = egui::Id::new(("lamina-tine-menu", name));
    let resp = press(
        ui,
        id,
        r,
        &t("face.lamina.menu"),
        &t("face.lamina.menu_tip"),
    );
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        let lift = if st.hovered { 0.14 } else { 0.06 };
        b.rrect(
            r,
            4.0 * k,
            Fill::V(mix(p.rock, p.white, lift), mix(p.rock, p.black, 0.08)),
        );
        b.rrect_stroke(r, 4.0 * k, k, p.plate_edge);
        for i in 0..3 {
            b.circle(
                m.p(x + 7.0 + i as f32 * 6.0, y + 7.0),
                1.7 * k,
                Fill::Solid(p.dim),
            );
        }
    });
    if resp.clicked() {
        app.inst.popup = crate::views::inst::Popup::More;
        app.inst.popup_from = Some(r);
    }
    hits.note(format!("menu.{name}"), r);
}

/// The macros (four to a page, ‹ › beside the heading when there are more) and the
/// modulation sources as chips with their family's lamp in one row, each a source dragged
/// onto a number.
#[allow(clippy::too_many_arguments)]
fn bands(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LaminaInk,
    face: &mut Face,
    track: TrackId,
    spec: &NativeSpec,
    y: f32,
) {
    use cantus_core::inst::modulation::{self as md, MACRO_KEYS};
    let ctx = ui.ctx().clone();
    let k = m.k;
    let (h, split) = (44.0, 560.0);
    let shown = crate::views::inst::frame::macros_shown(spec);
    let names = crate::views::inst::frame::macro_names(spec, &shown);
    let pages = shown.len().div_ceil(4).max(1);
    face.macro_page = face.macro_page.min(pages - 1);
    let hits = &mut face.hits;
    if !app.inst.macros_closed {
        with_brush(ui.painter(), |b| {
            panel(b, m, p, (12.0, y, split - 18.0, h), 8.0);
            title(
                b,
                &ctx,
                s,
                m,
                (24.0, y + 19.0),
                p.label,
                Src::Key("shell.macros"),
            );
        });
        menu_key(app, ui, m, p, hits, (24.0, y + 25.0), "macros");
        if pages > 1 {
            for (j, word) in ["\u{2039}", "\u{203a}"].into_iter().enumerate() {
                let r = m.r(56.0 + j as f32 * 16.0, y + 24.0, 14.0, 16.0);
                let tip = crate::i18n::tf(
                    "face.lamina.macro_page",
                    &[
                        ("n", &(face.macro_page + 1).to_string()),
                        ("of", &pages.to_string()),
                    ],
                );
                let resp = press(
                    ui,
                    egui::Id::new(("lamina-tine-page", track.0, j)),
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
            let x = 100.0 + i as f32 * step;
            let key: &'static str = MACRO_KEYS[mi];
            let room = step - 52.0;
            let lr = m.r(x + 46.0, y + 8.0, room, 16.0);
            let words = fitted(&ctx, s, m, sans(11.5, p.label, true), Src::Str(label), room);
            with_brush(ui.painter(), |b| {
                words.put(
                    b,
                    s,
                    m,
                    (x + 48.0, y + h * 0.5 - 3.0),
                    room + 2.0,
                    Align2::LEFT_CENTER,
                    Src::Str(label),
                );
            });
            // Its name is the source: drag it onto a number to modulate it with the macro.
            crate::views::inst::frame::drag_source(ui, lr, key);
            let c = m.p(x + 20.0, y + h * 0.5);
            let rect = Rect::from_min_size(m.p(x, y + 5.0), vec2(108.0, 34.0) * k);
            let text = m.r(x + 48.0, y + h * 0.5 + 1.7, room, 14.0);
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
            panel(b, m, p, (x0, y, 1040.0 - 12.0 - x0, h), 8.0);
            title(
                b,
                &ctx,
                s,
                m,
                (x0 + 12.0, y + 19.0),
                p.label,
                Src::Key("shell.modulation"),
            );
        });
        menu_key(app, ui, m, p, hits, (x0 + 12.0, y + 25.0), "mods");
        let tags: Vec<&'static str> = spec
            .kind
            .sources()
            .iter()
            .copied()
            .filter(|t| !t.starts_with("macro") && md::source(t).is_some())
            .collect();
        // Each chip: its lamp, its word from x + 11 at the board's 11 points with the chip's
        // padding (PAD) after it, then its count, 6 points to the next. The board's seven
        // share the row alike; where a word is longer than an equal share holds («RUEDA»),
        // each chip takes what its word needs and the rest of the row is shared out alike.
        const PAD: f32 = 4.0;
        let chips: Vec<(String, usize)> = tags
            .iter()
            .map(|tag| {
                let count = md::connections(spec).filter(|c| c.src == *tag).count();
                (crate::views::inst::frame::source_label(tag), count)
            })
            .collect();
        let needs: Vec<f32> = chips
            .iter()
            .map(|(label, count)| {
                let badge = if *count > 0 { 10.0 } else { 0.0 };
                11.0 + tw(&ctx, s, m, &cond(11.0, p.ink), Src::Str(label)) + PAD + badge + 6.0
            })
            .collect();
        let (cx, right) = (x0 + 110.0, 1040.0 - 18.0);
        let even = (right - cx) / tags.len().max(1) as f32;
        let slack = (right - cx - needs.iter().sum::<f32>()) / tags.len().max(1) as f32;
        let fits = needs.iter().all(|w| *w <= even);
        let yy = y + (h - 20.0) * 0.5;
        let mut x = cx;
        for ((tag, (label, count)), need) in tags.iter().zip(chips).zip(needs) {
            let cw = if fits { even } else { need + slack };
            let r = m.r(x, yy, cw - 6.0, 20.0);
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
                b.rrect(m.r(x + 4.0, yy + 4.0, 2.4, 12.0), k, Fill::Solid(hue));
                let room = cw - 6.0 - 11.0 - PAD - if count > 0 { 10.0 } else { 0.0 };
                let size = [11.0, 10.5, 10.0]
                    .into_iter()
                    .find(|z| tw(&ctx, s, m, &cond(*z, p.ink), Src::Str(&label)) <= room)
                    .unwrap_or(10.0);
                cond(size, p.ink).put(
                    b,
                    s,
                    m,
                    (x + 11.0, yy + 14.0),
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
                        (x + cw - 10.0, yy + 14.0),
                        10.0,
                        Align2::RIGHT_CENTER,
                        Src::Str(&n),
                    );
                }
            });
            crate::views::inst::frame::drag_source(ui, r, tag);
            hits.note(format!("src.{tag}"), r);
            x += cw;
        }
    }
}

/// The docked keyboard as the instrument's: the lacquer slip, the red felt strip over the
/// keys, the keys sounding lit (held, or the newest note the engine plays), its octaves
/// named; click to play (lower on a key is louder), drag across to play a run — as the
/// frame's keyboard.
#[allow(clippy::too_many_arguments)]
fn keyboard(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LaminaInk,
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
        let ground = if p.light {
            p.slip_paper
        } else {
            mix(p.case, p.black, 0.3)
        };
        b.rrect(slip, 5.0 * k, Fill::Solid(ground));
        b.rrect(
            m.r(x0 + 4.0, y + 2.0, x1 - x0 - 8.0, 4.0),
            k,
            Fill::Solid(p.felt),
        );
        for (i, n) in whites.iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(keys.left() + i as f32 * wk + 0.5 * k, keys.top()),
                vec2(wk - k, keys.height()),
            );
            let fill = if lit.contains(n) {
                Fill::V(mix(p.acc, p.white, 0.4), p.acc)
            } else {
                Fill::V(p.key_w, mix(p.key_w, p.black, 0.08))
            };
            b.rrect(r, 2.0 * k, fill);
        }
        for (i, n) in whites.iter().enumerate().skip(1) {
            let left = whites[i - 1];
            if left + 1 != *n {
                let bn = left + 1;
                let bw = wk * 0.6;
                let r = Rect::from_min_size(
                    pos2(keys.left() + i as f32 * wk - wk * 0.3, keys.top()),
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
                if contrast(p.white, ground) >= contrast(p.lit_dark, ground) {
                    p.white
                } else {
                    p.lit_dark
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
        egui::Id::new(("lamina-tine-keys", track.0)),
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

/// The strike the engine reports now, if a key has been struck and the engine runs.
fn strike(tele: &cantus_engine::Telemetry) -> Option<Swing> {
    use cantus_engine::inst::epiano::tel;
    (tele[tel::ALIVE] > 0.5 && tele[tel::KEY] > 0.0).then(|| Swing {
        key: tele[tel::KEY].round().clamp(1.0, 127.0) as u8,
        velocity: tele[tel::VELOCITY],
        lo: tele[tel::SWING_LO].min(tele[tel::SWING_HI]),
        hi: tele[tel::SWING_HI].max(tele[tel::SWING_LO]),
    })
}

/// The tine face in the editor's body `area`: the board whole, keyboard and bands included
/// (the frame draws none of its own under it). The ⋯ menu's Keyboard, Macros and Modulation
/// fold them: the board closes up over what is folded.
pub fn view(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    area: Rect,
) {
    let p = pal();
    let mut face = std::mem::take(&mut app.inst.lamina);
    face.hits = Hits::default();
    let ls = cantus_engine::inst::epiano::settings(spec);
    let tele = app.inst_telemetry();
    // The strike heard: a new key or velocity starts it again; the same strike keeps its
    // widest swing, so the glass holds it as the note rings out and after.
    if let Some(now) = strike(&tele) {
        face.last = match face.last {
            Some(was) if was.key == now.key && was.velocity == now.velocity => {
                if now.amp() > was.amp() {
                    Some(now)
                } else {
                    Some(was)
                }
            }
            _ => Some(now),
        };
    }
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
    let last = face.last;
    {
        let hits = &mut face.hits;
        glass::glass(app, ui, s, &m, &p, hits, track, spec, &ls, last, night);
        glass::dampers(app, ui, s, &m, &p, hits, track, spec, &ls, &tele);
        rail(app, ui, s, &m, &p, hits, track, spec, ls.engine);
    }
    let mut y = 562.0;
    if band_row {
        bands(app, ui, s, &m, &p, &mut face, track, spec, y);
        y += 50.0;
    }
    if keys {
        use cantus_engine::inst::epiano::tel;
        let sounding = (tele[tel::ALIVE] > 0.5 && tele[0] > 0.5 && tele[tel::KEY] > 0.0)
            .then(|| tele[tel::KEY].round() as u8);
        keyboard(app, ui, s, &m, &p, &mut face.hits, track, y, sounding);
    }
    app.inst.lamina = face;
}
