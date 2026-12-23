//! Phasis as **a sweep map** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces2/phasis-A.png`, «Barrido»): one linked picture — the sweep map (time
//! across, frequency up: the level as an amber glow, the notches as teal lanes sweeping
//! between Low and High, the right channel's a quiet ghost under the left's) and, beside it
//! on the same frequency axis, the response now; Low and High are bound lines through both;
//! the playhead is the LFO's phase from the telemetry, its rings where the left lanes cross
//! it are the response's notches. Under it one stomp plate of soft rubber knobs: Rate and
//! Feedback the heroes, Stages a stepped rotary.
//!
//! Every curve is the DSP's (`phasis_law.rs`): the map is made from the settings when they
//! change; the playhead and the response now are the telemetry's, so they stop with the
//! sound and the face asks for no frames of its own. The covering, the plate and the knobs
//! are the unit's in every theme (`skin::boards`'s three rooms); the glass stays dark.

use super::super::board::{self as bd, Map, Readout, Words};
use super::super::host::FxHost;
use super::super::{controls, frame, modfx};
use super::law::{self, Stages, Sweep, COLS, MAX_NOTCHES, ROWS};
use crate::kit::board as part;
use crate::kit::brush::Baked;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{PhasisInk, PhasisPal, PHASIS_ROOMS};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_dsp::modfx_clock::tel;
use cantus_dsp::modfx_lfo::Shape;
use cantus_dsp::phasis::{PhasisSettings, PhasisStyle, T_FC_L};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1240.0, 640.0);
/// The glass, on the board.
const GLASS: (f32, f32, f32, f32) = (22.0, 54.0, 1218.0, 358.0);
/// The map's and the response's plots: the frequency axis from `PY1` (20 Hz) up to `PY0`.
const PY0: f32 = 84.0;
const PY1: f32 = 332.0;
const GX0: f32 = 114.0;
const MX1: f32 = 22.0 + 1196.0 * 0.70;
const RX0: f32 = MX1 + 18.0;
const RX1: f32 = 1218.0 - 74.0;
/// The response pane's gain axis.
const R_LO: f32 = -30.0;
const R_HI: f32 = 6.0;
/// The level's glow: its range (dB) and its five stops.
const G_LO: f32 = -30.0;
const G_HI: f32 = 12.0;
/// The plate, and the wells' top.
const PLATE: (f32, f32, f32, f32) = (14.0, 376.0, 1226.0, 610.0);
const WB: f32 = 566.0;

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    pub rate: Rect,
    /// Free, Sync.
    pub clock: [Rect; 2],
    pub shapes: [Rect; 6],
    pub edge: Rect,
    pub spread: Rect,
    pub stages: Rect,
    pub lo: Rect,
    pub hi: Rect,
    /// Classic, Lamp vibe.
    pub style: [Rect; 2],
    pub intensity: Rect,
    pub fb: Rect,
    pub mix: Rect,
    pub out: Rect,
    /// The bound lines' grips: High, Low (their handles; their tags drag too).
    pub bounds: [Rect; 2],
    /// The glass.
    pub glass: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            rate: n,
            clock: [n; 2],
            shapes: [n; 6],
            edge: n,
            spread: n,
            stages: n,
            lo: n,
            hi: n,
            style: [n; 2],
            intensity: n,
            fb: n,
            mix: n,
            out: n,
            bounds: [n; 2],
            glass: n,
        }
    }
}

/// What the glass shows now (tests read it).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Now {
    /// The playhead's place across the map (0 … 1), from the LFO's phase; none before the
    /// unit has run.
    pub at: Option<f32>,
    /// The stages' (first stage's) frequency now, Hz.
    pub fc: f32,
    /// The notches now, Hz, low to high.
    pub notches: [f32; MAX_NOTCHES],
    pub count: usize,
}

/// What the face remembers between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    /// The map, made when the settings change.
    pub sweep: Option<Box<Sweep>>,
    made: u64,
    /// The map's glow and lanes as drawn, and what they were drawn for.
    baked: Baked,
    baked_for: Option<(u64, Rect, PhasisInk)>,
    pub now: Now,
    /// A bound line being dragged: its key.
    drag: Option<&'static str>,
    buf: String,
    /// The LFO's phase and the stages' frequency last frame, and when they last moved:
    /// the playhead moves while the unit sweeps; when it holds (the sound stopped, the
    /// unit bypassed) the face rests and asks for no frame. (The block count is no sign:
    /// a stopped song's units still run their blocks.)
    heard: (f32, f32),
    moved_at: Option<f64>,
}

/// How long the playhead may wait for the next block before the face rests (a large
/// buffer's blocks come a few frames apart).
const STALE_S: f64 = 0.25;

impl Face {
    /// The playhead moves (the LFO turns) or a bound is held: frames wanted.
    pub fn live(&self) -> bool {
        self.moved_at.is_some() || self.drag.is_some()
    }

    /// Note this frame's telemetry at `now` (seconds).
    fn heard(&mut self, tel: &[f32; 64], now: f64) {
        let at = (tel[tel::PHASE_L], tel[T_FC_L]);
        if tel[tel::BLOCKS] > 0.0 && at != self.heard {
            self.heard = at;
            self.moved_at = Some(now);
        } else if self.moved_at.is_some_and(|t| now - t > STALE_S || now < t) {
            self.moved_at = None;
        }
    }
}

/// How strong Night's bloom is in `p`'s room: none in Slate and Paper, whole in Night.
fn bloom(p: &PhasisInk) -> f32 {
    ((p.shade - 0.4) / 0.3).clamp(0.0, 1.0)
}

/// The map's y of `f` Hz (board).
fn fy(f: f32) -> f32 {
    let u = cantus_dsp::math::log10(f.max(1.0) / law::F_LO as f32) / 3.0;
    PY1 - u * (PY1 - PY0)
}

/// The frequency at the map's `y` (board).
fn f_at(y: f32) -> f32 {
    let u = (PY1 - y) / (PY1 - PY0);
    law::F_LO as f32 * cantus_dsp::math::powf(1000.0f32, u)
}

/// The response pane's x of `db` (board).
fn gx(db: f32) -> f32 {
    RX0 + (db.clamp(R_LO, R_HI) - R_LO) / (R_HI - R_LO) * (RX1 - RX0)
}

/// The glow's colour for a level (dB): black … deep amber … amber … pale, the board's ramp.
fn heat(p: &PhasisInk, g: f32) -> Color32 {
    let u = ((g - G_LO) / (G_HI - G_LO)).clamp(0.0, 1.0);
    let stops = [
        (0.0, p.heat0),
        (0.5, p.heat1),
        (0.714, p.heat2),
        (0.86, p.heat3),
        (1.0, p.heat4),
    ];
    for w in stops.windows(2) {
        let ((a, ca), (b, cb)) = (w[0], w[1]);
        if u <= b {
            return mix(ca, cb, (u - a) / (b - a));
        }
    }
    p.heat4
}

/// A frequency in the glass's words: `895 Hz`, `5.2 kHz`.
fn write_hz(buf: &mut String, f: f32) {
    if f < 1_000.0 {
        let _ = write!(buf, "{f:.0} Hz");
    } else if f < 10_000.0 {
        let _ = write!(buf, "{:.1} kHz", f / 1_000.0);
    } else {
        let _ = write!(buf, "{:.0} kHz", f / 1_000.0);
    }
}

/// The sample rate and the tempo the map is made for: the telemetry's once the unit has
/// run, the host's before.
fn rates(host: &dyn FxHost, tel: &[f32; 64], ps: &PhasisSettings) -> (f32, f32) {
    let fs = if tel[tel::SAMPLE_RATE] > 0.0 {
        tel[tel::SAMPLE_RATE]
    } else {
        host.sample_rate()
    };
    let tempo = match ps.lfo.rate {
        cantus_dsp::modfx_lfo::Rate::Beats(_) if tel[tel::TEMPO] > 0.0 => tel[tel::TEMPO],
        cantus_dsp::modfx_lfo::Rate::Beats(_) => 120.0,
        cantus_dsp::modfx_lfo::Rate::Hz(_) => 0.0,
    };
    (fs.max(8_000.0), tempo)
}

/// The stages now: the telemetry's frequency (the classic's stages, the vibe's first
/// cell), or the LFO's start before the unit has run.
fn stages_now(sw: &Sweep, ps: &PhasisSettings, tel: &[f32; 64], fs: f64) -> (Stages, Option<f32>) {
    let seen = tel[tel::BLOCKS] > 0.0 && tel[T_FC_L] > 0.0;
    if !seen {
        return (sw.left[0], None);
    }
    let fc = tel[T_FC_L];
    let st = match ps.style {
        PhasisStyle::Classic => Stages::classic(fc, ps.stages, fs),
        PhasisStyle::Vibe => Stages::vibe(Stages::vibe_light(fc), fs),
    };
    let phase = tel[tel::PHASE_L].clamp(0.0, 1.0);
    // Two cycles shown: the playhead walks the first, as the family's displays do.
    (st, Some(0.5 * phase))
}

/// Everything the face draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    ps: &PhasisSettings,
) {
    let m = Map::window_of(body, WINDOW.0, WINDOW.1);
    st.sweep.heard(tel, ui.input(|i| i.time));
    // The unit's accent, never the theme's modulation hue (round 32), at the board's scale.
    let s = modfx::body(s).scaled(m.k);
    let p = PhasisPal::pick(&PHASIS_ROOMS, &crate::kit::tokens::current());
    let (fs, tempo) = rates(&*host, tel, ps);
    let face = &mut st.sweep;
    if !face.sweep.as_ref().is_some_and(|w| w.shows(ps, fs, tempo)) {
        face.made += 1;
        face.sweep = Some(Box::new(Sweep::of(ps, fs, tempo, face.made)));
    }
    let Some(sw) = face.sweep.take() else {
        return;
    };
    let (now_st, at) = stages_now(&sw, ps, tel, f64::from(fs));
    let mut notches = [0.0f32; MAX_NOTCHES];
    let count = law::notches(&now_st, &sw.mix, &mut notches);
    face.now = Now {
        at,
        fc: now_st.hz(f64::from(fs)),
        notches,
        count,
    };
    face.hits.glass = m.r(GLASS.0, GLASS.1, GLASS.2 - GLASS.0, GLASS.3 - GLASS.1);
    st.display = Some(face.hits.glass);
    let map = Rect::from_min_max(m.p(GX0, PY0), m.p(MX1, PY1));
    with_brush(&ui.painter_at(body), |b| {
        covering(b, &m, &p);
        glass(b, &m, &p);
    });
    // The map's glow and lanes: made from the settings, kept as drawn between changes.
    with_brush(&ui.painter_at(map), |b| {
        let key = (sw.made, map, p);
        if face.baked_for != Some(key) || !b.replay(&face.baked) {
            face.baked = b.record(|b| map_data(b, &m, &p, &sw));
            face.baked_for = Some(key);
        }
    });
    let vibe = ps.style == PhasisStyle::Vibe;
    with_brush(&ui.painter_at(body), |b| {
        axes(b, &s, &m, &p, &sw, &mut face.buf);
        if !vibe {
            bounds(b, &s, &m, &p, ps, &mut face.buf);
        }
        response(b, &s, &m, &p, &sw, &now_st, &face.now, &mut face.buf);
        legend(b, &s, &m, &p, ps, &*host, &sw, &mut face.buf);
        if ps.mix == 0.0 {
            let idle = Words::new(12.0, p.glass_ink).strong();
            idle.put(
                b,
                &s,
                &m,
                ((GX0 + MX1) * 0.5, (PY0 + PY1) * 0.5),
                MX1 - GX0 - 40.0,
                Align2::CENTER_CENTER,
                Src::Key("phasis.idle"),
            );
        }
        plate(b, &s, &m, &p, ps);
    });
    if !vibe {
        bound_grips(host, ui, &s, &m, ps, face);
    }
    let face = &mut st.sweep;
    face.sweep = Some(sw);
    let hits = &mut face.hits;
    sweep_controls(host, ui, &s, &m, &p, ps, hits);
    knobs(host, ui, &s, &m, &p, ps, hits);
}

/// The powder-coated covering and the bezel round the glass; in Night, the tube's amber
/// spilling round the bezel.
fn covering(b: &mut Brush, m: &Map, p: &PhasisInk) {
    let k = m.k;
    let body = m.r(0.0, 38.0, WINDOW.0, WINDOW.1 - 62.0);
    b.rect(b.snap_rect(body), Fill::Solid(p.coat0));
    // The board's `grain` (700 flecks in 80 × 80, r ≤ 0.8, opacity 0.15–0.45, six in ten
    // in the speck's colour): the kit's speck, its relief measured against the board's.
    textures::lay(b, body, Tile::Speck, p.speck, 0.45);
    let glow = bloom(p);
    if glow > 0.0 {
        b.rrect_soft(
            m.r(8.0, 40.0, WINDOW.0 - 16.0, 332.0),
            m.s(10.0),
            Fill::Solid(with_alpha(p.amber, 0.22 * glow)),
            14.0 * k,
        );
    }
    let bezel = m.r(14.0, 46.0, WINDOW.0 - 28.0, 320.0);
    b.rrect(bezel, m.s(7.0), Fill::Solid(mix(p.deck, p.black, 0.35)));
    b.rrect_stroke(bezel, m.s(7.0), k, p.edge);
}

/// The glass: its ground and the response pane's.
fn glass(b: &mut Brush, m: &Map, p: &PhasisInk) {
    let (x0, y0, x1, y1) = GLASS;
    let r = m.r(x0, y0, x1 - x0, y1 - y0);
    b.rrect(r, m.s(5.0), Fill::Solid(p.vfd));
    b.rrect_stroke(r, m.s(5.0), m.k, p.vfd_edge);
    let pane = Rect::from_min_max(m.p(RX0, PY0), m.p(RX1, PY1));
    b.rect(pane, Fill::Solid(p.pane));
}

/// The map's data: the level's glow over two cycles (each vertex the DSP's response there),
/// the frequency grid on it, the right channel's lanes as a ghost, the left's cased in
/// near-black so the ghost breaks where they cross, lit in Night.
fn map_data(b: &mut Brush, m: &Map, p: &PhasisInk, sw: &Sweep) {
    let k = m.k;
    let xs = |i: usize| m.p(GX0 + (MX1 - GX0) * i as f32 / (COLS - 1) as f32, 0.0).x;
    let ys = |j: usize| m.p(0.0, PY1 - (PY1 - PY0) * j as f32 / (ROWS - 1) as f32).y;
    b.grid(COLS, ROWS, |i, j| {
        (pos2(xs(i), ys(j)), heat(p, sw.level[i * ROWS + j]))
    });
    for f in [
        50.0f32, 100.0, 200.0, 500.0, 1_000.0, 2_000.0, 5_000.0, 10_000.0,
    ] {
        let y = m.p(0.0, fy(f)).y;
        b.hline(
            m.p(GX0, 0.0).x,
            m.p(MX1, 0.0).x,
            y,
            0.6 * k,
            with_alpha(p.white, 0.035),
        );
    }
    let glow = bloom(p);
    let mut pts = [Pos2::ZERO; COLS];
    for (lanes, pass) in [(&sw.notch_r, 0), (&sw.notch_l, 1), (&sw.notch_l, 2)] {
        if pass == 0 && sw.key.0.spread == 0.0 {
            continue;
        }
        for j in 0..MAX_NOTCHES {
            // Runs of columns with notch `j` inside the map, each drawn as one line.
            let mut n = 0;
            let flush = |b: &mut Brush, pts: &[Pos2]| match pass {
                0 => b.polyline(pts, k, with_alpha(p.teal_r, 0.4)),
                1 => b.polyline(pts, 6.0 * k, with_alpha(p.case, 0.9)),
                _ if glow > 0.0 => b.glow_polyline(
                    pts,
                    1.9 * k,
                    p.teal,
                    with_alpha(p.teal, 0.35 * glow),
                    3.5 * k,
                ),
                _ => b.polyline(pts, 1.9 * k, p.teal),
            };
            for (i, col) in lanes.iter().enumerate() {
                let f = col[j];
                if f > law::F_LO as f32 && f < law::F_HI as f32 {
                    pts[n] = pos2(xs(i), m.p(0.0, fy(f)).y);
                    n += 1;
                } else if n > 0 {
                    if n > 1 {
                        flush(b, &pts[..n]);
                    }
                    n = 0;
                }
            }
            if n > 1 {
                flush(b, &pts[..n]);
            }
        }
    }
}

/// The glass's scales: the frequency labels in their gutter (none on a bound line: its tag
/// is there), «Hz», and the time under the map in seconds — the two cycles' real length.
fn axes(b: &mut Brush, s: &Style, m: &Map, p: &PhasisInk, sw: &Sweep, buf: &mut String) {
    let k = m.k;
    let ps = &sw.key.0;
    let bounds = [fy(ps.lo_hz), fy(ps.hi_hz)];
    let classic = ps.style == PhasisStyle::Classic;
    let lab = Words::new(11.0, p.axis).mono();
    for (f, word) in [
        (50.0f32, "50"),
        (100.0, "100"),
        (200.0, "200"),
        (500.0, "500"),
        (1_000.0, "1k"),
        (2_000.0, "2k"),
        (5_000.0, "5k"),
        (10_000.0, "10k"),
    ] {
        let y = fy(f);
        if classic && bounds.iter().any(|b| (b - y).abs() < 11.0) {
            continue;
        }
        lab.put(
            b,
            s,
            m,
            (GX0 - 7.0, y + 4.0),
            40.0,
            Align2::RIGHT_CENTER,
            Src::Str(word),
        );
    }
    Words::new(11.0, p.axis).weight(Weight::Medium).put(
        b,
        s,
        m,
        (GX0 - 7.0, PY0 - 8.0),
        40.0,
        Align2::RIGHT_CENTER,
        Src::Str("Hz"),
    );
    // Seconds: a step that gives at most seven marks.
    let secs = sw.secs as f32;
    let step = [
        0.01f32, 0.02, 0.05, 0.1, 0.2, 0.5, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0,
    ]
    .into_iter()
    .find(|st| secs / st <= 7.0)
    .unwrap_or(100.0);
    let digits = if step >= 1.0 {
        0
    } else if step >= 0.1 {
        1
    } else {
        2
    };
    let mut i = 0;
    loop {
        let t = step * i as f32;
        if t > secs + 1e-4 {
            break;
        }
        let x = GX0 + (MX1 - GX0) * t / secs;
        b.vline(
            m.p(x, 0.0).x,
            m.p(0.0, PY1).y,
            m.p(0.0, PY1 + 4.0).y,
            k,
            p.axis,
        );
        buf.clear();
        let _ = write!(buf, "{t:.digits$} s");
        let (ax, align) = if i == 0 {
            (x - 2.0, Align2::LEFT_CENTER)
        } else {
            (x, Align2::CENTER_CENTER)
        };
        // The last mark keeps off the response pane.
        if x + 20.0 < RX0 {
            lab.put(b, s, m, (ax, PY1 + 17.0), 60.0, align, Src::Str(buf));
        }
        i += 1;
    }
}

/// Where a bound's tag sits: on its line, kept apart from the other's and inside the glass.
fn tag_ys(ps: &PhasisSettings) -> (f32, f32) {
    let (mut hi, mut lo) = (fy(ps.hi_hz.max(ps.lo_hz)), fy(ps.lo_hz.min(ps.hi_hz)));
    if lo - hi < 34.0 {
        let mid = 0.5 * (lo + hi);
        hi = mid - 17.0;
        lo = mid + 17.0;
    }
    let (top, bottom) = (GLASS.1 + 18.0, GLASS.3 - 18.0);
    if hi < top {
        lo += top - hi;
        hi = top;
    }
    if lo > bottom {
        hi -= lo - bottom;
        lo = bottom;
    }
    (hi, lo)
}

/// Low and High: dashed lines through both panes, their handles in the notch gutter and
/// their tags in the column left of the frequency labels.
fn bounds(b: &mut Brush, s: &Style, m: &Map, p: &PhasisInk, ps: &PhasisSettings, buf: &mut String) {
    let k = m.k;
    let (ty_hi, ty_lo) = tag_ys(ps);
    let hi = ps.hi_hz.max(ps.lo_hz);
    let lo = ps.lo_hz.min(ps.hi_hz);
    for (f, word, ty) in [
        (hi, "face.phasis.high", ty_hi),
        (lo, "face.phasis.low", ty_lo),
    ] {
        let y = m.p(0.0, fy(f)).y;
        b.dashed(
            &[
                pos2(m.p(GLASS.0 + 62.0, 0.0).x, y),
                pos2(m.p(RX1 + 8.0, 0.0).x, y),
            ],
            1.1 * k,
            with_alpha(p.bound, 0.9),
            6.0 * k,
            4.0 * k,
        );
        let c = pos2(m.p(RX1 + 12.0, 0.0).x, y);
        b.circle(c, 4.5 * k + 1.5 * k, Fill::Solid(p.vfd));
        b.circle(c, 4.5 * k, Fill::Solid(p.bound));
        let tag = m.r(GLASS.0 + 6.0, ty - 16.0, 56.0, 32.0);
        b.rrect(tag, m.s(4.0), Fill::Solid(p.tag_bg));
        b.rrect_stroke(tag, m.s(4.0), 0.8 * k, mix(p.tag_bg, p.bound, 0.45));
        Words::new(11.0, p.tag_ink).strong().caps(11.0 * 0.08).put(
            b,
            s,
            m,
            (GLASS.0 + 34.0, ty - 3.0),
            54.0,
            Align2::CENTER_CENTER,
            Src::Key(word),
        );
        buf.clear();
        controls::write_readout(f, "Hz", buf);
        Words::new(11.0, p.tag_val).mono().put(
            b,
            s,
            m,
            (GLASS.0 + 34.0, ty + 11.0),
            54.0,
            Align2::CENTER_CENTER,
            Src::Str(buf),
        );
    }
}

/// The playhead and its rings, the response now (its curve, the notches it names), the
/// link mark and the panes' headers.
#[allow(clippy::too_many_arguments)]
fn response(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &PhasisInk,
    sw: &Sweep,
    st: &Stages,
    now: &Now,
    buf: &mut String,
) {
    let k = m.k;
    let glow = bloom(p);
    let notches = &now.notches[..now.count];
    if let Some(at) = now.at {
        let xp = GX0 + (MX1 - GX0) * at;
        let x = m.p(xp, 0.0).x;
        b.vline(
            x,
            m.p(0.0, PY0 - 4.0).y,
            m.p(0.0, PY1).y,
            1.2 * k,
            with_alpha(p.play, 0.85),
        );
        b.polygon(
            &[
                m.p(xp - 5.0, PY0 - 10.0),
                m.p(xp + 5.0, PY0 - 10.0),
                m.p(xp, PY0 - 3.0),
            ],
            p.play,
        );
        for f in notches {
            let y = fy(*f);
            if (PY0..=PY1).contains(&y) {
                let c = m.p(xp, y);
                b.circle(c, 4.2 * k + 0.9 * k, Fill::Solid(p.teal));
                b.circle(c, 4.2 * k - 0.9 * k, Fill::Solid(p.vfd));
            }
        }
    }
    // The gain grid and its words.
    let lab = Words::new(11.0, p.axis).mono();
    for (g, word) in [
        (-24.0f32, "\u{2212}24"),
        (-12.0, "\u{2212}12"),
        (0.0, "0 dB"),
    ] {
        let x = m.p(gx(g), 0.0).x;
        let a = if g == 0.0 { 0.16 } else { 0.07 };
        b.vline(
            x,
            m.p(0.0, PY0).y,
            m.p(0.0, PY1).y,
            0.7 * k,
            with_alpha(p.white, a),
        );
        lab.put(
            b,
            s,
            m,
            (gx(g), PY1 + 17.0),
            50.0,
            Align2::CENTER_CENTER,
            Src::Str(word),
        );
    }
    // The curve, 20 Hz … 20 kHz, its area from the pane's left edge lit toward the curve.
    const N: usize = 301;
    let mut pts = [Pos2::ZERO; N];
    let mut gs = [0.0f32; N];
    for (i, (q, g)) in pts.iter_mut().zip(gs.iter_mut()).enumerate() {
        let f = law::F_LO * cantus_dsp::math::powf(1000.0f64, i as f64 / (N - 1) as f64);
        *g = law::db(st, &sw.mix, f).clamp(R_LO, R_HI);
        *q = m.p(gx(*g), fy(f as f32));
    }
    let left = m.p(RX0, 0.0).x;
    let width = m.p(RX1, 0.0).x - left;
    b.grid(2, N, |i, j| {
        if i == 0 {
            (pos2(left, pts[j].y), with_alpha(p.amber, 0.05))
        } else {
            let share = ((pts[j].x - left) / width).clamp(0.0, 1.0);
            (pts[j], with_alpha(p.amber, 0.05 + 0.25 * share))
        }
    });
    if glow > 0.0 {
        b.glow_polyline(
            &pts,
            1.7 * k,
            p.amber,
            with_alpha(p.amber, 0.45 * glow),
            4.0 * k,
        );
    } else {
        b.polyline(&pts, 1.7 * k, p.amber);
    }
    // Each notch now: its mark on the pane's edge and its frequency in the gutter, the
    // highest first; a word too close to the last one drawn keeps only its mark.
    let words = Words::new(11.0, p.teal).mono();
    let mut last = f32::NEG_INFINITY;
    for f in notches.iter().rev() {
        let y = fy(*f);
        if !(PY0..=PY1).contains(&y) {
            continue;
        }
        b.polygon(
            &[
                m.p(RX1 + 2.0, y),
                m.p(RX1 - 5.0, y - 4.0),
                m.p(RX1 - 5.0, y + 4.0),
            ],
            p.teal,
        );
        if y - last >= 15.0 {
            buf.clear();
            write_hz(buf, *f);
            words.put(
                b,
                s,
                m,
                (GLASS.2 - 8.0, y + 4.0),
                52.0,
                Align2::RIGHT_CENTER,
                Src::Str(buf),
            );
            last = y;
        }
    }
    // The link: the playhead's own mark at the response's left edge.
    b.polygon(
        &[
            m.p(RX0 - 9.0, PY0 - 10.0),
            m.p(RX0 - 1.0, PY0 - 6.5),
            m.p(RX0 - 9.0, PY0 - 3.0),
        ],
        p.play,
    );
    let head = Words::new(11.5, p.glass_ink).strong().caps(1.15);
    head.put(
        b,
        s,
        m,
        (RX0, GLASS.1 + 17.0),
        200.0,
        Align2::LEFT_CENTER,
        Src::Key("face.phasis.response"),
    );
    Words::new(11.5, p.teal).strong().caps(0.92).put(
        b,
        s,
        m,
        (GLASS.2 - 8.0, GLASS.1 + 17.0),
        110.0,
        Align2::RIGHT_CENTER,
        Src::Key("face.phasis.notches"),
    );
}

/// The board's x of a screen x.
fn bx(m: &Map, x: f32) -> f32 {
    (x - m.p(0.0, 0.0).x) / m.k
}

/// The legend across the glass's top: SWEEP, the left lane, the right one (how far ahead),
/// the level's ramp, then the rate and what is shown — each item after the one before,
/// from its measured width.
#[allow(clippy::too_many_arguments)]
fn legend(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &PhasisInk,
    ps: &PhasisSettings,
    host: &dyn FxHost,
    _sw: &Sweep,
    buf: &mut String,
) {
    let k = m.k;
    let y = GLASS.1 + 17.0;
    let ly = GLASS.1 + 12.0;
    let after = |r: Rect, x: f32, gap: f32| {
        if r.is_finite() && r.width() > 0.0 {
            bx(m, r.right()) + gap
        } else {
            x + gap
        }
    };
    let head = Words::new(11.5, p.glass_ink).strong().caps(1.15);
    let r = head.put(
        b,
        s,
        m,
        (GX0, y),
        120.0,
        Align2::LEFT_CENTER,
        Src::Key("face.phasis.sweep"),
    );
    let mut x = after(r, GX0 + 50.0, 16.0);
    let words = Words::new(11.0, p.glass_ink).weight(Weight::Medium);
    let both = ps.spread == 0.0;
    b.segment(m.p(x, ly), m.p(x + 16.0, ly), 2.0 * k, p.teal, false);
    let left = if both {
        "face.phasis.both"
    } else {
        "face.phasis.left"
    };
    let r = words.put(
        b,
        s,
        m,
        (x + 21.0, y),
        160.0,
        Align2::LEFT_CENTER,
        Src::Key(left),
    );
    x = after(r, x + 50.0, 26.0);
    if !both {
        b.segment(
            m.p(x, ly),
            m.p(x + 16.0, ly),
            k,
            with_alpha(p.teal_r, 0.55),
            false,
        );
        buf.clear();
        let t = frame::tr("face.phasis.right");
        let (a, c) = t.split_once("{}").unwrap_or((t, ""));
        buf.push_str(a);
        let _ = write!(buf, "{:.0}", ps.spread * 360.0);
        buf.push_str(c);
        let r = words.put(
            b,
            s,
            m,
            (x + 21.0, y),
            220.0,
            Align2::LEFT_CENTER,
            Src::Str(buf),
        );
        x = after(r, x + 120.0, 26.0);
    }
    let ramp = m.r(x, GLASS.1 + 7.0, 40.0, 9.0);
    b.hrect(
        ramp,
        &[
            (0.0, p.legend0),
            (0.5, p.heat1),
            (0.71, p.heat2),
            (0.86, p.heat3),
            (1.0, p.heat4),
        ],
    );
    let r = words.put(
        b,
        s,
        m,
        (x + 46.0, y),
        220.0,
        Align2::LEFT_CENTER,
        Src::Key("face.phasis.level"),
    );
    x = after(r, x + 160.0, 14.0);
    b.vline(
        m.p(x, 0.0).x,
        m.p(0.0, GLASS.1 + 7.0).y,
        m.p(0.0, GLASS.1 + 18.0).y,
        k,
        with_alpha(p.white, 0.18),
    );
    x += 14.0;
    // The rate as every readout sets it (its unit in the smaller face), then the span.
    buf.clear();
    rate_words(host, ps, buf);
    let mono = Words::new(11.0, p.readout).mono();
    let r = mono.put(b, s, m, (x, y), 110.0, Align2::LEFT_CENTER, Src::Str(buf));
    x = after(r, x + 60.0, 6.0);
    buf.clear();
    buf.push_str("\u{b7} ");
    buf.push_str(frame::tr("face.phasis.shown"));
    mono.put(
        b,
        s,
        m,
        (x, y),
        (RX0 - 12.0 - x).max(40.0),
        Align2::LEFT_CENTER,
        Src::Str(buf),
    );
}

/// The rate in words: Hz, or the note value at the song's tempo.
fn rate_words(host: &dyn FxHost, ps: &PhasisSettings, buf: &mut String) {
    let spec = host.spec();
    if spec.get("sync") >= 0.5 {
        let names = &modfx::DIV_NAMES;
        let i = (spec.get("div").round().max(0.0) as usize).min(names.len() - 1);
        let tempo = host.telemetry()[tel::TEMPO];
        let tempo = if tempo > 0.0 { tempo } else { 120.0 };
        let _ = write!(
            buf,
            "{} \u{b7} {tempo:.0} {}",
            names[i],
            frame::tr("modfx.bpm")
        );
    } else if let cantus_dsp::modfx_lfo::Rate::Hz(hz) = ps.lfo.rate {
        let _ = write!(buf, "{hz:.2} Hz");
    }
}

/// The bound lines' grips: each handle and its tag drag its bound up and down the
/// frequency axis (Shift for fine), one undo step a drag; a double-click puts it back.
fn bound_grips(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    _s: &Style,
    m: &Map,
    ps: &PhasisSettings,
    face: &mut Face,
) {
    let (ty_hi, ty_lo) = tag_ys(ps);
    let swapped = ps.lo_hz > ps.hi_hz;
    let rows = [
        (if swapped { "lo" } else { "hi" }, ty_hi, 0usize),
        (if swapped { "hi" } else { "lo" }, ty_lo, 1usize),
    ];
    for (key, ty, i) in rows {
        let Some(info) = host.spec().param(key) else {
            continue;
        };
        let (min, max, def) = (info.min, info.max, info.default);
        let f = host.spec().get(key);
        let handle = Rect::from_center_size(m.p(RX1 + 12.0, fy(f)), vec2(20.0, 20.0) * m.k);
        let tag = m.r(GLASS.0 + 6.0, ty - 16.0, 56.0, 32.0);
        face.hits.bounds[i] = handle;
        let name = frame::tr(info.label_key);
        for (part_i, r) in [handle, tag].into_iter().enumerate() {
            let id = ui.id().with(("phasis-bound", key, part_i));
            let resp = ui.interact(r, id, Sense::click_and_drag());
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Slider, true, name));
            if resp.drag_started() {
                face.drag = Some(key);
            }
            if resp.dragged() && face.drag == Some(key) {
                let fine = if ui.input(|i| i.modifiers.shift) {
                    0.2
                } else {
                    1.0
                };
                let dy = resp.drag_delta().y / m.k * fine;
                let to = f_at(fy(f) + dy).clamp(min, max);
                if (to - f).abs() > f * 1e-5 {
                    host.set(key, to, Some(key));
                }
            }
            if resp.drag_stopped() && face.drag == Some(key) {
                face.drag = None;
                host.end_gesture();
            }
            if resp.double_clicked() {
                host.set(key, def, None);
            }
            if resp.hovered() || face.drag == Some(key) {
                ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                hint::set_text(
                    ui.ctx(),
                    name,
                    frame::tr("face.phasis.bound_tip"),
                    Caps::NONE,
                );
            }
        }
    }
}

/// The stomp plate: its shadow, the speckled powder coat, its lit top edge (in Night the
/// tube's light falling on it), its screws, the sections' striped names and the rules
/// between them, the printed words that do not move and the Range rule.
fn plate(b: &mut Brush, s: &Style, m: &Map, p: &PhasisInk, ps: &PhasisSettings) {
    let k = m.k;
    let (x0, y0, x1, y1) = PLATE;
    let r = m.r(x0, y0, x1 - x0, y1 - y0);
    b.rrect(
        r.translate(vec2(0.0, 2.0 * k)),
        m.s(7.0),
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    b.rrect(r, m.s(7.0), Fill::Solid(p.plate));
    // The board's plate `grain`: 900 flecks in 90 × 90, opacity 0.15–0.5.
    textures::lay_rounded(b, r, m.s(7.0), Tile::Speck, p.speck, 0.45);
    b.rrect(
        r,
        m.s(7.0),
        Fill::V(
            with_alpha(mix(p.plate, p.white, 0.04), 0.55),
            with_alpha(mix(p.plate, p.black, 0.06), 0.55),
        ),
    );
    b.rrect_stroke(r, m.s(7.0), k, p.edge);
    b.hline(
        r.left() + m.s(7.0),
        r.right() - m.s(7.0),
        r.top() + 0.8 * k,
        0.8 * k,
        with_alpha(p.white, 0.08),
    );
    let glow = bloom(p);
    if glow > 0.0 {
        b.rrect(
            m.r(x0 + 1.0, y0 + 1.0, x1 - x0 - 2.0, 70.0),
            m.s(6.0),
            Fill::V(with_alpha(p.amber, 0.10 * glow), with_alpha(p.amber, 0.0)),
        );
    }
    for (sx, sy) in [
        (x0 + 11.0, y0 + 11.0),
        (x1 - 11.0, y0 + 11.0),
        (x0 + 11.0, y1 - 11.0),
        (x1 - 11.0, y1 - 11.0),
    ] {
        part::screw(b, m.p(sx, sy), 4.2 * k, p.screw, p.white, p.black);
    }
    let title = Words::label(11.5, p.label);
    for (sx0, sx1, key) in [
        (34.0f32, 466.0f32, "face.phasis.sec_sweep"),
        (484.0, 766.0, "face.phasis.sec_notches"),
        (784.0, 902.0, "face.phasis.sec_circuit"),
        (920.0, 1206.0, "face.phasis.sec_depth"),
    ] {
        let x = sx0 + 8.0;
        let t = title.put(
            b,
            s,
            m,
            (x, 402.0),
            sx1 - sx0 - 8.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        let tw = if t.is_finite() { t.width() / k } else { 60.0 };
        b.rrect(
            m.r(x, 407.0, tw.min(34.0), 2.4),
            m.s(1.0),
            Fill::Solid(p.acc),
        );
        let rule_x = x + tw + 10.0;
        if rule_x < sx1 {
            b.hline(
                m.p(rule_x, 0.0).x,
                m.p(sx1, 0.0).x,
                m.p(0.0, 398.0).y,
                k,
                with_alpha(p.rule, 0.8),
            );
        }
    }
    for x in [475.0f32, 775.0, 911.0] {
        b.vline(
            m.p(x, 0.0).x,
            m.p(0.0, 396.0).y,
            m.p(0.0, 598.0).y,
            k,
            with_alpha(p.rule, 0.8),
        );
    }
    let lab = Words::label(11.0, p.label).caps(11.0 * 0.12);
    lab.put(
        b,
        s,
        m,
        (198.0, 426.0),
        100.0,
        Align2::LEFT_CENTER,
        Src::Key("face.phasis.clock"),
    );
    lab.put(
        b,
        s,
        m,
        (198.0, 458.0),
        100.0,
        Align2::LEFT_CENTER,
        Src::Key("modfx.p.shape"),
    );
    let note = Words::new(11.0, p.dim);
    let vibe = ps.style == PhasisStyle::Vibe;
    note.put(
        b,
        s,
        m,
        (262.0, WB + 36.0),
        150.0,
        Align2::CENTER_CENTER,
        Src::Key("face.phasis.stepped_only"),
    );
    note.put(
        b,
        s,
        m,
        (843.0, WB + 36.0),
        120.0,
        Align2::CENTER_CENTER,
        Src::Key("face.phasis.lamp_only"),
    );
    // The notches the stages make: one for every two.
    let stages = if vibe {
        cantus_dsp::phasis::vibe::STAGES
    } else {
        ps.stages
    };
    let mut buf = [0u8; 48];
    let words = notch_count(stages / 2, &mut buf);
    note.put(
        b,
        s,
        m,
        (546.0, WB + 36.0),
        120.0,
        Align2::CENTER_CENTER,
        Src::Str(words),
    );
    range_rule(b, s, m, p, ps, vibe);
}

/// «2 notches», «1 notch», in a stack buffer.
fn notch_count(n: usize, buf: &mut [u8; 48]) -> &str {
    let t = if n == 1 {
        frame::tr("face.phasis.one_notch")
    } else {
        frame::tr("face.phasis.n_notches")
    };
    let (a, c) = t.split_once("{}").unwrap_or((t, ""));
    let mut w = Cursor { buf, at: 0 };
    let _ = write!(w, "{a}{n}{c}");
    let at = w.at;
    std::str::from_utf8(&buf[..at]).unwrap_or("")
}

/// A writer into a fixed buffer (what does not fit is dropped at a character's edge).
struct Cursor<'a> {
    buf: &'a mut [u8; 48],
    at: usize,
}

impl std::fmt::Write for Cursor<'_> {
    fn write_str(&mut self, s: &str) -> std::fmt::Result {
        for c in s.chars() {
            let mut tmp = [0u8; 4];
            let e = c.encode_utf8(&mut tmp);
            if self.at + e.len() > self.buf.len() {
                return Ok(());
            }
            self.buf[self.at..self.at + e.len()].copy_from_slice(e.as_bytes());
            self.at += e.len();
        }
        Ok(())
    }
}

/// The sweep's range printed on the plate: a 20 Hz … 20 kHz log rule with the Low–High
/// span lit — the span the bound lines mark on the glass.
fn range_rule(b: &mut Brush, s: &Style, m: &Map, p: &PhasisInk, ps: &PhasisSettings, off: bool) {
    let k = m.k;
    let (x0, x1, y) = (622.0f32, 762.0f32, 438.0f32);
    let fx =
        |f: f32| x0 + cantus_dsp::math::log10(f.clamp(20.0, 20_000.0) / 20.0) / 3.0 * (x1 - x0);
    let words = Words::new(11.0, p.dim).weight(Weight::Medium);
    Words::label(11.0, p.dim).caps(1.1).put(
        b,
        s,
        m,
        (x0, y - 9.0),
        70.0,
        Align2::LEFT_CENTER,
        Src::Key("face.phasis.range"),
    );
    words.put(
        b,
        s,
        m,
        (x1, y - 9.0),
        90.0,
        Align2::RIGHT_CENTER,
        Src::Key("face.phasis.span"),
    );
    let trough = mix(p.pill, p.black, if p.light { 0.06 } else { 0.25 });
    let r = m.r(x0, y, x1 - x0, 5.0);
    b.rrect(r, m.s(2.5), Fill::Solid(trough));
    b.rrect_stroke(r, m.s(2.5), 0.6 * k, p.well_edge);
    let (lo, hi) = (ps.lo_hz.min(ps.hi_hz), ps.hi_hz.max(ps.lo_hz));
    let acc = if off {
        mix(p.plate, p.acc, 0.55)
    } else {
        p.acc
    };
    b.rrect(
        m.r(fx(lo), y, (fx(hi) - fx(lo)).max(2.0), 5.0),
        m.s(2.5),
        Fill::Solid(acc),
    );
    for f in [20.0f32, 100.0, 1_000.0, 10_000.0, 20_000.0] {
        b.vline(
            m.p(fx(f), 0.0).x,
            m.p(0.0, y + 7.0).y,
            m.p(0.0, y + 10.0).y,
            k,
            p.scale,
        );
    }
}

/// The inks of a soft rubber knob, faded toward the plate when it does nothing now.
#[derive(Copy, Clone)]
struct SoftInk {
    scale: Color32,
    arc: Color32,
    body: Color32,
    pointer: Color32,
    rim: Color32,
    plate: Color32,
    black: Color32,
    white: Color32,
    /// 1 lit … 0.55 receded.
    alpha: f32,
    bloom: f32,
}

impl SoftInk {
    fn of(p: &PhasisInk, dim: bool) -> SoftInk {
        SoftInk {
            scale: if dim {
                mix(p.scale, p.plate, 0.35)
            } else {
                p.scale
            },
            arc: if dim {
                mix(p.acc, p.plate, 0.55)
            } else {
                p.acc
            },
            body: p.body,
            pointer: if dim { p.pointer_dim } else { p.pointer },
            rim: p.rim,
            plate: p.plate,
            black: p.black,
            white: p.white,
            alpha: if dim { 0.55 } else { 1.0 },
            bloom: if dim { 0.0 } else { bloom(p) },
        }
    }

    /// `c` as the receded knob shows it: the plate through it.
    fn fade(&self, c: Color32) -> Color32 {
        if self.alpha >= 1.0 {
            c
        } else {
            mix(self.plate, c, self.alpha)
        }
    }
}

/// A soft rubber knob (`KnobShape::Soft`) as the board draws it: minor ticks, the printed
/// `marks` (value 0…1, words) in the parameter's units, the value's arc from `from` (none
/// on a stepped selector; in Night it glows), the matte body with its moulded ribs, the
/// smooth top, the lit rim that shows the knob's whole size on any plate, the pointer.
#[allow(clippy::too_many_arguments)]
fn soft(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    c: Pos2,
    r: f32,
    v: f32,
    from: Option<f32>,
    ticks: usize,
    marks: &[(f32, &str)],
    ink: &SoftInk,
) {
    let k = m.k;
    if ticks >= 2 {
        for i in 0..ticks {
            let a = part::ang(i as f32 / (ticks - 1) as f32);
            b.segment(
                part::at(c, r + 5.0 * k, a),
                part::at(c, r + 8.0 * k, a),
                k,
                ink.scale,
                false,
            );
        }
    }
    let mut word = Words::new(11.0, ink.scale).weight(Weight::Medium);
    word.face = Some((Weight::Medium, true));
    for &(mv, text) in marks {
        let a = part::ang(mv);
        b.segment(
            part::at(c, r + 5.0 * k, a),
            part::at(c, r + 10.0 * k, a),
            1.4 * k,
            ink.scale,
            false,
        );
        if !text.is_empty() {
            let reach = r / k + 13.0 + text.chars().count() as f32 * 2.6 * 11.0 / 9.5;
            let at = part::at(c, reach * k, a);
            let (x, y) = (bx(m, at.x), by(m, at.y));
            word.put(
                b,
                s,
                m,
                (x, y + 11.0 * 0.36),
                40.0,
                Align2::CENTER_CENTER,
                Src::Str(text),
            );
        }
    }
    if let Some(from) = from {
        if (v - from).abs() > 1e-3 {
            let (a0, a1) = (part::ang(v.min(from)), part::ang(v.max(from)));
            if ink.bloom > 0.0 {
                b.arc(
                    c,
                    r + 2.6 * k,
                    a0,
                    a1,
                    7.0 * k,
                    with_alpha(ink.arc, 0.16 * ink.bloom),
                    true,
                );
                b.arc(
                    c,
                    r + 2.6 * k,
                    a0,
                    a1,
                    4.6 * k,
                    with_alpha(ink.arc, 0.30 * ink.bloom),
                    true,
                );
            }
            b.arc(c, r + 2.6 * k, a0, a1, 2.6 * k, ink.arc, true);
        }
    }
    let body = ink.body;
    part::round_shadow(
        b,
        c + vec2(0.0, 1.5 * k),
        r,
        2.6 * k,
        ink.black,
        0.55 * ink.alpha,
    );
    b.circle(
        c,
        r,
        Fill::Stops(&[
            (0.0, ink.fade(mix(body, ink.white, 0.14))),
            (0.6, ink.fade(body)),
            (1.0, ink.fade(mix(body, ink.black, 0.4))),
        ]),
    );
    let ribs = ((r / k * 1.1) as usize).max(18);
    let rib = with_alpha(ink.fade(mix(body, ink.black, 0.45)), 0.85);
    for i in 0..ribs {
        let a = std::f32::consts::TAU * i as f32 / ribs as f32;
        b.segment(
            part::at(c, r * 0.80, a),
            part::at(c, r - k, a),
            (r * 0.07).max(k),
            rib,
            false,
        );
    }
    let tr = r * 0.74;
    b.circle(
        c,
        tr,
        Fill::V(
            ink.fade(mix(body, ink.white, 0.06)),
            ink.fade(mix(body, ink.black, 0.2)),
        ),
    );
    // The top's light, up and left, fading out inside it.
    let spot = c + vec2(-0.2 * tr, -0.3 * tr);
    b.radial(
        Rect::from_center_size(spot, egui::Vec2::splat(1.3 * tr)),
        spot,
        egui::Vec2::splat(0.62 * tr),
        &[
            (0.0, ink.fade(mix(body, ink.white, 0.16))),
            (1.0, with_alpha(ink.fade(body), 0.0)),
        ],
        12,
    );
    b.circle_stroke(c, tr, 0.6 * k, with_alpha(ink.white, 0.12 * ink.alpha));
    // The satin rim lit by the room: lit on an off knob too, so its size still reads.
    b.circle_stroke(c, r - 0.7 * k, 1.4 * k, ink.rim);
    let a = part::ang(v);
    b.segment(
        part::at(c, r * 0.30, a),
        part::at(c, r * 0.90, a),
        (r * 0.1).max(2.0 * k),
        ink.pointer,
        true,
    );
}

/// The board's y of a screen y.
fn by(m: &Map, y: f32) -> f32 {
    (y - m.p(0.0, 0.0).y) / m.k
}

/// Where a knob's value arc starts.
#[derive(Copy, Clone)]
enum ArcFrom {
    /// The parameter's default (Rate, Low, High, Feedback, Output).
    Default,
    /// The travel's start (the amounts: Mix, Edge, Stereo, Intensity).
    Start,
    /// A stepped selector: no arc.
    Stepped,
}

/// A knob on the plate: its parameter, its name, its place and size, its printed scale.
struct Knob {
    key: &'static str,
    label: &'static str,
    cx: f32,
    r: f32,
    hero: bool,
    ticks: usize,
    marks: &'static [(f32, &'static str)],
    from: ArcFrom,
    /// Its cell's width on the board, and its well's (the typed value's field).
    width: f32,
    value: fn(Rect, &Style) -> Rect,
    on: bool,
    why: &'static str,
}

/// A cell's well: `W` wide, at the foot of a cell `CW` wide.
fn well<const W: u32, const CW: u32>(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.width() / CW as f32;
    Rect::from_min_size(
        pos2(
            rect.center().x - W as f32 * 0.5 * kk,
            rect.bottom() - 20.0 * kk,
        ),
        vec2(W as f32, 20.0) * kk,
    )
}

const RATE_MARKS: [(f32, &str); 4] = [
    (0.0, "0.02"),
    (0.258_98, "0.1"),
    (0.629_49, "1"),
    (1.0, "10"),
];
const DIV_MARKS: [(f32, &str); 4] = [(0.0, "8/1"), (0.1875, "1/1"), (0.5, "1/4"), (1.0, "1/32")];
const FB_MARKS: [(f32, &str); 3] = [(0.0, "\u{2212}95"), (0.5, ""), (1.0, "+95")];
const STAGE_MARKS: [(f32, &str); 11] = [
    (0.0, "2"),
    (0.1, ""),
    (0.2, "4"),
    (0.3, ""),
    (0.4, "6"),
    (0.5, ""),
    (0.6, "8"),
    (0.7, ""),
    (0.8, "10"),
    (0.9, ""),
    (1.0, "12"),
];

/// The plate's knobs, each with every gesture of the kit's cell.
#[allow(clippy::too_many_arguments)]
fn knobs(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PhasisInk,
    ps: &PhasisSettings,
    hits: &mut Hits,
) {
    let synced = modfx::synced(host);
    let classic = ps.style == PhasisStyle::Classic;
    let (rate_key, rate_label, rate_marks): (_, _, &'static [(f32, &str)]) = if synced {
        ("div", "modfx.p.div", &DIV_MARKS)
    } else {
        ("rate", "modfx.p.rate", &RATE_MARKS)
    };
    let edge_on = ps.lfo.shape.has_edge();
    let list = [
        Knob {
            key: rate_key,
            label: rate_label,
            cx: 106.0,
            r: 42.0,
            hero: true,
            ticks: 13,
            marks: rate_marks,
            from: ArcFrom::Default,
            width: 150.0,
            value: well::<72, 150>,
            on: true,
            why: "",
        },
        Knob {
            key: "edge",
            label: "modfx.p.edge",
            cx: 262.0,
            r: 20.0,
            hero: false,
            ticks: 11,
            marks: &[],
            from: ArcFrom::Start,
            width: 64.0,
            value: well::<56, 64>,
            on: edge_on,
            why: "modfx.greyed.edge",
        },
        Knob {
            key: "spread",
            label: "modfx.p.spread.short",
            cx: 392.0,
            r: 20.0,
            hero: false,
            ticks: 11,
            marks: &[],
            from: ArcFrom::Start,
            width: 64.0,
            value: well::<56, 64>,
            on: true,
            why: "",
        },
        Knob {
            key: "stages",
            label: "fx.phasis.stages",
            cx: 546.0,
            r: 32.0,
            hero: false,
            ticks: 0,
            marks: &STAGE_MARKS,
            from: ArcFrom::Stepped,
            width: 112.0,
            value: well::<46, 112>,
            on: classic,
            why: "face.phasis.greyed_vibe",
        },
        Knob {
            key: "lo",
            label: "fx.phasis.lo",
            cx: 654.0,
            r: 22.0,
            hero: false,
            ticks: 11,
            marks: &[],
            from: ArcFrom::Default,
            width: 66.0,
            value: well::<58, 66>,
            on: classic,
            why: "face.phasis.greyed_vibe",
        },
        Knob {
            key: "hi",
            label: "fx.phasis.hi",
            cx: 730.0,
            r: 22.0,
            hero: false,
            ticks: 11,
            marks: &[],
            from: ArcFrom::Default,
            width: 66.0,
            value: well::<58, 66>,
            on: classic,
            why: "face.phasis.greyed_vibe",
        },
        Knob {
            key: "intensity",
            label: "fx.phasis.intensity",
            cx: 843.0,
            r: 20.0,
            hero: false,
            ticks: 11,
            marks: &[],
            from: ArcFrom::Start,
            width: 100.0,
            value: well::<56, 100>,
            on: !classic,
            why: "face.phasis.greyed_classic",
        },
        Knob {
            key: "fb",
            label: "fx.phasis.fb",
            cx: 992.0,
            r: 42.0,
            hero: true,
            ticks: 13,
            marks: &FB_MARKS,
            from: ArcFrom::Default,
            width: 140.0,
            value: well::<72, 140>,
            on: classic,
            why: "face.phasis.greyed_vibe",
        },
        Knob {
            key: "mix",
            label: "fx.phasis.mix",
            cx: 1100.0,
            r: 28.0,
            hero: false,
            ticks: 11,
            marks: &[],
            from: ArcFrom::Start,
            width: 72.0,
            value: well::<56, 72>,
            on: true,
            why: "",
        },
        Knob {
            key: "out",
            label: "fx.phasis.out",
            cx: 1176.0,
            r: 20.0,
            hero: false,
            ticks: 11,
            marks: &[],
            from: ArcFrom::Default,
            width: 62.0,
            value: well::<58, 62>,
            on: true,
            why: "",
        },
    ];
    for kn in &list {
        let cy = WB - 16.0 - kn.r;
        let label_y = cy - kn.r - if kn.marks.is_empty() { 18.0 } else { 26.0 };
        let top = label_y - 14.0;
        let r = m.r(kn.cx - kn.width * 0.5, top, kn.width, WB + 20.0 - top);
        match kn.key {
            "rate" | "div" => hits.rate = r,
            "edge" => hits.edge = r,
            "spread" => hits.spread = r,
            "stages" => hits.stages = r,
            "lo" => hits.lo = r,
            "hi" => hits.hi = r,
            "intensity" => hits.intensity = r,
            "fb" => hits.fb = r,
            "mix" => hits.mix = r,
            _ => hits.out = r,
        }
        let pill: controls::Pill<'_> = match kn.key {
            "rate" => &modfx::hz_pill,
            "div" => &modfx::div_pill,
            "edge" | "mix" | "intensity" => &modfx::pct_pill,
            "spread" => &modfx::deg_pill,
            "stages" => &super::stages_pill,
            "fb" => &super::fb_pill,
            "out" => &modfx::db_pill,
            _ => &hz_readout,
        };
        let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
            cell(b, rect, s, st, l, p, m, kn, cy, label_y);
        };
        let why = if kn.why.is_empty() {
            "modfx.greyed.mode"
        } else {
            kn.why
        };
        modfx::region_why(ui, r, kn.on, kn.label, why, |ui| {
            bd::knob(ui, s, host, kn.key, pill, r, kn.value, &paint);
        });
    }
}

/// A frequency as its well shows it: `100 Hz`, `3.5 kHz`.
fn hz_readout(v: f32, b: &mut String) {
    controls::write_readout(v, "Hz", b);
}

/// A knob's cell as the board draws it: its name, the soft knob, its readout in a well.
#[allow(clippy::too_many_arguments)]
fn cell(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    p: &PhasisInk,
    m: &Map,
    kn: &Knob,
    cy: f32,
    label_y: f32,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let k = m.k;
    let dim = st.disabled;
    let size = if kn.hero { 11.5 } else { 11.0 };
    Words::label(size, if dim { p.dim } else { p.label })
        .caps(size * 0.12)
        .put(
            b,
            s,
            m,
            (kn.cx, label_y),
            kn.width + 40.0,
            Align2::CENTER_CENTER,
            Src::Key(kn.label),
        );
    let c = m.p(kn.cx, cy);
    let r = kn.r * k;
    let from = match kn.from {
        ArcFrom::Default => Some(kl.default),
        ArcFrom::Start => Some(0.0),
        ArcFrom::Stepped => None,
    };
    let ink = SoftInk::of(p, dim);
    soft(b, s, m, c, r, kl.value, from, kn.ticks, kn.marks, &ink);
    if (st.hovered || st.active) && !dim {
        b.circle_stroke(c, r + 0.5 * k, k, with_alpha(p.acc, 0.55));
    }
    let wr = (kn.value)(rect, s);
    part::well(b, wr, 3.0 * k, p.well, p.well_edge, p.white, k);
    let ink = Readout {
        value: if dim { p.dim } else { p.ink },
        unit: p.dim,
        size: 12.0,
        unit_size: 11.0,
    };
    bd::readout(b, s, m, wr, wr.center().x + 6.0 * k, l.value, &ink);
    bd::marks(b, c, r + 13.0 * k, s, st, l);
}

/// A pill's lit half (`SwitchShape::Pill`): the accent's ramp, in Night a glow round it.
fn lit(b: &mut Brush, r: Rect, radius: f32, p: &PhasisInk, k: f32) {
    let glow = bloom(p);
    if glow > 0.0 {
        b.rrect_soft(
            r,
            radius,
            Fill::Solid(with_alpha(p.acc, 0.45 * glow)),
            6.0 * k,
        );
    }
    b.rrect(r, radius, Fill::V(mix(p.acc, p.white, 0.14), p.acc));
}

/// The trough a pill or a key sits in.
fn trough(p: &PhasisInk) -> Color32 {
    mix(p.pill, p.black, if p.light { 0.06 } else { 0.25 })
}

/// One key of a stepped parameter: a click sets `key` to `value` (one undo step), the right
/// button learns it, the hint says what it does. Returns its response's state.
#[allow(clippy::too_many_arguments)]
fn key_of(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    r: Rect,
    id: (&'static str, usize),
    key: &'static str,
    value: f32,
    word: &str,
    tip: &str,
) -> State {
    let on = (host.spec().get(key) - value).abs() < 0.5;
    let resp = ui.interact(r, ui.id().with(id), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word));
    let st = State::of(&resp, false).lit(on);
    let name = host
        .spec()
        .kind
        .param(key)
        .map_or("", |q| frame::tr(q.label_key));
    let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
    if resp.clicked() && !on && !learnt {
        host.set(key, value, None);
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), word, tip, Caps::NONE);
    }
    st
}

/// The clock on its pill (Free, Sync), the six shapes as keys, and the circuit on its
/// vertical switch (Classic over Lamp vibe).
#[allow(clippy::too_many_arguments)]
fn sweep_controls(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &PhasisInk,
    ps: &PhasisSettings,
    hits: &mut Hits,
) {
    let k = m.k;
    let synced = modfx::synced(host);
    // The clock.
    let pill = m.r(300.0, 411.0, 162.0, 22.0);
    with_brush(ui.painter(), |b| {
        b.rrect(pill, m.s(11.0), Fill::Solid(trough(p)));
        b.rrect_stroke(pill, m.s(11.0), 0.8 * k, p.well_edge);
    });
    for i in 0..2 {
        let half = m.r(300.0 + 81.0 * i as f32, 411.0, 81.0, 22.0);
        hits.clock[i] = half;
        let (word, tip) = if i == 0 {
            ("face.phasis.free", "face.phasis.free_tip")
        } else {
            ("face.phasis.sync", "face.phasis.sync_tip")
        };
        let st = key_of(
            host,
            ui,
            s,
            half,
            ("phasis-clock", i),
            "sync",
            i as f32,
            frame::tr(word),
            frame::tr(tip),
        );
        let on = (i == 1) == synced;
        with_brush(ui.painter(), |b| {
            if on {
                lit(b, half.shrink(2.0 * k), m.s(9.0), p, k);
            }
            let ink = if on {
                p.on_ink
            } else if st.hovered {
                p.ink
            } else {
                p.label
            };
            Words::new(11.0, ink).strong().put_in(
                b,
                s,
                m.tk,
                half,
                egui::Align::Center,
                Src::Key(word),
            );
            if st.focused {
                crate::kit::focus_ring(b, half, m.s(9.0), s);
            }
        });
    }
    // The shapes.
    let now = host.spec().get("shape").round().max(0.0) as usize;
    for (i, shape) in Shape::ALL.into_iter().enumerate() {
        let x = 300.0 + i as f32 * 27.6;
        let r = m.r(x, 443.0, 24.5, 22.0);
        hits.shapes[i] = r;
        let st = key_of(
            host,
            ui,
            s,
            r,
            ("phasis-shape", i),
            "shape",
            i as f32,
            frame::tr(modfx::SHAPE_KEYS[i]),
            frame::tr("modfx.shape_tip"),
        );
        let on = i == now;
        with_brush(ui.painter(), |b| {
            if on {
                b.rrect(r, m.s(4.0), Fill::V(mix(p.acc, p.white, 0.12), p.acc));
            } else {
                b.rrect(r, m.s(4.0), Fill::Solid(trough(p)));
            }
            let edge = if st.hovered && !on {
                p.label
            } else {
                p.well_edge
            };
            b.rrect_stroke(r, m.s(4.0), 0.8 * k, edge);
            let a = 22.0 * 0.28;
            let glyph = m.r(x + 6.0, 443.0 + 11.0 - a, 12.5, 2.0 * a);
            let ink = if on { p.on_ink } else { p.label };
            modfx::shape_glyph(b, glyph, shape, ink, k * 1.6 / 1.4);
            if st.focused {
                crate::kit::focus_ring(b, r, m.s(4.0), s);
            }
        });
    }
    // The circuit.
    let sw = m.r(789.0, 414.0, 108.0, 48.0);
    with_brush(ui.painter(), |b| {
        b.rrect(sw, m.s(11.0), Fill::Solid(trough(p)));
        b.rrect_stroke(sw, m.s(11.0), 0.8 * k, p.well_edge);
    });
    let vibe = ps.style == PhasisStyle::Vibe;
    for i in 0..2 {
        let half = m.r(789.0, 414.0 + 24.0 * i as f32, 108.0, 24.0);
        hits.style[i] = half;
        let (word, tip) = if i == 0 {
            ("fx.phasis.style.0", "face.phasis.classic_tip")
        } else {
            ("fx.phasis.style.1", "face.phasis.vibe_tip")
        };
        let st = key_of(
            host,
            ui,
            s,
            half,
            ("phasis-style", i),
            "style",
            i as f32,
            frame::tr(word),
            frame::tr(tip),
        );
        let on = (i == 1) == vibe;
        with_brush(ui.painter(), |b| {
            if on {
                lit(b, half.shrink(2.0 * k), m.s(9.0), p, k);
            }
            let ink = if on {
                p.on_ink
            } else if st.hovered {
                p.ink
            } else {
                p.label
            };
            Words::new(11.0, ink).strong().put_in(
                b,
                s,
                m.tk,
                half,
                egui::Align::Center,
                Src::Key(word),
            );
            if st.focused {
                crate::kit::focus_ring(b, half, m.s(9.0), s);
            }
        });
    }
}
