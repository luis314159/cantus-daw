//! The console's three windows across its top (round 51, seventh batch): the reduction's
//! needle meter and the output's on cream cards lit by their lamp, either side of a
//! vacuum-fluorescent screen with the transfer at the settings, the signal on it, and the
//! last eight seconds.
//!
//! What moves is the engine's: the needles and the held peak from `t::GR`, `t::GR_PEAK` and
//! the output's peaks through [`View`]'s ballistics; the curve is each model's own law
//! ([`screen::transfer`]) with the point at the input's peak against the output's; the
//! history is [`View`]'s ring (the deepest reduction and the loudest levels every thirtieth
//! of a second, the key's too when one is routed).

use super::super::board::{Map, Words};
use super::console_parts::{engraved, mono, printed, put, text_w, window, Ink};
use super::display::{Reading, View, HISTORY, RATE};
use super::{meter, screen};
use crate::kit::board as part;
use crate::kit::color::with_alpha;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use cantus_core::EffectSpec;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};

/// The three windows on the board.
pub const GR: (f32, f32, f32, f32) = (58.0, 112.0, 318.0, 280.0);
pub const SCREEN: (f32, f32, f32, f32) = (392.0, 112.0, 556.0, 280.0);
pub const OUT: (f32, f32, f32, f32) = (964.0, 112.0, 318.0, 280.0);

/// The screen's levels, dBFS, on both axes of the transfer and in the history.
const LO: f32 = -48.0;
const HI: f32 = 0.0;
/// The history's reduction reaches [`GR_FULL`] dB at [`GR_SHARE`] of its height.
const GR_FULL: f32 = 18.0;
const GR_SHARE: f32 = 0.55;
/// Points along the curve.
const N: usize = 97;

// ---- the needle meters -----------------------------------------------------------------

/// A needle meter's scale: its numbers (dB as printed), the fine marks between them, the
/// law from a number to its place, the red zone's ends (places).
struct Face {
    numbers: &'static [(f32, &'static str)],
    fine: &'static [f32],
    pos: fn(f32) -> f32,
    red: fn(f32) -> bool,
    red_to: (f32, f32),
    name: &'static str,
    unit: &'static str,
}

const GR_FACE: Face = Face {
    numbers: &[
        (20.0, "20"),
        (15.0, "15"),
        (10.0, "10"),
        (6.0, "6"),
        (4.0, "4"),
        (3.0, "3"),
        (2.0, "2"),
        (1.0, "1"),
        (0.0, "0"),
    ],
    fine: &[
        19.0, 18.0, 17.0, 16.0, 14.0, 13.0, 12.0, 11.0, 9.0, 8.0, 7.0, 5.5, 5.0, 4.5, 3.5, 2.5,
        1.5, 0.75, 0.5, 0.25,
    ],
    pos: meter::gr_pos,
    red: |db| db >= 10.0,
    red_to: (20.0, 10.0),
    name: "vinculum.d.gr",
    unit: "dB",
};

fn out_place(below: f32) -> f32 {
    meter::out_pos(-below)
}

const OUT_FACE: Face = Face {
    numbers: &[
        (40.0, "40"),
        (30.0, "30"),
        (20.0, "20"),
        (12.0, "12"),
        (6.0, "6"),
        (3.0, "3"),
        (0.0, "0"),
    ],
    fine: &[
        35.0, 27.0, 25.0, 23.0, 21.0, 18.0, 16.0, 15.0, 14.0, 13.0, 11.0, 10.0, 9.0, 8.0, 7.0, 5.0,
        4.0, 2.0, 1.0,
    ],
    pos: out_place,
    red: |db| db <= 3.0,
    red_to: (3.0, 0.0),
    name: "vinculum.d.output",
    unit: "dBFS",
};

/// The meter's pivot and its arc's radius (board).
fn dial((x, y, w, h): (f32, f32, f32, f32)) -> ((f32, f32), f32) {
    ((x + w * 0.5, y + h * 0.92), w * 0.44)
}

/// The angle of place `p` (0 left … 1 right) on a meter's arc.
fn sweep(p: f32) -> f32 {
    (-150.0 + 120.0 * p.clamp(-0.03, 1.03)).to_radians()
}

/// The two cards and the screen's glass with what is printed on them, lines only (baked
/// with the plate; the numbers are words, set each frame).
pub fn cards(b: &mut Brush, m: &Map, i: &Ink) {
    let (k, p) = (m.k, &i.p);
    for (at, face) in [(GR, &GR_FACE), (OUT, &OUT_FACE)] {
        let (x, y, w, h) = at;
        window(b, m, i, at);
        let r = m.r(x, y, w, h);
        b.rrect(r, 6.0 * k, Fill::Solid(p.vu_face));
        b.radial(
            r.shrink(1.8 * k),
            m.p(x + w * 0.5, y + h * 0.85),
            vec2(w * 0.8, h * 0.8) * k,
            &[(0.0, p.vu_lit), (1.0, p.vu_face)],
            12,
        );
        b.rrect(
            m.r(x + 1.0, y + 1.0, w - 2.0, h * 0.45),
            5.0 * k,
            Fill::V(with_alpha(p.white, 0.22), with_alpha(p.white, 0.0)),
        );
        let ((cx, cy), rad) = dial(at);
        let c = m.p(cx, cy);
        let place = |db: f32| sweep((face.pos)(db));
        b.arc(c, rad * k, sweep(0.0), sweep(1.0), 1.4 * k, p.vu_ink, false);
        b.arc(
            c,
            (rad + 3.0) * k,
            place(face.red_to.0),
            place(face.red_to.1),
            5.0 * k,
            p.vu_red,
            false,
        );
        for (marks, to, wd, a) in [(true, 10.0, 1.4, 1.0), (false, 5.0, 0.7, 0.6)] {
            let mut mark = |db: f32| {
                let a0 = place(db);
                b.segment(
                    part::at(c, (rad - 1.0) * k, a0),
                    part::at(c, (rad + to) * k, a0),
                    wd * k,
                    with_alpha(p.vu_ink, a),
                    false,
                );
            };
            if marks {
                face.numbers.iter().for_each(|(db, _)| mark(*db));
            } else {
                face.fine.iter().for_each(|db| mark(*db));
            }
        }
    }
    // The screen's glass, lit toward its upper left, a faint sheen.
    let (x, y, w, h) = SCREEN;
    window(b, m, i, SCREEN);
    let r = m.r(x, y, w, h);
    b.rrect(r, 6.0 * k, Fill::Solid(p.vfd));
    b.radial(
        r.shrink(1.8 * k),
        m.p(x + w * 0.4, y + h * 0.3),
        vec2(w * 0.9, h * 0.9) * k,
        &[(0.0, p.vfd_hi), (1.0, p.vfd)],
        12,
    );
    b.hrect(
        m.r(x + 2.0, y + 6.0, w * 0.4, h - 12.0),
        &[
            (0.0, with_alpha(p.white, 0.03)),
            (1.0, with_alpha(p.white, 0.0)),
        ],
    );
}

/// The meters' numbers, needles, held peak and names.
pub fn meters(b: &mut Brush, s: &Style, m: &Map, i: &Ink, view: &View) {
    let held = (view.peak() > 0.05).then(|| meter::gr_pos(view.peak()));
    one(
        b,
        s,
        m,
        i,
        GR,
        &GR_FACE,
        meter::gr_pos(view.needle_gr),
        held,
    );
    one(
        b,
        s,
        m,
        i,
        OUT,
        &OUT_FACE,
        meter::out_pos(view.needle_out),
        None,
    );
}

#[allow(clippy::too_many_arguments)]
fn one(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    i: &Ink,
    at: (f32, f32, f32, f32),
    face: &Face,
    needle: f32,
    held: Option<f32>,
) {
    let (k, p) = (m.k, &i.p);
    let (x, y, w, h) = at;
    let ((cx, cy), rad) = dial(at);
    let c = m.p(cx, cy);
    for (db, word) in face.numbers {
        let a = sweep((face.pos)(*db));
        let ink = if (face.red)(*db) {
            p.vu_red_t
        } else {
            p.vu_ink
        };
        put(
            b,
            s,
            m,
            &printed(12.0, ink),
            (
                cx + (rad + 24.0) * a.cos(),
                cy + (rad + 24.0) * a.sin() + 4.0,
            ),
            Align2::CENTER_CENTER,
            Src::Str(word),
        );
    }
    if let Some(pk) = held {
        // The held peak: a small red pointer just inside the arc, pointing out at it.
        let a = sweep(pk);
        let (tip, foot) = (
            part::at(c, (rad - 0.9) * k, a),
            part::at(c, (rad - 8.9) * k, a),
        );
        let side = egui::Vec2::angled(a + std::f32::consts::FRAC_PI_2) * (4.0 * k);
        b.polygon(&[tip, foot + side, foot - side], p.vu_red);
    }
    // The needle, from under the band to past the arc.
    let a = sweep(needle);
    b.segment(
        part::at(c, rad * 0.12 * k, a),
        part::at(c, (rad + 6.0) * k, a),
        1.6 * k,
        p.needle,
        false,
    );
    // The foot's dark band over the pivot, with the meter's name and its unit.
    const ARCH: usize = 24;
    const CORNER: usize = 6;
    let mut band = [Pos2::ZERO; ARCH + 1 + 2 * CORNER];
    for (j, q) in band.iter_mut().enumerate().take(ARCH + 1) {
        let t = j as f32 / ARCH as f32;
        // A quadratic from the band's shoulders (34 up) through a control 62 up.
        let up = 34.0 + 28.0 * 2.0 * t * (1.0 - t);
        *q = m.p(x + w * t, y + h - up);
    }
    // The window's rounded lower corners.
    for j in 0..CORNER {
        let a = std::f32::consts::FRAC_PI_2 * j as f32 / (CORNER - 1) as f32;
        // A hair past the glass, over its lip: no cream shows round the corner.
        let (r, o) = (5.6, 0.4);
        let (right, left) = (ARCH + 1 + j, ARCH + 1 + CORNER + j);
        band[right] = m.p(x + w + o - r + r * a.cos(), y + h + o - r + r * a.sin());
        band[left] = m.p(x - o + r - r * a.sin(), y + h + o - r + r * a.cos());
    }
    b.polygon(&band, p.band);
    let name = engraved(11.5, i.band_ink, 0.08);
    let mut unit = engraved(11.5, i.well_dim, 0.0);
    unit.caps = false;
    let ctx = b.ctx().clone();
    let nw = text_w(&ctx, s, m, &name, Src::Key(face.name));
    let uw = text_w(&ctx, s, m, &unit, Src::Str(face.unit));
    let x0 = cx - (nw + 5.0 + uw) * 0.5;
    let base = y + h - 12.0;
    put(
        b,
        s,
        m,
        &name,
        (x0, base),
        Align2::LEFT_CENTER,
        Src::Key(face.name),
    );
    put(
        b,
        s,
        m,
        &unit,
        (x0 + nw + 5.0, base),
        Align2::LEFT_CENTER,
        Src::Str(face.unit),
    );
}

// ---- the screen ------------------------------------------------------------------------

/// The transfer's square on the board: left, top, side.
const PLOT: (f32, f32, f32) = (SCREEN.0 + 40.0, SCREEN.1 + 24.0, SCREEN.3 - 58.0);

/// A level's words on an axis: `0`, `−12`.
fn level(db: f32) -> &'static str {
    match db.round() as i32 {
        0 => "0",
        -12 => "\u{2212}12",
        -24 => "\u{2212}24",
        -36 => "\u{2212}36",
        _ => "\u{2212}48",
    }
}

/// The screen: the transfer with the signal on it and the readings in its empty corner, the
/// history beside it. `keyed`: another strip is the key.
#[allow(clippy::too_many_arguments)]
pub fn show(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    i: &Ink,
    spec: &EffectSpec,
    view: &View,
    now: &Reading,
    keyed: bool,
) {
    transfer(b, s, m, i, spec, now);
    history(b, s, m, i, view, keyed);
}

/// The curve inside the plot: its points, clipped where it enters at the foot and leaves at
/// the top. How many were written.
fn curve(spec: &EffectSpec, xy: impl Fn(f32, f32) -> Pos2, out: &mut [Pos2; N + 2]) -> usize {
    let mut n = 0;
    let mut last: Option<(f32, f32)> = None;
    for j in 0..N {
        let x = LO + (HI - LO) * j as f32 / (N - 1) as f32;
        let y = screen::transfer(spec, x);
        if let Some((x0, y0)) = last {
            for edge in [LO, HI] {
                if (y0 - edge) * (y - edge) < 0.0 {
                    let f = (edge - y0) / (y - y0);
                    out[n] = xy(x0 + (x - x0) * f, edge);
                    n += 1;
                }
            }
        }
        if (LO..=HI).contains(&y) {
            out[n] = xy(x, y);
            n += 1;
        } else if y > HI {
            break;
        }
        last = Some((x, y));
    }
    n
}

fn transfer(b: &mut Brush, s: &Style, m: &Map, i: &Ink, spec: &EffectSpec, now: &Reading) {
    let (k, p) = (m.k, &i.p);
    let (x0, y0, side) = PLOT;
    let (x1, y1) = (x0 + side, y0 + side);
    let bx = |db: f32| x0 + side * (db - LO) / (HI - LO);
    let by = |db: f32| y1 - side * (db - LO) / (HI - LO);
    let xy = |x: f32, y: f32| m.p(bx(x), by(y));
    let thr = spec.get("thr");
    // The readings: the reduction large, the ratio where it works, the threshold.
    let heard = now.seen && now.in_db > LO;
    let at = if heard { now.in_db } else { thr + 6.0 };
    let ratio = screen::ratio_at(spec, at.max(thr + 0.5));
    let ctx = b.ctx().clone();
    let small = engraved(11.0, p.vfd_ink, 0.04);
    let head = engraved(11.0, p.vfd_dim, 0.06);
    let rows: [(&'static str, String); 2] = [
        ("vinculum.d.ratio", format!("{ratio:.1}:1")),
        ("vinculum.l.threshold", {
            let mut t = String::new();
            super::super::modfx::db_pill(thr, &mut t);
            t
        }),
    ];
    let mut wide = text_w(&ctx, s, m, &head, Src::Key("vinculum.d.reduction"));
    let mut names = [0.0f32; 2];
    // The values keep their letters as written («dB»).
    let mut value = small;
    value.caps = false;
    for (w, (key, text)) in names.iter_mut().zip(&rows) {
        *w = text_w(&ctx, s, m, &small, Src::Key(key)) + 4.0;
        wide = wide.max(*w + text_w(&ctx, s, m, &value, Src::Str(text)));
    }
    // In the corner over the curve; under it where the curve passes through that corner (a
    // low threshold with much make-up).
    let block_h = 80.0;
    let edge_db = LO + (HI - LO) * (8.0 + wide + 8.0) / side;
    let over = screen::transfer(spec, edge_db) < HI - (HI - LO) * (block_h + 6.0) / side;
    let (rx, ry) = if over {
        (x0 + 8.0, y0)
    } else {
        (x1 - 8.0 - wide, y1 - block_h - 14.0)
    };
    let block = Rect::from_min_max(pos2(rx - 5.0, ry), pos2(rx + wide + 5.0, ry + block_h));
    // The grid, its lines stopped at the readings (ADR 0175: no line runs through a word).
    for j in 0..5 {
        let db = LO + 12.0 * j as f32;
        let (gx, gy) = (bx(db), by(db));
        let mut v = |a: f32, z: f32| {
            b.vline(
                m.p(gx, 0.0).x,
                m.p(0.0, a).y,
                m.p(0.0, z).y,
                0.8 * k,
                p.vfd_grid,
            );
        };
        if gx > block.left() && gx < block.right() {
            if block.top() > y0 {
                v(y0, block.top());
            }
            if block.bottom() < y1 {
                v(block.bottom(), y1);
            }
        } else {
            v(y0, y1);
        }
        let mut h = |a: f32, z: f32| {
            b.hline(
                m.p(a, 0.0).x,
                m.p(z, 0.0).x,
                m.p(0.0, gy).y,
                0.8 * k,
                p.vfd_grid,
            );
        };
        if gy > block.top() && gy < block.bottom() {
            if block.left() > x0 + 4.0 {
                h(x0, block.left());
            }
            if block.right() < x1 {
                h(block.right(), x1);
            }
        } else {
            h(x0, x1);
        }
        let words = mono(11.0, p.vfd_dim);
        let lab = Src::Str(level(db));
        put(b, s, m, &words, (gx, y1 + 15.0), Align2::CENTER_CENTER, lab);
        put(
            b,
            s,
            m,
            &words,
            (x0 - 5.0, gy + 4.0),
            Align2::RIGHT_CENTER,
            lab,
        );
    }
    b.dashed(
        &[xy(LO, LO), xy(HI, HI)],
        0.9 * k,
        p.vfd_dim,
        3.0 * k,
        3.0 * k,
    );
    let mut pts = [Pos2::ZERO; N + 2];
    let n = curve(spec, xy, &mut pts);
    if p.glow > 0.0 {
        b.glow_polyline(&pts[..n], 2.0 * k, p.yel, with_alpha(p.yel, 0.16), 3.0 * k);
    } else {
        b.polyline(&pts[..n], 2.0 * k, p.yel);
    }
    // The threshold's mark on the foot.
    if (LO..=HI).contains(&thr) {
        let x = bx(thr);
        b.polygon(
            &[
                m.p(x, y1 - 2.0),
                m.p(x - 5.0, y1 - 10.0),
                m.p(x + 5.0, y1 - 10.0),
            ],
            p.yel,
        );
    }
    // The signal: its input's peak against its output's, with lines to the axes.
    if heard {
        let (px, py) = (bx(now.in_db.clamp(LO, HI)), by(now.out_db.clamp(LO, HI)));
        let c = m.p(px, py);
        let foot = if px > block.left() && px < block.right() && block.top() > py {
            block.top()
        } else {
            y1
        };
        let from = if py > block.top() && py < block.bottom() && block.right() < px {
            block.right()
        } else {
            x0
        };
        b.dashed(&[c, m.p(px, foot)], 0.9 * k, p.red, 2.0 * k, 2.0 * k);
        b.dashed(&[m.p(from, py), c], 0.9 * k, p.red, 2.0 * k, 2.0 * k);
        b.circle(c, 4.2 * k, Fill::Solid(p.red));
    }
    // The readings over it all.
    let left = Align2::LEFT_CENTER;
    put(
        b,
        s,
        m,
        &head,
        (rx, ry + 14.0),
        left,
        Src::Key("vinculum.d.reduction"),
    );
    let figure = format!("{:.1}", if now.seen { now.gr } else { 0.0 });
    let big = mono(22.0, p.red);
    put(b, s, m, &big, (rx, ry + 38.0), left, Src::Str(&figure));
    let w = text_w(&ctx, s, m, &big, Src::Str(&figure));
    put(
        b,
        s,
        m,
        &Words::new(12.0, p.red),
        (rx + w + 4.0, ry + 38.0),
        left,
        Src::Str("dB"),
    );
    for (j, (key, text)) in rows.iter().enumerate() {
        let y = ry + 58.0 + 16.0 * j as f32;
        put(b, s, m, &small, (rx, y), left, Src::Key(key));
        put(b, s, m, &value, (rx + names[j], y), left, Src::Str(text));
    }
}

/// How strong the input's ground is.
const GROUND: f32 = 0.22;

/// The fill under the input's line, in its `ink`.
fn ground(ink: Color32) -> Fill<'static> {
    Fill::Solid(with_alpha(ink, GROUND))
}

/// How a trace is keyed in the history's legend: its line, dashed, or its filled ground.
#[derive(Copy, Clone)]
enum Mark {
    Line,
    Dashed,
    Ground,
}

/// The last eight seconds: the reduction hanging from the top over the levels.
fn history(b: &mut Brush, s: &Style, m: &Map, i: &Ink, view: &View, keyed: bool) {
    let (k, p) = (m.k, &i.p);
    let (px, py, side) = PLOT;
    let (x0, x1) = (px + side + 52.0, SCREEN.0 + SCREEN.2 - 34.0);
    let (y0, y1) = (py + 30.0, py + side);
    let lvl = |db: f32| y1 - (y1 - y0) * ((db - LO) / (HI - LO)).clamp(0.0, 1.0);
    let red = |gr: f32| (y0 + (y1 - y0) * GR_SHARE * (gr / GR_FULL).max(0.0)).min(y1);
    let ctx = b.ctx().clone();
    let axis = mono(11.0, p.vfd_dim);
    for db in [-12.0f32, -24.0, -36.0, -48.0] {
        let y = lvl(db);
        b.hline(
            m.p(x0, 0.0).x,
            m.p(x1, 0.0).x,
            m.p(0.0, y).y,
            0.7 * k,
            p.vfd_grid,
        );
        put(
            b,
            s,
            m,
            &axis,
            (x0 - 5.0, y + 4.0),
            Align2::RIGHT_CENTER,
            Src::Str(level(db)),
        );
    }
    for (gr, word) in [(6.0f32, "6"), (12.0, "12"), (18.0, "18")] {
        let at = (x1 + 5.0, red(gr) + 4.0);
        put(
            b,
            s,
            m,
            &mono(11.0, p.red),
            at,
            Align2::LEFT_CENTER,
            Src::Str(word),
        );
    }
    let span = HISTORY as f32 / RATE;
    for (sec, word) in [
        (6.0f32, "\u{2212}6 s"),
        (4.0, "\u{2212}4 s"),
        (2.0, "\u{2212}2 s"),
    ] {
        let x = x1 - (x1 - x0) * sec / span;
        put(
            b,
            s,
            m,
            &axis,
            (x, y1 + 15.0),
            Align2::CENTER_CENTER,
            Src::Str(word),
        );
    }
    // The legend: the reduction over the levels, each with its line's colour; the key's
    // dashed line only while another strip is the key.
    let words = engraved(11.0, p.vfd_ink, 0.04);
    let top = py - 2.0;
    let entry = |b: &mut Brush, x: f32, row: f32, key: &'static str, ink, mark: Mark| {
        let y = top + 15.0 * row;
        let (a, z) = (m.p(x, y), m.p(x + 12.0, y));
        match mark {
            Mark::Line => b.segment(a, z, 2.0 * k, ink, false),
            Mark::Dashed => b.dashed(&[a, z], 2.0 * k, ink, 4.5 * k, 3.0 * k),
            Mark::Ground => {
                let (a, z) = (m.p(x, y - 3.5), m.p(x + 12.0, y - 3.5));
                b.rect(m.r(x, y - 3.5, 12.0, 8.0), ground(ink));
                b.segment(a, z, 0.9 * k, ink, false);
            }
        }
        put(
            b,
            s,
            m,
            &words,
            (x + 16.0, y + 4.0),
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        x + 16.0 + text_w(&ctx, s, m, &words, Src::Key(key))
    };
    entry(b, x0, 0.0, "vinculum.d.gr", p.red, Mark::Line);
    let end = entry(b, x0, 1.0, "vinculum.d.output", p.yel, Mark::Line);
    // The input where the board has it; closer in when the key's line needs the room.
    let at = if keyed {
        end + 12.0
    } else {
        (end + 12.0).max(x0 + 90.0)
    };
    let end = entry(b, at, 1.0, "vinculum.d.input", i.behind, Mark::Ground);
    if keyed {
        entry(
            b,
            end + 12.0,
            1.0,
            "vinculum.d.keylevel",
            p.vfd_ink,
            Mark::Dashed,
        );
    }
    // The line the reduction hangs from.
    b.hline(
        m.p(x0, 0.0).x,
        m.p(x1, 0.0).x,
        m.p(0.0, y0).y,
        0.8 * k,
        with_alpha(p.red, 0.5),
    );
    if view.is_empty() {
        return;
    }
    let n = view.len();
    let step = (x1 - x0) / (HISTORY - 1) as f32;
    let from = x1 - step * (n - 1) as f32;
    let mut lines = [[Pos2::ZERO; HISTORY]; 4];
    for (j, q) in view.points().enumerate() {
        let x = from + step * j as f32;
        lines[0][j] = m.p(x, lvl(q.in_db));
        lines[1][j] = m.p(x, lvl(q.out_db));
        lines[2][j] = m.p(x, lvl(q.key_db));
        lines[3][j] = m.p(x, red(q.gr));
    }
    // The input is the ground the output stands on: filled, its edge thin and grey.
    let foot = m.p(0.0, y1).y;
    b.area(&lines[0][..n], foot, with_alpha(i.behind, GROUND));
    b.polyline(&lines[0][..n], 0.9 * k, i.behind);
    b.polyline(&lines[1][..n], 1.6 * k, p.yel);
    if keyed {
        b.dashed(&lines[2][..n], 1.1 * k, p.vfd_ink, 4.0 * k, 3.0 * k);
    }
    b.area(&lines[3][..n], m.p(0.0, y0).y, with_alpha(p.red, 0.3));
    if p.glow > 0.0 {
        b.glow_polyline(
            &lines[3][..n],
            1.4 * k,
            p.red,
            with_alpha(p.red, 0.14),
            2.5 * k,
        );
    } else {
        b.polyline(&lines[3][..n], 1.4 * k, p.red);
    }
}
