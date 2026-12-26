//! «Cajones»'s parts (round 51, sixth batch; `tools/design/r51faces6/purus.py`): the words
//! as the board prints them on the enamel and the glass, the hammered plate and drawers,
//! the dial knobs with their printed scale, the bat levers on their hex nuts, the pilot
//! lamps, the push keys with their lamp strips, the engraved maker's plate, the wells the
//! values read in, and a knob's cell on its parameter with every gesture of the kit's.
//! Colours from the board's palette ([`PurusInk`]); sizes in board points, placed through
//! the face's [`Map`].

use super::super::board::{self as bd, Map, Words};
use super::super::controls;
use super::super::frame;
use super::super::host::FxHost;
use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha, EXTREMES};
use crate::kit::skin::boards::PurusInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, State as KitState, Style};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};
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

/// The skin's lettering (the board's `word`): condensed capitals at 600, letters `track`
/// of their size apart.
pub(super) fn cond(size: f32, color: Color32, track: f32) -> Words {
    let mut w = Words::new(size, color).caps(size * track);
    w.face = Some((Weight::SemiBold, true));
    w
}

/// The sans at 500 (the board's running words: statuses, the glass's notes).
pub(super) fn sans(size: f32, color: Color32) -> Words {
    Words::new(size, color).weight(Weight::Medium)
}

/// The board's mono at 500 (values, scales).
pub(super) fn mono(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_strong()
}

/// `text` in `w` cut into two lines that fit `width` (board points), evened (the model line
/// under the plate).
pub(super) fn two_lines(
    ctx: &egui::Context,
    s: &Style,
    m: &Map,
    w: &Words,
    text: &str,
    width: f32,
) -> (String, String) {
    if text_w(ctx, s, m, w, Src::Str(text)) <= width {
        return (text.to_string(), String::new());
    }
    // The break that evens the two lines (the narrower the longer of them, the better), so
    // no word is left alone on the second: «… para / zumbidos, clics y salas».
    let mut cut = 0;
    let mut best = f32::INFINITY;
    for (i, c) in text.char_indices() {
        if c != ' ' {
            continue;
        }
        let a = text_w(ctx, s, m, w, Src::Str(&text[..i]));
        let z = text_w(ctx, s, m, w, Src::Str(&text[i + 1..]));
        if a <= width && z <= width && a.max(z) < best {
            best = a.max(z);
            cut = i;
        }
    }
    if cut == 0 {
        return (text.to_string(), String::new());
    }
    (text[..cut].to_string(), text[cut + 1..].to_string())
}

// ---- the readouts' words -----------------------------------------------------------------

/// A signed level with its sign always (the board's "+0.0 dB"), a true minus.
fn db(v: f32, b: &mut String) {
    let r = (v * 10.0).round() / 10.0;
    if r < 0.0 {
        let _ = write!(b, "\u{2212}{:.1} dB", -r);
    } else {
        let _ = write!(b, "+{:.1} dB", r.abs());
    }
}

/// An amount taken away, unsigned: "40.0 dB" (the notches' depth, the room's reduction —
/// as the glass writes them, «depth 40 dB», «down 12.0 dB»).
fn amount(v: f32, b: &mut String) {
    let _ = write!(b, "{:.1} dB", ((v * 10.0).round() / 10.0).abs());
}

/// A frequency to the hundredth: "50.00 Hz".
fn hz2(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.2} Hz");
}

/// A share: "100 %".
fn pct(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0} %", v * 100.0);
}

/// A whole number: the harmonics.
fn whole(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0}", v.round());
}

/// The sensitivity: "0.50".
fn two(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.2}");
}

/// The decay time, set in seconds, read in milliseconds as the cards read it: "800 ms",
/// "2.40 s".
fn t60(v: f32, b: &mut String) {
    if v >= 1.0 {
        let _ = write!(b, "{v:.2} s");
    } else {
        let _ = write!(b, "{:.0} ms", v * 1_000.0);
    }
}

/// The early part kept: "50.0 ms".
fn keep(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.1} ms");
}

/// How the hum's frequency is had: its name.
fn mode(v: f32, b: &mut String) {
    b.push_str(frame::tr(match v.round() as i32 {
        1 => "fx.purus.hmode.1",
        2 => "fx.purus.hmode.2",
        _ => "fx.purus.hmode.0",
    }));
}

/// Each knob's readout, by key.
pub(super) fn pill_of(key: &str) -> fn(f32, &mut String) {
    match key {
        "hmode" => mode,
        "hhz" | "hwidth" => hz2,
        "hharm" => whole,
        "hdepth" | "vamount" => amount,
        "vdirect" | "hout" | "cout" | "vout" | "out" => db,
        "csens" => two,
        "vt60" => t60,
        "vkeep" => keep,
        _ => pct,
    }
}

/// A value as the board prints it in a well: the number in the mono at 12.5, its unit 4
/// points after it at 11 in the dim ink, the pair centred on `cx`, on the baseline `y`
/// (a word with no number — the mode's name — in the sans, centred).
pub(super) fn value(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &PurusInk,
    (cx, y): (f32, f32),
    room: f32,
    text: &str,
) {
    let (num, unit) = bd::split(text);
    let ctx = b.ctx().clone();
    if !num.chars().any(|c| c.is_ascii_digit()) {
        sans(12.0, p.v_ink).put(b, s, m, (cx, y), room, Align2::CENTER_CENTER, Src::Str(num));
        return;
    }
    let nw = mono(12.5, p.v_ink);
    let uw = sans(11.0, p.v_dim);
    let a = text_w(&ctx, s, m, &nw, Src::Str(num));
    let z = if unit.is_empty() {
        0.0
    } else {
        4.0 + text_w(&ctx, s, m, &uw, Src::Str(unit))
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
            (x0 + a + 4.0, y),
            z + 4.0,
            Align2::LEFT_CENTER,
            Src::Str(unit),
        );
    }
}

/// A recessed well `w` wide centred on `cx` from `y`, 21 points tall, and the value in it.
#[allow(clippy::too_many_arguments)]
pub(super) fn well(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &PurusInk,
    (cx, y): (f32, f32),
    w: f32,
    text: &str,
) {
    part::well(
        b,
        m.r(cx - w * 0.5, y, w, 21.0),
        3.0 * m.k,
        p.well,
        p.well_edge,
        WHITE,
        m.k,
    );
    value(b, s, m, p, (cx, y + 15.0), w - 6.0, text);
}

// ---- the enamel --------------------------------------------------------------------------

/// A fixed scatter (an LCG from one seed): the enamel's dimples hold still.
struct Scatter(u32);

impl Scatter {
    fn next(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (self.0 >> 8) as f32 / (1u32 << 24) as f32
    }
}

/// Champagne enamel hammered over metal at board `(x, y, w, h)` (`Material::Hammered`, the
/// board's `hammered`): the base with one soft sheen down it, a fine dimpled grain (left
/// out under `skip`, what covers it).
#[allow(clippy::too_many_arguments)]
fn hammered(
    b: &mut Brush,
    m: &Map,
    (x, y, w, h): (f32, f32, f32, f32),
    base: Color32,
    r: f32,
    seed: u32,
    skip: &[(f32, f32, f32, f32)],
) {
    let k = m.k;
    let rect = m.r(x, y, w, h);
    let stops = [
        (0.0, mix(base, WHITE, 0.18)),
        (0.4, base),
        (1.0, mix(base, BLACK, 0.12)),
    ];
    b.rrect(rect, r * k, Fill::Stops(&stops));
    let dimple = with_alpha(mix(base, WHITE, 0.35), 0.5);
    let pit = with_alpha(mix(base, BLACK, 0.3), 0.18);
    let mut sc = Scatter(seed.wrapping_mul(2_654_435_761).wrapping_add(7));
    let n = (w * h / 300.0) as usize;
    for _ in 0..n {
        let px = x + r * 0.5 + sc.next() * (w - r);
        let py = y + r * 0.5 + sc.next() * (h - r);
        let size = 0.8 + sc.next() * 0.9;
        if skip
            .iter()
            .any(|(sx, sy, sw, sh)| (*sx..=sx + sw).contains(&px) && (*sy..=sy + sh).contains(&py))
        {
            continue;
        }
        b.rect(m.r(px + 0.5, py + 0.5, size, size), Fill::Solid(pit));
        b.rect(m.r(px, py, size, size), Fill::Solid(dimple));
    }
}

/// The bench's plate at board `(x, y, w, h)` (the board's `plate`): its shadow, the
/// hammered enamel, the edge, a lit top line; `skip` what covers it.
pub(super) fn plate(
    b: &mut Brush,
    m: &Map,
    p: &PurusInk,
    (x, y, w, h): (f32, f32, f32, f32),
    skip: &[(f32, f32, f32, f32)],
) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 4.0, w, h),
        14.0 * k,
        Fill::Solid(with_alpha(BLACK, p.shade)),
    );
    hammered(b, m, (x, y, w, h), p.plate0, 14.0, 3, skip);
    b.rrect_stroke(m.r(x, y, w, h), 14.0 * k, 1.4 * k, p.edge);
    b.hline(
        m.p(x + 16.0, 0.0).x,
        m.p(x + w - 16.0, 0.0).x,
        m.p(0.0, y + 1.2).y,
        1.2 * k,
        with_alpha(WHITE, 0.55),
    );
    // No corner screws: the screen and the drawers covered half of each (the board's four).
}

/// A module's drawer at board `(x, y, w, h)` (the board's `drawer`): a raised enamel panel
/// set in the plate, a lit top, the darker lip it is pulled by.
pub(super) fn drawer(b: &mut Brush, m: &Map, p: &PurusInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 3.0, w, h),
        8.0 * k,
        Fill::Solid(with_alpha(BLACK, p.shade * 0.6)),
    );
    hammered(b, m, (x, y, w, h), p.drawer0, 8.0, y as u32, &[]);
    b.rrect_stroke(m.r(x, y, w, h), 8.0 * k, 1.2 * k, p.edge);
    b.hline(
        m.p(x + 10.0, 0.0).x,
        m.p(x + w - 10.0, 0.0).x,
        m.p(0.0, y + 1.0).y,
        k,
        with_alpha(WHITE, 0.5),
    );
    b.rrect(
        m.r(x + 6.0, y + 8.0, 4.0, h - 16.0),
        2.0 * k,
        Fill::Solid(mix(p.drawer1, BLACK, 0.25)),
    );
}

/// A window of dark glass at board `(x, y, w, h)` (the board's `glass`): its dark frame,
/// the glass falling from its lit top, a fine black edge.
pub(super) fn glass(b: &mut Brush, m: &Map, p: &PurusInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    b.rrect(
        m.r(x - 3.0, y - 3.0, w + 6.0, h + 6.0),
        8.0 * k,
        Fill::Solid(mix(p.edge, BLACK, 0.4)),
    );
    let r = m.r(x, y, w, h);
    b.rrect(r, 6.0 * k, Fill::V(p.glass_hi, p.glass));
    b.rrect_stroke(r, 6.0 * k, 1.2 * k, with_alpha(BLACK, 0.8));
}

/// The engraved maker's plate at board `(x, y, w, h)` (the board's `engraved`): a raised
/// champagne plaque, the name cut into it, a screw at each end.
pub(super) fn engraved(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &PurusInk,
    (x, y, w, h): (f32, f32, f32, f32),
) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 2.0, w, h),
        6.0 * k,
        Fill::Solid(with_alpha(BLACK, 0.35)),
    );
    let r = m.r(x, y, w, h);
    b.rrect(
        r,
        6.0 * k,
        Fill::V(mix(p.plate0, WHITE, 0.45), mix(p.plate1, p.edge, 0.12)),
    );
    b.rrect_stroke(r, 6.0 * k, k, mix(p.edge, BLACK, 0.2));
    let name = Src::Key("picker.dev.purus.name");
    let (cx, cy) = (x + w * 0.5, y + h * 0.5 + 8.0);
    cond(22.0, with_alpha(WHITE, 0.7), 0.14).put(
        b,
        s,
        m,
        (cx + 0.8, cy + 0.8),
        w - 30.0,
        Align2::CENTER_CENTER,
        name,
    );
    cond(22.0, p.ink, 0.14).put(b, s, m, (cx, cy), w - 30.0, Align2::CENTER_CENTER, name);
    let metal = mix(p.plate1, p.edge, 0.5);
    for sx in [x + 10.0, x + w - 10.0] {
        part::screw(b, m.p(sx, y + h * 0.5), 3.0 * k, metal, WHITE, BLACK);
    }
}

// ---- the lamps, levers and keys ----------------------------------------------------------

/// A pilot lamp at board `(cx, cy)` (the board's `lamp`): lit, a glow round a bright lens in
/// the module's `hue` (in Night the kit's rings of light round it); dark, an unlit lens.
pub(super) fn lamp(
    b: &mut Brush,
    m: &Map,
    p: &PurusInk,
    (cx, cy): (f32, f32),
    on: bool,
    hue: Color32,
) {
    let k = m.k;
    let c = m.p(cx, cy);
    if on {
        let halo = 13.0 * (1.0 + 0.35 * p.glow) * k;
        b.radial(
            Rect::from_center_size(c, vec2(2.0 * halo, 2.0 * halo)),
            c,
            vec2(halo, halo),
            &[
                (0.0, with_alpha(hue, if p.glow > 0.0 { 0.45 } else { 0.32 })),
                (0.55, with_alpha(hue, 0.16)),
                (1.0, with_alpha(hue, 0.0)),
            ],
            16,
        );
        if p.glow > 0.0 {
            for i in 1..=2 {
                b.circle_stroke(
                    c,
                    (7.0 + 4.0 * i as f32) * k,
                    0.8 * k,
                    with_alpha(hue, 0.22 / i as f32),
                );
            }
        }
        b.circle(
            c,
            7.0 * k,
            Fill::V(mix(hue, WHITE, 0.6), mix(hue, BLACK, 0.35)),
        );
    } else {
        b.circle(c, 7.0 * k, Fill::V(mix(p.lamp_off, WHITE, 0.2), p.lamp_off));
        b.circle_stroke(c, 7.0 * k, 0.8 * k, BLACK);
    }
}

/// A bat toggle on its hex nut at board `(x, y)` (`SwitchShape::Bat`, the board's `lever`):
/// the chrome nut, its dark hole, the lever 30 points up for on and down for off, its ball.
pub(super) fn lever(b: &mut Brush, m: &Map, p: &PurusInk, (x, y): (f32, f32), on: bool, hot: bool) {
    let k = m.k;
    let c = m.p(x, y);
    let hex: [Pos2; 6] =
        std::array::from_fn(|i| part::at(c, 13.0 * k, (30.0 + 60.0 * i as f32).to_radians()));
    let shadow = hex.map(|q| q + vec2(0.0, 1.5 * k));
    b.polygon(&shadow, with_alpha(BLACK, 0.35));
    b.polygon(
        &hex,
        mix(mix(WHITE, p.plate0, 0.35), mix(p.edge, BLACK, 0.1), 0.45),
    );
    let ring: [Pos2; 7] = std::array::from_fn(|i| hex[i % 6]);
    b.polyline(&ring, 0.8 * k, mix(p.ink, BLACK, 0.2));
    b.circle(c, 6.0 * k, Fill::Solid(mix(p.knob, p.edge, 0.12)));
    let tip = c + vec2(0.0, if on { -30.0 } else { 30.0 }) * k;
    let shaft = mix(WHITE, p.plate1, 0.4);
    b.segment(c, tip, 6.0 * k, shaft, true);
    b.segment(c, tip, 2.4 * k, mix(WHITE, p.plate0, 0.1), true);
    part::round_shadow(b, tip, 5.5 * k, 1.5 * k, BLACK, 0.35);
    b.circle(tip, 5.5 * k, Fill::V(WHITE, mix(p.plate1, p.edge, 0.5)));
    b.circle_stroke(tip, 5.5 * k, 0.8 * k, mix(p.ink, p.edge, 0.3));
    if hot {
        b.circle_stroke(c, 17.0 * k, k, with_alpha(p.arc, 0.45));
    }
}

/// A push key at board `(x, y, w, h)` (the board's `key`): a dark key with a lamp strip
/// across its top, lit in the module's `hue`; its word in the skin's capitals.
#[allow(clippy::too_many_arguments)]
pub(super) fn key(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &PurusInk,
    (x, y, w, h): (f32, f32, f32, f32),
    word: &'static str,
    lit: bool,
    hue: Color32,
    hot: bool,
) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 2.0, w, h),
        4.0 * k,
        Fill::Solid(with_alpha(BLACK, 0.4)),
    );
    let r = m.r(x, y, w, h);
    let top = mix(p.key, WHITE, if hot { 0.2 } else { 0.12 });
    b.rrect(r, 4.0 * k, Fill::V(top, p.key));
    b.rrect_stroke(r, 4.0 * k, k, p.key_edge);
    let strip = if lit { hue } else { mix(p.key, WHITE, 0.15) };
    b.rrect(
        m.r(x + 6.0, y + 4.0, w - 12.0, 3.5),
        1.5 * k,
        Fill::Solid(strip),
    );
    let words = cond(11.5, p.key_ink, 0.08);
    // The board's words, or their short form where they would stand nearer than 6 to the
    // key's sides (a language's longer words, a larger text size): never shrunk, never cut.
    let ctx = b.ctx().clone();
    let word = match word {
        "purus.k.hear" if text_w(&ctx, s, m, &words, Src::Key(word)) > w - 12.0 => {
            "face.purus.hear_short"
        }
        _ => word,
    };
    words.put(
        b,
        s,
        m,
        (x + w * 0.5, y + h * 0.5 + 7.0),
        w - 8.0,
        Align2::CENTER_CENTER,
        Src::Key(word),
    );
}

// ---- the knobs ---------------------------------------------------------------------------

/// A dial knob (`KnobShape::Dial`, the board's `dial`) at `c` (screen), `r` board points: a
/// printed scale of eleven ticks on the enamel, the value a blue arc from the default, the
/// default's notch where it is not an end, the black fluted bakelite with its bright rim and
/// a cream index line.
pub(super) fn dial(b: &mut Brush, m: &Map, p: &PurusInk, c: Pos2, r: f32, v: f32, d: f32) {
    let k = m.k;
    for i in 0..11 {
        let a = part::ang(i as f32 / 10.0);
        let end = if i == 0 || i == 10 { 10.0 } else { 8.0 };
        b.segment(
            part::at(c, (r + 5.0) * k, a),
            part::at(c, (r + end) * k, a),
            1.2 * k,
            p.scale,
            false,
        );
    }
    if (v - d).abs() > 1e-3 {
        b.arc(
            c,
            (r + 2.6) * k,
            part::ang(v.min(d)),
            part::ang(v.max(d)),
            3.0 * k,
            p.arc,
            true,
        );
    }
    if d > 0.001 && d < 0.999 {
        let a = part::ang(d);
        b.segment(
            part::at(c, (r + 4.0) * k, a),
            part::at(c, (r + 11.0) * k, a),
            2.4 * k,
            p.ink,
            false,
        );
    }
    let rr = r * k;
    part::round_shadow(b, c, rr, 2.4 * k, BLACK, 0.5);
    b.circle(c, rr, Fill::V(mix(p.knob, WHITE, 0.22), p.knob));
    let flute = with_alpha(mix(p.knob, WHITE, 0.16), 0.9);
    for i in 0..16 {
        let a = std::f32::consts::TAU * i as f32 / 16.0;
        b.segment(
            part::at(c, rr * 0.70, a),
            part::at(c, rr - 1.5 * k, a),
            1.6 * k,
            flute,
            false,
        );
    }
    b.circle_stroke(c, rr - 0.8 * k, 1.4 * k, mix(p.knob, p.plate1, 0.6));
    b.circle(c, rr * 0.62, Fill::V(mix(p.knob, WHITE, 0.2), p.knob));
    let a = part::ang(v);
    b.segment(
        part::at(c, rr * 0.15, a),
        part::at(c, rr - 2.0 * k, a),
        (r * 0.09).max(2.2) * k,
        mix(WHITE, p.plate0, 0.3),
        true,
    );
}

/// A knob of the face where the board draws it (the board's `cell`): its name on the
/// baseline `top`, the dial `r` points centred at `cy`, its value's well `ww` wide from
/// `well_y`; `half` its cell's half width; `big` the bench's Output (its name larger).
#[derive(Copy, Clone, Debug)]
pub(super) struct Kn {
    pub key: &'static str,
    pub label: &'static str,
    pub cx: f32,
    pub top: f32,
    pub cy: f32,
    pub r: f32,
    pub well_y: f32,
    pub ww: f32,
    pub half: f32,
    pub big: bool,
}

/// A drawer's knob (50 points): its name at `top`, the dial 17 under it, the well 12 under
/// the dial.
pub(super) const fn dk(key: &'static str, label: &'static str, cx: f32, top: f32) -> Kn {
    Kn {
        key,
        label,
        cx,
        top,
        cy: top + 42.0,
        r: 25.0,
        well_y: top + 79.0,
        ww: 84.0,
        half: 50.0,
        big: false,
    }
}

impl Kn {
    /// Its cell (board): from over its name to under its well.
    pub fn rect(&self) -> (f32, f32, f32, f32) {
        let top = self.top - 12.0;
        (
            self.cx - self.half,
            top,
            2.0 * self.half,
            self.well_y + 21.0 - top,
        )
    }
}

/// Where a cell's value is typed: its foot, the well.
fn foot(r: Rect, s: &Style) -> Rect {
    Rect::from_min_max(pos2(r.left(), r.bottom() - 23.0 * s.k), r.max)
}

/// A knob's cell as the board draws it: its name, the dial, its well and value; the
/// modulation's marks and the focus ring.
#[allow(clippy::too_many_arguments)]
fn knob_face(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &PurusInk,
    kn: &Kn,
    st: KitState,
    l: &CellLook<'_>,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let words = if kn.big {
        cond(12.0, p.ink, 0.10)
    } else {
        cond(11.5, p.label, 0.08)
    };
    // A name may reach a little past its cell (Spanish's «Sonido directo»): the board
    // measured every one against its neighbours.
    words.put(
        b,
        s,
        m,
        (kn.cx, kn.top),
        2.0 * kn.half + 20.0,
        Align2::CENTER_CENTER,
        Src::Key(kn.label),
    );
    let c = m.p(kn.cx, kn.cy);
    dial(b, m, p, c, kn.r, kl.value, kl.default);
    if st.hovered || st.active {
        b.circle_stroke(c, (kn.r + 13.0) * m.k, m.k, with_alpha(p.arc, 0.4));
    }
    let need = text_w(
        &b.ctx().clone(),
        s,
        m,
        &mono(12.5, p.v_ink),
        Src::Str(l.value),
    ) + 34.0;
    let ww = kn.ww.max(need).min(2.0 * kn.half);
    well(b, s, m, p, (kn.cx, kn.well_y), ww, l.value);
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
    p: &PurusInk,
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
