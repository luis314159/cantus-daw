//! The knob in a recessed family (round 39, `des-controls`' knob sheet, owner-approved):
//! a 270° groove (the scale) with the value arc on it, a gap, a cap lit from above with one
//! pointer. The groove's open quarter at the bottom is where a driven value shows its sign.
//!
//! | kit size | where | D | groove | gap | cap Ø | pointer | sign |
//! |---|---|---|---|---|---|---|---|
//! | Mini | strips, inline rows (the sheet's S) | 20 | 1.5 | 1 | 15 | 2 | dot 4 |
//! | S | narrow rows | 28 | 2 | 3 | 18 | 2 | 6 |
//! | M | panels, inspector, effects | 32 | 2 | 3 | 22 | 2 | 6 |
//! | L | an editor's main controls | 52 | 3 | 4 | 38 | 2.5 | 8 |
//! | XL | one per device | 76 | 4 | 5 | 58 | 3 | 10 |
//!
//! (Sizes in points at 100 %; the kit's allocation per size is unchanged, the drawing sits
//! centred in it.) The cap — its shadow, its rim, the radial light and the crescent — is
//! rasterised once per size and theme into the layer atlas (ADR 0108 §2, as the round-37
//! bodies were); the groove, the arcs and the pointer are vectors.

use super::automate::Drivers;
use super::brush::{Brush, Fill};
use super::color::{mix, opaque, with_alpha};
use super::drive_sign::{self, Painted};
use super::knob::{angle, KnobLook, KnobSize};
use super::{cache, State, Style, Tok};
use egui::{Color32, Pos2, Rect, Vec2};

/// The tokens a Slate knob paints with (for inspect mode).
pub const TOKENS: &[Tok] = &[
    Tok::Well,
    Tok::InnerShadow,
    Tok::Text,
    Tok::TextDim,
    Tok::Placeholder,
    Tok::Disabled,
    Tok::Focus,
    Tok::KnobCapHi,
    Tok::KnobCapMid,
    Tok::KnobCapLo,
    Tok::Drop,
    Tok::Auto,
    Tok::Modulated,
];

/// A knob's measures in points at 100 % (`des-controls`' `KNOB` table).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Geo {
    pub d: f32,
    pub ring: f32,
    pub gap: f32,
    pub ptr: f32,
    /// Where the pointer starts, a fraction of the cap's radius.
    pub p0: f32,
    /// The sign's height (the small knob's dot's diameter).
    pub sign: f32,
    /// The focus ring's distance outside the knob.
    pub focus: f32,
}

/// r45:polish — BACKLOG §6l.G item 45 (the owner, 2026-12-05: the ring of light reads as a
/// smudge in the light themes): how the lit arc is drawn on a **light** theme. `0` as it was
/// (two wide translucent strokes, ×3.2 and ×2.0 at 10 % and 20 %, round 43); `1` crisp (one
/// tight halo, ×1.6 at 14 %, the arc held at 3:1 on its strip). The dark themes are drawn as
/// before in both. The shots take `--ring=glow|crisp` for the owner's mock-up; his choice
/// becomes the default.
pub static LIGHT_RING: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// r45:polish — the light ring's *Crisp* on this theme: a light theme and the setting on.
/// (`2`: crisp in the dark themes too — only the owner's mock-up shows it, `--ring=crisp-all`;
/// the dark themes are not changed without his word.)
fn crisp_on(t: &super::tokens::Tokens) -> bool {
    match LIGHT_RING.load(std::sync::atomic::Ordering::Relaxed) {
        1 => !t.dark,
        2 => true,
        _ => false,
    }
}

/// r45:polish — the crisp knob's outline: a defined edge at 3:1 on the strip and the panel
/// round it (the owner, 2026-12-05: on a pale strip the whole sphere read as a blur — its
/// soft dish, its four halo rings, no edge).
fn crisp_edge(t: &super::tokens::Tokens) -> Color32 {
    // (A quiet ink, just reaching 3:1: the owner found a heavy ring "muy marcado".)
    super::color::ensure_contrast_all(mix(t.cap_lo, t.text, 0.2), &[t.strip, t.panel], 3.0)
}

/// r45:polish — how quiet the crisp knob's hairline is, as its contrast on the strip: 1.6,
/// 1.9 or 2.2:1 (`0`, `1`, `2`; the owner's mock-up shows the three, `--hairline=`).
pub static HAIRLINE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(1);

/// r45:polish — the hairline round the light's track: a quiet ink a step off the strip,
/// towards the text (darker on a light strip), at `HAIRLINE`'s contrast.
fn hairline_ink(t: &super::tokens::Tokens) -> Color32 {
    let ratio =
        [1.6, 1.9, 2.2][usize::from(HAIRLINE.load(std::sync::atomic::Ordering::Relaxed).min(2))];
    super::color::ensure_contrast(mix(t.strip, t.text, 0.05), t.strip, ratio)
}

/// r45:polish — the sphere drawn crisp on a light theme: its body lit from above as the kit
/// draws it, no soft spot, a defined outline; one tight shadow under it, no dish nor halo.
fn crisp_body(b: &mut Brush, c: Pos2, r: f32, s: &Style, st: State) {
    let t = &s.t;
    let k = s.k;
    let px = b.px();
    let lift = |x: Color32| {
        if st.hovered || st.active {
            mix(x, t.light, 0.06)
        } else {
            x
        }
    };
    b.circle(
        c + Vec2::new(0.0, 0.9 * k),
        r + 0.7 * k,
        Fill::Solid(with_alpha(opaque(t.inner_shadow), 0.24)),
    );
    b.circle(
        c,
        r,
        Fill::Stops(&[
            (0.0, lift(t.cap_hi)),
            (0.5, lift(t.cap_mid)),
            (1.0, lift(t.cap_lo)),
        ]),
    );
    let w = (0.8 * k).max(px);
    b.circle_stroke(c, r - w * 0.5, w, crisp_edge(t));
}

/// The lit arc's glow layers on this theme: `(width ×, alpha)`, and the arc's floor on its
/// strip (`None`: as the theme gives it).
fn ring_glow(t: &super::tokens::Tokens) -> (&'static [(f32, f32)], Option<f32>) {
    let crisp = !t.dark && LIGHT_RING.load(std::sync::atomic::Ordering::Relaxed) == 1;
    if crisp {
        (&[(1.6, 0.14)], Some(3.0))
    } else {
        (&[(3.2, 0.10), (2.0, 0.20)], None)
    }
}

pub fn geo(size: KnobSize) -> Geo {
    let g = |d, ring, gap, ptr, p0, sign, focus| Geo {
        d,
        ring,
        gap,
        ptr,
        p0,
        sign,
        focus,
    };
    match size {
        // Round 43 (the owner, beside FL's rack: "difuminados, sin detalle"): a finer groove
        // closer in, so the cap is the knob (15 of 20, was 12) and its pointer a clear line.
        KnobSize::Mini => g(20.0, 1.5, 1.0, 2.0, 0.12, 4.0, 2.0),
        KnobSize::S => g(28.0, 2.0, 3.0, 2.0, 0.28, 6.0, 2.0),
        KnobSize::M => g(32.0, 2.0, 3.0, 2.0, 0.28, 6.0, 2.0),
        KnobSize::L => g(52.0, 3.0, 4.0, 2.5, 0.34, 8.0, 3.0),
        KnobSize::XL => g(76.0, 4.0, 5.0, 3.0, 0.34, 10.0, 3.0),
    }
}

/// A knob whose default sits in the middle of its travel is bipolar: its arc runs from the
/// top.
pub fn bipolar(look: &KnobLook<'_>) -> bool {
    (look.default - 0.5).abs() < 0.01
}

/// The value arc's colour in `st`, driven by `d`.
pub fn arc_color(s: &Style, st: State, d: Drivers) -> Color32 {
    let t = &s.t;
    if st.disabled {
        t.disabled
    } else if st.active {
        t.focus
    } else if d.clip {
        t.auto
    } else if st.focused {
        t.text
    } else if st.hovered {
        mix(t.text_dim, t.text, 0.6)
    } else {
        mix(t.text_dim, t.placeholder, 0.25)
    }
}

/// The groove: the well (Night), a well a step toward its edge (Paper).
pub fn groove_color(s: &Style) -> Color32 {
    if s.t.dark {
        s.t.well
    } else {
        mix(s.t.well, opaque(s.t.inner_shadow), 0.55)
    }
}

/// The mixer's knobs (round 43, `polish`: the owner chose among five designs drawn for the
/// desk — "hazlo configurable, pon grafito con luz por default, y las sombras de la
/// perilla como las de FL Studio"). A setting of the appearance, like the fader's cap; the
/// desk asks for its design before each knob ([`desk_next`]), the kit's other knobs are
/// untouched.
#[derive(
    Copy, Clone, Debug, Default, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
)]
pub enum DeskKnob {
    /// A graphite cap, its value's arc lit and glowing in the accent.
    Graphite,
    /// A silver machined cap, a dark pointer, the arc in the accent.
    Silver,
    /// A dark console knob with a cap insert in the track's colour, a white pointer.
    Console,
    /// An octagonal stone in the theme's blue, a gold pointer and arc.
    Lapis,
    /// A plain sphere in its socket, as FL's (round 43, the look plan), its value a ring of
    /// light round it, a short light pointer. **The default** since 2026-11-30 (the owner:
    /// "plata + calma + esfera"; serialised `Flat`, its name before).
    #[default]
    Flat,
}

impl DeskKnob {
    pub const ALL: [DeskKnob; 5] = [
        DeskKnob::Flat,
        DeskKnob::Graphite,
        DeskKnob::Silver,
        DeskKnob::Console,
        DeskKnob::Lapis,
    ];

    /// Its name's i18n key.
    pub fn name_key(self) -> &'static str {
        match self {
            DeskKnob::Graphite => "kit.knob.graphite",
            DeskKnob::Silver => "kit.knob.silver",
            DeskKnob::Console => "kit.knob.console",
            DeskKnob::Lapis => "kit.knob.lapis",
            DeskKnob::Flat => "kit.knob.flat",
        }
    }
}

static DESK: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// The design the mixer's knobs wear from now on (set from the appearance when it applies).
pub fn set_desk(d: DeskKnob) {
    let v = DeskKnob::ALL.iter().position(|x| *x == d).unwrap_or(0) as u8;
    DESK.store(v, std::sync::atomic::Ordering::Relaxed);
}

/// The design the mixer's knobs wear.
pub fn desk() -> DeskKnob {
    let v = DESK.load(std::sync::atomic::Ordering::Relaxed) as usize;
    DeskKnob::ALL.get(v).copied().unwrap_or_default()
}

thread_local! {
    static NEXT_DESK: std::cell::Cell<Option<(DeskKnob, Option<Color32>)>> =
        const { std::cell::Cell::new(None) };
}

/// The next knob painted on this thread is a mixer's, in design `d` (`hue`: its strip's
/// colour, Console's insert). The knob painted takes it.
pub fn desk_next(d: DeskKnob, hue: Option<Color32>) {
    NEXT_DESK.with(|c| c.set(Some((d, hue))));
}

/// The design of the knob being painted (and forget it).
pub fn take_desk() -> Option<(DeskKnob, Option<Color32>)> {
    NEXT_DESK.with(|c| c.take())
}

/// FL's shadow (the owner: "salen muy bonitas"): the knob sunk in a soft dark halo on the
/// strip, deepest just under the cap, a little low as the light comes from above.
fn halo(b: &mut Brush, c: Pos2, cap_r: f32, s: &Style) {
    let k = s.k;
    let dark = opaque(s.t.inner_shadow);
    let at = c + Vec2::new(0.0, 1.2 * k);
    for (grow, a) in [(3.4, 0.10), (2.4, 0.16), (1.4, 0.24), (0.6, 0.34)] {
        b.circle(at, cap_r + grow * k, Fill::Solid(with_alpha(dark, a)));
    }
}

/// The socket's rim round a mixer's knob, as FL's: its lower lip catching the light, its
/// upper edge in shade.
fn socket_rim(b: &mut Brush, c: Pos2, r: f32, s: &Style) {
    use std::f32::consts::PI;
    let px = b.px();
    b.arc(
        c,
        r,
        PI * 0.18,
        PI * 0.82,
        px,
        with_alpha(s.t.light, 0.16),
        false,
    );
    b.arc(
        c,
        r,
        PI * 1.18,
        PI * 1.82,
        px,
        with_alpha(opaque(s.t.inner_shadow), 0.45),
        false,
    );
}

/// The sphere's body (the desk's Flat knob, round 43): lit from above — its cap stops top
/// to bottom —, a soft light high on its left, its edge drawn in shade and its upper rim
/// catching the light; a touch lighter under the hand.
fn sphere_body(b: &mut Brush, c: Pos2, r: f32, s: &Style, st: State) {
    use std::f32::consts::PI;
    let t = &s.t;
    let lift = |x: Color32| {
        if st.hovered || st.active {
            mix(x, t.light, 0.06)
        } else {
            x
        }
    };
    let px = b.px();
    let dark = opaque(t.inner_shadow);
    b.circle(c, r + px, Fill::Solid(with_alpha(dark, 0.85)));
    b.circle(
        c,
        r,
        Fill::Stops(&[
            (0.0, lift(t.cap_hi)),
            (0.5, lift(t.cap_mid)),
            (1.0, lift(t.cap_lo)),
        ]),
    );
    // The light's soft spot, high and to the left.
    let spot = c + Vec2::new(-0.26 * r, -0.34 * r);
    for (share, a) in [(0.52, 0.05), (0.34, 0.06), (0.18, 0.07)] {
        b.circle(spot, r * share, Fill::Solid(with_alpha(t.light, a)));
    }
    b.arc(
        c,
        r - 0.5 * px,
        PI * 1.12,
        PI * 1.88,
        px,
        with_alpha(t.light, 0.20),
        false,
    );
}

/// The sphere's still parts — its socket's dish, FL's halo, the socket's rim, the ring's
/// dark track and the lit body — rasterised once into the layer atlas for a size, a theme
/// and a state, drawn as one quad. `false` when the atlas has no room (the vectors then).
fn sphere_layer(b: &mut Brush, c: Pos2, r_out: f32, s: &Style, st: State) -> bool {
    use tiny_skia::{
        FillRule, GradientStop, LinearGradient, Paint, PathBuilder, Point, RadialGradient, Shader,
        SpreadMode, Stroke, Transform,
    };
    let t = &s.t;
    let k = s.k;
    let ppp = b.ppp();
    let hot = st.hovered || st.active;
    let dish = r_out + 2.9 * k;
    let side = ((dish + 2.0 * k) * 2.0 * ppp).ceil() as usize + 2;
    let dark = opaque(t.inner_shadow);
    let lift = |x: Color32| if hot { mix(x, t.light, 0.06) } else { x };
    let (hi, mid, lo) = (lift(t.cap_hi), lift(t.cap_mid), lift(t.cap_lo));
    let key = cache::key((
        "desk-sphere",
        side,
        (r_out * ppp).to_bits(),
        (k * ppp).to_bits(),
        [dark, t.light, hi, mid, lo].map(cache::ckey),
    ));
    let uv = b.layer(key, side, side, |pix| {
        let d = k * ppp;
        let o = side as f32 * 0.5;
        let id = Transform::identity();
        let disc = |pix: &mut tiny_skia::Pixmap, cy: f32, rad: f32, sh: Shader| {
            if let Some(path) = PathBuilder::from_circle(o, cy, rad.max(0.5)) {
                let p = Paint {
                    shader: sh,
                    anti_alias: true,
                    ..Default::default()
                };
                pix.fill_path(&path, &p, FillRule::Winding, id, None);
            }
        };
        let arc = |pix: &mut tiny_skia::Pixmap, rr: f32, a0: f32, a1: f32, w: f32, col: Color32| {
            let mut pb = PathBuilder::new();
            let n = 40;
            for i in 0..=n {
                let a = a0 + (a1 - a0) * i as f32 / n as f32;
                let (x, y) = (o + rr * a.cos(), o + rr * a.sin());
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
                    line_cap: tiny_skia::LineCap::Round,
                    ..Default::default()
                };
                pix.stroke_path(&path, &p, &stroke, id, None);
            }
        };
        let solid = |c: Color32, a: f32| Shader::SolidColor(ts(with_alpha(c, a)));
        use std::f32::consts::PI;
        // The dish, deepest round the knob; FL's halo, a little low.
        let dish_px = dish * ppp;
        let r_px = r_out * ppp;
        disc(pix, o, dish_px, solid(dark, 0.30));
        disc(pix, o, dish_px - 1.2 * d, solid(dark, 0.16));
        for (grow, a) in [(3.4, 0.10), (2.4, 0.16), (1.4, 0.24), (0.6, 0.34)] {
            disc(pix, o + 1.2 * d, r_px - 1.5 * d + grow * d, solid(dark, a));
        }
        // The socket's rim: its lower lip in light, its upper edge in shade.
        arc(
            pix,
            dish_px,
            PI * 0.18,
            PI * 0.82,
            ppp,
            with_alpha(t.light, 0.16),
        );
        arc(
            pix,
            dish_px,
            PI * 1.18,
            PI * 1.82,
            ppp,
            with_alpha(dark, 0.45),
        );
        // The ring's dark track.
        let ring_px = r_px + 1.5 * d;
        arc(
            pix,
            ring_px,
            angle(0.0),
            angle(1.0),
            (1.5 * d).max(1.0),
            with_alpha(dark, 0.55),
        );
        // The body: its edge in shade, lit from above, a soft spot high on its left, its
        // upper rim catching the light.
        let rb = r_px - 0.6 * d;
        disc(pix, o, rb + ppp, solid(dark, 0.85));
        if let Some(g) = LinearGradient::new(
            Point::from_xy(o, o - rb),
            Point::from_xy(o, o + rb),
            vec![
                GradientStop::new(0.0, ts(hi)),
                GradientStop::new(0.5, ts(mid)),
                GradientStop::new(1.0, ts(lo)),
            ],
            SpreadMode::Pad,
            id,
        ) {
            disc(pix, o, rb, g);
        }
        if let Some(g) = RadialGradient::new(
            Point::from_xy(o - 0.26 * rb, o - 0.34 * rb),
            0.0,
            Point::from_xy(o - 0.26 * rb, o - 0.34 * rb),
            0.55 * rb,
            vec![
                GradientStop::new(0.0, ts(with_alpha(t.light, 0.16))),
                GradientStop::new(1.0, ts(with_alpha(t.light, 0.0))),
            ],
            SpreadMode::Pad,
            id,
        ) {
            disc(pix, o, rb, g);
        }
        arc(
            pix,
            rb - 0.5 * ppp,
            PI * 1.12,
            PI * 1.88,
            ppp,
            with_alpha(t.light, 0.20),
        );
    });
    let Some(uv) = uv else {
        return false;
    };
    let half = side as f32 / ppp * 0.5;
    let rect = Rect::from_min_max(c - Vec2::splat(half), c + Vec2::splat(half));
    b.layer_quad(rect, uv, 1.0);
    true
}

/// Paint a Slate knob centred on `c`, driven by `d`.
pub fn paint(b: &mut Brush, c: Pos2, s: &Style, st: State, look: &KnobLook<'_>, d: Drivers) {
    let t = &s.t;
    let g = geo(look.size);
    let k = s.k;
    let ring = (g.ring * k / b.px()).round().max(1.0) * b.px();
    let r_out = g.d * k * 0.5;
    let groove_r = r_out - ring * 0.5;
    let cap_r = r_out - ring - g.gap * k;
    let mini = look.size == KnobSize::Mini;
    b.register(
        Rect::from_center_size(c, Vec2::splat(g.d * k)),
        "knob",
        TOKENS,
        &[],
    );
    let v = look.value.clamp(0.0, 1.0);
    let bip = bipolar(look);
    let from = if bip { 0.5 } else { 0.0 };
    // The groove, the bipolar notch and the cap: one cached layer (static for a size, a
    // theme and a state), the value's arc and pointer vectors over it.
    let steps = super::knob::take_stepping();
    let desk = take_desk();
    let groove = Groove {
        r: groove_r,
        ring,
        notch: bip,
    };
    // FL's shadow round a mixer's knob: in the cap's cached layer for a round cap (no
    // triangle more, `slate_budget`), as vectors for the two designs that draw no round cap.
    let sunk = desk.is_some() && !st.disabled;
    // r45:polish — the sphere crisp on a light theme by the setting (item 45): vectors, no
    // cached soft layer.
    let crisp = matches!(desk, Some((DeskKnob::Flat, _))) && crisp_on(t);
    // The sphere's still parts in one cached layer (no triangle more, `slate_budget`).
    let rasterized = sunk
        && !crisp
        && steps.is_none()
        && matches!(desk, Some((DeskKnob::Flat, _)))
        && sphere_layer(b, c, r_out, s, st);
    // (Crisp: its body, outline and one shadow are `crisp_body`'s.)
    if !crisp && sunk && !rasterized && matches!(desk, Some((DeskKnob::Flat, _))) {
        // The sphere sits in a socket, as FL's: a dish a little darker than the strip,
        // deepest round the knob, its lower lip catching the light.
        let dark = opaque(t.inner_shadow);
        let dish = r_out + 2.9 * k;
        b.circle(c, dish, Fill::Solid(with_alpha(dark, 0.30)));
        b.circle(c, dish - 1.2 * k, Fill::Solid(with_alpha(dark, 0.16)));
        halo(b, c, cap_r, s);
        socket_rim(b, c, dish, s);
    } else if sunk && matches!(desk, Some((DeskKnob::Lapis, _))) {
        halo(b, c, cap_r, s);
        socket_rim(b, c, r_out + 0.8 * k, s);
    }
    // The sphere (Flat) draws its own ring of light round it, outside the sphere.
    let sphere = matches!(desk, Some((DeskKnob::Flat, _)));
    let ring_r = if sphere { r_out + 1.5 * k } else { groove_r };
    if let Some((DeskKnob::Flat | DeskKnob::Lapis, _)) = desk.filter(|_| steps.is_none()) {
        // No round cap: the groove as a vector, then the design's own body.
        if !sphere {
            b.arc(
                c,
                groove_r,
                angle(0.0),
                angle(1.0),
                ring,
                groove_color(s),
                true,
            );
        }
        if bip && !sphere {
            let (w, h) = (k.max(b.px()), 2.0 * k);
            let top = c.y - groove_r - ring * 0.5 - h;
            b.rect(
                Rect::from_min_size(Pos2::new(b.snap(c.x - w * 0.5), top), Vec2::new(w, h)),
                Fill::Solid(t.placeholder),
            );
        }
        match desk.map(|d| d.0) {
            Some(DeskKnob::Lapis) => lapis_body(b, c, cap_r, s, st),
            _ if rasterized => {}
            _ if crisp => crisp_body(b, c, r_out - 0.6 * k, s, st),
            _ => sphere_body(b, c, r_out - 0.6 * k, s, st),
        }
    } else if let Some(n) = steps {
        // Stepped (`des-controls`): a dot per detent on the groove's line, the chosen one
        // larger — ink 2 at rest, ink 1 under the hand, the accent held; then the cap.
        let chosen = (v * (n - 1) as f32).round() as u8;
        for i in 0..n {
            let at = c + Vec2::angled(angle(i as f32 / (n - 1) as f32)) * groove_r;
            let on = i == chosen;
            let col = if st.disabled {
                t.disabled
            } else if on && st.active {
                t.focus
            } else if on && st.hovered {
                t.text
            } else if on {
                t.text_dim
            } else {
                mix(t.toolbar, t.placeholder, 0.7)
            };
            let r = ring * if on { 0.75 } else { 0.5 };
            b.circle(at, r.max(b.px() * 0.75), Fill::Solid(col));
        }
        cap_with(b, c, cap_r, s, st, None, sunk);
    } else {
        cap_with(b, c, cap_r, s, st, Some(groove), sunk);
    }
    // Console: the cap insert in the track's colour (the metal when it has none).
    if let Some((DeskKnob::Console, hue)) = desk {
        let ins = hue.unwrap_or(t.fcap_mid);
        let ir = cap_r * 0.56;
        b.circle(
            c,
            ir,
            Fill::Stops(&[
                (0.0, super::color::shade(ins, 0.14)),
                (0.55, ins),
                (1.0, super::color::shade(ins, -0.14)),
            ]),
        );
        b.arc(
            c,
            ir - 0.5 * b.px(),
            angle(0.08),
            angle(0.42),
            b.px(),
            with_alpha(super::color::shade(ins, 0.32), 0.8),
            false,
        );
    }
    // A modulator's swing: a band a little wider than the groove, in its colour at 38 %.
    if !st.disabled {
        for (depth, _) in look.rings {
            let (a, z) = (v.min(v + depth), v.max(v + depth));
            let (a, z) = (a.clamp(0.0, 1.0), z.clamp(0.0, 1.0));
            if z - a > 0.002 {
                b.arc(
                    c,
                    ring_r,
                    angle(a),
                    angle(z),
                    ring + k,
                    with_alpha(t.modulated, 0.38),
                    false,
                );
            }
        }
    }
    let arc = arc_color(s, st, d);
    // Graphite: the lit arc glows into the groove round it.
    if matches!(desk, Some((DeskKnob::Graphite, _)))
        && steps.is_none()
        && !st.disabled
        && (v - from).abs() > 0.002
    {
        // r45:polish — the same choice as the sphere's ring (item 45) on a light theme.
        let glow: &[(f32, f32)] = if ring_glow(t).1.is_some() {
            &[(1.6, 0.16)]
        } else {
            &[(3.2, 0.12), (2.0, 0.22)]
        };
        for &(w, a) in glow {
            b.arc(
                c,
                groove_r,
                angle(from.min(v)),
                angle(from.max(v)),
                ring * w,
                with_alpha(arc, a),
                true,
            );
        }
    }
    if sphere && steps.is_none() && !st.disabled {
        // The ring of light (the owner, 2026-11-30: "una rueda de luz señalando el nivel,
        // FL Studio lo tiene"): its track a dark line in the socket, the value lit in the
        // accent with a soft glow, the bipolar centre a small notch.
        // r45:polish — Crisp (the owner: "algo muy fino que rodeara a donde está la luz, no tan
        // marcado"): the light's track where today's arc runs, hugging the body, as wide as
        // the arc; on its outer edge a hairline in a quiet ink a step off the strip — a guide,
        // decorative, under 3:1 by design (ADR 0175 §4's exception); the light fills the
        // track solid, square-ended, at 3:1.
        let w = (1.5 * k).max(b.px());
        if crisp {
            let lw = (0.8 * k).max(b.px());
            b.arc(
                c,
                ring_r + w * 0.5 + lw * 0.5,
                angle(0.0),
                angle(1.0),
                lw,
                hairline_ink(t),
                false,
            );
        }
        if !crisp && !rasterized {
            b.arc(
                c,
                ring_r,
                angle(0.0),
                angle(1.0),
                w,
                with_alpha(opaque(t.inner_shadow), 0.55),
                true,
            );
        }
        if (v - from).abs() > 0.002 {
            let (a, z) = (angle(from.min(v)), angle(from.max(v)));
            let (glow, floor) = if crisp {
                (&[][..], Some(3.0))
            } else {
                ring_glow(t)
            };
            let arc = match floor {
                Some(f) => super::color::ensure_contrast_all(arc, &[t.strip, t.panel], f),
                None => arc,
            };
            for &(grow, al) in glow {
                b.arc(c, ring_r, a, z, w * grow, with_alpha(arc, al), true);
            }
            // Crisp: square ends, so the light stops where the value does.
            b.arc(c, ring_r, a, z, w, arc, !crisp);
        }
        if bip {
            let at = c + Vec2::angled(angle(0.5)) * ring_r;
            b.circle(at, 0.9 * k, Fill::Solid(with_alpha(t.placeholder, 0.8)));
        }
    }
    if steps.is_none() && (v - from).abs() > 0.002 && !sphere {
        b.arc(
            c,
            groove_r,
            angle(from.min(v)),
            angle(from.max(v)),
            ring,
            arc,
            true,
        );
    }
    // Automated and held by the hand: a violet tick across the groove where the clip had it.
    if let Some(h) = super::automate::current_held_clip().filter(|_| d.clip && st.active) {
        let dir = Vec2::angled(angle(h.clamp(0.0, 1.0)));
        let w = if s.k * b.ppp() > 1.25 { 2.0 } else { 1.5 } * s.k;
        b.segment(
            c + dir * (groove_r - ring),
            c + dir * (groove_r + ring),
            w,
            t.auto,
            true,
        );
    }
    // Where the modulator has it now: a dot in its colour, knocked out of the panel.
    if let Some(l) = look.live.filter(|_| !st.disabled) {
        let at = c + Vec2::angled(angle(l)) * ring_r;
        b.circle(at, ring * 0.5 + k, Fill::Solid(t.panel));
        b.circle(at, ring * 0.5 + 0.5 * k, Fill::Solid(t.modulated));
    }
    // The pointer: from near the centre to just inside the rim.
    let ptr = g.ptr * k;
    let pc = if st.disabled {
        t.disabled
    } else if d.clip && !st.active {
        t.auto
    } else {
        t.text
    };
    let dir = Vec2::angled(angle(v));
    // Console's pointer starts at its insert's edge; Flat's is a dot.
    let p0_share = match desk {
        Some((DeskKnob::Console, _)) => 0.62,
        _ => g.p0,
    };
    let (p0, p1) = (
        c + dir * (cap_r * p0_share),
        c + dir * (cap_r - ptr * 0.5 - 1.5 * k),
    );
    if sphere {
        // A short line of light near the sphere's edge, set in a dark seat.
        let rr = r_out - 0.6 * k;
        let (a, z) = (c + dir * (rr * 0.50), c + dir * (rr * 0.84));
        let w = (1.3 * k).max(b.px());
        if crisp {
            // r45:polish — the pointer solid at 4.5:1 on every tone of the cap.
            let ink = super::color::ensure_contrast_all(pc, &[t.cap_hi, t.cap_mid, t.cap_lo], 4.5);
            b.segment(a, z, (1.6 * k).max(b.px()), ink, true);
        } else {
            b.segment(
                a,
                z,
                w + 2.0 * b.px(),
                with_alpha(opaque(t.inner_shadow), 0.55),
                true,
            );
            b.segment(a, z, w, with_alpha(pc, 0.92), true);
        }
    } else {
        // Round 43, `polish`: outlined in the rim, so it reads on the lit and the shaded side.
        if !st.disabled {
            b.segment(
                p0,
                p1,
                ptr + 2.0 * b.px(),
                with_alpha(opaque(t.inner_shadow), 0.7),
                true,
            );
        }
        b.segment(p0, p1, ptr, pc, true);
    }
    if st.focused {
        b.circle_stroke(
            c,
            r_out + g.focus * k + 0.5 * b.px(),
            b.px(),
            with_alpha(t.focus, 0.85),
        );
    }
    drive_sign::knob_signs(b, c, (groove_r, ring, cap_r), g.sign * k, mini, d, s);
    super::automate::note_painted(Painted::Knob {
        c,
        groove_r,
        ring,
        cap_r,
        ptr,
        p0: g.p0,
        sign_h: g.sign * k,
        value: v,
        from,
        mini,
        drew: d,
    });
}

/// Lapis's body: an octagon cut as a stone in the theme's blue — its upper facets lit,
/// the lower in shade, a table on its face, three flecks of gold (pyrite).
fn lapis_body(b: &mut Brush, c: Pos2, r: f32, s: &Style, st: State) {
    let t = &s.t;
    let k = s.k;
    let lift = |col: Color32| {
        if st.hovered && !st.disabled {
            mix(col, t.light, 0.10)
        } else {
            col
        }
    };
    let stone = |f: f32| lift(mix(t.highlight, opaque(t.inner_shadow), f));
    let pt = |rad: f32, i: usize| {
        let a = (22.5 + 45.0 * i as f32).to_radians();
        Pos2::new(c.x + rad * a.cos(), c.y + rad * a.sin())
    };
    let outer: Vec<Pos2> = (0..8).map(|i| pt(r, i)).collect();
    b.polygon(&outer, opaque(t.inner_shadow));
    let edge: Vec<Pos2> = (0..8).map(|i| pt(r - 0.8 * k, i)).collect();
    let table: Vec<Pos2> = (0..8).map(|i| pt(r * 0.60, i)).collect();
    for i in 0..8 {
        let j = (i + 1) % 8;
        // The facet's direction: lit from the upper left.
        let a = (22.5 + 45.0 * i as f32 + 22.5).to_radians();
        let lit = -a.sin() * 0.6 - a.cos() * 0.4;
        let col = if lit > 0.0 {
            mix(stone(0.42), t.light, 0.30 * lit)
        } else {
            mix(stone(0.42), opaque(t.inner_shadow), 0.45 * -lit)
        };
        b.polygon(&[edge[i], edge[j], table[j], table[i]], col);
    }
    b.polygon(&table, stone(0.30));
    let gold = t.meter_high;
    for (fx, fy) in [(-0.30, -0.22), (0.24, 0.08), (-0.04, 0.34)] {
        b.circle(
            Pos2::new(c.x + r * fx, c.y + r * fy),
            (0.55 * k).max(0.5),
            Fill::Solid(mix(gold, t.light, 0.3)),
        );
    }
}

/// A knob's groove, drawn with its cap: its radius and width, and the bipolar notch.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Groove {
    pub r: f32,
    pub ring: f32,
    pub notch: bool,
}

/// The top face's radius, a share of the cap's, where the cap is machined.
const TOP_FACE: f32 = 0.74;

/// The colours a cap is rasterised with.
#[derive(Copy, Clone)]
struct CapLook {
    groove: Color32,
    notch: Color32,
    /// The veil under the hand.
    veil: Option<Color32>,
    drop: Color32,
    rim: Color32,
    hi: Color32,
    mid: Color32,
    lo: Color32,
    crescent: Color32,
    /// The flat fill of a disabled cap (no light, no shadow).
    flat: Option<Color32>,
    /// A mixer's knob (round 43): FL's halo under it and its socket's rim, in the layer —
    /// the dark and the light they are drawn with.
    sunk: Option<(Color32, Color32)>,
}

/// The cap of radius `r` at `c`: cached per pixel size and colours, hovered under a veil.
pub fn cap(b: &mut Brush, c: Pos2, r: f32, s: &Style, st: State, groove: Option<Groove>) {
    cap_with(b, c, r, s, st, groove, false);
}

/// [`cap`], `sunk` in FL's shadow (a mixer's knob, round 43).
fn cap_with(
    b: &mut Brush,
    c: Pos2,
    r: f32,
    s: &Style,
    st: State,
    groove: Option<Groove>,
    sunk: bool,
) {
    let t = &s.t;
    let night = t.dark;
    let look = CapLook {
        groove: groove_color(s).gamma_multiply(if st.disabled { 0.5 } else { 1.0 }),
        notch: if st.disabled {
            t.disabled
        } else {
            t.placeholder
        },
        veil: (st.hovered && !st.disabled).then(|| {
            if night {
                with_alpha(t.text, 0.07)
            } else {
                with_alpha(t.light, 0.5)
            }
        }),
        drop: t.drop,
        rim: if st.disabled {
            if night {
                opaque(t.inner_shadow)
            } else {
                t.grid_bar
            }
        } else if night {
            opaque(t.inner_shadow)
        } else {
            mix(opaque(t.inner_shadow), t.placeholder, 0.15)
        },
        hi: t.cap_hi,
        mid: t.cap_mid,
        lo: t.cap_lo,
        crescent: if night {
            with_alpha(mix(t.cap_hi, t.light, 0.18), 0.75)
        } else {
            t.light
        },
        flat: st.disabled.then(|| mix(t.toolbar, t.well, 0.6)),
        sunk: sunk.then(|| (opaque(t.inner_shadow), t.light)),
    };
    let ppp = b.ppp();
    let rp = r * ppp;
    // The groove in device pixels: its radius, width and the notch's (width, height).
    let gp = groove.map(|g| GroovePx {
        r: g.r * ppp,
        ring: (g.ring * ppp).round().max(1.0),
        notch: g
            .notch
            .then(|| ((s.k * ppp).round().max(1.0), (2.0 * s.k * ppp).round())),
    });
    let outer = gp.map_or(rp, |g| {
        g.r + g.ring * 0.5 + g.notch.map_or(0.0, |n| n.1 + 1.0)
    });
    let margin = (2.0 * s.k * ppp).ceil() + 2.0;
    let side = (2.0 * outer + 2.0 * margin).ceil() as usize;
    let side = side + side % 2;
    let key = cache::key((
        "slate-knob-body",
        side,
        rp.to_bits(),
        [
            look.drop,
            look.rim,
            look.hi,
            look.mid,
            look.lo,
            look.crescent,
        ]
        .map(cache::ckey),
        [Some(look.groove), Some(look.notch), look.flat, look.veil].map(|c| c.map(cache::ckey)),
        look.sunk.map(|(d, l)| (cache::ckey(d), cache::ckey(l))),
        gp.map(|g| {
            (
                g.r.to_bits(),
                g.ring.to_bits(),
                g.notch.map(|n| (n.0.to_bits(), n.1.to_bits())),
            )
        }),
        (s.k * ppp).to_bits(),
    ));
    let down = (s.k * ppp).round().max(1.0);
    let uv = b.layer(key, side, side, |pix| raster_cap(pix, rp, down, &look, gp));
    match uv {
        Some(uv) => {
            let half = side as f32 / ppp * 0.5;
            let rect = Rect::from_min_max(c - Vec2::splat(half), c + Vec2::splat(half));
            b.layer_quad(rect, uv, 1.0);
        }
        None => {
            // No room in the atlas: the same layers as vectors.
            let px = b.px();
            if let Some(g) = groove {
                b.arc(c, g.r, angle(0.0), angle(1.0), g.ring, look.groove, true);
                if g.notch {
                    let (w, h) = (s.k.max(px), 2.0 * s.k);
                    let top = c.y - g.r - g.ring * 0.5 - h;
                    b.rect(
                        Rect::from_min_size(Pos2::new(b.snap(c.x - w * 0.5), top), Vec2::new(w, h)),
                        Fill::Solid(look.notch),
                    );
                }
            }
            if let Some(f) = look.flat {
                b.circle(c, r, Fill::Solid(look.rim));
                b.circle(c, r - px, Fill::Solid(f));
            } else {
                b.circle(c + Vec2::new(0.0, down * px), r, Fill::Solid(look.drop));
                b.circle(c, r, Fill::Solid(look.rim));
                b.circle(c, r - px, Fill::V(look.hi, look.lo));
            }
            if let Some(v) = look.veil {
                b.circle(c, r - px, Fill::Solid(v));
            }
        }
    }
}

/// A groove in device pixels.
#[derive(Copy, Clone)]
struct GroovePx {
    r: f32,
    ring: f32,
    /// The bipolar notch's width and height.
    notch: Option<(f32, f32)>,
}

fn ts(c: Color32) -> tiny_skia::Color {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    tiny_skia::Color::from_rgba8(r, g, b, a)
}

/// `c` at `k` of its own alpha.
fn ts_a(c: Color32, k: f32) -> tiny_skia::Color {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    tiny_skia::Color::from_rgba8(r, g, b, (a as f32 * k).round().clamp(0.0, 255.0) as u8)
}

/// A cap this many pixels across or more is machined: a skirt round its top face (round
/// 43, `polish`; smaller, the skirt would be a hair).
const SKIRT_FROM: f32 = 6.5;
/// From this radius in pixels the skirt is knurled and the top face shows its machining.
const KNURL_FROM: f32 = 15.0;

/// Rasterise a cap of radius `r` pixels, centred in `pix`: its shadow `down` pixels below,
/// a 1-px rim, the radial light from the upper left, the lit crescent along its top.
fn raster_cap(
    pix: &mut tiny_skia::Pixmap,
    r: f32,
    down: f32,
    look: &CapLook,
    groove: Option<GroovePx>,
) {
    use tiny_skia::{
        FillRule, GradientStop, Paint, PathBuilder, Point, RadialGradient, Shader, SpreadMode,
        Stroke, Transform,
    };
    let c = pix.width() as f32 * 0.5;
    let id = Transform::identity();
    let fill = |pix: &mut tiny_skia::Pixmap, cy: f32, rad: f32, shader: Shader| {
        if let Some(path) = PathBuilder::from_circle(c, cy, rad.max(0.5)) {
            let p = Paint {
                shader,
                anti_alias: true,
                ..Default::default()
            };
            pix.fill_path(&path, &p, FillRule::Winding, id, None);
        }
    };
    // A mixer's knob (round 43): FL's halo first, under the groove and the cap — the knob
    // sunk in a soft dark ring, a little low as the light comes from above — then its
    // socket's rim, the lower lip catching the light, the upper edge in shade.
    if let Some((dark, light)) = look.sunk {
        for (grow, a) in [(3.4, 0.10), (2.4, 0.16), (1.4, 0.24), (0.6, 0.34)] {
            fill(
                pix,
                c + 1.2 * down,
                r + grow * down,
                Shader::SolidColor(ts(with_alpha(dark, a))),
            );
        }
        if let Some(g) = groove {
            let rr = g.r + g.ring * 0.5 + 0.8 * down;
            for (from, to, col) in [
                (0.18, 0.82, with_alpha(light, 0.16)),
                (1.18, 1.82, with_alpha(dark, 0.45)),
            ] {
                let mut pb = PathBuilder::new();
                let n = 24;
                for i in 0..=n {
                    let a = std::f32::consts::PI * (from + (to - from) * i as f32 / n as f32);
                    let (x, y) = (c + rr * a.cos(), c + rr * a.sin());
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
                    let st = Stroke {
                        width: 1.0,
                        ..Default::default()
                    };
                    pix.stroke_path(&path, &p, &st, id, None);
                }
            }
        }
    }
    if let Some(g) = groove {
        // The 270° groove, round-ended, from the lower left over the top to the lower right.
        let mut pb = PathBuilder::new();
        let n = 72;
        for i in 0..=n {
            let a = (135.0 + 270.0 * i as f32 / n as f32).to_radians();
            let (x, y) = (c + g.r * a.cos(), c + g.r * a.sin());
            if i == 0 {
                pb.move_to(x, y);
            } else {
                pb.line_to(x, y);
            }
        }
        if let Some(path) = pb.finish() {
            let mut p = Paint::default();
            p.set_color(ts(look.groove));
            p.anti_alias = true;
            let st = Stroke {
                width: g.ring,
                line_cap: tiny_skia::LineCap::Round,
                ..Default::default()
            };
            pix.stroke_path(&path, &p, &st, id, None);
        }
        if let Some((w, h)) = g.notch {
            let x = (c - w * 0.5).round();
            let top = c - g.r - g.ring * 0.5 - h;
            if let Some(rect) = tiny_skia::Rect::from_xywh(x, top, w, h) {
                let mut p = Paint::default();
                p.set_color(ts(look.notch));
                pix.fill_rect(rect, &p, id, None);
            }
        }
    }
    if let Some(flat) = look.flat {
        fill(pix, c, r, Shader::SolidColor(ts(look.rim)));
        fill(pix, c, r - 1.0, Shader::SolidColor(ts(flat)));
        return;
    }
    // Round 43, `polish`: the shadow in three steps, softer and a little wider.
    for (grow, k) in [(2.0, 0.35), (1.0, 0.6), (0.0, 1.0)] {
        fill(
            pix,
            c + down * 1.5,
            r + grow,
            Shader::SolidColor(ts_a(look.drop, k)),
        );
    }
    fill(pix, c, r, Shader::SolidColor(ts(look.rim)));
    // The skirt round the top face: lit from above, in shade below.
    let machined = r >= SKIRT_FROM;
    if machined {
        let sk = tiny_skia::LinearGradient::new(
            Point::from_xy(c, c - r),
            Point::from_xy(c, c + r),
            // Lighter than the top face, so the two read as two parts of one knob.
            vec![
                GradientStop::new(0.0, ts(mix(look.hi, opaque(look.crescent), 0.35))),
                GradientStop::new(0.55, ts(look.hi)),
                GradientStop::new(1.0, ts(look.mid)),
            ],
            SpreadMode::Pad,
            id,
        );
        if let Some(sh) = sk {
            fill(pix, c, r - 1.0, sh);
        }
        // The knurl: fine ribs round the skirt, each a catch of light beside a shadow.
        if r >= KNURL_FROM {
            let top_r = r * TOP_FACE;
            let n = ((std::f32::consts::TAU * r / 3.0).round() as usize).clamp(24, 72);
            for i in 0..n {
                let a = std::f32::consts::TAU * i as f32 / n as f32;
                let (sn, cs) = a.sin_cos();
                let mut pb = PathBuilder::new();
                pb.move_to(c + (top_r + 1.0) * cs, c + (top_r + 1.0) * sn);
                pb.line_to(c + (r - 1.5) * cs, c + (r - 1.5) * sn);
                if let Some(path) = pb.finish() {
                    let mut p = Paint::default();
                    // The ribs facing the light catch it; those turned away fall dark.
                    let lit = -sn * 0.7 - cs * 0.3;
                    if lit > 0.0 {
                        p.set_color(ts_a(look.crescent, 0.30 * lit));
                    } else {
                        p.set_color(ts_a(look.rim, 0.40 * -lit));
                    }
                    p.anti_alias = true;
                    let st = Stroke {
                        width: 1.0,
                        ..Default::default()
                    };
                    pix.stroke_path(&path, &p, &st, id, None);
                }
            }
        }
    }
    // The light: SVG's radial gradient at (40 %, 28 %) of the face's box, r 78 %. Machined,
    // on the top face inside the skirt.
    let f = if machined { r * TOP_FACE } else { r - 1.0 };
    if machined {
        // The top face's chamfer: a dark edge, the light caught along its upper half.
        fill(pix, c, f + 1.0, Shader::SolidColor(ts_a(look.rim, 0.85)));
    }
    let (gx, gy) = (c - f + 0.8 * f, c - f + 0.56 * f);
    let shader = RadialGradient::new(
        Point::from_xy(gx, gy),
        0.0,
        Point::from_xy(gx, gy),
        1.56 * f,
        vec![
            GradientStop::new(0.0, ts(look.hi)),
            GradientStop::new(0.55, ts(look.mid)),
            GradientStop::new(1.0, ts(look.lo)),
        ],
        SpreadMode::Pad,
        id,
    );
    if let Some(sh) = shader {
        fill(pix, c, f, sh);
    }
    if machined {
        // Turned on a lathe: faint rings across the top face.
        if r >= KNURL_FROM {
            let rings = ((f / 2.5) as usize).clamp(3, 8);
            for i in 1..rings {
                let rr = f * i as f32 / rings as f32;
                if let Some(path) = PathBuilder::from_circle(c, c, rr) {
                    let mut p = Paint::default();
                    p.set_color(ts_a(look.crescent, if i % 2 == 0 { 0.035 } else { 0.02 }));
                    p.anti_alias = true;
                    let st = Stroke {
                        width: 1.0,
                        ..Default::default()
                    };
                    pix.stroke_path(&path, &p, &st, id, None);
                }
            }
        }
        // The gloss: a soft spot of light at the upper left of the top face.
        let (sx, sy) = (c - f * 0.35, c - f * 0.40);
        let spot = RadialGradient::new(
            Point::from_xy(sx, sy),
            0.0,
            Point::from_xy(sx, sy),
            f * 0.75,
            vec![
                GradientStop::new(0.0, ts_a(look.crescent, 0.55)),
                GradientStop::new(1.0, ts_a(look.crescent, 0.0)),
            ],
            SpreadMode::Pad,
            id,
        );
        if let Some(sh) = spot {
            fill(pix, c, f, sh);
        }
    }
    // The crescent: ±58° about the top, 1 px, 1.5 px inside the rim (machined: along the
    // top face's chamfer).
    let rad = if machined { f - 0.5 } else { r - 1.5 };
    let mut pb = PathBuilder::new();
    let n = 24;
    for i in 0..=n {
        let a = (-58.0 + 116.0 * i as f32 / n as f32).to_radians();
        let (x, y) = (c + rad * a.sin(), c - rad * a.cos());
        if i == 0 {
            pb.move_to(x, y);
        } else {
            pb.line_to(x, y);
        }
    }
    if let Some(path) = pb.finish() {
        let mut p = Paint::default();
        p.set_color(ts(look.crescent));
        p.anti_alias = true;
        let st = Stroke {
            width: 1.0,
            line_cap: tiny_skia::LineCap::Round,
            ..Default::default()
        };
        pix.stroke_path(&path, &p, &st, id, None);
    }
    if let Some(v) = look.veil {
        fill(pix, c, r - 1.0, Shader::SolidColor(ts(v)));
    }
}

#[cfg(test)]
mod tests {
    use crate::kit::color::contrast;

    /// The tokens `des-controls` added are Slate's as designed (Paper's driven colours moved
    /// the least to 4.5:1, its meter middle to 3:1 in its white groove), and every new
    /// promise holds in both lights: driven values read as numbers on a card, a bar and a
    /// panel; the buttons' words on their fills.
    #[test]
    fn the_control_tokens_are_the_designs_and_keep_their_promises() {
        let n = crate::theme_slate::slate_night_tokens();
        let hex = |c: egui::Color32| format!("{:02x}{:02x}{:02x}", c.r(), c.g(), c.b());
        assert_eq!(hex(n.auto), "b48df4");
        assert_eq!(hex(n.modulated), "ee86c8");
        assert_eq!(hex(n.destructive), "c8443f");
        assert_eq!(hex(n.primary_ink), "0d1822");
        assert_eq!(
            [hex(n.fcap_hi), hex(n.fcap_mid), hex(n.fcap_lo)],
            ["8a95a1", "66707b", "525b65"]
        );
        assert_eq!(
            [hex(n.cap_hi), hex(n.cap_mid), hex(n.cap_lo)],
            ["4a545e", "353e47", "272e35"]
        );
        assert_eq!(hex(n.disabled), "697786");
        assert_eq!(n.scrim.a(), 158);
        for t in [n, crate::theme_slate::slate_paper_tokens()] {
            for bg in [t.deck, t.toolbar, t.panel] {
                assert!(contrast(t.auto, bg) >= 4.5, "auto {}", contrast(t.auto, bg));
                assert!(contrast(t.modulated, bg) >= 4.5);
            }
            assert!(contrast(t.primary_ink, t.focus) >= 4.5);
            assert!(contrast(t.light, t.destructive) >= 4.5);
            assert!(contrast(t.meter_mid, t.meter_well) >= 3.0);
            let fails: Vec<_> = t
                .pairings()
                .into_iter()
                .filter(|(_, fg, bg, need)| contrast(*fg, *bg) + 1e-3 < *need)
                .map(|(w, ..)| w)
                .collect();
            assert!(fails.is_empty(), "{fails:?}");
        }
    }
}
