//! «The tab» (round 51, sixth batch, direction A; `docs/round51/faces6.md` «### Aequalis»,
//! board `tools/design/r51faces6/aequalis.py`): today's display kept whole — every band's
//! curve and dot, the analyser's in, out, key and collisions, the zones, both scales — over
//! one strip, the selected band's editor, joined to its dot by a tab that stands under the
//! band's frequency.
//!
//! - The tool row over the glass: the key strip, Match, the display's range, the processing
//!   mode in its short words, the analyser's Freeze, Grab and Collisions, and its settings.
//! - In the glass's empty top-left corner the analyser's legend is its toggle: In, Out, Key.
//!   The dBFS scale has a gutter of its own at the right, past 20 kHz's rule.
//! - Piano at the axis row's left end, by the keyboard it opens.
//! - The deck: Output at the left (Gain, Scale, Auto), then the strip, whose top edge rises
//!   into an ear in the band's colour with its number, under the band's frequency; the
//!   band's axis marker is enlarged and joined to it by a solid line, broken round any axis
//!   word. The ear follows the band while it is dragged; under ~61 Hz it stops at the
//!   strip's start and the line slants.
//! - The strip: power, «Band 5 +1», ‹ shape ›, •••, St/L/R/M/S, Solo, Dynamic, Gain–Q;
//!   Freq, Gain and Q as heroes in the band's colour (Freq, Q and Slope for a cut); its
//!   Dynamics (‹ Above threshold ›, Threshold, Range, Ratio, Attack, Release, Key, the last
//!   seconds with the threshold you drag, «−3.0 dB now»).
//!
//! On purpose, differing from today: the floating band plate is gone (the strip under the
//! dot says the same), and so is the mini display's threshold word (its knob says it); one
//! Dynamic switch. EQ match takes the strip's place while it listens, as it takes the band
//! cards' place in Classic.

use super::display::{self, Layout};
use super::tab_deck as deck;
use super::tab_parts::{self as parts, sans, semi, text_w, BLACK};
use super::{panel, EqEditor, MatchState, Said, Words as EqWords, MODE_KEYS};
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{AequalisInk, AequalisPal, AEQUALIS_ROOMS};
use crate::kit::text::Src;
use crate::kit::{with_brush, Fill, Style};
use crate::views::fx::board::{self as bd, Map};
use crate::views::fx::controls;
use crate::views::fx::frame::{self, tr};
use crate::views::fx::host::FxHost;
use cantus_dsp::aequalis::{self, Mode, Resolution};
use egui::{pos2, vec2, Align2, Rect, Sense};
use std::fmt::Write as _;

/// The window it is drawn for, at 100 % (the frame's header and footer included).
pub const WINDOW: (f32, f32) = (1180.0, 640.0);
/// The glass (board): the plot from y 72 and the axis row under it, to y 466.
const GLASS: (f32, f32, f32, f32) = (18.0, 72.0, 1144.0, 394.0);
/// The Piano switch's width (board), at the axis row's left end.
const PIANO_W: f32 = 84.0;
/// The analyser's dBFS gutter at the glass's right.
const GUTTER: f32 = 40.0;
/// The tool row's top and height.
const TOOLS: (f32, f32) = (44.0, 24.0);

/// Where the face put each control this frame, by name — for tests and tools to aim at
/// what is on screen rather than mirror the layout.
#[derive(Clone, Debug, Default)]
pub struct Hits {
    rects: Vec<(&'static str, Rect)>,
}

impl Hits {
    pub(super) fn put(&mut self, name: &'static str, r: Rect) {
        self.rects.push((name, r));
    }

    /// The rect of `name`: «glass», «legend.in», «legend.out», «legend.key», «piano»,
    /// «tool.key», «tool.match», «tool.range», «tool.mode», «tool.freeze», «tool.grab»,
    /// «tool.collisions», «tool.res», «tool.analyser», «output.out», «output.scale»,
    /// «output.auto», «strip», «ear», «marker», «power», «title», «menu», «shape»,
    /// «shape.prev», «shape.next», «place», «solo», «dynamic», «gq», «hero.freq»,
    /// «hero.gain», «hero.q», «hero.slope», «dir», «dyn.thr», «dyn.range», «dyn.ratio»,
    /// «dyn.att», «dyn.rel», «key», «history», «now».
    pub fn get(&self, name: &str) -> Option<Rect> {
        self.rects.iter().find(|(n, _)| *n == name).map(|(_, r)| *r)
    }

    fn clear(&mut self) {
        self.rects.clear();
    }
}

/// What the tab remembers between frames.
#[derive(Debug, Default)]
pub struct Tab {
    pub hits: Hits,
    /// Something moved this frame (the spectra, the dynamics, a gesture).
    live: bool,
    /// The spectra and the history's newest column as they stood last frame.
    seen: (u32, u32),
    /// The analyser's settings field's words.
    analyser: String,
    /// «−3.0 dB now» (tenths of a dB).
    pub(super) now: Said<i32>,
    /// «Auto −8.7 dB» (tenths of a dB).
    pub(super) auto: Said<i32>,
}

impl Tab {
    /// The face moves: it wants the next frame.
    pub fn live(&self) -> bool {
        self.live
    }
}

/// The face in the frame's body.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut EqEditor,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    sr: f32,
) {
    let m = Map::window_of(body, WINDOW.0, WINDOW.1);
    let p = AequalisPal::pick(&AEQUALIS_ROOMS, &crate::kit::tokens::current());
    let mut hits = std::mem::take(&mut st.tab.hits);
    hits.clear();
    with_brush(ui.painter(), |b| {
        parts::case(b, &m, &p, body);
        parts::panel(b, &m, &p, m.r(10.0, 40.0, 1160.0, 432.0), 7.0);
    });
    let key_on = tel[aequalis::telemetry::KEY_ON] >= 0.5 || panel::key_chosen(st);
    // The legend's toggles first: the display keeps its words clear of them.
    let chips = legend_rects(ui.ctx(), s, &m);
    let (x, y, w, h) = GLASS;
    let glass = m.r(x, y, w, h);
    let mut words = std::mem::take(&mut st.words);
    let layout = Layout {
        head: false,
        gutter: GUTTER * m.k / s.k,
        legend: Some(chips[0].union(chips[2]).expand(3.0 * m.k)),
        plate: false,
        // Piano and its gap, at the axis row's left end (`piano`).
        axis_clear: (PIANO_W + 6.0) * m.k / s.k,
    };
    display::show(host, st, ui, s, glass, tel, sr, &mut words, layout);
    hits.put("glass", glass);
    tools(host, st, ui, s, &m, &p, &mut words, key_on, &mut hits);
    legend(st, ui, s, &m, &p, &chips, key_on, &mut hits);
    piano(st, ui, s, &m, &mut hits);
    deck::output(host, st, ui, s, &m, &p, tel, &mut hits);
    if st.matching.is_some() {
        let r = m.r(178.0, 474.0, 984.0, 136.0);
        hits.put("strip", r);
        panel::match_card(host, st, &mut words, ui, s, r, tel, sr);
    } else {
        deck::strip(host, st, ui, s, &m, &p, &mut words, &mut hits);
    }
    st.words = words;
    st.tab.hits = hits;
    settle(st);
}

/// Whether anything moved since the last frame: the spectra (new pairs, or their fall),
/// the dynamics' history, a gesture under way, a list open, EQ match listening.
fn settle(st: &mut EqEditor) {
    let mut sum = 0.0f32;
    for (i, ((a, b), c)) in st.pre.iter().zip(&st.post).zip(&st.key).enumerate() {
        sum += (a + 2.0 * b + 3.0 * c) * (1.0 + (i % 7) as f32);
    }
    // The newest column of the dynamics' history: while the bands are still and silent it
    // repeats (the history still fills behind it, the same flat line).
    let hist = st
        .history
        .back()
        .map_or(0.0, |(d, l)| d.iter().chain(l.iter()).sum::<f32>());
    let seen = (sum.to_bits(), hist.to_bits());
    let moved = seen != st.tab.seen;
    st.tab.seen = seen;
    st.tab.live = moved
        || st.drag.is_some()
        || st.rubber.is_some()
        || st.axis.is_some()
        || st.hist_drag
        || st.typing.is_some()
        || st.menu.is_some()
        || st.matching.is_some();
}

/// A kit control's child area at board `(x, y, w, h)`, and its width in the style's
/// points (the board's scale may differ a hair from the style's).
fn at(
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    (x, y, w, h): (f32, f32, f32, f32),
) -> (egui::Ui, f32) {
    (bd::at(ui, m.r(x, y, w, h)), w * m.k / s.k)
}

// ---- the tool row ------------------------------------------------------------------------

/// The tool row: the key strip, Match, the display's range, the processing mode (and the
/// linear phase's resolution while it is the mode); the analyser's Freeze, Grab and
/// Collisions, and its settings to the glass's right edge.
#[allow(clippy::too_many_arguments)]
fn tools(
    host: &mut dyn FxHost,
    st: &mut EqEditor,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &AequalisInk,
    words: &mut EqWords,
    key_on: bool,
    hits: &mut Hits,
) {
    let (y, h) = TOOLS;
    // The kit's switches and fields are a row high (22): centred in the board's 24.
    let ky = y + (h - controls::ROW) * 0.5;
    let row = controls::ROW;
    let (mut c, _) = at(ui, s, m, (18.0, ky, 156.0, row));
    panel::key_picker(host, st, &mut c, s);
    hits.put("tool.key", m.r(18.0, ky, 150.0, row));
    let matching = st.matching.is_some();
    let (mut c, w) = at(ui, s, m, (176.0, ky, 70.0, row));
    let r = controls::key(
        &mut c,
        s,
        Src::Key("eq.match"),
        tr("eq.match_tip"),
        w,
        matching,
    );
    hits.put("tool.match", r.rect);
    if r.clicked() {
        st.matching = if matching {
            None
        } else {
            Some(MatchState::default())
        };
    }
    let range = st.range_db;
    let text = words.range.get(range.round() as u32, |t| {
        let _ = write!(t, "\u{b1}{range:.0} dB");
    });
    let (mut c, w) = at(ui, s, m, (254.0, ky, 80.0, row));
    let id = c.id().with("eq-tab-range");
    hits.put("tool.range", m.r(254.0, ky, 80.0, row));
    if let Some(a) = controls::field(&mut c, s, id, text, tr("eq.range_tip"), w) {
        let items: [crate::kit::menu::Item<'_>; 5] = std::array::from_fn(|i| {
            frame::radio(
                Src::Str(panel::RANGE_WORDS[i]),
                (super::RANGES[i] - range).abs() < 0.01,
            )
        });
        if let Some(i) = controls::list(&mut c, s, id, a, 96.0, &items) {
            st.range_db = super::RANGES[i];
        }
    }
    let x = mode_seg(host, ui, s, m, p, 346.0, hits);
    // Freeze, Grab, Collisions: each as wide as its word in capitals and its switch.
    let mut x = x + 18.0;
    let caps = sans(11.5, p.label).caps(11.5 * 0.04);
    let ctx = ui.ctx().clone();
    let show = st.show;
    let pills: [(&str, &str, bool, bool, &'static str); 3] = [
        (
            "eq.an.freeze",
            "eq.an.freeze_tip",
            show.freeze,
            true,
            "tool.freeze",
        ),
        ("eq.an.grab", "eq.an.grab_tip", show.grab, true, "tool.grab"),
        (
            "eq.an.collisions",
            "eq.an.collisions_tip",
            show.collisions,
            key_on,
            "tool.collisions",
        ),
    ];
    let mut flip = None;
    for (i, (label, tip, on, enabled, name)) in pills.into_iter().enumerate() {
        let wd = 52.0 + text_w(&ctx, s, m, &caps, Src::Key(label));
        let (mut c, w) = at(ui, s, m, (x, ky, wd, row));
        let led = |ui: &mut egui::Ui| controls::led(ui, s, on, Src::Key(label), tr(tip), w);
        let r = if enabled {
            led(&mut c)
        } else {
            c.add_enabled_ui(false, led).inner
        };
        hits.put(name, r.rect);
        if r.clicked() {
            flip = Some(i);
        }
        x += wd + 6.0;
    }
    match flip {
        Some(0) => st.show.freeze = !st.show.freeze,
        Some(1) => st.show.grab = !st.show.grab,
        Some(2) => st.show.collisions = !st.show.collisions,
        _ => {}
    }
    // The linear phase's resolution, while it is the mode: its latency named in its list.
    let spec = host.spec();
    let mode = Mode::from_index(spec.get("mode").round() as usize);
    if mode == Mode::LinearPhase {
        let res = Resolution::from_index(spec.get("lp_res").round() as usize);
        let wd = 96.0;
        let (mut c, w) = at(ui, s, m, (x, ky, wd, row));
        hits.put("tool.res", m.r(x, ky, wd, row));
        let id = c.id().with("eq-tab-res");
        let value = tr(super::RES_KEYS[res.index().min(3)]);
        if let Some(a) =
            controls::field_key(&mut c, s, host, "lp_res", id, value, tr("eq.res_tip"), w)
        {
            let sr = host.sample_rate();
            let rows: Vec<String> = Resolution::ALL
                .iter()
                .map(|r| {
                    let lat = aequalis::latency_of(Mode::LinearPhase, *r, sr);
                    format!(
                        "{} \u{b7} {:.0} ms",
                        tr(super::RES_KEYS[r.index().min(3)]),
                        lat as f32 / sr * 1_000.0
                    )
                })
                .collect();
            let items: Vec<crate::kit::menu::Item<'_>> = rows
                .iter()
                .zip(Resolution::ALL)
                .map(|(t, r)| frame::radio(Src::Str(t), r == res))
                .collect();
            if let Some(i) = controls::list(&mut c, s, id, a, 160.0, &items) {
                host.set("lp_res", i as f32, None);
            }
        }
        x += wd + 6.0;
    }
    // The analyser's settings to the glass's right edge, in full where they fit (the
    // board's 300 points do in both languages); in their first two words where the
    // resolution's field took the room.
    let wd = GLASS.0 + GLASS.2 - x - 2.0;
    let v = st.show;
    let mut t = std::mem::take(&mut st.tab.analyser);
    t.clear();
    let _ = write!(
        t,
        "{} \u{b7} {} \u{b7} {:.0} dB \u{b7} {:.1} dB/oct",
        tr(super::AN_RES_KEYS[v.resolution.min(3)]),
        tr(super::SPEED_KEYS[v.speed.min(4)]),
        v.range_db,
        v.tilt
    );
    if text_w(&ctx, s, m, &sans(12.0, p.ink), Src::Str(&t)) + 34.0 > wd {
        t.clear();
        let _ = write!(
            t,
            "{} \u{b7} {}",
            tr(super::AN_RES_KEYS[v.resolution.min(3)]),
            tr(super::SPEED_KEYS[v.speed.min(4)]),
        );
    }
    let (mut c, w) = at(ui, s, m, (x + 2.0, ky, wd, row));
    hits.put("tool.analyser", m.r(x + 2.0, ky, wd, row));
    let id = c.id().with("eq-tab-an");
    if let Some(a) = controls::field(&mut c, s, id, &t, tr("eq.an.settings_tip"), w) {
        panel::analyser_list(st, &mut c, s, id, a);
    }
    st.tab.analyser = t;
}

/// The processing mode in the locale's short words, each segment as wide as its word
/// (the board's): its menu, learn and modulation as a parameter's. Returns its right end.
fn mode_seg(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &AequalisInk,
    x0: f32,
    hits: &mut Hits,
) -> f32 {
    let (y, h) = TOOLS;
    let k = m.k;
    let ctx = ui.ctx().clone();
    let chosen = host.spec().get("mode").round().clamp(0.0, 2.0) as usize;
    let on = semi(12.0, p.key_on_ink);
    let off = sans(12.0, p.label);
    let mut xs = [x0; 4];
    for i in 0..3 {
        let short = SHORT[i];
        xs[i + 1] = xs[i] + text_w(&ctx, s, m, &on, Src::Key(short)) + 22.0;
    }
    let r = m.r(x0, y, xs[3] - x0, h);
    hits.put("tool.mode", r);
    let name = host.spec().param("mode").map_or("", |i| tr(i.label_key));
    let resp = ui.interact(r, ui.id().with("eq-tab-mode"), Sense::click());
    let learnt = controls::stepped_offer(ui, s, host, "mode", name, &resp);
    resp.widget_info(|| {
        egui::WidgetInfo::selected(
            egui::WidgetType::RadioGroup,
            true,
            true,
            tr(MODE_KEYS[chosen]),
        )
    });
    if resp.clicked() && !learnt {
        if let Some(pt) = resp.interact_pointer_pos() {
            let bx = (pt.x - m.p(0.0, 0.0).x) / k;
            if let Some(i) = (0..3).find(|i| bx >= xs[*i] && bx < xs[i + 1]) {
                host.set("mode", i as f32, None);
            }
        }
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), name, tr(MODE_KEYS[chosen]), Caps::NONE);
    }
    with_brush(ui.painter(), |b| {
        b.rrect(r, 4.0 * k, Fill::Solid(mix(p.key, BLACK, 0.25)));
        b.rrect_stroke(r, 4.0 * k, 0.8 * k, p.edge);
        for i in 0..3 {
            let (a, c) = (xs[i], xs[i + 1]);
            if i == chosen {
                let sr = m.r(a + 2.0, y + 2.0, c - a - 4.0, h - 4.0);
                b.rrect(sr, 3.0 * k, Fill::Solid(p.key_on));
                b.rrect_stroke(sr, 3.0 * k, 0.8 * k, p.acc);
            } else if i > 0 && i != chosen + 1 {
                b.vline(
                    m.p(a, 0.0).x,
                    m.p(0.0, y + 5.0).y,
                    m.p(0.0, y + h - 5.0).y,
                    0.8 * k,
                    with_alpha(p.dim, 0.4),
                );
            }
            let w = if i == chosen { &on } else { &off };
            w.put(
                b,
                s,
                m,
                ((a + c) * 0.5, y + h * 0.5 + 12.0 * 0.36),
                c - a,
                Align2::CENTER_CENTER,
                Src::Key(SHORT[i]),
            );
        }
    });
    xs[3]
}

/// The modes' short words.
const SHORT: [&str; 3] = ["eq.mode.0.short", "eq.mode.1.short", "eq.mode.2.short"];

// ---- the legend, the piano ---------------------------------------------------------------

/// The legend's words (In, Out, Key) and their tips.
const LEGEND: [(&str, &str, &str); 3] = [
    ("eq.an.pre", "eq.an.pre_tip", "legend.in"),
    ("eq.an.post", "eq.an.post_tip", "legend.out"),
    ("eq.an.key", "eq.an.key_tip", "legend.key"),
];

/// Where the legend's three toggles stand: in the glass's top-left corner, each as wide
/// as its swatch and word.
fn legend_rects(ctx: &egui::Context, s: &Style, m: &Map) -> [Rect; 3] {
    let w = sans(11.0, BLACK);
    let (mut x, y, h) = (GLASS.0 + 8.0, GLASS.1 + 30.0, 20.0);
    std::array::from_fn(|i| {
        let wd = 23.0 + text_w(ctx, s, m, &w, Src::Key(LEGEND[i].0)) + 6.0;
        let r = m.r(x, y, wd, h);
        x += wd + 4.0;
        r
    })
}

/// The analyser's legend as its toggle: each word lit while its spectrum is drawn, its
/// swatch the line it names (the input's fill, the output's line, the key's dashes). The
/// key's is out of reach while no key strip is chosen.
#[allow(clippy::too_many_arguments)]
fn legend(
    st: &mut EqEditor,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &AequalisInk,
    chips: &[Rect; 3],
    key_on: bool,
    hits: &mut Hits,
) {
    let k = m.k;
    let shown = [st.show.pre, st.show.post, st.show.key];
    for (i, r) in chips.iter().enumerate() {
        let (label, tip, name) = LEGEND[i];
        hits.put(name, *r);
        let enabled = i != 2 || key_on;
        let sense = if enabled {
            Sense::click()
        } else {
            Sense::hover()
        };
        let resp = ui.interact(*r, ui.id().with(("eq-tab-legend", i)), sense);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::Checkbox, enabled, shown[i], tr(label))
        });
        if resp.hovered() {
            hint::set_text(ui.ctx(), tr(label), tr(tip), Caps::NONE);
        }
        if resp.clicked() {
            match i {
                0 => st.show.pre = !st.show.pre,
                1 => st.show.post = !st.show.post,
                _ => st.show.key = !st.show.key,
            }
        }
        let on = shown[i] && enabled;
        let hot = resp.hovered() && enabled;
        with_brush(ui.painter(), |b| {
            let (ground, edge, ink) = if on {
                (p.key_on, p.acc, p.key_on_ink)
            } else {
                (with_alpha(p.key, 0.92), p.edge, p.label)
            };
            b.rrect(*r, 4.0 * k, Fill::Solid(ground));
            b.rrect_stroke(*r, 4.0 * k, if hot { 1.4 } else { 0.8 } * k, edge);
            let ink = if enabled { ink } else { with_alpha(ink, 0.45) };
            let a = r.left() + 5.0 * k;
            let cy = r.center().y;
            match i {
                0 => {
                    let sw = Rect::from_min_size(pos2(a, cy - 5.0 * k), vec2(13.0 * k, 10.0 * k));
                    b.rrect(sw, 2.0 * k, Fill::Solid(p.in_fill));
                    b.rrect_stroke(sw, 2.0 * k, 0.8 * k, p.in_edge);
                }
                1 => b.segment(pos2(a, cy), pos2(a + 13.0 * k, cy), 2.4 * k, p.out, false),
                _ => super::display::dashed(
                    b,
                    &[pos2(a, cy), pos2(a + 13.0 * k, cy)],
                    1.6 * k,
                    p.keyc,
                    3.0 * k,
                    2.0 * k,
                ),
            }
            let bx = (r.left() - m.p(0.0, 0.0).x) / k + 22.0;
            let by = GLASS.1 + 30.0 + 14.0;
            sans(11.0, ink).put(
                b,
                s,
                m,
                (bx, by),
                200.0,
                Align2::LEFT_CENTER,
                Src::Key(label),
            );
        });
    }
}

/// Piano at the axis row's left end, by the keyboard it opens: a drag on the keys then
/// moves in semitones.
fn piano(st: &mut EqEditor, ui: &mut egui::Ui, s: &Style, m: &Map, hits: &mut Hits) {
    let Some(plot) = st.plot else {
        return;
    };
    let r = Rect::from_min_size(
        pos2(m.p(GLASS.0, 0.0).x, plot.bottom() + 4.0 * m.k),
        vec2(PIANO_W * m.k, controls::ROW * m.k),
    );
    hits.put("piano", r);
    let mut c = bd::at(ui, r);
    if controls::led(
        &mut c,
        s,
        st.piano,
        Src::Key("eq.piano"),
        tr("eq.piano_tip"),
        PIANO_W * m.k / s.k,
    )
    .clicked()
    {
        st.piano = !st.piano;
    }
}
