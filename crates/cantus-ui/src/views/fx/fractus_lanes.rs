//! Fractus as **the lanes** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces4/fractus-A.png`, «Pistas», with `-A-filter.png` and `-A-es.png`): the
//! lanes are the unit and its index. On today's scope glass — a metal bezel with a screw in
//! each corner, its title and the grid in words on its strip, the dark teal glass, a faint
//! graticule, the diagonal sheen — the ten lanes in the DSP's order: each block as tall as
//! its amount, its start notched, its amount and chance written when not whole (a dashed
//! edge when not certain); the lane sounding now lit, the playhead's column lit and only the
//! step playing bright; under the pads an LED per step and the seven-segment counter; at each
//! row's end the lane's main setting in a well, so each lane says what it does. **A lane's
//! name opens its module** (the owner's pick, 2026-12-21): the deck's second row is the
//! picked lane's module beside the picked block (Amount, Chance) and the events; the first
//! row is the whole (Grid, Playing, Output with Mix the hero). The cloud keeps its column
//! (`fractus_cloud.rs`).
//!
//! The lanes are painted as before (`fractus_paint.rs`: press and drag a block as tall as
//! the pointer, Shift for chance, right-click to erase), each stroke one undo step; a press
//! also picks the lane and the block under it. Everything drawn is the unit's: the blocks
//! from the project, the playhead, the lanes sounding and the grains from its telemetry.
//! When the telemetry holds, the face asks for no frame (ADR 0106).

use super::super::board::{self as bd, Map};
use super::super::host::FxHost;
use super::super::{frame, modfx};
use super::display::{note_name, steps_of, Laid, Reading, NAMES};
use super::parts::{self, caps, mono, mono_bold, sans, value};
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{FractusInk, FractusPal, FRACTUS_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_core::fx::fractus::{Block, Pattern, LANES};
use cantus_core::EffectSpec;
use egui::{Align2, Color32, Rect, Sense};
use std::fmt::Write as _;

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1340.0, 720.0);
/// The lanes' bezel and its title strip (board).
pub(super) const LANES_AT: (f32, f32, f32, f32) = (16.0, 46.0, 892.0, 402.0);
pub(super) const LANES_TOP: f32 = 26.0;
/// The names' column, the steps, the row ends' wells.
const NX0: f32 = 34.0;
const NX1: f32 = 198.0;
const SX0: f32 = 204.0;
const SX1: f32 = 830.0;
const CX0: f32 = 838.0;
const CX1: f32 = 892.0;
/// The rows.
const RY0: f32 = 92.0;
const RH: f32 = 32.6;
/// The steps' LEDs under the pads.
const LEDY: f32 = RY0 + 10.0 * RH + 8.0;
/// How long the lanes may wait for new telemetry before the face rests.
const STALE_S: f64 = 0.25;

/// Each lane's main setting, read at its row's end.
pub const MAIN: [&str; LANES] = [
    "rsize", "vslice", "tkind", "sslice", "psemi", "kbits", "fkind", "grate", "wtime", "clevel",
];

/// The keys drawn whichever lane is open: the whole's row, the events, the cloud's column.
const ALWAYS: [&str; 22] = [
    "step", "bars", "swing", "trig", "quant", "key", "mix", "out", "xfade", "seed", "clevel",
    "cpos", "cspray", "csize", "cdens", "cpitch", "crand", "cscale", "cspread", "crev", "cwin",
    "cfreeze",
];

/// Whether the face draws a control of `key` with lane `lane`'s module open: the whole, the
/// events, the cloud and every row's main setting always; a module's own with its lane open.
pub fn shown(lane: usize, key: &str) -> bool {
    use super::deck::Item;
    ALWAYS.contains(&key)
        || MAIN.contains(&key)
        || super::deck::MODULES.get(lane).is_some_and(|items| {
            items.iter().any(|it| match *it {
                Item::K(k, _) | Item::S(k, _, _) | Item::V(k, _, _) => k == key,
            })
        })
}

/// Where each control was drawn last frame (tests point at them).
#[derive(Clone, Debug)]
pub struct Hits {
    /// Each knob drawn: its key and its cell.
    pub knobs: Vec<(&'static str, Rect)>,
    /// Each lamp key: its parameter, the value it sets, its rect.
    pub keys: Vec<(&'static str, usize, Rect)>,
    /// The lanes' names (a click opens the lane's module).
    pub names: [Rect; LANES],
    /// The row ends' wells (each lane's main setting).
    pub wells: [Rect; LANES],
    /// The picked block's Amount and Chance.
    pub amount: Rect,
    pub chance: Rect,
    /// The cloud's Freeze key.
    pub freeze: Rect,
    /// The lanes' glass, the cloud's.
    pub lanes: Rect,
    pub cloud: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            knobs: Vec::new(),
            keys: Vec::new(),
            names: [n; LANES],
            wells: [n; LANES],
            amount: n,
            chance: n,
            freeze: n,
            lanes: n,
            cloud: n,
        }
    }
}

impl Hits {
    /// The cell of `key`'s knob, if one was drawn.
    pub fn knob(&self, key: &str) -> Option<Rect> {
        self.knobs.iter().find(|(k, _)| *k == key).map(|(_, r)| *r)
    }

    /// The lamp key setting `key` to `value`, if drawn.
    pub fn key(&self, key: &str, value: usize) -> Option<Rect> {
        self.keys
            .iter()
            .find(|(k, v, _)| *k == key && *v == value)
            .map(|(_, _, r)| *r)
    }

    /// Whether a control of `key` was drawn (a knob, a key, a lane's well).
    pub fn has(&self, key: &str) -> bool {
        self.knob(key).is_some()
            || self.keys.iter().any(|(k, _, _)| *k == key)
            || MAIN
                .iter()
                .zip(self.wells.iter())
                .any(|(k, r)| *k == key && r.is_positive())
            || (key == "cfreeze" && self.freeze.is_positive())
    }
}

/// What the face remembers between frames.
#[derive(Debug, Default)]
pub struct Face {
    /// The lane whose module the deck shows (0 the repeat … 9 the cloud).
    pub lane: usize,
    /// The step that picked a block on it: the block holding it is the picked one (none: the
    /// lane's first).
    pub at: Option<u16>,
    pub hits: Hits,
    /// What the unit's telemetry said, as the face shows it: this frame's while the unit
    /// sounds or the song plays, else the last it heard (tests read it).
    pub now: Reading,
    /// The song played when it was heard (the steps run only then).
    pub playing: bool,
    /// The telemetry's reading last frame, and when it last moved.
    heard: Option<[u32; 6]>,
    moved_at: Option<f64>,
    /// The picked block's knob being turned: its gesture (one undo step).
    pub(super) gesture: Option<u64>,
}

impl Face {
    /// The lanes or the cloud move: frames wanted.
    pub fn live(&self) -> bool {
        self.moved_at.is_some() || self.gesture.is_some()
    }

    /// Note this frame's telemetry at `now` (seconds). The face holds what it last heard
    /// while the unit is still — the song stopped (the steps rest) and nothing sounding —
    /// so the grains of a silent cloud do not wander over the glass (ADR 0106).
    fn hear(&mut self, tel: &[f32; 64], now: f64) {
        use cantus_dsp::modfx_clock::tel as clock;
        let r = Reading::of(tel);
        let playing = tel[clock::PLAYING] >= 0.5;
        let audible = tel[clock::IN_PEAK].max(tel[clock::OUT_PEAK]) > -100.0;
        if !r.seen {
            // No report (another editor analysed, the unit bypassed): nothing on the glass.
            self.now = r;
            self.playing = false;
            self.heard = None;
            self.moved_at = None;
            return;
        }
        if playing || audible || r.notes != 0 || r.frozen {
            let first = r.shown().first().map_or(0, |g| g.0.to_bits());
            let key = [
                r.phase.to_bits(),
                r.active,
                r.notes,
                r.grains.to_bits(),
                first,
                u32::from(r.frozen) | u32::from(playing) << 1,
            ];
            if self.heard.is_some_and(|h| h != key) {
                self.moved_at = Some(now);
            }
            self.heard = Some(key);
            self.now = r;
            self.playing = playing;
        }
        if self.moved_at.is_some_and(|t| now - t > STALE_S || now < t) {
            self.moved_at = None;
        }
    }

    /// The picked block on the picked lane: the one holding the step that picked it, else
    /// the lane's first.
    pub fn picked(&self, pattern: Option<&Pattern>) -> Option<Block> {
        let blocks = pattern?.lane(self.lane);
        self.at
            .and_then(|at| {
                blocks
                    .iter()
                    .find(|b| b.at <= at && usize::from(at) < b.end())
                    .copied()
            })
            .or_else(|| blocks.first().copied())
    }
}

/// The lanes' palette for this theme.
pub(super) fn ink() -> FractusInk {
    FractusPal::pick(&FRACTUS_ROOMS, &crate::kit::tokens::current())
}

/// How strong Night's bloom is: none in Slate and Paper, whole in Night.
pub(super) fn bloom(p: &FractusInk) -> f32 {
    (p.glow / 2.6).clamp(0.0, 1.0)
}

/// Step `i`'s left edge (board) for a cycle of `steps`.
fn step_x(i: usize, steps: usize) -> f32 {
    SX0 + (SX1 - SX0) * i as f32 / steps.max(1) as f32
}

/// Everything the face draws and reaches, in `body`.
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
) {
    let m = Map::window_of(body, WINDOW.0, WINDOW.1);
    let s = modfx::body(s).scaled(m.k);
    let p = ink();
    let time = ui.input(|i| i.time);
    st.face.hear(tel, time);
    let now = st.face.now;
    let playing = st.face.playing;
    st.face.hits.knobs.clear();
    st.face.hits.keys.clear();
    let spec = host.spec().clone();
    let picked = st.face.picked(spec.fractus.as_deref());
    let mut laid = None;
    with_brush(&ui.painter_at(body), |b| {
        b.rect(
            b.snap_rect(m.r(0.0, 38.0, WINDOW.0, WINDOW.1 - 62.0)),
            Fill::V(p.deck0, p.deck1),
        );
        let glass = parts::bezel(b, &m, &p, LANES_AT, LANES_TOP);
        bezel_words(b, &s, &m, &p, &spec);
        laid = Some(lanes(
            b,
            &s,
            &m,
            &p,
            (&now, playing),
            &spec,
            st.face.lane,
            picked,
        ));
        st.face.hits.lanes = m.r(glass.0, glass.1, glass.2, glass.3);
    });
    // The pointer on the lanes: a press picks the lane and the block under it, then paints.
    if let Some(laid) = laid {
        grid_ui(host, st, ui, &laid);
        st.stroke.laid = Some(laid);
        names_ui(ui, &laid, &mut st.face);
    }
    wells_ui(ui, &s, &m, &p, host, &mut st.face.hits);
    with_brush(ui.painter(), |b| {
        let (x, y, w, h) = LANES_AT;
        parts::sheen(
            b,
            &m,
            &p,
            (
                x + parts::BZ,
                y + LANES_TOP,
                w - 2.0 * parts::BZ,
                h - LANES_TOP - parts::BZ,
            ),
        );
    });
    super::cloud::show(host, st, ui, &s, &m, &p, &now);
    super::deck::show(host, &mut st.face, ui, &s, &m, &p, picked);
}

/// The bezel's strip: the lanes' title at its left, the grid in words at its right.
fn bezel_words(b: &mut Brush, s: &Style, m: &Map, p: &FractusInk, spec: &EffectSpec) {
    let (x, y, w, _) = LANES_AT;
    let base = y + LANES_TOP * 0.5 + 4.0;
    caps(11.0, p.bz_ink, 0.06).put(
        b,
        s,
        m,
        (x + 22.0, base),
        w * 0.6,
        Align2::LEFT_CENTER,
        Src::Key("fractus.d.lanes"),
    );
    const STEPS: [&str; 7] = [
        "fx.fractus.step.0",
        "fx.fractus.step.1",
        "fx.fractus.step.2",
        "fx.fractus.step.3",
        "fx.fractus.step.4",
        "fx.fractus.step.5",
        "fx.fractus.step.6",
    ];
    let step = frame::tr(STEPS[spec.get("step").round().clamp(0.0, 6.0) as usize]);
    let mut words = String::new();
    let _ = write!(
        words,
        "{} {step} \u{b7} {} {:.0} \u{b7} {} {:.0} %",
        frame::tr("fx.fractus.step"),
        frame::tr("fx.fractus.bars"),
        spec.get("bars"),
        frame::tr("fx.fractus.swing"),
        100.0 * spec.get("swing"),
    );
    sans(11.0, p.bz_ink, Weight::SemiBold).put(
        b,
        s,
        m,
        (x + w - 22.0, base),
        w * 0.4,
        Align2::RIGHT_CENTER,
        Src::Str(&words),
    );
}

/// The lanes on the glass: the picked lane's bar, the lane sounding lit, the names and their
/// keys, the pads, the blocks as tall as their amounts, their words, the playhead, the LEDs
/// and the counter. Where they went, for the pointer.
#[allow(clippy::too_many_arguments)]
fn lanes(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &FractusInk,
    (now, running): (&Reading, bool),
    spec: &EffectSpec,
    picked_lane: usize,
    picked: Option<Block>,
) -> Laid {
    let k = m.k;
    let steps = steps_of(spec);
    let bars = spec.get("bars").round().clamp(1.0, 4.0) as usize;
    let per_beat = (steps / (4 * bars)).max(1);
    let sw = (SX1 - SX0) / steps as f32;
    let cells = sw >= 7.0;
    let playing = running && now.seen && now.steps == steps;
    let glow = bloom(p);
    // The beats numbered over the pads, the one playing bright.
    if per_beat as f32 * sw >= 14.0 {
        for beat in 0..(steps / per_beat).max(1) {
            let lit = playing && now.step / per_beat == beat;
            let mut t = String::new();
            let _ = write!(t, "{}", beat + 1);
            mono_bold(12.0, if lit { p.sc_ink } else { p.sc_dim }).put(
                b,
                s,
                m,
                (step_x(beat * per_beat, steps) + 3.0, RY0 - 7.0),
                30.0,
                Align2::LEFT_CENTER,
                Src::Str(&t),
            );
        }
    }
    let pattern: Pattern = spec.fractus.as_deref().cloned().unwrap_or_default();
    let first = spec.get("key").round() as i32;
    let mut names = [Rect::NOTHING; LANES];
    for (lane, key) in NAMES.iter().enumerate() {
        let y = RY0 + lane as f32 * RH;
        let live = playing && now.active & (1 << lane) != 0;
        let (col, hi) = lane_ink(p, lane);
        if lane == picked_lane {
            b.rrect(
                m.r(LANES_AT.0 + 10.0, y + 1.0, LANES_AT.2 - 20.0, RH - 2.0),
                3.0 * k,
                Fill::Solid(with_alpha(p.white, 0.05)),
            );
            b.rrect(
                m.r(LANES_AT.0 + 12.0, y + 4.0, 3.0, RH - 8.0),
                1.5 * k,
                Fill::Solid(with_alpha(p.sc_ink, 0.85)),
            );
        }
        if live {
            b.rrect(
                m.r(NX0 - 8.0, y + 2.0, NX1 - NX0 + 8.0, RH - 4.0),
                3.0 * k,
                Fill::Solid(with_alpha(col, 0.12)),
            );
        }
        names[lane] = m.r(NX0 - 8.0, y + 2.0, NX1 - NX0 + 8.0, RH - 4.0);
        caps(11.5, if live { hi } else { p.sc_ink }, 0.06).put(
            b,
            s,
            m,
            (NX0, y + RH * 0.5 + 4.0),
            NX1 - NX0 - 34.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        let (n, o) = note_name(first + lane as i32);
        let noted = now.notes & (1 << lane) != 0;
        let mut t = String::new();
        let _ = write!(t, "{n}{o}");
        mono(11.0, if noted { hi } else { p.sc_dim }).put(
            b,
            s,
            m,
            (NX1 - 4.0, y + RH * 0.5 + 4.0),
            32.0,
            Align2::RIGHT_CENTER,
            Src::Str(&t),
        );
        // The pads, a beat's in a lighter ground.
        if cells {
            for i in 0..steps {
                let x0 = step_x(i, steps) + 1.5;
                let x1 = step_x(i + 1, steps) - 1.5;
                let r = m.r(x0, y + 2.0, x1 - x0, RH - 4.0);
                let ground = if (i / per_beat).is_multiple_of(2) {
                    p.cell
                } else {
                    p.beat
                };
                b.rrect(r, 3.0 * k, Fill::Solid(ground));
                b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.cell_edge);
            }
        } else {
            for beat in 0..(steps / per_beat).max(1) {
                let x0 = step_x(beat * per_beat, steps) + 1.0;
                let x1 = step_x((beat + 1) * per_beat, steps) - 1.0;
                let ground = if beat.is_multiple_of(2) {
                    p.cell
                } else {
                    p.beat
                };
                let r = m.r(x0, y + 2.0, x1 - x0, RH - 4.0);
                b.rrect(r, 2.0 * k, Fill::Solid(ground));
                b.rrect_stroke(r, 2.0 * k, 0.8 * k, p.cell_edge);
            }
        }
    }
    // The playhead's column, lit through every lane.
    if playing && now.step < steps {
        let (x0, x1) = (step_x(now.step, steps), step_x(now.step + 1, steps));
        let r = m.r(x0 + 0.5, RY0, (x1 - x0 - 1.0).max(1.0), 10.0 * RH);
        b.rrect(r, 3.0 * k, Fill::Solid(with_alpha(p.pink, 0.07)));
        b.rrect_stroke(r, 3.0 * k, k, with_alpha(p.pink, 0.3));
    }
    let gap = if cells { 1.5 } else { 0.5 };
    let top_of = |y: f32, amount: f32| y + 2.0 + (RH - 4.0) * (1.0 - amount.clamp(0.05, 1.0));
    // Night: the lit blocks bloom on the scope.
    if glow > 0.0 {
        for lane in 0..LANES {
            let y = RY0 + lane as f32 * RH;
            let (col, _) = lane_ink(p, lane);
            for bl in pattern.lane(lane) {
                let (from, to) = (usize::from(bl.at), bl.end().min(steps));
                if from >= steps {
                    continue;
                }
                let x0 = step_x(from, steps) + gap;
                let x1 = step_x(to, steps) - gap;
                let top = top_of(y, bl.amount);
                b.rrect_soft(
                    m.r(x0, top, x1 - x0, y + RH - 2.0 - top).expand(1.5 * k),
                    3.0 * k,
                    Fill::Solid(with_alpha(col, 0.45 * glow)),
                    2.6 * 2.0 * k * glow,
                );
            }
        }
    }
    for lane in 0..LANES {
        let y = RY0 + lane as f32 * RH;
        let (col, hi) = lane_ink(p, lane);
        let live = playing && now.active & (1 << lane) != 0;
        for bl in pattern.lane(lane) {
            let (from, to) = (usize::from(bl.at), bl.end().min(steps));
            if from >= steps {
                continue;
            }
            let x0 = step_x(from, steps) + gap;
            let x1 = step_x(to, steps) - gap;
            let top = top_of(y, bl.amount);
            let foot = y + RH - 2.0;
            b.rrect(
                m.r(x0, top, x1 - x0, foot - top),
                3.0 * k,
                Fill::V(col, mix(col, p.black, 0.25)),
            );
            // The step playing now, alone, lit.
            if live && (from..to).contains(&now.step) {
                let nx0 = step_x(now.step, steps) + gap;
                let nx1 = step_x(now.step + 1, steps) - gap;
                let lit = if lane == 9 { p.lit_green } else { p.lit_pink };
                b.rrect(
                    m.r(nx0, top, nx1 - nx0, foot - top),
                    3.0 * k,
                    Fill::V(lit, hi),
                );
            }
            // The steps inside a block joined: one block, not cells.
            if cells {
                for i in from + 1..to {
                    let x = m.p(step_x(i, steps), 0.0).x;
                    b.vline(
                        x,
                        m.p(0.0, top + 3.0).y,
                        m.p(0.0, y + RH - 5.0).y,
                        k,
                        with_alpha(p.black, 0.25),
                    );
                }
            }
            // Its start notched; a chance under one a dashed edge under it.
            b.vline(
                m.p(x0 + 0.8, 0.0).x,
                m.p(0.0, top).y,
                m.p(0.0, foot).y,
                1.6 * k,
                with_alpha(p.white, 0.85),
            );
            if bl.prob < 1.0 {
                b.dashed(
                    &[m.p(x0, y + RH - 0.5), m.p(x1, y + RH - 0.5)],
                    1.2 * k,
                    hi,
                    3.0 * k,
                    2.0 * k,
                );
            }
            if lane == picked_lane && picked == Some(*bl) {
                b.rrect_stroke(
                    m.r(x0 - 2.0, y, x1 - x0 + 4.0, RH),
                    4.0 * k,
                    1.4 * k,
                    p.white,
                );
            }
        }
    }
    // A block's amount and chance, when they are not whole: over it where its cell has room,
    // else inside it in the dark.
    for lane in 0..LANES {
        let y = RY0 + lane as f32 * RH;
        let (_, hi) = lane_ink(p, lane);
        let dark = if lane == 9 { p.green_dark } else { p.pink_dark };
        let over = if lane == 9 { p.green } else { hi };
        for bl in pattern.lane(lane) {
            if (bl.amount >= 1.0 && bl.prob >= 1.0) || usize::from(bl.at) >= steps {
                continue;
            }
            let mut t = String::new();
            if bl.amount < 1.0 {
                let _ = write!(t, "{:.0} %", 100.0 * bl.amount);
            }
            if bl.prob < 1.0 {
                if !t.is_empty() {
                    t.push_str(" \u{b7} ");
                }
                let _ = write!(
                    t,
                    "{:.0} % {}",
                    100.0 * bl.prob,
                    frame::tr("face.fractus.chance_word")
                );
            }
            let top = top_of(y, bl.amount);
            let x = step_x(usize::from(bl.at), steps) + 5.0;
            let (base, ink) = if top - (y + 2.0) >= 13.0 {
                (top - 3.0, over)
            } else {
                (top + 11.5, dark)
            };
            sans(11.0, ink, Weight::SemiBold).put(
                b,
                s,
                m,
                (x, base),
                SX1 - x,
                Align2::LEFT_CENTER,
                Src::Str(&t),
            );
        }
    }
    // The playhead, where the cycle is (the steps rest while the song stops).
    if playing {
        let px = SX0 + now.phase.clamp(0.0, 1.0) * (SX1 - SX0);
        let sx = m.p(px, 0.0).x;
        b.vline(
            sx,
            m.p(0.0, RY0 - 4.0).y,
            m.p(0.0, RY0 + 10.0 * RH + 2.0).y,
            1.2 * k,
            with_alpha(p.white, 0.85),
        );
        b.polygon(
            &[
                m.p(px - 5.0, RY0 - 10.0),
                m.p(px + 5.0, RY0 - 10.0),
                m.p(px, RY0 - 4.0),
            ],
            p.white,
        );
    }
    foot(b, s, m, p, now, steps, playing);
    Laid {
        names,
        grid: m.r(SX0, RY0, SX1 - SX0, 10.0 * RH),
        steps,
        inset: 2.0 * k,
    }
}

/// A lane's colour and its lit colour: the cloud's green, the others' pink.
fn lane_ink(p: &FractusInk, lane: usize) -> (Color32, Color32) {
    if lane == 9 {
        (p.green, p.green_hi)
    } else {
        (p.pink, p.pink_hi)
    }
}

/// Under the pads: a square LED per step (the one playing lit) and the seven-segment
/// counter «15 / 16».
fn foot(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &FractusInk,
    now: &Reading,
    steps: usize,
    playing: bool,
) {
    let k = m.k;
    let sw = (SX1 - SX0) / steps as f32;
    if sw >= 6.0 {
        let side = 7.0f32.min(sw * 0.45);
        for i in 0..steps {
            let cx = (step_x(i, steps) + step_x(i + 1, steps)) * 0.5;
            let on = playing && i == now.step;
            let c = m.p(cx, LEDY);
            if on && !p.light {
                b.radial(
                    Rect::from_center_size(c, egui::Vec2::splat(18.0 * k)),
                    c,
                    egui::Vec2::splat(9.0 * k),
                    &[
                        (0.0, with_alpha(p.pink, 0.55)),
                        (1.0, with_alpha(p.pink, 0.0)),
                    ],
                    8,
                );
            }
            let r = Rect::from_center_size(c, egui::Vec2::splat(side * k));
            b.rrect(
                r,
                1.2 * k,
                Fill::Solid(if on { p.pink_hi } else { p.led_off }),
            );
            b.rrect_stroke(r, 1.2 * k, 0.8 * k, p.black);
        }
    } else {
        let bar = m.r(SX0, LEDY - 2.0, SX1 - SX0, 4.0);
        b.rrect(bar, 2.0 * k, Fill::Solid(p.led_off));
        if playing {
            let to = SX0 + now.phase.clamp(0.0, 1.0) * (SX1 - SX0);
            b.rrect(
                m.r(SX0, LEDY - 2.0, to - SX0, 4.0),
                2.0 * k,
                Fill::Solid(p.pink_hi),
            );
        }
    }
    // The counter: the step playing in seven segments (faint eights at rest), its cycle after.
    let n = if playing { now.step + 1 } else { 0 };
    let digits = if steps >= 100 { 3 } else { 2 };
    let (dw, dh) = (11.0, 14.0);
    let mut x = NX0;
    let mut lead = true;
    for d in (0..digits).rev() {
        let v = (n / 10usize.pow(d as u32)) % 10;
        let blank = playing && lead && v == 0 && d > 0;
        lead &= blank;
        let r = m.r(x, LEDY + 6.0 - dh, dw, dh);
        if !blank {
            let col = if playing {
                p.pink_hi
            } else {
                with_alpha(p.pink_hi, 0.12)
            };
            super::art::digit_ghost(b, r, if playing { v as u8 } else { 8 }, col, 0.03);
        }
        if !blank || d == 0 {
            x += dw + 1.4;
        }
    }
    let mut t = String::new();
    let _ = write!(t, "/ {steps}");
    mono(11.0, p.sc_dim).put(
        b,
        s,
        m,
        (x + 4.0, LEDY + 6.0),
        40.0,
        Align2::LEFT_CENTER,
        Src::Str(&t),
    );
}

/// The pointer on the pads: a press (or a Shift press) picks the lane and the step under it
/// — the block holding it is the deck's — then the lanes are painted as before.
fn grid_ui(host: &mut dyn FxHost, st: &mut super::State, ui: &mut egui::Ui, laid: &Laid) {
    let (pressed, pos) = ui.input(|i| (i.pointer.primary_pressed(), i.pointer.interact_pos()));
    if let Some(p) = pos.filter(|p| pressed && laid.grid.contains(*p)) {
        if ui.rect_contains_pointer(laid.grid) && !st.stroke.painting() {
            let t = (p.y - laid.grid.top()) / laid.grid.height().max(1.0);
            let lane = ((t * LANES as f32).floor().max(0.0) as usize).min(LANES - 1);
            let u = (p.x - laid.grid.left()) / laid.grid.width().max(1.0);
            let step = ((u * laid.steps as f32).floor().max(0.0) as usize)
                .min(laid.steps.saturating_sub(1));
            st.face.lane = lane;
            st.face.at = Some(step as u16);
        }
    }
    super::paint::pointer(host, &mut st.stroke, ui, laid, Rect::NOTHING);
    if ui.rect_contains_pointer(laid.grid) && !st.stroke.painting() {
        hint::set_text(
            ui.ctx(),
            frame::tr("fractus.d.lanes"),
            frame::tr("face.fractus.grid_tip"),
            Caps::NONE,
        );
    }
}

/// The lanes' names: a click opens the lane's module in the deck (and picks the lane's
/// first block).
fn names_ui(ui: &mut egui::Ui, laid: &Laid, face: &mut Face) {
    for (lane, r) in laid.names.iter().enumerate() {
        face.hits.names[lane] = *r;
        let resp = ui.interact(*r, ui.id().with(("fractus-lane", lane)), Sense::click());
        if resp.hovered() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
            hint::set_text(
                ui.ctx(),
                frame::tr(NAMES[lane]),
                frame::tr("face.fractus.lane_tip"),
                Caps::NONE,
            );
        }
        if resp.clicked() && face.lane != lane {
            face.lane = lane;
            face.at = None;
        }
    }
}

/// Each row's end: the lane's main setting in a well, the kit's cell (drag, wheel, typing,
/// reset, its menu and learn).
fn wells_ui(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FractusInk,
    host: &mut dyn FxHost,
    hits: &mut Hits,
) {
    for (lane, key) in MAIN.into_iter().enumerate() {
        let y = RY0 + lane as f32 * RH;
        let (x, wy, w, h) = (CX0, y + 5.0, CX1 - CX0, RH - 10.0);
        let r = m.r(x, wy, w, h);
        hits.wells[lane] = r;
        let pill = super::deck::pill_of(key);
        let paint = |b: &mut Brush, _rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
            let k = m.k;
            crate::kit::board::well(b, r, 3.0 * k, p.row_well, p.black, p.white, k);
            if st.hovered || st.active {
                b.rrect_stroke(r, 3.0 * k, k, with_alpha(p.pink, 0.6));
            }
            value(
                b,
                s,
                m,
                (x + w * 0.5, wy + h * 0.5 + 4.4),
                l.value,
                11.5,
                p.sc_ink,
                p.sc_dim,
            );
            if st.focused {
                crate::kit::focus_ring(b, r, 3.0 * k, s);
            }
        };
        bd::knob(ui, s, host, key, pill, r, |r, _| r, &paint);
        if ui.rect_contains_pointer(r) && !ui.input(|i| i.pointer.any_down()) {
            let name = host
                .spec()
                .param(key)
                .map_or("", |i| frame::tr(i.label_key));
            hint::set_text(
                ui.ctx(),
                name,
                frame::tr("face.fractus.main_tip"),
                Caps::PARAM,
            );
        }
    }
}
