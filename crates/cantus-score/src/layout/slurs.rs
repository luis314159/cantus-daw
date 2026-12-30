//! r51:conductor — slurs from the notes' **Legato** technique (public issue #4, ADR 0202),
//! so the staff phrases as the track plays. What sounds joined is under one curve:
//!
//! - a note marked Legato is tied to the note it follows (`note_art::tie_legato`), so the
//!   slur starts at that note and runs on while the next ones are marked;
//! - a rest ends it, and so does a note with a bow of its own (a slur is one bow: Gould,
//!   *Behind Bars*, "Strings"), and a repeated pitch, which is struck again and under a
//!   curve would read as a tie.
//!
//! Drawn after Gould ("Slurs"): below when every stem is up, above otherwise, on its voice's
//! side when two share the staff; from head to head, or from the stem's end on the stem's
//! side; beyond the articulations; flat shoulders over a long phrase; clear of every note
//! it covers; broken over a system's end.

use super::chord::y_of;
use super::draw::SystemPlan;
use super::notes::{EvKey, EventPlace};
use super::sky::Skyline;
use super::techmarks::{close_marks_of, TechEvent};
use crate::build::Techs;
use crate::display::Item;
use crate::glyphs::defaults;
use crate::model::{Kind, Staff, Stem};
use cantus_core::play_profile::tech;
use std::collections::HashMap;

/// One slur of a staff: its first and last events.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Slur {
    pub from: EvKey,
    pub to: EvKey,
}

/// The slurs of a staff, voice by voice, in order.
pub fn of(staff: &Staff, techs: &Techs) -> Vec<Slur> {
    let mut out = Vec::new();
    if !techs.values().any(|t| t.has(tech::LEGATO)) {
        return out;
    }
    let voices = staff.bars.iter().map(|b| b.voices.len()).max().unwrap_or(0);
    for vi in 0..voices {
        let mut cur: Option<Slur> = None;
        // The note before: its key and its pitches, while nothing has come between.
        let mut prev: Option<(EvKey, Vec<u8>)> = None;
        for (b, bar) in staff.bars.iter().enumerate() {
            let Some(v) = bar.voices.get(vi) else {
                out.extend(cur.take());
                prev = None;
                continue;
            };
            let mut at = 0;
            for (ei, e) in v.events.iter().enumerate() {
                let key = (b, vi, ei);
                let gap = e.start > at;
                at = e.end();
                let hs = match &e.kind {
                    Kind::Chord(hs) if !gap => hs,
                    Kind::Chord(hs) => {
                        out.extend(cur.take());
                        prev = None;
                        hs
                    }
                    Kind::Rest { .. } => {
                        out.extend(cur.take());
                        prev = None;
                        continue;
                    }
                };
                let mut pitches: Vec<u8> = hs.iter().map(|h| h.pitch).collect();
                pitches.sort_unstable();
                if hs.iter().all(|h| h.tied_from) {
                    // The same note held on: the slur reaches its last value.
                    if let Some(s) = cur.as_mut() {
                        s.to = key;
                    }
                    prev = Some((prev.map_or(key, |p| p.0), pitches));
                    continue;
                }
                let own = || {
                    hs.iter()
                        .filter(|h| !h.tied_from)
                        .filter_map(|h| techs.get(&h.id))
                };
                let joined = own().any(|t| t.has(tech::LEGATO)) && own().all(|t| t.dir.is_none());
                match &prev {
                    Some((k, p)) if joined && *p != pitches => {
                        cur.get_or_insert(Slur { from: *k, to: key }).to = key;
                    }
                    _ => out.extend(cur.take()),
                }
                prev = Some((key, pitches));
            }
        }
        out.extend(cur);
    }
    out
}

/// One event as the slur meets it: where it may start or end, and how far its ink reaches.
struct Point {
    x: f32,
    /// Its outermost ink on the slur's side (head, stem's end or articulation).
    y: f32,
    /// The ink the curve must clear: `(x, y)`.
    ink: [(f32, f32); 2],
}

const GAP: f32 = 0.4;
const CLEAR: f32 = 0.35;

/// Draw a staff's slurs in the system `plan`.
pub fn draw(
    slurs: &[Slur],
    staff: &Staff,
    plan: &SystemPlan,
    places: &HashMap<EvKey, EventPlace>,
    techs: &[TechEvent],
    out: &mut Vec<Item>,
    sky: &mut Skyline,
) {
    let marks: HashMap<EvKey, usize> = techs.iter().map(|t| (t.key, close_marks_of(t))).collect();
    let here = |s: &&Slur| s.from.0 <= plan.last_bar && s.to.0 >= plan.first_bar;
    for s in slurs.iter().filter(here) {
        let vi = s.from.1;
        let mut keys: Vec<EvKey> = Vec::new();
        for b in s.from.0.max(plan.first_bar)..=s.to.0.min(plan.last_bar) {
            let n = staff.bars[b].voices.get(vi).map_or(0, |v| v.events.len());
            keys.extend(
                (0..n)
                    .map(|e| (b, vi, e))
                    .filter(|k| *k >= s.from && *k <= s.to),
            );
        }
        let ps: Vec<(EvKey, &EventPlace)> = keys
            .iter()
            .filter_map(|k| places.get(k).map(|p| (*k, p)))
            .collect();
        let (Some(first), Some(last)) = (ps.first(), ps.last()) else {
            continue;
        };
        let two = ps.iter().any(|(k, _)| staff.bars[k.0].voices.len() > 1);
        let above = if two {
            vi == 0
        } else {
            ps.iter().any(|(_, p)| p.stem == Stem::Down)
        };
        // Worked upward: below is its mirror.
        let m = if above { 1.0 } else { -1.0 };
        let points: Vec<Point> = ps
            .iter()
            .map(|(k, p)| point(staff, *k, p, above, two, marks.get(k).copied().unwrap_or(0)))
            .collect();
        let (open_in, open_out) = (first.0 != s.from, last.0 != s.to);
        let (a, z) = (&points[0], &points[points.len() - 1]);
        let mut x0 = a.x;
        let mut x1 = z.x;
        if open_in {
            x0 = plan.preamble_end.min(first.1.x0 - 1.2);
        }
        if open_out {
            x1 = plan.bar_end.last().copied().unwrap_or(plan.x1) - 0.2;
        }
        if x1 - x0 < 0.6 {
            continue;
        }
        let (mut y0, mut y1) = (a.y * m - GAP, z.y * m - GAP);
        // A tip lying on a staff line reads as a thickened line: into the white beyond it.
        let off = |y: f32| {
            let line = (y * m).round();
            if (0.0..=4.0).contains(&line) && (y * m - line).abs() < 0.24 {
                line * m - 0.24
            } else {
                y
            }
        };
        (y0, y1) = (off(y0), off(y1));
        // Never steeper than a third: the inner end comes out to meet the slope.
        let steep = 0.33 * (x1 - x0);
        y0 = y0.min(y1 + steep);
        y1 = y1.min(y0 + steep);
        // What it covers; an open end's own note is covered too.
        let lo = if open_in { 0 } else { 1 };
        let hi = points.len() - if open_out { 0 } else { 1 };
        let ink: Vec<(f32, f32)> = points
            .get(lo..hi)
            .unwrap_or(&[])
            .iter()
            .flat_map(|p| p.ink)
            .map(|(x, y)| (x, y * m - CLEAR))
            .collect();
        let p = fit([x0, y0], [x1, y1], &ink);
        let p = p.map(|q| [q[0], q[1] * m]);
        for w in polyline(&p).windows(2) {
            let half = defaults::SLUR_MIDPOINT_THICKNESS * 0.5;
            let (y0, y1) = (w[0][1].min(w[1][1]) - half, w[0][1].max(w[1][1]) + half);
            sky.add([w[0][0], y0, w[1][0], y1]);
        }
        out.push(Item::Curve {
            p,
            end: defaults::SLUR_ENDPOINT_THICKNESS,
            mid: defaults::SLUR_MIDPOINT_THICKNESS,
            up: above,
            owner: None,
        });
    }
}

fn point(staff: &Staff, k: EvKey, p: &EventPlace, above: bool, two: bool, marks: usize) -> Point {
    let hs = match &staff.bars[k.0].voices[k.1].events[k.2].kind {
        Kind::Chord(hs) => hs.as_slice(),
        Kind::Rest { .. } => &[],
    };
    let sign = if above { -1.0 } else { 1.0 };
    let outer = if above {
        hs.iter().map(|h| h.pos).max()
    } else {
        hs.iter().map(|h| h.pos).min()
    }
    .unwrap_or(0);
    let head = y_of(outer) + sign * 0.5;
    let centre = p.x0 + (p.x1 - p.x0).min(1.18) * 0.5;
    let stem_side = (p.stem == Stem::Up) == above;
    let (mut x, mut y) = (centre, head);
    if let (true, Some(sx), Some(tip)) = (stem_side, p.stem_x, p.tip) {
        (x, y) = (sx, tip);
    }
    // The articulations sit away from the stem, or on the voice's side.
    if marks > 0 && (two || !stem_side) {
        y += sign * (0.45 + 0.9 * marks as f32);
    }
    // A sharp or a flat rises past its head.
    let altered = hs.iter().any(|h| h.pos == outer && h.accidental.is_some());
    let side = if altered {
        (p.x0 - 0.7, head + sign * 0.9)
    } else {
        (centre, head)
    };
    Point {
        x,
        y,
        ink: [(x, y), side],
    }
}

/// The curve from `a` to `b`, bowing up (y falls), over every point of `ink`: as low as
/// that allows, and its ends lifted when no pleasing height would do.
fn fit(a: [f32; 2], b: [f32; 2], ink: &[(f32, f32)]) -> [[f32; 2]; 4] {
    let len = b[0] - a[0];
    let least = (0.45 + 0.05 * len).min(2.2);
    let most = (0.28 * len).clamp(least, 5.0);
    // Round over a pair of notes, flat-shouldered over a phrase.
    let shoulder = (0.3 - 0.003 * len).clamp(0.16, 0.3) * len;
    let curve = |h: f32, lift: f32| {
        let c = h * 4.0 / 3.0;
        [
            [a[0], a[1] - lift],
            [a[0] + shoulder, a[1] - lift - c],
            [b[0] - shoulder, b[1] - lift - c],
            [b[0], b[1] - lift],
        ]
    };
    let mut lift = 0.0;
    loop {
        let mut h = least;
        while h <= most + 1e-3 {
            let p = curve(h, lift);
            let line = polyline(&p);
            if ink
                .iter()
                .all(|&(x, y)| at(&line, x).is_none_or(|c| c <= y))
            {
                return p;
            }
            h += 0.2;
        }
        lift += 0.4;
        if lift > 12.0 {
            return curve(most, lift);
        }
    }
}

fn polyline(p: &[[f32; 2]; 4]) -> Vec<[f32; 2]> {
    const N: usize = 24;
    (0..=N)
        .map(|i| {
            let t = i as f32 / N as f32;
            let u = 1.0 - t;
            let w = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
            let on = |k: usize| (0..4).map(|j| w[j] * p[j][k]).sum::<f32>();
            [on(0), on(1)]
        })
        .collect()
}

/// The line's height at `x`.
fn at(line: &[[f32; 2]], x: f32) -> Option<f32> {
    line.windows(2)
        .find(|w| x >= w[0][0] && x <= w[1][0])
        .map(|w| {
            let d = (w[1][0] - w[0][0]).max(1e-6);
            w[0][1] + (w[1][1] - w[0][1]) * (x - w[0][0]) / d
        })
}
