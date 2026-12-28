//! «La costura»'s parts (round 51, sixth batch; `tools/design/r51faces6/loquax.py`): the
//! words as the board prints them on the brushed plates, the plates themselves, the
//! chicken-head knobs with their pivot screw, the rockers, the pilot lamps, the wells the
//! values read in, and a knob's cell on its parameter with every gesture of the kit's.
//! Colours from the board's palette ([`LoquaxInk`]); sizes in board points, placed through
//! the face's [`Map`].

use super::super::board::{self as bd, Map, Words};
use super::super::controls;
use super::super::frame;
use super::super::host::FxHost;
use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha, EXTREMES};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::LoquaxInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State as KitState, Style};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};
use std::f32::consts::{FRAC_PI_2, PI};
use std::fmt::Write as _;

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

/// Printed on a plate or the glass (the board's `s.text`): the sans at `weight`, letters
/// `track` of their size apart.
pub(super) fn print(size: f32, color: Color32, weight: Weight, track: f32) -> Words {
    let mut w = Words::new(size, color).weight(weight);
    w.spacing = size * track;
    w
}

/// [`print`] in capitals (the board's `upper=True`).
pub(super) fn caps(size: f32, color: Color32, weight: Weight, track: f32) -> Words {
    Words::new(size, color).weight(weight).caps(size * track)
}

/// The board's mono at 500 (the needles' readings).
pub(super) fn mono(size: f32, color: Color32) -> Words {
    let mut w = Words::new(size, color).mono_strong();
    w.size = size;
    w
}

/// An engraved section name at board `(x, y)` with its lit bar before it (green for the
/// voice's sections, violet for the carrier's) and its printed rule to `x + w` (the board's
/// `heading`).
#[allow(clippy::too_many_arguments)]
pub(super) fn heading(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LoquaxInk,
    (x, y): (f32, f32),
    w: f32,
    src: Src<'_>,
    bar: Color32,
) {
    let k = m.k;
    b.rrect(m.r(x, y - 10.0, 3.0, 12.0), 1.2 * k, Fill::Solid(bar));
    let words = caps(12.0, p.label, Weight::SemiBold, 0.12);
    let tw = text_w(b.ctx(), s, m, &words, src).min(w - 9.0);
    words.put(b, s, m, (x + 9.0, y), w - 9.0, Align2::LEFT_CENTER, src);
    let rx = x + 9.0 + tw + 10.0;
    if rx + 8.0 < x + w {
        b.hline(
            m.p(rx, 0.0).x,
            m.p(x + w, 0.0).x,
            m.p(0.0, y - 4.0).y,
            0.8 * k,
            with_alpha(p.rule, 0.5),
        );
    }
}

/// A small printed caption over a group of controls (the board's `sub`, today's «HOLD»).
#[allow(clippy::too_many_arguments)]
pub(super) fn sub(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LoquaxInk,
    (x, y): (f32, f32),
    w: f32,
    src: Src<'_>,
) {
    caps(11.0, p.dim, Weight::SemiBold, 0.08).put(b, s, m, (x, y), w, Align2::LEFT_CENTER, src);
}

/// A value as the board prints it in a well: the number in the sans at 12.5, its unit 3
/// points after it at 11 in the dim ink, the pair centred on `cx`, on the baseline `y`.
/// Its width (board points).
pub(super) fn value(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LoquaxInk,
    (cx, y): (f32, f32),
    text: &str,
) -> f32 {
    let (num, unit) = bd::split(text);
    let ctx = b.ctx().clone();
    let nw = print(12.5, p.ink, Weight::Medium, 0.0);
    let uw = print(11.0, p.dim, Weight::Medium, 0.0);
    let a = text_w(&ctx, s, m, &nw, Src::Str(num));
    // 4 points between number and unit (the board's 3 reads glued at 200 %), a third of the
    // unit's size in text where a larger text size grows the words past the board.
    let gap = 4.0f32.max(0.36 * 11.0 * m.tk * s.t.text_scale / m.k);
    let z = if unit.is_empty() {
        0.0
    } else {
        gap + text_w(&ctx, s, m, &uw, Src::Str(unit))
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
            (x0 + a + gap, y),
            z + 4.0,
            Align2::LEFT_CENTER,
            Src::Str(unit),
        );
    }
    a + z
}

/// The width a value's well takes (board points): 54 or the value and 18 more.
pub(super) fn well_w(ctx: &egui::Context, s: &Style, m: &Map, p: &LoquaxInk, text: &str) -> f32 {
    let (num, unit) = bd::split(text);
    let a = text_w(
        ctx,
        s,
        m,
        &print(12.5, p.ink, Weight::Medium, 0.0),
        Src::Str(num),
    );
    let z = if unit.is_empty() {
        0.0
    } else {
        3.0 + text_w(
            ctx,
            s,
            m,
            &print(11.0, p.dim, Weight::Medium, 0.0),
            Src::Str(unit),
        )
    };
    (a + z + 18.0).max(54.0)
}

/// A recessed well centred on `cx` from `y`, 20 points tall, and the value in it.
#[allow(clippy::too_many_arguments)]
pub(super) fn well(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LoquaxInk,
    (cx, y): (f32, f32),
    text: &str,
) {
    let w = well_w(&b.ctx().clone(), s, m, p, text);
    part::well(
        b,
        m.r(cx - w * 0.5, y, w, 20.0),
        3.0 * m.k,
        p.well,
        p.well_edge,
        WHITE,
        m.k,
    );
    value(b, s, m, p, (cx, y + 14.5), text);
}

// ---- the readouts' words -----------------------------------------------------------------

/// `v` with `dec` decimals and its sign when it is not zero, a true minus.
pub(super) fn plus(v: f32, dec: usize, b: &mut String) {
    let q = 10f32.powi(dec as i32);
    let r = (v * q).round() / q;
    if r > 0.0 {
        let _ = write!(b, "+{r:.dec$}");
    } else if r < 0.0 {
        let _ = write!(b, "\u{2212}{:.dec$}", -r);
    } else {
        let _ = write!(b, "{:.dec$}", 0.0);
    }
}

/// A share: "50 %".
fn pct(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0} %", v * 100.0);
}

/// A time: "2.0 ms", "180 ms", "1.20 s".
fn ms(v: f32, b: &mut String) {
    if v >= 1_000.0 {
        let _ = write!(b, "{:.2} s", v / 1_000.0);
    } else if v >= 99.95 {
        let _ = write!(b, "{v:.0} ms");
    } else {
        let _ = write!(b, "{v:.1} ms");
    }
}

/// A frequency: "100 Hz", "5.0 kHz".
fn hz(v: f32, b: &mut String) {
    if v >= 999.5 {
        let _ = write!(b, "{:.1} kHz", v / 1_000.0);
    } else {
        let _ = write!(b, "{v:.0} Hz");
    }
}

/// A level: "+0.5 dB", "−45.0 dB".
fn db(v: f32, b: &mut String) {
    plus(v, 1, b);
    b.push_str(" dB");
}

/// The formant: "+0.0 st" (zero keeps its sign, as the board prints it).
fn st(v: f32, b: &mut String) {
    let r = (v * 10.0).round() / 10.0;
    if r < 0.0 {
        let _ = write!(b, "\u{2212}{:.1} st", -r);
    } else {
        let _ = write!(b, "+{:.1} st", r.abs());
    }
}

/// The tilt in whole words a well holds: "+0.0 dB" (its name says per octave).
fn tilt(v: f32, b: &mut String) {
    let r = (v * 10.0).round() / 10.0;
    if r < 0.0 {
        let _ = write!(b, "\u{2212}{:.1} dB", -r);
    } else {
        let _ = write!(b, "+{:.1} dB", r.abs());
    }
}

/// The band shift: "0.00", "+3.00".
fn shift(v: f32, b: &mut String) {
    plus(v, 2, b);
}

/// The detune: "+12 ct".
fn cents(v: f32, b: &mut String) {
    plus(v, 0, b);
    b.push_str(" ct");
}

/// A whole number: the bands, the copies.
fn whole(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.0}");
}

/// The octave: "0", "+1", "−2".
fn octave(v: f32, b: &mut String) {
    plus(v.round(), 0, b);
}

/// The bands' width: "1.00 ×".
fn times(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.2} \u{d7}");
}

/// Each knob's readout, by key.
pub(super) fn pill_of(key: &str) -> fn(f32, &mut String) {
    match key {
        "att" | "rel" | "satt" | "srel" => ms,
        "lo" | "hi" | "sibhz" => hz,
        "out" | "slevel" | "rgate" => db,
        "formant" => st,
        "tilt" => tilt,
        "bshift" => shift,
        "detune" => cents,
        "bands" | "uni" => whole,
        "oct" => octave,
        "width" => times,
        "rnote" => super::super::fxa_cells::note_pill,
        _ => pct,
    }
}

// ---- the plates --------------------------------------------------------------------------

/// A brushed aluminium plate at board `(x, y, w, h)` (`Material::Brushed`, the board's
/// `panel`): its shadow, the plate's fall, fine horizontal grain, a lit top edge.
pub(super) fn plate(b: &mut Brush, m: &Map, p: &LoquaxInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 1.5, w, h),
        6.0 * k,
        Fill::Solid(with_alpha(BLACK, p.shade)),
    );
    let r = m.r(x, y, w, h);
    b.rrect(r, 6.0 * k, Fill::V(p.plate, p.plate_lo));
    b.rrect_stroke(r, 6.0 * k, k, p.edge);
    let (grain, alpha) = if p.light {
        (BLACK, 0.02)
    } else {
        (WHITE, 0.025)
    };
    let (x0, x1) = (m.p(x + 2.0, 0.0).x, m.p(x + w - 2.0, 0.0).x);
    let mut yy = y + 3.0;
    while yy < y + h - 2.0 {
        b.hline(x0, x1, m.p(0.0, yy).y, 0.4 * k, with_alpha(grain, alpha));
        yy += 2.0;
    }
    b.hline(
        m.p(x + 6.0, 0.0).x,
        m.p(x + w - 6.0, 0.0).x,
        m.p(0.0, y + 0.8).y,
        0.8 * k,
        with_alpha(WHITE, if p.light { 0.7 } else { 0.12 }),
    );
}

/// A pilot lamp at board `(cx, cy)`, `r` points: lit, a glow round a bright lens; dark,
/// an unlit lens in its ring.
pub(super) fn lamp(
    b: &mut Brush,
    m: &Map,
    p: &LoquaxInk,
    (cx, cy): (f32, f32),
    r: f32,
    on: bool,
    col: Color32,
) {
    let k = m.k;
    let c = m.p(cx, cy);
    if on {
        let halo = r * 2.4 * k;
        b.radial(
            Rect::from_center_size(c, vec2(2.0 * halo, 2.0 * halo)),
            c,
            vec2(halo, halo),
            &[(0.0, with_alpha(col, 0.5)), (1.0, with_alpha(col, 0.0))],
            12,
        );
        b.circle(
            c,
            r * k,
            Fill::V(mix(col, WHITE, 0.55), mix(col, BLACK, 0.35)),
        );
    } else {
        b.circle(c, r * k, Fill::Solid(mix(p.body, BLACK, 0.15)));
        b.circle_stroke(c, r * k, 0.6 * k, BLACK);
    }
}

// ---- the knobs ---------------------------------------------------------------------------

/// A chicken head (`KnobShape::ChickenHead`, the board's `chicken`) at `c` (screen), its body
/// `r` board points: a printed scale of eleven ticks, the track, the value an arc from the
/// default in `col`, the default's notch where it is not an end, the dark body with its lit
/// rim, the tapered head pointing with its cream line, the pivot's screw.
#[allow(clippy::too_many_arguments)]
pub(super) fn chicken(
    b: &mut Brush,
    m: &Map,
    p: &LoquaxInk,
    c: Pos2,
    r: f32,
    v: f32,
    d: f32,
    col: Color32,
) {
    let k = m.k;
    for i in 0..11 {
        let a = part::ang(i as f32 / 10.0);
        let end = if i == 0 || i == 10 { 11.0 } else { 9.5 };
        b.segment(
            part::at(c, (r + 7.0) * k, a),
            part::at(c, (r + end) * k, a),
            1.1 * k,
            with_alpha(p.tick, 0.85),
            false,
        );
    }
    let (a0, a1) = (part::ang(0.0), part::ang(1.0));
    b.arc(c, (r + 4.0) * k, a0, a1, 2.4 * k, p.track, true);
    if (v - d).abs() > 1e-3 {
        b.arc(
            c,
            (r + 4.0) * k,
            part::ang(v.min(d)),
            part::ang(v.max(d)),
            2.6 * k,
            col,
            true,
        );
    }
    if d > 0.002 && d < 0.998 {
        let a = part::ang(d);
        b.segment(
            part::at(c, (r + 6.0) * k, a),
            // One point past the ticks: long enough to read as the default, short of the
            // knob's name above it.
            part::at(c, (r + 10.5) * k, a),
            1.6 * k,
            p.notch,
            false,
        );
    }
    let rr = r * k;
    part::round_shadow(b, c, rr, 2.5 * k, BLACK, 0.55);
    b.circle(c, rr, Fill::V(mix(p.body, WHITE, 0.22), p.body));
    b.circle_stroke(c, rr - 0.7 * k, 1.4 * k, p.rim);
    let a = part::ang(v);
    let head = [
        part::at(c, rr + 2.0 * k, a),
        part::at(c, rr * 0.36, a + FRAC_PI_2),
        part::at(c, rr * 0.62, a + PI),
        part::at(c, rr * 0.36, a - FRAC_PI_2),
    ];
    let mut shadow = head;
    for q in shadow.iter_mut() {
        *q += vec2(0.0, 1.5 * k);
    }
    b.polygon(&shadow, with_alpha(BLACK, 0.45));
    b.polygon(&head, mix(p.body, WHITE, 0.2));
    b.polyline(
        &[head[0], head[1], head[2], head[3], head[0]],
        0.6 * k,
        BLACK,
    );
    b.segment(
        part::at(c, rr * 0.1, a),
        part::at(head[0], 2.5 * k, a + PI),
        1.8 * k,
        mix(WHITE, p.notch, 0.3),
        true,
    );
    b.circle(
        c,
        (r * 0.13).max(2.4) * k,
        Fill::V(mix(WHITE, BLACK, 0.21), mix(WHITE, BLACK, 0.63)),
    );
}

/// A knob of the face where the board draws it (the board's `cell`): its name on the
/// baseline `top + 11`, the chicken head `r` points centred at `top + 26 + r`, its value's
/// well 13 under it; `half` its cell's half width; `violet` the carrier's.
#[derive(Copy, Clone, Debug)]
pub(super) struct Kn {
    pub key: &'static str,
    pub label: &'static str,
    pub cx: f32,
    pub top: f32,
    pub r: f32,
    pub half: f32,
    pub violet: bool,
}

/// A knob of the deck.
pub(super) const fn kn(
    key: &'static str,
    label: &'static str,
    cx: f32,
    top: f32,
    r: f32,
    half: f32,
    violet: bool,
) -> Kn {
    Kn {
        key,
        label,
        cx,
        top,
        r,
        half,
        violet,
    }
}

impl Kn {
    /// Its centre's y (board).
    pub fn cy(&self) -> f32 {
        self.top + 26.0 + self.r
    }

    /// Its well's top (board).
    pub fn well_y(&self) -> f32 {
        self.cy() + self.r + 13.0
    }

    /// Its cell (board): from over its name to under its well.
    pub fn rect(&self) -> (f32, f32, f32, f32) {
        let top = self.top - 2.0;
        (
            self.cx - self.half,
            top,
            2.0 * self.half,
            self.well_y() + 21.0 - top,
        )
    }
}

/// Where a cell's value is typed: its foot, the well.
fn foot(r: Rect, s: &Style) -> Rect {
    Rect::from_min_max(pos2(r.left(), r.bottom() - 23.0 * s.k), r.max)
}

/// A knob's cell as the board draws it: its name, the chicken head, its well and value;
/// the modulation's marks and the focus ring.
#[allow(clippy::too_many_arguments)]
fn knob_face(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LoquaxInk,
    kn: &Kn,
    st: KitState,
    l: &CellLook<'_>,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let col = if kn.violet { p.vk } else { p.acc };
    print(11.5, p.label, Weight::Medium, 0.0).put(
        b,
        s,
        m,
        (kn.cx, kn.top + 9.0),
        2.0 * kn.half + 8.0,
        Align2::CENTER_CENTER,
        Src::Key(kn.label),
    );
    let c = m.p(kn.cx, kn.cy());
    chicken(b, m, p, c, kn.r, kl.value, kl.default, col);
    if st.hovered || st.active {
        b.circle_stroke(c, (kn.r + 14.0) * m.k, m.k, with_alpha(col, 0.35));
    }
    well(b, s, m, p, (kn.cx, kn.well_y()), l.value);
    bd::marks(b, c, (kn.r + 6.0) * m.k, s, st, l);
}

/// A knob on its parameter: the kit's cell with every gesture (drag, wheel, keys, typing,
/// reset, its menu, learn, modulation), one undo step per gesture, named as Classic names
/// it (the parameter's name). Returns its rect on screen.
pub(super) fn cell(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LoquaxInk,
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
    let pill = pill_of(kn.key);
    let mut c = bd::at(ui, r);
    let out = controls::Cell::param(info, v)
        .size(controls::Size::M)
        .label(Src::Key(kn.label))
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

// ---- the rockers -------------------------------------------------------------------------

/// A rocker on a stepped parameter (`SwitchShape::Rocker`, the board's `rocker`): its
/// parameter, its faces' words (two or three), where it stands (board), its words' size,
/// whether it is the carrier's (violet).
#[derive(Copy, Clone, Debug)]
pub(super) struct Rk {
    pub key: &'static str,
    pub words: &'static [&'static str],
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
    pub size: f32,
    pub violet: bool,
}

/// The faces' widths (board): equal where every word fits its share, else each its word
/// and an even part of what is left (or its part of the rocker when nothing is).
fn widths(ctx: &egui::Context, s: &Style, m: &Map, p: &LoquaxInk, rk: &Rk) -> [f32; 3] {
    let n = rk.words.len().clamp(1, 3);
    let words = print(rk.size, p.ink, Weight::SemiBold, 0.0);
    let mut need = [0.0f32; 3];
    for (slot, word) in need.iter_mut().zip(rk.words) {
        *slot = text_w(ctx, s, m, &words, Src::Key(word)) + 16.0;
    }
    let even = rk.w / n as f32;
    if need[..n].iter().all(|w| *w <= even) {
        return [even; 3];
    }
    let sum: f32 = need[..n].iter().sum();
    let mut out = [0.0f32; 3];
    for (o, w) in out.iter_mut().zip(need).take(n) {
        *o = if sum <= rk.w {
            w + (rk.w - sum) / n as f32
        } else {
            w * rk.w / sum
        };
    }
    out
}

/// A rocker: a click presses a face in (the others come out), one undo step; each face's
/// menu offers automation and learn, named as Classic names the switch (the parameter's
/// name); the help line names it and the face. Where its faces stand on screen, in `out`.
pub(super) fn rocker(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LoquaxInk,
    rk: &Rk,
    out: &mut [Rect; 3],
) {
    let ctx = ui.ctx().clone();
    let name = host
        .spec()
        .param(rk.key)
        .map_or("", |i| frame::tr(i.label_key));
    let ws = widths(&ctx, s, m, p, rk);
    let now = host.spec().get(rk.key).round().max(0.0) as usize;
    let mut hover = None;
    let mut x = rk.x;
    for (i, word) in rk.words.iter().enumerate().take(3) {
        let r = m.r(x, rk.y, ws[i], rk.h);
        out[i] = r;
        let chosen = now == i;
        let resp = ui.interact(
            r,
            ui.id().with(("costura-rocker", rk.key, i)),
            Sense::click(),
        );
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, chosen, frame::tr(word))
        });
        let learnt = controls::stepped_offer(ui, s, host, rk.key, name, &resp);
        if resp.clicked() && !learnt && !chosen {
            host.set(rk.key, i as f32, None);
        }
        if resp.hovered() {
            hover = Some(i);
            hint::set_text(&ctx, name, frame::tr(word), Caps::NONE);
        }
        x += ws[i];
    }
    let now = host.spec().get(rk.key).round().max(0.0) as usize;
    with_brush(ui.painter(), |b| {
        paint_rocker(b, s, m, p, rk, &ws, now, hover)
    });
}

/// A rocker as the board draws it: a dark trough, the chosen face pressed and lit with its
/// lamp line, fine rules between the faces left out.
#[allow(clippy::too_many_arguments)]
fn paint_rocker(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LoquaxInk,
    rk: &Rk,
    ws: &[f32; 3],
    now: usize,
    hover: Option<usize>,
) {
    let k = m.k;
    let col = if rk.violet { p.vk } else { p.acc };
    let (y, h) = (rk.y, rk.h);
    let trough = m.r(rk.x, y, rk.w, h);
    b.rrect(trough, 4.0 * k, Fill::Solid(mix(p.key, BLACK, 0.35)));
    b.rrect_stroke(trough, 4.0 * k, 0.8 * k, p.edge);
    let mut a = rk.x;
    for (i, word) in rk.words.iter().enumerate().take(3) {
        let z = a + ws[i];
        let chosen = i == now;
        if chosen {
            let f = m.r(a + 2.0, y + 2.0, z - a - 4.0, h - 4.0);
            b.rrect(f, 3.0 * k, Fill::V(mix(p.key_on, WHITE, 0.1), p.key_on));
            b.rrect_stroke(f, 3.0 * k, 0.9 * k, col);
            b.hline(
                m.p(a + 8.0, 0.0).x,
                m.p(z - 8.0, 0.0).x,
                m.p(0.0, y + h - 4.0).y,
                1.8 * k,
                col,
            );
        } else {
            if hover == Some(i) {
                b.rrect(
                    m.r(a + 2.0, y + 2.0, z - a - 4.0, h - 4.0),
                    3.0 * k,
                    Fill::Solid(with_alpha(WHITE, 0.06)),
                );
            }
            if i > 0 && i != now + 1 {
                b.vline(
                    m.p(a, 0.0).x,
                    m.p(0.0, y + 6.0).y,
                    m.p(0.0, y + h - 6.0).y,
                    0.8 * k,
                    with_alpha(p.dim, 0.45),
                );
            }
        }
        let (ink, weight) = if chosen {
            (p.ink, Weight::SemiBold)
        } else {
            (p.label, Weight::Medium)
        };
        print(rk.size, ink, weight, 0.0).put(
            b,
            s,
            m,
            ((a + z) * 0.5, y + h * 0.5 + rk.size * 0.34),
            z - a - 6.0,
            Align2::CENTER_CENTER,
            Src::Key(word),
        );
        a = z;
    }
}
