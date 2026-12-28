//! Fractus's grain cloud in its column (round 51, the board's `cloud_scope` and `cloud_card`):
//! its own scope — the bezel with its title and the Freeze key on the strip — time across
//! (two seconds back at the left, now at the right) and pitch up (±24 semitones): the
//! pitches the grains may take (the transposition ± the spread) and where they start (the
//! position and its spray, back from it) as bands, the scale's notes dashed, each grain
//! sounding as a lens as long as its size in its window's shape, each sounding pitch once at
//! its row's «now» end, the grains sounding and the position read at its top, the size as a
//! bracket. Under it CLOUD (its five knobs in one row) and GRAINS (two rows of three), all in
//! sight. The grains are the unit's telemetry; everything else its parameters.

use super::super::board::Map;
use super::super::frame;
use super::super::host::FxHost;
use super::display::Reading;
use super::lanes::bloom;
use super::parts::{self, caps, group, lamp, mono, sans, text_w};
use crate::kit::color::with_alpha;
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::FractusInk;
use crate::kit::skin::Weight;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, State, Style};
use cantus_core::EffectSpec;
use cantus_dsp::fractus::{GrainWindow, Scale};
use egui::{Align2, Pos2, Sense};
use std::fmt::Write as _;

/// The cloud's scope and its title strip (board).
pub(super) const SCOPE: (f32, f32, f32, f32) = (920.0, 46.0, 404.0, 272.0);
const TOP: f32 = 26.0;
/// The cloud's card under it.
pub(super) const CARD: (f32, f32, f32, f32) = (920.0, 328.0, 404.0, 366.0);
/// The milliseconds the scope spans: half the cloud's memory (`Cloud::shown`'s reach).
const SPAN_MS: f32 = (cantus_dsp::fractus::cloud::CLOUD_S * 500.0) as f32;

/// The scope, its Freeze key and its card of knobs.
#[allow(clippy::too_many_arguments)]
pub(super) fn show(
    host: &mut dyn FxHost,
    st: &mut super::State,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FractusInk,
    now: &Reading,
) {
    let spec = host.spec().clone();
    let green = if p.light { p.green_paper } else { p.green };
    with_brush(ui.painter(), |b| {
        let glass = parts::bezel(b, m, p, SCOPE, TOP);
        st.face.hits.cloud = m.r(glass.0, glass.1, glass.2, glass.3);
        caps(11.0, p.bz_ink, 0.06).put(
            b,
            s,
            m,
            (SCOPE.0 + 22.0, SCOPE.1 + TOP * 0.5 + 4.0),
            220.0,
            Align2::LEFT_CENTER,
            Src::Key("fractus.d.cloud"),
        );
        scope(b, s, m, p, now, &spec);
        parts::sheen(b, m, p, glass);
        parts::card(b, m, p, CARD);
        let (x, y, w, _) = CARD;
        group(
            b,
            s,
            m,
            p,
            (x + 12.0, y + 24.0, w - 24.0),
            Src::Key("fractus.card.cloud"),
            green,
        );
        group(
            b,
            s,
            m,
            p,
            (x + 12.0, y + 150.0, w - 24.0),
            Src::Key("fractus.card.grains"),
            green,
        );
    });
    freeze_ui(host, ui, s, m, p, now, &mut st.face.hits.freeze);
    let (x, y, w, _) = CARD;
    let hits = &mut st.face.hits;
    let c5 = (w - 24.0) / 5.0;
    for (i, (key, label)) in [
        ("clevel", "fractus.l.level"),
        ("cpos", "fractus.l.position"),
        ("cspray", "fractus.l.spray"),
        ("csize", "fractus.l.size"),
        ("cdens", "fractus.l.density"),
    ]
    .into_iter()
    .enumerate()
    {
        let cx = x + 12.0 + c5 * (i as f32 + 0.5);
        super::deck::knob(
            ui,
            s,
            m,
            p,
            host,
            hits,
            (key, label),
            (cx, y + 44.0, 20.0),
            green,
        );
    }
    let c3 = (w - 24.0) / 3.0;
    for (row, top) in [(0usize, y + 170.0), (1, y + 270.0)] {
        let keys: [(&'static str, &'static str); 3] = if row == 0 {
            [
                ("cpitch", "fractus.l.pitch"),
                ("crand", "fractus.l.pitchspread"),
                ("cscale", "fractus.l.scale"),
            ]
        } else {
            [
                ("cspread", "fractus.l.spread"),
                ("crev", "fractus.l.reversed"),
                ("cwin", "fractus.l.shape"),
            ]
        };
        for (i, (key, label)) in keys.into_iter().enumerate() {
            let cx = x + 12.0 + c3 * (i as f32 + 0.5);
            super::deck::knob(
                ui,
                s,
                m,
                p,
                host,
                hits,
                (key, label),
                (cx, top, 20.0),
                green,
            );
        }
    }
}

/// The Freeze key on the scope's strip: its lamp lit while the cloud holds; a click freezes
/// or thaws it (one undo step), a right-click offers its menu and learn.
fn freeze_ui(
    host: &mut dyn FxHost,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &FractusInk,
    now: &Reading,
    hit: &mut egui::Rect,
) {
    let (x, y, w, _) = SCOPE;
    let fw = 92.0;
    let (fx0, fy0) = (x + w - 16.0 - fw, y + 3.0);
    let r = m.r(fx0, fy0, fw, 20.0);
    *hit = r;
    let on = host.spec().get("cfreeze") >= 0.5;
    let name = host
        .spec()
        .param("cfreeze")
        .map_or("", |i| frame::tr(i.label_key));
    let resp = ui.interact(r, ui.id().with("fractus-freeze"), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::selected(egui::WidgetType::Checkbox, true, on, name));
    let st = State::of(&resp, false).lit(on);
    let k = m.k;
    with_brush(ui.painter(), |b| {
        let face = if st.hovered {
            crate::kit::color::mix(p.freeze_key, p.white, 0.06)
        } else {
            p.freeze_key
        };
        b.rrect(r, 3.0 * k, Fill::Solid(face));
        b.rrect_stroke(r, 3.0 * k, 0.8 * k, p.black);
        lamp(
            b,
            m,
            p,
            (fx0 + 12.0, fy0 + 10.0),
            on || now.frozen,
            p.green,
            p.freeze_off,
            3.4,
        );
        sans(11.5, p.sc_ink, Weight::SemiBold).put(
            b,
            s,
            m,
            (fx0 + fw * 0.5 + 7.0, fy0 + 14.5),
            fw - 26.0,
            Align2::CENTER_CENTER,
            Src::Key("fractus.l.freeze"),
        );
        if st.focused {
            crate::kit::focus_ring(b, r, 3.0 * k, s);
        }
    });
    let learnt = super::super::controls::stepped_offer(ui, s, host, "cfreeze", name, &resp);
    if resp.clicked() && !learnt {
        host.set("cfreeze", if on { 0.0 } else { 1.0 }, None);
    }
    if resp.hovered() {
        hint::set_text(
            ui.ctx(),
            name,
            frame::tr("face.fractus.freeze_tip"),
            Caps::NONE,
        );
    }
}

/// What the glass shows.
fn scope(b: &mut Brush, s: &Style, m: &Map, p: &FractusInk, now: &Reading, spec: &EffectSpec) {
    let k = m.k;
    let (x, y, w, h) = SCOPE;
    let gy0 = y + TOP;
    let mut t = String::new();
    // Its readings at the glass's top: how many grains sound, where the cloud reads.
    let _ = write!(
        t,
        "{} {:.0}",
        frame::tr("fractus.d.grains"),
        now.grains.max(0.0)
    );
    let top = sans(11.0, p.sc_dim, Weight::SemiBold);
    top.put(
        b,
        s,
        m,
        (x + 52.0, gy0 + 16.0),
        160.0,
        Align2::LEFT_CENTER,
        Src::Str(&t),
    );
    t.clear();
    let pos = spec.get("cpos");
    let _ = write!(t, "{} {:.0} ms", frame::tr("fractus.l.position"), pos);
    top.put(
        b,
        s,
        m,
        (x + w - 18.0, gy0 + 16.0),
        170.0,
        Align2::RIGHT_CENTER,
        Src::Str(&t),
    );
    let (px0, px1, py0, py1) = (x + 52.0, x + w - 18.0, gy0 + 30.0, y + h - 34.0);
    let px = |ms: f32| px1 - (px1 - px0) * (ms / SPAN_MS).clamp(0.0, 1.0);
    let py = |st: f32| py0 + (py1 - py0) * (24.0 - st.clamp(-24.0, 24.0)) / 48.0;
    // The pitches the grains may take, and where they start (from the position back by
    // the spray: the DSP's law), as bands; the position a line.
    let (centre, spread) = (spec.get("cpitch"), spec.get("crand"));
    let (lo, hi) = (centre - spread, centre + spread);
    b.rect(
        egui::Rect::from_min_max(m.p(px0, py(hi)), m.p(px1, py(lo))),
        Fill::Solid(with_alpha(p.green, 0.06)),
    );
    let spray = spec.get("cspray");
    b.rect(
        egui::Rect::from_min_max(m.p(px(pos + spray), py0), m.p(px(pos), py1)),
        Fill::Solid(with_alpha(p.green, 0.06)),
    );
    // The octaves as rows with their numbers.
    for st in [24i32, 12, 0, -12, -24] {
        let yy = py(st as f32);
        b.hline(
            m.p(px0, 0.0).x,
            m.p(px1, 0.0).x,
            m.p(0.0, yy).y,
            k,
            p.octave,
        );
        t.clear();
        let _ = if st < 0 {
            write!(t, "\u{2212}{}", -st)
        } else {
            write!(t, "+{st}")
        };
        mono(11.0, p.sc_dim).put(
            b,
            s,
            m,
            (px0 - 8.0, yy + 4.0),
            40.0,
            Align2::RIGHT_CENTER,
            Src::Str(&t),
        );
    }
    sans(11.0, p.sc_dim, Weight::Regular).put(
        b,
        s,
        m,
        (px0 + 4.0, py(24.0) + 12.0),
        20.0,
        Align2::LEFT_CENTER,
        Src::Str("st"),
    );
    // The scale's notes in the band, dashed.
    let scale = Scale::from_index(spec.get("cscale"));
    if scale != Scale::Free {
        let mut last = f32::NAN;
        for st in -24..=24 {
            let q = scale.quantise(st as f32);
            if q == last || q < lo - 0.01 || q > hi + 0.01 {
                continue;
            }
            last = q;
            b.dashed(
                &[m.p(px0, py(q)), m.p(px1, py(q))],
                k,
                with_alpha(p.green_dim, 0.55),
                2.0 * k,
                3.0 * k,
            );
        }
    }
    let xp = px(pos);
    b.dashed(
        &[m.p(xp, py0), m.p(xp, py1)],
        k,
        with_alpha(p.green, 0.6),
        4.0 * k,
        3.0 * k,
    );
    // The grains sounding: lenses as long as their size, in their window's shape.
    let size = spec.get("csize");
    let gw = ((px1 - px0) * size / SPAN_MS).max(3.0);
    let shape = GrainWindow::from_index(spec.get("cwin"));
    let lv = 0.55 + 0.45 * spec.get("clevel").clamp(0.0, 1.0);
    let glow = bloom(p);
    let at = |g: &(f32, f32)| (px1 - g.0.clamp(0.0, 1.0) * (px1 - px0), py(g.1 * 24.0));
    if glow > 0.0 {
        for g in now.shown() {
            let (gx, gy) = at(g);
            b.rrect_soft(
                m.r(gx - gw * 0.5, gy - 4.0 * lv, gw, 8.0 * lv),
                3.0 * k,
                Fill::Solid(with_alpha(p.green, 0.5 * glow)),
                5.2 * k * glow,
            );
        }
    }
    for g in now.shown() {
        let (gx, gy) = at(g);
        lens(b, m, p, (gx, gy), gw, 3.0 + 3.0 * lv, shape, lv);
    }
    // Each pitch the grains sound at, once, at its row's «now» end.
    let mut said = [i32::MIN; 16];
    for (n, g) in now.shown().iter().enumerate() {
        let st = (g.1 * 24.0).round() as i32;
        if said.contains(&st) {
            continue;
        }
        said[n.min(15)] = st;
        t.clear();
        let _ = if st < 0 {
            write!(t, "\u{2212}{}", -st)
        } else {
            write!(t, "+{st}")
        };
        sans(11.0, p.green, Weight::SemiBold).put(
            b,
            s,
            m,
            (px1 - 4.0, py(st as f32) - 3.0),
            40.0,
            Align2::RIGHT_CENTER,
            Src::Str(&t),
        );
    }
    // Under the plot: the past and now, a grain's size as a bracket.
    let under = sans(11.0, p.sc_dim, Weight::SemiBold);
    under.put(
        b,
        s,
        m,
        (px0, py1 + 18.0),
        150.0,
        Align2::LEFT_CENTER,
        Src::Key("fractus.d.past"),
    );
    under.put(
        b,
        s,
        m,
        (px1, py1 + 18.0),
        60.0,
        Align2::RIGHT_CENTER,
        Src::Key("fractus.d.now"),
    );
    t.clear();
    let _ = write!(t, "{} {:.0} ms", frame::tr("fractus.l.size"), size);
    let words = sans(11.0, p.green, Weight::SemiBold);
    let bw = text_w(b, s, m, &words, Src::Str(&t));
    let bgw = gw.min(120.0);
    let bx0 = (px0 + px1) * 0.5 + 10.0 - (bgw + 6.0 + bw) * 0.5;
    let line = 1.4 * k;
    b.hline(
        m.p(bx0, 0.0).x,
        m.p(bx0 + bgw, 0.0).x,
        m.p(0.0, py1 + 14.0).y,
        line,
        p.green,
    );
    for xx in [bx0, bx0 + bgw] {
        b.vline(
            m.p(xx, 0.0).x,
            m.p(0.0, py1 + 10.0).y,
            m.p(0.0, py1 + 18.0).y,
            line,
            p.green,
        );
    }
    words.put(
        b,
        s,
        m,
        (bx0 + bgw + 6.0, py1 + 18.0),
        bw + 4.0,
        Align2::LEFT_CENTER,
        Src::Str(&t),
    );
}

/// A grain: a lens `w` long and `hh` high either side at board `(cx, cy)`, its window's
/// shape, a dark dot at its middle.
#[allow(clippy::too_many_arguments)]
fn lens(
    b: &mut Brush,
    m: &Map,
    p: &FractusInk,
    (cx, cy): (f32, f32),
    w: f32,
    hh: f32,
    shape: GrainWindow,
    lv: f32,
) {
    const N: usize = 13;
    let mut top = [Pos2::ZERO; N];
    let mut bot = [Pos2::ZERO; N];
    for i in 0..N {
        let f = i as f32 / (N - 1) as f32;
        let e = super::scope::window(shape, f) * hh;
        let x = cx - w * 0.5 + f * w;
        top[i] = m.p(x, cy - e);
        bot[i] = m.p(x, cy + e);
    }
    b.between(&top, &bot, with_alpha(p.green, 0.35 + 0.4 * lv));
    b.polyline(&top, 0.8 * m.k, p.lens_edge);
    b.polyline(&bot, 0.8 * m.k, p.lens_edge);
    b.circle(m.p(cx, cy), 1.6 * m.k, Fill::Solid(p.scope));
}
