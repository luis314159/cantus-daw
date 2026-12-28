//! The tape echo's echoes (round 51): every repeat as the hit it is, in three bodies — what is
//! left of its lows, of 4 kHz and of 8 kHz — falling from its level over the time to the next;
//! the feedback's fall through their heads; each repeat's stem lit up to what it carries now,
//! and each lane's echo now on a meter of the lanes' own scale.

use super::super::super::board::{Map, Words};
use super::lately::Lately;
use super::{height, to_db, Fall, Geo, GLASS, LANE, MID, NAMES, RANGE_DB, TOP, X0, X1};
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::DelayInk;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use cantus_dsp::math;
use egui::{pos2, Align2, Color32, Pos2};

/// A hit's fall is drawn on this many points, over this share of the time to the next.
const POINTS: usize = 41;
const REACH: f32 = 0.93;
/// A body this quiet is not drawn.
const GONE_DB: f32 = -59.0;
/// Repeats closer than this carry no dot on their stems.
const CLOSE: f32 = 6.0;

/// A body's paint: its colour, its alpha at the level and at the middle line, its edge's.
type Body = (Color32, f32, f32, f32);

/// One body of a hit from board x `x`, `wide` to the next repeat, falling from `db` dB in the
/// upper lane or the lower, its edge over it.
#[allow(clippy::too_many_arguments)]
fn body(b: &mut Brush, m: &Map, p: &DelayInk, x: f32, wide: f32, db: f32, up: bool, c: Body) {
    let (color, head, foot, edge) = c;
    let sign = if up { -1.0 } else { 1.0 };
    let tall = height(db);
    let mut pts = [(Pos2::ZERO, 0.0f32); POINTS];
    let mut n = 0;
    for (i, q) in pts.iter_mut().enumerate() {
        let t = i as f32 / (POINTS - 1) as f32;
        let h = tall * math::powf(1.0 - t, 1.75);
        let h = if h < 0.4 { 0.0 } else { h };
        *q = (m.p(x + t * wide * REACH, MID + sign * h), h);
        n = i + 1;
        if h == 0.0 {
            break;
        }
    }
    if n < 2 {
        return;
    }
    let base = m.p(0.0, MID).y;
    b.grid(n, 2, |i, j| {
        let (q, h) = pts[i];
        if j == 0 {
            let a = foot + (head - foot) * h / tall;
            (q, with_alpha(color, a))
        } else {
            (pos2(q.x, base), with_alpha(color, foot))
        }
    });
    let line = pts.map(|(q, _)| q);
    let ink = with_alpha(color, edge);
    if p.glow > 0.0 {
        let halo = with_alpha(color, 0.22);
        b.glow_polyline(&line[..n], 1.2 * m.k, ink, halo, 2.0 * p.glow * m.k);
    } else {
        b.polyline(&line[..n], 1.2 * m.k, ink);
    }
}

/// The dry hit, the repeats — the last first, so each lies over the ones after it — and the
/// feedback's fall through their heads, in each lane from its own first repeat.
pub(super) fn bodies(b: &mut Brush, m: &Map, p: &DelayInk, g: &Geo, fall: &Fall) {
    let wide = g.x(fall.time) - X0;
    for up in [true, false] {
        body(b, m, p, X0, wide, 0.0, up, (p.dry, 0.42, 0.07, 0.8));
    }
    let paint: [Body; 3] = [
        (p.rust, 0.50, 0.16, 0.95),
        (p.coral, 0.62, 0.18, 0.95),
        (p.hot, 0.60, 0.12, 0.95),
    ];
    for n in (1..=fall.shown(g)).rev() {
        let on = fall.lanes(n);
        for up in [true, false] {
            if !on[usize::from(!up)] {
                continue;
            }
            for (i, c) in paint.into_iter().enumerate() {
                let db = fall.db(n, i);
                if db > GONE_DB {
                    body(b, m, p, g.x(fall.at(n)), wide, db, up, c);
                }
            }
        }
    }
    if fall.feedback > 0.0 {
        let end = g.span.min(fall.time * (1.0 - RANGE_DB / fall.each));
        for (up, first) in [(true, 1), (false, if fall.ping { 2 } else { 1 })] {
            let from = fall.at(first);
            if end <= from {
                continue;
            }
            let sign = if up { -1.0 } else { 1.0 };
            let q = [from, end].map(|t| {
                let h = height(fall.each * (t / fall.time - 1.0));
                m.p(g.x(t), MID + sign * h)
            });
            b.segment(q[0], q[1], 1.2 * m.k, with_alpha(p.coral, 0.7), true);
        }
    }
}

/// The middle line and, on it, each hit's stem: thin up to its level, lit up to what it carries
/// at this moment — what the tape holds at its time, by its fall. The first repeat's head in
/// each lane, and every one with room, wears a dot (the handles stand on two of them).
pub(super) fn stems(b: &mut Brush, m: &Map, p: &DelayInk, g: &Geo, fall: &Fall, now: &Lately) {
    let k = m.k;
    let mid = b.snap_mid(m.p(0.0, MID).y);
    b.hline(m.p(X0, 0.0).x, m.p(X1, 0.0).x, mid, k, p.grid_hi);
    let room = g.x(fall.time) - X0 >= CLOSE;
    for n in 0..=fall.shown(g) {
        let x = g.x(fall.at(n));
        let level = fall.db(n, 0);
        let lit = height(level + to_db(now.carried(fall.at(n))));
        let far = (n.saturating_sub(1) as f32 / 5.0).min(1.0);
        let (thin, core, halo) = if n == 0 {
            (p.dry, p.white, p.white)
        } else {
            (p.coral, mix(p.hot, p.cool_lit, far), p.coral)
        };
        let on = if n == 0 { [true, true] } else { fall.lanes(n) };
        for up in [true, false] {
            if !on[usize::from(!up)] {
                continue;
            }
            let at = |h: f32| m.p(x, if up { MID - h } else { MID + h });
            let head = at(height(level));
            b.segment(at(0.0), head, 1.4 * k, with_alpha(thin, 0.55), false);
            if lit > 1.0 {
                let bar = [at(0.0), at(lit)];
                b.glow_polyline(&bar, 3.0 * k, core, with_alpha(halo, 0.45), 5.0 * k);
            }
            // The two handles stand on the upper lane's first and third.
            if n > 0 && room && !(up && (n == 1 || n == 3)) {
                b.dot(head, 2.6 * k, mix(p.coral, p.cool, far));
            }
        }
    }
}

/// Each lane's echo now, on the lanes' own scale, and its word.
pub(super) fn meters(b: &mut Brush, s: &Style, m: &Map, p: &DelayInk, echo: [f32; 2]) {
    let k = m.k;
    let right = GLASS.0 + GLASS.2;
    let name = Words::new(11.0, p.ph_dim).strong().caps(0.0);
    let key = Src::Key("face.delay.now");
    name.put(
        b,
        s,
        m,
        (right - 10.0, NAMES),
        60.0,
        Align2::RIGHT_CENTER,
        key,
    );
    let x = right - 23.0;
    for (level, up) in echo.into_iter().zip([true, false]) {
        let top = if up { TOP } else { MID + 2.0 };
        let well = m.r(x, top, 9.0, LANE - 2.0);
        b.rrect(well, 1.5 * k, Fill::Solid(p.meter));
        b.rrect_stroke(well, 1.5 * k, k, p.grid_hi);
        // It ends inside its well: the last point and a half dB of the scale are the well's edge.
        let h = height(to_db(level)).min(LANE - 1.5);
        if h <= 3.0 {
            continue;
        }
        let (y, ends) = if up {
            (MID - h, (p.hot, p.rust))
        } else {
            (MID + 3.0, (p.rust, p.hot))
        };
        let bar = m.r(x + 2.0, y, 5.0, h - 3.0);
        b.rrect(bar, 0.8 * k, Fill::V(ends.0, ends.1));
    }
}
