//! The s-window's three glasses (`deesser_window.rs`): the meter bridge across the top, the
//! band window — the hero — and the history's three lanes. Phosphor on a glass that stays
//! dark in every theme; every reading the unit's: its parameters, the telemetry's columns and
//! the analyser's spectrum, as the classic face reads them.

use super::super::board::{Map, Words};
use super::super::frame;
use super::super::host::FxHost;
use super::window::{
    board_of, cond, glass_well_ui, mono, reading, sans, text_w, Minus, BRIDGE, GLASS, RIBBON,
};
use super::{Grab, State, POINTS};
use crate::kit::color::with_alpha;
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::SibilusInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, Style};
use cantus_dsp::sibilus::{self as ds, DeessSettings, Detection};
use egui::{pos2, Align2, Color32, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// The band window's axis: frequency and level.
const F0: f32 = 300.0;
const F1: f32 = 20_000.0;
/// The band window's scale: 54 dB tall (the board's −12 … −66), its top following the
/// signal in 12 dB steps between −12 and +12 dB — a loud "s" keeps its peak and what was
/// taken inside the glass instead of running flat along the ceiling.
const SPAN_DB: f32 = 54.0;
const TOP_MIN: f32 = -12.0;
const TOP_MAX: f32 = 12.0;
/// Headroom over the loudest point before the scale steps up, dB; and how long a quieter
/// spectrum waits before the scale steps down, s (it never pumps with every "s").
const TOP_ROOM: f32 = 3.0;
const TOP_HOLD_S: f64 = 3.0;

/// The band window's plot (board): its left, right, top and foot.
const PX0: f32 = GLASS.0 + 40.0;
const PX1: f32 = GLASS.0 + GLASS.2 - 12.0;
const PY0: f32 = GLASS.1 + 46.0;
const PY1: f32 = GLASS.1 + GLASS.3 - 46.0;

/// The plot's x of `f` Hz (board).
fn fx(f: f32) -> f32 {
    PX0 + (PX1 - PX0) * (f.max(1.0) / F0).ln() / (F1 / F0).ln()
}

/// The frequency at the plot's `x` (board).
fn f_at(x: f32) -> f32 {
    F0 * (F1 / F0).powf((x - PX0) / (PX1 - PX0))
}

/// The plot's y of a level (board).
fn dy(db: f32, top: f32) -> f32 {
    let f = ((top - db) / SPAN_DB).clamp(0.0, 1.0);
    PY0 + (PY1 - PY0) * f
}

/// How strong Night's bloom is in `p`'s room: none in Slate and Paper, whole in Night.
fn bloom(p: &SibilusInk) -> f32 {
    (p.glow / 2.2).clamp(0.0, 1.0)
}

/// A lit line on the glass, with Night's bloom round it (the kit's glow, not a blur).
fn lit_line(b: &mut Brush, p: &SibilusInk, pts: &[Pos2], w: f32, c: Color32, k: f32) {
    let g = bloom(p);
    if g > 0.0 {
        b.glow_polyline(pts, w, c, with_alpha(c, 0.22 * g), (2.0 + p.glow) * k);
    } else {
        b.polyline(pts, w, c);
    }
}

/// `|H|` of the detection band: 24 dB/oct high-pass at `lo` and low-pass at `hi`.
fn band(f: f32, lo: f32, hi: f32) -> f32 {
    let a = (lo / f).powi(8);
    let z = (f / hi).powi(8);
    1.0 / ((1.0 + a) * (1.0 + z)).sqrt()
}

/// An area under `pts` down to `base`, its colour from `top` at `y_top` to `foot` at `base`
/// (screen): a vertical gradient laid as geometry.
fn grad_area(b: &mut Brush, pts: &[Pos2], base: f32, y_top: f32, top: Color32, foot: Color32) {
    let at = |y: f32| {
        let t = ((y - y_top) / (base - y_top).max(1.0)).clamp(0.0, 1.0);
        top.lerp_to_gamma(foot, t)
    };
    for w in pts.windows(2) {
        let (a, z) = (w[0], w[1]);
        let (a0, z0) = (pos2(a.x, base), pos2(z.x, base));
        b.shaded_tri([a, z, z0], [at(a.y), at(z.y), foot]);
        b.shaded_tri([a, z0, a0], [at(a.y), foot, foot]);
    }
}

// ---- the meter bridge ------------------------------------------------------------------

/// The broadcast meter bridge across the rack: the band's level against the threshold and
/// the cut against the Range — two bars, each on its own scale, its mark over it, its
/// numbers at its end.
pub(super) fn bridge(
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SibilusInk,
    dss: &DeessSettings,
) {
    let (x, y, w, h) = BRIDGE;
    let k = m.k;
    let last = st.history.back().copied().unwrap_or_default();
    let level = if last.det_db > -119.0 {
        last.det_db
    } else {
        -120.0
    };
    let cut = last.gr_db.max(0.0);
    let peak = st.face.now.peak_db;
    let mid = x + w * 0.56;
    // The cut's scale: twice the Range, rounded up to twelve (marks every quarter).
    let full = ((dss.range_db.max(6.0) * 2.0) / 12.0).ceil() * 12.0;
    let rect = m.r(x, y, w, h);
    st.face.hits.bridge = rect;
    st.face.now.band_db = level;
    st.face.now.cut_db = cut;
    let resp = ui.interact(rect, ui.id().with("ds-face-bridge"), Sense::hover());
    let mut buf = std::mem::take(&mut st.face.buf);
    with_brush(ui.painter(), |b| {
        for (name, x0, x1, lo, hi) in [
            ("face.sibilus.band", x + 74.0, mid - 96.0, -60.0f32, 0.0f32),
            ("face.sibilus.cut", mid + 60.0, x + w - 186.0, 0.0, full),
        ] {
            let is_band = lo < 0.0;
            let tx = |v: f32| x0 + (x1 - x0) * ((v - lo) / (hi - lo)).clamp(0.0, 1.0);
            cond(12.0, p.p_ink, 0.1).put(
                b,
                s,
                m,
                (x0 - 58.0, y + 25.0),
                54.0,
                Align2::LEFT_CENTER,
                Src::Key(name),
            );
            b.rrect(
                m.r(x0, y + 14.0, x1 - x0, 13.0),
                2.0 * k,
                Fill::Solid(p.deep),
            );
            let g = bloom(p);
            let bar = |b: &mut Brush, a: f32, z: f32, c: Color32| {
                if z - a > 0.2 {
                    b.rrect(m.r(a, y + 15.0, z - a, 11.0), k, Fill::Solid(c));
                }
            };
            let (lit0, lit1) = if is_band {
                let thr = tx(dss.threshold_db);
                let now = tx(level);
                bar(b, x0, now.min(thr), p.in_ink);
                (thr, now)
            } else {
                (x0, tx(cut))
            };
            if lit1 > lit0 + 0.2 {
                if g > 0.0 {
                    b.rrect(
                        m.r(lit0 - 2.0, y + 11.0, lit1 - lit0 + 4.0, 19.0),
                        3.0 * k,
                        Fill::Solid(with_alpha(p.cyan, 0.22 * g)),
                    );
                }
                bar(b, lit0, lit1, p.cyan);
            }
            // The scale: six marks on the band, five on the cut.
            let n = if is_band { 6 } else { 5 };
            for i in 0..n {
                let v = lo + (hi - lo) * i as f32 / (n - 1) as f32;
                let xx = tx(v);
                b.vline(
                    m.p(xx, 0.0).x,
                    m.p(0.0, y + 28.0).y,
                    m.p(0.0, y + 31.0).y,
                    k,
                    p.p_dim,
                );
                buf.clear();
                if v.abs() < 0.01 {
                    buf.push('0');
                } else {
                    let _ = write!(buf, "\u{2212}{:.0}", v.abs());
                }
                mono(11.0, p.p_dim).put(
                    b,
                    s,
                    m,
                    (xx, y + 43.0),
                    30.0,
                    Align2::CENTER_CENTER,
                    Src::Str(&buf),
                );
            }
            // The mark: the threshold in gold, the Range pale.
            let (mv, mc) = if is_band {
                (dss.threshold_db, p.thr_ink)
            } else {
                (dss.range_db, p.cyan_hi)
            };
            let mx = tx(mv);
            b.vline(
                m.p(mx, 0.0).x,
                m.p(0.0, y + 9.0).y,
                m.p(0.0, y + 29.0).y,
                1.8 * k,
                mc,
            );
            b.polygon(
                &[
                    m.p(mx - 4.5, y + 6.0),
                    m.p(mx + 4.5, y + 6.0),
                    m.p(mx, y + 11.0),
                ],
                mc,
            );
            if is_band {
                buf.clear();
                if level > -119.0 {
                    let _ = write!(buf, "{}", Minus(level));
                } else {
                    buf.push_str("\u{2212}\u{221e}");
                }
                reading(
                    b,
                    s,
                    m,
                    (&buf, "dB"),
                    (x1 + 50.0, y + 26.0),
                    Align2::CENTER_CENTER,
                    (12.0, p.p_ink, p.p_dim),
                );
            } else {
                // Now and the deepest the history shows, as the classic cut lane prints: laid
                // from the bridge's right edge leftwards, so a longer word (Spanish «ahora»)
                // takes room from the gap, never from the other reading.
                let words = sans(11.0, p.p_dim, Weight::Medium);
                let right = BRIDGE.0 + BRIDGE.2 - 12.0;
                let mut widths = [(0.0f32, 0.0f32); 2];
                let pairs = [("ds.tag.now", cut), ("ds.tag.peak", peak)];
                for (i, (key, v)) in pairs.into_iter().enumerate() {
                    buf.clear();
                    let _ = write!(buf, "{}", Minus(-v));
                    let num = text_w(b, s, m, &mono(12.0, p.p_ink), Src::Str(&buf));
                    let unit = text_w(b, s, m, &words, Src::Str("dB")) + 4.0;
                    widths[i] = (text_w(b, s, m, &words, Src::Key(key)), num + unit);
                }
                let total: f32 = widths.iter().map(|(w, r)| w + 4.0 + r).sum();
                let gap = (right - x1 - 10.0 - total).clamp(6.0, 14.0);
                let mut rx = right;
                for (i, (key, v)) in pairs.into_iter().enumerate().rev() {
                    buf.clear();
                    let _ = write!(buf, "{}", Minus(-v));
                    let (l, _) = reading(
                        b,
                        s,
                        m,
                        (&buf, "dB"),
                        (rx, y + 26.0),
                        Align2::RIGHT_CENTER,
                        (12.0, p.p_ink, p.p_dim),
                    );
                    let lw = widths[i].0;
                    words.put(
                        b,
                        s,
                        m,
                        (l - 4.0, y + 26.0),
                        lw + 4.0,
                        Align2::RIGHT_CENTER,
                        Src::Key(key),
                    );
                    rx = l - 4.0 - lw - gap;
                }
            }
        }
    });
    st.face.buf = buf;
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("face.sibilus.band"),
            frame::tr("face.sibilus.bridge_tip"),
            Caps::NONE,
        );
    }
}

// ---- the band window -------------------------------------------------------------------

/// Keep the spectrum of the last "s": while an event cuts, the analyser's input spectrum at
/// its deepest cut so far, and that cut. What the band window shows until the next one.
fn keep_last_s(st: &mut State) {
    let gr = st.history.back().map_or(0.0, |c| c.gr_db);
    let face = &mut st.face;
    if gr > ds::EVENT_ON_DB {
        if !face.in_s || gr >= face.last_s_cut {
            face.last_s.clear();
            face.last_s.extend_from_slice(&st.spec_in);
            face.last_s_cut = gr;
        }
        face.in_s = true;
    } else if gr < ds::EVENT_OFF_DB {
        face.in_s = false;
    }
}

/// The band window: the input's spectrum of the last "s" and the output the unit's law
/// makes of it, the band the detector hears as a lit window (its own 24 dB/oct response),
/// what was taken hatched between the two; the edges as grips with their values in wells
/// under them (each a control), the defaults' notches on the axis, the band's centre.
#[allow(clippy::too_many_arguments)]
pub(super) fn window(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SibilusInk,
    dss: &DeessSettings,
) {
    keep_last_s(st);
    let k = m.k;
    let (gx, gy, gw, _) = GLASS;
    let (lo, hi) = ds::band_edges(dss.lo_hz, dss.hi_hz, st.sr);
    // What is drawn: the last "s" and its cut, or (none yet) the spectrum now and the cut now.
    // Drawn smoothed over a third of an octave (the analyser's sixth resolves a voice's
    // single harmonics into steps): the curve a mix engineer reads, as the board draws it.
    let mut shown = std::mem::take(&mut st.face.shown);
    let cut = if st.face.last_s.len() == POINTS {
        smooth(&st.face.last_s, &mut shown);
        st.face.last_s_cut
    } else {
        smooth(&st.spec_in, &mut shown);
        st.history.back().map_or(0.0, |c| c.gr_db)
    };
    let spec: &[f32] = &shown;
    st.face.now.window_cut = cut;
    let g = 10f32.powf(-cut / 20.0);
    let gain_db = |i: usize| 20.0 * (1.0 + (g - 1.0) * st.cut_amp[i]).abs().max(1e-4).log10();
    let plot = Rect::from_min_max(m.p(PX0, PY0), m.p(PX1, PY1));
    st.face.hits.plot = plot;
    let area = Rect::from_min_max(m.p(PX0, PY0 - 18.0), m.p(PX1, PY1));
    let resp = ui.interact(
        area,
        ui.id().with("ds-face-window"),
        Sense::click_and_drag(),
    );
    let hover = resp.hover_pos();
    let (xl, xh) = (m.p(fx(lo), 0.0).x, m.p(fx(hi), 0.0).x);
    let grab_w = 7.0 * k;
    let near_x = |x: f32| hover.is_some_and(|q| (q.x - x).abs() < grab_w);
    let drag = st.drag;
    let first = (0..POINTS).find(|&i| super::point_hz(i) >= F0).unwrap_or(0);
    // The scale's top: the loudest point drawn plus headroom, in 12 dB steps; up at once,
    // down only after the spectrum has wanted less for a while.
    let peak = spec[first..]
        .iter()
        .copied()
        .fold(f32::NEG_INFINITY, f32::max);
    let want = (12.0 * ((peak + TOP_ROOM) / 12.0).ceil()).clamp(TOP_MIN, TOP_MAX);
    let clock = ui.input(|i| i.time);
    let top = match st.face.top {
        Some(t) if want > t => want,
        Some(t) if want < t => {
            let since = *st.face.top_low_since.get_or_insert(clock);
            if clock - since >= TOP_HOLD_S {
                want
            } else {
                t
            }
        }
        Some(t) => t,
        None => want,
    };
    if want >= top {
        st.face.top_low_since = None;
    }
    st.face.top = Some(top);
    st.face.now.window_top_db = top;
    st.face.now.window_peak_db = peak;
    let mut pts = std::mem::take(&mut st.pts);
    let mut buf = std::mem::take(&mut st.face.buf);
    with_brush(&ui.painter_at(m.r(gx, gy, gw, GLASS.3)), |b| {
        // The grid and its words.
        for step in 1..=4 {
            let db = top - 12.0 * step as f32;
            b.hline(
                plot.left(),
                plot.right(),
                m.p(0.0, dy(db, top)).y,
                k,
                p.pgrid,
            );
            buf.clear();
            if db < -0.5 {
                let _ = write!(buf, "\u{2212}{:.0}", -db);
            } else if db > 0.5 {
                let _ = write!(buf, "+{db:.0}");
            } else {
                buf.push('0');
            }
            mono(11.0, p.p_dim).put(
                b,
                s,
                m,
                (PX0 - 6.0, dy(db, top) + 4.0),
                30.0,
                Align2::RIGHT_CENTER,
                Src::Str(&buf),
            );
        }
        sans(11.0, p.p_dim, Weight::Medium).put(
            b,
            s,
            m,
            (PX0 - 6.0, PY1 + 14.0),
            30.0,
            Align2::RIGHT_CENTER,
            Src::Str("dB"),
        );
        for (f, word) in [
            (500.0f32, "500"),
            (1_000.0, "1k"),
            (2_000.0, "2k"),
            (5_000.0, "5k"),
            (10_000.0, "10k"),
            (20_000.0, "20k"),
        ] {
            let strong = word == "1k" || word == "10k";
            b.vline(
                m.p(fx(f), 0.0).x,
                plot.top(),
                plot.bottom(),
                k,
                if strong { p.pgrid_hi } else { p.pgrid },
            );
            mono(11.0, p.p_dim).put(
                b,
                s,
                m,
                (fx(f), PY1 + 14.0),
                30.0,
                Align2::CENTER_CENTER,
                Src::Str(word),
            );
        }
        // The window: the band's own response.
        pts.clear();
        let n = 240;
        for j in 0..=n {
            let f = F0 * (F1 / F0).powf(j as f32 / n as f32);
            pts.push(m.p(fx(f), PY1 - (PY1 - PY0) * band(f, lo, hi)));
        }
        b.area(&pts, plot.bottom(), with_alpha(p.cyan, 0.13));
        // The output's fill, what was taken hatched over the input, the two lines.
        let at = |i: usize, db: f32| m.p(fx(super::point_hz(i)), dy(db, top));
        pts.clear();
        for (i, v) in spec.iter().enumerate().skip(first) {
            pts.push(at(i, v + gain_db(i)));
        }
        grad_area(
            b,
            &pts,
            plot.bottom(),
            plot.top(),
            with_alpha(p.cyan, 0.30),
            with_alpha(p.cyan, 0.03),
        );
        let px = b.px();
        for i in (first + 1)..POINTS {
            let (x0, x1) = (at(i - 1, 0.0).x, at(i, 0.0).x);
            let (top0, top1) = (at(i - 1, spec[i - 1]).y, at(i, spec[i]).y);
            let (out0, out1) = (pts[i - 1 - first].y, pts[i - first].y);
            if out1 - top1 > 0.5 * k || out0 - top0 > 0.5 * k {
                b.between(
                    &[pos2(x0, top0), pos2(x1, top1)],
                    &[pos2(x0, out0.max(top0)), pos2(x1, out1.max(top1))],
                    with_alpha(p.cyan, 0.10),
                );
                let mut x = x0;
                while x < x1 {
                    let t = (x - x0) / (x1 - x0).max(1e-3);
                    let y_top = top0 + (top1 - top0) * t;
                    let y_out = out0 + (out1 - out0) * t;
                    super::hatch_col(
                        b,
                        x,
                        y_top,
                        y_out,
                        px.max(1.0),
                        5.0 * k,
                        1.1 * k,
                        with_alpha(p.cyan, 0.85),
                    );
                    x += px.max(1.0);
                }
            }
        }
        let out_pts = std::mem::take(&mut pts);
        pts.clear();
        for (i, v) in spec.iter().enumerate().skip(first) {
            pts.push(at(i, *v));
        }
        b.polyline(&pts, 1.3 * k, p.in_ink);
        lit_line(b, p, &out_pts, 2.0 * k, p.cyan, k);
        pts = out_pts;
        // The defaults' notches on the axis: 5 and 12 kHz.
        for f in [5_000.0f32, 12_000.0] {
            b.polygon(
                &[
                    // 5 points tall (the board's 6 touched the «5k» under it at 200 %).
                    m.p(fx(f) - 3.5, PY1 + 5.0),
                    m.p(fx(f) + 3.5, PY1 + 5.0),
                    m.p(fx(f), PY1),
                ],
                p.p_ink,
            );
        }
        // The edges: a line down the glass and a grip at its top.
        for (x, grab) in [(xl, Grab::Lo), (xh, Grab::Hi)] {
            let hot = drag == Some(grab) || (drag.is_none() && near_x(x));
            b.vline(
                x,
                m.p(0.0, PY0 - 4.0).y,
                plot.bottom(),
                if hot { 2.5 } else { 1.5 } * k,
                p.cyan_hi,
            );
            let (bx, _) = board_of(m, pos2(x, 0.0));
            let grip = m.r(bx - 6.0, PY0 - 16.0, 12.0, 22.0);
            b.rrect(grip, 3.0 * k, Fill::V(p.grip0, p.grip1));
            b.rrect_stroke(
                grip,
                3.0 * k,
                0.8 * k,
                if hot { p.cyan } else { p.grip_edge },
            );
            for j in 0..3 {
                let yy = PY0 - 10.0 + j as f32 * 4.0;
                b.hline(
                    m.p(bx - 3.5, 0.0).x,
                    m.p(bx + 3.5, 0.0).x,
                    m.p(0.0, yy).y,
                    0.8 * k,
                    p.grip_line,
                );
            }
        }
        // The head: what each mark is, and the band's centre.
        let mut hx = gx + 12.0;
        let hy = gy + 20.0;
        let words = sans(11.0, p.p_dim, Weight::Medium);
        for (i, key) in [
            "face.sibilus.input",
            "face.sibilus.output",
            "face.sibilus.taken",
            "face.sibilus.hears",
        ]
        .into_iter()
        .enumerate()
        {
            match i {
                0 => b.hline(
                    m.p(hx, 0.0).x,
                    m.p(hx + 16.0, 0.0).x,
                    m.p(0.0, hy - 4.0).y,
                    1.6 * k,
                    p.in_ink,
                ),
                1 => b.hline(
                    m.p(hx, 0.0).x,
                    m.p(hx + 16.0, 0.0).x,
                    m.p(0.0, hy - 4.0).y,
                    2.2 * k,
                    p.cyan,
                ),
                2 => {
                    let sw = m.r(hx, hy - 9.0, 16.0, 10.0);
                    b.rrect(sw, 1.5 * k, Fill::Solid(with_alpha(p.cyan, 0.10)));
                    crate::views::fx::canvas::hatch(b, sw, 5.0 * k, k, p.cyan);
                    b.rrect_stroke(sw, 1.5 * k, 0.7 * k, p.cyan);
                }
                _ => b.rrect(
                    m.r(hx, hy - 9.0, 16.0, 10.0),
                    1.5 * k,
                    Fill::Solid(with_alpha(p.cyan, 0.30)),
                ),
            }
            let ink = if i == 1 || i == 2 { p.p_ink } else { p.p_dim };
            let w = Words {
                color: ink,
                ..words
            };
            w.put(
                b,
                s,
                m,
                (hx + 21.0, hy),
                200.0,
                Align2::LEFT_CENTER,
                Src::Key(key),
            );
            hx += 21.0 + text_w(b, s, m, &w, Src::Key(key)) + 14.0;
        }
        buf.clear();
        let centre = st.events.count > 0 && st.events.last_hz > 100.0;
        if centre {
            let _ = write!(buf, "{:.1}", st.events.last_hz / 1_000.0);
        } else {
            buf.push('\u{2014}');
        }
        let (l, _) = reading(
            b,
            s,
            m,
            (&buf, if centre { "kHz" } else { "" }),
            (gx + gw - 12.0, hy),
            Align2::RIGHT_CENTER,
            (11.5, p.p_ink, p.p_ink),
        );
        words.put(
            b,
            s,
            m,
            (l - 5.0, hy),
            80.0,
            Align2::RIGHT_CENTER,
            Src::Key("ds.tag.centre"),
        );
        if let Some(q) = hover.filter(|q| plot.contains(*q)) {
            // The frequency under the pointer.
            let (bx, _) = board_of(m, q);
            b.vline(q.x, plot.top(), plot.bottom(), k, p.pgrid_hi);
            buf.clear();
            let f = f_at(bx);
            if f >= 1_000.0 {
                let _ = write!(buf, "{:.1} kHz", f / 1_000.0);
            } else {
                let _ = write!(buf, "{f:.0} Hz");
            }
            let tag = m.r(bx + 4.0, PY1 - 22.0, 62.0, 18.0);
            b.rrect(tag, 2.0 * k, Fill::Solid(with_alpha(p.deep, 0.9)));
            mono(11.0, p.p_ink).put(
                b,
                s,
                m,
                (bx + 8.0, PY1 - 9.0),
                58.0,
                Align2::LEFT_CENTER,
                Src::Str(&buf),
            );
        }
    });
    st.pts = pts;
    st.face.buf = buf;
    // The grips' rects (tests point at them) and their wells.
    let (bl, _) = board_of(m, pos2(xl, 0.0));
    let (bh, _) = board_of(m, pos2(xh, 0.0));
    st.face.hits.grips = [
        m.r(bl - 6.0, PY0 - 16.0, 12.0, 22.0),
        m.r(bh - 6.0, PY0 - 16.0, 12.0, 22.0),
    ];
    // The wells centred on their edges, pushed apart when the band is narrower than both.
    let (mut cl, mut ch) = (bl, bh);
    let overlap = (cl + 34.0 + 4.0) - (ch - 34.0);
    if overlap > 0.0 {
        cl -= overlap * 0.5;
        ch += overlap * 0.5;
    }
    cl = cl.clamp(PX0 + 34.0, PX1 - 34.0 - 72.0);
    ch = ch.clamp(PX0 + 34.0 + 72.0, PX1 - 34.0);
    let sixth = 2f32.powf(1.0 / 6.0);
    let (lo_set, hi_set) = (dss.lo_hz, dss.hi_hz);
    let lo_fix = move |v: f32| v.min(hi_set / sixth);
    let hi_fix = move |v: f32| v.max(lo_set * sixth);
    st.face.hits.wells[0] = glass_well_ui(
        ui,
        s,
        m,
        p,
        host,
        "lo",
        (cl - 34.0, PY1 + 20.0, 68.0, 20.0),
        &khz_pill,
        &lo_fix,
    );
    st.face.hits.wells[1] = glass_well_ui(
        ui,
        s,
        m,
        p,
        host,
        "hi",
        (ch - 34.0, PY1 + 20.0, 68.0, 20.0),
        &khz_pill,
        &hi_fix,
    );
    // Drag: an edge, or the middle; a double-click resets the band.
    if resp.drag_started() {
        if let Some(q) = ui.input(|i| i.pointer.press_origin()) {
            st.drag = if (q.x - xl).abs() < grab_w {
                Some(Grab::Lo)
            } else if (q.x - xh).abs() < grab_w {
                Some(Grab::Hi)
            } else if q.x > xl && q.x < xh {
                Some(Grab::Band {
                    lo,
                    hi,
                    at_hz: f_at(board_of(m, q).0),
                })
            } else {
                None
            };
        }
    }
    if let (Some(gr), Some(q)) = (st.drag, resp.interact_pointer_pos()) {
        if resp.dragged() {
            let hz = f_at(board_of(m, q).0);
            match gr {
                Grab::Lo => super::set_band(host, Some(hz.clamp(ds::MIN_HZ, hi / sixth)), None),
                Grab::Hi => super::set_band(host, None, Some(hz.clamp(lo * sixth, ds::MAX_HZ))),
                Grab::Band { lo, hi, at_hz } => {
                    let r = (hz / at_hz).clamp(ds::MIN_HZ / lo, ds::MAX_HZ / hi);
                    super::set_band(host, Some(lo * r), Some(hi * r));
                }
                Grab::Threshold => {}
            }
        }
    }
    if resp.drag_stopped() && matches!(st.drag, Some(Grab::Lo | Grab::Hi | Grab::Band { .. })) {
        st.drag = None;
        host.end_gesture();
    }
    if resp.double_clicked() {
        super::set_band(host, Some(5_000.0), Some(12_000.0));
        host.end_gesture();
    }
    if near_x(xl) || near_x(xh) {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("ds.card.band"),
            frame::tr("face.sibilus.glass_tip"),
            Caps::NONE,
        );
    }
    st.face.shown = shown;
}

/// `src` smoothed into `out` (same length): a triangular window five points to each side,
/// a sixth of an octave on the analyser's 200 points (no allocation once grown).
fn smooth(src: &[f32], out: &mut Vec<f32>) {
    const HALF: usize = 5;
    out.clear();
    for i in 0..src.len() {
        let (a, z) = (i.saturating_sub(HALF), (i + HALF).min(src.len() - 1));
        let (mut sum, mut wsum) = (0.0f32, 0.0f32);
        for (j, v) in src.iter().enumerate().take(z + 1).skip(a) {
            let w = (HALF + 1 - i.abs_diff(j)) as f32;
            sum += w * v;
            wsum += w;
        }
        out.push(sum / wsum);
    }
}

fn khz_pill(v: f32, b: &mut String) {
    if v >= 1_000.0 {
        let _ = write!(b, "{:.1} kHz", v / 1_000.0);
    } else {
        let _ = write!(b, "{v:.0} Hz");
    }
}

// ---- the history -----------------------------------------------------------------------

/// The history: three lanes on one time axis, each on its own scale — the signal (what is
/// left, what is taken), the cut hanging from the top to its Range, the band's level with
/// the threshold you drag; the classifier's sibilance along its foot, where the s's peaked
/// at its end (what Learn sets the threshold from), the guard rails on its head. The wheel
/// looks back; a double-click returns to live.
#[allow(clippy::too_many_arguments)]
pub(super) fn ribbon(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SibilusInk,
    dss: &DeessSettings,
) {
    let (x, y, w, h) = RIBBON;
    let k = m.k;
    let (gx0, gx1) = (x + 122.0, x + w - 76.0);
    let sig = (y + 25.0, y + 59.0);
    let cut = (y + 64.0, y + 85.0);
    let det = (y + 91.0, y + h - 11.0);
    let voice = dss.detection == Detection::Voice;
    let range = dss.range_db.max(0.5);
    // The level lane's scale: −20 … −60 dB, or 0 … −60 when the threshold is above −22.
    let top_db = if dss.threshold_db > -22.0 { 0.0 } else { -20.0 };
    let ly =
        |db: f32| det.0 + (det.1 - det.0) * (top_db - db.clamp(-60.0, top_db)) / (top_db + 60.0);
    let ldb = |by: f32| top_db - (by - det.0) / (det.1 - det.0) * (top_db + 60.0);
    let cy = |g: f32| cut.0 + (cut.1 - cut.0) * (g / range).clamp(0.0, 1.0);
    let mid = (sig.0 + sig.1) * 0.5;
    let half = (sig.1 - sig.0) * 0.5;
    let amp = |lin: f32| lin.clamp(0.0, 1.0).sqrt() * half;
    let ty = ly(dss.threshold_db);

    let lanes = m.r(gx0 - 12.0, y + 22.0, gx1 - gx0 + 12.0, h - 22.0);
    let level_r = Rect::from_min_max(m.p(gx0, det.0), m.p(gx1, det.1));
    st.face.hits.lanes = lanes;
    st.face.hits.level = level_r;
    let resp = ui.interact(
        lanes,
        ui.id().with("ds-face-ribbon"),
        Sense::click_and_drag(),
    );
    // Ten seconds across the lanes.
    let col_s = st.col_s();
    let span = (10.0 / col_s).round().max(2.0) as usize;
    let step = (gx1 - gx0) / span as f32;
    if resp.hovered() {
        let d = ui.input(|i| i.smooth_scroll_delta);
        let by = (d.y + d.x) / (step * k).max(0.5);
        if by != 0.0 {
            let max = st.history.len().saturating_sub(1);
            st.scroll = (st.scroll as f32 + by).round().clamp(0.0, max as f32) as usize;
        }
    }
    if resp.double_clicked() {
        st.scroll = 0;
    }
    let end = st.history.len().saturating_sub(st.scroll);
    let start = end.saturating_sub(span);
    // The centre of column `i` (board).
    let x_of = |i: usize| gx1 - (end - i) as f32 * step + step * 0.5;
    let held = st.drag == Some(Grab::Threshold);
    let hover = resp.hover_pos();
    let near = hover.is_some_and(|q| {
        let (_, by) = board_of(m, q);
        level_r.x_range().contains(q.x) && (by - ty).abs() < 8.0 && by > det.0 - 4.0
    });
    let recent = (10.0 / col_s) as usize;
    let rate = super::closed_events(st.history.range(st.history.len().saturating_sub(recent)..));
    let paused = (st.scroll > 0).then_some(st.scroll as f32 * col_s);
    let mut peak = 0.0f32;
    for c in st.history.range(start..end) {
        peak = peak.max(c.gr_db);
    }
    st.face.now.peak_db = peak;
    st.face.now.columns = end - start;
    st.face.now.recent = rate;
    let e = st.events;
    let mut pts = std::mem::take(&mut st.pts);
    let mut buf = std::mem::take(&mut st.face.buf);
    let hist = &st.history;
    with_brush(&ui.painter_at(m.r(x, y, w, h)), |b| {
        let px = b.px();
        for yy in [y + 61.5, y + 88.0] {
            b.hline(
                m.p(x + 6.0, 0.0).x,
                m.p(x + w - 6.0, 0.0).x,
                m.p(0.0, yy).y,
                k,
                p.pgrid_hi,
            );
        }
        let labels = if top_db < -1.0 {
            [-30.0f32, -50.0]
        } else {
            [-20.0, -40.0]
        };
        for db in labels {
            b.hline(
                m.p(gx0, 0.0).x,
                m.p(gx1, 0.0).x,
                m.p(0.0, ly(db)).y,
                k,
                p.pgrid,
            );
            buf.clear();
            let _ = write!(buf, "\u{2212}{:.0}", -db);
            mono(11.0, p.p_dim).put(
                b,
                s,
                m,
                (x + w - 8.0, ly(db) + 4.0),
                40.0,
                Align2::RIGHT_CENTER,
                Src::Str(&buf),
            );
        }
        mono(11.0, p.p_dim).put(
            b,
            s,
            m,
            (x + w - 8.0, cut.0 + 8.0),
            40.0,
            Align2::RIGHT_CENTER,
            Src::Str("0"),
        );
        buf.clear();
        let _ = write!(buf, "{}", Minus(-dss.range_db));
        let r_txt = buf.trim_end_matches(".0").to_string();
        mono(11.0, p.p_dim).put(
            b,
            s,
            m,
            (x + w - 8.0, cut.1 + 2.0),
            40.0,
            Align2::RIGHT_CENTER,
            Src::Str(&r_txt),
        );

        // The columns.
        let sp = |bx: f32, by: f32| m.p(bx, by);
        let dim_in = with_alpha(p.in_ink, 0.55);
        let lvl = with_alpha(p.in_ink, 0.35);
        let left = with_alpha(p.cyan, 0.85);
        let over = with_alpha(p.cyan, 0.80);
        let active = |g: f32| g >= 0.5;
        let mut prev: Option<(f32, ds::Column)> = None;
        // `pts` holds the run of the level over the threshold.
        pts.clear();
        for (j, c) in hist.range(start..end).enumerate() {
            let bx = x_of(start + j);
            let silent = c.det_db < -119.0;
            if let Some((x0, q)) = prev {
                let (h0, h1) = (amp(q.input), amp(c.input));
                b.area(
                    &[sp(x0, mid - h0), sp(bx, mid - h1)],
                    m.p(0.0, mid).y,
                    dim_in,
                );
                b.area(
                    &[sp(x0, mid + h0), sp(bx, mid + h1)],
                    m.p(0.0, mid).y,
                    dim_in,
                );
                if active(c.gr_db) {
                    let i0 = if active(q.gr_db) {
                        amp(q.output).min(h0)
                    } else {
                        0.0
                    };
                    let i1 = amp(c.output).min(h1);
                    for sg in [-1.0f32, 1.0] {
                        b.between(
                            &[sp(x0, mid + sg * h0), sp(bx, mid + sg * h1)],
                            &[sp(x0, mid + sg * i0), sp(bx, mid + sg * i1)],
                            with_alpha(p.cyan, 0.10),
                        );
                    }
                    let xl = m.p(bx - step * 0.5, 0.0).x;
                    let cw = (step * k).max(px);
                    let (a1, o1) = (m.p(0.0, mid - h1).y, m.p(0.0, mid - i1).y);
                    super::hatch_col(
                        b,
                        xl,
                        a1,
                        o1,
                        cw,
                        4.0 * k,
                        px.max(0.8 * k),
                        with_alpha(p.cyan, 0.85),
                    );
                    let (a2, o2) = (m.p(0.0, mid + i1).y, m.p(0.0, mid + h1).y);
                    super::hatch_col(
                        b,
                        xl,
                        a2,
                        o2,
                        cw,
                        4.0 * k,
                        px.max(0.8 * k),
                        with_alpha(p.cyan, 0.85),
                    );
                    b.area(&[sp(x0, mid - i0), sp(bx, mid - i1)], m.p(0.0, mid).y, left);
                    b.area(&[sp(x0, mid + i0), sp(bx, mid + i1)], m.p(0.0, mid).y, left);
                }
                if q.gr_db > 0.01 || c.gr_db > 0.01 {
                    b.area(
                        &[sp(x0, cy(q.gr_db)), sp(bx, cy(c.gr_db))],
                        m.p(0.0, cut.0).y,
                        left,
                    );
                }
                if !silent {
                    let (d0, d1) = (ly(q.det_db), ly(c.det_db));
                    b.area(&[sp(x0, d0), sp(bx, d1)], m.p(0.0, det.1).y, lvl);
                    if c.det_db > dss.threshold_db || q.det_db > dss.threshold_db {
                        b.area(
                            &[sp(x0, d0.min(ty)), sp(bx, d1.min(ty))],
                            m.p(0.0, ty).y,
                            over,
                        );
                    }
                }
            }
            // The lit edge of the level where it is over the threshold.
            if !silent && c.det_db > dss.threshold_db {
                pts.push(sp(bx, ly(c.det_db)));
            } else {
                if pts.len() > 1 {
                    lit_line(b, p, &pts, 1.2 * k, p.cyan_hi, k);
                }
                pts.clear();
            }
            if voice && c.conf > 0.02 {
                let r = Rect::from_min_max(
                    m.p(bx - step * 0.5, y + h - 8.0),
                    m.p(bx + step * 0.5, y + h - 4.0),
                );
                b.rect(r, Fill::Solid(with_alpha(p.cyan, c.conf.clamp(0.0, 1.0))));
            }
            prev = Some((bx, *c));
        }
        if pts.len() > 1 {
            lit_line(b, p, &pts, 1.2 * k, p.cyan_hi, k);
        }
        // Where the s's peaked: a histogram on the level's own scale, 3 dB a bin.
        let mut bins = [0usize; 20];
        super::runs(hist.range(start..end), voice, |pk| {
            let bin = ((pk + 60.0) / 3.0).floor();
            if (0.0..20.0).contains(&bin) {
                bins[bin as usize] += 1;
            }
        });
        let most = bins.iter().copied().max().unwrap_or(1).max(1) as f32;
        for (bin, n) in bins.iter().enumerate() {
            if *n == 0 {
                continue;
            }
            let lo = -60.0 + bin as f32 * 3.0;
            if lo + 3.0 > top_db + 0.01 {
                continue;
            }
            let len = (*n as f32 * 7.0)
                .min(7.0 * (most.min(8.0)) * (*n as f32 / most))
                .min(56.0);
            let r = Rect::from_min_max(
                m.p(gx1 + 7.0, ly(lo + 3.0) + 0.6),
                m.p(gx1 + 7.0 + len.max(3.0), ly(lo) - 0.6),
            );
            b.rrect(r, k, Fill::Solid(p.cyan_hi));
        }
        // The Range's line and the threshold's.
        b.dashed(
            &[m.p(gx0, cut.1), m.p(gx1, cut.1)],
            1.2 * k,
            p.cyan_hi,
            3.0 * k,
            3.0 * k,
        );
        b.dashed(
            &[m.p(gx0, ty), m.p(gx1, ty)],
            if held || near { 2.0 } else { 1.4 } * k,
            p.thr_ink,
            6.0 * k,
            4.0 * k,
        );
        b.polygon(
            &[
                m.p(gx0 - 9.0, ty - 4.5),
                m.p(gx0, ty),
                m.p(gx0 - 9.0, ty + 4.5),
            ],
            p.thr_ink,
        );
        // The lanes' names.
        let names = sans(11.0, p.p_dim, Weight::Medium);
        names.put(
            b,
            s,
            m,
            (x + 12.0, mid + 4.0),
            104.0,
            Align2::LEFT_CENTER,
            Src::Key("face.sibilus.signal"),
        );
        names.put(
            b,
            s,
            m,
            (x + 12.0, cut.0 + 14.0),
            104.0,
            Align2::LEFT_CENTER,
            Src::Key("face.sibilus.lane_cut"),
        );
        names.put(
            b,
            s,
            m,
            (x + 12.0, det.0 + 9.0),
            104.0,
            Align2::LEFT_CENTER,
            Src::Key("face.sibilus.level"),
        );
        let thr_y = (ty + 8.0).clamp(det.0 + 22.0, y + h - 14.0);
        sans(11.0, p.thr_ink, Weight::Medium).put(
            b,
            s,
            m,
            (x + 12.0, thr_y),
            104.0,
            Align2::LEFT_CENTER,
            Src::Key("face.sibilus.threshold"),
        );
        if voice {
            names.put(
                b,
                s,
                m,
                (x + 12.0, y + h - 3.0),
                104.0,
                Align2::LEFT_CENTER,
                Src::Key("face.sibilus.sibilance"),
            );
        }
        if let Some(q) = hover.filter(|q| lanes.contains(*q) && q.x > m.p(gx0, 0.0).x) {
            b.vline(q.x, m.p(0.0, sig.0).y, m.p(0.0, det.1).y, k, p.pgrid_hi);
        }
    });
    // The head: the guard rails, what each mark is, live or paused.
    with_brush(&ui.painter_at(m.r(x, y, w, h)), |b| {
        let hy = y + 16.0;
        sans(11.5, p.p_ink, Weight::SemiBold).put(
            b,
            s,
            m,
            (x + 12.0, hy),
            60.0,
            Align2::LEFT_CENTER,
            Src::Key("ds.card.history"),
        );
        let words = sans(11.0, p.p_dim, Weight::Medium);
        let mut hx = x + 72.0;
        if e.count == 0 {
            words.put(
                b,
                s,
                m,
                (hx, hy),
                300.0,
                Align2::LEFT_CENTER,
                Src::Key("ds.stats_none"),
            );
            // The legend's marks stop short of it (`rx < hx` below).
            hx += text_w(b, s, m, &words, Src::Key("ds.stats_none")) + 16.0;
        } else {
            let heavy = e.mean_gr_db > super::HEAVY_DB;
            for (key, val, unit, ink) in [
                ("ds.tag.events", e.count as f32, "", p.p_ink),
                ("ds.tag.recent", rate as f32, "", p.p_ink),
                (
                    "ds.tag.avg",
                    e.mean_gr_db,
                    "dB",
                    if heavy { p.danger } else { p.p_ink },
                ),
                ("ds.tag.max", e.max_gr_db, "dB", p.p_ink),
            ] {
                words.put(b, s, m, (hx, hy), 120.0, Align2::LEFT_CENTER, Src::Key(key));
                hx += text_w(b, s, m, &words, Src::Key(key)) + 6.0;
                buf.clear();
                if unit.is_empty() {
                    let _ = write!(buf, "{val:.0}");
                } else {
                    let _ = write!(buf, "{val:.1}");
                }
                let (_, r) = reading(
                    b,
                    s,
                    m,
                    (&buf, unit),
                    (hx, hy),
                    Align2::LEFT_CENTER,
                    (
                        11.5,
                        ink,
                        if heavy && !unit.is_empty() {
                            ink
                        } else {
                            p.p_ink
                        },
                    ),
                );
                hx = r + 16.0;
            }
        }
        // At the right: live (or how far back), then the marks leftwards.
        let mut rx = x + w - 66.0;
        match paused {
            Some(back) => {
                buf.clear();
                let _ = write!(buf, "\u{2212}{back:.1} s");
                let tag = sans(11.5, p.thr_ink, Weight::SemiBold);
                let (l, _) = reading(
                    b,
                    s,
                    m,
                    (&buf, ""),
                    (x + w - 10.0, hy),
                    Align2::RIGHT_CENTER,
                    (11.5, p.thr_ink, p.thr_ink),
                );
                tag.put(
                    b,
                    s,
                    m,
                    (l - 5.0, hy),
                    80.0,
                    Align2::RIGHT_CENTER,
                    Src::Key("ds.tag.paused"),
                );
                rx = l - 5.0 - text_w(b, s, m, &tag, Src::Key("ds.tag.paused")) - 16.0;
            }
            None => {
                // Right-aligned on the board's edge: Spanish «En vivo» is longer than «Live».
                let tag = sans(11.5, p.p_ink, Weight::SemiBold);
                let tw = text_w(b, s, m, &tag, Src::Key("ds.tag.live"));
                let l = x + w - 16.0 - tw;
                tag.put(
                    b,
                    s,
                    m,
                    (l, hy),
                    tw + 4.0,
                    Align2::LEFT_CENTER,
                    Src::Key("ds.tag.live"),
                );
                b.circle(m.p(l - 8.0, y + 12.0), 3.2 * k, Fill::Solid(p.cyan));
                rx = rx.min(l - 8.0 - 3.2 - 16.0);
            }
        }
        for (i, key) in [
            "face.sibilus.peaked",
            "face.sibilus.taken",
            "ds.legend.left",
        ]
        .into_iter()
        .enumerate()
        {
            rx -= text_w(b, s, m, &words, Src::Key(key));
            if rx < hx {
                break;
            }
            words.put(b, s, m, (rx, hy), 200.0, Align2::LEFT_CENTER, Src::Key(key));
            rx -= 21.0;
            match i {
                0 => {
                    for (j, wd) in [9.0f32, 16.0, 6.0].into_iter().enumerate() {
                        b.rrect(
                            m.r(rx, y + 7.0 + j as f32 * 3.6, wd, 2.6),
                            0.8 * k,
                            Fill::Solid(p.cyan_hi),
                        );
                    }
                }
                1 => {
                    let sw = m.r(rx, y + 7.0, 16.0, 10.0);
                    b.rrect(sw, 1.5 * k, Fill::Solid(with_alpha(p.cyan, 0.10)));
                    crate::views::fx::canvas::hatch(b, sw, 4.0 * k, k, p.cyan);
                    b.rrect_stroke(sw, 1.5 * k, 0.7 * k, p.cyan);
                }
                _ => b.rrect(
                    m.r(rx, y + 7.0, 16.0, 10.0),
                    1.5 * k,
                    Fill::Solid(with_alpha(p.cyan, 0.85)),
                ),
            }
            rx -= 14.0;
        }
    });
    // The hovered column, in real units.
    if let Some(q) = hover.filter(|q| q.x > m.p(gx0, 0.0).x && q.x < m.p(gx1, 0.0).x) {
        let (bx, _) = board_of(m, q);
        let back = ((gx1 - bx) / step).floor();
        if back >= 0.0 && (back as usize) < end - start && !held {
            let i = end - 1 - back as usize;
            super::hover_words(st, i, voice, end);
            let text = st.words.hover_text.as_str();
            with_brush(ui.painter(), |b| {
                let words = mono(11.0, p.p_ink);
                let tw = text_w(b, s, m, &words, Src::Str(text));
                let tx = if bx + 12.0 + tw < gx1 {
                    bx + 8.0
                } else {
                    (bx - 8.0 - tw).max(gx0)
                };
                let r = m.r(tx - 4.0, sig.0 - 2.0, tw + 8.0, 16.0);
                b.rrect(r, 2.0 * k, Fill::Solid(with_alpha(p.deep, 0.92)));
                words.put(
                    b,
                    s,
                    m,
                    (tx, sig.0 + 10.0),
                    tw + 4.0,
                    Align2::LEFT_CENTER,
                    Src::Str(text),
                );
            });
        }
    }
    st.pts = pts;
    st.face.buf = buf;
    // The threshold dragged on the level lane: what is grabbed is decided where the button
    // went down.
    let pressed_near = ui.input(|i| i.pointer.press_origin()).is_some_and(|q| {
        let (_, by) = board_of(m, q);
        level_r.x_range().contains(q.x) && (by - ty).abs() < 8.0
    });
    if resp.drag_started() && pressed_near {
        st.drag = Some(Grab::Threshold);
    }
    if st.drag == Some(Grab::Threshold) && resp.dragged() {
        if let Some(q) = resp.interact_pointer_pos() {
            let (_, by) = board_of(m, q);
            host.set("thr", ldb(by).clamp(-60.0, 0.0), Some("thr"));
        }
    }
    if resp.drag_stopped() && st.drag == Some(Grab::Threshold) {
        st.drag = None;
        host.end_gesture();
    }
    if near || held {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("ds.card.history"),
            frame::tr(if paused.is_some() {
                "ds.paused_tip"
            } else {
                "ds.history_tip"
            }),
            Caps::NONE,
        );
    }
}
