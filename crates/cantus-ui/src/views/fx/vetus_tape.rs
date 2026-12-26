//! The deck's left window (round 51; `cassette`, `pitch_trace` in
//! `tools/design/r51faces7/vetus.py`): the object chosen — the cassette, its label dated by
//! Character, the last second of the music in its level window, or the record of the ⋯
//! menu — and under it the wow and flutter drawn as what they do, the pitch of the last two
//! seconds ([`Trace`]).

use super::super::board::{Map, Words};
use super::super::frame;
use super::paint::{self, caps, mono, sans};
use super::record::{self, Groove, Look};
use super::trace::Trace;
use crate::kit::board as part;
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::VetusInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use cantus_dsp::modfx_clock::hash64;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};
use std::f32::consts::TAU;
use std::fmt::Write as _;

/// The window (board).
pub const GLASS: (f32, f32, f32, f32) = (22.0, 80.0, 420.0, 378.0);
/// The cassette's shell: 100 × 63.8 mm, as the real one.
pub const SHELL: (f32, f32, f32, f32) = (67.0, 116.0, 330.0, 330.0 / 1.567);
/// The turntable, when the record is the object: it and its arm in the window's middle.
const TABLE: (f32, f32, f32, f32) = (111.0, 112.0, 264.0, 228.0);
/// The trace: its words from the top, its plot under them.
const TRACE: (f32, f32, f32, f32) = (34.0, 348.0, 396.0, 108.0);

/// The turntable on screen.
pub fn table(m: &Map) -> Rect {
    m.r(TABLE.0, TABLE.1, TABLE.2, TABLE.3)
}

/// Where the drag that turns the cassette back goes round, and how far it reaches.
pub fn grip(m: &Map) -> (Pos2, f32) {
    let (x, y, w, h) = SHELL;
    (m.p(x + w * 0.5, y + h * 0.44), h * 0.5 * m.k)
}

/// A uniform 0 … 1 from a hash of `i` and `salt`.
fn u(i: u64, salt: u64) -> f32 {
    (hash64(i.wrapping_mul(0x9E37_79B9) ^ salt) >> 40) as f32 / (1u64 << 24) as f32
}

/// The words over the object: the medium's speed, and how far the pitch is from it now.
pub fn speed(b: &mut Brush, s: &Style, m: &Map, p: &VetusInk, trace: &Trace, buf: &mut String) {
    buf.clear();
    if super::shows_record() {
        buf.push_str("33\u{2153} ");
        buf.push_str(frame::tr("vetus.rpm"));
    } else {
        buf.push_str(frame::tr("vetus.tape_speed"));
    }
    if let Some(ct) = trace.now() {
        let _ = write!(buf, " \u{b7} {} ", frame::tr("vetus.speed"));
        signed(ct, buf);
        buf.push_str(" ct");
    }
    let words = sans(12.0, p.note);
    words.put(
        b,
        s,
        m,
        (34.0, 102.0),
        390.0,
        Align2::LEFT_CENTER,
        Src::Str(buf),
    );
}

/// Whole cents with their sign, a true minus; 0 bare.
fn signed(v: f32, out: &mut String) {
    let v = v.round();
    let _ = if v < 0.0 {
        write!(out, "\u{2212}{:.0}", -v)
    } else if v > 0.0 {
        write!(out, "+{v:.0}")
    } else {
        write!(out, "0")
    };
}

/// The object chosen, in the window.
pub fn object(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &VetusInk,
    look: &Look,
    groove: &Groove,
    buf: &mut String,
) {
    if super::shows_record() {
        let r = table(m);
        record::paint(b, r, s, look, groove, m.k, record::Seat::Glass);
    } else {
        cassette(b, s, m, p, look, groove, buf);
    }
}

/// The tape: its shell, the label with the reels in its window, the level window, the
/// tape's way past the head.
fn cassette(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &VetusInk,
    look: &Look,
    groove: &Groove,
    buf: &mut String,
) {
    let k = m.k;
    let v = &look.s;
    let (x, y, w, h) = SHELL;
    let shell = m.r(x, y, w, h);
    b.rrect(
        m.r(x, y + 3.0, w, h),
        14.0 * k,
        Fill::Solid(with_alpha(p.black, 0.45)),
    );
    b.rrect(shell, 14.0 * k, Fill::V(p.cass0, p.cass1));
    b.rrect(
        m.r(x + 2.0, y + 2.0, w - 4.0, h * 0.3),
        12.0 * k,
        Fill::V(with_alpha(p.white, 0.06), with_alpha(p.white, 0.0)),
    );
    b.rrect_stroke(shell, 14.0 * k, k, p.black);
    for (sx, sy) in [
        (x + 14.0, y + 14.0),
        (x + w - 14.0, y + 14.0),
        (x + 14.0, y + h - 14.0),
        (x + w - 14.0, y + h - 14.0),
    ] {
        part::screw(b, m.p(sx, sy), 4.6 * k, p.cass_screw, p.white, p.black);
    }
    // The label, yellowed by wear and by Character; the reels show through its window.
    let (lx, ly, lw, lh) = (x + w * 0.09, y + h * 0.1, w * 0.82, h * 0.58);
    let label = b.snap_rect(m.r(lx, ly, lw, lh));
    let win = b.snap_rect(m.r(lx + lw * 0.17, ly + lh * 0.38, lw * 0.66, lh * 0.40));
    let wear = if v.age_on { v.age.wear } else { 0.0 };
    let age = (0.5 * wear + 0.3 * v.character).min(1.0);
    let paper = mix(p.paper, p.paper_old, age);
    reels(b, m, p, win, look);
    let (l, w_, t) = (label, win, Fill::Solid(paper));
    for r in [
        Rect::from_min_max(l.min, pos2(l.right(), w_.top())),
        Rect::from_min_max(pos2(l.left(), w_.bottom()), l.max),
        Rect::from_min_max(pos2(l.left(), w_.top()), pos2(w_.left(), w_.bottom())),
        Rect::from_min_max(pos2(w_.right(), w_.top()), pos2(l.right(), w_.bottom())),
    ] {
        b.rect(r, t);
    }
    b.rect(
        m.r(lx, ly + lh * 0.24, lw, lh * 0.1),
        Fill::Solid(mix(p.band, p.paper_old, age * 0.5)),
    );
    b.rrect_stroke(win, 2.0 * k, 1.4 * k, p.cass1);
    creases(b, m, p, (lx, ly, lw, lh), win, wear);
    let print = |size: f32| {
        let mut words = Words::new(size, p.paper_ink);
        words.face = Some((Weight::SemiBold, true));
        words
    };
    let mut name = print(11.5);
    name.spacing = 11.5 * 0.06;
    let left = Align2::LEFT_CENTER;
    name.put(
        b,
        s,
        m,
        (lx + 10.0, ly + 17.0),
        90.0,
        left,
        Src::Str("VETUS"),
    );
    let at = (lx + lw - 10.0, ly + 17.0);
    print(11.5).put(b, s, m, at, 20.0, Align2::RIGHT_CENTER, Src::Str("A"));
    buf.clear();
    buf.push_str(if v.tone_on {
        frame::tr(super::MEDIUM_KEYS[v.medium as usize])
    } else {
        frame::tr("vetus.tape_type")
    });
    let _ = write!(buf, " \u{b7} {}", look.year);
    let words = sans(11.0, p.paper_ink).strong();
    let at = (lx + lw * 0.5, ly + lh - 6.0);
    words.put(b, s, m, at, lw - 12.0, Align2::CENTER_CENTER, Src::Str(buf));
    // Crackle is dust on the shell, hiss a grain on the window.
    if v.noise_on {
        for i in 0..(v.noise.crackle * 26.0) as u64 {
            let q = pos2(
                shell.left() + shell.width() * (0.03 + 0.94 * u(i, 33)),
                shell.top() + shell.height() * (0.03 + 0.94 * u(i, 34)),
            );
            if !label.expand(2.0 * k).contains(q) {
                b.dot(q, (0.5 + 0.6 * u(i, 35)) * k, with_alpha(p.paper, 0.4));
            }
        }
        for i in 0..(v.noise.hiss * 90.0) as u64 {
            let q = pos2(
                win.left() + win.width() * u(i, 31),
                win.top() + win.height() * u(i, 32),
            );
            b.dot(q, 0.4 * k, with_alpha(p.hub, 0.3));
        }
    }
    level(b, m, p, groove, look);
    way(b, m, p, look);
}

/// The two packs of tape on their hubs, turning with the song (the six teeth come round
/// whole where the song's turn does).
fn reels(b: &mut Brush, m: &Map, p: &VetusInk, win: Rect, look: &Look) {
    let k = m.k;
    let h = win.height();
    b.rect(win, Fill::Solid(p.tape_win));
    for (along, pack, turns) in [(0.22, 0.78, 1.0), (0.78, 0.58, 7.0 / 6.0)] {
        let c = pos2(win.left() + win.width() * along, win.center().y);
        // The pack's part inside the window; the label covers what is above and below it.
        b.circle(c, h * pack, Fill::Solid(p.pack));
        for i in 1..4 {
            let r = h * (0.28 + (pack - 0.28) * i as f32 / 4.0);
            b.circle_stroke(c, r, 0.6 * k, with_alpha(p.black, 0.18));
        }
        b.circle(c, h * 0.28, Fill::Solid(p.hub));
        b.circle(c, h * 0.17, Fill::Solid(p.hub_hole));
        for i in 0..6 {
            let a = (look.turn * turns + i as f32 / 6.0) * TAU;
            b.segment(
                part::at(c, h * 0.07, a),
                part::at(c, h * 0.16, a),
                1.6 * k,
                p.hub,
                false,
            );
        }
    }
    let light = Rect::from_min_max(win.min, pos2(win.right(), win.center().y));
    b.rect(
        light,
        Fill::V(with_alpha(p.white, 0.07), with_alpha(p.white, 0.0)),
    );
}

/// A worn label creases.
fn creases(
    b: &mut Brush,
    m: &Map,
    p: &VetusInk,
    (x, y, w, h): (f32, f32, f32, f32),
    win: Rect,
    wear: f32,
) {
    for i in 0..(wear * 8.0) as u64 {
        let q = (
            x + w * (0.02 + 0.8 * u(i, 22)),
            y + h * (0.36 + 0.4 * u(i, 21)),
        );
        let len = (w * (0.05 + 0.12 * u(i, 23))).min(x + w * 0.98 - q.0);
        let (a, z) = (m.p(q.0, q.1), m.p(q.0 + len, q.1 + 4.0 * (u(i, 24) - 0.5)));
        if Rect::from_two_pos(a, z).expand(2.0 * m.k).intersects(win) {
            continue;
        }
        b.segment(a, z, 0.7 * m.k, with_alpha(p.paper_ink, 0.22), false);
    }
}

/// The level window: the last second of the music as the tape holds it, stepped by the
/// bits and held by the rate.
fn level(b: &mut Brush, m: &Map, p: &VetusInk, groove: &Groove, look: &Look) {
    let k = m.k;
    let v = &look.s;
    let (x, y, w, h) = SHELL;
    let r = m.r(x + w * 0.2, y + h * 0.73, w * 0.6, h * 0.11);
    b.rrect(r, 2.0 * k, Fill::Solid(p.tape_win));
    let (x0, x1) = (r.left() + 4.0 * k, r.right() - 4.0 * k);
    let mid = r.center().y;
    let peaks = groove.peaks();
    let n = peaks.len().min(record::PER_TURN / 2);
    if n < 2 {
        b.hline(x0, x1, mid, k, with_alpha(p.level, 0.7));
        return;
    }
    let hold = if v.rate_on {
        (48_000.0 / v.rate_hz.max(1.0) * 2.0)
            .round()
            .clamp(1.0, 24.0) as usize
    } else {
        1
    };
    let steps = v
        .bits_on
        .then(|| cantus_dsp::math::exp2(v.bits * 0.5).clamp(2.0, 18.0));
    let (mut top, mut foot) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for j in 0..n {
        let ago = j - j % hold;
        let mut a = peaks[peaks.len() - 1 - ago].clamp(0.0, 1.0).sqrt();
        if let Some(l) = steps {
            a = (a * l).round() / l;
        }
        let px = x1 - (x1 - x0) * j as f32 / (n - 1) as f32;
        let half = (a * r.height() * 0.42).max(0.5 * k);
        top.push(pos2(px, mid - half));
        foot.push(pos2(px, mid + half));
    }
    b.between_soft(&top, &foot, with_alpha(p.level, 0.9));
}

/// The tape's way along the foot: round its guides, past the head, by the pinch roller —
/// creased where it drops out, the roller shaken by the flutter, a spark at the head when
/// a tick falls.
fn way(b: &mut Brush, m: &Map, p: &VetusInk, look: &Look) {
    let k = m.k;
    let v = &look.s;
    let (x, y, w, h) = SHELL;
    let ty = y + h * 0.9;
    let (x0, x1) = (x + w * 0.12, x + w * 0.88);
    let folds = if v.age_on {
        (v.age.drop * 8.0) as u64
    } else {
        0
    };
    let n = 96;
    let pts: Vec<Pos2> = (0..=n)
        .map(|i| {
            let f = i as f32 / n as f32;
            let mut dy = 0.0;
            for c in 0..folds {
                let far = (f - (0.1 + 0.8 * u(c, 41))).abs() * n as f32;
                if far < 2.0 {
                    dy += (2.0 - far) * if c % 2 == 0 { 0.9 } else { -0.9 };
                }
            }
            m.p(x0 + (x1 - x0) * f, ty + dy)
        })
        .collect();
    b.polyline(&pts, 1.4 * k, p.strand);
    let steel = |b: &mut Brush, c: Pos2, r: f32, fill: Color32, edge: Color32, wide: f32| {
        b.circle(c, r * k, Fill::Solid(fill));
        b.circle_stroke(c, r * k, wide * k, edge);
    };
    for gx in [x0, x1] {
        steel(b, m.p(gx, ty), 6.0, p.post, p.black, 0.6);
    }
    let head = m.r(x + w * 0.46, ty - 9.0, w * 0.08, 14.0);
    b.rrect(head, 2.0 * k, Fill::V(mix(p.steel, p.white, 0.3), p.steel));
    b.rrect_stroke(head, 2.0 * k, 0.6 * k, p.black);
    b.vline(
        head.center().x,
        head.top() + 2.0 * k,
        head.bottom() - 2.0 * k,
        0.8 * k,
        with_alpha(p.black, 0.6),
    );
    let shake = if v.wob_on { look.flutter * 0.9 } else { 0.0 };
    steel(
        b,
        m.p(x + w * 0.7 + shake, ty),
        9.0,
        p.roller,
        p.roller_rim,
        1.0,
    );
    b.dot(m.p(x + w * 0.7 + shake, ty), 1.6 * k, p.roller_rim);
    if look.clicks > 0.0 && v.noise_on {
        let a = (look.clicks / 4.0).min(1.0);
        let c = pos2(head.center().x, head.top() - 3.0 * k);
        b.dot(c, 2.6 * k, with_alpha(p.cream, 0.35 * a));
        b.dot(c, 1.2 * k, with_alpha(p.cream, 0.9 * a));
    }
}

/// The scale's end, cents: 40, or the next that holds what the wobble can reach.
fn reach(ct: f32) -> i32 {
    if ct <= 40.0 {
        40
    } else if ct <= 80.0 {
        80
    } else {
        160
    }
}

/// The wow and flutter as the pitch they make: the last two seconds, the newest at the
/// right; over them the depths Character leaves.
pub fn pitch(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &VetusInk,
    look: &Look,
    trace: &Trace,
    buf: &mut String,
) {
    let k = m.k;
    let v = &look.s;
    let (x, y, w, h) = TRACE;
    let l = Align2::LEFT_CENTER;
    let title = caps(11.0, p.g_dim, Weight::SemiBold, 0.06);
    let name = Src::Key("face.vetus.trace");
    title.put(b, s, m, (x, y + 11.0), w, l, name);
    buf.clear();
    if v.wob_on {
        let words = if look.aged {
            frame::tr("face.vetus.aged")
        } else {
            frame::tr("face.vetus.depths")
        };
        let wow = format!("{:.1}", v.wow_ct);
        let flut = format!("{:.1}", v.flut_ct);
        buf.push_str(&words.replace("{a}", &wow).replace("{b}", &flut));
    } else {
        buf.push_str(frame::tr("face.vetus.still"));
    }
    mono(11.0, p.g_ink).put(b, s, m, (x, y + 27.0), w, l, Src::Str(buf));
    let (top, foot) = (y + 38.0, y + h - 6.0);
    let mid = (top + foot) * 0.5;
    let end = reach(if v.wob_on { v.wow_ct + v.flut_ct } else { 0.0 });
    let per_ct = (foot - top) * 0.5 / end as f32;
    let (px0, px1) = (x + 30.0, x + w);
    for c in [end, 0, -end] {
        let yy = mid - c as f32 * per_ct;
        let ink = if c == 0 { p.grid_hi } else { p.grid };
        b.hline(m.p(px0, 0.0).x, m.p(px1, 0.0).x, m.p(0.0, yy).y, k, ink);
        buf.clear();
        signed(c as f32, buf);
        let words = mono(11.0, p.g_dim);
        let at = (px0 - 5.0, yy + 4.0);
        words.put(b, s, m, at, 40.0, Align2::RIGHT_CENTER, Src::Str(buf));
    }
    let pts = trace.points();
    let span = trace.span().max(2);
    let step = (px1 - px0) / (span - 1) as f32;
    let mut run: Vec<Pos2> = Vec::with_capacity(pts.len());
    let plot = (foot - top) * 0.5 + 3.0;
    for (i, ct) in pts.iter().enumerate() {
        if ct.is_finite() {
            let dy = (ct * per_ct).clamp(-plot, plot);
            run.push(m.p(px1 - (pts.len() - 1 - i) as f32 * step, mid - dy));
        } else if !run.is_empty() {
            draw(b, m, p, &mut run);
        }
    }
    draw(b, m, p, &mut run);
}

fn draw(b: &mut Brush, m: &Map, p: &VetusInk, run: &mut Vec<Pos2>) {
    if run.len() > 1 {
        paint::lit(b, m, p, run, 1.4, p.red);
    }
    run.clear();
}

/// The window's hover region under the object: the trace's own.
pub fn trace_rect(m: &Map) -> Rect {
    let r = m.r(TRACE.0, TRACE.1, TRACE.2, TRACE.3);
    r.expand2(vec2(4.0 * m.k, 0.0))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_scale_holds_the_wobble_and_a_sign_is_a_true_minus() {
        assert_eq!([34.0, 40.0, 54.0, 130.0].map(reach), [40, 40, 80, 160]);
        let said = |v: f32| {
            let mut w = String::new();
            signed(v, &mut w);
            w
        };
        assert_eq!(said(-20.4), "\u{2212}20");
        assert_eq!(said(12.6), "+13");
        assert_eq!(said(-0.3), "0");
    }
}
