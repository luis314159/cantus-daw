//! The rug under Fragor's head (round 49, ADR 0190): where the pedals stand — the pedals
//! themselves as they always were (`pedal_draw`) —, the track's jacks at its two ends and,
//! under each pedal, the strip of cloth tape that is its slot: its place in the chain, what
//! it is, and the slot parameter's own control.

use super::super::pedal_draw as pd;
use super::amp::{c, word, Map, Type};
use crate::kit::color::{ensure_contrast, with_alpha};
use crate::kit::skin::fragor_head::{self as pal, Rug};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::text::{self as ktext, Src};
use crate::kit::{Brush, Fill, Style};
use egui::{pos2, vec2, Align2, Pos2, Rect, Vec2};

/// The rug's left edge, width and top, board points.
const X: f32 = 30.0;
const W: f32 = 1080.0;
const TOP: f32 = 356.0;
/// From the rug's foot: the pedals' feet, the tapes' top.
const FEET: f32 = 34.0;
const TAPE: f32 = 26.0;
/// The scale the pedals stand at when the rug has the room.
const SCALE: f32 = 1.1;
/// The pedals' letters on the rug, the board's: 11.6 and 17.1 points at its 110 %, semibold.
pub(super) const PRINT: pd::Print = pd::Print {
    words: 10.5,
    name: 15.5,
    face: ktext::Face {
        letters: Some((crate::kit::skin::Weight::SemiBold, true)),
        tracking_milli: 0,
        mono: false,
    },
};
/// The widest gap between two pedals, at 100 %.
const GAP: f32 = 82.0;

/// Where the pedals and the jacks go.
#[derive(Copy, Clone, Debug)]
pub(super) struct Layout {
    /// The rug.
    pub rug: Rect,
    pub pedals: [Rect; 3],
    pub jacks: [Pos2; 2],
    /// The pedals are wider than their room: their width and how far they are scrolled.
    pub overflow: Option<(f32, f32)>,
}

/// The rug of a body `body`.
pub(super) fn rug_rect(m: &Map, body: Rect) -> Rect {
    let h = (m.bottom(body) - 12.0 - TOP).max(200.0);
    m.r(X, TOP, W, h)
}

/// The pedals of `sizes` (each at 100 %) between board `x0` and `x1`: at the board's scale,
/// smaller where the rug has less room, never under 55 %, then scrolled sideways.
pub(super) fn layout(
    m: &Map,
    rug: Rect,
    (x0, x1): (f32, f32),
    sizes: [Vec2; 3],
    scroll: f32,
) -> Layout {
    let k = m.k;
    let feet = rug.bottom() - m.l(FEET);
    let inner = Rect::from_min_max(
        pos2(m.p(x0, 0.).x, rug.top() + m.l(44.0)),
        pos2(m.p(x1, 0.).x, feet),
    );
    let total: f32 = sizes.iter().map(|s| s.x).sum::<f32>() + 2.0 * 26.0;
    let tallest = sizes.iter().map(|s| s.y).fold(pd::SIZE.y, f32::max);
    let fit = (inner.height() / tallest)
        .min(inner.width() / total)
        .min(SCALE * k);
    let scale = fit.max(0.55 * k);
    let widths: f32 = sizes.iter().map(|s| s.x).sum::<f32>() * scale;
    let gap = ((inner.width() - widths) * 0.5).clamp(26.0 * scale, (GAP * k).max(26.0 * scale));
    let content = widths + 2.0 * gap;
    let overflow = (content > inner.width() + 0.5).then_some(content);
    let shift = overflow.map_or(0.0, |w| (w - inner.width()) * scroll.clamp(0.0, 1.0));
    let mut x = if overflow.is_some() {
        inner.left() - shift
    } else {
        inner.center().x - content * 0.5
    };
    let mut pedals = [Rect::NOTHING; 3];
    for (p, size) in pedals.iter_mut().zip(sizes) {
        let sz = size * scale;
        *p = Rect::from_min_size(pos2(x, feet - sz.y), sz);
        x += sz.x + gap;
    }
    let jy = rug.top() + m.l(58.0);
    Layout {
        rug,
        pedals,
        jacks: [pos2(m.p(72., 0.).x, jy), pos2(m.p(1068., 0.).x, jy)],
        overflow: overflow.map(|w| (w, shift)),
    }
}

/// The diamonds' places round the border of `field`, handed to `f`.
fn border(m: &Map, r: Rect, mut f: impl FnMut(Pos2)) {
    let mut x = r.left() + m.l(24.0);
    while x < r.right() - m.l(20.0) {
        f(pos2(x, r.top() + m.l(15.0)));
        f(pos2(x, r.bottom() - m.l(15.0)));
        x += m.l(24.0);
    }
    let mut y = r.top() + m.l(39.0);
    while y < r.bottom() - m.l(30.0) {
        f(pos2(r.left() + m.l(15.0), y));
        f(pos2(r.right() - m.l(15.0), y));
        y += m.l(24.0);
    }
}

/// The rug: fringe, ground, the border of stepped diamonds, the field.
pub(super) fn paint(b: &mut Brush, m: &Map, r: Rect, rug: &Rug) {
    let key = (
        "fragor-rug",
        m.id(),
        [r.min.x, r.min.y, r.max.x, r.max.y].map(f32::to_bits),
        rug as *const Rug as usize,
    );
    super::retain::retained(b, key, |b| rug_geometry(b, m, r, rug));
}

fn rug_geometry(b: &mut Brush, m: &Map, r: Rect, rug: &Rug) {
    let fringe = with_alpha(c(rug.fringe), 0.8);
    let mut y = r.top() + m.l(3.0);
    while y < r.bottom() - m.l(2.0) {
        b.segment(
            pos2(r.left() - m.l(14.0), y),
            pos2(r.left(), y),
            m.l(1.4),
            fringe,
            true,
        );
        b.segment(
            pos2(r.right(), y),
            pos2(r.right() + m.l(14.0), y),
            m.l(1.4),
            fringe,
            true,
        );
        y += m.l(6.0);
    }
    b.rrect_soft(
        r.translate(vec2(0.0, m.l(3.0))),
        m.l(3.0),
        Fill::Solid(with_alpha(c(pal::BLACK), 0.35)),
        m.l(6.0),
    );
    b.rrect(r, m.l(3.0), Fill::Solid(c(rug.ground)));
    b.rrect_stroke(
        r.shrink(m.l(6.0)),
        0.0,
        m.l(1.2),
        with_alpha(c(rug.motif2), 0.45),
    );
    let field = r.shrink(m.l(24.0));
    b.rect(field, Fill::Solid(c(rug.field)));
    b.rrect_stroke(field, 0.0, m.l(1.2), c(rug.motif2));
    for (size, col) in [
        (6.0, with_alpha(c(rug.motif), 0.62)),
        (2.0, with_alpha(c(rug.motif2), 0.8)),
    ] {
        let d = m.l(size);
        border(m, r, |p| {
            b.polygon(
                &[
                    p - vec2(0.0, d),
                    p + vec2(d, 0.0),
                    p + vec2(0.0, d),
                    p - vec2(d, 0.0),
                ],
                col,
            );
        });
    }
    // The pile: half-way between the board's plain cloth and the first build's (0.10), the
    // owner's word (2026-12-15).
    textures::lay(b, r.shrink(m.l(3.0)), Tile::Tolex, c(pal::WHITE), 0.05);
}

/// A jack of the track at `p`: its box, the socket and its word.
pub(super) fn jack(b: &mut Brush, m: &Map, p: Pos2, key: &str) {
    let text = ktext::Text::key(key, crate::kit::text::Role::Section, c(pal::JACK_WORD));
    let wide = ktext::measure(b.ctx(), &text.caps(true), m.k).x + m.l(8.0);
    let w = wide.max(m.l(34.0));
    let r = Rect::from_min_size(pos2(p.x - w * 0.5, p.y - m.l(3.0)), vec2(w, m.l(30.0)));
    b.rrect(r, m.l(6.0), Fill::V(c(pal::JACK_TOP), c(pal::JACK_BOTTOM)));
    b.rrect_stroke(r, m.l(6.0), m.l(1.0), c(pal::JACK_EDGE));
    let hole = p + vec2(0.0, m.l(7.0));
    b.circle(hole, m.l(5.0), Fill::Solid(c(pal::JACK_HOLE)));
    b.circle_stroke(hole, m.l(5.0), m.l(2.0), c(pal::JACK_RING));
    word(
        b,
        m,
        p + vec2(0.0, m.l(20.0)),
        Align2::CENTER_CENTER,
        Src::Key(key),
        10.5,
        Type::Legend,
        c(pal::JACK_WORD),
        true,
    );
}

/// The words' size on a tape, at 100 %.
const WORDS: f32 = 13.0;

/// Where slot `i`'s tape lies: under its pedal, as wide as its words ask and its
/// neighbours leave (`words`: their width at 100 %, 0 for an empty slot's).
pub(super) fn tape_rect(m: &Map, lay: &Layout, i: usize, words: f32) -> Rect {
    let p = lay.pedals[i];
    let want = m.l(if words > 0.0 { words + 52.0 } else { 40.0 });
    let cx = p.center().x;
    let mut half = f32::INFINITY;
    for (j, q) in lay.pedals.iter().enumerate() {
        if j != i {
            half = half.min((q.center().x - cx).abs() * 0.5 - m.l(5.0));
        }
    }
    // At the rug's ends, the border is the limit.
    half = half
        .min(cx - lay.rug.left() - m.l(8.0))
        .min(lay.rug.right() - cx - m.l(8.0))
        .max(m.l(20.0));
    let w = want.min(half * 2.0);
    Rect::from_min_size(
        pos2(cx - w * 0.5, lay.rug.bottom() - m.l(TAPE)),
        vec2(w, m.l(21.0)),
    )
}

/// The width of `key`'s words on a tape at 100 %.
pub(super) fn words_width(ctx: &egui::Context, key: &str) -> f32 {
    let t = ktext::Text::key(key, crate::kit::text::Role::Body, c(pal::BLACK));
    let face = ktext::Face {
        letters: Some((crate::kit::skin::Weight::Regular, true)),
        ..ktext::Face::ROLE
    };
    let k = WORDS / crate::kit::text::Role::Body.size();
    ktext::measure_face(ctx, &t, k, face).x
}

/// A tape in `r`, torn at both ends and a little askew (`tilt`), with its slot's number
/// and, where a pedal stands, its words (`words`: the key and their width at 100 %).
#[allow(clippy::too_many_arguments)]
pub(super) fn tape(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    r: Rect,
    n: usize,
    words: Option<(&str, f32)>,
    tilt: f32,
    hot: bool,
    rug: &Rug,
) {
    let (x0, x1, y) = (r.left(), r.right(), r.top());
    let t = m.l(tilt);
    let p = |x: f32, dy: f32| pos2(x, y + m.l(dy));
    let body = [
        p(x0, 0.0) + vec2(0.0, t),
        p(x1 - m.l(3.0), 0.0) - vec2(0.0, t),
        p(x1 - m.l(3.0), 21.0) - vec2(0.0, t),
        p(x0 + m.l(3.0), 21.0) + vec2(0.0, t),
    ];
    b.polygon(
        &body.map(|q| q + vec2(0.0, m.l(2.0))),
        with_alpha(c(pal::BLACK), 0.3),
    );
    b.polygon(&body, c(rug.tape));
    // The torn ends.
    b.polygon(
        &[
            p(x1 - m.l(3.0), 6.0),
            p(x1 + m.l(1.0), 12.0),
            p(x1 - m.l(3.0), 17.0),
        ],
        c(rug.tape),
    );
    b.polygon(
        &[
            p(x0 + m.l(1.0), 3.0),
            p(x0 + m.l(1.0), 14.0),
            p(x0 - m.l(2.0), 8.0),
        ],
        c(rug.tape),
    );
    let ink = c(rug.tape_ink);
    if hot {
        let edge = ensure_contrast(s.t.highlight, c(rug.tape), 3.0);
        b.rrect_stroke(r.expand(m.l(2.0)), m.l(3.0), m.l(1.6), edge);
    }
    let digit = ["1", "2", "3"][n];
    let mid = y + m.l(10.5);
    let num = if words.is_some() {
        x0 + m.l(18.0)
    } else {
        r.center().x
    };
    word(
        b,
        m,
        pos2(num, mid),
        Align2::CENTER_CENTER,
        Src::Str(digit),
        13.0,
        Type::Digits,
        ink,
        false,
    );
    let Some((key, width)) = words else {
        return;
    };
    let px = b.px();
    b.vline(
        x0 + m.l(29.0),
        y + m.l(4.0),
        y + m.l(17.0),
        px,
        with_alpha(ink, 0.5),
    );
    // Smaller where the neighbours leave less: a tape's words are never cut.
    let room = (r.width() - m.l(45.0)) / m.k;
    let size = if width > room {
        // In whole points, so a window dragged wider or narrower asks for a few sizes, not
        // a new one a frame (each would be rasterised).
        (WORDS * room / width).floor().max(9.0)
    } else {
        WORDS
    };
    word(
        b,
        m,
        pos2(x0 + m.l(37.0), mid),
        Align2::LEFT_CENTER,
        Src::Key(key),
        size,
        Type::Words,
        ink,
        false,
    );
}

/// The ink written straight on the rug (an empty slot's words).
pub(super) fn ink(rug: &Rug) -> egui::Color32 {
    ensure_contrast(c(rug.ink), c(rug.field), 4.5)
}
