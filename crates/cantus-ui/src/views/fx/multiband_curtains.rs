//! Multiplex's face of round 51, «Cortinas» (ADR 0190's way; the board
//! `docs/round51/faces4/multiplex-A.png`, its code `tools/design/r51faces4/multiplex.py`).
//!
//! One glass in columns, a column per band between its crossovers, in two regions with one
//! scale each: on top the gain lane (dB, its scale at the right) where what a band takes now
//! hangs from a 0 dB rail as a pleated curtain and what it adds rises above it — the hem is
//! the device's real response (the bands' gains through the crossovers, the same filters
//! the audio runs), the deepest of the last two seconds a dotted hold line, each band's
//! reach a bracketed lens and its own gain a dot to drag; under a dark separator the level
//! region (dBFS, its scale at the left): the spectrum, each band's level as a bar lit past
//! a working threshold, its thresholds as lines to drag and each threshold · ratio read at
//! the column's top. The crossovers are handles on the axis with their frequency. Under the
//! glass the band picked in one engraved card: who it is (on, solo, mute, place, key, the
//! free key, remove), its transfer, ABOVE's Threshold and Ratio as the heroes with its
//! Range beside them, then BELOW, KEY and RESPONSE. The history lanes of before give way to
//! the curtains and the hold lines (owner-approved, 2026-12-21). The cards of before stay as
//! *Classic* in the ⋯ menu (`unit_views`: `{"multiplex": "classic"}`).
//!
//! Every number on it is the unit's parameter or its telemetry; at rest it holds and asks
//! for no frame (ADR 0192).

use super::super::board::{self as bd, Map, Words};
use super::super::controls;
use super::super::frame;
use super::super::host::{FxHost, KeySource, KeyTarget};
use super::{
    flip, key, key_set, remove_band, Hz, Ratio, State, KEY_LABELS, KEY_TIPS, LISTEN_LABELS,
    LISTEN_TIPS, MODE_LABELS, MODE_TIPS, PLACE_LABELS, PLACE_TIPS, SLOPE_LABELS, SLOPE_TIPS,
};
use crate::kit::board as part;
use crate::kit::brush::Baked;
use crate::kit::cell::CellLook;
use crate::kit::color::{ensure_contrast, mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{MultiplexInk, MultiplexPal, MULTIPLEX_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State as KitState, Style};
use cantus_core::fx::multiband::MB_BANDS;
use cantus_dsp::multiplex::{Layout, Settings, Slope};
use cantus_engine::fx::multiband::{T_GAIN, T_INPUT, T_LEVEL, T_OUTPUT};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1040.0, 640.0);
/// How long the hold line remembers, seconds.
pub const HOLD_S: f64 = 2.0;
/// How long the telemetry may hold still before the face rests (a large buffer's blocks
/// come a few frames apart).
const STALE_S: f64 = 0.25;

/// The editor card under the glass (board).
pub(super) const CARD: (f32, f32, f32, f32) = (16.0, 372.0, 1008.0, 238.0);

/// Where the face's controls are on screen (the e2e test reaches them here).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Hits {
    pub mode: [Rect; 3],
    pub slope: [Rect; 4],
    pub listen: [Rect; 3],
    pub key_menu: Rect,
    pub out: Rect,
    pub glass: Rect,
    /// Each band's gain dot and its badge over its column, by band number.
    pub dots: [Rect; MB_BANDS],
    pub badges: [Rect; MB_BANDS],
    /// Each crossover's handle, by the band it starts.
    pub xovers: [Rect; MB_BANDS],
    pub on: Rect,
    pub solo: Rect,
    pub mute: Rect,
    pub place: [Rect; 3],
    pub keyed: [Rect; 2],
    pub free: Rect,
    pub remove: Rect,
    pub transfer: Rect,
    /// The band's cells: thr, ratio, range, thr_lo, ratio_lo, range_lo, key_lo, key_hi,
    /// knee, att, rel, la, gain.
    pub cells: [Rect; 13],
    pub quick: [Rect; 3],
}

impl Default for Hits {
    fn default() -> Self {
        Hits {
            mode: [Rect::NOTHING; 3],
            slope: [Rect::NOTHING; 4],
            listen: [Rect::NOTHING; 3],
            key_menu: Rect::NOTHING,
            out: Rect::NOTHING,
            glass: Rect::NOTHING,
            dots: [Rect::NOTHING; MB_BANDS],
            badges: [Rect::NOTHING; MB_BANDS],
            xovers: [Rect::NOTHING; MB_BANDS],
            on: Rect::NOTHING,
            solo: Rect::NOTHING,
            mute: Rect::NOTHING,
            place: [Rect::NOTHING; 3],
            keyed: [Rect::NOTHING; 2],
            free: Rect::NOTHING,
            remove: Rect::NOTHING,
            transfer: Rect::NOTHING,
            cells: [Rect::NOTHING; 13],
            quick: [Rect::NOTHING; 3],
        }
    }
}

/// The cells' fields, in [`Hits::cells`]'s order.
pub const CELL_FIELDS: [&str; 13] = [
    "thr", "ratio", "range", "thr_lo", "ratio_lo", "range_lo", "key_lo", "key_hi", "knee", "att",
    "rel", "la", "gain",
];

/// What the face shows now (tests read it).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Now {
    /// Each band's dynamic gain over its column (the telemetry's), dB.
    pub gains: [f32; MB_BANDS],
    /// Each band's level bar, dB (the telemetry's).
    pub levels: [f32; MB_BANDS],
    /// Each band's hold line: its own gain plus the deepest of the last two seconds, dB.
    pub holds: [f32; MB_BANDS],
    /// The meters' peaks as drawn: in, out (dB).
    pub peaks: [f32; 2],
    /// The band the card edits.
    pub band: Option<usize>,
}

/// A drag on the glass.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) enum Grab {
    Crossover(usize),
    Threshold(usize, bool),
    Gain(usize, f32, f32),
    Key(usize, bool),
}

/// Points the curtains' hem is evaluated at: every 2 board points across the glass.
pub(super) const NP: usize = 431;

/// What the face remembers between frames.
#[derive(Debug)]
pub struct Face {
    pub hits: Hits,
    pub now: Now,
    /// The telemetry last frame (gains, levels, meters) and when it last moved.
    heard: [f32; 2 * MB_BANDS + 4],
    moved_at: Option<f64>,
    pub(super) grab: Option<Grab>,
    pub(super) tgrab: Option<super::TGrab>,
    /// The hem now and the side's, dB at each of [`NP`] points.
    pub(super) mid: [f32; NP],
    pub(super) side: [f32; NP],
    /// What the hem was evaluated for: the settings, the bands' gains, the rate, the split.
    pub(super) curve_for: Option<(Settings, [f32; MB_BANDS], f32, bool)>,
    /// The deck, the card and the glass's frame as drawn, and what they were drawn for.
    baked: Baked,
    baked_for: Option<(Rect, MultiplexInk)>,
}

impl Default for Face {
    fn default() -> Self {
        Face {
            hits: Hits::default(),
            now: Now::default(),
            heard: [0.0; 2 * MB_BANDS + 4],
            moved_at: None,
            grab: None,
            tgrab: None,
            mid: [0.0; NP],
            side: [0.0; NP],
            curve_for: None,
            baked: Baked::default(),
            baked_for: None,
        }
    }
}

impl Face {
    /// Sound moves the telemetry, a hold line still has to let go, or something is
    /// dragged: frames wanted.
    pub fn live(&self) -> bool {
        self.moved_at.is_some() || self.grab.is_some() || self.tgrab.is_some()
    }

    /// Note this frame's telemetry at `now` (seconds): it moved, or it has held still long
    /// enough that the hold lines have let go of it.
    pub(super) fn heard(&mut self, tel: &[f32; 64], meters: &[f32; 4], now: f64) {
        let mut at = [0.0f32; 2 * MB_BANDS + 4];
        at[..MB_BANDS].copy_from_slice(&tel[T_GAIN..T_GAIN + MB_BANDS]);
        at[MB_BANDS..2 * MB_BANDS].copy_from_slice(&tel[T_LEVEL..T_LEVEL + MB_BANDS]);
        at[2 * MB_BANDS..2 * MB_BANDS + 2].copy_from_slice(&tel[T_INPUT..T_INPUT + 2]);
        at[2 * MB_BANDS + 2..].copy_from_slice(&tel[T_OUTPUT..T_OUTPUT + 2]);
        // The meters fall on their own after the sound: while one still shows, frames.
        let falling = meters.iter().any(|m| *m > -60.0);
        if at != self.heard {
            self.heard = at;
            self.moved_at = Some(now);
        } else if self
            .moved_at
            .is_some_and(|t| (now - t > HOLD_S + STALE_S && !falling) || now < t)
        {
            self.moved_at = None;
        }
    }
}

// ---- inks ------------------------------------------------------------------------------

/// The room's paint for the face now.
pub(super) fn ink() -> MultiplexInk {
    MultiplexPal::pick(&MULTIPLEX_ROOMS, &crate::kit::tokens::current())
}

/// Band `b`'s colour on the glass (dark in every room).
pub(super) fn glass_of(p: &MultiplexInk, b: usize) -> Color32 {
    match b % 8 {
        0 => p.band_glass0,
        1 => p.band_glass1,
        2 => p.band_glass2,
        3 => p.band_glass3,
        4 => p.band_glass4,
        5 => p.band_glass5,
        6 => p.band_glass6,
        _ => p.band_glass7,
    }
}

/// Band `b`'s colour on the deck (its number and gain over the glass, its card's marks).
pub(super) fn deck_of(p: &MultiplexInk, b: usize) -> Color32 {
    match b {
        0 => p.band_deck0,
        1 => p.band_deck1,
        2 => p.band_deck2,
        3 => p.band_deck3,
        _ if p.light => ensure_contrast(glass_of(p, b), p.deck1, 4.5),
        _ => glass_of(p, b),
    }
}

/// The groups' colours: ABOVE, BELOW, RESPONSE, KEY (today's section family).
pub(super) fn group_of(p: &MultiplexInk, g: usize) -> Color32 {
    [
        p.groups_above,
        p.groups_below,
        p.groups_response,
        p.groups_key,
    ][g.min(3)]
}

/// How strong Night's bloom is in `p`'s room: none in Slate and Paper, whole in Night.
pub(super) fn bloom(p: &MultiplexInk) -> f32 {
    (p.glow / 2.6).clamp(0.0, 1.0)
}

// ---- words -----------------------------------------------------------------------------

/// Words in the board's sans at `size`, `weight`.
pub(super) fn sans(size: f32, color: Color32, weight: Weight) -> Words {
    Words::new(size, color).weight(weight)
}

/// The skin's engraved condensed capitals at `size`, `track` of the size apart.
pub(super) fn caps(size: f32, color: Color32, track: f32) -> Words {
    let mut w = Words::new(size, color).caps(size * track);
    w.face = Some((Weight::SemiBold, true));
    w
}

/// The boards' mono at 500–600.
pub(super) fn mono(size: f32, color: Color32) -> Words {
    let mut w = Words::new(size, color).mono_strong();
    w.size = size;
    w
}

/// The boards' mono at 600 (the bands' gains over their columns, the crossovers' wells).
pub(super) fn mono_bold(size: f32, color: Color32) -> Words {
    let mut w = mono(size, color);
    w.face = Some((Weight::SemiBold, false));
    w
}

/// How wide `src` reads in `words`, board points.
pub(super) fn text_w(b: &Brush, s: &Style, m: &Map, words: &Words, src: Src<'_>) -> f32 {
    use crate::kit::text::{self as ktext, Elide, Face as TFace, Policy, Text};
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

/// Words in the boards' mono with their spaces whole («150 Hz», «4.0:1 · 1.0:1»): each
/// word set apart, a mono space between them (a value's role would set a unit a size down,
/// a hair from its number). Placed by `align` at board `(x, y)` (its baseline); returns
/// its width, board points.
#[allow(clippy::too_many_arguments)]
pub(super) fn mono_words(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    (x, y): (f32, f32),
    align: egui::Align,
    text: &str,
    size: f32,
    ink: Color32,
    bold: bool,
) -> f32 {
    let w = if bold {
        mono_bold(size, ink)
    } else {
        mono(size, ink)
    };
    let space = text_w(b, s, m, &w, Src::Str("0"));
    let mut total = 0.0;
    for (i, word) in text.split(' ').enumerate() {
        if i > 0 {
            total += space;
        }
        total += text_w(b, s, m, &w, Src::Str(word));
    }
    let mut at = match align {
        egui::Align::Min => x,
        egui::Align::Center => x - total * 0.5,
        egui::Align::Max => x - total,
    };
    for word in text.split(' ') {
        let ww = text_w(b, s, m, &w, Src::Str(word));
        w.put(
            b,
            s,
            m,
            (at, y),
            ww + 2.0,
            Align2::LEFT_CENTER,
            Src::Str(word),
        );
        at += ww + space;
    }
    total
}

/// A number with a true minus, one decimal (a value that rounds to zero has no sign).
pub struct Signed(pub f32);

impl std::fmt::Display for Signed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let v = if self.0.abs() < 0.05 { 0.0 } else { self.0 };
        if v < 0.0 {
            write!(f, "\u{2212}{:.1}", -v)
        } else {
            write!(f, "{v:.1}")
        }
    }
}

/// A gain with its sign either way: `+8.0`, `−4.7`, `+0.0`.
pub struct Plus(pub f32);

impl std::fmt::Display for Plus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0 > -0.05 {
            write!(f, "+{:.1}", self.0.max(0.0))
        } else {
            write!(f, "{}", Signed(self.0))
        }
    }
}

/// A threshold read on the glass: `−24`, `0`.
pub struct Whole(pub f32);

impl std::fmt::Display for Whole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let v = self.0.round();
        if v < 0.0 {
            write!(f, "\u{2212}{:.0}", -v)
        } else {
            write!(f, "{v:.0}")
        }
    }
}

// ---- pills (what a cell's value reads) -------------------------------------------------

fn pill_db(v: f32, b: &mut String) {
    let _ = write!(b, "{} dB", Signed(v));
}

fn pill_plus(v: f32, b: &mut String) {
    let _ = write!(b, "{} dB", Plus(v));
}

fn pill_width(v: f32, b: &mut String) {
    let _ = write!(b, "{:.1} dB", v.abs());
}

fn pill_ratio(v: f32, b: &mut String) {
    let _ = write!(b, "{}", Ratio(v));
}

fn pill_ms(v: f32, b: &mut String) {
    let _ = if v >= 1_000.0 {
        write!(b, "{:.2} s", v / 1_000.0)
    } else if v >= 10.0 {
        write!(b, "{v:.0} ms")
    } else {
        write!(b, "{v:.1} ms")
    };
}

fn pill_la(v: f32, b: &mut String) {
    if v <= 0.0 {
        b.push_str(frame::tr("mb.off"));
    } else {
        pill_ms(v, b);
    }
}

fn pill_hz(v: f32, b: &mut String) {
    let _ = write!(b, "{}", Hz(v));
}

/// A readout split into its number and its unit: «−34.0 dB» → «−34.0», «dB»; a ratio
/// «4.0:1» → «4.0», «:1» (a stretch «1:2.0» stays whole).
pub(super) fn split(text: &str) -> (&str, &str) {
    if let Some(n) = text.strip_suffix(":1") {
        if !n.contains(':') {
            return (n.trim_end(), ":1");
        }
        return (text, "");
    }
    bd::split(text)
}

// ---- painters (the board's parts, each in the face's paint) ----------------------------

/// A value ring (`KnobShape::Arc`) at screen `c`, radius `r` board points: the 270° track,
/// the default's notch just outside it, the value's arc from the default in `col`, a dark
/// disc with a lit rim and a pointer.
#[allow(clippy::too_many_arguments)]
pub(super) fn ring(
    b: &mut Brush,
    m: &Map,
    p: &MultiplexInk,
    c: Pos2,
    r: f32,
    v: f32,
    from: f32,
    col: Color32,
    sw: f32,
) {
    let k = m.k;
    b.arc(
        c,
        r * k,
        part::ang(0.0),
        part::ang(1.0),
        sw * k,
        p.track,
        true,
    );
    let a = part::ang(from);
    b.segment(
        part::at(c, (r + sw * 0.5 + 1.5) * k, a),
        part::at(c, (r + sw * 0.5 + 5.5) * k, a),
        1.6 * k,
        p.notch,
        false,
    );
    if (v - from).abs() > 1e-3 {
        b.arc(
            c,
            r * k,
            part::ang(v.min(from)),
            part::ang(v.max(from)),
            sw * k,
            col,
            true,
        );
    }
    let rr = r - 5.5;
    part::round_shadow(b, c, rr * k, 1.6 * k, p.black, 0.5);
    b.circle(
        c,
        rr * k,
        Fill::V(mix(p.disc, p.white, 0.10), mix(p.disc, p.black, 0.25)),
    );
    b.circle_stroke(c, (rr - 0.7) * k, 1.4 * k, p.rim);
    b.circle(
        c,
        rr * 0.62 * k,
        Fill::V(mix(p.disc, p.white, 0.07), p.disc),
    );
    let av = part::ang(v);
    b.segment(
        part::at(c, rr * 0.30 * k, av),
        part::at(c, rr * 0.84 * k, av),
        (rr * 0.1).max(2.0) * k,
        p.pointer,
        true,
    );
}

/// Pills side by side (`SwitchShape::Pill`) at board `(x, y, w, h)`: a trough, the chosen
/// one lit, the hovered one lifted.
#[allow(clippy::too_many_arguments)]
pub(super) fn seg(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &MultiplexInk,
    (x, y, w, h): (f32, f32, f32, f32),
    labels: &[Src<'_>],
    chosen: usize,
    hovered: Option<usize>,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    b.rrect(r, h * 0.5 * k, Fill::Solid(p.seg));
    b.rrect_stroke(r, h * 0.5 * k, 0.8 * k, p.card_edge);
    let cw = w / labels.len() as f32;
    for (i, lab) in labels.iter().enumerate() {
        let cx = x + i as f32 * cw + cw * 0.5;
        let inner = m.r(x + i as f32 * cw + 2.0, y + 2.0, cw - 4.0, h - 4.0);
        if i == chosen {
            b.rrect(inner, (h - 4.0) * 0.5 * k, Fill::Solid(p.seg_on));
        } else if hovered == Some(i) {
            b.rrect(
                inner,
                (h - 4.0) * 0.5 * k,
                Fill::Solid(with_alpha(p.seg_on, 0.16)),
            );
        }
        let words = if i == chosen {
            sans(11.5, p.seg_on_ink, Weight::SemiBold)
        } else {
            sans(11.5, p.seg_ink, Weight::Regular)
        };
        words.put(
            b,
            s,
            m,
            (cx, y + h * 0.5 + 11.5 * 0.36),
            cw - 4.0,
            Align2::CENTER_CENTER,
            *lab,
        );
    }
}

/// Today's switch at board `(x, cy)`: a track with a thumb, lit in `col` and to the right
/// when on (the lit thumb dark on the light track: white is 2.2:1 there).
#[allow(clippy::too_many_arguments)]
pub(super) fn toggle(
    b: &mut Brush,
    m: &Map,
    p: &MultiplexInk,
    (x, cy): (f32, f32),
    on: bool,
    col: Color32,
    w: f32,
    h: f32,
) {
    let k = m.k;
    let r = m.r(x, cy - h * 0.5, w, h);
    b.rrect(r, h * 0.5 * k, Fill::Solid(if on { col } else { p.well }));
    b.rrect_stroke(
        r,
        h * 0.5 * k,
        0.9 * k,
        if on { p.card_edge } else { p.rim },
    );
    let tx = if on { x + w - h * 0.5 } else { x + h * 0.5 };
    b.circle(
        m.p(tx, cy),
        (h * 0.5 - 1.8) * k,
        Fill::Solid(if on { p.seg_on_ink } else { p.rim }),
    );
}

/// A button with today's switch in it, then its word, at board `(x, y, w, h)`.
#[allow(clippy::too_many_arguments)]
pub(super) fn pill(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &MultiplexInk,
    (x, y, w, h): (f32, f32, f32, f32),
    word: Src<'_>,
    on: bool,
    col: Color32,
    st: KitState,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    let round = if h < 24.0 { h * 0.5 } else { 5.0 } * k;
    let ground = if st.hovered {
        mix(p.seg, p.seg_ink, 0.06)
    } else {
        p.seg
    };
    b.rrect(r, round, Fill::Solid(ground));
    b.rrect_stroke(r, round, 0.8 * k, p.card_edge);
    toggle(b, m, p, (x + 7.0, y + h * 0.5), on, col, 20.0, 11.0);
    // The board's tracking; else none; else half a point smaller (a longer word).
    let avail = w - 35.0;
    let mut words = sans(11.5, p.seg_ink, Weight::SemiBold).caps(11.5 * 0.04);
    if text_w(b, s, m, &words, word) > avail {
        words.spacing = 0.0;
        if text_w(b, s, m, &words, word) > avail {
            words.size = 11.0;
        }
    }
    words.put(
        b,
        s,
        m,
        (x + 31.0, y + h * 0.5 + 11.5 * 0.36),
        avail + 2.0,
        Align2::LEFT_CENTER,
        word,
    );
    if st.focused {
        crate::kit::focus_ring(b, r, round, s);
    }
}

/// A sunken well at screen `r`.
pub(super) fn well(b: &mut Brush, m: &Map, p: &MultiplexInk, r: Rect) {
    part::well(b, r, 3.0 * m.k, p.well, p.well_edge, p.white, m.k);
}

/// A value and its unit set apart, centred at board `cx` on the baseline `y`: the number in
/// the mono at `size`, the unit at 11 in the dim ink, 4 points after it.
#[allow(clippy::too_many_arguments)]
pub(super) fn value(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    (cx, y): (f32, f32),
    text: &str,
    size: f32,
    ink: Color32,
    dim: Color32,
) {
    let (num, unit) = split(text);
    let nw = mono(size, ink);
    let uw = sans(11.0, dim, Weight::Regular);
    let vw = text_w(b, s, m, &nw, Src::Str(num));
    let w_u = if unit.is_empty() {
        0.0
    } else {
        text_w(b, s, m, &uw, Src::Str(unit)) + 4.0
    };
    let x0 = cx - (vw + w_u) * 0.5;
    nw.put(
        b,
        s,
        m,
        (x0, y),
        vw + 2.0,
        Align2::LEFT_CENTER,
        Src::Str(num),
    );
    if !unit.is_empty() {
        uw.put(
            b,
            s,
            m,
            (x0 + vw + 4.0, y),
            w_u + 2.0,
            Align2::LEFT_CENTER,
            Src::Str(unit),
        );
    }
}

/// A group's engraved name at board `(x, y)` and the rule that runs to `x + w`.
#[allow(clippy::too_many_arguments)]
pub(super) fn group(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &MultiplexInk,
    (x, y, w): (f32, f32, f32),
    src: Src<'_>,
    col: Color32,
) {
    let words = caps(11.5, col, 0.10);
    let tw = text_w(b, s, m, &words, src);
    words.put(b, s, m, (x, y), w, Align2::LEFT_CENTER, src);
    let x0 = x + tw + 8.0;
    if x0 < x + w {
        b.hline(
            m.p(x0, 0.0).x,
            m.p(x + w, 0.0).x,
            m.p(0.0, y - 4.0).y,
            m.k,
            with_alpha(p.rule, 0.9),
        );
    }
}

/// The deck (smoked violet glass, one long diagonal sheen) and the band's card: what
/// changes only with the window and the room.
fn case(b: &mut Brush, m: &Map, p: &MultiplexInk) {
    let k = m.k;
    let (w, h) = WINDOW;
    b.rect(
        b.snap_rect(m.r(0.0, 38.0, w, h - 62.0)),
        Fill::V(p.deck0, p.deck1),
    );
    // The sheen: from the top left along (1, 0.4) of the left 55 %, as the board's
    // gradient in its box (t = (u + 0.4 v) / 1.16).
    let a = if p.light { 0.35 } else { 0.045 };
    let (x0, y0, x1, y1) = (0.0, 38.0, w * 0.55, h - 24.0);
    let t = |u: f32, v: f32| ((u + 0.4 * v) / 1.16).clamp(0.0, 1.0);
    let c = |u: f32, v: f32| with_alpha(p.white, a * (1.0 - t(u, v)));
    let (tl, tr, bl, br) = (m.p(x0, y0), m.p(x1, y0), m.p(x0, y1), m.p(x1, y1));
    b.shaded_tri([tl, tr, br], [c(0.0, 0.0), c(1.0, 0.0), c(1.0, 1.0)]);
    b.shaded_tri([tl, br, bl], [c(0.0, 0.0), c(1.0, 1.0), c(0.0, 1.0)]);
    // The band's card.
    let (x, y, cw, ch) = CARD;
    b.rrect(
        m.r(x, y + 2.0, cw, ch),
        7.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    let r = m.r(x, y, cw, ch);
    b.rrect(
        r,
        7.0 * k,
        Fill::V(mix(p.card, p.white, 0.04), mix(p.card, p.black, 0.06)),
    );
    b.rrect_stroke(r, 7.0 * k, k, p.card_edge);
    b.hline(
        m.p(x + 7.0, 0.0).x,
        m.p(x + cw - 7.0, 0.0).x,
        m.p(0.0, y + 1.0).y,
        0.8 * k,
        with_alpha(p.white, if p.light { 0.8 } else { 0.10 }),
    );
}

// ---- controls --------------------------------------------------------------------------

/// Pills that are a stepped parameter's values at board `r`: drawn as the board draws
/// them, each segment's word and what it does on the help line, the parameter's menu and
/// learn. Returns the segment clicked (not the chosen one, not taken by the learn mode).
#[allow(clippy::too_many_arguments)]
pub(super) fn seg_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &MultiplexInk,
    host: &mut dyn FxHost,
    key: &'static str,
    r: (f32, f32, f32, f32),
    labels: &[Src<'static>],
    tips: &[&'static str],
    chosen: usize,
    out: &mut [Rect],
) -> Option<usize> {
    let rect = m.r(r.0, r.1, r.2, r.3);
    let n = labels.len();
    let cw = r.2 / n as f32;
    for (i, o) in out.iter_mut().enumerate().take(n) {
        *o = m.r(r.0 + i as f32 * cw, r.1, cw, r.3);
    }
    let resp = ui.interact(rect, ui.id().with(("mb-face-seg", key)), Sense::click());
    let name = host
        .spec()
        .param(key)
        .map_or("", |i| frame::tr(i.label_key));
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::RadioGroup, true, name));
    let at = |q: Pos2| (((q.x - rect.left()) / (cw * m.k)).max(0.0) as usize).min(n - 1);
    let hovered = resp.hover_pos().map(at);
    with_brush(ui.painter(), |b| {
        seg(b, s, m, p, r, labels, chosen, hovered);
        if resp.has_focus() {
            crate::kit::focus_ring(b, rect, r.3 * 0.5 * m.k, s);
        }
    });
    if let Some(i) = hovered {
        let tip = tips.get(i).map_or("", |k| frame::tr(k));
        match labels[i] {
            Src::Key(k) => hint::set_text(ui.ctx(), frame::tr(k), tip, Caps::NONE),
            _ => hint::set_text(ui.ctx(), name, tip, Caps::NONE),
        }
    }
    let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
    if resp.clicked() && !learnt {
        resp.interact_pointer_pos()
            .or(resp.hover_pos())
            .map(at)
            .filter(|i| *i != chosen)
    } else {
        None
    }
}

/// A switch button at board `r` bound to band `band`'s `field` (on, solo, mute,
/// key_free): drawn as the board draws it, its help, the parameter's menu and learn; a
/// click flips it (one undo step).
#[allow(clippy::too_many_arguments)]
pub(super) fn pill_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &MultiplexInk,
    host: &mut dyn FxHost,
    (band, field): (usize, &'static str),
    r: (f32, f32, f32, f32),
    word: Src<'static>,
    on: bool,
    col: Color32,
    tip: &'static str,
) -> Rect {
    let rect = m.r(r.0, r.1, r.2, r.3);
    let k = key(band, field);
    let resp = ui.interact(rect, ui.id().with(("mb-face-pill", k)), Sense::click());
    let name = host.spec().param(k).map_or("", |i| frame::tr(i.label_key));
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, name));
    let st = KitState::of(&resp, false).lit(on);
    with_brush(ui.painter(), |b| pill(b, s, m, p, r, word, on, col, st));
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, frame::tr(tip), Caps::NONE);
    }
    let learnt = controls::stepped_offer(ui, s, host, k, name, &resp);
    if resp.clicked() && !learnt {
        flip(host, band, field, on);
    }
    rect
}

/// A well `W` × `H` at the foot of a cell `CW` wide, centred: where a value reads and is
/// typed.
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

/// A ring's cell on the board: its parameter, its name, its centre column, its name's
/// baseline, its ring's centre, radius and width, and where its value reads.
#[derive(Copy, Clone)]
pub(super) struct Knob {
    pub key: &'static str,
    pub label: Src<'static>,
    pub cx: f32,
    pub top: f32,
    pub cy: f32,
    pub r: f32,
    pub sw: f32,
    /// The cell's width and its foot (the value's baseline, or the well's bottom).
    pub cw: f32,
    pub bottom: f32,
    /// The value's well (width), when it reads in one.
    pub well: Option<f32>,
    pub hero: bool,
    pub col: Color32,
    pub value: fn(Rect, &Style) -> Rect,
}

impl Knob {
    /// The cell on the board (x, y, w, h): its name to its value's foot.
    pub fn cell(&self) -> (f32, f32, f32, f32) {
        let top = self.top - 14.0;
        (self.cx - self.cw * 0.5, top, self.cw, self.bottom - top)
    }
}

/// A knob on the face with every gesture of the kit's cell; `pill` writes its value; the
/// help line says what it does. Drawn disabled (and not reached) when `off`.
#[allow(clippy::too_many_arguments)]
pub(super) fn knob_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &MultiplexInk,
    host: &mut dyn FxHost,
    kn: &Knob,
    pill: controls::Pill<'_>,
    tip: &'static str,
    off: bool,
) -> Rect {
    let (x, y, w, h) = kn.cell();
    let r = m.r(x, y, w, h);
    let paint = |b: &mut Brush, _rect: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        knob_cell(b, s, st, l, p, m, kn, off);
    };
    if off {
        let mut c = ui.new_child(egui::UiBuilder::new().max_rect(r));
        c.disable();
        bd::knob(&mut c, s, host, kn.key, pill, r, kn.value, &paint);
    } else {
        bd::knob(ui, s, host, kn.key, pill, r, kn.value, &paint);
    }
    if ui.rect_contains_pointer(r) && !ui.input(|i| i.pointer.any_down()) {
        let name = host
            .spec()
            .param(kn.key)
            .map_or("", |i| frame::tr(i.label_key));
        hint::set_text(ui.ctx(), name, frame::tr(tip), Caps::PARAM);
    }
    r
}

/// A knob's cell as the board draws it: its name, the ring, its value (in a well for
/// ABOVE's three).
#[allow(clippy::too_many_arguments)]
fn knob_cell(
    b: &mut Brush,
    s: &Style,
    st: KitState,
    l: &CellLook<'_>,
    p: &MultiplexInk,
    m: &Map,
    kn: &Knob,
    off: bool,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let k = m.k;
    let name = if kn.hero {
        sans(12.0, p.label, Weight::SemiBold)
    } else {
        sans(11.5, p.label, Weight::Regular)
    };
    name.put(
        b,
        s,
        m,
        (kn.cx, kn.top),
        kn.cw + 24.0,
        Align2::CENTER_CENTER,
        kn.label,
    );
    let c = m.p(kn.cx, kn.cy);
    ring(b, m, p, c, kn.r, kl.value, kl.default, kn.col, kn.sw);
    if (st.hovered || st.active) && !off {
        b.circle_stroke(
            c,
            (kn.r + kn.sw * 0.5 + 0.5) * k,
            k,
            with_alpha(kn.col, 0.55),
        );
    }
    match kn.well {
        Some(ww) => {
            let wr = m.r(kn.cx - ww * 0.5, kn.bottom - 22.0, ww, 22.0);
            well(b, m, p, wr);
            value(
                b,
                s,
                m,
                (kn.cx, kn.bottom - 11.0 + 13.0 * 0.36),
                l.value,
                13.0,
                p.ink,
                p.dim,
            );
        }
        None => value(
            b,
            s,
            m,
            (kn.cx, kn.bottom - 5.0),
            l.value,
            12.0,
            p.ink,
            p.dim,
        ),
    }
    bd::marks(b, c, (kn.r + kn.sw * 0.5 + 6.0) * k, s, st, l);
    if off {
        b.circle(c, (kn.r + 6.0) * k, Fill::Solid(with_alpha(p.card, 0.5)));
    }
}

// ---- the face --------------------------------------------------------------------------

/// Everything the face draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    set: &Settings,
    lay: &Layout,
    tel: &[f32; 64],
    sr: f32,
) {
    let m = Map::window_of(body, WINDOW.0, WINDOW.1);
    let time = ui.input(|i| i.time);
    let s = super::super::modfx::faced(s).scaled(m.k);
    let p = ink();
    st.face.heard(tel, &st.meters, time);
    with_brush(&ui.painter_at(body), |b| {
        let key = (body, p);
        let face = &mut st.face;
        if face.baked_for != Some(key) || !b.replay(&face.baked) {
            face.baked = b.record(|b| case(b, &m, &p));
            face.baked_for = Some(key);
        }
    });
    head(host, st, ui, &s, &m, &p, set);
    let hover = super::glass::glass(host, st, ui, &s, &m, &p, set, lay, tel, sr);
    head_words(st, ui, &s, &m, &p, set, lay, tel, hover);
    output(host, st, ui, &s, &m, &p);
    band_card(host, st, ui, &s, &m, &p, set, lay, tel);
    super::band_menu(host, st, ui, &s);
}

/// The head: the mode, the slope, what to hear, the key.
#[allow(clippy::too_many_arguments)]
fn head(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &MultiplexInk,
    set: &Settings,
) {
    let h = &mut st.face.hits;
    if let Some(i) = seg_ui(
        ui,
        s,
        m,
        p,
        host,
        "mode",
        (16.0, 46.0, 204.0, 26.0),
        &MODE_LABELS,
        &MODE_TIPS,
        set.mode as usize,
        &mut h.mode,
    ) {
        host.set("mode", i as f32, None);
    }
    let slope = Slope::ALL.iter().position(|x| *x == set.slope).unwrap_or(2);
    if let Some(i) = seg_ui(
        ui,
        s,
        m,
        p,
        host,
        "slope",
        (232.0, 46.0, 150.0, 26.0),
        &SLOPE_LABELS,
        &SLOPE_TIPS,
        slope,
        &mut h.slope,
    ) {
        host.set("slope", Slope::ALL[i].db(), None);
    }
    if let Some(i) = seg_ui(
        ui,
        s,
        m,
        p,
        host,
        "listen",
        (446.0, 46.0, 204.0, 26.0),
        &LISTEN_LABELS,
        &LISTEN_TIPS,
        set.listen as usize,
        &mut h.listen,
    ) {
        host.set("listen", i as f32, None);
    }
    with_brush(ui.painter(), |b| {
        sans(11.0, p.dim, Weight::Regular).put(
            b,
            s,
            m,
            (388.0, 63.5),
            52.0,
            Align2::LEFT_CENTER,
            Src::Str("dB/oct"),
        );
    });
    key_menu(host, st, ui, s, m, p);
}

/// A menu field as the board draws it at board `r` with `text` (a well, its word, a
/// chevron): its response and, while open, where its list goes.
#[allow(clippy::too_many_arguments)]
fn menu_box(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &MultiplexInk,
    (x, y, w, h): (f32, f32, f32, f32),
    id: egui::Id,
    text: &str,
    name: &str,
    tip: &str,
) -> (Rect, egui::Response, Option<controls::Anchor>) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    let resp = ui.interact(r, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
    if resp.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(open_id, open));
    }
    let st = KitState::of(&resp, open);
    with_brush(ui.painter(), |b| {
        well(b, m, p, r);
        if st.hovered || open {
            b.rrect(r, 3.0 * k, Fill::Solid(with_alpha(p.ink, 0.05)));
        }
        sans(12.0, p.ink, Weight::Regular).put(
            b,
            s,
            m,
            (x + 10.0, y + h * 0.5 + 4.3),
            w - 34.0,
            Align2::LEFT_CENTER,
            Src::Str(text),
        );
        let (cx, cy) = (x + w - 13.0, y + h * 0.5);
        b.segment(
            m.p(cx - 4.5, cy - 2.0),
            m.p(cx, cy + 3.0),
            1.5 * k,
            p.dim,
            true,
        );
        b.segment(
            m.p(cx, cy + 3.0),
            m.p(cx + 4.5, cy - 2.0),
            1.5 * k,
            p.dim,
            true,
        );
        if st.focused {
            crate::kit::focus_ring(b, r, 3.0 * k, s);
        }
    });
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, tip, Caps::NONE);
    }
    let at = open.then(|| controls::Anchor {
        at: r.left_bottom(),
        field: r,
    });
    (r, resp, at)
}

/// Where the bands' key comes from: any strip of the desk (Cantus), or the plug-in's
/// sidechain input, switched on (another DAW routes it).
fn key_menu(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &MultiplexInk,
) {
    let rev = host.revision();
    if st.key.as_ref().is_none_or(|(r, _)| *r != rev) {
        st.key = Some((rev, host.key_source()));
    }
    let name = frame::tr("mb.key");
    let tip = frame::tr("mb.key_tip");
    let id = ui.id().with("mb-face-key");
    let r = (662.0, 46.0, 168.0, 26.0);
    let mut target = None;
    match st.key.as_ref().and_then(|(_, k)| k.as_ref()) {
        Some(KeySource::Strips {
            current,
            label,
            options,
        }) => {
            let current = *current;
            let value = if current.is_some() {
                label.as_str()
            } else {
                frame::tr("mb.key_off")
            };
            let (rect, _, at) = menu_box(ui, s, m, p, r, id, value, name, tip);
            st.face.hits.key_menu = rect;
            if let Some(at) = at {
                let mut items = vec![frame::radio(Src::Key("mb.key_off"), current.is_none())];
                items.extend(
                    options
                        .iter()
                        .map(|(sid, text)| frame::radio(Src::Str(text), current == Some(*sid))),
                );
                if let Some(i) = controls::list(ui, s, id, at, r.2.max(180.0), &items) {
                    target = Some(KeyTarget::Strip(if i == 0 {
                        None
                    } else {
                        options.get(i - 1).map(|o| o.0)
                    }));
                }
            }
        }
        Some(KeySource::Switch(on)) => {
            let on = *on;
            let value = frame::tr(if on {
                "export.sidechain.external"
            } else {
                "mb.key_off"
            });
            let (rect, _, at) = menu_box(ui, s, m, p, r, id, value, name, tip);
            st.face.hits.key_menu = rect;
            if let Some(at) = at {
                let items = [
                    frame::radio(Src::Key("mb.key_off"), !on),
                    frame::radio(Src::Key("export.sidechain.external"), on),
                ];
                if let Some(i) = controls::list(ui, s, id, at, r.2.max(180.0), &items) {
                    target = Some(KeyTarget::Switch(i == 1));
                }
            }
        }
        None => {}
    }
    if let Some(t) = target {
        host.set_key_source(t);
    }
}

/// What the pointer is on in the glass: a frequency, and a level (dBFS) or a gain (dB).
#[derive(Copy, Clone, Debug)]
pub(super) struct Hover {
    pub hz: f32,
    pub db: f32,
    pub level: bool,
}

impl std::fmt::Display for Hover {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.level {
            write!(f, "{} dBFS", Signed(self.db))
        } else {
            write!(f, "{} dB", Plus(self.db))
        }
    }
}

/// A meter's peak: `−7.3`, or `−∞` under the scale.
pub struct Peak(pub f32);

impl std::fmt::Display for Peak {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0 > -60.0 {
            write!(f, "{}", Signed(self.0))
        } else {
            f.write_str("\u{2212}\u{221e}")
        }
    }
}

/// The head's right end: what is under the pointer; else that the output is heard through
/// the split, or who listens to the key; else how many bands.
#[allow(clippy::too_many_arguments)]
fn head_words(
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &MultiplexInk,
    set: &Settings,
    lay: &Layout,
    tel: &[f32; 64],
    hover: Option<Hover>,
) {
    let keyed = set.bands.iter().filter(|b| b.used && b.key_ext).count();
    st.words.prepare(lay.n, keyed);
    let words = sans(11.5, p.dim, Weight::Regular);
    let at = (1024.0, 63.5);
    let w = 1024.0 - 842.0;
    with_brush(ui.painter(), |b| match hover {
        Some(h) => super::with_fmt(
            format_args!("{}  \u{b7}  {}  \u{b7}  {}", Hz(h.hz), super::Note(h.hz), h),
            |text| {
                sans(11.5, p.ink, Weight::Regular).put(
                    b,
                    s,
                    m,
                    at,
                    w,
                    Align2::RIGHT_CENTER,
                    Src::Str(text),
                );
            },
        ),
        None => {
            let split =
                tel[super::T_SPLIT] > 0.0 && set.mode == cantus_dsp::multiplex::Mode::Dynamic;
            if split {
                caps(11.0, p.ink, 0.06).put(
                    b,
                    s,
                    m,
                    at,
                    w,
                    Align2::RIGHT_CENTER,
                    Src::Key("mb.via_split"),
                );
            } else if let Some((_, text)) = st.words.keyed.as_ref().filter(|_| key_set(st)) {
                words.put(b, s, m, at, w, Align2::RIGHT_CENTER, Src::Str(text));
            } else {
                let count = st.words.count.as_ref().map_or("", |c| c.1.as_str());
                words.put(b, s, m, at, w, Align2::RIGHT_CENTER, Src::Str(count));
            }
        }
    });
    if hover.is_none() && ui.rect_contains_pointer(m.r(842.0, 50.0, 182.0, 18.0)) {
        let split = tel[super::T_SPLIT] > 0.0 && set.mode == cantus_dsp::multiplex::Mode::Dynamic;
        if split {
            hint::set_text(
                ui.ctx(),
                frame::tr("mb.via_split"),
                frame::tr("mb.via_split_tip"),
                Caps::NONE,
            );
        }
    }
}

/// The device's output beside the gain lane, and the in and out meters on the level
/// region's own scale (0 … −60 dBFS), their peaks over them, their names under them.
fn output(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &MultiplexInk,
) {
    let kn = Knob {
        key: "out",
        label: Src::Key("fx.mb.out"),
        cx: 989.0,
        top: 93.0,
        cy: 132.0,
        r: 25.0,
        sw: 3.4,
        cw: 68.0,
        bottom: 178.0,
        well: None,
        hero: false,
        col: deck_of(p, 0),
        value: foot::<64, 16, 68>,
    };
    st.face.hits.out = knob_ui(ui, s, m, p, host, &kn, &pill_plus, "mb.tip.out", false);
    let (y0, y1) = (super::glass::ylev(0.0), super::glass::ylev(-60.0));
    let k = m.k;
    let mut peaks = [0.0f32; 2];
    with_brush(ui.painter(), |b| {
        for (i, name) in ["mb.meter_in", "mb.meter_out"].into_iter().enumerate() {
            let cx = 972.0 + 34.0 * i as f32;
            let (l, r) = (st.meters[2 * i], st.meters[2 * i + 1]);
            let peak = l.max(r);
            peaks[i] = peak;
            caps(11.5, p.dim, 0.10).put(
                b,
                s,
                m,
                (cx, super::glass::GY1 + 21.0),
                34.0,
                Align2::CENTER_CENTER,
                Src::Key(name),
            );
            super::with_fmt(format_args!("{}", Peak(peak)), |t| {
                mono(11.5, p.ink).put(
                    b,
                    s,
                    m,
                    (cx, y0 - 8.0),
                    34.0,
                    Align2::CENTER_CENTER,
                    Src::Str(t),
                )
            });
            let frame_r = m.r(cx - 8.0, y0, 16.0, y1 - y0);
            b.rrect(frame_r, 2.0 * k, Fill::Solid(p.glass));
            b.rrect_stroke(frame_r, 2.0 * k, k, p.glass_edge);
            for (j, db) in [l, r].into_iter().enumerate() {
                let bx = cx - 7.0 + 10.0 * j as f32;
                b.rrect(
                    m.r(bx, y0 + 1.0, 5.0, y1 - y0 - 2.0),
                    k,
                    Fill::Solid(p.meter_track),
                );
                if db > -60.0 {
                    let ly = super::glass::ylev(db.min(0.0));
                    let t0 = ((ly - y0) / (y1 - y0)).clamp(0.0, 1.0);
                    let span = (1.0 - t0).max(1e-3);
                    let at = |t: f32| ((t - t0) / span).clamp(0.0, 1.0);
                    let top = if t0 < 0.12 {
                        mix(p.meter_hot, p.meter_warm, t0 / 0.12)
                    } else if t0 < 0.3 {
                        mix(p.meter_warm, p.meter_cool, (t0 - 0.12) / 0.18)
                    } else {
                        p.meter_cool
                    };
                    let stops = [
                        (0.0, top),
                        (at(0.12), if t0 < 0.12 { p.meter_warm } else { top }),
                        (at(0.3), if t0 < 0.3 { p.meter_cool } else { top }),
                        (1.0, p.meter_cool),
                    ];
                    b.rrect(m.r(bx, ly, 5.0, y1 - 1.0 - ly), k, Fill::Stops(&stops));
                }
            }
        }
    });
    st.face.now.peaks = peaks;
}

// ---- the band's card -------------------------------------------------------------------

/// ABOVE's three: Threshold and Ratio the heroes, its Range beside them.
fn above(b: usize, col: Color32) -> [Knob; 3] {
    let hero = |field: &str, label: &'static str, cx: f32| Knob {
        key: key(b, field),
        label: Src::Key(label),
        cx,
        top: 434.0,
        cy: 492.0,
        r: 43.0,
        sw: 4.0,
        cw: 100.0,
        bottom: 568.0,
        well: Some(86.0),
        hero: true,
        col,
        value: foot::<86, 22, 100>,
    };
    [
        hero("thr", "fx.mb.thr", 442.0),
        hero("ratio", "fx.mb.ratio", 542.0),
        Knob {
            key: key(b, "range"),
            label: Src::Key("fx.mb.range"),
            cx: 626.0,
            top: 434.0,
            cy: 492.0,
            r: 25.0,
            sw: 3.4,
            cw: 78.0,
            bottom: 568.0,
            well: Some(66.0),
            hero: false,
            col,
            value: foot::<66, 22, 78>,
        },
    ]
}

/// The calm rows' column `i` (0 … 4) at its name's baseline `top`.
fn small(b: usize, field: &str, label: &'static str, i: usize, top: f32, col: Color32) -> Knob {
    let cw = (CARD.0 + CARD.2 - 12.0 - 681.0) / 5.0;
    Knob {
        key: key(b, field),
        label: Src::Key(label),
        cx: 681.0 + cw * (i as f32 + 0.5),
        top,
        // The ring 4 points under the board's (r51, Modulus's second pass): its default's
        // notch 3.8 points under the name (0.33 em), not touching it («ticked»).
        cy: top + 36.0,
        r: 25.0,
        sw: 3.4,
        cw: 66.0,
        bottom: top + 77.0,
        well: None,
        hero: false,
        col,
        value: foot::<60, 16, 66>,
    }
}

/// The band picked, in one engraved card: who it is and where it listens, its transfer,
/// ABOVE, then BELOW, KEY and RESPONSE.
#[allow(clippy::too_many_arguments)]
fn band_card(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &MultiplexInk,
    set: &Settings,
    lay: &Layout,
    tel: &[f32; 64],
) {
    let (x, y, w, h) = CARD;
    let Some(b) = st.selected.filter(|b| set.bands[*b].used) else {
        st.face.now.band = None;
        // The same card, empty, so the window does not jump when the first band comes.
        with_brush(ui.painter(), |bb| {
            sans(12.0, p.dim, Weight::Regular).put(
                bb,
                s,
                m,
                (x + w * 0.5, y + h * 0.5),
                w - 40.0,
                Align2::CENTER_CENTER,
                Src::Key("mb.hint"),
            );
        });
        return;
    };
    st.face.now.band = Some(b);
    let band = set.bands[b];
    let col = deck_of(p, b);
    let ix = x + 12.0;
    let iw = 168.0;
    // The band's on switch before its name, its colour's rule after it.
    let on_r = m.r(ix - 2.0, y + 10.0, 108.0, 22.0);
    let resp = ui.interact(on_r, ui.id().with(("mb-face-on", b)), Sense::click());
    let on_name = host
        .spec()
        .param(key(b, "on"))
        .map_or("", |i| frame::tr(i.label_key));
    resp.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, band.on, on_name)
    });
    st.face.hits.on = on_r;
    let title = st.words.band.get(b).map_or("", String::as_str);
    with_brush(ui.painter(), |bb| {
        toggle(bb, m, p, (ix, y + 20.0), band.on, col, 24.0, 13.0);
        let words = caps(13.0, p.label, 0.12);
        let tw = text_w(bb, s, m, &words, Src::Str(title));
        words.put(
            bb,
            s,
            m,
            (ix + 32.0, y + 25.0),
            iw - 32.0,
            Align2::LEFT_CENTER,
            Src::Str(title),
        );
        let rx = ix + 32.0 + tw + 10.0;
        if rx < ix + iw {
            bb.hline(
                m.p(rx, 0.0).x,
                m.p(ix + iw, 0.0).x,
                m.p(0.0, y + 20.0).y,
                m.k,
                with_alpha(col, 0.7),
            );
        }
        if resp.has_focus() {
            crate::kit::focus_ring(bb, on_r, 4.0 * m.k, s);
        }
        // Its span: where its editor is (the chips under the glass are where it is dragged).
        let (lo, hi) = lay.edges(b).unwrap_or((None, None));
        super::with_fmt(
            format_args!(
                "{} \u{2013} {}",
                Hz(lo.unwrap_or(super::LO_HZ)),
                Hz(hi.unwrap_or(super::HI_HZ))
            ),
            |t| {
                mono_words(
                    bb,
                    s,
                    m,
                    (ix, y + 50.0),
                    egui::Align::Min,
                    t,
                    11.5,
                    p.dim,
                    false,
                );
            },
        );
        // The rules: what is right of each is not the group's before.
        for rx in [ix + iw + 10.0, 671.0] {
            bb.vline(
                m.p(rx, 0.0).x,
                m.p(0.0, y + 12.0).y,
                m.p(0.0, y + h - 12.0).y,
                m.k,
                with_alpha(p.rule, 0.7),
            );
        }
    });
    if resp.hovered() {
        hint::set_text(ui.ctx(), on_name, frame::tr("mb.on_tip"), Caps::NONE);
    }
    let learnt = controls::stepped_offer(ui, s, host, key(b, "on"), on_name, &resp);
    if resp.clicked() && !learnt {
        flip(host, b, "on", band.on);
    }

    // Solo and mute, where it sits in the image, what its detector hears, its free key.
    let solo_w = with_brush(ui.painter(), |bb| {
        let mut words = caps(11.5, p.seg_ink, 0.04);
        words.face = Some((Weight::SemiBold, false));
        31.0 + text_w(bb, s, m, &words, Src::Key("fx.mb.solo")) + 7.0
    })
    .clamp(56.0, 80.0);
    st.face.hits.solo = pill_ui(
        ui,
        s,
        m,
        p,
        host,
        (b, "solo"),
        (ix, y + 62.0, solo_w, 24.0),
        Src::Key("face.multiplex.solo"),
        band.solo,
        col,
        "mb.solo_tip",
    );
    st.face.hits.mute = pill_ui(
        ui,
        s,
        m,
        p,
        host,
        (b, "mute"),
        (ix + solo_w + 4.0, y + 62.0, iw - solo_w - 4.0, 24.0),
        Src::Key("face.multiplex.mute"),
        band.mute,
        col,
        "mb.mute_tip",
    );
    let place = band.placement.index();
    if let Some(i) = seg_ui(
        ui,
        s,
        m,
        p,
        host,
        key(b, "place"),
        (ix, y + 96.0, iw, 24.0),
        &PLACE_LABELS,
        &PLACE_TIPS,
        place,
        &mut st.face.hits.place,
    ) {
        host.set(key(b, "place"), i as f32, None);
    }
    const KEYED: [Src<'static>; 2] = [Src::Key("mb.key_own"), Src::Key("mb.key_ext.short")];
    let _ = KEY_LABELS;
    if let Some(i) = seg_ui(
        ui,
        s,
        m,
        p,
        host,
        key(b, "key"),
        (ix, y + 130.0, iw, 24.0),
        &KEYED,
        &KEY_TIPS,
        band.key_ext as usize,
        &mut st.face.hits.keyed,
    ) {
        if i == 1 && !key_set(st) {
            host.status(crate::i18n::t("mb.key_hint"));
        } else {
            host.set(key(b, "key"), i as f32, None);
        }
    }
    st.face.hits.free = pill_ui(
        ui,
        s,
        m,
        p,
        host,
        (b, "key_free"),
        (ix, y + 164.0, iw, 24.0),
        Src::Key("fx.mb.key_free.short"),
        band.key_free,
        group_of(p, 3),
        "mb.key_free_tip",
    );
    // Remove band.
    let rm = m.r(ix, y + h - 34.0, iw, 24.0);
    let rresp = ui.interact(rm, ui.id().with(("mb-face-remove", b)), Sense::click());
    rresp.widget_info(|| {
        egui::WidgetInfo::labeled(egui::WidgetType::Button, true, frame::tr("mb.remove_band"))
    });
    st.face.hits.remove = rm;
    with_brush(ui.painter(), |bb| {
        let k = m.k;
        let lift = if rresp.hovered() { 0.14 } else { 0.08 };
        bb.rrect(rm, 4.0 * k, Fill::V(mix(p.seg, p.white, lift), p.seg));
        bb.rrect_stroke(rm, 4.0 * k, 0.8 * k, p.card_edge);
        sans(11.5, p.seg_ink, Weight::SemiBold).put(
            bb,
            s,
            m,
            (ix + iw * 0.5, y + h - 34.0 + 16.0),
            iw - 8.0,
            Align2::CENTER_CENTER,
            Src::Key("mb.remove_band"),
        );
        if rresp.has_focus() {
            crate::kit::focus_ring(bb, rm, 4.0 * k, s);
        }
    });
    if rresp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("mb.remove_band"),
            frame::tr("face.multiplex.remove_tip"),
            Caps::NONE,
        );
    }
    if rresp.clicked() {
        remove_band(host, st, b);
        return;
    }

    // The transfer, ABOVE, then BELOW and KEY, then RESPONSE.
    super::glass::transfer(host, st, ui, s, m, p, b, &band, tel);
    let tips = |f: &str| super::tip_of(f);
    let ga = group_of(p, 0);
    with_brush(ui.painter(), |bb| {
        group(
            bb,
            s,
            m,
            p,
            (396.0, y + 24.0, 265.0),
            Src::Key("fx.group.above"),
            ga,
        );
        let cw = (x + w - 12.0 - 681.0) / 5.0;
        group(
            bb,
            s,
            m,
            p,
            (681.0, y + 24.0, cw * 3.0 - 10.0),
            Src::Key("fx.group.below"),
            group_of(p, 1),
        );
        let key_col = if band.key_free {
            group_of(p, 3)
        } else {
            with_alpha(group_of(p, 3), 0.55)
        };
        group(
            bb,
            s,
            m,
            p,
            (681.0 + cw * 3.0, y + 24.0, cw * 2.0),
            Src::Key("fx.group.key"),
            key_col,
        );
        group(
            bb,
            s,
            m,
            p,
            (681.0, y + 138.0, x + w - 12.0 - 681.0),
            Src::Key("fx.group.response"),
            group_of(p, 2),
        );
    });
    let pills: [controls::Pill<'_>; 3] = [&pill_db, &pill_ratio, &pill_plus];
    for (i, kn) in above(b, ga).iter().enumerate() {
        st.face.hits.cells[i] =
            knob_ui(ui, s, m, p, host, kn, pills[i], tips(CELL_FIELDS[i]), false);
    }
    let gb = group_of(p, 1);
    let gk = group_of(p, 3);
    let gr = group_of(p, 2);
    let rows: [(Knob, controls::Pill<'_>, bool); 10] = [
        (
            small(b, "thr_lo", "fx.mb.thr", 0, 416.0, gb),
            &pill_db,
            false,
        ),
        (
            small(b, "ratio_lo", "fx.mb.ratio", 1, 416.0, gb),
            &pill_ratio,
            false,
        ),
        (
            small(b, "range_lo", "fx.mb.range", 2, 416.0, gb),
            &pill_plus,
            false,
        ),
        (
            small(b, "key_lo", "fx.group.from", 3, 416.0, gk),
            &pill_hz,
            !band.key_free,
        ),
        (
            small(b, "key_hi", "fx.group.to", 4, 416.0, gk),
            &pill_hz,
            !band.key_free,
        ),
        (
            small(b, "knee", "fx.mb.knee", 0, 527.0, gr),
            &pill_width,
            false,
        ),
        (small(b, "att", "fx.mb.att", 1, 527.0, gr), &pill_ms, false),
        (small(b, "rel", "fx.mb.rel", 2, 527.0, gr), &pill_ms, false),
        (small(b, "la", "fx.mb.la", 3, 527.0, gr), &pill_la, false),
        (
            small(b, "gain", "fx.mb.gain", 4, 527.0, gr),
            &pill_plus,
            false,
        ),
    ];
    for (i, (kn, pill, off)) in rows.iter().enumerate() {
        let f = CELL_FIELDS[i + 3];
        st.face.hits.cells[i + 3] = knob_ui(ui, s, m, p, host, kn, *pill, tips(f), *off);
    }
    let _ = tel;
}
