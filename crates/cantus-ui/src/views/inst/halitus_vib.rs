//! The vibrato and the hairpin (children of [`super`], the face of Halitus).
//!
//! The vibrato is drawn as what it does to a held note: its pitch over the first second and a
//! half, straight for a quarter of a second, then the jaw's wave growing — the player's own
//! (`cantus_dsp::halitus::player::vib_wave`) at the depth and the rate set. The bead on it is
//! dragged: higher deepens it, sideways changes its rate.
//!
//! The hairpin is a crescendo's own sign, filled as far as the dynamic of what sounds.

use super::parts::{bead, glass, italic, put, sans, Board, Cx};
use super::read::{mark, MARKS};
use super::{Hits, Now};
use crate::kit::Brush;
use cantus_dsp::halitus::player::vib_wave;
use egui::{Align2, Pos2};

/// The time drawn, and the depth to each side: `vib.depth`'s most, cents.
const SPAN: f32 = 1.5;
const MOST: f32 = 40.0;
/// When the wave is whole, and when it starts (the player's own).
const WHOLE: f32 = 0.45;
const START: f32 = 0.25;

/// The vibrato's view: its axes on the board.
#[derive(Copy, Clone, Debug)]
pub(super) struct Plot {
    x0: f32,
    x1: f32,
    mid: f32,
    high: f32,
    foot: f32,
}

impl Plot {
    pub fn of((x, y, w, h): Board) -> Plot {
        Plot {
            x0: x + 48.0,
            x1: x + w - 10.0,
            mid: y + (h - 12.0) * 0.5 + 1.0,
            high: (h - 12.0) * 0.5 - 8.0,
            foot: y + h - 4.0,
        }
    }

    pub fn x(&self, s: f32) -> f32 {
        self.x0 + (self.x1 - self.x0) * s / SPAN
    }

    pub fn y(&self, cents: f32) -> f32 {
        self.mid - self.high * cents / MOST
    }

    /// The seconds at `x`, and the cents at `y`.
    pub fn s(&self, x: f32) -> f32 {
        (x - self.x0) / (self.x1 - self.x0) * SPAN
    }

    pub fn cents(&self, y: f32) -> f32 {
        (self.mid - y) / self.high * MOST
    }
}

/// The crest the bead stands on: the first one after the wave is whole, by its number.
pub(super) fn crest(rate: f32) -> i32 {
    (WHOLE * rate - 0.25).ceil() as i32
}

/// When crest `n` comes at `rate`.
pub(super) fn when(n: i32, rate: f32) -> f32 {
    START + (n as f32 + 0.25) / rate
}

/// The rate whose crest `n` comes at `s` seconds.
pub(super) fn rate_at(n: i32, s: f32) -> f32 {
    (n as f32 + 0.25) / (s - START).max(1e-3)
}

/// The pitch `s` seconds into a note, cents.
fn pitch(depth: f32, rate: f32, s: f32) -> f32 {
    depth * vib_wave(f64::from(s), f64::from(rate)) as f32
}

/// The view in `r` (board): the pitch over the note's start, its bead on crest `n` (lit when
/// `hot`). Where the bead stands, on the board.
pub(super) fn view(
    b: &mut Brush,
    c: &Cx<'_>,
    r: Board,
    (depth, rate): (f32, f32),
    (n, hot): (i32, bool),
) -> (f32, f32) {
    let (m, p, k) = (c.m, c.p, c.m.k);
    glass(b, c, r);
    let q = Plot::of(r);
    let dim = sans(11.0, p.dim, false);
    for (cents, said) in [(MOST, "+40 ct"), (0.0, "0"), (-MOST, "\u{2212}40")] {
        let y = q.y(cents);
        b.segment(m.p(q.x0, y), m.p(q.x1, y), k, p.grid, false);
        put(b, c, dim, (q.x0 - 5.0, y + 4.0), Align2::RIGHT_CENTER, said);
    }
    for s in [0.5, 1.0, 1.5] {
        let x = q.x(s);
        b.segment(m.p(x, q.y(MOST)), m.p(x, q.y(-MOST)), k, p.grid, false);
    }
    for (s, said) in [(0.5, "0.5 s"), (1.0, "1 s")] {
        put(b, c, dim, (q.x(s), q.foot), Align2::CENTER_CENTER, said);
    }
    const N: usize = 201;
    let line: [Pos2; N] = std::array::from_fn(|i| {
        let s = SPAN * i as f32 / (N - 1) as f32;
        m.p(q.x(s), q.y(pitch(depth, rate, s)))
    });
    b.polyline(&line, 2.0 * k, p.accent);
    let at = (q.x(when(n, rate)), q.y(depth));
    bead(b, c, m.p(at.0, at.1), hot);
    at
}

/// The hairpin in `r` (board): filled to the dynamic that sounds, its mark lit under it.
pub(super) fn hairpin(b: &mut Brush, c: &Cx<'_>, hits: &mut Hits, r: Board, now: &Now) {
    let (m, p, k) = (c.m, c.p, c.m.k);
    let (x, y, w, h) = r;
    let end = |u: f32, up: f32| m.p(x + w * u, y + 0.5 * h * (1.0 + up * u));
    b.polygon(&[end(0.0, 0.0), end(1.0, -1.0), end(1.0, 1.0)], p.well);
    let live = now.key.is_some();
    if live {
        let u = (now.dynamic + 0.5) / 5.0;
        b.polygon(&[end(0.0, 0.0), end(u, -1.0), end(u, 1.0)], p.ice);
        hits.read("hairpin", format!("{u:.3}"));
    }
    let line = [end(1.0, -1.0), end(0.0, 0.0), end(1.0, 1.0)];
    // Its two sides apart: the joint of so sharp a tip leaned the lower one, and it broke up
    // into dashes.
    b.segment(line[1], line[0], 1.2 * k, p.track, true);
    b.segment(line[1], line[2], 1.2 * k, p.track, true);
    b.segment(line[0], line[2], 1.2 * k, p.track, true);
    for (i, said) in MARKS.iter().enumerate() {
        let on = live && i == mark(now.dynamic);
        let at = (x + w * (i as f32 + 0.5) / 5.0, y + h + 14.0);
        let ink = if on { p.title } else { p.dim };
        put(b, c, italic(13.0, ink), at, Align2::CENTER_CENTER, said);
    }
    hits.note("hairpin", m.r(x, y, w, h + 18.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The line is the player's own wave, and the bead stands on its crest and comes back from
    /// where it is dropped to the rate it stands for.
    #[test]
    fn the_wave_is_the_player_s_and_the_bead_on_its_crest() {
        for (depth, rate) in [(10.0f32, 4.85f32), (40.0, 3.0), (25.0, 7.0)] {
            for i in 0..40 {
                let s = 1.5 * i as f32 / 39.0;
                let want = f64::from(depth) * vib_wave(f64::from(s), f64::from(rate));
                assert!((f64::from(pitch(depth, rate, s)) - want).abs() < 1e-4);
            }
            let n = crest(rate);
            let s = when(n, rate);
            assert!(s < SPAN - 0.1, "{rate}: off the view");
            assert!(
                (pitch(depth, rate, s) - depth).abs() < 1e-3 * depth,
                "{rate}"
            );
            assert!((rate_at(n, s) - rate).abs() < 1e-3);
        }
        let q = Plot::of((735.0, 174.0, 287.0, 95.0));
        assert!((q.s(q.x(0.8)) - 0.8).abs() < 1e-4);
        assert!((q.cents(q.y(17.0)) - 17.0).abs() < 1e-3);
    }
}
