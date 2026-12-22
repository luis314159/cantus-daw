//! Tonsor as **a blade** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces/tonsor-A-aprobada.png`, polished in `tonsor-pulido.jpg`): the level
//! is the picture — what reaches the blade (a faint grey body), what leaves it (orange) and
//! what it took (red), scrolling, under the ceiling you drag; the curve in its own box with
//! the numbers under it; meters for in, out and the cut; and on the carbon below, three
//! printed legend boxes — Input, Shape, Output — with capped knobs and bat toggles.
//!
//! The scope draws the level per block, as the engine reports it (`tel::IN_PEAK`, the
//! reduction): the readout «Cut now» and the red in the scope are the same numbers. When no
//! audio flows nothing is added and nothing moves (ADR 0192).

use super::super::board::{self as bd, Map, Readout, Words};
use super::super::host::FxHost;
use super::super::{controls, frame};
use super::{transfer, CURVE_KEYS, CURVE_TIPS};
use crate::kit::board::{self as part, BatInk, CapInk};
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{TonsorInk, TonsorPal, TONSOR_ROOMS};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_dsp::math::{db_to_gain, log10};
use cantus_dsp::tonsor::{tel, TonsorSettings};
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense};
use std::collections::VecDeque;
use std::fmt::Write as _;

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    pub drive: Rect,
    pub knee: Rect,
    pub ceil: Rect,
    pub out: Rect,
    /// The gain match bat: the toggle's whole place.
    pub matched: Rect,
    /// The curve's three places, Hard, Soft, Analog.
    pub curves: [Rect; 3],
    pub true_peak: Rect,
    pub os: Rect,
    /// The ceiling's handle on the scope.
    pub handle: Rect,
    pub scope: Rect,
    /// r51 (ADR 0195): the «Δ Listen to difference» key.
    pub delta: Rect,
    /// The group the Δ key sits in (a test holds the key inside it).
    pub delta_box: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            drive: n,
            knee: n,
            ceil: n,
            out: n,
            matched: n,
            delta: n,
            delta_box: n,
            curves: [n; 3],
            true_peak: n,
            os: n,
            handle: n,
            scope: n,
        }
    }
}

/// The level at the blade, one point per block the engine reported: the peak reaching it
/// (after the drive, dBFS) and what it took off (dB ≥ 0). A ring that never grows.
#[derive(Debug)]
pub struct Envelope {
    points: [(f32, f32); Envelope::N],
    at: usize,
    len: usize,
    last_block: f32,
}

impl Default for Envelope {
    fn default() -> Self {
        Envelope {
            points: [(-120.0, 0.0); Envelope::N],
            at: 0,
            len: 0,
            last_block: -1.0,
        }
    }
}

impl Envelope {
    /// Points across the scope.
    pub const N: usize = 330;

    /// What the telemetry says now, kept when it is new (its block count moved).
    pub fn push(&mut self, tel: &[f32; 64]) {
        let block = tel[tel::BLOCKS];
        if block == self.last_block || (block <= 0.0 && tel[tel::SAMPLES] <= 0.0) {
            return;
        }
        self.last_block = block;
        let cut = tel[tel::REDUCTION].max(tel[tel::GUARD]).max(0.0);
        self.points[self.at] = (tel[tel::IN_PEAK], cut);
        self.at = (self.at + 1) % Self::N;
        self.len = (self.len + 1).min(Self::N);
    }

    /// The points from the oldest to the newest.
    pub fn iter(&self) -> impl Iterator<Item = (f32, f32)> + '_ {
        let start = (self.at + Self::N - self.len) % Self::N;
        (0..self.len).map(move |i| self.points[(start + i) % Self::N])
    }

    /// The newest point.
    pub fn now(&self) -> Option<(f32, f32)> {
        (self.len > 0).then(|| self.points[(self.at + Self::N - 1) % Self::N])
    }
}

/// What the blade remembers between frames.
#[derive(Debug, Default)]
pub struct Blade {
    pub hits: Hits,
    pub envelope: Envelope,
    /// The scope's picture of the sound, from the analyser's pairs (r51 review).
    pub wave: Wave,
    buf: String,
}

/// Points across the scope, and the samples each stands for: 256 × 64 = the analyser's
/// 16 384 pairs, a third of a second at 48 kHz.
const WAVE: usize = 256;
const PER: usize = 64;

/// The scope's columns: the driven input's highest and lowest, the output's (matched back to
/// the input), per `PER` samples, the newest last. Refilled each frame from the pairs, in
/// place: no allocation.
#[derive(Clone, Debug)]
pub struct Wave {
    cols: [[f32; 4]; WAVE],
    /// Columns filled (the newest `n` at the end).
    n: usize,
}

impl Default for Wave {
    fn default() -> Self {
        Wave {
            cols: [[0.0; 4]; WAVE],
            n: 0,
        }
    }
}

impl Wave {
    /// From the analyser's (input, output) pairs, oldest first: `latency` samples taken out
    /// of the output, `drive` applied to the input, `post` divided out of the output.
    pub fn fill(&mut self, pairs: &VecDeque<(f32, f32)>, latency: usize, drive: f32, post: f32) {
        let have = pairs.len().saturating_sub(latency);
        let n = (have / PER).min(WAVE);
        self.n = n;
        if n == 0 {
            return;
        }
        let inv = if post.abs() > 1e-6 { 1.0 / post } else { 1.0 };
        // Output sample `o` heard input sample `o - latency`; the newest output is the last.
        let first = pairs.len() - n * PER;
        for c in 0..n {
            let mut col = [f32::MIN, f32::MAX, f32::MIN, f32::MAX];
            for j in 0..PER {
                let o = first + c * PER + j;
                let i = o - latency;
                let x = pairs.get(i).map_or(0.0, |v| v.0) * drive;
                let yv = pairs.get(o).map_or(0.0, |v| v.1) * inv;
                col[0] = col[0].max(x);
                col[1] = col[1].min(x);
                col[2] = col[2].max(yv);
                col[3] = col[3].min(yv);
            }
            self.cols[WAVE - n + c] = col;
        }
    }
}

/// The scope on the board, its centre line and its full scale (0 dBFS), in points.
const SCOPE: (f32, f32, f32, f32) = (24.0, 56.0, 668.0, 316.0);
const CY: f32 = 56.0 + 158.0 + 6.0;
const FULL: f32 = 158.0 * 0.56;
/// The curve's box.
const BOX: (f32, f32, f32) = (702.0, 56.0, 174.0);
const BOX_H: f32 = 190.0;
/// The curve box's range, dBFS, in and out.
const SPAN: (f32, f32) = (-24.0, 6.0);
/// The controls' row's top.
const Y0: f32 = 394.0;
/// The oversampling keys' left end (polish: 26 points further right than built, so the
/// row's name — «Sobremuestreo» in Spanish — is whole beside them).
const OS_X: f32 = 446.0;

/// Everything the blade draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    ts: &TonsorSettings,
    sr: f32,
) {
    let m = Map::window(body);
    let s = super::super::modfx::body(s).scaled(m.k);
    let p = TonsorPal::pick(&TONSOR_ROOMS, &crate::kit::tokens::current());
    let [(share, _), (_, overs), _] = st.rates.over(f64::from(sr), sr);
    let ball = st.ball;
    {
        let gain = |db: f32| if db == 0.0 { 1.0 } else { db_to_gain(db) };
        let back = if ts.match_gain { -ts.drive_db } else { 0.0 };
        let latency = tel[tel::LATENCY].max(0.0) as usize;
        st.blade.wave.fill(
            host.pairs(),
            latency,
            gain(ts.drive_db),
            gain(ts.out_db + back),
        );
    }
    let blade = &mut st.blade;
    blade.hits.scope = m.r(SCOPE.0, SCOPE.1, SCOPE.2, SCOPE.3);
    st.transfer = Some(blade.hits.scope);
    with_brush(&ui.painter_at(body), |b| {
        b.rect(
            b.snap_rect(body),
            Fill::Solid(mix(p.carbon0, p.carbon1, 0.5)),
        );
        // The weave: a breath on the dark rooms, a whisper on Paper (the board's linen).
        let weave = if p.light { 0.08 } else { p.carbon_a * 3.0 };
        textures::lay(b, body, Tile::Carbon, p.white, weave);
        card(b, &m, &p, m.r(14.0, 46.0, 972.0, 336.0));
        scope(b, &s, &m, &p, ts, &blade.wave);
        if ts.delta {
            bd::delta_badge(
                b,
                &s,
                &m,
                (684.0, 62.0),
                196.0,
                mix(p.red, p.black, 0.78),
                p.red,
                mix(p.red, p.white, 0.82),
                "face.tonsor.delta_badge",
            );
        }
        curve_box(b, &s, &m, &p, ts, ball);
        stats(
            b,
            &s,
            &m,
            &p,
            &blade.envelope,
            share,
            overs,
            tel,
            &mut blade.buf,
        );
        meters(b, &s, &m, &p, tel, &blade.envelope);
    });
    ceiling(host, ui, &s, &m, &p, ts, &mut blade.hits, &mut blade.buf);
    boxes(host, ui, &s, &m, &p, ts, &mut blade.hits);
}

/// The raised card the displays sit in.
fn card(b: &mut Brush, m: &Map, p: &TonsorInk, r: Rect) {
    let k = m.k;
    let radius = 6.0 * k;
    b.rrect(
        r.translate(vec2(0.0, 1.5 * k)),
        radius,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    b.rrect(
        r,
        radius,
        Fill::V(mix(p.card, p.white, 0.04), mix(p.card, p.black, 0.08)),
    );
    b.rrect_stroke(r, radius, k, p.edge);
    b.hline(
        r.left() + radius,
        r.right() - radius,
        r.top() + 0.8 * k,
        0.8 * k,
        with_alpha(p.white, 0.07),
    );
}

/// A level in dBFS as a height on the scope, in points from its centre line.
fn height(db: f32) -> f32 {
    (db_to_gain(db.clamp(-120.0, 12.0)) * FULL).min(FULL * 1.35)
}

/// The board's x of a screen x.
fn bx(m: &Map, x: f32) -> f32 {
    (x - m.p(0.0, 0.0).x) / m.k
}

/// The scope: the grid on the dB marks, the level at the blade over the last few seconds
/// (in, out and what was taken between them), the ceiling's two lines and the legend.
fn scope(b: &mut Brush, s: &Style, m: &Map, p: &TonsorInk, ts: &TonsorSettings, sound: &Wave) {
    let k = m.k;
    let (sx, sy, sw, sh) = SCOPE;
    let r = m.r(sx, sy, sw, sh);
    b.rrect(r, 4.0 * k, Fill::Solid(p.scope));
    let left = m.p(sx + 40.0, 0.0).x;
    for i in 1..10 {
        let x = m.p(sx + 40.0 + (sw - 40.0) * i as f32 / 10.0, 0.0).x;
        b.vline(x, r.top(), r.bottom(), k, p.grat);
    }
    let y = |v: f32| m.p(0.0, CY - v).y;
    for v in [1.0, 0.5, 0.25] {
        for sign in [1.0, -1.0] {
            b.hline(left, r.right(), y(sign * v * FULL), k, p.grat);
        }
    }
    b.hline(left, r.right(), y(0.0), 1.2 * k, p.grat_hi);
    // The sound: the newest at the right edge, a point per `PER` samples — the highest and
    // the lowest of the driven input and of the output there, joined by lines (r51 review:
    // a point per block read as stairs). The output is matched back to the input: the
    // latency taken out, the output gain divided away, so what is taken off is the gap.
    let n = sound.n;
    if n > 1 {
        let (x0, x1) = (sx + 44.0, sx + sw - 8.0);
        let step = (x1 - x0) / (WAVE - 1) as f32;
        let mut top_in = [Pos2::ZERO; WAVE];
        let mut bot_in = [Pos2::ZERO; WAVE];
        let mut top_out = [Pos2::ZERO; WAVE];
        let mut bot_out = [Pos2::ZERO; WAVE];
        let lim = 1.35;
        for i in 0..n {
            let x = m.p(x1 - (n - 1 - i) as f32 * step, 0.0).x;
            let [hi, lo, oh, ol] = sound.cols[WAVE - n + i];
            top_in[i] = pos2(x, y(hi.clamp(0.0, lim) * FULL));
            bot_in[i] = pos2(x, y(lo.clamp(-lim, 0.0) * FULL));
            top_out[i] = pos2(x, y(oh.clamp(0.0, lim) * FULL));
            bot_out[i] = pos2(x, y(ol.clamp(-lim, 0.0) * FULL));
        }
        b.between(&top_in[..n], &bot_in[..n], with_alpha(p.in_fill, 0.3));
        b.between(&top_in[..n], &top_out[..n], with_alpha(p.red, 0.7));
        b.between(&bot_out[..n], &bot_in[..n], with_alpha(p.red, 0.7));
        b.polyline(&top_in[..n], k, with_alpha(p.in_fill, 0.75));
        b.polyline(&bot_in[..n], k, with_alpha(p.in_fill, 0.75));
        b.polyline(&top_out[..n], 1.6 * k, p.acc_d);
        b.polyline(&bot_out[..n], 1.6 * k, p.acc_d);
    }
    // The ceiling, both sides of the centre.
    let c = height(ts.ceiling_db.min(0.0));
    for sign in [1.0, -1.0] {
        let yy = y(sign * c);
        let pts = [pos2(left, yy), pos2(r.right() - 4.0 * k, yy)];
        b.dashed(&pts, 1.2 * k, p.ceil, 6.0 * k, 4.0 * k);
    }
    // The dB marks only where they mean something: full scale on both sides, −∞ at the
    // centre (the grid between is the rest of the scale, unlabelled).
    let axis = Words::new(9.5, p.axis).mono();
    for (word, v) in [("0 dB", 1.0), ("\u{2212}\u{221e}", 0.0), ("0 dB", -1.0)] {
        let at = (sx + 36.0, CY - v * FULL + 3.5);
        axis.put(b, s, m, at, 36.0, Align2::RIGHT_CENTER, Src::Str(word));
    }
    // The legend: a swatch for each thing drawn.
    let (lx, ly) = (sx + 46.0, sy + 8.0);
    let words = Words::new(10.5, p.scope_ink).weight(Weight::Medium);
    let sw_in = m.r(lx, ly, 14.0, 10.0);
    b.rrect(sw_in, k, Fill::Solid(with_alpha(p.in_fill, 0.6)));
    b.rrect_stroke(sw_in, k, k, p.in_fill);
    let a = words.put(
        b,
        s,
        m,
        (lx + 20.0, ly + 9.0),
        90.0,
        Align2::LEFT_CENTER,
        Src::Key("face.tonsor.in"),
    );
    let x = bx(m, a.right()) + 12.0;
    b.segment(
        m.p(x, ly + 5.0),
        m.p(x + 16.0, ly + 5.0),
        2.0 * k,
        p.acc_d,
        false,
    );
    let a = words.put(
        b,
        s,
        m,
        (x + 22.0, ly + 9.0),
        90.0,
        Align2::LEFT_CENTER,
        Src::Key("face.tonsor.out"),
    );
    let x = bx(m, a.right()) + 12.0;
    b.rrect(
        m.r(x, ly, 14.0, 10.0),
        k,
        Fill::Solid(with_alpha(p.red, 0.75)),
    );
    words.put(
        b,
        s,
        m,
        (x + 20.0, ly + 9.0),
        140.0,
        Align2::LEFT_CENTER,
        Src::Key("face.tonsor.taken"),
    );
}

/// The curve in its own box: input against output in dBFS (ticks every 12 dB, the unity
/// line dashed), the curve as the DSP shapes a sample, and the dot where the input is now.
fn curve_box(b: &mut Brush, s: &Style, m: &Map, p: &TonsorInk, ts: &TonsorSettings, ball: f32) {
    let k = m.k;
    let (x, y, w) = BOX;
    b.rrect(m.r(x, y, w, BOX_H), 4.0 * k, Fill::Solid(p.scope));
    let head = Words::label(9.5, p.scope_dim).caps(0.95);
    head.put(
        b,
        s,
        m,
        (x + 10.0, y + 18.0),
        70.0,
        Align2::LEFT_CENTER,
        Src::Key("fx.tonsor.curve"),
    );
    let mut buf = String::new();
    let _ = write!(
        buf,
        "{} \u{b7} {} {:.0} dB",
        frame::tr(CURVE_KEYS[ts.curve as usize]),
        frame::tr("fx.tonsor.knee"),
        ts.knee_db
    );
    let small = Words::new(9.5, p.scope_dim).weight(Weight::Medium);
    small.put(
        b,
        s,
        m,
        (x + w - 10.0, y + 18.0),
        110.0,
        Align2::RIGHT_CENTER,
        Src::Str(&buf),
    );
    // The plot: input across, output up, both SPAN.
    let (px, py, pw) = (x + 32.0, y + 30.0, w - 44.0);
    let (lo, hi) = SPAN;
    let fx = |db: f32| px + pw * (db - lo) / (hi - lo);
    let fy = |db: f32| py + pw - pw * (db.clamp(lo, hi) - lo) / (hi - lo);
    for db in [-18.0f32, -12.0, -6.0, 0.0] {
        b.vline(
            m.p(fx(db), 0.0).x,
            m.p(0.0, py).y,
            m.p(0.0, py + pw).y,
            k,
            p.grat,
        );
        b.hline(
            m.p(px, 0.0).x,
            m.p(px + pw, 0.0).x,
            m.p(0.0, fy(db)).y,
            k,
            p.grat,
        );
    }
    b.rrect_stroke(m.r(px, py, pw, pw), 0.0, k, p.grat_hi);
    let unity = [m.p(fx(lo), fy(lo)), m.p(fx(hi), fy(hi))];
    b.dashed(&unity, k, p.diag, 3.0 * k, 3.0 * k);
    // The ticks' numbers: every 12 dB, in under the plot, out at its left.
    let tick = Words::new(9.0, p.axis).mono();
    for db in [-24.0f32, -12.0, 0.0] {
        buf.clear();
        if db < 0.0 {
            let _ = write!(buf, "\u{2212}{:.0}", -db);
        } else {
            buf.push('0');
        }
        tick.put(
            b,
            s,
            m,
            (fx(db), py + pw + 12.0),
            30.0,
            Align2::CENTER_CENTER,
            Src::Str(&buf),
        );
        tick.put(
            b,
            s,
            m,
            (px - 4.0, fy(db) + 3.0),
            28.0,
            Align2::RIGHT_CENTER,
            Src::Str(&buf),
        );
    }
    const N: usize = 61;
    let mut pts = [Pos2::ZERO; N];
    for (i, q) in pts.iter_mut().enumerate() {
        let db = lo + (hi - lo) * i as f32 / (N - 1) as f32;
        *q = m.p(fx(db), fy(transfer(ts, db)));
    }
    b.polyline(&pts, 1.8 * k, p.acc_d);
    if ball > lo && ball.is_finite() {
        let at = m.p(fx(ball.min(hi)), fy(transfer(ts, ball.min(hi))));
        b.dot(at, 3.5 * k, p.white);
    }
}

/// The numbers under the curve's box, on the card: what the blade cuts now (the scope's
/// newest point), the share of samples it changed, the overs a second, the guard.
#[allow(clippy::too_many_arguments)]
fn stats(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TonsorInk,
    env: &Envelope,
    share: f32,
    overs: f32,
    tel: &[f32; 64],
    buf: &mut String,
) {
    let (x, _, w) = BOX;
    let cut = env.now().map(|(_, c)| c);
    let guard = tel[tel::GUARD].max(0.0);
    let dash = "\u{2014}";
    for i in 0..4 {
        let yy = 266.0 + i as f32 * 28.0;
        buf.clear();
        let (key, hot) = match i {
            0 => {
                match cut {
                    Some(c) => {
                        let _ = write!(buf, "{c:.1} dB");
                    }
                    None => buf.push_str(dash),
                }
                ("face.tonsor.cut_now", cut.is_some_and(|c| c > 0.05))
            }
            1 => {
                let _ = write!(buf, "{:.1} %", share * 100.0);
                ("tonsor.m.clipped", false)
            }
            2 => {
                let _ = write!(buf, "{overs:.0} {}", frame::tr("tonsor.m.per_second"));
                ("tonsor.m.overs", false)
            }
            _ => {
                let _ = write!(buf, "{guard:.2} dB");
                ("tonsor.m.guard", false)
            }
        };
        let word = Words::label(9.5, p.dim).caps(0.76);
        word.put(
            b,
            s,
            m,
            (x + 2.0, yy),
            96.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        let value = Words::new(12.0, if hot { p.red_t } else { p.ink }).mono();
        value.put(
            b,
            s,
            m,
            (x + w - 2.0, yy),
            90.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
        if i < 3 {
            let line = with_alpha(p.legend, 0.3);
            b.hline(
                m.p(x, 0.0).x,
                m.p(x + w, 0.0).x,
                m.p(0.0, yy + 11.0).y,
                0.8 * m.k,
                line,
            );
        }
    }
}

/// A level in dBFS as a meter's fill: −42 dBFS empty, +3 full.
fn fill_of(db: f32) -> f32 {
    ((db + 42.0) / 45.0).clamp(0.0, 1.0)
}

/// The meters at the right: in (at the blade), out, and the cut filling down from the top.
fn meters(b: &mut Brush, s: &Style, m: &Map, p: &TonsorInk, tel: &[f32; 64], env: &Envelope) {
    let k = m.k;
    // Polish: the three meters spread to the card's inner margin, the cut one a step apart,
    // so their names («Ent.», «Sal.», «Corte») stand apart in every language.
    let xs = [884.0, 913.0, 950.0];
    let live = env.len > 0;
    let (inl, outl) = if live {
        (fill_of(tel[tel::IN_PEAK]), fill_of(tel[tel::OUT_PEAK]))
    } else {
        (0.0, 0.0)
    };
    let seg = |b: &mut Brush, x: f32, level: f32, lit| {
        let r = m.r(x, 64.0, 22.0, 282.0);
        part::meter(b, r, level, 30, 3, lit, p.red, p.meter_off, p.meter_bg, k);
    };
    seg(b, xs[0], inl, p.meter_in);
    seg(b, xs[1], outl, p.acc_d);
    let r = m.r(xs[2], 64.0, 22.0, 282.0);
    b.rrect(r, 2.0 * k, Fill::Solid(p.meter_bg));
    let cut = env.now().map_or(0.0, |(_, c)| c);
    let h = (cut / 24.0).clamp(0.0, 1.0) * (r.height() - 3.0 * k);
    if h > 0.5 {
        let bar = Rect::from_min_size(
            pos2(r.left() + 1.5 * k, r.top() + 1.5 * k),
            vec2(r.width() - 3.0 * k, h),
        );
        b.rrect(bar, k, Fill::Solid(with_alpha(p.red, 0.85)));
    }
    let lab = Words::label(9.5, p.label).caps(0.4);
    for (i, key) in ["face.tonsor.m_in", "face.tonsor.m_out", "face.tonsor.m_cut"]
        .into_iter()
        .enumerate()
    {
        let cx = xs[i] + 11.0;
        lab.put(
            b,
            s,
            m,
            (cx, 360.0),
            40.0,
            Align2::CENTER_CENTER,
            Src::Key(key),
        );
    }
}

/// The ceiling's handle on the scope: its tag (name and value), and a drag up or down that
/// sets the ceiling — one undo step per drag.
#[allow(clippy::too_many_arguments)]
fn ceiling(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TonsorInk,
    ts: &TonsorSettings,
    hits: &mut Hits,
    buf: &mut String,
) {
    let k = m.k;
    let (sx, _, sw, _) = SCOPE;
    let ceil = ts.ceiling_db.min(0.0);
    let yy = CY - height(ceil);
    let line = m.r(sx + 40.0, yy - 7.0, sw - 44.0, 14.0);
    let tag = m.r(sx + sw - 150.0, yy - 22.0, 140.0, 18.0);
    let grab = line.union(tag);
    hits.handle = m.r(sx + sw - 16.0, yy - 8.0, 16.0, 16.0);
    let resp = ui.interact(
        grab,
        ui.id().with("tonsor-ceiling"),
        Sense::click_and_drag(),
    );
    let name = frame::tr("fx.tonsor.ceil");
    resp.widget_info(|| egui::WidgetInfo::slider(true, f64::from(ceil), name));
    if resp.dragged() {
        if let Some(at) = resp.interact_pointer_pos() {
            let v = ((m.p(0.0, CY).y - at.y) / m.s(FULL)).clamp(0.063, 1.0);
            let db = (20.0 * log10(v)).clamp(-24.0, 0.0);
            let db = (db * 10.0).round() / 10.0;
            if (db - ceil).abs() > 1e-4 {
                host.set("ceil", db, Some("ceil"));
            }
        }
    }
    if resp.drag_stopped() {
        host.end_gesture();
    }
    if resp.double_clicked() {
        host.set("ceil", 0.0, None);
    }
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
        hint::set_text(
            ui.ctx(),
            name,
            frame::tr("face.tonsor.ceil_tip"),
            Caps::NONE,
        );
    }
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        b.rrect(tag, 3.0 * k, Fill::Solid(p.tag));
        if st.hovered || st.active {
            b.rrect_stroke(tag, 3.0 * k, k, p.ceil);
        }
        let word = Words::label(9.5, p.scope_dim).caps(0.76);
        let at = (sx + sw - 144.0, yy - 9.0);
        word.put(
            b,
            s,
            m,
            at,
            64.0,
            Align2::LEFT_CENTER,
            Src::Key("fx.tonsor.ceil"),
        );
        buf.clear();
        let unit = if ts.true_peak { "dBTP" } else { "dBFS" };
        if ceil < -0.05 {
            let _ = write!(buf, "\u{2212}{:.1} {unit}", -ceil);
        } else {
            let _ = write!(buf, "0.0 {unit}");
        }
        let value = Words::new(11.0, p.tag_ink).mono();
        value.put(
            b,
            s,
            m,
            (sx + sw - 16.0, yy - 9.0),
            80.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
        let c = m.p(sx + sw - 8.0, yy);
        b.circle(c, 6.5 * k, Fill::Solid(p.scope));
        b.circle(c, 5.0 * k, Fill::Solid(p.ceil));
        if st.focused {
            crate::kit::focus_ring(b, tag, 3.0 * k, s);
        }
    });
}

/// A capped knob's well, at its cell's foot.
fn cap_value(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.width() / 100.0;
    let w = if rect.height() / kk > 130.0 {
        76.0
    } else {
        62.0
    };
    Rect::from_min_size(
        pos2(rect.center().x - w * 0.5 * kk, rect.bottom() - 21.0 * kk),
        vec2(w, 21.0) * kk,
    )
}

/// A capped knob drawn as the board draws it: its printed name, the knob, its readout.
#[allow(clippy::too_many_arguments)]
fn cap_cell(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    p: &TonsorInk,
    m: &Map,
    label: &'static str,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let kk = rect.width() / 100.0;
    let r = (rect.height() / kk - 67.0) * 0.5;
    let c = pos2(rect.center().x, rect.top() + (30.0 + r) * kk);
    let ink = if st.disabled { p.dim } else { p.label };
    let top = Rect::from_min_size(rect.min, vec2(rect.width(), 20.0 * kk));
    let size = if r > 30.0 { 11.0 } else { 10.0 };
    Words::label(size, ink).caps(size * 0.14).put_in(
        b,
        s,
        m.tk,
        top,
        egui::Align::Center,
        Src::Key(label),
    );
    let from = if (kl.default - 0.5).abs() < 0.02 || kl.default > 0.98 {
        kl.default
    } else {
        0.0
    };
    let cap = CapInk {
        scale: p.scale,
        arc: if st.disabled { p.dim } else { p.acc },
        skirt: p.skirt,
        cap: [p.cap_hi, p.cap_mid, p.cap_lo],
        pointer: p.cap_ptr,
        shade: p.black,
        light: p.white,
    };
    part::cap(b, c, r * kk, kl.value, from, 11, &cap, kk);
    if st.hovered || st.active {
        b.circle_stroke(c, r * kk + 0.5 * kk, kk, with_alpha(p.acc, 0.55));
    }
    let well = cap_value(rect, s);
    part::well(b, well, 3.0 * kk, p.well, p.well_edge, p.white, kk);
    let ink = Readout {
        value: if st.disabled { p.dim } else { p.ink },
        unit: p.dim,
        size: 12.5,
        unit_size: 10.0,
    };
    bd::readout(b, s, m, well, well.center().x + 4.0 * kk, l.value, &ink);
    bd::marks(b, c, (r + 10.0) * kk, s, st, l);
}

/// A capped knob of `key` with its name, centred on `cx`, its top at `top`, radius `r`.
#[allow(clippy::too_many_arguments)]
fn cap_knob(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TonsorInk,
    key: &'static str,
    label: &'static str,
    (cx, top, r): (f32, f32, f32),
) -> Rect {
    let rect = m.r(cx - 50.0, top, 100.0, 67.0 + 2.0 * r);
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        cap_cell(b, rect, s, st, l, p, m, label);
    };
    bd::knob(ui, s, host, key, &db_readout, rect, cap_value, &paint);
    rect
}

/// A level as the blade's knobs read it: a sign and one decimal, then dB.
fn db_readout(v: f32, b: &mut String) {
    let _ = if v.abs() < 0.05 {
        write!(b, "+0.0 dB")
    } else if v < 0.0 {
        write!(b, "\u{2212}{:.1} dB", -v)
    } else {
        write!(b, "+{v:.1} dB")
    };
}

/// A bat toggle of `key` at `c`: its places' words round it (two: above and below; three:
/// left, up, right), each a key choosing its value; a click on the nut steps to the next.
#[allow(clippy::too_many_arguments)]
fn bat(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TonsorInk,
    key: &'static str,
    (cx, cy): (f32, f32),
    places: &[(&'static str, f32)],
    words: &mut [Rect],
) -> Rect {
    let k = m.k;
    let v = host.spec().get(key);
    let n = places.len();
    let now = places
        .iter()
        .position(|(_, pv)| (pv - v).abs() < 0.5)
        .unwrap_or(0);
    let name = host
        .spec()
        .kind
        .param(key)
        .map_or("", |q| frame::tr(q.label_key));
    let deg = |i: usize| (-90.0 + (i as f32 - 1.0) * 42.0f32).to_radians();
    for (i, (word, value)) in places.iter().enumerate() {
        let (x, y, align) = if n == 2 {
            let y = if i == 0 { cy - 32.0 } else { cy + 42.0 };
            (cx, y, Align2::CENTER_CENTER)
        } else {
            let (sn, cs) = cantus_dsp::math::sin_cos(deg(i));
            let (tx, ty) = (cx + 40.0 * cs, cy + 40.0 * sn);
            match i {
                0 => (tx - 2.0, ty + 4.0, Align2::RIGHT_CENTER),
                1 => (tx, ty - 2.0, Align2::CENTER_CENTER),
                _ => (tx + 2.0, ty + 4.0, Align2::LEFT_CENTER),
            }
        };
        let w = 96.0;
        let left = match align.x() {
            egui::Align::Min => x,
            egui::Align::Center => x - w * 0.5,
            egui::Align::Max => x - w,
        };
        let r = m.r(left, y - 11.0, w, 16.0);
        let resp = ui.interact(r, ui.id().with(("tonsor-bat", key, i)), Sense::click());
        let label = frame::tr(word);
        let on = i == now;
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, label)
        });
        let st = State::of(&resp, false).lit(on);
        let drawn = with_brush(ui.painter(), |b| {
            let ink = if on {
                p.acc_t
            } else if st.hovered {
                p.label
            } else {
                p.dim
            };
            let t = Words::label(10.0, ink).caps(0.6);
            let d = t.put_in(b, s, m.tk, r, align.x(), Src::Key(word));
            if st.focused {
                crate::kit::focus_ring(b, d.expand(2.0 * k), 3.0 * k, s);
            }
            d
        });
        if let Some(slot) = words.get_mut(i) {
            *slot = if drawn.is_finite() && drawn.width() > 0.0 {
                drawn.expand(3.0 * k)
            } else {
                r
            };
        }
        let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set(key, *value, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), name, label, Caps::NONE);
        }
    }
    // The nut and its lever: a click steps to the next place.
    let c = m.p(cx, cy);
    let nut = Rect::from_center_size(c, egui::Vec2::splat(30.0 * k));
    let resp = ui.interact(nut, ui.id().with(("tonsor-nut", key)), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        let (a, len) = if n == 2 {
            (if now == 0 { -90f32 } else { 90.0 }.to_radians(), 20.0)
        } else {
            (deg(now), 22.0)
        };
        let ink = BatInk {
            nut: [p.nut0, p.nut1],
            dark: [p.nut_dark0, p.nut_dark1],
            lever: [p.lever0, p.lever1],
            light: p.white,
            edge: (!s.t.dark).then_some(p.lever_edge),
        };
        part::bat(b, c, a, len * k, &ink, k);
        if st.focused {
            crate::kit::focus_ring(b, nut, 15.0 * k, s);
        }
    });
    let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
    if resp.clicked() && !learnt {
        host.set(key, places[(now + 1) % n].1, None);
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, frame::tr(places[now].0), Caps::NONE);
    }
    nut
}

/// The three printed legend boxes on the carbon: Input (drive, gain match), Shape (the
/// curve, the knee, the oversampling) and Output (ceiling, true peak, output).
#[allow(clippy::too_many_arguments)]
fn boxes(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TonsorInk,
    ts: &TonsorSettings,
    hits: &mut Hits,
) {
    let k = m.k;
    with_brush(ui.painter(), |b| {
        let line = with_alpha(p.legend, p.leg_op);
        for (x, w, key) in [
            (24.0, 270.0, "face.tonsor.input"),
            (306.0, 330.0, "face.tonsor.shape"),
            (648.0, 328.0, "fx.tonsor.out"),
        ] {
            let title = Words::label(10.5, p.label);
            let t = title.put(
                b,
                s,
                m,
                (x + 16.0, Y0 + 14.0),
                w - 40.0,
                Align2::LEFT_CENTER,
                Src::Key(key),
            );
            part::legend_box(b, m.r(x, Y0 + 10.0, w, 200.0), t, line, k);
        }
        let curve = Words::label(11.0, p.label);
        curve.put(
            b,
            s,
            m,
            (392.0, Y0 + 36.0),
            120.0,
            Align2::CENTER_CENTER,
            Src::Key("fx.tonsor.curve"),
        );
        let os = Words::label(10.0, p.label).caps(1.0);
        os.put(
            b,
            s,
            m,
            (322.0, Y0 + 186.0),
            OS_X - 326.0,
            Align2::LEFT_CENTER,
            Src::Key("fx.tonsor.os"),
        );
    });
    // Input.
    hits.drive = cap_knob(
        host,
        ui,
        s,
        m,
        p,
        "drive",
        "fx.tonsor.drive",
        (98.0, Y0 + 26.0, 40.0),
    );
    let places = [("fx.tonsor.match", 1.0), ("tonsor.match.0", 0.0)];
    hits.matched = bat(
        host,
        ui,
        s,
        m,
        p,
        "match",
        (226.0, Y0 + 108.0),
        &places,
        &mut [],
    );
    // Shape.
    let places = [
        (CURVE_KEYS[0], 0.0),
        (CURVE_KEYS[1], 1.0),
        (CURVE_KEYS[2], 2.0),
    ];
    bat(
        host,
        ui,
        s,
        m,
        p,
        "curve",
        (392.0, Y0 + 108.0),
        &places,
        &mut hits.curves,
    );
    for (i, r) in hits.curves.iter().enumerate() {
        if ui.rect_contains_pointer(*r) {
            hint::set_text(
                ui.ctx(),
                frame::tr(CURVE_KEYS[i]),
                frame::tr(CURVE_TIPS[i]),
                Caps::NONE,
            );
        }
    }
    hits.knee = cap_knob(
        host,
        ui,
        s,
        m,
        p,
        "knee",
        "fx.tonsor.knee",
        (552.0, Y0 + 20.0, 26.0),
    );
    hits.os = m.r(OS_X, Y0 + 172.0, 620.0 - OS_X, controls::ROW);
    os_keys(host, ui, s, m, p, hits.os);
    // Output.
    hits.ceil = cap_knob(
        host,
        ui,
        s,
        m,
        p,
        "ceil",
        "fx.tonsor.ceil",
        (722.0, Y0 + 26.0, 40.0),
    );
    let places = [("fx.tonsor.tp", 1.0), ("face.tonsor.sample", 0.0)];
    hits.true_peak = bat(
        host,
        ui,
        s,
        m,
        p,
        "tp",
        (834.0, Y0 + 108.0),
        &places,
        &mut [],
    );
    if ui.rect_contains_pointer(hits.true_peak) {
        hint::set_text(
            ui.ctx(),
            frame::tr("fx.tonsor.tp"),
            frame::tr("tonsor.tp_tip"),
            Caps::NONE,
        );
    }
    hits.out = cap_knob(
        host,
        ui,
        s,
        m,
        p,
        "out",
        "fx.tonsor.out",
        (928.0, Y0 + 32.0, 22.0),
    );
    // r51 (ADR 0195): Δ under Output, inside the output's box (its legend box: 648 … 976,
    // Y0 + 10 … Y0 + 210) with the box's inner margin. Polish: Output sits a little higher
    // so the key has the same air above it (to the readout) as below it (to the box).
    hits.delta_box = m.r(648.0, Y0 + 10.0, 328.0, 200.0);
    hits.delta = bd::delta_key(
        ui,
        s,
        host,
        m,
        (866.0, 554.0, 96.0, 36.0),
        &bd::DeltaInk {
            acc: p.acc,
            on_ink: p.on_ink,
            ground: p.card,
            ink: p.label,
            edge: p.well_edge,
            white: p.white,
            black: p.black,
        },
        "tonsor.delta_tip",
    );
    let _ = ts;
}

/// The oversampling as five keys in a well, the chosen one lit in the unit's orange as the
/// board draws it (the kit's segmented pill is the theme's grey). Click to choose, right-click
/// to learn, the hint says what it does.
fn os_keys(host: &mut dyn FxHost, ui: &mut egui::Ui, s: &Style, m: &Map, p: &TonsorInk, r: Rect) {
    let k = m.k;
    let spec = host.spec();
    let now = spec.get("os").round().max(0.0) as usize;
    let name = spec.param("os").map_or("", |i| frame::tr(i.label_key));
    let n = super::OS_KEYS.len();
    with_brush(ui.painter(), |b| {
        part::well(b, r, 4.0 * k, p.well, p.well_edge, p.white, k);
    });
    let w = r.width() / n as f32;
    for (i, key) in super::OS_KEYS.iter().enumerate() {
        let seg = Rect::from_min_size(pos2(r.left() + w * i as f32, r.top()), vec2(w, r.height()));
        let resp = ui.interact(seg, ui.id().with(("tonsor-os", i)), Sense::click());
        let on = i == now;
        let label = frame::tr(key);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, label)
        });
        let st = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            let pill = seg.shrink(2.5 * k);
            if on {
                b.rrect(pill, 3.0 * k, Fill::Solid(p.acc));
            } else if st.hovered {
                b.rrect(pill, 3.0 * k, Fill::Solid(with_alpha(p.acc, 0.16)));
            }
            if i > 0 && !on && i != now + 1 {
                b.vline(
                    seg.left(),
                    seg.top() + 5.0 * k,
                    seg.bottom() - 5.0 * k,
                    k,
                    with_alpha(p.sep, 0.18),
                );
            }
            let ink = if on {
                p.on_ink
            } else if st.hovered {
                p.ink
            } else {
                p.label
            };
            Words::new(10.0, ink).mono().put_in(
                b,
                s,
                m.tk,
                pill,
                egui::Align::Center,
                Src::Key(key),
            );
            if st.focused {
                crate::kit::focus_ring(b, pill, 3.0 * k, s);
            }
        });
        let learnt = controls::stepped_offer(ui, s, host, "os", name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set("os", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), name, frame::tr("tonsor.os_tip"), Caps::NONE);
        }
    }
}
