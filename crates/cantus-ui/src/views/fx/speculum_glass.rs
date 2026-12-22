//! What Speculum's meter bridge (`speculum_bridge.rs`) shows behind its glass: the backlit
//! LCDs in their moulded bezels, and on them the spectrum (the average filled, the held peak
//! a red line), the spectrogram on the same frequency axis with its time in the gutter, the
//! oscilloscope, the vectorscope, the short-term history and the loudness bridge's readings
//! (`docs/round51/faces2/speculum-A.png`, `tools/design/r51faces2/speculum.py`).
//!
//! Everything is drawn from the measurements (`View::analysis`, `cantus_dsp::speculum`) and
//! the unit's settings: nothing here moves unless new frames were measured, so the glass
//! stops when the sound does (ADR 0192). Coordinates are the board's (`Map::window`).

use super::super::board::{Map, Words};
use super::super::frame;
use super::View;
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::SpeculumInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use cantus_dsp::speculum::{Channel, SpeculumSettings, HI_HZ, LO_HZ, SPECTRO_BANDS, SPECTRO_ROWS};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect};
use std::fmt::Write as _;

/// The hero's glass (x, y, w, h on the board) and the bridge's.
pub const HERO: (f32, f32, f32, f32) = (34.0, 108.0, 662.0, 392.0);
pub const BRIDGE: (f32, f32, f32, f32) = (718.0, 108.0, 248.0, 392.0);
/// The frequency axis's ends on the board, the line its numbers sit on.
pub const X0: f32 = 80.0;
pub const X1: f32 = 686.0;
pub const AXIS_Y: f32 = 492.0;
/// The plot's top (0 dB), the overview's spectrum foot, its spectrogram, the full pane's
/// foot.
pub const TOP: f32 = 142.0;
pub const SPEC_FOOT: f32 = 370.0;
pub const SG_TOP: f32 = 378.0;
pub const FOOT: f32 = 474.0;
/// The spectrogram's span at most, seconds (the board's «−6 s»).
pub const SPAN_S: f32 = 6.0;
/// The LUFS column: its x, its top (−5) and foot (−30).
const COL_X: f32 = 938.0;
const COL_TOP: f32 = 120.0;
const COL_FOOT: f32 = 344.0;
const COL_HI: f32 = -5.0;
const COL_LO: f32 = -30.0;
/// The peak and RMS bars' floor, dBFS (Classic's).
const BAR_FLOOR: f32 = -60.0;

/// Words in the board's condensed face at `weight`.
pub fn cond(size: f32, color: Color32, weight: Weight) -> Words {
    let mut w = Words::new(size, color);
    w.face = Some((weight, true));
    w
}

/// Condensed capitals, `track` ems apart (the board's `track=`).
pub fn caps(size: f32, color: Color32, weight: Weight, track: f32) -> Words {
    cond(size, color, weight).caps(size * track)
}

/// A readout's mono figures.
pub fn mono(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono()
}

/// `v` to `d` decimals with a true minus (U+2212) when it is below zero.
pub fn minus(buf: &mut String, v: f32, d: usize) {
    let scale = [1.0f32, 10.0, 100.0, 1_000.0][d.min(3)];
    let r = (v * scale).round() / scale;
    // A value that rounds to zero carries no minus.
    if r < 0.0 {
        buf.push('\u{2212}');
    }
    let _ = write!(buf, "{:.d$}", r.abs());
}

/// `v` to `d` decimals, signed: `+0.82`, `−0.40`.
pub fn signed(buf: &mut String, v: f32, d: usize) {
    if v >= 0.0 {
        buf.push('+');
    }
    minus(buf, v, d);
}

/// How strong Night's glow is in `p`'s room: none in Slate and Paper, whole in Night.
pub fn bloom(p: &SpeculumInk) -> f32 {
    p.glow.clamp(0.0, 1.0)
}

/// A display in its moulded bezel: the bezel in the enamel's colour, lit from above, a
/// chamfer lit from below where it meets the glass, the dark backlit glass with a faint
/// sheen at its top; in Night the backlight glows inside the glass's edge (glow rings, not
/// a blur), never over the bezel.
pub fn bezel(b: &mut Brush, m: &Map, p: &SpeculumInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    let t = 6.0;
    let (hi, lo) = if p.light {
        (mix(p.enamel0, p.white, 0.55), mix(p.enamel1, p.black, 0.16))
    } else {
        (mix(p.enamel0, p.white, 0.16), mix(p.enamel1, p.black, 0.38))
    };
    b.rrect_soft(
        m.r(x - t, y - t + 2.0, w + 2.0 * t, h + 2.0 * t),
        8.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade * 0.7)),
        2.0 * k,
    );
    let outer = m.r(x - t, y - t, w + 2.0 * t, h + 2.0 * t);
    b.rrect(outer, 8.0 * k, Fill::V(hi, lo));
    b.rrect_stroke(outer, 8.0 * k, k, p.edge);
    b.rrect(
        m.r(x - 2.5, y - 2.5, w + 5.0, h + 5.0),
        6.0 * k,
        Fill::V(lo, hi),
    );
    b.rrect(
        m.r(x - 1.0, y - 1.0, w + 2.0, h + 2.0),
        5.0 * k,
        Fill::Solid(p.lcd_edge),
    );
    let glass = m.r(x, y, w, h);
    b.rrect(glass, 4.0 * k, Fill::Solid(p.lcd));
    b.rrect(
        glass,
        4.0 * k,
        Fill::Stops(&[
            (0.0, with_alpha(p.sheen, 0.05)),
            (0.4, with_alpha(p.sheen, 0.0)),
            (1.0, with_alpha(p.sheen, 0.0)),
        ]),
    );
}

/// Night's backlight inside the glass's edge: rings fading inward, then the lit line.
pub fn glow(b: &mut Brush, m: &Map, p: &SpeculumInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let g = bloom(p);
    if g <= 0.0 {
        return;
    }
    let k = m.k;
    let glass = m.r(x, y, w, h);
    for i in 0..6 {
        let f = 1.0 - i as f32 / 6.0;
        b.rrect_stroke(
            glass.shrink((1.5 + i as f32) * k),
            (4.0 - i as f32 * 0.5).max(1.0) * k,
            k,
            with_alpha(p.lime, 0.07 * f * g),
        );
    }
    b.rrect_stroke(
        glass.shrink(0.8 * k),
        3.5 * k,
        1.1 * k,
        with_alpha(p.lime, 0.38 * g),
    );
}

/// The frequency axis: board x of `hz`.
pub fn fx(hz: f32) -> f32 {
    let t = cantus_dsp::math::ln(hz.max(LO_HZ) / LO_HZ) / cantus_dsp::math::ln(HI_HZ / LO_HZ);
    X0 + (X1 - X0) * t.clamp(0.0, 1.0)
}

/// A spectrum's board y of `db` between `top` (0 dB) and `foot` (the floor).
fn dy(db: f32, floor: f32, top: f32, foot: f32) -> f32 {
    top + (-db).clamp(0.0, -floor) / -floor * (foot - top)
}

/// The grid behind the spectrum (and the spectrogram under it): the decades and their
/// steps down to `grid_foot`, a line every 12 dB from 0 to the floor, every 24 lit; the dB
/// numbers in the gutter (not the floor's: the summary line names it).
#[allow(clippy::too_many_arguments)]
pub fn spectrum_grid(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SpeculumInk,
    floor: f32,
    foot: f32,
    grid_foot: f32,
    buf: &mut String,
) {
    let k = m.k;
    for hz in [
        50.0f32, 100.0, 200.0, 500.0, 1_000.0, 2_000.0, 5_000.0, 10_000.0,
    ] {
        let lit = hz == 100.0 || hz == 1_000.0 || hz == 10_000.0;
        let x = m.p(fx(hz), 0.0).x;
        b.vline(
            x,
            m.p(0.0, TOP).y,
            m.p(0.0, grid_foot).y,
            k,
            if lit { p.lgrid_hi } else { p.lgrid },
        );
    }
    let mut d = 0.0f32;
    while d >= floor - 0.5 {
        let y = m.p(0.0, dy(d, floor, TOP, foot)).y;
        let lit = (d as i32) % 24 == 0;
        b.hline(
            m.p(X0, 0.0).x,
            m.p(X1, 0.0).x,
            y,
            k,
            if lit { p.lgrid_hi } else { p.lgrid },
        );
        d -= 12.0;
    }
    let mut d = 0.0f32;
    while d > floor + 0.5 {
        buf.clear();
        if d == 0.0 {
            buf.push_str("0 dB");
        } else {
            minus(buf, d, 0);
        }
        mono(11.0, p.laxis).put(
            b,
            s,
            m,
            (X0 - 6.0, dy(d, floor, TOP, foot) + 3.5),
            44.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
        d -= 24.0;
    }
}

/// The frequency axis's numbers under the pane.
pub fn hz_axis(b: &mut Brush, s: &Style, m: &Map, p: &SpeculumInk) {
    let words = mono(11.0, p.laxis);
    for (hz, t) in [
        (20.0f32, "20"),
        (50.0, "50"),
        (100.0, "100"),
        (200.0, "200"),
        (500.0, "500"),
        (1_000.0, "1k"),
        (2_000.0, "2k"),
        (5_000.0, "5k"),
        (10_000.0, "10k"),
        (20_000.0, "20k Hz"),
    ] {
        let x = fx(hz);
        let (align, at) = if hz <= 20.0 {
            (Align2::LEFT_CENTER, x)
        } else if hz >= 20_000.0 {
            (Align2::RIGHT_CENTER, x)
        } else {
            (Align2::CENTER_CENTER, x)
        };
        words.put(b, s, m, (at, AXIS_Y), 60.0, align, Src::Str(t));
    }
}

/// Screen x back to the board's.
fn board_x(m: &Map, x: f32) -> f32 {
    (x - m.p(0.0, 0.0).x) / m.k
}

/// Columns the spectrum is read at across the pane (one every two board points).
use super::smooth::{Smooth, COLS};

/// The spectrum from 0 dB at the pane's top to the floor at `foot`: the first curve's
/// average filled (lime from 42 % at the top to 6 % at the foot) and its line; the held
/// peak over it — red for one curve, each curve's own colour faint for left and right.
pub fn spectrum(
    b: &mut Brush,
    m: &Map,
    p: &SpeculumInk,
    (v, sm): (&View, &Smooth),
    set: &SpeculumSettings,
    foot: f32,
) {
    let a = &v.analysis;
    if a.analyses() == 0 {
        return;
    }
    let k = m.k;
    let floor = set.floor_db;
    let curves = set.channel.curves();
    let colours = [p.lime, p.link];
    let (ytop, yfoot) = (m.p(0.0, TOP).y, m.p(0.0, foot).y);
    let fill = |y: f32| {
        let t = ((y - ytop) / (yfoot - ytop).max(1.0)).clamp(0.0, 1.0);
        with_alpha(p.lime, 0.46 + (0.1 - 0.46) * t)
    };
    for which in (0..curves).rev() {
        let mut avg = [Pos2::ZERO; COLS];
        let mut held = [Pos2::ZERO; COLS];
        for j in 0..COLS {
            // Column j sits at smooth::col_hz(j): the curves are read 1/6 octave wide (the
            // average) and 1/12 (the held peaks), as analysers of this class draw them.
            let bx = X0 + (X1 - X0) * j as f32 / (COLS - 1) as f32;
            let x = m.p(bx, 0.0).x;
            let ya = dy(sm.avg[which][j], floor, TOP, foot);
            let yh = dy(sm.held[which][j], floor, TOP, foot);
            avg[j] = pos2(x, m.p(0.0, ya).y);
            held[j] = pos2(x, m.p(0.0, yh).y);
        }
        if which == 0 {
            let foot_c = fill(yfoot);
            for w in avg.windows(2) {
                let (l, r) = (w[0], w[1]);
                let (lf, rf) = (pos2(l.x, yfoot), pos2(r.x, yfoot));
                b.shaded_tri([l, r, rf], [fill(l.y), fill(r.y), foot_c]);
                b.shaded_tri([l, rf, lf], [fill(l.y), foot_c, foot_c]);
            }
        }
        b.polyline(&avg, 1.6 * k, colours[which]);
        if set.hold {
            if curves == 1 {
                b.polyline(&held, 1.3 * k, p.red_d);
            } else {
                b.polyline(&held, k, with_alpha(colours[which], 0.55));
            }
        }
    }
}

/// The spectrogram's rows on screen and the seconds they span: up to six seconds of
/// analyses (one every quarter of the FFT's length), as many as the memory holds.
pub fn span(v: &View) -> (usize, f32) {
    let a = &v.analysis;
    let hop = (a.settings().fft_size / 4).max(256) as f32;
    let per = hop / a.sample_rate().max(1.0);
    let rows = ((SPAN_S / per).round() as usize).clamp(2, cantus_dsp::speculum::SPECTRO_ROWS);
    (rows, rows as f32 * per)
}

/// The spectrogram's ramp on the backlit glass: dark olive, lime, pale lime, white — lime
/// only on the loud parts. `floor + 8` dB is the glass's own colour, −20 dB white (a mix's
/// bins on the default slope stand between −50 and −25 dB: olive to lime).
fn heat(p: &SpeculumInk, db: f32, floor: f32) -> Color32 {
    let lo = floor + 8.0;
    let t = ((db - lo) / (-20.0 - lo)).clamp(0.0, 1.0);
    let stops = [
        (0.0, p.lcd),
        (0.45, p.heat_mid),
        (0.75, p.lime),
        (0.92, p.lime_hi),
        (1.0, p.white),
    ];
    for w in stops.windows(2) {
        let ((a, ca), (z, cz)) = (w[0], w[1]);
        if t <= z {
            return mix(ca, cz, (t - a) / (z - a));
        }
    }
    p.white
}

/// The spectrogram as a picture: one texel a band across (the spectrum's own axis: the
/// bands are spaced as it is, 20 Hz … 20 kHz), one a row down, the newest at the top. Made
/// again only when a row came or the floor or the room changed.
#[derive(Default)]
pub struct Gram {
    tex: Option<egui::TextureHandle>,
    made: Option<(u64, usize, i32, Color32)>,
    pixels: Vec<Color32>,
    /// The rows smoothed across 1/6 octave, a ring as the analysis keeps them (allocated
    /// once), and how many of the analysis's rows are in it.
    smoothed: Vec<f32>,
    smoothed_upto: u64,
}

impl std::fmt::Debug for Gram {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Gram").field("made", &self.made).finish()
    }
}

impl Gram {
    /// The picture for `v` now, made if it changed; `None` before any analysis.
    pub fn update(
        &mut self,
        ctx: &egui::Context,
        v: &View,
        set: &SpeculumSettings,
        p: &SpeculumInk,
    ) -> Option<egui::TextureId> {
        let a = &v.analysis;
        let have = a.spectrogram_rows();
        if have == 0 {
            return None;
        }
        let (rows, _) = span(v);
        let key = (have, rows, set.floor_db as i32, p.lcd);
        if self.made != Some(key) || self.tex.is_none() {
            self.made = Some(key);
            // Each new row smoothed across 1/6 octave once, as it arrives (the curve's
            // window, over the bands): smooth bands, not the loudest bin's stripes.
            let ring = SPECTRO_ROWS * SPECTRO_BANDS;
            if self.smoothed.len() != ring || have < self.smoothed_upto {
                self.smoothed.clear();
                self.smoothed.resize(ring, -200.0);
                self.smoothed_upto = 0;
            }
            let from = self
                .smoothed_upto
                .max(have.saturating_sub(SPECTRO_ROWS as u64));
            for idx in from..have {
                let ago = (have - 1 - idx) as usize;
                let at = (idx as usize % SPECTRO_ROWS) * SPECTRO_BANDS;
                super::smooth::smooth_row(
                    a.spectrogram_row(ago),
                    &mut self.smoothed[at..at + SPECTRO_BANDS],
                );
            }
            self.smoothed_upto = have;
            self.pixels.clear();
            for r in 0..rows {
                if (r as u64) < have {
                    let at = ((have - 1 - r as u64) as usize % SPECTRO_ROWS) * SPECTRO_BANDS;
                    let row = &self.smoothed[at..at + SPECTRO_BANDS];
                    self.pixels
                        .extend(row.iter().map(|db| heat(p, *db, set.floor_db)));
                } else {
                    self.pixels
                        .extend(std::iter::repeat_n(p.lcd, SPECTRO_BANDS));
                }
            }
            let img = egui::ColorImage::new([SPECTRO_BANDS, rows], self.pixels.clone());
            match self.tex.as_mut() {
                Some(t) => t.set(img, egui::TextureOptions::LINEAR),
                None => {
                    self.tex = Some(ctx.load_texture(
                        "speculum-bridge-gram",
                        img,
                        egui::TextureOptions::LINEAR,
                    ))
                }
            }
        }
        self.tex.as_ref().map(|t| t.id())
    }

    /// Rows made into the picture so far (tests: no new rows, no new picture).
    pub fn made_rows(&self) -> Option<u64> {
        self.made.map(|m| m.0)
    }
}

/// The spectrogram from `top` to `foot` on the spectrum's axis, a dark rule over it, its
/// time in the gutter: «now» at the top, the span at the foot.
#[allow(clippy::too_many_arguments)]
pub fn spectrogram(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SpeculumInk,
    v: &View,
    tex: Option<egui::TextureId>,
    (top, foot): (f32, f32),
    buf: &mut String,
) {
    let k = m.k;
    let r = Rect::from_min_max(m.p(X0, top), m.p(X1, foot));
    if let Some(t) = tex {
        b.foreign(t, r);
    }
    b.hline(r.left(), r.right(), r.top() - 0.5 * k, 2.0 * k, p.lcd_edge);
    let words = mono(11.0, p.laxis);
    words.put(
        b,
        s,
        m,
        (X0 - 6.0, top + 11.0),
        44.0,
        Align2::RIGHT_CENTER,
        Src::Key("face.speculum.now"),
    );
    let (_, secs) = span(v);
    buf.clear();
    minus(buf, -secs, if secs >= 5.95 { 0 } else { 1 });
    buf.push_str(" s");
    words.put(
        b,
        s,
        m,
        (X0 - 6.0, foot - 1.0),
        44.0,
        Align2::RIGHT_CENTER,
        Src::Str(buf),
    );
}

/// The pane's legend at its top right: what each line is. Returns its left (board).
pub fn legend(b: &mut Brush, s: &Style, m: &Map, p: &SpeculumInk, set: &SpeculumSettings) -> f32 {
    let k = m.k;
    let right = HERO.0 + HERO.2 - 12.0;
    let words = caps(11.0, p.link, Weight::Medium, 0.04);
    let (first, second, first_line, second_line) = if set.channel == Channel::Both {
        (
            "speculum.legend.right",
            "speculum.legend.left",
            p.link,
            p.lime,
        )
    } else if set.hold {
        (
            "speculum.legend.held",
            "speculum.legend.average",
            p.red_d,
            p.lime,
        )
    } else {
        return right;
    };
    let r = words.put(
        b,
        s,
        m,
        (right, 127.0),
        90.0,
        Align2::RIGHT_CENTER,
        Src::Key(first),
    );
    let hx = board_x(m, r.left());
    b.hline(
        m.p(hx - 22.0, 0.0).x,
        m.p(hx - 6.0, 0.0).x,
        m.p(0.0, 122.5).y,
        2.0 * k,
        first_line,
    );
    let r = words.put(
        b,
        s,
        m,
        (hx - 36.0, 127.0),
        90.0,
        Align2::RIGHT_CENTER,
        Src::Key(second),
    );
    let ax = board_x(m, r.left());
    if set.channel == Channel::Both {
        b.hline(
            m.p(ax - 22.0, 0.0).x,
            m.p(ax - 6.0, 0.0).x,
            m.p(0.0, 122.5).y,
            2.0 * k,
            second_line,
        );
        ax - 22.0
    } else {
        let sw = m.r(ax - 19.0, 118.0, 14.0, 9.0);
        b.rrect(sw, 1.5 * k, Fill::Solid(with_alpha(p.lime, 0.55)));
        b.rrect_stroke(sw, 1.5 * k, k, p.lime);
        ax - 19.0
    }
}

/// The pane's summary line at its top left (`buf` holds it), up to `right` (board).
pub fn summary(b: &mut Brush, s: &Style, m: &Map, p: &SpeculumInk, right: f32, buf: &str) {
    let x = HERO.0 + 12.0;
    let mut w = cond(11.0, p.ldim, Weight::Medium);
    w.spacing = 11.0 * 0.06;
    w.put(
        b,
        s,
        m,
        (x, 127.0),
        (right - 10.0 - x).max(40.0),
        Align2::LEFT_CENTER,
        Src::Str(buf),
    );
}

/// What the bridge reads now, from the measurements: `None` where nothing is measured yet
/// (silence under the gate, no frames), so the glass prints a dash.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Readings {
    pub integrated: Option<f32>,
    pub momentary: Option<f32>,
    pub short_term: Option<f32>,
    pub true_peak: Option<f32>,
    pub range: Option<f32>,
    /// Peak (held a second) and RMS (300 ms), dBFS, left and right.
    pub peak: [Option<f32>; 2],
    pub rms: [Option<f32>; 2],
    pub correlation: Option<f32>,
}

/// The readings of `v` now.
pub fn readings(v: &View) -> Readings {
    let a = &v.analysis;
    let l = a.loudness();
    let lv = a.levels();
    let lufs = |x: f64| (x.is_finite() && x > -70.0).then_some(x as f32);
    let has = a.frames() > 0;
    let level = |x: f32| (has && x > -150.0).then_some(x);
    Readings {
        integrated: l.integrated.and_then(lufs),
        momentary: lufs(l.momentary),
        short_term: lufs(l.short_term),
        true_peak: (has && l.true_peak_db > -150.0).then_some(l.true_peak_db),
        range: l.range.filter(|r| r.is_finite()).map(|r| r as f32),
        peak: [level(lv.peak_db[0]), level(lv.peak_db[1])],
        rms: [level(lv.rms_db[0]), level(lv.rms_db[1])],
        correlation: if has { a.correlation() } else { None },
    }
}

const DASH: &str = "\u{2014}";

/// The board y of `lufs` on the bridge's column.
fn col_y(lufs: f32) -> f32 {
    COL_TOP + (COL_HI - lufs.clamp(COL_LO, COL_HI)) / (COL_HI - COL_LO) * (COL_FOOT - COL_TOP)
}

/// The meter bridge: integrated loudness as the big number and how far it is from the
/// target; the LUFS column (short-term filled, momentary a white line, the target's red
/// mark); momentary, short-term, true peak and range; the vectorscope beside peak and RMS
/// per channel and the correlation.
#[allow(clippy::too_many_arguments)]
pub fn bridge(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SpeculumInk,
    v: &View,
    r: &Readings,
    target: f32,
    buf: &mut String,
) {
    let k = m.k;
    caps(11.5, p.link, Weight::SemiBold, 0.1).put(
        b,
        s,
        m,
        (730.0, 128.0),
        150.0,
        Align2::LEFT_CENTER,
        Src::Key("speculum.m.integrated"),
    );
    buf.clear();
    match r.integrated {
        Some(x) => minus(buf, x, 1),
        None => buf.push_str(DASH),
    }
    let big = if r.integrated.is_some() {
        p.lime
    } else {
        p.ldim
    };
    let number = mono(40.0, big).put(
        b,
        s,
        m,
        (730.0, 172.0),
        124.0,
        Align2::LEFT_CENTER,
        Src::Str(buf),
    );
    // «LUFS» set 6 points after the number as painted (a short «−9.9» keeps its unit
    // beside it), never further right than the board's place for it.
    let unit_x = ((number.right() - m.p(0.0, 0.0).x) / m.k + 6.0).min(856.0);
    caps(13.0, p.ldim, Weight::SemiBold, 0.06).put(
        b,
        s,
        m,
        (unit_x, 172.0),
        60.0,
        Align2::LEFT_CENTER,
        Src::Str("LUFS"),
    );
    buf.clear();
    match r.integrated {
        Some(x) => {
            let d = ((x - target) * 10.0).round() / 10.0;
            let key = if d < 0.0 {
                "face.speculum.under"
            } else if d > 0.0 {
                "face.speculum.over"
            } else {
                "face.speculum.on_target"
            };
            let t = frame::tr(key);
            let (a, z) = t.split_once("{}").unwrap_or((t, ""));
            buf.push_str(a);
            let _ = write!(buf, "{:.1}", d.abs());
            buf.push_str(z);
            if d == 0.0 {
                buf.clear();
                buf.push_str(t);
            }
        }
        None => buf.push_str(frame::tr("face.speculum.no_reading")),
    }
    Words::new(11.0, p.ldim).put(
        b,
        s,
        m,
        (730.0, 193.0),
        190.0,
        Align2::LEFT_CENTER,
        Src::Str(buf),
    );
    column(b, s, m, p, r, target, buf);
    // The readings: momentary, short-term, true peak and range, ruled.
    let rows: [(&str, Option<f32>, &str); 4] = [
        ("speculum.m.momentary", r.momentary, "LUFS"),
        ("speculum.m.short_term", r.short_term, "LUFS"),
        ("speculum.m.true_peak", r.true_peak, "dBTP"),
        ("speculum.m.range", r.range, "LU"),
    ];
    for (i, (key, val, unit)) in rows.into_iter().enumerate() {
        let yy = 228.0 + i as f32 * 32.0;
        caps(11.0, p.ldim, Weight::Medium, 0.06).put(
            b,
            s,
            m,
            (730.0, yy),
            100.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        buf.clear();
        match val {
            Some(x) => minus(buf, x, 1),
            None => buf.push_str(DASH),
        }
        let ink = if val.is_some() { p.link } else { p.ldim };
        mono(12.0, ink).put(
            b,
            s,
            m,
            (868.0, yy),
            60.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
        cond(11.0, p.ldim, Weight::Medium).put(
            b,
            s,
            m,
            (872.0, yy),
            34.0,
            Align2::LEFT_CENTER,
            Src::Str(unit),
        );
        b.hline(
            m.p(730.0, 0.0).x,
            m.p(900.0, 0.0).x,
            m.p(0.0, yy + 8.0).y,
            k,
            p.lgrid_hi,
        );
    }
    b.hline(
        m.p(730.0, 0.0).x,
        m.p(954.0, 0.0).x,
        m.p(0.0, 354.0).y,
        k,
        p.lgrid_hi,
    );
    vector(b, m, p, v, (790.0, 432.0), 56.0);
    let small = caps(11.0, p.ldim, Weight::SemiBold, 0.08);
    small.put(
        b,
        s,
        m,
        (736.0, 378.0),
        20.0,
        Align2::LEFT_CENTER,
        Src::Key("face.speculum.l"),
    );
    small.put(
        b,
        s,
        m,
        (836.0, 378.0),
        20.0,
        Align2::LEFT_CENTER,
        Src::Key("face.speculum.r"),
    );
    levels(b, s, m, p, r, buf);
}

/// The LUFS column: −5 … −30, short-term filled from the foot, momentary a white line,
/// the target a red mark with its number.
fn column(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SpeculumInk,
    r: &Readings,
    target: f32,
    buf: &mut String,
) {
    let k = m.k;
    let bx = COL_X;
    b.rrect(
        m.r(bx, COL_TOP, 16.0, COL_FOOT - COL_TOP),
        2.0 * k,
        Fill::Solid(p.bar_ground),
    );
    if let Some(st) = r.short_term.filter(|x| *x > COL_LO) {
        let y = col_y(st);
        b.rrect(
            m.r(bx, y, 16.0, COL_FOOT - y),
            2.0 * k,
            Fill::V(p.lime_hi, p.meter_lo),
        );
    }
    if let Some(mo) = r.momentary.filter(|x| *x > COL_LO) {
        let y = m.p(0.0, col_y(mo)).y;
        b.hline(
            m.p(bx - 3.0, 0.0).x,
            m.p(bx + 19.0, 0.0).x,
            y,
            1.6 * k,
            p.white,
        );
    }
    let ty = col_y(target);
    let words = mono(11.0, p.laxis);
    for l in [-5.0f32, -10.0, -20.0, -30.0] {
        let y = col_y(l);
        b.hline(
            m.p(bx - 4.0, 0.0).x,
            m.p(bx, 0.0).x,
            m.p(0.0, y).y,
            k,
            p.laxis,
        );
        // The target's number takes the place of a scale number it would touch.
        if (y - ty).abs() >= 12.0 {
            buf.clear();
            minus(buf, l, 0);
            words.put(
                b,
                s,
                m,
                (bx - 7.0, y + 4.0),
                30.0,
                Align2::RIGHT_CENTER,
                Src::Str(buf),
            );
        }
    }
    b.polygon(
        &[
            m.p(bx - 9.0, ty - 5.0),
            m.p(bx - 1.0, ty),
            m.p(bx - 9.0, ty + 5.0),
        ],
        p.red_d,
    );
    buf.clear();
    minus(buf, target, 0);
    mono(11.0, p.red_d).put(
        b,
        s,
        m,
        (bx - 12.0, ty + 4.0),
        30.0,
        Align2::RIGHT_CENTER,
        Src::Str(buf),
    );
}

/// Peak and RMS per channel (bars from −60 dBFS: RMS filled, the held peak a bright tick)
/// and the correlation, −1 … +1, from the middle.
fn levels(b: &mut Brush, s: &Style, m: &Map, p: &SpeculumInk, r: &Readings, buf: &mut String) {
    let k = m.k;
    let mut head = cond(11.0, p.ldim, Weight::SemiBold);
    head.spacing = 11.0 * 0.04;
    head.put(
        b,
        s,
        m,
        (856.0, 376.0),
        100.0,
        Align2::LEFT_CENTER,
        Src::Key("face.speculum.peak_rms"),
    );
    let frac = |db: f32| ((db - BAR_FLOOR) / -BAR_FLOOR).clamp(0.0, 1.0);
    for (i, key) in ["face.speculum.l", "face.speculum.r"]
        .into_iter()
        .enumerate()
    {
        let yy = 386.0 + i as f32 * 30.0;
        caps(11.0, p.ldim, Weight::SemiBold, 0.08).put(
            b,
            s,
            m,
            (856.0, yy + 8.0),
            12.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        b.rrect(
            m.r(869.0, yy, 87.0, 8.0),
            2.0 * k,
            Fill::Solid(p.bar_ground),
        );
        if let Some(rms) = r.rms[i] {
            let w = 87.0 * frac(rms);
            if w > 0.5 {
                b.rrect(m.r(869.0, yy, w, 8.0), 2.0 * k, Fill::Solid(p.lime));
            }
        }
        if let Some(pk) = r.peak[i] {
            b.rect(
                m.r(869.0 + 87.0 * frac(pk) - 1.0, yy, 2.0, 8.0),
                Fill::Solid(p.lime_hi),
            );
        }
        buf.clear();
        match (r.peak[i], r.rms[i]) {
            (Some(pk), Some(rms)) => {
                minus(buf, pk, 1);
                // No-break spaces: a plain one would split the pair into a number and a dim unit.
                buf.push_str("\u{a0}/\u{a0}");
                minus(buf, rms.max(-99.9), 1);
            }
            _ => buf.push_str(DASH),
        }
        mono(11.0, p.link).put(
            b,
            s,
            m,
            (956.0, yy + 22.0),
            100.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
    }
    caps(11.0, p.ldim, Weight::SemiBold, 0.06).put(
        b,
        s,
        m,
        (856.0, 456.0),
        100.0,
        Align2::LEFT_CENTER,
        Src::Key("speculum.m.corr"),
    );
    b.rrect(
        m.r(856.0, 464.0, 100.0, 7.0),
        2.0 * k,
        Fill::Solid(p.bar_ground),
    );
    let c = r.correlation;
    if let Some(c) = c {
        let (a, z) = (
            906.0f32.min(906.0 + 50.0 * c),
            906.0f32.max(906.0 + 50.0 * c),
        );
        if z - a > 0.3 {
            let col = if c < 0.0 { p.red_d } else { p.lime };
            b.rrect(m.r(a, 464.0, z - a, 7.0), k, Fill::Solid(col));
        }
    }
    b.vline(
        m.p(906.0, 0.0).x,
        m.p(0.0, 462.0).y,
        m.p(0.0, 473.0).y,
        k,
        p.laxis,
    );
    let ends = mono(11.0, p.laxis);
    ends.put(
        b,
        s,
        m,
        (856.0, 489.0),
        24.0,
        Align2::LEFT_CENTER,
        Src::Str("\u{2212}1"),
    );
    ends.put(
        b,
        s,
        m,
        (956.0, 489.0),
        24.0,
        Align2::RIGHT_CENTER,
        Src::Str("+1"),
    );
    buf.clear();
    let ink = match c {
        Some(c) => {
            signed(buf, c, 2);
            if c < 0.0 {
                p.red_d
            } else {
                p.lime
            }
        }
        None => {
            buf.push_str(DASH);
            p.ldim
        }
    };
    mono(12.0, ink).put(
        b,
        s,
        m,
        (906.0, 489.0),
        50.0,
        Align2::CENTER_CENTER,
        Src::Str(buf),
    );
}

/// Where a frame (mid, side) falls on the goniometer, in radii from its centre (screen
/// axes: y down): mid up, side across — left alone (side = mid) up the left diagonal, under
/// its «L» — kept inside the circle.
pub fn vector_at(mid: f32, side: f32) -> egui::Vec2 {
    let d = vec2(-side, -mid);
    let len = d.length();
    if len > 0.97 {
        d * (0.97 / len)
    } else {
        d
    }
}

/// The goniometer at `c` (board), radius `r`: the left and right diagonals lit, mid up and
/// side across, the stereo cloud of the last 4 096 frames (left up the left diagonal).
pub fn vector(b: &mut Brush, m: &Map, p: &SpeculumInk, v: &View, c: (f32, f32), r: f32) {
    let k = m.k;
    let cc = m.p(c.0, c.1);
    let rr = r * k;
    b.circle_stroke(cc, rr, k, p.lgrid_hi);
    b.circle_stroke(cc, rr * 0.5, k, p.lgrid);
    for deg in [-90.0f32, -45.0, -135.0, 0.0] {
        let a = deg.to_radians();
        let d = egui::Vec2::angled(a) * rr;
        let lit = deg == -45.0 || deg == -135.0;
        b.segment(
            cc - d,
            cc + d,
            k,
            if lit { p.lgrid_hi } else { p.lgrid },
            false,
        );
    }
    let dot = (1.8 * k).max(b.px());
    let col = with_alpha(p.lime, 0.55);
    for (mid, side) in v.analysis.vector_points() {
        let q = cc + vector_at(mid, side) * rr;
        b.rect(Rect::from_center_size(q, vec2(dot, dot)), Fill::Solid(col));
    }
}

/// The oscilloscope on the pane: the window's lowest and highest sample per column round
/// the middle line (the summary line says how the window is cut).
pub fn scope(b: &mut Brush, m: &Map, p: &SpeculumInk, v: &mut View) {
    let k = m.k;
    let plot = Rect::from_min_max(m.p(X0 - 34.0, TOP), m.p(X1, FOOT));
    let mid = plot.center().y;
    for q in [0.0f32, 0.25, 0.75, 1.0] {
        b.hline(
            plot.left(),
            plot.right(),
            plot.top() + plot.height() * q,
            k,
            p.lgrid,
        );
    }
    b.hline(plot.left(), plot.right(), mid, k, p.lgrid_hi);
    for i in 1..8 {
        let x = plot.left() + plot.width() * i as f32 / 8.0;
        b.vline(x, plot.top(), plot.bottom(), k, p.lgrid);
    }
    let cols = ((plot.width() / k) as usize).clamp(16, v.lo.len().min(v.hi.len()));
    let (lo, hi) = (&mut v.lo[..cols], &mut v.hi[..cols]);
    if !v.analysis.scope_columns(lo, hi) {
        return;
    }
    let half = plot.height() * 0.5;
    let w = plot.width() / cols as f32;
    for j in 0..cols {
        let x = plot.left() + j as f32 * w;
        // Each column reaches its neighbour's, so the trace is one line, not dashes.
        let (mut top, mut bot) = (hi[j], lo[j]);
        if j > 0 {
            top = top.max(lo[j - 1]);
            bot = bot.min(hi[j - 1]);
        }
        let (a, c) = (
            mid - top.clamp(-1.0, 1.0) * half,
            mid - bot.clamp(-1.0, 1.0) * half,
        );
        b.rect(
            Rect::from_min_max(pos2(x, a), pos2(x + w.max(k), c.max(a + 1.2 * k))),
            Fill::Solid(p.lime),
        );
    }
}

/// The vectorscope as the pane's own view: large, with its axes named and the correlation
/// under it.
pub fn vector_view(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SpeculumInk,
    v: &View,
    r: &Readings,
    buf: &mut String,
) {
    let (cx, cy, rad) = (365.0, 300.0, 150.0);
    vector(b, m, p, v, (cx, cy), rad);
    let words = caps(11.0, p.ldim, Weight::SemiBold, 0.08);
    let d = rad * std::f32::consts::FRAC_1_SQRT_2;
    words.put(
        b,
        s,
        m,
        (cx - d - 8.0, cy - d - 4.0),
        80.0,
        Align2::RIGHT_CENTER,
        Src::Key("speculum.legend.left"),
    );
    words.put(
        b,
        s,
        m,
        (cx + d + 8.0, cy - d - 4.0),
        80.0,
        Align2::LEFT_CENTER,
        Src::Key("speculum.legend.right"),
    );
    words.put(
        b,
        s,
        m,
        (cx, cy - rad - 8.0),
        120.0,
        Align2::CENTER_CENTER,
        Src::Key("speculum.vector.mono"),
    );
    // The correlation, wide, under the circle.
    let (x0, x1, y) = (cx - 150.0, cx + 150.0, 474.0);
    let k = m.k;
    b.rrect(
        m.r(x0, y - 7.0, x1 - x0, 7.0),
        2.0 * k,
        Fill::Solid(p.bar_ground),
    );
    if let Some(c) = r.correlation {
        let (a, z) = (cx.min(cx + 150.0 * c), cx.max(cx + 150.0 * c));
        if z - a > 0.3 {
            let col = if c < 0.0 { p.red_d } else { p.lime };
            b.rrect(m.r(a, y - 7.0, z - a, 7.0), k, Fill::Solid(col));
        }
    }
    b.vline(
        m.p(cx, 0.0).x,
        m.p(0.0, y - 9.0).y,
        m.p(0.0, y + 2.0).y,
        k,
        p.laxis,
    );
    let ends = mono(11.0, p.laxis);
    ends.put(
        b,
        s,
        m,
        (x0, AXIS_Y),
        30.0,
        Align2::LEFT_CENTER,
        Src::Str("\u{2212}1"),
    );
    ends.put(
        b,
        s,
        m,
        (x1, AXIS_Y),
        30.0,
        Align2::RIGHT_CENTER,
        Src::Str("+1"),
    );
    caps(11.0, p.ldim, Weight::SemiBold, 0.06).put(
        b,
        s,
        m,
        (x0 - 12.0, y - 2.0),
        110.0,
        Align2::RIGHT_CENTER,
        Src::Key("speculum.m.corr"),
    );
    buf.clear();
    let ink = match r.correlation {
        Some(c) => {
            signed(buf, c, 2);
            if c < 0.0 {
                p.red_d
            } else {
                p.lime
            }
        }
        None => {
            buf.push_str(DASH);
            p.ldim
        }
    };
    mono(12.0, ink).put(
        b,
        s,
        m,
        (cx, AXIS_Y),
        60.0,
        Align2::CENTER_CENTER,
        Src::Str(buf),
    );
}

/// The short-term loudness of the last 30 s against the target: a scale of 6 LU steps
/// round it in the gutter (the target's in red), its dashed red line, the curve filled.
#[allow(clippy::too_many_arguments)]
pub fn history(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &SpeculumInk,
    v: &View,
    target: f32,
    buf: &mut String,
) {
    let k = m.k;
    let (lo, hi) = (target - 24.0, target + 6.0);
    let y_of = |x: f32| FOOT - (FOOT - TOP) * ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
    let mut lu = hi;
    while lu >= lo - 0.5 {
        let y = y_of(lu);
        let on = (lu - target).abs() < 0.5;
        b.hline(
            m.p(X0, 0.0).x,
            m.p(X1, 0.0).x,
            m.p(0.0, y).y,
            k,
            if on { p.lgrid_hi } else { p.lgrid },
        );
        buf.clear();
        minus(buf, lu, 0);
        mono(11.0, if on { p.red_d } else { p.laxis }).put(
            b,
            s,
            m,
            (X0 - 6.0, y + 3.5),
            44.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
        lu -= 6.0;
    }
    for i in 1..3 {
        let x = X0 + (X1 - X0) * i as f32 / 3.0;
        b.vline(m.p(x, 0.0).x, m.p(0.0, TOP).y, m.p(0.0, FOOT).y, k, p.lgrid);
    }
    let ty = m.p(0.0, y_of(target)).y;
    b.dashed(
        &[pos2(m.p(X0, 0.0).x, ty), pos2(m.p(X1, 0.0).x, ty)],
        1.4 * k,
        p.red_d,
        5.0 * k,
        3.0 * k,
    );
    let words = mono(11.0, p.laxis);
    for (i, key) in [
        (0usize, "\u{2212}30 s"),
        (1, "\u{2212}20 s"),
        (2, "\u{2212}10 s"),
    ] {
        let x = X0 + (X1 - X0) * i as f32 / 3.0;
        let align = if i == 0 {
            Align2::LEFT_CENTER
        } else {
            Align2::CENTER_CENTER
        };
        words.put(b, s, m, (x, AXIS_Y), 60.0, align, Src::Str(key));
    }
    words.put(
        b,
        s,
        m,
        (X1, AXIS_Y),
        60.0,
        Align2::RIGHT_CENTER,
        Src::Key("face.speculum.now"),
    );
    let n = v.history().count();
    let first = v.history().position(|x| x > -70.0).unwrap_or(n);
    if n < 2 || n - first < 2 {
        return;
    }
    let all = super::HISTORY;
    let mut pts = [Pos2::ZERO; super::HISTORY];
    let skip = all - n;
    for (i, x) in v.history().enumerate() {
        let bx = X0 + (X1 - X0) * (skip + i) as f32 / (all - 1) as f32;
        pts[i] = m.p(bx, y_of(x));
    }
    let pts = &pts[first..n];
    let (ytop, yfoot) = (m.p(0.0, TOP).y, m.p(0.0, FOOT).y);
    let fill = |y: f32| {
        let t = ((y - ytop) / (yfoot - ytop).max(1.0)).clamp(0.0, 1.0);
        with_alpha(p.lime, 0.46 + (0.1 - 0.46) * t)
    };
    let foot_c = fill(yfoot);
    for w in pts.windows(2) {
        let (l, r) = (w[0], w[1]);
        let (lf, rf) = (pos2(l.x, yfoot), pos2(r.x, yfoot));
        b.shaded_tri([l, r, rf], [fill(l.y), fill(r.y), foot_c]);
        b.shaded_tri([l, rf, lf], [fill(l.y), foot_c, foot_c]);
    }
    b.polyline(pts, 1.6 * k, p.lime);
}

/// The glass's word when nothing is measured: no stream, or a stream with nothing yet.
pub fn nothing(b: &mut Brush, s: &Style, m: &Map, p: &SpeculumInk, v: &View) {
    if v.analysis.frames() > 0 {
        return;
    }
    let key = if v.stream {
        "speculum.no_stream"
    } else {
        "speculum.no_ring"
    };
    let (x, y, w, h) = HERO;
    Words::new(12.0, p.link).put(
        b,
        s,
        m,
        (x + w * 0.5, y + h * 0.5),
        w - 40.0,
        Align2::CENTER_CENTER,
        Src::Key(key),
    );
}
