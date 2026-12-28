//! Loquax as **the seam** (round 51, sixth batch; ADR 0190's way; the approved board
//! `docs/round51/faces6/loquax-A.png`, «La costura»): one phosphor glass split by a seam,
//! and the seam is the frequency axis — above it what each band says now (the vocoded
//! output, green cells lit from the seam up, the peak held), the band levels as short bars
//! to draw across the columns and the formant's ticks along the top; below it, mirrored,
//! what the carrier gives each band (violet). At the left the object the voice speaks into
//! rises from the seam into the voice's half with its needle and lamps (Consonant, Hold);
//! the carrier hangs below it — the robot's note on a small keyboard, its needle and lamp.
//! The deck follows the seam in four brushed plates: the voice (Followers, Character with
//! Formant the hero, Consonants), the carrier (where it comes from, who speaks and how much
//! passes through, the oscillators with one drawn cycle of their wave), its voices (Unison,
//! Envelope, Robot) and the bank (Bands, Slope, Output with Mix the second hero); every
//! control of the cards before it, the carrier's in violet, the voice's in green.
//!
//! The output's cells, the needles and the lamps are the engine's telemetry through
//! today's [`super::display::View`]; the carrier's share of each band is the face's own
//! reading of the settings (`costura_glass::carrier`). When the frames stop the picture
//! settles and the face asks for no frame (ADR 0106). The cards of before stay as
//! *Classic* in the ⋯ menu (`unit_views`: `{"loquax": "classic"}`).

use super::super::board::Map;
use super::super::host::FxHost;
use super::super::modfx;
use super::costura_glass as glass;
pub use super::costura_glass::{Drawn, GLASS};
use super::costura_parts::{self as parts, kn, Kn, Rk, BLACK, WHITE};
use super::display::{Reading, View};
use super::State;
use crate::kit::color::mix;
use crate::kit::skin::boards::{LoquaxInk, LoquaxPal, LOQUAX_ROOMS};
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, Style};
use cantus_core::EffectSpec;
use cantus_engine::fx::loquax::SHOWN;
use egui::{Pos2, Rect};

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1340.0, 900.0);

/// The deck's knobs, plate by plate (the board's `deck`): the voice's, the carrier's, its
/// voices', the bank's.
const KNOBS: [Kn; 30] = [
    // Followers, Character (Formant the hero), Consonants.
    kn("att", "loquax.l.attack", 62.0, 464.0, 19.0, 34.0, false),
    kn("rel", "loquax.l.release", 138.0, 464.0, 19.0, 36.0, false),
    kn(
        "formant",
        "loquax.l.formant",
        70.0,
        608.0,
        27.0,
        40.0,
        false,
    ),
    kn("bshift", "loquax.l.shift", 144.0, 616.0, 19.0, 31.0, false),
    kn(
        "tilt",
        "loquax.l.tilt.short",
        208.0,
        616.0,
        19.0,
        31.0,
        false,
    ),
    kn("flat", "loquax.l.flatten", 272.0, 616.0, 19.0, 31.0, false),
    kn("spread", "loquax.l.spread", 336.0, 616.0, 19.0, 31.0, false),
    kn("sib", "loquax.l.sibilance", 56.0, 758.0, 19.0, 31.0, false),
    kn("sibhz", "loquax.l.corner", 120.0, 758.0, 19.0, 31.0, false),
    kn("unv", "loquax.l.noise", 338.0, 758.0, 19.0, 34.0, false),
    // Who speaks (Through), the oscillators.
    kn("cpass", "loquax.l.through", 654.0, 554.0, 19.0, 40.0, true),
    kn("saw", "loquax.l.saw", 424.0, 712.0, 19.0, 31.0, true),
    kn("pulse", "loquax.l.pulse", 487.0, 712.0, 19.0, 31.0, true),
    kn(
        "pw",
        "loquax.l.pulsewidth.short",
        550.0,
        712.0,
        19.0,
        31.0,
        true,
    ),
    kn("noise", "loquax.l.noise", 613.0, 712.0, 19.0, 31.0, true),
    kn("oct", "loquax.l.octave", 676.0, 712.0, 19.0, 31.0, true),
    // Unison, Envelope, Robot.
    kn("uni", "loquax.l.copies", 778.0, 464.0, 19.0, 40.0, true),
    kn("detune", "loquax.l.detune", 872.0, 464.0, 19.0, 40.0, true),
    kn("uspread", "loquax.l.spread", 966.0, 464.0, 19.0, 40.0, true),
    kn("satt", "loquax.l.attack", 778.0, 608.0, 19.0, 40.0, true),
    kn("srel", "loquax.l.release", 872.0, 608.0, 19.0, 40.0, true),
    kn("slevel", "loquax.l.level", 966.0, 608.0, 19.0, 40.0, true),
    // Gate's well 20 from its plate's edge, as the others stand.
    kn("rnote", "loquax.l.note", 898.0, 758.0, 19.0, 32.0, true),
    kn("rgate", "loquax.l.gate", 966.0, 758.0, 19.0, 34.0, true),
    // Bands, Output (Mix the second hero).
    kn("bands", "loquax.l.bands", 1072.0, 464.0, 19.0, 33.0, false),
    kn("lo", "loquax.l.lowest", 1140.0, 464.0, 19.0, 34.0, false),
    kn("hi", "loquax.l.highest", 1212.0, 464.0, 19.0, 36.0, false),
    kn("width", "loquax.l.width", 1280.0, 464.0, 19.0, 32.0, false),
    kn("mix", "loquax.l.mix", 1110.0, 726.0, 30.0, 50.0, false),
    kn("out", "loquax.l.output", 1242.0, 738.0, 19.0, 40.0, false),
];

/// The deck's rockers: Hold, When, Carrier, Who speaks, Robot, Slope.
const ROCKERS: [Rk; 6] = [
    Rk {
        key: "hold",
        words: &["loquax.s.off", "loquax.s.on"],
        x: 200.0,
        y: 494.0,
        w: 160.0,
        h: 28.0,
        size: 12.0,
        violet: false,
    },
    Rk {
        key: "sibgate",
        words: &["loquax.s.always", "loquax.s.consonants"],
        x: 162.0,
        y: 786.0,
        w: 136.0,
        h: 28.0,
        size: 11.5,
        violet: false,
    },
    Rk {
        key: "src",
        words: &["loquax.s.sidechain", "loquax.s.synth", "loquax.s.both"],
        x: 398.0,
        y: 472.0,
        w: 306.0,
        h: 30.0,
        size: 12.0,
        violet: true,
    },
    Rk {
        key: "swap",
        words: &["loquax.s.track", "loquax.s.key"],
        x: 398.0,
        y: 580.0,
        w: 196.0,
        h: 30.0,
        size: 12.0,
        violet: true,
    },
    Rk {
        key: "robot",
        words: &["loquax.s.off", "loquax.s.on"],
        x: 736.0,
        y: 778.0,
        w: 112.0,
        h: 30.0,
        size: 12.0,
        violet: true,
    },
    Rk {
        key: "order",
        words: &["loquax.s.order4", "loquax.s.order6", "loquax.s.order8"],
        x: 1040.0,
        y: 622.0,
        w: 272.0,
        h: 30.0,
        size: 12.0,
        violet: false,
    },
];

/// The deck's knobs' keys, in [`Hits::knobs`]'s order.
pub fn knob_keys() -> impl Iterator<Item = &'static str> {
    KNOBS.iter().map(|k| k.key)
}

/// The deck's rockers' keys and their faces' words, in [`Hits::rockers`]'s order.
pub fn rockers() -> impl Iterator<Item = (&'static str, &'static [&'static str])> {
    ROCKERS.iter().map(|r| (r.key, r.words))
}

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    /// The glass inside its bezel, and the band levels' lane on it.
    pub glass: Rect,
    pub lane: Rect,
    /// The knobs, in [`knob_keys`]'s order.
    pub knobs: [Rect; 30],
    /// The rockers' faces, in [`rockers`]'s order (a two-face rocker's third is nothing).
    pub rockers: [[Rect; 3]; 6],
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            glass: n,
            lane: n,
            knobs: [n; 30],
            rockers: [[n; 3]; 6],
        }
    }
}

impl Hits {
    /// The knob on `key`.
    pub fn knob(&self, key: &str) -> Option<Rect> {
        KNOBS
            .iter()
            .position(|k| k.key == key)
            .map(|i| self.knobs[i])
    }

    /// Face `i` of the rocker on `key`.
    pub fn rocker(&self, key: &str, i: usize) -> Option<Rect> {
        let j = ROCKERS.iter().position(|r| r.key == key)?;
        self.rockers[j].get(i).copied().filter(|r| r.is_positive())
    }
}

/// What the seam remembers between frames.
#[derive(Debug, Default)]
pub struct Costura {
    pub hits: Hits,
    /// What the glass drew last frame.
    pub drawn: Drawn,
    /// Where the pointer was last frame while drawing the band levels.
    drawing: Option<Pos2>,
    /// Last frame's telemetry (the bands' levels, the voice's and the carrier's), to tell
    /// a picture that moves from one that holds.
    last_out: [f32; SHOWN],
    last_db: [f32; 2],
    /// The picture moved this frame (the face asks for the next).
    live: bool,
}

impl Costura {
    /// The picture still moves: the telemetry changed, or the cells, the peaks and the
    /// needles still fall toward it.
    pub fn live(&self) -> bool {
        self.live
    }

    fn settle(&mut self, r: &Reading, view: &View) -> bool {
        let changed = r.seen
            && (r
                .out_db
                .iter()
                .zip(self.last_out.iter())
                .any(|(a, b)| (a - b).abs() > 0.05)
                || (r.modulator_db - self.last_db[0]).abs() > 0.05
                || (r.carrier_db - self.last_db[1]).abs() > 0.05);
        self.last_out = r.out_db;
        self.last_db = [r.modulator_db, r.carrier_db];
        let share = |db: f32| ((db + 72.0) / 72.0).clamp(0.0, 1.0);
        let swing = |db: f32| {
            if r.seen {
                ((db + 40.0) / 40.0).clamp(0.0, 1.0)
            } else {
                0.0
            }
        };
        // With no frames the cells are not drawn (the view keeps its last numbers).
        let falling = r.seen
            && (0..SHOWN).any(|g| {
                let to = share(r.out_db[g]);
                (view.lit[g] - to).abs() > 1e-3 || view.peak[g] > to + 1e-3
            });
        let swinging = (view.needle[0] - swing(r.modulator_db)).abs() > 1e-3
            || (view.needle[1] - swing(r.carrier_db)).abs() > 1e-3;
        changed || falling || swinging
    }
}

/// Everything the seam draws and reaches, in `body`.
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
) {
    let m = Map::window_of(body, WINDOW.0, WINDOW.1);
    let s = modfx::body(s).scaled(m.k);
    // The room from the theme as installed (the style a unit's frame hands its body may
    // carry a display's ground).
    let p = LoquaxPal::pick(&LOQUAX_ROOMS, &crate::kit::tokens::current());
    let reading = Reading::of(tel);
    let dt = ui.input(|i| i.stable_dt).min(0.1);
    st.view.update(&reading, dt);
    st.display = Some(body);
    with_brush(&ui.painter_at(body), |b| {
        background(b, &m, &p, body);
        printed(b, &s, &m, &p);
    });
    // The band levels' lane first, then the deck's controls, so this frame draws what they
    // set.
    let mut hits = Hits {
        glass: m.r(GLASS.0, GLASS.1, GLASS.2, GLASS.3),
        lane: glass::draw_levels(host, ui, &m, &mut st.costura.drawing),
        ..Hits::default()
    };
    st.view.plot = Some(hits.lane);
    for (slot, kn) in hits.knobs.iter_mut().zip(KNOBS.iter()) {
        *slot = parts::cell(host, ui, &s, &m, &p, kn);
    }
    for (slot, rk) in hits.rockers.iter_mut().zip(ROCKERS.iter()) {
        parts::rocker(host, ui, &s, &m, &p, rk, slot);
    }
    // The glass, from what the controls set.
    let spec = host.spec();
    let now = glass::Now {
        reading: &reading,
        view: &st.view,
        spec,
    };
    let mut drawn = Drawn::default();
    with_brush(&ui.painter_at(body), |b| {
        glass::bezel(b, &m, &p);
        let note = glass::left_column(b, &s, &m, &p, &now);
        drawn = glass::bank(b, &s, &m, &p, &now);
        drawn.note = note;
        wave(b, &m, &p, spec);
    });
    st.costura.hits = hits;
    st.costura.drawn = drawn;
    let live = st.costura.settle(&reading, &st.view);
    st.costura.live = live;
    if live {
        ui.ctx().request_repaint();
    }
}

/// The case round the instrument and the deck's four brushed plates.
fn background(b: &mut Brush, m: &Map, p: &LoquaxInk, body: Rect) {
    b.rect(
        b.snap_rect(body),
        Fill::V(mix(p.case, WHITE, 0.04), mix(p.case, BLACK, 0.10)),
    );
    for (x, w) in PLATES {
        parts::plate(b, m, p, (x, DECK.0, w, DECK.1 - DECK.0));
    }
}

/// The deck's plates: their x and width (board), and the deck's top and foot.
const PLATES: [(f32, f32); 4] = [
    (16.0, 362.0),
    (386.0, 330.0),
    (724.0, 296.0),
    (1028.0, 296.0),
];
const DECK: (f32, f32) = (432.0, 870.0);

/// The sections' engraved names: key, where (board), the rule's reach, the carrier's.
const HEADINGS: [(&str, f32, f32, f32, bool); 12] = [
    ("loquax.card.follow", 28.0, 456.0, 338.0, false),
    ("loquax.card.character", 28.0, 600.0, 338.0, false),
    ("loquax.card.consonants", 28.0, 750.0, 338.0, false),
    ("loquax.card.carrier", 398.0, 456.0, 306.0, true),
    ("loquax.l.roles", 398.0, 546.0, 306.0, true),
    ("loquax.card.oscillators", 398.0, 690.0, 306.0, true),
    ("loquax.card.unison", 736.0, 456.0, 272.0, true),
    ("loquax.card.envelope", 736.0, 600.0, 272.0, true),
    ("loquax.card.robot", 736.0, 750.0, 272.0, true),
    ("loquax.card.bands", 1040.0, 456.0, 272.0, false),
    ("loquax.l.slope", 1040.0, 600.0, 272.0, false),
    ("loquax.card.output", 1040.0, 700.0, 272.0, false),
];

/// What is printed on the plates and does not move: the sections' names and rules, the
/// rockers' small captions.
fn printed(b: &mut Brush, s: &Style, m: &Map, p: &LoquaxInk) {
    for (key, x, y, w, violet) in HEADINGS {
        let bar = if violet { p.vk } else { p.acc };
        parts::heading(b, s, m, p, (x, y), w, Src::Key(key), bar);
    }
    parts::sub(b, s, m, p, (200.0, 484.0), 160.0, Src::Key("loquax.l.hold"));
    parts::sub(b, s, m, p, (162.0, 776.0), 136.0, Src::Key("loquax.l.when"));
}

/// The oscillators' wave: two cycles of their mix (the saw, the pulse at its width, the
/// noise) in a strip of glass under their knobs, drawn from the settings.
fn wave(b: &mut Brush, m: &Map, p: &LoquaxInk, spec: &EffectSpec) {
    let k = m.k;
    let (wy, x0, x1) = (838.0, 410.0, 692.0);
    let strip = m.r(x0 - 8.0, wy - 24.0, x1 - x0 + 16.0, 42.0);
    b.rrect(strip, 4.0 * k, Fill::Solid(p.glass));
    b.rrect_stroke(strip, 4.0 * k, k, p.g_grid);
    let (saw, pulse, pw, noise) = (
        spec.get("saw"),
        spec.get("pulse"),
        spec.get("pw"),
        spec.get("noise"),
    );
    let scale = (saw + pulse + noise).max(1.0);
    const N: usize = 142;
    let mut pts = [Pos2::ZERO; N];
    // A fixed noise (an LCG from one seed): the strip holds still.
    let mut seed: u32 = 3;
    for (i, q) in pts.iter_mut().enumerate() {
        let t = i as f32 / (N - 1) as f32;
        let ph = (t * 2.0).fract();
        seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let r = (seed >> 8) as f32 / (1u32 << 24) as f32 * 2.0 - 1.0;
        let sq = if ph < pw { 1.0 } else { -1.0 };
        let v = (saw * (1.0 - 2.0 * ph) + pulse * sq + noise * r) / scale;
        *q = m.p(x0 + (x1 - x0) * t, wy - 3.0 - v * 14.0);
    }
    b.polyline(&pts, 1.4 * k, p.vio);
}
