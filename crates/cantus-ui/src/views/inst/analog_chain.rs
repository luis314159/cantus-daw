//! Calor as **the chain** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces5/calor-A.png`, «Cadena», with its Paper, Night and Spanish boards):
//! one brushed front panel printed as a 70s polysynth's. An orange path runs along the top —
//! VOICE CARDS ▸ FILTER ▸ AMP — turns down the right edge, comes back under the envelope
//! and ends in CHORUS ▸ OUTPUT: the way the sound goes. Three scopes on it ([`glass`]):
//!
//! - the sixteen voice cards, each lit by its amplifier while it sounds, the key it plays,
//!   and its three oscillators' tuning as the engine's card trims make it (the same
//!   function the DSP draws them with, from the seed and the card's re-roll);
//! - the filter's response by the DSP's own law (`va::response`), the cutoff its handle
//!   (drag across for the cutoff, up for the resonance, as the classic display), the newest
//!   voice's cutoff now a ring on it, the bass a four-pole loses measured, the level going
//!   into the filter at its left edge;
//! - the amplifier's envelope by the RC law from its four times, the newest voice's place on
//!   it lit while it sounds.
//!
//! Under them the deck on two rows: Condition and the cards' keys, Cutoff and Resonance the
//! heroes flanking Slope and Circuit, the envelope's four; then the voice, the filter's
//! other four, the chorus and the output. With a state-variable filter the Slope rockers are
//! the morph's middle; with a Sallen-Key (two-pole) they go, as on the classic face.
//!
//! Every control is the classic Play view's (the same keys, the same commands): every knob
//! is the kit's cell (drag, wheel, keys, double-click to its default, typing, its menu,
//! learn, modulation dropped on it), the rockers are clicks learnt as the classic switch is.
//! *Classic* in the ⋯ menu keeps the Play view of cards (`unit_views`: `{"calor":
//! "classic"}`).

#[path = "analog_chain_glass.rs"]
mod glass;

use super::{edit, parts};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{CalorInk, CalorPal, CALOR_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State, Style};
use crate::views::fx::board::{self as bd, Map, Words};
use crate::views::fx::{controls, unit_view};
use cantus_core::{NativeSpec, TrackId};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};

/// Calor in the settings' unit views.
pub const UNIT: &str = "calor";
/// The view id of the chain face.
pub const NEW: &str = "chain";
/// The window the board was drawn on (its header the instrument shell's 28 points).
pub const WINDOW: (f32, f32) = (1040.0, 680.0);

/// Whether the Play view shows the chain (not *Classic*, and units wear their faces).
pub fn on() -> bool {
    !unit_view::face::classic(UNIT)
}

/// Where the face drew its parts last frame (tests point at them).
#[derive(Clone, Debug)]
pub struct Hits {
    /// The three scopes and the keyboard.
    pub cards: Rect,
    pub filter: Rect,
    pub amp: Rect,
    pub keyboard: Rect,
    /// Each control drawn: its name (a parameter's key, a rocker's `key=index`, a key's or a
    /// band's word, `card.<n>`) and rect.
    pub controls: Vec<(String, Rect)>,
    /// The words the face's wells, legends and readouts read (a key and its text).
    pub values: Vec<(String, String)>,
    /// The cards lit (0-based) and the key each plays; the keys lit on the keyboard.
    pub lamps: Vec<(usize, u8)>,
    pub lit: Vec<u8>,
    /// Each card's three bars, in cents (the engine's trims).
    pub bars: Vec<[f32; 3]>,
    /// The newest voice's cutoff ring and its place on the envelope, while one sounds.
    pub live: Option<Pos2>,
    pub env_now: Option<Pos2>,
    /// The handle (the cutoff on the curve) and where the curve ends.
    pub handle: Pos2,
    pub curve_end: Pos2,
}

impl Default for Hits {
    fn default() -> Self {
        Hits {
            cards: Rect::NOTHING,
            filter: Rect::NOTHING,
            amp: Rect::NOTHING,
            keyboard: Rect::NOTHING,
            controls: Vec::new(),
            values: Vec::new(),
            lamps: Vec::new(),
            lit: Vec::new(),
            bars: Vec::new(),
            live: None,
            env_now: None,
            handle: Pos2::ZERO,
            curve_end: Pos2::ZERO,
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

    /// The text the well or readout `key` read.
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

/// What the face keeps between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    /// The macros' page (one to a page: the board's band holds one knob).
    pub macro_page: usize,
}

/// The palette for the theme as installed.
fn pal() -> CalorInk {
    CalorPal::pick(&CALOR_ROOMS, &crate::kit::tokens::current())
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

/// The board's printed capitals: semi-bold, `track` of the size between letters.
fn caps(size: f32, color: Color32, track: f32) -> Words {
    sans(size, color, true).caps(size * track)
}

/// The board's mono figures, at its 500–600.
fn mono(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_strong()
}

/// The board's mono at 600 (the cards' keys, the cutoff's readout): Plex Mono SemiBold.
fn mono_semi(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_semibold()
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

/// `words` at their size, or a quarter point smaller (down to nine tenths) where `src` is
/// wider than `room` board points: a window drawn at a scale between the text's eighths sets
/// the words a little larger than the board.
fn fitted(ctx: &egui::Context, s: &Style, m: &Map, words: Words, src: Src<'_>, room: f32) -> Words {
    fitted_to(ctx, s, m, words, src, room, 0.9)
}

/// [`fitted`], down to `least` of the size.
fn fitted_to(
    ctx: &egui::Context,
    s: &Style,
    m: &Map,
    words: Words,
    src: Src<'_>,
    room: f32,
    least: f32,
) -> Words {
    let mut w = words;
    let least = words.size * least;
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

/// A number in running words with the face's one decimal mark, the point ("−3.8").
fn decimal(v: f32, places: usize) -> String {
    // One decimal mark on the face: the point, as every value box writes it (in Spanish too).
    let s = format!("{v:.places$}");
    minus(&s).into_owned()
}

/// `text` with its spaces made no-break ones: a number and its unit set whole.
fn nb(text: &str) -> String {
    text.replace(' ', "\u{a0}")
}

/// A parameter's value as its well reads it (the classic cells' words).
fn value_text(spec: &NativeSpec, key: &str) -> String {
    let mut b = String::new();
    if let Some(info) = spec.kind.param(key) {
        fmt_of(key).write(spec.get(key), info.unit, &mut b);
    }
    minus(&b).into_owned()
}

/// How the classic Play view writes `key`.
fn fmt_of(key: &str) -> parts::Fmt {
    if key == "voice.stack" {
        parts::Fmt::Whole("")
    } else {
        parts::Fmt::Unit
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

// ---- the panel's parts ---------------------------------------------------------------------

/// A machined cap (KnobShape::Cap, the board's `cap`): the printed ticks (`ticks` of them,
/// none for the macro), the track and the value's arc from the default, the default's notch,
/// a dark knurled skirt with a lit rim, a silver cap and its dark index. `v` and `def` are
/// turns, 0 … 1; `c` and `r` on screen.
#[allow(clippy::too_many_arguments)]
fn knob_paint(
    b: &mut Brush,
    k: f32,
    p: &CalorInk,
    c: Pos2,
    r: f32,
    v: f32,
    def: f32,
    ticks: usize,
) {
    use crate::kit::board::{ang, at, round_shadow};
    if ticks > 1 {
        for i in 0..ticks {
            let a = ang(i as f32 / (ticks - 1) as f32);
            let big = i == 0 || i == ticks - 1;
            b.segment(
                at(c, r + 8.0 * k, a),
                at(c, r + if big { 13.0 } else { 11.0 } * k, a),
                if big { 1.2 } else { 0.9 } * k,
                p.dim,
                false,
            );
        }
    }
    b.arc(c, r + 4.0 * k, ang(0.0), ang(1.0), 3.0 * k, p.track, true);
    if (v - def).abs() > 1e-3 {
        b.arc(
            c,
            r + 4.0 * k,
            ang(v.min(def)),
            ang(v.max(def)),
            3.0 * k,
            p.acc,
            true,
        );
    }
    let a = ang(def);
    b.segment(
        at(c, r + 7.0 * k, a),
        at(c, r + 12.5 * k, a),
        2.4 * k,
        p.label,
        false,
    );
    round_shadow(b, c + vec2(0.0, 1.5 * k), r, 2.5 * k, p.black, 0.55);
    b.circle(
        c,
        r,
        Fill::V(mix(p.skirt, p.white, 0.16), mix(p.skirt, p.black, 0.3)),
    );
    b.circle_stroke(c, r - 0.8 * k, 1.6 * k, p.rim);
    let knurl = mix(p.skirt, p.white, 0.16);
    let n = ((r / k) * 1.5) as usize;
    for i in 0..n.max(12) {
        let a = std::f32::consts::TAU * i as f32 / n.max(12) as f32;
        b.segment(
            at(c, r * 0.74, a),
            at(c, r - 2.2 * k, a),
            0.7 * k,
            knurl,
            false,
        );
    }
    let cr = r * 0.62;
    b.circle(c, cr + 0.8 * k, Fill::Solid(with_alpha(p.black, 0.45)));
    cap_face(b, k, p, c, cr);
    let a = ang(v);
    b.segment(
        at(c, cr * 0.12, a),
        at(c, cr * 0.92, a),
        (r * 0.085).max(1.8 * k),
        p.pointer,
        true,
    );
}

/// A rocker's word when it is not chosen: the dim ink, a shade deeper on a light plate, where
/// the key's lit top would leave it under 4.5 : 1.
fn off_word(p: &CalorInk) -> Color32 {
    if p.light {
        mix(p.dim, p.black, 0.12)
    } else {
        p.dim
    }
}

/// The filter's second row of rockers: its key, the first step's value, the words, the learn
/// words, its title and its hint.
type Second = (
    &'static str,
    f32,
    &'static [&'static str],
    &'static [&'static str],
    &'static str,
    &'static str,
);

/// The silver cap of radius `cr` at `c`: the board's radial light (its centre up and left of
/// the cap's, reaching 1.7 radii), drawn as a shaded disc inside an antialiased edge.
fn cap_face(b: &mut Brush, k: f32, p: &CalorInk, c: Pos2, cr: f32) {
    b.circle(c, cr, Fill::V(mix(p.cap0, p.cap1, 0.5), p.cap2));
    let spot = c + vec2(-0.24 * cr, -0.4 * cr);
    let reach = 1.7 * cr;
    let shade = |q: Pos2| {
        let u = ((q - spot).length() / reach).clamp(0.0, 1.0);
        if u < 0.55 {
            mix(p.cap0, p.cap1, u / 0.55)
        } else {
            mix(p.cap1, p.cap2, (u - 0.55) / 0.45)
        }
    };
    let inner = (cr - 0.7 * k).max(0.0);
    const SEG: usize = 20;
    let rings = [0.0f32, 0.4, 0.75, 1.0];
    let at = |ring: usize, i: usize| {
        let a = std::f32::consts::TAU * (i % SEG) as f32 / SEG as f32;
        c + vec2(a.cos(), a.sin()) * inner * rings[ring]
    };
    for ring in 1..rings.len() {
        for i in 0..SEG {
            let (a, bq) = (at(ring, i), at(ring, i + 1));
            if ring == 1 {
                b.shaded_tri([c, a, bq], [shade(c), shade(a), shade(bq)]);
            } else {
                let (ia, ib) = (at(ring - 1, i), at(ring - 1, i + 1));
                b.shaded_tri([ia, a, bq], [shade(ia), shade(a), shade(bq)]);
                b.shaded_tri([ia, bq, ib], [shade(ia), shade(bq), shade(ib)]);
            }
        }
    }
}

/// A recessed value well (the board's `vwell`): the number in the mono at `size`, its unit
/// after it in the dim sans, the pair centred.
#[allow(clippy::too_many_arguments)]
fn value_well(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CalorInk,
    r: Rect,
    text: &str,
    size: f32,
    st: State,
) {
    let k = m.k;
    b.rrect(r, 3.0 * k, Fill::Solid(p.well));
    let edge = if st.hovered {
        with_alpha(p.acc, 0.7)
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
    let nw = tw(&ctx, s, m, &mono(size, p.ink), Src::Str(num));
    let uw = if unit.is_empty() {
        0.0
    } else {
        tw(&ctx, s, m, &sans(11.0, p.unit_ink, false), Src::Str(unit)) + 4.0
    };
    let x0 = r.center().x - (nw + uw) * 0.5 * k;
    let nr = Rect::from_min_max(
        pos2(x0 - 2.0 * k, r.top()),
        pos2(x0 + (nw + 2.0) * k, r.bottom()),
    );
    mono(size, p.ink).put_in(b, s, m.tk, nr, egui::Align::Center, Src::Str(num));
    if !unit.is_empty() {
        let ur = Rect::from_min_max(
            pos2(x0 + (nw + 4.0) * k, r.top()),
            pos2(x0 + (nw + uw + 6.0) * k, r.bottom()),
        );
        sans(11.0, p.unit_ink, false).put_in(b, s, m.tk, ur, egui::Align::Min, Src::Str(unit));
    }
    if st.focused {
        focus_ring(b, r, 3.0 * k, s);
    }
}

/// A push key with a short throw (the panel's `key`): its shadow, its face, its word in light
/// capitals. `r` on screen.
fn key_paint(b: &mut Brush, s: &Style, m: &Map, p: &CalorInk, r: Rect, word: &str, st: State) {
    let k = m.k;
    b.rrect(
        r.translate(vec2(0.0, 1.5 * k)),
        4.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    let lift = if st.hovered { 0.06 } else { 0.0 };
    b.rrect(
        r,
        4.0 * k,
        Fill::V(
            mix(p.key, p.white, 0.12 + lift),
            mix(mix(p.key, p.black, 0.15), p.white, lift),
        ),
    );
    b.rrect_stroke(r, 4.0 * k, 0.8 * k, p.edge);
    caps(11.5, p.label, 0.06).put_in(b, s, m.tk, r, egui::Align::Center, Src::Str(word));
    if st.focused {
        focus_ring(b, r, 4.0 * k, s);
    }
}

// ---- controls ------------------------------------------------------------------------------

/// How a number of the face is drawn.
#[derive(Copy, Clone, Debug)]
enum Look {
    /// A knob (centre and radius on screen, its ticks) with its well under it, the well's
    /// mono at `size`.
    Knob {
        c: Pos2,
        r: f32,
        well: Rect,
        size: f32,
        ticks: usize,
    },
    /// A macro's knob, its value written beside it (no well).
    Macro { c: Pos2, r: f32, text: Rect },
}

/// The typing field of a small knob's cell (76 board points wide): its well's row, the
/// bottom 20 points.
fn under_small(r: Rect, _: &Style) -> Rect {
    let k = r.width() / 76.0;
    Rect::from_min_max(pos2(r.left(), r.bottom() - 20.0 * k), r.max)
}

/// A hero's (96 board points wide): its well's 22 points.
fn under_hero(r: Rect, _: &Style) -> Rect {
    let k = r.width() / 96.0;
    Rect::from_min_max(pos2(r.left(), r.bottom() - 22.0 * k), r.max)
}

/// A macro's (120 × 44 board points): its value beside the knob.
fn macro_value(r: Rect, _: &Style) -> Rect {
    let k = r.height() / 44.0;
    Rect::from_min_size(
        pos2(r.left() + 52.0 * k, r.top() + 27.0 * k),
        vec2(66.0, 16.0) * k,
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
    p: &CalorInk,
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
    let form = fmt_of(pkey);
    let fmt = move |x: f32, b: &mut String| {
        if pkey.starts_with("macro") {
            use std::fmt::Write as _;
            let _ = write!(b, "{:.0} %", x * 100.0);
            return;
        }
        form.write(x, unit, b);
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
        let _ = rect;
        match look {
            Look::Knob {
                c,
                r,
                well,
                size,
                ticks,
            } => {
                knob_paint(b, k, p, c, r, kv, kd, ticks);
                bd::marks(b, c, r + 8.5 * k, s, st, l);
                value_well(b, s, m, p, well, l.value, size, calm);
            }
            Look::Macro { c, r, text } => {
                knob_paint(b, k, p, c, r, kv, kd, 0);
                bd::marks(b, c, r + 6.5 * k, s, st, l);
                let shown = nb(&minus(l.value));
                mono(12.0, p.ink).put_in(b, s, m.tk, text, egui::Align::Min, Src::Str(&shown));
            }
        }
    };
    let value: fn(Rect, &Style) -> Rect = match look {
        Look::Knob { size, .. } if size > 12.5 => under_hero,
        Look::Knob { .. } => under_small,
        Look::Macro { .. } => macro_value,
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

/// A label printed over a knob: semi-bold capitals at `size`, `track` apart, centred on
/// `cx` with its baseline at `y`, shrunk a hair where it is wider than `room`.
#[allow(clippy::too_many_arguments)]
fn label(
    b: &mut Brush,
    ctx: &egui::Context,
    s: &Style,
    m: &Map,
    p: &CalorInk,
    (cx, y): (f32, f32),
    (size, track, room): (f32, f32, f32),
    word: &str,
) {
    let wd = fitted(ctx, s, m, caps(size, p.label, track), Src::Str(word), room);
    wd.put(
        b,
        s,
        m,
        (cx, y),
        room + 8.0,
        Align2::CENTER_CENTER,
        Src::Str(word),
    );
}

/// A knob cell as the board's `cell`: its printed name over it (baseline `top`), the knob of
/// radius 20 and its well under it, the well as wide as its words (56 at least).
#[allow(clippy::too_many_arguments)]
fn cell(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CalorInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    (key, word): (&str, &str),
    (cx, top): (f32, f32),
) {
    let ctx = ui.ctx().clone();
    let name = t(word);
    with_brush(ui.painter(), |b| {
        label(b, &ctx, s, m, p, (cx, top), (11.5, 0.06, 92.0), &name);
    });
    let r = 20.0;
    let cy = top + 14.0 + r + 4.0;
    let text = value_text(spec, key);
    let (num, unit) = bd::split(&text);
    let vw = tw(&ctx, s, m, &mono(12.0, p.ink), Src::Str(num));
    let uw = if unit.is_empty() {
        0.0
    } else {
        tw(&ctx, s, m, &sans(11.0, p.unit_ink, false), Src::Str(unit)) + 4.0
    };
    let w = (vw + uw + 18.0).clamp(56.0, 74.0);
    let well = m.r(cx - w * 0.5, cy + r + 12.0, w, 20.0);
    let c = m.p(cx, cy);
    let rect = Rect::from_min_max(m.p(cx - 38.0, cy - r - 8.0), m.p(cx + 38.0, cy + r + 32.0));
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
            size: 12.0,
            ticks: 11,
        },
    );
}

/// A hero (Cutoff, Resonance): its name at 12.5 over it, the knob of radius 38, its value in
/// a 92-point well at 13.5.
#[allow(clippy::too_many_arguments)]
fn hero(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CalorInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    (key, word): (&str, &str),
    cx: f32,
) {
    let ctx = ui.ctx().clone();
    let name = t(word);
    with_brush(ui.painter(), |b| {
        // A point over the board's 294: the default tick (its top 12.5 over the knob's edge)
        // keeps 0.2 em from the label's ink at every zoom.
        label(b, &ctx, s, m, p, (cx, 293.0), (12.5, 0.08, 120.0), &name);
    });
    let (cy, r) = (347.0, 38.0);
    let well = m.r(cx - 46.0, 395.0, 92.0, 22.0);
    let rect = Rect::from_min_max(m.p(cx - 48.0, cy - r - 8.0), m.p(cx + 48.0, 417.0));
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
            c: m.p(cx, cy),
            r: m.s(r),
            well,
            size: 13.5,
            ticks: 11,
        },
    );
}

/// How a switch's rockers sit in their recess (board points).
#[derive(Copy, Clone, Debug)]
enum Lay {
    /// One row `h` tall across `w` (the board's `rocker`): each key 4 points shorter.
    Across { x: f32, y: f32, w: f32, h: f32 },
    /// `per` to a row, each row `h` tall (the board's `rocker_col`).
    Grid {
        x: f32,
        y: f32,
        w: f32,
        per: usize,
        h: f32,
    },
}

/// A switch's rockers: each a click that sets `key` to `first` + its index, learnt as the
/// classic switch is (`learn`: the classic switch's words); the chosen one pressed with its
/// orange lamp line. `words` are the face's keys for the rockers' words.
#[allow(clippy::too_many_arguments)]
fn rockers(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CalorInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    (key, first): (&str, f32),
    (words, learn): (&[&'static str], &'static [&'static str]),
    lay: Lay,
    size: f32,
    tip: &str,
) {
    let ctx = ui.ctx().clone();
    let k = m.k;
    let n = words.len();
    let chosen = (spec.get(key).round() - first).max(0.0) as usize;
    let name = spec
        .kind
        .param(key)
        .map_or(String::new(), |i| t(i.label_key));
    app.controllers.inst_words.note(spec.kind, key, || {
        let srcs: Vec<Src<'static>> = learn.iter().map(|w| Src::Key(w)).collect();
        crate::controllers_words::srcs(&srcs)
    });
    let recess = match lay {
        Lay::Across { x, y, w, h } => (x, y, w, h),
        Lay::Grid { x, y, w, per, h } => (x, y, w, n.div_ceil(per) as f32 * h + 4.0),
    };
    with_brush(ui.painter(), |b| {
        let r = m.r(recess.0, recess.1, recess.2, recess.3);
        let deep = if p.light { 0.12 } else { 0.35 };
        b.rrect(r, 4.0 * k, Fill::Solid(mix(p.panel, p.black, deep)));
        b.rrect_stroke(r, 4.0 * k, 0.8 * k, p.edge);
    });
    for (i, word_key) in words.iter().enumerate() {
        let on = i == chosen;
        // The key (board rect), its lamp's top and the word's baseline.
        let (kr, lamp_y, base) = match lay {
            Lay::Across { x, y, w, h } => {
                let cw = (w - 4.0) / n as f32;
                let kx = x + 2.0 + i as f32 * cw;
                (
                    (kx + 1.0, y + 2.0, cw - 2.0, h - 4.0),
                    y + 4.0,
                    y + h * 0.5 + size * 0.38 + if on { 1.0 } else { 0.0 },
                )
            }
            Lay::Grid { x, y, w, per, h } => {
                let cw = (w - 4.0) / per as f32;
                let kx = x + 2.0 + (i % per) as f32 * cw;
                let ky = y + 2.0 + (i / per) as f32 * h;
                (
                    (kx + 1.0, ky + 1.0, cw - 2.0, h - 2.0),
                    ky + 3.0,
                    ky + h * 0.5 + 4.8,
                )
            }
        };
        let seg = m.r(kr.0, kr.1, kr.2, kr.3);
        let word = t(word_key);
        let wd = fitted(
            &ctx,
            s,
            m,
            sans(size, if on { p.ink } else { off_word(p) }, on),
            Src::Str(&word),
            kr.2 - 8.0,
        );
        let id = egui::Id::new(("calor-chain-rocker", track.0, key, i));
        let resp = press(ui, id, seg, &name, &format!("{word} \u{b7} {tip}"));
        let st = State::of(&resp, on);
        with_brush(ui.painter(), |b| {
            let g = if on { p.key_on } else { p.key };
            let lift = if st.hovered && !on { 0.06 } else { 0.0 };
            b.rrect(
                seg,
                3.0 * k,
                Fill::V(
                    mix(g, p.white, 0.10 + lift),
                    mix(mix(g, p.black, 0.18), p.white, lift),
                ),
            );
            if on {
                b.rrect(
                    m.r(kr.0 + 4.0, lamp_y, kr.2 - 8.0, 2.2),
                    k,
                    Fill::Solid(p.acc),
                );
            }
            wd.put(
                b,
                s,
                m,
                (kr.0 + kr.2 * 0.5, base),
                kr.2 - 2.0,
                Align2::CENTER_CENTER,
                Src::Str(&word),
            );
            if st.focused {
                focus_ring(b, seg, 3.0 * k, s);
            }
        });
        let learning = crate::controllers::stepped_inst(app, ui, track, spec, key, &resp);
        if resp.clicked() && !learning && !on {
            app.set_inst_value(track, key, first + i as f32, false);
        }
        hits.note(format!("{key}={i}"), seg);
    }
}

/// A push key at board rect `(x, y, w, h)` with its word and hint (as shown); whether it was
/// clicked.
#[allow(clippy::too_many_arguments)]
fn push(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CalorInk,
    hits: &mut Hits,
    name: &str,
    (x, y, w, h): (f32, f32, f32, f32),
    (shown, tip): (&str, &str),
) -> bool {
    let r = m.r(x, y, w, h);
    let resp = press(ui, egui::Id::new(("calor-chain-key", name)), r, shown, tip);
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| key_paint(b, s, m, p, r, shown, st));
    hits.note(name, r);
    resp.clicked()
}

// ---- the deck ------------------------------------------------------------------------------

/// The deck's two rows' label baselines (the board's `R1`, `R2`).
const R1: f32 = 296.0;
const R2: f32 = 434.0;

/// The filter's five models, the slopes, the morph's middle, the circuits, the chorus and the
/// qualities, as the face words them (the classic switch's words are `edit`'s).
const MODELS: [&str; 5] = [
    "face.calor.model.ladder",
    "face.calor.model.cascade",
    "face.calor.model.diode",
    "face.calor.model.svf",
    "face.calor.model.sk",
];
const MIDS: [&str; 2] = ["face.calor.mid.notch", "face.calor.mid.band"];
const CHORUS: [&str; 4] = [
    "face.calor.chorus.off",
    "calor.chorus.one",
    "calor.chorus.two",
    "calor.chorus.both",
];
const QUALITIES: [&str; 3] = [
    "face.calor.quality.draft",
    "face.calor.quality.good",
    "face.calor.quality.best",
];

/// The cards' side: the Condition, its stop and seed, the cards' keys; under them the voice.
#[allow(clippy::too_many_arguments)]
fn deck_voices(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CalorInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
) {
    let ctx = ui.ctx().clone();
    cell(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        ("analog.condition", "face.calor.condition"),
        (58.0, R1 - 1.0),
    );
    let stop = t(super::cards::stop_key(spec));
    let seed = crate::i18n::tf(
        "face.calor.seed",
        &[("n", &format!("{:.0}", spec.get("analog.seed")))],
    );
    with_brush(ui.painter(), |b| {
        // Whole in every stop («Asentado», «Calibrado»): up to 4 points from the keys, and
        // never under the seed's size below it. The longest English ones («Calibrated»,
        // «Weathered») are wider than that at any size: they go in the panel's condensed
        // letters.
        let full = sans(14.0, p.legend, true);
        let mut wd = fitted_to(&ctx, s, m, full, Src::Str(&stop), 57.0, 12.0 / 14.0);
        if tw(&ctx, s, m, &wd, Src::Str(&stop)) > 57.0 {
            let mut narrow = full;
            narrow.face = Some((Weight::SemiBold, true));
            wd = fitted_to(&ctx, s, m, narrow, Src::Str(&stop), 57.0, 11.5 / 14.0);
        }
        wd.put(
            b,
            s,
            m,
            (104.0, 318.0),
            59.0,
            Align2::LEFT_CENTER,
            Src::Str(&stop),
        );
        let wd = fitted(&ctx, s, m, sans(12.0, p.dim, false), Src::Str(&seed), 54.0);
        wd.put(
            b,
            s,
            m,
            (104.0, 336.0),
            56.0,
            Align2::LEFT_CENTER,
            Src::Str(&seed),
        );
    });
    hits.read("stop", stop);
    hits.read("seed", seed);
    // With a card chosen (a click on it), its own two keys; else the whole set's.
    let selected = app.inst.analog.selected_card;
    let card = |key: &str, c: usize| crate::i18n::tf(key, &[("n", &(c + 1).to_string())]);
    if let Some(c) = selected {
        if push(
            ui,
            s,
            m,
            p,
            hits,
            "reroll_card",
            (166.0, 302.0, 118.0, 24.0),
            (
                &card("face.calor.reroll_card", c),
                &t("calor.reroll_card_tip"),
            ),
        ) {
            super::cards::reroll(app, track, spec, c);
        }
        let key = cantus_core::inst::analog::CARD_ROLL_KEYS[c];
        if spec.is_stored(key)
            && push(
                ui,
                s,
                m,
                p,
                hits,
                "restore_card",
                (166.0, 334.0, 118.0, 24.0),
                (
                    &card("face.calor.restore_card", c),
                    &t("calor.restore_card_tip"),
                ),
            )
        {
            app.exec(cantus_core::Command::ClearInstrumentValue {
                track,
                key: key.into(),
            });
        }
    } else {
        if push(
            ui,
            s,
            m,
            p,
            hits,
            "reroll_all",
            (166.0, 302.0, 118.0, 24.0),
            (&t("calor.reroll_all"), &t("calor.reroll_all_tip")),
        ) {
            let seed = spec.get("analog.seed");
            app.set_inst_value(track, "analog.seed", (seed + 1.0) % 65_536.0, false);
        }
        if push(
            ui,
            s,
            m,
            p,
            hits,
            "calibrate",
            (166.0, 334.0, 118.0, 24.0),
            (&t("calor.calibrate"), &t("calor.calibrate_tip")),
        ) {
            app.set_inst_value(track, "analog.condition", 0.0, false);
        }
    }
    for (cx, key, word) in [
        (58.0, "glide.time", "face.calor.glide"),
        (144.0, "voice.stack", "face.calor.unison"),
        (230.0, "voice.stack_detune", "face.calor.detune"),
    ] {
        cell(app, ui, s, m, p, hits, track, spec, (key, word), (cx, R2));
    }
}

/// The filter's side: the model on the legend line, the heroes flanking Slope (or the morph's
/// middle) and Circuit, and its four other knobs under them.
#[allow(clippy::too_many_arguments)]
fn deck_filter(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CalorInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
) {
    let ctx = ui.ctx().clone();
    rockers(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        ("vcf.model", 0.0),
        (&MODELS, &edit::MODELS),
        Lay::Across {
            x: 358.0,
            y: 41.0,
            w: 322.0,
            h: 22.0,
        },
        11.0,
        &t("face.calor.model_tip"),
    );
    hero(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        ("vcf.cutoff", "face.calor.cutoff"),
        344.0,
    );
    hero(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        ("vcf.reso", "face.calor.resonance"),
        628.0,
    );
    let model = cantus_dsp::va::Model::from_index(spec.get("vcf.model"));
    // The slope (a four-pole's), the morph's middle (a state-variable's) or nothing (a
    // Sallen-Key is two-pole): then Circuit takes the middle.
    let second: Option<Second> = if model.four_pole() {
        Some((
            "vcf.slope",
            1.0,
            &edit::SLOPES,
            &edit::SLOPES,
            "face.calor.slope",
            "face.calor.slope_tip",
        ))
    } else if model == cantus_dsp::va::Model::Svf {
        Some((
            "vcf.mid",
            0.0,
            &MIDS,
            &edit::MID,
            "face.calor.mid",
            "face.calor.mid_tip",
        ))
    } else {
        None
    };
    let circuit_y = if second.is_some() { 371.0 } else { 342.0 };
    with_brush(ui.painter(), |b| {
        if let Some((_, _, _, _, word, _)) = second {
            label(
                b,
                &ctx,
                s,
                m,
                p,
                (486.0, 312.0),
                (11.5, 0.06, 160.0),
                &t(word),
            );
        }
        label(
            b,
            &ctx,
            s,
            m,
            p,
            (486.0, circuit_y),
            (11.5, 0.06, 160.0),
            &t("face.calor.circuit"),
        );
    });
    if let Some((key, first, words, learn, _, tip)) = second {
        rockers(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            spec,
            (key, first),
            (words, learn),
            Lay::Across {
                x: 400.0,
                y: 320.0,
                w: 172.0,
                h: 24.0,
            },
            11.0,
            &t(tip),
        );
    }
    rockers(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        ("vcf.rev", 0.0),
        (&edit::VCF_REV, &edit::VCF_REV),
        Lay::Across {
            x: 400.0,
            y: circuit_y + 8.0,
            w: 172.0,
            h: 24.0,
        },
        11.5,
        &t("face.calor.circuit_tip"),
    );
    for (cx, key, word) in [
        (331.0, "vcf.env", "face.calor.env"),
        (434.0, "vcf.drive", "face.calor.drive"),
        (537.0, "vcf.bass_comp", "face.calor.bass_comp"),
        (640.0, "vcf.key", "face.calor.key"),
    ] {
        cell(app, ui, s, m, p, hits, track, spec, (key, word), (cx, R2));
    }
}

/// The amplifier's side: its four times; under them the chorus and the output, the path's
/// end.
#[allow(clippy::too_many_arguments)]
fn deck_right(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CalorInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    tele: &cantus_engine::Telemetry,
) {
    let ctx = ui.ctx().clone();
    for (cx, key, word) in [
        (743.0, "env2.a", "face.calor.attack"),
        (822.0, "env2.d", "face.calor.decay"),
        (901.0, "env2.s", "face.calor.sustain"),
        (980.0, "env2.r", "face.calor.release"),
    ] {
        cell(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            spec,
            (key, word),
            (cx, R1 - 1.0),
        );
    }
    rockers(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        ("chorus.mode", 0.0),
        (&CHORUS, &edit::CHORUS),
        Lay::Grid {
            x: 704.0,
            y: 432.0,
            w: 84.0,
            per: 2,
            h: 28.0,
        },
        11.5,
        &t("face.calor.chorus_tip"),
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
        ("chorus.mix", "face.calor.mix"),
        (826.0, R2),
    );
    rockers(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        ("quality", 0.0),
        (&QUALITIES, &edit::QUALITIES),
        Lay::Grid {
            x: 874.0,
            y: 439.0,
            w: 80.0,
            per: 1,
            h: 18.0,
        },
        11.5,
        &t("calor.quality_tip"),
    );
    // The CPU the voices cost, as the engine measures it.
    let ns = tele[super::tel::CPU_NS];
    let line = if ns > 0.0 {
        // One decimal: the line keeps clear of Gain's value box (two read «2.21 %»).
        format!("{} % \u{b7} {:.0} ns", decimal(ns * 48_000.0 / 1e7, 1), ns)
    } else {
        "\u{2014}".to_string()
    };
    with_brush(ui.painter(), |b| {
        // Quality's name on Mix's line, the same gap under OUTPUT as Mix's under CHORUS; its
        // keys and the CPU lines follow it down.
        let q = t("face.calor.quality");
        let wd = fitted(&ctx, s, m, caps(11.0, p.dim, 0.06), Src::Str(&q), 80.0);
        wd.put(
            b,
            s,
            m,
            (874.0, 434.0),
            82.0,
            Align2::LEFT_CENTER,
            Src::Str(&q),
        );
        let cpu = t("calor.cpu_per_voice");
        let wd = fitted(&ctx, s, m, sans(11.0, p.dim, false), Src::Str(&cpu), 84.0);
        wd.put(
            b,
            s,
            m,
            (874.0, 510.0),
            86.0,
            Align2::LEFT_CENTER,
            Src::Str(&cpu),
        );
        let wd = fitted(&ctx, s, m, sans(11.0, p.dim, false), Src::Str(&line), 84.0);
        wd.put(
            b,
            s,
            m,
            (874.0, 523.0),
            86.0,
            Align2::LEFT_CENTER,
            Src::Str(&line),
        );
    });
    hits.read("cpu", line);
    cell(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        ("gain", "face.calor.gain"),
        (988.0, R2),
    );
}

// ---- the frame's bands, on the panel's case ------------------------------------------------

/// A band's own ••• menu: three round dots on a small key under its name; it opens the
/// editor's ⋯ menu (what the editor shows, the face it wears).
fn menu_key(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    m: &Map,
    p: &CalorInk,
    hits: &mut Hits,
    (x, y): (f32, f32),
    name: &str,
) {
    let k = m.k;
    let r = m.r(x - 3.0, y - 6.0, 24.0, 12.0);
    let id = egui::Id::new(("calor-chain-menu", name));
    let resp = press(ui, id, r, &t("face.calor.menu"), &t("face.calor.menu_tip"));
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        if st.hovered {
            b.rrect(r, 3.0 * k, Fill::Solid(with_alpha(p.acc, 0.18)));
        }
        for i in 0..3 {
            b.circle(
                m.p(x + 2.0 + i as f32 * 6.0, y),
                1.8 * k,
                Fill::Solid(if st.hovered { p.label } else { p.dim }),
            );
        }
    });
    if resp.clicked() {
        app.inst.popup = crate::views::inst::Popup::More;
        app.inst.popup_from = Some(r);
    }
    hits.note(format!("menu.{name}"), r);
}

/// A band's plate (board x0 … x1 from y 534, 56 tall): its shadow, its face, its edge.
fn band_plate(b: &mut Brush, m: &Map, p: &CalorInk, x0: f32, x1: f32) {
    let k = m.k;
    let r = m.r(x0, 534.0, x1 - x0, 56.0);
    b.rrect(
        r.translate(vec2(0.0, 1.5 * k)),
        5.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    b.rrect(r, 5.0 * k, Fill::V(mix(p.band, p.white, 0.05), p.band));
    b.rrect_stroke(r, 5.0 * k, 0.8 * k, p.edge);
}

/// The board's colour of a modulation source's family (Paper's a shade deeper).
fn source_hue(p: &CalorInk, tag: &str) -> Color32 {
    use crate::kit::Function;
    let c = match crate::views::inst::frame::source_family(tag) {
        Function::Dynamics => p.src_env,
        Function::Mod => p.src_lfo,
        Function::Space => p.src_mpe,
        Function::Output => p.src_ctl,
        _ => p.src_vel,
    };
    if p.light {
        mix(c, p.black, 0.45)
    } else {
        c
    }
}

/// The macros (one to a page, ‹ › by the dots when there are more) and the modulation
/// sources as chips with their family's lamp on two rows, each a source dragged onto a
/// number.
#[allow(clippy::too_many_arguments)]
fn bands(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CalorInk,
    face: &mut Face,
    track: TrackId,
    spec: &NativeSpec,
) {
    use cantus_core::inst::modulation::{self as md, MACRO_KEYS};
    let ctx = ui.ctx().clone();
    let k = m.k;
    let shown = crate::views::inst::frame::macros_shown(spec);
    let names = crate::views::inst::frame::macro_names(spec, &shown);
    let pages = shown.len().max(1);
    face.macro_page = face.macro_page.min(pages - 1);
    let hits = &mut face.hits;
    let title = |b: &mut Brush, x: f32, key: &str| {
        let mut wd = sans(12.5, p.label, true);
        wd.spacing = 12.5 * 0.04;
        wd.put(
            b,
            s,
            m,
            (x, 554.0),
            96.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
    };
    if !app.inst.macros_closed {
        with_brush(ui.painter(), |b| {
            band_plate(b, m, p, 8.0, 200.0);
            title(b, 20.0, "shell.macros");
        });
        menu_key(app, ui, m, p, hits, (20.0, 572.0), "macros");
        if pages > 1 {
            for (j, word) in ["\u{2039}", "\u{203a}"].into_iter().enumerate() {
                let r = m.r(42.0 + j as f32 * 15.0, 565.0, 13.0, 15.0);
                let tip = crate::i18n::tf(
                    "face.calor.macro_page",
                    &[
                        ("n", &(face.macro_page + 1).to_string()),
                        ("of", &pages.to_string()),
                    ],
                );
                let resp = press(
                    ui,
                    egui::Id::new(("calor-chain-page", track.0, j)),
                    r,
                    &t("shell.macros"),
                    &tip,
                );
                let st = State::of(&resp, false);
                with_brush(ui.painter(), |b| {
                    let c = if st.hovered { p.legend } else { p.dim };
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
        if let (Some(&mi), Some(name)) = (shown.get(face.macro_page), names.get(face.macro_page)) {
            let key: &'static str = MACRO_KEYS[mi];
            let room = 66.0;
            let words = fitted(&ctx, s, m, sans(11.5, p.label, true), Src::Str(name), room);
            with_brush(ui.painter(), |b| {
                words.put(
                    b,
                    s,
                    m,
                    (128.0, 560.0),
                    room + 2.0,
                    Align2::LEFT_CENTER,
                    Src::Str(name),
                );
            });
            let rect = m.r(76.0, 540.0, 120.0, 44.0);
            // Centred 0.36 of its size over the board's baseline (577), as `Words::put` sets.
            let text = bd::on_baseline(m, (128.0, 577.0), room, 12.0);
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
                    c: m.p(100.0, 562.0),
                    r: m.s(20.0),
                    text,
                },
            );
            // Its name is the source: drag it onto a number to modulate it with the macro (over
            // the cell, so the name is the source's and the knob the cell's).
            crate::views::inst::frame::drag_source(ui, m.r(128.0, 549.0, room, 14.0), key);
        }
    }
    if !app.inst.mods_closed {
        with_brush(ui.painter(), |b| {
            band_plate(b, m, p, 206.0, 1032.0);
            title(b, 218.0, "shell.modulation");
        });
        menu_key(app, ui, m, p, hits, (218.0, 572.0), "mods");
        let tags: Vec<&'static str> = spec
            .kind
            .sources()
            .iter()
            .copied()
            .filter(|t| !t.starts_with("macro") && md::source(t).is_some())
            .collect();
        let (x0, per) = (322.0, 8usize);
        let cw = (1024.0 - x0) / per as f32;
        for (i, tag) in tags.iter().enumerate() {
            let (x, y) = (x0 + (i % per) as f32 * cw, 540.0 + (i / per) as f32 * 25.0);
            let r = m.r(x, y, cw - 6.0, 21.0);
            let word = crate::views::inst::frame::source_label(tag);
            let count = md::connections(spec).filter(|c| c.src == *tag).count();
            let hue = source_hue(p, tag);
            let hovered = ui.rect_contains_pointer(r);
            with_brush(ui.painter(), |b| {
                let g = if hovered {
                    mix(p.key, p.acc, 0.14)
                } else {
                    p.key
                };
                b.rrect(
                    r,
                    3.0 * k,
                    Fill::V(mix(g, p.white, 0.08), mix(g, p.black, 0.12)),
                );
                b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.edge);
                b.rrect(m.r(x + 4.0, y + 4.0, 2.6, 13.0), k, Fill::Solid(hue));
                let room = cw - 22.0 - if count > 0 { 10.0 } else { 0.0 };
                let size = [11.5, 11.0, 10.5]
                    .into_iter()
                    .find(|z| tw(&ctx, s, m, &cond(*z, p.ink), Src::Str(&word)) <= room)
                    .unwrap_or(10.5);
                cond(size, p.ink).put(
                    b,
                    s,
                    m,
                    (x + 12.0, y + 15.0),
                    room + 2.0,
                    Align2::LEFT_CENTER,
                    Src::Str(&word),
                );
                if count > 0 {
                    let n = count.min(9).to_string();
                    mono(10.5, p.dim).put(
                        b,
                        s,
                        m,
                        (x + cw - 11.0, y + 15.0),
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

/// The docked keyboard as the instrument's: its slip, the red felt over the keys, the keys
/// sounding lit (held, or played by a card), its octaves named; click to play (lower on a
/// key is louder), drag across to play a run — as the frame's keyboard.
#[allow(clippy::too_many_arguments)]
fn keyboard(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CalorInk,
    hits: &mut Hits,
    track: TrackId,
    y: f32,
    sounding: &[u8],
) {
    use crate::views::inst::{key_at, KEYBOARD_RANGE};
    let k = m.k;
    let (lo, hi) = KEYBOARD_RANGE;
    let (x0, x1, h) = (8.0, 1032.0, 52.0);
    let slip = m.r(x0, y, x1 - x0, h);
    let keys = m.r(x0 + 4.0, y + 5.0, x1 - x0 - 8.0, h - 8.0);
    let mut lit = app.inst.held.clone();
    for n in sounding {
        if !lit.contains(n) {
            lit.push(*n);
        }
    }
    let black = |n: u8| matches!(n % 12, 1 | 3 | 6 | 8 | 10);
    let whites: Vec<u8> = (lo..=hi).filter(|n| !black(*n)).collect();
    let wk = keys.width() / whites.len() as f32;
    with_brush(ui.painter(), |b| {
        let ground = if p.light {
            p.slip_paper
        } else {
            mix(p.case, p.black, 0.25)
        };
        b.rrect(slip, 5.0 * k, Fill::Solid(ground));
        b.rrect(
            m.r(x0 + 4.0, y + 2.0, x1 - x0 - 8.0, 3.0),
            k,
            Fill::Solid(p.felt),
        );
        for (i, n) in whites.iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(keys.left() + i as f32 * wk + 0.5 * k, keys.top()),
                vec2(wk - k, keys.height()),
            );
            let fill = if lit.contains(n) {
                Fill::V(mix(p.acc, p.white, 0.35), p.acc)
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
                    Fill::V(mix(p.acc, p.white, 0.2), p.acc)
                } else {
                    Fill::V(mix(p.key_b, p.white, 0.2), p.key_b)
                };
                b.rrect(r, 1.5 * k, fill);
            }
        }
        for (i, n) in whites.iter().enumerate() {
            if n % 12 != 0 {
                continue;
            }
            let on = lit.contains(n);
            let ink = if on { p.key_lit_label } else { p.key_label };
            let word = crate::controllers::note_name(*n);
            let x = (keys.left() + i as f32 * wk - m.p(0.0, 0.0).x) / k + 4.0;
            sans(11.0, ink, on).put(
                b,
                s,
                m,
                (x, y + 5.0 + h - 8.0 - 5.0),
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
        egui::Id::new(("calor-chain-keys", track.0)),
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

/// The chain in the editor's body `area`: the board whole, keyboard and bands included (the
/// frame draws none of its own under it). The ⋯ menu's Keyboard, Macros and Modulation fold
/// them: the board closes up over what is folded.
pub fn view(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    area: Rect,
) {
    let p = pal();
    let mut face = std::mem::take(&mut app.inst.analog.chain);
    face.hits = Hits::default();
    let tele = app.inst_telemetry();
    let keys = crate::views::inst::keyboard_shown(app);
    let band_row = !(app.inst.macros_closed && app.inst.mods_closed);
    let h = WINDOW.1 - if keys { 0.0 } else { 62.0 } - if band_row { 0.0 } else { 66.0 };
    let m = Map::instrument(area, WINDOW.0, h);
    with_brush(ui.painter(), |b| b.rect(area, Fill::Solid(p.case)));
    {
        let hits = &mut face.hits;
        glass::panel(ui, s, &m, &p);
        glass::cards(app, ui, s, &m, &p, hits, track, spec, &tele);
        glass::filter(app, ui, s, &m, &p, hits, track, spec, &tele);
        glass::amp(ui, s, &m, &p, hits, spec, &tele);
        deck_voices(app, ui, s, &m, &p, hits, track, spec);
        deck_filter(app, ui, s, &m, &p, hits, track, spec);
        deck_right(app, ui, s, &m, &p, hits, track, spec, &tele);
    }
    if band_row {
        bands(app, ui, s, &m, &p, &mut face, track, spec);
    }
    if keys {
        let y = if band_row { 600.0 } else { 534.0 };
        let sounding: Vec<u8> = face.hits.lamps.iter().map(|(_, k)| *k).collect();
        keyboard(app, ui, s, &m, &p, &mut face.hits, track, y, &sounding);
    }
    app.inst.analog.chain = face;
}

#[cfg(test)]
mod tests {
    use crate::i18n::{set_thread_locale, Locale};

    /// One decimal mark on the face, the value boxes' point, in Spanish too («graves −3.8 dB»,
    /// «2.2 %» beside «1.40 kHz»).
    #[test]
    fn running_words_keep_the_value_boxes_point_in_spanish() {
        set_thread_locale(Locale::Es);
        let es = (super::decimal(-3.84, 1), super::decimal(2.214, 1));
        set_thread_locale(Locale::En);
        assert_eq!(es, ("\u{2212}3.8".to_string(), "2.2".to_string()));
    }
}
