//! Saltus as **the leap** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces3/saltus-A.png`, «El salto», and `saltus-A-harmony.png`,
//! `-octave.png`, `-pedal.png`): the leap is the face. A big keyboard across a
//! vacuum-fluorescent glass (`saltus_glass.rs`), the notes heard lit on it, each voice's leap
//! arcing from them to where it lands — over the keys going up, under them going down — as
//! thick as the voice is loud and named beside its arcs. At the left a strip per voice in its
//! colour (Interval the hero ring with its printed scale; Fine, Level, Balance); each mode
//! re-lays the same face — Harmony counts in degrees, Octave's strips are the octaves below
//! and above with the style, Pedal's are the pedal and what plays it. Sound (Engine,
//! Formants, Throat, Reference A4) and Mix (Dry, Output) are one calm row at the foot in
//! every mode.
//!
//! Its skin is the unit's (ADR 0074's sheet): a stage harmoniser at night — graphite
//! anodised plates finely brushed, chartreuse light for voice 1 and the note heard, lilac
//! for voice 2, value rings without bodies, sliding pills, printed legends and rules. The
//! glass stays dark in every theme; in Night its leaps bloom (the kit's glow rings).
//!
//! The glass draws the unit's telemetry (the notes heard, the pedal as followed, the
//! voices' shifts); it holds what it last heard when the sound stops, and then the face asks
//! for no frame (ADR 0106).

use super::super::board::{self as bd, Map, Words};
use super::super::host::FxHost;
use super::super::{controls, frame, modfx};
use super::glass::{self, sans, text_w, Heard, Scene, GLASS};
use super::words;
use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{SaltusInk, SaltusPal, SALTUS_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_dsp::saltus::{Mode, OctaveStyle, Path, SaltusSettings};
use egui::{pos2, vec2, Align2, Color32, Rect, Sense};
use std::fmt::Write as _;

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1260.0, 800.0);
/// The two strips, the Sound and Mix plates (board x, y, w, h).
const STRIPS: [(f32, f32, f32, f32); 2] = [(16.0, 46.0, 276.0, 292.0), (16.0, 348.0, 276.0, 292.0)];
const SOUND: (f32, f32, f32, f32) = (16.0, 652.0, 876.0, 116.0);
const MIX: (f32, f32, f32, f32) = (904.0, 652.0, 340.0, 116.0);
/// The strips' small rings: their radius and their row's top under the strip's top.
const SMALL_R: f32 = 23.0;
const SMALL_TOP: f32 = 190.0;
const HERO_R: f32 = 46.0;
/// How long the glass may wait for new telemetry before the face rests.
const STALE_S: f64 = 0.25;

/// Where each control was drawn last frame (tests point at them).
#[derive(Clone, Debug)]
pub struct Hits {
    /// Each knob drawn: its key and its cell.
    pub knobs: Vec<(&'static str, Rect)>,
    /// Shift, Harmony, Octave, Pedal: the glass's pills.
    pub modes: [Rect; 4],
    /// The pills' two places: the engine, the formants, the octave's style, what plays the
    /// pedal (`Rect::NOTHING` where the mode shows none).
    pub engine: [Rect; 2],
    pub formant: [Rect; 2],
    pub ostyle: [Rect; 2],
    pub wsrc: [Rect; 2],
    /// Harmony's menus on the glass, and the Pedal's «Notes from».
    pub chips: glass::Chips,
    pub notes: Rect,
    /// The glass.
    pub glass: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            knobs: Vec::new(),
            modes: [n; 4],
            engine: [n; 2],
            formant: [n; 2],
            ostyle: [n; 2],
            wsrc: [n; 2],
            chips: glass::Chips::default(),
            notes: n,
            glass: n,
        }
    }
}

impl Hits {
    /// The cell of `key`'s knob, if one was drawn.
    pub fn knob(&self, key: &str) -> Option<Rect> {
        self.knobs.iter().find(|(k, _)| *k == key).map(|(_, r)| *r)
    }
}

/// What of the telemetry moves the glass: the notes heard and how many, the pedal as
/// followed, the voices' shifts.
type Reading = ([f32; 6], usize, f32, [Option<f32>; 3]);

/// What the face remembers between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    /// What the glass shows now (tests read it).
    pub scene: Option<Scene>,
    /// What the unit last heard, and on which of its engines.
    held: Heard,
    held_path: Option<u8>,
    /// The telemetry's reading last frame, and when it last moved: the glass moves while
    /// the unit sends new readings; when they hold, the face rests.
    last: Option<Reading>,
    moved_at: Option<f64>,
    /// A landing held by the pointer (Shift).
    drag: Option<usize>,
    buf: String,
}

impl Face {
    /// The glass moves: frames wanted.
    pub fn live(&self) -> bool {
        self.moved_at.is_some() || self.drag.is_some()
    }

    /// Note this frame's telemetry at `now` (seconds): what is heard, what was last heard.
    fn hear(&mut self, t: &[f32; 64], ss: &SaltusSettings, now: f64) -> Heard {
        let r = cantus_engine::fx::saltus::read(t);
        let valid = r.sample_rate > 0.0;
        let notes = r.heard();
        let mut h = Heard {
            pedal: if valid { r.pedal } else { ss.pedal },
            shifts: [r.shifts[0], r.shifts[1]],
            held: r.held,
            ..Heard::default()
        };
        if !notes.is_empty() {
            let n = notes.len().min(h.notes.len());
            self.held.notes[..n].copy_from_slice(&notes[..n]);
            self.held.n = n;
            self.held_path = Some(r.path);
        }
        // Held while the sound is gone, as long as the engine that heard it still runs.
        let path = match cantus_dsp::saltus::path_of(ss) {
            Path::Psola => 0,
            Path::Poly => 1,
            Path::Divider => 2,
        };
        if self.held_path == Some(path) {
            h.notes = self.held.notes;
            h.n = self.held.n;
        }
        let mut key_notes = [0.0f32; 6];
        let n = notes.len().min(6);
        key_notes[..n].copy_from_slice(&notes[..n]);
        let key = (key_notes, n, r.pedal, r.shifts);
        if valid && self.last.is_some_and(|l| l != key) {
            self.moved_at = Some(now);
        } else if self.moved_at.is_some_and(|w| now - w > STALE_S || now < w) {
            self.moved_at = None;
        }
        if valid {
            self.last = Some(key);
        }
        h
    }
}

/// The engine's latency for settings `t` at `sr`, as the pills and the tail say it.
fn latency_words(t: &SaltusSettings, sr: f32, out: &mut String) {
    let lat = cantus_dsp::saltus::latency_for(t, sr);
    if lat == 0 {
        out.push_str(frame::tr("saltus.d.no_latency"));
    } else {
        controls::write_readout(lat as f32 / sr.max(1.0) * 1000.0, "ms", out);
    }
}

/// The glass's tail: what the engine running does and what it costs.
fn tail(ss: &SaltusSettings, sr: f32, out: &mut String) {
    out.clear();
    if ss.mode == Mode::Harmony {
        return;
    }
    let key = match cantus_dsp::saltus::path_of(ss) {
        Path::Poly => "face.saltus.tail_poly",
        Path::Divider => "face.saltus.tail_analog",
        Path::Psola if ss.mode == Mode::Octave => "face.saltus.tail_clean",
        Path::Psola => "face.saltus.tail_mono",
    };
    out.push_str(frame::tr(key));
    if cantus_dsp::saltus::path_of(ss) != Path::Divider {
        out.push_str(", ");
        latency_words(ss, sr, out);
    }
}

/// Everything the face draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    t: &[f32; 64],
    ss: &SaltusSettings,
) {
    let m = Map::window_of(body, WINDOW.0, WINDOW.1);
    let time = ui.input(|i| i.time);
    let s = modfx::body(s).scaled(m.k);
    let p = SaltusPal::pick(&SALTUS_ROOMS, &crate::kit::tokens::current());
    let face = &mut st.leap;
    let heard = face.hear(t, ss, time);
    let sc = Scene::of(ss, &heard);
    let (gx, gy, gw, gh) = GLASS;
    face.hits.glass = m.r(gx, gy, gw, gh);
    st.display = Some(face.hits.glass);
    let sr = host.sample_rate();
    let mut buf = std::mem::take(&mut face.buf);
    tail(ss, sr, &mut buf);
    with_brush(&ui.painter_at(body), |b| {
        b.rect(
            b.snap_rect(m.r(0.0, 38.0, WINDOW.0, WINDOW.1 - 62.0)),
            Fill::Solid(p.deck),
        );
        for (i, r) in STRIPS.iter().enumerate() {
            anodised(b, &m, &p, *r);
            let (x, y, w, h) = *r;
            let col = strip_colour(&p, ss.mode, i);
            b.rrect(
                m.r(x + w - 4.0, y + 10.0, 2.5, h - 20.0),
                m.k,
                Fill::Solid(with_alpha(col, 0.85)),
            );
            legend(
                b,
                &s,
                &m,
                &p,
                (x + 14.0, y + 26.0),
                w - 28.0,
                STRIP_TITLES[ss.mode as usize][i],
                Some(col),
            );
        }
        anodised(b, &m, &p, SOUND);
        anodised(b, &m, &p, MIX);
        legend(
            b,
            &s,
            &m,
            &p,
            (30.0, 676.0),
            848.0,
            "saltus.card.sound",
            None,
        );
        legend(
            b,
            &s,
            &m,
            &p,
            (918.0, 676.0),
            312.0,
            "saltus.card.mix",
            None,
        );
        let tail = buf.clone();
        glass::paint(b, &s, &m, &p, &sc, &tail, &mut buf);
    });
    // The glass's own gesture first: the pills and menus on it, made after, answer first.
    if ss.mode == Mode::Shift {
        glass::drag(host, ui, &m, &sc, &mut face.drag, face.hits.glass);
    } else if ui.rect_contains_pointer(face.hits.glass) {
        hint::set_text(
            ui.ctx(),
            frame::tr("saltus.d.leap_tip"),
            frame::tr(glass::EXPLAIN[ss.mode as usize]),
            Caps::NONE,
        );
    }
    face.hits.modes = glass::modes(host, ui, &s, &m, &p);
    face.hits.chips = glass::chips(host, ui, &s, &m, &p, ss);
    face.buf = buf;
    let hits = &mut face.hits;
    hits.knobs.clear();
    strips(host, ui, &s, &m, &p, ss, hits);
    foot(host, ui, &s, &m, &p, ss, hits);
    st.leap.scene = Some(sc);
}

/// Each mode's strips' titles: the voices, the octaves below and above, the pedal and what
/// plays it.
const STRIP_TITLES: [[&str; 2]; 4] = [
    ["saltus.card.voice1", "saltus.card.voice2"],
    ["saltus.card.voice1", "saltus.card.voice2"],
    ["face.saltus.below", "face.saltus.above"],
    ["saltus.l.pedal", "saltus.card.played"],
];

/// A strip's colour: voice 1's chartreuse, voice 2's lilac (Octave's below is lilac, as its
/// leaps are; the pedal's both are chartreuse).
fn strip_colour(p: &SaltusInk, mode: Mode, i: usize) -> Color32 {
    match (mode, i) {
        (Mode::Shift | Mode::Harmony, 0) | (Mode::Octave, 1) | (Mode::Whammy, _) => p.c1,
        _ => p.c2,
    }
}

/// An anodised plate: its shadow, a soft gradient down it, a fine horizontal brushing, a lit
/// top edge.
fn anodised(b: &mut Brush, m: &Map, p: &SaltusInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    b.rrect(
        r.translate(vec2(0.0, 2.0 * k)),
        6.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    b.rrect(r, 6.0 * k, Fill::V(p.plate0, p.plate1));
    b.rrect_stroke(r, 6.0 * k, k, p.edge);
    let ink = if p.light { p.black } else { p.white };
    // The board's lines are half a point: under a pixel they are drawn a pixel wide with
    // the ink they would have spread over it.
    let px = 1.0 / b.ppp();
    let (lw, thin) = if 0.5 * k < px {
        (px, 0.3 * k / px)
    } else {
        (0.5 * k, 0.6)
    };
    let mut i = 0;
    let mut yy = y + 3.0;
    while yy < y + h - 2.0 {
        let a = thin * p.brush * (0.6 + 0.4 * ((i * 7) % 5) as f32 / 4.0);
        b.hline(
            m.p(x + 4.0, 0.0).x,
            m.p(x + w - 4.0, 0.0).x,
            m.p(0.0, yy).y,
            lw,
            with_alpha(ink, a),
        );
        yy += 3.0;
        i += 1;
    }
    let lip = if p.light { 0.6 } else { 0.10 };
    b.hline(
        m.p(x + 6.0, 0.0).x,
        m.p(x + w - 6.0, 0.0).x,
        m.p(0.0, y + 0.8).y,
        0.8 * k,
        with_alpha(p.white, lip),
    );
}

/// A printed section name in spaced capitals (a colour bar before it, if the section is a
/// voice's) with a rule after it to the section's edge.
#[allow(clippy::too_many_arguments)]
fn legend(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SaltusInk,
    (x, y): (f32, f32),
    w: f32,
    key: &'static str,
    col: Option<Color32>,
) {
    let k = m.k;
    let mut tx = x;
    if let Some(col) = col {
        b.rrect(m.r(x, y - 10.0, 3.0, 12.0), k, Fill::Solid(col));
        tx += 9.0;
    }
    let words = sans(12.0, p.label, Weight::SemiBold).caps(12.0 * 0.16);
    words.put(b, s, m, (tx, y), w, Align2::LEFT_CENTER, Src::Key(key));
    let x0 = tx + text_w(b, s, m, &words, Src::Key(key)) + 10.0;
    let end = x + w;
    if x0 < end {
        let yy = b.snap_mid(m.p(0.0, y - 4.0).y);
        b.hline(m.p(x0, 0.0).x, m.p(end, 0.0).x, yy, k, p.rule);
    }
}

/// A value ring without a body (`KnobShape::Arc`, fine strokes) at board `(cx, cy)`, radius
/// `r`: the track round the travel, the value's arc from `from` in `col`, a faint hub, the
/// centre dot and a short pointer. `dim`: it does nothing now, it recedes.
#[allow(clippy::too_many_arguments)]
fn ring(
    b: &mut Brush,
    m: &Map,
    p: &SaltusInk,
    (cx, cy): (f32, f32),
    r: f32,
    v: f32,
    from: f32,
    col: Color32,
    dim: bool,
) {
    let k = m.k;
    let c = m.p(cx, cy);
    let fade = |x: Color32| if dim { mix(x, p.plate1, 0.5) } else { x };
    let gap = 4f32.to_radians();
    b.arc(
        c,
        r * k,
        part::ang(0.0) - gap,
        part::ang(1.0) + gap,
        2.4 * k,
        fade(p.track),
        false,
    );
    if (v - from).abs() > 1e-3 {
        b.arc(
            c,
            r * k,
            part::ang(v.min(from)),
            part::ang(v.max(from)),
            3.6 * k,
            fade(col),
            true,
        );
    }
    b.circle(c, (r - 7.0) * k, Fill::Solid(with_alpha(fade(p.hub), 0.55)));
    b.circle(c, 2.2 * k, Fill::Solid(fade(col)));
    let a = part::ang(v);
    b.segment(
        part::at(c, (r - 12.0) * k, a),
        part::at(c, (r - 3.0) * k, a),
        2.2 * k,
        fade(col),
        true,
    );
}

/// A readout in its well (screen `well`): the number, then its unit set apart in a dim ink,
/// the pair centred; a readout with no unit centred whole.
#[allow(clippy::too_many_arguments)]
fn readout(b: &mut Brush, s: &Style, m: &Map, p: &SaltusInk, well: Rect, text: &str, dim: bool) {
    let (num, unit) = bd::split(text);
    let value = Words::new(12.5, if dim { p.dim } else { p.ink }).mono();
    let units = sans(11.0, p.dim, Weight::Regular);
    let vw = text_w(b, s, m, &value, Src::Str(num)) * m.k;
    let uw = if unit.is_empty() {
        0.0
    } else {
        text_w(b, s, m, &units, Src::Str(unit)) * m.k + 4.0 * m.k
    };
    let x0 = well.center().x - (vw + uw) * 0.5;
    let band = |x: f32, w: f32| {
        Rect::from_min_max(pos2(x, well.top()), pos2(x + w + 2.0 * m.k, well.bottom()))
    };
    value.put_in(b, s, m.tk, band(x0, vw), egui::Align::Min, Src::Str(num));
    if !unit.is_empty() {
        units.put_in(
            b,
            s,
            m.tk,
            band(x0 + vw + 4.0 * m.k, uw),
            egui::Align::Min,
            Src::Str(unit),
        );
    }
}

/// A cell's well: `W` × `H` at the foot of a cell `CW` wide, centred.
fn well_c<const W: u32, const H: u32, const CW: u32>(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.width() / CW as f32;
    Rect::from_min_size(
        pos2(
            rect.center().x - W as f32 * 0.5 * kk,
            rect.bottom() - H as f32 * kk,
        ),
        vec2(W as f32, H as f32) * kk,
    )
}

/// A foot cell's well: `W` × `H` at the cell's bottom right (the ring at its left).
fn well_r<const W: u32, const H: u32, const CW: u32>(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.width() / CW as f32;
    Rect::from_min_size(
        pos2(rect.right() - W as f32 * kk, rect.bottom() - H as f32 * kk),
        vec2(W as f32, H as f32) * kk,
    )
}

/// How a knob's name sits: centred over its ring, or at its cell's left (the foot's).
#[derive(Copy, Clone, Debug, PartialEq)]
enum Lay {
    Centre,
    Left,
}

/// A knob on the face: its parameter, its name, its place and size, its scale, its well.
#[derive(Copy, Clone)]
struct Knob {
    key: &'static str,
    label: &'static str,
    /// The cell (board x, y, w, h): from its name's top to its well's foot.
    cell: (f32, f32, f32, f32),
    lay: Lay,
    /// The name's baseline, the ring's centre and radius.
    label_y: f32,
    c: (f32, f32),
    r: f32,
    /// Where the value's arc starts (0 … 1).
    from: f32,
    col: Color32,
    /// The hero's printed scale: its five ticks and its two ends' words.
    hero: Option<[Src<'static>; 2]>,
    value: fn(Rect, &Style) -> Rect,
    pill: controls::Pill<'static>,
    on: bool,
    why: &'static str,
}

/// A knob's cell as the board draws it: its name, the ring, its readout in a well.
#[allow(clippy::too_many_arguments)]
fn cell(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    p: &SaltusInk,
    m: &Map,
    kn: &Knob,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let k = m.k;
    let dim = st.disabled;
    let words = sans(11.5, p.label, Weight::SemiBold).caps(11.5 * 0.10);
    match kn.lay {
        Lay::Centre => words.put(
            b,
            s,
            m,
            (kn.c.0, kn.label_y),
            160.0,
            Align2::CENTER_CENTER,
            Src::Key(kn.label),
        ),
        Lay::Left => words.put(
            b,
            s,
            m,
            (kn.cell.0, kn.label_y),
            kn.cell.2 + 20.0,
            Align2::LEFT_CENTER,
            Src::Key(kn.label),
        ),
    };
    if let Some([lo, hi]) = kn.hero {
        let c = m.p(kn.c.0, kn.c.1);
        for i in 0..5 {
            let a = part::ang(i as f32 / 4.0);
            let len = if i % 2 == 0 { 9.0 } else { 7.0 };
            b.segment(
                part::at(c, (kn.r + 4.0) * k, a),
                part::at(c, (kn.r + len) * k, a),
                1.2 * k,
                p.dim,
                false,
            );
        }
        let ends = Words::new(11.0, p.dim).mono();
        for (v, word) in [(0.0, lo), (1.0, hi)] {
            let (sn, cs) = cantus_dsp::math::sin_cos(part::ang(v));
            let (lx, ly) = (kn.c.0 + (kn.r + 10.0) * cs, kn.c.1 + (kn.r + 10.0) * sn);
            let (x, align) = if v == 0.0 {
                (lx - 4.0, Align2::RIGHT_CENTER)
            } else {
                (lx + 4.0, Align2::LEFT_CENTER)
            };
            ends.put(b, s, m, (x, ly + 9.0), 50.0, align, word);
        }
    }
    ring(b, m, p, kn.c, kn.r, kl.value, kn.from, kn.col, dim);
    let c = m.p(kn.c.0, kn.c.1);
    if (st.hovered || st.active) && !dim {
        b.circle_stroke(c, (kn.r + 3.5) * k, k, with_alpha(kn.col, 0.5));
    }
    let wr = (kn.value)(rect, s);
    part::well(b, wr, 3.0 * k, p.well, p.well_edge, p.white, k);
    readout(b, s, m, p, wr, l.value, dim);
    bd::marks(b, c, (kn.r + 6.0) * k, s, st, l);
}

/// Draw `kn` with every gesture of the kit's cell; note its cell in `hits`.
fn place(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SaltusInk,
    kn: Knob,
    hits: &mut Hits,
) {
    let (x, y, w, h) = kn.cell;
    let r = m.r(x, y, w, h);
    hits.knobs.push((kn.key, r));
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        cell(b, rect, s, st, l, p, m, &kn);
    };
    let why = if kn.why.is_empty() {
        "modfx.greyed.mode"
    } else {
        kn.why
    };
    modfx::region_why(ui, r, kn.on, kn.label, why, |ui| {
        bd::knob(ui, s, host, kn.key, kn.pill, r, kn.value, &paint);
    });
}

/// Cents to a whole with their sign: «+0 ct», «−9 ct».
fn cents_pill(v: f32, out: &mut String) {
    let c = v.round() as i32;
    if c < 0 {
        let _ = write!(out, "\u{2212}{} ct", -c);
    } else {
        let _ = write!(out, "+{c} ct");
    }
}

/// An amount in whole percent, its unit apart: «45 %».
fn pct_pill(v: f32, out: &mut String) {
    let _ = write!(out, "{:.0} %", v * 100.0);
}

/// Degrees of the scale: «+2 degrees».
fn degrees_pill(v: f32, out: &mut String) {
    words::signed(v.round() as i32, out);
    out.push(' ');
    out.push_str(frame::tr("face.saltus.degrees_unit"));
}

/// The throat: semitones to a tenth with their sign, «+0.0 st».
fn throat_pill(v: f32, out: &mut String) {
    modfx::signed_1(v, out);
    out.push_str(" st");
}

/// The reference: «440.0 Hz».
fn a4_pill(v: f32, out: &mut String) {
    let _ = write!(out, "{v:.1} Hz");
}

/// The glide: «40 ms».
fn glide_pill(v: f32, out: &mut String) {
    let _ = write!(out, "{v:.0} ms");
}

/// A strip's hero ring at its top: `key`, named `label`, its well `ww` wide.
#[allow(clippy::too_many_arguments)]
fn hero(
    (x, y, w, _): (f32, f32, f32, f32),
    key: &'static str,
    label: &'static str,
    col: Color32,
    from: f32,
    ends: Option<[Src<'static>; 2]>,
    wide: bool,
    pill: controls::Pill<'static>,
) -> Knob {
    let hx = x + w * 0.5;
    Knob {
        key,
        label,
        cell: (hx - 75.0, y + 29.0, 150.0, 156.0),
        lay: Lay::Centre,
        label_y: y + 43.0,
        c: (hx, y + 108.0),
        r: HERO_R,
        from,
        col,
        hero: ends,
        value: if wide {
            well_c::<118, 22, 150>
        } else {
            well_c::<88, 22, 150>
        },
        pill,
        on: true,
        why: "",
    }
}

/// A small ring of a strip's lower row, centred at `cx`, its row's top `top` (board).
#[allow(clippy::too_many_arguments)]
fn small(
    cx: f32,
    top: f32,
    key: &'static str,
    label: &'static str,
    col: Color32,
    from: f32,
    r: f32,
    pill: controls::Pill<'static>,
) -> Knob {
    let gap = if r < 20.0 { 22.0 } else { 20.0 };
    let cy = top + gap + r;
    let well_top = cy + r + 9.0;
    Knob {
        key,
        label,
        cell: (cx - 42.0, top - 3.0, 84.0, well_top + 22.0 - (top - 3.0)),
        lay: Lay::Centre,
        label_y: top + 11.0,
        c: (cx, cy),
        r,
        from,
        col,
        hero: None,
        value: well_c::<66, 22, 84>,
        pill,
        on: true,
        why: "",
    }
}

/// The strips at the left, as the mode lays them.
#[allow(clippy::too_many_arguments)]
fn strips(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SaltusInk,
    ss: &SaltusSettings,
    hits: &mut Hits,
) {
    hits.ostyle = [Rect::NOTHING; 2];
    hits.wsrc = [Rect::NOTHING; 2];
    hits.notes = Rect::NOTHING;
    let mut knobs: Vec<Knob> = Vec::new();
    match ss.mode {
        Mode::Shift | Mode::Harmony => {
            let harmony = ss.mode == Mode::Harmony;
            for (i, r) in STRIPS.iter().enumerate() {
                let col = strip_colour(p, ss.mode, i);
                let [st, ct, deg, lvl, pan] = cantus_engine::fx::saltus::VOICE_KEYS[i];
                knobs.push(if harmony {
                    hero(
                        *r,
                        deg,
                        "saltus.l.degrees",
                        col,
                        0.5,
                        Some([Src::Str("\u{2212}14"), Src::Str("+14")]),
                        true,
                        &degrees_pill,
                    )
                } else {
                    hero(
                        *r,
                        st,
                        "saltus.l.interval",
                        col,
                        0.5,
                        Some([Src::Str("\u{2212}24"), Src::Str("+24")]),
                        false,
                        &words::semitone_pill,
                    )
                });
                let (x, y, w, _) = *r;
                let cw = (w - 20.0) / 3.0;
                let top = y + SMALL_TOP;
                let cx = |j: f32| x + 10.0 + cw * (j + 0.5);
                knobs.push(small(
                    cx(0.0),
                    top,
                    ct,
                    "saltus.l.fine",
                    col,
                    0.5,
                    SMALL_R,
                    &cents_pill,
                ));
                knobs.push(small(
                    cx(1.0),
                    top,
                    lvl,
                    "saltus.l.level",
                    col,
                    0.0,
                    SMALL_R,
                    &pct_pill,
                ));
                knobs.push(small(
                    cx(2.0),
                    top,
                    pan,
                    "saltus.l.balance",
                    col,
                    0.5,
                    SMALL_R,
                    &words::pan_pill,
                ));
            }
        }
        Mode::Octave => {
            let below = STRIPS[0];
            let c2 = strip_colour(p, ss.mode, 0);
            knobs.push(hero(
                below,
                "sub1",
                "saltus.l.down1",
                c2,
                0.0,
                None,
                false,
                &pct_pill,
            ));
            let (x, y, w, _) = below;
            knobs.push(small(
                x + w * 0.5,
                y + SMALL_TOP,
                "sub2",
                "saltus.l.down2",
                c2,
                0.0,
                SMALL_R,
                &pct_pill,
            ));
            let above = STRIPS[1];
            let c1 = strip_colour(p, ss.mode, 1);
            knobs.push(hero(
                above,
                "up1",
                "saltus.l.up1",
                c1,
                0.0,
                None,
                false,
                &pct_pill,
            ));
            let (x, y, w, _) = above;
            let top = y + SMALL_TOP;
            with_brush(ui.painter(), |b| {
                sans(11.5, p.label, Weight::SemiBold).caps(11.5 * 0.10).put(
                    b,
                    s,
                    m,
                    (x + 16.0, top + 14.0),
                    w - 32.0,
                    Align2::LEFT_CENTER,
                    Src::Key("saltus.card.style"),
                );
            });
            hits.ostyle = pills(
                host,
                ui,
                s,
                m,
                p,
                "ostyle",
                (x + 16.0, top + 26.0, w - 36.0, 32.0),
                &[("fx.saltus.ostyle.0", 0.0), ("fx.saltus.ostyle.1", 1.0)],
                None,
                (true, ""),
                "face.saltus.ostyle_tip",
            );
        }
        Mode::Whammy => {
            let pedal = STRIPS[0];
            let c1 = p.c1;
            knobs.push(hero(
                pedal,
                "pedal",
                "face.saltus.position",
                c1,
                0.0,
                Some([
                    Src::Key("face.saltus.heel_end"),
                    Src::Key("face.saltus.toe_end"),
                ]),
                false,
                &pct_pill,
            ));
            let (x, y, w, _) = pedal;
            let cw = (w - 20.0) / 2.0;
            let top = y + SMALL_TOP;
            knobs.push(small(
                x + 10.0 + cw * 0.5,
                top,
                "heel",
                "saltus.l.heel",
                c1,
                0.5,
                SMALL_R,
                &words::semitone_pill,
            ));
            knobs.push(small(
                x + 10.0 + cw * 1.5,
                top,
                "toe",
                "saltus.l.toe",
                c1,
                0.5,
                SMALL_R,
                &words::semitone_pill,
            ));
            let (x, y, w, _) = STRIPS[1];
            hits.wsrc = pills(
                host,
                ui,
                s,
                m,
                p,
                "wsrc",
                (x + 16.0, y + 44.0, w - 36.0, 32.0),
                &[("fx.saltus.wsrc.0", 0.0), ("fx.saltus.wsrc.1", 1.0)],
                None,
                (true, ""),
                "face.saltus.wsrc_tip",
            );
            let notes = ss.whammy_notes;
            with_brush(ui.painter(), |b| {
                sans(11.5, p.dim, Weight::Regular).put(
                    b,
                    s,
                    m,
                    (x + 16.0, y + 100.0),
                    w - 32.0,
                    Align2::LEFT_CENTER,
                    Src::Key(if notes {
                        "saltus.played.1.about"
                    } else {
                        "saltus.played.0.about"
                    }),
                );
                sans(11.5, if notes { p.label } else { p.dim }, Weight::SemiBold)
                    .caps(11.5 * 0.10)
                    .put(
                        b,
                        s,
                        m,
                        (x + 16.0, y + 132.0),
                        w - 32.0,
                        Align2::LEFT_CENTER,
                        Src::Key("face.saltus.notes_from"),
                    );
            });
            hits.notes = glass::notes_chip(
                host,
                ui,
                s,
                m,
                p,
                (x + 16.0, y + 142.0, w - 36.0, 30.0),
                notes,
                true,
            );
            knobs.push(small(
                x + w * 0.5,
                y + 196.0,
                "glide",
                "saltus.l.glide",
                c1,
                0.0,
                19.0,
                &glide_pill,
            ));
        }
    }
    for kn in knobs {
        place(host, ui, s, m, p, kn, hits);
    }
}

/// Sliding pills (`SwitchShape::Pill`) of the stepped `key` at board rect `r`: a trough,
/// the chosen place lit; each place's word (and, with `subs`, what it costs) — a click
/// chooses it (one undo step), right-click learns it. `on`: whether it does anything now,
/// and why not. Returns each place's rect.
#[allow(clippy::too_many_arguments)]
fn pills(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SaltusInk,
    key: &'static str,
    (x, y, w, h): (f32, f32, f32, f32),
    places: &[(&'static str, f32)],
    subs: Option<&[String]>,
    (on, why): (bool, &'static str),
    tip: &'static str,
) -> [Rect; 2] {
    let k = m.k;
    let v = host.spec().get(key);
    let now = places
        .iter()
        .position(|(_, pv)| (pv - v).abs() < 0.5)
        .unwrap_or(0);
    let name = host
        .spec()
        .param(key)
        .map_or("", |i| frame::tr(i.label_key));
    let fade = |c: Color32| if on { c } else { mix(c, p.plate1, 0.45) };
    let trough = m.r(x, y, w, h);
    with_brush(ui.painter(), |b| {
        b.rrect(trough, h * 0.5 * k, Fill::Solid(fade(p.pill)));
        b.rrect_stroke(trough, h * 0.5 * k, k, fade(p.pill_edge));
    });
    let n = places.len().max(1);
    let cw = w / n as f32;
    let mut out = [Rect::NOTHING; 2];
    for (i, (word, value)) in places.iter().enumerate() {
        let px = x + i as f32 * cw;
        let r = m.r(px, y, cw, h);
        if let Some(o) = out.get_mut(i) {
            *o = r;
        }
        let chosen = i == now;
        let id = ui.id().with(("saltus-pill", key, i));
        let resp = ui.interact(r, id, if on { Sense::click() } else { Sense::hover() });
        let label = frame::tr(word);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, on, chosen, label)
        });
        let st = State::of(&resp, false).lit(chosen);
        with_brush(ui.painter(), |b| {
            let inner = m.r(px + 2.5, y + 2.5, cw - 5.0, h - 5.0);
            let rr = (h - 5.0) * 0.5 * k;
            if chosen {
                // Lit from above in the dark rooms; in Paper the white word needs the green
                // whole (4.5:1), so the light falls the other way, a shade under it.
                let (top, bottom) = if p.light {
                    (p.c1, mix(p.c1, p.black, 0.12))
                } else {
                    (mix(p.c1, p.white, 0.18), p.c1)
                };
                b.rrect(inner, rr, Fill::V(fade(top), fade(bottom)));
            } else if st.hovered && on {
                b.rrect(inner, rr, Fill::Solid(with_alpha(p.c1, 0.12)));
            }
            let ink = fade(if chosen { p.on_ink } else { p.label });
            match subs {
                Some(subs) => {
                    sans(11.5, ink, Weight::SemiBold).put(
                        b,
                        s,
                        m,
                        (px + 14.0, y + h * 0.5 + 4.0),
                        cw * 0.5,
                        Align2::LEFT_CENTER,
                        Src::Key(word),
                    );
                    if let Some(sub) = subs.get(i) {
                        Words::new(11.0, ink).mono().put(
                            b,
                            s,
                            m,
                            (px + cw - 14.0, y + h * 0.5 + 4.0),
                            cw * 0.55,
                            Align2::RIGHT_CENTER,
                            Src::Str(sub),
                        );
                    }
                }
                None => {
                    let w = if chosen {
                        Weight::SemiBold
                    } else {
                        Weight::Regular
                    };
                    sans(11.5, ink, w).put(
                        b,
                        s,
                        m,
                        (px + cw * 0.5, y + h * 0.5 + 4.0),
                        cw - 8.0,
                        Align2::CENTER_CENTER,
                        Src::Key(word),
                    );
                }
            }
            if st.focused {
                crate::kit::focus_ring(b, r, h * 0.5 * k, s);
            }
        });
        let learnt = on && controls::stepped_offer(ui, s, host, key, name, &resp);
        if resp.clicked() && !chosen && !learnt {
            host.set(key, *value, None);
        }
        if resp.hovered() {
            let line = if on { tip } else { why };
            hint::set_text(ui.ctx(), name, frame::tr(line), Caps::NONE);
        }
    }
    out
}

/// A foot knob: its name at the cell's left, the ring under it, the well at its right.
#[allow(clippy::too_many_arguments)]
fn foot_knob(
    x: f32,
    key: &'static str,
    label: &'static str,
    col: Color32,
    from: f32,
    value: fn(Rect, &Style) -> Rect,
    width: f32,
    pill: controls::Pill<'static>,
    (on, why): (bool, &'static str),
) -> Knob {
    let y = SOUND.1;
    Knob {
        key,
        label,
        cell: (x, y + 38.0, width, 52.0),
        lay: Lay::Left,
        label_y: y + 52.0,
        c: (x + 26.0, y + 80.0),
        r: 19.0,
        from,
        col,
        hero: None,
        value,
        pill,
        on,
        why,
    }
}

/// Sound and Mix, one calm row at the foot in every mode.
#[allow(clippy::too_many_arguments)]
fn foot(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SaltusInk,
    ss: &SaltusSettings,
    hits: &mut Hits,
) {
    let y = SOUND.1;
    let sr = host.sample_rate();
    // The engine runs in Shift and Pedal; Harmony and the octaves choose their own.
    let engine_on = matches!(ss.mode, Mode::Shift | Mode::Whammy);
    // The analog octave is the divider: no formants, no throat.
    let analog = ss.mode == Mode::Octave && ss.octave_style == OctaveStyle::Analog;
    let subs: Vec<String> = [
        cantus_dsp::saltus::Engine::Mono,
        cantus_dsp::saltus::Engine::Poly,
    ]
    .into_iter()
    .map(|e| {
        let mut t = *ss;
        t.engine = e;
        if !engine_on {
            t.mode = Mode::Shift;
        }
        let mut w = String::new();
        latency_words(&t, sr, &mut w);
        glass::whole(&mut w);
        w
    })
    .collect();
    with_brush(ui.painter(), |b| {
        let cap = sans(11.5, p.label, Weight::SemiBold).caps(11.5 * 0.10);
        for (x, key) in [(32.0, "saltus.l.engine"), (336.0, "saltus.l.formants")] {
            cap.put(
                b,
                s,
                m,
                (x, y + 52.0),
                200.0,
                Align2::LEFT_CENTER,
                Src::Key(key),
            );
        }
    });
    hits.engine = pills(
        host,
        ui,
        s,
        m,
        p,
        "engine",
        (32.0, y + 62.0, 280.0, 32.0),
        &[("fx.saltus.engine.0", 0.0), ("fx.saltus.engine.1", 1.0)],
        Some(&subs),
        (engine_on, "face.saltus.engine_why"),
        "saltus.d.engine_tip",
    );
    hits.formant = pills(
        host,
        ui,
        s,
        m,
        p,
        "formant",
        (336.0, y + 62.0, 170.0, 32.0),
        &[("fx.saltus.formant.1", 1.0), ("fx.saltus.formant.0", 0.0)],
        None,
        (!analog, "face.saltus.analog_why"),
        "face.saltus.formant_tip",
    );
    let c1 = p.c1;
    let a4_from = (440.0 - 415.0) / 51.0;
    for kn in [
        foot_knob(
            530.0,
            "throat",
            "saltus.l.throat",
            c1,
            0.5,
            well_r::<80, 22, 142>,
            142.0,
            &throat_pill,
            (!analog, "face.saltus.analog_why"),
        ),
        foot_knob(
            700.0,
            "a4",
            "saltus.l.reference",
            c1,
            a4_from,
            well_r::<96, 22, 168>,
            168.0,
            &a4_pill,
            (true, ""),
        ),
        foot_knob(
            920.0,
            "dry",
            "saltus.l.dry",
            c1,
            0.0,
            well_r::<72, 22, 128>,
            128.0,
            &pct_pill,
            (true, ""),
        ),
        foot_knob(
            1072.0,
            "out",
            "saltus.l.output",
            c1,
            0.5,
            well_r::<88, 22, 152>,
            152.0,
            &modfx::db_pill,
            (true, ""),
        ),
    ] {
        place(host, ui, s, m, p, kn, hits);
    }
}
