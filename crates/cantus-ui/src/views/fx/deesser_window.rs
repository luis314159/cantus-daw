//! Sibilus as **the s-window** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces5/sibilus-A.png`, «Ventana de la ese», with its Paper and Night rooms):
//! a broadcast rack of brushed silver with screws and vents, its readings ice-cyan on a
//! phosphor glass that stays dark in every theme.
//!
//! - **The meter bridge** across the top: the band's level now against the threshold (the
//!   gold mark), the cut now against the Range (the pale mark), each on its own scale, the
//!   cut's now and peak in words.
//! - **The upper unit**: Threshold and Range as big machined caps, where the detector listens
//!   (the key) and *Learn threshold*; beside them the hero — **the band window**: the band the
//!   detector hears lit on the spectrum of the last "s" (its real 24 dB/oct response), its two
//!   edges as grips with their values in wells under them, what the de-esser took hatched
//!   between the input and the output (the unit's law: y = x + (g − 1)·band, the split's own
//!   amplitude from the DSP) — `deesser_glass.rs`.
//! - **The history**: three slim lanes on one time axis — the signal (what is left, what is
//!   taken), the cut hanging to its Range, the band's level with the threshold to drag — the
//!   classifier's sibilance along its foot and, at its end, where the s's peaked (what Learn
//!   sets the threshold from); the guard rails (events, the last 10 s, the average and the
//!   deepest cut) on its head.
//! - **The lower unit**: rockers for the detection, the stereo, what is turned down and what
//!   you hear, and five small caps.
//!
//! Every ink is the board's (`skin::boards_sibilus`'s three rooms); every number is the
//! unit's — its parameters and the telemetry's columns, the same the classic face reads.
//! Silent, the history holds and the face asks for no frame (ADR 0192).

use super::super::board::{self as bd, Map, Words};
use super::super::controls::{self, Size};
use super::super::frame;
use super::super::host::{FxHost, KeySource, KeyTarget};
use super::{State, LISTEN_TIPS, MODE_TIPS, PROC_TIPS, STEREO_TIPS};
use crate::kit::board as part;
use crate::kit::brush::Baked;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{SibilusInk, SibilusPal, SIBILUS_ROOMS};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::skin::Weight;
use crate::kit::text::{self as ktext, Elide, Policy, Src, Text};
use crate::kit::{with_brush, Brush, Fill, State as KitState, Style};
use cantus_dsp::sibilus::{DeessSettings, Detection};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// The body under the frame's header and over its footer (the board's window is 1000 × 640).
pub const TOP: f32 = 38.0;
pub const BOT: f32 = 616.0;
pub const W: f32 = 1000.0;
/// The meter bridge, the band window, the history (x, y, w, h on the board).
pub const BRIDGE: (f32, f32, f32, f32) = (20.0, 48.0, 960.0, 50.0);
pub const GLASS: (f32, f32, f32, f32) = (252.0, 112.0, 724.0, 204.0);
pub const RIBBON: (f32, f32, f32, f32) = (20.0, 332.0, 960.0, 140.0);
/// The two rack units.
pub const UPPER: (f32, f32, f32, f32) = (16.0, 104.0, 968.0, 220.0);
pub const LOWER: (f32, f32, f32, f32) = (16.0, 480.0, 968.0, 132.0);
/// Silent columns the history keeps taking after the sound stops (about a second at 48
/// kHz: the release and the last "s" settle); past them it holds (ADR 0192).
pub const TAIL: usize = 90;
/// How long the face may wait for the next column before it rests.
const STALE_S: f64 = 0.25;

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    pub thr: Rect,
    pub range: Rect,
    pub key: Rect,
    pub learn: Rect,
    /// The band window's plot (frequency across, level up).
    pub plot: Rect,
    /// The edges' grips and their wells.
    pub grips: [Rect; 2],
    pub wells: [Rect; 2],
    /// The history's lanes: all of them, and the band level's (the threshold is dragged on it).
    pub lanes: Rect,
    pub level: Rect,
    pub bridge: Rect,
    pub mode: [Rect; 2],
    pub stereo: [Rect; 4],
    pub proc: [Rect; 3],
    pub listen: [Rect; 3],
    /// Attack, release, lookahead, link, sensitivity.
    pub caps: [Rect; 5],
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            thr: n,
            range: n,
            key: n,
            learn: n,
            plot: n,
            grips: [n; 2],
            wells: [n; 2],
            lanes: n,
            level: n,
            bridge: n,
            mode: [n; 2],
            stereo: [n; 4],
            proc: [n; 3],
            listen: [n; 3],
            caps: [n; 5],
        }
    }
}

/// What the face read this frame, as it drew it (tests compare it with the unit's).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Now {
    /// The band's level and the cut now, dB (the newest column's).
    pub band_db: f32,
    pub cut_db: f32,
    /// The deepest cut in the history drawn, dB.
    pub peak_db: f32,
    /// Columns drawn in the history, and events closed in the last 10 s.
    pub columns: usize,
    pub recent: usize,
    /// The cut the band window's hatch was drawn for (the last "s"'s deepest), dB.
    pub window_cut: f32,
    /// The band window's top (its scale follows the signal, in 12 dB steps) and the loudest
    /// point of the spectrum it drew, dB.
    pub window_top_db: f32,
    pub window_peak_db: f32,
}

/// What the face remembers between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    pub now: Now,
    /// The rack's face as drawn, and what it was drawn for.
    baked: Baked,
    baked_for: Option<(Rect, SibilusInk)>,
    /// Words with numbers, written here (no allocation once grown).
    pub(super) buf: String,
    /// The spectrum of the last "s" (the input's, as the analyser measured it at the
    /// event's deepest cut) and that cut, dB: what the band window shows.
    pub(super) last_s: Vec<f32>,
    pub(super) last_s_cut: f32,
    /// An event is cutting now (the last "s" is being kept).
    pub(super) in_s: bool,
    /// Silent columns in a row (the history holds past [`TAIL`]).
    pub(super) quiet: usize,
    /// When a column last came into the history (the UI clock).
    pub(super) fed_at: Option<f64>,
    /// The band window's top, dB (none before the first frame), and since when (UI clock)
    /// the spectrum has wanted a lower one: it rises at once and falls only after a hold.
    pub(super) top: Option<f32>,
    pub(super) top_low_since: Option<f64>,
    /// The spectrum as the band window draws it (smoothed), rewritten each frame.
    pub(super) shown: Vec<f32>,
}

impl Face {
    /// Whether the face still moves: columns lately, something held, Learn listening.
    pub fn live(&self, st: &State, now: f64) -> bool {
        let fed = self.fed_at.is_some_and(|t| now >= t && now - t < STALE_S);
        fed || st.drag.is_some() || st.learning
    }
}

// ---- words -----------------------------------------------------------------------------

/// Words in the board's sans at `size` and `weight`.
pub(super) fn sans(size: f32, color: Color32, weight: Weight) -> Words {
    Words::new(size, color).weight(weight)
}

/// The skin's screen-printed legend: condensed semi-bold capitals, `track` of the size apart.
pub(super) fn cond(size: f32, color: Color32, track: f32) -> Words {
    let mut w = Words::new(size, color).caps(size * track);
    w.face = Some((Weight::SemiBold, true));
    w
}

/// The boards' mono at 500 (a value in a well, a reading on the glass).
pub(super) fn mono(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_strong()
}

/// How wide `src` reads in `words`, board points.
pub(super) fn text_w(b: &Brush, s: &Style, m: &Map, words: &Words, src: Src<'_>) -> f32 {
    use crate::kit::text::Face as TFace;
    let grow = words.size / words.role.size();
    let k = m.tk * s.t.text_scale * grow;
    let extra = (words.spacing / words.size - words.role.tracking() / words.role.size()) * 1000.0;
    let face = TFace {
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
    ktext::measure_face(b.ctx(), &t, k, face).x / m.k
}

/// A number and its unit on the glass or the plate, on the baseline `(x, y)` (board) by
/// `align`: the number in the mono at `size`, the unit in the sans at 11 in `dim`, 4 points
/// after it. Returns the pair's left and right (board).
#[allow(clippy::too_many_arguments)]
pub(super) fn reading(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    (num, unit): (&str, &str),
    (x, y): (f32, f32),
    align: Align2,
    (size, ink, dim): (f32, Color32, Color32),
) -> (f32, f32) {
    let nw_ = mono(size, ink);
    let uw_ = sans(11.0, dim, Weight::Medium);
    let nw = text_w(b, s, m, &nw_, Src::Str(num));
    let uw = if unit.is_empty() {
        0.0
    } else {
        text_w(b, s, m, &uw_, Src::Str(unit)) + 4.0
    };
    let left = match align.x() {
        egui::Align::Min => x,
        egui::Align::Center => x - (nw + uw) * 0.5,
        egui::Align::Max => x - nw - uw,
    };
    nw_.put(
        b,
        s,
        m,
        (left, y),
        nw + 4.0,
        Align2::LEFT_CENTER,
        Src::Str(num),
    );
    if !unit.is_empty() {
        uw_.put(
            b,
            s,
            m,
            (left + nw + 4.0, y),
            uw + 2.0,
            Align2::LEFT_CENTER,
            Src::Str(unit),
        );
    }
    (left, left + nw + uw)
}

/// A number with a true minus and one decimal (a value that rounds to zero has no sign).
pub struct Minus(pub f32);

impl std::fmt::Display for Minus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let v = if self.0.abs() < 0.05 { 0.0 } else { self.0 };
        if v < 0.0 {
            write!(f, "\u{2212}{:.1}", -v)
        } else {
            write!(f, "{v:.1}")
        }
    }
}

// ---- painters --------------------------------------------------------------------------

/// The room's palette: the theme as installed (the frame hands its body the skin's own
/// ground, which mixes Night only part of the way).
pub(super) fn ink() -> SibilusInk {
    SibilusPal::pick(&SIBILUS_ROOMS, &crate::kit::tokens::current())
}

/// A disc round `c`, radius `r`, each vertex coloured by `at` (a radial laid as geometry).
pub(super) fn shaded_disc(b: &mut Brush, c: Pos2, r: f32, at: impl Fn(Pos2) -> Color32) {
    const N: usize = 40;
    let cc = at(c);
    let mut prev = part::at(c, r, 0.0);
    for i in 1..=N {
        let q = part::at(c, r, std::f32::consts::TAU * i as f32 / N as f32);
        b.shaded_tri([c, prev, q], [cc, at(prev), at(q)]);
        prev = q;
    }
}

/// Brushed silver (Material::Brushed) at board `(x, y, w, h)`: its shadow, a soft vertical
/// light, the brush's strokes, an edge and a lit top line; four screws.
fn plate(b: &mut Brush, m: &Map, p: &SibilusInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 2.0, w, h),
        6.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    let r = m.r(x, y, w, h);
    let stops = [
        (0.0, mix(p.metal0, p.white, 0.04)),
        (0.5, p.metal0),
        (1.0, p.metal1),
    ];
    b.rrect(r, 6.0 * k, Fill::Stops(&stops));
    textures::lay_rounded(
        b,
        r,
        6.0 * k,
        Tile::Brushed,
        p.brush,
        // The board's strokes (2–6 %, Paper's 12 %): measured, its grain half the tile's.
        if p.light { 0.11 } else { 0.06 },
    );
    b.rrect_stroke(r.shrink(0.5 * k), 6.0 * k, k, p.edge);
    b.hline(
        m.p(x + 6.0, 0.0).x,
        m.p(x + w - 6.0, 0.0).x,
        m.p(0.0, y + 1.2).y,
        0.9 * k,
        with_alpha(p.white, if p.light { 0.7 } else { 0.16 }),
    );
    for (sx, sy) in [
        (x + 10.0, y + 10.0),
        (x + w - 10.0, y + 10.0),
        (x + 10.0, y + h - 10.0),
        (x + w - 10.0, y + h - 10.0),
    ] {
        part::screw(b, m.p(sx, sy), 3.6 * k, p.screw, p.white, p.black);
    }
}

/// The phosphor window at board `(x, y, w, h)`: a bezel, the dark glass, one sheen.
pub(super) fn glass(b: &mut Brush, m: &Map, p: &SibilusInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    b.rrect(
        m.r(x - 3.0, y - 3.0, w + 6.0, h + 6.0),
        6.0 * k,
        Fill::Solid(mix(p.metal1, p.black, 0.45)),
    );
    let r = m.r(x, y, w, h);
    b.rrect(r, 4.0 * k, Fill::V(p.glass_hi, p.glass));
    b.rrect(
        m.r(x, y, w, h * 0.4),
        4.0 * k,
        Fill::V(with_alpha(p.white, 0.035), with_alpha(p.white, 0.0)),
    );
}

/// The rack's vents: short slots, dark, a lit lower lip.
fn vents(b: &mut Brush, m: &Map, p: &SibilusInk, (x, y, w): (f32, f32, f32), n: usize) {
    let k = m.k;
    let step = w / n as f32;
    for i in 0..n {
        let xx = x + i as f32 * step;
        b.rrect(m.r(xx, y, step - 6.0, 5.0), 2.5 * k, Fill::Solid(p.vent));
        b.hline(
            m.p(xx + 2.0, 0.0).x,
            m.p(xx + step - 8.0, 0.0).x,
            m.p(0.0, y + 5.3).y,
            0.7 * k,
            with_alpha(p.white, if p.light { 0.6 } else { 0.12 }),
        );
    }
}

/// The rack's face: the ground, the bridge's and the window's bezels and glass, the two
/// units, the vents and the rule between the rockers and the caps — what changes only with
/// the window and the room.
fn case(b: &mut Brush, m: &Map, p: &SibilusInk) {
    let k = m.k;
    let (a, z) = if p.light { (0.10, 0.16) } else { (0.35, 0.5) };
    b.rect(
        b.snap_rect(m.r(0.0, TOP, W, BOT - TOP)),
        Fill::V(mix(p.metal1, p.black, a), mix(p.metal1, p.black, z)),
    );
    glass(b, m, p, BRIDGE);
    plate(b, m, p, UPPER);
    glass(b, m, p, GLASS);
    glass(b, m, p, RIBBON);
    plate(b, m, p, LOWER);
    vents(b, m, p, (430.0, 486.0, 120.0), 8);
    b.vline(
        m.p(582.0, 0.0).x,
        m.p(0.0, 494.0).y,
        m.p(0.0, 598.0).y,
        k,
        p.rule,
    );
}

/// A sunken well at screen `r`.
pub(super) fn well(b: &mut Brush, m: &Map, p: &SibilusInk, r: Rect) {
    part::well(b, r, 3.0 * m.k, p.well, p.well_edge, p.white, m.k);
}

/// A value and its unit set apart, centred in the screen rect `r`: the number in the mono
/// at `size`, the unit at 11 in the dim ink, 4 points after it.
#[allow(clippy::too_many_arguments)]
pub(super) fn pair_in(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    r: Rect,
    text: &str,
    size: f32,
    ink: Color32,
    dim: Color32,
) {
    let (num, unit) = bd::split(text);
    let mut value = mono(size, ink);
    let units = sans(11.0, dim, Weight::Medium);
    let uw = if unit.is_empty() {
        0.0
    } else {
        text_w(b, s, m, &units, Src::Str(unit)) + 4.0
    };
    // A word («Off», Spanish «Apagado»): the sans when the mono is too wide.
    if unit.is_empty()
        && !num.chars().any(|c| c.is_ascii_digit())
        && text_w(b, s, m, &value, Src::Str(num)) > r.width() / m.k - 6.0
    {
        value = sans(11.0, ink, Weight::SemiBold);
    }
    while value.size > 11.0 && text_w(b, s, m, &value, Src::Str(num)) + uw > r.width() / m.k - 6.0 {
        value.size -= 0.5;
    }
    let vw = text_w(b, s, m, &value, Src::Str(num));
    let (cx, cy) = board_of(m, r.center());
    let x0 = cx - (vw + uw) * 0.5;
    let y = cy + size * 0.36;
    value.put(
        b,
        s,
        m,
        (x0, y),
        vw + 4.0,
        Align2::LEFT_CENTER,
        Src::Str(num),
    );
    if !unit.is_empty() {
        units.put(
            b,
            s,
            m,
            (x0 + vw + 4.0, y),
            uw + 2.0,
            Align2::LEFT_CENTER,
            Src::Str(unit),
        );
    }
}

/// A screen point back on the board.
pub(super) fn board_of(m: &Map, q: Pos2) -> (f32, f32) {
    let o = m.p(0.0, 0.0);
    ((q.x - o.x) / m.k, (q.y - o.y) / m.k)
}

/// A machined cap (`KnobShape::Cap`) at screen `c`, radius `r` (board points): the printed
/// scale of eleven marks (the ends and the middle longer), the words at its ends, the kit's
/// notch at a default that is not an end, the value's ice-cyan arc from the default; a
/// knurled dark skirt with a lit rim, a silver cap, one pointer from the cap to the skirt.
#[allow(clippy::too_many_arguments)]
pub(super) fn cap(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SibilusInk,
    c: Pos2,
    r: f32,
    (v, d): (f32, f32),
    ends: Option<(&str, &str)>,
    disabled: bool,
) {
    let k = m.k;
    let rr = r * k;
    let fade = |col: Color32| if disabled { with_alpha(col, 0.45) } else { col };
    for i in 0..11 {
        let a = part::ang(i as f32 / 10.0);
        let long = i == 0 || i == 10 || i == 5;
        b.segment(
            part::at(c, rr + 5.0 * k, a),
            part::at(c, rr + if long { 10.0 } else { 8.0 } * k, a),
            1.1 * k,
            fade(p.scale),
            false,
        );
    }
    if let Some((lo, hi)) = ends {
        for (word, f) in [(lo, 0.0f32), (hi, 1.0)] {
            let at = part::at(c, rr + 15.0 * k, part::ang(f));
            let (x, y) = board_of(m, at);
            mono(11.0, fade(p.dim)).put(
                b,
                s,
                m,
                (x, y + 10.0),
                40.0,
                Align2::CENTER_CENTER,
                Src::Str(word),
            );
        }
    }
    if d > 0.001 && d < 0.999 {
        let a = part::ang(d);
        b.segment(
            part::at(c, rr + 5.0 * k, a),
            part::at(c, rr + 12.0 * k, a),
            2.6 * k,
            fade(p.ink),
            false,
        );
    }
    if (v - d).abs() > 1e-3 && !disabled {
        b.arc(
            c,
            rr + 2.6 * k,
            part::ang(v.min(d)),
            part::ang(v.max(d)),
            2.6 * k,
            p.acc,
            true,
        );
    }
    part::round_shadow(b, c + vec2(0.0, 1.5 * k), rr, 2.4 * k, p.black, 0.55);
    b.circle(
        c,
        rr,
        Fill::V(mix(p.skirt, p.white, 0.16), mix(p.skirt, p.black, 0.35)),
    );
    let n = (r * 1.7) as usize;
    let knurl = with_alpha(mix(p.skirt, p.white, 0.14), 0.8);
    for i in 0..n {
        let a = std::f32::consts::TAU * i as f32 / n as f32;
        b.segment(
            part::at(c, rr * 0.80, a),
            part::at(c, rr - 1.2 * k, a),
            0.7 * k,
            knurl,
            false,
        );
    }
    b.circle_stroke(c, rr - 0.7 * k, 1.4 * k, fade(p.rim));
    let cr = rr * 0.62;
    b.circle(c, cr + 0.8 * k, Fill::Solid(with_alpha(p.black, 0.45)));
    // The silver cap: lit from the upper left (the board's radial at 0.38, 0.3).
    let spot = c + vec2(-0.24, -0.4) * cr;
    let (c0, c1, c2) = (p.cap0, p.cap1, p.cap2);
    shaded_disc(b, c, cr, |q| {
        let t = (q.distance(spot) / (1.7 * cr)).clamp(0.0, 1.0);
        if t < 0.55 {
            mix(c0, c1, t / 0.55)
        } else {
            mix(c1, c2, (t - 0.55) / 0.45)
        }
    });
    b.circle_stroke(c, cr, 0.6 * k, with_alpha(p.white, 0.35));
    let a = part::ang(v);
    b.segment(
        part::at(c, cr * 0.12, a),
        part::at(c, rr - 1.6 * k, a),
        (r * 0.085).max(1.8) * k,
        p.pointer,
        true,
    );
}

/// A cap's cell on the board: its parameter, its name, its centre and radius, its well, its
/// cell, the words at its scale's ends.
#[derive(Copy, Clone)]
pub(super) struct Knob {
    pub key: &'static str,
    pub label: &'static str,
    pub cx: f32,
    pub cy: f32,
    pub r: f32,
    /// The name's baseline and size.
    pub label_y: f32,
    pub label_size: f32,
    /// The well: its top, width and height, the value's size.
    pub well: (f32, f32, f32, f32),
    /// The cell (x, y, w, h on the board): the name to the well's foot.
    pub cell: (f32, f32, f32, f32),
    pub ends: Option<(&'static str, &'static str)>,
    pub value: fn(Rect, &Style) -> Rect,
}

/// A well `W` × `H` at the foot of a cell `CW` wide, centred: where a knob's value reads
/// and is typed.
pub(super) fn foot<const W: u32, const H: u32, const CW: u32>(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.width() / CW as f32;
    Rect::from_min_size(
        pos2(
            rect.center().x - W as f32 * 0.5 * kk,
            rect.bottom() - H as f32 * kk,
        ),
        vec2(W as f32, H as f32) * kk,
    )
}

/// The whole cell is its value (a well that is a control).
pub(super) fn whole(rect: Rect, _s: &Style) -> Rect {
    rect
}

/// A cap on the face with every gesture of the kit's cell — drag, wheel, keys, typing,
/// reset, its menu, learn, modulation — its value written back as one undo step per gesture.
#[allow(clippy::too_many_arguments)]
pub(super) fn knob_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SibilusInk,
    host: &mut dyn FxHost,
    kn: &Knob,
    pill: controls::Pill<'_>,
    enabled: bool,
) -> Rect {
    let (x, y, w, h) = kn.cell;
    let r = m.r(x, y, w, h);
    let spec = host.spec();
    let Some(info) = spec.param(kn.key) else {
        return r;
    };
    let v = spec.get(kn.key);
    let paint = |b: &mut Brush, _rect: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        knob_cell(b, s, st, l, p, m, kn);
    };
    let mut c = bd::at(ui, r);
    c.add_enabled_ui(enabled, |c| {
        let out = controls::Cell::param(info, v)
            .size(Size::M)
            .format(pill)
            .face(controls::Face {
                size: r.size() / s.k,
                value: kn.value,
                paint: &paint,
            })
            .show_in(c, s, host, kn.key);
        if let Some(v) = out.changed {
            host.set(kn.key, v, Some(kn.key));
        }
        if out.done {
            host.end_gesture();
        }
    });
    r
}

/// A cap's cell as the board draws it: its name in the legend's capitals, the cap, its value
/// in a well.
fn knob_cell(
    b: &mut Brush,
    s: &Style,
    st: KitState,
    l: &CellLook<'_>,
    p: &SibilusInk,
    m: &Map,
    kn: &Knob,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let k = m.k;
    let off = st.disabled;
    let fade = |col: Color32| if off { with_alpha(col, 0.45) } else { col };
    let track = if kn.r > 30.0 { 0.10 } else { 0.08 };
    // Within the cell, so two neighbours never touch (Spanish «LIBERACIÓN ANTICIPACIÓN»): a
    // longer name first loses its letter-spacing (a capital's tracking is the cheapest room),
    // and only then is set smaller, by at most 1.5 pt.
    let room = kn.cell.2 - 2.0;
    let wide = |b: &Brush, tr: f32| {
        text_w(
            b,
            s,
            m,
            &cond(kn.label_size, p.label, tr),
            Src::Key(kn.label),
        )
    };
    let (size, track) = if wide(b, track) <= room {
        (kn.label_size, track)
    } else {
        let tight = wide(b, 0.0);
        let size = if tight > room {
            (kn.label_size * room / tight).max(kn.label_size - 1.5)
        } else {
            kn.label_size
        };
        (size, 0.0)
    };
    cond(size, fade(p.label), track).put(
        b,
        s,
        m,
        (kn.cx, kn.label_y),
        kn.cell.2 + 14.0,
        Align2::CENTER_CENTER,
        Src::Key(kn.label),
    );
    let c = m.p(kn.cx, kn.cy);
    cap(b, s, m, p, c, kn.r, (kl.value, kl.default), kn.ends, off);
    if (st.hovered || st.active) && !off {
        b.circle_stroke(c, (kn.r + 0.5) * k, k, with_alpha(p.acc, 0.6));
    }
    let (wy, ww, wh, size) = kn.well;
    let wr = m.r(kn.cx - ww * 0.5, wy, ww, wh);
    well(b, m, p, wr);
    pair_in(b, s, m, wr, l.value, size, fade(p.ink), fade(p.dim));
    bd::marks(b, c, (kn.r + 12.0) * k, s, st, l);
}

/// A number in a well that is a control (the kit's cell: dragged, the wheel, typed on a
/// double-click, its menu), drawn as the board's well on the glass at board `r`; `fix`
/// keeps a moved value where it must stay (the band's edges in their order).
#[allow(clippy::too_many_arguments)]
pub(super) fn glass_well_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SibilusInk,
    host: &mut dyn FxHost,
    key: &'static str,
    (x, y, w, h): (f32, f32, f32, f32),
    pill: controls::Pill<'_>,
    fix: &dyn Fn(f32) -> f32,
) -> Rect {
    let r = m.r(x, y, w, h);
    let spec = host.spec();
    let Some(info) = spec.param(key) else {
        return r;
    };
    let v = spec.get(key);
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        part::well(b, rect, 3.0 * m.k, p.deep, p.black, p.white, m.k);
        if st.hovered || st.active {
            b.rrect_stroke(rect, 3.0 * m.k, m.k, with_alpha(p.cyan, 0.6));
        }
        pair_in(b, s, m, rect, l.value, 12.0, p.p_ink, p.p_dim);
        if st.focused {
            crate::kit::focus_ring(b, rect, 3.0 * m.k, s);
        }
    };
    let mut c = bd::at(ui, r);
    let out = controls::Cell::param(info, v)
        .size(Size::M)
        .format(pill)
        .face(controls::Face {
            size: r.size() / s.k,
            value: whole,
            paint: &paint,
        })
        .show_in(&mut c, s, host, key);
    if let Some(v) = out.changed {
        host.set(key, fix(v), Some(key));
    }
    if out.done {
        host.end_gesture();
    }
    if out.resp.hovered() {
        let name = frame::tr(info.label_key);
        hint::set_text(
            ui.ctx(),
            name,
            frame::tr("face.sibilus.edge_tip"),
            Caps::NONE,
        );
    }
    r
}

/// The pressed paddle's face: a step off the bank's metal, tinted by the lamp.
fn on_key(p: &SibilusInk) -> Color32 {
    let base = if p.light {
        p.rock
    } else {
        mix(p.rock, p.black, 0.28)
    };
    mix(base, p.acc, 0.14)
}

/// One paddle of a rocker bank (`SwitchShape::Rocker`) at board `(x, y, w, h)`: rocked in
/// when chosen (shaded at its top, its lamp and its edge lit, its word at full ink), else a
/// paddle of the bank with a dark lamp.
#[allow(clippy::too_many_arguments)]
fn paddle(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SibilusInk,
    (x, y, w, h): (f32, f32, f32, f32),
    word: Src<'_>,
    st: KitState,
) {
    let k = m.k;
    let on = st.lit;
    b.rrect(
        m.r(x, y + 1.5, w, h),
        3.0 * k,
        Fill::Solid(with_alpha(p.black, if on { 0.12 } else { 0.35 })),
    );
    let r = m.r(x, y, w, h);
    let lamp = m.p(x + 10.0, y + h * 0.5);
    if on {
        let face = on_key(p);
        let stops = [(0.0, mix(face, p.black, 0.22)), (0.45, face), (1.0, face)];
        b.rrect(r, 3.0 * k, Fill::Stops(&stops));
        if p.glow > 0.0 {
            b.rrect_stroke(
                r.expand(k),
                4.0 * k,
                (2.0 + 2.0 * (p.glow / 2.2)) * k,
                with_alpha(p.acc, 0.20 * (p.glow / 2.2).min(1.0)),
            );
        }
        b.rrect_stroke(r.shrink(0.8 * k), 2.6 * k, 1.6 * k, p.acc);
        b.radial(
            Rect::from_center_size(lamp, vec2(16.0, 16.0) * k),
            lamp,
            vec2(7.0, 7.0) * k,
            &[
                (0.0, with_alpha(p.acc, 0.45)),
                (1.0, with_alpha(p.acc, 0.0)),
            ],
            8,
        );
        b.circle(lamp, 3.2 * k, Fill::Solid(p.acc));
    } else {
        let lift = if st.hovered && !st.disabled {
            0.06
        } else {
            0.0
        };
        let stops = [
            (0.0, mix(p.rock, p.white, 0.12 + lift)),
            (0.5, mix(p.rock, p.white, lift)),
            (1.0, mix(p.rock, p.black, 0.22)),
        ];
        b.rrect(r, 3.0 * k, Fill::Stops(&stops));
        b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.edge);
    }
    let size = 11.5;
    let ink = if on { p.ink } else { p.rock_ink };
    let ink = if st.disabled {
        with_alpha(ink, 0.45)
    } else {
        ink
    };
    let weight = if on { Weight::SemiBold } else { Weight::Medium };
    // A word longer than its paddle (Spanish «Banda completa») is set a little smaller, down
    // to 10 pt, before it would be cut.
    let room = w - 18.0;
    let tw = text_w(b, s, m, &sans(size, ink, weight), word);
    // Fitted 4 points inside the room: at 200 % the glyphs' hinting widens a word a little
    // past its 100 % measure, and the kit elides what passes the room.
    let size = if tw > room - 4.0 {
        (size * (room - 4.0) / tw).max(10.0)
    } else {
        size
    };
    if !on {
        // The paddle's hinge across its middle, broken where the word stands (a line through
        // a word reads as struck out), then the dark lamp over it.
        let cx = x + 10.0 + (w - 10.0) * 0.5;
        let half = 0.5 * tw * size / 11.5 + 5.0;
        let groove = with_alpha(p.black, 0.22);
        let cy = r.center().y;
        b.hline(
            r.left() + 3.0 * k,
            m.p(cx - half, 0.0).x,
            cy,
            0.7 * k,
            groove,
        );
        b.hline(
            m.p(cx + half, 0.0).x,
            r.right() - 3.0 * k,
            cy,
            0.7 * k,
            groove,
        );
        b.circle(lamp, 2.6 * k, Fill::Solid(mix(p.rock, p.black, 0.45)));
    }
    sans(size, ink, weight).put(
        b,
        s,
        m,
        (x + 10.0 + (w - 10.0) * 0.5, y + h * 0.5 + size * 0.36),
        w - 18.0,
        Align2::CENTER_CENTER,
        word,
    );
    if st.focused {
        crate::kit::focus_ring(b, r, 3.0 * k, s);
    }
}

/// A rocker bank on the stepped parameter `key` at board `(x, y, w, h)`: one paddle per
/// word, the chosen one rocked in; a click chooses (one undo step), right-click learns it,
/// the hint says what the paddle under the pointer does. Returns the paddles' rects.
#[allow(clippy::too_many_arguments)]
pub(super) fn bank<const N: usize>(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SibilusInk,
    host: &mut dyn FxHost,
    key: &'static str,
    words: [&'static str; N],
    tips: &[&'static str; N],
    (x, y, w, h): (f32, f32, f32, f32),
) -> [Rect; N] {
    let now = (host.spec().get(key).round().max(0.0) as usize).min(N - 1);
    let name = host
        .spec()
        .param(key)
        .map_or("", |i| frame::tr(i.label_key));
    // Equal paddles, as the board draws them, while every word fits one with its margins;
    // otherwise each paddle as wide as its word needs and the rest shared out equally, so
    // every word keeps the same side margin (English «Removed», Spanish «Banda completa»).
    let avail = w - 3.0 * (N as f32 - 1.0);
    let kw = avail / N as f32;
    let mut widths = [kw; N];
    {
        let mut need = [0.0f32; N];
        with_brush(ui.painter(), |b| {
            for (i, word) in words.iter().enumerate() {
                let tw = text_w(
                    b,
                    s,
                    m,
                    &sans(11.5, p.ink, Weight::SemiBold),
                    Src::Key(word),
                );
                need[i] = tw + 30.0;
            }
        });
        if need.iter().any(|n| *n > kw) {
            let total: f32 = need.iter().sum();
            for (wd, n) in widths.iter_mut().zip(need) {
                *wd = if total <= avail {
                    n + (avail - total) / N as f32
                } else {
                    avail * n / total
                };
            }
        }
    }
    let mut out = [Rect::NOTHING; N];
    let mut pick = None;
    let mut px = x;
    for (i, word) in words.iter().enumerate() {
        let r = (px, y, widths[i], h);
        px += widths[i] + 3.0;
        let rect = m.r(r.0, r.1, r.2, r.3);
        let resp = ui.interact(rect, ui.id().with(("ds-face-bank", key, i)), Sense::click());
        let label = frame::tr(word);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, i == now, label)
        });
        let st = KitState::of(&resp, false).lit(i == now);
        with_brush(ui.painter(), |b| paddle(b, s, m, p, r, Src::Key(word), st));
        let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
        if resp.hovered() {
            hint::set_text(ui.ctx(), name, frame::tr(tips[i]), Caps::NONE);
        }
        if resp.clicked() && !learnt && i != now {
            pick = Some(i);
        }
        out[i] = rect;
    }
    if let Some(i) = pick {
        host.set(key, i as f32, None);
    }
    out
}

/// A push key on the rack at board `(x, y, w, h)`: brushed, a lit lower lip; lit like a
/// chosen paddle while `on`.
#[allow(clippy::too_many_arguments)]
pub(super) fn push_key(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SibilusInk,
    (x, y, w, h): (f32, f32, f32, f32),
    word: Src<'_>,
    st: KitState,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    b.rrect(
        m.r(x, y + 1.5, w, h),
        3.0 * k,
        Fill::Solid(with_alpha(p.black, 0.35)),
    );
    if st.lit {
        let face = on_key(p);
        let stops = [(0.0, mix(face, p.black, 0.22)), (0.45, face), (1.0, face)];
        b.rrect(r, 3.0 * k, Fill::Stops(&stops));
        b.rrect_stroke(r.shrink(0.8 * k), 2.6 * k, 1.6 * k, p.acc);
    } else {
        let lift = if st.hovered { 0.06 } else { 0.0 };
        b.rrect(
            r,
            3.0 * k,
            Fill::V(
                mix(p.rock, p.white, 0.14 + lift),
                mix(p.rock, p.black, 0.2 - lift),
            ),
        );
        b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.edge);
    }
    let size = 11.5;
    sans(
        size,
        if st.lit { p.ink } else { p.rock_ink },
        Weight::SemiBold,
    )
    .put(
        b,
        s,
        m,
        (x + w * 0.5, y + h * 0.5 + size * 0.36),
        w - 10.0,
        Align2::CENTER_CENTER,
        word,
    );
    if st.focused {
        crate::kit::focus_ring(b, r, 3.0 * k, s);
    }
}

/// A menu field at board `(x, y, w, h)`: a well, its word, a chevron.
#[allow(clippy::too_many_arguments)]
fn menu_face(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SibilusInk,
    (x, y, w, h): (f32, f32, f32, f32),
    text: Src<'_>,
    st: KitState,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    well(b, m, p, r);
    if st.hovered || st.lit {
        b.rrect(r, 3.0 * k, Fill::Solid(with_alpha(p.ink, 0.05)));
    }
    let size = 12.0;
    sans(size, p.ink, Weight::Medium).put(
        b,
        s,
        m,
        (x + 9.0, y + h * 0.5 + size * 0.36),
        w - 30.0,
        Align2::LEFT_CENTER,
        text,
    );
    let (cx, cy) = (x + w - 12.0, y + h * 0.5);
    b.segment(
        m.p(cx - 4.0, cy - 2.0),
        m.p(cx, cy + 2.5),
        1.5 * k,
        p.dim,
        true,
    );
    b.segment(
        m.p(cx, cy + 2.5),
        m.p(cx + 4.0, cy - 2.0),
        1.5 * k,
        p.dim,
        true,
    );
    if st.focused {
        crate::kit::focus_ring(b, r, 3.0 * k, s);
    }
}

/// Where the detector's key comes from, as a menu at board `at`: any strip of the desk
/// (Cantus), or the plug-in's sidechain input switched on (another DAW routes it).
fn key_menu(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SibilusInk,
    at: (f32, f32, f32, f32),
) -> Rect {
    let rev = host.revision();
    if st.words.key.as_ref().is_none_or(|(r, _)| *r != rev) {
        st.words.key = Some((rev, host.key_source()));
    }
    let id = ui.id().with("ds-face-key");
    let rect = m.r(at.0, at.1, at.2, at.3);
    let resp = ui.interact(rect, id, Sense::click());
    let name = frame::tr("ds.key");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
    if resp.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(open_id, open));
    }
    let kst = KitState::of(&resp, open);
    let anchor = controls::Anchor {
        at: rect.left_bottom(),
        field: rect,
    };
    let mut target = None;
    match st.words.key.as_ref().and_then(|(_, k)| k.as_ref()) {
        Some(KeySource::Strips {
            current,
            label,
            options,
        }) => {
            let current = *current;
            let text = if current.is_none() {
                Src::Key("ds.key_own")
            } else {
                Src::Str(label.as_str())
            };
            with_brush(ui.painter(), |b| menu_face(b, s, m, p, at, text, kst));
            if open {
                let mut items = vec![frame::radio(Src::Key("ds.key_own"), current.is_none())];
                items.extend(
                    options
                        .iter()
                        .map(|(sid, text)| frame::radio(Src::Str(text), current == Some(*sid))),
                );
                if let Some(i) = controls::list(ui, s, id, anchor, 180.0, &items) {
                    let to = if i == 0 {
                        None
                    } else {
                        options.get(i - 1).map(|o| o.0)
                    };
                    target = Some(KeyTarget::Strip(to));
                }
            }
        }
        Some(KeySource::Switch(on)) => {
            let on = *on;
            let text = Src::Key(if on {
                "export.sidechain.external"
            } else {
                "ds.key_own"
            });
            with_brush(ui.painter(), |b| menu_face(b, s, m, p, at, text, kst));
            if open {
                let items = [
                    frame::radio(Src::Key("ds.key_own"), !on),
                    frame::radio(Src::Key("export.sidechain.external"), on),
                ];
                if let Some(i) = controls::list(ui, s, id, anchor, 180.0, &items) {
                    target = Some(KeyTarget::Switch(i == 1));
                }
            }
        }
        None => {}
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            name,
            frame::tr("ds.key_tip"),
            Caps {
                menu: true,
                ..Caps::NONE
            },
        );
    }
    if let Some(t) = target {
        host.set_key_source(t);
    }
    rect
}

// ---- pills -----------------------------------------------------------------------------

fn ms1(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.1} ms");
}

fn ms0(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.0} ms");
}

fn pct(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0} %", v * 100.0);
}

fn thr_pill(v: f32, b: &mut String) {
    let _ = write!(b, "{} dB", Minus(v));
}

// ---- the face --------------------------------------------------------------------------

/// The two heroes and the five small caps.
const THR: Knob = Knob {
    key: "thr",
    label: "fx.ds.thr",
    cx: 86.0,
    cy: 195.0,
    r: 40.0,
    label_y: 138.0,
    label_size: 12.0,
    well: (246.0, 92.0, 23.0, 14.0),
    cell: (36.0, 126.0, 100.0, 143.0),
    ends: Some(("\u{2212}60", "0")),
    value: foot::<92, 23, 100>,
};

const RANGE: Knob = Knob {
    key: "range",
    label: "fx.ds.range",
    cx: 186.0,
    cy: 195.0,
    r: 32.0,
    label_y: 138.0,
    label_size: 12.0,
    well: (246.0, 78.0, 23.0, 13.0),
    cell: (141.0, 126.0, 90.0, 143.0),
    ends: Some(("0", "30")),
    value: foot::<78, 23, 90>,
};

/// A small cap at `cx` on the lower unit.
const fn small(key: &'static str, label: &'static str, cx: f32) -> Knob {
    Knob {
        key,
        label,
        cx,
        cy: 540.0,
        r: 23.0,
        label_y: 501.0,
        label_size: 11.5,
        well: (576.0, 72.0, 21.0, 12.5),
        cell: (cx - 38.0, 489.0, 76.0, 108.0),
        ends: None,
        value: foot::<72, 21, 76>,
    }
}

const SMALL: [Knob; 5] = [
    small("att", "fx.ds.att", 620.0),
    small("rel", "fx.ds.rel", 697.0),
    small("look", "fx.ds.look", 774.0),
    small("link", "fx.ds.link", 851.0),
    small("sens", "fx.ds.sens", 928.0),
];

/// A legend word on the plate at board `(x, y)` (its baseline), by `align`.
#[allow(clippy::too_many_arguments)]
fn legend(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SibilusInk,
    (x, y): (f32, f32),
    key: &'static str,
    align: Align2,
    w: f32,
) -> f32 {
    let words = cond(11.5, p.label, 0.12);
    words.put(b, s, m, (x, y), w, align, Src::Key(key));
    text_w(b, s, m, &words, Src::Key(key))
}

/// Everything the face draws and reaches, in `body`.
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    dss: &DeessSettings,
) {
    let m = Map::window(body);
    let s = super::super::modfx::faced(s).scaled(m.k);
    let s = &s;
    let p = ink();
    let m = &m;
    with_brush(&ui.painter_at(body), |b| {
        let key = (body, p);
        let face = &mut st.face;
        if face.baked_for != Some(key) || !b.replay(&face.baked) {
            face.baked = b.record(|b| case(b, m, &p));
            face.baked_for = Some(key);
        }
        // The printed legends.
        let w = legend(
            b,
            s,
            m,
            &p,
            (34.0, 122.0),
            "ds.card.cells",
            Align2::LEFT_CENTER,
            190.0,
        );
        b.hline(
            m.p(34.0 + w + 8.0, 0.0).x,
            m.p(230.0, 0.0).x,
            m.p(0.0, 118.0).y,
            m.k,
            p.rule,
        );
        legend(
            b,
            s,
            m,
            &p,
            (34.0, 287.0),
            "ds.key",
            Align2::LEFT_CENTER,
            40.0,
        );
        legend(
            b,
            s,
            m,
            &p,
            (34.0, 503.0),
            "fx.ds.mode",
            Align2::LEFT_CENTER,
            190.0,
        );
        legend(
            b,
            s,
            m,
            &p,
            (236.0, 503.0),
            "fx.ds.stereo",
            Align2::LEFT_CENTER,
            230.0,
        );
        legend(
            b,
            s,
            m,
            &p,
            (34.0, 557.0),
            "face.sibilus.turned_down",
            Align2::LEFT_CENTER,
            314.0,
        );
        legend(
            b,
            s,
            m,
            &p,
            (360.0, 557.0),
            "face.sibilus.hear",
            Align2::LEFT_CENTER,
            212.0,
        );
    });
    // The history first: the bridge prints the deepest cut it shows.
    super::glass::ribbon(host, st, ui, s, m, &p, dss);
    super::glass::bridge(st, ui, s, m, &p, dss);
    // The heroes, the key and Learn.
    st.face.hits.thr = knob_ui(ui, s, m, &p, host, &THR, &thr_pill, true);
    st.face.hits.range = knob_ui(ui, s, m, &p, host, &RANGE, &super::range_pill, true);
    st.face.hits.key = key_menu(host, st, ui, s, m, &p, (76.0, 273.0, 154.0, 21.0));
    learn_key(host, st, ui, s, m, &p, dss);
    super::glass::window(host, st, ui, s, m, &p, dss);
    // The lower unit.
    st.face.hits.mode = bank(
        ui,
        s,
        m,
        &p,
        host,
        "mode",
        super::MODE_KEYS,
        &MODE_TIPS,
        (34.0, 509.0, 190.0, 26.0),
    );
    st.face.hits.stereo = bank(
        ui,
        s,
        m,
        &p,
        host,
        "stereo",
        super::STEREO_KEYS,
        &STEREO_TIPS,
        (236.0, 509.0, 230.0, 26.0),
    );
    st.face.hits.proc = bank(
        ui,
        s,
        m,
        &p,
        host,
        "proc",
        super::PROC_KEYS,
        &PROC_TIPS,
        (34.0, 563.0, 314.0, 26.0),
    );
    st.face.hits.listen = bank(
        ui,
        s,
        m,
        &p,
        host,
        "listen",
        super::LISTEN_KEYS,
        &LISTEN_TIPS,
        (360.0, 563.0, 212.0, 26.0),
    );
    let voice = dss.detection == Detection::Voice;
    let pills: [controls::Pill<'_>; 5] = [&ms1, &ms0, &super::look_pill, &pct, &pct];
    for (i, kn) in SMALL.iter().enumerate() {
        // Sensitivity is the classifier's: Allround has none.
        let enabled = kn.key != "sens" || voice;
        st.face.hits.caps[i] = knob_ui(ui, s, m, &p, host, kn, pills[i], enabled);
    }
}

/// *Learn threshold*: it starts listening (lit, counting the sibilants heard), and a second
/// press sets the threshold from what it heard — one undo step.
fn learn_key(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SibilusInk,
    dss: &DeessSettings,
) {
    let lang = crate::i18n::locale();
    let voice = dss.detection == Detection::Voice;
    let heard = if st.learning {
        let mut n = 0;
        super::runs(st.learn_cols.iter(), voice, |_| n += 1);
        n
    } else {
        0
    };
    if st.words.learn != Some((st.learning, heard, lang)) {
        st.words.learn_text = if st.learning {
            crate::i18n::tf("face.sibilus.learning", &[("n", &heard)])
        } else {
            crate::i18n::t("ds.learn")
        };
        st.words.learn = Some((st.learning, heard, lang));
    }
    let at = (34.0, 297.0, 196.0, 21.0);
    let rect = m.r(at.0, at.1, at.2, at.3);
    let resp = ui.interact(rect, ui.id().with("ds-face-learn"), Sense::click());
    let name = frame::tr("ds.learn");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let kst = KitState::of(&resp, st.learning);
    let text = st.words.learn_text.as_str();
    with_brush(ui.painter(), |b| {
        push_key(b, s, m, p, at, Src::Str(text), kst)
    });
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, frame::tr("ds.learn_tip"), Caps::NONE);
    }
    if resp.clicked() {
        super::learn(host, st);
    }
    st.face.hits.learn = rect;
}
