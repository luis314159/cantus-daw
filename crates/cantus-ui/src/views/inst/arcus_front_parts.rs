//! The parts Arcus's face is drawn with ([`super`], the approved board
//! `docs/round51/faces7/arcus-A.png`): words, the varnished maple plate and its engraved
//! heading, the skirted knob, a value's well — and its two number controls, the knob with
//! its well under it ([`under`]) and beside it ([`beside`]): the kit's cell under a drawing
//! of the face's own, so each keeps what every knob has (typing, the wheel, the arrow keys,
//! double-click to the default, the menu with automation, modulation and learn, one undo
//! step per gesture).

use super::{Hits, UNIT};
use crate::app::CantusApp;
use crate::i18n::t;
use crate::kit::board::{ang, at, round_shadow};
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::ArcusInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use crate::views::fx::board::{self as bd, Map, Words};
use crate::views::fx::controls;
use cantus_core::{NativeSpec, TrackId};
use cantus_dsp::arcus::tel;
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense, Vec2};

/// What every part of the face is drawn with.
#[derive(Copy, Clone)]
pub(super) struct Cx<'a> {
    pub s: &'a Style,
    pub m: &'a Map,
    pub p: &'a ArcusInk,
    pub track: TrackId,
    pub spec: &'a NativeSpec,
    pub play: Playing,
}

/// What the note sounding plays with where the playing takes a knob's place: the engine's own
/// reading of its newest voice (`tel::ASKED` …); nothing at rest.
#[derive(Copy, Clone, Debug, Default)]
pub(super) struct Playing {
    dynamic: Option<f32>,
    contact: Option<f32>,
    over: u32,
}

impl Playing {
    pub fn of(tele: &cantus_engine::Telemetry) -> Playing {
        if tele[tel::ALIVE] < 0.5 || tele[tel::KEY] < 0.0 || tele[0] < 0.5 {
            return Playing::default();
        }
        Playing {
            dynamic: Some(tele[tel::ASKED]),
            contact: Some(tele[tel::CONTACT]).filter(|x| *x > 0.0),
            over: tele[tel::OVER] as u32,
        }
    }

    fn by(&self, what: u32) -> bool {
        self.over & what != 0
    }

    /// The value in force for the number `key`, where the playing may take its place.
    fn value(&self, key: &str) -> Option<f32> {
        match key {
            "dyn" => self.dynamic,
            "bow.pos" => self.contact,
            // Under a controller the vibrato comes in at once.
            "vib.delay" => self.by(tel::BY_VIBRATO).then_some(0.0),
            _ => None,
        }
    }
}

// ---- words ---------------------------------------------------------------------------------

/// Words at `size` in `color`: the board's 600 is SemiBold, its 500 and 400 Regular.
pub(super) fn sans(size: f32, color: Color32, strong: bool) -> Words {
    Words::new(size, color).weight(if strong {
        Weight::SemiBold
    } else {
        Weight::Regular
    })
}

/// The board's mono figures, at its 500.
pub(super) fn mono(size: f32, color: Color32) -> Words {
    Words::new(size, color).mono_strong()
}

/// `words`' width on the board, in board points.
pub(super) fn tw(ctx: &egui::Context, c: &Cx<'_>, words: &Words, text: &str) -> f32 {
    use crate::kit::text::{self as ktext, Elide, Face, Policy, Text};
    let grow = words.size / words.role.size();
    let k = c.m.tk * c.s.t.text_scale * grow;
    let extra = (words.spacing / words.size - words.role.tracking() / words.role.size()) * 1000.0;
    let face = Face {
        letters: words.face,
        tracking_milli: extra.round() as i16,
        mono: words.mono,
    };
    let t = Text {
        src: Src::Str(text),
        role: words.role,
        caps: words.caps,
        align: Align2::LEFT_CENTER,
        policy: Policy::Elide(Elide::End),
        color: words.color,
    };
    ktext::measure_face(ctx, &t, k, face).x / c.m.k
}

/// `text` on the baseline `y` from `x` by `align`, in a box a little wider than itself: it
/// is never cut. Its width in board points.
pub(super) fn put(
    b: &mut Brush,
    c: &Cx<'_>,
    words: Words,
    (x, y): (f32, f32),
    align: Align2,
    text: &str,
) -> f32 {
    let w = tw(&b.ctx().clone(), c, &words, text);
    words.put(b, c.s, c.m, (x, y), w + 2.0, align, Src::Str(text));
    w
}

/// A number's minus as the boards write it (U+2212).
pub(super) fn minus(text: &str) -> String {
    text.replace('-', "\u{2212}")
}

/// `key`'s word, or its short form where the whole one is wider than `room` board points.
pub(super) fn fit_word(
    ctx: &egui::Context,
    c: &Cx<'_>,
    words: &Words,
    key: &str,
    room: f32,
) -> String {
    let whole = t(key);
    if tw(ctx, c, words, &whole) <= room {
        return whole;
    }
    let short = format!("{key}.short");
    if crate::i18n::has(crate::i18n::locale(), &short) {
        t(&short)
    } else {
        whole
    }
}

/// An id of the face's own.
pub(super) fn id(track: TrackId, what: impl std::hash::Hash + std::fmt::Debug) -> egui::Id {
    egui::Id::new((UNIT, "front", track.0, what))
}

// ---- the parts the board draws --------------------------------------------------------------

/// A varnished maple plate (Material::Wood), board rect, radius 7: its shadow, its ground
/// deepening to the foot, a faint long grain down to `grain` board points, a lit top lip.
pub(super) fn wood(b: &mut Brush, c: &Cx<'_>, (x, y, w, h): (f32, f32, f32, f32), grain: f32) {
    let (m, p, r) = (c.m, c.p, 7.0);
    let k = m.k;
    let rect = m.r(x, y, w, h);
    b.rrect(
        rect.translate(vec2(0.0, 2.0 * k)),
        r * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    b.rrect(
        rect,
        r * k,
        Fill::V(p.plate_hi, mix(p.plate, p.black, 0.06)),
    );
    b.rrect_stroke(rect, r * k, k, p.edge);
    let line = with_alpha(p.grain, p.grain_op);
    for i in 0..(grain.min(h) / 7.0) as usize {
        let n = i as f32;
        let yy = y + 4.0 + n * 7.0 + 2.5 * (n * 1.7).sin();
        let pts: [Pos2; 9] = std::array::from_fn(|j| {
            // The board's own curve: from 0 down two points, up two, back to one.
            let u = j as f32 / 8.0;
            let v = 1.0 - u;
            let dy = 6.0 * v * v * u - 6.0 * v * u * u + u * u * u;
            m.p(x + 6.0 + (w - 12.0) * u, yy + dy)
        });
        b.polyline(&pts, 0.8 * k, line);
    }
    let lit = if p.light { 0.7 } else { 0.12 };
    b.segment(
        m.p(x + r, y + 1.0),
        m.p(x + w - r, y + 1.0),
        0.9 * k,
        with_alpha(p.white, lit),
        false,
    );
}

/// A plate's name behind its plum mark, an engraved rule to the end of `w`, `note` small at
/// the end of it.
pub(super) fn heading(
    b: &mut Brush,
    c: &Cx<'_>,
    (x, y, w): (f32, f32, f32),
    text: &str,
    note: &str,
) {
    let (m, p) = (c.m, c.p);
    b.rrect(m.r(x, y - 10.0, 3.0, 12.0), m.k, Fill::Solid(p.acc));
    let mut wd = sans(12.5, p.label, true);
    wd.spacing = 12.5 * 0.05;
    let x0 = x + 9.0 + put(b, c, wd, (x + 9.0, y), Align2::LEFT_CENTER, text) + 10.0;
    let mut x1 = x + w;
    if !note.is_empty() {
        let dim = sans(11.0, p.dim, false);
        x1 -= put(b, c, dim, (x + w, y), Align2::RIGHT_CENTER, note) + 10.0;
    }
    if x1 - x0 > 12.0 {
        b.segment(
            m.p(x0, y - 4.0),
            m.p(x1, y - 4.0),
            0.8 * m.k,
            with_alpha(p.dim, 0.5),
            false,
        );
    }
}

/// A walnut skirted knob with an ivory line (KnobShape::Skirted): its track, the value a plum
/// arc from the default, the default's notch, the fluted skirt with its lit lip, the
/// varnished top. `v` and `def` are turns, 0 … 1; `c` and `r` are on the screen.
pub(super) fn knob_paint(b: &mut Brush, k: f32, p: &ArcusInk, c: Pos2, r: f32, v: f32, def: f32) {
    b.arc(c, r + 5.0 * k, ang(0.0), ang(1.0), 3.0 * k, p.track, true);
    if (v - def).abs() > 1e-3 {
        let (a0, a1) = (ang(v.min(def)), ang(v.max(def)));
        b.arc(c, r + 5.0 * k, a0, a1, 3.0 * k, p.acc, true);
    }
    if def > 0.01 && def < 0.99 {
        let a = ang(def);
        let (n0, n1) = (at(c, r + 7.5 * k, a), at(c, r + 9.5 * k, a));
        b.segment(n0, n1, 1.5 * k, p.dim, false);
    }
    round_shadow(b, c + vec2(0.0, 1.5 * k), r, 3.0 * k, p.black, 0.55);
    b.circle(
        c,
        r,
        Fill::V(mix(p.skirt, p.white, 0.16), mix(p.skirt, p.black, 0.3)),
    );
    b.circle_stroke(c, r - 0.7 * k, 1.4 * k, p.rim);
    let flute = with_alpha(mix(p.skirt, p.white, 0.22), 0.6);
    for i in 0..26 {
        let a = std::f32::consts::TAU * i as f32 / 26.0;
        b.segment(at(c, r * 0.76, a), at(c, r - 2.2 * k, a), k, flute, false);
    }
    let tr = r * 0.64;
    let top = if p.light {
        mix(p.plate_hi, p.white, 0.4)
    } else {
        p.knob_top
    };
    b.circle(c, tr, Fill::Solid(mix(top, p.black, 0.14)));
    let spot = c + vec2(-0.2 * tr, -0.4 * tr);
    let (hi, lo) = (mix(top, p.white, 0.18), mix(top, p.black, 0.14));
    b.radial(
        Rect::from_center_size(spot, Vec2::splat(tr * 1.2)),
        spot,
        Vec2::splat(tr * 0.55),
        &[(0.0, hi), (1.0, with_alpha(lo, 0.0))],
        10,
    );
    let line = if p.light { p.label } else { p.line };
    let a = ang(v);
    b.segment(
        at(c, tr * 0.2, a),
        at(c, r - 2.0 * k, a),
        (r * 0.1).max(2.0 * k),
        line,
        true,
    );
}

/// The widths of a value's number and of its unit (its gap before it in), board points.
fn pair_width(ctx: &egui::Context, c: &Cx<'_>, size: f32, text: &str) -> (f32, f32) {
    let (num, unit) = bd::split(text);
    let nw = tw(ctx, c, &mono(size, c.p.ink), num);
    let uw = if unit.is_empty() {
        0.0
    } else {
        tw(ctx, c, &sans(11.0, c.p.dim, false), unit) + 4.0
    };
    (nw, uw)
}

/// How wide `text` stands in its well, board points.
pub(super) fn value_width(ctx: &egui::Context, c: &Cx<'_>, size: f32, text: &str) -> f32 {
    let (nw, uw) = pair_width(ctx, c, size, &minus(text));
    nw + uw
}

/// A recessed value well (the board's `vwell`): the number in the mono, its unit after it in
/// the dim sans, the pair centred.
fn value_well(b: &mut Brush, c: &Cx<'_>, r: Rect, text: &str, st: State) {
    let (m, p) = (c.m, c.p);
    let k = m.k;
    b.rrect(r, 3.0 * k, Fill::Solid(p.well));
    let edge = if st.hovered {
        with_alpha(p.acc, 0.6)
    } else {
        p.well_edge
    };
    b.rrect_stroke(r.shrink(0.5 * k), 3.0 * k, k, edge);
    let text = minus(text);
    let (num, unit) = bd::split(&text);
    let ctx = b.ctx().clone();
    let (nw, uw) = pair_width(&ctx, c, 12.0, &text);
    let x0 = r.center().x - (nw + uw) * 0.5 * k;
    let nr = Rect::from_min_max(
        pos2(x0 - 2.0 * k, r.top()),
        pos2(x0 + (nw + 2.0) * k, r.bottom()),
    );
    mono(12.0, p.ink).put_in(b, c.s, m.tk, nr, egui::Align::Center, Src::Str(num));
    if !unit.is_empty() {
        let ur = Rect::from_min_max(
            pos2(x0 + (nw + 4.0) * k, r.top()),
            pos2(x0 + (nw + uw + 2.0) * k, r.bottom()),
        );
        let dim = sans(11.0, p.dim, false);
        dim.put_in(b, c.s, m.tk, ur, egui::Align::Min, Src::Str(unit));
    }
}

// ---- controls ------------------------------------------------------------------------------

/// One number of the instrument, drawn and moved its own way.
pub(super) struct Ctl<'a> {
    pub key: &'a str,
    /// Its place on the screen.
    pub rect: Rect,
    /// Where in `rect` it is typed.
    pub value: fn(Rect, &Style) -> Rect,
    pub paint: bd::Paint<'a>,
    /// What the help line says after its name and value.
    pub tip: Option<&'a str>,
    /// Its name where it is not its parameter's word (a macro's own).
    pub name: Option<&'a str>,
}

/// The number `ctl` on the face: the kit's cell under its picture, its automation,
/// modulation and learn, a source dropped on it, one undo step per gesture. Its reading and
/// its place are noted for the tests.
pub(super) fn number(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    ctl: Ctl<'_>,
) -> egui::Response {
    use crate::kit::automate::{self, Choice, Offer};
    let (s, track, spec, key) = (c.s, c.track, c.spec, ctl.key);
    let Some(info) = spec.kind.param(key) else {
        return ui.allocate_rect(ctl.rect, Sense::hover());
    };
    let (min, max, def, log) = (info.min, info.max, info.default, info.logarithmic);
    let mut v = spec.get(key);
    let mut rings = crate::views::inst::frame::rings_for(spec, key, s);
    let mut mod_rings = [(0.0, Color32::TRANSPARENT); crate::views::modulator::MAX_RINGS];
    let range = (min, max, log);
    let mut w = crate::views::inst::frame::wire(app, track, key, &mut v, range, s, &mut mod_rings);
    rings.extend_from_slice(&mod_rings[..w.n]);
    let name = ctl.name.map_or_else(|| t(info.label_key), str::to_string);
    // A macro keeps 0 … 1 with no unit: it is read, and typed, as a percentage.
    let share = info.key.starts_with("macro");
    let (pkey, unit) = (info.key, if share { "%" } else { info.unit });
    let fmt = move |x: f32, b: &mut String| {
        crate::views::inst::organ::parts::readout(pkey, unit, x, b);
        if b.contains('-') {
            *b = minus(b);
        }
    };
    let mut text = String::new();
    fmt(v, &mut text);
    // Where the playing takes the knob's place, the dot every modulated knob has stands at the
    // value in force.
    let turn = |x: f32| {
        let x = x.clamp(min, max);
        if log {
            (x / min).ln() / (max / min).ln()
        } else {
            (x - min) / (max - min)
        }
    };
    let force = c.play.value(key).filter(|_| w.on);
    let force = force.filter(|x| (turn(*x) - turn(v)).abs() > 0.01);
    let mut sounding = String::new();
    if let Some(x) = force {
        w.offer.live = Some(turn(x));
        hits.live.push((key.to_string(), x));
        fmt(x, &mut sounding);
    }
    let mut cell = controls::Cell::new(v.clamp(min, max), min..=max, def.clamp(min, max))
        .log(log)
        .name(&name)
        .label(Src::Key(info.label_key))
        .format(&fmt)
        .unit(unit)
        .wheel(true)
        .rings(&rings)
        .face(controls::Face {
            size: ctl.rect.size() / s.k,
            value: ctl.value,
            paint: ctl.paint,
        });
    let mut offer = None;
    cell = if w.on {
        offer = Some(Offer {
            automated: w.automated,
            typing: true,
            modulation: Some(w.offer),
        });
        cell.automation(w.automated).modulation(w.offer)
    } else {
        cell.plain()
    };
    let _ = automate::depth_drag(ui, offer);
    let mut area = bd::at(ui, ctl.rect);
    let out = cell.show(&mut area, s);
    let choice = if out.automate {
        Some(Choice::Automate)
    } else {
        out.modulation
    };
    crate::views::inst::frame::wired(app, &w, choice, out.resp.rect);
    if let Some(x) = out.changed {
        let x = x.clamp(min, max);
        if x != spec.get(key) {
            app.set_inst_value(track, key, x, true);
        }
    }
    if out.done {
        app.end_gesture();
    }
    if spec.kind.modulatable(key) {
        if let Some(src) = out.resp.dnd_release_payload::<&'static str>() {
            app.connect_modulation(track, *src, key);
        }
    }
    let why = out
        .resp
        .hovered()
        .then(|| playing_tip(c, key, &sounding))
        .flatten();
    if let Some(tip) = ctl.tip.or(why.as_deref()).filter(|_| out.resp.hovered()) {
        hint::set_text(ui.ctx(), &name, &format!("{text}. {tip}"), Caps::PARAM);
        automate::hint_drive(ui.ctx(), offer);
    }
    hits.read(key, text);
    hits.note(key, out.resp.rect);
    out.resp
}

/// The tip of a number the way of playing leaves without effect, else none.
fn idle_tip(c: &Cx<'_>, key: &str) -> Option<String> {
    use cantus_dsp::arcus::Technique;
    let tech = Technique::from_index(c.spec.get("tech"));
    let bow = matches!(key, "bow.pos" | "bow.force" | "bow.speed");
    let vib = matches!(key, "vib.depth" | "vib.rate" | "vib.delay");
    match tech {
        Technique::Pizzicato if bow => Some(t("face.arcus.tip.pizz_bow")),
        Technique::Pizzicato if vib => Some(t("face.arcus.tip.pizz_vib")),
        Technique::Tremolo if key == "bow.force" => Some(t("face.arcus.tip.trem_force")),
        _ => None,
    }
}

/// What the help line says of a number the playing takes the place of: the value in force
/// (`now`, empty where the knob's own is) and what gives it. The velocity's share is a
/// setting, so it is said at rest too.
fn playing_tip(c: &Cx<'_>, key: &str, now: &str) -> Option<String> {
    use crate::i18n::tf;
    let play = &c.play;
    let why = match key {
        "dyn" => {
            let share = c.spec.get("vel.dyn");
            let by = if play.by(tel::BY_PRESSURE) {
                t("face.arcus.tip.dyn_pressure")
            } else if play.by(tel::BY_CONTROLLER) {
                t("face.arcus.tip.dyn_controller")
            } else if share > 0.995 {
                t("face.arcus.tip.dyn_velocity")
            } else if share > 0.005 {
                let share = format!("{:.0}", share * 100.0);
                tf("face.arcus.tip.dyn_velocity_part", &[("share", &share)])
            } else {
                String::new()
            };
            if play.by(tel::BY_PEDAL) {
                let pedal = t("face.arcus.tip.dyn_pedal");
                format!("{by} {pedal}").trim_start().to_string()
            } else {
                by
            }
        }
        "bow.pos" if play.by(tel::BY_SLIDE) => t("face.arcus.tip.pos_slide"),
        "vib.delay" if play.by(tel::BY_VIBRATO) => t("face.arcus.tip.vib_controller"),
        _ => String::new(),
    };
    let now = if now.is_empty() {
        String::new()
    } else {
        tf("face.arcus.tip.now", &[("value", &now)])
    };
    let tip = format!("{now} {why}").trim().to_string();
    (!tip.is_empty()).then_some(tip)
}

/// How a knob is drawn: its radius, its well's least width, its name's room.
#[derive(Copy, Clone)]
pub(super) struct KnobAt {
    pub r: f32,
    pub well: f32,
    pub room: f32,
}

/// The board's lettering of a knob's name.
fn name_words(p: &ArcusInk) -> Words {
    let mut wd = sans(11.5, p.label, true);
    wd.spacing = 11.5 * 0.02;
    wd
}

/// How far out of a knob two modulations' rings end, and how far from them its name stands at
/// least, board points.
const RINGS: f32 = 10.6;
const CLEAR: f32 = 4.4;

/// The modulation's rings round a knob of `r` points at `c`, the dot of the value in force and
/// the focus, at the board's scale: the kit's are the interface's, and in a window shrunk to
/// the screen they ran over the names. The rings are fine, so two of them ([`RINGS`]) leave
/// the name its room.
fn marks(b: &mut Brush, c: &Cx<'_>, (at, r): (Pos2, f32), s: &Style, st: State, l: &CellLook<'_>) {
    let k = c.m.k;
    let (r, fine) = (r + 5.7 * k, s.scaled(0.7 * k));
    if let Some(look) = bd::look(l) {
        crate::kit::knob::paint_rings(b, at, &fine, st, look, r);
        crate::kit::knob::paint_live(b, at, &fine, st, look, r + 1.9 * k, 2.1 * k);
    }
    if st.focused {
        let rr = r + 4.3 * k;
        crate::kit::focus_ring(
            b,
            Rect::from_center_size(at, Vec2::splat(2.0 * rr)),
            rr,
            &fine,
        );
    }
}

/// The cell `rect` with the face's knob at `at` (screen, radius `rr`) and its value in
/// `well`.
#[allow(clippy::too_many_arguments)]
fn shown(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    key: &str,
    rect: Rect,
    (at, rr, well): (Pos2, f32, Rect),
    value: fn(Rect, &Style) -> Rect,
) {
    let k = c.m.k;
    let paint = |b: &mut Brush, _: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        let (v, d) = bd::look(l).map_or((0.0, 0.0), |q| (q.value, q.default));
        knob_paint(b, k, c.p, at, rr, v, d);
        marks(b, c, (at, rr), s, st, l);
        value_well(b, c, well, l.value, st);
    };
    let tip = idle_tip(c, key);
    let ctl = Ctl {
        key,
        rect,
        value,
        paint: &paint,
        tip: tip.as_deref(),
        name: None,
    };
    number(app, ui, c, hits, ctl);
}

/// From a macro's knob's middle to its name and its value beside it: clear of two rings.
pub(super) const MACRO_NAME: f32 = 20.0 + RINGS + CLEAR;

/// A macro of the bands: the face's knob at (`cx`, `cy`), its value beside it under the
/// name the band writes there; `said` is that name. The cell holds both (the kit cuts what a
/// cell paints outside it), so the band puts the name, the macro's source, over it.
pub(super) fn macro_knob(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    (key, said): (&'static str, &str),
    (cx, cy): (f32, f32),
) {
    const R: f32 = 20.0;
    /// The cell, from the knob's scale to its value's end, and its height; the knob's middle
    /// in it.
    const CELL: (f32, f32) = (101.0, 56.0);
    const MID: f32 = 28.0;
    let k = c.m.k;
    let paint = |b: &mut Brush, _: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        let (v, d) = bd::look(l).map_or((0.0, 0.0), |q| (q.value, q.default));
        let at = c.m.p(cx, cy);
        knob_paint(b, k, c.p, at, R * k, v, d);
        marks(b, c, (at, R * k), s, st, l);
        let value = mono(12.0, c.p.ink);
        put(
            b,
            c,
            value,
            (cx + MACRO_NAME, cy + 13.0),
            Align2::LEFT_CENTER,
            &minus(l.value),
        );
    };
    // It is typed where it is read, beside the knob.
    fn typed(r: Rect, _: &Style) -> Rect {
        let k = r.height() / CELL.1;
        let min = pos2(r.left() + (MID + MACRO_NAME - 2.0) * k, r.center().y);
        Rect::from_min_size(min, vec2(40.0, 18.0) * k)
    }
    let ctl = Ctl {
        key,
        rect: c.m.r(cx - MID, cy - MID, CELL.0, CELL.1),
        value: typed,
        paint: &paint,
        tip: None,
        name: Some(said),
    };
    number(app, ui, c, hits, ctl);
}

/// A knob as the board's `cell`: its name over it, the knob, its well under it; `top` is the
/// cell's.
pub(super) fn under(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    key: &str,
    (cx, top): (f32, f32),
    how: KnobAt,
) {
    let Some(info) = c.spec.kind.param(key) else {
        return;
    };
    let ctx = ui.ctx().clone();
    let (m, r) = (c.m, how.r);
    let wd = name_words(c.p);
    let word = fit_word(&ctx, c, &wd, info.label_key, how.room);
    with_brush(ui.painter(), |b| {
        // A descender stays 4 clear of two modulations' rings round the knob.
        put(b, c, wd, (cx, top + 8.6), Align2::CENTER_CENTER, &word);
    });
    let cy = top + 26.0 + r;
    let mut text = String::new();
    crate::views::inst::organ::parts::readout(info.key, info.unit, c.spec.get(key), &mut text);
    let w = (value_width(&ctx, c, 12.0, &text) + 14.0).max(how.well);
    let well = m.r(cx - w * 0.5, cy + r + 8.0, w, 20.0);
    let at = m.p(cx, cy);
    let half = (w * 0.5).max(r + 6.0) * m.k;
    let rect = Rect::from_min_max(
        pos2(at.x - half, at.y - (r + 6.0) * m.k),
        pos2(at.x + half, well.bottom()),
    );
    // The well is the cell's last 20 board points of 2r + 34.
    fn at13(r: Rect, _: &Style) -> Rect {
        Rect::from_min_max(pos2(r.left(), r.bottom() - r.height() * 20.0 / 60.0), r.max)
    }
    fn at14(r: Rect, _: &Style) -> Rect {
        Rect::from_min_max(pos2(r.left(), r.bottom() - r.height() * 20.0 / 62.0), r.max)
    }
    let value = if r > 13.5 { at14 } else { at13 };
    shown(app, ui, c, hits, key, rect, (at, m.s(r), well), value);
}

/// The two radii [`beside`] draws: the hero's (Dynamic) and the others'.
pub(super) const HERO: f32 = 18.0;
pub(super) const SIDE: f32 = 15.0;
/// How wide [`beside`]'s well is: «2.00 ×», the longest its knobs read, with 5 clear at
/// each side.
const SIDE_WELL: f32 = 50.0;

/// Where [`beside`] puts a knob: its middle, its radius, and where the names and the wells
/// of its column begin.
#[derive(Copy, Clone)]
pub(super) struct SideAt {
    pub at: (f32, f32),
    pub r: f32,
    pub names: f32,
    /// How wide its name may be.
    pub room: f32,
    /// The key of the name written, where it is not the number's own.
    pub word: Option<&'static str>,
}

/// A knob as the board's `side_cell`: the knob, its name and its well beside it.
pub(super) fn beside(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    c: &Cx<'_>,
    hits: &mut Hits,
    key: &str,
    how: SideAt,
) {
    let Some(info) = c.spec.kind.param(key) else {
        return;
    };
    let ctx = ui.ctx().clone();
    let (m, r, x) = (c.m, how.r, how.names);
    let (cx, cy) = how.at;
    let wd = name_words(c.p);
    let word = fit_word(&ctx, c, &wd, how.word.unwrap_or(info.label_key), how.room);
    with_brush(ui.painter(), |b| {
        put(b, c, wd, (x, cy - 5.0), Align2::LEFT_CENTER, &word);
    });
    let well = m.r(x, cy + 2.0, SIDE_WELL, 20.0);
    // From the knob's ring (r + 8) to the well's end.
    let (left, top) = (cx - r - 8.0, cy - r - 8.0);
    let rect = m.r(left, top, x + SIDE_WELL - left, 2.0 * r + 16.0);
    // The well is the cell's right end, and its last board points down from its middle.
    fn typed(q: Rect, r: f32) -> Rect {
        let k = q.height() / (2.0 * r + 16.0);
        let min = pos2(q.right() - SIDE_WELL * k, q.top() + (r + 10.0) * k);
        Rect::from_min_size(min, vec2(SIDE_WELL, 20.0) * k)
    }
    fn hero(q: Rect, _: &Style) -> Rect {
        typed(q, HERO)
    }
    fn side(q: Rect, _: &Style) -> Rect {
        typed(q, SIDE)
    }
    let value = if r > 16.5 { hero } else { side };
    let at = (m.p(cx, cy), m.s(r), well);
    shown(app, ui, c, hits, key, rect, at, value);
}
