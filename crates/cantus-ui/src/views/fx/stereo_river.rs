//! Latitudo as **the river** (round 51, fifth batch; ADR 0190's way; the approved board
//! `docs/round51/faces5/latitudo-A.png`, «El río»): the stereo image by frequency is the hero,
//! drawn as a river seen from above. Lows to highs run across; the left speaker is one bank
//! and the right the other (100 %, dashed). The river is as wide as the image at each
//! frequency — shut to a line under the mono crossover, past the speakers (orange: more side
//! than the source had) where a band is wider than it came — and its current shows where a
//! sound panned a quarter, a half and three quarters lands. The bands' levels drag up and
//! down, the crossovers and the mono line sideways; under the river, on the same axis, each
//! band's correlation and the tone of the mid and the side with a handle per shelf
//! (`stereo_river_glass.rs`). At its mouth, on the same centre line, the vectorscope with the
//! correlation and the balance. Width is the one hero; the rest one deck of two rows in the
//! river's order, the output and Haas under the scope.
//!
//! Every curve is the unit's own law (`cantus_dsp::latitudo::view`: the Linkwitz–Riley bands,
//! the mono high-pass, the shelves); the scope, the correlations, the side's level and the
//! balance are today's telemetry (the meters' 300 ms memory, the lowest correlation of the
//! last three seconds). Nothing animates on its own: when the sound stops the scope and its
//! readings hold and the face asks for no frame (ADR 0106). The cards of before stay as
//! *Classic* in the ⋯ menu (`unit_views`: `{"latitudo": "classic"}`).

use super::super::board::{self as bd, Map, Words};
use super::super::host::FxHost;
use super::super::{controls, frame, modfx};
use super::State;
use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{LatitudoInk, LatitudoPal, LATITUDO_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State as KitState, Style};
use cantus_dsp::latitudo::{self, HaasMode, StereoSettings};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1100.0, 640.0);
/// The board's top and foot of the body (window coordinates).
const TOP: f32 = 38.0;
const BOT: f32 = 616.0;

/// How long the scope may wait for the next block before the face rests (a large buffer's
/// blocks come a few frames apart).
const STALE_S: f64 = 0.25;

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    /// The river's glass, and its plot (20 Hz … 20 kHz across, the banks at 100 %).
    pub glass: Rect,
    pub river: Rect,
    /// The tone's lane under the river.
    pub lane: Rect,
    /// The vectorscope's glass.
    pub scope: Rect,
    /// The bands' bars (their centres), the crossovers' tabs, the mono line's triangle and
    /// the shelves' discs (M low, M high, S low, S high).
    pub bands: [Pos2; 3],
    pub cross: [Pos2; 2],
    pub mono: Pos2,
    pub shelves: [Pos2; 4],
    /// The river's centre line and the height of 100 % from it (screen).
    pub cy: f32,
    pub half: f32,
    /// The knobs, by [`KNOBS`]' order.
    pub knobs: [Rect; 22],
    /// The keys: the shelves' slope, the mono slope, Listen, the polarity, Haas's mode.
    pub tone_slope: [Rect; 2],
    pub mono_slope: [Rect; 4],
    pub listen: [Rect; 3],
    pub polarity: [Rect; 3],
    pub haas_mode: [Rect; 3],
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            glass: n,
            river: n,
            lane: n,
            scope: n,
            bands: [Pos2::ZERO; 3],
            cross: [Pos2::ZERO; 2],
            mono: Pos2::ZERO,
            shelves: [Pos2::ZERO; 4],
            cy: 0.0,
            half: 0.0,
            knobs: [n; 22],
            tone_slope: [n; 2],
            mono_slope: [n; 4],
            listen: [n; 3],
            polarity: [n; 3],
            haas_mode: [n; 3],
        }
    }
}

impl Hits {
    /// Where a frequency falls across the river.
    pub fn x(&self, hz: f32) -> f32 {
        let t = (hz.clamp(F_LO, F_HI) / F_LO).ln() / (F_HI / F_LO).ln();
        self.river.left() + t * self.river.width()
    }

    /// The height of a width (1 = 100 %) on the river's upper bank.
    pub fn width_y(&self, w: f32) -> f32 {
        self.cy - w * self.half
    }
}

/// What the face shows now (tests read it).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Now {
    /// The scope's points drawn.
    pub points: usize,
    /// Something was heard since the editor opened: the readings are the held ones.
    pub heard: bool,
    /// The correlation printed beside the scope.
    pub corr: f32,
    /// The river's scale: 1 when 200 % reaches the glass's top as drawn, less when a wider
    /// image is drawn smaller so it never runs off the glass.
    pub scale: f32,
    /// The tone lane's range, ± dB (6, or 12 when a shelf goes past it).
    pub tone_range: f32,
}

/// What the river remembers between frames.
#[derive(Debug, Default)]
pub struct River {
    pub hits: Hits,
    pub now: Now,
    /// A gesture on the glass under way.
    pub(super) grab: Option<super::river_glass::Grab>,
    /// The scope's zoom and polar outline, eased only as new points come (they hold when
    /// the sound stops).
    pub(super) zoom: f32,
    pub(super) polar: [f32; super::river_glass::BINS],
    pub(super) polar_ready: bool,
    /// When the scope last took new points (seconds, the context's clock).
    moved_at: Option<f64>,
    /// Words made from numbers each frame, into buffers kept here.
    pub(super) buf: String,
    /// Haas's line, per frequency and language.
    comb: Option<(u32, crate::i18n::Locale, String)>,
}

impl River {
    /// The scope takes points, or a handle is held: frames wanted.
    pub fn live(&self) -> bool {
        self.moved_at.is_some() || self.grab.is_some()
    }

    /// Note this frame's points at `now` (seconds).
    fn heard(&mut self, fresh: usize, now: f64) {
        if fresh > 0 {
            self.moved_at = Some(now);
        } else if self.moved_at.is_some_and(|t| now - t > STALE_S || now < t) {
            self.moved_at = None;
        }
    }
}

/// The frequency axis's ends.
pub(super) const F_LO: f32 = 20.0;
pub(super) const F_HI: f32 = 20_000.0;

/// What a knob's dial is coloured by: the image's green or the side's orange.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) enum Hue {
    Image,
    Side,
}

/// A knob of the face: where the board draws it (`knob_cell` in
/// `tools/design/r51faces5/latitudo.py`): its name's baseline at `top + 10`, its centre
/// `top + 24 + r` down, its well `ww` wide under it; the hero (Width) is drawn apart.
#[derive(Copy, Clone, Debug)]
pub(super) struct Knob {
    pub key: &'static str,
    pub cx: f32,
    pub top: f32,
    pub r: f32,
    pub ww: f32,
    /// Its name over it (`None`: the hero, named by its section).
    pub label: Option<&'static str>,
    pub hue: Hue,
    pub tip: &'static str,
}

const fn kn(key: &'static str, cx: f32, top: f32, ww: f32, label: &'static str) -> Knob {
    Knob {
        key,
        cx,
        top,
        r: 20.0,
        ww,
        label: Some(label),
        hue: Hue::Image,
        tip: "",
    }
}

const fn side(k: Knob) -> Knob {
    Knob {
        hue: Hue::Side,
        ..k
    }
}

const fn tip(k: Knob, tip: &'static str) -> Knob {
    Knob { tip, ..k }
}

/// Width; the image; the width by band in the river's order; the mid's and the side's
/// tone; the mono bass; the output; Haas's delay and amount.
pub(super) const KNOBS: [Knob; 22] = [
    Knob {
        key: "width",
        cx: 98.0,
        top: 0.0,
        r: 44.0,
        ww: 84.0,
        label: None,
        hue: Hue::Image,
        tip: "face.latitudo.width_tip",
    },
    tip(
        kn("mid", 209.0, 387.0, 58.0, "fx.st.mid"),
        "face.latitudo.mid_tip",
    ),
    tip(
        side(kn("side", 274.0, 387.0, 58.0, "fx.st.side")),
        "face.latitudo.side_tip",
    ),
    tip(
        kn("rot", 339.0, 387.0, 58.0, "fx.st.rot"),
        "face.latitudo.rot_tip",
    ),
    tip(
        kn("bal", 404.0, 387.0, 58.0, "fx.st.bal"),
        "face.latitudo.bal_tip",
    ),
    tip(
        kn("w_lo", 497.0, 387.0, 60.0, "face.latitudo.low"),
        "face.latitudo.band_tip",
    ),
    tip(
        kn("x_lo", 569.0, 387.0, 60.0, "face.latitudo.cross"),
        "face.latitudo.cross_tip",
    ),
    tip(
        kn("w_mid", 641.0, 387.0, 60.0, "face.latitudo.mids"),
        "face.latitudo.band_tip",
    ),
    tip(
        kn("x_hi", 713.0, 387.0, 60.0, "face.latitudo.cross"),
        "face.latitudo.cross_tip",
    ),
    tip(
        kn("w_hi", 785.0, 387.0, 60.0, "face.latitudo.high"),
        "face.latitudo.band_tip",
    ),
    tip(
        kn("m_lo_f", 205.0, 512.0, 55.0, "face.latitudo.low_at"),
        "face.latitudo.corner_tip",
    ),
    tip(
        kn("m_lo", 263.0, 512.0, 55.0, "face.latitudo.low"),
        "face.latitudo.shelf_tip",
    ),
    tip(
        kn("m_hi_f", 321.0, 512.0, 55.0, "face.latitudo.high_at"),
        "face.latitudo.corner_tip",
    ),
    tip(
        kn("m_hi", 379.0, 512.0, 55.0, "face.latitudo.high"),
        "face.latitudo.shelf_tip",
    ),
    tip(
        side(kn("s_lo_f", 449.0, 512.0, 55.0, "face.latitudo.low_at")),
        "face.latitudo.corner_tip",
    ),
    tip(
        side(kn("s_lo", 507.0, 512.0, 55.0, "face.latitudo.low")),
        "face.latitudo.shelf_tip",
    ),
    tip(
        side(kn("s_hi_f", 565.0, 512.0, 55.0, "face.latitudo.high_at")),
        "face.latitudo.corner_tip",
    ),
    tip(
        side(kn("s_hi", 623.0, 512.0, 55.0, "face.latitudo.high")),
        "face.latitudo.shelf_tip",
    ),
    tip(
        kn("mono", 697.0, 512.0, 58.0, "face.latitudo.below"),
        "face.latitudo.mono_tip",
    ),
    Knob {
        r: 22.0,
        ..tip(
            kn("out", 888.0, 352.0, 58.0, "face.latitudo.level"),
            "face.latitudo.out_tip",
        )
    },
    tip(
        kn("haas", 888.0, 481.0, 54.0, "face.latitudo.delay"),
        "face.latitudo.haas_tip",
    ),
    tip(
        kn("haas_amt", 950.0, 481.0, 54.0, "face.latitudo.amount"),
        "face.latitudo.amount_tip",
    ),
];

/// Width's knob, drawn apart: its centre, its well (board).
const HERO_C: (f32, f32) = (98.0, 470.0);
const HERO_WELL: (f32, f32, f32, f32) = (56.0, 540.0, 84.0, 27.0);

impl Knob {
    fn hero(&self) -> bool {
        self.label.is_none()
    }

    /// Its centre (board).
    pub fn c(&self) -> (f32, f32) {
        if self.hero() {
            HERO_C
        } else {
            (self.cx, self.top + 24.0 + self.r)
        }
    }

    /// Its well (board).
    pub fn well(&self) -> (f32, f32, f32, f32) {
        if self.hero() {
            HERO_WELL
        } else {
            let (_, cy) = self.c();
            (self.cx - self.ww * 0.5, cy + self.r + 7.0, self.ww, 20.0)
        }
    }

    /// Its cell (board): from its name (the hero: its scale's numbers) to its well's foot.
    pub fn rect(&self) -> (f32, f32, f32, f32) {
        let (wx, wy, ww, wh) = self.well();
        if self.hero() {
            return (wx - 6.0, 408.0, ww + 12.0, wy + wh - 408.0);
        }
        let half = (self.ww * 0.5).max(self.r + 8.0);
        (self.cx - half, self.top, 2.0 * half, wy + wh - self.top)
    }
}

/// The well at the foot of a cell `W` × `H` board points, centred across it (the cells
/// type their value there).
fn well_fn<const W: u32, const H: u32>(r: Rect, s: &Style) -> Rect {
    let (w, h) = (W as f32 * s.k, H as f32 * s.k);
    Rect::from_min_size(pos2(r.center().x - w * 0.5, r.bottom() - h), vec2(w, h))
}

/// Each knob's well function, by [`KNOBS`]' order.
const WELLS: [fn(Rect, &Style) -> Rect; 22] = [
    well_fn::<84, 27>,
    well_fn::<58, 20>,
    well_fn::<58, 20>,
    well_fn::<58, 20>,
    well_fn::<58, 20>,
    well_fn::<60, 20>,
    well_fn::<60, 20>,
    well_fn::<60, 20>,
    well_fn::<60, 20>,
    well_fn::<60, 20>,
    well_fn::<55, 20>,
    well_fn::<55, 20>,
    well_fn::<55, 20>,
    well_fn::<55, 20>,
    well_fn::<55, 20>,
    well_fn::<55, 20>,
    well_fn::<55, 20>,
    well_fn::<55, 20>,
    well_fn::<58, 20>,
    well_fn::<58, 20>,
    well_fn::<54, 20>,
    well_fn::<54, 20>,
];

// ---- the painters ----------------------------------------------------------------------

/// A small deterministic noise for the brushing (the board's `random.Random(seed)`'s part:
/// the same strokes every frame).
struct Noise(u32);

impl Noise {
    fn next(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        x as f32 / u32::MAX as f32
    }

    fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.next()
    }
}

/// Brushed steel (`Material::Brushed`): a cool gradient under hair-fine level strokes.
#[allow(clippy::too_many_arguments)]
pub(super) fn steel(
    b: &mut Brush,
    m: &Map,
    p: &LatitudoInk,
    (x, y, w, h): (f32, f32, f32, f32),
    radius: f32,
    (c0, c1): (Color32, Color32),
    seed: u32,
) {
    let r = m.r(x, y, w, h);
    b.rrect(r, radius * m.k, Fill::V(c0, c1));
    if p.brush <= 0.0 {
        return;
    }
    let mut n = Noise(seed.wrapping_mul(2_654_435_761).max(1));
    let lw = 0.6 * m.k;
    for _ in 0..(h * 1.1) as usize {
        let yy = y + n.next() * h;
        let x0 = x + n.range(-0.3, 0.9) * w;
        let len = n.range(0.2, 0.7) * w;
        let col = if n.next() < 0.55 { p.white } else { p.black };
        let a = n.range(0.3, 1.0) * p.brush;
        let (xa, xb) = (x0.max(x + radius), (x0 + len).min(x + w - radius));
        if xb > xa {
            b.hline(
                m.p(xa, 0.0).x,
                m.p(xb, 0.0).x,
                m.p(0.0, yy).y,
                lw,
                with_alpha(col, a),
            );
        }
    }
}

/// The rack ears: the two flanges with their slotted screws.
fn ears(b: &mut Brush, m: &Map, p: &LatitudoInk) {
    let dark = (mix(p.steel0, p.black, 0.18), mix(p.steel1, p.black, 0.18));
    for x in [0.0, WINDOW.0 - 24.0] {
        steel(b, m, p, (x, TOP, 24.0, BOT - TOP), 0.0, dark, 21);
        let edge = if x == 0.0 { 24.0 } else { x };
        b.vline(
            m.p(edge, 0.0).x,
            m.p(0.0, TOP).y,
            m.p(0.0, BOT).y,
            m.k,
            p.edge,
        );
        for y in [TOP + 26.0, BOT - 26.0] {
            b.rrect(
                m.r(x + 5.0, y - 9.0, 14.0, 18.0),
                7.0 * m.k,
                Fill::Solid(with_alpha(p.black, 0.35)),
            );
            part::screw(b, m.p(x + 12.0, y), 5.6 * m.k, p.screw, p.white, p.black);
        }
    }
}

/// A raised plate of the deck: its shadow, brushed steel a shade off the rack's, its edge
/// and a lit lip along its top.
pub(super) fn plate(b: &mut Brush, m: &Map, p: &LatitudoInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 2.0, w, h),
        4.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    let face = (mix(p.plate, p.white, 0.06), mix(p.plate, p.black, 0.12));
    steel(b, m, p, (x, y, w, h), 4.0, face, 9);
    b.rrect_stroke(m.r(x, y, w, h), 4.0 * k, k, p.edge);
    let lip = if p.light { 0.7 } else { 0.14 };
    b.hline(
        m.p(x + 4.0, 0.0).x,
        m.p(x + w - 4.0, 0.0).x,
        m.p(0.0, y + 1.0).y,
        0.9 * k,
        with_alpha(p.white, lip),
    );
}

/// `Display::Scope`: a black bezel, the green-black glass lit toward its upper middle.
pub(super) fn glass(b: &mut Brush, m: &Map, p: &LatitudoInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    let bezel = m.r(x - 4.0, y - 4.0, w + 8.0, h + 8.0);
    b.rrect(bezel, 8.0 * k, Fill::V(p.bezel0, p.bezel1));
    b.rrect_stroke(bezel, 8.0 * k, k, p.edge);
    let r = m.r(x, y, w, h);
    b.rrect(r, 5.0 * k, Fill::Solid(p.glass));
    b.radial(
        r.shrink(2.0 * k),
        m.p(x + w * 0.5, y + h * 0.4),
        vec2(w, h) * (0.85 * k),
        &[(0.0, p.glass_hi), (1.0, p.glass)],
        12,
    );
}

/// The width of `src` set in `w`, in board points (as [`Words::put`] sets it).
pub(super) fn text_w(ctx: &egui::Context, s: &Style, m: &Map, w: &Words, src: Src<'_>) -> f32 {
    use crate::kit::text::{measure_face, Elide, Face, Policy, Text};
    let grow = w.size / w.role.size();
    let k = m.tk * s.t.text_scale * grow;
    let extra = (w.spacing / w.size - w.role.tracking() / w.role.size()) * 1000.0;
    let face = Face {
        letters: w.face,
        tracking_milli: extra.round() as i16,
        mono: w.mono,
    };
    let text = Text {
        src,
        role: w.role,
        caps: w.caps,
        align: Align2::CENTER_CENTER,
        policy: Policy::Elide(Elide::End),
        color: w.color,
    };
    measure_face(ctx, &text, k, face).x / m.k
}

/// The board's sans at `size` in its 500 weight.
pub(super) fn sans(size: f32, color: Color32) -> Words {
    Words::new(size, color).weight(Weight::Medium)
}

/// The board's mono (500).
pub(super) fn mono(size: f32, color: Color32) -> Words {
    let mut w = Words::new(size, color).mono_strong();
    w.size = size;
    w
}

/// The board's mono at 600: the bands' widths and their correlations.
pub(super) fn mono_semi(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_semibold()
}

/// The keys of a bar at board `(x, y, w, h)` of `cols` × `rows` (board rects, in order):
/// equal while every word, set strong as when lit, keeps 5 points clear of its key's edges;
/// a one-row bar whose words do not (Spanish «Estéreo · Medio · Lateral» in 135 points)
/// gives each key its word's width and 4 points each side, and shares what is left. The
/// words keep their size: none is set smaller to fit.
pub(super) fn key_cells(
    ctx: &egui::Context,
    s: &Style,
    m: &Map,
    (x, y, w, h): (f32, f32, f32, f32),
    (cols, rows): (usize, usize),
    labels: &[Src<'_>],
    size: f32,
) -> Vec<(f32, f32, f32, f32)> {
    let (cw, ch) = (w / cols as f32, h / rows as f32);
    let equal = || -> Vec<(f32, f32, f32, f32)> {
        (0..labels.len())
            .map(|i| {
                (
                    x + (i % cols) as f32 * cw,
                    y + (i / cols) as f32 * ch,
                    cw,
                    ch,
                )
            })
            .collect()
    };
    if rows > 1 || labels.len() != cols || labels.is_empty() {
        return equal();
    }
    let strong = Words::new(size, Color32::TRANSPARENT).strong();
    let wide: Vec<f32> = labels
        .iter()
        .map(|lab| text_w(ctx, s, m, &strong, *lab))
        .collect();
    if wide.iter().all(|tw| tw + 10.0 <= cw) {
        return equal();
    }
    let need: f32 = wide.iter().map(|tw| tw + 8.0).sum();
    let share = (w - need) / labels.len() as f32;
    let mut at = x;
    wide.iter()
        .map(|tw| {
            let kw = tw + 8.0 + share;
            let cell = (at, y, kw, h);
            at += kw;
            cell
        })
        .collect()
}

/// A section's name (`Plate::Legend`): a tab in its colour, the name in printed capitals, a
/// hairline to the section's end at `x + w`.
#[allow(clippy::too_many_arguments)]
pub(super) fn title(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LatitudoInk,
    (x, y): (f32, f32),
    w: f32,
    src: Src<'_>,
    tab: Color32,
) -> Rect {
    let k = m.k;
    b.rrect(m.r(x, y - 10.0, 3.0, 12.0), k, Fill::Solid(tab));
    let words = Words::new(12.0, p.label).strong().caps(12.0 * 0.08);
    // No section end (`w` 0): the name as long as it is; what follows starts after it.
    let room = if w > 0.0 { w + 30.0 } else { 400.0 };
    let r = words.put(b, s, m, (x + 9.0, y), room, Align2::LEFT_CENTER, src);
    if w > 0.0 && r.is_positive() {
        let x0 = r.right() + 8.0 * k;
        let x1 = m.p(x + w, 0.0).x;
        if x1 > x0 + 6.0 * k {
            b.hline(x0, x1, m.p(0.0, y - 4.0).y, k, p.rule);
        }
    }
    r
}

/// A disc lit by a radial light: `stops` from `light` (0) to `reach` (1), as a shaded fan
/// (no seam where its triangles meet; its rim stays round).
fn disc(b: &mut Brush, c: Pos2, rr: f32, light: Pos2, reach: f32, stops: &[(f32, Color32)]) {
    let shade = |q: Pos2| {
        let t = (q.distance(light) / reach.max(1e-3)).clamp(0.0, 1.0);
        let mut out = stops[0].1;
        for w in stops.windows(2) {
            let ((t0, c0), (t1, c1)) = (w[0], w[1]);
            if t >= t0 {
                let f = if t1 > t0 {
                    ((t - t0) / (t1 - t0)).clamp(0.0, 1.0)
                } else {
                    1.0
                };
                out = mix(c0, c1, f);
            }
        }
        out
    };
    b.circle(c, rr, Fill::Solid(shade(c + vec2(0.0, rr * 0.7))));
    const N: usize = 36;
    let inner = rr - 0.5;
    let ring = |i: usize, f: f32| {
        c + egui::Vec2::angled(std::f32::consts::TAU * i as f32 / N as f32) * (inner * f)
    };
    for i in 0..N {
        let (z0, z1) = (ring(i, 0.5), ring(i + 1, 0.5));
        let (o0, o1) = (ring(i, 1.0), ring(i + 1, 1.0));
        b.shaded_tri([c, z0, z1], [shade(c), shade(z0), shade(z1)]);
        b.shaded_tri([z0, o0, o1], [shade(z0), shade(o0), shade(o1)]);
        b.shaded_tri([z0, o1, z1], [shade(z0), shade(o1), shade(z1)]);
    }
}

/// A disabled control's words: as dim as 4.5:1 lets them be (the app's r45 rule).
pub(super) fn off_ink(p: &LatitudoInk) -> Color32 {
    printed_ink(p, mix(p.dim, p.plate, p.off))
}

/// `c` printed on a brushed plate, made to keep 4.5:1 on the plate's lighter and darker
/// strokes too (the board measures it on the plain plate; the steel's brushing moves it).
pub(super) fn printed_ink(p: &LatitudoInk, c: Color32) -> Color32 {
    let lo = mix(p.plate, p.black, p.brush * 2.0);
    let hi = mix(p.plate, p.white, p.brush * 2.0);
    crate::kit::color::ensure_contrast_all(c, &[p.plate, lo, hi], 4.6)
}

/// How a dial is drawn this frame.
#[derive(Copy, Clone, Debug)]
pub(super) struct DialLook {
    pub v: f32,
    pub default: f32,
    pub hue: Color32,
    pub off: bool,
    pub hot: bool,
}

/// `KnobShape::Dial`: a black body (white in Paper, the kit's own) with a machined rim and a
/// bright index line on a printed scale, the value's arc from the parameter's default in the
/// voice's colour, the kit's mark at the default; `numbers` printed at 0, ½ and 1. `r` in
/// board points at `c` (screen).
pub(super) fn dial(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LatitudoInk,
    (c, r): (Pos2, f32),
    d: DialLook,
    numbers: Option<[&str; 3]>,
) {
    let k = m.k;
    let off = d.off;
    let dimmed = |col: Color32| if off { mix(col, p.plate, 0.45) } else { col };
    let (rim, body, scale) = (dimmed(p.rim), dimmed(p.body), dimmed(p.scale));
    for i in 0..11 {
        let a = part::ang(i as f32 / 10.0);
        let big = i % 5 == 0;
        let x1 = r + if big { 9.0 } else { 7.5 };
        b.segment(
            part::at(c, (r + 5.0) * k, a),
            part::at(c, x1 * k, a),
            if big { 1.3 } else { 1.0 } * k,
            scale,
            false,
        );
        if let (Some(nums), true) = (numbers, big) {
            let lab = nums[i / 5];
            let words = mono(11.0, printed_ink(p, p.scale));
            let hw = text_w(b.ctx(), s, m, &words, Src::Str(lab)) * 0.5;
            let reach = r + 14.0 + a.cos().abs() * hw + a.sin().abs() * 3.0;
            let at = part::at(c, reach * k, a);
            let (bx, by) = (
                (at.x - m.p(0.0, 0.0).x) / k,
                (at.y - m.p(0.0, TOP).y) / k + TOP,
            );
            words.put(
                b,
                s,
                m,
                (bx, by + 4.0),
                2.0 * hw + 8.0,
                Align2::CENTER_CENTER,
                Src::Str(lab),
            );
        }
    }
    if (d.v - d.default).abs() > 1e-3 && !off {
        b.arc(
            c,
            (r + 2.2) * k,
            part::ang(d.v.min(d.default)),
            part::ang(d.v.max(d.default)),
            if r < 30.0 { 2.8 } else { 4.0 } * k,
            d.hue,
            true,
        );
    }
    if !off {
        let a = part::ang(d.default);
        b.segment(
            part::at(c, (r + 5.5) * k, a),
            part::at(c, (r + 8.5) * k, a),
            1.8 * k,
            p.ink,
            false,
        );
    }
    let rr = r * k;
    let light = p.light;
    let (shade, alpha) = if light { (p.rim, 0.28) } else { (p.black, 0.5) };
    part::round_shadow(b, c + vec2(0.0, k), rr, 2.5 * k, shade, alpha);
    let lit = match (off, light) {
        (true, _) => 0.08,
        (false, true) => 1.0,
        (false, false) => 0.2,
    };
    let deep = if light { 0.13 } else { 0.35 };
    disc(
        b,
        c,
        rr,
        c + vec2(-0.2 * rr, -0.4 * rr),
        1.6 * rr,
        &[
            (0.0, mix(body, p.white, lit)),
            (0.7, body),
            (1.0, mix(body, p.black, deep)),
        ],
    );
    b.circle_stroke(c, rr - 0.7 * k, if r < 30.0 { 1.4 } else { 2.0 } * k, rim);
    b.circle_stroke(
        c,
        rr * 0.66,
        k,
        with_alpha(p.black, if light { 0.10 } else { 0.4 }),
    );
    let a = part::ang(d.v);
    let ptr = if off { mix(p.ptr, p.plate, 0.5) } else { p.ptr };
    b.segment(
        part::at(c, rr * 0.28, a),
        part::at(c, rr - 3.0 * k, a),
        (r * 0.085).max(2.2) * k,
        ptr,
        false,
    );
    if d.hot && !off {
        b.circle_stroke(c, (r + 4.6) * k, 1.2 * k, with_alpha(d.hue, 0.7));
    }
}

/// A value in its sunken well at board `(x, y, w, h)`: the number in the mono and, dimmer
/// and a little apart, its unit, centred together; a value with no unit centred.
#[allow(clippy::too_many_arguments)]
pub(super) fn vwell(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LatitudoInk,
    (x, y, w, h): (f32, f32, f32, f32),
    text: &str,
    size: f32,
    off: bool,
) {
    let k = m.k;
    part::well(b, m.r(x, y, w, h), 2.0 * k, p.well, p.well_edge, p.white, k);
    let (num, unit) = bd::split(text);
    let ink = if off { off_ink(p) } else { p.ink };
    let base = y + h * 0.5 + size * 0.36;
    let nw = mono(size, ink);
    let ctx = b.ctx().clone();
    if unit.is_empty() {
        nw.put(
            b,
            s,
            m,
            (x + w * 0.5, base),
            w + 8.0,
            Align2::CENTER_CENTER,
            Src::Str(num),
        );
        return;
    }
    let uw = sans(11.0, if off { off_ink(p) } else { p.dim });
    let a = text_w(&ctx, s, m, &nw, Src::Str(num));
    let z = text_w(&ctx, s, m, &uw, Src::Str(unit));
    let x0 = x + (w - (a + 2.5 + z)) * 0.5;
    nw.put(
        b,
        s,
        m,
        (x0, base),
        a + 4.0,
        Align2::LEFT_CENTER,
        Src::Str(num),
    );
    uw.put(
        b,
        s,
        m,
        (x0 + a + 2.5, y + h * 0.5 + 11.0 * 0.36),
        z + 4.0,
        Align2::LEFT_CENTER,
        Src::Str(unit),
    );
}

/// `SwitchShape::Rocker`'s bar at board `(x, y, w, h)` of `cols` × `rows` keys: the chosen
/// keys pressed in with their lamp line lit; `hover` lifts one a little.
#[allow(clippy::too_many_arguments)]
pub(super) fn rocker(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LatitudoInk,
    (x, y, w, h): (f32, f32, f32, f32),
    (cols, rows): (usize, usize),
    labels: &[Src<'_>],
    lit: &[bool],
    size: f32,
    hover: Option<usize>,
) {
    // The words at their size; the keys give way where they need it (`key_cells`).
    let cells = {
        let ctx = b.ctx().clone();
        key_cells(&ctx, s, m, (x, y, w, h), (cols, rows), labels, size)
    };
    let k = m.k;
    let ground = mix(p.rock, p.black, if p.light { 0.3 } else { 0.45 });
    b.rrect(m.r(x, y, w, h), 3.0 * k, Fill::Solid(ground));
    b.rrect_stroke(m.r(x, y, w, h), 3.0 * k, k, p.edge);
    for (i, (lab, &(bx, by, cw, ch))) in labels.iter().zip(&cells).enumerate() {
        let on = lit.get(i).copied().unwrap_or(false);
        let (mut top, mut bot) = if on {
            (mix(p.rock, p.black, 0.35), mix(p.rock, p.white, 0.05))
        } else {
            (mix(p.rock, p.white, 0.16), mix(p.rock, p.black, 0.12))
        };
        if on && p.light {
            (top, bot) = (p.rock_on0, p.rock_on1);
        }
        if hover == Some(i) && !on {
            (top, bot) = (mix(top, p.white, 0.08), mix(bot, p.white, 0.08));
        }
        b.rrect(
            m.r(bx + 1.5, by + 1.5, cw - 3.0, ch - 3.0),
            2.0 * k,
            Fill::V(top, bot),
        );
        if on {
            b.rrect(
                m.r(bx + 6.0, by + ch - 5.0, cw - 12.0, 2.0),
                k,
                Fill::Solid(p.lamp),
            );
        }
        let ink = match (p.light, on) {
            (true, true) => p.white,
            (true, false) => p.ink,
            (false, true) => p.ink,
            (false, false) => p.dim,
        };
        let words = if on {
            Words::new(size, ink).strong()
        } else {
            sans(size, ink)
        };
        let base = by + ch * 0.5 + size * 0.36 - if on { 1.0 } else { 0.0 };
        words.put(
            b,
            s,
            m,
            (bx + cw * 0.5, base),
            cw - 4.0,
            Align2::CENTER_CENTER,
            *lab,
        );
    }
}

// ---- the readouts' words ---------------------------------------------------------------

fn pct(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0}%", v * 100.0);
}

/// The balance: `0%`, `+25%`, `−40%`.
fn bal(v: f32, b: &mut String) {
    let r = (v * 100.0).round();
    if r == 0.0 {
        b.push_str("0%");
    } else if r < 0.0 {
        let _ = write!(b, "\u{2212}{:.0}%", -r);
    } else {
        let _ = write!(b, "+{r:.0}%");
    }
}

fn db(v: f32, b: &mut String) {
    modfx::db_pill(v, b);
}

fn deg(v: f32, b: &mut String) {
    modfx::signed_1(v, b);
    b.push('\u{b0}');
}

/// A frequency with its unit: `110 Hz`, `8.0 kHz`.
fn hz(v: f32, b: &mut String) {
    if v >= 1_000.0 {
        let _ = write!(b, "{:.1} kHz", v / 1_000.0);
    } else {
        let _ = write!(b, "{v:.0} Hz");
    }
}

/// [`hz`] for the glass's tabs and words.
pub(super) fn hz_words(v: f32, b: &mut String) {
    hz(v, b);
}

/// `120 Hz`, or off at the knob's foot.
fn mono_hz(v: f32, b: &mut String) {
    if v <= latitudo::MONO_OFF_HZ + 0.01 {
        b.push_str(frame::tr("st.off"));
    } else {
        hz(v, b);
    }
}

/// `12.0 ms`, or off at 0.
fn haas_ms(v: f32, b: &mut String) {
    if v <= 0.0 {
        b.push_str(frame::tr("st.off"));
    } else {
        controls::write_readout(v, "ms", b);
    }
}

/// Each knob's readout, by key.
fn pill_of(key: &str) -> fn(f32, &mut String) {
    match key {
        "mid" | "side" | "out" | "m_lo" | "m_hi" | "s_lo" | "s_hi" => db,
        "rot" => deg,
        "bal" => bal,
        "x_lo" | "x_hi" | "m_lo_f" | "m_hi_f" | "s_lo_f" | "s_hi_f" => hz,
        "mono" => mono_hz,
        "haas" => haas_ms,
        _ => pct,
    }
}

// ---- the face --------------------------------------------------------------------------

/// Everything the river draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    sr: f32,
) {
    let m = Map::window_of(body, WINDOW.0, WINDOW.1);
    let s = modfx::body(s).scaled(m.k);
    // The room from the theme as installed (Speculum's reason: the style a unit's frame
    // hands its body may carry a display's ground).
    let p = LatitudoPal::pick(&LATITUDO_ROOMS, &crate::kit::tokens::current());
    let ss = cantus_engine::fx::stereo::settings(host.spec());
    let now = ui.input(|i| i.time);
    st.river.heard(st.fresh, now);
    let mut hits = std::mem::take(&mut st.river.hits);
    with_brush(&ui.painter_at(body), |b| {
        b.rect(b.snap_rect(body), Fill::Solid(p.steel1));
        let rack = (p.steel0, p.steel1);
        steel(b, &m, &p, (0.0, TOP, WINDOW.0, BOT - TOP), 0.0, rack, 3);
        ears(b, &m, &p);
        plate(b, &m, &p, (30.0, 362.0, 804.0, 248.0));
        plate(b, &m, &p, (844.0, 328.0, 226.0, 282.0));
        printed(b, &s, &m, &p);
    });
    super::river_glass::show(host, st, ui, &s, &m, &p, &ss, tel, sr, &mut hits);
    for i in 0..KNOBS.len() {
        hits.knobs[i] = cell(host, ui, &s, &m, &p, &ss, i);
    }
    keys(host, ui, &s, &m, &p, &ss, &mut hits);
    let col = haas_line(&mut st.river, &ss, &p);
    with_brush(ui.painter(), |b| {
        let text = st.river.comb.as_ref().map_or("", |c| c.2.as_str());
        sans(11.5, col).put(
            b,
            &s,
            &m,
            (957.0, 597.0),
            206.0,
            Align2::CENTER_CENTER,
            Src::Str(text),
        );
    });
    st.river.hits = hits;
}

/// Haas's line under its keys — where a classic delay combs in mono, that the mono-safe
/// mode leaves it alone, or how to start — made into `river.comb` when it changes; its ink.
fn haas_line(river: &mut River, ss: &StereoSettings, p: &LatitudoInk) -> Color32 {
    let lang = crate::i18n::locale();
    // 0 off, 1 mono-safe, 2 + the frequency a classic delay combs from.
    let (code, col) = match ss.mono_comb_hz() {
        Some(f) => (2 + f.round() as u32, printed_ink(p, p.bad)),
        None if ss.haas_on() => (1, printed_ink(p, p.acc)),
        None => (0, printed_ink(p, p.dim)),
    };
    if river
        .comb
        .as_ref()
        .is_none_or(|c| c.0 != code || c.1 != lang)
    {
        let text = match code {
            0 => frame::tr("st.haas.off").to_owned(),
            1 => frame::tr("st.haas.safe_note").to_owned(),
            n => crate::i18n::tf("st.haas.comb", &[("hz", &(n - 2))]),
        };
        river.comb = Some((code, lang, text));
    }
    col
}

/// What is printed on the rack and the plates and does not move: the sections' names and
/// rules, the river's legend, Width's caption, the keys' captions.
fn printed(b: &mut Brush, s: &Style, m: &Map, p: &LatitudoInk) {
    let k = m.k;
    let head = title(
        b,
        s,
        m,
        p,
        (34.0, 60.0),
        0.0,
        Src::Key("face.latitudo.title"),
        p.acc,
    );
    // The legend on the river's heading row: orange, past the speakers; the streamlines —
    // where the board has it, or after a longer title.
    let ctx = b.ctx().clone();
    let words = sans(11.5, p.label);
    let lx = if head.is_positive() {
        (226.0f32).max((head.right() - m.p(0.0, 0.0).x) / k + 16.0)
    } else {
        226.0
    };
    b.rrect(m.r(lx, 51.0, 16.0, 9.0), k, Fill::Solid(p.acc2));
    words.put(
        b,
        s,
        m,
        (lx + 22.0, 60.0),
        260.0,
        Align2::LEFT_CENTER,
        Src::Key("face.latitudo.past"),
    );
    let past = text_w(&ctx, s, m, &words, Src::Key("face.latitudo.past"));
    let lx = lx + 22.0 + past + 18.0;
    for i in 0..3 {
        let y = 51.5 + i as f32 * 4.0;
        b.hline(
            m.p(lx, 0.0).x,
            m.p(lx + 16.0, 0.0).x,
            m.p(0.0, y).y,
            1.4 * k,
            p.acc,
        );
    }
    words.put(
        b,
        s,
        m,
        (lx + 22.0, 60.0),
        160.0,
        Align2::LEFT_CENTER,
        Src::Key("face.latitudo.panned"),
    );
    words.put(
        b,
        s,
        m,
        (680.0, 60.0),
        80.0,
        Align2::RIGHT_CENTER,
        Src::Key("st.tone_axis"),
    );
    title(
        b,
        s,
        m,
        p,
        (848.0, 60.0),
        218.0,
        Src::Key("st.card.scope"),
        p.acc,
    );
    // The deck.
    for ((x, y), w, key, tab) in [
        // Every section's name 18.5 over its knobs' names (their tops less 10.5): IMAGE's
        // gap, kept everywhere (check_titles: 0.5 em to the names' capitals).
        ((42.0, 376.5), 106.0, "fx.st.width", p.acc),
        ((176.0, 376.5), 262.0, "st.card.image", p.acc),
        ((462.0, 376.5), 362.0, "st.card.bands", p.acc),
        ((176.0, 501.5), 230.0, "st.card.mid_tone", p.acc),
        ((420.0, 501.5), 230.0, "st.card.side_tone", p.acc2),
        ((664.0, 501.5), 160.0, "st.card.mono", p.acc),
        ((856.0, 341.5), 202.0, "st.card.output", p.acc),
        ((856.0, 470.5), 202.0, "st.card.haas", p.acc),
    ] {
        title(b, s, m, p, (x, y), w, Src::Key(key), tab);
    }
    b.vline(
        m.p(162.0, 0.0).x,
        m.p(0.0, 366.0).y,
        m.p(0.0, 600.0).y,
        k,
        p.rule,
    );
    b.hline(
        m.p(176.0, 0.0).x,
        m.p(824.0, 0.0).x,
        m.p(0.0, 485.0).y,
        k,
        p.rule,
    );
    b.hline(
        m.p(856.0, 0.0).x,
        m.p(1058.0, 0.0).x,
        m.p(0.0, 454.0).y,
        k,
        p.rule,
    );
    sans(11.5, printed_ink(p, p.dim)).put(
        b,
        s,
        m,
        (98.0, 588.0),
        120.0,
        Align2::CENTER_CENTER,
        Src::Key("face.latitudo.every"),
    );
    words.put(
        b,
        s,
        m,
        (781.0, 520.0),
        96.0,
        Align2::CENTER_CENTER,
        Src::Key("fx.st.mono_slope"),
    );
    words.put(
        b,
        s,
        m,
        (991.0, 360.0),
        130.0,
        Align2::CENTER_CENTER,
        Src::Key("fx.st.listen"),
    );
}

/// Knob `i`'s cell as the board draws it: its name, the dial, its value in its well, the
/// modulation's marks; Haas's amount dimmed whole while it does nothing.
#[allow(clippy::too_many_arguments)]
fn knob_face(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LatitudoInk,
    kn: &Knob,
    st: KitState,
    l: &CellLook<'_>,
    dim: bool,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let off = dim || st.disabled;
    if let Some(label) = kn.label {
        let ink = if off { off_ink(p) } else { p.label };
        // Two points over the board's top + 10: «High»'s descender keeps 0.2 em from the
        // default's mark at 12 o'clock at every zoom (the display checker at 125 %).
        sans(11.5, ink).put(
            b,
            s,
            m,
            (kn.cx, kn.top + 8.0),
            72.0,
            Align2::CENTER_CENTER,
            Src::Key(label),
        );
    }
    let (cx, cy) = kn.c();
    let c = m.p(cx, cy);
    let hue = match kn.hue {
        Hue::Image => p.acc,
        Hue::Side => p.acc2,
    };
    let look = DialLook {
        v: kl.value,
        default: kl.default,
        hue,
        off,
        hot: st.hovered || st.active,
    };
    let numbers = kn.label.is_none().then_some(["0", "100", "200"]);
    dial(b, s, m, p, (c, kn.r), look, numbers);
    let size = if kn.label.is_none() { 16.0 } else { 12.0 };
    vwell(b, s, m, p, kn.well(), l.value, size, off);
    bd::marks(b, c, (kn.r + 10.0) * m.k, s, st, l);
}

/// Knob `i` on its parameter: the kit's cell with every gesture (drag, wheel, keys, typing,
/// reset, its menu, learn, modulation), one undo step per gesture; its help while pointed
/// at. Returns its rect on screen.
fn cell(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LatitudoInk,
    ss: &StereoSettings,
    i: usize,
) -> Rect {
    let kn = &KNOBS[i];
    let (x, y, w, h) = kn.rect();
    let r = m.r(x, y, w, h);
    let spec = host.spec();
    let Some(info) = spec.param(kn.key) else {
        return r;
    };
    let v = spec.get(kn.key);
    // Haas's amount is the mono-safe mode's own (today's rule: it takes a hand only there),
    // and does nothing while Haas is off: dimmed whole then.
    let amount = kn.key == "haas_amt";
    let safe = ss.haas_mode == HaasMode::MonoSafe;
    let enabled = !amount || safe;
    let dim = amount && !(safe && ss.haas_on());
    let paint = |b: &mut Brush, _rect: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        knob_face(b, s, m, p, kn, st, l, dim);
    };
    let pill = pill_of(kn.key);
    let mut c = bd::at(ui, r);
    let mut hovered = None;
    c.add_enabled_ui(enabled, |c| {
        let out = controls::Cell::param(info, v)
            .size(controls::Size::M)
            .format(&pill)
            .face(controls::Face {
                size: r.size() / s.k,
                value: WELLS[i],
                paint: &paint,
            })
            .show_in(c, s, host, kn.key);
        if let Some(v) = out.changed {
            host.set(kn.key, v, Some(kn.key));
        }
        if out.done {
            host.end_gesture();
        }
        if out.resp.hovered() && !out.resp.dragged() {
            hovered = Some(out.resp.clone());
        }
    });
    if amount && !enabled {
        let resp = ui.interact(r, ui.id().with("lat-amount-off"), Sense::hover());
        modfx::greyed_tip(ui, &resp, false, "fx.st.haas_amt", "st.greyed.amount");
    } else if hovered.is_some() {
        hint::set_text(
            ui.ctx(),
            frame::tr(info.label_key),
            frame::tr(kn.tip),
            Caps::PARAM,
        );
    }
    r
}

/// The keys whose learn offer is named by its tip (as Classic's segmented keys name theirs).
const TIP_NAMED: [&str; 3] = ["tone_slope", "mono_slope", "haas_mode"];

/// A bar of keys on one stepped parameter: each key sets `values[i]` (or, with `values`
/// `None`, a single key turns `key` on and off), one undo step; right-click learns it; its
/// help while pointed at. Writes the keys' screen rects into `out`.
#[allow(clippy::too_many_arguments)]
fn key_bar(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LatitudoInk,
    (x, y, w, h): (f32, f32, f32, f32),
    (cols, rows): (usize, usize),
    labels: &[Src<'_>],
    (key, values): (&'static str, Option<&[f32]>),
    size: f32,
    tips: &[&'static str],
    out: &mut [Rect],
) {
    let now = host.spec().get(key);
    let name = host
        .spec()
        .param(key)
        .map_or("", |i| frame::tr(i.label_key));
    // The learn offer's name: Classic's segmented keys offer theirs by the tip of the value
    // they hold, and a mapping keeps one name whichever face made it.
    let learn = if TIP_NAMED.contains(&key) {
        let at = (now.round().max(0.0) as usize).min(tips.len().saturating_sub(1));
        tips.get(at).map_or(name, |t| frame::tr(t))
    } else {
        name
    };
    let cells = key_cells(ui.ctx(), s, m, (x, y, w, h), (cols, rows), labels, size);
    let mut lit = [false; 4];
    let mut hover = None;
    for (i, &(bx, by, cw, ch)) in cells.iter().enumerate().take(4) {
        let rect = m.r(bx, by, cw, ch);
        if let Some(o) = out.get_mut(i) {
            *o = rect;
        }
        let on = match values {
            Some(vs) => (now - vs[i]).abs() < 0.5,
            None => now >= 0.5,
        };
        lit[i] = on;
        let resp = ui.interact(rect, ui.id().with(("lat-key", key, i)), Sense::click());
        let kind = if values.is_some() {
            egui::WidgetType::RadioButton
        } else {
            egui::WidgetType::Checkbox
        };
        resp.widget_info(|| egui::WidgetInfo::selected(kind, true, on, name));
        if resp.hovered() {
            hover = Some(i);
            let tip = tips.get(i).or(tips.first()).copied().unwrap_or("");
            hint::set_text(ui.ctx(), name, frame::tr(tip), Caps::NONE);
        }
        let learnt = controls::stepped_offer(ui, s, host, key, learn, &resp);
        if resp.clicked() && !learnt {
            match values {
                Some(vs) if !on => host.set(key, vs[i], None),
                Some(_) => {}
                None => host.set(key, if on { 0.0 } else { 1.0 }, None),
            }
        }
    }
    with_brush(ui.painter(), |b| {
        rocker(
            b,
            s,
            m,
            p,
            (x, y, w, h),
            (cols, rows),
            labels,
            &lit[..labels.len().min(4)],
            size,
            hover,
        );
    });
}

/// The face's keys: the shelves' slope on the river's heading row, the mono slope, Listen
/// and the polarity under the scope, Haas's mode.
#[allow(clippy::too_many_arguments)]
fn keys(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LatitudoInk,
    _ss: &StereoSettings,
    hits: &mut Hits,
) {
    key_bar(
        host,
        ui,
        s,
        m,
        p,
        (688.0, 46.0, 142.0, 21.0),
        (2, 1),
        &[Src::Key("st.slope.0"), Src::Key("st.slope.1")],
        ("tone_slope", Some(&[0.0, 1.0][..])),
        11.0,
        &["st.tone_slope_tip"],
        &mut hits.tone_slope,
    );
    key_bar(
        host,
        ui,
        s,
        m,
        p,
        (738.0, 532.0, 86.0, 52.0),
        (2, 2),
        &[
            Src::Str("6"),
            Src::Str("12"),
            Src::Str("24"),
            Src::Str("48"),
        ],
        ("mono_slope", Some(&[0.0, 1.0, 2.0, 3.0][..])),
        11.5,
        &["st.slope_tip"],
        &mut hits.mono_slope,
    );
    key_bar(
        host,
        ui,
        s,
        m,
        p,
        (923.0, 369.0, 135.0, 25.0),
        (3, 1),
        &[
            Src::Key("st.listen.0"),
            Src::Key("st.listen.1"),
            Src::Key("st.listen.2"),
        ],
        ("listen", Some(&[0.0, 1.0, 2.0][..])),
        11.0,
        &["st.listen.0_tip", "st.listen.1_tip", "st.listen.2_tip"],
        &mut hits.listen,
    );
    for (i, (key, label, tip)) in [
        ("swap", "st.pill.swap", "face.latitudo.swap_tip"),
        ("inv_l", "st.pill.inv_l", "face.latitudo.inv_tip"),
        ("inv_r", "st.pill.inv_r", "face.latitudo.inv_tip"),
    ]
    .into_iter()
    .enumerate()
    {
        key_bar(
            host,
            ui,
            s,
            m,
            p,
            (923.0 + i as f32 * 46.0, 402.0, 43.0, 25.0),
            (1, 1),
            &[Src::Key(label)],
            (key, None),
            11.0,
            &[tip],
            &mut hits.polarity[i..i + 1],
        );
    }
    key_bar(
        host,
        ui,
        s,
        m,
        p,
        (988.0, 488.0, 70.0, 78.0),
        (1, 3),
        &[
            Src::Key("st.haas.right"),
            Src::Key("st.haas.left"),
            Src::Key("st.haas.safe"),
        ],
        ("haas_mode", Some(&[0.0, 1.0, 2.0][..])),
        11.5,
        &["st.haas.right_tip", "st.haas.left_tip", "st.haas.safe_tip"],
        &mut hits.haas_mode,
    );
}
