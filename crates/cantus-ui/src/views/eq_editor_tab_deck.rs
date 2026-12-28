//! «The tab»'s deck (round 51, sixth batch): Output at the left, then the strip — the
//! selected band's editor, its top edge rising into the tab under the band's frequency —
//! with its head, its heroes and its dynamics. Every knob is the kit's cell (drag, wheel,
//! keys, typing, its menu, learn, modulation), each gesture one step of the host's undo;
//! every switch of a parameter offers its menu and learn as Classic's does.

use super::display::{Geo, Menu, MenuKind};
use super::tab::Hits;
use super::tab_parts::{self as parts, mono, sans, semi, text_w, Kn};
use super::{
    band_color, bands_of, binfo, bkey, panel, set_band, set_solo, used, EqEditor, Words as EqWords,
    HISTORY, PLACE_KEYS, SHAPE_KEYS,
};
use crate::i18n::tf;
use crate::kit::color::with_alpha;
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::AequalisInk;
use crate::kit::text::Src;
use crate::kit::{with_brush, Fill, State as KitState, Style};
use crate::views::fx::board::{self as bd, Map};
use crate::views::fx::controls;
use crate::views::fx::frame::tr;
use crate::views::fx::host::FxHost;
use cantus_dsp::{BandSettings, EqShape};
use egui::{pos2, vec2, Align2, Color32, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// The deck's top and bottom (board).
const DECK: (f32, f32) = (474.0, 610.0);
/// The output card's ends.
const OUTPUT: (f32, f32) = (18.0, 170.0);
/// The strip's ends.
const STRIP: (f32, f32) = (178.0, 1162.0);
/// The tab: 30 points wide, rising to just under the axis words.
const EAR: (f32, f32) = (30.0, 466.0);
/// The strip's head's width.
const HEAD_W: f32 = 278.0;

// ---- the pills' words --------------------------------------------------------------------

/// A signed number with a true minus: «+0.0», «−3.0».
fn signed(v: f32, places: usize, b: &mut String) {
    let r = (v * 10f32.powi(places as i32)).round() / 10f32.powi(places as i32);
    if r < 0.0 {
        let _ = write!(b, "\u{2212}{:.*}", places, -r);
    } else {
        let _ = write!(b, "+{:.*}", places, r.abs());
    }
}

fn freq_pill(v: f32, b: &mut String) {
    if v >= 9_995.0 {
        let _ = write!(b, "{:.1} kHz", v / 1_000.0);
    } else if v >= 1_000.0 {
        let _ = write!(b, "{:.2} kHz", v / 1_000.0);
    } else {
        let _ = write!(b, "{v:.0} Hz");
    }
}

fn gain_pill(v: f32, b: &mut String) {
    signed(v, 1, b);
    b.push_str(" dB");
}

fn q_pill(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.2}");
}

fn slope_pill(v: f32, b: &mut String) {
    let _ = write!(b, "{:.0} dB", (v / 6.0).round() * 6.0);
}

fn thr_pill(v: f32, b: &mut String) {
    if v.round() < 0.0 {
        let _ = write!(b, "\u{2212}{:.0} dB", -v);
    } else {
        let _ = write!(b, "{:.0} dB", v.abs());
    }
}

fn range_pill(v: f32, b: &mut String) {
    signed(v, 0, b);
    b.push_str(" dB");
}

fn ratio_pill(v: f32, b: &mut String) {
    let _ = write!(b, "{v:.1} :1");
}

fn ms_pill(v: f32, b: &mut String) {
    if v < 10.0 {
        let _ = write!(b, "{v:.1} ms");
    } else if v < 1_000.0 {
        let _ = write!(b, "{v:.0} ms");
    } else {
        let _ = write!(b, "{:.2} s", v / 1_000.0);
    }
}

/// The pill a field's knob prints.
fn pill_of(field: &str) -> controls::Pill<'static> {
    match field {
        "freq" => &freq_pill,
        "gain" | "out" => &gain_pill,
        "q" => &q_pill,
        "slope" => &slope_pill,
        "thr" => &thr_pill,
        "range" => &range_pill,
        "ratio" => &ratio_pill,
        "scale" => &panel::scale_pill,
        _ => &ms_pill,
    }
}

// ---- a knob ------------------------------------------------------------------------------

/// A knob on parameter `key` where `kn` stands, its arc in `col`, named `label`: the kit's
/// cell with every gesture, one undo step per gesture. A band's gain past the display's
/// range widens it; a slope keeps to whole steps of 6 dB. Returns its rect on screen.
#[allow(clippy::too_many_arguments)]
fn knob(
    host: &mut dyn FxHost,
    st: &mut EqEditor,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &AequalisInk,
    kn: &Kn,
    (key, field): (&'static str, &str),
    label: Src<'static>,
    col: Color32,
) -> Rect {
    let (x, y, w, h) = kn.rect();
    let r = m.r(x, y, w, h);
    let spec = host.spec();
    let Some(info) = spec.param(key) else {
        return r;
    };
    let v = spec.get(key);
    let paint = |b: &mut crate::kit::Brush,
                 _rect: Rect,
                 s: &Style,
                 state: KitState,
                 l: &crate::kit::cell::CellLook<'_>| {
        parts::knob_face(b, s, m, p, kn, col, state, l);
    };
    let mut c = bd::at(ui, r);
    let mut cell = controls::Cell::param(info, v)
        .size(controls::Size::M)
        .label(label)
        .format(pill_of(field))
        .face(controls::Face {
            size: r.size() / s.k,
            value: parts::foot,
            paint: &paint,
        });
    if field == "slope" {
        cell = cell.stepped(false);
    }
    let out = cell.show_in(&mut c, s, host, key);
    if let Some(mut v) = out.changed {
        if field == "slope" {
            v = ((v / 6.0).round() * 6.0).clamp(6.0, 96.0);
        }
        host.set(key, v, Some(key));
        if field == "gain" && key != "out" {
            st.range_db = st.range_for(v);
        }
    }
    if out.done {
        host.end_gesture();
    }
    r
}

// ---- the output --------------------------------------------------------------------------

/// The output card at the deck's left: Gain, Scale and Auto, with the gain Auto applies
/// while it is on.
#[allow(clippy::too_many_arguments)]
pub(super) fn output(
    host: &mut dyn FxHost,
    st: &mut EqEditor,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &AequalisInk,
    tel: &[f32; 64],
    hits: &mut Hits,
) {
    let (x0, x1) = OUTPUT;
    let (y0, y1) = DECK;
    let k = m.k;
    with_brush(ui.painter(), |b| {
        parts::panel(b, m, p, m.r(x0, y0, x1 - x0, y1 - y0), 6.0);
        b.rrect(
            m.r(x0 + 12.0, y0 + 13.0, 3.0, 12.0),
            1.2 * k,
            Fill::Solid(p.acc),
        );
        semi(12.5, p.label).put(
            b,
            s,
            m,
            (x0 + 21.0, y0 + 23.0),
            x1 - 80.0 - x0 - 26.0,
            Align2::LEFT_CENTER,
            Src::Key("kit.param.output"),
        );
    });
    let (mut c, w) = (
        bd::at(ui, m.r(x1 - 80.0, y0 + 6.0, 70.0, controls::ROW)),
        70.0 * k / s.k,
    );
    let r = controls::led_param(&mut c, s, host, "auto", Src::Key("fx.eq.auto"), w);
    hits.put("output.auto", r.rect);
    // The knobs 3 under the board's 28: their names clear of AUTO's key by half an em, their
    // values on the deck's one baseline (the heroes' and the dynamics' too).
    let gain = knob(
        host,
        st,
        ui,
        s,
        m,
        p,
        &Kn::small(x0 + 40.0, y0 + 31.0),
        ("out", "out"),
        Src::Key("eq.out_gain"),
        p.acc,
    );
    hits.put("output.out", gain);
    let scale = knob(
        host,
        st,
        ui,
        s,
        m,
        p,
        &Kn::small(x0 + 112.0, y0 + 31.0),
        ("scale", "scale"),
        Src::Key("fx.eq.scale"),
        p.acc,
    );
    hits.put("output.scale", scale);
    if host.spec().get("auto") >= 0.5 {
        let g = tel[cantus_dsp::aequalis::telemetry::AUTO_GAIN];
        let text = st.tab.auto.get((g * 10.0).round() as i32, |t| {
            let mut v = String::new();
            signed(g, 1, &mut v);
            t.push_str(&tf("face.aequalis.auto_now", &[("db", &v)]));
        });
        with_brush(ui.painter(), |b| {
            // Under the values, clear of their rows, inside the card's edge.
            mono(11.0, p.acc_t).put(
                b,
                s,
                m,
                ((x0 + x1) * 0.5, y1 - 4.0),
                x1 - x0 - 12.0,
                Align2::CENTER_CENTER,
                Src::Str(text),
            );
        });
    }
}

// ---- the strip ---------------------------------------------------------------------------

/// The selected band's strip, joined to its dot by the tab; with no band chosen, the
/// strip says how to make one.
#[allow(clippy::too_many_arguments)]
pub(super) fn strip(
    host: &mut dyn FxHost,
    st: &mut EqEditor,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &AequalisInk,
    words: &mut EqWords,
    hits: &mut Hits,
) {
    let (x0, x1) = STRIP;
    let (y0, y1) = DECK;
    let r = m.r(x0, y0, x1 - x0, y1 - y0);
    hits.put("strip", r);
    let spec = host.spec();
    let chosen = st.primary.filter(|b| used(spec, *b));
    let (Some(b), Some(plot)) = (chosen, st.plot) else {
        with_brush(ui.painter(), |bb| {
            parts::panel(bb, m, p, r, 6.0);
            let w = sans(12.5, p.dim);
            for (i, key) in ["eq.empty", "eq.select_hint"].into_iter().enumerate() {
                w.put(
                    bb,
                    s,
                    m,
                    ((x0 + x1) * 0.5, y0 + 60.0 + 22.0 * i as f32),
                    x1 - x0 - 40.0,
                    Align2::CENTER_CENTER,
                    Src::Key(key),
                );
            }
        });
        return;
    };
    let band = bands_of(st, host)[b];
    let col = band_color(b);
    // The tab under the band's frequency, as the display draws it now (it follows a drag);
    // kept inside the strip: under ~61 Hz it stops at the strip's start.
    let geo = Geo::new(plot, st.range_db, st.plot_view);
    let tx = geo.x(band.freq);
    let half = (EAR.0 * 0.5 + 4.0) * m.k;
    let tab_x = tx.clamp(r.left() + half, r.right() - half);
    with_brush(ui.painter(), |bb| {
        let ear = parts::strip(bb, m, p, r, tab_x, EAR);
        hits.put("ear", ear);
        link(bb, s, m, &geo, tx, tab_x, col, b);
        if tx >= plot.left() && tx <= plot.right() {
            hits.put(
                "marker",
                Rect::from_center_size(pos2(tx, plot.bottom() + 6.0 * m.k), vec2(14.0, 9.0) * m.k),
            );
        }
    });
    head(host, st, ui, s, m, p, words, b, &band, col, hits);
    heroes(host, st, ui, s, m, p, b, &band, col, hits);
    dynamics(host, st, ui, s, m, p, b, &band, col, hits);
}

/// The link from the band's dot to its editor: the band's axis marker enlarged in its
/// colour, a solid 2-point line down to the tab (broken round any axis word in its way,
/// slanting when the tab had to stop at the strip's start) and the tab itself — an ear of
/// the strip in the band's colour with the band's number.
#[allow(clippy::too_many_arguments)]
fn link(
    b: &mut crate::kit::Brush,
    s: &Style,
    m: &Map,
    geo: &Geo,
    tx: f32,
    tab_x: f32,
    col: Color32,
    band: usize,
) {
    let k = m.k;
    let plot = geo.rect;
    let pb = plot.bottom();
    let ear_top = m.p(0.0, EAR.1).y;
    let strip_top = m.p(0.0, DECK.0).y;
    let inside = tx >= plot.left() - 0.5 && tx <= plot.right() + 0.5;
    if inside {
        b.polygon(
            &[
                pos2(tx - 7.0 * k, pb + 2.0 * k),
                pos2(tx + 7.0 * k, pb + 2.0 * k),
                pos2(tx, pb + 11.0 * k),
            ],
            col,
        );
    }
    let (ya, yb) = (pb + 11.0 * k, ear_top);
    if (tab_x - tx).abs() < 0.5 {
        // The axis words the line would cross: the frequencies the axis labels.
        let gap = (pb + 8.0 * k, pb + 22.0 * k);
        let crosses = crosses_word(geo, tx, k);
        let runs: [(f32, f32); 2] = if crosses {
            [(ya, gap.0), (gap.1, yb)]
        } else {
            [(ya, yb), (0.0, 0.0)]
        };
        for (a, c) in runs {
            if c > a {
                b.segment(pos2(tx, a), pos2(tx, c), 2.0 * k, col, false);
            }
        }
    } else if inside {
        b.segment(pos2(tx, ya), pos2(tab_x, yb), 2.0 * k, col, false);
    }
    let tab = Rect::from_min_max(
        pos2(tab_x - (EAR.0 * 0.5 - 3.0) * k, ear_top + 3.0 * k),
        pos2(tab_x + (EAR.0 * 0.5 - 3.0) * k, strip_top + 7.0 * k),
    );
    b.rrect(tab, 4.0 * k, Fill::Solid(col));
    let n = super::DIGITS[band];
    let by = EAR.1 + 12.0;
    let bx = (tab_x - m.p(0.0, 0.0).x) / k;
    semi(12.0, parts::ink_on(col)).put(
        b,
        s,
        m,
        (bx, by),
        EAR.0,
        Align2::CENTER_CENTER,
        Src::Str(n),
    );
}

/// Whether a line at screen `x` would cross an axis word: the frequencies the axis labels
/// (as its ruler picks them: the decades, the fives, the twos on a narrow view), each word
/// about 7 points a figure.
fn crosses_word(geo: &Geo, x: f32, k: f32) -> bool {
    let span = (geo.hi / geo.lo).log2();
    for decade in [1.0f32, 10.0, 100.0, 1_000.0, 10_000.0] {
        for step in [1u32, 2, 5] {
            let hz = decade * step as f32;
            if hz < geo.lo || hz > geo.hi {
                continue;
            }
            if step == 2 && span >= 6.0 {
                continue;
            }
            let figures = if hz >= 1_000.0 {
                (hz / 1_000.0).log10().floor() as usize + 2
            } else {
                hz.log10().floor() as usize + 1
            };
            let half = (figures as f32 * 7.0 * 0.5 + 3.0) * k;
            if (geo.x(hz) - x).abs() < half {
                return true;
            }
        }
    }
    false
}

// ---- the head ----------------------------------------------------------------------------

/// The strip's head: power, «Band 5 +1», •••; the shape with ‹ ›; the placement; Solo,
/// Dynamic and Gain–Q (Dynamic for the shapes with gain, Gain–Q for a bell).
#[allow(clippy::too_many_arguments)]
fn head(
    host: &mut dyn FxHost,
    st: &mut EqEditor,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &AequalisInk,
    words: &mut EqWords,
    b: usize,
    band: &BandSettings,
    col: Color32,
    hits: &mut Hits,
) {
    let (x0, y0) = (STRIP.0, DECK.0);
    let k = m.k;
    let hw = HEAD_W;
    let on = host.spec().get(bkey(b, "on")) >= 0.5;
    // Power: the band's on/off, a parameter (its menu and learn).
    // 14 down: its middle level with the title's, 7 under the band's tab when the tab stops
    // at the strip's start.
    let pr = m.r(x0 + 12.0, y0 + 14.0, 22.0, 12.0);
    hits.put("power", pr);
    let resp = ui.interact(
        pr.expand(3.0 * k),
        ui.id().with("eq-tab-power"),
        Sense::click(),
    );
    let name = tr("fx.frame.section_on");
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, name));
    let learnt = controls::stepped_offer(ui, s, host, bkey(b, "on"), name, &resp);
    if resp.clicked() && !learnt {
        set_band(host, b, &[("on", if on { 0.0 } else { 1.0 })], None);
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), tr("fx.eq.on"), name, Caps::NONE);
    }
    // The title, and ••• for the band's menu (split, remove…).
    let others = st.selection.len().saturating_sub(1);
    let title = words.title.get((b, others), |w| {
        if others == 0 {
            w.push_str(&tf("eq.band_n", &[("n", &(b + 1))]));
        } else {
            w.push_str(&tf("eq.band_more", &[("n", &(b + 1)), ("more", &others)]));
        }
    });
    let dots = m.r(x0 + hw - 10.0, y0 + 10.0, 24.0, 18.0);
    hits.put("menu", dots);
    let dresp = ui.interact(dots, ui.id().with("eq-tab-dots"), Sense::click());
    if dresp.clicked() {
        st.menu = Some(Menu::new(MenuKind::Band(b), dots.left_bottom()));
    }
    if dresp.hovered() {
        hint::set_text(ui.ctx(), tr("face.aequalis.menu"), title, Caps::NONE);
    }
    // The shape: ‹ › step it, the well opens its list.
    let shape = band.shape.index().min(8);
    let well = m.r(x0 + 26.0, y0 + 35.0, hw - 28.0, 24.0);
    let prev = m.r(x0 + 6.0, y0 + 37.0, 18.0, 20.0);
    let next = m.r(x0 + hw + 1.0, y0 + 37.0, 18.0, 20.0);
    hits.put("shape", well);
    hits.put("shape.prev", prev);
    hits.put("shape.next", next);
    let sname = tr("fx.eq.shape");
    let wresp = ui.interact(well, ui.id().with("eq-tab-shape"), Sense::click());
    let presp = ui.interact(prev, ui.id().with("eq-tab-prev"), Sense::click());
    let nresp = ui.interact(next, ui.id().with("eq-tab-next"), Sense::click());
    wresp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::ComboBox, true, sname));
    let learnt = controls::stepped_offer(ui, s, host, bkey(b, "shape"), sname, &wresp);
    if !learnt {
        let n = SHAPE_KEYS.len();
        let to = if presp.clicked() {
            Some((shape + n - 1) % n)
        } else if nresp.clicked() {
            Some((shape + 1) % n)
        } else {
            None
        };
        if let Some(to) = to {
            set_band(host, b, &[("shape", to as f32)], None);
        }
        if wresp.clicked() {
            st.menu = Some(Menu::new(MenuKind::Shape(b), well.left_bottom()));
        }
    }
    if wresp.hovered() || presp.hovered() || nresp.hovered() {
        hint::set_text(ui.ctx(), sname, tr(SHAPE_KEYS[shape]), Caps::NONE);
    }
    with_brush(ui.painter(), |bb| {
        parts::power(bb, m, p, pr, on, col);
        semi(13.0, p.ink).put(
            bb,
            s,
            m,
            (x0 + 42.0, y0 + 23.0),
            hw - 60.0,
            Align2::LEFT_CENTER,
            Src::Str(title),
        );
        let dot_ink = if dresp.hovered() { p.ink } else { p.label };
        parts::dots(bb, k, m.p(x0 + hw - 4.0, y0 + 19.0), dot_ink);
        let cy = m.p(0.0, y0 + 47.0).y;
        let chev = if presp.hovered() || nresp.hovered() {
            p.ink
        } else {
            p.dim
        };
        parts::chevrons(
            bb,
            k,
            m.p(x0 + 12.0, 0.0).x,
            m.p(x0 + 12.0 + hw, 0.0).x,
            cy,
            chev,
        );
        bb.rrect(well, 4.0 * k, Fill::Solid(p.well));
        bb.rrect_stroke(
            well,
            4.0 * k,
            k,
            if wresp.hovered() { p.acc } else { p.well_edge },
        );
        sans(12.5, p.ink).put(
            bb,
            s,
            m,
            (x0 + 36.0, y0 + 47.0 + 12.5 * 0.36),
            hw - 60.0,
            Align2::LEFT_CENTER,
            Src::Key(SHAPE_KEYS[shape]),
        );
        let (cx, ty) = (well.right() - 13.0 * k, well.center().y);
        bb.polyline(
            &[
                pos2(cx - 4.5 * k, ty - 2.0 * k),
                pos2(cx, ty + 2.5 * k),
                pos2(cx + 4.5 * k, ty - 2.0 * k),
            ],
            1.5 * k,
            p.dim,
        );
    });
    // The placement, St · L · R · M · S.
    let place = band.placement.index().min(4);
    let labels = PLACE_KEYS.map(Src::Key);
    let pr = m.r(x0 + 12.0, y0 + 69.0, hw, controls::ROW);
    hits.put("place", pr);
    let mut c = bd::at(ui, pr);
    if let Some(i) = controls::segmented_key(
        &mut c,
        s,
        host,
        bkey(b, "place"),
        place,
        &labels,
        tr("fx.eq.place"),
        hw * k / s.k,
    ) {
        set_band(host, b, &[("place", i as f32)], None);
    }
    switches(host, ui, s, m, p, b, band, hits);
}

/// Solo, Dynamic and Gain–Q under the placement, spread across the head: each as wide as
/// its word in capitals and its switch. Dynamic is for the shapes with gain, Gain–Q for a
/// bell; out of reach otherwise.
#[allow(clippy::too_many_arguments)]
fn switches(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &AequalisInk,
    b: usize,
    band: &BandSettings,
    hits: &mut Hits,
) {
    let (x0, y0) = (STRIP.0, DECK.0);
    let ctx = ui.ctx().clone();
    let caps = sans(11.5, p.label).caps(11.5 * 0.04);
    // Each key its word and 42 points (its switch and margins); where the three would not
    // leave 8 points between them (Spanish «Ganancia–Q»), Gain–Q says its short form, «G–Q».
    let width =
        |keys: [&'static str; 3]| keys.map(|key| 42.0 + text_w(&ctx, s, m, &caps, Src::Key(key)));
    let mut keys = ["eq.solo_led", "fx.eq.dyn", "fx.eq.gq"];
    let mut ws = width(keys);
    if HEAD_W - ws.iter().sum::<f32>() < 16.0 {
        keys[2] = "fx.eq.gq.short";
        ws = width(keys);
    }
    let gap = ((HEAD_W - ws.iter().sum::<f32>()) / 2.0).max(4.0);
    let soloed = host.spec().get("solo").round() as usize == b + 1;
    let gq = host.spec().get(bkey(b, "gq")) >= 0.5;
    let mut x = x0 + 12.0;
    for (i, key) in keys.into_iter().enumerate() {
        let r = m.r(x, y0 + 102.0, ws[i], controls::ROW);
        x += ws[i] + gap;
        let mut c = bd::at(ui, r);
        let w = ws[i] * m.k / s.k;
        match i {
            0 => {
                hits.put("solo", r);
                let resp = controls::led(&mut c, s, soloed, Src::Key(key), tr("eq.solo_tip"), w);
                // The solo is a parameter (which band, or none): this band's own value.
                let learnt = controls::stepped_offer_one(
                    &mut c,
                    s,
                    host,
                    "solo",
                    tr("eq.solo_tip"),
                    &resp,
                    0.0,
                    (b + 1) as f32,
                );
                if resp.clicked() && !learnt {
                    set_solo(host, (!soloed).then_some(b));
                }
            }
            1 => {
                hits.put("dynamic", r);
                let name = tr("eq.dyn_tip");
                let on = band.dynamic;
                let resp = if band.shape.has_gain() {
                    controls::led(&mut c, s, on, Src::Key(key), name, w)
                } else {
                    c.add_enabled_ui(false, |ui| {
                        controls::led(ui, s, false, Src::Key(key), name, w)
                    })
                    .inner
                };
                let learnt = band.shape.has_gain()
                    && controls::stepped_offer(&mut c, s, host, bkey(b, "dyn"), name, &resp);
                if resp.clicked() && !learnt {
                    set_band(host, b, &[("dyn", if on { 0.0 } else { 1.0 })], None);
                }
            }
            _ => {
                hits.put("gq", r);
                let name = tr("eq.gq_tip");
                let bell = band.shape == EqShape::Bell;
                let resp = if bell {
                    controls::led(&mut c, s, gq, Src::Key(key), name, w)
                } else {
                    c.add_enabled_ui(false, |ui| {
                        controls::led(ui, s, false, Src::Key(key), name, w)
                    })
                    .inner
                };
                let learnt =
                    bell && controls::stepped_offer(&mut c, s, host, bkey(b, "gq"), name, &resp);
                if resp.clicked() && !learnt {
                    set_band(host, b, &[("gq", if gq { 0.0 } else { 1.0 })], None);
                }
            }
        }
    }
}

// ---- the heroes, the dynamics ------------------------------------------------------------

/// Freq, Gain and Q at full size in the band's colour (Freq, Q and Slope for a cut; Freq
/// and Q for a shape with no gain).
#[allow(clippy::too_many_arguments)]
fn heroes(
    host: &mut dyn FxHost,
    st: &mut EqEditor,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &AequalisInk,
    b: usize,
    band: &BandSettings,
    col: Color32,
    hits: &mut Hits,
) {
    let fields: &[(&str, &'static str)] = if band.shape.has_slope() {
        &[
            ("freq", "hero.freq"),
            ("q", "hero.q"),
            ("slope", "hero.slope"),
        ]
    } else if band.shape.has_gain() {
        &[
            ("freq", "hero.freq"),
            ("gain", "hero.gain"),
            ("q", "hero.q"),
        ]
    } else {
        &[("freq", "hero.freq"), ("q", "hero.q")]
    };
    let hx = STRIP.0 + 12.0 + HEAD_W + 50.0;
    for (i, &(field, name)) in fields.iter().enumerate() {
        let info = binfo(b, field);
        // 11 under the board's 2: the names on the band's title line, 13 under the strip's
        // edge, and the values on the deck's one baseline with the dynamics' and Output's.
        let kn = Kn::hero(hx + 82.0 * i as f32, DECK.0 + 13.0);
        let r = knob(
            host,
            st,
            ui,
            s,
            m,
            p,
            &kn,
            (info.key, field),
            Src::Key(info.label_key),
            col,
        );
        hits.put(name, r);
    }
}

/// The band's dynamics in the same strip: ‹ Above threshold ›, its five knobs, the
/// detector's Key, the last seconds with the threshold you drag, and how far it moves
/// now. A shape with no gain has none: the strip says so.
#[allow(clippy::too_many_arguments)]
fn dynamics(
    host: &mut dyn FxHost,
    st: &mut EqEditor,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &AequalisInk,
    b: usize,
    band: &BandSettings,
    col: Color32,
    hits: &mut Hits,
) {
    let (y0, y1) = DECK;
    let x1 = STRIP.1;
    let k = m.k;
    let dx = STRIP.0 + 12.0 + HEAD_W + 50.0 + 2.0 * 82.0 + 50.0;
    let ctx = ui.ctx().clone();
    let heading = semi(12.5, p.label);
    let tw = text_w(&ctx, s, m, &heading, Src::Key("eq.dynamics"));
    let dir_key = if band.below {
        "eq.dir.below_long"
    } else {
        "eq.dir.above_long"
    };
    let word = sans(12.0, p.ink);
    let cx0 = dx + 9.0 + tw + 14.0;
    let cw = text_w(&ctx, s, m, &word, Src::Key(dir_key)) + 40.0;
    with_brush(ui.painter(), |bb| {
        bb.vline(
            m.p(dx - 12.0, 0.0).x,
            m.p(0.0, y0 + 12.0).y,
            m.p(0.0, y1 - 12.0).y,
            0.8 * k,
            with_alpha(p.dim, 0.4),
        );
        bb.rrect(m.r(dx, y0 + 13.0, 3.0, 12.0), 1.2 * k, Fill::Solid(col));
        heading.put(
            bb,
            s,
            m,
            (dx + 9.0, y0 + 23.0),
            tw + 4.0,
            Align2::LEFT_CENTER,
            Src::Key("eq.dynamics"),
        );
    });
    if !band.shape.has_gain() {
        with_brush(ui.painter(), |bb| {
            sans(12.5, p.dim).put(
                bb,
                s,
                m,
                ((dx + x1 - 12.0) * 0.5, y0 + 72.0),
                x1 - 12.0 - dx - 20.0,
                Align2::CENTER_CENTER,
                Src::Key("face.aequalis.no_dyn"),
            );
        });
        return;
    }
    // Which way it moves: above or below the threshold, a parameter (its menu and learn).
    let dr = m.r(cx0 - 4.0, y0 + 8.0, cw + 8.0, 20.0);
    hits.put("dir", dr);
    let resp = ui.interact(dr, ui.id().with("eq-tab-dir"), Sense::click());
    let name = tr("eq.dir_tip");
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, tr(dir_key)));
    let learnt = controls::stepped_offer(ui, s, host, bkey(b, "dir"), name, &resp);
    if resp.clicked() && !learnt {
        set_band(
            host,
            b,
            &[("dir", if band.below { 0.0 } else { 1.0 })],
            None,
        );
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), tr("fx.eq.dir"), name, Caps::NONE);
    }
    with_brush(ui.painter(), |bb| {
        let ink = if resp.hovered() { p.ink } else { p.dim };
        parts::chevrons(
            bb,
            k,
            m.p(cx0, 0.0).x,
            m.p(cx0 + cw, 0.0).x,
            m.p(0.0, y0 + 18.0).y,
            ink,
        );
        word.put(
            bb,
            s,
            m,
            (cx0 + cw * 0.5, y0 + 23.0),
            cw - 20.0,
            Align2::CENTER_CENTER,
            Src::Key(dir_key),
        );
    });
    // The five knobs.
    let kx = dx + 24.0;
    let fields: [(&str, &'static str); 5] = [
        ("thr", "dyn.thr"),
        ("range", "dyn.range"),
        ("ratio", "dyn.ratio"),
        ("att", "dyn.att"),
        ("rel", "dyn.rel"),
    ];
    for (i, (field, name)) in fields.into_iter().enumerate() {
        let info = binfo(b, field);
        // 3 under the board's 28: their values on the deck's one baseline.
        let kn = Kn::small(kx + 60.0 * i as f32, y0 + 31.0);
        let r = knob(
            host,
            st,
            ui,
            s,
            m,
            p,
            &kn,
            (info.key, field),
            Src::Key(info.label_key),
            p.acc,
        );
        hits.put(name, r);
    }
    // The detector's Key, the last seconds, how far it moves now.
    let hx = kx + 4.0 * 60.0 + 36.0;
    let hw = x1 - 12.0 - hx;
    let kr = m.r(hx, y0 + 8.0, hw, controls::ROW);
    hits.put("key", kr);
    let mut c = bd::at(ui, kr);
    let resp = controls::led(
        &mut c,
        s,
        band.external,
        Src::Key("eq.src.key.short"),
        tr("eq.src_tip"),
        hw * k / s.k,
    );
    let learnt = controls::stepped_offer(&mut c, s, host, bkey(b, "key"), tr("eq.src_tip"), &resp);
    if resp.clicked() && !learnt {
        set_band(
            host,
            b,
            &[("key", if band.external { 0.0 } else { 1.0 })],
            None,
        );
    }
    let hr = m.r(hx, y0 + 36.0, hw, 66.0);
    hits.put("history", hr);
    history(host, st, ui, s, m, p, hr, b, band, col);
    let now = st.history.back().map_or(0.0, |h| h.0[b]);
    let text = st.tab.now.get((now * 10.0).round() as i32, |t| {
        let mut v = String::new();
        signed(now, 1, &mut v);
        t.push_str(&tf("face.aequalis.now", &[("db", &v)]));
    });
    let nr = with_brush(ui.painter(), |bb| {
        mono(11.5, p.now).put(
            bb,
            s,
            m,
            (hx + hw * 0.5, y1 - 13.0),
            hw + 8.0,
            Align2::CENTER_CENTER,
            Src::Str(text),
        )
    });
    hits.put("now", nr);
}

/// The band's last seconds (today's mini display, at the strip's end): its detector's
/// level (a fill), the gain it moved by (a line in its colour) and its threshold (dashed,
/// dragged — the knob beside it names its value).
#[allow(clippy::too_many_arguments)]
fn history(
    host: &mut dyn FxHost,
    st: &mut EqEditor,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &AequalisInk,
    rect: Rect,
    b: usize,
    band: &BandSettings,
    col: Color32,
) {
    const LO: f32 = -72.0;
    let k = m.k;
    let resp = ui.interact(
        rect,
        ui.id().with("eq-tab-history"),
        Sense::click_and_drag(),
    );
    let plot = rect.shrink2(vec2(3.0 * k, 4.0 * k));
    let y = |d: f32| plot.bottom() - ((d - LO) / -LO).clamp(0.0, 1.0) * plot.height();
    let d_of = |py: f32| LO + (plot.bottom() - py) / plot.height() * -LO;
    let range = band.range_db.abs().max(1.0);
    let gy = |g: f32| plot.center().y - (g / range).clamp(-1.0, 1.0) * plot.height() * 0.45;
    let ty = y(band.threshold_db);
    let near = resp
        .hover_pos()
        .is_some_and(|pt| (pt.y - ty).abs() < 6.0 * k);
    let hot = near || st.hist_drag;
    let n = st.history.len().min(HISTORY);
    let dx = plot.width() / HISTORY as f32;
    let x0 = plot.right() - dx * n as f32;
    let mut fill = [Pos2::ZERO; HISTORY];
    let mut moved = [Pos2::ZERO; HISTORY];
    for (i, (d, l)) in st.history.iter().enumerate().take(n) {
        let x = x0 + dx * i as f32;
        fill[i] = pos2(x, y(l[b]));
        moved[i] = pos2(x, gy(d[b]));
    }
    let no_key = band.external && !panel::key_chosen(st);
    with_brush(&ui.painter_at(rect), |bb| {
        bb.rrect(rect, 4.0 * k, Fill::Solid(p.glass));
        let px = bb.px();
        bb.hline(plot.left(), plot.right(), bb.snap_mid(gy(0.0)), px, p.grid);
        if n > 1 {
            bb.area(&fill[..n], plot.bottom(), with_alpha(p.acc, 0.22));
            bb.polyline(&fill[..n], k, p.acc);
            bb.polyline(&moved[..n], 2.0 * k, col);
        }
        super::display::dashed(
            bb,
            &[pos2(plot.left(), ty), pos2(plot.right(), ty)],
            if hot { 2.0 } else { 1.2 } * k,
            p.acc_t,
            4.0 * k,
            3.0 * k,
        );
        if no_key {
            // The key strip it listens to is missing (Classic's longer warning in short).
            sans(11.0, p.now).put_in(
                bb,
                s,
                m.tk,
                Rect::from_min_max(
                    pos2(plot.left() + 2.0 * k, plot.bottom() - 14.0 * k),
                    plot.right_bottom(),
                ),
                egui::Align::Min,
                Src::Key("face.aequalis.no_key"),
            );
        }
        bb.rrect_stroke(rect, 4.0 * k, k, p.edge);
    });
    if hot {
        ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
    }
    if resp.drag_started() {
        let at = ui.input(|i| i.pointer.press_origin());
        st.hist_drag = at.is_some_and(|pt| (pt.y - ty).abs() < 8.0 * k);
    }
    if resp.dragged() && st.hist_drag {
        if let Some(pt) = resp.interact_pointer_pos() {
            let key = bkey(b, "thr");
            host.set(key, d_of(pt.y).clamp(-80.0, 0.0), Some(key));
        }
    }
    if resp.drag_stopped() && std::mem::take(&mut st.hist_drag) {
        host.end_gesture();
    }
    if resp.hovered() {
        hint::set_text(ui.ctx(), tr("eq.history"), tr("eq.history_tip"), Caps::NONE);
    }
}
