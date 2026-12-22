//! Aula's glass (round 51, second batch; the approved board
//! `docs/round51/faces2/aula-A.png`, «Hall plaque»): the response as an envelope editor.
//!
//! Everything drawn is the response the unit plays, from the store's picture of it
//! (`aula_store::outline`, made off the audio thread from the real room or file at a low
//! rate): the response as loaded is a faint outline (the ghost); the response as the controls
//! shape it is two bodies, its lows in gold and its highs in blue (`aula_shape::bands`: under
//! 1 kHz and over 3 kHz), so damping and the cuts show as highs dying sooner. Its handles are
//! the time controls — pre-delay, attack, decay, gate and length — each placed where the DSP
//! puts what it does (`aula_shape::shape`'s order: the gate on the response as stretched, the
//! length a share of what the gate left, the decay's extra fall reaching −60 dB × (1/d − 1)
//! at the end), dragged as the parameter, with its chip beside the tail. The Tone inset in
//! the corner is the cuts' and the damping's response, worked out from the parameters
//! (the same RBJ sections and the same damping law). Nothing here moves on its own: the
//! picture changes only when a parameter or the source does (ADR 0192).

use super::super::board::{Map, Words};
use super::super::host::FxHost;
use super::super::{controls, frame};
use crate::kit::automate as auto;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::AulaInk;
use crate::kit::text::{self as ktext, Elide, Face, Policy, Src, Text};
use crate::kit::{Brush, Fill, State, Style};
use cantus_core::EffectSpec;
use cantus_dsp::aula_shape::{Shape, GATE_OFF, HIGH_OFF, LOW_OFF};
use cantus_dsp::math;
use cantus_engine::fx::aula as unit;
use cantus_engine::fx::aula_store::{self, Outline};
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense};
use std::fmt::Write as _;
use std::sync::Arc;

/// The glass on the board (x, y, w, h).
pub const GLASS: (f32, f32, f32, f32) = (24.0, 54.0, 1052.0, 328.0);
/// The plot: its time axis from `X0` to `X1`, 0 dB at `Y0`, the floor at `YF`.
const X0: f32 = 74.0;
const X1: f32 = 1062.0;
const Y0: f32 = 108.0;
const YF: f32 = 332.0;
/// The floor, dB under the response's peak.
const FLOOR: f32 = 72.0;
/// The row of the pre-delay's bracket and the length's handle, under the floor.
const RY: f32 = YF + 6.0;
/// The Tone inset, the legend's baseline start and the Reverse key.
pub const INSET: (f32, f32, f32, f32) = (810.0, 86.0, 256.0, 112.0);
const LEGEND: (f32, f32) = (842.0, 73.0);
pub const REVERSE: (f32, f32, f32, f32) = (330.0, 61.0, 108.0, 21.0);

/// Where the decay's handle sits along the kept response (its share, in the DSP's order).
const DECAY_AT: f32 = 0.4;
/// The time Tone's dashed curve is drawn at, seconds into the response.
const LATE_S: f32 = 1.0;

/// The five time controls the glass's handles are.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Grip {
    Predelay,
    Attack,
    Decay,
    Gate,
    Length,
}

impl Grip {
    pub const ALL: [Grip; 5] = [
        Grip::Predelay,
        Grip::Length,
        Grip::Attack,
        Grip::Decay,
        Grip::Gate,
    ];

    pub fn key(self) -> &'static str {
        match self {
            Grip::Predelay => "predelay",
            Grip::Attack => "attack",
            Grip::Decay => "decay",
            Grip::Gate => "gate",
            Grip::Length => "length",
        }
    }

    fn tip(self) -> &'static str {
        match self {
            Grip::Predelay => "face.aula.predelay_tip",
            Grip::Attack => "face.aula.attack_tip",
            Grip::Decay => "face.aula.decay_tip",
            Grip::Gate => "face.aula.gate_tip",
            Grip::Length => "face.aula.length_tip",
        }
    }

    /// The unit a value is typed in.
    fn unit(self) -> &'static str {
        match self {
            Grip::Predelay | Grip::Attack => "ms",
            Grip::Decay | Grip::Length => "%",
            Grip::Gate => "dB",
        }
    }

    fn index(self) -> usize {
        Grip::ALL.iter().position(|g| *g == self).unwrap_or(0)
    }

    /// The value as its chip prints it: `60 ms`, `70 %`, `−60 dB`, `Off`.
    pub fn write(self, v: f32, b: &mut String) {
        match self {
            Grip::Predelay | Grip::Attack => {
                if v < 10.0 && v.fract().abs() > 0.05 {
                    let _ = write!(b, "{v:.1} ms");
                } else {
                    let _ = write!(b, "{v:.0} ms");
                }
            }
            Grip::Decay | Grip::Length => {
                let _ = write!(b, "{:.0} %", v * 100.0);
            }
            Grip::Gate => {
                if v <= GATE_OFF {
                    b.push_str(frame::tr("aula.onoff.0"));
                } else if v.round() < 0.0 {
                    let _ = write!(b, "\u{2212}{:.0} dB", -v);
                } else {
                    let _ = write!(b, "{v:.0} dB");
                }
            }
        }
    }
}

/// A handle being dragged: which, where the press was (screen), the value then.
#[derive(Copy, Clone, Debug)]
struct Drag {
    grip: Grip,
    from: Pos2,
    start: f32,
    /// What the gate left, s, at the press: the length's handle moves over it while the
    /// picture of the new length is still being drawn (round 51: off the frame).
    gated: f32,
}

/// The lows and highs of the response as built to play (`aula_store::built`): measured at
/// the full rate, so the highs reach as high as they sound.
#[derive(Clone, Debug)]
pub struct Fine {
    /// The source and shape, and the rate's bits, they were built for.
    pub want: (u64, [u32; 9]),
    pub rate: u32,
    pub lows: Arc<[f32]>,
    pub highs: Arc<[f32]>,
    pub seconds: f32,
    /// The axis's 0 dB in their units: the preview's, times the ratio of their response's
    /// peak to the preview's.
    pub top: f32,
}

/// What the glass remembers between frames.
#[derive(Debug)]
pub struct Glass {
    /// The source and shape the pictures were made for.
    want: Option<(u64, [u32; 9])>,
    /// The response as shaped, as loaded (the ghost), and the peak of the response as
    /// stretched (the gate's 0 dB, and the axis's).
    pub shaped: Option<Outline>,
    pub orig: Option<Outline>,
    pub top: f32,
    /// The response's lows and highs at the rate it plays at, once a unit has had it built
    /// (until then, and while a drag changes it, the preview's).
    pub fine: Option<Fine>,
    /// The time axis's span, held while a handle is dragged.
    held: Option<f32>,
    drag: Option<Drag>,
    /// Where each handle (and its chip) can be grabbed, by [`Grip::ALL`]'s order.
    pub handles: [Rect; 5],
    /// Where each chip was put (board), by [`Grip::ALL`]'s order.
    pub chips: [Rect; 5],
    /// Each handle's dot on screen, by [`Grip::ALL`]'s order.
    pub dots: [Pos2; 5],
    /// The span drawn, seconds.
    pub span: f32,
    /// The data's points this frame (board): the ghost's and the lows' edge.
    ghost: Vec<Pos2>,
    lows: Vec<Pos2>,
    /// How many of the lows' first points stay under the floor (not in `lows`), how many
    /// they were in all, over how many seconds.
    lows_from: usize,
    lows_n: usize,
    lows_s: f32,
    highs: Vec<Pos2>,
    /// A polyline's points on screen (kept so a frame allocates nothing).
    scr: Vec<Pos2>,
    buf: String,
}

impl Default for Glass {
    fn default() -> Self {
        Glass {
            want: None,
            shaped: None,
            orig: None,
            top: 1.0,
            fine: None,
            held: None,
            drag: None,
            handles: [Rect::NOTHING; 5],
            chips: [Rect::NOTHING; 5],
            dots: [Pos2::ZERO; 5],
            span: 1.0,
            ghost: Vec::new(),
            lows: Vec::new(),
            lows_from: 0,
            lows_n: 0,
            lows_s: 0.0,
            highs: Vec::new(),
            scr: Vec::new(),
            buf: String::new(),
        }
    }
}

/// The largest of `v`.
fn peak(v: &[f32]) -> f32 {
    v.iter().fold(0.0f32, |m, x| m.max(*x))
}

impl Glass {
    /// The pictures for `spec` played at `rate`: made again only when its source or shape
    /// changed (or a file was not read yet); the lows and highs at the full rate taken
    /// once the response has been built to play. The pictures are drawn off this thread
    /// (round 51: `aula_store::outline_now`): until they arrive the glass keeps the last
    /// ones it drew (or none), and this returns `true` — the frame asks for another.
    pub fn refresh(&mut self, spec: &EffectSpec, rate: f32) -> bool {
        let want = unit::want(spec);
        let found = self.shaped.as_ref().is_some_and(|o| o.found);
        let mut waiting = false;
        if self.want != Some(want) || !found {
            waiting = !self.preview(spec, want);
        }
        let bits = rate.to_bits();
        let stale = match &self.fine {
            Some(f) => f.want != want || f.rate != bits,
            None => true,
        };
        if stale && self.want == Some(want) {
            self.fine = None;
            if let (Some(b), Some(o)) = (aula_store::built(want.0, want.1, rate), &self.shaped) {
                let ratio = peak(&b.outline) / peak(&o.peaks).max(1e-12);
                self.fine = Some(Fine {
                    want,
                    rate: bits,
                    lows: b.lows,
                    highs: b.highs,
                    seconds: b.seconds,
                    top: self.top * ratio.max(1e-6),
                });
            }
        }
        waiting
    }

    /// The preview's pictures (at its low rate): taken when the store has drawn all three
    /// (`false` while one is still being drawn — every one asked at once).
    fn preview(&mut self, spec: &EffectSpec, want: (u64, [u32; 9])) -> bool {
        let shaped = aula_store::outline_now(want.0, want.1);
        let orig = aula_store::outline_now(want.0, aula_store::shape_bits(&Shape::default()));
        let stretch = unit::shape(spec).stretch;
        // The gate measures the response as stretched (before the other controls): its
        // peak is the axis's 0 dB, so the gate's line is where the gate cuts.
        let only = if stretch == 1.0 {
            None
        } else {
            let only = Shape {
                stretch,
                ..Shape::default()
            };
            Some(aula_store::outline_now(
                want.0,
                aula_store::shape_bits(&only),
            ))
        };
        let (Some(shaped), Some(orig)) = (shaped, orig) else {
            return false;
        };
        let top = match only {
            None => peak(&orig.peaks),
            Some(Some(o)) => peak(&o.peaks),
            Some(None) => return false,
        };
        self.top = top.max(peak(&shaped.peaks)).max(1e-12);
        self.want = Some(want);
        self.shaped = Some(shaped);
        self.orig = Some(orig);
        true
    }
}

/// Where things fall on the glass this frame.
#[derive(Copy, Clone, Debug)]
pub struct Geo {
    /// The pre-delay, s.
    pub pre: f32,
    /// The response as kept, s (after the gate and the length).
    pub kept: f32,
    /// What the gate left, s: the length is a share of it.
    pub gated: f32,
    pub span: f32,
    pub length: f32,
    pub reverse: bool,
    /// The gate, dB under the peak (`GATE_OFF` off).
    pub gate: f32,
}

impl Geo {
    /// Board x of `t` seconds.
    pub fn x(&self, t: f32) -> f32 {
        X0 + (X1 - X0) * (t / self.span).clamp(0.0, 1.0)
    }

    /// Board points per second.
    fn pxs(&self) -> f32 {
        (X1 - X0) / self.span
    }

    /// Board y of `db` (0 at the top, the floor at the foot).
    pub fn y(db: f32) -> f32 {
        Y0 + (YF - Y0) * (-db).clamp(0.0, FLOOR) / FLOOR
    }

    /// Board points per dB.
    fn pdb() -> f32 {
        (YF - Y0) / FLOOR
    }

    /// Where the decay's handle is along the kept response (0 … 1 of it, as played).
    fn decay_share(&self) -> f32 {
        if self.reverse {
            1.0 - DECAY_AT
        } else {
            DECAY_AT
        }
    }
}

/// A round span of seconds that holds `s`.
fn axis(s: f32) -> f32 {
    [
        0.25f32, 0.5, 1.0, 2.0, 3.0, 4.0, 6.0, 8.0, 12.0, 16.0, 24.0, 32.0,
    ]
    .into_iter()
    .find(|a| *a >= s)
    .unwrap_or(32.0)
}

/// The time grid's step for a span: four to eight divisions.
fn step_of(span: f32) -> f32 {
    match span {
        s if s <= 0.25 => 0.05,
        s if s <= 0.5 => 0.1,
        s if s <= 1.0 => 0.25,
        s if s <= 3.0 => 0.5,
        s if s <= 6.0 => 1.0,
        s if s <= 12.0 => 2.0,
        s if s <= 24.0 => 4.0,
        _ => 8.0,
    }
}

/// Board x of a screen x.
fn bx(m: &Map, sx: f32) -> f32 {
    (sx - m.p(0.0, 0.0).x) / m.k
}

/// The width `src` takes in `w`'s letters, board points.
pub fn width(ctx: &egui::Context, s: &Style, m: &Map, w: &Words, src: Src<'_>) -> f32 {
    let grow = w.size / w.role.size();
    let k = m.tk * s.t.text_scale * grow;
    let extra = (w.spacing / w.size - w.role.tracking() / w.role.size()) * 1000.0;
    let face = Face {
        letters: w.face,
        tracking_milli: extra.round() as i16,
        mono: w.mono,
    };
    let t = Text {
        src,
        role: w.role,
        caps: w.caps,
        align: Align2::LEFT_CENTER,
        policy: Policy::Elide(Elide::End),
        color: w.color,
    };
    ktext::measure_face(ctx, &t, k, face).x / m.k
}

/// A chip's words: its name (dim capitals) and its value (bright mono).
fn chip_words(p: &AulaInk) -> (Words, Words) {
    (
        Words::new(11.0, p.chip_dim).strong().caps(11.0 * 0.06),
        Words::new(12.0, p.chip_ink).mono(),
    )
}

/// A chip's size on the board for its name and value.
fn chip_size(ctx: &egui::Context, s: &Style, m: &Map, p: &AulaInk, name: &str, value: &str) -> f32 {
    let (l, v) = chip_words(p);
    8.0 + width(ctx, s, m, &l, Src::Str(name)) + 9.0 + width(ctx, s, m, &v, Src::Str(value)) + 8.0
}

/// A chip on the glass at `r` (board): its plate, its name and its value; `hot` while its
/// handle is held or pointed at.
#[allow(clippy::too_many_arguments)]
fn chip(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &AulaInk,
    r: Rect,
    name: &str,
    value: &str,
    hot: bool,
) {
    let k = m.k;
    let rect = m.r(r.left(), r.top(), r.width(), r.height());
    b.rrect(rect, 3.0 * k, Fill::Solid(p.chip));
    if hot {
        b.rrect_stroke(rect, 3.0 * k, 0.8 * k, mix(p.chip, p.gold_d, 0.6));
    }
    let (l, v) = chip_words(p);
    l.put(
        b,
        s,
        m,
        (r.left() + 8.0, r.top() + 14.0),
        r.width() - 16.0,
        Align2::LEFT_CENTER,
        Src::Str(name),
    );
    v.put(
        b,
        s,
        m,
        (r.right() - 8.0, r.top() + 14.3),
        r.width() - 16.0,
        Align2::RIGHT_CENTER,
        Src::Str(value),
    );
}

impl Glass {
    /// Where things fall this frame.
    pub fn geo(&self, spec: &EffectSpec) -> Geo {
        let pre = spec.get("predelay").max(0.0) / 1000.0;
        let length = spec.get("length").clamp(0.02, 1.0);
        let kept = self.shaped.as_ref().map_or(0.0, |o| o.seconds.max(0.0));
        let ghost = self.orig.as_ref().map_or(0.0, |o| o.seconds.max(0.0));
        let gated = kept / length;
        let span = self
            .held
            .unwrap_or_else(|| axis((pre + gated).max(ghost).max(0.05)));
        Geo {
            pre,
            kept,
            gated,
            span,
            length,
            reverse: spec.get("reverse") >= 0.5,
            gate: spec.get("gate"),
        }
    }

    /// The board points of `o`'s `v` from `t0`, dB under the axis's top, into `out`.
    fn points(&self, g: &Geo, v: &[f32], (seconds, top): (f32, f32), t0: f32, out: &mut Vec<Pos2>) {
        out.clear();
        let n = v.len();
        if n < 2 || seconds <= 0.0 {
            return;
        }
        for (i, x) in v.iter().enumerate() {
            let t = t0 + seconds * i as f32 / (n - 1) as f32;
            let db = 20.0 * math::log10((x / top).max(1e-9));
            out.push(pos2(g.x(t), Geo::y(db)));
        }
    }

    /// Where the Tone inset sits (board): where it covers the least of what this frame drew —
    /// the top right where a tail has fallen (the board's corner), else the clearest place
    /// along the top (a reversed swell peaks on the right): the fewest columns of the
    /// shaped response's bodies, then of the loaded one's faint line.
    pub fn inset_spot(&self) -> (f32, f32, f32, f32) {
        let (_, y, w, h) = INSET;
        // The shaped response first, then the loaded one's line.
        let cost = |x: f32| {
            let (line, body) = self.inset_cover(x);
            (body, line)
        };
        let mut best = (INSET.0, cost(INSET.0));
        let mut x = X0 + 10.0;
        while best.1 > (0, 0) && x < INSET.0 {
            let c = cost(x);
            if c < best.1 {
                best = (x, c);
            }
            x += 24.0;
        }
        (best.0, y, w, h)
    }

    /// What the Tone inset would cover at `x` (board), in columns of board points: where
    /// the loaded response's line passes under it, and where a shaped body reaches into it.
    pub fn inset_cover(&self, x: f32) -> (usize, usize) {
        let (_, y, w, h) = INSET;
        let r = Rect::from_min_size(pos2(x, y), vec2(w, h)).expand(3.0);
        let mut line = [false; 264];
        let mut body = [false; 264];
        let col = |q: &Pos2| ((q.x - r.left()) as usize).min(263);
        let inside = |q: &Pos2| q.x >= r.left() && q.x <= r.right();
        for q in self.ghost.iter().filter(|q| inside(q) && r.contains(**q)) {
            line[col(q)] = true;
        }
        for q in self.lows.iter().chain(&self.highs) {
            if inside(q) && q.y < r.bottom() {
                body[col(q)] = true;
            }
        }
        let n = |v: &[bool; 264]| v.iter().filter(|b| **b).count();
        (n(&line), n(&body))
    }

    /// The lows' edge at `t` (board y), the highest of its points near it.
    fn edge_at(&self, g: &Geo, t: f32) -> f32 {
        // The points' count as measured (the drawn edge leaves out what stays under the
        // floor at either end): past the drawn ones the edge is on the floor.
        let (n, secs) = (self.lows_n, self.lows_s);
        let drawn = self.lows.len() as isize;
        if n < 2 || secs <= 0.0 {
            return Geo::y(-6.0);
        }
        let i = (((t - g.pre) / secs) * (n - 1) as f32).round() as isize;
        let from = self.lows_from as isize;
        let lo = (i - 3).clamp(0, n as isize - 1) - from;
        let hi = (i + 3).clamp(0, n as isize - 1) - from;
        if lo >= drawn || hi < 0 {
            return YF;
        }
        self.lows[lo.max(0) as usize..=hi.min(drawn - 1) as usize]
            .iter()
            .fold(YF, |m, q| m.min(q.y))
    }

    /// Whether a box (board) lies on drawn data: the ghost's line, or a body (from its edge
    /// down to the floor).
    fn on_data(&self, r: Rect) -> bool {
        let (x0, x1) = (r.left() - 2.0, r.right() + 2.0);
        let hit_line =
            |q: &Pos2| q.x >= x0 && q.x <= x1 && q.y >= r.top() - 3.0 && q.y <= r.bottom() + 3.0;
        let hit_body = |q: &Pos2| q.x >= x0 && q.x <= x1 && q.y < r.bottom() + 3.0 && r.top() < YF;
        self.ghost.iter().any(hit_line)
            || self.lows.iter().any(hit_body)
            || self.highs.iter().any(hit_body)
    }

    /// The glass's ground, grid, axes and data, the gate's and the length's lines, the
    /// pre-delay's bracket (the handles and chips come after, with their gestures).
    pub fn paint(&mut self, b: &mut Brush, s: &Style, m: &Map, p: &AulaInk, g: &Geo) {
        let k = m.k;
        let (gx, gy, gw, gh) = GLASS;
        let glass = m.r(gx, gy, gw, gh);
        b.rrect(glass, 4.0 * k, Fill::Solid(p.glass));
        b.rrect(
            m.r(gx, gy, gw, gh * 0.35),
            4.0 * k,
            Fill::V(with_alpha(p.white, 0.04), with_alpha(p.white, 0.0)),
        );
        let sx = |x: f32| m.p(x, 0.0).x;
        let sy = |y: f32| m.p(0.0, y).y;
        for db in [-12.0f32, -24.0, -36.0, -48.0, -60.0] {
            b.hline(sx(X0), sx(X1), b.snap_mid(sy(Geo::y(db))), k, p.grid);
        }
        let step = step_of(g.span);
        let ticks = (g.span / step).round() as usize;
        for i in 1..=ticks {
            let x = b.snap_mid(sx(g.x(i as f32 * step)));
            b.vline(x, sy(Y0), sy(YF), k, p.grid);
        }
        b.hline(sx(X0), sx(X1), b.snap_mid(sy(Y0)), k, p.grid);
        b.hline(sx(X0), sx(X1), sy(YF), 1.2 * k, p.grid_hi);
        let axis = Words::new(11.0, p.axis).mono();
        for db in [0.0f32, -24.0, -48.0, -72.0] {
            let t = if db == 0.0 {
                "0 dB".to_string()
            } else {
                format!("\u{2212}{:.0}", -db)
            };
            axis.put(
                b,
                s,
                m,
                (X0 - 8.0, Geo::y(db) + 3.5),
                60.0,
                Align2::RIGHT_CENTER,
                Src::Str(&t),
            );
        }
        for i in 0..=ticks {
            let t = i as f32 * step;
            self.buf.clear();
            if i == 0 {
                self.buf.push('0');
            } else if step >= 1.0 {
                let _ = write!(self.buf, "{t:.0} s");
            } else if ((t * 10.0).round() - t * 10.0).abs() < 1e-3 {
                let _ = write!(self.buf, "{t:.1} s");
            } else {
                let _ = write!(self.buf, "{t:.2} s");
            }
            let align = if i == 0 {
                Align2::LEFT_CENTER
            } else if i == ticks {
                Align2::RIGHT_CENTER
            } else {
                Align2::CENTER_CENTER
            };
            axis.put(
                b,
                s,
                m,
                (g.x(t), gy + gh - 8.0),
                80.0,
                align,
                Src::Str(&self.buf),
            );
        }
        self.data(b, m, p, g);
        // The gate: a dashed line across at its level; off, none.
        let gate = g.gate;
        if gate > GATE_OFF {
            let y = sy(Geo::y(gate));
            b.dashed(
                &[pos2(sx(X0), y), pos2(sx(X1), y)],
                k,
                with_alpha(p.cream, 0.85),
                5.0 * k,
                4.0 * k,
            );
        }
        // The length: a dashed line down to its handle's row.
        let xl = sx(g.x(g.pre + g.kept));
        b.dashed(
            &[pos2(xl, sy(Geo::y(-36.0))), pos2(xl, sy(RY))],
            k,
            with_alpha(p.cream, 0.85),
            3.0 * k,
            3.0 * k,
        );
        // The pre-delay: a bracket from the dry hit to where the response starts.
        let (a, z) = (sx(X0), sx(g.x(g.pre)));
        b.hline(a, z.max(a), sy(RY), 1.2 * k, p.cream);
        b.vline(a, sy(RY - 3.0), sy(RY + 3.0), 1.2 * k, p.cream);
    }
}

impl Glass {
    /// The response as loaded (the ghost, from the dry hit), and as shaped: its lows' body
    /// in gold and its highs' in blue, from the pre-delay to its end, both edges over both
    /// bodies.
    fn data(&mut self, b: &mut Brush, m: &Map, p: &AulaInk, g: &Geo) {
        let k = m.k;
        let (mut ghost, mut lows, mut highs) = (
            std::mem::take(&mut self.ghost),
            std::mem::take(&mut self.lows),
            std::mem::take(&mut self.highs),
        );
        match &self.orig {
            Some(o) if o.found => self.points(g, &o.peaks, (o.seconds, self.top), 0.0, &mut ghost),
            _ => ghost.clear(),
        }
        match &self.shaped {
            Some(o) if o.found => {
                // The lows and highs as built to play when they are there, else the
                // preview's.
                let (l, h, at) = match &self.fine {
                    Some(f) => (&f.lows, &f.highs, (f.seconds, f.top)),
                    None => (&o.lows, &o.highs, (o.seconds, self.top)),
                };
                self.points(g, l, at, g.pre, &mut lows);
                self.points(g, h, at, g.pre, &mut highs);
                self.lows_n = l.len();
                self.lows_s = at.0;
                // What lies under the floor before the start or after the end (a tail
                // fallen, a swell reversed) is not drawn along it: a line on the floor
                // would read as a level held.
                self.lows_from = 0;
                for (v, lows) in [(&mut lows, true), (&mut highs, false)] {
                    let over = |q: &Pos2| q.y < YF - 0.01;
                    let last = v.iter().rposition(over);
                    v.truncate(last.map_or(0, |i| i + 2));
                    let from = v.iter().position(over).map_or(0, |i| i.saturating_sub(1));
                    v.drain(..from);
                    if lows {
                        self.lows_from = from;
                    }
                }
            }
            _ => {
                lows.clear();
                highs.clear();
                self.lows_n = 0;
            }
        }
        let scr = |q: &Pos2| m.p(q.x, q.y);
        let mut pts = std::mem::take(&mut self.scr);
        // The ghost: a faint outline (its points past the axis's end are clamped to it).
        pts.clear();
        pts.extend(ghost.iter().map(scr));
        if pts.len() > 1 {
            b.polyline(&pts, k, with_alpha(p.ghost, 0.9));
        }
        let foot = m.p(0.0, YF).y;
        let (top, bot) = (m.p(0.0, Y0).y, foot);
        // The lows' body under, the highs' over it, the denser: where both lie the blue
        // reads, and where the lows outlast the highs (or the highs ring over them) the
        // band between the two edges is the one colour alone.
        for (edge, col, fop) in [(&lows, p.gold_d, 0.40f32), (&highs, p.blue_d, 0.58)] {
            if edge.len() < 2 {
                continue;
            }
            // The body: a column per point from the edge to the floor, its light falling
            // from `fop` at the top of the plot to 30 % of it at the floor.
            let at = |y: f32| {
                let f = ((y - top) / (bot - top)).clamp(0.0, 1.0);
                with_alpha(col, fop * (1.0 - 0.7 * f))
            };
            for w in edge.windows(2) {
                let (a, z) = (scr(&w[0]), scr(&w[1]));
                let (fa, fz) = (pos2(a.x, foot), pos2(z.x, foot));
                b.shaded_tri([a, z, fz], [at(a.y), at(z.y), at(foot)]);
                b.shaded_tri([a, fz, fa], [at(a.y), at(foot), at(foot)]);
            }
        }
        // The edges: the highs, then the lows over them; the lows' rise at the start and
        // fall at the end drawn down to the floor.
        for (edge, col, w) in [(&highs, p.blue_d, 1.3f32), (&lows, p.gold_d, 1.6)] {
            if edge.len() < 2 {
                continue;
            }
            pts.clear();
            if w > 1.5 {
                pts.push(pos2(scr(&edge[0]).x, foot));
            }
            pts.extend(edge.iter().map(scr));
            if w > 1.5 {
                pts.push(pos2(scr(&edge[edge.len() - 1]).x, foot));
            }
            b.polyline(&pts, w * k, col);
        }
        self.scr = pts;
        self.ghost = ghost;
        self.lows = lows;
        self.highs = highs;
    }
}

/// What the glass's title row says: the response's name, and what follows it (its format
/// and length, a pack's credit) or why a file does not play.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Title {
    pub name: String,
    pub more: String,
    /// `more` says a file failed.
    pub failed: bool,
}

/// The title row: the name in engraved capitals, what follows it dimmer; returns where it
/// ends (board x).
pub fn title(b: &mut Brush, s: &Style, m: &Map, p: &AulaInk, t: &Title) -> f32 {
    let name = Words::new(11.5, p.glass_title).strong().caps(11.5 * 0.12);
    let r = name.put(
        b,
        s,
        m,
        (36.0, 74.0),
        420.0,
        Align2::LEFT_CENTER,
        Src::Str(&t.name),
    );
    let x = bx(m, r.right()).max(36.0) + 6.0;
    let ink = if t.failed { s.t.danger } else { p.chip_dim };
    let room = (REVERSE_MAX - 14.0 - x).max(40.0);
    let r = Words::new(11.0, ink).put(
        b,
        s,
        m,
        (x, 74.0),
        room,
        Align2::LEFT_CENTER,
        Src::Str(&t.more),
    );
    bx(m, r.right()).max(x)
}

/// The furthest right the Reverse key goes, so the legend keeps its room.
const REVERSE_MAX: f32 = 700.0;

/// Where the Reverse key goes after a title ending at `end` (board).
pub fn reverse_at(end: f32) -> (f32, f32, f32, f32) {
    let (x, y, w, h) = REVERSE;
    (x.max(end + 14.0).min(REVERSE_MAX), y, w, h)
}

/// The legend: what each drawn thing is (the ghost's line, the lows' and the highs'
/// swatches).
pub fn legend(b: &mut Brush, s: &Style, m: &Map, p: &AulaInk) {
    let k = m.k;
    let (mut x, y) = LEGEND;
    let words = Words::new(11.0, p.glass_title);
    for (key, sw) in [
        ("face.aula.original", None),
        ("face.aula.lows", Some(p.gold_d)),
        ("face.aula.highs", Some(p.blue_d)),
    ] {
        match sw {
            None => b.hline(
                m.p(x, 0.0).x,
                m.p(x + 16.0, 0.0).x,
                m.p(0.0, y - 4.0).y,
                1.4 * k,
                p.ghost,
            ),
            Some(c) => {
                let r = m.r(x, y - 9.0, 14.0, 10.0);
                b.rrect(r, 1.5 * k, Fill::Solid(with_alpha(c, 0.65)));
                b.rrect_stroke(r, 1.5 * k, k, c);
            }
        }
        let r = words.put(
            b,
            s,
            m,
            (x + 21.0, y),
            90.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        x = bx(m, r.right()) + 18.0;
    }
}

/// A 12 dB-per-octave Butterworth cut's response at `f`, dB: the RBJ section
/// `aula_shape` runs over the response, at `sr`.
pub fn cut_db(f: f32, sr: f32, hz: f32, high_pass: bool) -> f32 {
    use std::f64::consts::{FRAC_1_SQRT_2, TAU};
    let (f, sr, hz) = (f as f64, sr as f64, hz as f64);
    let w = TAU * hz / sr;
    let (sn, cs) = (math::sin(w), math::cos(w));
    let alpha = sn / (2.0 * FRAC_1_SQRT_2);
    let (b0, b1, b2) = if high_pass {
        ((1.0 + cs) / 2.0, -(1.0 + cs), (1.0 + cs) / 2.0)
    } else {
        ((1.0 - cs) / 2.0, 1.0 - cs, (1.0 - cs) / 2.0)
    };
    let (a0, a1, a2) = (1.0 + alpha, -2.0 * cs, 1.0 - alpha);
    let wf = TAU * f.min(0.499 * sr) / sr;
    let (c1, s1, c2, s2) = (
        math::cos(wf),
        math::sin(wf),
        math::cos(2.0 * wf),
        math::sin(2.0 * wf),
    );
    let (nr, ni) = (b0 + b1 * c1 + b2 * c2, -(b1 * s1 + b2 * s2));
    let (dr, di) = (a0 + a1 * c1 + a2 * c2, -(a1 * s1 + a2 * s2));
    let mag = ((nr * nr + ni * ni) / (dr * dr + di * di).max(1e-30)).sqrt();
    (20.0 * math::log10(mag.max(1e-12))) as f32
}

/// The tail's tone at `f` where the response is `frac` of the way through (in the DSP's
/// order), dB: the cuts that are on, and the damping's fall (`aula_shape`'s law: up to
/// 48 dB × damping at 12 kHz by the end, in proportion to frequency and time).
pub fn tone_db(spec: &EffectSpec, sr: f32, f: f32, frac: f32) -> f32 {
    let mut db = 0.0;
    let low = spec.get("low");
    if low > LOW_OFF * 1.001 {
        db += cut_db(f, sr, low, true);
    }
    let high = spec.get("high");
    if high < HIGH_OFF * 0.999 && high < 0.45 * sr {
        db += cut_db(f, sr, high, false);
    }
    db - 48.0 * spec.get("damp").clamp(0.0, 1.0) * frac.clamp(0.0, 1.0) * (f / 12_000.0)
}

/// Where the response is, in the DSP's order, `t` seconds into what is heard (reverse
/// plays it from its end).
pub fn frac_at(g: &Geo, t: f32) -> f32 {
    let f = if g.kept > 0.0 {
        (t / g.kept).clamp(0.0, 1.0)
    } else {
        1.0
    };
    if g.reverse {
        1.0 - f
    } else {
        f
    }
}

/// The Tone inset (in the glass's corner): the cuts at the start in gold, and one second
/// later (or at the end of a shorter response) the highs pulled down by damping, dashed
/// blue; the cuts' frequencies marked and printed.
#[allow(clippy::too_many_arguments)]
pub fn inset(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &AulaInk,
    g: &Geo,
    spec: &EffectSpec,
    sr: f32,
    buf: &mut String,
    at: (f32, f32, f32, f32),
) {
    let k = m.k;
    let (x, y, w, h) = at;
    let r = m.r(x, y, w, h);
    b.rrect(r, 3.0 * k, Fill::Solid(p.inset));
    b.rrect_stroke(r, 3.0 * k, k, p.grid_hi);
    Words::new(11.5, p.glass_title)
        .strong()
        .caps(11.5 * 0.1)
        .put(
            b,
            s,
            m,
            (x + 9.0, y + 17.0),
            80.0,
            Align2::LEFT_CENTER,
            Src::Key("face.aula.tone"),
        );
    let late_key = if g.kept >= LATE_S {
        "face.aula.at_1s"
    } else {
        "face.aula.at_end"
    };
    let words = Words::new(11.0, p.chip_dim);
    let lr = words.put(
        b,
        s,
        m,
        (x + w - 9.0, y + 17.0),
        110.0,
        Align2::RIGHT_CENTER,
        Src::Key(late_key),
    );
    let xb = bx(m, lr.left());
    let ly = m.p(0.0, y + 13.0).y;
    b.dashed(
        &[
            pos2(m.p(xb - 20.0, 0.0).x, ly),
            pos2(m.p(xb - 5.0, 0.0).x, ly),
        ],
        1.8 * k,
        p.blue_d,
        3.0 * k,
        2.0 * k,
    );
    let sr2 = words.put(
        b,
        s,
        m,
        (xb - 32.0, y + 17.0),
        80.0,
        Align2::RIGHT_CENTER,
        Src::Key("face.aula.start"),
    );
    let xa = bx(m, sr2.left());
    b.hline(
        m.p(xa - 20.0, 0.0).x,
        m.p(xa - 5.0, 0.0).x,
        ly,
        1.8 * k,
        p.gold_d,
    );
    let (px0, px1, py0, py1) = (x + 8.0, x + w - 8.0, y + 28.0, y + h - 22.0);
    let lo = math::log10(20.0f32);
    let hi = math::log10(20_000.0f32);
    let fx = |f: f32| px0 + (math::log10(f) - lo) / (hi - lo) * (px1 - px0);
    let fy = |db: f32| py0 + (-db).clamp(0.0, 30.0) / 30.0 * (py1 - py0);
    for f in [100.0f32, 1_000.0, 10_000.0] {
        b.vline(
            b.snap_mid(m.p(fx(f), 0.0).x),
            m.p(0.0, py0).y,
            m.p(0.0, py1).y,
            k,
            p.grid,
        );
    }
    b.hline(
        m.p(px0, 0.0).x,
        m.p(px1, 0.0).x,
        m.p(0.0, fy(0.0)).y,
        k,
        p.grid,
    );
    b.hline(
        m.p(px0, 0.0).x,
        m.p(px1, 0.0).x,
        m.p(0.0, py1).y,
        k,
        p.grid_hi,
    );
    let start = frac_at(g, 0.0);
    let late = frac_at(g, LATE_S);
    const N: usize = 81;
    let mut pts = [Pos2::ZERO; N];
    let curve = |frac: f32, pts: &mut [Pos2; N]| {
        for (i, q) in pts.iter_mut().enumerate() {
            let f = 20.0 * math::powf(1_000.0f32, i as f32 / (N - 1) as f32);
            *q = m.p(fx(f), fy(tone_db(spec, sr, f, frac)));
        }
    };
    curve(late, &mut pts);
    b.dashed(&pts, 1.5 * k, p.blue_d, 3.0 * k, 2.0 * k);
    curve(start, &mut pts);
    b.polyline(&pts, 1.8 * k, p.gold_d);
    // The cuts that are on: a mark on the start's curve, and their frequencies printed.
    let low = spec.get("low");
    let high = spec.get("high");
    let low_on = low > LOW_OFF * 1.001;
    let high_on = high < HIGH_OFF * 0.999 && high < 0.45 * sr;
    for (on, f) in [(low_on, low), (high_on, high)] {
        if on {
            let c = m.p(fx(f), fy(tone_db(spec, sr, f, start)));
            b.circle(c, 3.0 * k, Fill::Solid(p.white));
            b.circle_stroke(c, 3.0 * k, k, p.inset);
        }
    }
    let axis = Words::new(11.0, p.axis).mono();
    let mut taken: [Option<(f32, f32)>; 3] = [None; 3];
    let labels = [
        (if low_on { low } else { 100.0 }, low_on),
        (if high_on { high } else { 10_000.0 }, high_on),
        (1_000.0, false),
    ];
    for (i, (f, unit)) in labels.into_iter().enumerate() {
        buf.clear();
        if unit {
            controls::write_readout(f, "Hz", buf);
        } else if f >= 1_000.0 {
            let _ = write!(buf, "{:.0}k", f / 1_000.0);
        } else {
            let _ = write!(buf, "{f:.0}");
        }
        let cx = fx(f).clamp(px0 + 24.0, px1 - 24.0);
        let half = 4.0 + 3.6 * buf.chars().count() as f32;
        let span = (cx - half, cx + half);
        if taken
            .iter()
            .flatten()
            .any(|(a, z)| span.0 < *z + 4.0 && span.1 > *a - 4.0)
        {
            continue;
        }
        taken[i] = Some(span);
        axis.put(
            b,
            s,
            m,
            (cx, py1 + 15.0),
            80.0,
            Align2::CENTER_CENTER,
            Src::Str(buf),
        );
    }
}

/// Where a chip may go: its left (or right, `end`) and top on the board.
type Spot = (f32, f32, bool);

/// The parameter's menu on a handle (ADR 0027, 0057, 0062): automate, type, reset,
/// modulate, learn — and the learn mode's outline and click. What was chosen (`None` while
/// the learn mode has the click).
fn offer(
    ui: &egui::Ui,
    s: &Style,
    host: &mut dyn FxHost,
    key: &str,
    name: &str,
    resp: &egui::Response,
) -> Option<auto::Choice> {
    if host.learn_idle(key)
        && !resp.secondary_clicked()
        && !egui::Popup::is_any_open(ui.ctx())
        && !auto::probe::noting_learn()
    {
        return None;
    }
    let info = host.spec().param(key)?;
    let v = host.spec().get(key);
    let span = info.max - info.min;
    let pos = if span > 0.0 {
        ((v - info.min) / span).clamp(0.0, 1.0)
    } else {
        0.0
    };
    let mut rings = [(0.0, egui::Color32::TRANSPARENT); crate::views::modulator::MAX_RINGS];
    let modulation = host.modulation(key, pos, s, &mut rings).map(|(m, _)| m);
    auto::probe::note_learn(name, modulation.and_then(|m| m.learn).is_some());
    if let Some(l) = modulation.and_then(|m| m.learn) {
        if l.mode {
            if auto::learn_spot(ui, resp.rect, resp.id, l) {
                host.modulate(key, auto::Choice::Learn, resp.rect);
            }
            return None;
        }
        if l.mapped {
            auto::learn_mark_over(ui, resp.rect, ui.clip_rect());
        }
    }
    auto::menu(
        ui,
        resp,
        auto::Offer {
            automated: host.automated(key),
            typing: true,
            modulation,
        },
    )
}

impl Glass {
    /// The five handles: each placed where its control acts, its chip beside the tail
    /// where it covers no data and no other word, and its gestures — drag (Shift: finely),
    /// double-click for the default, Ctrl+click or the menu to type, the menu's automate,
    /// modulate and learn — each change one undo step.
    #[allow(clippy::too_many_arguments)]
    pub fn handles(
        &mut self,
        host: &mut dyn FxHost,
        ui: &mut egui::Ui,
        s: &Style,
        m: &Map,
        p: &AulaInk,
        g: &Geo,
        forbid: &[Rect],
    ) {
        let ctx = ui.ctx().clone();
        let mut placed: [Rect; 5] = [Rect::NOTHING; 5];
        for grip in Grip::ALL {
            let key = grip.key();
            let i = grip.index();
            let v = host.spec().get(key);
            let name = host
                .spec()
                .param(key)
                .map_or("", |q| frame::tr(q.label_key));
            let xl = g.x(g.pre + g.kept);
            let (c, lit, spots): (Pos2, bool, [Option<Spot>; 6]) = match grip {
                Grip::Predelay => {
                    let x = g.x(g.pre);
                    (
                        pos2(x, RY),
                        false,
                        [
                            Some((x + 10.0, RY - 2.0, false)),
                            Some((x - 10.0, RY - 2.0, true)),
                            None,
                            None,
                            None,
                            None,
                        ],
                    )
                }
                Grip::Length => (
                    pos2(xl, RY),
                    false,
                    [
                        Some((xl - 12.0, RY - 2.0, true)),
                        Some((xl + 12.0, RY - 2.0, false)),
                        None,
                        None,
                        None,
                        None,
                    ],
                ),
                Grip::Attack => {
                    let t = g.pre + v.max(0.0) / 1000.0;
                    let x = g.x(t);
                    let y = (self.edge_at(g, t) + 1.0).clamp(Y0, YF);
                    // Above the plot, as the board; beside its dot when the dot is low (a
                    // reversed response starts quiet), so the chip stays by what it moves.
                    let top = [
                        Some((x + 10.0, Y0 - 24.0, false)),
                        Some((x - 10.0, Y0 - 24.0, true)),
                    ];
                    let near = [
                        Some((x + 12.0, y - 34.0, false)),
                        Some((x + 14.0, y - 10.0, false)),
                    ];
                    let (a, b) = if y > (Y0 + YF) * 0.5 {
                        (near, top)
                    } else {
                        (top, near)
                    };
                    (pos2(x, y), true, [a[0], a[1], b[0], b[1], None, None])
                }
                Grip::Decay => {
                    let t = g.pre + g.kept * g.decay_share();
                    let x = g.x(t);
                    let y = self.edge_at(g, t).clamp(Y0, YF);
                    (
                        pos2(x, y),
                        true,
                        [
                            Some((x + 12.0, y - 34.0, false)),
                            Some((x - 12.0, y - 34.0, true)),
                            Some((x + 12.0, y - 58.0, false)),
                            Some((x - 12.0, y - 58.0, true)),
                            // Under its dot, when the inset or a chip has the space above.
                            Some((x + 12.0, y + 14.0, false)),
                            Some((x - 12.0, y + 14.0, true)),
                        ],
                    )
                }
                Grip::Gate => {
                    let y = if g.gate > GATE_OFF {
                        Geo::y(g.gate)
                    } else {
                        YF
                    };
                    (
                        pos2(X1 - 4.0, y),
                        false,
                        [
                            Some((xl - 14.0, y - 24.0, true)),
                            Some((X1 - 14.0, y - 24.0, true)),
                            Some((X1 - 14.0, y + 6.0, true)),
                            Some((xl - 14.0, y + 6.0, true)),
                            None,
                            None,
                        ],
                    )
                }
            };
            self.buf.clear();
            grip.write(v, &mut self.buf);
            let w = chip_size(&ctx, s, m, p, name, &self.buf);
            let rect_of = |(x, y, end): Spot| {
                let left = if end { x - w } else { x };
                Rect::from_min_size(pos2(left, y), vec2(w, 20.0))
            };
            // Where a chip may go: inside the glass, off the title row, the inset and the
            // chips put already, and (when it can) off the data.
            let clear = |r: Rect| {
                let (gx, gy, gw, _) = GLASS;
                r.left() >= X0 - 4.0
                    && r.right() <= gx + gw - 6.0
                    && r.top() >= gy + 6.0
                    && r.bottom() <= RY + 20.0
                    && !forbid.iter().any(|f| f.expand(3.0).intersects(r))
                    && !placed.iter().any(|f| f.expand(4.0).intersects(r))
            };
            let first = spots[0].map(rect_of).unwrap_or(Rect::NOTHING);
            let mut each = spots.iter().flatten().map(|sp| rect_of(*sp));
            let at = each
                .clone()
                .find(|r| clear(*r) && !self.on_data(*r))
                .or_else(|| each.find(|r| clear(*r)))
                .unwrap_or(first);
            placed[i] = at;
            self.chips[i] = at;
            let hit = m.r(c.x - 9.0, c.y - 9.0, 18.0, 18.0).union(m.r(
                at.left(),
                at.top(),
                at.width(),
                at.height(),
            ));
            self.handles[i] = hit;
            self.dots[i] = m.p(c.x, c.y);
            let resp = ui.interact(hit, ui.id().with(("aula-grip", i)), Sense::click_and_drag());
            resp.widget_info(|| egui::WidgetInfo::slider(true, f64::from(v), name));
            let held = self.drag.is_some_and(|d| d.grip == grip);
            self.gesture(host, ui, s, m, g, grip, v, name, &resp);
            let st = State::of(&resp, false);
            let hot = st.hovered || held || resp.dragged();
            // The value written again: the gesture may have changed it.
            let now = host.spec().get(key);
            self.buf.clear();
            grip.write(now, &mut self.buf);
            crate::kit::with_brush(ui.painter(), |b| {
                let k = m.k;
                let sc = m.p(c.x, c.y);
                let r = if hot { 6.0 } else { 5.0 };
                b.circle(sc, (r + 1.5) * k, Fill::Solid(p.glass));
                b.circle(sc, r * k, Fill::Solid(if lit { p.white } else { p.cream }));
                chip(b, s, m, p, at, name, &self.buf, hot);
                if st.focused {
                    crate::kit::focus_ring(
                        b,
                        m.r(at.left(), at.top(), at.width(), at.height()),
                        3.0 * k,
                        s,
                    );
                }
            });
        }
    }
}

impl Glass {
    /// What a handle's gestures do to its parameter.
    #[allow(clippy::too_many_arguments)]
    fn gesture(
        &mut self,
        host: &mut dyn FxHost,
        ui: &mut egui::Ui,
        s: &Style,
        m: &Map,
        g: &Geo,
        grip: Grip,
        v: f32,
        name: &str,
        resp: &egui::Response,
    ) {
        let key = grip.key();
        let default = host.spec().param(key).map_or(v, |q| q.default);
        if resp.drag_started() {
            let from = ui
                .input(|i| i.pointer.press_origin())
                .or(resp.interact_pointer_pos());
            if let Some(from) = from {
                self.drag = Some(Drag {
                    grip,
                    from,
                    start: v,
                    gated: g.gated,
                });
                self.held = Some(g.span);
            }
        }
        if let (Some(d), Some(at), true) = (self.drag, resp.interact_pointer_pos(), resp.dragged())
        {
            if d.grip == grip {
                let fine = ui.input(|i| i.modifiers.shift);
                let to = dragged(g, &d, at, m, fine);
                if to != v {
                    host.set(key, to, Some(key));
                }
            }
        }
        if resp.drag_stopped() && self.drag.is_some_and(|d| d.grip == grip) {
            self.drag = None;
            self.held = None;
            host.end_gesture();
        }
        if resp.double_clicked() && v != default {
            host.set(key, default, None);
        }
        // Typing: a Ctrl+click (⌘ on a Mac) or the menu's *Type a value…* opens the kit's
        // field over the chip's value on the pass after it.
        let next = resp.id.with("cantus-type-next");
        let open = ui
            .ctx()
            .data_mut(|d| d.remove_temp::<bool>(next))
            .unwrap_or(false);
        let ask = |ui: &egui::Ui| {
            ui.ctx().data_mut(|d| d.insert_temp(next, true));
            ui.ctx().request_repaint();
        };
        if resp.clicked() && ui.input(|i| i.modifiers.command) {
            ask(ui);
        }
        match offer(ui, s, host, key, name, resp) {
            Some(auto::Choice::Automate) => host.automate(key),
            Some(auto::Choice::Type) => ask(ui),
            Some(auto::Choice::Reset) => host.set(key, default, None),
            Some(c) => host.modulate(key, c, resp.rect),
            None => {}
        }
        let at = self.chips[grip.index()];
        let pill = m.r(at.left(), at.top(), at.width(), at.height());
        if let Some(x) =
            controls::typing_with(ui, resp, pill, s, grip.unit(), |b| grip.write(v, b), open)
        {
            let info = host.spec().param(key);
            let (lo, hi) = info.map_or((x, x), |q| (q.min, q.max));
            host.set(key, x.clamp(lo, hi), None);
        }
        if resp.hovered() || resp.dragged() {
            ui.ctx().set_cursor_icon(match grip {
                Grip::Decay | Grip::Gate => egui::CursorIcon::ResizeVertical,
                _ => egui::CursorIcon::ResizeHorizontal,
            });
            let now = host.spec().get(key);
            hint::set(ui.ctx(), name, Caps::PARAM, resp.dragged(), |b| {
                grip.write(now, b);
                b.push_str(" \u{b7} ");
                b.push_str(frame::tr(grip.tip()));
                Ok(())
            });
        }
    }
}

/// The value a drag of a handle from `d.from` to `at` (screen) sets: across for the
/// times (the handle follows the pointer), down and up for the decay and the gate; with
/// Shift a tenth as far.
fn dragged(g: &Geo, d: &Drag, at: Pos2, m: &Map, fine: bool) -> f32 {
    let rate = if fine { 0.1 } else { 1.0 };
    let dx = (at.x - d.from.x) / m.k * rate;
    let dy = (at.y - d.from.y) / m.k * rate;
    let round = |v: f32, step: f32| (v / step).round() * step;
    match d.grip {
        Grip::Predelay | Grip::Attack => {
            let top = if d.grip == Grip::Predelay {
                500.0
            } else {
                1_000.0
            };
            let ms = d.start + dx / g.pxs() * 1_000.0;
            round(ms, if fine { 0.1 } else { 1.0 }).clamp(0.0, top)
        }
        Grip::Length => {
            let l = d.start + dx / g.pxs() / d.gated.max(1e-3);
            round(l, 0.001).clamp(0.02, 1.0)
        }
        Grip::Decay => {
            // The decay's extra fall at the handle: −60 dB × share × (1/d − 1).
            let share = DECAY_AT;
            let e0 = -60.0 * share * (1.0 / d.start.max(0.01) - 1.0);
            let e = (e0 - dy / Geo::pdb()).min(0.0);
            round(1.0 / (1.0 - e / (60.0 * share)), 0.001).clamp(0.05, 1.0)
        }
        Grip::Gate => {
            let start = if d.start <= GATE_OFF {
                -FLOOR
            } else {
                d.start.max(-FLOOR)
            };
            let y = (at.y - m.p(0.0, 0.0).y) / m.k;
            if !fine && y > YF + 6.0 {
                return GATE_OFF;
            }
            let db = start - dy / Geo::pdb();
            round(db, if fine { 0.1 } else { 1.0 }).clamp(-FLOOR, -12.0)
        }
    }
}
