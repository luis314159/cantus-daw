//! Vetus as **the deck** (round 51, seventh batch; ADR 0190's way; the approved board
//! `docs/round51/faces7/vetus-A.png`, «Pletina»). Three windows over six columns: on the
//! left the object — the cassette or the record of the ⋯ menu — with the wow and flutter
//! under it as the pitch they made in the last two seconds; in the middle Character, the
//! hero, its scale the year it dates the tape with; on the right what comes out. Under
//! them the six modules stand in the signal's order, each under its own lever.
//!
//! Character's reach is drawn where it lands: a hollow ring on every dial it moves, and the
//! figures of both windows are the settings the engine runs (`VetusSettings::aged`).
//! Nothing moves on its own: with nothing playing the trace holds and the face asks for no
//! frame (ADR 0106). The cards of before stay as *Classic* in the ⋯ menu (`unit_views`:
//! `{"vetus.face": "classic"}` — `"vetus"` alone keeps the object, as it always has).

use super::super::board::{self as bd, Map};
use super::super::host::FxHost;
use super::super::{controls, frame, modfx};
use super::paint::{self, sans, Dial, KeyLook};
use super::record::{self, Look};
use super::trace::Trace;
use super::{modules, out, spectrum, tape, State};
use crate::kit::cell::CellLook;
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::VetusInk;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, State as KitState, Style};
use cantus_core::EffectParamInfo;
use cantus_dsp::vetus::{t, VetusSettings};
use egui::{pos2, vec2, Align2, Rect, Sense, Vec2};

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1120.0, 800.0);

/// The six modules in the signal's order: their column (board x and width), their switch,
/// their name, their switch's help.
pub const MODULES: [Module; 6] = [
    module(12.0, 130.0, "bits.on", "vetus.card.bits"),
    module(156.0, 148.0, "rate.on", "vetus.card.rate"),
    module(318.0, 224.0, "wob.on", "vetus.card.wobble"),
    module(556.0, 90.0, "age.on", "vetus.card.age"),
    module(660.0, 220.0, "noise.on", "vetus.card.noise"),
    module(894.0, 214.0, "tone.on", "vetus.card.tone"),
];
/// The columns' top and foot, and the last row their keys share.
const TOP: f32 = 476.0;
const FOOT: f32 = 770.0;
const LAST: f32 = TOP + 262.0;

#[derive(Copy, Clone, Debug)]
pub struct Module {
    x: f32,
    w: f32,
    pub key: &'static str,
    name: &'static str,
}

const fn module(x: f32, w: f32, key: &'static str, name: &'static str) -> Module {
    Module { x, w, key, name }
}

/// A dial of the face, where the board draws it (`knob_cell`): its name's baseline at
/// `top + 9`, its centre `top + 26 + r` down, its well `ww` wide [`UNDER`] it.
#[derive(Copy, Clone, Debug)]
pub struct Knob {
    pub key: &'static str,
    cx: f32,
    top: f32,
    r: f32,
    ww: f32,
    label: &'static str,
    tip: &'static str,
    /// The module it belongs to (its place in [`MODULES`]).
    of: Option<usize>,
    well: fn(Rect, &Style) -> Rect,
}

const WELL_H: f32 = 21.0;
/// From a dial's foot to its well.
const UNDER: f32 = 9.0;

/// The well at the foot of a cell, `W` board points wide, centred across it (the cells type
/// their value there).
fn well_fn<const W: u32>(r: Rect, s: &Style) -> Rect {
    let (w, h) = (W as f32 * s.k, WELL_H * s.k);
    Rect::from_min_size(pos2(r.center().x - w * 0.5, r.bottom() - h), vec2(w, h))
}

const fn kn<const W: u32>(
    key: &'static str,
    (cx, top, r): (f32, f32, f32),
    label: &'static str,
    tip: &'static str,
    of: Option<usize>,
) -> Knob {
    Knob {
        key,
        cx,
        top,
        r,
        ww: W as f32,
        label,
        tip,
        of,
        well: well_fn::<W>,
    }
}

/// The modules' two rows of dials.
const R1: f32 = TOP + 35.0;
const R2: f32 = TOP + 140.0;

/// The top of the tall groups of keys, their names level with the second row's.
const GROUP: f32 = R2 + 15.0;
/// The keys of the tall groups and Dither: how tall, how far apart. Four of them end level
/// with the row at the foot, so every column's keys share their lines.
const KEY_H: f32 = 28.0;
const KEY_GAP: f32 = 7.0;
/// From a key's middle down to its word's baseline.
const KEY_FOOT: f32 = 4.3;

/// The dials: Mix and Output beside Character, then the modules' in the signal's order.
pub const KNOBS: [Knob; 19] = [
    kn::<64>(
        "mix",
        (514.0, 360.0, 20.0),
        "face.vetus.mix",
        "face.vetus.mix_tip",
        None,
    ),
    kn::<64>(
        "out",
        (606.0, 360.0, 20.0),
        "face.vetus.out",
        "face.vetus.out_tip",
        None,
    ),
    kn::<70>(
        "bits.depth",
        (77.0, R1, 21.0),
        "vetus.l.bits",
        "face.vetus.bits_tip",
        Some(0),
    ),
    kn::<70>(
        "rate.hz",
        (230.0, R1, 21.0),
        "vetus.l.rate",
        "face.vetus.rate_tip",
        Some(1),
    ),
    kn::<62>(
        "wow",
        (359.0, R1, 21.0),
        "vetus.l.wow",
        "face.vetus.wow_tip",
        Some(2),
    ),
    kn::<62>(
        "wow.rate",
        (430.0, R1, 21.0),
        "face.vetus.wow_rate",
        "face.vetus.wow_rate_tip",
        Some(2),
    ),
    kn::<62>(
        "wow.drift",
        (501.0, R1, 21.0),
        "vetus.l.drift",
        "face.vetus.drift_tip",
        Some(2),
    ),
    kn::<62>(
        "flut",
        (359.0, R2, 21.0),
        "vetus.l.flutter",
        "face.vetus.flut_tip",
        Some(2),
    ),
    kn::<62>(
        "flut.rate",
        (430.0, R2, 21.0),
        "face.vetus.flut_rate",
        "face.vetus.flut_rate_tip",
        Some(2),
    ),
    kn::<62>(
        "age.drop",
        (601.0, R1, 21.0),
        "vetus.l.dropouts",
        "face.vetus.drop_tip",
        Some(3),
    ),
    kn::<62>(
        "age.wear",
        (601.0, R2, 21.0),
        "vetus.l.wear",
        "face.vetus.wear_tip",
        Some(3),
    ),
    kn::<62>(
        "crackle",
        (712.0, R1, 21.0),
        "vetus.l.crackle",
        "face.vetus.crackle_tip",
        Some(4),
    ),
    kn::<62>(
        "hiss",
        (828.0, R1, 21.0),
        "vetus.l.hiss",
        "face.vetus.hiss_tip",
        Some(4),
    ),
    kn::<62>(
        "hum",
        (712.0, R2, 21.0),
        "vetus.l.hum",
        "face.vetus.hum_tip",
        Some(4),
    ),
    kn::<62>(
        "noise.follow",
        (828.0, R2, 21.0),
        "vetus.l.follow",
        "face.vetus.follow_tip",
        Some(4),
    ),
    kn::<62>(
        "tone.lo",
        (949.0, R1, 21.0),
        "vetus.l.low",
        "face.vetus.lo_tip",
        Some(5),
    ),
    kn::<62>(
        "tone.hi",
        (1053.0, R1, 21.0),
        "vetus.l.high",
        "face.vetus.hi_tip",
        Some(5),
    ),
    kn::<62>(
        "tone.res",
        (1063.0, R2, 21.0),
        "vetus.l.res",
        "face.vetus.res_tip",
        Some(5),
    ),
    HERO,
];

/// Character's dial: no name of its own (its plate says it), its scale the years.
const HERO: Knob = kn::<76>("char", (560.0, 88.0, 52.0), "", "face.vetus.char_tip", None);
/// The hero's well stands lower, clear of its years.
const HERO_WELL: f32 = 240.0;

impl Knob {
    fn c(&self) -> (f32, f32) {
        (self.cx, self.top + 26.0 + self.r)
    }

    fn well(&self) -> (f32, f32, f32, f32) {
        let y = if self.label.is_empty() {
            HERO_WELL
        } else {
            self.c().1 + self.r + UNDER
        };
        (self.cx - self.ww * 0.5, y, self.ww, WELL_H)
    }

    /// Its cell (board): from its name to its well's foot.
    fn rect(&self) -> (f32, f32, f32, f32) {
        let half = (self.ww * 0.5).max(self.r + 9.0);
        let (_, wy, _, wh) = self.well();
        (
            self.cx - half,
            self.top - 1.0,
            2.0 * half,
            wy + wh - self.top + 1.0,
        )
    }
}

/// A row or a column of keys on a stepped parameter.
#[derive(Copy, Clone, Debug)]
pub struct Keys {
    pub key: &'static str,
    /// Its place (board) and how many keys stand side by side.
    at: (f32, f32, f32, f32),
    across: usize,
    gap: f32,
    size: f32,
    labels: &'static [&'static str],
    /// The group's name and where its baseline is.
    name: (&'static str, f32),
    of: usize,
}

/// The five groups of keys.
pub const KEYS: [Keys; 5] = [
    Keys {
        key: "bits.mode",
        at: (24.0, GROUP, 106.0, 3.0 * KEY_H + 2.0 * KEY_GAP),
        across: 1,
        gap: KEY_GAP,
        size: 12.0,
        labels: &[
            "vetus.bits_mode.0",
            "vetus.bits_mode.1",
            "vetus.bits_mode.2",
        ],
        name: ("face.vetus.quantiser", GROUP - 6.0),
        of: 0,
    },
    Keys {
        key: "rate.filter",
        at: (168.0, GROUP, 124.0, 3.0 * KEY_H + 2.0 * KEY_GAP),
        across: 1,
        gap: KEY_GAP,
        size: 12.0,
        labels: &[
            "vetus.rate_filter.0",
            "vetus.rate_filter.1",
            "vetus.rate_filter.2",
        ],
        name: ("face.vetus.filters", GROUP - 6.0),
        of: 1,
    },
    Keys {
        key: "hiss.kind",
        at: (672.0, LAST, 93.0, 24.0),
        across: 2,
        gap: 3.0,
        size: 11.0,
        labels: &["vetus.hiss_kind.0", "vetus.hiss_kind.1"],
        name: ("vetus.l.hiss_kind", LAST - 5.0),
        of: 4,
    },
    Keys {
        key: "hum.hz",
        at: (775.0, LAST, 93.0, 24.0),
        across: 2,
        gap: 3.0,
        size: 11.0,
        labels: &["vetus.hum_hz.0", "vetus.hum_hz.1"],
        name: ("vetus.l.mains", LAST - 5.0),
        of: 4,
    },
    Keys {
        key: "tone.medium",
        at: (906.0, GROUP, 110.0, 4.0 * KEY_H + 3.0 * KEY_GAP),
        across: 1,
        gap: KEY_GAP,
        size: 12.0,
        labels: &super::MEDIUM_KEYS,
        name: ("face.vetus.medium", GROUP - 6.0),
        of: 5,
    },
];

/// The two latching keys with a lever: Dither (its word beside it), Sync (under it).
const DITHER: (f32, f32, f32, f32) = (24.0, GROUP + 3.0 * (KEY_H + KEY_GAP), 106.0, KEY_H);
const SYNC: (f32, f32, f32, f32) = (468.0, R2 + 24.0, 66.0, 46.0);

/// Where each control was drawn last frame (tests point at them).
#[derive(Clone, Debug)]
pub struct Hits {
    /// The dials, by [`KNOBS`]' order.
    pub knobs: [Rect; KNOBS.len()],
    /// The modules' levers, in the signal's order.
    pub levers: [Rect; MODULES.len()],
    /// The keys, by [`KEYS`]' order, each group's in its own.
    pub keys: [Vec<Rect>; KEYS.len()],
    pub dither: Rect,
    pub sync: Rect,
    /// The object: the middle it turns round, how far the drag reaches.
    pub object: (egui::Pos2, f32),
    /// The plot of what comes out.
    pub plot: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            knobs: [n; KNOBS.len()],
            levers: [n; MODULES.len()],
            keys: Default::default(),
            dither: n,
            sync: n,
            object: (pos2(0.0, 0.0), 0.0),
            plot: n,
        }
    }
}

impl Hits {
    pub fn knob(&self, key: &str) -> Rect {
        let i = KNOBS.iter().position(|k| k.key == key);
        i.map_or(Rect::NOTHING, |i| self.knobs[i])
    }

    pub fn group(&self, key: &str) -> &[Rect] {
        let i = KEYS.iter().position(|k| k.key == key);
        match i {
            Some(i) => self.keys[i].as_slice(),
            None => &[],
        }
    }
}

/// What the deck remembers between frames.
#[derive(Debug, Default)]
pub struct Deck {
    pub hits: Hits,
    pub trace: Trace,
    /// Words made from numbers each frame, into a buffer kept here.
    buf: String,
}

impl Deck {
    /// The pitch is followed: frames wanted.
    pub fn live(&self) -> bool {
        self.trace.live()
    }
}

/// The year Character dates the tape with: 2026 at 0, a century back at 100 %.
pub fn year(character: f32) -> i32 {
    2026 - (character.clamp(0.0, 1.0) * 100.0).round() as i32
}

/// Where `v` stands on its parameter's travel, 0 … 1.
fn travel(info: &EffectParamInfo, v: f32) -> f32 {
    use cantus_dsp::math::ln;
    let (a, z) = (info.min, info.max);
    let f = if info.logarithmic && a > 0.0 {
        ln(v.max(a) / a) / ln(z / a)
    } else {
        (v - a) / (z - a)
    };
    f.clamp(0.0, 1.0)
}

/// What Character leaves of a setting, for the keys it ages in a module that is on.
fn aged(key: &str, e: &VetusSettings) -> Option<f32> {
    let (on, v) = match key {
        "bits.depth" => (e.bits_on, e.bits),
        "rate.hz" => (e.rate_on, e.rate_hz),
        "wow" => (e.wob_on, e.wow_ct),
        "flut" => (e.wob_on, e.flut_ct),
        "age.drop" => (e.age_on, e.age.drop),
        "age.wear" => (e.age_on, e.age.wear),
        "crackle" => (e.noise_on, e.noise.crackle),
        "hiss" => (e.noise_on, e.noise.hiss),
        "tone.lo" => (e.tone_on, e.lo),
        "tone.hi" => (e.tone_on, e.hi),
        "tone.res" => (e.tone_on, e.res),
        _ => return None,
    };
    on.then_some(v)
}

/// Whether what stands in `module` works on the sound: its lever is up and the unit runs
/// (bypassed, every plate sleeps: a glance at the face says so, not only the header's lamp).
fn on(host: &dyn FxHost, module: Option<usize>) -> bool {
    host.bypassed() != Some(true) && module.is_none_or(|i| host.spec().get(MODULES[i].key) >= 0.5)
}

// ---- the face --------------------------------------------------------------------------

/// Everything the deck draws and reaches, in `body`.
pub fn body_ui(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    sr: f32,
) {
    let m = Map::window_of(body, WINDOW.0, WINDOW.1);
    let s = modfx::body(s).scaled(m.k);
    let p = paint::inks(&s);
    let mut d = std::mem::take(&mut st.deck);
    d.trace.hear(tel, ui.input(|i| i.time));
    st.groove.update(host.pairs());
    spectrum::update(&mut st.spectrum, host.pairs(), host.sample_rate());
    // The instruments first: a drag shows the frame it moves.
    d.hits.object = object_edit(host, st, ui, &m);
    let map = out::map(&m);
    d.hits.plot = map.plot;
    spectrum::edit(host, &mut st.spectrum, ui, map, m.k);
    let set = cantus_engine::fx::vetus::settings(host.spec());
    let e = set.aged();
    let mut look = Look::of(&set, tel, d.live());
    // The reels stand where the song does, playing or not.
    look.turn = tel[t::TURN];
    look.year = year(set.character).to_string();
    with_brush(&ui.painter_at(body), |b| {
        paint::case(b, &s, &m, &p, body);
        printed(b, &s, &m, &p, &*host);
        paint::glass(b, &m, &p, tape::GLASS);
        tape::object(b, &s, &m, &p, &look, &st.groove, &mut d.buf);
        tape::speed(b, &s, &m, &p, &d.trace, &mut d.buf);
        tape::pitch(b, &s, &m, &p, &look, &d.trace, &mut d.buf);
        paint::glass(b, &m, &p, out::GLASS);
        out::show(b, &s, &m, &p, &st.spectrum, &set, sr, &mut d.buf);
        dated(b, &s, &m, &p, &look.year);
    });
    let trace = tape::trace_rect(&m);
    let over = ui.interact(trace, ui.id().with("vetus-trace"), Sense::hover());
    if over.hovered() {
        let (name, tip) = ("vetus.card.wobble", "face.vetus.trace_tip");
        hint::set_text(ui.ctx(), frame::tr(name), frame::tr(tip), Caps::NONE);
    }
    for (kn, r) in KNOBS.iter().zip(d.hits.knobs.iter_mut()) {
        *r = cell(host, ui, &s, &m, &p, kn, &e);
    }
    for (module, r) in MODULES.iter().zip(d.hits.levers.iter_mut()) {
        *r = lever(host, ui, &s, &m, &p, module);
    }
    for (group, rects) in KEYS.iter().zip(d.hits.keys.iter_mut()) {
        keys(host, ui, &s, &m, &p, group, rects);
    }
    let (dither, sync) = ("fx.vetus.bits.dither", "vetus.l.sync");
    d.hits.dither = latch(host, ui, &s, &m, &p, ("bits.dither", dither, 0), DITHER);
    d.hits.sync = latch(host, ui, &s, &m, &p, ("wow.sync", sync, 2), SYNC);
    st.record = Some(m.r(tape::SHELL.0, tape::SHELL.1, tape::SHELL.2, tape::SHELL.3));
    st.plot = Some(map.plot);
    st.deck = d;
}

/// The object turned back by hand: the record round its spindle, the cassette round its
/// window. Its middle and its reach.
fn object_edit(host: &mut dyn FxHost, st: &mut State, ui: &egui::Ui, m: &Map) -> (egui::Pos2, f32) {
    if super::shows_record() {
        let r = tape::table(m);
        record::edit(host, st, ui, r);
        let g = record::geo(r);
        return (g.c, g.r * 1.05);
    }
    let (c, reach) = tape::grip(m);
    record::edit_at(host, st, ui, c, reach);
    let hot = ui.input(|i| i.pointer.hover_pos());
    let over = Rect::from_center_size(c, Vec2::splat(2.0 * reach));
    if st.turning.is_some() || (hot.is_some() && ui.rect_contains_pointer(over)) {
        let (tip, how) = ("face.vetus.cassette_tip", "vetus.record_how");
        hint::set_text(ui.ctx(), frame::tr(tip), frame::tr(how), Caps::NONE);
    }
    (c, reach)
}

/// What is printed on the case: the plates, their names, the way between the modules.
fn printed(b: &mut Brush, s: &Style, m: &Map, p: &VetusInk, host: &dyn FxHost) {
    let object = if super::shows_record() {
        "vetus.card.record"
    } else {
        "vetus.card.cassette"
    };
    for (x, w, name) in [
        (12.0, 440.0, object),
        (462.0, 196.0, "vetus.card.character"),
        (668.0, 440.0, "vetus.spec.title"),
    ] {
        paint::plate(b, m, p, (x, 46.0, w, 420.0), !on(host, None));
        let end = x + w - 12.0;
        paint::head(b, s, m, p, (x + 12.0, 68.0), end, Src::Key(name));
    }
    for (i, module) in MODULES.iter().enumerate() {
        let (x, w) = (module.x, module.w);
        let off = !on(host, Some(i));
        paint::plate(b, m, p, (x, TOP, w, FOOT - TOP), off);
        let at = (x + 28.0, TOP + 22.0);
        paint::head(b, s, m, p, at, x + w - 10.0, Src::Key(module.name));
        if i + 1 < MODULES.len() {
            paint::arrow(b, m, p, (x + w + 7.0, TOP + 18.0));
        }
    }
    for g in &KEYS {
        let (name, y) = g.name;
        let room = if g.key == "hum.hz" {
            98.0
        } else {
            g.at.2 + 8.0
        };
        paint::sub(b, s, m, p, (g.at.0, y), room, Src::Key(name));
    }
}

/// What Character says in words: its dial's three years, the year it dates the tape with,
/// and what the hollow rings are.
fn dated(b: &mut Brush, s: &Style, m: &Map, p: &VetusInk, year: &str) {
    let (cx, cy) = HERO.c();
    let c = Align2::CENTER_CENTER;
    let years = paint::mono(11.0, p.dim);
    for (v, word, dx, dy) in [
        (0.0f32, "2026", -8.0, 8.0),
        (0.5, "1976", 0.0, 0.0),
        (1.0, "1926", 8.0, 8.0),
    ] {
        let a = crate::kit::board::ang(v);
        let r = HERO.r + 21.0;
        let at = (cx + r * a.cos() + dx, cy + r * a.sin() + dy);
        years.put(b, s, m, at, 40.0, c, Src::Str(word));
    }
    let big = paint::mono(22.0, p.ink);
    big.put(b, s, m, (cx, 292.0), 90.0, c, Src::Str(year));
    let what = if super::shows_record() {
        "face.vetus.record_year"
    } else {
        "face.vetus.tape_year"
    };
    let small = sans(11.0, p.dim);
    small.put(b, s, m, (cx, 309.0), 170.0, c, Src::Key(what));
    paint::aged_mark(b, m, p, m.p(cx - 66.0, 329.0));
    for (y, key) in [(333.0, "face.vetus.takes"), (347.0, "face.vetus.setting")] {
        let l = Align2::LEFT_CENTER;
        small.put(b, s, m, (cx - 58.0, y), 140.0, l, Src::Key(key));
    }
}

/// The readout a key writes (`None`: the unit's plain one).
fn pill_of(key: &str) -> Option<fn(f32, &mut String)> {
    match key {
        "bits.depth" => Some(super::bits_pill),
        "wow" | "flut" => Some(modules::depth_pill),
        "wow.div" => Some(modules::div_pill),
        "out" => Some(modfx::db_pill),
        _ => None,
    }
}

/// A dial on its parameter: the kit's cell with every gesture (drag, wheel, keys, typing,
/// reset, its menu, learn, modulation), one undo step a gesture; its help while pointed at.
/// Its rect on screen.
fn cell(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &VetusInk,
    kn: &Knob,
    e: &VetusSettings,
) -> Rect {
    let (x, y, w, h) = kn.rect();
    let r = m.r(x, y, w, h);
    let spec = host.spec();
    // The wow's rate in beats while it is synced, in Hz while it is free.
    let key = if kn.key == "wow.rate" && spec.get("wow.sync") >= 0.5 {
        "wow.div"
    } else {
        kn.key
    };
    let Some(info) = spec.param(key) else {
        return r;
    };
    let v = spec.get(key);
    let off = !on(&*host, kn.of);
    let mark = aged(key, e).map(|v| travel(info, v));
    let hero = kn.label.is_empty();
    let face = |b: &mut Brush, _: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        let Some(kl) = bd::look(l) else {
            return;
        };
        let off = off || st.disabled;
        if !hero {
            let name = sans(12.0, p.label);
            let at = (kn.cx, kn.top + 9.0);
            name.put_level(
                b,
                s,
                m,
                at,
                110.0,
                Align2::CENTER_CENTER,
                Src::Key(kn.label),
            );
        }
        let (cx, cy) = kn.c();
        let c = m.p(cx, cy);
        let dial = Dial {
            v: kl.value,
            default: kl.default,
            aged: mark.filter(|_| !off),
            off,
            hot: st.hovered || st.active,
        };
        paint::dial(b, m, p, c, kn.r, dial);
        let size = if hero { 13.0 } else { 12.5 };
        paint::vwell(b, s, m, p, kn.well(), l.value, size, off);
        bd::marks(b, c, (kn.r + 7.0) * m.k, s, st, l);
    };
    let pill = pill_of(key);
    let mut ui_c = bd::at(ui, r);
    let mut c = controls::Cell::param(info, v)
        .size(controls::Size::M)
        .face(controls::Face {
            size: r.size() / s.k,
            value: kn.well,
            paint: &face,
        });
    if let Some(f) = &pill {
        c = c.format(f);
    }
    let out = c.show_in(&mut ui_c, s, host, key);
    if let Some(v) = out.changed {
        host.set(key, v, Some(key));
    }
    if out.done {
        host.end_gesture();
    }
    if out.resp.hovered() && !out.resp.dragged() {
        let name = frame::tr(info.label_key);
        hint::set_text(ui.ctx(), name, frame::tr(kn.tip), Caps::PARAM);
    }
    r
}

/// A module's switch: its lever and its name, the whole of the plate's head.
fn lever(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &VetusInk,
    module: &Module,
) -> Rect {
    let words = paint::head_words(p);
    let name_w = paint::text_w(ui.ctx(), s, m, &words, Src::Key(module.name));
    let r = m.r(module.x + 5.0, TOP + 4.0, 27.0 + name_w, 29.0);
    let lit = host.spec().get(module.key) >= 0.5;
    let name = param_name(host, module.key);
    let resp = ui.interact(r, ui.id().with(("vetus-lever", module.key)), Sense::click());
    let kind = egui::WidgetType::Checkbox;
    resp.widget_info(|| egui::WidgetInfo::selected(kind, true, lit, name));
    let learnt = controls::stepped_offer(ui, s, host, module.key, name, &resp);
    if resp.clicked() && !learnt {
        host.set(module.key, if lit { 0.0 } else { 1.0 }, None);
    }
    if resp.hovered() {
        let tip = frame::tr("face.vetus.lever_tip");
        hint::set_text(ui.ctx(), name, tip, Caps::NONE);
    }
    with_brush(ui.painter(), |b| {
        paint::bat(b, m, p, (module.x + 16.0, TOP + 19.0), lit);
        if resp.has_focus() {
            focus_ring(b, r, 4.0 * m.k, s);
        }
    });
    r
}

fn param_name(host: &dyn FxHost, key: &str) -> &'static str {
    let info = host.spec().param(key);
    info.map_or("", |i| frame::tr(i.label_key))
}

/// A group of lamp keys on a stepped parameter: the lit one its value now. A medium brings
/// its band with it, one undo step for both.
fn keys(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &VetusInk,
    g: &Keys,
    rects: &mut Vec<Rect>,
) {
    let now = host.spec().get(g.key).round().max(0.0) as usize;
    let off = !on(&*host, Some(g.of));
    let name = param_name(host, g.key);
    let rows = g.labels.len().div_ceil(g.across);
    let (x, y, w, h) = g.at;
    let kw = (w - g.gap * (g.across - 1) as f32) / g.across as f32;
    let kh = (h - g.gap * (rows - 1) as f32) / rows as f32;
    rects.clear();
    for (i, label) in g.labels.iter().enumerate() {
        let at = (
            x + (i % g.across) as f32 * (kw + g.gap),
            y + (i / g.across) as f32 * (kh + g.gap),
            kw,
            kh,
        );
        let r = m.r(at.0, at.1, at.2, at.3);
        let resp = ui.interact(r, ui.id().with(("vetus-key", g.key, i)), Sense::click());
        let kind = egui::WidgetType::RadioButton;
        resp.widget_info(|| egui::WidgetInfo::selected(kind, true, i == now, frame::tr(label)));
        let learnt = controls::stepped_offer(ui, s, host, g.key, name, &resp);
        if resp.clicked() && !learnt && i != now {
            if g.key == "tone.medium" {
                modules::choose_medium(host, i);
            } else {
                host.set(g.key, i as f32, None);
            }
        }
        if resp.hovered() {
            let tip = frame::tr(modules::tip_of(label));
            hint::set_text(ui.ctx(), frame::tr(label), tip, Caps::NONE);
        }
        with_brush(ui.painter(), |b| {
            let lit = i == now;
            let look = KeyLook {
                lit,
                hot: resp.hovered(),
                down: resp.is_pointer_button_down_on(),
                off,
            };
            paint::key(b, m, p, at, look);
            let words = sans(g.size, paint::key_ink(p, lit, off));
            let words = if lit { words.strong() } else { words };
            let base = (at.0 + kw * 0.5, at.1 + kh * 0.5 + KEY_FOOT);
            let c = Align2::CENTER_CENTER;
            words.put_level(b, s, m, base, kw - 4.0, c, Src::Key(label));
            if resp.has_focus() {
                focus_ring(b, r, 3.0 * m.k, s);
            }
        });
        rects.push(r);
    }
}

/// A latching key with a small lever, up when on: `(its parameter, its word, its module)`.
/// A tall one carries its word under the lever.
fn latch(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &VetusInk,
    (key, label, of): (&'static str, &'static str, usize),
    at: (f32, f32, f32, f32),
) -> Rect {
    let (x, y, w, h) = at;
    let r = m.r(x, y, w, h);
    let lit = host.spec().get(key) >= 0.5;
    let off = !on(&*host, Some(of));
    let name = param_name(host, key);
    let resp = ui.interact(r, ui.id().with(("vetus-latch", key)), Sense::click());
    let kind = egui::WidgetType::Checkbox;
    resp.widget_info(|| egui::WidgetInfo::selected(kind, true, lit, name));
    let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
    if resp.clicked() && !learnt {
        host.set(key, if lit { 0.0 } else { 1.0 }, None);
    }
    if resp.hovered() {
        let tip = match key {
            "wow.sync" => "face.vetus.sync_tip",
            _ => "face.vetus.dither_tip",
        };
        hint::set_text(ui.ctx(), name, frame::tr(tip), Caps::NONE);
    }
    with_brush(ui.painter(), |b| {
        let look = KeyLook {
            lit: false,
            hot: resp.hovered(),
            down: resp.is_pointer_button_down_on(),
            off,
        };
        paint::key(b, m, p, at, look);
        let weight = if lit {
            crate::kit::skin::Weight::SemiBold
        } else {
            crate::kit::skin::Weight::Regular
        };
        let tall = h > 40.0;
        let words = paint::caps(if tall { 11.0 } else { 12.0 }, p.label, weight, 0.04);
        let c = Align2::CENTER_CENTER;
        if tall {
            // The lever's nut keeps its place whichever way it points.
            paint::bat(b, m, p, (x + w * 0.5, y + 16.0), lit);
            let at = (x + w * 0.5, y + h - 6.0);
            words.put(b, s, m, at, w - 2.0, c, Src::Key(label));
        } else {
            paint::bat(b, m, p, (x + 14.0, y + h * 0.5), lit);
            let at = (x + 24.0 + (w - 28.0) * 0.5, y + h * 0.5 + KEY_FOOT);
            words.put_level(b, s, m, at, w - 30.0, c, Src::Key(label));
        }
        if resp.has_focus() {
            focus_ring(b, r, 3.0 * m.k, s);
        }
    });
    r
}

#[cfg(test)]
mod tests {
    use super::*;
    use cantus_core::EffectSpec;

    /// The year at Character's ends and at the board's 35 %.
    #[test]
    fn character_dates_the_tape() {
        assert_eq!([0.0, 0.35, 0.5, 1.0].map(year), [2026, 1991, 1976, 1926]);
    }

    /// Every parameter of Vetus has its control on the deck, once.
    #[test]
    fn every_parameter_has_its_control() {
        let mut here: Vec<&str> = KNOBS.iter().map(|k| k.key).collect();
        here.extend(MODULES.iter().map(|m| m.key));
        here.extend(KEYS.iter().map(|k| k.key));
        here.extend(["bits.dither", "wow.sync", "wow.div"]);
        here.sort_unstable();
        let spec = EffectSpec::new(cantus_core::EffectKind::LoFi);
        let mut all: Vec<&str> = spec.kind.params().iter().map(|i| i.key).collect();
        all.sort_unstable();
        assert_eq!(here, all);
    }

    /// The hollow rings are the engine's settings on the dials' own travel.
    #[test]
    fn the_rings_are_what_the_engine_runs() {
        let set = VetusSettings {
            bits_on: true,
            bits: 8.0,
            character: 0.35,
            ..VetusSettings::default()
        };
        let e = set.aged();
        assert_eq!(aged("bits.depth", &e), Some(e.bits));
        assert_eq!(aged("wow", &e), None, "a module that is off is not aged");
        assert_eq!(aged("mix", &e), None);
        let spec = EffectSpec::new(cantus_core::EffectKind::LoFi);
        let info = spec.param("rate.hz").unwrap();
        assert!((travel(info, info.min)).abs() < 1e-6);
        assert!((travel(info, info.max) - 1.0).abs() < 1e-6);
        let mid = (info.min * info.max).sqrt();
        assert!((travel(info, mid) - 0.5).abs() < 1e-3);
    }
}
