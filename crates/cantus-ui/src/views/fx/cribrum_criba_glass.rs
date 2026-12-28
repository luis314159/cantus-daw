//! The sieve's glass (`cribrum_criba.rs`): *what passes*. The music's spectrum as bars on the
//! response's own scale (30 dB up), lit to what comes out and dim to what went in — so what
//! the filters hold back is as tall as the curve's fall — under the response as heard now
//! (filled) and as set (dashed, while it moves), filter B's own response faint; each
//! filter's handle on the heard curve (dragged: across for the cutoff, up and down for the
//! resonance; double-clicked: both back). Over it the movers' rows: the reach each gives
//! filter A's cutoff from where it is set, where it has it now, the sum the brighter row with
//! a thread down to A's handle.

use super::super::board::Map;
use super::super::controls;
use super::super::frame;
use super::super::host::FxHost;
use super::criba::{
    cond, glass, mono, sans, strong, text_w, value, Hits, F_HI, F_LO, GLASS, PX0, PX1, PY0, PY1,
    ROW_STEP, ROW_Y,
};
use super::{display, movement, State};
use crate::kit::color::{ensure_contrast_all, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::CribrumInk;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, Style};
use cantus_dsp::cribrum::filter::{effective, formants, Mode, Voice};
use cantus_dsp::cribrum::{response, t, CribrumSettings};
use cantus_dsp::modfx_clock::tel;
use egui::{pos2, vec2, Align2, Pos2, Rect, Sense};

/// The bars stand this far up the response's scale from their level in dBFS.
const LIFT_DB: f32 = 30.0;
/// The response's scale at rest: its top and its foot, dB.
const DTOP: f32 = 18.0;
const DBOT: f32 = -36.0;
/// Points on a response.
const N: usize = 241;
/// How near a handle the pointer must be to take it, points at 100 %.
const NEAR: f32 = 14.0;

/// A handle being dragged: which filter, its cutoff and resonance then, the frequency under
/// the pointer then and the pointer's height.
#[derive(Copy, Clone, Debug)]
pub struct Grab {
    filter: usize,
    cut0: f32,
    hz0: f32,
    res0: f32,
    y0: f32,
}

/// The plot's mapping on screen.
#[derive(Copy, Clone, Debug)]
struct Plot {
    r: Rect,
    dtop: f32,
}

impl Plot {
    fn x(&self, hz: f32) -> f32 {
        let u = (hz.clamp(F_LO, F_HI) / F_LO).ln() / (F_HI / F_LO).ln();
        self.r.left() + self.r.width() * u
    }

    fn hz(&self, x: f32) -> f32 {
        let u = ((x - self.r.left()) / self.r.width()).clamp(0.0, 1.0);
        F_LO * (F_HI / F_LO).powf(u)
    }

    fn y(&self, db: f32) -> f32 {
        let v = (self.dtop - db) / (self.dtop - DBOT);
        self.r.top() + self.r.height() * v.clamp(0.0, 1.0)
    }
}

fn freq(j: usize) -> f32 {
    F_LO * (F_HI / F_LO).powf(j as f32 / (N - 1) as f32)
}

/// The two filters in chain at `hz`, dB.
fn chain(cs: &CribrumSettings, v: &[Voice; 2], hz: f32, sr: f32) -> f32 {
    response::chain_db(&v[0], cs.b_on.then_some(&v[1]), cs.parallel, hz, sr)
}

/// Where filter `f`'s handle stands across: its cutoff (a voice: its first formant).
fn handle_hz(v: &Voice) -> f32 {
    let (mode, _) = effective(v.model, v.mode, v.slope24);
    if mode == Mode::Vowel {
        formants(v.vowel, v.cut, v.res)[0].0
    } else {
        v.cut
    }
}

/// The handles of the filters shown, on the heard response.
fn handles(cs: &CribrumSettings, vs: &[Voice; 2], plot: Plot, sr: f32) -> [Option<Pos2>; 2] {
    std::array::from_fn(|f| {
        (f == 0 || cs.b_on).then(|| {
            let hz = handle_hz(&vs[f]);
            pos2(plot.x(hz), plot.y(chain(cs, vs, hz, sr)))
        })
    })
}

/// The handle nearest `p` within reach.
fn nearest(hs: &[Option<Pos2>; 2], p: Pos2, k: f32) -> Option<usize> {
    (0..2)
        .filter_map(|f| hs[f].map(|h| (f, h.distance(p))))
        .filter(|(_, d)| *d <= NEAR * k)
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(f, _)| f)
}

/// The scale's top for `cs` heard as `vs` and set: 18 dB, or higher so no resonance runs
/// off the glass (a step of 6 at a time, the grid's).
fn scale_top(cs: &CribrumSettings, vs: &[Voice; 2], set: &[Voice; 2], sr: f32) -> f32 {
    let mut peak = f32::MIN;
    for j in (0..N).step_by(2) {
        let hz = freq(j);
        peak = peak.max(chain(cs, vs, hz, sr)).max(chain(cs, set, hz, sr));
        if cs.b_on {
            let one =
                |v: &Voice| (20.0 * response::response(v, hz, sr).abs().max(1e-6).log10()) as f32;
            peak = peak.max(one(&vs[1]));
        }
    }
    DTOP.max(((peak + 3.0) / 6.0).ceil() * 6.0).min(48.0)
}

/// The glass: its gestures, then everything on it.
#[allow(clippy::too_many_arguments)]
pub(super) fn show(
    host: &mut dyn FxHost,
    st: &mut State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &CribrumInk,
    tl: &[f32; 64],
    hits: &mut Hits,
) {
    let k = m.k;
    let sr = host.sample_rate();
    let (gx, gy, gw, gh) = GLASS;
    hits.glass = m.r(gx, gy, gw, gh);
    let r = m.r(PX0, PY0, PX1 - PX0, PY1 - PY0);
    let live = display::live(tl);
    // The gestures, on the handles as drawn last frame's way.
    let cs = cantus_engine::fx::cribrum::settings(host.spec());
    let vs = display::voices(&cs, tl, live);
    let set = display::voices(&cs, tl, false);
    let plot = Plot {
        r,
        dtop: scale_top(&cs, &vs, &set, sr),
    };
    let hs = handles(&cs, &vs, plot, sr);
    let resp = ui.interact(
        r.expand(10.0 * k),
        ui.id().with("criba-glass"),
        Sense::click_and_drag(),
    );
    if resp.drag_started() {
        let origin = ui.input(|i| i.pointer.press_origin());
        if let Some(at) = origin.or(resp.interact_pointer_pos()) {
            if let Some(f) = nearest(&hs, at, k) {
                let fp = if f == 0 { cs.a } else { cs.b };
                st.filter = f;
                st.criba.grab = Some(Grab {
                    filter: f,
                    cut0: fp.cut,
                    hz0: plot.hz(at.x),
                    res0: fp.res,
                    y0: at.y,
                });
            }
        }
    }
    if let (Some(g), Some(at), true) = (st.criba.grab, resp.interact_pointer_pos(), resp.dragged())
    {
        let keys = super::FILTER_KEYS[g.filter];
        let fine = ui.input(|i| i.modifiers.shift);
        let ratio = plot.hz(at.x) / g.hz0.max(1.0);
        let cut = (g.cut0 * if fine { ratio.powf(0.25) } else { ratio }).clamp(F_LO, F_HI);
        let span = if fine { 4.0 } else { 1.25 };
        let res = (g.res0 + (g.y0 - at.y) / r.height() / span).clamp(0.0, 1.0);
        host.set(keys[3], cut, Some("cribrum.handle"));
        host.set(keys[4], res, Some("cribrum.handle"));
    }
    if resp.drag_stopped() && st.criba.grab.take().is_some() {
        host.end_gesture();
    }
    if let Some(f) = resp
        .interact_pointer_pos()
        .and_then(|at| nearest(&hs, at, k))
    {
        if resp.clicked() {
            st.filter = f;
        }
        if resp.double_clicked() {
            let keys = super::FILTER_KEYS[f];
            host.apply(
                &[(keys[3], None), (keys[4], None)],
                "cmd.cribrum_handle_reset",
                None,
            );
        }
    }
    if resp.hovered() && st.criba.grab.is_none() {
        hint::set_text(
            ui.ctx(),
            frame::tr("cribrum.display_tip"),
            frame::tr("cribrum.display_how"),
            Caps::NONE,
        );
    }
    // What is drawn is what is now set (a gesture above may have moved it).
    let cs = cantus_engine::fx::cribrum::settings(host.spec());
    let vs = display::voices(&cs, tl, live);
    let set = display::voices(&cs, tl, false);
    let plot = Plot {
        r,
        dtop: scale_top(&cs, &vs, &set, sr),
    };
    let hs = handles(&cs, &vs, plot, sr);
    hits.plot = r;
    hits.dtop = plot.dtop;
    hits.dbot = DBOT;
    hits.handles = [
        hs[0].unwrap_or(Pos2::ZERO),
        hs[1].unwrap_or(pos2(-1e4, -1e4)),
    ];
    let bars = st.view.analysed.is_some();
    let hover = resp.hover_pos().and_then(|at| nearest(&hs, at, k));
    let held = st.criba.grab.map(|g| g.filter);
    with_brush(
        &ui.painter_at(m.r(gx - 6.0, gy - 6.0, gw + 12.0, gh + 12.0)),
        |b| {
            glass(b, m, p, (gx, gy, gw, gh), 4.0, 4.0);
            grid(b, s, m, p, plot);
            corner_words(b, s, m, p, &cs, &vs);
            if bars {
                spectrum(b, plot, &st.view, p);
            }
            curves(b, s, m, p, plot, &cs, &vs, &set, sr, live);
            if bars {
                key_of_bars(b, s, m, p, plot);
            }
            for (f, h) in hs.iter().enumerate() {
                let Some(h) = *h else { continue };
                let col = if f == 0 { p.cyan } else { p.amber };
                if hover == Some(f) || held == Some(f) {
                    b.circle_stroke(h, 10.5 * k, k, with_alpha(col, 0.5));
                }
                b.circle(h, 7.0 * k, Fill::Solid(p.glass));
                b.circle_stroke(h, 7.0 * k, 2.2 * k, col);
                // Its letter over it, its baseline 12 points up (the board's).
                let letter = if f == 0 { "A" } else { "B" };
                let at = pos2(h.x, h.y - (12.0 + 11.5 * 0.36) * k);
                // On a patch of glass: the 0 dB line or a curve under it would cross it.
                b.rrect(
                    Rect::from_center_size(at, vec2(12.0, 12.0) * k),
                    2.0 * k,
                    Fill::Solid(with_alpha(p.glass, 0.92)),
                );
                strong(11.5, col).put_in(
                    b,
                    s,
                    m.tk,
                    Rect::from_center_size(at, vec2(20.0, 11.5 * 1.7) * k),
                    egui::Align::Center,
                    Src::Str(letter),
                );
            }
        },
    );
    let mut buf = std::mem::take(&mut st.criba.buf);
    let mut now = st.criba.now;
    now.moved = live;
    now.bars = bars;
    now.a_cut = if live { tl[t::CUT_A_L] } else { cs.a.cut };
    with_brush(
        &ui.painter_at(m.r(gx - 6.0, gy - 6.0, gw + 12.0, gh + 12.0)),
        |b| {
            reach_rows(
                b, s, m, p, plot, st.source, &cs, tl, live, hs[0], &mut buf, &mut now,
            );
        },
    );
    st.criba.buf = buf;
    st.criba.now = now;
}

/// The plot's grid: the decibels every 12 (0 brighter), the decades' and their halves'
/// frequencies, their numbers outside it; the scale's unit on its top number.
fn grid(b: &mut Brush, s: &Style, m: &Map, p: &CribrumInk, plot: Plot) {
    let k = m.k;
    let r = plot.r;
    let mut lines: Vec<f32> = Vec::new();
    let mut d = 12.0 * (plot.dtop / 12.0).floor();
    while d >= -24.0 {
        if d <= plot.dtop - 2.0 {
            lines.push(d);
        }
        d -= 12.0;
    }
    let left = m.p(PX0 - 8.0, 0.0).x;
    for (i, d) in lines.iter().enumerate() {
        let y = plot.y(*d);
        b.hline(
            r.left(),
            r.right(),
            y,
            k,
            if *d == 0.0 { p.pgrid_hi } else { p.pgrid },
        );
        let mut word = String::new();
        if *d > 0.0 {
            word.push('+');
        }
        super::criba::signed(*d, 0, &mut word);
        if i == 0 {
            word.push_str(" dB");
        }
        let by = (y - m.p(0.0, 0.0).y) / k + 4.0;
        value(
            b,
            s,
            m,
            ((left - m.p(0.0, 0.0).x) / k, by),
            &word,
            11.0,
            (p.p_dim, p.p_dim),
            egui::Align::Max,
        );
    }
    let foot = GLASS.1 + GLASS.3 - 9.0;
    for (hz, word) in [
        (50.0f32, "50"),
        (100.0, "100"),
        (200.0, "200"),
        (500.0, "500"),
        (1_000.0, "1k"),
        (2_000.0, "2k"),
        (5_000.0, "5k"),
        (10_000.0, "10k"),
    ] {
        let x = plot.x(hz);
        b.vline(x, r.top() - 4.0 * k, r.bottom(), k, p.pgrid);
        let bx = (x - m.p(0.0, 0.0).x) / k;
        mono(11.0, p.p_dim).put(
            b,
            s,
            m,
            (bx, foot),
            40.0,
            Align2::CENTER_CENTER,
            Src::Str(word),
        );
    }
    sans(11.0, p.p_dim).put(
        b,
        s,
        m,
        (PX1, foot),
        30.0,
        Align2::RIGHT_CENTER,
        Src::Str("Hz"),
    );
}

/// Filter `f`'s words as heard: its model, its response (and slope), its cutoff (a voice:
/// its vowel), its resonance.
fn filter_words(cs: &CribrumSettings, v: &Voice, f: usize, out: &mut String) {
    let fp = if f == 0 { &cs.a } else { &cs.b };
    let (mode, s24) = effective(fp.model, fp.mode, fp.slope24);
    out.push_str(frame::tr(super::MODEL_SHORT[super::model_index(fp.model)]));
    out.push_str(" \u{b7} ");
    out.push_str(frame::tr(super::MODE_KEYS[mode as usize]));
    if mode == Mode::Vowel {
        out.push_str(" \u{b7} ");
        super::vowel_pill(v.vowel, out);
    } else {
        out.push_str(if s24 { " 24 \u{b7} " } else { " 12 \u{b7} " });
        controls::write_readout(v.cut, "Hz", out);
    }
    let _ = std::fmt::Write::write_fmt(out, format_args!(" \u{b7} {:.0}\u{a0}%", v.res * 100.0));
}

/// The glass's head: A's words at the left, B's at the right, *what passes* between them
/// where there is room for it.
#[allow(clippy::too_many_arguments)]
fn corner_words(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CribrumInk,
    cs: &CribrumSettings,
    vs: &[Voice; 2],
) {
    let ctx = b.ctx().clone();
    let y = 70.0;
    strong(12.5, p.cyan).put(
        b,
        s,
        m,
        (326.0, y),
        16.0,
        Align2::LEFT_CENTER,
        Src::Str("A"),
    );
    let mut a = String::new();
    filter_words(cs, &vs[0], 0, &mut a);
    let words = sans(12.0, p.cyan);
    let aw = text_w(&ctx, s, m, &words, Src::Str(&a)).min(360.0);
    words.put(
        b,
        s,
        m,
        (340.0, y),
        aw + 4.0,
        Align2::LEFT_CENTER,
        Src::Str(&a),
    );
    let mut bw_text = String::from("B  ");
    let b_ink = if cs.b_on { p.amber } else { p.p_dim };
    if cs.b_on {
        filter_words(cs, &vs[1], 1, &mut bw_text);
    } else {
        bw_text.push_str(frame::tr("cribrum.onoff.0"));
    }
    let bwords = sans(12.0, b_ink);
    let bw = text_w(&ctx, s, m, &bwords, Src::Str(&bw_text)).min(360.0);
    bwords.put(
        b,
        s,
        m,
        (PX1, y),
        bw + 4.0,
        Align2::RIGHT_CENTER,
        Src::Str(&bw_text),
    );
    let title = cond(11.5, p.p_dim, 0.12);
    let tw = text_w(&ctx, s, m, &title, Src::Key("cribrum.card.response"));
    let (l, rr) = (340.0 + aw + 16.0, PX1 - bw - 16.0);
    if rr - l >= tw {
        let cx = (729.0f32).clamp(l + tw * 0.5, rr - tw * 0.5);
        title.put(
            b,
            s,
            m,
            (cx, y),
            tw + 4.0,
            Align2::CENTER_CENTER,
            Src::Key("cribrum.card.response"),
        );
    }
}

/// The music sieved: each column dim to what came in, lit to what passes, on the response's
/// scale `LIFT_DB` up.
fn spectrum(b: &mut Brush, plot: Plot, v: &display::View, p: &CribrumInk) {
    let n = display::BINS;
    let foot = plot.r.bottom();
    let step = (F_HI / F_LO).powf(1.0 / n as f32);
    for i in 0..n {
        let lo = F_LO * step.powi(i as i32);
        let (x0, x1) = (plot.x(lo), plot.x(lo * step));
        let w = (x1 - x0 - 2.0).max(1.0);
        let top_in = plot.y(v.spec_in[i] + LIFT_DB);
        if top_in < foot - 0.5 {
            b.rrect(
                Rect::from_min_max(pos2(x0 + 1.0, top_in), pos2(x0 + 1.0 + w, foot)),
                1.0,
                Fill::Solid(p.bars_dim),
            );
        }
        let top_out = plot.y(v.spec_out[i].min(v.spec_in[i]) + LIFT_DB);
        if top_out < foot - 0.5 {
            b.rrect(
                Rect::from_min_max(pos2(x0 + 1.0, top_out), pos2(x0 + 1.0 + w, foot)),
                1.0,
                Fill::Solid(with_alpha(p.bars_lit, 0.9)),
            );
        }
    }
}

/// The responses: as set (dashed, while it moves), B's own (faint), as heard (filled, its
/// line on top; Night's bloom under it).
#[allow(clippy::too_many_arguments)]
fn curves(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CribrumInk,
    plot: Plot,
    cs: &CribrumSettings,
    vs: &[Voice; 2],
    set: &[Voice; 2],
    sr: f32,
    live: bool,
) {
    let k = m.k;
    let line = |v: &[Voice; 2]| -> Vec<Pos2> {
        (0..N)
            .map(|j| {
                let hz = freq(j);
                pos2(plot.x(hz), plot.y(chain(cs, v, hz, sr)))
            })
            .collect()
    };
    let heard = line(vs);
    let moved = live && vs != set;
    if moved {
        b.dashed(
            &line(set),
            1.4 * k,
            with_alpha(p.cyan, 0.7),
            5.0 * k,
            4.0 * k,
        );
    }
    if cs.b_on {
        let own: Vec<Pos2> = (0..N)
            .map(|j| {
                let hz = freq(j);
                let db = (20.0 * response::response(&vs[1], hz, sr).abs().max(1e-6).log10()) as f32;
                pos2(plot.x(hz), plot.y(db))
            })
            .collect();
        b.polyline(&own, 1.2 * k, with_alpha(p.amber, 0.6));
    }
    b.area(&heard, plot.r.bottom(), with_alpha(p.cyan, 0.13));
    if p.glow > 0.0 {
        let a = 0.18 * (p.glow / 2.2).min(1.0);
        b.polyline(&heard, 6.0 * k, with_alpha(p.cyan, a));
    }
    b.polyline(&heard, 2.2 * k, p.cyan);
    if moved {
        let hz = 1_500.0;
        let at = pos2(
            plot.x(hz) + 4.0 * k,
            plot.y(chain(cs, set, hz, sr)) - 6.0 * k,
        );
        let bx = (at.x - m.p(0.0, 0.0).x) / k;
        let by = (at.y - m.p(0.0, 0.0).y) / k;
        let by = by.max(PY0 - 2.0);
        // On a patch of glass: the held-back bars under the curve would run through it.
        let ctx = b.ctx().clone();
        let words = sans(11.0, p.p_dim);
        let ww = text_w(&ctx, s, m, &words, Src::Key("face.cribrum.as_set"));
        b.rrect(
            m.r(bx - 3.0, by - 10.0, ww + 6.0, 14.0),
            2.0 * k,
            Fill::Solid(with_alpha(p.glass, 0.92)),
        );
        words.put(
            b,
            s,
            m,
            (bx, by),
            // Room for Spanish «como está fijado» whole (70 cut it).
            110.0,
            Align2::LEFT_CENTER,
            Src::Key("face.cribrum.as_set"),
        );
    }
}

/// The bars' key at the plot's top right: lit, *passes*; dim, *held back*.
fn key_of_bars(b: &mut Brush, s: &Style, m: &Map, p: &CribrumInk, plot: Plot) {
    let k = m.k;
    let ctx = b.ctx().clone();
    let words = sans(11.0, p.p_dim);
    let w1 = text_w(&ctx, s, m, &words, Src::Key("face.cribrum.passes"));
    let w2 = text_w(&ctx, s, m, &words, Src::Key("face.cribrum.held_back"));
    let total = 14.0 + w1 + 16.0 + 14.0 + w2;
    let lx = PX1 - total;
    let y = (plot.y(12.0) - m.p(0.0, 0.0).y) / k;
    b.rrect(m.r(lx, y - 8.0, 9.0, 9.0), k, Fill::Solid(p.bars_lit));
    words.put(
        b,
        s,
        m,
        (lx + 14.0, y),
        w1 + 4.0,
        Align2::LEFT_CENTER,
        Src::Key("face.cribrum.passes"),
    );
    let l2 = lx + 14.0 + w1 + 16.0;
    b.rrect(m.r(l2, y - 8.0, 9.0, 9.0), k, Fill::Solid(p.bars_dim));
    b.rrect_stroke(m.r(l2, y - 8.0, 9.0, 9.0), k, 0.6 * k, p.p_dim);
    words.put(
        b,
        s,
        m,
        (l2 + 14.0, y),
        w2 + 4.0,
        Align2::LEFT_CENTER,
        Src::Key("face.cribrum.held_back"),
    );
}

/// A reach as words: «297 Hz – 2.7 kHz».
fn span_words(lo: f32, hi: f32, out: &mut String) {
    out.clear();
    controls::write_readout(lo, "Hz", out);
    out.push_str(" \u{2013} ");
    controls::write_readout(hi, "Hz", out);
}

/// The reach's title over its first row (board): 2 over the board's 10, its first row
/// half an em under it.
const REACH_HEAD: f32 = 12.0;

/// The movers' rows over the response: each its name, the reach it gives filter A's cutoff
/// from where it is set (the LFO both ways, the follower and the curve by their depth's
/// sign) as a bar with its range in words, where it has it now a dot; the sum the brighter
/// row, its dot A's cutoff now, a thread down to A's handle; the set cutoff a tick through
/// them all.
#[allow(clippy::too_many_arguments)]
fn reach_rows(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &CribrumInk,
    plot: Plot,
    source: usize,
    cs: &CribrumSettings,
    tl: &[f32; 64],
    live: bool,
    a_handle: Option<Pos2>,
    buf: &mut String,
    now: &mut super::criba::Now,
) {
    let k = m.k;
    let ctx = b.ctx().clone();
    let bx = |x: f32| (x - m.p(0.0, 0.0).x) / k;
    let set = cs.a.cut;
    let set_x = bx(plot.x(set));
    let x0 = GLASS.0;
    // The title, and the set cutoff's tick and words clear of it.
    let head = cond(11.0, p.p_dim, 0.08);
    head.put(
        b,
        s,
        m,
        (x0 + 14.0, ROW_Y - REACH_HEAD),
        180.0,
        Align2::LEFT_CENTER,
        Src::Key("cribrum.reach"),
    );
    let head_end = x0 + 14.0 + text_w(&ctx, s, m, &head, Src::Key("cribrum.reach"));
    buf.clear();
    controls::write_readout(set, "Hz", buf);
    let set_words = crate::i18n::tf(
        "face.cribrum.set_at",
        &[("hz", &buf.replace(' ', "\u{a0}"))],
    );
    let sw = sans(11.0, p.p_dim);
    let swd = text_w(&ctx, s, m, &sw, Src::Str(&set_words));
    let sx = set_x.clamp(head_end + 10.0 + swd * 0.5, PX1 - swd * 0.5);
    sw.put(
        b,
        s,
        m,
        (sx, ROW_Y - REACH_HEAD),
        swd + 4.0,
        Align2::CENTER_CENTER,
        Src::Str(&set_words),
    );
    let all_y = ROW_Y + 3.0 * ROW_STEP + 4.0;
    b.vline(
        m.p(set_x, 0.0).x,
        m.p(0.0, ROW_Y - 6.0).y,
        m.p(0.0, all_y + 6.0).y,
        1.2 * k,
        with_alpha(p.p_ink, 0.7),
    );
    // The names' column, and where the rows' words start.
    let names = cond(11.0, p.amber, 0.08);
    let mut name_w: f32 = 0.0;
    for (key, _) in movement::SOURCES {
        name_w = name_w.max(text_w(&ctx, s, m, &names, Src::Key(key)));
    }
    name_w = name_w.max(text_w(&ctx, s, m, &names, Src::Key("face.cribrum.all")));
    let names_end = x0 + 16.0 + name_w;
    let words_x = (x0 + 92.0).max(names_end + 10.0);
    let lo_x = (names_end + 6.0).max(PX0);
    let depths = [cs.lfo_depth.cut, cs.env_depth.cut, cs.curve_depth.cut];
    let moves = [tl[tel::MOD_L], tl[t::ENV], tl[t::CURVE]];
    let mut rows = 0;
    let mut dots = 0;
    for i in 0..4 {
        let all = i == 3;
        let y = if all {
            all_y
        } else {
            ROW_Y + i as f32 * ROW_STEP
        };
        let ink = if all {
            p.amber_hi
        } else if i == source {
            p.amber
        } else {
            p.amber_dim
        };
        let key = if all {
            "face.cribrum.all"
        } else {
            movement::SOURCES[i].0
        };
        // The words at 4.5:1 on the glass whatever the row's bar (a dim row's amber is not).
        let text = ensure_contrast_all(ink, &[p.glass, p.glass_hi], 4.6);
        let mut name = cond(11.0, text, 0.08);
        if all {
            name.face = Some((crate::kit::skin::Weight::SemiBold, true));
        }
        name.put(
            b,
            s,
            m,
            (x0 + 16.0, y + 4.0),
            name_w + 4.0,
            Align2::LEFT_CENTER,
            Src::Key(key),
        );
        // The reach in octaves from the set cutoff, and where it has it now.
        let (lo, hi, at) = if all {
            let (lo, hi) = display::reach(cs, 0);
            let at = live.then(|| (tl[t::CUT_A_L].max(1.0) / set.max(1.0)).log2());
            (lo, hi, at)
        } else {
            let d = depths[i];
            let (lo, hi) = if i == 0 {
                (-d.abs(), d.abs())
            } else {
                (d.min(0.0), d.max(0.0))
            };
            (lo, hi, (live && d != 0.0).then(|| moves[i] * d))
        };
        let words = sans(11.0, text);
        if hi - lo < 1e-4 {
            words.put(
                b,
                s,
                m,
                (words_x, y + 4.0),
                160.0,
                Align2::LEFT_CENTER,
                Src::Key("cribrum.source.off"),
            );
            continue;
        }
        rows += 1;
        let (f0, f1) = (set * 2f32.powf(lo), set * 2f32.powf(hi));
        let xa = bx(plot.x(f0)).max(lo_x);
        let xb = bx(plot.x(f1)).max(xa + 2.0);
        let thick = if all { 4.5 } else { 3.0 };
        b.segment(m.p(xa, y), m.p(xb, y), thick * k, ink, true);
        span_words(f0, f1, buf);
        let w = if all { strong(11.0, text) } else { words };
        let ww = text_w(&ctx, s, m, &w, Src::Str(buf));
        // The words where they leave the bar whole: before it, after it, or over it on the
        // glass's ground.
        let wx = if xa >= words_x + ww + 10.0 {
            words_x
        } else if xb + 10.0 + ww <= PX1 {
            xb + 10.0
        } else {
            b.rrect(
                m.r(words_x - 3.0, y - 6.0, ww + 6.0, 13.0),
                2.0 * k,
                Fill::Solid(with_alpha(p.glass, 0.92)),
            );
            words_x
        };
        w.put(
            b,
            s,
            m,
            (wx, y + 4.0),
            ww + 4.0,
            Align2::LEFT_CENTER,
            Src::Str(buf),
        );
        if let Some(o) = at {
            dots += 1;
            let nx = bx(plot.x(set * 2f32.powf(o))).max(lo_x);
            let c = m.p(nx, y);
            let rr = if all { 5.0 } else { 3.6 };
            b.circle(c, rr * k, Fill::Solid(p.amber_hi));
            b.circle_stroke(c, rr * k, if all { 1.2 } else { 1.0 } * k, p.glass);
            if all {
                if let Some(h) = a_handle {
                    // Its foot 4 points over A's patch (its top 22 over the handle).
                    let (top, foot) = (c.y + 6.0 * k, h.y - 26.0 * k);
                    if foot > top + 4.0 * k {
                        b.dashed(
                            &[pos2(c.x, top), pos2(c.x, foot)],
                            k,
                            with_alpha(p.amber_hi, 0.55),
                            2.0 * k,
                            3.0 * k,
                        );
                    }
                }
            }
        }
    }
    now.rows = rows;
    now.dots = dots;
}
