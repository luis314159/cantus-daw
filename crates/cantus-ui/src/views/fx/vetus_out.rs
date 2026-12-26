//! The deck's right window (round 51; `spectrum` in `tools/design/r51faces7/vetus.py`):
//! **what comes out** — the unit's output over its input, with the three limits an old
//! medium sets drawn as the engine runs them (`VetusSettings::aged`) and dragged there
//! (`spectrum::edit`): the medium's band on its own scale, the converter's Nyquist with what
//! folds back past it hatched, the quantiser's floor. Their names stand in the legend, or
//! on the curves when the user keeps them there (Settings ▸ Appearance).

use super::super::board::Map;
use super::super::{canvas, controls, frame, modfx};
use super::paint::{self, mono, sans, text_w};
use super::spectrum::{self, bin_hz, floor_db, tone_db, View};
use crate::kit::color::with_alpha;
use crate::kit::skin::boards::VetusInk;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use cantus_dsp::vetus::digital::RateFilter;
use cantus_dsp::vetus::VetusSettings;
use egui::{pos2, Align2, Color32, Pos2, Rect};
use std::fmt::Write as _;

/// The window (board).
pub const GLASS: (f32, f32, f32, f32) = (678.0, 80.0, 420.0, 378.0);
/// The plot in it: left, top, right, bottom (board).
const PLOT: (f32, f32, f32, f32) = (722.0, 149.0, 1086.0, 434.0);
/// The levels' scale, dBFS.
const TOP: f32 = 0.0;
const BOT: f32 = -96.0;
/// The Nyquist's words over the plot (their baseline), a line clear of the legend's.
const NYQUIST_Y: f32 = 139.0;

/// The plot's map, as the drags and the painter read it.
pub fn map(m: &Map) -> spectrum::Map {
    spectrum::Map {
        plot: Rect::from_min_max(m.p(PLOT.0, PLOT.1), m.p(PLOT.2, PLOT.3)),
        top: TOP,
        bot: BOT,
        band: Some(m.k),
    }
}

/// The bits after Character, as the engine runs them: `6.6 bits`, `8 bits`.
pub fn bits_words(bits: f32, out: &mut String) {
    let r = (bits * 10.0).round() / 10.0;
    let _ = if (r - r.round()).abs() < 0.05 {
        write!(out, "{r:.0} ")
    } else {
        write!(out, "{r:.1} ")
    };
    out.push_str(frame::tr(if r == 1.0 { "vetus.bit" } else { "vetus.bits" }));
}

/// The medium's band after Character: `Tape 105 Hz – 6.5 kHz · aged by Character`.
fn band_words(set: &VetusSettings, e: &VetusSettings, out: &mut String) {
    out.push_str(frame::tr(super::MEDIUM_KEYS[e.medium as usize]));
    out.push(' ');
    controls::write_readout(e.lo, "Hz", out);
    out.push_str(" \u{2013} ");
    controls::write_readout(e.hi, "Hz", out);
    if e.lo != set.lo || e.hi != set.hi {
        let _ = write!(out, " \u{b7} {}", frame::tr("vetus.spec.aged"));
    }
}

/// The window whole: its scales, the spectra, the limits and their names.
#[allow(clippy::too_many_arguments)]
pub fn show(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &VetusInk,
    v: &View,
    set: &VetusSettings,
    sr: f32,
    buf: &mut String,
) {
    let k = m.k;
    let map = map(m);
    let plot = map.plot;
    let e = set.aged();
    let on_curves = crate::views::owner_look::tags_on_curves();
    let floor = floor_db(e.bits);
    let floor_on = e.bits_on && floor > BOT;
    let floor_y = map.y(floor);
    grid(
        b,
        s,
        m,
        p,
        &map,
        (floor_on && !on_curves).then_some(floor_y),
    );
    // Past the Nyquist: hatched where it folds back, dimmed where it is filtered.
    let nyquist = map.x(0.5 * e.rate_hz.min(sr));
    if e.rate_on && nyquist < plot.right() - 1.0 {
        let past = Rect::from_min_max(pos2(nyquist, plot.top()), plot.max);
        if e.rate_filter == RateFilter::None {
            canvas::hatch(b, past, 7.0 * k, 0.7 * k, with_alpha(p.red, 0.26));
        } else {
            b.rect(past, Fill::Solid(with_alpha(p.glass, 0.55)));
        }
    }
    let line = |bins: &[f32]| -> Vec<Pos2> {
        bins.iter()
            .enumerate()
            .map(|(i, db)| pos2(map.x(bin_hz(i)), map.y(*db)))
            .collect()
    };
    if v.spec_out.iter().any(|d| *d > BOT + 1.0) {
        let input = line(&v.spec_in);
        b.polyline(&input, 0.8 * k, with_alpha(p.g_ink, 0.34));
        let output = line(&v.spec_out);
        b.area(&output, plot.bottom(), with_alpha(p.red, 0.24));
        paint::lit(b, m, p, &output, 1.3, p.red);
    }
    if e.tone_on {
        band(b, m, p, &map, &e, sr);
    }
    if floor_on {
        canvas::dashed(
            b,
            pos2(plot.left(), floor_y),
            pos2(plot.right(), floor_y),
            1.3 * k,
            p.red,
            5.0 * k,
            4.0 * k,
        );
    }
    if e.rate_on {
        b.vline(nyquist, plot.top(), plot.bottom(), 1.4 * k, p.red);
        b.dot(pos2(nyquist, plot.top()), 3.4 * k, p.red);
        nyquist_name(b, s, m, p, nyquist, set, buf);
    }
    if on_curves {
        on_the_curves(b, s, m, p, &map, set, &e, buf);
    } else {
        legend(b, s, m, p, set, &e, buf);
        if floor_on {
            buf.clear();
            modfx::signed_1(floor, buf);
            let y = board_y(m, floor_y) - 5.0;
            let words = mono(11.0, p.note);
            let at = (PLOT.0 - 5.0, y);
            words.put(b, s, m, at, 44.0, Align2::RIGHT_CENTER, Src::Str(buf));
        }
    }
}

/// A screen height on the board.
fn board_y(m: &Map, y: f32) -> f32 {
    PLOT.1 + (y - m.p(0.0, PLOT.1).y) / m.k
}

/// The grid with its figures: the levels every 24 dB (the one the floor's own figure would
/// cover left out), the decades.
fn grid(b: &mut Brush, s: &Style, m: &Map, p: &VetusInk, map: &spectrum::Map, floor: Option<f32>) {
    let k = m.k;
    let plot = map.plot;
    for hz in [50.0f32, 200.0, 500.0, 2_000.0, 5_000.0] {
        b.vline(map.x(hz), plot.top(), plot.bottom(), 0.7 * k, p.grid);
    }
    for (hz, word) in [(100.0f32, "100"), (1_000.0, "1k"), (10_000.0, "10k")] {
        let x = map.x(hz);
        b.vline(x, plot.top(), plot.bottom(), 0.9 * k, p.grid_hi);
        let at = (PLOT.0 + (x - plot.left()) / k, PLOT.3 + 15.0);
        let words = mono(11.0, p.g_dim);
        words.put(b, s, m, at, 40.0, Align2::CENTER_CENTER, Src::Str(word));
    }
    for (db, word) in [
        (0.0f32, "0"),
        (-24.0, "\u{2212}24"),
        (-48.0, "\u{2212}48"),
        (-72.0, "\u{2212}72"),
        (-96.0, "\u{2212}96"),
    ] {
        let y = map.y(db);
        b.hline(plot.left(), plot.right(), y, 0.7 * k, p.grid);
        // The floor's figure stands 5 over its line; the scale's, 4 under theirs.
        if floor.is_some_and(|f| ((y - f) / k + 9.0).abs() < 14.0) {
            continue;
        }
        let at = (PLOT.0 - 5.0, board_y(m, y) + 4.0);
        let words = mono(11.0, p.g_dim);
        words.put(b, s, m, at, 40.0, Align2::RIGHT_CENTER, Src::Str(word));
    }
}

/// The medium's response on its own scale, a ring at each of its edges.
fn band(b: &mut Brush, m: &Map, p: &VetusInk, map: &spectrum::Map, e: &VetusSettings, sr: f32) {
    let k = m.k;
    let at = |hz: f32| pos2(map.x(hz), map.yr(tone_db(e, hz, sr)));
    let foot = map.plot.bottom();
    let pts: Vec<Pos2> = (0..=220)
        .map(|j| at(map.hz(map.plot.left() + map.plot.width() * j as f32 / 220.0)))
        // Where it has left the plot there is nothing of it to draw.
        .filter(|q| q.y < foot - 0.5)
        .collect();
    b.polyline(&pts, 1.5 * k, with_alpha(p.cream, 0.95));
    for hz in [e.lo, e.hi] {
        let c = at(hz);
        b.circle_stroke(c, 5.0 * k, 1.3 * k, p.cream);
        b.dot(c, 1.8 * k, p.cream);
    }
}

/// The Nyquist's words by its line's head: before it, after it where the room is, never
/// out of the window.
fn nyquist_name(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &VetusInk,
    x: f32,
    set: &VetusSettings,
    buf: &mut String,
) {
    buf.clear();
    buf.push_str(&spectrum::nyquist_words(set));
    let words = sans(11.0, p.g_ink);
    let ctx = b.ctx().clone();
    let w = text_w(&ctx, s, m, &words, Src::Str(buf));
    let x = PLOT.0 + (x - m.p(PLOT.0, 0.0).x) / m.k;
    let left = if x - 6.0 - w >= PLOT.0 {
        x - 6.0 - w
    } else {
        (x + 6.0).min(PLOT.2 - w)
    };
    let at = (left, NYQUIST_Y);
    words.put(b, s, m, at, w + 4.0, Align2::LEFT_CENTER, Src::Str(buf));
}

/// The limits' names over the plot, each after a stroke of its line.
fn legend(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &VetusInk,
    set: &VetusSettings,
    e: &VetusSettings,
    buf: &mut String,
) {
    let k = m.k;
    let (x, mut y) = (GLASS.0 + 12.0, GLASS.1 + 18.0);
    let words = sans(11.0, p.g_ink);
    let l = Align2::LEFT_CENTER;
    if e.tone_on {
        let (a, z) = (m.p(x, y - 4.0), m.p(x + 16.0, y - 4.0));
        b.segment(a, z, 2.0 * k, p.cream, false);
        buf.clear();
        band_words(set, e, buf);
        words.put(b, s, m, (x + 21.0, y), 380.0, l, Src::Str(buf));
        y += 17.0;
    }
    if e.bits_on {
        let (a, z) = (m.p(x, y - 4.0), m.p(x + 16.0, y - 4.0));
        canvas::dashed(b, a, z, 1.6 * k, p.red, 4.0 * k, 3.0 * k);
        buf.clear();
        let _ = write!(buf, "{} ", frame::tr("vetus.spec.floor"));
        bits_words(e.bits, buf);
        words.put(b, s, m, (x + 21.0, y), 380.0, l, Src::Str(buf));
    }
}

/// The names on their own curves, each on a scrap of the glass (the user's choice).
#[allow(clippy::too_many_arguments)]
fn on_the_curves(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &VetusInk,
    map: &spectrum::Map,
    set: &VetusSettings,
    e: &VetusSettings,
    buf: &mut String,
) {
    let ctx = b.ctx().clone();
    let tag = |b: &mut Brush, words: &str, color: Color32, right: Option<f32>, mid: f32, y: f32| {
        let set = sans(11.0, color);
        let w = text_w(&ctx, s, m, &set, Src::Str(words));
        let x = right.map_or(mid - w * 0.5, |r| r - w);
        let x = x.clamp(PLOT.0 + 4.0, (PLOT.2 - 4.0 - w).max(PLOT.0 + 4.0));
        let ground = m.r(x - 4.0, y - 11.0, w + 8.0, 15.0);
        b.rrect(ground, 3.0 * m.k, Fill::Solid(with_alpha(p.glass, 0.82)));
        set.put(
            b,
            s,
            m,
            (x, y),
            w + 4.0,
            Align2::LEFT_CENTER,
            Src::Str(words),
        );
    };
    if e.tone_on {
        buf.clear();
        band_words(set, e, buf);
        let mid = PLOT.0 + (map.x((e.lo * e.hi).sqrt()) - map.plot.left()) / m.k;
        let y = board_y(m, map.yr(0.0)) + 22.0;
        tag(b, buf, p.cream, None, mid, y);
    }
    let floor = floor_db(e.bits);
    if e.bits_on && floor > BOT {
        buf.clear();
        bits_words(e.bits, buf);
        buf.push_str(" \u{b7} ");
        modfx::db_pill(floor, buf);
        // Over its line, and under it where the band's own scrap is.
        let y = board_y(m, map.y(floor));
        let y = if y < PLOT.1 + 70.0 { y + 16.0 } else { y - 7.0 };
        tag(b, buf, p.g_ink, Some(PLOT.2 - 4.0), 0.0, y);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bits printed are the engine's after Character, to a tenth.
    #[test]
    fn the_bits_are_the_engines_own() {
        let set = VetusSettings {
            bits_on: true,
            bits: 8.0,
            character: 0.35,
            ..VetusSettings::default()
        };
        let said = |v: f32| {
            let mut w = String::new();
            bits_words(v, &mut w);
            w
        };
        assert_eq!(said(set.aged().bits), "6.6 bits");
        assert_eq!(said(8.0), "8 bits");
        assert_eq!(said(1.0), "1 bit");
        assert!((floor_db(set.aged().bits) + 44.5).abs() < 0.05);
    }

    /// The band's own scale: 0 dB 28 under the plot's top and 2.2 a dB, so a resonant edge
    /// stays in the plot; held at its foot.
    #[test]
    fn the_bands_scale_holds_a_resonant_edge() {
        let body = Rect::from_min_size(pos2(0.0, 38.0), egui::vec2(1_120.0, 738.0));
        let m = Map::window_of(body, 1_120.0, 800.0);
        let map = map(&m);
        assert!((map.yr(0.0) - map.plot.top() - 28.0).abs() < 1e-2);
        assert!((map.yr(-10.0) - map.yr(0.0) - 22.0).abs() < 1e-2);
        assert_eq!(map.yr(-200.0), map.plot.bottom());
        for medium in cantus_dsp::vetus::Medium::ALL {
            let set = VetusSettings {
                tone_on: true,
                medium,
                res: 1.0,
                ..VetusSettings::default()
            };
            for edge in [set.lo, set.hi] {
                let y = map.yr(tone_db(&set, edge, 48_000.0));
                assert!(y > map.plot.top(), "{medium:?} at {edge} Hz: {y}");
            }
        }
        assert!((map.y(-48.0) - map.plot.center().y).abs() < 1e-2);
    }
}
