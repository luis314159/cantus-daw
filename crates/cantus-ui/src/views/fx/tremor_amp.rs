//! Tremor as **an amplifier** (round 51, ADR 0190's way), polished on the approved board
//! `docs/round51/polish/tremor-slate.png` (`tools/design/r51polish/tremor.py`, build sheet
//! `tremor-build.md`).
//!
//! - **The chart** (`tremor_amp_chart.rs`): the level over two cycles on chart paper in a
//!   chrome window, on a scale in dB and in milliseconds, with a pen on each curve where the
//!   unit is now and how deep it dips at its own height in the margin.
//! - **The plate** (`tremor_amp_plate.rs`): engraved, with the mode on a pointer knob, the
//!   pilot jewel as bright as the level it lets through, the clock's rocker and the six shapes
//!   as keys; the rear plate under it for what is set less often.
//! - **The dials** (`tremor_amp_dials.rs`): Speed, Intensity, Stereo and Edge on the plate;
//!   Crossover, Swing, Start and Output on the rear one, each with its readout in a well.
//!
//! The curves follow from the parameters (`movement_at`, held to the DSP by the tests); the
//! pens and the jewel from the unit's telemetry, one reading for both. At rest, or bypassed,
//! there is no pen, the jewel is dark, and nothing asks for another frame (ADR 0192).
//!
//! The covering, the plate and the dials are the unit's in every theme (`skin::boards`'s
//! three rooms); the chart's paper stays paper.

use super::super::board::Map;
use super::super::host::FxHost;
use super::super::modfx;
use super::{movement_at, place_at};
use crate::kit::skin::boards::{TremorInk, TremorPal, TREMOR_ROOMS};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::{with_brush, Brush, Fill, Style};
use cantus_dsp::modfx_clock::tel;
use cantus_dsp::tremor::{Mode, TremorSettings};
use egui::{Pos2, Rect};

#[path = "tremor_amp_chart.rs"]
mod chart;
#[path = "tremor_amp_dials.rs"]
mod dials;
#[path = "tremor_amp_plate.rs"]
mod plate;

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    pub modes: [Rect; 3],
    pub selector: Rect,
    pub speed: Rect,
    pub depth: Rect,
    pub edge: Rect,
    pub spread: Rect,
    /// The rocker's halves: Free, Sync.
    pub clock: [Rect; 2],
    pub shapes: [Rect; 6],
    pub swing: Rect,
    pub start: Rect,
    pub xover: Rect,
    pub out: Rect,
    /// The chart's plot: two cycles across, silence to full up it.
    pub chart: Rect,
    /// The left pen's point, on its curve where the unit is now (infinite with no pen).
    pub head: Pos2,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            modes: [n; 3],
            selector: n,
            speed: n,
            depth: n,
            edge: n,
            spread: n,
            clock: [n; 2],
            shapes: [n; 6],
            swing: n,
            start: n,
            xover: n,
            out: n,
            chart: n,
            head: Pos2::new(f32::INFINITY, f32::INFINITY),
        }
    }
}

/// What the amplifier remembers between frames.
#[derive(Debug, Default)]
pub struct Amp {
    pub hits: Hits,
    /// Whether the engine speaks: the pens and the jewel are only drawn while it does.
    live: modfx::Live,
    curves: chart::Curves,
    /// Words with numbers are written here (no allocation once it has grown).
    buf: String,
}

impl Amp {
    /// Whether anything on the face moves with the sound (its window asks for the next frame).
    pub fn moving(&self) -> bool {
        self.live.moving()
    }

    /// Hold the reading `t` as now, for a picture with no engine.
    pub fn pin(&mut self, t: &[f32; 64]) {
        self.live.pin(t);
    }
}

/// What the unit says of itself now.
#[derive(Copy, Clone, Debug)]
struct Now {
    /// Where it is on the chart (0 … 2 cycles).
    place: f64,
    /// The left LFO's value, −1 … 1.
    lfo: f32,
    /// Whether it hears anything.
    sounds: bool,
}

/// Under this level (dB) at its input, the unit hears nothing: its pens are lifted.
const SILENT_DB: f32 = -120.0;

/// Everything the amplifier draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    ts: &TremorSettings,
) {
    let m = Map::of(body);
    // The unit's accent, never the theme's modulation hue (round 32), at the board's scale.
    let s = modfx::body(s).scaled(m.k);
    let p = TremorPal::pick(&TREMOR_ROOMS, &crate::kit::tokens::current());
    let amp = &mut st.amp;
    let clock = ui.input(|i| i.time);
    let shown = amp.live.take(tel, clock, host.bypassed() == Some(true));
    let (place, base) = place_at(ts, tel);
    let now = shown.then_some(Now {
        place,
        lfo: tel[tel::MOD_L],
        sounds: tel[tel::IN_PEAK] > SILENT_DB,
    });
    let base = if shown { base } else { 0.0 };
    // The song's tempo as the unit has it, or the host's while it rests.
    let bpm = if shown && tel[tel::TEMPO] > 0.0 {
        tel[tel::TEMPO]
    } else {
        (host.transport().ticks_per_second * 60.0 / cantus_core::PPQ as f64) as f32
    };
    amp.curves.lay(ts, base, &m);
    amp.hits.chart = chart::plot(&m);
    st.display = Some(amp.hits.chart);
    with_brush(&ui.painter_at(body), |b| {
        b.rect(b.snap_rect(body), Fill::Solid(p.tolex0));
        // The tile's shade is black: as deep as the board's own (a third on the dark covering,
        // an eighth on Paper's).
        let a = if p.light { 0.18 } else { 0.4 };
        textures::lay(b, body, Tile::TolexFine, p.tolex1, a);
        amp.hits.head = chart::window(b, &s, &m, &p, ts, now, bpm, &amp.curves, &mut amp.buf);
        plate::plates(b, &s, &m, &p, ts, now, bpm, &mut amp.buf);
    });
    plate::modes(host, ui, &s, &m, &p, ts, &mut amp.hits);
    plate::clock(host, ui, &s, &m, &p, &mut amp.hits);
    plate::shapes(host, ui, &s, &m, &p, &mut amp.hits);
    dials::dials(host, ui, &s, &m, &p, ts, &mut amp.hits);
}

/// How bright Night's lamps glow: 0 in the other rooms … 1.
fn bloom(p: &TremorInk) -> f32 {
    (p.glow / 2.2).clamp(0.0, 1.0)
}

/// The song's clock drives the LFO.
fn synced(ts: &TremorSettings) -> bool {
    matches!(ts.lfo.rate, cantus_dsp::modfx_lfo::Rate::Beats(_))
}
