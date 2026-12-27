//! Pulsus as **the hit at the centre** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces4/pulsus-A.png`, «El golpe al centro», and its Paper and Night boards):
//! the Edit view as an 808's front panel. The selected pad's hit on a yellow vacuum-
//! fluorescent display in the middle of the case ([`vfd`]) — the hit rendered through the
//! real DSP, its envelope in the second voice, its pitch on a log-Hz axis — its handles on
//! the display's rails, never on the curves; the pad's two heroes beside what they move:
//! Tune level with the T handle on the pitch rail, Decay straight under the D handle on the
//! time rail, each joined to it by a lead. Character on the left (the pitch's two level with
//! the P handle), Voice on the right, one printed legend row under the display (Filter,
//! Envelope, Shape), and along the foot the pads as the 808's lamp keys ([`keys`]): two rows
//! of eight in the kit's order, the selected one lit whole, the choke groups in the orange
//! second voice with a bus under their keys, *+ Pad ▾*, the kit's model and the chain on the
//! legend's line. Velocity, choke and voices, the hi-hat's pedal, the chain's inserts, the
//! layers and the kit scroll under the fold, as the classic Edit view's cards.
//!
//! Its skin is the unit's (ADR 0074's sheet, `kit/skin/instruments.rs` PULSUS): dark carbon
//! (light carbon on Paper), lamp keys in 808 yellow with an orange second voice, the hit on
//! a yellow VFD dark in every theme, soft rubber knobs, a screen-printed legend in condensed
//! wide capitals, screws, rules. Every ink is `kit/skin/boards_pulsus.rs`'s.
//!
//! Every control is the classic Edit view's (the same fields, the same commands, one undo
//! step per gesture): each knob is the kit's cell (drag, wheel, keys, double-click to its
//! default, typing, its menu). Nothing here moves on its own: the hit and the keys are
//! pictures of the pads' settings (ADR 0106). *Classic* in the ⋯ menu keeps the classic
//! Edit view (`unit_views`: `{"pulsus": "classic"}`).

#[path = "pulsus_editor_face_keys.rs"]
mod keys;
#[path = "pulsus_editor_face_vfd.rs"]
mod vfd;

use super::{panel, set_field};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::board::{ang, at, round_shadow};
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{PulsusInk, PulsusPal, PULSUS_ROOMS};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State, Style};
use crate::views::fx::board::{self as bd, Map, Words};
use crate::views::fx::{controls, unit_view};
use cantus_core::{DrumPad, PadField, PadVoice, PulsusParams, TrackId};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};

/// Pulsus in the settings' unit views.
pub const UNIT: &str = "pulsus";
/// The view id of the hit face.
pub const NEW: &str = "hit";
/// The window the board was drawn on (its header the instrument shell's 28 points).
pub const WINDOW: (f32, f32) = (1040.0, 680.0);
/// Where the board's body ends (the window's foot, 24 points, under it).
const BODY_END: f32 = 656.0;

/// Whether the Edit view shows the hit face (not *Classic*, and units wear their faces).
pub fn on() -> bool {
    !unit_view::face::classic(UNIT)
}

/// Where the face drew its parts last frame (tests point at them).
#[derive(Clone, Debug)]
pub struct Hits {
    /// The whole board, the display's glass and the fold's words.
    pub board: Rect,
    pub vfd: Rect,
    pub fold: Rect,
    /// Each control drawn: its name (a field's name as `Tune`, a handle's `handle.T`, a
    /// pad's key `pad.36`, `voice`, `model`, `filter`, `shape`, `add_pad`, `chain`) and rect.
    pub controls: Vec<(String, Rect)>,
    /// The words the face's wells and display read (a name and its text).
    pub values: Vec<(String, String)>,
    /// The pads' keys in the order drawn (their pitches), the one lit, and the members of
    /// the choke buses drawn (their pitches, by group).
    pub keys: Vec<u8>,
    pub lit: Option<u8>,
    pub buses: Vec<Vec<u8>>,
    /// The leads drawn from a hero or a knob to its handle (`Tune`, `Decay`, the pitch's).
    pub leads: Vec<String>,
}

impl Default for Hits {
    fn default() -> Self {
        Hits {
            board: Rect::NOTHING,
            vfd: Rect::NOTHING,
            fold: Rect::NOTHING,
            controls: Vec::new(),
            values: Vec::new(),
            keys: Vec::new(),
            lit: None,
            buses: Vec::new(),
            leads: Vec::new(),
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

    /// The text the well (or the display) named `name` read.
    pub fn value(&self, name: &str) -> Option<&str> {
        self.values
            .iter()
            .find(|(k, _)| k == name)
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
}

/// The palette for the theme as installed.
fn pal() -> PulsusInk {
    PulsusPal::pick(&PULSUS_ROOMS, &crate::kit::tokens::current())
}

// ---- words ---------------------------------------------------------------------------------

/// The board's sans at `size`: its 600 SemiBold, its 500 Regular (Plex Sans has no Medium).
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

/// The screen-printed legend: condensed capitals (600) `track` ems apart.
fn cond(size: f32, color: Color32, track: f32) -> Words {
    let mut w = Words::new(size, color);
    w.face = Some((Weight::SemiBold, true));
    w.caps = true;
    w.spacing = size * track;
    w
}

/// Condensed lower case at 500 (a pad key's model).
fn cond_plain(size: f32, color: Color32) -> Words {
    let mut w = Words::new(size, color);
    w.face = Some((Weight::Medium, true));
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

/// A board point from a screen one.
fn board_pt(m: &Map, p: Pos2) -> Pos2 {
    let o = m.p(0.0, 0.0);
    pos2((p.x - o.x) / m.k, (p.y - o.y) / m.k)
}

// ---- the case ------------------------------------------------------------------------------

/// Carbon (Material::Carbon): the case's ground, its speck and its twill, screws at the
/// board's corners.
fn case(b: &mut Brush, area: Rect, m: &Map, p: &PulsusInk) {
    b.rect(area, Fill::Solid(p.case));
    // The board's grain: its flecks 0.15 … 0.45 opaque. On the light carbon fainter, so no
    // fleck under a printed word is an edge (the display checker's 1.6:1).
    let speck = if p.light { 0.2 } else { 0.45 };
    textures::lay(b, area, Tile::Speck, p.speck, speck);
    // The twill: a diagonal every 8 points, as the board's pattern.
    let k = m.k;
    let step = 8.0 * k;
    let twill = with_alpha(p.speck, 0.35);
    let (w, h) = (area.width(), area.height());
    let n = ((w + h) / step).ceil() as i32;
    for i in 0..=n {
        let d = i as f32 * step;
        // The line x + y = d (board-down y), clipped to the area.
        let (x0, y0) = if d <= h { (0.0, d) } else { (d - h, h) };
        let (x1, y1) = if d <= w { (d, 0.0) } else { (w, d - w) };
        if x0 > w || y1 > h {
            continue;
        }
        b.segment(
            pos2(area.left() + x0, area.top() + y0),
            pos2(area.left() + x1, area.top() + y1),
            1.2 * k,
            twill,
            false,
        );
    }
    for (x, y) in [
        (10.0, 37.0),
        (WINDOW.0 - 10.0, 37.0),
        (10.0, BODY_END - 9.0),
        (WINDOW.0 - 10.0, BODY_END - 9.0),
    ] {
        crate::kit::board::screw(b, m.p(x, y), 3.6 * k, p.screw, p.white, p.black);
    }
}

/// The 808's printed bracket: the section's name in condensed wide capitals, a rule to the
/// section's end, short down-ticks at both ends. Returns where the rule starts.
#[allow(clippy::too_many_arguments)]
fn legend(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &PulsusInk,
    (x, y): (f32, f32),
    w: f32,
    src: Src<'_>,
) -> f32 {
    let ctx = b.ctx().clone();
    let words = cond(11.5, p.print, 0.2);
    let width = tw(&ctx, s, m, &words, src);
    words.put(b, s, m, (x, y + 4.0), width + 4.0, Align2::LEFT_CENTER, src);
    let k = m.k;
    let tx = x + width + 10.0;
    let rule = |b: &mut Brush, a: (f32, f32), z: (f32, f32)| {
        b.segment(m.p(a.0, a.1), m.p(z.0, z.1), 1.3 * k, p.rule, false);
    };
    if tx < x + w {
        rule(b, (tx, y), (x + w, y));
    }
    rule(b, (x + w, y), (x + w, y + 8.0));
    rule(b, (x - 6.0, y), (x - 6.0, y + 8.0));
    rule(b, (x - 6.0, y), (x - 2.0, y));
    tx
}

// ---- knobs ---------------------------------------------------------------------------------

/// A soft knob (KnobShape::Soft): its track and its value's arc from the default, the
/// default's notch, a matte rubber body with a satin rim, a soft cap, the pointer a lit dot.
/// `v` and `def` are turns, 0 … 1; an off knob (a filter that is off) keeps its rim, its
/// colours mixed toward the carbon.
#[allow(clippy::too_many_arguments)]
fn soft(b: &mut Brush, k: f32, p: &PulsusInk, c: Pos2, r: f32, v: f32, def: f32, live: bool) {
    b.arc(c, r + 4.0 * k, ang(0.0), ang(1.0), 2.6 * k, p.track, true);
    if def > 0.01 && def < 0.99 {
        let a = ang(def);
        let notch = if live {
            p.dim
        } else {
            mix(p.dim, p.case, 0.35)
        };
        b.segment(
            at(c, r + 7.0 * k, a),
            at(c, r + 11.0 * k, a),
            1.6 * k,
            notch,
            false,
        );
    }
    if live && (v - def).abs() > 1e-3 {
        b.arc(
            c,
            r + 4.0 * k,
            ang(v.min(def)),
            ang(v.max(def)),
            2.6 * k,
            p.arc,
            true,
        );
    }
    round_shadow(b, c + vec2(0.0, 1.5 * k), r, 2.2 * k, p.black, 0.5);
    let off = if p.light { 0.2 } else { 0.35 };
    let (body, rim, cap) = if live {
        (p.body, p.rim, p.cap)
    } else {
        (
            mix(p.body, p.case, off),
            mix(p.rim, p.case, off),
            mix(p.cap, p.case, off),
        )
    };
    b.circle(
        c,
        r,
        Fill::V(mix(body, p.white, 0.08), mix(body, p.black, 0.25)),
    );
    let spot = c + vec2(-0.16 * r, -0.36 * r);
    b.radial(
        Rect::from_center_size(spot, vec2(r, r) * 1.2),
        spot,
        vec2(r, r) * 0.6,
        &[
            (0.0, mix(body, p.white, 0.14)),
            (1.0, with_alpha(mix(body, p.white, 0.14), 0.0)),
        ],
        12,
    );
    b.circle_stroke(c, r - 0.8 * k, 1.6 * k, rim);
    b.circle(
        c,
        r * 0.70,
        Fill::V(mix(cap, p.white, 0.12), mix(cap, p.black, 0.04)),
    );
    let dot = if live { p.dot } else { p.uink };
    b.circle(at(c, r * 0.52, ang(v)), 2.8 * k, Fill::Solid(dot));
}

/// A recessed value well (the board's `vwell`): the number in the mono, its unit after it
/// in the sans, the pair centred.
#[allow(clippy::too_many_arguments)]
fn value_well(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &PulsusInk,
    r: Rect,
    text: &str,
    size: f32,
    live: bool,
    st: State,
) {
    let k = m.k;
    b.rrect(r, 3.0 * k, Fill::Solid(p.well));
    let edge = if st.hovered {
        with_alpha(p.sel, 0.7)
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
    // A degree stays on its figure, as the board writes «0°».
    let (num, unit) = match bd::split(&text) {
        (_, "\u{b0}") => (text.as_str(), ""),
        pair => pair,
    };
    let (ink, uink) = if live {
        (p.val, p.uink)
    } else {
        (p.uink, p.uink)
    };
    let ctx = b.ctx().clone();
    let nw = tw(&ctx, s, m, &mono(size, ink), Src::Str(num));
    let uw = if unit.is_empty() {
        0.0
    } else {
        tw(&ctx, s, m, &sans(11.0, uink, false), Src::Str(unit)) + 4.0
    };
    let x0 = r.center().x - (nw + uw) * 0.5 * k;
    let nr = Rect::from_min_max(
        pos2(x0 - 2.0 * k, r.top()),
        pos2(x0 + (nw + 2.0) * k, r.bottom()),
    );
    mono(size, ink).put_in(b, s, m.tk, nr, egui::Align::Center, Src::Str(num));
    if !unit.is_empty() {
        let ur = Rect::from_min_max(
            pos2(x0 + (nw + 4.0) * k, r.top()),
            pos2(x0 + (nw + uw + 6.0) * k, r.bottom()),
        );
        sans(11.0, uink, false).put_in(b, s, m.tk, ur, egui::Align::Min, Src::Str(unit));
    }
    if st.focused {
        focus_ring(b, r, 3.0 * k, s);
    }
}

/// How a field's knob is drawn.
#[derive(Copy, Clone, Debug)]
struct Look {
    /// The knob's centre and radius on screen, its well under it.
    c: Pos2,
    r: f32,
    well: Rect,
    /// The well's text size (12.5, a hero's 13.5).
    size: f32,
    /// A hero (Tune, Decay): its cell 92 board points wide, its well 22 tall.
    hero: bool,
    /// Off (a filter that is off): drawn dimmed in colour, its cell disabled.
    live: bool,
}

/// The rect a knob's cell takes: the knob and its well, 76 board points wide (a hero's 92);
/// its typing field is the well's row.
fn knob_cell(m: &Map, look: &Look) -> Rect {
    let w = if look.hero { 92.0 } else { 76.0 } * m.k;
    Rect::from_min_max(
        pos2(look.c.x - w * 0.5, look.c.y - look.r - 6.0 * m.k),
        pos2(look.c.x + w * 0.5, look.well.bottom()),
    )
}

/// The value's text for a field, as its well reads it (the classic cells' words).
fn field_text(pad: &DrumPad, field: PadField) -> String {
    let info = field.info(pad.voice);
    let mut b = String::new();
    panel::write_field(field, &info, field.get(pad), &mut b);
    minus(&b)
}

/// A field of the selected pad at `look`: the kit's cell under it (drag, wheel, keys,
/// double-click to its default, typing, its menu), drawn as the board draws it; one undo
/// step per gesture. Its well's text is noted for the tests.
#[allow(clippy::too_many_arguments)]
fn number(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PulsusInk,
    hits: &mut Hits,
    track: TrackId,
    pad: &DrumPad,
    field: PadField,
    look: Look,
) {
    let info = field.info(pad.voice);
    let v = field.get(pad);
    let name = t(info.label_key);
    let fmt = move |x: f32, b: &mut String| {
        panel::write_field(field, &info, x, b);
        if b.contains('-') {
            *b = minus(b);
        }
    };
    hits.values
        .push((format!("{field:?}"), field_text(pad, field)));
    let k = m.k;
    let paint = |b: &mut Brush, _rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        let kv = bd::look(l).map_or(0.0, |kl| kl.value);
        let kd = bd::look(l).map_or(0.0, |kl| kl.default);
        soft(b, k, p, look.c, look.r, kv, kd, look.live);
        bd::marks(b, look.c, look.r + 6.0 * k, s, st, l);
        let calm = State {
            focused: false,
            ..st
        };
        value_well(b, s, m, p, look.well, l.value, look.size, look.live, calm);
    };
    fn under(r: Rect, _: &Style) -> Rect {
        let k = r.width() / 76.0;
        Rect::from_min_max(pos2(r.left(), r.bottom() - 20.0 * k), r.max)
    }
    fn under_hero(r: Rect, _: &Style) -> Rect {
        let k = r.width() / 92.0;
        Rect::from_min_max(pos2(r.left(), r.bottom() - 22.0 * k), r.max)
    }
    let cr = knob_cell(m, &look);
    let cell = controls::Cell::new(
        v.clamp(info.min, info.max),
        info.min..=info.max,
        info.default,
    )
    .log(info.logarithmic)
    .stepped(info.stepped)
    .name(&name)
    .label(Src::Key(info.label_key))
    .format(&fmt)
    .wheel(true)
    .plain()
    .face(controls::Face {
        size: cr.size() / s.k,
        value: if look.hero { under_hero } else { under },
        paint: &paint,
    });
    let mut c = bd::at(ui, cr);
    if !look.live {
        c.disable();
    }
    let out = cell.show(&mut c, s);
    if let Some(x) = out.changed {
        let x = if info.stepped { x.round() } else { x };
        if x != field.get(pad) {
            set_field(app, track, pad.id, field, x, true);
        }
    }
    if out.done {
        app.end_gesture();
    }
    if !look.live && out.resp.hovered() {
        hint::set_text(
            ui.ctx(),
            &t("pulsus.section.filter"),
            &t("pulsus.h.filter_off"),
            Caps::NONE,
        );
    }
    hits.note(format!("{field:?}"), out.resp.rect);
}

/// A field as the board's `cell`: its printed name over it (the short form where the whole
/// is wider than `room`), the knob of radius `r` centred at `cx`, its well `ww` wide under
/// it; the cell's top at `top`. Returns the knob's centre (board points).
#[allow(clippy::too_many_arguments)]
fn cell(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PulsusInk,
    hits: &mut Hits,
    track: TrackId,
    pad: &DrumPad,
    field: PadField,
    (cx, top): (f32, f32),
    (r, ww, room): (f32, f32, f32),
    live: bool,
    label: Option<&str>,
) -> Pos2 {
    let ctx = ui.ctx().clone();
    let info = field.info(pad.voice);
    let ink = if live { p.print } else { p.dim };
    let words = cond(11.5, ink, 0.1);
    let label = match label {
        Some(l) => l.to_string(),
        None => fit_word(&ctx, s, m, &words, info.label_key, room),
    };
    let lw = tw(&ctx, s, m, &words, Src::Str(&label));
    with_brush(ui.painter(), |b| {
        words.put(
            b,
            s,
            m,
            (cx, top + 9.0),
            lw.max(room) + 8.0,
            Align2::CENTER_CENTER,
            Src::Str(&label),
        );
    });
    // The name a point over the board's and the knob 4 under it (r51, Modulus's second
    // pass): its default's notch 0.3 em or more under the name's letters at every scale,
    // not touching them (the display checker's «ticked»).
    let ky = top + 26.0 + r;
    let look = Look {
        c: m.p(cx, ky),
        r: r * m.k,
        well: m.r(cx - ww * 0.5, ky + r + 10.0, ww, 20.0),
        size: 12.5,
        hero: false,
        live,
    };
    number(app, ui, s, m, p, hits, track, pad, field, look);
    pos2(cx, ky)
}

/// The printed names of a row of cells centred at `xs`: each whole where it clears its
/// neighbours by 6 points and the row's ends `lo` … `hi`, else its short form (the wider of
/// two that collide gives way first).
#[allow(clippy::too_many_arguments)]
fn row_labels(
    ctx: &egui::Context,
    s: &Style,
    m: &Map,
    pad: &DrumPad,
    cells: &[(PadField, f32)],
    (lo, hi): (f32, f32),
) -> Vec<String> {
    let words = cond(11.5, egui::Color32::WHITE, 0.1);
    let forms: Vec<(String, Option<String>)> = cells
        .iter()
        .map(|(f, _)| {
            let key = f.info(pad.voice).label_key;
            let short = format!("{key}.short");
            let short = crate::i18n::has(crate::i18n::locale(), &short).then(|| t(&short));
            (t(key), short)
        })
        .collect();
    let width = |text: &str| tw(ctx, s, m, &words, Src::Str(text));
    let mut short = vec![false; cells.len()];
    let shown = |short: &[bool], i: usize| -> f32 {
        match (&forms[i], short[i]) {
            ((_, Some(sh)), true) => width(sh),
            ((whole, _), _) => width(whole),
        }
    };
    for _ in 0..=cells.len() * 2 {
        let mut changed = false;
        let n = cells.len();
        for i in 0..n {
            let (cx, wi) = (cells[i].1, shown(&short, i));
            let left = if i == 0 {
                cx - wi * 0.5 < lo
            } else {
                cx - cells[i - 1].1 < (wi + shown(&short, i - 1)) * 0.5 + 6.0
            };
            let right = i + 1 == n && cx + wi * 0.5 > hi;
            if (left || right) && !short[i] && forms[i].1.is_some() {
                // The wider of the pair gives way.
                let j = if left
                    && i > 0
                    && shown(&short, i - 1) > wi
                    && !short[i - 1]
                    && forms[i - 1].1.is_some()
                {
                    i - 1
                } else {
                    i
                };
                short[j] = true;
                changed = true;
            } else if left && i > 0 && !short[i - 1] && forms[i - 1].1.is_some() {
                short[i - 1] = true;
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
    forms
        .into_iter()
        .zip(short)
        .map(|((whole, sh), use_short)| match (sh, use_short) {
            (Some(sh), true) => sh,
            _ => whole,
        })
        .collect()
}

/// A row of cells at `top`, each at its centre: their printed names fitted together
/// ([`row_labels`]). Returns their knobs' centres.
#[allow(clippy::too_many_arguments)]
fn row(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PulsusInk,
    hits: &mut Hits,
    track: TrackId,
    pad: &DrumPad,
    cells: &[(PadField, f32)],
    top: f32,
    (r, ww): (f32, f32),
    ends: (f32, f32),
    live: bool,
) -> Vec<Pos2> {
    let ctx = ui.ctx().clone();
    let labels = row_labels(&ctx, s, m, pad, cells, ends);
    cells
        .iter()
        .zip(&labels)
        .map(|((f, cx), l)| {
            cell(
                app,
                ui,
                s,
                m,
                p,
                hits,
                track,
                pad,
                *f,
                (*cx, top),
                (r, ww, 76.0),
                live,
                Some(l),
            )
        })
        .collect()
}

/// A hero knob (Tune, Decay): 68 points, its name over it, its value under it.
#[allow(clippy::too_many_arguments)]
fn hero(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PulsusInk,
    hits: &mut Hits,
    track: TrackId,
    pad: &DrumPad,
    field: PadField,
    (cx, cy): (f32, f32),
) {
    let r = 34.0;
    let ctx = ui.ctx().clone();
    let info = field.info(pad.voice);
    let words = cond(13.0, p.print, 0.12);
    let label = fit_word(&ctx, s, m, &words, info.label_key, 110.0);
    with_brush(ui.painter(), |b| {
        words.put(
            b,
            s,
            m,
            // 3 points over the board's (Decay's lead ends over it), the knob 2 under: the
            // default's notch 0.3 em or more under the letters.
            (cx, cy - r - 15.0),
            120.0,
            Align2::CENTER_CENTER,
            Src::Str(&label),
        );
    });
    let cy = cy + 2.0;
    let look = Look {
        c: m.p(cx, cy),
        r: r * m.k,
        well: m.r(cx - 43.0, cy + r + 10.0, 86.0, 22.0),
        size: 13.5,
        hero: true,
        live: true,
    };
    number(app, ui, s, m, p, hits, track, pad, field, look);
}

// ---- choices -------------------------------------------------------------------------------

/// A choice stepped with ‹ › (today's), its list dropped by a click on its words: the
/// board's `stepper` at (x, y, w) board points, 24 tall; `caret` draws the menu's mark.
/// Returns the index chosen, if it changed.
#[allow(clippy::too_many_arguments)]
fn stepper(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PulsusInk,
    hits: &mut Hits,
    name: &str,
    (x, y, w): (f32, f32, f32),
    names: &[Src<'_>],
    current: usize,
    shown: &str,
    help: &str,
    caret: bool,
) -> Option<usize> {
    let k = m.k;
    let h = 24.0;
    let r = m.r(x, y, w, h);
    let id = ui.id().with(("pulsus-face-choice", name));
    let resp = ui.interact(r, id, Sense::click());
    let hot = resp.hovered();
    let px = resp.interact_pointer_pos().map(|q| board_pt(m, q).x);
    with_brush(ui.painter(), |b| {
        b.rrect(r, 3.0 * k, Fill::Solid(p.well));
        let edge = if hot {
            with_alpha(p.sel, 0.7)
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
        let mid = y + h * 0.5;
        for (cx, d) in [(x + 10.0, -1.0f32), (x + w - 10.0, 1.0)] {
            let pts = [
                m.p(cx - 2.5 * d, mid - 5.0),
                m.p(cx + 2.5 * d, mid),
                m.p(cx - 2.5 * d, mid + 5.0),
            ];
            b.polyline(&pts, 1.6 * k, p.dim);
        }
        let end = if caret { x + w - 38.0 } else { x + w - 20.0 };
        sans(12.5, p.val, false).put(
            b,
            s,
            m,
            (x + 22.0, mid + 4.4),
            end - x - 22.0,
            Align2::LEFT_CENTER,
            Src::Str(shown),
        );
        if caret {
            let mx = x + w - 30.0;
            let pts = [
                m.p(mx - 4.0, mid - 2.0),
                m.p(mx, mid + 2.5),
                m.p(mx + 4.0, mid - 2.0),
            ];
            b.polyline(&pts, 1.4 * k, p.dim);
        }
        if resp.has_focus() {
            focus_ring(b, r, 3.0 * k, s);
        }
    });
    if hot {
        hint::set_text(
            ui.ctx(),
            help,
            shown,
            Caps {
                menu: true,
                ..Caps::NONE
            },
        );
    }
    hits.note(name, r);
    hits.values.push((name.to_string(), shown.to_string()));
    let n = names.len().max(1) as i32;
    let mut toggle = false;
    if resp.clicked() {
        match px {
            Some(bx) if bx < x + 20.0 || bx > x + w - 20.0 => {
                let d = if bx < x + 20.0 { -1 } else { 1 };
                let j = (current as i32 + d).rem_euclid(n) as usize;
                return (j != current).then_some(j);
            }
            _ => toggle = true,
        }
    }
    let items = crate::views::inst::sampler::parts::radio_items(names, Some(current));
    crate::views::inst::sampler::parts::dropdown(ui, id.with("list"), r, s, &items, toggle)
        .filter(|i| *i != current)
}

/// A stepped field of the pad whose values have names (its model, a tom's material, the
/// filter's type, the shape's mode) as a [`stepper`]: one undo step per choice.
#[allow(clippy::too_many_arguments)]
fn field_stepper(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PulsusInk,
    hits: &mut Hits,
    track: TrackId,
    pad: &DrumPad,
    field: PadField,
    name: &str,
    at: (f32, f32, f32),
    caret: bool,
) {
    let Some(names) = field.choices(pad) else {
        return;
    };
    let current = (field.get(pad) as usize).min(names.len() - 1);
    let labels: Vec<Src<'_>> = names.iter().map(|k| Src::Key(k)).collect();
    let help = t(field.info(pad.voice).label_key);
    let shown = t(names[current]);
    if let Some(i) = stepper(
        ui, s, m, p, hits, name, at, &labels, current, &shown, &help, caret,
    ) {
        set_field(app, track, pad.id, field, i as f32, false);
    }
}

/// A read-only well in the stepper's place (a voice with one model): its word, dimmed.
#[allow(clippy::too_many_arguments)]
fn plain_well(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PulsusInk,
    hits: &mut Hits,
    name: &str,
    (x, y, w): (f32, f32, f32),
    shown: &str,
    help: &str,
) -> egui::Response {
    let k = m.k;
    let r = m.r(x, y, w, 24.0);
    let resp = ui.interact(r, ui.id().with(("pulsus-face-well", name)), Sense::click());
    with_brush(ui.painter(), |b| {
        crate::kit::board::well(
            b,
            r,
            3.0 * k,
            p.well,
            with_alpha(p.well_edge, 0.6),
            p.white,
            k,
        );
        sans(12.5, p.uink, false).put(
            b,
            s,
            m,
            (x + 22.0, y + 12.0 + 4.4),
            w - 30.0,
            Align2::LEFT_CENTER,
            Src::Str(shown),
        );
    });
    if resp.hovered() {
        hint::set_text(ui.ctx(), help, shown, Caps::NONE);
    }
    hits.note(name, r);
    hits.values.push((name.to_string(), shown.to_string()));
    resp
}

// ---- leads ---------------------------------------------------------------------------------

/// A lead from a knob to the handle it moves (board points, in order), with a dot at its
/// display end: the 808 yellow for the pitch, the second voice for the time.
fn lead(b: &mut Brush, m: &Map, pts: &[(f32, f32)], dot: (f32, f32), color: Color32) {
    let line: Vec<Pos2> = pts.iter().map(|&(x, y)| m.p(x, y)).collect();
    b.polyline(&line, 2.0 * m.k, color);
    b.circle(m.p(dot.0, dot.1), 2.6 * m.k, Fill::Solid(color));
}

// ---- the sections --------------------------------------------------------------------------

/// The pitch's two fields, (its time, its amount): the kick's Pitch fall and Pitch drop,
/// another voice's pitch envelope.
fn pitch_pair(pad: &DrumPad) -> (PadField, PadField) {
    if pad.voice == PadVoice::Kick {
        (PadField::PitchDecay, PadField::PitchDrop)
    } else {
        (PadField::PitchEnvTime, PadField::PitchEnv)
    }
}

/// The model's own fields (the character card's), the pitch's two aside.
fn character_fields(pad: &DrumPad) -> Vec<PadField> {
    let (fall, drop) = pitch_pair(pad);
    panel::CHARACTER
        .iter()
        .copied()
        .filter(|f| f.applies(pad) && *f != fall && *f != drop)
        .collect()
}

/// Character, on the left: the model's colour on top, the pitch's two below — Pitch drop
/// level with the P handle it moves, a yellow lead to it. A model with more than three
/// fields lays them three to a row (smaller knobs past two rows), the pitch's two last.
#[allow(clippy::too_many_arguments)]
fn character(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PulsusInk,
    hits: &mut Hits,
    track: TrackId,
    pad: &DrumPad,
    y_p: Option<f32>,
) {
    with_brush(ui.painter(), |b| {
        legend(
            b,
            s,
            m,
            p,
            (24.0, 46.0),
            222.0,
            Src::Key("pulsus.section.character"),
        );
    });
    let first = character_fields(pad);
    let (fall, drop) = pitch_pair(pad);
    let ends = (14.0, 256.0);
    let (drop_c, drop_r) = if first.len() <= 3 {
        let cells: Vec<(PadField, f32)> = first
            .iter()
            .enumerate()
            .map(|(i, f)| (*f, 54.0 + i as f32 * 78.0))
            .collect();
        row(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            pad,
            &cells,
            56.0,
            (22.0, 70.0),
            ends,
            true,
        );
        // The pitch's two level with the P handle, as near it as the row above allows.
        let cy = y_p.unwrap_or(210.0).clamp(206.0, 270.0);
        let c = row(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            pad,
            &[(fall, 92.0), (drop, 208.0)],
            cy - 44.0,
            (22.0, 70.0),
            ends,
            true,
        );
        (c[1], 22.0)
    } else {
        let mut all = first.clone();
        all.extend([fall, drop]);
        let rows = all.len().div_ceil(3);
        let (r, step) = if rows <= 2 {
            (22.0, 100.0)
        } else {
            (18.0, 90.0)
        };
        let empty = rows * 3 - all.len();
        // Row by row, the last row's empty places first: the pitch's two end nearest the
        // display.
        let mut placed: Vec<Vec<(PadField, f32)>> = vec![Vec::new(); rows];
        let mut slot = 0usize;
        for f in &all {
            if slot == (rows - 1) * 3 {
                slot += empty;
            }
            placed[slot / 3].push((*f, 54.0 + (slot % 3) as f32 * 78.0));
            slot += 1;
        }
        let mut last = pos2(0.0, 0.0);
        for (i, cells) in placed.iter().enumerate() {
            let c = row(
                app,
                ui,
                s,
                m,
                p,
                hits,
                track,
                pad,
                cells,
                56.0 + i as f32 * step,
                (r, 70.0),
                ends,
                true,
            );
            if let Some(l) = c.last() {
                last = *l;
            }
        }
        (last, r)
    };
    if let Some(yp) = y_p {
        let x0 = drop_c.x + drop_r + 4.0;
        let cy = drop_c.y;
        with_brush(ui.painter(), |b| {
            if (cy - yp).abs() <= 12.0 {
                lead(b, m, &[(x0, cy), (258.0, yp)], (258.0, yp), p.sel);
            } else {
                lead(
                    b,
                    m,
                    &[(x0, cy), (250.0, cy), (250.0, yp), (258.0, yp)],
                    (258.0, yp),
                    p.sel,
                );
            }
        });
        hits.leads.push(format!("{drop:?}"));
    }
}

/// Voice, on the right: the voice and its model as steppers, Level and Pan; Tune, the hero,
/// level with the T handle (the tail's pitch it sets), a yellow lead to it.
#[allow(clippy::too_many_arguments)]
fn voice(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PulsusInk,
    hits: &mut Hits,
    track: TrackId,
    pad: &DrumPad,
    y_t: Option<f32>,
) {
    with_brush(ui.painter(), |b| {
        legend(
            b,
            s,
            m,
            p,
            (790.0, 46.0),
            228.0,
            Src::Key("pulsus.section.voice"),
        );
    });
    let voices: Vec<Src<'_>> = PadVoice::ALL
        .iter()
        .map(|v| Src::Key(v.label_key()))
        .collect();
    let shown = t(pad.voice.label_key());
    if let Some(i) = stepper(
        ui,
        s,
        m,
        p,
        hits,
        "voice",
        (786.0, 58.0, 236.0),
        &voices,
        pad.voice.index(),
        &shown,
        &t("pad.voice"),
        true,
    ) {
        set_field(app, track, pad.id, PadField::Voice, i as f32, false);
    }
    let second = (786.0, 88.0, 236.0);
    if PadField::Model.applies(pad) {
        field_stepper(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            pad,
            PadField::Model,
            "model",
            second,
            true,
        );
    } else if PadField::Material.applies(pad) {
        field_stepper(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            pad,
            PadField::Material,
            "model",
            second,
            true,
        );
    } else if pad.voice == PadVoice::Sample {
        let file = pad
            .sample
            .as_deref()
            .and_then(|q| std::path::Path::new(q).file_name())
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| t("pad.sample_none"));
        let resp = plain_well(
            ui,
            s,
            m,
            p,
            hits,
            "model",
            second,
            &file,
            &t("pad.sample_load"),
        );
        if resp.clicked() {
            if let Some(i) = super::kit_of(app, track).and_then(|k| k.index_of(pad.id)) {
                app.load_pad_sample(track, i);
            }
        }
    } else {
        let only = t(pad.voice.models()[0]);
        plain_well(
            ui,
            s,
            m,
            p,
            hits,
            "model",
            second,
            &only,
            &t("pulsus.f.model"),
        );
    }
    for (f, top) in [(PadField::Level, 120.0), (PadField::Pan, 228.0)] {
        cell(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            pad,
            f,
            (962.0, top),
            (22.0, 70.0, 100.0),
            true,
            None,
        );
    }
    let cy = y_t.unwrap_or(244.0).clamp(176.0, 266.0);
    hero(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        pad,
        PadField::Tune,
        (826.0, cy),
    );
    if let Some(yt) = y_t {
        with_brush(ui.painter(), |b| {
            if (cy - yt).abs() <= 12.0 {
                lead(b, m, &[(770.0, yt), (788.0, cy)], (770.0, yt), p.sel);
            } else {
                lead(
                    b,
                    m,
                    &[(770.0, yt), (778.0, yt), (778.0, cy), (788.0, cy)],
                    (770.0, yt),
                    p.sel,
                );
            }
        });
        hits.leads.push("Tune".into());
    }
}

/// The legend row under the display: Filter (its knobs dimmed in colour while its type is
/// Off), Envelope with Decay, the hero, straight under the D handle and its orange lead,
/// and Shape.
#[allow(clippy::too_many_arguments)]
fn legend_row(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PulsusInk,
    hits: &mut Hits,
    track: TrackId,
    pad: &DrumPad,
    xd: f32,
) {
    let r2 = 342.0;
    with_brush(ui.painter(), |b| {
        legend(
            b,
            s,
            m,
            p,
            (24.0, r2),
            276.0,
            Src::Key("pulsus.section.filter"),
        );
        legend(
            b,
            s,
            m,
            p,
            (322.0, r2),
            262.0,
            Src::Key("pulsus.section.envelope"),
        );
        legend(
            b,
            s,
            m,
            p,
            (730.0, r2),
            288.0,
            Src::Key("pulsus.section.shape"),
        );
    });
    field_stepper(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        pad,
        PadField::Filter,
        "filter",
        (196.0, r2 - 12.0, 104.0),
        false,
    );
    let filter = [
        (PadField::Cutoff, 66.0),
        (PadField::Resonance, 160.0),
        (PadField::FilterEnv, 254.0),
    ];
    let live = pad.filter != 0;
    row(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        pad,
        &filter,
        r2 + 12.0,
        (20.0, 74.0),
        (14.0, 306.0),
        live,
    );
    let envelope = [
        (PadField::Attack, 364.0),
        (PadField::Hold, 454.0),
        (PadField::Curve, 544.0),
    ];
    row(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        pad,
        &envelope,
        r2 + 12.0,
        (22.0, 70.0),
        (316.0, 590.0),
        true,
    );
    let dx = xd.clamp(626.0, 692.0);
    with_brush(ui.painter(), |b| {
        if (dx - xd).abs() <= 12.0 {
            lead(b, m, &[(xd, 320.0), (dx, 340.0)], (xd, 320.0), p.choke);
        } else {
            lead(
                b,
                m,
                &[(xd, 320.0), (xd, 330.0), (dx, 330.0), (dx, 340.0)],
                (xd, 320.0),
                p.choke,
            );
        }
    });
    hits.leads.push("Decay".into());
    hero(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        pad,
        PadField::Decay,
        (dx, 402.0),
    );
    field_stepper(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        pad,
        PadField::DriveMode,
        "shape",
        (914.0, r2 - 12.0, 104.0),
        false,
    );
    let shape = [
        (PadField::TransAttack, 780.0),
        (PadField::TransSustain, 874.0),
        (PadField::Drive, 968.0),
    ];
    row(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        pad,
        &shape,
        r2 + 12.0,
        (20.0, 74.0),
        (724.0, 1026.0),
        true,
    );
}

/// What scrolls under the fold, named: «Below: Velocity · Choke and voices · …».
fn below_words(app: &CantusApp, pad: Option<&DrumPad>) -> String {
    let mut names = Vec::new();
    if let Some(pad) = pad {
        names.push(t("pulsus.section.velocity"));
        names.push(t("pulsus.section.voices"));
        if panel::has_pedal(pad) {
            names.push(t("pulsus.section.pedal"));
        }
        if !cantus_core::padout::chain_effects(app.project(), pad).is_empty() {
            names.push(t("padout.chain"));
        }
        names.push(t("pulsus.section.layers"));
    }
    names.push(t("pulsus.kit"));
    crate::i18n::tf("face.pulsus.below", &[("list", &names.join(" \u{b7} "))])
}

/// The fold: a dashed rule, a chevron and what scrolls under it; a click scrolls there.
/// Returns whether it was clicked.
fn fold(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PulsusInk,
    hits: &mut Hits,
    words: &str,
) -> bool {
    let k = m.k;
    let fy = 632.0;
    let ctx = ui.ctx().clone();
    let ww = tw(&ctx, s, m, &sans(11.5, p.dim, false), Src::Str(words));
    let x0 = WINDOW.0 * 0.5 - (ww + 22.0) * 0.5;
    let r = m.r(x0 - 6.0, fy + 2.0, ww + 34.0, 20.0);
    let resp = ui.interact(r, ui.id().with("pulsus-face-fold"), Sense::click());
    let ink = if resp.hovered() { p.print } else { p.dim };
    with_brush(ui.painter(), |b| {
        b.dashed(
            &[m.p(18.0, fy), m.p(WINDOW.0 - 18.0, fy)],
            k,
            p.rule,
            3.0 * k,
            4.0 * k,
        );
        let pts = [
            m.p(x0, fy + 8.0),
            m.p(x0 + 6.0, fy + 14.0),
            m.p(x0 + 12.0, fy + 8.0),
        ];
        b.polyline(&pts, 1.6 * k, ink);
        sans(11.5, ink, false).put(
            b,
            s,
            m,
            (x0 + 22.0, fy + 16.0),
            ww + 6.0,
            Align2::LEFT_CENTER,
            Src::Str(words),
        );
    });
    if resp.hovered() {
        hint::set_text(
            &ctx,
            &t("face.pulsus.fold"),
            &t("face.pulsus.fold_tip"),
            Caps::NONE,
        );
    }
    hits.fold = r;
    hits.values.push(("fold".into(), words.to_string()));
    resp.clicked()
}

// ---- the window ----------------------------------------------------------------------------

/// The Edit view as the hit face in `area` (the body under the header): the board at the
/// window's scale and, under the fold — scrolled to — the classic Edit view's other cards.
pub fn view(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    kit: &PulsusParams,
    pad: Option<&DrumPad>,
    s: &Style,
    area: Rect,
) {
    let p = pal();
    let mut face = std::mem::take(&mut app.pulsus.face);
    face.hits = Hits::default();
    let bh = area
        .height()
        .min(area.width() * (WINDOW.1 - 52.0) / WINDOW.0);
    let gut = 8.0 * s.k;
    let cards_w = area.width() - 2.0 * gut;
    let below_h = panel::below_height(s, app, pad, cards_w);
    let words = below_words(app, pad);
    egui::ScrollArea::vertical()
        .id_salt(("pulsus-face", track.0))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let top = ui.max_rect().min;
            let m = Map::instrument(
                Rect::from_min_size(top, vec2(area.width(), bh)),
                WINDOW.0,
                WINDOW.1,
            );
            let below_top = m.p(0.0, BODY_END).y + gut;
            let total = (below_top + below_h + gut - top.y).max(area.height());
            let (content, _) = ui.allocate_exact_size(vec2(area.width(), total), Sense::hover());
            with_brush(ui.painter(), |b| case(b, content, &m, &p));
            let hits = &mut face.hits;
            hits.board = m.board();
            let rails = vfd::show(app, ui, s, &m, &p, hits, track, kit, pad);
            if let Some(pad) = pad {
                character(app, ui, s, &m, &p, hits, track, pad, rails.y_p);
                voice(app, ui, s, &m, &p, hits, track, pad, rails.y_t);
                legend_row(app, ui, s, &m, &p, hits, track, pad, rails.xd);
            }
            let below = Rect::from_min_size(
                pos2(content.left() + gut, below_top),
                vec2(cards_w, below_h),
            );
            if fold(ui, s, &m, &p, hits, &words) {
                ui.scroll_to_rect(below, Some(egui::Align::Min));
            }
            panel::below(app, ui, track, kit, pad, s, below);
            // Last, so the lists they drop lie over what is under them.
            keys::show(app, ui, s, &m, &p, hits, track, kit, pad.map(|q| q.id));
        });
    app.pulsus.face = face;
}
