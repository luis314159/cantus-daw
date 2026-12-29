//! The reed (a child of [`super`], the face of Halitus): the mouthpiece cut open, its tip to
//! the left as in the picture — the cane where it swings over one period at the dynamic that
//! sounds, the breath that enters over it, and how far in it breaks up (`aire`, with a bead to
//! drag); and in Edit the reed's opening over that period.
//!
//! The swing is the reference model's own cycle at each dynamic
//! ([`reed_cycles`](super::super::reed_cycles), from `tools/design/r51halitus`), held steady;
//! the opening is drawn wider than to scale.

use super::super::reed_cycles::CYCLES;
use super::parts::{bead, glass, put, sans, Board, Cx};
use super::read::mark;
use super::scene::chance;
use super::{Hits, Now};
use crate::i18n::t;
use crate::kit::color::{mix, with_alpha};
use crate::kit::{with_brush, Brush, Fill};
use egui::{Align2, Color32, Pos2, Rect};

/// The beak's roof and its inside, from the tip in, in the drawing's own units (150 across a
/// view): the board's points.
const ROOF: [(f32, f32); 6] = [
    (0.0, -12.0),
    (14.0, -17.0),
    (40.0, -26.0),
    (66.0, -34.0),
    (90.0, -38.0),
    (140.0, -38.0),
];
const INNER: [(f32, f32); 7] = [
    (0.0, -10.4),
    (12.0, -10.0),
    (30.0, -13.5),
    (52.0, -19.0),
    (74.0, -23.5),
    (96.0, -25.0),
    (140.0, -25.0),
];

/// A smooth curve through `pts` at `x` (their x's rise): cubic, its slopes the neighbours'.
fn smooth(pts: &[(f32, f32)], x: f32) -> f32 {
    let i = pts.partition_point(|q| q.0 <= x).clamp(1, pts.len() - 1);
    let (a, z) = (pts[i - 1], pts[i]);
    let slope = |j: usize| {
        let (l, r) = (pts[j.saturating_sub(1)], pts[(j + 1).min(pts.len() - 1)]);
        (r.1 - l.1) / (r.0 - l.0).max(1e-3)
    };
    let w = z.0 - a.0;
    let u = ((x - a.0) / w).clamp(0.0, 1.0);
    let (u2, u3) = (u * u, u * u * u);
    a.1 * (2.0 * u3 - 3.0 * u2 + 1.0)
        + slope(i - 1) * w * (u3 - 2.0 * u2 + u)
        + z.1 * (3.0 * u2 - 2.0 * u3)
        + slope(i) * w * (u3 - u2)
}

/// The cane's upper face at `a` from the tip when its tip stands open by `q`: it bends over
/// the lay.
fn face(q: f32, a: f32) -> f32 {
    let u = (1.0 - a / 62.0).clamp(0.0, 1.0);
    -9.4 + 13.0 * q * u.powf(2.2) + 8.6 * (1.0 - u * u) + 0.035 * (a - 62.0).max(0.0)
}

/// How thick the cane is there.
fn thick(a: f32) -> f32 {
    1.0 + 11.0
        * (std::f32::consts::FRAC_PI_2 * (a / 84.0).clamp(0.0, 1.0))
            .sin()
            .powf(1.7)
}

/// The middle and the half height of the breath past the tip.
fn stream(a: f32) -> (f32, f32) {
    let u = ((a - 12.0) / 78.0).clamp(0.0, 1.0);
    (-6.4 - 8.0 * u, 2.8 + 6.0 * u)
}

/// How far in the breath breaks up at `aire` dB, and back.
const FROM: f32 = 18.0;
const DEEP: f32 = 82.0;
const MOST: f32 = 12.0;
fn reach(aire: f32) -> f32 {
    FROM + DEEP * (aire / MOST).clamp(0.0, 1.0)
}

/// The reed's opening over one period, 48 places, at `dynamic`.
pub(super) fn cycle(inst: usize, dynamic: f32) -> &'static [f32; 48] {
    &CYCLES[inst.min(1)][mark(dynamic)]
}

/// The most and the least it opens over the period.
fn swing(inst: usize, dynamic: f32) -> (f32, f32) {
    let c = cycle(inst, dynamic);
    let hi = c.iter().copied().fold(f32::MIN, f32::max);
    (hi, c.iter().copied().fold(f32::MAX, f32::min))
}

/// The view's own units on the screen.
#[derive(Copy, Clone)]
pub(super) struct Cut {
    o: Pos2,
    k: f32,
}

impl Cut {
    pub fn of(c: &Cx<'_>, (x, y, w, h): Board) -> Cut {
        let k = w / 150.0;
        Cut {
            o: c.m.p(x + 34.0 * k, y + h * 0.60),
            k: k * c.m.k,
        }
    }

    fn p(&self, a: f32, v: f32) -> Pos2 {
        self.o + egui::vec2(a, v) * self.k
    }

    /// Where the bead stands for `aire`.
    pub fn bead(&self, aire: f32) -> Pos2 {
        let a = reach(aire);
        self.p(a, stream(a).0)
    }

    /// The breath's noise for a bead at the screen's `x`.
    pub fn aire(&self, x: f32) -> f32 {
        (((x - self.o.x) / self.k - FROM) / DEEP * MOST).clamp(0.0, MOST)
    }
}

/// The mouthpiece cut open in `r` (board), and its bead lit when `hot`.
pub(super) fn view(ui: &egui::Ui, c: &Cx<'_>, hits: &mut Hits, r: Board, (now, hot): (&Now, bool)) {
    let (p, k) = (c.p, c.m.k);
    let cut = Cut::of(c, r);
    with_brush(ui.painter(), |b| glass(b, c, r));
    let clip = c.m.r(r.0 + 1.0, r.1 + 1.0, r.2 - 2.0, r.3 - 2.0);
    let live = now.key.is_some();
    with_brush(&ui.painter_at(clip), |b| {
        beak(b, c, &cut);
        if live {
            let (open, shut) = swing(now.inst, now.dynamic);
            let glow = if p.light { p.trim } else { p.unit };
            const N: usize = 32;
            let at = |i: usize| 62.0 * i as f32 / (N - 1) as f32;
            let top: [Pos2; N] = std::array::from_fn(|i| cut.p(at(i), face(shut, at(i))));
            let foot: [Pos2; N] =
                std::array::from_fn(|i| cut.p(at(i), face(open, at(i)) + thick(at(i))));
            b.between(&top, &foot, with_alpha(glow, 0.28));
            cane(b, c, &cut, cycle(now.inst, now.dynamic)[8]);
            b.polyline(&top, 1.2 * k, glow);
            b.polyline(&foot, 1.2 * k, glow);
            hits.read("reed.swing", format!("{:.3}", open - shut));
        } else {
            cane(b, c, &cut, 1.0);
        }
        ligature(b, c, &cut);
        air(b, c, &cut, now.aire, live);
    });
    let at = cut.bead(now.aire);
    with_brush(ui.painter(), |b| bead(b, c, at, hot));
    hits.note("reed", c.m.r(r.0, r.1, r.2, r.3));
}

/// The beak and its table, cut through.
fn beak(b: &mut Brush, c: &Cx<'_>, cut: &Cut) {
    const N: usize = 40;
    let (p, k) = (c.p, c.m.k);
    let at = |i: usize| 140.0 * i as f32 / (N - 1) as f32;
    let roof: [Pos2; N] = std::array::from_fn(|i| cut.p(at(i), smooth(&ROOF, at(i))));
    let inner: [Pos2; N] = std::array::from_fn(|i| cut.p(at(i), smooth(&INNER, at(i))));
    let lit = mix(p.ebonite, p.white, 0.22);
    // Lit from above over its whole height, as one body.
    let (y0, y1) = (cut.p(0.0, -38.0).y, cut.p(0.0, -10.0).y);
    let shade = |q: Pos2| mix(lit, p.ebonite, ((q.y - y0) / (y1 - y0)).clamp(0.0, 1.0));
    b.grid(N, 2, |i, j| {
        let q = if j == 0 { roof[i] } else { inner[i] };
        (q, shade(q))
    });
    b.polyline(&roof, k, p.ebonite_edge);
    b.polyline(&inner, k, p.ebonite_edge);
    b.segment(roof[0], inner[0], k, p.ebonite_edge, true);
    // The table under, where the reed is held.
    let top = [(62.0, -3.0), (76.0, -7.0), (140.0, -7.0)].map(|(a, v)| cut.p(a, v));
    let foot = [(62.0, -0.8), (76.0, -0.3), (140.0, 1.9)].map(|(a, v)| cut.p(a, v));
    b.between(&top, &foot, p.ebonite);
    b.polyline(&top, k, p.ebonite_edge);
    b.polyline(&foot, k, p.ebonite_edge);
    b.segment(top[0], foot[0], k, p.ebonite_edge, true);
}

/// The reed with its tip open by `q`: cane, lit along its upper face.
fn cane(b: &mut Brush, c: &Cx<'_>, cut: &Cut, q: f32) {
    const N: usize = 48;
    let (p, k) = (c.p, c.m.k);
    let at = |i: usize| 118.0 * i as f32 / (N - 1) as f32;
    b.grid(N, 3, |i, j| {
        let a = at(i);
        let share = [0.0, 0.55, 1.0][j];
        let q = cut.p(a, face(q, a) + thick(a) * share);
        (q, [p.cane0, p.cane1, p.cane2][j])
    });
    let top: [Pos2; N] = std::array::from_fn(|i| cut.p(at(i), face(q, at(i))));
    let foot: [Pos2; N] = std::array::from_fn(|i| cut.p(at(i), face(q, at(i)) + thick(at(i))));
    b.polyline(&top, 0.9 * k, p.cane0);
    b.polyline(&foot, 0.9 * k, p.cane2);
}

/// Its two bands, round the mouthpiece and over the reed.
fn ligature(b: &mut Brush, c: &Cx<'_>, cut: &Cut) {
    let (p, k) = (c.p, c.m.k);
    for a in [84.0, 102.0] {
        let band = |v: f32, h: f32| Rect::from_min_max(cut.p(a, v), cut.p(a + 7.0, v + h));
        b.rrect(band(-39.5, 3.0), k, Fill::Solid(p.trim));
        let lit = Fill::V(mix(p.trim, p.white, 0.3), p.trim);
        b.rrect(band(-1.5, 17.0), 1.5 * k, lit);
    }
}

/// The breath: smooth lines in, broken up past the tip as far as `aire` says. At rest only
/// how far that is.
fn air(b: &mut Brush, c: &Cx<'_>, cut: &Cut, aire: f32, live: bool) {
    let (p, k) = (c.p, c.m.k);
    if live {
        for i in 0..4 {
            let u = (i as f32 + 0.5) / 4.0;
            let from = -20.0 + 26.0 * u;
            let q = [
                (-40.0, from),
                (-24.0, from * 0.92),
                (-9.0, -5.0 + (u - 0.5) * 9.0),
                (2.0, -5.4 + (u - 0.5) * 6.4),
            ];
            let line: [Pos2; 17] = std::array::from_fn(|i| {
                if i == 16 {
                    return cut.p(13.0, -6.4 + (u - 0.5) * 6.0);
                }
                let v = i as f32 / 15.0;
                let w = 1.0 - v;
                let w = [w * w * w, 3.0 * w * w * v, 3.0 * w * v * v, v * v * v];
                let x = (0..4).map(|j| w[j] * q[j].0).sum::<f32>();
                cut.p(x, (0..4).map(|j| w[j] * q[j].1).sum::<f32>())
            });
            b.polyline(&line, 1.6 * k, p.ice);
        }
    }
    if aire <= 0.0 {
        return;
    }
    const N: usize = 20;
    let end = reach(aire);
    let first = if live { 0.34 } else { 0.16 };
    b.grid(N, 2, |i, j| {
        let u = i as f32 / (N - 1) as f32;
        let a = 12.0 + (end - 12.0) * u;
        let (mid, half) = stream(a);
        let v = if j == 0 { mid - half } else { mid + half };
        (cut.p(a, v), with_alpha(p.ice, first + (0.10 - first) * u))
    });
    if !live {
        return;
    }
    for i in 0..(16.0 + 9.0 * aire) as u32 {
        let a = 14.0 + (end - 18.0) * chance(5000 + 3 * i);
        let (mid, half) = stream(a);
        let v = mid + half * (1.7 * chance(5001 + 3 * i) - 0.85);
        let r = 0.6 + 0.55 * chance(5002 + 3 * i);
        b.dot(cut.p(a, v), r * k, with_alpha(p.ice, 0.95));
    }
}

/// The reed's opening over one period of the note, in `r` (board): how wide, and for how long
/// it is shut; at rest, open and still.
pub(super) fn opening(b: &mut Brush, c: &Cx<'_>, hits: &mut Hits, r: Board, now: &Now) {
    let (m, p, k) = (c.m, c.p, c.m.k);
    let (x, y, w, h) = r;
    glass(b, c, r);
    let (x0, x1, foot, high) = (x + 12.0, x + w - 12.0, y + h - 22.0, h - 48.0);
    let left = Align2::LEFT_CENTER;
    let name = t("halitus.reed.opening");
    put(b, c, sans(12.0, p.text, false), (x0, y + 17.0), left, &name);
    b.segment(m.p(x0, foot), m.p(x1, foot), k, p.track, false);
    let shut = t("halitus.reed.closed");
    let words = sans(11.0, p.dim, false);
    let at = (x0, y + h - 7.0);
    put(b, c, words, at, left, &shut);
    let Some(key) = now.key else {
        let v = foot - high / 1.15;
        b.segment(m.p(x0, v), m.p(x1, v), 2.0 * k, p.accent, false);
        return;
    };
    let cycle = cycle(now.inst, now.dynamic);
    const N: usize = 97;
    let line: [Pos2; N] = std::array::from_fn(|i| {
        let at = i as f32 / 2.0;
        let j = at as usize;
        let u = at - j as f32;
        let v = cycle[j % 48] * (1.0 - u) + cycle[(j + 1) % 48] * u;
        m.p(
            x0 + (x1 - x0) * i as f32 / (N - 1) as f32,
            foot - high * v / 1.15,
        )
    });
    b.area(&line, m.p(0.0, foot).y, fade(p.accent));
    b.polyline(&line, 2.0 * k, p.accent);
    let ms = 1000.0 / (440.0 * 2f32.powf((f32::from(key) - 69.0) / 12.0));
    let said = format!("{}, {ms:.1} ms", t("halitus.reed.period"));
    put(b, c, words, (x1, y + h - 7.0), Align2::RIGHT_CENTER, &said);
    hits.read("reed.period", said);
}

/// The ground under a curve.
fn fade(ink: Color32) -> Color32 {
    with_alpha(ink, 0.16)
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::pos2;

    fn json(name: &str) -> serde_json::Value {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../tools/design/r51halitus")
            .join(name);
        serde_json::from_str(&std::fs::read_to_string(path).unwrap()).unwrap()
    }

    /// The table is the model's own file, number by number; and so is the picture's.
    #[test]
    fn the_tables_are_the_design_s_files() {
        let reed = json("reed_cycles.json");
        for (i, inst) in ["alto", "tenor"].iter().enumerate() {
            for (j, m) in super::super::read::MARKS.iter().enumerate() {
                let want = reed[format!("{inst}.{m}")].as_array().unwrap();
                assert_eq!(want.len(), 48);
                for (a, z) in CYCLES[i][j].iter().zip(want) {
                    assert!(
                        (f64::from(*a) - z.as_f64().unwrap()).abs() < 1e-4,
                        "{inst} {m}"
                    );
                }
            }
        }
        let all = json("places.json");
        for (i, inst) in ["alto", "tenor"].iter().enumerate() {
            let (at, want) = (super::super::super::places(i), &all[inst]);
            let near = |a: f32, z: &serde_json::Value| {
                let z = z.as_f64().unwrap();
                assert!((f64::from(a) - z).abs() < 0.01, "{inst}: {a}, {z}");
            };
            assert_eq!(want["bore"].as_array().unwrap().len(), at.bore.len());
            for (a, z) in at.bore.iter().zip(want["bore"].as_array().unwrap()) {
                (0..4).for_each(|j| near(a[j], &z[j]));
            }
            assert_eq!(want["holes"].as_object().unwrap().len(), at.holes.len());
            for (name, a) in &at.holes {
                (0..3).for_each(|j| near(a[j], &want["holes"][name][j]));
            }
            assert_eq!(want["touches"].as_object().unwrap().len(), at.touches.len());
            for (name, a) in &at.touches {
                (0..5).for_each(|j| near(a[j], &want["touches"][name][j]));
            }
            assert_eq!(want["sheet"].as_object().unwrap().len(), at.sheet.len());
            for (name, a) in &at.sheet {
                (0..6).for_each(|j| near(f32::from(a[j]), &want["sheet"][name][j]));
            }
        }
    }

    /// The reed swings wider at every dynamic, never through the beak; the breath's bead goes
    /// where `aire` says, and back.
    #[test]
    fn the_reed_swings_and_the_bead_says_the_breath() {
        for inst in [0, 1] {
            let wide = |d: usize| {
                let (a, z) = swing(inst, d as f32);
                assert!((0.0..=1.2).contains(&z) && a <= 1.2, "{inst} {d}: {a} {z}");
                a - z
            };
            for d in 1..5 {
                assert!(wide(d) >= wide(d - 1), "{inst}: {d}");
            }
            assert!(wide(4) > 1.5 * wide(0));
        }
        assert!(face(0.0, 0.0) > smooth(&INNER, 0.0));
        let cut = Cut {
            o: pos2(100.0, 50.0),
            k: 1.6,
        };
        for a in [0.0, 1.5, 6.0, 9.3, 12.0] {
            assert!((cut.aire(cut.bead(a).x) - a).abs() < 1e-3);
        }
    }
}
