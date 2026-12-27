//! Impetus as **two knobs** (round 51, ADR 0190's way; the polished board
//! `docs/round51/polish/impetus-slate.png`, its sheet `impetus-build.md`): one dark glass
//! with two windows on one scale — a strike through the unit's own law, and the last three
//! seconds as the audio made them, in both what is added in lime and what is taken in violet
//! — the meters with Output beside it, and on the vinyl below two big chicken heads, Attack
//! and Sustain, each with the time that belongs to it, and between them what both share.
//!
//! Every reading is one frame's: the unit's telemetry, taken once ([`Knobs::hear`]) and drawn
//! by all the parts. Bypassed, or with no block played for a quarter of a second, the live
//! picture is at rest: nothing old is shown and no frame is asked for (ADR 0106); the test
//! hit stays, it needs no sound. The glass is in `impetus_glass.rs`, the controls in
//! `impetus_controls.rs`, their chicken heads in `impetus_heads.rs`, the two readings in
//! `impetus_hit.rs`.

use super::super::board::Map;
use super::super::board_parts::Pulse;
use super::super::host::FxHost;
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::{ImpetusInk, ImpetusPal, IMPETUS_ROOMS};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::{with_brush, Brush, Fill, Style};
use cantus_dsp::dynfx_meter::COL_COUNT;
use cantus_dsp::impetus::{tel, ImpetusSettings};
use egui::{vec2, Pos2, Rect};

#[path = "impetus_controls.rs"]
mod controls;
#[path = "impetus_glass.rs"]
mod glass;
#[path = "impetus_heads.rs"]
mod heads;
#[path = "impetus_hit.rs"]
pub mod hit;

pub use hit::{Hit, Reel};

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    pub attack: Rect,
    pub sustain: Rect,
    pub speed: Rect,
    pub length: Rect,
    pub bands: [Rect; 3],
    pub xover: Rect,
    pub out: Rect,
    pub key: Rect,
    /// The test hit's window, and the live one.
    pub hit: Rect,
    pub history: Rect,
    /// r51 (ADR 0195): the «Δ Listen to difference» key.
    pub delta: Rect,
    /// The plate the Δ key sits in (a test holds the key inside it).
    pub delta_box: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            attack: n,
            sustain: n,
            speed: n,
            length: n,
            bands: [n; 3],
            xover: n,
            out: n,
            key: n,
            hit: n,
            history: n,
            delta: n,
            delta_box: n,
        }
    }
}

/// What the unit says this frame; at rest, silence.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Now {
    /// The readings are of now: the unit plays, and is not bypassed.
    pub live: bool,
    /// The deepest boost and the deepest cut held about 50 ms, dB (both ≥ 0).
    pub most: f32,
    pub least: f32,
    /// The peaks in and out, dBFS.
    pub in_db: f32,
    pub out_db: f32,
    /// A key from another strip arrives.
    pub keyed: bool,
}

impl Default for Now {
    fn default() -> Self {
        Now {
            live: false,
            most: 0.0,
            least: 0.0,
            in_db: -120.0,
            out_db: -120.0,
            keyed: false,
        }
    }
}

/// The points the glass draws, kept so that no frame allocates them.
#[derive(Debug, Default)]
struct Lines {
    input: Vec<Pos2>,
    output: Vec<Pos2>,
    up: Vec<Pos2>,
    down: Vec<Pos2>,
}

/// What the two knobs remember between frames.
#[derive(Debug, Default)]
pub struct Knobs {
    pub hits: Hits,
    pub now: Now,
    pub reel: Reel,
    pub hit: Hit,
    /// The columns the live window shows: three seconds of them.
    span: usize,
    pulse: Pulse,
    lines: Lines,
    buf: String,
}

impl Knobs {
    /// Take this frame's telemetry at `t` (s): the readings and the new columns; everything
    /// at rest when the unit is `off` (bypassed) or plays no more. The test hit follows `is`.
    pub(super) fn hear(
        &mut self,
        tel: &[f32; 64],
        is: &ImpetusSettings,
        sr: f32,
        off: bool,
        t: f64,
    ) {
        self.hit.follow(is);
        self.span = Reel::span(sr);
        // The count of columns goes on while the unit is skipped in silence, too.
        let told = tel[tel::SAMPLE_RATE] > 0.0;
        let fresh = self.pulse.beat(told.then_some(tel[COL_COUNT]), t);
        if !fresh || off {
            self.reel.clear();
            self.now = Now::default();
            return;
        }
        self.reel.update(tel);
        self.now = Now {
            live: true,
            most: tel[tel::GAIN_MAX].max(0.0),
            least: tel[tel::GAIN_MIN].max(0.0),
            in_db: tel[tel::IN_PEAK],
            out_db: tel[tel::OUT_PEAK],
            keyed: tel[tel::KEYED] >= 0.5,
        };
    }

    /// Something of the picture still moves: frames wanted.
    pub fn live(&self) -> bool {
        let n = &self.now;
        let shown = |db: f32| db > controls::FLOOR_DB;
        // (A level of 1e-5 is less than half a point tall on the glass.)
        let (peak, reach) = self.reel.most(self.span);
        n.live
            && (peak > 1e-5
                || reach > 0.05
                || n.most > 0.05
                || n.least > 0.05
                || shown(n.in_db)
                || shown(n.out_db))
    }
}

/// Everything the two knobs draw and reach, in `body`.
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    is: &ImpetusSettings,
) {
    let m = Map::of(body);
    let s = super::super::modfx::body(s).scaled(m.k);
    let p = ImpetusPal::pick(&IMPETUS_ROOMS, &crate::kit::tokens::current());
    let knobs = &mut st.knobs;
    knobs.hits.hit = glass::hit_rect(&m);
    knobs.hits.history = glass::live_rect(&m);
    st.hit_rect = Some(knobs.hits.hit);
    st.display = Some(knobs.hits.history);
    with_brush(&ui.painter_at(body), |b| {
        // The vinyl: its pebbles lit from the upper left, their shade as deep as the board's.
        b.rect(b.snap_rect(body), Fill::Solid(p.vinyl0));
        let (light, deep) = if p.light {
            (p.white, 0.16)
        } else {
            (mix(p.vinyl1, p.white, 0.12), 0.42)
        };
        textures::lay(b, body, Tile::TolexFine, light, deep);
        glass::glass(b, &s, &m, &p, is, knobs);
    });
    controls::output(host, ui, &s, &m, &p, knobs);
    controls::heroes(host, ui, &s, &m, &p, is, &mut knobs.hits);
    let keyed = knobs.now.keyed;
    controls::middle(
        host,
        ui,
        &s,
        &m,
        &p,
        is,
        (&mut knobs.hits, &mut st.key),
        keyed,
    );
    st.key_field = knobs.hits.key.is_positive().then_some(knobs.hits.key);
}

/// An amplifier's olive plate, a fine printed line just inside its edge.
fn plate(b: &mut Brush, m: &Map, p: &ImpetusInk, (x, y, w, h): (f32, f32, f32, f32)) {
    let k = m.k;
    let r = m.r(x, y, w, h);
    let shadow = Fill::Solid(with_alpha(p.black, p.shade));
    b.rrect_soft(r.translate(vec2(0.0, 2.0 * k)), 6.0 * k, shadow, 5.0 * k);
    let foot = if p.light { 0.05 } else { 0.12 };
    let face = [
        (0.0, mix(p.plate, p.white, 0.055)),
        (0.25, p.plate),
        (1.0, mix(p.plate, p.black, foot)),
    ];
    b.rrect(r, 6.0 * k, Fill::Stops(&face));
    b.rrect_stroke(r, 6.0 * k, k, p.edge);
    let lip = with_alpha(p.white, if p.light { 0.9 } else { 0.11 });
    let top = r.top() + 1.2 * k;
    b.hline(r.left() + 6.0 * k, r.right() - 6.0 * k, top, k, lip);
    let line = mix(p.plate, p.scale, p.pin);
    b.rrect_stroke(r.shrink(5.5 * k), 3.5 * k, k, line);
}

#[cfg(test)]
#[path = "impetus_knobs_tests.rs"]
mod tests;
