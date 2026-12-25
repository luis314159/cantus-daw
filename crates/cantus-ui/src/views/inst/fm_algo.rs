//! Modulus as **the algorithm** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces5/modulus-A.png`, «Algoritmo», with its Paper, Night, Grid and Spanish
//! boards): an 80s digital synth's matte umber panel, membrane keys with a teal bar, soft
//! rubber knobs with a lit dot, and one tall liquid-crystal screen that **is the patch**
//! ([`glass`]):
//!
//! - the operators as big rings — each with its letter and its ratio inside — wired in the
//!   algorithm, each wire's index on it (framed in the modulation's violet where a source
//!   reaches it, the source named beside it), the carriers' levels on their wires into OUT,
//!   the operators not in use on a shelf; the selected one ringed twice; how loud each is in
//!   the newest voice a blue arc round it while a note sounds (`modulus::tel::AMP`);
//! - Grid puts the matrix in the graph's place: from the row's operator to the column's, the
//!   same numbers;
//! - under them, on the same glass, the partials those wires make at the strike (full
//!   indices), by Bessel's law read off the sounding DSP ([`law`]): solid from the first
//!   carrier's stack, hollow from the second, while the stacks share no modulator; Carson's
//!   edge, Nyquist and what the alias guard decided.
//!
//! Right of it the Easy macros first and widest (Brightness and Harmonic the heroes), Bake
//! beside them; under them the morph square with its X and Y and the voice on one grid; at
//! the foot the macros, the modulation sources and the keyboard.
//!
//! Every control is the classic Play view's (the same keys, the same commands): a ring
//! clicked selects it, dragged onto another wires it (onto itself: feedback; onto OUT: heard),
//! right-clicked opens its menu; a number on a wire drags (double-click removes the wire);
//! every knob is the kit's cell (drag, wheel, keys, double-click to its default, typing, its
//! menu, learn, modulation dropped on it). *Classic* in the ⋯ menu keeps the Play view of
//! cards (`unit_views`: `{"modulus": "classic"}`).

#[path = "fm_algo_glass.rs"]
mod glass;
#[path = "fm_algo_law.rs"]
pub mod law;

use super::{bake, EASY};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{ModulusInk, ModulusPal, MODULUS_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State, Style};
use crate::views::fx::board::{self as bd, Map, Words};
use crate::views::fx::{controls, unit_view};
use cantus_core::{NativeSpec, TrackId};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};

/// Modulus in the settings' unit views.
pub const UNIT: &str = "modulus";
/// The view id of the algorithm face.
pub const NEW: &str = "algorithm";
/// The window the board was drawn on (its header the instrument shell's 28 points).
pub const WINDOW: (f32, f32) = (1040.0, 680.0);

/// Whether the Play view shows the algorithm (not *Classic*, and units wear their faces).
pub fn on() -> bool {
    !unit_view::face::classic(UNIT)
}

/// Where the face drew its parts last frame (tests point at them).
#[derive(Clone, Debug)]
pub struct Hits {
    /// The liquid crystal, the patch's part of it, the partials' plot, the morph square and
    /// the keyboard.
    pub lcd: Rect,
    pub patch: Rect,
    pub plot: Rect,
    pub pad: Rect,
    pub keyboard: Rect,
    /// Each control drawn: its name (a parameter's key, a key's `key=index`, a ring's
    /// `op.<letter>`, `out`, a menu's or a band's word) and rect.
    pub controls: Vec<(String, Rect)>,
    /// The words the face's readouts and captions read (a key and its text).
    pub values: Vec<(String, String)>,
    /// The operators drawn on the patch: index, centre, radius, a spare one.
    pub rings: Vec<(usize, Pos2, f32, bool)>,
    /// The loudness arcs drawn (operator, share of a turn).
    pub arcs: Vec<(usize, f32)>,
    /// The numbers framed in the modulation's violet (their keys) and the sources named.
    pub framed: Vec<String>,
    /// The partials drawn: stack (0 solid, 1 hollow), Hz, dB.
    pub bars: Vec<(usize, f32, f32)>,
    /// The keys lit on the keyboard.
    pub lit: Vec<u8>,
}

impl Default for Hits {
    fn default() -> Self {
        Hits {
            lcd: Rect::NOTHING,
            patch: Rect::NOTHING,
            plot: Rect::NOTHING,
            pad: Rect::NOTHING,
            keyboard: Rect::NOTHING,
            controls: Vec::new(),
            values: Vec::new(),
            rings: Vec::new(),
            arcs: Vec::new(),
            framed: Vec::new(),
            bars: Vec::new(),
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

    /// The text the readout or caption `key` read.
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

/// What the partials are worked out for: the spec, the note and the rate.
type Asked = (NativeSpec, u8, f32);

/// The partials last worked out, and what for. The first are worked out at once (the face
/// opens with them); later ones on a thread of their own, the glass keeping the last until
/// they arrive — a voice rendered four times over (tens of milliseconds) never stalls a
/// frame while a knob turns or notes change.
#[derive(Debug, Default)]
pub struct Partials {
    made_for: Option<Asked>,
    pub strike: law::Strike,
    working: Option<(Asked, std::sync::mpsc::Receiver<law::Strike>)>,
}

impl Partials {
    /// Whether nothing is being worked out: the partials drawn are the last asked for.
    pub fn ready(&self) -> bool {
        self.working.is_none()
    }

    /// Ask for the partials of `spec` struck on `key` at `rate`; take what a thread finished.
    fn ask(&mut self, ctx: &egui::Context, spec: &NativeSpec, key: u8, rate: f32) {
        use std::sync::mpsc::TryRecvError;
        if let Some((asked, rx)) = &self.working {
            match rx.try_recv() {
                Ok(strike) => {
                    self.strike = strike;
                    self.made_for = Some(asked.clone());
                    self.working = None;
                }
                Err(TryRecvError::Empty) => return,
                Err(TryRecvError::Disconnected) => self.working = None,
            }
        }
        let same = |a: &Asked| a.0 == *spec && a.1 == key && a.2 == rate;
        if self.made_for.as_ref().is_some_and(same) {
            return;
        }
        if self.made_for.is_none() {
            self.strike = law::strike(spec, key, rate);
            self.made_for = Some((spec.clone(), key, rate));
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        let (asked, ctx) = (spec.clone(), ctx.clone());
        let started = std::thread::Builder::new()
            .name("modulus-partials".into())
            .spawn(move || {
                let _ = tx.send(law::strike(&asked, key, rate));
                ctx.request_repaint();
            });
        if started.is_ok() {
            self.working = Some(((spec.clone(), key, rate), rx));
        }
    }
}

/// What the face keeps between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    /// The macros' page (two to a page).
    pub macro_page: usize,
    /// The partials at the strike, made again only when the patch or the note changes.
    pub partials: Partials,
    /// A wire being drawn from an operator (its index).
    pub wiring: Option<usize>,
}

/// The palette for the theme as installed.
fn pal() -> ModulusInk {
    ModulusPal::pick(&MODULUS_ROOMS, &crate::kit::tokens::current())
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

/// The board's mono figures, at its 500 (Plex Mono Medium).
fn mono(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_strong()
}

/// The mono at the board's 600: the numbers on the glass.
fn mono_bold(size: f32, color: Color32) -> Words {
    let mut w = mono(size, color);
    w.face = Some((Weight::SemiBold, false));
    w
}

/// The skin's condensed letters at 600 (`track` of the size between them), capitals when
/// `caps`.
fn cond(size: f32, color: Color32, track: f32, caps: bool) -> Words {
    let mut w = Words::new(size, color);
    w.face = Some((Weight::SemiBold, true));
    w.spacing = size * track;
    w.caps = caps;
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

/// `words` at their size, or a quarter point smaller at a time (down to nine tenths) where
/// `src` is wider than `room` board points.
fn fitted(ctx: &egui::Context, s: &Style, m: &Map, words: Words, src: Src<'_>, room: f32) -> Words {
    fitted_to(ctx, s, m, words, src, room, 0.9)
}

/// [`fitted`] down to `least` of the size (a macro's name, which its user writes).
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
fn minus(text: &str) -> String {
    text.replace('-', "\u{2212}")
}

/// `text` with its spaces made no-break ones: a number and its unit set whole.
fn nb(text: &str) -> String {
    text.replace(' ', "\u{a0}")
}

/// `key`'s word as the board prints it: its short form where the language has one (the
/// Spanish board's «ARMÓN.», «SOST.», «PORT.», a group abbreviated alike; English's are its
/// whole words), else the whole word.
fn board_word(key: &str) -> String {
    let short = format!("{key}.short");
    if crate::i18n::has(crate::i18n::locale(), &short) {
        t(&short)
    } else {
        t(key)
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

// ---- the panel's parts ---------------------------------------------------------------------

/// A disc of radius `r` at `c` shaded by a radial light: `stops` from `spot` out to `reach`
/// (the board's radial gradients), rings of shaded triangles inside an antialiased edge.
fn shaded_disc(
    b: &mut Brush,
    k: f32,
    (c, r): (Pos2, f32),
    (spot, reach): (Pos2, f32),
    stops: &[(f32, Color32)],
) {
    let shade = |q: Pos2| {
        let u = ((q - spot).length() / reach).clamp(0.0, 1.0);
        let mut out = stops[0].1;
        for w in stops.windows(2) {
            let ((t0, c0), (t1, c1)) = (w[0], w[1]);
            if u >= t0 {
                out = mix(c0, c1, ((u - t0) / (t1 - t0).max(1e-6)).clamp(0.0, 1.0));
            }
        }
        out
    };
    b.circle(c, r, Fill::Solid(shade(c + vec2(0.0, r * 0.5))));
    let inner = (r - 0.7 * k).max(0.0);
    const SEG: usize = 24;
    let rings = [0.0f32, 0.35, 0.65, 0.88, 1.0];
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

/// A soft rubber knob (KnobShape::Soft, the board's `soft`): the track and the value's arc in
/// the teal from its default, the default's notch, a matte body with a satin rim and a lit
/// dot. `v` and `def` are turns, 0 … 1; `c` and `r` on screen.
#[allow(clippy::too_many_arguments)]
fn soft(b: &mut Brush, k: f32, p: &ModulusInk, c: Pos2, r: f32, v: f32, def: f32) {
    use crate::kit::board::{ang, at, round_shadow};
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
    round_shadow(b, c + vec2(0.0, 1.5 * k), r, 2.2 * k, p.black, 0.5);
    shaded_disc(
        b,
        k,
        (c, r),
        (c + vec2(-0.16 * r, -0.36 * r), 1.6 * r),
        &[
            (0.0, mix(p.body, p.white, 0.16)),
            (0.8, p.body),
            (1.0, mix(p.body, p.black, 0.25)),
        ],
    );
    b.circle_stroke(c, r - 0.8 * k, 1.6 * k, p.rim);
    let ir = r * 0.7;
    shaded_disc(
        b,
        k,
        (c, ir),
        (c + vec2(-0.14 * r, -0.28 * r), 1.12 * r),
        &[
            (0.0, mix(p.body, p.white, 0.10)),
            (1.0, mix(p.body, p.black, 0.10)),
        ],
    );
    let a = ang(def);
    b.segment(
        at(c, r + 6.5 * k, a),
        at(c, r + 9.5 * k, a),
        2.0 * k,
        p.label,
        false,
    );
    b.circle(
        at(c, r * 0.52, ang(v)),
        (r * 0.09).max(2.4 * k),
        Fill::Solid(p.acc),
    );
}

/// The room between a number and its unit (the board's 3, half a point more so the
/// smallest window keeps them apart).
const GAP: f32 = 3.5;

/// A readout without a well (the board's `vtext`): the number in the mono at `size`, its
/// unit [`GAP`] after it in the dim sans at 11, the pair centred on `cx` at baseline `y`.
#[allow(clippy::too_many_arguments)]
fn vtext(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &ModulusInk,
    (cx, y): (f32, f32),
    text: &str,
    size: f32,
) {
    let ctx = b.ctx().clone();
    let text = minus(text);
    let (num, unit) = bd::split(&text);
    let nw = tw(&ctx, s, m, &mono(size, p.ink), Src::Str(num));
    let uw = if unit.is_empty() {
        0.0
    } else {
        tw(&ctx, s, m, &sans(11.0, p.dim, false), Src::Str(unit)) + GAP
    };
    let x0 = cx - (nw + uw) * 0.5;
    put(
        b,
        s,
        m,
        mono(size, p.ink),
        (x0, y),
        nw + 4.0,
        Align2::LEFT_CENTER,
        num,
    );
    if !unit.is_empty() {
        put(
            b,
            s,
            m,
            sans(11.0, p.dim, false),
            (x0 + nw + GAP, y),
            uw + 6.0,
            Align2::LEFT_CENTER,
            unit,
        );
    }
}

/// A panel (the board's `matte`): its shadow, a matte face lit from above, its edge and a
/// faint lit line along its top.
fn matte(b: &mut Brush, m: &Map, p: &ModulusInk, (x, y, w, h): (f32, f32, f32, f32), r: f32) {
    let k = m.k;
    let rect = m.r(x, y, w, h);
    b.rrect(
        rect.translate(vec2(0.0, 1.5 * k)),
        r * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    b.rrect(
        rect,
        r * k,
        Fill::V(mix(p.panel, p.white, 0.05), mix(p.panel, p.black, 0.06)),
    );
    b.rrect_stroke(rect, r * k, k, p.edge);
    line(
        b,
        m,
        (x + r, y + 1.0),
        (x + w - r, y + 1.0),
        0.8,
        with_alpha(p.white, 0.08),
    );
}

/// A section's name over the case's stripe (Plate::Stripe, the board's `stripe`): a teal bar,
/// condensed capitals at `size`, and a rule from the name to `x + w` when `w` is given.
/// Returns where the name ends.
#[allow(clippy::too_many_arguments)]
fn stripe(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &ModulusInk,
    (x, y): (f32, f32),
    key: &str,
    size: f32,
    w: Option<f32>,
) -> f32 {
    let ctx = b.ctx().clone();
    let k = m.k;
    b.rrect(m.r(x, y - 9.0, 3.0, 11.0), k, Fill::Solid(p.acc));
    let word = t(key);
    let wd = cond(size, p.label, 0.10, true);
    let ww = tw(&ctx, s, m, &wd, Src::Str(&word));
    put(
        b,
        s,
        m,
        wd,
        (x + 9.0, y),
        ww + 6.0,
        Align2::LEFT_CENTER,
        &word,
    );
    let x1 = x + 9.0 + ww;
    if let Some(w) = w {
        line(
            b,
            m,
            (x1 + 8.0, y - 4.0),
            (x + w, y - 4.0),
            1.0,
            mix(p.panel, p.label, 0.25),
        );
    }
    x1
}

/// A membrane key (SwitchShape::Custom(membrane), the board's `membrane`): a flat key under a
/// film, its bar lit teal when on; with nothing to do (`live` false) flat on the panel, a
/// faint edge, no bar, its word receded (`membrane_off`). `r` on screen.
#[allow(clippy::too_many_arguments)]
fn membrane_paint(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &ModulusInk,
    r: Rect,
    word: &str,
    (on, live, size): (bool, bool, f32),
    st: State,
) {
    let k = m.k;
    if !live {
        b.rrect_stroke(r.shrink(0.5 * k), 3.0 * k, k, mix(p.panel, p.label, 0.22));
        let wd = cond(size, p.dim_off, 0.04, false);
        let mut wd = wd;
        wd.face = Some((Weight::Regular, true));
        wd.put_in(b, s, m.tk, r, egui::Align::Center, Src::Str(word));
        return;
    }
    let ground = if on { p.key_on } else { p.key };
    let lift = if st.hovered && !on { 0.05 } else { 0.0 };
    b.rrect(
        r,
        3.0 * k,
        Fill::Solid(mix(mix(ground, p.white, 0.05), p.acc, lift)),
    );
    b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.edge);
    let bar = Rect::from_min_size(
        r.min + vec2(6.0 * k, 4.0 * k),
        vec2(r.width() - 12.0 * k, 2.6 * k),
    );
    b.rrect(
        bar,
        k,
        Fill::Solid(if on { p.acc } else { mix(p.key, p.label, 0.30) }),
    );
    let text = Rect::from_min_max(pos2(r.left(), r.top() + 4.0 * k), r.max);
    cond(size, if on { p.ink } else { p.label }, 0.04, false).put_in(
        b,
        s,
        m.tk,
        text,
        egui::Align::Center,
        Src::Str(word),
    );
    if st.focused {
        focus_ring(b, r, 3.0 * k, s);
    }
}

/// A menu field (the board's `menu`): a dark well, its word in the condensed letters, a
/// chevron at its right. `r` on screen.
fn menu_paint(b: &mut Brush, s: &Style, m: &Map, p: &ModulusInk, r: Rect, word: &str, st: State) {
    let k = m.k;
    b.rrect(r, 3.0 * k, Fill::Solid(p.well));
    let edge = if st.hovered {
        with_alpha(p.acc, 0.7)
    } else {
        p.well_edge
    };
    b.rrect_stroke(r, 3.0 * k, 0.8 * k, edge);
    let text = Rect::from_min_max(
        pos2(r.left() + 9.0 * k, r.top()),
        pos2(r.right() - 22.0 * k, r.bottom()),
    );
    cond(12.0, p.ink, 0.0, false).put_in(b, s, m.tk, text, egui::Align::Min, Src::Str(word));
    let c = pos2(r.right() - 13.0 * k, r.center().y);
    b.polyline(
        &[
            c + vec2(-4.0, -2.0) * k,
            c + vec2(0.0, 2.5) * k,
            c + vec2(4.0, -2.0) * k,
        ],
        1.5 * k,
        p.dim,
    );
    if st.focused {
        focus_ring(b, r, 3.0 * k, s);
    }
}

/// A chevron stepping a menu (the board's `chevron`): `d` 1 points left, −1 right.
fn chevron(b: &mut Brush, m: &Map, (cx, cy): (f32, f32), d: f32, ink: Color32) {
    let q = [
        (cx + 3.0 * d, cy - 5.0),
        (cx - 3.0 * d, cy),
        (cx + 3.0 * d, cy + 5.0),
    ]
    .map(|(x, y)| m.p(x, y));
    b.polyline(&q, 1.6 * m.k, ink);
}

// ---- controls ------------------------------------------------------------------------------

/// How a number of the face is drawn.
#[derive(Copy, Clone, Debug)]
enum Look {
    /// A soft knob (centre and radius on screen) with its readout under it: its centre x,
    /// baseline and the mono's size, on the board.
    Knob {
        c: Pos2,
        r: f32,
        at: (f32, f32),
        size: f32,
    },
    /// A macro's knob, its value written beside it (`text` on screen).
    Macro { c: Pos2, r: f32, text: Rect },
}

/// The typing field of a knob's cell: its readout's row, the bottom 20 points of its rect
/// (`w` board points wide).
fn under(r: Rect, w: f32) -> Rect {
    let k = r.width() / w;
    Rect::from_min_max(pos2(r.left(), r.bottom() - 20.0 * k), r.max)
}

fn under_small(r: Rect, _: &Style) -> Rect {
    under(r, 76.0)
}

fn under_hero(r: Rect, _: &Style) -> Rect {
    under(r, 104.0)
}

/// A macro's (44 board points tall): its value beside the knob.
fn macro_value(r: Rect, _: &Style) -> Rect {
    let k = r.height() / 44.0;
    Rect::from_min_size(
        pos2(r.left() + 50.0 * k, r.top() + 25.0 * k),
        vec2(r.width() / k - 52.0, 16.0) * k,
    )
}

/// How the classic Play view writes `key` at `x`: the macros as shares, Gain as the voice's
/// card writes it, the rest in the house's readout.
fn write_value(key: &str, unit: &str, stepped: bool, x: f32, b: &mut String) {
    use std::fmt::Write as _;
    if key.starts_with("macro") {
        let _ = write!(b, "{:.0} %", x * 100.0);
    } else if key == "gain" {
        crate::views::inst::wavetable::db_text(x, b);
    } else {
        crate::views::inst::wavetable::parts::house(
            if stepped { x.round() } else { x },
            unit,
            stepped,
            b,
        );
    }
    if b.contains('-') {
        *b = minus(b);
    }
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
    p: &ModulusInk,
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
    let (pkey, unit, stepped) = (info.key, info.unit, info.stepped);
    let fmt = move |x: f32, b: &mut String| write_value(pkey, unit, stepped, x, b);
    let mut text = String::new();
    fmt(v, &mut text);
    hits.read(key, text);
    let k = m.k;
    let paint = |b: &mut Brush, _rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        let kv = bd::look(l).map_or(0.0, |kl| kl.value);
        let kd = bd::look(l).map_or(0.0, |kl| kl.default);
        match look {
            Look::Knob { c, r, at, size } => {
                soft(b, k, p, c, r, kv, kd);
                bd::marks(b, c, r + 10.0 * k, s, st, l);
                vtext(b, s, m, p, at, l.value, size);
            }
            Look::Macro { c, r, text } => {
                soft(b, k, p, c, r, kv, kd);
                bd::marks(b, c, r + 10.0 * k, s, st, l);
                let shown = nb(&minus(l.value));
                mono(12.0, p.ink).put_in(b, s, m.tk, text, egui::Align::Min, Src::Str(&shown));
            }
        }
    };
    let value: fn(Rect, &Style) -> Rect = match look {
        Look::Knob { r, .. } if r > 30.0 * k => under_hero,
        Look::Knob { .. } => under_small,
        Look::Macro { .. } => macro_value,
    };
    let mut cell = controls::Cell::new(v.clamp(min, max), min..=max, def.clamp(min, max))
        .log(log)
        .name(&name)
        .label(Src::Key(info.label_key))
        .format(&fmt)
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

/// A knob as the board's `cell` (r 20) or a hero (r 35): its name in condensed capitals
/// centred on `cx` at baseline `label_y` (the face's word `word`, its short form where the
/// whole is wider than `room`), the knob centred at `cy`, its readout `dy` under the knob's
/// edge (baseline) at `size`.
#[allow(clippy::too_many_arguments)]
fn knob(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ModulusInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    (key, word): (&str, &str),
    (cx, label_y, cy, r): (f32, f32, f32, f32),
    (label_size, size, dy, room): (f32, f32, f32, f32),
) {
    let ctx = ui.ctx().clone();
    let wd = cond(label_size, p.label, 0.05, true);
    let name = board_word(word);
    let wd = fitted(&ctx, s, m, wd, Src::Str(&name), room);
    with_brush(ui.painter(), |b| {
        put(
            b,
            s,
            m,
            wd,
            (cx, label_y),
            room + 12.0,
            Align2::CENTER_CENTER,
            &name,
        );
    });
    let hero = r > 30.0;
    let half = if hero { 52.0 } else { 38.0 };
    let base = cy + r + dy;
    let rect = Rect::from_min_max(m.p(cx - half, cy - r - 10.0), m.p(cx + half, base + 6.0));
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
            at: (cx, base),
            size,
        },
    );
}

/// A row of membrane keys choosing `key` (the board's Poly · Mono · Legato): each a click
/// that sets it to its index, learnt as the classic switch is. `(x, y, w, h)` the first key
/// on the board, `pitch` between keys.
#[allow(clippy::too_many_arguments)]
fn keys(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ModulusInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    key: &str,
    words: &[&'static str],
    (x, y, w, h, pitch): (f32, f32, f32, f32, f32),
) {
    let ctx = ui.ctx().clone();
    let chosen = spec.get(key).round().max(0.0) as usize;
    let label = spec
        .kind
        .param(key)
        .map_or(String::new(), |i| t(i.label_key));
    app.controllers.inst_words.note(spec.kind, key, || {
        let srcs: Vec<Src<'static>> = words.iter().map(|w| Src::Key(w)).collect();
        crate::controllers_words::srcs(&srcs)
    });
    for (i, word_key) in words.iter().enumerate() {
        let on = i == chosen;
        let r = m.r(x + i as f32 * pitch, y, w, h);
        let word = t(word_key);
        let size = [11.0, 10.5, 10.0]
            .into_iter()
            .find(|z| tw(&ctx, s, m, &cond(*z, p.ink, 0.04, false), Src::Str(&word)) <= w - 8.0)
            .unwrap_or(10.0);
        let id = egui::Id::new(("modulus-algo-key", track.0, key, i));
        let resp = press(ui, id, r, &label, &word);
        let st = State::of(&resp, on);
        with_brush(ui.painter(), |b| {
            membrane_paint(b, s, m, p, r, &word, (on, true, size), st);
        });
        let learning = crate::controllers::stepped_inst(app, ui, track, spec, key, &resp);
        if resp.clicked() && !learning && !on {
            app.set_inst_value(track, key, i as f32, false);
        }
        hits.note(format!("{key}={i}"), r);
    }
}

// ---- the left panel's head: the algorithm, DX7, Graph | Grid --------------------------------

/// The algorithm's controls over the screen: its name in a menu field that opens the 32 DX
/// topologies drawn (‹ › step through them), the DX7 SysEx menu, and Graph | Grid.
#[allow(clippy::too_many_arguments)]
fn head(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ModulusInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
) {
    use super::{algorithm_of, apply_algorithm, ALGORITHMS};
    with_brush(ui.painter(), |b| {
        stripe(b, s, m, p, (20.0, 58.0), "fm.graph_title", 12.0, None);
    });
    // The algorithm: ‹ field ›.
    let now = algorithm_of(spec);
    let value = now
        .map(|n| crate::i18n::tf("fm.alg.short", &[("n", &n.to_string())]))
        .unwrap_or_else(|| t("fm.alg.free_short"));
    let tip = t("fm.alg.menu_tip");
    let name = t("fm.graph_title");
    let alg_id = egui::Id::new(("modulus-algo-alg", track.0));
    let menu_id = alg_id.with("menu");
    let field = m.r(206.0, 42.0, 104.0, 24.0);
    let resp = press(ui, alg_id, field, &name, &tip);
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| menu_paint(b, s, m, p, field, &value, st));
    if resp.clicked() {
        crate::views::inst::wavetable::parts::toggle_popup(ui, menu_id);
    }
    hits.note("algorithm", field);
    let n = ALGORITHMS as i32;
    let at = now.map(|n| n as i32).unwrap_or(0);
    for (j, (cx, d)) in [(196.0, 1.0), (320.0, -1.0)].into_iter().enumerate() {
        let r = m.r(cx - 7.0, 42.0, 14.0, 24.0);
        let resp = press(
            ui,
            alg_id.with(("step", j)),
            r,
            &name,
            &t(if j == 0 {
                "face.modulus.prev"
            } else {
                "face.modulus.next"
            }),
        );
        let ink = if resp.hovered() { p.acc } else { p.dim };
        with_brush(ui.painter(), |b| chevron(b, m, (cx, 54.0), d, ink));
        if resp.clicked() {
            let to = if j == 0 {
                (at - 2).rem_euclid(n) + 1
            } else {
                at.rem_euclid(n) + 1
            };
            apply_algorithm(app, track, spec, to as usize);
        }
        hits.note(
            format!("algorithm.{}", if j == 0 { "prev" } else { "next" }),
            r,
        );
    }
    let open: bool = ui.data(|d| d.get_temp(menu_id)).unwrap_or(false);
    if open {
        super::graph::algorithm_popup(app, ui, track, spec, s, menu_id, field);
    }
    // DX7 SysEx.
    let dx_id = egui::Id::new(("modulus-algo-dx7", track.0));
    let dx = m.r(334.0, 42.0, 86.0, 24.0);
    let resp = press(ui, dx_id, dx, &t("fm.dx7"), &t("fm.import.tip"));
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        menu_paint(b, s, m, p, dx, &t("fm.dx7"), st)
    });
    if resp.clicked() {
        crate::views::inst::wavetable::parts::toggle_popup(ui, dx_id.with("menu"));
    }
    super::graph::dx7_menu(app, ui, track, s, dx_id.with("menu"), dx);
    hits.note("dx7", dx);
    // Graph | Grid.
    let grid = app.inst.fm.matrix_view;
    for (i, key) in ["fm.view.graph", "fm.view.grid"].into_iter().enumerate() {
        let r = m.r(436.0 + i as f32 * 64.0, 42.0, 60.0, 24.0);
        let on = grid == (i == 1);
        let word = t(key);
        let resp = press(
            ui,
            egui::Id::new(("modulus-algo-view", track.0, i)),
            r,
            &word,
            &t("fm.view.matrix_tip"),
        );
        let st = State::of(&resp, on);
        with_brush(ui.painter(), |b| {
            membrane_paint(b, s, m, p, r, &word, (on, true, 11.5), st);
        });
        if resp.clicked() {
            app.inst.fm.matrix_view = i == 1;
        }
        hits.note(if i == 0 { "graph" } else { "grid" }, r);
    }
}

// ---- the right panel -----------------------------------------------------------------------

/// The seven Easy macros first and widest (Brightness and Harmonic the heroes, Detune beside
/// them, the envelope's four under them) and Bake, live only when one is off zero.
#[allow(clippy::too_many_arguments)]
fn easy(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ModulusInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
) {
    with_brush(ui.painter(), |b| {
        stripe(b, s, m, p, (588.0, 58.0), "fm.easy", 12.0, Some(340.0));
    });
    let moved = EASY.iter().any(|k| spec.get(k) != 0.0);
    let r = m.r(944.0, 42.0, 76.0, 24.0);
    let word = t("fm.bake");
    let resp = if moved {
        press(
            ui,
            egui::Id::new(("modulus-algo-bake", track.0)),
            r,
            &word,
            &t("fm.bake.tip"),
        )
    } else {
        let resp = ui.interact(
            r,
            egui::Id::new(("modulus-algo-bake", track.0)),
            Sense::hover(),
        );
        if resp.hovered() {
            hint::set_text(ui.ctx(), &word, &t("face.modulus.bake_idle"), Caps::NONE);
        }
        resp
    };
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        membrane_paint(b, s, m, p, r, &word, (false, moved, 11.5), st);
    });
    if moved && resp.clicked() {
        bake(app, track, spec);
    }
    hits.note("bake", r);
    let heroes = [
        ("macro.bright", "face.modulus.k.bright", 660.0),
        ("macro.harm", "face.modulus.k.harm", 816.0),
    ];
    for (key, word, cx) in heroes {
        knob(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            spec,
            (key, word),
            // The label 2 points over the board's: the default tick 0.3 em under its ink,
            // as the small knobs' (on the board's 84 it read as a cedilla).
            (cx, 82.0, 131.0, 35.0),
            (12.5, 13.0, 20.0, 140.0),
        );
    }
    knob(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        ("macro.detune", "face.modulus.k.detune"),
        (972.0, 100.0, 136.0, 20.0),
        (11.5, 12.0, 20.0, 84.0),
    );
    let env = [
        ("macro.a", "face.modulus.k.attack", 636.0),
        ("macro.d", "face.modulus.k.decay", 748.0),
        ("macro.s", "face.modulus.k.sustain", 860.0),
        ("macro.r", "face.modulus.k.release", 972.0),
    ];
    for (key, word, cx) in env {
        knob(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            spec,
            (key, word),
            (cx, 206.0, 242.0, 20.0),
            (11.5, 12.0, 19.0, 92.0),
        );
    }
}

/// The lower half's grid: Morph X and Y beside the square, the voice's keys and its four
/// knobs on the same two rows.
const ROWS: [f32; 2] = [347.0, 441.0];

/// The morph square (its glass), its X and Y; the voice: Poly · Mono · Legato, Glide,
/// Transpose, Tune, Gain.
#[allow(clippy::too_many_arguments)]
fn lower(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ModulusInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
) {
    with_brush(ui.painter(), |b| {
        let rule = mix(p.panel, p.label, 0.22);
        line(b, m, (588.0, 287.0), (1020.0, 287.0), 1.0, rule);
        stripe(b, s, m, p, (588.0, 305.0), "fm.morph", 12.0, Some(280.0));
        line(b, m, (874.0, 296.0), (874.0, 520.0), 1.0, rule);
        stripe(
            b,
            s,
            m,
            p,
            (886.0, 305.0),
            "fm.sec.voice",
            12.0,
            Some(134.0),
        );
    });
    glass::pad(app, ui, s, m, p, hits, track, spec);
    for (key, word, top) in [
        ("morph.x", "face.modulus.k.morph_x", ROWS[0]),
        ("morph.y", "face.modulus.k.morph_y", ROWS[1]),
    ] {
        knob(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            spec,
            (key, word),
            (836.0, top, top + 36.0, 20.0),
            (11.5, 12.0, 19.0, 66.0),
        );
    }
    keys(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "mode",
        &cantus_core::inst::fm::MODES,
        (886.0, 312.0, 43.0, 22.0, 46.0),
    );
    let voice = [
        ("glide", "face.modulus.k.glide", 912.0, ROWS[0]),
        ("transpose", "face.modulus.k.transpose", 988.0, ROWS[0]),
        ("tune", "face.modulus.k.tune", 912.0, ROWS[1]),
        ("gain", "face.modulus.k.gain", 988.0, ROWS[1]),
    ];
    for (key, word, cx, top) in voice {
        knob(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            spec,
            (key, word),
            (cx, top, top + 36.0, 20.0),
            (11.5, 12.0, 19.0, 66.0),
        );
    }
}

// ---- the bands and the keyboard ------------------------------------------------------------

/// The band's own ••• menu under its name (the board's `dots`: three round dots); it opens
/// the editor's ⋯ menu (what the editor shows, the face it wears).
fn menu_key(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    m: &Map,
    p: &ModulusInk,
    hits: &mut Hits,
    (x, y): (f32, f32),
    name: &str,
) {
    let k = m.k;
    let r = m.r(x - 4.0, y - 6.0, 24.0, 12.0);
    let id = egui::Id::new(("modulus-algo-menu", name));
    let resp = press(
        ui,
        id,
        r,
        &t("face.modulus.menu"),
        &t("face.modulus.menu_tip"),
    );
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        let ink = if st.hovered { p.acc } else { p.dim };
        for i in 0..3 {
            b.circle(m.p(x + 2.0 + i as f32 * 6.0, y), 1.8 * k, Fill::Solid(ink));
        }
        if st.focused {
            focus_ring(b, r, 3.0 * k, &Style::current());
        }
    });
    if resp.clicked() {
        app.inst.popup = crate::views::inst::Popup::More;
        app.inst.popup_from = Some(r);
    }
    hits.note(format!("menu.{name}"), r);
}

/// A modulation source's family colour, as the board draws its chip's bar (darker on Paper).
fn source_hue(p: &ModulusInk, tag: &str) -> Color32 {
    use crate::kit::Function;
    let c = match crate::views::inst::frame::source_family(tag) {
        Function::Dynamics => p.src_env,
        Function::Mod => p.src_lfo,
        Function::Space => p.src_mpe,
        Function::Output => p.src_ctl,
        _ => p.src_vel,
    };
    if p.light {
        mix(c, p.black, 0.4)
    } else {
        c
    }
}

/// A band's plate (the board's `bottom`): its shadow, a face lit from above, its edge.
fn band_plate(b: &mut Brush, m: &Map, p: &ModulusInk, x0: f32, x1: f32) {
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

/// A macro knob's drawn radius (its track's outer edge), on the board.
const KNOB_R: f32 = 26.0;

/// The macros' places, page by page (round 51, Modulus's second pass): each an index into
/// the shown macros, its knob's centre and its name's room, on the board. Two to a page at
/// the board's places when their names fit there whole; two nearer the edges, the names
/// sharing the room between, when they fit at 0.85 of their size or more; else one to a page.
/// Every name ends 10 points inside the panel (its left margin) and 4 before the next knob;
/// laid out to end 6 points before that, for at 200 % a name sets up to 5 points wider than
/// its measure here (the test's).
fn macro_pages(widths: &[f32]) -> Vec<Vec<(usize, f32, f32)>> {
    const RIGHT: f32 = 284.0;
    const NAME: f32 = 28.0;
    const GAP: f32 = 4.0;
    let mut out = Vec::new();
    let mut i = 0;
    while i < widths.len() {
        if let Some(&b) = widths.get(i + 1) {
            let a = widths[i];
            let (room1, room2) = (220.0 - KNOB_R - GAP - 156.0, RIGHT - 248.0);
            if a <= room1 && b <= room2 {
                out.push(vec![(i, 128.0, room1), (i + 1, 220.0, room2)]);
                i += 2;
                continue;
            }
            let x1 = 116.0 + NAME;
            let share = RIGHT - NAME - KNOB_R - GAP - x1;
            let fit = (share / (a + b)).min(1.0);
            if fit >= 0.85 {
                let cx2 = RIGHT - NAME - b * fit;
                out.push(vec![
                    (i, 116.0, cx2 - KNOB_R - GAP - x1),
                    (i + 1, cx2, RIGHT - cx2 - NAME),
                ]);
                i += 2;
                continue;
            }
        }
        out.push(vec![(i, 128.0, RIGHT - 156.0)]);
        i += 1;
    }
    out
}

/// The macros (two to a page, ‹ › by the dots when there are more) and the modulation
/// sources as chips with their family's bar on two rows, each a source dragged onto a
/// number.
#[allow(clippy::too_many_arguments)]
fn bands(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ModulusInk,
    face: &mut Face,
    track: TrackId,
    spec: &NativeSpec,
) {
    use cantus_core::inst::modulation::{self as md, MACRO_KEYS};
    let ctx = ui.ctx().clone();
    let k = m.k;
    let shown = crate::views::inst::frame::macros_shown(spec);
    let names = crate::views::inst::frame::macro_names(spec, &shown);
    let label_words = cond(11.5, p.label, 0.05, true);
    let widths: Vec<f32> = names
        .iter()
        .map(|n| tw(&ctx, s, m, &label_words, Src::Str(n)))
        .collect();
    let places = macro_pages(&widths);
    let pages = places.len().max(1);
    face.macro_page = face.macro_page.min(pages - 1);
    let hits = &mut face.hits;
    if !app.inst.macros_closed {
        with_brush(ui.painter(), |b| {
            band_plate(b, m, p, 8.0, 300.0);
            stripe(b, s, m, p, (18.0, 556.0), "shell.macros", 12.0, None);
        });
        hits.note("macros.band", m.r(8.0, 534.0, 292.0, 56.0));
        menu_key(app, ui, m, p, hits, (19.0, 573.0), "macros");
        if pages > 1 {
            for (j, word) in ["\u{2039}", "\u{203a}"].into_iter().enumerate() {
                let r = m.r(42.0 + j as f32 * 15.0, 565.0, 13.0, 15.0);
                let tip = crate::i18n::tf(
                    "face.modulus.macro_page",
                    &[
                        ("n", &(face.macro_page + 1).to_string()),
                        ("of", &pages.to_string()),
                    ],
                );
                let resp = press(
                    ui,
                    egui::Id::new(("modulus-algo-page", track.0, j)),
                    r,
                    &t("shell.macros"),
                    &tip,
                );
                let st = State::of(&resp, false);
                with_brush(ui.painter(), |b| {
                    let c = if st.hovered { p.acc } else { p.dim };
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
        let on_page = places.get(face.macro_page).cloned().unwrap_or_default();
        for (at, cx, room) in on_page {
            let (mi, label) = (shown[at], &names[at]);
            let key: &'static str = MACRO_KEYS[mi];
            let words = fitted_to(&ctx, s, m, label_words, Src::Str(label), room, 0.8);
            hits.note(
                format!("macro_knob.{mi}"),
                m.r(cx - KNOB_R, 536.0, 2.0 * KNOB_R, 52.0),
            );
            with_brush(ui.painter(), |b| {
                put(
                    b,
                    s,
                    m,
                    words,
                    (cx + 28.0, 558.0),
                    room + 2.0,
                    Align2::LEFT_CENTER,
                    label,
                );
            });
            let rect = m.r(cx - 22.0, 536.7, 50.0 + room, 44.0);
            let text = m.r(cx + 28.0, 561.7, room, 16.0);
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
                    c: m.p(cx, 562.0),
                    r: m.s(20.0),
                    text,
                },
            );
            // Its name is the source: drag it onto a number to modulate it with the macro.
            crate::views::inst::frame::drag_source(ui, m.r(cx + 28.0, 548.0, room, 13.0), key);
        }
    }
    if !app.inst.mods_closed {
        with_brush(ui.painter(), |b| {
            band_plate(b, m, p, 306.0, 1032.0);
            stripe(b, s, m, p, (316.0, 556.0), "shell.modulation", 11.5, None);
        });
        menu_key(app, ui, m, p, hits, (317.0, 573.0), "mods");
        let tags: Vec<&'static str> = spec
            .kind
            .sources()
            .iter()
            .copied()
            .filter(|t| !t.starts_with("macro") && md::source(t).is_some())
            .collect();
        let (x0, per) = (414.0, 8usize);
        let cw = (1028.0 - x0) / per as f32;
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
                b.rrect(r, 3.0 * k, Fill::Solid(mix(g, p.white, 0.05)));
                b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.edge);
                b.rrect(m.r(x + 4.0, y + 4.0, 2.6, 13.0), k, Fill::Solid(hue));
                let room = cw - 22.0 - if count > 0 { 10.0 } else { 0.0 };
                let size = [11.5, 11.0, 10.5]
                    .into_iter()
                    .find(|z| {
                        tw(&ctx, s, m, &cond(*z, p.ink, 0.02, false), Src::Str(&word)) <= room
                    })
                    .unwrap_or(10.5);
                put(
                    b,
                    s,
                    m,
                    cond(size, p.ink, 0.02, false),
                    (x + 12.0, y + 15.0),
                    room + 2.0,
                    Align2::LEFT_CENTER,
                    &word,
                );
                if count > 0 {
                    let n = count.min(9).to_string();
                    put(
                        b,
                        s,
                        m,
                        mono(10.5, p.dim),
                        (x + cw - 11.0, y + 15.0),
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

/// The docked keyboard as the board draws it (C2 … C7): its slip, the teal bar over the
/// keys, the keys sounding lit (held, or the note the engine plays), its octaves named;
/// click to play (lower on a key is louder), drag across to play a run — as the frame's
/// keyboard.
#[allow(clippy::too_many_arguments)]
fn keyboard(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ModulusInk,
    hits: &mut Hits,
    track: TrackId,
    y: f32,
    sounding: Option<u8>,
) {
    use crate::views::inst::{key_at, KEYBOARD_RANGE};
    let k = m.k;
    let (lo, hi) = KEYBOARD_RANGE;
    let (x0, x1, h) = (8.0, 1032.0, 52.0);
    let slip = m.r(x0, y, x1 - x0, h);
    let keys = m.r(x0 + 4.0, y + 5.0, x1 - x0 - 8.0, h - 8.0);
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
            mix(p.case, p.black, 0.25)
        };
        b.rrect(slip, 5.0 * k, Fill::Solid(ground));
        b.rrect(
            m.r(x0 + 4.0, y + 2.0, x1 - x0 - 8.0, 3.0),
            k,
            Fill::Solid(p.acc_d),
        );
        for (i, n) in whites.iter().enumerate() {
            let r = Rect::from_min_size(
                pos2(keys.left() + i as f32 * wk + 0.5 * k, keys.top()),
                vec2(wk - k, keys.height()),
            );
            // A light room's accent is deep: the lit key paler under its name (4.5:1).
            let fill = if lit.contains(n) && p.light {
                Fill::V(mix(p.acc, p.white, 0.4), mix(p.acc, p.white, 0.16))
            } else if lit.contains(n) {
                Fill::V(mix(p.acc, p.white, 0.3), p.acc)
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
            put(
                b,
                s,
                m,
                sans(11.0, ink, on),
                (x, y + 5.0 + h - 8.0 - 5.0),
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
        egui::Id::new(("modulus-algo-keys", track.0)),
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

/// The algorithm in the editor's body `area`: the board whole, keyboard and bands included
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
    use cantus_dsp::modulus::tel;
    let p = pal();
    let mut face = std::mem::take(&mut app.inst.fm.algo);
    face.hits = Hits::default();
    let tele = app.inst_telemetry();
    let sounding = tele[crate::views::inst::TEL_VOICES] > 0.0 && tele[tel::KEY] > 0.0;
    let keys = crate::views::inst::keyboard_shown(app);
    let band_row = !(app.inst.macros_closed && app.inst.mods_closed);
    let h = WINDOW.1 - if keys { 0.0 } else { 62.0 } - if band_row { 0.0 } else { 66.0 };
    let m = Map::instrument(area, WINDOW.0, h);
    with_brush(ui.painter(), |b| {
        b.rect(area, Fill::Solid(p.case));
        matte(b, &m, &p, (8.0, 34.0, 562.0, 494.0), 6.0);
        matte(b, &m, &p, (576.0, 34.0, 456.0, 494.0), 6.0);
    });
    head(app, ui, s, &m, &p, &mut face.hits, track, spec);
    let live = glass::Live { sounding, tele };
    glass::screen(app, ui, s, &m, &p, &mut face, track, spec, &live);
    easy(app, ui, s, &m, &p, &mut face.hits, track, spec);
    lower(app, ui, s, &m, &p, &mut face.hits, track, spec);
    if band_row {
        bands(app, ui, s, &m, &p, &mut face, track, spec);
    }
    if keys {
        let y = if band_row { 600.0 } else { 534.0 };
        let lit = sounding.then(|| tele[tel::KEY].round().clamp(0.0, 127.0) as u8);
        keyboard(app, ui, s, &m, &p, &mut face.hits, track, y, lit);
    }
    app.inst.fm.algo = face;
}
