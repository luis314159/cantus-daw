//! The saxophone on its stage (a child of [`super`], the face of Halitus): the curtain, the
//! instrument, and while a note sounds, that note on it — its fingering's keys pressed and
//! marked, the tube opened along the breath's way as far as the first open hole, the breath in
//! it, and its light where the sound leaves.
//!
//! From below: the curtain (mirrored on past the picture's edges, so a wider or a taller
//! window has more of it), the light's fall behind the words, the picture, the bore's dark,
//! the breath and its sparks, the light round the open holes, the keywork again (so the breath
//! runs behind the keys), the light in the bell, the marks. What a note adds is two meshes,
//! made when the note, its dynamic, the breath or the window's size changes and kept
//! otherwise: at rest, and while a note holds, nothing is reckoned again.
//!
//! The breath is computed from the note and the bore, a cone's standing wave that ends at the
//! first open hole; it is not the engine's own state.

use super::super::fingers::{Fingering, BELL, LADDER};
use super::super::{art, places};
use super::parts::Cx;
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::HalitusInk;
use crate::kit::{with_brush, Fill};
use egui::{pos2, vec2, Color32, Mesh, Pos2, Rect, Shape, TextureId, Vec2};
use std::sync::Arc;

/// Where the picture stands on the screen.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Stage {
    /// Its top left corner, on a whole pixel, and its size.
    pub o: Pos2,
    pub size: Vec2,
    /// Which instrument, and how far the mouthpiece is pushed onto its cork (points of the
    /// picture; `fine`'s, not to scale).
    pub inst: usize,
    pub push: f32,
}

/// How far the mouthpiece moves on the cork over 100 cents, points of the picture.
const PUSH: f32 = 3.0;
/// How far past the cork's end the picture stretches to follow it.
const GIVE: f32 = 9.0;

impl Stage {
    /// The picture at the foot of `d`, `k` screen points to one of its own, in the middle of
    /// what `d` has over the board's width.
    fn new(d: Rect, k: f32, ppp: f32, inst: usize, fine: f32) -> Stage {
        let whole = |v: f32| (v * ppp).round() / ppp;
        let size = vec2(whole(art::POINTS.0 * k), whole(art::POINTS.1 * k));
        let more = (d.width() - 440.0 * k).max(0.0) * 0.5;
        Stage {
            o: pos2(whole(d.left() + more), whole(d.bottom()) - size.y),
            size,
            inst,
            push: PUSH * (fine / 100.0).clamp(-1.0, 1.0),
        }
    }

    /// Screen points to one of the picture's.
    pub fn k(&self) -> f32 {
        self.size.x / art::POINTS.0
    }

    /// The picture's point (`x`, `y`) on the screen, the mouthpiece where it is pushed to.
    pub fn p(&self, x: f32, y: f32) -> Pos2 {
        let at = &places(self.inst);
        let share = ((at.cork[0] + GIVE - x) / GIVE).clamp(0.0, 1.0);
        let d = self.along() * (self.push * share);
        self.o
            + vec2(
                (x + d.x) * self.size.x / art::POINTS.0,
                (y + d.y) * self.size.y / art::POINTS.1,
            )
    }

    /// The screen's `q` in the picture's points (the mouthpiece where it rests).
    pub fn back(&self, q: Pos2) -> Pos2 {
        let v = q - self.o;
        pos2(
            v.x * art::POINTS.0 / self.size.x,
            v.y * art::POINTS.1 / self.size.y,
        )
    }

    /// The way the mouthpiece goes onto the cork.
    pub fn along(&self) -> Vec2 {
        let at = &places(self.inst);
        vec2(at.cork[0] - at.mouth[0], at.cork[1] - at.mouth[1]).normalized()
    }
}

/// Where the bore's way ends for the hole (or the bell) `first`.
pub fn end_of(inst: usize, first: &str) -> f32 {
    let at = places(inst);
    if first == BELL.0 {
        return at.bore[at.bore.len() - 1][3];
    }
    hole(inst, first).map_or(0.0, |h| h[2])
}

/// The hole under cup `name`: x, y and its way along the bore.
pub fn hole(inst: usize, name: &str) -> Option<[f32; 3]> {
    let holes = &places(inst).holes;
    holes.iter().find(|(n, _)| *n == name).map(|(_, h)| *h)
}

/// The bore at `s` along it: x, y, half its width.
pub fn bore(inst: usize, s: f32) -> [f32; 3] {
    let b = &places(inst).bore;
    let i = b.partition_point(|q| q[3] < s).clamp(1, b.len() - 1);
    let (a, z) = (b[i - 1], b[i]);
    let t = ((s - a[3]) / (z[3] - a[3]).max(1e-6)).clamp(0.0, 1.0);
    std::array::from_fn(|j| a[j] + (z[j] - a[j]) * t)
}

/// The way across the bore at `s`: a unit vector.
fn across(inst: usize, s: f32) -> Vec2 {
    let (a, z) = (bore(inst, (s - 0.8).max(0.0)), bore(inst, s + 0.8));
    let d = vec2(z[0] - a[0], z[1] - a[1]).normalized();
    vec2(-d.y, d.x)
}

/// The nearest way along the bore to `q` (the picture's points), and how far off its middle
/// that is, in halves of its width there.
pub fn nearest(inst: usize, q: Pos2) -> (f32, f32) {
    let b = &places(inst).bore;
    let mut best = (0.0, f32::MAX, 1.0);
    for w in b.windows(2) {
        let (a, d) = (
            pos2(w[0][0], w[0][1]),
            vec2(w[1][0] - w[0][0], w[1][1] - w[0][1]),
        );
        let t = ((q - a).dot(d) / d.length_sq().max(1e-6)).clamp(0.0, 1.0);
        let far = (q - (a + d * t)).length();
        if far < best.1 {
            let mid = |i: usize| w[0][i] + (w[1][i] - w[0][i]) * t;
            best = (mid(3), far, mid(2));
        }
    }
    (best.0, best.1 / best.2)
}

/// The breath's pressure down the bore, 0 … 1 for a note that leaves at `end`: a cone's
/// standing wave, one belly in the first register and two in the second. A cone's pressure
/// falls as 1/r; drawn at a quarter power of it, or the breath would be bright in the neck
/// alone.
pub struct Wave {
    apex: f32,
    long: f32,
    turns: f32,
    top: f32,
}

impl Wave {
    pub fn new(inst: usize, written: u8, end: f32) -> Wave {
        let apex = places(inst).apex;
        let long = (end + apex) * 1.06;
        let bellies = if written <= 73 { 1.0 } else { 2.0 };
        let mut w = Wave {
            apex,
            long,
            turns: bellies * std::f32::consts::PI / long,
            top: 1.0,
        };
        let most = (0..=200).map(|i| w.at(end * i as f32 / 200.0));
        w.top = most.fold(1e-6, f32::max);
        w
    }

    pub fn at(&self, s: f32) -> f32 {
        let r = s + self.apex;
        let p = (self.turns * (self.long - r)).sin().abs() / r.powf(0.25);
        (p / self.top).clamp(0.0, 1.0)
    }
}

/// How much of the breath is left at `s`: it goes out at the open hole, or fades in the
/// bell's mouth.
fn leaves(first: &str, end: f32, s: f32) -> f32 {
    if first == BELL.0 {
        ((end * 0.985 - s) / (end * 0.09)).clamp(0.0, 1.0).powf(1.3)
    } else {
        ((end + 1.6 - s) / 3.2).clamp(0.0, 1.0)
    }
}

/// The breath in one place, 0 … 1: `off` is how far from the bore's middle.
fn breath(wave: f32, dynamic: f32, off: f32, gone: f32, s: f32) -> f32 {
    let w = wave.powf(0.8);
    let half = half_of(wave, dynamic);
    let q = (0.30 + 0.70 * w) * (-(off / half).powi(2) * 1.1).exp() * (0.74 + 0.26 * dynamic);
    let start = (s / 2.2).clamp(0.0, 1.0).powf(0.6);
    (q * gone * start).clamp(0.0, 1.0) * ((0.98 - off) / 0.10).clamp(0.0, 1.0)
}

/// How wide the breath is there, in halves of the bore's width.
fn half_of(wave: f32, dynamic: f32) -> f32 {
    (0.10 + 0.56 * wave.powf(0.8)) * (0.62 + 0.38 * dynamic)
}

/// A repeatable number 0 … 1 for the `i`-th of anything.
pub(super) fn chance(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E37_79B9) ^ 0x5bd1_e995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x85eb_ca6b);
    x ^= x >> 13;
    x = x.wrapping_mul(0xc2b2_ae35);
    x ^= x >> 16;
    (x >> 8) as f32 / (1u32 << 24) as f32
}

// ---- meshes ----------------------------------------------------------------------------------

/// A disc round `c`: `rings` from the inside out, each a radius and its colour.
fn disc(m: &mut Mesh, c: Pos2, rings: &[(f32, Color32)], sides: u32) {
    let first = m.vertices.len() as u32;
    m.colored_vertex(c, rings[0].1);
    for (r, color) in rings {
        for i in 0..sides {
            let a = std::f32::consts::TAU * i as f32 / sides as f32;
            m.colored_vertex(c + *r * Vec2::angled(a), *color);
        }
    }
    stitch(m, first, rings.len() as u32, sides);
}

/// Join a middle and `rings` rings of `n` points laid after it.
fn stitch(m: &mut Mesh, first: u32, rings: u32, n: u32) {
    for i in 0..n {
        let j = (i + 1) % n;
        m.add_triangle(first, first + 1 + i, first + 1 + j);
        for r in 1..rings {
            let (a, z) = (first + 1 + (r - 1) * n, first + 1 + r * n);
            m.add_triangle(a + i, z + i, z + j);
            m.add_triangle(a + i, z + j, a + j);
        }
    }
}

/// A pill between two points: `rings` as [`disc`]'s, each a distance from the line between.
fn pill(m: &mut Mesh, (a, z): (Pos2, Pos2), rings: &[(f32, Color32)]) {
    const CAP: u32 = 9;
    let first = m.vertices.len() as u32;
    let way = z - a;
    let turn = if way.length() > 1e-3 {
        way.angle()
    } else {
        0.0
    };
    m.colored_vertex(a + way * 0.5, rings[0].1);
    for (r, color) in rings {
        for (end, from) in [
            (z, turn - std::f32::consts::FRAC_PI_2),
            (a, turn + std::f32::consts::FRAC_PI_2),
        ] {
            for i in 0..CAP {
                let q = from + std::f32::consts::PI * i as f32 / (CAP - 1) as f32;
                m.colored_vertex(end + r.max(0.0) * Vec2::angled(q), *color);
            }
        }
    }
    stitch(m, first, rings.len() as u32, 2 * CAP);
}

/// The light round an open hole, `a` at its middle.
fn halo(m: &mut Mesh, c: Pos2, r: f32, a: f32, air: Color32) {
    let rings: [(f32, Color32); 6] = std::array::from_fn(|i| {
        let d = i as f32 / 5.0;
        let light = (a * (1.0 - d).powi(2)).clamp(0.0, 1.0);
        (r * d.max(0.02), art::glow(air, light))
    });
    disc(m, c, &rings, 28);
}

/// What sounds, as the picture shows it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Sound {
    pub f: Fingering,
    /// 0 (*pp*) … 4 (*ff*).
    pub dynamic: f32,
    /// The breath's noise, dB (`aire`).
    pub aire: f32,
}

/// The bore's dark, the breath and its sparks, the light at the holes: what lies between the
/// picture and its keywork.
fn inside(st: &Stage, p: &HalitusInk, now: &Sound) -> Mesh {
    let mut m = Mesh::default();
    let (inst, first) = (st.inst, now.f.first);
    let end = end_of(inst, first);
    let dynamic = (now.dynamic / 4.0).clamp(0.0, 1.0);
    let wave = Wave::new(inst, now.f.written, end);
    // The ways down: the bore's own places, closer together where the breath goes out.
    let bell = first == BELL.0;
    let last = if bell { end * 0.985 } else { end + 1.6 };
    let near = if bell { end * 0.89 } else { end - 1.6 };
    let mut ways: Vec<f32> = places(inst).bore.iter().map(|q| q[3]).collect();
    ways.retain(|s| *s < near);
    ways.extend((0..=8).map(|i| near + (last - near) * i as f32 / 8.0));
    let strip = |m: &mut Mesh,
                 offs: &dyn Fn(f32, usize) -> f32,
                 n: usize,
                 ink: &dyn Fn(f32, f32) -> Color32| {
        let base = m.vertices.len() as u32;
        for s in &ways {
            let ([x, y, half], cross) = (bore(inst, *s), across(inst, *s));
            for i in 0..n {
                let off = offs(*s, i);
                let q = pos2(x, y) + cross * (half * off);
                m.colored_vertex(st.p(q.x, q.y), ink(*s, off.abs()));
            }
        }
        let n = n as u32;
        for j in 1..ways.len() as u32 {
            let (a, z) = (base + (j - 1) * n, base + j * n);
            for i in 1..n {
                m.add_triangle(a + i - 1, z + i - 1, z + i);
                m.add_triangle(a + i - 1, z + i, a + i);
            }
        }
    };
    let dark = |s: f32, off: f32| {
        let way = leaves(first, end, s) * (s / 1.6).clamp(0.0, 1.0).sqrt();
        with_alpha(p.bore, ((0.78 - off) / 0.14).clamp(0.0, 1.0) * way * 0.90)
    };
    strip(&mut m, &|_, i| [-0.78, -0.64, 0.64, 0.78][i], 4, &dark);
    // The breath: its samples across follow its own width, so a still place stays a thread.
    let place = |s: f32, i: usize| {
        let u = [-1.9f32, -1.25, -0.8, -0.4, 0.0, 0.4, 0.8, 1.25, 1.9][i];
        (u * half_of(wave.at(s), dynamic)).clamp(-0.98, 0.98)
    };
    let ink = |s: f32, off: f32| {
        let w = wave.at(s);
        if off >= 1.89 * half_of(w, dynamic) {
            return Color32::TRANSPARENT;
        }
        let b = breath(w, dynamic, off, leaves(first, end, s), s);
        let hot = (b * 1.9 - 0.80).clamp(0.0, 1.0);
        with_alpha(mix(p.air, p.spark, hot), b)
    };
    strip(&mut m, &place, 9, &ink);
    // Its noise: sparks along the bore, as many as the breath's level says.
    let sparks = (end * 0.34 * now.aire.max(0.0)) as u32;
    for i in 0..sparks {
        let s = 3.0 + (end - 4.0).max(0.0) * chance(3 * i);
        let ([x, y, half], cross) = (bore(inst, s), across(inst, s));
        let q = pos2(x, y) + cross * (half * (1.2 * chance(3 * i + 1) - 0.6));
        let r = (0.50 + 0.45 * chance(3 * i + 2)) * st.k();
        let soft = 0.35 * st.k();
        let c = with_alpha(p.spark, 0.85);
        disc(
            &mut m,
            st.p(q.x, q.y),
            &[(r - soft * 0.3, c), (r + soft, Color32::TRANSPARENT)],
            6,
        );
    }
    // Where it leaves: the first open hole, and less at each one open after it.
    if let (false, Some([x, y, from])) = (bell, hole(inst, first)) {
        let d = 0.55 + 0.45 * dynamic;
        halo(&mut m, st.p(x, y), 38.0 * st.k(), 1.3 * d, p.air);
        for (name, _) in LADDER.iter().filter(|(name, _)| now.f.open(name)) {
            if let Some([x, y, s]) = hole(inst, name).filter(|h| h[2] > from + 0.5) {
                let a = 0.62 * d * (-(s - from) / 20.0).exp();
                halo(&mut m, st.p(x, y), 26.0 * st.k(), a, p.air);
            }
        }
    }
    m
}

/// The marks on the keys held: a glow, a dark line that parts the mark from the brass, a white
/// ring, the colour.
fn marks(st: &Stage, p: &HalitusInk, f: &Fingering, ppp: f32) -> Mesh {
    let mut m = Mesh::default();
    let (k, soft) = (st.k(), 0.5 / ppp);
    let touch = |name: &str| {
        let t = places(st.inst).touches.iter().find(|(n, _)| *n == name);
        t.map(|(_, [x0, y0, x1, y1, r])| ((st.p(*x0, *y0), st.p(*x1, *y1)), *r))
    };
    let all: Vec<_> = f.touches().filter_map(touch).collect();
    for (ends, r) in &all {
        let glow: [(f32, Color32); 6] = std::array::from_fn(|i| {
            let out = [0.0f32, 2.0, 4.0, 6.0, 8.5, 11.0][i];
            let a = if i == 5 {
                0.0
            } else {
                (-(out / 4.5).powi(2)).exp() * 0.55
            };
            ((r + out) * k, art::glow(p.air, a))
        });
        pill(&mut m, *ends, &glow);
    }
    for (ends, r) in &all {
        let lines = [
            (1.5, with_alpha(mix(p.bore, p.black, 0.4), 0.95)),
            (0.2, p.white),
            (-1.2, p.lit),
        ];
        for (out, c) in lines {
            let r = (r + out) * k;
            pill(
                &mut m,
                *ends,
                &[(r - soft, c), (r + soft, Color32::TRANSPARENT)],
            );
        }
    }
    m
}

// ---- the stage --------------------------------------------------------------------------------

/// What the note's light was made for.
type Key = (Stage, HalitusInk, Sound, f32);

/// The meshes a note adds, kept while nothing they are made of changes.
#[derive(Debug, Default)]
pub struct Kept {
    key: Option<Key>,
    inside: Arc<Mesh>,
    marks: Arc<Mesh>,
    /// How many times they were made (tests).
    pub made: u32,
}

/// The picture whole, or with its mouthpiece pushed on or drawn off.
fn picture(st: &Stage, tex: TextureId, tint: Color32) -> Mesh {
    let mut m = Mesh::with_texture(tex);
    let cork = places(st.inst).cork[0];
    let mid = 0.5 * GIVE;
    let columns = [0.0, cork, cork + mid, cork + GIVE, art::POINTS.0];
    let columns: &[f32] = if st.push == 0.0 {
        &[0.0, art::POINTS.0]
    } else {
        &columns
    };
    for x in columns {
        for y in [0.0, art::POINTS.1] {
            m.vertices.push(egui::epaint::Vertex {
                pos: st.p(*x, y),
                uv: pos2(x / art::POINTS.0, y / art::POINTS.1),
                color: tint,
            });
        }
    }
    for i in 1..columns.len() as u32 {
        let a = 2 * (i - 1);
        m.add_triangle(a, a + 2, a + 3);
        m.add_triangle(a, a + 3, a + 1);
    }
    m
}

/// The curtain over `d`: its picture where the instrument stands, mirrored on past each edge.
fn curtain(st: &Stage, tex: TextureId, d: Rect, white: Color32) -> Mesh {
    let mut m = Mesh::with_texture(tex);
    let one = |lo: f32, hi: f32, o: f32, size: f32| {
        (
            ((lo - o) / size).floor() as i32,
            ((hi - o) / size).ceil() as i32,
        )
    };
    let (i0, i1) = one(d.left(), d.right(), st.o.x, st.size.x);
    let (j0, j1) = one(d.top(), d.bottom(), st.o.y, st.size.y);
    let turned = |n: i32| {
        if n.rem_euclid(2) == 0 {
            (0.0, 1.0)
        } else {
            (1.0, 0.0)
        }
    };
    for j in j0..j1 {
        for i in i0..i1 {
            let min = st.o + vec2(i as f32 * st.size.x, j as f32 * st.size.y);
            let ((u0, u1), (v0, v1)) = (turned(i), turned(j));
            let uv = Rect {
                min: pos2(u0, v0),
                max: pos2(u1, v1),
            };
            m.add_rect_with_uv(Rect::from_min_size(min, st.size), uv, white);
        }
    }
    m
}

/// What [`paint`] shows over the picture this frame.
pub(super) struct Shows<'a> {
    pub sound: Option<Sound>,
    /// `fine`, cents: the mouthpiece's place on the cork.
    pub fine: f32,
    pub art: &'a mut art::Art,
    pub kept: &'a mut Kept,
    /// The middle of the words' place, on the screen.
    pub words: Pos2,
}

/// The stage in its brass frame over `d` (the screen, inside the frame), the picture's points
/// `k` screen points each: where the picture stands, and whether it is there yet.
pub(super) fn paint(
    ui: &egui::Ui,
    c: &Cx<'_>,
    d: Rect,
    inst: usize,
    what: Shows<'_>,
) -> (Stage, bool) {
    let (p, k, ppp) = (c.p, c.m.k, ui.ctx().pixels_per_point());
    let st = Stage::new(d, k, ppp, inst, what.fine);
    let sound = what.sound;
    frame(ui, c, d);
    let painter = ui.painter_at(d);
    let want = art::Want::new(inst, p.light, [st.size.x * ppp, st.size.y * ppp]);
    let down = sound.iter().flat_map(|s| s.f.down());
    let shown = what.art.get(ui.ctx(), want, p.air, down);
    let Some(tex) = shown else {
        with_brush(&painter, |b| {
            b.rect(d, Fill::Solid(mix(p.black, p.bore, 0.5)))
        });
        corners(ui, c, d);
        return (st, false);
    };
    painter.add(Shape::mesh(curtain(&st, tex.curtain, d, p.white)));
    // The light falls off behind the words.
    let r = vec2(118.0, 260.0) * k;
    let deep = if p.light { 0.62 } else { 0.55 };
    let fall: [(f32, Color32); 9] = std::array::from_fn(|i| {
        let q = 1.0 - i as f32 / 8.0;
        let a = deep * q * q * (3.0 - 2.0 * q);
        (i as f32 / 8.0, with_alpha(p.black, a))
    });
    with_brush(&painter, |b| b.radial(d, what.words, r, &fall, 12));
    painter.add(Shape::mesh(picture(&st, tex.picture, p.white)));
    if let Some(now) = sound {
        let key = (st, *p, now, ppp);
        if what.kept.key != Some(key) {
            what.kept.inside = Arc::new(inside(&st, p, &now));
            what.kept.marks = Arc::new(marks(&st, p, &now.f, ppp));
            what.kept.key = Some(key);
            what.kept.made += 1;
        }
        painter.add(Shape::Mesh(what.kept.inside.clone()));
        painter.add(Shape::mesh(picture(&st, tex.works, p.white)));
        if now.f.first == BELL.0 {
            let at = tex.bell_at;
            let place = Rect::from_min_max(
                st.o + at.min.to_vec2() * st.size,
                st.o + at.max.to_vec2() * st.size,
            );
            let whole = Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0));
            let bright = with_alpha(p.white, 0.70 + 0.30 * (now.dynamic / 4.0).clamp(0.0, 1.0));
            painter.image(tex.bell, place, whole, bright);
        }
        painter.add(Shape::Mesh(what.kept.marks.clone()));
    }
    corners(ui, c, d);
    (st, true)
}

/// The frame's brass from its top to its foot.
fn brass(p: &HalitusInk) -> [(f32, Color32); 3] {
    [
        (0.0, mix(p.trim, p.white, 0.35)),
        (0.5, p.trim),
        (1.0, mix(p.trim, p.black, 0.35)),
    ]
}

/// The brass round `d`.
fn frame(ui: &egui::Ui, c: &Cx<'_>, d: Rect) {
    let k = c.m.k;
    with_brush(ui.painter(), |b| {
        b.rrect(d.expand(2.5 * k), 6.0 * k, Fill::Stops(&brass(c.p)));
    });
}

/// The frame's own corners over the picture's square ones.
fn corners(ui: &egui::Ui, c: &Cx<'_>, d: Rect) {
    const ARC: usize = 6;
    let r = 4.0 * c.m.k;
    let stops = brass(c.p);
    with_brush(ui.painter(), |b| {
        for (corner, way, ink) in [
            (d.left_top(), vec2(1.0, 1.0), stops[0].1),
            (d.right_top(), vec2(-1.0, 1.0), stops[0].1),
            (d.left_bottom(), vec2(1.0, -1.0), stops[2].1),
            (d.right_bottom(), vec2(-1.0, -1.0), stops[2].1),
        ] {
            let on = |i: usize| {
                let a = std::f32::consts::FRAC_PI_2 * i as f32 / ARC as f32;
                corner
                    + way * (r * (1.0 - a.cos())) * vec2(1.0, 0.0)
                    + way * (r * (1.0 - a.sin())) * vec2(0.0, 1.0)
            };
            for i in 0..ARC {
                b.shaded_tri([corner, on(i), on(i + 1)], [ink; 3]);
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::super::super::fingers::{self, CUPS};
    use super::*;

    /// One belly in the first register, two in the second, still at the open hole; and the
    /// breath ends there.
    #[test]
    fn the_breath_is_the_register_s_wave_and_ends_at_the_hole() {
        for inst in [0, 1] {
            for w in fingers::WRITTEN {
                let f = fingers::written(w);
                let end = end_of(inst, f.first);
                assert!(end > 20.0, "{inst} {w}: {end}");
                let wave = Wave::new(inst, w, end);
                let v: Vec<f32> = (0..=400).map(|i| wave.at(end * i as f32 / 400.0)).collect();
                let bellies = v
                    .windows(3)
                    .filter(|q| q[1] > q[0] && q[1] >= q[2] && q[1] > 0.3)
                    .count();
                // (The first register's one belly may lie at the reed itself.)
                let most = if w <= 73 { 1 } else { 2 };
                assert!(bellies <= most, "{inst} {w}: {bellies} bellies");
                let still = v.windows(3).filter(|q| q[1] < q[0] && q[1] < q[2]).count();
                assert_eq!(still, most - 1, "{inst} {w}");
                assert!(v[400] < 0.35, "{inst} {w}: {} at the hole", v[400]);
                assert_eq!(leaves(f.first, end, end + 1.61), 0.0);
                assert_eq!(leaves(f.first, end, end * 0.5), 1.0);
            }
        }
    }

    /// The nearest place on the bore to a point of it is itself.
    #[test]
    fn a_point_of_the_bore_is_found_again() {
        for inst in [0, 1] {
            for i in 0..60 {
                let s = 2.0 + i as f32 * 1.6;
                let [x, y, _] = bore(inst, s);
                let (found, off) = nearest(inst, pos2(x, y));
                assert!(
                    (found - s).abs() < 0.05 && off < 0.01,
                    "{inst} {s}: {found} {off}"
                );
            }
        }
    }

    /// Every hole and cup named by the fingerings has its place, and no two marks a fingering
    /// holds together touch.
    #[test]
    fn every_hole_and_every_mark_has_its_place() {
        for inst in [0, 1] {
            for (name, _) in LADDER {
                assert!(hole(inst, name).is_some(), "{inst} {name}");
                assert!(CUPS.contains(&name));
            }
            let mark = |n: &str| {
                let t = places(inst).touches.iter().find(|(t, _)| *t == n);
                t.unwrap_or_else(|| panic!("{inst} {n}")).1
            };
            let gap = |a: [f32; 5], b: [f32; 5]| {
                let on = |t: [f32; 5], i: usize| {
                    let u = i as f32 / 20.0;
                    vec2(t[0] + (t[2] - t[0]) * u, t[1] + (t[3] - t[1]) * u)
                };
                let all = (0..=20).flat_map(|i| (0..=20).map(move |j| (i, j)));
                let near = all.map(|(i, j)| (on(a, i) - on(b, j)).length());
                near.fold(f32::MAX, f32::min) - a[4] - b[4]
            };
            for w in fingers::WRITTEN {
                let held: Vec<_> = fingers::written(w).touches().collect();
                for (i, a) in held.iter().enumerate() {
                    assert!(2.0 * mark(a)[4] >= 7.8, "{inst} {a}: {:?}", mark(a));
                    for b in &held[i + 1..] {
                        let far = gap(mark(a), mark(b));
                        assert!(far > 0.9, "{inst} {w}: {a} and {b} are {far} apart");
                    }
                }
            }
        }
    }
}
