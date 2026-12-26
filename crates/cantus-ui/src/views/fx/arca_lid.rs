//! Arca **under the lid** (round 51, seventh batch; ADR 0190's way; the approved board
//! `docs/round51/faces7/arca-A.png`, «Bajo la tapa»): the chassis seen with its lid off,
//! every part standing over the knobs that drive it. On its floor, in the order the signal
//! meets them, the preamp's valves over Gain, the tone stack's board over Bass, Middle and
//! Treble with what it passes above it, the inverter and the power valves over Presence and
//! Master, the rectifier over Sag beside the supply's needle, the transformers over Mix and
//! Output; the amps and the oversampling along the top. Under it the control plate in the
//! colourway's hammered enamel. On the right the cabinet itself, once and front on, with
//! the microphone on its cone.
//!
//! Six amps on one chassis: each has its own valves, bias, rectifier and tone stack, from
//! the models the DSP plays. A knob the amp has nothing for (the top boost's middle, the
//! clean amp's presence, all of the amp's with none chosen) stays usable, dim, and its help
//! says why. The enamel follows the theme; the two windows are dark in every room. At rest
//! the valves hold their heaters' light and the face asks for no frame (ADR 0192). The
//! chassis and cabinet of before stay as *Classic* in the ⋯ menu (`unit_views`:
//! `{"arca": "classic"}`).

use super::super::board::{self as bd, Map};
use super::super::host::FxHost;
use super::super::{controls, frame, modfx};
use super::display::Reading;
use super::lid_cab as cab;
use super::lid_chassis::{self as chassis, SECTIONS};
use super::lid_parts::{self as lp, caps, put, sans, strong, vwell, Ink, WELL_H};
use super::{words, State};
use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::hint::{self, Caps};
use crate::kit::text::Src;
use crate::kit::{with_brush, Baked, Brush, State as KitState, Style};
use cantus_core::EffectSpec;
use cantus_dsp::arca::AmpModel;
use egui::{pos2, vec2, Align2, Rect};

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1320.0, 740.0);

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    /// The amps' legends (none first) and the oversampling's keys.
    pub models: [Rect; 6],
    pub os: [Rect; 3],
    /// The knobs, by [`KNOBS`]' order.
    pub knobs: [Rect; 9],
    pub cab: cab::Hits,
}

impl Default for Hits {
    fn default() -> Self {
        Hits {
            models: [Rect::NOTHING; 6],
            os: [Rect::NOTHING; 3],
            knobs: [Rect::NOTHING; 9],
            cab: cab::Hits::default(),
        }
    }
}

/// What the face remembers between frames.
#[derive(Debug, Default)]
pub struct Lid {
    pub hits: Hits,
    /// What the tone stack passes, as drawn.
    pub curve: chassis::Curve,
    response: cab::Response,
    /// Everything without words that a gesture does not move, for what it was laid in.
    baked: Baked,
    baked_for: Option<(Rect, Ink, usize)>,
}

// ---- the plate -------------------------------------------------------------------------

/// The control plate (board).
const PLATE: (f32, f32, f32, f32) = (12.0, 508.0, 888.0, 200.0);
/// The pilot's end of the plate, left of the preamp: its middle.
const PILOT: f32 = 67.0;

/// A knob of the plate: its middle, its radius, its name and its help.
pub struct Knob {
    pub key: &'static str,
    label: &'static str,
    tip: &'static str,
    cx: f32,
    hero: bool,
}

const fn knob(key: &'static str, label: &'static str, tip: &'static str, cx: f32) -> Knob {
    Knob {
        key,
        label,
        tip,
        cx,
        hero: false,
    }
}

const fn hero(key: &'static str, label: &'static str, tip: &'static str, cx: f32) -> Knob {
    Knob {
        key,
        label,
        tip,
        cx,
        hero: true,
    }
}

/// The plate's knobs, left to right.
pub static KNOBS: [Knob; 9] = [
    hero("gain", "arca.l.gain", "face.arca.tip.gain", 200.0),
    knob("bass", "arca.l.bass", "face.arca.tip.bass", 316.0),
    knob("mid", "arca.l.middle", "face.arca.tip.mid", 392.0),
    knob("treble", "arca.l.treble", "face.arca.tip.treble", 468.0),
    knob(
        "presence",
        "arca.l.presence",
        "face.arca.tip.presence",
        552.0,
    ),
    hero("master", "arca.l.master", "face.arca.tip.master", 628.0),
    knob("sag", "arca.l.sag", "face.arca.tip.sag", 704.0),
    knob("mix", "arca.l.mix", "face.arca.tip.mix", 788.0),
    knob("out", "arca.l.output", "face.arca.tip.out", 858.0),
];

/// The knobs' names' baseline: clear of the tick a default draws over a knob.
const NAME_Y: f32 = 553.0;
/// The top of the knobs' wells: one row, under the large ones and the small.
const WELL_Y: f32 = 643.0;

impl Knob {
    fn r(&self) -> f32 {
        if self.hero {
            31.0
        } else {
            22.0
        }
    }

    fn cy(&self) -> f32 {
        if self.hero {
            600.0
        } else {
            604.0
        }
    }

    /// Its well's width.
    fn w(&self) -> f32 {
        if self.hero {
            66.0
        } else {
            60.0
        }
    }

    /// Its cell on the board: from its name to its well's foot.
    fn rect(&self) -> (f32, f32, f32, f32) {
        let half = if self.hero { 39.0 } else { 35.0 };
        let top = NAME_Y - 12.0;
        let foot = WELL_Y + WELL_H;
        (self.cx - half, top, 2.0 * half, foot - top)
    }

    /// Why nothing in `model` answers it (a locale key), when nothing does.
    fn idle(&self, model: Option<AmpModel>) -> Option<&'static str> {
        if matches!(self.key, "mix" | "out") {
            return None;
        }
        let Some(model) = model else {
            return Some("face.arca.tip.no_amp");
        };
        match self.key {
            "mid" if !chassis::has_middle(model) => Some("face.arca.tip.no_middle"),
            "presence" if !model.has_presence() => Some("face.arca.tip.no_presence"),
            _ => None,
        }
    }

    /// Its name and its help for `model`: the top boost's presence is a cut.
    fn words(&self, model: Option<AmpModel>) -> (&'static str, &'static str) {
        if self.key == "presence" && model.is_some_and(|m| m.has_cut()) {
            return ("arca.l.cut", "face.arca.tip.cut");
        }
        (self.label, self.idle(model).unwrap_or(self.tip))
    }

    fn pill(&self) -> &'static fn(f32, &mut String) {
        static PCT: fn(f32, &mut String) = modfx::pct_pill;
        static DB: fn(f32, &mut String) = modfx::db_pill;
        if self.key == "out" {
            &DB
        } else {
            &PCT
        }
    }
}

/// The well at the foot of a cell (its value is typed there).
fn well_fn<const W: u32>(r: Rect, s: &Style) -> Rect {
    let size = vec2(W as f32, WELL_H) * s.k;
    Rect::from_min_size(pos2(r.center().x - size.x * 0.5, r.bottom() - size.y), size)
}

/// A knob on its parameter: the kit's cell with every gesture, one undo step each; its help
/// while pointed at. Its rect on screen.
fn cell(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    i: &Ink,
    kn: &Knob,
    model: Option<AmpModel>,
) -> Rect {
    let (x, y, w, h) = kn.rect();
    let r = m.r(x, y, w, h);
    let spec = host.spec();
    let Some(info) = spec.param(kn.key) else {
        return r;
    };
    let v = spec.get(kn.key);
    let idle = kn.idle(model).is_some();
    let (label, tip) = kn.words(model);
    let paint = |b: &mut Brush, _: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        let Some(kl) = bd::look(l) else {
            return;
        };
        let ink = if idle { i.p.dim } else { i.p.label };
        let name = if kn.hero {
            strong(12.0, ink, 0.0)
        } else {
            sans(11.5, ink)
        };
        let mid = Align2::CENTER_CENTER;
        put(b, s, m, &name, (kn.cx, NAME_Y), mid, Src::Key(label));
        let c = m.p(kn.cx, kn.cy());
        let hot = st.hovered || st.active;
        let at = (kl.value, kl.default);
        lp::skirted(b, m, i, c, kn.r(), at, hot, idle);
        vwell(b, s, m, i, (kn.cx, WELL_Y), kn.w(), l.value, idle);
        bd::marks(b, c, (kn.r() + 9.0) * m.k, s, st, l);
    };
    let mut c = bd::at(ui, r);
    let out = controls::Cell::param(info, v)
        .size(controls::Size::M)
        .format(kn.pill())
        .face(controls::Face {
            size: r.size() / s.k,
            value: if kn.hero {
                well_fn::<66>
            } else {
                well_fn::<60>
            },
            paint: &paint,
        })
        .show_in(&mut c, s, host, kn.key);
    if let Some(v) = out.changed {
        host.set(kn.key, v, Some(kn.key));
    }
    if out.done {
        host.end_gesture();
    }
    if out.resp.hovered() && !out.resp.dragged() {
        // The top boost's knob answers to its own name.
        let cut = label == "arca.l.cut";
        let name = frame::tr(if cut { label } else { info.label_key });
        hint::set_text(ui.ctx(), name, frame::tr(tip), Caps::PARAM);
    }
    r
}

/// The plate without its words (baked): the enamel, its screws, its rules, the input jacks.
fn plate_lines(b: &mut Brush, m: &Map, i: &Ink) {
    let (k, p) = (m.k, &i.p);
    let (x, y, w, h) = PLATE;
    lp::enamel(b, m, i, m.r(x, y, w, h));
    for sx in [x + 8.0, x + w - 8.0] {
        for sy in [y + 8.0, y + h - 8.0] {
            part::screw(b, m.p(sx, sy), 3.4 * k, p.screw, p.white, p.black);
        }
    }
    for x in [
        126.0,
        SECTIONS[0].1 + 4.0,
        SECTIONS[1].1 + 4.0,
        SECTIONS[2].1 + 4.0,
    ] {
        let (a, z) = (m.p(x, y + 16.0), m.p(x, y + h - 16.0));
        b.vline(a.x, a.y, z.y, k, p.rule);
    }
    for dx in [-24.0, 24.0] {
        lp::jack(b, m, i, (PILOT + dx, y + 120.0));
    }
}

/// The plate's words and its pilot, lit with an amp chosen and breathing with its work.
fn plate_words(b: &mut Brush, s: &Style, m: &Map, i: &Ink, lit: f32) {
    let (p, y) = (&i.p, PLATE.1);
    let mid = Align2::CENTER_CENTER;
    lp::pilot(b, m, i, (PILOT, y + 44.0), lit);
    let name = strong(13.0, p.label, 0.0);
    let at = (PILOT, y + 80.0);
    put(b, s, m, &name, at, mid, Src::Key("arca.plate.name"));
    let word = caps(11.0, p.label, 0.08);
    for (dx, key) in [
        (-24.0, "arca.plate.input_high"),
        (24.0, "arca.plate.input_low"),
    ] {
        put(b, s, m, &word, (PILOT + dx, y + 146.0), mid, Src::Key(key));
    }
    let title = caps(12.0, p.label, 0.12);
    let names = [
        "arca.card.preamp",
        "arca.card.tone",
        "arca.card.power",
        "arca.card.output",
    ];
    for ((a, z), key) in SECTIONS.into_iter().zip(names) {
        put(
            b,
            s,
            m,
            &title,
            ((a + z) * 0.5, y + 24.0),
            mid,
            Src::Key(key),
        );
    }
}

// ---- the face --------------------------------------------------------------------------

/// Everything the face draws and reaches, in `body`.
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    now: &Reading,
) {
    let m = &Map::window_of(body, WINDOW.0, WINDOW.1);
    let s = &modfx::body(s).scaled(m.k);
    let i = &Ink::of(s);
    let dt = ui.input(|i| i.stable_dt).min(0.1);
    st.view.update(now, dt);

    // The amps and the oversampling answer first; what a click did is drawn this frame.
    let band = chassis::band_hits(ui.ctx(), s, m, i);
    chassis::band_edit(host, ui, s, &band);
    let sr = host.sample_rate();
    let spec: EffectSpec = host.spec().clone();
    let model = words::model(&spec);
    let choice = (spec.get("cab").round().max(0.0) as usize).min(6);

    let v = &st.view;
    let lid = &mut st.lid;
    with_brush(&ui.painter_at(body), |b| {
        let key = (body, *i, choice);
        if lid.baked_for != Some(key) || !b.replay(&lid.baked) {
            lid.baked = b.record(|b| {
                lp::case(b, i, body);
                let rect = |(x, y, w, h): (f32, f32, f32, f32)| m.r(x, y, w, h);
                lp::window(b, m, i, rect(chassis::CHASSIS));
                lp::window(b, m, i, rect(cab::PANEL));
                chassis::lines(b, m, i);
                plate_lines(b, m, i);
                cab::lines(b, m, i, choice);
            });
            lid.baked_for = Some(key);
        }
        let valves = model.map(|model| chassis::valves(model, v));
        // The valves' light lies on the chassis, under everything that stands on it.
        if let Some(valves) = &valves {
            chassis::glow(b, m, i, valves);
        }
        chassis::band(b, s, m, i, &spec, sr);
        chassis::facts(b, s, m, i, &spec);
        chassis::supply(b, s, m, i, v, model.is_some());
        match (model, &valves) {
            (Some(model), Some(valves)) => {
                chassis::tone_curve(b, s, m, i, &mut lid.curve, &spec, model);
                chassis::tone_board(b, m, i, &spec, model);
                chassis::stand(b, s, m, i, valves);
            }
            _ => chassis::cold(b, s, m, i),
        }
        chassis::transformers(b, m, i);
        chassis::stage_names(b, s, m, i, model.is_some());
        let lit = if model.is_some() {
            0.55 + 0.45 * v.effort()
        } else {
            0.0
        };
        plate_words(b, s, m, i, lit);
    });

    let mut knobs = [Rect::NOTHING; 9];
    for (at, kn) in knobs.iter_mut().zip(&KNOBS) {
        *at = cell(host, ui, s, m, i, kn, model);
    }
    let cab = cab::show(host, ui, s, m, i, &mut lid.response);
    lid.hits = Hits {
        models: band.0,
        os: band.1,
        knobs,
        cab,
    };
    let rect = |(x, y, w, h): (f32, f32, f32, f32)| m.r(x, y, w, h);
    st.display = Some(rect(chassis::CHASSIS));
    st.cabinet = Some(rect(cab::PANEL));
    // The valves light at once and cool slowly: frames until they are home.
    if st.view.moving() {
        ui.ctx().request_repaint();
    }
}
