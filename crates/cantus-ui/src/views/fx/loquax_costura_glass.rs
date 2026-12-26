//! «La costura»'s glass (round 51, sixth batch; the approved board
//! `docs/round51/faces6/loquax-A.png`): one phosphor screen split by a seam, and the seam is
//! the frequency axis.
//!
//! - **Above the seam** what each band says now — the vocoded output
//!   (`cantus_engine::fx::loquax::T_BANDS`, through today's [`View`]: the phosphor's fall,
//!   the peak held) as green cells lit from the seam up, 3 dB a cell; the band levels
//!   (`b0` … `b63`) as short bars across the columns, **drawn** by dragging across the half
//!   as today (−24 dB at the seam, +12 dB under the ticks; one stroke, one undo step); the
//!   formant's ticks along the top (the analysis bands green, the synthesis bands violet,
//!   moved by the formant).
//! - **Below it**, mirrored, what the carrier gives each band, violet: the synthesiser's
//!   saw and pulse on the note it plays and its noise, through the bank's own bands
//!   ([`carrier`]; the engine sends no carrier bands — the face reads them from the
//!   settings). A track's sound as the carrier is heard, not drawn: the half says so.
//! - **The left column**: the object the voice speaks into rising from the seam (`obj`, as
//!   today), the voice's needle, who speaks, the Consonant and Hold lamps; under the seam
//!   the carrier — the robot's note on a small keyboard, its lamp, its needle and its words.

use super::super::board::Map;
use super::super::frame::tr;
use super::super::fxa_cells::note_pill;
use super::super::host::FxHost;
use super::costura_parts::{self as parts, BLACK, WHITE};
use super::display::{Reading, View};
use super::{art, objects};
use crate::kit::board as part;
use crate::kit::color::{ensure_contrast, mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::LoquaxInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use cantus_core::fx::loquax::{BAND_KEYS, MAX_BANDS};
use cantus_core::EffectSpec;
use cantus_dsp::loquax::bank::layout;
use cantus_engine::fx::loquax::SHOWN;
use egui::{Align2, Color32, Pos2, Rect, Sense};

/// The glass inside its bezel (board `x, y, w, h`).
pub const GLASS: (f32, f32, f32, f32) = (16.0, 44.0, 1308.0, 376.0);
/// The seam: the frequency axis between the halves (board y).
const SEAM0: f32 = 224.0;
const SEAM1: f32 = 244.0;
/// The bank's width (board x).
const BX0: f32 = 318.0;
const BX1: f32 = 1306.0;
/// The output's cells (from the seam up) and the carrier's (from the seam down), board y.
const OUT0: f32 = 90.0;
const OUT1: f32 = 216.0;
const CAR0: f32 = 252.0;
const CAR1: f32 = 378.0;
/// Cells in a column: 3 dB each, −54 … 0 dB.
const CELLS: usize = 18;
/// The band levels' lane: +12 dB under the formant's ticks, −24 dB at the seam.
const LANE0: f32 = 84.0;
const LANE1: f32 = OUT1;
/// The formant's ticks (board y): the analysis bands' from `TICK0`, the synthesis bands'
/// under them to `TICK2`.
const TICK0: f32 = 72.0;
const TICK1: f32 = 80.0;
const TICK2: f32 = 84.0;

/// What the glass drew (tests read it).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Drawn {
    /// The bands drawn.
    pub bands: usize,
    /// Each band's lit cells: the output's, above the seam.
    pub out: [u8; MAX_BANDS],
    /// The carrier's below it, when it is drawn (the synthesiser sounds).
    pub carrier: Option<[u8; MAX_BANDS]>,
    /// The note lit on the carrier's keyboard (the robot's).
    pub note: Option<i32>,
}

impl Default for Drawn {
    fn default() -> Self {
        Drawn {
            bands: 0,
            out: [0; MAX_BANDS],
            carrier: None,
            note: None,
        }
    }
}

/// The bank's frequency axis: its range with a margin (a fifth of an octave a side, as
/// today), log.
#[derive(Copy, Clone, Debug)]
struct Axis {
    f0: f32,
    f1: f32,
}

impl Axis {
    fn of(spec: &EffectSpec) -> Axis {
        Axis {
            f0: spec.get("lo") / 1.25,
            f1: spec.get("hi") * 1.25,
        }
    }

    /// A frequency's x (board).
    fn x(&self, hz: f32) -> f32 {
        let span = cantus_dsp::math::log2(self.f1 / self.f0).max(1e-3);
        BX0 + (BX1 - BX0) * cantus_dsp::math::log2(hz.max(1.0) / self.f0) / span
    }
}

/// The bank's columns (board x): each band's centre and its column, half-way (on the axis)
/// to its neighbours, a fine gap each side.
struct Columns {
    n: usize,
    c: [f32; MAX_BANDS],
    x0: [f32; MAX_BANDS],
    x1: [f32; MAX_BANDS],
    /// Each band's centre, Hz.
    hz: [f32; MAX_BANDS],
}

fn bands_of(spec: &EffectSpec) -> usize {
    spec.get("bands").round().clamp(8.0, MAX_BANDS as f32) as usize
}

fn columns(spec: &EffectSpec, axis: &Axis) -> Columns {
    let n = bands_of(spec);
    let (lo, hi, width) = (spec.get("lo"), spec.get("hi"), spec.get("width"));
    let mut cols = Columns {
        n,
        c: [0.0; MAX_BANDS],
        x0: [0.0; MAX_BANDS],
        x1: [0.0; MAX_BANDS],
        hz: [0.0; MAX_BANDS],
    };
    for i in 0..n {
        cols.hz[i] = layout(i, n, lo, hi, width).0;
        cols.c[i] = axis.x(cols.hz[i]);
    }
    for i in 0..n {
        let left = if i > 0 {
            0.5 * (cols.c[i - 1] + cols.c[i])
        } else {
            cols.c[0] - 0.5 * (cols.c[1] - cols.c[0])
        };
        let right = if i + 1 < n {
            0.5 * (cols.c[i] + cols.c[i + 1])
        } else {
            cols.c[i] + 0.5 * (cols.c[i] - cols.c[i - 1])
        };
        let gap = ((right - left) * 0.12).clamp(0.6, 3.0);
        cols.x0[i] = left + gap;
        cols.x1[i] = right - gap;
    }
    cols
}

/// What the synthesiser gives each band (the board's law), in dB under its loudest band
/// and 4 more: its saw (1/h) and its pulse at its width (2·|sin πhw|/h) on the note it
/// plays — the robot's note, with the octave — and its noise spread evenly over the
/// spectrum, summed in each band's own edges (`layout`). False when the carrier is a
/// track's sound (the sidechain, or this track when the roles are swapped) or the
/// oscillators are silent: nothing to draw.
pub(super) fn carrier(spec: &EffectSpec, out: &mut [f32; MAX_BANDS]) -> bool {
    if spec.get("swap") >= 0.5 || spec.get("src").round() < 0.5 {
        return false;
    }
    let n = bands_of(spec);
    let (lo, hi, width) = (spec.get("lo"), spec.get("hi"), spec.get("width"));
    let note = spec.get("rnote").round() + 12.0 * spec.get("oct").round();
    let f0 = 440.0 * cantus_dsp::math::exp2((note - 69.0) / 12.0);
    let (saw, pulse, pw, noise) = (
        spec.get("saw"),
        spec.get("pulse"),
        spec.get("pw"),
        spec.get("noise"),
    );
    let mut most = 0.0f32;
    for (i, e) in out.iter_mut().enumerate().take(n) {
        let (_, a, z) = layout(i, n, lo, hi, width);
        let mut sum = 0.0f32;
        let mut h = (a / f0).ceil().max(1.0);
        while h * f0 < z && h <= 400.0 {
            let s = saw / h;
            let q = pulse * 2.0 * cantus_dsp::math::sin(std::f32::consts::PI * h * pw).abs() / h;
            sum += s * s + q * q;
            h += 1.0;
        }
        sum += noise * noise * (z - a) / 20_000.0 * 40.0;
        *e = sum;
        most = most.max(sum);
    }
    if most <= 1e-12 {
        return false;
    }
    for e in out.iter_mut().take(n) {
        *e = 10.0 * cantus_dsp::math::log10(*e / most + 1e-12) - 4.0;
    }
    true
}

/// A level's lit cells, −54 … 0 dB, 3 dB a cell.
fn cells_of(db: f32) -> usize {
    ((db + 54.0) / 3.0).round().clamp(0.0, CELLS as f32) as usize
}

/// A band level, −24 … +12 dB, as its bar's y in the lane (board).
fn lane_y(db: f32) -> f32 {
    LANE1 - ((db + 24.0) / 36.0).clamp(0.0, 1.0) * (LANE1 - LANE0)
}

/// The band whose column's centre is nearest `x` (screen).
fn band_at(m: &Map, cols: &Columns, x: f32) -> usize {
    let dist = |i: usize| (m.p(cols.c[i], 0.0).x - x).abs();
    (0..cols.n)
        .min_by(|&a, &b| dist(a).total_cmp(&dist(b)))
        .unwrap_or(0)
}

/// The band levels drawn by the pointer, as today: pressed on the upper half and dragged,
/// each band the stroke crosses takes the level at the pointer's height (−24 … +12 dB, half
/// a decibel apart; within a decibel of 0 it snaps to 0). One stroke is one step of undo.
/// The lane on screen.
pub(super) fn draw_levels(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    m: &Map,
    drawing: &mut Option<Pos2>,
) -> Rect {
    let lane = m.r(BX0, LANE0, BX1 - BX0, LANE1 - LANE0);
    let resp = ui.interact(lane, ui.id().with("costura-bands"), Sense::click_and_drag());
    let pointer = resp
        .interact_pointer_pos()
        .filter(|_| resp.is_pointer_button_down_on());
    if let Some(pt) = pointer {
        let spec = host.spec().clone();
        let cols = columns(&spec, &Axis::of(&spec));
        let from = drawing.unwrap_or(pt);
        let (a, z) = (band_at(m, &cols, from.x), band_at(m, &cols, pt.x));
        // `i` is the band between the two the pointer crossed, its place in the sweep too.
        #[allow(clippy::needless_range_loop)]
        for i in a.min(z)..=a.max(z) {
            let t = if a == z {
                1.0
            } else {
                (i as f32 - a as f32) / (z as f32 - a as f32)
            };
            let y = from.y + (pt.y - from.y) * t;
            let u = ((lane.max.y - y) / lane.height()).clamp(0.0, 1.0);
            let mut db = ((-24.0 + 36.0 * u) * 2.0).round() / 2.0;
            if db.abs() < 1.0 {
                db = 0.0;
            }
            let key = BAND_KEYS[i];
            if (spec.get(key) - db).abs() > 1e-4 {
                host.set(key, db, Some("loquax-bands"));
            }
        }
        *drawing = Some(pt);
    }
    if (resp.drag_stopped() || resp.clicked()) && drawing.is_some() {
        *drawing = None;
        host.end_gesture();
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            tr("loquax.hint.bands"),
            tr("loquax.hint.bands_tip"),
            Caps::NONE,
        );
    }
    lane
}

/// What the glass shows now: the reading, the view's memory (the cells' fall, the peaks,
/// the needles), the settings.
pub(super) struct Now<'a> {
    pub reading: &'a Reading,
    pub view: &'a View,
    pub spec: &'a EffectSpec,
}

/// The machined bezel round the screen (today's, the board's `bezel`), its four screws,
/// the phosphor glass and its faint scanlines.
pub(super) fn bezel(b: &mut Brush, m: &Map, p: &LoquaxInk) {
    let k = m.k;
    let (x, y, w, h) = GLASS;
    let rim = m.r(x - 6.0, y - 6.0, w + 12.0, h + 12.0);
    b.rrect(
        rim,
        9.0 * k,
        Fill::Stops(&[
            (0.0, mix(WHITE, BLACK, 0.35)),
            (0.5, mix(WHITE, BLACK, 0.48)),
            (1.0, mix(WHITE, BLACK, 0.62)),
        ]),
    );
    b.rrect_stroke(rim, 9.0 * k, k, mix(WHITE, BLACK, 0.82));
    let glass = m.r(x, y, w, h);
    b.rrect(glass, 5.0 * k, Fill::V(p.glass_hi, p.glass));
    b.rrect_stroke(glass, 5.0 * k, k, BLACK);
    let metal = mix(WHITE, BLACK, 0.45);
    for (sx, sy) in [
        (x - 1.0, y - 1.0),
        (x + w + 1.0, y - 1.0),
        (x - 1.0, y + h + 1.0),
        (x + w + 1.0, y + h + 1.0),
    ] {
        part::screw(b, m.p(sx, sy), 3.4 * k, metal, WHITE, BLACK);
    }
    let (x0, x1) = (m.p(x + 1.0, 0.0).x, m.p(x + w - 1.0, 0.0).x);
    let mut yy = y + 3.0;
    while yy < y + h {
        b.hline(x0, x1, m.p(0.0, yy).y, 0.6 * k, with_alpha(BLACK, 0.18));
        yy += 3.0;
    }
    // The left column's edge.
    b.vline(
        m.p(312.0, 0.0).x,
        m.p(0.0, y + 8.0).y,
        m.p(0.0, y + h - 8.0).y,
        k,
        p.g_grid,
    );
}

/// The meters' scale, dBFS, and where the red begins (as today's bridge).
const MARKS: [(f32, &str); 5] = [
    (-40.0, "\u{2212}40"),
    (-30.0, "\u{2212}30"),
    (-20.0, "\u{2212}20"),
    (-10.0, "\u{2212}10"),
    (0.0, "0"),
];

/// A needle meter in its own window at board `(x, y, w, h)` (the board's `needle`): the
/// scale (−40 … 0 dBFS) and its red, the needle at `swing` (0 … 1, the view's ballistics),
/// its word in the lower left and the level in the lower right.
#[allow(clippy::too_many_arguments)]
fn needle(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LoquaxInk,
    (x, y, w, h): (f32, f32, f32, f32),
    (word, col, ink): (&'static str, Color32, Color32),
    swing: f32,
    level: Option<f32>,
) {
    let k = m.k;
    b.rrect(
        m.r(x, y, w, h),
        4.0 * k,
        Fill::Solid(mix(p.glass, BLACK, 0.35)),
    );
    b.rrect_stroke(m.r(x, y, w, h), 4.0 * k, k, p.g_grid);
    // The arc 2 inside the board's (h − 36): «−40» and «0» keep clear of the window's edge.
    let (cx, cy, r) = (x + w * 0.5, y + h - 14.0, h - 38.0);
    let c = m.p(cx, cy);
    let (a0, a1) = (215f32.to_radians(), 325f32.to_radians());
    let at = |t: f32| a0 + (a1 - a0) * t;
    b.arc(c, r * k, a0, a1, 1.2 * k, p.g_dim, false);
    b.arc(c, r * k, at(0.75), a1, 2.4 * k, s.t.danger, false);
    let label = parts::print(11.0, p.g_dim, Weight::Medium, 0.0);
    for (db, text) in MARKS {
        let a = at((db + 40.0) / 40.0);
        b.segment(
            part::at(c, r * k, a),
            part::at(c, (r + 6.0) * k, a),
            1.2 * k,
            p.g_dim,
            false,
        );
        // The scale's two ends 3 further in along it.
        let inward = if db <= -40.0 {
            3.0
        } else if db >= 0.0 {
            -3.0
        } else {
            0.0
        };
        let (lx, ly) = (
            cx + (r + 14.0) * cantus_dsp::math::cos(a) + inward,
            cy + (r + 14.0) * cantus_dsp::math::sin(a),
        );
        label.put(
            b,
            s,
            m,
            (lx, ly + 4.0),
            30.0,
            Align2::CENTER_CENTER,
            Src::Str(text),
        );
    }
    // The needle from a third of its length out, its pivot under the window's foot as a
    // VU's is: the word in the lower left never has the needle across it.
    let a = at(swing.clamp(0.0, 1.0));
    b.segment(
        part::at(c, r * 0.34 * k, a),
        part::at(c, (r + 2.0) * k, a),
        1.8 * k,
        col,
        true,
    );
    parts::caps(11.0, ink, Weight::SemiBold, 0.08).put(
        b,
        s,
        m,
        (x + 8.0, y + h - 8.0),
        w * 0.55,
        Align2::LEFT_CENTER,
        Src::Key(word),
    );
    if let Some(db) = level {
        let mut t = String::with_capacity(10);
        parts::plus(db.max(-99.0), 0, &mut t);
        t.push_str(" dB");
        parts::mono(11.5, p.g_ink).put(
            b,
            s,
            m,
            (x + w - 8.0, y + h - 8.0),
            w * 0.4,
            Align2::RIGHT_CENTER,
            Src::Str(&t),
        );
    }
}

/// The carrier's keyboard: one octave from C at board `(x, y)`, `w` wide; the robot's note
/// lit violet with its name on it.
#[allow(clippy::too_many_arguments)]
fn keyboard(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LoquaxInk,
    (x, y, w): (f32, f32, f32),
    note: Option<i32>,
) {
    let k = m.k;
    let kw = w / 7.0;
    // The white keys' places by pitch class, the black keys' after which white key.
    const WHITE_OF: [Option<usize>; 12] = [
        Some(0),
        None,
        Some(1),
        None,
        Some(2),
        Some(3),
        None,
        Some(4),
        None,
        Some(5),
        None,
        Some(6),
    ];
    const BLACK_AFTER: [(usize, usize); 5] = [(1, 0), (3, 1), (6, 3), (8, 4), (10, 5)];
    let class = note.map(|n| n.rem_euclid(12) as usize);
    for i in 0..7 {
        let lit = class.and_then(|c| WHITE_OF[c]) == Some(i);
        let r = m.r(x + i as f32 * kw, y, kw - 1.0, 34.0);
        let fill = if lit { p.vio } else { mix(WHITE, p.dim, 0.18) };
        b.rrect(r, 2.0 * k, Fill::Solid(fill));
        b.rrect_stroke(r, 2.0 * k, 0.6 * k, BLACK);
    }
    for (c, after) in BLACK_AFTER {
        let lit = class == Some(c);
        let r = m.r(x + (after + 1) as f32 * kw - kw * 0.3, y, kw * 0.6, 20.0);
        b.rrect(r, 1.5 * k, Fill::Solid(if lit { p.vio } else { p.body }));
    }
    if let (Some(n), Some(c)) = (note, class) {
        let place = WHITE_OF[c].map_or_else(
            || {
                let after = BLACK_AFTER
                    .iter()
                    .find(|(bc, _)| *bc == c)
                    .map_or(0, |(_, a)| *a);
                (after + 1) as f32
            },
            |i| i as f32 + 0.5,
        );
        let mut t = String::with_capacity(6);
        note_pill(n as f32, &mut t);
        // The note rides on a deep violet tag of its own width, light on it: it never runs
        // over a key's edge and reads at 4.5:1.
        let fill = mix(p.vio, BLACK, 0.5);
        let ink = ensure_contrast(WHITE, fill, 4.6);
        let words = parts::print(11.0, ink, Weight::SemiBold, 0.0);
        let tw = parts::text_w(b.ctx(), s, m, &words, Src::Str(&t)) + 8.0;
        let cx = (x + place * kw).clamp(x + tw * 0.5, x + w - 1.0 - tw * 0.5);
        let tag = m.r(cx - tw * 0.5, y + 20.5, tw, 15.0);
        b.rrect(tag, 2.0 * k, Fill::Solid(fill));
        b.rrect_stroke(tag, 2.0 * k, 0.6 * k, BLACK);
        words.put(
            b,
            s,
            m,
            (cx, y + 30.0),
            tw,
            Align2::CENTER_CENTER,
            Src::Str(&t),
        );
    }
}

/// Who speaks: the voice's source (today's words).
fn voice_key(spec: &EffectSpec) -> &'static str {
    if spec.get("swap") >= 0.5 {
        "loquax.d.voice.key"
    } else {
        "loquax.d.voice.track"
    }
}

/// Where the carrier comes from (today's words).
fn carrier_key(spec: &EffectSpec) -> &'static str {
    match (spec.get("src").round() as i32, spec.get("swap") >= 0.5) {
        (_, true) => "loquax.d.carrier.track",
        (0, _) => "loquax.d.carrier.key",
        (2, _) => "loquax.d.carrier.both",
        _ => "loquax.d.carrier.synth",
    }
}

/// The left column: the object the voice speaks into rising from the seam (as the insert
/// keeps it, `obj`), the voice's needle, who speaks, the Consonant and Hold lamps; under the
/// seam the carrier's keyboard (the robot's note lit), the Robot lamp, the carrier's needle
/// and its words. The note lit, if any.
pub(super) fn left_column(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LoquaxInk,
    now: &Now<'_>,
) -> Option<i32> {
    let (spec, r, view) = (now.spec, now.reading, now.view);
    let swing = |i: usize| if r.seen { view.needle[i] } else { 0.0 };
    let stand = m.r(22.0, 50.0, 112.0, 190.0);
    match spec.get("obj").round() as i32 {
        1 => {
            objects::talk_box(b, s, stand, swing(0), p.green);
        }
        2 => {
            objects::desk_mic(b, s, stand, swing(0), p.green);
        }
        _ => {
            art::microphone(b, s, stand, swing(0), p.green);
        }
    }
    let level = |db: f32| (r.seen && db > -199.0).then_some(db);
    needle(
        b,
        s,
        m,
        p,
        (146.0, 56.0, 156.0, 104.0),
        ("loquax.d.voice", p.green_hi, p.green),
        swing(0),
        level(r.modulator_db),
    );
    parts::print(11.5, p.g_ink, Weight::Medium, 0.0).put(
        b,
        s,
        m,
        (146.0, 182.0),
        160.0,
        Align2::LEFT_CENTER,
        Src::Key(voice_key(spec)),
    );
    let lamps = [
        ("loquax.d.consonant", r.seen && r.gate > 0.5),
        (
            "loquax.d.hold",
            (r.seen && r.hold) || spec.get("hold") >= 0.5,
        ),
    ];
    for (i, (key, on)) in lamps.into_iter().enumerate() {
        let lx = 146.0 + i as f32 * 86.0;
        parts::lamp(b, m, p, (lx + 6.0, 204.0), 4.5, on, p.green);
        let ink = if on { p.g_ink } else { p.g_dim };
        parts::print(11.0, ink, Weight::Medium, 0.0).put(
            b,
            s,
            m,
            (lx + 16.0, 208.0),
            70.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
    }
    // The carrier's half.
    let robot = spec.get("robot") >= 0.5;
    let note = robot.then(|| spec.get("rnote").round() as i32);
    keyboard(b, s, m, p, (34.0, 262.0, 92.0), note);
    let lit = robot || (r.seen && r.robot);
    parts::lamp(b, m, p, (40.0, 318.0), 4.5, lit, p.vio);
    parts::print(
        11.0,
        if lit { p.g_ink } else { p.g_dim },
        Weight::Medium,
        0.0,
    )
    .put(
        b,
        s,
        m,
        (50.0, 322.0),
        86.0,
        Align2::LEFT_CENTER,
        Src::Key("loquax.l.robot"),
    );
    needle(
        b,
        s,
        m,
        p,
        (146.0, 256.0, 156.0, 104.0),
        ("loquax.d.carrier", p.vio_hi, p.vio),
        swing(1),
        level(r.carrier_db),
    );
    parts::print(11.5, p.g_ink, Weight::Medium, 0.0).put(
        b,
        s,
        m,
        (34.0, 384.0),
        272.0,
        Align2::LEFT_CENTER,
        Src::Key(carrier_key(spec)),
    );
    // The robot's drone and its note, or the synthesiser's voices sounding.
    let mut t = String::with_capacity(32);
    let ink = if let Some(n) = note {
        t.push_str(tr("loquax.d.robot"));
        t.push(' ');
        note_pill(n as f32, &mut t);
        p.vio_hi
    } else {
        use std::fmt::Write as _;
        let voices = if r.seen { r.voices } else { 0.0 };
        let _ = write!(t, "{} {voices:.0}", tr("loquax.d.voices"));
        p.g_dim
    };
    parts::print(11.5, ink, Weight::Medium, 0.0).put(
        b,
        s,
        m,
        (34.0, 404.0),
        272.0,
        Align2::LEFT_CENTER,
        Src::Str(&t),
    );
    note
}

/// A band's ladder of fine cells from the seam at `from` toward `to` (board y), across
/// `(x0, x1)`: `lit` cells in `on`, the held peak's cell in `hi`, the rest `off`.
#[allow(clippy::too_many_arguments)]
fn ladder(
    b: &mut Brush,
    m: &Map,
    (x0, x1): (f32, f32),
    (from, to): (f32, f32),
    lit: usize,
    peak: Option<usize>,
    (on, hi, off): (Color32, Color32, Color32),
) {
    let ch = (to - from).abs() / CELLS as f32;
    let up = to < from;
    for i in 0..CELLS {
        let y = if up {
            from - (i + 1) as f32 * ch
        } else {
            from + i as f32 * ch
        };
        let col = if peak == Some(i) {
            hi
        } else if i < lit {
            on
        } else {
            with_alpha(off, 0.9)
        };
        b.rrect(m.r(x0, y + 0.8, x1 - x0, ch - 1.6), m.k, Fill::Solid(col));
    }
}

/// The frequency marks written along the seam.
const HZ_MARKS: [(f32, &str); 5] = [
    (100.0, "100 Hz"),
    (300.0, "300 Hz"),
    (1_000.0, "1 kHz"),
    (3_000.0, "3 kHz"),
    (10_000.0, "10 kHz"),
];

/// The bank: the halves' captions and legends, the seam and its frequencies, each band's
/// column above it (the output, lit by the voice, its peak held; blooming at night) and
/// below it (what the carrier gives it), the band levels' bars and the formant's ticks.
pub(super) fn bank(b: &mut Brush, s: &Style, m: &Map, p: &LoquaxInk, now: &Now<'_>) -> Drawn {
    use std::fmt::Write as _;
    let k = m.k;
    let (spec, r, view) = (now.spec, now.reading, now.view);
    let axis = Axis::of(spec);
    let cols = columns(spec, &axis);
    let n = cols.n;
    // The captions: what each half shows, the formant's legend, the bank in words.
    parts::caps(11.5, p.g_ink, Weight::SemiBold, 0.08).put(
        b,
        s,
        m,
        (BX0, 66.0),
        600.0,
        Align2::LEFT_CENTER,
        Src::Key("loquax.d.bank"),
    );
    parts::caps(11.5, p.vio_hi, Weight::SemiBold, 0.08).put(
        b,
        s,
        m,
        (BX0, GLASS.1 + GLASS.3 - 10.0),
        660.0,
        Align2::LEFT_CENTER,
        Src::Key("face.loquax.gives"),
    );
    let legend = parts::print(11.5, p.g_dim, Weight::Medium, 0.0);
    let formant = spec.get("formant");
    let mut t = String::with_capacity(32);
    let f = (formant * 10.0).round() / 10.0;
    if f < 0.0 {
        let _ = write!(t, "{} \u{2212}{:.1} st", tr("loquax.l.formant"), -f);
    } else {
        let _ = write!(t, "{} +{:.1} st", tr("loquax.l.formant"), f.abs());
    }
    legend.put(
        b,
        s,
        m,
        (BX1, 66.0),
        300.0,
        Align2::RIGHT_CENTER,
        Src::Str(&t),
    );
    t.clear();
    let order = [4, 6, 8][spec.get("order").round().clamp(0.0, 2.0) as usize];
    let _ = write!(
        t,
        "{} {n} \u{b7} {} {order}",
        tr("loquax.l.bands"),
        tr("loquax.d.order")
    );
    legend.put(
        b,
        s,
        m,
        (BX1, GLASS.1 + GLASS.3 - 10.0),
        300.0,
        Align2::RIGHT_CENTER,
        Src::Str(&t),
    );
    // The seam and its frequencies (a mark near an end written inward of it).
    b.rrect(
        m.r(BX0 - 4.0, SEAM0, BX1 - BX0 + 8.0, SEAM1 - SEAM0),
        2.0 * k,
        Fill::Solid(mix(p.glass, BLACK, 0.6)),
    );
    let mark = parts::print(11.0, p.g_dim, Weight::Medium, 0.0);
    for (hz, text) in HZ_MARKS {
        if hz < axis.f0 || hz > axis.f1 {
            continue;
        }
        let x = axis.x(hz);
        let (lx, align) = if x > BX1 - 28.0 {
            (BX1, Align2::RIGHT_CENTER)
        } else if x < BX0 + 28.0 {
            (BX0, Align2::LEFT_CENTER)
        } else {
            (x, Align2::CENTER_CENTER)
        };
        let w = if align == Align2::CENTER_CENTER {
            60.0
        } else {
            56.0
        };
        mark.put(b, s, m, (lx, SEAM1 - 6.0), w, align, Src::Str(text));
    }
    // The columns.
    let mut drawn = Drawn {
        bands: n,
        ..Drawn::default()
    };
    let per = n.div_ceil(SHOWN).max(1);
    let mut car = [0.0f32; MAX_BANDS];
    let sounds = carrier(spec, &mut car);
    let mut car_lit = [0u8; MAX_BANDS];
    let db_of = |share: f32| share * 72.0 - 72.0;
    for i in 0..n {
        let g = (i / per).min(SHOWN - 1);
        let (x0, x1) = (cols.x0[i], cols.x1[i]);
        let (lit, peak) = if r.seen {
            let pk = db_of(view.peak[g]);
            let peak = (pk > -54.0).then(|| cells_of(pk).saturating_sub(1));
            (cells_of(db_of(view.lit[g])), peak)
        } else {
            (0, None)
        };
        if p.glow > 0.0 && lit > 0 {
            let top = OUT1 - (OUT1 - OUT0) * lit as f32 / CELLS as f32;
            b.rrect_soft(
                m.r(x0, top, x1 - x0, OUT1 - top).expand(2.0 * k),
                2.0 * k,
                Fill::Solid(with_alpha(p.green, 0.35 * p.glow.min(1.0))),
                6.0 * k,
            );
        }
        ladder(
            b,
            m,
            (x0, x1),
            (OUT1, OUT0),
            lit,
            peak,
            (p.green, p.green_hi, p.green_off),
        );
        drawn.out[i] = lit as u8;
        let cl = if sounds { cells_of(car[i]) } else { 0 };
        car_lit[i] = cl as u8;
        ladder(
            b,
            m,
            (x0, x1),
            (CAR0, CAR1),
            cl,
            None,
            (p.vio, p.vio_hi, p.vio_off),
        );
    }
    drawn.carrier = sounds.then_some(car_lit);
    if !sounds {
        // A track's sound carries: heard, not drawn — the half says so on a patch of glass.
        let words = parts::print(11.5, p.g_dim, Weight::Medium, 0.0);
        let src = Src::Key("face.loquax.unmeasured");
        let w = parts::text_w(b.ctx(), s, m, &words, src).min(BX1 - BX0 - 40.0);
        let (cx, cy) = ((BX0 + BX1) * 0.5, (CAR0 + CAR1) * 0.5);
        b.rrect(
            m.r(cx - w * 0.5 - 12.0, cy - 13.0, w + 24.0, 26.0),
            4.0 * k,
            Fill::Solid(with_alpha(p.glass, 0.92)),
        );
        words.put(b, s, m, (cx, cy + 4.0), w + 8.0, Align2::CENTER_CENTER, src);
    }
    // The band levels' bars (drawn by the pointer) and the formant's ticks.
    let bar = mix(p.g_ink, WHITE, 0.4);
    let ratio = cantus_dsp::math::exp2(formant / 12.0);
    // `i` names the band in its key and in the columns' four arrays.
    #[allow(clippy::needless_range_loop)]
    for i in 0..n {
        let y = lane_y(spec.get(BAND_KEYS[i]));
        b.hline(
            m.p(cols.x0[i] - 1.0, 0.0).x,
            m.p(cols.x1[i] + 1.0, 0.0).x,
            m.p(0.0, y).y,
            2.2 * k,
            bar,
        );
        let xa = m.p(cols.c[i], 0.0).x;
        b.vline(xa, m.p(0.0, TICK0).y, m.p(0.0, TICK1).y, 1.6 * k, p.green);
        let xs = axis.x((cols.hz[i] * ratio).clamp(axis.f0, axis.f1));
        b.vline(
            m.p(xs, 0.0).x,
            m.p(0.0, TICK1).y,
            m.p(0.0, TICK2).y,
            1.6 * k,
            p.vio,
        );
    }
    drawn
}
