//! Nitor's low end (round 51, second batch; the approved board
//! `docs/round51/faces2/nitor-A.png`): a panel of its own, a second instrument —
//!
//! - **Tuned to** the tonic large in gold with its frequency, and the **Key** menu, which
//!   says where the key comes from (the song's, or one of its own);
//! - **one octave** of a keyboard that prints only C (to find it) and the tuned note, lit
//!   in gold — a click on a key tunes the low end to it (a key of its own);
//! - **Sub follows** the bass an octave down or the song's tonic, inline with its pills;
//! - **the low band**, 20 – 250 Hz on a dark glass: the bass the unit hears (measured: a
//!   Hann-windowed FFT of the editor's input pairs), the sub it adds now (its frequency and
//!   peak from the telemetry), and the **crossover** as a handle dragged along the axis
//!   (the `xover` parameter, one undo a drag) with its reading «UP TO / 100 Hz» on a chip
//!   out where the bass has fallen away, a rose leader from the handle;
//! - four knobs (Sub, the gold hero, and Lift on the tonic over Bass harmonics and Tight,
//!   drawn by `nitor_sun.rs`) and two live readings, **Tight now** and **Sub now**, from
//!   the telemetry.
//!
//! Nothing here runs on the audio thread. The measurement is remade only when new pairs
//! arrive, so when the sound stops the picture stops with it (ADR 0192).

use super::super::board::{Map, Words};
use super::super::host::FxHost;
use super::super::{controls, frame};
use super::glass::Picture;
use super::sun::{heading, plate, sans, Hits};
use crate::kit::board as part;
use crate::kit::color::with_alpha;
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::NitorInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use egui::{pos2, Align2, Pos2, Rect, Sense};
use std::collections::VecDeque;
use std::fmt::Write as _;

/// The panel on the board: x, y, w, h.
pub const PANEL: (f32, f32, f32, f32) = (1004.0, 48.0, 302.0, 610.0);
/// The low band's glass: x, y, w, h; its axis runs 20 … 250 Hz.
pub const BAND: (f32, f32, f32, f32) = (1022.0, 252.0, 266.0, 84.0);
const BAND_LO: f32 = 20.0;
const BAND_HI: f32 = 250.0;
/// The keyboard: its left, top, a white key's pitch and its height.
const KEYS: (f32, f32, f32, f32) = (1022.0, 152.0, 38.0, 46.0);
/// The key field: x, y, w, h.
pub const KEY_FIELD: (f32, f32, f32, f32) = (1144.0, 110.0, 144.0, 26.0);
/// «Sub follows»' pills.
pub const SUB_PILLS: (f32, f32, f32, f32) = (1120.0, 214.0, 168.0, 26.0);

/// Points across the measured bass.
pub const POINTS: usize = 64;
/// A sixth of an octave, as a ratio: the low band's smoothing each side of a point.
const SIXTH: f32 = 1.122_462;
/// The FFT's size at most: 16 384 samples, 2.9 Hz a bin at 48 kHz (the bass needs them).
const FFT_N: usize = 16_384;
/// The fewest samples measured.
const FFT_MIN: usize = 2_048;
/// The level the measured bass and the sub are drawn from (their foot), and the top, dBFS.
pub const FLOOR_DB: f32 = -60.0;
pub const TOP_DB: f32 = -6.0;

/// The band's x for `f` Hz (board).
pub fn band_x(f: f32) -> f32 {
    let (x, _, w, _) = BAND;
    x + 8.0 + (w - 16.0) * (f.max(1.0) / BAND_LO).ln() / (BAND_HI / BAND_LO).ln()
}

/// The frequency at the band's `x` (board).
pub fn band_f(x: f32) -> f32 {
    let (x0, _, w, _) = BAND;
    BAND_LO * ((BAND_HI / BAND_LO).ln() * (x - x0 - 8.0) / (w - 16.0)).exp()
}

/// The bass the unit hears, measured from the editor's input pairs.
#[derive(Clone, Debug)]
pub struct Bass {
    win: Vec<f32>,
    re: Vec<f32>,
    im: Vec<f32>,
    /// The input's level at each of [`POINTS`] frequencies, log-spaced over the band, dBFS.
    pub db: [f32; POINTS],
    /// Whether `db` holds a measurement of sound.
    pub heard: bool,
    seen: (usize, u32, u32, u32),
    sr: f32,
    /// Times the measurement was made (tests: it stops with the sound).
    pub made: u64,
}

impl Default for Bass {
    fn default() -> Self {
        Bass {
            win: Vec::new(),
            re: Vec::new(),
            im: Vec::new(),
            db: [FLOOR_DB; POINTS],
            heard: false,
            seen: (usize::MAX, 0, 0, 0),
            sr: 0.0,
            made: 0,
        }
    }
}

/// The band's `i`-th point's frequency.
pub fn point_hz(i: usize) -> f32 {
    BAND_LO * (BAND_HI / BAND_LO).powf(i as f32 / (POINTS - 1) as f32)
}

impl Bass {
    /// Measure the input of `pairs` at `sr`. Nothing is remade while the pairs are the
    /// same; returns whether it was.
    pub fn measure(&mut self, pairs: &VecDeque<(f32, f32)>, sr: f32) -> bool {
        let len = pairs.len();
        let back = pairs.back().copied().unwrap_or((0.0, 0.0));
        let mid = pairs.get(len / 2).map_or(0.0, |p| p.0);
        let key = (len, back.0.to_bits(), back.1.to_bits(), mid.to_bits());
        if key == self.seen && sr == self.sr {
            return false;
        }
        self.seen = key;
        self.sr = sr;
        self.made += 1;
        self.heard = false;
        self.db = [FLOOR_DB; POINTS];
        if len < FFT_MIN || sr <= 0.0 {
            return true;
        }
        let mut n = FFT_N;
        while n > len {
            n /= 2;
        }
        if self.win.len() != n {
            let tau = std::f32::consts::TAU;
            self.win = (0..n)
                .map(|i| 0.5 - 0.5 * (tau * i as f32 / n as f32).cos())
                .collect();
            self.re = vec![0.0; n];
            self.im = vec![0.0; n];
        }
        let first = len - n;
        for i in 0..n {
            self.re[i] = pairs[first + i].0 * self.win[i];
            self.im[i] = 0.0;
        }
        cantus_dsp::spectrum::fft(&mut self.re, &mut self.im);
        // A full-scale sine on a bin reads 1: |X| · 2 / Σw, Σw = n/2 for Hann.
        let norm = 4.0 / n as f32;
        let bin_hz = sr / n as f32;
        let power = |k: usize| {
            let k = k.min(n / 2 - 1);
            (self.re[k] * self.re[k] + self.im[k] * self.im[k]) * norm * norm
        };
        let mut most = 0.0f32;
        for (i, d) in self.db.iter_mut().enumerate() {
            // Sixth-octave smoothing, as analysers draw it: the bins within a sixth of an
            // octave each side (never fewer than two and a half bins), weighted by a raised
            // cosine and summed in power. Hann spreads a sine over 1.5 bins of noise
            // bandwidth, so the sum over 1.5 reads a partial on the point at its own level
            // and the curve rises and falls between partials instead of stepping.
            let f = point_hz(i);
            let half = (f * (SIXTH - 1.0)).max(2.5 * bin_hz);
            let k0 = ((f - half) / bin_hz).floor().max(1.0) as usize;
            let k1 = ((f + half) / bin_hz).ceil() as usize;
            let mut sum = 0.0f32;
            for kk in k0..=k1.max(k0) {
                let x = (kk as f32 * bin_hz - f) / half;
                if x.abs() < 1.0 {
                    let w = 0.5 + 0.5 * (std::f32::consts::PI * x).cos();
                    sum += w * power(kk);
                }
            }
            let a = (sum / 1.5).sqrt();
            most = most.max(a);
            *d = (20.0 * a.max(1e-9).log10()).max(FLOOR_DB);
        }
        self.heard = 20.0 * most.max(1e-9).log10() > FLOOR_DB + 6.0;
        true
    }
}

/// The low end's readings and words as last drawn (tests read them).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Drawn {
    /// «G1»: the tuned note, and its frequency.
    pub tuned: String,
    pub tuned_hz: f32,
    /// The key field's words.
    pub key: String,
    /// «Tight now» and «Sub now», when the unit has run.
    pub tight_now: Option<f32>,
    pub sub_now: Option<f32>,
    /// The sub drawn on the low band: its frequency and its peak, dBFS.
    pub sub: Option<(f32, f32)>,
    /// The crossover's reading.
    pub xover: f32,
}

/// The low band's height for a level, board points over its base.
fn lift_of(db: f32) -> f32 {
    ((db - FLOOR_DB) / (TOP_DB - FLOOR_DB)).clamp(0.0, 1.0) * 52.0
}

/// Pitch class `pc`'s key on the octave: its rect (board) and whether it is black.
pub fn key_rect(pc: u8) -> (Rect, bool) {
    let (kx, ky, kw, kh) = KEYS;
    const WHITE: [Option<usize>; 12] = [
        Some(0),
        None,
        Some(1),
        None,
        Some(2),
        Some(3),
        None,
        Some(4),
        None,
        Some(5),
        None,
        Some(6),
    ];
    let pc = usize::from(pc % 12);
    match WHITE[pc] {
        Some(i) => (
            Rect::from_min_size(pos2(kx + i as f32 * kw, ky), egui::vec2(kw - 2.0, kh)),
            false,
        ),
        None => {
            // The white key it follows: C♯ after C (0), D♯ after D (1), F♯ after F (3)…
            let after = match pc {
                1 => 0,
                3 => 1,
                6 => 3,
                8 => 4,
                _ => 5,
            };
            let bx = kx + (after + 1) as f32 * kw - kw * 0.3 - 1.0;
            (
                Rect::from_min_size(pos2(bx, ky), egui::vec2(kw * 0.6, kh * 0.6)),
                true,
            )
        }
    }
}

/// What the panel paints: its plate, its words, the keyboard, the low band with the bass
/// heard, the sub and the crossover, the live readings.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &NitorInk,
    d: &Drawn,
    pic: &Picture,
    bass: &Bass,
    hot_handle: bool,
    buf: &mut String,
) {
    let k = m.k;
    let (x, y, w, h) = PANEL;
    plate(b, m, p, x, y, w, h);
    heading(b, s, m, p, x + 16.0, y + 22.0, w - 32.0, "nitor.card.low");
    let label = sans(11.0, p.label, Weight::Medium).caps(11.0 * 0.14);
    label.put(
        b,
        s,
        m,
        (x + 18.0, y + 52.0),
        130.0,
        Align2::LEFT_CENTER,
        Src::Key("face.nitor.tuned"),
    );
    let note = sans(30.0, p.gold_t, Weight::Medium);
    note.put(
        b,
        s,
        m,
        (x + 18.0, y + 84.0),
        90.0,
        Align2::LEFT_CENTER,
        Src::Str(&d.tuned),
    );
    let nw = super::sun::text_w(b, s, m, &note, Src::Str(&d.tuned));
    buf.clear();
    let _ = write!(buf, "{:.1} Hz", d.tuned_hz);
    Words::new(13.0, p.ink).mono().put(
        b,
        s,
        m,
        (x + 18.0 + nw + 6.0, y + 84.0),
        90.0,
        Align2::LEFT_CENTER,
        Src::Str(buf),
    );
    // The key field (its gestures are `ui`'s).
    let (fx0, fy, fw, fh) = KEY_FIELD;
    label.put(
        b,
        s,
        m,
        (fx0, y + 52.0),
        fw,
        Align2::LEFT_CENTER,
        Src::Key("fx.nitor.key"),
    );
    part::well(
        b,
        m.r(fx0, fy, fw, fh),
        4.0 * k,
        p.well,
        p.well_edge,
        p.white,
        k,
    );
    sans(11.0, p.ink, Weight::Medium).put(
        b,
        s,
        m,
        (fx0 + 10.0, fy + 17.5),
        fw - 30.0,
        Align2::LEFT_CENTER,
        Src::Str(&d.key),
    );
    let (cx, cy) = (fx0 + fw - 16.0, fy + 11.0);
    b.segment(m.p(cx, cy), m.p(cx + 4.0, cy + 4.0), 1.4 * k, p.dim, true);
    b.segment(
        m.p(cx + 4.0, cy + 4.0),
        m.p(cx + 8.0, cy),
        1.4 * k,
        p.dim,
        true,
    );
    // One octave: the tuned key lit, its name on it, and C's.
    let white = if p.light { p.white } else { p.key_white };
    let letter = sans(11.5, p.key_ink, Weight::SemiBold);
    for black in [false, true] {
        for pc in 0..12u8 {
            let (r, is_black) = key_rect(pc);
            if is_black != black {
                continue;
            }
            let rr = m.r(r.left(), r.top(), r.width(), r.height());
            let lit = pc == pic.tonic;
            let fill = match (lit, black) {
                (true, _) => p.gold,
                (false, false) => white,
                (false, true) => p.key_black,
            };
            b.rrect(rr, if black { 1.5 } else { 2.0 } * k, Fill::Solid(fill));
            if !black {
                b.rrect_stroke(rr, 2.0 * k, k, p.plate_edge);
            }
            if pc == 0 || lit {
                letter.put(
                    b,
                    s,
                    m,
                    (r.center().x, r.bottom() - 7.0),
                    r.width() + 4.0,
                    Align2::CENTER_CENTER,
                    Src::Str(crate::note_names::class(i32::from(pc))),
                );
            }
        }
    }
    label.put(
        b,
        s,
        m,
        (x + 18.0, y + 183.0),
        100.0,
        Align2::LEFT_CENTER,
        Src::Key("fx.nitor.submode"),
    );
    band(b, s, m, p, d, pic, bass, hot_handle, buf);
    // What the low end does now.
    let ry = y + h - 52.0;
    b.hline(
        m.p(x + 18.0, 0.0).x,
        m.p(x + w - 18.0, 0.0).x,
        b.snap_mid(m.p(0.0, ry - 12.0).y),
        k,
        p.rule,
    );
    let value = Words::new(12.0, p.ink).mono();
    for (i, (key, v, unit, ink)) in [
        ("nitor.d.tight", d.tight_now, " dB", p.ink),
        ("face.nitor.sub_now", d.sub_now, " dBFS", p.gold_t),
    ]
    .into_iter()
    .enumerate()
    {
        let yy = ry + 4.0 + 22.0 * i as f32;
        label.put(
            b,
            s,
            m,
            (x + 18.0, yy),
            150.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        buf.clear();
        match v {
            Some(v) if v < -0.05 => {
                let _ = write!(buf, "\u{2212}{:.1}{unit}", -v);
            }
            Some(v) => {
                let _ = write!(buf, "{:.1}{unit}", v.max(0.0));
            }
            None => buf.push('\u{2014}'),
        }
        let mut vw = value;
        vw.color = ink;
        vw.put(
            b,
            s,
            m,
            (x + w - 18.0, yy),
            120.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
    }
}

/// The low band: its axis, the bass heard, the sub now, the crossover's handle and chip.
#[allow(clippy::too_many_arguments)]
fn band(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &NitorInk,
    d: &Drawn,
    pic: &Picture,
    bass: &Bass,
    hot: bool,
    buf: &mut String,
) {
    let k = m.k;
    let (gx, gy, gw, gh) = BAND;
    b.rrect(m.r(gx, gy, gw, gh), 4.0 * k, Fill::Solid(p.glass));
    b.rrect_stroke(m.r(gx, gy, gw, gh), 4.0 * k, k, p.glass_edge);
    let base = gy + gh - 20.0;
    let axis = Words::new(11.0, p.g_dim).mono();
    buf.clear();
    let _ = write!(buf, "{:.0}", pic.tonic_hz);
    for (f, align) in [
        (BAND_LO, Align2::LEFT_CENTER),
        (pic.tonic_hz, Align2::CENTER_CENTER),
        (100.0, Align2::CENTER_CENTER),
        (BAND_HI, Align2::RIGHT_CENTER),
    ] {
        let xx = band_x(f);
        b.vline(
            b.snap_mid(m.p(xx, 0.0).x),
            m.p(0.0, gy + 6.0).y,
            m.p(0.0, base).y,
            k,
            p.g_grid,
        );
        let lab = match f {
            f if f == BAND_LO => "20",
            f if f == BAND_HI => "250 Hz",
            100.0 => "100",
            _ => buf.as_str(),
        };
        let at = match align {
            Align2::LEFT_CENTER => xx - 2.0,
            Align2::RIGHT_CENTER => xx + 2.0,
            _ => xx,
        };
        axis.put(b, s, m, (at, gy + gh - 6.0), 60.0, align, Src::Str(lab));
    }
    b.hline(
        m.p(gx + 6.0, 0.0).x,
        m.p(gx + gw - 6.0, 0.0).x,
        b.snap_mid(m.p(0.0, base).y),
        k,
        p.g_grid_hi,
    );
    let glow = super::glass::bloom(p);
    // The sub now: a gold body on its frequency, as high as its peak.
    if let Some((hz, db)) = d.sub {
        let top = lift_of(db);
        let mut pts = [Pos2::ZERO; 61];
        for (i, q) in pts.iter_mut().enumerate() {
            let f = BAND_LO * (BAND_HI / BAND_LO).powf(i as f32 / 60.0);
            let g = (-((f / hz).log2() / 0.16).powi(2)).exp();
            *q = m.p(band_x(f), base - top * g);
        }
        b.area(&pts, m.p(0.0, base).y, with_alpha(p.gold, 0.4));
        if glow > 0.0 {
            b.glow_polyline(
                &pts,
                1.4 * k,
                p.gold,
                with_alpha(p.gold, 0.3 * glow),
                2.2 * glow * k,
            );
        } else {
            b.polyline(&pts, 1.4 * k, p.gold);
        }
        // Its name beside it, over both curves where it stands (no line under a word).
        let (x1, x0) = (band_x(hz) - 10.0, band_x(hz) - 36.0);
        let mut over = top * (-((band_f(x1) / hz).log2() / 0.16).powi(2)).exp();
        if bass.heard {
            for (i, &db) in bass.db.iter().enumerate() {
                let x = band_x(point_hz(i));
                if (x0 - 4.0..=x1 + 4.0).contains(&x) {
                    over = over.max(lift_of(db));
                }
            }
        }
        let y = (base - over - 10.0).clamp(gy + 12.0, gy + 32.0);
        sans(11.0, p.gold, Weight::SemiBold).put(
            b,
            s,
            m,
            (x1, y),
            40.0,
            Align2::RIGHT_CENTER,
            Src::Key("fx.nitor.sub"),
        );
    }
    // The bass the unit hears.
    if bass.heard {
        let mut pts = [Pos2::ZERO; POINTS];
        for (i, q) in pts.iter_mut().enumerate() {
            *q = m.p(band_x(point_hz(i)), base - lift_of(bass.db[i]));
        }
        b.polyline(&pts, 1.2 * k, with_alpha(p.g_ink, 0.7));
    }
    // The crossover: what lies over it shaded, a dashed line, the handle.
    let xo = band_x(d.xover);
    b.rect(
        m.r(xo, gy + 4.0, band_x(BAND_HI) - xo, base - gy - 4.0),
        Fill::Solid(with_alpha(p.white, 0.04)),
    );
    b.dashed(
        &[m.p(xo, gy + 4.0), m.p(xo, base)],
        1.4 * k,
        p.rose,
        3.0 * k,
        3.0 * k,
    );
    // Its reading on a chip where the bass has fallen away, a rose leader from the handle.
    let cw = 62.0;
    let right = d.xover <= 118.0;
    let cx0 = if right { band_x(132.0) } else { xo - 10.0 - cw };
    let (l0, l1) = if right {
        (xo + 5.0, cx0)
    } else {
        (cx0 + cw, xo - 5.0)
    };
    b.segment(
        m.p(l0, gy + 14.0),
        m.p(l1, gy + 14.0),
        1.2 * k,
        p.rose,
        false,
    );
    let chip = m.r(cx0, gy + 5.0, cw, 36.0);
    b.rrect(chip, 3.0 * k, Fill::Solid(p.chip));
    b.rrect_stroke(chip, 3.0 * k, k, p.g_grid_hi);
    sans(11.0, p.g_dim, Weight::SemiBold).caps(11.0 * 0.06).put(
        b,
        s,
        m,
        (cx0 + cw * 0.5, gy + 19.0),
        cw,
        Align2::CENTER_CENTER,
        Src::Key("face.nitor.up_to"),
    );
    buf.clear();
    let _ = write!(buf, "{:.0} Hz", d.xover);
    Words::new(11.5, p.g_ink).mono().put(
        b,
        s,
        m,
        (cx0 + cw * 0.5, gy + 35.0),
        cw,
        Align2::CENTER_CENTER,
        Src::Str(buf),
    );
    let hc = m.p(xo, gy + 14.0);
    if hot && glow > 0.0 {
        crate::kit::light::glow(b, hc, 10.0 * k, p.rose, 0.5 * glow);
    }
    b.circle(hc, if hot { 6.0 } else { 5.0 } * k, Fill::Solid(p.glass));
    b.circle_stroke(hc, if hot { 6.0 } else { 5.0 } * k, 2.0 * k, p.rose);
    Words::new(11.0, with_alpha(p.g_ink, 0.85))
        .weight(Weight::Medium)
        .put(
            b,
            s,
            m,
            (gx + 10.0, gy + 18.0),
            60.0,
            Align2::LEFT_CENTER,
            Src::Key("face.nitor.bass"),
        );
}

/// The key's words: «The song's · G» (or «The song's» with no song key), or the key of its
/// own.
pub fn key_words(key: f32, song: Option<u8>, out: &mut String) {
    out.clear();
    let i = key.round().clamp(0.0, 12.0) as usize;
    // The song's key in the field's own short words (the list keeps the menu's).
    out.push_str(frame::tr(if i == 0 {
        "face.nitor.song_key"
    } else {
        super::KEYS[i]
    }));
    if i == 0 {
        if let Some(t) = song {
            out.push_str(" \u{b7} ");
            out.push_str(crate::note_names::class(i32::from(t)));
        }
    }
}

/// The panel's gestures: the key field and its list, the keyboard, «Sub follows»' pills,
/// the crossover's handle. Returns whether the handle is under the pointer or held.
#[allow(clippy::too_many_arguments)]
pub(super) fn ui(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &NitorInk,
    hits: &mut Hits,
) -> bool {
    // The key field: a click opens the list of every key; right-click learns it.
    let (fx0, fy, fw, fh) = KEY_FIELD;
    let field = m.r(fx0, fy, fw, fh);
    hits.key_field = field;
    let id = ui.id().with("nitor-key-field");
    let resp = ui.interact(field, id, Sense::click());
    let name = frame::tr("fx.nitor.key");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, true, name));
    let learnt = controls::stepped_offer(ui, s, host, "key", name, &resp);
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
    if resp.clicked() && !learnt {
        open = !open;
        ui.data_mut(|d| d.insert_temp(open_id, open));
    }
    let st = State::of(&resp, open);
    if st.hovered || st.focused || open {
        with_brush(ui.painter(), |b| {
            if st.hovered || open {
                b.rrect_stroke(field, 4.0 * m.k, m.k, with_alpha(p.acc, 0.7));
            }
            if st.focused {
                crate::kit::focus_ring(b, field, 4.0 * m.k, s);
            }
        });
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, frame::tr("face.nitor.key_tip"), Caps::NONE);
    }
    if open {
        let now = host.spec().get("key").round().clamp(0.0, 12.0) as usize;
        let items: Vec<crate::kit::menu::Item<'_>> = super::KEYS
            .iter()
            .enumerate()
            .map(|(i, key)| frame::radio(Src::Key(key), i == now))
            .collect();
        let at = controls::Anchor {
            at: field.left_bottom(),
            field,
        };
        if let Some(i) = controls::list(ui, s, id, at, fw, &items) {
            if i != now {
                host.set("key", i as f32, None);
            }
        }
    }
    // The keyboard: a key tunes the low end to it (a key of its own); the black keys lie
    // over the white ones, so they answer first.
    let tip = frame::tr("face.nitor.keys_tip");
    for black in [false, true] {
        for pc in 0..12u8 {
            let (r, is_black) = key_rect(pc);
            if is_black != black {
                continue;
            }
            let rr = m.r(r.left(), r.top(), r.width(), r.height());
            hits.keys[usize::from(pc)] = rr;
            let resp = ui.interact(rr, ui.id().with(("nitor-key", pc)), Sense::click());
            if resp.hovered() {
                hint::set_text(
                    ui.ctx(),
                    crate::note_names::class(i32::from(pc)),
                    tip,
                    Caps::NONE,
                );
                with_brush(ui.painter(), |b| {
                    b.rrect_stroke(rr, 2.0 * m.k, 1.4 * m.k, p.acc);
                });
            }
            if resp.clicked() {
                let to = f32::from(pc) + 1.0;
                if host.spec().get("key").round() != to {
                    host.set("key", to, None);
                }
            }
        }
    }
    // «Sub follows»: the bass an octave down, or the tonic.
    super::sun::pills(
        host,
        ui,
        s,
        m,
        p,
        SUB_PILLS,
        "submode",
        ["nitor.s.octave", "nitor.s.tonic"],
        ["face.nitor.octave_tip", "face.nitor.tonic_tip"],
        &mut hits.sub_pills,
    );
    handle(host, ui, s, m, hits)
}

/// The crossover's handle: dragged along the band (Shift finer), one undo a drag; a
/// double-click puts 100 Hz back; the arrows step it by a hertz; right-click learns it.
fn handle(host: &mut dyn FxHost, ui: &mut egui::Ui, s: &Style, m: &Map, hits: &mut Hits) -> bool {
    let (_, gy, _, gh) = BAND;
    let spec = host.spec();
    let Some(info) = spec.param("xover") else {
        return false;
    };
    let (min, max, default) = (info.min, info.max, info.default);
    let now = spec.get("xover").clamp(min, max);
    let xo = band_x(now);
    let r = m.r(xo - 9.0, gy + 2.0, 18.0, gh - 22.0);
    hits.handle = r;
    let resp = ui.interact(r, ui.id().with("nitor-xover"), Sense::click_and_drag());
    let name = frame::tr("fx.nitor.xover");
    resp.widget_info(|| egui::WidgetInfo::slider(true, f64::from(now), name));
    let learnt = controls::stepped_offer(ui, s, host, "xover", name, &resp);
    let fine = if ui.input(|i| i.modifiers.shift) {
        0.1
    } else {
        1.0
    };
    let mut v = now;
    if resp.dragged() && !learnt {
        let dx = resp.drag_delta().x / m.k.max(1e-3);
        v = band_f(xo + dx * fine);
    }
    if resp.has_focus() {
        let step = ui.input(|i| {
            i32::from(i.key_pressed(egui::Key::ArrowUp) || i.key_pressed(egui::Key::ArrowRight))
                - i32::from(
                    i.key_pressed(egui::Key::ArrowDown) || i.key_pressed(egui::Key::ArrowLeft),
                )
        });
        v += step as f32;
    }
    if resp.double_clicked() {
        v = default;
    }
    let v = v.clamp(min, max);
    if (v - now).abs() > 1e-3 {
        host.set("xover", v, Some("xover"));
        if !resp.dragged() {
            host.end_gesture();
        }
    }
    if resp.drag_stopped() {
        host.end_gesture();
    }
    let hot = resp.hovered() || resp.dragged();
    if hot {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
        hint::set_text(
            ui.ctx(),
            name,
            frame::tr("face.nitor.handle_tip"),
            Caps::NONE,
        );
    }
    if resp.has_focus() {
        with_brush(ui.painter(), |b| {
            crate::kit::focus_ring(b, r, 4.0 * m.k, s);
        });
    }
    hot
}
