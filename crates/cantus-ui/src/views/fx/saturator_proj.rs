//! Fervor as **the projection** (round 51, sixth batch; ADR 0190's way; the approved board
//! `docs/round51/faces6/fervor-A.png`, «Proyección»): the transfer drawn as the textbook draws
//! it. Under the curve the input sine runs down the page, to its right the output runs across,
//! and dashed projections join each peak of the input, its point on the curve (today's two
//! balls) and the peak it becomes: what goes in, the curve and what comes out, read at a
//! glance. The seven models are a row of keys, each with its own transfer drawn; the harmonics
//! measured through the real DSP have their own VFD with the oversampling, its filters and the
//! test's level under it; Drive is the hero of the deck, under the input it scales.
//!
//! The waves are a sine at the input's peak (the peak meter's), not the music: the curve is
//! the unit's own static curve (`cantus_dsp::fervor::static_curve`), so the projections follow
//! the drive, the bias and the model as they are set. With the *Curve* model the square is
//! today's editor (drag a point, double-click to add or remove one, drag a diamond to bend,
//! an end up or down); with the others a drag up or down drives. When the sound stops the
//! waves and the readings hold and the face asks for no frame (ADR 0192). The cards of before
//! stay as *Classic* in the ⋯ menu (`unit_views`: `{"fervor": "classic"}`).

use super::super::board::{self as bd, Map, Words};
use super::super::host::FxHost;
use super::super::{controls, frame, modfx};
use super::{State, CHAR_KEYS, MODEL_KEYS, MODEL_WORDS};
use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::{ensure_contrast, mix, with_alpha, EXTREMES};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{FervorInk, FervorPal, FERVOR_ROOMS};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State as KitState, Style};
use cantus_dsp::fervor::{telemetry, Model, SatSettings};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1100.0, 640.0);
/// How long the readings may wait for the next block before the face rests (a large
/// buffer's blocks come a few frames apart).
const STALE_S: f64 = 0.25;
/// The input's peak falls this much a frame while sound comes (about 20 dB a second at 60
/// frames a second, today's ball).
const FALL: f32 = 0.96;

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    /// The projection's VFD, and the curve's square in it.
    pub glass: Rect,
    pub square: Rect,
    /// The harmonics' plot.
    pub harm: Rect,
    /// The models' keys.
    pub models: [Rect; 7],
    /// The knobs, by [`DECK`]'s order.
    pub knobs: [Rect; 10],
    /// The bats: ×100 and the level match.
    pub boost: Rect,
    pub auto: Rect,
    /// The keys: the channels, the oversampling, its filters, the test's level.
    pub chan: [Rect; 3],
    pub os: [Rect; 4],
    pub phase: [Rect; 2],
    pub test: [Rect; 4],
    /// The drawn curve's tools (the *Curve* model): mirrored, the ready-made curves.
    pub sym: Rect,
    pub shapes: Rect,
    /// Where the input's peaks sit on the curve (the balls), positive and negative.
    pub balls: [Pos2; 2],
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            glass: n,
            square: n,
            harm: n,
            models: [n; 7],
            knobs: [n; 10],
            boost: n,
            auto: n,
            chan: [n; 3],
            os: [n; 4],
            phase: [n; 2],
            test: [n; 4],
            sym: n,
            shapes: n,
            balls: [Pos2::ZERO; 2],
        }
    }
}

/// What the face shows now (tests read it).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Now {
    /// The input's peak the waves are drawn at (linear).
    pub peak: f32,
    /// Something was heard since the editor opened: the waves are the music's peak, else the
    /// test tone's.
    pub heard: bool,
    /// The square's spans: ± the input across, ± the output up.
    pub xr: f32,
    pub yr: f32,
    /// Where the output's positive and negative peaks are (the curve at the input's peaks).
    pub out: [f32; 2],
    /// The harmonics' bars drawn.
    pub bars: usize,
}

/// What the projection remembers between frames.
#[derive(Debug, Default)]
pub struct Proj {
    pub hits: Hits,
    pub now: Now,
    /// The telemetry that moves with sound — the input's peak, the output's, the match, the
    /// drive the curve sees — and when it last moved (seconds, the context's clock). The
    /// block count is no sign: a stopped song's units still run their blocks.
    heard: [f32; 4],
    moved_at: Option<f64>,
    /// The input's peak, falling slowly while sound comes, held when it stops.
    peak: f32,
    ever: bool,
    /// The input's peak (dBFS) held with the last sound.
    held: f32,
    /// The square's input span, held between frames (it changes only by steps).
    xr: f32,
    /// Words made from numbers each frame, into buffers kept here.
    pub(super) buf: String,
}

impl Proj {
    /// Something moves: frames wanted.
    pub fn live(&self) -> bool {
        self.moved_at.is_some()
    }

    /// Note this frame's telemetry at `now` (seconds).
    fn heard(&mut self, tl: &[f32; 64], now: f64) {
        let at = [
            tl[telemetry::IN_LINEAR],
            tl[telemetry::OUT_PEAK],
            tl[telemetry::MATCH],
            tl[telemetry::DRIVE],
        ];
        let moved = tl[telemetry::BLOCKS] > 0.0 && at != self.heard;
        if moved {
            self.heard = at;
            self.moved_at = Some(now);
            let inp = tl[telemetry::IN_LINEAR].max(0.0);
            if inp > 1e-4 {
                self.ever = true;
                self.peak = if inp >= self.peak {
                    inp
                } else {
                    (self.peak * FALL).max(inp)
                };
                self.held = tl[telemetry::IN_PEAK];
            }
        } else if self.moved_at.is_some_and(|t| now - t > STALE_S || now < t) {
            self.moved_at = None;
        }
    }

    /// The peak the waves are drawn at: the music's, or the test tone's before any is heard.
    pub(super) fn drawn_peak(&self, test_level: usize) -> f32 {
        if self.ever {
            self.peak
        } else {
            let db = super::TEST_LEVELS[test_level.min(super::TEST_LEVELS.len() - 1)];
            10f32.powf(db / 20.0)
        }
    }

    /// Sound has come since the editor opened.
    pub(super) fn ever(&self) -> bool {
        self.ever
    }

    /// The input's peak (dBFS) as last heard.
    pub(super) fn peak_in(&self) -> Option<f32> {
        self.ever.then_some(self.held)
    }

    /// The square's input span for a peak: the smallest step that holds it with a third to
    /// spare, kept until the peak leaves it (so the square does not breathe with the music).
    pub(super) fn span(&mut self, peak: f32, curve: bool) -> f32 {
        const STEPS: [f32; 5] = [0.25, 0.4, 0.6, 1.0, 1.5];
        if curve {
            self.xr = 1.0;
            return 1.0;
        }
        let want = STEPS
            .iter()
            .copied()
            .find(|s| peak * 1.35 <= *s)
            .unwrap_or(STEPS[STEPS.len() - 1]);
        // Grow at once; shrink only when the peak has fallen well inside the smaller step.
        let keep = self.xr > want && peak * 1.6 > want;
        if !keep {
            self.xr = want;
        }
        self.xr
    }
}

// ---- the painters ----------------------------------------------------------------------

pub(super) const BLACK: Color32 = EXTREMES[0];
pub(super) const WHITE: Color32 = EXTREMES[1];

/// A line of board points.
pub(super) fn hline(b: &mut Brush, m: &Map, (x0, x1, y): (f32, f32, f32), w: f32, c: Color32) {
    b.hline(m.p(x0, 0.0).x, m.p(x1, 0.0).x, m.p(0.0, y).y, w * m.k, c);
}

pub(super) fn vline(b: &mut Brush, m: &Map, (x, y0, y1): (f32, f32, f32), w: f32, c: Color32) {
    b.vline(m.p(x, 0.0).x, m.p(0.0, y0).y, m.p(0.0, y1).y, w * m.k, c);
}

/// The vinyl amp covering (`Material::Tolex`): a fine pebble grain.
fn tolex(b: &mut Brush, p: &FervorInk, body: Rect) {
    b.rect(b.snap_rect(body), Fill::Solid(p.tolex0));
    textures::lay(b, body, Tile::TolexFine, mix(p.tolex0, WHITE, 0.18), 0.45);
}

/// A plate at board `(x, y, w, h)`: its shadow, its grained face, its edge and a lit lip;
/// `screws` at its corners.
pub(super) fn plate(
    b: &mut Brush,
    m: &Map,
    p: &FervorInk,
    (x, y, w, h): (f32, f32, f32, f32),
    screws: bool,
) {
    let k = m.k;
    let r = 7.0 * k;
    b.rrect(
        m.r(x, y + 2.0, w, h),
        r,
        Fill::Solid(with_alpha(BLACK, p.shade)),
    );
    let face = m.r(x, y, w, h);
    b.rrect(
        face,
        r,
        Fill::V(mix(p.plate, WHITE, 0.03), mix(p.plate, BLACK, 0.05)),
    );
    textures::lay_rounded(b, face, r, Tile::Speck, mix(p.plate, BLACK, 0.25), 0.35);
    b.rrect_stroke(face, r, k, p.edge);
    hline(
        b,
        m,
        (x + 7.0, x + w - 7.0, y + 1.0),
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

/// The amber VFD window at board `(x, y, w, h)`: a dark bezel, the glass, one sheen. Dark in
/// every room, as today.
pub(super) fn vfd(b: &mut Brush, m: &Map, p: &FervorInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    let r = 4.0;
    b.rrect(
        m.r(x - 4.0, y - 4.0, w + 8.0, h + 8.0),
        (r + 3.0) * k,
        Fill::Solid(mix(p.plate, BLACK, 0.6)),
    );
    b.rrect(m.r(x, y, w, h), r * k, Fill::V(p.vfd_hi, p.vfd));
    b.rrect(
        m.r(x, y, w, h * 0.3),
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

/// The board's condensed letters as written (the models' keys), at 600 or 500.
pub(super) fn cond_plain(size: f32, color: Color32, chosen: bool) -> Words {
    let mut w = Words::new(size, color);
    w.caps = false;
    w.face = Some((
        if chosen {
            Weight::SemiBold
        } else {
            Weight::Medium
        },
        true,
    ));
    w
}

/// A section's name (`Plate::Legend`): the accent bar, condensed capitals, a printed rule to
/// the section's end at `x + w`.
pub(super) fn title(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &FervorInk,
    (x, y): (f32, f32),
    w: f32,
    src: Src<'_>,
) {
    b.rrect(m.r(x, y - 10.0, 3.0, 12.0), 1.2 * m.k, Fill::Solid(p.acc));
    let words = cond(12.0, p.legend, 0.12);
    let tw = text_w(b.ctx(), s, m, &words, src);
    let room = w - 9.0;
    words.put(b, s, m, (x + 9.0, y), room, Align2::LEFT_CENTER, src);
    let end = x + 9.0 + tw.min(room) + 9.0;
    if end < x + w {
        hline(b, m, (end, x + w, y - 4.0), 1.0, p.rule);
    }
}

/// A value as the board prints it: the number in the mono, its unit 4 points after it in the
/// sans, dimmer; `align` places the pair about `x`. Where it ends (board x).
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
        4.0 + text_w(&ctx, s, m, &uw, Src::Str(unit))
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
            (x0 + a + 4.0, y),
            z + 4.0,
            Align2::LEFT_CENTER,
            Src::Str(unit),
        );
    }
    x0 + a + z
}

/// A disabled control's words: as dim as 4.5:1 lets them be on its ground.
pub(super) fn off_ink(p: &FervorInk, ground: Color32) -> Color32 {
    crate::kit::color::ensure_contrast_all(p.off, &[ground, p.plate, p.plate2], 4.6)
}

/// The keys of a row of `labels` across board `x … x + w`: equal while every word, set
/// strong as when lit, keeps 5 points clear of its key's edges; else each key its word's
/// width and 4 points a side, sharing what is left (Spanish «I+D · Medio · Lados» in 112).
/// The words keep their size: none is set smaller to fit.
pub(super) fn seg_cells(
    ctx: &egui::Context,
    s: &Style,
    m: &Map,
    labels: &[Src<'_>],
    (x, w): (f32, f32),
    size: f32,
) -> Vec<(f32, f32)> {
    let n = labels.len().max(1);
    let cw = w / n as f32;
    let strong_w = strong(size, BLACK);
    let wide: Vec<f32> = labels
        .iter()
        .map(|lab| text_w(ctx, s, m, &strong_w, *lab))
        .collect();
    let need: f32 = wide.iter().map(|tw| tw + 8.0).sum();
    if wide.iter().all(|tw| tw + 10.0 <= cw) || need > w {
        return (0..labels.len()).map(|i| (x + i as f32 * cw, cw)).collect();
    }
    let share = (w - need) / n as f32;
    let mut at = x;
    wide.iter()
        .map(|tw| {
            let kw = tw + 8.0 + share;
            let cell = (at, kw);
            at += kw;
            cell
        })
        .collect()
}

/// How a knob is drawn this frame.
#[derive(Copy, Clone, Debug)]
pub(super) struct KnobLook {
    pub v: f32,
    pub default: f32,
    pub off: bool,
    pub hot: bool,
}

/// A chicken head (`KnobShape::ChickenHead`) as the board draws it, `r` board points at `c`
/// (screen): its printed scale, a tan track over 270°, the value an orange arc from the
/// default, the default's notch (where it is no end), a dark skirt and the tapered head with
/// its cream line.
pub(super) fn chicken(b: &mut Brush, m: &Map, p: &FervorInk, c: Pos2, r: f32, d: KnobLook) {
    let k = m.k;
    let off = d.off;
    let scale = if off {
        mix(p.scale, p.plate, 0.4)
    } else {
        p.scale
    };
    for i in 0..11 {
        let a = part::ang(i as f32 / 10.0);
        let end = if i == 0 || i == 10 { 10.0 } else { 8.0 };
        b.segment(
            part::at(c, (r + 5.0) * k, a),
            part::at(c, (r + end) * k, a),
            1.1 * k,
            scale,
            false,
        );
    }
    let track = if off {
        mix(p.track, p.plate, 0.35)
    } else {
        p.track
    };
    b.arc(
        c,
        r * k,
        part::ang(0.0),
        part::ang(1.0),
        3.4 * k,
        track,
        true,
    );
    if d.default > 0.001 && d.default < 0.999 {
        let a = part::ang(d.default);
        b.segment(
            part::at(c, (r + 3.0) * k, a),
            part::at(c, (r + 11.0) * k, a),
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
            3.4 * k,
            p.acc,
            true,
        );
    }
    if d.hot && !off {
        b.circle_stroke(c, (r + 13.0) * k, k, with_alpha(p.acc, 0.35));
    }
    // The skirt: a shadow under it, lit from the top left.
    let rr = r * 0.62 * k;
    part::round_shadow(b, c + vec2(0.0, 2.0 * k), rr, 2.5 * k, BLACK, 0.5);
    let skin = if off {
        mix(p.skin, p.plate, 0.4)
    } else {
        p.skin
    };
    b.circle(
        c,
        rr,
        Fill::Stops(&[
            (0.0, mix(skin, WHITE, 0.18)),
            (0.6, skin),
            (1.0, mix(skin, BLACK, 0.35)),
        ]),
    );
    b.circle_stroke(c, rr - 0.6 * k, k, with_alpha(mix(skin, WHITE, 0.3), 0.8));
    // The head: a blunt tip toward the value, a tail behind the centre.
    let a = part::ang(d.v);
    let tip = part::at(c, (r - 3.0) * k, a);
    let l1 = part::at(c, rr * 0.55, a + std::f32::consts::FRAC_PI_2);
    let l2 = part::at(c, rr * 0.55, a - std::f32::consts::FRAC_PI_2);
    let tail = part::at(c, rr * 0.75, a + std::f32::consts::PI);
    let head = if off {
        mix(p.head, p.plate, 0.4)
    } else {
        p.head
    };
    let drop = vec2(0.0, 1.5 * k);
    b.polygon(
        &[tip + drop, l1 + drop, tail + drop, l2 + drop],
        with_alpha(BLACK, 0.35),
    );
    b.polygon(&[tip, l1, tail, l2], mix(head, WHITE, 0.06));
    b.polyline(&[tip, l1, tail, l2, tip], 0.8 * k, mix(head, BLACK, 0.4));
    let cream = if off {
        mix(p.key_on_ink, p.plate, 0.5)
    } else {
        mix(p.key_on_ink, p.track, 0.12)
    };
    b.segment(
        part::at(c, rr * 0.1, a),
        part::at(c, (r - 5.5) * k, a),
        (r * 0.07).max(1.8) * k,
        cream,
        true,
    );
}

/// A bat toggle on its key (`SwitchShape::Bat`) at board `(x, y, w, h)`: the lever up when
/// on, its word beside it; `hover` lifts the key a little.
#[allow(clippy::too_many_arguments)]
pub(super) fn bat_key(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &FervorInk,
    (x, y, w, h): (f32, f32, f32, f32),
    word: Src<'_>,
    on: bool,
    hover: bool,
) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 1.5, w, h),
        4.0 * k,
        Fill::Solid(with_alpha(BLACK, 0.35)),
    );
    let face = if hover {
        mix(p.key, WHITE, if p.light { 0.3 } else { 0.06 })
    } else {
        p.key
    };
    b.rrect(
        m.r(x, y, w, h),
        4.0 * k,
        Fill::V(mix(face, WHITE, 0.1), mix(face, BLACK, 0.2)),
    );
    b.rrect_stroke(m.r(x, y, w, h), 4.0 * k, 0.8 * k, p.edge);
    let nut = m.p(x + 15.0, y + h * 0.5);
    b.circle(nut, 6.0 * k, Fill::Solid(mix(p.bat, BLACK, 0.5)));
    b.circle(nut, 4.2 * k, Fill::V(mix(p.bat, WHITE, 0.7), p.bat));
    let tip = if on {
        m.p(x + 17.0, y + h * 0.5 - 10.0)
    } else {
        m.p(x + 13.0, y + h * 0.5 + 10.0)
    };
    b.segment(nut, tip, 3.2 * k, p.bat, true);
    b.circle(tip, 2.4 * k, Fill::Solid(p.bat));
    // The word at its size, at 4.5:1 on the key's face lit or not (Paper's is light): its
    // gradient from the top to where the word's foot stands, 0.7 down it.
    let grounds = [mix(face, WHITE, 0.1), face, mix(face, BLACK, 0.12)];
    let ink = crate::kit::color::ensure_contrast_all(
        if on { p.bat_on } else { p.key_ink },
        &grounds,
        4.6,
    );
    strong(12.0, ink).put(
        b,
        s,
        m,
        (x + 30.0, y + h * 0.5 + 4.5),
        w - 34.0,
        Align2::LEFT_CENTER,
        word,
    );
}

/// A segmented choice at board `(x, y, w, h)` as the board draws it: the chosen key lit in
/// the key's copper; `dis` keys dimmed; `hover` lifts one a little.
#[allow(clippy::too_many_arguments)]
pub(super) fn seg(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &FervorInk,
    (x, y, w, h): (f32, f32, f32, f32),
    labels: &[Src<'_>],
    chosen: Option<usize>,
    dis: &[bool],
    hover: Option<usize>,
    size: f32,
) {
    let k = m.k;
    let cells = seg_cells(&b.ctx().clone(), s, m, labels, (x, w), size);
    let frame_ink = mix(p.key, BLACK, if p.light { 0.04 } else { 0.3 });
    b.rrect(m.r(x, y, w, h), 4.0 * k, Fill::Solid(frame_ink));
    b.rrect_stroke(m.r(x, y, w, h), 4.0 * k, 0.8 * k, p.edge);
    for (i, (lab, &(kx, cw))) in labels.iter().zip(&cells).enumerate() {
        let base = y + h * 0.5 + size * 0.36;
        let off = dis.get(i).copied().unwrap_or(false);
        if chosen == Some(i) {
            let lit = if off {
                mix(p.key_on, frame_ink, 0.5)
            } else {
                p.key_on
            };
            // Its face as dark as its white word at 4.5:1 needs (the copper is lighter in
            // Paper), its top lit as the board lights it.
            let (top, foot) = (
                ensure_contrast(mix(lit, WHITE, 0.15), p.key_on_ink, 4.6),
                ensure_contrast(lit, p.key_on_ink, 4.6),
            );
            b.rrect(
                m.r(kx + 2.0, y + 2.0, cw - 4.0, h - 4.0),
                3.0 * k,
                Fill::V(top, foot),
            );
            if p.glow > 0.0 && !off {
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
            if hover == Some(i) && !off {
                b.rrect(
                    m.r(kx + 2.0, y + 2.0, cw - 4.0, h - 4.0),
                    3.0 * k,
                    Fill::Solid(with_alpha(WHITE, if p.light { 0.35 } else { 0.06 })),
                );
            }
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

/// `v` with a sign always, a true minus.
pub(super) fn plus(v: f32, dec: usize, b: &mut String) {
    let p = 10f32.powi(dec as i32);
    if (v * p).round() >= 0.0 {
        b.push('+');
    }
    signed(v, dec, b);
}

fn db(v: f32, b: &mut String) {
    modfx::db_pill(v, b);
}

fn pct(v: f32, b: &mut String) {
    signed(v * 100.0, 0, b);
    b.push_str(" %");
}

fn bias(v: f32, b: &mut String) {
    plus(v * 100.0, 0, b);
    b.push_str(" %");
}

fn lo(v: f32, b: &mut String) {
    if v <= 20.5 {
        b.push_str(frame::tr("sat.off"));
    } else {
        controls::write_readout(v, "Hz", b);
    }
}

fn hi(v: f32, b: &mut String) {
    if v >= 19_999.0 {
        b.push_str(frame::tr("sat.off"));
    } else {
        controls::write_readout(v, "Hz", b);
    }
}

fn bits(v: f32, b: &mut String) {
    if v >= 23.99 {
        b.push_str(frame::tr("sat.off"));
    } else {
        let _ = write!(b, "{v:.1} bit");
    }
}

fn rate(v: f32, b: &mut String) {
    if v >= 49_999.0 {
        b.push_str(frame::tr("sat.off"));
    } else {
        controls::write_readout(v, "Hz", b);
    }
}

/// Each knob's readout, by key.
fn pill_of(key: &str) -> fn(f32, &mut String) {
    match key {
        "drive" | "tone" | "out" => db,
        "bias" => bias,
        "lo_cut" => lo,
        "hi_cut" => hi,
        "bits" => bits,
        "rate" => rate,
        _ => pct,
    }
}

// ---- the knobs -------------------------------------------------------------------------

/// A knob of the face where the board draws it (`cell` in
/// `tools/design/r51faces6/fervor.py`): its name's baseline at `top + 11`, its centre
/// `top + 30 + r` down, its value's baseline `r + 21` under the centre; `half` the cell's
/// half width (its neighbours' room).
#[derive(Copy, Clone, Debug)]
pub(super) struct Kn {
    pub key: &'static str,
    pub cx: f32,
    pub top: f32,
    pub r: f32,
    pub label: &'static str,
    pub lsize: f32,
    pub half: f32,
}

const fn kn(key: &'static str, cx: f32, top: f32, half: f32, label: &'static str) -> Kn {
    Kn {
        key,
        cx,
        top,
        r: 21.0,
        label,
        lsize: 12.0,
        half,
    }
}

impl Kn {
    /// Its centre (board).
    pub fn c(&self) -> (f32, f32) {
        (self.cx, self.top + 30.0 + self.r)
    }

    /// Its value's size: the hero's a little larger.
    fn vsize(&self) -> f32 {
        if self.r > 30.0 {
            13.0
        } else {
            12.5
        }
    }

    /// Its cell (board): from its name to under its value.
    pub fn rect(&self) -> (f32, f32, f32, f32) {
        let (_, cy) = self.c();
        (
            self.cx - self.half,
            self.top,
            2.0 * self.half,
            cy + self.r + 27.0 - self.top,
        )
    }
}

/// How far TONE's, CRUSH's and OUTPUT's rows sit under DRIVE's (board points): their
/// contents centred in the plates' free height, the match key level with the knobs' names.
const LOW_DY: f32 = 20.0;

/// The deck's knobs: Drive (the hero), the model's character (named for the model) and the
/// bias; the tone; the crush; the mix and the output.
pub(super) const DECK: [Kn; 10] = [
    Kn {
        r: 40.0,
        lsize: 13.0,
        // A point under the board's 456: half an em from DRIVE's title to its name.
        ..kn("drive", 92.0, 457.0, 56.0, "fx.sat.drive")
    },
    kn("char", 214.0, 458.0, 44.0, "fx.sat.char"),
    kn("bias", 306.0, 458.0, 40.0, "fx.sat.bias"),
    // TONE, CRUSH and OUTPUT: their rows in the middle of the plates' free height (DRIVE's
    // row stays up, the ×100 key under it).
    kn("lo_cut", 436.0, 458.0 + LOW_DY, 40.0, "fx.sat.lo_cut"),
    kn("tone", 518.0, 458.0 + LOW_DY, 40.0, "fx.sat.tone"),
    kn("hi_cut", 600.0, 458.0 + LOW_DY, 40.0, "fx.sat.hi_cut"),
    kn("bits", 688.0, 458.0 + LOW_DY, 35.0, "fx.sat.bits"),
    kn("rate", 758.0, 458.0 + LOW_DY, 35.0, "fx.sat.rate"),
    kn("mix", 846.0, 458.0 + LOW_DY, 37.0, "fx.sat.mix"),
    kn("out", 922.0, 458.0 + LOW_DY, 37.0, "fx.sat.out"),
];

/// The foot of a cell, where its value is printed and typed: its last 20 points, across it.
fn foot(r: Rect, s: &Style) -> Rect {
    Rect::from_min_max(pos2(r.left(), r.bottom() - 22.0 * s.k), r.max)
}

/// A knob's cell as the board draws it: its name, the chicken head, its value; the
/// modulation's marks.
#[allow(clippy::too_many_arguments)]
fn knob_face(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &FervorInk,
    kn: &Kn,
    st: KitState,
    l: &CellLook<'_>,
    dim: bool,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let off = dim || st.disabled;
    let label = if off { off_ink(p, p.plate) } else { p.label };
    sans(kn.lsize, label).put(
        b,
        s,
        m,
        (kn.cx, kn.top + 11.0),
        2.0 * kn.half,
        Align2::CENTER_CENTER,
        Src::Key(kn.label),
    );
    let (cx, cy) = kn.c();
    let c = m.p(cx, cy);
    let look = KnobLook {
        v: kl.value,
        default: kl.default,
        off,
        hot: st.hovered || st.active,
    };
    chicken(b, m, p, c, kn.r, look);
    let ink = if off { off_ink(p, p.plate) } else { p.ink };
    let unit = if off { ink } else { p.dim };
    value(
        b,
        s,
        m,
        (cx, cy + kn.r + 21.0),
        l.value,
        kn.vsize(),
        (ink, unit),
        egui::Align::Center,
    );
    bd::marks(b, c, (kn.r + 6.0) * m.k, s, st, l);
}

/// A knob on its parameter: the kit's cell with every gesture (drag, wheel, keys, typing,
/// reset, its menu, learn, modulation), one undo step per gesture; `name` what learn and the
/// help call it (as Classic does); `enabled` false draws it dimmed and takes no hand, `why`
/// its help then. Returns its rect on screen.
#[allow(clippy::too_many_arguments)]
pub(super) fn cell(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FervorInk,
    kn: &Kn,
    name: Option<&'static str>,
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
        let mut cell = controls::Cell::param(info, v)
            .size(controls::Size::M)
            .format(&pill)
            .face(controls::Face {
                size: r.size() / s.k,
                value: foot,
                paint: &paint,
            });
        if let Some(n) = name {
            cell = cell.label(Src::Key(kn.label)).name(n);
        }
        let out = cell.show_in(c, s, host, kn.key);
        if let Some(v) = out.changed {
            host.set(kn.key, v, Some(kn.key));
        }
        if out.done {
            host.end_gesture();
        }
    });
    if !enabled {
        let resp = ui.interact(r, ui.id().with(("proj-off", kn.key)), Sense::hover());
        if resp.hovered() {
            if let Some(why) = why {
                hint::set_text(ui.ctx(), frame::tr(kn.label), frame::tr(why), Caps::NONE);
            }
        }
    }
    r
}

/// A stepped parameter's name as Classic's controls name it: its label.
pub(super) fn label_of(host: &dyn FxHost, key: &str) -> &'static str {
    host.spec()
        .param(key)
        .map_or("", |i| frame::tr(i.label_key))
}

/// A stepped parameter as keys at board `(x, y, w, h)`: a click on key `i` sets it to `i`, one
/// undo step; right-click learns it (named as Classic names it); `whole` false dims the keys
/// and takes no click (they still learn). Writes the keys' rects.
#[allow(clippy::too_many_arguments)]
pub(super) fn seg_param(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FervorInk,
    (x, y, w, h): (f32, f32, f32, f32),
    labels: &[Src<'_>],
    (key, size): (&'static str, f32),
    whole: bool,
    out: &mut [Rect],
) {
    let name = label_of(host, key);
    let now = host.spec().get(key).round().max(0.0) as usize;
    let cells = seg_cells(ui.ctx(), s, m, labels, (x, w), size);
    let mut hover = None;
    for (i, (slot, &(kx, cw))) in out.iter_mut().zip(&cells).enumerate() {
        let rect = m.r(kx, y, cw, h);
        *slot = rect;
        let resp = ui.interact(rect, ui.id().with(("proj-seg", key, i)), Sense::click());
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, whole, i == now, name)
        });
        if resp.hovered() {
            hover = Some(i);
            hint::set_text(ui.ctx(), name, "", Caps::PARAM);
        }
        let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
        if resp.clicked() && !learnt && whole && i != now {
            host.set(key, i as f32, None);
        }
    }
    let dis = [!whole; 8];
    with_brush(ui.painter(), |b| {
        seg(
            b,
            s,
            m,
            p,
            (x, y, w, h),
            labels,
            Some(now),
            &dis[..labels.len().min(8)],
            hover,
            size,
        );
    });
}

/// A switch on its parameter as a bat key at board `(x, y, w, h)`; right-click learns it.
/// Returns its rect on screen.
#[allow(clippy::too_many_arguments)]
pub(super) fn bat_param(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FervorInk,
    (x, y, w, h): (f32, f32, f32, f32),
    key: &'static str,
    word: Src<'_>,
    tip: &'static str,
) -> Rect {
    let r = m.r(x, y, w, h);
    let on = host.spec().get(key) >= 0.5;
    let name = label_of(host, key);
    let resp = ui.interact(r, ui.id().with(("proj-bat", key)), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, name));
    let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
    if resp.clicked() && !learnt {
        host.set(key, if on { 0.0 } else { 1.0 }, None);
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, frame::tr(tip), Caps::PARAM);
    }
    let hover = resp.hovered();
    with_brush(ui.painter(), |b| {
        bat_key(b, s, m, p, (x, y, w, h), word, on, hover);
    });
    r
}

// ---- the face --------------------------------------------------------------------------

/// Everything the projection draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tl: &[f32; 64],
    ss: &SatSettings,
) {
    let m = Map::window_of(body, WINDOW.0, WINDOW.1);
    let s = modfx::body(s).scaled(m.k);
    // The room from the theme as installed (the style a unit's frame hands its body may
    // carry a display's ground).
    let p = FervorPal::pick(&FERVOR_ROOMS, &crate::kit::tokens::current());
    let now = ui.input(|i| i.time);
    st.proj.heard(tl, now);
    super::harm::keep(st, ui, ss);
    if st.curve.as_ref().is_none_or(|d| d.settings != *ss) {
        st.curve = Some(super::curve::Drawn::of(ss));
    }
    let mut hits = std::mem::take(&mut st.proj.hits);
    with_brush(&ui.painter_at(body), |b| {
        tolex(b, &p, body);
        printed(b, &s, &m, &p);
    });
    models(host, ui, &s, &m, &p, ss, &mut hits);
    super::proj_box::projection(host, st, ui, &s, &m, &p, tl, ss, &mut hits);
    super::proj_box::harmonics(host, st, ui, &s, &m, &p, ss, &mut hits);
    deck(host, ui, &s, &m, &p, ss, tl, &mut hits);
    st.proj.hits = hits;
}

/// What is printed on the covering and the plates and does not move: «MODEL», the plates
/// and their names, ×100's note, the match's well.
fn printed(b: &mut Brush, s: &Style, m: &Map, p: &FervorInk) {
    // «MODEL» on a patch of the covering's ground, 4 left of the board's 16: the tolex's
    // grain (strong in Paper) runs through no letter at any text size, and Spanish «MODELO»
    // ends 5 points before the first key.
    let words = cond(12.0, p.legend, 0.12);
    let tw = text_w(b.ctx(), s, m, &words, Src::Key("fx.sat.model"));
    b.rrect(
        m.r(8.0, 60.0, tw.min(54.0) + 8.0, 22.0),
        3.0 * m.k,
        Fill::Solid(p.tolex0),
    );
    words.put(
        b,
        s,
        m,
        (12.0, 71.0),
        54.0,
        Align2::LEFT_CENTER,
        Src::Key("fx.sat.model"),
    );
    plate(b, m, p, (706.0, 46.0, 380.0, 374.0), false);
    title(
        b,
        s,
        m,
        p,
        (718.0, 66.0),
        356.0,
        Src::Key("sat.card.harmonics"),
    );
    for ((x, w), key) in [
        (14.0, 368.0),
        (390.0, 252.0),
        (650.0, 146.0),
        (804.0, 282.0),
    ]
    .into_iter()
    .zip([
        "sat.card.drive",
        "sat.card.tone",
        "sat.card.crush",
        "sat.card.output",
    ]) {
        plate(b, m, p, (x, 428.0, w, 182.0), true);
        title(b, s, m, p, (x + 12.0, 450.0), w - 24.0, Src::Key(key));
    }
    sans(11.5, p.dim).put(
        b,
        s,
        m,
        (278.0, 591.5),
        92.0,
        Align2::LEFT_CENTER,
        Src::Key("sat.boost_note"),
    );
    part::well(
        b,
        m.r(962.0, 504.0 + LOW_DY, 112.0, 24.0),
        3.0 * m.k,
        p.well,
        p.well_edge,
        WHITE,
        m.k,
    );
}

/// The seven models as a row of keys, each with its own transfer drawn; right-click learns
/// the model.
fn models(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FervorInk,
    ss: &SatSettings,
    hits: &mut Hits,
) {
    let (x, y, w, h) = (70.0, 46.0, 628.0, 40.0);
    let n = MODEL_KEYS.len();
    let kw = (w - 4.0 * (n - 1) as f32) / n as f32;
    let now = ss.model.index();
    let name = label_of(host, "model");
    // The names at the board's 12.5, never set smaller to fit.
    let size = 12.5f32;
    // The name's room: right of the glyph, 5 short of the key's edge.
    let room = kw - 29.0 - 5.0;
    for (i, key) in MODEL_KEYS.iter().enumerate() {
        let kx = x + i as f32 * (kw + 4.0);
        let r = m.r(kx, y, kw, h);
        hits.models[i] = r;
        let resp = ui.interact(r, ui.id().with(("proj-model", i)), Sense::click());
        resp.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::RadioButton,
                true,
                i == now,
                frame::tr(key),
            )
        });
        let learnt = controls::stepped_offer(ui, s, host, "model", name, &resp);
        if resp.clicked() && i != now && !learnt {
            host.set("model", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(
                ui.ctx(),
                frame::tr(key),
                frame::tr(MODEL_WORDS[i]),
                Caps::NONE,
            );
        }
        let on = i == now;
        let hover = resp.hovered() && !on;
        with_brush(ui.painter(), |b| {
            let k = m.k;
            b.rrect(
                m.r(kx, y + 1.5, kw, h),
                4.0 * k,
                Fill::Solid(with_alpha(BLACK, 0.35)),
            );
            let mut face = if on { p.key_on } else { p.key };
            if hover {
                face = mix(face, WHITE, if p.light { 0.3 } else { 0.06 });
            }
            b.rrect(
                r,
                4.0 * k,
                Fill::V(mix(face, WHITE, 0.10), mix(face, BLACK, 0.12)),
            );
            b.rrect_stroke(
                r,
                4.0 * k,
                if on { 1.4 } else { 0.8 } * k,
                if on { p.acc } else { p.edge },
            );
            let ink = if on { p.key_on_ink } else { p.acc };
            super::glyph(
                b,
                m.r(kx + 6.0, y + 9.0, 18.0, h - 18.0),
                Model::from_index(i),
                ink,
                k,
            );
            let words = if on { p.key_on_ink } else { p.key_ink };
            cond_plain(size, words, on).put(
                b,
                s,
                m,
                (kx + 29.0, y + h * 0.5 + size * 0.36),
                room + 2.0,
                Align2::LEFT_CENTER,
                Src::Key(key),
            );
        });
    }
}

/// The deck: Drive, the model's character and the bias with ×100; the tone; the crush; the
/// mix, the output, the level match with its gain, and the channels.
#[allow(clippy::too_many_arguments)]
fn deck(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FervorInk,
    ss: &SatSettings,
    tl: &[f32; 64],
    hits: &mut Hits,
) {
    let model = ss.model.index();
    for (i, kn) in DECK.iter().enumerate() {
        hits.knobs[i] = if kn.key == "char" {
            // Named for what it does in the model, as Classic names it; idle with a drawn
            // curve.
            let kn = Kn {
                label: CHAR_KEYS[model],
                ..*kn
            };
            cell(
                host,
                ui,
                s,
                m,
                p,
                &kn,
                Some(frame::tr(CHAR_KEYS[model])),
                ss.model != Model::Curve,
                Some("sat.cw.6"),
            )
        } else {
            cell(host, ui, s, m, p, kn, None, true, None)
        };
    }
    hits.boost = bat_param(
        host,
        ui,
        s,
        m,
        p,
        (178.0, 574.0, 92.0, 26.0),
        "boost",
        Src::Key("fx.sat.boost"),
        "sat.boost_note",
    );
    hits.auto = bat_param(
        host,
        ui,
        s,
        m,
        p,
        (962.0, 468.0 + LOW_DY, 112.0, 26.0),
        "auto",
        Src::Key("sat.match"),
        "sat.match_tip",
    );
    // The match's gain in its well (0 while it is off).
    let gain = if ss.auto_gain {
        tl[telemetry::MATCH]
    } else {
        0.0
    };
    let well = m.r(962.0, 504.0 + LOW_DY, 112.0, 24.0);
    let resp = ui.interact(well, ui.id().with("proj-match"), Sense::hover());
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("sat.match"),
            frame::tr("sat.match_tip"),
            Caps::NONE,
        );
    }
    let mut text = String::new();
    plus(gain, 1, &mut text);
    text.push_str(" dB");
    with_brush(ui.painter(), |b| {
        let ink = if ss.auto_gain {
            p.ink
        } else {
            off_ink(p, p.well)
        };
        value(
            b,
            s,
            m,
            (1018.0, 521.0 + LOW_DY),
            &text,
            12.5,
            (ink, if ss.auto_gain { p.dim } else { ink }),
            egui::Align::Center,
        );
    });
    let chans = [
        Src::Key("sat.chan_short.0"),
        Src::Key("sat.chan_short.1"),
        Src::Key("sat.chan_short.2"),
    ];
    seg_param(
        host,
        ui,
        s,
        m,
        p,
        (962.0, 544.0 + LOW_DY, 112.0, 26.0),
        &chans,
        ("chan", 11.5),
        true,
        &mut hits.chan,
    );
}
