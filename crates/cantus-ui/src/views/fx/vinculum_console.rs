//! Vinculum as **the console** (round 51, seventh batch; ADR 0190's way; the approved board
//! `docs/round51/faces7/vinculum-A.png`, «Consola»): the whole window is the unit, a
//! faceplate screwed into its rack with nothing in a strip under it. Across its top the
//! reduction's needle meter, a vacuum-fluorescent screen (the transfer at the settings with
//! the signal on it, the last eight seconds) and the output's meter; under them one engraved
//! row of the controls as a console's bus compressor has them — the model, **the threshold
//! as the hero**, the model's own switches in their bracket, the make-up; at the foot the
//! window on the model's gain element, the side chain and the output.
//!
//! Three models on one plate: the VCA's own are its ratio, attack and release; the opto's
//! its Compress or Limit; the vari-mu's its six time positions, Compress or Limit and the
//! valve colour. The bracket and the gain element take their words from the model.
//!
//! The plate is the unit's object and keeps its finish in every theme (charcoal, or the
//! colourway's cream enamel or stainless); the theme dresses the rack round it. When the
//! sound stops the needles fall, the held peak lets go, the history holds and the face asks
//! for no frame (ADR 0106). The unit over its cards of before stays as *Classic* in the ⋯
//! menu (`unit_views`: `{"vinculum": "classic"}`).

use super::super::board::{self as bd, Map, Words};
use super::super::host::{FxHost, KeySource, KeyTarget};
use super::super::{controls, frame, modfx};
use super::console_glass as glass;
use super::console_parts::{self as cp, engraved, put, text_w, vwell, Ink, Scale};
use super::display::Reading;
use super::face::{self, model, Lamp};
use super::{art, parts, routed, State};
use crate::kit::board as part;
use crate::kit::cell::CellLook;
use crate::kit::color::with_alpha;
use crate::kit::hint::{self, Caps};
use crate::kit::text::Src;
use crate::kit::{with_brush, Baked, Brush, Fill, State as KitState, Style};
use cantus_core::EffectSpec;
use egui::{pos2, vec2, Align2, Color32, Rect, Sense};

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1340.0, 900.0);

/// How long after the last sound the history still scrolls, seconds.
const TAIL_S: f64 = 0.5;
/// Quieter than this is no sound, dBFS.
const QUIET_DB: f32 = -90.0;

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    /// The continuous knobs, by [`KNOBS`]' order (`NOTHING`: the model has none).
    pub knobs: [Rect; 6],
    /// The screen's glass and the two meters' cards.
    pub screen: Rect,
    pub meters: [Rect; 2],
    /// The window on the gain element.
    pub element: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        Hits {
            knobs: [Rect::NOTHING; 6],
            screen: Rect::NOTHING,
            meters: [Rect::NOTHING; 2],
            element: Rect::NOTHING,
        }
    }
}

/// What the console remembers between frames.
#[derive(Debug, Default)]
pub struct Console {
    pub hits: Hits,
    /// When the last sound came through (seconds, the context's clock).
    heard_at: Option<f64>,
    live: bool,
    /// The plate and what is printed on it in lines, for the body and the inks it was laid in.
    baked: Baked,
    baked_for: Option<(Rect, Ink)>,
}

impl Console {
    /// Sound came through lately, or a needle is still on its way: frames wanted.
    pub fn live(&self) -> bool {
        self.live
    }
}

// ---- the continuous knobs --------------------------------------------------------------

/// A continuous knob on the board: its centre, its radius, its name, its printed scale.
struct Knob {
    key: &'static str,
    label: &'static str,
    tip: &'static str,
    c: (f32, f32),
    r: f32,
    /// Its well's width (it grows to its words).
    w: f32,
    well: fn(Rect, &Style) -> Rect,
    scale: Option<Scale>,
    pill: fn(f32, &mut String),
}

/// The deck's knobs' centres and the foot's.
const DECK: f32 = 516.0;
const FOOT: f32 = 756.0;

/// The well at the foot of a cell, `W` × 22 board points, centred (the value is typed there).
fn well_fn<const W: u32>(r: Rect, s: &Style) -> Rect {
    let size = vec2(W as f32, 22.0) * s.k;
    Rect::from_min_size(pos2(r.center().x - size.x * 0.5, r.bottom() - size.y), size)
}

/// Threshold, make-up, the vari-mu's colour; the high-pass, the mix, the output.
const KNOBS: [Knob; 6] = [
    Knob {
        key: "thr",
        label: "vinculum.l.threshold",
        tip: "face.vinculum.thr_tip",
        c: (356.0, DECK),
        r: 56.0,
        w: 89.6,
        well: well_fn::<90>,
        scale: Some(Scale {
            min: -50.0,
            max: 24.0,
            step: 5.0,
            numbers: &[
                (-50.0, "\u{2212}50"),
                (-30.0, "\u{2212}30"),
                (-10.0, "\u{2212}10"),
                (10.0, "+10"),
                (24.0, "+24"),
            ],
        }),
        pill: modfx::db_pill,
    },
    Knob {
        key: "makeup",
        label: "vinculum.l.makeup",
        tip: "face.vinculum.makeup_tip",
        c: (1176.0, DECK),
        r: 42.0,
        w: 70.0,
        well: well_fn::<70>,
        scale: Some(Scale {
            min: 0.0,
            max: 24.0,
            step: 1.0,
            numbers: &[
                (0.0, "0"),
                (6.0, "6"),
                (12.0, "12"),
                (18.0, "18"),
                (24.0, "24"),
            ],
        }),
        pill: modfx::db_pill,
    },
    Knob {
        key: "colour",
        label: "vinculum.l.colour",
        tip: "face.vinculum.colour_tip",
        c: (990.0, DECK),
        r: 34.0,
        w: 70.0,
        well: well_fn::<70>,
        scale: Some(Scale {
            min: 0.0,
            max: 1.0,
            step: 0.05,
            numbers: &[
                (0.0, "0"),
                (0.25, "25"),
                (0.5, "50"),
                (0.75, "75"),
                (1.0, "100"),
            ],
        }),
        pill: modfx::pct_pill,
    },
    Knob {
        key: "hpf",
        label: "vinculum.l.highpass",
        tip: "face.vinculum.hpf_tip",
        c: (836.0, FOOT),
        r: 30.0,
        w: 70.0,
        well: well_fn::<70>,
        scale: None,
        pill: super::hpf_pill,
    },
    Knob {
        key: "mix",
        label: "vinculum.l.mix",
        tip: "face.vinculum.mix_tip",
        c: (1022.0, FOOT),
        r: 32.0,
        w: 70.0,
        well: well_fn::<70>,
        scale: None,
        pill: modfx::pct_pill,
    },
    Knob {
        key: "out",
        label: "vinculum.l.output",
        tip: "face.vinculum.out_tip",
        c: (1196.0, FOOT),
        r: 32.0,
        w: 70.0,
        well: well_fn::<70>,
        scale: None,
        pill: modfx::db_pill,
    },
];

impl Knob {
    /// Its cell on the board: from over the knob to its well's foot.
    fn rect(&self) -> (f32, f32, f32, f32) {
        let half = (self.r + 18.0).max(self.w * 0.5);
        let top = self.c.1 - self.r - 18.0;
        let foot = self.c.1 + self.r + 62.0;
        (self.c.0 - half, top, 2.0 * half, foot - top)
    }
}

/// A knob's cell painted as the board draws it.
#[allow(clippy::too_many_arguments)]
fn knob_face(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    i: &Ink,
    kn: &Knob,
    st: KitState,
    l: &CellLook<'_>,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let (cx, cy) = kn.c;
    let c = m.p(cx, cy);
    cp::shadow(b, m, i, c, kn.r);
    cp::value_arc(b, m, i, c, kn.r, kl.value, kl.default);
    let hot = st.hovered || st.active;
    cp::skirted(b, m, i, c, kn.r, part::ang(kl.value), hot);
    name(b, s, m, i, kn.c, kn.r, kn.label);
    let at = (cx, cy + kn.r + 40.0);
    vwell(b, s, m, i, at, kn.w, Src::Str(l.value), false);
    bd::marks(b, c, (kn.r + 11.0) * m.k, s, st, l);
}

/// A control's engraved name under it.
fn name(b: &mut Brush, s: &Style, m: &Map, i: &Ink, (cx, cy): (f32, f32), r: f32, key: &str) {
    let words = engraved(12.0, i.p.legend, 0.10);
    let at = (cx, cy + r + 32.0);
    put(b, s, m, &words, at, Align2::CENTER_CENTER, Src::Key(key));
}

/// Knob `n` on its parameter: the kit's cell with every gesture, one undo step each; its
/// help while pointed at. Its rect on screen.
fn cell(host: &mut dyn FxHost, ui: &mut egui::Ui, s: &Style, m: &Map, i: &Ink, n: usize) -> Rect {
    let kn = &KNOBS[n];
    let (x, y, w, h) = kn.rect();
    let r = m.r(x, y, w, h);
    let spec = host.spec();
    let Some(info) = spec.param(kn.key) else {
        return r;
    };
    let v = spec.get(kn.key);
    let paint = |b: &mut Brush, _: Rect, s: &Style, st: KitState, l: &CellLook<'_>| {
        knob_face(b, s, m, i, kn, st, l);
    };
    let mut c = bd::at(ui, r);
    let out = controls::Cell::param(info, v)
        .size(controls::Size::M)
        .format(&kn.pill)
        .face(controls::Face {
            size: r.size() / s.k,
            value: kn.well,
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
        let word = frame::tr(info.label_key);
        hint::set_text(ui.ctx(), word, frame::tr(kn.tip), Caps::PARAM);
    }
    r
}

// ---- the lamps -------------------------------------------------------------------------

/// The jewel lamps the model has, from the right of the maker's strip: the Auto release
/// (the VCA's), or the valve colour and the limit (the vari-mu's, the opto's), and the
/// external key. Each is a true state, by [`face::lamps`]' order.
fn lamps(
    ctx: &egui::Context,
    s: &Style,
    m: &Map,
    i: &Ink,
    spec: &EffectSpec,
    keyed: bool,
) -> [Option<Lamp>; 4] {
    let p = &i.p;
    let which = model(spec);
    let all: [(&'static str, Color32, bool, bool); 4] = [
        ("vinculum.d.key", p.lamp_key, true, keyed),
        (
            "vinculum.d.auto",
            p.lamp_auto,
            which == 0,
            spec.get("rel") >= 3.5,
        ),
        (
            "vinculum.d.limit",
            p.lamp_limit,
            which != 0,
            spec.get("char") >= 0.5,
        ),
        (
            "vinculum.d.colour",
            p.lamp_valve,
            which == 2,
            spec.get("colour") > 0.0,
        ),
    ];
    let mut out = [None; 4];
    let mut x = 1280.0;
    let words = engraved(11.5, p.legend, 0.06);
    for (j, (word, lens, shown, on)) in all.into_iter().enumerate().rev() {
        if !shown {
            continue;
        }
        let w = text_w(ctx, s, m, &words, Src::Key(word));
        let jx = x - w - 20.0;
        out[j] = Some(Lamp {
            word,
            lens,
            on,
            jewel: m.p(jx, STRIP),
            rad: 11.0 * m.k,
            text: m.r(x - w, STRIP - 7.0, w, 14.0),
        });
        x = jx - 36.0;
    }
    out
}

/// The maker's strip's middle.
const STRIP: f32 = 80.0;

/// The maker's strip: the mark, the name, the model's own name, the lamps.
fn strip(b: &mut Brush, s: &Style, m: &Map, i: &Ink, spec: &EffectSpec, lamps: &[Option<Lamp>; 4]) {
    let (k, p) = (m.k, &i.p);
    let ctx = b.ctx().clone();
    for x in [72.0, 84.0] {
        b.circle_stroke(m.p(x, STRIP), 9.0 * k, 2.0 * k, p.legend);
    }
    let maker = Words::new(24.0, p.legend).caps(24.0 * 0.02);
    let key = Src::Key("picker.dev.vinculum.name");
    put(b, s, m, &maker, (104.0, 89.0), Align2::LEFT_CENTER, key);
    // The rule where the board has it, clear of the name.
    let x = (104.0 + text_w(&ctx, s, m, &maker, key) + 16.0).max(320.0);
    b.vline(
        m.p(x, 0.0).x,
        m.p(0.0, STRIP - 14.0).y,
        m.p(0.0, STRIP + 14.0).y,
        1.2 * k,
        with_alpha(p.legend, 0.7),
    );
    let own = [
        "vinculum.face.vca",
        "vinculum.face.opto",
        "vinculum.face.varimu",
    ][model(spec)];
    let words = engraved(12.0, p.legend, 0.06);
    let at = (x + 14.0, STRIP + 5.0);
    put(b, s, m, &words, at, Align2::LEFT_CENTER, Src::Key(own));
    for l in lamps.iter().flatten() {
        let words = engraved(11.5, if l.on { p.legend } else { p.leg_dim }, 0.06);
        let right = (l.text.right() - m.p(0.0, 0.0).x) / k;
        let at = (right, STRIP + 5.0);
        put(b, s, m, &words, at, Align2::RIGHT_CENTER, Src::Key(l.word));
        cp::jewel(b, m, i, l.jewel, l.on, l.lens);
    }
}

// ---- the foot --------------------------------------------------------------------------

/// The window on the gain element (board).
const ELEMENT: (f32, f32, f32, f32) = (60.0, 694.0, 456.0, 166.0);

/// The model's gain element behind its window, lit by the reduction as today: the VCA's
/// board and its control voltage's LED, the opto's cell, the vari-mu's valves.
fn element(b: &mut Brush, s: &Style, m: &Map, spec: &EffectSpec, gr: f32) {
    let r = m.r(ELEMENT.0, ELEMENT.1, ELEMENT.2, ELEMENT.3);
    // The parts keep their proportions in a window about half of Classic's.
    let half = &s.scaled(m.k * 0.72);
    match model(spec) {
        1 => {
            let limit = spec.get("char") >= 0.5;
            parts::opto(b, half, r, (gr / 7.0).clamp(0.0, 1.0), limit);
        }
        2 => {
            let heat = 0.55 + 0.45 * spec.get("colour").clamp(0.0, 1.0);
            parts::valves(b, half, r, heat, (gr / 14.0).clamp(0.0, 0.8));
        }
        _ => {
            let led = s
                .skin
                .accent2_in(true)
                .unwrap_or_else(|| art::c(crate::kit::skin::racks::LENS_RED));
            // The chip's word at the board's size, whatever the window's.
            parts::vca(b, half, r, (gr / 8.0).clamp(0.0, 1.0), led, 13.0 * m.k);
        }
    }
    art::glass(b, r, m.k);
}

/// The key's field: the detector's own input or a strip of the desk (in a plug-in, the
/// host's sidechain input). Where it was drawn.
fn key_field(
    host: &mut dyn FxHost,
    st: &State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    i: &Ink,
) -> Rect {
    let rect = m.r(552.0, 734.0, 200.0, 28.0);
    let id = ui.id().with("vinculum-console-key");
    let resp = ui.interact(rect, id, Sense::click());
    let name = frame::tr("vinculum.l.key");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let open_id = id.with("open");
    let mut open = ui.data(|d| d.get_temp::<bool>(open_id)).unwrap_or(false);
    if resp.clicked() {
        open = !open;
        ui.data_mut(|d| d.insert_temp(open_id, open));
    }
    let look = KitState::of(&resp, open);
    let anchor = controls::Anchor {
        at: rect.left_bottom(),
        field: rect,
    };
    let own = Src::Key("vinculum.key_own");
    let mut target = None;
    match st.key.as_ref().and_then(|(_, k)| k.as_ref()) {
        Some(KeySource::Strips {
            current,
            label,
            options,
        }) => {
            let text = if current.is_none() {
                own
            } else {
                Src::Str(label)
            };
            with_brush(ui.painter(), |b| field(b, s, m, i, rect, text, look));
            if open {
                let mut items = vec![frame::radio(own, current.is_none())];
                items.extend(
                    options
                        .iter()
                        .map(|(sid, text)| frame::radio(Src::Str(text), *current == Some(*sid))),
                );
                if let Some(j) = controls::list(ui, s, id, anchor, 200.0, &items) {
                    let to = j.checked_sub(1).and_then(|j| options.get(j)).map(|o| o.0);
                    target = Some(KeyTarget::Strip(to));
                }
            }
        }
        Some(KeySource::Switch(on)) => {
            let side = Src::Key("vinculum.key.sidechain");
            let text = if *on { side } else { own };
            with_brush(ui.painter(), |b| field(b, s, m, i, rect, text, look));
            if open {
                let items = [frame::radio(own, !on), frame::radio(side, *on)];
                if let Some(j) = controls::list(ui, s, id, anchor, 200.0, &items) {
                    target = Some(KeyTarget::Switch(j == 1));
                }
            }
        }
        // A host with no key to offer: the detector hears its own input.
        None => with_brush(ui.painter(), |b| field(b, s, m, i, rect, own, look)),
    }
    if resp.hovered() {
        let caps = Caps {
            menu: true,
            ..Caps::NONE
        };
        hint::set_text(ui.ctx(), name, frame::tr("vinculum.key_tip"), caps);
    }
    if let Some(t) = target {
        host.set_key_source(t);
    }
    rect
}

/// The key's field painted: a well, what is chosen, a chevron.
fn field(b: &mut Brush, s: &Style, m: &Map, i: &Ink, r: Rect, text: Src<'_>, st: KitState) {
    let (k, p) = (m.k, &i.p);
    cp::well(b, m, i, r);
    if st.hovered || st.lit {
        b.rrect(r, 3.0 * k, Fill::Solid(with_alpha(p.value, 0.07)));
    }
    let words = Words::new(12.5, p.value);
    words.put(b, s, m, (564.0, 753.0), 166.0, Align2::LEFT_CENTER, text);
    let v = [m.p(737.0, 745.0), m.p(742.0, 751.0), m.p(747.0, 745.0)];
    b.polyline(&v, 1.6 * k, i.well_dim);
    if st.focused {
        crate::kit::focus_ring(b, r, 3.0 * k, s);
    }
}

// ---- the face --------------------------------------------------------------------------

/// The bracket over the model's own controls and its words, by model; the gain element's
/// title.
const OWN: [((f32, f32), &str, &str); 3] = [
    (
        (520.0, 1032.0),
        "face.vinculum.own.0",
        "face.vinculum.element.0",
    ),
    (
        (520.0, 1012.0),
        "face.vinculum.own.1",
        "face.vinculum.element.1",
    ),
    (
        (520.0, 1056.0),
        "face.vinculum.own.2",
        "face.vinculum.element.2",
    ),
];

/// Everything the console draws and reaches, in `body`.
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
    // The key's source, asked again only when the host's revision moves.
    let rev = host.revision();
    if st.key.as_ref().is_none_or(|(r, _)| *r != rev) {
        st.key = Some((rev, host.key_source()));
    }
    // The displays move while sound comes through and until the needles are home; then they
    // hold (ADR 0106).
    let (time, dt) = ui.input(|i| (i.time, i.stable_dt.min(0.1)));
    let con = &mut st.console;
    if now.seen && now.in_db.max(now.out_db).max(now.key_db) > QUIET_DB {
        con.heard_at = Some(time);
    }
    let recent = con
        .heard_at
        .is_some_and(|t| (0.0..TAIL_S).contains(&(time - t)));
    let v = &st.view;
    let moving = v.needle_gr > 0.05 || v.needle_out > -59.0 || v.peak() > 0.05;
    con.live = recent || moving;
    if con.live {
        st.view.update(now, dt);
    }
    // The lamps answer first, then the unit is drawn with what they did.
    let keyed = now.keyed || routed(&st.key);
    let l = lamps(ui.ctx(), s, m, i, host.spec(), keyed);
    let key = st.key.as_ref().and_then(|(_, k)| k.as_ref());
    face::lamp_edit(host, ui, s, &l, key, &mut st.lamp_mem);
    let l = lamps(ui.ctx(), s, m, i, host.spec(), keyed);
    st.lamps = l;

    let spec = host.spec().clone();
    let which = model(&spec);
    let (span, own, element_word) = OWN[which];
    with_brush(&ui.painter_at(body), |b| {
        let con = &mut st.console;
        let key = (body, *i);
        if con.baked_for != Some(key) || !b.replay(&con.baked) {
            con.baked = b.record(|b| lines(b, m, i, body));
            con.baked_for = Some(key);
        }
        strip(b, s, m, i, &spec, &l);
        glass::meters(b, s, m, i, &st.view);
        glass::show(b, s, m, i, &spec, &st.view, now, keyed);
        super::console_steps::bracket(b, s, m, i, span, 426.0, own);
        cp::title(b, s, m, i, (60.0, 680.0), 456.0, element_word);
        cp::title(b, s, m, i, (548.0, 680.0), 352.0, "vinculum.card.side");
        cp::title(b, s, m, i, (932.0, 680.0), 352.0, "vinculum.card.output");
        let label = engraved(11.5, i.p.leg_dim, 0.08);
        let at = (552.0, 726.0);
        put(
            b,
            s,
            m,
            &label,
            at,
            Align2::LEFT_CENTER,
            Src::Key("vinculum.l.key"),
        );
        element(b, s, m, &spec, st.view.needle_gr);
        // The knobs' printed scales, on the plate: their numbers stand past the cells.
        for kn in KNOBS.iter().filter(|k| k.key != "colour" || which == 2) {
            if let Some(sc) = &kn.scale {
                cp::scale(b, s, m, i, kn.c, kn.r, sc);
            }
        }
    });

    let mut hits = Hits::default();
    let mut switches = [None; 4];
    for (n, step) in super::console_steps::OF[which].iter().enumerate() {
        switches[n] = Some(super::console_steps::step(host, ui, s, m, i, DECK, step));
    }
    st.switches = switches;
    for (n, kn) in KNOBS.iter().enumerate() {
        // The valve colour is the vari-mu's own.
        if kn.key != "colour" || which == 2 {
            hits.knobs[n] = cell(host, ui, s, m, i, n);
        }
    }
    st.key_field = Some(key_field(host, st, ui, s, m, i));
    let rect = |(x, y, w, h): (f32, f32, f32, f32)| m.r(x, y, w, h);
    hits.screen = rect(glass::SCREEN);
    hits.meters = [rect(glass::GR), rect(glass::OUT)];
    hits.element = rect(ELEMENT);
    st.display = Some(hits.screen);
    st.console.hits = hits;
}

/// The unit in its rack without its words: the plate, the windows and their cards, the
/// rules across it.
fn lines(b: &mut Brush, m: &Map, i: &Ink, body: Rect) {
    cp::rack(b, m, i, body);
    cp::faceplate(b, m, i);
    glass::cards(b, m, i);
    cp::window(b, m, i, ELEMENT);
    for y in [408.0, 660.0] {
        b.hline(
            m.p(56.0, 0.0).x,
            m.p(1284.0, 0.0).x,
            m.p(0.0, y).y,
            0.8 * m.k,
            with_alpha(i.p.f_edge, 0.5),
        );
    }
}
