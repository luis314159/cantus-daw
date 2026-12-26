//! «The tab»'s parts (round 51, sixth batch; `tools/design/r51faces6/aequalis.py`): the
//! words as the board sets them, the brushed case and its plates, the capped knobs with
//! their arcs from each parameter's default, the strip whose top edge rises into the tab,
//! the band's link from its axis marker down to the tab, the chevrons and the ••• dots.
//! Colours from the board's palette ([`AequalisInk`]); sizes in board points, placed
//! through the face's [`Map`].

use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::{contrast, mix, with_alpha, EXTREMES};
use crate::kit::skin::boards::AequalisInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, State as KitState, Style};
use crate::views::fx::board::{self as bd, Map, Words};
use egui::{pos2, Align2, Color32, Pos2, Rect};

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

/// The sans at 500: labels, menus, the running words.
pub(super) fn sans(size: f32, color: Color32) -> Words {
    Words::new(size, color).weight(Weight::Medium)
}

/// The sans at 600: a card's name, the band's title.
pub(super) fn semi(size: f32, color: Color32) -> Words {
    Words::new(size, color).weight(Weight::SemiBold)
}

/// The board's mono at 500: values (the kit's value text sets a unit apart from its
/// number: «6.2 kHz», «100 %»).
pub(super) fn mono(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_strong()
}

/// Dark or white ink on `ground`, whichever reads better (the tab's number).
pub(super) fn ink_on(ground: Color32) -> Color32 {
    if contrast(BLACK, ground) >= contrast(WHITE, ground) {
        mix(BLACK, ground, 0.08)
    } else {
        WHITE
    }
}

// ---- the case and its plates -------------------------------------------------------------

/// The anodised case: its gradient and fine horizontal brush lines, faint.
pub(super) fn case(b: &mut Brush, m: &Map, p: &AequalisInk, body: Rect) {
    b.rect(
        body,
        Fill::V(mix(p.case, WHITE, 0.05), mix(p.case, BLACK, 0.10)),
    );
    let line = if p.light {
        with_alpha(BLACK, 0.018)
    } else {
        with_alpha(WHITE, 0.018)
    };
    let step = 3.0 * m.k;
    if step < 1.5 {
        return;
    }
    let mut y = body.top() + step;
    while y < body.bottom() {
        b.hline(body.left(), body.right(), y, 0.5 * m.k, line);
        y += step;
    }
}

/// A raised plate (the board's `panel`): its drop shade, the plate's gradient, the edge and
/// a lit top line.
pub(super) fn panel(b: &mut Brush, m: &Map, p: &AequalisInk, r: Rect, radius: f32) {
    let k = m.k;
    b.rrect(
        r.translate(egui::vec2(0.0, 1.5 * k)),
        radius * k,
        Fill::Solid(with_alpha(BLACK, p.shade)),
    );
    b.rrect(r, radius * k, Fill::V(p.plate_hi, p.plate));
    b.rrect_stroke(r, radius * k, k, p.edge);
    let lit = if p.light { 0.6 } else { 0.10 };
    b.hline(
        r.left() + radius * k,
        r.right() - radius * k,
        r.top() + 0.8 * k,
        0.8 * k,
        with_alpha(WHITE, lit),
    );
}

/// The strip under the glass, its top edge rising into the tab: an ear `ear_w` wide at
/// screen x `tab_x`, up to the board's `ear_top`.
pub(super) fn strip(
    b: &mut Brush,
    m: &Map,
    p: &AequalisInk,
    r: Rect,
    tab_x: f32,
    (ear_w, ear_top): (f32, f32),
) -> Rect {
    let k = m.k;
    let ear = Rect::from_min_max(
        pos2(tab_x - ear_w * 0.5 * k, m.p(0.0, ear_top).y),
        pos2(tab_x + ear_w * 0.5 * k, r.top() + k),
    );
    let shade = Fill::Solid(with_alpha(BLACK, p.shade));
    let down = egui::vec2(0.0, 1.5 * k);
    b.rrect(r.translate(down), 6.0 * k, shade);
    b.rrect(ear.translate(down), 4.0 * k, shade);
    b.rrect(r, 6.0 * k, Fill::V(p.plate_hi, p.plate));
    b.rrect(ear, 4.0 * k, Fill::Solid(p.plate_hi));
    b.rrect_stroke(r, 6.0 * k, k, p.edge);
    b.rrect_stroke(ear, 4.0 * k, k, p.edge);
    // The ear and the strip are one plate: no edge where they meet.
    b.rect(
        Rect::from_min_max(
            pos2(ear.left() + k, r.top() - 1.5 * k),
            pos2(ear.right() - k, r.top() + 2.0 * k),
        ),
        Fill::Solid(p.plate_hi),
    );
    ear
}

// ---- the knobs ---------------------------------------------------------------------------

/// `KnobShape::Cap` as the board draws it: the track, the value's arc from the parameter's
/// default in `col`, the kit's notch at a default that is not an end, a knurled skirt with
/// a lit rim under a silver cap, and the dark pointer. `v` and `default` are 0…1.
#[allow(clippy::too_many_arguments)]
pub(super) fn knob(
    b: &mut Brush,
    m: &Map,
    p: &AequalisInk,
    c: Pos2,
    r: f32,
    v: f32,
    default: f32,
    col: Color32,
) {
    let k = m.k;
    let rr = r * k;
    let track = (r + 5.0) * k;
    let sw = 3.0 * k;
    b.arc(c, track, part::ang(0.0), part::ang(1.0), sw, p.track, true);
    if (v - default).abs() > 1e-3 {
        b.arc(
            c,
            track,
            part::ang(v.min(default)),
            part::ang(v.max(default)),
            sw,
            col,
            true,
        );
    }
    if default > 0.002 && default < 0.998 {
        let a = part::ang(default);
        b.segment(
            part::at(c, track + 2.5 * k, a),
            part::at(c, track + 6.5 * k, a),
            1.4 * k,
            p.notch,
            false,
        );
    }
    part::round_shadow(b, c, rr, 2.0 * k, BLACK, 0.5);
    b.circle(
        c,
        rr,
        Fill::V(mix(p.skirt, WHITE, 0.18), mix(p.skirt, BLACK, 0.35)),
    );
    let knurl = with_alpha(mix(p.skirt, WHITE, 0.14), 0.8);
    let n = (r * 1.5) as usize;
    for i in 0..n {
        let a = std::f32::consts::TAU * i as f32 / n as f32;
        b.segment(
            part::at(c, rr * 0.78, a),
            part::at(c, rr - 0.9 * k, a),
            0.7 * k,
            knurl,
            false,
        );
    }
    b.circle_stroke(c, rr - 0.7 * k, 1.4 * k, p.rim);
    let cr = rr * 0.62;
    b.circle(c, cr + 0.8 * k, Fill::Solid(with_alpha(BLACK, 0.45)));
    b.circle(c, cr, Fill::V(p.cap0, p.cap2));
    b.circle(
        c + egui::vec2(-cr * 0.22, -cr * 0.3),
        cr * 0.45,
        Fill::Solid(with_alpha(p.cap0, 0.55)),
    );
    let a = part::ang(v);
    b.segment(
        part::at(c, cr * 0.1, a),
        part::at(c, rr - 1.6 * k, a),
        (r * 0.09).max(1.8) * k,
        mix(BLACK, p.skirt, 0.15),
        true,
    );
}

/// A knob of the face where the board draws it (the board's `cell`): its name on the
/// baseline `top + 11`, the dial `r` points centred under it, its value 20 under the dial.
#[derive(Copy, Clone, Debug)]
pub(super) struct Kn {
    pub cx: f32,
    pub top: f32,
    pub r: f32,
    /// Half its cell's width.
    pub half: f32,
    /// From its name's line to its track's top. A hero's is 2 points more than the board's
    /// 26: «Q» (and «Freq»'s q) reaches down under the line, and keeps 0.27 em from the
    /// default's notch at 12 o'clock as the small knobs' names do.
    pub drop: f32,
}

impl Kn {
    pub const fn hero(cx: f32, top: f32) -> Kn {
        Kn {
            cx,
            top,
            r: 27.0,
            half: 41.0,
            drop: 28.0,
        }
    }

    pub const fn small(cx: f32, top: f32) -> Kn {
        Kn {
            cx,
            top,
            r: 19.0,
            half: 30.0,
            drop: 26.0,
        }
    }

    /// The dial's centre's y.
    pub fn cy(&self) -> f32 {
        self.top + self.drop + self.r + 5.0
    }

    /// Its value's baseline.
    pub fn value_y(&self) -> f32 {
        self.cy() + self.r + 20.0
    }

    /// Its cell (board): from its name's top to under its value.
    pub fn rect(&self) -> (f32, f32, f32, f32) {
        let bottom = self.value_y() + 6.0;
        (
            self.cx - self.half,
            self.top,
            2.0 * self.half,
            bottom - self.top,
        )
    }
}

/// A knob's cell as the board draws it: its name, the dial with its arc in `col`, its
/// value (mono, the unit apart); the modulation's marks and the focus ring.
#[allow(clippy::too_many_arguments)]
pub(super) fn knob_face(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &AequalisInk,
    kn: &Kn,
    col: Color32,
    st: KitState,
    l: &CellLook<'_>,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    sans(11.5, p.label).put(
        b,
        s,
        m,
        (kn.cx, kn.top + 11.0),
        2.0 * kn.half + 8.0,
        Align2::CENTER_CENTER,
        l.label,
    );
    let c = m.p(kn.cx, kn.cy());
    knob(b, m, p, c, kn.r, kl.value, kl.default, col);
    if st.hovered || st.active {
        b.circle_stroke(c, (kn.r + 9.5) * m.k, m.k, with_alpha(col, 0.45));
    }
    mono(12.5, p.ink).put(
        b,
        s,
        m,
        (kn.cx, kn.value_y()),
        2.0 * kn.half,
        Align2::CENTER_CENTER,
        Src::Str(l.value),
    );
    bd::marks(b, c, (kn.r + 6.0) * m.k, s, st, l);
}

/// Where a cell's value is typed: its foot.
pub(super) fn foot(r: Rect, s: &Style) -> Rect {
    Rect::from_min_max(pos2(r.left(), r.bottom() - 22.0 * s.k), r.max)
}

// ---- small marks -------------------------------------------------------------------------

/// ‹ and › at the two ends of a selector, centred on `cy` (screen).
pub(super) fn chevrons(b: &mut Brush, k: f32, x0: f32, x1: f32, cy: f32, col: Color32) {
    let w = 1.6 * k;
    b.polyline(
        &[
            pos2(x0 + 4.0 * k, cy - 5.0 * k),
            pos2(x0, cy),
            pos2(x0 + 4.0 * k, cy + 5.0 * k),
        ],
        w,
        col,
    );
    b.polyline(
        &[
            pos2(x1 - 4.0 * k, cy - 5.0 * k),
            pos2(x1, cy),
            pos2(x1 - 4.0 * k, cy + 5.0 * k),
        ],
        w,
        col,
    );
}

/// The ••• menu: three round dots from `at` (screen).
pub(super) fn dots(b: &mut Brush, k: f32, at: Pos2, col: Color32) {
    for i in 0..3 {
        b.circle(
            at + egui::vec2(6.0 * k * i as f32, 0.0),
            1.9 * k,
            Fill::Solid(col),
        );
    }
}

/// The band's power: today's small pill, its knob right when on.
pub(super) fn power(b: &mut Brush, m: &Map, p: &AequalisInk, r: Rect, on: bool, col: Color32) {
    let k = m.k;
    let ground = if on { col } else { mix(p.key, BLACK, 0.3) };
    b.rrect(r, r.height() * 0.5, Fill::Solid(ground));
    b.rrect_stroke(r, r.height() * 0.5, 0.6 * k, p.edge);
    let x = if on {
        r.right() - 6.0 * k
    } else {
        r.left() + 6.0 * k
    };
    b.circle(pos2(x, r.center().y), 4.4 * k, Fill::Solid(WHITE));
}
