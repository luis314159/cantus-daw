//! The tape echo's tape (round 51): the oxide under the lanes on the same time axis, the input
//! heard lately running from the record head at 0, what the feedback wrote back a time later
//! each, and the play head at the time — what sits under it is what the first repeat plays.

use super::super::super::board::{Map, Words};
use super::lately::Lately;
use super::{width, word, Fall, Geo, BOT, HEADS, MID, OXIDE0, OXIDE1, X0, X1};
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::DelayInk;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use cantus_dsp::math;
use egui::{pos2, Align2, Color32, Pos2};

/// The middle of the oxide, and a full level's reach either side of it.
const MIDDLE: f32 = 0.5 * (OXIDE0 + OXIDE1);
const REACH: f32 = 13.5;
/// A trace flatter than this is bare oxide.
const FLAT: f32 = 0.12;
/// The words beside the heads: their baseline.
const WORDS: f32 = HEADS + 12.0;

/// A level's reach on the oxide.
fn reach(level: f32) -> f32 {
    REACH * math::powf(level.clamp(0.0, 1.0), 0.78)
}

/// The oxide, its two histories, the heads that touch it and their words.
#[allow(clippy::too_many_arguments)]
pub(super) fn tape(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &DelayInk,
    g: &Geo,
    fall: &Fall,
    lately: &Lately,
) {
    let k = m.k;
    let (w, h) = (X1 - X0, OXIDE1 - OXIDE0);
    let under = m.r(X0 - 2.0, OXIDE0 - 1.0, w + 4.0, h + 2.0);
    b.rrect(under, 2.0 * k, Fill::Solid(p.black));
    let oxide = m.r(X0, OXIDE0, w, h);
    b.rrect(
        oxide,
        k,
        Fill::Stops(&[(0.0, p.oxide0), (0.25, p.oxide1), (1.0, p.oxide2)]),
    );
    let lip = m.p(0.0, OXIDE0 + 0.6).y;
    b.hline(
        oxide.left(),
        oxide.right(),
        lip,
        k,
        with_alpha(p.oxide_lit, 0.45),
    );
    trace(b, m, p, g, lately, true, (p.back, p.back_lit));
    trace(b, m, p, g, lately, false, (p.heard, p.heard_lit));
    let name = Words::new(11.0, p.ph_dim).strong().caps(0.0);
    let key = Src::Key("face.delay.tape");
    let at = (X0 - 9.0, MIDDLE + 4.0);
    name.put(b, s, m, at, 46.0, Align2::RIGHT_CENTER, key);
    heads(b, s, m, p, g, fall);
}

/// A run of sound along the oxide: its edges over and under the middle, and its reach.
struct Run {
    top: [Pos2; Run::ROOM],
    foot: [Pos2; Run::ROOM],
    tall: [f32; Run::ROOM],
    n: usize,
}

impl Run {
    /// The history's steps across the plot, and a foot either side.
    const ROOM: usize = 640;

    fn new() -> Run {
        Run {
            top: [Pos2::ZERO; Run::ROOM],
            foot: [Pos2::ZERO; Run::ROOM],
            tall: [0.0; Run::ROOM],
            n: 0,
        }
    }

    fn put(&mut self, m: &Map, x: f32, a: f32) {
        if self.n < Run::ROOM {
            self.top[self.n] = m.p(x, MIDDLE - a);
            self.foot[self.n] = m.p(x, MIDDLE + a);
            self.tall[self.n] = a;
            self.n += 1;
        }
    }

    /// Paint the run and empty it: `most` is the history's highest reach, where its metal is
    /// lightest.
    fn paint(&mut self, b: &mut Brush, m: &Map, p: &DelayInk, most: f32, ink: (Color32, Color32)) {
        let n = std::mem::take(&mut self.n);
        if n < 2 {
            return;
        }
        let (top, foot) = (&self.top[..n], &self.foot[..n]);
        let (color, edge) = ink;
        for line in [top, foot] {
            b.polyline(line, 2.4 * m.k, with_alpha(p.trace_cut, 0.8));
        }
        let mid = m.p(0.0, MIDDLE).y;
        b.grid(n, 3, |i, j| {
            let shade = mix(color, p.black, 0.38 - 0.33 * self.tall[i] / most);
            match j {
                0 => (top[i], shade),
                1 => (pos2(top[i].x, mid), mix(color, p.black, 0.38)),
                _ => (foot[i], shade),
            }
        });
        for line in [top, foot] {
            b.polyline(line, 0.8 * m.k, with_alpha(edge, 0.9));
        }
    }
}

/// One history on the oxide, mirrored about its middle, its edge cut dark so the two read
/// apart: a run of sound at a time, the oxide bare between them.
fn trace(
    b: &mut Brush,
    m: &Map,
    p: &DelayInk,
    g: &Geo,
    lately: &Lately,
    back: bool,
    ink: (Color32, Color32),
) {
    let most = lately
        .along(back, g.span)
        .fold(0.0f32, |most, (_, v)| most.max(reach(v)));
    if most <= FLAT {
        return;
    }
    let mut run = Run::new();
    let mut before = None;
    for (age, level) in lately.along(back, g.span) {
        let a = reach(level);
        let x = g.x(age).min(X1);
        if a > FLAT {
            if let (0, Some(from)) = (run.n, before) {
                run.put(m, from, 0.0);
            }
            run.put(m, x, a);
        } else if run.n > 0 {
            run.put(m, x, 0.0);
            run.paint(b, m, p, most, ink);
        }
        before = Some(x);
    }
    run.paint(b, m, p, most, ink);
}

/// The record head at 0 and the play head at the time, its line across the tape and the dots
/// up to the repeat it plays. A word with no room beside its head is left out, never cut.
fn heads(b: &mut Brush, s: &Style, m: &Map, p: &DelayInk, g: &Geo, fall: &Fall) {
    let k = m.k;
    let x = g.x(fall.time).min(X1);
    // From the middle line while the first repeat is on the left alone, from the right lane's
    // 0 dB when it is on both.
    let from = if fall.ping { MID } else { BOT };
    let dots = [m.p(x, from), m.p(x, HEADS)];
    b.dashed(&dots, 1.2 * k, with_alpha(p.coral, 0.75), 1.5 * k, 4.0 * k);
    head(b, m, p, X0 + 0.5, [p.head_off0, p.head_off1]);
    head(b, m, p, x, [p.head0, p.head1]);
    b.segment(
        m.p(x, OXIDE0 + 1.0),
        m.p(x, OXIDE1),
        1.6 * k,
        p.head0,
        false,
    );
    let rec = Words::new(11.0, p.ph_dim).strong().caps(0.66);
    let play = Words::new(11.0, p.ph_ink).strong().caps(0.66);
    let (rk, pk) = (Src::Key("face.delay.rec"), Src::Key("face.delay.play"));
    if X0 + 15.0 + width(b, s, m, &rec, rk) + 6.0 <= x - 8.0 {
        word(b, s, m, &rec, (X0 + 15.0, WORDS), rk);
    }
    let wide = width(b, s, m, &play, pk);
    let at = if x + 14.0 + wide <= X1 {
        x + 14.0
    } else {
        x - 14.0 - wide
    };
    word(b, s, m, &play, (at, WORDS), pk);
}

/// A head: a block that narrows to its foot on the tape, its gap a dark line down it.
fn head(b: &mut Brush, m: &Map, p: &DelayInk, x: f32, metal: [Color32; 2]) {
    let k = m.k;
    let (top, waist, foot) = (HEADS + 1.0, HEADS + 10.0, OXIDE0 + 1.5);
    let sides = [(top, 8.0), (waist, 8.0), (foot, 2.4)];
    let left = sides.map(|(y, w)| m.p(x - w, y));
    let right = sides.map(|(y, w)| m.p(x + w, y));
    let edge = [left[0], left[1], left[2], right[2], right[1], right[0]];
    // Its black edge, half outside the metal, as the board strokes it.
    let heart = m.p(x, HEADS + 7.0);
    let wider = edge.map(|q| q + (q - heart).normalized() * (0.6 * k));
    b.polygon(&wider, p.black);
    b.grid(3, 2, |i, j| {
        let q = if j == 0 { left[i] } else { right[i] };
        let t = (sides[i].0 - top) / (foot - top);
        (q, mix(metal[0], metal[1], t))
    });
    b.segment(
        m.p(x, HEADS + 5.0),
        m.p(x, OXIDE0 + 1.0),
        1.2 * k,
        p.head_gap,
        false,
    );
}
