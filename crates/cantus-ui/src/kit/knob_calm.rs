//! The calm knob (round 48, ADR 0184, the owner's approved boards 1 and 2): what the desk
//! draws when the mixer's knobs are the sphere in its **Calma** finish, the default.
//!
//! - **The desk's knob** ([`paint`], [`plate`]): Ø28 on wide strips and Ø20 on compact ones
//!   in a socket on its strip's plate. At rest one mark, the pointer, at 3:1; off its
//!   default the socket line lights from the default to the value. Under the hand the whole
//!   track shows and the pointer takes the text's ink; held, the light gains a halo. An
//!   automation clip turns the pointer and the light violet, with a dot at six o'clock; a
//!   modulator's swing rides outside the socket.
//! - **The plain mini knob** ([`paint_mini`]): the rack rows' and the mixer's sends'. One
//!   body, one pointer, one shadow; no groove and no arc at rest. A view asks for it with
//!   [`with_mini`] round the knob it shows; Glow, Crisp and the other designs keep theirs.
//!
//! A theme that raises its keys (the high-contrast pair, a user's theme from before round
//! 39) keeps its classic knob: neither is drawn there.
//!
//! The still parts — the shadow, the socket and its lip, the body lit from above, its edge —
//! are rasterised once per size, theme and state into the layer atlas, one quad each.

use super::automate::Drivers;
use super::brush::{Brush, Fill};
use super::color::{mix, opaque, with_alpha, EXTREMES};
use super::desk_tokens::{self, Desk};
use super::drive_sign::{self, Painted};
use super::knob::{angle, KnobLook};
use super::knob_slate::{self, DeskKnob, KnobFinish};
use super::{cache, State, Style, Tok, Tokens};
use egui::{Color32, Pos2, Rect, Vec2};
use std::cell::Cell;

/// The tokens a calm knob paints with, through the desk's (for inspect mode).
pub const TOKENS: &[Tok] = &[
    Tok::Strip,
    Tok::Well,
    Tok::InnerShadow,
    Tok::Light,
    Tok::Text,
    Tok::TextDim,
    Tok::Highlight,
    Tok::Auto,
    Tok::Modulated,
    Tok::Disabled,
    Tok::Focus,
];

/// What a plain mini knob sits on.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Ground {
    /// The rack's panel.
    Panel,
    /// A mixer's strip.
    Strip,
}

thread_local! {
    static MINI: Cell<Option<Ground>> = const { Cell::new(None) };
}

/// Run `f` with every mini knob painted in it plain, on `ground`, when the desk's knobs are
/// calm ([`applies`]); as they were when they are not. For the rack's rows and the strips'
/// sends: wrap the knob's `show` in it.
pub fn with_mini<R>(ground: Ground, f: impl FnOnce() -> R) -> R {
    let was = MINI.with(|m| m.replace(Some(ground)));
    let out = f();
    MINI.with(|m| m.set(was));
    out
}

/// The ground of the mini knob being painted, when it is drawn plain under the theme `t`.
pub(crate) fn mini_now(t: &Tokens) -> Option<Ground> {
    MINI.with(|m| m.get()).filter(|_| applies(t))
}

/// Whether the desk's knobs are the calm ones under the theme `t`: the user's design is the
/// sphere, its finish on this kind of theme Calma, and the theme's keys are recessed.
pub fn applies(t: &Tokens) -> bool {
    t.system.recessed()
        && knob_slate::desk() == DeskKnob::Flat
        && knob_slate::choice(t.dark).finish == KnobFinish::Calm
}

/// From the body's radius, how far out the socket line runs: 4.5 pt round Ø28, 3.5 round
/// Ø20.
pub fn gap(r: f32) -> f32 {
    1.0 + 0.25 * r
}

/// The plate a strip's knob of body radius `r` sits on: its height, in the same points.
pub fn plate_height(r: f32) -> f32 {
    2.0 * (r + gap(r)) + if r < 12.0 { 8.0 } else { 10.0 }
}

/// Paint the plate at `rect`, `radius` its corners.
pub fn plate(b: &mut Brush, rect: Rect, radius: f32, s: &Style) {
    let d = desk_tokens::of(&s.t);
    plate_in(b, rect, radius, s, d.plate);
}

/// r51:desk — the plate in `fill`: a strip's own colour, sunk ([`desk_tokens::Sunk`]).
pub fn plate_in(b: &mut Brush, rect: Rect, radius: f32, s: &Style, fill: egui::Color32) {
    super::baked::rrect(b, b.snap_rect(rect), s.r(radius) / s.k, fill);
}

/// A knob's still parts, in points round its centre.
#[derive(Copy, Clone)]
struct Still {
    body: f32,
    /// The soft shadow: how far down, its radius, its strength at the middle, at `.2`'s
    /// share of the radius (`knee`), and none at its rim.
    drop: f32,
    shadow: f32,
    shades: (f32, f32),
    knee: f32,
    /// The body's light: at its top, its upper and lower middle, its foot.
    stops: [Color32; 4],
    /// Its edge: the radius, the width, the colour.
    edge: (f32, f32, Color32),
    /// The socket line and its lit lip.
    socket: Option<(f32, Color32, Color32)>,
    /// The socket's and the lip's widths.
    lines: (f32, f32),
}

/// The theme's shade, for the one soft shadow.
fn shade(t: &Tokens) -> Color32 {
    opaque(t.dark_shade)
}

/// Draw `k` in one cached quad, or as vectors when the atlas has no room.
fn still(b: &mut Brush, c: Pos2, k: &Still, s: &Style) {
    if !still_layer(b, c, k, s) {
        still_vectors(b, c, k, s);
    }
}

fn still_vectors(b: &mut Brush, c: Pos2, k: &Still, s: &Style) {
    let dark = shade(&s.t);
    let at = c + Vec2::new(0.0, k.drop);
    b.circle(
        at,
        k.shadow,
        Fill::Solid(with_alpha(dark, k.shades.1 * 0.5)),
    );
    b.circle(
        at,
        k.shadow * k.knee,
        Fill::Solid(with_alpha(dark, k.shades.1 * 0.75)),
    );
    if let Some((r, line, lip)) = k.socket {
        b.circle_stroke(c, r, k.lines.0, line);
        let (a, z) = (25f32.to_radians(), 155f32.to_radians());
        b.arc(c, r + k.lines.0, a, z, k.lines.1, lip, false);
    }
    let [hi, up, down, lo] = k.stops;
    b.circle(
        c,
        k.body,
        Fill::Stops(&[(0.0, hi), (0.5, up), (0.5, down), (1.0, lo)]),
    );
    let (r, w, col) = k.edge;
    b.circle_stroke(c, r, w, col);
}

/// A token's colour as tiny-skia's, its alpha its strength.
fn ts(c: Color32) -> tiny_skia::Color {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    tiny_skia::Color::from_rgba8(r, g, b, a)
}

fn still_layer(b: &mut Brush, c: Pos2, k: &Still, s: &Style) -> bool {
    use tiny_skia::{
        FillRule, GradientStop, LinearGradient, Paint, PathBuilder, Point, RadialGradient, Shader,
        SpreadMode, Stroke, Transform,
    };
    let ppp = b.ppp();
    let dark = shade(&s.t);
    let reach = k
        .socket
        .map_or(0.0, |(r, ..)| r + k.lines.0 + k.lines.1)
        .max(k.drop + k.shadow)
        + 1.0;
    let side = (reach * 2.0 * ppp).ceil() as usize + 4;
    let half = side as f32 * 0.5;
    let (cx, cy) = (c.x * ppp, c.y * ppp);
    // The quad on the pixel grid, the centre's fraction drawn into the layer (to a quarter
    // pixel), so nothing is resampled (as `knob_slate::crisp_layer`).
    let (x0, y0) = ((cx - half).floor(), (cy - half).floor());
    let quarter = |v: f32| (v * 4.0).round() * 0.25;
    let (ox, oy) = (quarter(cx - x0), quarter(cy - y0));
    let (socket, lip) = k
        .socket
        .map_or((Color32::TRANSPARENT, Color32::TRANSPARENT), |x| (x.1, x.2));
    let [hi, up, down, lo] = k.stops;
    let key = cache::key((
        "desk-calm",
        side,
        (k.body * ppp).to_bits(),
        (k.shadow * ppp).to_bits(),
        (k.lines.0 * ppp).to_bits(),
        (ox.to_bits(), oy.to_bits()),
        [dark, k.edge.2, socket, lip, hi, up, down, lo].map(cache::ckey),
    ));
    let k = *k;
    let uv = b.layer(key, side, side, |pix| {
        let id = Transform::identity();
        let disc = |pix: &mut tiny_skia::Pixmap, y: f32, r: f32, shader: Shader| {
            if let Some(path) = PathBuilder::from_circle(ox, y, r.max(0.5)) {
                let p = Paint {
                    shader,
                    anti_alias: true,
                    ..Default::default()
                };
                pix.fill_path(&path, &p, FillRule::Winding, id, None);
            }
        };
        let arc = |pix: &mut tiny_skia::Pixmap, r: f32, span: (f32, f32), w: f32, col: Color32| {
            let mut pb = PathBuilder::new();
            let n = 96;
            for i in 0..=n {
                let a = span.0 + (span.1 - span.0) * i as f32 / n as f32;
                let (x, y) = (ox + r * a.cos(), oy + r * a.sin());
                if i == 0 {
                    pb.move_to(x, y);
                } else {
                    pb.line_to(x, y);
                }
            }
            if let Some(path) = pb.finish() {
                let mut p = Paint::default();
                p.set_color(ts(col));
                p.anti_alias = true;
                let stroke = Stroke {
                    width: w,
                    ..Default::default()
                };
                pix.stroke_path(&path, &p, &stroke, id, None);
            }
        };
        let turn = (0.0, std::f32::consts::TAU);
        let (sy, sr) = (oy + k.drop * ppp, k.shadow * ppp);
        if let Some(g) = RadialGradient::new(
            Point::from_xy(ox, sy),
            0.0,
            Point::from_xy(ox, sy),
            sr,
            vec![
                GradientStop::new(0.0, ts(with_alpha(dark, k.shades.0))),
                GradientStop::new(k.knee, ts(with_alpha(dark, k.shades.1))),
                GradientStop::new(1.0, ts(with_alpha(dark, 0.0))),
            ],
            SpreadMode::Pad,
            id,
        ) {
            disc(pix, sy, sr, g);
        }
        if let Some((r, line, lip)) = k.socket {
            arc(pix, r * ppp, turn, k.lines.0 * ppp, line);
            let span = (25f32.to_radians(), 155f32.to_radians());
            arc(pix, (r + k.lines.0) * ppp, span, k.lines.1 * ppp, lip);
        }
        let rb = k.body * ppp;
        if let Some(g) = LinearGradient::new(
            Point::from_xy(ox, oy - rb),
            Point::from_xy(ox, oy + rb),
            vec![
                GradientStop::new(0.0, ts(hi)),
                GradientStop::new(0.5, ts(up)),
                GradientStop::new(0.5, ts(down)),
                GradientStop::new(1.0, ts(lo)),
            ],
            SpreadMode::Pad,
            id,
        ) {
            disc(pix, oy, rb, g);
        }
        let (er, ew, col) = k.edge;
        arc(pix, er * ppp, turn, ew * ppp, col);
    });
    let Some(uv) = uv else {
        return false;
    };
    let rect = Rect::from_min_size(
        Pos2::new(x0 / ppp, y0 / ppp),
        Vec2::splat(side as f32 / ppp),
    );
    b.layer_quad(rect, uv, 1.0);
    true
}

/// A body's light, as the boards draw it: the body's colour, `top` of white at its crown
/// and `foot` of black at its foot; under the hand `lift` more white over its upper half.
fn lit(body: Color32, top: f32, foot: f32, lift: f32) -> [Color32; 4] {
    let [black, white] = EXTREMES;
    [
        mix(body, white, top + lift),
        mix(body, white, lift * 0.5),
        body,
        mix(body, black, foot),
    ]
}

/// The value's light on a knob: from its default to its value, when they part.
fn span(look: &KnobLook<'_>) -> Option<(f32, f32)> {
    let (v, d) = (look.value.clamp(0.0, 1.0), look.default.clamp(0.0, 1.0));
    ((v - d).abs() > 0.002).then(|| (angle(d.min(v)), angle(d.max(v))))
}

/// A modulator's swing and where it has the value now, riding radius `r`.
fn swing(b: &mut Brush, c: Pos2, look: &KnobLook<'_>, r: f32, w: f32, col: Color32) {
    let v = look.value.clamp(0.0, 1.0);
    for (depth, _) in look.rings {
        let (a, z) = (v.min(v + depth), v.max(v + depth));
        let (a, z) = (a.clamp(0.0, 1.0), z.clamp(0.0, 1.0));
        if z - a > 0.002 {
            b.arc(c, r, angle(a), angle(z), w, col, true);
        }
    }
    if let Some(l) = look.live {
        let at = c + Vec2::angled(angle(l.clamp(0.0, 1.0))) * r;
        b.circle(at, w * 1.15, Fill::Solid(col));
    }
}

/// The desk's calm knob centred on `c`, its body `r` points in radius at 100 % (14 on a
/// wide strip, 10 on a compact one), `s` the view's style, driven by `d`.
pub fn paint(
    b: &mut Brush,
    c: Pos2,
    s: &Style,
    r: f32,
    st: State,
    look: &KnobLook<'_>,
    d: Drivers,
) {
    let c = Pos2::new(b.snap(c.x), b.snap(c.y));
    let t = &s.t;
    let desk: &Desk = &desk_tokens::of(t);
    let hot = (st.hovered || st.active) && !st.disabled;
    let k = s.k;
    let (br, rs) = (r * k, (r + gap(r)) * k);
    b.register(
        Rect::from_center_size(c, Vec2::splat(2.0 * rs)),
        "knob_calm",
        TOKENS,
        &[],
    );
    let (socket, body, edge) = if st.disabled {
        (
            desk.socket_disabled,
            [desk.knob_body_disabled; 4],
            desk.knob_edge_disabled,
        )
    } else {
        let lift = if hot { 0.06 } else { 0.0 };
        (
            desk.socket,
            lit(desk.knob_body, 0.07, 0.14, lift),
            desk.knob_edge,
        )
    };
    let px = b.px();
    still(
        b,
        c,
        &Still {
            body: br,
            drop: 2.0 * k,
            shadow: br + 1.6 * k,
            shades: (0.42, 0.34),
            knee: 0.72,
            stops: body,
            edge: (br - 0.45 * k, (0.9 * k).max(px), edge),
            socket: Some((rs, socket, desk.socket_lip)),
            lines: ((1.0 * k).max(px), (0.8 * k).max(px)),
        },
        s,
    );
    if hot {
        let (a, z) = (angle(0.0), angle(1.0));
        b.arc(c, rs, a, z, (1.0 * k).max(px), desk.track_hover, false);
    }
    let auto = d.clip && !st.disabled;
    if let Some((a, z)) = span(look).filter(|_| !st.disabled) {
        if st.active {
            let halo = if t.selection_tint.a() == 0 {
                with_alpha(t.highlight, 0.18)
            } else {
                t.selection_tint
            };
            b.arc(c, rs - 0.5 * k, a, z, 4.0 * k, halo, true);
        }
        let col = if auto { desk.arc_auto } else { desk.arc };
        b.arc(c, rs, a, z, 2.0 * k, col, false);
    }
    if !st.disabled {
        swing(b, c, look, rs + 2.6 * k, 1.4 * k, desk.modulated);
    }
    // Automated and held: where the clip had it, a tick across the socket line.
    if let Some(h) = super::automate::current_held_clip().filter(|_| auto && st.active) {
        let dir = Vec2::angled(angle(h.clamp(0.0, 1.0)));
        b.segment(
            c + dir * (rs - 2.0 * k),
            c + dir * (rs + 2.0 * k),
            1.5 * k,
            desk.arc_auto,
            true,
        );
    }
    let ink = if st.disabled {
        desk.pointer_disabled
    } else if auto && !st.active {
        desk.pointer_auto
    } else if hot {
        desk.pointer_hot
    } else {
        desk.pointer_rest
    };
    let dir = Vec2::angled(angle(look.value.clamp(0.0, 1.0)));
    b.segment(
        c + dir * (br * 0.48),
        c + dir * (br * 0.80),
        1.7 * k,
        ink,
        true,
    );
    if st.focused {
        b.circle_stroke(c, rs + 2.0 * k, px, with_alpha(t.focus, 0.85));
    }
    // The signs of what drives it, as the kit's small knob wears them: a dot at six o'clock.
    let (sign_r, sign_h) = (rs + 2.1 * k, 3.0 * k);
    drive_sign::knob_signs(b, c, (sign_r, k, br), sign_h, true, d, s);
    let cap_r = br * 0.80 + 0.85 * k + 1.5 * s.k;
    super::automate::note_painted(Painted::Knob {
        c,
        groove_r: sign_r,
        ring: 2.0 * k,
        cap_r,
        ptr: 1.7 * k,
        p0: br * 0.48 / cap_r,
        sign_h,
        value: look.value.clamp(0.0, 1.0),
        from: look.default.clamp(0.0, 1.0),
        mini: true,
        drew: d,
    });
}

/// The plain mini knob centred on `c`, its body `r` points in radius at 100 % (8.5 in the
/// rack's 20-pt cell), on `ground`, driven by `d`.
#[allow(clippy::too_many_arguments)]
pub fn paint_mini(
    b: &mut Brush,
    c: Pos2,
    s: &Style,
    r: f32,
    ground: Ground,
    st: State,
    look: &KnobLook<'_>,
    d: Drivers,
) {
    let c = Pos2::new(b.snap(c.x), b.snap(c.y));
    let t = &s.t;
    let desk: &Desk = &desk_tokens::of(t);
    let hot = (st.hovered || st.active) && !st.disabled;
    // The boards' lines are for a body of 8.5; a smaller one's are as much smaller.
    let k = s.k * (r / 8.5);
    let br = 8.5 * k;
    b.register(
        Rect::from_center_size(c, Vec2::splat(2.0 * br)),
        "knob_mini_calm",
        TOKENS,
        &[Some(match ground {
            Ground::Panel => Tok::Panel,
            Ground::Strip => Tok::Strip,
        })],
    );
    let (body, hover, off, ink) = match ground {
        Ground::Panel => (
            desk.mini_panel_body,
            desk.mini_panel_arc_hover,
            desk.mini_panel_disabled,
            desk.mini_panel_pointer,
        ),
        Ground::Strip => (
            desk.mini_strip_body,
            desk.mini_strip_arc_hover,
            desk.mini_strip_disabled,
            desk.mini_strip_pointer,
        ),
    };
    let stops = if st.disabled {
        [off; 4]
    } else {
        lit(body, 0.06, 0.18, if hot { 0.06 } else { 0.0 })
    };
    let px = b.px();
    still(
        b,
        c,
        &Still {
            body: br,
            drop: 1.6 * k,
            shadow: br + 1.2 * k,
            shades: (0.50, 0.38),
            knee: 0.7,
            stops,
            edge: (br - 0.4 * k, (0.8 * k).max(px), desk.mini_edge),
            socket: None,
            lines: (0.0, 0.0),
        },
        s,
    );
    let auto = d.clip && !st.disabled;
    let arc_r = br + 2.3 * k;
    let lit_arc = if st.disabled {
        None
    } else if st.active {
        Some(desk.mini_arc)
    } else if auto {
        Some(desk.mini_arc_auto)
    } else {
        hot.then_some(hover)
    };
    if let (Some(col), Some((a, z))) = (lit_arc, span(look)) {
        b.arc(c, arc_r, a, z, (1.4 * k).max(px), col, false);
    }
    if !st.disabled {
        swing(b, c, look, arc_r, (1.4 * k).max(px), desk.modulated);
    }
    let ink = if st.disabled {
        t.disabled
    } else if auto && !st.active {
        desk.pointer_auto
    } else {
        ink
    };
    let dir = Vec2::angled(angle(look.value.clamp(0.0, 1.0)));
    let ptr = 1.8 * k;
    b.segment(c + dir * (br * 0.38), c + dir * (br * 0.86), ptr, ink, true);
    if st.focused {
        b.circle_stroke(c, br + 2.0 * k, px, with_alpha(t.focus, 0.85));
    }
    // A sign the caller asks for after the knob (`automate::signs`) lands on this one's
    // own lines: the arc outside the body, the pointer, a dot at six o'clock.
    let cap_r = br * 0.86 + ptr * 0.5 + s.s(1.5);
    let sign_h = 3.0 * k;
    drive_sign::knob_signs(b, c, (arc_r, k, br), sign_h, true, d, s);
    super::automate::note_painted(Painted::Knob {
        c,
        groove_r: arc_r,
        ring: (1.4 * k).max(px),
        cap_r,
        ptr,
        p0: br * 0.38 / cap_r,
        sign_h,
        value: look.value.clamp(0.0, 1.0),
        from: look.default.clamp(0.0, 1.0),
        mini: true,
        drew: d,
    });
}
