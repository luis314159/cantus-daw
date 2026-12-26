//! Unda as **the frame pulled out** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces5/unda-A.png`, «Sacar el cuadro», its Paper and Night boards and the
//! Warp, Partes and Grana boards): deep indigo glass, the table glowing cyan on phosphor, a
//! magenta second voice. One rule of colour: cyan is what you set, magenta what sounds now.
//!
//! - **The column** at the left: the three oscillators as tabs (each its switch, its table,
//!   its frame and the cycle it plays drawn small; the chosen one a tab open onto the glass),
//!   Position as one big ring with its frame written inside (and the frame the newest voice
//!   plays, when it moves), then Warp 1, Warp 2, Detune and Level — or the engine's own four
//!   (Partes: Tilt, Odd / even, Stretch, Level; Grana: Density, Length, Spray, Level).
//! - **The glass**: the chosen oscillator's table, its frames in perspective, the frame set
//!   in cyan and the one sounding in magenta pulled to the front as one large cycle after
//!   its warps (dashed: before them). With Partes, the partials where they sound and the
//!   harmonics they left; with Grana, the cloud of grains over time by the engine's own
//!   scheduler — «Partials | Table» or «Grains | Table» brings the table back.
//! - **The strip**: filter 1 (its curve by the DSP's own law, the newest voice's cutoff over
//!   it) and the amplifier's envelope (by its curve law, the newest voice's level beside it).
//! - **The bands**: the macros and the modulation sources as chips in their family's colour.
//!
//! What moves a control is named beside it by its source's own chip and drawn as one arc in
//! that colour (a macro only while it stands off zero). Every knob is the kit's cell (drag,
//! wheel, keys, double-click to its default, typing, its menu, learn, a source dropped on
//! it); the glass scrubs the position, the filter's curve drags cutoff and resonance, the
//! envelope's corners drag — one undo step a gesture. What sounds comes from the engine's
//! report (`inst::wavetable::tel`); nothing moves unless it does. *Classic* in the ⋯ menu
//! keeps the Play view of cards (`unit_views`: `{"unda": "classic"}`).

#[path = "wavetable_front_glass.rs"]
mod glass;
#[path = "wavetable_front_strip.rs"]
mod strip;

use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{UndaInk, UndaPal, UNDA_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, Function, State, Style};
use crate::views::fx::board::{self as bd, Map, Words};
use crate::views::fx::{controls, unit_view};
use cantus_core::{NativeSpec, TrackId};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};

/// Unda in the settings' unit views.
pub const UNIT: &str = "unda";
/// The view id of the frame face.
pub const NEW: &str = "frame";
/// The window the board was drawn on (its header the instrument shell's 28 points).
pub const WINDOW: (f32, f32) = (1040.0, 680.0);
/// The keyboard the board draws: C2 to C7.
pub const KEYS: (u8, u8) = (36, 96);

/// Whether the Play view shows the frame face (not *Classic*, and units wear their faces).
pub fn on() -> bool {
    !unit_view::face::classic(UNIT)
}

/// What the glass shows.
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum Picture {
    #[default]
    None,
    /// The table's frames in perspective, the cycle pulled out in front.
    Table,
    /// The table's frames laid flat over one another (2D).
    Flat,
    /// Partes: the partials where they sound.
    Partials,
    /// Grana: the grains over time.
    Grains,
}

/// Where the face drew its parts last frame (tests point at them).
#[derive(Clone, Debug)]
pub struct Hits {
    /// The glass (inside its edge) and the keyboard.
    pub glass: Rect,
    pub keyboard: Rect,
    /// Each control drawn: its name (a parameter's key, `tab.N`, `power.N`, `view.N`, a
    /// menu's `table.*` / `type.*`, a band's `menu.*`, a source's `src.*`) and rect.
    pub controls: Vec<(String, Rect)>,
    /// The words the face reads (a key and its text).
    pub values: Vec<(String, String)>,
    /// What the glass drew.
    pub picture: Picture,
    /// The frame (0-based) the newest voice plays, drawn in magenta; `None` at rest.
    pub sounding: Option<usize>,
    /// Partes: each partial drawn, (its ratio to the fundamental, its level in dB).
    pub partials: Vec<(f32, f32)>,
    /// Grana: the grains drawn over the glass's three seconds.
    pub grains: usize,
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
            picture: Picture::None,
            sounding: None,
            partials: Vec::new(),
            grains: 0,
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

    /// The text the face read for `key`.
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

/// A cell's own way of writing its value.
pub(super) type Fmt<'a> = &'a dyn Fn(f32, &mut String);

/// What the face keeps between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    /// Per oscillator: Partes or Grana shows its table instead of its own picture.
    pub table: [bool; 3],
    /// The macros' page (two to a page).
    pub macro_page: usize,
    /// The modulation sources' page, where their columns cannot all stand at the board's 11.
    pub mod_page: usize,
    /// The envelope's corner being dragged (0 A, 1 D·S, 2 R).
    pub corner: Option<usize>,
}

/// The palette for the theme as installed.
fn pal() -> UndaInk {
    UndaPal::pick(&UNDA_ROOMS, &crate::kit::tokens::current())
}

/// What the face draws with: the style, the board's map, the palette, the night's share.
pub(super) struct Cx<'a> {
    pub s: &'a Style,
    pub m: Map,
    pub p: UndaInk,
    pub night: f32,
    pub track: TrackId,
    /// A voice of this instrument sounds (the engine says so).
    pub sounding: bool,
    pub tele: cantus_engine::Telemetry,
}

// ---- words ---------------------------------------------------------------------------------

/// Words at `size` in `color`: the board's 600 is SemiBold, its 500 Regular.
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

/// The mono figures at the board's 600, in Plex Mono SemiBold (an oscillator's number, a
/// source's routed count).
pub(super) fn mono_bold(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_semibold()
}

/// The skin's lettering: tracked capitals, semi-bold, condensed (the board's `head`).
pub(super) fn head_words(size: f32, color: Color32) -> Words {
    let mut w = Words::new(size, color);
    w.face = Some((Weight::SemiBold, true));
    w.caps = true;
    w.spacing = size * 0.14;
    w
}

/// The chips' condensed semi-bold.
pub(super) fn cond(size: f32, color: Color32) -> Words {
    let mut w = Words::new(size, color);
    w.face = Some((Weight::SemiBold, true));
    w.spacing = size * 0.03;
    w
}

/// `text` with its spaces made no-break ones: a number and its unit set whole.
pub(super) fn nb(text: &str) -> String {
    text.replace(' ', "\u{a0}")
}

/// A number's minus as the boards write it (U+2212).
pub(super) fn minus(text: &str) -> String {
    text.replace('-', "\u{2212}")
}

/// `words`' width on the board, in board points.
pub(super) fn tw(ctx: &egui::Context, s: &Style, m: &Map, words: &Words, src: Src<'_>) -> f32 {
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
pub(super) fn fitted(
    ctx: &egui::Context,
    s: &Style,
    m: &Map,
    words: Words,
    src: Src<'_>,
    room: f32,
) -> Words {
    let mut w = words;
    let least = words.size * 0.9;
    while w.size > least && tw(ctx, s, m, &w, src) > room {
        w.size = (w.size - 0.25).max(least);
    }
    w
}

/// `key`'s word, or its short form where the whole one is wider than `w` board points.
pub(super) fn fit_word(
    ctx: &egui::Context,
    s: &Style,
    m: &Map,
    words: &Words,
    key: &str,
    w: f32,
) -> String {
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
pub(super) fn press(
    ui: &mut egui::Ui,
    id: egui::Id,
    r: Rect,
    name: &str,
    tip: &str,
) -> egui::Response {
    let resp = ui.interact(r, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, tip, Caps::NONE);
    }
    resp
}

/// Words on the board at baseline `y`, `w` points of room.
#[allow(clippy::too_many_arguments)]
pub(super) fn put(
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
pub(super) fn line(b: &mut Brush, m: &Map, a: (f32, f32), z: (f32, f32), w: f32, color: Color32) {
    b.segment(m.p(a.0, a.1), m.p(z.0, z.1), w * m.k, color, false);
}

// ---- the case, the plates, the glass ---------------------------------------------------------

/// The case: its ground lit from the top, a faint sheen over its first 200 points.
fn case(b: &mut Brush, area: Rect, m: &Map, p: &UndaInk) {
    b.rect(area, Fill::V(p.case_hi, p.case));
    let top = m.p(0.0, 28.0).y;
    let sheen = Rect::from_min_max(
        pos2(area.left(), top.max(area.top())),
        pos2(area.right(), (top + 200.0 * m.k).min(area.bottom())),
    );
    let a = if p.light { 0.3 } else { 0.05 };
    b.rect(
        sheen,
        Fill::V(with_alpha(p.white, a), with_alpha(p.white, 0.0)),
    );
}

/// A plate (board rect, radius `r`): its shadow, a face lit from above, its edge, a lit top
/// line.
pub(super) fn plate(
    b: &mut Brush,
    m: &Map,
    p: &UndaInk,
    (x, y, w, h): (f32, f32, f32, f32),
    r: f32,
) {
    let k = m.k;
    let rect = m.r(x, y, w, h);
    b.rrect(
        rect.translate(vec2(0.0, 2.0 * k)),
        r * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    let stops = [
        (0.0, mix(p.plate, p.white, 0.06)),
        (0.4, p.plate),
        (1.0, mix(p.plate, p.black, 0.07)),
    ];
    b.rrect(rect, r * k, Fill::Stops(&stops));
    b.rrect_stroke(rect, r * k, k, p.plate_edge);
    let lit = if p.light { 0.8 } else { 0.14 };
    line(
        b,
        m,
        (x + r, y + 1.0),
        (x + w - r, y + 1.0),
        0.9,
        with_alpha(p.white, lit),
    );
}

/// A section's name: a cyan bar, then tracked capitals (Plate::Stripe). `bar` leaves the
/// bar out (a power switch stands there).
#[allow(clippy::too_many_arguments)]
pub(super) fn head(
    b: &mut Brush,
    ctx: &egui::Context,
    cx: &Cx<'_>,
    (x, y): (f32, f32),
    ink: Color32,
    bar: Option<Color32>,
    src: Src<'_>,
) -> f32 {
    let (s, m) = (cx.s, &cx.m);
    let x = if let Some(c) = bar {
        b.rrect(m.r(x, y - 10.0, 3.0, 12.0), 1.5 * m.k, Fill::Solid(c));
        x + 9.0
    } else {
        x
    };
    let wd = head_words(11.5, ink);
    let w = tw(ctx, s, m, &wd, src);
    wd.put(b, s, m, (x, y), w + 6.0, Align2::LEFT_CENTER, src);
    w
}

/// The glass (board corners): its shadow, its edge, its dark ground; at night the light
/// from within, a cyan bloom about `bloom` (centre x, y and radius as fractions). Returns
/// its inside (screen).
pub(super) fn glass_frame(
    b: &mut Brush,
    cx: &Cx<'_>,
    (x0, y0, x1, y1): (f32, f32, f32, f32),
    r: f32,
    bloom: (f32, f32, f32),
) -> Rect {
    let (m, p) = (&cx.m, &cx.p);
    let k = m.k;
    let outer = m.r(x0, y0, x1 - x0, y1 - y0);
    b.rrect(
        outer.translate(vec2(0.0, 2.0 * k)),
        r * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    b.rrect(outer, r * k, Fill::Solid(p.gl_edge));
    let inner = outer.shrink(1.5 * k);
    b.rrect(inner, (r - 1.5).max(1.0) * k, Fill::Solid(p.gl));
    if cx.night > 0.0 {
        let c = pos2(
            inner.left() + inner.width() * bloom.0,
            inner.top() + inner.height() * bloom.1,
        );
        let side = inner.width().max(inner.height()) * bloom.2;
        b.radial(
            inner.shrink(2.0 * k),
            c,
            vec2(side, side),
            &[
                (0.0, with_alpha(p.cy, 0.10 * cx.night)),
                (0.6, with_alpha(p.cy, 0.03 * cx.night)),
                (1.0, with_alpha(p.cy, 0.0)),
            ],
            16,
        );
    }
    inner
}

// ---- modulation: what moves a control --------------------------------------------------------

/// A modulation source's family colour, as its chip's bar (darker on Paper).
pub(super) fn source_hue(p: &UndaInk, tag: &str) -> Color32 {
    let pick = |lit: Color32, dark: Color32| if p.light { dark } else { lit };
    match crate::views::inst::frame::source_family(tag) {
        Function::Dynamics => pick(p.src_env, p.src_env_p),
        Function::Mod => pick(p.src_lfo, p.src_lfo_p),
        Function::Space => pick(p.src_mpe, p.src_mpe_p),
        Function::Output => pick(p.src_ctl, p.src_ctl_p),
        _ => pick(p.src_note, p.src_note_p),
    }
}

/// One source moving a control: its reach on the knob's turn (`lo` … `hi`), its colour,
/// its tag and its depth.
#[derive(Clone, Debug)]
pub(super) struct Mover {
    pub lo: f32,
    pub hi: f32,
    pub hue: Color32,
    pub tag: String,
    pub amount: f32,
    pub bipolar: bool,
}

/// What moves `key` (its knob at turn `v`): every connection that is on — a macro only
/// while it stands off zero, as its reach would otherwise be an arc nothing explains.
pub(super) fn movers(spec: &NativeSpec, p: &UndaInk, key: &str, v: f32) -> Vec<Mover> {
    use cantus_core::inst::modulation::{connections, source};
    connections(spec)
        .filter(|c| c.on && c.dst == key && c.amount != 0.0)
        .filter(|c| !c.src.starts_with("macro") || spec.get(c.src).abs() > 1e-4)
        .map(|c| {
            let bipolar = source(c.src).is_some_and(|s| s.bipolar);
            let (lo, hi) = if bipolar {
                (v - c.amount.abs(), v + c.amount.abs())
            } else {
                (v.min(v + c.amount), v.max(v + c.amount))
            };
            Mover {
                lo: lo.clamp(0.0, 1.0),
                hi: hi.clamp(0.0, 1.0),
                hue: source_hue(p, c.src),
                tag: c.src.to_string(),
                amount: c.amount,
                bipolar,
            }
        })
        .collect()
}

/// A depth as a chip writes it: `±25 %` (a source that swings both ways), `+15 %`, `−30 %`.
pub(super) fn depth_text(m: &Mover) -> String {
    let pc = (m.amount.abs() * 100.0).round();
    if m.bipolar {
        format!("\u{b1}{pc:.0}\u{a0}%")
    } else if m.amount < 0.0 {
        format!("\u{2212}{pc:.0}\u{a0}%")
    } else {
        format!("+{pc:.0}\u{a0}%")
    }
}

/// The source's own chip, as the Modulation row draws it (`x`, `y` its top left on the
/// board, 18 tall): its colour's bar, its name, and its depth after it when `amount`.
/// Returns its width.
#[allow(clippy::too_many_arguments)]
pub(super) fn tag_chip(
    b: &mut Brush,
    ctx: &egui::Context,
    cx: &Cx<'_>,
    (x, y): (f32, f32),
    tag: &str,
    hue: Color32,
    amount: Option<&str>,
) -> f32 {
    let (s, m, p) = (cx.s, &cx.m, &cx.p);
    let name = crate::views::inst::frame::source_label(tag);
    let nw = tw(ctx, s, m, &cond(11.0, p.ink), Src::Str(&name));
    let aw = amount.map_or(0.0, |a| {
        5.0 + tw(ctx, s, m, &sans(11.0, p.dim, false), Src::Str(a))
    });
    let w = chip_width(nw, aw);
    let k = m.k;
    b.rrect(m.r(x, y, w, 18.0), 4.0 * k, Fill::Solid(p.chip));
    b.rrect_stroke(m.r(x, y, w, 18.0), 4.0 * k, 0.8 * k, p.plate_edge);
    b.rrect(m.r(x + 3.0, y + 3.2, 2.6, 11.6), 1.3 * k, Fill::Solid(hue));
    put(
        b,
        s,
        m,
        cond(11.0, p.ink),
        (x + 9.0, y + 13.0),
        nw + 4.0,
        Align2::LEFT_CENTER,
        &name,
    );
    if let Some(a) = amount {
        put(
            b,
            s,
            m,
            sans(11.0, p.dim, false),
            (x + 14.0 + nw, y + 13.0),
            aw + 2.0,
            Align2::LEFT_CENTER,
            a,
        );
    }
    w
}

/// A chip's width for a name `nw` and a depth `aw` wide (both board points).
pub(super) fn chip_width(nw: f32, aw: f32) -> f32 {
    13.0 + nw + aw + 6.0
}

/// The chip's width for `tag` and `amount`, measured.
pub(super) fn chip_need(ctx: &egui::Context, cx: &Cx<'_>, tag: &str, amount: Option<&str>) -> f32 {
    let (s, m, p) = (cx.s, &cx.m, &cx.p);
    let name = crate::views::inst::frame::source_label(tag);
    let nw = tw(ctx, s, m, &cond(11.0, p.ink), Src::Str(&name));
    let aw = amount.map_or(0.0, |a| {
        5.0 + tw(ctx, s, m, &sans(11.0, p.dim, false), Src::Str(a))
    });
    chip_width(nw, aw)
}

// ---- the rings -------------------------------------------------------------------------------

/// How a ring is drawn: its track's width, where its tick runs (fractions of the radius).
#[derive(Copy, Clone, Debug)]
pub(super) struct RingLook {
    pub sw: f32,
    pub tick: (f32, f32),
    /// No track, no notch (a macro's knob in its band).
    pub bare: bool,
}

/// A value ring (KnobShape::Arc as the board paints it): a flat disc inside its rim, the
/// track round the full travel with the value's arc from the default, the default's notch
/// where it is not an end; outside, one thin arc per source that moves it, in its colour;
/// the magenta dot where it stands now (`live`). `v`, `def`, `live` are turns 0 … 1.
#[allow(clippy::too_many_arguments)]
pub(super) fn ring_paint(
    b: &mut Brush,
    k: f32,
    p: &UndaInk,
    c: Pos2,
    r: f32,
    (v, def): (f32, f32),
    look: RingLook,
    arcs: &[(f32, f32, Color32)],
    live: Option<f32>,
    hovered: bool,
) {
    use crate::kit::board::{ang, at};
    let rim = if hovered {
        mix(p.rim, p.acc, 0.6)
    } else {
        p.rim
    };
    b.circle(c, r, Fill::Solid(p.body));
    b.circle(c, r - 2.4 * k, Fill::V(mix(p.body, p.white, 0.07), p.body));
    b.circle_stroke(c, r, 1.3 * k, rim);
    let sw = look.sw * k;
    let rr = r + 3.6 * k;
    if !look.bare {
        b.arc(c, rr, ang(0.0), ang(1.0), sw, p.track, true);
        if (v - def).abs() > 1e-3 {
            b.arc(c, rr, ang(v.min(def)), ang(v.max(def)), sw, p.acc, true);
        }
        if def > 0.01 && def < 0.99 {
            let a = ang(def);
            b.segment(
                at(c, rr + sw * 0.5 + 0.4 * k, a),
                at(c, rr + sw * 0.5 + 3.4 * k, a),
                2.4 * k,
                p.label,
                false,
            );
        }
    }
    let out = if look.bare {
        r + 2.0 * k
    } else {
        rr + sw * 0.5
    };
    for (i, (lo, hi, hue)) in arcs.iter().enumerate() {
        if hi - lo > 1e-3 {
            let ra = out + 2.9 * k + i as f32 * 3.6 * k;
            b.arc(c, ra, ang(*lo), ang(*hi), 1.9 * k, *hue, true);
        }
    }
    let a = ang(v);
    b.segment(
        at(c, r * look.tick.0, a),
        at(c, r * look.tick.1, a),
        (r * 0.05).max(2.2 * k),
        p.tick,
        true,
    );
    if let Some(l) = live {
        let d = at(c, rr, ang(l.clamp(0.0, 1.0)));
        b.circle(d, 4.8 * k, Fill::Solid(p.body));
        b.circle(d, 4.2 * k, Fill::Solid(p.snd));
    }
}

/// A time as the board writes it: three figures, milliseconds under a second.
fn secs(v: f32, b: &mut String) {
    use std::fmt::Write as _;
    let _ = if v >= 1.0 {
        write!(b, "{v:.2} s")
    } else if v >= 0.1 {
        write!(b, "{:.0} ms", v * 1000.0)
    } else {
        write!(b, "{:.2} ms", v * 1000.0)
    };
}

/// A number's reading as the face writes it (the classic cells' words, with the board's
/// figures where it shows one more: `+3.5 %`, `25.0 Hz`, `40.0 ms`, `1.00 ms`).
pub(super) fn write_value(key: &str, unit: &str, x: f32, b: &mut String) {
    use std::fmt::Write as _;
    let field = key.rsplit('.').next().unwrap_or(key);
    let tail = |k: &str| key.ends_with(k);
    match field {
        _ if key.starts_with("macro") => {
            let _ = write!(b, "{:.0} %", x * 100.0);
        }
        "amt" if tail("warp1.amt") || tail("warp2.amt") => {
            let _ = write!(b, "{:.0} %", x * 100.0);
        }
        "level" | "drive" => super::db_text(x, b),
        "tilt" => super::engines::tilt_text(x, b),
        "oddeven" => super::engines::oddeven_text(x, b),
        "stretch" => {
            let _ = write!(b, "{:+.1} %", x * 100.0);
        }
        "density" if x < 100.0 => {
            let _ = write!(b, "{x:.1} Hz");
        }
        "spray" if x < 0.1 => {
            let _ = write!(b, "{:.1} ms", x * 1000.0);
        }
        "a" | "d" | "r" if key.starts_with("env") => secs(x, b),
        _ => super::parts::house(x, unit, false, b),
    }
    if b.contains('-') {
        *b = minus(b);
    }
}

/// How a number of the face is drawn.
#[derive(Copy, Clone, Debug)]
pub(super) enum Look {
    /// A ring (centre and radius on screen) with its reading under it, centred at `x` on the
    /// baseline `y` (board), `size` its figures' size.
    Ring {
        c: Pos2,
        r: f32,
        look: RingLook,
        value: (f32, f32, f32),
        live: Option<f32>,
    },
    /// The hero: its reading is the caller's (inside it); typing opens over its middle.
    Hero {
        c: Pos2,
        r: f32,
        look: RingLook,
        live: Option<f32>,
    },
    /// A macro's knob in its band, its value written beside it at `text` (screen).
    Macro { c: Pos2, r: f32, text: Rect },
}

/// The figures and their unit centred at `x` on baseline `y` (board): the number in the
/// mono, its unit after it, 3 points apart, in the dim sans.
#[allow(clippy::too_many_arguments)]
pub(super) fn reading(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &UndaInk,
    (x, y, size): (f32, f32, f32),
    text: &str,
    ink: Color32,
) {
    let ctx = b.ctx().clone();
    let text = minus(text);
    let (num, unit) = bd::split(&text);
    let nw = tw(&ctx, s, m, &mono(size, ink), Src::Str(num));
    let uw = if unit.is_empty() {
        -3.0
    } else {
        tw(&ctx, s, m, &sans(11.0, p.dim, false), Src::Str(unit))
    };
    let x0 = x - (nw + 3.0 + uw) * 0.5;
    put(
        b,
        s,
        m,
        mono(size, ink),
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
            (x0 + nw + 3.0, y),
            uw + 4.0,
            Align2::LEFT_CENTER,
            unit,
        );
    }
}

/// The typing field of a cell `w` board points wide: its bottom 17 points.
fn under_of(r: Rect, w: f32) -> Rect {
    let k = r.width() / w;
    Rect::from_min_max(pos2(r.left(), r.bottom() - 17.0 * k), r.max)
}
fn under_84(r: Rect, _: &Style) -> Rect {
    under_of(r, 84.0)
}
fn under_68(r: Rect, _: &Style) -> Rect {
    under_of(r, 68.0)
}
/// The hero's typing field: over its middle (its rect 150 points square).
fn hero_value(r: Rect, _: &Style) -> Rect {
    let k = r.width() / 150.0;
    Rect::from_center_size(r.center(), vec2(84.0, 26.0) * k)
}
/// A macro's typing field: its value's line beside the knob (its rect 130 × 44).
fn macro_value(r: Rect, _: &Style) -> Rect {
    let k = r.height() / 44.0;
    Rect::from_min_size(
        pos2(r.left() + 46.0 * k, r.top() + 22.0 * k),
        vec2(80.0, 16.0) * k,
    )
}

/// A number of the instrument at `r` (screen): the kit's cell under it (drag, wheel, keys,
/// double-click to its default, Ctrl+click or its menu to type, its menu's automation,
/// modulation and learn, a source dropped on it), drawn as the board draws it; one undo step
/// per gesture. `arcs` are what moves it (its movers' reach); its reading is noted for the
/// tests. `wide` names the cell's board width (84 in the column, 68 in the strip).
#[allow(clippy::too_many_arguments)]
pub(super) fn number(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    cx: &Cx<'_>,
    hits: &mut Hits,
    spec: &NativeSpec,
    key: &str,
    r: Rect,
    look: Look,
    arcs: &[(f32, f32, Color32)],
    fmt: Option<Fmt<'_>>,
) -> egui::Response {
    let (s, m, p) = (cx.s, &cx.m, &cx.p);
    let track = cx.track;
    let Some(info) = spec.kind.param(key) else {
        return ui.allocate_rect(r, Sense::hover());
    };
    let (min, max, def, log) = (info.min, info.max, info.default, info.logarithmic);
    let mut v = spec.get(key);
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
    let name = t(info.label_key);
    let (pkey, unit) = (info.key, info.unit);
    let fmt_fn = move |x: f32, b: &mut String| match fmt {
        Some(f) => f(x, b),
        None => write_value(pkey, unit, x, b),
    };
    let mut text = String::new();
    fmt_fn(v, &mut text);
    hits.read(key, text.replace('\u{a0}', " "));
    let k = m.k;
    // The track's modulators (ADR 0057) after the instrument's own movers.
    let all: Vec<(f32, f32, Color32)> = arcs.to_vec();
    let paint = |b: &mut Brush, _rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        let kv = bd::look(l).map_or(0.0, |kl| kl.value);
        let kd = bd::look(l).map_or(0.0, |kl| kl.default);
        let mut arcs = all.clone();
        for (depth, col) in &mod_rings[..w.n] {
            let (a, z) = (kv, (kv + depth).clamp(0.0, 1.0));
            arcs.push((a.min(z), a.max(z), *col));
        }
        let (c, r, out) = match look {
            Look::Ring {
                c,
                r,
                look,
                value,
                live,
            } => {
                ring_paint(b, k, p, c, r, (kv, kd), look, &arcs, live, st.hovered);
                reading(b, s, m, p, value, l.value, p.ink);
                (c, r, r + (look.sw + 3.6) * k)
            }
            Look::Hero { c, r, look, live } => {
                ring_paint(b, k, p, c, r, (kv, kd), look, &arcs, live, st.hovered);
                (c, r, r + (look.sw + 3.6) * k)
            }
            Look::Macro { c, r, text } => {
                let bare = RingLook {
                    sw: 0.0,
                    tick: (0.45, 0.85),
                    bare: true,
                };
                ring_paint(b, k, p, c, r, (kv, kd), bare, &arcs, None, st.hovered);
                let shown = nb(&minus(l.value));
                mono(12.0, p.ink).put_in(b, s, m.tk, text, egui::Align::Min, Src::Str(&shown));
                (c, r, r + 2.0 * k)
            }
        };
        let _ = r;
        if st.focused {
            let rr = out + 3.0 * k;
            focus_ring(
                b,
                Rect::from_center_size(c, egui::Vec2::splat(2.0 * rr)),
                rr,
                s,
            );
        }
    };
    let value: fn(Rect, &Style) -> Rect = match look {
        Look::Ring { .. } if r.width() / k > 76.0 => under_84,
        Look::Ring { .. } => under_68,
        Look::Hero { .. } => hero_value,
        Look::Macro { .. } => macro_value,
    };
    let mut cell = controls::Cell::new(v.clamp(min, max), min..=max, def.clamp(min, max))
        .log(log)
        .name(&name)
        .label(Src::Key(info.label_key))
        .format(&fmt_fn)
        .wheel(true)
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

/// The knob's turn for value `x` of `key` (its taper).
pub(super) fn turn(spec: &NativeSpec, key: &str, x: f32) -> f32 {
    let Some(info) = spec.kind.param(key) else {
        return 0.0;
    };
    let (lo, hi) = (info.min, info.max);
    if info.logarithmic && lo > 0.0 {
        ((x.max(lo) / lo).ln() / (hi / lo).ln()).clamp(0.0, 1.0)
    } else {
        ((x - lo) / (hi - lo)).clamp(0.0, 1.0)
    }
}

/// A knob cell as the board's `cell`: its label over it (baseline `top + 10`), the ring of
/// radius 20 centred at `top + 43`, its reading at `top + 78`. `label` names a face word
/// where the parameter's own is not the board's.
#[allow(clippy::too_many_arguments)]
pub(super) fn column_cell(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    cx: &Cx<'_>,
    hits: &mut Hits,
    spec: &NativeSpec,
    key: &str,
    (x, top): (f32, f32),
    label: Option<&str>,
) {
    let ctx = ui.ctx().clone();
    let (s, m, p) = (cx.s, &cx.m, &cx.p);
    let Some(info) = spec.kind.param(key) else {
        return;
    };
    let wd = sans(11.5, p.label, true);
    let word = fit_word(&ctx, s, m, &wd, label.unwrap_or(info.label_key), 88.0);
    let wd = fitted(&ctx, s, m, wd, Src::Str(&word), 88.0);
    with_brush(ui.painter(), |b| {
        put(
            b,
            s,
            m,
            wd,
            // 1.8 points over the board's 10 so a descender keeps 0.2 em clear of a ring's
            // default notch at the top (Odd / even, Detune) at every scale.
            (x, top + 8.2),
            92.0,
            Align2::CENTER_CENTER,
            &word,
        );
    });
    let v = turn(spec, key, spec.get(key));
    let arcs: Vec<(f32, f32, Color32)> = movers(spec, p, key, v)
        .iter()
        .map(|mv| (mv.lo, mv.hi, mv.hue))
        .collect();
    let c = m.p(x, top + 43.0);
    let rect = m.r(x - 42.0, top + 43.0 - 31.0, 84.0, 31.0 + 40.0);
    let look = Look::Ring {
        c,
        r: m.s(20.0),
        look: RingLook {
            sw: 3.4,
            tick: (0.42, 0.86),
            bare: false,
        },
        value: (x, top + 78.0, 12.5),
        live: None,
    };
    number(app, ui, cx, hits, spec, key, rect, look, &arcs, None);
}

/// A knob in the strip (the board's `row`): its label at `SY0 + 87`, the ring of radius 20
/// at `SY0 + 120`, its reading at `SY1 − 5` in 12-point figures; `live` the magenta dot.
#[allow(clippy::too_many_arguments)]
pub(super) fn strip_cell(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    cx: &Cx<'_>,
    hits: &mut Hits,
    spec: &NativeSpec,
    key: &str,
    x: f32,
    (label, room): (Option<&str>, f32),
    arcs: &[(f32, f32, Color32)],
    live: Option<f32>,
    fmt: Option<Fmt<'_>>,
) {
    let ctx = ui.ctx().clone();
    let (s, m, p) = (cx.s, &cx.m, &cx.p);
    let Some(info) = spec.kind.param(key) else {
        return;
    };
    let (y0, y1) = (strip::SY0, strip::SY1);
    let wd = sans(11.5, p.label, true);
    let word = fit_word(&ctx, s, m, &wd, label.unwrap_or(info.label_key), room);
    let wd = fitted(&ctx, s, m, wd, Src::Str(&word), room);
    with_brush(ui.painter(), |b| {
        put(
            b,
            s,
            m,
            wd,
            (x, y0 + 87.0),
            room + 4.0,
            Align2::CENTER_CENTER,
            &word,
        );
    });
    let c = m.p(x, y0 + 120.0);
    let rect = m.r(x - 34.0, y0 + 120.0 - 30.0, 68.0, y1 - (y0 + 90.0));
    let look = Look::Ring {
        c,
        r: m.s(20.0),
        look: RingLook {
            sw: 3.4,
            tick: (0.42, 0.86),
            bare: false,
        },
        value: (x, y1 - 5.0, 12.0),
        live,
    };
    number(app, ui, cx, hits, spec, key, rect, look, arcs, fmt);
}

// ---- the bands and the keyboard ----------------------------------------------------------------

/// The band's own ••• menu under its name: three round dots; it opens the editor's ⋯ menu
/// (what the editor shows, the face it wears).
fn menu_key(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    cx: &Cx<'_>,
    hits: &mut Hits,
    (x, y): (f32, f32),
    name: &str,
) {
    let (m, p) = (&cx.m, &cx.p);
    let k = m.k;
    let r = m.r(x - 4.0, y - 6.0, 26.0, 12.0);
    let id = egui::Id::new(("unda-front-menu", name));
    let resp = press(ui, id, r, &t("face.unda.menu"), &t("face.unda.menu_tip"));
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        let ink = if st.hovered { p.acc } else { p.dim };
        for i in 0..3 {
            let c = m.r(x + i as f32 * 6.5, y - 1.8, 3.6, 3.6);
            b.rrect(c, 1.8 * k, Fill::Solid(ink));
        }
        if st.focused {
            focus_ring(b, r, 3.0 * k, cx.s);
        }
    });
    if resp.clicked() {
        app.inst.popup = crate::views::inst::Popup::More;
        app.inst.popup_from = Some(r);
    }
    hits.note(format!("menu.{name}"), r);
}

/// The macros (two to a page, ‹ › beside the heading when there are more) and the
/// modulation sources as chips in their family's colour, each a source dragged onto a
/// number (the board's `bands`, y 562 … 610).
fn bands(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    cx: &Cx<'_>,
    face: &mut Face,
    spec: &NativeSpec,
    y: f32,
) {
    use cantus_core::inst::modulation::{self as md, MACRO_KEYS};
    let ctx = ui.ctx().clone();
    let (s, m, p) = (cx.s, &cx.m, &cx.p);
    let k = m.k;
    let h = 48.0;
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
    // The band as wide as its macros' names and readings need: the board's 266 for short
    // names, 330 for longer ones.
    let label_w = |n: &str| tw(&ctx, s, m, &sans(11.5, p.label, true), Src::Str(n));
    let read_w = |i: usize| {
        let mut b = String::new();
        write_value(MACRO_KEYS[i], "%", spec.get(MACRO_KEYS[i]), &mut b);
        tw(&ctx, s, m, &mono(12.0, p.ink), Src::Str(&b))
    };
    let need: Vec<f32> = on_page
        .iter()
        .map(|(i, n)| label_w(n).max(read_w(*i)))
        .collect();
    // The board's rule first (a first name of seven letters or more takes 330), then wider
    // still while a name would not fit.
    let long = on_page.first().is_some_and(|(_, n)| n.chars().count() >= 7);
    let mut split = if long { 330.0f32 } else { 266.0 };
    while split < 420.0 {
        let x2 = 110.0 + (split - 90.0) * 0.5;
        let first = need.first().is_none_or(|w| 135.0 + w <= x2 - 26.0);
        let last = need.len() < 2 || 25.0 + x2 + need[1] <= split - 16.0;
        let lone = need.len() != 1 || 135.0 + need[0] <= split - 16.0;
        if first && last && lone {
            break;
        }
        split += 2.0;
    }
    if app.inst.macros_closed {
        split = 12.0;
    }
    let step = (split - 90.0) * 0.5;
    if !app.inst.macros_closed {
        with_brush(ui.painter(), |b| {
            plate(b, m, p, (12.0, y, split - 18.0, h), 8.0);
            head(
                b,
                &ctx,
                cx,
                (22.0, y + 21.0),
                p.label,
                Some(p.acc),
                Src::Key("shell.macros"),
            );
        });
        menu_key(app, ui, cx, &mut face.hits, (31.0, y + 33.0), "macros");
        if pages > 1 {
            for (j, word) in ["\u{2039}", "\u{203a}"].into_iter().enumerate() {
                let r = m.r(56.0 + j as f32 * 16.0, y + 26.0, 14.0, 16.0);
                let tip = crate::i18n::tf(
                    "face.unda.macro_page",
                    &[
                        ("n", &(face.macro_page + 1).to_string()),
                        ("of", &pages.to_string()),
                    ],
                );
                let resp = press(
                    ui,
                    egui::Id::new(("unda-front-page", cx.track.0, j)),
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
                face.hits.note(format!("macro_page.{j}"), r);
            }
        }
        for (i, (mi, label)) in on_page.iter().enumerate() {
            let x = 110.0 + i as f32 * step;
            let key: &'static str = MACRO_KEYS[*mi];
            let room = if i == 0 && on_page.len() > 1 {
                step - 25.0 - 26.0
            } else {
                split - 16.0 - (x + 25.0)
            };
            let words = fitted(&ctx, s, m, sans(11.5, p.label, true), Src::Str(label), room);
            with_brush(ui.painter(), |b| {
                put(
                    b,
                    s,
                    m,
                    words,
                    (x + 25.0, y + h * 0.5 - 3.0),
                    room + 2.0,
                    Align2::LEFT_CENTER,
                    label,
                );
            });
            // Its name is the source: drag it onto a number to modulate it with the macro.
            let lr = m.r(x + 23.0, y + 8.0, room + 2.0, 16.0);
            crate::views::inst::frame::drag_source(ui, lr, key);
            let c = m.p(x, y + h * 0.5);
            let rect = m.r(x - 22.0, y + 2.0, 130.0, 44.0);
            // On the board's baseline (h/2 + 13), as its name is on its own.
            let text = bd::on_baseline(m, (x + 25.0, y + h * 0.5 + 13.0), room, 12.0);
            number(
                app,
                ui,
                cx,
                &mut face.hits,
                spec,
                key,
                rect,
                Look::Macro {
                    c,
                    r: m.s(20.0),
                    text,
                },
                &[],
                None,
            );
        }
    }
    if app.inst.mods_closed {
        return;
    }
    let x0 = split;
    with_brush(ui.painter(), |b| {
        plate(b, m, p, (x0, y, 1040.0 - 12.0 - x0, h), 8.0);
        head(
            b,
            &ctx,
            cx,
            (x0 + 10.0, y + 21.0),
            p.label,
            Some(p.acc),
            Src::Key("shell.modulation"),
        );
    });
    menu_key(app, ui, cx, &mut face.hits, (x0 + 19.0, y + 33.0), "mods");
    let tags: Vec<&'static str> = spec
        .kind
        .sources()
        .iter()
        .copied()
        .filter(|t| !t.starts_with("macro") && md::source(t).is_some())
        .collect();
    // The chips in columns of two, each column as wide as its longer word needs at the
    // board's 11 (hue bar 8, edge 4, a count's 10, the gap 4) and the slack shared out: the
    // words never shrink nor elide. Where the columns cannot all stand (a wide macros' band),
    // they go to pages, turned by the arrows under the head as the macros' are.
    let per = tags.len().div_ceil(2).max(1);
    let cx0 = x0 + 112.0;
    let avail = 1040.0 - 16.0 - cx0;
    let counts: Vec<usize> = tags
        .iter()
        .map(|t| md::connections(spec).filter(|c| c.src == *t).count())
        .collect();
    let word_w: Vec<f32> = tags
        .iter()
        .map(|t| {
            let label = crate::views::inst::frame::source_label(t);
            tw(&ctx, s, m, &cond(11.0, p.ink), Src::Str(&label))
        })
        .collect();
    let columns = |every: bool| -> Vec<f32> {
        (0..per)
            .map(|j| {
                [j, j + per]
                    .into_iter()
                    .filter(|&i| i < tags.len())
                    .map(|i| word_w[i] + 12.0 + if every || counts[i] > 0 { 10.0 } else { 0.0 })
                    .fold(0.0f32, f32::max)
                    + 4.0
            })
            .collect()
    };
    // A count's room kept on every chip while they all stand with it (no chip moves when a
    // source gains its first connection), else only where a count shows.
    let mut col_w = columns(true);
    if col_w.iter().sum::<f32>() > avail {
        col_w = columns(false);
    }
    let mut runs: Vec<std::ops::Range<usize>> = Vec::new();
    let (mut start, mut used) = (0usize, 0.0f32);
    for (j, w) in col_w.iter().enumerate() {
        if j > start && used + w > avail {
            runs.push(start..j);
            start = j;
            used = 0.0;
        }
        used += w;
    }
    runs.push(start..per);
    face.mod_page = face.mod_page.min(runs.len() - 1);
    if runs.len() > 1 {
        let pages = runs.len();
        for (j, word) in ["\u{2039}", "\u{203a}"].into_iter().enumerate() {
            let r = m.r(x0 + 44.0 + j as f32 * 16.0, y + 26.0, 14.0, 16.0);
            let tip = crate::i18n::tf(
                "face.unda.mod_page",
                &[
                    ("n", &(face.mod_page + 1).to_string()),
                    ("of", &pages.to_string()),
                ],
            );
            let resp = press(
                ui,
                egui::Id::new(("unda-front-mod-page", cx.track.0, j)),
                r,
                &t("shell.modulation"),
                &tip,
            );
            let st = State::of(&resp, false);
            with_brush(ui.painter(), |b| {
                let c = if st.hovered { p.acc } else { p.dim };
                sans(14.0, c, true).put_in(b, s, m.tk, r, egui::Align::Center, Src::Str(word));
            });
            if resp.clicked() {
                face.mod_page = if j == 0 {
                    (face.mod_page + pages - 1) % pages
                } else {
                    (face.mod_page + 1) % pages
                };
            }
            face.hits.note(format!("mod_page.{j}"), r);
        }
    }
    let run = runs[face.mod_page].clone();
    let extra = (avail - col_w[run.clone()].iter().sum::<f32>()) / run.len().max(1) as f32;
    let mut col_x = Vec::with_capacity(per);
    let mut xx = cx0;
    for (j, w) in col_w.iter().enumerate() {
        col_x.push(xx);
        if run.contains(&j) {
            xx += w + extra;
        }
    }
    for (i, tag) in tags.iter().enumerate() {
        let col = i % per;
        if !run.contains(&col) {
            continue;
        }
        let cw = col_w[col] + extra;
        let x = col_x[col];
        let yy = y + 2.8 + (i / per) as f32 * 22.0;
        let r = m.r(x, yy, cw - 4.0, 20.4);
        let label = crate::views::inst::frame::source_label(tag);
        let count = counts[i];
        let hue = source_hue(p, tag);
        let hovered = ui.rect_contains_pointer(r);
        with_brush(ui.painter(), |b| {
            let ground = if hovered {
                mix(p.chip, p.acc, 0.14)
            } else {
                p.chip
            };
            b.rrect(r, 4.0 * k, Fill::Solid(ground));
            b.rrect_stroke(r, 4.0 * k, 0.8 * k, p.plate_edge);
            b.rrect(m.r(x + 3.0, yy + 4.0, 2.6, 12.4), 1.3 * k, Fill::Solid(hue));
            // From the hue bar to 4 points short of the chip's edge (its count's room kept).
            let room = cw - 4.0 - 8.0 - 4.0 - if count > 0 { 10.0 } else { 0.0 };
            // The board's 11: the column was made wide enough for it.
            put(
                b,
                s,
                m,
                cond(11.0, p.ink),
                (x + 8.0, yy + 14.3),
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
                    mono_bold(11.0, p.acc),
                    (x + cw - 6.0, yy + 14.3),
                    10.0,
                    Align2::RIGHT_CENTER,
                    &n,
                );
            }
        });
        crate::views::inst::frame::drag_source(ui, r, tag);
        face.hits.note(format!("src.{tag}"), r);
    }
}

/// The key under `pos` on a keyboard of `lo ..= hi` drawn in `rect`: black keys first (they
/// sit on top).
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

/// The keys the engine sounds now (`tel::KEYS`: their count, then the keys).
fn sounding_keys(tele: &cantus_engine::Telemetry) -> Vec<u8> {
    use cantus_engine::inst::wavetable::tel;
    let n = (tele[tel::KEYS].max(0.0) as usize).min(tel::KEYS_MAX);
    tele[tel::KEYS + 1..tel::KEYS + 1 + n]
        .iter()
        .map(|k| k.round().clamp(0.0, 127.0) as u8)
        .collect()
}

/// The docked keyboard as the board draws it (C2 … C7): a dark slip, the keys sounding lit
/// (held, or played by the engine), its octaves named; click to play (lower on a key is
/// louder), drag across to play a run — as the frame's keyboard.
fn keyboard(app: &mut CantusApp, ui: &mut egui::Ui, cx: &Cx<'_>, hits: &mut Hits, y: f32) {
    let (s, m, p) = (cx.s, &cx.m, &cx.p);
    let track = cx.track;
    let k = m.k;
    let (lo, hi) = KEYS;
    let (x0, x1, h) = (12.0, 1028.0, 37.0);
    let slip = m.r(x0, y, x1 - x0, h);
    let keys = m.r(x0 + 4.0, y + 3.0, x1 - x0 - 8.0, h - 6.0);
    let mut lit = app.inst.held.clone();
    if cx.sounding {
        for n in sounding_keys(&cx.tele) {
            if !lit.contains(&n) {
                lit.push(n);
            }
        }
    }
    lit.sort_unstable();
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
                    Fill::V(mix(p.lit, p.white, 0.35), p.lit)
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
            let ink = if lit.contains(n) {
                p.key_lit_label
            } else {
                p.key_label
            };
            let x = (keys.left() + i as f32 * wk - m.p(0.0, 0.0).x) / k + 4.0;
            put(
                b,
                s,
                m,
                sans(11.0, ink, false),
                (x, y + h - 6.0),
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
        egui::Id::new(("unda-front-keys", track.0)),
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

// ---- the face ----------------------------------------------------------------------------------

/// The frame face in the editor's body `area`: the board whole, keyboard and bands included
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
    let mut face = std::mem::take(&mut app.inst.wavetable.front);
    face.hits = Hits::default();
    let tele = app.inst_telemetry();
    let sounding = super::live(app);
    let keys = crate::views::inst::keyboard_shown(app);
    let band_row = !(app.inst.macros_closed && app.inst.mods_closed);
    let h = WINDOW.1 - if keys { 0.0 } else { 40.0 } - if band_row { 0.0 } else { 54.0 };
    let m = Map::instrument(area, WINDOW.0, h);
    let tokens = crate::kit::tokens::current();
    let night = if tokens.dark {
        crate::kit::skin::boards::night(&tokens)
    } else {
        0.0
    };
    let cx = Cx {
        s,
        m,
        p,
        night,
        track,
        sounding,
        tele,
    };
    let o = app.inst.wavetable.osc.min(2);
    with_brush(ui.painter(), |b| {
        case(b, area, &cx.m, &cx.p);
        plate(b, &cx.m, &cx.p, (12.0, 34.0, 204.0, 522.0), 8.0);
        let inner = glass_frame(b, &cx, glass::GLASS, 8.0, (0.55, 0.45, 0.65));
        face.hits.glass = inner;
    });
    strip::column(app, ui, &cx, &mut face, spec, o);
    glass::picture(app, ui, &cx, &mut face, spec, o);
    strip::filter(app, ui, &cx, &mut face.hits, spec);
    strip::envelope(app, ui, &cx, &mut face, spec);
    let mut y = 562.0;
    if band_row {
        bands(app, ui, &cx, &mut face, spec, y);
        y += 54.0;
    }
    if keys {
        keyboard(app, ui, &cx, &mut face.hits, y);
    }
    app.inst.wavetable.front = face;
}
