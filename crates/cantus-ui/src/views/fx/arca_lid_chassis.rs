//! The chassis of Arca's face of round 51 ([`super::lid`]), its lid off: the amps as lit
//! legends and the oversampling along the top, the amp's facts on the chassis's own label,
//! the supply's needle; on the floor, each part over the knobs it answers to, the preamp's
//! valves, the tone stack's board with what it passes over it, the inverter, the power
//! valves and the rectifier, the transformers.
//!
//! Everything it shows is the model's or the engine's: the valves, their number and the
//! facts are [`words::character`]'s, the curve is the model's own network solved at the
//! knobs (`Tone::gain_db`), the glow, the bars and the needle the telemetry as
//! [`View`] eases it. Nothing reports how hard the rectifier works, so it has no bar.

use super::super::board::Map;
use super::super::controls;
use super::super::frame;
use super::super::host::FxHost;
use super::display::View;
use super::lid_parts::{
    self as lp, caps, mono, put, reading, reading_apart, sans, strong, text_w, Ink,
};
use super::words;
use crate::kit::board as part;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::text::Src;
use crate::kit::{Brush, Fill, Style};
use cantus_core::EffectSpec;
use cantus_dsp::arca::net::Knobs;
use cantus_dsp::arca::AmpModel;
use egui::{vec2, Align2, Pos2, Rect, Sense};

/// The chassis's window (board).
pub const CHASSIS: (f32, f32, f32, f32) = (12.0, 46.0, 888.0, 454.0);
/// The chassis's floor: where every part stands (board y).
pub const FLOOR: f32 = 436.0;
/// The plate's sections the parts stand over (board x): the preamp, the tone stack, the
/// power amp, the output.
pub const SECTIONS: [(f32, f32); 4] = [
    (130.0, 270.0),
    (278.0, 506.0),
    (514.0, 742.0),
    (750.0, 896.0),
];

/// What the tone stack passes, solved once for a model and its knobs.
#[derive(Debug)]
pub struct Curve {
    of: Option<(AmpModel, [u32; 3])>,
    db: [f32; Curve::N],
}

impl Default for Curve {
    fn default() -> Self {
        Curve {
            of: None,
            db: [0.0; Curve::N],
        }
    }
}

impl Curve {
    const N: usize = 81;
    /// Its span (Hz).
    const HZ: (f32, f32) = (50.0, 16_000.0);

    fn hz(i: usize) -> f32 {
        let (a, z) = Curve::HZ;
        a * (z / a).powf(i as f32 / (Curve::N - 1) as f32)
    }

    /// The curve of `model` at `spec`'s knobs.
    fn at(&mut self, model: AmpModel, spec: &EffectSpec) -> &[f32; Curve::N] {
        let knob = |key: &str| spec.get(key).clamp(0.0, 1.0);
        let (bass, mid, treble) = (knob("bass"), knob("mid"), knob("treble"));
        let of = (model, [bass, mid, treble].map(f32::to_bits));
        if self.of != Some(of) {
            let k = Knobs {
                bass: bass as f64,
                mid: mid as f64,
                treble: treble as f64,
                ..Knobs::default()
            };
            if let Some(tone) = model.tone() {
                for (i, d) in self.db.iter_mut().enumerate() {
                    *d = tone.gain_db(&k, Curve::hz(i) as f64) as f32;
                }
            }
            self.of = Some(of);
        }
        &self.db
    }

    /// The curve drawn last (tests read it): its model and its level at `hz`.
    pub fn level(&self, hz: f32) -> Option<(AmpModel, f32)> {
        let (a, z) = Curve::HZ;
        let i = (hz / a).ln() / (z / a).ln() * (Curve::N - 1) as f32;
        let i = (i.round().max(0.0) as usize).min(Curve::N - 1);
        self.of.map(|(m, _)| (m, self.db[i]))
    }
}

// ---- the amps and the oversampling -----------------------------------------------------

/// The amps' legends' baseline, and their words' size.
const LEGEND_Y: f32 = 72.0;
const LEGEND: f32 = 13.5;

/// Where the amps' names stand (board: x and width), each slot as wide as its name lit, so
/// a choice moves none of the others.
fn legends(ctx: &egui::Context, s: &Style, m: &Map, i: &Ink) -> [(f32, f32); 6] {
    let lit = strong(LEGEND, i.p.copper, 0.0);
    let w = words::MODELS.map(|key| text_w(ctx, s, m, &lit, Src::Key(key)));
    // As far apart as the board has them, or as the oversampling's word leaves them.
    let room = os_word(ctx, s, m, i).0 - 14.0 - 30.0 - w.iter().sum::<f32>();
    let gap = (room / 5.0).min(22.0);
    let mut x = 30.0;
    w.map(|w| {
        let at = (x, w);
        x += w + gap;
        at
    })
}

/// The oversampling's word: its left edge and its inks.
fn os_word(ctx: &egui::Context, s: &Style, m: &Map, i: &Ink) -> (f32, super::super::board::Words) {
    let w = strong(11.0, i.p.w_dim, 0.08);
    let x = OS_X - 10.0;
    (x - text_w(ctx, s, m, &w, Src::Key("arca.d.os")), w)
}

/// The oversampling's three keys (board).
const OS_X: f32 = 612.0;
fn os_key(n: usize) -> (f32, f32, f32, f32) {
    (OS_X + n as f32 * 93.0, 54.0, 88.0, 28.0)
}

/// The legends' and the keys' places on screen (tests point at them).
pub fn band_hits(ctx: &egui::Context, s: &Style, m: &Map, i: &Ink) -> ([Rect; 6], [Rect; 3]) {
    let models = legends(ctx, s, m, i).map(|(x, w)| m.r(x - 8.0, 54.0, w + 16.0, 28.0));
    let os = std::array::from_fn(|n| {
        let (x, y, w, h) = os_key(n);
        m.r(x, y, w, h)
    });
    (models, os)
}

/// The amps and the oversampling: a click chooses (their menus offer automation and learn).
pub fn band_edit(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    (models, os): &([Rect; 6], [Rect; 3]),
) {
    let now = (host.spec().get("model").round().max(0.0) as usize).min(5);
    let name = frame::tr("fx.arca.model");
    for (n, r) in models.iter().enumerate() {
        let what = match n {
            0 => frame::tr("arca.d.none_tip"),
            n => frame::tr(words::character(AmpModel::from_index(n - 1)).what),
        };
        let word = frame::tr(words::MODELS[n]);
        let id = ui.id().with(("arca-lid-model", n));
        choice(host, ui, s, *r, id, ("model", name), (n, now), (word, what));
    }
    let now = (host.spec().get("os").round().max(0.0) as usize).min(2);
    let name = frame::tr("fx.arca.os");
    for (n, r) in os.iter().enumerate() {
        let id = ui.id().with(("arca-lid-os", n));
        let tip = frame::tr("arca.d.os_tip");
        choice(host, ui, s, *r, id, ("os", name), (n, now), (name, tip));
    }
}

/// One choice `n` of a stepped control (`now` is chosen) at `r`: a click chooses it.
#[allow(clippy::too_many_arguments)]
pub fn choice(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    r: Rect,
    id: egui::Id,
    (key, name): (&'static str, &str),
    (n, now): (usize, usize),
    (word, tip): (&str, &str),
) {
    let resp = ui.interact(r, id, Sense::click());
    resp.widget_info(|| {
        egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, n == now, word)
    });
    let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
    if resp.clicked() && !learnt && n != now {
        host.set(key, n as f32, None);
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), word, tip, Caps::NONE);
    }
}

/// The amps' names, the chosen one lit over its rule; the oversampling's keys, each with
/// the latency it gives at `sr`.
pub fn band(b: &mut Brush, s: &Style, m: &Map, i: &Ink, spec: &EffectSpec, sr: f32) {
    let (k, p) = (m.k, &i.p);
    let ctx = b.ctx().clone();
    let model = words::model(spec);
    let now = model.map_or(0, |m| m.index() + 1);
    for (n, (x, w)) in legends(&ctx, s, m, i).into_iter().enumerate() {
        let word = if n == now {
            b.rrect(m.r(x, LEGEND_Y + 7.0, w, 2.4), k, Fill::Solid(p.copper));
            strong(LEGEND, p.copper, 0.0)
        } else {
            sans(LEGEND, p.leg_off)
        };
        let key = Src::Key(words::MODELS[n]);
        put(b, s, m, &word, (x, LEGEND_Y), Align2::LEFT_CENTER, key);
    }
    let (x, word) = os_word(&ctx, s, m, i);
    put(
        b,
        s,
        m,
        &word,
        (x, LEGEND_Y),
        Align2::LEFT_CENTER,
        Src::Key("arca.d.os"),
    );
    let chosen = (spec.get("os").round().max(0.0) as usize).min(2);
    for n in 0..3 {
        let (x, y, w, h) = os_key(n);
        let on = n == chosen;
        key(b, m, i, m.r(x, y, w, h), on);
        let ink = if on { p.copper } else { p.w_ink };
        let word = strong(13.0, ink, 0.0);
        // On the amps' own baseline.
        let at = (x + 10.0, LEGEND_Y);
        put(
            b,
            s,
            m,
            &word,
            at,
            Align2::LEFT_CENTER,
            Src::Key(words::OS[n]),
        );
        let set = cantus_dsp::arca::ArcaSettings {
            model: Some(model.unwrap_or(AmpModel::Clean)),
            oversampling: [2, 4, 8][n],
            ..Default::default()
        };
        let ms = set.latency() as f32 / sr.max(1.0) * 1000.0;
        let num = mono(12.0, if on { p.copper } else { p.w_dim });
        let at = (x + w - 10.0, LEGEND_Y);
        reading(
            b,
            s,
            m,
            (&num, &num),
            at,
            Align2::RIGHT_CENTER,
            &format!("{ms:.1} ms"),
        );
    }
}

/// A key in the dark window, lit copper when chosen.
pub fn key(b: &mut Brush, m: &Map, i: &Ink, r: Rect, on: bool) {
    let (k, p) = (m.k, &i.p);
    b.rrect(
        r,
        4.0 * k,
        Fill::Solid(if on { i.key_on } else { p.key_off }),
    );
    let (w, edge) = if on {
        (1.2, p.copper)
    } else {
        (0.8, p.key_edge)
    };
    b.rrect_stroke(r, 4.0 * k, w * k, edge);
}

// ---- the facts and the supply ----------------------------------------------------------

/// The amp's facts on the chassis's own label, from the model the DSP plays.
pub fn facts(b: &mut Brush, s: &Style, m: &Map, i: &Ink, spec: &EffectSpec) {
    let (k, p) = (m.k, &i.p);
    let model = words::model(spec);
    let (x, y) = (42.0, 104.0);
    let r = m.r(30.0, y, 250.0, 128.0);
    b.rrect(r, 4.0 * k, Fill::Solid(p.facts));
    b.rrect_stroke(r, 4.0 * k, k, p.key_edge);
    let left = Align2::LEFT_CENTER;
    let word = caps(11.0, p.w_dim, 0.10);
    put(b, s, m, &word, (x, y + 19.0), left, Src::Key("arca.d.amp"));
    let name = words::MODELS[model.map_or(0, |m| m.index() + 1)];
    let big = sans(26.0, if model.is_some() { p.copper } else { p.w_dim });
    put(b, s, m, &big, (x, y + 47.0), left, Src::Key(name));
    let what = match model {
        Some(model) => words::character(model).what,
        None if spec.get("cab").round() > 0.0 => "arca.d.none_cab",
        None => "arca.d.none_all",
    };
    let line = sans(12.0, p.w_ink);
    put(b, s, m, &line, (x, y + 67.0), left, Src::Key(what));
    let Some(model) = model else {
        return;
    };
    let c = words::character(model);
    let valves = format!(
        "{} \u{d7} {} \u{b7} {:.0} W",
        c.power_count, c.power_valve, c.watts
    );
    let bias = if c.cathode_bias {
        "arca.d.cathode_bias"
    } else {
        "arca.d.fixed_bias"
    };
    let rectifier = if c.valve_rectifier {
        "arca.d.valve_rectifier"
    } else {
        "arca.d.diode_rectifier"
    };
    let rows = [
        ("face.arca.power", Src::Str(&valves)),
        ("arca.d.bias", Src::Key(bias)),
        ("arca.d.rectifier", Src::Key(rectifier)),
    ];
    let (cap, value) = (strong(11.0, p.w_dim, 0.04), sans(11.5, p.w_ink));
    // The values' column, further left when the longest would reach the label's edge.
    let ctx = b.ctx().clone();
    let widest = rows
        .iter()
        .map(|(_, v)| text_w(&ctx, s, m, &value, *v))
        .fold(0.0, f32::max);
    let column = (268.0 - widest).min(142.0);
    for (n, (key, v)) in rows.into_iter().enumerate() {
        let y = y + 87.0 + 15.0 * n as f32;
        put(b, s, m, &cap, (x, y), left, Src::Key(key));
        put(b, s, m, &value, (column, y), left, v);
    }
}

/// The supply's dial: its centre and its radius (board).
const DIAL: (f32, f32, f32) = (780.0, 174.0, 50.0);
/// The volts under idle its scale spans.
const SPAN: f32 = 50.0;

/// The needle's angle at `t` of the scale (0: 50 V under idle, 1: idle).
fn needle(t: f32) -> f32 {
    (200.0 + 140.0 * t.clamp(0.0, 1.0)).to_radians()
}

/// The supply: a needle over volts below idle, dipping as the rectifier sags, and its two
/// readings (once the engine has said what idle is).
pub fn supply(b: &mut Brush, s: &Style, m: &Map, i: &Ink, v: &View, on: bool) {
    let (k, p) = (m.k, &i.p);
    let (cx, cy, r) = DIAL;
    let c = m.p(cx, cy);
    let dim = caps(11.0, p.w_dim, 0.10);
    let word = Src::Key("arca.d.supply");
    put(
        b,
        s,
        m,
        &dim,
        (cx - 66.0, 138.0),
        Align2::RIGHT_CENTER,
        word,
    );
    b.arc(c, r * k, needle(0.0), needle(1.0), 1.4 * k, p.w_dim, false);
    for n in 0..=10 {
        let a = needle(n as f32 / 10.0);
        let big = n % 5 == 0;
        let (len, w) = if big { (9.0, 1.3) } else { (5.0, 0.9) };
        let (from, to) = (part::at(c, r * k, a), part::at(c, (r - len) * k, a));
        b.segment(from, to, w * k, p.w_dim, false);
    }
    let figure = mono(11.0, p.w_dim);
    for (t, word) in [(0.0, "\u{2212}50"), (0.5, "\u{2212}25"), (1.0, "0")] {
        let at = egui::Vec2::angled(needle(t)) * (r + 14.0);
        let at = (cx + at.x, cy + at.y + 4.0);
        put(b, s, m, &figure, at, Align2::CENTER_CENTER, Src::Str(word));
    }
    let warm = with_alpha(p.copper, 0.55);
    b.arc(
        c,
        (r - 3.0) * k,
        needle(0.8),
        needle(1.0),
        2.4 * k,
        warm,
        false,
    );
    let a = needle(if on { 1.0 - v.sag / SPAN } else { 1.0 });
    let (hand, hub) = if on {
        (p.copper_hi, p.copper)
    } else {
        (p.w_dim, p.w_dim)
    };
    b.segment(c, part::at(c, (r - 4.0) * k, a), 2.2 * k, hand, true);
    b.circle(c, 4.5 * k, Fill::Solid(hub));
    let word = caps(11.0, p.w_dim, 0.06);
    let below = Src::Key("arca.d.below_idle");
    put(
        b,
        s,
        m,
        &word,
        (cx, cy + 20.0),
        Align2::CENTER_CENTER,
        below,
    );
    if !on || v.idle <= 0.0 {
        return;
    }
    let sag = if v.sag < 0.05 {
        "0.0 V".to_string()
    } else {
        format!("\u{2212}{:.1} V", v.sag)
    };
    let now = format!("{:.0} V", v.idle - v.sag);
    let (label, num) = (caps(11.0, p.w_dim, 0.08), mono(12.0, p.w_ink));
    for (n, (key, text)) in [("arca.d.supply_now", now), ("face.arca.sag", sag)]
        .into_iter()
        .enumerate()
    {
        let y = 218.0 + 18.0 * n as f32;
        put(
            b,
            s,
            m,
            &label,
            (822.0, y),
            Align2::RIGHT_CENTER,
            Src::Key(key),
        );
        // A capital «V» in the number's own size wants more than a small unit does; past 4 a
        // whole pixel more at 100 %, wherever the number falls.
        reading_apart(
            b,
            s,
            m,
            (&num, &num),
            4.2,
            (882.0, y),
            Align2::RIGHT_CENTER,
            &text,
        );
    }
}

// ---- the floor -------------------------------------------------------------------------

/// The floor the parts stand on and the rule under the band, without words (baked).
pub fn lines(b: &mut Brush, m: &Map, i: &Ink) {
    let (k, p) = (m.k, &i.p);
    let (x, _, w, _) = CHASSIS;
    let at = |x: f32| m.p(x, 0.0).x;
    b.hline(
        at(x + 12.0),
        at(x + w - 12.0),
        m.p(0.0, 90.0).y,
        k,
        p.win_rule,
    );
    let stops = [(0.0, p.floor0), (0.5, p.floor1), (1.0, p.floor2)];
    let r = m.r(x + 10.0, FLOOR, w - 20.0, 16.0);
    b.rrect(r, 2.0 * k, Fill::Stops(&stops));
    b.hline(r.left(), r.right(), r.top(), k, p.floor_lip);
}

/// A valve standing on the floor: where, how wide and tall, how hard it works, and whether
/// a bar says so.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Valve {
    pub cx: f32,
    pub w: f32,
    pub h: f32,
    pub effort: f32,
    pub bar: bool,
}

/// The valves of an amp over the plate's sections.
#[derive(Clone, Debug, Default)]
pub struct Valves {
    pub all: Vec<Valve>,
    /// A name under a valve or under a group: its middle and its word.
    names: Vec<(f32, Name)>,
    /// A solid-state rectifier stands in place of the valve.
    diodes: bool,
}

#[derive(Clone, Debug)]
enum Name {
    Type(&'static str),
    Count(usize, &'static str),
    Rectifier,
}

/// The rectifier's place, and what its heater glows with (nothing reports its effort).
const RECTIFIER: f32 = 734.0;
const HEATER: f32 = 0.12;

/// How tall a power valve of type `t` stands beside the others (their datasheets' bulbs).
fn power_height(t: &str) -> f32 {
    match t {
        "EL34" => 214.0,
        "5881" => 196.0,
        "6L6GC" => 190.0,
        "EL84" => 158.0,
        _ => 206.0,
    }
}

/// The valves `model` has, each as lit as `v` says it works.
pub fn valves(model: AmpModel, v: &View) -> Valves {
    let c = words::character(model);
    let mut out = Valves::default();
    let pre = cantus_dsp::arca::net::split(model.preamp()).1.clamp(1, 5);
    // Two stand as the board has them, four closer, about the section's middle.
    let (mid, step, w) = if pre > 2 {
        (193.0, 50.0, 36.0)
    } else {
        (200.0, 56.0, 38.0)
    };
    for n in 0..pre {
        let cx = mid + step * (n as f32 - (pre - 1) as f32 * 0.5);
        out.all.push(Valve {
            cx,
            w,
            h: 150.0,
            effort: v.pre[n],
            bar: true,
        });
        out.names.push((cx, Name::Type(words::pre_valve(model, n))));
    }
    let four = c.power_count > 2;
    let cx = if four { 532.0 } else { 540.0 };
    out.all.push(Valve {
        cx,
        w: 38.0,
        h: 150.0,
        effort: v.inverter,
        bar: true,
    });
    out.names.push((cx, Name::Type("12AX7")));
    let (mid, step, w) = if four {
        (637.0, 40.0, 34.0)
    } else {
        (639.0, 66.0, 56.0)
    };
    for n in 0..c.power_count {
        let cx = mid + step * (n as f32 - (c.power_count - 1) as f32 * 0.5);
        out.all.push(Valve {
            cx,
            w,
            h: power_height(c.power_valve),
            effort: v.power,
            bar: true,
        });
        if !four {
            out.names.push((cx, Name::Type(c.power_valve)));
        }
    }
    if four {
        let name = Name::Count(c.power_count, c.power_valve);
        out.names.push((mid, name));
    }
    if c.valve_rectifier {
        out.all.push(Valve {
            cx: RECTIFIER,
            w: 32.0,
            h: 128.0,
            effort: HEATER,
            bar: false,
        });
    }
    out.diodes = !c.valve_rectifier;
    out.names.push((RECTIFIER, Name::Rectifier));
    out
}

/// How far a valve's light reaches (its widths) and how strong it is, by its effort.
fn light(i: &Ink, effort: f32) -> (f32, f32) {
    // In the dark room the valves are most of the light there is (the board's night glow).
    let night = if i.p.nightglow > 0.0 { 1.35 } else { 1.0 };
    let e = effort.clamp(0.0, 1.0);
    ((1.2 + 0.9 * e) * night, (0.18 + 0.32 * e) * night)
}

/// How far down the floor's front the valves' light spills, in rows of `SPILL_ROW` board
/// points, each as strong as this: gone above the capitals of the valves' names, so a name
/// reads the same at rest and at full power.
const SPILL: [f32; 4] = [0.8, 0.5, 0.25, 0.08];
const SPILL_ROW: f32 = 1.75;
/// The names' baseline under the floor's lip.
const NAMES: f32 = 18.0;

/// The valves' light on the chassis behind them. It ends at the floor's lip: what is
/// written on the front stands before the valves, out of their light.
pub fn glow(b: &mut Brush, m: &Map, i: &Ink, valves: &Valves) {
    let (x, y, w, _) = CHASSIS;
    let behind = m.r(x + 1.0, y + 1.0, w - 2.0, FLOOR - y - 1.0);
    for v in &valves.all {
        let (reach, alpha) = light(i, v.effort);
        let c = m.p(v.cx, FLOOR - v.h * 0.42);
        let r = v.w * reach * m.k;
        lp::halo(b, behind, c, r, i.p.glow, alpha);
        for (n, part) in SPILL.into_iter().enumerate() {
            let top = FLOOR + SPILL_ROW * n as f32;
            let row = m.r(x + 10.0, top, w - 20.0, SPILL_ROW);
            lp::halo(b, row, c, r, i.p.glow, alpha * part);
        }
    }
}

/// A valve: its glass, the plates and grids inside lit as hard as it works, the getter's
/// silver at its top, its socket; its effort's bar under it.
fn bottle(b: &mut Brush, m: &Map, i: &Ink, v: &Valve) {
    let (k, p) = (m.k, &i.p);
    socket(b, m, i, v.cx, v.w);
    let half = v.w * 0.5;
    let (top, foot) = (FLOOR - v.h + half, FLOOR - 8.0);
    // The glass, brighter at its two edges, over its dome's own curve.
    // Its columns stand where equal steps round the dome fall: close at the glass's sides.
    const N: usize = 24;
    let edge = |n: usize| {
        let round = std::f32::consts::PI * n as f32 / N as f32;
        let dx = -half * round.cos();
        let y = top - half * round.sin();
        let t = (1.0 - round.cos()) * 0.5;
        let a = if t < 0.5 {
            0.16 + (0.05 - 0.16) * t * 2.0
        } else {
            0.05 + (0.14 - 0.05) * (t * 2.0 - 1.0)
        };
        let ink = with_alpha(p.white, a);
        (m.p(v.cx + dx, y), m.p(v.cx + dx, foot), ink)
    };
    let mut line = [Pos2::ZERO; N + 3];
    line[0] = edge(0).1;
    for n in 0..N {
        let ((a, c, l), (d, e, r)) = (edge(n), edge(n + 1));
        b.shaded_tri([a, d, e], [l, r, r]);
        b.shaded_tri([a, e, c], [l, r, l]);
        line[n + 1] = a;
    }
    (line[N + 1], line[N + 2]) = (edge(N).0, edge(N).1);
    // The getter's flash inside the dome.
    let r = half - 3.0;
    let flash: [Pos2; 17] = std::array::from_fn(|n| {
        let a = std::f32::consts::PI * (1.0 + n as f32 / 16.0);
        m.p(v.cx + r * a.cos(), top + r * a.sin())
    });
    b.polygon(&flash, with_alpha(p.getter, 0.55));
    b.polyline(&line, 1.1 * k, with_alpha(p.glass_edge, 0.95));
    // The plates, lit.
    let (pw, ph) = (v.w * 0.56, v.h * 0.48);
    let y = FLOOR - 14.0 - ph;
    let e = v.effort.clamp(0.0, 1.0);
    let hot = (mix(p.anode0, p.glow, e), mix(p.anode1, p.glow, e * 0.7));
    let plate = m.r(v.cx - pw * 0.5, y, pw, ph);
    b.rrect(plate, 1.5 * k, Fill::V(hot.0, hot.1));
    b.rrect_stroke(plate, 1.5 * k, 0.8 * k, p.anode_edge);
    for n in 0..3 {
        let y = m.p(0.0, y + ph * (0.2 + 0.3 * n as f32)).y;
        let (a, z) = (plate.left() - 3.0 * k, plate.right() + 3.0 * k);
        b.hline(a, z, y, 0.9 * k, with_alpha(p.grid_wire, 0.7));
    }
    let shine = m.p(v.cx - half + 4.0, FLOOR - v.h * 0.85);
    let foot = m.p(0.0, FLOOR - 20.0).y;
    b.vline(shine.x, shine.y, foot, 1.2 * k, with_alpha(p.white, 0.35));
    if v.bar {
        let w = v.w * 0.9;
        let r = m.r(v.cx - w * 0.5, FLOOR + 24.0, w, 3.0);
        b.rrect(r, 1.5 * k, Fill::Solid(p.bar_track));
        if e > 0.01 {
            let lit = Rect::from_min_size(r.min, vec2((r.width() * e).max(3.0 * k), r.height()));
            b.rrect(lit, 1.5 * k, Fill::Solid(p.copper));
        }
    }
}

/// A valve's socket on the floor.
fn socket(b: &mut Brush, m: &Map, i: &Ink, cx: f32, w: f32) {
    let r = m.r(cx - w * 0.5 - 3.0, FLOOR - 8.0, w + 6.0, 10.0);
    b.rrect(r, 2.0 * m.k, Fill::V(i.p.socket0, i.p.socket1));
}

/// The valves on the floor, their names under them; the diodes of a solid-state rectifier.
pub fn stand(b: &mut Brush, s: &Style, m: &Map, i: &Ink, valves: &Valves) {
    for v in &valves.all {
        bottle(b, m, i, v);
    }
    if valves.diodes {
        diodes(b, m, i);
    }
    let word = mono(11.0, i.p.w_dim);
    for (cx, name) in &valves.names {
        let count;
        let src = match name {
            Name::Type(t) => Src::Str(t),
            Name::Count(n, t) => {
                count = format!("{n} \u{d7} {t}");
                Src::Str(&count)
            }
            Name::Rectifier => Src::Key("face.arca.rectifier"),
        };
        let at = (*cx, FLOOR + NAMES);
        put(b, s, m, &word, at, Align2::CENTER_CENTER, src);
    }
}

/// A solid-state rectifier: four diodes on their little board.
fn diodes(b: &mut Brush, m: &Map, i: &Ink) {
    let (k, p) = (m.k, &i.p);
    let r = m.r(RECTIFIER - 18.0, FLOOR - 40.0, 36.0, 36.0);
    b.rrect(r, 2.0 * k, Fill::V(p.board0, p.board1));
    b.rrect_stroke(r, 2.0 * k, k, p.board_edge);
    for n in 0..4 {
        let y = FLOOR - 34.5 + 8.4 * n as f32;
        let mid = m.p(0.0, y).y;
        let at = |x: f32| m.p(RECTIFIER + x, 0.0).x;
        b.hline(at(-15.0), at(15.0), mid, k, p.jack0);
        b.rrect(
            m.r(RECTIFIER - 8.0, y - 2.6, 16.0, 5.2),
            k,
            Fill::Solid(p.hole),
        );
        // Their bands turn about, as a bridge's do.
        let band = if n % 2 == 0 { 4.0 } else { -6.4 };
        b.rect(
            m.r(RECTIFIER + band, y - 2.6, 2.4, 5.2),
            Fill::Solid(p.jack0),
        );
    }
}

/// With no amp chosen: the sockets empty, and why.
pub fn cold(b: &mut Brush, s: &Style, m: &Map, i: &Ink) {
    let sockets = [
        (172.0, 38.0),
        (228.0, 38.0),
        (540.0, 38.0),
        (606.0, 56.0),
        (672.0, 56.0),
        (RECTIFIER, 32.0),
    ];
    for (cx, w) in sockets {
        socket(b, m, i, cx, w);
    }
    let word = sans(14.0, i.p.w_dim);
    let at = (456.0, 330.0);
    put(
        b,
        s,
        m,
        &word,
        at,
        Align2::CENTER_CENTER,
        Src::Key("arca.d.cold"),
    );
}

/// The mains and the output transformers.
pub fn transformers(b: &mut Brush, m: &Map, i: &Ink) {
    let (k, p) = (m.k, &i.p);
    for (x, w, h) in [(762.0, 56.0, 84.0), (825.0, 58.0, 120.0)] {
        let y = FLOOR - h;
        let core = m.r(x, y, w, h);
        b.rrect(core, 3.0 * k, Fill::V(p.tr_core0, p.tr_core1));
        b.rrect_stroke(core, 3.0 * k, 0.8 * k, p.black);
        let coil = m.r(x + w * 0.22, y + 8.0, w * 0.56, h - 16.0);
        b.rrect(coil, 2.0 * k, Fill::V(p.wind0, p.wind1));
        let turn = with_alpha(p.wind_line, 0.7);
        for n in 0..((h - 20.0) / 5.0) as usize {
            let y = m.p(0.0, y + 11.0 + 5.0 * n as f32).y;
            b.hline(coil.left() + k, coil.right() - k, y, 0.8 * k, turn);
        }
        for x in [x + 6.0, x + w - 6.0] {
            b.circle(m.p(x, y + 6.0), 1.8 * k, Fill::Solid(p.bolt));
        }
    }
}

/// The stages' names on the chassis's front lip, and what the light means.
pub fn stage_names(b: &mut Brush, s: &Style, m: &Map, i: &Ink, on: bool) {
    let p = &i.p;
    let names = [
        "arca.d.preamp",
        "arca.card.tone",
        "face.arca.stages",
        "face.arca.transformers",
    ];
    let word = caps(11.0, if on { p.cream } else { p.w_dim }, 0.08);
    for ((a, z), key) in SECTIONS.into_iter().zip(names) {
        let at = ((a + z) * 0.5, FLOOR + 44.0);
        put(b, s, m, &word, at, Align2::CENTER_CENTER, Src::Key(key));
    }
    if !on {
        return;
    }
    b.rrect(m.r(30.0, 248.0, 14.0, 2.4), m.k, Fill::Solid(p.copper));
    let word = caps(11.0, p.w_dim, 0.04);
    for (y, key) in [(252.0, "face.arca.glow.0"), (267.0, "face.arca.glow.1")] {
        put(
            b,
            s,
            m,
            &word,
            (50.0, y),
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
    }
}

// ---- the tone stack --------------------------------------------------------------------

/// The tone stack's board on the floor (board x), its pots over the knobs that turn them.
const BOARD: (f32, f32) = (296.0, 488.0);

/// The tone stack's board: a pot for each knob it has, at the knob's place and turned as
/// far; the top boost's has no middle.
pub fn tone_board(b: &mut Brush, m: &Map, i: &Ink, spec: &EffectSpec, model: AmpModel) {
    let (k, p) = (m.k, &i.p);
    let (x0, x1) = BOARD;
    let r = m.r(x0, FLOOR - 54.0, x1 - x0, 50.0);
    b.rrect(r, 3.0 * k, Fill::V(p.board0, p.board1));
    b.rrect_stroke(r, 3.0 * k, k, p.board_edge);
    let has_mid = has_middle(model);
    for (n, key) in ["bass", "mid", "treble"].into_iter().enumerate() {
        if key == "mid" && !has_mid {
            continue;
        }
        let x = x0 + (x1 - x0) * (n as f32 + 0.5) / 3.0;
        let c = m.p(x, FLOOR - 30.0);
        let r = 11.0 * k;
        lp::disc(b, c, r, c, r, &[(0.0, p.pot0), (1.0, p.pot1)]);
        b.circle_stroke(c, r, 0.8 * k, p.pot_edge);
        let a = part::ang(spec.get(key));
        b.segment(c, part::at(c, 9.0 * k, a), 2.0 * k, p.pot_edge, false);
        let cap = m.r(x + 14.0, FLOOR - 46.0, 6.0, 12.0);
        b.rrect(cap, 1.5 * k, Fill::Solid(p.part));
    }
}

/// Whether `model`'s tone stack has a middle.
pub fn has_middle(model: AmpModel) -> bool {
    matches!(model.tone(), Some(cantus_dsp::arca::net::Tone::Tmb { .. }))
}

/// The curve's window (board).
pub const PASSES: (f32, f32, f32, f32) = (292.0, 220.0, 200.0, 136.0);

fn passes_plot() -> Plot {
    let (x, y, w, h) = PASSES;
    Plot {
        x: (x + 34.0, x + w - 8.0),
        y: (y + 30.0, y + h - 20.0),
        hz: Curve::HZ,
        db: (0.0, -30.0),
    }
}

/// What the tone stack passes now, over the board it is.
pub fn tone_curve(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    i: &Ink,
    curve: &mut Curve,
    spec: &EffectSpec,
    model: AmpModel,
) {
    let (k, p) = (m.k, &i.p);
    let (x, y, w, h) = PASSES;
    let r = m.r(x, y, w, h);
    b.rrect(r, 4.0 * k, Fill::Solid(p.screen));
    b.rrect_stroke(r, 4.0 * k, k, p.win_rule);
    let title = caps(11.0, p.w_dim, 0.06);
    let at = (x + 8.0, y + 16.0);
    put(
        b,
        s,
        m,
        &title,
        at,
        Align2::LEFT_CENTER,
        Src::Key("face.arca.passes"),
    );
    let plot = passes_plot();
    plot.grid(b, s, m, i, p.grid, (5.0, 14.0));
    let db = curve.at(model, spec);
    let curve = (0..Curve::N).map(|n| (Curve::hz(n), db[n]));
    plot.runs(m, curve, |run| b.polyline(run, 2.0 * k, p.copper_hi));
}

/// A level over frequency on the board: where its plot stands, what it spans.
#[derive(Copy, Clone, Debug)]
pub struct Plot {
    pub x: (f32, f32),
    pub y: (f32, f32),
    pub hz: (f32, f32),
    /// The level at its top and at its foot (dB).
    pub db: (f32, f32),
}

impl Plot {
    pub fn at_hz(&self, hz: f32) -> f32 {
        let (a, z) = self.hz;
        self.x.0 + (self.x.1 - self.x.0) * (hz / a).ln() / (z / a).ln()
    }

    pub fn at_db(&self, db: f32) -> f32 {
        let (top, foot) = self.db;
        let t = (top - db.clamp(foot, top)) / (top - foot);
        self.y.0 + (self.y.1 - self.y.0) * t
    }

    /// The parts of `curve` (Hz and dB, up in frequency) the plot holds, each a run of
    /// points on screen ending where the curve leaves by the top or by the foot: a curve
    /// that goes under is not drawn along the edge, as if it stayed there.
    pub fn runs(
        &self,
        m: &Map,
        curve: impl Iterator<Item = (f32, f32)>,
        mut draw: impl FnMut(&[Pos2]),
    ) {
        let (top, foot) = self.db;
        let inside = |db: f32| (foot..=top).contains(&db);
        // Where a step from `a` to `z` crosses the edge that `out` is past.
        let edge = |a: (f32, f32), z: (f32, f32), out: f32| {
            let db = if out > top { top } else { foot };
            let x = a.0 + (z.0 - a.0) * (db - a.1) / (z.1 - a.1);
            m.p(x, self.at_db(db))
        };
        let mut run: Vec<Pos2> = Vec::with_capacity(128);
        let mut last: Option<(f32, f32)> = None;
        for (hz, db) in curve {
            let now = (self.at_hz(hz), db);
            match last.map(|l| (l, inside(l.1), inside(db))) {
                Some((l, true, false)) => {
                    run.push(edge(l, now, db));
                    draw(&run);
                    run.clear();
                }
                Some((l, false, true)) => run.push(edge(l, now, l.1)),
                _ => {}
            }
            if inside(db) {
                run.push(m.p(now.0, self.at_db(db)));
            }
            last = Some(now);
        }
        if run.len() > 1 {
            draw(&run);
        }
    }

    /// Its lines at 0, −12 and −24 dB and at 100 Hz, 1 kHz and 10 kHz, with their figures:
    /// `left` of the plot and `under` it, in points.
    pub fn grid(
        &self,
        b: &mut Brush,
        s: &Style,
        m: &Map,
        i: &Ink,
        line: egui::Color32,
        (left, under): (f32, f32),
    ) {
        let word = mono(11.0, i.p.w_dim);
        for (db, text) in [(0.0, "0"), (-12.0, "\u{2212}12"), (-24.0, "\u{2212}24")] {
            let y = self.at_db(db);
            let (a, z) = (m.p(self.x.0, y), m.p(self.x.1, y));
            b.hline(a.x, z.x, a.y, m.k, line);
            let at = (self.x.0 - left, y + 4.0);
            put(b, s, m, &word, at, Align2::RIGHT_CENTER, Src::Str(text));
        }
        for (hz, text) in [(100.0, "100"), (1_000.0, "1k"), (10_000.0, "10k")] {
            let x = self.at_hz(hz);
            let (a, z) = (m.p(x, self.y.0), m.p(x, self.y.1));
            b.vline(a.x, a.y, z.y, m.k, line);
            let at = (x, self.y.1 + under);
            put(b, s, m, &word, at, Align2::CENTER_CENTER, Src::Str(text));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::color::contrast;
    use crate::kit::skin::boards::{ArcaPal, ARCA_ROOMS};
    use egui::pos2;

    /// A curve that dips under the plot and comes back is two runs, each ending on the
    /// plot's foot; one that never leaves is whole.
    #[test]
    fn a_curve_ends_where_it_leaves_its_plot() {
        let body = Rect::from_min_size(Pos2::ZERO, vec2(1320.0, 678.0));
        let m = Map::window_of(body, 1320.0, 740.0);
        let plot = Plot {
            x: (0.0, 300.0),
            y: (100.0, 200.0),
            hz: (10.0, 10_000.0),
            db: (0.0, -30.0),
        };
        let runs = |db: &[f32]| {
            let mut out: Vec<Vec<Pos2>> = Vec::new();
            let hz = |n: usize| 10.0 * 10f32.powf(3.0 * n as f32 / (db.len() - 1) as f32);
            let curve = db.iter().enumerate().map(|(n, d)| (hz(n), *d));
            plot.runs(&m, curve, |run| out.push(run.to_vec()));
            out
        };
        let whole = runs(&[-3.0, 0.0, -30.0, -12.0]);
        assert_eq!((whole.len(), whole[0].len()), (1, 4));
        let cut = runs(&[-20.0, -40.0, -45.0, -20.0]);
        assert_eq!(cut.len(), 2, "{cut:?}");
        let foot = m.p(0.0, 200.0).y;
        // −30 is half way from −20 to −40, and three fifths of the way back.
        let (out, back) = (cut[0][1], cut[1][0]);
        assert!(
            (out - pos2(m.p(50.0, 0.0).x, foot)).length() < 0.01,
            "{out}"
        );
        assert!((back - pos2(m.p(260.0, 0.0).x, foot)).length() < 0.01);
        assert_eq!((cut[0].len(), cut[1].len()), (2, 2));
        assert_eq!(runs(&[-40.0, -50.0]).len(), 0, "all under: nothing drawn");
    }

    /// Whatever its knobs, a tone stack's curve never runs along its plot's edge.
    #[test]
    fn what_a_stack_passes_is_never_drawn_flat_on_an_edge() {
        let body = Rect::from_min_size(Pos2::ZERO, vec2(1320.0, 678.0));
        let m = Map::window_of(body, 1320.0, 740.0);
        let plot = passes_plot();
        let edges = [plot.y.0, plot.y.1].map(|y| m.p(0.0, y).y);
        let mut curve = Curve::default();
        let mut spec = EffectSpec::new(cantus_core::EffectKind::Amp);
        for model in AmpModel::ALL {
            for n in 0..27 {
                let at = [n % 3, n / 3 % 3, n / 9].map(|v| v as f32 * 0.5);
                for (key, v) in ["bass", "mid", "treble"].into_iter().zip(at) {
                    spec.set(key, v);
                }
                let db = *curve.at(model, &spec);
                let pts = (0..Curve::N).map(|n| (Curve::hz(n), db[n]));
                plot.runs(&m, pts, |run| {
                    for w in run.windows(2) {
                        let flat = edges
                            .iter()
                            .any(|e| w.iter().all(|p| (p.y - e).abs() < 1e-3));
                        let far = w[1].x - w[0].x > 0.01;
                        assert!(!(flat && far), "{model:?} {at:?}: {w:?}");
                    }
                });
            }
        }
    }

    /// Every valve of every amp at the strongest glow the face draws, in the dark room where
    /// it is strongest: the valves' names stand clear of the light, and what is written on
    /// the wall behind them (the supply's words, the glow's own legend) still reads.
    #[test]
    fn the_strongest_glow_hides_no_word() {
        let night = &ARCA_ROOMS[1];
        let p = ArcaPal::between(night, night, 0.0, false);
        let i = Ink {
            key_on: p.key_off,
            flecks: 0.0,
            p,
        };
        let p = &i.p;
        // A capital's top over the names' baseline, 11 points of the mono face.
        let spill = SPILL_ROW * SPILL.len() as f32;
        assert!(spill < NAMES - 11.0 * 0.75, "the light ends {spill} down");
        for ground in [p.floor1, p.floor2, p.win, p.win_hi] {
            assert!(contrast(p.w_dim, ground) >= 4.5, "the names on the front");
        }
        let mut v = View::default();
        v.pre = [1.0; 5];
        (v.inverter, v.power) = (1.0, 1.0);
        // Where the supply's words and readings and the legend stand (board, with their
        // room in either language).
        let words = [
            Rect::from_min_max(pos2(734.0, 186.0), pos2(886.0, 236.0)),
            Rect::from_min_max(pos2(50.0, 243.0), pos2(262.0, 267.0)),
        ];
        for model in AmpModel::ALL {
            let all = valves(model, &v).all;
            for r in words {
                for n in 0..=20 {
                    for up in 0..=8 {
                        let t = vec2(n as f32 / 20.0, up as f32 / 8.0);
                        let at = r.min + r.size() * t;
                        let mut ground = p.win_hi;
                        for valve in &all {
                            let (reach, alpha) = light(&i, valve.effort);
                            let c = pos2(valve.cx, FLOOR - valve.h * 0.42);
                            let far = at.distance(c) / (valve.w * reach);
                            ground = mix(ground, p.glow, alpha * (1.0 - far).max(0.0));
                        }
                        let ratio = contrast(p.w_dim, ground);
                        assert!(ratio >= 4.5, "{model:?} at {at:?}: {ratio:.2}");
                    }
                }
            }
        }
    }
}
