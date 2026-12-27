//! Lenis as **the bench** (round 51, sixth batch; ADR 0190's way; the approved board
//! `docs/round51/faces6/lenis-A.png`, «Banco»): the whole window is the instrument. Its
//! screen shows *why* a peak is cut — the spectrum in, the outline the detector judges it
//! against (Sharpness sets its width), the threshold over that outline (Selectivity sets its
//! height), what is shaved off each peak hatched rose between the spectrum in and out, the
//! cut per frequency hanging from the top, the focus curve under it on the same axis with
//! the From / To limits and the six bands to drag, and the ring cut most named with the
//! law's numbers. The heroes stand on the enamel at full size beside it — the turned Depth
//! dial, Sharpness and Selectivity — over the readouts behind smoked glass (the most cut
//! now, the latency) and the lamp keys (Quality, Curve, *What is removed*, Channels). Time,
//! Focus, the focus band and Output are printed sections of the same front panel under the
//! screen, every knob 50 points.
//!
//! The spectrum and the cut are the engine's telemetry (`super::picture`); the outline, the
//! threshold and the ring's numbers the unit's own law (`banco_screen::Law`). When the
//! frames stop the picture settles and the face asks for no frame (ADR 0106). The cards of
//! before stay as *Classic* in the ⋯ menu (`unit_views`: `{"lenis": "classic"}`).

use super::super::board::Map;
use super::super::host::FxHost;
use super::super::{controls, frame, modfx};
use super::banco_parts::{self as parts, Kn, BLACK, WHITE};
use super::banco_screen::{self as scr, Law, Said};
pub use super::banco_screen::{Drawn, Ring};
use super::screen::Plot;
use super::State;
use crate::kit::board as part;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{LenisInk, LenisPal, LENIS_ROOMS};
use crate::kit::skin::Weight;
use crate::kit::text::{Role, Src, Text};
use crate::kit::{with_brush, Brush, Fill, Style};
use cantus_core::fx::lenis::band_key;
use cantus_dsp::lenis::FOCUS_BANDS;
use egui::{Align2, Color32, Rect, Sense};

/// The window the board was drawn on.
pub const WINDOW: (f32, f32) = (1340.0, 900.0);

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    /// The screen's glass.
    pub glass: Rect,
    /// The heroes: Depth, Sharpness, Selectivity.
    pub depth: Rect,
    pub sharp: Rect,
    pub select: Rect,
    /// The deck's knobs, by [`DECK`]'s order (the focus band's three for the band shown).
    pub knobs: [Rect; 9],
    /// The focus band's switch (its heading) and the six band keys.
    pub band_on: Rect,
    pub bands: [Rect; FOCUS_BANDS],
    /// The lamp keys.
    pub qual: [Rect; 3],
    pub curve: [Rect; 2],
    pub delta: Rect,
    pub chan: [Rect; 3],
    /// The readouts' windows.
    pub most: Rect,
    pub latency: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            glass: n,
            depth: n,
            sharp: n,
            select: n,
            knobs: [n; 9],
            band_on: n,
            bands: [n; FOCUS_BANDS],
            qual: [n; 3],
            curve: [n; 2],
            delta: n,
            chan: [n; 3],
            most: n,
            latency: n,
        }
    }
}

/// What the face shows now (tests read it).
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct Now {
    /// The ring cut most and the law's numbers for it.
    pub ring: Option<Ring>,
    /// What the screen drew.
    pub drawn: Drawn,
    /// The readouts: the most cut in the frame shown (dB, the ring's) and the latency (ms).
    pub most: f32,
    pub latency_ms: f32,
}

/// What the bench remembers between frames.
#[derive(Debug, Default)]
pub struct Banco {
    pub hits: Hits,
    pub now: Now,
    /// The ring's sentence, made again only when what it says changes.
    ring: (Option<(usize, i32, i32, crate::i18n::Locale)>, String),
}

impl Banco {
    /// The ring's sentence for `law` ("2.9 kHz rings 15.4 dB over the outline: 5.7 dB of it
    /// taken off"), or nothing, made into `self.ring.1`.
    fn ring_words(&mut self, law: &Law) {
        let Some(r) = law.ring else {
            self.ring.0 = None;
            self.ring.1.clear();
            return;
        };
        let key = (
            r.i,
            (r.over * 10.0).round() as i32,
            (r.cut * 10.0).round() as i32,
            crate::i18n::locale(),
        );
        if self.ring.0 != Some(key) {
            self.ring.0 = Some(key);
            let mut hz = String::new();
            super::screen::hz_words(r.hz, &mut hz);
            let over = format!("{:.1}", r.over);
            let cut = format!("{:.1}", r.cut);
            self.ring.1 = crate::i18n::tf(
                "face.lenis.ring",
                &[("hz", &hz), ("over", &over), ("cut", &cut)],
            );
        }
    }
}

/// The deck's knobs under the screen: Time, Focus, the focus band (its keys chosen by the
/// band shown: these stand for band 1), Output.
pub(super) const DECK: [Kn; 9] = [
    parts::deck("att", "lenis.l.att", 104.0, 70.0),
    parts::deck("rel", "lenis.l.rel", 184.0, 70.0),
    parts::deck("lo", "lenis.l.from", 284.0, 70.0),
    parts::deck("hi", "lenis.l.to", 364.0, 70.0),
    parts::deck("b0hz", "lenis.l.freq", 588.0, 70.0),
    parts::deck("b0amt", "lenis.l.amount", 668.0, 70.0),
    parts::deck("b0w", "lenis.l.width", 752.0, 80.0),
    parts::deck("mix", "lenis.l.mix", 842.0, 70.0),
    parts::deck("out", "lenis.l.output", 922.0, 70.0),
];

/// The heroes on the enamel: the turned Depth dial, Sharpness and Selectivity.
const DEPTH: Kn = Kn {
    key: "depth",
    label: "fx.lenis.depth",
    cx: 1131.0,
    top: 80.0,
    cy: 202.0,
    r: 62.0,
    well_y: 294.0,
    ww: 84.0,
    wh: 23.0,
    half: 110.0,
    lsize: 13.0,
    lstrong: true,
    vsize: 14.0,
    dial: true,
};
const SHARP: Kn = Kn {
    key: "sharp",
    label: "lenis.l.sharp",
    cx: 1066.0,
    // 1.5 over the board's 346: the names keep 0.2 em from the cap's notch at 12 o'clock.
    top: 344.5,
    cy: 390.0,
    r: 27.0,
    well_y: 430.0,
    ww: 74.0,
    wh: 21.0,
    half: 62.0,
    lsize: 12.5,
    lstrong: true,
    vsize: 12.5,
    dial: false,
};
const SELECT: Kn = Kn {
    key: "select",
    label: "lenis.l.select",
    cx: 1196.0,
    ..SHARP
};

/// The right column's lamp keys: their x, row by row (board).
const KEY_X: f32 = 978.0;
const KEY_PITCH: f32 = 106.0;
const KEY_W: f32 = 96.0;
const KEY_H: f32 = 28.0;

/// The screen's lanes for the focus's grips (`super::focus`) and today's tests: the axis
/// from `PX0` to `PX1`; the focus lane so that its guides fall on the board's (twice at
/// `FY0`, left alone at `FY1`); the spectrum's top so a gate's tab stands in the limits' row.
fn plot_of(m: &Map) -> Plot {
    use scr::{CY0, FY0, FY1, GLASS, PX0, PX1, RY, SY1};
    // `Plot::y_focus` keeps 9/70 of the lane's height clear at each end.
    let pad = 9.0 * (FY1 - FY0) / 52.0;
    let span = |y0: f32, y1: f32| Rect::from_min_max(m.p(PX0, y0), m.p(PX1, y1));
    Plot {
        glass: m.r(GLASS.0, GLASS.1, GLASS.2, GLASS.3),
        head: m.r(GLASS.0 + 18.0, GLASS.1 + 8.0, GLASS.2 - 36.0, 16.0),
        area: span(CY0, FY1 + pad),
        lane: span(CY0, CY0 + 56.0),
        spec: span(RY - 4.0, SY1),
        focus: span(FY0 - pad, FY1 + pad),
    }
}

/// Everything the bench draws and reaches, in `body`.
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
    let p = LenisPal::pick(&LENIS_ROOMS, &crate::kit::tokens::current());
    let k = m.k;
    let ctx = ui.ctx().clone();
    let dt = ui.input(|i| i.stable_dt).min(0.1);
    st.pic.update(tel, dt);
    let sr = host.sample_rate().max(1.0);
    let set0 = cantus_engine::fx::lenis::settings(host.spec());
    st.words.update(&set0, sr);
    st.display = Some(body);
    let plot = plot_of(&m);
    st.plot = Some(plot);
    with_brush(&ui.painter_at(body), |b| {
        background(b, &s, &m, &p, body);
        printed(b, &s, &m, &p);
    });
    // The screen's grips first (the limits and the bands), then the panel's controls, so
    // this frame draws what they set.
    let tab = |w: &str| (scr::tab_w(&ctx, &s, &m, &p, w) - 12.0) * k;
    let tabs = [tab(&st.words.limits.1), tab(&st.words.limits.2)];
    let hot = super::focus::edit(host, ui, &s, &plot, &set0, &mut st.hold, &mut st.band, tabs);
    let mut hits = st.banco.hits;
    hits.glass = plot.glass;
    hits.depth = parts::cell(host, ui, &s, &m, &p, &DEPTH);
    hits.sharp = parts::cell(host, ui, &s, &m, &p, &SHARP);
    hits.select = parts::cell(host, ui, &s, &m, &p, &SELECT);
    deck(host, ui, &s, &m, &p, st, &mut hits);
    keys(host, ui, &s, &m, &p, &mut hits);
    // What the controls set, drawn.
    let set = cantus_engine::fx::lenis::settings(host.spec());
    st.words.update(&set, sr);
    let law = Law::of(&set, &st.pic.level, &st.pic.cut);
    let latency_ms = cantus_dsp::lenis::latency_for(&set, sr) as f32 / sr * 1000.0;
    st.banco.ring_words(&law);
    for (n, at) in st.grips.nodes.iter_mut().enumerate() {
        *at = plot.node(&set, n);
    }
    for (hi, gate) in st.grips.gates.iter_mut().enumerate() {
        let words = if hi == 1 {
            &st.words.limits.2
        } else {
            &st.words.limits.1
        };
        let w = scr::tab_w(&ctx, &s, &m, &p, words);
        let (x, y, tw, th) = scr::tab_rect(&m, &plot, &set, hi == 1, w);
        *gate = m.r(x, y, tw, th);
    }
    st.grips.dial = Some((m.p(DEPTH.cx, DEPTH.cy), DEPTH.r * k));
    let lamps: [(&'static str, usize, Rect); 9] = [
        ("qual", 0, hits.qual[0]),
        ("qual", 1, hits.qual[1]),
        ("qual", 2, hits.qual[2]),
        ("curve", 0, hits.curve[0]),
        ("curve", 1, hits.curve[1]),
        ("delta", 1, hits.delta),
        ("chan", 0, hits.chan[0]),
        ("chan", 1, hits.chan[1]),
        ("chan", 2, hits.chan[2]),
    ];
    st.grips.keys = lamps;
    let said = Said {
        frame: &st.words.frame.1,
        from: &st.words.limits.1,
        to: &st.words.limits.2,
        ring: &st.banco.ring.1,
    };
    let mut drawn = Drawn::default();
    with_brush(&ui.painter_at(body), |b| {
        drawn = scr::paint(
            b,
            &s,
            &m,
            &p,
            &plot,
            &set,
            &st.pic,
            &law,
            (st.band, hot),
            &said,
        );
        // Most cut reads the frame the bars, the shaved spectrum and the ring's sentence
        // read: its peak, not a held one that a later frame's sentence would contradict.
        readouts(b, &s, &m, &p, st.pic.most, latency_ms, &mut hits);
        sockets(b, &s, &m, &p, &st.pic);
    });
    st.banco.hits = hits;
    st.banco.now = Now {
        ring: law.ring,
        drawn,
        most: st.pic.most,
        latency_ms,
    };
    if st.pic.moving() {
        ui.ctx().request_repaint();
    }
}

/// The bench round the instrument (it follows the theme), the enamelled case with its lit
/// edge, its carrying handles and its corner screws, the bezel and the dark glass.
fn background(b: &mut Brush, s: &Style, m: &Map, p: &LenisInk, body: Rect) {
    let k = m.k;
    b.rect(b.snap_rect(body), Fill::V(p.bench0, p.bench1));
    let (x, y, w, h) = (14.0, 46.0, 1312.0, 822.0);
    b.rrect(
        m.r(x, y + 4.0, w, h),
        16.0 * k,
        Fill::Solid(with_alpha(BLACK, p.shade)),
    );
    let face = m.r(x, y, w, h);
    b.rrect(
        face,
        16.0 * k,
        Fill::Stops(&[
            (0.0, mix(p.enamel0, WHITE, 0.18)),
            (0.08, p.enamel0),
            (1.0, p.enamel1),
        ]),
    );
    b.rrect_stroke(face, 16.0 * k, 1.4 * k, p.edge);
    b.rrect_stroke(
        m.r(x + 8.0, y + 8.0, w - 16.0, h - 16.0),
        11.0 * k,
        k,
        with_alpha(WHITE, 0.35),
    );
    b.hline(
        m.p(x + 18.0, 0.0).x,
        m.p(x + w - 18.0, 0.0).x,
        m.p(0.0, y + 1.2).y,
        1.2 * k,
        with_alpha(WHITE, 0.6),
    );
    for hx in [x + 14.0, x + w - 14.0] {
        super::art::handle(
            b,
            s,
            m.p(hx, 0.0).x,
            m.p(0.0, y + 98.0).y,
            m.p(0.0, y + h - 98.0).y,
        );
    }
    let metal = mix(p.enamel1, BLACK, 0.2);
    for (cx, cy) in [
        (x + 34.0, y + 22.0),
        (x + w - 34.0, y + 22.0),
        (x + 34.0, y + h - 22.0),
        (x + w - 34.0, y + h - 22.0),
    ] {
        part::screw(b, m.p(cx, cy), 4.4 * k, metal, WHITE, BLACK);
    }
    // The bezel and its glass (dark in every room).
    let (bx, by, bw, bh) = (60.0, 66.0, 884.0, 540.0);
    b.rrect(
        m.r(bx - 2.0, by + 3.0, bw + 4.0, bh + 2.0),
        14.0 * k,
        Fill::Solid(with_alpha(BLACK, 0.45)),
    );
    let bezel = m.r(bx, by, bw, bh);
    b.rrect(
        bezel,
        14.0 * k,
        Fill::V(p.key, mix(p.key_edge, BLACK, 0.05)),
    );
    b.rrect_stroke(bezel, 14.0 * k, 1.2 * k, mix(p.key_edge, BLACK, 0.5));
    let glass = m.r(bx + 12.0, by + 12.0, bw - 24.0, bh - 24.0);
    b.rrect(glass, 6.0 * k, Fill::V(p.glass_hi, p.glass));
    b.rrect_stroke(glass, 6.0 * k, 1.5 * k, with_alpha(BLACK, 0.8));
}

/// What is printed on the enamel and does not move: the sections' names and rules, the
/// band keys' name, the readouts' names and units, the badge and the model.
fn printed(b: &mut Brush, s: &Style, m: &Map, p: &LenisInk) {
    let hy = 630.0;
    parts::heading(b, s, m, p, (64.0, hy), 150.0, Src::Key("lenis.card.time"));
    parts::heading(b, s, m, p, (244.0, hy), 150.0, Src::Key("lenis.card.focus"));
    parts::heading(
        b,
        s,
        m,
        p,
        (806.0, hy),
        154.0,
        Src::Key("lenis.card.output"),
    );
    parts::print(12.0, p.label, Weight::Medium, 0.04).put(
        b,
        s,
        m,
        (450.0, 648.0),
        84.0,
        Align2::LEFT_CENTER,
        Src::Key("lenis.l.band"),
    );
    parts::heading(b, s, m, p, (KEY_X, 566.0), 310.0, Src::Key("fx.lenis.qual"));
    parts::heading(
        b,
        s,
        m,
        p,
        (KEY_X, 646.0),
        200.0,
        Src::Key("fx.lenis.curve"),
    );
    parts::heading(
        b,
        s,
        m,
        p,
        (1190.0, 646.0),
        98.0,
        Src::Key("lenis.k.listen"),
    );
    parts::heading(b, s, m, p, (KEY_X, 726.0), 310.0, Src::Key("fx.lenis.chan"));
    let name = parts::print(11.5, p.label, Weight::SemiBold, 0.06);
    let unit = parts::print(12.0, p.label, Weight::Medium, 0.04);
    for (x, key, u) in [
        (978.0, "lenis.r.most", "dB"),
        (1140.0, "lenis.r.latency", "ms"),
    ] {
        name.put(
            b,
            s,
            m,
            (x, 482.0),
            156.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        unit.put(
            b,
            s,
            m,
            (x + 110.0, 526.0),
            30.0,
            Align2::LEFT_CENTER,
            Src::Str(u),
        );
    }
    // The maker's badge and the model printed beside it.
    let k = m.k;
    let name_t = Text::key("picker.dev.lenis.name", Role::Title, Color32::TRANSPARENT).caps(true);
    let name_w = crate::kit::text::measure(b.ctx(), &name_t, k * 1.25).x;
    let h = 40.0 * k;
    let w = super::art::badge_width(name_w, h, k);
    let plate = Rect::from_min_size(m.p(64.0, 800.0), egui::vec2(w, h));
    let plate = super::art::badge(b, s, plate, &name_t, 1.25);
    let after = scr::board_x(m, plate.right()) + 16.0;
    parts::print(12.5, p.label, Weight::Medium, 0.04).put(
        b,
        s,
        m,
        (after.max(238.0), 826.0),
        1100.0 - after.max(238.0),
        Align2::LEFT_CENTER,
        Src::Key("lenis.model"),
    );
}

/// The deck: the focus band's keys and switch first (they choose what its knobs set), then
/// every knob of Time, Focus, the focus band and Output.
fn deck(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LenisInk,
    st: &mut State,
    hits: &mut Hits,
) {
    band(host, ui, s, m, p, st, hits);
    let n = st.band.min(FOCUS_BANDS - 1);
    for (i, kn) in DECK.iter().enumerate() {
        let kn = match i {
            4 => Kn {
                key: band_key(n, "hz"),
                ..*kn
            },
            5 => Kn {
                key: band_key(n, "amt"),
                ..*kn
            },
            6 => Kn {
                key: band_key(n, "w"),
                ..*kn
            },
            _ => *kn,
        };
        hits.knobs[i] = parts::cell(host, ui, s, m, p, &kn);
    }
}

/// The focus band's section head: its name, the band's switch (on or off; its menu offers
/// automation and learn, named as Classic names it) and the six band keys that choose which
/// band the deck shows (a click on the screen's handle chooses it too).
fn band(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LenisInk,
    st: &mut State,
    hits: &mut Hits,
) {
    let ctx = ui.ctx().clone();
    // The keys.
    let mut hover = None;
    for i in 0..FOCUS_BANDS {
        let (kx, ky) = (448.0 + (i % 3) as f32 * 29.0, 658.0 + (i / 3) as f32 * 28.0);
        let r = m.r(kx, ky, 26.0, 24.0);
        hits.bands[i] = r;
        let resp = ui.interact(r, ui.id().with(("banco-band", i)), Sense::click());
        let chosen = st.band == i;
        resp.widget_info(|| {
            egui::WidgetInfo::selected(
                egui::WidgetType::RadioButton,
                true,
                chosen,
                frame::tr("lenis.card.band"),
            )
        });
        if resp.clicked() {
            st.band = i;
        }
        if resp.hovered() {
            hover = Some(i);
            let name = crate::i18n::tf("lenis.d.band", &[("n", &(i + 1))]);
            hint::set_text(&ctx, &name, "", Caps::NONE);
        }
    }
    let n = st.band.min(FOCUS_BANDS - 1);
    // The switch: the heading's words, the pill and its state.
    let on_key = band_key(n, "on");
    let name = host
        .spec()
        .param(on_key)
        .map_or("", |i| frame::tr(i.label_key));
    let hy = 630.0;
    let head = parts::print(12.0, p.ink, Weight::SemiBold, 0.04);
    let state = parts::print(11.5, p.dim, Weight::Medium, 0.04);
    let tw = parts::text_w(&ctx, s, m, &head, Src::Key("lenis.card.band")).min(160.0);
    let bx = 446.0 + tw + 14.0;
    let word = |on: bool| {
        if on {
            "fx.lenis.bon.1"
        } else {
            "fx.lenis.bon.0"
        }
    };
    let widest = [false, true]
        .map(|on| parts::text_w(&ctx, s, m, &state, Src::Key(word(on))))
        .into_iter()
        .fold(0.0f32, f32::max);
    let r = m.r(446.0, hy - 15.0, bx + 46.0 + widest - 446.0 + 4.0, 20.0);
    hits.band_on = r;
    let on = host.spec().get(on_key) >= 0.5;
    let resp = ui.interact(r, ui.id().with("banco-band-on"), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, name));
    let learnt = controls::stepped_offer(ui, s, host, on_key, name, &resp);
    if resp.clicked() && !learnt {
        host.set(on_key, if on { 0.0 } else { 1.0 }, None);
    }
    if resp.hovered() {
        hint::set_text(&ctx, name, "", Caps::PARAM);
    }
    let on = host.spec().get(on_key) >= 0.5;
    let lit = resp.hovered();
    with_brush(ui.painter(), |b| {
        head.put(
            b,
            s,
            m,
            (446.0, hy),
            160.0,
            Align2::LEFT_CENTER,
            Src::Key("lenis.card.band"),
        );
        parts::toggle(b, m, p, (bx, hy - 13.0), on, lit);
        let ww = parts::text_w(b.ctx(), s, m, &state, Src::Key(word(on)));
        state.put(
            b,
            s,
            m,
            (bx + 46.0, hy),
            ww + 4.0,
            Align2::LEFT_CENTER,
            Src::Key(word(on)),
        );
        let from = bx + 46.0 + ww + 10.0;
        if 762.0 - from > 8.0 {
            parts::rule(b, m, p, (from, 762.0, hy - 4.0));
        }
        for i in 0..FOCUS_BANDS {
            let (kx, ky) = (448.0 + (i % 3) as f32 * 29.0, 658.0 + (i / 3) as f32 * 28.0);
            parts::band_key(b, s, m, p, (kx, ky), i, i == n, hover == Some(i));
        }
    });
}

/// A row of lamp keys on a stepped parameter: its parameter, the name its menu learns it
/// by (Classic's), its keys' words, its help, where its first key stands (board).
struct Row {
    key: &'static str,
    name: &'static str,
    words: &'static [&'static str],
    tip: &'static str,
    x: f32,
    y: f32,
}

const ROWS: [Row; 4] = [
    Row {
        key: "qual",
        name: "fx.lenis.qual",
        words: &["fx.lenis.qual.0", "fx.lenis.qual.1", "fx.lenis.qual.2"],
        tip: "lenis.tip.qual",
        x: KEY_X,
        y: 576.0,
    },
    Row {
        key: "curve",
        name: "fx.lenis.curve",
        words: &["fx.lenis.curve.0", "fx.lenis.curve.1"],
        tip: "lenis.tip.curve",
        x: KEY_X,
        y: 656.0,
    },
    // The delta: one key, pushed in to listen.
    Row {
        key: "delta",
        name: "lenis.k.listen",
        words: &["lenis.d.removed"],
        tip: "lenis.tip.delta",
        x: 1190.0,
        y: 656.0,
    },
    Row {
        key: "chan",
        name: "fx.lenis.chan",
        words: &["fx.lenis.chan.0", "fx.lenis.chan.1", "fx.lenis.chan.2"],
        tip: "lenis.tip.chan",
        x: KEY_X,
        y: 736.0,
    },
];

/// The column's lamp keys: Quality, Curve, *What is removed*, Channels.
fn keys(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LenisInk,
    hits: &mut Hits,
) {
    for row in &ROWS {
        let mut out = [Rect::NOTHING; 3];
        row_keys(host, ui, s, m, p, row, &mut out);
        match row.key {
            "qual" => hits.qual = out,
            "curve" => hits.curve = [out[0], out[1]],
            "delta" => hits.delta = out[0],
            _ => hits.chan = out,
        }
    }
}

/// One row of lamp keys: a click pushes a key in (its row's other keys come out; the delta's
/// one key in and out), one undo step; each key's menu offers automation and learn (named as
/// Classic names the row); the help line says what the row does.
#[allow(clippy::too_many_arguments)]
fn row_keys(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LenisInk,
    row: &Row,
    out: &mut [Rect; 3],
) {
    let name = frame::tr(row.name);
    let single = row.words.len() == 1;
    let lit = |host: &dyn FxHost, i: usize| {
        let now = host.spec().get(row.key).round().max(0.0) as usize;
        if single {
            now >= 1
        } else {
            now == i
        }
    };
    let mut hover = [false; 3];
    for (i, word) in row.words.iter().enumerate().take(3) {
        let x = row.x + i as f32 * KEY_PITCH;
        let r = m.r(x, row.y, KEY_W, KEY_H + 20.0);
        out[i] = r;
        let on = lit(&*host, i);
        let resp = ui.interact(r, ui.id().with(("banco-key", row.key, i)), Sense::click());
        let kind = if single {
            egui::WidgetType::Checkbox
        } else {
            egui::WidgetType::RadioButton
        };
        resp.widget_info(|| egui::WidgetInfo::selected(kind, true, on, frame::tr(word)));
        let learnt = controls::stepped_offer(ui, s, host, row.key, name, &resp);
        if resp.clicked() && !learnt {
            if single {
                host.set(row.key, if on { 0.0 } else { 1.0 }, None);
            } else if !on {
                host.set(row.key, i as f32, None);
            }
        }
        if resp.hovered() {
            hover[i] = true;
            hint::set_text(ui.ctx(), name, frame::tr(row.tip), Caps::NONE);
        }
    }
    let ons: [bool; 3] = [0, 1, 2].map(|i| lit(&*host, i));
    with_brush(ui.painter(), |b| {
        for (i, word) in row.words.iter().enumerate().take(3) {
            let x = row.x + i as f32 * KEY_PITCH;
            parts::lamp_key(b, m, p, (x, row.y, KEY_W, KEY_H), ons[i], hover[i]);
            parts::key_word(
                b,
                s,
                m,
                p,
                (x + KEY_W * 0.5, row.y + KEY_H + 15.0),
                KEY_PITCH - 4.0,
                Src::Key(word),
                ons[i],
            );
        }
    });
}

/// The readouts behind smoked glass: the most cut in the frame shown and the latency.
#[allow(clippy::too_many_arguments)]
fn readouts(
    b: &mut Brush,
    _s: &Style,
    m: &Map,
    p: &LenisInk,
    most: f32,
    latency_ms: f32,
    hits: &mut Hits,
) {
    use std::fmt::Write as _;
    let mut text = String::with_capacity(8);
    for (x, v, slot) in [
        (978.0, most, &mut hits.most),
        (1140.0, latency_ms, &mut hits.latency),
    ] {
        text.clear();
        let v = v.clamp(0.0, 999.0);
        if v >= 99.95 {
            let _ = write!(text, "{v:.0}");
        } else {
            let _ = write!(text, "{v:.1}");
        }
        parts::digits(b, m, p, (x, 490.0, 104.0, 42.0), &text, 3);
        *slot = m.r(x, 490.0, 104.0, 42.0);
    }
}

/// The sockets along the foot: Input and Output, each with its signal lamp lit by the
/// block's peak and its name printed before it.
fn sockets(b: &mut Brush, s: &Style, m: &Map, p: &LenisInk, pic: &super::picture::Picture) {
    let level = |peak: f32| {
        if peak <= 1e-5 {
            0.0
        } else {
            ((20.0 * cantus_dsp::math::log10(peak) + 48.0) / 48.0).clamp(0.0, 1.0)
        }
    };
    let words = parts::print(11.5, p.label, Weight::SemiBold, 0.06);
    for (cx, key, peak) in [
        (1130.0, "lenis.socket.in", pic.in_peak),
        (1262.0, "lenis.socket.out", pic.out_peak),
    ] {
        super::art::socket(b, s, m.p(cx, 822.0), 10.0 * m.k);
        super::art::signal(b, s, m.p(cx - 34.0, 822.0), level(peak));
        words.put(
            b,
            s,
            m,
            (cx - 48.0, 826.0),
            90.0,
            Align2::RIGHT_CENTER,
            Src::Key(key),
        );
    }
}
