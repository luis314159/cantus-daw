//! Tremor as **an amplifier** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces/tremor-A-aprobada.png`, polished in `tremor-pulido.jpg`): the level
//! over two cycles on chart paper in a chrome window, an engraved plate under it with the
//! mode on a rotary selector, a pilot jewel that beats with the movement, four big
//! graduated dials (speed, intensity, edge, stereo), the clock on a rocker and the six
//! shapes as keys, and the rear row on the covering for what is set less often.
//!
//! The covering, the plate and the dials are the unit's in every theme (`skin::boards`'s
//! three rooms); the chart's paper stays paper.

use super::super::board::{self as bd, Map, Readout, Words};
use super::super::host::FxHost;
use super::super::{controls, frame, modfx};
use super::{movement_at, place_at};
use crate::kit::board::{self as part, DialInk, JewelInk};
use crate::kit::cell::CellLook;
use crate::kit::color::with_alpha;
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{TremorInk, TremorPal, TREMOR_ROOMS};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_dsp::modfx_clock::tel;
use cantus_dsp::modfx_lfo::Shape;
use cantus_dsp::tremor::{Mode, TremorSettings};
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense};
use std::f32::consts::FRAC_PI_2;
use std::fmt::Write as _;

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    pub modes: [Rect; 3],
    pub selector: Rect,
    pub speed: Rect,
    pub depth: Rect,
    pub edge: Rect,
    pub spread: Rect,
    /// The rocker's halves: Free, Sync.
    pub clock: [Rect; 2],
    pub shapes: [Rect; 6],
    pub swing: Rect,
    pub start: Rect,
    pub xover: Rect,
    pub out: Rect,
    /// The chart's paper.
    pub chart: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            modes: [n; 3],
            selector: n,
            speed: n,
            depth: n,
            edge: n,
            spread: n,
            clock: [n; 2],
            shapes: [n; 6],
            swing: n,
            start: n,
            xover: n,
            out: n,
            chart: n,
        }
    }
}

/// What the amplifier remembers between frames.
#[derive(Debug, Default)]
pub struct Amp {
    pub hits: Hits,
    /// Words with numbers are written here (no allocation once it has grown).
    buf: String,
}

/// The chart's paper on the board.
const CHART: (f32, f32, f32, f32) = (29.0, 57.0, 942.0, 248.0);
/// The plate on the board.
const PLATE: (f32, f32, f32, f32) = (22.0, 324.0, 956.0, 198.0);
/// The mode selector's centre.
const MODE_C: (f32, f32) = (120.0, 424.0);
/// The modes' places round it: their angles from straight up.
const MODE_OFF: [f32; 3] = [-0.62, 0.0, 0.62];
/// A big dial's cell: its width and height on the board, and its dial's radius.
const BIG_W: f32 = 120.0;
const BIG_H: f32 = 146.0;
const BIG_R: f32 = 38.0;
/// A rear dial's cell height and radius, and its well's width.
const REAR_H: f32 = 44.0;
const REAR_R: f32 = 15.0;
const REAR_WELL: f32 = 66.0;

/// Everything the amplifier draws and reaches, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    ts: &TremorSettings,
) {
    let m = Map::window(body);
    // The unit's accent, never the theme's modulation hue (round 32), at the board's scale.
    let s = modfx::body(s).scaled(m.k);
    let p = TremorPal::pick(&TREMOR_ROOMS, &crate::kit::tokens::current());
    let (x, y, w, h) = CHART;
    st.amp.hits.chart = m.r(x, y, w, h);
    st.display = Some(st.amp.hits.chart);
    let amp = &mut st.amp;
    with_brush(&ui.painter_at(body), |b| {
        b.rect(b.snap_rect(body), Fill::Solid(p.tolex));
        textures::lay(b, body, Tile::TolexFine, p.speck, p.speck_a * 0.7);
        chart(b, &s, &m, &p, tel, ts, &*host, &mut amp.buf);
        plate(b, &s, &m, &p, tel, ts);
    });
    modes(host, ui, &s, &m, &p, ts, &mut amp.hits);
    dials(host, ui, &s, &m, &p, ts, &mut amp.hits);
    clock(host, ui, &s, &m, &p, &mut amp.hits);
    shapes(host, ui, &s, &m, &p, &mut amp.hits);
    rear(host, ui, &s, &m, &p, ts, &mut amp.hits);
}

/// The chrome window and its chart: the level (or the pan, or the two halves) over two
/// cycles, as the DSP plays it, with the playhead where the unit is now.
#[allow(clippy::too_many_arguments)]
fn chart(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &TremorInk,
    tel: &[f32; 64],
    ts: &TremorSettings,
    host: &dyn FxHost,
    buf: &mut String,
) {
    let k = m.k;
    part::bezel(
        b,
        m.r(22.0, 50.0, 956.0, 262.0),
        m.s(9.0),
        [p.bezel0, p.bezel1, p.bezel2],
        (p.bezel_edge, p.bezel_edge_a),
        (p.black, p.shadow_a),
        k,
    );
    // Polish: the chrome's light (Paper, where the bezel sits on a light covering).
    part::chrome(
        b,
        m.r(22.0, 50.0, 956.0, 262.0),
        m.r(26.0, 54.0, 948.0, 254.0),
        m.s(9.0),
        [p.bezel0, p.bezel1, p.bezel2],
        (p.white, p.black),
        p.chrome_a,
        k,
    );
    b.rrect(m.r(26.0, 54.0, 948.0, 254.0), m.s(6.0), Fill::Solid(p.rim));
    let (x, y, w, h) = CHART;
    let paper = m.r(x, y, w, h);
    b.rrect(paper, m.s(3.0), Fill::V(p.paper, p.paper2));
    // Chart paper: a fine grid, every fifth column and third row stronger. Polish (ADR 0175:
    // no line under a word): the title row's band, 28 points, is plain paper.
    let band = m.p(0.0, y + 28.0).y;
    for i in 1..40 {
        let xx = m.p(x + w * i as f32 / 40.0, 0.0).x;
        let (c, lw) = if i % 5 == 0 {
            (p.grid_maj, 1.0)
        } else {
            (p.grid_min, 0.6)
        };
        b.vline(xx, band, paper.bottom() - k, lw * k, c);
    }
    for j in 1..12 {
        let yy = m.p(0.0, y + h * j as f32 / 12.0).y;
        if yy < band {
            continue;
        }
        let (c, lw) = if j % 3 == 0 {
            (p.grid_maj, 1.0)
        } else {
            (p.grid_min, 0.6)
        };
        b.hline(paper.left() + k, paper.right() - k, yy, lw * k, c);
    }
    let (top, bot) = (y + 44.0, y + h - 22.0);
    let (x0, x1) = (x + 10.0, x + w - 10.0);
    let y_of = |g: f32| m.p(0.0, bot - (bot - top) * g.clamp(-0.05, 1.05)).y;
    // Both curves over two cycles, the right first, the left over it.
    const N: usize = 241;
    let (place, base) = place_at(ts, tel);
    let mut left = [Pos2::ZERO; N];
    let mut right = [Pos2::ZERO; N];
    for i in 0..N {
        let f = i as f32 / (N - 1) as f32;
        let (l, r) = movement_at(ts, base + 2.0 * f64::from(f));
        let xx = m.p(x0 + (x1 - x0) * f, 0.0).x;
        left[i] = pos2(xx, y_of(0.5 + 0.5 * l));
        right[i] = pos2(xx, y_of(0.5 + 0.5 * r));
    }
    let pan = ts.mode == Mode::Pan;
    if !pan {
        b.area(&left, m.p(0.0, bot).y, with_alpha(p.trace_l, 0.10));
    }
    b.polyline(&right, 1.5 * k, p.trace_r);
    b.polyline(&left, 2.4 * k, p.trace_l);
    // The reference lines and their words: full and the dip (the level), or the sides.
    let dash = |b: &mut Brush, yy: f32| {
        let (a, c) = (m.p(x0, 0.0).x, m.p(x1, 0.0).x);
        b.dashed(
            &[pos2(a, yy), pos2(c, yy)],
            k,
            p.chart_line,
            4.0 * k,
            4.0 * k,
        );
    };
    let small = Words::label(9.5, p.chart_dim).caps(0.95);
    if pan {
        dash(b, y_of(1.0));
        dash(b, y_of(0.5));
        dash(b, y_of(0.0));
        let left_word = Src::Key("tremor.top.pan");
        small.put(
            b,
            s,
            m,
            (x + 14.0, top - 6.0),
            200.0,
            Align2::LEFT_CENTER,
            left_word,
        );
        let words = Src::Key("tremor.bottom.pan");
        small.put(
            b,
            s,
            m,
            (x + 14.0, bot + 13.0),
            200.0,
            Align2::LEFT_CENTER,
            words,
        );
    } else {
        let dip = 1.0 - ts.depth;
        dash(b, y_of(1.0));
        dash(b, y_of(dip));
        let full = Src::Key("tremor.top.level");
        small.put(
            b,
            s,
            m,
            (x + 14.0, top - 6.0),
            200.0,
            Align2::LEFT_CENTER,
            full,
        );
        if ts.depth > 0.0 {
            buf.clear();
            if dip <= 0.0005 {
                buf.push_str(frame::tr("tremor.bottom.level"));
            } else {
                let db = 20.0 * cantus_dsp::math::log10(dip);
                let t = frame::tr("face.tremor.dip");
                let (a, c) = t.split_once("{}").unwrap_or((t, ""));
                buf.push_str(a);
                write_db(buf, db);
                buf.push_str(c);
            }
            let yy = bot - (bot - top) * dip + 13.0;
            let yy = yy.min(y + h - 6.0);
            small.put(
                b,
                s,
                m,
                (x + 14.0, yy),
                300.0,
                Align2::LEFT_CENTER,
                Src::Str(buf),
            );
        }
    }
    // The title row: the legend, what is drawn, the rate.
    let (ka, kb) = match ts.mode {
        Mode::Harmonic => ("face.tremor.lows", "face.tremor.highs"),
        _ => ("face.tremor.left", "face.tremor.right"),
    };
    let ty = y + 18.0;
    b.segment(
        m.p(x + 16.0, y + 14.0),
        m.p(x + 30.0, y + 14.0),
        2.4 * k,
        p.trace_l,
        false,
    );
    let legend = Words::new(10.5, p.chart_ink).weight(Weight::Medium);
    let a = legend.put(
        b,
        s,
        m,
        (x + 36.0, ty),
        120.0,
        Align2::LEFT_CENTER,
        Src::Key(ka),
    );
    let bx = if a.is_finite() && a.width() > 0.0 {
        (a.right() - m.p(0.0, 0.0).x) / k + 12.0
    } else {
        x + 76.0
    };
    b.segment(
        m.p(bx, y + 14.0),
        m.p(bx + 14.0, y + 14.0),
        1.6 * k,
        p.trace_r,
        false,
    );
    legend.put(
        b,
        s,
        m,
        (bx + 20.0, ty),
        120.0,
        Align2::LEFT_CENTER,
        Src::Key(kb),
    );
    let title = match ts.mode {
        Mode::Tremolo => "tremor.card.level",
        Mode::Pan => "tremor.card.pan",
        Mode::Harmonic => "tremor.card.halves",
    };
    let tw = Words::label(10.0, p.chart_dim).caps(1.2);
    tw.put(
        b,
        s,
        m,
        (x + w * 0.5, ty),
        420.0,
        Align2::CENTER_CENTER,
        Src::Key(title),
    );
    buf.clear();
    rate_words(host, tel, buf);
    let rw = Words::new(12.0, p.chart_ink).mono();
    rw.put(
        b,
        s,
        m,
        (x + w - 14.0, ty),
        220.0,
        Align2::RIGHT_CENTER,
        Src::Str(buf),
    );
    // Where the unit is now, over both cycles.
    if tel[tel::BLOCKS] > 0.0 {
        let px = m.p(x0 + (x1 - x0) * 0.5 * place as f32, 0.0).x;
        let (a, c) = (m.p(0.0, y + 26.0).y, m.p(0.0, y + h - 6.0).y);
        b.vline(px, a, c, 1.2 * k, p.chart_ink);
        b.polygon(
            &[
                pos2(px - 5.0 * k, c),
                pos2(px + 5.0 * k, c),
                pos2(px, c - 6.0 * k),
            ],
            p.chart_ink,
        );
    }
    if ts.depth == 0.0 {
        let idle = Words::new(12.0, p.chart_ink).strong();
        let at = (x + w * 0.5, (top + bot) * 0.5 + 24.0);
        idle.put(
            b,
            s,
            m,
            at,
            600.0,
            Align2::CENTER_CENTER,
            Src::Key("tremor.idle"),
        );
    }
}

/// A level in dB as the chart writes it: a minus sign, one decimal under 10.
fn write_db(buf: &mut String, db: f32) {
    let mag = db.abs();
    let sign = if db < -0.05 { "\u{2212}" } else { "" };
    let _ = if mag < 10.0 {
        write!(buf, "{sign}{mag:.1}")
    } else {
        write!(buf, "{sign}{mag:.0}")
    };
}

/// The rate in words: Hz, or the note value at the song's tempo.
fn rate_words(host: &dyn FxHost, tel: &[f32; 64], buf: &mut String) {
    let spec = host.spec();
    if spec.get("sync") >= 0.5 {
        let names = &modfx::DIV_NAMES;
        let i = (spec.get("div").round().max(0.0) as usize).min(names.len() - 1);
        let tempo = tel[tel::TEMPO];
        let tempo = if tempo > 0.0 { tempo } else { 120.0 };
        let _ = write!(
            buf,
            "{} \u{b7} {tempo:.0} {}",
            names[i],
            frame::tr("modfx.bpm")
        );
    } else {
        let _ = write!(buf, "{:.2} Hz", spec.get("rate"));
    }
}

/// The engraved plate: its shadow, its face (a champagne brush in the light room), its
/// lit top edge, its screws, the rules between its groups, the jewel and the labels that
/// do not move.
fn plate(b: &mut Brush, s: &Style, m: &Map, p: &TremorInk, tel: &[f32; 64], ts: &TremorSettings) {
    let k = m.k;
    let (px, py, pw, ph) = PLATE;
    let r = m.r(px, py, pw, ph);
    b.rrect(
        r.translate(vec2(0.0, 2.0 * k)),
        m.s(6.0),
        Fill::Solid(with_alpha(p.black, p.shadow_a)),
    );
    b.rrect(r, m.s(6.0), Fill::V(p.plate_t, p.plate));
    if p.light {
        b.rrect_stroke(r, m.s(6.0), 0.8 * k, p.well_edge);
    }
    part::grain_lines(b, r, 3.0 * k, p.white, p.black, p.grain_a);
    b.hline(
        r.left() + m.s(6.0),
        r.right() - m.s(6.0),
        r.top() + m.s(1.5),
        1.2 * k,
        with_alpha(p.plate_hi, p.plate_hi_a),
    );
    for (sx, sy) in [
        (px + 12.0, py + 12.0),
        (px + pw - 12.0, py + 12.0),
        (px + 12.0, py + ph - 12.0),
        (px + pw - 12.0, py + ph - 12.0),
    ] {
        part::screw(b, m.p(sx, sy), 4.0 * k, p.screw, p.white, p.black);
    }
    for sx in [222.0, 808.0] {
        let c = m.p(sx, 0.0).x;
        let (a, z) = (m.p(0.0, py + 24.0).y, m.p(0.0, py + ph - 24.0).y);
        b.vline(c, a, z, k, with_alpha(p.rule, p.rule_a));
    }
    let lab = Words::label(11.0, p.label);
    let mode = Src::Key("fx.tremor.mode");
    lab.put(
        b,
        s,
        m,
        (MODE_C.0, py + 34.0),
        180.0,
        Align2::CENTER_CENTER,
        mode,
    );
    let clock = Src::Key("face.tremor.clock");
    lab.put(
        b,
        s,
        m,
        (844.0, py + 34.0),
        80.0,
        Align2::CENTER_CENTER,
        clock,
    );
    let shape = Src::Key("modfx.p.shape");
    lab.put(
        b,
        s,
        m,
        (930.0, py + 34.0),
        84.0,
        Align2::CENTER_CENTER,
        shape,
    );
    // The pilot jewel beats with the movement: bright at the top of the level.
    let lit = if tel[tel::BLOCKS] > 0.0 {
        let (place, base) = place_at(ts, tel);
        let (l, _) = movement_at(ts, base + place);
        0.25 + 0.75 * (0.5 + 0.5 * l)
    } else {
        1.0
    };
    let jewel = JewelInk {
        glow: p.acc,
        rim: [p.jewel_rim0, p.jewel_rim1],
        hot: p.jewel_hot,
        deep: p.jewel_deep,
    };
    part::jewel(b, m.p(MODE_C.0, py + 162.0), 9.0 * k, lit, &jewel, k);
    let beat = Words::label(9.5, p.dim).caps(0.95);
    let at = (MODE_C.0 + 18.0, py + 166.0);
    beat.put(
        b,
        s,
        m,
        at,
        80.0,
        Align2::LEFT_CENTER,
        Src::Key("face.tremor.beat"),
    );
}

/// Where mode `i`'s name sits: its box on the board and how it is aligned in it.
fn mode_box(i: usize) -> ((f32, f32, f32, f32), Align2) {
    let a = -FRAC_PI_2 + MODE_OFF[i];
    let (sn, cs) = cantus_dsp::math::sin_cos(a);
    let (cx, cy) = (MODE_C.0 + 50.0 * cs, MODE_C.1 + 50.0 * sn);
    let (w, h) = (78.0, 16.0);
    match i {
        0 => ((cx - 8.0 - w, cy - 6.0, w, h), Align2::RIGHT_CENTER),
        1 => ((cx - w * 0.5, cy - 6.0, w, h), Align2::CENTER_CENTER),
        _ => ((cx + 8.0, cy - 6.0, w, h), Align2::LEFT_CENTER),
    }
}

/// The mode on a rotary selector: its three places printed round it, each a key; the knob
/// steps to the next.
#[allow(clippy::too_many_arguments, clippy::needless_range_loop)]
fn modes(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TremorInk,
    ts: &TremorSettings,
    hits: &mut Hits,
) {
    let k = m.k;
    let now = ts.mode as usize;
    let c = m.p(MODE_C.0, MODE_C.1);
    let name = frame::tr("fx.tremor.mode");
    for i in 0..3 {
        let ((x, y, w, h), align) = mode_box(i);
        let r = m.r(x, y, w, h);
        hits.modes[i] = r;
        let resp = ui.interact(r, ui.id().with(("tremor-mode", i)), Sense::click());
        let word = frame::tr(super::MODE_KEYS[i]);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, i == now, word)
        });
        let st = State::of(&resp, false).lit(i == now);
        with_brush(ui.painter(), |b| {
            let a = -FRAC_PI_2 + MODE_OFF[i];
            let col = if i == now { p.acc } else { p.mark };
            b.segment(
                part::at(c, 30.0 * k, a),
                part::at(c, 37.0 * k, a),
                1.6 * k,
                col,
                false,
            );
            let ink = if i == now {
                p.acc_t
            } else if st.hovered {
                p.ink
            } else {
                p.label
            };
            let t = Words::label(9.5, ink).caps(0.6);
            t.put_in(b, s, m.tk, r, align.x(), Src::Key(super::MODE_KEYS[i]));
            if st.focused {
                crate::kit::focus_ring(b, r, m.s(3.0), s);
            }
        });
        let learnt = controls::stepped_offer(ui, s, host, "mode", name, &resp);
        if resp.clicked() && i != now && !learnt {
            host.set("mode", i as f32, None);
        }
        if resp.hovered() {
            let words = frame::tr(super::MODE_WORDS[i]);
            hint::set_text(ui.ctx(), word, words, Caps::NONE);
        }
    }
    // The knob itself: a click steps to the next place.
    let r = Rect::from_center_size(c, egui::Vec2::splat(52.0 * k));
    hits.selector = r;
    let resp = ui.interact(r, ui.id().with("tremor-selector"), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, name));
    let st = State::of(&resp, false);
    with_brush(ui.painter(), |b| {
        let a = -FRAC_PI_2 + MODE_OFF[now];
        let body = if st.hovered {
            [p.selector0, p.selector0]
        } else {
            [p.selector0, p.selector1]
        };
        part::selector(b, c, 24.0 * k, a, body, p.pointer, p.black, k);
        if st.focused {
            let rr = 28.0 * k;
            crate::kit::focus_ring(
                b,
                Rect::from_center_size(c, egui::Vec2::splat(2.0 * rr)),
                rr,
                s,
            );
        }
    });
    let learnt = controls::stepped_offer(ui, s, host, "mode", name, &resp);
    if resp.clicked() && !learnt {
        host.set("mode", ((now + 1) % 3) as f32, None);
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            name,
            frame::tr(super::MODE_WORDS[now]),
            Caps::NONE,
        );
    }
}

/// A dial's inks: the accent's arc, or a dim one when the dial is not used now.
fn dial_ink(p: &TremorInk, dim: bool) -> DialInk {
    DialInk {
        marks: p.mark,
        arc: if dim { p.dim_lit } else { p.acc },
        body: p.dial_body,
        pointer: p.pointer,
        shade: p.black,
        light: p.white,
        shadow: 0.65,
    }
}

/// Where the arc starts: the middle for a parameter whose default is there, else the start.
fn arc_from(default: f32) -> f32 {
    if (default - 0.5).abs() < 0.02 {
        0.5
    } else {
        0.0
    }
}

/// A big dial's well, in its cell.
fn big_value(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.width() / BIG_W;
    Rect::from_min_size(
        pos2(rect.center().x - 35.0 * kk, rect.top() + 124.0 * kk),
        vec2(70.0, 20.0) * kk,
    )
}

/// A rear dial's well, at its cell's right end.
fn rear_value(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.height() / REAR_H;
    Rect::from_min_size(
        pos2(rect.right() - REAR_WELL * kk, rect.top() + 12.0 * kk),
        vec2(REAR_WELL, 20.0) * kk,
    )
}

/// A big dial drawn as the board draws it: its engraved name, the graduated dial, its
/// readout in a sunken well.
#[allow(clippy::too_many_arguments)]
fn big(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    p: &TremorInk,
    m: &Map,
    label: &'static str,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let kk = rect.width() / BIG_W;
    let dim = st.disabled;
    let c = pos2(rect.center().x, rect.top() + 68.0 * kk);
    let lab = Words::label(11.0, if dim { p.dim } else { p.label });
    let top = Rect::from_min_size(rect.min, vec2(rect.width(), 20.0 * kk));
    lab.put_in(b, s, m.tk, top, egui::Align::Center, Src::Key(label));
    let r = BIG_R * kk;
    part::dial(
        b,
        c,
        r,
        kl.value,
        arc_from(kl.default),
        21,
        &dial_ink(p, dim),
        kk,
    );
    if (st.hovered || st.active) && !dim {
        b.circle_stroke(c, r + 0.5 * kk, kk, with_alpha(p.acc, 0.55));
    }
    let well = big_value(rect, s);
    part::well(b, well, 3.0 * kk, p.well, p.well_edge, p.white, kk);
    let ink = Readout {
        value: if dim { p.dim } else { p.ink },
        unit: p.dim,
        size: 12.0,
        unit_size: 10.0,
    };
    bd::readout(b, s, m, well, well.center().x + 3.0 * kk, l.value, &ink);
    bd::marks(b, c, r + 13.0 * kk, s, st, l);
}

/// A rear dial: its name engraved to its left, a small dial, its readout in a well.
#[allow(clippy::too_many_arguments)]
fn small(
    b: &mut Brush,
    rect: Rect,
    s: &Style,
    st: State,
    l: &CellLook<'_>,
    p: &TremorInk,
    m: &Map,
    label: &'static str,
) {
    let Some(kl) = bd::look(l) else {
        return;
    };
    let kk = rect.height() / REAR_H;
    let dim = st.disabled;
    let c = pos2(rect.right() - 92.0 * kk, rect.top() + 22.0 * kk);
    let lab = Words::label(10.5, if dim { p.dim } else { p.label }).caps(1.26);
    let words = Rect::from_min_max(
        pos2(rect.left(), rect.top()),
        pos2(rect.right() - 130.0 * kk, rect.top() + 34.0 * kk),
    );
    lab.put_in(b, s, m.tk, words, egui::Align::Max, Src::Key(label));
    let r = REAR_R * kk;
    part::dial(
        b,
        c,
        r,
        kl.value,
        arc_from(kl.default),
        11,
        &dial_ink(p, dim),
        kk,
    );
    if (st.hovered || st.active) && !dim {
        b.circle_stroke(c, r + 0.5 * kk, kk, with_alpha(p.acc, 0.55));
    }
    let well = rear_value(rect, s);
    part::well(b, well, 3.0 * kk, p.well, p.well_edge, p.white, kk);
    let ink = Readout {
        value: if dim { p.dim } else { p.ink },
        unit: p.dim,
        size: 12.0,
        unit_size: 10.0,
    };
    bd::readout(b, s, m, well, well.left() + 40.0 * kk, l.value, &ink);
    bd::marks(b, c, r + 8.0 * kk, s, st, l);
}

/// The four big dials: speed (the rate, or the note value when synced), intensity, edge
/// (greyed for the smooth shapes) and the stereo phase.
#[allow(clippy::too_many_arguments)]
fn dials(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TremorInk,
    ts: &TremorSettings,
    hits: &mut Hits,
) {
    let synced = modfx::synced(host);
    let (speed, pill): (_, controls::Pill<'_>) = if synced {
        ("div", &modfx::div_pill)
    } else {
        ("rate", &modfx::hz_pill)
    };
    let edge_on = ts.lfo.shape.has_edge();
    let cells: [(&'static str, controls::Pill<'_>, &'static str, bool); 4] = [
        (speed, pill, "face.tremor.speed", true),
        ("depth", &modfx::pct_pill, "face.tremor.depth", true),
        ("edge", &modfx::pct_pill, "modfx.p.edge", edge_on),
        ("spread", &modfx::deg_pill, "modfx.p.spread.short", true),
    ];
    for (i, (key, pill, label, on)) in cells.into_iter().enumerate() {
        let cx = 296.0 + i as f32 * 130.0;
        let r = m.r(cx - BIG_W * 0.5, PLATE.1 + 16.0, BIG_W, BIG_H);
        match i {
            0 => hits.speed = r,
            1 => hits.depth = r,
            2 => hits.edge = r,
            _ => hits.spread = r,
        }
        let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
            big(b, rect, s, st, l, p, m, label);
        };
        let (name, why) = ("modfx.p.edge", "modfx.greyed.edge");
        modfx::region_why(ui, r, on, name, why, |ui| {
            bd::knob(ui, s, host, key, pill, r, big_value, &paint);
        });
    }
}

/// The clock on a rocker: Free over Sync, the pressed half sunk and lit.
fn clock(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TremorInk,
    hits: &mut Hits,
) {
    let k = m.k;
    let synced = modfx::synced(host);
    let r = m.r(818.0, PLATE.1 + 46.0, 52.0, 56.0);
    let halves = with_brush(ui.painter(), |b| {
        part::rocker(
            b,
            r,
            !synced,
            [p.rock_off0, p.rock_off1],
            [p.rock_on0, p.rock_on1],
            p.rock_bg,
            k,
        )
    });
    let name = frame::tr("modfx.p.sync");
    for (i, half) in halves.into_iter().enumerate() {
        hits.clock[i] = half;
        let on = (i == 1) == synced;
        let resp = ui.interact(half, ui.id().with(("tremor-clock", i)), Sense::click());
        let key = if i == 0 {
            "face.tremor.free"
        } else {
            "face.tremor.sync"
        };
        let word = frame::tr(key);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let st = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            let ink = if on {
                p.acc_t
            } else if st.hovered {
                p.label
            } else {
                p.dim
            };
            let t = Words::label(10.5, ink).caps(0.84);
            t.put_in(b, s, m.tk, half, egui::Align::Center, Src::Key(key));
            if st.focused {
                crate::kit::focus_ring(b, half, 3.0 * k, s);
            }
        });
        let learnt = controls::stepped_offer(ui, s, host, "sync", name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set("sync", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), name, frame::tr(key), Caps::NONE);
        }
    }
}

/// The six shapes as keys, two by three; the chosen one sunk and lit.
fn shapes(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TremorInk,
    hits: &mut Hits,
) {
    let k = m.k;
    let now = host.spec().get("shape").round().max(0.0) as usize;
    let name = host
        .spec()
        .kind
        .param("shape")
        .map_or("", |q| frame::tr(q.label_key));
    for (i, shape) in Shape::ALL.into_iter().enumerate() {
        let bx = 892.0 + (i % 2) as f32 * 40.0;
        let by = PLATE.1 + 46.0 + (i / 2) as f32 * 36.0;
        let r = m.r(bx, by, 36.0, 30.0);
        hits.shapes[i] = r;
        let on = i == now;
        let resp = ui.interact(r, ui.id().with(("tremor-shape", i)), Sense::click());
        let word = frame::tr(modfx::SHAPE_KEYS[i]);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let st = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            let radius = 3.0 * k;
            if on {
                b.rrect(r, radius, Fill::Solid(p.btn_on));
                b.rrect_stroke(r, radius, 1.2 * k, p.acc);
            } else {
                b.rrect(r, radius, Fill::V(p.btn0, p.btn1));
                let edge = if st.hovered { p.label } else { p.rock_bg };
                b.rrect_stroke(r, radius, 0.8 * k, edge);
            }
            let glyph = m.r(bx + 7.0, by + 8.0, 22.0, 14.0);
            let ink = if on { p.acc_t } else { p.label };
            modfx::shape_glyph(b, glyph, shape, ink, k * 1.07);
            if st.focused {
                crate::kit::focus_ring(b, r, radius, s);
            }
        });
        let learnt = controls::stepped_offer(ui, s, host, "shape", name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set("shape", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), word, frame::tr("modfx.shape_tip"), Caps::NONE);
        }
    }
}

/// The rear row on the covering: swing (with the song's clock only), the start phase,
/// the crossover (Harmonic only) and the output.
#[allow(clippy::too_many_arguments)]
fn rear(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &TremorInk,
    ts: &TremorSettings,
    hits: &mut Hits,
) {
    let row = m.r(22.0, 530.0, 956.0, 78.0);
    with_brush(ui.painter(), |b| {
        b.rrect(row, m.s(6.0), Fill::Solid(with_alpha(p.rear, p.rear_a)));
    });
    let synced = modfx::synced(host);
    let harmonic = ts.mode == Mode::Harmonic;
    let cells: [(
        &'static str,
        controls::Pill<'_>,
        &'static str,
        bool,
        &'static str,
    ); 4] = [
        (
            "swing",
            &modfx::pct_pill,
            "modfx.p.swing",
            synced,
            "modfx.greyed.swing",
        ),
        ("offset", &modfx::deg_pill, "face.tremor.start", true, ""),
        (
            "xover",
            &modfx::hz_pill,
            "fx.tremor.xover",
            harmonic,
            "tremor.greyed.xover",
        ),
        ("out", &modfx::db_pill, "fx.tremor.out", true, ""),
    ];
    for (i, (key, pill, label, on, why)) in cells.into_iter().enumerate() {
        let cx = 140.0 + i as f32 * 240.0;
        let left = if i == 0 { 30.0 } else { cx - 58.0 - 104.0 };
        let r = m.r(left, 545.0, cx + 72.0 - left, REAR_H);
        match i {
            0 => hits.swing = r,
            1 => hits.start = r,
            2 => hits.xover = r,
            _ => hits.out = r,
        }
        let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
            small(b, rect, s, st, l, p, m, label);
        };
        modfx::region_why(ui, r, on, label, why, |ui| {
            bd::knob(ui, s, host, key, pill, r, rear_value, &paint);
        });
    }
}
