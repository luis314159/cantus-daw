//! The river's glass and the vectorscope (round 51, Latitudo's face; `stereo_river.rs`).
//!
//! The river: lows to highs across, the left speaker one bank and the right the other, as
//! wide at each frequency as `cantus_dsp::latitudo::view::width_at` says the unit leaves the
//! image (the bands over their Linkwitz–Riley crossovers, the mono crossover's high-pass, the
//! width and the mid and side gains); the part past the speakers in orange, the streamlines
//! where a sound panned 25, 50 and 75 % lands. Its handles: each band's level (up and down),
//! the two crossovers' tabs and the mono line (sideways); under it each band's correlation
//! and the tone of the mid and the side (`tone_db`), a handle on each shelf's corner. A drag
//! moves what was pressed by what the pointer travelled, one undo step; a double-click puts
//! it back.
//!
//! The scope draws the output's points from the telemetry, the newest brightest, their polar
//! outline, with rings that follow its zoom; its readings are the meters' (the 300 ms
//! memory), the input's correlation a thin mark and the lowest of three seconds a triangle.
//! When the sound stops they hold (ADR 0192).

use super::river::{self as rv, glass, mono, mono_semi, sans, text_w, Hits, F_HI, F_LO};
use super::State;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::LatitudoInk;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, Style};
use crate::views::fx::board::Map;
use crate::views::fx::board::Words;
use crate::views::fx::frame;
use crate::views::fx::host::FxHost;
use cantus_dsp::latitudo::view::telemetry;
use cantus_dsp::latitudo::{self, StereoSettings};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};
use std::f32::consts::{FRAC_1_SQRT_2, PI};
use std::fmt::Write as _;

/// The polar outline's bins over the upper half-turn.
pub const BINS: usize = 32;
/// Points the river's curves are drawn with.
const N: usize = 200;

/// The river's glass (board), its plot's left and right, its centre line and the reach of
/// 200 % from it.
const GLASS: (f32, f32, f32, f32) = (34.0, 76.0, 796.0, 276.0);
const GX0: f32 = 84.0;
const GX1: f32 = 830.0;
const CY: f32 = 169.0;
const REACH: f32 = 79.0;
/// The tabs' row, the frequency row, the correlation row, the tone lane.
const RY: f32 = 88.0;
const AX: f32 = 267.0;
const AY: f32 = 284.0;
const TY0: f32 = 294.0;
const TY1: f32 = 344.0;
/// The scope's glass, its centre and radius (board).
const SCOPE: (f32, f32, f32, f32) = (848.0, 76.0, 218.0, 240.0);
const SC: (f32, f32) = (957.0, 171.0);
const SR: f32 = 80.0;

/// What a drag on the glass holds: what was pressed, where, and its value then.
#[derive(Copy, Clone, Debug, PartialEq)]
pub enum Grab {
    /// A band's bar (0 low, 1 mid, 2 high) and its width.
    Band(usize, Pos2, f32),
    /// A crossover (0 low, 1 high) and its frequency.
    Cross(usize, Pos2, f32),
    /// The mono line and its frequency.
    Mono(Pos2, f32),
    /// A shelf (0 mid low, 1 mid high, 2 side low, 3 side high), its frequency and gain.
    Shelf(usize, Pos2, f32, f32),
}

impl Grab {
    /// The handle held, its gesture's identity apart.
    fn handle(&self) -> Handle {
        match *self {
            Grab::Band(i, ..) => Handle::Band(i),
            Grab::Cross(i, ..) => Handle::Cross(i),
            Grab::Mono(..) => Handle::Mono,
            Grab::Shelf(i, ..) => Handle::Shelf(i),
        }
    }
}

/// A handle on the glass.
#[derive(Copy, Clone, Debug, PartialEq)]
enum Handle {
    Band(usize),
    Cross(usize),
    Mono,
    Shelf(usize),
}

const BAND_KEYS: [&str; 3] = ["w_lo", "w_mid", "w_hi"];
const CROSS_KEYS: [&str; 2] = ["x_lo", "x_hi"];
const SHELF_KEYS: [(&str, &str); 4] = [
    ("m_lo_f", "m_lo"),
    ("m_hi_f", "m_hi"),
    ("s_lo_f", "s_lo"),
    ("s_hi_f", "s_hi"),
];

/// The river's scales this frame (board coordinates).
#[derive(Copy, Clone, Debug)]
struct Geo {
    /// 200 % reaches `REACH × scale` from the centre line.
    scale: f32,
    /// The tone lane's range, ± dB.
    range: f32,
}

impl Geo {
    fn fx(f: f32) -> f32 {
        let t = (f.clamp(F_LO, F_HI) / F_LO).ln() / (F_HI / F_LO).ln();
        GX0 + t * (GX1 - GX0)
    }

    fn f_of(x: f32) -> f32 {
        let t = ((x - GX0) / (GX1 - GX0)).clamp(0.0, 1.0);
        F_LO * (F_HI / F_LO).powf(t)
    }

    /// The height of width `p` (1 = 100 %) on bank `sd` (−1 up, +1 down).
    fn wy(&self, p: f32, sd: f32) -> f32 {
        CY + sd * p * 0.5 * REACH * self.scale
    }

    /// Board points per unit of width (1 = 100 %) on a bank.
    fn per_width(&self) -> f32 {
        0.5 * REACH * self.scale
    }

    fn tc() -> f32 {
        (TY0 + TY1) * 0.5
    }

    /// The height of `db` on the tone lane.
    fn gy(&self, db: f32) -> f32 {
        Self::tc() - db / self.range * (TY1 - TY0) * 0.5 * 0.82
    }

    /// Board points per dB on the tone lane.
    fn per_db(&self) -> f32 {
        (TY1 - TY0) * 0.5 * 0.82 / self.range
    }
}

/// The width the global controls give every band: width and the side against the mid.
fn global(ss: &StereoSettings) -> f32 {
    ss.width * latitudo::db_to_gain(ss.side_db) / latitudo::db_to_gain(ss.mid_db)
}

/// The bands' spans: (left, right) in Hz.
fn spans(ss: &StereoSettings) -> [(f32, f32); 3] {
    let (lo, hi) = ss.crossovers();
    [(F_LO, lo), (lo, hi), (hi, F_HI)]
}

/// Each shelf's corner and gain.
fn shelf(ss: &StereoSettings, i: usize) -> (f32, f32) {
    [
        (ss.mid_lo_hz, ss.mid_lo_db),
        (ss.mid_hi_hz, ss.mid_hi_db),
        (ss.side_lo_hz, ss.side_lo_db),
        (ss.side_hi_hz, ss.side_hi_db),
    ][i]
}

/// A point on screen in board coordinates.
fn board(m: &Map, p: Pos2) -> (f32, f32) {
    let o = m.p(0.0, 38.0);
    ((p.x - o.x) / m.k, (p.y - o.y) / m.k + 38.0)
}

/// The curves this frame: the width at each of `N` frequencies, the mid's and the side's
/// tone, and the scales they need.
struct Curves {
    hz: [f32; N],
    width: [f32; N],
    mid: [f32; N],
    side: [f32; N],
    geo: Geo,
}

fn curves(ss: &StereoSettings, sr: f32) -> Curves {
    let mut c = Curves {
        hz: [0.0; N],
        width: [0.0; N],
        mid: [0.0; N],
        side: [0.0; N],
        geo: Geo {
            scale: 1.0,
            range: 6.0,
        },
    };
    let mut widest = 0.0f32;
    let mut loudest = 0.0f32;
    for i in 0..N {
        let f = F_LO * (F_HI / F_LO).powf(i as f32 / (N - 1) as f32);
        c.hz[i] = f;
        c.width[i] = latitudo::width_at(ss, sr, f);
        let (m, s) = latitudo::tone_db(ss, sr, f);
        c.mid[i] = m;
        c.side[i] = s;
        widest = widest.max(c.width[i]);
        loudest = loudest.max(m.abs()).max(s.abs());
    }
    let g = global(ss);
    for w in [ss.w_lo, ss.w_mid, ss.w_hi] {
        widest = widest.max(g * w);
    }
    // A wider image than 200 % is drawn smaller, so it never runs off the glass; a shelf
    // past the lane's 6 dB steps the lane to 12.
    if widest > 2.0 {
        c.geo.scale = 2.0 / widest;
    }
    if loudest > 7.3 {
        c.geo.range = 12.0;
    }
    c
}

/// Where the handles are now (board).
struct Places {
    /// Each band's bar: its centre, its half-length and its span's ends.
    bars: [(f32, f32, f32, f32, f32); 3],
    /// The crossovers' lines and their tabs' centres (pushed apart when they would meet).
    cross: [(f32, f32); 2],
    /// The mono line (parked at the left end while off).
    mono: f32,
    /// The shelves: their corner on the curve, their disc.
    shelves: [((f32, f32), (f32, f32)); 4],
}

fn places(ctx: &egui::Context, s: &Style, m: &Map, ss: &StereoSettings, c: &Curves) -> Places {
    let g = global(ss);
    let sp = spans(ss);
    let mut bars = [(0.0, 0.0, 0.0, 0.0, 0.0); 3];
    for (i, (a, z)) in sp.iter().enumerate() {
        let (xa, xb) = (Geo::fx(*a) + 6.0, Geo::fx(*z) - 6.0);
        // The low band's bar sits over the lows (the board's place, a third of the way in),
        // the others over their span's middle.
        let xm = if i == 0 {
            xa + (xb - xa) * 0.365
        } else {
            (xa + xb) * 0.5
        };
        let half = 24.0f32.min(((xb - xa) * 0.5).max(6.0));
        let w = g * [ss.w_lo, ss.w_mid, ss.w_hi][i];
        bars[i] = (xm, c.geo.wy(w, -1.0), half, xa, xb);
    }
    let (lo, hi) = ss.crossovers();
    let lines = [Geo::fx(lo), Geo::fx(hi)];
    let tw = |hz: f32| {
        let mut b = String::new();
        rv::hz_words(hz, &mut b);
        text_w(ctx, s, m, &mono(11.0, Color32::TRANSPARENT), Src::Str(&b)) + 12.0
    };
    let (w0, w1) = (tw(lo), tw(hi));
    let mut tabs = lines;
    let short = (w0 + w1) * 0.5 + 4.0 - (tabs[1] - tabs[0]);
    if short > 0.0 {
        tabs[0] -= short * 0.5;
        tabs[1] += short * 0.5;
    }
    tabs[0] = tabs[0].max(GX0 + w0 * 0.5);
    tabs[1] = tabs[1].min(GX1 - w1 * 0.5);
    let mono = if ss.mono_on() {
        Geo::fx(ss.mono_hz)
    } else {
        GX0
    };
    let tc = Geo::tc();
    let mut shelves = [((0.0, 0.0), (0.0, 0.0)); 4];
    for (i, sh) in shelves.iter_mut().enumerate() {
        let (f, _) = shelf(ss, i);
        let (m_db, s_db) = latitudo_tone_at(c, f);
        let db = if i < 2 { m_db } else { s_db };
        let x = Geo::fx(f);
        let disc = if i < 2 { tc - 17.0 } else { tc + 17.0 };
        *sh = ((x, c.geo.gy(db)), (x, disc));
    }
    Places {
        bars,
        cross: [(lines[0], tabs[0]), (lines[1], tabs[1])],
        mono,
        shelves,
    }
}

/// The tone curves at `f`, read off the drawn samples (log-interpolated).
fn latitudo_tone_at(c: &Curves, f: f32) -> (f32, f32) {
    let t = ((f.clamp(F_LO, F_HI) / F_LO).ln() / (F_HI / F_LO).ln()) * (N - 1) as f32;
    let i = (t.floor() as usize).min(N - 2);
    let u = t - i as f32;
    (
        c.mid[i] + (c.mid[i + 1] - c.mid[i]) * u,
        c.side[i] + (c.side[i + 1] - c.side[i]) * u,
    )
}

/// The handle under board point `(x, y)`.
fn handle_at(pl: &Places, (x, y): (f32, f32)) -> Option<Handle> {
    let near = 7.0;
    if y > TY0 - 12.0 {
        return (0..4)
            .map(|i| {
                let ((cx, cy), (dx, dy)) = pl.shelves[i];
                let d = ((x - dx).powi(2) + (y - dy).powi(2))
                    .sqrt()
                    .min(((x - cx).powi(2) + (y - cy).powi(2)).sqrt() + 3.0);
                (i, d)
            })
            .filter(|(_, d)| *d < 11.0)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(i, _)| Handle::Shelf(i));
    }
    let top = CY - REACH - 4.0;
    let foot = CY + REACH + 4.0;
    if !(RY - 10.0..=foot).contains(&y) || !(GX0 - 4.0..=GX1 + 4.0).contains(&x) {
        return None;
    }
    let on_row = y < RY + 10.0;
    if (x - pl.mono).abs() < near || (on_row && (x - pl.mono).abs() < 8.0) {
        return Some(Handle::Mono);
    }
    for (i, (line, tab)) in pl.cross.iter().enumerate() {
        if (y >= top && (x - line).abs() < near) || (on_row && (x - tab).abs() < 24.0) {
            return Some(Handle::Cross(i));
        }
    }
    pl.bars
        .iter()
        .position(|(_, by, _, xa, xb)| (y - by).abs() < 8.0 && x >= *xa && x <= *xb)
        .map(Handle::Band)
}

/// The river and the scope, with their gestures; their places into `hits`.
#[allow(clippy::too_many_arguments)]
pub(super) fn show(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LatitudoInk,
    ss: &StereoSettings,
    tel: &[f32; 64],
    sr: f32,
    hits: &mut Hits,
) {
    let c = curves(ss, sr);
    let pl = places(ui.ctx(), s, m, ss, &c);
    let (gx, gy_, gw, gh) = GLASS;
    let glass_r = m.r(gx, gy_, gw, gh);
    let resp = ui.interact(glass_r, ui.id().with("lat-river"), Sense::click_and_drag());
    let hover = resp.hover_pos().map(|q| board(m, q));
    let hot = st
        .river
        .grab
        .map(|g| g.handle())
        .or_else(|| hover.and_then(|q| handle_at(&pl, q)));
    gestures(host, st, ui, m, &resp, ss, &c, &pl, hot);
    let mut buf = std::mem::take(&mut st.river.buf);
    // The readings: the last that came with sound, held while it is silent (ADR 0192).
    let heard = st.held.is_some();
    let shown = st.held.unwrap_or(*tel);
    with_brush(&ui.painter_at(m.board()), |b| {
        river(b, s, m, p, ss, (&shown, heard), &c, &pl, hot, &mut buf);
    });
    hits.glass = glass_r;
    hits.river = Rect::from_min_max(m.p(GX0, CY - REACH - 4.0), m.p(GX1, CY + REACH + 4.0));
    hits.lane = Rect::from_min_max(m.p(GX0, TY0), m.p(GX1, TY1));
    hits.cy = m.p(0.0, CY).y;
    hits.half = c.geo.per_width() * m.k;
    for i in 0..3 {
        hits.bands[i] = m.p(pl.bars[i].0, pl.bars[i].1);
    }
    for i in 0..2 {
        hits.cross[i] = m.p(pl.cross[i].1, RY);
    }
    hits.mono = m.p(pl.mono, RY - 2.0);
    for i in 0..4 {
        let (x, y) = pl.shelves[i].1;
        hits.shelves[i] = m.p(x, y);
    }
    st.river.now.scale = c.geo.scale;
    st.river.now.tone_range = c.geo.range;
    scope(st, ui, s, m, p, (&shown, heard), &mut buf, hits);
    st.river.buf = buf;
}

/// The range of one of the unit's parameters.
fn range(key: &str) -> (f32, f32) {
    cantus_core::EffectKind::Stereo
        .param(key)
        .map_or((0.0, 1.0), |i| (i.min, i.max))
}

/// The glass's gestures: a drag moves the handle pressed by what the pointer travelled (one
/// undo step), a double-click puts it back; the cursor and the help line say what is under
/// the pointer.
#[allow(clippy::too_many_arguments)]
fn gestures(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    m: &Map,
    resp: &egui::Response,
    ss: &StereoSettings,
    c: &Curves,
    pl: &Places,
    hot: Option<Handle>,
) {
    if resp.drag_started() {
        // Decide by where the button went down: by the time a drag is recognised the
        // pointer has already moved off the handle.
        let at = ui.input(|i| i.pointer.press_origin()).or(resp.hover_pos());
        st.river.grab = at.and_then(|q| {
            let h = handle_at(pl, board(m, q))?;
            Some(match h {
                Handle::Band(i) => Grab::Band(i, q, [ss.w_lo, ss.w_mid, ss.w_hi][i]),
                Handle::Cross(i) => {
                    let (lo, hi) = ss.crossovers();
                    Grab::Cross(i, q, [lo, hi][i])
                }
                Handle::Mono => Grab::Mono(q, ss.mono_hz),
                Handle::Shelf(i) => {
                    let (f, g) = shelf(ss, i);
                    Grab::Shelf(i, q, f, g)
                }
            })
        });
    }
    if let (Some(g), Some(q)) = (st.river.grab, resp.interact_pointer_pos()) {
        if resp.dragged() {
            drag(host, ss, &c.geo, g, (q - grab_from(g)) / m.k);
        }
    }
    if resp.drag_stopped() {
        st.river.grab = None;
        host.end_gesture();
    }
    if resp.double_clicked() {
        if let Some(h) = hot {
            reset(host, h);
        }
    }
    match hot {
        Some(Handle::Cross(_)) | Some(Handle::Mono) => {
            ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal)
        }
        Some(Handle::Band(_)) => ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical),
        Some(Handle::Shelf(_)) => ui.ctx().set_cursor_icon(egui::CursorIcon::Grab),
        None => {}
    }
    if resp.hovered() {
        let (name, tip) = match hot {
            Some(Handle::Band(i)) => (
                ["fx.st.w_lo", "fx.st.w_mid", "fx.st.w_hi"][i],
                "face.latitudo.bar_tip",
            ),
            Some(Handle::Cross(i)) => (["fx.st.x_lo", "fx.st.x_hi"][i], "face.latitudo.tab_tip"),
            Some(Handle::Mono) => ("fx.st.mono", "face.latitudo.line_tip"),
            Some(Handle::Shelf(i)) => (
                ["fx.st.m_lo", "fx.st.m_hi", "fx.st.s_lo", "fx.st.s_hi"][i],
                "face.latitudo.handle_tip",
            ),
            None => ("face.latitudo.title", "face.latitudo.river_tip"),
        };
        hint::set_text(ui.ctx(), frame::tr(name), frame::tr(tip), Caps::NONE);
    }
}

fn grab_from(g: Grab) -> Pos2 {
    match g {
        Grab::Band(_, q, _) | Grab::Cross(_, q, _) | Grab::Mono(q, _) | Grab::Shelf(_, q, ..) => q,
    }
}

/// A value on the glass set whole in the mono face, its unit as large as its number and a
/// full space between them, as the board prints them («220 Hz», «115 %»): the kit sets a
/// readout's unit smaller after the first plain space, so that space becomes a no-break one.
fn whole(buf: &mut String) {
    if let Some(i) = buf.find(' ') {
        buf.replace_range(i..i + 1, "\u{a0}");
    }
}

/// Move what is held by `d` (board points) from where it was pressed.
fn drag(host: &mut dyn FxHost, ss: &StereoSettings, geo: &Geo, g: Grab, d: egui::Vec2) {
    match g {
        Grab::Band(i, _, w0) => {
            let gl = global(ss);
            if gl > 1e-3 {
                let mut w = (w0 - d.y / geo.per_width() / gl).clamp(0.0, 2.0);
                // 100 % is a wire: land on it exactly when near.
                if (w - 1.0).abs() < 0.03 {
                    w = 1.0;
                }
                host.set(BAND_KEYS[i], w, Some(BAND_KEYS[i]));
            }
        }
        Grab::Cross(i, _, hz0) => {
            let key = CROSS_KEYS[i];
            let (lo, hi) = range(key);
            let hz = Geo::f_of(Geo::fx(hz0) + d.x);
            let hz = if i == 0 {
                hz.min(ss.x_hi / latitudo::MIN_BAND_RATIO)
            } else {
                hz.max(ss.x_lo * latitudo::MIN_BAND_RATIO)
            };
            host.set(key, hz.clamp(lo, hi), Some(key));
        }
        Grab::Mono(_, hz0) => {
            let from = if hz0 <= latitudo::MONO_OFF_HZ + 0.01 {
                GX0
            } else {
                Geo::fx(hz0)
            };
            let x = from + d.x;
            let (lo, hi) = range("mono");
            // Pulled back to the left end, it is off.
            let v = if x < Geo::fx(25.0) {
                lo
            } else {
                Geo::f_of(x).clamp(lo, hi)
            };
            host.set("mono", v, Some("mono"));
        }
        Grab::Shelf(i, _, hz0, db0) => {
            let (fk, gk) = SHELF_KEYS[i];
            let (flo, fhi) = range(fk);
            let mut db = (db0 - d.y / geo.per_db()).clamp(-12.0, 12.0);
            // 0 dB is a wire: land on it exactly when near.
            if db.abs() < 0.25 {
                db = 0.0;
            }
            let gesture = ["shelf-0", "shelf-1", "shelf-2", "shelf-3"][i];
            let hz = Geo::f_of(Geo::fx(hz0) + d.x).clamp(flo, fhi);
            host.set(fk, hz, Some(gesture));
            host.set(gk, db, Some(gesture));
        }
    }
}

/// A double-click puts a handle back: a band to 100 %, a crossover where it was made, the
/// mono line off, a shelf to 0 dB.
fn reset(host: &mut dyn FxHost, h: Handle) {
    let default = |key: &str| {
        cantus_core::EffectKind::Stereo
            .param(key)
            .map_or(0.0, |i| i.default)
    };
    match h {
        Handle::Band(i) => host.set(BAND_KEYS[i], 1.0, None),
        Handle::Cross(i) => host.set(CROSS_KEYS[i], default(CROSS_KEYS[i]), None),
        Handle::Mono => host.set("mono", latitudo::MONO_OFF_HZ, None),
        Handle::Shelf(i) => host.set(SHELF_KEYS[i].1, 0.0, None),
    }
}

/// How strong Night's bloom is in `p`'s room: none in Slate and Paper, whole in Night.
fn bloom(p: &LatitudoInk) -> f32 {
    (p.glow / 2.2).clamp(0.0, 1.0)
}

/// A line's glow in Night: two wide, faint strokes under it (the light recipe's rings).
fn glow_line(b: &mut Brush, pts: &[Pos2], col: Color32, k: f32, f: f32) {
    if f <= 0.0 || pts.len() < 2 {
        return;
    }
    for (w, a) in [(10.0, 0.10), (5.5, 0.18)] {
        b.polyline(pts, w * k, with_alpha(col, a * f));
    }
}

/// A word on a small plate of the glass's own ground, so nothing drawn under it shows
/// through (a hatch, a streamline, the scope's points).
#[allow(clippy::too_many_arguments)]
fn plated(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    ground: Color32,
    words: &Words,
    (x, y): (f32, f32),
    align: Align2,
    text: &str,
) {
    let ctx = b.ctx().clone();
    let w = text_w(&ctx, s, m, words, Src::Str(text));
    let left = match align.x() {
        egui::Align::Min => x,
        egui::Align::Center => x - w * 0.5,
        egui::Align::Max => x - w,
    };
    let h = words.size;
    b.rrect(
        m.r(left - 3.0, y - h * 0.86, w + 6.0, h + 2.0),
        3.0 * m.k,
        Fill::Solid(with_alpha(ground, 0.92)),
    );
    words.put(
        b,
        s,
        m,
        (left, y),
        w + 4.0,
        Align2::LEFT_CENTER,
        Src::Str(text),
    );
}

/// The river on its glass: the grid, the closed ground under the mono crossover, the water
/// and its banks, the speakers, the handles, each band's correlation, the tone.
#[allow(clippy::too_many_arguments)]
fn river(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LatitudoInk,
    ss: &StereoSettings,
    (tel, heard): (&[f32; 64], bool),
    c: &Curves,
    pl: &Places,
    hot: Option<Handle>,
    buf: &mut String,
) {
    let k = m.k;
    let geo = c.geo;
    glass(b, m, p, GLASS);
    let top = CY - REACH - 4.0;
    let foot = CY + REACH + 4.0;
    let gx = GLASS.0;
    // The frequency grid, through the river and the lane.
    let freq = mono(11.0, p.p_dim);
    for (f, w) in [
        (50.0f32, "50"),
        (100.0, "100"),
        (200.0, "200"),
        (500.0, "500"),
        (1_000.0, "1k"),
        (2_000.0, "2k"),
        (5_000.0, "5k"),
        (10_000.0, "10k"),
    ] {
        let x = m.p(Geo::fx(f), 0.0).x;
        b.vline(x, m.p(0.0, top).y, m.p(0.0, foot).y, 0.8 * k, p.pgrid);
        b.vline(x, m.p(0.0, TY0).y, m.p(0.0, TY1).y, 0.8 * k, p.pgrid);
        freq.put(
            b,
            s,
            m,
            (Geo::fx(f), AX),
            40.0,
            Align2::CENTER_CENTER,
            Src::Str(w),
        );
    }
    sans(11.0, p.p_dim).put(
        b,
        s,
        m,
        (gx + 10.0, AX),
        30.0,
        Align2::LEFT_CENTER,
        Src::Str("Hz"),
    );
    // Below the mono crossover: the closed ground, hatched.
    if ss.mono_on() && pl.mono > GX0 + 1.0 {
        let h = foot - top;
        let mut xx = GX0 - h;
        while xx < pl.mono {
            let t0 = ((GX0 - xx) / h).max(0.0);
            let t1 = ((pl.mono - xx) / h).min(1.0);
            if t1 > t0 {
                b.segment(
                    m.p(xx + t0 * h, foot - t0 * h),
                    m.p(xx + t1 * h, foot - t1 * h),
                    k,
                    with_alpha(p.pgrid_hi, 0.8),
                    false,
                );
            }
            xx += 9.0;
        }
    }
    water(b, m, p, c);
    // The centre line and the speakers: the banks at 100 %.
    b.dashed(
        &[m.p(GX0, CY), m.p(GX1, CY)],
        k,
        with_alpha(p.p_ink, 0.55),
        k,
        4.0 * k,
    );
    for sd in [-1.0, 1.0] {
        let y = geo.wy(1.0, sd);
        b.dashed(
            &[m.p(GX0, y), m.p(GX1, y)],
            1.1 * k,
            with_alpha(p.p_ink, 0.8),
            6.0 * k,
            5.0 * k,
        );
    }
    let axis = mono(11.0, p.p_dim);
    for (w, sd, which) in [
        (2.0, -1.0, 0),
        (1.0, -1.0, 1),
        (0.0, 1.0, 2),
        (1.0, 1.0, 3),
        (2.0, 1.0, 4),
    ] {
        let y = geo.wy(w, sd);
        let dy = match which {
            0 => 8.0,
            4 => 1.0,
            _ => 4.0,
        };
        buf.clear();
        match which {
            1 => {
                let _ = write!(buf, "{} 100", crate::i18n::side_left());
            }
            3 => {
                let _ = write!(buf, "{} 100", crate::i18n::side_right());
            }
            2 => buf.push('0'),
            _ => buf.push_str("200\u{a0}%"),
        }
        let ink = if w == 1.0 { p.p_ink } else { p.p_dim };
        let words = Words { color: ink, ..axis };
        words.put(
            b,
            s,
            m,
            (GX0 - 7.0, y + dy),
            46.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
    }
    handles(b, s, m, p, ss, pl, hot, buf);
    correlations(b, s, m, p, ss, (tel, heard), buf);
    tone(b, s, m, p, c, pl, hot, buf);
}

/// The water: as wide as the image at each frequency, green within the speakers (lighter
/// toward the middle, as the board's gradient over the whole river), orange past them, the
/// streamlines of a quarter, a half and three quarters, and the banks.
fn water(b: &mut Brush, m: &Map, p: &LatitudoInk, c: &Curves) {
    let k = m.k;
    let geo = c.geo;
    let xs: [f32; N] = std::array::from_fn(|i| m.p(Geo::fx(c.hz[i]), 0.0).x);
    let cy = m.p(0.0, CY).y;
    let per = geo.per_width() * k;
    let inside = |i: usize| c.width[i].min(1.0) * per;
    let tallest = (0..N).map(inside).fold(0.0f32, f32::max).max(1e-3);
    let alpha = |h: f32| 0.16 + 0.26 * (h / tallest);
    let mid = with_alpha(p.midc, 0.16);
    for i in 1..N {
        let (h0, h1) = (inside(i - 1), inside(i));
        if h0 < 0.05 && h1 < 0.05 {
            continue;
        }
        let (x0, x1) = (xs[i - 1], xs[i]);
        let (c0, c1) = (with_alpha(p.midc, alpha(h0)), with_alpha(p.midc, alpha(h1)));
        for sd in [-1.0f32, 1.0] {
            let (a, z) = (pos2(x0, cy + sd * h0), pos2(x1, cy + sd * h1));
            let (ma, mz) = (pos2(x0, cy), pos2(x1, cy));
            b.shaded_tri([a, z, mz], [c0, c1, mid]);
            b.shaded_tri([a, mz, ma], [c0, mid, mid]);
        }
    }
    // Past the speakers: more side than the source had.
    let over = with_alpha(p.sidec, 0.42);
    for sd in [-1.0f32, 1.0] {
        let edge: [Pos2; N] =
            std::array::from_fn(|i| pos2(xs[i], cy + sd * c.width[i].max(1.0) * per));
        let bank: [Pos2; N] = std::array::from_fn(|i| pos2(xs[i], cy + sd * per));
        b.between(&edge, &bank, over);
    }
    for (q, a) in [(0.25f32, 0.35f32), (0.5, 0.5), (0.75, 0.65)] {
        for sd in [-1.0f32, 1.0] {
            let pts: [Pos2; N] =
                std::array::from_fn(|i| pos2(xs[i], cy + sd * c.width[i] * q * per));
            b.polyline(&pts, k, with_alpha(p.mid_hi, a));
        }
    }
    let f = bloom(p);
    for sd in [-1.0f32, 1.0] {
        let pts: [Pos2; N] = std::array::from_fn(|i| pos2(xs[i], cy + sd * c.width[i] * per));
        glow_line(b, &pts, p.midc, k, f);
        // The bank in runs of one colour: green within the speakers, orange past them.
        let past = |j: usize| c.width[j] > 1.0 || c.width[j + 1] > 1.0;
        let mut start = 0;
        for j in 0..N - 1 {
            let last = j == N - 2;
            if last || past(j + 1) != past(start) {
                let col = if past(start) { p.side_hi } else { p.mid_hi };
                b.polyline(&pts[start..=j + 1], 2.4 * k, col);
                start = j + 1;
            }
        }
    }
}

/// A crossover's tab across (board): its left and right, centred at `at`.
fn buf2_width(
    ctx: &egui::Context,
    s: &Style,
    m: &Map,
    words: &Words,
    hz: f32,
    at: f32,
) -> (f32, f32) {
    let mut b = String::new();
    rv::hz_words(hz, &mut b);
    let w = text_w(ctx, s, m, words, Src::Str(&b)) + 12.0;
    (at - w * 0.5, at + w * 0.5)
}

/// The handles on the river: the crossovers' lines and tabs, the mono line with its
/// triangle and its words, the bands' bars and levels.
#[allow(clippy::too_many_arguments)]
fn handles(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LatitudoInk,
    ss: &StereoSettings,
    pl: &Places,
    hot: Option<Handle>,
    buf: &mut String,
) {
    let k = m.k;
    let foot = CY + REACH + 4.0;
    let words = mono(11.0, p.p_ink);
    let (lo, hi) = ss.crossovers();
    for (i, hz) in [lo, hi].into_iter().enumerate() {
        let (line, tab) = pl.cross[i];
        let on = hot == Some(Handle::Cross(i));
        let col = if on { p.p_ink } else { p.p_dim };
        b.vline(
            m.p(line, 0.0).x,
            m.p(0.0, RY + 9.0).y,
            m.p(0.0, foot).y,
            if on { 2.0 } else { 1.4 } * k,
            col,
        );
        if (tab - line).abs() > 0.5 {
            b.segment(m.p(line, RY + 9.0), m.p(tab, RY + 8.5), 1.2 * k, col, false);
        }
        buf.clear();
        rv::hz_words(hz, buf);
        whole(buf);
        let ctx = b.ctx().clone();
        let ww = text_w(&ctx, s, m, &words, Src::Str(buf)) + 12.0;
        let r = m.r(tab - ww * 0.5, RY - 8.0, ww, 17.0);
        b.rrect(r, 3.0 * k, Fill::Solid(p.glass_hi));
        b.rrect_stroke(r, 3.0 * k, 1.2 * k, col);
        words.put(
            b,
            s,
            m,
            (tab, RY + 4.0),
            ww,
            Align2::CENTER_CENTER,
            Src::Str(buf),
        );
    }
    // The mono line: parked dim at the left end while off, a triangle to pull.
    let on = hot == Some(Handle::Mono);
    let live = ss.mono_on();
    let ink = if live || on {
        p.p_ink
    } else {
        with_alpha(p.p_dim, 0.7)
    };
    let mx = pl.mono;
    b.vline(
        m.p(mx, 0.0).x,
        m.p(0.0, RY + 9.0).y,
        m.p(0.0, foot).y,
        if on { 2.4 } else { 1.6 } * k,
        ink,
    );
    b.polygon(
        &[
            m.p(mx - 6.0, RY - 6.0),
            m.p(mx + 6.0, RY - 6.0),
            m.p(mx, RY + 8.0),
        ],
        ink,
    );
    buf.clear();
    if live {
        let mut hzw = String::new();
        rv::hz_words(ss.mono_hz, &mut hzw);
        buf.push_str(&crate::i18n::tf(
            "face.latitudo.mono_below",
            &[("hz", &hzw)],
        ));
    } else {
        buf.push_str(frame::tr("face.latitudo.mono_off"));
    }
    let sw = sans(11.0, p.p_ink);
    let ctx = b.ctx().clone();
    let tw = text_w(&ctx, s, m, &sw, Src::Str(buf));
    // Left of the line as drawn, else right of it, else a row lower: clear of the tabs and
    // of the axis's words.
    let tabs: [(f32, f32); 2] =
        std::array::from_fn(|i| buf2_width(&ctx, s, m, &words, [lo, hi][i], pl.cross[i].1));
    let free = |l: f32, r: f32| {
        l >= GX0 + 2.0 && r <= GX1 - 2.0 && tabs.iter().all(|(a, z)| r + 4.0 < *a || l - 4.0 > *z)
    };
    let (x, y, align) = if free(mx - 11.0 - tw, mx - 11.0) {
        (mx - 11.0, RY + 4.0, Align2::RIGHT_CENTER)
    } else if free(mx + 11.0, mx + 11.0 + tw) {
        (mx + 11.0, RY + 4.0, Align2::LEFT_CENTER)
    } else if mx - 8.0 - tw >= GX0 + 2.0 {
        (mx - 8.0, RY + 22.0, Align2::RIGHT_CENTER)
    } else {
        (mx + 8.0, RY + 22.0, Align2::LEFT_CENTER)
    };
    plated(b, s, m, p.glass, &sw, (x, y), align, buf);
    // The bands' levels: a bar over each band, dragged up and down; its level over it when
    // it is past the speakers, under it (on its plate) when not.
    let level = mono_semi(13.0, p.p_ink);
    for (i, (xm, y, half, _, _)) in pl.bars.iter().enumerate() {
        let on = hot == Some(Handle::Band(i));
        let col = if on { p.mid_hi } else { p.p_ink };
        b.segment(
            m.p(xm - half, *y),
            m.p(xm + half, *y),
            if on { 5.5 } else { 4.0 } * k,
            col,
            false,
        );
        let w = global(ss) * [ss.w_lo, ss.w_mid, ss.w_hi][i];
        buf.clear();
        let _ = write!(buf, "{:.0}\u{a0}%", w * 100.0);
        if w > 1.12 {
            level.put(
                b,
                s,
                m,
                (*xm, y - 8.0),
                70.0,
                Align2::CENTER_CENTER,
                Src::Str(buf),
            );
        } else {
            plated(
                b,
                s,
                m,
                p.glass,
                &level,
                (*xm, y + 16.0),
                Align2::CENTER_CENTER,
                buf,
            );
        }
    }
}

/// `+0.78`, `−0.09`: two decimals, a true minus.
fn signed_2(v: f32, b: &mut String) {
    let r = (v * 100.0).round() / 100.0;
    if r < 0.0 {
        let _ = write!(b, "\u{2212}{:.2}", -r);
    } else {
        let _ = write!(b, "+{:.2}", r.abs());
    }
}

/// Each band's correlation, between the river and the tone, on its own span.
fn correlations(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LatitudoInk,
    ss: &StereoSettings,
    (tel, heard): (&[f32; 64], bool),
    buf: &mut String,
) {
    let k = m.k;
    let (gx, ..) = GLASS;
    sans(11.0, p.p_dim).put(
        b,
        s,
        m,
        (gx + 10.0, AY),
        44.0,
        Align2::LEFT_CENTER,
        Src::Key("face.latitudo.corr"),
    );
    let y = m.p(0.0, AY - 4.0).y;
    for (i, (a, z)) in spans(ss).iter().enumerate() {
        let (xa, xb) = (Geo::fx(*a) + 6.0, Geo::fx(*z) - 6.0);
        if xb - xa < 8.0 {
            continue;
        }
        let c = (xa + xb) * 0.5;
        if !heard {
            b.hline(m.p(xa, 0.0).x, m.p(xb, 0.0).x, y, 1.6 * k, p.pgrid_hi);
            continue;
        }
        let v = tel[telemetry::BAND_CORR + i];
        let col = if v > 0.2 { p.midc } else { p.bad };
        if xb - xa > 64.0 {
            let line = with_alpha(col, 0.8);
            b.hline(m.p(xa, 0.0).x, m.p(c - 26.0, 0.0).x, y, 1.6 * k, line);
            b.hline(m.p(c + 26.0, 0.0).x, m.p(xb, 0.0).x, y, 1.6 * k, line);
        }
        buf.clear();
        signed_2(v, buf);
        mono_semi(11.5, col).put(b, s, m, (c, AY), 52.0, Align2::CENTER_CENTER, Src::Str(buf));
    }
}

/// The tone of the mid and of the side on the lane, a handle on each shelf's corner: its
/// letter on a disc clear of both curves (the mid's above, the side's below).
#[allow(clippy::too_many_arguments)]
fn tone(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LatitudoInk,
    c: &Curves,
    pl: &Places,
    hot: Option<Handle>,
    buf: &mut String,
) {
    let k = m.k;
    let geo = c.geo;
    let r = geo.range;
    let axis = mono(11.0, p.p_dim);
    for d in [r, 0.0, -r] {
        let y = m.p(0.0, geo.gy(d)).y;
        let col = if d == 0.0 { p.pgrid_hi } else { p.pgrid };
        b.hline(m.p(GX0, 0.0).x, m.p(GX1, 0.0).x, y, 0.9 * k, col);
        buf.clear();
        if d > 0.0 {
            let _ = write!(buf, "+{d:.0} dB");
        } else if d < 0.0 {
            let _ = write!(buf, "\u{2212}{:.0}", -d);
        } else {
            buf.push('0');
        }
        axis.put(
            b,
            s,
            m,
            (GX0 - 7.0, geo.gy(d) + 4.0),
            46.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
    }
    let f = bloom(p);
    for (vals, col) in [(&c.side, p.sidec), (&c.mid, p.midc)] {
        let pts: [Pos2; N] = std::array::from_fn(|i| m.p(Geo::fx(c.hz[i]), geo.gy(vals[i])));
        glow_line(b, &pts, col, k, f);
        b.polyline(&pts, 2.0 * k, col);
    }
    for i in 0..4 {
        let ((x, cy), (dx, dy)) = pl.shelves[i];
        let col = if i < 2 { p.midc } else { p.sidec };
        b.segment(m.p(x, cy), m.p(dx, dy), 1.3 * k, col, false);
        b.circle(m.p(x, cy), 4.9 * k, Fill::Solid(p.glass));
        b.circle(m.p(x, cy), 3.6 * k, Fill::Solid(col));
        if hot == Some(Handle::Shelf(i)) {
            b.circle_stroke(m.p(dx, dy), 11.0 * k, 1.4 * k, p.p_ink);
        }
        b.circle(m.p(dx, dy), 9.0 * k, Fill::Solid(p.glass));
        b.circle(m.p(dx, dy), 8.0 * k, Fill::Solid(col));
        let letter = if i < 2 {
            crate::i18n::mid_letter()
        } else {
            crate::i18n::side_letter()
        };
        Words::new(12.0, p.disc_ink).strong().put(
            b,
            s,
            m,
            (dx, dy + 4.2),
            16.0,
            Align2::CENTER_CENTER,
            Src::Str(letter),
        );
    }
    let lx = Geo::fx(1_000.0);
    let y = geo.gy(r) + 4.0;
    Words::new(11.0, p.mid_hi).strong().put(
        b,
        s,
        m,
        (lx, y),
        56.0,
        Align2::CENTER_CENTER,
        Src::Key("face.latitudo.mid"),
    );
    Words::new(11.0, p.side_hi).strong().put(
        b,
        s,
        m,
        (lx + 60.0, y),
        56.0,
        Align2::CENTER_CENTER,
        Src::Key("face.latitudo.side"),
    );
}

/// A balance as dB toward a side: `L 1.5 dB`, `R 0.8 dB`, or `C`.
fn balance_words(v: f32, b: &mut String) {
    let v = v.clamp(-0.9999, 0.9999);
    let db = 10.0 * ((1.0 + v) / (1.0 - v)).log10();
    if db.abs() < 0.05 {
        b.push_str(frame::tr("st.centre"));
    } else if db < 0.0 {
        let _ = write!(b, "{} {:.1} dB", crate::i18n::side_left(), -db);
    } else {
        let _ = write!(b, "{} {db:.1} dB", crate::i18n::side_right());
    }
}

/// The correlation's colour: green toward mono, the warning's below it.
fn corr_ink(v: f32, p: &LatitudoInk) -> Color32 {
    if v < 0.0 {
        p.bad
    } else if v < 0.3 {
        mix(p.bad, p.midc, v / 0.3)
    } else {
        p.midc
    }
}

/// The vectorscope at the river's mouth (its centre on the river's centre line): the
/// output's points, the newest brightest, their polar outline, the rings at 0, −6 and −12 dB
/// where the zoom puts them; the side's level in its corner; the correlation and the balance
/// under it with the input's mark and the lowest of three seconds.
#[allow(clippy::too_many_arguments)]
fn scope(
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LatitudoInk,
    (tel, heard): (&[f32; 64], bool),
    buf: &mut String,
    hits: &mut Hits,
) {
    let k = m.k;
    let rect = m.r(SCOPE.0, SCOPE.1, SCOPE.2, SCOPE.3);
    hits.scope = rect;
    let resp = ui.interact(rect, ui.id().with("lat-scope"), Sense::hover());
    if let Some(q) = resp.hover_pos() {
        let (_, y) = board(m, q);
        let (name, tip) = if y < 255.0 {
            ("st.card.scope", "st.scope_tip")
        } else if y < 276.0 {
            ("st.corr", "st.corr_tip")
        } else {
            ("st.bal", "st.bal_tip")
        };
        hint::set_text(ui.ctx(), frame::tr(name), frame::tr(tip), Caps::NONE);
    }
    // The zoom follows the level, so a quiet mix still fills the scope; it and the outline
    // move only as new points come.
    let n = st.points.len();
    let fresh = st.fresh > 0;
    let mean = if n > 0 {
        st.points.iter().map(|(l, r)| l * l + r * r).sum::<f32>() / n as f32
    } else {
        0.0
    };
    let target = (0.42 / mean.sqrt().max(0.004)).clamp(0.5, 60.0);
    let rv = &mut st.river;
    if rv.zoom <= 0.0 {
        rv.zoom = target;
    } else if fresh {
        rv.zoom += (target - rv.zoom) * 0.08;
    }
    if fresh || !rv.polar_ready {
        let mut bins = [0.0f32; BINS];
        for (l, r) in &st.points {
            let (x, y) = ((r - l) * FRAC_1_SQRT_2, (l + r) * FRAC_1_SQRT_2);
            let (x, y) = if y < 0.0 { (-x, -y) } else { (x, y) };
            let d = (x * x + y * y).sqrt();
            if d > 1e-6 {
                let a = y.atan2(x).clamp(0.0, PI);
                bins[((a / PI) * BINS as f32).min(BINS as f32 - 1.0) as usize] += d;
            }
        }
        let top = bins.iter().copied().fold(0.0f32, f32::max);
        if top > 0.0 {
            for (o, b) in rv.polar.iter_mut().zip(bins) {
                let v = b / top;
                *o = if rv.polar_ready {
                    *o + (v - *o) * 0.15
                } else {
                    v
                };
            }
            rv.polar_ready = true;
        }
    }
    let zoom = rv.zoom;
    rv.now.points = n;
    rv.now.heard = heard;
    rv.now.corr = tel[telemetry::CORR];
    let worst = st.worst();
    let polar = st.river.polar;
    let polar_ready = st.river.polar_ready;
    with_brush(&ui.painter_at(m.board()), |b| {
        glass(b, m, p, SCOPE);
        let c = m.p(SC.0, SC.1);
        let rr = SR * k;
        let ring = |b: &mut Brush, r: f32| b.circle_stroke(c, r, k, p.pgrid_hi);
        ring(b, rr);
        let rings: [(f32, f32); 3] =
            [0.0f32, -6.0, -12.0].map(|d| (d, 10f32.powf(d / 20.0) * zoom * SR));
        for (_, r) in rings.iter().filter(|(_, r)| *r > 6.0 && *r < SR * 0.97) {
            ring(b, r * k);
        }
        for a in [-90.0f32, 0.0, 45.0, -45.0] {
            let v = egui::Vec2::angled(a.to_radians()) * rr;
            b.segment(c - v, c + v, 0.8 * k, p.pgrid_hi, false);
        }
        // The points, the newest brightest (a third at a time).
        let dot = 1.8 * k;
        for (i, (l, r)) in st.points.iter().enumerate() {
            let x = (r - l) * FRAC_1_SQRT_2 * zoom;
            let y = (l + r) * FRAC_1_SQRT_2 * zoom;
            let f = 1.0 / (x * x + y * y).sqrt().max(1.0);
            let a = [0.35, 0.6, 0.9][(i * 3 / n.max(1)).min(2)];
            let at = pos2(c.x + x * f * rr, c.y - y * f * rr);
            b.rect(
                Rect::from_center_size(at, vec2(dot, dot)),
                Fill::Solid(with_alpha(p.midc, a)),
            );
        }
        if polar_ready && n > 0 {
            let pts: [Pos2; BINS + 1] = std::array::from_fn(|j| {
                let v = polar[j.min(BINS - 1)];
                let a = j as f32 / BINS as f32 * PI;
                let r = rr * (0.08 + 0.9 * v);
                pos2(c.x + a.cos() * r, c.y - a.sin() * r)
            });
            b.polyline(&pts, 1.4 * k, with_alpha(p.p_ink, 0.62));
        }
        let q = SR * FRAC_1_SQRT_2;
        let letters = Words::new(12.0, p.p_ink).strong();
        let (cx, cy) = SC;
        for (w, x, y, al) in [
            (
                crate::i18n::mid_letter(),
                cx,
                cy - SR - 6.0,
                Align2::CENTER_CENTER,
            ),
            (
                crate::i18n::side_letter(),
                cx - SR - 6.0,
                cy + 4.0,
                Align2::RIGHT_CENTER,
            ),
            (
                crate::i18n::side_letter(),
                cx + SR + 6.0,
                cy + 4.0,
                Align2::LEFT_CENTER,
            ),
            (
                crate::i18n::side_left(),
                cx - q - 7.0,
                cy - q - 3.0,
                Align2::RIGHT_CENTER,
            ),
            (
                crate::i18n::side_right(),
                cx + q + 7.0,
                cy - q - 3.0,
                Align2::LEFT_CENTER,
            ),
        ] {
            letters.put(b, s, m, (x, y), 16.0, al, Src::Str(w));
        }
        let num = mono(11.0, p.p_dim);
        for (d, r) in rings.iter().filter(|(_, r)| *r > 6.0 && *r < SR * 0.97) {
            buf.clear();
            if *d == 0.0 {
                buf.push('0');
            } else {
                let _ = write!(buf, "\u{2212}{:.0}", -d);
            }
            let e = q * 0.62;
            let foot = r * FRAC_1_SQRT_2;
            if *d == -12.0 && foot < e - 4.0 {
                // This ring runs inside the cloud: its number stands clear, on a lead.
                b.segment(
                    m.p(cx - foot, cy + foot),
                    m.p(cx - e, cy + e),
                    0.9 * k,
                    p.p_dim,
                    false,
                );
                plated(
                    b,
                    s,
                    m,
                    p.glass,
                    &num,
                    (cx - e - 3.0, cy + e + 7.0),
                    Align2::RIGHT_CENTER,
                    buf,
                );
            } else if *d == -12.0 {
                plated(
                    b,
                    s,
                    m,
                    p.glass,
                    &num,
                    (cx - foot - 5.0, cy + foot + 9.0),
                    Align2::RIGHT_CENTER,
                    buf,
                );
            } else {
                plated(
                    b,
                    s,
                    m,
                    p.glass,
                    &num,
                    (cx + foot + 5.0, cy + foot + 9.0),
                    Align2::LEFT_CENTER,
                    buf,
                );
            }
        }
        if n == 0 {
            sans(11.5, p.p_dim).put(
                b,
                s,
                m,
                (cx, cy + 4.0),
                200.0,
                Align2::CENTER_CENTER,
                Src::Key("face.latitudo.empty"),
            );
        }
        // The side's level against the mid, in its corner.
        buf.clear();
        let side = tel[telemetry::SIDE_DB];
        if !heard {
            buf.push('\u{2014}');
        } else if side <= cantus_dsp::latitudo::view::SIDE_FLOOR_DB {
            buf.push_str("\u{2212}\u{221e}\u{a0}dB");
        } else {
            crate::views::fx::modfx::db_pill(side, buf);
        }
        whole(buf);
        let right = 1058.0;
        let vw = mono(11.0, p.p_ink);
        let ctx = b.ctx().clone();
        let w = text_w(&ctx, s, m, &vw, Src::Str(buf));
        vw.put(
            b,
            s,
            m,
            (right, 92.0),
            w + 6.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
        Words::new(11.0, p.side_hi).strong().put(
            b,
            s,
            m,
            (right - w - 5.0, 92.0),
            70.0,
            Align2::RIGHT_CENTER,
            Src::Key("face.latitudo.side"),
        );
        meters(b, s, m, p, (tel, heard), worst, buf);
    });
}

/// The correlation and the balance under the scope, as today: centre-zero bars with their
/// quarter lines, the input's thin mark, the lowest of three seconds a triangle under the
/// correlation; their legend under them.
fn meters(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LatitudoInk,
    (tel, heard): (&[f32; 64], bool),
    worst: Option<f32>,
    buf: &mut String,
) {
    let k = m.k;
    let (x, w) = (858.0, 198.0);
    let (bx, bw) = (x + 34.0, w - 34.0 - 67.0);
    let xv = |u: f32| bx + bw * 0.5 + u.clamp(-1.0, 1.0) * bw * 0.5;
    for (row, y) in [(0usize, 260.0f32), (1, 280.0)] {
        let label = if row == 0 {
            "face.latitudo.corr"
        } else {
            "face.latitudo.bal"
        };
        sans(11.5, p.p_dim).put(
            b,
            s,
            m,
            (x, y + 9.0),
            34.0,
            Align2::LEFT_CENTER,
            Src::Key(label),
        );
        let well = m.r(bx, y - 1.0, bw, 12.0);
        b.rrect(well, 2.0 * k, Fill::Solid(p.bar_ground));
        b.rrect_stroke(well, 2.0 * k, 0.8 * k, p.pgrid_hi);
        for q in [-0.5, 0.5] {
            b.vline(
                m.p(xv(q), 0.0).x,
                m.p(0.0, y + 1.0).y,
                m.p(0.0, y + 9.0).y,
                k,
                p.pgrid_hi,
            );
        }
        let (v, inp) = if row == 0 {
            (tel[telemetry::CORR], tel[telemetry::IN_CORR])
        } else {
            (tel[telemetry::BAL], tel[telemetry::IN_BAL])
        };
        if heard {
            let col = if row == 0 { corr_ink(v, p) } else { p.midc };
            let (a, z) = (xv(0.0).min(xv(v)), xv(0.0).max(xv(v)));
            b.rrect(m.r(a, y + 1.5, (z - a).max(2.0), 7.0), k, Fill::Solid(col));
        }
        b.vline(
            m.p(xv(0.0), 0.0).x,
            m.p(0.0, y + 1.0).y,
            m.p(0.0, y + 9.0).y,
            k,
            p.p_dim,
        );
        if row == 1 {
            let ends = sans(11.0, p.p_dim);
            ends.put(
                b,
                s,
                m,
                (bx + 4.0, y + 9.0),
                12.0,
                Align2::LEFT_CENTER,
                Src::Str(crate::i18n::side_left()),
            );
            ends.put(
                b,
                s,
                m,
                (bx + bw - 4.0, y + 9.0),
                12.0,
                Align2::RIGHT_CENTER,
                Src::Str(crate::i18n::side_right()),
            );
        }
        if heard {
            let xi = m.p(xv(inp), 0.0).x;
            let (y0, y1) = (m.p(0.0, y - 2.5).y, m.p(0.0, y + 12.5).y);
            b.vline(xi, y0, y1, 4.0 * k, p.glass);
            b.vline(xi, y0, y1, 1.8 * k, p.p_ink);
        }
        if let (0, Some(lo), true) = (row, worst, heard) {
            let xw = xv(lo);
            let tri = [
                m.p(xw, y + 10.0),
                m.p(xw + 5.0, y + 16.5),
                m.p(xw - 5.0, y + 16.5),
            ];
            let edge = [
                m.p(xw, y + 8.6),
                m.p(xw + 6.4, y + 17.3),
                m.p(xw - 6.4, y + 17.3),
            ];
            b.polygon(&edge, p.glass);
            b.polygon(&tri, corr_ink(lo, p));
        }
        buf.clear();
        if !heard {
            buf.push('\u{2014}');
        } else if row == 0 {
            signed_2(v, buf);
        } else {
            balance_words(v, buf);
        }
        mono(11.5, p.p_ink).put(
            b,
            s,
            m,
            (x + w, y + 9.0),
            66.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
    }
    // The legend: the thin mark is the input's, the triangle the lowest of three seconds.
    b.vline(
        m.p(861.0, 0.0).x,
        m.p(0.0, 299.0).y,
        m.p(0.0, 310.0).y,
        1.8 * k,
        p.p_ink,
    );
    let words = sans(11.0, p.p_dim);
    words.put(
        b,
        s,
        m,
        (868.0, 308.0),
        80.0,
        Align2::LEFT_CENTER,
        Src::Key("face.latitudo.input"),
    );
    let ctx = b.ctx().clone();
    let tx = 868.0 + text_w(&ctx, s, m, &words, Src::Key("face.latitudo.input")) + 27.0;
    b.polygon(
        &[m.p(tx + 5.0, 300.0), m.p(tx + 10.0, 307.0), m.p(tx, 307.0)],
        p.midc,
    );
    words.put(
        b,
        s,
        m,
        (tx + 15.0, 308.0),
        1062.0 - tx - 15.0,
        Align2::LEFT_CENTER,
        Src::Key("face.latitudo.lowest"),
    );
}
