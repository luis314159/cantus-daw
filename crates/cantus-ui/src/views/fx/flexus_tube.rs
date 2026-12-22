//! Flexus's tube (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces3/flexus-A.png`, «Abanico»): one CRT that draws what a flanger is.
//! Across, the wet's delay against the dry (through zero −5 … +5 ms, the lime zero line where
//! they meet; plain, 0 … the longest delay, every point behind the dry); up, frequency on a
//! log axis. The comb's notches are a fan of curves — at odd multiples of 1/2|τ|, or at whole
//! multiples of 1/|τ| when the wet comes back upside down — rushing up as the delay closes on
//! zero (the jet). The sweep's reach is a shaded band, «now» a needle (the unit's telemetry)
//! with three ghosts where it just was, its notches lit where it crosses them and named in
//! the gutter; the peaks the feedback rings are dashed between the notches, brighter as it
//! rises.
//!
//! Everything here is the unit's: the law is the dry and the wet's sum,
//! `g_d + σ·g_w·z / (1 − f·z)` with `z = e^{−jωτ}`, whose size runs monotonically between
//! `z = 1` and `z = −1` — so the notches sit at one of them and the peaks at the other, and
//! the depth of the cut is their ratio. The picture is made from the settings and kept as
//! drawn until they change; the needle and its ghosts move only with the unit's blocks.

use super::super::board::{Map, Words};
use crate::kit::color::with_alpha;
use crate::kit::skin::boards::FlexusInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use cantus_dsp::flexus::{FlexusSettings, TZ_CENTRE_MS};
use egui::{pos2, vec2, Align2, Pos2, Rect, Vec2};
use std::fmt::Write as _;

/// The tube's bezel on the board (x, y, w, h).
pub const TUBE: (f32, f32, f32, f32) = (186.0, 50.0, 628.0, 308.0);
/// The glass inside it.
const GLASS: (f32, f32, f32, f32) = (196.0, 60.0, 608.0, 288.0);
/// The plot: the delay across from `PX0` to `PX1`, frequency up from `PY1` (20 Hz) to `PY0`
/// (20 kHz).
pub const PX0: f32 = 250.0;
pub const PX1: f32 = 738.0;
pub const PY0: f32 = 98.0;
pub const PY1: f32 = 310.0;
const F_LO: f32 = 20.0;
const F_HI: f32 = 20_000.0;
/// The fan's curves on each side, and the points along each.
const ORDERS: usize = 14;
const STEPS: usize = 161;
/// The lit notches on the needle, and those named in the gutter.
const LIT: usize = 6;
pub const NAMED: usize = 3;
/// The frequency grid and its words.
const GRID_HZ: [(f32, &str); 8] = [
    (50.0, "50"),
    (100.0, "100"),
    (200.0, "200"),
    (500.0, "500"),
    (1_000.0, "1k"),
    (2_000.0, "2k"),
    (5_000.0, "5k"),
    (10_000.0, "10k"),
];

/// The delay axis, ms: through zero −5 … +5 round the dry; plain 0 … 5, 10 or 15 (the
/// smallest that holds the sweep's longest delay).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Axis {
    pub lo: f32,
    pub hi: f32,
}

impl Axis {
    pub fn of(fs: &FlexusSettings) -> Axis {
        if fs.through_zero {
            return Axis {
                lo: -TZ_CENTRE_MS,
                hi: TZ_CENTRE_MS,
            };
        }
        let top = fs.delay_ms.clamp(0.05, 5.0) + fs.depth_ms.clamp(0.0, 10.0);
        let hi = if top <= 5.0 {
            5.0
        } else if top <= 10.0 {
            10.0
        } else {
            15.0
        };
        Axis { lo: 0.0, hi }
    }

    /// The board's x of a delay (ms).
    pub fn x(&self, ms: f32) -> f32 {
        PX0 + (ms - self.lo) / (self.hi - self.lo) * (PX1 - PX0)
    }

    /// The step between the numbered ticks: 2 ms through zero, a fifth of the axis plain.
    fn step(&self) -> f32 {
        if self.lo < 0.0 {
            2.0
        } else {
            self.hi / 5.0
        }
    }
}

/// The board's y of `f` Hz.
pub fn fy(f: f32) -> f32 {
    let u = cantus_dsp::math::log10(f.max(1.0) / F_LO) / 3.0;
    PY1 - u * (PY1 - PY0)
}

/// Where the comb's notches and peaks fall for the unit's mix, polarity and feedback, and
/// how deep it cuts.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Law {
    /// The notches at odd multiples of 1/2|τ| (`z = −1`); else at whole multiples of 1/|τ|.
    pub odd: bool,
    /// How deep the notches cut, 0 (the dry or the wet alone: no comb) … 1 (24 dB or more).
    pub depth: f32,
    /// How hard the feedback rings the peaks between them, 0 … 0.95.
    pub ring: f32,
}

impl Law {
    pub fn of(fs: &FlexusSettings) -> Law {
        let (gd, gw) = cantus_dsp::concentus::mix_gains(fs.mix.clamp(0.0, 1.0));
        let sigma = if fs.invert { -1.0 } else { 1.0 };
        let fb = fs.feedback.clamp(-0.95, 0.95);
        // |y(z)| on the unit circle is monotonic in cos ωτ: its ends are the comb's extremes.
        let y = |z: f32| (gd + sigma * gw * z / (1.0 - fb * z)).abs();
        let (at_minus, at_plus) = (y(-1.0), y(1.0));
        let odd = at_minus <= at_plus;
        let (lo, hi) = if odd {
            (at_minus, at_plus)
        } else {
            (at_plus, at_minus)
        };
        let depth = if gw <= 0.0 || hi <= 0.0 {
            0.0
        } else {
            let db = 20.0 * cantus_dsp::math::log10(hi / lo.max(hi * 1e-4));
            (db / 24.0).clamp(0.0, 1.0)
        };
        Law {
            odd,
            depth,
            ring: fb.abs(),
        }
    }

    /// The `k`-th notch (from 1) at a delay of `tau` ms, Hz.
    pub fn notch(&self, k: usize, tau: f32) -> f32 {
        let t = tau.abs().max(1e-4) * 0.001;
        if self.odd {
            (2 * k - 1) as f32 / (2.0 * t)
        } else {
            k as f32 / t
        }
    }

    /// The `k`-th peak (from 1): between the notches.
    pub fn peak(&self, k: usize, tau: f32) -> f32 {
        let t = tau.abs().max(1e-4) * 0.001;
        if self.odd {
            k as f32 / t
        } else {
            (2 * k - 1) as f32 / (2.0 * t)
        }
    }
}

/// The notches the needle makes now that are heard (under 20 kHz), low to high, Hz, and
/// how many.
pub fn notches_now(law: &Law, tau: f32) -> ([f32; NAMED], usize) {
    let mut out = [0.0f32; NAMED];
    let mut n = 0;
    if law.depth > 0.0 {
        for (k, slot) in out.iter_mut().enumerate() {
            let f = law.notch(k + 1, tau);
            if f > F_HI {
                break;
            }
            *slot = f;
            n += 1;
        }
    }
    (out, n)
}

/// How strong Night's bloom is: none in Slate and Paper, whole in Night.
pub fn bloom(p: &FlexusInk) -> f32 {
    (p.glow / 3.2).clamp(0.0, 1.0)
}

/// The tube's bezel and its glass (drawn every frame: cheap).
pub fn bezel(b: &mut Brush, m: &Map, p: &FlexusInk) {
    let k = m.k;
    let (x, y, w, h) = TUBE;
    let r = m.r(x, y, w, h);
    b.rrect_soft(
        r.translate(vec2(2.0, 3.0) * k),
        m.s(22.0),
        Fill::Solid(with_alpha(p.black, 0.5)),
        4.0 * k,
    );
    b.rrect(
        r,
        m.s(22.0),
        Fill::Stops(&[(0.0, p.bezel0), (0.5, p.bezel1), (1.0, p.bezel2)]),
    );
    b.rrect_stroke(
        r.shrink(3.0 * k),
        m.s(20.0),
        0.8 * k,
        with_alpha(p.white, 0.10),
    );
    let (gx, gy, gw, gh) = GLASS;
    let g = m.r(gx, gy, gw, gh);
    b.rrect(g, m.s(16.0), Fill::Solid(p.screen));
    // The phosphor's faint centre: the glass a touch lighter where the beam lives.
    let c = m.p(gx + gw * 0.5, gy + gh * 0.45);
    b.radial(
        g.shrink(5.0 * k),
        c,
        vec2(gw, gh) * (0.75 * k),
        &[(0.0, p.glass_hi), (1.0, with_alpha(p.screen, 0.0))],
        16,
    );
}

/// The picture made from the settings (kept as drawn until they change): the grid, the
/// reach, the fan, the peaks and the dry's lime line.
pub fn picture(b: &mut Brush, m: &Map, p: &FlexusInk, fs: &FlexusSettings) {
    let k = m.k;
    let ax = Axis::of(fs);
    let law = Law::of(fs);
    let (x0, x1) = (m.p(PX0, 0.0).x, m.p(PX1, 0.0).x);
    let (y0, y1) = (m.p(0.0, PY0).y, m.p(0.0, PY1).y);
    for (f, word) in GRID_HZ {
        let strong = matches!(word, "100" | "1k" | "10k");
        let y = b.snap_mid(m.p(0.0, fy(f)).y);
        b.hline(x0, x1, y, k, if strong { p.grid_hi } else { p.grid });
    }
    let step = ax.step() * 0.5;
    let mut ms = ax.lo;
    while ms <= ax.hi + 1e-3 {
        let strong = ms.abs() < 1e-3 || (ms - ax.lo).abs() < 1e-3 || (ms - ax.hi).abs() < 1e-3;
        let x = b.snap_mid(m.p(ax.x(ms), 0.0).x);
        b.vline(x, y0, y1, k, if strong { p.grid_hi } else { p.grid });
        ms += step;
    }
    // The reach: where the sweep goes.
    let (r0, r1) = reach(fs);
    let (rx0, rx1) = (m.p(ax.x(r0), 0.0).x, m.p(ax.x(r1), 0.0).x);
    b.rect(
        Rect::from_min_max(pos2(rx0, y0), pos2(rx1, y1)),
        Fill::Solid(with_alpha(p.reach, 0.16)),
    );
    for x in [rx0, rx1] {
        b.dashed(
            &[pos2(x, y0), pos2(x, y1)],
            k,
            with_alpha(p.reach, 0.9),
            3.0 * k,
            3.0 * k,
        );
    }
    let glow = bloom(p);
    if law.depth > 0.0 {
        let fade = 0.3 + 0.7 * law.depth;
        for order in (1..=ORDERS).rev() {
            let op = match order {
                1..=3 => 0.95,
                4..=6 => 0.7,
                7..=10 => 0.38,
                _ => 0.2,
            } * fade;
            let w = match order {
                1..=3 => 1.6,
                4..=8 => 1.15,
                _ => 0.9,
            } * k;
            let col = with_alpha(p.violet, op);
            for &side in sides(&ax) {
                let mut pts = [Pos2::ZERO; STEPS];
                let n = curve(m, &ax, side, |t| law.notch(order, t), &mut pts);
                if glow > 0.0 {
                    let halo = with_alpha(p.violet, op * 0.32 * glow);
                    b.glow_polyline(&pts[..n], w, col, halo, 3.2 * glow * k);
                } else {
                    b.polyline(&pts[..n], w, col);
                }
            }
        }
        // The peaks the feedback rings, between the notches.
        if law.ring > 0.0 {
            let col = with_alpha(p.peak, 0.35 + 0.6 * law.ring);
            for order in 1..=3 {
                for &side in sides(&ax) {
                    let mut pts = [Pos2::ZERO; STEPS];
                    let n = curve(m, &ax, side, |t| law.peak(order, t), &mut pts);
                    b.dashed(&pts[..n], 1.4 * k, col, 4.0 * k, 3.0 * k);
                }
            }
        }
    }
    // The dry: where the wet crosses it (plain, the axis's left edge).
    let x = m.p(ax.x(0.0), 0.0).x;
    b.segment(pos2(x, y0), pos2(x, y1), 1.8 * k, p.lime, false);
}

/// The sides of the dry the axis shows: both through zero, behind it plain.
fn sides(ax: &Axis) -> &'static [f32] {
    if ax.lo < 0.0 {
        &[-1.0, 1.0]
    } else {
        &[1.0]
    }
}

/// One curve of the fan on `side` of the dry: `f(τ)` from the dry out to the axis's end,
/// its points under 20 kHz into `pts`; how many.
fn curve(m: &Map, ax: &Axis, side: f32, f: impl Fn(f32) -> f32, pts: &mut [Pos2]) -> usize {
    let span = if side < 0.0 { -ax.lo } else { ax.hi };
    let mut n = 0;
    for i in 0..STEPS {
        let u = i as f32 / (STEPS - 1) as f32;
        let tau = 0.03 + (span - 0.03) * cantus_dsp::math::powf(u, 1.6);
        let hz = f(tau);
        if hz > F_HI {
            continue;
        }
        if let Some(slot) = pts.get_mut(n) {
            *slot = m.p(ax.x(side * tau), fy(hz.max(F_LO)));
            n += 1;
        }
    }
    n
}

/// The sweep's reach, ms on the axis: ± half the depth round the dry (through zero; the
/// read stays a sample past it), Delay … Delay + Depth plain.
pub fn reach(fs: &FlexusSettings) -> (f32, f32) {
    let depth = fs.depth_ms.clamp(0.0, 10.0);
    if fs.through_zero {
        let half = (depth * 0.5).min(TZ_CENTRE_MS - 0.03);
        (-half, half)
    } else {
        let d = fs.delay_ms.clamp(0.05, 5.0);
        (d, d + depth)
    }
}

/// What moves on the glass each frame: the ghosts, the needle and its lit notches.
pub fn needle(
    b: &mut Brush,
    m: &Map,
    p: &FlexusInk,
    fs: &FlexusSettings,
    tau: f32,
    ghosts: &[f32],
) {
    let k = m.k;
    let ax = Axis::of(fs);
    let law = Law::of(fs);
    let (y0, y1) = (m.p(0.0, PY0).y, m.p(0.0, PY1).y);
    let clip = |ms: f32| ms.clamp(ax.lo, ax.hi);
    for (i, g) in ghosts.iter().enumerate().take(3) {
        let op = [0.34, 0.2, 0.1][i];
        let x = m.p(ax.x(clip(*g)), 0.0).x;
        b.segment(
            pos2(x, y0),
            pos2(x, y1),
            1.2 * k,
            with_alpha(p.ph_ink, op),
            false,
        );
    }
    let x = m.p(ax.x(clip(tau)), 0.0).x;
    let glow = bloom(p);
    if glow > 0.0 {
        b.glow_polyline(
            &[pos2(x, y0), pos2(x, y1)],
            1.6 * k,
            p.ph_ink,
            with_alpha(p.violet_hi, 0.45 * glow),
            3.2 * glow * k,
        );
    } else {
        b.segment(pos2(x, y0), pos2(x, y1), 1.6 * k, p.ph_ink, false);
    }
    if law.depth <= 0.0 {
        return;
    }
    for order in 1..=LIT {
        let f = law.notch(order, tau);
        if f > F_HI {
            break;
        }
        let c = pos2(x, m.p(0.0, fy(f)).y);
        let big = order <= 3;
        let r = if big { 3.6 } else { 1.8 } * k;
        if glow > 0.0 && big {
            b.radial(
                Rect::from_center_size(c, Vec2::splat((r + 6.0 * k) * 2.0)),
                c,
                Vec2::splat(r + 6.0 * k),
                &[
                    (0.0, with_alpha(p.violet_hi, 0.55 * glow)),
                    (1.0, with_alpha(p.violet_hi, 0.0)),
                ],
                12,
            );
        }
        if big {
            b.circle(c, r + 3.0 * k, Fill::Solid(with_alpha(p.violet_hi, 0.22)));
        }
        b.circle(c, r, Fill::Solid(p.violet_hi));
    }
}

/// Condensed words on the glass.
fn cond(size: f32, color: egui::Color32, weight: Weight) -> Words {
    let mut w = Words::new(size, color);
    w.face = Some((weight, true));
    w
}

/// The words round the plot: the frequency gutter, the delay axis, the dry's name, which way
/// is which, the needle's head and the notches it names.
#[allow(clippy::too_many_arguments)]
pub fn scales(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &FlexusInk,
    fs: &FlexusSettings,
    tau: f32,
    named: &[f32],
    buf: &mut String,
) {
    let ax = Axis::of(fs);
    let dim = cond(11.0, p.ph_dim, Weight::Medium);
    for (f, word) in GRID_HZ {
        dim.put(
            b,
            s,
            m,
            (PX0 - 8.0, fy(f) + 4.0),
            40.0,
            Align2::RIGHT_CENTER,
            Src::Str(word),
        );
    }
    dim.put(
        b,
        s,
        m,
        (PX0 - 8.0, PY0 + 4.0),
        40.0,
        Align2::RIGHT_CENTER,
        Src::Str("Hz"),
    );
    let y = PY1 + 17.0;
    let step = ax.step();
    let mut ms = ax.lo + step;
    if ax.lo < 0.0 {
        ms = -4.0;
    }
    while ms < ax.hi - 1e-3 {
        if ms.abs() > 1e-3 {
            buf.clear();
            if ax.lo < 0.0 {
                let _ = write!(
                    buf,
                    "{}{:.0}",
                    if ms < 0.0 { '\u{2212}' } else { '+' },
                    ms.abs()
                );
            } else {
                let _ = write!(buf, "{ms:.0}");
            }
            dim.put(
                b,
                s,
                m,
                (ax.x(ms), y),
                40.0,
                Align2::CENTER_CENTER,
                Src::Str(buf),
            );
        }
        ms += step;
    }
    dim.put(
        b,
        s,
        m,
        (PX1, y),
        30.0,
        Align2::RIGHT_CENTER,
        Src::Str("ms"),
    );
    let dry = cond(11.0, p.lime, Weight::SemiBold);
    let at = ax.x(0.0);
    dry.put(
        b,
        s,
        m,
        (at, y),
        80.0,
        if ax.lo < 0.0 {
            Align2::CENTER_CENTER
        } else {
            Align2::LEFT_CENTER
        },
        Src::Key("face.flexus.dry"),
    );
    if ax.lo < 0.0 {
        dim.put(
            b,
            s,
            m,
            (ax.x(-2.5), y + 15.0),
            230.0,
            Align2::CENTER_CENTER,
            Src::Key("face.flexus.ahead"),
        );
    }
    let mid = if ax.lo < 0.0 {
        ax.x(2.5)
    } else {
        (PX0 + PX1) * 0.5
    };
    dim.put(
        b,
        s,
        m,
        (mid, y + 15.0),
        230.0,
        Align2::CENTER_CENTER,
        Src::Key("face.flexus.behind"),
    );
    // The needle's head over the plot.
    let x = ax.x(tau.clamp(ax.lo, ax.hi));
    b.polygon(
        &[
            m.p(x - 5.0, PY0 - 9.0),
            m.p(x + 5.0, PY0 - 9.0),
            m.p(x, PY0 - 2.0),
        ],
        p.ph_ink,
    );
    // The notches it makes, named in the gutter: the first with its unit.
    let lit = cond(11.0, p.violet_hi, Weight::SemiBold);
    for (i, f) in named.iter().enumerate() {
        let yy = fy(*f);
        b.polygon(
            &[
                m.p(PX1 + 3.0, yy),
                m.p(PX1 + 9.0, yy - 4.0),
                m.p(PX1 + 9.0, yy + 4.0),
            ],
            p.violet_hi,
        );
        buf.clear();
        if *f >= 1_000.0 {
            let _ = write!(buf, "{:.2}k", f / 1_000.0);
            if buf.ends_with(".00k") {
                buf.truncate(buf.len() - 4);
                buf.push('k');
            }
        } else {
            let _ = write!(buf, "{f:.0}");
        }
        if i == 0 {
            buf.push_str(" Hz");
        }
        lit.put(
            b,
            s,
            m,
            (PX1 + 13.0, yy + 4.0),
            56.0,
            Align2::LEFT_CENTER,
            Src::Str(buf),
        );
    }
}

/// How wide `src` reads in `words`, board points.
pub fn text_w(b: &Brush, s: &Style, m: &Map, words: &Words, src: Src<'_>) -> f32 {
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

/// `key`'s words with each `{}` filled by the next of `args`, into `buf`.
pub fn fill(buf: &mut String, key: &'static str, args: &[&dyn std::fmt::Display]) {
    buf.clear();
    let mut rest = super::super::frame::tr(key);
    for a in args {
        match rest.split_once("{}") {
            Some((head, tail)) => {
                buf.push_str(head);
                let _ = write!(buf, "{a}");
                rest = tail;
            }
            None => break,
        }
    }
    buf.push_str(rest);
}

/// A delay as the glass writes it: signed through zero (a true minus), bare plain.
pub struct Ms(pub f32, pub bool);

impl std::fmt::Display for Ms {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let v = (self.0 * 100.0).round() / 100.0;
        if !self.1 {
            write!(f, "{:.2}", v.abs())
        } else if v < 0.0 {
            write!(f, "\u{2212}{:.2}", -v)
        } else {
            write!(f, "+{v:.2}")
        }
    }
}

/// A percentage with its sign, a true minus: `+40 %` reads `+40`, `−35`.
pub struct Signed(pub f32);

impl std::fmt::Display for Signed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let v = self.0.round();
        if v < 0.0 {
            write!(f, "\u{2212}{:.0}", -v)
        } else {
            write!(f, "+{v:.0}")
        }
    }
}

/// The glass's top row: its title, the peaks' legend (the feedback), and the reading now —
/// the delay and the notches' spacing.
#[allow(clippy::too_many_arguments)]
pub fn legend(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &FlexusInk,
    fs: &FlexusSettings,
    tau: f32,
    buf: &mut String,
) {
    let k = m.k;
    let (gx, gy, gw, _) = GLASS;
    let ty = gy + 22.0;
    let title = cond(11.5, p.ph_ink, Weight::SemiBold).caps(11.5 * 0.06);
    let src = Src::Key("face.flexus.title");
    title.put(b, s, m, (gx + 18.0, ty), 300.0, Align2::LEFT_CENTER, src);
    let lx = gx + 18.0 + text_w(b, s, m, &title, src) + 26.0;
    let law = Law::of(fs);
    let swatch = if law.ring > 0.0 && law.depth > 0.0 {
        p.peak
    } else {
        with_alpha(p.peak, 0.35)
    };
    b.dashed(
        &[m.p(lx, ty - 4.0), m.p(lx + 18.0, ty - 4.0)],
        1.6 * k,
        swatch,
        3.0 * k,
        2.0 * k,
    );
    let pct = fs.feedback * 100.0;
    let mut sign = String::new();
    let _ = write!(sign, "{} %", Signed(pct));
    fill(buf, "face.flexus.peaks", &[&sign]);
    cond(11.0, p.ph_ink, Weight::Medium).put(
        b,
        s,
        m,
        (lx + 24.0, ty),
        200.0,
        Align2::LEFT_CENTER,
        Src::Str(buf),
    );
    let ms = Ms(tau, fs.through_zero);
    let every = 1_000.0 / tau.abs().max(1e-4);
    if law.depth <= 0.0 {
        fill(buf, "face.flexus.now_only", &[&ms]);
    } else if every > F_HI {
        fill(buf, "face.flexus.now_high", &[&ms]);
    } else {
        fill(buf, "face.flexus.now", &[&ms, &format_args!("{every:.0}")]);
    }
    cond(11.5, p.violet_hi, Weight::SemiBold).put(
        b,
        s,
        m,
        (gx + gw - 18.0, ty),
        300.0,
        Align2::RIGHT_CENTER,
        Src::Str(buf),
    );
}
