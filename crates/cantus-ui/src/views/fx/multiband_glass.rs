//! Multiplex's face, its glass (round 51, `multiband_curtains.rs` says what it is): the
//! gain lane with the curtains on top, the level region under it, the crossovers on the
//! axis, the bands' numbers over the columns — every gesture of the display of before —
//! and the band's transfer in its card.

use super::curtains::{
    bloom, caps, deck_of, glass_of, mono, mono_bold, mono_words, sans, text_w, Grab, Hover, Plus,
    Whole, NP,
};
use super::{
    centre_hz, key, quick_bands, reach, remove_band, split_at, with_fmt, Flags, Hz, Menu, Ratio,
    State, TGrab, HI_HZ, LO_HZ, MIN_OCT,
};
use crate::i18n::{t, tf};
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::MultiplexInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, Style};
use cantus_core::fx::multiband::MB_BANDS;
use cantus_dsp::multiplex::{
    gain_db as curve_gain_db, response_part_db, transfer_db, BandSettings, Layout, Placement,
    Settings,
};
use cantus_engine::fx::multiband::{T_GAIN, T_LEVEL};
use egui::{pos2, Align2, Pos2, Rect, Sense};

use super::super::board::Map;
use super::super::frame;

// ---- geometry (board points, the window's) ---------------------------------------------

/// The glass.
pub(super) const GX0: f32 = 56.0;
pub(super) const GX1: f32 = 916.0;
pub(super) const GY0: f32 = 102.0;
pub(super) const GY1: f32 = 338.0;
/// The gain lane: 4 points a dB, +9 … −13.5 dB, its rail at 0 dB.
const GPX: f32 = 4.0;
const RAILY: f32 = GY0 + 6.0 + 9.0 * GPX;
/// The gain lane's floor; the level region's top; 0 dBFS; its points a dB.
const GL1: f32 = GY0 + 96.0;
const LY0: f32 = GL1 + 4.0;
const LV0: f32 = LY0 + 4.0;
const PXDB: f32 = (GY1 - 4.0 - LV0) / 66.0;
/// Under it a band's level bar is empty (today's).
const LEVEL_LO: f32 = -60.0;

/// The board x of `hz`.
pub(super) fn fx(hz: f32) -> f32 {
    let f = (hz.max(1.0) / LO_HZ).ln() / (HI_HZ / LO_HZ).ln();
    GX0 + (GX1 - GX0) * f
}

/// The frequency at board `x`.
fn hz_at(x: f32) -> f32 {
    LO_HZ * (HI_HZ / LO_HZ).powf((x - GX0) / (GX1 - GX0))
}

/// The board y of a level, dBFS.
pub(super) fn ylev(db: f32) -> f32 {
    LV0 - db * PXDB
}

fn lev_at(y: f32) -> f32 {
    (LV0 - y) / PXDB
}

/// The board y of a gain, dB (held in the lane).
fn ygain(db: f32) -> f32 {
    (RAILY - db * GPX).clamp(GY0 + 1.0, GL1 - 1.0)
}

fn gain_at(y: f32) -> f32 {
    (RAILY - y) / GPX
}

/// A band's column, board x.
fn span(lay: &Layout, b: usize) -> Option<(f32, f32)> {
    let (lo, hi) = lay.edges(b)?;
    Some((lo.map_or(GX0, fx), hi.map_or(GX1, fx)))
}

/// The point `i` of the hem: its board x and frequency.
fn point(i: usize) -> (f32, f32) {
    let x = GX0 + 2.0 * i as f32;
    (x, hz_at(x))
}

/// What a band is doing, as the glass draws it.
struct Bands {
    /// Its gain now (its own and its dynamics), the floor when it is not heard.
    now: [f32; MB_BANDS],
    /// Its own gain plus the deepest of the last two seconds.
    hold: [f32; MB_BANDS],
    /// Some band works on the mid or the side alone.
    split: bool,
}

/// Each band's gain now and its hold, from the settings, the telemetry and the history.
fn bands(st: &State, set: &Settings, lay: &Layout, tel: &[f32; 64]) -> Bands {
    let statics: [f32; MB_BANDS] = std::array::from_fn(|b| {
        if set.bands[b].on {
            set.bands[b].gain_db
        } else {
            0.0
        }
    });
    // Solo and mute are part of what is heard: a silent band is at the floor.
    let any_solo = set.bands.iter().any(|b| b.used && b.solo);
    let silent = |b: usize| set.bands[b].mute || (any_solo && !set.bands[b].solo);
    let newest = st.stamps.back().copied().unwrap_or(0.0);
    let deepest: [f32; MB_BANDS] = std::array::from_fn(|b| {
        st.history
            .iter()
            .zip(st.stamps.iter())
            .rev()
            .take_while(|(_, t)| newest - **t <= super::curtains::HOLD_S)
            .map(|(h, _)| h[b])
            .fold(
                tel[T_GAIN + b],
                |m, v| if v.abs() > m.abs() { v } else { m },
            )
    });
    Bands {
        now: std::array::from_fn(|b| {
            if silent(b) {
                -60.0
            } else {
                statics[b] + tel[T_GAIN + b]
            }
        }),
        hold: std::array::from_fn(|b| {
            if silent(b) {
                -60.0
            } else {
                statics[b] + deepest[b]
            }
        }),
        split: (0..lay.n).any(|p| set.bands[lay.order[p]].placement != Placement::Stereo),
    }
}

/// The hem now (and the side's), into the face's buffers: only when what it is made of
/// changed.
fn curves(st: &mut State, set: &Settings, bands: &Bands, sr: f32) {
    let key = (*set, bands.now, sr, bands.split);
    if st.face.curve_for == Some(key) {
        return;
    }
    st.face.curve_for = Some(key);
    for i in 0..NP {
        let (_, hz) = point(i);
        st.face.mid[i] = response_part_db(set, &bands.now, sr, hz, false);
        st.face.side[i] = if bands.split {
            response_part_db(set, &bands.now, sr, hz, true)
        } else {
            st.face.mid[i]
        };
    }
}

/// Whether a section works: its ratio is not 1:1 and its range not zero.
fn upper_on(b: &BandSettings) -> bool {
    b.ratio != 1.0 && b.range_db > 0.0
}

fn lower_on(b: &BandSettings) -> bool {
    b.ratio_lo != 1.0 && b.range_lo_db > 0.0
}

/// Where each free key bar sits: its row up from the glass's foot, by band number.
fn key_rows(set: &Settings, lay: &Layout) -> [Option<f32>; MB_BANDS] {
    let mut rows = [None; MB_BANDS];
    let mut row = 0.0;
    for p in 0..lay.n {
        let b = lay.order[p];
        if set.bands[b].key_free {
            rows[b] = Some(GY1 - 8.0 - row * 9.0);
            row += 1.0;
        }
    }
    rows
}

/// What the pointer is on, board: a gain dot, a key's end, a threshold, a crossover.
fn hit(st: &State, set: &Settings, lay: &Layout, q: Pos2) -> Option<Grab> {
    let rows = key_rows(set, lay);
    for p in 0..lay.n {
        let b = lay.order[p];
        let dot = pos2(fx(centre_hz(lay, b)), ygain(set.bands[b].gain_db));
        if q.distance(dot) <= 8.5 {
            return Some(Grab::Gain(b, set.bands[b].gain_db, q.y));
        }
    }
    for p in 0..lay.n {
        let b = lay.order[p];
        if let Some(ky) = rows[b] {
            let band = &set.bands[b];
            for (x, lo) in [(fx(band.key_lo_hz), true), (fx(band.key_hi_hz), false)] {
                if q.distance(pos2(x, ky)) <= 7.0 {
                    return Some(Grab::Key(b, lo));
                }
            }
        }
    }
    if q.y >= LY0 && q.y <= GY1 {
        for p in 0..lay.n {
            let b = lay.order[p];
            let Some((x0, x1)) = span(lay, b) else {
                continue;
            };
            if q.x < x0 || q.x > x1 {
                continue;
            }
            let band = &set.bands[b];
            if (q.y - ylev(band.thr_db)).abs() <= 5.0 {
                return Some(Grab::Threshold(b, false));
            }
            let shown = lower_on(band) || st.selected == Some(b);
            if shown && (q.y - ylev(band.thr_lo_db)).abs() <= 5.0 {
                return Some(Grab::Threshold(b, true));
            }
        }
    }
    for p in 1..lay.n {
        let x = fx(lay.crossovers[p - 1]);
        let on_line = (q.x - x).abs() <= 5.0 && q.y >= GY0 && q.y <= GY1;
        let on_chip = (q.x - x).abs() <= 30.0 && q.y > GY1 && q.y <= GY1 + 28.0;
        if on_line || on_chip {
            return Some(Grab::Crossover(lay.order[p]));
        }
    }
    None
}

/// The band whose column holds board `x`.
fn band_at(lay: &Layout, x: f32) -> Option<usize> {
    (0..lay.n)
        .map(|p| lay.order[p])
        .find(|b| span(lay, *b).is_some_and(|(x0, x1)| x >= x0 && x < x1))
}

/// The band a split curve at board `x` belongs to: of the bands on the mid or the side
/// alone, the one whose column is nearest (it is what lifts the side there).
fn side_band(set: &Settings, lay: &Layout, x: f32) -> Option<usize> {
    (0..lay.n)
        .map(|p| lay.order[p])
        .filter(|b| set.bands[*b].placement != Placement::Stereo)
        .min_by(|a, b| {
            let d = |bn: usize| {
                span(lay, bn).map_or(f32::MAX, |(x0, x1)| {
                    if x < x0 {
                        x0 - x
                    } else if x > x1 {
                        x - x1
                    } else {
                        0.0
                    }
                })
            };
            d(*a).total_cmp(&d(*b))
        })
}

/// Where the glass's words stand (board rects): the vertical lines (the grid's decades, the
/// crossovers) give way to them, so no line runs through a word.
pub(super) struct Holes {
    r: [Rect; 2 * MB_BANDS + MB_BANDS + 1],
    n: usize,
}

impl Holes {
    fn push(&mut self, r: Rect) {
        if self.n < self.r.len() {
            self.r[self.n] = r;
            self.n += 1;
        }
    }

    /// A vertical line at board `x` down the glass, in pieces round the words; dashed when
    /// `dash` (on, off) is given.
    fn vline(
        &self,
        b: &mut Brush,
        m: &Map,
        x: f32,
        w: f32,
        c: egui::Color32,
        dash: Option<(f32, f32)>,
    ) {
        let mut cuts = [(0.0f32, 0.0f32); 2 * MB_BANDS + MB_BANDS + 1];
        let mut nc = 0;
        for r in &self.r[..self.n] {
            if x >= r.left() && x <= r.right() {
                cuts[nc] = (r.top(), r.bottom());
                nc += 1;
            }
        }
        cuts[..nc].sort_by(|a, z| a.0.total_cmp(&z.0));
        let mut y = GY0;
        let piece = |b: &mut Brush, y0: f32, y1: f32| {
            if y1 - y0 < 0.5 {
                return;
            }
            match dash {
                Some((on, off)) => b.dashed(&[m.p(x, y0), m.p(x, y1)], w, c, on, off),
                None => b.vline(m.p(x, 0.0).x, m.p(0.0, y0).y, m.p(0.0, y1).y, w, c),
            }
        };
        for (top, bottom) in &cuts[..nc] {
            piece(b, y, top.max(y));
            y = y.max(*bottom);
        }
        piece(b, y, GY1);
    }
}

/// The words' rects in the glass, as [`glass_words`] lays them.
#[allow(clippy::too_many_arguments)]
fn holes(
    b: &Brush,
    s: &Style,
    m: &Map,
    st: &State,
    set: &Settings,
    lay: &Layout,
    bands: &Bands,
) -> Holes {
    let mut h = Holes {
        r: [Rect::NOTHING; 2 * MB_BANDS + MB_BANDS + 1],
        n: 0,
    };
    if lay.n == 0 {
        return h;
    }
    // The legend: one row.
    let words = sans(11.0, egui::Color32::TRANSPARENT, Weight::Regular);
    let mut x = GX0 + 12.0;
    for (i, (gap, key)) in [
        (19.0, "face.multiplex.curtain"),
        (21.0, "face.multiplex.deepest"),
        (19.0, "face.multiplex.range"),
        (15.0, "face.multiplex.own"),
        (19.0, "mb.flag_side"),
    ]
    .into_iter()
    .enumerate()
    {
        if i == 4 && !bands.split {
            continue;
        }
        x += gap + text_w(b, s, m, &words, Src::Key(key)) + 14.0;
    }
    let (y0, y1) = (GY0 + 4.0, GY0 + 23.0);
    h.push(Rect::from_min_max(pos2(GX0 + 8.0, y0), pos2(x - 10.0, y1)));
    // Each column's readings, and its free key's word.
    let rows = key_rows(set, lay);
    for pos in 0..lay.n {
        let bn = lay.order[pos];
        let band = &set.bands[bn];
        let Some((x0, x1)) = span(lay, bn) else {
            continue;
        };
        let show_lo = lower_on(band) || st.selected == Some(bn);
        let mut wide = 0.0f32;
        let mut n = 0.0;
        for (lower, thr, ratio) in [
            (false, band.thr_db, band.ratio),
            (true, band.thr_lo_db, band.ratio_lo),
        ] {
            if lower && !show_lo {
                continue;
            }
            n += 1.0;
            with_fmt(
                format_args!("{} \u{b7} {}", Whole(thr), Ratio(ratio)),
                |t| {
                    let tw = text_w(b, s, m, &words, Src::Str(t));
                    if x0 + 26.0 + tw <= x1 - 4.0 {
                        wide = wide.max(tw);
                    }
                },
            );
        }
        if wide > 0.0 {
            h.push(Rect::from_min_max(
                pos2(x0 + 24.0, LV0 + 3.0),
                pos2(x0 + 28.0 + wide, LV0 + 18.0 + (n - 1.0) * 13.0),
            ));
        }
        if let Some(ky) = rows[bn] {
            let kx0 = fx(band.key_lo_hz);
            let w = text_w(b, s, m, &words, Src::Key("mb.flag_key"));
            h.push(Rect::from_min_max(
                pos2(kx0 - 8.0 - w, ky - 6.0),
                pos2(kx0 - 4.0, ky + 7.0),
            ));
        }
    }
    h
}

/// The glass's geometry, in one mesh, clipped to it.
#[allow(clippy::too_many_arguments)]
fn paint(
    b: &mut Brush,
    m: &Map,
    p: &MultiplexInk,
    st: &State,
    set: &Settings,
    lay: &Layout,
    tel: &[f32; 64],
    bands: &Bands,
    hot: Option<Grab>,
    holes: &Holes,
) {
    let k = m.k;
    let sel = st.selected;
    let glow = bloom(p);
    b.rrect(
        m.r(GX0 - 2.0, GY0 - 2.0, GX1 - GX0 + 4.0, GY1 - GY0 + 4.0),
        5.0 * k,
        Fill::Solid(p.glass_edge),
    );
    b.rrect(
        m.r(GX0, GY0, GX1 - GX0, GY1 - GY0),
        4.0 * k,
        Fill::V(p.glass_hi, p.glass),
    );
    // Each band a column of glass, tinted by its hue (the picked one brighter).
    for pos in 0..lay.n {
        let bn = lay.order[pos];
        let Some((x0, x1)) = span(lay, bn) else {
            continue;
        };
        let band = &set.bands[bn];
        let col = glass_of(p, bn);
        let (a0, a1, a2) = if sel == Some(bn) {
            (0.16, 0.04, 0.10)
        } else {
            (0.07, 0.04, 0.03)
        };
        let f = if !band.on || band.mute { 0.4 } else { 1.0 };
        let mid = (GY0 + GY1) * 0.5;
        b.rect(
            m.r(x0, GY0, x1 - x0, mid - GY0),
            Fill::V(with_alpha(col, a0 * f), with_alpha(col, a1 * f)),
        );
        b.rect(
            m.r(x0, mid, x1 - x0, GY1 - mid),
            Fill::V(with_alpha(col, a1 * f), with_alpha(col, a2 * f)),
        );
    }
    // The grid: 12 dB rows in the level region, 6 dB rows in the gain lane, decades
    // (and 2, 5) across.
    for db in [0.0f32, -12.0, -24.0, -36.0, -48.0, -60.0] {
        let c = if db == 0.0 { p.grid_hi } else { p.grid };
        b.hline(m.p(GX0, 0.0).x, m.p(GX1, 0.0).x, m.p(0.0, ylev(db)).y, k, c);
    }
    for g in [6.0f32, -6.0, -12.0] {
        b.hline(
            m.p(GX0, 0.0).x,
            m.p(GX1, 0.0).x,
            m.p(0.0, ygain(g)).y,
            k,
            with_alpha(p.grid, 0.8),
        );
    }
    for dec in [
        20.0f32, 50.0, 100.0, 200.0, 500.0, 1_000.0, 2_000.0, 5_000.0, 10_000.0,
    ] {
        let c = if [100.0, 1_000.0, 10_000.0].contains(&dec) {
            p.grid_hi
        } else {
            p.grid
        };
        holes.vline(b, m, fx(dec), k, c, None);
    }
    // The spectrum: the input a faint body and a line, the output a bright line.
    if st.pre.len() == super::POINTS && st.pre.iter().any(|v| *v > -119.0) {
        let mut pts = [Pos2::ZERO; super::POINTS];
        let at = |i: usize, v: f32| m.p(fx(super::point_hz(i)), ylev(v).clamp(LY0, GY1));
        for (i, q) in pts.iter_mut().enumerate() {
            *q = at(i, st.pre[i]);
        }
        b.area(&pts, m.p(0.0, GY1).y, with_alpha(p.spec_fill, 0.16));
        b.polyline(&pts, 1.1 * k, with_alpha(p.spec_in, 0.9));
        for (i, q) in pts.iter_mut().enumerate() {
            *q = at(i, st.post[i]);
        }
        b.polyline(&pts, 1.5 * k, p.spec_out);
    }
    // Each band's range lens: how far it can cut and boost from its own gain.
    for pos in 0..lay.n {
        let bn = lay.order[pos];
        let band = &set.bands[bn];
        let Some((x0, x1)) = span(lay, bn) else {
            continue;
        };
        let (cut, boost) = reach(band);
        if !band.on || (cut <= 0.0 && boost <= 0.0) {
            continue;
        }
        let col = glass_of(p, bn);
        let (top, bot) = (ygain(band.gain_db + boost), ygain(band.gain_db - cut));
        b.rect(
            m.r(x0 + 2.0, top, x1 - x0 - 4.0, bot - top),
            Fill::Solid(with_alpha(col, 0.10)),
        );
        for y in [top, bot] {
            b.segment(m.p(x0 + 2.0, y), m.p(x0 + 8.0, y), 1.2 * k, col, false);
            b.segment(m.p(x1 - 8.0, y), m.p(x1 - 2.0, y), 1.2 * k, col, false);
        }
    }
    // The curtains: what each band takes now hangs from the rail; its hem is the response.
    let mid = &st.face.mid;
    let rail = RAILY;
    for pos in 0..lay.n {
        let bn = lay.order[pos];
        let Some((x0, x1)) = span(lay, bn) else {
            continue;
        };
        let i0 = (((x0 - 1.0 - GX0) / 2.0).ceil().max(0.0)) as usize;
        let i1 = ((((x1 + 1.0 - GX0) / 2.0).floor()) as usize).min(NP - 1);
        if i1 <= i0 || !(i0..=i1).any(|i| mid[i].abs() > 0.3) {
            continue;
        }
        let col = glass_of(p, bn);
        let (mut lo, mut hi) = (rail, rail);
        for v in &mid[i0..=i1] {
            let y = ygain(*v);
            lo = lo.min(y);
            hi = hi.max(y);
        }
        let a = |y: f32| with_alpha(col, 0.30 + 0.32 * (y - lo) / (hi - lo).max(1e-3));
        for i in i0..i1 {
            let (xa, xb) = (point(i).0, point(i + 1).0);
            let (ya, yb) = (ygain(mid[i]), ygain(mid[i + 1]));
            let (ra, rb, ha, hb) = (m.p(xa, rail), m.p(xb, rail), m.p(xa, ya), m.p(xb, yb));
            b.shaded_tri([ra, ha, hb], [a(rail), a(ya), a(yb)]);
            b.shaded_tri([ra, hb, rb], [a(rail), a(yb), a(rail)]);
        }
        // Its pleats: the curtain's folds every 10 points, a lit edge and a shade.
        for i in (i0 + 1..=i1).step_by(5) {
            let (x, y) = (point(i).0, ygain(mid[i]));
            if y > rail + 4.0 {
                b.segment(
                    m.p(x, rail + 2.0),
                    m.p(x, y - 1.5),
                    k,
                    with_alpha(p.white, 0.16),
                    false,
                );
                b.segment(
                    m.p(x + 3.0, rail + 2.0),
                    m.p(x + 3.0, y - 1.5),
                    1.4 * k,
                    with_alpha(p.black, 0.16),
                    false,
                );
            }
        }
    }
    let mut hem = [Pos2::ZERO; NP];
    for (i, q) in hem.iter_mut().enumerate() {
        *q = m.p(point(i).0, ygain(mid[i]));
    }
    if lay.n > 0 {
        if glow > 0.0 {
            // Night: the phosphor blooms on the hem (the light recipe's glow rings).
            b.glow_polyline(
                &hem,
                1.6 * k,
                p.ph_ink,
                with_alpha(p.ph_ink, 0.45 * glow),
                3.4 * k * glow,
            );
        } else {
            b.polyline(&hem, 1.6 * k, p.ph_ink);
        }
    }
    // The deepest of the last two seconds: a dotted hold line in each column.
    for pos in 0..lay.n {
        let bn = lay.order[pos];
        let Some((x0, x1)) = span(lay, bn) else {
            continue;
        };
        if x1 - x0 < 24.0 || !set.bands[bn].on {
            continue;
        }
        let y = ygain(bands.hold[bn]);
        b.dashed(
            &[m.p(x0 + 10.0, y), m.p(x1 - 10.0, y)],
            1.4 * k,
            with_alpha(glass_of(p, bn), 0.9),
            1.5 * k,
            3.0 * k,
        );
    }
    // The side, where it parts from the mid, in the colour of the column it is in.
    if bands.split {
        let side = &st.face.side;
        let parts = |i: usize| (side[i] - mid[i]).abs() > 0.05;
        for i in 0..NP - 1 {
            if !(parts(i) && parts(i + 1)) {
                continue;
            }
            let (xa, xb) = (point(i).0, point(i + 1).0);
            let col = side_band(set, lay, (xa + xb) * 0.5).map_or(p.ph_ink, |bn| glass_of(p, bn));
            let (ya, yb) = (ygain(side[i]), ygain(side[i + 1]));
            let (ra, rb, sa, sb) = (m.p(xa, rail), m.p(xb, rail), m.p(xa, ya), m.p(xb, yb));
            let (c0, c1) = (with_alpha(col, 0.18), with_alpha(col, 0.42));
            b.shaded_tri([ra, sa, sb], [c0, c1, c1]);
            b.shaded_tri([ra, sb, rb], [c0, c1, c0]);
            b.segment(sa, sb, 1.6 * k, col, true);
        }
    }
    // The rail (0 dB).
    b.hline(
        m.p(GX0, 0.0).x,
        m.p(GX1, 0.0).x,
        m.p(0.0, rail).y,
        1.4 * k,
        p.rail,
    );
    let mut x = GX0 + 4.0;
    while x < GX1 {
        b.circle(m.p(x, rail), 1.3 * k, Fill::Solid(p.rail));
        x += 18.0;
    }
    paint_levels(b, m, p, st, set, lay, tel, hot);
    // The separator: the gain lane above, the level region below.
    b.rect(
        m.r(GX0, GL1, GX1 - GX0, LY0 - GL1),
        Fill::Solid(p.glass_edge),
    );
    b.hline(
        m.p(GX0, 0.0).x,
        m.p(GX1, 0.0).x,
        m.p(0.0, LY0 + 0.5).y,
        k,
        with_alpha(p.white, 0.06),
    );
    // The crossovers.
    for pos in 1..lay.n {
        let x = fx(lay.crossovers[pos - 1]);
        let held = hot == Some(Grab::Crossover(lay.order[pos]));
        holes.vline(
            b,
            m,
            x,
            if held { 2.0 * k } else { k },
            with_alpha(p.xover, if held { 1.0 } else { 0.55 }),
            Some((2.0 * k, 3.0 * k)),
        );
    }
    // Each band's own gain: a dot at its gain in its column's middle, the picked one ringed.
    for pos in 0..lay.n {
        let bn = lay.order[pos];
        let band = &set.bands[bn];
        let c = m.p(fx(centre_hz(lay, bn)), ygain(band.gain_db));
        let col = glass_of(p, bn);
        let held = matches!(hot, Some(Grab::Gain(h, ..)) if h == bn);
        if band.on {
            b.circle(c, 5.5 * k, Fill::Solid(col));
            b.circle_stroke(c, 5.5 * k, 1.2 * k, p.glass);
        } else {
            b.circle(c, 5.5 * k, Fill::Solid(p.glass));
            b.circle_stroke(c, 4.8 * k, 1.5 * k, col);
        }
        if sel == Some(bn) || held {
            b.circle_stroke(c, 8.5 * k, 1.5 * k, p.ph_ink);
        }
    }
    // The picked column's frame.
    if let Some((x0, x1)) = sel.and_then(|bn| span(lay, bn)) {
        let col = glass_of(p, sel.unwrap_or(0));
        let r = m.r(x0 + 0.8, GY0 + 0.8, x1 - x0 - 1.6, GY1 - GY0 - 1.6);
        if glow > 0.0 {
            b.rrect_stroke(r, 3.0 * k, 4.0 * k, with_alpha(col, 0.25 * glow));
        }
        b.rrect_stroke(r, 3.0 * k, 1.6 * k, col);
    }
}

/// Per band in the level region (today's rules): its level as a bar at the column's left
/// edge, lit where it is past a threshold that works; the upper threshold a solid line
/// with a notch down at its right end, the lower a dashed one with the notch up; a section
/// that is off (1:1) faint, the lower drawn only when it is on or the band is picked; the
/// free key a bar along the foot with a handle at each end.
#[allow(clippy::too_many_arguments)]
fn paint_levels(
    b: &mut Brush,
    m: &Map,
    p: &MultiplexInk,
    st: &State,
    set: &Settings,
    lay: &Layout,
    tel: &[f32; 64],
    hot: Option<Grab>,
) {
    let k = m.k;
    let glow = bloom(p);
    let rows = key_rows(set, lay);
    for pos in 0..lay.n {
        let bn = lay.order[pos];
        let band = &set.bands[bn];
        let Some((x0, x1)) = span(lay, bn) else {
            continue;
        };
        let col = glass_of(p, bn);
        let (bx0, bx1, btop, bbot) = (x0 + 3.0, x0 + 8.0, LV0 + 4.0, GY1 - 2.0);
        b.rect(
            m.r(bx0, btop, bx1 - bx0, bbot - btop),
            Fill::Solid(with_alpha(p.grid_hi, 0.6)),
        );
        let level = tel[T_LEVEL + bn];
        if level > LEVEL_LO {
            let ly = ylev(level).clamp(btop, bbot);
            b.rect(
                m.r(bx0, ly, bx1 - bx0, bbot - ly),
                Fill::Solid(with_alpha(col, 0.4)),
            );
            if upper_on(band) && level > band.thr_db {
                let ty = ylev(band.thr_db).clamp(btop, bbot);
                b.rect(
                    m.r(bx0 - 1.0, ly, bx1 - bx0 + 2.0, ty - ly),
                    Fill::Solid(col),
                );
            }
            if lower_on(band) && level < band.thr_lo_db {
                let ty = ylev(band.thr_lo_db).clamp(btop, bbot);
                b.rect(
                    m.r(bx0 - 1.0, ty, bx1 - bx0 + 2.0, ly - ty),
                    Fill::Solid(col),
                );
            }
        }
        let show_lo = lower_on(band) || st.selected == Some(bn);
        for (lower, thr, on) in [
            (false, band.thr_db, upper_on(band)),
            (true, band.thr_lo_db, lower_on(band)),
        ] {
            if lower && !show_lo {
                continue;
            }
            let y = ylev(thr);
            if !(LY0..=GY1).contains(&y) {
                continue;
            }
            let c = with_alpha(col, if on { 1.0 } else { 0.4 });
            let held = hot == Some(Grab::Threshold(bn, lower));
            let w = if held { 2.5 } else { 1.6 } * k;
            let (a, z) = (m.p(x0 + 12.0, y), m.p(x1 - 4.0, y));
            if lower {
                b.dashed(&[a, z], w, c, 5.0 * k, 3.0 * k);
            } else {
                if glow > 0.0 && on {
                    b.glow_polyline(&[a, z], w, c, with_alpha(col, 0.35 * glow), 3.4 * k * glow);
                }
                b.segment(a, z, w, c, false);
            }
            let nx = x1 - 11.0;
            let tip = if lower { y - 7.0 } else { y + 7.0 };
            b.polygon(&[m.p(nx - 5.0, y), m.p(nx + 5.0, y), m.p(nx, tip)], c);
        }
        if let Some(ky) = rows[bn] {
            let (kx0, kx1) = (fx(band.key_lo_hz), fx(band.key_hi_hz));
            b.segment(
                m.p(kx0, ky),
                m.p(kx1, ky),
                3.0 * k,
                with_alpha(col, 0.8),
                false,
            );
            for (x, lo) in [(kx0, true), (kx1, false)] {
                let held = hot == Some(Grab::Key(bn, lo));
                let d = if lo { 6.0 } else { -6.0 };
                b.polygon(
                    &[m.p(x, ky - 6.0), m.p(x, ky + 6.0), m.p(x + d, ky)],
                    if held { p.ph_ink } else { col },
                );
            }
        }
    }
}

/// The words in the glass: what the marks are (the legend in the valance), each band's
/// thresholds read at its column's top, the free key's word; an empty glass's invitation.
#[allow(clippy::too_many_arguments)]
fn glass_words(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &MultiplexInk,
    st: &State,
    set: &Settings,
    lay: &Layout,
    bands: &Bands,
) {
    let k = m.k;
    if lay.n == 0 {
        sans(13.0, p.ph_ink, Weight::Regular).put(
            b,
            s,
            m,
            ((GX0 + GX1) * 0.5, LY0 + 40.0),
            GX1 - GX0 - 40.0,
            Align2::CENTER_CENTER,
            Src::Key("mb.empty"),
        );
        return;
    }
    // The legend.
    let c = p.ph_dim;
    let words = sans(11.0, c, Weight::Regular);
    let (mut x, y) = (GX0 + 12.0, GY0 + 18.0);
    let items: &[(u8, Src<'static>)] = &[
        (0, Src::Key("face.multiplex.curtain")),
        (1, Src::Key("face.multiplex.deepest")),
        (2, Src::Key("face.multiplex.range")),
        (3, Src::Key("face.multiplex.own")),
        (4, Src::Key("mb.flag_side")),
    ];
    for (kind, word) in items {
        if *kind == 4 && !bands.split {
            continue;
        }
        match kind {
            0 => {
                b.rrect(
                    m.r(x, y - 10.0, 14.0, 11.0),
                    1.5 * k,
                    Fill::Solid(with_alpha(c, 0.45)),
                );
                x += 19.0;
            }
            1 => {
                b.dashed(
                    &[m.p(x, y - 4.0), m.p(x + 16.0, y - 4.0)],
                    1.6 * k,
                    c,
                    1.5 * k,
                    3.0 * k,
                );
                x += 21.0;
            }
            2 => {
                b.rect(
                    m.r(x, y - 10.0, 14.0, 11.0),
                    Fill::Solid(with_alpha(c, 0.18)),
                );
                for yy in [y - 10.0, y + 1.0] {
                    b.segment(m.p(x, yy), m.p(x + 4.0, yy), 1.2 * k, c, false);
                    b.segment(m.p(x + 10.0, yy), m.p(x + 14.0, yy), 1.2 * k, c, false);
                }
                x += 19.0;
            }
            3 => {
                b.circle(m.p(x + 5.0, y - 4.0), 4.5 * k, Fill::Solid(c));
                x += 15.0;
            }
            _ => {
                let side = (0..lay.n)
                    .map(|q| lay.order[q])
                    .find(|bn| set.bands[*bn].placement != Placement::Stereo)
                    .map_or(c, |bn| glass_of(p, bn));
                b.rrect(
                    m.r(x, y - 9.0, 14.0, 9.0),
                    1.5 * k,
                    Fill::Solid(with_alpha(side, 0.4)),
                );
                b.segment(
                    m.p(x, y - 9.0),
                    m.p(x + 14.0, y - 9.0),
                    1.6 * k,
                    side,
                    false,
                );
                x += 19.0;
            }
        }
        let w = text_w(b, s, m, &words, *word);
        words.put(b, s, m, (x, y), w + 4.0, Align2::LEFT_CENTER, *word);
        x += w + 14.0;
    }
    // The thresholds' readings at each column's top: a swatch of its line, then
    // threshold · ratio; the free key's word before its bar.
    let rows = key_rows(set, lay);
    for pos in 0..lay.n {
        let bn = lay.order[pos];
        let band = &set.bands[bn];
        let Some((x0, x1)) = span(lay, bn) else {
            continue;
        };
        let col = glass_of(p, bn);
        let show_lo = lower_on(band) || st.selected == Some(bn);
        let mut row = 0.0;
        for (lower, thr, ratio, on) in [
            (false, band.thr_db, band.ratio, upper_on(band)),
            (true, band.thr_lo_db, band.ratio_lo, lower_on(band)),
        ] {
            if lower && !show_lo {
                continue;
            }
            let ry = LV0 + 14.0 + row * 13.0;
            row += 1.0;
            let ink = if on { col } else { p.ph_dim };
            let w = sans(11.0, ink, Weight::Regular);
            with_fmt(
                format_args!("{} \u{b7} {}", Whole(thr), Ratio(ratio)),
                |t| {
                    let tw = text_w(b, s, m, &w, Src::Str(t));
                    if x0 + 26.0 + tw > x1 - 4.0 {
                        return;
                    }
                    let lc = with_alpha(col, if on { 1.0 } else { 0.4 });
                    let (a, z) = (m.p(x0 + 12.0, ry - 4.0), m.p(x0 + 22.0, ry - 4.0));
                    if lower {
                        b.dashed(&[a, z], 1.6 * k, lc, 3.0 * k, 2.0 * k);
                    } else {
                        b.segment(a, z, 1.6 * k, lc, false);
                    }
                    w.put(
                        b,
                        s,
                        m,
                        (x0 + 26.0, ry),
                        tw + 4.0,
                        Align2::LEFT_CENTER,
                        Src::Str(t),
                    );
                },
            );
        }
        if let Some(ky) = rows[bn] {
            let kx0 = fx(band.key_lo_hz);
            sans(11.0, col, Weight::SemiBold).put(
                b,
                s,
                m,
                (kx0 - 6.0, ky + 4.0),
                60.0,
                Align2::RIGHT_CENTER,
                Src::Key("mb.flag_key"),
            );
        }
    }
}

/// Around the glass: the level scale (left) and the gain scale (right), the bands' numbers
/// and gains now over their columns, the crossovers' handles with their frequencies, and
/// the frequencies under the glass.
#[allow(clippy::too_many_arguments)]
fn frame_words(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &MultiplexInk,
    st: &mut State,
    set: &Settings,
    lay: &Layout,
    tel: &[f32; 64],
    hot: Option<Grab>,
) {
    let k = m.k;
    for db in [0.0f32, -12.0, -24.0, -36.0, -48.0, -60.0] {
        let ink = if db == 0.0 { p.label } else { p.dim };
        with_fmt(format_args!("{}", Whole(db)), |t| {
            mono(11.0, ink).put(
                b,
                s,
                m,
                (GX0 - 6.0, ylev(db) + 4.0),
                40.0,
                Align2::RIGHT_CENTER,
                Src::Str(t),
            )
        });
    }
    sans(11.0, p.dim, Weight::Regular).put(
        b,
        s,
        m,
        (GX0 - 6.0, ylev(0.0) - 10.0),
        48.0,
        Align2::RIGHT_CENTER,
        Src::Key("mb.axis_level"),
    );
    for g in [6.0f32, 0.0, -6.0, -12.0] {
        b.hline(
            m.p(GX1 - 5.0, 0.0).x,
            m.p(GX1, 0.0).x,
            m.p(0.0, ygain(g)).y,
            k,
            p.ph_dim,
        );
        let ink = if g == 0.0 { p.label } else { p.dim };
        let text = match g as i32 {
            6 => "+6",
            0 => "0",
            -6 => "\u{2212}6",
            _ => "\u{2212}12",
        };
        mono(11.0, ink).put(
            b,
            s,
            m,
            (GX1 + 30.0, ygain(g) + 4.0),
            28.0,
            Align2::RIGHT_CENTER,
            Src::Str(text),
        );
    }
    sans(11.0, p.dim, Weight::Regular).put(
        b,
        s,
        m,
        (GX1 + 30.0, GY0 - 9.0),
        28.0,
        Align2::RIGHT_CENTER,
        Src::Str("dB"),
    );
    // The bands' numbers and their dynamics now (today's lanes' reading), their states.
    for pos in 0..lay.n {
        let bn = lay.order[pos];
        let band = &set.bands[bn];
        let Some((x0, x1)) = span(lay, bn) else {
            continue;
        };
        let col = deck_of(p, bn);
        let picked = st.selected == Some(bn);
        let g = tel[T_GAIN + bn];
        let vw_words = mono_bold(12.0, col);
        let fw_words = sans(11.0, col, Weight::SemiBold);
        let (vw, fw) = with_fmt(format_args!("{}", Plus(g)), |t| {
            let vw = text_w(b, s, m, &vw_words, Src::Str(t));
            let fw = if Flags(band).any() {
                with_fmt(format_args!("{}", Flags(band)), |f| {
                    text_w(b, s, m, &fw_words, Src::Str(f)) + 14.0
                })
            } else {
                0.0
            };
            (vw, fw)
        });
        let cx = (x0 + x1) * 0.5;
        let room = x1 - x0 + 2.0;
        let with_value = 26.0 + vw <= room;
        let with_flag = fw > 0.0 && 26.0 + vw + 6.0 + fw <= room;
        let tot =
            20.0 + if with_value { 6.0 + vw } else { 0.0 } + if with_flag { 6.0 + fw } else { 0.0 };
        let xl = (cx - tot * 0.5).clamp(x0 + 2.0, (x1 - 2.0 - tot).max(x0 + 2.0));
        let c = m.p(xl + 9.0, GY0 - 13.0);
        st.face.hits.badges[bn] = m.r(xl, GY0 - 23.0, tot.max(20.0), 20.0);
        // On the light deck (Paper) the disc is the deck's well and the lit one's number
        // white: the board's dark disc held its number at 2.8:1 there.
        let disc = if p.light { p.well } else { p.glass };
        let lit_ink = if p.light { p.white } else { p.glass };
        b.circle(c, 9.0 * k, Fill::Solid(if picked { col } else { disc }));
        b.circle_stroke(c, 9.0 * k, 1.6 * k, col);
        with_fmt(format_args!("{}", bn + 1), |t| {
            sans(11.5, if picked { lit_ink } else { col }, Weight::SemiBold).put(
                b,
                s,
                m,
                (xl + 9.0, GY0 - 13.0 + 4.2),
                18.0,
                Align2::CENTER_CENTER,
                Src::Str(t),
            )
        });
        if with_value {
            with_fmt(format_args!("{}", Plus(g)), |t| {
                vw_words.put(
                    b,
                    s,
                    m,
                    (xl + 26.0, GY0 - 9.0),
                    vw + 4.0,
                    Align2::LEFT_CENTER,
                    Src::Str(t),
                )
            });
        }
        if with_flag {
            let fx0 = xl + 26.0 + vw + 6.0;
            b.rrect_stroke(m.r(fx0, GY0 - 21.0, fw, 16.0), 8.0 * k, k, col);
            with_fmt(format_args!("{}", Flags(band)), |t| {
                fw_words.put(
                    b,
                    s,
                    m,
                    (fx0 + fw * 0.5, GY0 - 9.0),
                    fw,
                    Align2::CENTER_CENTER,
                    Src::Str(t),
                )
            });
        }
    }
    // The crossovers: a diamond on the glass's edge, the frequency in a well under it.
    let mut taken = [(0.0f32, 0.0f32); MB_BANDS];
    let mut nt = 0;
    for pos in 1..lay.n {
        let bn = lay.order[pos];
        let hz = lay.crossovers[pos - 1];
        let x = fx(hz);
        let held = hot == Some(Grab::Crossover(bn));
        let words = mono_bold(11.5, p.ink);
        let zero = text_w(b, s, m, &words, Src::Str("0"));
        let w = with_fmt(format_args!("{}", Hz(hz)), |t| {
            t.split(' ')
                .map(|wd| text_w(b, s, m, &words, Src::Str(wd)))
                .sum::<f32>()
                + zero
        }) + 14.0;
        b.polygon(
            &[
                m.p(x, GY1 - 6.0),
                m.p(x + 6.0, GY1),
                m.p(x, GY1 + 6.0),
                m.p(x - 6.0, GY1),
            ],
            if held { p.ph_ink } else { p.diamond },
        );
        let wr = m.r(x - w * 0.5, GY1 + 8.0, w, 18.0);
        super::curtains::well(b, m, p, wr);
        if held {
            b.rrect_stroke(wr, 3.0 * k, k, p.ph_ink);
        }
        with_fmt(format_args!("{}", Hz(hz)), |t| {
            mono_words(
                b,
                s,
                m,
                (x, GY1 + 21.0),
                egui::Align::Center,
                t,
                11.5,
                p.ink,
                true,
            );
        });
        st.face.hits.xovers[bn] = wr;
        if nt < MB_BANDS {
            taken[nt] = (x - w * 0.5 - 6.0, x + w * 0.5 + 6.0);
            nt += 1;
        }
    }
    let axis = mono(11.0, p.dim);
    for (hz, lab) in [
        (50.0f32, "50"),
        (100.0, "100"),
        (200.0, "200"),
        (500.0, "500"),
        (1_000.0, "1k"),
        (2_000.0, "2k"),
        (5_000.0, "5k"),
        (10_000.0, "10k"),
        (20_000.0, "20k"),
    ] {
        let x = fx(hz);
        let lw = text_w(b, s, m, &axis, Src::Str(lab));
        let (xa, xb, align, at) = if hz >= 20_000.0 {
            (x - lw, x, Align2::RIGHT_CENTER, x)
        } else {
            (x - lw * 0.5, x + lw * 0.5, Align2::CENTER_CENTER, x)
        };
        if taken[..nt].iter().any(|(a, z)| *a < xb && xa < *z) {
            continue;
        }
        axis.put(b, s, m, (at, GY1 + 21.0), lw + 4.0, align, Src::Str(lab));
    }
    sans(11.0, p.dim, Weight::Regular).put(
        b,
        s,
        m,
        (GX0, GY1 + 21.0),
        24.0,
        Align2::LEFT_CENTER,
        Src::Str("Hz"),
    );
}

/// The glass: drawn, its words, and every gesture of the display of before — a threshold,
/// a gain dot, a crossover, a key's end dragged (one undo step each); a click picks the
/// band under it, a double-click splits it, a right-click opens its menu; `[` `]` step
/// through the bands, Delete removes one, up and down move its threshold. Returns what the
/// pointer is on, for the head's reading.
#[allow(clippy::too_many_arguments)]
pub(super) fn glass(
    host: &mut dyn super::super::host::FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &MultiplexInk,
    set: &Settings,
    lay: &Layout,
    tel: &[f32; 64],
    sr: f32,
) -> Option<Hover> {
    let k = m.k;
    let g = m.r(GX0, GY0, GX1 - GX0, GY1 - GY0);
    st.face.hits.glass = g;
    let zone = m.r(GX0, GY0, GX1 - GX0, GY1 - GY0 + 28.0);
    let resp = ui.interact(zone, ui.id().with("mb-face-glass"), Sense::click_and_drag());
    let o = m.p(0.0, 0.0);
    let board = |q: Pos2| pos2((q.x - o.x) / k, (q.y - o.y) / k);
    let pointer = if resp.drag_started() {
        ui.input(|i| i.pointer.press_origin()).or(resp.hover_pos())
    } else {
        resp.hover_pos()
    };
    let bq = pointer.map(board);
    let bands = bands(st, set, lay, tel);
    curves(st, set, &bands, sr);
    let hot = st
        .face
        .grab
        .or_else(|| bq.and_then(|q| hit(st, set, lay, q)));
    for bn in 0..MB_BANDS {
        st.face.now.gains[bn] = tel[T_GAIN + bn];
        st.face.now.levels[bn] = tel[T_LEVEL + bn];
        st.face.now.holds[bn] = bands.hold[bn];
    }
    for slot in st.face.hits.dots.iter_mut() {
        *slot = Rect::NOTHING;
    }
    for pos in 0..lay.n {
        let bn = lay.order[pos];
        let c = m.p(fx(centre_hz(lay, bn)), ygain(set.bands[bn].gain_db));
        st.face.hits.dots[bn] = Rect::from_center_size(c, egui::Vec2::splat(11.0 * k));
    }
    st.face.hits.badges = [Rect::NOTHING; MB_BANDS];
    st.face.hits.xovers = [Rect::NOTHING; MB_BANDS];
    with_brush(&ui.painter_at(g.expand(2.0 * k)), |b| {
        let holes = holes(b, s, m, st, set, lay, &bands);
        paint(b, m, p, st, set, lay, tel, &bands, hot, &holes);
        glass_words(b, s, m, p, st, set, lay, &bands);
    });
    with_brush(ui.painter(), |b| {
        frame_words(b, s, m, p, st, set, lay, tel, hot);
    });
    // The bands' numbers over the columns pick the band.
    for pos in 0..lay.n {
        let bn = lay.order[pos];
        let r = st.face.hits.badges[bn];
        if r.is_positive() {
            let br = ui.interact(r, ui.id().with(("mb-face-badge", bn)), Sense::click());
            if br.clicked() {
                st.selected = Some(bn);
            }
            if br.hovered() {
                hint::set_text(
                    ui.ctx(),
                    st.words.band.get(bn).map_or("", String::as_str),
                    frame::tr("mb.display_tip"),
                    Caps::NONE,
                );
            }
        }
    }
    if lay.n == 0 {
        quick(host, st, ui, s, m, p);
    }
    gestures(host, st, ui, m, &resp, set, lay, hot, &board);
    bq.filter(|q| q.x >= GX0 && q.x <= GX1 && q.y >= GY0 && q.y <= GY1)
        .map(|q| Hover {
            hz: hz_at(q.x),
            db: if q.y >= LY0 {
                lev_at(q.y)
            } else {
                gain_at(q.y)
            },
            level: q.y >= LY0,
        })
}

/// The empty glass's quick starts: 2, 3 or 4 bands spread musically.
fn quick(
    host: &mut dyn super::super::host::FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &MultiplexInk,
) {
    let k = m.k;
    let mut chosen = None;
    for (i, n) in [2usize, 3, 4].into_iter().enumerate() {
        let x = (GX0 + GX1) * 0.5 - 156.0 + 108.0 * i as f32;
        let r = m.r(x, LY0 + 62.0, 96.0, 26.0);
        st.face.hits.quick[i] = r;
        let resp = ui.interact(r, ui.id().with(("mb-face-quick", n)), Sense::click());
        let label = st.words.quick.get(i).map_or("", String::as_str);
        with_brush(ui.painter(), |b| {
            let lift = if resp.hovered() { 0.16 } else { 0.08 };
            b.rrect(
                r,
                4.0 * k,
                Fill::V(mix(p.glass_hi, p.white, lift), p.glass_hi),
            );
            b.rrect_stroke(r, 4.0 * k, 0.8 * k, p.glass_edge);
            sans(11.5, p.ph_ink, Weight::SemiBold).put(
                b,
                s,
                m,
                (x + 48.0, LY0 + 62.0 + 17.0),
                88.0,
                Align2::CENTER_CENTER,
                Src::Str(label),
            );
        });
        if resp.hovered() {
            hint::set_text(ui.ctx(), label, frame::tr("mb.quick_tip"), Caps::NONE);
        }
        if resp.clicked() {
            chosen = Some(n);
        }
    }
    if let Some(n) = chosen {
        quick_bands(host, st, n);
    }
}

/// Every drag, click and key on the glass.
#[allow(clippy::too_many_arguments)]
fn gestures(
    host: &mut dyn super::super::host::FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    m: &Map,
    resp: &egui::Response,
    set: &Settings,
    lay: &Layout,
    hot: Option<Grab>,
    board: &dyn Fn(Pos2) -> Pos2,
) {
    let fine = ui.input(|i| i.modifiers.shift);
    match hot {
        Some(Grab::Crossover(_) | Grab::Key(..)) => {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal)
        }
        Some(Grab::Threshold(..) | Grab::Gain(..)) => {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical)
        }
        None => {}
    }
    if resp.drag_started() {
        st.face.grab = hot;
        if let Some(Grab::Threshold(b, _) | Grab::Gain(b, ..) | Grab::Key(b, _)) = hot {
            st.selected = Some(b);
        }
    }
    if let (Some(d), Some(q)) = (st.face.grab, resp.interact_pointer_pos()) {
        let q = board(q);
        if resp.dragged() {
            match d {
                Grab::Crossover(band) => {
                    // Between its neighbours, a third of an octave from each.
                    let pos = lay.position(band).unwrap_or(0);
                    let lo = if pos >= 2 {
                        lay.crossovers[pos - 2]
                    } else {
                        LO_HZ
                    } * 2f32.powf(MIN_OCT);
                    let hi = if pos + 1 < lay.n {
                        lay.crossovers[pos]
                    } else {
                        HI_HZ * 2f32.powf(MIN_OCT)
                    } / 2f32.powf(MIN_OCT);
                    let hz = hz_at(q.x).clamp(lo.min(hi), hi.max(lo));
                    let k = key(band, "from");
                    host.set(k, hz, Some(k));
                }
                Grab::Threshold(band, lower) => {
                    let b = &set.bands[band];
                    let db = lev_at(q.y);
                    if lower {
                        let k = key(band, "thr_lo");
                        host.set(k, db.clamp(-90.0, b.thr_db), Some(k));
                    } else {
                        let k = key(band, "thr");
                        host.set(k, db.clamp(b.thr_lo_db.max(-80.0), 0.0), Some(k));
                    }
                }
                Grab::Gain(band, origin_db, origin_y) => {
                    let scale = if fine { 0.2 } else { 1.0 };
                    let v = (origin_db - (q.y - origin_y) * scale / GPX).clamp(-24.0, 24.0);
                    let k = key(band, "gain");
                    host.set(k, v, Some(k));
                }
                Grab::Key(band, lo) => {
                    // A sixth of an octave apart at least.
                    let b = &set.bands[band];
                    let hz = hz_at(q.x);
                    let (k, v) = if lo {
                        (
                            key(band, "key_lo"),
                            hz.clamp(LO_HZ, b.key_hi_hz / 2f32.powf(1.0 / 6.0)),
                        )
                    } else {
                        (
                            key(band, "key_hi"),
                            hz.clamp(b.key_lo_hz * 2f32.powf(1.0 / 6.0), HI_HZ),
                        )
                    };
                    host.set(k, v, Some(k));
                }
            }
        }
    }
    if resp.drag_stopped() {
        st.face.grab = None;
        host.end_gesture();
    }
    let pointer = resp.interact_pointer_pos().or(resp.hover_pos()).map(board);
    let in_glass = |q: &Pos2| q.x >= GX0 && q.x <= GX1 && q.y >= GY0 && q.y <= GY1;
    if resp.clicked() {
        if let Some(b) = pointer.filter(in_glass).and_then(|q| band_at(lay, q.x)) {
            st.selected = Some(b);
        }
    }
    if resp.double_clicked() && hot.is_none() {
        if let Some(q) = pointer.filter(in_glass) {
            if split_at(host, st, hz_at(q.x)).is_none() {
                host.status(t("mb.no_room"));
            }
        }
    }
    if resp.hovered() {
        let (prev, next, del, up, down) = ui.input(|i| {
            (
                i.key_pressed(egui::Key::OpenBracket),
                i.key_pressed(egui::Key::CloseBracket),
                i.key_pressed(egui::Key::Delete),
                i.key_pressed(egui::Key::ArrowUp),
                i.key_pressed(egui::Key::ArrowDown),
            )
        });
        let sel = st.selected.and_then(|b| lay.position(b));
        if (prev || next) && lay.n > 0 {
            let p = match sel {
                Some(p) if next => (p + 1).min(lay.n - 1),
                Some(p) => p.saturating_sub(1),
                None => 0,
            };
            st.selected = Some(lay.order[p]);
        }
        if let Some(b) = st.selected.filter(|b| set.bands[*b].used) {
            if del {
                remove_band(host, st, b);
            } else if up || down {
                let step = if fine { 0.1 } else { 1.0 } * if up { 1.0 } else { -1.0 };
                let v = (set.bands[b].thr_db + step).clamp(-80.0, 0.0);
                host.set(key(b, "thr"), v, None);
            }
        }
        let name = pointer
            .and_then(|q| band_at(lay, q.x))
            .and_then(|b| st.words.band.get(b))
            .map_or(frame::tr("mb.display"), String::as_str);
        hint::set_text(
            ui.ctx(),
            name,
            frame::tr("mb.display_tip"),
            Caps {
                menu: true,
                ..Caps::NONE
            },
        );
    }
    if resp.secondary_clicked() {
        let band = pointer
            .and_then(|q| band_at(lay, q.x))
            .or(st.selected)
            .filter(|b| set.bands[*b].used);
        if let Some(band) = band {
            let hz = pointer.filter(in_glass).map(|q| hz_at(q.x));
            st.menu = Some(Menu {
                band,
                at: resp
                    .interact_pointer_pos()
                    .or(resp.hover_pos())
                    .unwrap_or(resp.rect.center()),
                hz,
                split: hz.map_or_else(String::new, |h| {
                    tf("mb.split_here", &[("hz", &Hz(h).to_string())])
                }),
            });
        }
    }
    let _ = m;
}

/// The band's transfer in its card (in against out, −72 … 0 dB, its static curve): drag
/// the filled point for the threshold, the ring for the lower one, the curve beyond either
/// for its ratio.
#[allow(clippy::too_many_arguments)]
pub(super) fn transfer(
    host: &mut dyn super::super::host::FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &MultiplexInk,
    bn: usize,
    band: &BandSettings,
    tel: &[f32; 64],
) {
    const X: f32 = 216.0;
    const Y: f32 = 409.0;
    const SIZE: f32 = 164.0;
    const LO: f32 = -72.0;
    let k = m.k;
    let rect = m.r(X, Y, SIZE, SIZE);
    st.face.hits.transfer = rect;
    let resp = ui.interact(
        rect,
        ui.id().with(("mb-face-transfer", bn)),
        Sense::click_and_drag(),
    );
    let bx = |d: f32| X + (d - LO) / -LO * SIZE;
    let by = |d: f32| Y + SIZE - (d.max(LO) - LO) / -LO * SIZE;
    let at = |i: f32, o: f32| m.p(bx(i), by(o));
    let col = glass_of(p, bn);
    let hi_pt = at(band.thr_db, transfer_db(band.thr_db, band));
    let lo_pt = at(band.thr_lo_db, transfer_db(band.thr_lo_db, band));
    with_brush(&ui.painter_at(rect.expand(2.0 * k)), |b| {
        b.rrect(
            m.r(X - 1.5, Y - 1.5, SIZE + 3.0, SIZE + 3.0),
            5.0 * k,
            Fill::Solid(p.glass_edge),
        );
        b.rrect(rect, 4.0 * k, Fill::V(p.glass_hi, p.glass));
        for db in [-60.0f32, -48.0, -36.0, -24.0, -12.0] {
            b.vline(m.p(bx(db), 0.0).x, rect.top(), rect.bottom(), k, p.grid);
            b.hline(rect.left(), rect.right(), m.p(0.0, by(db)).y, k, p.grid);
        }
        b.dashed(&[at(LO, LO), at(0.0, 0.0)], k, p.grid_hi, 3.0 * k, 3.0 * k);
        let mut pts = [Pos2::ZERO; 145];
        for (i, q) in pts.iter_mut().enumerate() {
            let d = LO + i as f32 * 0.5;
            *q = at(d, transfer_db(d, band));
        }
        b.polyline(&pts, 2.2 * k, col);
        let held = |g: TGrab| st.face.tgrab == Some(g);
        b.circle(hi_pt, 5.0 * k, Fill::Solid(col));
        if held(TGrab::Upper) {
            b.circle_stroke(hi_pt, 7.5 * k, 1.2 * k, p.ph_ink);
        }
        b.circle(lo_pt, 4.6 * k, Fill::Solid(p.glass));
        b.circle_stroke(lo_pt, 4.6 * k, 1.6 * k, col);
        if held(TGrab::Lower) {
            b.circle_stroke(lo_pt, 7.5 * k, 1.2 * k, p.ph_ink);
        }
        let level = tel[T_LEVEL + bn];
        if level > LO {
            b.circle(
                at(level, level + curve_gain_db(level, band)),
                3.6 * k,
                Fill::Solid(p.white),
            );
        }
        caps(11.0, p.ph_dim, 0.10).put(
            b,
            s,
            m,
            (X + 9.0, Y + 17.0),
            SIZE - 18.0,
            Align2::LEFT_CENTER,
            Src::Key("mb.card.transfer"),
        );
        with_fmt(
            format_args!("{} \u{b7} {}", Ratio(band.ratio), Ratio(band.ratio_lo)),
            |t| {
                mono_words(
                    b,
                    s,
                    m,
                    (X + 9.0, Y + 32.0),
                    egui::Align::Min,
                    t,
                    11.0,
                    p.ph_ink,
                    false,
                );
            },
        );
        sans(11.0, p.ph_dim, Weight::Regular).put(
            b,
            s,
            m,
            (X + SIZE - 8.0, Y + SIZE - 9.0),
            SIZE - 16.0,
            Align2::RIGHT_CENTER,
            Src::Key("face.multiplex.in"),
        );
    });
    let o = m.p(0.0, 0.0);
    let din = |q: Pos2| LO + ((q.x - o.x) / k - X) / SIZE * -LO;
    let dout = |q: Pos2| LO + (Y + SIZE - (q.y - o.y) / k) / SIZE * -LO;
    if resp.drag_started() {
        if let Some(q) = ui
            .input(|i| i.pointer.press_origin())
            .or(resp.interact_pointer_pos())
        {
            st.face.tgrab = if q.distance(hi_pt) < 9.0 * k {
                Some(TGrab::Upper)
            } else if q.distance(lo_pt) < 9.0 * k {
                Some(TGrab::Lower)
            } else if din(q) > band.thr_db {
                Some(TGrab::UpperRatio)
            } else if din(q) < band.thr_lo_db {
                Some(TGrab::LowerRatio)
            } else {
                None
            };
        }
    }
    if let (true, Some(q), Some(g)) = (resp.dragged(), resp.interact_pointer_pos(), st.face.tgrab) {
        match g {
            TGrab::Upper => {
                let kk = key(bn, "thr");
                host.set(kk, din(q).clamp(band.thr_lo_db.max(-80.0), 0.0), Some(kk));
            }
            TGrab::Lower => {
                let kk = key(bn, "thr_lo");
                host.set(kk, din(q).clamp(-90.0, band.thr_db), Some(kk));
            }
            TGrab::UpperRatio => {
                // The pointer is a point the curve should pass through above the threshold.
                let over_in = (din(q) - band.thr_db).max(0.5);
                let over_out = dout(q) - band.thr_db;
                let r = if over_out <= 0.01 {
                    100.0
                } else {
                    (over_in / over_out).clamp(0.1, 100.0)
                };
                let kk = key(bn, "ratio");
                host.set(kk, r, Some(kk));
            }
            TGrab::LowerRatio => {
                let under_in = (band.thr_lo_db - din(q)).max(0.5);
                let under_out = band.thr_lo_db - dout(q);
                let r = if under_out <= 0.01 {
                    100.0
                } else {
                    (under_in / under_out).clamp(0.1, 100.0)
                };
                let kk = key(bn, "ratio_lo");
                host.set(kk, r, Some(kk));
            }
        }
    }
    if resp.drag_stopped() {
        st.face.tgrab = None;
        host.end_gesture();
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("mb.card.transfer"),
            frame::tr("mb.transfer_tip"),
            Caps::NONE,
        );
    }
}
