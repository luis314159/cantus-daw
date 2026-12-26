//! Comparatio as **«La diferencia»** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces4/comparatio-A.png`, with its Paper and Night rooms): the console
//! between its walnut cheeks, the smoked faceplate with its legend and screws.
//!
//! - **Row 1**: the two loudness towers face each other across the console, the hero glass
//!   between them (`comparatio_glass.rs`): both tonal balances, the difference with the match
//!   EQ's suggestion on it, the stereo band by band; Thirds / Sixths on its head.
//! - **Row 2**: the loudness match (Match and Measured over as lamp keys, Offset and
//!   Crossfade), the big chrome selector between your mix and the reference, the match EQ
//!   (Amount, Most change, Send to Aequalis), the blind test (A, B, X, both answers, New
//!   test, the score and the chance of guessing it).
//! - **Row 3**: the reference tracks (a memory key each, the one compared lit, its name,
//!   length and loudness, Load reference…, Remove), the overview with the playhead and the
//!   loop dragged on it, the reference's playback (its own playhead, locked, loop; Ahead by,
//!   Loop start, Loop end as value fields).
//!
//! Every control is today's (Classic's) with its gestures, menu and learn; every reading
//! the unit's telemetry. The console is an object: it keeps its colours in every room (the
//! desk round it follows the theme). At rest it asks for no frame (ADR 0192).

use super::glass::{self, Side, TowerWords};
use super::{Act, State};
use crate::kit::board as part;
use crate::kit::brush::Baked;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{ComparatioPal, COMPARATIO_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::{self as ktext, Elide, Policy, Src, Text};
use crate::kit::{with_brush, Brush, Fill, State as KitState, Style};
use crate::views::fx::board::{self as bd, Map, Words};
use crate::views::fx::controls::{self, Size};
use crate::views::fx::frame;
use crate::views::fx::host::FxHost;
use cantus_core::fx::comparatio::MAX_REFERENCES;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};

/// The palette resolved for the room.
pub type Ink = crate::kit::skin::boards::ComparatioInk;

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1400.0, 900.0);

/// The room's palette: the theme as installed (the frame hands its body the skin's own
/// ground, which mixes Night only part of the way).
pub fn ink() -> Ink {
    ComparatioPal::pick(&COMPARATIO_ROOMS, &crate::kit::tokens::current())
}

// ---- words -----------------------------------------------------------------------------

/// Words in the board's sans at `size` and `weight` (the board's 500 is the regular).
pub fn sans(size: f32, color: Color32, weight: Weight) -> Words {
    Words::new(size, color).weight(weight)
}

/// Capitals `track` of the size apart.
pub fn caps(size: f32, color: Color32, track: f32, weight: Weight) -> Words {
    Words::new(size, color).weight(weight).caps(size * track)
}

/// The boards' mono at 500 (a value in a well, a reading on the glass).
pub fn mono(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_strong()
}

/// How wide `src` reads in `words`, board points.
pub fn text_w(b: &Brush, s: &Style, m: &Map, words: &Words, src: Src<'_>) -> f32 {
    use crate::kit::text::Face as TFace;
    let grow = words.size / words.role.size();
    let k = m.tk * s.t.text_scale * grow;
    let extra = (words.spacing / words.size - words.role.tracking() / words.role.size()) * 1000.0;
    let face = TFace {
        letters: words.face,
        tracking_milli: extra.round() as i16,
        mono: words.mono,
    };
    let t = Text {
        src,
        role: words.role,
        caps: words.caps,
        align: Align2::LEFT_CENTER,
        policy: Policy::Elide(Elide::End),
        color: words.color,
    };
    ktext::measure_face(b.ctx(), &t, k, face).x / m.k
}

/// `src` on the baseline `(x, y)` (board) as an SVG anchor sets it: from `x` (left), round
/// it (centre) or up to it (right). Where the letters went.
pub fn put(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    words: &Words,
    at: (f32, f32),
    align: Align2,
    src: Src<'_>,
) -> Rect {
    let w = text_w(b, s, m, words, src) + 6.0;
    let x = match align.x() {
        egui::Align::Min => at.0 - 1.0,
        egui::Align::Center => at.0,
        egui::Align::Max => at.0 + 1.0,
    };
    words.put(b, s, m, (x, at.1), w, align, src)
}

// ---- painters --------------------------------------------------------------------------

/// The board point under the screen point `q`.
pub fn board_of(m: &Map, q: Pos2) -> (f32, f32) {
    let o = m.p(0.0, 0.0);
    ((q.x - o.x) / m.k, (q.y - o.y) / m.k)
}

/// The colour of `stops` at `t` (0 … 1).
fn stop_at(stops: &[(f32, Color32)], t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let mut out = stops[0].1;
    for w in stops.windows(2) {
        let ((t0, c0), (t1, c1)) = (w[0], w[1]);
        if t >= t0 && t <= t1 {
            return c0.lerp_to_gamma(c1, (t - t0) / (t1 - t0).max(1e-4));
        }
        if t > t1 {
            out = c1;
        }
    }
    out
}

/// A disc round `c`, radius `r`, filled as an SVG radial on its box is (its spot at `(fx,
/// fy)` of the box, its radius `reach` of the box — SVG's default 0.5): rings of shaded
/// triangles out from the spot, so the highlight is where the board has it, over a
/// feathered disc of the rim's colour (a clean edge). `at(t)`: the colour `t` of the
/// gradient's radius from the spot.
pub fn radial_disc(
    b: &mut Brush,
    c: Pos2,
    r: f32,
    (fx, fy, reach): (f32, f32, f32),
    at: impl Fn(f32) -> Color32,
) {
    const N: usize = 40;
    const RINGS: [f32; 4] = [0.0, 0.3, 0.65, 1.0];
    let spot = c + vec2((fx - 0.5) * 2.0 * r, (fy - 0.5) * 2.0 * r);
    let span = (reach * 2.0 * r).max(1e-3);
    let col = |q: Pos2| at(q.distance(spot) / span);
    let px = b.px();
    let rim = |i: usize| {
        part::at(
            c,
            r - 0.25 * px,
            std::f32::consts::TAU * i as f32 / N as f32,
        )
    };
    b.circle(c, r, Fill::Solid(col(part::at(c, r, 1.0))));
    for ring in RINGS.windows(2) {
        let (u0, u1) = (ring[0], ring[1]);
        for i in 0..N {
            let (e0, e1) = (rim(i), rim(i + 1));
            let a0 = spot + (e0 - spot) * u0;
            let a1 = spot + (e1 - spot) * u0;
            let z0 = spot + (e0 - spot) * u1;
            let z1 = spot + (e1 - spot) * u1;
            b.shaded_tri([a0, z0, z1], [col(a0), col(z0), col(z1)]);
            if u0 > 0.0 {
                b.shaded_tri([a0, z1, a1], [col(a0), col(z1), col(a1)]);
            }
        }
    }
}

/// A jewel lamp at board `(cx, cy)`: its chrome rim, the lens lit by `lit` (0 … 1) in `hue`
/// with its glow, dark otherwise.
pub fn jewel(
    b: &mut Brush,
    m: &Map,
    p: &Ink,
    (cx, cy): (f32, f32),
    r: f32,
    hue: Color32,
    lit: f32,
) {
    let k = m.k;
    let c = m.p(cx, cy);
    let lit = lit.clamp(0.0, 1.0);
    let rr = r * k;
    b.circle(c, rr + 2.5 * k, Fill::V(p.chrome_l, p.chrome_d));
    let dark = [
        (0.0, mix(hue, p.black, 0.55)),
        (1.0, mix(hue, p.black, 0.8)),
    ];
    let on = [(0.0, p.white), (0.4, hue), (1.0, mix(hue, p.black, 0.4))];
    if lit > 0.02 {
        let reach = rr * 2.6;
        b.radial(
            Rect::from_center_size(c, egui::Vec2::splat(reach * 2.0 + 2.0)),
            c,
            egui::Vec2::splat(reach),
            &[
                (0.0, with_alpha(hue, 0.45 * lit)),
                (1.0, with_alpha(hue, 0.0)),
            ],
            12,
        );
    }
    radial_disc(b, c, rr, (0.4, 0.35, 0.5), |t| {
        stop_at(&dark, t).lerp_to_gamma(stop_at(&on, t), lit)
    });
}

/// A screw head at board `(x, y)`: the board's domed disc and its slot at 30°.
fn screw(b: &mut Brush, m: &Map, p: &Ink, (x, y): (f32, f32)) {
    let k = m.k;
    let c = m.p(x, y);
    let r = 4.4 * k;
    let (hi, lo) = (mix(p.screw, p.white, 0.5), mix(p.screw, p.black, 0.45));
    radial_disc(b, c, r, (0.35, 0.3, 0.5), |t| hi.lerp_to_gamma(lo, t));
    let a = 30f32.to_radians();
    let d = vec2(a.cos(), a.sin()) * r * 0.7;
    b.segment(c - d, c + d, 1.1 * k, mix(p.screw, p.black, 0.6), false);
}

/// A tile of the faceplate's specks: a speck texture laid once per size (a cached layer),
/// tiled over `r` at `alpha`.
fn specks(b: &mut Brush, m: &Map, p: &Ink, r: Rect) {
    let tile = 120.0 * m.k;
    let ppp = b.ppp();
    let px = (tile * ppp).round().max(8.0) as usize;
    let (grain, shade) = (p.grain, p.black);
    let key = crate::kit::cache::key(("comparatio-specks", crate::kit::cache::ckey(grain), px));
    let uv = b.layer(key, px, px, |pix| {
        let [rr, gg, bb, _] = grain.to_array();
        let [kr, kg, kb, _] = shade.to_array();
        let mut seed = 11u32;
        let mut rnd = || {
            seed ^= seed << 13;
            seed ^= seed >> 17;
            seed ^= seed << 5;
            (seed & 0xFFFF) as f32 / 65_535.0
        };
        let scale = px as f32 / 120.0;
        for _ in 0..700 {
            let (x, y) = (rnd() * px as f32, rnd() * px as f32);
            let rad = (0.25 + 0.45 * rnd()) * scale;
            // Six in ten in the grain's ink, four in ten shade; each 0.15 … 0.22 strong (the
            // board's `grain`, the tile laid at 0.22).
            let (r0, g0, b0) = if rnd() < 0.6 {
                (rr, gg, bb)
            } else {
                (kr, kg, kb)
            };
            let a = 0.68 + 0.32 * rnd();
            let paint = tiny_skia::Paint {
                shader: tiny_skia::Shader::SolidColor(tiny_skia::Color::from_rgba8(
                    r0,
                    g0,
                    b0,
                    (a * 255.0) as u8,
                )),
                anti_alias: true,
                ..Default::default()
            };
            if let Some(path) = tiny_skia::PathBuilder::from_circle(x, y, rad.max(0.3)) {
                pix.fill_path(
                    &path,
                    &paint,
                    tiny_skia::FillRule::Winding,
                    tiny_skia::Transform::identity(),
                    None,
                );
            }
        }
    });
    let Some(uv) = uv else {
        return;
    };
    let side = px as f32 / ppp;
    let mut y = r.top();
    while y < r.bottom() {
        let mut x = r.left();
        let h = side.min(r.bottom() - y);
        while x < r.right() {
            let w = side.min(r.right() - x);
            let sub =
                Rect::from_min_size(uv.min, vec2(uv.width() * w / side, uv.height() * h / side));
            b.layer_quad(Rect::from_min_size(pos2(x, y), vec2(w, h)), sub, 0.22);
            x += side;
        }
        y += side;
    }
}

/// A convex rounded rect at screen `r` filled across by `at(t)` (0 at its left edge, 1 at
/// its right): a fan of shaded triangles over a feathered edge in `edge`.
fn hfan(b: &mut Brush, r: Rect, rad: f32, edge: Color32, at: impl Fn(f32) -> Color32) {
    b.rrect(r, rad, Fill::Solid(edge));
    let r = r.shrink(0.5);
    let c = r.center();
    let col = |q: Pos2| at(((q.x - r.left()) / r.width().max(1.0)).clamp(0.0, 1.0));
    let mut ring: Vec<Pos2> = Vec::with_capacity(48);
    let corners = [
        (pos2(r.right() - rad, r.bottom() - rad), 0.0f32),
        (pos2(r.left() + rad, r.bottom() - rad), 90.0),
        (pos2(r.left() + rad, r.top() + rad), 180.0),
        (pos2(r.right() - rad, r.top() + rad), 270.0),
    ];
    for (cc, a0) in corners {
        for i in 0..=8 {
            let a = (a0 + 90.0 * i as f32 / 8.0).to_radians();
            ring.push(part::at(cc, rad, a));
        }
    }
    let cc = col(c);
    for i in 0..ring.len() {
        let (a, z) = (ring[i], ring[(i + 1) % ring.len()]);
        b.shaded_tri([c, a, z], [cc, col(a), col(z)]);
    }
}

/// The desk (the theme's), the console's shadow, the faceplate with its specks and light,
/// the walnut cheeks with their grain, the four screws: what changes only with the window
/// and the room.
fn console(b: &mut Brush, m: &Map, p: &Ink, body: Rect) {
    let k = m.k;
    b.rect(b.snap_rect(body), Fill::V(p.desk2, p.desk));
    let (x0, x1, y0, y1) = (14.0, 1386.0, 40.0, 868.0);
    b.rrect(
        m.r(x0 + 2.0, y0 + 4.0, x1 - x0 - 4.0, y1 - y0),
        10.0 * k,
        Fill::Solid(with_alpha(p.black, if p.light { 0.22 } else { 0.45 })),
    );
    let plate = m.r(x0 + 26.0, y0 + 4.0, x1 - x0 - 52.0, y1 - y0 - 8.0);
    b.rrect(plate, 4.0 * k, Fill::Solid(p.face));
    specks(b, m, p, plate);
    // SVG mixes a gradient's stops unpremultiplied: from clear white at the middle to 18 %
    // black the grey between them lightens the plate a little before it darkens it.
    let grey = |u: f32| with_alpha(mix(p.white, p.black, u), 0.18 * u);
    let light = [
        (0.0, with_alpha(p.white, 0.05)),
        (0.5, with_alpha(p.white, 0.0)),
        (0.6, grey(0.2)),
        (0.7, grey(0.4)),
        (0.8, grey(0.6)),
        (0.9, grey(0.8)),
        (1.0, grey(1.0)),
    ];
    b.rrect(plate, 4.0 * k, Fill::Stops(&light));
    b.hline(
        m.p(x0 + 30.0, 0.0).x,
        m.p(x1 - 30.0, 0.0).x,
        m.p(0.0, y0 + 5.0).y,
        1.2 * k,
        with_alpha(p.top, 0.8),
    );
    for cx in [x0, x1 - 30.0] {
        let r = m.r(cx, y0, 30.0, y1 - y0);
        let (l, c, d) = (p.cheek_l, p.cheek, p.cheek_d);
        hfan(b, r, 9.0 * k, d, |t| {
            if t < 0.45 {
                l.lerp_to_gamma(c, t / 0.45)
            } else {
                c.lerp_to_gamma(d, (t - 0.45) / 0.55)
            }
        });
        for i in 0..9 {
            let yy = y0 + 30.0 + i as f32 * 92.0;
            let (a, b1, c1, z) = (
                (cx + 6.0, yy),
                (cx + 14.0, yy + 30.0),
                (cx + 20.0, yy + 50.0),
                (cx + 24.0, yy + 84.0),
            );
            let pts: Vec<Pos2> = (0..=12)
                .map(|j| {
                    let t = j as f32 / 12.0;
                    let u = 1.0 - t;
                    let bx = u * u * u * a.0
                        + 3.0 * u * u * t * b1.0
                        + 3.0 * u * t * t * c1.0
                        + t * t * t * z.0;
                    let by = u * u * u * a.1
                        + 3.0 * u * u * t * b1.1
                        + 3.0 * u * t * t * c1.1
                        + t * t * t * z.1;
                    m.p(bx, by)
                })
                .collect();
            b.polyline(&pts, k, with_alpha(p.cheek_g, 0.55));
        }
        b.rrect_stroke(
            m.r(cx + 2.0, y0 + 2.0, 26.0, y1 - y0 - 4.0),
            8.0 * k,
            0.8 * k,
            with_alpha(l, 0.5),
        );
    }
    for sx in [x0 + 40.0, x1 - 40.0] {
        for sy in [y0 + 16.0, y1 - 14.0] {
            screw(b, m, p, (sx, sy));
        }
    }
}

/// A recessed section of the faceplate at board `(x, y, w, h)`, its name printed in the
/// legend.
fn section(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &Ink,
    (x, y, w, h): (f32, f32, f32, f32),
    title: &str,
) {
    let k = m.k;
    b.rrect(
        m.r(x, y, w, h),
        6.0 * k,
        Fill::V(mix(p.panel, p.black, 0.25), mix(p.panel, p.face, 0.35)),
    );
    b.rrect_stroke(
        m.r(x + 0.5, y + 0.5, w - 1.0, h - 1.0),
        6.0 * k,
        0.9 * k,
        with_alpha(p.edge, 0.55),
    );
    put(
        b,
        s,
        m,
        &caps(12.0, p.print, 0.14, Weight::SemiBold),
        (x + 14.0, y + 20.0),
        Align2::LEFT_CENTER,
        Src::Key(title),
    );
}

/// A label printed on the faceplate in wide capitals at its baseline `(x, y)`.
fn label(b: &mut Brush, s: &Style, m: &Map, p: &Ink, at: (f32, f32), align: Align2, key: &str) {
    put(
        b,
        s,
        m,
        &caps(11.0, p.print, 0.12, Weight::SemiBold),
        at,
        align,
        Src::Key(key),
    );
}

/// A lamp key (`SwitchShape::Lamp` on the console) at board `r`: a keycap with its lamp at
/// the left; lit, the lamp in `hue` with its glow and the word in the lit ink.
#[allow(clippy::too_many_arguments)]
fn lamp_key(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &Ink,
    (x, y, w, h): (f32, f32, f32, f32),
    word: Src<'_>,
    on: bool,
    hue: Color32,
    size: f32,
    st: KitState,
) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 1.5, w, h),
        4.0 * k,
        Fill::Solid(with_alpha(p.black, 0.5)),
    );
    let lift = if st.hovered && !st.disabled {
        0.06
    } else {
        0.0
    };
    let r = m.r(x, y, w, h);
    b.rrect(
        r,
        4.0 * k,
        Fill::V(
            mix(p.key_top, p.white, lift),
            mix(p.key_body, p.white, lift * 0.5),
        ),
    );
    b.rrect_stroke(r, 4.0 * k, 0.8 * k, p.engrave);
    b.hline(
        m.p(x + 4.0, 0.0).x,
        m.p(x + w - 4.0, 0.0).x,
        m.p(0.0, y + 1.0).y,
        0.8 * k,
        with_alpha(p.white, 0.14),
    );
    let (lx, ly) = (x + 12.0, y + h * 0.5);
    let c = m.p(lx, ly);
    if on {
        let reach = 7.0 * k;
        b.radial(
            Rect::from_center_size(c, egui::Vec2::splat(reach * 2.0 + 2.0)),
            c,
            egui::Vec2::splat(reach),
            &[(0.0, with_alpha(hue, 0.5)), (1.0, with_alpha(hue, 0.0))],
            12,
        );
        let rr = 3.6 * k;
        let stops = [(0.0, p.white), (0.5, hue), (1.0, mix(hue, p.black, 0.3))];
        radial_disc(b, c, rr, (0.4, 0.35, 0.5), |t| stop_at(&stops, t));
    } else {
        b.circle(c, 3.6 * k, Fill::Solid(p.lamp_off));
        b.circle_stroke(c, 3.6 * k, 0.6 * k, p.black);
    }
    let ink = if on { p.lit_ink } else { p.key_ink };
    let ink = if st.disabled {
        with_alpha(ink, 0.45)
    } else {
        ink
    };
    let weight = if on {
        Weight::SemiBold
    } else {
        Weight::Regular
    };
    sans(size, ink, weight).put(
        b,
        s,
        m,
        (x + 22.0 + (w - 22.0) * 0.5, y + h * 0.5 + size * 0.36),
        w - 23.0,
        Align2::CENTER_CENTER,
        word,
    );
    if st.focused {
        crate::kit::focus_ring(b, r, 4.0 * k, s);
    }
}

/// A plain keycap at board `r` with its word centred (the blind test's answers).
fn plain_key(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &Ink,
    (x, y, w, h): (f32, f32, f32, f32),
    key: &str,
    st: KitState,
) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 1.5, w, h),
        4.0 * k,
        Fill::Solid(with_alpha(p.black, 0.5)),
    );
    let lift = if st.hovered { 0.06 } else { 0.0 };
    let r = m.r(x, y, w, h);
    b.rrect(
        r,
        4.0 * k,
        Fill::V(
            mix(p.key_top, p.white, lift),
            mix(p.key_body, p.white, lift * 0.5),
        ),
    );
    b.rrect_stroke(r, 4.0 * k, 0.8 * k, p.engrave);
    sans(11.5, p.key_ink, Weight::Regular).put(
        b,
        s,
        m,
        (x + w * 0.5, y + h * 0.5 + 11.5 * 0.36),
        w - 6.0,
        Align2::CENTER_CENTER,
        Src::Key(key),
    );
    if st.focused {
        crate::kit::focus_ring(b, r, 4.0 * k, s);
    }
}

/// A skirted knob (`KnobShape::Skirted`) at screen `c`, radius `r` (board): eleven printed
/// marks round it, the value's arc away from the default, the kit's notch at a default that
/// is not an end, a black fluted skirt with a lit chamfer, a dark cap, a white line.
#[allow(clippy::too_many_arguments)]
fn skirted(b: &mut Brush, m: &Map, p: &Ink, c: Pos2, r: f32, v: f32, d: f32, hot: bool) {
    let k = m.k;
    let rr = r * k;
    for i in 0..11 {
        let a = part::ang(i as f32 / 10.0);
        let end = i == 0 || i == 10;
        b.segment(
            part::at(c, rr + 5.0 * k, a),
            part::at(c, rr + if end { 10.0 } else { 8.0 } * k, a),
            if end { 1.2 } else { 0.9 } * k,
            with_alpha(p.print, 0.85),
            false,
        );
    }
    if (v - d).abs() > 1e-3 {
        b.arc(
            c,
            rr + 2.6 * k,
            part::ang(v.min(d)),
            part::ang(v.max(d)),
            2.4 * k,
            p.lamp_hot,
            true,
        );
    }
    if d > 0.01 && d < 0.99 {
        let a = part::ang(d);
        b.segment(
            part::at(c, rr + 4.5 * k, a),
            part::at(c, rr + 11.0 * k, a),
            2.0 * k,
            p.white,
            false,
        );
    }
    part::round_shadow(b, c, rr, 1.5 * k, p.black, 0.6);
    b.circle(c, rr, Fill::V(p.knob0, p.knob1));
    let chamfer = mix(p.edge, p.white, 0.15);
    b.circle_stroke(
        c,
        rr - 0.7 * k,
        1.4 * k,
        if hot {
            mix(chamfer, p.lamp_hot, 0.5)
        } else {
            chamfer
        },
    );
    let n = (r * 1.4) as usize;
    for i in 0..n {
        let a = std::f32::consts::TAU * i as f32 / n as f32;
        b.segment(
            part::at(c, rr * 0.74, a),
            part::at(c, rr - 1.2 * k, a),
            0.8 * k,
            with_alpha(p.flute, 0.8),
            false,
        );
    }
    let cr = rr * 0.66;
    let stops = [(0.0, p.cap0), (1.0, p.cap1)];
    radial_disc(b, c, cr, (0.4, 0.3, 0.8), |t| stop_at(&stops, t));
    b.circle_stroke(c, cr, 0.6 * k, with_alpha(p.white, 0.18));
    let a = part::ang(v);
    b.segment(
        part::at(c, rr * 0.2, a),
        part::at(c, rr - 2.0 * k, a),
        (r * 0.08).max(2.0) * k,
        p.ptr,
        false,
    );
}

/// A value in its well at screen `r`: the number in the mono at `size`, its unit at 11 in
/// the dim ink, 4 points after it, the two centred.
#[allow(clippy::too_many_arguments)]
fn well_value(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &Ink,
    r: Rect,
    text: &str,
    size: f32,
    st: KitState,
) {
    let k = m.k;
    part::well(
        b,
        r,
        3.0 * k,
        p.glass_f,
        with_alpha(p.black, 0.6),
        p.white,
        k,
    );
    if st.hovered || st.active {
        b.rrect_stroke(r, 3.0 * k, k, with_alpha(p.lamp_hot, 0.5));
    }
    let (num, unit) = bd::split(text);
    let nw = mono(size, p.s_ink);
    let uw = sans(11.0, p.s_dim, Weight::Regular);
    let a = text_w(b, s, m, &nw, Src::Str(num));
    let z = if unit.is_empty() {
        0.0
    } else {
        4.0 + text_w(b, s, m, &uw, Src::Str(unit))
    };
    let (cx, cy) = board_of(m, r.center());
    let base = cy + 4.6;
    let x0 = cx - (a + z) * 0.5;
    put(b, s, m, &nw, (x0, base), Align2::LEFT_CENTER, Src::Str(num));
    if !unit.is_empty() {
        put(
            b,
            s,
            m,
            &uw,
            (x0 + a + 4.0, base),
            Align2::LEFT_CENTER,
            Src::Str(unit),
        );
    }
    if st.focused {
        crate::kit::focus_ring(b, r, 3.0 * k, s);
    }
}

/// A reference's memory key at board `r`: its number, lit in the reference's blue when it
/// is the one compared.
#[allow(clippy::too_many_arguments)]
fn memory_key(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &Ink,
    (x, y, w, h): (f32, f32, f32, f32),
    n: &str,
    on: bool,
    st: KitState,
) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 1.5, w, h),
        3.0 * k,
        Fill::Solid(with_alpha(p.black, 0.5)),
    );
    let r = m.r(x, y, w, h);
    let lift = if st.hovered { 0.06 } else { 0.0 };
    b.rrect(
        r,
        3.0 * k,
        Fill::V(
            mix(p.key_top, p.white, lift),
            mix(p.key_body, p.white, lift * 0.5),
        ),
    );
    if on {
        b.rrect_stroke(r, 3.0 * k, 1.4 * k, p.refc);
    } else {
        b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.engrave);
    }
    put(
        b,
        s,
        m,
        &mono(13.0, if on { p.refc } else { p.key_ink }),
        (x + w * 0.5, y + h * 0.5 + 4.6),
        Align2::CENTER_CENTER,
        Src::Str(n),
    );
    if st.focused {
        crate::kit::focus_ring(b, r, 3.0 * k, s);
    }
}

/// A blind-test key (A, B or X) at board `(x, y)`, 52 × 50: lit in its `hue` when heard,
/// its lamp strip, its letter, its caption under it.
#[allow(clippy::too_many_arguments)]
fn blind_key(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &Ink,
    (x, y): (f32, f32),
    letter: &str,
    caption: &str,
    hue: Color32,
    on: bool,
    st: KitState,
) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 2.0, 52.0, 50.0),
        5.0 * k,
        Fill::Solid(with_alpha(p.black, 0.5)),
    );
    let r = m.r(x, y, 52.0, 50.0);
    let lift = if st.hovered { 0.06 } else { 0.0 };
    let (top, foot) = if on {
        (mix(p.key_top, hue, 0.30), mix(p.key_body, hue, 0.22))
    } else {
        (p.key_top, p.key_body)
    };
    b.rrect(
        r,
        5.0 * k,
        Fill::V(mix(top, p.white, lift), mix(foot, p.white, lift * 0.5)),
    );
    b.rrect_stroke(
        r,
        5.0 * k,
        1.4 * k,
        if on { hue } else { mix(hue, p.black, 0.35) },
    );
    b.rrect(
        m.r(x + 6.0, y + 4.0, 40.0, 4.0),
        2.0 * k,
        Fill::Solid(if on { hue } else { mix(hue, p.key_body, 0.55) }),
    );
    put(
        b,
        s,
        m,
        &sans(20.0, p.key_ink, Weight::SemiBold),
        (x + 26.0, y + 38.0),
        Align2::CENTER_CENTER,
        Src::Str(letter),
    );
    put(
        b,
        s,
        m,
        &sans(11.0, p.print, Weight::Regular),
        (x + 26.0, y + 66.0),
        Align2::CENTER_CENTER,
        Src::Key(caption),
    );
    if st.focused {
        crate::kit::focus_ring(b, r, 5.0 * k, s);
    }
}

/// The selector's angle for what is heard (radians, screen): your mix at 240°, the
/// reference at 300°, upright when hidden.
fn selector_angle(heard: super::picture::Heard, fade: f32) -> f32 {
    use super::picture::Heard;
    let (a, z) = (240f32.to_radians(), 300f32.to_radians());
    match heard {
        Heard::Mix => a,
        Heard::Reference => z,
        Heard::Fading => a + (z - a) * fade.clamp(0.0, 1.0),
        Heard::Hidden => 270f32.to_radians(),
    }
}

/// The big chrome selector at board `(cx, cy)`, radius `r`: its two detents with their
/// jewels and words, the knurled chrome, the domed cap, the bar handle toward `angle` with
/// its tip lit in the voice heard.
#[allow(clippy::too_many_arguments)]
fn selector(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &Ink,
    (cx, cy): (f32, f32),
    r: f32,
    angle: f32,
    lit: [f32; 2],
    tip: Option<Color32>,
    hot: bool,
) {
    let k = m.k;
    let c = m.p(cx, cy);
    for (i, (deg, key, hue)) in [
        (240f32, "comparatio.sel.mix", p.mixc),
        (300f32, "comparatio.sel.reference", p.refc),
    ]
    .into_iter()
    .enumerate()
    {
        let a = deg.to_radians();
        let j = part::at(pos2(cx, cy), r + 24.0, a);
        jewel(b, m, p, (j.x, j.y), 7.0, hue, lit[i]);
        let (tx, al) = if i == 0 {
            (cx - 14.0, Align2::RIGHT_CENTER)
        } else {
            (cx + 14.0, Align2::LEFT_CENTER)
        };
        put(
            b,
            s,
            m,
            &caps(12.5, p.print, 0.1, Weight::SemiBold),
            (tx, j.y - 18.0),
            al,
            Src::Key(key),
        );
        b.segment(
            part::at(c, (r + 6.0) * k, a),
            part::at(c, (r + 13.0) * k, a),
            2.0 * k,
            p.print,
            false,
        );
    }
    let rr = r * k;
    part::round_shadow(b, c, rr + 4.0 * k, 3.0 * k, p.black, 0.55);
    b.circle(c, rr + 4.0 * k, Fill::V(p.chrome_d, p.sel_ring));
    let stops = [(0.0, p.chrome_l), (0.5, p.chrome), (1.0, p.chrome_d)];
    b.circle(c, rr, Fill::Stops(&stops));
    b.circle_stroke(
        c,
        rr - 0.6 * k,
        1.2 * k,
        if hot { p.lamp_hot } else { p.glint },
    );
    for i in 0..48 {
        let a = std::f32::consts::TAU * i as f32 / 48.0;
        b.segment(
            part::at(c, rr * 0.80, a),
            part::at(c, rr - 1.5 * k, a),
            k,
            with_alpha(p.chrome_d, 0.55),
            false,
        );
    }
    let cr = rr * 0.72;
    let cap = [(0.0, p.glint), (0.6, p.chrome), (1.0, p.chrome_d)];
    radial_disc(b, c, cr, (0.38, 0.3, 0.9), |t| stop_at(&cap, t));
    let tail = part::at(c, rr * 0.62, angle + std::f32::consts::PI);
    let head = part::at(c, rr * 0.86, angle);
    b.segment(tail, head, rr * 0.22, p.bar0, true);
    b.segment(tail, head, rr * 0.12, p.bar1, true);
    if let Some(col) = tip {
        b.circle(part::at(c, rr * 0.70, angle), 3.6 * k, Fill::Solid(col));
    }
}

// ---- the face's state ------------------------------------------------------------------

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    pub towers: [Rect; 2],
    pub hero: Rect,
    pub res: [Rect; 2],
    pub matching: [Rect; 3],
    pub refl: [Rect; 2],
    pub offset: Rect,
    pub fade: Rect,
    pub selector: Rect,
    /// Your mix's and the reference's jewels with their words, over the selector.
    pub listen: [Rect; 2],
    pub eqamt: Rect,
    pub eqmax: Rect,
    pub send: Rect,
    pub keys: [Rect; 3],
    pub answers: [Rect; 2],
    pub restart: Rect,
    pub memories: [Rect; MAX_REFERENCES],
    pub load: Rect,
    pub remove: Rect,
    pub overview: Rect,
    pub sync: [Rect; 3],
    pub soff: Rect,
    pub lstart: Rect,
    pub lend: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            towers: [n; 2],
            hero: n,
            res: [n; 2],
            matching: [n; 3],
            refl: [n; 2],
            offset: n,
            fade: n,
            selector: n,
            listen: [n; 2],
            eqamt: n,
            eqmax: n,
            send: n,
            keys: [n; 3],
            answers: [n; 2],
            restart: n,
            memories: [n; MAX_REFERENCES],
            load: n,
            remove: n,
            overview: n,
            sync: [n; 3],
            soff: n,
            lstart: n,
            lend: n,
        }
    }
}

/// What the face remembers between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    /// What the displays showed last frame (a hash of the picture), and when it last changed
    /// (the UI clock): the rest (ADR 0192).
    sig: u64,
    moved_at: Option<f64>,
    /// Nothing moved lately: the window asks for no frame.
    pub resting: bool,
    /// The console as drawn, and what it was drawn for.
    baked: Baked,
    baked_for: Option<(Rect, Ink)>,
    /// Words with numbers, written here.
    buf: String,
}

/// How long the face keeps drawing after its picture last changed, s.
const TAIL_S: f64 = 0.6;

/// A hash of what the displays draw: the readings shown, both histograms over the towers'
/// scale, what is heard, the curves (not the seconds measured: they count on while a
/// stopped song's blocks still run).
fn signature(pic: &super::picture::Picture) -> u64 {
    use cantus_engine::fx::comparatio::{
        R_CREST, R_INTEGRATED, R_MOMENTARY, R_PLR, R_RANGE, R_SHORT, R_TRUE_PEAK,
    };
    use std::hash::{Hash, Hasher};
    let mut h = std::hash::DefaultHasher::new();
    let mut f = |v: f32| v.to_bits().hash(&mut h);
    f(pic.heard as u8 as f32);
    for v in [pic.fade, pic.gain, pic.ref_at, pic.ref_len] {
        f(v);
    }
    for r in [&pic.mix, &pic.reference] {
        for i in [
            R_MOMENTARY,
            R_SHORT,
            R_INTEGRATED,
            R_RANGE,
            R_TRUE_PEAK,
            R_CREST,
            R_PLR,
        ] {
            f(r[i]);
        }
    }
    for (a, z) in pic.mix_stereo.iter().chain(&pic.ref_stereo) {
        f(*a);
        f(*z);
    }
    let shown = glass::hist_shown();
    pic.mix_hist[shown.clone()]
        .iter()
        .chain(&pic.ref_hist[shown])
        .for_each(|v| f(*v));
    for cv in [&pic.mix_curve, &pic.ref_curve].into_iter().flatten() {
        cv.db[..cv.bands.count].iter().for_each(|v| f(*v));
    }
    f(f32::from(u8::from(pic.match_eq.is_some())));
    h.finish()
}

// ---- controls --------------------------------------------------------------------------

/// A knob's cell on the board: its parameter, its name, its centre column, the well's
/// width, the cell's width.
#[derive(Copy, Clone)]
struct Knob {
    key: &'static str,
    label: &'static str,
    cx: f32,
    value: fn(Rect, &Style) -> Rect,
    well: f32,
    cell: f32,
    /// Its row's top: [`KNOB_TOP`], or 4 under it in MATCH EQ, so AMOUNT keeps the gap under
    /// its head that its row's other heads keep (check_titles).
    top: f32,
}

/// The knobs' row: names at y 561, the knobs' centres at 600, the wells 636 … 658.
const KNOB_TOP: f32 = 550.0;
const KNOB_H: f32 = 108.0;

/// A well `W` wide at the foot of a cell `CW` wide, 22 high, centred.
fn foot<const W: u32, const CW: u32>(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.width() / CW as f32;
    Rect::from_min_size(
        pos2(
            rect.center().x - W as f32 * 0.5 * kk,
            rect.bottom() - 22.0 * kk,
        ),
        vec2(W as f32, 22.0) * kk,
    )
}

/// The whole cell is its value (a well that is a control).
fn whole(rect: Rect, _s: &Style) -> Rect {
    rect
}

fn pill_offset(v: f32, b: &mut String) {
    glass::signed(v, 1, true, b);
    b.push_str(" dB");
}

fn pill_ms(v: f32, b: &mut String) {
    glass::signed(v, 1, false, b);
    b.push_str(" ms");
}

fn pill_percent(v: f32, b: &mut String) {
    glass::signed(v * 100.0, 0, false, b);
    b.push_str(" %");
}

fn pill_most(v: f32, b: &mut String) {
    glass::signed(v, 1, true, b);
    b.push_str(" dB");
}

fn pill_seconds(v: f32, b: &mut String) {
    glass::signed(v, 1, false, b);
    b.push_str(" s");
}

/// A knob with every gesture of the kit's cell — drag, wheel, keys, typing, reset, its
/// menu, learn, modulation — drawn as the board draws it; its gesture written back.
#[allow(clippy::too_many_arguments)]
fn knob_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &Ink,
    host: &mut dyn FxHost,
    kn: &Knob,
    pill: controls::Pill<'_>,
) -> Rect {
    let top = kn.top;
    let r = m.r(kn.cx - kn.cell * 0.5, top, kn.cell, KNOB_H);
    let spec = host.spec();
    let Some(info) = spec.param(kn.key) else {
        return r;
    };
    let v = spec.get(kn.key);
    let paint = |b: &mut Brush, _rect: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        let Some(kl) = bd::look(l) else {
            return;
        };
        label(
            b,
            s,
            m,
            p,
            (kn.cx, top + 11.0),
            Align2::CENTER_CENTER,
            kn.label,
        );
        let c = m.p(kn.cx, top + 26.0 + 24.0);
        skirted(
            b,
            m,
            p,
            c,
            24.0,
            kl.value,
            kl.default,
            st.hovered || st.active,
        );
        let wr = m.r(kn.cx - kn.well * 0.5, top + KNOB_H - 22.0, kn.well, 22.0);
        well_value(b, s, m, p, wr, l.value, 13.0, KitState::REST);
        bd::marks(b, c, 34.0 * m.k, s, st, l);
    };
    let mut c = bd::at(ui, r);
    let out = controls::Cell::param(info, v)
        .size(Size::M)
        .format(pill)
        .face(controls::Face {
            size: r.size() / s.k,
            value: kn.value,
            paint: &paint,
        })
        .show_in(&mut c, s, host, kn.key);
    write(host, kn.key, &out);
    r
}

/// A number in a well that is a control (the kit's cell: dragged, the wheel, typed on a
/// double-click, its menu) at board `r`.
#[allow(clippy::too_many_arguments)]
fn well_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &Ink,
    host: &mut dyn FxHost,
    key: &'static str,
    (x, y, w, h): (f32, f32, f32, f32),
    pill: controls::Pill<'_>,
) -> Rect {
    let r = m.r(x, y, w, h);
    let spec = host.spec();
    let Some(info) = spec.param(key) else {
        return r;
    };
    let v = spec.get(key);
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        well_value(b, s, m, p, rect, l.value, 13.0, st);
    };
    let mut c = bd::at(ui, r);
    let out = controls::Cell::param(info, v)
        .size(Size::M)
        .format(pill)
        .face(controls::Face {
            size: r.size() / s.k,
            value: whole,
            paint: &paint,
        })
        .show_in(&mut c, s, host, key);
    write(host, key, &out);
    r
}

/// A cell's gesture written back: one undo step per gesture.
fn write(host: &mut dyn FxHost, key: &'static str, out: &controls::CellOut) {
    if let Some(v) = out.changed {
        host.set(key, v, Some(key));
    }
    if out.done {
        host.end_gesture();
    }
}

/// A click spot at screen `rect`: its response, its state (`lit`), its help line.
fn spot(
    ui: &mut egui::Ui,
    rect: Rect,
    id: impl std::hash::Hash + std::fmt::Debug,
    (name, tip): (&str, &str),
    lit: bool,
    enabled: bool,
) -> (egui::Response, KitState) {
    let sense = if enabled {
        Sense::click()
    } else {
        Sense::hover()
    };
    let resp = ui.interact(rect, ui.id().with(("comparatio-face", id)), sense);
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Button, enabled, lit, name));
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, tip, Caps::NONE);
    }
    let mut st = KitState::of(&resp, lit);
    st.disabled = !enabled;
    (resp, st)
}

/// What a key stands for: one value of a stepped parameter (its menu and learn), what is
/// heard (learn on that value, as Classic's keys).
#[derive(Copy, Clone)]
enum Learn {
    Value(&'static str),
    Listen(f32, f32),
}

/// Whether `resp`'s click is the key's (not taken by the learn mode or a menu).
fn clicked(
    ui: &mut egui::Ui,
    s: &Style,
    host: &mut dyn FxHost,
    learn: Learn,
    resp: &egui::Response,
) -> bool {
    let learnt = match learn {
        Learn::Value(key) => {
            let name = host
                .spec()
                .param(key)
                .map_or("", |i| frame::tr(i.label_key));
            controls::stepped_offer(ui, s, host, key, name, resp)
        }
        Learn::Listen(rest, v) => {
            let name = frame::tr("fx.comparatio.listen");
            controls::stepped_offer_one(ui, s, host, "listen", name, resp, rest, v)
        }
    };
    resp.clicked() && !learnt
}

/// The reference compared in words, as the board prints it: «Finished master · 0:12 ·
/// −13.8 LUFS» (its name while it is read; «No reference loaded» with none).
fn reference_line(
    spec: &cantus_core::EffectSpec,
    pic: &super::picture::Picture,
    warn: bool,
) -> String {
    use cantus_engine::fx::comparatio_store as store;
    let Some(f) = spec.ir.as_deref() else {
        return frame::tr("comparatio.ref.none").to_string();
    };
    let summary = store::summary(&f.path);
    if pic.loaded() || summary.is_some() {
        let secs = if pic.loaded() {
            pic.ref_len.max(0.0) as u32
        } else {
            summary.as_ref().map_or(0, |x| x.seconds as u32)
        };
        let len = format!("{}:{:02}", secs / 60, secs % 60);
        match summary.as_ref().and_then(|x| x.lufs) {
            Some(lufs) => {
                let mut l = String::new();
                glass::signed(lufs as f32, 1, false, &mut l);
                crate::i18n::tf(
                    "face.comparatio.ref",
                    &[("name", &f.name()), ("len", &len), ("lufs", &l)],
                )
            }
            None => crate::i18n::tf(
                "face.comparatio.ref_len",
                &[("name", &f.name()), ("len", &len)],
            ),
        }
    } else if warn {
        f.name().to_string()
    } else {
        crate::i18n::tf("comparatio.ref.loading", &[("name", &f.name())])
    }
}

/// The three lamp keys of a stepped parameter (`key` 0 … n − 1) at board `rects`, the one
/// set lit; a click sets it (one undo step), right-click its menu and learn.
#[allow(clippy::too_many_arguments)]
fn choice_keys<const N: usize>(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &Ink,
    host: &mut dyn FxHost,
    key: &'static str,
    rects: [(f32, f32, f32, f32); N],
    words: [&'static str; N],
    tip: &'static str,
) -> [Rect; N] {
    let now = host.spec().get(key).round() as i32;
    let name = host
        .spec()
        .param(key)
        .map_or("", |i| frame::tr(i.label_key))
        .to_string();
    let mut out = [Rect::NOTHING; N];
    for i in 0..N {
        let r = rects[i];
        let rect = m.r(r.0, r.1, r.2, r.3);
        let on = now == i as i32;
        let (resp, st) = spot(ui, rect, (key, i), (&name, frame::tr(tip)), on, true);
        with_brush(ui.painter(), |b| {
            lamp_key(b, s, m, p, r, Src::Key(words[i]), on, p.lamp_hot, 12.0, st)
        });
        if clicked(ui, s, host, Learn::Value(key), &resp) && !on {
            host.set(key, i as f32, None);
        }
        out[i] = rect;
    }
    out
}

/// Everything the face draws and reaches, in `body`: the glass's rect.
pub fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
) -> Rect {
    // The board's header is 32 points and its footer 24; the frame's are 33 and 29, so its
    // body is 6 points shorter than the board's. Placed as a board 6 points shorter, the
    // console keeps its size (k = 1 at the designed size) and loses 3 points of desk above
    // and under it.
    let m = Map::window_of(body, WINDOW.0, WINDOW.1 - 6.0);
    let s = crate::views::fx::modfx::faced(s).scaled(m.k);
    let s = &s;
    let p = ink();
    let now = ui.input(|i| i.time);
    st.pic.update(tel);
    // A file dropped on the console: a reference, compared from now on.
    if let Some(files) = super::take_drop(ui, body) {
        super::add_references(host, &files);
    }
    super::update_curves(host, st);
    let spec = host.spec().clone();
    st.words.update(&spec, &st.pic, &st.blind);
    let sig = signature(&st.pic);
    if sig != st.face.sig || st.face.moved_at.is_none() {
        st.face.sig = sig;
        st.face.moved_at = Some(now);
    }
    let mut buf = std::mem::take(&mut st.face.buf);
    let res = spec.get("res").round().clamp(0.0, 1.0) as usize;
    let listen = spec.get("listen").round() as i32;
    // The console, the legend, the sections, the displays.
    let foot_mix = if st.pic.heard == super::picture::Heard::Hidden {
        frame::tr("comparatio.heard.hidden")
    } else {
        frame::tr("comparatio.heard.untouched")
    };
    let mut hits = st.face.hits;
    with_brush(&ui.painter_at(body), |b| {
        let key = (body, p);
        let face = &mut st.face;
        if face.baked_for != Some(key) || !b.replay(&face.baked) {
            face.baked = b.record(|b| console(b, &m, &p, body));
            face.baked_for = Some(key);
        }
        put(
            b,
            s,
            &m,
            &caps(11.5, p.print, 0.3, Weight::SemiBold),
            (WINDOW.0 * 0.5, 62.0),
            Align2::CENTER_CENTER,
            Src::Key("comparatio.model"),
        );
        hits.towers[0] = glass::tower(
            b,
            s,
            &m,
            &p,
            Side::Mix,
            &st.pic,
            &TowerWords { foot: foot_mix },
            &mut buf,
        );
        let ref_foot = st.words.match_line.clone();
        hits.towers[1] = glass::tower(
            b,
            s,
            &m,
            &p,
            Side::Reference,
            &st.pic,
            &TowerWords { foot: &ref_foot },
            &mut buf,
        );
        section(
            b,
            s,
            &m,
            &p,
            (60.0, 520.0, 498.0, 188.0),
            "comparatio.card.match",
        );
        label(
            b,
            s,
            &m,
            &p,
            (74.0, 566.0),
            Align2::LEFT_CENTER,
            "comparatio.l.match",
        );
        label(
            b,
            s,
            &m,
            &p,
            (74.0, 630.0),
            Align2::LEFT_CENTER,
            "comparatio.l.refl",
        );
        section(
            b,
            s,
            &m,
            &p,
            (842.0, 520.0, 218.0, 188.0),
            "comparatio.card.match_eq",
        );
        section(
            b,
            s,
            &m,
            &p,
            (1072.0, 520.0, 268.0, 188.0),
            "comparatio.blind.title",
        );
        section(
            b,
            s,
            &m,
            &p,
            (60.0, 720.0, 312.0, 138.0),
            "comparatio.ref.title",
        );
        section(
            b,
            s,
            &m,
            &p,
            (912.0, 720.0, 428.0, 138.0),
            "comparatio.card.playback",
        );
        for (i, key) in [
            "comparatio.l.ahead",
            "comparatio.l.start",
            "comparatio.l.end",
        ]
        .into_iter()
        .enumerate()
        {
            label(
                b,
                s,
                &m,
                &p,
                (990.0 + i as f32 * 136.0, 804.0),
                Align2::CENTER_CENTER,
                key,
            );
        }
    });
    // The resolution's segments on the glass's head, then the glass.
    let mut res_hot = None;
    for i in 0..2 {
        let (x, y, w, h) = glass::RES;
        let r = m.r(x + i as f32 * w * 0.5, y, w * 0.5, h);
        let tip = frame::tr("face.comparatio.tip.res");
        let name = frame::tr("fx.comparatio.res");
        let (resp, kst) = spot(ui, r, ("res", i), (name, tip), res == i, true);
        if kst.hovered {
            res_hot = Some(i);
        }
        if clicked(ui, s, host, Learn::Value("res"), &resp) && res != i {
            host.set("res", i as f32, None);
        }
        hits.res[i] = r;
    }
    with_brush(&ui.painter_at(body), |b| {
        hits.hero = glass::hero(b, s, &m, &p, &st.pic, res, res_hot, &mut buf);
    });
    st.face.hits = hits;
    st.face.buf = buf;
    controls_ui(host, st, ui, s, &m, &p, &spec, listen, body);
    let dragging = st.dragging.is_some();
    st.face.resting = !dragging
        && st.pic.heard != super::picture::Heard::Fading
        && st
            .face
            .moved_at
            .is_some_and(|t| now - t >= TAIL_S || now < t);
    st.face.hits.hero
}

/// Rows 2 and 3: every control on the console.
#[allow(clippy::too_many_arguments)]
fn controls_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &Ink,
    spec: &cantus_core::EffectSpec,
    listen: i32,
    body: Rect,
) {
    let mut h = st.face.hits;
    // The loudness match.
    h.matching = choice_keys(
        ui,
        s,
        m,
        p,
        host,
        "match",
        [
            (74.0, 574.0, 108.0, 28.0),
            (188.0, 574.0, 118.0, 28.0),
            (312.0, 574.0, 90.0, 28.0),
        ],
        [
            "face.comparatio.match.0",
            "face.comparatio.match.1",
            "face.comparatio.match.2",
        ],
        "face.comparatio.tip.match",
    );
    h.refl = choice_keys(
        ui,
        s,
        m,
        p,
        host,
        "refl",
        [(74.0, 638.0, 150.0, 28.0), (230.0, 638.0, 140.0, 28.0)],
        ["face.comparatio.refl.0", "face.comparatio.refl.1"],
        "face.comparatio.tip.refl",
    );
    let knobs = [
        Knob {
            key: "offset",
            label: "comparatio.l.offset",
            cx: 436.0,
            value: foot::<72, 80>,
            well: 72.0,
            cell: 80.0,
            top: KNOB_TOP,
        },
        Knob {
            key: "fade",
            label: "comparatio.l.fade",
            cx: 516.0,
            value: foot::<72, 80>,
            well: 72.0,
            cell: 80.0,
            top: KNOB_TOP,
        },
        Knob {
            key: "eqamt",
            label: "comparatio.l.eqamt",
            cx: 894.0,
            value: foot::<76, 92>,
            well: 76.0,
            cell: 92.0,
            top: KNOB_TOP + 4.0,
        },
        Knob {
            key: "eqmax",
            label: "face.comparatio.eqmax",
            cx: 994.0,
            value: foot::<76, 92>,
            well: 76.0,
            cell: 92.0,
            top: KNOB_TOP + 4.0,
        },
    ];
    let pills: [controls::Pill<'_>; 4] = [&pill_offset, &pill_ms, &pill_percent, &pill_most];
    let mut rects = [Rect::NOTHING; 4];
    for (i, kn) in knobs.iter().enumerate() {
        rects[i] = knob_ui(ui, s, m, p, host, kn, pills[i]);
    }
    [h.offset, h.fade, h.eqamt, h.eqmax] = rects;
    // The selector and its two words.
    let (scx, scy, sr) = (700.0, 638.0, 54.0);
    let sel = Rect::from_center_size(m.p(scx, scy), egui::Vec2::splat(2.0 * (sr + 6.0) * m.k));
    let (resp, sst) = spot(
        ui,
        sel,
        "selector",
        (
            frame::tr("fx.comparatio.listen"),
            frame::tr("comparatio.tip.selector"),
        ),
        false,
        true,
    );
    if clicked(ui, s, host, Learn::Listen(0.0, 1.0), &resp) {
        super::press(host, &mut st.blind, &st.pic, Act::Swap);
    }
    h.selector = sel;
    for (i, (al, tip, v)) in [
        (true, "comparatio.tip.mix", 0.0f32),
        (false, "comparatio.tip.reference", 1.0),
    ]
    .into_iter()
    .enumerate()
    {
        let r = if al {
            m.r(scx - 130.0, 534.0, 118.0, 46.0)
        } else {
            m.r(scx + 12.0, 534.0, 118.0, 46.0)
        };
        let (resp, _) = spot(
            ui,
            r,
            ("listen", i),
            (frame::tr("fx.comparatio.listen"), frame::tr(tip)),
            false,
            true,
        );
        let rest = if v == 0.0 { 1.0 } else { 0.0 };
        if clicked(ui, s, host, Learn::Listen(rest, v), &resp) {
            super::press(host, &mut st.blind, &st.pic, Act::Listen(v));
        }
        h.listen[i] = r;
    }
    let pic = &st.pic;
    let x = match pic.heard {
        super::picture::Heard::Mix => 0.0,
        super::picture::Heard::Reference => 1.0,
        super::picture::Heard::Fading => pic.fade,
        super::picture::Heard::Hidden => -1.0,
    };
    let lit = if x < 0.0 { [0.0, 0.0] } else { [1.0 - x, x] };
    let tip = match pic.heard {
        super::picture::Heard::Hidden => None,
        _ if x >= 0.5 => Some(p.refc),
        _ => Some(p.mixc),
    };
    with_brush(ui.painter(), |b| {
        selector(
            b,
            s,
            m,
            p,
            (scx, scy),
            sr,
            selector_angle(pic.heard, pic.fade),
            lit,
            tip,
            sst.hovered,
        );
        if sst.focused {
            crate::kit::focus_ring(b, sel, sel.width() * 0.5, s);
        }
    });
    // The match EQ's send.
    let can_send = st.pic.match_eq.is_some() && host.can_send_match_eq();
    let r = (856.0, 668.0, 190.0, 28.0);
    let rect = m.r(r.0, r.1, r.2, r.3);
    let (resp, kst) = spot(
        ui,
        rect,
        "send",
        (
            frame::tr("comparatio.d.send"),
            frame::tr("comparatio.tip.send"),
        ),
        false,
        can_send,
    );
    with_brush(ui.painter(), |b| {
        lamp_key(
            b,
            s,
            m,
            p,
            r,
            Src::Key("comparatio.d.send"),
            false,
            p.matchc,
            12.0,
            kst,
        )
    });
    if can_send && resp.clicked() {
        super::press(host, &mut st.blind, &st.pic, Act::SendEq);
    }
    h.send = rect;
    blind_ui(host, st, ui, s, m, p, listen, &mut h);
    references_ui(host, st, ui, s, m, p, spec, &mut h, body);
    // The reference's playback.
    h.sync = choice_keys(
        ui,
        s,
        m,
        p,
        host,
        "sync",
        [
            (926.0, 752.0, 134.0, 28.0),
            (1066.0, 752.0, 140.0, 28.0),
            (1212.0, 752.0, 118.0, 28.0),
        ],
        [
            "face.comparatio.sync.0",
            "face.comparatio.sync.1",
            "face.comparatio.sync.2",
        ],
        "face.comparatio.tip.sync",
    );
    let mut wells = [Rect::NOTHING; 3];
    for (i, key) in ["soff", "lstart", "lend"].into_iter().enumerate() {
        let cx = 990.0 + i as f32 * 136.0;
        wells[i] = well_ui(
            ui,
            s,
            m,
            p,
            host,
            key,
            (cx - 52.0, 812.0, 104.0, 24.0),
            &pill_seconds,
        );
    }
    [h.soff, h.lstart, h.lend] = wells;
    st.face.hits = h;
}

/// The blind test: A, B and X (what is heard), both answers, New test, the start line or
/// the score with a lamp a trial and the chance of guessing it.
#[allow(clippy::too_many_arguments)]
fn blind_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &Ink,
    listen: i32,
    h: &mut Hits,
) {
    let name = frame::tr("fx.comparatio.listen");
    for (i, (letter, caption, tip)) in [
        ("A", "comparatio.blind.a", "comparatio.tip.a"),
        ("B", "comparatio.blind.b", "comparatio.tip.b"),
        ("X", "comparatio.blind.x", "comparatio.tip.x"),
    ]
    .into_iter()
    .enumerate()
    {
        let (x, y) = (1086.0 + i as f32 * 62.0, 554.0);
        let rect = m.r(x, y, 52.0, 50.0);
        let on = listen == i as i32;
        let (resp, kst) = spot(ui, rect, ("abx", i), (name, frame::tr(tip)), on, true);
        let hue = [p.mixc, p.refc, p.lamp_hot][i];
        with_brush(ui.painter(), |b| {
            blind_key(b, s, m, p, (x, y), letter, caption, hue, on, kst)
        });
        let v = i as f32;
        let rest = if v == 0.0 { 1.0 } else { 0.0 };
        if clicked(ui, s, host, Learn::Listen(rest, v), &resp) {
            super::press(host, &mut st.blind, &st.pic, Act::Listen(v));
        }
        h.keys[i] = rect;
    }
    let r = (1224.0, 528.0, 104.0, 24.0);
    let rect = m.r(r.0, r.1, r.2, r.3);
    let (resp, kst) = spot(
        ui,
        rect,
        "restart",
        (
            frame::tr("comparatio.blind.restart"),
            frame::tr("comparatio.tip.restart"),
        ),
        false,
        true,
    );
    with_brush(ui.painter(), |b| {
        lamp_key(
            b,
            s,
            m,
            p,
            r,
            Src::Key("comparatio.blind.restart"),
            false,
            p.lamp_hot,
            11.0,
            kst,
        )
    });
    if resp.clicked() {
        super::press(host, &mut st.blind, &st.pic, Act::Restart);
    }
    h.restart = rect;
    for (i, key) in ["comparatio.blind.x_is_a", "comparatio.blind.x_is_b"]
        .into_iter()
        .enumerate()
    {
        let r = (1086.0 + i as f32 * 124.0, 632.0, 118.0, 26.0);
        let rect = m.r(r.0, r.1, r.2, r.3);
        let (resp, kst) = spot(
            ui,
            rect,
            ("answer", i),
            (frame::tr(key), frame::tr("comparatio.tip.answer")),
            false,
            true,
        );
        with_brush(ui.painter(), |b| plain_key(b, s, m, p, r, key, kst));
        if resp.clicked() {
            super::press(host, &mut st.blind, &st.pic, Act::Answer(i == 1));
        }
        h.answers[i] = rect;
    }
    let answers = &st.blind.answers;
    let words = &st.words;
    with_brush(ui.painter(), |b| {
        if answers.is_empty() {
            put(
                b,
                s,
                m,
                &sans(11.5, p.key_ink, Weight::Regular),
                (1086.0, 688.0),
                Align2::LEFT_CENTER,
                Src::Key("comparatio.blind.start"),
            );
            return;
        }
        let r = put(
            b,
            s,
            m,
            &sans(11.5, p.key_ink, Weight::SemiBold),
            (1086.0, 682.0),
            Align2::LEFT_CENTER,
            Src::Str(&words.score),
        );
        let (mut lx, _) = board_of(m, r.right_center());
        lx += 10.0;
        for a in answers.iter().rev().take(12).rev() {
            if lx > 1328.0 {
                break;
            }
            b.circle(
                m.p(lx, 678.0),
                4.0 * m.k,
                Fill::Solid(if *a { p.right } else { p.wrong }),
            );
            lx += 11.0;
        }
        let n = answers.len() as u32;
        let right = answers.iter().filter(|a| **a).count() as u32;
        let pv = cantus_dsp::comparatio::blind::p_value(right, n) * 100.0;
        let chance = crate::i18n::tf("face.comparatio.chance", &[("p", &format!("{pv:.1}"))]);
        put(
            b,
            s,
            m,
            &sans(11.0, p.s_dim, Weight::Regular),
            (1086.0, 700.0),
            Align2::LEFT_CENTER,
            Src::Str(&chance),
        );
    });
}

/// The reference tracks (a memory key each, the name line, Load reference…, Remove) and
/// the overview, where a drag loops a stretch of the reference.
#[allow(clippy::too_many_arguments)]
fn references_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &Ink,
    spec: &cantus_core::EffectSpec,
    h: &mut Hits,
    body: Rect,
) {
    let (count, at) = super::count_at(spec);
    let mut digits = String::new();
    h.memories = [Rect::NOTHING; MAX_REFERENCES];
    for i in 0..count.min(MAX_REFERENCES) {
        use std::fmt::Write as _;
        let r = (74.0 + i as f32 * 36.0, 752.0, 30.0, 26.0);
        let rect = m.r(r.0, r.1, r.2, r.3);
        let on = at == Some(i);
        let (resp, kst) = spot(
            ui,
            rect,
            ("memory", i),
            (
                frame::tr("comparatio.ref.title"),
                frame::tr("comparatio.tip.select"),
            ),
            on,
            true,
        );
        digits.clear();
        let _ = write!(digits, "{}", i + 1);
        with_brush(ui.painter(), |b| {
            memory_key(b, s, m, p, r, &digits, on, kst)
        });
        if resp.clicked() {
            super::press(host, &mut st.blind, &st.pic, Act::Select(i));
        }
        h.memories[i] = rect;
    }
    let line = reference_line(spec, &st.pic, st.words.warn);
    with_brush(ui.painter(), |b| {
        sans(12.5, p.key_ink, Weight::Regular).put(
            b,
            s,
            m,
            (74.0, 802.0),
            290.0,
            Align2::LEFT_CENTER,
            Src::Str(&line),
        );
    });
    let r = (74.0, 816.0, 150.0, 28.0);
    let rect = m.r(r.0, r.1, r.2, r.3);
    let (resp, kst) = spot(
        ui,
        rect,
        "load",
        (
            frame::tr("comparatio.ref.load"),
            frame::tr("comparatio.tip.load"),
        ),
        false,
        true,
    );
    with_brush(ui.painter(), |b| {
        lamp_key(
            b,
            s,
            m,
            p,
            r,
            Src::Key("comparatio.ref.load"),
            false,
            p.lamp_hot,
            12.0,
            kst,
        )
    });
    if resp.clicked() {
        super::press(host, &mut st.blind, &st.pic, Act::Load);
    }
    h.load = rect;
    let r = (230.0, 816.0, 128.0, 28.0);
    let rect = m.r(r.0, r.1, r.2, r.3);
    let (resp, kst) = spot(
        ui,
        rect,
        "remove",
        (
            frame::tr("comparatio.ref.remove"),
            frame::tr("comparatio.tip.remove"),
        ),
        false,
        at.is_some(),
    );
    with_brush(ui.painter(), |b| {
        lamp_key(
            b,
            s,
            m,
            p,
            r,
            Src::Key("comparatio.ref.remove"),
            false,
            p.lamp_hot,
            12.0,
            kst,
        )
    });
    if at.is_some() && resp.clicked() {
        super::press(host, &mut st.blind, &st.pic, Act::Remove);
    }
    h.remove = rect;
    // The overview: a drag across it loops that stretch (one undo step when let go).
    let (ox, oy, ow, oh) = glass::OVERVIEW;
    let orect = m.r(ox, oy, ow, oh);
    let len = super::ref_seconds(&st.pic, st.summary.as_deref());
    let resp = ui.interact(
        orect,
        ui.id().with("comparatio-face-overview"),
        Sense::drag(),
    );
    if resp.hovered() && len > 0.0 {
        hint::set_text(
            ui.ctx(),
            frame::tr("effect.comparatio"),
            frame::tr("comparatio.tip.loop"),
            Caps::NONE,
        );
    }
    if len > 0.0 {
        let t_at = |q: Pos2| (glass::overview_t(board_of(m, q).0, len) * 10.0).round() / 10.0;
        if resp.drag_started() {
            if let Some(q) = resp.interact_pointer_pos() {
                let t = t_at(q);
                st.dragging = Some((t, t));
            }
        }
        if resp.dragged() {
            if let (Some((a, _)), Some(q)) = (st.dragging, resp.interact_pointer_pos()) {
                st.dragging = Some((a, t_at(q)));
            }
        }
        if resp.drag_stopped() {
            if let Some((a, z)) = st.dragging.take() {
                let (lo, hi) = (a.min(z), a.max(z));
                if hi - lo >= 0.1 {
                    host.set_many(
                        &[("sync", 2.0), ("lstart", lo), ("lend", hi)],
                        "cmd.comparatio_loop",
                    );
                }
            }
        }
    } else {
        st.dragging = None;
    }
    h.overview = orect;
    let region = st.dragging.or_else(|| {
        (spec.get("sync").round() as i32 == 2).then(|| {
            let (a, z) = (spec.get("lstart"), spec.get("lend"));
            (a, if z > a { z } else { len })
        })
    });
    let status = (!st.words.status.is_empty()).then(|| {
        // A warning reads at 4.5:1 on the glass under it (its plate and the glass's foot).
        let col = if st.words.warn {
            crate::kit::color::ensure_contrast_all(
                p.wrong,
                &[p.glass_f, p.glass_t, mix(p.glass_t, p.glass_f, 0.5)],
                4.6,
            )
        } else {
            p.s_ink
        };
        (st.words.status.as_str(), col)
    });
    let words = glass::OverviewWords {
        region: region.filter(|_| len > 0.0),
        len,
        empty: Src::Key("comparatio.ref.drop"),
        status,
        ghost: st.words.warn,
    };
    let mut buf = std::mem::take(&mut st.face.buf);
    with_brush(&ui.painter_at(body), |b| {
        glass::overview(b, s, m, p, &st.pic, &words, &mut buf);
    });
    st.face.buf = buf;
}
