//! Spatium as **the vault** (round 51, fifth batch; ADR 0190's way; the approved board
//! `docs/round51/faces5/spatium-A.png`, «Bóveda»): the decay by frequency is the hero. Low to
//! high runs across the vault, time rises from the strike at its floor, and the late field
//! fills it in six fading slices of 10 dB, so its roof is where every frequency has fallen
//! 60 dB — the decay curve itself, with the decay bands as handles (`space_vault_glass.rs`).
//! The pre-delay is the hatched floor the sound has not reached, the early reflections the
//! cyan sill over it; under them, on the same frequency axis, the octave table and the post
//! EQ's own lane. Space and Decay are the heroes of the left column (the room's own decay a
//! cyan mark on Decay's scale), the pre-delay under them; one deck below: the chosen band,
//! the early reflections over their taps, the character over early against late, the ducking
//! and the output.
//!
//! Every curve is the model's own law (`cantus_dsp::spatium::model`, the target curve the
//! engine fits), the engine's reach is its own report (the `ACHIEVED` telemetry, or the same
//! fit made here when no engine runs), the rings and the table's last row what the last tail
//! measured (the capture the editor already keeps). Nothing animates on its own: the vault
//! changes when a parameter does; the meters and the ducking trace follow the telemetry and
//! stop with it (ADR 0106). The cards and the Tail glass it replaced stay as *Classic* in the
//! ⋯ menu (`unit_views`: `{"spatium": "classic"}`).

use super::super::board::{self as bd, Map, Readout, Words};
use super::super::host::{FxHost, KeySource, KeyTarget};
use super::super::{controls, frame, modfx};
use super::{
    band_used, remove_band, skey, write_seconds, Curve, Label, Ms, Secs, State, View, DSHAPE_KEYS,
    G_PRE, G_SPACE, PLACE_KEYS, PSHAPE_KEYS, ROOM_SHORT, SYNC_KEYS,
};
use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{SpatiumInk, SpatiumPal, SPATIUM_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State as KitState, Style};
use cantus_dsp::spatium::model::{
    er_level_db, late_level_db, natural_decay, room_at, sync_ms, Style as Kind, SYNC_BEATS,
};
use cantus_engine::fx::space::tel;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1040.0, 640.0);

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    /// The vault's glass.
    pub glass: Rect,
    /// The four styles' keys: Room, Plate, Vintage, Spring.
    pub styles: [Rect; 4],
    pub freeze: Rect,
    pub sync: Rect,
    /// «Follow 120 BPM», while the tempo has moved from the note value chosen.
    pub resync: Rect,
    /// The vault's three keys: Curve, Post EQ, Auto gain.
    pub keys: [Rect; 3],
    /// The knobs, by [`KNOBS`]' order (the band's three are the chosen band's).
    pub knobs: [Rect; 17],
    /// The band card: its shape menu, Remove, its number's badge (its On), its second menu
    /// (a post band's placement).
    pub shape: Rect,
    pub remove: Rect,
    pub badge: Rect,
    pub place: Rect,
    pub key_menu: Rect,
    /// The decay bands' dots on the roof and the post EQ's on its lane (`Pos2::ZERO`: none).
    pub decay: [Pos2; 6],
    pub post: [Pos2; 6],
    /// The early reflections' and the pre-delay's handles at the vault's right edge.
    pub early: Pos2,
    pub pre: Pos2,
    /// A point on the roof clear of the handles (`Pos2::ZERO`: none).
    pub roof: Pos2,
    /// The post EQ's lane.
    pub lane: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            glass: n,
            styles: [n; 4],
            freeze: n,
            sync: n,
            resync: n,
            keys: [n; 3],
            knobs: [n; 17],
            shape: n,
            remove: n,
            badge: n,
            place: n,
            key_menu: n,
            decay: [Pos2::ZERO; 6],
            post: [Pos2::ZERO; 6],
            early: Pos2::ZERO,
            pre: Pos2::ZERO,
            roof: Pos2::ZERO,
            lane: n,
        }
    }
}

/// What the vault remembers between frames.
#[derive(Debug, Default)]
pub struct Vault {
    pub hits: Hits,
    /// A gesture on the glass under way.
    pub(super) grab: Option<super::vault_glass::Grab>,
    /// Words made from numbers, kept until the numbers change (`write!` into them).
    pub(super) words: Words5,
    /// The glass's words, made each frame into buffers kept here.
    pub(super) bufs: super::vault_glass::Bufs,
}

/// Words the face formats, each with what it was made from.
#[derive(Debug, Default)]
pub(super) struct Words5 {
    /// «room: 2.20 s».
    pub natural: (u32, Option<crate::i18n::Locale>, String),
    /// A scratch buffer for a number of the frame.
    pub buf: String,
}

/// A knob of the face: where the board draws it (`option_a` in
/// `tools/design/r51faces5/spatium.py`): its name at `top + 11` (a small knob's 2 points
/// higher, `knob_name`), its centre, its radius, its well's width; a hero's (76 px) well is
/// taller; `cyan` the early pair's dot.
#[derive(Copy, Clone, Debug)]
pub(super) struct Knob {
    pub cx: f32,
    pub top: f32,
    pub r: f32,
    pub ww: f32,
    pub hero: bool,
    pub cyan: bool,
}

const fn kn(cx: f32, top: f32, r: f32, ww: f32) -> Knob {
    Knob {
        cx,
        top,
        r,
        ww,
        hero: false,
        cyan: false,
    }
}

/// Space, Decay, Pre-delay; the band's Frequency, Decay (or Gain, Slope) and Width; Early
/// level and size; Distance, Character, Brightness; Range, Threshold, Attack, Release;
/// Width, Mix.
pub(super) const KNOBS: [Knob; 17] = [
    Knob {
        hero: true,
        ..kn(76.0, 108.0, 38.0, 88.0)
    },
    Knob {
        hero: true,
        ..kn(184.0, 108.0, 38.0, 88.0)
    },
    kn(76.0, 307.0, 24.0, 82.0),
    kn(56.0, 506.0, 20.0, 58.0),
    kn(121.0, 506.0, 20.0, 58.0),
    kn(186.0, 506.0, 20.0, 58.0),
    Knob {
        cyan: true,
        ..kn(289.0, 506.0, 20.0, 58.0)
    },
    Knob {
        cyan: true,
        ..kn(365.0, 506.0, 20.0, 58.0)
    },
    kn(451.0, 506.0, 20.0, 58.0),
    kn(512.0, 506.0, 20.0, 58.0),
    kn(574.0, 506.0, 20.0, 58.0),
    kn(659.0, 506.0, 20.0, 58.0),
    kn(722.5, 506.0, 20.0, 62.0),
    kn(786.0, 506.0, 20.0, 58.0),
    kn(849.5, 506.0, 20.0, 58.0),
    kn(930.0, 506.0, 20.0, 54.0),
    kn(992.0, 506.0, 20.0, 54.0),
];

impl Knob {
    /// Its centre's y.
    pub fn cy(&self) -> f32 {
        if self.hero {
            self.top + 71.0
        } else {
            self.top + 27.0 + self.r
        }
    }

    /// Its well on the board.
    pub fn well(&self) -> (f32, f32, f32, f32) {
        if self.hero {
            (self.cx - self.ww * 0.5, self.cy() + 47.0, self.ww, 23.0)
        } else {
            (
                self.cx - self.ww * 0.5,
                self.cy() + self.r + 9.0,
                self.ww,
                21.0,
            )
        }
    }

    fn half(&self) -> f32 {
        (self.ww * 0.5).max(self.r + 10.0)
    }

    /// Its cell on the board: from over its ticks to its well's foot.
    pub fn rect(&self) -> (f32, f32, f32, f32) {
        let (_, wy, _, wh) = self.well();
        let y0 = self.cy() - self.r - 10.0;
        (self.cx - self.half(), y0, 2.0 * self.half(), wy + wh - y0)
    }
}

/// A point of knob `i`'s board in its cell on screen.
fn rel(i: usize, rect: Rect, x: f32, y: f32) -> Pos2 {
    let (x0, y0, w, _) = KNOBS[i].rect();
    let kk = rect.width() / w;
    rect.min + vec2(x - x0, y - y0) * kk
}

/// Knob `i`'s well on screen.
fn well_dyn(i: usize, rect: Rect) -> Rect {
    let (x, y, w, h) = KNOBS[i].well();
    let kk = rect.width() / KNOBS[i].rect().2;
    Rect::from_min_size(rel(i, rect, x, y), vec2(w, h) * kk)
}

fn well_at<const I: usize>(rect: Rect, _s: &Style) -> Rect {
    well_dyn(I, rect)
}

/// The well functions by knob, for the cells.
const WELLS: [fn(Rect, &Style) -> Rect; 17] = [
    well_at::<0>,
    well_at::<1>,
    well_at::<2>,
    well_at::<3>,
    well_at::<4>,
    well_at::<5>,
    well_at::<6>,
    well_at::<7>,
    well_at::<8>,
    well_at::<9>,
    well_at::<10>,
    well_at::<11>,
    well_at::<12>,
    well_at::<13>,
    well_at::<14>,
    well_at::<15>,
    well_at::<16>,
];

// ---- the painters ----------------------------------------------------------------------

/// The deck: the hall's lacquer, light down its top two fifths.
fn lacquer(b: &mut Brush, m: &Map, p: &SpatiumInk) {
    let r = m.r(0.0, 38.0, WINDOW.0, WINDOW.1 - 62.0);
    b.rect(r, Fill::V(p.deck0, p.deck1));
    let top = Rect::from_min_max(r.min, pos2(r.right(), r.top() + r.height() * 0.4));
    let a = if p.light { 0.35 } else { 0.05 };
    b.rect(
        top,
        Fill::V(with_alpha(p.white, a), with_alpha(p.white, 0.0)),
    );
}

/// A raised plate: a soft shadow, light down its face, its edge, a lit lip along its top.
pub(super) fn plate(b: &mut Brush, m: &Map, p: &SpatiumInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    b.rrect(
        r.translate(vec2(0.0, 2.0 * k)),
        7.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    b.rrect(
        r,
        7.0 * k,
        Fill::Stops(&[
            (0.0, mix(p.plate, p.white, 0.07)),
            (0.25, p.plate),
            (1.0, mix(p.plate, p.black, 0.14)),
        ]),
    );
    b.rrect_stroke(r, 7.0 * k, k, p.edge);
    let lip = if p.light { 0.7 } else { 0.16 };
    b.hline(
        m.p(x + 7.0, 0.0).x,
        m.p(x + w - 7.0, 0.0).x,
        m.p(0.0, y + 1.0).y,
        0.9 * k,
        with_alpha(p.white, lip),
    );
}

/// A section's name on the Stripe plate: a lit tab, the name, a rule to `end` (board x).
#[allow(clippy::too_many_arguments)]
pub(super) fn title(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SpatiumInk,
    (x, y): (f32, f32),
    end: f32,
    src: Src<'_>,
    tab: Color32,
) -> Rect {
    let k = m.k;
    b.rrect(m.r(x, y - 11.0, 3.0, 13.0), k, Fill::Solid(tab));
    let mut w = Words::new(13.0, p.label).strong();
    w.spacing = 13.0 * 0.05;
    let r = w.put(
        b,
        s,
        m,
        (x + 9.0, y),
        // The words may pass the rule's end by a few points (a long title in Spanish).
        end - x - 1.0,
        Align2::LEFT_CENTER,
        src,
    );
    if end > 0.0 && r.is_positive() {
        let x0 = r.right() + 10.0 * k;
        let x1 = m.p(end, 0.0).x;
        if x1 > x0 {
            b.hline(x0, x1, m.p(0.0, y - 4.0).y, k, p.rule);
        }
    }
    r
}

/// The words of the board's sans at `size` (its 500 weight).
pub(super) fn sans(size: f32, color: Color32) -> Words {
    let mut w = Words::new(size, color).weight(Weight::Medium);
    w.spacing = size * 0.02;
    w
}

/// A lamp key (`SwitchShape::Lamp`): a lacquered key; lit, the whole key glows indigo, its
/// word dark; Night lights the plate round it.
#[allow(clippy::too_many_arguments)]
pub(super) fn lamp_key(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SpatiumInk,
    (x, y, w, h): (f32, f32, f32, f32),
    word: Src<'_>,
    on: bool,
    size: f32,
    st: KitState,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    b.rrect(
        r.translate(vec2(0.0, 1.5 * k)),
        5.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    if on && p.glow > 0.0 {
        for i in 0..4 {
            let f = 1.0 - i as f32 / 4.0;
            b.rrect_stroke(
                r.expand((1.0 + i as f32) * k),
                (6.0 + i as f32) * k,
                k,
                with_alpha(p.acc, 0.09 * f * p.glow),
            );
        }
    }
    let lift = if st.hovered && !st.disabled {
        0.07
    } else {
        0.0
    };
    let (top, foot) = if on {
        (p.key_on0, p.key_on1)
    } else {
        (p.key0, p.key1)
    };
    b.rrect(
        r,
        5.0 * k,
        Fill::V(mix(top, p.white, lift), mix(foot, p.white, lift)),
    );
    b.rrect_stroke(r, 5.0 * k, 0.9 * k, p.edge);
    b.hline(
        r.left() + 5.0 * k,
        r.right() - 5.0 * k,
        r.top() + k,
        0.9 * k,
        with_alpha(p.white, 0.25),
    );
    let ink = if on { p.key_on_ink } else { p.ink };
    let ink = if st.disabled {
        with_alpha(ink, 0.45)
    } else {
        ink
    };
    let words = if on {
        Words::new(size, ink).strong()
    } else {
        sans(size, ink)
    };
    words.put(
        b,
        s,
        m,
        (x + w * 0.5, y + h * 0.5 + size * 0.36),
        w - 6.0,
        Align2::CENTER_CENTER,
        word,
    );
    if st.focused {
        crate::kit::focus_ring(b, r, 5.0 * k, s);
    }
}

/// A sunken well a value reads in (the board's `well`).
pub(super) fn well(b: &mut Brush, m: &Map, p: &SpatiumInk, r: Rect) {
    part::well(b, r, 3.0 * m.k, p.well, p.well_edge, p.white, m.k);
}

/// A menu field: a well, its word, a chevron (pointed at, a little lighter).
#[allow(clippy::too_many_arguments)]
pub(super) fn menu_face(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SpatiumInk,
    (x, y, w, h): (f32, f32, f32, f32),
    text: Src<'_>,
    st: KitState,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    well(b, m, p, r);
    if st.hovered || st.lit {
        b.rrect(r, 3.0 * k, Fill::Solid(with_alpha(p.ink, 0.06)));
    }
    sans(12.0, p.ink).put(
        b,
        s,
        m,
        (x + 8.0, y + h * 0.5 + 4.3),
        w - 25.0,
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

/// A disc lit by a radial light: `stops` from `light` (0) to `reach` (1), as a shaded fan
/// (no seam where its triangles meet; its rim stays round).
pub(super) fn disc(
    b: &mut Brush,
    c: Pos2,
    rr: f32,
    light: Pos2,
    reach: f32,
    stops: &[(f32, Color32)],
) {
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

/// The soft knob (`KnobShape::Soft`, the board's `soft`): its printed scale, the value's arc
/// from the parameter's default on its track, the kit's small mark at the default, a matte
/// body under a satin rim, a lit dot; `mark` a cyan notch on the scale (the room's own
/// decay). `r` in board points, `kk` the scale.
#[allow(clippy::too_many_arguments)]
fn soft(
    b: &mut Brush,
    c: Pos2,
    r: f32,
    kk: f32,
    (v, from): (f32, f32),
    kn: &Knob,
    p: &SpatiumInk,
    mark: Option<f32>,
    hot: bool,
) {
    for i in 0..11 {
        let a = part::ang(i as f32 / 10.0);
        b.segment(
            part::at(c, (r + 6.0) * kk, a),
            part::at(c, (r + 9.0) * kk, a),
            1.1 * kk,
            p.scale,
            false,
        );
    }
    let sw = if r < 30.0 { 3.0 } else { 4.5 } * kk;
    let ar = (r + 2.5) * kk;
    b.arc(c, ar, part::ang(0.0), part::ang(1.0), sw, p.track, true);
    let hue = if kn.cyan { p.cyan } else { p.acc };
    if (v - from).abs() > 1e-3 {
        b.arc(
            c,
            ar,
            part::ang(v.min(from)),
            part::ang(v.max(from)),
            sw,
            hue,
            true,
        );
    }
    let a = part::ang(from);
    b.segment(
        part::at(c, (r + 6.0) * kk, a),
        part::at(c, (r + 9.5) * kk, a),
        2.0 * kk,
        p.ink,
        false,
    );
    let rr = r * kk;
    let (shade, alpha) = if p.light {
        (p.rim, 0.28)
    } else {
        (p.black, 0.5)
    };
    part::round_shadow(b, c + vec2(0.0, kk), rr, 3.0 * kk, shade, alpha);
    let dark = if p.light { 0.14 } else { 0.3 };
    disc(
        b,
        c,
        rr,
        c + vec2(-0.16 * rr, -0.36 * rr),
        1.5 * rr,
        &[
            (0.0, mix(p.body, p.white, 0.18)),
            (0.7, p.body),
            (1.0, mix(p.body, p.black, dark)),
        ],
    );
    b.circle_stroke(
        c,
        rr - 0.7 * kk,
        if r < 30.0 { 1.4 } else { 1.8 } * kk,
        p.rim,
    );
    let (lit, deep) = if p.light { (0.9, 0.03) } else { (0.14, 0.12) };
    let ir = rr * 0.74;
    disc(
        b,
        c,
        ir,
        c + vec2(-0.148 * rr, -0.296 * rr),
        1.184 * rr,
        &[
            (0.0, mix(p.body, p.white, lit)),
            (1.0, mix(p.body, p.black, deep)),
        ],
    );
    let dot = if !kn.cyan {
        p.acc_t
    } else if p.light {
        p.cyan
    } else {
        p.early_hi
    };
    b.circle(
        part::at(c, rr * 0.54, part::ang(v)),
        (r * 0.085).max(2.6) * kk,
        Fill::Solid(dot),
    );
    if let Some(mk) = mark {
        let a = part::ang(mk);
        b.segment(
            part::at(c, (r + 6.0) * kk, a),
            part::at(c, (r + 14.0) * kk, a),
            2.6 * kk,
            p.cyan,
            false,
        );
    }
    if hot {
        b.circle_stroke(c, ar + 2.4 * kk, 1.2 * kk, with_alpha(hue, 0.7));
    }
}

/// About how wide a unit is in the boards' sans at `size` (the readouts' units: s, ms, dB,
/// Hz, kHz, %), so the number and its unit centre in their well together.
fn unit_w(unit: &str, size: f32) -> f32 {
    unit.chars()
        .map(|c| match c {
            'm' => 0.86,
            'H' => 0.7,
            'B' => 0.62,
            '%' => 0.78,
            'k' | 'd' => 0.55,
            'z' => 0.47,
            's' => 0.45,
            _ => 0.55,
        })
        .sum::<f32>()
        * size
}

/// Knob `i`'s cell as the board draws it: the knob, its value in its well (the number and,
/// dimmer, its unit, centred together), the modulation's marks.
#[allow(clippy::too_many_arguments)]
fn knob_face(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    st: KitState,
    l: &CellLook<'_>,
    p: &SpatiumInk,
    m: &Map,
    i: usize,
    mark: Option<f32>,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let kn = &KNOBS[i];
    let kk = rect.width() / kn.rect().2;
    let c = rel(i, rect, kn.cx, kn.cy());
    soft(
        b,
        c,
        kn.r,
        kk,
        (kl.value, kl.default),
        kn,
        p,
        mark,
        (st.hovered || st.active) && !st.disabled,
    );
    let well_r = well_dyn(i, rect);
    part::well(b, well_r, 3.0 * kk, p.well, p.well_edge, p.white, kk);
    let size = if kn.hero { 14.0 } else { 12.5 };
    let ink = Readout {
        value: if st.disabled { p.dim } else { p.ink },
        unit: p.dim,
        size,
        unit_size: 11.0,
    };
    let (num, unit) = bd::split(l.value);
    let vw = num.chars().count() as f32 * 0.6 * size;
    let uw = unit_w(unit, 11.0);
    let x0 = kn.cx - (vw + 3.0 + uw) * 0.5;
    let split = rel(i, rect, x0 + vw, 0.0).x;
    bd::readout(b, s, m, well_r, split, l.value, &ink);
    bd::marks(b, c, (kn.r + 10.0) * kk, s, st, l);
}

/// Knob `i` on `key` (screen rect from the board): the kit's cell with every gesture; what
/// it moved to and whether the gesture ended are the caller's to write (Space moves the
/// decay with it, Pre-delay frees it from the tempo). Its help line while pointed at.
#[allow(clippy::too_many_arguments)]
fn cell(
    ui: &mut egui::Ui,
    s: &Style,
    host: &mut dyn FxHost,
    m: &Map,
    p: &SpatiumInk,
    (i, key): (usize, &'static str),
    pill: controls::Pill<'_>,
    tip: &'static str,
    mark: Option<f32>,
    hits: &mut Hits,
) -> Option<controls::CellOut> {
    let spec = host.spec();
    let info = spec.param(key)?;
    let v = spec.get(key);
    let (x, y, w, h) = KNOBS[i].rect();
    let r = m.r(x, y, w, h);
    hits.knobs[i] = r;
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        knob_face(b, rect, s, st, l, p, m, i, mark);
    };
    let mut c = bd::at(ui, r);
    let out = controls::Cell::param(info, v)
        .size(controls::Size::M)
        .format(pill)
        .face(controls::Face {
            size: r.size() / s.k,
            value: WELLS[i],
            paint: &paint,
        })
        .show_in(&mut c, s, host, key);
    if out.resp.hovered() && !out.resp.dragged() {
        hint::set_text(
            ui.ctx(),
            frame::tr(info.label_key),
            frame::tr(tip),
            Caps::PARAM,
        );
    }
    Some(out)
}

/// [`cell`] whose moves are the parameter's own, one undo step per gesture.
#[allow(clippy::too_many_arguments)]
fn knob(
    ui: &mut egui::Ui,
    s: &Style,
    host: &mut dyn FxHost,
    m: &Map,
    p: &SpatiumInk,
    ik: (usize, &'static str),
    pill: controls::Pill<'_>,
    tip: &'static str,
    hits: &mut Hits,
) {
    if let Some(out) = cell(ui, s, host, m, p, ik, pill, tip, None, hits) {
        if let Some(v) = out.changed {
            host.set(ik.1, v, Some(ik.1));
        }
        if out.done {
            host.end_gesture();
        }
    }
}

// ---- the readouts' words ---------------------------------------------------------------

fn pct(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0}%", v * 100.0);
}

fn secs(v: f32, b: &mut String) {
    write_seconds(v, b);
}

fn ms(v: f32, b: &mut String) {
    controls::write_readout(v, "ms", b);
}

fn mult(v: f32, b: &mut String) {
    let _ = write!(b, "\u{d7}{v:.2}");
}

fn q(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.2}");
}

fn slope(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.0} dB/oct");
}

fn duck_db(v: f32, b: &mut String) {
    if v <= 0.0 {
        b.push_str(frame::tr("space.off"));
    } else {
        let _ = write!(b, "{v:.1} dB");
    }
}

fn room(v: f32, b: &mut String) {
    let i = cantus_dsp::spatium::model::room_index(v).min(ROOM_SHORT.len() - 1);
    for c in frame::tr(ROOM_SHORT[i]).chars() {
        b.push(if c == ' ' { '\u{a0}' } else { c });
    }
}

// ---- the face --------------------------------------------------------------------------

/// The band the card and the vault show: the one chosen, else the first decay band made,
/// else the first post band (none made: none).
fn choose_band(host: &dyn FxHost, st: &mut State) {
    let spec = host.spec();
    if st.selected.is_some_and(|(c, n)| band_used(spec, c, n)) {
        return;
    }
    st.selected = (0..6)
        .map(|n| (Curve::Decay, n))
        .chain((0..6).map(|n| (Curve::Post, n)))
        .find(|(c, n)| band_used(spec, *c, *n));
    if let Some((c, _)) = st.selected {
        st.mode = c;
    }
}

/// Everything the vault draws and reaches, in `body`; returns its glass (the editor's
/// display).
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    view: &View,
) -> Rect {
    let m = Map::window_of(body, WINDOW.0, WINDOW.1);
    let s = modfx::body(s).scaled(m.k);
    // The room from the theme as installed (Speculum's reason: the style a unit's frame
    // hands its body may carry a display's ground).
    let p = SpatiumPal::pick(&SPATIUM_ROOMS, &crate::kit::tokens::current());
    choose_band(host, st);
    let mut hits = std::mem::take(&mut st.vault.hits);
    let shift = name_shifts(ui.ctx(), &s, &m, &p);
    with_brush(&ui.painter_at(body), |b| {
        b.rect(b.snap_rect(body), Fill::Solid(p.deck1));
        lacquer(b, &m, &p);
        for r in [
            (14.0, 46.0, 232.0, 374.0),
            (254.0, 46.0, 772.0, 374.0),
            (14.0, 428.0, 214.0, 180.0),
            (236.0, 428.0, 376.0, 180.0),
            (620.0, 428.0, 268.0, 180.0),
            (896.0, 428.0, 130.0, 180.0),
        ] {
            plate(b, &m, &p, r);
        }
        printed(b, &s, &m, &p, &shift);
    });
    super::vault_glass::show(host, st, ui, &s, &m, &p, view, &mut hits);
    room_column(host, st, ui, &s, &m, &p, view, &mut hits);
    vault_keys(host, ui, &s, &m, &p, view, &mut hits);
    band_card(host, st, ui, &s, &m, &p, view, &mut hits);
    early_card(host, ui, &s, &m, &p, view, &mut hits);
    duck_card(host, st, ui, &s, &m, &p, view, &mut hits);
    output_card(host, ui, &s, &m, &p, view, &mut hits);
    st.vault.hits = hits;
    hits.glass
}

/// The knobs' names printed on the plates (the band's three are the band card's).
const PRINTED_NAMES: [(usize, &str); 14] = [
    (0, "fx.space.space"),
    (1, "fx.space.decay"),
    (2, "face.spatium.time"),
    (6, "fx.space.er.short"),
    (7, "fx.space.er_size.short"),
    (8, "fx.space.distance"),
    (9, "fx.space.character"),
    (10, "fx.space.bright"),
    (11, "fx.space.duck"),
    (12, "fx.space.duck_thr"),
    (13, "fx.space.duck_att"),
    (14, "fx.space.duck_rel"),
    (15, "fx.space.width"),
    (16, "fx.space.mix"),
];

/// The least room between two knobs' names side by side, in board points (the boards'
/// own gap between «Character» and «Brightness»).
const NAME_GAP: f32 = 7.0;

/// Each printed name's offset across and its width (board points): names that would come
/// closer than [`NAME_GAP`] to their neighbour in a row are moved apart, half each, as the
/// board sets them (our letters run a little wider than the board's).
fn name_shifts(ctx: &egui::Context, s: &Style, m: &Map, p: &SpatiumInk) -> [(f32, f32); 17] {
    let mut out = [(0.0f32, 0.0f32); 17];
    for &(i, key) in PRINTED_NAMES.iter() {
        if !KNOBS[i].hero {
            out[i].1 = word_w(ctx, s, m, &sans(12.0, p.label), Src::Key(key));
        }
    }
    let mut row: Vec<usize> = PRINTED_NAMES
        .iter()
        .map(|(i, _)| *i)
        .filter(|i| !KNOBS[*i].hero)
        .collect();
    row.sort_by(|a, b| KNOBS[*a].cx.total_cmp(&KNOBS[*b].cx));
    for _ in 0..4 {
        for w in row.windows(2) {
            let (a, b) = (w[0], w[1]);
            let (ka, kb) = (&KNOBS[a], &KNOBS[b]);
            if ka.top != kb.top || kb.cx - ka.cx > 90.0 {
                continue;
            }
            let right = ka.cx + out[a].0 + out[a].1 * 0.5;
            let left = kb.cx + out[b].0 - out[b].1 * 0.5;
            let short = NAME_GAP - (left - right);
            if short > 0.0 {
                out[a].0 -= short * 0.5;
                out[b].0 += short * 0.5;
            }
        }
    }
    out
}

/// The width of `src` set in `w` (board points), as [`Words::put`] sets it.
fn word_w(ctx: &egui::Context, s: &Style, m: &Map, w: &Words, src: Src<'_>) -> f32 {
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

/// What is printed on the plates and does not move: the sections' names and rules, the
/// knobs' names that do not change with the band, the rule between early and character.
fn printed(b: &mut Brush, s: &Style, m: &Map, p: &SpatiumInk, shift: &[(f32, f32); 17]) {
    let k = m.k;
    let acc = p.acc;
    for ((x, y), end, key, tab) in [
        ((26.0, 68.0), 234.0, "space.card.room", acc),
        // Four points over the board's 303: Time keeps 0.5 em under Pre-delay (check_titles).
        ((26.0, 299.0), 234.0, "fx.space.predelay", acc),
        ((266.0, 68.0), 652.0, "face.spatium.title", acc),
        ((248.0, 449.0), 406.0, "space.early", p.cyan),
        ((424.0, 449.0), 600.0, "space.card.character", acc),
        ((632.0, 449.0), 876.0, "space.ducking", acc),
        ((908.0, 449.0), 1014.0, "space.output", acc),
    ] {
        title(b, s, m, p, (x, y), end, Src::Key(key), tab);
    }
    b.vline(
        m.p(415.0, 0.0).x,
        m.p(0.0, 440.0).y,
        m.p(0.0, 600.0).y,
        k,
        p.rule,
    );
    for &(i, key) in PRINTED_NAMES.iter() {
        knob_name(b, s, m, p, i, Src::Key(key), shift[i]);
    }
    sans(12.0, p.label).put(
        b,
        s,
        m,
        (184.0, 339.0),
        96.0,
        Align2::CENTER_CENTER,
        Src::Key("fx.space.sync"),
    );
}

/// A mono readout's spaces made no-break («1.8 dB», «58.1 ms», «1.97 s → 1.08 s»): the
/// value role then sets it whole in the mono face, each space a whole mono column as the
/// board sets it — a plain space would part the number from a unit set a hair after it
/// in the smaller label face (the kit's value text), and the body role has no mono face.
pub(super) fn mono_spaces(s: &str) -> String {
    s.replace(' ', "\u{a0}")
}

/// `buf`'s spaces made no-break, in place (`mono_spaces`).
fn nb(buf: &mut String) {
    if buf.contains(' ') {
        *buf = mono_spaces(buf);
    }
}

/// Knob `i`'s name over it (a hero's larger and bolder).
fn knob_name(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SpatiumInk,
    i: usize,
    src: Src<'_>,
    (dx, wide): (f32, f32),
) {
    let kn = &KNOBS[i];
    let words = if kn.hero {
        let mut w = Words::new(13.0, p.label).strong();
        w.spacing = 13.0 * 0.02;
        w
    } else {
        sans(12.0, p.label)
    };
    let room = if kn.hero {
        104.0
    } else {
        (2.0 * kn.half() + 4.0).max(wide + 4.0)
    };
    // A small knob's name 2 points over the board's: its default tick 0.3 em or more under
    // the letters' descenders («Ataque», «Range», «Frequency») at every scale (the display
    // checker's «ticked», 125 %).
    let y = if kn.hero { kn.top + 11.0 } else { kn.top + 9.0 };
    words.put(b, s, m, (kn.cx + dx, y), room, Align2::CENTER_CENTER, src);
}

/// A lamp key at board `r` on a parameter `key`: its click sets `value` (or, with
/// `value` `None`, turns it on and off), one undo step; right-click learns it; its help.
#[allow(clippy::too_many_arguments)]
fn param_key(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SpatiumInk,
    r: (f32, f32, f32, f32),
    (key, value): (&'static str, Option<f32>),
    word: Src<'_>,
    size: f32,
    tip: &'static str,
) -> Rect {
    let rect = m.r(r.0, r.1, r.2, r.3);
    let now = host.spec().get(key);
    let on = match value {
        Some(v) => (now - v).abs() < 0.5,
        None => now >= 0.5,
    };
    let name = host
        .spec()
        .param(key)
        .map_or("", |i| frame::tr(i.label_key));
    let resp = ui.interact(
        rect,
        ui.id().with(("space-face-key", key, r.0 as i32)),
        Sense::click(),
    );
    let kind = if value.is_some() {
        egui::WidgetType::RadioButton
    } else {
        egui::WidgetType::Checkbox
    };
    resp.widget_info(|| egui::WidgetInfo::selected(kind, true, on, name));
    let st = KitState::of(&resp, false).lit(on);
    with_brush(ui.painter(), |b| {
        lamp_key(b, s, m, p, r, word, on, size, st)
    });
    let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
    if resp.clicked() && !learnt {
        match value {
            Some(v) if !on => host.set(key, v, None),
            Some(_) => {}
            None => host.set(key, if on { 0.0 } else { 1.0 }, None),
        }
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, frame::tr(tip), Caps::NONE);
    }
    rect
}

/// A key that does something once (Remove, Follow the tempo): its response.
#[allow(clippy::too_many_arguments)]
fn action_key(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SpatiumInk,
    r: (f32, f32, f32, f32),
    id: &'static str,
    word: Src<'_>,
    name: &str,
    tip: &str,
) -> (Rect, egui::Response) {
    let rect = m.r(r.0, r.1, r.2, r.3);
    let resp = ui.interact(rect, ui.id().with(id), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let st = KitState::of(&resp, false);
    with_brush(ui.painter(), |b| {
        lamp_key(b, s, m, p, r, word, false, 12.0, st)
    });
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, tip, Caps::NONE);
    }
    (rect, resp)
}

/// A menu field at board `r`: its response and, while open, where its list goes (a click
/// opens and closes it).
#[allow(clippy::too_many_arguments)]
fn menu_box(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SpatiumInk,
    r: (f32, f32, f32, f32),
    id: egui::Id,
    text: &str,
    name: &str,
    tip: &str,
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
    let st = KitState::of(&resp, false).lit(open);
    with_brush(ui.painter(), |b| {
        menu_face(b, s, m, p, r, Src::Str(text), st)
    });
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, tip, Caps::NONE);
    }
    let at = open.then(|| controls::Anchor {
        at: rect.left_bottom(),
        field: rect,
    });
    (rect, resp, at)
}

// ---- the room and the pre-delay --------------------------------------------------------

/// The left column: the style's four keys, Space and Decay (the room's own decay a cyan
/// mark on Decay's scale and named under it), Freeze; the pre-delay's time and the note
/// value it follows (and, when the tempo has moved since, a key to follow it).
#[allow(clippy::too_many_arguments)]
fn room_column(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SpatiumInk,
    view: &View,
    hits: &mut Hits,
) {
    for i in 0..4 {
        let r = (24.0 + i as f32 * 53.5, 78.0, 51.0, 26.0);
        hits.styles[i] = param_key(
            host,
            ui,
            s,
            m,
            p,
            r,
            ("style", Some(i as f32)),
            super::STYLE_LABELS[i],
            11.5,
            super::STYLE_TIPS[i],
        );
    }
    // Space moves the decay with it, keeping its ratio to the room's own (one gesture).
    if let Some(out) = cell(
        ui,
        s,
        host,
        m,
        p,
        (0, "space"),
        &room,
        "space.space_tip",
        None,
        hits,
    ) {
        if let Some(v) = out.changed {
            let ratio = view.s.decay_s / natural_decay(view.s.space);
            let decay = (natural_decay(v) * ratio).clamp(0.1, 30.0);
            host.apply(
                &[("space", Some(v)), ("decay", Some(decay))],
                "cmd.space_edit",
                Some(G_SPACE),
            );
        }
        if out.done {
            host.end_gesture();
        }
    }
    let natural = natural_decay(view.s.space);
    let mark = host.spec().param("decay").map(|i| {
        crate::widgets::knob::pos_of(natural, i.min, i.max, crate::widgets::knob::Taper::Log)
    });
    if let Some(out) = cell(
        ui,
        s,
        host,
        m,
        p,
        (1, "decay"),
        &secs,
        "space.decay_tip",
        mark,
        hits,
    ) {
        if let Some(v) = out.changed {
            host.set("decay", v, Some("decay"));
        }
        if out.done {
            host.end_gesture();
        }
    }
    // «room: 2.20 s», under a cyan tick: the mark on Decay's scale named.
    let lang = crate::i18n::locale();
    let w = &mut st.vault.words;
    if w.natural.0 != natural.to_bits() || w.natural.1 != Some(lang) || w.natural.2.is_empty() {
        let text = crate::i18n::tf("space.natural", &[("s", &super::seconds(natural))]);
        w.natural = (natural.to_bits(), Some(lang), text);
    }
    let words = &w.natural.2;
    let nat = m.r(26.0, 256.0, 112.0, 18.0);
    with_brush(ui.painter(), |b| {
        b.segment(m.p(28.0, 261.0), m.p(28.0, 269.0), 2.6 * m.k, p.cyan, false);
        sans(11.5, p.dim).put(
            b,
            s,
            m,
            (36.0, 269.0),
            104.0,
            Align2::LEFT_CENTER,
            Src::Str(words),
        );
    });
    if ui.rect_contains_pointer(nat) {
        hint::set_text(
            ui.ctx(),
            frame::tr("space.natural_name"),
            frame::tr("space.natural_tip"),
            Caps::NONE,
        );
    }
    hits.freeze = param_key(
        host,
        ui,
        s,
        m,
        p,
        (143.0, 253.0, 82.0, 24.0),
        ("freeze", None),
        Src::Key("fx.space.freeze"),
        12.0,
        "space.freeze_tip",
    );
    // The pre-delay: turning it frees it from the tempo.
    if let Some(out) = cell(
        ui,
        s,
        host,
        m,
        p,
        (2, "predelay"),
        &ms,
        "space.predelay_tip",
        None,
        hits,
    ) {
        if let Some(v) = out.changed {
            host.apply(
                &[("predelay", Some(v)), ("sync", Some(0.0))],
                "cmd.space_edit",
                Some(G_PRE),
            );
        }
        if out.done {
            host.end_gesture();
        }
    }
    sync_menu(host, ui, s, m, p, view, hits);
}

/// The note value the pre-delay follows: its menu (each note with its length at the
/// tempo), and «Follow 120 BPM» under it while the tempo has moved since.
fn sync_menu(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SpatiumInk,
    view: &View,
    hits: &mut Hits,
) {
    let bpm = view.bpm;
    let sync = (host.spec().get("sync").round().max(0.0) as usize).min(SYNC_BEATS.len() - 1);
    let id = ui.id().with("space-face-sync");
    let name = frame::tr("fx.space.sync");
    let tip = frame::tr("space.sync_tip");
    let (rect, resp, at) = menu_box(
        ui,
        s,
        m,
        p,
        (143.0, 347.0, 82.0, 22.0),
        id,
        frame::tr(SYNC_KEYS[sync]),
        name,
        tip,
    );
    hits.sync = rect;
    let learnt = controls::stepped_offer(ui, s, host, "sync", name, &resp);
    if let (Some(at), false) = (at, learnt) {
        // The list is built only while it is open.
        let labels: Vec<String> = (0..SYNC_BEATS.len())
            .map(|i| {
                if i == 0 {
                    crate::i18n::t(SYNC_KEYS[0])
                } else {
                    format!(
                        "{}  {}",
                        crate::i18n::t(SYNC_KEYS[i]),
                        Ms(sync_ms(i, bpm).min(500.0))
                    )
                }
            })
            .collect();
        let items: Vec<crate::kit::menu::Item<'_>> = labels
            .iter()
            .enumerate()
            .map(|(i, l)| frame::radio(Src::Str(l), i == sync))
            .collect();
        if let Some(i) = controls::list(ui, s, id, at, 150.0, &items) {
            if i == 0 {
                host.set("sync", 0.0, None);
            } else {
                host.apply(
                    &[
                        ("sync", Some(i as f32)),
                        ("predelay", Some(sync_ms(i, bpm).min(500.0))),
                    ],
                    "cmd.space_edit",
                    None,
                );
            }
        }
    }
    hits.resync = Rect::NOTHING;
    if sync > 0 {
        let want = sync_ms(sync, bpm).min(500.0);
        if (want - view.s.predelay_ms).abs() > 0.5 {
            let text = crate::i18n::tf("space.resync", &[("bpm", &format!("{bpm:.0}"))]);
            let (r, resp) = action_key(
                ui,
                s,
                m,
                p,
                (139.0, 377.0, 94.0, 22.0),
                "space-face-resync",
                Src::Str(&text),
                &text,
                frame::tr("space.resync_tip"),
            );
            hits.resync = r;
            if resp.clicked() {
                host.set("predelay", want, None);
            }
        }
    }
}

/// The vault's keys: Curve (the drawn decay curve on), Post EQ (on), Auto gain; and the
/// gain auto gain applies now.
fn vault_keys(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SpatiumInk,
    view: &View,
    hits: &mut Hits,
) {
    for (j, (r, key, word, tip)) in [
        (
            (664.0, 53.0, 62.0, 22.0),
            "deq_on",
            "space.curve.decay_on",
            "space.curve.decay_on_tip",
        ),
        (
            (732.0, 53.0, 86.0, 22.0),
            "peq_on",
            "fx.space.peq_on",
            "space.curve.post_on_tip",
        ),
        (
            (824.0, 53.0, 88.0, 22.0),
            "peq_auto",
            "face.spatium.auto",
            "space.curve.auto_tip",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        hits.keys[j] = param_key(host, ui, s, m, p, r, (key, None), Src::Key(word), 12.0, tip);
    }
    let live = view.s.post_eq_on && view.s.post_auto_gain;
    let comp = if live { view.s.wet_eq().1 } else { 0.0 };
    let buf = &mut String::with_capacity(12);
    modfx::db_pill(comp, buf);
    let r = m.r(920.0, 53.0, 92.0, 22.0);
    with_brush(ui.painter(), |b| {
        well(b, m, p, r);
        let ink = Readout {
            value: if live { p.ink } else { p.dim },
            unit: p.dim,
            size: 12.5,
            unit_size: 11.0,
        };
        let (num, unit) = bd::split(buf);
        let vw = num.chars().count() as f32 * 0.6 * 12.5;
        let x0 = 966.0 - (vw + 3.0 + unit_w(unit, 11.0)) * 0.5;
        bd::readout(b, s, m, r, m.p(x0 + vw, 0.0).x, buf, &ink);
    });
    if ui.rect_contains_pointer(r) {
        hint::set_text(
            ui.ctx(),
            frame::tr("space.curve.auto"),
            frame::tr("space.curve.auto_tip"),
            Caps::NONE,
        );
    }
}

// ---- the deck --------------------------------------------------------------------------

/// The card of the band chosen on the vault: its number's badge (its On), its shape and
/// Remove; for a decay band what it does to the decay there (the room's, then the band's),
/// for a post band where it acts; its three knobs (Frequency, the decay's multiple — or the
/// gain, or a cut's slope — and the width).
#[allow(clippy::too_many_arguments)]
fn band_card(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SpatiumInk,
    view: &View,
    hits: &mut Hits,
) {
    let k = m.k;
    let Some((curve, n)) = st.selected else {
        with_brush(ui.painter(), |b| {
            title(
                b,
                s,
                m,
                p,
                (26.0, 449.0),
                216.0,
                Src::Key("face.spatium.band"),
                p.acc,
            );
            sans(12.0, p.dim).put(
                b,
                s,
                m,
                (121.0, 520.0),
                190.0,
                Align2::CENTER_CENTER,
                Src::Key("face.spatium.band_empty"),
            );
        });
        return;
    };
    let spec = host.spec();
    let shape = spec.get(skey(curve, n, "shape")).round().max(0.0) as usize;
    let on = spec.get(skey(curve, n, "on")) >= 0.5;
    let freq = spec.get(skey(curve, n, "freq"));
    let head = match curve {
        Curve::Decay => "face.spatium.band",
        Curve::Post => "face.spatium.post_band",
    };
    // The title, and the badge with the band's number (lit while the band plays).
    let badge = m.r(199.5, 436.0, 17.0, 17.0);
    hits.badge = badge;
    let resp = ui.interact(
        badge.expand(3.0 * k),
        ui.id().with("space-face-badge"),
        Sense::click(),
    );
    let on_key = skey(curve, n, "on");
    let name = frame::tr("fx.space.band.on");
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, name));
    let bst = KitState::of(&resp, false).lit(on);
    let mut label = std::mem::take(&mut st.vault.words.buf);
    label.clear();
    let _ = write!(label, "{}", Label(curve, n));
    with_brush(ui.painter(), |b| {
        title(b, s, m, p, (26.0, 449.0), 190.0, Src::Key(head), p.acc);
        let c = m.p(208.0, 444.5);
        let fill = if p.light { p.acc } else { p.ink };
        let ink = if p.light { p.white } else { p.badge_ink };
        if on {
            b.circle(c, 8.5 * k, Fill::Solid(fill));
            b.circle_stroke(c, 8.5 * k, 0.8 * k, p.edge);
        } else {
            b.circle_stroke(c, 7.8 * k, 1.5 * k, fill);
        }
        if bst.hovered {
            b.circle_stroke(c, 11.0 * k, k, with_alpha(p.acc, 0.7));
        }
        Words::new(12.0, if on { ink } else { p.ink }).strong().put(
            b,
            s,
            m,
            (208.0, 448.7),
            16.0,
            Align2::CENTER_CENTER,
            Src::Str(&label),
        );
        if bst.focused {
            crate::kit::focus_ring(b, badge, 9.0 * k, s);
        }
    });
    let learnt = controls::card_lamp_offer(ui, s, host, on_key, Some(&resp));
    if resp.clicked() && !learnt {
        host.set(on_key, if on { 0.0 } else { 1.0 }, None);
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            name,
            frame::tr("face.spatium.badge_tip"),
            Caps::NONE,
        );
    }
    // Its shape.
    let keys: &[&'static str] = match curve {
        Curve::Decay => &DSHAPE_KEYS,
        Curve::Post => &PSHAPE_KEYS,
    };
    let shape_key = skey(curve, n, "shape");
    let id = ui.id().with(("space-face-shape", curve == Curve::Post, n));
    let sname = frame::tr("fx.space.band.shape");
    let (rect, sresp, at) = menu_box(
        ui,
        s,
        m,
        p,
        (24.0, 459.0, 106.0, 20.0),
        id,
        frame::tr(keys[shape.min(keys.len() - 1)]),
        sname,
        sname,
    );
    hits.shape = rect;
    let learnt = controls::stepped_offer(ui, s, host, shape_key, sname, &sresp);
    if let (Some(at), false) = (at, learnt) {
        let items: Vec<crate::kit::menu::Item<'_>> = keys
            .iter()
            .enumerate()
            .map(|(i, key)| frame::radio(Src::Key(key), i == shape))
            .collect();
        if let Some(i) = controls::list(ui, s, id, at, 140.0, &items) {
            host.set(shape_key, i as f32, None);
        }
    }
    let rname = frame::tr("space.remove_band");
    let (r, rresp) = action_key(
        ui,
        s,
        m,
        p,
        (136.0, 459.0, 82.0, 20.0),
        "space-face-remove",
        Src::Key("space.remove_band"),
        rname,
        rname,
    );
    hits.remove = r;
    // What it does: the decay there, the room's then the band's; a post band's placement.
    hits.place = Rect::NOTHING;
    match curve {
        Curve::Decay => {
            let c = view.s.target_curve();
            label.clear();
            let _ = write!(
                label,
                "{} \u{2192} {}",
                Secs(c.base_t60(freq)),
                Secs(c.t60(freq))
            );
            let rr = m.r(30.0, 487.0, 182.0, 16.0);
            // Two readouts in one line, set whole in the mono face (`mono_spaces`).
            nb(&mut label);
            let words = Words::new(12.0, p.ink).mono_strong();
            with_brush(ui.painter(), |b| {
                words.put(
                    b,
                    s,
                    m,
                    (121.0, 497.0),
                    190.0,
                    Align2::CENTER_CENTER,
                    Src::Str(&label),
                );
            });
            if ui.rect_contains_pointer(rr) {
                hint::set_text(
                    ui.ctx(),
                    frame::tr("space.band_now_name"),
                    frame::tr("face.spatium.now_tip"),
                    Caps::NONE,
                );
            }
        }
        Curve::Post => {
            let place_key = skey(curve, n, "place");
            let place = (host.spec().get(place_key).round().max(0.0) as usize).min(4);
            let id = ui.id().with(("space-face-place", n));
            let pname = frame::tr("fx.space.band.place");
            let (rect, presp, at) = menu_box(
                ui,
                s,
                m,
                p,
                (68.0, 486.0, 106.0, 20.0),
                id,
                frame::tr(PLACE_KEYS[place]),
                pname,
                pname,
            );
            hits.place = rect;
            let learnt = controls::stepped_offer(ui, s, host, place_key, pname, &presp);
            if let (Some(at), false) = (at, learnt) {
                let items: Vec<crate::kit::menu::Item<'_>> = PLACE_KEYS
                    .iter()
                    .enumerate()
                    .map(|(i, key)| frame::radio(Src::Key(key), i == place))
                    .collect();
                if let Some(i) = controls::list(ui, s, id, at, 140.0, &items) {
                    host.set(place_key, i as f32, None);
                }
            }
        }
    }
    st.vault.words.buf = label;
    // Its knobs: what each is depends on the curve and the shape.
    let cut = curve == Curve::Post && shape >= 3;
    let middle: Option<(&str, &str, controls::Pill<'_>, &str)> = match curve {
        Curve::Decay if shape != 3 => {
            Some(("mult", "fx.space.band.mult", &mult, "space.band.mult_tip"))
        }
        Curve::Post if !cut => Some((
            "gain",
            "fx.space.band.gain",
            &modfx::db_pill,
            "space.band.gain_tip",
        )),
        Curve::Post => Some((
            "slope",
            "fx.space.band.slope",
            &slope,
            "space.band.slope_tip",
        )),
        Curve::Decay => None,
    };
    with_brush(ui.painter(), |b| {
        knob_name(b, s, m, p, 3, Src::Key("fx.space.band.freq"), (0.0, 0.0));
        if let Some((_, word, _, _)) = middle {
            knob_name(b, s, m, p, 4, Src::Key(word), (0.0, 0.0));
        }
        if !cut {
            knob_name(b, s, m, p, 5, Src::Key("fx.space.band.q"), (0.0, 0.0));
        }
    });
    knob(
        ui,
        s,
        host,
        m,
        p,
        (3, skey(curve, n, "freq")),
        &modfx::hz_pill,
        "space.band.freq_tip",
        hits,
    );
    if let Some((field, _, pill, tip)) = middle {
        knob(
            ui,
            s,
            host,
            m,
            p,
            (4, skey(curve, n, field)),
            pill,
            tip,
            hits,
        );
    } else {
        hits.knobs[4] = Rect::NOTHING;
    }
    if cut {
        hits.knobs[5] = Rect::NOTHING;
    } else {
        knob(
            ui,
            s,
            host,
            m,
            p,
            (5, skey(curve, n, "q")),
            &q,
            "space.band.q_tip",
            hits,
        );
    }
    if rresp.clicked() {
        remove_band(host, st, curve, n);
    }
}

/// The early reflections over their taps (Level, Size, in cyan) and the character over the
/// early level heard against the late field's (Distance, Character, Brightness).
#[allow(clippy::too_many_arguments)]
fn early_card(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SpatiumInk,
    view: &View,
    hits: &mut Hits,
) {
    let room = room_at(view.s.space);
    let shown = early_shown(view);
    let pattern = cantus_dsp::spatium::model::er_pattern(
        &room,
        view.s.style,
        view.s.er_size,
        view.s.character,
    );
    let early = er_level_db(view.s.style, view.s.distance, view.s.er_db).filter(|_| shown);
    let late = late_level_db(view.s.distance);
    let buf = &mut String::with_capacity(16);
    with_brush(ui.painter(), |b| {
        taps(b, s, m, p, &pattern, shown, buf);
        balance(b, s, m, p, early, late, buf);
    });
    let (tr, br) = (
        m.r(249.0, 460.0, 156.0, 38.0),
        m.r(425.0, 460.0, 174.0, 38.0),
    );
    if ui.rect_contains_pointer(tr) {
        let what = if shown {
            "face.spatium.taps_tip"
        } else {
            "space.early_off"
        };
        hint::set_text(
            ui.ctx(),
            frame::tr("space.early"),
            frame::tr(what),
            Caps::NONE,
        );
    } else if ui.rect_contains_pointer(br) {
        hint::set_text(
            ui.ctx(),
            frame::tr("space.early_heard"),
            frame::tr("face.spatium.balance_tip"),
            Caps::NONE,
        );
    }
    let er = |v: f32, b: &mut String| {
        if v <= cantus_dsp::spatium::model::ER_OFF_DB {
            b.push_str(frame::tr("space.off"));
        } else {
            modfx::db_pill(v, b);
        }
    };
    let window = room.er_end_ms;
    let size = move |v: f32, b: &mut String| controls::write_readout(window * v, "ms", b);
    knob(ui, s, host, m, p, (6, "er"), &er, "space.er_tip", hits);
    knob(
        ui,
        s,
        host,
        m,
        p,
        (7, "er_size"),
        &size,
        "space.er_size_tip",
        hits,
    );
    for (i, key, tip) in [
        (8, "distance", "space.distance_tip"),
        (9, "character", "space.character_tip"),
        (10, "bright", "space.bright_tip"),
    ] {
        knob(ui, s, host, m, p, (i, key), &pct, tip, hits);
    }
}

/// Whether the early reflections are drawn: on, and of a style that has them (a plate's and
/// a spring's are 40 dB down).
pub(super) fn early_shown(view: &View) -> bool {
    !matches!(view.s.style, Kind::Plate | Kind::Spring)
        && er_level_db(view.s.style, view.s.distance, view.s.er_db).is_some()
}

/// Ducking: what it listens to, what it took off over the last seconds and now, and its
/// four knobs.
#[allow(clippy::too_many_arguments)]
fn duck_card(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SpatiumInk,
    view: &View,
    hits: &mut Hits,
) {
    key_menu(host, st, ui, s, m, p, hits);
    let now = view.tel[tel::DUCK_DB];
    let buf = &mut String::with_capacity(12);
    let _ = write!(buf, "{now:.1}\u{a0}dB");
    with_brush(ui.painter(), |b| {
        duck_trace(b, m, p, &st.duck, view.s.duck_db);
        Words::new(12.0, p.ink).mono_strong().put(
            b,
            s,
            m,
            (879.0, 483.0),
            48.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
    });
    if ui.rect_contains_pointer(m.r(773.0, 461.0, 107.0, 36.0)) {
        hint::set_text(
            ui.ctx(),
            frame::tr("space.gr_name"),
            frame::tr("space.gr_tip"),
            Caps::NONE,
        );
    }
    let db = |v: f32, b: &mut String| modfx::db_pill(v, b);
    let pills: [controls::Pill<'_>; 4] = [&duck_db, &db, &ms, &ms];
    for (j, (key, tip)) in [
        ("duck", "space.duck_tip"),
        ("duck_thr", "space.duck_thr_tip"),
        ("duck_att", "space.duck_att_tip"),
        ("duck_rel", "space.duck_rel_tip"),
    ]
    .into_iter()
    .enumerate()
    {
        knob(ui, s, host, m, p, (11 + j, key), pills[j], tip, hits);
    }
}

/// Where the ducking listens: this strip's own input or any strip of the desk (Cantus), or
/// the plug-in's sidechain input, switched on (another DAW routes it).
#[allow(clippy::too_many_arguments)]
fn key_menu(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SpatiumInk,
    hits: &mut Hits,
) {
    let rev = host.revision();
    if st.key.as_ref().is_none_or(|(r, _)| *r != rev) {
        st.key = Some((rev, host.key_source()));
    }
    let name = frame::tr("space.key_name");
    let tip = frame::tr("space.key_tip");
    let id = ui.id().with("space-face-key");
    // Wider than the board's 128 by 8: «Su propia entrada» whole in Spanish.
    let r = (630.0, 468.0, 136.0, 22.0);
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
                frame::tr("space.key_own")
            };
            let (rect, _, at) = menu_box(ui, s, m, p, r, id, value, name, tip);
            hits.key_menu = rect;
            if let Some(at) = at {
                let mut items = vec![frame::radio(Src::Key("space.key_own"), current.is_none())];
                items.extend(
                    options
                        .iter()
                        .map(|(sid, text)| frame::radio(Src::Str(text), current == Some(*sid))),
                );
                if let Some(i) = controls::list(ui, s, id, at, 180.0, &items) {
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
                "space.key_own"
            });
            let (rect, _, at) = menu_box(ui, s, m, p, r, id, value, name, tip);
            hits.key_menu = rect;
            if let Some(at) = at {
                let items = [
                    frame::radio(Src::Key("space.key_own"), !on),
                    frame::radio(Src::Key("export.sidechain.external"), on),
                ];
                if let Some(i) = controls::list(ui, s, id, at, 180.0, &items) {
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

/// The output: the wet level per side and the sides' correlation, Width and Mix.
#[allow(clippy::too_many_arguments)]
fn output_card(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SpatiumInk,
    view: &View,
    hits: &mut Hits,
) {
    let buf = &mut String::with_capacity(12);
    with_brush(ui.painter(), |b| meters(b, s, m, p, view, buf));
    if ui.rect_contains_pointer(m.r(906.0, 459.0, 111.0, 40.0)) {
        hint::set_text(
            ui.ctx(),
            frame::tr("space.corr_name"),
            frame::tr("space.corr_tip"),
            Caps::NONE,
        );
    }
    knob(
        ui,
        s,
        host,
        m,
        p,
        (15, "width"),
        &pct,
        "space.width_tip",
        hits,
    );
    knob(ui, s, host, m, p, (16, "mix"), &pct, "space.mix_tip", hits);
}

// ---- the glasses -----------------------------------------------------------------------

/// A phosphor glass (dark in every theme) in its bezel: the bezel's metal light down it, the
/// glass lit from low left (a fan from the light, so its corners stay round).
pub(super) fn glass(
    b: &mut Brush,
    m: &Map,
    p: &SpatiumInk,
    (x, y, w, h): (f32, f32, f32, f32),
    rad: f32,
) {
    let k = m.k;
    let outer = m.r(x - 3.0, y - 3.0, w + 6.0, h + 6.0);
    b.rrect(
        outer,
        (rad + 2.0) * k,
        Fill::V(mix(p.plate, p.black, 0.5), mix(p.plate, p.white, 0.12)),
    );
    b.rrect_stroke(outer, (rad + 2.0) * k, k, p.edge);
    let r = m.r(x, y, w, h);
    let c = pos2(r.left() + 0.35 * r.width(), r.top() + 0.75 * r.height());
    let (rx, ry) = (0.9 * r.width(), 0.9 * r.height());
    let col = |q: Pos2| {
        let t = (((q.x - c.x) / rx).powi(2) + ((q.y - c.y) / ry).powi(2)).sqrt();
        mix(p.glass_hi, p.glass, t.clamp(0.0, 1.0))
    };
    // The outline: each corner's quarter turn, each side cut every 24 points.
    let rr = (rad * k).min(r.width() * 0.5).min(r.height() * 0.5);
    let corners = [
        (pos2(r.right() - rr, r.top() + rr), -90.0f32),
        (pos2(r.right() - rr, r.bottom() - rr), 0.0),
        (pos2(r.left() + rr, r.bottom() - rr), 90.0),
        (pos2(r.left() + rr, r.top() + rr), 180.0),
    ];
    let mut pts = [Pos2::ZERO; 160];
    let mut n = 0;
    let mut push = |q: Pos2, n: &mut usize| {
        if *n < pts.len() {
            pts[*n] = q;
            *n += 1;
        }
    };
    for (j, (cc, a0)) in corners.iter().enumerate() {
        for i in 0..=6 {
            let a = (a0 + 15.0 * i as f32).to_radians();
            push(*cc + egui::Vec2::angled(a) * rr, &mut n);
        }
        // The side to the next corner.
        let (next, na) = corners[(j + 1) % 4];
        let from = *cc + egui::Vec2::angled((a0 + 90.0).to_radians()) * rr;
        let to = next + egui::Vec2::angled(na.to_radians()) * rr;
        let steps = ((from.distance(to) / (24.0 * k)).ceil() as usize).max(1);
        for i in 1..steps {
            push(from + (to - from) * (i as f32 / steps as f32), &mut n);
        }
    }
    let cc = col(c);
    for i in 0..n {
        let (a, z) = (pts[i], pts[(i + 1) % n]);
        b.shaded_tri([c, a, z], [cc, col(a), col(z)]);
    }
}

/// The early reflections after the pre-delay, over their window (the model's own pattern):
/// left up, right down; the axis ends where the window does — the number of Size.
#[allow(clippy::too_many_arguments)]
fn taps(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SpatiumInk,
    pat: &cantus_dsp::spatium::model::ErPattern,
    shown: bool,
    buf: &mut String,
) {
    let (x, y, w, h) = (249.0, 460.0, 156.0, 38.0);
    glass(b, m, p, (x, y, w, h), 4.0);
    let k = m.k;
    buf.clear();
    if shown {
        let _ = write!(buf, "{}", Ms(pat.window_ms));
        nb(buf);
    } else {
        buf.push('\u{2013}');
    }
    let end = buf.chars().count() as f32 * 0.6 * 11.0;
    let (x0, x1, yc) = (x + 20.0, x + w - end - 11.0, y + h * 0.5);
    b.hline(
        m.p(x0, 0.0).x,
        m.p(x1, 0.0).x,
        m.p(0.0, yc).y,
        k,
        p.pgrid_hi,
    );
    let mono = Words::new(11.0, p.p_dim).mono();
    if shown {
        let span = pat.window_ms.max(1e-3);
        let tall = h * 0.5 - 4.0;
        for side in 0..2 {
            let col = if side == 0 {
                p.early
            } else {
                mix(p.early, p.glass, 0.25)
            };
            for t in 0..pat.count {
                let (tm, g) = (pat.t_ms[side][t], pat.gain[side][t]);
                let tx = x0 + tm / span * (x1 - x0);
                let ln = (g.abs() / 0.45 * tall).min(tall + 1.0);
                let y1 = if side == 0 { yc - ln } else { yc + ln };
                b.segment(m.p(tx, yc), m.p(tx, y1), 2.0 * k, col, false);
            }
        }
    } else {
        sans(11.0, p.p_dim).put(
            b,
            s,
            m,
            ((x0 + x1) * 0.5, yc + 4.0),
            x1 - x0,
            Align2::CENTER_CENTER,
            Src::Key("space.off"),
        );
    }
    let lr = Words::new(11.0, p.p_dim).strong();
    lr.put(
        b,
        s,
        m,
        (x + 11.0, yc - 5.0),
        12.0,
        Align2::CENTER_CENTER,
        Src::Key("space.left"),
    );
    lr.put(
        b,
        s,
        m,
        (x + 11.0, yc + 13.0),
        12.0,
        Align2::CENTER_CENTER,
        Src::Key("space.right"),
    );
    mono.put(
        b,
        s,
        m,
        (x + w - 6.0, yc + 4.0),
        end + 4.0,
        Align2::RIGHT_CENTER,
        Src::Str(buf),
    );
}

/// What Distance does: the early reflections' level as heard and the late field's, on one
/// scale from −12 to +2 dB.
#[allow(clippy::too_many_arguments)]
fn balance(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SpatiumInk,
    early: Option<f32>,
    late: f32,
    buf: &mut String,
) {
    let (x, y, w, h) = (425.0, 460.0, 174.0, 38.0);
    glass(b, m, p, (x, y, w, h), 4.0);
    let k = m.k;
    let (x0, x1) = (x + 66.0, x + w - 58.0);
    let lx = |d: f32| x0 + ((d + 12.0) / 14.0).clamp(0.0, 1.0) * (x1 - x0);
    b.vline(
        m.p(lx(0.0), 0.0).x,
        m.p(0.0, y + 4.0).y,
        m.p(0.0, y + h - 4.0).y,
        k,
        p.pgrid_hi,
    );
    for (i, (key, v, col, hi)) in [
        ("space.tail.early_word", early, p.early, p.early_hi),
        ("face.spatium.late", Some(late), p.late, p.late_hi),
    ]
    .into_iter()
    .enumerate()
    {
        // Early 1.5 under the board's −9: its word keeps the gap under Character that its
        // row's other heads keep over their first words (check_titles).
        let yy = y + h * 0.5 + if i == 0 { -7.5 } else { 9.0 };
        sans(11.0, hi).put(
            b,
            s,
            m,
            (x + 7.0, yy + 4.0),
            58.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        b.rrect(
            m.r(x0, yy - 3.5, x1 - x0, 7.0),
            2.0 * k,
            Fill::Solid(p.pgrid),
        );
        buf.clear();
        match v {
            Some(d) => {
                b.rrect(
                    m.r(x0, yy - 3.5, lx(d) - x0, 7.0),
                    2.0 * k,
                    Fill::Solid(col),
                );
                modfx::db_pill(d, buf);
            }
            None => buf.push_str(frame::tr("space.off")),
        }
        nb(buf);
        Words::new(11.0, p.p_ink).mono().put(
            b,
            s,
            m,
            (x + w - 6.0, yy + 4.0),
            54.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
    }
}

/// Ducking's reduction over the last seconds (one reading a frame, the newest at the right),
/// hanging from the top: its range at the foot.
fn duck_trace(
    b: &mut Brush,
    m: &Map,
    p: &SpatiumInk,
    hist: &std::collections::VecDeque<f32>,
    range: f32,
) {
    let (x, y, w, h) = (773.0, 461.0, 56.0, 36.0);
    glass(b, m, p, (x, y, w, h), 4.0);
    let k = m.k;
    let n = hist.len().min(super::DUCK_HISTORY);
    if n < 2 {
        return;
    }
    let range = range.max(6.0);
    let (x0, x1) = (x + 4.0, x + w - 4.0);
    let dy = |d: f32| y + 5.0 + (d / range).clamp(0.0, 1.0) * (h - 11.0);
    let mut pts = [Pos2::ZERO; super::DUCK_HISTORY];
    let skip = hist.len() - n;
    let step = (x1 - x0) / (super::DUCK_HISTORY - 1) as f32;
    for (i, gr) in hist.iter().skip(skip).enumerate() {
        pts[i] = m.p(x1 - (n - 1 - i) as f32 * step, dy(*gr));
    }
    let base = m.p(0.0, dy(0.0)).y;
    b.area(&pts[..n], base, with_alpha(p.warn, 0.35));
    b.polyline(&pts[..n], 1.8 * k, p.warn);
}

/// The wet signal's level per side and the sides' correlation (centre zero): their names,
/// their bars, their numbers.
fn meters(b: &mut Brush, s: &Style, m: &Map, p: &SpatiumInk, view: &View, buf: &mut String) {
    let (x, y, w) = (906.0, 459.0, 111.0);
    let k = m.k;
    let db = |v: f32| if v > 1e-6 { 20.0 * v.log10() } else { -120.0 };
    let (l, r) = (db(view.tel[tel::WET_L]), db(view.tel[tel::WET_R]));
    let rho = view.tel[tel::CORRELATION];
    let level = |d: f32| {
        if d >= 0.0 {
            p.danger
        } else if d > -6.0 {
            p.warn
        } else {
            p.meter
        }
    };
    let trouble = rho < super::MONO_TROUBLE;
    for (i, key) in ["space.left", "space.right", "space.corr"]
        .into_iter()
        .enumerate()
    {
        let yy = y + i as f32 * 14.0;
        sans(11.0, p.dim).put(
            b,
            s,
            m,
            (x, yy + 9.0),
            27.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        let (bx, bw) = (x + 28.0, w - 28.0 - 41.0);
        b.rrect(m.r(bx, yy + 1.0, bw, 8.0), 2.0 * k, Fill::Solid(p.glass));
        buf.clear();
        let mut ink = p.ink;
        if i < 2 {
            let d = if i == 0 { l } else { r };
            let f = ((60.0 + d) / 60.0).clamp(0.0, 1.0);
            if f > 0.0 {
                b.rrect(
                    m.r(bx + 1.0, yy + 2.0, (bw - 2.0) * f, 6.0),
                    k,
                    Fill::Solid(level(d)),
                );
            }
            if d > -100.0 {
                let a = (d * 10.0).round() / 10.0;
                if a < 0.0 {
                    let _ = write!(buf, "\u{2212}{:.1}", -a);
                } else {
                    let _ = write!(buf, "{a:.1}");
                }
            } else {
                buf.push_str("\u{2212}\u{221e}");
            }
        } else {
            let c = bx + bw * 0.5;
            let v = rho.clamp(-1.0, 1.0) * (bw * 0.5 - 1.0);
            let col = if trouble {
                p.danger
            } else if rho < 0.0 {
                p.warn
            } else {
                p.meter
            };
            if v.abs() > 0.2 {
                b.rect(m.r(c.min(c + v), yy + 2.0, v.abs(), 6.0), Fill::Solid(col));
            }
            b.vline(
                m.p(c, 0.0).x,
                m.p(0.0, yy).y,
                m.p(0.0, yy + 10.0).y,
                k,
                p.p_ink,
            );
            let a = (rho * 100.0).round() / 100.0;
            if a < 0.0 {
                let _ = write!(buf, "\u{2212}{:.2}", -a);
            } else {
                let _ = write!(buf, "{a:.2}");
            }
            if trouble {
                // On Paper's plate the warning reads deeper (4.5:1).
                ink = if p.light {
                    mix(p.danger, p.black, 0.5)
                } else {
                    p.danger
                };
            }
        }
        Words::new(11.0, ink).mono().put(
            b,
            s,
            m,
            (x + w, yy + 9.0),
            40.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
    }
}
