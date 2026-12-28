//! Gravis as **the bass** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces5/gravis-A.png`, «El bajo», its Paper and Night boards and the 808 and
//! Synth boards): a bass amplifier — black Tolex, a deep blue pilot light, a red second
//! voice, chicken-head knobs over printed scales, the string on a dark scope.
//!
//! The engine is the first switch on the Tolex; it re-lays the glass and the plate, while
//! the selectors, Output, the macros and the keyboard never move:
//!
//! - **String** — the whole instrument from above across the window, its length to scale
//!   (body, bridge, both pickups, the pluck, the frets and the nut), the sounding string lit
//!   from the bridge to the finger in the shape the pluck gives it; the pluck (red) and the
//!   pickups (blue) are handles. Under it what the pickups hear: the 24 partials by the
//!   model's own law (`bass_amp_law`), the pluck's and each pickup's notches marked, over
//!   Bridge level, Neck level and Tone; right, the amplifier's plate: Strings, Playing,
//!   Length (the note's decay to scale and Sustain), Output.
//! - **808** — the hit as the voice plays it on a square-root clock with the drop falling
//!   onto the note (its start and its landing are handles) and the knock's share apart;
//!   Tone (the harmonics the Harmonics control adds), Envelope, Pitch.
//! - **Synth** — the filter as set (its handle) and as it stands now, the envelope and the
//!   accent in it, with the wave's harmonics through it; Oscillators, Filter, Accent.
//!
//! Every control is the classic Play view's (the same keys, the same commands): every knob
//! is the kit's cell (drag, wheel, keys, double-click to its default, typing, its menu,
//! learn, modulation dropped on it); a column of pilot lamps is a click that sets its
//! switch, learnt as the classic switch is; the handles drag as the classic displays' did,
//! one undo step a drag. The sounding note, its string and fret come from the engine's
//! report (`inst::bass::tel`); nothing moves unless it does. *Classic* in the ⋯ menu keeps
//! the Play view of cards (`unit_views`: `{"gravis": "classic"}`).

#[path = "bass_amp_glass.rs"]
mod glass;
#[path = "bass_amp_law.rs"]
pub mod law;
#[path = "bass_amp_plates.rs"]
mod plates;

use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{GravisInk, GravisPal, GRAVIS_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State, Style};
use crate::views::fx::board::{self as bd, Map, Words};
use crate::views::fx::{controls, unit_view};
use cantus_core::{NativeSpec, TrackId};
use cantus_dsp::gravis::GravisSettings;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};

/// Gravis in the settings' unit views.
pub const UNIT: &str = "gravis";
/// The view id of the bass face.
pub const NEW: &str = "bass";
/// The window the board was drawn on (its header the instrument shell's 28 points).
pub const WINDOW: (f32, f32) = (1040.0, 680.0);
/// The keyboard the board draws: C1 to C6 (a bass's own five octaves).
pub const KEYS: (u8, u8) = (24, 84);

/// Whether the Play view shows the bass face (not *Classic*, and units wear their faces).
pub fn on() -> bool {
    !unit_view::face::classic(UNIT)
}

/// Where the face drew its parts last frame (tests point at them).
#[derive(Clone, Debug)]
pub struct Hits {
    /// The engine's glass and the keyboard.
    pub glass: Rect,
    pub keyboard: Rect,
    /// Each control drawn: its name (a parameter's key, a lamp's `key=index`, a handle's
    /// `handle.*` or a band's word) and rect.
    pub controls: Vec<(String, Rect)>,
    /// The words the face's wells and captions read (a key and its text).
    pub values: Vec<(String, String)>,
    /// What the pickups hear (String) or the harmonics drawn (808, Synth), dB.
    pub partials: Vec<f32>,
    /// The keys lit on the keyboard.
    pub lit: Vec<u8>,
}

impl Default for Hits {
    fn default() -> Self {
        Hits {
            glass: Rect::NOTHING,
            keyboard: Rect::NOTHING,
            controls: Vec::new(),
            values: Vec::new(),
            partials: Vec::new(),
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

/// The note the String engine sounded: its string (0 the lowest), its fret, its pitch.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Played {
    pub string: usize,
    pub fret: f32,
    pub note: f32,
}

/// A handle being dragged on a glass.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Grab {
    Pluck,
    Pickup(usize),
    Drop,
    Time,
    Filter,
}

/// The 808's hit as its voice plays it, and what it was made for.
#[derive(Clone, Debug)]
pub struct Hit {
    pub made_for: (cantus_dsp::gravis::e808::Settings808, f64),
    pub wave: Vec<(f32, f32)>,
    pub peak: f32,
}

/// What the face keeps between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    /// The last note the String engine sounded: the glass and the comb are drawn for it,
    /// and keep it when it has rung out.
    pub last: Option<Played>,
    /// The macros' page (two to a page).
    pub macro_page: usize,
    /// The handle being dragged, where the pointer took it (from the handle's centre,
    /// screen) and the axis it was dragged on (the 808's top semitone).
    pub grab: Option<Grab>,
    pub grab_at: egui::Vec2,
    pub grab_axis: f32,
    /// The 808's hit, made again only when its settings change.
    pub hit: Option<Hit>,
}

/// The palette for the theme as installed.
fn pal() -> GravisInk {
    GravisPal::pick(&GRAVIS_ROOMS, &crate::kit::tokens::current())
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

/// The mono figures at the board's 600, in Plex Mono SemiBold: what sounds (the string's
/// name, the finger's fret).
fn mono_lit(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_semibold()
}

/// The skin's lettering: tracked capitals, semi-bold, condensed (the board's `head`).
fn head_words(size: f32, color: Color32) -> Words {
    let mut w = Words::new(size, color);
    w.face = Some((Weight::SemiBold, true));
    w.caps = true;
    w.spacing = size * 0.14;
    w
}

/// The chips' condensed capitals.
fn cond(size: f32, color: Color32) -> Words {
    let mut w = Words::new(size, color);
    w.face = Some((Weight::SemiBold, true));
    w.spacing = size * 0.03;
    w
}

/// `text` with its spaces made no-break ones: a number and its unit set whole.
fn nb(text: &str) -> String {
    text.replace(' ', "\u{a0}")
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

/// `words` at their size, or a quarter point smaller at a time (down to nine tenths) where
/// `src` is wider than `room` board points.
fn fitted(ctx: &egui::Context, s: &Style, m: &Map, words: Words, src: Src<'_>, room: f32) -> Words {
    let mut w = words;
    let least = words.size * 0.9;
    while w.size > least && tw(ctx, s, m, &w, src) > room {
        w.size = (w.size - 0.25).max(least);
    }
    w
}

/// A number's minus as the boards write it (U+2212).
fn minus(text: &str) -> String {
    text.replace('-', "\u{2212}")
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

/// Words on the board at baseline `y`, `w` points of room.
#[allow(clippy::too_many_arguments)]
fn put(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    words: Words,
    (x, y): (f32, f32),
    w: f32,
    align: Align2,
    text: &str,
) -> Rect {
    words.put(b, s, m, (x, y), w, align, Src::Str(text))
}

/// A line on the board, `w` board points wide.
fn line(b: &mut Brush, m: &Map, a: (f32, f32), z: (f32, f32), w: f32, color: Color32) {
    b.segment(m.p(a.0, a.1), m.p(z.0, z.1), w * m.k, color, false);
}

/// A filled triangle on the board (or its outline `w` wide when `fill` is none).
fn tri(b: &mut Brush, m: &Map, pts: [(f32, f32); 3], fill: Option<Color32>, edge: (f32, Color32)) {
    let q = pts.map(|(x, y)| m.p(x, y));
    if let Some(c) = fill {
        b.polygon(&q, c);
    }
    if edge.0 > 0.0 {
        b.polyline(&[q[0], q[1], q[2], q[0]], edge.0 * m.k, edge.1);
    }
}

// ---- the case and the plates ----------------------------------------------------------------

/// The pebbled vinyl (Material::Tolex) over `r` (screen), lit from the upper left, `amount`
/// of its strength: it only shades.
fn vinyl(b: &mut Brush, r: Rect, p: &GravisInk, amount: f32) {
    use crate::kit::skin::textures::{self, Tile};
    let a = (0.16 * amount).clamp(0.0, 1.0);
    textures::lay(b, r, Tile::Tolex, p.white, a);
}

/// A colour's luminance, 0 … 1 (sRGB weights on its stored values).
fn lum(c: Color32) -> f32 {
    (0.2126 * c.r() as f32 + 0.7152 * c.g() as f32 + 0.0722 * c.b() as f32) / 255.0
}

/// Black Tolex (Material::Tolex): a ground with one soft sheen from above, pebbled. The board
/// lays its vinyl in overlay, whose strength follows the ground's distance from black or
/// white (faint on the night's near-black, full on Paper's light grey); the kit lays it over,
/// so it is weighed that way and the ground set back by what the grain adds on average (its
/// texels average a mid grey over 65 % of the tile), as overlay keeps the mean.
fn case(b: &mut Brush, area: Rect, m: &Map, p: &GravisInk) {
    let l = lum(p.case);
    let amount = p.case_grain / 0.72 * l.min(1.0 - l) / 0.17;
    let shift = 0.16 * amount * 0.65 * (0.51 - l);
    let back = |c: Color32| {
        if shift > 0.0 {
            mix(c, p.black, (shift / lum(c).max(0.02)).min(1.0))
        } else {
            mix(c, p.white, (-shift / (1.0 - lum(c)).max(0.02)).min(1.0))
        }
    };
    let stops = [
        (0.0, back(p.case_hi)),
        (0.5, back(p.case)),
        (1.0, back(p.case)),
    ];
    b.rect(area, Fill::Stops(&stops));
    vinyl(b, area, p, amount);
    let _ = m;
}

/// The amplifier's faceplate (board rect, radius `r`): its shadow, an anodised face with a
/// bright bevel, the vinyl's grain lighter, a lit top line.
fn plate(b: &mut Brush, m: &Map, p: &GravisInk, (x, y, w, h): (f32, f32, f32, f32), r: f32) {
    let k = m.k;
    let rect = m.r(x, y, w, h);
    b.rrect(
        rect.translate(vec2(0.0, 2.0 * k)),
        r * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    let stops = [
        (0.0, mix(p.plate, p.white, 0.08)),
        (0.3, p.plate),
        (1.0, mix(p.plate, p.black, 0.10)),
    ];
    b.rrect(rect, r * k, Fill::Stops(&stops));
    b.rrect_stroke(rect, r * k, k, p.plate_edge);
    vinyl(
        b,
        rect.shrink((r - 1.0).max(1.0) * k * 0.3),
        p,
        p.plate_grain / 0.72,
    );
    let lit = if p.light { 0.8 } else { 0.18 };
    line(
        b,
        m,
        (x + r, y + 1.0),
        (x + w - r, y + 1.0),
        0.9,
        with_alpha(p.white, lit),
    );
}

/// The plate's engraved rules: a dark line and a lit one beside it.
fn rules(b: &mut Brush, m: &Map, p: &GravisInk, segs: &[(f32, f32, f32, f32)]) {
    let lit = if p.light { 0.8 } else { 0.10 };
    for &(x0, y0, x1, y1) in segs {
        line(b, m, (x0, y0), (x1, y1), 1.0, mix(p.plate, p.black, 0.45));
        let (dx, dy) = if y0 == y1 { (0.0, 1.0) } else { (1.0, 0.0) };
        line(
            b,
            m,
            (x0 + dx, y0 + dy),
            (x1 + dx, y1 + dy),
            0.8,
            with_alpha(p.white, lit),
        );
    }
}

/// A section's name on a plate or the Tolex (the skin's tracked capitals).
#[allow(clippy::too_many_arguments)]
fn head(
    b: &mut Brush,
    ctx: &egui::Context,
    s: &Style,
    m: &Map,
    (x, y): (f32, f32),
    size: f32,
    ink: Color32,
    src: Src<'_>,
) -> f32 {
    let wd = head_words(size, ink);
    let w = tw(ctx, s, m, &wd, src);
    wd.put(b, s, m, (x, y), w + 6.0, Align2::LEFT_CENTER, src);
    w
}

/// The glass (board rect): its shadow, its edge, a dark ground lit from above; at night the
/// light from within — a blue bloom about `bloom` (centre x, y and radius as fractions) and
/// a blue hairline. Returns its inside (screen).
fn glass_frame(
    b: &mut Brush,
    m: &Map,
    p: &GravisInk,
    (x0, y0, x1, y1): (f32, f32, f32, f32),
    bloom: (f32, f32, f32),
    night: f32,
) -> Rect {
    let k = m.k;
    let outer = m.r(x0, y0, x1 - x0, y1 - y0);
    b.rrect(
        outer.translate(vec2(0.0, 2.0 * k)),
        8.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    b.rrect(outer, 8.0 * k, Fill::Solid(p.gl_edge));
    let inner = outer.shrink(2.5 * k);
    b.rrect(inner, 6.0 * k, Fill::V(mix(p.gl, p.white, 0.05), p.gl));
    if night > 0.0 {
        let (cx, cy, r) = bloom;
        let c = pos2(
            inner.left() + inner.width() * cx,
            inner.top() + inner.height() * cy,
        );
        let side = inner.width().max(inner.height()) * r;
        b.radial(
            inner,
            c,
            vec2(side, side),
            &[
                (0.0, with_alpha(p.blue, 0.10 * night)),
                (0.6, with_alpha(p.blue, 0.03 * night)),
                (1.0, with_alpha(p.blue, 0.0)),
            ],
            16,
        );
        b.rrect_stroke(
            outer.shrink(3.0 * k),
            5.5 * k,
            0.8 * k,
            with_alpha(p.blue, 0.22 * night),
        );
    }
    inner
}

/// A chicken-head knob (KnobShape::ChickenHead) as the kit paints it: the track with the
/// value's arc from the default, the default's notch where it is not an end, the printed
/// scale, a spun skirt, the bakelite head with its white line. `v` and `def` are turns,
/// 0 … 1; `tight` leaves out the track and shortens the scale (the macros' band).
#[allow(clippy::too_many_arguments)]
fn knob_paint(
    b: &mut Brush,
    k: f32,
    p: &GravisInk,
    c: Pos2,
    r: f32,
    v: f32,
    def: f32,
    tight: bool,
) {
    use crate::kit::board::{ang, at, round_shadow};
    for i in 0..11 {
        let a = ang(i as f32 / 10.0);
        let long = matches!(i, 0 | 5 | 10);
        let (r0, r1) = if tight {
            (r + 1.2 * k, r + if long { 2.8 } else { 2.2 } * k)
        } else {
            (r + 6.4 * k, r + if long { 9.2 } else { 8.0 } * k)
        };
        let ink = if long {
            p.scale
        } else {
            with_alpha(p.scale, 0.75)
        };
        b.segment(
            at(c, r0, a),
            at(c, r1, a),
            if long { 1.5 } else { 1.0 } * k,
            ink,
            false,
        );
    }
    if !tight {
        b.arc(c, r + 3.6 * k, ang(0.0), ang(1.0), 2.6 * k, p.track, true);
        if def > 0.01 && def < 0.99 {
            let a = ang(def);
            b.segment(
                at(c, r + 5.6 * k, a),
                at(c, r + 10.6 * k, a),
                2.6 * k,
                p.label,
                false,
            );
        }
        if (v - def).abs() > 0.002 {
            b.arc(
                c,
                r + 3.6 * k,
                ang(v.min(def)),
                ang(v.max(def)),
                3.0 * k,
                p.acc,
                true,
            );
        }
    }
    round_shadow(b, c + vec2(0.0, 1.6 * k), r, 3.0 * k, p.black, 0.55);
    b.circle(c, r, Fill::Solid(p.skirt_lo));
    let skirt = [
        (0.0, mix(p.skirt, p.white, 0.35)),
        (0.55, p.skirt),
        (1.0, p.skirt_lo),
    ];
    b.circle(c, r - 1.2 * k, Fill::Stops(&skirt));
    b.circle_stroke(c, r - 0.7 * k, 1.4 * k, p.rim);
    // The head: a blunt pointer, its tail wide.
    let a = ang(v);
    let n = a + std::f32::consts::FRAC_PI_2;
    let (w, tail) = (r * 0.36, r * 0.62);
    let tip = at(c, r - 1.5 * k, a);
    let back = at(c, tail, a + std::f32::consts::PI);
    let side = vec2(n.cos(), n.sin());
    let head = [
        tip,
        c + side * w,
        back + side * (w * 0.72),
        back - side * (w * 0.72),
        c - side * w,
    ];
    let dark = mix(p.headc, p.black, 0.5);
    let mut shadow = head;
    for q in shadow.iter_mut() {
        *q += vec2(0.0, 1.4 * k);
    }
    b.polygon(&shadow, with_alpha(p.black, 0.35));
    // Lit from above: the head's top half a shade lighter.
    b.polygon(&head, mix(p.headc, p.white, 0.09));
    b.polyline(
        &[head[0], head[1], head[2], head[3], head[4], head[0]],
        0.8 * k,
        dark,
    );
    b.segment(
        at(c, r * 0.10, a),
        tip,
        (r * 0.08).max(1.8 * k),
        p.line,
        true,
    );
    b.circle(c, r * 0.10, Fill::Solid(mix(p.headc, p.white, 0.3)));
}

/// A recessed value well (the board's `vwell`): the number in the mono, its unit after it in
/// the dim sans, the pair centred.
fn value_well(b: &mut Brush, s: &Style, m: &Map, p: &GravisInk, r: Rect, text: &str, st: State) {
    let k = m.k;
    b.rrect(r, 3.0 * k, Fill::Solid(p.well));
    let edge = if st.hovered {
        with_alpha(p.acc, 0.7)
    } else {
        p.well_edge
    };
    b.rrect_stroke(r.shrink(0.5 * k), 3.0 * k, k, edge);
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
            pos2(x0 + (nw + uw + 6.0) * k, r.bottom()),
        );
        sans(11.0, p.dim, false).put_in(b, s, m.tk, ur, egui::Align::Min, Src::Str(unit));
    }
    if st.focused {
        focus_ring(b, r, 3.0 * k, s);
    }
}

// ---- controls ------------------------------------------------------------------------------

/// How a number's reading is written: as its parameter reads, the unison's voices, or the
/// detune as the outer voices' cents.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Fmt {
    Param,
    Voices,
    Detune(usize),
}

/// A number's reading, written as `fmt` says.
fn write_value(key: &str, unit: &str, fmt: Fmt, x: f32, b: &mut String) {
    use std::fmt::Write as _;
    match fmt {
        _ if key.starts_with("macro") => {
            let _ = write!(b, "{:.0} %", x * 100.0);
        }
        Fmt::Voices => {
            let n = x.round().max(1.0) as usize;
            let word = if n == 1 {
                t("face.gravis.voice")
            } else {
                t("face.gravis.voices")
            };
            let _ = write!(b, "{n} {word}");
        }
        Fmt::Detune(n) => {
            let ct = cantus_dsp::gravis::synth::outer_cents(n, x as f64);
            let _ = write!(b, "\u{b1}{ct:.0} ct");
        }
        Fmt::Param => crate::views::inst::organ::parts::readout(key, unit, x, b),
    }
    if b.contains('-') {
        *b = minus(b);
    }
}

/// How a number of the face is drawn.
#[derive(Copy, Clone, Debug)]
enum Look {
    /// A knob (centre and radius on screen) with its well under it.
    Knob { c: Pos2, r: f32, well: Rect },
    /// A macro's knob, its value written beside it (no well, no track).
    Macro { c: Pos2, r: f32, text: Rect },
}

/// A number of the instrument at `r` (screen): the kit's cell under it (drag, wheel, keys,
/// double-click to its default, Ctrl+click or its menu to type, its menu's automation,
/// modulation and learn, a source dropped on it), drawn as the board draws it; one undo step
/// per gesture. Its reading is noted for the tests.
#[allow(clippy::too_many_arguments)]
fn number(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &GravisInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    key: &str,
    r: Rect,
    look: Look,
    fmt: Fmt,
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
    let fmt_fn = move |x: f32, b: &mut String| write_value(pkey, unit, fmt, x, b);
    let mut text = String::new();
    fmt_fn(v, &mut text);
    hits.read(key, text);
    let k = m.k;
    let paint = |b: &mut Brush, _rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        let kv = bd::look(l).map_or(0.0, |kl| kl.value);
        let kd = bd::look(l).map_or(0.0, |kl| kl.default);
        let calm = State {
            focused: false,
            ..st
        };
        match look {
            Look::Knob { c, r, well } => {
                knob_paint(b, k, p, c, r, kv, kd, false);
                bd::marks(b, c, r + 6.5 * k, s, st, l);
                value_well(b, s, m, p, well, l.value, calm);
            }
            Look::Macro { c, r, text } => {
                knob_paint(b, k, p, c, r, kv, kd, true);
                bd::marks(b, c, r + 3.0 * k, s, st, l);
                let shown = nb(&minus(l.value));
                mono(12.0, p.ink).put_in(b, s, m.tk, text, egui::Align::Min, Src::Str(&shown));
            }
        }
    };
    fn under(r: Rect, _: &Style) -> Rect {
        let k = r.width() / 76.0;
        Rect::from_min_max(pos2(r.left(), r.bottom() - 20.0 * k), r.max)
    }
    fn macro_value(r: Rect, _: &Style) -> Rect {
        let k = r.height() / 44.0;
        Rect::from_min_size(
            pos2(r.left() + 52.0 * k, r.top() + 22.7 * k),
            vec2(74.0, 16.0) * k,
        )
    }
    let value: fn(Rect, &Style) -> Rect = match look {
        Look::Knob { .. } => under,
        Look::Macro { .. } => macro_value,
    };
    let mut cell = controls::Cell::new(v.clamp(min, max), min..=max, def.clamp(min, max))
        .log(log)
        .name(&name)
        .label(Src::Key(info.label_key))
        .format(&fmt_fn)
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

/// A knob cell as the board's `cell`: its label over it (baseline `top + 8`), the knob of
/// radius `r` centred at `top + 49`, its well under it at `top + 84`, 20 tall and as wide
/// as its reading needs (58 at least). `label` names a face word for the knob where the
/// board's is shorter than the parameter's; `size` is the label's (12.5 for a hero).
#[allow(clippy::too_many_arguments)]
fn cell(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &GravisInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    key: &str,
    (cx, top): (f32, f32),
    r: f32,
    (label, size, fmt): (Option<&str>, f32, Fmt),
) -> f32 {
    let ctx = ui.ctx().clone();
    let Some(info) = spec.kind.param(key) else {
        return 0.0;
    };
    let wd = sans(size, p.label, true);
    let word = fit_word(&ctx, s, m, &wd, label.unwrap_or(info.label_key), 92.0);
    let wd = fitted(&ctx, s, m, wd, Src::Str(&word), 92.0);
    let lw = tw(&ctx, s, m, &wd, Src::Str(&word));
    // What modulates the number rings it 3 points apart past its scale; on a hero knob the
    // rings reach the label's line, so the label stands that much higher (none, none moves).
    // A hero knob's scale reaches 37 points above its centre, 3 from the label's ink: the
    // label stands a point higher, 0.2 em clear of the default tick (the display checker).
    let rings = crate::views::inst::frame::rings_for(spec, key, s).len() as f32;
    let hero = if r >= 26.0 { 1.0 } else { 0.0 };
    let lift = if rings > 0.0 {
        (r + 7.5 + 3.0 * rings - 34.0).max(hero)
    } else {
        hero
    };
    with_brush(ui.painter(), |b| {
        put(
            b,
            s,
            m,
            wd,
            (cx, top + 8.0 - lift),
            96.0,
            Align2::CENTER_CENTER,
            &word,
        );
    });
    let mut text = String::new();
    write_value(key, info.unit, fmt, spec.get(key), &mut text);
    let (num, unit) = bd::split(&text);
    let need = tw(&ctx, s, m, &mono(12.0, p.ink), Src::Str(num))
        + if unit.is_empty() {
            0.0
        } else {
            tw(&ctx, s, m, &sans(11.0, p.dim, false), Src::Str(unit)) + 4.0
        }
        + 18.0;
    let ww = need.max(58.0);
    let cy = top + 49.0;
    let well = m.r(cx - ww * 0.5, top + 84.0, ww, 20.0);
    let c = m.p(cx, cy);
    // The cell: the knob and its well, 76 board points wide (its typing field is the
    // well's row, the bottom 20 points).
    let half = 38.0 * m.k;
    let rect = Rect::from_min_max(
        pos2(c.x - half, c.y - m.s(r) - 6.0 * m.k),
        pos2(c.x + half, well.bottom()),
    );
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
        fmt,
    );
    lw
}

/// A column of pilot lamps (the board's `pilots`): a choice of `words.len()` as an
/// amplifier's channel lamps, one lit in the pilot's blue; each a click that sets `key` to
/// its index, learnt as the classic switch is. `(x, y, w)` on the board, rows 19 tall.
#[allow(clippy::too_many_arguments)]
fn pilots(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &GravisInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    key: &str,
    words: &[&'static str],
    (x, y, w): (f32, f32, f32),
    tip: &str,
) {
    let ctx = ui.ctx().clone();
    let k = m.k;
    let row = 19.0;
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
        let r = m.r(x, y, w, row * words.len() as f32 + 6.0);
        b.rrect(r, 5.0 * k, Fill::Solid(p.seg));
        b.rrect_stroke(r, 5.0 * k, 0.9 * k, p.plate_edge);
    });
    for (i, word_key) in words.iter().enumerate() {
        let on = i == chosen;
        let yy = y + 3.0 + i as f32 * row;
        let seg = m.r(x + 3.0, yy, w - 6.0, row);
        let wd = sans(11.5, if on { p.ink } else { p.dim }, on);
        let room = w - 21.0 - 5.0;
        let word = fit_word(&ctx, s, m, &wd, pilot_word(word_key), room);
        let wd = fitted(&ctx, s, m, wd, Src::Str(&word), room);
        let id = egui::Id::new(("gravis-bass-lamp", track.0, key, i));
        let resp = press(ui, id, seg, &label, &format!("{word} \u{b7} {tip}"));
        let st = State::of(&resp, on);
        with_brush(ui.painter(), |b| {
            if on {
                b.rrect(seg, 3.0 * k, Fill::Solid(p.seg_on));
            } else if st.hovered {
                b.rrect(seg, 3.0 * k, Fill::Solid(mix(p.seg, p.acc, 0.12)));
            }
            lamp(b, m, p, (x + 12.0, yy + row * 0.5), on);
            put(
                b,
                s,
                m,
                wd,
                (x + 21.0, yy + row * 0.5 + 4.2),
                room + 4.0,
                Align2::LEFT_CENTER,
                &word,
            );
            if st.focused {
                focus_ring(b, seg, 3.0 * k, s);
            }
        });
        let learning = crate::controllers::stepped_inst(app, ui, track, spec, key, &resp);
        if resp.clicked() && !learning && !on {
            app.set_inst_value(track, key, i as f32, false);
        }
        hits.note(format!("{key}={i}"), seg);
    }
}

/// The word a lamp prints for a choice's table key: the board's short «Round» for the
/// first string type («Roundwound» fills its lamp's row); every other choice its own word.
fn pilot_word(key: &str) -> &str {
    match key {
        "bass.type.round" => "face.gravis.round",
        other => other,
    }
}

/// A pilot lamp (board centre): lit, a blue jewel with its halo and a highlight; dark, a
/// grey glass.
fn lamp(b: &mut Brush, m: &Map, p: &GravisInk, (cx, cy): (f32, f32), on: bool) {
    let k = m.k;
    let c = m.p(cx, cy);
    let r = 3.4 * k;
    if on {
        b.circle(c, r + 3.0 * k, Fill::Solid(with_alpha(p.acc, 0.28)));
    }
    let fill = if on {
        p.acc
    } else {
        mix(p.seg, p.lamp_off, 0.35)
    };
    b.circle(c, r, Fill::Solid(fill));
    b.circle_stroke(c, r, 0.7 * k, p.lamp_edge);
    if on {
        b.circle(
            c + vec2(-0.3 * r, -0.35 * r),
            r * 0.35,
            Fill::Solid(with_alpha(p.white, 0.9)),
        );
    }
}

/// The engine's three pictures on its switch: a falling sine, a saw, a plucked string.
fn mark(b: &mut Brush, m: &Map, which: usize, (x, y): (f32, f32), ink: Color32) {
    let w = 1.4 * m.k;
    match which {
        0 => {
            let mut pts = [Pos2::ZERO; 25];
            for (i, q) in pts.iter_mut().enumerate() {
                let f = i as f32;
                let yy = y - 6.0 * (-f / 9.0).exp() * (f * 0.95 / (1.0 + f * 0.03)).cos();
                *q = m.p(x - 9.0 + f * 0.75, yy);
            }
            b.polyline(&pts, w, ink);
        }
        1 => {
            let pts = [
                (x - 9.0, y + 5.0),
                (x - 1.0, y - 5.0),
                (x - 1.0, y + 5.0),
                (x + 8.0, y - 5.0),
                (x + 8.0, y + 5.0),
            ]
            .map(|(a, c)| m.p(a, c));
            b.polyline(&pts, w, ink);
        }
        _ => {
            line(b, m, (x - 10.0, y - 4.0), (x - 10.0, y + 6.0), 1.4, ink);
            let pts = [(x - 10.0, y + 2.0), (x - 4.0, y - 5.0), (x + 10.0, y + 2.0)]
                .map(|(a, c)| m.p(a, c));
            b.polyline(&pts, w, ink);
        }
    }
}

/// A row of positions on the Tolex (the board's `switch`): the chosen one lit with its top
/// mark; each a click that sets `key` to its index, learnt as the classic switch is. With
/// `marks` each word has the engine's small picture before it.
#[allow(clippy::too_many_arguments)]
fn switch(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &GravisInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    key: &str,
    words: &[&'static str],
    (x, y, cw): (f32, f32, f32),
    marks: bool,
    tips: &[&str],
) {
    let ctx = ui.ctx().clone();
    let k = m.k;
    let h = 26.0;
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
        let r = m.r(x, y, cw * words.len() as f32, h);
        b.rrect(r, 5.0 * k, Fill::Solid(p.seg));
        b.rrect_stroke(r, 5.0 * k, 0.9 * k, p.plate_edge);
    });
    for (i, word_key) in words.iter().enumerate() {
        let on = i == chosen;
        let sx = x + i as f32 * cw;
        let seg = m.r(sx + 2.0, y + 2.0, cw - 4.0, h - 4.0);
        let off = if marks { 12.0 } else { 0.0 };
        let wd = sans(11.5, if on { p.ink } else { p.dim }, on);
        let room = cw - 10.0 - 2.0 * off;
        let word = fit_word(&ctx, s, m, &wd, pilot_word(word_key), room);
        let wd = fitted(&ctx, s, m, wd, Src::Str(&word), room);
        let tip = tips.get(i).map_or(String::new(), |k| t(k));
        let id = egui::Id::new(("gravis-bass-switch", track.0, key, i));
        let resp = press(ui, id, seg, &label, &format!("{word} \u{b7} {tip}"));
        let st = State::of(&resp, on);
        with_brush(ui.painter(), |b| {
            if on {
                b.rrect(seg, 3.5 * k, Fill::Solid(p.seg_on));
                b.rrect(m.r(sx + 2.0, y + 2.0, cw - 4.0, 2.2), k, Fill::Solid(p.acc));
            } else if st.hovered {
                b.rrect(seg, 3.5 * k, Fill::Solid(mix(p.seg, p.acc, 0.12)));
            }
            let ink = if on { p.ink } else { p.dim };
            if marks {
                mark(b, m, i, (sx + 17.0, y + h * 0.5), ink);
            }
            put(
                b,
                s,
                m,
                wd,
                (sx + cw * 0.5 + off, y + h * 0.5 + 4.3),
                room + 4.0,
                Align2::CENTER_CENTER,
                &word,
            );
            if st.focused {
                focus_ring(b, seg, 3.5 * k, s);
            }
        });
        let learning = crate::controllers::stepped_inst(app, ui, track, spec, key, &resp);
        if resp.clicked() && !learning && !on {
            app.set_inst_value(track, key, i as f32, false);
        }
        hits.note(format!("{key}={i}"), seg);
    }
}

/// The engines, by the `engine` index, and their tips.
const ENGINES: [&str; 3] = ["bass.engine.808", "bass.engine.synth", "bass.engine.string"];
const ENGINE_TIPS: [&str; 3] = [
    "bass.engine.808_tip",
    "bass.engine.synth_tip",
    "bass.engine.string_tip",
];
const MODES: [&str; 3] = ["bass.mode.legato", "bass.mode.mono", "bass.mode.strings"];
const MODE_TIPS: [&str; 3] = [
    "face.gravis.legato_tip",
    "face.gravis.mono_tip",
    "face.gravis.strings_tip",
];

/// What sounds now, as the readout well prints it: `D2 · 73.42 Hz · fret 5` (String), `A1 ·
/// 55.00 Hz` (808), `A1 · 55.00 Hz · accent` (an accented synth note); `None` when nothing
/// does.
fn now_text(gs: &GravisSettings, tele: &cantus_engine::Telemetry, engine: usize) -> Option<String> {
    use cantus_engine::inst::bass::tel;
    if tele[crate::views::inst::TEL_VOICES] <= 0.0 {
        return None;
    }
    let base = format!(
        "{} \u{b7} {:.2} Hz",
        crate::views::inst::bass::note_name(tele[tel::PITCH]),
        tele[tel::F0]
    );
    Some(match engine {
        2 if tele[tel::STRING] >= 0.0 => {
            let fret = tele[tel::FRET].round().max(0.0);
            if fret < 0.5 {
                crate::i18n::tf("face.gravis.now_open", &[("now", &base)])
            } else {
                crate::i18n::tf(
                    "face.gravis.now_fret",
                    &[("now", &base), ("fret", &format!("{fret:.0}"))],
                )
            }
        }
        1 if tele[tel::VELOCITY] >= gs.synth.accent_vel => {
            crate::i18n::tf("face.gravis.now_accent", &[("now", &base)])
        }
        _ => base,
    })
}

/// On the Tolex over the glass: the pilot and the engine (it re-lays the glass and the
/// plate), the voice mode (Strings only for the String engine) and what sounds now.
#[allow(clippy::too_many_arguments)]
fn selectors(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &GravisInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    engine: usize,
    now: Option<&str>,
) {
    let ctx = ui.ctx().clone();
    let k = m.k;
    let y = 35.0;
    with_brush(ui.painter(), |b| {
        b.circle(m.p(24.0, y + 13.0), 7.0 * k, Fill::Solid(p.lamp_edge));
        b.circle(m.p(24.0, y + 13.0), 5.4 * k, Fill::Solid(p.acc));
        b.circle(
            m.p(22.4, y + 11.0),
            1.6 * k,
            Fill::Solid(with_alpha(p.white, 0.85)),
        );
        head(
            b,
            &ctx,
            s,
            m,
            (40.0, y + 17.0),
            11.5,
            p.label,
            Src::Key("face.gravis.engine"),
        );
        head(
            b,
            &ctx,
            s,
            m,
            (392.0, y + 17.0),
            11.5,
            p.label,
            Src::Key("face.gravis.mode"),
        );
    });
    switch(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "engine",
        &ENGINES,
        (104.0, y, 88.0),
        true,
        &ENGINE_TIPS,
    );
    let modes = if engine == 2 { &MODES[..] } else { &MODES[..2] };
    switch(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "mode",
        modes,
        (442.0, y, 78.0),
        false,
        &MODE_TIPS,
    );
    let r = m.r(836.0, y + 2.0, 192.0, 22.0);
    let shown = now.map_or_else(|| t("bass.idle"), str::to_string);
    hits.read("now", shown.clone());
    let resp = ui.interact(
        r,
        egui::Id::new(("gravis-bass-now", track.0)),
        Sense::hover(),
    );
    if resp.hovered() {
        hint::set_text(ui.ctx(), &t("bass.now"), &shown, Caps::NONE);
    }
    with_brush(ui.painter(), |b| {
        b.rrect(r, 3.0 * k, Fill::Solid(p.well));
        b.rrect_stroke(r.shrink(0.5 * k), 3.0 * k, k, p.well_edge);
        let ink = if now.is_some() { p.ink } else { p.dim };
        let words = fitted(&ctx, s, m, mono(12.0, ink), Src::Str(&shown), 180.0);
        put(
            b,
            s,
            m,
            words,
            (932.0, y + 17.4),
            184.0,
            Align2::CENTER_CENTER,
            &nb(&shown),
        );
    });
}

/// The band's own ••• menu under its name: three round dots; it opens the editor's ⋯ menu
/// (what the editor shows, the face it wears).
fn menu_key(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    m: &Map,
    p: &GravisInk,
    hits: &mut Hits,
    (x, y): (f32, f32),
    name: &str,
) {
    let k = m.k;
    let r = m.r(x - 4.0, y - 6.0, 26.0, 12.0);
    let id = egui::Id::new(("gravis-bass-menu", name));
    let resp = press(
        ui,
        id,
        r,
        &t("face.gravis.menu"),
        &t("face.gravis.menu_tip"),
    );
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        let ink = if st.hovered { p.acc_t } else { p.dim };
        for i in 0..3 {
            let c = m.r(x + i as f32 * 6.5, y - 1.7, 3.6, 3.6);
            b.rrect(c, 1.8 * k, Fill::Solid(ink));
        }
        if st.focused {
            crate::kit::focus_ring(b, r, 3.0 * k, &Style::current());
        }
    });
    if resp.clicked() {
        app.inst.popup = crate::views::inst::Popup::More;
        app.inst.popup_from = Some(r);
    }
    hits.note(format!("menu.{name}"), r);
}

/// A modulation source's family colour, as the board draws its chip's bar (darker on
/// Paper).
fn source_hue(p: &GravisInk, tag: &str) -> Color32 {
    use crate::kit::Function;
    match crate::views::inst::source_family(tag) {
        Function::Dynamics => {
            if p.light {
                p.src_env_p
            } else {
                p.src_env
            }
        }
        Function::Mod => {
            if p.light {
                p.src_lfo_p
            } else {
                p.src_lfo
            }
        }
        Function::Output => {
            if p.light {
                p.src_ctl_p
            } else {
                p.src_ctl
            }
        }
        _ => {
            if p.light {
                p.src_cue_p
            } else {
                p.src_cue
            }
        }
    }
}

/// The macros (two to a page, ‹ › beside the heading when there are more) and the
/// modulation sources as chips with their family's colour, each a source dragged onto a
/// number (the board's `bands`, y 561 … 612).
#[allow(clippy::too_many_arguments)]
fn bands(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &GravisInk,
    face: &mut Face,
    track: TrackId,
    spec: &NativeSpec,
    y: f32,
) {
    use cantus_core::inst::modulation::{self as md, MACRO_KEYS};
    let ctx = ui.ctx().clone();
    let k = m.k;
    let h = 51.0;
    let shown = crate::views::inst::frame::macros_shown(spec);
    let names = crate::views::inst::frame::macro_names(spec, &shown);
    let pages = shown.len().div_ceil(2).max(1);
    face.macro_page = face.macro_page.min(pages - 1);
    let on_page: Vec<(usize, &String)> = shown
        .iter()
        .copied()
        .zip(&names)
        .skip(face.macro_page * 2)
        .take(2)
        .collect();
    // The band as wide as its macros' names need (the board: 262 for one, 354 for two).
    let name_w = on_page
        .iter()
        .map(|(_, n)| tw(&ctx, s, m, &sans(11.5, p.label, true), Src::Str(n)))
        .fold(0.0f32, f32::max);
    let n = on_page.len().max(1) as f32;
    let split = if app.inst.macros_closed {
        12.0
    } else {
        (122.0 + (n - 1.0) * 118.0 + 30.0 + name_w.max(60.0) + 26.0).clamp(262.0, 400.0)
    };
    let hits = &mut face.hits;
    if !app.inst.macros_closed {
        with_brush(ui.painter(), |b| {
            plate(b, m, p, (12.0, y, split - 18.0, h), 5.0);
            head(
                b,
                &ctx,
                s,
                m,
                (24.0, y + 21.0),
                11.5,
                p.label,
                Src::Key("shell.macros"),
            );
        });
        menu_key(app, ui, m, p, hits, (24.0, y + 33.0), "macros");
        if pages > 1 {
            for (j, word) in ["\u{2039}", "\u{203a}"].into_iter().enumerate() {
                let r = m.r(56.0 + j as f32 * 16.0, y + 26.0, 14.0, 16.0);
                let tip = crate::i18n::tf(
                    "face.gravis.macro_page",
                    &[
                        ("n", &(face.macro_page + 1).to_string()),
                        ("of", &pages.to_string()),
                    ],
                );
                let resp = press(
                    ui,
                    egui::Id::new(("gravis-bass-page", track.0, j)),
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
        for (i, (mi, label)) in on_page.iter().enumerate() {
            let x = 122.0 + i as f32 * 118.0;
            let key: &'static str = MACRO_KEYS[*mi];
            let room =
                (split - 18.0 - (x + 30.0 - 12.0) - 8.0).min(if on_page.len() > 1 && i == 0 {
                    84.0
                } else {
                    200.0
                });
            let words = fitted(&ctx, s, m, sans(11.5, p.label, true), Src::Str(label), room);
            with_brush(ui.painter(), |b| {
                put(
                    b,
                    s,
                    m,
                    words,
                    (x + 30.0, y + h * 0.5 - 3.0),
                    room + 2.0,
                    Align2::LEFT_CENTER,
                    label,
                );
            });
            // Its name is the source: drag it onto a number to modulate it with the macro.
            let lr = m.r(x + 28.0, y + 10.0, room, 16.0);
            crate::views::inst::frame::drag_source(ui, lr, key);
            let c = m.p(x, y + h * 0.5);
            let rect = m.r(x - 22.0, y + 3.5, 130.0, 44.0);
            // r51:faces5 — on the board's baseline (h/2 + 13), as `Words::put` sets a word.
            let text = bd::on_baseline(m, (x + 30.0, y + h * 0.5 + 13.0), room, 12.0);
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
                    r: m.s(20.0),
                    text,
                },
                Fmt::Param,
            );
        }
    }
    if !app.inst.mods_closed {
        let x0 = split;
        with_brush(ui.painter(), |b| {
            plate(b, m, p, (x0, y, 1040.0 - 12.0 - x0, h), 5.0);
            head(
                b,
                &ctx,
                s,
                m,
                (x0 + 12.0, y + 21.0),
                11.5,
                p.label,
                Src::Key("shell.modulation"),
            );
        });
        menu_key(app, ui, m, p, hits, (x0 + 12.0, y + 33.0), "mods");
        let tags: Vec<&'static str> = spec
            .kind
            .sources()
            .iter()
            .copied()
            .filter(|t| !t.starts_with("macro") && md::source(t).is_some())
            .collect();
        let cx = x0 + 114.0;
        let per = tags.len().max(1);
        let cw = (1040.0 - 18.0 - cx) / per as f32;
        let yy = y + (h - 22.0) * 0.5;
        for (i, tag) in tags.iter().enumerate() {
            let x = cx + i as f32 * cw;
            let r = m.r(x, yy, cw - 6.0, 22.0);
            let label = crate::views::inst::frame::source_label(tag);
            let count = md::connections(spec).filter(|c| c.src == *tag).count();
            let hue = source_hue(p, tag);
            let hovered = ui.rect_contains_pointer(r);
            with_brush(ui.painter(), |b| {
                let ground = if hovered {
                    mix(p.seg, p.acc, 0.14)
                } else {
                    p.seg
                };
                b.rrect(r, 3.0 * k, Fill::Solid(ground));
                b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.plate_edge);
                b.rrect(m.r(x + 4.0, yy + 4.0, 2.6, 14.0), k, Fill::Solid(hue));
                // From the hue bar to 4 points short of the chip's edge (its count's room
                // kept), so a long word («RUEDA» at 200 %) never runs onto the border.
                let room = cw - 23.0 - if count > 0 { 10.0 } else { 0.0 };
                let size = [11.0, 10.5, 10.0, 9.5]
                    .into_iter()
                    .find(|z| tw(&ctx, s, m, &cond(*z, p.ink), Src::Str(&label)) <= room)
                    .unwrap_or(9.5);
                put(
                    b,
                    s,
                    m,
                    cond(size, p.ink),
                    (x + 13.0, yy + 15.0),
                    room + 2.0,
                    Align2::LEFT_CENTER,
                    &label,
                );
                if count > 0 {
                    let n = count.min(9).to_string();
                    put(
                        b,
                        s,
                        m,
                        mono(10.5, p.dim),
                        (x + cw - 10.0, yy + 15.0),
                        10.0,
                        Align2::RIGHT_CENTER,
                        &n,
                    );
                }
            });
            crate::views::inst::frame::drag_source(ui, r, tag);
            hits.note(format!("src.{tag}"), r);
        }
    }
}

/// The key under `pos` on a keyboard of `lo ..= hi` drawn in `rect`: black keys first (they
/// sit on top), the frame's geometry (`views::inst::key_at`) over another range.
fn key_at(rect: Rect, pos: Pos2, (lo, hi): (u8, u8)) -> Option<u8> {
    let black = |n: u8| matches!(n % 12, 1 | 3 | 6 | 8 | 10);
    if !rect.contains(pos) {
        return None;
    }
    let whites: Vec<u8> = (lo..=hi).filter(|n| !black(*n)).collect();
    let w = rect.width() / whites.len() as f32;
    if pos.y < rect.top() + rect.height() * 0.6 {
        let edge = ((pos.x - rect.left()) / w).round();
        let dx = (pos.x - (rect.left() + edge * w)).abs();
        let e = edge as usize;
        if dx < w * 0.3 && e > 0 && e < whites.len() {
            let left = whites[e - 1];
            if left < hi && black(left + 1) {
                return Some(left + 1);
            }
        }
    }
    let wi = (((pos.x - rect.left()) / w) as usize).min(whites.len() - 1);
    Some(whites[wi])
}

/// The docked keyboard as the board draws it (C1 … C6): a dark slip, the keys sounding lit
/// (held, or the note the engine plays), its octaves named; click to play (lower on a key is
/// louder), drag across to play a run — as the frame's keyboard.
#[allow(clippy::too_many_arguments)]
fn keyboard(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &GravisInk,
    hits: &mut Hits,
    track: TrackId,
    y: f32,
    sounding: Option<u8>,
) {
    let k = m.k;
    let (lo, hi) = KEYS;
    let (x0, x1, h) = (12.0, 1028.0, 37.0);
    let slip = m.r(x0, y, x1 - x0, h);
    let keys = m.r(x0 + 4.0, y + 3.0, x1 - x0 - 8.0, h - 6.0);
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
        let ground = mix(p.case, p.black, if p.light { 0.12 } else { 0.35 });
        b.rrect(slip, 5.0 * k, Fill::Solid(ground));
        for (i, n) in whites.iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(keys.left() + i as f32 * wk + 0.5 * k, keys.top()),
                vec2(wk - k, keys.height()),
            );
            let fill = if lit.contains(n) {
                Fill::V(mix(p.lit, p.white, 0.35), p.lit)
            } else {
                Fill::V(p.key_w, mix(p.key_w, p.black, 0.08))
            };
            b.rrect(r, 2.0 * k, fill);
        }
        for (i, n) in whites.iter().enumerate().skip(1) {
            let left = whites[i - 1];
            if left + 1 != *n {
                let bn = left + 1;
                let r = Rect::from_min_size(
                    pos2(keys.left() + i as f32 * wk - wk * 0.3, keys.top()),
                    vec2(wk * 0.6, keys.height() * 0.6),
                );
                let fill = if lit.contains(&bn) {
                    Fill::Solid(p.lit)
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
            let word = crate::controllers::note_name(*n);
            let x = (keys.left() + i as f32 * wk - m.p(0.0, 0.0).x) / k + 4.0;
            put(
                b,
                s,
                m,
                sans(11.0, p.key_label, false),
                (x, y + 3.0 + h - 6.0 - 4.0),
                wk / k,
                Align2::LEFT_CENTER,
                &word,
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
        egui::Id::new(("gravis-bass-keys", track.0)),
        Sense::click_and_drag(),
    );
    let resp = crate::views::hint::said_with(resp, || t("ux.hint.keyboard"));
    let pointer = resp.interact_pointer_pos();
    let down = resp.is_pointer_button_down_on();
    let under = pointer.and_then(|q| key_at(keys, q, KEYS));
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

/// The bass face in the editor's body `area`: the board whole, keyboard and bands included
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
    use cantus_engine::inst::bass::tel;
    let p = pal();
    let mut face = std::mem::take(&mut app.inst.gravis);
    face.hits = Hits::default();
    let gs = cantus_engine::inst::bass::settings(spec);
    let tele = app.inst_telemetry();
    let engine = crate::views::inst::bass::engine_of(spec);
    let sounding = tele[crate::views::inst::TEL_VOICES] > 0.0;
    // The String engine's note: kept when it has rung out, the glass drawn for it.
    if sounding && engine == 2 && tele[tel::ENGINE] == 2.0 && tele[tel::STRING] >= 0.0 {
        face.last = Some(Played {
            string: tele[tel::STRING].round().max(0.0) as usize,
            fret: tele[tel::FRET].max(0.0),
            note: tele[tel::PITCH],
        });
    }
    let keys = crate::views::inst::keyboard_shown(app);
    let band_row = !(app.inst.macros_closed && app.inst.mods_closed);
    let h = WINDOW.1 - if keys { 0.0 } else { 40.0 } - if band_row { 0.0 } else { 55.0 };
    let m = Map::instrument(area, WINDOW.0, h);
    let tokens = crate::kit::tokens::current();
    let night = if tokens.dark {
        crate::kit::skin::boards::night(&tokens)
    } else {
        0.0
    };
    with_brush(ui.painter(), |b| case(b, area, &m, &p));
    let now = now_text(&gs, &tele, engine);
    selectors(
        app,
        ui,
        s,
        &m,
        &p,
        &mut face.hits,
        track,
        spec,
        engine,
        now.as_deref(),
    );
    let live = glass::Live {
        sounding: sounding && tele[tel::ENGINE] as usize == engine,
        tele,
    };
    match engine {
        0 => {
            glass::hit(
                app, ui, s, &m, &p, &mut face, track, spec, &gs, &live, night,
            );
            plates::tone_808(app, ui, s, &m, &p, &mut face.hits, track, spec, &gs, night);
            plates::plate_808(app, ui, s, &m, &p, &mut face.hits, track, spec, &gs);
        }
        1 => {
            glass::filter(
                app, ui, s, &m, &p, &mut face, track, spec, &gs, &live, night,
            );
            plates::oscillators(app, ui, s, &m, &p, &mut face.hits, track, spec, &gs, night);
            plates::plate_synth(app, ui, s, &m, &p, &mut face.hits, track, spec);
        }
        _ => {
            glass::bass(
                app, ui, s, &m, &p, &mut face, track, spec, &gs, &live, night,
            );
            plates::pickups(
                app,
                ui,
                s,
                &m,
                &p,
                &mut face.hits,
                track,
                spec,
                &gs,
                face.last,
                night,
            );
            plates::plate_string(app, ui, s, &m, &p, &mut face.hits, track, spec, &gs);
        }
    }
    let mut y = 561.0;
    if band_row {
        bands(app, ui, s, &m, &p, &mut face, track, spec, y);
        y += 55.0;
    }
    if keys {
        let lit = sounding.then(|| tele[tel::PITCH].round().clamp(0.0, 127.0) as u8);
        keyboard(app, ui, s, &m, &p, &mut face.hits, track, y, lit);
    }
    app.inst.gravis = face;
}
