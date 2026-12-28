//! Comprimo as **paper and needle** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces4/comprimo-A.png`, «Papel y aguja», with its Paper and Night rooms): a
//! 70s FET rack in three units of black anodised metal between two rack ears.
//!
//! - **The chart recorder** on top: one strip of cream chart paper where the level history
//!   runs into the transfer curve on the same dB scale — the output at the history's edge
//!   meets the curve at its height, the threshold one dashed line across both — and the IN /
//!   GR / OUT bars on that scale; the history's own keys and what you hear on its head row
//!   (`paper_chart.rs`).
//! - **The FET face**: Threshold the hero with Ratio, Knee, Range and the oversampling; the
//!   backlit amber VU reading the reduction with its ten seconds in words; Time beside its own
//!   paper, the response to a burst, with Attack, Release, Hold, Lookahead, the auto release
//!   and the note snap.
//! - **The third unit**: the nine styles as push keys and the engine's five knobs under its
//!   lever; the Key (where it listens, its level, high-pass and link, its EQ on a small paper
//!   with the selected band's numbers); the Output with the auto gain and the loudness
//!   (`paper_deck.rs`).
//!
//! Every ink is the board's (`skin::boards_comprimo`'s three rooms); every number is the
//! unit's — its parameters, the telemetry and the meter the classic face read. Silent, it
//! holds and asks for no frame once its meters have fallen (ADR 0106).

use super::*;
use crate::kit::board as part;
use crate::kit::brush::Baked;
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::{ComprimoInk, ComprimoPal, COMPRIMO_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::{Brush, Fill, State as KitState};
use crate::views::fx::board::{self as bd, Map, Words};
use egui::Color32;

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1260.0, 780.0);
/// The three rack units (x, y, w, h on the board).
pub const UNIT1: (f32, f32, f32, f32) = (28.0, 46.0, 1204.0, 252.0);
pub const UNIT2: (f32, f32, f32, f32) = (28.0, 304.0, 1204.0, 212.0);
pub const UNIT3: (f32, f32, f32, f32) = (28.0, 522.0, 1204.0, 230.0);
/// The body under the frame's header and over its footer.
const TOP: f32 = 38.0;
const BOT: f32 = 756.0;

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    pub speed: [Rect; 3],
    pub bars: Rect,
    pub freeze: Rect,
    pub scale: Rect,
    pub hear: [Rect; 5],
    /// The history's paper and the transfer's square.
    pub history: Rect,
    pub transfer: Rect,
    pub meters: Rect,
    pub thr: Rect,
    pub ratio: Rect,
    pub knee: Rect,
    pub range: Rect,
    pub os: [Rect; 3],
    pub vu: Rect,
    pub burst: Rect,
    pub att: Rect,
    pub rel: Rect,
    pub hold: Rect,
    pub look: Rect,
    pub auto_rel: Rect,
    pub note: Rect,
    pub styles: [Rect; 9],
    pub engine: Rect,
    pub back: Rect,
    pub engine_knobs: [Rect; 5],
    pub key_from: Rect,
    pub key_eq: Rect,
    pub key_knobs: [Rect; 3],
    pub key_paper: Rect,
    pub band_menu: Rect,
    pub band_prev: Rect,
    pub band_next: Rect,
    pub shape: Rect,
    pub band_wells: [Rect; 3],
    pub band_on: Rect,
    pub out_knobs: [Rect; 5],
    pub auto_gain: Rect,
    pub reset_i: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            speed: [n; 3],
            bars: n,
            freeze: n,
            scale: n,
            hear: [n; 5],
            history: n,
            transfer: n,
            meters: n,
            thr: n,
            ratio: n,
            knee: n,
            range: n,
            os: [n; 3],
            vu: n,
            burst: n,
            att: n,
            rel: n,
            hold: n,
            look: n,
            auto_rel: n,
            note: n,
            styles: [n; 9],
            engine: n,
            back: n,
            engine_knobs: [n; 5],
            key_from: n,
            key_eq: n,
            key_knobs: [n; 3],
            key_paper: n,
            band_menu: n,
            band_prev: n,
            band_next: n,
            shape: n,
            band_wells: [n; 3],
            band_on: n,
            out_knobs: [n; 5],
            auto_gain: n,
            reset_i: n,
        }
    }
}

/// What the face remembers between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    /// When sound last came through (the UI clock), for the rest (ADR 0106).
    heard_at: Option<f64>,
    /// The anodised face, the ears and the plates as drawn, and what they were drawn for.
    baked: Baked,
    baked_for: Option<(Rect, ComprimoInk)>,
    /// Words with numbers, written here (no allocation once grown).
    pub(super) buf: String,
    /// The curve's line («4.0:1 · knee 9.0 dB») per ratio, knee and language.
    pub(super) curve: Cached<(u32, u32, Locale)>,
    /// The VU's two lines per what they say and the language.
    pub(super) gr_line: Cached<([i32; 3], Locale)>,
    pub(super) crest_line: Cached<([i32; 2], Locale)>,
    /// Auto gain's reading per what it says and the language.
    pub(super) measured: Cached<(i32, i32, Locale)>,
}

/// How long the face keeps drawing after the last sound, s (the needle settles in it).
const TAIL_S: f64 = 0.5;

impl Face {
    /// Whether the face still moves: sound lately, the meters' held peaks still falling,
    /// the needle still swinging, something dragged.
    pub fn live(&self, st: &CompEditor, now: f64) -> bool {
        let sound = self.heard_at.is_some_and(|t| now - t < TAIL_S && now >= t);
        let falling = st.hold[0] > -119.9 || st.hold[1] > 0.01 || st.hold[2] > -119.9;
        sound
            || falling
            || st.needle.busy(st.live.gr, now)
            || st.drag.is_some()
            || st.key_drag.is_some()
    }
}

// ---- words -----------------------------------------------------------------------------

/// Words in the board's sans at `size` and `weight`.
pub(super) fn sans(size: f32, color: Color32, weight: Weight) -> Words {
    Words::new(size, color).weight(weight)
}

/// The skin's wide capitals: `track` of the size apart.
pub(super) fn caps(size: f32, color: Color32, track: f32, weight: Weight) -> Words {
    Words::new(size, color).weight(weight).caps(size * track)
}

/// The boards' mono at 500 (a value in a well, a reading on the paper).
pub(super) fn mono(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_strong()
}

/// The boards' mono at 600 (IBM Plex Mono SemiBold): the threshold's reading, the bars
/// under the history, the key EQ's band number.
pub(super) fn mono_semi(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_semibold()
}

/// A reading printed on the paper in the mono, its unit set as its number is («−26.0 dB»,
/// «1000 ms», where a readout sets its unit smaller): the two in `words`, a space apart,
/// on the baseline `(x, y)` (board) by `align`.
#[allow(clippy::too_many_arguments)]
pub(super) fn mono_reading(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    words: &Words,
    (num, unit): (&str, &str),
    (x, y): (f32, f32),
    align: Align2,
) {
    let nw = text_w(b, s, m, words, Src::Str(num));
    let uw = if unit.is_empty() {
        0.0
    } else {
        text_w(b, s, m, words, Src::Str(unit))
    };
    let gap = if unit.is_empty() {
        0.0
    } else {
        words.size * 0.6
    };
    let total = nw + gap + uw;
    let left = match align.x() {
        egui::Align::Min => x,
        egui::Align::Center => x - total * 0.5,
        egui::Align::Max => x - total,
    };
    words.put(
        b,
        s,
        m,
        (left, y),
        nw + 4.0,
        Align2::LEFT_CENTER,
        Src::Str(num),
    );
    if !unit.is_empty() {
        words.put(
            b,
            s,
            m,
            (left + nw + gap, y),
            uw + 4.0,
            Align2::LEFT_CENTER,
            Src::Str(unit),
        );
    }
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

/// A label key, or its `.short` form when the whole word is wider than `avail` (board
/// points) in `words` (the locale's short forms: «Antic.», «P. alto»).
pub(super) fn fit_key<'a>(
    b: &Brush,
    s: &Style,
    m: &Map,
    words: &Words,
    key: &'a str,
    short: &'a str,
    avail: f32,
) -> &'a str {
    if short.is_empty() || text_w(b, s, m, words, Src::Key(key)) <= avail {
        return key;
    }
    if crate::i18n::has(crate::i18n::locale(), short) {
        short
    } else {
        key
    }
}

/// A number with a true minus and `d` decimals (a value that rounds to zero has no sign).
pub struct Signed(pub f32, pub usize);

impl std::fmt::Display for Signed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let half = [0.5f32, 0.05, 0.005][self.1.min(2)];
        let v = if self.0.abs() < half { 0.0 } else { self.0 };
        if v < 0.0 {
            write!(f, "\u{2212}{:.*}", self.1, -v)
        } else {
            write!(f, "{:.*}", self.1, v)
        }
    }
}

/// A gain with its sign either way, as the board prints it: `+0.0`, `+4.0`, `−6.0`.
pub struct Plus(pub f32);

impl std::fmt::Display for Plus {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        if self.0 > -0.05 {
            write!(f, "+{:.1}", self.0.max(0.0))
        } else {
            write!(f, "{}", Signed(self.0, 1))
        }
    }
}

/// A readout split into its number and its unit: «−26.0 dB» → «−26.0», «dB»; a ratio
/// «4.0:1» → «4.0», «:1».
pub(super) fn split(text: &str) -> (&str, &str) {
    if let Some(n) = text.strip_suffix(":1") {
        return (n.trim_end(), ":1");
    }
    bd::split(text)
}

// ---- painters --------------------------------------------------------------------------

/// The room's palette: the theme as installed (the frame hands its body the skin's own
/// ground, which mixes Night only part of the way).
pub(super) fn ink() -> ComprimoInk {
    ComprimoPal::pick(&COMPRIMO_ROOMS, &crate::kit::tokens::current())
}

/// A disc round `c`, radius `r`, each vertex coloured by `at` (a radial laid as geometry).
pub(super) fn shaded_disc(b: &mut Brush, c: Pos2, r: f32, at: impl Fn(Pos2) -> Color32) {
    const N: usize = 36;
    let cc = at(c);
    let mut prev = part::at(c, r, 0.0);
    for i in 1..=N {
        let q = part::at(c, r, std::f32::consts::TAU * i as f32 / N as f32);
        b.shaded_tri([c, prev, q], [cc, at(prev), at(q)]);
        prev = q;
    }
}

/// One rack unit: a plate a shade off the face, its shadow, a lit top edge, four screws.
fn plate(b: &mut Brush, m: &Map, p: &ComprimoInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 2.0, w, h),
        5.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    let r = m.r(x, y, w, h);
    b.rrect(
        r,
        5.0 * k,
        Fill::V(mix(p.plate, p.white, 0.05), mix(p.plate, p.black, 0.08)),
    );
    b.rrect_stroke(r, 5.0 * k, k, p.edge);
    b.hline(
        m.p(x + 5.0, 0.0).x,
        m.p(x + w - 5.0, 0.0).x,
        m.p(0.0, y + 1.0).y,
        0.8 * k,
        with_alpha(p.white, if p.light { 0.6 } else { 0.10 }),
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

/// The anodised face between the rack ears, the three units, the rules between their
/// sections: what changes only with the window and the room.
fn case(b: &mut Brush, m: &Map, p: &ComprimoInk) {
    let k = m.k;
    let (w, _) = WINDOW;
    b.rect(
        b.snap_rect(m.r(0.0, TOP, w, BOT - TOP)),
        Fill::V(p.face0, p.face1),
    );
    for x in [0.0, w - 20.0] {
        let r = m.r(x, TOP, 20.0, BOT - TOP);
        // Lit from the left: the gradient runs across the ear.
        for i in 0..10 {
            let f = i as f32 / 10.0;
            let strip = Rect::from_min_max(
                pos2(r.left() + r.width() * f, r.top()),
                pos2(r.left() + r.width() * (f + 0.1), r.bottom()),
            );
            b.rect(strip, Fill::Solid(mix(p.ear0, p.ear1, f + 0.05)));
        }
        let edge = if x == 0.0 { x + 19.5 } else { x + 0.5 };
        b.vline(
            m.p(edge, 0.0).x,
            r.top(),
            r.bottom(),
            k,
            with_alpha(p.black, 0.5),
        );
        for yy in [TOP + 40.0, BOT - 40.0] {
            let slot = m.r(x + 5.0, yy - 10.0, 10.0, 20.0);
            b.rrect(slot, 5.0 * k, Fill::Solid(p.slot));
            b.rrect_stroke(slot, 5.0 * k, 0.6 * k, p.black);
        }
    }
    for u in [UNIT1, UNIT2, UNIT3] {
        plate(b, m, p, u);
    }
    // The rules between the sections of the two lower units.
    for (x, y0, y1) in [
        (368.0, 318.0, 502.0),
        (692.0, 318.0, 502.0),
        (520.0, 536.0, 738.0),
        (884.0, 536.0, 738.0),
    ] {
        b.vline(m.p(x, 0.0).x, m.p(0.0, y0).y, m.p(0.0, y1).y, k, p.rule);
    }
}

/// A section's name in wide capitals with an amber tab before it and a printed rule after
/// it to `end` (board x; none at 0).
#[allow(clippy::too_many_arguments)]
pub(super) fn title(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    (x, y): (f32, f32),
    key: &'static str,
    end: f32,
) {
    let k = m.k;
    b.rrect(m.r(x, y - 10.0, 3.0, 12.0), k, Fill::Solid(p.acc));
    let words = caps(12.0, p.label, 0.12, Weight::SemiBold);
    words.put(
        b,
        s,
        m,
        (x + 9.0, y),
        260.0,
        Align2::LEFT_CENTER,
        Src::Key(key),
    );
    if end > 0.0 {
        let x0 = x + 9.0 + text_w(b, s, m, &words, Src::Key(key)) + 10.0;
        if x0 < end {
            b.hline(
                m.p(x0, 0.0).x,
                m.p(end, 0.0).x,
                m.p(0.0, y - 4.0).y,
                k,
                p.rule,
            );
        }
    }
}

/// A sunken well at screen `r`.
pub(super) fn well(b: &mut Brush, m: &Map, p: &ComprimoInk, r: Rect) {
    part::well(b, r, 3.0 * m.k, p.well, p.well_edge, p.white, m.k);
}

/// A value and its unit set apart, centred in the screen rect `r`: the number in the mono
/// at `size`, the unit at 11 in the dim ink, 3 points after it.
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
    let (num, unit) = split(text);
    let mut value = mono(size, ink);
    if unit.is_empty() && !num.chars().any(|c| c.is_ascii_digit()) {
        // A word («Off», «Peak», Spanish «Apagado»): the mono while it fits, else the sans,
        // a half point smaller if need be (never under 11).
        let room = r.width() / m.k - 6.0;
        for w in [
            sans(size, ink, Weight::SemiBold),
            sans(size - 1.0, ink, Weight::SemiBold),
            sans(11.0, ink, Weight::Regular),
        ] {
            if text_w(b, s, m, &value, Src::Str(num)) <= room {
                break;
            }
            value = w;
        }
    }
    let units = sans(11.0, dim, Weight::Regular);
    let uw = if unit.is_empty() {
        0.0
    } else {
        text_w(b, s, m, &units, Src::Str(unit)) * m.k + 3.0 * m.k
    };
    // A number with its unit kept inside its well: half a point smaller at a time, never
    // under 11 (a narrow well's «1.20 Q»).
    while !unit.is_empty()
        && value.size > 11.0
        && text_w(b, s, m, &value, Src::Str(num)) * m.k + uw > r.width() - 4.0 * m.k
    {
        value.size -= 0.5;
    }
    let vw = text_w(b, s, m, &value, Src::Str(num)) * m.k;
    let x0 = r.center().x - (vw + uw) * 0.5;
    let band = |x: f32, w: f32| Rect::from_min_max(pos2(x, r.top()), pos2(x + w + m.k, r.bottom()));
    value.put_in(b, s, m.tk, band(x0, vw), egui::Align::Min, Src::Str(num));
    if !unit.is_empty() {
        let lift = (value.size * 0.36 - 11.0 * 0.36) * m.k;
        let ur = band(x0 + vw + 3.0 * m.k, uw).translate(vec2(0.0, lift));
        units.put_in(b, s, m.tk, ur, egui::Align::Min, Src::Str(unit));
    }
}

/// A small bat lever drawn on a key, its nut at board `(x, cy + 2)`: tipped up when on.
pub(super) fn lever(b: &mut Brush, m: &Map, p: &ComprimoInk, (x, cy): (f32, f32), on: bool) {
    let k = m.k;
    let nut = m.p(x, cy + 2.0);
    b.circle(nut, 3.2 * k, Fill::Solid(p.nut));
    b.circle_stroke(nut, 3.2 * k, 0.5 * k, p.black);
    let tip = if on {
        m.p(x + 3.0, cy - 6.0)
    } else {
        m.p(x - 3.0, cy + 8.0)
    };
    b.segment(nut, tip, 2.6 * k, p.bat, true);
    b.circle(tip, 2.0 * k, Fill::Solid(p.bat));
}

/// The pilot jewel of a push key at screen `c`: lit amber with its glow, or a dark lamp.
fn jewel(b: &mut Brush, m: &Map, p: &ComprimoInk, c: Pos2, on: bool) {
    let k = m.k;
    if on {
        let night = (p.glow / 2.2).clamp(0.0, 1.0);
        let r = (6.0 + 4.0 * night) * k;
        b.radial(
            Rect::from_center_size(c, vec2(2.0 * r + 2.0, 2.0 * r + 2.0)),
            c,
            vec2(r, r),
            &[
                (0.0, with_alpha(p.jewel, 0.5 + 0.2 * night)),
                (1.0, with_alpha(p.jewel, 0.0)),
            ],
            8,
        );
        let (hi, mid, lo) = (p.jewel_hi, p.jewel, p.jewel_lo);
        shaded_disc(b, c, 3.0 * k, |q| {
            let t = (q.distance(c) / (3.0 * k)).clamp(0.0, 1.0);
            if t < 0.5 {
                mix(hi, mid, t * 2.0)
            } else {
                mix(mid, lo, (t - 0.5) * 2.0)
            }
        });
    } else {
        b.circle(c, 3.0 * k, Fill::Solid(p.led_off));
        b.circle_stroke(c, 3.0 * k, 0.5 * k, p.black);
    }
}

/// The ground of a key at screen `r`: lit (the amber edge) or a key of the plate.
#[allow(clippy::too_many_arguments)]
fn key_ground(b: &mut Brush, s: &Style, m: &Map, p: &ComprimoInk, r: Rect, on: bool, st: KitState) {
    let k = m.k;
    let lift = if st.hovered && !on { 0.05 } else { 0.0 };
    let fill = if on {
        Fill::V(mix(p.key_on, p.white, 0.10), p.key_on)
    } else {
        Fill::V(
            mix(p.key, p.white, 0.08 + lift),
            mix(p.key, p.black, 0.18 - lift),
        )
    };
    b.rrect(r, 3.0 * k, fill);
    if on {
        b.rrect_stroke(r, 3.0 * k, k, p.acc);
    } else {
        b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.edge);
    }
    if st.focused {
        crate::kit::focus_ring(b, r, 3.0 * k, s);
    }
}

/// How a push key reads: its word, lit or not, a pilot jewel, an edited mark.
#[derive(Copy, Clone)]
pub(super) struct KeyLook<'a> {
    pub word: Src<'a>,
    pub on: bool,
    pub size: f32,
    pub lamp: bool,
    /// The kit's mark of an edited preset: the word in italic, a gold dot after it.
    pub edited: bool,
    /// The word's short form, for a language whose word is wider than the key.
    pub short: &'static str,
}

/// A push key of the rack's interlocking banks at board `(x, y, w, h)`.
pub(super) fn push_key(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    (x, y, w, h): (f32, f32, f32, f32),
    l: &KeyLook<'_>,
    st: KitState,
) {
    let r = m.r(x, y, w, h);
    key_ground(b, s, m, p, r, l.on, st);
    let mut tx = x + w * 0.5;
    if l.lamp {
        jewel(b, m, p, m.p(x + 10.0, y + h * 0.5), l.on);
        tx = x + 10.0 + (w - 10.0) * 0.5;
    }
    let base = y + h * 0.5 + l.size * 0.36;
    let ink = if l.on { p.ink } else { p.label };
    let weight = if l.on {
        Weight::SemiBold
    } else {
        Weight::Regular
    };
    if l.edited {
        // The board's semi-bold italic (IBM Plex Sans SemiBold Italic), the gold dot after it.
        let words = sans(l.size, ink, Weight::SemiBoldItalic);
        let lw = text_w(b, s, m, &words, l.word).min(w - 30.0);
        words.put(
            b,
            s,
            m,
            (tx - 4.0, base),
            w - 26.0,
            Align2::CENTER_CENTER,
            l.word,
        );
        b.circle(
            m.p(tx - 4.0 + lw * 0.5 + 5.5, base - l.size * 0.32),
            2.4 * m.k,
            Fill::Solid(p.jewel),
        );
    } else {
        let words = sans(l.size, ink, weight);
        let room = w - if l.lamp { 18.0 } else { 3.0 };
        let word = match l.word {
            Src::Key(key) if !l.short.is_empty() => {
                Src::Key(fit_key(b, s, m, &words, key, l.short, room))
            }
            other => other,
        };
        words.put(b, s, m, (tx, base), room, Align2::CENTER_CENTER, word);
    }
}

/// An on/off key with its bat lever drawn on it at board `(x, y, w, h)`; the word lit amber
/// when on.
#[allow(clippy::too_many_arguments)]
pub(super) fn toggle_key(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    (x, y, w, h): (f32, f32, f32, f32),
    (word, short, on): (Src<'_>, &'static str, bool),
    st: KitState,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    let lift = if st.hovered && !st.disabled {
        0.05
    } else {
        0.0
    };
    b.rrect(
        r,
        3.0 * k,
        Fill::V(
            mix(p.key, p.white, 0.08 + lift),
            mix(p.key, p.black, 0.18 - lift),
        ),
    );
    b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.edge);
    lever(b, m, p, (x + 12.0, y + h * 0.5 - 1.0), on);
    let (ink, weight) = if on {
        (p.acc_t, Weight::SemiBold)
    } else {
        (p.label, Weight::Regular)
    };
    let ink = if st.disabled {
        with_alpha(ink, 0.45)
    } else {
        ink
    };
    let size = 11.0;
    let words = caps(size, ink, 0.06, weight);
    let word = match word {
        Src::Key(key) if !short.is_empty() => {
            Src::Key(fit_key(b, s, m, &words, key, short, w - 30.0))
        }
        other => other,
    };
    words.put(
        b,
        s,
        m,
        (x + 24.0, y + h * 0.5 + size * 0.36),
        w - 28.0,
        Align2::LEFT_CENTER,
        word,
    );
    if st.focused {
        crate::kit::focus_ring(b, r, 3.0 * k, s);
    }
}

/// A menu field at board `(x, y, w, h)`: a well, its word, a chevron.
#[allow(clippy::too_many_arguments)]
pub(super) fn menu_face(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    (x, y, w, h): (f32, f32, f32, f32),
    text: Src<'_>,
    size: f32,
    st: KitState,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    well(b, m, p, r);
    if st.hovered || st.lit {
        b.rrect(r, 3.0 * k, Fill::Solid(with_alpha(p.ink, 0.05)));
    }
    sans(size, p.ink, Weight::Regular).put(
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

/// A small plate of the paper under words printed over its traces and grid (screen `r`).
pub(super) fn paper_plate(b: &mut Brush, m: &Map, p: &ComprimoInk, r: Rect) {
    b.rrect(r, 2.0 * m.k, Fill::Solid(with_alpha(p.paper, 0.94)));
}

/// Cream chart paper at screen `r`: its shadow, a faint top light, the paper itself.
pub(super) fn paper(b: &mut Brush, m: &Map, p: &ComprimoInk, r: Rect) {
    let k = m.k;
    b.rrect(r.expand(k), 4.0 * k, Fill::Solid(with_alpha(p.black, 0.5)));
    b.rrect(r, 3.0 * k, Fill::V(mix(p.paper, p.white, 0.25), p.paper));
}

/// How a skirted knob is drawn: its marks round it (positions 0…1, the long ones named),
/// its arc's colour, the hero's wider arc and its index carried across the cap.
#[derive(Copy, Clone)]
pub(super) struct SkirtLook<'a> {
    pub r: f32,
    pub hero: bool,
    pub hue: Color32,
    /// The scale's marks; `None`: eleven even ones.
    pub stops: Option<&'a [f32]>,
    /// The words at the two ends of the scale.
    pub ends: Option<(&'a str, &'a str)>,
}

/// A black skirted knob (`KnobShape::Skirted`) at screen `c`: the printed scale, the value's
/// arc away from the default, a wide skirt with its silver index, a fluted cap, a lit rim,
/// the kit's notch at a default that is not an end.
#[allow(clippy::too_many_arguments)]
pub(super) fn skirt(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    c: Pos2,
    v: f32,
    d: f32,
    l: &SkirtLook<'_>,
) {
    let k = m.k;
    let r = l.r * k;
    let even: [f32; 11] = std::array::from_fn(|i| i as f32 / 10.0);
    let marks = l.stops.unwrap_or(&even);
    let last = marks.len().saturating_sub(1);
    for (i, f) in marks.iter().enumerate() {
        let a = part::ang(*f);
        let big = l.ends.is_some() && (i == 0 || i == last);
        b.segment(
            part::at(c, r + 5.0 * k, a),
            part::at(c, r + if big { 10.0 } else { 8.0 } * k, a),
            if big { 1.3 } else { 1.0 } * k,
            p.scale,
            false,
        );
        if let (true, Some((lo, hi))) = (big, l.ends) {
            let word = if i == 0 { lo } else { hi };
            let words = sans(11.0, p.scale, Weight::Regular);
            let hw = text_w(b, s, m, &words, Src::Str(word)) * 0.5;
            let reach = l.r + 14.0 + a.cos().abs() * hw + a.sin().abs() * 11.0 * 0.45;
            let at = part::at(c, reach * k, a);
            let rect = Rect::from_center_size(at, vec2(hw * 2.0 + 8.0, 18.0) * k);
            words.put_in(b, s, m.tk, rect, egui::Align::Center, Src::Str(word));
        }
    }
    if (v - d).abs() > 1e-3 {
        b.arc(
            c,
            r + 2.6 * k,
            part::ang(v.min(d)),
            part::ang(v.max(d)),
            if l.hero { 3.0 } else { 2.6 } * k,
            l.hue,
            true,
        );
    }
    part::round_shadow(b, c, r, 1.0 * k, p.black, 0.6);
    b.circle(
        c,
        r,
        Fill::V(mix(p.skirt, p.white, 0.17), mix(p.skirt, p.black, 0.4)),
    );
    let a = part::ang(v);
    let w = (l.r * 0.07).max(1.8) * k;
    b.segment(
        part::at(c, r * 0.70, a),
        part::at(c, r - 2.2 * k, a),
        w,
        p.index,
        false,
    );
    // The fluted cap: 22 flutes, lit from above.
    let cr = r * 0.66;
    let (top, foot) = (mix(p.skirt, p.white, 0.28), mix(p.skirt, p.black, 0.2));
    let shade = |q: Pos2| mix(top, foot, ((q.y - (c.y - cr)) / (2.0 * cr)).clamp(0.0, 1.0));
    let n = 44;
    let pt = |i: usize| {
        let rr = if i.is_multiple_of(2) { cr } else { cr * 0.93 };
        part::at(c, rr, std::f32::consts::TAU * i as f32 / n as f32)
    };
    for i in 0..n {
        let (a0, a1) = (pt(i), pt(i + 1));
        b.shaded_tri([c, a0, a1], [shade(c), shade(a0), shade(a1)]);
    }
    let spot = c + vec2(-0.1, -0.2) * (cr * 0.8);
    let (hi, body) = (mix(p.skirt, p.white, 0.24), p.skirt);
    shaded_disc(b, c, cr * 0.8, |q| {
        mix(
            hi,
            body,
            (q.distance(spot) / (1.3 * cr * 0.8)).clamp(0.0, 1.0),
        )
    });
    if l.hero {
        // One pointer: the skirt's index carried in across the cap, on the same ray.
        b.segment(
            part::at(c, r * 0.30, a),
            part::at(c, r * 0.70, a),
            w,
            p.index,
            false,
        );
    }
    b.circle_stroke(c, r - 0.7 * k, 1.4 * k, p.rim);
    if d > 0.01 && d < 0.99 {
        let ad = part::ang(d);
        b.segment(
            part::at(c, r + 0.5 * k, ad),
            part::at(c, r + 5.5 * k, ad),
            1.8 * k,
            p.ink,
            false,
        );
    }
}

// ---- controls --------------------------------------------------------------------------

/// A knob's ink by its section, as today's face colours them: Dynamics and the engine in
/// Comprimo's amber, Time sea-green, Output blue.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) enum Hue {
    Amber,
    Time,
    Out,
}

/// A skirted knob's cell on the board: its parameter, its name (and the short form a
/// language may need), its centre column and top, its radius, its well, the cell's width.
#[derive(Copy, Clone)]
pub(super) struct Knob {
    pub key: &'static str,
    pub label: &'static str,
    pub short: &'static str,
    pub cx: f32,
    pub top: f32,
    pub r: f32,
    pub ww: f32,
    pub cw: f32,
    pub hero: bool,
    pub hue: Hue,
    /// The name's size (the engine's are 11).
    pub size: f32,
    /// The gap between the name and the knob's scale.
    pub gap: f32,
    /// The well sits this much lower (Ratio's).
    pub drop: f32,
    pub ends: Option<(&'static str, &'static str)>,
    pub stops: Option<&'static [f32]>,
    pub value: fn(Rect, &Style) -> Rect,
}

impl Knob {
    /// The knob's centre, board.
    pub fn centre(&self) -> (f32, f32) {
        (self.cx, self.top + 18.0 + self.gap + self.r)
    }

    /// The well's top and height.
    pub fn well(&self) -> (f32, f32) {
        let (_, cy) = self.centre();
        let below = if self.ends.is_some() { 16.0 } else { 10.0 };
        (
            cy + self.r + below + self.drop,
            if self.hero { 23.0 } else { 21.0 },
        )
    }

    /// The cell on the board: its name to its well's foot.
    pub fn cell(&self) -> (f32, f32, f32, f32) {
        let (wy, wh) = self.well();
        (
            self.cx - self.cw * 0.5,
            self.top,
            self.cw,
            wy + wh - self.top,
        )
    }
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

/// A knob's arc in its section's ink.
fn hue_of(p: &ComprimoInk, h: Hue) -> Color32 {
    match h {
        Hue::Amber => p.acc,
        Hue::Time => p.hue_t,
        Hue::Out => p.hue_o,
    }
}

/// A knob on the face with every gesture of the kit's cell — drag, wheel, keys, typing,
/// reset, its menu, learn, modulation — showing `value` (the parameter's own when `None`).
/// The caller writes what it moved to (a ratio's click stops, the engine's first move).
#[allow(clippy::too_many_arguments)]
pub(super) fn knob_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    host: &mut dyn FxHost,
    kn: &Knob,
    value: Option<f32>,
    pill: controls::Pill<'_>,
) -> (Rect, Option<controls::CellOut>) {
    let (x, y, w, h) = kn.cell();
    let r = m.r(x, y, w, h);
    let spec = host.spec();
    let Some(info) = spec.param(kn.key) else {
        return (r, None);
    };
    let v = value.unwrap_or_else(|| spec.get(kn.key));
    let paint = |b: &mut Brush, _rect: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        knob_cell(b, s, st, l, p, m, kn);
    };
    let mut c = bd::at(ui, r);
    let out = controls::Cell::param(info, v)
        .size(Size::M)
        .format(pill)
        .face(controls::Face {
            size: r.size() / s.k,
            value: kn.value,
            paint: &paint,
        })
        .show_in(&mut c, s, host, kn.key);
    (r, Some(out))
}

/// A knob's gesture written back: one undo step per gesture.
pub(super) fn write(host: &mut dyn FxHost, key: &'static str, out: Option<&controls::CellOut>) {
    let Some(out) = out else {
        return;
    };
    if let Some(v) = out.changed {
        host.set(key, v, Some(key));
    }
    if out.done {
        host.end_gesture();
    }
}

/// A knob's cell as the board draws it: its name in capitals, the skirted knob, its value
/// in a well.
fn knob_cell(
    b: &mut Brush,
    s: &Style,
    st: KitState,
    l: &CellLook<'_>,
    p: &ComprimoInk,
    m: &Map,
    kn: &Knob,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let k = m.k;
    let words = caps(kn.size, p.label, 0.06, Weight::SemiBold);
    let key = fit_key(b, s, m, &words, kn.label, kn.short, kn.cw + 14.0);
    words.put(
        b,
        s,
        m,
        (kn.cx, kn.top + 11.0),
        kn.cw + 24.0,
        Align2::CENTER_CENTER,
        Src::Key(key),
    );
    let (cx, cy) = kn.centre();
    let c = m.p(cx, cy);
    let look = SkirtLook {
        r: kn.r,
        hero: kn.hero,
        hue: hue_of(p, kn.hue),
        stops: kn.stops,
        ends: kn.ends,
    };
    skirt(b, s, m, p, c, kl.value, kl.default, &look);
    if st.hovered || st.active {
        b.circle_stroke(c, (kn.r + 0.5) * k, k, with_alpha(p.acc, 0.6));
    }
    let (wy, wh) = kn.well();
    let wr = m.r(cx - kn.ww * 0.5, wy, kn.ww, wh);
    well(b, m, p, wr);
    let size = if kn.hero { 13.5 } else { 12.5 };
    pair_in(b, s, m, wr, l.value, size, p.ink, p.dim);
    bd::marks(b, c, (kn.r + 10.0) * k, s, st, l);
}

/// A number in a well that is a control (the kit's cell: dragged, the wheel, typed on a
/// double-click, its menu), drawn as the board's well at board `r`.
#[allow(clippy::too_many_arguments)]
pub(super) fn well_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    host: &mut dyn FxHost,
    key: &'static str,
    (x, y, w, h): (f32, f32, f32, f32),
    pill: controls::Pill<'_>,
) -> (Rect, Option<controls::CellOut>) {
    let r = m.r(x, y, w, h);
    let spec = host.spec();
    let Some(info) = spec.param(key) else {
        return (r, None);
    };
    let v = spec.get(key);
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        well(b, m, p, rect);
        if st.hovered || st.active {
            b.rrect_stroke(rect, 3.0 * m.k, m.k, with_alpha(p.acc, 0.6));
        }
        pair_in(b, s, m, rect, l.value, 12.0, p.ink, p.dim);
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
    (r, Some(out))
}

/// What a key stands for: a stepped parameter on or off, one value of one, or nothing but
/// the editor's own state (the history's keys).
#[derive(Copy, Clone)]
pub(super) enum Role2 {
    Param(&'static str),
    Own,
}

/// A push key at board `r` that is a control: drawn as the board draws it, its hover help
/// (`name`, `tip`), a parameter's menu and learn. Returns its rect and whether it was
/// clicked (not taken by the learn mode).
#[allow(clippy::too_many_arguments)]
pub(super) fn key_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    host: &mut dyn FxHost,
    r: (f32, f32, f32, f32),
    look: &KeyLook<'_>,
    role: Role2,
    id: egui::Id,
    (name, tip): (&str, &str),
) -> (Rect, bool) {
    let rect = m.r(r.0, r.1, r.2, r.3);
    let resp = ui.interact(rect, id, Sense::click());
    resp.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, look.on, name)
    });
    let st = KitState::of(&resp, false).lit(look.on);
    with_brush(ui.painter(), |b| push_key(b, s, m, p, r, look, st));
    (rect, clicked(ui, s, host, role, &resp, (name, tip)))
}

/// A toggle key with its lever at board `r` that is a control (see [`key_ui`]).
#[allow(clippy::too_many_arguments)]
pub(super) fn toggle_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    host: &mut dyn FxHost,
    r: (f32, f32, f32, f32),
    (word, short, on): (Src<'_>, &'static str, bool),
    role: Role2,
    id: egui::Id,
    (name, tip): (&str, &str),
) -> (Rect, bool) {
    let rect = m.r(r.0, r.1, r.2, r.3);
    let resp = ui.interact(rect, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, name));
    let mut st = KitState::of(&resp, false).lit(on);
    st.disabled = !ui.is_enabled();
    with_brush(ui.painter(), |b| {
        toggle_key(b, s, m, p, r, (word, short, on), st)
    });
    (rect, clicked(ui, s, host, role, &resp, (name, tip)))
}

/// A key's click, its parameter's menu and learn, its help line.
fn clicked(
    ui: &mut egui::Ui,
    s: &Style,
    host: &mut dyn FxHost,
    role: Role2,
    resp: &egui::Response,
    (name, tip): (&str, &str),
) -> bool {
    let learnt = match role {
        Role2::Param(key) => {
            let pname = host
                .spec()
                .param(key)
                .map_or(name, |i| frame::tr(i.label_key));
            controls::stepped_offer(ui, s, host, key, pname, resp)
        }
        Role2::Own => false,
    };
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, tip, Caps::NONE);
    }
    resp.clicked() && !learnt
}

/// A menu field at board `r` with `text`: its response and, while open, where its list
/// goes.
#[allow(clippy::too_many_arguments)]
pub(super) fn menu_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    r: (f32, f32, f32, f32),
    (text, size): (Src<'_>, f32),
    id: egui::Id,
    (name, tip): (&str, &str),
) -> (Rect, egui::Response, Option<controls::Anchor>) {
    let rect = m.r(r.0, r.1, r.2, r.3);
    let resp = ui.interact(rect, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
    if resp.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(open_id, open));
    }
    let st = KitState::of(&resp, open);
    with_brush(ui.painter(), |b| menu_face(b, s, m, p, r, text, size, st));
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            name,
            tip,
            Caps {
                menu: true,
                ..Caps::NONE
            },
        );
    }
    let at = open.then(|| controls::Anchor {
        at: rect.left_bottom(),
        field: rect,
    });
    (rect, resp, at)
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
    tel: &Tele,
    cs: &CompSettings,
) {
    let m = Map::window_of(body, WINDOW.0, WINDOW.1);
    let s = crate::views::fx::modfx::faced(s).scaled(m.k);
    let p = ink();
    let now = ui.input(|i| i.time);
    if st.live.inp > -100.0 || st.live.gr > 0.01 {
        st.paper.heard_at = Some(now);
    }
    with_brush(&ui.painter_at(body), |b| {
        let key = (body, p);
        let face = &mut st.paper;
        if face.baked_for != Some(key) || !b.replay(&face.baked) {
            face.baked = b.record(|b| case(b, &m, &p));
            face.baked_for = Some(key);
        }
        title(b, &s, &m, &p, (40.0, 70.0), "comp.history", 0.0);
        title(b, &s, &m, &p, (40.0, 324.0), "comp.group.dynamics", 360.0);
        title(b, &s, &m, &p, (704.0, 324.0), "comp.group.time", 1224.0);
        title(b, &s, &m, &p, (40.0, 542.0), "fx.comp.style", 508.0);
        title(b, &s, &m, &p, (532.0, 542.0), "comp.key", 738.0);
        title(b, &s, &m, &p, (896.0, 542.0), "comp.group.output", 1222.0);
    });
    super::paper_chart::recorder(host, st, ui, &s, &m, &p, cs, tel);
    super::paper_chart::fet(st, ui, &s, &m, &p, cs, tel);
    super::paper_deck::dynamics(host, st, ui, &s, &m, &p);
    super::paper_deck::time(host, st, ui, &s, &m, &p, cs);
    super::paper_deck::style(host, st, ui, &s, &m, &p, cs);
    super::paper_key::key(host, st, ui, &s, &m, &p, cs);
    super::paper_deck::output(host, st, ui, &s, &m, &p, cs, tel);
}

impl CompEditor {
    /// The meter this frame — input and output peaks and the reduction, dB — as the face
    /// draws it (tests read it).
    pub fn meter_now(&self) -> (f32, f32, f32) {
        (self.live.inp, self.live.out, self.live.gr)
    }

    /// Where paper and needle's needle is, dB of reduction.
    pub fn needle_gr(&self) -> f32 {
        self.needle.gr
    }

    /// Whether paper and needle still moves at `now` (the UI clock): it asks for frames.
    pub fn face_live(&self, now: f64) -> bool {
        self.paper.live(self, now)
    }

    /// The key EQ's selected band.
    pub fn key_band(&self) -> Option<usize> {
        self.key_band
    }
}
