//! The 3-D primitives every model is built from (port of `scene/prims.py`): a shaded facet,
//! a tube with real thickness, a box, an extruded outline, and the shadows they leave on
//! the floor.

use super::backend::Prim;
use super::display::{lin, Cap, Layer, List, Paint, Part};
use super::geo::{hull, ring, v, Camera, V3};
use super::light::{grain, Light};
use crate::kit::skin::scene::{ink, Mat, C3};
use egui::Pos2;

/// The level of detail: a shell's facets, a cymbal's wedges, its lathe rings and dents.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Lod {
    pub shell: usize,
    pub wedges: usize,
    pub lathe: usize,
    pub dents: usize,
    /// A hoop's facets, a shell's grain lines.
    pub hoop: usize,
    pub grain: usize,
}

pub const HIGH: Lod = Lod {
    shell: 240,
    wedges: 180,
    lathe: 64,
    dents: 90,
    hoop: 200,
    grain: 54,
};
pub const LOW: Lod = Lod {
    shell: 120,
    wedges: 96,
    lathe: 28,
    dents: 36,
    hoop: 120,
    grain: 24,
};

/// What a scene is being built with: the camera (or its mirror), the light, the list, and
/// the shadows and contacts collected for the floor.
pub struct Ctx<'a> {
    pub cam: Camera,
    pub light: Light,
    pub p: &'a mut List,
    pub shadow_polys: Vec<(Vec<V3>, f32)>,
    pub shadow_segs: Vec<(V3, V3, f32)>,
    pub contacts: Vec<(V3, f32)>,
    pub mirror: bool,
    /// The part the ops being emitted belong to.
    pub piece: Part,
    pub lod: Lod,
    /// The 3-D primitives, kept for a per-pixel backend when asked for.
    pub capture: Option<Vec<Prim>>,
    /// The kit's name painted on the bass drum's front head ([`super::head_name`]).
    pub head_name: Option<String>,
}

impl<'a> Ctx<'a> {
    pub fn new(cam: Camera, light: Light, p: &'a mut List, lod: Lod) -> Ctx<'a> {
        Ctx {
            mirror: cam.mirror,
            cam,
            light,
            p,
            shadow_polys: Vec::new(),
            shadow_segs: Vec::new(),
            contacts: Vec::new(),
            piece: Part::None,
            lod,
            capture: None,
            head_name: None,
        }
    }

    /// Keep a facet for a per-pixel backend (when one asked).
    pub fn keep_facet(&mut self, pts: &[V3], n: V3, mat: &Mat, grain: f32) {
        let part = self.piece;
        if let Some(v) = self.capture.as_mut() {
            v.push(Prim::Facet {
                pts: pts.to_vec(),
                n,
                mat: *mat,
                grain,
                part,
            });
        }
    }

    /// Toward the eye from `p`.
    pub fn view(&self, p: V3) -> V3 {
        (self.cam.eye() - p).norm()
    }

    pub fn sp(&self, p: V3) -> Pos2 {
        self.cam.p(p)
    }

    pub fn sps(&self, pts: &[V3]) -> Vec<Pos2> {
        pts.iter().map(|&q| self.cam.p(q)).collect()
    }

    /// `mat` shaded at `p` facing `n`.
    pub fn shade(&self, mat: &Mat, n: V3, p: V3) -> C3 {
        self.light.shade(mat, n, self.view(p), p, None, 1.0)
    }

    pub fn shade_g(&self, mat: &Mat, n: V3, p: V3, g: f32) -> C3 {
        self.light.shade(mat, n, self.view(p), p, None, g)
    }

    /// A flat quad or polygon of `col` (projected).
    pub fn quad(&mut self, pts: &[V3], col: C3, op: f32, seam: f32) {
        let part = self.piece;
        if let Some(v) = self.capture.as_mut() {
            v.push(Prim::Flat {
                pts: pts.to_vec(),
                col,
                alpha: op,
                part,
            });
        }
        let sp = self.sps_near(pts);
        if sp.len() >= 3 {
            self.p.poly(sp, Paint::Solid(col), op, seam);
        }
    }

    /// A polygon projected after cutting what comes nearer the eye than 20 cm (floors and
    /// walls that run past the camera).
    pub fn sps_near(&self, pts: &[V3]) -> Vec<Pos2> {
        self.sps(&self.cam.clip_near(pts, 20.0))
    }
}

/// A flat facet, shaded once at its centre (visibility is the caller's).
#[allow(clippy::too_many_arguments)]
pub fn facet(
    c: &mut Ctx,
    pts: &[V3],
    mat: &Mat,
    n: V3,
    g: f32,
    tangent: Option<V3>,
    seam: f32,
    op: f32,
) -> C3 {
    c.keep_facet(pts, n, mat, g);
    let ctr = super::geo::centre(pts);
    let col = c.light.shade(mat, n, c.view(ctr), ctr, tangent, g);
    let sp = c.sps(pts);
    c.p.poly(sp, Paint::Solid(col), op, seam);
    col
}

/// A plain facet: grain 1, no tangent, the default seam.
pub fn facet0(c: &mut Ctx, pts: &[V3], mat: &Mat, n: V3) -> C3 {
    facet(c, pts, mat, n, 1.0, None, 0.6, 1.0)
}

/// A flat face shaded once ([`facet`]) that the key's highlight cannot fill. Where the face
/// mirrors the key at every corner, one shade is a white tile, not a highlight (an upright's
/// right cheek: the 2 cm slope behind its arm, black lacquer or walnut): the face then shows
/// none of its sharp lights. [`streak_band`]'s rule, for a face too small to hold a band; any
/// other face is [`facet`]'s to the bit.
pub fn facet_flat(c: &mut Ctx, pts: &[V3], mat: &Mat, n: V3, seam: f32) {
    c.keep_facet(pts, n, mat, 1.0);
    let light = c.light;
    let filled = pts
        .iter()
        .map(|&p| light.mirrors_key(n, c.view(p), p))
        .fold(1.0, f32::min);
    let ctr = super::geo::centre(pts);
    let mut col = c.shade(mat, n, ctr);
    if filled > 0.0 {
        let mut dull = light;
        dull.no_streak = true;
        let dull = dull.shade(mat, n, c.view(ctr), ctr, None, 1.0);
        col = super::light::lerp(col, dull, filled);
    }
    let sp = c.sps(pts);
    c.p.poly(sp, Paint::Solid(col), 1.0, seam);
}

/// A tall facet (bottom edge q0–q1, top edge q2–q3) shaded along its height: the normal
/// leans a little down at the foot and up at the head (a gently rounded surface), and the
/// occlusion darkens both ends where a hoop or a rim meets it. One gradient, five stops.
#[allow(clippy::too_many_arguments)]
pub fn facet_v(
    c: &mut Ctx,
    q: &[V3; 4],
    mat: &Mat,
    n: V3,
    g: f32,
    ao: (f32, f32),
    bend: f32,
    seam: f32,
) {
    facet_v_bent(c, q, mat, n, (n, n), false, g, ao, bend, seam);
}

/// [`facet_v`] of a strip of a curved surface: its normal at the left and the right edge
/// (`ends`), so the strip lights' band runs on smoothly from one strip into the next — one
/// long highlight down a grand's bentside, not a row of bars.
#[allow(clippy::too_many_arguments)]
pub fn facet_v_bent(
    c: &mut Ctx,
    q: &[V3; 4],
    mat: &Mat,
    n: V3,
    ends: (V3, V3),
    // True: the light's band is the caller's to draw, after every strip of the surface
    // ([`lacquer_curve`]) — strips that reach into their neighbours would otherwise each
    // cover the edge of the band before them with a dark line.
    defer_band: bool,
    g: f32,
    ao: (f32, f32),
    bend: f32,
    seam: f32,
) {
    c.keep_facet(q, n, mat, g);
    let bot = (q[0] + q[1]) * 0.5;
    let top = (q[2] + q[3]) * 0.5;
    let axis = (top - bot).norm();
    let lacquer = mat.kind == crate::kit::skin::scene::MatKind::Lacquer;
    // A lacquer's streaks are drawn as a band across the face below, never lighting it
    // whole.
    let mut light = c.light;
    light.no_streak = lacquer;
    let mut cols = [(0.0, [0.0; 3]); 5];
    for (st, (f, k)) in cols.iter_mut().zip([
        (0.0, ao.0),
        (0.07, 0.92),
        (0.5, 1.0),
        (0.93, 0.95),
        (1.0, ao.1),
    ]) {
        let p = bot + (top - bot) * f;
        let nn = (n + axis * ((f - 0.5) * 2.0 * bend)).norm();
        let col = light.shade(mat, nn, c.view(p), p, None, g);
        *st = (f, [col[0] * k, col[1] * k, col[2] * k]);
    }
    let (a, b) = level(c, q, bot, top);
    let sp = c.sps(q);
    c.p.poly(sp.clone(), lin(a, b, &cols), 1.0, seam);
    if lacquer && !defer_band {
        streak_band(c, q, mat, ends, sp, ends.0 == n && ends.1 == n);
    }
}

/// From the foot of a tall facet to its head on screen, square to its foot: a gradient along
/// it is one shade all along any level of the face. (Straight from the middle of the foot to
/// the middle of the head, where the foot slants, the levels crossed the face: grey wedges at
/// the ends of a grand's fallboard, a sawtooth along the foot of its curved rim.)
fn level(c: &Ctx, q: &[V3; 4], bot: V3, top: V3) -> (Pos2, Pos2) {
    let (a, b) = (c.sp(bot), c.sp(top));
    let foot = (c.sp(q[1]) - c.sp(q[0])) + (c.sp(q[2]) - c.sp(q[3]));
    let square = egui::vec2(-foot.y, foot.x).normalized();
    let rise = (b - a).dot(square);
    // Seen along its foot it has no levels.
    if rise.abs() < 0.05 {
        return (a, b);
    }
    (a, a + square * rise)
}

/// One upright line of a curved lacquered wall: its foot, its head and the wall's normal.
#[derive(Copy, Clone, Debug)]
pub struct Rib {
    pub lo: V3,
    pub hi: V3,
    pub n: V3,
}

/// A curved wall's light, up to here as it falls and from here bending toward [`BRIGHT`],
/// which it never reaches: clipped, it had a flat top with hard sides, whiter than a grand's
/// ivories.
const KNEE: f32 = 0.3;
const BRIGHT: f32 = 0.88;
/// A light has begun above this; between two, the wall is dark below half of it, and a joint
/// there does not show.
const DARK: f32 = 0.1;

/// The lights a curved lacquered wall mirrors, `ribs` standing along it left to right as
/// seen. Each light is one shape with one gradient across it, square to the wall's upright
/// where it is brightest: drawn a strip at a time (each with its own gradient along its own
/// slanted foot) the light had a grey seam at every joint and wavy sides. Two lights part
/// only where the wall between them is dark.
pub fn lacquer_curve(c: &mut Ctx, ribs: &[Rib], mat: &Mat) {
    if mat.kind != crate::kit::skin::scene::MatKind::Lacquer || ribs.len() < 2 {
        return;
    }
    let tint = coat_tint(c, mat);
    // The light along the wall, closer together where it turns: a tall light's mirror image
    // is a degree or two wide.
    let mut at: Vec<(Rib, f32)> = Vec::new();
    for (i, w) in ribs.windows(2).enumerate() {
        let turn = w[0].n.dot(w[1].n).clamp(-1.0, 1.0).acos().to_degrees();
        let n = (turn * 4.0).ceil().clamp(4.0, 48.0) as usize;
        for j in usize::from(i > 0)..=n {
            let t = j as f32 / n as f32;
            let r = Rib {
                lo: w[0].lo.lerp(w[1].lo, t),
                hi: w[0].hi.lerp(w[1].hi, t),
                n: w[0].n.lerp(w[1].n, t).norm(),
            };
            let p = (r.lo + r.hi) * 0.5;
            let s: f32 = c.light.band(mat, r.n, c.view(p), p).iter().sum();
            let a = if s > KNEE {
                let room = BRIGHT - KNEE;
                KNEE + room * (s - KNEE) / (s - KNEE + room)
            } else {
                s
            };
            at.push((r, a));
        }
    }
    // Where one light ends and the next begins: the darkest place between two rises.
    let mut cuts = vec![0];
    let (mut low, mut rose) = (0, at[0].1 > DARK);
    for i in 1..at.len() {
        if at[i].1 < at[low].1 {
            low = i;
        }
        if at[i].1 > DARK {
            if rose && at[low].1 < DARK * 0.5 {
                cuts.push(low);
            }
            (low, rose) = (i, true);
        }
    }
    cuts.push(at.len() - 1);
    for w in cuts.windows(2) {
        lit_stretch(c, &at[w[0]..=w[1]], tint);
    }
}

/// One light of [`lacquer_curve`]: the wall's ribs with how bright each is.
fn lit_stretch(c: &mut Ctx, at: &[(Rib, f32)], tint: C3) {
    const NONE: f32 = 0.004;
    // Only as far as there is light, with the dark sample at either side.
    let Some(from) = at.iter().position(|s| s.1 > NONE) else {
        return;
    };
    let to = at.iter().rposition(|s| s.1 > NONE).unwrap_or(from);
    let at = &at[from.saturating_sub(1)..(to + 2).min(at.len())];
    let best = at.iter().fold(at[0], |a, &b| if b.1 > a.1 { b } else { a });
    if best.1 < 0.02 || at.len() < 2 {
        return;
    }
    let feet: Vec<Pos2> = at.iter().map(|s| c.sp(s.0.lo)).collect();
    let heads: Vec<Pos2> = at.iter().map(|s| c.sp(s.0.hi)).collect();
    let tall = (c.sp(best.0.hi) - c.sp(best.0.lo)).normalized();
    let mut across = egui::vec2(-tall.y, tall.x);
    let first = feet[0] + (heads[0] - feet[0]) * 0.5;
    let last = feet[feet.len() - 1] + (heads[heads.len() - 1] - feet[feet.len() - 1]) * 0.5;
    if (last - first).dot(across) < 0.0 {
        across = -across;
    }
    let len = (last - first).dot(across);
    if len < 1e-3 {
        return;
    }
    let mut so_far = 0.0f32;
    let stops: Vec<(f32, C3, f32)> = at
        .iter()
        .zip(feet.iter().zip(&heads))
        .map(|(s, (&f, &h))| {
            so_far = so_far.max(((f + (h - f) * 0.5 - first).dot(across) / len).min(1.0));
            (so_far, tint, s.1)
        })
        .collect();
    let round = feet.into_iter().chain(heads.into_iter().rev()).collect();
    let paint = super::display::lin_a(first, first + across * len, &stops);
    c.p.poly(round, paint, 1.0, 0.0);
}

/// A white light in black lacquer reads white (its warm tint over black read gold).
fn coat_tint(c: &Ctx, mat: &Mat) -> C3 {
    let e = c.light.m.env_tint;
    if super::light::maxc(mat.albedo) < 0.1 {
        let m = e[0].max(e[1]).max(e[2]).max(1e-3);
        e.map(|v| (v / m) * 0.5 + 0.5)
    } else {
        e
    }
}

/// How bright the tall lights stand at their faintest point of a flat face when it has lost
/// them as a band ([`streak_band`]).
const VEIL: f32 = 0.2;

/// The most a band covers the lacquer under it.
const FULL: f32 = 0.92;
/// A tall light the end of a flat face cuts ([`held_whole`]): its glow's brightest point, and
/// how far from that end it takes to come up, as a share of the face.
const CUT_PEAK: f32 = 0.55;
const CUT_RISE: f32 = 0.3;
/// A strip this many times longer than it is wide is an edge, not a face.
const EDGE: f32 = 30.0;

/// The tall lights seen along a flat face, `tall` from its one end to the other, with none of
/// them cut. Where a light stands past the end of a face it is at its brightest right there:
/// drawn as it is, a white plate up to a hard edge (a black grand's fallboard: its bass end
/// mirrors 57° and the light stands at 58°). A photograph of one shows a glow that comes up
/// out of the dark at the cheek, brightest a sixth to a quarter in and two thirds as bright
/// as the keys, gone by the middle. A light under full at the end is no plate: it stays.
/// Nor is a light along an edge ([`EDGE`]) one: a lid's rim is a line, and a line may shine.
fn held_whole<const N: usize>(tall: &mut [f32; N]) {
    let smooth = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        x * x * (3.0 - 2.0 * x)
    };
    // How far each end cuts a light: from full there to twice as much.
    let cut = [tall[0], tall[N - 1]].map(|e| smooth(e / FULL - 1.0));
    let most = cut[0].max(cut[1]);
    if most <= 0.0 {
        return;
    }
    let glow: [f32; N] = std::array::from_fn(|i| {
        let t = i as f32 / (N - 1) as f32;
        let up = |c: f32, from: f32| 1.0 - c * (1.0 - smooth(from / CUT_RISE));
        tall[i] * up(cut[0], t) * up(cut[1], 1.0 - t)
    });
    let peak = glow.iter().fold(1e-6f32, |a, &b| a.max(b));
    for (v, g) in tall.iter_mut().zip(glow) {
        *v = v.min(FULL) * (1.0 - most) + g / peak * CUT_PEAK * most;
    }
}

/// The strip lights' streak across a flat lacquered face (`q`: bottom edge q0–q1, top edge
/// q2–q3): sampled at the face's points from one side to the other, it lands as a crisp
/// band where the reflection lines up with a light — long along the face, sharp across —
/// as a photograph of a lacquered case shows; nothing where it does not.
///
/// `flat`: a whole face with one normal. Across a curved surface the turning normal sweeps
/// past a tall light and draws its band; on a flat face only the way to the eye turns, a few
/// degrees on a small one, so where it lines up the light fills it from end to end — not a
/// band but a white plate (an upright's bench: its end mirrors 34–36° from the back and the
/// light behind stands at 37°; a grand's camera sees that end at 58–61°, clear of it). So a
/// flat face shows the tall lights as far as they fall to nothing somewhere on it.
fn streak_band(c: &mut Ctx, q: &[V3; 4], mat: &Mat, ends: (V3, V3), sp: Vec<Pos2>, flat: bool) {
    const N: usize = 25;
    let left = (q[0] + q[3]) * 0.5;
    let right = (q[1] + q[2]) * 0.5;
    let mut seen = [[0.0; 3]; N];
    let tint = coat_tint(c, mat);
    for (i, s) in seen.iter_mut().enumerate() {
        let t = i as f32 / (N - 1) as f32;
        let p = left.lerp(right, t);
        let n = ends.0.lerp(ends.1, t).norm();
        // A tall light seen in a mirror: bright where it lines up, gone a degree or two
        // off — a crisp long band (the owner's favourite on the bentside), never a veil;
        // with the key's highlight and the soft box, at the clear coat's strength.
        *s = c.light.band(mat, n, c.view(p), p);
    }
    let least = seen.iter().map(|s| s[0]).fold(f32::MAX, f32::min);
    let tall = if flat {
        1.0 - (least / VEIL).min(1.0)
    } else {
        1.0
    };
    let mut lights: [f32; N] = std::array::from_fn(|i| seen[i][0] * tall);
    if flat && (q[3] - q[0]).len() * EDGE > (right - left).len() {
        held_whole(&mut lights);
    }
    let mut top = 0.0f32;
    let stops: [(f32, [f32; 3], f32); N] = std::array::from_fn(|i| {
        let a = (lights[i] + seen[i][1] + seen[i][2]).min(FULL);
        top = top.max(a);
        (i as f32 / (N - 1) as f32, tint, a)
    });
    if top < 0.02 {
        return;
    }
    let (a, b) = (c.sp(left), c.sp(right));
    c.p.poly(sp, super::display::lin_a(a, b, &stops), 1.0, 0.0);
}

/// How a tube is drawn beyond its ends and radius.
#[derive(Copy, Clone, Debug)]
pub struct TubeOpts {
    pub cap: Cap,
    pub shadow: bool,
    pub minw: f32,
    /// A part on its own (a stand's tube): sorted by its own middle.
    pub own: bool,
    /// Polished chrome's bands across it (a drum stand's tubes, round 40 polish): the
    /// dark room mirrored either side of the bright core, the edges dark where it turns
    /// away — what makes a tube read round, not a flat grey bar.
    pub bands: bool,
    /// r42:arcus-polish2 — below this width on screen (points) the tube is drawn in one
    /// colour, its round's mean: across a line thinner than a pixel the gradient is sampled
    /// once per pixel, bright where the line crosses a pixel's middle and dark between — a
    /// violin's strings read dotted. 0 never (the default: every other picture as it was).
    pub flat: f32,
}

/// Round caps, a shadow, sorted with its group.
pub const T: TubeOpts = TubeOpts {
    cap: Cap::Round,
    shadow: true,
    minw: 1.0,
    own: false,
    bands: false,
    flat: 0.0,
};
/// Round caps, a shadow, its own group.
pub const OWN: TubeOpts = TubeOpts { own: true, ..T };
/// Butt caps, its own group.
pub const OWN_BUTT: TubeOpts = TubeOpts {
    cap: Cap::Butt,
    own: true,
    ..T
};
/// No shadow, its own group.
pub const OWN_NS: TubeOpts = TubeOpts {
    shadow: false,
    own: true,
    ..T
};
/// No shadow, butt caps, its own group.
pub const OWN_NS_BUTT: TubeOpts = TubeOpts {
    cap: Cap::Butt,
    shadow: false,
    own: true,
    ..T
};
/// No shadow, with its group.
pub const NS: TubeOpts = TubeOpts { shadow: false, ..T };
/// No shadow, butt caps, with its group.
pub const NS_BUTT: TubeOpts = TubeOpts {
    cap: Cap::Butt,
    shadow: false,
    ..T
};

/// A tube from `a` to `b` of radius `r`: its width from the camera, its shading across it
/// from the material's response at nine normals (a gradient across the tube on screen).
pub fn tube(c: &mut Ctx, a: V3, b: V3, r: f32, mat: &Mat, o: TubeOpts) {
    if c.mirror && r < 0.5 {
        // A wire leaves no clean reflection, only stray lines (a stand's tube does: the
        // mirror is crisp near the floor now).
        return;
    }
    let part = c.piece;
    if let Some(v) = c.capture.as_mut() {
        v.push(Prim::Tube {
            a,
            b,
            r,
            mat: *mat,
            part,
        });
    }
    let cam = c.cam;
    let mid = (a + b) * 0.5;
    let dep = cam.depth(mid).max(1.0);
    let (pa, pb) = (cam.p(a), cam.p(b));
    let w = o.minw.max(2.0 * r * cam.s / dep);
    if o.own {
        c.p.at(dep, c.piece);
    }
    let d = (b - a).norm();
    let vv = c.view(mid);
    let mut s = d.cross(vv);
    if s.dot(s) < 1e-8 {
        s = if d.y.abs() < 0.9 {
            d.cross(v(0.0, 1.0, 0.0))
        } else {
            d.cross(v(1.0, 0.0, 0.0))
        };
    }
    let s = s.norm();
    let mut f = s.cross(d).norm();
    if f.dot(vv) < 0.0 {
        f = -f;
    }
    let m = cam.p(mid);
    let q = cam.p(mid + s * r);
    let (dx, dy) = (q.x - m.x, q.y - m.y);
    let l = dx.hypot(dy);
    let l = if l > 0.0 { l } else { 1.0 };
    let (px, py) = (dx / l, dy / l);
    let mut stops = [(0.0, [0.0; 3]); 9];
    for (k, st) in stops.iter_mut().enumerate() {
        let th = (-80.0 + 160.0 * k as f32 / 8.0).to_radians();
        let n = (s * th.sin() + f * th.cos()).norm();
        let col = c.light.shade(mat, n, vv, mid, None, 1.0);
        let col = if o.bands {
            // The core bright, a dark band of the room either side, a lighter rim, the
            // silhouette dark.
            let a = th.abs();
            let band = 1.0 - 0.7 * (-((a - 0.8) / 0.3).powi(2)).exp();
            let rim = 0.15 + 0.85 * th.cos().max(0.0).powf(0.6);
            let core = 1.0 + 0.3 * (-(th / 0.25).powi(2)).exp();
            let k = band * rim * core;
            [col[0] * k, col[1] * k, col[2] * k]
        } else {
            col
        };
        *st = (k as f32 / 8.0, col);
    }
    let g = if w < o.flat {
        let mean = stops.iter().fold([0.0f32; 3], |a, s| {
            [
                a[0] + s.1[0] / 9.0,
                a[1] + s.1[1] / 9.0,
                a[2] + s.1[2] / 9.0,
            ]
        });
        Paint::Solid(mean)
    } else {
        lin(
            Pos2::new(m.x - px * w / 2.0, m.y - py * w / 2.0),
            Pos2::new(m.x + px * w / 2.0, m.y + py * w / 2.0),
            &stops,
        )
    };
    c.p.line(pa, pb, w, g, o.cap, 1.0);
    if o.shadow {
        c.shadow_segs.push((a, b, r));
    }
}

/// A box from corner `o` along edges `u`, `vv`, `w`: the faces that face the eye (of
/// `faces`, when given).
pub fn boxy(c: &mut Ctx, o: V3, u: V3, vv: V3, w: V3, mat: &Mat, faces: Option<&[usize]>) {
    let corner = |a: f32, b: f32, cc: f32| o + u * a + vv * b + w * cc;
    type F = ([(f32, f32, f32); 4], u8);
    let fs: [F; 6] = [
        ([(0., 0., 0.), (1., 0., 0.), (1., 1., 0.), (0., 1., 0.)], 0),
        ([(0., 0., 1.), (1., 0., 1.), (1., 1., 1.), (0., 1., 1.)], 1),
        ([(0., 0., 0.), (1., 0., 0.), (1., 0., 1.), (0., 0., 1.)], 2),
        ([(0., 1., 0.), (1., 1., 0.), (1., 1., 1.), (0., 1., 1.)], 3),
        ([(0., 0., 0.), (0., 1., 0.), (0., 1., 1.), (0., 0., 1.)], 4),
        ([(1., 0., 0.), (1., 1., 0.), (1., 1., 1.), (1., 0., 1.)], 5),
    ];
    for (i, (q, nk)) in fs.iter().enumerate() {
        if faces.is_some_and(|f| !f.contains(&i)) {
            continue;
        }
        let n = match nk {
            0 => -w,
            1 => w,
            2 => -vv,
            3 => vv,
            4 => -u,
            _ => u,
        }
        .norm();
        let pts: [V3; 4] = std::array::from_fn(|k| corner(q[k].0, q[k].1, q[k].2));
        let ctr = super::geo::centre(&pts);
        if c.cam.facing(ctr, n) {
            // Never a flat fill.
            facet_v(c, &pts, mat, n, 1.0, (0.82, 0.92), 0.10, 0.5);
        }
    }
    let mut all = Vec::with_capacity(8);
    for a in [0.0, 1.0] {
        for b in [0.0, 1.0] {
            for cc in [0.0, 1.0] {
                all.push(corner(a, b, cc));
            }
        }
    }
    c.shadow_polys.push((all, 0.6));
}

/// The sides of an outline (x, z) between heights `y0` and `y1`, facing out (or in).
#[allow(clippy::too_many_arguments)]
pub fn extrude(
    c: &mut Ctx,
    outline: &[(f32, f32)],
    y0: f32,
    y1: f32,
    mat: &Mat,
    outward: bool,
    seed: f32,
    inset: f32,
) {
    let n = outline.len();
    for k in 0..n {
        let (x0, z0) = outline[k];
        let (x1, z1) = outline[(k + 1) % n];
        let (mut nx, mut nz) = (z1 - z0, -(x1 - x0));
        if !outward {
            nx = -nx;
            nz = -nz;
        }
        let l = nx.hypot(nz);
        let l = if l > 0.0 { l } else { 1.0 };
        let nrm = v(nx / l, 0.0, nz / l);
        let pm = v(
            (x0 + x1) / 2.0 * inset,
            (y0 + y1) / 2.0,
            (z0 + z1) / 2.0 * inset,
        );
        if !c.cam.facing(pm, nrm) {
            continue;
        }
        let q = [
            v(x0 * inset, y0, z0 * inset),
            v(x1 * inset, y0, z1 * inset),
            v(x1 * inset, y1, z1 * inset),
            v(x0 * inset, y1, z0 * inset),
        ];
        let g = grain(k as f32 * 0.12, seed, mat.figure);
        facet(c, &q, mat, nrm, g, None, 0.6, 1.0);
    }
}

/// Where the key light throws `p` on the floor.
pub fn floor_point(c: &Ctx, p: V3) -> V3 {
    let l = c.light.ldir(p);
    let k = p.y / l.y.max(0.05);
    v(p.x - l.x * k, 0.2, p.z - l.z * k)
}

/// The key's shadows on the floor (an area light's wide penumbra and its core), the
/// hardware's as thin lines, and a dark contact under every foot.
pub fn shadows(c: &mut Ctx) {
    let strength = c.light.m.shadow;
    let cam = c.cam;
    let polys = std::mem::take(&mut c.shadow_polys);
    for (pts, op) in &polys {
        let sp: Vec<Pos2> = pts.iter().map(|&p| cam.p(floor_point(c, p))).collect();
        let core: Vec<Pos2> = pts
            .iter()
            .map(|&q| cam.p(floor_point(c, v(q.x, q.y * 0.6, q.z))))
            .collect();
        c.p.on(Layer::ShadowWide);
        c.p.poly(
            hull(&sp),
            Paint::Solid(ink::SHADE),
            (op * strength * 0.55).min(0.6),
            0.0,
        );
        c.p.on(Layer::Shadow);
        c.p.poly(
            hull(&core),
            Paint::Solid(ink::SHADE),
            (op * strength * 0.7).min(0.8),
            0.0,
        );
    }
    c.p.on(Layer::Shadow);
    let segs = std::mem::take(&mut c.shadow_segs);
    for &(a, b, r) in &segs {
        let (pa, pb) = (cam.p(floor_point(c, a)), cam.p(floor_point(c, b)));
        let w = (2.0 * r * cam.s / cam.depth(a).max(1.0)).max(1.0);
        c.p.line(
            pa,
            pb,
            w,
            Paint::Solid(ink::SHADE),
            Cap::Round,
            0.55 * strength,
        );
    }
    c.p.on(Layer::Contact);
    let contacts = std::mem::take(&mut c.contacts);
    for &(p, rr) in &contacts {
        let sp: Vec<Pos2> = ring(v(p.x, 0.2, p.z), v(0.0, 1.0, 0.0), rr, 16, 0.0)
            .into_iter()
            .map(|q| cam.p(q))
            .collect();
        c.p.poly(sp, Paint::Solid(ink::SHADE), 0.8 * strength, 0.0);
    }
    c.p.on(Layer::Objects);
}
