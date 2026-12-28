//! Fragor's head (round 49, ADR 0190: *Cabezal*): an amplifier head with a leather handle
//! and chromed corners — the window with the sound (`fragor_glass`) over a brass (or
//! nickel) panel that carries every global control. The covering, piping and hardware are
//! drawn here; the colours are `kit::skin::fragor_head`'s.
//!
//! Places are the approved board's, at 100 % (`docs/round49/design/fragor-A-calm.svg`;
//! round 51's polish, `tools/design/r51faces8/fragor.py`: the panel 104 pt tall, the glass
//! 22 pt shorter, the case 10 pt deeper over the rug's empty top edge): [`Map`] takes them
//! to the window.

use crate::kit::color::{mix, with_alpha, Hsl};
use crate::kit::skin::fragor_head::{self as pal, Head, Panel};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::skin::Weight;
use crate::kit::text::{self as ktext, Face, Role, Src, Text};
use crate::kit::{Brush, Fill};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};

pub(super) fn c(h: Hsl) -> Color32 {
    h.rgb()
}

/// The board's places to the window's: `o` is where the board's (0, 28) — the body's top
/// left, under the header — lands, `k` the window's scale.
#[derive(Copy, Clone, Debug)]
pub(super) struct Map {
    pub o: Pos2,
    pub k: f32,
}

/// The board's width and its header's height, in its own points.
pub(super) const BOARD_W: f32 = 1140.0;
pub(super) const BOARD_TOP: f32 = 28.0;

impl Map {
    /// What a retained drawing keys on: where the board lands and how big it is.
    pub fn id(&self) -> [u32; 3] {
        [self.o.x.to_bits(), self.o.y.to_bits(), self.k.to_bits()]
    }
    pub fn of(body: Rect, k: f32) -> Map {
        let x = body.left() + (body.width() - BOARD_W * k) * 0.5;
        Map {
            o: pos2(x, body.top()),
            k,
        }
    }
    pub fn p(&self, x: f32, y: f32) -> Pos2 {
        self.o + vec2(x, y - BOARD_TOP) * self.k
    }
    pub fn r(&self, x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect::from_min_size(self.p(x, y), vec2(w, h) * self.k)
    }
    /// A length.
    pub fn l(&self, v: f32) -> f32 {
        v * self.k
    }
    /// The board's height a body of `h` has, in board points.
    pub fn bottom(&self, body: Rect) -> f32 {
        BOARD_TOP + body.height() / self.k
    }
}

/// The ways a word is set on the head and the rug.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub(super) enum Type {
    /// A screen-printed legend: condensed semibold.
    Legend,
    /// Running words: condensed.
    Words,
    /// Digits: the mono face.
    Digits,
    /// A value's figures: the mono face at the board's 600 (its unit, if it has one, a size
    /// down after it — `kit::text`'s value and unit).
    Value,
    /// A scale's figures and an unchosen step: the mono face at the board's 500.
    Scale,
}

/// The board point where the head's case ends (round 51: 10 pt deeper, 340 → 350), the
/// panel's top and its height (104 pt: 258 … 332 before), and the glass's foot (252 → 228).
pub(super) const CASE_BOTTOM: f32 = 350.0;
pub(super) const PANEL_TOP: f32 = 236.0;
pub(super) const PANEL_H: f32 = 104.0;
pub(super) const GLASS_BOTTOM: f32 = 228.0;

/// The role and lettering a [`Type`] is set in.
fn lettering(kind: Type) -> (Role, Face) {
    let mono = |w: Option<Weight>| Face {
        letters: w.map(|w| (w, false)),
        mono: true,
        ..Face::ROLE
    };
    match kind {
        Type::Legend => (
            Role::Section,
            Face {
                letters: Some((Weight::SemiBold, true)),
                ..Face::ROLE
            },
        ),
        Type::Words => (
            Role::Body,
            Face {
                letters: Some((Weight::Regular, true)),
                ..Face::ROLE
            },
        ),
        Type::Digits => (Role::Value, mono(None)),
        Type::Value => (Role::Value, mono(Some(Weight::SemiBold))),
        Type::Scale => (Role::Value, mono(Some(Weight::Medium))),
    }
}

/// How wide `src` sets at `px` points (at 100 %), in the window's points.
pub(super) fn width_of(b: &Brush, m: &Map, src: Src<'_>, px: f32, kind: Type) -> f32 {
    let (role, face) = lettering(kind);
    let t = Text {
        src,
        ..Text::new("", role, Color32::PLACEHOLDER)
    };
    ktext::measure_face(b.ctx(), &t, m.k * px / role.size(), face).x
}

/// `src` at `px` points (at 100 %) anchored at `at`; returns where it was set.
#[allow(clippy::too_many_arguments)]
pub(super) fn word(
    b: &mut Brush,
    m: &Map,
    at: Pos2,
    align: Align2,
    src: Src<'_>,
    px: f32,
    kind: Type,
    color: Color32,
    caps: bool,
) -> Rect {
    let (role, face) = lettering(kind);
    let t = Text {
        src,
        ..Text::new("", role, color)
    }
    .caps(caps);
    let k = m.k * px / role.size();
    let size = ktext::measure_face(b.ctx(), &t, k, face);
    let r = align.anchor_size(at, size + vec2(2.0, 0.0));
    let _ = ktext::paint_face(b, r, &t, k, face);
    r
}

/// A shape between two outlines sampled at the same count, shaded top to bottom over
/// `y0` … `y1`.
pub(super) fn strip(
    b: &mut Brush,
    a: &[Pos2],
    z: &[Pos2],
    (y0, y1): (f32, f32),
    (top, bottom): (Color32, Color32),
) {
    let at = |p: Pos2| top.lerp_to_gamma(bottom, ((p.y - y0) / (y1 - y0)).clamp(0.0, 1.0));
    for i in 1..a.len().min(z.len()) {
        b.shaded_tri([a[i - 1], a[i], z[i]], [at(a[i - 1]), at(a[i]), at(z[i])]);
        b.shaded_tri(
            [a[i - 1], z[i], z[i - 1]],
            [at(a[i - 1]), at(z[i]), at(z[i - 1])],
        );
    }
}

/// A cubic from `p[0]` to `p[3]` sampled at `N` points.
pub(super) fn cubic<const N: usize>(p: [Pos2; 4]) -> [Pos2; N] {
    let mut out = [p[0]; N];
    for (i, q) in out.iter_mut().enumerate() {
        let t = i as f32 / (N - 1) as f32;
        let u = 1.0 - t;
        let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
        *q = pos2(
            (0..4).map(|j| p[j].x * w[j]).sum(),
            (0..4).map(|j| p[j].y * w[j]).sum(),
        );
    }
    out
}

/// A quadratic from `p[0]` to `p[2]` sampled at `N` points.
pub(super) fn quad<const N: usize>(p: [Pos2; 3]) -> [Pos2; N] {
    let c1 = p[0] + (p[1] - p[0]) * (2.0 / 3.0);
    let c2 = p[2] + (p[1] - p[2]) * (2.0 / 3.0);
    cubic([p[0], c1, c2, p[2]])
}

/// A screw head at `p`, radius `r`.
pub(super) fn screw(b: &mut Brush, m: &Map, p: Pos2, r: f32) {
    b.circle(
        p,
        m.l(r),
        Fill::V(c(pal::CHROME_TOP), c(pal::CHROME_BOTTOM)),
    );
    let d = vec2(0.62, 0.31) * m.l(r);
    b.segment(p - d, p + d, m.l(0.9), c(pal::CHROME_EDGE), false);
}

/// The leather handle standing on the head.
fn handle(b: &mut Brush, m: &Map) {
    let p = |x: f32, y: f32| m.p(x, y);
    let top: [Pos2; 48] = {
        let a: [Pos2; 16] = cubic([p(478., 52.), p(486., 32.), p(510., 33.), p(570., 33.)]);
        let z: [Pos2; 16] = cubic([p(570., 33.), p(630., 33.), p(654., 32.), p(662., 52.)]);
        std::array::from_fn(|i| match i {
            0..=15 => a[i],
            16..=31 => z[i - 16],
            _ => z[15],
        })
    };
    let under: [Pos2; 48] = {
        let a: [Pos2; 16] = cubic([p(494., 52.), p(500., 43.), p(514., 43.), p(570., 43.)]);
        let z: [Pos2; 16] = cubic([p(570., 43.), p(626., 43.), p(640., 43.), p(646., 52.)]);
        std::array::from_fn(|i| match i {
            0..=15 => a[i],
            16..=31 => z[i - 16],
            _ => z[15],
        })
    };
    let y = (p(0., 33.).y, p(0., 52.).y);
    strip(
        b,
        &top,
        &under,
        y,
        (c(pal::STRAP_TOP), c(pal::STRAP_BOTTOM)),
    );
    b.polyline(&top[..32], m.l(1.0), c(pal::STRAP_BOTTOM));
    b.polyline(&under[..32], m.l(1.0), c(pal::STRAP_BOTTOM));
    let a: [Pos2; 12] = cubic([p(488., 46.), p(500., 37.), p(520., 38.), p(570., 38.)]);
    let z: [Pos2; 12] = cubic([p(570., 38.), p(620., 38.), p(640., 37.), p(652., 46.)]);
    let stitch = with_alpha(c(pal::STITCH), 0.8);
    b.dashed(&a, m.l(1.0), stitch, m.l(4.0), m.l(3.0));
    b.dashed(&z, m.l(1.0), stitch, m.l(4.0), m.l(3.0));
    for x in [470.0, 642.0] {
        let cap = m.r(x, 46., 28., 9.);
        b.rrect(
            cap,
            m.l(3.0),
            Fill::V(c(pal::CHROME_TOP), c(pal::CHROME_BOTTOM)),
        );
        b.rrect_stroke(cap, m.l(3.0), b.px(), c(pal::CHROME_EDGE));
        for dx in [7.0, 21.0] {
            b.circle(p(x + dx, 50.5), m.l(1.8), Fill::Solid(c(pal::CHROME_EDGE)));
        }
    }
}

/// A chromed corner at (`x`, `y`), turned by the signs `sx`, `sy` toward the head's inside.
fn corner(b: &mut Brush, m: &Map, (x, y): (f32, f32), (sx, sy): (f32, f32)) {
    let p = |dx: f32, dy: f32| m.p(x + dx * sx, y + dy * sy);
    let turn: [Pos2; 12] = quad([p(0., 17.), p(0., 0.), p(17., 0.)]);
    let outer: [Pos2; 16] = std::array::from_fn(|i| match i {
        0 => p(0., 34.),
        1..=12 => turn[i - 1],
        _ => p(34., 0.),
    });
    let back: [Pos2; 12] = quad([p(8., 34.), p(9., 9.), p(34., 8.)]);
    let inner: [Pos2; 16] = std::array::from_fn(|i| match i {
        0..=1 => back[0],
        2..=13 => back[i - 2],
        _ => back[11],
    });
    let (y0, y1) = (p(0., 0.).y, p(0., 34.).y);
    strip(
        b,
        &outer,
        &inner,
        (y0.min(y1), y0.max(y1)),
        (c(pal::CHROME_TOP), c(pal::CHROME_BOTTOM)),
    );
    b.polyline(&outer, m.l(1.0), c(pal::CHROME_EDGE));
    b.polyline(&inner, m.l(1.0), c(pal::CHROME_EDGE));
    b.circle(p(8., 8.), m.l(2.2), Fill::Solid(c(pal::CHROME_EDGE)));
}

/// How strong the covering's grain is, on the head and on the ends: half the first build's
/// (0.55), nearer the board's plain leather (the owner's word, 2026-12-14).
pub(super) const GRAIN: f32 = 0.275;

/// The head: handle, covering, piping and corners (tessellated once, `fragor_retain`).
pub(super) fn case(b: &mut Brush, m: &Map, head: &Head, dark: bool) {
    let key = ("fragor-case", m.id(), head as *const Head as usize, dark);
    super::retain::retained(b, key, |b| case_geometry(b, m, head, dark));
}

fn case_geometry(b: &mut Brush, m: &Map, head: &Head, dark: bool) {
    let r = m.r(16., 52., 1108., CASE_BOTTOM - 52.);
    let shade = if dark { 0.55 } else { 0.30 };
    b.rrect_soft(
        r.translate(vec2(0.0, m.l(8.0))),
        m.l(18.0),
        Fill::Solid(with_alpha(c(pal::BLACK), shade)),
        m.l(16.0),
    );
    handle(b, m);
    b.rrect(r, m.l(18.0), Fill::V(c(head.tolex[0]), c(head.tolex[1])));
    textures::lay_rounded(b, r, m.l(18.0), Tile::Tolex, c(head.grain), GRAIN);
    b.rrect_stroke(
        m.r(26., 59., 1088., CASE_BOTTOM - 65.),
        m.l(12.0),
        m.l(2.4),
        c(head.pipe),
    );
    for (at, turn) in [
        ((16., 52.), (1., 1.)),
        ((1124., 52.), (-1., 1.)),
        ((16., CASE_BOTTOM), (1., -1.)),
        ((1124., CASE_BOTTOM), (-1., -1.)),
    ] {
        corner(b, m, at, turn);
    }
}

/// A brushed metal plate in `r`, corner `radius` (tessellated once).
pub(super) fn metal(b: &mut Brush, m: &Map, r: Rect, radius: f32, panel: &Panel) {
    let key = (
        "fragor-metal",
        m.id(),
        [r.min.x, r.min.y, r.max.x, r.max.y].map(f32::to_bits),
        radius.to_bits(),
        panel as *const Panel as usize,
    );
    super::retain::retained(b, key, |b| metal_geometry(b, m, r, radius, panel));
}

fn metal_geometry(b: &mut Brush, m: &Map, r: Rect, radius: f32, panel: &Panel) {
    let rr = m.l(radius);
    b.rrect(r, rr, Fill::V(c(panel.top), c(panel.bottom)));
    // The brushing: fine lines, light and shade by turns.
    let lines = ((r.height() / m.l(3.0)) as usize).min(120);
    for i in 0..lines {
        let y = r.top() + m.l(3.0) * (i as f32 + 1.0);
        if y >= r.bottom() - m.l(2.0) {
            break;
        }
        let col = if i % 2 == 1 {
            c(pal::WHITE)
        } else {
            c(panel.grain)
        };
        b.hline(
            r.left() + m.l(4.0),
            r.right() - m.l(4.0),
            y,
            m.l(0.6),
            with_alpha(col, 0.12),
        );
    }
    b.rrect_stroke(
        r.shrink(m.l(0.5)),
        rr,
        b.px(),
        with_alpha(mix(c(panel.top), c(pal::WHITE), 0.4), 0.8),
    );
}
