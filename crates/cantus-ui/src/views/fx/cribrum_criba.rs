//! Cribrum as **the sieve** (round 51, sixth batch; ADR 0190's way; the approved board
//! `docs/round51/faces6/cribrum-A.png`, «Criba»): the glass at the top is *what passes* — the
//! music's spectrum as bars, lit where the filters let it through, under the response as it
//! is heard now (filled) and as it is set (dashed), each filter's handle on it. The three
//! movers stand in a column at the left — the LFO, the follower and the drawn curve — each its
//! picture over one bar and what it adds to the cutoff now, a lead from each to its row over
//! the response: the reach it gives filter A's cutoff (the LFO both ways, the follower and the
//! curve by their depth's sign), the sum the brighter row with a thread down to A's handle.
//! Under the glass the chosen mover's own settings and its depth onto the cutoff, the
//! resonance and the vowel; the deck shows both filters at once (A's Cutoff and Resonance the
//! heroes) and the output with the routing drawn.
//!
//! Every curve is the unit's own law (`cantus_dsp::cribrum::response`); the rows' dots, the
//! handles and the movers' readings are the telemetry's moved filters. Nothing animates on its
//! own: when nothing moves the face holds and asks for no frame (ADR 0192). The cards of before
//! stay as *Classic* in the ⋯ menu.

use super::super::board::{self as bd, Map, Words};
use super::super::host::FxHost;
use super::super::{controls, frame, modfx};
use super::{display, movement, State};
use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha, EXTREMES};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{CribrumInk, CribrumPal, CRIBRUM_ROOMS};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State as KitState, Style};
use cantus_dsp::cribrum::filter::{effective, Mode, MODELS};
use cantus_dsp::cribrum::modulation::Wave;
use cantus_dsp::cribrum::{t, CribrumSettings};
use cantus_dsp::modfx_clock::tel;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1120.0, 800.0);
/// How long the face may wait for the next movement before it rests (a large buffer's
/// blocks come a few frames apart).
const STALE_S: f64 = 0.25;

/// The glass (board): its frame, and the response's plot inside it.
pub(super) const GLASS: (f32, f32, f32, f32) = (312.0, 48.0, 794.0, 274.0);
pub(super) const PX0: f32 = 374.0;
pub(super) const PX1: f32 = 1092.0;
pub(super) const PY0: f32 = 180.0;
pub(super) const PY1: f32 = 296.0;
/// The reach rows' first baseline (board): one a mover, 15 apart; the sum 4 lower.
pub(super) const ROW_Y: f32 = 100.0;
/// The reach rows' step (board): half a point over the board's 15, each row's capitals half
/// an em under the one above.
pub(super) const ROW_STEP: f32 = 15.5;

/// The movers' modules (board): x, first y, width, height, the step down.
const MOD: (f32, f32, f32, f32, f32) = (14.0, 72.0, 252.0, 124.0, 130.0);

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    /// The glass, and the response's plot (20 Hz … 20 kHz across).
    pub glass: Rect,
    pub plot: Rect,
    /// The response's scale on the plot, dB at its top and its foot.
    pub dtop: f32,
    pub dbot: f32,
    /// The handles of filter A and B (B's `NOTHING`-far when off).
    pub handles: [Pos2; 2],
    /// The movers' modules: the LFO, the follower, the curve.
    pub movers: [Rect; 3],
    /// The deck's knobs and the output's, by [`DECK`]'s order.
    pub deck: [Rect; 12],
    /// The chosen mover's knobs (as many as it has) and its three depths.
    pub own: [Rect; 4],
    pub depth: [Rect; 3],
    /// The filters' keys: the model's menu, the slopes, the responses.
    pub model: [Rect; 2],
    pub slope: [[Rect; 2]; 2],
    pub mode: [[Rect; 6]; 2],
    /// The second filter's switch.
    pub b_on: Rect,
    /// The output's keys: the routing, the oversampling.
    pub route: [Rect; 2],
    pub os: [Rect; 3],
    /// The chosen mover's keys: the LFO's Free/Sync or the follower's Input/Sidechain; the
    /// LFO's seven waves or the curve's six segment shapes.
    pub pair: [Rect; 2],
    pub shapes: [Rect; 7],
    /// The curve's lane (its plot), when the curve is chosen.
    pub lane: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            glass: n,
            plot: n,
            dtop: 18.0,
            dbot: -36.0,
            handles: [Pos2::ZERO; 2],
            movers: [n; 3],
            deck: [n; 12],
            own: [n; 4],
            depth: [n; 3],
            model: [n; 2],
            slope: [[n; 2]; 2],
            mode: [[n; 6]; 2],
            b_on: n,
            route: [n; 2],
            os: [n; 3],
            pair: [n; 2],
            shapes: [n; 7],
            lane: n,
        }
    }
}

impl Hits {
    /// Where a frequency falls across the plot.
    pub fn x(&self, hz: f32) -> f32 {
        let u = (hz.clamp(F_LO, F_HI) / F_LO).ln() / (F_HI / F_LO).ln();
        self.plot.left() + u * self.plot.width()
    }
}

/// The frequency axis's ends.
pub(super) const F_LO: f32 = 20.0;
pub(super) const F_HI: f32 = 20_000.0;

/// What the face shows now (tests read it).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Now {
    /// The filters drawn as moved (the telemetry's), not as set.
    pub moved: bool,
    /// Filter A's cutoff where the handle and the sum's dot are drawn, Hz.
    pub a_cut: f32,
    /// The rows drawn with a reach, and the dots drawn on them (the sum's included).
    pub rows: usize,
    pub dots: usize,
    /// What each mover adds to the cutoff now, octaves (`None`: nothing moves).
    pub adds: [Option<f32>; 3],
    /// The spectrum's bars are drawn.
    pub bars: bool,
}

/// What the sieve remembers between frames.
#[derive(Debug, Default)]
pub struct Criba {
    pub hits: Hits,
    pub now: Now,
    /// A handle on the glass under way.
    pub(super) grab: Option<super::criba_glass::Grab>,
    /// What moved last frame — the cutoffs, the follower, the LFO's and the curve's phases,
    /// the spectrum's analysis — and when it last moved (seconds, the context's clock). The
    /// block count is no sign: a stopped song's units still run their blocks.
    heard: [f32; 6],
    moved_at: Option<f64>,
    /// The last telemetry that sounded and the cutoffs set then: what the movement shows
    /// in silence (the LFO the open editor's unit keeps turning moves nothing on screen
    /// once the sound has stopped).
    held: Option<(Box<[f32; 64]>, [f32; 2])>,
    /// How many analyses the spectrum has made (a new one moves the bars).
    spectra: u32,
    /// Words made from numbers each frame, into buffers kept here.
    pub(super) buf: String,
}

impl Criba {
    /// Something moves, or a handle is held: frames wanted.
    pub fn live(&self) -> bool {
        self.moved_at.is_some() || self.grab.is_some()
    }

    /// Note this frame's telemetry and analysis (`spectrum`: how many it has made) at `now`.
    fn heard(&mut self, tl: &[f32; 64], spectrum: f32, now: f64) {
        let at = [
            tl[t::CUT_A_L],
            tl[t::CUT_B_L],
            tl[t::ENV],
            tl[tel::PHASE_L],
            tl[t::CURVE_PHASE],
            spectrum,
        ];
        // Only what moves while sound passes: a free-running LFO keeps turning the cutoffs
        // in silence (the open editor's unit runs its blocks), and the face rests there
        // as every face does once the sound has stopped (ADR 0192; Flexus's `sounding`).
        if sounding(tl) && at != self.heard {
            self.heard = at;
            self.moved_at = Some(now);
        } else if self.moved_at.is_some_and(|t| now - t > STALE_S || now < t) {
            self.moved_at = None;
        }
    }
}

/// The readings the movement turns (the LFO's, the follower's, the curve's and what they
/// move): held through a silence.
const MOVING: [usize; 14] = [
    tel::PHASE_L,
    tel::PHASE_R,
    tel::MOD_L,
    tel::MOD_R,
    t::CUT_A_L,
    t::CUT_A_R,
    t::CUT_B_L,
    t::CUT_B_R,
    t::VOWEL_A,
    t::VOWEL_B,
    t::ENV,
    t::ENV_DB,
    t::CURVE_PHASE,
    t::CURVE,
];

/// Sound passes the unit (its blocks run and its input or output is above the floor).
fn sounding(tl: &[f32; 64]) -> bool {
    tl[tel::BLOCKS] > 0.0 && (tl[tel::IN_PEAK] > -150.0 || tl[tel::OUT_PEAK] > -150.0)
}

// ---- the painters ----------------------------------------------------------------------

pub(super) const BLACK: Color32 = EXTREMES[0];
pub(super) const WHITE: Color32 = EXTREMES[1];

/// The movement's amber on a plate: the glass's amber in the dark rooms, Paper's dark amber.
pub(super) fn mv(p: &CribrumInk) -> Color32 {
    if p.light {
        p.acc2
    } else {
        p.amber
    }
}

/// Filter A's cyan on a plate: the glass's cyan in the dark rooms, Paper's petrol.
pub(super) fn cy(p: &CribrumInk) -> Color32 {
    if p.light {
        p.acc
    } else {
        p.cyan
    }
}

/// A line of board points.
pub(super) fn hline(b: &mut Brush, m: &Map, (x0, x1, y): (f32, f32, f32), w: f32, c: Color32) {
    b.hline(m.p(x0, 0.0).x, m.p(x1, 0.0).x, m.p(0.0, y).y, w * m.k, c);
}

pub(super) fn vline(b: &mut Brush, m: &Map, (x, y0, y1): (f32, f32, f32), w: f32, c: Color32) {
    b.vline(m.p(x, 0.0).x, m.p(0.0, y0).y, m.p(0.0, y1).y, w * m.k, c);
}

/// The violet carbon weave (`Material::Carbon`) the plates stand on.
fn weave(b: &mut Brush, p: &CribrumInk, body: Rect) {
    b.rect(b.snap_rect(body), Fill::Solid(p.weave0));
    textures::lay(b, body, Tile::Carbon, p.weave1, 0.9);
}

/// A plate (`Plate::Card`) at board `(x, y, w, h)`: its shadow, its face lit from above, its
/// edge and a lit lip; `screws` at its corners.
pub(super) fn plate(
    b: &mut Brush,
    m: &Map,
    p: &CribrumInk,
    (x, y, w, h): (f32, f32, f32, f32),
    face: Color32,
    screws: bool,
) {
    let k = m.k;
    let r = 6.0 * k;
    b.rrect(
        m.r(x, y + 2.0, w, h),
        r,
        Fill::Solid(with_alpha(BLACK, p.shade)),
    );
    b.rrect(
        m.r(x, y, w, h),
        r,
        Fill::V(mix(face, WHITE, 0.05), mix(face, BLACK, 0.06)),
    );
    b.rrect_stroke(m.r(x, y, w, h), r, k, p.edge);
    hline(
        b,
        m,
        (x + 6.0, x + w - 6.0, y + 1.0),
        0.8,
        with_alpha(WHITE, if p.light { 0.6 } else { 0.10 }),
    );
    if screws {
        for (sx, sy) in [
            (x + 9.0, y + 9.0),
            (x + w - 9.0, y + 9.0),
            (x + 9.0, y + h - 9.0),
            (x + w - 9.0, y + h - 9.0),
        ] {
            part::screw(b, m.p(sx, sy), 3.4 * k, p.screw, WHITE, BLACK);
        }
    }
}

/// The phosphor glass at board `(x, y, w, h)`: a dark bezel, the glass lit from its top, one
/// sheen.
pub(super) fn glass(
    b: &mut Brush,
    m: &Map,
    p: &CribrumInk,
    (x, y, w, h): (f32, f32, f32, f32),
    r: f32,
    bezel: f32,
) {
    let k = m.k;
    b.rrect(
        m.r(x - bezel, y - bezel, w + 2.0 * bezel, h + 2.0 * bezel),
        (r + bezel - 1.0) * k,
        Fill::Solid(mix(p.plate, BLACK, if bezel > 3.0 { 0.55 } else { 0.5 })),
    );
    b.rrect(m.r(x, y, w, h), r * k, Fill::V(p.glass_hi, p.glass));
    b.rrect(
        m.r(x, y, w, h * 0.35),
        r * k,
        Fill::V(with_alpha(WHITE, 0.03), with_alpha(WHITE, 0.0)),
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

/// The board's sans at 600.
pub(super) fn strong(size: f32, color: Color32) -> Words {
    Words::new(size, color).strong()
}

/// The board's mono (500).
pub(super) fn mono(size: f32, color: Color32) -> Words {
    let mut w = Words::new(size, color).mono_strong();
    w.size = size;
    w
}

/// The board's condensed capitals at 600, `track` of their size apart.
pub(super) fn cond(size: f32, color: Color32, track: f32) -> Words {
    let mut w = Words::new(size, color).caps(size * track);
    w.face = Some((Weight::SemiBold, true));
    w
}

/// A section's name (`Plate::Legend`): the accent bar, condensed capitals, a printed rule to
/// the section's end at `x + w` (none when `w` is 0). Where the words end (board x).
#[allow(clippy::too_many_arguments)]
pub(super) fn title(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CribrumInk,
    (x, y): (f32, f32),
    w: f32,
    src: Src<'_>,
    tab: Color32,
) -> f32 {
    b.rrect(m.r(x, y - 10.0, 3.0, 12.0), 1.2 * m.k, Fill::Solid(tab));
    let words = cond(12.0, p.legend, 0.12);
    let tw = text_w(b.ctx(), s, m, &words, src);
    let room = if w > 0.0 { w - 9.0 } else { tw + 8.0 };
    words.put(b, s, m, (x + 9.0, y), room, Align2::LEFT_CENTER, src);
    let end = x + 9.0 + tw.min(room);
    if w > 0.0 && end + 9.0 < x + w {
        hline(b, m, (end + 9.0, x + w, y - 4.0), 1.0, p.rule);
    }
    end
}

/// A legend over a control: condensed capitals at 600.
pub(super) fn legend(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    (x, y): (f32, f32),
    w: f32,
    ink: Color32,
    src: Src<'_>,
) {
    cond(11.5, ink, 0.10).put(b, s, m, (x, y), w, Align2::LEFT_CENTER, src);
}

/// A value as the board prints it: the number in the mono, its unit 3.5 points after it in
/// the sans, dimmer; `align` places the pair about `x`. Where it ends (board x).
#[allow(clippy::too_many_arguments)]
pub(super) fn value(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    (x, y): (f32, f32),
    text: &str,
    size: f32,
    (ink, unit_ink): (Color32, Color32),
    align: egui::Align,
) -> f32 {
    let (num, unit) = bd::split(text);
    let ctx = b.ctx().clone();
    let nw = mono(size, ink);
    let uw = sans(11.0, unit_ink);
    let a = text_w(&ctx, s, m, &nw, Src::Str(num));
    let z = if unit.is_empty() {
        0.0
    } else {
        3.5 + text_w(&ctx, s, m, &uw, Src::Str(unit))
    };
    let x0 = match align {
        egui::Align::Min => x,
        egui::Align::Center => x - (a + z) * 0.5,
        egui::Align::Max => x - (a + z),
    };
    nw.put(
        b,
        s,
        m,
        (x0, y),
        a + 4.0,
        Align2::LEFT_CENTER,
        Src::Str(num),
    );
    if !unit.is_empty() {
        uw.put(
            b,
            s,
            m,
            (x0 + a + 3.5, y),
            z + 4.0,
            Align2::LEFT_CENTER,
            Src::Str(unit),
        );
    }
    x0 + a + z
}

/// A disabled control's words: as dim as 4.5:1 lets them be on its plate — the plate as
/// lit as its light makes it, too (the cards' tops read a little lighter than `plate`), and
/// the movement's cards and the plates' shaded feet (a knob's value sits low on them).
pub(super) fn off_ink(p: &CribrumInk, ground: Color32) -> Color32 {
    let lit = mix(p.plate, WHITE, 0.08);
    let feet = [mix(p.plate2, BLACK, 0.08), mix(p.mod_card, BLACK, 0.08)];
    crate::kit::color::ensure_contrast_all(
        p.off,
        &[
            ground, p.plate, p.plate2, lit, p.mod_card, p.mod_sel, feet[0], feet[1],
        ],
        4.6,
    )
}

/// A lamp: lit, a glow round a bright core; dark, a pit in the plate.
pub(super) fn lamp(b: &mut Brush, m: &Map, p: &CribrumInk, c: Pos2, on: bool, col: Color32) {
    let k = m.k;
    if on {
        b.radial(
            Rect::from_center_size(c, egui::Vec2::splat(16.0 * k)),
            c,
            egui::Vec2::splat(7.0 * k),
            &[(0.0, with_alpha(col, 0.55)), (1.0, with_alpha(col, 0.0))],
            8,
        );
        b.circle(
            c,
            3.4 * k,
            Fill::V(mix(col, WHITE, 0.55), mix(col, BLACK, 0.3)),
        );
    } else {
        b.circle(c, 3.2 * k, Fill::Solid(mix(p.plate, BLACK, 0.55)));
        b.circle_stroke(c, 3.2 * k, 0.5 * k, BLACK);
    }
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

/// How a knob is drawn this frame.
#[derive(Copy, Clone, Debug)]
pub(super) struct KnobLook {
    pub v: f32,
    pub default: f32,
    pub acc: Color32,
    pub off: bool,
    pub hot: bool,
}

/// Today's cap as the board draws it, `r` board points at `c` (screen): a lilac track ring
/// over 270°, the kit's notch at the default (where it is no end), the value's arc from the
/// default in `acc`, a spun dark cap with a knurled edge and a black pointer; a dimmed knob
/// keeps its ring.
pub(super) fn knob(b: &mut Brush, m: &Map, p: &CribrumInk, c: Pos2, r: f32, d: KnobLook) {
    let k = m.k;
    let off = d.off;
    let track = if off {
        mix(p.track, p.plate, 0.3)
    } else {
        p.track
    };
    b.arc(
        c,
        r * k,
        part::ang(0.0),
        part::ang(1.0),
        3.6 * k,
        track,
        true,
    );
    if d.default > 0.001 && d.default < 0.999 {
        let a = part::ang(d.default);
        b.segment(
            part::at(c, (r + 3.5) * k, a),
            part::at(c, (r + 9.0) * k, a),
            2.2 * k,
            if off { off_ink(p, p.plate) } else { p.ink },
            false,
        );
    }
    if !off && (d.v - d.default).abs() > 1e-3 {
        b.arc(
            c,
            r * k,
            part::ang(d.v.min(d.default)),
            part::ang(d.v.max(d.default)),
            3.6 * k,
            d.acc,
            true,
        );
    }
    if d.hot && !off {
        b.circle_stroke(c, (r + 5.0) * k, k, with_alpha(d.acc, 0.35));
    }
    let rr = (r - 5.5) * k;
    part::round_shadow(b, c + vec2(0.0, 1.5 * k), rr, 2.2 * k, BLACK, 0.5);
    let body = if off {
        mix(p.disc, p.plate, 0.4)
    } else {
        p.disc
    };
    disc(
        b,
        c,
        rr,
        c + vec2(-0.2 * rr, -0.36 * rr),
        1.6 * rr,
        &[
            (0.0, mix(body, WHITE, 0.18)),
            (0.75, body),
            (1.0, mix(body, BLACK, 0.4)),
        ],
    );
    let n = (rr / k * 2.2) as usize;
    let knurl = with_alpha(BLACK, 0.45);
    for i in 0..n {
        let a = std::f32::consts::TAU * i as f32 / n as f32;
        b.segment(
            part::at(c, rr * 0.86, a),
            part::at(c, rr - 0.6 * k, a),
            0.6 * k,
            knurl,
            false,
        );
    }
    for j in 1..4 {
        b.circle_stroke(
            c,
            rr * (0.2 + 0.18 * j as f32),
            0.5 * k,
            with_alpha(WHITE, 0.07),
        );
    }
    b.circle_stroke(c, rr, 0.9 * k, with_alpha(p.rim, 0.7));
    let a = part::ang(d.v);
    let ptr = if off {
        mix(BLACK, p.disc, 0.6)
    } else {
        mix(BLACK, p.disc, 0.06)
    };
    b.segment(
        part::at(c, rr * 0.18, a),
        part::at(c, rr * 0.88, a),
        (rr / k * 0.13).max(2.0) * k,
        ptr,
        false,
    );
}

/// A segmented choice at board `(x, y, w, h)` as the board draws it: lit lamp keys, the
/// chosen one in the key's cyan; `dis` keys dimmed; `hover` lifts one a little.
#[allow(clippy::too_many_arguments)]
pub(super) fn seg(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CribrumInk,
    (x, y, w, h): (f32, f32, f32, f32),
    labels: &[Src<'_>],
    chosen: Option<usize>,
    dis: &[bool],
    hover: Option<usize>,
) {
    let k = m.k;
    let n = labels.len().max(1);
    let cw = w / n as f32;
    // The words at the board's 12, never set smaller to fit.
    let size = 12.0;
    let frame_ink = mix(p.key, BLACK, if p.light { 0.02 } else { 0.25 });
    b.rrect(m.r(x, y, w, h), 4.0 * k, Fill::Solid(frame_ink));
    b.rrect_stroke(m.r(x, y, w, h), 4.0 * k, 0.8 * k, p.edge);
    for (i, lab) in labels.iter().enumerate() {
        let kx = x + i as f32 * cw;
        let base = y + h * 0.5 + size * 0.36;
        if chosen == Some(i) {
            b.rrect(
                m.r(kx + 2.0, y + 2.0, cw - 4.0, h - 4.0),
                3.0 * k,
                Fill::V(mix(p.key_on, WHITE, 0.15), p.key_on),
            );
            if p.glow > 0.0 {
                b.rrect_stroke(
                    m.r(kx + 1.0, y + 1.0, cw - 2.0, h - 2.0),
                    4.0 * k,
                    3.0 * k,
                    with_alpha(p.key_on, 0.25),
                );
            }
            strong(size, p.key_on_ink).put(
                b,
                s,
                m,
                (kx + cw * 0.5, base),
                cw - 4.0,
                Align2::CENTER_CENTER,
                *lab,
            );
        } else {
            if i > 0 && chosen != Some(i - 1) {
                vline(b, m, (kx, y + 6.0, y + h - 6.0), 0.8, p.rule);
            }
            if hover == Some(i) {
                b.rrect(
                    m.r(kx + 2.0, y + 2.0, cw - 4.0, h - 4.0),
                    3.0 * k,
                    Fill::Solid(with_alpha(WHITE, if p.light { 0.35 } else { 0.06 })),
                );
            }
            let off = dis.get(i).copied().unwrap_or(false);
            let ink = if off {
                off_ink(p, frame_ink)
            } else {
                p.key_ink
            };
            sans(size, ink).put(
                b,
                s,
                m,
                (kx + cw * 0.5, base),
                cw - 4.0,
                Align2::CENTER_CENTER,
                *lab,
            );
        }
    }
}

/// A picture key (a response, a wave, a segment's shape) at board `(x, y, w, h)`: the chosen
/// one lit on the key's cyan; its picture's ink.
pub(super) fn picture_key(
    b: &mut Brush,
    m: &Map,
    p: &CribrumInk,
    (x, y, w, h): (f32, f32, f32, f32),
    on: bool,
    off: bool,
    hover: bool,
) -> Color32 {
    let k = m.k;
    let r = m.r(x, y, w, h);
    let mut face = if on {
        mix(p.key_on, p.plate, 0.55)
    } else {
        p.key
    };
    if hover && !on && !off {
        face = mix(face, WHITE, if p.light { 0.4 } else { 0.06 });
    }
    b.rrect(r, 3.0 * k, Fill::Solid(face));
    b.rrect_stroke(
        r,
        3.0 * k,
        if on { 1.2 } else { 0.8 } * k,
        if on { p.key_on } else { p.edge },
    );
    if off {
        off_ink(p, face)
    } else if on {
        p.ink
    } else {
        p.acc
    }
}

/// A response's shape on its key: the state-variable's at 1 kHz (the vowel: its formants).
pub(super) fn mode_glyph(b: &mut Brush, r: Rect, mode: Mode, ink: Color32, w: f32) {
    use cantus_dsp::cribrum::filter::Voice;
    use cantus_dsp::cribrum::response;
    const M: usize = 33;
    let v = Voice {
        model: cantus_dsp::va::filter::Model::Svf,
        mode,
        slope24: false,
        cut: 1_000.0,
        res: match mode {
            Mode::Vowel => 0.4,
            Mode::Peak => 0.85,
            _ => 0.55,
        },
        vowel: 0.0,
        ..Voice::default()
    };
    let (lo, hi) = (60.0f32, 16_000.0f32);
    let pts: Vec<Pos2> = (0..M)
        .map(|j| {
            let u = j as f32 / (M - 1) as f32;
            let hz = lo * (hi / lo).powf(u);
            let db = (20.0 * response::response(&v, hz, 48_000.0).abs().max(1e-6).log10()) as f32;
            let vv = ((db + 30.0) / 42.0).clamp(0.0, 1.0);
            pos2(r.left() + r.width() * u, r.bottom() - r.height() * vv)
        })
        .collect();
    b.polyline(&pts, w, ink);
}

/// A menu box at board `(x, y, w, h)`: a well with its word and a chevron.
#[allow(clippy::too_many_arguments)]
pub(super) fn menu_face(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CribrumInk,
    (x, y, w, h): (f32, f32, f32, f32),
    text: Src<'_>,
    off: bool,
    hot: bool,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    part::well(b, r, 3.0 * k, p.well, p.well_edge, WHITE, k);
    if hot && !off {
        b.rrect_stroke(r, 3.0 * k, k, with_alpha(p.acc, 0.6));
    }
    let ink = if off { off_ink(p, p.well) } else { p.ink };
    sans(12.5, ink).put(
        b,
        s,
        m,
        (x + 9.0, y + h * 0.5 + 12.5 * 0.36),
        w - 30.0,
        Align2::LEFT_CENTER,
        text,
    );
    let (cx, cy) = (x + w - 12.0, y + h * 0.5);
    b.polyline(
        &[
            m.p(cx - 4.0, cy - 2.0),
            m.p(cx, cy + 2.5),
            m.p(cx + 4.0, cy - 2.0),
        ],
        1.5 * k,
        if off { off_ink(p, p.well) } else { p.dim },
    );
}

// ---- the readouts' words ---------------------------------------------------------------

/// `v` with `dec` decimals, a true minus (U+2212) when it is below zero.
pub(super) fn signed(v: f32, dec: usize, b: &mut String) {
    let p = 10f32.powi(dec as i32);
    let r = (v * p).round() / p;
    if r < 0.0 {
        let _ = write!(b, "\u{2212}{:.*}", dec, -r);
    } else {
        let _ = write!(b, "{:.*}", dec, r.abs());
    }
}

fn hz(v: f32, b: &mut String) {
    controls::write_readout(v, "Hz", b);
}

fn pct(v: f32, b: &mut String) {
    signed(v * 100.0, 0, b);
    b.push('%');
}

fn db(v: f32, b: &mut String) {
    modfx::db_pill(v, b);
}

fn range_db(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.0} dB");
}

fn ms(v: f32, b: &mut String) {
    controls::write_readout(v, "ms", b);
}

/// Octaves either way: their sign always («+0.50 oct», «−1.60 oct»; 0 bare).
fn oct(v: f32, b: &mut String) {
    if (v * 100.0).round() > 0.0 {
        b.push('+');
    }
    signed(v, 2, b);
    b.push_str(" oct");
}

fn plain(v: f32, b: &mut String) {
    signed(v, 2, b);
}

/// Each knob's readout, by key.
pub(super) fn pill_of(key: &str) -> fn(f32, &mut String) {
    match key {
        "a.cut" | "b.cut" => hz,
        "a.drive" | "b.drive" | "out" | "env.gain" => db,
        "a.vowel" | "b.vowel" => super::vowel_pill,
        "env.range" => range_db,
        "env.att" | "env.rel" | "cur.smooth" => ms,
        "lfo.div" | "cur.div" => super::div_pill,
        "lfo.rate" => modfx::hz_pill,
        "lfo.phase" | "lfo.stereo" => modfx::deg_pill,
        "spread" | "lfo.cut" | "env.cut" | "cur.cut" => oct,
        "lfo.vowel" | "env.vowel" | "cur.vowel" => plain,
        _ => pct,
    }
}

// ---- the knobs -------------------------------------------------------------------------

/// A knob of the face where the board draws it (`cell` in
/// `tools/design/r51faces6/cribrum.py`): its name's baseline at `top + 11`, its centre
/// `top + 28 + r` down, its value's baseline `r + 19` under the centre.
#[derive(Copy, Clone, Debug)]
pub(super) struct Kn {
    pub key: &'static str,
    pub cx: f32,
    pub top: f32,
    pub r: f32,
    pub label: &'static str,
    pub lsize: f32,
    /// Its arc in the movement's amber (the depths), else the filters' cyan.
    pub moves: bool,
}

const fn kn(key: &'static str, cx: f32, top: f32, r: f32, label: &'static str) -> Kn {
    Kn {
        key,
        cx,
        top,
        r,
        label,
        lsize: 12.0,
        moves: false,
    }
}

impl Kn {
    /// Its centre (board).
    pub fn c(&self) -> (f32, f32) {
        (self.cx, self.top + 28.0 + self.r)
    }

    /// Its cell (board): from its name to under its value.
    pub fn rect(&self) -> (f32, f32, f32, f32) {
        let hw = (self.r + 10.0).max(36.0);
        let (_, cy) = self.c();
        (
            self.cx - hw,
            self.top,
            2.0 * hw,
            cy + self.r + 25.0 - self.top,
        )
    }
}

/// The deck's knobs: filter A's (Cutoff and Resonance the heroes), filter B's, the output's.
pub(super) const DECK: [Kn; 12] = [
    // The heroes' names on one line, their capitals 10 under their plate's edge (the
    // board's 474 put Cutoff's at the edge's 2): 3 points less radius than the board's
    // gives the room, Cutoff's value 11 over the plate's foot.
    Kn {
        lsize: 13.0,
        ..kn("a.cut", 394.0, 482.0, 39.0, "fx.cribrum.cut")
    },
    Kn {
        lsize: 13.0,
        ..kn("a.res", 524.0, 482.0, 32.0, "fx.cribrum.res")
    },
    kn("a.drive", 644.0, 502.0, 22.0, "fx.cribrum.drive"),
    kn("a.vowel", 738.0, 502.0, 22.0, "fx.cribrum.vowel"),
    kn("b.cut", 378.0, 654.0, 22.0, "fx.cribrum.cut"),
    kn("b.res", 468.0, 654.0, 22.0, "fx.cribrum.res"),
    kn("b.drive", 558.0, 654.0, 22.0, "fx.cribrum.drive"),
    kn("b.vowel", 648.0, 654.0, 22.0, "fx.cribrum.vowel"),
    kn("b.track", 738.0, 654.0, 22.0, "fx.cribrum.b.track"),
    kn("mix", 1044.0, 512.0, 21.0, "fx.cribrum.mix"),
    kn("spread", 872.0, 658.0, 21.0, "fx.cribrum.spread.short"),
    kn("out", 1044.0, 658.0, 21.0, "fx.cribrum.out"),
];

/// The chosen mover's own knobs at 76-point steps from `x0` (board), the panel's top 358.
pub(super) fn own_knobs(source: usize, synced: bool) -> ([Kn; 4], usize) {
    let at = |i: usize, key: &'static str, label: &'static str, x0: f32| {
        kn(key, x0 + i as f32 * 76.0, 358.0, 20.0, label)
    };
    match source {
        0 => (
            [
                if synced {
                    at(0, "lfo.div", "modfx.p.div", 564.0)
                } else {
                    at(0, "lfo.rate", "modfx.p.rate", 564.0)
                },
                at(1, "lfo.phase", "fx.cribrum.lfo.phase", 564.0),
                at(2, "lfo.stereo", "fx.cribrum.lfo.stereo", 564.0),
                at(3, "lfo.edge", "modfx.p.edge", 564.0),
            ],
            4,
        ),
        1 => (
            [
                at(0, "env.att", "fx.cribrum.env.att", 564.0),
                at(1, "env.rel", "fx.cribrum.env.rel", 564.0),
                at(2, "env.gain", "fx.cribrum.env.gain", 564.0),
                at(3, "env.range", "fx.cribrum.env.range", 564.0),
            ],
            4,
        ),
        _ => {
            let a = at(0, "cur.div", "fx.cribrum.cur.div", 704.0);
            let b = at(1, "cur.smooth", "fx.cribrum.cur.smooth", 704.0);
            ([a, b, a, b], 2)
        }
    }
}

/// The chosen mover's depths onto the cutoff, the resonance and the vowel.
pub(super) fn depth_knobs(source: usize) -> [Kn; 3] {
    let keys = movement::DEPTHS[source.min(2)];
    let labels = [
        "cribrum.target.cut",
        "cribrum.target.res",
        "cribrum.target.vowel",
    ];
    std::array::from_fn(|i| Kn {
        moves: true,
        ..kn(keys[i], 888.0 + i as f32 * 78.0, 358.0, 20.0, labels[i])
    })
}

/// The foot of a cell, where its value is printed and typed: its last 20 points, across it.
fn foot(r: Rect, s: &Style) -> Rect {
    Rect::from_min_max(pos2(r.left(), r.bottom() - 20.0 * s.k), r.max)
}

/// A knob's cell as the board draws it: its name, the knob, its value; the modulation's
/// marks.
#[allow(clippy::too_many_arguments)]
fn knob_face(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CribrumInk,
    kn: &Kn,
    st: KitState,
    l: &CellLook<'_>,
    dim: bool,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let off = dim || st.disabled;
    let ground = p.plate;
    let label = if off { off_ink(p, ground) } else { p.label };
    sans(kn.lsize, label).put(
        b,
        s,
        m,
        (kn.cx, kn.top + 11.0),
        80.0,
        Align2::CENTER_CENTER,
        Src::Key(kn.label),
    );
    let (cx, cy) = kn.c();
    let c = m.p(cx, cy);
    let look = KnobLook {
        v: kl.value,
        default: kl.default,
        acc: if kn.moves { mv(p) } else { p.acc },
        off,
        hot: st.hovered || st.active,
    };
    knob(b, m, p, c, kn.r, look);
    let ink = if off { off_ink(p, ground) } else { p.ink };
    let unit = if off { ink } else { p.dim };
    value(
        b,
        s,
        m,
        (cx, cy + kn.r + 19.0),
        l.value,
        12.5,
        (ink, unit),
        egui::Align::Center,
    );
    bd::marks(b, c, (kn.r + 6.0) * m.k, s, st, l);
}

/// A knob on its parameter: the kit's cell with every gesture (drag, wheel, keys, typing,
/// reset, its menu, learn, modulation), one undo step per gesture; `enabled` false draws it
/// dimmed and takes no hand, `why` its help then. Returns its rect on screen.
#[allow(clippy::too_many_arguments)]
pub(super) fn cell(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CribrumInk,
    kn: &Kn,
    enabled: bool,
    why: Option<&'static str>,
) -> Rect {
    let (x, y, w, h) = kn.rect();
    let r = m.r(x, y, w, h);
    let spec = host.spec();
    let Some(info) = spec.param(kn.key) else {
        return r;
    };
    let v = spec.get(kn.key);
    let paint = |b: &mut Brush, _rect: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        knob_face(b, s, m, p, kn, st, l, !enabled);
    };
    let pill = pill_of(kn.key);
    let mut c = bd::at(ui, r);
    c.add_enabled_ui(enabled, |c| {
        let out = controls::Cell::param(info, v)
            .size(controls::Size::M)
            .format(&pill)
            .face(controls::Face {
                size: r.size() / s.k,
                value: foot,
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
    if !enabled {
        let resp = ui.interact(r, ui.id().with(("criba-off", kn.key)), Sense::hover());
        if resp.hovered() {
            if let Some(why) = why {
                super::idle_why(ui, info.label_key, why);
            }
        }
    }
    r
}

// ---- the face --------------------------------------------------------------------------

/// Everything the sieve draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tl: &[f32; 64],
    cs: &CribrumSettings,
) {
    let m = Map::window_of(body, WINDOW.0, WINDOW.1);
    let s = modfx::body(s).scaled(m.k);
    // The room from the theme as installed (the style a unit's frame hands its body may
    // carry a display's ground).
    let p = CribrumPal::pick(&CRIBRUM_ROOMS, &crate::kit::tokens::current());
    st.source = st.source.min(2);
    st.filter = st.filter.min(1);
    // What sounded last, held through a silence (and the live numbers before any sound):
    // the movement's readings only — what a knob sets still shows at once, the held cutoffs
    // following the set ones by the octaves they were moved.
    let cuts = [cs.a.cut, cs.b.cut];
    if sounding(tl) || st.criba.held.is_none() {
        match st.criba.held.as_mut() {
            Some((h, c)) => {
                **h = *tl;
                *c = cuts;
            }
            None => st.criba.held = Some((Box::new(*tl), cuts)),
        }
    }
    let mut shown = *tl;
    if let (false, Some((h, c))) = (sounding(tl), st.criba.held.as_ref()) {
        for i in MOVING {
            shown[i] = h[i];
        }
        for (i, f) in [
            (t::CUT_A_L, 0),
            (t::CUT_A_R, 0),
            (t::CUT_B_L, 1),
            (t::CUT_B_R, 1),
        ] {
            shown[i] = h[i] * cuts[f] / c[f].max(1.0);
        }
    }
    let tl = &shown;
    st.trail.push(tl);
    let before = st.view.analysed;
    display::update_spectrum(&mut st.view, host.pairs(), host.sample_rate());
    if st.view.analysed != before {
        st.criba.spectra = st.criba.spectra.wrapping_add(1);
    }
    let now = ui.input(|i| i.time);
    let spectra = st.criba.spectra as f32;
    st.criba.heard(tl, spectra, now);
    let mut hits = std::mem::take(&mut st.criba.hits);
    with_brush(&ui.painter_at(body), |b| {
        weave(b, &p, body);
        printed(b, &s, &m, &p, st.source);
    });
    super::criba_glass::show(host, st, ui, &s, &m, &p, tl, &mut hits);
    movers(st, ui, &s, &m, &p, tl, cs, &mut hits);
    settings(host, st, ui, &s, &m, &p, tl, &mut hits);
    deck(host, st, ui, &s, &m, &p, &mut hits);
    output(host, ui, &s, &m, &p, &mut hits);
    st.criba.hits = hits;
}

/// What is printed on the weave and the plates and does not move: the column's name, the
/// plates of the settings, the deck and the output.
fn printed(b: &mut Brush, s: &Style, m: &Map, p: &CribrumInk, source: usize) {
    // The column's name stands on the weave: a patch of its ground under the words, so the
    // weave's edges (strong in Paper) do not run through them.
    let tw = text_w(
        b.ctx(),
        s,
        m,
        &cond(12.0, p.legend, 0.12),
        Src::Key("cribrum.card.movement"),
    );
    b.rrect(
        m.r(21.0, 52.0, tw + 8.0, 18.0),
        3.0 * m.k,
        Fill::Solid(p.weave0),
    );
    title(
        b,
        s,
        m,
        p,
        (16.0, 62.0),
        248.0,
        Src::Key("cribrum.card.movement"),
        mv(p),
    );
    plate(b, m, p, (312.0, 334.0, 794.0, 124.0), p.plate2, false);
    title(
        b,
        s,
        m,
        p,
        (324.0, 354.0),
        470.0,
        Src::Key(movement::SOURCES[source.min(2)].0),
        mv(p),
    );
    vline(b, m, (842.0, 346.0, 446.0), 1.0, p.rule);
    legend(
        b,
        s,
        m,
        (856.0, 354.0),
        236.0,
        p.legend,
        Src::Key("cribrum.depth"),
    );
    plate(b, m, p, (14.0, 472.0, 786.0, 146.0), p.plate, true);
    plate(b, m, p, (14.0, 624.0, 786.0, 146.0), p.plate, true);
    plate(b, m, p, (808.0, 472.0, 298.0, 298.0), p.plate, true);
    title(
        b,
        s,
        m,
        p,
        (28.0, 496.0),
        230.0,
        Src::Key("cribrum.card.filter_a"),
        p.acc,
    );
    // Filter B's name: its rule stops short of its switch and goes on after it.
    let end = title(
        b,
        s,
        m,
        p,
        (28.0, 648.0),
        0.0,
        Src::Key("cribrum.card.filter_b"),
        p.acc,
    );
    if end + 9.0 < 124.0 {
        hline(b, m, (end + 9.0, 124.0, 644.0), 1.0, p.rule);
    }
    hline(b, m, (234.0, 258.0, 644.0), 1.0, p.rule);
    title(
        b,
        s,
        m,
        p,
        (822.0, 496.0),
        270.0,
        Src::Key("cribrum.card.output"),
        p.acc,
    );
    for (y, key) in [(524.0, "fx.cribrum.route"), (612.0, "fx.cribrum.os")] {
        legend(b, s, m, (824.0, y), 156.0, p.dim, Src::Key(key));
    }
}

/// A depth as the module's head prints it: one decimal, two when the second counts; the
/// LFO's both ways (±).
fn depth_words(v: f32, both: bool, out: &mut String) {
    let two = ((v * 100.0).round() as i32) % 10 != 0;
    let dec = if two { 2 } else { 1 };
    if both {
        out.push('\u{b1}');
        let _ = write!(out, "{:.*}", dec, v.abs());
    } else if v > 0.0 {
        out.push('+');
        let _ = write!(out, "{v:.dec$}");
    } else {
        signed(v, dec, out);
    }
    out.push_str(" oct");
}

/// The cycles of the LFO in one bar (of four beats) as drawn on its strip.
pub(super) fn lfo_cycles(cs: &CribrumSettings, tempo: f32) -> f64 {
    let l = &cs.lfo;
    let c = if l.synced {
        4.0 / l.beats.max(1e-3)
    } else {
        f64::from(l.rate_hz) * 4.0 * 60.0 / f64::from(tempo.max(1.0))
    };
    c.clamp(0.25, 32.0)
}

/// A cubic Bézier from `a` to `d` through the handles `b` and `c` (board), as screen points.
fn bezier(m: &Map, a: (f32, f32), b: (f32, f32), c: (f32, f32), d: (f32, f32)) -> Vec<Pos2> {
    (0..=24)
        .map(|i| {
            let t = i as f32 / 24.0;
            let u = 1.0 - t;
            let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
            m.p(
                w[0] * a.0 + w[1] * b.0 + w[2] * c.0 + w[3] * d.0,
                w[0] * a.1 + w[1] * b.1 + w[2] * c.1 + w[3] * d.1,
            )
        })
        .collect()
}

/// The leads' inks: the chosen mover's, the others'.
pub(super) fn lead_ink(p: &CribrumInk, chosen: bool) -> Color32 {
    match (p.light, chosen) {
        (false, true) => p.amber,
        (false, false) => p.amber_dim,
        (true, true) => crate::kit::color::shade(p.acc2, -0.06),
        (true, false) => crate::kit::color::shade(p.acc2, -0.03),
    }
}

/// The three movers in their column, each a module: lamp and name, its depth onto the
/// cutoff, how it is set, its picture over one bar on a phosphor strip with the playhead,
/// what it adds now; a click chooses it. Their leads into the glass, to their rows.
#[allow(clippy::too_many_arguments)]
fn movers(
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CribrumInk,
    tl: &[f32; 64],
    cs: &CribrumSettings,
    hits: &mut Hits,
) {
    let (x, y0, w, h, step) = MOD;
    for i in 0..3 {
        let y = y0 + i as f32 * step;
        let r = m.r(x, y, w, h);
        hits.movers[i] = r;
        let resp = ui.interact(r, ui.id().with(("criba-mover", i)), Sense::click());
        resp.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::RadioButton,
                true,
                st.source == i,
                frame::tr(movement::SOURCES[i].0),
            )
        });
        if resp.clicked() {
            st.source = i;
        }
        if resp.hovered() {
            hint::set_text(
                ui.ctx(),
                frame::tr(movement::SOURCES[i].0),
                frame::tr("face.cribrum.mover_tip"),
                Caps::NONE,
            );
        }
    }
    let live = display::live(tl);
    let tempo = if tl[tel::TEMPO] > 0.0 {
        tl[tel::TEMPO]
    } else {
        120.0
    };
    let mut buf = std::mem::take(&mut st.criba.buf);
    let mut adds = [None; 3];
    with_brush(ui.painter(), |b| {
        // `i` names the mover in four arrays at once (its hit, its add, the source, the row).
        #[allow(clippy::needless_range_loop)]
        for i in 0..3 {
            let y = y0 + i as f32 * step;
            let chosen = st.source == i;
            let hot =
                hits.movers[i].contains(ui.input(|n| n.pointer.hover_pos()).unwrap_or(Pos2::ZERO));
            adds[i] = module(
                b,
                s,
                m,
                p,
                (x, y, w, h),
                i,
                chosen,
                hot,
                st,
                tl,
                cs,
                tempo,
                &mut buf,
            );
            if !live {
                adds[i] = None;
            }
        }
        // The leads, over the glass's bezel: from each module's jack to its row.
        for i in 0..3 {
            let chosen = st.source == i;
            let col = lead_ink(p, chosen);
            let (ex, ey) = (x + w, y0 + i as f32 * step + 50.0 + (h - 80.0) * 0.5);
            let ry = ROW_Y + i as f32 * ROW_STEP;
            let gx = GLASS.0;
            let pts = bezier(
                m,
                (ex + 2.0, ey),
                (ex + 30.0, ey),
                (gx - 34.0, ry),
                (gx + 6.0, ry),
            );
            b.polyline(&pts, if chosen { 2.0 } else { 1.8 } * m.k, col);
            let jack = m.p(ex - 2.0, ey);
            b.circle(jack, 4.2 * m.k, Fill::Solid(mix(p.plate, BLACK, 0.6)));
            b.circle_stroke(jack, 4.2 * m.k, 1.4 * m.k, col);
        }
    });
    st.criba.buf = buf;
    st.criba.now.adds = adds;
}

/// Mover `i`'s module at board `(x, y, w, h)`; what it adds to the cutoff now, octaves (when
/// it has a depth onto it).
#[allow(clippy::too_many_arguments)]
fn module(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CribrumInk,
    (x, y, w, h): (f32, f32, f32, f32),
    i: usize,
    chosen: bool,
    hot: bool,
    st: &State,
    tl: &[f32; 64],
    cs: &CribrumSettings,
    tempo: f32,
    buf: &mut String,
) -> Option<f32> {
    let k = m.k;
    let face = if chosen { p.mod_sel } else { p.mod_card };
    plate(b, m, p, (x, y, w, h), face, false);
    if chosen {
        b.rrect_stroke(
            m.r(x + 0.8, y + 0.8, w - 1.6, h - 1.6),
            5.0 * k,
            1.6 * k,
            mv(p),
        );
    } else if hot {
        b.rrect_stroke(
            m.r(x + 0.8, y + 0.8, w - 1.6, h - 1.6),
            5.0 * k,
            k,
            with_alpha(mv(p), 0.5),
        );
    }
    lamp(b, m, p, m.p(x + 16.0, y + 18.0), chosen, p.amber);
    strong(13.0, p.ink).put(
        b,
        s,
        m,
        (x + 28.0, y + 23.0),
        110.0,
        Align2::LEFT_CENTER,
        Src::Key(movement::SOURCES[i].0),
    );
    let d = [cs.lfo_depth, cs.env_depth, cs.curve_depth][i].cut;
    buf.clear();
    if d == 0.0 {
        sans(11.5, p.dim).put(
            b,
            s,
            m,
            (x + w - 12.0, y + 23.0),
            110.0,
            Align2::RIGHT_CENTER,
            Src::Key("cribrum.source.off"),
        );
    } else {
        depth_words(d, i == 0, buf);
        value(
            b,
            s,
            m,
            (x + w - 12.0, y + 23.0),
            buf,
            13.0,
            (mv(p), mv(p)),
            egui::Align::Max,
        );
    }
    // How it is set, in words.
    buf.clear();
    match i {
        0 => {
            let l = &cs.lfo;
            buf.push_str(frame::tr(movement::WAVE_KEYS[l.wave as usize]));
            buf.push_str(" \u{b7} ");
            if l.synced {
                let n = movement::cs_div_index(l.beats);
                let _ = write!(buf, "{} \u{b7} {:.0} BPM", super::DIV_NAMES[n], tempo);
            } else {
                modfx::hz_pill(l.rate_hz, buf);
            }
        }
        1 => {
            let e = &cs.env;
            buf.push_str(frame::tr(if e.key {
                "cribrum.key.1"
            } else {
                "cribrum.key.0"
            }));
            buf.push_str(" \u{b7} ");
            controls::write_readout(e.att_ms, "ms", buf);
            buf.push_str(" / ");
            controls::write_readout(e.rel_ms, "ms", buf);
        }
        _ => {
            let n = movement::cs_div_index(cs.curve.beats);
            let used = cs.curve.points.iter().flatten().count();
            buf.push_str(super::DIV_NAMES[n]);
            buf.push_str(" \u{b7} ");
            let words = if used == 1 {
                frame::tr("face.cribrum.point_one").to_string()
            } else {
                crate::i18n::tf("face.cribrum.points", &[("n", &used)])
            };
            buf.push_str(&words);
        }
    }
    sans(11.5, p.dim).put(
        b,
        s,
        m,
        (x + 28.0, y + 40.0),
        w - 40.0,
        Align2::LEFT_CENTER,
        Src::Str(buf),
    );
    // Its picture over one bar.
    let (gx, gy, gw, gh) = (x + 12.0, y + 50.0, w - 24.0, h - 80.0);
    glass(b, m, p, (gx, gy, gw, gh), 3.0, 2.0);
    for q in 1..4 {
        let qx = gx + gw * q as f32 / 4.0;
        vline(b, m, (qx, gy + 3.0, gy + gh - 3.0), 1.0, p.pgrid);
    }
    let live = display::live(tl);
    let px = |u: f32| m.p(gx + gw * u, 0.0).x;
    let py = |v: f32, pad: f32| {
        m.p(0.0, gy + gh - pad - (gh - 2.0 * pad) * v.clamp(0.0, 1.0))
            .y
    };
    let mut head = None;
    match i {
        0 => {
            let l = &cs.lfo;
            let cycles = lfo_cycles(cs, tempo);
            let off = f64::from(l.phase) / 360.0;
            let line = |d: f64| -> Vec<Pos2> {
                (0..=160)
                    .map(|j| {
                        let u = j as f64 / 160.0;
                        let c = u * cycles + off + d;
                        let v = cantus_dsp::cribrum::modulation::wave(
                            l.wave,
                            c - c.floor(),
                            c.floor() as i64,
                            l.edge,
                            cantus_dsp::cribrum::SEED,
                        );
                        pos2(px(u as f32), py(0.5 + 0.5 * v, 6.0))
                    })
                    .collect()
            };
            if l.stereo > 0.0 {
                b.polyline(
                    &line(f64::from(l.stereo) / 360.0),
                    1.4 * k,
                    with_alpha(p.amber_dim, 0.9),
                );
            }
            b.polyline(&line(0.0), 2.0 * k, p.amber);
            if live && cycles >= 1.0 {
                head = Some(tl[tel::PHASE_L].clamp(0.0, 1.0) / cycles as f32);
            }
        }
        1 => {
            let v = &st.trail.v;
            let n = v.len();
            if n > 1 {
                let full = movement::TRAIL;
                let pts: Vec<Pos2> = v
                    .iter()
                    .enumerate()
                    .map(|(j, e)| pos2(px((j + full - n) as f32 / (full - 1) as f32), py(*e, 4.0)))
                    .collect();
                b.area(&pts, py(0.0, 4.0), with_alpha(p.p_dim, 0.22));
                b.polyline(&pts, 2.0 * k, p.amber);
            }
            if live {
                head = Some(1.0);
            }
        }
        _ => {
            let curve = cantus_dsp::fluctus::Curve::new(
                &cs.curve.points,
                cantus_engine::fx::fluctus::shape_at,
            );
            let pts: Vec<Pos2> = (0..=160)
                .map(|j| {
                    let u = j as f32 / 160.0;
                    pos2(px(u), py(curve.at(u.min(0.99999)), 5.0))
                })
                .collect();
            b.polyline(&pts, 2.0 * k, p.amber);
            for q in cs.curve.points.iter().flatten() {
                b.dot(pos2(px(q.x), py(q.y, 5.0)), 3.4 * k, p.amber_hi);
            }
            if live {
                head = Some(tl[t::CURVE_PHASE].clamp(0.0, 1.0));
            }
        }
    }
    if let Some(u) = head {
        let hx = gx + gw * u.clamp(0.0, 1.0) - if u >= 1.0 { 1.5 } else { 0.0 };
        vline(
            b,
            m,
            (hx, gy + 2.0, gy + gh - 2.0),
            1.2,
            with_alpha(p.p_ink, 0.85),
        );
    }
    // What it adds now.
    sans(11.0, p.dim).put(
        b,
        s,
        m,
        (x + 12.0, y + h - 10.0),
        120.0,
        Align2::LEFT_CENTER,
        Src::Key("face.cribrum.adds_now"),
    );
    let now = match i {
        0 => tl[tel::MOD_L],
        1 => tl[t::ENV],
        _ => tl[t::CURVE],
    } * d;
    buf.clear();
    if live && d != 0.0 {
        oct(now, buf);
    } else {
        buf.push('\u{2014}');
    }
    value(
        b,
        s,
        m,
        (x + w - 12.0, y + h - 10.0),
        buf,
        12.0,
        (p.ink, p.dim),
        egui::Align::Max,
    );
    (d != 0.0).then_some(now)
}

// ---- the keys --------------------------------------------------------------------------

/// A segmented choice on the stepped parameter `key` at board `(x, y, w, h)`: key `i` sets
/// `i`, one undo step; right-click learns it (named `name`, as Classic names it); `now` the
/// key lit; `dis` keys (or all, `whole` false) take no click. Writes the keys' rects.
#[allow(clippy::too_many_arguments)]
pub(super) fn seg_param(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CribrumInk,
    (x, y, w, h): (f32, f32, f32, f32),
    labels: &[Src<'_>],
    (key, name, now): (&'static str, &str, usize),
    (whole, dis): (bool, &[bool]),
    out: &mut [Rect],
) {
    let n = labels.len().max(1);
    let cw = w / n as f32;
    let mut hover = None;
    let mut off = [false; 8];
    for (i, slot) in off.iter_mut().enumerate().take(labels.len().min(8)) {
        let dim = !whole || dis.get(i).copied().unwrap_or(false);
        *slot = dim;
        let rect = m.r(x + i as f32 * cw, y, cw, h);
        if let Some(o) = out.get_mut(i) {
            *o = rect;
        }
        let resp = ui.interact(rect, ui.id().with(("criba-seg", key, i)), Sense::click());
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, whole, i == now, name)
        });
        if resp.hovered() {
            hover = Some(i);
            hint::set_text(ui.ctx(), name, "", Caps::NONE);
        }
        let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
        if resp.clicked() && !learnt && !dim && i != now {
            host.set(key, i as f32, None);
        }
    }
    with_brush(ui.painter(), |b| {
        seg(
            b,
            s,
            m,
            p,
            (x, y, w, h),
            labels,
            Some(now),
            &off[..labels.len().min(8)],
            hover,
        );
    });
}

/// A stepped parameter's name as Classic's segmented choices name it: its label.
pub(super) fn label_of(host: &dyn FxHost, key: &str) -> &'static str {
    host.spec()
        .param(key)
        .map_or("", |i| frame::tr(i.label_key))
}

/// Filter `f`'s six responses as picture keys at board `(x, y, w, h)`: one the model does
/// not give dimmed; right-click learns the response.
#[allow(clippy::too_many_arguments)]
fn mode_keys(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CribrumInk,
    (x, y, w, h): (f32, f32, f32, f32),
    f: usize,
    enabled: bool,
    out: &mut [Rect; 6],
) {
    let key = super::FILTER_KEYS[f][1];
    let model = MODELS[(host.spec().get(super::FILTER_KEYS[f][0]).round().max(0.0) as usize)
        .min(MODELS.len() - 1)];
    let now = host.spec().get(key).round().max(0.0) as usize;
    let name = frame::tr("fx.cribrum.mode");
    let kw = (w - 4.0 * 5.0) / 6.0;
    for (i, mode) in Mode::ALL.into_iter().enumerate() {
        let kx = x + i as f32 * (kw + 4.0);
        let r = m.r(kx, y, kw, h);
        out[i] = r;
        let given = effective(model, mode, false).0 == mode;
        let resp = ui.interact(r, ui.id().with(("criba-mode", f, i)), Sense::click());
        resp.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::RadioButton,
                enabled && given,
                i == now,
                frame::tr(super::MODE_KEYS[i]),
            )
        });
        let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
        if resp.clicked() && i != now && !learnt && given && enabled {
            host.set(key, i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(
                ui.ctx(),
                frame::tr(super::MODE_KEYS[i]),
                frame::tr(if given {
                    "cribrum.mode_tip"
                } else {
                    "cribrum.mode_not_given"
                }),
                Caps::NONE,
            );
        }
        let hover = resp.hovered();
        with_brush(ui.painter(), |b| {
            let ink = picture_key(b, m, p, (kx, y, kw, h), i == now, !given || !enabled, hover);
            mode_glyph(
                b,
                m.r(kx + 5.0, y + 6.0, kw - 10.0, h - 12.0),
                mode,
                ink,
                1.5 * m.k,
            );
        });
    }
}

/// Filter `f`'s model as a menu box at board `(x, y, w, h)`: its list under it while open;
/// right-click learns it. Dimmed (and shut) while the filter is a voice.
#[allow(clippy::too_many_arguments)]
fn model_menu(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CribrumInk,
    (x, y, w, h): (f32, f32, f32, f32),
    f: usize,
    enabled: bool,
) -> Rect {
    let key = super::FILTER_KEYS[f][0];
    let now = (host.spec().get(key).round().max(0.0) as usize).min(MODELS.len() - 1);
    let name = frame::tr("fx.cribrum.model");
    let id = ui.id().with(("criba-model", f));
    let r = m.r(x, y, w, h);
    let resp = ui.interact(r, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, enabled, name));
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false) && enabled;
    let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
    if resp.clicked() && !learnt && enabled {
        open = !open;
    }
    if learnt || !enabled {
        open = false;
    }
    ui.data_mut(|d| d.insert_temp(open_id, open));
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            name,
            frame::tr(super::MODEL_KEYS[now]),
            Caps::NONE,
        );
    }
    let hot = resp.hovered() || open;
    with_brush(ui.painter(), |b| {
        menu_face(
            b,
            s,
            m,
            p,
            (x, y, w, h),
            Src::Key(super::MODEL_SHORT[now]),
            !enabled,
            hot,
        );
    });
    if open {
        let items: Vec<_> = super::MODEL_KEYS
            .iter()
            .enumerate()
            .map(|(i, k)| frame::radio(Src::Key(k), i == now))
            .collect();
        let at = controls::Anchor {
            at: r.left_bottom(),
            field: r,
        };
        if let Some(i) = controls::list(ui, s, id, at, 200.0, &items) {
            host.set(key, i as f32, None);
        }
    }
    r
}

// ---- the chosen mover's settings -------------------------------------------------------

/// The chosen mover's own settings under the glass, and its depths onto the cutoff, the
/// resonance and the vowel.
#[allow(clippy::too_many_arguments)]
fn settings(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CribrumInk,
    tl: &[f32; 64],
    hits: &mut Hits,
) {
    let src = st.source.min(2);
    let cs = cantus_engine::fx::cribrum::settings(host.spec());
    let live = display::live(tl);
    hits.pair = [Rect::NOTHING; 2];
    hits.shapes = [Rect::NOTHING; 7];
    hits.lane = Rect::NOTHING;
    hits.own = [Rect::NOTHING; 4];
    match src {
        0 => {
            let labels = [Src::Key("modfx.sync.0"), Src::Key("modfx.sync.1")];
            let now = usize::from(cs.lfo.synced);
            let name = label_of(host, "lfo.sync");
            seg_param(
                host,
                ui,
                s,
                m,
                p,
                (328.0, 364.0, 176.0, 28.0),
                &labels,
                ("lfo.sync", name, now),
                (true, &[]),
                &mut hits.pair,
            );
            wave_keys(host, ui, s, m, p, &mut hits.shapes);
        }
        1 => {
            with_brush(ui.painter(), |b| {
                legend(
                    b,
                    s,
                    m,
                    (328.0, 374.0),
                    176.0,
                    p.dim,
                    Src::Key("fx.cribrum.env.key"),
                );
                sans(11.5, p.dim).put(
                    b,
                    s,
                    m,
                    (328.0, 430.0),
                    38.0,
                    Align2::LEFT_CENTER,
                    Src::Key("cribrum.env.level"),
                );
                let r = m.r(368.0, 420.0, 136.0, 12.0);
                part::well(b, r, 3.0 * m.k, p.well, p.well_edge, WHITE, m.k);
                let lvl = if live {
                    tl[t::ENV].clamp(0.0, 1.0)
                } else {
                    0.0
                };
                if lvl > 0.005 {
                    b.rrect(
                        m.r(369.0, 421.0, 134.0 * lvl, 10.0),
                        2.0 * m.k,
                        Fill::Solid(mv(p)),
                    );
                }
            });
            let labels = [Src::Key("cribrum.key.0"), Src::Key("cribrum.key.1")];
            let now = usize::from(cs.env.key);
            let name = label_of(host, "env.key");
            seg_param(
                host,
                ui,
                s,
                m,
                p,
                (328.0, 382.0, 176.0, 28.0),
                &labels,
                ("env.key", name, now),
                (true, &[]),
                &mut hits.pair,
            );
        }
        _ => {
            curve_lane(host, st, ui, m, p, tl, hits);
            segment_keys(host, st, ui, s, m, p, &mut hits.shapes);
        }
    }
    let (knobs, n) = own_knobs(src, cs.lfo.synced);
    for (j, kn) in knobs.iter().take(n).enumerate() {
        // Edge softens only the waves that jump.
        let stepped = matches!(
            cs.lfo.wave,
            Wave::Square | Wave::SawUp | Wave::SawDown | Wave::Hold
        );
        let edge = kn.key == "lfo.edge";
        let enabled = !edge || stepped;
        hits.own[j] = cell(
            host,
            ui,
            s,
            m,
            p,
            kn,
            enabled,
            edge.then_some("cribrum.edge.idle"),
        );
    }
    for (j, kn) in depth_knobs(src).iter().enumerate() {
        hits.depth[j] = cell(host, ui, s, m, p, kn, true, None);
    }
}

/// The LFO's seven waves as picture keys; right-click learns the wave.
fn wave_keys(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CribrumInk,
    out: &mut [Rect; 7],
) {
    let now = host.spec().get("lfo.shape").round().max(0.0) as usize;
    let name = frame::tr("modfx.p.shape");
    for (i, wv) in Wave::ALL.into_iter().enumerate() {
        let kx = 328.0 + i as f32 * 25.4;
        let r = m.r(kx, 400.0, 22.4, 24.0);
        out[i] = r;
        let resp = ui.interact(r, ui.id().with(("criba-wave", i)), Sense::click());
        resp.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::RadioButton,
                true,
                i == now,
                frame::tr(movement::WAVE_KEYS[i]),
            )
        });
        let learnt = controls::stepped_offer(ui, s, host, "lfo.shape", name, &resp);
        if resp.clicked() && i != now && !learnt {
            host.set("lfo.shape", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(
                ui.ctx(),
                frame::tr(movement::WAVE_KEYS[i]),
                frame::tr("modfx.shape_tip"),
                Caps::NONE,
            );
        }
        let hover = resp.hovered();
        with_brush(ui.painter(), |b| {
            let ink = picture_key(b, m, p, (kx, 400.0, 22.4, 24.0), i == now, false, hover);
            movement::wave_glyph(b, m.r(kx + 4.0, 406.0, 14.4, 12.0), wv, ink, 1.4 * m.k);
        });
    }
}

/// The curve's lane on the panel, large enough to drag a point (today's lane's gestures):
/// the length's sixteenths, the curve, its points, the marked one ringed, the playhead.
#[allow(clippy::too_many_arguments)]
fn curve_lane(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    m: &Map,
    p: &CribrumInk,
    tl: &[f32; 64],
    hits: &mut Hits,
) {
    let (gx, gy, gw, gh) = (328.0, 366.0, 330.0, 58.0);
    let plot = m.r(gx + 4.0, gy + 4.0, gw - 8.0, gh - 8.0);
    hits.lane = plot;
    st.lane = Some(plot);
    let map = super::curve::Map { plot };
    let pre = cantus_engine::fx::cribrum::settings(host.spec());
    super::curve::edit(host, st, ui, map, &pre, m.k);
    let cs = cantus_engine::fx::cribrum::settings(host.spec());
    let live = display::live(tl);
    let marked = super::curve::marked(st, &cs);
    with_brush(
        &ui.painter_at(m.r(gx - 4.0, gy - 4.0, gw + 8.0, gh + 8.0)),
        |b| {
            glass(b, m, p, (gx, gy, gw, gh), 3.0, 2.0);
            for q in 1..16 {
                let qx = gx + gw * q as f32 / 16.0;
                let col = if q % 4 == 0 { p.pgrid_hi } else { p.pgrid };
                vline(b, m, (qx, gy + 2.0, gy + gh - 2.0), 1.0, col);
            }
            let curve = cantus_dsp::fluctus::Curve::new(
                &cs.curve.points,
                cantus_engine::fx::fluctus::shape_at,
            );
            let pts: Vec<Pos2> = (0..=200)
                .map(|j| {
                    let u = j as f32 / 200.0;
                    pos2(map.x(u), map.y(curve.at(u.min(0.99999))))
                })
                .collect();
            b.polyline(&pts, 2.0 * m.k, p.amber);
            for (i, q) in cs.curve.points.iter().enumerate() {
                let Some(q) = q else { continue };
                let at = pos2(map.x(q.x), map.y(q.y));
                b.circle(at, 4.0 * m.k, Fill::Solid(p.amber_hi));
                b.circle_stroke(at, 4.0 * m.k, m.k, p.glass);
                if marked == Some(i) {
                    b.circle_stroke(at, 7.0 * m.k, m.k, p.p_ink);
                }
            }
            if live {
                let x = map.x(tl[t::CURVE_PHASE].clamp(0.0, 1.0));
                b.vline(
                    x,
                    plot.top() - 2.0 * m.k,
                    plot.bottom() + 2.0 * m.k,
                    1.2 * m.k,
                    with_alpha(p.p_ink, 0.85),
                );
            }
        },
    );
}

/// The marked point's segment shape as six picture keys, its number before them.
#[allow(clippy::too_many_arguments)]
fn segment_keys(
    host: &mut dyn FxHost,
    st: &State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CribrumInk,
    out: &mut [Rect; 7],
) {
    let cs = cantus_engine::fx::cribrum::settings(host.spec());
    let Some(n) = super::curve::marked(st, &cs) else {
        return;
    };
    let (sorted, count) = super::curve::sorted(&cs);
    let rank = sorted[..count]
        .iter()
        .position(|(i, _)| *i == n)
        .map_or(1, |r| r + 1);
    let words = crate::i18n::tf("face.cribrum.segment_from", &[("n", &rank)]);
    with_brush(ui.painter(), |b| {
        sans(11.5, p.dim).put(
            b,
            s,
            m,
            (328.0, 443.0),
            146.0,
            Align2::LEFT_CENTER,
            Src::Str(&words),
        );
    });
    let key = cantus_core::fx::cribrum::point_keys()[n][4];
    let now = host.spec().get(key).round().max(0.0) as usize;
    let name = frame::tr("fx.cribrum.c.s");
    for (i, seg_key) in super::curve::SEGMENT_KEYS.iter().enumerate() {
        let kx = 478.0 + i as f32 * 30.0;
        let r = m.r(kx, 429.0, 26.0, 20.0);
        out[i] = r;
        let resp = ui.interact(r, ui.id().with(("criba-segment", i)), Sense::click());
        resp.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::RadioButton,
                true,
                i == now,
                frame::tr(seg_key),
            )
        });
        let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
        if resp.clicked() && i != now && !learnt {
            host.set(key, i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(
                ui.ctx(),
                frame::tr(seg_key),
                frame::tr("cribrum.segment_tip"),
                Caps::NONE,
            );
        }
        let hover = resp.hovered();
        with_brush(ui.painter(), |b| {
            let ink = picture_key(b, m, p, (kx, 429.0, 26.0, 20.0), i == now, false, hover);
            super::curve::glyph(b, m.r(kx + 4.0, 432.0, 18.0, 14.0), i as u8, ink, 1.4 * m.k);
        });
    }
}

// ---- the deck --------------------------------------------------------------------------

/// Both filters at once: each its model, slope and six responses, then its knobs — A's
/// Cutoff and Resonance the heroes; B's switch on its strip, its controls dimmed while off.
#[allow(clippy::too_many_arguments)]
fn deck(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CribrumInk,
    hits: &mut Hits,
) {
    let cs = cantus_engine::fx::cribrum::settings(host.spec());
    b_switch(host, ui, s, m, p, cs.b_on, hits);
    for f in 0..2 {
        let y = if f == 0 { 472.0 } else { 624.0 };
        let fp = if f == 0 { cs.a } else { cs.b };
        let on = f == 0 || cs.b_on;
        let (eff, s24) = effective(fp.model, fp.mode, fp.slope24);
        let voice = eff == Mode::Vowel;
        hits.model[f] = model_menu(
            host,
            ui,
            s,
            m,
            p,
            (30.0, y + 40.0, 150.0, 28.0),
            f,
            on && !voice,
        );
        let can24 = !voice && effective(fp.model, fp.mode, true).1;
        let labels = [
            Src::Key("cribrum.slope_short.0"),
            Src::Key("cribrum.slope_short.1"),
        ];
        let name = frame::tr("fx.cribrum.slope");
        seg_param(
            host,
            ui,
            s,
            m,
            p,
            (188.0, y + 40.0, 112.0, 28.0),
            &labels,
            (super::FILTER_KEYS[f][2], name, usize::from(s24)),
            (on && can24, &[]),
            &mut hits.slope[f],
        );
        mode_keys(
            host,
            ui,
            s,
            m,
            p,
            (30.0, y + 78.0, 270.0, 34.0),
            f,
            on,
            &mut hits.mode[f],
        );
        let range = if f == 0 { 0..4 } else { 4..9 };
        for (i, kn) in DECK.iter().enumerate().take(range.end).skip(range.start) {
            let vowel = kn.key.ends_with(".vowel");
            let enabled = on && (!vowel || voice);
            let why = if vowel && on {
                Some("cribrum.vowel.idle")
            } else {
                None
            };
            hits.deck[i] = cell(host, ui, s, m, p, kn, enabled, why);
        }
    }
    // A key on the deck takes that filter into Classic's card too.
    for f in 0..2 {
        let pressed = hits.mode[f]
            .iter()
            .chain(std::iter::once(&hits.model[f]))
            .any(|r| ui.rect_contains_pointer(*r))
            && ui.input(|i| i.pointer.primary_clicked());
        if pressed {
            st.filter = f;
        }
    }
}

/// The second filter's switch on its strip: a lamp key, «On» or «Off»; right-click learns it.
#[allow(clippy::too_many_arguments)]
fn b_switch(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CribrumInk,
    on: bool,
    hits: &mut Hits,
) {
    let (x, y, w, h) = (132.0, 634.0, 94.0, 22.0);
    let r = m.r(x, y, w, h);
    hits.b_on = r;
    let name = label_of(host, "b.on");
    let resp = ui.interact(r, ui.id().with("criba-b-on"), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, name));
    let learnt = controls::stepped_offer(ui, s, host, "b.on", name, &resp);
    if resp.clicked() && !learnt {
        host.set("b.on", if on { 0.0 } else { 1.0 }, None);
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, "", Caps::PARAM);
    }
    let hover = resp.hovered();
    with_brush(ui.painter(), |b| {
        let k = m.k;
        let mut face = if on {
            mix(p.key_on, p.plate, 0.6)
        } else {
            p.key
        };
        if hover {
            face = mix(face, WHITE, if p.light { 0.3 } else { 0.06 });
        }
        b.rrect(r, 3.0 * k, Fill::Solid(face));
        b.rrect_stroke(
            r,
            3.0 * k,
            if on { 1.2 } else { 0.8 } * k,
            if on { p.key_on } else { p.edge },
        );
        lamp(b, m, p, m.p(x + 12.0, y + 11.0), on, p.acc);
        let word = if on {
            "cribrum.onoff.1"
        } else {
            "cribrum.onoff.0"
        };
        let size = 12.0;
        strong(size, p.ink).put(
            b,
            s,
            m,
            (x + 54.0, y + h * 0.5 + size * 0.36),
            w - 26.0,
            Align2::CENTER_CENTER,
            Src::Key(word),
        );
    });
}

// ---- the output ------------------------------------------------------------------------

/// The output: the routing (drawn: A into B, or both side by side), the oversampling, the
/// mix, the stereo spread and the level.
fn output(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CribrumInk,
    hits: &mut Hits,
) {
    let cs = cantus_engine::fx::cribrum::settings(host.spec());
    let routes = [Src::Key("cribrum.route.0"), Src::Key("cribrum.route.1")];
    let name = label_of(host, "route");
    seg_param(
        host,
        ui,
        s,
        m,
        p,
        (824.0, 532.0, 156.0, 28.0),
        &routes,
        ("route", name, usize::from(cs.parallel)),
        (true, &[]),
        &mut hits.route,
    );
    let os = [
        Src::Key("cribrum.os.0"),
        Src::Key("cribrum.os.1"),
        Src::Key("cribrum.os.2"),
    ];
    let now = host.spec().get("os").round().clamp(0.0, 2.0) as usize;
    let name = label_of(host, "os");
    seg_param(
        host,
        ui,
        s,
        m,
        p,
        (824.0, 620.0, 156.0, 28.0),
        &os,
        ("os", name, now),
        (true, &[]),
        &mut hits.os,
    );
    with_brush(ui.painter(), |b| routing(b, s, m, p, cs.parallel, cs.b_on));
    for (i, kn) in DECK.iter().enumerate().skip(9) {
        hits.deck[i] = cell(host, ui, s, m, p, kn, true, None);
    }
}

/// The routing drawn: A then B in series; A and B side by side, summed, in parallel. B dimmed
/// while it is off.
fn routing(b: &mut Brush, s: &Style, m: &Map, p: &CribrumInk, parallel: bool, b_on: bool) {
    let k = m.k;
    let a_ink = cy(p);
    let b_ink = if b_on { mv(p) } else { off_ink(p, p.plate) };
    let letter = |b: &mut Brush, (x, y): (f32, f32), word: &'static str, ink: Color32| {
        strong(12.5, ink).put(b, s, m, (x, y), 20.0, Align2::CENTER_CENTER, Src::Str(word));
    };
    let arrow = |b: &mut Brush, x: f32, y: f32| {
        b.polygon(
            &[m.p(x - 7.0, y - 4.0), m.p(x, y), m.p(x - 7.0, y + 4.0)],
            p.label,
        );
    };
    if parallel {
        letter(b, (862.0, 573.0), "A", a_ink);
        letter(b, (862.0, 595.0), "B", b_ink);
        b.polyline(
            &[m.p(874.0, 569.0), m.p(898.0, 569.0), m.p(910.0, 580.0)],
            1.4 * k,
            p.label,
        );
        b.polyline(
            &[m.p(874.0, 591.0), m.p(898.0, 591.0), m.p(910.0, 580.0)],
            1.4 * k,
            p.label,
        );
        b.circle(m.p(912.0, 580.0), 3.0 * k, Fill::Solid(p.label));
        hline(b, m, (914.0, 924.0, 580.0), 1.4, p.label);
        arrow(b, 927.0, 580.0);
    } else {
        letter(b, (862.0, 584.0), "A", a_ink);
        hline(b, m, (874.0, 924.0, 580.0), 1.4, p.label);
        arrow(b, 927.0, 580.0);
        letter(b, (940.0, 584.0), "B", b_ink);
    }
}
