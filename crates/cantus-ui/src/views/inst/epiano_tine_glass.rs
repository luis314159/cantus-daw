//! The tine face's glass and its dampers (the board's `glass`, `elevation`, `detail`, `made`
//! and `dampers`): drawn in the board's points, every length from the DSP's own laws
//! (`lamina::geometry`: the tine's length for its pitch, its first mode's shape, the flux or
//! capacitance law, the full-velocity swing; `lamina::engagement`), every reading from the
//! parameters and the engine's report. Nothing here moves unless the engine's report does.

use super::{grad, minus, mono, nb, number, panel, rocker, sans, title, Hits, Look, Swing};
use crate::app::CantusApp;
use crate::i18n::{t, tf};
use crate::kit::color::{mix, with_alpha};
use crate::kit::hint::{self, Caps};
use crate::kit::skin::boards::LaminaInk;
use crate::kit::text::Src;
use crate::kit::{with_brush, Brush, Fill, Style};
use crate::views::fx::board::Map;
use cantus_core::{NativeSpec, TrackId};
use cantus_dsp::lamina::geometry::{
    mode_shape, reed_length_mm, swing_ff_mm, tine_length_mm, transfer, Engine,
};
use cantus_dsp::lamina::{engagement, LaminaSettings};
use cantus_engine::inst::epiano::tel;
use egui::{vec2, Align2, Color32, Pos2, Rect, Sense};

/// The glass on the board.
const GX0: f32 = 12.0;
const GY0: f32 = 34.0;
const GX1: f32 = 736.0;
const GY1: f32 = 376.0;
/// The brightest the night's bloom gets.
const NIGHT_BLOOM: f32 = 0.10;
/// The elevation's size (the board's 1.25: 5.5 points a mm at most).
const E: f32 = 1.25;
/// The elevation's clamp's left and the tine's rest line.
const EX0: f32 = 28.0;
const RY: f32 = 206.0;
/// The room the tine has, clamp to tip: a longer tine is drawn smaller, to its own scale.
const TINE_ROOM: f32 = 352.0;
/// The close-up's travel axis (−3 … +3 mm), its zero, its points a mm.
const DX0: f32 = 464.0;
const DX1: f32 = 602.0;
const DCX: f32 = 533.0;
const DK: f32 = (DX1 - DX0) / 6.0;
const CURVE_T: f32 = 104.0;
const CURVE_B: f32 = 182.0;
const REST_Y: f32 = 280.0;
/// What it makes: its left and right.
const OX0: f32 = 618.0;
const OX1: f32 = 722.0;

/// The swing drawn on the elevation, ×5.
const DRAWN: f32 = 5.0;

/// A board point on screen.
fn q(m: &Map, x: f32, y: f32) -> Pos2 {
    m.p(x, y)
}

/// A line on the board, `w` board points wide.
fn line(b: &mut Brush, m: &Map, a: (f32, f32), z: (f32, f32), w: f32, color: Color32) {
    b.segment(q(m, a.0, a.1), q(m, z.0, z.1), w * m.k, color, false);
}

/// A dashed line on the board.
#[allow(clippy::too_many_arguments)]
fn dashed(
    b: &mut Brush,
    m: &Map,
    a: (f32, f32),
    z: (f32, f32),
    w: f32,
    color: Color32,
    (dash, gap): (f32, f32),
) {
    b.dashed(
        &[q(m, a.0, a.1), q(m, z.0, z.1)],
        w * m.k,
        color,
        dash * m.k,
        gap * m.k,
    );
}

/// Words on the board at baseline `y`, `w` points of room.
#[allow(clippy::too_many_arguments)]
fn put(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    words: crate::views::fx::board::Words,
    (x, y): (f32, f32),
    w: f32,
    align: Align2,
    text: &str,
) {
    words.put(b, s, m, (x, y), w, align, Src::Str(text));
}

/// The key's fundamental as the settings tune it.
fn hz_of(ls: &LaminaSettings, key: u8) -> f32 {
    ls.a4_hz * ((key as f32 - 69.0) / 12.0).exp2()
}

/// The pickup's gap and offset for the engine, and their keys.
fn pickup_of(ls: &LaminaSettings) -> (f32, f32, &'static str, &'static str) {
    match ls.engine {
        Engine::Tine => (ls.tine_gap_mm, ls.tine_align_mm, "tine.gap", "tine.align"),
        Engine::Reed => (ls.reed_gap_mm, ls.reed_align_mm, "reed.gap", "reed.align"),
    }
}

/// The swing the glass draws: the strike heard (its middle and half its travel), or, before
/// any, the full-velocity swing of the key shown (whether it is the heard one).
fn swing_of(ls: &LaminaSettings, last: Option<Swing>, hz: f32) -> (f32, f32, bool) {
    match last {
        Some(w) => (w.centre(), w.amp(), true),
        None => (0.0, swing_ff_mm(ls.engine, hz), false),
    }
}

/// One cycle of what the pickup makes of a swing (`c` ± `a` mm, a sine) through its law,
/// its mean taken out, in `out`.
fn cycle(engine: Engine, (c, a): (f32, f32), (gap, align): (f32, f32), out: &mut [f32]) {
    let n = out.len();
    let mut sum = 0.0;
    for (i, y) in out.iter_mut().enumerate() {
        let ph = std::f32::consts::TAU * i as f32 / n as f32;
        *y = transfer(engine, c + a * ph.sin(), gap, align);
        sum += *y;
    }
    let mean = sum / n as f32;
    for y in out.iter_mut() {
        *y -= mean;
    }
}

/// The first five harmonics of that cycle, in dB under the first.
pub fn harmonics(engine: Engine, swing: (f32, f32), pickup: (f32, f32)) -> [f32; 5] {
    let mut y = [0.0f32; 256];
    cycle(engine, swing, pickup, &mut y);
    let n = y.len() as f32;
    let mut mag = [0.0f32; 5];
    for (h, m) in mag.iter_mut().enumerate() {
        let (mut re, mut im) = (0.0f32, 0.0f32);
        for (i, v) in y.iter().enumerate() {
            let ph = std::f32::consts::TAU * (h + 1) as f32 * i as f32 / n;
            re += v * ph.cos();
            im += v * ph.sin();
        }
        *m = re.hypot(im);
    }
    let first = mag[0].max(1e-12);
    mag.map(|v| 20.0 * (v / first).max(1e-9).log10())
}

/// The glass's frame: its shadow, its edge, its ground, the long sheen across its left, and
/// at night the light from within (a rose bloom behind the drawing, a rose hairline).
fn frame(b: &mut Brush, m: &Map, p: &LaminaInk, night: f32) -> Rect {
    let k = m.k;
    let outer = m.r(GX0, GY0, GX1 - GX0, GY1 - GY0);
    b.rrect(
        outer.translate(vec2(0.0, 2.0 * k)),
        8.0 * k,
        Fill::Solid(with_alpha(p.black, p.shade)),
    );
    b.rrect(outer, 8.0 * k, Fill::Solid(p.gl_edge));
    let inner = outer.shrink(3.0 * k);
    b.rrect(inner, 6.0 * k, Fill::V(mix(p.gl, p.white, 0.05), p.gl));
    let (w, top, low) = (GX1 - GX0, GY0 + 3.0, GY1 - 3.0);
    let sheen = [
        q(m, GX0 + 3.0, top),
        q(m, GX0 + w * 0.42, top),
        q(m, GX0 + w * 0.28, low),
        q(m, GX0 + 3.0, low),
    ];
    grad(
        b,
        &sheen,
        false,
        (sheen[0].x, sheen[1].x),
        &[
            (0.0, with_alpha(p.white, 0.045)),
            (1.0, with_alpha(p.white, 0.0)),
        ],
        12,
    );
    if night > 0.0 {
        let c = q(m, GX0 + 3.0 + (w - 6.0) * 0.55, (GY0 + GY1) * 0.5);
        let radii = vec2(w - 6.0, GY1 - GY0 - 6.0) * (0.65 * k);
        b.radial(
            inner,
            c,
            radii,
            &[
                (0.0, with_alpha(p.rose, NIGHT_BLOOM * night)),
                (0.6, with_alpha(p.rose, 0.03 * night)),
                (1.0, with_alpha(p.rose, 0.0)),
            ],
            16,
        );
        b.rrect_stroke(
            outer.shrink(3.5 * k),
            5.5 * k,
            0.8 * k,
            with_alpha(p.rose, 0.22 * night),
        );
    }
    inner
}

/// The glass: its title and the engine's rocker, the tine for the key shown to scale, the
/// pickup from its tip with the pole as the handle, and what it makes.
#[allow(clippy::too_many_arguments)]
pub(super) fn glass(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LaminaInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    ls: &LaminaSettings,
    last: Option<Swing>,
    night: f32,
) {
    let tine = ls.engine == Engine::Tine;
    let inner = with_brush(ui.painter(), |b| frame(b, m, p, night));
    hits.glass = inner;
    let ctx = ui.ctx().clone();
    with_brush(ui.painter(), |b| {
        let key = if tine {
            "face.lamina.title_tine"
        } else {
            "face.lamina.title_reed"
        };
        title(
            b,
            &ctx,
            s,
            m,
            (GX0 + 18.0, GY0 + 24.0),
            p.gl_ink,
            Src::Key(key),
        );
    });
    // The board's 134 points, wider where a word needs it (Spanish «Lengüeta»).
    let engines = ["epiano.engine_tine", "epiano.engine_reed"];
    let need = engines
        .iter()
        .map(|w| {
            let words = sans(11.5, p.ink, true);
            super::tw(&ctx, s, m, &words, Src::Key(w)) + 30.0
        })
        .fold(67.0f32, f32::max);
    let rw = 2.0 * need;
    rocker(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "engine",
        &engines,
        (GX1 - 16.0 - rw, GY0 + 9.0, rw, 24.0),
        true,
        &t("face.lamina.engine_tip"),
    );
    let key = last.map_or(60, |w| w.key);
    let hz = hz_of(ls, key);
    let len = if tine {
        tine_length_mm(hz)
    } else {
        reed_length_mm(hz)
    };
    let swing = swing_of(ls, last, hz);
    let note = crate::note_names::name(key);
    let caption = tf(
        match (tine, last.is_some()) {
            (true, true) => "face.lamina.played_tine",
            (true, false) => "face.lamina.shown_tine",
            (false, true) => "face.lamina.played_reed",
            (false, false) => "face.lamina.shown_reed",
        },
        &[
            ("key", &note),
            ("hz", &format!("{hz:.1}")),
            ("len", &format!("{len:.0}")),
        ],
    );
    hits.read("note", caption.clone());
    let painter = ui.painter_at(inner);
    with_brush(&painter, |b| {
        put(
            b,
            s,
            m,
            sans(11.5, p.gl_dim, false),
            (GX0 + 18.0, GY0 + 46.0),
            GX1 - GX0 - 190.0,
            Align2::LEFT_CENTER,
            &caption,
        );
    });
    let tip = with_brush(&painter, |b| elevation(b, s, m, p, hits, ls, len, swing));
    detail(app, ui, s, m, p, hits, track, ls, tip, swing, inner);
    with_brush(&painter, |b| made(b, s, m, p, hits, ls, swing));
}

/// The tine (or reed) for the key shown, to scale: the clamp, the brass tone bar, the tine
/// with its tuning spring (the reed with its solder), the hammer at its strike point, the
/// swing ×5, the pickup at the tip; a 10 mm bar. Returns the tip's x on the board.
#[allow(clippy::too_many_arguments)]
fn elevation(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LaminaInk,
    hits: &mut Hits,
    ls: &LaminaSettings,
    len: f32,
    (centre, amp, heard): (f32, f32, bool),
) -> f32 {
    let tine = ls.engine == Engine::Tine;
    let k = m.k;
    let e = |v: f32| v * E;
    let mm = (4.4 * E).min(TINE_ROOM / len.max(1.0));
    let t0 = EX0 + 24.0 * E;
    let tip = t0 + len * mm;
    // The clamp block and its two screws.
    let block = m.r(EX0, RY - e(44.0), e(28.0), e(66.0));
    b.rrect(block, 2.0 * k, Fill::V(p.clamp0, p.clamp1));
    b.rrect_stroke(block, 2.0 * k, 0.8 * k, p.clamp_edge);
    for y in [RY - e(30.0), RY + e(8.0)] {
        let c = q(m, EX0 + e(14.0), y);
        b.circle(c, e(4.0) * k, Fill::Solid(p.screw));
        b.circle_stroke(c, e(4.0) * k, 0.8 * k, p.steel);
    }
    let words = sans(11.0, p.gl_dim, false);
    if tine {
        // The tone bar, brass, from the block to near the tip.
        let bar = [
            q(m, EX0 + e(28.0), RY - e(46.0)),
            q(m, tip - e(30.0), RY - e(40.0)),
            q(m, tip - e(30.0), RY - e(26.0)),
            q(m, EX0 + e(28.0), RY - e(30.0)),
        ];
        grad(
            b,
            &bar,
            true,
            (bar[0].y, bar[3].y),
            &[
                (0.0, mix(p.gold, p.white, 0.25)),
                (0.5, p.gold),
                (1.0, mix(p.gold, p.black, 0.4)),
            ],
            24,
        );
        put(
            b,
            s,
            m,
            words,
            (EX0 + e(40.0), RY - e(46.0) - 8.0),
            120.0,
            Align2::LEFT_CENTER,
            &t("face.lamina.tone_bar"),
        );
    }
    // The swing, ×5: the first mode's shape either side of the rest line.
    let big = mm * DRAWN;
    let shape1 = mode_shape(0, 1.0);
    let mut up = [Pos2::ZERO; 41];
    let mut dn = [Pos2::ZERO; 41];
    for (i, (u, d)) in up.iter_mut().zip(dn.iter_mut()).enumerate() {
        let xi = i as f32 / 40.0;
        let x = t0 + xi * len * mm;
        let w = mode_shape(0, xi) / shape1;
        *u = q(m, x, RY - (centre + amp) * big * w);
        *d = q(m, x, RY - (centre - amp) * big * w);
    }
    if amp > 0.0 {
        b.between(&up, &dn, with_alpha(p.rose, 0.16));
        b.polyline(&up, k, with_alpha(p.rose, 0.7));
        b.polyline(&dn, k, with_alpha(p.rose, 0.7));
    }
    if tine {
        line(b, m, (t0, RY), (tip, RY), 2.4 * E, p.steel);
    } else {
        line(b, m, (t0, RY), (tip, RY), 3.0 * E, p.steel);
        b.circle(
            q(m, tip - e(3.0), RY),
            e(4.5) * k,
            Fill::V(mix(p.steel, p.white, 0.3), mix(p.steel, p.black, 0.35)),
        );
    }
    let said = tf(
        if heard {
            "face.lamina.swing"
        } else {
            "face.lamina.swing_ff"
        },
        &[("mm", &format!("{amp:.2}"))],
    );
    let said = nb(&said);
    hits.read("swing", said.clone());
    put(
        b,
        s,
        m,
        sans(11.0, p.rose, false),
        (tip, RY - e(46.0) - 8.0),
        tip - EX0 - 100.0,
        Align2::RIGHT_CENTER,
        &said,
    );
    // The tuning spring at 72 % of the length (the reed's solder is its tuning).
    let sx = t0 + 0.72 * len * mm;
    if tine {
        for i in 0..6 {
            let c = q(m, sx + i as f32 * 2.6 * E, RY);
            let (rx, ry) = (1.6 * E * k, 4.2 * E * k);
            let mut ring = [Pos2::ZERO; 25];
            for (j, pt) in ring.iter_mut().enumerate() {
                let a = std::f32::consts::TAU * j as f32 / 24.0;
                *pt = c + vec2(rx * a.cos(), ry * a.sin());
            }
            b.polyline(&ring, 1.2 * k, p.spring);
        }
    }
    // The hammer at its strike point.
    let hx = t0 + ls.strike * len * mm;
    b.segment(
        q(m, hx - e(28.0), RY + e(64.0)),
        q(m, hx, RY + e(12.0)),
        e(5.0) * k,
        p.stick,
        false,
    );
    b.rrect(
        m.r(hx - e(6.0), RY + e(4.0), e(12.0), e(9.0)),
        3.0 * k,
        Fill::V(mix(p.rose, p.white, 0.3), mix(p.rose, p.black, 0.25)),
    );
    let hammer = nb(&tf(
        "face.lamina.hammer",
        &[
            ("mm", &format!("{:.1}", ls.strike * len)),
            ("pct", &format!("{:.0}", ls.strike * 100.0)),
        ],
    ));
    hits.read("hammer", hammer.clone());
    put(
        b,
        s,
        m,
        words,
        (hx + e(12.0), RY + e(32.0)),
        200.0,
        Align2::LEFT_CENTER,
        &hammer,
    );
    // The pickup at the tip: the pole's face `gap` away, `offset` off the rest line, its coil
    // (the reed's: its plate).
    let (gap, align, _, _) = pickup_of(ls);
    let px = tip + gap * mm;
    let py = RY - align * mm;
    if tine {
        b.rrect(
            m.r(px, py - e(5.0), e(6.0), e(10.0)),
            k,
            Fill::Solid(p.steel),
        );
        b.rrect(
            m.r(px + e(6.0), py - e(13.0), e(20.0), e(26.0)),
            3.0 * k,
            Fill::V(p.coil0, p.coil1),
        );
        for i in 0..7 {
            let xx = px + e(8.0) + i as f32 * e(2.6);
            line(
                b,
                m,
                (xx, py - e(12.0)),
                (xx, py + e(12.0)),
                0.8,
                with_alpha(p.coil_line, 0.7),
            );
        }
    } else {
        b.rrect(
            m.r(px, py - e(12.0), e(5.0), e(24.0)),
            k,
            Fill::V(p.pole0, p.pole1),
        );
    }
    let cc = q(m, tip + e(6.0), RY);
    let mut circle = [Pos2::ZERO; 65];
    for (j, pt) in circle.iter_mut().enumerate() {
        let a = std::f32::consts::TAU * j as f32 / 64.0;
        *pt = cc + vec2(a.cos(), a.sin()) * (e(24.0) * k);
    }
    b.dashed(&circle, k, p.gl_dim, 3.0 * k, 3.0 * k);
    if tine {
        // A short (treble) tine brings its spring under «pickup»: its word a line lower.
        let ctx = b.ctx().clone();
        let spring_w = super::tw(&ctx, s, m, &words, Src::Key("face.lamina.spring"));
        let pickup_w = super::tw(&ctx, s, m, &words, Src::Key("face.lamina.pickup"));
        let under = sx + e(7.0) + spring_w * 0.5 + 6.0 > tip + e(6.0) + 11.0 - pickup_w;
        let y = RY + e(48.0) + if under { 16.0 } else { 0.0 };
        put(
            b,
            s,
            m,
            words,
            (sx + e(7.0), y),
            140.0,
            Align2::CENTER_CENTER,
            &t("face.lamina.spring"),
        );
    }
    let low = e(24.0).max((centre.abs() + amp) * big);
    put(
        b,
        s,
        m,
        words,
        (tip + e(6.0) + 11.0, RY + low + 18.0),
        120.0,
        Align2::RIGHT_CENTER,
        &t("face.lamina.pickup"),
    );
    // The scale.
    line(
        b,
        m,
        (EX0, RY + e(96.0)),
        (EX0 + 10.0 * mm, RY + e(96.0)),
        1.4,
        p.gl_ink,
    );
    put(
        b,
        s,
        m,
        mono(11.0, p.gl_dim),
        (EX0 + 10.0 * mm + 6.0, RY + e(96.0) + 4.0),
        60.0,
        Align2::LEFT_CENTER,
        "10\u{a0}mm",
    );
    tip
}

/// The close-up's x for a tip at `mm`.
fn xm(mm: f32) -> f32 {
    DCX + mm * DK
}

/// The close-up's y for a transfer of `v` (1 at the closest).
fn yc(v: f32) -> f32 {
    CURVE_B - v.clamp(0.0, 1.0) * (CURVE_B - CURVE_T)
}

/// The pickup seen from the tip, at true scale: its law over the tip's travel with the
/// swing lit on it; under it the tip turned a quarter (it comes down from the elevation's
/// tip), its swing, and the pole piece `gap` below and `offset` across — the handle: drag
/// it sideways for the offset, up and down for the gap, one undo step.
#[allow(clippy::too_many_arguments)]
fn detail(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LaminaInk,
    hits: &mut Hits,
    track: TrackId,
    ls: &LaminaSettings,
    tip: f32,
    (centre, amp, _): (f32, f32, bool),
    inner: Rect,
) {
    let k = m.k;
    let tine = ls.engine == Engine::Tine;
    let (gap, align, gap_key, align_key) = pickup_of(ls);
    let bottom = GY1 - 8.0;
    // Down the page at true scale while the pole shows 26 points; a wider gap is drawn
    // closer (its words say the true one).
    let gv = DK.min((bottom - 26.0 - REST_Y) / gap.max(0.05));
    let pole_top = REST_Y + gap * gv;
    let pw = if tine { 2.4 } else { 3.6 } * DK;
    let pole_board = (xm(align) - pw * 0.5, pole_top, pw, bottom - pole_top);
    let pole = m.r(pole_board.0, pole_board.1, pole_board.2, pole_board.3);
    // The pole first: a drag moves it this frame.
    let resp = ui.interact(
        pole.expand(4.0 * k),
        egui::Id::new(("lamina-tine-pole", track.0)),
        Sense::drag(),
    );
    if resp.dragged() {
        let dd = resp.drag_delta() / k;
        if dd.x != 0.0 {
            let v = (align + dd.x / DK).clamp(-2.0, 2.0);
            app.set_inst_value(track, align_key, (v * 100.0).round() / 100.0, true);
        }
        if dd.y != 0.0 {
            let v = (gap + dd.y / gv).clamp(0.3, 5.0);
            app.set_inst_value(track, gap_key, (v * 100.0).round() / 100.0, true);
        }
    }
    if resp.drag_stopped() {
        app.end_gesture();
    }
    let hot = resp.hovered() || resp.dragged();
    if hot {
        hint::set_text(ui.ctx(), &t("epiano.pole_tip"), "", Caps::PARAM);
    }
    hits.note("handle.pole", pole);
    let gap_text = nb(&format!("{gap:.2} mm"));
    let off_text = nb(&minus(&format!("{align:+.2} mm")));
    hits.read("gap", gap_text.clone());
    hits.read("offset", off_text.clone());
    // The gap (from the tip's centre line, as the law measures it) and the offset: their
    // four lines left of the pole (right of it when the pole stands far left), clear of the
    // rod above and inside the glass below.
    let left = align >= -0.3;
    let gx = if left {
        pole_board.0 - 10.0
    } else {
        pole_board.0 + pole_board.2 + 10.0
    };
    let (tx, align2) = if left {
        (gx - 6.0, Align2::RIGHT_CENTER)
    } else {
        (gx + 6.0, Align2::LEFT_CENTER)
    };
    let base = pole_top.clamp(REST_Y + 37.0, bottom - 32.0);
    let strong = sans(11.0, p.gold, true);
    let figure = mono(12.0, p.gl_ink);
    let ctx = ui.ctx().clone();
    let gap_w = super::fit_word(&ctx, s, m, &strong, "face.lamina.gap", 64.0);
    let off_w = super::fit_word(&ctx, s, m, &strong, "face.lamina.offset", 64.0);
    let lines = [
        (strong, base - 18.0, gap_w.as_str()),
        (figure, base - 3.0, gap_text.as_str()),
        (strong, base + 13.0, off_w.as_str()),
        (figure, base + 28.0, off_text.as_str()),
    ];
    // The lead lines from the elevation's circle into the close-up.
    let (cx, r) = (tip + 6.0 * E, 24.0 * E * 0.7);
    let low_lead = lead_clear_of(
        (cx + r, RY + r),
        (DX0 - 25.0, GY1 - 8.0),
        if left {
            lines.map(|(w, y, text)| {
                let width = super::tw(&ctx, s, m, &w, Src::Str(text));
                (tx - width, y - 0.78 * w.size, y + 0.26 * w.size)
            })
        } else {
            [(f32::INFINITY, 0.0, 0.0); 4]
        },
    );
    let painter = ui.painter_at(inner);
    with_brush(&painter, |b| {
        let dim = sans(11.0, p.gl_dim, false);
        dashed(
            b,
            m,
            (cx + r, RY - r),
            (DX0 - 8.0, CURVE_T - 8.0),
            0.8,
            p.gl_dim,
            (3.0, 3.0),
        );
        dashed(b, m, (cx + r, RY + r), low_lead, 0.8, p.gl_dim, (3.0, 3.0));
        put(
            b,
            s,
            m,
            sans(12.0, p.gl_ink, true),
            (DX0, 86.0),
            150.0,
            Align2::LEFT_CENTER,
            &t("face.lamina.at_tip"),
        );
        for mm in -3..=3 {
            let x = xm(mm as f32);
            line(b, m, (x, CURVE_T - 4.0), (x, CURVE_B), 0.8, p.gl_grid);
            let (words, text) = if mm == 3 {
                (dim, "mm".to_string())
            } else if mm > 0 {
                (mono(11.0, p.gl_dim), format!("+{mm}"))
            } else {
                (mono(11.0, p.gl_dim), minus(&mm.to_string()).into_owned())
            };
            put(
                b,
                s,
                m,
                words,
                (x, CURVE_B + 16.0),
                24.0,
                Align2::CENTER_CENTER,
                &text,
            );
        }
        line(b, m, (DX0, CURVE_B), (DX1, CURVE_B), 1.0, p.gl_dim);
        let mut pts = [Pos2::ZERO; 61];
        for (i, pt) in pts.iter_mut().enumerate() {
            let x = -3.0 + i as f32 / 60.0 * 6.0;
            *pt = q(m, xm(x), yc(transfer(ls.engine, x, gap, align)));
        }
        b.area(&pts, q(m, 0.0, CURVE_B).y, with_alpha(p.rose, 0.10));
        b.polyline(&pts, 1.2 * k, p.gl_dim);
        // The travel drawn within the axis' ±3 mm (a bass tine struck hard swings wider: the
        // elevation's words say how far).
        let (lo, hi) = ((centre - amp).max(-3.0), (centre + amp).min(3.0));
        if amp > 0.0 {
            let mut lit = [Pos2::ZERO; 41];
            for (i, pt) in lit.iter_mut().enumerate() {
                let x = lo + (hi - lo) * i as f32 / 40.0;
                *pt = q(m, xm(x), yc(transfer(ls.engine, x, gap, align)));
            }
            b.polyline(&lit, 3.2 * k, p.rose);
        }
        b.circle(q(m, xm(align), yc(1.0)), 3.6 * k, Fill::Solid(p.gl_ink));
        let law = if tine {
            "face.lamina.flux"
        } else {
            "face.lamina.capacitance"
        };
        // Its name in the top corner the curve leaves free.
        let (lx, la) = if align < -0.5 {
            (DX1 - 2.0, Align2::RIGHT_CENTER)
        } else {
            (DX0 + 2.0, Align2::LEFT_CENTER)
        };
        put(b, s, m, dim, (lx, CURVE_T + 6.0), 90.0, la, &t(law));
        // The tip turned a quarter: its end on the rest line, its swing either side.
        let r_tip = if tine { 0.75 } else { 0.4 } * DK;
        let rod_top = CURVE_B + 32.0;
        dashed(
            b,
            m,
            (DX0, REST_Y),
            (DX1, REST_Y),
            1.0,
            p.gl_grid,
            (4.0, 3.0),
        );
        let rod = |x: f32, out: &mut [Pos2; 20]| {
            out[0] = q(m, x - r_tip, rod_top);
            for (j, pt) in out[1..19].iter_mut().enumerate() {
                let a = std::f32::consts::PI * (1.0 - j as f32 / 17.0);
                *pt = q(m, x + r_tip * a.cos(), REST_Y - r_tip + r_tip * a.sin());
            }
            out[19] = q(m, x + r_tip, rod_top);
        };
        let mut shape = [Pos2::ZERO; 20];
        if amp > 0.0 {
            for x in [xm(lo), xm(hi)] {
                rod(x, &mut shape);
                b.dashed(&shape, k, with_alpha(p.rose, 0.6), 3.0 * k, 3.0 * k);
            }
        }
        rod(DCX, &mut shape);
        grad(
            b,
            &shape,
            false,
            (q(m, DCX - r_tip, 0.0).x, q(m, DCX + r_tip, 0.0).x),
            &[(0.0, p.rod0), (0.45, p.rod1), (1.0, p.rod2)],
            28,
        );
        if amp > 0.0 {
            let y = rod_top - 6.0;
            line(b, m, (xm(lo), y), (xm(hi), y), 1.2, p.rose);
            for (x, d) in [(xm(lo), 1.0), (xm(hi), -1.0)] {
                b.polygon(
                    &[
                        q(m, x + d * 6.0, y - 2.6),
                        q(m, x, y),
                        q(m, x + d * 6.0, y + 2.6),
                    ],
                    p.rose,
                );
            }
        }
        // The pole piece (the reed's: its two plates either side of the reed's path).
        let (x0, y0, w, h) = pole_board;
        let plates: [Option<(f32, f32)>; 2] = if tine {
            [Some((x0, w)), None]
        } else {
            [Some((x0, w * 0.42)), Some((x0 + w * 0.58, w * 0.42))]
        };
        for (px, pw) in plates.into_iter().flatten() {
            let r = m.r(px, y0, pw, h);
            let face = [
                r.left_top(),
                r.right_top(),
                r.right_bottom(),
                r.left_bottom(),
            ];
            grad(
                b,
                &face,
                false,
                (r.left(), r.right()),
                &[(0.0, p.pole0), (1.0, p.pole1)],
                24,
            );
            b.rrect_stroke(r, 2.0 * k, 0.8 * k, p.clamp_edge);
        }
        if tine {
            for dx in [-8.0, 0.0, 8.0] {
                line(
                    b,
                    m,
                    (xm(align) + dx, pole_top + 8.0),
                    (xm(align) + dx, pole_top + 20.0),
                    1.4,
                    p.grip,
                );
            }
        }
        if hot {
            b.rrect_stroke(pole.expand(2.0 * k), 3.0 * k, 1.5 * k, p.rose);
        }
        // The gap's dimension line and its four lines of words (placed above).
        line(b, m, (gx, REST_Y), (gx, pole_top), 1.0, p.gold);
        for y in [REST_Y, pole_top] {
            line(b, m, (gx - 4.0, y), (gx + 4.0, y), 1.0, p.gold);
        }
        for (words, y, text) in lines {
            put(b, s, m, words, (tx, y), 90.0, align2, text);
        }
        line(
            b,
            m,
            (DCX, REST_Y + 8.0),
            (xm(align), REST_Y + 8.0),
            1.2,
            p.gold,
        );
        line(b, m, (DCX, REST_Y + 3.0), (DCX, REST_Y + 13.0), 1.0, p.gold);
        dashed(
            b,
            m,
            (xm(align), REST_Y + 3.0),
            (xm(align), pole_top),
            0.8,
            p.gold,
            (2.0, 2.0),
        );
    });
}

/// The lower lead line's end: the board's (`z`), or where the line from `a` first comes
/// within 3 points of one of the words beside the pole (`boxes`: each its ink's left edge,
/// top and bottom, in board points) — a word longer than the board's («desplazamiento»)
/// stops the line above it instead of being crossed.
fn lead_clear_of(a: (f32, f32), z: (f32, f32), boxes: [(f32, f32, f32); 4]) -> (f32, f32) {
    const PAD: f32 = 3.0;
    let x_at = |y: f32| a.0 + (z.0 - a.0) * (y - a.1) / (z.1 - a.1);
    let mut end = z.1;
    for (left, top, bottom) in boxes {
        let (y0, y1) = ((top - PAD).max(a.1), (bottom + PAD).min(z.1));
        if y0 < y1 && x_at(y0).max(x_at(y1)) > left - PAD {
            end = end.min(y0);
        }
    }
    (x_at(end), end)
}

/// `key`'s word, or its short form where the whole one is wider than `w` board points.
fn fit(
    b: &Brush,
    s: &Style,
    m: &Map,
    words: crate::views::fx::board::Words,
    key: &str,
    w: f32,
) -> String {
    let ctx = b.ctx().clone();
    super::fit_word(&ctx, s, m, &words, key, w)
}

/// What the pickup makes of one cycle (the swing's sine through its law) and its first five
/// harmonics: the bark, computed.
fn made(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LaminaInk,
    hits: &mut Hits,
    ls: &LaminaSettings,
    (centre, amp, _): (f32, f32, bool),
) {
    let k = m.k;
    let (gap, align, _, _) = pickup_of(ls);
    let dim = sans(11.0, p.gl_dim, false);
    put(
        b,
        s,
        m,
        sans(12.0, p.gl_ink, true),
        (OX0, 86.0),
        120.0,
        Align2::LEFT_CENTER,
        &t("face.lamina.what"),
    );
    let (yt, yb) = (CURVE_T, CURVE_B);
    let mid = (yt + yb) * 0.5;
    line(b, m, (OX0, mid), (OX1, mid), 0.8, p.gl_grid);
    let mut sine = [Pos2::ZERO; 96];
    for (i, pt) in sine.iter_mut().enumerate() {
        let u = i as f32 / 95.0;
        let y = mid - (std::f32::consts::TAU * u).sin() * (yb - yt) * 0.36;
        *pt = q(m, OX0 + u * (OX1 - OX0), y);
    }
    b.dashed(&sine, 1.1 * k, p.gl_dim, 4.0 * k, 3.0 * k);
    let mut cyc = [0.0f32; 96];
    cycle(ls.engine, (centre, amp), (gap, align), &mut cyc);
    let peak = cyc.iter().fold(0.0f32, |a, v| a.max(v.abs()));
    let mut out = [Pos2::ZERO; 96];
    for (i, pt) in out.iter_mut().enumerate() {
        let u = i as f32 / 95.0;
        let v = if peak > 1e-9 { cyc[i] / peak } else { 0.0 };
        *pt = q(m, OX0 + u * (OX1 - OX0), mid - v * (yb - yt) * 0.46);
    }
    b.polyline(&out, 2.2 * k, p.rose);
    // «swing» under the dashed sine, moved to the left edge where its word would reach «out».
    let ctx = b.ctx().clone();
    let (sw, ow) = (t("face.lamina.swing_word"), t("face.lamina.out"));
    let sw_w = super::tw(&ctx, s, m, &dim, Src::Str(&sw));
    let ow_w = super::tw(&ctx, s, m, &sans(11.0, p.rose, true), Src::Str(&ow));
    let sx = if OX0 + 28.0 + sw_w + 8.0 > OX1 - ow_w {
        OX0
    } else {
        OX0 + 28.0
    };
    put(
        b,
        s,
        m,
        dim,
        (sx, yb + 16.0),
        sw_w + 6.0,
        Align2::LEFT_CENTER,
        &sw,
    );
    put(
        b,
        s,
        m,
        sans(11.0, p.rose, true),
        (OX1, yb + 16.0),
        50.0,
        Align2::RIGHT_CENTER,
        &t("face.lamina.out"),
    );
    // The harmonics, in dB under the first, 48 dB to the bar's foot.
    let hs = harmonics(ls.engine, (centre, amp), (gap, align));
    hits.harmonics = hs.to_vec();
    put(
        b,
        s,
        m,
        sans(12.0, p.gl_ink, true),
        (OX0, 246.0),
        120.0,
        Align2::LEFT_CENTER,
        &t("face.lamina.harmonics"),
    );
    let (b0, b1) = (262.0, 334.0);
    // The bars under the strongest (the first, unless the pole is centred under the tip).
    let top = hs.iter().fold(f32::NEG_INFINITY, |a, h| a.max(*h));
    for (i, h) in hs.iter().enumerate() {
        let x = OX0 + 4.0 + i as f32 * 21.0;
        let hgt = ((h - top + 48.0) / 48.0 * (b1 - b0)).clamp(2.0, b1 - b0);
        let fill = if i == 0 {
            with_alpha(p.gl_ink, 0.85)
        } else {
            p.rose
        };
        b.rrect(m.r(x, b1 - hgt, 13.0, hgt), 1.5 * k, Fill::Solid(fill));
        put(
            b,
            s,
            m,
            mono(11.0, p.gl_dim),
            (x + 6.5, b1 + 15.0),
            16.0,
            Align2::CENTER_CENTER,
            &(i + 1).to_string(),
        );
    }
    // Whole decibels, a rounded nought unsigned.
    let db = hs[1].max(-99.0).round();
    let db = if db == 0.0 {
        "0".to_string()
    } else {
        minus(&format!("{db:+.0}")).into_owned()
    };
    // Centred, the first all but vanishes: the note an octave up.
    let bark = if hs[1] > 12.0 {
        t("face.lamina.octave")
    } else {
        tf("face.lamina.bark", &[("db", &db)])
    };
    let bark = nb(&bark);
    hits.read("bark", bark.clone());
    let room = GX1 - 6.0 - OX0;
    let words = super::fitted(&ctx, s, m, sans(11.0, p.rose, true), Src::Str(&bark), room);
    put(
        b,
        s,
        m,
        words,
        (OX0, b1 + 34.0),
        room + 2.0,
        Align2::LEFT_CENTER,
        &bark,
    );
}

// ---- the dampers and the pedal ---------------------------------------------------------------

/// The dampers' engagement across the pedal's travel (`lamina::engagement`), the half-pedal
/// zone round the lift point — its handle: drag it along the travel —, the pedal now (the
/// engine's report); the three readings, the lift point a number; under them the sustain
/// pedal from the side at its angle.
#[allow(clippy::too_many_arguments)]
pub(super) fn dampers(
    app: &mut CantusApp,
    ui: &mut egui::Ui,
    s: &Style,
    m: &Map,
    p: &LaminaInk,
    hits: &mut Hits,
    track: TrackId,
    spec: &NativeSpec,
    ls: &LaminaSettings,
    tele: &cantus_engine::Telemetry,
) {
    let ctx = ui.ctx().clone();
    let k = m.k;
    let (x0, y0, x1, y1) = (744.0, 34.0, 1028.0, 376.0);
    let alive = tele[tel::ALIVE] > 0.5;
    let pedal = if alive {
        tele[tel::PEDAL].clamp(0.0, 1.0)
    } else {
        0.0
    };
    let engaged = if alive {
        tele[tel::ENGAGEMENT]
    } else {
        engagement(0.0, ls.pedal_lift)
    };
    let mut lift = ls.pedal_lift;
    let (gx0, gx1, gt, gb) = (x0 + 22.0, x1 - 18.0, y0 + 58.0, y0 + 158.0);
    let xp = |v: f32| gx0 + v.clamp(0.0, 1.0) * (gx1 - gx0);
    let ye = |v: f32| gb - v.clamp(0.0, 1.0) * (gb - gt);
    with_brush(ui.painter(), |b| {
        panel(b, m, p, (x0, y0, x1 - x0, y1 - y0), 8.0);
        title(
            b,
            &ctx,
            s,
            m,
            (x0 + 14.0, y0 + 22.0),
            p.label,
            Src::Key("epiano.damper"),
        );
    });
    // The lift point's handle: its zone across the graph, dragged along the travel.
    let handle = m.r(xp(lift) - 12.0, gt - 16.0, 24.0, gb - gt + 16.0);
    let resp = ui.interact(
        handle,
        egui::Id::new(("lamina-tine-lift", track.0)),
        Sense::drag(),
    );
    if let Some(at) = resp.interact_pointer_pos().filter(|_| resp.dragged()) {
        let left = q(m, gx0, 0.0).x;
        let right = q(m, gx1, 0.0).x;
        let v = ((at.x - left) / (right - left)).clamp(0.1, 0.9);
        lift = (v * 100.0).round() / 100.0;
        if lift != ls.pedal_lift {
            app.set_inst_value(track, "pedal.lift", lift, true);
        }
    }
    if resp.drag_stopped() {
        app.end_gesture();
    }
    let hot = resp.hovered() || resp.dragged();
    if hot {
        hint::set_text(ui.ctx(), &t("epiano.lift_tip"), "", Caps::PARAM);
    }
    hits.note("handle.lift", handle);
    with_brush(ui.painter(), |b| {
        let well = m.r(gx0 - 8.0, gt - 14.0, gx1 - gx0 + 16.0, gb - gt + 34.0);
        b.rrect(well, 5.0 * k, Fill::Solid(p.gl));
        b.rrect_stroke(well, 5.0 * k, k, p.gl_edge);
        let zone = m.r(
            xp(lift - 0.1),
            gt - 6.0,
            xp(lift + 0.1) - xp(lift - 0.1),
            gb - gt + 6.0,
        );
        b.rect(
            zone,
            Fill::Solid(with_alpha(p.gold, if hot { 0.22 } else { 0.14 })),
        );
        for v in [0.0, 1.0] {
            line(b, m, (gx0, ye(v)), (gx1, ye(v)), 0.8, p.gl_grid);
        }
        let mut pts = [Pos2::ZERO; 81];
        for (i, pt) in pts.iter_mut().enumerate() {
            let u = i as f32 / 80.0;
            *pt = q(m, xp(u), ye(engagement(u, lift)));
        }
        b.polyline(&pts, 2.4 * k, p.rose);
        dashed(
            b,
            m,
            (xp(pedal), gt - 6.0),
            (xp(pedal), gb),
            1.2,
            p.rose,
            (3.0, 2.0),
        );
        let dot = q(m, xp(pedal), ye(engagement(pedal, lift)));
        b.circle(dot, 4.5 * k, Fill::Solid(p.gl_ink));
        b.circle_stroke(dot, 4.5 * k, 1.6 * k, p.rose);
        let tri = [
            q(m, xp(lift) - 6.0, gt - 14.0),
            q(m, xp(lift) + 6.0, gt - 14.0),
            q(m, xp(lift), gt - 5.0),
        ];
        b.polygon(
            &tri,
            if hot {
                mix(p.gold, p.white, 0.25)
            } else {
                p.gold
            },
        );
        let dim = sans(11.0, p.gl_dim, false);
        put(
            b,
            s,
            m,
            dim,
            (gx0, gb + 14.0),
            80.0,
            Align2::LEFT_CENTER,
            &t("face.lamina.up"),
        );
        put(
            b,
            s,
            m,
            dim,
            (gx1, gb + 14.0),
            80.0,
            Align2::RIGHT_CENTER,
            &t("face.lamina.down"),
        );
        // «dampers on» where the curve has left the top: over the travel's end, or, when the
        // lift point is late, low at its start.
        let (lx, ly, la) = if lift <= 0.55 {
            (gx1 - 4.0, gt + 10.0, Align2::RIGHT_CENTER)
        } else {
            (gx0 + 4.0, gb - 6.0, Align2::LEFT_CENTER)
        };
        put(
            b,
            s,
            m,
            dim,
            (lx, ly),
            gx1 - gx0 - 40.0,
            la,
            &t("face.lamina.dampers_graph"),
        );
    });
    // The readings: the pedal and the dampers now (the engine's), the lift point a number.
    let pedal_text = nb(&format!("{:.0} %", pedal * 100.0));
    let on_text = nb(&format!("{:.0} %", engaged * 100.0));
    hits.read("pedal", pedal_text.clone());
    hits.read("dampers", on_text.clone());
    with_brush(ui.painter(), |b| {
        for (i, (key, ink)) in [
            ("face.lamina.pedal", p.acc_t),
            ("face.lamina.dampers_on", p.label),
            ("face.lamina.lift", p.brass),
        ]
        .into_iter()
        .enumerate()
        {
            let cx = x0 + 52.0 + i as f32 * 90.0;
            let words = sans(11.5, ink, true);
            let word = fit(b, s, m, words, key, 80.0);
            put(
                b,
                s,
                m,
                words,
                (cx, y0 + 214.0),
                88.0,
                Align2::CENTER_CENTER,
                &word,
            );
        }
        for (i, text) in [&pedal_text, &on_text].into_iter().enumerate() {
            let cx = x0 + 52.0 + i as f32 * 90.0;
            put(
                b,
                s,
                m,
                mono(13.0, p.ink),
                (cx, y0 + 238.0),
                80.0,
                Align2::CENTER_CENTER,
                text,
            );
        }
    });
    let well = m.r(x0 + 232.0 - 30.0, y0 + 222.0, 60.0, 20.0);
    number(
        app,
        ui,
        s,
        m,
        p,
        hits,
        track,
        spec,
        "pedal.lift",
        well,
        Look::Well,
    );
    with_brush(ui.painter(), |b| {
        pedal_side(b, s, m, p, (x0, y1), pedal, lift)
    });
}

/// The sustain pedal from the side: hinged at the heel, its toe at the pedal's angle; the
/// travel's arc with the lift point (brass) and the pedal now (rose) on it.
fn pedal_side(
    b: &mut Brush,
    s: &Style,
    m: &Map,
    p: &LaminaInk,
    (x0, y1): (f32, f32),
    pedal: f32,
    lift: f32,
) {
    let k = m.k;
    let (hx, hy) = (x0 + 40.0, y1 - 26.0);
    let len = 196.0;
    let (a_up, a_dn) = (15f32.to_radians(), 1f32.to_radians());
    let arc = |v: f32| {
        let a = a_up + (a_dn - a_up) * v;
        (hx + len * a.cos(), hy - len * a.sin())
    };
    b.rrect(
        m.r(hx - 18.0, hy + 4.0, len + 34.0, 8.0),
        3.0 * k,
        Fill::Solid(mix(p.skirt, p.white, 0.16)),
    );
    let mut pts = [Pos2::ZERO; 31];
    for (i, pt) in pts.iter_mut().enumerate() {
        let (x, y) = arc(i as f32 / 30.0);
        *pt = q(m, x, y);
    }
    b.polyline(&pts, 1.2 * k, p.dim);
    for (v, col) in [(lift, p.brass), (pedal, p.acc)] {
        let (x, y) = arc(v);
        b.circle(q(m, x, y), 3.6 * k, Fill::Solid(col));
    }
    let a = a_up + (a_dn - a_up) * pedal;
    let (tx, ty) = (hx + (len - 8.0) * a.cos(), hy - (len - 8.0) * a.sin());
    let plate = [
        q(m, hx, hy),
        q(m, tx, ty),
        q(m, tx + 5.0 * a.sin(), ty + 11.0 * a.cos()),
        q(m, hx, hy + 11.0),
    ];
    grad(
        b,
        &plate,
        true,
        (plate[1].y, plate[3].y),
        &[(0.0, p.pedal0), (1.0, p.pedal1)],
        20,
    );
    b.polyline(
        &[plate[0], plate[1], plate[2], plate[3], plate[0]],
        0.8 * k,
        p.pedal_edge,
    );
    for i in 0..9 {
        let u = 0.35 + i as f32 * 0.07;
        let (x, y) = (
            hx + (len - 8.0) * u * a.cos(),
            hy - (len - 8.0) * u * a.sin(),
        );
        line(
            b,
            m,
            (x, y),
            (x + 4.0 * a.sin(), y + 9.0 * a.cos()),
            1.0,
            p.pedal_rib,
        );
    }
    let hinge = q(m, hx, hy + 5.0);
    b.circle(hinge, 5.0 * k, Fill::Solid(p.hinge));
    b.circle_stroke(hinge, 5.0 * k, 0.8 * k, p.hinge_edge);
    let dim = sans(11.0, p.dim, false);
    let (ux, uy) = arc(0.0);
    let (dx, dy) = arc(1.0);
    put(
        b,
        s,
        m,
        dim,
        (ux + 8.0, uy + 4.0),
        60.0,
        Align2::LEFT_CENTER,
        &t("face.lamina.up"),
    );
    put(
        b,
        s,
        m,
        dim,
        (dx + 8.0, dy + 4.0),
        60.0,
        Align2::LEFT_CENTER,
        &t("face.lamina.down"),
    );
}
