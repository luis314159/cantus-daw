//! The vault's glass (round 51, the approved board `docs/round51/faces5/spatium-A.png`): the
//! decay by frequency drawn as a vault. Low to high runs across on the curve display's
//! logarithmic axis; time runs up from the strike at the floor on a root scale (the first
//! tenths open out), to 5 s — 10 or 30 s for long halls. The late field fills it in six
//! slices of 10 dB each, so the roof is where every frequency has fallen 60 dB: the target
//! curve the engine fits (`TargetCurve::t60`), its decay bands as handles with their numbers
//! on badges; the room without the bands dashed, what the engine's filters reach dotted, the
//! octaves the last tail measured as rings. Under the late field the pre-delay is a hatched
//! floor and the early reflections a cyan sill (gone in a plate and a spring, whose
//! reflections are 40 dB down); both are named at the right edge and dragged there. Under the
//! vault, on the same frequency axis, the octave table (curve, engine, measured) and the post
//! EQ's own lane.
//!
//! The vault is the control: a band's handle drags its frequency and its decay there (Shift
//! a fifth as far), the roof between the handles drags Decay, the early sill's handle its
//! window (Early size) and the floor's the pre-delay; a double-click makes a band where it
//! falls (a shelf at the edges, a notch on the floor, a bell elsewhere; in the lane a post
//! band); a click in the lane chooses the nearest post band, and the deck's band card becomes
//! that band's; Alt-click bypasses a band, right-click opens its menu, the wheel sets its
//! width, Delete removes the one chosen.

use super::super::board::{Map, Words};
use super::super::frame;
use super::super::host::FxHost;
use super::vault::{early_shown, glass as bezel, sans, Hits};
use super::{achieved_t60, band_used, remove_band, skey, Curve, Label, Ms, Secs, State, View};
use super::{G_CURVE, G_PRE};
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::SpatiumInk;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, Style};
use cantus_core::fx::space::{DECAY_BANDS, POST_BANDS};
use cantus_dsp::spatium::model::{late_gap_ms, room_at, ER_SIZE_MAX};
use cantus_dsp::spatium::OCTAVES;
use cantus_dsp::Aequalis;
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// The glass on the board.
pub const GLASS: (f32, f32, f32, f32) = (264.0, 82.0, 752.0, 330.0);
/// The vault's plot: its left and right (20 Hz and 20 kHz), its floor (the strike) and top.
const X0: f32 = 308.0;
const X1: f32 = 896.0;
const YF: f32 = 288.0;
const YT: f32 = 96.0;
/// The post EQ's lane, ±14 dB.
const EY0: f32 = 353.0;
const EY1: f32 = 405.0;
const LANE_DB: f32 = 14.0;
/// The margin's words, right of the plot.
const MX: f32 = X1 + 12.0;
const LO_HZ: f32 = 20.0;
const HI_HZ: f32 = 20_000.0;
/// Points across the vault.
const N: usize = 241;
/// The slices' light, from the strike up.
const SLICE: [f32; 6] = [0.95, 0.76, 0.58, 0.42, 0.28, 0.16];
/// The table's octaves as the board names them, and the vault's right edge.
const OCT_WORDS: [&str; 8] = ["63", "125", "250", "500", "1k", "2k", "4k", "8k"];

/// The time axis's marks for each top (5, 10 or 30 s): the seconds and their words.
const TICKS_5: [(f32, &str); 6] = [
    (0.5, "0.5"),
    (1.0, "1"),
    (2.0, "2"),
    (3.0, "3"),
    (4.0, "4"),
    (5.0, "5 s"),
];
const TICKS_10: [(f32, &str); 5] = [
    (0.5, "0.5"),
    (1.0, "1"),
    (2.0, "2"),
    (5.0, "5"),
    (10.0, "10 s"),
];
const TICKS_30: [(f32, &str); 6] = [
    (1.0, "1"),
    (2.0, "2"),
    (5.0, "5"),
    (10.0, "10"),
    (20.0, "20"),
    (30.0, "30 s"),
];

/// The vault's axes for one frame: the time at its top, when the late field starts (the
/// pre-delay and the late field's gap after it), the pre-delay.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Geo {
    pub top: f32,
    pub t0: f32,
    pub pre: f32,
}

impl Geo {
    pub fn x(hz: f32) -> f32 {
        X0 + (hz.max(1.0) / LO_HZ).ln() / (HI_HZ / LO_HZ).ln() * (X1 - X0)
    }

    pub fn hz(x: f32) -> f32 {
        LO_HZ * (HI_HZ / LO_HZ).powf(((x - X0) / (X1 - X0)).clamp(0.0, 1.0))
    }

    /// Seconds after the strike to the board's y.
    pub fn y(&self, t: f32) -> f32 {
        YF - (t / self.top).clamp(0.0, 1.0).sqrt() * (YF - YT)
    }

    /// The board's y to seconds after the strike.
    pub fn t(&self, y: f32) -> f32 {
        let f = ((YF - y) / (YF - YT)).clamp(0.0, 1.0);
        f * f * self.top
    }

    /// The post EQ's gain (dB) to the lane's y.
    pub fn ey(db: f32) -> f32 {
        let c = (EY0 + EY1) * 0.5;
        c - (db / LANE_DB).clamp(-1.0, 1.0) * (EY1 - EY0) * 0.5
    }

    pub fn db(y: f32) -> f32 {
        let c = (EY0 + EY1) * 0.5;
        (c - y) / ((EY1 - EY0) * 0.5) * LANE_DB
    }

    /// The top for a vault whose highest point is `t` seconds: 5, else 10, else 30.
    pub fn top_for(t: f32) -> f32 {
        if t <= 5.0 {
            5.0
        } else if t <= 10.0 {
            10.0
        } else {
            30.0
        }
    }
}

/// The frequency of the vault's point `i`.
fn hz_at(i: usize) -> f32 {
    LO_HZ * (HI_HZ / LO_HZ).powf(i as f32 / (N - 1) as f32)
}

/// What a gesture on the glass holds: what it moves and where it started (board points).
#[derive(Copy, Clone, Debug)]
pub struct Grab {
    what: What,
    /// The time axis's top when it started: kept while it lasts, so the axis does not step
    /// under the pointer.
    top: f32,
    origin: (f32, f32),
    y0: f32,
}

#[derive(Copy, Clone, Debug)]
enum What {
    Band {
        n: usize,
        freq0: f32,
        mult0: f32,
        t60_0: f32,
    },
    Post {
        n: usize,
        freq0: f32,
    },
    Roof {
        decay0: f32,
        t60_0: f32,
    },
    Early {
        size0: f32,
        mid0: f32,
    },
    Pre,
}

/// What the pointer is on.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Target {
    Band(usize),
    Post(usize),
    Early,
    Pre,
    Roof,
    Lane,
    Vault,
}

/// A point of the screen in board points.
fn board_of(m: &Map, p: Pos2) -> (f32, f32) {
    let o = m.p(0.0, 0.0);
    ((p.x - o.x) / m.k, (p.y - o.y) / m.k)
}

/// The post EQ's summed response at `hz`, dB (without its automatic gain).
fn post_db(view: &View, hz: f32) -> f32 {
    if !view.s.post_eq_on {
        return 0.0;
    }
    view.s
        .post_bands
        .iter()
        .filter(|b| b.active)
        .map(|b| Aequalis::band_response_db(b, 48_000.0, hz))
        .sum()
}

/// The early reflections' window, ms after the pre-delay: where it starts and ends.
fn early_window(view: &View) -> (f32, f32) {
    let room = room_at(view.s.space);
    let size = view.s.er_size.clamp(0.25, ER_SIZE_MAX);
    (room.er_start_ms * size, room.er_end_ms * size)
}

/// Where the handles are this frame (board points): each decay band's dot on the roof and
/// its badge, each post band's dot on its curve and its badge; `None` for a band not made
/// (or a curve switched off: its handles are not shown, as on Classic's display).
#[derive(Copy, Clone, Debug, Default)]
struct Handles {
    decay: [Option<(Pos2, Pos2)>; DECAY_BANDS],
    post: [Option<(Pos2, Pos2)>; POST_BANDS],
}

fn handles(host: &dyn FxHost, st: &State, view: &View, geo: &Geo) -> Handles {
    let spec = host.spec();
    let curve = view.s.target_curve();
    let mut h = Handles::default();
    if view.s.decay_eq_on {
        for (n, slot) in h.decay.iter_mut().enumerate() {
            if !band_used(spec, Curve::Decay, n) {
                continue;
            }
            let f = spec.get(skey(Curve::Decay, n, "freq"));
            let (hx, hy) = (Geo::x(f), geo.y(geo.t0 + curve.t60(f)));
            let up = if st.selected == Some((Curve::Decay, n)) {
                42.0
            } else {
                25.0
            };
            let by = if hy - up < YT - 2.0 { hy + up } else { hy - up };
            *slot = Some((pos2(hx, hy), pos2(hx, by)));
        }
    }
    if view.s.post_eq_on {
        for (n, slot) in h.post.iter_mut().enumerate() {
            if !band_used(spec, Curve::Post, n) {
                continue;
            }
            let f = spec.get(skey(Curve::Post, n, "freq"));
            let (hx, hy) = (Geo::x(f), Geo::ey(post_db(view, f)));
            let by = if hy > Geo::ey(7.0) {
                Geo::ey(9.5)
            } else {
                Geo::ey(-9.5)
            };
            *slot = Some((pos2(hx, hy), pos2(hx, by)));
        }
    }
    h
}

/// The margin's words at the vault's right edge: where each height is (`yy`) and where its
/// word sits (`ly`, kept 12.5 points from its neighbours): −60 dB at the roof's end, −30 dB
/// half way, the early reflections' sill, the pre-delay's floor.
#[derive(Copy, Clone, Debug)]
struct Margin {
    roof: (f32, f32),
    half: (f32, f32),
    early: Option<(f32, f32)>,
    pre: (f32, f32),
}

fn margin(view: &View, geo: &Geo) -> Margin {
    let curve = view.s.target_curve();
    let t_end = curve.t60(HI_HZ);
    let roof = geo.y(geo.t0 + t_end);
    let half = geo.y(geo.t0 + t_end * 0.5);
    let early = early_shown(view).then(|| {
        let (a, b) = early_window(view);
        (geo.y(geo.pre + a / 1000.0) + geo.y(geo.pre + b / 1000.0)) * 0.5
    });
    let pre = geo.y(geo.pre) + 1.0;
    // Wanted places, then each kept clear of the one above it, the last kept off the table.
    let mut rows = [
        (roof, roof - 2.0),
        (half, half),
        early.map_or((f32::NAN, f32::NAN), |e| (e, e - 7.0)),
        (pre, pre + 11.0),
    ];
    let mut order: [usize; 4] = [0, 1, 2, 3];
    order.sort_by(|a, b| {
        let (x, y) = (rows[*a].1, rows[*b].1);
        x.partial_cmp(&y).unwrap_or(std::cmp::Ordering::Equal)
    });
    let mut last = f32::NEG_INFINITY;
    for &i in &order {
        if rows[i].1.is_nan() {
            continue;
        }
        rows[i].1 = rows[i].1.max(last + 12.5);
        last = rows[i].1;
    }
    let over = last - (YF + 13.0);
    if over > 0.0 {
        for r in rows.iter_mut() {
            r.1 -= over;
        }
    }
    Margin {
        roof: rows[0],
        half: rows[1],
        early: early.map(|_| rows[2]),
        pre: rows[3],
    }
}

/// What is under board point `b`: a handle (a band's dot or badge, the early sill's or the
/// floor's handle or word), the roof, the lane, the vault.
fn target_at(b: Pos2, h: &Handles, mg: &Margin, view: &View, geo: &Geo) -> Option<Target> {
    let near = |q: Pos2, r: f32| b.distance(q) <= r;
    for (n, d) in h.decay.iter().enumerate() {
        if let Some((dot, badge)) = d {
            if near(*dot, 10.0) || near(*badge, 10.0) {
                return Some(Target::Band(n));
            }
        }
    }
    for (n, d) in h.post.iter().enumerate() {
        if let Some((dot, badge)) = d {
            if near(*dot, 9.0) || near(*badge, 9.5) {
                return Some(Target::Post(n));
            }
        }
    }
    let word = |ly: f32| {
        (MX - 4.0..=GLASS.0 + GLASS.2).contains(&b.x) && (ly - 11.0..=ly + 3.0).contains(&b.y)
    };
    if let Some((yy, ly)) = mg.early {
        if near(pos2(X1, yy - 4.0), 9.0) || word(ly) {
            return Some(Target::Early);
        }
    }
    if near(pos2(X1, mg.pre.0 + 4.0), 9.0) || word(mg.pre.1) {
        return Some(Target::Pre);
    }
    if !(X0..=X1).contains(&b.x) {
        return None;
    }
    if (EY0..=EY1).contains(&b.y) {
        return Some(Target::Lane);
    }
    if (YT - 6.0..=YF).contains(&b.y) {
        let roof = geo.y(geo.t0 + view.s.target_curve().t60(Geo::hz(b.x)));
        if (b.y - roof).abs() <= 6.0 {
            return Some(Target::Roof);
        }
        return Some(Target::Vault);
    }
    None
}

/// The words the glass formats each frame, into buffers it keeps.
#[derive(Debug, Default)]
pub struct Bufs {
    early: String,
    pre: String,
    cell: String,
    measured: (u32, Option<crate::i18n::Locale>, String),
}

/// The glass: its axes, its gestures, its picture; the band's menu while open.
#[allow(clippy::too_many_arguments)]
pub(super) fn show(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &SpatiumInk,
    view: &View,
    hits: &mut Hits,
) {
    let (gx, gy, gw, gh) = GLASS;
    let rect = m.r(gx, gy, gw, gh);
    hits.glass = rect;
    hits.lane = m.r(X0, EY0, X1 - X0, EY1 - EY0);
    let curve = view.s.target_curve();
    let room = room_at(view.s.space);
    let pre = view.s.predelay_ms / 1000.0;
    let t0 = pre + late_gap_ms(&room, view.s.distance) / 1000.0;
    let peak = (0..N)
        .map(|i| curve.t60(hz_at(i)).max(curve.base_t60(hz_at(i))))
        .fold(0.0f32, f32::max);
    let top = st
        .vault
        .grab
        .map_or_else(|| Geo::top_for(t0 + peak), |g| g.top);
    let geo = Geo { top, t0, pre };
    let h = handles(host, st, view, &geo);
    let mg = margin(view, &geo);
    let resp = ui.interact(rect, ui.id().with("space-vault"), Sense::click_and_drag());
    // A drag is aimed where it was pressed: by the frame egui calls it a drag, the
    // pointer has left a handle's few points.
    let pointer = if resp.drag_started() {
        ui.input(|i| i.pointer.press_origin())
    } else {
        None
    }
    .or(resp.interact_pointer_pos())
    .or(resp.hover_pos());
    let target = pointer.and_then(|pt| {
        let (bx, by) = board_of(m, pt);
        target_at(pos2(bx, by), &h, &mg, view, &geo)
    });
    let hot = match st.vault.grab.map(|g| g.what) {
        Some(What::Band { n, .. }) => Some(Target::Band(n)),
        Some(What::Post { n, .. }) => Some(Target::Post(n)),
        Some(What::Roof { .. }) => Some(Target::Roof),
        Some(What::Early { .. }) => Some(Target::Early),
        Some(What::Pre) => Some(Target::Pre),
        None => target,
    };
    for (n, d) in h.decay.iter().enumerate() {
        hits.decay[n] = d.map_or(Pos2::ZERO, |(dot, _)| m.p(dot.x, dot.y));
    }
    for (n, d) in h.post.iter().enumerate() {
        hits.post[n] = d.map_or(Pos2::ZERO, |(dot, _)| m.p(dot.x, dot.y));
    }
    hits.early = mg.early.map_or(Pos2::ZERO, |(yy, _)| m.p(X1, yy - 4.0));
    hits.pre = m.p(X1, mg.pre.0 + 4.0);
    // A point on the roof clear of every handle, for a test's drag.
    hits.roof = [700.0, 250.0, 3000.0, 120.0, 6000.0]
        .iter()
        .map(|hz| pos2(Geo::x(*hz), geo.y(t0 + curve.t60(*hz))))
        .find(|q| {
            h.decay
                .iter()
                .chain(h.post.iter())
                .flatten()
                .all(|(dot, badge)| q.distance(*dot) > 16.0 && q.distance(*badge) > 16.0)
        })
        .map_or(Pos2::ZERO, |q| m.p(q.x, q.y));
    let mut bufs = std::mem::take(&mut st.vault.bufs);
    with_brush(&ui.painter_at(rect.expand(4.0 * m.k)), |b| {
        bezel(b, m, p, GLASS, 6.0);
        let mut pic = Pic {
            b,
            s,
            m,
            p,
            view,
            geo,
        };
        pic.grid();
        pic.vault(st, host, &h, hot);
        pic.margin(&mg, &mut bufs, hot);
        pic.legend(st, &mut bufs);
        pic.table(st, &mut bufs);
        pic.lane(st, host, &h, hot, &mut bufs);
    });
    st.vault.bufs = bufs;
    gestures(host, st, ui, m, view, &geo, &h, &resp, target);
    help(
        ui,
        st,
        view,
        &geo,
        target,
        pointer.map(|pt| board_of(m, pt)),
    );
    super::curve::menu(host, st, ui, s);
}

/// The picture's painter: one brush, the board's coordinates.
struct Pic<'a> {
    b: &'a mut Brush,
    s: &'a Style,
    m: &'a Map,
    p: &'a SpatiumInk,
    view: &'a View,
    geo: Geo,
}

impl Pic<'_> {
    fn at(&self, x: f32, y: f32) -> Pos2 {
        self.m.p(x, y)
    }

    fn hline(&mut self, x0: f32, x1: f32, y: f32, w: f32, c: egui::Color32) {
        let (a, z) = (self.at(x0, y), self.at(x1, y));
        self.b.hline(a.x, z.x, a.y, w * self.m.k, c);
    }

    fn vline(&mut self, x: f32, y0: f32, y1: f32, w: f32, c: egui::Color32) {
        let (a, z) = (self.at(x, y0), self.at(x, y1));
        self.b.vline(a.x, a.y, z.y, w * self.m.k, c);
    }

    /// Words at board `(x, y)` (their baseline), `w` wide, by `align`.
    /// A mono word's spaces are set no-break (`vault::mono_spaces`): «5 s», «58.1 ms» keep
    /// the board's whole mono space between the number and its unit.
    fn put(&mut self, words: Words, (x, y): (f32, f32), w: f32, align: Align2, src: Src<'_>) {
        if words.mono {
            let text = match src {
                Src::Str(t) => t.to_string(),
                Src::Key(k) => crate::i18n::t(k),
            };
            let text = super::vault::mono_spaces(&text);
            words.put(self.b, self.s, self.m, (x, y), w, align, Src::Str(&text));
        } else {
            words.put(self.b, self.s, self.m, (x, y), w, align, src);
        }
    }

    /// The glass's mono words (the value role: the readouts' face).
    fn mono(&self, size: f32, c: egui::Color32) -> Words {
        Words::new(size, c).mono()
    }

    /// The grid: the seconds up the left, the octaves across; the floor.
    fn grid(&mut self) {
        let p = *self.p;
        let ticks: &[(f32, &str)] = match self.geo.top {
            t if t <= 5.0 => &TICKS_5,
            t if t <= 10.0 => &TICKS_10,
            _ => &TICKS_30,
        };
        let top = self.geo.top;
        for &(t, word) in ticks {
            let y = self.geo.y(t);
            let strong = t == 1.0 || t == top;
            self.hline(X0, X1, y, 0.8, if strong { p.pgrid_hi } else { p.pgrid });
            let mono = self.mono(11.0, p.p_dim);
            self.put(
                mono,
                (X0 - 7.0, y + 4.0),
                40.0,
                Align2::RIGHT_CENTER,
                Src::Str(word),
            );
        }
        for hz in OCTAVES {
            let x = Geo::x(hz);
            self.vline(x, YT, YF, 0.8, p.pgrid);
            self.vline(x, EY0, EY1, 0.8, p.pgrid);
        }
        self.hline(X0, X1, YF, 1.2, p.pgrid_hi);
        let mono = self.mono(11.0, p.p_dim);
        self.put(
            mono,
            (X0 - 7.0, YF + 4.0),
            20.0,
            Align2::RIGHT_CENTER,
            Src::Str("0"),
        );
        // The pre-delay: the floor the sound has not reached yet, hatched.
        let yp = self.geo.y(self.geo.pre);
        let hh = YF - yp;
        if hh > 0.5 {
            let mut xx = X0 - hh;
            while xx < X1 {
                let u0 = (X0 - xx).max(0.0);
                let u1 = (X1 - xx).min(hh);
                if u1 > u0 {
                    let (a, z) = (self.at(xx + u0, YF - u0), self.at(xx + u1, YF - u1));
                    self.b
                        .segment(a, z, self.m.k, with_alpha(p.pgrid_hi, 0.75), false);
                }
                xx += 9.0;
            }
        }
    }

    /// The late field in its six slices, the early sill, the room without the bands, the
    /// roof, the engine's reach, the floor's line, the measured rings and the bands' handles.
    fn vault(&mut self, st: &State, host: &dyn FxHost, h: &Handles, hot: Option<Target>) {
        let p = *self.p;
        let k = self.m.k;
        let geo = self.geo;
        let curve = self.view.s.target_curve();
        let mut lines = [[Pos2::ZERO; N]; 7];
        let mut base = [Pos2::ZERO; N];
        for i in 0..N {
            let hz = hz_at(i);
            let x = Geo::x(hz);
            let t60 = curve.t60(hz);
            for (j, line) in lines.iter_mut().enumerate() {
                line[i] = self.at(x, geo.y(geo.t0 + t60 * j as f32 / 6.0));
            }
            base[i] = self.at(x, geo.y(geo.t0 + curve.base_t60(hz)));
        }
        for j in 0..6 {
            let c = mix(p.glass, p.late, SLICE[j]);
            self.b.between(&lines[j + 1], &lines[j], c);
        }
        for (j, line) in lines.iter().enumerate().take(6).skip(1) {
            let c = mix(p.glass, p.late_hi, 0.75 - j as f32 * 0.09);
            self.b.polyline(line, 0.9 * k, c);
        }
        if early_shown(self.view) {
            let (a, z) = early_window(self.view);
            let (ya, yz) = (geo.y(geo.pre + a / 1000.0), geo.y(geo.pre + z / 1000.0));
            let r = Rect::from_min_max(self.at(X0, yz), self.at(X1, ya.max(yz + 1.0)));
            self.b.rect(r, Fill::Solid(with_alpha(p.early, 0.9)));
        }
        self.b
            .dashed(&base, 1.3 * k, with_alpha(p.p_ink, 0.75), 5.0 * k, 4.0 * k);
        let roof = &lines[6];
        if p.glow > 0.0 {
            let g = (p.glow / 2.2).min(1.0);
            self.b
                .polyline(roof, 10.0 * k, with_alpha(p.late, 0.10 * g));
            self.b.polyline(roof, 5.5 * k, with_alpha(p.late, 0.18 * g));
        }
        let roof_w = if hot == Some(Target::Roof) { 3.6 } else { 2.6 };
        self.b.polyline(roof, roof_w * k, p.late_hi);
        // What the engine's filters reach, dotted (31 Hz to 16 kHz, where they are fitted).
        let mut eng = [Pos2::ZERO; N];
        let mut n = 0;
        for i in 0..N {
            let hz = hz_at(i);
            if !(40.0..=17_000.0).contains(&hz) {
                continue;
            }
            if let Some(a) = achieved_t60(st, self.view, hz) {
                eng[n] = self.at(Geo::x(hz), geo.y(geo.t0 + a));
                n += 1;
            }
        }
        if n > 1 {
            self.b.dashed(&eng[..n], 1.8 * k, p.p_ink, 1.8 * k, 4.0 * k);
        }
        let yp = geo.y(geo.pre);
        self.hline(X0, X1, yp, 1.2, p.p_ink);
        // The octaves the last tail measured: rings (an octave cut short, dimmer).
        if let Some(ms) = &st.capture.measured {
            for ((hz, t60), whole) in OCTAVES.iter().zip(ms.t60).zip(ms.complete) {
                if let Some(t60) = t60 {
                    let c = self.at(Geo::x(*hz), geo.y(geo.t0 + t60));
                    self.b.circle(c, 3.4 * k, Fill::Solid(p.glass));
                    let ink = if whole { p.p_ink } else { p.p_dim };
                    self.b.circle_stroke(c, 3.4 * k, 1.5 * k, ink);
                }
            }
        }
        // The bands: a dot on the roof, a numbered badge on a stem clear of the curves.
        let spec = host.spec();
        for (n, d) in h.decay.iter().enumerate() {
            let Some((dot, badge)) = d else {
                continue;
            };
            let chosen = st.selected == Some((Curve::Decay, n));
            let on = spec.get(skey(Curve::Decay, n, "on")) >= 0.5;
            let (cd, cb) = (self.at(dot.x, dot.y), self.at(badge.x, badge.y));
            let stem = if chosen { p.p_ink } else { p.late_hi };
            self.b.segment(cd, cb, 1.2 * k, stem, false);
            if chosen {
                self.b.circle_stroke(cd, 11.0 * k, 1.8 * k, p.p_ink);
            } else if hot == Some(Target::Band(n)) {
                self.b
                    .circle_stroke(cd, 10.0 * k, 1.2 * k, with_alpha(p.p_ink, 0.7));
            }
            if on {
                self.b.circle(cd, 6.5 * k, Fill::Solid(p.late_hi));
                self.b.circle_stroke(cd, 6.5 * k, 1.5 * k, p.glass);
            } else {
                self.b.circle(cd, 6.5 * k, Fill::Solid(p.glass));
                self.b.circle_stroke(cd, 5.8 * k, 1.5 * k, p.late_hi);
            }
            let fill = if chosen { p.p_ink } else { p.late };
            self.b.circle(cb, 9.0 * k, Fill::Solid(fill));
            self.b.circle_stroke(cb, 9.0 * k, 1.2 * k, p.glass);
            let word = OCT_NUM[n.min(5)];
            let w = Words::new(12.0, p.badge_ink).strong();
            self.put(
                w,
                (badge.x, badge.y + 4.2),
                16.0,
                Align2::CENTER_CENTER,
                Src::Str(word),
            );
        }
    }
}

/// The decay bands' numbers and the post bands' letters, as the badges print them.
const OCT_NUM: [&str; 6] = ["1", "2", "3", "4", "5", "6"];
const POST_LETTER: [&str; 6] = ["A", "B", "C", "D", "E", "F"];

impl Pic<'_> {
    /// The margin: what each height is, named at it — −60 dB at the roof's end, −30 dB, the
    /// early reflections' window over its handle (half a diamond above its line), the
    /// pre-delay under its own (half a diamond below).
    fn margin(&mut self, mg: &Margin, bufs: &mut Bufs, hot: Option<Target>) {
        let p = *self.p;
        let k = self.m.k;
        let lead = |pic: &mut Pic<'_>, yy: f32, ly: f32, dy: f32, c: egui::Color32| {
            if (ly - yy).abs() > 1.0 {
                let (a, z) = (pic.at(X1 + 6.0, yy + dy), pic.at(MX + 1.0, ly));
                pic.b.segment(a, z, k, with_alpha(c, 0.7), false);
            }
        };
        let (yy, ly) = mg.roof;
        lead(self, yy, ly, 0.0, p.late_hi);
        self.put(
            sans(11.5, p.late_hi),
            (MX + 4.0, ly + 4.0),
            100.0,
            Align2::LEFT_CENTER,
            Src::Str("\u{2212}60 dB"),
        );
        let (yy, ly) = mg.half;
        lead(self, yy, ly, 0.0, p.p_dim);
        self.put(
            sans(11.5, p.p_dim),
            (MX + 4.0, ly + 4.0),
            100.0,
            Align2::LEFT_CENTER,
            Src::Str("\u{2212}30 dB"),
        );
        if let Some((yy, ly)) = mg.early {
            let (a, z) = early_window(self.view);
            let _ = a;
            bufs.early.clear();
            let _ = write!(
                bufs.early,
                "{} {}",
                // The face's own short word: Spanish «tempranas» left no room for the time.
                frame::tr("face.spatium.early_word"),
                Ms(z)
            );
            let grow = if hot == Some(Target::Early) {
                1.25
            } else {
                1.0
            };
            let tri = [
                self.at(X1 - 7.0 * grow, yy),
                self.at(X1, yy - 8.0 * grow),
                self.at(X1 + 7.0 * grow, yy),
            ];
            self.b.polygon(&tri, p.early_hi);
            self.b
                .polyline(&[tri[0], tri[1], tri[2], tri[0]], k, p.glass);
            lead(self, yy, ly, -3.0, p.early_hi);
            let w = sans(11.5, p.early_hi);
            words_at(self, w, (MX + 4.0, ly + 4.0), &bufs.early);
        }
        let (yy, ly) = mg.pre;
        bufs.pre.clear();
        let _ = write!(
            bufs.pre,
            "{} {}",
            frame::tr("space.tail.pre_word"),
            Ms(self.view.s.predelay_ms)
        );
        let grow = if hot == Some(Target::Pre) { 1.25 } else { 1.0 };
        let tri = [
            self.at(X1 - 7.0 * grow, yy),
            self.at(X1, yy + 8.0 * grow),
            self.at(X1 + 7.0 * grow, yy),
        ];
        self.b.polygon(&tri, p.p_ink);
        self.b
            .polyline(&[tri[0], tri[1], tri[2], tri[0]], k, p.glass);
        lead(self, yy, ly, 3.0, p.p_ink);
        words_at(self, sans(11.5, p.p_ink), (MX + 4.0, ly + 4.0), &bufs.pre);
    }

    /// The legend in the clear corner over the highs (on a glass plate of its own where a
    /// curve would run under it).
    fn legend(&mut self, st: &State, bufs: &mut Bufs) {
        let p = *self.p;
        let k = self.m.k;
        let (lx, ly) = (Geo::x(2_600.0) + 22.0, YT + 12.0);
        let curve = self.view.s.target_curve();
        let box_ = Rect::from_min_max(
            pos2(lx - 6.0, ly - 12.0),
            pos2(GLASS.0 + GLASS.2 - 4.0, ly + 50.0),
        );
        let under = (0..N).any(|i| {
            let hz = hz_at(i);
            let x = Geo::x(hz);
            let t = curve.t60(hz).max(curve.base_t60(hz));
            (box_.left()..=box_.right()).contains(&x) && self.geo.y(self.geo.t0 + t) < box_.bottom()
        });
        if under {
            let r = Rect::from_min_max(
                self.at(box_.left(), box_.top()),
                self.at(box_.right(), box_.bottom()),
            );
            self.b
                .rrect(r, 4.0 * k, Fill::Solid(with_alpha(p.glass, 0.88)));
            self.b.rrect_stroke(r, 4.0 * k, k, p.pgrid);
        }
        let ink = sans(11.0, p.p_ink);
        let (a, z) = (self.at(lx, ly - 4.0), self.at(lx + 18.0, ly - 4.0));
        self.b.segment(a, z, 2.6 * k, p.late_hi, true);
        self.put(
            ink,
            (lx + 25.0, ly),
            76.0,
            Align2::LEFT_CENTER,
            Src::Key("face.spatium.down60"),
        );
        let ex = lx + 25.0 + 78.0;
        let dots = [self.at(ex, ly - 4.0), self.at(ex + 14.0, ly - 4.0)];
        self.b.dashed(&dots, 1.8 * k, p.p_ink, 1.8 * k, 4.0 * k);
        let room = GLASS.0 + GLASS.2 - (ex + 19.0) - 6.0;
        self.put(
            ink,
            (ex + 19.0, ly),
            room,
            Align2::LEFT_CENTER,
            Src::Key("space.engine"),
        );
        let dash = [self.at(lx, ly + 11.0), self.at(lx + 18.0, ly + 11.0)];
        self.b
            .dashed(&dash, 1.3 * k, with_alpha(p.p_ink, 0.85), 5.0 * k, 4.0 * k);
        let wide = GLASS.0 + GLASS.2 - (lx + 25.0) - 6.0;
        self.put(
            ink,
            (lx + 25.0, ly + 15.0),
            wide,
            Align2::LEFT_CENTER,
            Src::Key("face.spatium.without"),
        );
        let c = self.at(lx + 9.0, ly + 26.0);
        self.b.circle(c, 3.4 * k, Fill::Solid(p.glass));
        self.b.circle_stroke(c, 3.4 * k, 1.5 * k, p.p_ink);
        let bb = st
            .capture
            .measured
            .as_ref()
            .and_then(|m| m.broadband)
            .unwrap_or(f32::NAN);
        let lang = crate::i18n::locale();
        let mw = &mut bufs.measured;
        if mw.0 != bb.to_bits() || mw.1 != Some(lang) || mw.2.is_empty() {
            mw.2 = if bb.is_finite() {
                crate::i18n::tf("space.tail.measured", &[("s", &Secs(bb).to_string())])
            } else {
                crate::i18n::t("space.tail.measured_word")
            };
            mw.0 = bb.to_bits();
            mw.1 = Some(lang);
        }
        words_at(self, ink, (lx + 25.0, ly + 30.0), &bufs.measured.2);
        for (j, a) in SLICE.iter().enumerate() {
            let r =
                Rect::from_min_size(self.at(lx + j as f32 * 3.0, ly + 36.0), vec2(3.0, 9.0) * k);
            self.b.rect(r, Fill::Solid(mix(p.glass, p.late, *a)));
        }
        self.put(
            ink,
            (lx + 25.0, ly + 45.0),
            wide,
            Align2::LEFT_CENTER,
            Src::Key("face.spatium.slice"),
        );
    }
}

/// `text` at board `(x, y)` (its baseline), left-aligned in the room to the glass's edge.
fn words_at(pic: &mut Pic<'_>, w: Words, (x, y): (f32, f32), text: &str) {
    let room = GLASS.0 + GLASS.2 - x - 1.0;
    let spaced;
    let text = if w.mono {
        spaced = super::vault::mono_spaces(text);
        spaced.as_str()
    } else {
        text
    };
    w.put(
        pic.b,
        pic.s,
        pic.m,
        (x, y),
        room,
        Align2::LEFT_CENTER,
        Src::Str(text),
    );
}

impl Pic<'_> {
    /// The octave table on the vault's own axis: the curve asked for, what the engine's
    /// filters reach, what the last tail measured (an estimate where it was cut, «≈»).
    fn table(&mut self, st: &State, bufs: &mut Bufs) {
        let p = *self.p;
        let ry = YF + 15.0;
        let dim = sans(11.0, p.p_dim);
        self.put(
            dim,
            (GLASS.0 + 10.0, ry),
            40.0,
            Align2::LEFT_CENTER,
            Src::Str("Hz"),
        );
        let mono = self.mono(11.0, p.p_dim);
        for (hz, word) in OCTAVES.iter().zip(OCT_WORDS) {
            self.put(
                mono,
                (Geo::x(*hz), ry),
                40.0,
                Align2::CENTER_CENTER,
                Src::Str(word),
            );
        }
        self.put(mono, (X1, ry), 30.0, Align2::CENTER_CENTER, Src::Str("20k"));
        let curve = self.view.s.target_curve();
        let measured = st.capture.measured.as_ref();
        let label_w = Geo::x(OCTAVES[0]) - 18.0 - (GLASS.0 + 10.0);
        for (r, (key, ink, strong)) in [
            ("space.table.curve", p.late_hi, true),
            ("space.table.engine", p.p_dim, false),
            ("space.table.measured", p.p_ink, false),
        ]
        .into_iter()
        .enumerate()
        {
            let yy = ry + 14.0 + r as f32 * 14.0;
            let name = if strong {
                Words::new(11.0, ink).strong()
            } else {
                sans(11.0, ink)
            };
            self.put(
                name,
                (GLASS.0 + 10.0, yy),
                label_w,
                Align2::LEFT_CENTER,
                Src::Key(key),
            );
            if r == 2 && measured.is_none() {
                let x = Geo::x(OCTAVES[0]) - 16.0;
                self.put(
                    dim,
                    (x, yy),
                    X1 - x,
                    Align2::LEFT_CENTER,
                    Src::Key("space.table.measured_hint"),
                );
                continue;
            }
            let value = if strong {
                Words::new(11.5, ink).mono_strong()
            } else {
                self.mono(11.5, ink)
            };
            for (i, hz) in OCTAVES.iter().enumerate() {
                let x = Geo::x(*hz);
                bufs.cell.clear();
                let mut w = value;
                match r {
                    0 => {
                        let _ = write!(bufs.cell, "{:.2}", curve.t60(*hz));
                    }
                    1 => match achieved_t60(st, self.view, *hz) {
                        Some(v) => {
                            let _ = write!(bufs.cell, "{v:.2}");
                        }
                        None => {
                            bufs.cell.push('\u{2013}');
                            w = self.mono(11.5, p.p_dim);
                        }
                    },
                    _ => {
                        let cut = measured.is_some_and(|m| !m.complete[i]);
                        match measured.and_then(|m| m.t60[i]) {
                            Some(v) if cut => {
                                let _ = write!(bufs.cell, "\u{2248}{v:.2}");
                                w = self.mono(11.5, p.p_dim);
                            }
                            Some(v) => {
                                let _ = write!(bufs.cell, "{v:.2}");
                            }
                            None if cut => {
                                bufs.cell.push_str(frame::tr("space.table.cut"));
                                w = sans(11.0, p.p_dim);
                            }
                            None => {
                                bufs.cell.push('\u{2013}');
                                w = self.mono(11.5, p.p_dim);
                            }
                        }
                    }
                }
                w.put(
                    self.b,
                    self.s,
                    self.m,
                    (x, yy),
                    60.0,
                    Align2::CENTER_CENTER,
                    Src::Str(&bufs.cell),
                );
            }
        }
    }

    /// The post EQ's own lane, ±14 dB: its response (where it is above the lane's foot), its
    /// handles A–F with their letters on badges, its name in the margin.
    fn lane(
        &mut self,
        st: &State,
        host: &dyn FxHost,
        h: &Handles,
        hot: Option<Target>,
        bufs: &mut Bufs,
    ) {
        let p = *self.p;
        let k = self.m.k;
        let _ = bufs;
        self.hline(X0, X1, Geo::ey(0.0), 1.0, p.pgrid_hi);
        for (db, word) in [(12.0, "+12"), (0.0, "0"), (-12.0, "\u{2212}12")] {
            let y = Geo::ey(db);
            if db != 0.0 {
                self.hline(X0, X1, y, 0.8, p.pgrid);
            }
            let mono = self.mono(11.0, p.p_dim);
            self.put(
                mono,
                (X0 - 7.0, y + 4.0),
                40.0,
                Align2::RIGHT_CENTER,
                Src::Str(word),
            );
        }
        let live = self.view.s.post_eq_on && self.view.s.post_bands.iter().any(|b| b.active);
        if live {
            // The runs of the response above the lane's foot.
            let mut run = [Pos2::ZERO; N];
            let mut n = 0;
            let base = self.at(0.0, Geo::ey(0.0)).y;
            // What the EQ takes or gives, between its curve and 0 dB, across the lane (a
            // cut below its foot fills to the foot).
            let mut all = [Pos2::ZERO; N];
            for (i, q) in all.iter_mut().enumerate() {
                let hz = hz_at(i);
                let db = post_db(self.view, hz).clamp(-LANE_DB, LANE_DB);
                *q = self.at(Geo::x(hz), Geo::ey(db));
            }
            self.b.area(&all, base, with_alpha(p.tone, 0.16));
            let flush = |pic: &mut Pic<'_>, run: &[Pos2]| {
                if run.len() > 1 {
                    if p.glow > 0.0 {
                        let g = (p.glow / 2.2).min(1.0);
                        pic.b.polyline(run, 10.0 * k, with_alpha(p.tone, 0.10 * g));
                        pic.b.polyline(run, 5.5 * k, with_alpha(p.tone, 0.18 * g));
                    }
                    pic.b.polyline(run, 2.0 * k, p.tone);
                }
            };
            for i in 0..N {
                let hz = hz_at(i);
                let db = post_db(self.view, hz);
                if db > -LANE_DB {
                    run[n] = self.at(Geo::x(hz), Geo::ey(db));
                    n += 1;
                } else if n > 0 {
                    flush(self, &run[..n]);
                    n = 0;
                }
            }
            flush(self, &run[..n]);
        }
        let spec = host.spec();
        for (n, d) in h.post.iter().enumerate() {
            let Some((dot, badge)) = d else {
                continue;
            };
            let chosen = st.selected == Some((Curve::Post, n));
            let on = spec.get(skey(Curve::Post, n, "on")) >= 0.5;
            let (cd, cb) = (self.at(dot.x, dot.y), self.at(badge.x, badge.y));
            self.b.segment(cd, cb, 1.2 * k, p.tone, false);
            if chosen {
                self.b.circle_stroke(cd, 9.5 * k, 1.6 * k, p.p_ink);
            } else if hot == Some(Target::Post(n)) {
                self.b
                    .circle_stroke(cd, 9.0 * k, 1.2 * k, with_alpha(p.p_ink, 0.7));
            }
            if on {
                self.b.circle(cd, 5.5 * k, Fill::Solid(p.tone));
                self.b.circle_stroke(cd, 5.5 * k, 1.5 * k, p.glass);
            } else {
                self.b.circle(cd, 5.5 * k, Fill::Solid(p.glass));
                self.b.circle_stroke(cd, 4.8 * k, 1.5 * k, p.tone);
            }
            self.b.circle(cb, 8.5 * k, Fill::Solid(p.tone));
            self.b.circle_stroke(cb, 8.5 * k, 1.2 * k, p.glass);
            let w = Words::new(12.0, p.eq_ink).strong();
            self.put(
                w,
                (badge.x, badge.y + 4.2),
                16.0,
                Align2::CENTER_CENTER,
                Src::Str(POST_LETTER[n.min(5)]),
            );
        }
        let ink = if self.view.s.post_eq_on {
            p.tone
        } else {
            p.p_dim
        };
        self.put(
            sans(11.0, ink),
            (MX + 5.0, Geo::ey(0.0) + 4.0),
            100.0,
            Align2::LEFT_CENTER,
            Src::Key("fx.space.peq_on"),
        );
    }
}

/// The glass's gestures: a handle's drag (Shift a fifth as far), the roof's (Decay), the
/// early sill's and the floor's handles; a click chooses (in the lane, the nearest post
/// band), Alt-click bypasses, a double-click makes a band, the wheel sets a band's width,
/// right-click opens its menu, Delete removes the one chosen.
#[allow(clippy::too_many_arguments)]
fn gestures(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    m: &Map,
    view: &View,
    geo: &Geo,
    h: &Handles,
    resp: &egui::Response,
    target: Option<Target>,
) {
    let fine = ui.input(|i| i.modifiers.shift);
    let alt = ui.input(|i| i.modifiers.alt);
    let curve = view.s.target_curve();
    let at = resp.interact_pointer_pos().map(|pt| board_of(m, pt));
    if resp.drag_started() {
        let origin = ui
            .input(|i| i.pointer.press_origin())
            .map(|pt| board_of(m, pt));
        if let (Some(t), Some((bx, by))) = (target, origin.or(at)) {
            let spec = host.spec();
            let what = match t {
                Target::Band(n) => {
                    st.selected = Some((Curve::Decay, n));
                    st.mode = Curve::Decay;
                    let freq0 = spec.get(skey(Curve::Decay, n, "freq"));
                    Some((
                        What::Band {
                            n,
                            freq0,
                            mult0: spec.get(skey(Curve::Decay, n, "mult")),
                            t60_0: curve.t60(freq0),
                        },
                        h.decay[n].map_or(by, |(d, _)| d.y),
                    ))
                }
                Target::Post(n) => {
                    st.selected = Some((Curve::Post, n));
                    st.mode = Curve::Post;
                    let gain = spec.get(skey(Curve::Post, n, "gain"));
                    Some((
                        What::Post {
                            n,
                            freq0: spec.get(skey(Curve::Post, n, "freq")),
                        },
                        Geo::ey(gain),
                    ))
                }
                Target::Roof => {
                    let hz = Geo::hz(bx);
                    let t60 = curve.t60(hz);
                    Some((
                        What::Roof {
                            decay0: view.s.decay_s,
                            t60_0: t60,
                        },
                        geo.y(geo.t0 + t60),
                    ))
                }
                Target::Early => {
                    let (a, z) = early_window(view);
                    let mid = (a + z) * 0.5;
                    Some((
                        What::Early {
                            size0: view.s.er_size,
                            mid0: mid,
                        },
                        geo.y(geo.pre + mid / 1000.0),
                    ))
                }
                Target::Pre => Some((What::Pre, geo.y(geo.pre))),
                Target::Lane | Target::Vault => None,
            };
            st.vault.grab = what.map(|(what, y0)| Grab {
                what,
                top: geo.top,
                origin: (bx, by),
                y0,
            });
        }
    }
    if let (Some(g), Some((bx, by)), true) = (st.vault.grab, at, resp.dragged()) {
        let scale = if fine { 0.2 } else { 1.0 };
        let (dx, dy) = ((bx - g.origin.0) * scale, (by - g.origin.1) * scale);
        let y = g.y0 + dy;
        match g.what {
            What::Band {
                n,
                freq0,
                mult0,
                t60_0,
            } => {
                let key = |f: &str| skey(Curve::Decay, n, f);
                let freq = Geo::hz(Geo::x(freq0) + dx).clamp(20.0, 20_000.0);
                let shape = host.spec().get(key("shape")).round() as usize;
                let first = (key("freq"), Some(freq));
                if shape != 3 {
                    let want = (geo.t(y) - geo.t0).max(0.01);
                    let mult = (mult0 * want / t60_0.max(1e-3)).clamp(0.25, 4.0);
                    host.apply(
                        &[first, (key("mult"), Some(mult))],
                        "cmd.space_edit",
                        Some(G_CURVE),
                    );
                } else {
                    host.apply(&[first], "cmd.space_edit", Some(G_CURVE));
                }
            }
            What::Post { n, freq0 } => {
                let key = |f: &str| skey(Curve::Post, n, f);
                let freq = Geo::hz(Geo::x(freq0) + dx).clamp(20.0, 20_000.0);
                let shape = host.spec().get(key("shape")).round() as usize;
                let first = (key("freq"), Some(freq));
                if shape < 3 {
                    let gain = Geo::db(y).clamp(-18.0, 18.0);
                    host.apply(
                        &[first, (key("gain"), Some(gain))],
                        "cmd.space_edit",
                        Some(G_CURVE),
                    );
                } else {
                    host.apply(&[first], "cmd.space_edit", Some(G_CURVE));
                }
            }
            What::Roof { decay0, t60_0 } => {
                let want = (geo.t(y) - geo.t0).max(0.01);
                let decay = (decay0 * want / t60_0.max(1e-3)).clamp(0.1, 30.0);
                host.set("decay", decay, Some("decay"));
            }
            What::Early { size0, mid0 } => {
                let mid = ((geo.t(y) - geo.pre) * 1000.0).max(0.1);
                let size = (size0 * mid / mid0.max(0.1)).clamp(0.25, ER_SIZE_MAX);
                host.set("er_size", size, Some("er_size"));
            }
            What::Pre => {
                let ms = (geo.t(y) * 1000.0).clamp(0.0, 500.0);
                host.apply(
                    &[("predelay", Some(ms)), ("sync", Some(0.0))],
                    "cmd.space_edit",
                    Some(G_PRE),
                );
            }
        }
    }
    if resp.drag_stopped() && st.vault.grab.take().is_some() {
        host.end_gesture();
    }
    if resp.clicked() {
        match target {
            Some(Target::Band(n)) | Some(Target::Post(n)) => {
                let c = if matches!(target, Some(Target::Band(_))) {
                    Curve::Decay
                } else {
                    Curve::Post
                };
                if alt {
                    let k = skey(c, n, "on");
                    let on = host.spec().get(k) >= 0.5;
                    host.set(k, if on { 0.0 } else { 1.0 }, None);
                } else {
                    st.selected = Some((c, n));
                    st.mode = c;
                }
            }
            Some(Target::Lane) => {
                // The post band nearest the click across, if one is near.
                if let Some((bx, _)) = at {
                    let near = h
                        .post
                        .iter()
                        .enumerate()
                        .filter_map(|(n, d)| d.map(|(dot, _)| (n, (dot.x - bx).abs())))
                        .filter(|(_, d)| *d <= 36.0)
                        .min_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
                    if let Some((n, _)) = near {
                        st.selected = Some((Curve::Post, n));
                        st.mode = Curve::Post;
                    }
                }
            }
            _ => {}
        }
    }
    if resp.double_clicked() {
        if let (Some(t), Some((bx, by))) = (target, at) {
            match t {
                Target::Vault | Target::Roof => {
                    add_band(host, st, view, geo, Curve::Decay, (bx, by))
                }
                Target::Lane => add_band(host, st, view, geo, Curve::Post, (bx, by)),
                _ => {}
            }
        }
    }
    // The wheel over a handle: its width (Q), or a cut's slope in 6 dB steps.
    if let Some(Target::Band(n) | Target::Post(n)) = target {
        let c = if matches!(target, Some(Target::Band(_))) {
            Curve::Decay
        } else {
            Curve::Post
        };
        let scroll = ui.input(|i| i.smooth_scroll_delta.y);
        if scroll != 0.0 && resp.hovered() {
            let shape = host.spec().get(skey(c, n, "shape")).round() as usize;
            if c == Curve::Post && shape >= 3 {
                let k = skey(c, n, "slope");
                let slope = host.spec().get(k);
                let step = if scroll > 0.0 { 6.0 } else { -6.0 };
                host.set(k, (slope + step).clamp(6.0, 96.0), None);
            } else {
                let k = skey(c, n, "q");
                let q = host.spec().get(k);
                let rate = if fine { 0.0015 } else { 0.006 };
                host.set(k, (q * (scroll * rate).exp2()).clamp(0.1, 10.0), Some(k));
            }
        }
    }
    if resp.secondary_clicked() {
        let band = match target {
            Some(Target::Band(n)) => Some((Curve::Decay, n)),
            Some(Target::Post(n)) => Some((Curve::Post, n)),
            _ => st.selected,
        }
        .filter(|(c, n)| band_used(host.spec(), *c, *n));
        if let (Some((c, n)), Some(pt)) = (band, resp.interact_pointer_pos().or(resp.hover_pos())) {
            st.menu = Some((c, n, pt));
        }
    }
    if let Some((c, n)) = st.selected {
        if resp.hovered() && ui.input(|i| i.key_pressed(egui::Key::Delete)) {
            remove_band(host, st, c, n);
        }
    }
    match st.vault.grab.map(|g| g.what).map_or(target, |w| match w {
        What::Band { .. } | What::Post { .. } => Some(Target::Band(0)),
        _ => Some(Target::Roof),
    }) {
        Some(Target::Band(_) | Target::Post(_)) => ui.ctx().set_cursor_icon(egui::CursorIcon::Grab),
        Some(Target::Roof | Target::Early | Target::Pre) => {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical)
        }
        _ => {}
    }
}

/// Make a band at the first free number on `curve` where the pointer is (board point),
/// shaped by where: at the edges a shelf (a post band's outermost a cut), on the vault's
/// floor a notch, elsewhere a bell. One step.
fn add_band(
    host: &mut dyn FxHost,
    st: &mut State,
    view: &View,
    geo: &Geo,
    curve: Curve,
    (bx, by): (f32, f32),
) {
    let cap = match curve {
        Curve::Decay => DECAY_BANDS,
        Curve::Post => POST_BANDS,
    };
    let Some(n) = (0..cap).find(|b| !band_used(host.spec(), curve, *b)) else {
        host.status(crate::i18n::t("space.no_free_band"));
        return;
    };
    let fx = ((bx - X0) / (X1 - X0)).clamp(0.0, 1.0);
    let freq = Geo::hz(bx).clamp(20.0, 20_000.0);
    let key = |f: &str| skey(curve, n, f);
    let mut edits: [(&str, Option<f32>); 4] = [
        (key("used"), Some(1.0)),
        (key("freq"), Some(freq)),
        ("", None),
        ("", None),
    ];
    match curve {
        Curve::Decay => {
            let floor = by > YF - (YF - YT) * 0.08;
            let shape = if fx < 0.1 {
                1.0
            } else if fx > 0.9 {
                2.0
            } else if floor {
                3.0
            } else {
                0.0
            };
            edits[2] = (key("shape"), Some(shape));
            edits[3] = if shape != 3.0 {
                let base = view.s.target_curve().base_t60(freq);
                let want = (geo.t(by) - geo.t0).max(0.01);
                (key("mult"), Some((want / base.max(1e-3)).clamp(0.25, 4.0)))
            } else {
                (key("q"), Some(4.0))
            };
        }
        Curve::Post => {
            let shape = if fx < 0.05 {
                3.0
            } else if fx > 0.95 {
                4.0
            } else if fx < 0.12 {
                1.0
            } else if fx > 0.88 {
                2.0
            } else {
                0.0
            };
            edits[2] = (key("shape"), Some(shape));
            if shape < 3.0 {
                edits[3] = (key("gain"), Some(Geo::db(by).clamp(-18.0, 18.0)));
            }
        }
    }
    let used = if edits[3].0.is_empty() { 3 } else { 4 };
    host.apply(&edits[..used], "cmd.space_edit", None);
    st.selected = Some((curve, n));
    st.mode = curve;
}

/// The help line for what the pointer is on; over the vault itself, what the curve, the
/// engine and the post EQ are at the frequency under it.
fn help(
    ui: &egui::Ui,
    st: &State,
    view: &View,
    geo: &Geo,
    target: Option<Target>,
    at: Option<(f32, f32)>,
) {
    let Some(t) = target else {
        return;
    };
    let ctx = ui.ctx();
    match t {
        Target::Band(n) | Target::Post(n) => {
            let (c, key) = if matches!(t, Target::Band(_)) {
                (Curve::Decay, "space.decay_band_n")
            } else {
                (Curve::Post, "space.post_band_n")
            };
            let name = crate::i18n::tf(key, &[("n", &Label(c, n).to_string())]);
            hint::set_text(
                ctx,
                &name,
                frame::tr("face.spatium.handle_tip"),
                Caps {
                    menu: true,
                    ..Caps::NONE
                },
            );
        }
        Target::Early => hint::set_text(
            ctx,
            frame::tr("space.early"),
            frame::tr("face.spatium.early_tip"),
            Caps::NONE,
        ),
        Target::Pre => hint::set_text(
            ctx,
            frame::tr("fx.space.predelay"),
            frame::tr("face.spatium.pre_tip"),
            Caps::NONE,
        ),
        Target::Roof => hint::set_text(
            ctx,
            frame::tr("fx.space.decay"),
            frame::tr("face.spatium.roof_tip"),
            Caps::NONE,
        ),
        Target::Lane => hint::set_text(
            ctx,
            frame::tr("fx.space.peq_on"),
            frame::tr("face.spatium.lane_tip"),
            Caps::NONE,
        ),
        Target::Vault => {
            let Some((bx, _)) = at else {
                return;
            };
            let hz = Geo::hz(bx);
            let c = view.s.target_curve();
            let mut name = format!(
                "{}  \u{b7}  {} {}",
                super::Hz(hz),
                frame::tr("space.curve.decay"),
                Secs(c.t60(hz))
            );
            if let Some(a) = achieved_t60(st, view, hz) {
                let _ = write!(name, "  \u{b7}  {} {}", frame::tr("space.engine"), Secs(a));
            }
            if view.s.post_eq_on {
                let _ = write!(name, "  \u{b7}  EQ {:+.1} dB", post_db(view, hz));
            }
            let _ = geo;
            hint::set_text(
                ctx,
                &name,
                frame::tr("face.spatium.vault_tip"),
                Caps {
                    menu: true,
                    ..Caps::NONE
                },
            );
        }
    }
}
