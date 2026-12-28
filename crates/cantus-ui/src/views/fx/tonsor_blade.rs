//! Tonsor as **a blade** (round 51, ADR 0190's way; the polished board
//! `docs/round51/polish/tonsor-slate.png`, its sheet `tonsor-build.md`): the sound is the
//! picture. What comes in and what leaves, sample by sample, under a steel blade at the
//! ceiling whose handle you drag, with what it took off in red; under it how much it took
//! over the last five seconds; beside it the curve, the numbers and the meters; and on the
//! carbon below three printed boxes — Input, Shape, Output.
//!
//! Every reading is one frame's: the unit's telemetry and the analyser's pairs, taken once
//! ([`Blade::hear`], [`Wave::fill`]) and drawn by all the parts, so the number, the meter
//! and the strip's last column are the same cut. Bypassed, or with no block played for a
//! quarter of a second, the picture is at rest: nothing old is shown and no frame is asked
//! for (ADR 0106). The displays are in `tonsor_scope.rs`, the controls in
//! `tonsor_controls.rs`, their knobs in `tonsor_knobs.rs`.

use super::super::board::Map;
use super::super::board_parts::Pulse;
use super::super::dynfx::Rates;
use super::super::host::FxHost;
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::{TonsorInk, TonsorPal, TONSOR_ROOMS};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::{with_brush, Brush, Fill, Style};
use cantus_dsp::math::db_to_gain;
use cantus_dsp::tonsor::{tel, TonsorSettings};
use egui::{vec2, Rect};
use std::collections::VecDeque;

#[path = "tonsor_controls.rs"]
mod controls;
#[path = "tonsor_knobs.rs"]
mod knobs;
#[path = "tonsor_scope.rs"]
mod scope;

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    pub drive: Rect,
    pub knee: Rect,
    pub ceil: Rect,
    pub out: Rect,
    /// The gain match bat's nut.
    pub matched: Rect,
    /// The curve's three places, Hard, Soft, Analog: their words.
    pub curves: [Rect; 3],
    pub true_peak: Rect,
    /// The oversampling's column, 16× at its top.
    pub os: Rect,
    /// The ceiling's handle beside the scope.
    pub handle: Rect,
    /// The wave's plot.
    pub scope: Rect,
    /// The last five seconds' plot.
    pub strip: Rect,
    /// r51 (ADR 0195): the «Δ Listen to difference» key.
    pub delta: Rect,
    /// The card the Δ key sits in (a test holds the key inside it).
    pub delta_box: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            drive: n,
            knee: n,
            ceil: n,
            out: n,
            matched: n,
            curves: [n; 3],
            true_peak: n,
            os: n,
            handle: n,
            scope: n,
            strip: n,
            delta: n,
            delta_box: n,
        }
    }
}

// ---- the last five seconds ---------------------------------------------------------------

/// What was cut over the last five seconds, the largest per column. The columns are counted
/// by the unit's own samples ([`tel::SAMPLES`]), never by the screen's clock: they fill alike
/// at any frame rate, and through the count's wrap.
#[derive(Clone, Debug)]
pub struct Strip {
    cols: [f32; Strip::N],
    /// The newest column, counted from the first reading.
    head: i64,
    /// The samples counted since then, unwrapped.
    total: f64,
    last: Option<f32>,
}

impl Default for Strip {
    fn default() -> Self {
        Strip {
            cols: [0.0; Strip::N],
            head: 0,
            total: 0.0,
            last: None,
        }
    }
}

impl Strip {
    /// The columns across the strip, and how many a second takes: five seconds.
    pub const N: usize = 330;
    pub const PER_S: f64 = 66.0;
    /// The unit's sample count wraps here.
    const WRAP: f64 = 16_777_216.0;
    /// Columns skipped between two readings this close take the later one (a quarter of a
    /// second: the unit holds a cut about 50 ms, and no window draws slower). Past that — the
    /// editor was not drawn — a reading speaks only for the columns its hold covers.
    const BRIDGED: i64 = 17;
    const HELD: i64 = 4;

    /// The unit's reading: `samples` seen so far and the cut now, dB (≥ 0). The same count
    /// twice is one reading.
    pub fn push(&mut self, samples: f32, cut: f32, sr: f32) {
        if sr <= 0.0 || !samples.is_finite() {
            return;
        }
        let cut = if cut.is_finite() { cut.max(0.0) } else { 0.0 };
        let Some(last) = self.last else {
            *self = Strip {
                last: Some(samples),
                ..Strip::default()
            };
            self.cols[0] = cut;
            return;
        };
        let step = (f64::from(samples) - f64::from(last)).rem_euclid(Self::WRAP);
        if step == 0.0 {
            return;
        }
        self.last = Some(samples);
        self.total += step;
        let col = (self.total * Self::PER_S / f64::from(sr)) as i64;
        let fresh = col - self.head;
        if fresh < 0 {
            // Another sample rate: the count starts again.
            *self = Strip::default();
            self.push(samples, cut, sr);
            return;
        }
        if fresh == 0 {
            let at = Self::slot(col);
            self.cols[at] = self.cols[at].max(cut);
            return;
        }
        for c in (self.head + 1).max(col + 1 - Self::N as i64)..=col {
            let known = fresh <= Self::BRIDGED || col - c < Self::HELD;
            self.cols[Self::slot(c)] = if known { cut } else { 0.0 };
        }
        self.head = col;
    }

    fn slot(col: i64) -> usize {
        col.rem_euclid(Self::N as i64) as usize
    }

    /// The columns, the oldest first.
    pub fn iter(&self) -> impl Iterator<Item = f32> + '_ {
        (0..Self::N as i64).map(move |i| self.cols[Self::slot(self.head + 1 + i)])
    }

    /// The largest cut it holds, dB.
    pub fn max(&self) -> f32 {
        self.cols.iter().fold(0.0, |a, v| a.max(*v))
    }

    /// Its scale: the first of 3, 6, 12, 24 dB that holds the largest cut.
    pub fn range(&self) -> f32 {
        let most = self.max();
        [3.0, 6.0, 12.0]
            .into_iter()
            .find(|v| *v >= most)
            .unwrap_or(24.0)
    }

    fn clear(&mut self) {
        *self = Strip::default();
    }
}

// ---- the wave ----------------------------------------------------------------------------

/// Points across the scope, and the samples each stands for: 256 × 64 = the analyser's
/// 16 384 pairs, a third of a second at 48 kHz.
pub const WAVE: usize = 256;
pub const PER: usize = 64;

/// One point of the wave: the highest and the lowest of what reached the blade (after Drive)
/// and of what left it, in full scales. As they are: a wave that stays on one side of the
/// middle is drawn there.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Point {
    pub in_hi: f32,
    pub in_lo: f32,
    pub out_hi: f32,
    pub out_lo: f32,
}

impl Point {
    /// What was taken off, above the middle and below it: input minus output, as each side's
    /// body is drawn from the middle.
    pub fn taken(&self) -> (f32, f32) {
        (
            (self.in_hi.max(0.0) - self.out_hi.max(0.0)).max(0.0),
            (self.out_lo.min(0.0) - self.in_lo.min(0.0)).max(0.0),
        )
    }
}

/// The scope's points, the newest last: refilled each frame from the analyser's pairs, in
/// place.
#[derive(Clone, Debug)]
pub struct Wave {
    cols: [Point; WAVE],
    /// The first point drawn: the unit's latency leaves the oldest pairs with no output yet.
    from: usize,
}

impl Default for Wave {
    fn default() -> Self {
        Wave {
            cols: [Point::default(); WAVE],
            from: 0,
        }
    }
}

impl Wave {
    /// From the analyser's (input, output) pairs, oldest first: `latency` samples taken out
    /// of the output, `drive` applied to the input, `post` divided out of the output. With
    /// `delta` the unit plays what it took off (ADR 0195), so what left the blade is that
    /// added back to the input: the picture is the same.
    pub fn fill(
        &mut self,
        pairs: &VecDeque<(f32, f32)>,
        latency: usize,
        drive: f32,
        post: f32,
        delta: bool,
    ) {
        self.clear();
        let n = (pairs.len().saturating_sub(latency) / PER).min(WAVE);
        let inv = if post.abs() > 1e-6 { 1.0 / post } else { 1.0 };
        let sane = |v: f32| if v.is_finite() { v } else { 0.0 };
        // Output sample `o` heard input sample `o - latency`; the newest output is the last.
        let first = pairs.len() - n * PER;
        if pairs.len() >= WAVE * PER {
            self.from = WAVE - n;
        }
        for (c, col) in self.cols[WAVE - n..].iter_mut().enumerate() {
            let mut p = Point {
                in_hi: f32::MIN,
                in_lo: f32::MAX,
                out_hi: f32::MIN,
                out_lo: f32::MAX,
            };
            for j in 0..PER {
                let o = first + c * PER + j;
                let x = sane(pairs.get(o - latency).map_or(0.0, |v| v.0) * drive);
                let y = sane(pairs.get(o).map_or(0.0, |v| v.1) * inv);
                let y = if delta { y + x } else { y };
                p.in_hi = p.in_hi.max(x);
                p.in_lo = p.in_lo.min(x);
                p.out_hi = p.out_hi.max(y);
                p.out_lo = p.out_lo.min(y);
            }
            *col = p;
        }
    }

    /// The points, the oldest first.
    pub fn points(&self) -> &[Point; WAVE] {
        &self.cols
    }

    /// The first of them that is drawn.
    pub fn from(&self) -> usize {
        self.from.min(WAVE - 2)
    }

    /// The largest value it holds, in full scales.
    pub fn peak(&self) -> f32 {
        self.cols.iter().fold(0.0, |a, p| {
            a.max(p.in_hi.abs())
                .max(p.in_lo.abs())
                .max(p.out_hi.abs())
                .max(p.out_lo.abs())
        })
    }

    fn clear(&mut self) {
        *self = Wave::default();
    }
}

// ---- the frame's readings ----------------------------------------------------------------

/// What the unit says this frame; at rest, silence.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Now {
    /// The readings are of now: the unit plays, and is not bypassed.
    pub live: bool,
    /// What the blade takes off, dB: the curve's cut or the guard's, the larger.
    pub cut: f32,
    /// The share of samples changed over the last second, and the overs in it.
    pub share: f32,
    pub overs: f32,
    /// The true-peak guard's own cut, dB.
    pub guard: f32,
    /// The peaks at the blade (after Drive) and at the output, dBFS.
    pub in_db: f32,
    pub out_db: f32,
}

impl Default for Now {
    fn default() -> Self {
        Now {
            live: false,
            cut: 0.0,
            share: 0.0,
            overs: 0.0,
            guard: 0.0,
            in_db: -120.0,
            out_db: -120.0,
        }
    }
}

/// The ceiling's handle held: where the pointer took it (screen y) and the ceiling then, as
/// a gain.
#[derive(Copy, Clone, Debug)]
struct Grab {
    y: f32,
    gain: f32,
}

/// What the blade remembers between frames.
#[derive(Debug, Default)]
pub struct Blade {
    pub hits: Hits,
    pub strip: Strip,
    pub wave: Wave,
    pub now: Now,
    pulse: Pulse,
    grab: Option<Grab>,
    buf: String,
}

impl Blade {
    /// Take this frame's telemetry at `t` (s): the readings, and the strip's new columns;
    /// everything at rest when the unit is `off` (bypassed) or plays no more.
    pub(super) fn hear(&mut self, tel: &[f32; 64], rates: &Rates, sr: f32, off: bool, t: f64) {
        let told = tel[tel::SAMPLE_RATE] > 0.0;
        let fresh = self.pulse.beat(told.then_some(tel[tel::SAMPLES]), t);
        if !fresh || off {
            self.strip.clear();
            self.wave.clear();
            self.now = Now::default();
            return;
        }
        let guard = tel[tel::GUARD].max(0.0);
        let cut = tel[tel::REDUCTION].max(guard);
        self.strip.push(tel[tel::SAMPLES], cut, sr);
        let [(share, _), (_, overs), _] = rates.over(f64::from(sr), sr);
        self.now = Now {
            live: true,
            cut,
            share,
            overs,
            guard,
            in_db: tel[tel::IN_PEAK],
            out_db: tel[tel::OUT_PEAK],
        };
    }

    /// Something of the picture still moves, or is held: frames wanted.
    pub fn live(&self) -> bool {
        let n = &self.now;
        let shown = |db: f32| db > scope::FLOOR_DB;
        self.grab.is_some()
            || n.live
                && (self.wave.peak() > 1e-3
                    || self.strip.max() > 5e-3
                    || shown(n.in_db)
                    || shown(n.out_db)
                    || n.share > 0.0
                    || n.overs > 0.0)
    }
}

// ---- the board ---------------------------------------------------------------------------

/// The card the displays sit in.
const CARD: (f32, f32, f32, f32) = (16.0, 40.0, 968.0, 336.0);

/// Everything the blade draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    ts: &TonsorSettings,
    sr: f32,
) {
    let m = Map::of(body);
    let s = super::super::modfx::body(s).scaled(m.k);
    let p = TonsorPal::pick(&TONSOR_ROOMS, &crate::kit::tokens::current());
    let blade = &mut st.blade;
    if blade.now.live {
        let gain = |db: f32| if db == 0.0 { 1.0 } else { db_to_gain(db) };
        let back = if ts.match_gain { -ts.drive_db } else { 0.0 };
        blade.wave.fill(
            host.pairs(),
            tel[tel::LATENCY].max(0.0) as usize,
            gain(ts.drive_db),
            gain(ts.out_db + back),
            ts.delta,
        );
    }
    blade.hits.scope = scope::wave_rect(&m);
    blade.hits.strip = scope::strip_rect(&m);
    blade.hits.delta_box = m.r(CARD.0, CARD.1, CARD.2, CARD.3);
    st.transfer = Some(blade.hits.scope);
    with_brush(&ui.painter_at(body), |b| {
        ground(b, &m, &p, body);
        let Blade {
            wave,
            strip,
            now,
            buf,
            ..
        } = blade;
        scope::scope(b, &s, &m, &p, ts, wave, sr, buf);
        scope::strip(b, &s, &m, &p, strip, buf);
        scope::sheen(b, &m, &p);
        scope::curve(b, &s, &m, &p, ts, now, buf);
        scope::numbers(b, &s, &m, &p, now, buf);
        scope::meters(b, &s, &m, &p, now, buf);
    });
    controls::ceiling(host, ui, &s, &m, &p, ts, blade);
    controls::all(host, ui, &s, &m, &p, &mut blade.hits);
}

/// The carbon twill under a soft light from above, and the card on it.
fn ground(b: &mut Brush, m: &Map, p: &TonsorInk, body: Rect) {
    let k = m.k;
    // The weave: over its darkest thread, the brightest by as much as each thread has of it.
    b.rect(b.snap_rect(body), Fill::Solid(p.carbon3));
    textures::lay(b, body, Tile::Twill, p.carbon2, 1.0);
    let (up, down) = if p.light { (0.25, 0.05) } else { (0.05, 0.18) };
    let clear = with_alpha(p.black, 0.0);
    let light = [
        (0.0, with_alpha(p.white, up)),
        (0.5, clear),
        (1.0, with_alpha(p.black, down)),
    ];
    b.rect(b.snap_rect(body), Fill::Stops(&light));
    let r = m.r(CARD.0, CARD.1, CARD.2, CARD.3);
    let shadow = Fill::Solid(with_alpha(p.black, p.shade));
    b.rrect_soft(r.translate(vec2(0.0, 2.0 * k)), 7.0 * k, shadow, 5.0 * k);
    let foot = if p.light { 0.04 } else { 0.10 };
    let face = [
        (0.0, mix(p.card, p.white, 0.06)),
        (0.2, p.card),
        (1.0, mix(p.card, p.black, foot)),
    ];
    b.rrect(r, 7.0 * k, Fill::Stops(&face));
    b.rrect_stroke(r, 7.0 * k, k, p.edge);
    let lip = with_alpha(p.white, if p.light { 0.9 } else { 0.12 });
    let y = r.top() + 1.2 * k;
    b.hline(r.left() + 7.0 * k, r.right() - 7.0 * k, y, k, lip);
}

#[cfg(test)]
#[path = "tonsor_blade_tests.rs"]
mod tests;
