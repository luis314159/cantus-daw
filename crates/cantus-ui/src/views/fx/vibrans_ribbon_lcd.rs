//! The pitch ribbon's LCD (round 51): the note's scale in cents and in seconds from its start,
//! the ribbon — the two channels' pitch and the surface between them, turned over where they
//! cross —, the dry note as strong as its share, the three measures over the knobs that set
//! them, and a bead a channel where the unit is now.

use super::super::super::board::{Map, Words};
use super::super::super::modfx;
use super::geo::{make_room, Curves, Geo, CY, H, PX0, PX1};
use super::{halo, pitch_at, Now, LCD};
use super::{Brush, Fill, Pos2, Rect, Style, VibransInk, VibransSettings};
use crate::kit::color::{mix, with_alpha};
use crate::kit::text::Src;
use cantus_dsp::modfx_lfo::Rate;
use egui::{pos2, Align2, Color32};
use std::cmp::Ordering;
use std::fmt::Write as _;

/// The measures' marks, and the baseline of their words.
const MARKS: f32 = 100.0;
const WORDS: f32 = 90.0;

/// The LCD and everything on it. Where the left bead stands (infinite with none).
#[allow(clippy::too_many_arguments)]
pub(super) fn lcd(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &VibransInk,
    vs: &VibransSettings,
    g: &Geo,
    now: Option<Now>,
    curves: &Curves,
    buf: &mut String,
) -> Pos2 {
    pane(b, m, p);
    axes(b, s, m, p, g, buf);
    ribbon(b, m, p, vs, g, curves);
    note(b, s, m, p, vs, g);
    let nowhere = pos2(f32::INFINITY, f32::INFINITY);
    if vs.depth_cents <= 0.0 {
        let at = (0.5 * (g.x(0.0) + PX1), WORDS);
        let words = Words::new(12.0, p.l_ink);
        let mid = Align2::CENTER_CENTER;
        words.put(b, s, m, at, 700.0, mid, Src::Key("vibrans.idle"));
        return nowhere;
    }
    marks(b, m, p, g);
    measures(b, s, m, p, vs, g, buf);
    now.map_or(nowhere, |n| beads(b, m, p, vs, g, n))
}

/// The pane: lit from behind in the dark rooms, under the card's edge.
fn pane(b: &mut Brush, m: &Map, p: &VibransInk) {
    let (x, y, w, h) = LCD;
    let r = m.r(x, y, w, h);
    let edge = m.r(x - 1.0, y - 1.0, w + 2.0, h + 2.0);
    b.rrect(edge, m.s(5.0), Fill::Solid(p.lcd_edge));
    b.rrect(r, m.s(4.0), Fill::V(p.lcd0, p.lcd1));
    if !p.light {
        let lamp = [
            (0.0, with_alpha(p.lamp, 0.16)),
            (1.0, with_alpha(p.lamp, 0.0)),
        ];
        b.radial(r, r.center(), r.size() * 0.55, &lamp, 16);
    }
    let deep = with_alpha(p.black, if p.light { 0.10 } else { 0.30 });
    let shade = Fill::V(deep, with_alpha(p.black, 0.0));
    b.rrect(m.r(x, y, w, 9.0), m.s(4.0), shade);
}

/// The cents, five lines of them, and the seconds from the note.
fn axes(b: &mut Brush, s: &Style, m: &Map, p: &VibransInk, g: &Geo, buf: &mut String) {
    let k = m.k;
    let number = Words::new(11.0, p.ax).mono_strong();
    let unit = Words::new(11.0, p.ax);
    let (left, right) = (m.p(PX0, 0.0).x, m.p(PX1, 0.0).x);
    let end = Align2::RIGHT_CENTER;
    for q in [-1.0f32, -0.5, 0.0, 0.5, 1.0] {
        let y = CY - q * H;
        let ink = if q == 0.0 { p.grid_hi } else { p.grid };
        b.hline(left, right, m.p(0.0, y).y, k, ink);
        let c = q * g.cents;
        buf.clear();
        let sign = match q.total_cmp(&0.0) {
            Ordering::Less => "\u{2212}",
            Ordering::Equal => "",
            Ordering::Greater => "+",
        };
        let _ = write!(buf, "{sign}{:.0}", c.abs());
        number.put(b, s, m, (PX0 - 10.0, y + 4.0), 40.0, end, Src::Str(buf));
    }
    let cents = Src::Key("face.vibrans.cents");
    unit.put(b, s, m, (PX0 - 10.0, LCD.1 + 22.0), 40.0, end, cents);
    let step = g.step();
    let (top, foot) = (m.p(0.0, CY - H).y, m.p(0.0, CY + H).y);
    let base = LCD.1 + LCD.3 - 11.0;
    for i in 0..9 {
        let t = f64::from(i) * step;
        if t > g.end() + 1e-6 {
            break;
        }
        let x = g.x(t);
        if i > 0 {
            b.vline(m.p(x, 0.0).x, top, foot, k, p.grid);
        }
        if x >= PX1 - 12.0 {
            continue;
        }
        buf.clear();
        let digits = match step {
            0.25 => 2,
            v if v < 1.0 => 1,
            _ => 0,
        };
        let digits = if i == 0 { 0 } else { digits };
        let _ = write!(buf, "{t:.digits$}");
        pair(b, s, m, (x, base), (&number, buf.as_str()), (&unit, "s"));
    }
}

/// A number and its unit as one, `x` in their middle.
fn pair(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    (x, y): (f32, f32),
    (number, value): (&Words, &str),
    (small, unit): (&Words, &str),
) {
    let first = number.width(b, s, m, Src::Str(value)) + super::UNIT_GAP;
    let from = x - 0.5 * (first + small.width(b, s, m, Src::Str(unit)));
    number.run(b, s, m, (from, y), Src::Str(value));
    small.run(b, s, m, (from + first, y), Src::Str(unit));
}

/// The measured cycle's shade, the rise's cone, the surface between the two channels and
/// their edges.
fn ribbon(b: &mut Brush, m: &Map, p: &VibransInk, vs: &VibransSettings, g: &Geo, curves: &Curves) {
    let k = m.k;
    let wet = 0.30 + 0.70 * vs.mix.clamp(0.0, 1.0);
    let moves = vs.depth_cents > 0.0;
    if moves {
        let shade = with_alpha(p.acc, if p.light { 0.09 } else { 0.10 });
        let cycle = Rect::from_min_max(m.p(g.x(g.a), CY - H), m.p(g.x(g.b), CY + H));
        b.rect(cycle, Fill::Solid(shade));
        let edge = |up: f32| {
            let start = if g.rise > 0.0 { 0.0 } else { g.reach };
            [
                m.p(g.x(0.0), CY - up * start),
                m.p(g.x(g.rise), CY - up * g.reach),
                m.p(PX1, CY - up * g.reach),
            ]
        };
        // With no rise its first two corners are one.
        let from = usize::from(g.rise <= 0.0);
        let (high, low) = (edge(1.0), edge(-1.0));
        let cone = with_alpha(p.wave, if p.light { 0.06 } else { 0.07 });
        b.between(&high[from..], &low[from..], cone);
        for line in [&high[from..], &low[from..]] {
            b.polyline(line, k, with_alpha(p.wave, 0.55));
        }
    }
    let [left, right] = &curves.lines;
    if moves && vs.spread > 0.0 {
        surface(b, m, p, wet, curves);
        b.polyline(right, 1.8 * k, with_alpha(p.wave2, wet));
    }
    let ink = with_alpha(p.wave, wet);
    if p.glow > 0.0 {
        let glow = with_alpha(p.acc, 0.45 * p.glow * wet);
        b.glow_polyline(left, 2.8 * k, ink, glow, 8.0 * k);
    } else {
        b.polyline(left, 2.8 * k, ink);
    }
}

/// The surface between the channels: a stretch from each crossing to the next, in the colour
/// of the channel that is above, lit from above.
fn surface(b: &mut Brush, m: &Map, p: &VibransInk, wet: f32, curves: &Curves) {
    for side in &curves.sides {
        let (ink, op) = if side.left {
            (p.face0, p.fop0)
        } else {
            (p.face1, p.fop1)
        };
        let tint = [
            with_alpha(mix(ink, p.white, 0.30), op * wet),
            with_alpha(ink, op * 0.72 * wet),
            with_alpha(mix(ink, p.black, 0.25), op * wet),
        ];
        let at = |y: f32| -> Color32 {
            let t = ((y - CY) / 100.0).clamp(-1.0, 1.0);
            let to = if t < 0.0 { tint[0] } else { tint[2] };
            tint[1].lerp_to_gamma(to, t.abs())
        };
        let points = &curves.surface[side.from..side.to];
        // The middle row lies on the middle line where the surface crosses it, so the light
        // bends there and nowhere else.
        b.grid(points.len(), 3, |i, j| {
            let [x, l, r] = points[i];
            let y = match j {
                0 => l,
                1 => CY.clamp(l.min(r), l.max(r)),
                _ => r,
            };
            (m.p(x, y), at(y))
        });
    }
}

/// The dry note, as strong as its share, and where the note starts.
fn note(b: &mut Brush, s: &Style, m: &Map, p: &VibransInk, vs: &VibransSettings, g: &Geo) {
    let k = m.k;
    let x = g.x(0.0);
    if vs.mix < 1.0 {
        let share = 0.25 + 0.75 * (1.0 - vs.mix.max(0.0));
        let (from, to) = (m.p(x, CY), m.p(PX1, CY));
        b.segment(from, to, 2.2 * k, with_alpha(p.l_ink, share), true);
    }
    let line = [m.p(x, CY - H), m.p(x, CY + H + 6.0)];
    let ink = with_alpha(p.l_ink, 0.75);
    b.dashed(&line, 1.2 * k, ink, 3.0 * k, 3.5 * k);
    // Before the note, where the ribbon is flat.
    let words = Words::new(11.0, p.ax).strong().caps(1.21);
    let at = (x - 8.0, CY + H - 8.0);
    let key = Src::Key("face.vibrans.note_on");
    words.put(b, s, m, at, 100.0, Align2::RIGHT_CENTER, key);
}

/// The marks the measures are of: the rise, one cycle, and the depth from crest to trough.
fn marks(b: &mut Brush, m: &Map, p: &VibransInk, g: &Geo) {
    let k = m.k;
    let y = |by: f32| m.p(0.0, by).y;
    let mut span = |x0: f32, x1: f32, ink: Color32| {
        let (x0, x1) = (m.p(x0, 0.0).x, m.p(x1, 0.0).x);
        b.hline(x0, x1, y(MARKS), 1.3 * k, ink);
        for x in [x0, x1] {
            b.vline(x, y(MARKS - 4.0), y(MARKS + 4.0), 1.3 * k, ink);
        }
    };
    let (start, end) = (g.x(0.0), g.x(g.rise));
    if g.rise > 0.0 {
        span(start, end, p.wave);
    }
    span(g.x(g.a), g.x(g.b), p.l_ink);
    let crest = CY - g.reach;
    if g.rise > 0.0 && crest - 9.0 > MARKS + 4.0 {
        // Down to the handle that sets it.
        let ink = with_alpha(p.wave, 0.5);
        let x = m.p(end, 0.0).x;
        b.vline(x, y(MARKS + 4.0), y(crest - 9.0), k, ink);
    }
    let trough = CY + g.reach;
    let x = m.p(g.dx, 0.0).x;
    b.vline(x, y(MARKS - 3.0), y(crest), k, with_alpha(p.l_ink, 0.45));
    // Over the ribbon, on a line of the pane's own colour.
    let under = with_alpha(if p.light { p.white } else { p.lcd1 }, 0.7);
    let (from, to) = (pos2(x, y(crest + 1.0)), pos2(x, y(trough - 1.0)));
    if g.reach > 1.0 {
        b.segment(from, to, 5.0 * k, under, false);
        b.segment(from, to, 1.6 * k, p.l_ink, false);
    }
    if g.reach > 7.0 {
        for (tip, by) in [(crest, 6.0), (trough, -6.0)] {
            let point = [
                m.p(g.dx - 4.0, tip + by),
                m.p(g.dx, tip),
                m.p(g.dx + 4.0, tip + by),
            ];
            b.polyline(&point, 1.6 * k, p.l_ink);
        }
    }
}

/// What is measured over the note.
#[derive(Copy, Clone, Debug, PartialEq)]
pub(super) enum Measure {
    Rise,
    Cycle,
    Depth,
}

/// Words set one after the other on [`WORDS`], or only measured when they start nowhere yet.
struct Run<'a> {
    b: &'a mut Brush,
    s: &'a Style,
    m: &'a Map,
    from: Option<f32>,
    /// How far they go.
    x: f32,
}

impl Run<'_> {
    fn say(&mut self, words: &Words, src: Src<'_>, then: f32) {
        if let Some(from) = self.from {
            let at = (from + self.x, WORDS);
            words.run(self.b, self.s, self.m, at, src);
        }
        self.x += words.width(self.b, self.s, self.m, src) + then;
    }
}

/// One measure's words from `from` (`None`: only measured); how wide they are.
#[allow(clippy::too_many_arguments)]
pub(super) fn measure(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &VibransInk,
    vs: &VibransSettings,
    g: &Geo,
    what: Measure,
    from: Option<f32>,
    buf: &mut String,
) -> f32 {
    let name = Words::new(11.0, p.ax).strong().caps(0.99);
    let value = Words::new(12.0, p.l_ink).mono_strong();
    let small = Words::new(11.0, p.ax);
    let mut run = Run {
        b,
        s,
        m,
        from,
        x: 0.0,
    };
    let (key, mut unit) = match what {
        Measure::Rise => ("face.vibrans.rise", "ms"),
        Measure::Cycle => ("face.vibrans.cycle", "ms"),
        Measure::Depth => ("face.vibrans.depth", "ct"),
    };
    run.say(&name, Src::Key(key), 7.0);
    buf.clear();
    let _ = match what {
        Measure::Rise => write!(buf, "{:.0}", vs.rise_ms),
        Measure::Depth => write!(buf, "\u{b1}{:.0}", vs.depth_cents),
        Measure::Cycle => {
            // With the song: its note value, then how long that is.
            if let Rate::Beats(beats) = vs.lfo.rate {
                let note = modfx::div_word(modfx::div_of(beats));
                run.say(&value, Src::Str(note), 15.2);
            }
            let ms = 1000.0 / g.f;
            if ms < 9_999.5 {
                write!(buf, "{ms:.0}")
            } else {
                unit = "s";
                write!(buf, "{:.1}", ms / 1000.0)
            }
        }
    };
    run.say(&value, Src::Str(buf), super::UNIT_GAP);
    run.say(&small, Src::Str(unit), 0.0);
    run.x
}

/// The three measures' words in one line, each over what it measures, making room for each
/// other.
fn measures(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &VibransInk,
    vs: &VibransSettings,
    g: &Geo,
    buf: &mut String,
) {
    let (what, at, wide, n) = placed(b, s, m, p, vs, g, buf);
    for ((what, at), wide) in what.into_iter().zip(at).zip(wide).take(n) {
        let from = Some(at - 0.5 * wide);
        measure(b, s, m, p, vs, g, what, from, buf);
    }
}

/// The measures shown, left to right: what, their middles, their widths, how many.
pub(super) fn placed(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &VibransInk,
    vs: &VibransSettings,
    g: &Geo,
    buf: &mut String,
) -> ([Measure; 3], [f32; 3], [f32; 3], usize) {
    let mut all = [
        (0.5 * (g.x(g.a) + g.x(g.b)), Measure::Cycle),
        (g.dx, Measure::Depth),
        (0.5 * (g.x(0.0) + g.x(g.rise)), Measure::Rise),
    ];
    // No rise, no measure of it.
    let n = if g.rise > 0.0 { 3 } else { 2 };
    all[..n].sort_by(|a, b| a.0.total_cmp(&b.0));
    let what = all.map(|q| q.1);
    let mut at = all.map(|q| q.0);
    let mut wide = [0.0; 3];
    for (wide, what) in wide.iter_mut().zip(what).take(n) {
        *wide = measure(b, s, m, p, vs, g, what, None, buf);
    }
    make_room(&mut at[..n], &wide[..n]);
    (what, at, wide, n)
}

/// Where the unit is now: in the measured cycle at its phase, at full depth; while the depth
/// still rises, on the rise instead — its height right as an envelope, not as a phase (the LFO
/// does not start again with the note).
pub(super) fn place(vs: &VibransSettings, g: &Geo, now: &Now) -> (f32, [f32; 2]) {
    let [left, right] = now.phase;
    if g.rise > 0.0 && now.rise < 1.0 {
        let t = f64::from(now.rise) * g.rise;
        let (l, r) = pitch_at(vs, t * g.f);
        let far = now.rise * g.reach;
        return (g.x(t), [CY - l * far, CY - r * far]);
    }
    let y = |phase: f64| CY - pitch_at(vs, phase).0 * g.reach;
    (g.x(g.turn(left)), [y(left), y(right)])
}

/// The line where the unit is and a bead a channel on it. Where the left one stands.
fn beads(b: &mut Brush, m: &Map, p: &VibransInk, vs: &VibransSettings, g: &Geo, now: Now) -> Pos2 {
    let k = m.k;
    let (x, [left, right]) = place(vs, g, &now);
    let (from, to) = (m.p(x, CY - H), m.p(x, CY + H));
    b.segment(from, to, 1.2 * k, with_alpha(p.l_ink, 0.8), false);
    let mut bead = |y: f32, ink: Color32, r: f32| {
        let c = m.p(x, y);
        if p.glow > 0.0 {
            halo(b, c, r * k, 9.0 * k, with_alpha(ink, p.glow));
        }
        let ring = if p.light { p.white } else { p.lcd1 };
        b.dot(c, (r + 1.4) * k, ring);
        let lit = if p.light {
            ink
        } else {
            mix(ink, p.white, 0.35)
        };
        b.dot(c, r * k, lit);
        c
    };
    if vs.spread > 0.0 {
        bead(right, p.wave2, 4.0);
    }
    bead(left, p.wave, 4.8)
}
