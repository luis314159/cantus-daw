//! Tonus as **the booth** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces3/tonus-A.png`, «La cabina»): the chart is the unit. On chart paper the
//! last three seconds — what was sung (teal) and what comes out (magenta) — over note lanes
//! that say which notes are targets, removed or left alone; the paper spends its octaves on
//! the sung range and its key column is the per-note control (a lamp per key: a click makes
//! a note a target or removes it, a right-click leaves it alone), scrolling for the notes out
//! of view and following the voice (`tonus_chart.rs`). Over the chart what chooses the notes:
//! where the targets come from, the key and the scale (or, played by notes, the track).
//! Beside it the booth's window, a smoked-glass tuner: the note big, a needle each for the
//! sung and the corrected pitch in cents, the shift, and the reference A4 and the
//! transposition as fields. Below, one deck — how the correction sounds: Retune (Speed the
//! hero, from Hard to Natural; Amount), Expression (Humanise, Flex), Vibrato (the singer's,
//! a made one's depth and rate) and Voice (Formants kept or following, Throat). Nothing is
//! folded away.
//!
//! Its skin is the unit's (ADR 0074's sheet): a vocal booth's glass — magenta behind smoked
//! glass, the pitch on chart paper (light in every theme), soft rubber knobs, lamp keys, a
//! stripe — in the three rooms of `skin::boards`.
//!
//! Everything it shows is the unit's: the parameters, and the telemetry's columns, note,
//! target and shift. It moves only with the voice: a quarter of a second into a silence the
//! chart and the tuner hold, and the face asks for no frame (ADR 0106).

use super::super::board::{self as bd, Map, Words};
use super::super::controls;
use super::super::frame;
use super::super::host::FxHost;
use super::chart;
use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::menu::Item;
use crate::kit::skin::boards::{TonusInk, TonusPal, TONUS_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_core::{Command, TrackId};
use cantus_dsp::tonus::{Column, Source, TonusSettings};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};
use std::collections::VecDeque;
use std::fmt::Write as _;

/// The booth's window (the tuner) and the deck, on the board (x, y, w, h).
pub const TUNER: (f32, f32, f32, f32) = (762.0, 48.0, 214.0, 382.0);
const DECK: (f32, f32, f32, f32) = (14.0, 452.0, 972.0, 160.0);
/// The head's row over the chart.
const HEAD_Y: f32 = 48.0;
/// How long the face waits for a new column before it rests, seconds; and how much of a
/// silence the chart scrolls on before it holds.
const STALE_S: f64 = 0.25;
const QUIET_S: f32 = 0.25;

/// Where each control was drawn last frame (tests point at them).
#[derive(Clone, Debug)]
pub struct Hits {
    /// Scale, MIDI notes, MIDI melody.
    pub targets: [Rect; 3],
    /// The key and the scale menus (with a MIDI source: the track's, in `track`).
    pub key: Rect,
    pub scale: Rect,
    pub track: Rect,
    /// The chart's plot, its key column, the column's two caps (▲ higher, ▼ lower).
    pub plot: Rect,
    pub column: Rect,
    pub up: Rect,
    pub down: Rect,
    /// Each key of the column: its note (MIDI) and where it is.
    pub keys: Vec<(i32, Rect)>,
    /// The tuner, and its two fields.
    pub tuner: Rect,
    pub a4: Rect,
    pub trans: Rect,
    /// Keep, Follow.
    pub formant: [Rect; 2],
    /// Each knob drawn: its key and its cell.
    pub knobs: Vec<(&'static str, Rect)>,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            targets: [n; 3],
            key: n,
            scale: n,
            track: n,
            plot: n,
            column: n,
            up: n,
            down: n,
            keys: Vec::new(),
            tuner: n,
            a4: n,
            trans: n,
            formant: [n; 2],
            knobs: Vec::new(),
        }
    }
}

impl Hits {
    /// The cell of `key`'s knob, if one was drawn.
    pub fn knob(&self, key: &str) -> Option<Rect> {
        self.knobs.iter().find(|(k, _)| *k == key).map(|(_, r)| *r)
    }

    /// The key of note `midi` in the column, if it is in view.
    pub fn key_of(&self, midi: i32) -> Option<Rect> {
        self.keys.iter().find(|(m, _)| *m == midi).map(|(_, r)| *r)
    }
}

/// What the tuner reads: the note it measures from and the cents of the sung and the
/// corrected pitch from it, the correction applied (the transposition aside).
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Reading {
    /// The note the cents count from: the target, or (none) the nearest to the voice.
    pub note: i32,
    pub sung_ct: f32,
    pub out_ct: f32,
    pub shift_ct: f32,
    /// The voice is on a note left alone.
    pub left_alone: bool,
}

/// What the face shows now (tests read it).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Now {
    /// The lanes in view: the lowest (MIDI) and how many.
    pub lanes: (i32, i32),
    /// The columns the chart draws, and the silent ones it held back.
    pub columns: usize,
    pub held_back: usize,
    /// The voiced columns among them.
    pub voiced: usize,
    /// The tuner's reading (the last voice's, held while silent).
    pub reading: Option<Reading>,
}

/// What the face remembers between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    pub now: Now,
    /// The chart's columns, oldest first: the unit's, held while it is silent.
    pub cols: VecDeque<Column>,
    /// The editor's column count already taken; the silent columns at the end, and those
    /// held back since the chart stopped.
    seen: u64,
    quiet: usize,
    pub(super) dropped: usize,
    /// The lowest lane in view (MIDI), once chosen; when the user last scrolled.
    pub lo: Option<i32>,
    pub scrolled_at: Option<f64>,
    /// A wheel's travel not yet a whole lane.
    pub wheel: f32,
    /// When a column last came that moved the chart.
    moved_at: Option<f64>,
    /// The tuner's reading.
    pub(super) reading: Option<Reading>,
    /// The case, the deck's panel and the tuner's glass as drawn, and what for.
    baked: crate::kit::brush::Baked,
    baked_for: Option<(Rect, TonusInk)>,
    /// Reused polylines.
    pub pts: Vec<Pos2>,
    buf: String,
    pub(super) buf_tip: String,
}

impl Face {
    /// The chart moves (a voice comes through): frames wanted.
    pub fn live(&self) -> bool {
        self.moved_at.is_some()
    }

    /// Take the editor's columns not yet taken (`taken` counted since it opened): a voiced
    /// one moves the chart, and so does a quarter of a second of the silence after it; then
    /// the chart holds, its silent columns held back until a voice comes again (they come
    /// in then, so the clock stays true).
    fn take(&mut self, st: &super::State, dt: f32, now: f64) {
        let fresh = st
            .taken
            .saturating_sub(self.seen)
            .min(st.history.len() as u64) as usize;
        self.seen = st.taken;
        let quiet_cols = (QUIET_S / dt.max(1e-4)).ceil() as usize;
        let mut moved = false;
        let start = st.history.len() - fresh;
        for c in st.history.iter().skip(start).copied() {
            if c.input > 0.0 {
                if self.dropped > 0 {
                    for _ in 0..self.dropped.min(super::HISTORY) {
                        self.push(Column::default());
                    }
                    self.dropped = 0;
                }
                self.quiet = 0;
                self.push(c);
                moved = true;
            } else {
                self.quiet += 1;
                if self.quiet <= quiet_cols {
                    self.push(c);
                    moved = true;
                } else {
                    self.dropped += 1;
                }
            }
        }
        if moved {
            self.moved_at = Some(now);
        } else if self.moved_at.is_some_and(|w| now - w > STALE_S || now < w) {
            self.moved_at = None;
        }
    }

    fn push(&mut self, c: Column) {
        if self.cols.len() == super::HISTORY {
            self.cols.pop_front();
        }
        self.cols.push_back(c);
    }

    /// The tuner's reading from the telemetry's header: a voice's, else the last one's.
    fn read(&mut self, h: &cantus_engine::fx::tonus::Header, ss: &TonusSettings) {
        let Some(pitch) = h.pitch else {
            return;
        };
        let note = match h.target {
            Some(t) if !h.on_bypass => t,
            _ => pitch.round() as i32,
        };
        let trans = ss.transpose;
        let out = pitch + h.shift - trans;
        // With no shift under way the unit passes the voice as sung (transposed).
        let shift = if h.shift == 0.0 { 0.0 } else { h.shift - trans };
        self.reading = Some(Reading {
            note,
            sung_ct: (pitch - note as f32) * 100.0,
            out_ct: if h.shift == 0.0 {
                (pitch - note as f32) * 100.0
            } else {
                (out - note as f32) * 100.0
            },
            shift_ct: shift * 100.0,
            left_alone: h.on_bypass,
        });
    }
}

/// Words in the board's sans at `size`, `weight`.
pub(super) fn sans(size: f32, color: Color32, weight: Weight) -> Words {
    Words::new(size, color).weight(weight)
}

/// A label as the board sets it: semi-bold capitals, `track` of the size apart.
pub(super) fn caps(size: f32, color: Color32, track: f32) -> Words {
    Words::new(size, color).strong().caps(size * track)
}

/// The board's mono at 500 (a readout, a lane's name).
pub(super) fn mono(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_strong()
}

/// The board's mono at 600 (a C's lane name): IBM Plex Mono SemiBold.
pub(super) fn mono_semi(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_semibold()
}

/// How wide `src` reads in `words`, board points.
pub(super) fn text_w(b: &Brush, s: &Style, m: &Map, words: &Words, src: Src<'_>) -> f32 {
    use crate::kit::text::{self as ktext, Elide, Face as TFace, Policy, Text};
    let grow = words.size / words.role.size();
    let k = m.tk * s.t.text_scale * grow;
    let extra = (words.spacing / words.size - words.role.tracking() / words.role.size()) * 1000.0;
    let face = TFace {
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

/// Capitals that fit `avail` board points (a language's longer word): the board's
/// tracking; else none; else half a point smaller at a time (never under 11).
#[allow(clippy::too_many_arguments)]
pub(super) fn fit_caps(
    b: &Brush,
    s: &Style,
    m: &Map,
    size: f32,
    color: Color32,
    track: f32,
    src: Src<'_>,
    avail: f32,
) -> Words {
    let w = caps(size, color, track);
    if text_w(b, s, m, &w, src) <= avail {
        return w;
    }
    let mut size = size;
    loop {
        let w = caps(size, color, 0.0);
        if text_w(b, s, m, &w, src) <= avail || size <= 11.0 {
            return w;
        }
        size = (size - 0.5).max(11.0);
    }
}

/// A number with a true minus (and a plus when `plus`), to `dp` places.
pub(super) struct Signed(pub f32, pub usize, pub bool);

impl std::fmt::Display for Signed {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let half = [0.5f32, 0.05, 0.005][self.1.min(2)];
        let v = if self.0.abs() < half { 0.0 } else { self.0 };
        if v < 0.0 {
            write!(f, "\u{2212}{:.*}", self.1, -v)
        } else if v > 0.0 && self.2 {
            write!(f, "+{:.*}", self.1, v)
        } else {
            write!(f, "{:.*}", self.1, v)
        }
    }
}

/// Night's share in `p`'s room: none in Slate and Paper, whole in Night.
pub(super) fn night(p: &TonusInk) -> f32 {
    (p.glow / 2.4).clamp(0.0, 1.0)
}

/// The case: the smoked magenta glass (`Material::Glass`) — a deep ground down the
/// window, one sheen from the left.
fn case(b: &mut Brush, m: &Map, p: &TonusInk) {
    // The board's diagonal (its gradient runs to 30 % across as it goes down), laid as a
    // grid of shaded quads.
    let at = |u: f32, v: f32| {
        let t = (0.3 * u + v) / 1.09;
        if t < 0.5 {
            mix(p.case1, p.case0, t / 0.5)
        } else {
            mix(p.case0, p.case2, (t - 0.5) / 0.5)
        }
    };
    const N: usize = 8;
    for i in 0..N {
        for j in 0..N {
            let (u0, u1) = (i as f32 / N as f32, (i + 1) as f32 / N as f32);
            let (v0, v1) = (j as f32 / N as f32, (j + 1) as f32 / N as f32);
            let q = |u: f32, v: f32| m.p(1000.0 * u, 38.0 + 578.0 * v);
            let (a, bb, c, d) = (q(u0, v0), q(u1, v0), q(u1, v1), q(u0, v1));
            b.shaded_tri([a, bb, c], [at(u0, v0), at(u1, v0), at(u1, v1)]);
            b.shaded_tri([a, c, d], [at(u0, v0), at(u1, v1), at(u0, v1)]);
        }
    }
    let paper = p.shade < 0.3;
    let a = if paper { 0.3 } else { 0.05 };
    b.hrect(
        m.r(0.0, 38.0, 450.0, 578.0),
        &[
            (0.0, with_alpha(p.white, a)),
            (1.0, with_alpha(p.white, 0.0)),
        ],
    );
}

/// The deck's raised plate.
fn panel(b: &mut Brush, m: &Map, p: &TonusInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    b.rrect(
        m.r(x, y + 2.0, w, h),
        7.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    let r = m.r(x, y, w, h);
    b.rrect(
        r,
        7.0 * k,
        Fill::V(mix(p.plate, p.white, 0.05), mix(p.plate, p.black, 0.07)),
    );
    b.rrect_stroke(r, 7.0 * k, k, p.plate_edge);
    b.hline(
        m.p(x + 7.0, 0.0).x,
        m.p(x + w - 7.0, 0.0).x,
        m.p(0.0, y + 1.0).y,
        0.8 * k,
        with_alpha(p.white, 0.10),
    );
}

/// A section's name over the booth's stripe: the word, then a magenta strip of light to
/// the section's end.
#[allow(clippy::too_many_arguments)]
fn title(b: &mut Brush, s: &Style, m: &Map, p: &TonusInk, x: f32, y: f32, w: f32, key: &str) {
    let words = fit_caps(b, s, m, 12.0, p.label, 0.14, Src::Key(key), w - 40.0);
    let tw = text_w(b, s, m, &words, Src::Key(key));
    words.put(b, s, m, (x, y), w, Align2::LEFT_CENTER, Src::Key(key));
    let tx = x + tw + 10.0;
    b.rrect(
        m.r(tx, y - 5.0, x + w - tx, 2.0),
        m.k,
        Fill::Solid(with_alpha(p.stripe, 0.85)),
    );
}

/// A sunken well a value reads in (the board's `well`).
fn well(b: &mut Brush, m: &Map, r: Rect, ground: Color32, edge: Color32, p: &TonusInk) {
    part::well(b, r, 3.0 * m.k, ground, edge, p.white, m.k);
}

/// A readout in its well (screen `well`): the number in the mono, its unit set apart in a
/// dim ink, the pair centred — or the number ending `end` board points in from the left.
#[allow(clippy::too_many_arguments)]
fn readout(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    well: Rect,
    text: &str,
    (ink, dim): (Color32, Color32),
    end: Option<f32>,
) {
    let (num, unit) = bd::split(text);
    let value = mono(12.5, ink);
    let units = sans(11.0, dim, Weight::Regular);
    let vw = text_w(b, s, m, &value, Src::Str(num)) * m.k;
    let uw = if unit.is_empty() {
        0.0
    } else {
        text_w(b, s, m, &units, Src::Str(unit)) * m.k + 4.0 * m.k
    };
    let x0 = match end {
        Some(e) => well.left() + e * m.k - vw,
        None => well.center().x - (vw + uw) * 0.5,
    };
    let band = |x: f32, w: f32| {
        Rect::from_min_max(pos2(x, well.top()), pos2(x + w + 2.0 * m.k, well.bottom()))
    };
    value.put_in(b, s, m.tk, band(x0, vw), egui::Align::Min, Src::Str(num));
    if !unit.is_empty() {
        units.put_in(
            b,
            s,
            m.tk,
            band(x0 + vw + 4.0 * m.k, uw),
            egui::Align::Min,
            Src::Str(unit),
        );
    }
}

/// A disc round `c`, radius `r`, each vertex coloured by `at` (a radial laid as geometry).
fn shaded_disc(b: &mut Brush, c: Pos2, r: f32, at: impl Fn(Pos2) -> Color32) {
    const N: usize = 36;
    let cc = at(c);
    let mut prev = part::at(c, r, 0.0);
    for i in 1..=N {
        let q = part::at(c, r, std::f32::consts::TAU * i as f32 / N as f32);
        b.shaded_tri([c, prev, q], [cc, at(prev), at(q)]);
        prev = q;
    }
}

/// A radial as the board's SVG draws it: from `hi` at `(fx, fy)` of the disc (0 … 1 across)
/// through `mid` at `t_mid` of `reach` radii to `lo` at the rim.
#[allow(clippy::too_many_arguments)]
fn radial_disc(
    b: &mut Brush,
    c: Pos2,
    r: f32,
    (fx, fy): (f32, f32),
    reach: f32,
    hi: Color32,
    mid: Option<(f32, Color32)>,
    lo: Color32,
) {
    let spot = c + vec2((fx - 0.5) * 2.0 * r, (fy - 0.5) * 2.0 * r);
    shaded_disc(b, c, r, |q| {
        let t = (q.distance(spot) / (reach * 2.0 * r)).clamp(0.0, 1.0);
        match mid {
            Some((tm, cm)) if t < tm => mix(hi, cm, t / tm),
            Some((tm, cm)) => mix(cm, lo, (t - tm) / (1.0 - tm).max(1e-3)),
            None => mix(hi, lo, t),
        }
    });
}

/// A soft rubber knob (`KnobShape::Soft`) as the board draws it, at board centre `c`,
/// radius `r`: `ticks` printed marks, the track and the value's arc from `from`, the matte
/// body with its satin rim, the soft cap, the lit dot of the pointer.
#[allow(clippy::too_many_arguments)]
fn soft(
    b: &mut Brush,
    m: &Map,
    p: &TonusInk,
    (cx, cy): (f32, f32),
    r: f32,
    v: f32,
    from: f32,
    ticks: usize,
) {
    let k = m.k;
    let c = m.p(cx, cy);
    for i in 0..ticks {
        let a = part::ang(i as f32 / (ticks - 1).max(1) as f32);
        b.segment(
            part::at(c, (r + 6.0) * k, a),
            part::at(c, (r + 9.0) * k, a),
            k,
            p.scale,
            false,
        );
    }
    b.arc(
        c,
        (r + 3.0) * k,
        part::ang(0.0),
        part::ang(1.0),
        3.0 * k,
        p.track,
        true,
    );
    if (v - from).abs() > 1e-3 {
        b.arc(
            c,
            (r + 3.0) * k,
            part::ang(v.min(from)),
            part::ang(v.max(from)),
            3.0 * k,
            p.acc,
            true,
        );
    }
    let rs = r * k;
    part::round_shadow(b, c + vec2(0.0, k), rs, 2.5 * k, p.black, 0.55);
    radial_disc(
        b,
        c,
        rs,
        (0.42, 0.32),
        0.75,
        mix(p.body, p.white, 0.16),
        Some((0.7, p.body)),
        mix(p.body, p.black, 0.3),
    );
    b.circle_stroke(c, rs - 0.7 * k, 1.4 * k, p.rim);
    radial_disc(
        b,
        c,
        rs * 0.74,
        (0.4, 0.3),
        0.8,
        mix(p.body, p.white, 0.12),
        None,
        mix(p.body, p.black, 0.12),
    );
    b.dot(
        part::at(c, rs * 0.56, part::ang(v)),
        (rs * 0.075).max(2.4 * k),
        p.acc_t,
    );
}

/// A lamp key (`SwitchShape::Lamp`) at board `(x, y, w, h)` that sets the stepped `key` to
/// `value`: the key, its lamp lit magenta when chosen, its word. A click chooses it (one
/// undo step), right-click learns the parameter, the hint says what it does.
#[allow(clippy::too_many_arguments)]
fn lamp_key(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TonusInk,
    (x, y, w, h): (f32, f32, f32, f32),
    (key, value): (&'static str, f32),
    word: &'static str,
    tip: &'static str,
) -> Rect {
    let k = m.k;
    let rect = m.r(x, y, w, h);
    let on = host.spec().get(key).round() == value;
    let name = host
        .spec()
        .param(key)
        .map_or("", |i| frame::tr(i.label_key));
    let resp = ui.interact(
        rect,
        ui.id().with(("tonus-lamp", key, value as i32)),
        Sense::click(),
    );
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, name));
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        let lift = if st.hovered { 0.15 } else { 0.09 };
        b.rrect(
            rect,
            4.0 * k,
            Fill::V(mix(p.key, p.white, lift), mix(p.key, p.black, 0.18)),
        );
        b.rrect_stroke(rect, 4.0 * k, 0.9 * k, p.plate_edge);
        b.hline(
            m.p(x + 4.0, 0.0).x,
            m.p(x + w - 4.0, 0.0).x,
            m.p(0.0, y + 1.2).y,
            0.8 * k,
            with_alpha(p.white, 0.14),
        );
        let lamp = m.p(x + 12.0, y + h * 0.5);
        if on {
            crate::kit::light::glow(b, lamp, 9.0 * k, p.acc, 0.25 + 0.35 * night(p));
            b.dot(lamp, 7.0 * k, with_alpha(p.acc, 0.25));
            b.dot(lamp, 3.6 * k, p.acc);
            b.dot(lamp, 2.7 * k, p.acc_t);
            b.dot(
                lamp + vec2(-0.5, -0.6) * k,
                1.3 * k,
                mix(p.acc_t, p.white, 0.8),
            );
        } else {
            b.dot(lamp, 3.6 * k, p.black);
            b.dot(lamp, 3.0 * k, mix(p.key, p.black, 0.45));
        }
        let weight = if on {
            Weight::SemiBold
        } else {
            Weight::Regular
        };
        sans(11.5, p.key_ink, weight).put(
            b,
            s,
            m,
            (x + 22.0 + (w - 22.0) * 0.5, y + h * 0.5 + 4.0),
            w - 24.0,
            Align2::CENTER_CENTER,
            Src::Key(word),
        );
        if st.focused {
            crate::kit::focus_ring(b, rect, 4.0 * k, s);
        }
    });
    let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
    if resp.clicked() && !on && !learnt {
        host.set(key, value, None);
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, frame::tr(tip), Caps::NONE);
    }
    rect
}

/// A menu field at board `(x, y, w, h)`: a well with its value and a chevron; a click
/// opens it. Returns its rect, its response and, open, where its list hangs.
#[allow(clippy::too_many_arguments)]
fn menu_box(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TonusInk,
    (x, y, w, h): (f32, f32, f32, f32),
    id: egui::Id,
    text: &str,
    (name, tip): (&str, &str),
) -> (Rect, egui::Response, Option<controls::Anchor>) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    let resp = ui.interact(r, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
    if resp.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(open_id, open));
    }
    let st = State::of(&resp, open);
    with_brush(ui.painter(), |b| {
        well(b, m, r, p.well, p.well_edge, p);
        if st.hovered || open {
            b.rrect_stroke(r, 3.0 * k, k, with_alpha(p.acc, 0.6));
        }
        sans(12.5, p.ink, Weight::Regular).put(
            b,
            s,
            m,
            (x + 10.0, y + h * 0.5 + 4.5),
            w - 34.0,
            Align2::LEFT_CENTER,
            Src::Str(text),
        );
        let (cx, cy) = (x + w - 13.0, y + h * 0.5);
        b.polyline(
            &[
                m.p(cx - 4.5, cy - 2.0),
                m.p(cx, cy + 3.0),
                m.p(cx + 4.5, cy - 2.0),
            ],
            1.5 * k,
            p.dim,
        );
        if st.focused {
            crate::kit::focus_ring(b, r, 3.0 * k, s);
        }
    });
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, tip, Caps::NONE);
    }
    let at = open.then(|| controls::Anchor {
        at: r.left_bottom(),
        field: r,
    });
    (r, resp, at)
}

/// The scale names, by index.
const SCALES: [&str; 13] = [
    "fx.tonus.scale.0",
    "fx.tonus.scale.1",
    "fx.tonus.scale.2",
    "fx.tonus.scale.3",
    "fx.tonus.scale.4",
    "fx.tonus.scale.5",
    "fx.tonus.scale.6",
    "fx.tonus.scale.7",
    "fx.tonus.scale.8",
    "fx.tonus.scale.9",
    "fx.tonus.scale.10",
    "fx.tonus.scale.11",
    "fx.tonus.scale.12",
];

/// The chart's head: where the targets come from, then the key and the scale — or, with a
/// MIDI source, the track whose notes they are.
fn head(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TonusInk,
    ss: &TonusSettings,
    hits: &mut Hits,
) {
    let y = HEAD_Y;
    let label = caps(11.5, p.label, 0.12);
    let words = ["fx.tonus.src.0", "fx.tonus.src.1", "fx.tonus.src.2"];
    let midi = ss.source != Source::Scale;
    let second = if midi {
        "face.tonus.track"
    } else {
        "fx.tonus.key"
    };
    // The row's widths, measured in the language shown.
    let (lw, kws, kw2, sw2) = with_brush(ui.painter(), |b| {
        let key_w = |w: &str| {
            22.0 + text_w(
                b,
                s,
                m,
                &sans(11.5, p.key_ink, Weight::SemiBold),
                Src::Key(w),
            ) + 14.0
        };
        (
            text_w(b, s, m, &label, Src::Key("fx.tonus.src")),
            words.map(key_w),
            text_w(b, s, m, &label, Src::Key(second)),
            text_w(b, s, m, &label, Src::Key("fx.tonus.scale")),
        )
    });
    with_brush(ui.painter(), |b| {
        label.put(
            b,
            s,
            m,
            (24.0, y + 18.0),
            lw + 4.0,
            Align2::LEFT_CENTER,
            Src::Key("fx.tonus.src"),
        );
    });
    let mut kx = 24.0 + lw + 12.0;
    for (i, word) in words.iter().enumerate() {
        hits.targets[i] = lamp_key(
            host,
            ui,
            s,
            m,
            p,
            (kx, y, kws[i], 26.0),
            ("src", i as f32),
            word,
            "tonus.src_tip",
        );
        kx += kws[i] + 5.0;
    }
    kx += 11.0;
    with_brush(ui.painter(), |b| {
        label.put(
            b,
            s,
            m,
            (kx, y + 18.0),
            kw2 + 4.0,
            Align2::LEFT_CENTER,
            Src::Key(second),
        );
    });
    kx += kw2 + 10.0;
    if midi {
        hits.key = Rect::NOTHING;
        hits.scale = Rect::NOTHING;
        hits.track = track_menu(host, ui, s, m, p, (kx, y, chart::RIGHT - kx, 26.0));
        return;
    }
    hits.track = Rect::NOTHING;
    // The key.
    let key = ss.key as usize % 12;
    let id = ui.id().with("tonus-booth-key");
    let name = frame::tr("fx.tonus.key");
    let (r, resp, at) = menu_box(
        ui,
        s,
        m,
        p,
        (kx, y, 54.0, 26.0),
        id,
        crate::note_names::class(key as i32),
        (name, frame::tr("tonus.key_tip")),
    );
    hits.key = r;
    let _ = controls::stepped_offer(ui, s, host, "key", name, &resp);
    if let Some(at) = at {
        let items: Vec<Item<'_>> = (0..12)
            .map(|i| frame::radio(Src::Str(crate::note_names::class(i as i32)), i == key))
            .collect();
        if let Some(i) = controls::list(ui, s, id, at, 96.0, &items) {
            host.set("key", i as f32, None);
        }
    }
    kx += 54.0 + 16.0;
    with_brush(ui.painter(), |b| {
        label.put(
            b,
            s,
            m,
            (kx, y + 18.0),
            sw2 + 4.0,
            Align2::LEFT_CENTER,
            Src::Key("fx.tonus.scale"),
        );
    });
    kx += sw2 + 10.0;
    let scale = (ss.scale as usize).min(12);
    let id = ui.id().with("tonus-booth-scale");
    let name = frame::tr("fx.tonus.scale");
    let w = chart::RIGHT - kx;
    let (r, resp, at) = menu_box(
        ui,
        s,
        m,
        p,
        (kx, y, w, 26.0),
        id,
        frame::tr(SCALES[scale]),
        (name, frame::tr("tonus.scale_tip")),
    );
    hits.scale = r;
    let _ = controls::stepped_offer(ui, s, host, "scale", name, &resp);
    if let Some(at) = at {
        let items: Vec<Item<'_>> = (0..13)
            .map(|i| frame::radio(Src::Key(SCALES[i]), i == scale))
            .collect();
        if let Some(i) = controls::list(ui, s, id, at, w.max(180.0), &items) {
            host.set("scale", i as f32, None);
        }
    }
}

/// With a MIDI source: the track whose notes are the targets (in Cantus), or where the
/// notes come from (in another host).
fn track_menu(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TonusInk,
    at_: (f32, f32, f32, f32),
) -> Rect {
    let (x, y, w, h) = at_;
    let Some((app, strip, effect)) = host.daw() else {
        with_brush(ui.painter(), |b| {
            sans(11.5, p.dim, Weight::Medium).put(
                b,
                s,
                m,
                (x, y + h * 0.5 + 4.0),
                w,
                Align2::LEFT_CENTER,
                Src::Key("tonus.midi_host"),
            );
        });
        return Rect::NOTHING;
    };
    let current = app
        .project()
        .effect(strip, effect)
        .and_then(|e| e.midi_from);
    let name = current
        .and_then(|id| app.project().track(id))
        .map(|t| t.name.clone())
        .filter(|n| !n.is_empty())
        .unwrap_or_else(|| frame::tr("tonus.midi_none").to_string());
    let tracks: Vec<(TrackId, String)> = app
        .project()
        .tracks
        .iter()
        .map(|t| (t.id, t.name.clone()))
        .collect();
    let id = ui.id().with(("tonus-booth-midi", effect.0));
    let (r, _, open) = menu_box(
        ui,
        s,
        m,
        p,
        at_,
        id,
        &name,
        (frame::tr("face.tonus.track"), frame::tr("tonus.midi_tip")),
    );
    if let Some(open) = open {
        let mut items = vec![frame::radio(Src::Key("tonus.midi_none"), current.is_none())];
        items.extend(
            tracks
                .iter()
                .map(|(tid, n)| frame::radio(Src::Str(n), current == Some(*tid))),
        );
        if let Some(i) = controls::list(ui, s, id, open, w.max(180.0), &items) {
            let source = if i == 0 { None } else { Some(tracks[i - 1].0) };
            drop(items);
            if source != current {
                app.exec(Command::SetEffectMidiSource {
                    strip,
                    effect,
                    source,
                });
            }
        }
    }
    r
}

/// The tuner's needle arc: its centre (board), radius, and the angle of `ct` cents.
const ARC: (f32, f32, f32) = (869.0, 244.0, 84.0);

fn arc_a(ct: f32) -> f32 {
    let (a0, a1) = ((-150.0f32).to_radians(), (-30.0f32).to_radians());
    a0 + (a1 - a0) * (ct.clamp(-50.0, 50.0) + 50.0) / 100.0
}

/// The booth's window as it stands: the smoked glass, its sheen and lit edge, the arc's
/// track, the in-tune band, its marks and ends, the rule over the fields.
fn tuner_glass(b: &mut Brush, m: &Map, p: &TonusInk) {
    let k = m.k;
    let (x, y, w, h) = TUNER;
    b.rrect(
        m.r(x - 4.0, y - 4.0, w + 8.0, h + 8.0),
        8.0 * k,
        Fill::Solid(p.glass_edge),
    );
    b.rrect(
        m.r(x, y, w, h),
        6.0 * k,
        Fill::V(mix(p.glass, p.white, 0.05), p.glass),
    );
    b.rrect(
        m.r(x + 3.0, y + 3.0, w - 6.0, h * 0.4),
        5.0 * k,
        Fill::V(with_alpha(p.white, 0.06), with_alpha(p.white, 0.0)),
    );
    // The glass lit from inside: a magenta edge, and at night its light rings inward.
    let g = night(p);
    if g > 0.0 {
        for i in 0..6 {
            let f = 1.0 - i as f32 / 6.0;
            b.rrect_stroke(
                m.r(
                    x + 2.5 + i as f32,
                    y + 2.5 + i as f32,
                    w - 5.0 - 2.0 * i as f32,
                    h - 5.0 - 2.0 * i as f32,
                ),
                (5.0 - i as f32 * 0.6).max(1.0) * k,
                k,
                with_alpha(p.acc, 0.06 * f * g),
            );
        }
    }
    b.rrect_stroke(
        m.r(x + 1.5, y + 1.5, w - 3.0, h - 3.0),
        5.0 * k,
        k,
        with_alpha(p.acc, 0.45),
    );
    let (ax, ay, ar) = ARC;
    let c = m.p(ax, ay);
    b.arc(
        c,
        ar * k,
        arc_a(-50.0),
        arc_a(50.0),
        8.0 * k,
        p.t_track,
        false,
    );
    b.arc(
        c,
        ar * k,
        arc_a(-5.0),
        arc_a(5.0),
        8.0 * k,
        with_alpha(p.t_tune, 0.75),
        false,
    );
    for i in 0..=10 {
        let ct = -50.0 + 10.0 * i as f32;
        let major = (ct as i32) % 25 == 0;
        b.segment(
            part::at(c, (ar + 6.0) * k, arc_a(ct)),
            part::at(c, (ar + if major { 13.0 } else { 10.0 }) * k, arc_a(ct)),
            if major { 1.3 } else { 1.0 } * k,
            p.t_scale,
            false,
        );
    }
    b.hline(
        m.p(x + 14.0, 0.0).x,
        m.p(x + w - 14.0, 0.0).x,
        m.p(0.0, y + h - 72.0).y,
        k,
        p.t_rule,
    );
}

/// The tuner's live part: the note big with its glow, the two needles, what they count
/// from, the three readings.
fn tuner_now(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TonusInk,
    r: Option<Reading>,
    buf: &mut String,
) {
    let k = m.k;
    let (x, y, w, h) = TUNER;
    let cx = x + w * 0.5;
    caps(11.5, p.t_scale, 0.14).put(
        b,
        s,
        m,
        (cx, y + 24.0),
        w - 20.0,
        Align2::CENTER_CENTER,
        Src::Key("face.tonus.note_sung"),
    );
    {
        let (ax, ay, ar) = ARC;
        for (ct, word) in [(-50.0, "\u{2212}50"), (50.0, "+50")] {
            let at = part::at(egui::pos2(ax, ay), ar + 24.0, arc_a(ct));
            mono(11.0, p.t_scale).put(
                b,
                s,
                m,
                (at.x, at.y + 4.0),
                40.0,
                Align2::CENTER_CENTER,
                Src::Str(word),
            );
        }
    }
    let note = Words::new(56.0, p.t_note).strong();
    // The note's baseline: the board's y + 82, raised 1.5 points so the letters stand 0.2 em
    // clear of the arc's top tick at every zoom.
    let base = y + 80.5;
    buf.clear();
    match r {
        Some(r) => {
            let _ = write!(
                buf,
                "{}{}",
                crate::note_names::class(r.note),
                r.note.div_euclid(12) - 1
            );
        }
        None => buf.push('\u{2014}'),
    }
    if r.is_some() {
        // The lit note's bloom: the kit's glow (the light recipe's rings, not a blur) laid
        // over the letters' box, stronger at night.
        let g = night(p);
        let tw = text_w(b, s, m, &note, Src::Str(buf));
        let (top, cap) = (base - 40.0, 40.0);
        let cols = (tw / 8.0).ceil().max(1.0) as usize;
        for i in 0..cols {
            for j in 0..4 {
                let gx = cx - tw * 0.5 + tw * (i as f32 + 0.5) / cols as f32;
                let gy = top + cap * (0.12 + 0.25 * j as f32);
                crate::kit::light::glow(
                    b,
                    m.p(gx, gy),
                    (10.0 + 3.0 * g) * k,
                    p.acc,
                    0.08 + 0.12 * g,
                );
            }
        }
    }
    let ink = if r.is_some() { p.t_note } else { p.t_scale };
    Words { color: ink, ..note }.put(
        b,
        s,
        m,
        (cx, base),
        w - 20.0,
        Align2::CENTER_CENTER,
        Src::Str(buf),
    );
    let (ax, ay, ar) = ARC;
    let c = m.p(ax, ay);
    if let Some(r) = r {
        for (ct, col, wd, r0) in [
            (r.sung_ct, p.teal, 2.2f32, 0.18f32),
            (r.out_ct, p.out_lit, 3.2, 0.12),
        ] {
            b.segment(
                part::at(c, ar * r0 * k, arc_a(ct)),
                part::at(c, (ar + 3.0) * k, arc_a(ct)),
                wd * k,
                col,
                true,
            );
        }
    }
    b.dot(c, 6.0 * k, p.pivot_edge);
    b.dot(c, 5.0 * k, p.pivot);
    // What the needles count from.
    let from = Words::new(11.0, p.t_scale);
    buf.clear();
    match r {
        Some(r) => {
            let name = format!(
                "{}{}",
                crate::note_names::class(r.note),
                r.note.div_euclid(12) - 1
            );
            let key = if r.left_alone {
                "face.tonus.left_alone"
            } else {
                "face.tonus.cents_from"
            };
            fill(buf, key, &[&name]);
        }
        None => buf.push_str(frame::tr("tonus.no_voice")),
    }
    from.put(
        b,
        s,
        m,
        (cx, ay + 22.0),
        w - 24.0,
        Align2::CENTER_CENTER,
        Src::Str(buf),
    );
    // The readings: a row each, the name at the left, the value at the right.
    let ry = y + h - 140.0;
    let rows: [(&str, Option<f32>, Option<Color32>); 3] = [
        ("face.tonus.sung", r.map(|r| r.sung_ct), Some(p.teal)),
        ("face.tonus.out", r.map(|r| r.out_ct), Some(p.out_lit)),
        ("face.tonus.shift", r.map(|r| r.shift_ct), None),
    ];
    for (i, (key, v, col)) in rows.into_iter().enumerate() {
        let yy = ry + i as f32 * 22.0;
        if let Some(col) = col {
            b.rrect(m.r(x + 16.0, yy - 5.0, 14.0, 3.0), k, Fill::Solid(col));
        }
        fit_caps(b, s, m, 11.5, p.t_words, 0.10, Src::Key(key), 100.0).put(
            b,
            s,
            m,
            (x + 36.0, yy),
            110.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        buf.clear();
        match v {
            Some(v) => {
                let _ = write!(buf, "{} ct", Signed(v, 0, true));
            }
            None => buf.push('\u{2014}'),
        }
        mono(12.5, p.t_value).put(
            b,
            s,
            m,
            (x + w - 16.0, yy),
            90.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
    }
}

/// `key`'s words with each `{}` filled by the next of `args`, into `buf`.
pub(super) fn fill(buf: &mut String, key: &'static str, args: &[&dyn std::fmt::Display]) {
    buf.clear();
    let mut rest = frame::tr(key);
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

/// A knob of the deck: its parameter and name, where it sits and how big, its arc's origin,
/// its printed marks, the cell it reaches and paints in, its well.
#[derive(Copy, Clone)]
struct Knob {
    key: &'static str,
    label: &'static str,
    c: (f32, f32),
    r: f32,
    from: f32,
    ticks: usize,
    /// Its name's baseline, and the width the name may take.
    label_y: f32,
    avail: f32,
    /// Speed's two printed ends, Hard and Natural.
    ends: bool,
    cell: (f32, f32, f32, f32),
    value: fn(Rect, &Style) -> Rect,
    pill: controls::Pill<'static>,
}

/// A well `W` × 22 at the foot of a cell `CW` wide.
fn foot_well<const W: u32, const CW: u32>(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.width() / CW as f32;
    Rect::from_min_size(
        pos2(
            rect.center().x - W as f32 * 0.5 * kk,
            rect.bottom() - 22.0 * kk,
        ),
        vec2(W as f32, 22.0) * kk,
    )
}

/// A tuner field's well: 74 × 22 at the right of its row (188 × 24).
fn field_well(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.height() / 24.0;
    Rect::from_min_size(
        pos2(rect.right() - 76.0 * kk, rect.top() + kk),
        vec2(74.0, 22.0) * kk,
    )
}

/// A small knob of the deck centred at `cx`, its name's baseline at `top`.
fn small(
    key: &'static str,
    label: &'static str,
    cx: f32,
    top: f32,
    from: f32,
    avail: f32,
    pill: controls::Pill<'static>,
) -> Knob {
    Knob {
        key,
        label,
        c: (cx, top + 38.0),
        r: 20.0,
        from,
        ticks: 0,
        label_y: top,
        avail,
        ends: false,
        cell: (cx - 38.0, top - 14.0, 76.0, 104.0),
        value: foot_well::<68, 76>,
        pill,
    }
}

/// Speed as the board writes it: «Hard» at 0 ms, whole milliseconds from 10 up.
fn speed_pill(v: f32, b: &mut String) {
    if v <= 0.0 {
        b.push_str(frame::tr("tonus.hard"));
    } else if v >= 9.95 {
        let _ = write!(b, "{v:.0} ms");
    } else {
        let _ = write!(b, "{v:.1} ms");
    }
}

fn pct(v: f32, b: &mut String) {
    let _ = write!(b, "{} %", Signed(v * 100.0, 0, false));
}

fn signed_pct(v: f32, b: &mut String) {
    let _ = write!(b, "{} %", Signed(v * 100.0, 0, true));
}

fn throat_pill(v: f32, b: &mut String) {
    let _ = write!(b, "{} st", Signed(v, 1, true));
}

fn trans_pill(v: f32, b: &mut String) {
    let _ = write!(b, "{} st", Signed(v.round(), 0, true));
}

fn a4_pill(v: f32, b: &mut String) {
    if (v - v.round()).abs() < 0.05 {
        let _ = write!(b, "{v:.0} Hz");
    } else {
        let _ = write!(b, "{v:.1} Hz");
    }
}

/// The deck's knobs, as the board places them.
fn deck_knobs() -> [Knob; 9] {
    let y = DECK.1;
    [
        Knob {
            key: "speed",
            label: "fx.tonus.speed",
            c: (104.0, y + 90.0),
            r: 38.0,
            from: 0.0,
            ticks: 0,
            label_y: y + 44.0,
            avail: 120.0,
            ends: true,
            cell: (44.0, y + 30.0, 120.0, 124.0),
            value: foot_well::<70, 120>,
            pill: &speed_pill,
        },
        Knob {
            key: "amount",
            label: "fx.tonus.amount",
            c: (238.0, y + 92.0),
            r: 26.0,
            from: 0.0,
            ticks: 5,
            label_y: y + 44.0,
            avail: 120.0,
            ends: false,
            cell: (178.0, y + 30.0, 120.0, 124.0),
            value: foot_well::<70, 120>,
            pill: &pct,
        },
        small("human", "fx.tonus.human", 374.0, y + 50.0, 0.0, 86.0, &pct),
        small(
            "flex",
            "fx.tonus.flex",
            464.0,
            y + 50.0,
            0.0,
            86.0,
            &super::cents_pill,
        ),
        small(
            "vib",
            "face.tonus.singers",
            576.0,
            y + 50.0,
            0.5,
            74.0,
            &signed_pct,
        ),
        small(
            "vdepth",
            "fx.tonus.vdepth.short",
            652.0,
            y + 50.0,
            0.0,
            74.0,
            &super::cents_pill,
        ),
        small(
            "vrate",
            "fx.tonus.vrate",
            728.0,
            y + 50.0,
            0.375,
            74.0,
            &super::rate_pill,
        ),
        small(
            "throat",
            "fx.tonus.throat",
            926.0,
            y + 50.0,
            0.5,
            100.0,
            &throat_pill,
        ),
        // The tuner's two fields: the reference and the transposition.
        Knob {
            key: "a4",
            label: "face.tonus.reference",
            c: (0.0, 0.0),
            r: 0.0,
            from: 0.0,
            ticks: 0,
            label_y: 0.0,
            avail: 106.0,
            ends: false,
            cell: (776.0, TUNER.1 + TUNER.3 - 61.0, 188.0, 24.0),
            value: field_well,
            pill: &a4_pill,
        },
    ]
}

/// The transposition's field, under the reference's.
fn trans_field() -> Knob {
    Knob {
        key: "trans",
        label: "fx.tonus.trans",
        cell: (776.0, TUNER.1 + TUNER.3 - 33.0, 188.0, 24.0),
        pill: &trans_pill,
        ..deck_knobs()[8]
    }
}

/// The face's knobs and fields, each with every gesture of the kit's cell.
fn knobs(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TonusInk,
    hits: &mut Hits,
) {
    hits.knobs.clear();
    let all = deck_knobs();
    for kn in all.iter().copied().chain(std::iter::once(trans_field())) {
        let r = m.r(kn.cell.0, kn.cell.1, kn.cell.2, kn.cell.3);
        hits.knobs.push((kn.key, r));
        match kn.key {
            "a4" => hits.a4 = r,
            "trans" => hits.trans = r,
            _ => {}
        }
        let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
            if kn.r > 0.0 {
                knob_cell(b, rect, s, st, l, p, m, &kn);
            } else {
                field_cell(b, rect, s, st, l, p, m, &kn);
            }
        };
        bd::knob(ui, s, host, kn.key, kn.pill, r, kn.value, &paint);
        // Speed and Amount at rest under the pointer say what they do, with their value.
        let tip = match kn.key {
            "speed" => Some("tonus.speed_tip"),
            "amount" => Some("tonus.amount_tip"),
            _ => None,
        };
        if let Some(tip) = tip {
            if ui.rect_contains_pointer(r) && !ui.input(|i| i.pointer.any_down()) {
                let v = host.spec().get(kn.key);
                hint::set(ui.ctx(), frame::tr(tip), Caps::PARAM, false, |b| {
                    (kn.pill)(v, b);
                    Ok(())
                });
            }
        }
    }
}

/// A knob's cell as the board draws it: its name, the soft knob, its readout in a well.
#[allow(clippy::too_many_arguments)]
fn knob_cell(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    p: &TonusInk,
    m: &Map,
    kn: &Knob,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let k = m.k;
    let (cx, cy) = kn.c;
    fit_caps(b, s, m, 11.5, p.label, 0.10, Src::Key(kn.label), kn.avail).put(
        b,
        s,
        m,
        (cx, kn.label_y),
        kn.avail + 20.0,
        Align2::CENTER_CENTER,
        Src::Key(kn.label),
    );
    soft(b, m, p, kn.c, kn.r, kl.value, kn.from, kn.ticks);
    if kn.ends {
        // Speed's scale is its two printed ends: Hard (0 ms) and Natural.
        for (v, key, dx, align) in [
            (0.0, "tonus.hard", -1.0, Align2::RIGHT_CENTER),
            (1.0, "face.tonus.natural", 1.0, Align2::LEFT_CENTER),
        ] {
            let e = part::at(pos2(cx, cy), kn.r + 12.0, part::ang(v));
            sans(11.0, p.scale, Weight::Regular).put(
                b,
                s,
                m,
                (e.x + dx, e.y + 9.0),
                70.0,
                align,
                Src::Key(key),
            );
        }
    }
    let c = m.p(cx, cy);
    if st.hovered || st.active {
        b.circle_stroke(c, (kn.r + 0.5) * k, k, with_alpha(p.acc, 0.55));
    }
    let wr = (kn.value)(rect, s);
    well(b, m, wr, p.well, p.well_edge, p);
    readout(b, s, m, wr, l.value, (p.ink, p.dim), None);
    bd::marks(b, c, (kn.r + 7.0) * k, s, st, l);
}

/// A tuner field's cell: its name at the left, its value in a recessed well at the right
/// (the value bright, its unit dimmed); dragged, wheeled or typed as a knob is.
#[allow(clippy::too_many_arguments)]
fn field_cell(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    p: &TonusInk,
    m: &Map,
    kn: &Knob,
) {
    let k = m.k;
    let (x, y, _, h) = kn.cell;
    fit_caps(b, s, m, 11.5, p.t_words, 0.08, Src::Key(kn.label), kn.avail).put(
        b,
        s,
        m,
        (x + 2.0, y + h * 0.5 + 4.5),
        kn.avail + 4.0,
        Align2::LEFT_CENTER,
        Src::Key(kn.label),
    );
    let wr = field_well(rect, s);
    well(b, m, wr, p.t_well, p.black, p);
    b.hline(
        wr.left() + 3.0 * k,
        wr.right() - 3.0 * k,
        wr.top() + 0.8 * k,
        k,
        with_alpha(p.black, 0.6),
    );
    if st.hovered || st.active {
        b.rrect_stroke(wr, 3.0 * k, k, with_alpha(p.acc, 0.6));
    }
    readout(b, s, m, wr, l.value, (p.t_value, p.t_scale), Some(48.0));
    if st.focused {
        crate::kit::focus_ring(b, wr, 3.0 * k, s);
    }
}

/// What does not move: the case, the deck's plate and its rules, the tuner's glass.
fn statics(b: &mut Brush, m: &Map, p: &TonusInk) {
    case(b, m, p);
    panel(b, m, p, DECK);
    let (_, y, _, h) = DECK;
    for x in [314.0, 520.0, 776.0] {
        b.vline(
            m.p(x, 0.0).x,
            m.p(0.0, y + 36.0).y,
            m.p(0.0, y + h - 14.0).y,
            m.k,
            with_alpha(p.black, 0.35),
        );
    }
    tuner_glass(b, m, p);
}

/// The deck's four titles, and Voice's caption over its two keys.
fn deck_words(b: &mut Brush, s: &Style, m: &Map, p: &TonusInk) {
    let y = DECK.1 + 24.0;
    for (x, w, key) in [
        (30.0, 268.0, "face.tonus.retune"),
        (330.0, 176.0, "face.tonus.expression"),
        (536.0, 226.0, "face.tonus.vibrato"),
        (790.0, 180.0, "face.tonus.voice"),
    ] {
        title(b, s, m, p, x, y, w, key);
    }
    fit_caps(
        b,
        s,
        m,
        11.5,
        p.label,
        0.10,
        Src::Key("fx.tonus.formant"),
        100.0,
    )
    .put(
        b,
        s,
        m,
        (790.0, DECK.1 + 50.0),
        110.0,
        Align2::LEFT_CENTER,
        Src::Key("fx.tonus.formant"),
    );
}

/// Everything the face draws and reaches, in `body`.
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
) {
    let m = Map::window(body);
    let time = ui.input(|i| i.time);
    let s = super::super::modfx::faced(s).scaled(m.k);
    let p = TonusPal::pick(&TONUS_ROOMS, &crate::kit::tokens::current());
    let ss = cantus_engine::fx::tonus::settings(host.spec());
    let h = st.header;
    let dt = if h.sample_rate > 0.0 && h.column_len > 0 {
        h.column_len as f32 / h.sample_rate
    } else {
        cantus_dsp::tonus::Tonus::new(48_000.0).column_len() as f32 / 48_000.0
    };
    let mut face = std::mem::take(&mut st.booth);
    face.take(st, dt, time);
    face.read(&h, &ss);
    let classes = super::graph::classes(st, &ss);
    with_brush(&ui.painter_at(body), |b| {
        let key = (body, p);
        if face.baked_for != Some(key) || !b.replay(&face.baked) {
            face.baked = b.record(|b| statics(b, &m, &p));
            face.baked_for = Some(key);
        }
        deck_words(b, &s, &m, &p);
        let reading = face.reading;
        tuner_now(b, &s, &m, &p, reading, &mut face.buf);
    });
    head(host, ui, &s, &m, &p, &ss, &mut face.hits);
    chart::chart_ui(host, ui, &s, &m, &p, &ss, classes, &mut face, dt, time);
    let tuner = m.r(TUNER.0, TUNER.1, TUNER.2, TUNER.3 - 76.0);
    face.hits.tuner = tuner;
    if ui.rect_contains_pointer(tuner) {
        hint::set_text(
            ui.ctx(),
            frame::tr("face.tonus.tuner"),
            frame::tr("face.tonus.tuner_tip"),
            Caps::NONE,
        );
    }
    knobs(host, ui, &s, &m, &p, &mut face.hits);
    let y = DECK.1;
    face.hits.formant = [
        lamp_key(
            host,
            ui,
            &s,
            &m,
            &p,
            (790.0, y + 60.0, 84.0, 28.0),
            ("formant", 1.0),
            "fx.tonus.formant.1",
            "face.tonus.formant_tip",
        ),
        lamp_key(
            host,
            ui,
            &s,
            &m,
            &p,
            (790.0, y + 94.0, 84.0, 28.0),
            ("formant", 0.0),
            "fx.tonus.formant.0",
            "face.tonus.formant_tip",
        ),
    ];
    face.now.reading = face.reading;
    st.booth = face;
}
