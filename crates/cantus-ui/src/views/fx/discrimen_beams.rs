//! Discrimen's dual-beam scope (round 51, «Dos carriles»; the approved board
//! `docs/round51/faces2/discrimen-A.png`): the split as the unit made it, the transient
//! above the dividing line and the body below, the input outlined in both, each hit's mark
//! on the line — filled when the transient part took it, hollow when it stayed under the
//! sensitivity — and the transient's window (Length) shaded on each hit taken.
//!
//! Everything drawn is the unit's own: the scope's columns and onsets in the telemetry
//! (`cantus_dsp::discrimen::scope`), read without loss each frame. Like a scope's single
//! sweep it is **triggered**: a 300 ms sweep starts just before a hit and is held until a
//! later one has a whole sweep after it (a hit the transient took first; a hit heard, when
//! none was taken; the sound as it rolls by, when there are no hits at all). With no new
//! sound nothing changes, so the face rests (ADR 0106).

use cantus_dsp::discrimen::scope::{self, Col};
use cantus_dsp::discrimen::tel;

/// Columns kept (1.4 s at 375 a second): a sweep's and the hits' slack.
pub const HIST: usize = 512;
/// A sweep's length and how much of it comes before its hit, ms.
pub const WINDOW_MS: f32 = 300.0;
pub const PRE_MS: f32 = 18.0;
/// The most columns a sweep holds.
pub const SWEEP_MAX: usize = 192;
/// The most hits a sweep marks.
pub const MAX_MARKS: usize = 24;
/// Onsets remembered.
const ONSETS: usize = 32;
/// The input's level the sound rolls by at when it has no hits, dBFS.
const ROLL_DB: f32 = -60.0;

/// A hit on a sweep: where it starts (columns from the sweep's start: the start of the
/// column it is heard in) and whether the transient part took it.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Mark {
    pub at: f32,
    pub taken: bool,
}

/// One sweep, held as it was taken.
#[derive(Clone, Debug)]
pub struct Sweep {
    cols: [Col; SWEEP_MAX],
    n: usize,
    /// How long a column lasts, ms.
    pub ms_per_col: f32,
    marks: [Mark; MAX_MARKS],
    n_marks: usize,
    /// It rolls with the sound (no hit to start on).
    pub rolling: bool,
}

impl Sweep {
    pub fn cols(&self) -> &[Col] {
        &self.cols[..self.n]
    }

    pub fn marks(&self) -> &[Mark] {
        &self.marks[..self.n_marks]
    }

    /// The hits the transient part took, of those heard.
    pub fn taken(&self) -> usize {
        self.marks().iter().filter(|m| m.taken).count()
    }

    /// The time across the sweep, ms, of column position `at`.
    pub fn ms(&self, at: f32) -> f32 {
        at * self.ms_per_col
    }
}

/// What the scope remembers between frames.
#[derive(Clone, Debug)]
pub struct Beams {
    hist: Box<[Col; HIST]>,
    /// The next column's index (a running count of the editor's own).
    head: i64,
    last_col: Option<u32>,
    last_onset: Option<u32>,
    onsets: [(i64, bool); ONSETS],
    n_onsets: usize,
    /// The sweep shown, and where the next may start.
    pub sweep: Option<Box<Sweep>>,
    next: i64,
    /// How many sweeps were taken (tests read it).
    pub made: u64,
    ms_per_col: f32,
}

impl Default for Beams {
    fn default() -> Self {
        Beams {
            hist: Box::new([Col::default(); HIST]),
            head: 0,
            last_col: None,
            last_onset: None,
            onsets: [(i64::MIN, false); ONSETS],
            n_onsets: 0,
            sweep: None,
            next: i64::MIN,
            made: 0,
            ms_per_col: 1000.0 / scope::PER_SECOND,
        }
    }
}

/// Whether a count went back (the unit was made anew): its stream starts again.
fn went_back(now: u32, last: Option<u32>) -> bool {
    last.is_some_and(|l| now < l && l - now < (1 << 23))
}

impl Beams {
    /// Take this frame's telemetry (`sr`: the host's rate when the unit has not said its
    /// own). Whether the picture changed.
    pub fn update(&mut self, t: &[f32; 64], sr: f32) -> bool {
        if t[tel::BLOCKS] <= 0.0 {
            return false;
        }
        let sr = if t[tel::SAMPLE_RATE] > 0.0 {
            t[tel::SAMPLE_RATE]
        } else {
            sr
        };
        self.ms_per_col = scope::col_len(sr) as f32 / sr * 1000.0;
        let now = t[scope::COL_COUNT] as u32;
        let ons = t[scope::ONSET_COUNT] as u32;
        if went_back(now, self.last_col) || went_back(ons, self.last_onset) {
            let sweep = self.sweep.take();
            *self = Beams {
                sweep,
                made: self.made,
                ..Beams::default()
            };
        }
        let mut got = false;
        let (hist, head) = (&mut self.hist, &mut self.head);
        self.last_col = Some(scope::new_columns(t, self.last_col, |_, c| {
            hist[head.rem_euclid(HIST as i64) as usize] = c;
            *head += 1;
            got = true;
        }));
        let head = self.head;
        let (onsets, n) = (&mut self.onsets, &mut self.n_onsets);
        self.last_onset = Some(scope::new_onsets(t, self.last_onset, |o| {
            let mut age = i64::from(o.age(now));
            if age > 1 << 21 {
                age -= 1 << 22;
            }
            onsets[*n % ONSETS] = (head - age, o.taken);
            *n += 1;
        }));
        got && self.choose()
    }

    /// The onsets remembered, any order.
    fn heard(&self) -> impl Iterator<Item = (i64, bool)> + '_ {
        self.onsets[..self.n_onsets.min(ONSETS)].iter().copied()
    }

    /// A new sweep when one is due. Whether one was taken.
    fn choose(&mut self) -> bool {
        let ms = self.ms_per_col;
        let window = ((WINDOW_MS / ms).round() as i64).clamp(8, SWEEP_MAX as i64);
        let pre = (PRE_MS / ms).round() as i64;
        let oldest = self.head - HIST as i64;
        let recent = self.head - 3 * window;
        let taken_lately = self.heard().any(|(a, t)| t && a >= recent);
        let best = self
            .heard()
            .filter(|&(_, t)| t || !taken_lately)
            .map(|(a, _)| a - pre)
            .filter(|&st| st >= self.next && st >= oldest && st + window <= self.head)
            .max();
        if let Some(st) = best {
            self.take(st, window, false);
            self.next = st + window;
            return true;
        }
        // No hit lately: the sound rolls by, while there is any.
        let heard_lately = self.heard().any(|(a, _)| a >= recent);
        let st = self.head - window;
        let sounding = (st..self.head).any(|i| self.col(i).input.is_some_and(|d| d > ROLL_DB));
        if !heard_lately && sounding && st >= oldest.max(0) {
            self.take(st, window, true);
            self.next = self.head - pre;
            return true;
        }
        false
    }

    fn col(&self, i: i64) -> Col {
        self.hist[i.rem_euclid(HIST as i64) as usize]
    }

    /// The sweep from column `st`, `window` long.
    fn take(&mut self, st: i64, window: i64, rolling: bool) {
        let mut sw = self.sweep.take().unwrap_or_else(|| {
            Box::new(Sweep {
                cols: [Col::default(); SWEEP_MAX],
                n: 0,
                ms_per_col: self.ms_per_col,
                marks: [Mark::default(); MAX_MARKS],
                n_marks: 0,
                rolling,
            })
        });
        sw.n = window as usize;
        for i in 0..sw.n {
            sw.cols[i] = self.col(st + i as i64);
        }
        sw.ms_per_col = self.ms_per_col;
        sw.rolling = rolling;
        let mut marks = [(0i64, false); ONSETS];
        let mut n = 0;
        for (a, t) in self.heard() {
            if a >= st && a < st + window {
                marks[n] = (a, t);
                n += 1;
            }
        }
        marks[..n].sort_unstable_by_key(|m| m.0);
        sw.n_marks = n.min(MAX_MARKS);
        for (i, (a, t)) in marks[..sw.n_marks].iter().enumerate() {
            sw.marks[i] = Mark {
                at: (a - st) as f32,
                taken: *t,
            };
        }
        self.sweep = Some(sw);
        self.made += 1;
    }
}

// ------------------------------------------------------------------ the glass

use super::super::board::{Map, Words};
use super::super::frame;
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::DiscrimenInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use egui::{Align2, Color32, Pos2, Rect};
use std::fmt::Write as _;

/// The glass on the board (`scope_a` in `tools/design/r51faces2/discrimen.py`).
pub const GLASS: (f32, f32, f32, f32) = (20.0, 52.0, 608.0, 450.0);
/// The plot's left and right, a beam's half-height, and the lanes' centres and the line.
const PX0: f32 = 64.0;
const PX1: f32 = 596.0;
const AMP: f32 = 64.0;
pub const YC1: f32 = 166.0;
pub const MID: f32 = 249.0;
pub const YC2: f32 = 348.0;
/// A lane's scale: −48 dBFS at its centre line, 0 at its edge.
const FLOOR_DB: f32 = -48.0;

/// What the glass shows besides the sweep.
pub struct Glass<'a> {
    pub sweep: Option<&'a Sweep>,
    /// The transient's length (the Length knob), ms.
    pub speed_ms: f32,
    /// Each part's compressor's reduction now, dB, when it runs.
    pub t_comp: Option<f32>,
    pub b_comp: Option<f32>,
    /// Night's bloom (0 … 1).
    pub bloom: f32,
    pub buf: &'a mut String,
}

/// Where the glass's live words went (hover help reads them).
#[derive(Copy, Clone, Debug)]
pub struct Drawn {
    pub hits: Rect,
    pub length: Rect,
    pub under: Rect,
}

impl Default for Drawn {
    fn default() -> Self {
        Drawn {
            hits: Rect::NOTHING,
            length: Rect::NOTHING,
            under: Rect::NOTHING,
        }
    }
}

/// `words`' natural width on the board, in points (its letters as [`Words::put`] sets them).
pub fn width(b: &Brush, s: &Style, m: &Map, words: &Words, src: Src<'_>) -> f32 {
    use crate::kit::text::{self as ktext, Elide, Face, Policy, Text};
    let grow = words.size / words.role.size();
    let k = m.tk * s.t.text_scale * grow;
    let extra = (words.spacing / words.size - words.role.tracking() / words.role.size()) * 1000.0;
    let face = Face {
        letters: words.face,
        tracking_milli: extra.round() as i16,
        mono: words.mono,
    };
    let t = Text {
        src,
        role: words.role,
        caps: words.caps,
        align: Align2::LEFT_CENTER,
        policy: Policy::Elide(Elide::End),
        color: words.color,
    };
    ktext::measure_face(b.ctx(), &t, k, face).x / m.k
}

/// The sans words of the glass at `size`, in `weight`.
pub fn sans(size: f32, color: Color32, weight: Weight) -> Words {
    Words::new(size, color).weight(weight)
}

/// A live number on the glass on its own plate (ADR 0175): `label` in the part's colour,
/// `value` in the glass's ink, from `x` (its left, or its right when `right`); baseline `y`.
/// Its rect on screen.
#[allow(clippy::too_many_arguments)]
pub fn chip(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &DiscrimenInk,
    (x, y): (f32, f32),
    right: bool,
    label: Src<'_>,
    value: &str,
    colr: Color32,
) -> Rect {
    let lw = sans(11.0, colr, Weight::SemiBold).caps(11.0 * 0.08);
    let vw = Words::new(11.0, p.glass_ink).mono();
    let w = 7.0 + width(b, s, m, &lw, label) + 10.0 + width(b, s, m, &vw, Src::Str(value)) + 7.0;
    let x0 = if right { x - w } else { x };
    let r = m.r(x0, y - 12.0, w, 17.0);
    b.rrect(r, 3.0 * m.k, Fill::Solid(p.chip));
    b.rrect_stroke(r, 3.0 * m.k, 0.8 * m.k, mix(p.chip, colr, 0.45));
    lw.put(b, s, m, (x0 + 7.0, y), w, Align2::LEFT_CENTER, label);
    vw.put(
        b,
        s,
        m,
        (x0 + w - 7.0, y),
        w,
        Align2::RIGHT_CENTER,
        Src::Str(value),
    );
    r
}

/// A level's half-height in a lane (board points).
fn half(db: Option<f32>) -> f32 {
    db.map_or(0.0, |d| ((d - FLOOR_DB) / -FLOOR_DB).clamp(0.0, 1.0) * AMP)
}

/// The board's x of `ms` across the sweep.
fn tx(ms: f32) -> f32 {
    PX0 + (PX1 - PX0) * (ms / WINDOW_MS).clamp(0.0, 1.0)
}

/// A lane's graticule: its level lines, its centre and the ticks along it every 10 ms.
fn graticule(b: &mut Brush, m: &Map, p: &DiscrimenInk, yc: f32) {
    let k = m.k;
    let (x0, x1) = (m.p(PX0, 0.0).x, m.p(PX1, 0.0).x);
    for f in [1.0, 0.5, 0.25] {
        for sg in [1.0, -1.0] {
            b.hline(x0, x1, b.snap_mid(m.p(0.0, yc - sg * f * AMP).y), k, p.grat);
        }
    }
    b.hline(x0, x1, b.snap_mid(m.p(0.0, yc).y), k, p.grat_hi);
    for i in 0..=30 {
        let x = PX0 + (PX1 - PX0) * i as f32 / 30.0;
        let h = if i % 5 == 0 { 4.0 } else { 2.2 };
        b.vline(
            m.p(x, 0.0).x,
            m.p(0.0, yc - h).y,
            m.p(0.0, yc + h).y,
            k,
            p.grat_hi,
        );
    }
}

/// One beam: a part's level per column mirrored round the lane's centre and filled in its
/// colour (`fill`: the edge's and the centre's share), its edges lit only where it has
/// level (the floor a quiet line), the input outlined over it.
#[allow(clippy::too_many_arguments)]
fn beam(
    b: &mut Brush,
    m: &Map,
    p: &DiscrimenInk,
    sw: &Sweep,
    yc: f32,
    part: fn(&Col) -> Option<f32>,
    colr: Color32,
    fill: (f32, f32),
    bloom: f32,
) {
    let k = m.k;
    let cols = sw.cols();
    let n = cols.len();
    if n == 0 {
        return;
    }
    // The points: the plot's left end, each column's middle, the right end.
    let mut xs = [0f32; SWEEP_MAX + 2];
    let mut hs = [0f32; SWEEP_MAX + 2];
    let mut ins = [0f32; SWEEP_MAX + 2];
    for (i, c) in cols.iter().enumerate() {
        xs[i + 1] = tx(sw.ms(i as f32 + 0.5));
        hs[i + 1] = half(part(c));
        ins[i + 1] = half(c.input);
    }
    xs[0] = PX0;
    (hs[0], ins[0]) = (hs[1], ins[1]);
    xs[n + 1] = tx(sw.ms(n as f32));
    (hs[n + 1], ins[n + 1]) = (hs[n], ins[n]);
    let np = n + 2;
    let (e, c) = fill;
    b.ribbon(
        np,
        |i| (m.p(xs[i], yc), hs[i] * k, colr),
        &[(-1.0, e), (0.0, c), (1.0, e)],
    );
    let yy = b.snap_mid(m.p(0.0, yc).y);
    b.hline(
        m.p(PX0, 0.0).x,
        m.p(xs[n + 1], 0.0).x,
        yy,
        k,
        mix(p.scope, colr, 0.4),
    );
    let mut pts = [Pos2::ZERO; SWEEP_MAX + 2];
    let mut i = 0;
    while i < np {
        if hs[i] <= 0.4 {
            i += 1;
            continue;
        }
        let a = i.saturating_sub(1);
        let mut z = i;
        while z + 1 < np && hs[z + 1] > 0.4 {
            z += 1;
        }
        let z1 = (z + 1).min(np - 1);
        for sg in [-1.0f32, 1.0] {
            let run = &mut pts[..z1 - a + 1];
            for (j, q) in run.iter_mut().enumerate() {
                *q = m.p(xs[a + j], yc + sg * hs[a + j]);
            }
            if bloom > 0.0 {
                b.glow_polyline(run, 1.3 * k, colr, with_alpha(colr, 0.5 * bloom), 3.0 * k);
            } else {
                b.polyline(run, 1.3 * k, colr);
            }
        }
        i = z1 + 1;
    }
    for sg in [-1.0f32, 1.0] {
        for (j, q) in pts[..np].iter_mut().enumerate() {
            *q = m.p(xs[j], yc + sg * ins[j]);
        }
        b.polyline(&pts[..np], k, with_alpha(p.ghost, 0.8));
    }
}

/// The glass: the tube and its graticule, the two lanes, the line between them with each
/// hit's mark, the transient's windows and the Length bracket, the names, the legend and
/// the live numbers, the rim.
pub fn paint(b: &mut Brush, s: &Style, m: &Map, p: &DiscrimenInk, g: Glass<'_>) -> Drawn {
    let k = m.k;
    let (x0, y0, x1, y1) = GLASS;
    let glass = m.r(x0, y0, x1 - x0, y1 - y0);
    let mut out = Drawn::default();
    b.rrect(glass, 5.0 * k, Fill::Solid(p.scope));
    b.rrect_stroke(glass, 5.0 * k, k, p.black);
    // The tube's reflection across the top: under the traces, it hides none of them.
    b.rrect(
        m.r(x0 + 1.0, y0 + 1.0, x1 - x0 - 2.0, (y1 - y0) * 0.42),
        5.0 * k,
        Fill::V(with_alpha(p.white, 0.05), with_alpha(p.white, 0.0)),
    );
    // The time grid and its axis.
    let axis = Words::new(11.0, p.axis).mono();
    for i in 0..=6 {
        let x = PX0 + (PX1 - PX0) * i as f32 / 6.0;
        b.vline(
            b.snap_mid(m.p(x, 0.0).x),
            m.p(0.0, y0 + 30.0).y,
            m.p(0.0, y1 - 24.0).y,
            k,
            p.grat,
        );
        g.buf.clear();
        if i == 0 {
            g.buf.push('0');
        } else {
            let _ = write!(g.buf, "{} ms", i * 50);
        }
        let align = match i {
            0 => Align2::LEFT_CENTER,
            6 => Align2::RIGHT_CENTER,
            _ => Align2::CENTER_CENTER,
        };
        axis.put(b, s, m, (x, y1 - 9.0), 80.0, align, Src::Str(g.buf));
    }
    let sw = g.sweep;
    let ms_of = |at: f32| sw.map_or(0.0, |w| w.ms(at));
    // The transient's window on each hit it took (Length), shaded in its lane.
    if let Some(sw) = sw {
        for mk in sw.marks().iter().filter(|q| q.taken) {
            let t0 = ms_of(mk.at);
            let (xa, xb) = (tx(t0), tx(t0 + g.speed_ms));
            if xb > xa {
                b.rect(
                    m.r(xa, YC1 - AMP, xb - xa, 2.0 * AMP),
                    Fill::Solid(with_alpha(p.mag, 0.13)),
                );
            }
        }
    }
    graticule(b, m, p, YC1);
    graticule(b, m, p, YC2);
    if let Some(sw) = sw {
        beam(
            b,
            m,
            p,
            sw,
            YC1,
            |c| c.transient,
            p.mag,
            (0.75, 0.35),
            g.bloom,
        );
        // The body is most of the sound: a lighter fill, so its long block does not
        // outweigh the hits; its lit edges carry it.
        beam(b, m, p, sw, YC2, |c| c.body, p.teal, (0.5, 0.14), g.bloom);
    }
    for yc in [YC1, YC2] {
        for (f, t) in [(1.0, "0 dB"), (0.5, "\u{2212}24")] {
            axis.put(
                b,
                s,
                m,
                (PX0 - 6.0, yc - f * AMP + 3.5),
                40.0,
                Align2::RIGHT_CENTER,
                Src::Str(t),
            );
        }
    }
    // The dividing line, each hit's mark on it.
    b.hline(
        m.p(x0 + 1.0, 0.0).x,
        m.p(x1 - 1.0, 0.0).x,
        b.snap_mid(m.p(0.0, MID).y),
        1.2 * k,
        with_alpha(p.divide, 0.6),
    );
    let marks = sw.map_or(&[][..], |w| w.marks());
    for mk in marks {
        let x = tx(ms_of(mk.at));
        let tri = [
            m.p(x, MID - 2.0),
            m.p(x - 5.0, MID - 10.0),
            m.p(x + 5.0, MID - 10.0),
        ];
        if mk.taken {
            b.polygon(&tri, p.mag);
        } else {
            b.polygon(&tri, p.scope);
            let ring = [tri[0], tri[1], tri[2], tri[0]];
            b.polyline(&ring, 1.1 * k, p.ghost);
        }
    }
    // A hit left under the sensitivity: its caption beside its hollow mark, on the strip
    // between the lanes (off both), where no other mark stands (8 points clear of a mark's
    // centre: its half-width 5 and 3 more).
    if let Some(first) = marks.iter().find(|q| !q.taken) {
        let xg = tx(ms_of(first.at));
        let words = sans(11.0, p.caption, Weight::Medium);
        let src = Src::Key("face.discrimen.under");
        let w = width(b, s, m, &words, src);
        let free = |a: f32, z: f32| {
            a >= PX0 - 30.0
                && z <= x1 - 8.0
                && marks
                    .iter()
                    .all(|q| q == first || !(a - 8.0..z + 8.0).contains(&tx(ms_of(q.at))))
        };
        let at = if free(xg - 10.0 - w, xg - 10.0) {
            Some((xg - 10.0, Align2::RIGHT_CENTER, xg - 10.0 - w))
        } else if free(xg + 10.0, xg + 10.0 + w) {
            Some((xg + 10.0, Align2::LEFT_CENTER, xg + 10.0))
        } else {
            None
        };
        if let Some((x, align, left)) = at {
            // Its baseline 6 points over the line (the board's 2.5 let a «y» reach the line),
            // and the time grid stops at it: a plate of the tube's own ground under the
            // words, 2 points wider each way, so no line runs through a letter.
            b.rect(
                m.r(left - 2.0, MID - 16.0, w + 4.0, 13.5),
                Fill::Solid(p.scope),
            );
            words.put(b, s, m, (x, MID - 6.0), w + 4.0, align, src);
            out.under = m.r(left, MID - 16.5, w, 13.0);
        }
    }
    // Length: a bracket over the first hit taken, its chip beside it.
    if let Some(first) = marks.iter().find(|q| q.taken) {
        let t0 = ms_of(first.at);
        let (xa, xb) = (tx(t0), tx(t0 + g.speed_ms));
        let yb = YC1 - AMP - 9.0;
        let c = p.bracket;
        let (pa, pb) = (m.p(xa, yb), m.p(xb, yb));
        b.segment(pa, pb, 1.3 * k, c, false);
        for q in [pa, pb] {
            b.segment(
                q - egui::vec2(0.0, 5.0 * k),
                q + egui::vec2(0.0, 5.0 * k),
                1.3 * k,
                c,
                false,
            );
        }
        g.buf.clear();
        super::length_words(g.speed_ms, g.buf);
        let room = x1 - 10.0 - (xb + 8.0);
        let right = room < 120.0;
        let x = if right { xa - 8.0 } else { xb + 8.0 };
        let r = chip(
            b,
            s,
            m,
            p,
            (x, yb + 4.0),
            right,
            Src::Key("face.discrimen.length"),
            g.buf,
            p.mag,
        );
        out.length = r;
    }
    // The lanes' names, the legend, the live numbers.
    for (yy, ch, name, colr) in [
        (y0 + 20.0, "CH1", "discrimen.legend.transient", p.mag),
        (MID + 21.0, "CH2", "discrimen.legend.body", p.teal),
    ] {
        let tag = m.r(x0 + 11.0, yy - 11.0, 30.0, 15.0);
        b.rrect(tag, 3.0 * k, Fill::Solid(with_alpha(colr, 0.18)));
        b.rrect_stroke(tag, 3.0 * k, 0.8 * k, colr);
        let mut w = Words::new(11.0, colr).mono();
        w.face = Some((Weight::SemiBold, false));
        w.put(
            b,
            s,
            m,
            (x0 + 26.0, yy),
            30.0,
            Align2::CENTER_CENTER,
            Src::Str(ch),
        );
        sans(11.5, colr, Weight::SemiBold).caps(11.5 * 0.1).put(
            b,
            s,
            m,
            (x0 + 48.0, yy),
            110.0,
            Align2::LEFT_CENTER,
            Src::Key(name),
        );
    }
    let legend = sans(11.0, p.glass_ink, Weight::Medium);
    b.segment(
        m.p(x0 + 156.0, y0 + 16.0),
        m.p(x0 + 172.0, y0 + 16.0),
        1.4 * k,
        p.ghost,
        false,
    );
    let lw = legend.put(
        b,
        s,
        m,
        (x0 + 177.0, y0 + 20.0),
        80.0,
        Align2::LEFT_CENTER,
        Src::Key("face.discrimen.input"),
    );
    let lx = (lw.right() - m.p(0.0, 0.0).x) / k + 14.0;
    let lx = lx.max(x0 + 226.0);
    b.rect(
        m.r(lx, y0 + 11.0, 12.0, 10.0),
        Fill::Solid(with_alpha(p.mag, 0.3)),
    );
    legend.put(
        b,
        s,
        m,
        (lx + 17.0, y0 + 20.0),
        150.0,
        Align2::LEFT_CENTER,
        Src::Key("face.discrimen.window"),
    );
    if let Some(sw) = sw {
        g.buf.clear();
        let _ = write!(
            g.buf,
            "{} {} {}",
            sw.taken(),
            frame::tr("face.discrimen.of"),
            sw.marks().len()
        );
        if !sw.marks().is_empty() {
            out.hits = chip(
                b,
                s,
                m,
                p,
                (x1 - 10.0, y0 + 21.0),
                true,
                Src::Key("face.discrimen.hits"),
                g.buf,
                p.mag,
            );
        }
    }
    let comp = |b: &mut Brush, y: f32, gr: f32, colr: Color32, buf: &mut String| {
        buf.clear();
        if gr >= 0.05 {
            let _ = write!(buf, "\u{2212}{gr:.1} dB");
        } else {
            buf.push_str("0.0 dB");
        }
        chip(
            b,
            s,
            m,
            p,
            (x1 - 10.0, y),
            true,
            Src::Key("discrimen.k.comp"),
            buf,
            colr,
        )
    };
    if let Some(gr) = g.t_comp {
        comp(b, y0 + 42.0, gr, p.mag, g.buf);
    }
    if let Some(gr) = g.b_comp {
        comp(b, MID + 22.0, gr, p.teal, g.buf);
    }
    if sw.is_none() {
        // As the hit's caption: over the line by 6 points, on a plate of the tube's ground
        // that stops the middle time line.
        let words = sans(11.0, p.caption, Weight::Medium);
        let src = Src::Key("face.discrimen.listen");
        let w = width(b, s, m, &words, src).min(PX1 - PX0);
        b.rect(
            m.r((PX0 + PX1 - w) * 0.5 - 2.0, MID - 16.0, w + 4.0, 13.5),
            Fill::Solid(p.scope),
        );
        words.put(
            b,
            s,
            m,
            ((PX0 + PX1) * 0.5, MID - 6.0),
            PX1 - PX0,
            Align2::CENTER_CENTER,
            src,
        );
    }
    // The tube's rim inside the bezel.
    b.rrect_stroke(
        m.r(x0 + 1.5, y0 + 1.5, x1 - x0 - 3.0, y1 - y0 - 3.0),
        4.0 * k,
        3.0 * k,
        with_alpha(p.black, 0.5),
    );
    out
}
