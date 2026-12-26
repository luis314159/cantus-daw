//! Purus as **drawers** (round 51, sixth batch; ADR 0190's way; the approved board
//! `docs/round51/faces6/purus-A.png`, «Cajones»): the restorer's bench on its green cutting
//! mat, the spectrogram a wide window across the top (what is heard warm, what each repair
//! took out blue, the hum's harmonics marked on its scale), and under it three full-width
//! drawers, one per repair, each the same instrument — its bat lever and lamp, its name and
//! what it does now, its own picture from its law (the hum's comb of notches with the first
//! magnified; the clicks' last six seconds and how a click is rebuilt; the room's tail
//! before and after with the early part kept), its keys, and every knob of its card at full
//! size in one row; the bench's Output by the engraved maker's plate.
//!
//! The spectrogram, the hum's needles, the clicks and the decay are today's meters
//! ([`super::picture`]); the notches and the tail's reduction the settings through the
//! unit's laws. The scale by the spectrogram and the room's tail keep today's drags (the
//! fundamental; the reduction and the early mark). When nothing moves the face rests and
//! asks for no frame (ADR 0192). The cards of before stay as *Classic* in the ⋯ menu
//! (`unit_views`: `{"purus": "classic"}`).

use super::super::board::Map;
use super::super::controls;
use super::super::frame;
use super::super::host::FxHost;
use super::super::modfx;
use super::cajones_glass::{self as glass, Now};
use super::cajones_parts::{self as parts, dk, Kn};
use super::{lit, one_of, picture, Act, State};
use crate::kit::color::with_alpha;
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{PurusInk, PurusPal, PURUS_ROOMS};
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, Style};
use cantus_engine::fx::purus::t;
use egui::{Align2, Rect, Sense};
use std::fmt::Write as _;

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1340.0, 940.0);

/// The drawers' tops (board): the hum's, the clicks', the room's.
const DRAWERS: [f32; 3] = [346.0, 532.0, 718.0];

/// The knobs: each drawer's in one row, 102 points apart, its wells as far from the
/// picture as from the drawer's right edge; and the bench's Output.
const KNOBS: [Kn; 18] = [
    // Hum removal.
    dk("hmode", "purus.l.mode", 640.0, 386.0),
    dk("hhz", "purus.l.fundamental", 742.0, 386.0),
    dk("hharm", "purus.l.harmonics", 844.0, 386.0),
    dk("hdepth", "purus.l.depth", 946.0, 386.0),
    dk("hwidth", "purus.l.width", 1048.0, 386.0),
    dk("hmix", "purus.l.mix", 1150.0, 386.0),
    dk("hout", "purus.l.output", 1252.0, 386.0),
    // Click removal.
    dk("csens", "purus.l.sensitivity", 934.0, 572.0),
    dk("crackle", "purus.l.crackle", 1036.0, 572.0),
    dk("cmix", "purus.l.mix", 1138.0, 572.0),
    dk("cout", "purus.l.output", 1240.0, 572.0),
    // Room removal.
    dk("vamount", "purus.l.reduction", 640.0, 758.0),
    dk("vt60", "purus.l.decay", 742.0, 758.0),
    dk("vdirect", "purus.l.direct", 844.0, 758.0),
    dk("vsmooth", "purus.l.smoothing", 946.0, 758.0),
    dk("vkeep", "purus.l.early.short", 1048.0, 758.0),
    dk("vmix", "purus.l.mix", 1150.0, 758.0),
    dk("vout", "purus.l.output", 1252.0, 758.0),
];

/// The bench's Output, 64 points, by the engraved plate.
const OUTPUT: Kn = Kn {
    key: "out",
    label: "purus.l.output",
    cx: 1166.0,
    top: 220.0,
    cy: 266.0,
    r: 32.0,
    well_y: 308.0,
    ww: 84.0,
    half: 56.0,
    big: true,
};

/// A drawer's lever: its parameter, its name and help (locale keys).
const LEVERS: [(&str, &str, &str); 3] = [
    ("hon", "fx.purus.hon", "purus.tip.hon"),
    ("con", "fx.purus.con", "purus.tip.con"),
    ("von", "fx.purus.von", "purus.tip.von"),
];

/// A key in a drawer's head: what it does, its word, its name and help (locale keys), its
/// drawer, its row, its place in the row and how many share the row.
#[derive(Copy, Clone, Debug)]
struct Ky {
    act: Act,
    word: &'static str,
    name: &'static str,
    tip: &'static str,
    drawer: usize,
    row: usize,
    col: usize,
    of: usize,
}

const fn ky(
    act: Act,
    word: &'static str,
    name: &'static str,
    tip: &'static str,
    (drawer, row, col, of): (usize, usize, usize, usize),
) -> Ky {
    Ky {
        act,
        word,
        name,
        tip,
        drawer,
        row,
        col,
        of,
    }
}

const KEYS: [Ky; 8] = [
    ky(
        Act::Set("hhz", 50.0),
        "purus.k.fifty",
        "fx.purus.hhz",
        "purus.tip.fifty",
        (0, 0, 0, 2),
    ),
    ky(
        Act::Set("hhz", 60.0),
        "purus.k.sixty",
        "fx.purus.hhz",
        "purus.tip.sixty",
        (0, 0, 1, 2),
    ),
    ky(
        Act::Toggle("hgentle"),
        "purus.k.gentle",
        "fx.purus.hgentle",
        "purus.tip.gentle",
        (0, 1, 0, 1),
    ),
    ky(
        Act::Toggle("hdelta"),
        "purus.k.hear",
        "fx.purus.hdelta",
        "purus.tip.delta",
        (0, 2, 0, 1),
    ),
    ky(
        Act::Toggle("cdelta"),
        "purus.k.hear",
        "fx.purus.cdelta",
        "purus.tip.delta",
        (1, 0, 0, 1),
    ),
    ky(
        Act::Set("vdecay", 0.0),
        "purus.k.set",
        "fx.purus.vdecay",
        "purus.tip.set",
        (2, 0, 0, 1),
    ),
    ky(
        Act::Set("vdecay", 1.0),
        "purus.k.estimated",
        "fx.purus.vdecay",
        "purus.tip.estimated",
        (2, 1, 0, 1),
    ),
    ky(
        Act::Toggle("vdelta"),
        "purus.k.hear",
        "fx.purus.vdelta",
        "purus.tip.delta",
        (2, 2, 0, 1),
    ),
];

impl Ky {
    /// Where it stands (board).
    /// Its rect (board): the keys' column 156 wide (the board's 150 and 6 more, 8 short of
    /// the picture) so «HEAR WHAT IS REMOVED», the board's words, keeps 6 from its sides.
    fn rect(&self) -> (f32, f32, f32, f32) {
        let w = (156.0 - 6.0 * (self.of - 1) as f32) / self.of as f32;
        (
            88.0 + self.col as f32 * (w + 6.0),
            DRAWERS[self.drawer] + 70.0 + 34.0 * self.row as f32,
            w,
            28.0,
        )
    }
}

/// The knobs' keys, in [`Hits::knobs`]'s order (the bench's Output last).
pub fn knob_keys() -> impl Iterator<Item = &'static str> {
    KNOBS
        .iter()
        .map(|k| k.key)
        .chain(std::iter::once(OUTPUT.key))
}

/// The levers' keys, in [`Hits::levers`]'s order.
pub fn lever_keys() -> impl Iterator<Item = &'static str> {
    LEVERS.iter().map(|l| l.0)
}

/// The keys' actions, in [`Hits::keys`]'s order.
pub fn key_acts() -> impl Iterator<Item = Act> {
    KEYS.iter().map(|k| k.act)
}

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    /// The spectrogram's glass, its plot (20 Hz at the foot, 20 kHz at the top) and the
    /// scale its comb is dragged by.
    pub spectrum: Rect,
    pub plot: Rect,
    pub rail: Rect,
    /// The room's tail (its drag).
    pub tail: Rect,
    /// The knobs, in [`knob_keys`]'s order.
    pub knobs: [Rect; 19],
    /// The levers, in [`lever_keys`]'s order.
    pub levers: [Rect; 3],
    /// The keys, in [`key_acts`]'s order.
    pub keys: [Rect; 8],
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            spectrum: n,
            plot: n,
            rail: n,
            tail: n,
            knobs: [n; 19],
            levers: [n; 3],
            keys: [n; 8],
        }
    }
}

impl Hits {
    /// Where a frequency's mark stands on the spectrogram's scale (the comb's drag).
    pub fn mark(&self, hz: f32) -> egui::Pos2 {
        egui::pos2(
            self.rail.right() - 10.0 * self.plot.height() / 176.0,
            self.plot.bottom() - picture::frac(hz) * self.plot.height(),
        )
    }

    /// The knob on `key`.
    pub fn knob(&self, key: &str) -> Option<Rect> {
        knob_keys().position(|k| k == key).map(|i| self.knobs[i])
    }

    /// The lever on `key`.
    pub fn lever(&self, key: &str) -> Option<Rect> {
        lever_keys().position(|k| k == key).map(|i| self.levers[i])
    }

    /// The key that does `act`.
    pub fn key(&self, act: Act) -> Option<Rect> {
        key_acts().position(|a| a == act).map(|i| self.keys[i])
    }
}

/// What the drawers remember between frames.
#[derive(Debug, Default)]
pub struct Cajones {
    pub hits: Hits,
    /// Last frame's meters (the fundamental, the clicks, the decay, the harmonics), to tell
    /// a picture that moves from one that holds.
    last: [f32; 4],
    /// The picture moved this frame (the face asks for the next).
    live: bool,
}

impl Cajones {
    /// The picture still moves: columns with sound in them still come, or the meters
    /// changed.
    pub fn live(&self) -> bool {
        self.live
    }

    fn settle(&mut self, pic: &picture::Picture) -> bool {
        let now = [
            pic.hum_hz,
            pic.clicks_total,
            pic.decay,
            pic.level.iter().sum::<f32>(),
        ];
        let changed = now
            .iter()
            .zip(self.last.iter())
            .any(|(a, b)| (a - b).abs() > 1e-3);
        self.last = now;
        // Columns still come and the six seconds shown still hold sound: the picture
        // scrolls. Once all of it is quiet, a quiet column changes nothing drawn.
        let scrolling = pic.idle < 1.0
            && pic
                .cols
                .iter()
                .any(|c| c.clicks > 0 || c.heard.iter().any(|v| *v >= 8));
        changed || scrolling
    }
}

/// Everything the drawers draw and reach, in `body`.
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
    let p = PurusPal::pick(&PURUS_ROOMS, &crate::kit::tokens::current());
    // The meters: the telemetry, and the live spectrogram from the slot's analyser tap.
    let dt = ui.input(|i| i.stable_dt).min(0.1);
    st.pic.0.update(tel, dt);
    let live = st
        .live
        .get_or_insert_with(|| Box::new(picture::Live::new(host.sample_rate())));
    live.pull(host, &mut st.pic.0);
    let seen = tel[t::SAMPLE_RATE] > 0.0;
    st.display = Some(body);
    st.words.update(host.spec(), &st.pic.0);
    with_brush(&ui.painter_at(body), |b| {
        mat(b, &s, &m, &p, body);
        bench(b, &s, &m, &p, &st.words.latency);
    });
    // The controls first, so this frame draws what they set.
    let mut hits = Hits {
        spectrum: m.r(
            glass::SPECTRUM.0,
            glass::SPECTRUM.1,
            glass::SPECTRUM.2,
            glass::SPECTRUM.3,
        ),
        ..Hits::default()
    };
    for (slot, kn) in hits
        .knobs
        .iter_mut()
        .zip(KNOBS.iter().chain(std::iter::once(&OUTPUT)))
    {
        *slot = parts::cell(host, ui, &s, &m, &p, kn);
    }
    let mut hot_lever = None;
    for (i, (slot, lv)) in hits.levers.iter_mut().zip(LEVERS).enumerate() {
        *slot = m.r(48.0, DRAWERS[i] + 20.0, 32.0, 84.0);
        if lever_ui(host, ui, &s, *slot, lv) {
            hot_lever = Some(i);
        }
    }
    let mut hot_key = None;
    for (i, (slot, kk)) in hits.keys.iter_mut().zip(KEYS.iter()).enumerate() {
        let (x, y, w, h) = kk.rect();
        *slot = m.r(x, y, w, h);
        if key_ui(host, ui, &s, *slot, kk, i) {
            hot_key = Some(i);
        }
    }
    // The drags: the comb by the spectrogram's scale, the room's tail.
    let plot = glass::plot(&m);
    hits.rail = plot.rail;
    hits.plot = plot.spec;
    super::drag_comb(host, st, ui, &plot);
    let room = picture_rect(2, 330.0);
    let tail = glass::tail_geom(ui.ctx(), &s, &m, room);
    hits.tail = tail.plot;
    st.tail = Some(tail);
    super::drag_tail(host, ui, tail);
    // The glass and the drawers' heads, from what the controls set.
    let spec = host.spec();
    st.words.update(spec, &st.pic.0);
    let now = Now {
        spec,
        pic: &st.pic.0,
        seen,
    };
    with_brush(&ui.painter_at(body), |b| {
        glass::spectrogram(b, &s, &m, &p, &now);
        glass::hum(b, &s, &m, &p, picture_rect(0, 330.0), &now);
        glass::clicks(b, &s, &m, &p, picture_rect(1, 600.0), &now);
        glass::room(b, &s, &m, &p, room, &now);
        let status = &st.words.drawer;
        for (i, (on, _, _)) in LEVERS.iter().enumerate() {
            head(b, &s, &m, &p, i, spec.get(on) >= 0.5, &status[i]);
            parts::lever(
                b,
                &m,
                &p,
                (64.0, DRAWERS[i] + 62.0),
                spec.get(on) >= 0.5,
                hot_lever == Some(i),
            );
        }
        for (i, kk) in KEYS.iter().enumerate() {
            let hue = if kk.drawer == 0 { p.yel } else { p.blue };
            parts::key(
                b,
                &s,
                &m,
                &p,
                kk.rect(),
                kk.word,
                lit(spec, kk.act),
                hue,
                hot_key == Some(i),
            );
        }
    });
    st.cajones.hits = hits;
    let moving = st.cajones.settle(&st.pic.0);
    st.cajones.live = moving;
    if moving {
        ui.ctx().request_repaint();
    }
}

/// A drawer's picture (board): 14 under its top, from 252, `w` wide, 148 tall.
fn picture_rect(drawer: usize, w: f32) -> (f32, f32, f32, f32) {
    (252.0, DRAWERS[drawer] + 14.0, w, 148.0)
}

/// A drawer's lever on its module's switch: a click throws it (one undo step); its menu
/// offers automation and learn, named as Classic names the switch. Whether it is hovered.
fn lever_ui(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    r: Rect,
    (key, name, tip): (&'static str, &'static str, &'static str),
) -> bool {
    let name = frame::tr(name);
    let resp = ui.interact(r, ui.id().with(("cajones-lever", key)), Sense::click());
    let on = host.spec().get(key) >= 0.5;
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, name));
    let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
    if resp.clicked() && !learnt {
        host.set(key, if on { 0.0 } else { 1.0 }, None);
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, frame::tr(tip), Caps::NONE);
    }
    resp.hovered()
}

/// A key in a drawer's head: a click switches it, or sets the one value it stands for (one
/// undo step); its menu offers automation and learn, named as Classic names its parameter.
/// Whether it is hovered.
fn key_ui(host: &mut dyn FxHost, ui: &mut egui::Ui, s: &Style, r: Rect, kk: &Ky, i: usize) -> bool {
    let name = frame::tr(kk.name);
    let resp = ui.interact(r, ui.id().with(("cajones-key", i)), Sense::click());
    let (key, kind) = match kk.act {
        Act::Toggle(key) => (key, egui::WidgetType::Checkbox),
        Act::Set(key, _) => (key, egui::WidgetType::RadioButton),
    };
    let chosen = lit(host.spec(), kk.act);
    resp.widget_info(|| egui::WidgetInfo::selected(kind, true, chosen, frame::tr(kk.word)));
    let learnt = match one_of(kk.act) {
        Some((key, rest, value)) => {
            controls::stepped_offer_one(ui, s, host, key, name, &resp, rest, value)
        }
        None => controls::stepped_offer(ui, s, host, key, name, &resp),
    };
    if resp.clicked() && !learnt {
        let v = match kk.act {
            Act::Toggle(key) => {
                if host.spec().get(key) >= 0.5 {
                    0.0
                } else {
                    1.0
                }
            }
            Act::Set(_, v) => v,
        };
        host.set(key, v, None);
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, frame::tr(kk.tip), Caps::NONE);
    }
    resp.hovered()
}

/// The restorer's green cutting mat the bench lies on (the board's `mat`): a fine grid and
/// the printed ruler along the top.
fn mat(b: &mut Brush, s: &Style, m: &Map, p: &PurusInk, body: Rect) {
    let k = m.k;
    b.rect(b.snap_rect(body), Fill::V(p.mat0, p.mat1));
    let (top, bot) = (38.0, WINDOW.1 - 24.0);
    let line = with_alpha(p.mat_line, 0.45);
    let (y0, y1) = (m.p(0.0, top).y, m.p(0.0, bot).y);
    let mut x = 10.0;
    while x < WINDOW.0 {
        b.vline(m.p(x, 0.0).x, y0, y1, 0.6 * k, line);
        x += 26.0;
    }
    let (x0, x1) = (m.p(0.0, 0.0).x, m.p(WINDOW.0, 0.0).x);
    let mut y = top + 30.0;
    while y < bot {
        b.hline(x0, x1, m.p(0.0, y).y, 0.6 * k, line);
        y += 26.0;
    }
    let ink = with_alpha(p.mat_ink, 0.75);
    b.hline(
        x0,
        x1,
        m.p(0.0, top + 26.0).y,
        k,
        with_alpha(p.mat_ink, 0.7),
    );
    let numbers = parts::mono(11.0, p.mat_ink);
    let mut word = String::with_capacity(4);
    let mut i = 0;
    let mut x = 26.0;
    while x < WINDOW.0 - 10.0 {
        let big = i % 2 == 0;
        b.vline(
            m.p(x, 0.0).x,
            m.p(0.0, top + 4.0).y,
            m.p(0.0, top + if big { 14.0 } else { 9.0 }).y,
            k,
            ink,
        );
        if big && (i / 2) % 2 == 0 {
            word.clear();
            let _ = write!(word, "{}", i / 2 + 1);
            numbers.put(
                b,
                s,
                m,
                (x, top + 24.0),
                24.0,
                Align2::CENTER_CENTER,
                Src::Str(&word),
            );
        }
        i += 1;
        x += 13.0;
    }
}

/// The bench: its hammered plate with the drawers set in it, the engraved maker's plate,
/// the model's words under it and the latency beside it, the Output's place.
fn bench(b: &mut Brush, s: &Style, m: &Map, p: &PurusInk, latency: &str) {
    let (gx, gy, gw, gh) = glass::SPECTRUM;
    let mut covered = [(gx - 3.0, gy - 3.0, gw + 6.0, gh + 6.0); 4];
    for (c, y) in covered[1..].iter_mut().zip(DRAWERS) {
        *c = (34.0, y, 1272.0, 179.0);
    }
    parts::plate(b, m, p, (14.0, 74.0, 1312.0, 834.0), &covered);
    for y in DRAWERS {
        parts::drawer(b, m, p, (34.0, y, 1272.0, 176.0));
    }
    parts::engraved(b, s, m, p, (1030.0, 98.0, 150.0, 44.0));
    let ctx = b.ctx().clone();
    let words = parts::sans(12.5, p.label);
    let (one, two) = parts::two_lines(&ctx, s, m, &words, frame::tr("purus.model"), 276.0);
    for (line, y) in [(&one, 166.0), (&two, 184.0)] {
        words.put(
            b,
            s,
            m,
            (1030.0, y),
            280.0,
            Align2::LEFT_CENTER,
            Src::Str(line),
        );
    }
    parts::sans(12.0, p.dim).put(
        b,
        s,
        m,
        (1306.0, 134.0),
        120.0,
        Align2::RIGHT_CENTER,
        Src::Str(latency),
    );
}

/// A drawer's head (the board's `head`): its name, its lamp lit in the module's colour when
/// it is on, what it does now.
fn head(b: &mut Brush, s: &Style, m: &Map, p: &PurusInk, i: usize, on: bool, status: &str) {
    let y = DRAWERS[i];
    let (name, hue) = match i {
        0 => ("purus.m.hum", p.yel),
        1 => ("purus.m.click", p.blue),
        _ => ("purus.m.room", p.blue),
    };
    parts::cond(13.0, p.ink, 0.10).put(
        b,
        s,
        m,
        (88.0, y + 32.0),
        130.0,
        Align2::LEFT_CENTER,
        Src::Key(name),
    );
    parts::lamp(b, m, p, (230.0, y + 27.0), on, hue);
    // The status reaches to the picture's frame, at its size: its words (face.purus.*) are
    // the short ones that fit there in both languages.
    parts::sans(12.0, p.dim).put(
        b,
        s,
        m,
        (88.0, y + 52.0),
        156.0,
        Align2::LEFT_CENTER,
        Src::Str(status),
    );
}
