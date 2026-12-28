//! Caelum as **the astrolabe** (round 51, seventh batch; ADR 0190's way; the approved board
//! `docs/round51/faces7/caelum-A.png`, «Astrolabio»). The brass astrolabe is the left
//! column's hero: the shimmer's two voices, read and dragged on it, with Amount under it.
//! On the right the sky — the pitches the tail climbs through, each band as wide as the
//! tail's measured level there — over the endless rail; then the decay by octave in its
//! glass tubes, Decay the second hero and the damping that shapes them beside; Motion,
//! Ducking, Space and Output in calm cards along the foot.
//!
//! The sky reads the engine's telemetry through [`tail::Tail`]; the tubes and the climb are
//! worked out from the settings by the DSP's own design. Nothing moves on its own: with no
//! sound the sky holds and the face asks for no frame (ADR 0106). The display and the
//! cards of before stay as *Classic* in the ⋯ menu (`unit_views`: `{"caelum": "classic"}`);
//! the three colourways dress both.

use super::super::board::{self as bd, Map};
use super::super::host::FxHost;
use super::super::{controls, frame, modfx};
use super::art;
use super::display::{Drawn, Reading};
use super::paint::{self, caps, sans, Soft};
use super::tail::Tail;
use super::{astro, brass, desk, face_sky, State, PSYNC};
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::CaelumInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{focus_ring, with_brush, Brush, Fill, State as KitState, Style};
use egui::{pos2, vec2, Align2, Rect, Sense, Vec2};
use std::fmt::Write as _;

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1340.0, 900.0);

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    /// The sky's glass.
    pub sky: Rect,
    /// The knobs, by [`KNOBS`]' order.
    pub knobs: [Rect; KNOBS.len()],
    /// The tank's pills: eight lines, sixteen.
    pub lines: [Rect; 2],
    /// The sustain's figure on the rail (typed on a Ctrl+click).
    pub sustain: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            sky: n,
            knobs: [n; KNOBS.len()],
            lines: [n; 2],
            sustain: n,
        }
    }
}

/// What the face remembers between frames.
#[derive(Debug, Default)]
pub struct Face {
    pub hits: Hits,
    pub tail: Tail,
    legend: face_sky::Legend,
    /// Words made from numbers each frame, into a buffer kept here.
    buf: String,
}

impl Face {
    /// The tail is followed: frames wanted.
    pub fn live(&self) -> bool {
        self.tail.live()
    }
}

/// A knob of the face, where the board draws it (`knob_cell` in
/// `tools/design/r51faces7/caelum.py`): its name's baseline at `top + 10`, its centre
/// `top + 30 + r` down, its well `ww` wide 13 under it.
#[derive(Copy, Clone, Debug)]
pub struct Knob {
    pub key: &'static str,
    cx: f32,
    top: f32,
    r: f32,
    ww: f32,
    label: &'static str,
    tip: &'static str,
    well: fn(Rect, &Style) -> Rect,
}

/// The well at the foot of a cell, `W` board points wide, centred across it (the cells type
/// their value there).
fn well_fn<const W: u32>(r: Rect, s: &Style) -> Rect {
    let (w, h) = (W as f32 * s.k, WELL_H * s.k);
    Rect::from_min_size(pos2(r.center().x - w * 0.5, r.bottom() - h), vec2(w, h))
}

const WELL_H: f32 = 21.0;

const fn kn<const W: u32>(
    key: &'static str,
    (cx, top, r): (f32, f32, f32),
    label: &'static str,
    tip: &'static str,
) -> Knob {
    Knob {
        key,
        cx,
        top,
        r,
        ww: W as f32,
        label,
        tip,
        well: well_fn::<W>,
    }
}

/// The shimmer's six; motion; ducking; the decay and its damping; the space; the output.
pub const KNOBS: [Knob; 27] = [
    kn::<78>(
        "shim",
        (71.0, 512.0, 31.0),
        "caelum.l.amount",
        "face.caelum.shim_tip",
    ),
    kn::<70>(
        "pa",
        (155.0, 512.0, 21.0),
        "caelum.l.first",
        "face.caelum.pa_tip",
    ),
    kn::<70>(
        "pb",
        (231.0, 512.0, 21.0),
        "caelum.l.second",
        "face.caelum.pb_tip",
    ),
    kn::<70>(
        "pblvl",
        (307.0, 512.0, 21.0),
        "face.caelum.level2",
        "face.caelum.pblvl_tip",
    ),
    kn::<68>(
        "slo",
        (398.0, 512.0, 21.0),
        "caelum.l.lowcut",
        "face.caelum.slo_tip",
    ),
    kn::<68>(
        "shi",
        (474.0, 512.0, 21.0),
        "caelum.l.highcut",
        "face.caelum.shi_tip",
    ),
    kn::<62>(
        "mdepth",
        (63.0, 718.0, 24.0),
        "caelum.l.depth",
        "face.caelum.mdepth_tip",
    ),
    kn::<62>(
        "mrate",
        (130.0, 718.0, 24.0),
        "caelum.l.rate",
        "face.caelum.mrate_tip",
    ),
    kn::<62>(
        "bloom",
        (197.0, 718.0, 24.0),
        "caelum.l.bloom",
        "face.caelum.bloom_tip",
    ),
    kn::<62>(
        "duck",
        (276.0, 718.0, 24.0),
        "caelum.l.range",
        "face.caelum.duck_tip",
    ),
    kn::<62>(
        "dthr",
        (343.0, 718.0, 24.0),
        "caelum.l.threshold",
        "face.caelum.dthr_tip",
    ),
    kn::<62>(
        "datt",
        (410.0, 718.0, 24.0),
        "caelum.l.attack",
        "face.caelum.datt_tip",
    ),
    kn::<62>(
        "drel",
        (477.0, 718.0, 24.0),
        "caelum.l.release",
        "face.caelum.drel_tip",
    ),
    kn::<84>(
        "decay",
        (598.0, 440.0, 31.0),
        "caelum.l.decay",
        "face.caelum.decay_tip",
    ),
    kn::<72>(
        "hhz",
        (1168.0, 440.0, 19.0),
        "caelum.l.high.short",
        "face.caelum.hhz_tip",
    ),
    kn::<66>(
        "hdec",
        (1275.0, 440.0, 19.0),
        "caelum.l.highdecay",
        "face.caelum.hdec_tip",
    ),
    kn::<72>(
        "lhz",
        (1168.0, 557.0, 19.0),
        "caelum.l.low.short",
        "face.caelum.lhz_tip",
    ),
    kn::<66>(
        "ldec",
        (1275.0, 557.0, 19.0),
        "caelum.l.lowdecay",
        "face.caelum.ldec_tip",
    ),
    kn::<70>(
        "size",
        (591.0, 718.0, 24.0),
        "caelum.l.size",
        "face.caelum.size_tip",
    ),
    kn::<70>(
        "pre",
        (685.0, 718.0, 24.0),
        "caelum.l.pre",
        "face.caelum.pre_tip",
    ),
    kn::<70>(
        "psync",
        (779.0, 718.0, 24.0),
        "caelum.l.sync",
        "face.caelum.psync_tip",
    ),
    kn::<70>(
        "diff",
        (873.0, 718.0, 24.0),
        "caelum.l.diffusion",
        "face.caelum.diff_tip",
    ),
    kn::<68>(
        "lcut",
        (982.0, 718.0, 24.0),
        "caelum.l.lowcut",
        "face.caelum.lcut_tip",
    ),
    kn::<68>(
        "hcut",
        (1055.0, 718.0, 24.0),
        "caelum.l.highcut",
        "face.caelum.hcut_tip",
    ),
    kn::<68>(
        "width",
        (1128.0, 718.0, 24.0),
        "caelum.l.width",
        "face.caelum.width_tip",
    ),
    kn::<68>(
        "mix",
        (1201.0, 718.0, 24.0),
        "caelum.l.mix",
        "face.caelum.mix_tip",
    ),
    kn::<68>(
        "out",
        (1274.0, 718.0, 24.0),
        "caelum.l.output",
        "face.caelum.out_tip",
    ),
];

/// The cards on the board.
const CARDS: [(f32, f32, f32, f32); 6] = [
    (16.0, 48.0, 508.0, 414.0),
    (16.0, 470.0, 508.0, 202.0),
    (16.0, 680.0, 508.0, 190.0),
    (540.0, 402.0, 784.0, 270.0),
    (540.0, 680.0, 384.0, 190.0),
    (932.0, 680.0, 392.0, 190.0),
];
/// What a card keeps clear at its left and at its right.
const MARGIN: f32 = 16.0;

impl Knob {
    /// Where its name `w` wide is centred (board): over the knob, or as near as its card's
    /// margins let it (a long name at a card's end).
    fn name_x(&self, w: f32) -> f32 {
        let on = |r: &&(f32, f32, f32, f32)| {
            (r.0..r.0 + r.2).contains(&self.cx) && (r.1..r.1 + r.3).contains(&self.top)
        };
        let Some((x, _, cw, _)) = CARDS.iter().find(on) else {
            return self.cx;
        };
        let (lo, hi) = (x + MARGIN + w * 0.5, x + cw - MARGIN - w * 0.5);
        self.cx.min(hi).max(lo)
    }

    /// Its centre (board).
    fn c(&self) -> (f32, f32) {
        (self.cx, self.top + 30.0 + self.r)
    }

    /// Its well (board).
    fn well(&self) -> (f32, f32, f32, f32) {
        let (_, cy) = self.c();
        (self.cx - self.ww * 0.5, cy + self.r + 13.0, self.ww, WELL_H)
    }

    /// Its cell (board): from its name to its well's foot.
    fn rect(&self) -> (f32, f32, f32, f32) {
        let (_, wy, _, wh) = self.well();
        let half = (self.ww * 0.5).max(self.r + 9.0);
        (
            self.cx - half,
            self.top - 2.0,
            2.0 * half,
            wy + wh - self.top + 2.0,
        )
    }
}

// ---- the readouts' words ---------------------------------------------------------------

/// An interval, whole semitones: `+12 st`, `−5 st`, `0 st`.
fn semis(v: f32, b: &mut String) {
    let _ = write!(b, "{} st", art::Signed(v));
}

/// The bloom: `0 ms`, `850 ms`, `1.20 s`.
fn bloom(v: f32, b: &mut String) {
    let _ = if v >= 999.5 {
        write!(b, "{:.2} s", v / 1_000.0)
    } else {
        write!(b, "{v:.0} ms")
    };
}

/// A share, its sign apart as the rail engraves it: `100 %`.
fn pct(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0} %", v * 100.0);
}

fn sync(v: f32, b: &mut String) {
    let i = (v.round().max(0.0) as usize).min(PSYNC.len() - 1);
    b.push_str(frame::tr(PSYNC[i]));
}

/// The readout a key writes (`None`: the unit's plain one).
fn pill_of(key: &str) -> Option<fn(f32, &mut String)> {
    match key {
        "pa" | "pb" => Some(semis),
        "bloom" => Some(bloom),
        "psync" => Some(sync),
        "duck" | "dthr" | "out" => Some(modfx::db_pill),
        _ => None,
    }
}

// ---- the face --------------------------------------------------------------------------

/// Everything the astrolabe's face draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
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
    let now = Reading::of(tel);
    let clock = ui.input(|i| i.time);
    let mut f = std::mem::take(&mut st.face);
    f.tail.hear(&now, host.spec(), clock);
    // The instruments first: a drag shows the frame it moves.
    let dial = brass::dial(&m);
    let hot = astro::edit(host, ui, &dial);
    let (rack, plot) = brass::rack(&m);
    desk::tubes_edit(host, ui, rack, plot);
    let rail = brass::Rail::lay(ui.ctx(), &s, &m);
    let spec = host.spec().clone();
    let tank = f.tail.tank(&spec, sr);
    let sky = m.r(
        face_sky::GLASS.0,
        face_sky::GLASS.1,
        face_sky::GLASS.2,
        face_sky::GLASS.3,
    );
    with_brush(&ui.painter_at(body), |b| {
        paint::case(b, &m, &p, body);
        printed(b, &s, &m, &p);
        brass::astrolabe(b, &s, &m, &p, &spec, hot);
        brass::caption(b, &s, &m, &p, &spec, &mut f.buf);
        face_sky::show(
            b,
            &s,
            &m,
            &p,
            &spec,
            &f.tail,
            &tank,
            &now,
            &mut f.legend,
            &mut f.buf,
        );
        brass::tubes(b, &s, &m, &p, &spec, &tank, &mut f.buf);
    });
    if ui
        .interact(sky, ui.id().with("caelum-sky"), Sense::hover())
        .hovered()
    {
        let (name, tip) = ("caelum.d.sky", "face.caelum.sky_tip");
        hint::set_text(ui.ctx(), frame::tr(name), frame::tr(tip), Caps::NONE);
    }
    for (kn, r) in KNOBS.iter().zip(f.hits.knobs.iter_mut()) {
        *r = cell(host, ui, &s, &m, &p, kn);
    }
    f.hits.lines = lines(host, ui, &s, &m, &p);
    f.hits.sky = sky;
    f.hits.sustain = rail_ui(host, ui, &s, &m, &p, &rail, &now);
    let (gx, gy, gw, _) = rail.sustain;
    st.drawn = Some(Drawn {
        endless: rail.keys,
        sustain: m.r(gx - 6.0, gy - 6.0, gw + 12.0, 21.0),
        sustain_x: [rail.x_of(&m, 0.0), rail.x_of(&m, 1.0)],
        dial,
        decay: plot,
    });
    st.display = Some(sky);
    st.face = f;
}

/// What is printed on the case and does not move: the cards, their names, their hairlines.
fn printed(b: &mut Brush, s: &Style, m: &Map, p: &CaelumInk) {
    for r in CARDS {
        paint::card(b, m, p, r);
    }
    // The tank's switch stands on Space's heading row: its name ends beside it, the
    // hairline before the name.
    let sub = caps(11.0, p.dim, Weight::Regular, 0.16);
    let tank = paint::text_w(b.ctx(), s, m, &sub, Src::Key("caelum.l.lines"));
    for ((x, y), w, key) in [
        ((32.0, 72.0), 476.0, "caelum.d.voices"),
        ((32.0, 494.0), 309.0, "caelum.card.shimmer"),
        ((32.0, 704.0), 192.0, "caelum.card.motion"),
        ((245.0, 704.0), 263.0, "caelum.card.ducking"),
        ((556.0, 426.0), 548.0, "caelum.d.decay"),
        (
            (556.0, 704.0),
            760.0 - tank - 16.0 - 556.0,
            "caelum.card.space",
        ),
        ((948.0, 704.0), 360.0, "caelum.card.output"),
    ] {
        paint::title(b, s, m, p, (x, y), w, Src::Key(key));
    }
    paint::divider(b, m, p, 353.0, 490.0, 658.0);
    paint::divider(b, m, p, 236.5, 700.0, 856.0);
    paint::divider(b, m, p, 1118.0, 418.0, 658.0);
    let l = Align2::LEFT_CENTER;
    paint::sub(b, s, m, p, (364.0, 494.0), l, Src::Key("face.caelum.tone"));
    paint::sub(
        b,
        s,
        m,
        p,
        (1132.0, 426.0),
        l,
        Src::Key("caelum.card.damping"),
    );
    let r = Align2::RIGHT_CENTER;
    paint::sub(b, s, m, p, (760.0, 704.0), r, Src::Key("caelum.l.lines"));
}

/// A knob on its parameter: the kit's cell with every gesture (drag, wheel, keys, typing,
/// reset, its menu, learn, modulation), one undo step a gesture; its help while pointed at.
/// Its rect on screen.
fn cell(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CaelumInk,
    kn: &Knob,
) -> Rect {
    let (x, y, w, h) = kn.rect();
    let r = m.r(x, y, w, h);
    let spec = host.spec();
    let Some(info) = spec.param(kn.key) else {
        return r;
    };
    let v = spec.get(kn.key);
    // The free pre-delay rests while Sync holds a note: drawn quiet, still in reach.
    let quiet = kn.key == "pre" && spec.get("psync") >= 0.5;
    let face = |b: &mut Brush, _: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        let Some(kl) = bd::look(l) else {
            return;
        };
        let off = quiet || st.disabled;
        let name = sans(12.0, if off { p.dim } else { p.label });
        let w = paint::text_w(b.ctx(), s, m, &name, Src::Key(kn.label));
        let at = (kn.name_x(w), kn.top + 10.0);
        name.put(b, s, m, at, 96.0, Align2::CENTER_CENTER, Src::Key(kn.label));
        let (cx, cy) = kn.c();
        let c = m.p(cx, cy);
        let look = Soft {
            v: kl.value,
            default: kl.default,
            off,
            hot: st.hovered || st.active,
        };
        paint::soft(b, m, p, c, kn.r, look);
        paint::vwell(b, s, m, p, kn.well(), l.value, off);
        bd::marks(b, c, (kn.r + 7.0) * m.k, s, st, l);
    };
    let pill = pill_of(kn.key);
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
    let out = c.show_in(&mut ui_c, s, host, kn.key);
    if let Some(v) = out.changed {
        host.set(kn.key, v, Some(kn.key));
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

/// The tank's two pills: eight lines, sixteen.
fn lines(host: &mut dyn FxHost, ui: &mut egui::Ui, s: &Style, m: &Map, p: &CaelumInk) -> [Rect; 2] {
    let at = (768.0, 689.0, 140.0, 22.0);
    let chosen = usize::from(host.spec().get("lines") >= 0.5);
    let name = frame::tr("fx.caelum.lines");
    let mut hover = None;
    let mut focus = None;
    let rects: [Rect; 2] = std::array::from_fn(|i| m.r(at.0 + 70.0 * i as f32, at.1, 70.0, at.3));
    for (i, r) in rects.iter().enumerate() {
        let resp = ui.interact(*r, ui.id().with(("caelum-lines", i)), Sense::click());
        let kind = egui::WidgetType::RadioButton;
        resp.widget_info(|| egui::WidgetInfo::selected(kind, true, i == chosen, name));
        let learnt = controls::stepped_offer(ui, s, host, "lines", name, &resp);
        if resp.clicked() && !learnt && i != chosen {
            host.set("lines", i as f32, None);
        }
        if resp.hovered() {
            hover = Some(i);
            let tip = frame::tr("face.caelum.lines_tip");
            hint::set_text(ui.ctx(), name, tip, Caps::NONE);
        }
        if resp.has_focus() {
            focus = Some(*r);
        }
    }
    let labels = [Src::Key("caelum.s.eight"), Src::Key("caelum.s.sixteen")];
    with_brush(ui.painter(), |b| {
        paint::pills(b, s, m, p, at, &labels, chosen, hover);
        if let Some(r) = focus {
            focus_ring(b, r, 11.0 * m.k, s);
        }
    });
    rects
}

/// The endless rail: Infinite and Freeze, the Sustain gauge with its figure, the two pilot
/// lamps (the input's peak, the ducking). Its figure's rect.
fn rail_ui(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CaelumInk,
    rail: &brass::Rail,
    now: &Reading,
) -> Rect {
    let (x, y, w, h) = brass::RAIL;
    let k = m.k;
    let mut press = [(false, false); 2];
    for (i, (key, name, tip)) in [
        ("inf", "fx.caelum.inf", "caelum.tip.inf"),
        ("freeze", "fx.caelum.freeze", "caelum.tip.freeze"),
    ]
    .into_iter()
    .enumerate()
    {
        let name = frame::tr(name);
        let resp = ui.interact(
            rail.keys[i],
            ui.id().with(("caelum-rail", i)),
            Sense::click(),
        );
        let on = host.spec().get(key) >= 0.5;
        let kind = egui::WidgetType::Checkbox;
        resp.widget_info(|| egui::WidgetInfo::selected(kind, true, on, name));
        let learnt = controls::stepped_offer(ui, s, host, key, name, &resp);
        if resp.clicked() && !learnt {
            host.set(key, if on { 0.0 } else { 1.0 }, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), name, frame::tr(tip), Caps::NONE);
        }
        press[i] = (resp.hovered(), resp.has_focus());
    }
    let (gx, gy, gw, gh) = rail.sustain;
    let hot = sustain(host, ui, s, m, rail);
    let spec = host.spec().clone();
    let on = |key: &str| spec.get(key) >= 0.5;
    with_brush(ui.painter(), |b| {
        brass::plate(b, m, p, brass::RAIL, 5.0);
        let word = |size: f32, track: f32| caps(size, p.brass_ink, Weight::SemiBold, track);
        let l = Align2::LEFT_CENTER;
        let title = Src::Key("caelum.card.endless");
        word(11.5, 0.16).put(b, s, m, (x + 16.0, y + h * 0.5 + 4.0), 200.0, l, title);
        for (i, (key, label)) in [("inf", "caelum.l.infinite"), ("freeze", "caelum.l.freeze")]
            .into_iter()
            .enumerate()
        {
            rail_key(b, s, m, p, rail.keys[i], label, on(key), press[i]);
        }
        // The gauge: what Infinite's wash keeps, so it sleeps while Infinite is off.
        let v = spec.get("isus").clamp(0.0, 1.0);
        let lit = if on("inf") { 1.0 } else { 0.55 };
        let sus = Src::Key("caelum.l.sustain");
        word(11.0, 0.16).put(b, s, m, (gx, y + 18.0), 160.0, l, sus);
        let tube = m.r(gx, gy, gw, gh);
        b.rrect(tube, 4.5 * k, Fill::Solid(p.tube));
        b.rrect_stroke(tube, 4.5 * k, k, p.brass_edge);
        let rx = rail.x_of(m, v);
        let gas = Rect::from_min_max(
            tube.min + Vec2::splat(1.5 * k),
            pos2(rx, tube.max.y - 1.5 * k),
        );
        if gas.width() > k {
            let dark = |c| mix(p.tube, c, lit);
            b.rrect(gas, 3.0 * k, Fill::V(dark(p.peri_hi), dark(p.peri)));
        }
        let rider = Rect::from_center_size(pos2(rx, tube.center().y), vec2(10.0, 17.0) * k);
        b.rrect(
            rider.translate(vec2(0.0, 1.2 * k)),
            2.0 * k,
            Fill::Solid(with_alpha(p.black, 0.35)),
        );
        let top = if hot { p.white } else { p.rider0 };
        b.rrect(rider, 2.0 * k, Fill::V(top, p.rider1));
        b.rrect_stroke(rider, 2.0 * k, 0.8 * k, p.rider_edge);
        b.vline(
            rx,
            rider.top() + 3.0 * k,
            rider.bottom() - 3.0 * k,
            k,
            p.rider_edge,
        );
        // The pilot lamps: the input's peak over 60 dB, 6 dB of ducking full.
        let input = (1.0 + cantus_dsp::math::log10(now.input.max(1e-6)) / 3.0).clamp(0.0, 1.0);
        let duck = if spec.get("duck") > 0.0 {
            (now.duck_db / 6.0).clamp(0.0, 1.0)
        } else {
            0.0
        };
        // The last one's name ends at the rail's margin, in any language.
        let name = word(11.0, 0.10);
        let last = x + w
            - MARGIN
            - 0.5 * paint::text_w(b.ctx(), s, m, &name, Src::Key("caelum.d.ducking"));
        for (i, (label, col, lit)) in [
            ("caelum.d.input", p.lamp_in, input),
            ("caelum.d.ducking", p.lamp_duck, duck),
        ]
        .into_iter()
        .enumerate()
        {
            let lx = last - 88.0 * (1 - i) as f32;
            let c = Align2::CENTER_CENTER;
            word(11.0, 0.10).put(b, s, m, (lx, y + 18.0), 110.0, c, Src::Key(label));
            lamp(b, m, p, (lx, y + 34.0), col, lit);
        }
    });
    figure(host, ui, s, m, p, (gx + gw - 48.0, y + 6.0, 52.0, 17.0))
}

/// A pilot lamp at board `at`: its dark socket, its lens lit `lit` (0 … 1).
fn lamp(b: &mut Brush, m: &Map, p: &CaelumInk, at: (f32, f32), col: egui::Color32, lit: f32) {
    let (c, k) = (m.p(at.0, at.1), m.k);
    if lit > 0.01 {
        let r = Vec2::splat(15.0 * k);
        let stops = [
            (0.0, with_alpha(col, 0.55 * lit)),
            (1.0, with_alpha(col, 0.0)),
        ];
        b.radial(Rect::from_center_size(c, r * 2.0), c, r, &stops, 10);
    }
    b.circle(c, 7.0 * k, Fill::Solid(p.tube));
    b.circle_stroke(c, 7.0 * k, k, p.brass_edge);
    let lens = mix(col, p.black, 0.6 * (1.0 - lit));
    b.circle(
        c,
        4.5 * k,
        Fill::V(mix(lens, p.white, 0.12 + 0.3 * lit), lens),
    );
}

/// One of the rail's two keys: a dark cap in its brass, its glyph and its word, lit in the
/// tail's light while on. `press`: pointed at, focused.
#[allow(clippy::too_many_arguments)]
fn rail_key(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CaelumInk,
    r: Rect,
    label: &'static str,
    on: bool,
    (hover, focus): (bool, bool),
) {
    let k = m.k;
    let (top, foot) = if on {
        (mix(p.cap0, p.peri, 0.34), mix(p.cap1, p.peri, 0.14))
    } else if hover {
        (mix(p.cap0, p.white, 0.08), mix(p.cap1, p.white, 0.05))
    } else {
        (p.cap0, p.cap1)
    };
    b.rrect(r, 5.0 * k, Fill::V(top, foot));
    b.rrect_stroke(r, 5.0 * k, 1.4 * k, p.cap_edge);
    let (line, w) = if on { (p.peri, 1.4) } else { (p.cap_line, 0.9) };
    b.rrect_stroke(r.shrink(1.4 * k), 4.0 * k, w * k, line);
    let glyph = pos2(r.left() + 22.0 * k, r.center().y);
    let ink = if on { p.peri_hi } else { p.cap_glyph };
    if label == "caelum.l.infinite" {
        art::infinity(b, glyph, 25.0 * k, 1.8 * k, ink);
    } else {
        art::crystal(b, glyph, 8.0 * k, 1.4 * k, ink);
    }
    let words = sans(12.5, if on { p.cap_on } else { p.cap_ink });
    let at = Rect::from_min_max(pos2(r.left() + 40.0 * k, r.top()), r.max);
    words.put_in(b, s, m.tk, at, egui::Align::Min, Src::Key(label));
    if focus {
        focus_ring(b, r, 5.0 * k, s);
    }
}

/// The Sustain gauge answers the pointer: a press or a drag puts the sustain there (one
/// drag, one undo step), a double click puts it back at 100 %, right click its menu.
/// Whether it is pointed at or held.
fn sustain(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    rail: &brass::Rail,
) -> bool {
    let (gx, gy, gw, gh) = rail.sustain;
    let r = m.r(gx - 6.0, gy - 4.0, gw + 12.0, gh + 10.0);
    let id = ui.id().with("caelum-gauge");
    let resp = ui.interact(r, id, Sense::click_and_drag());
    let name = frame::tr("fx.caelum.isus");
    let learnt = controls::stepped_offer(ui, s, host, "isus", name, &resp);
    if !learnt {
        if resp.double_clicked() {
            host.set("isus", 1.0, None);
        } else if let Some(q) = resp
            .interact_pointer_pos()
            .filter(|_| resp.is_pointer_button_down_on() || resp.clicked())
        {
            let v = rail.value_at(m, q.x);
            if host.spec().get("isus") != v {
                host.set("isus", v, Some("caelum-sustain"));
            }
        }
        if resp.drag_stopped() || resp.clicked() {
            host.end_gesture();
        }
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, frame::tr("caelum.tip.isus"), Caps::NONE);
    }
    resp.hovered() || resp.is_pointer_button_down_on()
}

/// The whole of a cell, where its value is typed.
fn whole(r: Rect, _: &Style) -> Rect {
    r
}

/// The sustain's figure over its gauge: the kit's cell (the wheel, keys, a drag, typed on a
/// Ctrl+click, its menu) at board `at`. Its rect.
fn figure(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CaelumInk,
    (x, y, w, h): (f32, f32, f32, f32),
) -> Rect {
    let r = m.r(x, y, w, h);
    let Some(info) = host.spec().param("isus") else {
        return r;
    };
    let v = host.spec().get("isus");
    let face = |b: &mut Brush, _: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        if st.hovered || st.focused {
            b.rrect(r, 3.0 * m.k, Fill::Solid(with_alpha(p.brass_lit, 0.35)));
        }
        let at = (x + w - 4.0, y + 12.0);
        let words = paint::mono_semibold(11.5, p.brass_ink);
        words.put(b, s, m, at, w, Align2::RIGHT_CENTER, Src::Str(l.value));
        if st.focused {
            focus_ring(b, r, 3.0 * m.k, s);
        }
    };
    let mut c = bd::at(ui, r);
    let out = controls::Cell::param(info, v)
        .size(controls::Size::M)
        .format(&pct)
        .face(controls::Face {
            size: r.size() / s.k,
            value: whole,
            paint: &face,
        })
        .show_in(&mut c, s, host, "isus");
    if let Some(v) = out.changed {
        host.set("isus", v, Some("isus"));
    }
    if out.done {
        host.end_gesture();
    }
    r
}
