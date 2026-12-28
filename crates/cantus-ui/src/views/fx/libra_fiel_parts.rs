//! «Fiel»'s parts (round 51, sixth batch; `tools/design/r51faces6/libra.py`): the words as
//! the board sets them, the blue-grey anodised case and its plates with their engraved
//! titles and screws, the phosphor glass in its black bezel, the plain capped knobs with
//! their arcs from each parameter's default, the value wells and the lamp keys. Colours
//! from the board's palette ([`LibraInk`]) and the balance's brass
//! (`kit::skin::scales`); sizes in board points, placed through the face's [`Map`].

use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha, EXTREMES};
use crate::kit::skin::boards::LibraInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, State as KitState, Style};
use crate::views::fx::board::{self as bd, Map, Words};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};

pub(super) const BLACK: Color32 = EXTREMES[0];
pub(super) const WHITE: Color32 = EXTREMES[1];

// ---- the words ---------------------------------------------------------------------------

/// The width of `src` set in `w`, in board points (as [`Words::put`] sets it).
pub(super) fn text_w(ctx: &egui::Context, s: &Style, m: &Map, w: &Words, src: Src<'_>) -> f32 {
    use crate::kit::text::{measure_face, Elide, Face, Policy, Text};
    let grow = w.size / w.role.size();
    let k = m.tk * s.t.text_scale * grow;
    let extra = (w.spacing / w.size - w.role.tracking() / w.role.size()) * 1000.0;
    let face = Face {
        letters: w.face,
        tracking_milli: extra.round() as i16,
        mono: w.mono,
    };
    let text = Text {
        src,
        role: w.role,
        caps: w.caps,
        align: Align2::CENTER_CENTER,
        policy: Policy::Elide(Elide::End),
        color: w.color,
    };
    measure_face(ctx, &text, k, face).x / m.k
}

/// The sans at 500: labels, the running words.
pub(super) fn sans(size: f32, color: Color32) -> Words {
    Words::new(size, color).weight(Weight::Medium)
}

/// The sans at 600: a lit key's word, a pan's name, the correlation.
pub(super) fn semi(size: f32, color: Color32) -> Words {
    Words::new(size, color).weight(Weight::SemiBold)
}

/// The board's mono at 500: values (the kit's value text sets a unit apart from its
/// number: «0.6 ms», «440 Hz»).
pub(super) fn mono(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_strong()
}

/// Engraved capitals at 600, `track` of their size apart (the board's `caps`).
pub(super) fn caps(size: f32, color: Color32, track: f32) -> Words {
    semi(size, color).caps(size * track)
}

// ---- the case and its plates -------------------------------------------------------------

/// The case under everything: its gradient, top to bottom.
pub(super) fn case(b: &mut Brush, p: &LibraInk, body: Rect) {
    b.rect(body, Fill::V(p.case0, p.case1));
}

/// `Material::Anodised`: a satin plate with its drop shade, a fine sheen over its top two
/// fifths and a lit top edge.
pub(super) fn anodised(b: &mut Brush, m: &Map, p: &LibraInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    let rad = 6.0 * k;
    b.rrect(
        r.translate(vec2(0.0, 2.0 * k)),
        rad,
        Fill::Solid(with_alpha(BLACK, p.shade)),
    );
    let stops = [
        (0.0, mix(p.plate, WHITE, 0.06)),
        (0.5, p.plate),
        (1.0, mix(p.plate, BLACK, 0.08)),
    ];
    b.rrect(r, rad, Fill::Stops(&stops));
    let sheen = if p.light { 0.25 } else { 0.05 };
    b.rrect(
        m.r(x, y, w, h * 0.4),
        rad,
        Fill::V(with_alpha(WHITE, sheen), with_alpha(WHITE, 0.0)),
    );
    b.rrect_stroke(r, rad, k, p.edge);
    let lit = if p.light { 0.7 } else { 0.12 };
    b.hline(
        r.left() + rad,
        r.right() - rad,
        r.top() + k,
        0.8 * k,
        with_alpha(WHITE, lit),
    );
}

/// A screw in each corner of a plate.
pub(super) fn screws(b: &mut Brush, m: &Map, p: &LibraInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let (light, shade) = (mix(p.screw, WHITE, 0.5), mix(p.screw, BLACK, 0.5));
    for (sx, sy) in [
        (x + 9.0, y + 9.0),
        (x + w - 9.0, y + 9.0),
        (x + 9.0, y + h - 9.0),
        (x + w - 9.0, y + h - 9.0),
    ] {
        part::screw(b, m.p(sx, sy), 3.6 * m.k, p.screw, light, shade);
    }
}

/// `Plate::Engraved` with its rule: the green tab, the name in capitals on the baseline
/// `y`, a rule from after it to `x + w`.
pub(super) fn title(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LibraInk,
    (x, y, w): (f32, f32, f32),
    src: Src<'_>,
) {
    let k = m.k;
    b.rrect(m.r(x, y - 10.0, 3.0, 12.0), k, Fill::Solid(p.acc));
    let at =
        caps(12.0, p.label, 0.12).put(b, s, m, (x + 9.0, y), w - 9.0, Align2::LEFT_CENTER, src);
    rule(b, m, at, x + w, y, (1.0, 1.0), p.rule);
}

/// A section's name inside a card: dim capitals and a fainter rule to `x + w`.
pub(super) fn sub(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LibraInk,
    (x, y, w): (f32, f32, f32),
    src: Src<'_>,
) {
    let at = caps(11.0, p.dim, 0.08).put(b, s, m, (x, y), w, Align2::LEFT_CENTER, src);
    rule(b, m, at, x + w, y, (0.8, 0.7), p.rule);
}

/// The rule after a title's letters (`at`, screen), to the board's `x1`, 4 over the
/// baseline `y`: `width` points, `alpha` of `ink`.
fn rule(
    b: &mut Brush,
    m: &Map,
    at: Rect,
    x1: f32,
    y: f32,
    (width, alpha): (f32, f32),
    ink: Color32,
) {
    let x0 = at.right() + 8.0 * m.k;
    let end = m.p(x1, y - 4.0);
    if at.is_positive() && x0 < end.x - 6.0 * m.k {
        b.hline(x0, end.x, end.y, width * m.k, with_alpha(ink, alpha));
    }
}

/// `Display::Phosphor`: a black bezel round the green-black glass, brightest a little above
/// its middle. The caller lays its graticule.
pub(super) fn glass(
    b: &mut Brush,
    m: &Map,
    p: &LibraInk,
    (x, y, w, h): (f32, f32, f32, f32),
    radius: f32,
) {
    let k = m.k;
    let bezel = m.r(x - 3.0, y - 3.0, w + 6.0, h + 6.0);
    b.rrect(
        bezel,
        (radius + 2.0) * k,
        Fill::V(mix(p.glass, BLACK, 0.6), mix(p.plate, BLACK, 0.55)),
    );
    b.rrect_stroke(bezel, (radius + 2.0) * k, k, p.edge);
    let stops = [
        (0.0, mix(p.glass_hi, p.glass, 0.35)),
        (0.38, p.glass_hi),
        (1.0, p.glass),
    ];
    b.rrect(m.r(x, y, w, h), radius * k, Fill::Stops(&stops));
}

/// Night's bloom under a line of light: two wide faint strokes.
pub(super) fn bloom(b: &mut Brush, p: &LibraInk, pts: &[Pos2], col: Color32, w: f32, k: f32) {
    if p.glow <= 0.0 {
        return;
    }
    for (extra, alpha) in [(9.0, 0.08), (5.0, 0.15)] {
        b.polyline(pts, w + extra * k, with_alpha(col, alpha));
    }
}

/// A brass colour of the balance (`kit::skin::scales`).
pub(super) fn brass(h: crate::kit::color::Hsl) -> Color32 {
    h.rgb()
}

// ---- the knobs ---------------------------------------------------------------------------

/// `KnobShape::Cap` as the board draws it: its printed scale of eleven ticks, the value's
/// arc from the parameter's default in the green of the face, the kit's notch at a default
/// that is not an end, a dark knurled skirt with a lit rim under a plain silver cap, and the
/// dark index line. `v` and `default` are 0…1; `r` in board points round `c` (screen).
pub(super) fn knob(
    b: &mut Brush,
    m: &Map,
    p: &LibraInk,
    c: Pos2,
    r: f32,
    (v, default): (f32, f32),
) {
    let k = m.k;
    let rr = r * k;
    for i in 0..=10 {
        let a = part::ang(i as f32 / 10.0);
        let big = i % 5 == 0;
        b.segment(
            part::at(c, rr + 4.0 * k, a),
            part::at(c, rr + (if big { 8.5 } else { 6.5 }) * k, a),
            if big { 1.2 } else { 0.9 } * k,
            p.scale,
            false,
        );
    }
    if (v - default).abs() > 1e-3 {
        b.arc(
            c,
            rr + 2.2 * k,
            part::ang(v.min(default)),
            part::ang(v.max(default)),
            3.0 * k,
            p.acc,
            true,
        );
    }
    if default > 1e-3 && default < 1.0 - 1e-3 {
        let a = part::ang(default);
        b.segment(
            part::at(c, rr + 4.0 * k, a),
            part::at(c, rr + 10.0 * k, a),
            2.0 * k,
            p.ink,
            false,
        );
    }
    part::round_shadow(b, c, rr, 1.5 * k, BLACK, 0.55);
    b.circle(
        c,
        rr,
        Fill::V(mix(p.skirt, WHITE, 0.2), mix(p.skirt, BLACK, 0.35)),
    );
    let knurl = with_alpha(mix(p.skirt, WHITE, 0.16), 0.8);
    let n = (r * 1.5) as usize;
    for i in 0..n {
        let a = std::f32::consts::TAU * i as f32 / n as f32;
        b.segment(
            part::at(c, rr * 0.8, a),
            part::at(c, rr - 0.8 * k, a),
            0.7 * k,
            knurl,
            false,
        );
    }
    b.circle_stroke(c, rr - 0.6 * k, 1.2 * k, mix(p.skirt, WHITE, 0.45));
    let cr = rr * 0.64;
    b.circle(c, cr + 0.8 * k, Fill::Solid(with_alpha(BLACK, 0.45)));
    let cap = [(0.0, p.cap0), (0.55, p.cap1), (1.0, p.cap2)];
    b.circle(c, cr, Fill::Stops(&cap));
    b.circle(
        c + vec2(-cr * 0.22, -cr * 0.3),
        cr * 0.45,
        Fill::Solid(with_alpha(p.cap0, 0.5)),
    );
    let a = part::ang(v);
    b.segment(
        part::at(c, cr * 0.15, a),
        part::at(c, rr - 1.5 * k, a),
        (r * 0.09).max(1.8) * k,
        mix(BLACK, p.skirt, 0.15),
        true,
    );
}

/// A knob of the face where the board draws it (the board's `knob_cell`): its name on the
/// baseline `top + 10`, the dial `r` points round `top + 28 + r`, its value in a well
/// `well` wide 11 under the dial.
#[derive(Copy, Clone, Debug)]
pub(super) struct Kn {
    pub cx: f32,
    pub top: f32,
    pub r: f32,
    pub well: f32,
}

impl Kn {
    /// The dial's centre's y.
    pub fn cy(&self) -> f32 {
        self.top + 28.0 + self.r
    }

    /// Its value's well (board).
    pub fn well(&self) -> (f32, f32, f32, f32) {
        (
            self.cx - self.well * 0.5,
            self.cy() + self.r + 11.0,
            self.well,
            21.0,
        )
    }

    /// Its cell (board): from its name's top to under its well, as wide as its scale and
    /// notch or its well, whichever is wider.
    pub fn rect(&self) -> (f32, f32, f32, f32) {
        let half = (self.r + 11.0).max(self.well * 0.5 + 2.0);
        let (_, wy, _, wh) = self.well();
        (
            self.cx - half,
            self.top,
            2.0 * half,
            wy + wh + 1.0 - self.top,
        )
    }
}

/// A value in its well (the board's `vwell`): the dark well, the number in the mono and its
/// unit apart, the whole centred.
pub(super) fn well(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LibraInk,
    (x, y, w, h): (f32, f32, f32, f32),
    value: &str,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    b.rrect(r, 2.0 * k, Fill::Solid(p.well));
    b.rrect_stroke(r, 2.0 * k, k, p.well_edge);
    b.hline(
        r.left() + 2.0 * k,
        r.right() - 2.0 * k,
        r.top() + 1.5 * k,
        k,
        with_alpha(BLACK, 0.35),
    );
    mono(12.5, p.ink).put(
        b,
        s,
        m,
        (x + w * 0.5, y + h * 0.5 + 12.5 * 0.36),
        w - 4.0,
        Align2::CENTER_CENTER,
        Src::Str(value),
    );
}

/// A knob's cell as the board draws it: its name, the dial with its arc, its value in the
/// well; the modulation's marks, the focus ring and a faint ring while it is touched.
pub(super) fn knob_face(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LibraInk,
    kn: &Kn,
    st: KitState,
    l: &CellLook<'_>,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let (_, _, cw, _) = kn.rect();
    sans(12.0, p.label).put(
        b,
        s,
        m,
        (kn.cx, kn.top + 10.0),
        cw + 16.0,
        Align2::CENTER_CENTER,
        l.label,
    );
    let c = m.p(kn.cx, kn.cy());
    knob(b, m, p, c, kn.r, (kl.value, kl.default));
    if st.hovered || st.active {
        b.circle_stroke(c, (kn.r + 12.0) * m.k, m.k, with_alpha(p.acc, 0.45));
    }
    well(b, s, m, p, kn.well(), l.value);
    bd::marks(b, c, (kn.r + 4.0) * m.k, s, st, l);
}

/// Where a cell's value is typed: its well, the foot of its rect.
pub(super) fn foot(r: Rect, s: &Style) -> Rect {
    Rect::from_min_max(pos2(r.left(), r.bottom() - 22.0 * s.k), r.max)
}

// ---- the lamp keys -----------------------------------------------------------------------

/// `SwitchShape::Lamp` as the board draws it: lit, the key glows green with its word dark
/// and strong (a halo in Night); unlit, a raised key of the plate with its word in the
/// label's ink, a little lighter under the pointer.
#[allow(clippy::too_many_arguments)]
pub(super) fn lamp(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LibraInk,
    (x, y, w, h): (f32, f32, f32, f32),
    word: Src<'_>,
    size: f32,
    st: KitState,
) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    let base = y + h * 0.5 + size * 0.36;
    if st.lit {
        if p.glow > 0.0 {
            b.rrect(
                m.r(x - 3.0, y - 3.0, w + 6.0, h + 6.0),
                6.0 * k,
                Fill::Solid(with_alpha(p.acc, 0.16)),
            );
        }
        let face = if st.hovered {
            mix(p.key_on, WHITE, 0.06)
        } else {
            p.key_on
        };
        b.rrect(r, 3.0 * k, Fill::V(mix(face, WHITE, 0.16), face));
        b.rrect_stroke(r, 3.0 * k, 0.8 * k, mix(p.key_on, BLACK, 0.4));
        semi(size, p.key_on_ink).put(
            b,
            s,
            m,
            (x + w * 0.5, base),
            w - 4.0,
            Align2::CENTER_CENTER,
            word,
        );
    } else {
        let mut face = p.key;
        if st.hovered {
            face = mix(face, WHITE, if p.light { 0.3 } else { 0.07 });
        }
        if st.active {
            face = mix(face, BLACK, 0.06);
        }
        b.rrect(
            r,
            3.0 * k,
            Fill::V(mix(face, WHITE, 0.10), mix(face, BLACK, 0.14)),
        );
        b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.edge);
        sans(size, p.label).put(
            b,
            s,
            m,
            (x + w * 0.5, base),
            w - 4.0,
            Align2::CENTER_CENTER,
            word,
        );
    }
    if st.focused {
        b.rrect_stroke(r.expand(2.0 * k), 4.0 * k, 1.2 * k, p.acc);
    }
}

/// A grid of `n` keys in a box, `rows` rows, `gap` apart: the `i`th key's box (board).
pub(super) fn key_box(
    (x, y, w, h): (f32, f32, f32, f32),
    n: usize,
    rows: usize,
    gap: f32,
    i: usize,
) -> (f32, f32, f32, f32) {
    let cols = n.div_ceil(rows.max(1)).max(1);
    let kw = (w - gap * (cols - 1) as f32) / cols as f32;
    let kh = (h - gap * (rows.max(1) - 1) as f32) / rows.max(1) as f32;
    (
        x + (i % cols) as f32 * (kw + gap),
        y + (i / cols) as f32 * (kh + gap),
        kw,
        kh,
    )
}
