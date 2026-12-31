//! The desk's other fader caps (round 43, `polish`: the owner chose among four designs drawn
//! by hand and asked for them as a setting, Graphite by default): Graphite, Studio and
//! Lapis, beside [`super`]'s Console. Each is rasterised into the layer atlas like Console;
//! every colour is one the desk's palette gives ([`Pal`]) or a mix of two.

use super::{rrect_path, ts};
use crate::kit::color::{contrast, ensure_contrast, ensure_contrast_all, mix, shade, Hsl};
use crate::views::mixer::look::Pal;
use egui::Color32;
use tiny_skia::{
    FillRule, GradientStop, LinearGradient, Paint, PathBuilder, Pixmap, Point, Rect as R, Shader,
    SpreadMode, Transform,
};

/// The colours one design's cap is drawn with.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) struct DInk {
    pub rim: Color32,
    pub shade: Color32,
    pub catch: Color32,
    pub shadow: Color32,
    /// The body, top to bottom.
    pub body: [Color32; 3],
    /// Graphite's light, Studio's insert, Lapis's gold.
    pub mark: Color32,
    pub index: Color32,
}

impl DInk {
    pub fn key(&self) -> [u32; 9] {
        use crate::kit::cache::ckey;
        [
            ckey(self.rim),
            ckey(self.shade),
            ckey(self.catch),
            ckey(self.shadow),
            ckey(self.body[0]),
            ckey(self.body[1]),
            ckey(self.body[2]),
            ckey(self.mark),
            ckey(self.index),
        ]
    }
}

/// Graphite: matte graphite from the strip's edge and the metal; its index a line of light
/// in the accent, the strip's colour when it is chosen (`chosen`).
pub(super) fn graphite(p: &Pal, chosen: Option<Color32>, hot: bool) -> DInk {
    let lift = |c: Color32| if hot { mix(c, p.catch, 0.10) } else { c };
    let body = [
        lift(mix(p.edge, p.metal[1], 0.58)),
        lift(mix(p.edge, p.metal[2], 0.46)),
        lift(mix(p.edge, p.metal[2], 0.30)),
    ];
    let lit = chosen.map_or(p.accent, |h| ensure_contrast(h, body[1], 3.0));
    DInk {
        rim: p.edge,
        shade: p.edge,
        catch: p.catch,
        shadow: p.cap_shadow,
        body,
        mark: lit,
        index: mix(lit, p.catch, 0.35),
    }
}

/// Studio: a charcoal console cap, an insert in the track's colour (`hue`; the metal when it
/// has none), a white index.
pub(super) fn studio(p: &Pal, hue: Option<Color32>, chosen: bool, hot: bool) -> DInk {
    let lift = |c: Color32| if hot { mix(c, p.catch, 0.10) } else { c };
    let body = [
        lift(mix(p.edge, p.metal[1], 0.46)),
        lift(mix(p.edge, p.metal[2], 0.34)),
        lift(mix(p.edge, p.metal[2], 0.22)),
    ];
    let insert = hue.unwrap_or(p.metal[1]);
    let insert = if chosen { shade(insert, 0.06) } else { insert };
    DInk {
        rim: p.edge,
        shade: p.edge,
        catch: p.catch,
        shadow: p.cap_shadow,
        body,
        mark: insert,
        index: p.ink1,
    }
}

/// r48:desk — Studio — line (ADR 0184, the owner's board 4): Studio's charcoal, flat, lit
/// along its top; the track's colour a line across it, the whole insert when chosen.
pub(super) fn studio_line(p: &Pal, hue: Option<Color32>, hot: bool) -> DInk {
    let d = studio(p, hue, false, hot);
    // The cap's only mark, and what shows the fader's place: told from the cap whatever its
    // colour (a strip with none, on a light theme's pale cap, was white on it), and from the
    // strip the cap stands on (r51:theme: the cap itself is often close to it).
    let line = |body: [Color32; 3]| {
        let on = [body[1], p.surface];
        let mark = ensure_contrast_all(hue.unwrap_or(p.metal[0]), &on, 3.0);
        let held = on.iter().all(|c| contrast(mark, *c) >= 3.0);
        (held, DInk { body, mark, ..d })
    };
    let (held, plain) = line(d.body);
    if held {
        return plain;
    }
    // No lightness stands off both a middling cap and a middling strip: the cap itself goes
    // darker or lighter, by the least that leaves the line room (one of the two always does).
    let moved = |to: f32, by: f32| {
        d.body.map(|c| {
            let h = Hsl::of(c);
            let l = h.l + (to - h.l) * by;
            Hsl { l, ..h }.rgb()
        })
    };
    let near = if Hsl::of(d.body[1]).l < 0.5 { 0.0 } else { 1.0 };
    (1..=20)
        .flat_map(|i| [(near, i), (1.0 - near, i)])
        .map(|(to, i)| line(moved(to, i as f32 / 20.0)))
        .find_map(|(held, ink)| held.then_some(ink))
        .unwrap_or(plain)
}

/// Lapis: the theme's blue cut as a stone, gold flecks and a gold index (the solo amber);
/// a chosen strip's stone takes a little of its colour.
pub(super) fn lapis(p: &Pal, chosen: Option<Color32>, hot: bool) -> DInk {
    let stone = |t: f32| {
        let c = mix(p.accent, p.edge, t);
        let c = chosen.map_or(c, |h| mix(c, h, 0.30));
        if hot {
            mix(c, p.catch, 0.10)
        } else {
            c
        }
    };
    DInk {
        rim: p.edge,
        shade: p.edge,
        catch: p.catch,
        shadow: p.cap_shadow,
        body: [stone(0.28), stone(0.50), stone(0.70)],
        mark: p.solo,
        index: p.solo,
    }
}

fn paint_of(sh: Shader) -> Paint {
    Paint {
        shader: sh,
        anti_alias: true,
        ..Default::default()
    }
}

fn fill_rr(pix: &mut Pixmap, (x, y, w, h, r): (f32, f32, f32, f32, f32), sh: Shader) {
    if let Some(path) = rrect_path(x, y, w, h, r) {
        pix.fill_path(
            &path,
            &paint_of(sh),
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
}

fn rect(pix: &mut Pixmap, (x, y, w, h): (f32, f32, f32, f32), c: Color32, a: f32) {
    if let Some(r) = R::from_xywh(x, y, w, h) {
        let mut p = Paint::default();
        p.set_color(ts(c, a));
        pix.fill_rect(r, &p, Transform::identity(), None);
    }
}

fn poly(pix: &mut Pixmap, pts: &[(f32, f32)], c: Color32, a: f32) {
    let mut pb = PathBuilder::new();
    for (i, (x, y)) in pts.iter().enumerate() {
        if i == 0 {
            pb.move_to(*x, *y);
        } else {
            pb.line_to(*x, *y);
        }
    }
    pb.close();
    if let Some(path) = pb.finish() {
        pix.fill_path(
            &path,
            &paint_of(Shader::SolidColor(ts(c, a))),
            FillRule::Winding,
            Transform::identity(),
            None,
        );
    }
}

fn grad(p0: (f32, f32), p1: (f32, f32), stops: &[(f32, Color32, f32)]) -> Option<Shader<'static>> {
    LinearGradient::new(
        Point::from_xy(p0.0, p0.1),
        Point::from_xy(p1.0, p1.1),
        stops
            .iter()
            .map(|(t, c, a)| GradientStop::new(*t, ts(*c, *a)))
            .collect(),
        SpreadMode::Pad,
        Transform::identity(),
    )
}

/// The soft shadow and the rim every design stands on.
fn stand(pix: &mut Pixmap, (mx, my): (f32, f32), w: f32, h: f32, k: f32, r: f32, c: &DInk) {
    let drop = (1.5 * k).round();
    for (grow, a) in [(2.0 * k, 0.10), (1.0 * k, 0.16), (0.0, 0.28)] {
        fill_rr(
            pix,
            (
                mx - grow,
                my - grow + drop,
                w + 2.0 * grow,
                h + 2.0 * grow,
                r + grow,
            ),
            Shader::SolidColor(ts(c.shadow, a)),
        );
    }
}

/// Shading across a rounded body: both sides fall into shade, a light column stands left
/// of centre.
fn across(pix: &mut Pixmap, body: (f32, f32, f32, f32, f32), c: &DInk, strength: f32) {
    let (x, _, w, _, _) = body;
    if let Some(g) = grad(
        (x, 0.0),
        (x + w, 0.0),
        &[
            (0.0, c.shade, 0.40 * strength),
            (0.18, c.shade, 0.08 * strength),
            (0.34, c.catch, 0.14 * strength),
            (0.55, c.shade, 0.0),
            (0.85, c.shade, 0.16 * strength),
            (1.0, c.shade, 0.48 * strength),
        ],
    ) {
        fill_rr(pix, body, g);
    }
}

/// The index past the cap on both sides, over the groove, outlined in the rim.
#[allow(clippy::too_many_arguments)]
fn reach_index(
    pix: &mut Pixmap,
    mx: f32,
    w: f32,
    cy: f32,
    lw: f32,
    reach: f32,
    c: Color32,
    rim: Color32,
) {
    for x in [mx - reach, mx + w] {
        rect(pix, (x, cy - 1.0, reach, lw + 2.0), rim, 0.55);
    }
    rect(pix, (mx - reach, cy, w + 2.0 * reach, lw), c, 1.0);
}

/// Graphite into `pix`: its outer edge at (`mx`, `my`), `w` × `h` pixels.
pub(super) fn draw_graphite(
    pix: &mut Pixmap,
    m: (f32, f32),
    w: f32,
    h: f32,
    (k, reach): (f32, f32),
    c: &DInk,
) {
    let (mx, my) = m;
    let r = (3.0 * k).round().max(1.0);
    stand(pix, m, w, h, k, r, c);
    fill_rr(pix, (mx, my, w, h, r), Shader::SolidColor(ts(c.rim, 1.0)));
    let body = (mx + 1.0, my + 1.0, w - 2.0, h - 2.0, (r - 1.0).max(1.0));
    if let Some(g) = grad(
        (0.0, body.1),
        (0.0, body.1 + body.3),
        &[
            (0.0, c.body[0], 1.0),
            (0.45, c.body[1], 1.0),
            (1.0, c.body[2], 1.0),
        ],
    ) {
        fill_rr(pix, body, g);
    }
    across(pix, body, c, 0.85);
    // Its top edge catches the light.
    rect(
        pix,
        (body.0 + 2.0, body.1, body.2 - 4.0, 1.0),
        c.catch,
        0.38,
    );
    let cy = (my + h * 0.5).floor();
    let lw = k.round().max(1.0);
    // The glow: the light of the index spread into the graphite round it.
    for (d, a) in [(3.0 * k, 0.10), (2.0 * k, 0.17), (1.0 * k, 0.30)] {
        let d = d.round();
        rect(pix, (body.0, cy - d, body.2, lw + 2.0 * d), c.mark, a);
    }
    reach_index(pix, mx, w, cy, lw, (reach * k).round(), c.index, c.rim);
    // Over the groove, the light glows a little too.
    let rr = (reach * k).round();
    for x in [mx - rr, mx + w] {
        rect(pix, (x, cy - lw, rr, 3.0 * lw), c.mark, 0.22);
    }
}

/// Studio into `pix`.
pub(super) fn draw_studio(
    pix: &mut Pixmap,
    m: (f32, f32),
    w: f32,
    h: f32,
    (k, reach): (f32, f32),
    c: &DInk,
) {
    let (mx, my) = m;
    let r = (3.0 * k).round().max(1.0);
    stand(pix, m, w, h, k, r, c);
    fill_rr(pix, (mx, my, w, h, r), Shader::SolidColor(ts(c.rim, 1.0)));
    let body = (mx + 1.0, my + 1.0, w - 2.0, h - 2.0, (r - 1.0).max(1.0));
    if let Some(g) = grad(
        (0.0, body.1),
        (0.0, body.1 + body.3),
        &[
            (0.0, c.body[0], 1.0),
            (0.5, c.body[1], 1.0),
            (1.0, c.body[2], 1.0),
        ],
    ) {
        fill_rr(pix, body, g);
    }
    across(pix, body, c, 1.0);
    // The insert in the track's colour on the top, lit at its top edge.
    let inset = (2.5 * k).round();
    let ins = (
        body.0 + inset,
        body.1 + inset,
        body.2 - 2.0 * inset,
        (h * 0.30).round(),
        (2.0 * k).round(),
    );
    if let Some(g) = grad(
        (0.0, ins.1),
        (0.0, ins.1 + ins.3),
        &[
            (0.0, shade(c.mark, 0.14), 1.0),
            (0.5, c.mark, 1.0),
            (1.0, shade(c.mark, -0.14), 1.0),
        ],
    ) {
        fill_rr(pix, ins, g);
    }
    rect(pix, (ins.0 + 1.0, ins.1, ins.2 - 2.0, 1.0), c.catch, 0.55);
    // The white index a little under the middle, and the ribs of the grip under it.
    let cy = (my + h * 0.5 + 2.0 * k).floor();
    let lw = k.round().max(1.0);
    reach_index(pix, mx, w, cy, lw, (reach * k).round(), c.index, c.rim);
    let step = (3.0 * k).round().max(2.0);
    for i in 1..=3 {
        let y = cy + lw + step * i as f32;
        if y + 2.0 < body.1 + body.3 - 1.0 {
            rect(
                pix,
                (body.0 + inset, y, body.2 - 2.0 * inset, 1.0),
                c.shade,
                0.50,
            );
            rect(
                pix,
                (body.0 + inset, y + 1.0, body.2 - 2.0 * inset, 1.0),
                c.catch,
                0.12,
            );
        }
    }
}

/// r48:desk — Studio — line into `pix`, `chosen` with its insert.
pub(super) fn draw_studio_line(
    pix: &mut Pixmap,
    (mx, my): (f32, f32),
    w: f32,
    h: f32,
    k: f32,
    chosen: bool,
    c: &DInk,
) {
    let r = (2.0 * k).round().max(1.0);
    let px = k.round().max(1.0);
    fill_rr(
        pix,
        (mx, my, w, h, r),
        Shader::SolidColor(ts(c.body[2], 1.0)),
    );
    let (bx, by, bw, bh) = (mx + px, my + px, w - 2.0 * px, h - 2.0 * px);
    fill_rr(
        pix,
        (bx, by, bw, bh, (r - px * 0.5).max(1.0)),
        Shader::SolidColor(ts(c.body[1], 1.0)),
    );
    // The track's colour: a line, or the insert.
    let (inset, tall) = if chosen { (3.0, 6.0) } else { (2.0, 2.0) };
    let (inset, tall) = ((inset * k).round(), (tall * k).round().max(1.0));
    let y = (my + (h - tall) * 0.5).round();
    // The lit top, a pixel of the body always between it and the colour (at 150 % the insert
    // touched it, and the light is nearer to the colour than the body is).
    let top = (3.0 * k).round().min(y - by - 1.0).max(1.0);
    fill_rr(
        pix,
        (bx, by, bw, top, (r - px * 0.5).max(1.0)),
        Shader::SolidColor(ts(c.body[0], 1.0)),
    );
    let mark = (mx + inset, y, w - 2.0 * inset, tall);
    if chosen {
        fill_rr(
            pix,
            (mark.0, mark.1, mark.2, mark.3, px),
            Shader::SolidColor(ts(c.mark, 1.0)),
        );
    } else {
        rect(pix, mark, c.mark, 1.0);
    }
}

/// Lapis into `pix`: an octagon cut as a stone, its upper facets lit, flecks of gold.
pub(super) fn draw_lapis(
    pix: &mut Pixmap,
    m: (f32, f32),
    w: f32,
    h: f32,
    (k, reach): (f32, f32),
    c: &DInk,
) {
    let (mx, my) = m;
    let ch = (4.0 * k).round().max(2.0);
    let (x0, y0, x1, y1) = (mx, my, mx + w, my + h);
    let cy = (my + h * 0.5).floor();
    let outline = [
        (x0 + ch, y0),
        (x1 - ch, y0),
        (x1, y0 + ch),
        (x1, y1 - ch),
        (x1 - ch, y1),
        (x0 + ch, y1),
        (x0, y1 - ch),
        (x0, y0 + ch),
    ];
    // Its shadow and rim follow the stone's outline.
    let drop = (1.5 * k).round();
    for (grow, a) in [(2.0 * k, 0.10), (1.0 * k, 0.16), (0.0, 0.28)] {
        let pts: Vec<(f32, f32)> = outline
            .iter()
            .map(|(x, y)| {
                let (cx, cyy) = (mx + w * 0.5, my + h * 0.5);
                let gx = if *x < cx { -grow } else { grow };
                let gy = if *y < cyy { -grow } else { grow };
                (x + gx, y + gy + drop)
            })
            .collect();
        poly(pix, &pts, c.shadow, a);
    }
    poly(pix, &outline, c.rim, 1.0);
    // The facets: the table (the front face), the upper bevel and sides lit, the lower ones
    // in shade.
    let i = 1.0;
    let (ax0, ay0, ax1, ay1) = (x0 + i, y0 + i, x1 - i, y1 - i);
    let t = 2.0 * ch;
    let table = (ax0 + t * 0.5, ay0 + ch, ax1 - t * 0.5, ay1 - ch);
    poly(
        pix,
        &[
            (ax0 + ch, ay0),
            (ax1 - ch, ay0),
            (table.2, table.1),
            (table.0, table.1),
        ],
        mix(c.body[0], c.catch, 0.40),
        1.0,
    );
    poly(
        pix,
        &[
            (ax0, ay0 + ch),
            (ax0 + ch, ay0),
            (table.0, table.1),
            (table.0, cy),
            (ax0, cy),
        ],
        mix(c.body[0], c.catch, 0.20),
        1.0,
    );
    poly(
        pix,
        &[
            (ax1, ay0 + ch),
            (ax1 - ch, ay0),
            (table.2, table.1),
            (table.2, cy),
            (ax1, cy),
        ],
        c.body[1],
        1.0,
    );
    poly(
        pix,
        &[
            (ax0, cy),
            (table.0, cy),
            (table.0, table.3),
            (ax0 + ch, ay1),
            (ax0, ay1 - ch),
        ],
        mix(c.body[1], c.body[2], 0.25),
        1.0,
    );
    poly(
        pix,
        &[
            (ax1, cy),
            (table.2, cy),
            (table.2, table.3),
            (ax1 - ch, ay1),
            (ax1, ay1 - ch),
        ],
        c.body[2],
        1.0,
    );
    poly(
        pix,
        &[
            (table.0, table.3),
            (table.2, table.3),
            (ax1 - ch, ay1),
            (ax0 + ch, ay1),
        ],
        mix(c.body[2], c.shade, 0.35),
        1.0,
    );
    // The table: lit above the index, a step darker below it.
    poly(
        pix,
        &[
            (table.0, table.1),
            (table.2, table.1),
            (table.2, cy),
            (table.0, cy),
        ],
        c.body[0],
        1.0,
    );
    poly(
        pix,
        &[
            (table.0, cy),
            (table.2, cy),
            (table.2, table.3),
            (table.0, table.3),
        ],
        mix(c.body[0], c.body[1], 0.55),
        1.0,
    );
    // Pyrite: a few flecks of gold in the stone.
    let fleck = (0.6 * k).max(0.6);
    for (fx, fy) in [
        (0.32, 0.24),
        (0.64, 0.36),
        (0.42, 0.70),
        (0.70, 0.80),
        (0.26, 0.62),
    ] {
        let (x, y) = (mx + w * fx, my + h * fy);
        if let Some(path) = PathBuilder::from_circle(x, y, fleck) {
            pix.fill_path(
                &path,
                &paint_of(Shader::SolidColor(ts(mix(c.mark, c.catch, 0.30), 0.9))),
                FillRule::Winding,
                Transform::identity(),
                None,
            );
        }
    }
    // The gold index, its upper edge catching the light.
    let lw = (1.5 * k).round().max(1.0);
    reach_index(pix, mx, w, cy, lw, (reach * k).round(), c.index, c.rim);
    rect(pix, (mx, cy, w, 1.0), mix(c.mark, c.catch, 0.5), 0.8);
}

/// Metal on the desk (round 43, `polish`, the look plan: the owner named FL's silver cap one
/// of the four things to beat): a polished silver cap — the strip's brightest neutral, so a
/// level reads across the room — its upper face lit, its lower face a step down, an
/// engraved groove at the index and a second lower down; a chosen strip's colour runs in
/// the index groove.
pub(super) fn silver(p: &Pal, chosen: Option<Color32>, hot: bool) -> DInk {
    let lift = |c: Color32| if hot { mix(c, p.catch, 0.18) } else { c };
    let body = [
        lift(mix(p.catch, p.metal[0], 0.20)),
        lift(p.metal[0]),
        lift(mix(p.metal[1], p.metal[2], 0.45)),
    ];
    let rim = mix(p.edge, p.metal[2], 0.30);
    DInk {
        rim,
        shade: p.edge,
        catch: p.catch,
        shadow: p.cap_shadow,
        body,
        mark: chosen.map_or(mix(p.edge, rim, 0.35), |h| ensure_contrast(h, body[1], 3.0)),
        index: rim,
    }
}

/// Metal's silver cap into `pix`.
pub(super) fn draw_silver(
    pix: &mut Pixmap,
    m: (f32, f32),
    w: f32,
    h: f32,
    (k, _reach): (f32, f32),
    c: &DInk,
) {
    let (mx, my) = m;
    let r = (2.5 * k).round().max(1.0);
    stand(pix, m, w, h, k, r, c);
    fill_rr(pix, (mx, my, w, h, r), Shader::SolidColor(ts(c.rim, 1.0)));
    let body = (mx + 1.0, my + 1.0, w - 2.0, h - 2.0, (r - 1.0).max(1.0));
    let lw = k.round().max(1.0);
    let cy = (my + h * 0.5).floor();
    // The upper face, lit from above: near-white at its edge, the metal at the index.
    let up = (body.0, body.1, body.2, cy - body.1, body.4);
    if let Some(g) = grad(
        (0.0, up.1),
        (0.0, up.1 + up.3),
        &[
            (0.0, c.catch, 1.0),
            (0.30, c.body[0], 1.0),
            (1.0, c.body[1], 1.0),
        ],
    ) {
        fill_rr(pix, up, g);
    }
    // The lower face, turned from the light: a step down, darkening to its foot.
    let low_top = cy + lw;
    let low = (body.0, low_top, body.2, body.1 + body.3 - low_top, body.4);
    if let Some(g) = grad(
        (0.0, low.1),
        (0.0, low.1 + low.3),
        &[
            (0.0, c.body[1], 1.0),
            (0.55, c.body[2], 1.0),
            (1.0, mix(c.body[2], c.shade, 0.22), 1.0),
        ],
    ) {
        fill_rr(pix, low, g);
    }
    across(pix, body, c, 0.45);
    // The top edge's sharp light, and the foot's dark lip.
    rect(
        pix,
        (body.0 + 1.0, body.1, body.2 - 2.0, 1.0),
        c.catch,
        0.95,
    );
    rect(
        pix,
        (body.0 + 1.0, body.1 + body.3 - 1.0, body.2 - 2.0, 1.0),
        c.shade,
        0.45,
    );
    // The index: a groove cut across (its colour the chosen strip's, else the rim), its
    // lower lip catching the light; a second, finer groove two thirds down the lower face.
    let gw = (2.4 * k).round().max(1.0);
    rect(pix, (body.0, cy - gw + lw, body.2, gw), c.mark, 0.95);
    rect(
        pix,
        (body.0 + 1.0, cy + lw, body.2 - 2.0, 1.0),
        c.catch,
        0.60,
    );
    let g2 = (low_top + low.3 * 0.58).round();
    rect(pix, (body.0 + 1.0, g2, body.2 - 2.0, gw), c.shade, 0.78);
    rect(
        pix,
        (body.0 + 1.0, g2 + gw, body.2 - 2.0, 1.0),
        c.catch,
        0.40,
    );
}

/// Mirror chrome (round 43, `polish`: the owner chose it from the drawings of 2026-11-30): a
/// concave polished face that mirrors the room — near-white at its top and bottom edges,
/// the room's dark across its middle —, its index a line of the accent across the dark
/// band (the strip's colour when it is chosen).
pub(super) fn chrome(p: &Pal, chosen: Option<Color32>, hot: bool) -> DInk {
    let lift = |c: Color32| if hot { mix(c, p.catch, 0.14) } else { c };
    let mirror = mix(p.edge, p.surface, 0.22);
    let body = [
        lift(mix(p.catch, p.metal[0], 0.25)),
        lift(mirror),
        lift(mix(p.metal[0], p.catch, 0.30)),
    ];
    DInk {
        rim: mix(p.edge, p.metal[2], 0.20),
        shade: p.edge,
        catch: p.catch,
        shadow: p.cap_shadow,
        body,
        mark: chosen.map_or(p.accent, |h| ensure_contrast(h, mirror, 3.0)),
        index: p.accent,
    }
}

/// Mirror chrome into `pix`.
pub(super) fn draw_chrome(
    pix: &mut Pixmap,
    m: (f32, f32),
    w: f32,
    h: f32,
    (k, _reach): (f32, f32),
    c: &DInk,
) {
    let (mx, my) = m;
    let r = (3.0 * k).round().max(1.0);
    stand(pix, m, w, h, k, r, c);
    fill_rr(pix, (mx, my, w, h, r), Shader::SolidColor(ts(c.rim, 1.0)));
    let body = (mx + 1.0, my + 1.0, w - 2.0, h - 2.0, (r - 1.0).max(1.0));
    // The concave mirror: the light above, the room's dark through the middle, the light
    // again below as the lower lip turns up to it.
    let bright = mix(c.catch, Color32::WHITE, 0.35);
    if let Some(g) = grad(
        (0.0, body.1),
        (0.0, body.1 + body.3),
        &[
            (0.0, bright, 1.0),
            (0.14, c.body[0], 1.0),
            (0.34, mix(c.body[0], c.body[1], 0.62), 1.0),
            (0.50, c.body[1], 1.0),
            (0.66, mix(c.body[1], c.body[2], 0.50), 1.0),
            (0.86, c.body[2], 1.0),
            (1.0, mix(c.body[2], c.shade, 0.30), 1.0),
        ],
    ) {
        fill_rr(pix, body, g);
    }
    across(pix, body, c, 0.25);
    // The sharp light along the top edge, a second fainter one on the lower lip.
    rect(pix, (body.0 + 1.0, body.1, body.2 - 2.0, 1.0), bright, 0.95);
    let lip = (body.1 + body.3 * 0.84).round();
    rect(pix, (body.0 + 2.0, lip, body.2 - 4.0, 1.0), bright, 0.45);
    // The index across the dark band, lit, with a faint glow either side.
    let cy = (my + h * 0.5).floor();
    let lw = k.round().max(1.0);
    rect(pix, (body.0, cy - lw, body.2, 3.0 * lw), c.mark, 0.22);
    rect(pix, (body.0, cy, body.2, lw), c.mark, 1.0);
}
