//! Impetus as **two knobs** (round 51, ADR 0190's way; the approved board
//! `docs/round51/faces/impetus-A-aprobada.png`, polished in `impetus-pulido.jpg`): a hit
//! through it on dark glass — in, out and the change between them, from the DSP — the gain
//! over the last seconds beside it, the meters with Output, and below two big chicken heads
//! with their own printed scales, Attack and Sustain, with the Timing and Band cards
//! between them.

use super::super::board::{self as bd, Map, Readout, Words};
use super::super::host::FxHost;
use super::super::modfx::{hz_pill, ms_pill};
use super::super::{controls, dynfx, frame};
use super::{BAND_KEYS, HIT_MS, HIT_POINTS};
use crate::kit::board::{self as part, ChickenInk};
use crate::kit::cell::CellLook;
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::{ImpetusInk, ImpetusPal, IMPETUS_ROOMS};
use crate::kit::skin::textures::{self, Tile};
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_dsp::impetus::{tel, Band, ImpetusSettings, MAX_GAIN_DB};
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense};
use std::fmt::Write as _;

/// Where each control was drawn last frame (tests point at them).
#[derive(Copy, Clone, Debug)]
pub struct Hits {
    pub attack: Rect,
    pub sustain: Rect,
    pub speed: Rect,
    pub length: Rect,
    pub bands: [Rect; 3],
    pub xover: Rect,
    pub out: Rect,
    pub key: Rect,
    pub hit: Rect,
    pub history: Rect,
    /// r51 (ADR 0195): the «Δ Listen to difference» key.
    pub delta: Rect,
    /// The group the Δ key sits in (a test holds the key inside it).
    pub delta_box: Rect,
}

impl Default for Hits {
    fn default() -> Self {
        let n = Rect::NOTHING;
        Hits {
            attack: n,
            sustain: n,
            speed: n,
            length: n,
            bands: [n; 3],
            xover: n,
            out: n,
            key: n,
            hit: n,
            history: n,
            delta: n,
            delta_box: n,
        }
    }
}

/// What the two knobs remember between frames.
#[derive(Debug, Default)]
pub struct Knobs {
    pub hits: Hits,
    buf: String,
}

/// The heroes' cards' top on the board.
const Y0: f32 = 316.0;
/// A small knob's radius (Speed, Length, Crossover, Output: one size).
const SMALL_R: f32 = 24.0;
/// A small knob's cell: its name (16), the knob's ticks 3 under it, the readout 8 under the
/// knob.
const SMALL_H: f32 = 55.0 + 2.0 * SMALL_R;
/// The knob's centre under the cell's top: the name, a gap, its ticks' reach.
const SMALL_C: f32 = 28.0 + SMALL_R;
/// The middle's two cards (polish: the densest part of the five faces given room — each
/// card's controls inside it with a margin, the readouts clear of its foot, the names one
/// step under the card's title).
const TIMING: (f32, f32, f32, f32) = (294.0, Y0, 412.0, 140.0);
const BAND: (f32, f32, f32, f32) = (294.0, Y0 + 148.0, 412.0, 144.0);

/// Everything the two knobs draw and reach, in `body`.
#[allow(clippy::too_many_arguments)]
pub(super) fn body_ui(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    body: Rect,
    tel: &[f32; 64],
    is: &ImpetusSettings,
    live: bool,
) {
    let m = Map::window(body);
    let s = super::super::modfx::body(s).scaled(m.k);
    let p = ImpetusPal::pick(&IMPETUS_ROOMS, &s.t);
    let knobs = &mut st.knobs;
    knobs.hits.hit = m.r(24.0, 56.0, 560.0, 242.0);
    knobs.hits.history = m.r(592.0, 56.0, 236.0, 242.0);
    st.hit_rect = Some(knobs.hits.hit);
    st.display = Some(knobs.hits.history);
    let hit = st.hit.as_ref();
    let history = &st.history;
    with_brush(&ui.painter_at(body), |b| {
        b.rect(b.snap_rect(body), Fill::Solid(p.tolex));
        textures::lay(b, body, Tile::TolexFine, p.speck, 0.3);
        card(b, &m, &p, m.r(14.0, 46.0, 972.0, 262.0));
        glass(b, &m, &p, m.r(24.0, 56.0, 560.0, 242.0));
        if let Some((_, inp, out)) = hit {
            hit_plot(b, &s, &m, &p, is, inp, out, &mut knobs.buf);
        }
        glass(b, &m, &p, m.r(592.0, 56.0, 236.0, 242.0));
        gains(b, &s, &m, &p, history, tel, live, &mut knobs.buf);
        b.vline(
            m.p(838.0, 0.0).x,
            m.p(0.0, 62.0).y,
            m.p(0.0, 292.0).y,
            m.k,
            with_alpha(p.rule, p.rule_a),
        );
        meters(b, &s, &m, &p, tel, live);
        for (cx, key) in [
            (150.0, "impetus.card.attack"),
            (850.0, "impetus.card.sustain"),
        ] {
            card(b, &m, &p, m.r(cx - 136.0, Y0, 272.0, 292.0));
            let w = Words::label(14.0, p.label).caps(2.8);
            w.put(
                b,
                &s,
                &m,
                (cx, Y0 + 30.0),
                240.0,
                Align2::CENTER_CENTER,
                Src::Key(key),
            );
        }
        titled(b, &s, &m, &p, TIMING, "impetus.card.timing");
        titled(b, &s, &m, &p, BAND, "impetus.card.band");
        let w = Words::label(10.0, p.dim).caps(1.0);
        let at = (310.0, BAND.1 + 86.0);
        w.put(
            b,
            &s,
            &m,
            at,
            200.0,
            Align2::LEFT_CENTER,
            Src::Key("impetus.key"),
        );
        b.vline(
            m.p(530.0, 0.0).x,
            m.p(0.0, BAND.1 + 36.0).y,
            m.p(0.0, BAND.1 + BAND.3 - 12.0).y,
            m.k,
            with_alpha(p.rule, p.rule_a),
        );
    });
    let hits = &mut knobs.hits;
    hits.attack = hero(host, ui, &s, &m, &p, "attack", 150.0, true);
    hits.sustain = hero(host, ui, &s, &m, &p, "sustain", 850.0, false);
    hits.speed = small(
        host,
        ui,
        &s,
        &m,
        &p,
        "speed",
        "fx.impetus.speed",
        (430.0, TIMING.1 + 24.0),
        true,
        &ms_pill,
    );
    hits.length = small(
        host,
        ui,
        &s,
        &m,
        &p,
        "length",
        "fx.impetus.length",
        (570.0, TIMING.1 + 24.0),
        true,
        &ms_pill,
    );
    let split = is.band != Band::Full;
    hits.xover = small(
        host,
        ui,
        &s,
        &m,
        &p,
        "xover",
        "fx.impetus.xover",
        (618.0, BAND.1 + 22.0),
        split,
        &hz_pill,
    );
    hits.out = small(
        host,
        ui,
        &s,
        &m,
        &p,
        "out",
        "fx.impetus.out",
        (938.0, 104.0),
        true,
        &db_readout,
    );
    // r51 (ADR 0195): Δ under Output, beside the meters.
    // Inside the top panel (14 … 986) with its inner margin.
    hits.delta_box = m.r(14.0, 46.0, 972.0, 262.0);
    hits.delta = bd::delta_key(
        ui,
        &s,
        host,
        &m,
        (888.0, 232.0, 86.0, 38.0),
        &bd::DeltaInk {
            acc: p.acc,
            on_ink: p.lamp_ink,
            ground: p.btn0,
            ink: p.label,
            edge: p.well_edge,
            white: p.white,
            black: p.black,
        },
        "impetus.delta_tip",
    );
    bands(host, ui, &s, &m, &p, is, hits);
    hits.key = m.r(310.0, BAND.1 + 94.0, 194.0, 26.0);
    let mut c = bd::at(ui, hits.key);
    st.key_field = dynfx::key_source(
        host,
        &mut st.key,
        &mut c,
        &s,
        194.0,
        "impetus.key_own",
        "impetus.key_tip",
        ["impetus.key.own", "impetus.key.sidechain"],
    );
}

/// A level as the output knob reads it: a sign and one decimal, then dB.
fn db_readout(v: f32, b: &mut String) {
    let _ = if v.abs() < 0.05 {
        write!(b, "+0.0 dB")
    } else if v < 0.0 {
        write!(b, "\u{2212}{:.1} dB", -v)
    } else {
        write!(b, "+{v:.1} dB")
    };
}

/// A raised card on the covering.
fn card(b: &mut Brush, m: &Map, p: &ImpetusInk, r: Rect) {
    let k = m.k;
    let radius = 6.0 * k;
    b.rrect(
        r.translate(vec2(0.0, 1.5 * k)),
        radius,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    b.rrect(
        r,
        radius,
        Fill::V(mix(p.card, p.white, 0.04), mix(p.card, p.black, 0.08)),
    );
    b.rrect_stroke(r, radius, k, p.edge);
    b.hline(
        r.left() + radius,
        r.right() - radius,
        r.top() + 0.8 * k,
        0.8 * k,
        with_alpha(p.white, 0.07),
    );
}

/// A card at (`x`, `y`, `w`, `h`) on the board, with a title and the accent's mark before
/// it (no rule under it, as the board: the controls' names sit a step lower and smaller).
#[allow(clippy::too_many_arguments)]
fn titled(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &ImpetusInk,
    (x, y, w, h): (f32, f32, f32, f32),
    key: &'static str,
) {
    let r = m.r(x, y, w, h);
    card(b, m, p, r);
    let k = m.k;
    b.rrect(
        m.r(x + 10.0, y + 11.0, 3.0, 10.0),
        1.2 * k,
        Fill::Solid(p.acc),
    );
    let t = Words::label(11.0, p.ink).caps(1.54);
    t.put(
        b,
        s,
        m,
        (x + 19.0, y + 20.0),
        200.0,
        Align2::LEFT_CENTER,
        Src::Key(key),
    );
}

/// Dark glass (a display, dark in every theme) with a faint sheen.
fn glass(b: &mut Brush, m: &Map, p: &ImpetusInk, r: Rect) {
    let k = m.k;
    b.rrect(r.expand(k), 5.0 * k, Fill::Solid(p.glass_edge));
    b.rrect(r, 4.0 * k, Fill::V(p.glass_t, p.glass_b));
    let (w, h) = (r.width(), r.height());
    b.polygon(
        &[
            r.min + vec2(4.0 * k, 4.0 * k),
            r.min + vec2(w * 0.45, 4.0 * k),
            r.min + vec2(w * 0.30, h - 4.0 * k),
            r.min + vec2(4.0 * k, h - 4.0 * k),
        ],
        with_alpha(p.white, 0.025),
    );
}
/// The milliseconds the hit's picture spans.
const SHOWN_MS: f32 = 300.0;

/// A hit through Impetus at these settings, from the DSP: its envelope in (grey) and out
/// (lime), the lift between them in lime and the let-down in violet, the time under it,
/// and what Attack and Sustain do written where they do it.
#[allow(clippy::too_many_arguments)]
fn hit_plot(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &ImpetusInk,
    is: &ImpetusSettings,
    inp: &[f32],
    out: &[f32],
    buf: &mut String,
) {
    let k = m.k;
    let (x, y, w, h) = (24.0, 56.0, 560.0, 242.0);
    let (base, top) = (y + h - 26.0, y + 34.0);
    let n = ((HIT_POINTS as f32 * SHOWN_MS / HIT_MS) as usize)
        .min(inp.len())
        .min(out.len());
    let gain = |db: f32| cantus_dsp::math::db_to_gain(db.max(-90.0));
    const N: usize = HIT_POINTS;
    // r51 review: the levels come a block at a time and their edge saw-toothed; a short
    // follower (quick up, slower down), the same on both, draws them as the ear hears them.
    let mut gin = [0.0f32; N];
    let mut gout = [0.0f32; N];
    let (mut fi, mut fo) = (gain(inp[0]), gain(out[0]));
    let follow = |f: f32, v: f32| f + (v - f) * if v > f { 0.7 } else { 0.22 };
    for i in 0..n {
        fi = follow(fi, gain(inp[i]));
        fo = follow(fo, gain(out[i]));
        (gin[i], gout[i]) = (fi, fo);
    }
    // Polish: the scale holds the louder of the two drawn hits with room for its words above
    // it, so a big Attack reaches near the top instead of flattened against it or sunk low.
    let peak = gin[..n]
        .iter()
        .chain(gout[..n].iter())
        .fold(1e-6f32, |a, &v| a.max(v));
    let full = peak * 1.12;
    let xt = |i: usize| x + 30.0 + (w - 44.0) * i as f32 / (n.max(2) - 1) as f32;
    let yv = |v: f32| base - (base - top) * (v / full).min(1.0);
    b.hline(
        m.p(x + 30.0, 0.0).x,
        m.p(x + w - 14.0, 0.0).x,
        m.p(0.0, base).y,
        k,
        p.grid,
    );
    for j in 1..4 {
        let yy = m.p(0.0, base - (base - top) * j as f32 * 0.25).y;
        b.hline(
            m.p(x + 30.0, 0.0).x,
            m.p(x + w - 14.0, 0.0).x,
            yy,
            k,
            p.grid,
        );
    }
    let mut pin = [Pos2::ZERO; N];
    let mut pout = [Pos2::ZERO; N];
    for i in 0..n {
        pin[i] = m.p(xt(i), yv(gin[i]));
        pout[i] = m.p(xt(i), yv(gout[i]));
    }
    for i in 1..n {
        let (a, c) = (&pin[i - 1..=i], &pout[i - 1..=i]);
        if pout[i].y <= pin[i].y {
            b.between(c, a, with_alpha(p.acc_d, 0.35));
        } else {
            b.between(a, c, with_alpha(p.sus_d, 0.30));
        }
    }
    b.polyline(&pin[..n], 1.3 * k, with_alpha(p.hit_in, 0.9));
    b.polyline(&pout[..n], 2.0 * k, p.acc_d);
    // The time under it.
    let t = Words::new(9.5, p.g_dim).mono();
    t.put(
        b,
        s,
        m,
        (x + 30.0, base + 16.0),
        20.0,
        Align2::LEFT_CENTER,
        Src::Str("0"),
    );
    for ms in [50u32, 100, 150, 200, 250] {
        buf.clear();
        let _ = write!(buf, "{ms} ms");
        let i = (ms as f32 / SHOWN_MS * (n.max(2) - 1) as f32) as usize;
        t.put(
            b,
            s,
            m,
            (xt(i), base + 16.0),
            60.0,
            Align2::CENTER_CENTER,
            Src::Str(buf),
        );
    }
    // The header and the legend.
    let head = Words::label(10.0, p.g_dim).caps(1.2);
    head.put(
        b,
        s,
        m,
        (36.0, 74.0),
        300.0,
        Align2::LEFT_CENTER,
        Src::Key("face.impetus.hit"),
    );
    // r51 (ADR 0195): Δ on, the plot says what is heard.
    if is.delta {
        bd::delta_badge(
            b,
            s,
            m,
            (576.0, 88.0),
            200.0,
            mix(p.acc_d, p.black, 0.8),
            p.acc_d,
            mix(p.acc_d, p.white, 0.75),
            "face.impetus.delta_badge",
        );
    }
    let words = Words::new(10.5, p.g_label).weight(Weight::Medium);
    let mut lx = 372.0;
    for (i, key) in ["face.impetus.in", "face.impetus.out", "face.impetus.change"]
        .into_iter()
        .enumerate()
    {
        match i {
            0 => b.segment(
                m.p(lx, 70.0),
                m.p(lx + 16.0, 70.0),
                1.3 * k,
                p.hit_in,
                false,
            ),
            1 => b.segment(m.p(lx, 70.0), m.p(lx + 16.0, 70.0), 2.0 * k, p.acc_d, false),
            _ => b.rrect(
                m.r(lx, 65.0, 12.0, 10.0),
                k,
                Fill::Solid(with_alpha(p.sus_d, 0.5)),
            ),
        }
        let r = words.put(
            b,
            s,
            m,
            (lx + 20.0, 74.0),
            80.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        lx = (r.right() - m.p(0.0, 0.0).x) / k + 12.0;
    }
    // What the two knobs do, where they do it.
    let say = |buf: &mut String, key: &'static str, v: f32| {
        buf.clear();
        buf.push_str(frame::tr(key));
        buf.push(' ');
        dynfx::signed_pct(v, buf);
    };
    let pk = (0..n)
        .max_by(|&a, &c| out[a].total_cmp(&out[c]))
        .unwrap_or(0);
    // The words sit over the highest of the two drawn lines under them (ADR 0175: no line
    // crosses a word), in board points.
    let o = m.p(0.0, 0.0).y;
    let highest = |from: usize, to: usize| {
        (from.min(n)..to.min(n)).fold(base, |a, i| a.min((pin[i].y.min(pout[i].y) - o) / k))
    };
    let per = (n.max(2) - 1) as f32 / (w - 44.0);
    if is.attack.abs() > 0.005 {
        say(buf, "fx.impetus.attack", is.attack);
        let span = (90.0 * per) as usize;
        let (px, py) = (xt(pk) + 8.0, highest(pk, pk + span + 1) - 10.0);
        let w = Words::label(10.0, p.acc_d).caps(0.6);
        w.put(b, s, m, (px, py), 200.0, Align2::LEFT_CENTER, Src::Str(buf));
    }
    if is.sustain.abs() > 0.005 {
        say(buf, "fx.impetus.sustain", is.sustain);
        let i = (((130.0 / SHOWN_MS) * (n.max(2) - 1) as f32) as usize).min(n.saturating_sub(1));
        let half = (48.0 * per) as usize;
        let (tx, ty) = (
            xt(i),
            highest(i.saturating_sub(half), i + half + 1) - 12.0,
        );
        let w = Words::label(10.0, p.sus_d).caps(0.6);
        w.put(
            b,
            s,
            m,
            (tx, ty),
            220.0,
            Align2::CENTER_CENTER,
            Src::Str(buf),
        );
    }
}

/// The gain over the last seconds: lifts up from the middle line in lime, cuts down in
/// violet, the input's level faint behind them; the extremes now in numbers.
#[allow(clippy::too_many_arguments)]
fn gains(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &ImpetusInk,
    history: &dynfx::ColumnHistory,
    tel: &[f32; 64],
    live: bool,
    buf: &mut String,
) {
    let k = m.k;
    let (x, y, w, h) = (604.0, 66.0, 212.0, 220.0);
    let mid = y + h / 2.0;
    let half = h / 2.0 - 30.0;
    b.hline(
        m.p(x + 22.0, 0.0).x,
        m.p(x + w, 0.0).x,
        m.p(0.0, mid).y,
        k,
        p.grid,
    );
    // r51 review: a bar per column was a dense grey comb. The input is a thin low envelope
    // above the line; the gain two clean shapes on it: the attack's lift up in lime, the
    // sustain's cut down in violet, a hit at a glance.
    const COLS: usize = 320;
    let cap = history.capacity().clamp(1, COLS);
    let step = (w - 30.0) / cap as f32;
    let n = history.len().min(cap);
    let skip = cap - n;
    let mut inp = [Pos2::ZERO; COLS];
    let mut up = [Pos2::ZERO; COLS];
    let mut down = [Pos2::ZERO; COLS];
    for (i, c) in history.iter().skip(history.len() - n).enumerate() {
        let bx = m.p(x + 26.0 + (skip + i) as f32 * step, 0.0).x;
        let lvl = ((cantus_dsp::dynfx_follow::to_db(c[0]) + 60.0) / 60.0).clamp(0.0, 1.0);
        let lift = (c[1].max(0.0) / MAX_GAIN_DB).min(1.0) * half;
        let cut = ((-c[2]).max(0.0) / MAX_GAIN_DB).min(1.0) * half;
        inp[i] = pos2(bx, m.p(0.0, mid - half * lvl).y);
        up[i] = pos2(bx, m.p(0.0, mid - lift).y);
        down[i] = pos2(bx, m.p(0.0, mid + cut).y);
    }
    if n > 1 {
        let base = m.p(0.0, mid).y;
        b.area(&inp[..n], base, with_alpha(p.hit_in, 0.06));
        b.polyline(&inp[..n], k, with_alpha(p.hit_in, 0.4));
        b.area(&up[..n], base, with_alpha(p.acc_d, 0.75));
        b.polyline(&up[..n], 1.2 * k, p.acc_d);
        b.area(&down[..n], base, with_alpha(p.sus_d, 0.6));
        b.polyline(&down[..n], 1.2 * k, p.sus_d);
    }
    let head = Words::label(9.5, p.g_dim).caps(0.76);
    head.put(
        b,
        s,
        m,
        (x, y + 10.0),
        120.0,
        Align2::LEFT_CENTER,
        Src::Key("impetus.card.history"),
    );
    // The lift and the cut, each its own word around a set-apart slash (r51 review: one
    // mono string set the slash against the first number).
    let v = Words::new(10.5, p.g_ink).mono();
    if live {
        buf.clear();
        let _ = write!(buf, "\u{2212}{:.1} dB", tel[tel::GAIN_MIN].max(0.0));
        let cut = v.put(
            b,
            s,
            m,
            (x + w, y + 10.0),
            70.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
        let left = (cut.left() - m.p(0.0, 0.0).x) / m.k;
        v.put(
            b,
            s,
            m,
            (left - 6.0, y + 10.0),
            10.0,
            Align2::RIGHT_CENTER,
            Src::Str("/"),
        );
        buf.clear();
        let _ = write!(buf, "+{:.1}", tel[tel::GAIN_MAX].max(0.0));
        v.put(
            b,
            s,
            m,
            (left - 20.0, y + 10.0),
            40.0,
            Align2::RIGHT_CENTER,
            Src::Str(buf),
        );
    } else {
        v.put(
            b,
            s,
            m,
            (x + w, y + 10.0),
            40.0,
            Align2::RIGHT_CENTER,
            Src::Str("\u{2014}"),
        );
    }
    let axis = Words::new(9.5, p.g_dim).mono();
    buf.clear();
    let _ = write!(buf, "+{MAX_GAIN_DB:.0}");
    axis.put(
        b,
        s,
        m,
        (x, mid - half + 4.0),
        22.0,
        Align2::LEFT_CENTER,
        Src::Str(buf),
    );
    axis.put(
        b,
        s,
        m,
        (x, mid + 4.0),
        22.0,
        Align2::LEFT_CENTER,
        Src::Str("0"),
    );
    buf.clear();
    let _ = write!(buf, "\u{2212}{MAX_GAIN_DB:.0}");
    axis.put(
        b,
        s,
        m,
        (x, mid + half + 4.0),
        22.0,
        Align2::LEFT_CENTER,
        Src::Str(buf),
    );
}

/// A thin segment meter: lime, then amber near the top and red at it.
#[allow(clippy::too_many_arguments)]
fn meter(b: &mut Brush, s: &Style, m: &Map, p: &ImpetusInk, x: f32, level: f32, key: &'static str) {
    let k = m.k;
    let r = m.r(x, 70.0, 14.0, 200.0);
    part::meter(
        b,
        r,
        level,
        28,
        4,
        p.acc_d,
        p.amber,
        p.meter_off,
        p.meter_bg,
        k,
    );
    if level >= 0.999 {
        let step = r.height() / 28.0;
        let top = Rect::from_min_size(
            pos2(r.left() + 1.5 * k, r.top() + k),
            vec2(r.width() - 3.0 * k, step - 2.0 * k),
        );
        b.rrect(top, 0.6 * k, Fill::Solid(p.red));
    }
    let w = Words::label(9.5, p.label).caps(0.4);
    w.put(
        b,
        s,
        m,
        (x + 7.0, 284.0),
        34.0,
        Align2::CENTER_CENTER,
        Src::Key(key),
    );
}

/// The input's and the output's meters.
fn meters(b: &mut Brush, s: &Style, m: &Map, p: &ImpetusInk, tel: &[f32; 64], live: bool) {
    let fill = |db: f32| {
        if live {
            ((db + 48.0) / 48.0).clamp(0.0, 1.0)
        } else {
            0.0
        }
    };
    meter(
        b,
        s,
        m,
        p,
        845.0,
        fill(tel[tel::IN_PEAK]),
        "face.impetus.m_in",
    );
    meter(
        b,
        s,
        m,
        p,
        873.0,
        fill(tel[tel::OUT_PEAK]),
        "face.impetus.m_out",
    );
}

/// The chicken heads' inks.
fn chicken_ink(p: &ImpetusInk, dim: bool) -> ChickenInk {
    ChickenInk {
        scale: if dim { p.scale_dim } else { p.scale },
        up: p.acc,
        down: p.sus,
        skirt: [p.skirt0, p.skirt1, p.skirt2],
        head: [p.head0, p.head1, p.head2],
        line: p.head_line,
        shade: p.black,
        light: p.white,
    }
}

/// A hero's well, in its cell.
fn hero_value(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.width() / 220.0;
    Rect::from_min_size(
        pos2(rect.center().x - 56.0 * kk, rect.top() + 186.0 * kk),
        vec2(112.0, 32.0) * kk,
    )
}

/// A hero: the big chicken head over its printed scale (−100 to +100), its value large in
/// a well under it, lime for Attack and violet for Sustain.
#[allow(clippy::too_many_arguments)]
fn hero(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ImpetusInk,
    key: &'static str,
    cx: f32,
    attack: bool,
) -> Rect {
    let rect = m.r(cx - 110.0, Y0 + 50.0, 220.0, 230.0);
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        let Some(kl) = bd::look(l) else {
            return;
        };
        let kk = rect.width() / 220.0;
        let c = pos2(rect.center().x, rect.top() + 92.0 * kk);
        let r = 66.0 * kk;
        let ink = chicken_ink(p, st.disabled);
        part::chicken(b, c, r, kl.value, 21, true, &ink, kk);
        let nums = Words::new(10.0, ink.scale).mono();
        for (i, word) in ["\u{2212}100", "\u{2212}50", "0", "+50", "+100"]
            .into_iter()
            .enumerate()
        {
            let at = part::at(c, r + 24.0 * kk, part::ang(i as f32 / 4.0));
            let box_ = Rect::from_center_size(at, vec2(40.0, 16.0) * kk);
            nums.put_in(b, s, m.tk, box_, egui::Align::Center, Src::Str(word));
        }
        if st.hovered || st.active {
            b.circle_stroke(
                c,
                r * 0.62 + kk,
                kk,
                with_alpha(if attack { p.acc } else { p.sus }, 0.7),
            );
        }
        let well = hero_value(rect, s);
        part::well(b, well, 5.0 * kk, p.well, p.well_edge, p.white, kk);
        let col = if attack { p.acc_t } else { p.sus_t };
        let v = Words::new(20.0, col).mono();
        v.put_in(b, s, m.tk, well, egui::Align::Center, Src::Str(l.value));
        bd::marks(b, c, r + 6.0 * kk, s, st, l);
    };
    bd::knob(
        ui,
        s,
        host,
        key,
        &dynfx::signed_pct,
        rect,
        hero_value,
        &paint,
    );
    rect
}

/// A small knob's well, at its cell's foot.
fn small_value(rect: Rect, _s: &Style) -> Rect {
    let kk = rect.width() / 100.0;
    Rect::from_min_size(
        pos2(rect.center().x - 31.0 * kk, rect.bottom() - 19.0 * kk),
        vec2(62.0, 19.0) * kk,
    )
}

/// A small chicken head with its name over it and its readout under it; greyed, with a
/// word on why, when `on` is false.
#[allow(clippy::too_many_arguments)]
fn small(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ImpetusInk,
    key: &'static str,
    label: &'static str,
    (cx, top): (f32, f32),
    on: bool,
    pill: controls::Pill<'_>,
) -> Rect {
    let rect = m.r(cx - 50.0, top, 100.0, SMALL_H);
    let paint = |b: &mut Brush, rect: Rect, s: &Style, st: State, l: &CellLook<'_>| {
        let Some(kl) = bd::look(l) else {
            return;
        };
        let kk = rect.width() / 100.0;
        let dim = st.disabled;
        let t = Rect::from_min_size(rect.min, vec2(rect.width(), 16.0 * kk));
        let w = Words::label(10.0, if dim { p.dim } else { p.label }).caps(1.2);
        w.put_in(b, s, m.tk, t, egui::Align::Center, Src::Key(label));
        let c = pos2(rect.center().x, rect.top() + SMALL_C * kk);
        part::chicken(
            b,
            c,
            SMALL_R * kk,
            kl.value,
            11,
            false,
            &chicken_ink(p, dim),
            kk,
        );
        if (st.hovered || st.active) && !dim {
            b.circle_stroke(c, SMALL_R * 0.62 * kk + kk, kk, with_alpha(p.acc, 0.7));
        }
        let well = small_value(rect, s);
        part::well(b, well, 3.0 * kk, p.well, p.well_edge, p.white, kk);
        let ink = Readout {
            value: if dim { p.dim } else { p.ink },
            unit: p.dim,
            size: 11.5,
            unit_size: 9.5,
        };
        bd::readout(b, s, m, well, well.center().x + 3.0 * kk, l.value, &ink);
        bd::marks(b, c, (SMALL_R + 9.0) * kk, s, st, l);
    };
    super::super::modfx::region_why(ui, rect, on, label, "impetus.xover.idle", |ui| {
        bd::knob(ui, s, host, key, pill, rect, small_value, &paint);
    });
    rect
}

/// The band as three lamp keys: Full, Highs, Lows.
#[allow(clippy::too_many_arguments, clippy::needless_range_loop)]
fn bands(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &ImpetusInk,
    is: &ImpetusSettings,
    hits: &mut Hits,
) {
    let k = m.k;
    let now = is.band as usize;
    let name = frame::tr("fx.impetus.band");
    for i in 0..3 {
        let r = m.r(310.0 + i as f32 * 66.0, BAND.1 + 32.0, 62.0, 28.0);
        hits.bands[i] = r;
        let on = i == now;
        let resp = ui.interact(r, ui.id().with(("impetus-band", i)), Sense::click());
        let word = frame::tr(BAND_KEYS[i]);
        resp.widget_info(|| {
            egui::WidgetInfo::selected(egui::WidgetType::RadioButton, true, on, word)
        });
        let st = State::of(&resp, false).lit(on);
        with_brush(ui.painter(), |b| {
            let radius = 4.0 * k;
            if on {
                b.rrect(
                    r,
                    radius,
                    Fill::V(mix(p.acc_d, p.white, 0.15), mix(p.acc_d, p.black, 0.18)),
                );
            } else {
                let top = if st.hovered {
                    mix(p.btn0, p.white, 0.06)
                } else {
                    p.btn0
                };
                b.rrect(r, radius, Fill::V(top, p.btn1));
            }
            b.rrect_stroke(r, radius, 0.8 * k, p.black);
            let ink = if on { p.lamp_ink } else { p.label };
            let w = Words::new(11.0, ink).strong();
            w.put_in(b, s, m.tk, r, egui::Align::Center, Src::Key(BAND_KEYS[i]));
            if st.focused {
                crate::kit::focus_ring(b, r, radius, s);
            }
        });
        let learnt = controls::stepped_offer(ui, s, host, "band", name, &resp);
        if resp.clicked() && !on && !learnt {
            host.set("band", i as f32, None);
        }
        if resp.hovered() {
            hint::set_text(ui.ctx(), name, word, Caps::NONE);
        }
    }
}
