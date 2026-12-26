//! The parts «La cinta» is drawn with (round 51, sixth batch; `tools/design/r51faces6/lapsus.py`):
//! the matte rubberised case, the plates with their ice stripe, the vacuum-fluorescent screen,
//! the lamp keys (`SwitchShape::Lamp`), the soft rubber knobs (`KnobShape::Soft`) with their
//! value wells, and the words in the board's three letters (sans, its capitals, the mono).

use super::super::board::{self as bd, Map, Words};
use super::super::controls;
use super::super::host::FxHost;
use super::super::{frame, modfx};
use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::{ensure_contrast_all, mix, with_alpha, EXTREMES};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::LapsusInk;
use crate::kit::skin::textures::{self, Tile};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State as KitState, Style};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};

pub(super) const BLACK: Color32 = EXTREMES[0];
pub(super) const WHITE: Color32 = EXTREMES[1];

// ---- lines and words -------------------------------------------------------------------

/// A line of board points across.
pub(super) fn hline(b: &mut Brush, m: &Map, (x0, x1, y): (f32, f32, f32), w: f32, c: Color32) {
    b.hline(m.p(x0, 0.0).x, m.p(x1, 0.0).x, m.p(0.0, y).y, w * m.k, c);
}

/// The board's sans at `size`, 500.
pub(super) fn sans(size: f32, color: Color32) -> Words {
    Words::new(size, color).weight(Weight::Medium)
}

/// The board's sans at 600.
pub(super) fn strong(size: f32, color: Color32) -> Words {
    Words::new(size, color).strong()
}

/// The board's mono at 500.
pub(super) fn mono(size: f32, color: Color32) -> Words {
    let mut w = Words::new(size, color).mono_strong();
    w.size = size;
    w
}

/// The board's capitals (sans 600), `track` of their size apart.
pub(super) fn caps(size: f32, color: Color32, track: f32) -> Words {
    Words::new(size, color).strong().caps(size * track)
}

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

/// A disabled key's word: as dim as 4.5:1 on its key lets it be (round 45's rule).
pub(super) fn off_ink(p: &LapsusInk) -> Color32 {
    // On the key's face as it is lit, top to foot (Paper's top is lighter than `key`).
    ensure_contrast_all(
        mix(p.dim, p.key, p.off),
        &[p.key, mix(p.key, WHITE, 0.07), mix(p.key, BLACK, 0.10)],
        4.6,
    )
}

/// A value as the board prints it in a well: the number in the mono, its unit 2.5 points after
/// it in the sans, dimmer; the pair centred on `cx`, its baseline at `y`.
#[allow(clippy::too_many_arguments)]
pub(super) fn value(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    (cx, y): (f32, f32),
    text: &str,
    size: f32,
    (ink, unit_ink): (Color32, Color32),
) {
    let (num, unit) = bd::split(text);
    let ctx = b.ctx().clone();
    let nw = mono(size, ink);
    let uw = sans(11.0, unit_ink);
    let a = text_w(&ctx, s, m, &nw, Src::Str(num));
    let z = if unit.is_empty() {
        0.0
    } else {
        2.5 + text_w(&ctx, s, m, &uw, Src::Str(unit))
    };
    let x0 = cx - (a + z) * 0.5;
    nw.put(
        b,
        s,
        m,
        (x0, y),
        a + 4.0,
        Align2::LEFT_CENTER,
        Src::Str(num),
    );
    if !unit.is_empty() {
        uw.put(
            b,
            s,
            m,
            (x0 + a + 2.5, y),
            z + 4.0,
            Align2::LEFT_CENTER,
            Src::Str(unit),
        );
    }
}

// ---- the case, the plates, the screen --------------------------------------------------

/// The matte rubberised paint (`Material::Matte`): a soft gradient down, a faint grain.
pub(super) fn case(b: &mut Brush, p: &LapsusInk, body: Rect) {
    b.rect(b.snap_rect(body), Fill::V(p.case0, p.case1));
    let grain = if p.light {
        mix(p.case0, BLACK, 0.3)
    } else {
        mix(p.case0, WHITE, 0.25)
    };
    textures::lay(
        b,
        body,
        Tile::Speck,
        grain,
        if p.light { 0.12 } else { 0.10 },
    );
}

/// A plate at board `(x, y, w, h)`: its shadow, its face lit from the top, its edge and a lip.
pub(super) fn plate(b: &mut Brush, m: &Map, p: &LapsusInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    let r = 6.0 * k;
    b.rrect(
        m.r(x, y + 2.0, w, h),
        r,
        Fill::Solid(with_alpha(BLACK, p.shade)),
    );
    let face = m.r(x, y, w, h);
    b.rrect(
        face,
        r,
        Fill::V(mix(p.plate, WHITE, 0.04), mix(p.plate, BLACK, 0.06)),
    );
    b.rrect_stroke(face, r, k, p.edge);
    hline(
        b,
        m,
        (x + 6.0, x + w - 6.0, y + 1.0),
        0.8,
        with_alpha(WHITE, if p.light { 0.6 } else { 0.10 }),
    );
}

/// A section's name (`Plate::Stripe`): the ice stripe, the capitals, a printed rule to `x + w`.
#[allow(clippy::too_many_arguments)]
pub(super) fn title(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LapsusInk,
    (x, y): (f32, f32),
    w: f32,
    src: Src<'_>,
) {
    b.rrect(m.r(x, y - 10.0, 3.0, 12.0), m.k, Fill::Solid(p.stripe));
    let words = caps(12.0, p.label, 0.12);
    let tw = text_w(b.ctx(), s, m, &words, src);
    let room = w - 9.0;
    words.put(b, s, m, (x + 9.0, y), room, Align2::LEFT_CENTER, src);
    let end = x + 9.0 + tw.min(room) + 8.0;
    if end < x + w - 6.0 {
        hline(b, m, (end, x + w, y - 4.0), 1.0, p.rule);
    }
}

/// A caption over a control (11, the plate's dim capitals).
#[allow(clippy::too_many_arguments)]
pub(super) fn caption(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LapsusInk,
    (x, y): (f32, f32),
    w: f32,
    src: Src<'_>,
) {
    caps(11.0, p.dim, 0.08).put(b, s, m, (x, y), w, Align2::LEFT_CENTER, src);
}

/// The vacuum-fluorescent screen (`Display::Vfd`, dark in every room) at board `(x, y, w, h)`:
/// a black bezel, the deep blue-black glass, its mesh and a sheen.
pub(super) fn vfd(b: &mut Brush, m: &Map, p: &LapsusInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    let bezel = m.r(x - 3.0, y - 3.0, w + 6.0, h + 6.0);
    b.rrect(
        bezel,
        7.0 * k,
        Fill::V(mix(p.vfd, BLACK, 0.5), mix(p.plate, BLACK, 0.55)),
    );
    b.rrect_stroke(bezel, 7.0 * k, k, p.edge);
    let glass = m.r(x, y, w, h);
    b.rrect(glass, 5.0 * k, Fill::V(p.vfd_hi, p.vfd));
    textures::lay_rounded(b, glass, 5.0 * k, Tile::Mesh, p.vgrid, 0.18);
    b.rrect(
        m.r(x, y, w, h * 0.35),
        5.0 * k,
        Fill::V(with_alpha(WHITE, 0.035), with_alpha(WHITE, 0.0)),
    );
}

/// An open curve on the screen, `w` points wide: in Night with the kit's glow round it (the
/// screen's bloom), elsewhere plain.
pub(super) fn trace(b: &mut Brush, m: &Map, p: &LapsusInk, pts: &[Pos2], w: f32, c: Color32) {
    if p.glow > 0.0 {
        let reach = 2.0 * p.glow * m.k;
        b.glow_polyline(pts, w * m.k, c, with_alpha(c, 0.22), reach);
    } else {
        b.polyline(pts, w * m.k, c);
    }
}

// ---- the lamp keys ---------------------------------------------------------------------

/// One row of lamp keys as the board draws it.
#[derive(Copy, Clone)]
pub(super) struct Lamps<'a> {
    /// Board `(x, y, w, h)` of the whole row.
    pub at: (f32, f32, f32, f32),
    pub labels: &'a [Src<'static>],
    pub chosen: Option<usize>,
    /// The keys that take no click (their words dimmed to 4.5:1).
    pub dis: &'a [bool],
    pub size: f32,
}

impl Lamps<'_> {
    /// Key `i`'s board rect (3 points between keys): the keys alike, or — where a word would
    /// not fit its share (a language's longer words, a larger text size) — each as wide as
    /// its word and the room left shared out alike, so no word is cut.
    pub fn key(&self, ctx: &egui::Context, s: &Style, m: &Map, i: usize) -> (f32, f32, f32, f32) {
        let (x, y, w, h) = self.at;
        let n = self.labels.len().max(1);
        let room = w - 3.0 * (n - 1) as f32;
        let kw = room / n as f32;
        let words = strong(self.size, WHITE);
        let mut need = [0.0f32; 8];
        for (slot, lab) in need.iter_mut().zip(self.labels) {
            *slot = text_w(ctx, s, m, &words, *lab) + 8.0;
        }
        let need = &need[..n.min(8)];
        if need.iter().all(|t| *t <= kw) || n > 8 {
            return (x + i as f32 * (kw + 3.0), y, kw, h);
        }
        let spare = ((room - need.iter().sum::<f32>()) / n as f32).max(0.0);
        let left: f32 = need[..i].iter().map(|t| t + spare + 3.0).sum();
        (x + left, y, need[i] + spare, h)
    }
}

/// Paint a row of lamp keys: the chosen one lit ice blue with dark words (a halo in Night),
/// the others raised on the plate; `hover` lifts one a little.
#[allow(clippy::too_many_arguments)]
pub(super) fn lamps(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LapsusInk,
    row: &Lamps<'_>,
    hover: Option<usize>,
) {
    let k = m.k;
    // The words at the row's size, never set smaller to fit.
    let size = row.size;
    for (i, lab) in row.labels.iter().enumerate() {
        let (kx, ky, kw, kh) = row.key(b.ctx(), s, m, i);
        let r = m.r(kx, ky, kw, kh);
        let base = ky + kh * 0.5 + size * 0.36;
        let off = row.dis.get(i).copied().unwrap_or(false);
        if row.chosen == Some(i) {
            if p.glow > 0.0 {
                b.rrect(
                    m.r(kx - 2.0, ky - 2.0, kw + 4.0, kh + 4.0),
                    5.0 * k,
                    Fill::Solid(with_alpha(p.key_on, 0.18)),
                );
            }
            b.rrect(r, 3.0 * k, Fill::V(mix(p.key_on, WHITE, 0.18), p.key_on));
            strong(size, p.key_on_ink).put(
                b,
                s,
                m,
                (kx + kw * 0.5, base),
                kw - 4.0,
                Align2::CENTER_CENTER,
                *lab,
            );
        } else {
            let mut face = p.key;
            if hover == Some(i) && !off {
                face = mix(face, WHITE, if p.light { 0.3 } else { 0.07 });
            }
            b.rrect(
                r,
                3.0 * k,
                Fill::V(mix(face, WHITE, 0.07), mix(face, BLACK, 0.10)),
            );
            b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.edge);
            let ink = if off { off_ink(p) } else { p.label };
            sans(size, ink).put(
                b,
                s,
                m,
                (kx + kw * 0.5, base),
                kw - 4.0,
                Align2::CENTER_CENTER,
                *lab,
            );
        }
    }
}

/// What a click on a row of keys did.
#[derive(Copy, Clone, Debug, Default)]
pub(super) struct Pressed {
    /// The key clicked (not a disabled one, not one whose click learnt).
    pub clicked: Option<usize>,
    /// The key under the pointer.
    pub hover: Option<usize>,
}

/// A row of lamp keys with its hands: a click on a key, `name` for the screen reader and the
/// help; `learn` (a stepped parameter's key) offers right-click learn on every key, as
/// Classic's control does; `radio` false makes them actions (Copy, Paste). Writes the keys'
/// rects to `out` and paints the row.
#[allow(clippy::too_many_arguments)]
pub(super) fn lamp_row(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LapsusInk,
    row: &Lamps<'_>,
    name: &'static str,
    mut learn: Option<(&mut dyn FxHost, &'static str)>,
    radio: bool,
    out: &mut [Rect],
) -> Pressed {
    let mut got = Pressed::default();
    for i in 0..row.labels.len() {
        let (x, y, w, h) = row.key(ui.ctx(), s, m, i);
        let rect = m.r(x, y, w, h);
        if let Some(slot) = out.get_mut(i) {
            *slot = rect;
        }
        let resp = ui.interact(rect, ui.id().with(("tape-key", name, i)), Sense::click());
        let off = row.dis.get(i).copied().unwrap_or(false);
        let word = match row.labels[i] {
            Src::Key(key) => frame::tr(key),
            Src::Str(w) => w,
        };
        resp.widget_info(|| {
            if radio {
                egui::WidgetInfo::selected(
                    egui::WidgetType::RadioButton,
                    !off,
                    row.chosen == Some(i),
                    word,
                )
            } else {
                egui::WidgetInfo::labeled(egui::WidgetType::Button, !off, word)
            }
        });
        if resp.hovered() {
            got.hover = Some(i);
            let caps = if learn.is_some() {
                Caps::PARAM
            } else {
                Caps::NONE
            };
            hint::set_text(ui.ctx(), name, "", caps);
        }
        let learnt = match learn.as_mut() {
            Some((host, key)) => controls::stepped_offer(ui, s, &mut **host, key, name, &resp),
            None => false,
        };
        if resp.clicked() && !learnt && !off {
            got.clicked = Some(i);
        }
    }
    with_brush(ui.painter(), |b| lamps(b, s, m, p, row, got.hover));
    got
}

// ---- the soft knobs --------------------------------------------------------------------

/// A soft rubber knob (`KnobShape::Soft`) `r` board points round `c` (screen): the dark track
/// outside it, the value's ice arc from the parameter's default, the default's notch (where it
/// is no end), the matte body with its satin rim and cap, the ice dot for its pointer.
#[allow(clippy::too_many_arguments)]
pub(super) fn soft(
    b: &mut Brush,
    m: &Map,
    p: &LapsusInk,
    c: Pos2,
    r: f32,
    (v, default): (f32, f32),
    off: bool,
    hot: bool,
) {
    let k = m.k;
    let ice = if off { mix(p.ice, p.plate, 0.5) } else { p.ice };
    b.arc(
        c,
        (r + 4.0) * k,
        part::ang(0.0),
        part::ang(1.0),
        3.0 * k,
        p.track,
        true,
    );
    if (v - default).abs() > 1e-3 {
        b.arc(
            c,
            (r + 4.0) * k,
            part::ang(v.min(default)),
            part::ang(v.max(default)),
            3.0 * k,
            ice,
            true,
        );
    }
    if default > 1e-3 && default < 1.0 - 1e-3 {
        let a = part::ang(default);
        b.segment(
            part::at(c, (r + 7.0) * k, a),
            part::at(c, (r + 10.5) * k, a),
            1.8 * k,
            if off { off_ink(p) } else { p.ink },
            false,
        );
    }
    if hot && !off {
        b.circle_stroke(c, (r + 13.0) * k, k, with_alpha(p.ice, 0.35));
    }
    let rr = r * k;
    part::round_shadow(
        b,
        c + vec2(0.0, 1.5 * k),
        rr,
        2.5 * k,
        BLACK,
        if p.light { 0.22 } else { 0.5 },
    );
    let body = p.body;
    b.circle(
        c,
        rr,
        Fill::Stops(&[
            (0.0, mix(body, WHITE, if p.light { 0.6 } else { 0.14 })),
            (0.7, body),
            (1.0, mix(body, BLACK, if p.light { 0.1 } else { 0.28 })),
        ]),
    );
    b.circle_stroke(c, rr - 0.7 * k, 1.5 * k, p.rim);
    b.circle(
        c,
        rr * 0.72,
        Fill::V(
            mix(body, WHITE, if p.light { 0.5 } else { 0.10 }),
            mix(body, BLACK, if p.light { 0.04 } else { 0.10 }),
        ),
    );
    let dot = part::at(c, rr * 0.6, part::ang(v));
    b.dot(dot, (r * 0.11).max(2.6) * k, ice);
}

/// A knob of the deck where the board draws it (`knob_cell`): its name's baseline at
/// `top + 10`, its centre `top + 26 + r` down, its value's well `r + 9` under the centre, `ww`
/// wide and 20 tall; `half` the cell's half width (its neighbours' room).
#[derive(Copy, Clone, Debug)]
pub(super) struct Kn {
    pub key: &'static str,
    pub cx: f32,
    pub top: f32,
    pub ww: f32,
    pub half: f32,
    pub pill: fn(f32, &mut String),
}

/// The knobs' radius on the board.
pub(super) const KNOB_R: f32 = 20.0;

impl Kn {
    /// Its centre (board).
    pub fn c(&self) -> (f32, f32) {
        (self.cx, self.top + 26.0 + KNOB_R)
    }

    /// Its value's well (board): 6 under the knob, 18 high (the board's 9 and 20 ran the
    /// well onto its plate's foot).
    pub fn well(&self) -> (f32, f32, f32, f32) {
        let (_, cy) = self.c();
        (self.cx - self.ww * 0.5, cy + KNOB_R + 6.0, self.ww, WELL_H)
    }

    /// Its cell (board): from its name to the foot of its well.
    pub fn rect(&self) -> (f32, f32, f32, f32) {
        let (_, wy, _, wh) = self.well();
        (
            self.cx - self.half,
            self.top,
            2.0 * self.half,
            wy + wh - self.top,
        )
    }
}

/// A value well's height (board).
const WELL_H: f32 = 18.0;

/// The foot of a cell, where its value is printed and typed: its well's height, across it.
fn foot(r: Rect, s: &Style) -> Rect {
    Rect::from_min_max(pos2(r.left(), r.bottom() - WELL_H * s.k), r.max)
}

/// A knob's cell as the board draws it: its name, the soft knob, its value in its well; the
/// modulation's marks.
fn knob_face(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LapsusInk,
    kn: &Kn,
    st: KitState,
    l: &CellLook<'_>,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let off = st.disabled;
    let label = if off { off_ink(p) } else { p.label };
    // A point over the board's 10: clear of the default's notch at larger text sizes.
    sans(11.5, label).put(
        b,
        s,
        m,
        (kn.cx, kn.top + 9.0),
        2.0 * kn.half,
        Align2::CENTER_CENTER,
        l.label,
    );
    let (cx, cy) = kn.c();
    let c = m.p(cx, cy);
    soft(
        b,
        m,
        p,
        c,
        KNOB_R,
        (kl.value, kl.default),
        off,
        st.hovered || st.active,
    );
    let (wx, wy, ww, wh) = kn.well();
    part::well(
        b,
        m.r(wx, wy, ww, wh),
        2.0 * m.k,
        p.well,
        p.well_edge,
        WHITE,
        m.k,
    );
    let ink = if off { off_ink(p) } else { p.ink };
    value(
        b,
        s,
        m,
        (cx, wy + wh * 0.5 + 12.0 * 0.36),
        l.value,
        12.0,
        (ink, if off { ink } else { p.dim }),
    );
    bd::marks(b, c, (KNOB_R + 6.0) * m.k, s, st, l);
}

/// A knob on its parameter: the kit's cell with every gesture (drag, wheel, keys, typing,
/// reset, its menu, learn, modulation), one undo step per gesture. Returns its rect on screen.
pub(super) fn cell(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LapsusInk,
    kn: &Kn,
) -> Rect {
    let (x, y, w, h) = kn.rect();
    let r = m.r(x, y, w, h);
    let spec = host.spec();
    let Some(info) = spec.param(kn.key) else {
        return r;
    };
    let v = spec.get(kn.key);
    let paint = |b: &mut Brush, _rect: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        knob_face(b, s, m, p, kn, st, l);
    };
    let pill = kn.pill;
    let mut c = bd::at(ui, r);
    let out = controls::Cell::param(info, v)
        .size(controls::Size::M)
        .format(&pill)
        .face(controls::Face {
            size: r.size() / s.k,
            value: foot,
            paint: &paint,
        })
        .show_in(&mut c, s, host, kn.key);
    if let Some(v) = out.changed {
        host.set(kn.key, v, Some(kn.key));
    }
    if out.done {
        host.end_gesture();
    }
    r
}

/// The knobs' readouts: milliseconds, a share, decibels, a note's name.
pub(super) fn ms(v: f32, b: &mut String) {
    modfx::ms_pill(v, b);
}

pub(super) fn pct(v: f32, b: &mut String) {
    modfx::pct_pill(v, b);
}

pub(super) fn db(v: f32, b: &mut String) {
    modfx::db_pill(v, b);
}

pub(super) fn note(v: f32, b: &mut String) {
    super::note_pill(v, b);
}
