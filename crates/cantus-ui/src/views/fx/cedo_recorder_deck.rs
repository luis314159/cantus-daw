//! The recorder's deck (`cedo_recorder.rs`): the cards under the bed and every parameter on
//! them. In Tempo and MIDI one row — the cycle and the depth the two heroes — in three
//! cards; in Sidechain the key's filter and the envelope join them, two rows of smaller
//! knobs. The cells are the kit's (drag, wheel, keys, typing, reset, menu, learn,
//! modulation), drawn as the board draws them.

use super::super::board::{self as bd, Map};
use super::super::host::{FxHost, KeySource, KeyTarget};
use super::super::{controls, frame};
use super::recorder::{caps, mono, sans, signed, text_w, word, Hits, DECK};
use super::State;
use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::CedoInk;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State as KitState, Style};
use cantus_core::{Command, EffectSpec, TrackId};
use egui::{pos2, Align2, Rect, Sense};
use std::fmt::Write as _;

/// How a knob's value is written in its well.
#[derive(Copy, Clone, Debug)]
enum Say {
    /// `9.0 dB`, `−∞`'s `∞` at the depth's top.
    Depth,
    /// `+1.4 dB`, `−22.0 dB`.
    Db,
    /// `100 %`.
    Percent,
    Ms,
    Hz,
    Plain,
    /// One of these words.
    Words(&'static [&'static str]),
    /// The linear phase's floor: Auto or its hertz.
    Floor,
}

/// A knob of the deck: its cell's top and centre, its size, its well's width (board).
#[derive(Copy, Clone, Debug)]
struct Knob {
    key: &'static str,
    label: &'static str,
    cx: f32,
    top: f32,
    r: f32,
    ww: f32,
    /// Sidechain's smaller cell: its name nearer, its well lower.
    small: bool,
    say: Say,
    tip: &'static str,
}

const fn knob(
    key: &'static str,
    label: &'static str,
    (cx, top): (f32, f32),
    ww: f32,
    say: Say,
    tip: &'static str,
) -> Knob {
    Knob {
        key,
        label,
        cx,
        top,
        r: 22.0,
        ww,
        small: false,
        say,
        tip,
    }
}

const fn hero(k: Knob, r: f32) -> Knob {
    Knob { r, ..k }
}

/// The same knob in Sidechain's two rows.
const fn small(k: Knob, cx: f32, top: f32, ww: f32) -> Knob {
    Knob {
        cx,
        top,
        ww,
        r: 17.0,
        small: true,
        ..k
    }
}

impl Knob {
    /// Its centre's y and its well's top and height.
    fn cy(&self) -> f32 {
        self.top + if self.small { 22.0 } else { 30.0 } + self.r
    }

    fn well(&self) -> (f32, f32) {
        if self.small {
            (self.cy() + self.r + 9.0, 20.0)
        } else {
            (self.cy() + self.r + 13.0, 21.0)
        }
    }

    /// Its cell (board): from its name to its well's foot.
    fn rect(&self) -> (f32, f32, f32, f32) {
        let (wy, wh) = self.well();
        let y = self.top - 1.0;
        (self.cx - self.ww * 0.5, y, self.ww, wy + wh - y)
    }
}

const DIV: Say = Say::Words(super::DIVS);
const CYCLE: Knob = hero(
    knob(
        "div",
        "cedo.l.cycle",
        (332.0, 692.0),
        76.0,
        DIV,
        "face.cedo.tip.div",
    ),
    32.0,
);
const SWING: Knob = knob(
    "swing",
    "cedo.l.swing",
    (412.0, 692.0),
    58.0,
    Say::Percent,
    "face.cedo.tip.swing",
);
const EDGE: Knob = knob(
    "edge",
    "cedo.l.edge.short",
    (479.0, 692.0),
    60.0,
    Say::Ms,
    "face.cedo.tip.edge",
);
const VELOCITY: Knob = knob(
    "vel",
    "cedo.l.velocity",
    (412.0, 692.0),
    62.0,
    Say::Words(&["fx.cedo.vel.0", "face.cedo.vel_on"]),
    "face.cedo.tip.vel",
);
const BAND: Knob = knob(
    "band",
    "cedo.l.band",
    (571.0, 692.0),
    70.0,
    Say::Words(&["fx.cedo.band.0", "fx.cedo.band.1", "fx.cedo.band.2"]),
    "face.cedo.tip.band",
);
const CROSS: Knob = knob(
    "xhz",
    "cedo.l.crossover",
    (647.0, 692.0),
    68.0,
    Say::Hz,
    "face.cedo.tip.xhz",
);
const SPLIT: Knob = knob(
    "xover",
    "cedo.l.split",
    (741.0, 692.0),
    108.0,
    Say::Words(&["fx.cedo.xover.0", "fx.cedo.xover.1"]),
    "face.cedo.tip.xover",
);
const FLOOR: Knob = knob(
    "lfloor",
    "cedo.l.floor.short",
    (845.0, 692.0),
    88.0,
    Say::Floor,
    "face.cedo.tip.lfloor",
);
const DEPTH: Knob = hero(
    knob(
        "depth",
        "cedo.l.depth",
        (964.0, 692.0),
        76.0,
        Say::Depth,
        "face.cedo.tip.depth",
    ),
    32.0,
);
const LINK: Knob = knob(
    "link",
    "cedo.l.link",
    (1052.0, 692.0),
    66.0,
    Say::Percent,
    "face.cedo.tip.link",
);
const MIX: Knob = knob(
    "mix",
    "cedo.l.mix",
    (1123.0, 692.0),
    62.0,
    Say::Percent,
    "face.cedo.tip.mix",
);
const OUT: Knob = knob(
    "out",
    "cedo.l.output",
    (1193.0, 692.0),
    66.0,
    Say::Db,
    "face.cedo.tip.out",
);
const LISTEN: Knob = knob(
    "listen",
    "cedo.l.listen",
    (1273.0, 692.0),
    84.0,
    Say::Words(&["fx.cedo.listen.0", "fx.cedo.listen.1", "fx.cedo.listen.2"]),
    "face.cedo.tip.listen",
);

const TEMPO: &[Knob] = &[
    CYCLE, SWING, EDGE, BAND, CROSS, SPLIT, FLOOR, DEPTH, LINK, MIX, OUT, LISTEN,
];
const MIDI: &[Knob] = &[
    Knob {
        label: "face.cedo.length",
        tip: "face.cedo.tip.length",
        ..CYCLE
    },
    VELOCITY,
    EDGE,
    BAND,
    CROSS,
    SPLIT,
    FLOOR,
    DEPTH,
    LINK,
    MIX,
    OUT,
    LISTEN,
];

/// Sidechain's two rows.
const ROW: [f32; 2] = [682.0, 773.0];
const SIDECHAIN: &[Knob] = &[
    small(
        knob(
            "thr",
            "cedo.l.threshold",
            (0.0, 0.0),
            0.0,
            Say::Db,
            "face.cedo.tip.thr",
        ),
        318.0,
        ROW[0],
        72.0,
    ),
    small(
        knob(
            "look",
            "cedo.l.lookahead",
            (0.0, 0.0),
            0.0,
            Say::Ms,
            "face.cedo.tip.look",
        ),
        397.0,
        ROW[0],
        72.0,
    ),
    small(
        knob(
            "det",
            "cedo.l.detector",
            (0.0, 0.0),
            0.0,
            Say::Words(&["fx.cedo.det.0", "fx.cedo.det.1"]),
            "face.cedo.tip.det",
        ),
        318.0,
        ROW[1],
        72.0,
    ),
    small(
        knob(
            "rms",
            "cedo.l.rms",
            (0.0, 0.0),
            0.0,
            Say::Ms,
            "face.cedo.tip.rms",
        ),
        397.0,
        ROW[1],
        72.0,
    ),
    small(
        knob(
            "kfilt",
            "cedo.l.filter",
            (0.0, 0.0),
            0.0,
            Say::Words(&["fx.cedo.kfilt.0", "fx.cedo.kfilt.1", "fx.cedo.kfilt.2"]),
            "face.cedo.tip.kfilt",
        ),
        547.0,
        ROW[0],
        92.0,
    ),
    small(
        knob(
            "khz",
            "cedo.l.frequency",
            (0.0, 0.0),
            0.0,
            Say::Hz,
            "face.cedo.tip.khz",
        ),
        506.0,
        ROW[1],
        76.0,
    ),
    small(
        knob(
            "kq",
            "cedo.l.q",
            (0.0, 0.0),
            0.0,
            Say::Plain,
            "face.cedo.tip.kq",
        ),
        590.0,
        ROW[1],
        64.0,
    ),
    small(
        knob(
            "att",
            "cedo.l.attack",
            (0.0, 0.0),
            0.0,
            Say::Ms,
            "face.cedo.tip.att",
        ),
        688.0,
        ROW[0],
        70.0,
    ),
    small(
        knob(
            "hold",
            "cedo.l.hold",
            (0.0, 0.0),
            0.0,
            Say::Ms,
            "face.cedo.tip.hold",
        ),
        776.0,
        ROW[0],
        72.0,
    ),
    small(
        knob(
            "rel",
            "cedo.l.release",
            (0.0, 0.0),
            0.0,
            Say::Ms,
            "face.cedo.tip.rel",
        ),
        688.0,
        ROW[1],
        70.0,
    ),
    small(
        knob(
            "rshape",
            "face.cedo.rshape",
            (0.0, 0.0),
            0.0,
            Say::Words(&["fx.cedo.rshape.0", "fx.cedo.rshape.1", "fx.cedo.rshape.2"]),
            "face.cedo.tip.rshape",
        ),
        776.0,
        ROW[1],
        96.0,
    ),
    small(BAND, 903.0, ROW[0], 80.0),
    small(CROSS, 1011.0, ROW[0], 72.0),
    small(SPLIT, 903.0, ROW[1], 108.0),
    small(FLOOR, 1011.0, ROW[1], 88.0),
    Knob {
        cx: 1121.0,
        top: 710.0,
        r: 27.0,
        ww: 68.0,
        ..DEPTH
    },
    small(LINK, 1193.0, ROW[0], 62.0),
    small(MIX, 1274.0, ROW[0], 62.0),
    small(OUT, 1193.0, ROW[1], 62.0),
    small(LISTEN, 1274.0, ROW[1], 84.0),
];

fn knobs(trig: usize) -> &'static [Knob] {
    match trig {
        0 => SIDECHAIN,
        2 => MIDI,
        _ => TEMPO,
    }
}

/// The cards: their rect on the board, their name.
const WIDE: [(f32, f32, &str); 3] = [
    (16.0, 504.0, "cedo.card.trigger"),
    (528.0, 372.0, "cedo.card.band"),
    (908.0, 416.0, "cedo.card.output"),
];
const NARROW: [(f32, f32, &str); 5] = [
    (16.0, 430.0, "cedo.card.trigger"),
    (454.0, 184.0, "face.cedo.key_filter"),
    (646.0, 184.0, "cedo.card.envelope"),
    (838.0, 232.0, "cedo.card.band"),
    (1078.0, 246.0, "cedo.card.output"),
];

fn sheet(trig: usize) -> &'static [(f32, f32, &'static str)] {
    if trig == 0 {
        &NARROW
    } else {
        &WIDE
    }
}

/// The cards' rects under the bed for a trigger.
pub(super) fn cards(trig: usize) -> impl Iterator<Item = (f32, f32, f32, f32)> {
    let h = DECK.1 - DECK.0 - 20.0;
    sheet(trig)
        .iter()
        .map(move |(x, w, _)| (*x, DECK.0 + 10.0, *w, h))
}

// ---- the painters ----------------------------------------------------------------------

/// A card's name (`Plate::Stripe`): a bar in the accent, the name in spaced capitals, a
/// rule to `x + w`.
fn title(b: &mut Brush, s: &Style, m: &Map, p: &CedoInk, (x, y): (f32, f32), w: f32, key: &str) {
    let k = m.k;
    b.rrect(m.r(x, y - 11.0, 3.0, 13.0), k, Fill::Solid(p.acc));
    let tw = word(
        b,
        s,
        m,
        &caps(12.5, p.label, 0.14),
        (x + 10.0, y),
        Align2::LEFT_CENTER,
        Src::Key(key),
    );
    let x0 = x + 10.0 + tw + 10.0;
    if x0 < x + w {
        b.hline(
            m.p(x0, 0.0).x,
            m.p(x + w, 0.0).x,
            m.p(0.0, y - 4.0).y,
            k,
            mix(p.plate, p.label, 0.25),
        );
    }
}

/// The unit's arc knob (`KnobShape::Arc`): a full faint ring, the value's arc on it from
/// the default, the default's notch, a dark disc with a lit index.
#[allow(clippy::too_many_arguments)]
fn arc_knob(
    b: &mut Brush,
    m: &Map,
    p: &CedoInk,
    (cx, cy): (f32, f32),
    r: f32,
    (v, default): (f32, f32),
    st: KitState,
    small: bool,
) {
    let k = m.k;
    let c = m.p(cx, cy);
    b.circle_stroke(c, (r + 6.6) * k, 3.2 * k, p.track);
    if (v - default).abs() > 1e-3 {
        b.arc(
            c,
            (r + 5.0) * k,
            part::ang(v.min(default)),
            part::ang(v.max(default)),
            3.2 * k,
            p.acc,
            true,
        );
    }
    if default > 1e-3 && default < 1.0 - 1e-3 {
        let a = part::ang(default);
        let reach = if small { 7.0 } else { 9.0 };
        b.segment(
            part::at(c, (r + 1.5) * k, a),
            part::at(c, (r + reach) * k, a),
            1.8 * k,
            p.notch,
            false,
        );
    }
    part::round_shadow(b, c, r * k, 2.0 * k, p.black, 0.5);
    let lift = if st.hovered || st.active { 0.22 } else { 0.14 };
    b.circle(
        c,
        r * k,
        Fill::V(mix(p.body, p.white, lift), mix(p.body, p.black, 0.3)),
    );
    b.circle_stroke(c, (r - 0.05) * k, 1.3 * k, p.rim);
    let a = part::ang(v);
    b.segment(
        part::at(c, r * 0.25 * k, a),
        part::at(c, r * 0.82 * k, a),
        2.4 * k,
        p.white,
        false,
    );
}

/// A value in its sunken well at board `(x, y, w, h)`: the number in the mono and, dimmer
/// and a little apart, its unit, centred together.
fn well(b: &mut Brush, s: &Style, m: &Map, p: &CedoInk, at: (f32, f32, f32, f32), text: &str) {
    let (x, y, w, h) = at;
    let k = m.k;
    part::well(b, m.r(x, y, w, h), 3.0 * k, p.well, p.well_edge, p.white, k);
    let (num, unit) = bd::split(text);
    let base = y + h * 0.5 + 12.5 * 0.36;
    let value = mono(12.5, p.ink);
    if unit.is_empty() {
        word(
            b,
            s,
            m,
            &value,
            (x + w * 0.5, base),
            Align2::CENTER_CENTER,
            Src::Str(num),
        );
        return;
    }
    let small = sans(11.0, p.dim);
    let ctx = b.ctx().clone();
    let a = text_w(&ctx, s, m, &value, Src::Str(num));
    let z = text_w(&ctx, s, m, &small, Src::Str(unit));
    // The kit's own gap before a unit, as wide as the words where a small window rounds
    // them up.
    let gap = 3.5 * (m.tk / m.k).max(1.0);
    let x0 = x + (w - (a + gap + z)) * 0.5;
    word(
        b,
        s,
        m,
        &value,
        (x0, base),
        Align2::LEFT_CENTER,
        Src::Str(num),
    );
    word(
        b,
        s,
        m,
        &small,
        (x0 + a + gap, base),
        Align2::LEFT_CENTER,
        Src::Str(unit),
    );
}

/// The value well at the foot of a knob's cell, 21 or 20 board points tall (the kit types
/// the value there).
fn foot<const H: u32>(r: Rect, s: &Style) -> Rect {
    Rect::from_min_max(pos2(r.left(), r.bottom() - H as f32 * s.k), r.max)
}

fn write(say: Say, spec: &EffectSpec, v: f32, b: &mut String) {
    let _ = match say {
        Say::Depth if v >= cantus_dsp::cedo::DEPTH_INF => write!(b, "\u{221e}"),
        Say::Depth => write!(b, "{v:.1} dB"),
        Say::Db => {
            signed(v, b);
            write!(b, " dB")
        }
        Say::Percent => write!(b, "{:.0} %", v * 100.0),
        Say::Ms if v >= 100.0 => write!(b, "{v:.0} ms"),
        Say::Ms => write!(b, "{v:.1} ms"),
        Say::Hz if v >= 1_000.0 => write!(b, "{:.2} kHz", v / 1_000.0),
        Say::Hz => write!(b, "{v:.0} Hz"),
        Say::Plain => write!(b, "{v:.2}"),
        Say::Words(names) => {
            let i = (v.round().max(0.0) as usize).min(names.len() - 1);
            write!(b, "{}", frame::tr(names[i]))
        }
        Say::Floor => {
            use cantus_dsp::cedo::band::Floor;
            let f = Floor::from_index(v.round().max(0.0) as usize);
            if f == Floor::Auto {
                write!(b, "{}", frame::tr("cedo.floor.auto"))
            } else {
                let auto = cantus_engine::fx::cedo::settings(spec).auto_floor_hz;
                write!(b, "{:.0} Hz", f.hz(auto))
            }
        }
    };
}

/// The floor in force and what a linear split costs at it: `60 Hz · 36.8 ms`.
fn floor_note(spec: &EffectSpec, sr: f32) -> String {
    let mut s = cantus_engine::fx::cedo::settings(spec);
    s.band = cantus_dsp::cedo::band::Band::Lows;
    s.crossover = cantus_dsp::cedo::band::Crossover::LinearPhase;
    s.lookahead_ms = 0.0;
    let ms = cantus_dsp::cedo::latency_for(&s, sr) as f32 * 1_000.0 / sr.max(1.0);
    format!(
        "{:.0}\u{a0}Hz\u{a0}\u{b7}\u{a0}{ms:.1}\u{a0}ms",
        s.floor.hz(s.auto_floor_hz)
    )
}

// ---- the deck --------------------------------------------------------------------------

/// The deck's controls for the trigger in force.
#[allow(clippy::too_many_arguments)]
pub(super) fn show(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CedoInk,
    trig: usize,
    hits: &mut Hits,
) {
    let narrow = trig == 0;
    let spec = host.spec().clone();
    let sr = host.sample_rate().max(8_000.0);
    // The names' baseline, their left inside a card.
    let (name_y, pad) = if narrow { (672.0, 12.0) } else { (674.0, 16.0) };
    let col = 16.0 + pad;
    with_brush(ui.painter(), |b| {
        for &(x, w, key) in sheet(trig) {
            let rule = if key == "cedo.card.band" && narrow {
                // The floor's note stands at the rule's end here.
                0.0
            } else {
                w - 2.0 * pad
            };
            title(b, s, m, p, (x + pad, name_y), rule, key);
        }
        let sub = caps(11.0, p.dim, 0.12);
        let words = ["cedo.l.key", "cedo.l.follows", "cedo.l.notes"][trig];
        for (y, key) in [(700.0, "cedo.l.trigger"), (766.0, words)] {
            let at = (col, y);
            word(b, s, m, &sub, at, Align2::LEFT_CENTER, Src::Key(key));
        }
        if trig == 1 {
            word(
                b,
                s,
                m,
                &sans(12.5, p.label),
                (col, 788.0),
                Align2::LEFT_CENTER,
                Src::Key("cedo.follows_song"),
            );
        }
        // What a linear split costs at the floor in force.
        let note = floor_note(&spec, sr);
        let ink = mono(11.0, p.dim);
        let at = if narrow {
            (838.0 + 232.0 - pad, name_y)
        } else {
            (889.0, 830.0)
        };
        let w = word(b, s, m, &ink, at, Align2::RIGHT_CENTER, Src::Str(&note));
        if narrow {
            word(
                b,
                s,
                m,
                &sans(11.5, p.dim),
                (at.0 - w - 6.0, name_y),
                Align2::RIGHT_CENTER,
                Src::Key("face.cedo.floor"),
            );
        }
    });
    trigger(host, ui, s, m, p, trig, col, hits);
    hits.key = [None; 2];
    match trig {
        0 => key_source(host, st, ui, s, m, p, col, hits),
        2 => notes_source(host, st, ui, s, m, p, col),
        _ => st.source_field = None,
    }
    hits.knobs.clear();
    for kn in knobs(trig) {
        let r = cell(host, ui, s, m, p, kn);
        hits.knobs.push((kn.key, r));
    }
}

/// A knob on its parameter: the kit's cell with every gesture, one undo step each, its help
/// while pointed at. Returns its rect on screen.
fn cell(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CedoInk,
    kn: &Knob,
) -> Rect {
    let (x, y, w, h) = kn.rect();
    let r = m.r(x, y, w, h);
    let spec = host.spec().clone();
    let Some(info) = spec.param(kn.key) else {
        return r;
    };
    let v = spec.get(kn.key);
    let paint = |b: &mut Brush, _r: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        let Some(kl) = bd::look(l) else {
            return;
        };
        // A small knob's default tick reaches 15 points under its top: its name stands a
        // point higher, clear of it at 125 % too.
        let name = if kn.small { 9.0 } else { 10.0 };
        word(
            b,
            s,
            m,
            &sans(12.0, p.label),
            (kn.cx, kn.top + name),
            Align2::CENTER_CENTER,
            Src::Key(kn.label),
        );
        let cy = kn.cy();
        let at = (kn.cx, cy);
        arc_knob(b, m, p, at, kn.r, (kl.value, kl.default), st, kn.small);
        let (wy, wh) = kn.well();
        well(b, s, m, p, (kn.cx - kn.ww * 0.5, wy, kn.ww, wh), l.value);
        bd::marks(b, m.p(kn.cx, cy), (kn.r + 8.5) * m.k, s, st, l);
    };
    let pill = |v: f32, b: &mut String| write(kn.say, &spec, v, b);
    let mut c = bd::at(ui, r);
    let out = controls::Cell::param(info, v)
        .size(controls::Size::M)
        .format(&pill)
        .face(controls::Face {
            size: r.size() / s.k,
            value: if kn.small { foot::<20> } else { foot::<21> },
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
        hint::set_text(
            ui.ctx(),
            frame::tr(info.label_key),
            frame::tr(kn.tip),
            Caps::PARAM,
        );
    }
    r
}

/// A row of rocking keys (`SwitchShape::Rocker`) at board `(x, y)`, 28 tall: each as wide
/// as its share in `widths`, `chosen` pressed and lit. Returns the keys' responses.
#[allow(clippy::too_many_arguments)]
fn rocker<const N: usize>(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CedoInk,
    (x, y): (f32, f32),
    widths: [f32; N],
    labels: [&str; N],
    chosen: usize,
    id: &str,
    name: &str,
) -> [egui::Response; N] {
    let k = m.k;
    let h = 28.0;
    let lefts = std::array::from_fn::<f32, N, _>(|i| x + widths[..i].iter().sum::<f32>());
    let resps = std::array::from_fn(|i| {
        let r = m.r(lefts[i], y, widths[i], h);
        let resp = ui.interact(r, ui.id().with((id, i)), Sense::click());
        let word = labels[i];
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, i == chosen, word)
        });
        resp
    });
    let total: f32 = widths.iter().sum();
    with_brush(ui.painter(), |b| {
        let back = m.r(x - 2.0, y - 2.0, total + 4.0, h + 4.0);
        b.rrect(back, 5.0 * k, Fill::Solid(p.well));
        b.rrect_stroke(back, 5.0 * k, 0.8 * k, p.well_edge);
        for (i, resp) in resps.iter().enumerate() {
            let (kx, kw) = (lefts[i], widths[i]);
            let on = i == chosen;
            let st = KitState::of(resp, false);
            let r = m.r(kx + 1.0, y + 1.0, kw - 2.0, h - 2.0);
            let (fill, ink) = if on {
                (
                    Fill::V(mix(p.key_on, p.black, 0.12), p.key_on),
                    p.key_on_ink,
                )
            } else {
                let lift = if st.hovered { 0.24 } else { 0.12 };
                (
                    Fill::V(mix(p.key, p.white, lift), mix(p.key, p.black, 0.15)),
                    p.label,
                )
            };
            b.rrect(r, 3.0 * k, fill);
            if !on {
                b.hline(
                    m.p(kx + 4.0, 0.0).x,
                    m.p(kx + kw - 4.0, 0.0).x,
                    m.p(0.0, y + 2.0).y,
                    0.8 * k,
                    with_alpha(p.white, 0.15),
                );
            }
            let words = if on {
                bd::Words::new(12.0, ink).strong()
            } else {
                sans(12.0, ink)
            };
            word(
                b,
                s,
                m,
                &words,
                (kx + kw * 0.5, y + h * 0.5 + 12.0 * 0.36),
                Align2::CENTER_CENTER,
                Src::Str(labels[i]),
            );
            if st.focused {
                focus_ring(b, r, 3.0 * k, s);
            }
        }
    });
    for resp in &resps {
        if resp.hovered() {
            hint::set_text(ui.ctx(), name, frame::tr("face.cedo.tip.trig"), Caps::NONE);
        }
    }
    resps
}

/// The trigger's three keys: each sets it in one undo step; right-click learns it.
#[allow(clippy::too_many_arguments)]
fn trigger(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CedoInk,
    trig: usize,
    x: f32,
    hits: &mut Hits,
) {
    let name = frame::tr("fx.cedo.trig");
    let labels = super::TRIGGERS_WORDS.map(frame::tr);
    // The keys share the column; a longer word takes the width it needs.
    let total = if trig == 0 { 244.0 } else { 252.0 };
    let ctx = ui.ctx().clone();
    let strong = bd::Words::new(12.0, p.label).strong();
    let need = labels.map(|l| text_w(&ctx, s, m, &strong, Src::Str(l)) + 14.0);
    let even = total / 3.0;
    let widths = if need.iter().all(|w| *w <= even) {
        [even; 3]
    } else {
        let wide = need.iter().fold(0.0f32, |a, w| a.max(*w)).min(total * 0.5);
        need.map(|w| if w > even { wide } else { (total - wide) * 0.5 })
    };
    let resps = rocker(
        ui,
        s,
        m,
        p,
        (x, 708.0),
        widths,
        labels,
        trig,
        "cedo-trig",
        name,
    );
    for (i, resp) in resps.iter().enumerate() {
        hits.trigger[i] = Some(resp.rect);
        let learnt = controls::stepped_offer(ui, s, host, "trig", name, resp);
        if resp.clicked() && !learnt && i != trig {
            host.set("trig", i as f32, None);
        }
    }
}

/// A menu field at board `(x, 774)`, 26 tall: its text and ▾. Returns its rect and, while
/// it is open, where its list goes.
#[allow(clippy::too_many_arguments)]
fn field(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CedoInk,
    x: f32,
    w: f32,
    id: egui::Id,
    text: &str,
    tip: &'static str,
) -> (Rect, Option<controls::Anchor>) {
    let k = m.k;
    let (y, h) = (774.0, 26.0);
    let r = m.r(x, y, w, h);
    let resp = ui.interact(r, id, Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, frame::tr(tip)));
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
    if resp.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(open_id, open));
    }
    let st = KitState::of(&resp, open);
    with_brush(ui.painter(), |b| {
        part::well(b, r, 3.0 * k, p.well, p.well_edge, p.white, k);
        if st.hovered || open {
            b.rrect_stroke(r, 3.0 * k, k, with_alpha(p.acc, 0.8));
        }
        sans(12.0, p.ink).put(
            b,
            s,
            m,
            (x + 10.0, y + h * 0.5 + 12.0 * 0.36),
            w - 34.0,
            Align2::LEFT_CENTER,
            Src::Str(text),
        );
        let (tx, ty) = (x + w - 14.0, y + h * 0.5);
        b.polygon(
            &[
                m.p(tx - 4.5, ty - 2.0),
                m.p(tx + 4.5, ty - 2.0),
                m.p(tx, ty + 3.5),
            ],
            p.label,
        );
        if st.focused {
            focus_ring(b, r, 3.0 * k, s);
        }
    });
    if resp.hovered() {
        hint::set_text(ui.ctx(), frame::tr(tip), text, Caps::NONE);
    }
    let at = open.then(|| controls::Anchor {
        at: r.left_bottom(),
        field: r,
    });
    (r, at)
}

/// Whose sound ducks this strip: any strip of the desk in Cantus; the plug-in's sidechain
/// input, on or off, in another host.
#[allow(clippy::too_many_arguments)]
fn key_source(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CedoInk,
    x: f32,
    hits: &mut Hits,
) {
    st.source_field = None;
    // Held apart while its list borrows it; a change moves the host's revision, and the
    // face asks again.
    let held = st.key.take();
    match held.as_ref().and_then(|(_, k)| k.as_ref()) {
        Some(KeySource::Strips {
            current,
            label,
            options,
        }) => {
            let current = *current;
            let shown = if current.is_none() {
                frame::tr("cedo.key_none")
            } else {
                label.as_str()
            };
            let id = ui.id().with("cedo-key");
            let (r, at) = field(ui, s, m, p, x, 244.0, id, shown, "cedo.key_tip");
            st.source_field = Some(r);
            if let Some(at) = at {
                let mut items = vec![frame::radio(Src::Key("cedo.key_none"), current.is_none())];
                items.extend(
                    options
                        .iter()
                        .map(|(sid, text)| frame::radio(Src::Str(text), current == Some(*sid))),
                );
                if let Some(i) = controls::list(ui, s, id, at, 244.0, &items) {
                    let target = i.checked_sub(1).and_then(|i| options.get(i)).map(|o| o.0);
                    host.set_key_source(KeyTarget::Strip(target));
                }
            }
        }
        Some(KeySource::Switch(on)) => {
            let on = *on;
            let labels = [frame::tr("cedo.key.off"), frame::tr("face.cedo.key_in")];
            let name = frame::tr("cedo.key.sidechain");
            let widths = [92.0, 152.0];
            let at = (x, 774.0);
            let keys = rocker(
                ui,
                s,
                m,
                p,
                at,
                widths,
                labels,
                on as usize,
                "cedo-key",
                name,
            );
            for (i, resp) in keys.iter().enumerate() {
                hits.key[i] = Some(resp.rect);
                if resp.clicked() && (i == 1) != on {
                    host.set_key_source(KeyTarget::Switch(i == 1));
                }
            }
            st.source_field = Some(keys[0].rect.union(keys[1].rect));
        }
        None => {}
    }
    st.key = held;
}

/// In Cantus, the track whose notes fire the shape; in another host, where they come from.
#[allow(clippy::too_many_arguments)]
fn notes_source(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CedoInk,
    x: f32,
) {
    let Some((app, strip, effect)) = host.daw() else {
        st.source_field = None;
        with_brush(ui.painter(), |b| {
            word(
                b,
                s,
                m,
                &sans(12.5, p.label),
                (x, 788.0),
                Align2::LEFT_CENTER,
                Src::Key("face.cedo.notes_host"),
            );
        });
        return;
    };
    let current = app
        .project()
        .effect(strip, effect)
        .and_then(|e| e.midi_from);
    let name = current
        .and_then(|id| app.project().track(id))
        .map(|t| t.name.as_str())
        .filter(|n| !n.is_empty())
        .unwrap_or(frame::tr("cedo.notes_none"));
    let id = ui.id().with(("cedo-notes", effect.0));
    let (r, at) = field(ui, s, m, p, x, 252.0, id, name, "cedo.notes_tip");
    st.source_field = Some(r);
    let Some(at) = at else {
        return;
    };
    let tracks: Vec<(TrackId, String)> = app
        .project()
        .tracks
        .iter()
        .map(|t| (t.id, t.name.clone()))
        .collect();
    let mut items = vec![frame::radio(Src::Key("cedo.notes_none"), current.is_none())];
    items.extend(
        tracks
            .iter()
            .map(|(tid, n)| frame::radio(Src::Str(n), current == Some(*tid))),
    );
    if let Some(i) = controls::list(ui, s, id, at, 252.0, &items) {
        let source = i.checked_sub(1).map(|i| tracks[i].0);
        if source != current {
            app.exec(Command::SetEffectMidiSource {
                strip,
                effect,
                source,
            });
        }
    }
}
