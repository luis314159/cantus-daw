//! Paper and needle's displays (`paper.rs`): the chart recorder — the history running into
//! the transfer curve on one strip of chart paper, the IN / GR / OUT bars on its scale, its
//! head row of keys — and, on the FET face, the backlit amber VU with its ten seconds in
//! words and the response to a burst on its own paper. Every line is the unit's: the meter's
//! columns, the curve from the settings (as the feedback detector really settles), the
//! telemetry's loudness and statistics, the burst run through the real DSP.

use super::paper::{
    caps, key_ui, menu_ui, mono, mono_reading, mono_semi, paper, paper_plate, sans, text_w,
    toggle_ui, KeyLook, Role2, Signed,
};
use super::*;
use crate::kit::board as part;
use crate::kit::color::{mix, with_alpha};
use crate::kit::skin::boards::ComprimoInk;
use crate::kit::skin::Weight;
use crate::kit::{Brush, Fill};
use crate::views::fx::board::Map;
use cantus_dsp::comprimo::{effective_gain_reduction_db, gain_reduction_db, step_response};
use egui::Color32;

/// The chart's strip: the history, the ruler between, the transfer's square (board).
pub const HX0: f32 = 40.0;
pub const HX1: f32 = 856.0;
pub const TX0: f32 = 888.0;
pub const SIDE: f32 = 180.0;
pub const PY0: f32 = 84.0;
pub const PH: f32 = 180.0;
/// The bars' centres.
const BARS_X: f32 = 1112.0;
/// The help for each speed.
const SPEED_TIPS: [&str; 3] = [
    "comp.speed.fast_tip",
    "comp.speed.slow_tip",
    "comp.speed.whole_tip",
];
/// The help for each thing to hear, in [`LISTEN_ORDER`].
const LISTEN_TIPS: [&str; 5] = [
    "comp.listen.0_tip",
    "comp.listen.3_tip",
    "comp.listen.1_tip",
    "comp.listen.2_tip",
    "comp.compare_tip",
];
/// Points along the transfer's curves.
const CURVE: usize = 121;

/// The chart recorder: its head row, the paper, the bars.
#[allow(clippy::too_many_arguments)]
pub(super) fn recorder(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    cs: &CompSettings,
    tel: &Tele,
) {
    head(host, st, ui, s, m, p, cs);
    chart(host, st, ui, s, m, p, cs);
    bars(st, ui, s, m, p, tel);
}

/// The head row: how the history moves (Fast, Slow, the whole take), bars behind it,
/// freeze, its scale — and what you hear.
#[allow(clippy::too_many_arguments)]
fn head(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    cs: &CompSettings,
) {
    let id = ui.id().with("comp-paper-head");
    let kw = (190.0 - 6.0) / 3.0;
    let mut speed = None;
    for (i, tip) in SPEED_TIPS.iter().enumerate() {
        let look = KeyLook {
            word: Src::Key(Speed::KEYS[i]),
            on: st.speed.index() == i,
            size: 11.0,
            lamp: false,
            edited: false,
            short: if i == 2 { "comp.speed.whole.short" } else { "" },
        };
        let (r, click) = key_ui(
            ui,
            s,
            m,
            p,
            host,
            (138.0 + i as f32 * (kw + 3.0), 56.0, kw, 22.0),
            &look,
            Role2::Own,
            id.with(("speed", i)),
            (frame::tr("comp.history"), frame::tr(tip)),
        );
        st.paper.hits.speed[i] = r;
        if click {
            speed = Some(Speed::ALL[i]);
        }
    }
    if let Some(sp) = speed {
        st.set_speed(sp);
    }
    let (r, click) = toggle_ui(
        ui,
        s,
        m,
        p,
        host,
        (334.0, 56.0, 98.0, 22.0),
        (Src::Key("comp.grid"), "", st.grid),
        Role2::Own,
        id.with("bars"),
        (frame::tr("comp.grid"), frame::tr("comp.grid_tip")),
    );
    st.paper.hits.bars = r;
    if click {
        st.grid = !st.grid;
    }
    let (r, click) = toggle_ui(
        ui,
        s,
        m,
        p,
        host,
        (438.0, 56.0, 96.0, 22.0),
        (Src::Key("comp.freeze"), "", st.frozen),
        Role2::Own,
        id.with("freeze"),
        (frame::tr("comp.freeze"), frame::tr("comp.freeze_tip")),
    );
    st.paper.hits.freeze = r;
    if click {
        st.frozen = !st.frozen;
    }
    with_brush(ui.painter(), |b| {
        caps(11.0, p.dim, 0.08, Weight::SemiBold).put(
            b,
            s,
            m,
            (588.0, 71.0),
            70.0,
            Align2::RIGHT_CENTER,
            Src::Key("comp.scale"),
        );
        caps(11.5, p.label, 0.1, Weight::SemiBold).put(
            b,
            s,
            m,
            (680.0, 71.0),
            40.0,
            Align2::LEFT_CENTER,
            Src::Key("comp.listen"),
        );
    });
    let idx = RANGES
        .iter()
        .position(|r| (*r - st.range_db).abs() < 0.5)
        .unwrap_or(2);
    let sid = id.with("scale");
    let (r, _, at) = menu_ui(
        ui,
        s,
        m,
        p,
        (594.0, 55.0, 72.0, 24.0),
        (Src::Str(RANGE_TEXT[idx]), 12.0),
        sid,
        (frame::tr("comp.scale"), ""),
    );
    st.paper.hits.scale = r;
    if let Some(at) = at {
        let items: [Item<'_>; 5] =
            std::array::from_fn(|i| frame::radio(Src::Str(RANGE_TEXT[i]), i == idx));
        if let Some(i) = controls::list(ui, s, sid, at, 96.0, &items) {
            st.range_db = RANGES[i];
        }
    }
    let kw = (364.0 - 12.0) / 5.0;
    let now = cs.listen.index();
    let mut hear = None;
    for (i, (v, key)) in LISTEN_ORDER.iter().enumerate() {
        let look = KeyLook {
            word: Src::Key(key),
            on: *v == now,
            size: 11.0,
            lamp: false,
            edited: false,
            short: "",
        };
        let (r, click) = key_ui(
            ui,
            s,
            m,
            p,
            host,
            (720.0 + i as f32 * (kw + 3.0), 56.0, kw, 22.0),
            &look,
            Role2::Param("listen"),
            id.with(("hear", i)),
            (frame::tr(key), frame::tr(LISTEN_TIPS[i])),
        );
        st.paper.hits.hear[i] = r;
        if click && *v != now {
            hear = Some(*v);
        }
    }
    if let Some(v) = hear {
        host.set("listen", v as f32, None);
    }
}

/// The grid's step and its heavy lines for a scale, dB.
fn steps(range: f32) -> (f32, f32) {
    if range > 48.0 {
        (12.0, 24.0)
    } else {
        (6.0, 12.0)
    }
}

/// The strip of chart paper: the history (time across, dB down from 0), the ruler, the
/// transfer (in across, out up) on the same dB scale; the threshold one dashed line across
/// both. Drag the threshold on either, the curve's slope, its knee rings, its range floor;
/// click the history to freeze it, the wheel to scroll back, hover to read any moment.
#[allow(clippy::too_many_arguments)]
fn chart(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    cs: &CompSettings,
) {
    let k = m.k;
    let hist = m.r(HX0, PY0, HX1 - HX0, PH);
    let tr = m.r(TX0, PY0, SIDE, PH);
    let whole = Rect::from_min_max(hist.min, tr.max);
    let range = st.range_db;
    st.geometry.history = Some(hist);
    st.geometry.transfer = Some(tr);
    st.geometry.range_db = range;
    st.paper.hits.history = hist;
    st.paper.hits.transfer = tr;
    let resp_h = ui.interact(hist, ui.id().with("comp-history"), Sense::click_and_drag());
    let resp_t = ui.interact(tr, ui.id().with("comp-transfer"), Sense::click_and_drag());
    let y = |d: f32| hist.top() + (-d / range).clamp(0.0, 1.0) * hist.height();
    let d_of = |py: f32| -(py - hist.top()) / hist.height() * range;
    let tx = |d: f32| tr.left() + ((d + range) / range).clamp(0.0, 1.0) * tr.width();
    let (a, b_end) = st.visible();
    let cols = b_end - a;
    let slots = if st.speed == Speed::Whole {
        cols.max(2)
    } else {
        VISIBLE
    };
    let dx = hist.width() / slots as f32;
    let x_of = |i: usize| hist.right() - dx * (cols - i) as f32;
    let ty = y(cs.threshold_db);
    let hover = resp_h.hover_pos();
    let near = hover.is_some_and(|pt| (pt.y - ty).abs() < 6.0 * k);
    // The columns as points, folded to about one a pixel: input, output, reduction.
    let ppp = ui.ctx().pixels_per_point();
    let max_pts = ((hist.width() * ppp) as usize).max(2);
    let stride = cols.div_ceil(max_pts).max(1);
    let n = cols.div_ceil(stride);
    st.pts.clear();
    st.pts.resize(3 * n, Pos2::ZERO);
    for j in 0..n {
        let (i0, i1) = (j * stride, ((j + 1) * stride).min(cols));
        let mut c = st.history[a + i0];
        for i in i0 + 1..i1 {
            c = c.fold(st.history[a + i]);
        }
        let x = x_of(i1 - 1);
        st.pts[j] = pos2(x, y(c.inp));
        st.pts[n + j] = pos2(x, y(c.out));
        st.pts[2 * n + j] = pos2(x, y(-c.gr));
    }
    let (bar_len, beat_len) = st.beats;
    let map = st.map.clone();
    let bar_beat = move |t: i64| -> (i64, i64) {
        match &map {
            Some(mm) => {
                let (bar, beat, _) = mm.bbt(cantus_core::Ticks(t));
                (bar - 1, beat - 1)
            }
            None => (t.div_euclid(bar_len), t.rem_euclid(bar_len) / beat_len),
        }
    };
    let lang = crate::i18n::locale();
    let state_text: Option<&str> = if st.frozen {
        Some(frame::tr("comp.frozen"))
    } else if st.scroll > 0 {
        let n = st.scroll;
        Some(cached(&mut st.words.scrolled, (n, lang), || {
            tf("comp.scrolled", &[("n", &n)])
        }))
    } else if st.speed == Speed::Whole {
        let n = st.whole_frames;
        Some(cached(&mut st.words.whole, (n, lang), || {
            tf("comp.whole_state", &[("n", &n)])
        }))
    } else {
        None
    };
    // The curve: as set, and as the feedback detector really settles; the ratio it gives.
    let mixv = cs.mix;
    let out_of = |d: f32| d - mixv * effective_gain_reduction_db(d, cs);
    let fb = cs.detector().feedback;
    let effective = (fb > 0.0 && cs.ratio > 1.0).then(|| {
        cached(&mut st.words.effective, (host.revision(), lang), || {
            let over = 12.0;
            let g = effective_gain_reduction_db(cs.threshold_db + over, cs);
            let eff = if over - g > 0.01 {
                over / (over - g)
            } else {
                RATIO_INF
            };
            tf("comp.effective", &[("ratio", &ratio_text(eff))])
        })
    });
    let curve = cached(
        &mut st.paper.curve,
        (cs.ratio.to_bits(), cs.knee_db.to_bits(), lang),
        || {
            let knee = format!("{:.1}", cs.knee_db);
            tf(
                "face.comprimo.curve",
                &[("ratio", &ratio_text(cs.ratio)), ("knee", &knee)],
            )
        },
    );
    let history = &st.history;
    let pts = &st.pts;
    let grid = st.grid;
    let dragging = st.drag.is_some();
    let held_range = st.drag == Some(Grab::Range);
    let (ni, no) = st.now;
    let buf = &mut st.paper.buf;
    with_brush(&ui.painter_at(whole.expand(2.0 * k)), |b| {
        paper(b, m, p, whole);
        let (step, heavy) = steps(range);
        // The printed grid: dB across both, the transfer's input lines.
        let mut g = 0.0;
        while g <= range + 0.01 {
            let (col, w) = if (g % heavy).abs() < 0.01 {
                (p.grid_hi, 0.9)
            } else {
                (p.grid, 0.6)
            };
            let yy = b.snap_mid(y(-g));
            b.hline(hist.left() + k, hist.right(), yy, w * k, col);
            b.hline(tr.left(), tr.right() - k, yy, w * k, col);
            let xx = b.snap_mid(tx(-range + g));
            b.vline(xx, tr.top() + k, tr.bottom() - k, w * k, col);
            g += step;
        }
        // Bars and beats from the transport; the paper's own eight divisions without.
        let mut bars_drawn = false;
        if grid {
            for i in 1..cols {
                let (Some(p0), Some(p1)) = (history[a + i - 1].tick, history[a + i].tick) else {
                    continue;
                };
                let x = b.snap_mid(x_of(i));
                let (q0, q1) = (bar_beat(p0), bar_beat(p1));
                if q1.0 != q0.0 {
                    b.vline(x, hist.top() + k, hist.bottom() - k, 0.9 * k, p.grid_hi);
                    bars_drawn = true;
                } else if q1 != q0 {
                    b.vline(x, hist.top() + k, hist.bottom() - k, 0.6 * k, p.grid);
                }
            }
        }
        if !bars_drawn {
            for i in 1..8 {
                let x = b.snap_mid(hist.left() + hist.width() * i as f32 / 8.0);
                let (col, w) = if i % 2 == 0 {
                    (p.grid_hi, 0.9)
                } else {
                    (p.grid, 0.6)
                };
                b.vline(x, hist.top() + k, hist.bottom() - k, w * k, col);
            }
        }
        // The ruler between them: the shared dB scale.
        let ruler = Rect::from_min_max(
            pos2(hist.right(), whole.top()),
            pos2(tr.left(), whole.bottom()),
        );
        b.rect(ruler, Fill::Solid(mix(p.paper, p.fibre, 0.16)));
        b.vline(
            b.snap_mid(ruler.left()),
            ruler.top(),
            ruler.bottom(),
            k,
            p.grid_hi,
        );
        b.vline(
            b.snap_mid(ruler.right()),
            ruler.top(),
            ruler.bottom(),
            k,
            p.grid_hi,
        );
        let label_step = if range > 48.0 { 24.0 } else { 12.0 };
        let mut g = 0.0;
        while g <= range + 0.01 {
            let yy = (y(-g) + 4.0 * k).clamp(ruler.top() + 13.0 * k, ruler.bottom());
            buf.clear();
            let _ = write!(buf, "{}", Signed(-g, 0));
            mono(11.0, p.paper_dim).put_in(
                b,
                s,
                m.tk,
                Rect::from_min_max(
                    pos2(ruler.left(), yy - 13.0 * k),
                    pos2(ruler.right(), yy + 3.0 * k),
                ),
                egui::Align::Center,
                Src::Str(buf),
            );
            g += label_step;
        }
        // The threshold: one dashed line across the history and to the curve's knee.
        let tix = tx(cs.threshold_db);
        let thick = if near || dragging { 2.0 } else { 1.3 } * k;
        b.dashed(
            &[pos2(hist.left() + 2.0 * k, ty), pos2(hist.right(), ty)],
            thick,
            p.thr,
            6.0 * k,
            4.0 * k,
        );
        b.dashed(
            &[pos2(tr.left(), ty), pos2(tix, ty)],
            1.3 * k,
            p.thr,
            6.0 * k,
            4.0 * k,
        );
        b.segment(
            pos2(tix, tr.bottom() - 7.0 * k),
            pos2(tix, tr.bottom() - k),
            2.2 * k,
            p.thr,
            false,
        );
        // The history: the reduction hanging from the top, the input thin, the output bold.
        if n > 1 {
            let (inp, rest) = pts.split_at(n);
            let (out, gr) = rest.split_at(n);
            b.area(gr, hist.top(), with_alpha(p.grc, 0.22));
            b.polyline(gr, 1.5 * k, p.grc);
            b.polyline(inp, 0.9 * k, with_alpha(p.trace_in, 0.9));
            b.polyline(out, 1.8 * k, p.trace);
        }
        // The transfer: 1:1, the curve as set (dashed, when the feedback or the mix bends
        // it), the range floor, the curve that really happens.
        b.segment(
            pos2(tx(-range), y(-range)),
            pos2(tx(0.0), y(0.0)),
            k,
            p.grid_hi,
            false,
        );
        let at = |i: usize| -range + range * i as f32 / (CURVE - 1) as f32;
        let mut c = [Pos2::ZERO; CURVE];
        if fb > 0.0 || mixv != 1.0 {
            for (i, q) in c.iter_mut().enumerate() {
                let d = at(i);
                *q = pos2(tx(d), y(d - gain_reduction_db(d, cs)));
            }
            b.dashed(&c, 1.1 * k, with_alpha(p.trace, 0.8), 3.0 * k, 2.0 * k);
        }
        if cs.range_db < range {
            let r = cs.range_db * mixv.max(0.01);
            b.dashed(
                &[pos2(tx(-range + r), y(-range)), pos2(tx(0.0), y(-r))],
                if held_range { 2.0 } else { 1.25 } * k,
                p.grc,
                3.0 * k,
                3.0 * k,
            );
        }
        for (i, q) in c.iter_mut().enumerate() {
            let d = at(i);
            *q = pos2(tx(d), y(out_of(d)));
        }
        b.polyline(&c, 2.4 * k, p.trace);
        // Now: the output at the history's edge meets the curve at its height.
        if ni > -range && cols > 0 {
            let pt = pos2(tx(ni), y(no));
            b.dashed(
                &[pos2(hist.right() - 2.0 * k, y(no)), pt],
                k,
                p.grc,
                2.0 * k,
                3.0 * k,
            );
            b.circle(pt, 4.5 * k, Fill::Solid(p.grc));
            b.circle_stroke(pt, 4.5 * k, 1.2 * k, p.paper);
        }
        // The curve's handles: the knee's two rings, the threshold point.
        for d in [
            cs.threshold_db - cs.knee_db * 0.5,
            cs.threshold_db + cs.knee_db * 0.5,
        ] {
            let q = pos2(tx(d), y(out_of(d)));
            b.circle(q, 4.0 * k, Fill::Solid(p.paper));
            b.circle_stroke(q, 4.0 * k, 1.4 * k, p.trace);
        }
        let tp = pos2(tx(cs.threshold_db), y(out_of(cs.threshold_db)));
        b.circle(tp, 5.5 * k, Fill::Solid(p.trace));
        b.circle_stroke(tp, 5.5 * k, 1.2 * k, p.paper);
        chart_words(b, s, m, p, cs, (curve, effective), buf, ty);
        // Bar numbers along the history's foot, from the transport.
        if grid {
            let mut last = f32::NEG_INFINITY;
            for i in 1..cols {
                let (Some(p0), Some(p1)) = (history[a + i - 1].tick, history[a + i].tick) else {
                    continue;
                };
                let (b0, b1) = (bar_beat(p0).0, bar_beat(p1).0);
                if b1 == b0 {
                    continue;
                }
                let x = x_of(i) + 4.0 * k;
                if x - last < 24.0 * k || x > hist.right() - 60.0 * k {
                    continue;
                }
                last = x;
                buf.clear();
                let _ = write!(buf, "{}", b1 + 1);
                mono_semi(11.0, p.paper_dim).put_in(
                    b,
                    s,
                    m.tk,
                    Rect::from_min_max(
                        pos2(x, hist.bottom() - 18.0 * k),
                        pos2(x + 30.0 * k, hist.bottom() - 2.0 * k),
                    ),
                    egui::Align::Min,
                    Src::Str(buf),
                );
            }
        }
        if let Some(text) = state_text {
            plate_words(
                b,
                s,
                m,
                p,
                pos2(hist.left() + 8.0 * k, hist.top() + 6.0 * k),
                text,
            );
        }
        if cols == 0 {
            sans(12.0, p.paper_dim, Weight::Regular).put_in(
                b,
                s,
                m.tk,
                hist.shrink2(vec2(40.0 * k, 0.0)),
                egui::Align::Center,
                Src::Key("comp.history_empty"),
            );
        }
        // Hover: read any moment.
        if let Some(pt) = hover.filter(|q| hist.contains(*q)) {
            if !near && cols > 0 && !dragging {
                let i = (((pt.x - x_of(0)) / dx).round().max(0.0) as usize).min(cols - 1);
                let c = history[a + i];
                b.vline(b.snap_mid(x_of(i)), hist.top(), hist.bottom(), k, p.grid_hi);
                buf.clear();
                let _ = write!(
                    buf,
                    "{} {:.1}  {} {:.1}  {} {:.1} dB",
                    frame::tr("comp.read_in"),
                    c.inp.max(-99.9),
                    frame::tr("comp.read_out"),
                    c.out.max(-99.9),
                    frame::tr("comp.gr"),
                    c.gr
                );
                if let Some(t) = c.tick {
                    let (bar, beat) = bar_beat(t);
                    let _ = write!(buf, "  \u{b7}  {}.{}", bar + 1, beat + 1);
                }
                let right = pt.x > hist.center().x;
                let w = text_w(
                    b,
                    s,
                    m,
                    &sans(11.0, p.paper_ink, Weight::Regular),
                    Src::Str(buf),
                );
                let x = if right {
                    pt.x - 10.0 * k - (w + 12.0) * k
                } else {
                    pt.x + 10.0 * k
                };
                let top = hist.top() + if state_text.is_some() { 30.0 } else { 6.0 } * k;
                plate_words(b, s, m, p, pos2(x, top), buf);
            }
        }
    });
    super::history::gestures(host, st, ui, &resp_h, (ty, 6.0 * k, near), dx, &d_of);
    super::transfer::curve_gestures(host, st, ui, cs, tr, &resp_t, k);
}

/// Words on a small plate of paper at screen `at` (its top left), over the traces.
fn plate_words(b: &mut Brush, s: &Style, m: &Map, p: &ComprimoInk, at: Pos2, text: &str) {
    let k = m.k;
    let words = sans(11.0, p.paper_ink, Weight::SemiBold);
    let w = text_w(b, s, m, &words, Src::Str(text));
    let r = Rect::from_min_size(at, vec2(w + 12.0, 18.0) * k);
    b.rrect(r, 3.0 * k, Fill::Solid(with_alpha(p.paper, 0.92)));
    b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.grid_hi);
    words.put_in(
        b,
        s,
        m.tk,
        r.shrink2(vec2(6.0 * k, 0.0)),
        egui::Align::Min,
        Src::Str(text),
    );
}

/// The chart's words: the threshold's value under its line at the history's right end,
/// the curve's ratio and knee in the transfer's empty corner (in low, out high: the curve
/// never goes there), and what the feedback really gives.
#[allow(clippy::too_many_arguments)]
fn chart_words(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    cs: &CompSettings,
    (line, effective): (&str, Option<&str>),
    buf: &mut String,
    ty: f32,
) {
    let k = m.k;
    buf.clear();
    let _ = write!(buf, "{}", Signed(cs.threshold_db, 1));
    // Under its line; over it when the line runs along the paper's foot.
    let bottom_b = PY0 + PH;
    let ty_b = PY0 + (ty - m.p(0.0, PY0).y) / k;
    let base = if ty_b + 15.0 > bottom_b - 4.0 {
        ty_b - 5.0
    } else {
        ty_b + 15.0
    };
    // On a plate of its paper: the traces pass under it, not through it.
    let reading = mono_semi(11.0, p.paper_dim);
    let wide = text_w(b, s, m, &reading, Src::Str(buf))
        + 11.0 * 0.6
        + text_w(b, s, m, &reading, Src::Str("dB"));
    paper_plate(
        b,
        m,
        p,
        m.r(HX1 - 10.0 - wide, base - 11.0, wide + 8.0, 15.0),
    );
    mono_reading(
        b,
        s,
        m,
        &reading,
        (buf.as_str(), "dB"),
        (HX1 - 6.0, base),
        Align2::RIGHT_CENTER,
    );
    // The curve's two lines on a plate of their paper, over the transfer's grid.
    let head = sans(11.5, p.paper_ink, Weight::SemiBold);
    let low = sans(11.0, p.paper_dim, Weight::Regular);
    let w1 = text_w(b, s, m, &head, Src::Str(line));
    let w2 = effective.map_or(0.0, |e| text_w(b, s, m, &low, Src::Str(e)));
    let tall = if effective.is_some() { 32.0 } else { 17.0 };
    paper_plate(
        b,
        m,
        p,
        m.r(TX0 + 4.0, PY0 + 4.0, w1.max(w2).min(SIDE - 8.0) + 8.0, tall),
    );
    head.put(
        b,
        s,
        m,
        (TX0 + 8.0, PY0 + 16.0),
        SIDE - 12.0,
        Align2::LEFT_CENTER,
        Src::Str(line),
    );
    if let Some(e) = effective {
        low.put(
            b,
            s,
            m,
            (TX0 + 8.0, PY0 + 31.0),
            SIDE - 12.0,
            Align2::LEFT_CENTER,
            Src::Str(e),
        );
    }
}

/// IN, GR and OUT as bars on the chart's dB scale (GR hangs from the top), their held
/// peaks, the output's short-term loudness on its bar; under the paper the legend, the
/// curve's input axis, and the bars' readings.
fn bars(st: &mut State, ui: &mut egui::Ui, s: &Style, m: &Map, p: &ComprimoInk, tel: &Tele) {
    let k = m.k;
    let range = st.range_db;
    let live = st.live;
    let hold = st.hold;
    let s_lufs = if tel.live() {
        tel.get(tele::OUT_S)
    } else {
        loudness::SILENCE
    };
    let y = |d: f32| m.p(0.0, PY0).y + (-d / range).clamp(0.0, 1.0) * PH * k;
    let area = m.r(BARS_X - 20.0, PY0 - 18.0, 120.0, PH + 40.0);
    st.paper.hits.meters = area;
    let resp = ui.interact(area, ui.id().with("comp-paper-bars"), Sense::hover());
    let buf = &mut st.paper.buf;
    with_brush(ui.painter(), |b| {
        let names = ["comp.meter_in", "comp.meter_gr", "comp.meter_out"];
        for (i, name) in names.iter().enumerate() {
            let cx = BARS_X + i as f32 * 40.0;
            let well = m.r(cx - 7.0, PY0, 14.0, PH);
            b.rrect(well, 2.0 * k, Fill::Solid(p.bar_bg));
            b.rrect_stroke(well, 2.0 * k, 0.8 * k, p.edge);
            let inner = m.r(cx - 5.0, PY0 + 2.0, 10.0, PH - 4.0);
            if i == 1 {
                let h = (live.gr / range).clamp(0.0, 1.0) * (PH - 4.0) * k;
                if h > 0.0 {
                    b.rrect(
                        Rect::from_min_size(inner.min, vec2(inner.width(), h)),
                        k,
                        Fill::V(p.bar_gr, mix(p.bar_gr, p.black, 0.3)),
                    );
                }
                if hold[1] > 0.05 {
                    let yh = inner.top() + (hold[1] / range).clamp(0.0, 1.0) * (PH - 4.0) * k;
                    b.rect(
                        Rect::from_min_size(pos2(inner.left(), yh), vec2(inner.width(), 2.0 * k)),
                        Fill::Solid(p.bar_gr),
                    );
                }
            } else {
                let lv = if i == 0 { live.inp } else { live.out };
                let yl = y(lv).max(inner.top());
                if yl < inner.bottom() {
                    b.rrect(
                        Rect::from_min_max(pos2(inner.left(), yl), inner.max),
                        k,
                        Fill::V(mix(p.bar_in, p.white, 0.2), mix(p.bar_in, p.black, 0.25)),
                    );
                }
                let hd = hold[if i == 0 { 0 } else { 2 }];
                if hd > -range {
                    let yh = y(hd).max(inner.top());
                    b.rect(
                        Rect::from_min_size(pos2(inner.left(), yh), vec2(inner.width(), 2.0 * k)),
                        Fill::Solid(p.jewel),
                    );
                }
                if i == 2 && s_lufs > -range {
                    b.rect(
                        Rect::from_center_size(
                            pos2(m.p(cx, 0.0).x, y(s_lufs)),
                            vec2(20.0, 2.4) * k,
                        ),
                        Fill::Solid(p.ok_tick),
                    );
                }
            }
            caps(11.0, p.label, 0.04, Weight::SemiBold).put(
                b,
                s,
                m,
                (cx, PY0 - 6.0),
                38.0,
                Align2::CENTER_CENTER,
                Src::Key(name),
            );
            buf.clear();
            match i {
                1 => {
                    let _ = write!(buf, "{}", Signed(-live.gr.max(0.0), 1));
                }
                _ => {
                    let lv = if i == 0 { live.inp } else { live.out };
                    if lv <= -99.0 {
                        buf.push_str("\u{2212}\u{221e}");
                    } else {
                        let _ = write!(buf, "{}", Signed(lv, 1));
                    }
                }
            }
            mono(11.0, p.ink).put(
                b,
                s,
                m,
                (cx, PY0 + PH + 15.0),
                38.0,
                Align2::CENTER_CENTER,
                Src::Str(buf),
            );
        }
        legend(b, s, m, p);
        // The curve's input axis under the transfer.
        let in_w = text_w(
            b,
            s,
            m,
            &sans(11.0, p.dim, Weight::Regular),
            Src::Key("face.comprimo.in_axis"),
        );
        sans(11.0, p.dim, Weight::Regular).put(
            b,
            s,
            m,
            (TX0 + SIDE, PY0 + PH + 15.0),
            60.0,
            Align2::RIGHT_CENTER,
            Src::Key("face.comprimo.in_axis"),
        );
        let mut g = -range + 12.0;
        while g < -0.5 {
            let x = TX0 + (g + range) / range * SIDE;
            if x < TX0 + SIDE - in_w - 16.0 && x > TX0 + 10.0 {
                buf.clear();
                let _ = write!(buf, "{}", Signed(g, 0));
                mono(11.0, p.dim).put(
                    b,
                    s,
                    m,
                    (x, PY0 + PH + 15.0),
                    34.0,
                    Align2::CENTER_CENTER,
                    Src::Str(buf),
                );
            }
            g += 12.0;
        }
    });
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("comp.card.meters"),
            frame::tr("face.comprimo.bars_tip"),
            Caps::NONE,
        );
    }
}

/// Under the paper: what each line is.
fn legend(b: &mut Brush, s: &Style, m: &Map, p: &ComprimoInk) {
    let k = m.k;
    let items: [(&str, Color32, f32, bool); 4] = [
        ("face.comprimo.legend.out", p.trace, 2.2, false),
        ("face.comprimo.legend.in", p.trace_in, 1.2, false),
        ("face.comprimo.legend.gr", p.grc, 1.6, false),
        ("face.comprimo.legend.thr", p.thr, 1.4, true),
    ];
    let y = PY0 + PH + 15.0;
    let mut x = HX0;
    let words = sans(11.0, p.dim, Weight::Regular);
    for (key, col, w, dash) in items {
        let ink = if p.light {
            col
        } else {
            mix(col, p.white, 0.45)
        };
        let (a, bb) = (m.p(x, y - 4.0), m.p(x + 18.0, y - 4.0));
        if dash {
            b.dashed(&[a, bb], (w + 0.6) * k, ink, 5.0 * k, 3.0 * k);
        } else {
            b.segment(a, bb, (w + 0.6) * k, ink, false);
        }
        words.put(
            b,
            s,
            m,
            (x + 24.0, y),
            140.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        x += 24.0 + text_w(b, s, m, &words, Src::Key(key)) + 18.0;
    }
}

// ---- the FET face's displays -------------------------------------------------------------

/// Where the VU's dial reads a reduction (0 at the right, 20 at the left), between its
/// printed marks.
const VU_MARKS: [(f32, f32); 8] = [
    (0.0, 1.0),
    (1.0, 0.86),
    (2.0, 0.74),
    (3.0, 0.63),
    (5.0, 0.46),
    (7.0, 0.33),
    (10.0, 0.18),
    (20.0, 0.0),
];

/// A reduction's place on the dial, 0…1 left to right.
pub fn vu_t(gr: f32) -> f32 {
    let gr = gr.clamp(0.0, 20.0);
    for w in VU_MARKS.windows(2) {
        let ((a, ta), (b, tb)) = (w[0], w[1]);
        if (a..=b).contains(&gr) {
            return ta + (tb - ta) * (gr - a) / (b - a);
        }
    }
    0.0
}

/// The VU (x, y, w, h on the board).
pub const VU: (f32, f32, f32, f32) = (386.0, 320.0, 292.0, 140.0);
/// The burst's paper.
pub const BURST: (f32, f32, f32, f32) = (704.0, 334.0, 212.0, 168.0);

/// The FET face's displays: the VU and its lines of numbers, the burst's paper.
#[allow(clippy::too_many_arguments)]
pub(super) fn fet(
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    cs: &CompSettings,
    tel: &Tele,
) {
    vu(st, ui, s, m, p, tel);
    lines(st, ui, s, m, p, tel);
    burst(st, ui, s, m, p, cs);
}

/// The backlit amber VU (the skin's own): a cream-gold face lit from behind, its arc in dB
/// of reduction, 0 at the right where it rests, the needle swinging left as a needle does
/// (a VU's rise time, whatever the frame rate); the red tick the deepest of the last ten
/// seconds; the lamp lit after an over at the output.
fn vu(st: &mut State, ui: &mut egui::Ui, s: &Style, m: &Map, p: &ComprimoInk, tel: &Tele) {
    let k = m.k;
    let (x, y, w, h) = VU;
    let face = m.r(x, y, w, h);
    st.paper.hits.vu = face;
    let target = st.live.gr.max(0.0);
    let (dt, now) = ui.input(|i| (i.stable_dt, i.time));
    let lit = st.needle.step(target, st.live.out >= 0.0, dt, now);
    if st.needle.busy(target, now) {
        crate::views::workspace_ticker::moving(
            ui.ctx(),
            crate::views::workspace_ticker::Reason::Animation,
        );
    }
    let gr = st.needle.gr;
    let peak = if tel.live() {
        tel.get(tele::GR_PEAK)
    } else {
        0.0
    };
    let resp = ui.interact(face, ui.id().with("comp-paper-vu"), Sense::hover());
    let night = (p.glow / 2.2).clamp(0.0, 1.0);
    with_brush(&ui.painter_at(face.expand(44.0 * k)), |b| {
        if night > 0.0 {
            let c = face.center();
            b.radial(
                face.expand2(vec2(40.0, 30.0) * k),
                c,
                vec2(w * 0.5 + 40.0, h * 0.5 + 30.0) * k,
                &[
                    (0.0, with_alpha(p.jewel, 0.26 * night)),
                    (0.55, with_alpha(p.jewel, 0.08 * night)),
                    (1.0, with_alpha(p.jewel, 0.0)),
                ],
                12,
            );
        }
        let bezel = face.expand(4.0 * k);
        b.rrect(bezel, 6.0 * k, Fill::V(p.bezel0, p.bezel1));
        b.rrect_stroke(bezel, 6.0 * k, k, p.black);
        // The face, lit from behind and below.
        b.rrect(face, 3.0 * k, Fill::Solid(p.vu_face1));
        b.radial(
            face,
            m.p(x + w * 0.5, y + h * 0.85),
            vec2(w * 0.9, h * 0.9) * k,
            &[(0.0, p.vu_face0), (1.0, p.vu_face1)],
            16,
        );
        if night > 0.0 {
            b.rrect(
                face,
                3.0 * k,
                Fill::Solid(with_alpha(p.black, 0.16 * night)),
            );
        }
        let c = m.p(x + w * 0.5, y + h + h * 0.38);
        let big_r = h * 1.02 * k;
        let (a0, a1) = (
            (-90.0f32 - 42.0).to_radians(),
            (-90.0f32 + 42.0).to_radians(),
        );
        let at = |t: f32| a0 + (a1 - a0) * t;
        b.arc(c, big_r, a0, a1, 1.4 * k, p.vu_ink, false);
        b.arc(
            c,
            big_r + 4.0 * k,
            a0,
            at(vu_t(10.0)),
            4.0 * k,
            p.vu_red,
            false,
        );
        for kk in [0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 15, 20] {
            let major = matches!(kk, 0 | 1 | 2 | 3 | 5 | 7 | 10 | 20);
            let a = at(vu_t(kk as f32));
            b.segment(
                part::at(c, big_r, a),
                part::at(c, big_r - if major { 11.0 } else { 6.0 } * k, a),
                if major { 1.4 } else { 1.0 } * k,
                p.vu_ink,
                false,
            );
            if major {
                let col = if kk >= 10 { p.vu_red } else { p.vu_ink };
                let q = part::at(c, big_r + 15.0 * k, a);
                let label = ["0", "1", "2", "3", "5", "7", "10", "20"];
                let i = [0, 1, 2, 3, 5, 7, 10, 20]
                    .iter()
                    .position(|v| *v == kk)
                    .unwrap_or(0);
                sans(12.0, col, Weight::SemiBold).put_in(
                    b,
                    s,
                    m.tk,
                    Rect::from_center_size(q, vec2(30.0, 18.0) * k),
                    egui::Align::Center,
                    Src::Str(label[i]),
                );
            }
        }
        sans(15.0, p.vu_ink, Weight::SemiBold).put(
            b,
            s,
            m,
            (x + 14.0, y + h - 12.0),
            40.0,
            Align2::LEFT_CENTER,
            Src::Str("VU"),
        );
        let mut scale = sans(11.0, p.vu_ink, Weight::SemiBold);
        scale.spacing = 11.0 * 0.08;
        scale.put(
            b,
            s,
            m,
            (x + w - 12.0, y + h - 12.0),
            w - 60.0,
            Align2::RIGHT_CENTER,
            Src::Key("face.comprimo.vu_scale"),
        );
        // The peak of the last ten seconds, then the needle and its shadow.
        if peak > 0.05 {
            let a = at(vu_t(peak));
            b.segment(
                part::at(c, big_r - 2.0 * k, a),
                part::at(c, big_r - 14.0 * k, a),
                2.2 * k,
                p.vu_red,
                false,
            );
        }
        let a = at(vu_t(gr));
        // The needle rises from behind the dial's lower band (its words stay clear of it).
        let band_top = m.p(0.0, y + h - 22.0).y;
        let up = (-a.sin()).max(0.2);
        let from = ((c.y - band_top) / up).max(h * 0.46 * k);
        let (n0, n1) = (part::at(c, from, a), part::at(c, big_r + 6.0 * k, a));
        let off = vec2(2.0, 3.0) * k;
        b.segment(
            n0 + off,
            n1 + off,
            1.6 * k,
            with_alpha(p.black, 0.18),
            false,
        );
        b.segment(n0, n1, 1.6 * k, p.needle, false);
        b.rect(
            m.r(x, y + h - 22.0, w, 22.0),
            Fill::Solid(with_alpha(p.needle, 0.10)),
        );
        // The glass and its sheen.
        let t = |q: Pos2| {
            let f = (((q.x - face.left()) / face.width() + (q.y - face.top()) / face.height())
                * 0.5)
                .clamp(0.0, 1.0);
            with_alpha(p.white, 0.22 * (1.0 - f))
        };
        let g = [
            face.left_top(),
            m.p(x + w * 0.55, y),
            m.p(x + w * 0.3, y + h),
            face.left_bottom(),
        ];
        b.shaded_tri([g[0], g[1], g[2]], [t(g[0]), t(g[1]), t(g[2])]);
        b.shaded_tri([g[0], g[2], g[3]], [t(g[0]), t(g[2]), t(g[3])]);
        b.rrect_stroke(face, 3.0 * k, k, with_alpha(p.black, 0.5));
        // The peak lamp: dark, or lit red after an over.
        let lamp = m.p(x + w - 14.0, y + 14.0);
        b.circle(lamp, 5.2 * k, Fill::Solid(with_alpha(p.needle, 0.35)));
        if lit {
            crate::kit::light::glow(b, lamp, 12.0 * k, p.bar_gr, 0.6);
            b.circle(
                lamp,
                4.2 * k,
                Fill::V(mix(p.bar_gr, p.white, 0.3), p.bar_gr),
            );
        } else {
            b.circle(lamp, 4.2 * k, Fill::V(p.lamp0, p.lamp1));
        }
        b.circle_stroke(lamp, 4.2 * k, 0.8 * k, p.needle);
    });
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("skin.comprimo.vu"),
            frame::tr("face.comprimo.vu_tip"),
            Caps::NONE,
        );
    }
}

/// Under the VU, what the needle shows in numbers: the reduction now, its ten-second
/// average and peak; the crest factor in and out.
fn lines(st: &mut State, ui: &mut egui::Ui, s: &Style, m: &Map, p: &ComprimoInk, tel: &Tele) {
    let live = tel.live();
    let (avg, peak) = if live {
        (tel.get(tele::GR_AVG), tel.get(tele::GR_PEAK))
    } else {
        (0.0, 0.0)
    };
    let (ci, co) = if live {
        (tel.get(tele::CREST_IN), tel.get(tele::CREST_OUT))
    } else {
        (0.0, 0.0)
    };
    let now = st.live.gr.max(0.0);
    let lang = crate::i18n::locale();
    let tenth = |v: f32| (v * 10.0).round() as i32;
    let gr = cached(
        &mut st.paper.gr_line,
        ([tenth(now), tenth(avg), tenth(peak)], lang),
        || {
            tf(
                "face.comprimo.gr_line",
                &[
                    ("now", &format!("{now:.1}")),
                    ("avg", &format!("{avg:.1}")),
                    ("peak", &format!("{peak:.1}")),
                ],
            )
        },
    );
    let crest = cached(
        &mut st.paper.crest_line,
        ([tenth(ci), tenth(co)], lang),
        || {
            tf(
                "face.comprimo.crest_line",
                &[("inp", &format!("{ci:.1}")), ("out", &format!("{co:.1}"))],
            )
        },
    );
    let area = m.r(380.0, 472.0, 304.0, 36.0);
    let resp = ui.interact(area, ui.id().with("comp-paper-lines"), Sense::hover());
    with_brush(ui.painter(), |b| {
        let head = caps(11.0, p.dim, 0.06, Weight::SemiBold);
        let body = sans(11.5, p.ink, Weight::Regular);
        for (key, text, (bx, by)) in [
            ("face.comprimo.gr", gr, (408.0f32, 484.0f32)),
            ("face.comprimo.crest", crest, (432.0, 502.0)),
        ] {
            head.put(
                b,
                s,
                m,
                (384.0, by),
                60.0,
                Align2::LEFT_CENTER,
                Src::Key(key),
            );
            let x = bx.max(384.0 + text_w(b, s, m, &head, Src::Key(key)) + 7.0);
            body.put(
                b,
                s,
                m,
                (x, by),
                684.0 - x,
                Align2::LEFT_CENTER,
                Src::Str(text),
            );
        }
    });
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("comp.gr_stats"),
            frame::tr("face.comprimo.lines_tip"),
            Caps::NONE,
        );
    }
}

/// How this compressor answers a burst: the reduction for a step 12 dB over the threshold
/// held 400 ms, then 20 dB under it — run through the real DSP as set — with the attack and
/// release it measures, the 63 % rings in and out.
fn burst(
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ComprimoInk,
    cs: &CompSettings,
) {
    let k = m.k;
    let (x, y, w, h) = BURST;
    let rect = m.r(x, y, w, h);
    st.paper.hits.burst = rect;
    let resp = ui.interact(rect, ui.id().with("comp-paper-burst"), Sense::hover());
    if st.response.as_ref().is_none_or(|(c, _)| c != cs) {
        st.response = Some((*cs, step_response(cs, RESPONSE_SR, RESPONSE_POINTS)));
        st.words.response = None;
    }
    let Some((_, r)) = st.response.as_ref() else {
        return;
    };
    let lang = crate::i18n::locale();
    let line = cached(&mut st.words.response, lang, || {
        let ms = |v: f32| {
            let mut b = String::new();
            controls::write_readout(v, "ms", &mut b);
            b
        };
        match (r.attack_ms, r.release_ms) {
            (Some(a), Some(rel)) => tf(
                "comp.response_times",
                &[
                    ("att", &ms(a)),
                    ("rel", &ms(rel)),
                    ("gr", &format!("{:.1}", r.settled_db)),
                ],
            ),
            (Some(a), None) => tf("comp.response_held", &[("att", &ms(a))]),
            _ => t("comp.response_none"),
        }
    });
    let (gy0, gy1) = (y + 22.0, y + h - 16.0);
    let span = (r.settled_db * 1.37).max(6.0);
    let px = |ms: f32| {
        m.p(x + (ms / r.length_ms.max(1.0)).clamp(0.0, 1.0) * w, 0.0)
            .x
    };
    let py = |gr: f32| m.p(0.0, gy0 + (gr / span).clamp(0.0, 1.0) * (gy1 - gy0)).y;
    let buf = &mut st.paper.buf;
    with_brush(&ui.painter_at(rect.expand(2.0 * k)), |b| {
        paper(b, m, p, rect);
        // Every 250 ms, heavier each half second.
        let mut ms = 0.0;
        let mut i = 0;
        while ms <= r.length_ms + 0.5 {
            let xx = b.snap_mid(px(ms));
            let col = if i % 2 == 0 { p.grid_hi } else { p.grid };
            b.vline(xx, m.p(0.0, gy0).y, m.p(0.0, gy1).y, 0.7 * k, col);
            ms += 250.0;
            i += 1;
        }
        for i in 0..3 {
            let yy = b.snap_mid(m.p(0.0, gy0 + (gy1 - gy0) * i as f32 / 2.0).y);
            b.hline(rect.left(), rect.right(), yy, 0.7 * k, p.grid);
        }
        let n = r.gr_db.len().min(RESPONSE_POINTS);
        let dt = r.length_ms / r.gr_db.len().max(1) as f32;
        let mut pts = [Pos2::ZERO; RESPONSE_POINTS];
        for (i, (q, g)) in pts.iter_mut().zip(&r.gr_db).enumerate() {
            *q = pos2(px(i as f32 * dt), py(*g));
        }
        if n > 1 {
            b.area(&pts[..n], py(0.0), with_alpha(p.grc, 0.18));
            b.polyline(&pts[..n], 1.8 * k, p.grc);
        }
        let ring = |b: &mut Brush, q: Pos2| {
            b.circle(q, 3.6 * k, Fill::Solid(p.paper));
            b.circle_stroke(q, 3.6 * k, 1.4 * k, p.grc);
        };
        if let Some(a) = r.attack_ms {
            ring(b, pos2(px(r.step_ms + a), py(r.settled_db * 0.632)));
        }
        if let Some(rel) = r.release_ms {
            ring(b, pos2(px(r.drop_ms + rel), py(r.settled_db * 0.368)));
        }
        let mut head = sans(11.0, p.burst_ink, Weight::SemiBold);
        if text_w(b, s, m, &head, Src::Str(line)) > w - 12.0 {
            head = sans(11.0, p.burst_ink, Weight::Regular);
        }
        head.put(
            b,
            s,
            m,
            (x + 8.0, y + 14.0),
            w - 10.0,
            Align2::LEFT_CENTER,
            Src::Str(line),
        );
        // The time axis at 0, 500 and 1000 ms (the last with its unit, at the paper's edge
        // when it is near it).
        let axis = mono(11.0, p.paper_dim);
        let to_board = |ms: f32| x + (ms / r.length_ms.max(1.0)).clamp(0.0, 1.0) * w;
        for (ms, unit) in [(0.0f32, false), (500.0, false), (1_000.0, true)] {
            if ms > r.length_ms + 0.5 {
                continue;
            }
            buf.clear();
            let _ = write!(buf, "{ms:.0}");
            let at = to_board(ms);
            let (ax, align) = if ms == 0.0 {
                (x + 4.0, Align2::LEFT_CENTER)
            } else if unit && at > x + w - 34.0 {
                (x + w - 4.0, Align2::RIGHT_CENTER)
            } else if unit {
                (at + 20.0, Align2::RIGHT_CENTER)
            } else {
                (at, Align2::CENTER_CENTER)
            };
            let unit = if unit { "ms" } else { "" };
            mono_reading(
                b,
                s,
                m,
                &axis,
                (buf.as_str(), unit),
                (ax, y + h - 4.0),
                align,
            );
        }
    });
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            frame::tr("comp.response"),
            frame::tr("comp.response_tip"),
            Caps::NONE,
        );
    }
}
