//! Exemplar as **the station** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces3/exemplar-A.png`, «Estación», and its Paper and Night boards): the
//! key × velocity map is the hero, over a real keyboard — the zones lit violet plates on a
//! phosphor screen, the chosen one bright with grips on the edges it moves and every zone's
//! root a teal mark on its foot; under it the chosen zone's sample (start, end, the teal
//! loop and its crossfade) beside its seam magnified with the error; at the right a calm
//! inspector — Tune, Gain and Pan as rings, every other number of the zone a named row in a
//! recessed well, in groups; the macros and the modulation sources at the foot.
//!
//! Its skin is the unit's (ADR 0074's sheet): a grey-violet anodised case, the zones and the
//! waveform glowing violet on a phosphor screen that stays dark in every theme, the loop's
//! points in teal, value rings, pills. In Night the chosen zone blooms (the kit's glow
//! rings, never a blur).
//!
//! Every control is today's (the same keys, the same commands): the map's drags, the
//! waveform's handles, Find best loop and Snap to zero over the seam, every field of the
//! zone, Follow and Soft, Remove, Import, Export SFZ, Drum rows, the round robin's order, the
//! quality, Fit. Under the window's first screen the face scrolls on to the rest of the
//! zone (its sample's frames, reverse, the loop's crossfade curve, how it is played) and to
//! the instrument's own cards and the zone table, as the Edit view had them.
//! *Classic* in the ⋯ menu keeps the Edit view of cards (`unit_views`:
//! `{"exemplar": "classic"}`).

#[path = "sampler_station_glass.rs"]
mod glass;
#[path = "sampler_station_rows.rs"]
mod rows;

use super::{map, parts};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{ExemplarInk, ExemplarPal, EXEMPLAR_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State, Style};
use crate::views::fx::board::{self as bd, Map, Words};
use crate::views::fx::controls;
use crate::views::fx::unit_view;
use cantus_core::inst::sampler::{self as model, zf};
use cantus_core::{NativeSpec, TrackId};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};

/// Exemplar in the settings' unit views.
pub const UNIT: &str = "exemplar";
/// The view id of the station face.
pub const NEW: &str = "station";
/// The window the board was drawn on (its header the instrument shell's 28 points).
pub const WINDOW: (f32, f32) = (1040.0, 680.0);
/// The board's body ends here (the footer under it).
const BODY_END: f32 = 656.0;

/// Whether the Edit view shows the station (not *Classic*, and units wear their faces).
pub fn on() -> bool {
    !unit_view::face::classic(UNIT)
}

/// Where the face drew its parts last frame (tests point at them).
#[derive(Clone, Debug)]
pub struct Hits {
    /// The map's zones area, its keyboard, the sample's and the seam's screens.
    pub map: Rect,
    pub keyboard: Rect,
    pub sample: Rect,
    pub seam: Rect,
    /// Each control drawn: its name (a parameter's key, or the action's word) and rect.
    pub controls: Vec<(String, Rect)>,
    /// The zones lit as sounding, and the playheads drawn on the sample.
    pub lit: Vec<usize>,
    pub heads: usize,
    /// The words the inspector's wells read (a key and its text), for the tests.
    pub values: Vec<(String, String)>,
    /// The macros' page shown (when more macros are shown than fit).
    pub macro_page: usize,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            map: n,
            keyboard: n,
            sample: n,
            seam: n,
            controls: Vec::new(),
            lit: Vec::new(),
            heads: 0,
            values: Vec::new(),
            macro_page: 0,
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
    /// The macros' page (two to a page).
    pub macro_page: usize,
}

/// The palette for the theme as installed.
fn pal() -> ExemplarInk {
    ExemplarPal::pick(&EXEMPLAR_ROOMS, &crate::kit::tokens::current())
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

/// The board's mono figures.
fn mono(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono()
}

/// Capitals `track` em apart (the board's `track=`), semi-bold.
fn caps(size: f32, color: Color32, track: f32) -> Words {
    Words::new(size, color)
        .weight(Weight::SemiBold)
        .caps(size * track)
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

// ---- the parts the board draws --------------------------------------------------------------

/// The case: grey-violet anodised aluminium, a fine horizontal grain (none on Paper).
fn case(b: &mut Brush, r: Rect, k: f32, p: &ExemplarInk) {
    b.rect(r, Fill::V(p.case_hi, p.case));
    if !p.light {
        crate::kit::board::grain_lines(b, r, 2.0 * k, p.white, p.black, 0.05);
    }
}

/// A plate on the case (board rect): its shadow, its satin face, its edge, a lit top line.
fn panel(b: &mut Brush, m: &Map, p: &ExemplarInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    b.rrect(
        r.translate(vec2(0.0, 1.5 * k)),
        6.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    b.rrect(
        r,
        6.0 * k,
        Fill::V(mix(p.plate, p.white, 0.04), mix(p.plate, p.black, 0.06)),
    );
    b.rrect_stroke(r, 6.0 * k, k, p.plate_edge);
    b.hline(
        r.left() + 6.0 * k,
        r.right() - 6.0 * k,
        r.top() + k,
        0.8 * k,
        with_alpha(p.white, 0.08),
    );
}

/// The phosphor tube's window (board rect): a black bezel, the glass, its scanlines, a
/// faint reflection across its top.
fn screen(b: &mut Brush, m: &Map, p: &ExemplarInk, (x, y, w, h): (f32, f32, f32, f32)) -> Rect {
    let k = m.k;
    b.rrect(
        m.r(x - 3.0, y - 3.0, w + 6.0, h + 6.0),
        7.0 * k,
        Fill::Solid(p.bezel),
    );
    let g = m.r(x, y, w, h);
    b.rrect(g, 5.0 * k, Fill::Solid(p.screen));
    // The radial glass: brighter a little above the middle.
    let c = pos2(g.center().x, g.top() + g.height() * 0.4);
    let reach = vec2(g.width(), g.height()) * 0.8;
    b.radial(
        g.shrink(1.0 * k),
        c,
        reach,
        &[(0.0, p.screen_hi), (1.0, with_alpha(p.screen_hi, 0.0))],
        12,
    );
    // Scanlines: one bright line every three points.
    let mut yy = g.top() + 2.0 * k;
    while yy < g.bottom() - 1.0 * k {
        b.hline(
            g.left() + 2.0 * k,
            g.right() - 2.0 * k,
            yy,
            k,
            with_alpha(p.white, 0.035),
        );
        yy += 3.0 * k;
    }
    let refl = m.r(x + 4.0, y + 2.0, w - 8.0, (h * 0.18).min(30.0));
    b.rrect(
        refl,
        5.0 * k,
        Fill::V(with_alpha(p.white, 0.05), with_alpha(p.white, 0.0)),
    );
    g
}

/// A section's name on the case: a violet tick and the word.
fn name(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &ExemplarInk,
    (x, y): (f32, f32),
    w: f32,
    src: Src<'_>,
) {
    b.rrect(m.r(x, y - 10.0, 3.0, 12.0), 1.2 * m.k, Fill::Solid(p.acc));
    title_words(p.label).put(b, s, m, (x + 9.0, y), w, Align2::LEFT_CENTER, src);
}

/// A section name's words: 12 points, semi-bold, letters a little apart (not capitals).
fn title_words(c: Color32) -> Words {
    let mut w = sans(12.0, c, true);
    w.spacing = 12.0 * 0.06;
    w
}

/// A pill (board rect): lit violet when `on`.
#[allow(clippy::too_many_arguments)]
fn pill(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &ExemplarInk,
    r: Rect,
    src: Src<'_>,
    on: bool,
    st: State,
    size: f32,
) {
    let k = m.k;
    let rad = r.height() * 0.5;
    if on {
        b.rrect(r, rad, Fill::V(mix(p.key_on, p.white, 0.14), p.key_on));
    } else {
        let lift = if st.hovered || st.active { 0.14 } else { 0.08 };
        b.rrect(
            r,
            rad,
            Fill::V(mix(p.key, p.white, lift), mix(p.key, p.black, 0.15)),
        );
    }
    b.rrect_stroke(r, rad, 0.8 * k, p.plate_edge);
    let w = if on {
        sans(size, p.key_on_ink, true)
    } else {
        sans(size, p.key_ink, false)
    };
    w.put_in(b, s, m.tk, r, egui::Align::Center, src);
    if st.focused {
        focus_ring(b, r, rad, s);
    }
}

/// A recessed well (screen rect) and its value: the number bright, its unit dimmed.
fn well(b: &mut Brush, s: &Style, m: &Map, p: &ExemplarInk, r: Rect, text: &str, st: State) {
    let k = m.k;
    let edge = if st.hovered || st.active {
        mix(p.well_edge, p.acc, 0.6)
    } else {
        p.well_edge
    };
    b.rrect(r, 3.0 * k, Fill::Solid(p.well));
    b.rrect_stroke(
        r.shrink(0.5 * k),
        3.0 * k,
        k,
        with_alpha(edge, 0.6_f32.max(st.hovered as u8 as f32)),
    );
    b.hline(
        r.left() + 3.0 * k,
        r.right() - 3.0 * k,
        r.bottom() - 0.4 * k,
        0.8 * k,
        with_alpha(p.white, 0.10),
    );
    let (num, unit) = bd::split(text);
    if unit.is_empty() {
        mono(12.5, p.ink).put_in(b, s, m.tk, r, egui::Align::Center, Src::Str(num));
    } else {
        let nw = tw(b.ctx(), s, m, &mono(12.5, p.ink), Src::Str(num));
        let uw = tw(b.ctx(), s, m, &sans(11.0, p.dim, false), Src::Str(unit));
        let x0 = r.center().x - (nw + 4.0 + uw) * 0.5 * k;
        let left = Rect::from_min_max(
            pos2(x0 - 4.0 * k, r.top()),
            pos2(x0 + nw * k + 4.0 * k, r.bottom()),
        );
        mono(12.5, p.ink).put_in(b, s, m.tk, left, egui::Align::Center, Src::Str(num));
        let right = Rect::from_min_max(
            pos2(x0 + (nw + 4.0) * k, r.top()),
            pos2(x0 + (nw + 4.0 + uw + 6.0) * k, r.bottom()),
        );
        sans(11.0, p.dim, false).put_in(b, s, m.tk, right, egui::Align::Min, Src::Str(unit));
    }
    if st.focused {
        focus_ring(b, r, 3.0 * k, s);
    }
}

/// A menu's well (screen rect): the choice and a chevron.
fn menu_well(b: &mut Brush, s: &Style, m: &Map, p: &ExemplarInk, r: Rect, text: &str, st: State) {
    let k = m.k;
    let edge = if st.hovered || st.active {
        mix(p.well_edge, p.acc, 0.6)
    } else {
        with_alpha(p.well_edge, 0.6)
    };
    b.rrect(r, 3.0 * k, Fill::Solid(p.well));
    b.rrect_stroke(r.shrink(0.5 * k), 3.0 * k, k, edge);
    b.hline(
        r.left() + 3.0 * k,
        r.right() - 3.0 * k,
        r.bottom() - 0.4 * k,
        0.8 * k,
        with_alpha(p.white, 0.10),
    );
    let tr = Rect::from_min_max(
        pos2(r.left() + 9.0 * k, r.top()),
        pos2(r.right() - 22.0 * k, r.bottom()),
    );
    sans(12.0, p.ink, false).put_in(b, s, m.tk, tr, egui::Align::Min, Src::Str(text));
    let c = pos2(r.right() - 12.0 * k, r.center().y);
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

/// A value ring (`KnobShape::Arc`): the track, the value in violet from its default, a disc
/// with a satin rim standing off the plate, a dot for the pointer.
fn ring(b: &mut Brush, k: f32, p: &ExemplarInk, c: Pos2, r: f32, v: f32, from: f32) {
    use crate::kit::board::{ang, at, round_shadow};
    b.arc(c, r, ang(0.0), ang(1.0), 3.4 * k, p.track, true);
    if (v - from).abs() > 1e-3 {
        b.arc(
            c,
            r,
            ang(v.min(from)),
            ang(v.max(from)),
            3.4 * k,
            p.acc,
            true,
        );
    }
    let d = r - 5.5 * k;
    round_shadow(b, c + vec2(0.0, k), d, 2.0 * k, p.black, 0.5);
    b.circle(
        c,
        d,
        Fill::V(mix(p.disc, p.white, 0.12), mix(p.disc, p.black, 0.22)),
    );
    b.circle_stroke(c, d - 0.7 * k, 1.4 * k, p.rim);
    b.circle(
        c,
        d * 0.62,
        Fill::V(mix(p.disc, p.white, 0.08), mix(p.disc, p.black, 0.1)),
    );
    let dot = if p.light { p.dot_paper } else { p.white };
    b.circle(at(c, d * 0.78, ang(v)), 2.3 * k, Fill::Solid(dot));
}

// ---- controls ------------------------------------------------------------------------------

/// What a number of the face sets: an instrument key, or a zone's field.
#[derive(Copy, Clone, Debug)]
enum Target<'a> {
    Key(&'a str),
    Zone(usize, usize),
}

/// How a number is drawn: a well of its value, or a ring with its well under it (`ring`) or
/// beside it (`beside`).
#[derive(Copy, Clone, Debug, PartialEq)]
enum Look {
    Well,
    Ring,
    Beside,
}

/// The key a target stands for.
fn key_of(t: Target<'_>) -> String {
    match t {
        Target::Key(k) => k.to_string(),
        Target::Zone(n, f) => format!("z{n}.{}", model::zone_field_name(f)),
    }
}

/// A number of the instrument at `r` (screen): the kit's cell under it (drag, wheel, keys,
/// double-click to its default, Ctrl+click or its menu to type, its menu's automation,
/// modulation and learn, a source dropped on it), drawn as the board draws it; written as
/// one undo step per gesture. Its readout's text is noted for the tests.
#[allow(clippy::too_many_arguments)]
fn number(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ExemplarInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    target: Target<'_>,
    r: Rect,
    look: Look,
) -> egui::Response {
    number_in(app, ui, s, m, p, hits, track, spec, target, r, look, None)
}

/// [`number`] over a range of its own (`over`: a sample's frames, over the file's length).
#[allow(clippy::too_many_arguments)]
fn number_in(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ExemplarInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    target: Target<'_>,
    r: Rect,
    look: Look,
    over: Option<(f32, f32)>,
) -> egui::Response {
    let key = key_of(target);
    let Some(info) = spec.kind.param(&key) else {
        return ui.allocate_rect(r, Sense::hover());
    };
    let (min, max, def, log, stepped) = (
        info.min,
        info.max,
        info.default,
        info.logarithmic,
        info.stepped,
    );
    let (min, max) = over.map_or((min, max), |(a, b)| (a, b.max(a + 1.0)));
    let def = def.clamp(min, max);
    let mut v = match target {
        Target::Zone(n, f) => model::Zone::of(spec, n).map_or(def, |z| z.get(f)),
        Target::Key(k) => spec.get(k),
    };
    let mut rings = [(0.0, Color32::TRANSPARENT); crate::views::modulator::MAX_RINGS];
    let w =
        crate::views::inst::frame::wire(app, track, &key, &mut v, (min, max, log), s, &mut rings);
    // A stepped number keeps the fraction a drag has travelled while it is dragged.
    let held_id = egui::Id::new(("smp-st-held", track.0, key.as_str()));
    let held = if stepped {
        ui.data(|d| d.get_temp::<f32>(held_id))
    } else {
        None
    };
    let shown = held.unwrap_or(v);
    let name = t(info.label_key);
    let unit = info.unit;
    let off = t("face.exemplar.lpf_off");
    let cc_off = t("smp.xfcc_off");
    let fmt = move |x: f32, b: &mut String| match target {
        Target::Zone(_, f) if f == zf::LPF && x <= 0.5 => b.push_str(&off),
        Target::Zone(_, f) if f == zf::XFCC && x < -0.5 => b.push_str(&cc_off),
        Target::Zone(_, f) => map::write_zone(f, if stepped { x.round() } else { x }, b),
        Target::Key(k) => {
            if k.starts_with("macro") || (unit == "%" && max <= 1.0) {
                use std::fmt::Write as _;
                let _ = write!(b, "{:.0} %", x * 100.0);
            } else {
                parts::write_value(if stepped { x.round() } else { x }, unit, stepped, b)
            }
        }
    };
    let mut text = String::new();
    fmt(shown, &mut text);
    hits.values.push((key.clone(), text));
    let k = m.k;
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        let kv = bd::look(l).map_or(0.0, |kl| kl.value);
        let kd = bd::look(l).map_or(0.0, |kl| kl.default);
        match look {
            Look::Well => well(b, s, m, p, rect, l.value, st),
            Look::Ring => {
                let c = pos2(rect.center().x, rect.top() + 25.0 * k);
                ring(b, k, p, c, 25.0 * k, kv, kd);
                bd::marks(b, c, 25.0 * k, s, st, l);
                let wr = Rect::from_min_size(
                    pos2(rect.center().x - 37.0 * k, rect.top() + 57.0 * k),
                    vec2(74.0, 22.0) * k,
                );
                well(
                    b,
                    s,
                    m,
                    p,
                    wr,
                    l.value,
                    State {
                        focused: false,
                        ..st
                    },
                );
            }
            Look::Beside => {
                let c = pos2(rect.left() + 25.0 * k, rect.top() + 25.0 * k);
                ring(b, k, p, c, 25.0 * k, kv, kd);
                bd::marks(b, c, 25.0 * k, s, st, l);
                let wr = Rect::from_min_size(
                    pos2(rect.left() + 33.0 * k, rect.top() + 15.0 * k),
                    vec2(46.0, 22.0) * k,
                );
                well(
                    b,
                    s,
                    m,
                    p,
                    wr,
                    l.value,
                    State {
                        focused: false,
                        ..st
                    },
                );
            }
        }
    };
    fn whole(r: Rect, _: &Style) -> Rect {
        r
    }
    fn under(r: Rect, _: &Style) -> Rect {
        let k = r.height() / 79.0;
        Rect::from_min_size(
            pos2(r.center().x - 37.0 * k, r.top() + 57.0 * k),
            vec2(74.0, 22.0) * k,
        )
    }
    fn beside(r: Rect, _: &Style) -> Rect {
        let k = r.height() / 50.0;
        Rect::from_min_size(
            pos2(r.left() + 33.0 * k, r.top() + 15.0 * k),
            vec2(46.0, 22.0) * k,
        )
    }
    let value: fn(Rect, &Style) -> Rect = match look {
        Look::Well => whole,
        Look::Ring => under,
        Look::Beside => beside,
    };
    let mut cell = controls::Cell::new(shown.clamp(min, max), min..=max, def)
        .log(log)
        .name(&name)
        .label(Src::Key(info.label_key))
        .format(&fmt)
        .wheel(true)
        .rings(&rings[..w.n])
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
    if stepped {
        if out.resp.dragged() {
            if let Some(x) = out.changed {
                ui.data_mut(|d| d.insert_temp(held_id, x));
            }
        } else if held.is_some() {
            ui.data_mut(|d| d.remove::<f32>(held_id));
        }
    }
    if let Some(x) = out.changed {
        let x = if stepped { x.round() } else { x };
        let now = match target {
            Target::Zone(n, f) => model::Zone::of(spec, n).map_or(def, |z| z.get(f)),
            Target::Key(k) => spec.get(k),
        };
        if x != now {
            match target {
                Target::Zone(n, f) => map::set_fields(app, track, spec, n, &[(f, x)], true),
                Target::Key(k) => app.set_inst_value(track, k, x, true),
            }
        }
    }
    if out.done {
        app.end_gesture();
    }
    // A modulation source dropped on it connects it.
    if spec.kind.modulatable(&key) {
        if let Some(src) = out.resp.dnd_release_payload::<&'static str>() {
            app.connect_modulation(track, *src, &key);
        }
    }
    hits.note(key, out.resp.rect);
    out.resp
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

/// A choice among `names` (a stepped key or a zone's field) as a menu's well at `r`
/// (screen): the list drops from it; learn takes it in the learn mode.
#[allow(clippy::too_many_arguments)]
fn choice(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ExemplarInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    target: Target<'_>,
    r: Rect,
    names: &[&str],
) {
    let key = key_of(target);
    let cur = match target {
        Target::Zone(n, f) => model::Zone::of(spec, n).map_or(0.0, |z| z.get(f)),
        Target::Key(k) => spec.get(k),
    };
    // A zone's crossfade controller and its keyswitch read −1 as none: the menu's first.
    let base = spec.kind.param(&key).map_or(0.0, |i| i.min);
    let i = ((cur - base).round().max(0.0) as usize).min(names.len().saturating_sub(1));
    let label = spec
        .kind
        .param(&key)
        .map_or(String::new(), |i| t(i.label_key));
    let word = t(names[i]);
    let id = egui::Id::new(("smp-st-menu", track.0, key.as_str()));
    let resp = press(ui, id, r, &label, &word);
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| menu_well(b, s, m, p, r, &word, st));
    let learning = crate::controllers::stepped_inst(app, ui, track, spec, &key, &resp);
    let labels: Vec<Src<'_>> = names.iter().map(|k| Src::Key(k)).collect();
    let items = parts::radio_items(&labels, Some(i));
    let open = resp.clicked() && !learning;
    if let Some(j) = parts::dropdown(ui, id.with("list"), r, s, &items, open) {
        let v = base + j as f32;
        match target {
            Target::Zone(n, f) => map::set_fields(app, track, spec, n, &[(f, v)], false),
            Target::Key(k) => app.set_inst_value(track, k, v, false),
        }
    }
    hits.values.push((key.clone(), word));
    hits.note(key, r);
}

/// An on/off as a lamp key at `r` (screen): its lamp lit when on, `word` beside it.
#[allow(clippy::too_many_arguments)]
fn lamp(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ExemplarInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    target: Target<'_>,
    r: Rect,
    word: Src<'_>,
) {
    let key = key_of(target);
    let on = match target {
        Target::Zone(n, f) => model::Zone::of(spec, n).is_some_and(|z| z.get(f) >= 0.5),
        Target::Key(k) => spec.get(k) >= 0.5,
    };
    let label = spec
        .kind
        .param(&key)
        .map_or(String::new(), |i| t(i.label_key));
    let state = t(if on {
        "face.exemplar.on"
    } else {
        "face.exemplar.off"
    });
    let resp = press(
        ui,
        egui::Id::new(("smp-st-lamp", track.0, key.as_str())),
        r,
        &label,
        &state,
    );
    let st = State::of(&resp, on);
    let k = m.k;
    with_brush(ui.painter(), |b| {
        let lift = if st.hovered { 0.14 } else { 0.08 };
        b.rrect(
            r,
            r.height() * 0.5,
            Fill::V(mix(p.key, p.white, lift), mix(p.key, p.black, 0.15)),
        );
        b.rrect_stroke(r, r.height() * 0.5, 0.8 * k, p.plate_edge);
        let c = pos2(r.left() + 11.0 * k, r.center().y);
        if on {
            b.circle(c, 6.0 * k, Fill::Solid(with_alpha(p.acc_t, 0.25)));
            b.circle(c, 3.4 * k, Fill::Solid(p.acc_t));
        } else {
            b.circle(c, 3.4 * k, Fill::Solid(mix(p.key, p.black, 0.45)));
            b.circle_stroke(c, 3.4 * k, 0.5 * k, p.black);
        }
        let tr = Rect::from_min_max(
            pos2(r.left() + 20.0 * k, r.top()),
            pos2(r.right() - 6.0 * k, r.bottom()),
        );
        sans(11.5, p.key_ink, true).put_in(b, s, m.tk, tr, egui::Align::Min, word);
        if st.focused {
            focus_ring(b, r, r.height() * 0.5, s);
        }
    });
    let learning = crate::controllers::stepped_inst(app, ui, track, spec, &key, &resp);
    if resp.clicked() && !learning {
        let v = if on { 0.0 } else { 1.0 };
        match target {
            Target::Zone(n, f) => map::set_fields(app, track, spec, n, &[(f, v)], false),
            Target::Key(k) => app.set_inst_value(track, k, v, false),
        }
    }
    hits.note(key, r);
}

/// The width a lamp key with `word` takes on the board.
fn lamp_w(ctx: &egui::Context, s: &Style, m: &Map, word: Src<'_>) -> f32 {
    tw(ctx, s, m, &sans(11.5, Color32::TRANSPARENT, true), word) + 34.0
}

/// The selected zone, when it is one of the instrument's.
fn chosen(app: &CantusApp, spec: &NativeSpec) -> Option<(usize, model::Zone)> {
    let n = app.inst.sampler.selected?;
    model::Zone::of(spec, n).map(|z| (n, z))
}

// ---- the window ----------------------------------------------------------------------------

/// The Edit view as the station in `area` (the body under the header, over the keyboard when
/// it shows): the board at the window's scale, and under it — scrolled to — the rest of the
/// zone and the instrument's own cards.
pub fn view(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    track: TrackId,
    spec: &NativeSpec,
    s: &Style,
    area: Rect,
) {
    let p = pal();
    let mut face = std::mem::take(&mut app.inst.sampler.station);
    face.hits.controls.clear();
    face.hits.values.clear();
    face.hits.lit.clear();
    face.hits.heads = 0;
    let bh = area
        .height()
        .min(area.width() * (WINDOW.1 - 52.0) / WINDOW.0);
    let k = Map::instrument(
        Rect::from_min_size(area.min, vec2(area.width(), bh)),
        WINDOW.0,
        WINDOW.1,
    )
    .k;
    let zones = model::zones(spec).len();
    let cards_w = (WINDOW.0 - 28.0) * k;
    let ctx = ui.ctx().clone();
    let cards_h = super::cards::instrument_cards_height(&ctx, s, cards_w, zones);
    egui::ScrollArea::vertical()
        .id_salt(("smp-station", track.0))
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let top = ui.max_rect().min;
            // The board from the top: in a body taller than the board's shape (a tall
            // window) it stays at the top, the second screen under it.
            let bh = area
                .height()
                .min(area.width() * (WINDOW.1 - 52.0) / WINDOW.0);
            let m = Map::instrument(
                Rect::from_min_size(top, vec2(area.width(), bh)),
                WINDOW.0,
                WINDOW.1,
            );
            let more_top = BODY_END + 4.0;
            let more_h = rows::more_height();
            let cards_top = m.p(0.0, more_top + more_h + 12.0).y;
            let total = (cards_top + cards_h + 14.0 * k - top.y).max(area.height());
            let (content, _) = ui.allocate_exact_size(vec2(area.width(), total), Sense::hover());
            with_brush(ui.painter(), |b| case(b, content, k, &p));
            let hits = &mut face.hits;
            glass::map(app, ui, s, &m, &p, hits, track, spec);
            glass::sample(app, ui, s, &m, &p, hits, track, spec);
            glass::seam(app, ui, s, &m, &p, hits, track, spec);
            rows::inspector(app, ui, s, &m, &p, hits, track, spec);
            foot(
                app,
                ui,
                s,
                &m,
                &p,
                &mut face.macro_page,
                &mut face.hits,
                track,
                spec,
            );
            rows::more(app, ui, s, &m, &p, &mut face.hits, track, spec, more_top);
            let cr = Rect::from_min_size(pos2(m.p(14.0, 0.0).x, cards_top), vec2(cards_w, cards_h));
            super::cards::instrument_cards(app, ui, track, spec, s, cr);
            head(app, ui, s, &m, &p, &mut face.hits, track, spec);
            // Last, so its lists drop over what is under them.
            toolbar(app, ui, s, &m, &p, &mut face.hits, track, spec);
        });
    face.hits.macro_page = face.macro_page;
    app.inst.sampler.station = face;
}

/// A row of pills on the board from `x` (baseline row at `y`, 24 tall): their rects.
fn pill_rects(
    ctx: &egui::Context,
    s: &Style,
    m: &Map,
    x: f32,
    y: f32,
    labels: &[Src<'_>],
    pad: f32,
) -> (Vec<Rect>, f32) {
    let mut out = Vec::with_capacity(labels.len());
    let mut x = x;
    for l in labels {
        let w = tw(ctx, s, m, &sans(11.5, Color32::TRANSPARENT, true), *l) + 2.0 * pad;
        out.push(m.r(x, y, w, 24.0));
        x += w + 4.0;
    }
    (out, x)
}

/// The body's first row: Import, Export SFZ…, Drum rows, the round robin's order, the
/// quality — each a unit, as the board sets them.
#[allow(clippy::too_many_arguments)]
fn toolbar(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ExemplarInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
) {
    let ctx = ui.ctx().clone();
    let y = 36.0;
    // Import ▾: samples, a folder, an instrument file, a loop to slice.
    let ir = m.r(14.0, y, 104.0, 24.0);
    let id = egui::Id::new(("smp-st-import", track.0));
    let resp = press(ui, id, ir, &t("smp.import"), &t("face.exemplar.import_tip"));
    let st = State::of(&resp, false);
    let pending = app.inst.sampler.pending_sf2.is_some();
    let word = t(if pending {
        "face.exemplar.sf2"
    } else {
        "smp.import"
    });
    with_brush(ui.painter(), |b| menu_well(b, s, m, p, ir, &word, st));
    hits.note("import", ir);
    let items = [
        crate::kit::menu::Item::action(Src::Key("smp.import_samples")),
        crate::kit::menu::Item::action(Src::Key("smp.import_folder")),
        crate::kit::menu::Item::action(Src::Key("smp.import_instrument")),
        crate::kit::menu::Item::action(Src::Key("slicer.slice_file")),
    ];
    if pending {
        super::cards::sf2_chooser(app, ui, track, ir, s);
    } else if let Some(i) = parts::dropdown(ui, id.with("list"), ir, s, &items, resp.clicked()) {
        super::cards::import_pick(app, track, i);
    }
    // Export SFZ…, Drum rows.
    let (ex, x) = pill_rects(&ctx, s, m, 124.0, y, &[Src::Key("smp.export_sfz")], 14.0);
    let r = ex[0];
    let resp = press(
        ui,
        id.with("export"),
        r,
        &t("smp.export_sfz"),
        &t("face.exemplar.export_tip"),
    );
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        pill(b, s, m, p, r, Src::Key("smp.export_sfz"), false, st, 11.5)
    });
    if resp.clicked() {
        super::cards::export_sfz(app, spec);
    }
    hits.note("export", r);
    let (kr, x) = pill_rects(&ctx, s, m, x + 10.0, y, &[Src::Key("smp.kit")], 14.0);
    let r = kr[0];
    let on = spec.get("kit") >= 0.5;
    let resp = press(ui, id.with("kit"), r, &t("smp.kit"), &t("smp.kit_tip"));
    let st = State::of(&resp, on);
    with_brush(ui.painter(), |b| {
        pill(b, s, m, p, r, Src::Key("smp.kit"), on, st, 11.5)
    });
    let learning = crate::controllers::stepped_inst(app, ui, track, spec, "kit", &resp);
    if resp.clicked() && !learning {
        app.set_inst_value(track, "kit", if on { 0.0 } else { 1.0 }, false);
    }
    hits.note("kit", r);
    // ROUND ROBIN By note · In order; QUALITY Draft … Best: the labels and gaps shrink to
    // keep the row inside the window (Spanish's words are longer).
    let rr_names = [Src::Key("smp.rr.by_note"), Src::Key("smp.rr.in_order")];
    let q_names = [
        Src::Key("smp.q.draft"),
        Src::Key("smp.q.standard"),
        Src::Key("smp.q.high"),
        Src::Key("smp.q.best"),
    ];
    let lab = caps(11.5, p.dim, 0.12);
    let rr_w = tw(&ctx, s, m, &lab, Src::Key("face.exemplar.rr"));
    let q_w = tw(&ctx, s, m, &lab, Src::Key("smp.quality"));
    let (_, a) = pill_rects(&ctx, s, m, 0.0, y, &rr_names, 14.0);
    let (_, bq) = pill_rects(&ctx, s, m, 0.0, y, &q_names, 11.0);
    let need = 22.0 + rr_w + 10.0 + a + 22.0 + q_w + 10.0 + bq;
    let gap = if x + need <= WINDOW.0 - 14.0 {
        1.0
    } else {
        0.5
    };
    let mut x = x + 22.0 * gap;
    with_brush(ui.painter(), |b| {
        lab.put(
            b,
            s,
            m,
            (x, y + 16.0),
            rr_w + 4.0,
            Align2::LEFT_CENTER,
            Src::Key("face.exemplar.rr"),
        );
    });
    x += rr_w + 10.0;
    let (rects, nx) = pill_rects(&ctx, s, m, x, y, &rr_names, 14.0);
    seg(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "rr.order",
        &rects,
        &rr_names,
        "smp.rr_order",
    );
    x = nx + 22.0 * gap;
    with_brush(ui.painter(), |b| {
        lab.put(
            b,
            s,
            m,
            (x, y + 16.0),
            q_w + 4.0,
            Align2::LEFT_CENTER,
            Src::Key("smp.quality"),
        );
    });
    x += q_w + 10.0;
    let (rects, _) = pill_rects(&ctx, s, m, x, y, &q_names, 11.0);
    seg(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "quality",
        &rects,
        &q_names,
        "smp.quality",
    );
}

/// A stepped key as pills (`rects`, one per name): the lit one is its value; learn takes it.
#[allow(clippy::too_many_arguments)]
fn seg(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ExemplarInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    key: &'static str,
    rects: &[Rect],
    names: &[Src<'_>],
    name_key: &str,
) {
    let cur = spec.get(key).round().max(0.0) as usize;
    let tips: &[&str] = if key == "quality" {
        &[
            "smp.q.draft_tip",
            "smp.q.standard_tip",
            "smp.q.high_tip",
            "smp.q.best_tip",
        ]
    } else {
        &["smp.rr.by_note_tip", "smp.rr.in_order_tip"]
    };
    for (i, (r, l)) in rects.iter().zip(names).enumerate() {
        let tip = tips.get(i).map(|k| t(k)).unwrap_or_default();
        let resp = press(
            ui,
            egui::Id::new(("smp-st-seg", track.0, key, i)),
            *r,
            &t(name_key),
            &tip,
        );
        let st = State::of(&resp, cur == i);
        with_brush(ui.painter(), |b| {
            pill(b, s, m, p, *r, *l, cur == i, st, 11.5)
        });
        let learning = crate::controllers::stepped_inst(app, ui, track, spec, key, &resp);
        if resp.clicked() && !learning && cur != i {
            app.set_inst_value(track, key, i as f32, false);
        }
        hits.note(format!("{key}.{i}"), *r);
    }
}

/// The map's head: its name, the import notes when there are some, the root's legend, the
/// zones and the memory they take, Fit.
#[allow(clippy::too_many_arguments)]
fn head(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ExemplarInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
) {
    let ctx = ui.ctx().clone();
    let tel = app.inst_telemetry();
    let n = model::zones(spec).len();
    let info = tf(
        "face.exemplar.zones_mem",
        &[
            ("n", &n.to_string()),
            (
                "mib",
                &format!("{:.1}", tel[cantus_engine::inst::sampler::tel::MEMORY_MIB]),
            ),
        ],
    );
    let fit_w = tw(
        &ctx,
        s,
        m,
        &sans(11.5, Color32::TRANSPARENT, true),
        Src::Key("smp.fit"),
    ) + 28.0;
    let fr = m.r(626.0 - fit_w, 68.0, fit_w, 22.0);
    let resp = press(
        ui,
        egui::Id::new(("smp-st-fit", track.0)),
        fr,
        &t("smp.fit"),
        &t("smp.fit_tip"),
    );
    let st = State::of(&resp, false);
    if resp.clicked() {
        app.inst.sampler.keys = None;
    }
    hits.note("fit", fr);
    let dim = sans(11.5, p.dim, false);
    let info_w = tw(&ctx, s, m, &dim, Src::Str(&info));
    let root_w = tw(
        &ctx,
        s,
        m,
        &sans(11.5, p.label, false),
        Src::Key("face.exemplar.root"),
    );
    let rx = 626.0 - fit_w - 12.0 - info_w - 22.0 - root_w;
    let notes = app.inst.sampler.log.len();
    let notes_word = tf("smp.log_n", &[("n", &notes.to_string())]);
    let notes_w = lamp_w(&ctx, s, m, Src::Str(&notes_word));
    let nr = m.r(rx - 20.0 - notes_w, 69.0, notes_w, 20.0);
    with_brush(ui.painter(), |b| {
        name(
            b,
            s,
            m,
            p,
            (20.0, 82.0),
            200.0,
            Src::Key("face.exemplar.map"),
        );
        pill(b, s, m, p, fr, Src::Key("smp.fit"), false, st, 11.5);
        dim.put(
            b,
            s,
            m,
            (626.0 - fit_w - 12.0, 82.0),
            info_w + 4.0,
            Align2::RIGHT_CENTER,
            Src::Str(&info),
        );
        b.polygon(
            &[m.p(rx - 4.5, 82.0), m.p(rx, 75.0), m.p(rx + 4.5, 82.0)],
            p.teal,
        );
        sans(11.5, p.label, false).put(
            b,
            s,
            m,
            (rx + 9.0, 82.0),
            root_w + 4.0,
            Align2::LEFT_CENTER,
            Src::Key("face.exemplar.root"),
        );
    });
    // The import notes: a lamp key that shows them over the map.
    if notes > 0 {
        let resp = press(
            ui,
            egui::Id::new(("smp-st-notes", track.0)),
            nr,
            &t("smp.card.log"),
            &notes_word,
        );
        let on = app.inst.sampler.show_log;
        let st = State::of(&resp, on);
        let k = m.k;
        with_brush(ui.painter(), |b| {
            b.rrect(
                nr,
                nr.height() * 0.5,
                Fill::V(mix(p.key, p.white, 0.08), mix(p.key, p.black, 0.15)),
            );
            b.rrect_stroke(nr, nr.height() * 0.5, 0.8 * k, p.plate_edge);
            let c = pos2(nr.left() + 11.0 * k, nr.center().y);
            b.circle(
                c,
                3.4 * k,
                Fill::Solid(if on {
                    p.acc_t
                } else {
                    mix(p.key, p.black, 0.45)
                }),
            );
            let tr = Rect::from_min_max(pos2(nr.left() + 20.0 * k, nr.top()), nr.max);
            sans(11.5, p.key_ink, true).put_in(
                b,
                s,
                m.tk,
                tr,
                egui::Align::Min,
                Src::Str(&notes_word),
            );
            if st.focused {
                focus_ring(b, nr, nr.height() * 0.5, s);
            }
        });
        if resp.clicked() {
            app.inst.sampler.show_log = !on;
        }
        hits.note("notes", nr);
        if on {
            let h = super::cards::notes_height(app, s).min(m.s(200.0));
            let r = Rect::from_min_size(m.p(56.0, 104.0), vec2(m.s(540.0), h));
            super::cards::notes_card(app, ui, r, s);
        }
    }
}

/// The modulation source's family colour, as the board paints its dot.
fn family(p: &ExemplarInk, tag: &str) -> Color32 {
    if tag.starts_with("env") {
        p.src_env
    } else if matches!(tag, "mw" | "at" | "pb" | "expr" | "sus") || tag.starts_with("mpe") {
        p.src_play
    } else {
        p.src_int
    }
}

/// The foot: the macros (a ring each, its name over it, its value beside it; two to a page)
/// and the modulation sources as pills coloured by family — each a source you drag onto a
/// number.
#[allow(clippy::too_many_arguments)]
fn foot(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ExemplarInk,
    page: &mut usize,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
) {
    use cantus_core::inst::modulation::{self as md, MACRO_KEYS};
    let ctx = ui.ctx().clone();
    let (x, y, h) = (14.0, 540.0, 106.0);
    let mw = 232.0;
    let shown = crate::views::inst::frame::macros_shown(spec);
    let names = crate::views::inst::frame::macro_names(spec, &shown);
    let pages = shown.len().div_ceil(2).max(1);
    *page = (*page).min(pages - 1);
    with_brush(ui.painter(), |b| {
        panel(b, m, p, (x, y, mw, h));
        name(
            b,
            s,
            m,
            p,
            (x + 14.0, y + 22.0),
            140.0,
            Src::Key("shell.macros"),
        );
        panel(b, m, p, (x + mw + 12.0, y, 612.0 - mw - 12.0, h));
        name(
            b,
            s,
            m,
            p,
            (x + mw + 26.0, y + 22.0),
            300.0,
            Src::Key("face.exemplar.sources"),
        );
    });
    // More macros than a page: ‹ › in the head.
    if pages > 1 {
        for (j, (dx, word)) in [(-38.0, "\u{2039}"), (-18.0, "\u{203a}")]
            .into_iter()
            .enumerate()
        {
            let r = m.r(x + mw + dx, y + 8.0, 16.0, 18.0);
            let resp = press(
                ui,
                egui::Id::new(("smp-st-macro-page", track.0, j)),
                r,
                &t("shell.macros"),
                &tf(
                    "face.exemplar.macro_page",
                    &[("n", &(*page + 1).to_string()), ("of", &pages.to_string())],
                ),
            );
            let st = State::of(&resp, false);
            with_brush(ui.painter(), |b| {
                let c = if st.hovered { p.acc_t } else { p.dim };
                sans(14.0, c, true).put_in(b, s, m.tk, r, egui::Align::Center, Src::Str(word));
            });
            if resp.clicked() {
                *page = if j == 0 {
                    (*page + pages - 1) % pages
                } else {
                    (*page + 1) % pages
                };
            }
            hits.note(format!("macro_page.{j}"), r);
        }
    }
    for (i, (&mi, label)) in shown.iter().zip(&names).skip(*page * 2).take(2).enumerate() {
        let cx = x + 38.0 + i as f32 * 112.0;
        let key: &'static str = MACRO_KEYS[mi];
        let lr = m.r(cx - 25.0, y + 34.0, 104.0, 14.0);
        with_brush(ui.painter(), |b| {
            caps(11.5, p.label, 0.06).put(
                b,
                s,
                m,
                (cx + 30.0, y + 44.0),
                104.0,
                Align2::CENTER_CENTER,
                Src::Str(label),
            );
        });
        // Its name is the source: drag it onto a number to modulate it with the macro.
        crate::views::inst::frame::drag_source(ui, lr, key);
        let r = m.r(cx - 25.0, y + 51.0, 104.0, 50.0);
        number(
            app,
            ui,
            s,
            m,
            p,
            hits,
            track,
            spec,
            Target::Key(key),
            r,
            Look::Beside,
        );
    }
    // The sources, in two rows: their padding narrows when the words are longer (Spanish's
    // SUELTA, RUEDA, SOST).
    let (sx, right) = (x + mw + 26.0, x + 612.0 - 10.0);
    let chips: Vec<(&'static str, String, usize, f32, f32)> = spec
        .kind
        .sources()
        .iter()
        .filter(|t| !t.starts_with("macro") && md::source(t).is_some())
        .map(|tag| {
            let label = crate::views::inst::frame::source_label(tag);
            let count = md::connections(spec).filter(|c| c.src == *tag).count();
            let count_w = if count > 0 {
                tw(&ctx, s, m, &mono(10.5, p.dim), Src::Str(&count.to_string())) + 4.0
            } else {
                0.0
            };
            let lw = tw(&ctx, s, m, &sans(11.0, p.key_ink, true), Src::Str(&label));
            (*tag, label, count, count_w, lw)
        })
        .collect();
    let rows_at = |pad: f32, gap: f32| {
        let (mut px, mut rows) = (sx, 1);
        for c in &chips {
            let pw = c.4 + pad + c.3;
            if px + pw > right {
                px = sx;
                rows += 1;
            }
            px += pw + gap;
        }
        rows
    };
    let (pad, gap) = [(22.0, 4.0), (18.0, 3.0), (15.0, 3.0), (12.0, 2.0)]
        .into_iter()
        .find(|(pd, g)| rows_at(*pd, *g) <= 2)
        .unwrap_or((12.0, 2.0));
    let (mut px, mut py) = (sx, y + 36.0);
    for (tag, label, count, count_w, lw) in &chips {
        let (tag, count, count_w) = (*tag, *count, *count_w);
        let pw = lw + pad + count_w;
        if px + pw > right {
            px = sx;
            py += 31.0;
        }
        let r = m.r(px, py, pw, 24.0);
        let k = m.k;
        let hovered = ui.rect_contains_pointer(r);
        with_brush(ui.painter(), |b| {
            let lift = if hovered { 0.14 } else { 0.08 };
            b.rrect(
                r,
                12.0 * k,
                Fill::V(mix(p.key, p.white, lift), mix(p.key, p.black, 0.15)),
            );
            b.rrect_stroke(r, 12.0 * k, 0.8 * k, p.plate_edge);
            let inset = pad * 9.5 / 22.0;
            b.circle(
                m.p(px + inset, py + 12.0),
                3.2 * k,
                Fill::Solid(family(p, tag)),
            );
            sans(11.0, p.key_ink, true).put(
                b,
                s,
                m,
                (px + inset + 6.5, py + 16.0),
                lw + 2.0,
                Align2::LEFT_CENTER,
                Src::Str(label),
            );
            if count > 0 {
                mono(10.5, p.dim).put(
                    b,
                    s,
                    m,
                    (px + pw - pad * 6.0 / 22.0, py + 16.0),
                    count_w,
                    Align2::RIGHT_CENTER,
                    Src::Str(&count.to_string()),
                );
            }
        });
        crate::views::inst::frame::drag_source(ui, r, tag);
        hits.note(format!("src.{tag}"), r);
        px += pw + gap;
    }
    let _ = app;
}
